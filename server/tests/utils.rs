use std::collections::HashMap;

use shared::{inventory::Inventory, player::Player};
use uuid::Uuid;

pub fn player_is_valid(player: &Player) -> bool {
    assert_eq!(player.username().is_empty(), false, "Username is empty");
    assert_eq!(player.display_name().is_empty(), false, "Display name is empty");

    true
}

pub fn test_player() -> Player {
    let player = Player::new(
        Uuid::new_v4(),
        "test.1234".to_string(),
        "Test".to_string(),
        Inventory::new(Uuid::new_v4(), 0, HashMap::new()),
    );
    assert!(player_is_valid(&player));

    player
}