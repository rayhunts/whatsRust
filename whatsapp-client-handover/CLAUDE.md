# Engineering rules

## Layout
- `crates/core`: whatsapp-rust, commands and events. No UI imports.
- `crates/storage`: app database, migrations, queries. Separate from the library's session store.
- `crates/app`: GPUI and GPUI Kit views and state.

The library runs on Tokio and talks to the UI through bounded channels. One storage writer batches inserts.

## Rules
- No blocking work on the UI thread: no database, network, file or image decoding.
- Virtualize every long list. Paginate by `(timestamp, id)`, never by `OFFSET`.
- SQLite in WAL mode, with indexes checked by `EXPLAIN QUERY PLAN`.
- Message inserts are idempotent, keyed by account, chat, sender and message ID.
- Bounded channels and caches. Never silently drop a message event.
- No `unwrap` on runtime data. Show errors to the user.
- Measure release builds before optimizing. Record results in `docs/PERF.md`.
- Never log message text, phone numbers or keys.
- Never add bulk or automated messaging.
