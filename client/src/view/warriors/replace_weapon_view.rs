use ratatui::{DefaultTerminal, layout::Rect};
use shared::auth::Session;
use shared::equipment::weapon::{CanCarryWeapon, Weapon};
use shared::inventory::{HasInventory, Item};
use shared::name::Name;
use shared::player::Player;
use shared::unique_entity::UniqueEntity;
use shared::warrior::Warrior;
use uuid::Uuid;

use crate::{fetcher::ApiFetcher, prompt::select, show::ShowSelfExtended, view::ViewError, widget::{MainBlock, WarriorWidget}};

use super::right_panel::panel_buffer;

pub fn replace_weapon_view(warrior: &Warrior, session: &Session, terminal: &mut DefaultTerminal) -> Result<(), ViewError> {
    let fetcher = ApiFetcher::new(session);
    let player: Player = fetcher.get("/player")?;
	let main_block = MainBlock::new(&format!(" Manage {} ", warrior.name()));
	let warrior_card = WarriorWidget::new(warrior);
	let warrior_card_rect = Rect::new(
		terminal.get_frame().area().x + 1,
		terminal.get_frame().area().y + 1,
		WarriorWidget::min_width(),
		WarriorWidget::min_width(),
	);
    let available_weapons: Vec<(&Uuid, &Weapon)> = player.inventory().items()
        .iter()
        .filter_map(|(id, item)| {
            let w = match item {
                Item::Weapon(weapon) => Some((id, weapon)),
                _ => None,
            };
			if w.is_none() {
				return None;
			}
			let (id, weapon) = w.unwrap();
			if !warrior.can_carry_weapon(weapon) {
				return None;
			}

			Some((id, weapon))
        })
        .collect();
	let select_title = if available_weapons.len() > 0 {
		"Weapons in your inventory"
	} else {
		&format!("You don't have any weapons suiting {}", warrior.name())
	};
	let mut selected_index: usize = 0;
	let mut select_buf = panel_buffer(&terminal.get_frame().area());

	loop {
		terminal.draw(|frame| {
			frame.render_widget(&main_block, frame.area());
			frame.render_widget(&warrior_card, warrior_card_rect.clone());
			frame.buffer_mut().merge(&select_buf);
		})?;
		if select(
			&mut select_buf,
			select_title,
			&mut selected_index,
			&available_weapons,
			|(_, w)| { w.show_self_extended() },
		)? {
			break;
		}
	}
    let selected_weapon = available_weapons.get(selected_index);
	if selected_weapon.is_none() {
		return Ok(());
	}

    fetcher.patch::<Uuid, ()>(
        format!(
            "/player/warriors/{}/replace-weapon",
            warrior.uuid(),
        ).as_str(),
        selected_weapon.unwrap().0.clone(),
    )?;
    Ok(())
}