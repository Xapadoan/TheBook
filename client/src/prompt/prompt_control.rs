use ratatui::crossterm::event::KeyCode;

use crate::prompt::PromptError;

#[derive(Debug)]
pub enum PromptControl {
	Enter,
	Quit,
	MoveUp,
	MoveDown,
	MoveLeft,
	MoveRight,
	Yes,
	No,
}
impl TryFrom<KeyCode> for PromptControl {
	type Error = PromptError;
	fn try_from(value: KeyCode) -> Result<Self, Self::Error> {
		if PromptControl::Enter == value {
			return Ok(PromptControl::Enter);
		} else if PromptControl::Quit == value {
			return Ok(PromptControl::Quit);
		} else if PromptControl::MoveDown == value {
			return Ok(PromptControl::MoveDown);
		} else if PromptControl::MoveLeft == value {
			return Ok(PromptControl::MoveLeft);
		} else if PromptControl::MoveRight == value {
			return Ok(PromptControl::MoveRight);
		} else if PromptControl::MoveUp == value {
			return Ok(PromptControl::MoveUp);
		} else if PromptControl::Yes == value {
			return Ok(PromptControl::Yes);
		} else if PromptControl::No == value {
			return Ok(PromptControl::No);
		}
		return Err(PromptError::new(&format!("{} is not a prompt control", value)));
	}
}
impl PartialEq<KeyCode> for PromptControl {
	fn eq(&self, other: &KeyCode) -> bool {
		match self {
			&Self::Enter => {
				other == &KeyCode::Enter
				|| other == &KeyCode::Char('e')
			},
			&Self::Quit => {
				other == &KeyCode::Esc
				|| other == &KeyCode::Char('q')
			},
			&Self::MoveDown => {
				other == &KeyCode::Down
				|| other == &KeyCode::Char('s')
			},
			&Self::MoveLeft => {
				other == &KeyCode::Left
				|| other == &KeyCode::Char('d')
			},
			&Self::MoveRight => {
				other == &KeyCode::Right
				|| other == &KeyCode::Char('a')
			},
			&Self::MoveUp => {
				other == &KeyCode::Up
				|| other == &KeyCode::Char('w')
			},
			&Self::Yes => {
				other == &KeyCode::Char('y')
			},
			&Self::No => {
				other == &KeyCode::Char('n')
			}
		}
	}
}