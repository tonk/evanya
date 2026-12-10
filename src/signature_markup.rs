//! A signature's formatted version is written as CommonMark with `<u>` for
//! underline: what the composer can show (bold, italic, underline, strike,
//! code, links and lists). From it come the HTML that mail carries, the text
//! with its marks that the composer inserts, the plain text for plain-text
//! mail and the preview in Settings. Every line break counts, as people
//! write signatures line by line.

use std::ops::Range;

use pulldown_cmark::{Event, Options, Parser, Tag, TagEnd};

use crate::rich_compose::{BOLD, CODE, ITALIC, STRIKE, UNDERLINE};

/// Text with its marks: the formatted version as the composer holds it.
#[derive(Debug, Default, PartialEq)]
pub(crate) struct StyledSignature {
    pub(crate) text: String,
    /// Marks and link target for byte ranges of `text`.
    pub(crate) runs: Vec<(Range<usize>, u8, Option<String>)>,
}

fn options() -> Options {
    Options::ENABLE_STRIKETHROUGH
}

/// Each single line break as a hard one, so the lines stay as written.
fn hard_breaks(markdown: &str) -> String {
    let mut out = String::with_capacity(markdown.len() + 16);
    let mut lines = markdown.lines().peekable();
    while let Some(line) = lines.next() {
        out.push_str(line.trim_end());
        if let Some(next) = lines.peek() {
            let joined = line.trim().is_empty() || next.trim().is_empty() || starts_block(next);
            out.push_str(if joined { "\n" } else { "\\\n" });
        }
    }
    out
}

/// Whether `line` starts a list item, quote or heading of its own.
fn starts_block(line: &str) -> bool {
    let line = line.trim_start();
    let digits = line.bytes().take_while(u8::is_ascii_digit).count();
    ["- ", "* ", "+ ", "> ", "#"]
        .iter()
        .any(|marker| line.starts_with(marker))
        || (digits > 0 && matches!(line.as_bytes().get(digits..digits + 2), Some(b". " | b") ")))
}

/// The formatted version as Slint's styled text reads it: the same lines,
/// broken with trailing spaces.
pub(crate) fn preview_source(markdown: &str) -> String {
    hard_breaks(markdown).replace("\\\n", "  \n")
}

/// The text and marks the formatted version shows.
pub(crate) fn styled(markdown: &str) -> StyledSignature {
    let source = hard_breaks(markdown);
    let mut out = StyledSignature::default();
    let mut marks: u8 = 0;
    let mut bold_depth = 0;
    let mut links: Vec<String> = Vec::new();
    let mut lists: Vec<Option<u64>> = Vec::new();
    let push = |out: &mut StyledSignature, text: &str, marks: u8, link: Option<&String>| {
        if text.is_empty() {
            return;
        }
        let start = out.text.len();
        out.text.push_str(text);
        if marks != 0 || link.is_some() {
            out.runs.push((start..out.text.len(), marks, link.cloned()));
        }
    };
    let new_line = |out: &mut StyledSignature| {
        if !out.text.is_empty() && !out.text.ends_with('\n') {
            out.text.push('\n');
        }
    };
    for event in Parser::new_ext(&source, options()) {
        match event {
            Event::Text(text) => push(&mut out, &text, marks, links.last()),
            Event::Code(text) => push(&mut out, &text, marks | CODE, links.last()),
            Event::SoftBreak | Event::HardBreak => out.text.push('\n'),
            Event::InlineHtml(html) | Event::Html(html) => {
                for part in split_tags(&html) {
                    match part {
                        HtmlPart::Underline(true) => marks |= UNDERLINE,
                        HtmlPart::Underline(false) => marks &= !UNDERLINE,
                        HtmlPart::Break => out.text.push('\n'),
                        HtmlPart::Text(text) => push(&mut out, &text, marks, links.last()),
                    }
                }
            }
            Event::Start(Tag::Strong | Tag::Heading { .. }) => {
                bold_depth += 1;
                marks |= BOLD;
            }
            Event::End(end @ (TagEnd::Strong | TagEnd::Heading(_))) => {
                bold_depth -= 1;
                if bold_depth == 0 {
                    marks &= !BOLD;
                }
                // A heading is a line of its own.
                if matches!(end, TagEnd::Heading(_)) && lists.is_empty() {
                    new_line(&mut out);
                    out.text.push('\n');
                }
            }
            Event::Start(Tag::Emphasis) => marks |= ITALIC,
            Event::End(TagEnd::Emphasis) => marks &= !ITALIC,
            Event::Start(Tag::Strikethrough) => marks |= STRIKE,
            Event::End(TagEnd::Strikethrough) => marks &= !STRIKE,
            Event::Start(Tag::Link { dest_url, .. }) => links.push(dest_url.to_string()),
            Event::End(TagEnd::Link) => {
                links.pop();
            }
            Event::Start(Tag::List(start)) => {
                new_line(&mut out);
                lists.push(start);
            }
            Event::End(TagEnd::List(_)) => {
                lists.pop();
            }
            Event::Start(Tag::Item) => {
                new_line(&mut out);
                match lists.last_mut() {
                    Some(Some(number)) => {
                        out.text.push_str(&format!("{number}. "));
                        *number += 1;
                    }
                    _ => out.text.push_str("• "),
                }
            }
            // Outside lists a paragraph ends with an empty line.
            Event::End(TagEnd::Paragraph | TagEnd::Item) if lists.is_empty() => {
                new_line(&mut out);
                out.text.push('\n');
            }
            _ => {}
        }
    }
    let end = out.text.trim_end().len();
    out.text.truncate(end);
    out.runs.retain_mut(|(range, _, _)| {
        range.end = range.end.min(end);
        range.start < range.end
    });
    out
}

/// The formatted version as safe HTML for mail.
pub(crate) fn html(markdown: &str) -> String {
    let source = hard_breaks(markdown);
    let mut html = String::new();
    pulldown_cmark::html::push_html(&mut html, Parser::new_ext(&source, options()));
    evanya_core::mime::sanitize_html(&html)
}

/// The formatted version's text for plain-text mail: links keep their
/// address after their text.
pub(crate) fn plain(markdown: &str) -> String {
    let styled = styled(markdown);
    let mut text = String::with_capacity(styled.text.len());
    let mut at = 0;
    let mut runs = styled
        .runs
        .iter()
        .filter_map(|(range, _, link)| link.as_ref().map(|link| (range.clone(), link)))
        .peekable();
    while let Some((range, link)) = runs.next() {
        // Neighbouring runs of one link are one link.
        let mut end = range.end;
        while let Some((next, next_link)) = runs.peek() {
            if next.start == end && *next_link == link {
                end = next.end;
                runs.next();
            } else {
                break;
            }
        }
        text.push_str(&styled.text[at..end]);
        let shown = &styled.text[range.start..end];
        let address = link.strip_prefix("mailto:").unwrap_or(link);
        if shown != address && shown != link.as_str() {
            text.push_str(&format!(" <{address}>"));
        }
        at = end;
    }
    text.push_str(&styled.text[at..]);
    text
}

/// Plain text written so that it reads the same as the formatted version.
pub(crate) fn escape(text: &str) -> String {
    let mut out = String::with_capacity(text.len());
    for character in text.chars() {
        if matches!(
            character,
            '\\' | '*' | '_' | '`' | '[' | ']' | '<' | '>' | '#' | '~' | '|'
        ) {
            out.push('\\');
        }
        out.push(character);
    }
    out
}

/// What the formatting buttons write around the selection: the new text and
/// the selection afterwards. `anchor` and `cursor` are byte offsets.
pub(crate) fn format(
    kind: &str,
    text: &str,
    anchor: usize,
    cursor: usize,
) -> (String, usize, usize) {
    let valid = |offset: usize| {
        let mut offset = offset.min(text.len());
        while !text.is_char_boundary(offset) {
            offset -= 1;
        }
        offset
    };
    let (start, end) = {
        let (a, b) = (valid(anchor), valid(cursor));
        (a.min(b), a.max(b))
    };
    let selected = &text[start..end];
    let (before, after) = match kind {
        "bold" => ("**", "**"),
        "italic" => ("*", "*"),
        "underline" => ("<u>", "</u>"),
        "strike" => ("~~", "~~"),
        "link" => ("[", "](https://)"),
        _ => return (text.to_owned(), start, end),
    };
    let mut out = String::with_capacity(text.len() + before.len() + after.len());
    out.push_str(&text[..start]);
    out.push_str(before);
    out.push_str(selected);
    out.push_str(after);
    out.push_str(&text[end..]);
    if kind == "link" {
        // The address follows, ready to be typed over.
        let address = start + before.len() + selected.len() + "](".len();
        return (out, address, address + "https://".len());
    }
    let inner = start + before.len();
    (out, inner, inner + selected.len())
}

enum HtmlPart {
    Underline(bool),
    Break,
    Text(String),
}

/// The underline and break tags in a piece of inline HTML, with the text
/// between them; other tags drop out.
fn split_tags(html: &str) -> Vec<HtmlPart> {
    let mut parts = Vec::new();
    let mut rest = html;
    while let Some(open) = rest.find('<') {
        if open > 0 {
            parts.push(HtmlPart::Text(rest[..open].to_owned()));
        }
        let Some(close) = rest[open..].find('>') else {
            parts.push(HtmlPart::Text(rest[open..].to_owned()));
            return parts;
        };
        let tag = rest[open + 1..open + close]
            .trim()
            .trim_end_matches('/')
            .trim()
            .to_ascii_lowercase();
        match tag.as_str() {
            "u" | "ins" => parts.push(HtmlPart::Underline(true)),
            "/u" | "/ins" => parts.push(HtmlPart::Underline(false)),
            "br" => parts.push(HtmlPart::Break),
            _ => {}
        }
        rest = &rest[open + close + 1..];
    }
    if !rest.is_empty() {
        parts.push(HtmlPart::Text(rest.to_owned()));
    }
    parts
}

#[cfg(test)]
mod tests {
    use super::*;

    const SIGNATURE: &str = "**Ton Kersten**\n*Engineer* · <u>AT Computing</u>\n[Website](https://example.org) · `+31 24`";

    #[test]
    fn styled_keeps_every_line_and_its_marks() {
        let styled = styled(SIGNATURE);
        assert_eq!(
            styled.text,
            "Ton Kersten\nEngineer · AT Computing\nWebsite · +31 24"
        );
        let mark = |text: &str| {
            let start = styled.text.find(text).unwrap();
            styled
                .runs
                .iter()
                .find(|(range, _, _)| range.start == start)
                .map(|(range, marks, link)| (&styled.text[range.clone()], *marks, link.clone()))
        };
        assert_eq!(mark("Ton Kersten"), Some(("Ton Kersten", BOLD, None)));
        assert_eq!(mark("Engineer"), Some(("Engineer", ITALIC, None)));
        assert_eq!(
            mark("AT Computing"),
            Some(("AT Computing", UNDERLINE, None))
        );
        assert_eq!(
            mark("Website"),
            Some(("Website", 0, Some("https://example.org".into())))
        );
        assert_eq!(mark("+31 24"), Some(("+31 24", CODE, None)));
    }

    #[test]
    fn lists_and_paragraphs_become_lines() {
        assert_eq!(styled("Ton\n\n- one\n- two").text, "Ton\n\n• one\n• two");
        assert_eq!(styled("1. first\n2. second").text, "1. first\n2. second");
    }

    #[test]
    fn html_and_plain_text_follow_the_lines() {
        let html = html(SIGNATURE);
        assert!(html.contains("<strong>Ton Kersten</strong><br"), "{html}");
        assert!(html.contains("<u>AT Computing</u>"), "{html}");
        assert!(html.contains("href=\"https://example.org\""), "{html}");
        assert_eq!(
            plain(SIGNATURE),
            "Ton Kersten\nEngineer · AT Computing\nWebsite <https://example.org> · +31 24"
        );
        assert_eq!(
            plain("[me@example.org](mailto:me@example.org)"),
            "me@example.org"
        );
    }

    #[test]
    fn escaped_text_reads_as_written() {
        let text = "R&D *team* [lab]\n<me@example.org>";
        assert_eq!(styled(&escape(text)).text, text);
        assert!(styled(&escape(text)).runs.is_empty());
    }

    #[test]
    fn buttons_wrap_the_selection() {
        assert_eq!(
            format("bold", "Ton Kersten", 0, 3),
            ("**Ton** Kersten".into(), 2, 5)
        );
        assert_eq!(
            format("underline", "Ton", 3, 0),
            ("<u>Ton</u>".into(), 3, 6)
        );
        let (text, start, end) = format("link", "Site", 0, 4);
        assert_eq!(text, "[Site](https://)");
        assert_eq!(&text[start..end], "https://");
        assert_eq!(format("italic", "", 0, 0), ("**".into(), 1, 1));
    }
}
