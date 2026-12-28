use std::fs;
use std::io::{self, ErrorKind};
use std::path::Path;

const FILES: [(&str, &str); 9] = [
    (".config.luau", include_str!("../template/.config.luau")),
    ("main.luau", include_str!("../template/main.luau")),
    (
        ".elume/init.luau",
        include_str!("../template/.elume/init.luau"),
    ),
    (
        ".elume/clipboard.luau",
        include_str!("../template/.elume/clipboard.luau"),
    ),
    (
        ".elume/gfx.luau",
        include_str!("../template/.elume/gfx.luau"),
    ),
    (
        ".elume/input.luau",
        include_str!("../template/.elume/input.luau"),
    ),
    (
        ".elume/task.luau",
        include_str!("../template/.elume/task.luau"),
    ),
    (
        ".elume/time.luau",
        include_str!("../template/.elume/time.luau"),
    ),
    (
        ".elume/window.luau",
        include_str!("../template/.elume/window.luau"),
    ),
];

pub fn create(path: &Path) -> io::Result<()> {
    if path.exists() {
        return Err(io::Error::new(
            ErrorKind::AlreadyExists,
            format!("{} already exists", path.display()),
        ));
    }

    let name = path
        .file_name()
        .map_or("elume".into(), |name| name.to_string_lossy());

    fs::create_dir_all(path.join(".elume"))?;

    for (file, source) in FILES {
        fs::write(path.join(file), source.replace("$name", &name))?;
    }

    Ok(())
}
