use crate::utils::helpers::{ensure_dir, today_date};
use std::path::{Path, PathBuf};

#[derive(Clone)]
pub struct MemoryStore {
    memory_dir: PathBuf,
    memory_file: PathBuf,
    facts_file: PathBuf,
    policies_file: PathBuf,
    soul_file: PathBuf,
}

impl MemoryStore {
    pub fn new(workspace: &Path) -> std::io::Result<Self> {
        let memory_dir = ensure_dir(&workspace.join("memory"))?;
        let memory_file = memory_dir.join("MEMORY.md");
        let facts_file = memory_dir.join("FACTS.md");
        let policies_file = memory_dir.join("POLICIES.md");
        let soul_file = memory_dir.join("SOUL.md");
        let store = Self {
            memory_dir,
            memory_file,
            facts_file,
            policies_file,
            soul_file,
        };
        store.ensure_defaults()?;
        Ok(store)
    }

    pub fn today_file(&self) -> PathBuf {
        self.memory_dir.join(format!("{}.md", today_date()))
    }

    pub fn read_today(&self) -> String {
        let path = self.today_file();
        std::fs::read_to_string(path).unwrap_or_default()
    }

    pub fn append_today(&self, content: &str) -> std::io::Result<()> {
        let path = self.today_file();
        let new_content = if path.exists() {
            let existing = std::fs::read_to_string(&path).unwrap_or_default();
            format!("{}\n{}", existing, content)
        } else {
            format!("# {}\n\n{}", today_date(), content)
        };
        std::fs::write(path, new_content)
    }

    pub fn read_long_term(&self) -> String {
        std::fs::read_to_string(&self.memory_file).unwrap_or_default()
    }

    pub fn write_long_term(&self, content: &str) -> std::io::Result<()> {
        std::fs::write(&self.memory_file, content)
    }

    pub fn read_facts(&self) -> String {
        std::fs::read_to_string(&self.facts_file).unwrap_or_default()
    }

    pub fn append_facts(&self, content: &str) -> std::io::Result<()> {
        self.append_structured(&self.facts_file, "Facts", content)
    }

    pub fn read_policies(&self) -> String {
        std::fs::read_to_string(&self.policies_file).unwrap_or_default()
    }

    pub fn append_policies(&self, content: &str) -> std::io::Result<()> {
        self.append_structured(&self.policies_file, "Policies", content)
    }

    pub fn read_soul(&self) -> String {
        std::fs::read_to_string(&self.soul_file).unwrap_or_default()
    }

    pub fn append_soul(&self, content: &str) -> std::io::Result<()> {
        self.append_structured(&self.soul_file, "Soul", content)
    }

    pub fn get_recent_memories(&self, days: i64) -> String {
        use chrono::{Duration, Local};
        let mut memories = Vec::new();
        let today = Local::now().date_naive();
        for i in 0..days {
            let date = today - Duration::days(i);
            let path = self.memory_dir.join(format!("{}.md", date.format("%Y-%m-%d")));
            if path.exists() {
                if let Ok(content) = std::fs::read_to_string(&path) {
                    memories.push(content);
                }
            }
        }
        memories.join("\n\n---\n\n")
    }

    pub fn list_memory_files(&self) -> Vec<PathBuf> {
        let mut files: Vec<PathBuf> = match std::fs::read_dir(&self.memory_dir) {
            Ok(entries) => entries
                .filter_map(|e| e.ok())
                .map(|e| e.path())
                .filter(|p| {
                    p.file_name()
                        .and_then(|n| n.to_str())
                        .map(|n| n.len() == 10 && n.ends_with(".md"))
                        .unwrap_or(false)
                })
                .collect(),
            Err(_) => vec![],
        };
        files.sort_by(|a, b| b.cmp(a));
        files
    }

    pub fn memory_context(&self) -> String {
        let mut parts = Vec::new();
        let soul = self.read_soul();
        if !soul.trim().is_empty() {
            parts.push(format!("## Soul\n{}", soul));
        }
        let policies = self.read_policies();
        if !policies.trim().is_empty() {
            parts.push(format!("## Policies\n{}", policies));
        }
        let facts = self.read_facts();
        if !facts.trim().is_empty() {
            parts.push(format!("## Facts\n{}", facts));
        }
        let long_term = self.read_long_term();
        if !long_term.trim().is_empty() {
            parts.push(format!("## Long-term Memory\n{}", long_term));
        }
        let today = self.read_today();
        if !today.trim().is_empty() {
            parts.push(format!("## Today's Notes\n{}", today));
        }
        parts.join("\n\n")
    }

    fn append_structured(&self, path: &Path, title: &str, content: &str) -> std::io::Result<()> {
        let new_content = if path.exists() {
            let existing = std::fs::read_to_string(path).unwrap_or_default();
            format!("{}\n{}", existing, content)
        } else {
            format!("# {title}\n\n{content}")
        };
        std::fs::write(path, new_content)
    }

    fn ensure_defaults(&self) -> std::io::Result<()> {
        if !self.memory_file.exists() {
            std::fs::write(&self.memory_file, include_str!("prompts/memory_long_term.md"))?;
        }
        if !self.facts_file.exists() {
            std::fs::write(&self.facts_file, include_str!("prompts/memory_facts.md"))?;
        }
        if !self.policies_file.exists() {
            std::fs::write(&self.policies_file, include_str!("prompts/memory_policies.md"))?;
        }
        if !self.soul_file.exists() {
            std::fs::write(&self.soul_file, include_str!("prompts/memory_soul.md"))?;
        }
        Ok(())
    }
}
