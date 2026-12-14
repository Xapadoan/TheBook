use std::collections::HashMap;

use rand::Rng;
use shared::experience::GainExperience;
use shared::inventory::Inventory;
use shared::tournament::{Fighter, Tournament, TournamentError};
use shared::unique_entity::UniqueEntity;
use shared::warrior::Warrior;
use shared::warrior::body::HasBody;
use sqlx::{MySql, Transaction};
use uuid::Uuid;

use crate::replay::{
    FightReplayBuilder,
    FightReplayBuilderError,
    RoundReplayBuilder,
    RoundReplayBuilderError,
    TournamentReplayBuilder,
    TournamentReplayBuilderError,
};
use crate::repository::sql_repository::RepositoryReadTrx;
use crate::repository::sql_repository::bodies::{BodyModel, UpdateBodySchema};
use crate::repository::sql_repository::warriors::{UpdateWarriorSchema, WarriorFinalModel};
use crate::repository::{RepositoryError, sql_repository::RepositoryUpdateTrx};
use crate::tournament::manager::TournamentManagerError;

use super::fight::{Fight, FightError};
use super::fight_reward::FightReward;

/**
 * TODO: This is super weird, we should just make a new struct TournamentAutoRunner
 * and make it implement the functions in AutoTournament trait.
 * 
 * It could store a single transaction.
 */

impl From<RepositoryError> for TournamentError {
    fn from(value: RepositoryError) -> Self {
        Self::new(format!("Tournament Repository Error:\n{value}"))
    }
}

impl From<FightError> for TournamentError {
    fn from(value: FightError) -> Self {
        Self::new(format!("Fight Error:\n{value}"))
    }
}

impl From<RoundReplayBuilderError> for TournamentError {
    fn from(value: RoundReplayBuilderError) -> Self {
        Self::new(format!("Round Replay Builder Error:\n{value}"))
    }
}

impl From<FightReplayBuilderError> for TournamentError {
    fn from(value: FightReplayBuilderError) -> Self {
        Self::new(format!("Fight Replay Builder Error:\n{value}"))
    }
}

impl From<TournamentReplayBuilderError> for TournamentError {
    fn from(value: TournamentReplayBuilderError) -> Self {
        Self::new(format!("Fight Replay Builder Error:\n{value}"))
    }
}

pub trait AutoTournament {
    fn gen_random_pairs(&mut self, remaining_contestants_ids: &mut Vec<Uuid>) -> Vec<(Uuid, Uuid)>;
    async fn auto<'a, W, B>(&mut self, warriors_repo: &W, bodies_repo: &B, trx: &mut Transaction<'a, MySql>) -> Result<(), TournamentManagerError>
        where
            W: RepositoryReadTrx<WarriorFinalModel> +
                RepositoryUpdateTrx<WarriorFinalModel, UpdateWarriorSchema>,
            B: RepositoryUpdateTrx<BodyModel, UpdateBodySchema>;
}

impl AutoTournament for Tournament {
    fn gen_random_pairs(&mut self, remaining_contestants_ids: &mut Vec<Uuid>) -> Vec<(Uuid, Uuid)> {
        let mut count = remaining_contestants_ids.len();
        let nb_fights = count / 2;

        let mut pairs: Vec<(Uuid, Uuid)> = vec![];
        let mut i = 0;
        while i < nb_fights {
            let random_index = rand::thread_rng().gen_range(0..count);
            let blue_corner = remaining_contestants_ids.swap_remove(random_index);
            count -= 1;
            let random_index = rand::thread_rng().gen_range(0..count);
            let red_corner = remaining_contestants_ids.swap_remove(random_index);
            count -= 1;
            pairs.push((red_corner, blue_corner));
            i += 1;
        }
        pairs
    }

    async fn auto<'a, W, B>(&mut self, warriors_repo: &W, bodies_repo: &B, trx: &mut Transaction<'a, MySql>) -> Result<(), TournamentManagerError>
    where
        W: RepositoryReadTrx<WarriorFinalModel> +
            RepositoryUpdateTrx<WarriorFinalModel, UpdateWarriorSchema>,
        B: RepositoryUpdateTrx<BodyModel, UpdateBodySchema>
    {
        eprintln!("[DEBUG] Starting tournament {}", self.uuid());
        let tournament_replay_builder = TournamentReplayBuilder::build()?;
        tournament_replay_builder.write_tournament_init_state(&self, trx).await?;
        let mut round_index = 0;
        let mut remaining_contestants_ids = self.contestants_ids();
        while remaining_contestants_ids.len() > 1 {
            let mut round_replay_builder = RoundReplayBuilder::build(
                tournament_replay_builder.replay_uuid(),
                round_index,
            )?;
            let pairs = self.gen_random_pairs(&mut remaining_contestants_ids);
            for pair in pairs {
                let mut fight_replay_builder = FightReplayBuilder::build(tournament_replay_builder.replay_uuid())?;
                let warrior1_model = warriors_repo.read_trx(&pair.0, trx).await?;
                let mut warrior1 = Warrior::try_from(warrior1_model)?;
                let warrior2_model = warriors_repo.read_trx(&pair.1, trx).await?;
                let mut warrior2 = Warrior::try_from(warrior2_model)?;
                fight_replay_builder.record_warriors_init_state(&warrior1, &warrior2).await?;
                let mut fighter1 = Fighter::from(&warrior1);
                let mut fighter2 = Fighter::from(&warrior2);
                eprintln!("[DEBUG] Starting fight {}", fight_replay_builder.replay_uuid());
                let result = Fight::auto(
                    &mut fight_replay_builder,
                    &mut fighter1,
                    &mut fighter2,
                )?;
                fight_replay_builder.write_turn_summaries()?;
                let inventory1 = fighter1.consume(&mut warrior1);
                let inventory2 = fighter2.consume(&mut warrior2);
                if let Some(winner_uuid) = result.winner() {
                    let mut fight_rewards = Inventory::new(
                        Uuid::new_v4(),
                        0,
                        HashMap::new()
                    );
                    fight_rewards.add_gold(self.fight_reward(round_index as usize));
                    if warrior1.uuid() == winner_uuid {
                        warrior1.gain_xp(20);
                        self.add_to_contestant_inventory(warrior1.uuid(), fight_rewards);
                    } else {
                        warrior2.gain_xp(20);
                        self.add_to_contestant_inventory(warrior2.uuid(), fight_rewards);
                    }
                    remaining_contestants_ids.push(winner_uuid.clone())
                }
                // Should move this to a private method
                println!("[DEBUG][AutoTournament.auto] saving warrior {warrior1:?}");
                self.add_to_contestant_inventory(warrior1.uuid(), inventory1);
                let warrior1_body_update_scheme = UpdateBodySchema::from(warrior1.body());
                println!("[DEBUG][AutoTournament.auto] using schema {warrior1_body_update_scheme:?}");
                bodies_repo.update_trx(warrior1.uuid(), &warrior1_body_update_scheme, trx).await?;
                let update_1 = UpdateWarriorSchema::from(&warrior1);
                warriors_repo.update_trx(&warrior1.uuid().clone(), &update_1, trx).await?;

                println!("[DEBUG][AutoTournament.auto] saving warrior {warrior2:?}");
                self.add_to_contestant_inventory(warrior2.uuid(), inventory2);
                let warrior2_body_update_scheme = UpdateBodySchema::from(warrior2.body());
                println!("[DEBUG][AutoTournament.auto] using schema {warrior2_body_update_scheme:?}");
                bodies_repo.update_trx(warrior2.uuid(), &warrior2_body_update_scheme, trx).await?;
                let update_2 = UpdateWarriorSchema::from(&warrior2);
                warriors_repo.update_trx(&warrior2.uuid().clone(), &update_2, trx).await?;

                round_replay_builder.push_summary(result);
            }
            round_replay_builder.write_summaries()?;
            round_index += 1;
        }
        eprintln!("[DEBUG] tournament {} done", self.uuid());
        Ok(())
    }
}
