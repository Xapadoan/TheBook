use std::fmt;

use ratatui::layout::{Margin, Rect};
use ratatui::DefaultTerminal;
use shared::experience::Experience;
use shared::stats::StatKind;
use shared::unique_entity::UniqueEntity;
use shared::{auth::Session, experience::GainExperience, name::Name, warrior::Warrior};
use uuid::Uuid;

use crate::fetcher::ApiFetcher;
use crate::prompt::select;
use crate::view::ViewError;
use crate::widget::{MainBlock, WarriorWidget};

use super::right_panel::panel_buffer;
use super::{replace_weapon_view::replace_weapon_view, select_limb_view::select_limb_view};

enum EditWarriorChoice {
    ReplaceWeapon,
    EquipProtection,
    LevelUp,
}

const CHOICES: [&'static EditWarriorChoice; 2] = [
    &EditWarriorChoice::ReplaceWeapon,
    &EditWarriorChoice::EquipProtection,
];

impl fmt::Display for EditWarriorChoice {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            EditWarriorChoice::ReplaceWeapon => write!(f, "Replace weapon"),
            EditWarriorChoice::EquipProtection => write!(f, "Equip protection"),
            EditWarriorChoice::LevelUp => write!(f, "Level Up"),
        }
    }
}

pub fn edit_warrior_view(warrior_uuid: &Uuid, session: &Session, terminal: &mut DefaultTerminal) -> Result<(), ViewError> {
	let fetcher = ApiFetcher::new(session);
	let warrior: Warrior = fetcher.get(
		format!("/player/warriors/{}", warrior_uuid.to_string()).as_str()
	)?;
	let main_block = MainBlock::new(&format!(" Manage {} ", warrior.name()));
	let warrior_card = WarriorWidget::new(&warrior);
	let warrior_card_rect = Rect::new(
		terminal.get_frame().area().x + 1,
		terminal.get_frame().area().y + 1,
		WarriorWidget::min_width(),
		WarriorWidget::min_width(),
	);
	let mut selected_index: usize = 0;
	let mut options: Vec<&EditWarriorChoice> = CHOICES.to_vec();
	if warrior.can_level_up() {
		options.push(&EditWarriorChoice::LevelUp);
	}
	let mut select_buf = panel_buffer(&terminal.get_frame().area());

	loop {
		terminal.draw(|frame| {
			frame.render_widget(&main_block, frame.area());
			frame.render_widget(&warrior_card, warrior_card_rect.clone());
			frame.buffer_mut().merge(&select_buf);
		})?;

		if select(
			&mut select_buf,
			"What to do ?",
			&mut selected_index,
			&options,
			|o| { o.to_string() },
		)? {
			break;
		}
	}

	match options.get(selected_index) {
		Some(option) => {
			match option {
				EditWarriorChoice::LevelUp => {
					level_up_view(&warrior, session, terminal)?;
				},
				EditWarriorChoice::ReplaceWeapon => {
					replace_weapon_view(&warrior, session, terminal)?;
				},
				EditWarriorChoice::EquipProtection => {
					select_limb_view(&warrior, session, terminal)?;
				},
			}
			edit_warrior_view(warrior_uuid, session, terminal)?;
		},
		None => { return Ok(()) },
	}
	Ok(())
}

fn level_up_view(warrior: &Warrior, session: &Session, terminal: &mut DefaultTerminal) -> Result<(), ViewError> {
    let main_block = MainBlock::new(&format!(" Manage {} ", warrior.name()));
    let warrior_widget = WarriorWidget::new(warrior);
    let possible_stats = if (warrior.level() + 1) % 2 == 0 {
        [StatKind::Courage, StatKind::Dexterity, StatKind::Strength].to_vec()
    } else {
        [StatKind::Attack, StatKind::Parry].to_vec()
    };
    let mut selected_index: usize = 0;
    let mut buffer = panel_buffer(&terminal.get_frame().area());

	loop {
		terminal.draw(|frame| {
			frame.render_widget(&main_block, frame.area());
			frame.render_widget(&warrior_widget, frame.area().inner(Margin::new(1, 1)));
			frame.buffer_mut().merge(&buffer);
		})?;

		if select(
			&mut buffer,
			"Select an improvement:",
			&mut selected_index,
			&possible_stats,
			|o| {
				match o {
            	    &StatKind::Attack => "Attack".to_string(),
            	    &StatKind::Parry => "Parry".to_string(),
            	    &StatKind::Courage => "Courage".to_string(),
            	    &StatKind::Dexterity => "Dexterity".to_string(),
            		&StatKind::Strength => "Strength".to_string(),
            	}
			}
		)? {
			break;
		}
	}

	let stat = possible_stats.get(selected_index);
	if stat.is_none() {
		return Ok(());
	}

    ApiFetcher::new(session).patch::<_, ()>(
        format!("/player/warriors/{}/level-up", warrior.uuid().to_string()).as_str(),
        stat.unwrap(),
    )?;
    Ok(())
}

