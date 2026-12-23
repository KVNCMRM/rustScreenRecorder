//! Desktop notifications shown when a recording starts or finishes, worded
//! differently depending on whether a human operator or an AI agent started
//! it (see TERMS.md, section 5, "Use by AI Agents") — so whoever is at the
//! machine can tell at a glance who is recording.

use std::path::Path;

/// (title, body) for the notification shown when a recording starts.
pub fn started_text(label: &str, by_agent: bool) -> (String, String) {
    if by_agent {
        (
            "🤖 AI Ajanı Kayıt Başlattı".to_string(),
            format!("Bir yapay zeka ajanı kayda başladı: {label}"),
        )
    } else {
        ("Kayıt Başladı".to_string(), format!("Kayıt başladı: {label}"))
    }
}

/// (title, body) for the notification shown when a recording finishes.
pub fn finished_text(output: &Path, by_agent: bool) -> (String, String) {
    let path = output.display().to_string();
    if by_agent {
        (
            "🤖 AI Ajanı Kaydı Tamamladı".to_string(),
            format!("Yapay zeka ajanının başlattığı kayıt kaydedildi: {path}"),
        )
    } else {
        ("Kayıt Tamamlandı".to_string(), format!("Kaydedildi: {path}"))
    }
}

/// Best-effort desktop notification. A recording must never fail because a
/// notification couldn't be shown (headless machine, no display server,
/// notification daemon not running, etc.), so failures are logged to
/// stderr and otherwise ignored.
pub fn notify(title: &str, body: &str) {
    if let Err(e) = notify_rust::Notification::new().summary(title).body(body).show() {
        eprintln!("warning: could not show desktop notification: {e}");
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::path::Path;

    #[test]
    fn started_text_differs_for_agent_vs_human() {
        let (human_title, human_body) = started_text("video, 30 fps", false);
        let (agent_title, agent_body) = started_text("video, 30 fps", true);

        assert_ne!(human_title, agent_title);
        assert_ne!(human_body, agent_body);
        assert!(!human_title.contains("AI Ajanı"));
        assert!(agent_title.contains("AI Ajanı"));
        assert!(agent_body.contains("yapay zeka ajanı"));
    }

    #[test]
    fn finished_text_differs_for_agent_vs_human_and_includes_path() {
        let path = Path::new("/tmp/out.mp4");
        let (human_title, human_body) = finished_text(path, false);
        let (agent_title, agent_body) = finished_text(path, true);

        assert_ne!(human_title, agent_title);
        assert!(human_body.contains("/tmp/out.mp4"));
        assert!(agent_body.contains("/tmp/out.mp4"));
        assert!(agent_title.contains("AI Ajanı"));
        assert!(!human_title.contains("AI Ajanı"));
    }
}
