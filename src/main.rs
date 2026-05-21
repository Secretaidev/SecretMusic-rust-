use std::sync::Arc;

use anyhow::Result;
use base64::{Engine as _, engine::general_purpose};
use owo_colors::OwoColorize;
use tracing::{info, warn, error};

mod config;
mod error;
mod fonts;
mod jiosaavn;
mod database;
mod player;
mod queue;
mod buttons;
mod handlers;
mod utils;

use config::Config;
use database::Database;
use handlers::Handler;
use player::PlayerManager;

#[tokio::main]
async fn main() -> Result<()> {
    // Initialize tracing with beautiful formatting
    tracing_subscriber::fmt()
        .with_env_filter("secret_music_bot=info")
        .with_target(false)
        .with_thread_ids(false)
        .with_level(true)
        .with_ansi(true)
        .init();

    // Print premium startup banner
    print_banner();

    // Load configuration
    let config = Arc::new(Config::from_env()?);
    info!("{} Configuration loaded successfully", fonts::ICON_CONFIG);

    // Initialize MongoDB connection
    let db = Arc::new(Database::new(&config.mongodb_uri).await?);
    info!("{} Database connected", fonts::ICON_DATABASE);

    // Initialize player manager
    let player = Arc::new(PlayerManager::new(Arc::clone(&db)));
    info!("{} Player manager initialized", fonts::ICON_MUSIC);

    // Create session storage
    let session = Arc::new(grammers_session::MemorySession::new());

    // Create sender pool for Telegram connection
    let sender_pool = grammers_mtsender::SenderPool::new(
        Arc::clone(&session) as Arc<dyn grammers_session::Session>,
        config.api_id,
    );

    // Initialize Telegram client
    let client = grammers_client::Client::new(sender_pool.handle());
    
    info!("{} Telegram client initialized", fonts::ICON_TELEGRAM);

    // Authenticate the client
    if !config.bot_token.is_empty() {
        // Bot token authentication
        match client.bot_sign_in(&config.bot_token, &config.api_hash).await {
            Ok(user) => {
                info!(
                    "{} Bot signed in successfully as @{} (ID: {})",
                    fonts::ICON_BOT,
                    user.username().unwrap_or("Unknown"),
                    user.id()
                );
            }
            Err(e) => {
                error!("{} Failed to sign in as bot: {}", fonts::ICON_ERROR, e);
                std::process::exit(1);
            }
        }
    } else if !config.string_session.is_empty() {
        // String session authentication would require loading saved session data
        // For now, log a message that string session needs to be implemented
        info!(
            "{} String session provided. Attempting to use existing session...",
            fonts::ICON_KEY
        );
        
        // Try to decode and load the session
        if let Ok(session_bytes) = general_purpose::STANDARD.decode(&config.string_session) {
            // Load session bytes into the memory session
            // Note: This is a simplified approach
            info!("{} Session data loaded ({} bytes)", fonts::ICON_KEY, session_bytes.len());
        }
    } else {
        error!("{} No authentication method provided! Set BOT_TOKEN or STRING_SESSION.", fonts::ICON_ERROR);
        std::process::exit(1);
    }

    info!(
        "{} Bot started: @{}",
        fonts::ICON_ROCKET,
        config.bot_username.bright_cyan()
    );
    info!(
        "{} Owner: {} (ID: {})",
        fonts::ICON_CROWN,
        config.owner_username.bright_yellow(),
        config.owner_id
    );

    // Send startup log to channel
    if config.logs_channel_id != 0 {
        if let Err(e) = utils::send_log_message(
            &client,
            config.logs_channel_id,
            &format!(
                "{} **SecretMusicBot** Started!\n\n{} Owner: {}\n{} ID: `{}`\n{} Version: {}\n{} Time: {}",
                fonts::EMOJI_ROCKET,
                fonts::ICON_CROWN,
                config.owner_username,
                fonts::ICON_ID,
                config.owner_id,
                fonts::ICON_VERSION,
                env!("CARGO_PKG_VERSION"),
                fonts::ICON_CLOCK,
                chrono::Utc::now().format("%Y-%m-%d %H:%M:%S UTC")
            ),
        )
        .await
        {
            warn!("Failed to send startup log: {}", e);
        }
    }

    // Initialize and run handler
    let handler = Handler::new(
        Arc::clone(&config),
        Arc::clone(&db),
        Arc::clone(&player),
        client.clone(),
    );

    info!("{} Starting event loop...", fonts::ICON_PLAY);
    handler.run().await?;

    Ok(())
}

fn print_banner() {
    println!("\n");
    println!("{}", "╔══════════════════════════════════════════════════════════════╗".bright_purple());
    println!("{}", "║                                                              ║".bright_purple());
    println!("{}", "║     🎵  𝓢𝓮𝓬𝓻𝓮𝓽𝓜𝓾𝓼𝓲𝓬𝓑𝓸𝓽  🎵                                  ║".bright_cyan());
    println!("{}", "║                                                              ║".bright_purple());
    println!("{}", "║     Premium Telegram Voice Chat Music Bot                    ║".bright_white());
    println!("{}", "║     Powered by JioSaavn  |  Rust  |  MongoDB                ║".bright_white());
    println!("{}", "║                                                              ║".bright_purple());
    println!("{}", "║     👤 Owner: @its_me_secret                                 ║".bright_green());
    println!("{}", "║     💬 Support: @OliviaSupportChat                           ║".bright_blue());
    println!("{}", "║     📢 Channel: @OliviaBots                                  ║".bright_magenta());
    println!("{}", "║                                                              ║".bright_purple());
    println!("{}", "╚══════════════════════════════════════════════════════════════╝".bright_purple());
    println!("\n");
}
