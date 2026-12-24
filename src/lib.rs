mod player;
mod resources;
mod commands;

use pumpkin_plugin_api::{Context, Plugin, PluginMetadata, Server, permissions, events::{EventRef, EventHandler, EventPriority, PlayerJoinEvent, PlayerLeaveEvent}, text::TextComponent, EnchantmentBuilder, AttributeModifierSlot};
use pumpkin_plugin_api::command::{Command, CommandNode};
use pumpkin_plugin_api::permission::{Permission, PermissionDefault};
use tracing::*;
use crate::player::PlayerDeath;
use crate::player::PlayerInteract;
use crate::player::PlayerRespawn;
use crate::resources::{PlayerInteractEntity};

struct Northwind;
impl Plugin for Northwind {
    fn new() -> Self {
        Northwind
    }

    fn metadata(&self) -> PluginMetadata {
        PluginMetadata {
            name: "Northwind".into(),
            version: env!("CARGO_PKG_VERSION").into(),
            authors: vec!["Jakacraft".into()],
            description: "Northwind Plugin. Yay!".into(),
            dependencies: vec![],
            permissions: vec![permissions::FS_READ_DATA.into()],
        }
    }

    async fn on_load(&self, context: Context) -> pumpkin_plugin_api::Result<()> {
        info!("[Northwind] COFFEE COFFEE COFFEE!");
        // Event Handlers
        context.register_event_handler(JoinHandler, EventPriority::Normal, true);
        context.register_event_handler(LeaveHandler, EventPriority::Normal, true);
        context.register_event_handler(PlayerInteract, EventPriority::Normal, true);
        context.register_event_handler(PlayerDeath, EventPriority::Normal, false);
        context.register_event_handler(PlayerRespawn, EventPriority::Normal, false);
        context.register_event_handler(PlayerInteractEntity, EventPriority::Normal, true);

        //Permissions
        context.register_permission(&Permission {
            node: "Northwind:use".into(),
            description: "Allows running Northwind Commands".into(),
            default: PermissionDefault::Allow,
            children: vec![],
        })?;

        // Commands
        let command = Command::new(&["northwind".to_string()], "Northwind Command")
            .then(CommandNode::literal("spawnresource").execute(commands::SpawnResourceCmd))
            .then(CommandNode::literal("givetool").execute(commands::GiveToolT1));
        context.register_command(command, "Northwind:use".into()).await;

        //Enchantments
        context.register_enchantment(
            EnchantmentBuilder::new("northwind:breaktier", TextComponent::text("Break Tier"))
            .max_level(3)
            .weight(1)
            .slots([AttributeModifierSlot::MainHand])
        ).await.map_err(|e| e.to_string())?;

        Ok(())
    }

    async fn on_unload(&self, _context: Context) -> pumpkin_plugin_api::Result<()> {
        info!("[Northwind] Gone to get more coffee");
        // someone that's not a caffeine addict come up with more creative logging please
        Ok(())
    }
}

pumpkin_plugin_api::register_plugin!(Northwind);

struct JoinHandler;
impl EventHandler<PlayerJoinEvent> for JoinHandler {
    async fn handle(
        &self,
        _server: Server,
        event: EventRef<'_, PlayerJoinEvent>) {
        let Ok(mut join) = event.get() else { return };
        let name = join.player.get_name();
        join.join_message = TextComponent::text(&format!("{name}, Welcome to Northwind"));
        join.player.respawn().await;
    }
}

struct LeaveHandler;
impl EventHandler<PlayerLeaveEvent> for LeaveHandler {
    async fn handle(
        &self,
        _server: Server,
        event: EventRef<'_, PlayerLeaveEvent>) {
        let Ok(mut leave) = event.get() else { return };
        let name = leave.player.get_name();
        leave.leave_message = TextComponent::text(&format!("{name} left. I'm sure they'll be back..."));
    }
}