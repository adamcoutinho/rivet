# cli-update verification

verified_sha: 79b30192263b230c5e910c24fcd6bba82157c178
**Verdict**: FAIL
**Proofs**: `proofs.md` at 79b30192263b230c5e910c24fcd6bba82157c178
**Verifier**: independent sub-agent (author != verifier)

## Findings

| Finding | Probe | Fix | Closed |
| --- | --- | --- | --- |
| `space select` accepts a symlinked space dir, so `space add` creates folders outside the repo (N2: no symlink followed, no path escape). `space list` hides symlinks, but `select_space` and `selected_space` check `is_dir()`, which follows them. | repo with `spaces/evil` symlinked to an outside dir; `rivet space select evil` printed "selected space evil"; `rivet space add skill` created `<outside>/skills` | in `select_space` and `selected_space`, refuse a space (and the `spaces_dir` workspace) whose `symlink_metadata` is a symlink | | ff7db70 |

## Notes

- Probes that behaved: `global add setting settings.json` stores `globals/settings/settings.json` and a second run prints `skipped, already exists`, leaving the file unchanged (N1). A `space` key in `config.toml` with `/`, `\`, a leading `.` or an empty name is rejected by `check_name`. `workspace select` and `workspace exit` remove the `space` key. `selected_space` resolves in the active scope (`spaces_dir`).
- `global add <type>` follows a symlinked `.claude/<type>` folder in the project. A probe with `.claude/skills` symlinked to an outside dir copied its contents into `globals/skills`. `entries()` only skips symlinks inside the folder, not the folder itself. The folder is the user's own project and this behavior predates the diff, so it is a note.
- The same applies to symlinked kind folders inside `globals/`, `spaces/` and `workspaces/` when copying to a project.
- A stale selected space (config names a space that no longer exists) makes `space list` fail with "is gone" instead of listing. `space select` still recovers.
- `global search` matches the full label, so a query such as `globals` matches every item.
- Nothing probed shows `global add` or the copy path overwriting an existing file or folder. `import()` checks `symlink_metadata` first.
