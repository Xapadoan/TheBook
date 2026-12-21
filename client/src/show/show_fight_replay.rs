use ratatui::DefaultTerminal;
use ratatui::crossterm::event;
use ratatui::layout::Margin;
use ratatui::text::Line;
use ratatui::widgets::{Block, Paragraph};
use shared::inventory::HasInventory;
use shared::replay::FightReplay;
use shared::tournament::Fighter;
use shared::unique_entity::UniqueEntity;
use shared::warrior::Warrior;
use uuid::Uuid;

use crate::prompt::poll_key_press;
use crate::show::ShowSelf;
use crate::view::ViewError;
use crate::widget::{MainBlock, TurnSummaryWidget};

pub trait ShowWarriorFightReplay {
    fn show_warrior_fight_replay(
        &self,
        warriors: (&mut Warrior, &mut Warrior),
        warrior_uuid: &Uuid,
        terminal: &mut DefaultTerminal
    ) -> Result<(), ViewError>;
}

impl ShowWarriorFightReplay for FightReplay {
    fn show_warrior_fight_replay(
        &self,
        warriors: (&mut Warrior, &mut Warrior),
        warrior_uuid: &Uuid,
        terminal: &mut DefaultTerminal
    ) -> Result<(), ViewError> {
        let (blue_corner_warrior, red_corner_warrior) = get_corners(self, warriors);
        let mut blue_corner = Fighter::from(&*blue_corner_warrior);
        let mut red_corner = Fighter::from(&*red_corner_warrior);
        let mut i = 0;
        while i < self.turn_summaries().len() {
            let main_block = MainBlock::new(&format!(" Turn {} / {}", i + 1, self.turn_summaries().len()));
            let summary = TurnSummaryWidget::new(&self.turn_summaries()[i], &mut red_corner, &mut blue_corner);
            terminal.draw(|frame| {
                frame.render_widget(&main_block, frame.area());
                frame.render_widget(summary, frame.area().inner(Margin::new(3, 2)));
            })?;

            while let None = poll_key_press()? {}
            i += 1;
        }

        if blue_corner.uuid() == warrior_uuid {
            dropped_items_views(&blue_corner, terminal)?;
        } else {
            dropped_items_views(&red_corner, terminal)?;
        }
        Ok(())
    }
}

fn get_corners<'a>(replay: &FightReplay, warriors: (&'a mut Warrior, &'a mut Warrior)) -> (&'a mut Warrior, &'a mut Warrior) {
    if replay.blue_corner_uuid() == warriors.0.uuid() {
        (warriors.0, warriors.1)
    } else {
        (warriors.1, warriors.0)
    }
}

fn dropped_items_views(fighter: &Fighter, terminal: &mut DefaultTerminal) -> Result<(), ViewError> {
    if fighter.inventory().items().len() < 1 {
        return Ok(());
    }
    let main_block = MainBlock::new("Don't worry");
    let mut lines = vec![Line::from(format!("During the fight, {} lost:", fighter.show_self()))];
    for (_, item) in fighter.inventory().items() {
        lines.push(Line::from(format!("  {}", item.show_self())));
    }
    lines.push(Line::from(""));
    lines.push(Line::from(format!("Those are not lost, you can find them in your inventory")));

    let text = Paragraph::new(lines).block(Block::default());
    terminal.draw(|frame| {
        frame.render_widget(&main_block, frame.area());
        frame.render_widget(&text, frame.area().inner(Margin::new(15, 5)));
    })?;

    event::read()?;

    Ok(())
}
