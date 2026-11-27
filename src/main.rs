use dotenvy::dotenv;
use serenity::all::{Command, InstallationContext, InteractionContext};
use serenity::async_trait;
use serenity::builder::{
    CreateAttachment, CreateCommand, CreateInteractionResponse, CreateInteractionResponseMessage,
};
use serenity::model::application::Interaction;
use serenity::model::gateway::Ready;
use serenity::prelude::*;

struct Handler;

#[async_trait]
impl EventHandler for Handler {
    async fn interaction_create(&self, ctx: Context, interaction: Interaction) {
        if let Interaction::Command(command) = interaction
            && command.data.name == "testosterone"
        {
            let attachment = match CreateAttachment::path("./testosterone.webp").await {
                Ok(a) => a,
                Err(e) => {
                    eprintln!("Error loading attachment: {e:?}");
                    return;
                }
            };

            let data = CreateInteractionResponseMessage::new().add_file(attachment);

            let builder = CreateInteractionResponse::Message(data);

            if let Err(e) = command.create_response(&ctx.http, builder).await {
                eprintln!("Error responding to slash command: {e:?}");
            }
        }
    }

    async fn ready(&self, ctx: Context, ready: Ready) {
        println!("{} is connected!", ready.user.name);

        let command = CreateCommand::new("testosterone")
            .description("true...")
            .contexts(vec![
                InteractionContext::Guild,
                InteractionContext::BotDm,
                InteractionContext::PrivateChannel,
            ])
            .integration_types(vec![InstallationContext::Guild, InstallationContext::User]);

        if let Err(e) = Command::create_global_command(&ctx.http, command).await {
            eprintln!("Error creating global command: {e:?}");
        }
    }
}

#[tokio::main]
async fn main() {
    dotenv().ok();
    let token = std::env::var("DISCORD_TOKEN").expect("Missing DISCORD_TOKEN environment variable");

    let intents = GatewayIntents::GUILD_MESSAGES | GatewayIntents::DIRECT_MESSAGES;

    let mut client = Client::builder(&token, intents)
        .event_handler(Handler)
        .await
        .expect("Error creating client");

    if let Err(e) = client.start().await {
        eprintln!("Client error: {e:?}");
    }
}
