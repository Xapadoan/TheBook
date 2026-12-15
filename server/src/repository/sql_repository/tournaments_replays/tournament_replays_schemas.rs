use uuid::Uuid;

pub struct CreateTournamentReplaySchema {
    pub uuid: Uuid,
    pub tournament_uuid: Uuid,
}
impl CreateTournamentReplaySchema {
    pub fn new(uuid: Uuid, tournament_uuid: Uuid) -> Self {
        Self {
            uuid,
            tournament_uuid,
        }
    }
}