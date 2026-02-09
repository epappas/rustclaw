use std::path::PathBuf;
use std::sync::{Arc, Mutex};
use tokio::task::JoinHandle;
use tracing::{debug, error, info};

pub const DEFAULT_HEARTBEAT_INTERVAL_S: u64 = 30 * 60;

pub const HEARTBEAT_PROMPT: &str = "Read HEARTBEAT.md in your workspace (if it exists).\nFollow any instructions or tasks listed there.\nIf nothing needs attention, reply with just: HEARTBEAT_OK";

pub const HEARTBEAT_OK_TOKEN: &str = "HEARTBEAT_OK";

fn is_heartbeat_empty(content: Option<&str>) -> bool {
    let Some(content) = content else { return true; };
    let skip_patterns = ["- [ ]", "* [ ]", "- [x]", "* [x]"];
    for line in content.lines() {
        let line = line.trim();
        if line.is_empty() || line.starts_with('#') || line.starts_with("<!--") || skip_patterns.contains(&line) {
            continue;
        }
        return false;
    }
    true
}

#[derive(Clone)]
pub struct HeartbeatService {
    workspace: PathBuf,
    on_heartbeat: Arc<Mutex<Option<Arc<dyn Fn(String) -> JoinHandle<String> + Send + Sync>>>>,
    interval_s: u64,
    enabled: bool,
    running: Arc<Mutex<bool>>,
    task: Arc<Mutex<Option<JoinHandle<()>>>>,
}

impl HeartbeatService {
    pub fn new(workspace: PathBuf, interval_s: u64, enabled: bool) -> Self {
        Self {
            workspace,
            on_heartbeat: Arc::new(Mutex::new(None)),
            interval_s,
            enabled,
            running: Arc::new(Mutex::new(false)),
            task: Arc::new(Mutex::new(None)),
        }
    }

    pub fn set_handler<F>(&self, handler: F)
    where
        F: Fn(String) -> JoinHandle<String> + Send + Sync + 'static,
    {
        if let Ok(mut cb) = self.on_heartbeat.lock() {
            *cb = Some(Arc::new(handler));
        }
    }

    pub fn heartbeat_file(&self) -> PathBuf {
        self.workspace.join("HEARTBEAT.md")
    }

    fn read_heartbeat_file(&self) -> Option<String> {
        std::fs::read_to_string(self.heartbeat_file()).ok()
    }

    pub async fn start(&self) {
        if !self.enabled {
            info!("Heartbeat disabled");
            return;
        }
        {
            let mut running = self.running.lock().unwrap();
            *running = true;
        }
        let service = self.clone();
        let handle = tokio::spawn(async move {
            service.run_loop().await;
        });
        if let Ok(mut task) = self.task.lock() {
            *task = Some(handle);
        }
        info!("Heartbeat started (every {}s)", self.interval_s);
    }

    pub fn stop(&self) {
        if let Ok(mut running) = self.running.lock() {
            *running = false;
        }
        if let Ok(mut task) = self.task.lock() {
            if let Some(handle) = task.take() {
                handle.abort();
            }
        }
    }

    async fn run_loop(&self) {
        loop {
            {
                if let Ok(running) = self.running.lock() {
                    if !*running {
                        break;
                    }
                }
            }
            tokio::time::sleep(std::time::Duration::from_secs(self.interval_s)).await;
            if let Ok(running) = self.running.lock() {
                if !*running {
                    break;
                }
            }
            if let Err(e) = self.tick().await {
                error!("Heartbeat error: {}", e);
            }
        }
    }

    async fn tick(&self) -> Result<(), String> {
        let content = self.read_heartbeat_file();
        if is_heartbeat_empty(content.as_deref()) {
            debug!("Heartbeat: no tasks (HEARTBEAT.md empty)");
            return Ok(());
        }
        info!("Heartbeat: checking for tasks...");
        let cb = self.on_heartbeat.lock().unwrap().clone();
        if let Some(cb) = cb {
            match cb(HEARTBEAT_PROMPT.to_string()).await {
                Ok(response) => {
                    if response
                        .to_uppercase()
                        .replace('_', "")
                        .contains(&HEARTBEAT_OK_TOKEN.replace('_', "").to_uppercase())
                    {
                        info!("Heartbeat: OK (no action needed)");
                    } else {
                        info!("Heartbeat: completed task");
                    }
                }
                Err(e) => {
                    error!("Heartbeat execution failed: {}", e);
                }
            }
        }
        Ok(())
    }

    pub async fn trigger_now(&self) -> Option<String> {
        let cb = self.on_heartbeat.lock().unwrap().clone()?;
        match cb(HEARTBEAT_PROMPT.to_string()).await {
            Ok(res) => Some(res),
            Err(_) => None,
        }
    }
}
