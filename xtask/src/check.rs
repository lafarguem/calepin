use anyhow::Result;

use crate::comments;
use crate::shell::run;

pub fn check() -> Result<()> {
    comments::check()?;
    run(".", "cargo fmt --all --check")?;
    run(".", "cargo clippy --workspace --all-targets --locked")?;
    run(".", "cargo test --workspace --locked --quiet")?;
    run(".", "npx --yes jscpd@5.5.0 .")
}
