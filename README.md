# Site Monitor

![Rust](https://img.shields.io/badge/Rust-%3E%3D1.85-orange?logo=rust)
![Java](https://img.shields.io/badge/Java-API-blue?logo=openjdk)
![License](https://img.shields.io/badge/license-MIT-green)

A self-hosted uptime monitor. It checks your websites every 10 seconds, stores the results, and tells you on Discord when one of them goes down.

> [!NOTE]
> This project is still in progress. The worker is functional tho. See the [roadmap](ROADMAP.md) for what is coming next.

## How it works

1. The **worker** asks the API which websites to monitor, visits them all in parallel, and sends back the results.
2. The **API** stores the results and decides whether a website is up or down.
3. The **bot** lets you manage and query your websites from Discord.

The format of the messages exchanged with the API and the worker is described in the [worker contract](contract/worker-contract.md), and the format between the API and the discord bot is detailed in the [bot contract](contract/bot-contract.md).

## Features

- **Parallel checks**: all websites are visited at the same time, with a 10-second timeout.
- **Precise results**: response time, HTTP code, time of the check, and the reason when a website cannot be reached (`timeout`, `dns`...).
- **Survives API outages**: the worker remembers the last known websites and keeps checking them. Results wait in a [circular buffer](crates/worker/src/queue.rs) and are sent once the API is back.

## Getting started

### Requirements

- A recent (>=1.85) stable version of [Rust](https://rustup.rs)
- The API running on `localhost:8080`

### (Current way to) run the worker

```sh
git clone https://github.com/Anthoxoo/site-monitor.git
cd site-monitor
cargo run -p worker
```

### Run the API

*coming soon*

## Project structure

| Folder | Content |
|---|---|
| `crates/worker` | Visits the websites and sends the results |
| `crates/api-client` | Code shared by the worker and the bot to talk to the API |
| `crates/bot` | Discord bot |
| `api` | API and database |
| `contract` | Format of the messages between the API and its clients |

## Stack

### Rust: worker and bot

| Crate | Used for |
|---|---|
| [Tokio](https://crates.io/crates/tokio) | Asynchronous tasks |
| [Reqwest](https://crates.io/crates/reqwest) | HTTP requests |
| [Serde](https://crates.io/crates/serde) | JSON serialization and deserialization |
| [Jiff](https://crates.io/crates/jiff) | Dates and times |
| [Poise](https://crates.io/crates/poise) | Discord bot |

### Java: API

*Coming soon*

## Contributing

Pull requests are welcome. For major changes, please open an issue first to discuss what you would like to change.

## License

[MIT](LICENSE.md)
