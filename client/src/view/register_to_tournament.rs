use ratatui::DefaultTerminal;
use ratatui::widgets::Paragraph;
use shared::auth::Session;
use shared::equipment::weapon::OptionalMutableWeapon;
use shared::health::{IsDead, IsUnconscious};
use shared::name::Name;
use shared::player::Player;
use shared::tournament::contestant::TournamentContestant;
use shared::tournament::Tournament;
use shared::unique_entity::UniqueEntity;
use shared::warrior::{Warrior, WarriorCollection};
use uuid::Uuid;

use crate::fetcher::ApiFetcher;
use crate::prompt::{carrousel, yes_no_prompt};
use crate::widget::WarriorWidget;

use super::ViewError;

pub fn register_to_tournament(session: &Session, terminal: &mut DefaultTerminal) -> Result<(), ViewError> {
    let fetcher = ApiFetcher::new(session);
    let player: Player = fetcher.get("/player")?;
    let tournament: Tournament = fetcher.get("/tournaments/playable")?;

    let send_warriors: bool;
    loop {
		terminal.draw(|_| {})?;
        if let Some(input) = yes_no_prompt(
            terminal.get_frame().buffer_mut(),
            &format!("A tournament, the {} will start soon, do you want to send warriors ?", tournament.name()),
        )? {
            send_warriors = input;
            break;
        }
    }
    if !send_warriors {
        return Ok(());
    }

    let warriors: Vec<&Warrior> = player.warriors()
        .iter()
        .filter(|w| w.current_tournament().is_none() && !w.is_dead() && !w.is_unconscious() && w.weapon().is_some())
        .collect();
    let cards: Vec<WarriorWidget<'_>> = warriors.iter()
        .map(|warrior| { WarriorWidget::new(warrior) })
        .collect();
    let options: Vec<&WarriorWidget<'_>> = cards.iter().collect();
    let mut current_index: usize = 0;

    let mut warrior = None;
    loop {
        terminal.draw(|_| {})?;
        if let Some(ok) = carrousel(
            terminal.get_frame().buffer_mut(),
            "Select a warrior:",
            &options,
            &mut current_index,
        )? {
            if ok {
                warrior = warriors.get(current_index);
            }
            break;
        }
    }
    if warrior.is_none() {
        return Ok(())
    }
    let warrior = warrior.unwrap();
    fetcher.patch::<Vec<Uuid>, ()>(
        format!("/player/tournaments/{}/register", tournament.uuid().to_string()).as_str(),
        vec![warrior.uuid().clone()],
    )?;

	let confirmation = Paragraph::new(
    	format!("{} registers for {}", warrior.name(), tournament.name()),
	);
	terminal.draw(|frame| { frame.render_widget(confirmation, frame.area().clone());})?;

    Ok(())
}
