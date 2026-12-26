use std::fs;
use std::path::PathBuf;

pub fn read() -> Option<Vec<u8>> {
    paths().iter().find_map(|path| fs::read(path).ok())
}

#[cfg(target_os = "windows")]
fn paths() -> Vec<PathBuf> {
    let root = std::env::var("WINDIR").unwrap_or_else(|_| "C:\\Windows".into());
    let fonts = PathBuf::from(root).join("Fonts");

    ["malgun.ttf", "segoeui.ttf", "arial.ttf"]
        .iter()
        .map(|name| fonts.join(name))
        .collect()
}

#[cfg(target_os = "macos")]
fn paths() -> Vec<PathBuf> {
    [
        "/System/Library/Fonts/AppleSDGothicNeo.ttc",
        "/System/Library/Fonts/Helvetica.ttc",
        "/System/Library/Fonts/Supplemental/Arial.ttf",
    ]
    .iter()
    .map(PathBuf::from)
    .collect()
}

#[cfg(not(any(target_os = "windows", target_os = "macos")))]
fn paths() -> Vec<PathBuf> {
    let matched = std::process::Command::new("fc-match")
        .args(["--format=%{file}", "sans-serif"])
        .output()
        .ok()
        .and_then(|output| String::from_utf8(output.stdout).ok());

    matched
        .into_iter()
        .chain(
            [
                "/usr/share/fonts/truetype/dejavu/DejaVuSans.ttf",
                "/usr/share/fonts/TTF/DejaVuSans.ttf",
                "/usr/share/fonts/dejavu-sans-fonts/DejaVuSans.ttf",
            ]
            .map(String::from),
        )
        .map(PathBuf::from)
        .collect()
}
