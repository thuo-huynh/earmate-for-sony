# Earmate for Sony

A Windows app, written in Rust, that sets up Sony headphones and keeps music loud during online
meetings. See `README.md` for what it does and `CONTEXT.md` for the words used in the code.

- `crates/protocol`: Sony's headphone protocol, pure logic, no I/O
- `crates/core`: device state, Meeting Mode, settings, behind small traits (test here with fakes)
- `crates/app`: the Windows app (egui, tray, WinRT Bluetooth, Windows audio settings)

Checks: `cargo fmt --all`, `cargo clippy --workspace --all-targets -- -D warnings`,
`cargo test --workspace`. Type-check the Windows-only code from Linux with
`cargo check -p earmate --target x86_64-pc-windows-gnu`. Try the UI with `cargo run -p earmate -- --demo`.
Enable the commit hook once per clone: `git config core.hooksPath .githooks`.

## Agent skills

### Issue tracker

Issues live in GitHub Issues on `thuo-huynh/earmate-for-sony`. See `docs/agents/issue-tracker.md`.

### Triage labels

The five default labels: `needs-triage`, `needs-info`, `ready-for-agent`, `ready-for-human`, `wontfix`. See `docs/agents/triage-labels.md`.

### Domain docs

Single-context: one `CONTEXT.md` and `docs/adr/` at the repo root. See `docs/agents/domain.md`.
