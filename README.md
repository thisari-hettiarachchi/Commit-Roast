# Commit Roast

[![CI](https://github.com/thisari-hettiarachchi/Commit-Roast/actions/workflows/ci.yml/badge.svg?branch=main)](https://github.com/thisari-hettiarachchi/Commit-Roast/actions/workflows/ci.yml)

A small command-line tool that roasts your bad Git commit messages, then suggests a better one. Written in Rust.

> In development. No release yet.

## Planned for v0.1.0

- `commit-roast "fix stuff"` roasts a message
- `commit-roast last` roasts your last commit
- `commit-roast install` adds a Git hook that roasts every new commit
- Suggested messages in the Conventional Commits style
- Three spice levels: mild, medium and savage

Everything is rule-based and runs offline. No API key, no telemetry.

See [docs/design.md](docs/design.md) for how it works.

## Build from source

You need [Rust](https://rustup.rs) 1.85 or newer.

```sh
cargo build --release
```

The program is written to `target/release/`.

## License

[MIT](LICENSE)
