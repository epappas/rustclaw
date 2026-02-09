use chrono::{DateTime, Local};
use std::path::{Path, PathBuf};
use std::env;

pub fn ensure_dir(path: &Path) -> std::io::Result<PathBuf> {
    std::fs::create_dir_all(path)?;
    Ok(path.to_path_buf())
}

pub fn data_dir() -> PathBuf {
    let home = dirs::home_dir().unwrap_or_else(|| PathBuf::from("."));
    home.join(".rustclaw")
}

pub fn workspace_dir(explicit: Option<&Path>) -> std::io::Result<PathBuf> {
    let path = if let Some(p) = explicit {
        p.to_path_buf()
    } else {
        data_dir().join("workspace")
    };
    ensure_dir(&path)
}

pub fn sessions_dir() -> std::io::Result<PathBuf> {
    ensure_dir(&data_dir().join("sessions"))
}

pub fn memory_dir(workspace: Option<&Path>) -> std::io::Result<PathBuf> {
    let ws = workspace_dir(workspace)?;
    ensure_dir(&ws.join("memory"))
}

pub fn skills_dir(workspace: Option<&Path>) -> std::io::Result<PathBuf> {
    let ws = workspace_dir(workspace)?;
    ensure_dir(&ws.join("skills"))
}

pub fn generated_skills_dir(workspace: &Path) -> std::io::Result<PathBuf> {
    ensure_dir(&workspace.join(".rustclaw").join("skills"))
}

pub fn builtin_skills_dir() -> Option<PathBuf> {
    if let Ok(path) = env::var("RUSTCLAW_BUILTIN_SKILLS") {
        let p = PathBuf::from(path);
        if p.join("README.md").exists() || p.join("cron").join("SKILL.md").exists() {
            return Some(p);
        }
    }

    if let Ok(cwd) = env::current_dir() {
        let p = cwd.join("skills");
        if p.join("README.md").exists() {
            return Some(p);
        }
    }

    if let Ok(exe) = env::current_exe() {
        if let Some(dir) = exe.parent() {
            let candidates = [
                dir.join("skills"),
                dir.join("..").join("skills"),
                dir.join("..").join("..").join("skills"),
                dir.join("..").join("..").join("..").join("skills"),
            ];
            for p in candidates {
                if p.join("README.md").exists() {
                    return Some(p);
                }
            }
        }
    }
    None
}

pub fn today_date() -> String {
    Local::now().format("%Y-%m-%d").to_string()
}

pub fn timestamp() -> String {
    DateTime::<Local>::from(Local::now()).to_rfc3339()
}

pub fn truncate_string(s: &str, max_len: usize, suffix: &str) -> String {
    if s.len() <= max_len {
        return s.to_string();
    }
    let trim_len = max_len.saturating_sub(suffix.len());
    let mut out = s[..trim_len].to_string();
    out.push_str(suffix);
    out
}

pub fn safe_filename(name: &str) -> String {
    let unsafe_chars = ['<', '>', ':', '"', '/', '\\', '|', '?', '*'];
    let mut out = name.to_string();
    for ch in unsafe_chars {
        out = out.replace(ch, "_");
    }
    out.trim().to_string()
}

pub fn parse_session_key(key: &str) -> Result<(String, String), String> {
    let mut parts = key.splitn(2, ':');
    let channel = parts.next().unwrap_or("").to_string();
    let chat_id = parts.next().unwrap_or("").to_string();
    if channel.is_empty() || chat_id.is_empty() {
        return Err(format!("Invalid session key: {key}"));
    }
    Ok((channel, chat_id))
}
