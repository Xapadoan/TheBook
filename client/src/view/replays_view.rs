use ratatui::DefaultTerminal;
use ratatui::buffer::Buffer;
use ratatui::crossterm::event;
use ratatui::layout::{Margin, Offset};
use ratatui::style::Style;
use ratatui::text::Text;
use ratatui::widgets::{Paragraph, Widget};
use uuid::Uuid;

use shared::auth::Session;
use shared::health::IsDead;
use shared::name::Name;
use shared::player::Player;
use shared::replay::{FightReplay, FightReplaySummary};
use shared::tournament::Tournament;
use shared::unique_entity::UniqueEntity;
use shared::warrior::{Warrior, WarriorCollection};

use crate::fetcher::{ApiFetcher, ToQueryString};
use crate::prompt::{input, select};
use crate::show::ShowWarriorFightReplay;
use crate::widget::MainBlock;

use super::view_error::ViewError;

pub fn replays_view(session: &Session, terminal: &mut DefaultTerminal) -> Result<(), ViewError> {
    let main_block = MainBlock::new("Replays");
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
        let mut user_input = String::from("");
        loop {
            terminal.draw(|_| {})?;
            if input(
                terminal.current_buffer_mut(),
                &format!("The {} ended, {} of your warriors were there. Do you want to see what happened ?", tournament_replay.name(), warriors_uuids.len()),
                &mut user_input,
            )? {
                if user_input.to_lowercase().starts_with('y') {
                    break;
                } else if user_input.to_lowercase().starts_with('n') {
                    break;
                } else {
                    user_input = String::from("");
                }
            }
        }
        let show_replay = user_input.to_lowercase().starts_with('y');
        if !show_replay {
            continue;
        }

        let mut warriors: Vec<&Warrior> = player.warriors()
            .iter()
            .filter(|w| warriors_uuids.contains(w.uuid()))
            .collect();
        while warriors.len() > 0 {
    		let options: Vec<&str> = warriors.iter().map(|w| { w.name() }).collect();
        	let mut selection: usize = 0;
        	let mut buf = Buffer::empty(
        	    terminal.get_frame().area().clone().inner(Margin::new(1, 1)),
        	);
        	'select: loop {
            	terminal.draw(|frame| {
             		frame.buffer_mut().merge(&buf);
              		frame.render_widget(&main_block, frame.area());
            	})?;

	            if select(
	                &mut buf,
	                "Select a warrior you want to watch",
	                &mut selection,
	                &options,
	                |o| { o.to_string() },
	            ) ? {
	                break 'select;
	            }
	        }

	        if let None = warriors.get(selection) {
	            return Ok(());
	        }
	        let warrior = warriors.remove(selection);
	        let number_of_rounds = tournament_replay.number_of_rounds();

	        show_warrior_tournament(&fetcher, &replay_uuid, warrior, number_of_rounds, terminal)?;
	        fetcher.patch::<(), ()>(
	            format!("/player/warriors/{}/remove-from-replay", warrior.uuid().to_string()).as_str(),
	            (),
	        )?;
	    }
    }
    replace_dead_warriors(session, terminal)?;
    Ok(())
}

fn show_warrior_tournament(
    fetcher: &ApiFetcher,
    replay_uuid: &Uuid,
    warrior: &Warrior,
    number_of_rounds: usize,
    terminal: &mut DefaultTerminal,
) -> Result<(), ViewError> {
    let mut round_index: u8 = 0;
    let mut warrior_lost = false;
    let main_block = MainBlock::new(&format!("Round {}", round_index + 1));
    while !warrior_lost && usize::from(round_index) < number_of_rounds {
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
        let mut show_replay = false;
        let mut user_input = String::from("");
        let mut buf = Buffer::empty(terminal.get_frame().area().clone().inner(Margin { horizontal: 1, vertical: 1 }));
        'user_input: loop {
            terminal.draw(|frame| {
                frame.buffer_mut().merge(&buf);
                frame.render_widget(&main_block, frame.area());
            })?;
            if input(&mut buf, &prompt, &mut user_input)? {
                if user_input.to_lowercase().starts_with('y') {
                    show_replay = true;
                    break 'user_input;
                } else if user_input.to_lowercase().starts_with('n') {
                    break 'user_input;
                } else {
                    user_input = String::from("");
                }
            }
        }
        if show_replay {
            let path = format!("/replays/{replay_uuid}/fight?{}", fight_summary.to_query_string());
            let (
                fight_replay,
                (mut warrior1, mut warrior2),
            ): (FightReplay, (Warrior, Warrior)) = fetcher.get(&path)?;
            fight_replay.show_warrior_fight_replay((&mut warrior1, &mut warrior2), warrior.uuid(), terminal)?;
        }
        round_index += 1;
    }
    Ok(())
}

fn replace_dead_warriors(session: &Session, terminal: &mut DefaultTerminal) -> Result<(), ViewError> {
    let fetcher = ApiFetcher::new(session);
    let player: Player = fetcher.get("/player")?;
    let main_block = MainBlock::new("Sorry for your losses");
    for warrior in player.warriors() {
        if warrior.is_dead() {
            fetcher.delete::<()>(
                format!("/player/warriors/{}", warrior.uuid().to_string()).as_str()
            )?;
            let paragraph = Paragraph::new(Text::styled(
                format!("{} died during the last tournament, all his items have been sent to your inventory", warrior.name()),
                Style::default(),
            ));
            paragraph.render(
                terminal.get_frame().area().clone().offset(Offset::new(3, 3)),
                terminal.get_frame().buffer_mut(),
            );
            let new_warrior: Warrior = fetcher.post("/player/warriors/random", ())?;
            let paragraph = Paragraph::new(
                Text::styled(format!("{} will join your team", new_warrior.name()),
                Style::default(),
            ));
            paragraph.render(
                terminal.get_frame().area().clone().offset(Offset::new(3, 4)),
                terminal.get_frame().buffer_mut(),
            );
            terminal.draw(|frame| {
                frame.render_widget(&main_block, frame.area());
            })?;
            event::read()?;
        }
    }
    Ok(())
}
