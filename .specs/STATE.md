# State

## Decisions

| ID | Decision | Status |
| --- | --- | --- |

## Testing

> From `CLAUDE.md` and `tests/cli.rs` - read 2026-12-15.

| Code layer | Test type | Depth | Location | Command |
| --- | --- | --- | --- | --- |
| `src/repo.rs` filesystem logic | unit | 1:1 to criteria, N1 and N2 | `#[cfg(test)]` in `src/repo.rs` | `cargo test` |
| `src/main.rs` commands | end-to-end, binary with temporary `HOME` | every command: happy and error path | `tests/cli.rs` | `cargo test` |
| `src/tui.rs` | none | no terminal in tests; needs a TTY | - | - |

## Handoff

Feature `cli-update`: spec and tasks approved; executing S1.
