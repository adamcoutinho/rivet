# CLI update Design

**Reviewed**: not run - the session did not dispatch a sub-agent (none requested by the user)

## Components

- `src/repo.rs`
  - `parse_kind(&str) -> Result<&'static str>`: accepts `skill`/`skills` etc. against `KINDS`; the error lists valid types (CLI-07).
  - `global_items(root, kind: Option<&str>) -> Vec<Item>`: items of `globals/` only, optionally one kind (CLI-01, CLI-02). `search` filters `label` by case-insensitive substring (CLI-03).
  - `project_items(project, kind) -> Vec<Item>`: entries of `<target>/<kind>` for each of `TARGETS` that exists; for `settings`, regular files at the top of the target named `settings*` (CLI-06).
  - `import(item, target)` stays the single copy routine (skips existing, skips symlinks). `global add` calls it with target `globals/` and `dest = <kind>/<name>` (CLI-04, CLI-05, CLI-06).
  - `selected_space` / `select_space` mirror the workspace pair, key `space` in `[rivet]`; `select_workspace` removes the key (CLI-09, CLI-15).
- `src/main.rs`: `Import` removed; `Global` with optional `<type>` and subcommands `search <query>`, `add <type> [<name>...]`; `SpaceCommand::Select`; `SpaceCommand::Add` takes `<type>...`.
- Without a terminal, `global search` prints matches, `global add <type> <name>...` copies the named items, and `space select <name>` and `space add <type>...` take their arguments; only the no-argument forms need the picker.

## Must never

| # | Mechanism |
| --- | --- |
| N1 | `import` returns early when `dest.symlink_metadata()` succeeds; every copy goes through it. |
| N2 | `copy_tree` and `entries` skip symlinks; names pass `check_name`, and `parse_kind` only returns folder names from `KINDS`, so no argument becomes a path. |

## Risks & Concerns

- `space list` output changes to `* name` / `  name` (like `workspace list`): the existing assertion `"api\n"` in `tests/cli.rs` is updated for CLI-08. Mitigation: it is the only caller.
