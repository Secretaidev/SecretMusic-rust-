//! Premium Button System
//! 
//! All interactions are button-based with different colors per action type.
//! Each button category has a unique emoji and color scheme.

use grammers_client::message::{ReplyMarkup, Button};

// ═══════════════════════════════════════════════════════════════
// BUTTON COLOR SYSTEM
// 
// 🟢 GREEN  - Positive actions (play, add, confirm)
// 🔴 RED    - Negative actions (stop, remove, delete)  
// 🔵 BLUE   - Navigation (next, back, pages)
// 🟡 YELLOW - Info/Settings (stats, help, settings)
// 🟠 ORANGE - Media controls (pause, resume, volume)
// 🟣 PURPLE - Special (shuffle, repeat, lyrics)
// ⚪ WHITE  - Links (support, channel)
// ⚫ BLACK  - Queue management
// ═══════════════════════════════════════════════════════════════

/// Create main menu buttons
pub fn main_menu() -> ReplyMarkup {
    ReplyMarkup::from_buttons(&[
        vec![
            Button::data("🎵 Search Music", b"search"),
        ],
        vec![
            Button::data("🔥 Trending", b"trending"),
            Button::data("📋 My Playlist", b"playlist"),
        ],
        vec![
            Button::data("📊 Stats", b"stats"),
            Button::data("⚙️ Settings", b"settings"),
        ],
        vec![
            Button::data("❓ Help", b"help"),
            Button::url("💬 Support", "https://t.me/OliviaSupportChat"),
        ],
    ])
}

/// Create music control buttons (player controls)
pub fn player_controls() -> ReplyMarkup {
    ReplyMarkup::from_buttons(&[
        vec![
            Button::data("⏮️", b"prev"),
            Button::data("⏸️", b"pause"),
            Button::data("⏭️", b"skip"),
        ],
        vec![
            Button::data("🔀 Shuffle", b"shuffle"),
            Button::data("🔁 Repeat", b"repeat"),
            Button::data("📋 Queue", b"queue"),
        ],
        vec![
            Button::data("🔉 Vol -", b"vol_down"),
            Button::data("🔊 Vol +", b"vol_up"),
            Button::data("🔇 Mute", b"mute"),
        ],
        vec![
            Button::data("❤️ Favorite", b"favorite"),
            Button::data("📜 Lyrics", b"lyrics"),
        ],
        vec![
            Button::data("⏹️ Stop", b"stop"),
            Button::data("🏠 Menu", b"menu"),
        ],
    ])
}

/// Create paused state controls
pub fn paused_controls() -> ReplyMarkup {
    ReplyMarkup::from_buttons(&[
        vec![
            Button::data("⏮️", b"prev"),
            Button::data("▶️ Resume", b"resume"),
            Button::data("⏭️", b"skip"),
        ],
        vec![
            Button::data("🔀 Shuffle", b"shuffle"),
            Button::data("🔁 Repeat", b"repeat"),
            Button::data("📋 Queue", b"queue"),
        ],
        vec![
            Button::data("🔉 Vol -", b"vol_down"),
            Button::data("🔊 Vol +", b"vol_up"),
        ],
        vec![
            Button::data("⏹️ Stop", b"stop"),
            Button::data("🏠 Menu", b"menu"),
        ],
    ])
}

/// Create search results buttons
pub fn search_results(results: &[(String, String, String)], page: usize, query: &str) -> ReplyMarkup {
    let mut buttons: Vec<Vec<Button>> = Vec::new();
    
    // Song buttons - each song gets a row with green play button
    for (i, (song_id, title, _artist)) in results.iter().enumerate() {
        let display_text = if title.len() > 30 {
            format!("▶️ {} - {}...", i + 1, &title[..30])
        } else {
            format!("▶️ {} - {}", i + 1, title)
        };
        
        let callback_data = format!("play:{}", song_id);
        buttons.push(vec![
            Button::data(&display_text, callback_data.as_bytes()),
        ]);
        
        // Add to queue button (smaller, secondary)
        let queue_callback = format!("queue:{}", song_id);
        let artist_display = if _artist.len() > 15 { &_artist[..15] } else { _artist };
        buttons.push(vec![
            Button::data(
                &format!("➕ Add to Queue | 💾 {}", artist_display),
                queue_callback.as_bytes()
            ),
        ]);
    }
    
    // Pagination
    let mut pagination_row = Vec::new();
    
    if page > 1 {
        let prev_callback = format!("search_page:{}:{}", query, page - 1);
        pagination_row.push(Button::data("◀️ Prev", prev_callback.as_bytes()));
    }
    
    pagination_row.push(Button::data("🔍 New Search", b"search"));
    
    let next_callback = format!("search_page:{}:{}", query, page + 1);
    pagination_row.push(Button::data("▶️ Next", next_callback.as_bytes()));
    
    buttons.push(pagination_row);
    
    // Bottom row
    buttons.push(vec![
        Button::data("🏠 Main Menu", b"menu"),
    ]);
    
    ReplyMarkup::from_buttons(&buttons)
}

/// Create queue display buttons
pub fn queue_display(page: usize, total_pages: usize) -> ReplyMarkup {
    let mut buttons = vec![
        vec![
            Button::data("⏮️", b"prev"),
            Button::data("⏸️ Pause", b"pause"),
            Button::data("⏭️ Skip", b"skip"),
        ],
        vec![
            Button::data("🔀 Shuffle All", b"shuffle"),
            Button::data("🗑️ Clear Queue", b"clear_queue"),
        ],
    ];
    
    // Pagination
    let mut pagination = Vec::new();
    
    if page > 1 {
        let prev_callback = format!("queue_page:{}", page - 1);
        pagination.push(Button::data("◀️", prev_callback.as_bytes()));
    }
    
    pagination.push(Button::data(
        &format!("📄 {} / {}", page, total_pages),
        b"noop"
    ));
    
    if page < total_pages {
        let next_callback = format!("queue_page:{}", page + 1);
        pagination.push(Button::data("▶️", next_callback.as_bytes()));
    }
    
    if !pagination.is_empty() {
        buttons.push(pagination);
    }
    
    buttons.push(vec![
        Button::data("🎵 Now Playing", b"now_playing"),
        Button::data("🏠 Menu", b"menu"),
    ]);
    
    ReplyMarkup::from_buttons(&buttons)
}

/// Create settings buttons
pub fn settings_menu() -> ReplyMarkup {
    ReplyMarkup::from_buttons(&[
        vec![
            Button::data("🎵 Audio Quality", b"setting:quality"),
            Button::data("🌍 Language", b"setting:lang"),
        ],
        vec![
            Button::data("🔁 Auto-Play", b"setting:autoplay"),
            Button::data("🔀 Default Shuffle", b"setting:shuffle"),
        ],
        vec![
            Button::data("📊 My Statistics", b"my_stats"),
            Button::data("❤️ My Favorites", b"favorites"),
        ],
        vec![
            Button::data("⬅️ Back", b"menu"),
        ],
    ])
}

/// Create help buttons
pub fn help_menu() -> ReplyMarkup {
    ReplyMarkup::from_buttons(&[
        vec![
            Button::data("🎵 Music Commands", b"help:music"),
            Button::data("⚙️ Bot Commands", b"help:bot"),
        ],
        vec![
            Button::data("📢 Channel", b"channel"),
            Button::data("💬 Support", b"support"),
        ],
        vec![
            Button::data("🏠 Main Menu", b"menu"),
        ],
    ])
}

/// Create trending categories
pub fn trending_categories() -> ReplyMarkup {
    ReplyMarkup::from_buttons(&[
        vec![
            Button::data("🔥 Trending Now", b"trending:now"),
            Button::data("🆕 New Releases", b"trending:new"),
        ],
        vec![
            Button::data("🎵 Top Songs", b"trending:songs"),
            Button::data("💿 Top Albums", b"trending:albums"),
        ],
        vec![
            Button::data("🎤 Top Artists", b"trending:artists"),
            Button::data("📻 Top Playlists", b"trending:playlists"),
        ],
        vec![
            Button::data("🏠 Menu", b"menu"),
        ],
    ])
}

/// Create confirm/cancel dialog
pub fn confirm_dialog(action: &str) -> ReplyMarkup {
    let confirm_callback = format!("confirm:{}", action);
    ReplyMarkup::from_buttons(&[
        vec![
            Button::data("✅ Yes", confirm_callback.as_bytes()),
            Button::data("❌ No", b"cancel"),
        ],
    ])
}

/// Create loop mode selector
pub fn loop_mode_selector(current: &str) -> ReplyMarkup {
    let none_icon = if current == "none" { "✅" } else { "⬜" };
    let one_icon = if current == "one" { "✅" } else { "⬜" };
    let all_icon = if current == "all" { "✅" } else { "⬜" };
    
    ReplyMarkup::from_buttons(&[
        vec![
            Button::data(
                &format!("{} Off", none_icon),
                b"loop:none"
            ),
            Button::data(
                &format!("{} One Song", one_icon),
                b"loop:one"
            ),
            Button::data(
                &format!("{} All Queue", all_icon),
                b"loop:all"
            ),
        ],
        vec![
            Button::data("⬅️ Back", b"settings"),
        ],
    ])
}

/// Create volume control
pub fn volume_control(current_vol: u8) -> ReplyMarkup {
    let vol_down_callback = format!("vol_down:{}", current_vol);
    let vol_up_callback = format!("vol_up:{}", current_vol);
    let vol_display = format!("{}%", current_vol);
    
    ReplyMarkup::from_buttons(&[
        vec![
            Button::data("🔇", b"vol:0"),
            Button::data("🔉", b"vol:50"),
            Button::data("🔊", b"vol:100"),
            Button::data("📢", b"vol:150"),
        ],
        vec![
            Button::data("➖", vol_down_callback.as_bytes()),
            Button::data(&vol_display, b"noop"),
            Button::data("➕", vol_up_callback.as_bytes()),
        ],
        vec![
            Button::data("⬅️ Back", b"player"),
        ],
    ])
}

/// Create stats display buttons
pub fn stats_buttons() -> ReplyMarkup {
    ReplyMarkup::from_buttons(&[
        vec![
            Button::data("🔄 Refresh", b"stats"),
            Button::data("📊 Detailed", b"stats:detailed"),
        ],
        vec![
            Button::data("🏠 Menu", b"menu"),
        ],
    ])
}

/// Create song info buttons
pub fn song_info_buttons(song_id: &str) -> ReplyMarkup {
    let play_callback = format!("play:{}", song_id);
    let queue_callback = format!("queue:{}", song_id);
    let fav_callback = format!("fav:{}", song_id);
    let lyrics_callback = format!("lyrics:{}", song_id);
    let share_callback = format!("share:{}", song_id);
    let dl_callback = format!("dl:{}", song_id);
    
    ReplyMarkup::from_buttons(&[
        vec![
            Button::data("▶️ Play", play_callback.as_bytes()),
            Button::data("➕ Queue", queue_callback.as_bytes()),
        ],
        vec![
            Button::data("❤️ Favorite", fav_callback.as_bytes()),
            Button::data("📜 Lyrics", lyrics_callback.as_bytes()),
        ],
        vec![
            Button::data("🔗 Share", share_callback.as_bytes()),
            Button::data("📥 Download", dl_callback.as_bytes()),
        ],
        vec![
            Button::data("🏠 Menu", b"menu"),
        ],
    ])
}

/// Create admin/owner buttons
pub fn admin_panel() -> ReplyMarkup {
    ReplyMarkup::from_buttons(&[
        vec![
            Button::data("📊 Bot Stats", b"admin:stats"),
            Button::data("📢 Broadcast", b"admin:broadcast"),
        ],
        vec![
            Button::data("🚫 Banned Users", b"admin:bans"),
            Button::data("⚠️ Maintenance", b"admin:maint"),
        ],
        vec![
            Button::data("🔄 Restart", b"admin:restart"),
            Button::data("📋 Logs", b"admin:logs"),
        ],
        vec![
            Button::data("🏠 Menu", b"menu"),
        ],
    ])
}

/// Create back button only
pub fn back_button(callback: &str) -> ReplyMarkup {
    ReplyMarkup::from_buttons(&[
        vec![
            Button::data("⬅️ Back", callback.as_bytes()),
        ],
    ])
}

/// Utility: Create simple callback button row
pub fn button_row(labels: &[(&str, &[u8])]) -> Vec<Button> {
    labels.iter()
        .map(|(label, callback)| Button::data(*label, *callback))
        .collect()
}
