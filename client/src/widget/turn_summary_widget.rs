use std::collections::HashMap;

use ratatui::buffer::Buffer;
use ratatui::layout::Rect;
use ratatui::style::Style;
use ratatui::text::Text;
use ratatui::widgets::{Block, Paragraph, Widget, Wrap};

use shared::assault::{assault_summary::AssaultSummary, common_traits::TakeDamage, end_turn_consequences::EndTurnConsequences};
use shared::replay::turn_summary::TurnSummary;
use shared::tournament::Fighter;
use shared::unique_entity::UniqueEntity;

use crate::{show::{AssaultReplay, ReplayActor}, widget::WarriorWidget};

const SUMMARY_WIDTH: u16 = 35;

pub struct TurnSummaryWidget<'a> {
	summary: &'a TurnSummary,
	blue_corner: &'a mut Fighter,
	red_corner: &'a mut Fighter,
}
impl<'a> TurnSummaryWidget<'a> {
	pub fn new(
		summary: &'a TurnSummary,
		red_corner: &'a mut Fighter,
		blue_corner: &'a mut Fighter,
	) -> Self {
		Self { summary, blue_corner, red_corner }
	}
}

impl<'a> Widget for TurnSummaryWidget<'a> {
	fn render(self, area: Rect, buf: &mut Buffer)
	where
		Self: Sized
	{
		let assaults = self.summary.assaults();
		let mut roles = get_roles(
			&assaults[0],
			self.blue_corner,
			self.red_corner,
		);
		let assailant = roles.remove("assailant").unwrap();
		let victim = roles.remove("victim").unwrap();
		let mut assault_1_str = format!("{}", assaults[0].assault_replay(assailant, victim));
		assaults[0].consequences().apply(
			assailant,
			victim,
		);

		let mut roles = get_roles(
			&assaults[1],
			self.blue_corner,
			self.red_corner,
		);
		let assailant = roles.remove("assailant").unwrap();
		let victim = roles.remove("victim").unwrap();
		let mut assault_2_str = format!("{}", assaults[1].assault_replay(assailant, victim));
		assaults[1].consequences().apply(
			assailant,
			victim,
		);

		let first_assailant_turn_end_str = show_end_turn(self.summary.first_assailant_turn_end(), self.blue_corner);
		if !first_assailant_turn_end_str.is_empty() {
			assault_1_str = format!("{}\n{}", assault_1_str, first_assailant_turn_end_str);
		}
		self.blue_corner.take_damage(self.summary.first_assailant_turn_end().duration_damages());

		let second_assailant_turn_end_str = show_end_turn(self.summary.second_assailant_turn_end(), self.red_corner);
		if !second_assailant_turn_end_str.is_empty() {
			assault_2_str = format!("{}\n{}", assault_2_str, second_assailant_turn_end_str);
		}
		self.red_corner.take_damage(self.summary.second_assailant_turn_end().duration_damages());

		let p1 = Paragraph::new(Text::styled(
			assault_1_str,
			Style::default()
		))
			.wrap(Wrap::default())
			.block(Block::bordered());
		let p1_rect = Rect::new(
			area.x + WarriorWidget::min_width(),
			area.y,
			SUMMARY_WIDTH,
			WarriorWidget::min_height() / 2,
		);
		p1.render(p1_rect, buf);

		let blue_corner_card = WarriorWidget::from(self.blue_corner);
		let blue_corner_rect = Rect::new(
			area.x,
			area.y,
			WarriorWidget::min_width(),
			WarriorWidget::min_height(),
		);
		blue_corner_card.render(blue_corner_rect, buf);

		let p2 = Paragraph::new(Text::styled(
			assault_2_str,
			Style::default(),
		))
			.wrap(Wrap::default())
			.block(Block::bordered());
		let p2_rect = Rect::new(
			area.x + WarriorWidget::min_width(),
			area.y + WarriorWidget::min_height() / 2,
			SUMMARY_WIDTH,
			WarriorWidget::min_height() / 2,
		);
		p2.render(p2_rect, buf);

		let red_corner_card = WarriorWidget::from(self.red_corner);
		let red_corner_rect = Rect::new(
			area.x + WarriorWidget::min_width() + SUMMARY_WIDTH,
			area.y,
			WarriorWidget::min_width(),
			WarriorWidget::min_height(),
		);
		red_corner_card.render(red_corner_rect, buf);
	}
}

fn get_roles<'a>(
    assault: &AssaultSummary,
    blue_corner: &'a mut Fighter,
    red_corner: &'a mut Fighter,
) -> HashMap<&'static str, &'a mut Fighter> {
    let mut roles = HashMap::new();
    if assault.assailant_uuid() == blue_corner.uuid() {
        roles.insert("assailant", blue_corner);
        roles.insert("victim", red_corner);
    } else {
        roles.insert("assailant", red_corner);
        roles.insert("victim", blue_corner);
    }
    roles
}

fn show_end_turn(end: &EndTurnConsequences, victim: &dyn ReplayActor) -> String {
    let damages = end.duration_damages();
    if damages > 0 {
        format!("{} lost {} hp from duration damages", damages, victim.show_self())
    } else {
        String::from("")
    }
}
