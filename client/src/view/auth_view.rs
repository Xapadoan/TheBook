use ratatui::buffer::Buffer;
use ratatui::layout::Rect;
use ratatui::DefaultTerminal;
use ratatui::style::Style;
use ratatui::widgets::{Block, Borders};
use serde::Serialize;
use shared::auth::Session;

use crate::auth::{read_session, store_session};
use crate::prompt::input;

use super::view_error::ViewError;

pub fn auth_view(terminal: &mut DefaultTerminal) -> Result<Session, ViewError> {
    if let Some(session) = read_session()? {
        Ok(session)
    } else {
        let session = signup_view(terminal)?;
        store_session(&session)?;
        Ok(session)
    }
}

#[derive(Debug, Serialize)]
pub struct SignUpPayload {
    username: String,
}

fn signup_view(terminal: &mut DefaultTerminal) -> Result<Session, ViewError> {
    let title_block = Block::default()
        .title("Sign up")
        .borders(Borders::ALL)
        .style(Style::default());
    let mut buffer = Buffer::empty(Rect { x: 5, y: 5, width: 40, height: 3 });
    let mut username = String::from("");

    loop {
        terminal.draw(|frame| {
            frame.buffer_mut().merge(&buffer);
            frame.render_widget(&title_block, frame.area());
        })?;

        if input(&mut buffer, "Choose a username:", &mut username)? {
            break;
        }
    }
    let backend_url = dotenv::var("BACKEND_URL")?;
    let session = ureq::post(
        format!("{backend_url}/auth/signup").as_str()
    ).set("Content-Type", "application/json")
            .send_json(SignUpPayload {
                username,
            })?
            .into_json::<Session>()?;
    Ok(session)
}
