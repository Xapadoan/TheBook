use std::time::Duration;

use ratatui::crossterm::event::{self, Event, KeyCode};

use super::PromptError;

const POLL_EVENT_DURATION_MS: u64 = 50;

pub fn poll_key_press() -> Result<Option<KeyCode>, PromptError> {
    if !event::poll(Duration::from_millis(POLL_EVENT_DURATION_MS))? {
        return Ok(None);
    }

    if let Event::Key(event) = event::read()? {
        if event.is_release() || event.is_repeat() {
            return Ok(None);
        }

        return Ok(Some(event.code))
    }

    return Ok(None);
}