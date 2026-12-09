//! Folders and labels left out of the sidebar, by name rather than by local
//! id, for backups and setup sync: ids differ between computers, while an
//! account's folder paths and label names are the same everywhere.
use std::collections::HashSet;

use rusqlite::{Connection, OptionalExtension, params};

use crate::{
    Core,
    db::repo,
    error::Result,
    models::{PendingUnsubscribed, Settings},
};

pub const KIND_FOLDER: &str = "folder";
pub const KIND_LABEL: &str = "label";

fn folder_id(conn: &Connection, account_id: i64, path: &str) -> Result<Option<i64>> {
    Ok(conn
        .query_row(
            "SELECT id FROM folders WHERE account_id = ?1 AND path = ?2",
            params![account_id, path],
            |row| row.get(0),
        )
        .optional()?)
}

fn label_id(conn: &Connection, account_id: i64, name: &str) -> Result<Option<i64>> {
    Ok(conn
        .query_row(
            "SELECT id FROM labels WHERE owner_account_id = ?1 AND name = ?2 AND is_auto = 0",
            params![account_id, name],
            |row| row.get(0),
        )
        .optional()?)
}

fn ids(conn: &Connection, sql: &str, account_id: i64) -> Result<HashSet<i64>> {
    let mut statement = conn.prepare(sql)?;
    let ids = statement
        .query_map([account_id], |row| row.get(0))?
        .collect::<rusqlite::Result<HashSet<i64>>>()?;
    Ok(ids)
}

/// Record a choice: as an id when the folder or label exists, otherwise as
/// waiting. Returns whether it is now an id.
fn place(conn: &Connection, settings: &mut Settings, pending: PendingUnsubscribed) -> Result<bool> {
    let (id, list) = if pending.kind == KIND_FOLDER {
        (
            folder_id(conn, pending.account_id, &pending.name)?,
            &mut settings.unsubscribed_folders,
        )
    } else {
        (
            label_id(conn, pending.account_id, &pending.name)?,
            &mut settings.unsubscribed_labels,
        )
    };
    match id {
        Some(id) => {
            if !list.contains(&id) {
                list.push(id);
            }
            Ok(true)
        }
        None => {
            if !settings.pending_unsubscribed.contains(&pending) {
                settings.pending_unsubscribed.push(pending);
            }
            Ok(false)
        }
    }
}

impl Core {
    /// Every folder and label the sidebar leaves out, by account and name,
    /// including those still waiting to be synchronized.
    pub async fn unsubscribed_mailbox_names(&self) -> Result<Vec<PendingUnsubscribed>> {
        self.db
            .read(|conn| {
                let settings = repo::settings::get(conn)?;
                let mut names = Vec::new();
                for id in &settings.unsubscribed_folders {
                    let folder = conn
                        .query_row(
                            "SELECT account_id, path FROM folders WHERE id = ?1",
                            [id],
                            |row| Ok((row.get(0)?, row.get(1)?)),
                        )
                        .optional()?;
                    if let Some((account_id, name)) = folder {
                        names.push(PendingUnsubscribed {
                            account_id,
                            kind: KIND_FOLDER.into(),
                            name,
                        });
                    }
                }
                for id in &settings.unsubscribed_labels {
                    let label = conn
                        .query_row(
                            "SELECT owner_account_id, name FROM labels
                              WHERE id = ?1 AND owner_account_id IS NOT NULL",
                            [id],
                            |row| Ok((row.get(0)?, row.get(1)?)),
                        )
                        .optional()?;
                    if let Some((account_id, name)) = label {
                        names.push(PendingUnsubscribed {
                            account_id,
                            kind: KIND_LABEL.into(),
                            name,
                        });
                    }
                }
                names.extend(settings.pending_unsubscribed);
                Ok(names)
            })
            .await
    }

    /// Replace which of an account's folders (by path) and labels (by full
    /// name) the sidebar leaves out, as restoring a backup does. Folders and
    /// labels this computer does not have yet wait until they appear.
    pub async fn replace_unsubscribed_mailboxes(
        &self,
        account_id: i64,
        folders: Vec<String>,
        labels: Vec<String>,
    ) -> Result<Settings> {
        self.db
            .write(move |conn| {
                let mut settings = repo::settings::get(conn)?;
                let own_folders = ids(
                    conn,
                    "SELECT id FROM folders WHERE account_id = ?1",
                    account_id,
                )?;
                let own_labels = ids(
                    conn,
                    "SELECT id FROM labels WHERE owner_account_id = ?1",
                    account_id,
                )?;
                settings
                    .unsubscribed_folders
                    .retain(|id| !own_folders.contains(id));
                settings
                    .unsubscribed_labels
                    .retain(|id| !own_labels.contains(id));
                settings
                    .pending_unsubscribed
                    .retain(|pending| pending.account_id != account_id);
                let wanted = folders
                    .into_iter()
                    .map(|name| (KIND_FOLDER, name))
                    .chain(labels.into_iter().map(|name| (KIND_LABEL, name)));
                for (kind, name) in wanted {
                    place(
                        conn,
                        &mut settings,
                        PendingUnsubscribed {
                            account_id,
                            kind: kind.into(),
                            name,
                        },
                    )?;
                }
                repo::settings::set(conn, &settings)?;
                Ok(settings)
            })
            .await
    }

    /// Leave out the waiting folders and labels that have appeared since.
    /// Returns the settings when anything changed.
    pub async fn resolve_pending_unsubscribed(&self) -> Result<Option<Settings>> {
        self.db
            .write(|conn| {
                let mut settings = repo::settings::get(conn)?;
                if settings.pending_unsubscribed.is_empty() {
                    return Ok(None);
                }
                let mut changed = false;
                for pending in std::mem::take(&mut settings.pending_unsubscribed) {
                    // A choice for an account that is gone is dropped.
                    if repo::accounts::get(conn, pending.account_id)?.is_none() {
                        changed = true;
                        continue;
                    }
                    changed |= place(conn, &mut settings, pending)?;
                }
                if !changed {
                    return Ok(None);
                }
                repo::settings::set(conn, &settings)?;
                Ok(Some(settings))
            })
            .await
    }
}
