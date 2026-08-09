use crate::cert::Ca;
use crate::util::{command_with_sudo, ensure_success, path_exists, run_command};
use anyhow::{Context, Result};
use std::ffi::OsString;
use std::fs;
use std::path::PathBuf;

struct LinuxTrust {
    filename_template: &'static str,
    update_command: &'static [&'static str],
}

impl LinuxTrust {
    fn detect() -> Option<Self> {
        if path_exists("/etc/pki/ca-trust/source/anchors/") {
            Some(Self {
                filename_template: "/etc/pki/ca-trust/source/anchors/{}.pem",
                update_command: &["update-ca-trust", "extract"],
            })
        } else if path_exists("/usr/local/share/ca-certificates/") {
            Some(Self {
                filename_template: "/usr/local/share/ca-certificates/{}.crt",
                update_command: &["update-ca-certificates"],
            })
        } else if path_exists("/etc/ca-certificates/trust-source/anchors/") {
            Some(Self {
                filename_template: "/etc/ca-certificates/trust-source/anchors/{}.crt",
                update_command: &["trust", "extract-compat"],
            })
        } else if path_exists("/usr/share/pki/trust/anchors") {
            Some(Self {
                filename_template: "/usr/share/pki/trust/anchors/{}.pem",
                update_command: &["update-ca-certificates"],
            })
        } else {
            None
        }
    }

    fn filename(&self, ca: &Ca) -> PathBuf {
        PathBuf::from(
            self.filename_template
                .replace("{}", &ca.unique_name().replace(' ', "_")),
        )
    }

    fn legacy_filename(&self) -> PathBuf {
        PathBuf::from(self.filename_template.replace("{}", "mkcert-rootCA"))
    }

    fn update(&self) -> Result<()> {
        let command = command_with_sudo(
            self.update_command[0],
            self.update_command[1..].iter().copied(),
        );
        let output = run_command(command, None)?;
        ensure_success(output, &self.update_command.join(" "))?;
        Ok(())
    }
}

pub fn install(ca: &Ca) -> Result<bool> {
    let Some(trust) = LinuxTrust::detect() else {
        eprintln!(
            "Installing to the system store is not yet supported on this Linux 😣 but Firefox and/or Chrome/Chromium will still work."
        );
        eprintln!(
            "You can also manually install the root certificate at {:?}.",
            ca.cert_path()
        );
        return Ok(false);
    };

    let cert = fs::read(ca.cert_path()).context("failed to read root certificate")?;
    let output = run_command(
        command_with_sudo("tee", [OsString::from(trust.filename(ca))]),
        Some(&cert),
    )?;
    ensure_success(output, "tee")?;
    trust.update()?;
    Ok(true)
}

pub fn uninstall(ca: &Ca) -> Result<bool> {
    let Some(trust) = LinuxTrust::detect() else {
        return Ok(false);
    };

    let filename = trust.filename(ca);
    let output = run_command(
        command_with_sudo("rm", [OsString::from("-f"), filename.into_os_string()]),
        None,
    )?;
    ensure_success(output, "rm")?;

    let legacy = trust.legacy_filename();
    if path_exists(&legacy) {
        let output = run_command(
            command_with_sudo("rm", [OsString::from("-f"), legacy.into_os_string()]),
            None,
        )?;
        ensure_success(output, "rm (legacy filename)")?;
    }
    trust.update()?;
    Ok(true)
}
