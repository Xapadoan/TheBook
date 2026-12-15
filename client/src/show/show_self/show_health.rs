use shared::health::Health;

use crate::show::{ProgressBar, ShowSelf};

const HEALTH_BAR_LENGTH: usize = 40;
const HEALTH_BAR_FG_COLOR: (u8, u8, u8) = (200, 0, 0);
const HEALTH_BAR_BG_COLOR: (u8, u8, u8) = (50, 50, 50);

impl ShowSelf for Health {
    fn show_self(&self) -> String {
        let progress_bar = ProgressBar::try_new(
            self.current() as u16,
            self.max() as u16,
            HEALTH_BAR_LENGTH,
            HEALTH_BAR_FG_COLOR,
            HEALTH_BAR_BG_COLOR
        );
        match progress_bar {
            Ok(bar) => bar.show_self(),
            Err(err) => err.to_string(),
        }
    }
}