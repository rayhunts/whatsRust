# whatsRust

A native WhatsApp desktop client in Rust, for personal use. macOS first, Linux later.

Not affiliated with WhatsApp or Meta. Using an unofficial client may break Meta's
terms and get the account suspended, so test with a spare number.

**Status:** Phase 0. It shows fake chats only and does not connect to WhatsApp.

```sh
cargo run --release -p desktop      # the app
cargo test --workspace              # all tests
cargo run --release -p desktop --features benchmark -- --benchmark
```

The first start creates 106,000 fake messages in
`~/Library/Application Support/whatsRust/fake.db`. Delete that file to start over.

- [CLAUDE.md](CLAUDE.md): layout and engineering rules
- [docs/PRD.md](docs/PRD.md): goals and performance targets
- [docs/PHASES.md](docs/PHASES.md): what is built when
- [docs/PERF.md](docs/PERF.md): measured results
