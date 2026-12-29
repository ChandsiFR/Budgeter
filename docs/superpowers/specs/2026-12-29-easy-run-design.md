# Budgeter - Easy ways to run the app (short design)

**Date:** 29/12/2026
**Status:** Approved
**Size:** Small change

## Intent and why

Today Budgeter only starts by opening `dist\Budgeter.exe` inside the
repository folder. `dist/` is not in git and there is no shortcut,
installer or release, so everyday use and use on another PC are awkward.

The user picked three outcomes:

1. **Install a copy with shortcuts** - a Desktop icon and a Start Menu entry
   pointing at an installed copy, refreshed by one script.
2. **Type `budgeter` anywhere** - the command resolves on the existing PATH,
   so Win+R or a terminal opens it.
3. **GitHub Release** - a downloadable `Budgeter.exe` attached to a release.

## Approaches considered

- A shortcut straight to `dist\Budgeter.exe` was offered but not chosen: it
  breaks if the repo moves and leaves no command or downloadable copy.
- Editing the user PATH to add a new folder was rejected: `~/.cargo/bin`
  already exists and is on PATH, so no environment changes are needed.
- Running `cargo install --path .` for the command was rejected in favour of
  copying the same built exe, so the installed app, the command and `dist`
  are byte-identical and installed by one script.

## Design

### `install.ps1` (new, repository root)

No admin rights, no registry edits, no PATH edits, never touches budget data
(`%APPDATA%\Budgeter` stays where it is).

1. If any `Budgeter`/`budgeter` process is running, ask it to close
   (`CloseMainWindow`), wait up to 6 s, and fail with a clear message if it
   is still running.
2. From the repository root (`$PSScriptRoot`), run
   `cargo build --release --locked --bin budgeter`.
3. Refresh `dist\Budgeter.exe` from `target\release\budgeter.exe`.
4. Install the app copy to `%LOCALAPPDATA%\Programs\Budgeter\Budgeter.exe`.
5. Install the command copy to `%USERPROFILE%\.cargo\bin\budgeter.exe`
   (same bytes; that folder is already on the user PATH, so `budgeter`
   works in Win+R and terminals without changing PATH).
6. Create or overwrite two shortcuts with `WScript.Shell`:
   - Desktop: `<Desktop>\Budgeter.lnk`
   - Start Menu: `<Start Menu Programs>\Budgeter.lnk`
   Both target `%LOCALAPPDATA%\Programs\Budgeter\Budgeter.exe`, icon
   `...,0` (the embedded app icon), description "Budgeter - simple monthly
   budget", working directory the install folder.
7. Print a short summary: version, installed paths, shortcut paths, and how
   to launch it (Desktop icon, Start Menu search, Win+R `budgeter`).

Idempotent: running it again rebuilds and replaces the copies/shortcuts.
Re-run it after code changes to update the installed copy and command.

No uninstaller is added; removing the two exe files and two shortcuts is
enough (or ask for one later).

### README

- New **Install / run it** section near Quick start:
  - `.\install.ps1` (plus the `powershell -ExecutionPolicy Bypass -File .\install.ps1`
    fallback if script execution is blocked), and what it installs.
  - Day-to-day launch: Desktop icon, Start Menu search, or Win+R/terminal
    `budgeter`.
  - Download link to the latest GitHub Release and a note that the unsigned
    exe may show Windows SmartScreen (More info -> Run anyway).
  - Reminder to re-run the script after rebuilding changes.
- Project layout gets `install.ps1`.

### GitHub Release

- Tag `v0.1.0` on the final `main` commit after the script is merged; push
  `main` and the tag to `origin` (ChandsiFR/Budgeter).
- Release title "Budgeter v0.1.0", short notes covering the main features
  (monthly dashboard, bills and paid tracking, savings rate, Can I pay this?,
  automatic rollover and Start next month early, 12 languages, light/dark/auto
  theme, app icon), with the verified `Budgeter.exe` attached as the asset.
- README links to `https://github.com/ChandsiFR/Budgeter/releases/latest`.
- Publishing uses the GitHub credential already stored on this PC through the
  API; the token is never printed or stored in the repo.

## Verification

- Run `install.ps1` twice; both exit 0 and leave exactly the expected files.
- `dist\Budgeter.exe`, `%LOCALAPPDATA%\Programs\Budgeter\Budgeter.exe` and
  `%USERPROFILE%\.cargo\bin\budgeter.exe` have the same SHA-256.
- Desktop and Start Menu shortcuts exist and resolve to the installed exe
  with the icon set.
- `Get-Command budgeter` resolves; launching `budgeter` opens the app
  (headless/temp data smoke first, then open the real app from the Desktop
  shortcut and confirm it shows the existing live data).
- `cargo fmt --check`, `cargo clippy --all-targets -- -D warnings`,
  `cargo test` still pass.
- Release API shows tag `v0.1.0` and asset `Budgeter.exe`; a fresh download
  of the asset matches the local exe SHA-256.

## My calls (flag if you disagree)

- The `budgeter` command is an exact copy of the installed exe in the
  existing `~/.cargo\bin` folder rather than a `.cmd` shim (no console flash,
  no PATH changes).
- Version/tag `v0.1.0` to match `Cargo.toml`.
- Shortcuts are named "Budgeter" on both the Desktop and Start Menu.
- The script closes a running Budgeter gracefully before replacing files.
