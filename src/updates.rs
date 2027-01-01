//! Self-update from GitHub releases, through fastframe-update.
//!
//! The crate checks for a newer release, refuses package-managed copies,
//! downloads and verifies the update against the publisher signature, and
//! hands it to a helper that installs it and rolls back if it does not start.
//! ZapFast keeps its names, its key, its proxy and its interface.

pub use fastframe_update::{
    CHECK_INTERVAL, DownloadState, Installation, Kind, Prepared, Release, Source, Unsupported,
    Updater,
};
use fastframe_update::{MacConfig, ReqwestTransport, UpdateConfig};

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

/// ZapFast's releases and the names its installations have had.
pub const CONFIG: UpdateConfig = UpdateConfig {
    legacy_names: &[],
    macos: MacConfig {
        bundle_ids: &["io.github.t0ma5.zapdark"],
        executable_names: &[],
        legacy_bundle_names: &[],
    },
    // No publisher key: ZapDark only asks which release is the newest, and
    // never downloads or installs one.
    mac_target: fastframe_update::MacTarget::Arm64Only,
    ..UpdateConfig::new(
        "t0ma5/zapdark",
        "ZapDark",
        "zapdark",
        env!("CARGO_PKG_VERSION"),
    )
};

/// An updater on the proxy-aware reqwest client.
pub fn updater() -> anyhow::Result<Updater> {
    crate::proxy::https_ready();
    let mut builder = reqwest::blocking::Client::builder();
    if let Some(proxy) = crate::proxy::reqwest_proxy().map_err(anyhow::Error::msg)? {
        builder = builder.proxy(proxy);
    }
    Ok(Updater::new(CONFIG, ReqwestTransport::new(builder)?))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn update_config_is_valid() {
        CONFIG.validate().unwrap();
        assert_eq!(CONFIG.current_version, env!("CARGO_PKG_VERSION"));
        assert_eq!(CONFIG.slug, "zapdark");
    }

    #[test]
    fn the_updater_starts_on_github() {
        assert!(updater().unwrap().source().is_github());
    }
}
