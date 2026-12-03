//! Search query parser: extracts `from:` / `to:` / `in:` / `is:` / `has:` /
//! `exclude:` operators, everything else becomes an FTS5 prefix query.
//! `exclude:term` (and the Gmail-style `-term`) drops any thread whose messages
//! match `term` from the results.
//!
//! The advanced search (right-click a folder or an account, "Search
//! messages…") adds Thunderbird-style rules and a mailbox scope to the same
//! query language, so a search travels through tabs and pages as one string:
//!
//! - `folder:12` / `folder:12+` searches one folder, or it and its subfolders;
//!   `account:3` / `account:3+` an account's top-level folders, or all of them.
//! - `<field><op><value>` is one rule, for example `subject~invoice`,
//!   `from^="Alice B"`, `body=~"inv(oice)?\s+\d+"` or `date<2026-01-31`. See
//!   [`RuleField`] and [`RuleOp`].
//! - `match:any` lets a message match when any rule does; by default every
//!   rule must.

/// Lowercase and strip diacritics for accent-insensitive matching, so that
/// unaccented input ("be don dep") matches accented text ("Bé Dọn Dẹp").
pub fn fold(s: &str) -> String {
    deunicode::deunicode(s).to_lowercase()
}

#[derive(Debug, Default, Clone)]
pub struct ParsedQuery {
    pub fts: String,
    /// Same terms joined with OR - the relaxed fallback used when the
    /// all-terms-must-match query comes up empty.
    pub fts_or: String,
    /// Excluded terms (`exclude:foo` / `-foo`) joined with OR, as an FTS5 match
    /// string. A thread is dropped when any of its messages matches this. Empty
    /// when the query has no exclusions.
    pub fts_not: String,
    /// Free-text terms with operators stripped, joined by spaces and unquoted -
    /// used as the semantic-search embedding query.
    pub text: String,
    /// Folded (lowercase, diacritic-stripped) free-text terms - used to boost
    /// results whose sender name/address matches the query.
    pub terms: Vec<String>,
    pub from: Option<String>,
    pub to: Option<String>,
    pub in_folder: Option<String>,
    pub is_unread: Option<bool>,
    pub is_starred: Option<bool>,
    pub has_attachment: Option<bool>,
    /// Scope results to a single account. `None` searches every account. Not
    /// parsed from the query string - set by the caller from the UI's active
    /// account selection.
    pub account_id: Option<i64>,
    /// Scope results to a set of accounts, such as a mail profile's; an empty
    /// set matches nothing. Combines with `account_id`. Set by the caller.
    pub account_ids: Option<Vec<i64>>,
    /// The folder or account a search was started from (`folder:` /
    /// `account:`).
    pub mailbox: Option<MailboxScope>,
    /// Thunderbird-style rules (`subject~foo`, `date<2026-01-01`, …).
    pub rules: Vec<Rule>,
    /// `match:any`: a message matches when any rule matches, rather than
    /// every rule.
    pub match_any: bool,
}

/// Where a search looks, chosen from the folder or account it was started on.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MailboxScope {
    /// One folder; with `subfolders`, every folder below it as well.
    Folder { id: i64, subfolders: bool },
    /// An account's top-level folders; with `subfolders`, all its folders.
    Account { id: i64, subfolders: bool },
}

impl MailboxScope {
    /// The query token for this scope, as [`parse`] reads it.
    pub fn token(self) -> String {
        let (kind, id, subfolders) = match self {
            Self::Folder { id, subfolders } => ("folder", id, subfolders),
            Self::Account { id, subfolders } => ("account", id, subfolders),
        };
        format!("{kind}:{id}{}", if subfolders { "+" } else { "" })
    }
}

/// What a rule looks at.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RuleField {
    Subject,
    /// The sender's name or address.
    From,
    To,
    Cc,
    /// To or Cc.
    Recipient,
    /// From, To, Cc or Bcc.
    Address,
    Body,
    /// Subject, addresses and body together.
    Message,
    /// The day the message was sent, as `YYYY-MM-DD`.
    Date,
    /// Days since the message was sent.
    Age,
    /// Size in KB.
    Size,
    /// `read`, `unread`, `starred`, `replied` or `draft`.
    Status,
    /// The value is ignored; `=` means it has attachments.
    Attachment,
}

impl RuleField {
    pub const ALL: [Self; 13] = [
        Self::Subject,
        Self::From,
        Self::To,
        Self::Cc,
        Self::Recipient,
        Self::Address,
        Self::Body,
        Self::Message,
        Self::Date,
        Self::Age,
        Self::Size,
        Self::Status,
        Self::Attachment,
    ];

    pub const fn keyword(self) -> &'static str {
        match self {
            Self::Subject => "subject",
            Self::From => "from",
            Self::To => "to",
            Self::Cc => "cc",
            Self::Recipient => "recipient",
            Self::Address => "address",
            Self::Body => "body",
            Self::Message => "message",
            Self::Date => "date",
            Self::Age => "age",
            Self::Size => "size",
            Self::Status => "status",
            Self::Attachment => "attachment",
        }
    }

    fn from_keyword(keyword: &str) -> Option<Self> {
        Self::ALL
            .into_iter()
            .find(|field| field.keyword().eq_ignore_ascii_case(keyword))
    }

    /// The comparisons this field offers, in the order the search dialog
    /// lists them.
    pub const fn ops(self) -> &'static [RuleOp] {
        use RuleOp::*;
        match self {
            Self::Subject | Self::From | Self::To | Self::Cc | Self::Recipient | Self::Address => {
                &[
                    Contains,
                    NotContains,
                    Is,
                    IsNot,
                    BeginsWith,
                    EndsWith,
                    Matches,
                    NotMatches,
                ]
            }
            Self::Body | Self::Message => &[Contains, NotContains, Matches, NotMatches],
            Self::Date => &[Is, IsNot, Less, Greater],
            Self::Age => &[Is, Less, Greater],
            Self::Size => &[Less, Greater],
            Self::Status | Self::Attachment => &[Is, IsNot],
        }
    }
}

/// How a rule compares. `Less` / `Greater` read as "before" / "after" for a
/// date.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RuleOp {
    Contains,
    NotContains,
    Is,
    IsNot,
    BeginsWith,
    EndsWith,
    Less,
    Greater,
    /// The regular expression (see [`regex`]) finds a match.
    Matches,
    NotMatches,
}

impl RuleOp {
    /// Longest first, so `!=` is not read as `!` followed by `=`.
    const ALL: [Self; 10] = [
        Self::NotMatches,
        Self::Matches,
        Self::NotContains,
        Self::IsNot,
        Self::BeginsWith,
        Self::EndsWith,
        Self::Contains,
        Self::Is,
        Self::Less,
        Self::Greater,
    ];

    pub const fn symbol(self) -> &'static str {
        match self {
            Self::Contains => "~",
            Self::NotContains => "!~",
            Self::Is => "=",
            Self::IsNot => "!=",
            Self::BeginsWith => "^=",
            Self::EndsWith => "$=",
            Self::Less => "<",
            Self::Greater => ">",
            Self::Matches => "=~",
            Self::NotMatches => "!=~",
        }
    }

    /// True for the comparisons that hold when no part of the field matches.
    pub const fn negated(self) -> bool {
        matches!(self, Self::NotContains | Self::IsNot | Self::NotMatches)
    }

    pub const fn is_regex(self) -> bool {
        matches!(self, Self::Matches | Self::NotMatches)
    }
}

/// A rule's regular expression, in the syntax of the `regex` crate. Case is
/// ignored, as everywhere in search; `(?-i)` makes it count. Matching takes
/// time linear in the text, and the compiled pattern is bounded, so no
/// pattern can stall the search.
pub fn regex(pattern: &str) -> Result<regex::Regex, regex::Error> {
    regex::RegexBuilder::new(pattern)
        .case_insensitive(true)
        .size_limit(1 << 20)
        .dfa_size_limit(1 << 22)
        .build()
}

/// The status values a `status` rule accepts.
pub const STATUS_VALUES: [&str; 5] = ["read", "unread", "starred", "replied", "draft"];

/// One advanced-search rule.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Rule {
    pub field: RuleField,
    pub op: RuleOp,
    pub value: String,
}

impl Rule {
    /// A rule when the field offers the comparison and the value fits the
    /// field: a date, a whole number, a known status. Text may be anything,
    /// even empty for `=` / `!=`.
    pub fn new(field: RuleField, op: RuleOp, value: &str) -> Option<Self> {
        if !field.ops().contains(&op) {
            return None;
        }
        let value = match field {
            RuleField::Date => {
                chrono::NaiveDate::parse_from_str(value.trim(), "%Y-%m-%d").ok()?;
                value.trim().to_owned()
            }
            RuleField::Age | RuleField::Size => value.trim().parse::<u32>().ok()?.to_string(),
            RuleField::Status => {
                let value = value.trim().to_ascii_lowercase();
                STATUS_VALUES.contains(&value.as_str()).then_some(value)?
            }
            RuleField::Attachment => String::new(),
            _ if op.is_regex() => {
                if value.is_empty() {
                    return None;
                }
                regex(value).ok()?;
                value.to_owned()
            }
            _ => {
                // Searching for nothing would match every message.
                if value.is_empty() && matches!(op, RuleOp::Contains | RuleOp::NotContains) {
                    return None;
                }
                value.to_owned()
            }
        };
        Some(Self { field, op, value })
    }

    /// The query token for this rule, as [`parse`] reads it. Values that
    /// would not survive the tokenizer are quoted.
    pub fn token(&self) -> String {
        let prefix = format!("{}{}", self.field.keyword(), self.op.symbol());
        let plain = !self.value.is_empty()
            && !self
                .value
                .chars()
                .any(|c| c.is_whitespace() || c == '"' || c == '\\');
        if plain {
            return format!("{prefix}{}", self.value);
        }
        let mut token = prefix;
        token.push('"');
        for c in self.value.chars() {
            if c == '"' || c == '\\' {
                token.push('\\');
            }
            token.push(c);
        }
        token.push('"');
        token
    }
}

/// The query string for an advanced search: the scope, `match:any` when
/// asked for, and every rule.
pub fn advanced_query(mailbox: MailboxScope, match_any: bool, rules: &[Rule]) -> String {
    let mut tokens = vec![mailbox.token()];
    if match_any && rules.len() > 1 {
        tokens.push("match:any".to_owned());
    }
    tokens.extend(rules.iter().map(Rule::token));
    tokens.join(" ")
}

/// `field` + comparison at the start of a token, and the rest after it. Only
/// a known field directly followed by a comparison counts, so ordinary words
/// such as `a=b` stay free text.
fn split_rule(token: &str) -> Option<(RuleField, RuleOp, &str)> {
    let end = token
        .find(|c: char| !c.is_ascii_alphabetic())
        .unwrap_or(token.len());
    let field = RuleField::from_keyword(&token[..end])?;
    let rest = &token[end..];
    let op = RuleOp::ALL
        .into_iter()
        .find(|op| rest.starts_with(op.symbol()))?;
    Some((field, op, &rest[op.symbol().len()..]))
}

/// A raw query token: a bare word or a `"quoted phrase"`. A phrase can be
/// column-scoped when it directly follows `subject:` / `body:`, e.g.
/// `subject:"quarterly report"` carries `Some("subject")`, and a quoted rule
/// value (`subject~"quarterly report"`) becomes a rule.
enum Token {
    Word(String),
    Phrase(Option<String>, String),
    Rule(Rule),
}

/// What an opening quote attaches to.
enum QuotePrefix {
    Column(String),
    Rule(RuleField, RuleOp),
}

/// `subject:` / `body:` (the column-scoped operators that accept a quoted
/// value) mapped to their FTS5 column name; anything else is `None`. A `!` or
/// `!!` case marker directly before the quote (`body:!"phrase"`,
/// `body:!!"Phrase"` - documented in the search help as "ignore case" /
/// "match case exactly") is tolerated here so the phrase still gets column
/// scoping; the marker itself is a no-op today since FTS5's unicode61
/// tokenizer already folds case unconditionally; case-exact matching isn't
/// implemented.
fn scoped_col(token: &str) -> Option<&'static str> {
    let token = token
        .strip_suffix("!!")
        .or_else(|| token.strip_suffix('!'))
        .unwrap_or(token);
    match token.strip_suffix(':')?.to_ascii_lowercase().as_str() {
        "subject" => Some("subject"),
        "body" => Some("body"),
        _ => None,
    }
}

/// Split on whitespace, keeping double-quoted spans together as phrases.
/// An unterminated quote still yields a phrase from what follows it. Inside
/// quotes, `\"` and `\\` stand for a quote and a backslash.
fn tokenize(input: &str) -> Vec<Token> {
    let mut out = Vec::new();
    let mut cur = String::new();
    let mut in_quote = false;
    // Column or rule carried from a `subject:` / `subject~` prefix into the
    // phrase that opens immediately after it.
    let mut pending: Option<QuotePrefix> = None;
    let close = |out: &mut Vec<Token>, pending: Option<QuotePrefix>, text: String| match pending {
        Some(QuotePrefix::Rule(field, op)) => {
            if let Some(rule) = Rule::new(field, op, &text) {
                out.push(Token::Rule(rule));
            }
        }
        Some(QuotePrefix::Column(col)) if !text.is_empty() => {
            out.push(Token::Phrase(Some(col), text));
        }
        None if !text.is_empty() => out.push(Token::Phrase(None, text)),
        _ => {}
    };
    let mut chars = input.chars().peekable();
    while let Some(c) = chars.next() {
        match c {
            '\\' if in_quote && matches!(chars.peek(), Some('"' | '\\')) => {
                cur.extend(chars.next());
            }
            '"' => {
                if in_quote {
                    close(&mut out, pending.take(), std::mem::take(&mut cur));
                    in_quote = false;
                } else {
                    // A bare `subject:`/`body:` right before the quote scopes it.
                    if !cur.is_empty() {
                        if let Some(col) = scoped_col(&cur) {
                            pending = Some(QuotePrefix::Column(col.to_string()));
                            cur.clear();
                        } else if let Some((field, op, "")) = split_rule(&cur) {
                            pending = Some(QuotePrefix::Rule(field, op));
                            cur.clear();
                        } else {
                            out.push(Token::Word(std::mem::take(&mut cur)));
                        }
                    }
                    in_quote = true;
                }
            }
            c if c.is_whitespace() && !in_quote => {
                if !cur.is_empty() {
                    out.push(Token::Word(std::mem::take(&mut cur)));
                }
            }
            c => cur.push(c),
        }
    }
    if in_quote {
        close(&mut out, pending.take(), cur);
    } else if !cur.is_empty() {
        out.push(Token::Word(cur));
    }
    out
}

pub fn parse(input: &str) -> ParsedQuery {
    let mut q = ParsedQuery::default();
    let mut fts_terms: Vec<String> = Vec::new();
    let mut text_terms: Vec<String> = Vec::new();
    let mut not_terms: Vec<String> = Vec::new();

    for token in tokenize(input) {
        let token = match token {
            // Quoted phrase: exact (non-prefix) FTS phrase match, optionally
            // scoped to a column (`subject:"quarterly report"`).
            Token::Phrase(col, p) => {
                let words: Vec<String> = p
                    .split_whitespace()
                    .map(clean_token)
                    .filter(|w| !w.is_empty())
                    .collect();
                if !words.is_empty() {
                    let phrase = words.join(" ");
                    match col {
                        Some(c) => fts_terms.push(format!("{c}:\"{phrase}\"")),
                        None => {
                            fts_terms.push(format!("\"{phrase}\""));
                            // Sender-boost only applies to unscoped free text.
                            q.terms.push(fold(&phrase));
                        }
                    }
                    text_terms.push(phrase);
                }
                continue;
            }
            Token::Rule(rule) => {
                q.rules.push(rule);
                continue;
            }
            Token::Word(w) => w,
        };
        // A rule (`subject~invoice`, `size>100`). A known field with a value
        // the field cannot take is dropped rather than searched as text.
        if let Some((field, op, value)) = split_rule(&token) {
            if let Some(rule) = Rule::new(field, op, value) {
                q.rules.push(rule);
            }
            continue;
        }
        // Gmail-style negation: a token starting with '-' excludes the rest of
        // it (e.g. "-draft"). A bare "-" or "-:" cleans to nothing and is
        // dropped. Handled before operator parsing so "-from" is a text
        // exclusion, not a malformed operator.
        if let Some(rest) = token.strip_prefix('-') {
            let clean = clean_token(rest.trim_start_matches('-'));
            if !clean.is_empty() {
                not_terms.push(fts_term(&clean));
            }
            continue;
        }
        // Operators are case-insensitive on both the key ("In:" == "in:") and
        // the value ("in:Sent" == "in:sent"); users type them however they like.
        let (key, value) = match token.split_once(':') {
            Some((k, v)) => (k.to_ascii_lowercase(), v),
            None => (String::new(), ""),
        };
        // Tolerate list punctuation around operator values:
        // `from:a@b.com, report` must not poison the address filter.
        let value = value.trim_matches([',', ';']);
        match key.as_str() {
            // Address operators keep the value's original case (matched
            // case-insensitively downstream); a bare "from:" is a no-op.
            "from" => {
                if !value.is_empty() {
                    q.from = Some(value.to_string());
                }
            }
            "to" => {
                if !value.is_empty() {
                    q.to = Some(value.to_string());
                }
            }
            "in" => {
                match value.to_ascii_lowercase().as_str() {
                    "inbox" => q.in_folder = Some("inbox".into()),
                    "sent" => q.in_folder = Some("sent".into()),
                    "drafts" => q.in_folder = Some("drafts".into()),
                    "trash" => q.in_folder = Some("trash".into()),
                    "spam" => q.in_folder = Some("spam".into()),
                    "archive" | "done" => q.in_folder = Some("archive".into()),
                    _ => {} // unknown folder: ignore the operator, drop the token
                }
            }
            "folder" | "account" => {
                let (id, subfolders) = match value.strip_suffix('+') {
                    Some(id) => (id, true),
                    None => (value, false),
                };
                if let Ok(id) = id.parse::<i64>() {
                    q.mailbox = Some(if key == "folder" {
                        MailboxScope::Folder { id, subfolders }
                    } else {
                        MailboxScope::Account { id, subfolders }
                    });
                }
            }
            "match" => match value.to_ascii_lowercase().as_str() {
                "any" => q.match_any = true,
                "all" => q.match_any = false,
                _ => {}
            },
            "is" => match value.to_ascii_lowercase().as_str() {
                "unread" => q.is_unread = Some(true),
                "starred" => q.is_starred = Some(true),
                _ => {}
            },
            "has" => {
                if value.eq_ignore_ascii_case("attachment") {
                    q.has_attachment = Some(true);
                }
            }
            // Column-scoped text: `subject:foo` / `body:foo` restrict the FTS
            // match to that column. A bare `subject:` / `body:` is a no-op.
            // Free-text (embedding) still sees the word; sender-boost does not.
            "subject" | "body" => {
                let clean = clean_token(value);
                if !clean.is_empty() {
                    fts_terms.push(fts_col_term(Some(key.as_str()), &clean));
                    text_terms.push(clean);
                }
            }
            // Exclude a term from results: "exclude:draft" drops any thread
            // whose messages match "draft". A bare "exclude:" is a no-op.
            "exclude" => {
                let clean = clean_token(value);
                if !clean.is_empty() {
                    not_terms.push(fts_term(&clean));
                }
            }
            // Not an operator (includes non-operator tokens with ':' like "12:30").
            _ => {
                let clean = clean_token(&token);
                if !clean.is_empty() {
                    fts_terms.push(fts_term(&clean));
                    q.terms.push(fold(&clean));
                    text_terms.push(clean);
                }
            }
        }
    }

    // Explicit AND: FTS5 rejects implicit-AND juxtaposition of the
    // parenthesized groups fts_term() can produce.
    q.fts = fts_terms.join(" AND ");
    q.fts_or = fts_terms.join(" OR ");
    q.fts_not = not_terms.join(" OR ");
    q.text = text_terms.join(" ");
    q
}

/// Escape FTS special syntax by dropping everything but word-ish characters.
fn clean_token(token: &str) -> String {
    token
        .chars()
        .filter(|c| c.is_alphanumeric() || *c == '@' || *c == '.' || *c == '-' || *c == '_')
        .collect()
}

/// One FTS5 prefix term for a cleaned token. The index tokenizer
/// (unicode61 remove_diacritics 2) folds Vietnamese vowel diacritics but not
/// đ/Đ - a distinct letter, not a combining mark - so a leading unaccented
/// "d" also tries the "đ" variant ("don" matches both "dọn" and "đơn").
fn fts_term(clean: &str) -> String {
    fts_col_term(None, clean)
}

/// Like `fts_term`, but optionally constrained to a single FTS5 column
/// (`subject` / `body`) so `subject:foo` only matches the subject. FTS5 accepts
/// a column filter in front of a phrase or a parenthesized group.
fn fts_col_term(col: Option<&str>, clean: &str) -> String {
    let base = if let Some(rest) = clean.strip_prefix(['d', 'D']) {
        format!("(\"{clean}\"* OR \"đ{rest}\"*)")
    } else {
        format!("\"{clean}\"*")
    };
    match col {
        Some(c) => format!("{c}:{base}"),
        None => base,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_operators() {
        let q = parse("from:alice in:inbox is:unread has:attachment quarterly report");
        assert_eq!(q.from.as_deref(), Some("alice"));
        assert_eq!(q.in_folder.as_deref(), Some("inbox"));
        assert_eq!(q.is_unread, Some(true));
        assert_eq!(q.has_attachment, Some(true));
        assert_eq!(q.fts, "\"quarterly\"* AND \"report\"*");
    }

    #[test]
    fn operators_are_case_insensitive() {
        // "in:Sent" (capitalised) must resolve the same as "in:sent".
        let q = parse("in:Sent");
        assert_eq!(q.in_folder.as_deref(), Some("sent"));
        assert!(q.fts.is_empty(), "operator token must not leak into FTS");

        let q = parse("IN:INBOX IS:Unread HAS:Attachment");
        assert_eq!(q.in_folder.as_deref(), Some("inbox"));
        assert_eq!(q.is_unread, Some(true));
        assert_eq!(q.has_attachment, Some(true));
    }

    #[test]
    fn subject_and_body_scope_to_their_column() {
        let q = parse("subject:invoice body:overdue report");
        // Column-scoped terms carry an FTS5 column filter; free text does not.
        assert_eq!(
            q.fts,
            "subject:\"invoice\"* AND body:\"overdue\"* AND \"report\"*"
        );
        // "invoice"/"overdue" reach the embedding text but not sender-boost terms.
        assert!(q.text.contains("invoice") && q.text.contains("overdue"));
        assert_eq!(q.terms, vec!["report"]);
        // A bare operator is a no-op.
        assert!(parse("subject:").fts.is_empty());
    }

    #[test]
    fn subject_quoted_value_scopes_the_phrase() {
        let q = parse("subject:\"quarterly report\" budget");
        // The quoted value is an exact, column-scoped phrase; "budget" is free.
        assert_eq!(q.fts, "subject:\"quarterly report\" AND \"budget\"*");
        // Column-scoped phrases feed embedding text but not sender-boost.
        assert!(q.text.contains("quarterly report"));
        assert_eq!(q.terms, vec!["budget"]);
    }

    #[test]
    fn body_quoted_value_scopes_the_phrase() {
        let q = parse("body:\"past due\"");
        assert_eq!(q.fts, "body:\"past due\"");
    }

    #[test]
    fn case_marker_before_quote_still_scopes_the_phrase() {
        // `!`/`!!` right before the quote (documented as "ignore case" /
        // "match case exactly") must not break column scoping - previously
        // `body:!"..."` lost the "body" prefix entirely and fell through as
        // an unscoped, ungated positive term.
        let q = parse("body:!\"15.235.209.251\"");
        assert_eq!(q.fts, "body:\"15.235.209.251\"");

        let q = parse("subject:!!\"Exact Case\"");
        assert_eq!(q.fts, "subject:\"Exact Case\"");
    }

    #[test]
    fn subject_column_term_expands_dj_variant() {
        // d-initial values still get the đ variant, inside the column filter.
        let q = parse("subject:don");
        assert_eq!(q.fts, "subject:(\"don\"* OR \"đon\"*)");
    }

    #[test]
    fn non_operator_colon_token_is_free_text() {
        // A time like "12:30" is not an operator and stays searchable.
        let q = parse("12:30");
        assert_eq!(q.fts, "\"1230\"*");
    }

    #[test]
    fn leading_d_expands_to_dj_variant() {
        let q = parse("don dep");
        assert_eq!(q.fts, "(\"don\"* OR \"đon\"*) AND (\"dep\"* OR \"đep\"*)");
        assert_eq!(q.fts_or, "(\"don\"* OR \"đon\"*) OR (\"dep\"* OR \"đep\"*)");
    }

    #[test]
    fn fold_removes_accents() {
        assert_eq!(fold("Bé Dọn Dẹp"), "be don dep");
    }

    #[test]
    fn operator_value_tolerates_trailing_comma() {
        let q = parse("from:hoang.ngyen@nextwaves.com, software");
        assert_eq!(q.from.as_deref(), Some("hoang.ngyen@nextwaves.com"));
        assert_eq!(q.fts, "\"software\"*");
    }

    #[test]
    fn quoted_phrase_is_exact_match() {
        let q = parse("\"quarterly report\" budget");
        assert_eq!(q.fts, "\"quarterly report\" AND \"budget\"*");
        assert_eq!(q.text, "quarterly report budget");
        assert_eq!(q.terms, vec!["quarterly report", "budget"]);
    }

    #[test]
    fn unterminated_quote_is_still_a_phrase() {
        let q = parse("\"hello world");
        assert_eq!(q.fts, "\"hello world\"");
    }

    #[test]
    fn terms_are_folded_for_sender_matching() {
        let q = parse("Bé software");
        assert_eq!(q.terms, vec!["be", "software"]);
    }

    #[test]
    fn exclude_operator_collects_negated_terms() {
        // "draft" is d-initial, so it also gets the đ variant; "report" doesn't.
        let q = parse("report exclude:draft");
        assert_eq!(q.fts, "\"report\"*");
        assert_eq!(q.fts_not, "(\"draft\"* OR \"đraft\"*)");
        // Excluded terms must not leak into positive FTS, embedding text, or
        // the sender-boost terms.
        assert!(!q.text.contains("draft"));
        assert!(!q.terms.iter().any(|t| t.contains("draft")));
    }

    #[test]
    fn dash_prefix_is_exclusion() {
        let q = parse("report -draft -old");
        assert_eq!(q.fts, "\"report\"*");
        assert_eq!(q.fts_not, "(\"draft\"* OR \"đraft\"*) OR \"old\"*");
    }

    #[test]
    fn exclude_only_query_has_no_positive_fts() {
        let q = parse("-spam");
        assert!(q.fts.is_empty());
        assert_eq!(q.fts_not, "\"spam\"*");
    }

    #[test]
    fn bare_exclude_and_dash_are_noops() {
        let q = parse("hello exclude: -");
        assert_eq!(q.fts, "\"hello\"*");
        assert!(q.fts_not.is_empty());
    }

    #[test]
    fn exclude_preserves_value_case_like_positive_terms() {
        // The operator key is case-insensitive; the value keeps its case (FTS5
        // matches case-insensitively anyway). "Draft" is D-initial → đ variant.
        let q = parse("EXCLUDE:Draft");
        assert_eq!(q.fts_not, "(\"Draft\"* OR \"đraft\"*)");
    }

    #[test]
    fn rules_scope_and_match_mode_parse() {
        let q =
            parse(r#"folder:12+ match:any subject~invoice from^="Alice B" size>100 status!=read"#);
        assert_eq!(
            q.mailbox,
            Some(MailboxScope::Folder {
                id: 12,
                subfolders: true
            })
        );
        assert!(q.match_any);
        assert_eq!(
            q.rules,
            vec![
                Rule::new(RuleField::Subject, RuleOp::Contains, "invoice").unwrap(),
                Rule::new(RuleField::From, RuleOp::BeginsWith, "Alice B").unwrap(),
                Rule::new(RuleField::Size, RuleOp::Greater, "100").unwrap(),
                Rule::new(RuleField::Status, RuleOp::IsNot, "read").unwrap(),
            ]
        );
        // Rules and scopes are not free text.
        assert!(q.fts.is_empty() && q.text.is_empty() && q.terms.is_empty());
        assert_eq!(
            parse("account:3").mailbox,
            Some(MailboxScope::Account {
                id: 3,
                subfolders: false
            })
        );
    }

    #[test]
    fn invalid_rules_are_dropped_and_plain_words_stay_text() {
        let q = parse("date<yesterday size>lots status=odd body~ a=b");
        assert!(q.rules.is_empty());
        assert_eq!(q.fts, "\"ab\"*");
        // `from:` remains the existing address operator.
        let q = parse("from:alice");
        assert_eq!(q.from.as_deref(), Some("alice"));
        assert!(q.rules.is_empty());
    }

    #[test]
    fn advanced_query_round_trips_awkward_values() {
        let rules = vec![
            Rule::new(RuleField::Subject, RuleOp::Is, "").unwrap(),
            Rule::new(RuleField::Body, RuleOp::Contains, r#"say "hi" \ bye"#).unwrap(),
            Rule::new(RuleField::Message, RuleOp::NotContains, "100%_off").unwrap(),
            Rule::new(RuleField::Date, RuleOp::Less, "2026-01-31").unwrap(),
            Rule::new(RuleField::Attachment, RuleOp::Is, "").unwrap(),
        ];
        let scope = MailboxScope::Account {
            id: 4,
            subfolders: true,
        };
        let query = advanced_query(scope, true, &rules);
        let q = parse(&query);
        assert_eq!(q.mailbox, Some(scope));
        assert!(q.match_any);
        assert_eq!(q.rules, rules);
        // One rule needs no match mode.
        assert!(!advanced_query(scope, true, &rules[..1]).contains("match:"));
    }

    #[test]
    fn regex_rules_parse_and_must_compile() {
        let q = parse(r#"body=~"inv(oice)?\\s+\\d+" subject!=~^re: from=~("a"#);
        assert_eq!(
            q.rules,
            vec![
                Rule::new(RuleField::Body, RuleOp::Matches, r"inv(oice)?\s+\d+").unwrap(),
                Rule::new(RuleField::Subject, RuleOp::NotMatches, "^re:").unwrap(),
            ]
        );
        // `=~` is not read as `=` with a value starting with `~`.
        assert_eq!(parse("subject=~x").rules[0].op, RuleOp::Matches);
        assert!(Rule::new(RuleField::Date, RuleOp::Matches, "x").is_none());
        let rule = Rule::new(RuleField::Message, RuleOp::Matches, r#"a "b" \d"#).unwrap();
        assert_eq!(parse(&rule.token()).rules, [rule]);
    }

    #[test]
    fn every_field_offers_only_its_comparisons() {
        assert!(Rule::new(RuleField::Body, RuleOp::Is, "x").is_none());
        assert!(Rule::new(RuleField::Size, RuleOp::Is, "1").is_none());
        assert!(Rule::new(RuleField::Subject, RuleOp::Contains, "").is_none());
        for field in RuleField::ALL {
            assert!(!field.ops().is_empty(), "{field:?}");
        }
    }
}
