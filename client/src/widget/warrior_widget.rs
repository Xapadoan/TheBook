use ratatui::buffer::Buffer;
use ratatui::layout::Rect;
use ratatui::style::{Color, Style};
use ratatui::widgets::{Block, Borders, Widget};
use shared::equipment::weapon::{OptionalMutableWeapon, Weapon};
use shared::experience::{Experience, level_xp_threshold};
use shared::health::{Health, MutableHealth};
use shared::name::Name;
use shared::stats::{StatModifier, Stats, StatsManager};
use shared::tournament::Fighter;
use shared::warrior::body::body_part::BodyPartKind;
use shared::warrior::body::{Body, HasBody};
use shared::warrior::Warrior;

use crate::show::VerticalGauge;
use crate::widget::{StatsWidget, WeaponWidget};
use super::body_widget::BodyWidget;

const LEFT_PANEL_WIDTH: u16 = 20;
const LEFT_PANEL_HEIGHT: u16 = 32;
const MAIN_CONTAINER_X_PADDING: u16 = 3;
const MAIN_CONTAINER_Y_PADDING: u16 = 1;

#[derive(Clone)]
pub struct WarriorWidget<'a> {
    name: &'a str,
    health: &'a Health,
    body: &'a Body,
    stats: &'a StatsManager,
    weapon: &'a Option<Weapon>,
    experience: u64,
    level: u8,
	highlight_limb: Option<BodyPartKind>,
}

impl<'a> WarriorWidget<'a> {
    pub fn new(warrior: &'a Warrior) -> Self {
        Self {
            name: warrior.name(),
            health: warrior.health(),
            body: warrior.body(),
            stats: warrior.stats(),
            weapon: warrior.weapon(),
            experience: warrior.xp(),
            level: warrior.level(),
			highlight_limb: None,
        }
    }
    pub fn min_width() -> u16 {
        LEFT_PANEL_WIDTH + 3 + BodyWidget::min_width() + MAIN_CONTAINER_X_PADDING * 2
    }
    pub fn min_height() -> u16 {
        LEFT_PANEL_HEIGHT
    }
	pub fn set_highlight_limb(&mut self, limb: Option<BodyPartKind>) {
		self.highlight_limb = limb;
	}
}

impl<'a> From<&'a mut Fighter> for WarriorWidget<'a> {
    fn from(fighter: &'a mut Fighter) -> Self {
        Self {
            name: fighter.name(),
            health: fighter.health(),
            body: fighter.body(),
            stats: fighter.stats(),
            weapon: fighter.weapon(),
            experience: 0,
            level: 1,
			highlight_limb: None,
        }
    }
}

impl<'a>Widget for &WarriorWidget<'a> {
    fn render(self, area: Rect, buf: &mut Buffer)
    where
        Self: Sized
    {
		let main_container = Block::default()
			.title(self.name)
			.borders(Borders::ALL)
			.style(Style::default());
		main_container.render(
            Rect::new(area.x, area.y, WarriorWidget::min_width(), WarriorWidget::min_height()),
            buf,
        );
        let mut y = area.y;

        let weapon_widget = WeaponWidget::new(self.weapon.as_ref());
		let weapon_rect = Rect::new(
			area.x + MAIN_CONTAINER_X_PADDING,
			y + MAIN_CONTAINER_Y_PADDING,
			WeaponWidget::min_width(),
			WeaponWidget::min_height(),
		);
		y = weapon_rect.y + weapon_rect.height;
		weapon_widget.render(weapon_rect, buf);

        let mut stat_modifiers: Vec<Box<&dyn StatModifier>> = vec![Box::new(self.body)];
        if let Some(weapon) = self.weapon {
            stat_modifiers.push(Box::new(weapon));
        }
        let stats_widget = StatsWidget::new(self.stats, stat_modifiers);
		let stats_rect = Rect::new(
			area.x + MAIN_CONTAINER_X_PADDING,
			y + MAIN_CONTAINER_Y_PADDING,
			StatsWidget::min_width(),
			StatsWidget::min_height(),
		);
		y = stats_rect.y + stats_rect.height;
		stats_widget.render(stats_rect, buf);

		let health_gauge = VerticalGauge::try_new(
			self.health.current() as u16,
			self.health.max() as u16,
			20,
			4,
			Color::Red,
			Color::DarkGray,
		);
		let health_rect = Rect::new(
			area.x + MAIN_CONTAINER_X_PADDING + 4,
			y,
			4,
			20,
		);
		if let Ok(gauge) = health_gauge {
			gauge.render(health_rect, buf);
		}

		let xp_to_display = if self.experience > level_xp_threshold(self.level + 1) {
			level_xp_threshold(self.level + 1) as u16
		} else {
			self.experience as u16
		};
		let xp_gauge = VerticalGauge::try_new(
			xp_to_display,
			level_xp_threshold(self.level + 1) as u16,
			20,
			4,
			Color::White,
			Color::DarkGray,
		);
		let xp_rect = Rect::new(
			area.x + MAIN_CONTAINER_X_PADDING + 10,
			y,
			4,
			20,
		);
		if let Ok(gauge) = xp_gauge {
			gauge.render(xp_rect, buf);
		}

		let mut body = BodyWidget::new(self.body);
		body.set_highlight_limb(self.highlight_limb.clone());
		let body_rect = Rect::new(
			area.x + LEFT_PANEL_WIDTH + 2 * MAIN_CONTAINER_X_PADDING ,
			area.y + MAIN_CONTAINER_Y_PADDING,
			BodyWidget::min_width(),
			BodyWidget::min_height(),
		);
		body.render(body_rect, buf);
    }
}

impl<'a> Experience for WarriorWidget<'a> {
    fn xp(&self) -> u64 {
        self.experience
    }
    fn level(&self) -> u8 {
        self.level
    }
}
