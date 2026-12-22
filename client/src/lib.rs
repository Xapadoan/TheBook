
use ratatui::DefaultTerminal;

mod prompt {
    mod carrousel;
    pub use carrousel::carrousel;
    mod error;
    pub use error::PromptError;
    mod input;
    pub use input::input;
    mod select;
    pub use select::select;
    mod poll_key_press;
    pub use poll_key_press::poll_key_press;
    mod prompt_control;
    pub use prompt_control::PromptControl;
    mod yes_no_prompt;
    pub use yes_no_prompt::yes_no_prompt;
}
mod fetcher;

mod view {
    mod view_error;
    pub use view_error::ViewError;
    mod replays_view;
    pub use replays_view::replays_view;
    mod auth_view;
    pub use auth_view::auth_view;
    mod register_to_tournament;
    pub use register_to_tournament::register_to_tournament;
    mod main_view;
    pub use main_view::main_view;
    mod shop_view;
    mod warriors {
        mod main_view;
        pub use main_view::warriors_main_view;
        mod edit_warrior_view;
        mod replace_protection_view;
        mod replace_weapon_view;
        mod right_panel;
        mod select_limb_view;
    }
}
mod show {
    mod main;
    mod show_self {
        mod main;
        mod show_body_part_kind;
        mod show_protection;
        mod show_temporary_handicap;
        mod show_warrior;
        mod show_weapon;
        mod show_fighter;
        mod show_item;
        mod show_body_part;
        mod show_body;
        mod show_health;
    
        pub use main::{ShowSelf, ShowSelfExtended};
    }
    pub use show_self::{ShowSelf, ShowSelfExtended};

    mod show_replay {
        mod main;
        mod show_attack_clumsiness;
        mod show_attack_critical;
        mod show_attack_impossible;
        mod show_attack_missed;
        mod show_attack_success;
        mod show_parry_clumsiness;
        mod show_parry_critical;
        mod show_parry_impossible;

        pub use main::ShowReplay;
    }
    pub use show_replay::ShowReplay;
    mod show_assault;
    mod show_resolution;
    mod show_self_critical_hit;
    mod show_fight_replay;
    pub use show_fight_replay::ShowWarriorFightReplay;
    mod progress_bar;
    pub use progress_bar::{ProgressBar, VerticalGauge};

    pub use main::*;
}

mod widget {
    mod warrior_widget;
    pub use warrior_widget::WarriorWidget;
    mod body_widget;
    mod limb_widget;
    pub use limb_widget::LimbWidget;
    mod weapon_widget;
    pub use weapon_widget::WeaponWidget;
    mod stats_widget;
    pub use stats_widget::StatsWidget;
    mod main_block;
    pub use main_block::MainBlock;
    mod turn_summary_widget;
    pub use turn_summary_widget::TurnSummaryWidget;
}

mod auth {
    mod session;
    pub use session::{read_session, store_session, SessionError};
}

pub fn run(terminal: &mut DefaultTerminal) -> Result<(), view::ViewError> {
    let mut session = view::auth_view(terminal)?;
    view::main_view(&mut session, terminal)?;
    Ok(())
}