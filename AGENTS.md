# laravel-rust-lexware-office

## Commands

Run `pnpm install` once. The full local check is `pnpm check && cargo fmt --all --check && cargo clippy --all-features --all-targets -- -D warnings && cargo test && cargo deny check`. Use `pnpm check:fix` for the template tooling and `cargo fmt --all` for Rust. Branch off `dev` and target `dev` in PRs. Use Conventional Commits and keep the Husky hooks enabled.

## Architecture

`LexwareOfficeServiceProvider` registers `LexwareOfficeConfig`, the `Client` singleton and the optional webhook routes. Resource methods live in `src/resources.rs`. `src/transport.rs` uses Laravel for Rust's HTTP client and coordinates each attempt through the framework cache in `src/pacer.rs`. The client has no framework driver features. Tests boot an application with `tests/common/mod.rs` and use the framework's HTTP and event fakes.

## Things that are easy to get wrong

- Use `Decimal` for quantities, money and rates. Wire numbers retain their original lexeme. Writes omit nulls and server-managed fields, and a contact role writes as `{}`.
- Lexware compares some text filters with HTML-encoded data. Encode `&`, `<` and `>` in the contact filters `name` and `email` and the voucherlist filter `voucher_number`, but not in article filters.
- Contact and article updates use the version from the latest read. Use the ID in `ActionResult` to fetch a record after a write.
- Reject a bookkeeping voucher update without `files`, because Lexware permanently deletes every file missing from it. A new voucher has no version.
- Only `Payment::open_amount` may read a quoted number.
- Count every HTTP attempt, including retries, in the shared one-second window. Adjacent windows can admit a burst of twice the configured rate. Keep the same multipart bytes and boundary on replay.
- Workers sharing an API key need a common clock, rate, physical cache namespace and atomic add and increment. Check failover and storage driver consistency in the application. Process-local caches coordinate only workers sharing that instance. For mixed-language Redis, match prefixes and use plain integer counters with compatible codecs.
- Arrange physical cleanup for cache stores with lazy expiry. Check the pacing deadline before each cache operation. Restart with the current second if the counter expires or the window rolls over. Increment only existing keys and preserve their two-second TTL. Detect discard stores on the resolved repository so runtime replacements work. Set backend I/O timeouts within the admission budget if a driver performs blocking work.
- Subscription replacement validates the callback before DELETE and returns the ID from POST. After partial failure, list the current subscriptions before attempting to create the desired callback.
- Preserve the exact bytes in `tests/fixtures/` and `resources/webhook-public.pem`. Verify original webhook bytes with only whitespace outside JSON strings removed.
- The framework treats environment literals `null`, `(null)`, `empty` and `(empty)` as unset.
- Keep CI workflows as calls to the pinned reusable bodies and keep the Claude and Codex block lists in sync.
