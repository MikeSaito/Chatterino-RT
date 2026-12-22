use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct ChatBatch {
    pub channel_id: String,
    pub seq: u64,
    pub dropped: u32,
    pub events: Vec<ChatEvent>,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub enum ChatConnState {
    Connecting,
    Connected,
    Reconnecting,
    Error,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct ChatStatus {
    pub state: ChatConnState,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub channel: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub message: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct ChannelLive {
    pub channel: String,
    pub live: bool,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub viewer_count: Option<u32>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub game_name: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub stream_title: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub started_at: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub language: Option<String>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub tags: Vec<String>,
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub is_mature: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct ChannelRoomState {
    pub channel: String,
    pub emote_only: bool,
    pub subs_only: bool,
    pub slow_sec: u32,
    /// Twitch followers-only minutes; `-1` = off.
    pub followers_only: i32,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct ChatPipe {
    pub ok: bool,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub channel: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct ChatSendWait {
    pub channel_id: String,
    /// Empty clears the composer countdown for this channel.
    pub text: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct ChatTyping {
    pub channel: String,
    pub login: String,
    pub display_name: String,
    pub active: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct ChatRooms {
    pub active: Option<String>,
    pub open: Vec<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub dropped: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct EmoteSpan {
    pub start: u32,
    pub end: u32,
    pub emote_id: String,
    pub provider: String,
    pub url: String,
    #[serde(default)]
    pub zero_width: bool,
    /// Stacked bits total (stock BitsAmount when emotes.stackBits).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub bits_amount: Option<u32>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub bits_color: Option<String>,
    /// 7TV author display width (logical 1x pixels).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub display_width: Option<u16>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub display_height: Option<u16>,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct LinkSpan {
    pub start: u32,
    pub end: u32,
    pub url: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct MentionSpan {
    pub start: u32,
    pub end: u32,
    pub login: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct AutomodRange {
    pub start: u32,
    pub end: u32,
}

fn default_badge_source() -> String {
    "twitch".to_string()
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct Badge {
    pub set: String,
    pub version: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub url: Option<String>,
    #[serde(default = "default_badge_source")]
    pub source: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub tooltip: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct NickPaintStop {
    /// Position along gradient, 0..=10000 maps to 0.0..=1.0.
    pub at: u16,
    /// ARGB packed (7TV / Chatterino7).
    pub color: u32,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct NickPaintShadow {
    pub x_tenths: i32,
    pub y_tenths: i32,
    pub radius_tenths: i32,
    pub color: u32,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct NickPaint {
    pub id: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub name: Option<String>,
    pub angle: i32,
    pub repeat: bool,
    pub stops: Vec<NickPaintStop>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub color: Option<u32>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub shadow: Option<NickPaintShadow>,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Default)]
#[serde(rename_all = "camelCase")]
pub struct UsernoticeParams {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub source_msg_id: Option<String>,
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub is_free_trial: bool,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub display_name: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub login: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub user_id: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub color: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub plan: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub months: Option<u32>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub cumulative_months: Option<u32>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub multimonth_duration: Option<u32>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub multimonth_tenure: Option<u32>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub gift_months: Option<u32>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub sender_count: Option<u32>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub mass_gift_count: Option<u32>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub recipient_login: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub recipient_display_name: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub recipient_id: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub viewer_count: Option<u32>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub raid_login: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub raid_display_name: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub bits_threshold: Option<u32>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub ritual_name: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub category: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub value: Option<u32>,
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub anon: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(tag = "kind", rename_all = "camelCase")]
pub enum ChatEvent {
    #[serde(rename = "privmsg", rename_all = "camelCase")]
    Privmsg {
        id: String,
        timestamp_ms: u64,
        user_id: String,
        login: String,
        display_name: String,
        color: String,
        badges: Vec<Badge>,
        text: String,
        emote_spans: Vec<EmoteSpan>,
        #[serde(default, skip_serializing_if = "Vec::is_empty")]
        link_spans: Vec<LinkSpan>,
        #[serde(default, skip_serializing_if = "Vec::is_empty")]
        mention_spans: Vec<MentionSpan>,
        #[serde(skip_serializing_if = "Option::is_none")]
        bits: Option<u32>,
        #[serde(skip_serializing_if = "Option::is_none")]
        reply_to_id: Option<String>,
        #[serde(skip_serializing_if = "Option::is_none")]
        reply_to_login: Option<String>,
        /// Parent display-name for stripReplyMention (stock); not required by UI.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        reply_to_display_name: Option<String>,
        #[serde(skip_serializing_if = "Option::is_none")]
        reply_to_text: Option<String>,
        action: bool,
        /// IRC `first-msg=1`.
        #[serde(default, skip_serializing_if = "std::ops::Not::not")]
        first_msg: bool,
        /// Channel point redemption id.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        custom_reward_id: Option<String>,
        /// IRC `msg-id` tag (e.g. `highlighted-message`), not message `id`.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        system_msg_id: Option<String>,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        highlight_color: Option<String>,
        #[serde(default, skip_serializing_if = "std::ops::Not::not")]
        highlight_sound: bool,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        highlight_sound_path: Option<String>,
        #[serde(default, skip_serializing_if = "std::ops::Not::not")]
        highlight_flash: bool,
        #[serde(default, skip_serializing_if = "std::ops::Not::not")]
        whisper: bool,
        /// Soft-disabled (similar / R9K); Pixi overlay like MessageFlag::Disabled.
        #[serde(default, skip_serializing_if = "std::ops::Not::not")]
        disabled: bool,
        /// IRC `source-room-id` for shared chat messages.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        source_room_id: Option<String>,
        /// IRC `source-badges` tag (shared chat authority badges from source channel).
        #[serde(default, skip_serializing_if = "Vec::is_empty")]
        source_badges: Vec<Badge>,
        /// 7TV username paint (EventAPI); absent when none / disabled.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        paint: Option<NickPaint>,
    },
    #[serde(rename = "clearchat", rename_all = "camelCase")]
    Clearchat {
        id: String,
        timestamp_ms: u64,
        #[serde(skip_serializing_if = "Option::is_none")]
        target_login: Option<String>,
        #[serde(skip_serializing_if = "Option::is_none")]
        duration_sec: Option<u32>,
        /// Stacked CLEARCHAT count (stock Message::count).
        #[serde(
            default = "default_stack_count",
            skip_serializing_if = "stack_count_is_one"
        )]
        stack_count: u32,
        /// Shared-chat source channel login (`source_broadcaster` / shared_chat_*).
        #[serde(default, skip_serializing_if = "Option::is_none")]
        source_login: Option<String>,
        /// Moderator who issued the action (EventSub channel.moderate).
        #[serde(default, skip_serializing_if = "Option::is_none")]
        moderator_login: Option<String>,
    },
    #[serde(rename = "clearmsg", rename_all = "camelCase")]
    Clearmsg {
        id: String,
        timestamp_ms: u64,
        target_id: String,
    },
    #[serde(rename = "usernotice", rename_all = "camelCase")]
    Usernotice {
        id: String,
        timestamp_ms: u64,
        system_text: String,
        #[serde(skip_serializing_if = "Option::is_none")]
        login: Option<String>,
        /// IRC `msg-id` (sub / resub / subgift / …).
        #[serde(default, skip_serializing_if = "Option::is_none")]
        msg_id: Option<String>,
        /// Parsed `msg-param-*` for localized system lines.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        params: Option<UsernoticeParams>,
        #[serde(skip_serializing_if = "Option::is_none")]
        privmsg: Option<Box<ChatEvent>>,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        highlight_color: Option<String>,
        #[serde(default, skip_serializing_if = "std::ops::Not::not")]
        highlight_sound: bool,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        highlight_sound_path: Option<String>,
        #[serde(default, skip_serializing_if = "std::ops::Not::not")]
        highlight_flash: bool,
    },
    #[serde(rename = "roomstate", rename_all = "camelCase")]
    Roomstate {
        id: String,
        timestamp_ms: u64,
        /// Absent tag → None (partial ROOMSTATE).
        #[serde(default, skip_serializing_if = "Option::is_none")]
        emote_only: Option<bool>,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        subs_only: Option<bool>,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        slow_sec: Option<u32>,
        /// Twitch minutes; `-1` = off. Absent → None.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        followers_only: Option<i32>,
    },
    /// USERSTATE: not shown in scrollback; clears send-wait when high rate limit.
    #[serde(rename = "userstate", rename_all = "camelCase")]
    Userstate {
        id: String,
        timestamp_ms: u64,
        badges: Vec<Badge>,
        /// Twitch `mod=1` tag (badges sometimes omit moderator).
        #[serde(default)]
        is_mod_tag: bool,
        /// Self profile cache source for local echo (Twitch не эхает свой PRIVMSG).
        #[serde(default, skip_serializing_if = "Option::is_none")]
        display_name: Option<String>,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        color: Option<String>,
    },
    #[serde(rename = "notice", rename_all = "camelCase")]
    Notice {
        id: String,
        timestamp_ms: u64,
        text: String,
        /// IRC `msg-id` (e.g. `msg_timedout`).
        #[serde(default, skip_serializing_if = "Option::is_none")]
        msg_id: Option<String>,
        /// Remaining timeout seconds when `msg_id` is `msg_timedout`.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        timeout_remaining_sec: Option<u32>,
    },
    #[serde(rename = "automodHeld", rename_all = "camelCase")]
    AutomodHeld {
        id: String,
        timestamp_ms: u64,
        message_id: String,
        channel_id: String,
        author_user_id: String,
        author_login: String,
        author_display_name: String,
        text: String,
        #[serde(default, skip_serializing_if = "Vec::is_empty")]
        caught_ranges: Vec<AutomodRange>,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        reason: Option<String>,
        status: String,
    },
    #[serde(rename = "automodStatus", rename_all = "camelCase")]
    AutomodStatus {
        id: String,
        timestamp_ms: u64,
        target_id: String,
        status: String,
    },
    /// Low Trust restricted-user header (EventSub suspicious_user.message).
    #[serde(rename = "lowTrustHeader", rename_all = "camelCase")]
    LowTrustHeader {
        id: String,
        timestamp_ms: u64,
        /// `restricted` | `monitored`
        status: String,
        /// Detail after "Suspicious User:" (e.g. "Restricted. Detected as likely ban evader").
        detail: String,
    },
    /// Low Trust restricted-user message body.
    #[serde(rename = "lowTrustMessage", rename_all = "camelCase")]
    LowTrustMessage {
        id: String,
        timestamp_ms: u64,
        message_id: String,
        user_id: String,
        login: String,
        display_name: String,
        text: String,
        /// `restricted` | `monitored`
        status: String,
        channel_login: String,
        #[serde(default, skip_serializing_if = "Vec::is_empty")]
        link_spans: Vec<LinkSpan>,
        #[serde(default, skip_serializing_if = "Vec::is_empty")]
        mention_spans: Vec<MentionSpan>,
    },
}

fn default_stack_count() -> u32 {
    1
}

fn stack_count_is_one(count: &u32) -> bool {
    *count <= 1
}

impl ChatEvent {
    pub fn id(&self) -> &str {
        match self {
            ChatEvent::Privmsg { id, .. }
            | ChatEvent::Clearchat { id, .. }
            | ChatEvent::Clearmsg { id, .. }
            | ChatEvent::Usernotice { id, .. }
            | ChatEvent::Roomstate { id, .. }
            | ChatEvent::Userstate { id, .. }
            | ChatEvent::Notice { id, .. }
            | ChatEvent::AutomodHeld { id, .. }
            | ChatEvent::AutomodStatus { id, .. }
            | ChatEvent::LowTrustHeader { id, .. }
            | ChatEvent::LowTrustMessage { id, .. } => id,
        }
    }

    pub fn timestamp_ms(&self) -> u64 {
        match self {
            ChatEvent::Privmsg { timestamp_ms, .. }
            | ChatEvent::Clearchat { timestamp_ms, .. }
            | ChatEvent::Clearmsg { timestamp_ms, .. }
            | ChatEvent::Usernotice { timestamp_ms, .. }
            | ChatEvent::Roomstate { timestamp_ms, .. }
            | ChatEvent::Userstate { timestamp_ms, .. }
            | ChatEvent::Notice { timestamp_ms, .. }
            | ChatEvent::AutomodHeld { timestamp_ms, .. }
            | ChatEvent::AutomodStatus { timestamp_ms, .. }
            | ChatEvent::LowTrustHeader { timestamp_ms, .. }
            | ChatEvent::LowTrustMessage { timestamp_ms, .. } => *timestamp_ms,
        }
    }

    /// Id stored on the Pixi slot (USERNOTICE with body uses nested privmsg id).
    pub fn search_jump_id(&self) -> &str {
        match self {
            ChatEvent::Usernotice {
                privmsg: Some(inner),
                ..
            } => match inner.as_ref() {
                ChatEvent::Privmsg { id, .. } => id,
                _ => self.id(),
            },
            _ => self.id(),
        }
    }

    /// Haystack for Chatterino-style substring search (case folded by caller).
    pub fn matches_substring(&self, needle_lower: &str) -> bool {
        if needle_lower.is_empty() {
            return false;
        }
        match self {
            ChatEvent::Privmsg {
                login,
                display_name,
                text,
                reply_to_login,
                reply_to_text,
                ..
            } => {
                contains_ci(login, needle_lower)
                    || contains_ci(display_name, needle_lower)
                    || contains_ci(text, needle_lower)
                    || reply_to_login
                        .as_deref()
                        .is_some_and(|v| contains_ci(v, needle_lower))
                    || reply_to_text
                        .as_deref()
                        .is_some_and(|v| contains_ci(v, needle_lower))
            }
            ChatEvent::Usernotice {
                system_text,
                login,
                privmsg,
                ..
            } => {
                contains_ci(system_text, needle_lower)
                    || login
                        .as_deref()
                        .is_some_and(|v| contains_ci(v, needle_lower))
                    || privmsg
                        .as_ref()
                        .is_some_and(|inner| inner.matches_substring(needle_lower))
            }
            ChatEvent::Notice { text, .. } => contains_ci(text, needle_lower),
            ChatEvent::AutomodHeld {
                author_login,
                author_display_name,
                text,
                reason,
                status,
                ..
            } => {
                contains_ci(author_login, needle_lower)
                    || contains_ci(author_display_name, needle_lower)
                    || contains_ci(text, needle_lower)
                    || reason
                        .as_deref()
                        .is_some_and(|v| contains_ci(v, needle_lower))
                    || contains_ci(status, needle_lower)
            }
            ChatEvent::LowTrustHeader { detail, status, .. } => {
                contains_ci(detail, needle_lower)
                    || contains_ci(status, needle_lower)
                    || contains_ci("suspicious user", needle_lower)
            }
            ChatEvent::LowTrustMessage {
                login,
                display_name,
                text,
                status,
                ..
            } => {
                contains_ci(login, needle_lower)
                    || contains_ci(display_name, needle_lower)
                    || contains_ci(text, needle_lower)
                    || contains_ci(status, needle_lower)
            }
            ChatEvent::Clearchat { target_login, .. } => target_login
                .as_deref()
                .is_some_and(|v| contains_ci(v, needle_lower)),
            ChatEvent::Roomstate {
                emote_only,
                subs_only,
                slow_sec,
                followers_only,
                ..
            } => contains_ci(
                &roomstate_text(*emote_only, *subs_only, *slow_sec, *followers_only),
                needle_lower,
            ),
            ChatEvent::Clearmsg { .. } => false,
            ChatEvent::Userstate { .. } => false,
            ChatEvent::AutomodStatus { .. } => false,
        }
    }
}

fn contains_ci(hay: &str, needle_lower: &str) -> bool {
    hay.to_lowercase().contains(needle_lower)
}

fn roomstate_text(
    emote_only: Option<bool>,
    subs_only: Option<bool>,
    slow_sec: Option<u32>,
    followers_only: Option<i32>,
) -> String {
    format!(
        "emote:{emote_only:?} subs:{subs_only:?} slow:{slow_sec:?} followers:{followers_only:?}"
    )
}

/// Row for SearchPopup-like UI (Chatterino ChannelView filter result).
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct SearchHit {
    pub id: String,
    pub timestamp_ms: u64,
    pub nick: String,
    pub login: String,
    pub text: String,
    pub color: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub clear_login: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub clear_duration_sec: Option<u64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub clear_stack_count: Option<u32>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub clear_source_login: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub clear_moderator_login: Option<String>,
}

impl ChatEvent {
    pub fn to_search_hit(&self) -> SearchHit {
        match self {
            ChatEvent::Privmsg {
                timestamp_ms,
                login,
                display_name,
                text,
                color,
                ..
            } => SearchHit {
                id: self.search_jump_id().to_string(),
                timestamp_ms: *timestamp_ms,
                nick: display_name.clone(),
                login: login.clone(),
                text: text.clone(),
                color: color.clone(),
                clear_login: None,
                clear_duration_sec: None,
                clear_stack_count: None,
                clear_source_login: None,
                clear_moderator_login: None,
            },
            ChatEvent::Usernotice {
                timestamp_ms,
                system_text,
                login,
                privmsg,
                ..
            } => {
                if let Some(inner) = privmsg {
                    if let ChatEvent::Privmsg {
                        login: pl,
                        display_name,
                        text,
                        color,
                        timestamp_ms: pts,
                        ..
                    } = inner.as_ref()
                    {
                        return SearchHit {
                            id: self.search_jump_id().to_string(),
                            timestamp_ms: *pts,
                            nick: display_name.clone(),
                            login: pl.clone(),
                            text: format!("{system_text} {text}"),
                            color: color.clone(),
                            clear_login: None,
                            clear_duration_sec: None,
                            clear_stack_count: None,
                            clear_source_login: None,
                            clear_moderator_login: None,
                        };
                    }
                }
                SearchHit {
                    id: self.search_jump_id().to_string(),
                    timestamp_ms: *timestamp_ms,
                    nick: "*".into(),
                    login: login.clone().unwrap_or_default(),
                    text: system_text.clone(),
                    color: "#adadc0".into(),
                    clear_login: None,
                    clear_duration_sec: None,
                    clear_stack_count: None,
                    clear_source_login: None,
                    clear_moderator_login: None,
                }
            }
            ChatEvent::Notice {
                timestamp_ms, text, ..
            } => SearchHit {
                id: self.search_jump_id().to_string(),
                timestamp_ms: *timestamp_ms,
                nick: "*".into(),
                login: String::new(),
                text: text.clone(),
                color: "#adadc0".into(),
                clear_login: None,
                clear_duration_sec: None,
                clear_stack_count: None,
                clear_source_login: None,
                clear_moderator_login: None,
            },
            ChatEvent::AutomodHeld {
                timestamp_ms,
                author_login,
                author_display_name,
                text,
                ..
            } => SearchHit {
                id: self.search_jump_id().to_string(),
                timestamp_ms: *timestamp_ms,
                nick: author_display_name.clone(),
                login: author_login.clone(),
                text: text.clone(),
                color: "#00ad33".into(),
                clear_login: None,
                clear_duration_sec: None,
                clear_stack_count: None,
                clear_source_login: None,
                clear_moderator_login: None,
            },
            ChatEvent::Clearchat {
                timestamp_ms,
                target_login,
                duration_sec,
                stack_count,
                source_login,
                moderator_login,
                ..
            } => {
                let text = super::clearchat_text::clearchat_text_en(
                    target_login.as_deref(),
                    duration_sec.map(u64::from),
                    *stack_count,
                    source_login.as_deref(),
                    moderator_login.as_deref(),
                );
                SearchHit {
                    id: self.search_jump_id().to_string(),
                    timestamp_ms: *timestamp_ms,
                    nick: "*".into(),
                    login: target_login.clone().unwrap_or_default(),
                    text,
                    color: "#adadc0".into(),
                    clear_login: target_login.clone(),
                    clear_duration_sec: duration_sec.map(u64::from),
                    clear_stack_count: Some(*stack_count),
                    clear_source_login: source_login.clone(),
                    clear_moderator_login: moderator_login.clone(),
                }
            }
            ChatEvent::Roomstate {
                timestamp_ms,
                emote_only,
                subs_only,
                slow_sec,
                followers_only,
                ..
            } => SearchHit {
                id: self.search_jump_id().to_string(),
                timestamp_ms: *timestamp_ms,
                nick: "*".into(),
                login: String::new(),
                text: roomstate_text(*emote_only, *subs_only, *slow_sec, *followers_only),
                color: "#adadc0".into(),
                clear_login: None,
                clear_duration_sec: None,
                clear_stack_count: None,
                clear_source_login: None,
                clear_moderator_login: None,
            },
            ChatEvent::Clearmsg { .. } => SearchHit {
                id: self.search_jump_id().to_string(),
                timestamp_ms: 0,
                nick: "*".into(),
                login: String::new(),
                text: String::new(),
                color: "#adadc0".into(),
                clear_login: None,
                clear_duration_sec: None,
                clear_stack_count: None,
                clear_source_login: None,
                clear_moderator_login: None,
            },
            ChatEvent::Userstate { timestamp_ms, .. } => SearchHit {
                id: self.search_jump_id().to_string(),
                timestamp_ms: *timestamp_ms,
                nick: "*".into(),
                login: String::new(),
                text: String::new(),
                color: "#adadc0".into(),
                clear_login: None,
                clear_duration_sec: None,
                clear_stack_count: None,
                clear_source_login: None,
                clear_moderator_login: None,
            },
            ChatEvent::AutomodStatus { timestamp_ms, .. } => SearchHit {
                id: self.search_jump_id().to_string(),
                timestamp_ms: *timestamp_ms,
                nick: "*".into(),
                login: String::new(),
                text: String::new(),
                color: "#adadc0".into(),
                clear_login: None,
                clear_duration_sec: None,
                clear_stack_count: None,
                clear_source_login: None,
                clear_moderator_login: None,
            },
            ChatEvent::LowTrustHeader {
                timestamp_ms,
                detail,
                ..
            } => SearchHit {
                id: self.search_jump_id().to_string(),
                timestamp_ms: *timestamp_ms,
                nick: "Suspicious User".into(),
                login: String::new(),
                text: detail.clone(),
                color: "#0000ff".into(),
                clear_login: None,
                clear_duration_sec: None,
                clear_stack_count: None,
                clear_source_login: None,
                clear_moderator_login: None,
            },
            ChatEvent::LowTrustMessage {
                timestamp_ms,
                login,
                display_name,
                text,
                ..
            } => SearchHit {
                id: self.search_jump_id().to_string(),
                timestamp_ms: *timestamp_ms,
                nick: display_name.clone(),
                login: login.clone(),
                text: text.clone(),
                color: "#adadc0".into(),
                clear_login: None,
                clear_duration_sec: None,
                clear_stack_count: None,
                clear_source_login: None,
                clear_moderator_login: None,
            },
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn privmsg_json_uses_camel_case_fields() {
        let event = ChatEvent::Privmsg {
            id: "1".into(),
            timestamp_ms: 10,
            user_id: "9".into(),
            login: "ann".into(),
            display_name: "Ann".into(),
            color: "#fff".into(),
            badges: vec![Badge {
                set: "moderator".into(),
                version: "1".into(),
                url: None,
                source: "twitch".into(),
                tooltip: None,
            }],
            text: "hi".into(),
            emote_spans: vec![EmoteSpan {
                start: 0,
                end: 2,
                emote_id: "25".into(),
                provider: "twitch".into(),
                url: "https://static-cdn.jtvnw.net/x".into(),
                zero_width: false,
                bits_amount: None,
                bits_color: None,
                display_width: None,
                display_height: None,
            }],
            link_spans: vec![],
            mention_spans: vec![],
            bits: None,
            reply_to_id: None,
            reply_to_login: None,
            reply_to_display_name: None,
            reply_to_text: None,
            action: false,
            first_msg: false,
            custom_reward_id: None,
            system_msg_id: None,
            highlight_color: None,
            highlight_sound: false,
            highlight_sound_path: None,
            highlight_flash: false,
            whisper: false,
            disabled: false,
            source_room_id: None,
            source_badges: vec![],
            paint: None,
        };
        let v = serde_json::to_value(&event).unwrap();
        assert_eq!(v["kind"], "privmsg");
        assert_eq!(v["timestampMs"], 10);
        assert_eq!(v["userId"], "9");
        assert_eq!(v["displayName"], "Ann");
        assert!(
            v.get("emoteSpans").is_some(),
            "wire key emoteSpans, got {v}"
        );
        assert!(v.get("emote_spans").is_none());
        assert_eq!(v["emoteSpans"][0]["emoteId"], "25");
        assert_eq!(v["emoteSpans"][0]["zeroWidth"], false);
        assert_eq!(v["badges"][0]["set"], "moderator");
        assert!(v.get("highlightColor").is_none());
        let room = serde_json::to_value(&ChatEvent::Roomstate {
            id: "r".into(),
            timestamp_ms: 11,
            emote_only: Some(true),
            subs_only: Some(false),
            slow_sec: Some(5),
            followers_only: Some(-1),
        })
        .unwrap();
        assert_eq!(room["timestampMs"], 11);
        assert_eq!(room["emoteOnly"], true);
        assert_eq!(room["slowSec"], 5);
        assert_eq!(room["followersOnly"], -1);
    }
}
