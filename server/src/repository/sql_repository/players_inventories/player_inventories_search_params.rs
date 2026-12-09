use uuid::Uuid;

#[derive(Debug)]
pub struct PlayerInventoriesSearchParams {
    pub player_uuids: Vec<Uuid>
}

impl PlayerInventoriesSearchParams {
    pub fn has_filters(&self) -> bool {
        return !self.player_uuids.is_empty();
    }
}