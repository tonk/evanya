//! Opt-in check for a newer Evanya release.
//!
//! Evanya only talks to the servers the user configured, so this is off until
//! the user turns it on in Settings > About. When on, it asks GitHub for the
//! release list once a day and says so in About; it never downloads or
//! installs anything. The request carries no identifying data: a fixed
//! User-Agent and nothing about the version, system, accounts or mail.

use std::time::{Duration, SystemTime, UNIX_EPOCH};

use evanya_core::models::Settings;
use slint::ComponentHandle;

use crate::{AppWindow, mail::CoreMailSource};

const RELEASES_API: &str = "https://api.github.com/repos/tonk/evanya/releases?per_page=20";
const REQUEST_TIMEOUT: Duration = Duration::from_secs(15);
/// An automatic check runs at most this often, counted across restarts.
const AUTOMATIC_INTERVAL_MS: i64 = 24 * 60 * 60 * 1000;
/// A release list is small; anything larger is not what was asked for.
const MAX_RESPONSE_BYTES: usize = 2 * 1024 * 1024;

/// Whether this installation can check. Flatpak and mobile stores deliver
/// updates themselves.
pub(crate) fn supported() -> bool {
    !cfg!(any(mobile, feature = "flatpak"))
}

/// A `major.minor.patch` version. A pre-release sorts below its release.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
struct Version {
    numbers: [u64; 3],
    is_release: bool,
}

impl Version {
    /// Reads `0.24.2`, `v0.24.2` and `v0.25.0-rc.1`; anything else is `None`.
    fn parse(text: &str) -> Option<Self> {
        let text = text.trim();
        let text = text.strip_prefix('v').unwrap_or(text);
        // `-` starts a pre-release; `+` only adds build metadata.
        let (core, is_release) = match text.find(['-', '+']) {
            Some(at) => (&text[..at], text.as_bytes()[at] == b'+'),
            None => (text, true),
        };
        let mut numbers = [0; 3];
        let mut parts = core.split('.');
        for number in &mut numbers {
            *number = parts.next()?.parse().ok()?;
        }
        parts.next().is_none().then_some(Self {
            numbers,
            is_release,
        })
    }
}

/// The result of a check.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) enum Outcome {
    /// This is the newest release.
    Current,
    /// A newer release exists, named as its tag without the leading `v`.
    Available(String),
}

/// The newest published release in a GitHub release list, compared with
/// `running`. Drafts and tags that are not versions are skipped.
fn newest_release(list: &str, running: &str) -> Result<Outcome, String> {
    let running = Version::parse(running).ok_or("this version number is not understood")?;
    let releases: Vec<serde_json::Value> =
        serde_json::from_str(list).map_err(|error| format!("unexpected answer: {error}"))?;
    let newest = releases
        .iter()
        .filter(|release| release["draft"].as_bool() != Some(true))
        .filter_map(|release| release["tag_name"].as_str())
        .filter_map(|tag| Version::parse(tag).map(|version| (version, tag)))
        .max_by_key(|(version, _)| *version);
    Ok(match newest {
        Some((version, tag)) if version > running => {
            Outcome::Available(tag.strip_prefix('v').unwrap_or(tag).to_owned())
        }
        _ => Outcome::Current,
    })
}

async fn fetch() -> Result<Outcome, String> {
    let client = reqwest::Client::builder()
        .user_agent("Evanya")
        .timeout(REQUEST_TIMEOUT)
        .build()
        .map_err(|error| error.to_string())?;
    let response = client
        .get(RELEASES_API)
        .header("Accept", "application/vnd.github+json")
        .send()
        .await
        .map_err(|error| error.to_string())?;
    if !response.status().is_success() {
        return Err(format!("the server answered {}", response.status()));
    }
    if response
        .content_length()
        .is_some_and(|length| length > MAX_RESPONSE_BYTES as u64)
    {
        return Err("the answer is too large".into());
    }
    let body = response.text().await.map_err(|error| error.to_string())?;
    if body.len() > MAX_RESPONSE_BYTES {
        return Err("the answer is too large".into());
    }
    newest_release(&body, env!("CARGO_PKG_VERSION"))
}

fn now_ms() -> i64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_or(0, |elapsed| elapsed.as_millis() as i64)
}

/// Whether the daily automatic check is due.
fn due(settings: &Settings, now: i64) -> bool {
    settings.check_for_updates
        && (settings.update_checked_at <= 0
            || now.saturating_sub(settings.update_checked_at) >= AUTOMATIC_INTERVAL_MS)
}

/// What About shows: `status` is "", "checking", "current", "available" or
/// "failed"; `latest` names the newer version when there is one.
fn show(app: &AppWindow, status: &str, latest: &str) {
    app.set_update_status(status.into());
    app.set_update_latest(latest.into());
}

/// Shows the saved preference in Settings.
pub(crate) fn apply(app: &AppWindow, settings: &Settings) {
    app.set_update_check_available(supported());
    app.set_check_for_updates(supported() && settings.check_for_updates);
}

/// Checks now and shows the outcome. `automatic` checks respect the daily
/// limit and the preference; the "Check now" button does not.
pub(crate) fn run(
    app: &AppWindow,
    core: CoreMailSource,
    runtime: &tokio::runtime::Handle,
    automatic: bool,
) {
    if !supported() {
        return;
    }
    show(app, "checking", "");
    let app_weak = app.as_weak();
    runtime.spawn(async move {
        if automatic {
            let due_now = match core.load_settings().await {
                Ok(settings) => due(&settings, now_ms()),
                Err(_) => false,
            };
            if !due_now {
                let _ = app_weak.upgrade_in_event_loop(|app| show(&app, "", ""));
                return;
            }
        }
        let outcome = fetch().await;
        if let Err(error) = &outcome {
            tracing::info!(%error, "update check failed");
        } else {
            let _ = core.record_update_check(now_ms()).await;
        }
        let _ = app_weak.upgrade_in_event_loop(move |app| match outcome {
            Ok(Outcome::Current) => show(&app, "current", ""),
            Ok(Outcome::Available(version)) => show(&app, "available", &version),
            Err(_) => show(&app, "failed", ""),
        });
    });
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn versions_compare_by_number_not_text() {
        let low = Version::parse("0.9.10").unwrap();
        let high = Version::parse("v0.24.2").unwrap();
        assert!(high > low);
        assert!(Version::parse("1.0.0").unwrap() > Version::parse("0.99.99").unwrap());
    }

    #[test]
    fn a_pre_release_sorts_below_its_release() {
        assert!(Version::parse("0.25.0-rc.1").unwrap() < Version::parse("0.25.0").unwrap());
        assert!(Version::parse("0.25.0-rc.1").unwrap() > Version::parse("0.24.9").unwrap());
    }

    #[test]
    fn text_that_is_not_a_version_is_rejected() {
        for text in ["", "latest", "1.2", "1.2.3.4", "v1.x.3"] {
            assert!(Version::parse(text).is_none(), "{text}");
        }
    }

    #[test]
    fn a_newer_release_is_offered() {
        let list = r#"[{"tag_name":"v0.24.2"},{"tag_name":"v0.25.0"},{"tag_name":"v0.24.1"}]"#;
        assert_eq!(
            newest_release(list, "0.24.2"),
            Ok(Outcome::Available("0.25.0".into()))
        );
    }

    #[test]
    fn the_same_or_an_older_release_is_current() {
        let list = r#"[{"tag_name":"v0.24.2"},{"tag_name":"v0.24.1"}]"#;
        assert_eq!(newest_release(list, "0.24.2"), Ok(Outcome::Current));
        assert_eq!(newest_release(list, "0.30.0"), Ok(Outcome::Current));
    }

    #[test]
    fn drafts_and_odd_tags_are_ignored() {
        let list =
            r#"[{"tag_name":"v9.0.0","draft":true},{"tag_name":"nightly"},{"tag_name":"v0.24.2"}]"#;
        assert_eq!(newest_release(list, "0.24.2"), Ok(Outcome::Current));
    }

    #[test]
    fn an_answer_that_is_not_a_release_list_is_an_error() {
        assert!(newest_release(r#"{"message":"rate limited"}"#, "0.24.2").is_err());
        assert!(newest_release("<html>", "0.24.2").is_err());
    }

    #[test]
    fn the_automatic_check_needs_the_preference_and_a_day() {
        let day = AUTOMATIC_INTERVAL_MS;
        let mut settings = Settings::default();
        assert!(!due(&settings, 10 * day), "off by default");
        settings.check_for_updates = true;
        assert!(due(&settings, 10 * day), "never checked");
        settings.update_checked_at = 10 * day - day / 2;
        assert!(!due(&settings, 10 * day), "checked half a day ago");
        settings.update_checked_at = 9 * day;
        assert!(due(&settings, 10 * day), "checked a day ago");
    }
}
