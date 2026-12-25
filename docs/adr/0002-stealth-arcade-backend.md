# ADR-0002: Stealth Arcade backend interface

Status: Accepted for the Stealth fork
Date: 2026-12-24

This fork supplies store/port capabilities behind the owner's existing Electron Arcade UI. It keeps upstream store protocols and secret storage. It does not replace Arcade's theme, controls or layout.

Canonical install root: `C:\Games\Arcade`. This checkout is `backends\irori\source`; the runtime is `backends\irori\bin`. Set `IRORI_HOME` to `C:\Games\Arcade\runtime\irori`. The owner authorized PC stores before final ROM/port folders. Their configured Desktop profile's PC store state and cached art were copied locally into this independent profile, without moving games or modifying the original. Credentials retain upstream sealed storage and use the existing OS keyring. Preserve account/store choices. Automatic updates and controller ownership stay off in this backend profile; Arcade owns controller input.

Set `ARCADE_PC_ONLY=1` for store-only inventory, sync, account setup and launch operations. Store construction then excludes Emulation, Recomp, Sideload and PSN entirely, rather than filtering ROM results after scanning. Steam/Epic/GOG/Amazon/ZOOM/itch/Game Jolt/third-party launcher metadata remain available. The profile also keeps unfinished ROM/Recomp source inputs empty. Do not remove the PC-only scope until the owner confirms retro/port directories.

## Interface

| Command | Result |
| --- | --- |
| `arcade-backend-info` | Protocol/version JSON, without initializing stores or paths |
| `arcade-library` | Cached owned/installed game metadata, JSON protocol 1 |
| `arcade-refresh` | Explicit store refresh then the same JSON |
| `arcade-recomp-catalog` | On-demand Recomp catalog JSON |
| `install runner/app --path DIR --platform windows` | Existing install pipeline/progress; Recomp catalog resolved before lookup |
| `--safe-mode --minimized --launch runner/app --wait` | Existing launch/wait lifecycle while keeping Irori's window out of the foreground |

JSON game fields: `id`, `runner`, `title`, `installed`, `playReady`, `installPath`, `executable`, `developer`, `publisher`, `description`, `installable`, `cover`. No shell commands or credentials. DLC, browser-only entries, emulated/console games and hidden games are excluded. Covers resolve to existing local files only; no art download. Optional PC stores are supported. Client-managed stores export installable=false. A `stores` array contains ID, name, connection flag and game count without account identity. Read-only CLI deliberately skips sealed credentials; the frontend preserves last verified connection flags from explicit sync instead of treating cached reads as sign-outs.

Each installed copy remains identifiable; Arcade validates exact C:/F: install folders from configured store metadata. Missing/moving copies remain owned but unplayable. E: copies are omitted. New install destinations still need owner confirmation. Windows third-party launcher registry probes may emit diagnostics before the final single JSON line; the frontend parses and validates that final line.

The installed export implementation and its existing tests were extracted unchanged from the app into `crates/library-export` (`irori-library-export`), alongside the new metadata-only Arcade export. This keeps the app below its existing source-size ceiling and isolates export tests from GPUI. The crate depends on the backend facade, core, runtime and existing extras, with no new third-party dependency or concrete store dependency. Port-specific readiness is supplied by the app as a callback; the original installed JSON contract remains version 1.

The separate Arcade catalog owns the visible games, favorites, bookmarks and local session presentation. Irori continues to maintain its own store state. Do not sum both applications' playtime figures.

## ROM discovery restriction

Automatic host/mounted-drive discovery is disabled in this fork. `discover_rom_roots()` returns no roots, and the constructed Recomp store uses `with_layout` with automatic discovery off. Existing helpers accepting explicit roots remain available for offline tests. The Arcade profile keeps ROM source arrays empty; manual original-data setup is deferred. This protects the owner's unrelated E: exports and unavailable network shares.

The raw Irori UI is a manual account-setup surface. The normal Arcade flow uses narrow IDs and the JSON interface. PC store metadata and explicit account sync are authorized now; ROM/port discovery and new installs remain deferred. Do not attach E: copies or open Recomp as part of PC store sync.

## Build

The metadata bridge also exports `releaseDate`, `genres`, `platformName` and ordered `artwork` source candidates. These are presentation metadata only. Arcade's explicit enrichment command downloads public raster covers into its project cache through an allowlisted HTTPS transport. Source URLs never become renderer network access or launch targets. Store copies retain separate backend identities while the frontend groups matching releases and presents a platform chooser.

Use Rust 1.98.1 already installed on this PC, pinned dependency lock, `CARGO_TARGET_DIR=C:\Games\Arcade\.cache\irori-target`, and project work/TEMP paths. `cargo build --offline --locked --profile quick -p irori -j 4`. From the Arcade checkout, `pnpm deploy:irori` verifies protocol metadata, copies the binary and writes the source/hash pin. Review and commit both repositories with the updated handoff.

This pass does not change upstream update defaults. Automatic game updates remain off. Store accounts, downloads, original-data linking, global game quit and physical controllers require follow-up validation with confirmed folders. See the current Arcade `STEALTH_LOCAL_HANDOFF.md` for observed validation.
