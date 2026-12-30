# Test cases

Automate storage and event handling with fake events. Run tests that need a real phone by hand.

| ID | Steps | Expected result | Type |
|---|---|---|---|
| T01 | Start fresh and scan the QR code | Device links and chat screen opens | Manual |
| T02 | Let a QR code expire | A new code appears | Manual |
| T03 | Close and reopen the app | Still logged in | Manual |
| T04 | Unlink the device from the phone | App shows logged out and offers pairing | Manual |
| T05 | Send text to the second account | Arrives once, status updates | Manual |
| T06 | Receive text with that chat closed | Unread count rises by one | Auto and manual |
| T07 | Deliver the same event twice | One stored message | Auto |
| T08 | Send while offline, then reconnect | Shows pending, then sends once or shows failed | Manual |
| T09 | Lose the network for 5 minutes | Reconnects and missed messages appear | Manual |
| T10 | Run a large history sync | UI stays responsive | Manual |
| T11 | Kill the app during sync, then restart | Database opens, no duplicates, sync state is clear | Manual |
| T12 | Scroll up through a long group chat | Older pages load without jumps, senders are correct | Auto and manual |
| T13 | Send and receive an image and a document | Files open and match the originals | Manual |
| T14 | Receive a file named with `../` | Saved safely inside the download folder | Auto |
| T15 | Add and remove a reaction, send a reply | Both sides show the same result | Manual |
| T16 | Search for a known word | Correct chat and message open | Auto |
| T17 | Receive a message while in the tray | One notification, clicking it opens the chat | Manual |
| T18 | Link two accounts | Messages and sessions never mix | Auto and manual |
| T19 | Turn on privacy blur | Names, previews, messages and media are hidden | Manual |
| T20 | Lock the app and receive a message | No content visible, including in the notification | Manual |
