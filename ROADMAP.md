# Roadmap

This roadmap covers the Rust side of the project: the worker and the Discord bot.

## Done

- [x] Check websites in parallel every 10 seconds
- [x] Measure response time and classify errors
- [x] Keep results in a queue while the API is down
- [x] Keep checking the last known websites while the API is down
- [x] Skip the round when the internet connection is down

## Next

- [ ] Discord bot: `/status`, `/add`, `/remove`, `/stats`, `/incidents`
- [ ] Worker tests
- [ ] Configure the interval, timeout and API address without touching the code
- [ ] Web dashboard

## Later

- [ ] Distinguish `ssl` and `refused` errors
- [ ] Warn before an SSL certificate expires
