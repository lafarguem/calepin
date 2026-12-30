mod apps;
mod check;
mod comments;
mod shell;

use anyhow::{Result, bail};

fn main() -> Result<()> {
    match std::env::args().nth(1).as_deref() {
        Some("setup") => shell::run(".", "git config core.hooksPath .githooks"),
        Some("check") => check::check(),
        Some("mac") => apps::build_mac(),
        Some("android") => apps::build_android(),
        _ => bail!("usage: cargo xtask <setup | check | mac | android>"),
    }
}
