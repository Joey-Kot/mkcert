use crate::cert::Ca;
#[cfg(not(target_os = "windows"))]
use crate::util::command_with_sudo;
use crate::util::{combined_output, ensure_success, path_exists, run_command};
use anyhow::Result;
use sha1::{Digest as Sha1Digest, Sha1};
use sha2::{Digest as Sha2Digest, Sha256};
use std::ffi::OsString;
use std::path::PathBuf;
use std::process::Command;

pub struct JavaStore {
    java_home: Option<PathBuf>,
    keytool_path: Option<PathBuf>,
    cacerts_path: Option<PathBuf>,
}

impl JavaStore {
    pub fn detect() -> Self {
        let java_home = std::env::var_os("JAVA_HOME")
            .filter(|value| !value.is_empty())
            .map(PathBuf::from);
        let mut keytool_path = None;
        let mut cacerts_path = None;
        if let Some(home) = &java_home {
            #[cfg(target_os = "windows")]
            let keytool = home.join("bin/keytool.exe");
            #[cfg(not(target_os = "windows"))]
            let keytool = home.join("bin/keytool");
            if path_exists(&keytool) {
                keytool_path = Some(keytool);
            }
            let modern = home.join("lib/security/cacerts");
            if path_exists(&modern) {
                cacerts_path = Some(modern);
            }
            let legacy = home.join("jre/lib/security/cacerts");
            if path_exists(&legacy) {
                cacerts_path = Some(legacy);
            }
        }
        Self {
            java_home,
            keytool_path,
            cacerts_path,
        }
    }

    pub fn has_java(&self) -> bool {
        self.java_home.is_some()
    }

    pub fn has_keytool(&self) -> bool {
        self.keytool_path.is_some()
    }

    pub fn check(&self, ca: &Ca) -> Result<bool> {
        if !self.has_keytool() {
            return Ok(false);
        }
        let args = vec![
            OsString::from("-list"),
            OsString::from("-keystore"),
            self.cacerts_path
                .clone()
                .unwrap_or_default()
                .into_os_string(),
            OsString::from("-storepass"),
            OsString::from("changeit"),
        ];
        let output = self.exec(&args)?;
        let output = ensure_success(output, "keytool -list")?;
        let text = String::from_utf8_lossy(&combined_output(&output)).replace(':', "");
        let sha1_digest = Sha1::digest(&ca.cert_der);
        let sha256_digest = Sha256::digest(&ca.cert_der);
        let sha1 = hex_upper(sha1_digest.as_ref());
        let sha256 = hex_upper(sha256_digest.as_ref());
        Ok(text.contains(&sha1) || text.contains(&sha256))
    }

    pub fn install(&self, ca: &Ca) -> Result<()> {
        let args = vec![
            OsString::from("-importcert"),
            OsString::from("-noprompt"),
            OsString::from("-keystore"),
            self.cacerts_path
                .clone()
                .unwrap_or_default()
                .into_os_string(),
            OsString::from("-storepass"),
            OsString::from("changeit"),
            OsString::from("-file"),
            ca.cert_path().into_os_string(),
            OsString::from("-alias"),
            OsString::from(ca.unique_name()),
        ];
        let output = self.exec(&args)?;
        ensure_success(output, "keytool -importcert")?;
        Ok(())
    }

    pub fn uninstall(&self, ca: &Ca) -> Result<()> {
        let args = vec![
            OsString::from("-delete"),
            OsString::from("-alias"),
            OsString::from(ca.unique_name()),
            OsString::from("-keystore"),
            self.cacerts_path
                .clone()
                .unwrap_or_default()
                .into_os_string(),
            OsString::from("-storepass"),
            OsString::from("changeit"),
        ];
        let output = self.exec(&args)?;
        if combined_output(&output)
            .windows("does not exist".len())
            .any(|window| window == b"does not exist")
        {
            return Ok(());
        }
        ensure_success(output, "keytool -delete")?;
        Ok(())
    }

    fn exec(&self, args: &[OsString]) -> Result<std::process::Output> {
        let keytool = self.keytool_path.as_ref().expect("checked keytool path");
        let mut command = Command::new(keytool);
        command.args(args);
        let output = run_command(command, None)?;

        #[cfg(not(target_os = "windows"))]
        if !output.status.success()
            && combined_output(&output)
                .windows("java.io.FileNotFoundException".len())
                .any(|window| window == b"java.io.FileNotFoundException")
        {
            let mut command = command_with_sudo(keytool, args);
            if let Some(java_home) = &self.java_home {
                command.env("JAVA_HOME", java_home);
            }
            return run_command(command, None);
        }
        Ok(output)
    }
}

fn hex_upper(bytes: &[u8]) -> String {
    let mut output = String::with_capacity(bytes.len() * 2);
    for byte in bytes {
        use std::fmt::Write as _;
        let _ = write!(output, "{byte:02X}");
    }
    output
}
