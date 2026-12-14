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

/// ZapFast's releases and the names its installations have had.
const UPSTREAM: UpdateConfig = UpdateConfig {
    // Cask and bundle names from before the rename. This also accepts
    // fastsapp-* marker files and `fastsapp <version>` answers, which no
    // release produces.
    legacy_names: &["fastsapp"],
    macos: MacConfig {
        bundle_ids: &["me.paolino.fastsapp"],
        executable_names: &[],
        legacy_bundle_names: &["FastsApp.app"],
    },
    publisher_key: Some(include_str!("../assets/update-public-key.hex")),
    // The next release key, backed up outside GitHub. Releases stay signed
    // with the current key until installs trust this one too.
    additional_publisher_keys: &[include_str!("../assets/update-public-key-next.hex")],
    ..UpdateConfig::new(
        "crmne/zapfast",
        "ZapFast",
        "zapfast",
        env!("CARGO_PKG_VERSION"),
    )
};

/// Signed fork builds carry their own release feed and trust root.
pub const CONFIG: UpdateConfig = match (
    option_env!("ZAPFAST_PREVIEW_UPDATE_PUBLIC_KEY"),
    option_env!("ZAPFAST_PREVIEW_VERSION"),
) {
    (Some(public_key), Some(version)) => UpdateConfig {
        publisher_key: Some(public_key),
        prereleases: fastframe_update::Prereleases::WhenRunningPrerelease,
        ..UpdateConfig::new("shiyyaas/zapfast", "ZapFast Preview", "zapfast", version)
    },
    _ => UPSTREAM,
};

/// An updater on the proxy-aware reqwest client.
pub fn updater() -> anyhow::Result<Updater> {
    crate::proxy::https_ready();
    let mut builder = reqwest::blocking::Client::builder();
    if let Some(proxy) = crate::proxy::reqwest_proxy() {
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
        assert_eq!(CONFIG.slug, "zapfast");
        if let (Some(key), Some(version)) = (
            option_env!("ZAPFAST_PREVIEW_UPDATE_PUBLIC_KEY"),
            option_env!("ZAPFAST_PREVIEW_VERSION"),
        ) {
            assert_eq!(CONFIG.repository, "shiyyaas/zapfast");
            assert_eq!(CONFIG.current_version, version);
            assert_eq!(CONFIG.publisher_key, Some(key));
            assert!(CONFIG.additional_publisher_keys.is_empty());
            assert_eq!(
                CONFIG.prereleases,
                fastframe_update::Prereleases::WhenRunningPrerelease,
            );
        } else {
            assert_eq!(CONFIG.repository, "crmne/zapfast");
            assert_eq!(CONFIG.current_version, env!("CARGO_PKG_VERSION"));
        }
    }

    #[test]
    fn the_updater_starts_on_github() {
        assert!(updater().unwrap().source().is_github());
    }
}
