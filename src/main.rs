use clap::Parser;
use std::fs;
use std::io::Result;
use std::path::PathBuf;

#[derive(Parser, Debug)]
#[command(author, version, about)]
struct Cli {
    #[arg(long, hide = true, env = "PWD", default_value = ".")]
    cwd: PathBuf,
    #[arg(hide = true, long)]
    complete: Option<String>,
    /// Location
    #[arg(value_name = "TARGET")]
    target: Option<String>,
}

fn main() -> Result<()> {
    let cli = Cli::parse();

    if let Some(partial) = cli.complete {
        handle_completion(partial);
        return Ok(());
    }

    //Saved location
    if let Some(target) = cli.target {
        if let Some(fav_path) = check_location(target.clone()) {
            if fav_path.exists() && fav_path != cli.cwd {
                println!("{}", fav_path.display());
                return Ok(());
            }
        }
        eprintln!("Wrong Location");
        std::process::exit(1);
    }
    Ok(())
}

fn get_home_dir() -> PathBuf {
    match dirs_next::home_dir() {
        Some(dir) => dir,
        None => PathBuf::from(format!("/home/{}", whoami::username())),
    }
}

fn get_conf_dir() -> PathBuf {
    get_home_dir().join(".config/scuttler/locations.txt")
}

fn get_location_list() -> Vec<PathBuf> {
    //Create favourites list from config file
    match fs::read_to_string(get_conf_dir()) {
        Ok(text) => {
            let paths: Vec<PathBuf> = text
                .lines()
                .filter(|l| !l.trim().is_empty())
                .map(PathBuf::from)
                .collect();
            paths
        }
        Err(_err) => Vec::new(),
    }
}

fn get_location_names() -> Vec<String> {
    let loc_list = get_location_list();
    let loc_names: Vec<String> = loc_list
        .iter()
        .filter_map(|p| p.file_name())
        .filter_map(|name| name.to_str())
        .map(|s| s.to_string())
        .collect::<Vec<String>>();
    loc_names
}

fn check_location(target: String) -> Option<PathBuf> {
    let fav_upper = target.to_ascii_uppercase();
    let fav_list = get_location_list();
    let path = fav_list
        .iter()
        .find(|p| {
            p.file_name()
                .and_then(|name| name.to_str())
                .map(|name| name.to_ascii_uppercase() == fav_upper)
                .unwrap_or(false)
        })
        .cloned();
    path
}

fn handle_completion(partial: String) {
    let partial_upper = partial.to_uppercase();
    for loc in get_location_names() {
        if loc.to_uppercase().starts_with(&partial_upper) {
            println!("loc:{loc}");
        }
    }
}
