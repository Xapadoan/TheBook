use ratatui::{buffer::Buffer, layout::Rect, style::{Color, Style}, widgets::{Block, Widget}};
use shared::{equipment::protection::OptionalMutableProtection, warrior::body::body_part::BodyPart};

use crate::show::ShowSelf;

const LIMB_CONTAINER_WIDTH: u16 = 12;
const LIMB_CONTAINER_HEIGHT: u16 = 6;

pub struct LimbWidget<'a> {
	limb: Option<&'a BodyPart>,
	width: u16,
	height: u16,
	override_border_style: Option<Style>,
}

impl<'a> LimbWidget<'a> {
	pub fn new(
		limb: Option<&'a BodyPart>,
		width: u16,
		height: u16,
		override_border_style: Option<Style>,
	) -> Self {
		Self { limb, width, height, override_border_style }
	}
	pub fn min_width() -> u16 {
		LIMB_CONTAINER_WIDTH
	}
	pub fn min_height() -> u16 {
		LIMB_CONTAINER_HEIGHT
	}
}

impl<'a> Widget for &LimbWidget<'a> {
	fn render(self, area: Rect, buf: &mut Buffer)
	where
		Self: Sized
	{
		if let None = self.limb {
			return;
		}
		let limb = self.limb.unwrap();
		let mut border_style = if let Some(style) = self.override_border_style {
			style
		} else if limb.is_broken() {
			Style::default().fg(Color::Yellow)
		} else {
			Style::default()
		};
		if let Some(_) = limb.protection() {
			border_style = border_style.fg(Color::LightGreen)
		}
		let block = Block::bordered()
			.border_style(border_style)
			.title(limb.kind().show_self());
		let rect = Rect::new(
			area.x,
			area.y,
			self.width,
			self.height,
		);
		block.render(rect, buf);
	}
}
