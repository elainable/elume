//! elume: the Luau runtime. `elume new` creates a project and `elume run` runs it.
//! Reads the `elume` section of the project's `.config.luau`. Scripts get the engine with `require("@elume/gfx")` and so on.

use std::env;
use std::fmt::Display;
use std::path::Path;
use std::process::ExitCode;

use engine_platform::platform;

use crate::elume::Elume;

mod elume;
mod template;

const USAGE: &str = "\
usage:
  elume new <path>    create a project from the template
  elume run [path]    run a project folder or a .luau file (default: .)";

fn main() -> ExitCode {
    let args: Vec<String> = env::args().skip(1).collect();
    let args: Vec<&str> = args.iter().map(String::as_str).collect();

    match args[..] {
        ["new", path] => new(Path::new(path)),
        ["run"] => run(Path::new(".")),
        ["run", path] => run(Path::new(path)),
        ["help" | "--help" | "-h"] => {
            println!("{USAGE}");
            ExitCode::SUCCESS
        }
        _ => fail(USAGE),
    }
}

fn new(path: &Path) -> ExitCode {
    if let Err(e) = template::create(path) {
        return fail(e);
    }

    println!(
        "created {}\n\n  elume run {}",
        path.display(),
        path.display()
    );
    ExitCode::SUCCESS
}

fn run(path: &Path) -> ExitCode {
    let elume = match Elume::new(path) {
        Ok(elume) => elume,
        Err(e) => return fail(e),
    };

    match platform::run(elume.config.platform(), elume) {
        Ok(Elume { error: Some(e), .. }) => fail(e),
        Ok(_) => ExitCode::SUCCESS,
        Err(e) => fail(e),
    }
}

fn fail(error: impl Display) -> ExitCode {
    eprintln!("{error}");
    ExitCode::FAILURE
}
