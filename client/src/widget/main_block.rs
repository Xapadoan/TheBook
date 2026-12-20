use ratatui::{buffer::Buffer, layout::Rect, widgets::{Block, Widget}};

pub struct MainBlock<'a> {
    block: Block<'a>
}
impl<'a> MainBlock<'a> {
    pub fn new(title: &str) -> Self {
        Self { block: Block::bordered().title(format!(" {title} ")) }
    }
}

impl<'a> Widget for &MainBlock<'a> {
    fn render(self, area: Rect, buf: &mut Buffer)
    where
        Self: Sized
    {
        (&self.block).render(area, buf);
    }
}
