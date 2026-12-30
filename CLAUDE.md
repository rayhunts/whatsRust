# Engineering rules

## Layout
- `storage`: app database, migrations, queries. Separate from the library's session store.
  - `domain` (plain types), `infrastructure` (SQLite), `application` (storage thread and its client).
- `desktop`: GPUI and GPUI Kit.
  - `application` (starts the connection or the fake chats), `state` (what is loaded and selected), `ui` (views). Dependencies point from `ui` to `state` to `storage`.
- `core` (package `whats-core`, because `core` is Rust's own crate): whatsapp-rust. No UI imports.
  - `domain` (connection states), `infrastructure` (library events, session file), `application` (runs the connection, carries out commands).
  - Only a confirmed removal or the user's own logout may delete `session.db`. See `infrastructure/events.rs`.

Add a folder only when it has code. Keep one topic per file.

## Platform
macOS first, for personal use. Linux later, so keep Mac-only code to a minimum.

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
