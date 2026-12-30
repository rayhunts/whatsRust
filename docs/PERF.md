# Performance results

## Phase 0, 30 December 2026

MacBook with Apple M1 (8 cores), 8 GB memory, 60 Hz display, macOS 27.2.1, Rust 1.101.
Release build, on battery, with a browser and other apps open. Fake data: one chat
of 100,000 messages and 30 chats of 200.

```sh
cargo run --release -p desktop --features benchmark -- --benchmark
```

Keep the window visible, because macOS stops drawing hidden windows.

All times are in milliseconds. Each run opens each kind of chat 30 times and scrolls
800 frames each way at 240 pixels a frame.

| Measure | Target | Run 1 | Run 2 | Run 3 |
|---|---|---|---|---|
| NF2: open the 100,000-message chat, median / worst | under 100 | 16.2 / 18.5 | 16.1 / 17.8 | 16.3 / 20.0 |
| NF2: open a 200-message chat, median / worst | under 100 | 17.2 / 21.1 | 17.2 / 21.1 | 17.3 / 34.5 |
| NF3: work per frame, scrolling to older, p99 / worst | under 16 | 4.6 / 8.9 | 4.3 / 10.2 | 4.5 / 5.4 |
| NF3: work per frame, scrolling to newer, p99 / worst | under 16 | 4.5 / **27.1** | 4.2 / 4.8 | 4.7 / 11.4 |
| Longest gap between frames | - | **3,650** | 26.3 | 25.6 |

- **NF2 passes** in every run. Chat size makes no real difference.
- **NF3 passes** in runs 2 and 3. Run 1 had one late frame out of 1,598 and one pause
  of 3.65 seconds. Neither came back. The cause is unknown: the machine had just
  finished a large build, or the window may have been covered.

### What the numbers mean
- **Open a chat:** from the same call a click makes until the first frame with messages
  is handed to the display. It includes waiting for the next 60 Hz refresh, so about
  16 ms is close to the floor.
- **Work per frame:** main-thread time from the display's signal until the frame is ready
  to submit, from GPUI's own profiler. The time between frames is always about 16.7 ms
  at 60 Hz, so that number cannot be under 16.
