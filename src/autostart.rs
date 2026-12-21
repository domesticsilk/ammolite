//! Launch Ammolite at login.
//!
//! Linux uses a freedesktop autostart entry, Windows a HKCU Run value, and
//! macOS a LaunchAgent plist.

#[cfg(any(target_os = "linux", target_os = "macos"))]
use std::path::PathBuf;

pub fn enabled() -> bool {
    #[cfg(target_os = "linux")]
    {
        linux_path().is_some_and(|path| path.exists())
    }
    #[cfg(target_os = "windows")]
    {
        use std::os::windows::process::CommandExt;
        const CREATE_NO_WINDOW: u32 = 0x0800_0000;
        let status = std::process::Command::new("reg")
            .args(["query", WINDOWS_KEY, "/v", WINDOWS_VALUE])
            .creation_flags(CREATE_NO_WINDOW)
            .status();
        status.is_ok_and(|status| status.success())
    }
    #[cfg(target_os = "macos")]
    {
        macos_path().is_some_and(|path| path.exists())
    }
    #[cfg(not(any(target_os = "linux", target_os = "windows", target_os = "macos")))]
    {
        false
    }
}

pub fn set(enable: bool) -> Result<(), String> {
    #[cfg(target_os = "linux")]
    {
        let path = linux_path().ok_or_else(|| "No config directory for autostart.".to_owned())?;
        if enable {
            let exe = std::env::current_exe()
                .map_err(|err| format!("Could not find the Ammolite executable: {err}"))?;
            if let Some(parent) = path.parent() {
                std::fs::create_dir_all(parent)
                    .map_err(|err| format!("Could not create {}: {err}", parent.display()))?;
            }
            std::fs::write(&path, linux_entry(&exe.to_string_lossy()))
                .map_err(|err| format!("Could not write {}: {err}", path.display()))
        } else if path.exists() {
            std::fs::remove_file(&path)
                .map_err(|err| format!("Could not remove {}: {err}", path.display()))
        } else {
            Ok(())
        }
    }
    #[cfg(target_os = "windows")]
    {
        use std::os::windows::process::CommandExt;
        const CREATE_NO_WINDOW: u32 = 0x0800_0000;
        let mut command = std::process::Command::new("reg");
        if enable {
            let exe = std::env::current_exe()
                .map_err(|err| format!("Could not find the Ammolite executable: {err}"))?;
            command.args([
                "add",
                WINDOWS_KEY,
                "/v",
                WINDOWS_VALUE,
                "/t",
                "REG_SZ",
                "/d",
                &format!("\"{}\"", exe.display()),
                "/f",
            ]);
        } else {
            command.args(["delete", WINDOWS_KEY, "/v", WINDOWS_VALUE, "/f"]);
        }
        let output = command
            .creation_flags(CREATE_NO_WINDOW)
            .output()
            .map_err(|err| format!("Could not update startup settings: {err}"))?;
        if output.status.success() || (!enable && !enabled()) {
            Ok(())
        } else {
            Err("Could not update startup settings in the registry.".to_owned())
        }
    }
    #[cfg(target_os = "macos")]
    {
        let path = macos_path().ok_or_else(|| "No LaunchAgents directory found.".to_owned())?;
        if enable {
            let exe = std::env::current_exe()
                .map_err(|err| format!("Could not find the Ammolite executable: {err}"))?;
            if let Some(parent) = path.parent() {
                std::fs::create_dir_all(parent)
                    .map_err(|err| format!("Could not create {}: {err}", parent.display()))?;
            }
            std::fs::write(&path, macos_plist(&exe.to_string_lossy()))
                .map_err(|err| format!("Could not write {}: {err}", path.display()))
        } else if path.exists() {
            std::fs::remove_file(&path)
                .map_err(|err| format!("Could not remove {}: {err}", path.display()))
        } else {
            Ok(())
        }
    }
    #[cfg(not(any(target_os = "linux", target_os = "windows", target_os = "macos")))]
    {
        let _ = enable;
        Err("Launch at login is not supported on this platform.".to_owned())
    }
}

#[cfg(target_os = "linux")]
fn linux_path() -> Option<PathBuf> {
    let base = std::env::var_os("XDG_CONFIG_HOME")
        .map(PathBuf::from)
        .or_else(|| std::env::var_os("HOME").map(|home| PathBuf::from(home).join(".config")))?;
    Some(base.join("autostart").join("ammolite.desktop"))
}

#[cfg(any(target_os = "linux", test))]
fn linux_entry(exe: &str) -> String {
    let escaped = exe.replace('\\', "\\\\").replace('"', "\\\"");
    format!(
        "[Desktop Entry]\nType=Application\nName=Ammolite\nComment=Focus timer and task ledger\nExec=\"{escaped}\"\nIcon=ammolite\nTerminal=false\nX-GNOME-Autostart-enabled=true\n"
    )
}

#[cfg(target_os = "windows")]
const WINDOWS_KEY: &str = r"HKCU\Software\Microsoft\Windows\CurrentVersion\Run";
#[cfg(target_os = "windows")]
const WINDOWS_VALUE: &str = "Ammolite";

#[cfg(target_os = "macos")]
fn macos_path() -> Option<PathBuf> {
    std::env::var_os("HOME").map(|home| {
        PathBuf::from(home)
            .join("Library")
            .join("LaunchAgents")
            .join("com.ammolite.app.plist")
    })
}

#[cfg(any(target_os = "macos", test))]
fn macos_plist(exe: &str) -> String {
    let escaped = exe
        .replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;");
    format!(
        "<?xml version=\"1.0\" encoding=\"UTF-8\"?>\n<!DOCTYPE plist PUBLIC \"-//Apple//DTD PLIST 1.0//EN\" \"http://www.apple.com/DTDs/PropertyList-1.0.dtd\">\n<plist version=\"1.0\">\n<dict>\n  <key>Label</key><string>com.ammolite.app</string>\n  <key>ProgramArguments</key>\n  <array><string>{escaped}</string></array>\n  <key>RunAtLoad</key><true/>\n</dict>\n</plist>\n"
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn desktop_entry_quotes_the_executable() {
        let entry = linux_entry("/opt/Ammolite/ammolite");
        assert!(entry.contains("Exec=\"/opt/Ammolite/ammolite\""));
        assert!(entry.contains("X-GNOME-Autostart-enabled=true"));
        assert!(linux_entry("/tmp/a\"b").contains("Exec=\"/tmp/a\\\"b\""));
    }

    #[test]
    fn launch_agent_escapes_xml() {
        let plist = macos_plist("/Applications/A & B/ammolite");
        assert!(plist.contains("<string>/Applications/A &amp; B/ammolite</string>"));
        assert!(plist.contains("<key>RunAtLoad</key><true/>"));
    }
}
