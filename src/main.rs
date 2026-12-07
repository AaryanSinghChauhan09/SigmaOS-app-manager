use sigmaos_app_manager::{AppCategory, AppManager, AppStatus, AppType, Application};
use std::path::PathBuf;
use std::process;

fn state_path() -> PathBuf {
    dirs::state_dir()
        .map(|p| p.join("sigmaos/app-manager.json"))
        .unwrap_or_else(|| PathBuf::from("/var/lib/sigmaos/app-manager.json"))
}

fn parse_category(s: &str) -> AppCategory {
    match s {
        "audio" => AppCategory::Audio,
        "video" => AppCategory::Video,
        "audiovideo" => AppCategory::AudioVideo,
        "dev" | "development" => AppCategory::Development,
        "edu" | "education" => AppCategory::Education,
        "game" => AppCategory::Game,
        "graphics" => AppCategory::Graphics,
        "network" => AppCategory::Network,
        "office" => AppCategory::Office,
        "science" => AppCategory::Science,
        "settings" => AppCategory::Settings,
        "system" => AppCategory::System,
        "utility" => AppCategory::Utility,
        _ => AppCategory::Other(s.to_string()),
    }
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let args: Vec<String> = std::env::args().collect();
    if args.len() < 2 {
        eprintln!("Usage: {} <command> [args]", args[0]);
        eprintln!("Commands:");
        eprintln!("  register <id> <name> <exec>");
        eprintln!("  remove <id>");
        eprintln!("  list");
        eprintln!("  get <id>");
        eprintln!("  category <cat>          List by category");
        eprintln!("  pinned                   List pinned");
        eprintln!("  visible                  List visible");
        eprintln!("  launch <id>              Record launch");
        eprintln!("  pin <id> [true|false]");
        eprintln!("  hide <id> [true|false]");
        eprintln!("  icon-theme <theme>");
        eprintln!("  stats                    Show statistics");
        eprintln!("  top <n>                  Most launched");
        eprintln!("  path                     Show state path");
        process::exit(1);
    }

    let mut mgr = AppManager::new(state_path())?;

    match args[1].as_str() {
        "register" => {
            if args.len() < 4 {
                eprintln!("Usage: {} register <id> <name> <exec>", args[0]);
                process::exit(1);
            }
            let app = Application::new(args[2].clone(), args[3].clone(), args[4].clone())?;
            mgr.register(app)?;
            mgr.save()?;
            println!("App registered");
        }
        "remove" => {
            if args.len() < 3 {
                eprintln!("Usage: {} remove <id>", args[0]);
                process::exit(1);
            }
            mgr.remove(&args[2])?;
            mgr.save()?;
            println!("App removed");
        }
        "list" => {
            for a in mgr.list() {
                println!(
                    "{} {} [{:?}] launches={}",
                    a.id, a.name, a.status, a.launch_count
                );
            }
        }
        "get" => {
            if args.len() < 3 {
                eprintln!("Usage: {} get <id>", args[0]);
                process::exit(1);
            }
            match mgr.get(&args[2]) {
                Some(a) => println!("{}", serde_json::to_string_pretty(a)?),
                None => {
                    eprintln!("App not found");
                    process::exit(1);
                }
            }
        }
        "category" => {
            if args.len() < 3 {
                eprintln!("Usage: {} category <cat>", args[0]);
                process::exit(1);
            }
            let cat = parse_category(&args[2]);
            for a in mgr.by_category(&cat) {
                println!("{} {}", a.id, a.name);
            }
        }
        "pinned" => {
            for a in mgr.pinned() {
                println!("{} {}", a.id, a.name);
            }
        }
        "visible" => {
            for a in mgr.visible() {
                println!("{} {}", a.id, a.name);
            }
        }
        "launch" => {
            if args.len() < 3 {
                eprintln!("Usage: {} launch <id>", args[0]);
                process::exit(1);
            }
            mgr.record_launch(&args[2])?;
            mgr.save()?;
            println!("Launch recorded");
        }
        "pin" => {
            if args.len() < 3 {
                eprintln!("Usage: {} pin <id> [true|false]", args[0]);
                process::exit(1);
            }
            let pinned = args.get(3).map(|s| s == "true").unwrap_or(true);
            mgr.set_pinned(&args[2], pinned)?;
            mgr.save()?;
            println!("App {}", if pinned { "pinned" } else { "unpinned" });
        }
        "hide" => {
            if args.len() < 3 {
                eprintln!("Usage: {} hide <id> [true|false]", args[0]);
                process::exit(1);
            }
            let hidden = args.get(3).map(|s| s == "true").unwrap_or(true);
            mgr.set_hidden(&args[2], hidden)?;
            mgr.save()?;
            println!("App {}", if hidden { "hidden" } else { "visible" });
        }
        "icon-theme" => {
            if args.len() < 3 {
                eprintln!("Usage: {} icon-theme <theme>", args[0]);
                process::exit(1);
            }
            mgr.set_icon_theme(args[2].clone());
            mgr.save()?;
            println!("Icon theme set");
        }
        "stats" => {
            println!("App Statistics:");
            println!("  Total apps: {}", mgr.apps.len());
            let counts = mgr.status_counts();
            for (status, count) in counts {
                println!("  {}: {}", status, count);
            }
        }
        "top" => {
            let n = args.get(2).and_then(|s| s.parse().ok()).unwrap_or(10);
            for a in mgr.most_launched(n) {
                println!("{} {} launches={}", a.id, a.name, a.launch_count);
            }
        }
        "path" => println!("{}", state_path().display()),
        _ => {
            eprintln!("Unknown command: {}", args[1]);
            process::exit(1);
        }
    }
    Ok(())
}
