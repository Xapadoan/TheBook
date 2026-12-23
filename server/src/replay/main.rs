use uuid::Uuid;

const REPLAY_ROOT_DIR: &'static str = "data/replays";

#[derive(Debug, Clone)]
pub struct Replay {
    uuid: Uuid,
}

impl Replay {
    pub fn new(uuid: Uuid) -> Self {
        Self {
            uuid
        }
    }

    pub fn uuid(&self) -> &Uuid {
        &self.uuid
    }

    pub fn root_dir() -> &'static str {
        REPLAY_ROOT_DIR
    }
}