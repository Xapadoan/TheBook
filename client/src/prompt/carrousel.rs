use std::time::Duration;

use ratatui::buffer::Buffer;
use ratatui::crossterm::event::{self, Event, KeyCode};
use ratatui::layout::Rect;
use ratatui::style::Style;
use ratatui::widgets::{Block, Widget};

use crate::{prompt::PromptError};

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

    if event::poll(Duration::from_millis(50))? {
        if let Event::Key(key) = event::read()? {
        if key.is_release() || key.is_repeat() {
            return Ok(None);
        }
        match key.code {
            KeyCode::Enter => {
                return Ok(Some(true))
            },
            KeyCode::Esc => {
                return Ok(Some(false))
            }
            KeyCode::Char('d') | KeyCode::Left => {
                if *current_index < options.len() - 1 {
                    *current_index += 1;
                } else {
                    *current_index = 0;
                }
            },
            KeyCode::Char('a') | KeyCode::Right => {
                if *current_index > 0 {
                    *current_index -= 1;
                } else {
                    *current_index = options.len() - 1
                }
            },
            _ => {}
        }
        }
    }

    Ok(None)
}