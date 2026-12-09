# CLAUDE.md

This file provides guidance to Claude Code (claude.ai/code) when working with code in this repository.

## What this is

Rivet is a Rust CLI with goal create repository for store agents,skills,rules

## Stack
- clap
- ratatui
- git

## Commands

```sh
cargo build
cargo run -- <args>
cargo test
cargo test <name_substring>            # single test
cargo test <name> -- --exact --nocapture
cargo clippy --all-targets -- -D warnings
cargo fmt
```

## Architecture

Requirements live in `specs/`, numbered `NNNN-title.md`; read them before adding features.

- `src/main.rs`: clap commands (`configure`, `init`, `space`, `workspace`, `import`).
- `src/repo.rs`: all filesystem logic (user registry `~/.rivet-config/setup-config.yml`, central repo layout, `config.toml`, import).
- `src/tui.rs`: the one ratatui list picker.
- `tests/cli.rs`: end-to-end tests that run the binary with a temporary `HOME`.

Import never overwrites existing files and never follows symlinks.
