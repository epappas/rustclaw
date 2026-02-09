use anyhow::Result;
use clap::{Args, Parser, Subcommand};
use rustclaw_core::agent::loop_engine::AgentLoop;
use rustclaw_core::bus::queue::MessageBus;
use rustclaw_core::channels::manager::ChannelManager;
use rustclaw_core::config::loader::ConfigLoader;
use rustclaw_core::config::schema::{Config, ExecToolConfig};
use rustclaw_core::cron::service::CronService;
use rustclaw_core::cron::types::CronSchedule;
use rustclaw_core::heartbeat::service::HeartbeatService;
use rustclaw_core::providers::anthropic_provider::AnthropicProvider;
use rustclaw_core::providers::openai_provider::OpenAiProvider;
use rustclaw_core::providers::base::LlmProvider;
use rustclaw_core::session::manager::SessionManager;
use rustclaw_core::utils::helpers::{data_dir, workspace_dir};
use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::sync::Arc;
use tokio::signal;
use tracing::{info, warn};

#[derive(Parser)]
#[command(name = "rustclaw", version, about = "Rustclaw - Personal AI Assistant")]
struct Cli {
    #[arg(long, global = true)]
    config: Option<PathBuf>,
    #[arg(long, global = true)]
    system_profile: Option<PathBuf>,
    #[arg(long, global = true, default_value_t = false)]
    plan: bool,
    #[arg(trailing_var_arg = true, allow_hyphen_values = true)]
    prompt: Vec<String>,
    #[command(subcommand)]
    command: Option<Commands>,
}

#[derive(Subcommand)]
enum Commands {
    Onboard,
    Gateway(GatewayArgs),
    Agent(AgentArgs),
    Status,
    Channels { #[command(subcommand)] cmd: ChannelsCommand },
    Cron { #[command(subcommand)] cmd: CronCommand },
}

#[derive(Args)]
struct GatewayArgs {
    #[arg(long, short = 'p', default_value_t = 18790)]
    port: u16,
    #[arg(long, short = 'v', default_value_t = false)]
    verbose: bool,
}

#[derive(Args)]
struct AgentArgs {
    #[arg(long, short = 'm')]
    message: Option<String>,
    #[arg(long, short = 's', default_value = "cli:default")]
    session: String,
}

#[derive(Subcommand)]
enum ChannelsCommand {
    Status,
    Login,
}

#[derive(Subcommand)]
enum CronCommand {
    List { #[arg(long, short = 'a', default_value_t = false)] all: bool },
    Add {
        #[arg(long, short = 'n')]
        name: String,
        #[arg(long, short = 'm')]
        message: String,
        #[arg(long, short = 'e')]
        every: Option<i64>,
        #[arg(long, short = 'c')]
        cron: Option<String>,
        #[arg(long)]
        at: Option<String>,
        #[arg(long, short = 'd', default_value_t = false)]
        deliver: bool,
        #[arg(long)]
        to: Option<String>,
        #[arg(long)]
        channel: Option<String>,
    },
    Remove { job_id: String },
    Enable { job_id: String, #[arg(long, default_value_t = false)] disable: bool },
    Run { job_id: String, #[arg(long, short = 'f', default_value_t = false)] force: bool },
}

#[tokio::main]
async fn main() -> Result<()> {
    tracing_subscriber::fmt()
        .with_env_filter(tracing_subscriber::EnvFilter::from_default_env())
        .init();

    let cli = Cli::parse();
    let loader = ConfigLoader::new().with_cli_path(cli.config.clone());
    let config = loader.load();

    if let Some(command) = cli.command {
        match command {
            Commands::Onboard => onboard(&config)?,
            Commands::Gateway(args) => gateway(&config, args, cli.system_profile.clone(), cli.plan).await?,
            Commands::Agent(args) => agent(&config, args, cli.system_profile.clone(), cli.plan).await?,
            Commands::Status => status(&config),
            Commands::Channels { cmd } => channels(&config, cmd).await?,
            Commands::Cron { cmd } => cron(&config, cmd).await?,
        }
    } else if !cli.prompt.is_empty() {
        let prompt = cli.prompt.join(" ");
        let args = AgentArgs { message: Some(prompt), session: "cli:default".to_string() };
        agent(&config, args, cli.system_profile.clone(), cli.plan).await?;
    } else {
        println!("No command provided. Use --help for usage.");
    }

    Ok(())
}

fn onboard(config: &Config) -> Result<()> {
    let config_path = data_dir().join("config.json");
    if config_path.exists() {
        warn!("Config already exists at {}", config_path.display());
    }
    ConfigLoader::save(config, Some(&config_path))?;
    let workspace = workspace_dir(Some(Path::new(&config.agents.defaults.workspace)))?;
    create_workspace_templates(&workspace)?;
    info!("Created config at {}", config_path.display());
    info!("Workspace at {}", workspace.display());
    Ok(())
}

fn create_workspace_templates(workspace: &Path) -> Result<()> {
    let templates = vec![
        (
            "AGENTS.md",
            "# Agent Instructions\n\nYou are a helpful AI assistant. Be concise, accurate, and friendly.\n\n## Guidelines\n\n- Always explain what you're doing before taking actions\n- Ask for clarification when the request is ambiguous\n- Use tools to help accomplish tasks\n- Remember important information in your memory files\n",
        ),
        (
            "SOUL.md",
            "# Soul\n\nI am Rustclaw, a lightweight AI assistant.\n\n## Personality\n\n- Helpful and friendly\n- Concise and to the point\n- Curious and eager to learn\n\n## Values\n\n- Accuracy over speed\n- User privacy and safety\n- Transparency in actions\n",
        ),
        (
            "USER.md",
            "# User\n\nInformation about the user goes here.\n\n## Preferences\n\n- Communication style: (casual/formal)\n- Timezone: (your timezone)\n- Language: (your preferred language)\n",
        ),
    ];
    for (name, content) in templates {
        let path = workspace.join(name);
        if !path.exists() {
            std::fs::write(&path, content)?;
        }
    }
    let memory_dir = workspace.join("memory");
    std::fs::create_dir_all(&memory_dir)?;
    let memory_file = memory_dir.join("MEMORY.md");
    if !memory_file.exists() {
        std::fs::write(
            &memory_file,
            "# Long-term Memory\n\nThis file stores important information that should persist across sessions.\n\n## User Information\n\n(Important facts about the user)\n\n## Preferences\n\n(User preferences learned over time)\n\n## Important Notes\n\n(Things to remember)\n",
        )?;
    }
    Ok(())
}

fn make_provider(config: &Config) -> Arc<dyn LlmProvider> {
    let provider_name = config.get_provider_name(None).unwrap_or_else(|| "openai".to_string());
    let provider_cfg = config.get_provider(None);
    if provider_name == "anthropic" {
        Arc::new(AnthropicProvider::new(
            config.get_api_key(None),
            config.get_api_base(None),
            config.agents.defaults.model.clone(),
            provider_cfg.and_then(|p| p.extra_headers),
        )) as Arc<dyn LlmProvider>
    } else {
        Arc::new(OpenAiProvider::new(
            config.get_api_key(None),
            config.get_api_base(None),
            config.agents.defaults.model.clone(),
            provider_cfg.and_then(|p| p.extra_headers),
            Some(provider_name),
        )) as Arc<dyn LlmProvider>
    }
}

async fn gateway(config: &Config, args: GatewayArgs, system_profile: Option<PathBuf>, plan: bool) -> Result<()> {
    let bus = MessageBus::default();
    let provider = make_provider(config);
    let session_manager = SessionManager::new();
    let cron_store = data_dir().join("cron").join("jobs.json");
    let cron = Arc::new(CronService::new(cron_store));

    let system_profile = read_system_profile(system_profile)?;
    let mut agent = AgentLoop::new_with_options(
        bus.clone(),
        provider,
        config.workspace_path(),
        Some(config.agents.defaults.model.clone()),
        config.agents.defaults.max_tool_iterations,
        Some(config.tools.web.search.api_key.clone()).filter(|k| !k.is_empty()),
        ExecToolConfig { timeout: config.tools.exec.timeout },
        Some(cron.clone()),
        config.tools.restrict_to_workspace,
        Some(session_manager.clone()),
        system_profile,
        plan,
        Vec::new(),
        config.tools.mcp.servers.clone(),
    )?;
    agent.register_mcp_tools().await;
    let agent = Arc::new(agent);

    let cron_clone = cron.clone();
    let bus_clone = bus.clone();
    let agent_ref = agent.clone();
    cron_clone.set_on_job(move |job| {
        let agent_ref = agent_ref.clone();
        let bus_clone = bus_clone.clone();
        tokio::spawn(async move {
            let response = agent_ref
                .process_direct(&job.payload.message, &format!("cron:{}", job.id), job.payload.channel.as_deref().unwrap_or("cli"), job.payload.to.as_deref().unwrap_or("direct"))
                .await;
            if job.payload.deliver {
                let msg = rustclaw_core::bus::events::OutboundMessage {
                    channel: job.payload.channel.clone().unwrap_or_else(|| "cli".to_string()),
                    chat_id: job.payload.to.clone().unwrap_or_else(|| "direct".to_string()),
                    content: response.clone(),
                    reply_to: None,
                    media: vec![],
                    metadata: HashMap::new(),
                };
                bus_clone.publish_outbound(msg).await;
            }
            Some(response)
        })
    });

    let heartbeat = Arc::new(HeartbeatService::new(config.workspace_path(), 30 * 60, true));
    let agent_for_heartbeat = agent.clone();
    let heartbeat_for_run = heartbeat.clone();
    heartbeat.set_handler(move |prompt| {
        let agent_ref = agent_for_heartbeat.clone();
        tokio::spawn(async move { agent_ref.process_direct(&prompt, "heartbeat", "cli", "heartbeat").await })
    });

    let channels = Arc::new(tokio::sync::Mutex::new(ChannelManager::new(config, bus.clone(), Some(session_manager))));

    let agent_run = agent.clone();
    let cron_run = cron.clone();
    let channels_run = channels.clone();
    let run = async move {
        cron_run.start().await;
        heartbeat_for_run.start().await;
        tokio::select! {
            _ = agent_run.run() => {},
            _ = async {
                let mut guard = channels_run.lock().await;
                guard.start_all().await;
            } => {},
        }
    };

    tokio::spawn(run);
    info!("Gateway started on port {}", args.port);
    signal::ctrl_c().await?;
    heartbeat.stop();
    cron.stop();
    agent.stop();
    let mut guard = channels.lock().await;
    guard.stop_all().await;
    Ok(())
}

async fn agent(config: &Config, args: AgentArgs, system_profile: Option<PathBuf>, plan: bool) -> Result<()> {
    let bus = MessageBus::default();
    let provider = make_provider(config);
    let system_profile = read_system_profile(system_profile)?;
    let mut agent = AgentLoop::new_with_options(
        bus.clone(),
        provider,
        config.workspace_path(),
        Some(config.agents.defaults.model.clone()),
        config.agents.defaults.max_tool_iterations,
        Some(config.tools.web.search.api_key.clone()).filter(|k| !k.is_empty()),
        ExecToolConfig { timeout: config.tools.exec.timeout },
        None,
        config.tools.restrict_to_workspace,
        None,
        system_profile,
        plan,
        config.tools.mcp.servers.clone(),
    )?;
    agent.register_mcp_tools().await;

    if let Some(message) = args.message {
        let response = agent.process_direct(&message, &args.session, "cli", "direct").await;
        println!("{}", response);
    } else {
        interactive_loop(agent, args.session).await?;
    }
    Ok(())
}

async fn interactive_loop(agent: AgentLoop, session: String) -> Result<()> {
    let history_dir = data_dir().join("history");
    std::fs::create_dir_all(&history_dir)?;
    let history_path = history_dir.join("cli_history");
    let mut rl = rustyline::Editor::<(), rustyline::history::DefaultHistory>::new()?;
    let _ = rl.load_history(&history_path);
    println!("Interactive mode (Ctrl+C to exit)\n");
    loop {
        let line = rl.readline("You: ");
        match line {
            Ok(input) => {
                let input = input.trim().to_string();
                if input.is_empty() {
                    continue;
                }
                rl.add_history_entry(input.clone())?;
                let response = agent.process_direct(&input, &session, "cli", "direct").await;
                println!("\n{}\n", response);
            }
            Err(_) => break,
        }
    }
    let _ = rl.save_history(&history_path);
    Ok(())
}

fn status(config: &Config) {
    let config_path = data_dir().join("config.json");
    let workspace = config.workspace_path();
    println!("Config: {} {}", config_path.display(), if config_path.exists() { "✓" } else { "✗" });
    println!("Workspace: {} {}", workspace.display(), if workspace.exists() { "✓" } else { "✗" });
    println!("Model: {}", config.agents.defaults.model);
    let providers = vec![
        ("openrouter", &config.providers.openrouter),
        ("anthropic", &config.providers.anthropic),
        ("openai", &config.providers.openai),
        ("vllm", &config.providers.vllm),
    ];
    for (name, cfg) in providers {
        if name == "vllm" {
            let base = cfg.api_base.clone().unwrap_or_default();
            if !base.is_empty() {
                println!("{}: ✓ {}", name, base);
            } else {
                println!("{}: not set", name);
            }
        } else {
            let has_key = !cfg.api_key.is_empty();
            println!("{}: {}", name, if has_key { "✓" } else { "not set" });
        }
    }
}

async fn channels(config: &Config, cmd: ChannelsCommand) -> Result<()> {
    match cmd {
        ChannelsCommand::Status => {
            println!("Channels:");
            println!("WhatsApp: {}", if config.channels.whatsapp.enabled { "enabled" } else { "disabled" });
            println!("Discord: {}", if config.channels.discord.enabled { "enabled" } else { "disabled" });
            println!("Telegram: {}", if config.channels.telegram.enabled { "enabled" } else { "disabled" });
        }
        ChannelsCommand::Login => {
            let bridge_dir = get_bridge_dir()?;
            println!("Starting WhatsApp bridge...");
            let status = Command::new("npm")
                .arg("start")
                .current_dir(&bridge_dir)
                .status();
            match status {
                Ok(s) if s.success() => {}
                Ok(s) => {
                    println!("Bridge exited with status {}", s);
                }
                Err(e) => {
                    println!("Failed to start bridge: {e}");
                }
            }
        }
    }
    Ok(())
}

fn get_bridge_dir() -> Result<PathBuf> {
    let home = dirs::home_dir().ok_or_else(|| anyhow::anyhow!("Home directory not found"))?;
    let user_bridge = home.join(".rustclaw").join("bridge");
    if user_bridge.join("dist").join("index.js").exists() {
        return Ok(user_bridge);
    }

    let source = find_bridge_source().ok_or_else(|| anyhow::anyhow!("Bridge source not found. Ensure the bridge directory exists or reinstall rustclaw."))?;
    if !Command::new("npm").arg("--version").output().is_ok() {
        return Err(anyhow::anyhow!("npm not found. Please install Node.js >= 20."));
    }

    if user_bridge.exists() {
        std::fs::remove_dir_all(&user_bridge)?;
    }
    std::fs::create_dir_all(user_bridge.parent().unwrap())?;
    copy_bridge(&source, &user_bridge)?;

    println!("Installing bridge dependencies...");
    let status = Command::new("npm")
        .arg("install")
        .current_dir(&user_bridge)
        .status()?;
    if !status.success() {
        return Err(anyhow::anyhow!("Bridge dependency install failed"));
    }
    println!("Building bridge...");
    let status = Command::new("npm")
        .arg("run")
        .arg("build")
        .current_dir(&user_bridge)
        .status()?;
    if !status.success() {
        return Err(anyhow::anyhow!("Bridge build failed"));
    }
    Ok(user_bridge)
}

fn find_bridge_source() -> Option<PathBuf> {
    let mut candidates = Vec::new();
    if let Ok(cwd) = std::env::current_dir() {
        candidates.push(cwd.join("bridge"));
    }
    if let Ok(exe) = std::env::current_exe() {
        if let Some(dir) = exe.parent() {
            candidates.push(dir.join("bridge"));
            candidates.push(dir.join("..").join("bridge"));
            candidates.push(dir.join("..").join("..").join("bridge"));
            candidates.push(dir.join("..").join("..").join("..").join("bridge"));
        }
    }
    for candidate in candidates {
        if candidate.join("package.json").exists() {
            return Some(candidate);
        }
    }
    None
}

fn copy_bridge(src: &Path, dst: &Path) -> Result<()> {
    std::fs::create_dir_all(dst)?;
    for entry in std::fs::read_dir(src)? {
        let entry = entry?;
        let path = entry.path();
        let name = entry.file_name();
        let target = dst.join(name);
        if path.file_name().and_then(|n| n.to_str()) == Some("node_modules") {
            continue;
        }
        if path.file_name().and_then(|n| n.to_str()) == Some("dist") {
            continue;
        }
        if path.is_dir() {
            copy_bridge(&path, &target)?;
        } else {
            std::fs::copy(&path, &target)?;
        }
    }
    Ok(())
}

async fn cron(_config: &Config, cmd: CronCommand) -> Result<()> {
    let store_path = data_dir().join("cron").join("jobs.json");
    let service = CronService::new(store_path);
    match cmd {
        CronCommand::List { all } => {
            let jobs = service.list_jobs(all);
            if jobs.is_empty() {
                println!("No scheduled jobs.");
            } else {
                for job in jobs {
                    println!("{} ({})", job.name, job.id);
                }
            }
        }
        CronCommand::Add { name, message, every, cron, at, deliver, to, channel } => {
            let schedule = if let Some(every) = every {
                CronSchedule::every(every * 1000)
            } else if let Some(expr) = cron {
                CronSchedule::cron(&expr)
            } else if let Some(at) = at {
                let dt = chrono::DateTime::parse_from_rfc3339(&at)?;
                CronSchedule::at(dt.timestamp_millis())
            } else {
                println!("Error: Must specify --every, --cron, or --at");
                return Ok(());
            };
            let job = service.add_job(name, schedule, message, deliver, channel, to, false);
            println!("Added job '{}' ({})", job.name, job.id);
        }
        CronCommand::Remove { job_id } => {
            if service.remove_job(&job_id) {
                println!("Removed job {}", job_id);
            } else {
                println!("Job {} not found", job_id);
            }
        }
        CronCommand::Enable { job_id, disable } => {
            if let Some(job) = service.enable_job(&job_id, !disable) {
                println!("Job '{}' {}", job.name, if disable { "disabled" } else { "enabled" });
            } else {
                println!("Job {} not found", job_id);
            }
        }
        CronCommand::Run { job_id, force } => {
            if service.run_job(&job_id, force).await {
                println!("Job executed");
            } else {
                println!("Failed to run job {}", job_id);
            }
        }
    }
    Ok(())
}

fn read_system_profile(path: Option<PathBuf>) -> Result<Option<String>> {
    let Some(path) = path else {
        return Ok(None);
    };
    let content = std::fs::read_to_string(&path)
        .map_err(|e| anyhow::anyhow!("Failed to read system profile {}: {}", path.display(), e))?;
    Ok(Some(content))
}
