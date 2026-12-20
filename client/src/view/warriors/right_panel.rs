use ratatui::{buffer::Buffer, layout::Rect};

use crate::widget::WarriorWidget;

pub const RIGHT_PANEL_WIDTH: u16 = 70;
pub const RIGHT_PANEL_HEIGHT: u16 = 30;

pub fn panel_buffer(screen_area: &Rect) -> Buffer {
	Buffer::empty(Rect::new(
		screen_area.x + WarriorWidget::min_width() + 4,
		screen_area.y + 1,
		RIGHT_PANEL_WIDTH,
		RIGHT_PANEL_HEIGHT,
	))
}