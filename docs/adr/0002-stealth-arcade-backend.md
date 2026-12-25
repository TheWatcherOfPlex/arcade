# ADR-0002: Stealth Arcade backend interface

Status: Accepted for the Stealth fork
Date: 2026-12-24

This fork supplies store/port capabilities behind the owner's existing Electron Arcade UI. It keeps upstream store protocols and secret storage. It does not replace Arcade's theme, controls or layout.

Canonical install root: `C:\Games\Arcade`. This checkout is `backends\irori\source`; the runtime is `backends\irori\bin`. Set `IRORI_HOME` to `C:\Games\Arcade\runtime\irori`. The Arcade adapter seeds a separate offline profile while game directories are pending, with automatic updates, controller input, Steam disk detection, third-party detection, news, deals and ROM sources disabled. Do not reuse another Irori profile.

## Interface

| Command | Result |
| --- | --- |
| `arcade-backend-info` | Protocol/version JSON, without initializing stores or paths |
| `arcade-library` | Cached owned/installed game metadata, JSON protocol 1 |
| `arcade-refresh` | Explicit store refresh then the same JSON |
| `arcade-recomp-catalog` | On-demand Recomp catalog JSON |
| `install runner/app --path DIR --platform windows` | Existing install pipeline/progress; Recomp catalog resolved before lookup |
| `--safe-mode --minimized --launch runner/app --wait` | Existing launch/wait lifecycle while keeping Irori's window out of the foreground |

JSON game fields: `id`, `runner`, `title`, `installed`, `playReady`, `installPath`, `executable`, `developer`, `publisher`, `description`, `installable`, `cover`. No shell commands or credentials. DLC, browser-only entries, emulated games, unsupported stores and hidden games are excluded. Each installed copy remains identifiable; Arcade filters paths against its explicitly approved roots before serving IDs or forming launches.

The installed export implementation and its existing tests were extracted unchanged from the app into `crates/library-export` (`irori-library-export`), alongside the new metadata-only Arcade export. This keeps the app below its existing source-size ceiling and isolates export tests from GPUI. The crate depends on the backend facade, core, runtime and existing extras, with no new third-party dependency or concrete store dependency. Port-specific readiness is supplied by the app as a callback; the original installed JSON contract remains version 1.

The separate Arcade catalog owns the visible games, favorites, bookmarks and local session presentation. Irori continues to maintain its own store state. Do not sum both applications' playtime figures.

## ROM discovery restriction

Automatic host/mounted-drive discovery is disabled in this fork. `discover_rom_roots()` returns no roots, and the constructed Recomp store uses `with_layout` with automatic discovery off. Existing helpers accepting explicit roots remain available for offline tests. The Arcade profile keeps ROM source arrays empty; manual original-data setup is deferred. This protects the owner's unrelated E: exports and unavailable network shares.

The raw Irori UI is only a future manual account-setup surface. The normal Arcade game flow uses narrow IDs and the JSON interface. Do not enable game discovery or downloads before the owner supplies final directories. Do not scan E:, import another launcher, or open the Recomp storefront as part of this preparation pass.

## Build

Use Rust 1.98.1 already installed on this PC, pinned dependency lock, `CARGO_TARGET_DIR=C:\Games\Arcade\.cache\irori-target`, and project work/TEMP paths. `cargo build --offline --locked --profile quick -p irori -j 4`. From the Arcade checkout, `pnpm deploy:irori` verifies protocol metadata, copies the binary and writes the source/hash pin. Review and commit both repositories with the updated handoff.

This pass does not change upstream update defaults. Automatic game updates remain off. Store accounts, downloads, original-data linking, global game quit and physical controllers require follow-up validation with confirmed folders. See the current Arcade `STEALTH_LOCAL_HANDOFF.md` for observed validation.
