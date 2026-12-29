use api_client::API_URL;
use poise::serenity_prelude as serenity;
use reqwest::{Client, ClientBuilder};
use std::time::Duration;

type Error = Box<dyn std::error::Error + Send + Sync>; // shortcut for the errors
type Context<'a> = poise::Context<'a, Data, Error>; // context of a message

// this looks like magic but it allows to have a client shared for the whole bot and during its whole life,
// we put the struct inside the setup of the bot so we have a client inside and then, we can acces its fields using
// .data().client .
struct Data {
    client: Client,
}

#[poise::command(slash_command)]
async fn ping(ctx: Context<'_>) -> Result<(), Error> {
    ctx.say("pong").await?;
    Ok(())
}

#[poise::command(slash_command)]
async fn add(ctx: Context<'_>, website: String) -> Result<(), Error> {
    let request = ctx
        .data()
        .client
        .post(format!("{API_URL}/targets"))
        .header("Content-Type", "application/json")
        .body(serde_json::json!({ "url": website }).to_string())
        .send()
        .await;

    let request = match request {
        Ok(req) => req,
        Err(err) => {
            eprintln!("API is propbably off: {err}");
            ctx.say("The api is off so your request couldn't go further.")
                .await?;
            return Ok(());
        }
    };

    match request.status().as_u16() {
        201 => ctx.say("The website is now under surveillance!").await?,
        400 => {
            ctx.say(
                "The url is not writtent correctly, do not forget http://<url> or https://<url> .",
            )
            .await?
        }
        409 => {
            ctx.say("This website is already under surveillance in our database!")
                .await?
        }
        500 => {
            ctx.say("An error occured during the process between me and the API.")
                .await?
        }
        _ => ctx.say("An unknown error occured.").await?,
    };

    Ok(())
}

#[tokio::main]
async fn main() -> Result<(), Error> {
    let token = std::env::var("DISCORD_TOKEN")?;

    let client = ClientBuilder::new()
        .timeout(Duration::from_secs(2)) // 3 secs is the default discord timeout
        .build()
        .unwrap();

    let framework = poise::Framework::builder()
        .options(poise::FrameworkOptions {
            commands: vec![ping(), add()],
            // .. means every other fields, we dont want to type every 20+ fields to set them to default.
            ..Default::default()
        })
        .setup(move |ctx, _ready, framework| {
            Box::pin(async move {
                poise::builtins::register_globally(ctx, &framework.options().commands).await?;
                Ok(Data { client })
            })
        })
        .build();

    serenity::ClientBuilder::new(token, serenity::GatewayIntents::empty())
        .framework(framework)
        .await?
        .start()
        .await?;
    Ok(())
}
