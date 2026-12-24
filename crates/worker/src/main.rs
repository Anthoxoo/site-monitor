use jiff::{Timestamp, Unit};
use reqwest::ClientBuilder;
use serde::Serialize;
use std::{
    fmt,
    time::{Duration, Instant},
};

#[derive(Serialize)]
#[serde(rename_all(serialize = "snake_case"))]
enum ErrorWorker {
    Timeout,
    Dns,
    // Ssl,
    // Refused,
    Unknown,
}

#[derive(Serialize)]
struct JsonAnswer {
    id_url: i32,
    utc_time_checked: Timestamp,
    ms_response_time: Option<u128>,
    http_code: Option<u16>,
    error: Option<ErrorWorker>,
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
    let url = "https://github.com";

    let mut error: Option<ErrorWorker> = None;
    let mut http_code: Option<u16> = None;

    let client = ClientBuilder::new()
        .timeout(Duration::from_secs(5))
        .build()
        .unwrap();

    let current_time = Timestamp::now();
    let start_chrono = Instant::now();

    let req = client.get(url).send().await;

    let mut ms_spent = Some(start_chrono.elapsed().as_millis());

    match req {
        Ok(code) => http_code = Some(code.status().as_u16()),
        Err(e) => {
            ms_spent = None;

            if e.is_timeout() {
                error = Some(ErrorWorker::Timeout);
            } else if e.is_dns() {
                error = Some(ErrorWorker::Dns);
            // TODO LATER, PRETTY HARD
            // } else if e.is_connect() {
            //     // to precise
            //     // seems very hard to do tbh, is it ssl or refused ?
            } else {
                error = Some(ErrorWorker::Unknown);
            }
        }
    };
    // send the json
    let answer = JsonAnswer {
        id_url: 3,
        utc_time_checked: current_time.round(Unit::Second).unwrap(),
        ms_response_time: ms_spent,
        http_code: http_code,
        error: error,
    };

    println!("{}", serde_json::to_string_pretty(&answer).unwrap());
}
