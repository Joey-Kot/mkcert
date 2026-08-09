use anyhow::{Context, Result, bail};
use std::ffi::{OsStr, OsString};
use std::fs::{self, OpenOptions};
use std::io::Write;
use std::path::{Path, PathBuf};
use std::process::{Command, Output, Stdio};
use std::sync::Once;

#[cfg(unix)]
use std::os::unix::fs::{DirBuilderExt, OpenOptionsExt};

static SUDO_WARNING: Once = Once::new();

pub fn path_exists(path: impl AsRef<Path>) -> bool {
    path.as_ref().metadata().is_ok()
}

pub fn binary_path(name: impl AsRef<OsStr>) -> Option<PathBuf> {
    which::which(name).ok()
}

pub fn binary_exists(name: impl AsRef<OsStr>) -> bool {
    binary_path(name).is_some()
}

pub fn write_file(path: &Path, contents: &[u8], mode: u32) -> Result<()> {
    #[cfg(unix)]
    let mut file = OpenOptions::new()
        .write(true)
        .create(true)
        .truncate(true)
        .mode(mode)
        .open(path)
        .with_context(|| format!("failed to open {}", path.display()))?;
    #[cfg(not(unix))]
    let mut file = OpenOptions::new()
        .write(true)
        .create(true)
        .truncate(true)
        .open(path)
        .with_context(|| format!("failed to open {}", path.display()))?;
    #[cfg(not(unix))]
    let _ = mode;
    file.write_all(contents)
        .with_context(|| format!("failed to write {}", path.display()))?;
    Ok(())
}

pub fn create_dir_all(path: &Path, mode: u32) -> Result<()> {
    #[cfg(unix)]
    fs::DirBuilder::new()
        .recursive(true)
        .mode(mode)
        .create(path)
        .with_context(|| format!("failed to create {}", path.display()))?;
    #[cfg(not(unix))]
    fs::create_dir_all(path).with_context(|| format!("failed to create {}", path.display()))?;
    #[cfg(not(unix))]
    let _ = mode;
    Ok(())
}

pub fn command_with_sudo<I, S>(program: S, args: I) -> Command
where
    I: IntoIterator,
    I::Item: AsRef<OsStr>,
    S: AsRef<OsStr>,
{
    let program = program.as_ref().to_os_string();
    let args: Vec<OsString> = args
        .into_iter()
        .map(|arg| arg.as_ref().to_os_string())
        .collect();

    if is_root() {
        let mut command = Command::new(program);
        command.args(args);
        return command;
    }

    if !binary_exists("sudo") {
        SUDO_WARNING.call_once(|| {
            eprintln!(
                "Warning: \"sudo\" is not available, and mkcert is not running as root. The (un)install operation might fail. ⚠️"
            );
        });
        let mut command = Command::new(program);
        command.args(args);
        return command;
    }

    let mut command = Command::new("sudo");
    command
        .arg("--prompt=Sudo password:")
        .arg("--")
        .arg(program)
        .args(args);
    command
}

#[cfg(unix)]
fn is_root() -> bool {
    // SAFETY: geteuid has no preconditions and does not dereference pointers.
    unsafe { libc::geteuid() == 0 }
}

#[cfg(not(unix))]
fn is_root() -> bool {
    false
}

pub fn run_command(mut command: Command, input: Option<&[u8]>) -> Result<Output> {
    if input.is_some() {
        command.stdin(Stdio::piped());
    }
    command.stdout(Stdio::piped()).stderr(Stdio::piped());
    let display = command_display(&command);
    let mut child = command
        .spawn()
        .with_context(|| format!("failed to execute {display:?}"))?;
    if let Some(input) = input {
        child
            .stdin
            .take()
            .context("failed to open command stdin")?
            .write_all(input)
            .with_context(|| format!("failed to write to {display:?}"))?;
    }
    child
        .wait_with_output()
        .with_context(|| format!("failed to wait for {display:?}"))
}

pub fn ensure_success(output: Output, command: &str) -> Result<Output> {
    if output.status.success() {
        return Ok(output);
    }
    let combined = combined_output(&output);
    bail!(
        "failed to execute {command:?}: {}\n\n{}",
        output.status,
        String::from_utf8_lossy(&combined)
    )
}

pub fn combined_output(output: &Output) -> Vec<u8> {
    let mut combined = output.stdout.clone();
    combined.extend_from_slice(&output.stderr);
    combined
}

fn command_display(command: &Command) -> String {
    let mut value = command.get_program().to_string_lossy().into_owned();
    for arg in command.get_args() {
        value.push(' ');
        value.push_str(&arg.to_string_lossy());
    }
    value
}
