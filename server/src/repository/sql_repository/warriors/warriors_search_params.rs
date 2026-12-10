use uuid::Uuid;

#[derive(Debug)]
pub struct WarriorsSearchParams {
    pub player_uuids: Vec<Uuid>
}

impl WarriorsSearchParams {
    pub fn has_filters(&self) -> bool {
        !self.player_uuids.is_empty()
    }
}