use ratatui::{style::Style, text::Text, widgets::{Paragraph, Widget}};
use shared::equipment::{rupture::Rupture, weapon::Weapon};
use shared::name::Name;
use shared::stats::{StatKind, StatModifier};

const MIN_CONTAINER_WIDTH: u16 = 30;
const MIN_CONTAINER_HEIGHT: u16 = 4;

pub struct WeaponWidget<'a> {
    weapon: Option<&'a Weapon>,
}

impl<'a> WeaponWidget<'a> {
	pub fn new(weapon: Option<&'a Weapon>) -> Self {
		Self { weapon }
	}
	pub fn min_width() -> u16 {
		MIN_CONTAINER_WIDTH
	}
	pub fn min_height() -> u16 {
		MIN_CONTAINER_HEIGHT
	}
}

impl<'a> Widget for WeaponWidget<'a> {
    fn render(self, area: ratatui::prelude::Rect, buf: &mut ratatui::prelude::Buffer)
    where
        Self: Sized
    {
        let weapon_text = if let Some(weapon) = self.weapon {
			&format!(
				"{}\nDMG: {}\nAT: {}  PRD: {}\nRUP: {} COU: {}",
				weapon.name(),
				weapon.additional_damages(),
				weapon.value(&StatKind::Attack),
				weapon.value(&StatKind::Parry),
				match weapon.rupture() { Some(r) => r.to_string(), None => "NA".to_string()},
				weapon.value(&StatKind::Courage),
        	)
		} else {
			"None"
		};
		let weapon = Paragraph::new(Text::styled(
			weapon_text,
			Style::default(),
		));
		weapon.render(area, buf);
    }
}