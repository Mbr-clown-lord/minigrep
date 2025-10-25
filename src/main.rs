use minigrep::search;
use std::env;
use std::error::Error;
use std::fs;
use std::process;

fn main() {
    let config = Config::parse_config(env::args()).unwrap_or_else(|err| {
        eprintln!("Problem parsing arguments: {err}");
        process::exit(1);
    });

    run(config).unwrap_or_else(|err: Box<dyn Error>| {
        eprintln!("Error: {}", err);
        process::exit(1);
    });
}

struct Config {
    query: String,
    file_path: String,
    ignore_case: bool,
}

impl Config {
    fn parse_config(mut args: impl Iterator<Item = String>) -> Result<Config, &'static str> {
        args.next();

        let query = match args.next() {
            Some(arg) => arg,
            None => return Err("Didn't get a query string"),
        };

        let file_path = match args.next() {
            Some(arg) => arg,
            None => return Err("Didn't get a file path"),
        };

        let ignore_case = env::var("IGNORE_CASE").is_ok();

        Ok(Config {
            query,
            file_path,
            ignore_case,
        })
    }
}

fn run(config: Config) -> Result<(), Box<dyn Error>> {
    let contents = fs::read_to_string(config.file_path)?;

    if config.ignore_case {
        let results = search::search_case_insensitive(config.query.as_str(), &contents);
        if results.len() == 0 {
            eprintln!("Not found!");
        }

        for line in results {
            println!("{}", line);
        }
    } else {
        let results = search::search_case_sensitive(config.query.as_str(), &contents);
        if results.len() == 0 {
            eprintln!("Not found!");
        }
        for line in results {
            println!("{}", line);
        }
    }
    Ok(())
}
