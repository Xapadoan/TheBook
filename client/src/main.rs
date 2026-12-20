use std::{error, io};

use client::run;
use dotenv;
use ratatui::{Terminal, backend::CrosstermBackend, crossterm::{event::{DisableMouseCapture, EnableMouseCapture}, execute, terminal::{EnterAlternateScreen, LeaveAlternateScreen, disable_raw_mode, enable_raw_mode}}};

pub fn main() -> Result<(), Box<dyn error::Error>> {
    dotenv::from_filename(".env.client").ok();
    enable_raw_mode()?;
    let mut stdout = io::stdout();
    execute!(stdout, EnterAlternateScreen, EnableMouseCapture)?;

    let backend = CrosstermBackend::new(stdout);
    let mut terminal = Terminal::new(backend)?;
    let run_result = run(&mut terminal);

    disable_raw_mode()?;
    execute!(
        terminal.backend_mut(),
        LeaveAlternateScreen,
        DisableMouseCapture,
    )?;
    terminal.show_cursor()?;

    if let Err(err) = run_result {
        eprintln!("Fatal Error: {err}")
    }

    Ok(())
}
