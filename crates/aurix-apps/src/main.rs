use aurix_apps::{list_directory, system_snapshot, STORE_CATALOG};
use std::{env, path::PathBuf, process};

fn main() {
    let mut args = env::args().skip(1);
    let command = args.next().unwrap_or_else(|| "help".into());
    let result = match command.as_str() {
        "files" => {
            let path = args.next().map(PathBuf::from).unwrap_or_else(|| env::current_dir().unwrap_or_else(|_| PathBuf::from(".")));
            match list_directory(&path) {
                Ok(entries) => {
                    println!("AuriFiles — {}", path.display());
                    for entry in entries {
                        let marker = if entry.is_directory { "[DIR] " } else { "      " };
                        println!("{marker}{:<36} {:>10} bytes", entry.name, entry.size_bytes);
                    }
                    Ok(())
                }
                Err(error) => Err(error),
            }
        }
        "tasks" => match system_snapshot() {
            Ok(snapshot) => {
                println!("AuriTask — {} processes", snapshot.processes.len());
                if let Some(total) = snapshot.total_memory_kib { println!("Memory: {} MiB total, {} MiB available", total / 1024, snapshot.available_memory_kib.unwrap_or(0) / 1024); }
                if let Some(uptime) = snapshot.uptime_seconds { println!("Uptime: {}h {}m", uptime / 3600, (uptime % 3600) / 60); }
                println!("{:>7}  {:>10}  NAME", "PID", "RSS KiB");
                for process in snapshot.processes.iter().take(30) { println!("{:>7}  {:>10}  {}", process.pid, process.memory_kib, process.name); }
                Ok(())
            }
            Err(error) => Err(error),
        },
        "store" => {
            println!("AuriStore — offline catalogue");
            for item in STORE_CATALOG { println!("{:<18} {} — {}", item.id, if item.installed { "installed" } else { "available" }, item.description); }
            println!("Package installation and repository sync are not implemented yet.");
            Ok(())
        }
        "help" | "--help" | "-h" => {
            println!("AURIX standalone apps\n\nUsage: aurix-apps <files|tasks|store> [path]\n  files [path]  Browse a directory\n  tasks         Inspect Linux processes and memory\n  store         View the offline app catalogue");
            Ok(())
        }
        other => Err(format!("unknown app command: {other}")),
    };
    if let Err(error) = result { eprintln!("aurix-apps: {error}"); process::exit(1); }
}
