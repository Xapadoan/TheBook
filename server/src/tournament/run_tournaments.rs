use std::collections::HashMap;

use chrono::Utc;
use shared::{
    equipment::weapon::Weapon,
    inventory::Inventory,
    name::Name,
    player::{Player, PlayerBuilder},
    random::Random,
    tournament::Tournament, unique_entity::UniqueEntity, warrior::Warrior,
};
use sqlx::{MySql, Pool, Transaction};
use uuid::Uuid;

use crate::{
    repository::{
        RepositoryCreate, RepositoryDelete, RepositoryList, RepositoryUpdate, sql_repository::{
            QueryBuilder, RepositoryCreateTrx, RepositoryReadTrx, RepositorySearchTrx, RepositoryUpdateTrx, bodies::BodiesRepository, players::{CreatePlayerSchema, PlayerFinalModel, PlayersQueryBuilder}, players_inventories::{
                CreatePlayerInventorySchema,
                CreatePlayerInventorySlotSchema,
                PlayerInventoriesSearchParams,
                PlayerInventoryFinalModel,
                PlayersInventoriesRepository,
                UpdatePlayerInventorySchema
            }, tournaments::{TournamentSearchParams, UpdateTournamentSchema}, tournaments_warriors::TournamentsWarriorsRepository, warriors::{CreateWarriorSchema, WarriorFinalModel, WarriorsRepository}, weapons::{CreateWeaponSchema, WeaponsQueryBuilder}
        }
    }, tournament::{auto_tournament::AutoTournament, bot_player_builder::BotPlayerBuilder}, warrior::WarriorManager
};

use super::manager::TournamentManagerError;

pub async fn run_tournaments<'a, T, P>(
    tournaments_repo: &T,
    players_repo: &P,
    players_inventories_repo: &PlayersInventoriesRepository<'a>,
    tournaments_warriors_repo: &TournamentsWarriorsRepository<'a>,
    db_pool: &Pool<MySql>,
) -> Result<(), TournamentManagerError>
where
    T: RepositoryList<Tournament, TournamentSearchParams> +
        RepositoryUpdate<Tournament, UpdateTournamentSchema>,
    P: RepositoryCreate<Player, CreatePlayerSchema> +
        RepositoryReadTrx<PlayerFinalModel> +
        RepositoryDelete,
{
    let warriors_repo = WarriorsRepository::new(db_pool);

    let warriors_manager = WarriorManager::new(&warriors_repo);
    let mut available_tournaments = tournaments_repo.list(&TournamentSearchParams { already_started: false }).await?;
    for tournament in available_tournaments.iter_mut() {
        let mut trx = db_pool.begin().await?;
        let bodies_repo = BodiesRepository::new();
        eprintln!("[DEBUG] Running tournament {} ({})", tournament.name(), tournament.uuid().to_string());
        let contestants = tournaments_warriors_repo.list_contestants(tournament.uuid())
            .await?;
        if let Err(_) = tournament.set_contestants(contestants) {
            eprintln!("[ERROR] tournament {} could not run", tournament.uuid());
        }
        warriors_manager.apply_passive_healing(&tournament.contestants_ids(), &mut trx).await?;
        eprintln!("[WARN] Bot Player should be deleted no matter what happens, this is not the case");
        let bot_player = gen_bot_player(
            tournament,
            players_repo,
            &warriors_repo,
            players_inventories_repo,
            &mut trx,
        ).await?;
        tournaments_repo.update(tournament.uuid(), &UpdateTournamentSchema { started_at: Utc::now() }).await?;
        tournament.auto(&warriors_repo, &bodies_repo, &mut trx).await?;
        for (player_uuid, contestants) in tournament.contestants().clone() {
            let mut gains_for_player = Inventory::new(
                Uuid::new_v4(),
                0,
                HashMap::new()
            );
            for warrior_uuid in contestants {
                if let Some(inventory) = tournament.take_contestant_inventory(&warrior_uuid) {
                    gains_for_player.join(inventory);
                }
            }

            let inventory_uuid = players_inventories_repo.search_trx(&PlayerInventoriesSearchParams { player_uuids: vec![player_uuid.clone()] }, &mut trx).await?;
            if inventory_uuid.is_empty() {
                return Err(TournamentManagerError::new(&format!("Inventory not found for player {player_uuid}")));
            }
            let inventory_model = players_inventories_repo.read_trx(&inventory_uuid[0], &mut trx).await?;
            let player_inventory = Inventory::try_from(inventory_model)?;

            let gained_items: Vec<CreatePlayerInventorySlotSchema> = gains_for_player.items()
                .values()
                .map(|gained_item| {
                    CreatePlayerInventorySlotSchema::from_item(player_inventory.uuid(), &gained_item)
                })
                .collect();
            players_inventories_repo.update_trx(&inventory_uuid[0], &UpdatePlayerInventorySchema {
                gold: player_inventory.gold() + gains_for_player.gold(),
                items_to_create: gained_items,
                items_to_delete: vec![],
            }, &mut trx).await?;
        }
        // self.repo.delete(&uuid).await?;
        trx.commit().await?;
        players_repo.delete(bot_player.uuid()).await?;
    }
    Ok(())
}

async fn gen_bot_player<'a, P, W, I>(
    tournament: &mut Tournament,
    players_repo: &P,
    warriors_repo: &W,
    inventory_repo: &I,
    trx: &mut Transaction<'a, MySql>,
) -> Result<Player, TournamentManagerError>
where
    P: RepositoryReadTrx<PlayerFinalModel>,
    W: RepositoryCreateTrx<WarriorFinalModel, CreateWarriorSchema>,
    I: RepositoryCreateTrx<PlayerInventoryFinalModel, CreatePlayerInventorySchema>,
{
    let mut bot_builder = BotPlayerBuilder::new(tournament);
    bot_builder.build_username()?;
    bot_builder.build_display_name()?;
    bot_builder.build_warriors()?;
    let bot_player = bot_builder.build();

    let warriors_missing = tournament.max_contestants() - tournament.number_of_contestants();

    let player_schema = CreatePlayerSchema::new(bot_player.username());
    PlayersQueryBuilder::create_query(&player_schema)
        .execute(&mut **trx)
        .await?;
    let mut i = 0;
    while i < warriors_missing {
        let weapon = Weapon::random();
        let weapon_schema = CreateWeaponSchema::from(weapon);
        WeaponsQueryBuilder::create_query(&weapon_schema)
            .execute(&mut **trx)
            .await?;
        let warrior = Warrior::random();
        let warrior_schema = CreateWarriorSchema::new(
            warrior,
            &player_schema.uuid,
            &weapon_schema.uuid,
        );
        let final_schema = warriors_repo.create_trx(&warrior_schema, trx).await?;
        let warrior = Warrior::try_from(final_schema)?;
        tournament.add_contestant(&player_schema.uuid, &warrior)?;
        i += 1;
    }

    let inventory_schema = CreatePlayerInventorySchema::new(&player_schema.uuid.to_string());
    inventory_repo.create_trx(&inventory_schema, trx).await?;

    let bot_player_model = players_repo.read_trx(&player_schema.uuid, trx).await?;
    let bot_player = Player::try_from(bot_player_model)?;

    Ok(bot_player)
}
