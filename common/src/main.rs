use advent_of_code::template::commands::{all, download, new_year, read, scaffold, solve, time};
use args::{AppArguments, parse};
use std::{env, path::Path};

#[cfg(feature = "today")]
use advent_of_code::template::Day;
#[cfg(feature = "today")]
use std::process;

mod args {
    use advent_of_code::template::Day;
    use std::process;

    pub enum AppArguments {
        Download {
            day: Day,
        },
        Read {
            day: Day,
        },
        Scaffold {
            day: Day,
            download: bool,
            overwrite: bool,
        },
        Solve {
            day: Day,
            release: bool,
            dhat: bool,
            submit: Option<u8>,
        },
        All {
            release: bool,
        },
        Time {
            all: bool,
            day: Option<Day>,
            store: bool,
        },
        NewYear {
            year: u16,
        },
        #[cfg(feature = "today")]
        Today,
    }

    /// Returns the command and the `--year` flag, if given.
    pub fn parse() -> Result<(AppArguments, Option<u16>), Box<dyn std::error::Error>> {
        let mut args = pico_args::Arguments::from_env();

        let subcommand = args.subcommand()?;
        // parsed before the free-standing day argument so the flag can go anywhere.
        let year = args.opt_value_from_str(["-y", "--year"])?;

        let app_args = match subcommand.as_deref() {
            Some("all") => AppArguments::All {
                release: args.contains("--release"),
            },
            Some("time") => {
                let all = args.contains("--all");
                let store = args.contains("--store");

                AppArguments::Time {
                    all,
                    day: args.opt_free_from_str()?,
                    store,
                }
            }
            Some("download") => AppArguments::Download {
                day: args.free_from_str()?,
            },
            Some("read") => AppArguments::Read {
                day: args.free_from_str()?,
            },
            Some("scaffold") => AppArguments::Scaffold {
                day: args.free_from_str()?,
                download: args.contains("--download"),
                overwrite: args.contains("--overwrite"),
            },
            Some("solve") => AppArguments::Solve {
                day: args.free_from_str()?,
                release: args.contains("--release"),
                submit: args.opt_value_from_str("--submit")?,
                dhat: args.contains("--dhat"),
            },
            Some("new-year") => AppArguments::NewYear {
                year: args.free_from_str()?,
            },
            #[cfg(feature = "today")]
            Some("today") => AppArguments::Today,
            Some(x) => {
                eprintln!("Unknown command: {x}");
                process::exit(1);
            }
            None => {
                eprintln!("No command specified.");
                process::exit(1);
            }
        };

        let remaining = args.finish();
        if !remaining.is_empty() {
            eprintln!("Warning: unknown argument(s): {remaining:?}.");
        }

        Ok((app_args, year))
    }
}

mod year {
    use std::{env, fs, path::Path};

    /// Picks the year to work on: the `--year` flag, then the `AOC_YEAR` environment variable,
    /// then `AOC_YEAR` in the `.env` file at the workspace root, then the latest year in the workspace.
    pub fn resolve(flag: Option<u16>, root: &Path) -> Result<u16, String> {
        if let Some(year) = flag {
            return Ok(year);
        }

        let (value, source) = match env::var("AOC_YEAR") {
            Ok(value) => (value, "AOC_YEAR environment variable"),
            Err(_) => match from_dotenv(root) {
                Some(value) => (value, ".env"),
                None => {
                    return latest(root).ok_or_else(|| {
                        format!("no year directories found in {}.", root.display())
                    });
                }
            },
        };

        value
            .parse()
            .map_err(|_| format!("invalid year `{value}` in {source}."))
    }

    /// The highest `<year>/` directory at the workspace root that holds a cargo package.
    fn latest(root: &Path) -> Option<u16> {
        fs::read_dir(root)
            .ok()?
            .filter_map(Result::ok)
            .filter(|entry| entry.path().join("Cargo.toml").is_file())
            .filter_map(|entry| entry.file_name().to_str()?.parse().ok())
            .max()
    }

    fn from_dotenv(root: &Path) -> Option<String> {
        let contents = fs::read_to_string(root.join(".env")).ok()?;
        contents.lines().find_map(|line| {
            let line = line.trim();
            let (key, value) = line
                .strip_prefix("export ")
                .unwrap_or(line)
                .split_once('=')?;
            (key.trim() == "AOC_YEAR").then(|| value.trim().trim_matches(['"', '\'']).to_string())
        })
    }
}

fn workspace_root() -> &'static Path {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .parent()
        .expect("the advent_of_code crate lives inside the workspace")
}

/// Moves into the selected year's directory, which every command resolves its paths against,
/// and exports `AOC_YEAR` for the solution binaries it spawns.
fn enter_year(flag: Option<u16>) -> Result<(), String> {
    let root = workspace_root();
    let year = year::resolve(flag, root)?;

    let year_dir = root.join(year.to_string());
    if !year_dir.is_dir() {
        return Err(format!(
            "there is no directory for {year} at {}.",
            year_dir.display()
        ));
    }

    // SAFETY: runs at the start of `main`, before any other threads exist.
    unsafe { env::set_var("AOC_YEAR", year.to_string()) };
    env::set_current_dir(&year_dir)
        .map_err(|e| format!("could not enter {}: {e}", year_dir.display()))
}

fn main() {
    let parsed = parse()
        .map_err(|err| err.to_string())
        .and_then(|(args, year)| match args {
            // the year being created has no directory to enter yet.
            AppArguments::NewYear { .. } => Ok(args),
            _ => enter_year(year).map(|()| args),
        });

    match parsed {
        Err(err) => {
            eprintln!("Error: {err}");
            std::process::exit(1);
        }
        Ok(args) => match args {
            AppArguments::All { release } => all::handle(release),
            AppArguments::Time { day, all, store } => time::handle(day, all, store),
            AppArguments::Download { day } => download::handle(day),
            AppArguments::Read { day } => read::handle(day),
            AppArguments::NewYear { year } => new_year::handle(workspace_root(), year),
            AppArguments::Scaffold {
                day,
                download,
                overwrite,
            } => {
                scaffold::handle(day, overwrite);
                if download {
                    download::handle(day);
                }
            }
            AppArguments::Solve {
                day,
                release,
                dhat,
                submit,
            } => solve::handle(day, release, dhat, submit),
            #[cfg(feature = "today")]
            AppArguments::Today => {
                match Day::today() {
                    Some(day) => {
                        scaffold::handle(day, false);
                        download::handle(day);
                        read::handle(day)
                    }
                    None => {
                        eprintln!(
                            "`today` command can only be run between the 1st and \
                            the 25th of december. Please use `scaffold` with a specific day."
                        );
                        process::exit(1)
                    }
                };
            }
        },
    };
}
