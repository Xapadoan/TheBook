use ratatui::{DefaultTerminal, crossterm::event::{self, Event}, layout::Margin, text::Line, widgets::{Block, Padding, Paragraph, Widget}};
use std::time::Duration;
use uuid::Uuid;

use shared::{auth::Session, inventory::Inventory};
use shared::equipment::protection::{CanWearProtection, Protection};
use shared::inventory::Item;
use shared::warrior::Warrior;
use shared::warrior::body::HasBody;
use shared::warrior::body::body_part::{BodyPart, BodyPartKind, BodySide, OptionalBodyPart, PROTECTABLE_BODY_PARTS};

use crate::{fetcher::ApiFetcher, prompt::PromptControl, show::ShowSelfExtended, view::{ViewError, warriors::right_panel::panel_buffer}, widget::{MainBlock, WarriorWidget}};
use super::replace_protection_view::replace_protection_view;

pub fn select_limb_view(
	warrior: &Warrior,
	session: &Session,
	terminal: &mut DefaultTerminal,
) -> Result<(), ViewError> {
	let fetcher = ApiFetcher::new(session);
	let inventory: Inventory = fetcher.get("/player/inventory")?;
	let all_protections: Vec<Protection> = inventory.items().values()
		.filter_map(|item| {
			match item {
				Item::Protection(p) => Some(p.clone()),
				_ => None
			}
		})
		.collect();
	let available_body_parts: Vec<&BodyPartKind> = PROTECTABLE_BODY_PARTS.iter()
		.filter_map(|kind| {
			match warrior.body().body_part(kind) {
				None => None,
				Some(part) => Some(part.kind()),
			}})
		.collect();

	let main_block = MainBlock::new("Select a body part to protect:");
	let mut warrior_widget = WarriorWidget::new(warrior);
	let mut selected_part = BodyPartKind::Head;
	let mut panel_buffer = panel_buffer(&terminal.get_frame().area());

	loop {
		warrior_widget.set_highlight_limb(Some(selected_part.clone()));
		let compatible_protections: Vec<Line> = all_protections.iter()
			.filter_map(|p| {
				if BodyPart::new(Uuid::new_v4(), selected_part.clone()).can_wear_protection(p) {
					Some(Line::from(p.show_self_extended()))
				} else {
					None
				}
			})
			.collect();
		let compatible_protection_block = Block::default()
			.padding(Padding::left(2))
			.title(" Available protections: ");

		let compatible_protections_paragraph = Paragraph::new(compatible_protections)
			.block(compatible_protection_block);
		panel_buffer.reset();
		compatible_protections_paragraph.render(panel_buffer.area().clone(), &mut panel_buffer);
		terminal.draw(|frame| {
			frame.render_widget(&main_block, frame.area());
			frame.render_widget(&warrior_widget, frame.area().clone().inner(Margin::new(1, 1)));
			frame.buffer_mut().merge(&panel_buffer);
		})?;

		if event::poll(Duration::from_millis(50))? {
			if let Event::Key(key) = event::read()? {
				if key.is_release() | key.is_repeat() {
					continue;
				}
				match PromptControl::try_from(key.code).ok() {
					Some(PromptControl::Enter) => {
						break;
					},
					Some(PromptControl::Quit) => {
						return Ok(());
					},
					Some(PromptControl::MoveUp) => handle_up_key(&mut selected_part, &available_body_parts),
					Some(PromptControl::MoveDown) => handle_down_key(&mut selected_part, &available_body_parts),
					Some(PromptControl::MoveLeft) => handle_right_key(&mut selected_part, &available_body_parts),
					Some(PromptControl::MoveRight) => handle_left_key(&mut selected_part, &available_body_parts),
					_ => {},
				}
			}
		}
	}

	replace_protection_view(warrior, &selected_part, session, terminal)?;
	select_limb_view(warrior, session, terminal)
}

fn handle_up_key(selected_part: &mut BodyPartKind, warrior_body_parts: &[&BodyPartKind]) {
	let moving_to = match &selected_part {
		&BodyPartKind::Torso | &BodyPartKind::Arm(BodySide::Left) | &BodyPartKind::Arm(BodySide::Right) => {
			Some(BodyPartKind::Head)
		},
		&BodyPartKind::Hand(BodySide::Left) => Some(BodyPartKind::Arm(BodySide::Left)),
		&BodyPartKind::Hand(BodySide::Right) => Some(BodyPartKind::Arm(BodySide::Right)),
		&BodyPartKind::Leg(BodySide::Left) | &BodyPartKind::Leg(BodySide::Right) => {
			Some(BodyPartKind::Torso)
		}
		&BodyPartKind::Foot(BodySide::Left) => Some(BodyPartKind::Leg(BodySide::Left)),
		&BodyPartKind::Foot(BodySide::Right) => Some(BodyPartKind::Leg(BodySide::Right)),
		_ => None,
	};
	if let Some(part) = moving_to {
		if warrior_body_parts.contains(&&part) {
			*selected_part = part;
		}
	}
}

fn handle_down_key(selected_part: &mut BodyPartKind, warrior_body_parts: &[&BodyPartKind]) {
	let moving_to = match &selected_part {
		&BodyPartKind::Head => Some(BodyPartKind::Torso),
		&BodyPartKind::Torso | &BodyPartKind::Hand(BodySide::Right) => Some(BodyPartKind::Leg(BodySide::Right)),
		&BodyPartKind::Hand(BodySide::Left) => Some(BodyPartKind::Leg(BodySide::Left)),
		&BodyPartKind::Arm(BodySide::Left) => Some(BodyPartKind::Hand(BodySide::Left)),
		&BodyPartKind::Arm(BodySide::Right) => Some(BodyPartKind::Hand(BodySide::Right)),
		&BodyPartKind::Leg(BodySide::Left) => Some(BodyPartKind::Foot(BodySide::Left)),
		&BodyPartKind::Leg(BodySide::Right) => Some(BodyPartKind::Foot(BodySide::Right)),
		_ => None,
	};
	if let Some(part) = moving_to {
		if warrior_body_parts.contains(&&part) {
			*selected_part = part;
		}
	}
}

fn handle_right_key(selected_part: &mut BodyPartKind, warrior_body_parts: &[&BodyPartKind]) {
	let moving_to = match &selected_part {
		&BodyPartKind::Arm(BodySide::Right) | &BodyPartKind::Hand(BodySide::Right) => Some(BodyPartKind::Torso),
		&BodyPartKind::Torso => Some(BodyPartKind::Arm(BodySide::Left)),
		&BodyPartKind::Leg(BodySide::Right) => Some(BodyPartKind::Leg(BodySide::Left)),
		&BodyPartKind::Foot(BodySide::Right) => Some(BodyPartKind::Foot(BodySide::Left)),
		_ => None,
	};
	if let Some(part) = moving_to {
		if warrior_body_parts.contains(&&part) {
			*selected_part = part;
		}
	}
}

fn handle_left_key(selected_part: &mut BodyPartKind, warrior_body_parts: &[&BodyPartKind]) {
	let moving_to = match &selected_part {
		&BodyPartKind::Arm(BodySide::Left) | &BodyPartKind::Hand(BodySide::Left) => Some(BodyPartKind::Torso),
		&BodyPartKind::Torso => Some(BodyPartKind::Arm(BodySide::Right)),
		&BodyPartKind::Leg(BodySide::Left) => Some(BodyPartKind::Leg(BodySide::Right)),
		&BodyPartKind::Foot(BodySide::Left) => Some(BodyPartKind::Foot(BodySide::Right)),
		_ => None,
	};
	if let Some(part) = moving_to {
		if warrior_body_parts.contains(&&part) {
			*selected_part = part;
		}
	}
}
