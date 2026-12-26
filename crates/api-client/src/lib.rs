use std::error::Error;

use reqwest::Client;
use serde::Deserialize;

const PORT: i32 = 8080;

#[derive(Deserialize, Debug)]
pub struct Target {
    pub id_url: i32,
    pub url: String,
}

pub async fn get_targets(client: &Client) -> Result<Vec<Target>, Box<dyn Error>> {
    let request = client
        .get(format!("http://localhost:{PORT}/targets"))
        .send()
        .await?
        .text()
        .await?;

    Ok(serde_json::from_str(&request)?)
}

pub async fn send_json(client: &Client, json: String) -> Result<(), Box<dyn Error>> {
    // the contract says that for the /post method, we give it to /checks adress
    client
        .post(format!("http://localhost:{PORT}/checks"))
        .header("Content-Type", "application/json")
        .body(json)
        .send()
        .await?;

    Ok(())
}
