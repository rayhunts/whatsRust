# whatsRust

A native WhatsApp desktop client in Rust, for personal use. macOS first, Linux later.

Not affiliated with WhatsApp or Meta. Using an unofficial client may break Meta's
terms and get the account suspended, so test with a spare number.

**Status:** Phase 1. It links to WhatsApp by QR code, but does not show or store
messages yet. Messages that arrive while it is linked will not appear here later.

```sh
cargo run --release -p desktop                    # the app
cargo run --release -p desktop -- --fake-chats    # test data, no connection
cargo test --workspace                            # all tests
cargo run --release -p desktop --features benchmark -- --benchmark
```

Data lives in `~/Library/Application Support/whatsRust`:

- `session.db` holds the device keys. Anyone who copies it can act as this device,
  so never share it. Log out in the app instead of deleting it by hand.
- `fake.db` holds 106,000 fake messages, created by `--fake-chats`. It is safe to delete.

- [CLAUDE.md](CLAUDE.md): layout and engineering rules
- [docs/PRD.md](docs/PRD.md): goals and performance targets
- [docs/PHASES.md](docs/PHASES.md): what is built when
- [docs/PERF.md](docs/PERF.md): measured results

## License

[MIT](LICENSE)
