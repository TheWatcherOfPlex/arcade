//! Versioned, metadata-only JSON for the Stealth Arcade frontend.
//! No command strings, credentials, automatic ROM discovery, or filesystem probes.
use irori_core::{GameInfo, Runner};
use irori_services::Backend;
use serde_json::{Value, json};
use std::path::PathBuf;

fn entry(game: &GameInfo) -> Option<Value> {
    if game.is_dlc
        || game.browser_url.is_some()
        || !matches!(
            game.runner(),
            Runner::Legendary | Runner::Gog | Runner::Nile | Runner::Steam | Runner::Recomp
        )
    {
        return None;
    }
    let id = game.id();
    let install_path = game
        .install
        .as_ref()
        .map(|install| install.install_path.clone());
    let executable = game.install.as_ref().and_then(|install| {
        if install.executable.is_empty() {
            return None;
        }
        let file = PathBuf::from(&install.executable);
        Some(if file.is_absolute() {
            file
        } else {
            PathBuf::from(&install.install_path).join(file)
        })
    });
    #[cfg(feature = "store-recomp")]
    let port = (game.runner() == Runner::Recomp)
        .then(|| {
            crate::stores::RECOMP
                .get()
                .and_then(|store| store.recomp_status(&game.app_name))
        })
        .flatten();
    #[cfg(feature = "store-recomp")]
    let play_ready = game.is_installed
        && port.as_ref().is_none_or(|status| {
            status.has_executable && !matches!(status.byod, irori_recomp::ByodState::Pending)
        });
    #[cfg(not(feature = "store-recomp"))]
    let play_ready = game.is_installed;
    Some(json!({
        "id": format!("{}/{}", id.runner.id(), id.app_name), "runner": id.runner.id(),
        "title": game.title, "installed": game.is_installed, "playReady": play_ready,
        "installPath": install_path, "executable": executable,
        "developer": game.developer, "publisher": game.publisher,
        "description": game.description, "installable": game.installable,
        "cover": game.art_cover,
    }))
}

pub fn collect(backend: &Backend) -> Value {
    let user = backend.userdata.snapshot();
    let library = backend.library();
    let games: Vec<Value> = library
        .all_games()
        .filter(|game| !user.hidden.contains(&game.id().key()))
        .filter_map(|game| entry(game))
        .collect();
    json!({"version": 1, "arcadeProtocol": 1, "games": games})
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn exports_owned_uninstalled_games_without_creating_a_launch_command() {
        let game = GameInfo {
            runner: Some(Runner::Gog),
            app_name: "123".into(),
            title: "Fixture".into(),
            installable: true,
            ..Default::default()
        };
        let record = entry(&game).unwrap();
        assert_eq!(record["id"], "gog/123");
        assert_eq!(record["installed"], false);
        assert!(record["installPath"].is_null());
        assert!(record.get("launchCommand").is_none());
    }
    #[test]
    fn omits_dlc_and_emulated_library_entries() {
        assert!(
            entry(&GameInfo {
                runner: Some(Runner::Gog),
                is_dlc: true,
                ..Default::default()
            })
            .is_none()
        );
        assert!(
            entry(&GameInfo {
                runner: Some(Runner::Emulation),
                ..Default::default()
            })
            .is_none()
        );
    }
}
