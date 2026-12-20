use ratatui::DefaultTerminal;
use shared::auth::Session;
use shared::tournament::contestant::TournamentContestant;
use shared::unique_entity::UniqueEntity;
use shared::warrior::Warrior;

use crate::fetcher::ApiFetcher;
use crate::prompt::carrousel;
use crate::widget::WarriorWidget;

use super::super::ViewError;
use super::edit_warrior_view::edit_warrior_view;

pub fn warriors_main_view(session: &Session, terminal: &mut DefaultTerminal) -> Result<(), ViewError> {
    let fetcher = ApiFetcher::new(session);
    let warriors: Vec<Warrior> = fetcher.get("/player/warriors")?;
    let warriors: Vec<&Warrior> = warriors
        .iter()
        .filter(|w| w.current_tournament().is_none())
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
        return Ok(());
    }
    let warrior = warrior.unwrap();
    edit_warrior_view(warrior.uuid(), session, terminal)?;
    warriors_main_view(session, terminal)
}
