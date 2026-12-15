use chrono::{DateTime, Utc};
use uuid::Uuid;

pub struct CreatePlayerReplaySchema {
    pub uuid: Uuid,
    pub replay_uuid: Uuid,
    pub player_uuid: Uuid,
}
impl CreatePlayerReplaySchema {
    pub fn new(replay_uuid: Uuid, player_uuid: Uuid) -> Self {
        Self {
            uuid: Uuid::new_v4(),
            replay_uuid,
            player_uuid
        }
    }
}

pub struct UpdatePlayerReplaySchema {
    pub last_seen_at: DateTime<Utc>
}
impl UpdatePlayerReplaySchema {
    pub fn new(last_seen_at: DateTime<Utc>) -> Self {
        Self { last_seen_at }
    }
}
