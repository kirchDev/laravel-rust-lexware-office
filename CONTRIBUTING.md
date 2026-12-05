# Contributing to laravel-rust-lexware-office

This project follows the Contributor Covenant. [Code of Conduct](CODE_OF_CONDUCT.md)

## Reporting issues

- Ask questions and share ideas in the [Discord forum](https://discord.kirch.dev/).
- Report bugs with a minimal reproduction. [Bug report](https://github.com/kirchDev/laravel-rust-lexware-office/issues/new?template=bug_report.yml)
- Share the intended use case when proposing a feature. [Feature request](https://github.com/kirchDev/laravel-rust-lexware-office/issues/new?template=feature_request.yml)
- Use the private channels for security reports. [Security policy](SECURITY.md)

## Development setup

Install Rust 1.99 or later with rustfmt and Clippy, cargo-deny, OpenSSL development libraries, Node 24 and pnpm 12. Run `pnpm install` to install the repository tools and activate Husky.

```bash
pnpm check && cargo fmt --all --check && cargo clippy --all-features --all-targets -- -D warnings && cargo test && cargo deny check
```

When changing API behavior, update the fixture tests and coordinate the change with the shared contract. [Porting contract](https://github.com/kirchDev/laravel-lexware-office/blob/main/CONVENTIONS.md)

## Branching & PRs

Branch off `dev` and open the PR against `dev`. Use Conventional Commits. Mark a breaking change with `!` or a `BREAKING CHANGE:` footer. Husky checks staged files and commit messages.

## License

Contributions are licensed under the [MIT License](LICENSE).
