use std::time::Duration;

use ratatui::{buffer::Buffer, crossterm::event::{self, Event, KeyCode}, style::Style, text::Text, widgets::{Block, Borders, Paragraph, Widget}};

use crate::prompt::PromptError;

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
		
		if event::poll(Duration::from_millis(50))? {
			if let Event::Key(key) = event::read()? {
			if key.is_release() || key.is_repeat() {
				return Ok(false);
			}
			match key.code {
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
	}
		Ok(false)
	}