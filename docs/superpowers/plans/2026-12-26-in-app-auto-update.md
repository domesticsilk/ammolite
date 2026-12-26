# Ammolite in-app automatic update implementation plan

Spec: `docs/superpowers/specs/2026-12-25-in-app-auto-update-design.md`
Date: 2026-12-26
Status: ready

Work locally on `main`. Never stage or commit `docs/screenshots/` changes. No push, tag, release, or workflow dispatch.

## Task 1: Publish SHA256SUMS from the release workflow

Files: `.github/workflows/release.yml`

1. In the `release` job, after `actions/download-artifact@v4` and before `Publish release`, add:

```yaml
      - name: Generate checksums
        run: |
          cd dist
          sha256sum * > /tmp/SHA256SUMS
          mv /tmp/SHA256SUMS SHA256SUMS
```

2. Verify locally with a temporary directory:

```bash
tmp=$(mktemp -d)
printf 'a' > "$tmp/ammolite-linux-x86_64"
printf 'b' > "$tmp/ammolite-windows-x86_64.exe"
printf 'c' > "$tmp/Ammolite-Setup-0.5.0.exe"
(cd "$tmp" && sha256sum * > /tmp/SHA256SUMS && mv /tmp/SHA256SUMS SHA256SUMS)
(cd "$tmp" && sha256sum -c SHA256SUMS)
rm -rf "$tmp"
```

3. Commit: `ci: publish SHA256SUMS with release assets`

## Task 2: Add update dependencies and pure update logic

Files: `Cargo.toml`, `Cargo.lock`, `src/lib.rs`, `src/update.rs`

1. Add to `[dependencies]` in `Cargo.toml`:

```toml
ureq = { version = "3.6.0", default-features = false, features = ["native-tls"] }
sha2 = "0.10.9"
```

Run `cargo check --offline` to update `Cargo.lock` from the local registry cache, then confirm `cargo test --locked` still builds.

2. Add `pub mod update;` to `src/lib.rs`.

3. Create `src/update.rs` with these public items and exact behavior:

```rust
pub const CURRENT_VERSION: &str = env!("CARGO_PKG_VERSION");
pub const RELEASES_API: &str =
    "https://api.github.com/repos/domesticsilk/ammolite/releases/latest";
pub const DOWNLOAD_PREFIX: &str =
    "https://github.com/domesticsilk/ammolite/releases/download/";
pub const CHECKSUM_ASSET: &str = "SHA256SUMS";
pub const MAX_ASSET_BYTES: u64 = 100 * 1024 * 1024;
pub const MAX_REDIRECTS: usize = 5;
```

- `parse_version(tag: &str) -> Result<(u64, u64, u64), String>`: strip one optional leading `v`, split on `.`, require exactly three non-empty ASCII digit components, parse each as `u64`. Reject anything else with `Release tag {tag} is not a version.`
- `is_newer(tag: &str, current: &str) -> Result<bool, String>`: parse both and return `tag > current` as tuples.
- `platform_asset() -> Option<&'static str>`: `ammolite-linux-x86_64` on `linux` + `x86_64`, `ammolite-windows-x86_64.exe` on `windows` + `x86_64`, otherwise `None`.
- `validate_url(url: &str) -> Result<(), String>`: require `https://`, parse authority up to `/`, `?`, or `#`; reject empty authority, `@` credentials, `:` (ports and IPv6 literals), whitespace/control characters, and any host that is an IPv4 literal (all digits and dots). Lowercase the host and require `host == "github.com" || host.ends_with(".githubusercontent.com")`.
- `validate_download_url(url: &str) -> Result<(), String>`: require `url.starts_with(DOWNLOAD_PREFIX)` then `validate_url(url)`.
- `parse_checksum(text: &str, asset: &str) -> Result<String, String>`: split lines, trim trailing `\r`; for each line split on ASCII whitespace; require exactly two fields when the second field equals `asset`; the first field must be 64 ASCII hex characters; require exactly one matching line; return the lowercase digest. Any malformed matching line, zero matches, or more than one match is an error.
- `sha256_hex(bytes: &[u8]) -> String`: lowercase hex of `Sha256::digest(bytes)`.
- `pub struct ReleaseInfo { pub version: String, pub asset_url: String, pub checksum_url: String }`.
- `parse_release_for(json: &str, asset: &str, validate: &dyn Fn(&str) -> Result<(), String>) -> Result<ReleaseInfo, String>`: deserialize `{ tag_name: String, assets: [{ name, browser_download_url }] }`; parse the tag with `parse_version` and normalize `version` to `major.minor.patch`; require exactly one asset named `asset`, exactly one named `SHA256SUMS`, and no duplicate matching names; validate both URLs with `validate`; return the URLs. Missing asset, missing checksum, duplicate, invalid JSON, or invalid URL is an error.
- `parse_release(json: &str) -> Result<ReleaseInfo, String>`: call `parse_release_for` with `platform_asset()` (error `In-app updates are not supported on this platform.` when `None`) and `&validate_download_url`.
- `UpdateState` enum: `Idle`, `Checking`, `UpToDate`, `Downloading { version: String, downloaded: u64, total: Option<u64> }`, `Ready { version: String, path: PathBuf }`, `Error(String)`.
  - `status_text(&self) -> String`: `Not checked yet.`, `Checking...`, `Up to date`, `Downloading Ammolite {version}... {pct}%` when total is `Some(t)` with `t > 0` (`pct = downloaded * 100 / t`, clamped to 100) else `Downloading Ammolite {version}...`, `Ammolite {version} is ready to install.`, or the error text.
  - `is_busy(&self) -> bool`: true for `Checking` and `Downloading`.
  - `ready(&self) -> Option<(&str, &Path)>`: `Some((version, path))` for `Ready`.
- `UpdateEvent` enum: `UpToDate`, `Downloading { version, downloaded, total }`, `Ready { version, path }`, `Error(String)`.

4. Add unit tests in `src/update.rs` covering: version parsing and comparison (with/without `v`, equal, lower, malformed), URL validation (accepted GitHub and `*.githubusercontent.com`, rejected HTTP, credentials, IPv4, IPv6, port, lookalike hosts, download prefix), checksum parsing (valid, uppercase digest, duplicate line, wrong filename, short/non-hex digest), release parsing for both platform asset names, missing checksum, missing asset, duplicate asset, bad URL, malformed tag, and `status_text` for every state.

5. Run `cargo fmt --all`, `cargo test --locked update::`, `cargo clippy --locked --all-targets -- -D warnings`.

6. Commit: `feat(update): add version, URL, and checksum validation`

## Task 3: Add the background check and download worker

Files: `src/update.rs`

1. Add a `ureq` agent helper:

```rust
fn agent() -> ureq::Agent {
    let config = ureq::Agent::config_builder()
        .max_redirects(0)
        .http_status_as_error(false)
        .timeout_connect(Some(Duration::from_secs(5)))
        .timeout_per_read(Some(Duration::from_secs(30)))
        .build();
    ureq::Agent::new_with_config(config)
}
```

2. Add `fetch_following(agent, start, validate_start, validate_hop) -> Result<ureq::http::Response<ureq::Body>, String>`:
   - Validate `start` with `validate_start`.
   - Send `GET` with `User-Agent: ammolite/{CURRENT_VERSION}` and `Accept: application/vnd.github+json`.
   - On 301/302/303/307/308: require a `Location` header, resolve absolute `https://`/`http://`, `//host/...`, `/path`, or a path relative to the current URL; reject anything else; validate the next URL with `validate_hop`; stop with `GitHub sent too many redirects.` after `MAX_REDIRECTS` redirects.
   - On any other non-2xx status return `GitHub returned HTTP {status}.`.
   - Return the 2xx response.

3. Add `read_limited(response, limit) -> Result<Vec<u8>, String>` using `response.body_mut().with_config().limit(limit + 1).reader()`, reading to end and rejecting more than `limit` bytes.

4. Add `download_asset(agent, url, asset, expected, version, data_dir, validate_start, validate_hop, send) -> Result<PathBuf, String>`:
   - Fetch with redirect validation; reject `Content-Length` above `MAX_ASSET_BYTES`.
   - Create `<data_dir>/updates/<version>/`; stream into `<asset>.part` in 64 KiB chunks while hashing with `Sha256`; abort above `MAX_ASSET_BYTES`.
   - Send `UpdateEvent::Downloading` initially and then when the whole percent changes, at least every 512 KiB, or at completion.
   - On EOF compare the lowercase digest with `expected`; mismatch returns `Downloaded update did not match its checksum.`.
   - Remove any existing final file, rename `.part` to `<asset>`, and return the final path.
   - On any error remove the `.part` file.

5. Add `check_and_download_with(api_url, asset, validate_start, validate_hop, data_dir, send) -> Result<(), String>`:
   - Fetch the API JSON (2 MiB cap) with `validate_start = |_| Ok(())` and `validate_hop`.
   - Parse with `parse_release_for(json, asset, validate_start)`.
   - If `!is_newer(&info.version, CURRENT_VERSION)?`, send `UpToDate` and return.
   - Fetch `checksum_url` (1 MiB cap), parse the checksum for `asset`.
   - Send `Downloading { version, downloaded: 0, total: None }`, download the asset, send `Ready { version, path }`.

6. Add `check_and_download(data_dir, send) -> Result<(), String>` using `platform_asset()`, `RELEASES_API`, `validate_download_url`, and `validate_url`.

7. Add `spawn_worker(ctx: egui::Context, tx: Sender<UpdateEvent>, data_dir: PathBuf)`:
   - Spawn a thread that wraps `check_and_download` in `catch_unwind`; send `Error` for returned errors or panics.
   - Each send calls `ctx.request_repaint()` after a successful channel send.

8. Add `cleanup_stale(data_dir: &Path)`: best-effort `remove_dir_all(data_dir.join("updates"))`.

9. Add tests with a local `TcpListener` HTTP fixture on `127.0.0.1:0`:
   - Full flow: release JSON with tag `v99.0.0`, checksum and asset served locally, permissive validators; assert `Downloading` and `Ready` events and staged bytes.
   - Checksum mismatch: assert `Error`, no `.part`, and no final file.
   - Redirect: one redirect to the asset succeeds; a redirect loop fails after 5 hops.
   - Oversize `Content-Length` above `MAX_ASSET_BYTES` fails without creating a final file.
   - `cleanup_stale` removes a populated `updates` directory.

10. Run `cargo fmt --all`, `cargo test --locked update::`, `cargo clippy --locked --all-targets -- -D warnings`.

11. Commit: `feat(update): check GitHub and stage verified downloads`

## Task 4: Add the apply helper and hidden CLI mode

Files: `src/update.rs`, `src/main.rs`

1. Add to `src/update.rs`:
   - `can_write_install_dir(target: &Path) -> Result<(), String>`: create and remove a probe file `.ammolite-write-test-<pid>` in the target's parent; error text `Ammolite cannot update its install folder: {err}`.
   - `parse_helper_args(args: &[String]) -> Result<(PathBuf, PathBuf, bool), String>`: accept exactly `<staged> <target>` or `<staged> <target> --relaunch`; anything else is `Invalid update helper arguments.`.
   - `apply_update(staged: &Path, target: &Path, relaunch: bool) -> Result<(), String>`:
     - Write a temp file `.<target name>.ammolite-new` in the target directory by copying `staged`; set mode `0o755` on Unix.
     - Remove any stale `.<target name>.ammolite-old`; if the target exists rename it to the backup.
     - Rename the temp file to the target; on failure rename the backup back to the target, remove the temp file, and return an error.
     - On success remove the backup and the staged file best-effort.
     - If `relaunch`, spawn the target; return an error if spawning fails.
     - Remove the temp file on any failure before the swap.
   - `apply_helper_args(args: &[String]) -> Result<(), String>`: parse then call `apply_update`.
   - `helper_main(args: &[String]) -> i32`: read stdin to EOF, run `apply_helper_args`, best-effort remove the current helper executable, return 0 on success and 1 on error.
   - `spawn_helper_from(exe, staged, target, relaunch, helper_dir) -> Result<ChildStdin, String>`: create `helper_dir`, copy `exe` to `helper_dir/ammolite-update-helper-<pid>` (`.exe` on Windows), set `0o755` on Unix, spawn with `--apply-update <staged> <target>` and optional `--relaunch`, `stdin(Stdio::piped())`, stdout/stderr null, return the child stdin handle.
   - `spawn_helper(staged, target, relaunch, data_dir) -> Result<ChildStdin, String>`: use `std::env::current_exe()` and `data_dir.join("updates")` as the helper directory.

2. In `src/main.rs`, before `single_instance()`:

```rust
let args: Vec<String> = std::env::args().collect();
if args.get(1).map(String::as_str) == Some("--apply-update") {
    std::process::exit(ammolite::update::helper_main(&args[2..]));
}
```

3. Add tests in `src/update.rs`:
   - `apply_update` replaces target content, sets executable mode on Unix, removes backup and staged file.
   - `apply_update` with a non-empty directory at the backup path fails and leaves the target unchanged and no temp file.
   - `parse_helper_args` accepts both forms and rejects missing/extra arguments.
   - `can_write_install_dir` succeeds in a temp directory and fails for a missing directory.
   - `#[cfg(unix)]` `spawn_helper_from` copies an executable shell script, launches it with the arguments, and the script writes a marker after stdin EOF; drop the returned stdin and wait for the marker.

4. Run `cargo fmt --all`, `cargo test --locked update::`, `cargo clippy --locked --all-targets -- -D warnings`.

5. Commit: `feat(update): add helper to swap and relaunch the executable`

## Task 5: Add the setting and App update lifecycle

Files: `src/model.rs`, `src/app.rs`

1. `src/model.rs`:
   - Add `#[serde(default = "default_true")] pub auto_check_updates: bool,` to `Settings`.
   - Set `auto_check_updates: true` in `Default for Settings`.
   - Add tests: default is true, JSON missing the field loads true, roundtrip false.

2. `src/app.rs`:
   - Add fields to `App`: `pub update: crate::update::UpdateState`, `pub update_banner_dismissed: bool`, `update_rx: Option<std::sync::mpsc::Receiver<crate::update::UpdateEvent>>`, `update_helper_stdin: Option<std::process::ChildStdin>`, `auto_check_done: bool`, `auto_check_at: Option<std::time::Instant>`, `quit_update_handled: bool`.
   - Initialize them in `App::new` (`Idle`, `false`, `None`, `None`, `false`, `None`, `false`) and call `crate::update::cleanup_stale(&app.store.dir)` before returning.
   - Add `pub fn set_auto_check_updates(&mut self, enabled: bool)` that saves only on change and never touches `self.update`.
   - Add `pub fn check_now(&mut self, ctx: &egui::Context)`: return if `self.update.is_busy()` or `Ready`; set `Checking`, create channel, store receiver, call `crate::update::spawn_worker(ctx.clone(), tx, self.store.dir.clone())`.
   - Add `fn poll_update(&mut self)`: drain `update_rx` with `try_recv`; map events to `UpdateState`; on `Ready` reset `update_banner_dismissed = false`; on disconnect clear `update_rx` and if state is still `Checking` or `Downloading` set `Error("The update check stopped.".to_owned())`.
   - Add `fn maybe_auto_check(&mut self, ctx: &egui::Context)`: if `auto_check_done` return; if the setting is off set `auto_check_done = true` and return; on first call set `auto_check_at = Some(Instant::now() + 1s)` and request repaint after 1s; once due set `auto_check_done = true` and call `check_now(ctx)`.
   - Add `pub fn update_banner_visible(&self) -> bool`: true only for `Ready`, not dismissed, `view != View::FocusMode`, and `!self.mini`.
   - Add `pub fn dismiss_update_banner(&mut self)`.
   - Add `fn install_on_exit(&mut self, relaunch: bool) -> Result<(), String>`: clone the staged path from `Ready`; get `current_exe`; call `can_write_install_dir`; call `spawn_helper`; store the returned stdin in `update_helper_stdin`.
   - Add `pub fn restart_for_update(&mut self, ctx: &egui::Context)`: return unless `Ready`; `save()`; on `install_on_exit(true)` success set `allow_quit = true`, `quit_update_handled = true`, and send `ViewportCommand::Close`; on error set `self.update = UpdateState::Error(message)`.
   - In `logic`, before the close handling: call `self.poll_update()` and `self.maybe_auto_check(ctx)`. Change the close block so that when `close_requested` is true and the hide-to-tray branch does not run and `!self.quit_update_handled`, set `quit_update_handled = true` and call `let _ = self.install_on_exit(false);`.
   - Add tests: setting persistence and toggle-off leaves `Ready`/`Downloading` untouched; `poll_update` transitions and Ready resets dismissal; `update_banner_visible` false in Focus and mini and after dismissal; `check_now` ignored while `Checking` or `Ready`; `restart_for_update` no-op when not Ready.

3. Run `cargo fmt --all`, `cargo test --locked`, `cargo clippy --locked --all-targets -- -D warnings`.

4. Commit: `feat(update): wire background checks, quit install, and restart`

## Task 6: Add Settings Updates block and ready banner

Files: `src/app.rs`, `src/ui/settings.rs`, `src/ui/mod.rs`

1. `src/app.rs`:
   - Add `Focus` variants `SettingsAutoUpdate`, `SettingsCheckNow`, `SettingsRestartNow`.
   - Add them to the handled-elsewhere match arm in `route_keys`.
   - In `route_settings_keys`: `SettingsAutoUpdate` handles left/right/activate like other toggles via `set_auto_check_updates`; `SettingsCheckNow` calls `check_now(ctx)` on activate; `SettingsRestartNow` calls `restart_for_update(ctx)` on activate.
   - In `focus_cycle` for Settings insert `SettingsAutoUpdate`, `SettingsCheckNow` after `SettingsAutostart`, and `SettingsRestartNow` after `SettingsCheckNow` only when `matches!(self.update, UpdateState::Ready { .. })`.
   - Update `SETTINGS_ORDER` to include the three new variants in the same order and adjust its length.
   - Update the existing settings tab-cycle test to include `SettingsAutoUpdate` and `SettingsCheckNow` between `SettingsAutostart` and `SettingsCopy`, and add a ready-state test that includes `SettingsRestartNow`.

2. `src/ui/settings.rs`, inside the `System` section after the `Launch at login` toggle and its error:
   - Add `ui.add_space(20.0)`.
   - `field(ui, "Check for updates automatically", "Check GitHub at launch and download new releases in the background. A downloaded update installs when you choose Restart now or quit Ammolite normally.", p);`
   - `toggle_track(ui, app, app.state.settings.auto_check_updates, Focus::SettingsAutoUpdate, width, p, App::set_auto_check_updates);`
   - Quiet version line: `Version {update::CURRENT_VERSION}` in `p.ink_muted`.
   - `Check now` via `widgets::button(ui, "Check now", widgets::Kind::Secondary, !busy, p)` where `busy = app.update.is_busy() || matches!(app.update, UpdateState::Ready { .. })`; reveal focus when `app.focus == Focus::SettingsCheckNow`; on click call `app.check_now(ui.ctx())` and set focus.
   - Status line from `app.update.status_text()` wrapped; use `p.danger` for `Error`, `p.ink` for `Ready`, `p.ink_muted` otherwise.
   - When `Ready`, show `widgets::button(ui, "Restart now", widgets::Kind::Primary, true, p)`, reveal focus for `Focus::SettingsRestartNow`, and call `app.restart_for_update(ui.ctx())` on click.
   - Add a render test that sets each update state and asserts the version line, `Check now`, status text, and `Restart now` appear when expected.

3. `src/ui/mod.rs`:
   - In `banners`, capture the ready version when `app.update_banner_visible()`; render a new `update_banner` row with text `Ammolite {version} is ready to install.` and 44 px `Restart now` and `Later` text buttons; call `app.restart_for_update(ui.ctx())` or `app.dismiss_update_banner()` after rendering.
   - Keep the existing banner stack order; place the update banner after the reminder banners.
   - Add a render test: in `View::Main` with `Ready` the banner text and both buttons appear; in `View::FocusMode` and with `mini = true` they do not.

4. Run `cargo fmt --all`, `cargo test --locked`, `cargo clippy --locked --all-targets -- -D warnings`.

5. Commit: `feat(ui): add update settings block and ready banner`

## Task 7: Update docs, site copy, and privacy wording

Files: `README.md`, `docs/reference.md`, `DESIGN.md`, `site/index.html`

1. Replace the old no-network claims:
   - README: product line, privacy bullet, and data section say no account and no network calls except checking and downloading updates from GitHub, with automatic checks disableable in Settings.
   - `docs/reference.md`: data location and Settings summary mention the Updates block, `auto_check_updates`, and the GitHub-only network use.
   - `site/index.html`: meta description, Open Graph description, lead, and footer say no account and network only for GitHub update checks and downloads.
2. Add known limits: unsigned binaries, same-release checksum limitation (older releases without `SHA256SUMS` report an error), read-only install locations, and no macOS updater.
3. `DESIGN.md`: add an Updates section documenting the Settings block, ready banner exclusion from Focus and mini, helper/restart behavior, normal-quit install, and the setting semantics.
4. Run `python3 scripts/check_site.py`, `git diff --check`, and check changed files for `U+2014`.
5. Commit: `docs: document in-app updates and network policy`

## Task 8: Verification and final review

1. Run the full local checks:

```bash
cargo fmt --all -- --check
cargo test --locked
cargo clippy --locked --all-targets -- -D warnings
python3 scripts/check_site.py
git diff --check
```

2. Check no em dash in changed source and docs:

```bash
git diff --name-only HEAD~7..HEAD | xargs grep -n $'\u2014' && exit 1 || true
```

3. Live Xvfb check with an isolated data directory:
   - Build debug binary.
   - Start Xvfb, run the app with `AMMOLITE_DATA_DIR` pointing at a temp directory, `XDG_SESSION_TYPE=x11`, and `WAYLAND_DISPLAY` unset.
   - Open Settings, confirm the Updates block shows `Version 0.5.0`, the toggle, `Check now`, and `Not checked yet.`.
   - Click `Check now` against the real GitHub latest release; confirm the status moves through checking/up-to-date or an error without freezing the timer, and capture the Settings view.
   - Exercise `Later` and Focus/mini exclusion with a fixture state if a real ready update is not available (unit tests cover the state logic; live check records what was actually observed).
4. Append a verification round to `docs/verification.md` with commands, test counts, live observations, and explicit unverified items: real release publication, Windows runtime replacement, code signing, physical desktop/tray behavior.
5. Commit verification docs.
6. Run a fresh whole-branch review subagent against the spec and plan; fix any Critical or Important findings and rerun checks.
7. Remove the plan workspace only if the workflow requires it; keep the spec and plan committed. Do not push, tag, release, or stage `docs/screenshots/`.
