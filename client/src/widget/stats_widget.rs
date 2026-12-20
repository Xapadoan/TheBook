use ratatui::{buffer::Buffer, layout::Rect, style::Style, text::Text, widgets::{Paragraph, Widget}};
use shared::stats::{StatKind, StatModifier, StatsManager};

const MIN_CONTAINER_WIDTH: u16 = 30;
const MIN_CONTAINER_HEIGHT: u16 = 4;

pub struct StatsWidget<'a> {
    stats_manager: &'a StatsManager,
    stats: Vec<Box<&'a dyn StatModifier>>,
}

impl<'a> StatsWidget<'a> {
    pub fn new(stats_manager: &'a StatsManager, stats: Vec<Box<&'a dyn StatModifier>>) -> Self {
        Self { stats_manager, stats }
    }
    pub fn min_width() -> u16 {
        MIN_CONTAINER_WIDTH
    }
    pub fn min_height() -> u16 {
        MIN_CONTAINER_HEIGHT
    }
}

impl<'a> Widget for StatsWidget<'a> {
    fn render(self, area: Rect, buf: &mut Buffer)
    where
        Self: Sized
    {
        let stats = Paragraph::new(Text::styled(
            format!(
                "{}\n{}\n{}\n{}\n{}",
                show_stats_with_modifiers(self.stats_manager, &self.stats, &StatKind::Attack),
                show_stats_with_modifiers(self.stats_manager, &self.stats, &StatKind::Parry),
                show_stats_with_modifiers(self.stats_manager, &self.stats, &StatKind::Courage),
                show_stats_with_modifiers(self.stats_manager, &self.stats, &StatKind::Dexterity),
                show_stats_with_modifiers(self.stats_manager, &self.stats, &StatKind::Strength),
			),
        	Style::default()
        ));

        stats.render(area, buf);
    }
}

fn show_stats_with_modifiers(manager: &StatsManager, modifiers: &[Box<&dyn StatModifier>], stat: &StatKind) -> String {
    let mut str = match stat {
        StatKind::Attack => "AT",
        StatKind::Parry => "PRD",
        StatKind::Courage => "COU",
        StatKind::Dexterity => "DEX",
        StatKind::Strength => "STR",
    }.to_string();
    str += format!(": {}", manager.stat(modifiers, stat).value()).as_str();
    str += format!(" ({}", manager.nat_stat(stat).value()).as_str();
    for modifier in modifiers {
        let value = modifier.value(stat);
        let sign = if value < 0 { "-" } else { "+" };
        str += format!(" {sign} {}", value.abs()).as_str();
    }
    str += ")";

    str
}