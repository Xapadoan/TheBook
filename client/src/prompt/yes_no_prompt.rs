use ratatui::{buffer::Buffer, widgets::{Block, Widget}};

use crate::prompt::{PromptError, poll_key_press, prompt_control::PromptControl};

pub fn yes_no_prompt(buf: &mut Buffer, message: &str) -> Result<Option<bool>, PromptError> {
    let prompt_block = Block::bordered()
		.title(format!(" {message} "));

    prompt_block.render(buf.area().clone(), buf);

    if let Some(key_code) = poll_key_press()? {
        match PromptControl::try_from(key_code).ok() {
            Some(PromptControl::Enter) | Some(PromptControl::Yes) => {
                return Ok(Some(true));
            },
            Some(PromptControl::Quit) | Some(PromptControl::No) => {
                return Ok(Some(false));
            }
            _ => {
                return Ok(None);
            }
        }
    }

    Ok(None)
}