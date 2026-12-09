# Earmate for Sony

A Windows app, written in Rust, that sets up Sony headphones and keeps music loud during online
meetings. See `README.md` for what it does and `CONTEXT.md` for the words used in the code.

- `crates/protocol`: Sony's headphone protocol, pure logic, no I/O
- `crates/core`: device state, Meeting Mode, settings, behind small traits (test here with fakes)
- `crates/app`: the Windows app (Tauri 2 window, tray, WinRT Bluetooth, Windows audio settings).
  `src/bridge.rs` is all the window sees (a Snapshot) and may ask for (Actions); test there
- `crates/app/ui`: the window's UI (React, Tailwind CSS, shadcn/ui, Motion). Words come from
  `crates/app/src/i18n.rs` via the generated `ui/src/strings.json`

Checks: `cargo fmt --all`, `cargo clippy --workspace --all-targets -- -D warnings`,
`cargo test --workspace`. Type-check the Windows-only code from Linux with
`cargo check -p earmate --target x86_64-pc-windows-gnu`. UI checks, in `crates/app/ui`: `npm test`,
`npm run build`. After changing strings in `i18n.rs`, run `EARMATE_WRITE_STRINGS=1 cargo test -p earmate i18n`.
Preview the UI in a browser with `npm run dev`; run the whole app with `npm run tauri dev -- -- -- --demo`.
Enable the commit hook once per clone: `git config core.hooksPath .githooks`.

Releases: bump the version in `Cargo.toml`, `crates/app/ui/package.json` and `packaging/AppxManifest.xml`,
write `docs/releases/vX.Y.Z.md` (what changed, in plain words), merge, then push the `vX.Y.Z` tag.
CI attaches the exe and MSIX and uses that file plus `docs/releases/how-to-run.md` as the notes.

## Agent skills

### Issue tracker

Issues live in GitHub Issues on `thuo-huynh/earmate-for-sony`. See `docs/agents/issue-tracker.md`.

### Triage labels

The five default labels: `needs-triage`, `needs-info`, `ready-for-agent`, `ready-for-human`, `wontfix`. See `docs/agents/triage-labels.md`.

### Domain docs

Single-context: one `CONTEXT.md` and `docs/adr/` at the repo root. See `docs/agents/domain.md`.
