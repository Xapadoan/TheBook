mod auth {
    mod session {
        pub mod manager;
    }
    mod error;
    pub use session::manager::{SessionManager, SessionManagerError};
}

mod player {
    pub mod warriors {
        mod take_protections;
        pub use take_protections::TakeProtections;
        mod replace_protection;
        pub use replace_protection::ReplaceProtection;
    }

    pub mod inventory {
        mod read_player_inventory_usecase;
        pub use read_player_inventory_usecase::ReadPlayerInventoryUsecase;
    }
}

pub mod replay {
    mod main;
    pub use main::Replay;
    mod fight_replay;
    pub use fight_replay::{FightReplayBuilder, FightReplayBuilderError};
    mod tournament_replay;
    pub use tournament_replay::{TournamentReplayBuilder, TournamentReplayBuilderError};
    mod round_replay;
    pub use round_replay::{RoundReplayBuilder, RoundReplayBuilderError};
    pub mod repository {
        mod replay_repository;
        pub use replay_repository::ReplaysRepository;
    }
    mod read_replay_tournament_usecase;
    pub use read_replay_tournament_usecase::ReadReplayTournamentUsecase;
    mod read_fight_warriors_usecase;
    pub use read_fight_warriors_usecase::ReadFightWarriorsUsecase;
    mod read_fight_usecase;
    pub use read_fight_usecase::ReadFightUsecase;
    mod read_fight_summary_for_warrior_usecase;
    pub use read_fight_summary_for_warrior_usecase::ReadFightSummaryForWarriorUsecase;
}

mod http {
    mod app;
    pub use app::run_server;
    mod transaction;
    mod middlewares {
        mod auth;
        pub use auth::session_auth;
        mod get_player_warrior;
        pub use get_player_warrior::get_player_warrior;
        mod get_player_inventory;
        pub use get_player_inventory::get_player_inventory;
        mod get_tournament;
        pub use get_tournament::get_tournament;
        mod get_replay;
        pub use get_replay::get_replay;
    }
    mod auth {
        mod signup;
        mod routes;
        pub use routes::auth_routes;
    }
    mod shop {
        mod routes;
        mod read;
        pub use routes::shop_routes;
    }
    mod player {
        mod routes;
        mod read;
        pub use routes::player_routes;
        mod inventory {
            mod read;
            mod buy_item;
            mod sell_item;
            mod routes;
            pub use routes::player_inventory_routes;
        }
        mod tournaments {
            mod routes;
            mod new_replays;
            mod register_warriors;
            pub use routes::player_tournaments_routes;
        }
        mod warriors {
            mod routes;
            mod remove_from_replay;
            mod read;
            mod read_all;
            mod level_up;
            mod replace_weapon;
            mod replace_protection;
            mod remove_warrior;
            mod gen_random_warrior;
            pub use routes::player_warriors_routes;
        }
        mod replays {
            mod routes;
            mod search;
            mod read;
            pub use routes::player_replays_routes;
        }
    }
    mod tournaments {
        mod routes;
        mod playable;
        pub use routes::tournaments_routes;
    }
    mod replays {
        mod routes;
        mod fight;
        pub use routes::replay_routes;
    }
}

mod tournament {
    pub mod auto_tournament;
    mod fight;
    pub mod manager;
    mod contestants_registerer;
    pub use contestants_registerer::ContestantsRegisterer;
    mod bot_player_builder;
    mod fight_reward;
    mod run_tournaments;
    pub use run_tournaments::run_tournaments;
}

mod warrior {
    mod apply_passive_healing_usecase;
    pub use apply_passive_healing_usecase::{ApplyPassiveHealingUsecase, ApplyPassiveHealingUsecaseError};
}

pub mod repository {
    mod main;
    pub use main::{Repository, RepositoryError, RepositoryCreate, RepositoryRead, RepositoryList, RepositoryUpdate, RepositoryDelete};
    mod file_repository;
    pub use file_repository::FileRepository;
    pub mod sql_repository {
        mod trx_repository;
        pub use trx_repository::{TrxRepository, RepositoryCreateTrx, RepositoryUpdateTrx, RepositoryReadTrx, RepositorySearchTrx, RepositoryDeleteTrx};
        pub mod weapons {
            mod weapon_model;
            pub use weapon_model::{NewWeaponModel, WeaponKindColumnData, WeaponModel};
            mod weapon_schemas;
            pub use weapon_schemas::{CreateWeaponSchema, UpdateWeaponSchema};
            mod weapons_repository;
            pub use weapons_repository::WeaponsRepository;
        }
        pub mod protections {
            mod protection_model;
            pub use protection_model::{NewProtectionModel, ProtectionKindColumnData, ProtectionModel};
            mod protection_schemas;
            pub use protection_schemas::{CreateProtectionSchema, UpdateProtectionSchema};
            mod protections_repository;
            pub use protections_repository::ProtectionsRepository;
        }
        pub mod bodies {
            mod body_model;
            pub use body_model::BodyModel;
            mod body_schemas;
            pub use body_schemas::{UpdateBodySchema, CreateBodySchema};
            mod bodies_repository;
            pub use bodies_repository::BodiesRepository;
        }
        pub mod body_parts {
            mod body_part_model;
            pub use body_part_model::{BodyPartKindColumnData, BodyPartModel, BodyPartFinalModel};
            mod body_part_schemas;
            pub use body_part_schemas::{CreateBodyPartSchema, UpdateBodyPartSchema};
            mod body_parts_repository;
            pub use body_parts_repository::BodyPartsRepository;
        }
        pub mod warriors {
            mod warrior_model;
            pub use warrior_model::{WarriorModel, WarriorFinalModel};
            mod warrior_schemas;
            pub use warrior_schemas::{CreateWarriorSchema, UpdateWarriorSchema};
            mod warriors_repository;
            pub use warriors_repository::WarriorsRepository;
            mod warriors_search_params;
            pub use warriors_search_params::WarriorsSearchParams;
        }
        pub mod players {
            mod player_model;
            pub use player_model::{PlayerModel, PlayerModelError};
            mod player_schemas;
            pub use player_schemas::{CreatePlayerSchema, UpdatePlayerSchema};
            mod players_repository;
            pub use players_repository::PlayersRepository;
        }
        pub mod tournaments {
            mod tournament_model;
            pub use tournament_model::{TournamentModel, TournamentFinalModel, TournamentWarriorModel};
            mod tournament_schemas;
            pub use tournament_schemas::{CreateTournamentSchema, UpdateTournamentSchema};
            mod tournaments_repository;
            pub use tournaments_repository::{TournamentsRepository, TournamentSearchParams};
        }
        pub mod tournaments_replays {
            mod tournament_replay_model;
            pub use tournament_replay_model::TournamentReplayModel;
            mod tournament_replays_schemas;
            pub use tournament_replays_schemas::CreateTournamentReplaySchema;
            mod tournaments_replays_repository;
            pub use tournaments_replays_repository::TournamentsReplaysRepository;
        }
        pub mod tournaments_warriors {
            mod tournament_warrior_model;
            pub use tournament_warrior_model::TournamentWarriorModel;
            mod tournament_warrior_schemas;
            pub use tournament_warrior_schemas::CreateTournamentWarriorSchema;
            mod tournaments_warriors_repository;
            pub use tournaments_warriors_repository::TournamentsWarriorsRepository;
        }
        pub mod players_inventories {
            mod player_inventories_search_params;
            pub use player_inventories_search_params::PlayerInventoriesSearchParams;
            mod player_inventory_model;
            pub use player_inventory_model::{
                PlayerInventoryModel,
                PlayerInventoryFinalModel,
                PlayerInventoryJoinedSlotModel,
                PlayerInventoryModelError,
            };
            mod player_inventory_schemas;
            pub use player_inventory_schemas::{
                CreatePlayerInventorySchema,
                CreatePlayerInventorySlotSchema,
                UpdatePlayerInventorySchema,
            };
            mod players_inventories_repository;
            pub use players_inventories_repository::PlayersInventoriesRepository;
        }

        pub mod players_replays {
            mod player_replay_model;
            mod players_replays_repository;
            pub use players_replays_repository::PlayersReplaysRepository;
            mod players_replays_schemas;
            pub use players_replays_schemas::{CreatePlayerReplaySchema, UpdatePlayerReplaySchema};
            mod players_replays_search_params;
            pub use players_replays_search_params::PlayersReplaysSearchParams;
        }
        mod pool;
        pub use pool::gen_pool;
    }
}

mod shop {
    mod manager;
    pub use manager::ShopManager;
    mod error;
    pub use error::ShopManagerError;
}

use std::error::Error;

use http::run_server;
use repository::sql_repository::{
    gen_pool,
    players::PlayersRepository,
    players_inventories::PlayersInventoriesRepository,
    tournaments::TournamentsRepository,
    tournaments_warriors::TournamentsWarriorsRepository,
};
use tournament::run_tournaments;

pub async fn run(config: &Config) -> Result<(), Box<dyn Error>> {
    if config.run_tournaments {
        let db_pool = gen_pool().await;
        println!("Running tournaments");
        run_tournaments(
            &TournamentsRepository::new(&db_pool),
            &PlayersRepository::new(),
            &PlayersInventoriesRepository::new(&db_pool),
            &TournamentsWarriorsRepository::new(&db_pool),
            &db_pool,
        ).await?;
        eprintln!("[DEBUG] Tournaments run OK");
    }
    if config.start_server {
        run_server().await;
    }
    Ok(())
}

pub struct Config {
    run_tournaments: bool,
    start_server: bool,
}

impl Config {
    pub fn new(args: &[String]) -> Self {
        let mut config = Self {
            run_tournaments: false,
            start_server: false,
        };

        for arg in args {
            if arg == "--run-tournaments" {
                config.run_tournaments = true;
            } else if arg == "--start-server" {
                config.start_server = true;
            }
        }
        config
    }
}
