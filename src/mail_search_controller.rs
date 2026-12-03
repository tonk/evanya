//! The advanced search dialog ("Search messages…" on a folder or an account).
//! The dialog edits Thunderbird-style rules; running it turns them into an
//! ordinary search query (see `evanya_core::search`), so the results behave
//! like any other search: in the message list, in tabs and across pages.
use crate::mail_scope::{Scope, StandardMailbox};
use crate::{AppWindow, MailSearchRule, MailSearchUi};
use evanya_core::search::{MailboxScope, Rule, RuleField, STATUS_VALUES, advanced_query};
use slint::{ComponentHandle, Model, ModelRc, VecModel};
use std::{cell::Cell, rc::Rc, time::Duration};

/// Index of `RuleField::Status` in the dialog's field list.
const STATUS_FIELD: i32 = 11;

/// What the dialog searches: an account, and a folder in it unless the
/// account as a whole was chosen.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct SearchTarget {
    pub account_id: i64,
    pub folder_id: Option<i64>,
    /// The mailbox to show while searching: the folder's own sidebar row,
    /// or the account's inbox.
    pub scope: Scope,
}

/// Why the rules cannot be searched.
#[derive(Clone, Debug, PartialEq, Eq)]
enum RuleError {
    Date,
    Number,
    Empty,
    /// The pattern, and why it does not compile.
    Regex(String),
}

impl RuleError {
    /// `MailSearchUi.error` and `error-detail` for this error.
    fn code(&self) -> (i32, String) {
        match self {
            Self::Date => (1, String::new()),
            Self::Number => (2, String::new()),
            Self::Empty => (3, String::new()),
            Self::Regex(detail) => (4, detail.clone()),
        }
    }
}

fn default_rule() -> MailSearchRule {
    MailSearchRule {
        field: 0,
        op: 0,
        value: Default::default(),
    }
}

/// The rule a dialog row describes. `Ok(None)` is a text row left empty,
/// which is skipped rather than searched for.
fn rule_of(row: &MailSearchRule) -> Result<Option<Rule>, RuleError> {
    let field = usize::try_from(row.field)
        .ok()
        .and_then(|index| RuleField::ALL.get(index).copied())
        .unwrap_or(RuleField::Subject);
    let op = usize::try_from(row.op)
        .ok()
        .and_then(|index| field.ops().get(index).copied())
        .unwrap_or(field.ops()[0]);
    let value = match field {
        RuleField::Status => row
            .value
            .parse::<usize>()
            .ok()
            .and_then(|index| STATUS_VALUES.get(index))
            .copied()
            .unwrap_or(STATUS_VALUES[0])
            .to_owned(),
        _ => row.value.to_string(),
    };
    match Rule::new(field, op, &value) {
        Some(rule) => Ok(Some(rule)),
        None => match field {
            RuleField::Date => Err(RuleError::Date),
            RuleField::Age | RuleField::Size => Err(RuleError::Number),
            _ if op.is_regex() && !value.is_empty() => Err(RuleError::Regex(
                evanya_core::search::regex(&value)
                    .err()
                    .map(|error| regex_error_line(&error))
                    .unwrap_or(value),
            )),
            _ => Ok(None),
        },
    }
}

/// The last line of a regex error: the `regex` crate first repeats the
/// pattern with a pointer, which a one-line message cannot show.
fn regex_error_line(error: &impl std::fmt::Display) -> String {
    let text = error.to_string();
    text.lines()
        .rev()
        .find(|line| !line.trim().is_empty())
        .map(|line| line.trim().trim_start_matches("error: ").to_owned())
        .unwrap_or(text)
}

/// The search query for the dialog's rows, or why there is none.
fn query_of(
    rows: &[MailSearchRule],
    target: SearchTarget,
    subfolders: bool,
    match_any: bool,
) -> Result<String, RuleError> {
    let mut rules = Vec::new();
    for row in rows {
        if let Some(rule) = rule_of(row)? {
            rules.push(rule);
        }
    }
    if rules.is_empty() {
        return Err(RuleError::Empty);
    }
    let mailbox = match target.folder_id {
        Some(id) => MailboxScope::Folder { id, subfolders },
        None => MailboxScope::Account {
            id: target.account_id,
            subfolders,
        },
    };
    Ok(advanced_query(mailbox, match_any, &rules))
}

/// The row after choosing another field. Text carries over between text
/// fields; anything else starts empty, and a status starts at the first.
fn with_field(row: &MailSearchRule, field: i32) -> MailSearchRule {
    const LAST_TEXT_FIELD: i32 = 7;
    let value = if row.field <= LAST_TEXT_FIELD && field <= LAST_TEXT_FIELD {
        row.value.clone()
    } else if field == STATUS_FIELD {
        "0".into()
    } else {
        Default::default()
    };
    MailSearchRule {
        field,
        op: 0,
        value,
    }
}

/// Wire the dialog. `run` receives what to search and the query once the
/// rules are valid; the dialog is closed by then.
pub(crate) fn register(app: &AppWindow, run: impl Fn(&AppWindow, SearchTarget, String) + 'static) {
    let ui = app.global::<MailSearchUi>();
    let rules = Rc::new(VecModel::from(vec![default_rule()]));
    ui.set_rules(ModelRc::from(rules.clone()));
    let target = Rc::new(Cell::new(None::<SearchTarget>));

    // Reopening keeps the last rules, so a search can be refined.
    let app_weak = app.as_weak();
    let target_for_show = Rc::clone(&target);
    ui.on_show(move |account_id, folder_id, name, scope| {
        let Some(app) = app_weak.upgrade() else {
            return;
        };
        let account_id = i64::from(account_id);
        let folder_id = (folder_id >= 0).then_some(i64::from(folder_id));
        let scope = scope.parse().unwrap_or(match folder_id {
            Some(folder_id) => Scope::Folder(folder_id),
            None => Scope::Account {
                account_id,
                mailbox: StandardMailbox::Inbox,
            },
        });
        target_for_show.set(Some(SearchTarget {
            account_id,
            folder_id,
            scope,
        }));
        let ui = app.global::<MailSearchUi>();
        ui.set_scope_name(name);
        ui.set_account_scope(folder_id.is_none());
        ui.set_error(0);
        ui.set_error_detail(Default::default());
        ui.set_open(true);
    });

    let rules_for_add = Rc::clone(&rules);
    ui.on_add_rule(move |index| {
        let at = usize::try_from(index + 1)
            .unwrap_or(0)
            .min(rules_for_add.row_count());
        rules_for_add.insert(at, default_rule());
    });

    let rules_for_remove = Rc::clone(&rules);
    ui.on_remove_rule(move |index| {
        if let Ok(index) = usize::try_from(index)
            && index < rules_for_remove.row_count()
            && rules_for_remove.row_count() > 1
        {
            rules_for_remove.remove(index);
        }
    });

    // Another field has other comparisons. The row is replaced rather than
    // updated, so its lists start over from the new field's first entry; the
    // replacement waits until the list that changed has finished its event.
    let rules_for_field = Rc::clone(&rules);
    ui.on_set_field(move |index, field| {
        let rules = Rc::clone(&rules_for_field);
        slint::Timer::single_shot(Duration::ZERO, move || {
            let Ok(index) = usize::try_from(index) else {
                return;
            };
            let Some(row) = rules.row_data(index) else {
                return;
            };
            if row.field == field {
                return;
            }
            rules.remove(index);
            rules.insert(index, with_field(&row, field));
        });
    });

    let rules_for_op = Rc::clone(&rules);
    ui.on_set_op(move |index, op| {
        if let Ok(index) = usize::try_from(index)
            && let Some(mut row) = rules_for_op.row_data(index)
        {
            row.op = op;
            rules_for_op.set_row_data(index, row);
        }
    });

    let rules_for_value = Rc::clone(&rules);
    ui.on_set_value(move |index, value| {
        if let Ok(index) = usize::try_from(index)
            && let Some(mut row) = rules_for_value.row_data(index)
        {
            row.value = value;
            rules_for_value.set_row_data(index, row);
        }
    });

    let app_weak = app.as_weak();
    ui.on_run(move || {
        let Some(app) = app_weak.upgrade() else {
            return;
        };
        let Some(target) = target.get() else {
            return;
        };
        let ui = app.global::<MailSearchUi>();
        let rows = rules.iter().collect::<Vec<_>>();
        match query_of(&rows, target, ui.get_subfolders(), ui.get_match_any()) {
            Ok(query) => {
                ui.set_error(0);
                ui.set_error_detail(Default::default());
                ui.set_open(false);
                run(&app, target, query);
            }
            Err(error) => {
                let (code, detail) = error.code();
                ui.set_error(code);
                ui.set_error_detail(detail.into());
            }
        }
    });
}

#[cfg(test)]
mod tests {
    use super::*;
    use evanya_core::search::{RuleOp, parse};

    fn row(field: i32, op: i32, value: &str) -> MailSearchRule {
        MailSearchRule {
            field,
            op,
            value: value.into(),
        }
    }

    const FOLDER: SearchTarget = SearchTarget {
        account_id: 2,
        folder_id: Some(7),
        scope: Scope::Folder(7),
    };

    #[test]
    fn rows_become_a_scoped_query() {
        let query = query_of(
            &[
                row(0, 0, "invoice"),
                row(1, 4, "Alice B"),
                row(STATUS_FIELD, 1, "1"),
                row(12, 0, ""),
                // An empty text row is left out.
                row(6, 0, ""),
            ],
            FOLDER,
            true,
            true,
        )
        .unwrap();
        let parsed = parse(&query);
        assert_eq!(
            parsed.mailbox,
            Some(MailboxScope::Folder {
                id: 7,
                subfolders: true
            })
        );
        assert!(parsed.match_any);
        assert_eq!(
            parsed.rules,
            [
                Rule::new(RuleField::Subject, RuleOp::Contains, "invoice").unwrap(),
                Rule::new(RuleField::From, RuleOp::BeginsWith, "Alice B").unwrap(),
                Rule::new(RuleField::Status, RuleOp::IsNot, "unread").unwrap(),
                Rule::new(RuleField::Attachment, RuleOp::Is, "").unwrap(),
            ]
        );

        let account = SearchTarget {
            account_id: 2,
            folder_id: None,
            scope: Scope::UNIFIED_INBOX,
        };
        let parsed = parse(&query_of(&[row(0, 0, "x")], account, false, false).unwrap());
        assert_eq!(
            parsed.mailbox,
            Some(MailboxScope::Account {
                id: 2,
                subfolders: false
            })
        );
    }

    #[test]
    fn unreadable_rows_explain_themselves() {
        assert_eq!(
            query_of(&[row(8, 2, "31-01-2026")], FOLDER, true, false),
            Err(RuleError::Date)
        );
        assert_eq!(
            query_of(&[row(10, 0, "big")], FOLDER, true, false),
            Err(RuleError::Number)
        );
        assert_eq!(
            query_of(&[row(0, 0, ""), row(7, 1, "")], FOLDER, true, false),
            Err(RuleError::Empty)
        );
    }

    #[test]
    fn regex_rows_search_or_explain_the_pattern() {
        let parsed = parse(
            &query_of(
                &[row(6, 2, r"inv(oice)?\s+\d+"), row(0, 7, "^re:")],
                FOLDER,
                false,
                false,
            )
            .unwrap(),
        );
        assert_eq!(
            parsed.rules,
            [
                Rule::new(RuleField::Body, RuleOp::Matches, r"inv(oice)?\s+\d+").unwrap(),
                Rule::new(RuleField::Subject, RuleOp::NotMatches, "^re:").unwrap(),
            ]
        );
        let Err(RuleError::Regex(detail)) = query_of(&[row(0, 6, "(open")], FOLDER, false, false)
        else {
            panic!("an unclosed group is not a pattern");
        };
        assert!(!detail.is_empty() && !detail.contains('\n'), "{detail}");
        // An empty pattern is an empty row.
        assert_eq!(
            query_of(&[row(7, 2, "")], FOLDER, false, false),
            Err(RuleError::Empty)
        );
    }

    #[test]
    fn changing_the_field_keeps_text_only_between_text_fields() {
        let text = row(0, 3, "hello");
        assert_eq!(with_field(&text, 6), row(6, 0, "hello"));
        assert_eq!(with_field(&text, 8), row(8, 0, ""));
        assert_eq!(with_field(&text, STATUS_FIELD), row(STATUS_FIELD, 0, "0"));
        assert_eq!(with_field(&row(9, 1, "3"), 1), row(1, 0, ""));
    }

    #[test]
    fn dialog_fields_follow_the_core_order() {
        assert_eq!(RuleField::ALL[STATUS_FIELD as usize], RuleField::Status);
        assert_eq!(RuleField::ALL[7], RuleField::Message);
        assert_eq!(RuleField::ALL[12], RuleField::Attachment);
    }
}
