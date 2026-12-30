# Claude Code prompt

```text
Read CLAUDE.md and every file in docs/. They are the source of truth.

Build a native WhatsApp desktop client in Rust using whatsapp-rust
(github.com/oxidezap/whatsapp-rust), GPUI and GPUI Kit. Performance is
the top priority. The code must stay simple enough for a learner to read.

Before writing code:
1. Check the current docs and source of whatsapp-rust, GPUI and GPUI Kit.
   Do not write APIs from memory. Pin exact versions.
2. Study github.com/oxidezap/client for ideas. Check its license and ask
   me before copying any code.
3. Propose a plan for Phase 0 only, list open risks, and wait.

For each phase:
- Work only on that phase's features.
- Write tests with the code. Run cargo fmt, clippy -D warnings and test.
- Explain the main design choices to me in plain language.
- List the manual tests I must run, by ID, then stop for approval.

If the library cannot do something, tell me instead of faking it.
```
