//! The mail table's columns: which show, in what order and how wide. The
//! subject is the one flexible column and always shows; the table lays the
//! others out from the widths kept here.

use std::cell::RefCell;
use std::collections::BTreeMap;

use evanya_core::models::{MAIL_TABLE_COLUMNS, Settings, normalized_mail_table_column_order};
use slint::{ModelRc, VecModel};

use crate::{AppWindow, TableColumn, TableColumnChoice};

/// The room between two columns, as the table draws it.
const GAP: f32 = 12.0;

struct Spec {
    key: &'static str,
    default_width: f32,
    min_width: f32,
    max_width: f32,
    sortable: bool,
    icon: bool,
}

const SPECS: [Spec; 10] = [
    spec("sender", 220.0, 80.0, 2000.0, true),
    spec("recipients", 200.0, 80.0, 2000.0, true),
    spec("subject", 0.0, 0.0, 0.0, true),
    spec("date", 130.0, 60.0, 260.0, true),
    spec("size", 80.0, 50.0, 160.0, true),
    Spec {
        sortable: true,
        ..icon("importance")
    },
    icon("attachments"),
    icon("star"),
    spec("account", 160.0, 60.0, 600.0, false),
    spec("labels", 140.0, 60.0, 600.0, false),
];

const fn spec(key: &'static str, width: f32, min: f32, max: f32, sortable: bool) -> Spec {
    Spec {
        key,
        default_width: width,
        min_width: min,
        max_width: max,
        sortable,
        icon: false,
    }
}

const fn icon(key: &'static str) -> Spec {
    Spec {
        key,
        default_width: 22.0,
        min_width: 22.0,
        max_width: 22.0,
        sortable: false,
        icon: true,
    }
}

fn spec_of(key: &str) -> Option<&'static Spec> {
    SPECS.iter().find(|spec| spec.key == key)
}

/// The table's columns as the settings keep them.
#[derive(Clone, Debug, PartialEq)]
pub(crate) struct Columns {
    pub(crate) order: Vec<String>,
    pub(crate) widths: BTreeMap<String, f32>,
}

impl Default for Columns {
    fn default() -> Self {
        Self::from_settings(&Settings::default())
    }
}

impl Columns {
    pub(crate) fn from_settings(settings: &Settings) -> Self {
        let order = normalized_mail_table_column_order(&settings.mail_table_column_order)
            .split(',')
            .map(str::to_owned)
            .collect();
        let mut widths = settings
            .mail_table_column_widths
            .iter()
            .map(|(key, width)| (key.clone(), *width as f32))
            .collect::<BTreeMap<_, _>>();
        widths.insert("sender".into(), settings.mail_table_sender_width as f32);
        widths.insert("date".into(), settings.mail_table_date_width as f32);
        Self { order, widths }
    }

    /// Keep these columns in `settings`.
    pub(crate) fn store(&self, settings: &mut Settings) {
        settings.mail_table_column_order =
            normalized_mail_table_column_order(&self.order.join(","));
        settings.mail_table_sender_width = self.width("sender").round() as i64;
        settings.mail_table_date_width = self.width("date").round() as i64;
        settings.mail_table_column_widths = self
            .widths
            .iter()
            .filter(|(key, _)| {
                !matches!(key.as_str(), "sender" | "date")
                    && spec_of(key).is_some_and(|spec| !spec.icon && spec.key != "subject")
            })
            .map(|(key, width)| (key.clone(), width.round() as i64))
            .collect();
    }

    /// The width of a fixed column, within its limits.
    pub(crate) fn width(&self, key: &str) -> f32 {
        let Some(spec) = spec_of(key) else {
            return 0.0;
        };
        self.widths
            .get(key)
            .copied()
            .unwrap_or(spec.default_width)
            .clamp(spec.min_width, spec.max_width)
    }

    fn shows(&self, key: &str) -> bool {
        self.order.iter().any(|column| column == key)
    }

    /// The columns from left to right, and the room the fixed ones and all
    /// the gaps take together.
    pub(crate) fn layout(&self) -> (Vec<TableColumn>, f32) {
        let mut columns = Vec::new();
        let mut offset = 0.0;
        let mut after_flex = false;
        let last = self.order.len().saturating_sub(1);
        for (index, key) in self.order.iter().enumerate() {
            let Some(spec) = spec_of(key) else {
                continue;
            };
            let flex = key == "subject";
            let width = if flex { 0.0 } else { self.width(key) };
            columns.push(TableColumn {
                key: key.as_str().into(),
                index: index as i32,
                offset,
                width,
                min_width: spec.min_width,
                max_width: spec.max_width,
                flex,
                after_flex,
                // Sizes and a closing date line up on their right edge.
                right: key == "size" || (key == "date" && index == last),
                resizable: !flex && !spec.icon,
                sortable: spec.sortable,
                icon: spec.icon,
            });
            if flex {
                after_flex = true;
                // The subject's own width is added by the table.
                offset += GAP;
            } else {
                offset += width + GAP;
            }
        }
        let fixed = (offset - GAP).max(0.0);
        (columns, fixed)
    }

    /// Every column for the table's menu, in a fixed order.
    pub(crate) fn choices(&self) -> Vec<TableColumnChoice> {
        MAIL_TABLE_COLUMNS
            .iter()
            .map(|key| TableColumnChoice {
                key: (*key).into(),
                shown: self.shows(key),
                locked: *key == "subject",
            })
            .collect()
    }

    /// Show `key`, at the right end, or hide it. The subject always shows.
    pub(crate) fn toggle(&mut self, key: &str) {
        if key == "subject" || spec_of(key).is_none() {
            return;
        }
        if self.shows(key) {
            self.order.retain(|column| column != key);
        } else {
            self.order.push(key.to_owned());
        }
    }

    /// Give a fixed column this width, within its limits.
    pub(crate) fn resize(&mut self, key: &str, width: f32) {
        if let Some(spec) = spec_of(key).filter(|spec| !spec.icon && spec.key != "subject") {
            self.widths
                .insert(key.to_owned(), width.clamp(spec.min_width, spec.max_width));
        }
    }

    /// Drop `key` where the pointer let go of it at `x`, measured like the
    /// layout's offsets: past every other column whose middle it passed.
    /// `flex_width` is the subject's width on screen.
    pub(crate) fn move_to(&mut self, key: &str, x: f32, flex_width: f32) {
        if !self.shows(key) {
            return;
        }
        let (columns, _) = self.layout();
        let passed = columns
            .iter()
            .filter(|column| column.key != key)
            .filter(|column| {
                let start = column.offset
                    + if column.after_flex {
                        flex_width + GAP
                    } else {
                        0.0
                    };
                let width = if column.flex {
                    flex_width
                } else {
                    column.width
                };
                start + width / 2.0 < x
            })
            .count();
        self.order.retain(|column| column != key);
        self.order
            .insert(passed.min(self.order.len()), key.to_owned());
    }
}

thread_local! {
    static CURRENT: RefCell<Columns> = RefCell::new(Columns::default());
}

/// The columns the table shows now.
pub(crate) fn current() -> Columns {
    CURRENT.with(|current| current.borrow().clone())
}

/// Show these columns in the table.
pub(crate) fn apply(app: &AppWindow, columns: Columns) {
    let (layout, fixed) = columns.layout();
    app.set_mail_table_columns(ModelRc::new(VecModel::from(layout)));
    app.set_mail_table_fixed_width(fixed);
    app.set_mail_table_column_choices(ModelRc::new(VecModel::from(columns.choices())));
    app.set_mail_table_shows_attachments(columns.shows("attachments"));
    app.set_mail_table_shows_star(columns.shows("star"));
    app.set_mail_table_shows_importance(columns.shows("importance"));
    CURRENT.with(|current| *current.borrow_mut() = columns);
}

/// A message's size in the list: bytes up to a kilobyte, whole kilobytes,
/// then megabytes and gigabytes with one decimal.
pub(crate) fn list_size(bytes: i64) -> String {
    const KB: f64 = 1024.0;
    if bytes <= 0 {
        return String::new();
    }
    if bytes < 1024 {
        return format!("{bytes} B");
    }
    let bytes = bytes as f64;
    if bytes < KB * KB {
        format!("{:.0} KB", (bytes / KB).round())
    } else if bytes < KB * KB * KB {
        format!("{:.1} MB", bytes / (KB * KB))
    } else {
        format!("{:.1} GB", bytes / (KB * KB * KB))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn columns(order: &str) -> Columns {
        let settings = Settings {
            mail_table_column_order: order.into(),
            ..Settings::default()
        };
        Columns::from_settings(&settings)
    }

    #[test]
    fn layout_places_fixed_columns_around_the_subject() {
        let (layout, fixed) = columns("star,sender,subject,size,date").layout();
        let keys = layout
            .iter()
            .map(|column| column.key.as_str())
            .collect::<Vec<_>>();
        assert_eq!(keys, ["star", "sender", "subject", "size", "date"]);
        assert_eq!(layout[0].offset, 0.0);
        assert_eq!(layout[1].offset, 22.0 + GAP);
        assert_eq!(layout[2].offset, 22.0 + GAP + 220.0 + GAP);
        assert!(layout[2].flex && !layout[2].after_flex);
        // Past the subject the offsets leave out its width but keep its gap.
        assert!(layout[3].after_flex);
        assert_eq!(layout[3].offset, 22.0 + 220.0 + 3.0 * GAP);
        assert_eq!(layout[4].offset, 22.0 + 220.0 + 80.0 + 4.0 * GAP);
        assert!(layout[3].right && layout[4].right);
        assert!(!layout[0].resizable && layout[1].resizable && !layout[2].resizable);
        assert_eq!(fixed, 22.0 + 220.0 + 80.0 + 130.0 + 4.0 * GAP);
    }

    #[test]
    fn columns_toggle_resize_and_move() {
        let mut table = columns("sender,subject,date");
        table.toggle("size");
        table.toggle("subject");
        table.toggle("date");
        assert_eq!(table.order, ["sender", "subject", "size"]);
        table.resize("size", 5000.0);
        assert_eq!(table.width("size"), 160.0);
        table.resize("star", 300.0);
        assert_eq!(table.width("star"), 22.0);

        // With a 400px subject: sender 0–220, subject 232–632, size 644–804.
        table.move_to("size", 100.0, 400.0);
        assert_eq!(table.order, ["size", "sender", "subject"]);
        table.move_to("size", 700.0, 400.0);
        assert_eq!(table.order, ["sender", "subject", "size"]);
        table.move_to("sender", 500.0, 400.0);
        assert_eq!(table.order, ["subject", "sender", "size"]);
    }

    #[test]
    fn columns_round_trip_through_the_settings() {
        let mut table = columns("sender,recipients,subject,date");
        table.resize("recipients", 260.0);
        table.resize("sender", 180.0);
        let mut settings = Settings::default();
        table.store(&mut settings);
        assert_eq!(
            settings.mail_table_column_order,
            "sender,recipients,subject,date"
        );
        assert_eq!(settings.mail_table_sender_width, 180);
        assert_eq!(
            settings.mail_table_column_widths,
            BTreeMap::from([("recipients".to_owned(), 260)])
        );
        assert_eq!(Columns::from_settings(&settings), table);
        let choices = table.choices();
        assert_eq!(choices.len(), MAIL_TABLE_COLUMNS.len());
        assert!(
            choices
                .iter()
                .any(|choice| choice.key == "subject" && choice.locked)
        );
        assert!(
            choices
                .iter()
                .any(|choice| choice.key == "size" && !choice.shown)
        );
    }

    #[test]
    fn sizes_read_like_a_file_manager() {
        assert_eq!(list_size(0), "");
        assert_eq!(list_size(512), "512 B");
        assert_eq!(list_size(1536), "2 KB");
        assert_eq!(list_size(250 * 1024), "250 KB");
        assert_eq!(list_size(3 * 1024 * 1024 + 300_000), "3.3 MB");
        assert_eq!(list_size(2 * 1024 * 1024 * 1024), "2.0 GB");
    }
}
