mod repo;
mod tui;

use std::io::{self, Write};
use std::path::{Path, PathBuf};
use std::process::ExitCode;

use clap::{Args, Parser, Subcommand};
use indicatif::ProgressBar;
use std::io::IsTerminal;

/// Store skills, agents, rules, hooks, scripts and settings, and import them into projects.
#[derive(Parser)]
#[command(version)]
struct Cli {
    #[command(subcommand)]
    command: Command,
}

#[derive(Subcommand)]
enum Command {
    /// Create ~/.rivet-config/setup-config.yml and show the registered projects
    Configure,
    /// Create and register a central repository
    Init {
        #[arg(default_value = ".")]
        path: PathBuf,
    },
    /// Manage spaces, global or inside the selected workspace
    #[command(subcommand)]
    Space(SpaceCommand),
    /// Manage workspaces
    #[command(subcommand)]
    Workspace(WorkspaceCommand),
    /// Pick global resources and copy them into this project
    Global(GlobalArgs),
}

#[derive(Args)]
#[command(args_conflicts_with_subcommands = true)]
struct GlobalArgs {
    #[command(subcommand)]
    command: Option<GlobalCommand>,
    /// Only show this type: skill, agent, rule, hook, setting or script
    kind: Option<String>,
}

#[derive(Subcommand)]
enum GlobalCommand {
    /// Search global resources by name, then select and copy
    Search { query: String },
    /// Store resources of this project in the central repository
    Add {
        /// skill, agent, rule, hook, setting or script
        kind: String,
        /// Names to store; without names, pick them
        names: Vec<String>,
    },
}

#[derive(Subcommand)]
enum SpaceCommand {
    /// Create an empty space
    Create { name: Option<String> },
    /// Create the folders of these types in the selected space; without types, pick them
    Add {
        /// skill, agent, rule, hook, setting or script
        kinds: Vec<String>,
    },
    /// List spaces, marking the selected one
    List,
    /// Select the space that `space add` acts on
    Select { name: Option<String> },
}

#[derive(Subcommand)]
enum WorkspaceCommand {
    /// Create a workspace
    Create { name: Option<String> },
    /// List workspaces, marking the selected one
    List,
    /// Select a workspace
    Select { name: Option<String> },
    /// Return to global mode
    Exit,
}

fn main() -> ExitCode {
    match run(Cli::parse().command) {
        Ok(()) => ExitCode::SUCCESS,
        Err(e) => {
            eprintln!("error: {e}");
            ExitCode::FAILURE
        }
    }
}

fn run(command: Command) -> repo::Result<()> {
    match command {
        Command::Configure => {
            let (path, projects) = repo::configure()?;
            println!("config: {}", path.display());
            for project in projects {
                println!("  {}", project.display());
            }
        }
        Command::Init { path } => {
            let root = repo::init(&path)?;
            println!("initialized {}", root.display());
        }
        Command::Space(command) => space(command)?,
        Command::Workspace(command) => workspace(command)?,
        Command::Global(args) => global(args)?,
    }
    Ok(())
}

fn space(command: SpaceCommand) -> repo::Result<()> {
    let root = repo::find_root()?;
    match command {
        SpaceCommand::Create { name } => {
            let name = name_or_ask(name, "Space name")?;
            let path = repo::create_space(&root, &name)?;
            repo::select_space(&root, &name)?;
            println!("created {}", path.display());
            println!("selected space {name}");
        }
        SpaceCommand::Add { kinds } => add_to_space(&root, &kinds)?,
        SpaceCommand::List => {
            // a space that is gone must not stop the listing
            let selected = repo::selected_space(&root).unwrap_or(None);
            for name in repo::list_dirs(&repo::spaces_dir(&root)?)? {
                let mark = if selected.as_ref() == Some(&name) {
                    '*'
                } else {
                    ' '
                };
                println!("{mark} {name}");
            }
        }
        SpaceCommand::Select { name } => {
            let name = match name {
                Some(name) => name,
                None => {
                    let mut names = repo::list_dirs(&repo::spaces_dir(&root)?)?;
                    if names.is_empty() {
                        return Err("no spaces; run `rivet space create`".into());
                    }
                    match tui::pick("Select space", &names, false)? {
                        Some(picked) => names.swap_remove(picked[0]),
                        None => return Ok(()),
                    }
                }
            };
            repo::select_space(&root, &name)?;
            println!("selected space {name}");
        }
    }
    Ok(())
}

fn add_to_space(root: &Path, kinds: &[String]) -> repo::Result<()> {
    let name = repo::selected_space(root)?.ok_or("no space selected, run `rivet space select`")?;
    let kinds: Vec<&str> = if kinds.is_empty() {
        let options = [
            "all", "skills", "rules", "agents", "settings", "hooks", "scripts",
        ];
        let labels: Vec<String> = options.iter().map(|o| o.to_string()).collect();
        let picked = match tui::pick(&format!("Add to {name}"), &labels, true)? {
            Some(picked) if !picked.is_empty() => picked,
            _ => {
                println!("nothing added");
                return Ok(());
            }
        };
        if picked.contains(&0) {
            options[1..].to_vec()
        } else {
            picked.into_iter().map(|i| options[i]).collect()
        }
    } else {
        kinds
            .iter()
            .map(|k| repo::parse_kind(k))
            .collect::<repo::Result<_>>()?
    };
    let dir = repo::spaces_dir(root)?;

    if kinds == ["skills"] {
        let skill = name_or_ask(None, "Skill name")?;
        let path = repo::create_item(&dir.join(&name), "skills", &skill)?;
        println!("created {}", path.display());
        return Ok(());
    }
    let created = repo::add_kinds(&dir.join(&name), &kinds)?;
    if created.is_empty() {
        println!("nothing added, folders already exist");
    }
    for path in created {
        println!("created {}", path.display());
    }
    Ok(())
}

fn workspace(command: WorkspaceCommand) -> repo::Result<()> {
    let root = repo::find_root()?;
    let all = || repo::list_dirs(&root.join("workspaces"));
    match command {
        WorkspaceCommand::Create { name } => {
            let name = name_or_ask(name, "Workspace name")?;
            let path = repo::create_workspace(&root, &name)?;
            println!("created {}", path.display());
        }
        WorkspaceCommand::List => {
            let selected = repo::selected_workspace(&root)?;
            for name in all()? {
                let mark = if selected.as_ref() == Some(&name) {
                    '*'
                } else {
                    ' '
                };
                println!("{mark} {name}");
            }
        }
        WorkspaceCommand::Select { name } => {
            let name = match name {
                Some(name) => name,
                None => {
                    let mut names = all()?;
                    if names.is_empty() {
                        return Err("no workspaces; run `rivet workspace create`".into());
                    }
                    match tui::pick("Select workspace", &names, false)? {
                        Some(picked) => names.swap_remove(picked[0]),
                        None => return Ok(()),
                    }
                }
            };
            repo::select_workspace(&root, Some(&name))?;
            println!("selected workspace {name}");
        }
        WorkspaceCommand::Exit => {
            repo::select_workspace(&root, None)?;
            println!("global mode");
        }
    }
    Ok(())
}

fn global(args: GlobalArgs) -> repo::Result<()> {
    let root = repo::find_root()?;
    match args.command {
        Some(GlobalCommand::Search { query }) => {
            let items = repo::search(repo::global_items(&root, None)?, &query);
            if !io::stdout().is_terminal() {
                for item in &items {
                    println!("{}", item.label);
                }
                return Ok(());
            }
            copy_to_project(&root, items)
        }
        Some(GlobalCommand::Add { kind, names }) => global_add(&root, &kind, &names),
        None => {
            let kind = args.kind.as_deref().map(repo::parse_kind).transpose()?;
            copy_to_project(&root, repo::global_items(&root, kind)?)
        }
    }
}

fn global_add(root: &Path, kind: &str, names: &[String]) -> repo::Result<()> {
    let kind = repo::parse_kind(kind)?;
    let mut items = repo::project_items(&std::env::current_dir()?, kind)?;
    if items.is_empty() {
        println!("no {kind} in this project");
        return Ok(());
    }
    let chosen: Vec<repo::Item> = if names.is_empty() {
        let labels: Vec<String> = items.iter().map(|i| i.label.clone()).collect();
        let Some(picked) = tui::pick(&format!("Store {kind} in globals"), &labels, true)? else {
            return Ok(());
        };
        let mut slots: Vec<Option<repo::Item>> = items.into_iter().map(Some).collect();
        picked.into_iter().filter_map(|i| slots[i].take()).collect()
    } else {
        for name in names {
            if !items.iter().any(|i| &i.name() == name) {
                return Err(format!("no {kind} named {name:?} in this project").into());
            }
        }
        items.retain(|i| names.contains(&i.name()));
        items
    };

    let globals = root.join("globals");
    let mut stored = 0;
    for item in &chosen {
        if repo::import(item, &globals)? {
            stored += 1;
        } else {
            println!("skipped, already exists - {}", item.label);
        }
    }
    println!("stored {stored}");
    Ok(())
}

fn copy_to_project(root: &Path, items: Vec<repo::Item>) -> repo::Result<()> {
    if items.is_empty() {
        println!("nothing to import in {}", root.display());
        return Ok(());
    }

    let project = std::env::current_dir()?;
    let mut targets: Vec<String> = repo::TARGETS
        .iter()
        .filter(|t| project.join(t).is_dir())
        .map(|t| t.to_string())
        .collect();
    if targets.is_empty() {
        targets.push(".claude".into());
    } else if targets.len() > 1 {
        let Some(picked) = tui::pick("Import into", &targets, true)? else {
            return Ok(());
        };
        targets = picked.into_iter().map(|i| targets[i].clone()).collect();
        if targets.is_empty() {
            println!("nothing imported");
            return Ok(());
        }
    }

    let labels: Vec<String> = items.iter().map(|i| i.label.clone()).collect();
    let title = format!("Import into {}", targets.join(", "));
    let picked = match tui::pick(&title, &labels, true)? {
        Some(picked) if !picked.is_empty() => picked,
        _ => {
            println!("nothing imported");
            return Ok(());
        }
    };

    let bar = ProgressBar::new((picked.len() * targets.len()) as u64);
    let mut imported = 0;
    let mut skipped = Vec::new();
    for target in &targets {
        for &i in &picked {
            if repo::import(&items[i], &project.join(target))? {
                imported += 1;
            } else {
                skipped.push(format!("{} ({target})", items[i].label));
            }
            bar.inc(1);
        }
    }
    bar.finish_and_clear();

    println!("imported {imported}");
    for line in skipped {
        println!("skipped, already exists - {line}");
    }
    Ok(())
}

fn name_or_ask(name: Option<String>, question: &str) -> io::Result<String> {
    if let Some(name) = name {
        return Ok(name);
    }
    print!("{question}: ");
    io::stdout().flush()?;
    let mut line = String::new();
    io::stdin().read_line(&mut line)?;
    Ok(line.trim().to_string())
}
