use std::path::{Path, PathBuf};
use std::process::Command;

use anyhow::{Context, Result, ensure};

pub fn root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("..")
}

pub fn run(directory: &str, command: &str) -> Result<()> {
    eprintln!("> {command}");
    let status = shell(directory, command)
        .status()
        .with_context(|| format!("could not start: {command}"))?;
    ensure!(status.success(), "failed: {command}");
    Ok(())
}

pub fn read(directory: &str, command: &str) -> Result<String> {
    let output = shell(directory, command).output()?;
    ensure!(output.status.success(), "failed: {command}");
    Ok(String::from_utf8(output.stdout)?)
}

fn shell(directory: &str, command: &str) -> Command {
    let mut shell = Command::new("sh");
    shell
        .args(["-ec", command])
        .current_dir(root().join(directory));
    shell
}
