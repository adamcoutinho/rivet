# 0002 - Update rivet CLI commands

Review the current implementation against this spec and align it.

Resource types (`<type>`): `agent`, `hook`, `rule`, `script`, `setting`, `skill`.
Plural forms (`agents`, `skills`, ...) are accepted as aliases. Folders on disk are always plural.

## Conventions

- Commands that list or pick items open the TUI picker in a terminal. With `--no-tui` (or when stdout is not a TTY) they print plain text and require explicit arguments.
- Existing files are never overwritten and symlinks are never followed.
- Exit code `0` on success, `1` on error. Errors go to stderr and name the next command to run (e.g. "no space selected, run `rivet space select`").
- An unknown `<type>` fails and lists the valid ones.
- `-h/--help` is available on every command.

## rivet global

Resources shared by every project, stored in `globals/`.

| Command | Arguments / flags | Description |
|---|---|---|
| `rivet global` | | Open the picker over all types and copy the selected items into the current project. |
| `rivet global <type>` | | Same, limited to one type. |
| `rivet global search <query>` | `[--type <type>]` | Fuzzy search by name across `globals/`, then select and copy. In the TUI the query is optional and typed live. |
| `rivet global add <type> [<name>]` | | Create a new item of that type in `globals/<type>s/`. Without a name, ask for it in the TUI. Fails if it exists. |

`global add` types: `skill`, `agent`, `rule`, `hook`, `setting`, `script`.

## rivet space

Spaces are folders in `spaces/`, each with a `space.yml` and the resource folders.

| Command | Arguments / flags | Description |
|---|---|---|
| `rivet space create <name>` | `[--with <type,...>]` | Create `spaces/<name>/` with `space.yml`. Empty by default; `--with` also creates the listed type folders. Fails if the space exists. |
| `rivet space list` | `[--json]` | List spaces, marking the selected one with `*`. |
| `rivet space select [<name>]` | | Select the active space. Without a name, open the picker. |
| `rivet space add` | | Open the TUI to choose among `all` and the types, then create the missing folders in the selected space. |
| `rivet space add <type>...` | `[--space <name>]` | Create the missing type folders in the space (default: the selected one). |

`space add` types: `skill`, `agent`, `rule`, `hook`, `setting`, `script`. Existing folders are left untouched.

## rivet workspace

Workspaces are folders in `workspaces/`, each with a `workspace.yml` and its spaces.

| Command | Arguments / flags | Description |
|---|---|---|
| `rivet workspace create <name>` | `[--spaces <name,...>]` | Create `workspaces/<name>/` with `workspace.yml`, optionally linking existing spaces. Fails if it exists. |
| `rivet workspace list` | `[--json]` | List workspaces, marking the selected one with `*`. |
| `rivet workspace select [<name>]` | | Select the active workspace. Without a name, open the picker. Space commands then act inside it. |
| `rivet workspace exit` | | Clear the selected workspace and return to global mode. No-op with a message if none is selected. |

## Acceptance

- Each command above has an end-to-end test in `tests/cli.rs`.
- `cargo clippy --all-targets -- -D warnings` and `cargo test` pass.
