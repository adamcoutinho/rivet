//! The central repository on disk: registry, root, spaces, workspaces and imports.

use std::error::Error;
use std::fs;
use std::path::{Path, PathBuf};

use serde::{Deserialize, Serialize};
use toml::{Table, Value};

pub type Result<T> = std::result::Result<T, Box<dyn Error>>;

pub const KINDS: [&str; 6] = ["skills", "agents", "rules", "hooks", "scripts", "settings"];
pub const TARGETS: [&str; 4] = [".claude", ".agents", ".gemini", ".codex"];

#[derive(Default, Serialize, Deserialize)]
struct Setup {
    rivet: Projects,
}

#[derive(Default, Serialize, Deserialize)]
struct Projects {
    #[serde(default)]
    projects: Vec<PathBuf>,
}

fn setup_path() -> Result<PathBuf> {
    let home = std::env::home_dir().ok_or("cannot find the home directory")?;
    Ok(home.join(".rivet-config").join("setup-config.yml"))
}

fn load_setup(path: &Path) -> Result<Setup> {
    if !path.exists() {
        return Ok(Setup::default());
    }
    serde_yaml_ng::from_str(&fs::read_to_string(path)?)
        .map_err(|e| format!("invalid {}: {e}", path.display()).into())
}

fn save_setup(path: &Path, setup: &Setup) -> Result<()> {
    fs::create_dir_all(path.parent().ok_or("invalid config path")?)?;
    fs::write(path, serde_yaml_ng::to_string(setup)?)?;
    Ok(())
}

/// Creates the user config if missing. Returns its path and the registered projects.
pub fn configure() -> Result<(PathBuf, Vec<PathBuf>)> {
    let path = setup_path()?;
    let setup = load_setup(&path)?;
    if !path.exists() {
        save_setup(&path, &setup)?;
    }
    Ok((path, setup.rivet.projects))
}

/// Moves `root` to the end of the registry: the last entry is the default project.
fn register(root: &Path) -> Result<()> {
    let path = setup_path()?;
    let mut setup = load_setup(&path)?;
    setup.rivet.projects.retain(|p| p != root);
    setup.rivet.projects.push(root.to_path_buf());
    save_setup(&path, &setup)
}

fn read_config(root: &Path) -> Result<Table> {
    let table: Table = fs::read_to_string(root.join("config.toml"))?.parse()?;
    if !table.get("rivet").is_some_and(Value::is_table) {
        return Err("config.toml has no [rivet] table".into());
    }
    Ok(table)
}

/// The rivet root containing the current directory, else the last registered one.
pub fn find_root() -> Result<PathBuf> {
    let cwd = std::env::current_dir()?;
    if let Some(root) = cwd.ancestors().find(|d| read_config(d).is_ok()) {
        return Ok(root.to_path_buf());
    }
    let root = load_setup(&setup_path()?)?
        .rivet
        .projects
        .pop()
        .ok_or("no rivet project registered; run `rivet init <path>` first")?;
    read_config(&root).map_err(|e| format!("registered project {}: {e}", root.display()))?;
    eprintln!("using {}", root.display());
    Ok(root)
}

fn keep_dir(dir: &Path) -> Result<()> {
    fs::create_dir_all(dir)?;
    // git does not track empty folders
    if fs::read_dir(dir)?.next().is_none() {
        fs::write(dir.join(".gitkeep"), "")?;
    }
    Ok(())
}

pub fn init(path: &Path) -> Result<PathBuf> {
    fs::create_dir_all(path)?;
    let root = path.canonicalize()?;
    let config = root.join("config.toml");
    if config.exists() {
        read_config(&root).map_err(|e| format!("refusing to touch {}: {e}", config.display()))?;
    }
    for kind in KINDS {
        keep_dir(&root.join("globals").join(kind))?;
    }
    keep_dir(&root.join("spaces"))?;
    keep_dir(&root.join("workspaces"))?;
    if !config.exists() {
        fs::write(&config, "[rivet]\n")?;
    }
    if !root.join(".git").exists() {
        git2::Repository::init(&root)?;
    }
    register(&root)?;
    Ok(root)
}

fn check_name(name: &str) -> Result<()> {
    if name.is_empty() || name.starts_with('.') || name.contains(['/', '\\']) {
        return Err(format!("invalid name {name:?}").into());
    }
    Ok(())
}

/// Visible, non-symlink entries of `dir`, sorted. A missing `dir` is empty.
fn entries(dir: &Path) -> Result<Vec<(String, PathBuf)>> {
    // a symlinked folder could pull in files from outside, like a symlinked entry
    if !is_real_dir(dir) {
        return Ok(Vec::new());
    }
    let mut found = Vec::new();
    for entry in fs::read_dir(dir)? {
        let entry = entry?;
        let name = entry.file_name().to_string_lossy().into_owned();
        if !name.starts_with('.') && !entry.file_type()?.is_symlink() {
            found.push((name, entry.path()));
        }
    }
    found.sort();
    Ok(found)
}

pub fn list_dirs(dir: &Path) -> Result<Vec<String>> {
    Ok(entries(dir)?
        .into_iter()
        .filter(|(_, path)| path.is_dir())
        .map(|(name, _)| name)
        .collect())
}

/// Creates `dir/name` with its `<what>.yml`.
fn create_named(dir: &Path, name: &str, what: &str) -> Result<PathBuf> {
    check_name(name)?;
    fs::create_dir_all(dir)?;
    let path = dir.join(name);
    fs::create_dir(&path).map_err(|e| format!("cannot create {what} {name:?}: {e}"))?;
    let meta = std::collections::BTreeMap::from([("name", name)]);
    fs::write(
        path.join(format!("{what}.yml")),
        serde_yaml_ng::to_string(&meta)?,
    )?;
    Ok(path)
}

pub fn create_workspace(root: &Path, name: &str) -> Result<PathBuf> {
    create_named(&root.join("workspaces"), name, "workspace")
}

/// Where spaces live: inside the selected workspace, or `spaces/` in global mode.
pub fn spaces_dir(root: &Path) -> Result<PathBuf> {
    match selected_workspace(root)? {
        Some(ws) => Ok(root.join("workspaces").join(ws)),
        None => Ok(root.join("spaces")),
    }
}

pub fn create_space(root: &Path, name: &str) -> Result<PathBuf> {
    create_named(&spaces_dir(root)?, name, "space")
}

/// Creates the missing `kinds` folders in `space`. Returns the ones it created.
pub fn add_kinds(space: &Path, kinds: &[&str]) -> Result<Vec<PathBuf>> {
    let mut created = Vec::new();
    for kind in kinds {
        let dir = space.join(kind);
        // anything already there, symlinks included, is left alone
        if dir.symlink_metadata().is_err() {
            keep_dir(&dir)?;
            created.push(dir);
        }
    }
    Ok(created)
}

/// Creates the folder `space/kind/name`. Fails if it exists, so nothing is overwritten.
pub fn create_item(space: &Path, kind: &str, name: &str) -> Result<PathBuf> {
    check_name(name)?;
    let kind_dir = space.join(kind);
    if kind_dir.symlink_metadata().is_ok_and(|m| m.is_symlink()) {
        return Err(format!("{} is a symlink", kind_dir.display()).into());
    }
    fs::create_dir_all(&kind_dir)?;
    let path = kind_dir.join(name);
    fs::create_dir(&path).map_err(|e| format!("cannot create {kind} {name:?}: {e}"))?;
    if kind == "skills" {
        fs::write(
            path.join("SKILL.md"),
            format!("---\nname: {name}\ndescription:\n---\n"),
        )?;
    }
    Ok(path)
}

pub fn selected_workspace(root: &Path) -> Result<Option<String>> {
    let config = read_config(root)?;
    let Some(name) = config["rivet"].get("workspace").and_then(Value::as_str) else {
        return Ok(None);
    };
    // config.toml may come from a cloned repository, so validate before joining paths
    check_name(name)?;
    if !root.join("workspaces").join(name).is_dir() {
        return Err(format!("workspace {name:?} is gone; run `rivet workspace exit`").into());
    }
    Ok(Some(name.to_string()))
}

/// A folder that is not a symlink to one.
fn is_real_dir(path: &Path) -> bool {
    path.symlink_metadata().is_ok_and(|m| m.is_dir())
}

/// The selected space, if it still exists where spaces live now.
pub fn selected_space(root: &Path) -> Result<Option<String>> {
    let config = read_config(root)?;
    let Some(name) = config["rivet"].get("space").and_then(Value::as_str) else {
        return Ok(None);
    };
    check_name(name)?;
    if !is_real_dir(&spaces_dir(root)?.join(name)) {
        return Err(format!("space {name:?} is gone; run `rivet space select`").into());
    }
    Ok(Some(name.to_string()))
}

pub fn select_space(root: &Path, name: &str) -> Result<()> {
    check_name(name)?;
    if !is_real_dir(&spaces_dir(root)?.join(name)) {
        return Err(format!("no space {name:?}").into());
    }
    let mut config = read_config(root)?;
    let rivet = config["rivet"]
        .as_table_mut()
        .ok_or("config.toml has no [rivet] table")?;
    rivet.insert("space".into(), name.into());
    fs::write(root.join("config.toml"), toml::to_string(&config)?)?;
    Ok(())
}

/// `None` returns to global mode.
pub fn select_workspace(root: &Path, name: Option<&str>) -> Result<()> {
    let mut config = read_config(root)?;
    let rivet = config["rivet"]
        .as_table_mut()
        .ok_or("config.toml has no [rivet] table")?;
    // a space belongs to the scope it was selected in
    rivet.remove("space");
    match name {
        Some(name) => {
            check_name(name)?;
            if !root.join("workspaces").join(name).is_dir() {
                return Err(format!("no workspace {name:?}").into());
            }
            rivet.insert("workspace".into(), name.into());
        }
        None => {
            rivet.remove("workspace");
        }
    }
    fs::write(root.join("config.toml"), toml::to_string(&config)?)?;
    Ok(())
}

pub struct Item {
    pub label: String,
    src: PathBuf,
    /// Path relative to the target folder.
    dest: PathBuf,
}

impl Item {
    /// The file or folder name, which `global add` matches against.
    pub fn name(&self) -> String {
        self.dest
            .file_name()
            .map(|n| n.to_string_lossy().into_owned())
            .unwrap_or_default()
    }
}

/// Items of one type in the project's `.claude`, `.agents`, ... folders. Settings are the
/// `settings*` files at the top of the folder.
pub fn project_items(project: &Path, kind: &str) -> Result<Vec<Item>> {
    let mut items = Vec::new();
    for target in TARGETS {
        let dir = project.join(target);
        let found = if kind == "settings" {
            entries(&dir)?
                .into_iter()
                .filter(|(name, path)| name.starts_with("settings") && path.is_file())
                .collect()
        } else {
            entries(&dir.join(kind))?
        };
        for (name, src) in found {
            items.push(Item {
                label: format!("{target}/{kind}/{name}"),
                src,
                dest: Path::new(kind).join(&name),
            });
        }
    }
    Ok(items)
}

/// Everything that can be imported: globals, spaces and workspace spaces.
pub fn import_items(root: &Path) -> Result<Vec<Item>> {
    let mut sources = vec![("globals".to_string(), root.join("globals"))];
    for (name, path) in entries(&root.join("spaces"))? {
        sources.push((format!("spaces/{name}"), path));
    }
    for (ws, path) in entries(&root.join("workspaces"))? {
        for (name, path) in entries(&path)? {
            sources.push((format!("workspaces/{ws}/{name}"), path));
        }
    }

    let mut items = Vec::new();
    for (source, dir) in sources {
        for kind in KINDS {
            for (name, src) in entries(&dir.join(kind))? {
                // settings files sit at the top of the target, e.g. .claude/settings.json
                let dest = match kind {
                    "settings" => PathBuf::from(&name),
                    _ => Path::new(kind).join(&name),
                };
                items.push(Item {
                    label: format!("{source}/{kind}/{name}"),
                    src,
                    dest,
                });
            }
        }
    }
    Ok(items)
}

/// The valid spelling of a resource type: `skill` and `skills` both give `skills`.
pub fn parse_kind(name: &str) -> Result<&'static str> {
    KINDS
        .into_iter()
        .find(|kind| *kind == name || kind.strip_suffix('s') == Some(name))
        .ok_or_else(|| {
            let valid: Vec<_> = KINDS.iter().map(|k| k.trim_end_matches('s')).collect();
            format!("unknown type {name:?}, valid types: {}", valid.join(", ")).into()
        })
}

/// Items of `globals/`, optionally limited to one resource type.
pub fn global_items(root: &Path, kind: Option<&str>) -> Result<Vec<Item>> {
    let prefix = match kind {
        Some(kind) => format!("globals/{kind}/"),
        None => "globals/".to_string(),
    };
    Ok(import_items(root)?
        .into_iter()
        .filter(|item| item.label.starts_with(&prefix))
        .collect())
}

/// Keeps the items whose label contains `query`, ignoring case.
pub fn search(items: Vec<Item>, query: &str) -> Vec<Item> {
    let query = query.to_lowercase();
    items
        .into_iter()
        .filter(|item| item.label.to_lowercase().contains(&query))
        .collect()
}

fn copy_tree(src: &Path, dest: &Path) -> std::io::Result<()> {
    if src.is_dir() {
        fs::create_dir_all(dest)?;
        for entry in fs::read_dir(src)? {
            let entry = entry?;
            // a symlink could pull files from outside the repository into the project
            if !entry.file_type()?.is_symlink() {
                copy_tree(&entry.path(), &dest.join(entry.file_name()))?;
            }
        }
    } else {
        fs::copy(src, dest)?;
    }
    Ok(())
}

/// Copies `item` into `target`. Returns false, changing nothing, if it already exists.
pub fn import(item: &Item, target: &Path) -> Result<bool> {
    let dest = target.join(&item.dest);
    if dest.symlink_metadata().is_ok() {
        return Ok(false);
    }
    fs::create_dir_all(dest.parent().ok_or("invalid destination")?)?;
    if let Err(e) = copy_tree(&item.src, &dest) {
        // drop the partial copy so that a retry does not skip it
        let _ = fs::remove_dir_all(&dest).or_else(|_| fs::remove_file(&dest));
        return Err(format!("cannot import {}: {e}", item.label).into());
    }
    Ok(true)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn cli_02_global_items_are_limited_to_one_type() {
        let tmp = std::env::temp_dir().join(format!("rivet-global-{}", std::process::id()));
        let _ = fs::remove_dir_all(&tmp);
        fs::create_dir_all(tmp.join("globals/skills/demo")).unwrap();
        fs::create_dir_all(tmp.join("globals/rules/style")).unwrap();
        fs::create_dir_all(tmp.join("spaces/api/skills/other")).unwrap();

        let labels = |kind| -> Vec<String> {
            global_items(&tmp, kind)
                .unwrap()
                .into_iter()
                .map(|i| i.label)
                .collect()
        };
        assert_eq!(labels(Some("skills")), ["globals/skills/demo"]);
        let mut all = labels(None);
        all.sort();
        assert_eq!(all, ["globals/rules/style", "globals/skills/demo"]);
        assert_eq!(parse_kind("skill").unwrap(), "skills");
        assert_eq!(parse_kind("skills").unwrap(), "skills");
        fs::remove_dir_all(&tmp).unwrap();
    }

    #[test]
    fn import_never_overwrites_or_follows_symlinks() {
        let tmp = std::env::temp_dir().join(format!("rivet-import-{}", std::process::id()));
        let _ = fs::remove_dir_all(&tmp);
        let root = tmp.join("root");
        let target = tmp.join("project/.claude");
        let skill = root.join("globals/skills/demo");
        fs::create_dir_all(&skill).unwrap();
        fs::create_dir_all(root.join("workspaces/w/api/settings")).unwrap();
        fs::write(skill.join("SKILL.md"), "new").unwrap();
        fs::write(root.join("workspaces/w/api/settings/settings.json"), "new").unwrap();
        fs::write(tmp.join("secret"), "secret").unwrap();
        #[cfg(unix)]
        std::os::unix::fs::symlink(tmp.join("secret"), skill.join("leak")).unwrap();
        fs::create_dir_all(&target).unwrap();
        fs::write(target.join("settings.json"), "mine").unwrap();

        let items = import_items(&root).unwrap();
        let labels: Vec<_> = items.iter().map(|i| i.label.as_str()).collect();
        assert_eq!(
            labels,
            [
                "globals/skills/demo",
                "workspaces/w/api/settings/settings.json"
            ]
        );

        assert!(import(&items[0], &target).unwrap());
        assert!(!import(&items[1], &target).unwrap());
        assert!(target.join("skills/demo/SKILL.md").exists());
        assert!(!target.join("skills/demo/leak").exists());
        assert_eq!(
            fs::read_to_string(target.join("settings.json")).unwrap(),
            "mine"
        );
        fs::remove_dir_all(&tmp).unwrap();
    }
}
