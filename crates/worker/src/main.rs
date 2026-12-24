use jiff::{Timestamp, Unit};
use reqwest::ClientBuilder;
use std::time::{Duration, Instant};

#[tokio::main]
async fn main() {
    let url = "localhost:9999";

    let mut error: Option<String> = None;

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
                error = Some(String::from("timeout"));
            } else if e.is_dns() {
                error = Some(String::from("dns"));
            } else if e.is_connect() {
                // to precise
                error = Some(String::from("ssl or refused"));
            } else {
                error = Some(String::from("unknown"));
            }
            println!("{}", e.to_string());
        }
    };

    match ms_spent {
        Some(duration) => println!("{}ms", duration),
        _ => ms_spent = None,
    }

    match error {
        Some(err) => println!("{err}"),
        None => (),
    }

    println!("{}", current_time.round(Unit::Second).unwrap().to_string());

    // send the json
}
