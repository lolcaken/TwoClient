use cargo_packager_updater::{Config, Error, Update, UpdaterBuilder, WindowsConfig, check_update};
use twoclient_java::{HostArch, HostOs, HostTarget};

pub const RELEASES_URL: &str = "https://github.com/lolcaken/TwoClient/releases/latest";

/// TwoClient's own update channel. The upstream OneLauncher key/endpoint do
/// not ship in this fork (F02): until a TwoClient signing key and release
/// hosting exist, both variables are unset and updating is disabled.
fn update_channel() -> Option<(String, String)> {
    let endpoint = std::env::var("TWOCLIENT_UPDATE_ENDPOINT").ok()?;
    let pubkey = std::env::var("TWOCLIENT_UPDATE_PUBKEY").ok()?;
    if endpoint.trim().is_empty() || pubkey.trim().is_empty() {
        return None;
    }
    Some((endpoint, pubkey))
}

pub fn can_self_update() -> bool {
    if cfg!(debug_assertions) || update_channel().is_none() {
        return false;
    }

    if ["TWOCLIENT_DISABLE_AUTOUPDATE", "ONECLIENT_DISABLE_AUTOUPDATE"]
        .into_iter()
        .any(|name| {
            std::env::var_os(name).is_some_and(|val| val.eq_ignore_ascii_case("1"))
        })
    {
        return false;
    }

    #[cfg(target_os = "linux")]
    {
        std::env::var_os("APPIMAGE").is_some()
    }
    #[cfg(not(target_os = "linux"))]
    {
        true
    }
}

pub fn check_for_update() -> anyhow::Result<Option<Update>> {
    let Some((endpoint, pubkey)) = update_channel() else {
        tracing::info!("TwoClient update channel is not configured; skipping update check");
        return Ok(None);
    };
    let current: cargo_packager_updater::semver::Version = env!("CARGO_PKG_VERSION").parse()?;
    let config = Config {
        endpoints: vec![endpoint.parse()?],
        pubkey: pubkey.into(),
        // The NSIS installer recreates the desktop and start menu shortcuts on every passive
        // install unless told not to, which brings back a shortcut the user deleted
        windows: Some(WindowsConfig {
            installer_args: Some(vec!["/NS".into()]),
            ..Default::default()
        }),
    };

    if let Some(target) = native_update_target(HostTarget::CURRENT, HostTarget::native().arch) {
        let native = UpdaterBuilder::new(current.clone(), config.clone())
            .target(target)
            .build()?
            .check();
        match native {
            Err(Error::TargetNotFound(_)) => {
                tracing::info!(
                    target,
                    "release has no native build, keeping this architecture"
                );
            }
            result => return Ok(result?),
        }
    }

    Ok(check_update(current, config)?)
}

fn native_update_target(built_for: HostTarget, native: HostArch) -> Option<&'static str> {
    match (built_for.os, built_for.arch, native) {
        (HostOs::Windows, HostArch::X86_64, HostArch::Aarch64) => Some("windows-aarch64"),
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn update_channel_is_none_when_unconfigured() {
        // SAFETY: no other test in this binary reads these variables.
        unsafe {
            std::env::remove_var("TWOCLIENT_UPDATE_ENDPOINT");
            std::env::remove_var("TWOCLIENT_UPDATE_PUBKEY");
        }
        assert!(update_channel().is_none());
        assert!(!can_self_update());
    }

    #[test]
    fn only_an_emulated_windows_x64_build_moves_to_arm64() {
        let target = |os, arch, native| native_update_target(HostTarget { arch, os }, native);
        let (x64, arm64) = (HostArch::X86_64, HostArch::Aarch64);

        assert_eq!(target(HostOs::Windows, x64, arm64), Some("windows-aarch64"));
        assert_eq!(target(HostOs::Windows, x64, x64), None);
        assert_eq!(target(HostOs::Windows, arm64, arm64), None);
        assert_eq!(target(HostOs::MacOs, x64, arm64), None);
    }
}
