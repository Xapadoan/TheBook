use std::fmt;

use ratatui::DefaultTerminal;
use ratatui::buffer::Buffer;
use ratatui::layout::Margin;
use ratatui::widgets::Block;

use shared::{
    auth::Session, inventory::{GoldValue, HasInventory, Inventory, Item}, shop::Shop,
};
use uuid::Uuid;

use crate::{fetcher::ApiFetcher, prompt::select, show::ShowSelfExtended, widget::MainBlock};

use super::ViewError;

enum ShopViewChoice {
    Buy,
    Sell,
}

const SHOP_VIEW_OPTIONS: [&'static ShopViewChoice; 2] = [
    &ShopViewChoice::Buy,
    &ShopViewChoice::Sell,
];

impl fmt::Display for ShopViewChoice {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Buy => write!(f, "Buy"),
            Self::Sell => write!(f, "Sell"),
        }
    }
}

pub fn shop_view(session: &Session, terminal: &mut DefaultTerminal) -> Result<(), ViewError> {
    let shop_block = Block::bordered()
        .title(" Shop ");
	let mut buf = Buffer::empty(
		terminal.get_frame().area().clone().inner(Margin::new(5, 5))
	);
    let mut current_index: usize = 0;
    loop {
        terminal.draw(|frame| {
            frame.render_widget(&shop_block, frame.area());
			frame.buffer_mut().merge(&buf);
        })?;
        if select(
            &mut buf,
            "Do you want to sell or buy ?",
            &mut current_index,
            &SHOP_VIEW_OPTIONS,
            |o| { o.to_string() }
        )? {
            break;
        }
    }

    let choice = SHOP_VIEW_OPTIONS.get(current_index);
    if let Some(c) = choice {
        match c {
            ShopViewChoice::Buy => { buy_items_view(session, terminal)?; },
            ShopViewChoice::Sell => { sell_items_view(session, terminal)?; },
        }
		shop_view(session, terminal)?;
    }

	Ok(())
}

fn buy_items_view(session: &Session, terminal: &mut DefaultTerminal) -> Result<(), ViewError> {
    let main_block = MainBlock::new("Shop");
	let mut buf = Buffer::empty(
		terminal.get_frame().area().clone().inner(Margin::new(5, 5))
	);
    let fetcher = ApiFetcher::new(session);
    let inventory: Inventory = fetcher.get("/player/inventory")?;
    let shop: Shop = fetcher.get("/shop")?;

    let options: Vec<(&Uuid, &Item)> = shop.inventory().items()
        .iter()
        .collect();
    let mut selected_index: usize = 0;
    loop {
        terminal.draw(|frame| {
            frame.render_widget(&main_block, frame.area());
			frame.buffer_mut().merge(&buf);
        })?;
        if select(
            &mut buf,
            &format!("You have {} gold. Select an item to buy:", inventory.gold()),
            &mut selected_index,
            &options,
            |(_, item)| {
                format!("{} ({} gold)", item.show_self_extended(), item.gold_value())
            },
        )? {
            break;
        }
    }

    if let Some((id, _)) = options.get(selected_index) {
        fetcher.patch::<(), Item>(
            format!("/player/inventory/buy-item/{}", id.to_string()).as_str(),
            (),
        )?;
        buy_items_view(session, terminal)?;
    }
    Ok(())
}

fn sell_items_view(session: &Session, terminal: &mut DefaultTerminal) -> Result<(), ViewError> {
	let main_block = MainBlock::new("Shop");
	let mut buf = Buffer::empty(
		terminal.get_frame().area().clone().inner(Margin::new(5, 5))
	);
    let fetcher = ApiFetcher::new(session);
    let inventory: Inventory = fetcher.get("/player/inventory")?;
	let options: Vec<(&Uuid, &Item)> = inventory.items()
		.iter()
		.collect();
	let mut selected_index: usize = 0;
    loop {
		terminal.draw(|frame| {
			frame.render_widget(&main_block, frame.area());
			frame.buffer_mut().merge(&buf);
		})?;
        if select(
			&mut buf,
            &format!("You have {} gold. Select an item to sell:", inventory.gold()),
			&mut selected_index,
            &options,
            |(_, item)| {
                let value = item.gold_value() * 2 / 3;
                format!("{} ({} gold)", item.show_self_extended(), value)
            },
        )? {
            break;
        }
    }
	
	if let Some((id, _)) = options.get(selected_index) {
		fetcher.patch::<(), ()>(
			format!("/player/inventory/sell-item/{}", id.to_string()).as_str(),
			(),
		)?;
		sell_items_view(session, terminal)?;
	}

	Ok(())
}
