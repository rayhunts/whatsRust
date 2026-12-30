# Product requirements

## Goal
A fast, light, native desktop client that links to a WhatsApp account as a companion device, with its own interface design. A second goal is learning how to build high-performance Rust desktop apps.

## Users and risk
The first user is the developer. This is an unofficial client, and using it may break Meta's terms and get the account suspended. Test with a spare number.

## Scope for version 1
- QR pairing and a session that survives restarts
- Chat list, direct and group text messaging, receipts and history sync
- Images and documents, replies and reactions
- Local search, tray, notifications
- Multiple accounts, privacy blur, app lock

## Not in version 1
Calls, status, communities, newsletters, plugins, mobile, web, and any bulk or automated sending.

## Performance targets
Starting goals, to check against release builds on your own machine.

| ID | Measure | Target |
|---|---|---|
| NF1 | Launch to usable chat list, 100,000 stored messages | under 1 s |
| NF2 | Open a chat | under 100 ms |
| NF3 | Frame time while scrolling at 60 Hz | under 16 ms |
| NF4 | Idle CPU after sync | under 1% |
| NF5 | Idle memory, one account | under 250 MB |

## Privacy and reliability
- Data lives in a per-user directory with owner-only permissions.
- The session database holds device keys. App lock does not encrypt it, so version 1 relies on full-disk encryption.
- A crash or lost network must not lose stored messages or duplicate them.
