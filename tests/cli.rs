use std::fs;
use std::path::Path;
use std::process::Command;

fn rivet(home: &Path, cwd: &Path, args: &[&str]) -> (bool, String) {
    let out = Command::new(env!("CARGO_BIN_EXE_rivet"))
        .args(args)
        .current_dir(cwd)
        .env("HOME", home)
        .output()
        .unwrap();
    (
        out.status.success(),
        String::from_utf8_lossy(&out.stdout).into_owned(),
    )
}

#[test]
#[cfg(unix)]
fn init_spaces_and_workspaces() {
    let tmp = std::env::temp_dir().join(format!("rivet-cli-{}", std::process::id()));
    let _ = fs::remove_dir_all(&tmp);
    fs::create_dir_all(&tmp).unwrap();
    let root = tmp.join("central");
    let run = |args: &[&str]| rivet(&tmp, &tmp, args);

    assert!(run(&["configure"]).0);
    assert!(!run(&["space", "list"]).0, "no project registered yet");
    assert!(run(&["init", "central"]).0);
    assert!(root.join("globals/settings/.gitkeep").exists());
    assert!(root.join(".git").is_dir());
    let setup = fs::read_to_string(tmp.join(".rivet-config/setup-config.yml")).unwrap();
    assert!(setup.contains("central"));

    assert!(run(&["space", "create", "backend"]).0);
    assert!(root.join("spaces/backend/space.yml").exists());
    assert!(!root.join("spaces/backend/skills").exists(), "empty space");
    assert!(!run(&["space", "add", "missing"]).0);
    assert!(!run(&["space", "add", "backend"]).0, "needs a terminal");
    assert!(!run(&["space", "create", "backend"]).0, "duplicate");
    assert!(!run(&["space", "create", "../escape"]).0, "traversal");

    assert!(run(&["workspace", "create", "acme"]).0);
    assert!(!run(&["workspace", "select", "missing"]).0);
    assert!(run(&["workspace", "select", "acme"]).0);
    assert_eq!(run(&["workspace", "list"]).1, "* acme\n");
    assert!(run(&["space", "create", "api"]).0);
    assert!(root.join("workspaces/acme/api/space.yml").exists());
    assert_eq!(run(&["space", "list"]).1, "* api\n");
    assert!(run(&["workspace", "exit"]).0);
    assert_eq!(run(&["space", "list"]).1, "  backend\n");

    let other = tmp.join("other");
    fs::create_dir(&other).unwrap();
    fs::write(other.join("config.toml"), "name = 'not rivet'\n").unwrap();
    assert!(!run(&["init", "other"]).0, "foreign config.toml");
    assert!(!other.join("globals").exists());

    fs::remove_dir_all(&tmp).unwrap();
}

fn central(name: &str) -> (std::path::PathBuf, std::path::PathBuf) {
    let tmp = std::env::temp_dir().join(format!("rivet-{name}-{}", std::process::id()));
    let _ = fs::remove_dir_all(&tmp);
    fs::create_dir_all(&tmp).unwrap();
    assert!(rivet(&tmp, &tmp, &["init", "central"]).0);
    (tmp.clone(), tmp.join("central"))
}

#[test]
#[cfg(unix)]
fn cli_01_global_replaces_import() {
    let (tmp, root) = central("cli01");
    fs::create_dir_all(root.join("globals/skills/demo")).unwrap();
    fs::write(root.join("globals/skills/demo/SKILL.md"), "x").unwrap();
    let project = tmp.join("project");
    fs::create_dir(&project).unwrap();

    assert!(!rivet(&tmp, &project, &["import"]).0, "import is gone");
    let (ok, _) = rivet(&tmp, &project, &["global"]);
    assert!(!ok, "global opens the picker, which needs a terminal");
    assert!(!project.join(".claude").exists(), "nothing copied");
    fs::remove_dir_all(&tmp).unwrap();
}

#[test]
#[cfg(unix)]
fn cli_02_global_type_lists_only_that_type() {
    let (tmp, root) = central("cli02");
    fs::create_dir_all(root.join("globals/skills/demo")).unwrap();
    fs::create_dir_all(root.join("globals/rules/style")).unwrap();
    let (ok, out) = rivet(&tmp, &tmp, &["global", "search", ""]);
    assert!(ok);
    let mut lines: Vec<_> = out.lines().collect();
    lines.sort();
    assert_eq!(lines, ["globals/rules/style", "globals/skills/demo"]);
    assert!(!rivet(&tmp, &tmp, &["global", "bogus"]).0, "unknown type");
    fs::remove_dir_all(&tmp).unwrap();
}

#[test]
#[cfg(unix)]
fn cli_03_global_search_matches_ignoring_case() {
    let (tmp, root) = central("cli03");
    fs::create_dir_all(root.join("globals/skills/Deploy")).unwrap();
    fs::create_dir_all(root.join("globals/rules/style")).unwrap();
    let (ok, out) = rivet(&tmp, &tmp, &["global", "search", "dePLOY"]);
    assert!(ok);
    assert_eq!(out, "globals/skills/Deploy\n");
    assert_eq!(rivet(&tmp, &tmp, &["global", "search", "zzz"]).1, "");
    fs::remove_dir_all(&tmp).unwrap();
}

/// A project with `.claude/skills/demo` holding SKILL.md and a symlink to a secret.
#[cfg(unix)]
fn project_with_skill(tmp: &Path) -> std::path::PathBuf {
    let project = tmp.join("project");
    let skill = project.join(".claude/skills/demo");
    fs::create_dir_all(&skill).unwrap();
    fs::write(skill.join("SKILL.md"), "from project").unwrap();
    fs::write(tmp.join("secret"), "secret").unwrap();
    std::os::unix::fs::symlink(tmp.join("secret"), skill.join("leak")).unwrap();
    fs::write(project.join(".claude/settings.json"), "{}").unwrap();
    project
}

#[test]
#[cfg(unix)]
fn cli_04_existing_destination_is_left_unchanged() {
    let (tmp, root) = central("cli04");
    let project = project_with_skill(&tmp);
    fs::create_dir_all(root.join("globals/skills/demo")).unwrap();
    fs::write(root.join("globals/skills/demo/SKILL.md"), "central").unwrap();

    let (ok, out) = rivet(&tmp, &project, &["global", "add", "skill", "demo"]);
    assert!(ok);
    assert!(out.contains("skipped, already exists - .claude/skills/demo"));
    let kept = fs::read_to_string(root.join("globals/skills/demo/SKILL.md")).unwrap();
    assert_eq!(kept, "central");
    fs::remove_dir_all(&tmp).unwrap();
}

#[test]
#[cfg(unix)]
fn cli_05_copy_skips_symlinks() {
    let (tmp, root) = central("cli05");
    let project = project_with_skill(&tmp);

    assert!(rivet(&tmp, &project, &["global", "add", "skill", "demo"]).0);
    let stored = root.join("globals/skills/demo");
    assert!(stored.join("SKILL.md").exists());
    assert!(!stored.join("leak").exists(), "symlink not followed");
    assert!(!rivet(&tmp, &project, &["global", "add", "skill", "../x"]).0);
    fs::remove_dir_all(&tmp).unwrap();
}

#[test]
#[cfg(unix)]
fn cli_06_global_add_stores_project_items() {
    let (tmp, root) = central("cli06");
    let project = project_with_skill(&tmp);

    let (ok, out) = rivet(&tmp, &project, &["global", "add", "skills", "demo"]);
    assert!(ok);
    assert_eq!(out, "stored 1\n");
    let stored = fs::read_to_string(root.join("globals/skills/demo/SKILL.md")).unwrap();
    assert_eq!(stored, "from project");

    assert!(
        rivet(
            &tmp,
            &project,
            &["global", "add", "setting", "settings.json"]
        )
        .0
    );
    assert!(root.join("globals/settings/settings.json").exists());
    assert!(!rivet(&tmp, &project, &["global", "add", "skill", "missing"]).0);
    fs::remove_dir_all(&tmp).unwrap();
}

#[test]
#[cfg(unix)]
fn cli_07_unknown_type_lists_the_valid_ones() {
    let (tmp, root) = central("cli07");
    let out = Command::new(env!("CARGO_BIN_EXE_rivet"))
        .args(["global", "add", "widget"])
        .current_dir(&tmp)
        .env("HOME", &tmp)
        .output()
        .unwrap();
    assert_eq!(out.status.code(), Some(1));
    let err = String::from_utf8_lossy(&out.stderr);
    for kind in ["skill", "agent", "rule", "hook", "setting", "script"] {
        assert!(err.contains(kind), "{err}");
    }
    assert!(!root.join("globals/widgets").exists());
    fs::remove_dir_all(&tmp).unwrap();
}

#[test]
#[cfg(unix)]
fn cli_08_space_list_marks_the_selected_space() {
    let (tmp, _root) = central("cli08");
    let run = |args: &[&str]| rivet(&tmp, &tmp, args);
    assert!(run(&["space", "create", "api"]).0);
    assert!(run(&["space", "create", "web"]).0);
    assert_eq!(run(&["space", "list"]).1, "  api\n* web\n");
    assert!(run(&["space", "select", "api"]).0);
    assert_eq!(run(&["space", "list"]).1, "* api\n  web\n");
    fs::remove_dir_all(&tmp).unwrap();
}

#[test]
#[cfg(unix)]
fn cli_09_space_select_is_stored_in_config() {
    let (tmp, root) = central("cli09");
    let run = |args: &[&str]| rivet(&tmp, &tmp, args);
    assert!(run(&["space", "create", "api"]).0);
    assert!(!run(&["space", "select", "missing"]).0);
    assert!(!run(&["space", "select", "../x"]).0);
    assert!(run(&["space", "select", "api"]).0);
    let config = fs::read_to_string(root.join("config.toml")).unwrap();
    assert!(config.contains("space = \"api\""), "{config}");
    assert!(!run(&["space", "select"]).0, "no name needs a terminal");
    fs::remove_dir_all(&tmp).unwrap();
}

#[test]
#[cfg(unix)]
fn cli_13_space_create_makes_only_space_yml() {
    let (tmp, root) = central("cli13");
    assert!(rivet(&tmp, &tmp, &["space", "create", "api"]).0);
    let mut found: Vec<_> = fs::read_dir(root.join("spaces/api"))
        .unwrap()
        .map(|e| e.unwrap().file_name().into_string().unwrap())
        .collect();
    found.sort();
    assert_eq!(found, ["space.yml"]);
    fs::remove_dir_all(&tmp).unwrap();
}

#[test]
#[cfg(unix)]
fn cli_14_workspace_list_marks_the_selected_workspace() {
    let (tmp, _root) = central("cli14");
    let run = |args: &[&str]| rivet(&tmp, &tmp, args);
    assert!(run(&["workspace", "create", "acme"]).0);
    assert!(run(&["workspace", "create", "beta"]).0);
    assert_eq!(run(&["workspace", "list"]).1, "  acme\n  beta\n");
    assert!(run(&["workspace", "select", "beta"]).0);
    assert_eq!(run(&["workspace", "list"]).1, "  acme\n* beta\n");
    fs::remove_dir_all(&tmp).unwrap();
}

#[test]
#[cfg(unix)]
fn cli_15_workspace_select_and_exit_clear_the_selected_space() {
    let (tmp, root) = central("cli15");
    let run = |args: &[&str]| rivet(&tmp, &tmp, args);
    let selected = || {
        fs::read_to_string(root.join("config.toml"))
            .unwrap()
            .lines()
            .any(|l| l.starts_with("space ="))
    };
    assert!(run(&["space", "create", "api"]).0);
    assert!(run(&["workspace", "create", "acme"]).0);

    assert!(run(&["space", "select", "api"]).0);
    assert!(run(&["workspace", "select", "acme"]).0);
    assert!(!selected(), "select clears the space");

    assert!(run(&["space", "create", "web"]).0);
    assert!(run(&["space", "select", "web"]).0);
    assert!(selected());
    assert!(run(&["workspace", "exit"]).0);
    assert!(!selected(), "exit clears the space");
    fs::remove_dir_all(&tmp).unwrap();
}

#[test]
#[cfg(unix)]
fn cli_16_space_commands_act_inside_the_selected_workspace() {
    let (tmp, root) = central("cli16");
    let run = |args: &[&str]| rivet(&tmp, &tmp, args);
    assert!(run(&["space", "create", "global-one"]).0);
    assert!(run(&["workspace", "create", "acme"]).0);
    assert!(run(&["workspace", "select", "acme"]).0);
    assert!(run(&["space", "create", "inner"]).0);
    assert!(root.join("workspaces/acme/inner/space.yml").exists());
    assert_eq!(run(&["space", "list"]).1, "* inner\n");
    assert!(
        !run(&["space", "select", "global-one"]).0,
        "not in this workspace"
    );
    assert!(run(&["space", "select", "inner"]).0);
    assert_eq!(run(&["space", "list"]).1, "* inner\n");
    fs::remove_dir_all(&tmp).unwrap();
}

#[test]
#[cfg(unix)]
fn cli_10_space_add_creates_missing_folders_in_the_selected_space() {
    let (tmp, root) = central("cli10");
    let run = |args: &[&str]| rivet(&tmp, &tmp, args);
    assert!(run(&["space", "create", "api"]).0);
    assert!(run(&["space", "select", "api"]).0);
    fs::create_dir_all(root.join("spaces/api/rules")).unwrap();
    fs::write(root.join("spaces/api/rules/keep.md"), "mine").unwrap();

    assert!(run(&["space", "add", "skill", "rules", "hook"]).0);
    assert!(root.join("spaces/api/skills").is_dir());
    assert!(root.join("spaces/api/hooks").is_dir());
    assert!(!root.join("spaces/api/agents").exists());
    let kept = fs::read_to_string(root.join("spaces/api/rules/keep.md")).unwrap();
    assert_eq!(kept, "mine");
    assert!(!run(&["space", "add", "widget"]).0, "unknown type");
    fs::remove_dir_all(&tmp).unwrap();
}

#[test]
#[cfg(unix)]
fn cli_11_space_add_without_type_opens_the_picker() {
    let (tmp, root) = central("cli11");
    let run = |args: &[&str]| rivet(&tmp, &tmp, args);
    assert!(run(&["space", "create", "api"]).0);
    assert!(run(&["space", "select", "api"]).0);
    assert!(!run(&["space", "add"]).0, "the picker needs a terminal");
    assert!(!root.join("spaces/api/skills").exists());
    fs::remove_dir_all(&tmp).unwrap();
}

#[test]
#[cfg(unix)]
fn cli_12_space_add_without_a_selected_space_fails() {
    let (tmp, _root) = central("cli12");
    assert!(rivet(&tmp, &tmp, &["space", "create", "api"]).0);
    assert!(rivet(&tmp, &tmp, &["workspace", "create", "acme"]).0);
    assert!(
        rivet(&tmp, &tmp, &["workspace", "exit"]).0,
        "exit clears the selection"
    );
    let out = Command::new(env!("CARGO_BIN_EXE_rivet"))
        .args(["space", "add", "skill"])
        .current_dir(&tmp)
        .env("HOME", &tmp)
        .output()
        .unwrap();
    assert_eq!(out.status.code(), Some(1));
    let err = String::from_utf8_lossy(&out.stderr);
    assert!(
        err.contains("no space selected, run `rivet space select`"),
        "{err}"
    );
    fs::remove_dir_all(&tmp).unwrap();
}

#[test]
#[cfg(unix)]
fn cli_09_space_select_refuses_a_symlinked_space() {
    let (tmp, root) = central("cli09s");
    let outside = tmp.join("outside");
    fs::create_dir(&outside).unwrap();
    std::os::unix::fs::symlink(&outside, root.join("spaces/evil")).unwrap();

    assert!(!rivet(&tmp, &tmp, &["space", "select", "evil"]).0);
    assert!(!rivet(&tmp, &tmp, &["space", "add", "skill"]).0);
    assert!(!outside.join("skills").exists(), "nothing written outside");
    fs::remove_dir_all(&tmp).unwrap();
}

#[test]
#[cfg(unix)]
fn cli_05_copy_skips_a_symlinked_type_folder() {
    let (tmp, root) = central("cli05f");
    let outside = tmp.join("outside/demo");
    fs::create_dir_all(&outside).unwrap();
    fs::write(outside.join("SKILL.md"), "secret").unwrap();
    let project = tmp.join("project/.claude");
    fs::create_dir_all(&project).unwrap();
    std::os::unix::fs::symlink(tmp.join("outside"), project.join("skills")).unwrap();

    let (ok, out) = rivet(
        &tmp,
        &tmp.join("project"),
        &["global", "add", "skill", "demo"],
    );
    assert!(ok);
    assert_eq!(out, "no skills in this project\n");
    assert!(!root.join("globals/skills/demo").exists());
    fs::remove_dir_all(&tmp).unwrap();
}

#[test]
#[cfg(unix)]
fn cli_08_space_list_still_lists_when_the_selected_space_is_gone() {
    let (tmp, root) = central("cli08g");
    let run = |args: &[&str]| rivet(&tmp, &tmp, args);
    assert!(run(&["space", "create", "api"]).0);
    assert!(run(&["space", "create", "web"]).0);
    assert!(run(&["space", "select", "web"]).0);
    fs::remove_dir_all(root.join("spaces/web")).unwrap();

    let (ok, out) = run(&["space", "list"]);
    assert!(ok);
    assert_eq!(out, "  api\n");
    fs::remove_dir_all(&tmp).unwrap();
}

fn rivet_with_input(home: &Path, args: &[&str], input: &str) -> (bool, String) {
    use std::io::Write;
    use std::process::Stdio;
    let mut child = Command::new(env!("CARGO_BIN_EXE_rivet"))
        .args(args)
        .current_dir(home)
        .env("HOME", home)
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .unwrap();
    child
        .stdin
        .take()
        .unwrap()
        .write_all(input.as_bytes())
        .unwrap();
    let out = child.wait_with_output().unwrap();
    (
        out.status.success(),
        String::from_utf8_lossy(&out.stdout).into_owned(),
    )
}

#[test]
#[cfg(unix)]
fn cli_17_space_add_skill_asks_the_name_and_creates_the_folder() {
    let (tmp, root) = central("cli17");
    assert!(rivet(&tmp, &tmp, &["space", "create", "api"]).0);
    assert!(rivet(&tmp, &tmp, &["space", "select", "api"]).0);

    let (ok, out) = rivet_with_input(&tmp, &["space", "add", "skill"], "deploy\n");
    assert!(ok);
    assert!(out.contains("Skill name"), "{out}");
    assert!(root.join("spaces/api/skills/deploy").is_dir());

    assert!(
        !rivet_with_input(&tmp, &["space", "add", "skill"], "deploy\n").0,
        "exists"
    );
    assert!(
        !rivet_with_input(&tmp, &["space", "add", "skill"], "../x\n").0,
        "invalid"
    );
    assert!(
        !rivet_with_input(&tmp, &["space", "add", "skill"], "\n").0,
        "empty"
    );
    assert!(!root.join("spaces/api/x").exists());
    fs::remove_dir_all(&tmp).unwrap();
}

#[test]
#[cfg(unix)]
fn cli_18_space_create_selects_the_new_space() {
    let (tmp, root) = central("cli18");
    let run = |args: &[&str]| rivet(&tmp, &tmp, args);
    assert!(run(&["space", "create", "api"]).0);
    assert_eq!(run(&["space", "list"]).1, "* api\n");
    assert!(run(&["space", "create", "web"]).0);
    assert_eq!(run(&["space", "list"]).1, "  api\n* web\n");
    assert!(!run(&["space", "create", "web"]).0, "duplicate");
    assert_eq!(run(&["space", "list"]).1, "  api\n* web\n");
    let config = fs::read_to_string(root.join("config.toml")).unwrap();
    assert!(config.contains("space = \"web\""), "{config}");
    fs::remove_dir_all(&tmp).unwrap();
}

#[test]
#[cfg(unix)]
fn cli_19_new_skill_gets_a_skill_md() {
    let (tmp, root) = central("cli19");
    assert!(rivet(&tmp, &tmp, &["space", "create", "api"]).0);
    assert!(rivet_with_input(&tmp, &["space", "add", "skill"], "deploy\n").0);
    let skill = fs::read_to_string(root.join("spaces/api/skills/deploy/SKILL.md")).unwrap();
    assert_eq!(skill, "---\nname: deploy\ndescription:\n---\n");
    fs::remove_dir_all(&tmp).unwrap();
}
