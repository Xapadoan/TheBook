use ratatui::DefaultTerminal;
use ratatui::layout::Margin;
use shared::auth::Session;
use shared::equipment::protection::{CanWearProtection, Protection};
use shared::inventory::{HasInventory, Item};
use shared::name::Name;
use shared::player::Player;
use shared::unique_entity::UniqueEntity;
use shared::warrior::{Warrior, body::{HasBody, body_part::{BodyPartKind, OptionalBodyPart}}};
use uuid::Uuid;

use crate::widget::MainBlock;
use crate::{fetcher::ApiFetcher, prompt::select, show::ShowSelfExtended, widget::WarriorWidget};

use super::super::ViewError;
use super::right_panel::panel_buffer;

pub fn replace_protection_view(
    warrior: &Warrior,
    selected_limb: &BodyPartKind,
    session: &Session,
    terminal: &mut DefaultTerminal,
) -> Result<(), ViewError> {
    let body_part = warrior.body().body_part(selected_limb);
    if let None = body_part {
        return Ok(());
    }
    let body_part = body_part.clone().unwrap();
    let fetcher = ApiFetcher::new(session);
    let player: Player = fetcher.get("/player")?;
    let available_protections: Vec<(&Uuid, &Protection)> = player.inventory().items()
        .iter()
        .filter_map(|(id, item)| {
            match item {
                Item::Protection(protection) => if body_part.can_wear_protection(protection) {
                    Some((id, protection))
                } else {
                    None
                }
                _ => None,
            }
        })
        .collect();

    let main_block = MainBlock::new(&format!(" Manage {} ", warrior.name()));
    let mut warrior_widget = WarriorWidget::new(warrior);
    warrior_widget.set_highlight_limb(Some(selected_limb.clone()));
    let mut selected_index: usize = 0;
    let mut buffer = panel_buffer(&terminal.get_frame().area());
    let title = if available_protections.is_empty() {
        "You don't have any protections"
    } else {
        "Choose a protection"
    };

    loop {
        terminal.draw(|frame| {
            frame.render_widget(&main_block, frame.area());
            frame.render_widget(&warrior_widget, frame.area().clone().inner(Margin::new(1, 1)));
            frame.buffer_mut().merge(&buffer);
        })?;
        if select(
            &mut buffer,
            title,
            &mut selected_index,
            &available_protections,
            |(_, p)| { p.show_self_extended() }
        )? {
            break;
        }
    }

    let selected_protection = available_protections.get(selected_index);
    if selected_protection.is_none() {
        return Ok(());
    }

    fetcher.patch::<(BodyPartKind, Uuid), ()>(
        format!(
            "/player/warriors/{}/replace-protection",
            warrior.uuid(),
        ).as_str(),
        (body_part.kind().clone(), selected_protection.unwrap().0.clone()),
    )?;

    return Ok(());
}