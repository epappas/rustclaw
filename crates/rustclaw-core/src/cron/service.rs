use crate::cron::types::{CronJob, CronJobState, CronPayload, CronSchedule, CronStore};
use chrono::{Local, Utc};
use chrono_tz::Tz;
use cron::Schedule;
use serde_json::Value;
use std::path::PathBuf;
use std::str::FromStr;
use std::sync::{Arc, Mutex};
use tokio::task::JoinHandle;
use tracing::{info, warn};
use uuid::Uuid;

fn now_ms() -> i64 {
    Utc::now().timestamp_millis()
}

fn compute_next_run(schedule: &CronSchedule, now_ms: i64) -> Option<i64> {
    match schedule.kind.as_str() {
        "at" => {
            if let Some(at_ms) = schedule.at_ms {
                if at_ms > now_ms { Some(at_ms) } else { None }
            } else {
                None
            }
        }
        "every" => {
            let every_ms = schedule.every_ms.unwrap_or(0);
            if every_ms <= 0 { None } else { Some(now_ms + every_ms) }
        }
        "cron" => {
            let expr = schedule.expr.as_deref()?;
            let tz: Option<Tz> = schedule.tz.as_deref().and_then(|t| Tz::from_str(t).ok());
            let schedule = Schedule::from_str(expr).ok()?;
            let next = if let Some(tz) = tz {
                schedule.upcoming(tz).next().map(|dt| dt.with_timezone(&Utc))
            } else {
                schedule.upcoming(Local).next().map(|dt| dt.with_timezone(&Utc))
            }?;
            Some(next.timestamp_millis())
        }
        _ => None,
    }
}

#[derive(Clone)]
pub struct CronService {
    store_path: PathBuf,
    on_job: Arc<Mutex<Option<Arc<dyn Fn(CronJob) -> JoinHandle<Option<String>> + Send + Sync>>>>,
    store: Arc<Mutex<Option<CronStore>>>,
    timer_task: Arc<Mutex<Option<JoinHandle<()>>>>,
    running: Arc<Mutex<bool>>,
}

impl CronService {
    pub fn new(store_path: PathBuf) -> Self {
        Self {
            store_path,
            on_job: Arc::new(Mutex::new(None)),
            store: Arc::new(Mutex::new(None)),
            timer_task: Arc::new(Mutex::new(None)),
            running: Arc::new(Mutex::new(false)),
        }
    }

    pub fn set_on_job<F>(&self, handler: F)
    where
        F: Fn(CronJob) -> JoinHandle<Option<String>> + Send + Sync + 'static,
    {
        if let Ok(mut cb) = self.on_job.lock() {
            *cb = Some(Arc::new(handler));
        }
    }

    fn load_store(&self) -> CronStore {
        let mut guard = self.store.lock().unwrap();
        if let Some(store) = guard.clone() {
            return store;
        }
        if self.store_path.exists() {
            match std::fs::read_to_string(&self.store_path) {
                Ok(text) => {
                    let store: CronStore = serde_json::from_str(&text).unwrap_or_default();
                    *guard = Some(store.clone());
                    return store;
                }
                Err(e) => warn!("Failed to load cron store: {}", e),
            }
        }
        let store = CronStore::default();
        *guard = Some(store.clone());
        store
    }

    fn save_store(&self, store: &CronStore) {
        if let Some(parent) = self.store_path.parent() {
            if let Err(e) = std::fs::create_dir_all(parent) {
                warn!("Failed to create cron dir: {}", e);
                return;
            }
        }
        if let Ok(json) = serde_json::to_string_pretty(store) {
            if let Err(e) = std::fs::write(&self.store_path, json) {
                warn!("Failed to write cron store: {}", e);
            }
        }
        if let Ok(mut guard) = self.store.lock() {
            *guard = Some(store.clone());
        }
    }

    pub async fn start(&self) {
        {
            let mut running = self.running.lock().unwrap();
            *running = true;
        }
        let mut store = self.load_store();
        let now = now_ms();
        for job in store.jobs.iter_mut() {
            if job.enabled {
                job.state.next_run_at_ms = compute_next_run(&job.schedule, now);
            }
        }
        self.save_store(&store);
        self.arm_timer();
        info!("Cron service started with {} jobs", store.jobs.len());
    }

    pub fn stop(&self) {
        if let Ok(mut running) = self.running.lock() {
            *running = false;
        }
        if let Ok(mut task) = self.timer_task.lock() {
            if let Some(handle) = task.take() {
                handle.abort();
            }
        }
    }

    fn get_next_wake_ms(&self, store: &CronStore) -> Option<i64> {
        store
            .jobs
            .iter()
            .filter(|j| j.enabled)
            .filter_map(|j| j.state.next_run_at_ms)
            .min()
    }

    fn arm_timer(&self) {
        let store = self.load_store();
        let Some(next_wake) = self.get_next_wake_ms(&store) else { return; };
        if let Ok(running) = self.running.lock() {
            if !*running {
                return;
            }
        }
        let delay_ms = (next_wake - now_ms()).max(0) as u64;
        let service = self.clone();
        let handle = tokio::spawn(async move {
            tokio::time::sleep(std::time::Duration::from_millis(delay_ms)).await;
            service.on_timer().await;
        });
        if let Ok(mut task) = self.timer_task.lock() {
            if let Some(existing) = task.take() {
                existing.abort();
            }
            *task = Some(handle);
        }
    }

    async fn on_timer(&self) {
        let mut store = self.load_store();
        let now = now_ms();
        let due: Vec<CronJob> = store
            .jobs
            .iter()
            .cloned()
            .filter(|j| j.enabled)
            .filter(|j| j.state.next_run_at_ms.unwrap_or(0) <= now)
            .collect();

        for mut job in due {
            self.execute_job(&mut job).await;
            if let Some(idx) = store.jobs.iter().position(|j| j.id == job.id) {
                store.jobs[idx] = job;
            }
        }

        self.save_store(&store);
        self.arm_timer();
    }

    async fn execute_job(&self, job: &mut CronJob) {
        let start_ms = now_ms();
        info!("Cron: executing job '{}' ({})", job.name, job.id);
        let cb = self.on_job.lock().unwrap().clone();
        let _response = if let Some(cb) = cb {
            match cb(job.clone()).await {
                Ok(v) => v,
                Err(e) => {
                    job.state.last_status = Some("error".to_string());
                    job.state.last_error = Some(e.to_string());
                    None
                }
            }
        } else {
            None
        };
        job.state.last_run_at_ms = Some(start_ms);
        job.updated_at_ms = now_ms();
        if job.state.last_status.is_none() {
            job.state.last_status = Some("ok".to_string());
            job.state.last_error = None;
        }

        if job.schedule.kind == "at" {
            if job.delete_after_run {
                job.enabled = false;
            } else {
                job.enabled = false;
                job.state.next_run_at_ms = None;
            }
        } else {
            job.state.next_run_at_ms = compute_next_run(&job.schedule, now_ms());
        }
    }

    pub fn list_jobs(&self, include_disabled: bool) -> Vec<CronJob> {
        let store = self.load_store();
        let mut jobs: Vec<CronJob> = store
            .jobs
            .into_iter()
            .filter(|j| include_disabled || j.enabled)
            .collect();
        jobs.sort_by_key(|j| j.state.next_run_at_ms.unwrap_or(i64::MAX));
        jobs
    }

    pub fn add_job(
        &self,
        name: String,
        schedule: CronSchedule,
        message: String,
        deliver: bool,
        channel: Option<String>,
        to: Option<String>,
        delete_after_run: bool,
    ) -> CronJob {
        let mut store = self.load_store();
        let now = now_ms();
        let job = CronJob {
            id: Uuid::new_v4().to_string()[..8].to_string(),
            name,
            enabled: true,
            schedule: schedule.clone(),
            payload: CronPayload {
                kind: "agent_turn".to_string(),
                message,
                deliver,
                channel,
                to,
            },
            state: CronJobState {
                next_run_at_ms: compute_next_run(&schedule, now),
                ..CronJobState::default()
            },
            created_at_ms: now,
            updated_at_ms: now,
            delete_after_run,
        };
        store.jobs.push(job.clone());
        self.save_store(&store);
        self.arm_timer();
        info!("Cron: added job '{}' ({})", job.name, job.id);
        job
    }

    pub fn remove_job(&self, job_id: &str) -> bool {
        let mut store = self.load_store();
        let before = store.jobs.len();
        store.jobs.retain(|j| j.id != job_id);
        let removed = store.jobs.len() < before;
        if removed {
            self.save_store(&store);
            self.arm_timer();
            info!("Cron: removed job {}", job_id);
        }
        removed
    }

    pub fn enable_job(&self, job_id: &str, enabled: bool) -> Option<CronJob> {
        let mut store = self.load_store();
        let mut updated = None;
        for job in store.jobs.iter_mut() {
            if job.id == job_id {
                job.enabled = enabled;
                job.updated_at_ms = now_ms();
                if enabled {
                    job.state.next_run_at_ms = compute_next_run(&job.schedule, now_ms());
                } else {
                    job.state.next_run_at_ms = None;
                }
                updated = Some(job.clone());
                break;
            }
        }
        if updated.is_some() {
            self.save_store(&store);
            self.arm_timer();
        }
        updated
    }

    pub async fn run_job(&self, job_id: &str, force: bool) -> bool {
        let mut store = self.load_store();
        for job in store.jobs.iter_mut() {
            if job.id == job_id {
                if !force && !job.enabled {
                    return false;
                }
                self.execute_job(job).await;
                self.save_store(&store);
                self.arm_timer();
                return true;
            }
        }
        false
    }

    pub fn status(&self) -> Value {
        let store = self.load_store();
        let enabled = self.running.lock().map(|v| *v).unwrap_or(false);
        serde_json::json!({
            "enabled": enabled,
            "jobs": store.jobs.len(),
            "next_wake_at_ms": self.get_next_wake_ms(&store),
        })
    }
}
