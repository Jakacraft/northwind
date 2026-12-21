use pumpkin_plugin_api::{EventHandler, IntoBlockKey, Server};
use pumpkin_plugin_api::events::{EventRef, PlayerDeathEvent, PlayerInteractEvent, PlayerRespawnEvent};
use pumpkin_plugin_api::text::TextComponent;
use pumpkin_plugin_api::world::World;
use pumpkin_plugin_api::scoreboard::NumberFormat;

pub struct PlayerInteract;
impl EventHandler<PlayerInteractEvent> for PlayerInteract {
    async fn handle(
        &self,
        _server: Server,
        mut event: EventRef<'_, PlayerInteractEvent>) {
        let Ok(mut interact) = event.get() else { return };
        let interact_block = interact.block.clone().into_block_key();
        // Doors
        if interact_block == "minecraft:mangrove_door" {
            let world = interact.player.get_world();
            interact.player.teleport((-115.0, 130.0, 107.0), None, None, world).await;
            interact.cancelled = true;
        }
        if interact_block == "minecraft:bamboo_door" {
            let world = interact.player.get_world();
            interact.player.teleport((-115.0, 130.0, 107.0), None, None, world).await;
            interact.cancelled = true;
        }
        if interact_block == "minecraft:spruce_door" {
            let world = interact.player.get_world();
            interact.player.teleport((-115.0, 130.0, 107.0), None, None, world).await;
            interact.cancelled = true;
        }
        if interact_block == "minecraft:dark_oak_door" {
            let world = interact.player.get_world();
            interact.player.teleport((-115.0, 130.0, 107.0), None, None, world).await;
            interact.cancelled = true;
        }
        // Soul Campfires
        if interact_block == "minecraft:soul_campfire" {
            let playerpos = interact.player.get_position();
            tracing::info!("Player position: {:?}", playerpos);
            interact.player.set_respawn_location(playerpos);
            interact.cancelled = true;
        }
    }
}

fn update_high_score(world: &World, name: String, score: i32) {
    let scoreboard = world.get_scoreboard();
    let high_score = scoreboard.get_score(&*name, "high_score");
    if high_score < Option::from(score) {
        scoreboard.update_score(
            &*name,
            "high_score",
            score,
            Some(NumberFormat::Fixed(TextComponent::text("text or smth"))),
        );
    }
}

pub struct PlayerDeath;
impl EventHandler<PlayerDeathEvent> for PlayerDeath {
    async fn handle(
        &self,
        _server: Server,
        event: EventRef<'_, PlayerDeathEvent>) {
        let Ok(mut death) = event.get() else { return };
        let name = death.player.get_name();
        let new_score = death.dropped_exp;
        update_high_score(&death.player.get_world(), name.clone(), new_score);
        death.keep_inventory = true;
        death.death_message = TextComponent::text(&format!("{name}'s body has perished. May their soul live on"));
        death.player.clear_ender_chest().await;
    }
}
pub struct PlayerRespawn;
impl EventHandler<PlayerRespawnEvent> for PlayerRespawn {
    async fn handle(&self,
              _server: Server,
              event: EventRef<'_, PlayerRespawnEvent>) {
        let Ok(mut respawn) = event.get() else { return };
        let _world = respawn.player.get_world();
        // event.player.teleport((-120.0, 120.0, 109.0), Some(-90.0), Some(0.0), world);
        // event.position = (-120.5, 120.0, 109.5);
    }
}