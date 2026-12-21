use ratatui::buffer::Buffer;
use ratatui::layout::Rect;
use ratatui::style::Style;
use ratatui::widgets::{Block, Widget};

use crate::prompt::prompt_control::PromptControl;

use super::{poll_key_press, PromptError};

pub fn carrousel<T: Widget + Clone>(buf: &mut Buffer, title: &str, options: &[T], current_index: &mut usize) -> Result<Option<bool>, PromptError> {
    let current_option = options[*current_index % options.len()].clone();

    let block = Block::bordered()
        .title(format!(" {title} "))
        .style(Style::default());
    block.render(buf.area().clone(), buf);

    let option_rect = Rect::new(
        buf.area().x + 1,
        buf.area().y + 1,
        buf.area().width,
        buf.area().height - 1,
    );
    current_option.render(option_rect, buf);

    if let Some(key_code) = poll_key_press()? {
        match PromptControl::try_from(key_code).ok() {
            Some(PromptControl::Enter) => {
                return Ok(Some(true));
            },
            Some(PromptControl::Quit) => {
                return Ok(Some(false))
            }
            Some(PromptControl::MoveLeft) => {
                if *current_index < options.len() - 1 {
                    *current_index += 1;
                } else {
                    *current_index = 0;
                }
            },
            Some(PromptControl::MoveRight) => {
                if *current_index > 0 {
                    *current_index -= 1;
                } else {
                    *current_index = options.len() - 1
                }
            },
            _ => {}
        }
    }

    Ok(None)
}