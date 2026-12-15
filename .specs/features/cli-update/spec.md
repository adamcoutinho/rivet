# CLI update Specification

**Approved**: 2026-12-15 - user: "ta tudo aprovado pode implementar"

## Problem Statement

`specs/0002-update-cli-rivet.md` redefines the `global`, `space` and `workspace` commands. Today `rivet import` is the only picker, `space add` takes a space name instead of a resource type, there is no selected space, and `global` does not exist. The CLI must match the spec.

## Goals

- [ ] `rivet global`, `global search` and `global add <type>` exist; `rivet import` is gone.
- [ ] `rivet space select` persists a space and `rivet space add <type>` acts on it.
- [ ] Every command in `specs/0002-update-cli-rivet.md` has an end-to-end test.

## Out of Scope

| Feature | Reason |
| --- | --- |
| `--json`, `--no-tui`, `--with`, `--spaces` flags | Not in `specs/0002-update-cli-rivet.md`. |
| Fuzzy matching | Search is a case-insensitive substring match. |
| Changes to `configure`, `init` | Not in the spec. |

---

## Must never

| # | Must never | Criterion |
| --- | --- | --- |
| N1 | A copy overwrites a file or folder that already exists in the destination | CLI-04 |
| N2 | A copy follows a symlink or writes outside the destination folder | CLI-05 |

## External behavior

None - the CLI touches only the local filesystem and its own git repository.

## Assumptions & Open Questions

| Assumption / decision | Chosen default | Rationale | Confirmed? |
| --- | --- | --- | --- |
| Selected space is stored as `space = "<name>"` in `[rivet]` of `config.toml`; `workspace select` and `workspace exit` remove it | one key, resolved in the active scope (`spaces/` or the selected workspace) | the selected workspace works the same way; a space of one scope does not exist in the other | y - Q6 |
| `global search <query>` without a terminal prints the matching labels, one per line | case-insensitive substring over item labels | tests cannot drive the TUI | y - Q6 |
| `global add <type> <name>...` without a terminal copies the named items | names are the project item names | tests cannot drive the TUI | y - Q6 |
| `space select <name>` and `space add <type>...` take arguments and skip the TUI | arguments win over the picker | tests cannot drive the TUI | y - Q6 |
| A type is accepted singular or plural (`skill`, `skills`) | alias | the spec writes both | y - Q6 |

**Open questions:** none - all resolved or logged above.

## Answers

- Q1 what happens to `rivet import`: "Replace with global (Recommended)" - criteria CLI-01
- Q2 what `global add <type>` does: "Store from project (Recommended)" - criteria CLI-06, CLI-07
- Q3 what `space add <type>` does: "Folders in selected space (Recommended)" - criteria CLI-10, CLI-11, CLI-12
- Q5 must-never list: "quero os N1 e N2" - criteria CLI-04, CLI-05
- Q6 the five assumptions: "ta tudo aprovado pode implementar" - criteria CLI-03, CLI-06, CLI-09, CLI-10
- Q7 `space add skill` asks the skill name: "toda vez que eu digitar rivet space add skill ele pergunta o nome da skill e cria a pasta" - criteria CLI-10, CLI-17
- Q8 `space create` selects the space: "quando eu criar o space automaticamente seleciona ele" - criteria CLI-18
- Q9 SKILL.md on skill creation: "quando criar skill importante ja gerar o arquivo SKILL.md dentro da pasta" with front matter name and description - criteria CLI-19
- Q4 where the selected space lives: "Persist in config.toml (Recommended)" - criteria CLI-09, CLI-15

## User Stories

### P1: Global resources ⭐ MVP

**User Story**: As a developer, I want `rivet global` to copy shared resources into my project and `rivet global add` to store project resources back, so that one central repository serves every project.

**Acceptance Criteria**:

1. **CLI-01** WHEN a user runs `rivet global` THEN the system SHALL open the picker over the items in `globals/` and copy the chosen ones into the project, and the system SHALL no longer offer `rivet import`
2. **CLI-02** WHEN a user runs `rivet global <type>` THEN the system SHALL list only items of that type
3. **CLI-03** WHEN a user runs `rivet global search <query>` THEN the system SHALL list only items of `globals/` whose label contains the query, ignoring case
4. **CLI-04** IF a destination file or folder already exists THEN the system SHALL leave it unchanged and print `skipped, already exists - <label>`
5. **CLI-05** The system SHALL skip symlinks when copying
6. **CLI-06** WHEN a user runs `rivet global add <type>` THEN the system SHALL list the items of that type in the project's `.claude` or `.agents` folder and copy the chosen ones into `globals/<type>s/`
7. **CLI-07** IF the type is not one of `skill`, `agent`, `rule`, `hook`, `setting`, `script` THEN the system SHALL exit with status 1 and print the valid types

### P1: Spaces

**User Story**: As a developer, I want to select a space and add resource folders to it.

**Acceptance Criteria**:

1. **CLI-08** WHEN a user runs `rivet space list` THEN the system SHALL print the spaces, marking the selected one with `*`
2. **CLI-09** WHEN a user runs `rivet space select [<name>]` THEN the system SHALL store the space in `config.toml`, opening the picker when no name is given
3. **CLI-10** WHEN a user runs `rivet space add <type>...` with a type other than `skill` THEN the system SHALL create the missing `<type>s/` folders in the selected space and leave existing ones untouched
4. **CLI-17** WHEN a user runs `rivet space add skill` THEN the system SHALL ask for the skill name and create `<selected space>/skills/<name>/`, and IF that folder exists or the name is invalid THEN the system SHALL exit with status 1 and change nothing
5. **CLI-11** WHEN a user runs `rivet space add` with no type THEN the system SHALL open the picker over `all` and the types
5. **CLI-12** IF no space is selected THEN `rivet space add` SHALL exit with status 1 and print `no space selected, run rivet space select`
6. **CLI-13** WHEN a user runs `rivet space create <name>` THEN the system SHALL create only `spaces/<name>/space.yml`
7. **CLI-18** WHEN a user runs `rivet space create <name>` THEN the system SHALL select the new space
8. **CLI-19** WHEN `rivet space add skill` creates a skill folder THEN the system SHALL write `SKILL.md` in it with the front matter lines `---`, `name: <name>`, `description:` and `---`

### P2: Workspaces

**User Story**: As a developer, I want to create, list, select and leave workspaces.

**Acceptance Criteria**:

1. **CLI-14** WHEN a user runs `rivet workspace list` THEN the system SHALL print the workspaces, marking the selected one with `*`
2. **CLI-15** WHEN a user runs `rivet workspace select` or `rivet workspace exit` THEN the system SHALL clear the selected space
3. **CLI-16** WHILE a workspace is selected `rivet space create`, `list`, `select` and `add` SHALL act inside that workspace

---

## Sources

- `specs/0002-update-cli-rivet.md` - the command tables
