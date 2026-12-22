use pumpkin_plugin_api::command::{CommandError, CommandSender, ConsumedArgs};
use pumpkin_plugin_api::commands::CommandHandler;
use pumpkin_plugin_api::{Result, Server};
use crate::resources::spawn_resource;

pub struct SpawnResourceCmd;
impl CommandHandler for SpawnResourceCmd {
    async fn handle(&self, sender: CommandSender, _server: Server, _args: ConsumedArgs) -> Result<i32, CommandError> {
        spawn_resource(sender.position().unwrap(), sender.world().unwrap()).await;
        Ok(1)
    }
}