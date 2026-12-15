use chrono::{DateTime, Utc};

pub struct PlayerReplayModel {
    pub uuid: String,
    pub replay_uuid: String,
    pub player_uuid: String,
    pub last_seen_at: Option<DateTime<Utc>>
}
