use rustclaw_core::agent::tools::filesystem::ReadFileTool;
use rustclaw_core::agent::tools::registry::ToolRegistry;
use serde_json::json;
use std::fs;

#[tokio::test]
async fn read_file_tool_respects_allowed_dir() {
    let temp = tempfile::tempdir().unwrap();
    let allowed = temp.path().join("allowed");
    fs::create_dir_all(&allowed).unwrap();
    let file = allowed.join("note.txt");
    fs::write(&file, "hello").unwrap();

    let mut registry = ToolRegistry::new();
    registry.register(ReadFileTool::new(Some(allowed.clone())));

    let ok = registry
        .execute("read_file", json!({"path": file.display().to_string()}))
        .await;
    assert_eq!(ok, "hello");

    let outside = temp.path().join("outside.txt");
    fs::write(&outside, "nope").unwrap();
    let err = registry
        .execute("read_file", json!({"path": outside.display().to_string()}))
        .await;
    assert!(err.contains("outside allowed directory"));
}
