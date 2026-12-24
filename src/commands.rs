use pumpkin_plugin_api::command::{CommandError, CommandSender, ConsumedArgs};
use pumpkin_plugin_api::commands::CommandHandler;
use pumpkin_plugin_api::{Result, Server};
use crate::resources::{spawn_resource, create_tool};

pub struct SpawnResourceCmd;
impl CommandHandler for SpawnResourceCmd {
    async fn handle(&self, sender: CommandSender, _server: Server, _args: ConsumedArgs) -> Result<i32, CommandError> {
        spawn_resource(sender.position().unwrap(), sender.world().unwrap()).await;
        Ok(1)
    }
}

pub struct GiveToolT1;
impl CommandHandler for GiveToolT1 {
    async fn handle(&self, sender: CommandSender, _server: Server, _args: ConsumedArgs) -> Result<i32, CommandError> {
        create_tool(&sender.as_player().unwrap()).await;
        Ok(1)
    }
}