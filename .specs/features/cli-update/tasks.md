# CLI update Tasks

**Approved**: 2026-12-15 - user: "sim"

**Slice gate**: `cargo test`
**Run all**: `cargo test -- --nocapture --test-threads=1 2>&1 | sed -E 's/cli_([0-9]+)/CLI-\1/g'`
**Build**: `cargo build; cargo clippy --all-targets -- -D warnings; cargo fmt --check; cargo test`

## Slices

- [x] **S1** `rivet global`, `global <type>`, `global search`, `import` removed - CLI-01, CLI-02, CLI-03
  Where: `src/repo.rs`, `src/main.rs`, `tests/cli.rs`
- [x] **S2** copy safety and `global add` - CLI-04, CLI-05, CLI-06, CLI-07
  Where: `src/repo.rs`, `src/main.rs`, `tests/cli.rs`
- [x] **S3** select a space, list marks, workspace scope - CLI-08, CLI-09, CLI-13, CLI-14, CLI-15, CLI-16
  Where: `src/repo.rs`, `src/main.rs`, `tests/cli.rs`
- [x] **S4** `space add <type>` on the selected space - CLI-10, CLI-11, CLI-12
  Where: `src/main.rs`, `src/repo.rs`, `tests/cli.rs`
- [x] **S5** `space add skill` asks the name and creates the folder - CLI-17
  Where: `src/repo.rs`, `src/main.rs`, `tests/cli.rs`
- [x] **S6** `space create` selects the new space - CLI-18
  Where: `src/main.rs`, `tests/cli.rs`
- [x] **S7** new skills get a `SKILL.md` - CLI-19
  Where: `src/repo.rs`, `tests/cli.rs`

## Handoff

**Settled mid-build:** none
**Dispatched:** Verifier at 79b30192263b230c5e910c24fcd6bba82157c178 - returned
**Walked:** not applicable - no screen with a capture
