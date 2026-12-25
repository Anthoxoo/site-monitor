use futures::future::join_all;
use jiff::{Timestamp, Unit};
use reqwest::{Client, ClientBuilder};
use serde::{Deserialize, Serialize};
use std::{
    fmt,
    time::{Duration, Instant},
};
use tokio::time;

const INTERVAL_SECS: u64 = 10;

#[derive(Serialize)]
#[serde(rename_all = "snake_case")]
enum ErrorWorker {
    Timeout,
    Dns,
    // Ssl,
    // Refused,
    Unknown,
}

#[derive(Serialize)]
#[serde(rename_all = "snake_case")]
struct JsonAnswer {
    id_url: i32,
    utc_time_checked: Timestamp,
    ms_response_time: Option<u128>,
    http_code: Option<u16>,
    error: Option<ErrorWorker>,
}

#[derive(Deserialize)]
struct Target {
    id_url: i32,
    url: String,
}

impl std::fmt::Display for ErrorWorker {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        let text = match self {
            ErrorWorker::Timeout => "timeout",
            ErrorWorker::Dns => "dns",
            // ErrorWorker::Refused => "refused",
            // ErrorWorker::Ssl => "ssl",
            ErrorWorker::Unknown => "unknown",
        };

        write!(f, "{text}")
    }
}

#[tokio::main]
async fn main() {
    let client = ClientBuilder::new()
        .timeout(Duration::from_secs(5))
        .build()
        .unwrap();

    let mut interval = time::interval(Duration::from_secs(INTERVAL_SECS));

    let test_json = r#"[
        { "id_url": 12, "url": "https://github.com" },
        { "id_url": 13, "url": "https://youtube.com" }
    ]"#;

    loop {
        interval.tick().await;

        let list_websites: Vec<Target> = serde_json::from_str(&test_json).unwrap();

        if !list_websites.is_empty() {
            let mut futures_vec = Vec::new();

            for website in list_websites {
                futures_vec.push(visit_website(&client, website.id_url, website.url));
            }

            let answer_vec = join_all(futures_vec).await;

            let final_json = serde_json::to_string_pretty(&answer_vec).unwrap();
            println!("{final_json}");
        }
    }
}

async fn visit_website(client: &Client, id_url: i32, url: String) -> JsonAnswer {
    let mut error: Option<ErrorWorker> = None;
    let mut http_code: Option<u16> = None;

    let current_time = Timestamp::now();
    let start_chrono = Instant::now();

    let req = client.get(url).send().await;

    let mut ms_spent = Some(start_chrono.elapsed().as_millis());

    match req {
        Ok(code) => http_code = Some(code.status().as_u16()),
        Err(e) => {
            ms_spent = None;
            error = Some(classify_error(e));
        }
    };
    // send the json
    JsonAnswer {
        id_url: id_url,
        utc_time_checked: current_time.round(Unit::Second).unwrap(),
        ms_response_time: ms_spent,
        http_code: http_code,
        error: error,
    }
}

fn classify_error(error: reqwest::Error) -> ErrorWorker {
    if error.is_timeout() {
        ErrorWorker::Timeout
    } else if error.is_dns() {
        ErrorWorker::Dns
    // TODO LATER, PRETTY HARD
    // } else if e.is_connect() {
    //     // to precise
    //     // seems very hard to do tbh, is it ssl or refused ?
    } else {
        ErrorWorker::Unknown
    }
}
