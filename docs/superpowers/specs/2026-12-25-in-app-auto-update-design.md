# Ammolite: in-app automatic update

Date: 2026-12-25
Status: approved

## Why

People who use Ammolite should not have to watch GitHub releases or repeat a manual download to stay current. The chosen direction is an updater inside the app: on launch the app quietly checks GitHub for a newer release, downloads the matching file in the background, verifies it, and installs it after the person confirms a restart, or silently on normal exit so the next launch is already updated.

## Goals

- Check GitHub once per app run at launch when automatic checks are enabled, and on demand from Settings.
- Download the correct release asset for Linux or Windows x86_64 in the background, verify its SHA-256 against a release checksum file, and stage it without blocking the UI or timer.
- Show the current version, progress, errors, and a `Check now` action in Settings > System, with a persistent `Restart now` banner outside Focus and mini when an update is ready.
- On explicit restart, save state, replace the executable using a small helper that waits for exit, and relaunch the new version. On normal exit with a verified staged update, replace the executable after exit without relaunching, so the next manual launch uses the new version. Settings copy states this plainly: nothing installs while the app stays open, and a ready update installs on `Restart now` or on a normal quit.
- Keep offline use fully functional. When the network is unavailable or the check fails, the app keeps working and reports the failure only in Settings.
- Keep the update policy transparent: one persisted setting, on by default, plus updated copy that replaces the old "no network calls" promise with "network only for update checks and downloads from GitHub."

## Non-goals

- macOS builds or updates, beta/canary channels, delta patches, rollback UI, or release notes rendering.
- Code signing, key management, or a separate update server. The current release binaries are unsigned.
- Installing without confirmation while the app is open, or forcing a restart during a focus session.
- Linux package-manager integration (apt, flatpak, snap) or updating read-only system installs.
- Telemetry, device identifiers, cookies, or authenticated GitHub requests.

## Anti-goals

- Never execute or stage a file that failed checksum verification or came from a URL other than the expected GitHub release.
- Never block the window, timer, or quit path on network I/O. A slow or dead network must not freeze the app.
- Never show update banners in Focus view or mini mode; those views stay time-only.
- Never lose task, timer, or settings data on update. Existing persistence and running-timer restore stay unchanged.
- Never silently change the user's data file schema beyond one new boolean setting.

## Constraints

- Rust, egui/eframe 0.37, existing single-executable release assets: `ammolite-linux-x86_64`, `ammolite-windows-x86_64.exe`, and `Ammolite-Setup-<version>.exe`, built by `.github/workflows/release.yml` from repository `domesticsilk/ammolite`.
- The app currently has no HTTP or TLS dependency, and release notes promise no network access. New direct dependencies are limited to a small blocking HTTPS client (`ureq` 3.x with `native-tls`, no default features) and `sha2`; no async runtime.
- Releases are not code-signed. The release workflow will publish a `SHA256SUMS` asset covering every published file.
- Settings gain one persisted field, `auto_check_updates: bool`, default `true`; older state files load with the default and no data migration is needed.
- No em dash in source, docs, or UI copy.

## Approaches considered

- Update behavior: (a) notify and open the release page, or (b) download and install inside the app. The person chose (b), so the updater owns download, verification, and replacement.
- Trigger: (a) fully automatic check and background download with confirmed install, (b) automatic check with a manual download button, or (c) manual check only. The person chose (a), with a setting to turn automatic checks off.
- Replacement mechanism: (a) run the NSIS installer on Windows and a shell script on Linux, or (b) copy the running executable to a temporary helper and have it wait for the app to exit, swap the staged executable into place, and optionally relaunch. Chosen (b): it treats the raw Linux binary and both Windows delivery forms the same way, does not depend on a shell or installer being present in the expected location, works without admin rights in user-writable locations, and is testable in a temporary directory.
- Network stack: (a) shell out to `curl`, (b) an async HTTP stack, or (c) blocking `ureq` in a worker thread with `sha2`. Chosen (c): no assumption that `curl` exists, no async runtime, and the blocking calls stay off the UI thread.
- Update source: GitHub's latest release API plus release assets and a new `SHA256SUMS` asset. A separate manifest server is not needed for this project.

## Design

### Release metadata and version comparison

- Request `https://api.github.com/repos/domesticsilk/ammolite/releases/latest` with `User-Agent: ammolite/<current version>` and `Accept: application/vnd.github+json`. No tokens, cookies, or query parameters.
- Read `tag_name` and `assets[]` (`name`, `browser_download_url`). Accept tags of the form `v<major>.<minor>.<patch>` or the same without `v`; compare numerically as three components. A release is newer only when strictly greater than `env!("CARGO_PKG_VERSION")`. An unparseable tag is an error, not an update.
- Pick exactly one asset by platform: `ammolite-linux-x86_64` on Linux, `ammolite-windows-x86_64.exe` on Windows. Other targets report that in-app updates are not supported. Also require `SHA256SUMS` in the same release.
- Only accept an asset or checksum download URL that starts with `https://github.com/domesticsilk/ammolite/releases/download/`. The downloader follows at most 5 redirects manually and validates every hop and the final URL: each must use HTTPS with no credentials and no IP-literal host, and each host must be `github.com` or a subdomain of `githubusercontent.com`. Other schemes, hosts, or an exhausted redirect chain are rejected before any bytes are read as an update.
- The release workflow generates `SHA256SUMS` after downloading all artifacts and before publishing, listing a lowercase SHA-256 and filename for every published file. Existing tags do not have this asset; an older latest release without `SHA256SUMS` reports an error instead of downloading unverified bytes.

### Check and download flow

- A background worker thread uses `ureq` with native TLS, a connect timeout of 5 seconds and a per-read timeout of 30 seconds. JSON parsing and checksum logic run off the UI thread. Results and progress travel to `App` through an `mpsc` channel polled in `App::logic`, using the same nonblocking pattern as the existing single-instance listener. The thread requests a repaint through the cloned egui context when it sends an event.
- Automatic check runs once per app run, starting shortly after launch when `auto_check_updates` is true. Manual `Check now` always starts a check. A second request is ignored while a check or download is active. Turning the setting off prevents future automatic checks but does not abort an in-flight download or discard an update that is already staged or downloading; once a verified file is staged, it still installs on `Restart now` or a normal quit because that step needs no network access.
- After finding a newer release, the worker automatically downloads `SHA256SUMS` and then the platform asset to `<data dir>/updates/<version>/<asset>.part`, streaming in chunks with a hard size cap of 100 MB and reporting downloaded/total progress when the response has a content length. It parses `SHA256SUMS` strictly: one matching line with a 64-character hex digest and the exact asset filename. The downloaded file must match that digest before the `.part` file is renamed to the final staged name. Any mismatch, missing asset, oversize response, cancellation, or network error deletes the partial file and records an error.
- Staged files live under the app data directory, not beside the executable, so the download works even when the install location is temporarily not writable. On startup, incomplete or stale update files are removed best-effort. No update metadata is persisted beyond the existing state file's new setting; a staged file that survives a crash is ignored unless a fresh check verifies it again.
- Errors from an automatic check are recorded quietly for Settings and do not open a banner. Errors from a manual check appear in the same Settings status area. The app remains fully usable offline.

### Applying an update

- `App` stores an in-memory update state: idle, checking, up to date, downloading with progress, ready with the staged path and version, or error. On ready, it also remembers whether the ready banner was dismissed for this run.
- `Restart now` (from the banner or Settings) saves state, sets the normal quit path so close-to-tray cannot swallow it, spawns the helper with relaunch enabled, and closes the window. The running timer needs no special handling: existing persisted `run_started_at` semantics and startup catch-up already restore it.
- Normal quit (tray Quit or window close when close-to-tray does not hide the window) with a verified staged update spawns the same helper without relaunch before the process exits. Hiding to the tray or closing to the tray is not an exit and does nothing.
- Helper spawn: copy the current executable to a temporary helper path and launch that copy with hidden arguments instead of a visible window: `--apply-update <staged path> <target path>` plus a relaunch flag. `main` handles this mode before the single-instance check and before creating a window. The helper's stdin is a pipe whose write end stays open in `App`; the helper reads until EOF, which happens when the parent process exits, so no PID polling or platform process API is needed.
- After EOF, the helper writes the staged bytes to a temporary file in the target's directory, applies executable permissions on Unix, swaps it into place with a backup-and-rollback sequence, and relaunches the target when requested. If the swap fails, the old executable stays in place; the app has already exited, so the next launch remains the old version and the user can retry. Before spawning the helper on `Restart now`, the app performs a best-effort write check in the target directory and in Settings reports an error instead of exiting when the install location is not writable. Non-writable system installs are a documented limit.
- Helper copies and failed staged files are cleaned up best-effort at later launches. The helper never downloads anything and never trusts a path it was not given by the running app after verification.

### UI and settings

- `Settings > System` gains an Updates block after `Launch at login`: a `Check for updates automatically` toggle (default On, description says `Check GitHub at launch and download new releases in the background. A downloaded update installs when you choose Restart now or quit Ammolite normally.`), a quiet `Version <version>` line, a 44 px `Check now` button, and a single status line with state-specific text such as `Checking...`, `Up to date`, `Downloading Ammolite <version>... 45%`, `Ammolite <version> is ready to install.`, or an error message. When ready, a 44 px `Restart now` button appears beside or below the status. Manual errors can be retried with `Check now`.
- A dedicated ready banner appears at the top of regular views (Main, Task details, Stats, Settings) and not in Focus or mini. It says `Ammolite <version> is ready to install.` with `Restart now` and `Later` actions, both 44 px targets. `Later` dismisses the banner for the current run only; it does not cancel the staged update or installation on normal quit, and Settings still shows the ready state. If both the banner and Settings are visible, they share the same update state and actions.
- Update state never changes the tab order or focus except for normal egui focus behavior when the user activates a button. Labels, roles, selected/disabled states, and reduced-motion behavior follow existing widgets. No new custom animation is added.

### Documentation and privacy wording

- README, site, and reference copy change from "no account or network" and "never uses the network" to state that Ammolite has no account and makes no network calls except checking and downloading updates from GitHub, with automatic checks disableable in Settings. Known limits gain the unsigned-binary and same-release-checksum limit, read-only install locations, and no macOS updater.
- DESIGN.md documents the Settings Updates block, the ready banner, and the helper/restart behavior. Verification records local test and release-workflow checks and clearly lists what could not be exercised live (real release publication, Windows runtime replacement, code signing).

## What is left to the builder

- Exact module split (pure version/checksum/release logic, network worker, apply helper) and the hidden CLI argument format.
- Specific copy beyond the strings above, spacing, and exact banner placement inside the existing banner stack, subject to the 44 px target and Focus/mini exclusions.
- Exact rollback mechanics for the Windows rename and the best-effort cleanup naming scheme.
- Test seams for local HTTP fixtures and helper execution in temporary directories.
- Plan-level order of implementation and checks.
