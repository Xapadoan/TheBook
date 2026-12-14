use uuid::Uuid;

pub struct PlayersReplaysSearchParams {
    pub player_uuids: Option<Vec<Uuid>>,
    pub replay_uuids: Option<Vec<Uuid>>,
    pub already_seen: Option<bool>
}
impl PlayersReplaysSearchParams {
    pub fn has_filters(&self) -> bool {
        if let Some(uuids) = self.player_uuids.as_ref() {
            return !uuids.is_empty();
        }
        if let Some(uuids) = self.replay_uuids.as_ref() {
            return !uuids.is_empty();
        }
        if self.already_seen.is_some() {
            return true
        }

        return false
    }

    pub fn new(
        player_uuids: Option<Vec<Uuid>>,
        replay_uuids: Option<Vec<Uuid>>,
        already_seen: Option<bool>,
    ) -> Self {
        Self {
            player_uuids,
            replay_uuids,
            already_seen,
        }
    }
}