use std::time::Duration;

use ratatui::buffer::Buffer;
use ratatui::crossterm::event::{self, Event, KeyCode};
use ratatui::layout::{Margin, Rect};
use ratatui::style::Style;
use ratatui::text::Text;
use ratatui::widgets::{Block, Paragraph, Widget};

use crate::prompt::PromptError;

pub fn select<T, F: Fn(&T) -> String>(
    buffer: &mut Buffer,
    title: &str,
    selected_index: &mut usize,
    options: &[T],
    render: F,
) -> Result<bool, PromptError> {
    let select_block = Block::default()
        .title(title)
        .style(Style::default());

    select_block.render(buffer.area().clone(), buffer);
    let options_area = buffer.area().inner(Margin::new(1, 1));
    let mut i: usize = 0;
    while i < options.len() {
		render_option(buffer, &options_area, *selected_index, i, &options[i], |o| { render(o) });
        i += 1;
    }
	render_option(buffer, &options_area, *selected_index, i, "Back", |o| { o.to_string() });


    if event::poll(Duration::from_millis(50))? {
        if let Event::Key(key) = event::read()? {
            if key.is_release() || key.is_repeat() {
                return Ok(false)
            }
            match key.code {
                KeyCode::Enter => {
                    return Ok(true)
                },
                KeyCode::Char('s') | KeyCode::Down => {
                    if *selected_index < options.len() {
                        *selected_index += 1;
                    } else {
                        *selected_index = 0;
                    }
                },
                KeyCode::Char('w') | KeyCode::Up => {
                    if *selected_index > 0 {
                        *selected_index -= 1;
                    } else {
                        *selected_index = options.len()
                    }
                },
                _ => {},
                
            }
        }
    }

    Ok(false)
}

fn render_option<T, F: Fn(&T) -> String>(
    buffer: &mut Buffer,
    options_area: &Rect,
    selected_index: usize,
    option_index: usize,
    option: T,
    render: F,
) {
    let (style, prefix) = if selected_index == option_index {
        (Style::default().blue(), '>')
    } else {
        (Style::default().white(), ' ')
    };
    let paragraph = Paragraph::new(Text::styled(
        format!("{} {}", prefix, render(&option)),
        style,
    ));
    paragraph.render(
		Rect::new(
			options_area.x + 1, options_area.y + option_index as u16, options_area.width, 1),
		buffer,
	);
}