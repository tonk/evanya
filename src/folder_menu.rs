//! The folder pane's context menus, as Outlook's (and Mailcraft's): what a
//! folder's and an account's menu do beyond what the sidebar already wires,
//! and the dialogs they open (Move folder…, Delete all… in Spam, Remove
//! account…, Properties…).

use std::{cell::RefCell, rc::Rc};

use evanya_core::models::AuthKind;
use slint::{ComponentHandle, ModelRc, VecModel};

use crate::{
    AppWindow, FolderMenuUi, FolderMoveTarget, FolderMutationUpdate, InboxState,
    mail::MailboxEntry,
    mail_scope::{Scope, StandardMailbox},
    mail_work, sidebar_model,
    ui_dispatch::UiSender,
    ui_message::AppWindowMessages,
    ui_message::UiMessage,
};

type Runtime = Rc<tokio::runtime::Runtime>;

/// A size in bytes as people read it.
fn readable_size(bytes: i64) -> String {
    const UNITS: [&str; 4] = ["KB", "MB", "GB", "TB"];
    if bytes < 1024 {
        return format!("{bytes} B");
    }
    let mut value = bytes as f64 / 1024.0;
    let mut unit = 0;
    while value >= 1024.0 && unit + 1 < UNITS.len() {
        value /= 1024.0;
        unit += 1;
    }
    format!("{value:.1} {}", UNITS[unit])
}

/// The folders of the user's own beside `folder` (same account and parent),
/// in the order shown.
fn siblings(mailboxes: &[MailboxEntry], folder: &MailboxEntry) -> Vec<i64> {
    mailboxes
        .iter()
        .filter(|mailbox| {
            !mailbox.is_account
                && !mailbox.is_standard
                && mailbox.folder_id >= 0
                && mailbox.account_id == folder.account_id
                && mailbox.parent_folder_id == folder.parent_folder_id
        })
        .map(|mailbox| mailbox.folder_id)
        .collect()
}

/// Where a folder can be moved: the top of its account, if a folder may be
/// there, then every folder of the account that takes subfolders, except
/// the folder itself, the folders in it and the parent it is in now.
fn move_targets(mailboxes: &[MailboxEntry], folder: &MailboxEntry) -> Vec<FolderMoveTarget> {
    let parents = mailboxes
        .iter()
        .filter(|mailbox| !mailbox.is_account && mailbox.folder_id >= 0)
        .map(|mailbox| (mailbox.folder_id, mailbox.parent_folder_id))
        .collect::<std::collections::HashMap<_, _>>();
    let inside_folder = |mut id: i64| {
        let mut seen = std::collections::HashSet::new();
        while id >= 0 && seen.insert(id) {
            if id == folder.folder_id {
                return true;
            }
            id = parents.get(&id).copied().unwrap_or(-1);
        }
        false
    };
    let account = mailboxes
        .iter()
        .find(|mailbox| mailbox.is_account && mailbox.account_id == folder.account_id);
    let mut targets = Vec::new();
    if folder.parent_folder_id >= 0 && account.is_some_and(|account| account.can_create_children) {
        targets.push(FolderMoveTarget {
            folder_id: -1,
            label: account
                .map(|account| account.label.clone())
                .filter(|label| !label.is_empty())
                .unwrap_or_else(|| "On this device".to_owned())
                .into(),
            depth: 0,
        });
    }
    targets.extend(
        mailboxes
            .iter()
            .filter(|mailbox| {
                !mailbox.is_account
                    && mailbox.account_id == folder.account_id
                    && mailbox.folder_id >= 0
                    && mailbox.can_create_children
                    && mailbox.folder_id != folder.parent_folder_id
                    && !inside_folder(mailbox.folder_id)
            })
            .map(|mailbox| FolderMoveTarget {
                folder_id: i32::try_from(mailbox.folder_id).unwrap_or(-1),
                label: mailbox.label.clone().into(),
                depth: i32::try_from(mailbox.depth + 1).unwrap_or(i32::MAX),
            }),
    );
    targets
}

/// Save the Favorites and folder order, then show them.
fn save_layout(
    state: &Rc<RefCell<InboxState>>,
    runtime: &Runtime,
    updates: &UiSender<FolderMutationUpdate>,
    layout: crate::mail::FolderLayout,
    reload_folders: bool,
) {
    crate::mail::set_folder_layout(&layout.favorites, &layout.order);
    let Some(core) = state.borrow().core.clone() else {
        return;
    };
    // Favorites change only the rows; an order changes the folders' places,
    // which come with the mailboxes.
    if !reload_folders {
        sidebar_model::refresh_sidebar(state);
    }
    let scope = state.borrow().scope;
    let updates = updates.clone();
    runtime.spawn(async move {
        let saved = core
            .update_settings(move |settings| {
                settings.favorite_folders = layout.favorites;
                settings.folder_order = layout.order;
            })
            .await;
        let metadata = if reload_folders && saved.is_ok() {
            core.load_mail_metadata(scope).await.ok()
        } else {
            None
        };
        if let Err(error) = &saved {
            let _ = updates
                .send(FolderMutationUpdate {
                    message: UiMessage::detail("Could not save the folder pane: {}", error),
                    metadata: None,
                    reveal_parent_id: None,
                    issued_scope: scope,
                    removed_folders: Vec::new(),
                })
                .await;
        } else if metadata.is_some() {
            let _ = updates
                .send(FolderMutationUpdate {
                    message: UiMessage::plain("Folder order saved."),
                    metadata,
                    reveal_parent_id: None,
                    issued_scope: scope,
                    removed_folders: Vec::new(),
                })
                .await;
        }
    });
}

fn folder_entry(state: &InboxState, folder_id: i64) -> Option<MailboxEntry> {
    state
        .mailboxes
        .iter()
        .find(|mailbox| !mailbox.is_account && mailbox.folder_id == folder_id)
        .cloned()
}

/// The accounts in the order shown, without mail kept on this device.
fn account_order(state: &InboxState) -> Vec<i64> {
    let local = state.local_mail.as_ref().map(|local| local.account_id);
    state
        .mailboxes
        .iter()
        .filter(|mailbox| mailbox.is_account && Some(mailbox.account_id) != local)
        .map(|mailbox| mailbox.account_id)
        .collect()
}

fn delete_all(app: &AppWindow, state: &Rc<RefCell<InboxState>>, folder_id: i64) {
    let Some(core) = state.borrow().core.clone() else {
        return;
    };
    let operations = vec![(
        -1,
        crate::MailTarget::Thread(0),
        mail_work::Operation::EmptyFolder(folder_id),
    )];
    if let Err(error) = mail_work::enqueue(state, core, operations) {
        app.set_render_status(UiMessage::detail("Message action failed: {}", error));
    }
}

pub(crate) fn register(
    app: &AppWindow,
    state: &Rc<RefCell<InboxState>>,
    runtime: &Runtime,
    updates: UiSender<FolderMutationUpdate>,
) {
    let ui = app.global::<FolderMenuUi>();

    let app_weak = app.as_weak();
    let command_state = Rc::clone(state);
    let command_runtime = Rc::clone(runtime);
    let command_updates = updates.clone();
    ui.on_command(move |action, account_id, folder_id, name| {
        let Some(app) = app_weak.upgrade() else {
            return;
        };
        let ui = app.global::<FolderMenuUi>();
        let state = &command_state;
        let account_id = i64::from(account_id);
        let folder_id = i64::from(folder_id);
        match action.as_str() {
            "update" | "sync-account" => app.invoke_sync_account(account_id as i32),
            "reauth" => {
                let oauth = state.borrow().connected_accounts.iter().any(|account| {
                    account.id == account_id && account.auth_kind == AuthKind::Oauth2
                });
                if oauth {
                    app.invoke_reauth_account(account_id as i32);
                } else {
                    // A password is changed with the account's settings.
                    app.set_settings_tab("Accounts".into());
                    app.set_settings_open(true);
                }
            }
            "account-settings" => {
                app.set_settings_tab("Accounts".into());
                app.set_settings_open(true);
            }
            "subscribe" => app.invoke_open_folder_subscriptions(account_id as i32),
            "remove-account" => {
                let email = state
                    .borrow()
                    .connected_accounts
                    .iter()
                    .find(|account| account.id == account_id)
                    .map(|account| account.email.clone())
                    .unwrap_or_else(|| name.to_string());
                ui.set_remove_account_id(account_id as i32);
                ui.set_remove_account_name(email.into());
                ui.set_remove_account_open(true);
            }
            "account-up" | "account-down" => {
                let order = account_order(&state.borrow());
                let Some(at) = order.iter().position(|id| *id == account_id) else {
                    return;
                };
                let (target, after) = if action == "account-up" {
                    (at.checked_sub(1), false)
                } else {
                    (Some(at + 1).filter(|to| *to < order.len()), true)
                };
                if let Some(target) = target {
                    app.invoke_reorder_account(
                        account_id.to_string().into(),
                        order[target] as i32,
                        after,
                    );
                }
            }
            "sort-az" => {
                let mut layout = crate::mail::folder_layout();
                let folders = state
                    .borrow()
                    .mailboxes
                    .iter()
                    .filter(|mailbox| mailbox.account_id == account_id)
                    .map(|mailbox| mailbox.folder_id)
                    .collect::<Vec<_>>();
                layout.order.retain(|id| !folders.contains(id));
                save_layout(state, &command_runtime, &command_updates, layout, true);
            }
            "move-up" | "move-down" => {
                let Some(folder) = folder_entry(&state.borrow(), folder_id) else {
                    return;
                };
                let siblings = siblings(&state.borrow().mailboxes, &folder);
                let mut layout = crate::mail::folder_layout();
                let by = if action == "move-up" { -1 } else { 1 };
                if let Some(order) =
                    crate::mail::reordered_folders(&layout.order, &siblings, folder_id, by)
                {
                    layout.order = order;
                    save_layout(state, &command_runtime, &command_updates, layout, true);
                }
            }
            "favorite" | "unfavorite" => {
                let mut layout = crate::mail::folder_layout();
                layout.favorites.retain(|id| *id != folder_id);
                if action == "favorite" {
                    layout.favorites.push(folder_id);
                }
                save_layout(state, &command_runtime, &command_updates, layout, false);
            }
            "delete-all" => {
                let spam = folder_entry(&state.borrow(), folder_id).is_some_and(|folder| {
                    matches!(
                        folder.scope,
                        Some(Scope::Account {
                            mailbox: StandardMailbox::Spam,
                            ..
                        })
                    )
                });
                if spam {
                    ui.set_delete_all_folder_id(folder_id as i32);
                    ui.set_delete_all_name(name);
                    ui.set_delete_all_open(true);
                } else {
                    delete_all(&app, state, folder_id);
                }
            }
            "delete-all-confirmed" => delete_all(&app, state, folder_id),
            "move" => {
                let Some(folder) = folder_entry(&state.borrow(), folder_id) else {
                    return;
                };
                let targets = move_targets(&state.borrow().mailboxes, &folder);
                ui.set_move_folder_id(folder_id as i32);
                ui.set_move_folder_name(name);
                ui.set_move_targets(ModelRc::new(VecModel::from(targets)));
                ui.set_move_open(true);
            }
            "properties" => {
                let (core, account) = {
                    let state = state.borrow();
                    let account = state
                        .mailboxes
                        .iter()
                        .find(|mailbox| mailbox.is_account && mailbox.account_id == account_id)
                        .map(|mailbox| {
                            if mailbox.detail.is_empty() || mailbox.detail == mailbox.label {
                                mailbox.label.clone()
                            } else {
                                format!("{} ({})", mailbox.label, mailbox.detail)
                            }
                        })
                        .filter(|label| !label.is_empty())
                        .unwrap_or_else(|| "On this device".to_owned());
                    (state.core.clone(), account)
                };
                let Some(core) = core else {
                    return;
                };
                let favorite = crate::mail::folder_layout().favorites.contains(&folder_id);
                let weak = app.as_weak();
                command_runtime.spawn(async move {
                    let properties = core.folder_properties(folder_id).await;
                    let _ = weak.upgrade_in_event_loop(move |app| match properties {
                        Ok(properties) => {
                            let ui = app.global::<FolderMenuUi>();
                            ui.set_properties_folder_id(folder_id as i32);
                            ui.set_properties_name(name);
                            ui.set_properties_account(account.into());
                            ui.set_properties_path(properties.path.into());
                            ui.set_properties_total(properties.total.to_string().into());
                            ui.set_properties_unread(properties.unread.to_string().into());
                            ui.set_properties_size(readable_size(properties.size).into());
                            ui.set_properties_favorite(favorite);
                            ui.set_properties_open(true);
                        }
                        Err(error) => app.set_sync_status(UiMessage::detail(
                            "Could not read the folder's properties: {}",
                            error,
                        )),
                    });
                });
            }
            other => tracing::warn!("unknown folder menu action {other}"),
        }
    });

    let move_state = Rc::clone(state);
    let move_runtime = Rc::clone(runtime);
    ui.on_move_to(move |folder_id, parent_id| {
        let Some(core) = move_state.borrow().core.clone() else {
            return;
        };
        let scope = move_state.borrow().scope;
        let updates = updates.clone();
        let folder_id = i64::from(folder_id);
        let parent_id = (parent_id >= 0).then_some(i64::from(parent_id));
        move_runtime.spawn(async move {
            let result = core.move_folder(folder_id, parent_id).await;
            let metadata = if result.is_ok() {
                core.load_mail_metadata(scope).await.ok()
            } else {
                None
            };
            let message = match result {
                Ok(()) => UiMessage::plain("Folder moved."),
                Err(error) => UiMessage::detail("Could not move folder: {}", error),
            };
            let _ = updates
                .send(FolderMutationUpdate {
                    message,
                    metadata,
                    reveal_parent_id: parent_id,
                    issued_scope: scope,
                    removed_folders: Vec::new(),
                })
                .await;
        });
    });
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sizes_read_as_people_say_them() {
        assert_eq!(readable_size(512), "512 B");
        assert_eq!(readable_size(2048), "2.0 KB");
        assert_eq!(readable_size(5 * 1024 * 1024), "5.0 MB");
    }
}
