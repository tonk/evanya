//! Bounded database work for interactive mail navigation and mutations.
use super::*;

#[derive(Clone)]
struct PageRequest {
    core: CoreMailSource,
    scope: Scope,
    query: String,
    limit: i64,
}

/// Rows the mail store returns from one read of a mailbox, and of a search.
/// Rows loaded beyond this keep the merge's retained tail.
const MAX_REFRESH_ROWS: usize = 200;
const MAX_SEARCH_REFRESH_ROWS: usize = 100;

/// Rows a refresh of `loaded` rows re-reads: every loaded row up to what one
/// read returns, so read state, stars and removals reach rows past the first
/// page and a restored tab's cached rows come back current. Exactly the loaded
/// count, so the list grows only by the mail that arrives.
pub(super) fn refresh_limit(loaded: usize, query: &str) -> i64 {
    let most = if query.trim().is_empty() {
        MAX_REFRESH_ROWS
    } else {
        MAX_SEARCH_REFRESH_ROWS
    };
    i64::try_from(loaded.clamp(PAGE_SIZE, most)).unwrap_or(PAGE_SIZE as i64)
}

pub(super) struct MailWork {
    pages: tokio::sync::watch::Sender<Option<(u64, PageRequest)>>,
    actions: tokio::sync::mpsc::Sender<ActionRequest>,
    pub generation: u64,
    pub epoch: u64,
    pub loading: bool,
    replace: bool,
    moved: HashSet<i32>,
    pending: HashSet<i32>,
    /// Moves Undo can still take back, the latest last; each holds the queued
    /// actions of one gesture.
    undo: Vec<Vec<i64>>,
}

/// Gestures Undo remembers; older ones fall off.
const UNDO_DEPTH: usize = 50;

#[derive(Clone)]
pub(super) enum Operation {
    Action(String),
    EmptyTrash(Option<i64>),
    /// Mark every unread message in this folder read.
    MarkFolderRead(i64),
    /// Delete all mail in this folder (Trash for good, Spam for good, any
    /// other folder's into Trash).
    EmptyFolder(i64),
    Drop(MailDropDestination),
    Label(i64, bool),
}
impl Operation {
    fn queues_permanent_deletion(&self) -> bool {
        match self {
            Self::EmptyTrash(_) => true,
            Self::Action(action) => action == "delete_permanently",
            _ => false,
        }
    }

    fn moves(&self) -> bool {
        match self {
            Self::Action(a) => matches!(
                a.as_str(),
                "archive" | "spam" | "trash" | "not_spam" | "unarchive"
            ),
            Self::EmptyTrash(_) => false,
            Self::Drop(
                MailDropDestination::Folder(_) | MailDropDestination::MoveToLabel { .. },
            ) => true,
            Self::Drop(MailDropDestination::Action(a)) => Self::Action((*a).into()).moves(),
            _ => false,
        }
    }
    /// Whether Undo can take this operation back: a move, or a folder's
    /// mail sent to Trash. The core leaves deletions for good alone.
    fn undoable(&self) -> bool {
        self.moves() || matches!(self, Self::EmptyFolder(_))
    }

    /// Carry out the operation; the queued actions it made, for Undo.
    async fn perform(&self, core: &CoreMailSource, target: MailTarget) -> Result<Vec<i64>, String> {
        match self {
            Self::Action(a) => core.perform_message_action(target, a).await,
            Self::EmptyTrash(account_id) => core.empty_trash(*account_id).await.map(|_| vec![]),
            Self::MarkFolderRead(folder_id) => {
                core.mark_folder_read(*folder_id).await.map(|_| vec![])
            }
            Self::EmptyFolder(folder_id) => core.empty_folder(*folder_id).await,
            Self::Label(id, add) => core.perform_label_action(target, *id, *add).await,
            Self::Drop(MailDropDestination::Action(a)) => {
                core.perform_message_action(target, a).await
            }
            Self::Drop(MailDropDestination::Folder(id)) => core.move_to_folder(target, *id).await,
            Self::Drop(MailDropDestination::Label(id)) => {
                core.perform_label_action(target, *id, true).await
            }
            Self::Drop(MailDropDestination::MoveToLabel {
                label_id,
                source_folder_id,
                source_label_id,
            }) => {
                core.move_to_label(target, *label_id, *source_folder_id, *source_label_id)
                    .await
            }
            Self::Drop(MailDropDestination::Route(tab)) => {
                core.route_to_tab(target, tab.clone()).await.map(|_| vec![])
            }
        }
    }
}
struct ActionRequest {
    core: CoreMailSource,
    epoch: u64,
    operations: Vec<(i32, MailTarget, Operation)>,
}
struct ActionResult {
    epoch: u64,
    ids: Vec<i32>,
    completed: Vec<i32>,
    moved: Vec<i32>,
    error: Option<String>,
    deletion_queued: bool,
    /// Queued actions of the moves that succeeded, which Undo takes back.
    undoable: Vec<i64>,
}

pub(super) fn register(
    app: &AppWindow,
    state: &Rc<RefCell<InboxState>>,
    runtime: &Rc<tokio::runtime::Runtime>,
) {
    let (pages, page_rx) = tokio::sync::watch::channel(None);
    let (page_tx, mut page_results) = bounded_ui_channel();
    let updates = UiSender::new(
        page_tx,
        UiWake::new(app.as_weak(), |app| app.invoke_drain_navigation_updates()),
    );
    runtime.spawn(latest_load::run(
        page_rx,
        |request: PageRequest| async move {
            request
                .core
                .load_page(request.scope, &request.query, None, request.limit, false)
                .await
        },
        move |generation, result| {
            let updates = updates.clone();
            async move {
                let _ = updates.send((generation, result)).await;
            }
        },
    ));
    let (actions, mut action_rx) = tokio::sync::mpsc::channel::<ActionRequest>(8);
    let (action_tx, mut action_results) = bounded_ui_channel();
    let updates = UiSender::new(
        action_tx,
        UiWake::new(app.as_weak(), |app| app.invoke_drain_action_updates()),
    );
    runtime.spawn(async move {
        while let Some(request) = action_rx.recv().await {
            let core = request.core;
            let result = collect_results(
                request.epoch,
                request.operations,
                move |target, operation| {
                    let core = core.clone();
                    async move { operation.perform(&core, target).await }
                },
            )
            .await;
            if updates.send(result).await.is_err() {
                break;
            }
        }
    });
    state.borrow_mut().mail_work = Some(MailWork {
        pages,
        actions,
        generation: 0,
        epoch: 0,
        loading: false,
        replace: false,
        moved: HashSet::new(),
        pending: HashSet::new(),
        undo: Vec::new(),
    });
    let weak = app.as_weak();
    let page_state = state.clone();
    let page_runtime = runtime.clone();
    app.on_drain_navigation_updates(move || {
        let Some(app) = weak.upgrade() else {
            return;
        };
        while let Ok((generation, result)) = page_results.try_recv() {
            let projection = {
                let mut state = page_state.borrow_mut();
                let work = state.mail_work.as_mut().unwrap();
                if generation != work.generation {
                    continue;
                }
                work.loading = false;
                // Keep move exclusions and replacement intent after an error so a retry
                // cannot resurrect an archived message in the retained pagination tail.
                result.is_ok().then(|| {
                    (
                        std::mem::take(&mut work.replace),
                        std::mem::take(&mut work.moved)
                            .into_iter()
                            .collect::<Vec<_>>(),
                    )
                })
            };
            app.set_mail_page_loading(false);
            let page = match result {
                Ok(page) => page,
                Err(error) => {
                    app.set_render_status(UiMessage::detail("Mail refresh failed: {}", error));
                    continue;
                }
            };
            if !snapshot_is_current(&page_state, page.account_revision) {
                continue;
            }
            let (replace, moved) = projection.unwrap();
            if replace {
                let mut state = page_state.borrow_mut();
                state.messages = page.messages;
                state.labels = page.labels;
                state.next_cursor = page.next_cursor;
                // A restored tab whose conversation is not on the first page
                // looks as far down as one read goes.
                if state.pending_selection.is_some_and(|id| {
                    state.next_cursor.is_some()
                        && state.messages.len() <= PAGE_SIZE
                        && !state.messages.iter().any(|row| row.id == id)
                }) {
                    drop(state);
                    if let Err(error) = reload(&app, &page_state, &page_runtime, usize::MAX) {
                        app.set_render_status(UiMessage::detail("Mail refresh failed: {}", error));
                    }
                    continue;
                }
                // A restored tab reopens its conversation if it is still in
                // the loaded rows, and otherwise shows an empty reader rather
                // than an unrelated first row.
                let opens = std::mem::take(&mut state.pending_selection_opens);
                let mut open = None;
                if let Some(id) = state.pending_selection.take() {
                    let found = state.messages.iter().any(|row| row.id == id);
                    state.selected_id = found.then_some(id);
                    state.preview_closed = !found;
                    if !found {
                        state.restore_thread_message = None;
                    }
                    open = (found && opens).then_some(id);
                }
                drop(state);
                // A background tab's conversation is opened as it is shown.
                if let Some(id) = open {
                    app.invoke_select_email(id);
                } else if let Err(error) = render_current(&app, &page_state, &page_runtime) {
                    app.set_render_status(UiMessage::detail("Mail refresh failed: {}", error));
                }
            } else {
                apply_background_mail_page(&app, &page_state, &page_runtime, page, &moved);
            }
            app.set_mail_list_revision(app.get_mail_list_revision().wrapping_add(1));
        }
        // A core-event refresh waits while a navigation load runs.
        app.invoke_drain_core_updates();
    });
    let weak = app.as_weak();
    let action_state = state.clone();
    let action_runtime = runtime.clone();
    app.on_drain_action_updates(move || {
        let Some(app) = weak.upgrade() else {
            return;
        };
        while let Ok(result) = action_results.try_recv() {
            let same_view = {
                let mut state = action_state.borrow_mut();
                let work = state.mail_work.as_mut().unwrap();
                for id in &result.ids {
                    work.pending.remove(id);
                }
                if !result.undoable.is_empty() {
                    remember_undo(&mut work.undo, result.undoable.clone());
                }
                let same_view = work.epoch == result.epoch;
                if same_view {
                    for id in &result.completed {
                        state.checked_ids.remove(id);
                    }
                }
                same_view
            };
            if same_view && !result.completed.is_empty() {
                refresh_rows_only(&app, &action_state, &action_runtime);
            }
            if same_view
                && !result.completed.is_empty()
                && let Err(error) =
                    refresh_from_source(&app, &action_state, &action_runtime, true, &result.moved)
            {
                app.set_render_status(UiMessage::detail("Mail refresh failed: {}", error));
                continue;
            }
            match result.error {
                Some(error) => {
                    app.set_render_status(UiMessage::detail("Message action failed: {}", error))
                }
                None if result.deletion_queued => app.set_render_status(UiMessage::plain(
                    "Permanent deletion queued. Mail will disappear after the server confirms.",
                )),
                None if !result.undoable.is_empty() => app.set_render_status(UiMessage::detail(
                    "Mail moved. Press {} to undo.",
                    UNDO_KEYS,
                )),
                None => app.set_render_status(UiMessage::plain("Message action completed.")),
            }
        }
        // Core events accumulated during a batch need only one metadata/list refresh.
        app.invoke_drain_core_updates();
    });
}

/// How the status line names the Undo shortcut, `Shortcuts.undo-mail`.
const UNDO_KEYS: &str = if cfg!(any(target_os = "macos", target_os = "ios")) {
    "⌘Z"
} else {
    "Ctrl+Z"
};

fn remember_undo(stack: &mut Vec<Vec<i64>>, actions: Vec<i64>) {
    stack.push(actions);
    if stack.len() > UNDO_DEPTH {
        stack.remove(0);
    }
}

/// Take back the latest move or deletion to Trash that Undo still holds, and
/// show the mail where it was.
pub(super) fn undo(
    app: &AppWindow,
    state: &Rc<RefCell<InboxState>>,
    runtime: &tokio::runtime::Runtime,
) {
    let (core, actions) = {
        let mut state = state.borrow_mut();
        let Some(core) = state.core.clone() else {
            return;
        };
        let Some(actions) = state.mail_work.as_mut().and_then(|work| work.undo.pop()) else {
            app.set_render_status(UiMessage::plain("Nothing to undo."));
            return;
        };
        (core, actions)
    };
    match runtime.block_on(core.undo_actions(actions)) {
        Ok(0) => app.set_render_status(UiMessage::plain("Nothing to undo.")),
        Ok(_) => {
            app.set_render_status(UiMessage::plain("Move undone."));
            if let Err(error) = refresh_from_source(app, state, runtime, true, &[]) {
                app.set_render_status(UiMessage::detail("Mail refresh failed: {}", error));
            }
        }
        Err(error) => app.set_render_status(UiMessage::detail("Undo failed: {}", error)),
    }
}

pub(super) fn refresh(
    app: &AppWindow,
    state: &Rc<RefCell<InboxState>>,
    runtime: &tokio::runtime::Runtime,
    preserve: bool,
    moved: &[i32],
) -> Result<(), String> {
    // A replacement starts over at the first page.
    let rows = (!preserve).then_some(PAGE_SIZE);
    load(app, state, runtime, preserve, moved, rows)
}

/// Merge up to `rows` rows into the list like any refresh, when new mail
/// filled one before it reached a loaded row.
pub(super) fn refresh_rows(
    app: &AppWindow,
    state: &Rc<RefCell<InboxState>>,
    runtime: &tokio::runtime::Runtime,
    rows: usize,
    moved: &[i32],
) -> Result<(), String> {
    load(app, state, runtime, true, moved, Some(rows))
}

/// Replace the list with up to `rows` rows (at least a page, at most one
/// read), for a tab that returns to a conversation further down.
pub(super) fn reload(
    app: &AppWindow,
    state: &Rc<RefCell<InboxState>>,
    runtime: &tokio::runtime::Runtime,
    rows: usize,
) -> Result<(), String> {
    load(app, state, runtime, false, &[], Some(rows))
}

fn load(
    app: &AppWindow,
    state: &Rc<RefCell<InboxState>>,
    runtime: &tokio::runtime::Runtime,
    preserve: bool,
    moved: &[i32],
    rows: Option<usize>,
) -> Result<(), String> {
    {
        let mut state = state.borrow_mut();
        let request = PageRequest {
            core: state.core.clone().ok_or("mail core is unavailable")?,
            scope: state.scope,
            query: state.query.clone(),
            limit: refresh_limit(rows.unwrap_or(state.messages.len()), &state.query),
        };
        let work = state
            .mail_work
            .as_mut()
            .ok_or("mail workers are unavailable")?;
        work.generation = work.generation.wrapping_add(1);
        if !preserve {
            work.epoch = work.epoch.wrapping_add(1);
            work.moved.clear();
            work.replace = true;
        }
        work.moved.extend(moved);
        work.loading = true;
        work.pages.send_replace(Some((work.generation, request)));
        if !preserve {
            state.messages.clear();
            state.selected_id = None;
            state.next_cursor = None;
        }
    }
    if !preserve {
        app.set_mail_page_loading(true);
        render_current(app, state, runtime)?;
    }
    Ok(())
}

pub(super) fn enqueue(
    state: &Rc<RefCell<InboxState>>,
    core: CoreMailSource,
    operations: Vec<(i32, MailTarget, Operation)>,
) -> Result<(), String> {
    if operations.is_empty() {
        return Err("no message is selected".into());
    }
    if operations.len() > 10_000 {
        return Err("select at most 10000 messages per action".into());
    }
    let mut state = state.borrow_mut();
    let work = state
        .mail_work
        .as_mut()
        .ok_or("mail workers are unavailable")?;
    let ids: Vec<_> = operations.iter().map(|(id, _, _)| *id).collect();
    enqueue_batch(
        &work.actions,
        &mut work.pending,
        &ids,
        ActionRequest {
            core,
            epoch: work.epoch,
            operations,
        },
    )
}

pub(super) fn accepts_background(state: &InboxState, generation: u64) -> bool {
    state
        .mail_work
        .as_ref()
        .is_none_or(|work| !work.loading && work.generation == generation)
}
pub(super) fn generation(state: &InboxState) -> u64 {
    state.mail_work.as_ref().map_or(0, |work| work.generation)
}

/// A navigation load is in flight; its result supersedes a background one.
pub(super) fn loading(state: &InboxState) -> bool {
    state.mail_work.as_ref().is_some_and(|work| work.loading)
}

/// A load that replaces the list is in flight, so the list is empty until it
/// lands.
pub(super) fn replacing(state: &InboxState) -> bool {
    state
        .mail_work
        .as_ref()
        .is_some_and(|work| work.loading && work.replace)
}

pub(super) fn invalidate(state: &mut InboxState) {
    if let Some(work) = state.mail_work.as_mut() {
        work.generation = work.generation.wrapping_add(1);
        work.epoch = work.epoch.wrapping_add(1);
        work.loading = false;
        work.replace = false;
        work.moved.clear();
        work.pages.send_replace(None);
    }
}

async fn collect_results<F, Fut>(
    epoch: u64,
    operations: Vec<(i32, MailTarget, Operation)>,
    perform: F,
) -> ActionResult
where
    F: Fn(MailTarget, Operation) -> Fut,
    Fut: std::future::Future<Output = Result<Vec<i64>, String>>,
{
    let mut result = ActionResult {
        epoch,
        ids: vec![],
        completed: vec![],
        moved: vec![],
        error: None,
        deletion_queued: false,
        undoable: vec![],
    };
    for (id, target, operation) in operations {
        let deletion = operation.queues_permanent_deletion();
        result.ids.push(id);
        let moves = operation.moves();
        let undoable = operation.undoable();
        match perform(target, operation).await {
            Ok(action_ids) => {
                result.deletion_queued |= deletion;
                result.completed.push(id);
                if undoable {
                    result.undoable.extend(action_ids);
                }
                if moves {
                    result.moved.push(id);
                }
            }
            Err(error) => {
                result.error.get_or_insert(error);
            }
        }
    }
    result
}

fn enqueue_batch<T>(
    sender: &tokio::sync::mpsc::Sender<T>,
    pending: &mut HashSet<i32>,
    ids: &[i32],
    request: T,
) -> Result<(), String> {
    if ids.iter().any(|id| pending.contains(id)) {
        return Err("a message action is already pending".into());
    }
    sender
        .try_send(request)
        .map_err(|_| "mail action queue is busy; retry shortly".to_owned())?;
    pending.extend(ids);
    Ok(())
}

pub(super) fn actions_pending(state: &InboxState) -> bool {
    state
        .mail_work
        .as_ref()
        .is_some_and(|work| !work.pending.is_empty())
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn full_queue_rejects_without_reserving_ids_and_duplicate_actions_are_rejected() {
        let (sender, mut receiver) = tokio::sync::mpsc::channel(1);
        let mut pending = HashSet::new();
        enqueue_batch(&sender, &mut pending, &[1, 2], "first").unwrap();
        assert!(enqueue_batch(&sender, &mut pending, &[2], "duplicate").is_err());
        assert!(enqueue_batch(&sender, &mut pending, &[3], "full").is_err());
        assert_eq!(pending, HashSet::from([1, 2]));
        assert_eq!(receiver.try_recv().unwrap(), "first");
        enqueue_batch(&sender, &mut pending, &[3], "retry").unwrap();
        assert_eq!(receiver.try_recv().unwrap(), "retry");
    }

    #[test]
    fn undo_keeps_the_latest_gestures() {
        let mut stack = Vec::new();
        for gesture in 0..(UNDO_DEPTH as i64 + 2) {
            remember_undo(&mut stack, vec![gesture]);
        }
        assert_eq!(stack.len(), UNDO_DEPTH);
        assert_eq!(stack.first(), Some(&vec![2]));
        assert_eq!(stack.last(), Some(&vec![UNDO_DEPTH as i64 + 1]));
    }

    #[test]
    fn refreshes_reread_every_loaded_row_up_to_one_read() {
        assert_eq!(refresh_limit(0, ""), PAGE_SIZE as i64);
        assert_eq!(refresh_limit(PAGE_SIZE + 1, ""), PAGE_SIZE as i64 + 1);
        assert_eq!(refresh_limit(150, ""), 150);
        assert_eq!(refresh_limit(100_000, ""), MAX_REFRESH_ROWS as i64);
        assert_eq!(
            refresh_limit(150, "invoice"),
            MAX_SEARCH_REFRESH_ROWS as i64
        );
    }

    #[tokio::test]
    async fn partial_failure_keeps_failed_ids_and_only_removes_successful_moves() {
        let calls = RefCell::new(Vec::new());
        let result = collect_results(
            7,
            vec![
                (
                    1,
                    MailTarget::Thread(101),
                    Operation::Action("archive".into()),
                ),
                (
                    2,
                    MailTarget::Message {
                        id: 202,
                        thread_id: 102,
                    },
                    Operation::Action("trash".into()),
                ),
                (3, MailTarget::Thread(103), Operation::Action("star".into())),
            ],
            |target, _| {
                calls.borrow_mut().push(target.thread_id());
                async move {
                    if target.thread_id() == 102 {
                        Err("database busy".into())
                    } else {
                        Ok(vec![target.thread_id() * 10])
                    }
                }
            },
        )
        .await;
        assert_eq!(result.epoch, 7);
        assert_eq!(result.ids, vec![1, 2, 3]);
        assert_eq!(result.completed, vec![1, 3]);
        assert_eq!(result.moved, vec![1]);
        // Only the archive can be undone; starring is no move.
        assert_eq!(result.undoable, vec![1010]);
        assert_eq!(result.error.as_deref(), Some("database busy"));
        assert_eq!(*calls.borrow(), vec![101, 102, 103]);
    }

    #[tokio::test]
    async fn waiting_for_a_mutation_does_not_block_the_executor() {
        let gate = Arc::new(tokio::sync::Semaphore::new(0));
        let worker_gate = gate.clone();
        let worker = tokio::spawn(collect_results(
            0,
            vec![(
                1,
                MailTarget::Thread(101),
                Operation::Action("archive".into()),
            )],
            move |_, _| {
                let gate = worker_gate.clone();
                async move {
                    gate.acquire().await.unwrap().forget();
                    Ok(vec![])
                }
            },
        ));
        tokio::task::yield_now().await;
        assert!(!worker.is_finished());
        gate.add_permits(1);
        assert_eq!(worker.await.unwrap().completed, vec![1]);
    }
}
