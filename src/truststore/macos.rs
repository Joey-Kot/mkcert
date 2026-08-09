use crate::cert::Ca;
use crate::util::{command_with_sudo, ensure_success, run_command, write_file};
use anyhow::{Context, Result, bail};
use plist::{Dictionary, Integer, Value};
use std::ffi::OsString;
use x509_cert::der::Encode;

pub fn install(ca: &Ca) -> Result<bool> {
    let output = run_command(
        command_with_sudo(
            "security",
            [
                OsString::from("add-trusted-cert"),
                OsString::from("-d"),
                OsString::from("-k"),
                OsString::from("/Library/Keychains/System.keychain"),
                ca.cert_path().into_os_string(),
            ],
        ),
        None,
    )?;
    ensure_success(output, "security add-trusted-cert")?;

    let plist_file = tempfile::Builder::new()
        .prefix("trust-settings")
        .tempfile()
        .context("failed to create temp file")?;
    let plist_path = plist_file.path();

    let output = run_command(
        command_with_sudo(
            "security",
            [
                OsString::from("trust-settings-export"),
                OsString::from("-d"),
                plist_path.as_os_str().to_os_string(),
            ],
        ),
        None,
    )?;
    ensure_success(output, "security trust-settings-export")?;

    let mut root = Value::from_file(plist_path).context("failed to parse trust settings")?;
    let root_dict = root
        .as_dictionary_mut()
        .context("failed to parse trust settings")?;
    let version = root_dict
        .get("trustVersion")
        .and_then(Value::as_unsigned_integer)
        .unwrap_or_default();
    if version != 1 {
        bail!("unsupported trust settings version: {version}");
    }

    let subject_der = ca
        .cert
        .tbs_certificate()
        .subject()
        .to_der()
        .context("failed to encode CA subject")?;
    let trust_list = root_dict
        .get_mut("trustList")
        .and_then(Value::as_dictionary_mut)
        .context("failed to parse trust settings")?;
    for entry in trust_list.values_mut() {
        let Some(entry) = entry.as_dictionary_mut() else {
            continue;
        };
        let matches = entry
            .get("issuerName")
            .and_then(Value::as_data)
            .is_some_and(|issuer| issuer == subject_der.as_slice());
        if matches {
            entry.insert("trustSettings".to_owned(), trust_settings());
            break;
        }
    }

    let mut serialized = Vec::new();
    plist::to_writer_xml(&mut serialized, &root).context("failed to serialize trust settings")?;
    write_file(plist_path, &serialized, 0o600).context("failed to write trust settings")?;

    let output = run_command(
        command_with_sudo(
            "security",
            [
                OsString::from("trust-settings-import"),
                OsString::from("-d"),
                plist_path.as_os_str().to_os_string(),
            ],
        ),
        None,
    )?;
    ensure_success(output, "security trust-settings-import")?;
    Ok(true)
}

pub fn uninstall(ca: &Ca) -> Result<bool> {
    let output = run_command(
        command_with_sudo(
            "security",
            [
                OsString::from("remove-trusted-cert"),
                OsString::from("-d"),
                ca.cert_path().into_os_string(),
            ],
        ),
        None,
    )?;
    ensure_success(output, "security remove-trusted-cert")?;
    Ok(true)
}

fn trust_settings() -> Value {
    Value::Array(vec![
        trust_setting(
            vec![0x2a, 0x86, 0x48, 0x86, 0xf7, 0x63, 0x64, 0x01, 0x03],
            "sslServer",
        ),
        trust_setting(
            vec![0x2a, 0x86, 0x48, 0x86, 0xf7, 0x63, 0x64, 0x01, 0x02],
            "basicX509",
        ),
    ])
}

fn trust_setting(policy: Vec<u8>, name: &str) -> Value {
    let mut value = Dictionary::new();
    value.insert("kSecTrustSettingsPolicy".to_owned(), Value::Data(policy));
    value.insert(
        "kSecTrustSettingsPolicyName".to_owned(),
        Value::String(name.to_owned()),
    );
    value.insert(
        "kSecTrustSettingsResult".to_owned(),
        Value::Integer(Integer::from(1)),
    );
    Value::Dictionary(value)
}
