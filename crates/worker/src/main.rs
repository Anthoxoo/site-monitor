use api_client::{self, Target, get_targets, send_json};
use futures::future::join_all;
use jiff::{Timestamp, Unit};
use reqwest::{Client, ClientBuilder};
use serde::Serialize;
use std::{
    fmt,
    time::{Duration, Instant},
};
use tokio::time;
mod queue;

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

    let mut queue = queue::History::new(); // contains every JsonAnswer, the new ones like the ones from when the api was off
    let mut targets: Vec<Target> = Vec::new();

    let mut interval = time::interval(Duration::from_secs(INTERVAL_SECS));

    loop {
        interval.tick().await;

        if is_internet_up(&client).await {
            let list_websites = get_targets(&client).await;
            if let Ok(websites) = list_websites {
                targets = websites;
            } else {
                let _ = list_websites.map_err(|err| eprintln!("{}", err));
            }

            //even if the api is off we still send the requests that we remember from the previous times
            if !targets.is_empty() {
                let mut futures_vec = Vec::new();

                for website in &targets {
                    futures_vec.push(visit_website(&client, website.id_url, &website.url));
                }

                let answer_vec = join_all(futures_vec).await;

                //putting in the queue in case there is a problem with the api
                for element in answer_vec {
                    queue.push(element);
                }

                // the queue contains every request that came when the api was broken and also the new ones
                // so we can just gather all that and sent try to send it right away
                let final_json = serde_json::to_string_pretty(&queue.get_all()).unwrap();

                if let Err(error) = send_json(&client, final_json).await {
                    // the queue will continue to grow because the api got a problem
                    eprintln!("{error}");
                } else {
                    // the api works (again) so we can clear
                    queue.clear();
                }
            }
        } else {
            eprintln!("CAREFUL: Internet is down");
        }
    }
}

async fn visit_website(client: &Client, id_url: i32, url: &str) -> JsonAnswer {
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

async fn is_internet_up(client: &Client) -> bool {
    // sends a request to cloudfare dns to check if still have the wifi
    let request = client.get("https://1.1.1.1").send().await;
    match request {
        Ok(_) => true,
        Err(_) => false,
    }
}
