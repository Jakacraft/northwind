use pumpkin_plugin_api::EntityType::ArmorStand;
use pumpkin_plugin_api::common::NamedColor::{DarkPurple, Gold};
use pumpkin_plugin_api::enchantment::to_roman_numeral;
use pumpkin_plugin_api::events_wit::EntityInteractionAction;
use pumpkin_plugin_api::world::Position;
use pumpkin_plugin_api::{EventHandler, ItemStack, Player, Server, TextComponent, World, events::{
    EventRef,
    PlayerInteractEntityEvent,
}};

pub async fn spawn_resource(position: Position, world: World) {
    let entity = world.spawn_entity(ArmorStand, position).await;
    let scoreboard = world.get_scoreboard();
    let entity_id = TextComponent::text(&*entity.get_id().to_string());
    let entity_id_string = entity.get_id().to_string();
    entity.set_custom_name(entity_id);
    entity.set_custom_name_visible(false);
    entity.set_invulnerable(true);
    entity.add_scoreboard_tag("resource");
    scoreboard.add_score(&*entity_id_string, "health", 20);
}

async fn destroy_resource(target_id: i32, world: World, position: Position)  {
    let t1resource = ItemStack::new("minecraft:iron_ore", 1);
    t1resource.set_custom_name(Option::from(TextComponent::text("T1 Resource").italic(false))).await;
    t1resource.add_lore(TextComponent::text("A Tier 1 Resource").color_named(Gold)).await;
    world.drop_item(position, t1resource).await;
    if let Some(entity) = world.get_entity_by_id(target_id) { entity.remove() }
}

async fn do_resource_damage(target_id: i32, world: World, position: Position) {
    let scoreboard = world.get_scoreboard();
    let target_name = target_id.to_string();
    let health = scoreboard.get_score(&*target_name, "health");
    if health == Option::from(1) {
        destroy_resource(target_id, world, position).await;
        scoreboard.remove_score(&*target_name, "health");
        } else {
        scoreboard.update_score(&*target_name, "health", health.unwrap() - 1, None)
    }
}

pub async fn create_tool(player: &Player) {
    let t1tool = ItemStack::new("minecraft:wooden_pickaxe", 1);
    t1tool.set_custom_name(Option::from(TextComponent::text(&format!("Tool {}", to_roman_numeral(1))).italic(false).color_named(DarkPurple))).await;
    t1tool.add_lore(TextComponent::text("A Tool For Harvesting").color_named(Gold)).await;
    t1tool.add_lore(TextComponent::text("Tier 1 Resources").color_named(Gold)).await;
    t1tool.add_custom_enchantment("northwind:breaktier".into(), 1).await;
    player.get_inventory().give_item(t1tool, false).await;
}

pub struct PlayerInteractEntity;
impl EventHandler<PlayerInteractEntityEvent> for PlayerInteractEntity {
    async fn handle(
        &self,
        _server: Server,
        event: EventRef<'_, PlayerInteractEntityEvent>){
        let Ok(mut interact) = event.get() else { return };
        let interact_world = interact.player.get_world();
        if interact.action == EntityInteractionAction::Attack {
                if let Some(entity) = interact_world.get_entity_by_id(interact.entity_id) {
                    if entity.has_scoreboard_tag("resource") {
                        do_resource_damage(interact.entity_id, interact_world, interact.player.get_position()).await;
                    }
                }
        }
        interact.cancelled = true;
    }
}