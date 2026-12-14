use std::collections::HashMap;

use shared::auth::Session;
use shared::health::IsDead;
use shared::name::Name;
use shared::player::Player;
use shared::replay::{FightReplay, FightReplaySummary};
use shared::tournament::Tournament;
use shared::unique_entity::UniqueEntity;
use shared::warrior::{Warrior, WarriorCollection};
use uuid::Uuid;

use crate::fetcher::{ApiFetcher, ToQueryString};
use crate::prompt::{prompt_bool, swap_select_with_keys};
use crate::show::ShowWarriorFightReplay;

use super::view_error::ViewError;

pub fn replays_view(session: &Session) -> Result<(), ViewError> {
    let fetcher = ApiFetcher::new(session);
    let player: Player = fetcher.get("/player")?;
    let replays_uuids: Vec<Uuid> = fetcher.get("/player/replays")?;
    for replay_uuid in replays_uuids {
        let tournament_replay: Tournament = fetcher.get(
            format!("/player/replays/{}", replay_uuid.to_string()).as_str()
        )?;
        let warriors_uuids = tournament_replay.contestants().get(player.uuid());
        if let None = warriors_uuids {
            continue;
        }
        let warriors_uuids = warriors_uuids.unwrap();
        let show_replay = prompt_bool(&format!(
            "The {} tournament ended, {} of your warriors were there do you want to see what happened ?",
            tournament_replay.name(),
            warriors_uuids.len(),
        ))?;
        if !show_replay {
            continue;
        }

        let mut warriors: Vec<&Warrior> = player.warriors()
            .iter()
            .filter(|w| warriors_uuids.contains(w.uuid()))
            .collect();
        'show_warrior: loop {
            let warrior = swap_select_with_keys(
                "Witch warrior's tournament do you want to replay ?",
                &mut warriors,
                |warrior: &Warrior| { warrior.name().to_string() }
            )?;
            if warrior.is_none() {
                break 'show_warrior;
            }
            let warrior = warrior.unwrap();
            let number_of_rounds = tournament_replay.number_of_rounds();
            show_warrior_tournament(&fetcher, &replay_uuid, warrior, number_of_rounds)?;
            fetcher.patch::<(), ()>(
                format!("/player/warriors/{}/remove-from-replay", warrior.uuid().to_string()).as_str(),
                (),
            )?;
        }
    }
    replace_dead_warriors(session)?;
    Ok(())
}

fn show_warrior_tournament(
    fetcher: &ApiFetcher,
    replay_uuid: &Uuid,
    warrior: &Warrior,
    number_of_rounds: usize,
) -> Result<(), ViewError> {
    let mut round_index: u8 = 0;
    let mut warrior_lost = false;
    while !warrior_lost && usize::from(round_index) < number_of_rounds {
        println!("Showing fight for round {} / {}", round_index + 1, number_of_rounds);
        let query = format!("warrior={}&round_index={round_index}", warrior.uuid().to_string());
        let fight_summary: FightReplaySummary = fetcher.get(
            format!("/replays/{replay_uuid}/fight-summary-for-warrior?{query}").as_str()
        )?;
        let prompt: String = if fight_summary.winner().is_some_and(|uuid| &uuid == warrior.uuid()) {
            format!(
                "{} won the {}th round, do you want to see a replay of the fight ?",
                warrior.name(),
                round_index + 1,
            )
        } else if fight_summary.winner().is_some_and(|uuid| &uuid != warrior.uuid()) {
            warrior_lost = true;
            format!(
                "{} lost the {}th round, do you want to see a replay of the fight ?",
                warrior.name(),
                round_index + 1,
            )
        } else {
            warrior_lost = true;
            format!(
                "Both warriors were eliminated during the {}th round, do you want to see a replay of the fight ?",
                round_index + 1,
            )
        };
        let show_fight_replay = prompt_bool(&prompt)?;
        if show_fight_replay {
            let path = format!("/replays/{replay_uuid}/fight?{}", fight_summary.to_query_string());
            let (
                fight_replay,
                (mut warrior1, mut warrior2),
            ): (FightReplay, (Warrior, Warrior)) = fetcher.get(&path)?;
            fight_replay.show_warrior_fight_replay((&mut warrior1, &mut warrior2), warrior.uuid());
        }
        round_index += 1;
    }
    Ok(())
}

fn replace_dead_warriors(session: &Session) -> Result<(), ViewError> {
    let fetcher = ApiFetcher::new(session);
    let player: Player = fetcher.get("/player")?;
    for warrior in player.warriors() {
        if warrior.is_dead() {
            fetcher.delete::<()>(
                format!("/player/warriors/{}", warrior.uuid().to_string()).as_str()
            )?;
            println!(
                "{} died during the last tournament, all his items have been sent to your inventory",
                warrior.name(),
            );
            let new_warrior: Warrior = fetcher.post("/player/warriors/random", ())?;
            println!("{} will join your team", new_warrior.name());
        }
    }
    Ok(())
}
