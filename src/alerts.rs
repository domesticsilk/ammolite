//! Phase-end alerts: a short synthesized chime and a system notification.
//!
//! Both are best-effort and dependency-free. The chime is generated as a
//! small WAV and handed to the platform's own player (`paplay`/`aplay` on
//! Linux, `afplay` on macOS, PowerShell's SoundPlayer on Windows);
//! notifications go through `notify-send` on Linux and a PowerShell toast
//! on Windows. Any failure is silent: the in-app notice still shows.

#[cfg(not(test))]
use std::path::PathBuf;
#[cfg(not(test))]
use std::process::{Command, Stdio};

use crate::timer::Notice;

pub fn notice_text(notice: Notice) -> (&'static str, &'static str) {
    match notice {
        Notice::WorkFinished => ("Work finished", "Time for a break."),
        Notice::BreakOver => ("Break over", "Back to focus."),
        Notice::CountdownFinished => ("Countdown finished", "The timer reached zero."),
    }
}

pub fn fire(notice: Notice, sound: bool, notifications: bool) {
    // Tests drive the timer through phase ends; they must stay silent.
    #[cfg(test)]
    let _ = (notice, sound, notifications);
    #[cfg(not(test))]
    {
        if sound {
            play_chime(notice);
        }
        if notifications {
            notify(notice);
        }
    }
}

/// Tone sequences per notice, as (frequency Hz, seconds) pairs. Work ending
/// rises, a break ending falls, and a countdown beeps three times.
fn tones(notice: Notice) -> &'static [(f32, f32)] {
    match notice {
        Notice::WorkFinished => &[(880.0, 0.16), (1318.5, 0.28)],
        Notice::BreakOver => &[(1318.5, 0.16), (880.0, 0.28)],
        Notice::CountdownFinished => &[(1046.5, 0.14), (1046.5, 0.14), (1568.0, 0.30)],
    }
}

/// Render the chime as a 22050 Hz mono 16-bit WAV with a decay envelope, so
/// it sounds like a soft bell rather than a square beep.
pub fn chime_wav(notice: Notice) -> Vec<u8> {
    const RATE: u32 = 22_050;
    const GAP: f32 = 0.05;
    let mut samples: Vec<i16> = Vec::new();
    for &(freq, secs) in tones(notice) {
        let count = (RATE as f32 * secs) as usize;
        for i in 0..count {
            let t = i as f32 / RATE as f32;
            let envelope = (-3.5 * t / secs).exp();
            let value = (2.0 * std::f32::consts::PI * freq * t).sin() * envelope * 0.5;
            samples.push((value * i16::MAX as f32) as i16);
        }
        samples.resize(samples.len() + (RATE as f32 * GAP) as usize, 0);
    }
    let data_len = (samples.len() * 2) as u32;
    let mut wav = Vec::with_capacity(44 + data_len as usize);
    wav.extend_from_slice(b"RIFF");
    wav.extend_from_slice(&(36 + data_len).to_le_bytes());
    wav.extend_from_slice(b"WAVEfmt ");
    wav.extend_from_slice(&16u32.to_le_bytes());
    wav.extend_from_slice(&1u16.to_le_bytes()); // PCM
    wav.extend_from_slice(&1u16.to_le_bytes()); // mono
    wav.extend_from_slice(&RATE.to_le_bytes());
    wav.extend_from_slice(&(RATE * 2).to_le_bytes());
    wav.extend_from_slice(&2u16.to_le_bytes());
    wav.extend_from_slice(&16u16.to_le_bytes());
    wav.extend_from_slice(b"data");
    wav.extend_from_slice(&data_len.to_le_bytes());
    for sample in samples {
        wav.extend_from_slice(&sample.to_le_bytes());
    }
    wav
}

#[cfg(not(test))]
fn chime_path(notice: Notice) -> PathBuf {
    let name = match notice {
        Notice::WorkFinished => "ammolite-work-finished.wav",
        Notice::BreakOver => "ammolite-break-over.wav",
        Notice::CountdownFinished => "ammolite-countdown-finished.wav",
    };
    std::env::temp_dir().join(name)
}

#[cfg(not(test))]
fn spawn_quiet(command: &mut Command) -> bool {
    command
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .spawn()
        .is_ok()
}

pub fn play_chime(notice: Notice) {
    #[cfg(test)]
    let _ = notice;
    #[cfg(not(test))]
    {
        let path = chime_path(notice);
        if std::fs::write(&path, chime_wav(notice)).is_err() {
            return;
        }
        #[cfg(target_os = "windows")]
        {
            use std::os::windows::process::CommandExt;
            const CREATE_NO_WINDOW: u32 = 0x0800_0000;
            let script = format!(
                "(New-Object Media.SoundPlayer '{}').PlaySync()",
                path.display()
            );
            let mut command = Command::new("powershell");
            command
                .args(["-NoProfile", "-NonInteractive", "-Command", &script])
                .creation_flags(CREATE_NO_WINDOW);
            spawn_quiet(&mut command);
        }
        #[cfg(target_os = "macos")]
        {
            spawn_quiet(Command::new("afplay").arg(&path));
        }
        #[cfg(not(any(target_os = "windows", target_os = "macos")))]
        {
            if !spawn_quiet(Command::new("paplay").arg(&path)) {
                spawn_quiet(Command::new("aplay").arg("-q").arg(&path));
            }
        }
    }
}

#[cfg(not(test))]
fn notify(notice: Notice) {
    let (title, body) = notice_text(notice);
    #[cfg(target_os = "windows")]
    {
        use std::os::windows::process::CommandExt;
        const CREATE_NO_WINDOW: u32 = 0x0800_0000;
        let script = format!(
            "[Windows.UI.Notifications.ToastNotificationManager, Windows.UI.Notifications, ContentType = WindowsRuntime] | Out-Null; \
             $xml = [Windows.UI.Notifications.ToastNotificationManager]::GetTemplateContent([Windows.UI.Notifications.ToastTemplateType]::ToastText02); \
             $texts = $xml.GetElementsByTagName('text'); \
             $texts.Item(0).AppendChild($xml.CreateTextNode('Ammolite: {title}')) | Out-Null; \
             $texts.Item(1).AppendChild($xml.CreateTextNode('{body}')) | Out-Null; \
             [Windows.UI.Notifications.ToastNotificationManager]::CreateToastNotifier('Ammolite').Show([Windows.UI.Notifications.ToastNotification]::new($xml))"
        );
        let mut command = Command::new("powershell");
        command
            .args(["-NoProfile", "-NonInteractive", "-Command", &script])
            .creation_flags(CREATE_NO_WINDOW);
        spawn_quiet(&mut command);
    }
    #[cfg(target_os = "macos")]
    {
        let script = format!("display notification \"{body}\" with title \"Ammolite: {title}\"");
        spawn_quiet(Command::new("osascript").args(["-e", &script]));
    }
    #[cfg(not(any(target_os = "windows", target_os = "macos")))]
    {
        spawn_quiet(Command::new("notify-send").args(["-a", "Ammolite", title, body]));
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn chime_wav_is_a_valid_pcm_wave() {
        for notice in [
            Notice::WorkFinished,
            Notice::BreakOver,
            Notice::CountdownFinished,
        ] {
            let wav = chime_wav(notice);
            assert_eq!(&wav[0..4], b"RIFF");
            assert_eq!(&wav[8..12], b"WAVE");
            assert_eq!(&wav[36..40], b"data");
            let data_len = u32::from_le_bytes(wav[40..44].try_into().unwrap()) as usize;
            assert_eq!(wav.len(), 44 + data_len);
            // Between a third of a second and a second of audio.
            assert!(data_len > 22_050 / 3 && data_len < 22_050 * 2);
            // Not silence.
            assert!(wav[44..].iter().any(|byte| *byte != 0));
        }
    }

    #[test]
    fn each_notice_has_its_own_text_and_tones() {
        assert_eq!(notice_text(Notice::WorkFinished).0, "Work finished");
        assert_eq!(notice_text(Notice::BreakOver).0, "Break over");
        assert_eq!(
            notice_text(Notice::CountdownFinished).0,
            "Countdown finished"
        );
        assert_ne!(
            chime_wav(Notice::WorkFinished),
            chime_wav(Notice::BreakOver)
        );
    }
}
