use regex::Regex;
use std::collections::HashMap;
use std::path::{Path, PathBuf};

#[derive(Clone)]
pub struct SkillsLoader {
    workspace_skills: PathBuf,
    generated_skills: Option<PathBuf>,
    builtin_skills: Option<PathBuf>,
}

impl SkillsLoader {
    pub fn new(workspace: &Path, builtin_skills_dir: Option<PathBuf>) -> Self {
        Self::new_with_generated(workspace, builtin_skills_dir, Some(workspace.join(".rustclaw").join("skills")))
    }

    pub fn new_with_generated(
        workspace: &Path,
        builtin_skills_dir: Option<PathBuf>,
        generated_skills_dir: Option<PathBuf>,
    ) -> Self {
        let workspace_skills = workspace.join("skills");
        Self {
            workspace_skills,
            generated_skills: generated_skills_dir,
            builtin_skills: builtin_skills_dir,
        }
    }

    pub fn list_skills(&self, filter_unavailable: bool) -> Vec<SkillInfo> {
        let mut skills = Vec::new();

        if self.workspace_skills.exists() {
            if let Ok(entries) = std::fs::read_dir(&self.workspace_skills) {
                for entry in entries.flatten() {
                    let path = entry.path();
                    if path.is_dir() {
                        let skill_file = path.join("SKILL.md");
                        if skill_file.exists() {
                            skills.push(SkillInfo {
                                name: path.file_name().unwrap_or_default().to_string_lossy().to_string(),
                                path: skill_file,
                                source: SkillSource::Workspace,
                            });
                        }
                    }
                }
            }
        }

        if let Some(builtin) = &self.builtin_skills {
            if builtin.exists() {
                if let Ok(entries) = std::fs::read_dir(builtin) {
                    for entry in entries.flatten() {
                        let path = entry.path();
                        if path.is_dir() {
                            let skill_file = path.join("SKILL.md");
                            if skill_file.exists() {
                                let name = path.file_name().unwrap_or_default().to_string_lossy().to_string();
                                if !skills.iter().any(|s| s.name == name) {
                                    skills.push(SkillInfo { name, path: skill_file, source: SkillSource::Builtin });
                                }
                            }
                        }
                    }
                }
            }
        }

        if let Some(generated) = &self.generated_skills {
            if generated.exists() {
                if let Ok(entries) = std::fs::read_dir(generated) {
                    for entry in entries.flatten() {
                        let path = entry.path();
                        if path.is_dir() {
                            let skill_file = path.join("SKILL.md");
                            if skill_file.exists() {
                                let name = path.file_name().unwrap_or_default().to_string_lossy().to_string();
                                if !skills.iter().any(|s| s.name == name) {
                                    skills.push(SkillInfo { name, path: skill_file, source: SkillSource::Generated });
                                }
                            }
                        }
                    }
                }
            }
        }

        if filter_unavailable {
            skills.into_iter().filter(|s| self.check_requirements(&self.skill_meta_json(&s.name))).collect()
        } else {
            skills
        }
    }

    pub fn load_skill(&self, name: &str) -> Option<String> {
        let path = self.skill_path(name)?;
        std::fs::read_to_string(path).ok()
    }

    pub fn load_skills_for_context(&self, skill_names: &[String]) -> String {
        let mut parts = Vec::new();
        for name in skill_names {
            if let Some(content) = self.load_skill(name) {
                let stripped = self.strip_frontmatter(&content);
                parts.push(format!("### Skill: {name}\n\n{stripped}"));
            }
        }
        parts.join("\n\n---\n\n")
    }

    pub fn build_skills_summary(&self) -> String {
        let all_skills = self.list_skills(false);
        if all_skills.is_empty() {
            return String::new();
        }
        let mut lines = Vec::new();
        lines.push("<skills>".to_string());
        for s in all_skills {
            let desc = self.skill_description(&s.name);
            let meta = self.skill_meta_json(&s.name);
            let available = self.check_requirements(&meta);
            lines.push(format!("  <skill available=\"{}\">", available));
            lines.push(format!("    <name>{}</name>", escape_xml(&s.name)));
            lines.push(format!("    <description>{}</description>", escape_xml(&desc)));
            lines.push(format!("    <location>{}</location>", s.path.display()));
            if !available {
                let missing = self.missing_requirements(&meta);
                if !missing.is_empty() {
                    lines.push(format!("    <requires>{}</requires>", escape_xml(&missing)));
                }
            }
            lines.push("  </skill>".to_string());
        }
        lines.push("</skills>".to_string());
        lines.join("\n")
    }

    pub fn get_always_skills(&self) -> Vec<String> {
        let mut out = Vec::new();
        for s in self.list_skills(true) {
            let meta = self.skill_meta_json(&s.name);
            let always = meta.get("always").and_then(|v| v.as_bool()).unwrap_or(false);
            if always {
                out.push(s.name);
            }
        }
        out
    }

    pub fn get_skill_metadata(&self, name: &str) -> Option<HashMap<String, String>> {
        let content = self.load_skill(name)?;
        if !content.starts_with("---") {
            return None;
        }
        let re = Regex::new(r"^---\n(.*?)\n---").ok()?;
        let caps = re.captures(&content)?;
        let mut meta = HashMap::new();
        for line in caps.get(1)?.as_str().lines() {
            if let Some((k, v)) = line.split_once(':') {
                meta.insert(k.trim().to_string(), v.trim().trim_matches('"').trim_matches('\'').to_string());
            }
        }
        Some(meta)
    }

    pub fn skill_meta_json(&self, name: &str) -> HashMap<String, serde_json::Value> {
        let meta = self.get_skill_metadata(name).unwrap_or_default();
        let raw = meta.get("metadata").cloned().unwrap_or_default();
        parse_metadata(&raw)
    }

    fn skill_description(&self, name: &str) -> String {
        if let Some(meta) = self.get_skill_metadata(name) {
            if let Some(desc) = meta.get("description") {
                return desc.to_string();
            }
        }
        name.to_string()
    }

    fn missing_requirements(&self, meta: &HashMap<String, serde_json::Value>) -> String {
        let mut missing = Vec::new();
        if let Some(requires) = meta.get("requires").and_then(|v| v.as_object()) {
            if let Some(bins) = requires.get("bins").and_then(|v| v.as_array()) {
                for b in bins {
                    if let Some(bin) = b.as_str() {
                        if which::which(bin).is_err() {
                            missing.push(format!("CLI: {bin}"));
                        }
                    }
                }
            }
            if let Some(envs) = requires.get("env").and_then(|v| v.as_array()) {
                for e in envs {
                    if let Some(env) = e.as_str() {
                        if std::env::var(env).is_err() {
                            missing.push(format!("ENV: {env}"));
                        }
                    }
                }
            }
        }
        missing.join(", ")
    }

    fn check_requirements(&self, meta: &HashMap<String, serde_json::Value>) -> bool {
        if let Some(requires) = meta.get("requires").and_then(|v| v.as_object()) {
            if let Some(bins) = requires.get("bins").and_then(|v| v.as_array()) {
                for b in bins {
                    if let Some(bin) = b.as_str() {
                        if which::which(bin).is_err() {
                            return false;
                        }
                    }
                }
            }
            if let Some(envs) = requires.get("env").and_then(|v| v.as_array()) {
                for e in envs {
                    if let Some(env) = e.as_str() {
                        if std::env::var(env).is_err() {
                            return false;
                        }
                    }
                }
            }
        }
        true
    }

    fn strip_frontmatter(&self, content: &str) -> String {
        if content.starts_with("---") {
            let re = Regex::new(r"^---\n.*?\n---\n").ok();
            if let Some(re) = re {
                if let Some(mat) = re.find(content) {
                    return content[mat.end()..].trim().to_string();
                }
            }
        }
        content.trim().to_string()
    }

    fn skill_path(&self, name: &str) -> Option<PathBuf> {
        let workspace = self.workspace_skills.join(name).join("SKILL.md");
        if workspace.exists() {
            return Some(workspace);
        }
        if let Some(builtin) = &self.builtin_skills {
            let builtin_path = builtin.join(name).join("SKILL.md");
            if builtin_path.exists() {
                return Some(builtin_path);
            }
        }
        if let Some(generated) = &self.generated_skills {
            let generated_path = generated.join(name).join("SKILL.md");
            if generated_path.exists() {
                return Some(generated_path);
            }
        }
        None
    }
}

#[derive(Clone)]
pub struct SkillInfo {
    pub name: String,
    pub path: PathBuf,
    pub source: SkillSource,
}

#[derive(Clone)]
pub enum SkillSource {
    Workspace,
    Builtin,
    Generated,
}

fn escape_xml(s: &str) -> String {
    s.replace('&', "&amp;").replace('<', "&lt;").replace('>', "&gt;")
}

fn parse_metadata(raw: &str) -> HashMap<String, serde_json::Value> {
    if raw.is_empty() {
        return HashMap::new();
    }
    serde_json::from_str(raw).unwrap_or_default()
}
