//! Versioned, metadata-only JSON for the Stealth Arcade frontend.
//! No command strings, credentials, automatic ROM discovery, or filesystem probes.
use irori_core::{GameInfo, Runner};
use irori_services::Backend;
use serde_json::{Value, json};
use std::path::PathBuf;

fn entry(game: &GameInfo, play_ready: bool) -> Option<Value> {
    if game.is_dlc
        || game.browser_url.is_some()
        || !matches!(
            game.runner(),
            Runner::Legendary
                | Runner::Gog
                | Runner::Nile
                | Runner::Steam
                | Runner::Recomp
                | Runner::Zoom
                | Runner::Itch
                | Runner::GameJolt
                | Runner::Launchers
                | Runner::Xbox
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
    Some(json!({
        "id": format!("{}/{}", id.runner.id(), id.app_name), "runner": id.runner.id(),
        "title": game.title, "installed": game.is_installed, "playReady": play_ready,
        "installPath": install_path, "executable": executable,
        "developer": game.developer, "publisher": game.publisher,
        "releaseDate": game.release_date, "genres": game.genres,
        "platformName": game.third_party_managed_app,
        "artwork": [game.art_cover.as_deref(), game.art_square.as_deref(), game.art_wide.as_deref()],
        "description": game.description, "installable": game.installable && game.runner().manages_installs(),
        "cover": game.art_cover,
    }))
}

pub fn collect(backend: &Backend, play_ready: impl Fn(&GameInfo) -> bool) -> Value {
    let user = backend.userdata.snapshot();
    let library = backend.library();
    let games: Vec<Value> = library
        .all_games()
        .filter(|game| !user.hidden.contains(&game.id().key()))
        .filter_map(|game| entry(game, play_ready(game)))
        .map(|mut record| {
            record["cover"] = record["cover"]
                .as_str()
                .and_then(|source| crate::local_art_path(source, irori_core::Paths::get()))
                .map_or(Value::Null, |file| json!(file));
            record
        })
        .collect();
    let stores: Vec<Value> = backend
        .stores()
        .map(|store| {
            json!({
                "id": store.runner().id(), "name": store.runner().store_name(),
                "connected": store.user().is_some(),
                "games": store.games().iter().filter(|game| !game.is_dlc).count(),
            })
        })
        .collect();
    json!({"version": 1, "arcadeProtocol": 1, "games": games, "stores": stores})
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn includes_optional_pc_stores_and_leaves_client_installs_to_the_client() {
        for runner in [
            Runner::Zoom,
            Runner::Itch,
            Runner::GameJolt,
            Runner::Launchers,
            Runner::Steam,
        ] {
            let game = GameInfo {
                runner: Some(runner),
                app_name: "fixture".into(),
                installable: true,
                ..Default::default()
            };
            let record = entry(&game, false).unwrap();
            assert_eq!(record["runner"], runner.id());
            assert_eq!(record["installable"], runner.manages_installs());
        }
    }
    #[test]
    fn exports_owned_uninstalled_games_without_creating_a_launch_command() {
        let game = GameInfo {
            runner: Some(Runner::Gog),
            app_name: "123".into(),
            title: "Fixture".into(),
            installable: true,
            release_date: Some("2020-03-04".into()),
            art_cover: Some("https://images.gog.com/fixture.jpg".into()),
            ..Default::default()
        };
        let record = entry(&game, false).unwrap();
        assert_eq!(record["id"], "gog/123");
        assert_eq!(record["installed"], false);
        assert!(record["installPath"].is_null());
        assert!(record.get("launchCommand").is_none());
        assert_eq!(record["releaseDate"], "2020-03-04");
        assert_eq!(record["artwork"][0], "https://images.gog.com/fixture.jpg");
    }
    #[test]
    fn omits_dlc_and_emulated_library_entries() {
        assert!(
            entry(
                &GameInfo {
                    runner: Some(Runner::Gog),
                    is_dlc: true,
                    ..Default::default()
                },
                false
            )
            .is_none()
        );
        assert!(
            entry(
                &GameInfo {
                    runner: Some(Runner::Emulation),
                    ..Default::default()
                },
                false
            )
            .is_none()
        );
    }
}
