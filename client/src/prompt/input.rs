use ratatui::buffer::Buffer;
use ratatui::crossterm::event::KeyCode;
use ratatui::style::Style;
use ratatui::text::Text;
use ratatui::widgets::{Block, Borders, Paragraph, Widget};

use super::{PromptError, poll_key_press};

/** Returns true when user is done writing */
pub fn input(buffer: &mut Buffer, prompt: &str, input: &mut String) -> Result<bool, PromptError> {
	let prompt_block = Block::default()
		.title(prompt)
		.borders(Borders::ALL)
		.style(Style::default());
	let user_input = Paragraph::new(Text::styled(
		input.clone(),
		Style::default(),
	)).block(prompt_block);

	user_input.render(buffer.area().clone(), buffer);
		
	if let Some(key_code) = poll_key_press()? {
		match key_code {
			KeyCode::Enter => {
				return Ok(true);
			},
			KeyCode::Backspace => {
				input.pop();
			}
			KeyCode::Char(c) => {
				input.push(c);
			},
			_ => {},
		}
	}
		Ok(false)
	}