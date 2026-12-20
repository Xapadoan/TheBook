use std::fmt;

use ratatui::DefaultTerminal;
use ratatui::buffer::Buffer;
use ratatui::layout::Rect;
use shared::auth::Session;

use crate::{prompt::select, widget::MainBlock};

use super::{
    shop_view,
    register_to_tournament,
    replays_view,
    warriors::warriors_main_view,
    ViewError,
};

enum MainViewChoice {
    ManageWarriors,
    ManageTournaments,
    ManageItems,
}

const MAIN_VIEW_OPTIONS: [&'static MainViewChoice; 3] = [
    &MainViewChoice::ManageTournaments,
    &MainViewChoice::ManageWarriors,
    &MainViewChoice::ManageItems,
];

impl fmt::Display for MainViewChoice {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            MainViewChoice::ManageTournaments => write!(f, "Manage Tournaments"),
            MainViewChoice::ManageWarriors => write!(f, "Manage Warriors"),
            MainViewChoice::ManageItems => write!(f, "Manage Items"),
        }
    }
}

pub fn main_view(session: &Session, terminal: &mut DefaultTerminal) -> Result<(), ViewError> {
    let main_block = MainBlock::new("The book");
    let terminal_rect = terminal.get_frame().area();
    let mut buffer = Buffer::empty(Rect::new(
        3,
        terminal_rect.height / 2,
        terminal_rect.width - 6,
        terminal_rect.height / 2,
    ));

    let mut selection: usize = 0;
    loop {
        terminal.draw(|frame| {
            frame.buffer_mut().merge(&buffer);
            frame.render_widget(&main_block, frame.area());
        })?;

        if select(
			&mut buffer,
			"What do we do ?",
			&mut selection,
			&MAIN_VIEW_OPTIONS,
			|o| { o.to_string() }
		)? {
            break;
        }
    }
    let choice = MAIN_VIEW_OPTIONS.get(selection);
    
    match choice {
        Some(c) => {
            match c {
                MainViewChoice::ManageTournaments => {
                    replays_view(session, terminal)?;
                    register_to_tournament(session, terminal)?;
                },
                MainViewChoice::ManageWarriors => {
                    warriors_main_view(session, terminal)?;
                },
                MainViewChoice::ManageItems => {
                    shop_view::shop_view(session, terminal)?;
                }
            }
            main_view(session, terminal)?;
        },
        None => {}
    }

    Ok(())
}

