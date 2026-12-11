//! Web and mail addresses in plain text, so a plain-text message shows them
//! as links: `https://…`, `http://…`, `www.…`, `mailto:…` and bare
//! `name@example.org`. An HTML message gets the same for the addresses its
//! sender did not link.

use std::borrow::Cow;
use std::ops::Range;

/// Elements whose text is never linked: links already, and text that is
/// not read as text.
const UNLINKED: [&str; 7] = [
    "a", "button", "script", "select", "style", "textarea", "title",
];

/// `html` with the bare addresses in its text made links. Tags, comments and
/// the text inside the elements of [`UNLINKED`] stay as they are.
pub(crate) fn link_html(html: &str) -> Cow<'_, str> {
    let lower = html.to_ascii_lowercase();
    if !(lower.contains("http") || lower.contains("www.") || lower.contains('@')) {
        return Cow::Borrowed(html);
    }
    let mut out = String::with_capacity(html.len() + html.len() / 16);
    let mut inside: Vec<&str> = Vec::new();
    let mut at = 0;
    let bytes = html.as_bytes();
    while at < html.len() {
        if html[at..].starts_with("<!--") {
            let end = html[at..]
                .find("-->")
                .map_or(html.len(), |end| at + end + 3);
            out.push_str(&html[at..end]);
            at = end;
            continue;
        }
        if bytes[at] == b'<' {
            let end = tag_end(html, at);
            let tag = &html[at..end];
            out.push_str(tag);
            at = end;
            let Some((name, closing)) = tag_name(tag) else {
                continue;
            };
            let Some(unlinked) = UNLINKED.iter().find(|candidate| **candidate == name) else {
                continue;
            };
            if closing {
                if let Some(index) = inside.iter().rposition(|open| open == unlinked) {
                    inside.truncate(index);
                }
            } else if !tag.ends_with("/>") {
                // Script and style text may hold "<": skip to its end tag.
                if matches!(name.as_str(), "script" | "style") {
                    let close = format!("</{name}");
                    let end = lower[at..].find(&close).map_or(html.len(), |end| at + end);
                    out.push_str(&html[at..end]);
                    at = end;
                } else {
                    inside.push(unlinked);
                }
            }
            continue;
        }
        let end = html[at..].find('<').map_or(html.len(), |end| at + end);
        let text = &html[at..end];
        if inside.is_empty() {
            let mut written = 0;
            for (range, target) in find(text) {
                out.push_str(&text[written..range.start]);
                out.push_str("<a href=\"");
                out.push_str(&target.replace('"', "&quot;"));
                out.push_str("\">");
                out.push_str(&text[range.clone()]);
                out.push_str("</a>");
                written = range.end;
            }
            out.push_str(&text[written..]);
        } else {
            out.push_str(text);
        }
        at = end;
    }
    Cow::Owned(out)
}

/// The end of the tag that starts at `start`, past its `>`; quoted
/// attribute values may hold a `>`.
fn tag_end(html: &str, start: usize) -> usize {
    let mut quote = None;
    for (offset, byte) in html.as_bytes()[start + 1..].iter().enumerate() {
        match (quote, byte) {
            (None, b'"' | b'\'') => quote = Some(*byte),
            (Some(open), _) if open == *byte => quote = None,
            (None, b'>') => return start + 1 + offset + 1,
            _ => {}
        }
    }
    html.len()
}

/// A tag's name in lower case, and whether it closes an element.
fn tag_name(tag: &str) -> Option<(String, bool)> {
    let inner = tag.strip_prefix('<')?;
    let (closing, inner) = match inner.strip_prefix('/') {
        Some(rest) => (true, rest),
        None => (false, inner),
    };
    let name = inner
        .split(|c: char| c.is_whitespace() || c == '>' || c == '/')
        .next()?
        .to_ascii_lowercase();
    (!name.is_empty() && name.chars().all(|c| c.is_ascii_alphanumeric())).then_some((name, closing))
}

/// The addresses in `text`, in order: where each stands and what it opens.
pub(crate) fn find(text: &str) -> Vec<(Range<usize>, String)> {
    let mut links = Vec::new();
    let mut next = 0;
    while next < text.len() {
        let Some(relative) = text[next..].find(|c: char| !c.is_whitespace()) else {
            break;
        };
        let start = next + relative;
        let end = text[start..]
            .find(char::is_whitespace)
            .map_or(text.len(), |relative| start + relative);
        next = end;
        if let Some((range, target)) = link_in(text, start, end) {
            links.push((range, target));
        }
    }
    links
}

/// The link in the word `text[start..end]`, without the quotes, brackets and
/// sentence marks around it.
fn link_in(text: &str, start: usize, end: usize) -> Option<(Range<usize>, String)> {
    let word = &text[start..end];
    let leading = word.len() - word.trim_start_matches(['<', '(', '[', '"', '\'']).len();
    let mut token = &word[leading..];
    // Sentence marks after an address are not part of it, and neither is a
    // closing bracket the address did not open, as in (see https://x.org).
    loop {
        let trimmed = token.trim_end_matches(['.', ',', ';', ':', '!', '?', '"', '\'', '>']);
        let trimmed = match trimmed.chars().last() {
            Some(close @ (')' | ']' | '}')) => {
                let open = match close {
                    ')' => '(',
                    ']' => '[',
                    _ => '{',
                };
                let opened = trimmed.matches(open).count();
                let closed = trimmed.matches(close).count();
                if closed > opened {
                    &trimmed[..trimmed.len() - 1]
                } else {
                    trimmed
                }
            }
            _ => trimmed,
        };
        if trimmed.len() == token.len() {
            break;
        }
        token = trimmed;
    }
    let lower = token.to_ascii_lowercase();
    let target = if lower.starts_with("https://") || lower.starts_with("http://") {
        (token.len() > lower.find("://")? + 3).then(|| token.to_owned())?
    } else if lower.starts_with("mailto:") {
        email_like(&token["mailto:".len()..]).then(|| token.to_owned())?
    } else if lower.starts_with("www.") {
        host_like(&token[4..]).then(|| format!("https://{token}"))?
    } else if email_like(token) {
        format!("mailto:{token}")
    } else {
        return None;
    };
    let from = start + leading;
    Some((from..from + token.len(), target))
}

/// `name@host.tld`, with nothing that cannot be in an address.
fn email_like(value: &str) -> bool {
    let address = value.split('?').next().unwrap_or_default();
    let Some((local, domain)) = address.split_once('@') else {
        return false;
    };
    !local.is_empty()
        && local
            .chars()
            .all(|c| c.is_alphanumeric() || "!#$%&'*+-/=^_`{|}~.".contains(c))
        && host_like(domain)
        && !domain.contains('/')
}

/// A host with a dot and a top-level name of letters, such as example.org,
/// perhaps followed by a path.
fn host_like(value: &str) -> bool {
    let host = value.split(['/', '?', '#', ':']).next().unwrap_or_default();
    let Some((name, tld)) = host.rsplit_once('.') else {
        return false;
    };
    !name.is_empty()
        && tld.len() >= 2
        && tld.chars().all(char::is_alphabetic)
        && host
            .chars()
            .all(|c| c.is_alphanumeric() || c == '-' || c == '.')
}

#[cfg(test)]
mod tests {
    use super::find;

    fn links(text: &str) -> Vec<(&str, String)> {
        find(text)
            .into_iter()
            .map(|(range, target)| (&text[range], target))
            .collect()
    }

    #[test]
    fn web_and_mail_addresses_become_links() {
        assert_eq!(
            links("See https://example.org/a?b=1, or www.evanya.org."),
            [
                (
                    "https://example.org/a?b=1",
                    "https://example.org/a?b=1".to_owned()
                ),
                ("www.evanya.org", "https://www.evanya.org".to_owned()),
            ]
        );
        assert_eq!(
            links("Mail ton@example.nl or mailto:help@example.org?subject=Hi"),
            [
                ("ton@example.nl", "mailto:ton@example.nl".to_owned()),
                (
                    "mailto:help@example.org?subject=Hi",
                    "mailto:help@example.org?subject=Hi".to_owned()
                ),
            ]
        );
    }

    #[test]
    fn brackets_and_sentence_marks_stay_outside() {
        assert_eq!(
            links("<https://example.org/x> (see http://a.org/b) \"www.c.org\"!"),
            [
                ("https://example.org/x", "https://example.org/x".to_owned()),
                ("http://a.org/b", "http://a.org/b".to_owned()),
                ("www.c.org", "https://www.c.org".to_owned()),
            ]
        );
        // A bracket the address opened stays in it.
        assert_eq!(
            links("https://en.wikipedia.org/wiki/Unix_(disambiguation)."),
            [(
                "https://en.wikipedia.org/wiki/Unix_(disambiguation)",
                "https://en.wikipedia.org/wiki/Unix_(disambiguation)".to_owned()
            )]
        );
    }

    #[test]
    fn bare_addresses_in_html_become_links_and_the_rest_stays() {
        let html = concat!(
            "<p class=\"x>y\">Visit https://example.org/?a=1&amp;b=2 today.</p>",
            "<a href=\"https://linked.org\">https://linked.org</a>",
            "<style>a<b { color: red } www.style.org</style>",
            "<script>if (a<b) { go('https://s.org') }</script>",
            "<!-- www.comment.org --><img src=\"https://img.org/x.png\">",
            "<p>Mail <b>ton@example.nl</b></p>",
        );
        let linked = super::link_html(html);
        assert!(linked.contains(
            "Visit <a href=\"https://example.org/?a=1&amp;b=2\">https://example.org/?a=1&amp;b=2</a> today."
        ));
        assert!(linked.contains("<a href=\"https://linked.org\">https://linked.org</a>"));
        assert!(linked.contains("<style>a<b { color: red } www.style.org</style>"));
        assert!(linked.contains("go('https://s.org')"));
        assert!(linked.contains("<!-- www.comment.org -->"));
        assert!(linked.contains("<img src=\"https://img.org/x.png\">"));
        assert!(linked.contains("<b><a href=\"mailto:ton@example.nl\">ton@example.nl</a></b>"));
        assert_eq!(linked.matches("<a ").count(), 3);
        // Nothing to link: the same text, not a copy.
        assert!(matches!(
            super::link_html("<p>Hello</p>"),
            std::borrow::Cow::Borrowed(_)
        ));
    }

    #[test]
    fn ordinary_words_stay_text() {
        assert!(links("version 1.2.3, e.g. this, a@b, https://, www.x, @home").is_empty());
    }
}
