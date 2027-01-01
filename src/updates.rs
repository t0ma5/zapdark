//! Asks GitHub whether a newer ZapDark has been released. Nothing is ever
//! downloaded or installed here: the release's page does that, in the browser.

use std::io::Read;
use std::time::Duration;

use serde::Deserialize;

/// How long an answer stands before the next automatic check.
pub const CHECK_INTERVAL: Duration = Duration::from_secs(24 * 60 * 60);

const LATEST: &str = "https://api.github.com/repos/t0ma5/zapdark/releases/latest";
const PAGES: &str = "https://github.com/t0ma5/zapdark/";

/// The most of an answer that is read.
const ANSWER_LIMIT: u64 = 1024 * 1024;

/// A newer release than the running app.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Release {
    /// The version number, without a leading `v`.
    pub version: String,
    /// The release page, with the download and the release notes.
    pub url: String,
}

/// How the last check for a newer release went. A release it found is
/// `App::update`, which outlives later checks.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub enum CheckState {
    /// No check has finished since ZapFast started.
    #[default]
    Unchecked,
    Checking,
    /// GitHub answered.
    Checked,
    /// GitHub could not be asked, and why.
    Failed(String),
}

#[derive(Deserialize)]
struct Latest {
    tag_name: String,
    html_url: String,
}

/// The newest release, when it is newer than the running app. Blocks.
pub fn check() -> anyhow::Result<Option<Release>> {
    crate::proxy::https_ready();
    let mut builder = reqwest::blocking::Client::builder()
        .user_agent(concat!("ZapDark/", env!("CARGO_PKG_VERSION")))
        .timeout(Duration::from_secs(20));
    if let Some(proxy) = crate::proxy::reqwest_proxy().map_err(anyhow::Error::msg)? {
        builder = builder.proxy(proxy);
    }
    let response = builder
        .build()?
        .get(LATEST)
        .header("Accept", "application/vnd.github+json")
        .send()?;
    // No release has been published yet.
    if response.status() == reqwest::StatusCode::NOT_FOUND {
        return Ok(None);
    }
    let mut body = Vec::new();
    response
        .error_for_status()?
        .take(ANSWER_LIMIT)
        .read_to_end(&mut body)?;
    newer(&body, env!("CARGO_PKG_VERSION"))
}

/// The release GitHub's answer names, when it is newer than `current`.
fn newer(answer: &[u8], current: &str) -> anyhow::Result<Option<Release>> {
    let latest: Latest = serde_json::from_slice(answer)?;
    anyhow::ensure!(
        latest.html_url.starts_with(PAGES),
        "the release is not one of ZapDark's"
    );
    let version = latest.tag_name.trim_start_matches('v').to_owned();
    Ok((numbers(&version) > numbers(current)).then_some(Release {
        version,
        url: latest.html_url,
    }))
}

/// The numbers of a version, to compare: `0.23.0.1` comes after `0.23.0`.
fn numbers(version: &str) -> Vec<u64> {
    version
        .split(['-', '+'])
        .next()
        .unwrap_or_default()
        .split('.')
        .map(|part| part.parse().unwrap_or(0))
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn answer(tag: &str, page: &str) -> Vec<u8> {
        serde_json::to_vec(&serde_json::json!({ "tag_name": tag, "html_url": page })).unwrap()
    }

    #[test]
    fn only_a_higher_version_is_newer() {
        let page = "https://github.com/t0ma5/zapdark/releases/tag/x";
        for (tag, found) in [
            ("v0.23.0", false),
            ("v0.22.9", false),
            ("v0.23.0.1", true),
            ("v0.23.1", true),
            ("v0.100.0", true),
            ("v1.0.0", true),
        ] {
            let release = newer(&answer(tag, page), "0.23.0").unwrap();
            assert_eq!(release.is_some(), found, "{tag}");
        }
        let release = newer(&answer("v1.0.0", page), "0.23.0").unwrap().unwrap();
        assert_eq!(
            (release.version.as_str(), release.url.as_str()),
            ("1.0.0", page)
        );
    }

    #[test]
    fn an_answer_about_something_else_is_refused() {
        let elsewhere = answer("v9.0.0", "https://example.org/zapdark");
        assert!(newer(&elsewhere, "0.23.0").is_err());
        assert!(newer(b"<html>", "0.23.0").is_err());
    }
}
