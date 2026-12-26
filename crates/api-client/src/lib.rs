use std::error::Error;

use serde::Deserialize;

const PORT: i32 = 8080;

#[derive(Deserialize, Debug)]
pub struct Target {
    pub id_url: i32,
    pub url: String,
}

pub async fn get_targets() -> Result<Vec<Target>, Box<dyn Error>> {
    let request = reqwest::get(format!("http://localhost:{PORT}/targetss"))
        .await?
        .text()
        .await?;
    Ok(serde_json::from_str(&request)?)
}
