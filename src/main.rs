use anyhow::Context as _;
use dashmap::DashMap;
use poise::futures_util::StreamExt;
use poise::serenity_prelude::{
    ButtonStyle, ChannelId, ClientBuilder, CreateActionRow, CreateButton, GatewayIntents
};
use rand::seq::SliceRandom;
use shuttle_runtime::SecretStore;
use shuttle_serenity::ShuttleSerenity;
use std::sync::Arc;

mod characters;
mod games;
mod lines;
mod questions;

struct Data {
    players_points: Arc<
        DashMap<
            (
                poise::serenity_prelude::GuildId,
                poise::serenity_prelude::UserId,
            ),
            i32,
        >,
    >,
} // User data, which is stored and accessible in all command invocations
type Error = Box<dyn std::error::Error + Send + Sync>;
type Context<'a> = poise::Context<'a, Data, Error>;

/// Responds with "world!"
#[poise::command(slash_command, prefix_command)]
async fn hello(ctx: Context<'_>) -> Result<(), Error> {
    ctx.say("world!").await?;
    Ok(())
}

///Sends a random voiceline from the games
#[poise::command(slash_command, prefix_command)]
async fn line(ctx: Context<'_>) -> Result<(), Error> {
    let random_line_to_send = crate::lines::random_line();
    match random_line_to_send {
        Some(line) => {
            let embed = poise::serenity_prelude::CreateEmbed::new()
                .title(line)
                .color(0xB3000C);
            ctx.send(poise::CreateReply::default().embed(embed)).await?;
        }
        None => {
            ctx.say("I don't know of any such weakling!👺").await?;
        }
    }
    Ok(())
}

///Sends picture of mentioned character
#[poise::command(slash_command, prefix_command)]
async fn character(
    ctx: Context<'_>,
    #[description = "Character name"]
    #[rest]
    char_name: String,
) -> Result<(), Error> {
    let name = char_name.to_uppercase();
    let image_link = crate::characters::get_image(&name);

    match image_link {
        Some(link) => {
            let embed = poise::serenity_prelude::CreateEmbed::new()
                .title(name.clone())
                .description(match name.as_str() {
                    "HEIHACHI" => "Finally! An opponent worthy of my time!👺",
                    "JINPACHI" => "FATHER?!👺",
                    "KAZUYA" => "I will crease your J's, son!👺",
                    _ => "Another weakling to be vanquished! 👺",
                })
                .image(link)
                .color(0xB3000C);
            ctx.send(poise::CreateReply::default().embed(embed)).await?;
        }
        None => {
            ctx.say("I know of no such weakling by this name!👺")
                .await?;
        }
    }
    Ok(())
}

///Sends info about mentioned game
#[poise::command(slash_command, prefix_command)]
async fn game(
    ctx: Context<'_>,
    #[description = "Game name or keyword(s)"]
    #[rest]
    game_name: String,
) -> Result<(), Error> {
    let game = crate::games::get_game(&game_name);
    match game {
        Some(game) => {
            let complete_description = format!(
                "{}\n\nReleased on: {} 📅",
                game.description, game.release_date
            );
            let embed = poise::serenity_prelude::CreateEmbed::new()
                .title(game.title)
                .description(complete_description)
                .image(game.image_url)
                .color(0xB3000C);
            ctx.send(poise::CreateReply::default().embed(embed)).await?;
        }
        None => {
            ctx.say("There is no part of history that matches your foolish blabbering!👺")
                .await?;
        }
    }
    Ok(())
}

///Sends leaderboard table
#[poise::command(slash_command, prefix_command)]
async fn points(ctx: Context<'_>) -> Result<(), Error> {
    let current_guild_id = match ctx.guild_id() {
        Some(id) => id,
        None => {
            ctx.say("Comanda valabila doar pentru servere").await?;
            return Ok(());
        }
    };
    let leaderboard = &ctx.data().players_points;
    let mut leaderboard_current_guild: Vec<(poise::serenity_prelude::UserId, i32)> = Vec::new();
    for entry in leaderboard.iter() {
        let ((guild_id, user_id), points) = (entry.key(), entry.value());
        if guild_id == &current_guild_id {
            leaderboard_current_guild.push((*user_id, *points));
        }
    }
    leaderboard_current_guild.sort_by(|a, b| b.1.cmp(&a.1));
    if leaderboard_current_guild.is_empty() {
        let empty_leaderboard_embed = poise::serenity_prelude::CreateEmbed::new()
            .title("Who?")
            .description("There is nobody strong enough that I have taken notice of yet!")
            .color(0xB3000C);
        ctx.send(poise::CreateReply::default().embed(empty_leaderboard_embed))
            .await?;
        return Ok(());
    }
    let mut player_names_scores = String::new();
    let mut position = 1;
    for (user_id, points) in leaderboard_current_guild {
        player_names_scores.push_str(&format!(
            "{}. <@{}> - {} points\n",
            position, user_id, points
        ));
        position += 1;
    }
    let embed = poise::serenity_prelude::CreateEmbed::new()
        .title("Strongest weaklings")
        .description(player_names_scores)
        .color(0xB3000C);
    ctx.send(poise::CreateReply::default().embed(embed)).await?;
    Ok(())
}

async fn get_channel(
    ctx: &poise::serenity_prelude::Context,
    guild_id: poise::serenity_prelude::GuildId,
) -> Option<poise::serenity_prelude::ChannelId> {
    if let Some(guild) = ctx.cache.guild(guild_id) {
        for channel in guild.channels.values() {
            if channel.kind == poise::serenity_prelude::ChannelType::Text {
                return Some(channel.id);
            }
        }
    }
    None
}

async fn periodic_quiz(
    ctx: poise::serenity_prelude::Context,
    guild_id: poise::serenity_prelude::GuildId,
    leaderboard: Arc<
        DashMap<
            (
                poise::serenity_prelude::GuildId,
                poise::serenity_prelude::UserId,
            ),
            i32,
        >,
    >,
) {
    loop {
        let channel_id_result = get_channel(&ctx, guild_id).await;
        let channel_id:ChannelId = match channel_id_result {
            Some(id) => id,
            None => {
                tokio::time::sleep(tokio::time::Duration::from_secs(60)).await;
                continue;
            }
        };
        let random_question_data_result = crate::questions::get_random_question();
        let random_question_data = match random_question_data_result {
            Some(q) => q,
            None => {
                tokio::time::sleep(tokio::time::Duration::from_secs(60)).await;
                continue;
            }
        };
        let question = random_question_data.question;
        let answers = vec![
            (
                random_question_data
                    .correct_answer,
                "right",
            ),
            (
                random_question_data
                    .wrong_answer1,
                "wrong1",
            ),
            (
                random_question_data
                    .wrong_answer2,
                "wrong2",
            ),
            (
                random_question_data
                    .wrong_answer3,
                "wrong3",
            ),
        ];
        let mut buttons = Vec::new();
        for (label, truth_state) in answers {
            buttons.push(
                CreateButton::new(truth_state)
                    .label(label)
                    .style(ButtonStyle::Primary),
            );
        }
        buttons.shuffle(&mut rand::thread_rng());
        let embed = poise::serenity_prelude::CreateEmbed::new()
            .title("QUIZ TIME! 👺")
            .description(question)
            .color(0xB3000C)
            .footer(poise::serenity_prelude::CreateEmbedFooter::new(
                "You've got 20 seconds to answer!",
            ));
        let msg_result = channel_id
            .send_message(
                &ctx,
                poise::serenity_prelude::CreateMessage::new()
                    .embed(embed)
                    .components(vec![CreateActionRow::Buttons(buttons)]),
            )
            .await;
        let mut msg = match msg_result {
            Ok(m) => m,
            Err(_) => {
                println!("Failed to send message to channel {:?} in guild {:?}", channel_id, guild_id);
                tokio::time::sleep(tokio::time::Duration::from_secs(60)).await;
                continue;
            }
        };
        let mut solved = false;
        let mut collector = msg
            .await_component_interactions(&ctx)
            .timeout(tokio::time::Duration::from_secs(20))
            .stream();
        let mut responded_users = Vec::new();
        let already_answered_embed = poise::serenity_prelude::CreateEmbed::new()
            .title("What a weak attempt at cheating!")
            .description("You already answered wrongly! You can try to answer the next one.")
            .color(0xB3000C);
        while let Some(interaction) = collector.next().await {
            let user_id = interaction.user.id;
            let pressed_id = interaction.data.custom_id.as_str();
            if !responded_users.contains(&user_id) {
                responded_users.push(user_id);
                match pressed_id {
                    "right" => {
                        let winner_embed = poise::serenity_prelude::CreateEmbed::new()
                            .title("We have a winner!")
                            .description(format!(
                                "Congratulations! <@{}>! You have received a point!",
                                user_id
                            ))
                            .color(0x00FF00);
                        let _ = interaction
                            .create_response(
                                &ctx,
                                poise::serenity_prelude::CreateInteractionResponse::UpdateMessage(
                                    poise::serenity_prelude::CreateInteractionResponseMessage::new(
                                    )
                                    .embed(winner_embed)
                                    .components(vec![]),
                                ),
                            )
                            .await;
                        solved = true;
                        *leaderboard.entry((guild_id, user_id)).or_insert(0) += 1;
                        break;
                    }
                    _ => {
                        let loser_embed = poise::serenity_prelude::CreateEmbed::new()
                            .title("Weakling! 👺")
                            .description("Wrong answer! You can try to answer the next one.")
                            .color(0xB3000C);
                        let _ = interaction
                            .create_response(
                                &ctx,
                                poise::serenity_prelude::CreateInteractionResponse::Message(
                                    poise::serenity_prelude::CreateInteractionResponseMessage::new(
                                    )
                                    .embed(loser_embed)
                                    .ephemeral(true),
                                ),
                            )
                            .await;
                    }
                }
            } else {
                let _ = interaction
                    .create_response(
                        &ctx,
                        poise::serenity_prelude::CreateInteractionResponse::Message(
                            poise::serenity_prelude::CreateInteractionResponseMessage::new()
                                .embed(already_answered_embed.clone())
                                .ephemeral(true),
                        ),
                    )
                    .await;
            }
        }
        if !solved {
            let timeout_embed = poise::serenity_prelude::CreateEmbed::new()
                .title("⌛ Time's up!")
                .description("Nobody answered correctly in time.")
                .color(0x555555);

            let _ = &msg
                .edit(
                    &ctx,
                    poise::serenity_prelude::EditMessage::new()
                        .embed(timeout_embed)
                        .components(vec![]),
                )
                .await;
        }
        tokio::time::sleep(tokio::time::Duration::from_secs(5)).await;
    }
}

async fn quiz_servers_manager(
    ctx: poise::serenity_prelude::Context,
    leaderboard: Arc<
        DashMap<
            (
                poise::serenity_prelude::GuildId,
                poise::serenity_prelude::UserId,
            ),
            i32,
        >,
    >,
) {
    let active_quizzes = Arc::new(DashMap::new());
    loop {
        let guilds = ctx.cache.guilds();
        for guild_id in guilds {
            if !active_quizzes.contains_key(&guild_id) {
                active_quizzes.insert(guild_id, true);
                let ctx_clone = ctx.clone();
                let leaderboard_clone = leaderboard.clone();
                tokio::spawn(async move {
                    periodic_quiz(ctx_clone, guild_id, leaderboard_clone).await;
                });
            }
        }
        tokio::time::sleep(tokio::time::Duration::from_secs(30)).await;
    }
}

#[shuttle_runtime::main]
async fn main(#[shuttle_runtime::Secrets] secret_store: SecretStore) -> ShuttleSerenity {
    // Get the discord token set in `Secrets.toml`
    let discord_token = secret_store
        .get("DISCORD_TOKEN")
        .context("'DISCORD_TOKEN' was not found")?;

    let framework = poise::Framework::builder()
        .options(poise::FrameworkOptions {
            commands: vec![line(), character(), game(), points()],
            prefix_options: poise::PrefixFrameworkOptions {
                prefix: Some("Master Mishima! ".into()),
                mention_as_prefix: true,
                ..Default::default()
            },
            ..Default::default()
        })
        .setup(|ctx, _ready, framework| {
            Box::pin(async move {
                poise::builtins::register_globally(ctx, &framework.options().commands).await?;
                let ctx_clone = ctx.clone();
                let players_points = Arc::new(DashMap::new());
                let players_points_quiz = players_points.clone();
                tokio::spawn(async move {
                    quiz_servers_manager(ctx_clone, players_points_quiz).await;
                });
                Ok(Data { players_points })
            })
        })
        .build();

    let intents = GatewayIntents::non_privileged() | GatewayIntents::MESSAGE_CONTENT;

    let client = ClientBuilder::new(discord_token, intents)
        .framework(framework)
        .await
        .map_err(shuttle_runtime::CustomError::new)?;

    Ok(client.into())
}
