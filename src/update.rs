use std::fs;
use std::io::{Read, Write};
use std::path::{Path, PathBuf};
use std::process::{ChildStdin, Command, Stdio};
use std::sync::mpsc::Sender;
use std::time::Duration;

use serde::Deserialize;
use sha2::{Digest, Sha256};

pub const CURRENT_VERSION: &str = env!("CARGO_PKG_VERSION");
pub const RELEASES_API: &str = "https://api.github.com/repos/domesticsilk/ammolite/releases/latest";
pub const DOWNLOAD_PREFIX: &str = "https://github.com/domesticsilk/ammolite/releases/download/";
pub const CHECKSUM_ASSET: &str = "SHA256SUMS";
pub const MAX_ASSET_BYTES: u64 = 100 * 1024 * 1024;
pub const MAX_REDIRECTS: usize = 5;

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum UpdateState {
    Idle,
    Checking,
    UpToDate,
    Downloading {
        version: String,
        downloaded: u64,
        total: Option<u64>,
    },
    Ready {
        version: String,
        path: PathBuf,
    },
    Error(String),
}

impl UpdateState {
    pub fn status_text(&self) -> String {
        match self {
            UpdateState::Idle => "Not checked yet.".to_owned(),
            UpdateState::Checking => "Checking...".to_owned(),
            UpdateState::UpToDate => "Up to date".to_owned(),
            UpdateState::Downloading {
                version,
                downloaded,
                total,
            } => match total {
                Some(total) if *total > 0 => {
                    let pct = (downloaded.saturating_mul(100) / total).min(100);
                    format!("Downloading Ammolite {version}... {pct}%")
                }
                _ => format!("Downloading Ammolite {version}..."),
            },
            UpdateState::Ready { version, .. } => {
                format!("Ammolite {version} is ready to install.")
            }
            UpdateState::Error(message) => message.clone(),
        }
    }

    pub fn is_busy(&self) -> bool {
        matches!(
            self,
            UpdateState::Checking | UpdateState::Downloading { .. }
        )
    }

    pub fn ready(&self) -> Option<(&str, &Path)> {
        match self {
            UpdateState::Ready { version, path } => Some((version, path)),
            _ => None,
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum UpdateEvent {
    UpToDate,
    Downloading {
        version: String,
        downloaded: u64,
        total: Option<u64>,
    },
    Ready {
        version: String,
        path: PathBuf,
    },
    Error(String),
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ReleaseInfo {
    pub version: String,
    pub asset_url: String,
    pub checksum_url: String,
}

#[derive(Deserialize)]
struct ReleaseJson {
    tag_name: String,
    assets: Vec<ReleaseAssetJson>,
}

#[derive(Deserialize)]
struct ReleaseAssetJson {
    name: String,
    browser_download_url: String,
}

pub fn parse_version(tag: &str) -> Result<(u64, u64, u64), String> {
    let raw = tag.strip_prefix('v').unwrap_or(tag);
    let mut parts = raw.split('.');
    let (Some(major), Some(minor), Some(patch), None) =
        (parts.next(), parts.next(), parts.next(), parts.next())
    else {
        return Err(format!("Release tag {tag} is not a version."));
    };
    let parse = |part: &str| -> Result<u64, String> {
        if part.is_empty() || !part.bytes().all(|byte| byte.is_ascii_digit()) {
            return Err(format!("Release tag {tag} is not a version."));
        }
        part.parse::<u64>()
            .map_err(|_| format!("Release tag {tag} is not a version."))
    };
    Ok((parse(major)?, parse(minor)?, parse(patch)?))
}

pub fn is_newer(tag: &str, current: &str) -> Result<bool, String> {
    Ok(parse_version(tag)? > parse_version(current)?)
}

pub fn platform_asset() -> Option<&'static str> {
    #[cfg(all(target_os = "linux", target_arch = "x86_64"))]
    {
        Some("ammolite-linux-x86_64")
    }
    #[cfg(all(target_os = "windows", target_arch = "x86_64"))]
    {
        Some("ammolite-windows-x86_64.exe")
    }
    #[cfg(not(any(
        all(target_os = "linux", target_arch = "x86_64"),
        all(target_os = "windows", target_arch = "x86_64")
    )))]
    {
        None
    }
}

pub fn validate_url(url: &str) -> Result<(), String> {
    let rest = url
        .strip_prefix("https://")
        .ok_or_else(|| format!("Update URL is not HTTPS: {url}"))?;
    if rest
        .chars()
        .any(|character| character.is_whitespace() || character.is_control())
    {
        return Err("Update URL contains invalid characters.".to_owned());
    }
    let authority = rest.split(['/', '?', '#']).next().unwrap_or("");
    if authority.is_empty() {
        return Err("Update URL has no host.".to_owned());
    }
    if authority.contains('@') {
        return Err("Update URL must not contain credentials.".to_owned());
    }
    if authority.contains(':') {
        return Err("Update URL must not include a port or IP literal.".to_owned());
    }
    let host = authority.to_ascii_lowercase();
    if host
        .bytes()
        .all(|byte| byte.is_ascii_digit() || byte == b'.')
    {
        return Err("Update URL must not use an IP address.".to_owned());
    }
    if host == "github.com" || host.ends_with(".githubusercontent.com") {
        Ok(())
    } else {
        Err(format!("Update URL host is not allowed: {host}"))
    }
}

pub fn validate_download_url(url: &str) -> Result<(), String> {
    if !url.starts_with(DOWNLOAD_PREFIX) {
        return Err("Update URL is not a GitHub release download.".to_owned());
    }
    validate_url(url)
}

pub fn parse_checksum(text: &str, asset: &str) -> Result<String, String> {
    let mut found: Option<String> = None;
    for line in text.lines() {
        let line = line.trim_end_matches('\r');
        let fields: Vec<&str> = line.split_ascii_whitespace().collect();
        if fields.len() < 2 || fields[1] != asset {
            continue;
        }
        if fields.len() != 2 {
            return Err("Checksum line has extra fields.".to_owned());
        }
        let digest = fields[0];
        if digest.len() != 64 || !digest.bytes().all(|byte| byte.is_ascii_hexdigit()) {
            return Err("Checksum digest is not 64 hex characters.".to_owned());
        }
        if found.is_some() {
            return Err("Checksum file has more than one entry for the update.".to_owned());
        }
        found = Some(digest.to_ascii_lowercase());
    }
    found.ok_or_else(|| "Checksum file has no entry for the update.".to_owned())
}

pub fn sha256_hex(bytes: &[u8]) -> String {
    hex_digest(&Sha256::digest(bytes))
}

pub fn parse_release_for(
    json: &str,
    asset: &str,
    validate: &dyn Fn(&str) -> Result<(), String>,
) -> Result<ReleaseInfo, String> {
    let release: ReleaseJson = serde_json::from_str(json)
        .map_err(|err| format!("GitHub release data could not be read: {err}"))?;
    let (major, minor, patch) = parse_version(&release.tag_name)?;
    let version = format!("{major}.{minor}.{patch}");
    let mut asset_url = None;
    let mut checksum_url = None;
    for entry in &release.assets {
        if entry.name == asset {
            if asset_url.is_some() {
                return Err("GitHub release lists the update asset more than once.".to_owned());
            }
            validate(&entry.browser_download_url)?;
            asset_url = Some(entry.browser_download_url.clone());
        } else if entry.name == CHECKSUM_ASSET {
            if checksum_url.is_some() {
                return Err("GitHub release lists SHA256SUMS more than once.".to_owned());
            }
            validate(&entry.browser_download_url)?;
            checksum_url = Some(entry.browser_download_url.clone());
        }
    }
    let asset_url = asset_url.ok_or_else(|| format!("GitHub release has no {asset} asset."))?;
    let checksum_url =
        checksum_url.ok_or_else(|| "GitHub release has no SHA256SUMS asset.".to_owned())?;
    Ok(ReleaseInfo {
        version,
        asset_url,
        checksum_url,
    })
}

pub fn parse_release(json: &str) -> Result<ReleaseInfo, String> {
    let asset = platform_asset()
        .ok_or_else(|| "In-app updates are not supported on this platform.".to_owned())?;
    parse_release_for(json, asset, &validate_download_url)
}

const MAX_JSON_BYTES: u64 = 2 * 1024 * 1024;
const MAX_CHECKSUM_BYTES: u64 = 1024 * 1024;

fn agent() -> ureq::Agent {
    let config = ureq::Agent::config_builder()
        .tls_config(
            ureq::tls::TlsConfig::builder()
                .provider(ureq::tls::TlsProvider::NativeTls)
                .build(),
        )
        .max_redirects(0)
        .http_status_as_error(false)
        .timeout_connect(Some(Duration::from_secs(5)))
        .timeout_per_read(Some(Duration::from_secs(30)))
        .build();
    ureq::Agent::new_with_config(config)
}

fn resolve_redirect(current: &str, location: &str) -> Result<String, String> {
    if location.starts_with("https://") || location.starts_with("http://") {
        return Ok(location.to_owned());
    }
    let scheme_end = current
        .find("://")
        .ok_or_else(|| "GitHub sent an invalid redirect.".to_owned())?;
    let scheme = &current[..scheme_end];
    let after_scheme = &current[scheme_end + 3..];
    let authority_end = after_scheme
        .find(['/', '?', '#'])
        .unwrap_or(after_scheme.len());
    let origin = &current[..scheme_end + 3 + authority_end];
    if let Some(rest) = location.strip_prefix("//") {
        return Ok(format!("{scheme}://{rest}"));
    }
    if location.starts_with('/') {
        return Ok(format!("{origin}{location}"));
    }
    Err("GitHub sent an invalid redirect.".to_owned())
}

fn fetch_following(
    agent: &ureq::Agent,
    start: &str,
    validate_start: &dyn Fn(&str) -> Result<(), String>,
    validate_hop: &dyn Fn(&str) -> Result<(), String>,
) -> Result<ureq::http::Response<ureq::Body>, String> {
    validate_start(start)?;
    let mut url = start.to_owned();
    let mut redirects = 0;
    loop {
        let response = agent
            .get(&url)
            .header("User-Agent", format!("ammolite/{CURRENT_VERSION}"))
            .header("Accept", "application/vnd.github+json")
            .call()
            .map_err(|err| format!("Could not reach GitHub: {err}"))?;
        let status = response.status().as_u16();
        if matches!(status, 301 | 302 | 303 | 307 | 308) {
            if redirects >= MAX_REDIRECTS {
                return Err("GitHub sent too many redirects.".to_owned());
            }
            let location = response
                .headers()
                .get("location")
                .and_then(|value| value.to_str().ok())
                .ok_or_else(|| "GitHub sent a redirect without a location.".to_owned())?;
            let next = resolve_redirect(&url, location)?;
            validate_hop(&next)?;
            url = next;
            redirects += 1;
            continue;
        }
        if !(200..300).contains(&status) {
            return Err(format!("GitHub returned HTTP {status}."));
        }
        return Ok(response);
    }
}

fn read_limited(
    response: &mut ureq::http::Response<ureq::Body>,
    limit: u64,
) -> Result<Vec<u8>, String> {
    let mut reader = response.body_mut().with_config().limit(limit + 1).reader();
    let mut bytes = Vec::new();
    reader
        .read_to_end(&mut bytes)
        .map_err(|err| format!("Could not read GitHub response: {err}"))?;
    if bytes.len() as u64 > limit {
        return Err("GitHub response was too large.".to_owned());
    }
    Ok(bytes)
}

fn hex_digest(digest: &[u8]) -> String {
    let mut out = String::with_capacity(digest.len() * 2);
    for byte in digest {
        use std::fmt::Write;
        let _ = write!(out, "{byte:02x}");
    }
    out
}

#[allow(clippy::too_many_arguments)]
fn download_asset(
    agent: &ureq::Agent,
    url: &str,
    asset: &str,
    expected: &str,
    version: &str,
    data_dir: &Path,
    validate_start: &dyn Fn(&str) -> Result<(), String>,
    validate_hop: &dyn Fn(&str) -> Result<(), String>,
    send: &mut dyn FnMut(UpdateEvent),
) -> Result<PathBuf, String> {
    let mut response = fetch_following(agent, url, validate_start, validate_hop)?;
    let total = response
        .headers()
        .get("content-length")
        .and_then(|value| value.to_str().ok())
        .and_then(|value| value.parse::<u64>().ok());
    if total.is_some_and(|total| total > MAX_ASSET_BYTES) {
        return Err("The update file is larger than 100 MB.".to_owned());
    }
    let dir = data_dir.join("updates").join(version);
    fs::create_dir_all(&dir).map_err(|err| format!("Could not create the update folder: {err}"))?;
    let part = dir.join(format!("{asset}.part"));
    let final_path = dir.join(asset);
    let result = (|| -> Result<PathBuf, String> {
        let mut file =
            fs::File::create(&part).map_err(|err| format!("Could not save the update: {err}"))?;
        let mut reader = response
            .body_mut()
            .with_config()
            .limit(MAX_ASSET_BYTES + 1)
            .reader();
        let mut hasher = Sha256::new();
        let mut buffer = vec![0u8; 64 * 1024];
        let mut downloaded: u64 = 0;
        let mut last_sent: u64 = 0;
        let mut last_pct: Option<u64> = None;
        send(UpdateEvent::Downloading {
            version: version.to_owned(),
            downloaded: 0,
            total,
        });
        loop {
            let read = reader
                .read(&mut buffer)
                .map_err(|err| format!("Could not download the update: {err}"))?;
            if read == 0 {
                break;
            }
            downloaded += read as u64;
            if downloaded > MAX_ASSET_BYTES {
                return Err("The update file is larger than 100 MB.".to_owned());
            }
            file.write_all(&buffer[..read])
                .map_err(|err| format!("Could not save the update: {err}"))?;
            hasher.update(&buffer[..read]);
            let pct = total.map(|total| (downloaded.saturating_mul(100) / total.max(1)).min(100));
            if pct != last_pct || downloaded - last_sent >= 512 * 1024 || Some(downloaded) == total
            {
                send(UpdateEvent::Downloading {
                    version: version.to_owned(),
                    downloaded,
                    total,
                });
                last_pct = pct;
                last_sent = downloaded;
            }
        }
        if last_sent != downloaded {
            send(UpdateEvent::Downloading {
                version: version.to_owned(),
                downloaded,
                total,
            });
        }
        file.flush()
            .map_err(|err| format!("Could not save the update: {err}"))?;
        drop(file);
        let actual = hex_digest(&hasher.finalize());
        if !actual.eq_ignore_ascii_case(expected) {
            return Err("Downloaded update did not match its checksum.".to_owned());
        }
        let _ = fs::remove_file(&final_path);
        fs::rename(&part, &final_path)
            .map_err(|err| format!("Could not finish saving the update: {err}"))?;
        Ok(final_path)
    })();
    if result.is_err() {
        let _ = fs::remove_file(&part);
    }
    result
}

fn check_and_download_with(
    api_url: &str,
    asset: &str,
    validate_start: &dyn Fn(&str) -> Result<(), String>,
    validate_hop: &dyn Fn(&str) -> Result<(), String>,
    data_dir: &Path,
    send: &mut dyn FnMut(UpdateEvent),
) -> Result<(), String> {
    let agent = agent();
    let mut response = fetch_following(&agent, api_url, &|_| Ok(()), validate_hop)?;
    let json = read_limited(&mut response, MAX_JSON_BYTES)?;
    let json = String::from_utf8(json)
        .map_err(|_| "GitHub release data was not valid text.".to_owned())?;
    let info = parse_release_for(&json, asset, validate_start)?;
    if !is_newer(&info.version, CURRENT_VERSION)? {
        send(UpdateEvent::UpToDate);
        return Ok(());
    }
    let mut checksum_response =
        fetch_following(&agent, &info.checksum_url, validate_start, validate_hop)?;
    let checksum_bytes = read_limited(&mut checksum_response, MAX_CHECKSUM_BYTES)?;
    let checksum_text = String::from_utf8(checksum_bytes)
        .map_err(|_| "The update checksum file was not valid text.".to_owned())?;
    let expected = parse_checksum(&checksum_text, asset)?;
    let path = download_asset(
        &agent,
        &info.asset_url,
        asset,
        &expected,
        &info.version,
        data_dir,
        validate_start,
        validate_hop,
        send,
    )?;
    send(UpdateEvent::Ready {
        version: info.version,
        path,
    });
    Ok(())
}

pub fn check_and_download(
    data_dir: &Path,
    send: &mut dyn FnMut(UpdateEvent),
) -> Result<(), String> {
    let asset = platform_asset()
        .ok_or_else(|| "In-app updates are not supported on this platform.".to_owned())?;
    check_and_download_with(
        RELEASES_API,
        asset,
        &validate_download_url,
        &validate_url,
        data_dir,
        send,
    )
}

type CheckFn = fn(&Path, &mut dyn FnMut(UpdateEvent)) -> Result<(), String>;

fn spawn_worker_with(
    ctx: egui::Context,
    tx: Sender<UpdateEvent>,
    data_dir: PathBuf,
    check: CheckFn,
) {
    std::thread::spawn(move || {
        let mut send = |event: UpdateEvent| {
            if tx.send(event).is_ok() {
                ctx.request_repaint();
            }
        };
        let result =
            std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| check(&data_dir, &mut send)));
        match result {
            Ok(Ok(())) => {}
            Ok(Err(message)) => send(UpdateEvent::Error(message)),
            Err(_) => send(UpdateEvent::Error(
                "The update check stopped unexpectedly.".to_owned(),
            )),
        }
    });
}

pub fn spawn_worker(ctx: egui::Context, tx: Sender<UpdateEvent>, data_dir: PathBuf) {
    spawn_worker_with(ctx, tx, data_dir, check_and_download);
}

pub fn cleanup_stale(data_dir: &Path) {
    let _ = fs::remove_dir_all(data_dir.join("updates"));
}

pub fn can_write_install_dir(target: &Path) -> Result<(), String> {
    let parent = target
        .parent()
        .filter(|parent| !parent.as_os_str().is_empty())
        .ok_or_else(|| "The install path has no folder.".to_owned())?;
    let probe = parent.join(format!(".ammolite-write-test-{}", std::process::id()));
    match fs::write(&probe, b"") {
        Ok(()) => {
            let _ = fs::remove_file(&probe);
            Ok(())
        }
        Err(err) => Err(format!("Ammolite cannot update its install folder: {err}")),
    }
}

pub fn parse_helper_args(args: &[String]) -> Result<(PathBuf, PathBuf, bool), String> {
    match args {
        [staged, target] => Ok((PathBuf::from(staged), PathBuf::from(target), false)),
        [staged, target, flag] if flag == "--relaunch" => {
            Ok((PathBuf::from(staged), PathBuf::from(target), true))
        }
        _ => Err("Invalid update helper arguments.".to_owned()),
    }
}

pub fn apply_update(staged: &Path, target: &Path, relaunch: bool) -> Result<(), String> {
    let parent = target
        .parent()
        .filter(|parent| !parent.as_os_str().is_empty())
        .ok_or_else(|| "The install path has no folder.".to_owned())?;
    let name = target
        .file_name()
        .ok_or_else(|| "The install path has no file name.".to_owned())?
        .to_string_lossy()
        .into_owned();
    let temp = parent.join(format!(".{name}.ammolite-new"));
    let backup = parent.join(format!(".{name}.ammolite-old"));
    let result = (|| -> Result<(), String> {
        fs::copy(staged, &temp).map_err(|err| format!("Could not write the update: {err}"))?;
        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            fs::set_permissions(&temp, fs::Permissions::from_mode(0o755))
                .map_err(|err| format!("Could not make the update executable: {err}"))?;
        }
        let _ = fs::remove_file(&backup);
        let had_target = target.exists();
        if had_target {
            fs::rename(target, &backup)
                .map_err(|err| format!("Could not replace the app: {err}"))?;
        }
        if let Err(err) = fs::rename(&temp, target) {
            if had_target {
                let _ = fs::rename(&backup, target);
            }
            let _ = fs::remove_file(&temp);
            return Err(format!("Could not replace the app: {err}"));
        }
        let _ = fs::remove_file(&backup);
        let _ = fs::remove_file(staged);
        Ok(())
    })();
    if result.is_err() {
        let _ = fs::remove_file(&temp);
    }
    result?;
    if relaunch {
        Command::new(target)
            .spawn()
            .map_err(|err| format!("Could not relaunch Ammolite: {err}"))?;
    }
    Ok(())
}

pub fn apply_helper_args(args: &[String]) -> Result<(), String> {
    let (staged, target, relaunch) = parse_helper_args(args)?;
    apply_update(&staged, &target, relaunch)
}

pub fn helper_main(args: &[String]) -> i32 {
    let mut sink = Vec::new();
    let _ = std::io::stdin().read_to_end(&mut sink);
    let code = match apply_helper_args(args) {
        Ok(()) => 0,
        Err(_) => 1,
    };
    if let Ok(exe) = std::env::current_exe() {
        let _ = fs::remove_file(exe);
    }
    code
}

pub fn spawn_helper_from(
    exe: &Path,
    staged: &Path,
    target: &Path,
    relaunch: bool,
    helper_dir: &Path,
) -> Result<ChildStdin, String> {
    fs::create_dir_all(helper_dir)
        .map_err(|err| format!("Could not prepare the update helper: {err}"))?;
    let helper_name = if cfg!(windows) {
        format!("ammolite-update-helper-{}.exe", std::process::id())
    } else {
        format!("ammolite-update-helper-{}", std::process::id())
    };
    let helper = helper_dir.join(helper_name);
    let _ = fs::remove_file(&helper);
    fs::copy(exe, &helper).map_err(|err| format!("Could not copy the update helper: {err}"))?;
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        fs::set_permissions(&helper, fs::Permissions::from_mode(0o755))
            .map_err(|err| format!("Could not make the update helper executable: {err}"))?;
    }
    let mut command = Command::new(&helper);
    command.arg("--apply-update").arg(staged).arg(target);
    if relaunch {
        command.arg("--relaunch");
    }
    command
        .stdin(Stdio::piped())
        .stdout(Stdio::null())
        .stderr(Stdio::null());
    let mut child = command
        .spawn()
        .map_err(|err| format!("Could not start the update helper: {err}"))?;
    child
        .stdin
        .take()
        .ok_or_else(|| "Could not hold the update helper open.".to_owned())
}

pub fn spawn_helper(
    staged: &Path,
    target: &Path,
    relaunch: bool,
    data_dir: &Path,
) -> Result<ChildStdin, String> {
    let exe =
        std::env::current_exe().map_err(|err| format!("Could not find the running app: {err}"))?;
    spawn_helper_from(&exe, staged, target, relaunch, &data_dir.join("updates"))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parse_version_accepts_three_numeric_components() {
        assert_eq!(parse_version("v1.2.3"), Ok((1, 2, 3)));
        assert_eq!(parse_version("1.2.3"), Ok((1, 2, 3)));
        assert_eq!(parse_version("v0.10.0"), Ok((0, 10, 0)));
    }

    #[test]
    fn parse_version_rejects_malformed_tags() {
        for tag in [
            "",
            "v",
            "v1",
            "v1.2",
            "v1.2.3.4",
            "v1.2.x",
            "v1.2.3-beta",
            "vv1.2.3",
        ] {
            assert!(parse_version(tag).is_err(), "expected error for {tag:?}");
        }
    }

    #[test]
    fn is_newer_compares_numerically() {
        assert_eq!(is_newer("v0.6.0", "0.5.0"), Ok(true));
        assert_eq!(is_newer("0.10.0", "0.9.9"), Ok(true));
        assert_eq!(is_newer("v0.5.0", "0.5.0"), Ok(false));
        assert_eq!(is_newer("v0.4.9", "0.5.0"), Ok(false));
        assert!(is_newer("nightly", "0.5.0").is_err());
    }

    #[test]
    fn validate_url_allows_only_github_https_hosts() {
        for url in [
            "https://github.com/domesticsilk/ammolite/releases/download/v0.6.0/ammolite-linux-x86_64",
            "https://objects.githubusercontent.com/github-production-release-asset/file",
            "https://release-assets.githubusercontent.com/path",
        ] {
            assert_eq!(validate_url(url), Ok(()), "{url}");
        }
        for url in [
            "http://github.com/domesticsilk/ammolite",
            "https://user:pass@github.com/domesticsilk/ammolite",
            "https://127.0.0.1/file",
            "https://[::1]/file",
            "https://github.com:443/file",
            "https://evilgithub.com/file",
            "https://github.com.evil.com/file",
            "https://githubusercontent.com/file",
            "https://api.github.com/repos/domesticsilk/ammolite/releases/latest",
            "https://github.com/file with space",
        ] {
            assert!(validate_url(url).is_err(), "expected rejection for {url:?}");
        }
    }

    #[test]
    fn validate_download_url_requires_release_prefix() {
        let ok = "https://github.com/domesticsilk/ammolite/releases/download/v0.6.0/ammolite-linux-x86_64";
        assert_eq!(validate_download_url(ok), Ok(()));
        for url in [
            "https://github.com/domesticsilk/ammolite/releases/latest/download/ammolite-linux-x86_64",
            "https://github.com/other/ammolite/releases/download/v0.6.0/ammolite-linux-x86_64",
            "https://objects.githubusercontent.com/file",
        ] {
            assert!(validate_download_url(url).is_err(), "expected rejection for {url:?}");
        }
    }

    #[test]
    fn parse_checksum_requires_one_exact_asset_line() {
        let digest = "a".repeat(64);
        let text = format!(
            "{digest}  ammolite-linux-x86_64\n{}  SHA256SUMS\n",
            "b".repeat(64)
        );
        assert_eq!(
            parse_checksum(&text, "ammolite-linux-x86_64"),
            Ok(digest.clone())
        );
        let upper = format!("{}  ammolite-linux-x86_64\r\n", "A".repeat(64));
        assert_eq!(parse_checksum(&upper, "ammolite-linux-x86_64"), Ok(digest));
    }

    #[test]
    fn parse_checksum_rejects_missing_duplicate_or_malformed_lines() {
        let digest = "a".repeat(64);
        assert!(parse_checksum("", "ammolite-linux-x86_64").is_err());
        assert!(parse_checksum(&format!("{digest}  other\n"), "ammolite-linux-x86_64").is_err());
        assert!(parse_checksum(
            &format!("{digest}  ammolite-linux-x86_64\n{digest}  ammolite-linux-x86_64\n"),
            "ammolite-linux-x86_64"
        )
        .is_err());
        assert!(parse_checksum("abc  ammolite-linux-x86_64\n", "ammolite-linux-x86_64").is_err());
        assert!(parse_checksum(
            &format!("{}  ammolite-linux-x86_64\n", "z".repeat(64)),
            "ammolite-linux-x86_64"
        )
        .is_err());
        assert!(parse_checksum(
            &format!("{digest} ammolite-linux-x86_64 extra\n"),
            "ammolite-linux-x86_64"
        )
        .is_err());
    }

    #[test]
    fn sha256_hex_matches_known_digest() {
        assert_eq!(
            sha256_hex(b"abc"),
            "ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad"
        );
    }

    fn release_json(tag: &str, asset: &str, checksum: bool) -> String {
        let base = "https://github.com/domesticsilk/ammolite/releases/download/v9.9.9";
        let mut assets = vec![format!(
            r#"{{"name":"{asset}","browser_download_url":"{base}/{asset}"}}"#
        )];
        if checksum {
            assets.push(format!(
                r#"{{"name":"SHA256SUMS","browser_download_url":"{base}/SHA256SUMS"}}"#
            ));
        }
        format!(r#"{{"tag_name":"{tag}","assets":[{}]}}"#, assets.join(","))
    }

    #[test]
    fn parse_release_picks_platform_asset_and_checksum() {
        for asset in ["ammolite-linux-x86_64", "ammolite-windows-x86_64.exe"] {
            let info = parse_release_for(
                &release_json("v9.9.9", asset, true),
                asset,
                &validate_download_url,
            )
            .unwrap();
            assert_eq!(info.version, "9.9.9");
            assert!(info.asset_url.ends_with(asset));
            assert!(info.checksum_url.ends_with("SHA256SUMS"));
        }
    }

    #[test]
    fn parse_release_rejects_missing_duplicate_or_invalid_entries() {
        let asset = "ammolite-linux-x86_64";
        assert!(parse_release_for(
            &release_json("v9.9.9", asset, false),
            asset,
            &validate_download_url
        )
        .is_err());
        assert!(parse_release_for(
            &release_json("v9.9.9", "other", true),
            asset,
            &validate_download_url
        )
        .is_err());
        assert!(parse_release_for(
            &release_json("nightly", asset, true),
            asset,
            &validate_download_url
        )
        .is_err());
        let duplicate = format!(
            r#"{{"tag_name":"v9.9.9","assets":[{{"name":"{asset}","browser_download_url":"https://github.com/domesticsilk/ammolite/releases/download/v9.9.9/{asset}"}},{{"name":"{asset}","browser_download_url":"https://github.com/domesticsilk/ammolite/releases/download/v9.9.9/{asset}"}},{{"name":"SHA256SUMS","browser_download_url":"https://github.com/domesticsilk/ammolite/releases/download/v9.9.9/SHA256SUMS"}}]}}"#
        );
        assert!(parse_release_for(&duplicate, asset, &validate_download_url).is_err());
        let bad_url = format!(
            r#"{{"tag_name":"v9.9.9","assets":[{{"name":"{asset}","browser_download_url":"https://evil.example/{asset}"}},{{"name":"SHA256SUMS","browser_download_url":"https://github.com/domesticsilk/ammolite/releases/download/v9.9.9/SHA256SUMS"}}]}}"#
        );
        assert!(parse_release_for(&bad_url, asset, &validate_download_url).is_err());
        assert!(parse_release_for("not json", asset, &validate_download_url).is_err());
    }

    struct ResponseSpec {
        status: u16,
        headers: Vec<(String, String)>,
        body: Vec<u8>,
    }

    impl ResponseSpec {
        fn ok(body: impl Into<Vec<u8>>) -> Self {
            ResponseSpec {
                status: 200,
                headers: Vec::new(),
                body: body.into(),
            }
        }

        fn redirect(location: String) -> Self {
            ResponseSpec {
                status: 302,
                headers: vec![("Location".to_owned(), location)],
                body: Vec::new(),
            }
        }
    }

    struct Server {
        base: String,
        stop: std::sync::Arc<std::sync::atomic::AtomicBool>,
        handle: Option<std::thread::JoinHandle<()>>,
    }

    impl Drop for Server {
        fn drop(&mut self) {
            self.stop.store(true, std::sync::atomic::Ordering::SeqCst);
            let _ = std::net::TcpStream::connect(
                self.base.strip_prefix("http://").unwrap_or(&self.base),
            );
            if let Some(handle) = self.handle.take() {
                let _ = handle.join();
            }
        }
    }

    fn spawn_server(
        handler: impl Fn(&str, &str) -> ResponseSpec + Send + Sync + 'static,
    ) -> Server {
        use std::io::{Read, Write};
        let listener = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
        let addr = listener.local_addr().unwrap();
        listener.set_nonblocking(true).unwrap();
        let stop = std::sync::Arc::new(std::sync::atomic::AtomicBool::new(false));
        let stop_thread = stop.clone();
        let handler = std::sync::Arc::new(handler);
        let handle = std::thread::spawn(move || {
            while !stop_thread.load(std::sync::atomic::Ordering::SeqCst) {
                match listener.accept() {
                    Ok((mut stream, _)) => {
                        let _ = stream.set_read_timeout(Some(Duration::from_secs(2)));
                        let mut buf = [0u8; 4096];
                        let read = stream.read(&mut buf).unwrap_or(0);
                        let request = String::from_utf8_lossy(&buf[..read]);
                        let path = request
                            .lines()
                            .next()
                            .and_then(|line| line.split_whitespace().nth(1))
                            .unwrap_or("/")
                            .to_owned();
                        let spec = handler(&path, &format!("http://{addr}"));
                        let mut out = format!(
                            "HTTP/1.1 {} {}\r\n",
                            spec.status,
                            if spec.status == 200 { "OK" } else { "Other" }
                        );
                        for (key, value) in &spec.headers {
                            out.push_str(&format!("{key}: {value}\r\n"));
                        }
                        if !spec
                            .headers
                            .iter()
                            .any(|(key, _)| key.eq_ignore_ascii_case("content-length"))
                        {
                            out.push_str(&format!("Content-Length: {}\r\n", spec.body.len()));
                        }
                        out.push_str("Connection: close\r\n\r\n");
                        let _ = stream.write_all(out.as_bytes());
                        let _ = stream.write_all(&spec.body);
                        let _ = stream.flush();
                    }
                    Err(err) if err.kind() == std::io::ErrorKind::WouldBlock => {
                        std::thread::sleep(Duration::from_millis(5));
                    }
                    Err(_) => break,
                }
            }
        });
        Server {
            base: format!("http://{addr}"),
            stop,
            handle: Some(handle),
        }
    }

    fn temp_dir(name: &str) -> PathBuf {
        let dir = std::env::temp_dir().join(format!(
            "ammolite-update-test-{}-{name}",
            std::process::id()
        ));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        dir
    }

    fn release_for(base: &str, asset: &str) -> String {
        format!(
            r#"{{"tag_name":"v99.0.0","assets":[{{"name":"{asset}","browser_download_url":"{base}/download/{asset}"}},{{"name":"SHA256SUMS","browser_download_url":"{base}/download/SHA256SUMS"}}]}}"#
        )
    }

    #[test]
    fn worker_downloads_and_stages_verified_asset() {
        let Some(asset) = platform_asset() else {
            return;
        };
        let bytes = b"new binary bytes".to_vec();
        let digest = sha256_hex(&bytes);
        let asset_owned = asset.to_owned();
        let served = bytes.clone();
        let server = spawn_server(move |path, base| match path {
            "/api" => ResponseSpec::ok(release_for(base, &asset_owned)),
            "/download/SHA256SUMS" => ResponseSpec::ok(format!("{digest}  {asset_owned}\n")),
            "/download/ammolite-linux-x86_64" | "/download/ammolite-windows-x86_64.exe" => {
                ResponseSpec::ok(served.clone())
            }
            _ => ResponseSpec {
                status: 404,
                headers: Vec::new(),
                body: Vec::new(),
            },
        });
        let dir = temp_dir("full");
        let mut events = Vec::new();
        check_and_download_with(
            &format!("{}/api", server.base),
            asset,
            &|_| Ok(()),
            &|_| Ok(()),
            &dir,
            &mut |event| events.push(event),
        )
        .unwrap();
        assert!(events.iter().any(|event| matches!(
            event,
            UpdateEvent::Downloading { version, .. } if version == "99.0.0"
        )));
        let ready = events
            .iter()
            .find_map(|event| match event {
                UpdateEvent::Ready { version, path } => Some((version.clone(), path.clone())),
                _ => None,
            })
            .expect("ready event");
        assert_eq!(ready.0, "99.0.0");
        assert_eq!(std::fs::read(&ready.1).unwrap(), bytes);
        assert!(!dir
            .join("updates/99.0.0")
            .join(format!("{asset}.part"))
            .exists());
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn worker_rejects_checksum_mismatch_and_removes_partial() {
        let Some(asset) = platform_asset() else {
            return;
        };
        let asset_owned = asset.to_owned();
        let server = spawn_server(move |path, base| match path {
            "/api" => ResponseSpec::ok(release_for(base, &asset_owned)),
            "/download/SHA256SUMS" => {
                ResponseSpec::ok(format!("{}  {asset_owned}\n", "0".repeat(64)))
            }
            _ => ResponseSpec::ok(b"tampered".to_vec()),
        });
        let dir = temp_dir("mismatch");
        let mut events = Vec::new();
        let result = check_and_download_with(
            &format!("{}/api", server.base),
            asset,
            &|_| Ok(()),
            &|_| Ok(()),
            &dir,
            &mut |event| events.push(event),
        );
        assert!(result.is_err());
        assert!(!dir.join("updates/99.0.0").join(asset).exists());
        assert!(!dir
            .join("updates/99.0.0")
            .join(format!("{asset}.part"))
            .exists());
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn fetch_following_follows_one_redirect_and_rejects_loops() {
        let server = spawn_server(|path, base| match path {
            "/start" => ResponseSpec::redirect(format!("{base}/final")),
            "/final" => ResponseSpec::ok("ok".to_owned()),
            "/loop" => ResponseSpec::redirect(format!("{base}/loop")),
            _ => ResponseSpec {
                status: 404,
                headers: Vec::new(),
                body: Vec::new(),
            },
        });
        let agent = agent();
        let mut response = fetch_following(
            &agent,
            &format!("{}/start", server.base),
            &|_| Ok(()),
            &|_| Ok(()),
        )
        .unwrap();
        assert_eq!(read_limited(&mut response, 1024).unwrap(), b"ok");
        let error = fetch_following(
            &agent,
            &format!("{}/loop", server.base),
            &|_| Ok(()),
            &|_| Ok(()),
        )
        .unwrap_err();
        assert!(error.contains("too many redirects"), "{error}");
    }

    #[test]
    fn worker_rejects_oversize_content_length() {
        let Some(asset) = platform_asset() else {
            return;
        };
        let asset_owned = asset.to_owned();
        let server = spawn_server(move |path, base| match path {
            "/api" => ResponseSpec::ok(release_for(base, &asset_owned)),
            "/download/SHA256SUMS" => {
                ResponseSpec::ok(format!("{}  {asset_owned}\n", "0".repeat(64)))
            }
            _ => ResponseSpec {
                status: 200,
                headers: vec![(
                    "Content-Length".to_owned(),
                    (MAX_ASSET_BYTES + 1).to_string(),
                )],
                body: Vec::new(),
            },
        });
        let dir = temp_dir("oversize");
        let result = check_and_download_with(
            &format!("{}/api", server.base),
            asset,
            &|_| Ok(()),
            &|_| Ok(()),
            &dir,
            &mut |_| {},
        );
        assert!(result.is_err());
        assert!(!dir.join("updates/99.0.0").join(asset).exists());
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn cleanup_stale_removes_updates_directory() {
        let dir = temp_dir("cleanup");
        let updates = dir.join("updates/0.6.0");
        std::fs::create_dir_all(&updates).unwrap();
        std::fs::write(updates.join("ammolite-linux-x86_64.part"), b"partial").unwrap();
        cleanup_stale(&dir);
        assert!(!dir.join("updates").exists());
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn spawn_worker_sends_events_and_maps_panics_to_errors() {
        let ctx = egui::Context::default();
        let (tx, rx) = std::sync::mpsc::channel();
        spawn_worker_with(ctx.clone(), tx, PathBuf::from("unused"), |_, send| {
            send(UpdateEvent::UpToDate);
            Ok(())
        });
        assert_eq!(
            rx.recv_timeout(Duration::from_secs(2)).unwrap(),
            UpdateEvent::UpToDate
        );
        let (tx, rx) = std::sync::mpsc::channel();
        spawn_worker_with(ctx, tx, PathBuf::from("unused"), |_, _| {
            panic!("boom");
        });
        assert!(matches!(
            rx.recv_timeout(Duration::from_secs(2)).unwrap(),
            UpdateEvent::Error(_)
        ));
    }

    #[test]
    fn apply_update_replaces_target_and_cleans_up() {
        let dir = temp_dir("apply");
        let target = dir.join("ammolite");
        let staged = dir.join("staged");
        std::fs::write(&target, b"old").unwrap();
        std::fs::write(&staged, b"new").unwrap();
        apply_update(&staged, &target, false).unwrap();
        assert_eq!(std::fs::read(&target).unwrap(), b"new");
        assert!(!staged.exists());
        assert!(!dir.join(".ammolite.ammolite-new").exists());
        assert!(!dir.join(".ammolite.ammolite-old").exists());
        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            assert_ne!(
                std::fs::metadata(&target).unwrap().permissions().mode() & 0o111,
                0
            );
        }
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn apply_update_failure_leaves_target_unchanged() {
        let dir = temp_dir("apply-fail");
        let target = dir.join("ammolite");
        let staged = dir.join("staged");
        std::fs::write(&target, b"old").unwrap();
        std::fs::write(&staged, b"new").unwrap();
        let backup = dir.join(".ammolite.ammolite-old");
        std::fs::create_dir_all(backup.join("blocker")).unwrap();
        let result = apply_update(&staged, &target, false);
        assert!(result.is_err());
        assert_eq!(std::fs::read(&target).unwrap(), b"old");
        assert!(!dir.join(".ammolite.ammolite-new").exists());
        assert!(staged.exists());
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn parse_helper_args_accepts_forms_and_rejects_others() {
        let staged = "staged".to_owned();
        let target = "target".to_owned();
        assert_eq!(
            parse_helper_args(&[staged.clone(), target.clone()]),
            Ok((PathBuf::from(&staged), PathBuf::from(&target), false))
        );
        assert_eq!(
            parse_helper_args(&[staged.clone(), target.clone(), "--relaunch".to_owned()]),
            Ok((PathBuf::from(&staged), PathBuf::from(&target), true))
        );
        assert!(parse_helper_args(&[]).is_err());
        assert!(parse_helper_args(std::slice::from_ref(&staged)).is_err());
        assert!(
            parse_helper_args(&[staged.clone(), target.clone(), "--other".to_owned()]).is_err()
        );
        assert!(
            parse_helper_args(&[staged, target, "--relaunch".to_owned(), "extra".to_owned()])
                .is_err()
        );
    }

    #[test]
    fn can_write_install_dir_checks_parent() {
        let dir = temp_dir("write-check");
        assert!(can_write_install_dir(&dir.join("ammolite")).is_ok());
        assert!(can_write_install_dir(&dir.join("missing/ammolite")).is_err());
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[cfg(unix)]
    #[test]
    fn spawn_helper_from_launches_copy_and_waits_for_stdin_eof() {
        use std::os::unix::fs::PermissionsExt;
        let dir = temp_dir("spawn-helper");
        let exe = dir.join("fake-helper");
        let marker = dir.join("marker");
        let script = format!(
            "#!/bin/sh\ncat > /dev/null\nprintf '%s\\n' \"$@\" > '{}'\n",
            marker.display()
        );
        std::fs::write(&exe, script).unwrap();
        std::fs::set_permissions(&exe, std::fs::Permissions::from_mode(0o755)).unwrap();
        let staged = dir.join("staged");
        let target = dir.join("target");
        let helper_dir = dir.join("updates");
        let stdin = spawn_helper_from(&exe, &staged, &target, true, &helper_dir).unwrap();
        assert!(!marker.exists());
        drop(stdin);
        let deadline = std::time::Instant::now() + Duration::from_secs(3);
        while !marker.exists() && std::time::Instant::now() < deadline {
            std::thread::sleep(Duration::from_millis(20));
        }
        let text = std::fs::read_to_string(&marker).unwrap();
        assert!(text.contains("--apply-update"), "{text}");
        assert!(text.contains(staged.to_str().unwrap()), "{text}");
        assert!(text.contains(target.to_str().unwrap()), "{text}");
        assert!(text.contains("--relaunch"), "{text}");
        assert!(std::fs::read_dir(&helper_dir)
            .unwrap()
            .flatten()
            .any(|entry| entry
                .file_name()
                .to_string_lossy()
                .starts_with("ammolite-update-helper-")));
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn agent_config_uses_native_tls() {
        assert_eq!(
            agent().config().tls_config().provider(),
            ureq::tls::TlsProvider::NativeTls
        );
        assert_eq!(agent().config().max_redirects(), 0);
    }

    #[test]
    fn status_text_covers_every_state() {
        assert_eq!(UpdateState::Idle.status_text(), "Not checked yet.");
        assert_eq!(UpdateState::Checking.status_text(), "Checking...");
        assert_eq!(UpdateState::UpToDate.status_text(), "Up to date");
        assert_eq!(
            UpdateState::Downloading {
                version: "0.6.0".to_owned(),
                downloaded: 45,
                total: Some(100),
            }
            .status_text(),
            "Downloading Ammolite 0.6.0... 45%"
        );
        assert_eq!(
            UpdateState::Downloading {
                version: "0.6.0".to_owned(),
                downloaded: 45,
                total: None,
            }
            .status_text(),
            "Downloading Ammolite 0.6.0..."
        );
        assert_eq!(
            UpdateState::Ready {
                version: "0.6.0".to_owned(),
                path: std::path::PathBuf::from("/tmp/update"),
            }
            .status_text(),
            "Ammolite 0.6.0 is ready to install."
        );
        assert_eq!(
            UpdateState::Error("Network unavailable.".to_owned()).status_text(),
            "Network unavailable."
        );
    }
}
