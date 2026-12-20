use std::fmt::Display;

use pretty_console::{Color as PrettyColor, Console};
use ratatui::buffer::Buffer;
use ratatui::layout::Rect;
use ratatui::style::{Color, Stylize};
use ratatui::widgets::{Block, Paragraph, Widget};

use crate::show::ShowSelf;

pub struct VerticalGauge {
    value: u16,
    max: u16,
    height: u16,
    width: u16,
    fg_color: Color,
    bg_color: Color
}
impl VerticalGauge {
    pub fn try_new(
        value: u16,
        max: u16,
        height: u16,
        width: u16,
        fg_color: Color,
        bg_color: Color,
    ) -> Result<Self, ProgressBarError> {
        if value > max {
            Err(ProgressBarError::invalid_values(value, max))
        } else {
            Ok(Self {
                value, max, height, width, fg_color, bg_color
            })
        }
    }
}
impl Widget for VerticalGauge {
    fn render(self, area: Rect, buf: &mut Buffer)
    where
        Self: Sized
    {
        let max_label = Paragraph::new(format!("{}", self.max));
        let max_label_rect = Rect::new(area.x, area.y, self.width, 1);
        max_label.render(max_label_rect, buf);
        let bg = Block::default()
            .bg(self.bg_color);
        let fg = Block::default()
            .title(format!("{}", self.value))
            .bg(self.fg_color);

        let ratio = self.value as f32 / self.max as f32;
        let filled_cells = (self.height as f32 * ratio).round() as u16;

        let bg_rect = Rect::new(
            area.x,
            area.y + 1,
            self.width,
            self.height,
        );
        bg.render(bg_rect, buf);

        let fg_rect = Rect::new(
            area.x,
            area.y + self.height - filled_cells + 1,
            self.width,
            filled_cells,
        );
        fg.render(fg_rect, buf);
    }
}

pub struct ProgressBar {
    value: u16,
    max: u16,
    length: usize,
    filled_pixels_style: Console,
    empty_pixels_style: Console,
}
impl ProgressBar {
    pub fn try_new(
        value: u16,
        max: u16,
        length: usize,
        fg_color: (u8, u8, u8),
        bg_color: (u8, u8, u8),
    ) -> Result<Self, ProgressBarError> {
        if value > max {
            Err(ProgressBarError::invalid_values(value, max))
        } else {
            Ok(Self {
                value,
                max,
                length,
                filled_pixels_style: Console::new("").fg(PrettyColor::WHITE).bg_rgb(fg_color.0, fg_color.1, fg_color.2),
                empty_pixels_style: Console::new("").fg(PrettyColor::WHITE).bg_rgb(bg_color.0, bg_color.1, bg_color.2)
            })
        }
    }
}

impl ShowSelf for ProgressBar {
    fn show_self(&self) -> String {
        let ratio = self.value as f32 / self.max as f32;
        let filled_pixels = (self.length as f32 * ratio).round() as usize;

        let values_string = format!("{} / {}", self.value, self.max);
        let values_string_start = ((self.length - values_string.len()) as f32 / 2.0) as usize;
        let values_string_end = values_string_start + values_string.len();

        if filled_pixels < values_string_start {
            format!(
                "{}{}{}{}",
                self.filled_pixels_style.with_text(String::from(" ").repeat(filled_pixels)), // Filled no text
                self.empty_pixels_style.with_text(String::from(" ").repeat(values_string_start - filled_pixels)), // Empty no text
                self.empty_pixels_style.with_text(values_string),   // Empty text
                self.empty_pixels_style.with_text(String::from(" ").repeat(self.length - values_string_end)) // Empty no text
            )
            // ii__text____
        } else if filled_pixels >= values_string_end {
            format!(
                "{}{}{}{}",
                self.filled_pixels_style.with_text(String::from(" ").repeat(values_string_start)), // Filled no text
                self.filled_pixels_style.with_text(values_string),   // Filled text
                self.filled_pixels_style.with_text(String::from(" ").repeat(filled_pixels - values_string_end)), // Filled no text
                self.empty_pixels_style.with_text(String::from(" ").repeat(self.length - filled_pixels)) // Empty no text
            )
            // iiiitextii__
        } else {
            let mut start_of_string = values_string;
            let end_of_string = start_of_string.split_off(filled_pixels - values_string_start);
            format!(
                "{}{}{}{}",
                self.filled_pixels_style.with_text(String::from(" ").repeat(values_string_start)), // Filled no text
                self.filled_pixels_style.with_text(start_of_string),   // Filled text
                self.empty_pixels_style.with_text(end_of_string),   // Filled text
                self.empty_pixels_style.with_text(String::from(" ").repeat(self.length - values_string_end)) // Empty no text
            )
            // iiiitext____
        }
    }
}

#[derive(Debug)]
pub struct ProgressBarError {
    message: String
}
impl ProgressBarError {
    pub fn invalid_values(value: u16, max: u16) -> Self {
        Self {
            message: format!("Invalid values: value ({}) is greater than max ({})", value, max)
        }
    }
}
impl Display for ProgressBarError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "Progress Bar Error: {}", self.message)
    }
}
impl std::error::Error for ProgressBarError {}