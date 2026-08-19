use clap::{Parser, Subcommand};
use std::collections::HashMap;
use serde::{Serialize, Deserialize};
use directories::ProjectDirs;
use std::path::PathBuf;
use std::process::Command;
use anyhow::Context;


#[derive(Parser)]
#[command(name = "quac", version)]
struct Cli {
    #[command(subcommand)]
    cmd: Commands,
}

#[derive(Subcommand)]
enum Commands {
    Add { name: String, path: PathBuf },
    Remove { name: String },
    List,

    #[command(external_subcommand)]
    Run(Vec<String>),
}

#[derive(Serialize, Deserialize, Default)]
struct Store {
    shortcuts: HashMap<String, PathBuf>,
}

fn main() -> anyhow::Result<()> {
    let dirs = ProjectDirs::from("", "", "quac").unwrap();
    let file = dirs.config_dir().join("shortcuts.json");
    std::fs::create_dir_all(dirs.config_dir())?;
    let mut store: Store = std::fs::read_to_string(&file)
        .ok()                                           
        .and_then(|t| serde_json::from_str(&t).ok())    
        .unwrap_or_default(); 
    let cli = Cli::parse();
    match cli.cmd {
        Commands::List => {
            for (name, pfad) in &store.shortcuts {
                println!("{name} -> {}", pfad.display());
            }
        }
        Commands::Add { name, path } => {
            store.shortcuts.insert(name, path.canonicalize().with_context(|| format!("Datei nicht gefunden: {}", path.display()))?);
            let text = serde_json::to_string_pretty(&store)?;  
            std::fs::write(&file, text)?;
        }
        Commands::Remove { name } => {
            store.shortcuts.remove(&name);
            let text = serde_json::to_string_pretty(&store)?;  
            std::fs::write(&file, text)?;
        }
        Commands::Run(args) => {
            // args ist hier ein Vec<String>
            let shortcut = &args[0];
            let _rest = &args[1..];
            if store.shortcuts.contains_key(shortcut) {
                let script_path = store.shortcuts.get(shortcut).context("Shortcut existiert nicht")?;
                let status = Command::new("python3")
                    .arg(&script_path)
                    .status()?;    
                std::process::exit(status.code().unwrap_or(1));
            }
        }
    }

    Ok(())
}
