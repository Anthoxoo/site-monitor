use api_client::{
    API_URL,
    Status::{DOWN, UNKNOWN, UP},
    Target, get_targets,
};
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
    // if the request is too slow, we might wanna add a ctx.defer()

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

#[poise::command(slash_command)]
async fn remove(ctx: Context<'_>, website: String) -> Result<(), Error> {
    ctx.defer().await?; // allows us more time because discord has an automatic timeout at 3sec and this grants us a 15min cooldown to answer

    let targeted_website = get_target(ctx, website).await;

    if let Some(target) = targeted_website {
        let request = ctx
            .data()
            .client
            .delete(format!("{API_URL}/targets/{}", target.id_url))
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
            200 => {
                ctx.say(format!("The website <{}> has been removed!", target.url))
                    .await?
            }
            404 => {
                ctx.say("This website is not in our database, so we couldn't remove it.")
                    .await?
            }
            500 => {
                ctx.say("An error occured during the process between me and the API.")
                    .await?
            }
            _ => ctx.say("An unknown error occured.").await?,
        };
    }

    Ok(())
}

#[poise::command(slash_command)]
async fn status(ctx: Context<'_>, website: String) -> Result<(), Error> {
    ctx.defer().await?; // allows us more time because discord has an automatic timeout at 3sec and this grants us a 15min cooldown to answer

    let targeted_website = get_target(ctx, website).await;

    if let Some(target) = targeted_website {
        match &target.status {
                UP => {
                    ctx.say(format!("<{}> is currently up and running!", target.url))
                        .await?
                }
                DOWN => {
                    ctx.say(format!("<{}> is unfortunately down.", target.url))
                        .await?
                }
                UNKNOWN => {
                    ctx.say(format!("<{}> is in an unknown state. It is propably due to the website being registered too recently, wait a bit and retry.", target.url))
                        .await?
                }
            };
    }

    Ok(())
}

async fn get_target(ctx: Context<'_>, website: String) -> Option<Target> {
    let all_targets = get_targets(&ctx.data().client).await;

    let all_targets = match all_targets {
        Ok(targets) => targets,
        Err(err) => {
            eprintln!("API is propbably off: {err}");
            ctx.say("The api is off so your request couldn't go further.")
                .await
                .ok();
            return None;
        }
    };

    let targeted_website = all_targets.into_iter().find(|target| target.url == website);

    let targeted_website = match targeted_website {
        Some(target) => target,
        None => {
            ctx.say("This element is not in our database.").await.ok()?;
            return None;
        }
    };

    Some(targeted_website)
}

#[tokio::main]
async fn main() -> Result<(), Error> {
    let token = std::env::var("DISCORD_TOKEN")?;

    let client = ClientBuilder::new()
        .timeout(Duration::from_secs(2)) // 3 secs is the automatic discord timeout
        .build()
        .unwrap();

    let framework = poise::Framework::builder()
        .options(poise::FrameworkOptions {
            commands: vec![ping(), add(), remove(), status()],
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
