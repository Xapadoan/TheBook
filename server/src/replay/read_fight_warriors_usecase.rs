use futures::try_join;
use shared::{replay::FightReplaySummary, warrior::Warrior};

use crate::repository::{RepositoryError, RepositoryRead};

pub struct ReadFightWarriorsUsecase<'a, T: RepositoryRead<Warrior>> {
    repo: &'a T
}

impl<'a, T: RepositoryRead<Warrior>> ReadFightWarriorsUsecase<'a, T> {
    pub fn new(repo: &'a T) -> Self {
        Self { repo }
    }
    pub async fn exec(&self, fight_summary: &FightReplaySummary) -> Result<(Warrior, Warrior), RepositoryError> {
        try_join!(
            self.repo.read(fight_summary.blue_corner_uuid()),
            self.repo.read(fight_summary.red_corner_uuid()),
        )
    }
}
