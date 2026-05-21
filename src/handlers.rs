//! Telegram Update Handlers
//! 
//! Processes all incoming messages and callback queries.
//! All interactions are button-based for premium feel.

use std::sync::Arc;

use grammers_client::{
    Client, 
    message::{InputMessage, ReplyMarkup},
};
use grammers_client::update::{Update, CallbackQuery};
use grammers_client::types::Message;
use tracing::{info, warn, debug, error};

use crate::{
    config::Config,
    database::Database,
    player::{PlayerManager, PlayState},
    buttons,
    fonts,
};

/// Main update handler
pub struct Handler {
    config: Arc<Config>,
    db: Arc<Database>,
    player: Arc<PlayerManager>,
    client: Client,
}

impl Handler {
    /// Create new handler
    pub fn new(
        config: Arc<Config>,
        db: Arc<Database>,
        player: Arc<PlayerManager>,
        client: Client,
    ) -> Self {
        Self { config, db, player, client }
    }

    /// Main event loop
    pub async fn run(&self) -> Result<(), crate::error::BotError> {
        info!("{} Handler started, waiting for updates...", fonts::ICON_ROCKET);

        loop {
            // Stream updates from Telegram
            let mut updates = self.client.stream_updates();
            
            while let Some(update_result) = updates.next().await {
                match update_result {
                    Ok(update) => {
                        if let Err(e) = self.handle_update(update).await {
                            warn!("Error handling update: {}", e);
                        }
                    }
                    Err(e) => {
                        error!("Failed to get update: {}", e);
                        tokio::time::sleep(std::time::Duration::from_secs(5)).await;
                    }
                }
            }
            
            // If stream ends, reconnect
            warn!("Update stream ended, reconnecting...");
            tokio::time::sleep(std::time::Duration::from_secs(5)).await;
        }
    }

    /// Handle a single update
    async fn handle_update(&self, update: Update) -> Result<(), crate::error::BotError> {
        match update {
            Update::NewMessage(message) => {
                self.handle_message(message).await?;
            }
            Update::CallbackQuery(query) => {
                self.handle_callback(query).await?;
            }
            _ => {
                // Ignore other update types
            }
        }
        
        Ok(())
    }

    /// Handle incoming message
    async fn handle_message(&self, message: Message) -> Result<(), crate::error::BotError> {
        let chat_id = message.chat().id();
        let user_id = message.sender().map(|s| s.id()).unwrap_or(0);
        let text = message.text().unwrap_or("").to_string();
        
        debug!("Message from {} in {}: {}", user_id, chat_id, text);

        // Handle commands
        if text.starts_with('/') {
            self.handle_command(&message, &text, chat_id, user_id).await?;
        } else {
            // Treat as search query
            self.handle_search(&message, &text, chat_id).await?;
        }

        Ok(())
    }

    /// Handle commands
    async fn handle_command(
        &self,
        _message: &Message,
        text: &str,
        chat_id: i64,
        user_id: i64,
    ) -> Result<(), crate::error::BotError> {
        let parts: Vec<&str> = text.split_whitespace().collect();
        let command = parts[0].to_lowercase();
        let args = parts[1..].join(" ");

        match command.as_str() {
            "/start" | "/menu" | "/help" => {
                self.send_welcome(chat_id).await?;
            }
            "/play" | "/p" => {
                if args.is_empty() {
                    self.send_message(chat_id, &format!(
                        "{} Please provide a song name or URL!\n\nExample: `/play Tum Hi Ho`",
                        fonts::ICON_WARNING
                    )).await?;
                } else {
                    self.handle_play_command(&args, chat_id, user_id).await?;
                }
            }
            "/search" | "/s" | "/find" => {
                if args.is_empty() {
                    self.send_message(chat_id, &format!(
                        "{} Please provide a search query!\n\nExample: `/search Bollywood hits`",
                        fonts::ICON_WARNING
                    )).await?;
                } else {
                    self.perform_search(&args, chat_id, 1).await?;
                }
            }
            "/skip" | "/next" => {
                self.handle_skip(chat_id).await?;
            }
            "/stop" => {
                self.handle_stop(chat_id).await?;
            }
            "/pause" => {
                self.handle_pause(chat_id).await?;
            }
            "/resume" => {
                self.handle_resume(chat_id).await?;
            }
            "/queue" | "/q" | "/playlist" => {
                self.show_queue(chat_id, 1).await?;
            }
            "/nowplaying" | "/np" | "/current" => {
                self.show_now_playing(chat_id).await?;
            }
            "/volume" | "/vol" => {
                if let Ok(vol) = args.parse::<f32>() {
                    self.handle_volume(chat_id, vol / 100.0).await?;
                } else {
                    self.send_message(chat_id, &format!(
                        "{} Usage: `/volume <0-200>`",
                        fonts::ICON_INFO
                    )).await?;
                }
            }
            "/shuffle" => {
                self.handle_shuffle(chat_id).await?;
            }
            "/lyrics" => {
                if args.is_empty() {
                    self.send_message(chat_id, &format!(
                        "{} Usage: `/lyrics <song name>`",
                        fonts::ICON_INFO
                    )).await?;
                } else {
                    self.handle_lyrics(&args, chat_id).await?;
                }
            }
            "/stats" | "/statistics" => {
                self.show_stats(chat_id).await?;
            }
            "/settings" | "/setting" => {
                self.show_settings(chat_id).await?;
            }
            "/trending" | "/trend" | "/top" => {
                self.show_trending(chat_id).await?;
            }
            "/admin" | "/owner" => {
                if self.config.is_owner(user_id) {
                    self.show_admin_panel(chat_id).await?;
                } else {
                    self.send_message(chat_id, &format!(
                        "{} You are not authorized to use this command!",
                        fonts::ICON_CROSS
                    )).await?;
                }
            }
            _ => {
                // Unknown command - treat as search
                self.handle_search_text(&text, chat_id).await?;
            }
        }

        Ok(())
    }

    /// Handle callback queries (button clicks)
    async fn handle_callback(&self, query: CallbackQuery) -> Result<(), crate::error::BotError> {
        let data = query.data();
        let data_str = String::from_utf8_lossy(data);
        let user_id = query.sender().map(|s| s.id()).unwrap_or(0);
        
        debug!("Callback query from {}: {:?}", user_id, data_str);

        let chat_id = query.peer_id().map(|p| p as i64).unwrap_or(0);

        // Answer the callback to remove loading state
        let _ = query.answer().await;

        match data_str.as_ref() {
            "menu" | "start" => {
                self.send_welcome(chat_id).await?;
            }
            "search" => {
                self.ask_for_search(chat_id).await?;
            }
            "player" | "now_playing" => {
                self.show_player(chat_id).await?;
            }
            "pause" => {
                self.handle_pause_callback(chat_id).await?;
            }
            "resume" => {
                self.handle_resume_callback(chat_id).await?;
            }
            "skip" | "next" => {
                self.handle_skip_callback(chat_id).await?;
            }
            "prev" | "previous" | "back" => {
                self.handle_back_callback(chat_id).await?;
            }
            "stop" => {
                self.handle_stop_callback(chat_id).await?;
            }
            "queue" => {
                self.show_queue_page(chat_id, 1).await?;
            }
            "shuffle" => {
                self.handle_shuffle_callback(chat_id).await?;
            }
            "repeat" | "loop" => {
                self.show_loop_selector(chat_id).await?;
            }
            "settings" => {
                self.show_settings_page(chat_id).await?;
            }
            "stats" => {
                self.show_stats_page(chat_id).await?;
            }
            "help" => {
                self.show_help_page(chat_id).await?;
            }
            "trending" => {
                self.show_trending_page(chat_id).await?;
            }
            "favorite" | "fav" => {
                self.handle_favorite(user_id, chat_id).await?;
            }
            "lyrics" => {
                self.show_lyrics_current(chat_id).await?;
            }
            "clear_queue" => {
                self.handle_clear_queue(chat_id).await?;
            }
            "vol_up" => {
                self.handle_vol_up(chat_id).await?;
            }
            "vol_down" => {
                self.handle_vol_down(chat_id).await?;
            }
            "mute" => {
                self.handle_mute(chat_id).await?;
            }
            "support" => {
                self.send_support_info(chat_id).await?;
            }
            "channel" => {
                self.send_channel_info(chat_id).await?;
            }
            "noop" => {
                // Do nothing - visual button
            }
            _ if data_str.starts_with("play:") => {
                let song_id = &data_str[5..];
                self.callback_play(chat_id, song_id, user_id).await?;
            }
            _ if data_str.starts_with("queue:") => {
                let song_id = &data_str[6..];
                self.callback_queue(chat_id, song_id).await?;
            }
            _ if data_str.starts_with("search_page:") => {
                let parts: Vec<&str> = data_str[12..].split(':').collect();
                if parts.len() == 2 {
                    if let Ok(page) = parts[1].parse::<usize>() {
                        self.show_search_results_page(chat_id, parts[0], page).await?;
                    }
                }
            }
            _ if data_str.starts_with("queue_page:") => {
                if let Ok(page) = data_str[11..].parse::<usize>() {
                    self.show_queue_page(chat_id, page).await?;
                }
            }
            _ if data_str.starts_with("trending:") => {
                let song_type = &data_str[9..];
                self.show_trending_results(chat_id, song_type).await?;
            }
            _ if data_str.starts_with("loop:") => {
                let mode = &data_str[5..];
                self.set_loop_mode(chat_id, mode).await?;
            }
            _ if data_str.starts_with("vol:") => {
                if let Ok(vol) = data_str[4..].parse::<u8>() {
                    self.handle_volume_callback(chat_id, vol).await?;
                }
            }
            _ if data_str.starts_with("fav:") => {
                let song_id = &data_str[4..];
                self.callback_favorite(user_id, song_id).await?;
            }
            _ if data_str.starts_with("lyrics:") => {
                let song_id = &data_str[7..];
                self.show_song_lyrics(chat_id, song_id).await?;
            }
            _ if data_str.starts_with("confirm:") => {
                let action = &data_str[8..];
                self.handle_confirm(chat_id, action).await?;
            }
            _ => {
                warn!("Unknown callback: {:?}", data_str);
            }
        }

        Ok(())
    }

    // ═══════════════════════════════════════════
    // MESSAGE HANDLERS
    // ═══════════════════════════════════════════

    /// Send welcome message with menu
    async fn send_welcome(&self, chat_id: i64) -> Result<(), crate::error::BotError> {
        let text = format!(
            "{}\n\n{}\n\n{}\n{}\n{}\n{}\n{}\n{}\n\n{}",
            fonts::welcome_text(),
            fonts::stylish_italic("Your premium music companion in Telegram voice chats!"),
            fonts::section("FEATURES"),
            format!("{} Voice Chat Music Playback", fonts::ICON_MUSIC),
            format!("{} JioSaavn Integration (No Cookies)", fonts::ICON_ROCKET),
            format!("{} Beautiful Button Controls", fonts::ICON_SPARKLES),
            format!("{} Queue & Playlist Management", fonts::ICON_QUEUE),
            format!("{} Trending & Search", fonts::ICON_FIRE),
            fonts::divider()
        );

        self.send_message_with_markup(chat_id, &text, buttons::main_menu()).await?;
        Ok(())
    }

    /// Handle play command
    async fn handle_play_command(
        &self,
        query: &str,
        chat_id: i64,
        user_id: i64,
    ) -> Result<(), crate::error::BotError> {
        // Search for the song
        let results = self.player.search(query, 5).await?;
        
        if results.is_empty() {
            self.send_message(chat_id, &format!(
                "{} No results found for: *{}*\n\nTry a different search term.",
                fonts::ICON_CROSS,
                query
            )).await?;
            return Ok(());
        }

        // Play the first result
        let song = results[0].clone();
        let now_playing = self.player.play(chat_id, song.clone()).await?;
        
        self.send_message_with_markup(chat_id, &now_playing, buttons::player_controls()).await?;

        // Add remaining to queue
        for s in results.into_iter().skip(1) {
            let _ = self.player.queue_song(chat_id, s).await;
        }

        // Update user stats
        let _ = self.db.increment_plays(user_id).await;

        Ok(())
    }

    /// Handle search (treat text as search query)
    async fn handle_search_text(
        &self,
        query: &str,
        chat_id: i64,
    ) -> Result<(), crate::error::BotError> {
        self.perform_search(query, chat_id, 1).await
    }

    /// Perform search and show results
    async fn perform_search(
        &self,
        query: &str,
        chat_id: i64,
        page: usize,
    ) -> Result<(), crate::error::BotError> {
        let offset = (page - 1) * 5;
        let results = self.player.search(query, 10).await?;
        
        if results.is_empty() {
            self.send_message(chat_id, &format!(
                "{} No results found for: *{}*",
                fonts::ICON_CROSS,
                query
            )).await?;
            return Ok(());
        }

        let mut formatted_results: Vec<(String, String, String)> = Vec::new();
        for song in results.iter().skip(offset).take(5) {
            formatted_results.push((
                song.id.clone(),
                song.title.clone(),
                song.artist.clone().unwrap_or_else(|| "Unknown".to_string()),
            ));
        }

        let text = format!(
            "{} {} results for: *{}*\n\nClick on any song to play!",
            fonts::ICON_SEARCH,
            fonts::stylish_bold("Search"),
            query
        );

        self.send_message_with_markup(chat_id, &text, buttons::search_results(&formatted_results, page, query)).await?;
        Ok(())
    }

    /// Handle skip
    async fn handle_skip(&self, chat_id: i64) -> Result<(), crate::error::BotError> {
        match self.player.skip(chat_id).await? {
            Some(text) => {
                self.send_message_with_markup(chat_id, &text, buttons::player_controls()).await?;
            }
            None => {
                self.send_message(chat_id, &format!(
                    "{} Queue is empty!\n\nUse /search to find songs.",
                    fonts::ICON_INFO
                )).await?;
            }
        }
        Ok(())
    }

    /// Handle stop
    async fn handle_stop(&self, chat_id: i64) -> Result<(), crate::error::BotError> {
        self.player.stop(chat_id).await?;
        self.send_message(chat_id, &format!(
            "{} Playback stopped and queue cleared!",
            fonts::ICON_STOP
        )).await?;
        Ok(())
    }

    /// Handle pause
    async fn handle_pause(&self, chat_id: i64) -> Result<(), crate::error::BotError> {
        match self.player.pause(chat_id).await? {
            true => {
                self.send_message_with_markup(
                    chat_id,
                    &format!("{} Paused!", fonts::ICON_PAUSE),
                    buttons::paused_controls()
                ).await?;
            }
            false => {
                self.send_message(chat_id, &format!(
                    "{} Nothing is playing!",
                    fonts::ICON_WARNING
                )).await?;
            }
        }
        Ok(())
    }

    /// Handle resume
    async fn handle_resume(&self, chat_id: i64) -> Result<(), crate::error::BotError> {
        match self.player.resume(chat_id).await? {
            true => {
                self.send_message_with_markup(
                    chat_id,
                    &format!("{} Resumed!", fonts::ICON_PLAY),
                    buttons::player_controls()
                ).await?;
            }
            false => {
                self.send_message(chat_id, &format!(
                    "{} Nothing is paused!",
                    fonts::ICON_WARNING
                )).await?;
            }
        }
        Ok(())
    }

    /// Show queue
    async fn show_queue(&self, chat_id: i64, page: usize) -> Result<(), crate::error::BotError> {
        match self.player.get_queue(chat_id, page).await {
            Some(text) => {
                let total_pages = 1;
                self.send_message_with_markup(chat_id, &text, buttons::queue_display(page, total_pages)).await?;
            }
            None => {
                self.send_message(chat_id, &format!(
                    "{} Queue is empty!\n\nUse /search or /play to add songs.",
                    fonts::ICON_QUEUE
                )).await?;
            }
        }
        Ok(())
    }

    /// Show now playing
    async fn show_now_playing(&self, chat_id: i64) -> Result<(), crate::error::BotError> {
        match self.player.now_playing(chat_id).await {
            Some(text) => {
                self.send_message_with_markup(chat_id, &text, buttons::player_controls()).await?;
            }
            None => {
                self.send_message(chat_id, &format!(
                    "{} Nothing is playing right now!",
                    fonts::ICON_MUSIC
                )).await?;
            }
        }
        Ok(())
    }

    /// Handle volume
    async fn handle_volume(&self, chat_id: i64, vol: f32) -> Result<(), crate::error::BotError> {
        let new_vol = self.player.set_volume(chat_id, vol).await?;
        self.send_message(chat_id, &format!(
            "{} Volume set to: *{:.0}%*",
            fonts::ICON_VOLUME_UP,
            new_vol * 100.0
        )).await?;
        Ok(())
    }

    /// Handle shuffle
    async fn handle_shuffle(&self, chat_id: i64) -> Result<(), crate::error::BotError> {
        self.player.shuffle(chat_id).await?;
        self.send_message(chat_id, &format!(
            "{} Queue shuffled!",
            fonts::ICON_SHUFFLE
        )).await?;
        Ok(())
    }

    /// Handle lyrics command
    async fn handle_lyrics(
        &self,
        query: &str,
        chat_id: i64,
    ) -> Result<(), crate::error::BotError> {
        self.send_message(chat_id, &format!(
            "{} Searching lyrics for: *{}*...",
            fonts::ICON_SEARCH,
            query
        )).await?;
        
        let results = self.player.search(query, 1).await?;
        if let Some(song) = results.first() {
            if let Ok(lyrics) = self.player.jiosaavn().get_lyrics(&song.id).await {
                let text = format!(
                    "{} {}\n{} {}\n\n{}",
                    fonts::ICON_MICROPHONE,
                    fonts::stylish_bold("Lyrics"),
                    fonts::ICON_MUSIC,
                    fonts::stylish_italic(&song.title),
                    lyrics
                );
                self.send_message(chat_id, &text).await?;
            } else {
                self.send_message(chat_id, &format!(
                    "{} Lyrics not available for this song.",
                    fonts::ICON_CROSS
                )).await?;
            }
        } else {
            self.send_message(chat_id, &format!(
                "{} Song not found!",
                fonts::ICON_CROSS
            )).await?;
        }
        
        Ok(())
    }

    /// Show stats
    async fn show_stats(&self, chat_id: i64) -> Result<(), crate::error::BotError> {
        let stats = self.db.get_bot_stats().await?;
        let active_chats = self.player.active_player_count().await;
        
        let text = format!(
            "{} {}\n\n{} *Total Plays:* `{}`\n{} *Active Chats:* `{}`\n{} *Total Users:* `{}`\n{} *Version:* `{}`\n\n{}",
            fonts::ICON_CHART,
            fonts::stylish_script("Statistics"),
            fonts::ICON_MUSIC,
            stats.total_plays,
            fonts::ICON_GROUP,
            active_chats,
            fonts::ICON_USER,
            stats.total_users,
            fonts::ICON_VERSION,
            env!("CARGO_PKG_VERSION"),
            fonts::divider()
        );
        
        self.send_message_with_markup(chat_id, &text, buttons::stats_buttons()).await?;
        Ok(())
    }

    /// Show settings
    async fn show_settings(&self, chat_id: i64) -> Result<(), crate::error::BotError> {
        let text = format!(
            "{} {}\n\n{} Customize your music experience!",
            fonts::ICON_SETTINGS,
            fonts::stylish_script("Settings"),
            fonts::ICON_SPARKLES
        );
        
        self.send_message_with_markup(chat_id, &text, buttons::settings_menu()).await?;
        Ok(())
    }

    /// Show trending categories
    async fn show_trending(&self, chat_id: i64) -> Result<(), crate::error::BotError> {
        let text = format!(
            "{} {}\n\n{} Discover trending music!",
            fonts::ICON_FIRE,
            fonts::stylish_script("Trending"),
            fonts::ICON_GLOW
        );
        
        self.send_message_with_markup(chat_id, &text, buttons::trending_categories()).await?;
        Ok(())
    }

    /// Show admin panel
    async fn show_admin_panel(&self, chat_id: i64) -> Result<(), crate::error::BotError> {
        let text = format!(
            "{} {}\n\n{} Owner Panel\n{} ID: `{}`",
            fonts::ICON_CROWN,
            fonts::stylish_script("Admin Panel"),
            fonts::ICON_USER,
            fonts::ICON_ID,
            self.config.owner_id
        );
        
        self.send_message_with_markup(chat_id, &text, buttons::admin_panel()).await?;
        Ok(())
    }

    // ═══════════════════════════════════════════
    // CALLBACK HANDLERS
    // ═══════════════════════════════════════════

    /// Ask user for search query
    async fn ask_for_search(&self, chat_id: i64) -> Result<(), crate::error::BotError> {
        let text = format!(
            "{} {}\n\nType your search query below or use:\n`/search <query>`",
            fonts::ICON_SEARCH,
            fonts::stylish_bold("Search Music")
        );
        
        self.send_message_with_markup(chat_id, &text, buttons::back_button("menu")).await?;
        Ok(())
    }

    /// Show player view
    async fn show_player(&self, chat_id: i64) -> Result<(), crate::error::BotError> {
        match self.player.now_playing(chat_id).await {
            Some(text) => {
                self.send_message_with_markup(chat_id, &text, buttons::player_controls()).await?;
            }
            None => {
                self.send_message(chat_id, &format!("{} Nothing is playing!", fonts::ICON_MUSIC)).await?;
            }
        }
        Ok(())
    }

    /// Handle pause callback
    async fn handle_pause_callback(&self, chat_id: i64) -> Result<(), crate::error::BotError> {
        match self.player.pause(chat_id).await? {
            true => {
                if let Some(text) = self.player.now_playing(chat_id).await {
                    self.send_message_with_markup(chat_id, &text, buttons::paused_controls()).await?;
                }
            }
            false => {}
        }
        Ok(())
    }

    /// Handle resume callback
    async fn handle_resume_callback(&self, chat_id: i64) -> Result<(), crate::error::BotError> {
        match self.player.resume(chat_id).await? {
            true => {
                if let Some(text) = self.player.now_playing(chat_id).await {
                    self.send_message_with_markup(chat_id, &text, buttons::player_controls()).await?;
                }
            }
            false => {}
        }
        Ok(())
    }

    /// Handle skip callback
    async fn handle_skip_callback(&self, chat_id: i64) -> Result<(), crate::error::BotError> {
        match self.player.skip(chat_id).await? {
            Some(text) => {
                self.send_message_with_markup(chat_id, &text, buttons::player_controls()).await?;
            }
            None => {
                self.send_message(chat_id, &format!("{} Queue is empty!", fonts::ICON_INFO)).await?;
            }
        }
        Ok(())
    }

    /// Handle back callback
    async fn handle_back_callback(&self, chat_id: i64) -> Result<(), crate::error::BotError> {
        match self.player.back(chat_id).await? {
            Some(text) => {
                self.send_message_with_markup(chat_id, &text, buttons::player_controls()).await?;
            }
            None => {}
        }
        Ok(())
    }

    /// Handle stop callback
    async fn handle_stop_callback(&self, chat_id: i64) -> Result<(), crate::error::BotError> {
        self.player.stop(chat_id).await?;
        self.send_message(chat_id, &format!("{} Playback stopped!", fonts::ICON_STOP)).await?;
        Ok(())
    }

    /// Show queue page
    async fn show_queue_page(&self, chat_id: i64, page: usize) -> Result<(), crate::error::BotError> {
        match self.player.get_queue(chat_id, page).await {
            Some(text) => {
                self.send_message_with_markup(chat_id, &text, buttons::queue_display(page, 1)).await?;
            }
            None => {
                self.send_message(chat_id, &format!("{} Queue is empty!", fonts::ICON_QUEUE)).await?;
            }
        }
        Ok(())
    }

    /// Handle shuffle callback
    async fn handle_shuffle_callback(&self, chat_id: i64) -> Result<(), crate::error::BotError> {
        self.player.shuffle(chat_id).await?;
        self.send_message(chat_id, &format!("{} Queue shuffled!", fonts::ICON_SHUFFLE)).await?;
        Ok(())
    }

    /// Show loop selector
    async fn show_loop_selector(&self, _chat_id: i64) -> Result<(), crate::error::BotError> {
        let text = format!(
            "{} {}\n\nSelect loop mode:",
            fonts::ICON_REPEAT,
            fonts::stylish_bold("Loop Mode")
        );
        
        self.send_message_with_markup(_chat_id, &text, buttons::loop_mode_selector("none")).await?;
        Ok(())
    }

    /// Show settings page
    async fn show_settings_page(&self, chat_id: i64) -> Result<(), crate::error::BotError> {
        let text = format!(
            "{} {}\n\nCustomize your experience!",
            fonts::ICON_SETTINGS,
            fonts::stylish_script("Settings")
        );
        
        self.send_message_with_markup(chat_id, &text, buttons::settings_menu()).await?;
        Ok(())
    }

    /// Show stats page
    async fn show_stats_page(&self, chat_id: i64) -> Result<(), crate::error::BotError> {
        self.show_stats(chat_id).await
    }

    /// Show help page
    async fn show_help_page(&self, chat_id: i64) -> Result<(), crate::error::BotError> {
        let text = format!(
            "{} {}\n\n{}\n\n*Music Commands:*\n`/play <song>` - Play a song\n`/search <query>` - Search songs\n`/skip` - Skip current\n`/pause` - Pause playback\n`/resume` - Resume playback\n`/stop` - Stop & clear\n`/queue` - Show queue\n`/volume <0-200>` - Set volume\n\n*General:*\n`/stats` - Bot statistics\n`/settings` - Bot settings\n`/trending` - Trending songs\n\n{}",
            fonts::ICON_QUESTION,
            fonts::stylish_script("Help"),
            fonts::stylish_italic("Here's how to use the bot:"),
            fonts::divider()
        );
        
        self.send_message_with_markup(chat_id, &text, buttons::help_menu()).await?;
        Ok(())
    }

    /// Show trending page
    async fn show_trending_page(&self, chat_id: i64) -> Result<(), crate::error::BotError> {
        let text = format!(
            "{} {}\n\nDiscover what's hot right now!",
            fonts::ICON_FIRE,
            fonts::stylish_script("Trending Music")
        );
        
        self.send_message_with_markup(chat_id, &text, buttons::trending_categories()).await?;
        Ok(())
    }

    /// Handle favorite
    async fn handle_favorite(&self, user_id: i64, chat_id: i64) -> Result<(), crate::error::BotError> {
        let player = self.player.get_or_create_player(chat_id).await;
        if let Some(song) = player.current_song().await {
            match self.db.add_favorite(user_id, &song.id).await {
                Ok(true) => {
                    self.send_message(chat_id, &format!(
                        "{} Added to favorites: {}",
                        fonts::ICON_HEART,
                        song.title
                    )).await?;
                }
                Ok(false) => {
                    self.send_message(chat_id, &format!(
                        "{} Already in favorites!",
                        fonts::ICON_HEART
                    )).await?;
                }
                Err(e) => {
                    warn!("Failed to add favorite: {}", e);
                }
            }
        }
        Ok(())
    }

    /// Show lyrics for current song
    async fn show_lyrics_current(&self, chat_id: i64) -> Result<(), crate::error::BotError> {
        let player = self.player.get_or_create_player(chat_id).await;
        
        if let Some(song) = player.current_song().await {
            if let Ok(lyrics) = self.player.jiosaavn().get_lyrics(&song.id).await {
                let text = format!(
                    "{} {}\n{} {}\n\n{}",
                    fonts::ICON_MICROPHONE,
                    fonts::stylish_bold("Lyrics"),
                    fonts::ICON_MUSIC,
                    song.title,
                    lyrics
                );
                self.send_message_with_markup(chat_id, &text, buttons::player_controls()).await?;
            } else {
                self.send_message(chat_id, &format!("{} Lyrics not available.", fonts::ICON_CROSS)).await?;
            }
        }
        
        Ok(())
    }

    /// Handle clear queue
    async fn handle_clear_queue(&self, chat_id: i64) -> Result<(), crate::error::BotError> {
        self.player.clear_queue(chat_id).await?;
        self.send_message(chat_id, &format!("{} Queue cleared!", fonts::ICON_CHECK)).await?;
        Ok(())
    }

    /// Handle volume up
    async fn handle_vol_up(&self, chat_id: i64) -> Result<(), crate::error::BotError> {
        let player = self.player.get_or_create_player(chat_id).await;
        let current = player.get_volume().await;
        let new_vol = ((current + 0.1) * 100.0).min(200.0) / 100.0;
        self.player.set_volume(chat_id, new_vol).await?;
        Ok(())
    }

    /// Handle volume down
    async fn handle_vol_down(&self, chat_id: i64) -> Result<(), crate::error::BotError> {
        let player = self.player.get_or_create_player(chat_id).await;
        let current = player.get_volume().await;
        let new_vol = ((current - 0.1) * 100.0).max(0.0) / 100.0;
        self.player.set_volume(chat_id, new_vol).await?;
        Ok(())
    }

    /// Handle mute
    async fn handle_mute(&self, chat_id: i64) -> Result<(), crate::error::BotError> {
        self.player.set_volume(chat_id, 0.0).await?;
        Ok(())
    }

    /// Send support info
    async fn send_support_info(&self, chat_id: i64) -> Result<(), crate::error::BotError> {
        let text = format!(
            "{} {}\n\n{} Got questions or need help?\n\n{} Join our support group:\n@{}\n\n{} Visit our channel:\n@{}\n\n{} Contact owner:\n@{}\n\n{}",
            fonts::ICON_QUESTION,
            fonts::stylish_script("Support"),
            fonts::ICON_INFO,
            fonts::ICON_GROUP,
            self.config.support_group,
            fonts::ICON_CHANNEL,
            self.config.support_channel,
            fonts::ICON_CROWN,
            self.config.owner_username,
            fonts::divider()
        );
        
        self.send_message(chat_id, &text).await?;
        Ok(())
    }

    /// Send channel info
    async fn send_channel_info(&self, chat_id: i64) -> Result<(), crate::error::BotError> {
        let text = format!(
            "{} {}\n\nStay updated with the latest news and updates!\n\n{} @{}\n\n{} @OliviaSupportChat\n\n{} Made with {} by @its_me_secret",
            fonts::ICON_CHANNEL,
            fonts::stylish_script("Our Channel"),
            fonts::ICON_CHANNEL,
            self.config.support_channel,
            fonts::ICON_GROUP,
            fonts::ICON_HEART,
            fonts::ICON_MUSIC
        );
        
        self.send_message(chat_id, &text).await?;
        Ok(())
    }

    // ═══════════════════════════════════════════
    // ADVANCED CALLBACKS
    // ═══════════════════════════════════════════

    /// Play song from callback
    async fn callback_play(&self, chat_id: i64, song_id: &str, user_id: i64) -> Result<(), crate::error::BotError> {
        if let Ok(Some(song)) = self.player.get_song(song_id).await {
            let player = self.player.get_or_create_player(chat_id).await;
            let state = player.get_state().await;
            
            if state == PlayState::Playing || state == PlayState::Paused {
                let result = self.player.queue_song(chat_id, song).await?;
                self.send_message(chat_id, &result).await?;
            } else {
                let now_playing = self.player.play(chat_id, song.clone()).await?;
                self.send_message_with_markup(chat_id, &now_playing, buttons::player_controls()).await?;
                let _ = self.db.increment_plays(user_id).await;
            }
        }
        
        Ok(())
    }

    /// Add to queue from callback
    async fn callback_queue(&self, chat_id: i64, song_id: &str) -> Result<(), crate::error::BotError> {
        if let Ok(Some(song)) = self.player.get_song(song_id).await {
            let result = self.player.queue_song(chat_id, song).await?;
            self.send_message(chat_id, &result).await?;
        }
        
        Ok(())
    }

    /// Show search results page
    async fn show_search_results_page(&self, chat_id: i64, search_query: &str, page: usize) -> Result<(), crate::error::BotError> {
        self.perform_search(search_query, chat_id, page).await
    }

    /// Show trending results
    async fn show_trending_results(&self, chat_id: i64, song_type: &str) -> Result<(), crate::error::BotError> {
        let results = self.player.get_trending(song_type).await?;
        
        if results.is_empty() {
            self.send_message(chat_id, &format!("{} No trending songs found.", fonts::ICON_CROSS)).await?;
            return Ok(());
        }
        
        let mut formatted: Vec<(String, String, String)> = Vec::new();
        for song in results.iter().take(10) {
            formatted.push((
                song.id.clone(),
                song.title.clone(),
                song.artist.clone().unwrap_or_else(|| "Unknown".to_string()),
            ));
        }
        
        let text = format!(
            "{} {} - {}",
            fonts::ICON_FIRE,
            fonts::stylish_bold("Trending"),
            song_type.to_uppercase()
        );
        
        self.send_message_with_markup(chat_id, &text, buttons::search_results(&formatted, 1, &format!("trending:{}", song_type))).await?;
        Ok(())
    }

    /// Set loop mode
    async fn set_loop_mode(&self, chat_id: i64, mode: &str) -> Result<(), crate::error::BotError> {
        let text = format!(
            "{} {}\n\nLoop mode set to: *{}*",
            fonts::ICON_REPEAT,
            fonts::stylish_bold("Loop Mode"),
            mode.to_uppercase()
        );
        
        self.send_message_with_markup(chat_id, &text, buttons::loop_mode_selector(mode)).await?;
        Ok(())
    }

    /// Handle volume callback
    async fn handle_volume_callback(&self, chat_id: i64, vol: u8) -> Result<(), crate::error::BotError> {
        self.player.set_volume(chat_id, vol as f32 / 100.0).await?;
        Ok(())
    }

    /// Handle favorite from callback
    async fn callback_favorite(&self, user_id: i64, song_id: &str) -> Result<(), crate::error::BotError> {
        match self.db.add_favorite(user_id, song_id).await {
            Ok(true) => {
                info!("Added song {} to favorites for user {}", song_id, user_id);
            }
            Ok(false) => {
                info!("Song {} already in favorites for user {}", song_id, user_id);
            }
            Err(_) => {}
        }
        
        Ok(())
    }

    /// Show song lyrics
    async fn show_song_lyrics(&self, chat_id: i64, song_id: &str) -> Result<(), crate::error::BotError> {
        if let Ok(lyrics) = self.player.jiosaavn().get_lyrics(song_id).await {
            let text = format!(
                "{} {}\n\n{}",
                fonts::ICON_MICROPHONE,
                fonts::stylish_bold("Lyrics"),
                lyrics
            );
            self.send_message_with_markup(chat_id, &text, buttons::back_button("player")).await?;
        }
        
        Ok(())
    }

    /// Handle confirm action
    async fn handle_confirm(&self, chat_id: i64, action: &str) -> Result<(), crate::error::BotError> {
        match action {
            "stop" => {
                self.player.stop(chat_id).await?;
                self.send_message(chat_id, &format!("{} Playback stopped!", fonts::ICON_STOP)).await?;
            }
            "clear_queue" => {
                self.player.clear_queue(chat_id).await?;
                self.send_message(chat_id, &format!("{} Queue cleared!", fonts::ICON_CHECK)).await?;
            }
            _ => {}
        }
        
        Ok(())
    }

    // ═══════════════════════════════════════════
    // UTILITY METHODS
    // ═══════════════════════════════════════════

    /// Send a simple text message to a chat
    async fn send_message(&self, chat_id: i64, text: &str) -> Result<(), crate::error::BotError> {
        // Use raw Telegram API to send message
        let peer = grammers_tl_types::enums::InputPeer::Chat(
            grammers_tl_types::types::InputPeerChat { chat_id }
        );
        
        let message = InputMessage::new().text(text);
        
        self.client.send_message(peer, message).await
            .map_err(|e| crate::error::BotError::Telegram(format!("Send message failed: {}", e)))?;
        
        Ok(())
    }

    /// Send message with inline keyboard
    async fn send_message_with_markup(
        &self,
        chat_id: i64,
        text: &str,
        markup: ReplyMarkup,
    ) -> Result<(), crate::error::BotError> {
        let peer = grammers_tl_types::enums::InputPeer::Chat(
            grammers_tl_types::types::InputPeerChat { chat_id }
        );
        
        let message = InputMessage::new()
            .text(text)
            .reply_markup(markup);
        
        self.client.send_message(peer, message).await
            .map_err(|e| crate::error::BotError::Telegram(format!("Send message failed: {}", e)))?;
        
        Ok(())
    }
}
