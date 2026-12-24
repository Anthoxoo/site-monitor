use jiff::{Timestamp, Unit};
use reqwest::ClientBuilder;
use std::{
    fmt,
    time::{Duration, Instant},
};

#[derive(Debug)]
enum ErrorWorker {
    Timeout,
    Dns,
    // Ssl,
    // Refused,
    Unknown,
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

// impl std::fmt::Display for ErrorWorker {}

#[tokio::main]
async fn main() {
    let url = "http://localhost:9999";

    let mut error: Option<ErrorWorker> = None;

    let client = ClientBuilder::new()
        .timeout(Duration::from_secs(5))
        .build()
        .unwrap();

    let current_time = Timestamp::now();
    let start_chrono = Instant::now();

    let req = client.get(url).send().await;

    let mut ms_spent = Some(start_chrono.elapsed().as_millis());

    match req {
        Ok(code) => println!("{}", code.status().to_string()),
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
            println!("{}", e.to_string());
        }
    };

    match ms_spent {
        Some(duration) => println!("{}ms", duration),
        _ => (),
    }

    match error {
        Some(err) => println!("{err}"),
        None => (),
    }

    println!("{}", current_time.round(Unit::Second).unwrap().to_string());

    // send the json
}
