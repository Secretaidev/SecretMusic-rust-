//! Premium Unicode Font System for SecretMusicBot
//! 
//! Provides multiple stylish text transformations for that premium music bot feel.
//! Each style maps ASCII characters to decorative Unicode equivalents.

// ═══════════════════════════════════════════════════════════════
// ICONS & EMOJIS - Used throughout the bot
// ═══════════════════════════════════════════════════════════════

pub const ICON_MUSIC: &str = "🎵";
pub const ICON_PLAY: &str = "▶️";
pub const ICON_PAUSE: &str = "⏸️";
pub const ICON_STOP: &str = "⏹️";
pub const ICON_SKIP: &str = "⏭️";
pub const ICON_PREVIOUS: &str = "⏮️";
pub const ICON_SHUFFLE: &str = "🔀";
pub const ICON_REPEAT: &str = "🔁";
pub const ICON_REPEAT_ONE: &str = "🔂";
pub const ICON_VOLUME_UP: &str = "🔊";
pub const ICON_VOLUME_DOWN: &str = "🔉";
pub const ICON_VOLUME_MUTE: &str = "🔇";
pub const ICON_QUEUE: &str = "📋";
pub const ICON_SEARCH: &str = "🔍";
pub const ICON_HEART: &str = "❤️";
pub const ICON_BROKEN_HEART: &str = "💔";
pub const ICON_STAR: &str = "⭐";
pub const ICON_CLOCK: &str = "🕐";
pub const ICON_CALENDAR: &str = "📅";
pub const ICON_DOWNLOAD: &str = "📥";
pub const ICON_UPLOAD: &str = "📤";
pub const ICON_DELETE: &str = "🗑️";
pub const ICON_ADD: &str = "➕";
pub const ICON_REMOVE: &str = "➖";
pub const ICON_CHECK: &str = "✅";
pub const ICON_CROSS: &str = "❌";
pub const ICON_WARNING: &str = "⚠️";
pub const ICON_ERROR: &str = "❗";
pub const ICON_INFO: &str = "ℹ️";
pub const ICON_QUESTION: &str = "❓";
pub const ICON_CROWN: &str = "👑";
pub const ICON_BOT: &str = "🤖";
pub const ICON_USER: &str = "👤";
pub const ICON_GROUP: &str = "👥";
pub const ICON_CHANNEL: &str = "📢";
pub const ICON_SETTINGS: &str = "⚙️";
pub const ICON_HOME: &str = "🏠";
pub const ICON_BACK: &str = "◀️";
pub const ICON_NEXT: &str = "▶️";
pub const ICON_FIRST: &str = "⏮️";
pub const ICON_LAST: &str = "⏭️";
pub const ICON_REFRESH: &str = "🔄";
pub const ICON_PIN: &str = "📌";
pub const ICON_UNPIN: &str = "📍";
pub const ICON_LOCK: &str = "🔒";
pub const ICON_UNLOCK: &str = "🔓";
pub const ICON_KEY: &str = "🔑";
pub const ICON_LINK: &str = "🔗";
pub const ICON_CHART: &str = "📊";
pub const ICON_TRENDING: &str = "📈";
pub const ICON_FIRE: &str = "🔥";
pub const ICON_SPARKLES: &str = "✨";
pub const ICON_MAGIC: &str = "🪄";
pub const ICON_GLOW: &str = "🌟";
pub const ICON_MOON: &str = "🌙";
pub const ICON_SUN: &str = "☀️";
pub const ICON_CLOUD: &str = "☁️";
pub const ICON_RAINBOW: &str = "🌈";
pub const ICON_ROSE: &str = "🌹";
pub const ICON_FLOWER: &str = "🌸";
pub const ICON_TREE: &str = "🌳";
pub const ICON_LEAF: &str = "🍃";
pub const ICON_MUSIC_NOTE: &str = "🎶";
pub const ICON_HEADPHONE: &str = "🎧";
pub const ICON_MICROPHONE: &str = "🎤";
pub const ICON_RADIO: &str = "📻";
pub const ICON_DVD: &str = "📀";
pub const ICON_CD: &str = "💿";
pub const ICON_FILM: &str = "🎬";
pub const ICON_GAME: &str = "🎮";
pub const ICON_DICE: &str = "🎲";
pub const ICON_TARGET: &str = "🎯";
pub const ICON_TROPHY: &str = "🏆";
pub const ICON_MEDAL: &str = "🏅";
pub const ICON_GIFT: &str = "🎁";
pub const ICON_PARTY: &str = "🎉";
pub const ICON_BALLOON: &str = "🎈";
pub const ICON_CAKE: &str = "🎂";
pub const ICON_DRINK: &str = "🍹";
pub const ICON_COFFEE: &str = "☕";
pub const ICON_PIZZA: &str = "🍕";
pub const ICON_BURGER: &str = "🍔";
pub const ICON_FRIES: &str = "🍟";
pub const ICON_ROCKET: &str = "🚀";
pub const ICON_PLANE: &str = "✈️";
pub const ICON_CAR: &str = "🚗";
pub const ICON_TRAIN: &str = "🚂";
pub const ICON_SHIP: &str = "🚢";
pub const ICON_BIKE: &str = "🚲";
pub const ICON_WALK: &str = "🚶";
pub const ICON_RUN: &str = "🏃";
pub const ICON_DANCE: &str = "💃";
pub const ICON_SWIM: &str = "🏊";
pub const ICON_GYM: &str = "🏋️";
pub const ICON_FOOTBALL: &str = "⚽";
pub const ICON_BASKETBALL: &str = "🏀";
pub const ICON_CRICKET: &str = "🏏";
pub const ICON_TENNIS: &str = "🎾";
pub const ICON_GOLF: &str = "⛳";
pub const ICON_TROPHY2: &str = "🏆";
pub const ICON_GLOBE: &str = "🌐";
pub const ICON_MAP: &str = "🗺️";
pub const ICON_COMPASS: &str = "🧭";
pub const ICON_CLOCK2: &str = "⏰";
pub const ICON_ALARM: &str = "⏰";
pub const ICON_TIMER: &str = "⏱️";
pub const ICON_STOPWATCH: &str = "⏲️";
pub const ICON_HOURGLASS: &str = "⌛";
pub const ICON_ZAP: &str = "⚡";
pub const ICON_BULB: &str = "💡";
pub const ICON_BOOK: &str = "📖";
pub const ICON_BOOKMARK: &str = "🔖";
pub const ICON_PENCIL: &str = "✏️";
pub const ICON_PEN: &str = "🖊️";
pub const ICON_PAINT: &str = "🎨";
pub const ICON_MICROSCOPE: &str = "🔬";
pub const ICON_TELESCOPE: &str = "🔭";
pub const ICON_SATELLITE: &str = "📡";
pub const ICON_COMPUTER: &str = "💻";
pub const ICON_DESKTOP: &str = "🖥️";
pub const ICON_KEYBOARD: &str = "⌨️";
pub const ICON_MOUSE: &str = "🖱️";
pub const ICON_PRINTER: &str = "🖨️";
pub const ICON_PHONE: &str = "📱";
pub const ICON_TABLET: &str = "📲";
pub const ICON_CAMERA: &str = "📷";
pub const ICON_VIDEO: &str = "📹";
pub const ICON_TV: &str = "📺";
pub const ICON_PROJECTOR: &str = "📽️";
pub const ICON_BATTERY: &str = "🔋";
pub const ICON_PLUG: &str = "🔌";
pub const ICON_LIGHTNING: &str = "⚡";
pub const ICON_FIRE2: &str = "🔥";
pub const ICON_SNOW: &str = "❄️";
pub const ICON_SUN2: &str = "☀️";
pub const ICON_CLOUD2: &str = "☁️";
pub const ICON_RAIN: &str = "🌧️";
pub const ICON_THUNDER: &str = "⛈️";
pub const ICON_RAINBOW2: &str = "🌈";
pub const ICON_WAVE: &str = "🌊";
pub const ICON_VOLCANO: &str = "🌋";
pub const ICON_MOUNTAIN: &str = "⛰️";
pub const ICON_DESERT: &str = "🏜️";
pub const ICON_BEACH: &str = "🏖️";
pub const ICON_ISLAND: &str = "🏝️";
pub const ICON_PARK: &str = "🏞️";
pub const ICON_CITY: &str = "🏙️";
pub const ICON_NIGHT: &str = "🌃";
pub const ICON_SUNSET: &str = "🌇";
pub const ICON_SUNRISE: &str = "🌅";
pub const ICON_BRIDGE: &str = "🌉";
pub const ICON_HOUSE: &str = "🏠";
pub const ICON_BUILDING: &str = "🏢";
pub const ICON_FACTORY: &str = "🏭";
pub const ICON_HOSPITAL: &str = "🏥";
pub const ICON_BANK: &str = "🏦";
pub const ICON_HOTEL: &str = "🏨";
pub const ICON_SCHOOL: &str = "🏫";
pub const ICON_STORE: &str = "🏬";
pub const ICON_TEMPLE: &str = "⛪";
pub const ICON_CASTLE: &str = "🏰";
pub const ICON_STATUE: &str = "🗽";
pub const ICON_FOUNTAIN: &str = "⛲";
pub const ICON_TENT: &str = "⛺";
pub const ICON_FUEL: &str = "⛽";
pub const ICON_POLICE: &str = "🚓";
pub const ICON_AMBULANCE: &str = "🚑";
pub const ICON_FIRE_TRUCK: &str = "🚒";
pub const ICON_TAXI: &str = "🚕";
pub const ICON_BUS: &str = "🚌";
pub const ICON_TRAM: &str = "🚊";
pub const ICON_METRO: &str = "🚇";
pub const ICON_LIGHT_RAIL: &str = "🚈";
pub const ICON_STATION: &str = "🚉";
pub const ICON_AIRPORT: &str = "🛫";
pub const ICON_HELICOPTER: &str = "🚁";
pub const ICON_CANOE: &str = "🛶";
pub const ICON_SAILBOAT: &str = "⛵";
pub const ICON_SPEEDBOAT: &str = "🚤";
pub const ICON_CRUISE: &str = "🛳️";
pub const ICON_FERRY: &str = "⛴️";
pub const ICON_MOTORBOAT: &str = "🛥️";
pub const ICON_ROCKET2: &str = "🚀";
pub const ICON_UFO: &str = "🛸";
pub const ICON_SATELLITE2: &str = "🛰️";
pub const ICON_SEAT: &str = "💺";
pub const ICON_ANCHOR: &str = "⚓";
pub const ICON_CONSTRUCTION: &str = "🚧";
pub const ICON_TRAFFIC_LIGHT: &str = "🚦";
pub const ICON_RAILWAY_TRACK: &str = "🛤️";
pub const ICON_MOTORWAY: &str = "🛣️";
pub const ICON_MAP2: &str = "🗺️";
pub const ICON_FLAG: &str = "🚩";
pub const ICON_WHITE_FLAG: &str = "🏳️";
pub const ICON_BLACK_FLAG: &str = "🏴";
pub const ICON_PIRATE_FLAG: &str = "🏴‍☠️";
pub const ICON_CHECK_FLAG: &str = "🏁";
pub const ICON_TRIANGULAR_FLAG: &str = "🚩";
pub const ICON_LABEL: &str = "🏷️";
pub const ICON_EMOJI_OK: &str = "🆗";
pub const Icon_NEW: &str = "🆕";
pub const ICON_UP: &str = "🆙";
pub const ICON_COOL: &str = "🆒";
pub const ICON_FREE: &str = "🆓";
pub const ICON_NG: &str = "🆖";
pub const ICON_ID: &str = "🆔";
pub const ICON_VS: &str = "🆚";
pub const ICON_A: &str = "🅰️";
pub const ICON_B: &str = "🅱️";
pub const ICON_AB: &str = "🆎";
pub const ICON_O: &str = "🅾️";
pub const ICON_P: &str = "🅿️";
pub const ICON_CL: &str = "🆑";
pub const ICON_SOS: &str = "🆘";
pub const ICON_X: &str = "❎";
pub const ICON_O2: &str = "⭕";
pub const ICON_100: &str = "💯";
pub const ICON_INFINITY: &str = "♾️";

// Additional useful icons
pub const ICON_TELEGRAM: &str = "📱";
pub const ICON_DATABASE: &str = "🗄️";
pub const ICON_CONFIG: &str = "⚙️";
pub const ICON_VERSION: &str = "📌";

// ═══════════════════════════════════════════════════════════════
// EMOJI SHORTCUTS
// ═══════════════════════════════════════════════════════════════

pub const EMOJI_ROCKET: &str = "🚀";
pub const EMOJI_MUSIC: &str = "🎵";
pub const EMOJI_PLAY: &str = "▶️";
pub const EMOJI_PAUSE: &str = "⏸️";
pub const EMOJI_STOP: &str = "⏹️";
pub const EMOJI_NEXT: &str = "⏭️";
pub const EMOJI_PREV: &str = "⏮️";
pub const EMOJI_HEART: &str = "❤️";
pub const EMOJI_STAR: &str = "⭐";
pub const EMOJI_FIRE: &str = "🔥";
pub const EMOJI_SPARKLES: &str = "✨";
pub const EMOJI_CROWN: &str = "👑";

// ═══════════════════════════════════════════════════════════════
// STYLISH FONT FUNCTIONS
// ═══════════════════════════════════════════════════════════════

/// Convert text to 𝓢𝓬𝓻𝓲𝓹𝓽 (Mathematical Script) font
pub fn stylish_script(text: &str) -> String {
    text.chars()
        .map(|c| match c {
            'A' => '𝓐', 'B' => '𝓑', 'C' => '𝓒', 'D' => '𝓓', 'E' => '𝓔',
            'F' => '𝓕', 'G' => '𝓖', 'H' => '𝓗', 'I' => '𝓘', 'J' => '𝓙',
            'K' => '𝓚', 'L' => '𝓛', 'M' => '𝓜', 'N' => '𝓝', 'O' => '𝓞',
            'P' => '𝓟', 'Q' => '𝓠', 'R' => '𝓡', 'S' => '𝓢', 'T' => '𝓣',
            'U' => '𝓤', 'V' => '𝓥', 'W' => '𝓦', 'X' => '𝓧', 'Y' => '𝓨', 'Z' => '𝓩',
            'a' => '𝓪', 'b' => '𝓫', 'c' => '𝓬', 'd' => '𝓭', 'e' => '𝓮',
            'f' => '𝓯', 'g' => '𝓰', 'h' => '𝓱', 'i' => '𝓲', 'j' => '𝓳',
            'k' => '𝓴', 'l' => '𝓵', 'm' => '𝓶', 'n' => '𝓷', 'o' => '𝓸',
            'p' => '𝓹', 'q' => '𝓺', 'r' => '𝓻', 's' => '𝓼', 't' => '𝓽',
            'u' => '𝓾', 'v' => '𝓿', 'w' => '𝔀', 'x' => '𝔁', 'y' => '𝔂', 'z' => '𝔃',
            _ => c,
        })
        .collect()
}

/// Convert text to 𝔉𝔯𝔞𝔨𝔱𝔲𝔯 (Gothic/Fraktur) font
pub fn stylish_gothic(text: &str) -> String {
    text.chars()
        .map(|c| match c {
            'A' => '𝕬', 'B' => '𝕭', 'C' => '𝕮', 'D' => '𝕯', 'E' => '𝕰',
            'F' => '𝕱', 'G' => '𝕲', 'H' => '𝕳', 'I' => '𝕴', 'J' => '𝕵',
            'K' => '𝕶', 'L' => '𝕷', 'M' => '𝕸', 'N' => '𝕹', 'O' => '𝕺',
            'P' => '𝕻', 'Q' => '𝕼', 'R' => '𝕽', 'S' => '𝕾', 'T' => '𝕿',
            'U' => '𝖀', 'V' => '𝖁', 'W' => '𝖂', 'X' => '𝖃', 'Y' => '𝖄', 'Z' => '𝖅',
            'a' => '𝖆', 'b' => '𝖇', 'c' => '𝖈', 'd' => '𝖉', 'e' => '𝖊',
            'f' => '𝖋', 'g' => '𝖌', 'h' => '𝖍', 'i' => '𝖎', 'j' => '𝖏',
            'k' => '𝖐', 'l' => '𝖑', 'm' => '𝖒', 'n' => '𝖓', 'o' => '𝖔',
            'p' => '𝖕', 'q' => '𝖖', 'r' => '𝖗', 's' => '𝖘', 't' => '𝖙',
            'u' => '𝖚', 'v' => '𝖛', 'w' => '𝖜', 'x' => '𝖝', 'y' => '𝖞', 'z' => '𝖟',
            _ => c,
        })
        .collect()
}

/// Convert text to 𝕭𝖔𝖑𝖉 𝕾𝖆𝖓𝖘 font
pub fn stylish_bold(text: &str) -> String {
    text.chars()
        .map(|c| match c {
            'A' => '𝗔', 'B' => '𝗕', 'C' => '𝗖', 'D' => '𝗗', 'E' => '𝗘',
            'F' => '𝗙', 'G' => '𝗚', 'H' => '𝗛', 'I' => '𝗜', 'J' => '𝗝',
            'K' => '𝗞', 'L' => '𝗟', 'M' => '𝗠', 'N' => '𝗡', 'O' => '𝗢',
            'P' => '𝗣', 'Q' => '𝗤', 'R' => '𝗥', 'S' => '𝗦', 'T' => '𝗧',
            'U' => '𝗨', 'V' => '𝗩', 'W' => '𝗪', 'X' => '𝗫', 'Y' => '𝗬', 'Z' => '𝗭',
            'a' => '𝗮', 'b' => '𝗯', 'c' => '𝗰', 'd' => '𝗱', 'e' => '𝗲',
            'f' => '𝗳', 'g' => '𝗴', 'h' => '𝗵', 'i' => '𝗶', 'j' => '𝗷',
            'k' => '𝗸', 'l' => '𝗹', 'm' => '𝗺', 'n' => '𝗻', 'o' => '𝗼',
            'p' => '𝗽', 'q' => '𝗾', 'r' => '𝗿', 's' => '𝘀', 't' => '𝘁',
            'u' => '𝘂', 'v' => '𝘃', 'w' => '𝘄', 'x' => '𝘅', 'y' => '𝘆', 'z' => '𝘇',
            '0' => '𝟬', '1' => '𝟭', '2' => '𝟮', '3' => '𝟯', '4' => '𝟰',
            '5' => '𝟱', '6' => '𝟲', '7' => '𝟳', '8' => '𝟴', '9' => '𝟵',
            _ => c,
        })
        .collect()
}

/// Convert text to 𝘐𝘵𝘢𝘭𝘪𝘤 𝘚𝘢𝘯𝘴 font
pub fn stylish_italic(text: &str) -> String {
    text.chars()
        .map(|c| match c {
            'A' => '𝘈', 'B' => '𝘉', 'C' => '𝘊', 'D' => '𝘋', 'E' => '𝘌',
            'F' => '𝘍', 'G' => '𝘎', 'H' => '𝘏', 'I' => '𝘐', 'J' => '𝘑',
            'K' => '𝘒', 'L' => '𝘓', 'M' => '𝘔', 'N' => '𝘕', 'O' => '𝘖',
            'P' => '𝘗', 'Q' => '𝘘', 'R' => '𝘙', 'S' => '𝘚', 'T' => '𝘛',
            'U' => '𝘜', 'V' => '𝘝', 'W' => '𝘞', 'X' => '𝘟', 'Y' => '𝘠', 'Z' => '𝘡',
            'a' => '𝘢', 'b' => '𝘣', 'c' => '𝘤', 'd' => '𝘥', 'e' => '𝘦',
            'f' => '𝘧', 'g' => '𝘨', 'h' => '𝘩', 'i' => '𝘪', 'j' => '𝘫',
            'k' => '𝘬', 'l' => '𝘭', 'm' => '𝘮', 'n' => '𝘯', 'o' => '𝘰',
            'p' => '𝘱', 'q' => '𝘲', 'r' => '𝘳', 's' => '𝘴', 't' => '𝘵',
            'u' => '𝘶', 'v' => '𝘷', 'w' => '𝘸', 'x' => '𝘹', 'y' => '𝘺', 'z' => '𝘻',
            _ => c,
        })
        .collect()
}

/// Convert text to 𝙈𝙤𝙣𝙤𝙨𝙥𝙖𝙘𝙚 font
pub fn stylish_mono(text: &str) -> String {
    text.chars()
        .map(|c| match c {
            'A' => '𝙰', 'B' => '𝙱', 'C' => '𝙲', 'D' => '𝙳', 'E' => '𝙴',
            'F' => '𝙵', 'G' => '𝙶', 'H' => '𝙷', 'I' => '𝙸', 'J' => '𝙹',
            'K' => '𝙺', 'L' => '𝙻', 'M' => '𝙼', 'N' => '𝙽', 'O' => '𝙾',
            'P' => '𝙿', 'Q' => '𝚀', 'R' => '𝚁', 'S' => '𝚂', 'T' => '𝚃',
            'U' => '𝚄', 'V' => '𝚅', 'W' => '𝚆', 'X' => '𝚇', 'Y' => '𝚈', 'Z' => '𝚉',
            'a' => '𝚊', 'b' => '𝚋', 'c' => '', 'd' => '𝚍', 'e' => '𝚎',
            'f' => '𝚏', 'g' => '𝚐', 'h' => '𝚑', 'i' => '𝚒', 'j' => '𝚓',
            'k' => '𝚔', 'l' => '𝚕', 'm' => '𝚖', 'n' => '𝚗', 'o' => '𝚘',
            'p' => '𝚙', 'q' => '𝚚', 'r' => '𝚛', 's' => '𝚜', 't' => '𝚝',
            'u' => '𝚞', 'v' => '𝚟', 'w' => '𝚠', 'x' => '𝚡', 'y' => '𝚢', 'z' => '𝚣',
            '0' => '𝟶', '1' => '𝟷', '2' => '𝟸', '3' => '𝟹', '4' => '𝟺',
            '5' => '𝟻', '6' => '𝟼', '7' => '𝟽', '8' => '𝟾', '9' => '𝟿',
            _ => c,
        })
        .collect()
}

/// Convert text to Ⓒⓘⓡⓒⓛⓔⓓ font
pub fn style_circled(text: &str) -> String {
    text.chars()
        .map(|c| match c {
            'A' => 'Ⓐ', 'B' => 'Ⓑ', 'C' => 'Ⓒ', 'D' => 'Ⓓ', 'E' => 'Ⓔ',
            'F' => 'Ⓕ', 'G' => 'Ⓖ', 'H' => 'Ⓗ', 'I' => 'Ⓘ', 'J' => 'Ⓙ',
            'K' => 'Ⓚ', 'L' => 'Ⓛ', 'M' => 'Ⓜ', 'N' => 'Ⓝ', 'O' => 'Ⓞ',
            'P' => 'Ⓟ', 'Q' => 'Ⓠ', 'R' => 'Ⓡ', 'S' => 'Ⓢ', 'T' => 'Ⓣ',
            'U' => 'Ⓤ', 'V' => 'Ⓥ', 'W' => 'Ⓦ', 'X' => 'Ⓧ', 'Y' => 'Ⓨ', 'Z' => 'Ⓩ',
            'a' => 'ⓐ', 'b' => 'ⓑ', 'c' => 'ⓒ', 'd' => 'ⓓ', 'e' => 'ⓔ',
            'f' => 'ⓕ', 'g' => 'ⓖ', 'h' => 'ⓗ', 'i' => 'ⓘ', 'j' => 'ⓙ',
            'k' => 'ⓚ', 'l' => 'ⓛ', 'm' => 'ⓜ', 'n' => 'ⓝ', 'o' => 'ⓞ',
            'p' => 'ⓟ', 'q' => 'ⓠ', 'r' => 'ⓡ', 's' => 'ⓢ', 't' => 'ⓣ',
            'u' => 'ⓤ', 'v' => 'ⓥ', 'w' => 'ⓦ', 'x' => 'ⓧ', 'y' => 'ⓨ', 'z' => 'ⓩ',
            '0' => '⓪', '1' => '①', '2' => '②', '3' => '③', '4' => '④',
            '5' => '⑤', '6' => '⑥', '7' => '⑦', '8' => '⑧', '9' => '⑨',
            _ => c,
        })
        .collect()
}

/// Convert text to 🆆🅸🅳🅴 text with spacing
pub fn style_wide(text: &str) -> String {
    text.chars()
        .map(|c| c.to_string())
        .collect::<Vec<_>>()
        .join(" ")
}

/// Create a decorative divider line
pub fn divider() -> String {
    "━".repeat(28)
}

/// Create a fancy header with borders
pub fn fancy_header(title: &str) -> String {
    format!(
        "╔{}╗\n║ {}{}{} ║\n╚{}╝",
        "═".repeat(30),
        " ".repeat((28 - title.len()) / 2),
        title,
        " ".repeat(28 - title.len() - (28 - title.len()) / 2),
        "═".repeat(30)
    )
}

/// Create a section header
pub fn section(text: &str) -> String {
    format!("\n✦ {} ✦\n{}", stylish_bold(text), divider())
}

/// Bot title with premium styling
pub fn bot_title() -> String {
    "🎵 𝓢𝓮𝓬𝓻𝓮𝓽𝓜𝓾𝓼𝓲𝓬𝓑𝓸𝓽 🎵".to_string()
}

/// Welcome message
pub fn welcome_text() -> String {
    format!(
        "{}\n\n{}",
        bot_title(),
        stylish_script("Welcome to the most premium music experience on Telegram!")
    )
}

/// Playing now text
pub fn now_playing_text(song: &str, artist: &str) -> String {
    format!(
        "{} {}\n\n{} {}\n{} {}\n\n{}",
        ICON_PLAY, stylish_bold("NOW PLAYING"),
        ICON_MUSIC, stylish_script(song),
        ICON_USER, stylish_italic(artist),
        divider()
    )
}

/// Queue text
pub fn queue_header(count: usize) -> String {
    format!(
        "{} {} {}: {}",
        ICON_QUEUE,
        stylish_bold("QUEUE"),
        ICON_MUSIC_NOTE,
        style_circled(&count.to_string())
    )
}
