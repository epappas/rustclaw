use rustclaw_core::cron::service::CronService;
use rustclaw_core::cron::types::CronSchedule;
use std::time::Duration;

#[tokio::test]
async fn cron_add_sets_next_run() {
    let temp = tempfile::tempdir().unwrap();
    let store = temp.path().join("jobs.json");
    let service = CronService::new(store);
    let job = service.add_job(
        "test".to_string(),
        CronSchedule::every(1000),
        "ping".to_string(),
        false,
        None,
        None,
        false,
    );
    assert!(job.state.next_run_at_ms.is_some());

    service.start().await;
    tokio::time::sleep(Duration::from_millis(10)).await;
    let jobs = service.list_jobs(true);
    assert!(!jobs.is_empty());
}
