mod java;
mod nss;

#[cfg(target_os = "linux")]
mod linux;
#[cfg(target_os = "macos")]
mod macos;
#[cfg(target_os = "windows")]
mod windows;

use crate::cert::Ca;
use anyhow::Result;

use self::java::JavaStore;
use self::nss::NssStore;

pub fn store_enabled(name: &str) -> bool {
    let Ok(stores) = std::env::var("TRUST_STORES") else {
        return true;
    };
    if stores.is_empty() {
        return true;
    }
    stores.split(',').any(|store| store == name)
}

pub fn warn_if_untrusted(ca: &Ca) -> Result<()> {
    let nss = NssStore::detect();
    let java = JavaStore::detect();
    let mut warning = false;

    if store_enabled("system") && !check_platform(ca) {
        warning = true;
        eprintln!("Note: the local CA is not installed in the system trust store.");
    }
    if store_enabled("nss") && nss.has_nss() && !nss.install_help().is_empty() && !nss.check(ca)? {
        warning = true;
        eprintln!(
            "Note: the local CA is not installed in the {} trust store.",
            nss.browsers()
        );
    }
    if store_enabled("java") && java.has_java() && !java.check(ca)? {
        warning = true;
        eprintln!("Note: the local CA is not installed in the Java trust store.");
    }
    if warning {
        eprintln!("Run \"mkcert --install\" for certificates to be trusted automatically ⚠️");
    }
    Ok(())
}

pub fn install(ca: &Ca) -> Result<()> {
    let nss = NssStore::detect();
    let java = JavaStore::detect();

    if store_enabled("system") {
        if check_platform(ca) {
            eprintln!("The local CA is already installed in the system trust store! 👍");
        } else if install_platform(ca)? {
            eprintln!("The local CA is now installed in the system trust store! ⚡️");
        }
    }

    if store_enabled("nss") && nss.has_nss() {
        if nss.check(ca)? {
            eprintln!(
                "The local CA is already installed in the {} trust store! 👍",
                nss.browsers()
            );
        } else if nss.has_certutil() && nss.install(ca)? {
            eprintln!(
                "The local CA is now installed in the {} trust store (requires browser restart)! 🦊",
                nss.browsers()
            );
        } else if nss.install_help().is_empty() {
            eprintln!(
                "Note: {} support is not available on your platform. ℹ️",
                nss.browsers()
            );
        } else if !nss.has_certutil() {
            eprintln!(
                "Warning: \"certutil\" is not available, so the CA can't be automatically installed in {}! ⚠️",
                nss.browsers()
            );
            eprintln!(
                "Install \"certutil\" with \"{}\" and re-run \"mkcert --install\" 👈",
                nss.install_help()
            );
        }
    }

    if store_enabled("java") && java.has_java() {
        if java.check(ca)? {
            eprintln!("The local CA is already installed in Java's trust store! 👍");
        } else if java.has_keytool() {
            java.install(ca)?;
            eprintln!("The local CA is now installed in Java's trust store! ☕️");
        } else {
            eprintln!(
                "Warning: \"keytool\" is not available, so the CA can't be automatically installed in Java's trust store! ⚠️"
            );
        }
    }
    eprintln!();
    Ok(())
}

pub fn uninstall(ca: &Ca) -> Result<()> {
    let nss = NssStore::detect();
    let java = JavaStore::detect();

    if store_enabled("nss") && nss.has_nss() {
        if nss.has_certutil() {
            nss.uninstall(ca)?;
        } else if !nss.install_help().is_empty() {
            eprintln!();
            eprintln!(
                "Warning: \"certutil\" is not available, so the CA can't be automatically uninstalled from {} (if it was ever installed)! ⚠️",
                nss.browsers()
            );
            eprintln!(
                "You can install \"certutil\" with \"{}\" and re-run \"mkcert --uninstall\" 👈",
                nss.install_help()
            );
            eprintln!();
        }
    }

    if store_enabled("java") && java.has_java() {
        if java.has_keytool() {
            java.uninstall(ca)?;
        } else {
            eprintln!();
            eprintln!(
                "Warning: \"keytool\" is not available, so the CA can't be automatically uninstalled from Java's trust store (if it was ever installed)! ⚠️"
            );
            eprintln!();
        }
    }

    if store_enabled("system") && uninstall_platform(ca)? {
        eprintln!("The local CA is now uninstalled from the system trust store(s)! 👋");
        eprintln!();
    } else if store_enabled("nss") && nss.has_certutil() {
        eprintln!(
            "The local CA is now uninstalled from the {} trust store(s)! 👋",
            nss.browsers()
        );
        eprintln!();
    }
    Ok(())
}

fn check_platform(ca: &Ca) -> bool {
    rustls_native_certs::load_native_certs()
        .certs
        .iter()
        .any(|certificate| certificate.as_ref() == ca.cert_der.as_slice())
}

#[cfg(target_os = "linux")]
fn install_platform(ca: &Ca) -> Result<bool> {
    linux::install(ca)
}

#[cfg(target_os = "macos")]
fn install_platform(ca: &Ca) -> Result<bool> {
    macos::install(ca)
}

#[cfg(target_os = "windows")]
fn install_platform(ca: &Ca) -> Result<bool> {
    windows::install(ca)
}

#[cfg(not(any(target_os = "linux", target_os = "macos", target_os = "windows")))]
fn install_platform(ca: &Ca) -> Result<bool> {
    eprintln!("Installing to the system store is not yet supported on this platform 😣.");
    eprintln!(
        "You can manually install the root certificate at {:?}.",
        ca.cert_path()
    );
    Ok(false)
}

#[cfg(target_os = "linux")]
fn uninstall_platform(ca: &Ca) -> Result<bool> {
    linux::uninstall(ca)
}

#[cfg(target_os = "macos")]
fn uninstall_platform(ca: &Ca) -> Result<bool> {
    macos::uninstall(ca)
}

#[cfg(target_os = "windows")]
fn uninstall_platform(ca: &Ca) -> Result<bool> {
    windows::uninstall(ca)
}

#[cfg(not(any(target_os = "linux", target_os = "macos", target_os = "windows")))]
fn uninstall_platform(_ca: &Ca) -> Result<bool> {
    Ok(false)
}
