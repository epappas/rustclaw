use rustclaw_core::config::loader::ConfigLoader;
use std::fs;

#[test]
fn config_precedence_cli_over_env_over_local_over_home() {
    let temp = tempfile::tempdir().unwrap();
    let home = temp.path().join("home");
    let cwd = temp.path().join("cwd");
    fs::create_dir_all(&home).unwrap();
    fs::create_dir_all(&cwd).unwrap();
    std::env::set_var("HOME", &home);
    std::env::set_current_dir(&cwd).unwrap();

    let home_cfg_dir = home.join(".rustclaw");
    fs::create_dir_all(&home_cfg_dir).unwrap();
    fs::write(home_cfg_dir.join("config.json"), r#"{"agents":{"defaults":{"model":"home"}}}"#).unwrap();

    let local_cfg_dir = cwd.join(".rustclaw");
    fs::create_dir_all(&local_cfg_dir).unwrap();
    fs::write(local_cfg_dir.join("config.json"), r#"{"agents":{"defaults":{"model":"local"}}}"#).unwrap();

    std::env::set_var("RUSTCLAW_AGENTS__DEFAULTS__MODEL", "env");

    let cli_cfg = temp.path().join("cli.json");
    fs::write(&cli_cfg, r#"{"agents":{"defaults":{"model":"cli"}}}"#).unwrap();

    let loader = ConfigLoader::new().with_cli_path(Some(cli_cfg));
    let cfg = loader.load();

    assert_eq!(cfg.agents.defaults.model, "cli");
}
