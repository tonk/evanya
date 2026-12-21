//! Mutt-style save rules: the folders offered in a message's context menu,
//! for all accounts or one. Each line is `from: text | subject: text => folder`.
//! Import accepts that text or a Mutt file of `save-hook` lines.

use std::{
    cell::{Cell, RefCell},
    rc::Rc,
};

use evanya_core::models::{MAX_SAVE_RULES, SaveRule, Settings, save_rule_problem};
use slint::{ComponentHandle, ModelRc, SharedString, VecModel};

use crate::{
    AppWindow, InboxState, SaveTarget,
    ui_message::{UiMessage, translated},
};

/// At most this many folders fit in a native context menu.
const MAX_SUGGESTIONS: usize = 4;

#[derive(Clone, Debug, PartialEq, Eq)]
struct FolderChoice {
    id: i64,
    account_id: i64,
    label: String,
    path: String,
}

fn fold(text: &str) -> String {
    text.trim().to_lowercase()
}

fn contains(haystack: &str, needle: &str) -> bool {
    fold(haystack).contains(&fold(needle))
}

/// The folders of one account, in sidebar order, with their full paths.
fn folder_choices(state: &InboxState, account_id: i64) -> Vec<FolderChoice> {
    let mailboxes = &state.mailboxes;
    let parents: std::collections::HashMap<i64, (&str, i64)> = mailboxes
        .iter()
        .filter(|mailbox| !mailbox.is_account && mailbox.account_id == account_id)
        .map(|mailbox| {
            (
                mailbox.folder_id,
                (mailbox.label.as_str(), mailbox.parent_folder_id),
            )
        })
        .collect();
    let path = |folder_id: i64| {
        let mut names = Vec::new();
        let mut next = folder_id;
        while let Some((label, parent)) = parents.get(&next) {
            names.push(*label);
            if names.len() > 32 {
                break;
            }
            next = *parent;
        }
        names.reverse();
        names.join(" › ")
    };
    mailboxes
        .iter()
        .filter(|mailbox| {
            !mailbox.is_account
                && mailbox.account_id == account_id
                && mailbox.folder_id >= 0
                && mailbox.is_selectable
                && !(mailbox.is_standard && matches!(mailbox.label.as_str(), "Sent" | "Drafts"))
        })
        .map(|mailbox| FolderChoice {
            id: mailbox.folder_id,
            account_id,
            label: mailbox.label.clone(),
            path: path(mailbox.folder_id),
        })
        .collect()
}

/// Which of an account's folders a rule names: its name first, then its full
/// path, then the last part of the path.
fn resolve<'a>(folder: &str, choices: &'a [FolderChoice]) -> Option<&'a FolderChoice> {
    let needle = fold(folder);
    choices
        .iter()
        .find(|choice| fold(&choice.label) == needle)
        .or_else(|| choices.iter().find(|choice| fold(&choice.path) == needle))
        .or_else(|| {
            choices
                .iter()
                .find(|choice| choice.path.split(" › ").any(|part| fold(part) == needle))
        })
}

fn matches(rule: &SaveRule, sender: &str, address: &str, subject: &str) -> bool {
    let sender_ok = rule.sender.trim().is_empty()
        || contains(sender, &rule.sender)
        || contains(address, &rule.sender);
    let subject_ok = rule.subject.trim().is_empty() || contains(subject, &rule.subject);
    sender_ok && subject_ok
}

/// Account rules come first, then the global ones; duplicates are shown once.
fn suggestions(
    account_rules: &[SaveRule],
    global_rules: &[SaveRule],
    choices: &[FolderChoice],
    sender: &str,
    address: &str,
    subject: &str,
) -> Vec<FolderChoice> {
    let mut found: Vec<FolderChoice> = Vec::new();
    for rule in account_rules.iter().chain(global_rules) {
        if save_rule_problem(rule).is_some() || !matches(rule, sender, address, subject) {
            continue;
        }
        if let Some(choice) = resolve(&rule.folder, choices)
            && !found.iter().any(|existing| existing.id == choice.id)
        {
            found.push(choice.clone());
            if found.len() == MAX_SUGGESTIONS {
                break;
            }
        }
    }
    found
}

/// The folders to offer in a message's context menu.
pub(super) fn targets(state: &Rc<RefCell<InboxState>>, message_id: i32) -> Vec<SaveTarget> {
    let (account_id, sender, address, subject, current_folder) = {
        let state = state.borrow();
        let Some(message) = state
            .messages
            .iter()
            .find(|message| message.id == message_id)
        else {
            return Vec::new();
        };
        (
            message.account_id,
            message.sender.clone(),
            message.address.clone(),
            message.subject.clone(),
            message.folder.clone(),
        )
    };
    if account_id <= 0 {
        return Vec::new();
    }
    let (ready, global_rules, account_rules) = {
        let state = state.borrow();
        let account_rules = state
            .account_configs
            .iter()
            .find(|config| config.id == account_id)
            .map(|config| config.settings.save_rules.clone())
            .unwrap_or_default();
        (
            state.core.is_some(),
            state.save_rules.clone(),
            account_rules,
        )
    };
    if !ready {
        return Vec::new();
    }
    let choices = folder_choices(&state.borrow(), account_id);
    suggestions(
        &account_rules,
        &global_rules,
        &choices,
        &sender,
        &address,
        &subject,
    )
    .into_iter()
    .filter(|choice| {
        fold(&choice.label) != fold(&current_folder) && fold(&choice.path) != fold(&current_folder)
    })
    .map(|choice| SaveTarget {
        label: choice.path.into(),
        account_id: choice.account_id as i32,
        folder_id: choice.id as i32,
    })
    .collect()
}

/// The rules as the text field shows them.
pub(crate) fn to_text(rules: &[SaveRule]) -> String {
    rules
        .iter()
        .map(|rule| {
            let mut conditions = Vec::new();
            if !rule.sender.trim().is_empty() {
                conditions.push(format!("from: {}", rule.sender.trim()));
            }
            if !rule.subject.trim().is_empty() {
                conditions.push(format!("subject: {}", rule.subject.trim()));
            }
            format!("{} => {}", conditions.join(" | "), rule.folder.trim())
        })
        .collect::<Vec<_>>()
        .join("\n")
}

/// Read the text field. Blank lines and lines starting with `#` are ignored.
fn parse(text: &str) -> Result<Vec<SaveRule>, (usize, &'static str)> {
    let mut rules = Vec::new();
    for (index, line) in text.lines().enumerate() {
        let line = line.trim();
        if line.is_empty() || line.starts_with('#') {
            continue;
        }
        if rules.len() >= MAX_SAVE_RULES {
            return Err((index + 1, "a list is limited to 200 rules"));
        }
        let Some((left, folder)) = line.split_once("=>") else {
            return Err((
                index + 1,
                "a rule is written as from: text | subject: text => folder",
            ));
        };
        let (mut sender, mut subject) = (String::new(), String::new());
        for part in left.split('|') {
            let part = part.trim();
            let Some((field, value)) = part.split_once(':') else {
                return Err((
                    index + 1,
                    "a condition is written as from: text or subject: text",
                ));
            };
            let value = value.trim();
            if value.is_empty() {
                return Err((index + 1, "a condition needs text"));
            }
            match field.trim().to_ascii_lowercase().as_str() {
                "from" | "sender" if sender.is_empty() => sender = value.to_owned(),
                "subject" if subject.is_empty() => subject = value.to_owned(),
                "from" | "sender" => {
                    return Err((index + 1, "a rule has one from condition"));
                }
                "subject" => return Err((index + 1, "a rule has one subject condition")),
                _ => return Err((index + 1, "a condition is from: or subject:")),
            }
        }
        let rule = SaveRule {
            sender,
            subject,
            folder: folder.trim().to_owned(),
        };
        if let Some(problem) = save_rule_problem(&rule) {
            return Err((index + 1, problem));
        }
        rules.push(rule);
    }
    Ok(rules)
}

fn problem_message(problem: &str) -> UiMessage {
    match problem {
        "a rule needs a sender or a subject" => {
            UiMessage::plain("a rule needs a sender or a subject")
        }
        "a rule needs a folder" => UiMessage::plain("a rule needs a folder"),
        "a rule is limited to 900 characters" => {
            UiMessage::plain("a rule is limited to 900 characters")
        }
        "a list is limited to 200 rules" => UiMessage::plain("a list is limited to 200 rules"),
        "this file has no save rules Evanya can use" => {
            UiMessage::plain("this file has no save rules Evanya can use")
        }
        "the rules file is larger than 1 MB" => {
            UiMessage::plain("the rules file is larger than 1 MB")
        }
        "Importing a rules file needs the desktop app." => {
            UiMessage::plain("Importing a rules file needs the desktop app.")
        }
        "a rule is written as from: text | subject: text => folder" => {
            UiMessage::plain("a rule is written as from: text | subject: text => folder")
        }
        "a condition is written as from: text or subject: text" => {
            UiMessage::plain("a condition is written as from: text or subject: text")
        }
        "a condition needs text" => UiMessage::plain("a condition needs text"),
        "a rule has one from condition" => UiMessage::plain("a rule has one from condition"),
        "a rule has one subject condition" => UiMessage::plain("a rule has one subject condition"),
        "a condition is from: or subject:" => UiMessage::plain("a condition is from: or subject:"),
        _ => UiMessage::plain("a rule is written as from: text | subject: text => folder"),
    }
}

const MAX_RULES_FILE_BYTES: u64 = 1024 * 1024;
const MAX_PATTERN_EXPANSIONS: usize = 32;

#[derive(Debug)]
enum ImportProblem {
    Line(usize, &'static str),
    Message(&'static str),
}

fn looks_like_mutt(text: &str) -> bool {
    joined_mutt_lines(text).iter().any(|line| {
        let line = line.trim();
        line.starts_with("save-hook") || line.starts_with("unhook")
    })
}

fn joined_mutt_lines(text: &str) -> Vec<String> {
    let mut lines = Vec::new();
    let mut current = String::new();
    for line in text.lines() {
        if let Some(prefix) = line.strip_suffix('\\') {
            current.push_str(prefix);
            current.push(' ');
        } else {
            current.push_str(line);
            lines.push(std::mem::take(&mut current));
        }
    }
    if !current.is_empty() {
        lines.push(current);
    }
    lines
}

fn unquote_token(token: &str) -> &str {
    let token = token.trim();
    let bytes = token.as_bytes();
    if token.len() >= 2
        && ((bytes[0] == b'\'' && bytes[token.len() - 1] == b'\'')
            || (bytes[0] == b'"' && bytes[token.len() - 1] == b'"'))
    {
        &token[1..token.len() - 1]
    } else {
        token
    }
}

/// The next Mutt argument: a quoted string, optionally after `+`, `=` or `!`.
fn next_mutt_token(input: &str) -> Option<(&str, &str)> {
    let input = input.trim_start();
    if input.is_empty() {
        return None;
    }
    let bytes = input.as_bytes();
    let mut quote_at = 0;
    if matches!(bytes[0], b'+' | b'=' | b'!') {
        quote_at = 1;
    }
    if quote_at < bytes.len() && matches!(bytes[quote_at], b'\'' | b'"') {
        let quote = bytes[quote_at];
        let mut end = quote_at + 1;
        while end < bytes.len() && bytes[end] != quote {
            end += 1;
        }
        if end < bytes.len() {
            end += 1;
        }
        return Some((&input[..end], &input[end..]));
    }
    let end = input.find(char::is_whitespace).unwrap_or(input.len());
    Some((&input[..end], &input[end..]))
}

fn split_mutt_args(rest: &str) -> Option<(String, String)> {
    let (pattern, rest) = next_mutt_token(rest)?;
    let (mailbox, _) = next_mutt_token(rest)?;
    Some((pattern.to_owned(), mailbox.to_owned()))
}

fn take_pattern_arg(input: &str) -> Option<(String, &str)> {
    let input = input.trim_start();
    if input.is_empty() {
        return None;
    }
    let bytes = input.as_bytes();
    if matches!(bytes[0], b'\'' | b'"') {
        let quote = bytes[0];
        let mut end = 1;
        while end < bytes.len() && bytes[end] != quote {
            end += 1;
        }
        if end < bytes.len() {
            end += 1;
        }
        return Some((input[..end].to_owned(), &input[end..]));
    }
    let end = input.find(char::is_whitespace).unwrap_or(input.len());
    Some((input[..end].to_owned(), &input[end..]))
}

/// `~f` and `~s` arguments. Any other Mutt condition means Evanya cannot
/// express the hook, so the line is skipped.
fn mutt_conditions(pattern: &str) -> Option<(Option<String>, Option<String>)> {
    let mut rest = unquote_token(pattern).trim();
    let mut sender = None;
    let mut subject = None;
    while !rest.is_empty() {
        rest = rest.trim_start();
        let field = if rest.starts_with("~f") {
            b'f'
        } else if rest.starts_with("~s") {
            b's'
        } else {
            return None;
        };
        rest = rest[2..].trim_start();
        let (argument, next) = take_pattern_arg(rest)?;
        rest = next;
        match field {
            b'f' if sender.is_none() => sender = Some(argument),
            b's' if subject.is_none() => subject = Some(argument),
            _ => return None,
        }
    }
    if sender.is_none() && subject.is_none() {
        None
    } else {
        Some((sender, subject))
    }
}

fn mutt_folder(mailbox: &str) -> String {
    let mailbox = mailbox.trim();
    let mailbox = mailbox
        .strip_prefix('+')
        .or_else(|| mailbox.strip_prefix('='))
        .or_else(|| mailbox.strip_prefix('!'))
        .unwrap_or(mailbox);
    unquote_token(mailbox).trim().replace('/', " › ")
}

fn cartesian(left: &[String], right: &[String]) -> Option<Vec<String>> {
    let mut out = Vec::new();
    for first in left {
        for second in right {
            out.push(format!("{first}{second}"));
            if out.len() > MAX_PATTERN_EXPANSIONS {
                return None;
            }
        }
    }
    Some(out)
}

fn expand_atom(chars: &[char], index: &mut usize) -> Option<Vec<String>> {
    let current = *chars.get(*index)?;
    if current == '\\' {
        *index += 1;
        let escaped = *chars.get(*index)?;
        *index += 1;
        return Some(vec![escaped.to_string()]);
    }
    if current == '(' {
        *index += 1;
        let mut alternatives = Vec::new();
        loop {
            alternatives.extend(expand_seq(chars, index, Some(')'))?);
            match chars.get(*index) {
                Some('|') => *index += 1,
                Some(')') => {
                    *index += 1;
                    break;
                }
                _ => return None,
            }
        }
        if alternatives.len() > MAX_PATTERN_EXPANSIONS {
            return None;
        }
        return Some(alternatives);
    }
    if current == '.' && chars.get(*index + 1) == Some(&'*') {
        *index += 2;
        return Some(vec![String::new()]);
    }
    if matches!(current, '^' | '$') {
        *index += 1;
        return Some(vec![String::new()]);
    }
    if matches!(current, '*' | '+' | '[' | ']' | '{' | '}' | '|' | ')') {
        return None;
    }
    *index += 1;
    Some(vec![current.to_string()])
}

fn expand_seq(chars: &[char], index: &mut usize, stop: Option<char>) -> Option<Vec<String>> {
    let mut values = vec![String::new()];
    while let Some(&current) = chars.get(*index) {
        if Some(current) == stop || (stop == Some(')') && current == '|') {
            break;
        }
        let mut atom = expand_atom(chars, index)?;
        if chars.get(*index) == Some(&'?') {
            *index += 1;
            atom.insert(0, String::new());
        }
        values = cartesian(&values, &atom)?;
    }
    Some(values)
}

/// Turn a Mutt regular expression into the substrings Evanya can match.
fn expand_literals(pattern: &str) -> Option<Vec<String>> {
    let pattern = unquote_token(pattern);
    let chars: Vec<char> = pattern.chars().collect();
    let mut index = 0;
    let values = expand_seq(&chars, &mut index, None)?;
    if index != chars.len() {
        return None;
    }
    let mut unique = Vec::new();
    for value in values {
        let value = value.trim().to_owned();
        if !value.is_empty() && !unique.iter().any(|seen| seen == &value) {
            unique.push(value);
        }
    }
    if unique.is_empty() {
        None
    } else {
        Some(unique)
    }
}

fn push_rule(rules: &mut Vec<SaveRule>, rule: SaveRule, line: usize) -> Result<(), ImportProblem> {
    if save_rule_problem(&rule).is_some() {
        return Ok(());
    }
    if rules.iter().any(|existing| existing == &rule) {
        return Ok(());
    }
    if rules.len() >= MAX_SAVE_RULES {
        return Err(ImportProblem::Line(line, "a list is limited to 200 rules"));
    }
    rules.push(rule);
    Ok(())
}

fn parse_mutt(text: &str) -> Result<Vec<SaveRule>, ImportProblem> {
    let mut rules = Vec::new();
    for (index, line) in joined_mutt_lines(text).into_iter().enumerate() {
        let line_text = line.trim();
        if line_text.is_empty() || line_text.starts_with('#') {
            continue;
        }
        let Some(rest) = line_text.strip_prefix("save-hook") else {
            continue;
        };
        if !(rest.is_empty() || rest.starts_with(|c: char| c.is_whitespace())) {
            continue;
        }
        let Some((pattern, mailbox)) = split_mutt_args(rest) else {
            continue;
        };
        if mutt_folder(&mailbox).is_empty() {
            continue;
        }
        let Some((sender_pattern, subject_pattern)) = mutt_conditions(&pattern) else {
            continue;
        };
        let senders = match sender_pattern {
            Some(pattern) => match expand_literals(&pattern) {
                Some(values) => values,
                None => continue,
            },
            None => vec![String::new()],
        };
        let subjects = match subject_pattern {
            Some(pattern) => match expand_literals(&pattern) {
                Some(values) => values,
                None => continue,
            },
            None => vec![String::new()],
        };
        let folder = mutt_folder(&mailbox);
        for sender in &senders {
            for subject in &subjects {
                push_rule(
                    &mut rules,
                    SaveRule {
                        sender: sender.clone(),
                        subject: subject.clone(),
                        folder: folder.clone(),
                    },
                    index + 1,
                )?;
            }
        }
    }
    if rules.is_empty() {
        Err(ImportProblem::Message(
            "this file has no save rules Evanya can use",
        ))
    } else {
        Ok(rules)
    }
}

/// Read an imported file: Evanya rule text, or Mutt `save-hook` lines.
fn parse_import(text: &str) -> Result<Vec<SaveRule>, ImportProblem> {
    if looks_like_mutt(text) {
        parse_mutt(text)
    } else {
        parse(text).map_err(|(line, problem)| ImportProblem::Line(line, problem))
    }
}

fn merge_rules(
    existing: Vec<SaveRule>,
    imported: Vec<SaveRule>,
) -> Result<Vec<SaveRule>, &'static str> {
    let mut rules = existing;
    for rule in imported {
        if rules.iter().any(|seen| seen == &rule) {
            continue;
        }
        if rules.len() >= MAX_SAVE_RULES {
            return Err("a list is limited to 200 rules");
        }
        rules.push(rule);
    }
    Ok(rules)
}

fn show_import_problem(app: &AppWindow, problem: ImportProblem) {
    match problem {
        ImportProblem::Line(line, problem) => {
            let line = translated(app, &UiMessage::detail("Line {}", line.to_string()));
            let problem = translated(app, &problem_message(problem));
            app.set_save_rules_error(format!("{line}: {problem}").into());
        }
        ImportProblem::Message(problem) => {
            app.set_save_rules_error(translated(app, &problem_message(problem)));
        }
    }
}

fn apply_imported_text(app: &AppWindow, text: &str) {
    let imported = match parse_import(text) {
        Ok(rules) => rules,
        Err(problem) => {
            show_import_problem(app, problem);
            return;
        }
    };
    let existing = parse(&app.get_save_rules_text()).unwrap_or_default();
    match merge_rules(existing, imported) {
        Ok(rules) => {
            app.set_save_rules_text(to_text(&rules).into());
            app.set_save_rules_error("".into());
            app.set_save_rules_saved(false);
        }
        Err(problem) => {
            app.set_save_rules_error(translated(app, &problem_message(problem)));
        }
    }
}

/// The account a choice in "Applies to" names: none for all accounts.
fn account_at(state: &InboxState, index: i32) -> Option<i64> {
    let index = usize::try_from(index).ok()?.checked_sub(1)?;
    state
        .connected_accounts
        .get(index)
        .map(|account| account.id)
}

fn folder_hint(app: &AppWindow, state: &InboxState, account_id: Option<i64>) -> SharedString {
    let ids: Vec<i64> = match account_id {
        Some(id) => vec![id],
        None => state.connected_accounts.iter().map(|a| a.id).collect(),
    };
    let mut folders: Vec<String> = Vec::new();
    for id in ids {
        for choice in folder_choices(state, id) {
            if !folders
                .iter()
                .any(|shown| fold(shown) == fold(&choice.path))
            {
                folders.push(choice.path);
            }
        }
    }
    folders.sort_by_key(|path| fold(path));
    folders.truncate(12);
    if folders.is_empty() {
        translated(app, &UiMessage::plain("No folders are available yet."))
    } else {
        translated(
            app,
            &UiMessage::detail("Folder names: {}.", folders.join(", ")),
        )
    }
}

/// Show the rules and folder names for the chosen scope.
fn show(app: &AppWindow, state: &Rc<RefCell<InboxState>>) {
    let index = app.get_save_rules_scope_index();
    let state_ref = state.borrow();
    let account_id = account_at(&state_ref, index);
    let rules = match account_id {
        Some(id) => state_ref
            .account_configs
            .iter()
            .find(|config| config.id == id)
            .map(|config| config.settings.save_rules.clone())
            .unwrap_or_default(),
        None => state_ref.save_rules.clone(),
    };
    app.set_save_rules_text(to_text(&rules).into());
    app.set_save_rules_hint(folder_hint(app, &state_ref, account_id));
    app.set_save_rules_error("".into());
}

/// Offer "All accounts" and every account under "Applies to".
pub(crate) fn refresh_scopes(app: &AppWindow, state: &InboxState) {
    let mut scopes: Vec<SharedString> = vec![translated(app, &UiMessage::plain("All accounts"))];
    scopes.extend(state.connected_accounts.iter().map(|account| {
        let name = crate::mail::account_name(account.id)
            .or_else(|| account.display_name.clone())
            .unwrap_or_else(|| account.email.clone());
        SharedString::from(format!("{name} ({})", account.email))
    }));
    if app.get_save_rules_scope_index() as usize >= scopes.len() {
        app.set_save_rules_scope_index(0);
    }
    app.set_save_rules_scopes(ModelRc::new(VecModel::from(scopes)));
    app.set_save_rules_hint(folder_hint(
        app,
        state,
        account_at(state, app.get_save_rules_scope_index()),
    ));
}

pub(crate) fn register(
    app: &AppWindow,
    state: &Rc<RefCell<InboxState>>,
    runtime: &Rc<tokio::runtime::Runtime>,
) {
    let app_weak = app.as_weak();
    let state_for_select = Rc::clone(state);
    app.on_select_save_rules_scope(move |index| {
        let Some(app) = app_weak.upgrade() else {
            return;
        };
        app.set_save_rules_scope_index(index);
        show(&app, &state_for_select);
    });

    let app_weak = app.as_weak();
    let state_for_save = Rc::clone(state);
    let runtime_for_save = Rc::clone(runtime);
    app.on_save_save_rules(move |index, text| {
        let Some(app) = app_weak.upgrade() else {
            return;
        };
        let rules = match parse(&text) {
            Ok(rules) => rules,
            Err((line, problem)) => {
                let line = translated(&app, &UiMessage::detail("Line {}", line.to_string()));
                let problem = translated(&app, &problem_message(problem));
                app.set_save_rules_error(format!("{line}: {problem}").into());
                return;
            }
        };
        let (core, account_id) = {
            let state = state_for_save.borrow();
            (state.core.clone(), account_at(&state, index))
        };
        let Some(core) = core else {
            return;
        };
        let saved = match account_id {
            Some(account_id) => {
                let result = runtime_for_save
                    .block_on(core.set_account_save_rules(account_id, rules.clone()));
                if result.is_ok() {
                    let mut state = state_for_save.borrow_mut();
                    if let Some(config) = state
                        .account_configs
                        .iter_mut()
                        .find(|config| config.id == account_id)
                    {
                        config.settings.save_rules = rules;
                    }
                }
                result
            }
            None => {
                let saved = runtime_for_save
                    .block_on(core.update_settings({
                        let rules = rules.clone();
                        move |settings: &mut Settings| settings.save_rules = rules
                    }))
                    .map(|_| ());
                if saved.is_ok() {
                    state_for_save.borrow_mut().save_rules = rules;
                }
                saved
            }
        };
        match saved {
            Ok(()) => {
                app.set_save_rules_error("".into());
                show(&app, &state_for_save);
                app.set_save_rules_saved(true);
            }
            Err(error) => app.set_save_rules_error(error.into()),
        }
    });

    let app_weak = app.as_weak();
    #[cfg(desktop)]
    {
        let runtime_for_import = Rc::clone(runtime);
        let picking = Rc::new(Cell::new(false));
        app.on_import_save_rules(move || {
            let Some(app) = app_weak.upgrade() else {
                return;
            };
            if picking.replace(true) {
                return;
            }
            let title = translated(&app, &UiMessage::plain("Import a rules file")).to_string();
            // The portal picker needs the runtime: rfd's blocking dialog
            // panics on the UI thread, which has no Tokio context.
            let request: crate::documents::DocumentFuture<Option<String>> = Box::pin(async move {
                let mut dialog = rfd::AsyncFileDialog::new().set_title(title);
                if let Some(home) = std::env::var_os("HOME") {
                    let mutt = std::path::PathBuf::from(home).join(".mutt");
                    if mutt.is_dir() {
                        dialog = dialog.set_directory(mutt);
                    }
                }
                let Some(file) = dialog.pick_file().await else {
                    return Ok(None);
                };
                if std::fs::metadata(file.path())
                    .map_err(|error| error.to_string())?
                    .len()
                    > MAX_RULES_FILE_BYTES
                {
                    return Err("the rules file is larger than 1 MB".into());
                }
                let text = String::from_utf8(file.read().await)
                    .map_err(|_| "the rules file is not UTF-8".to_string())?;
                Ok(Some(text))
            });
            let app_weak = app.as_weak();
            let picking = Rc::clone(&picking);
            crate::documents::run_request(&runtime_for_import, request, move |picked| {
                picking.set(false);
                let Some(app) = app_weak.upgrade() else {
                    return;
                };
                match picked {
                    Ok(None) => {}
                    Ok(Some(text)) => apply_imported_text(&app, &text),
                    Err(error) if error == "the rules file is larger than 1 MB" => {
                        app.set_save_rules_error(translated(
                            &app,
                            &UiMessage::plain("the rules file is larger than 1 MB"),
                        ));
                    }
                    Err(error) => {
                        app.set_save_rules_error(translated(
                            &app,
                            &UiMessage::detail("Could not read the rules file: {}", error),
                        ));
                    }
                }
            });
        });
    }
    #[cfg(not(desktop))]
    {
        app.on_import_save_rules(move || {
            let Some(app) = app_weak.upgrade() else {
                return;
            };
            app.set_save_rules_error(translated(
                &app,
                &UiMessage::plain("Importing a rules file needs the desktop app."),
            ));
        });
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn rule(sender: &str, subject: &str, folder: &str) -> SaveRule {
        SaveRule {
            sender: sender.into(),
            subject: subject.into(),
            folder: folder.into(),
        }
    }

    fn choices() -> Vec<FolderChoice> {
        vec![
            FolderChoice {
                id: 7,
                account_id: 1,
                label: "Inbox".into(),
                path: "Inbox".into(),
            },
            FolderChoice {
                id: 8,
                account_id: 1,
                label: "News".into(),
                path: "Work › News".into(),
            },
            FolderChoice {
                id: 9,
                account_id: 1,
                label: "Bills".into(),
                path: "Work › Bills".into(),
            },
        ]
    }

    #[test]
    fn account_rules_come_before_global_rules() {
        let choices = choices();
        let found = suggestions(
            &[rule("news@example.com", "", "Bills")],
            &[rule("news@example.com", "", "News")],
            &choices,
            "Newsletter",
            "news@example.com",
            "Weekly",
        );
        assert_eq!(found.iter().map(|c| c.id).collect::<Vec<_>>(), vec![9, 8]);
    }

    #[test]
    fn both_conditions_must_match() {
        let choices = choices();
        let found = suggestions(
            &[rule("news@example.com", "invoice", "Bills")],
            &[],
            &choices,
            "Newsletter",
            "news@example.com",
            "Weekly",
        );
        assert!(found.is_empty());
    }

    #[test]
    fn a_folder_is_found_by_name_or_path() {
        let choices = choices();
        let found = suggestions(
            &[rule("", "weekly", "work › news")],
            &[],
            &choices,
            "Newsletter",
            "news@example.com",
            "Weekly report",
        );
        assert_eq!(found.iter().map(|c| c.id).collect::<Vec<_>>(), vec![8]);
    }

    #[test]
    fn text_round_trips() {
        let rules = vec![
            rule("news@example.com", "", "News"),
            rule("", "invoice", "Work › Bills"),
        ];
        let text = to_text(&rules);
        assert_eq!(parse(&text).unwrap(), rules);
    }

    #[test]
    fn invalid_lines_name_their_number() {
        assert_eq!(
            parse("from: a => News\nsubject => Bills"),
            Err((2, "a condition is written as from: text or subject: text"))
        );
        assert_eq!(
            parse("# comment\nfrom: a =>"),
            Err((2, "a rule needs a folder"))
        );
    }

    #[test]
    fn mutt_from_hooks_become_substring_rules() {
        let text = r#"
# comment
save-hook	'~t ".*@nijmegen\.nl"'	+'Clienten/Gemeente Nijmegen'
save-hook	'~f ".*@nijmegen\.nl"'	+'Clienten/Gemeente Nijmegen'
save-hook	'~f repo_ansible@tonkersten\.com'	+'Ansible'
save-hook	'~A'	+
"#;
        let rules = parse_import(text).unwrap();
        assert_eq!(
            rules,
            vec![
                rule("@nijmegen.nl", "", "Clienten › Gemeente Nijmegen"),
                rule("repo_ansible@tonkersten.com", "", "Ansible"),
            ]
        );
    }

    #[test]
    fn mutt_alternatives_are_written_out() {
        let text = r#"
save-hook	'~f "(ad|thiers)@atcomputing\.nl"'	+'AT_Intern/Ad'
save-hook	'~f "d(ennis|\.?kruyt)@atcomputing\.nl"'	+'AT_Intern/Dennis'
save-hook '~f "a.vanvelzen@(5|vijf)hart.nl"'	+'Vijfhart/Alice van Velzen'
"#;
        let rules = parse_import(text).unwrap();
        assert_eq!(
            rules,
            vec![
                rule("ad@atcomputing.nl", "", "AT_Intern › Ad"),
                rule("thiers@atcomputing.nl", "", "AT_Intern › Ad"),
                rule("dennis@atcomputing.nl", "", "AT_Intern › Dennis"),
                rule("dkruyt@atcomputing.nl", "", "AT_Intern › Dennis"),
                rule("d.kruyt@atcomputing.nl", "", "AT_Intern › Dennis"),
                rule("a.vanvelzen@5hart.nl", "", "Vijfhart › Alice van Velzen"),
                rule("a.vanvelzen@vijfhart.nl", "", "Vijfhart › Alice van Velzen"),
            ]
        );
    }

    #[test]
    fn imported_rules_join_the_current_list() {
        let existing = parse("from: news@example.com => News").unwrap();
        let imported =
            parse_import("from: news@example.com => News\nsubject: invoice => Bills").unwrap();
        assert_eq!(
            merge_rules(existing, imported).unwrap(),
            vec![
                rule("news@example.com", "", "News"),
                rule("", "invoice", "Bills"),
            ]
        );
    }

    #[test]
    fn a_file_without_usable_hooks_is_rejected() {
        assert!(matches!(
            parse_import("save-hook '~t \"a@example.com\"' '+News'\nsave-hook '~A' +\n"),
            Err(ImportProblem::Message(
                "this file has no save rules Evanya can use"
            ))
        ));
    }
}
