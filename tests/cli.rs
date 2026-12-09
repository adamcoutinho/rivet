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
    assert_eq!(run(&["space", "list"]).1, "api\n");
    assert!(run(&["workspace", "exit"]).0);
    assert_eq!(run(&["space", "list"]).1, "backend\n");

    let other = tmp.join("other");
    fs::create_dir(&other).unwrap();
    fs::write(other.join("config.toml"), "name = 'not rivet'\n").unwrap();
    assert!(!run(&["init", "other"]).0, "foreign config.toml");
    assert!(!other.join("globals").exists());

    fs::remove_dir_all(&tmp).unwrap();
}
