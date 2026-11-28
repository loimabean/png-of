use std::path::PathBuf;

use clap::Parser;
use dotenvy::dotenv;
use serenity::all::{Command, InstallationContext, InteractionContext};
use serenity::async_trait;
use serenity::builder::{
    CreateAttachment, CreateCommand, CreateInteractionResponse, CreateInteractionResponseMessage,
};
use serenity::model::application::Interaction;
use serenity::model::gateway::Ready;
use serenity::prelude::*;

struct Handler {
    command_name: String,
    command_description: String,
    attachment_path: PathBuf
}

#[async_trait]
impl EventHandler for Handler {
    async fn interaction_create(&self, ctx: Context, interaction: Interaction) {
        if let Interaction::Command(command) = interaction
            && command.data.name == self.command_name
        {
            let attachment = match CreateAttachment::path(&self.attachment_path).await {
                Ok(a) => a,
                Err(e) => {
                    eprintln!("Failed to load attachment: {e:?}");
                    return;
                }
            };

            println!("Sending {} to {}...", attachment.filename, command.user.name);

            let data = CreateInteractionResponseMessage::new().add_file(attachment);
            let builder = CreateInteractionResponse::Message(data);
            if let Err(e) = command.create_response(&ctx.http, builder).await {
                eprintln!("Failed to respond to slash command: {e:?}");
            }
        }
    }

    async fn ready(&self, ctx: Context, ready: Ready) {
        println!("{} is connected, awaiting commands...", ready.user.name);

        let command = CreateCommand::new(&self.command_name)
            .description(&self.command_description)
            .contexts(vec![
                InteractionContext::Guild,
                InteractionContext::BotDm,
                InteractionContext::PrivateChannel,
            ])
            .integration_types(vec![InstallationContext::Guild, InstallationContext::User]);

        if let Err(e) = Command::create_global_command(&ctx.http, command).await {
            eprintln!("Failed to create global command: {e:?}");
        }
    }
}

/// a simple Discord bot with a single command that sends a single image
#[derive(clap::Parser)]
#[command(version, about, long_about = None)]
struct Args {
    /// The Discord bot token from the developer portal
    #[arg(short = 't', long, env)]
    discord_token: String,
    /// The command to register
    #[arg(short = 'n', long, env)]
    command_name: String,
    /// The description Discord will display for the command
    #[arg(short = 'd', long, env)]
    command_description: String,
    /// The path of the attachment to be added to the response
    #[arg(short, long, env)]
    attachment_path: PathBuf
}

#[tokio::main]
async fn main() {
    dotenv().ok();

    let args = Args::parse();
    let handler = Handler {
        command_name: args.command_name,
        command_description: args.command_description,
        attachment_path: args.attachment_path,
    };

    let intents = GatewayIntents::GUILD_MESSAGES | GatewayIntents::DIRECT_MESSAGES;
    let mut client = Client::builder(args.discord_token, intents)
        .event_handler(handler)
        .await
        .expect("Failed to create client");

    if let Err(e) = client.start().await {
        eprintln!("Client error: {e:?}");
    }
}
