use crate::cert::Ca;
#[cfg(target_os = "linux")]
use crate::util::binary_exists;
#[cfg(any(target_os = "linux", target_os = "macos"))]
use crate::util::binary_path;
#[cfg(not(target_os = "windows"))]
use crate::util::{combined_output, command_with_sudo};
use crate::util::{ensure_success, path_exists, run_command};
use anyhow::Result;
use std::ffi::OsString;
use std::path::PathBuf;
use std::process::Command;

pub struct NssStore {
    has_nss: bool,
    certutil_path: Option<PathBuf>,
    install_help: String,
    browsers: &'static str,
    firefox_profiles: Vec<String>,
    nss_dbs: Vec<PathBuf>,
}

impl NssStore {
    pub fn detect() -> Self {
        let home = std::env::var_os("HOME").unwrap_or_default();
        let home = PathBuf::from(home);
        let nss_dbs = vec![
            home.join(".pki/nssdb"),
            home.join("snap/chromium/current/.pki/nssdb"),
            PathBuf::from("/etc/pki/nssdb"),
        ];
        let firefox_paths = [
            "/usr/bin/firefox",
            "/usr/bin/firefox-nightly",
            "/usr/bin/firefox-developer-edition",
            "/snap/firefox",
            "/Applications/Firefox.app",
            "/Applications/FirefoxDeveloperEdition.app",
            "/Applications/Firefox Developer Edition.app",
            "/Applications/Firefox Nightly.app",
            "C:\\Program Files\\Mozilla Firefox",
        ];
        let has_nss = nss_dbs.iter().any(path_exists) || firefox_paths.iter().any(path_exists);

        #[cfg(target_os = "linux")]
        let (install_help, browsers, firefox_profiles, certutil_path) = {
            let install_help = if binary_exists("apt") {
                "apt install libnss3-tools"
            } else if binary_exists("yum") {
                "yum install nss-tools"
            } else if binary_exists("zypper") {
                "zypper install mozilla-nss-tools"
            } else {
                ""
            };
            (
                install_help.to_owned(),
                "Firefox and/or Chrome/Chromium",
                vec![
                    format!("{}/.mozilla/firefox/*", home.display()),
                    format!("{}/snap/firefox/common/.mozilla/firefox/*", home.display()),
                ],
                binary_path("certutil"),
            )
        };

        #[cfg(target_os = "macos")]
        let (install_help, browsers, firefox_profiles, certutil_path) = {
            let certutil = binary_path("certutil")
                .or_else(|| {
                    let path = PathBuf::from("/usr/local/opt/nss/bin/certutil");
                    path_exists(&path).then_some(path)
                })
                .or_else(|| {
                    let output = Command::new("brew")
                        .args(["--prefix", "nss"])
                        .output()
                        .ok()?;
                    if !output.status.success() {
                        return None;
                    }
                    let path = PathBuf::from(String::from_utf8_lossy(&output.stdout).trim())
                        .join("bin/certutil");
                    path_exists(&path).then_some(path)
                });
            (
                "brew install nss".to_owned(),
                "Firefox",
                vec![format!(
                    "{}/Library/Application Support/Firefox/Profiles/*",
                    home.display()
                )],
                certutil,
            )
        };

        #[cfg(target_os = "windows")]
        let (install_help, browsers, firefox_profiles, certutil_path) = {
            let profile = std::env::var("USERPROFILE").unwrap_or_default();
            (
                String::new(),
                "Firefox",
                vec![format!(
                    "{}\\AppData\\Roaming\\Mozilla\\Firefox\\Profiles",
                    profile
                )],
                None,
            )
        };

        #[cfg(not(any(target_os = "linux", target_os = "macos", target_os = "windows")))]
        let (install_help, browsers, firefox_profiles, certutil_path) =
            (String::new(), "Firefox", Vec::new(), None);

        Self {
            has_nss,
            certutil_path,
            install_help,
            browsers,
            firefox_profiles,
            nss_dbs,
        }
    }

    pub fn has_nss(&self) -> bool {
        self.has_nss
    }

    pub fn has_certutil(&self) -> bool {
        self.certutil_path.is_some()
    }

    pub fn install_help(&self) -> &str {
        &self.install_help
    }

    pub fn browsers(&self) -> &str {
        self.browsers
    }

    pub fn check(&self, ca: &Ca) -> Result<bool> {
        let Some(_) = self.certutil_path else {
            return Ok(false);
        };
        let profiles = self.profiles();
        if profiles.is_empty() {
            return Ok(false);
        }
        for profile in profiles {
            let args = vec![
                OsString::from("-V"),
                OsString::from("-d"),
                OsString::from(profile),
                OsString::from("-u"),
                OsString::from("L"),
                OsString::from("-n"),
                OsString::from(ca.unique_name()),
            ];
            if !self.exec(&args)?.status.success() {
                return Ok(false);
            }
        }
        Ok(true)
    }

    pub fn install(&self, ca: &Ca) -> Result<bool> {
        let profiles = self.profiles();
        if profiles.is_empty() {
            eprintln!("ERROR: no {} security databases found", self.browsers);
            return Ok(false);
        }
        for profile in profiles {
            let args = vec![
                OsString::from("-A"),
                OsString::from("-d"),
                OsString::from(&profile),
                OsString::from("-t"),
                OsString::from("C,,"),
                OsString::from("-n"),
                OsString::from(ca.unique_name()),
                OsString::from("-i"),
                ca.cert_path().into_os_string(),
            ];
            let output = self.exec(&args)?;
            ensure_success(output, &format!("certutil -A -d {profile}"))?;
        }
        if !self.check(ca)? {
            eprintln!(
                "Installing in {} failed. Please report the issue with details about your environment at https://github.com/FiloSottile/mkcert/issues/new 👎",
                self.browsers
            );
            eprintln!(
                "Note that if you never started {}, you need to do that at least once.",
                self.browsers
            );
            return Ok(false);
        }
        Ok(true)
    }

    pub fn uninstall(&self, ca: &Ca) -> Result<()> {
        for profile in self.profiles() {
            let verify = vec![
                OsString::from("-V"),
                OsString::from("-d"),
                OsString::from(&profile),
                OsString::from("-u"),
                OsString::from("L"),
                OsString::from("-n"),
                OsString::from(ca.unique_name()),
            ];
            if !self.exec(&verify)?.status.success() {
                continue;
            }
            let delete = vec![
                OsString::from("-D"),
                OsString::from("-d"),
                OsString::from(&profile),
                OsString::from("-n"),
                OsString::from(ca.unique_name()),
            ];
            let output = self.exec(&delete)?;
            ensure_success(output, &format!("certutil -D -d {profile}"))?;
        }
        Ok(())
    }

    fn exec(&self, args: &[OsString]) -> Result<std::process::Output> {
        let certutil = self.certutil_path.as_ref().expect("checked certutil path");
        let mut command = Command::new(certutil);
        command.args(args);
        let output = run_command(command, None)?;

        #[cfg(not(target_os = "windows"))]
        if !output.status.success()
            && combined_output(&output)
                .windows("SEC_ERROR_READ_ONLY".len())
                .any(|window| window == b"SEC_ERROR_READ_ONLY")
        {
            return run_command(command_with_sudo(certutil, args), None);
        }
        Ok(output)
    }

    fn profiles(&self) -> Vec<String> {
        let mut paths = self.nss_dbs.clone();
        for pattern in &self.firefox_profiles {
            if let Ok(matches) = glob::glob(pattern) {
                paths.extend(matches.flatten());
            }
        }
        let mut profiles = Vec::new();
        for path in paths {
            if !path.is_dir() {
                continue;
            }
            if path_exists(path.join("cert9.db")) {
                profiles.push(format!("sql:{}", path.display()));
            } else if path_exists(path.join("cert8.db")) {
                profiles.push(format!("dbm:{}", path.display()));
            }
        }
        profiles
    }
}
