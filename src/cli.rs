use std::ffi::{OsStr, OsString};

use anyhow::{Result, bail};
use clap::ValueEnum;
use clap_complete::engine::ValueCompleter;
use clap_complete::{CompletionCandidate, PathCompleter, Shell};

pub const MAX_LIFE_CYCLE_SECONDS: i64 = 30 * 365 * 24 * 60 * 60;

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Options {
    pub install: bool,
    pub uninstall: bool,
    pub install_cn: Option<String>,
    pub install_o: Option<String>,
    pub install_ou: Option<String>,
    pub issue_cn: Option<String>,
    pub issue_o: Option<String>,
    pub issue_ou: Option<String>,
    pub pkcs12: bool,
    pub ecdsa: bool,
    pub client: bool,
    pub life_cycle: Option<i64>,
    pub caroot: bool,
    pub csr: Option<String>,
    pub cert_file: Option<String>,
    pub key_file: Option<String>,
    pub p12_file: Option<String>,
    pub version: bool,
    pub hosts: Vec<String>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ParseOutcome {
    Run(Box<Options>),
    FullHelp,
    Completion(Shell),
}

#[derive(Clone, Copy, ValueEnum)]
enum Flag {
    Install,
    Uninstall,
    InstallCn,
    InstallO,
    InstallOu,
    IssueCn,
    IssueO,
    IssueOu,
    Pkcs12,
    Ecdsa,
    Client,
    LifeCycle,
    #[value(alias = "CAROOT")]
    Caroot,
    Csr,
    CertFile,
    KeyFile,
    P12File,
    Version,
    Help,
    Completion,
}

#[derive(Clone, Copy)]
enum FlagValue {
    Boolean,
    Text,
    InputFile,
    OutputFile,
    Seconds,
    Shell,
}

impl Flag {
    fn allowed_with_csr(self) -> bool {
        matches!(self, Self::CertFile | Self::LifeCycle)
    }

    fn value(self) -> FlagValue {
        match self {
            Self::Install
            | Self::Uninstall
            | Self::Pkcs12
            | Self::Ecdsa
            | Self::Client
            | Self::Caroot
            | Self::Version
            | Self::Help => FlagValue::Boolean,
            Self::InstallCn
            | Self::InstallO
            | Self::InstallOu
            | Self::IssueCn
            | Self::IssueO
            | Self::IssueOu => FlagValue::Text,
            Self::Csr => FlagValue::InputFile,
            Self::CertFile | Self::KeyFile | Self::P12File => FlagValue::OutputFile,
            Self::LifeCycle => FlagValue::Seconds,
            Self::Completion => FlagValue::Shell,
        }
    }
}

impl FlagValue {
    fn takes_separate_value(self) -> bool {
        !matches!(self, Self::Boolean)
    }

    fn complete(self, current: &str) -> Vec<CompletionCandidate> {
        match self {
            Self::Boolean => matching_values(current, ["true", "false"]),
            Self::InputFile => PathCompleter::file().complete(OsStr::new(current)),
            Self::OutputFile => PathCompleter::any().complete(OsStr::new(current)),
            Self::Seconds => matching_values(current, ["3600", "86400", "31536000"]),
            Self::Shell => matching_values(
                current,
                Shell::value_variants().iter().map(Shell::to_string),
            ),
            Self::Text => Vec::new(),
        }
    }
}

fn flag_parts(arg: &str) -> Option<(&str, Option<&str>)> {
    let raw = arg.strip_prefix("--")?;
    if raw.is_empty() {
        return None;
    }
    Some(match raw.split_once('=') {
        Some((name, value)) => (name, Some(value)),
        None => (raw, None),
    })
}

pub fn parse(args: &[String]) -> Result<ParseOutcome> {
    let mut options = Options::default();
    let mut i = 0;

    while i < args.len() {
        let arg = &args[i];
        if arg == "--" {
            options.hosts.extend_from_slice(&args[i + 1..]);
            break;
        }
        let Some((name, inline_value)) = flag_parts(arg) else {
            options.hosts.extend_from_slice(&args[i..]);
            break;
        };
        let Ok(flag) = Flag::from_str(name, false) else {
            bail!("flag provided but not defined: --{name}");
        };

        macro_rules! bool_flag {
            ($field:ident) => {{
                options.$field = match inline_value {
                    Some(value) => parse_bool(value)?,
                    None => true,
                };
            }};
        }

        macro_rules! value {
            () => {{
                match inline_value {
                    Some(value) => value,
                    None => {
                        i += 1;
                        if i >= args.len() {
                            bail!("flag needs an argument: --{name}");
                        }
                        args[i].as_str()
                    }
                }
            }};
        }

        macro_rules! string_flag {
            ($field:ident) => {{
                let value = value!();
                options.$field = (!value.is_empty()).then(|| value.to_owned());
            }};
        }

        match flag {
            Flag::Install => bool_flag!(install),
            Flag::Uninstall => bool_flag!(uninstall),
            Flag::InstallCn => string_flag!(install_cn),
            Flag::InstallO => string_flag!(install_o),
            Flag::InstallOu => string_flag!(install_ou),
            Flag::IssueCn => string_flag!(issue_cn),
            Flag::IssueO => string_flag!(issue_o),
            Flag::IssueOu => string_flag!(issue_ou),
            Flag::Pkcs12 => bool_flag!(pkcs12),
            Flag::Ecdsa => bool_flag!(ecdsa),
            Flag::Client => bool_flag!(client),
            Flag::LifeCycle => {
                let value = value!();
                let Ok(seconds) = value.parse::<i64>() else {
                    bail!(
                        "invalid value {value:?} for --life-cycle: expected an integer number of seconds"
                    );
                };
                if seconds <= 0 {
                    bail!("--life-cycle must be greater than zero seconds");
                }
                if seconds > MAX_LIFE_CYCLE_SECONDS {
                    bail!(
                        "--life-cycle must be less than or equal to {MAX_LIFE_CYCLE_SECONDS} seconds (30 years)"
                    );
                }
                options.life_cycle = Some(seconds);
            }
            Flag::Caroot => bool_flag!(caroot),
            Flag::Version => bool_flag!(version),
            Flag::Csr => string_flag!(csr),
            Flag::CertFile => string_flag!(cert_file),
            Flag::KeyFile => string_flag!(key_file),
            Flag::P12File => string_flag!(p12_file),
            Flag::Help => {
                let enabled = match inline_value {
                    Some(value) => parse_bool(value)?,
                    None => true,
                };
                if enabled {
                    return Ok(ParseOutcome::FullHelp);
                }
            }
            Flag::Completion => {
                let value = value!();
                let Ok(shell) = value.parse() else {
                    let supported = Shell::value_variants()
                        .iter()
                        .map(Shell::to_string)
                        .collect::<Vec<_>>()
                        .join(", ");
                    bail!("invalid shell {value:?} for --completion; expected {supported}");
                };
                if i + 1 != args.len() {
                    bail!("unexpected argument after --completion {shell}");
                }
                return Ok(ParseOutcome::Completion(shell));
            }
        }
        i += 1;
    }

    Ok(ParseOutcome::Run(Box::new(options)))
}

pub fn completion_candidates(words: &[OsString]) -> Vec<CompletionCandidate> {
    let Some((current, previous)) = words.get(1..).and_then(|args| args.split_last()) else {
        return Vec::new();
    };
    let current = current.to_string_lossy();
    let hosts = || matching_values(&current, ["localhost", "127.0.0.1", "::1"]);
    let mut previous = previous.iter();
    let mut has_csr = false;
    while let Some(word) = previous.next() {
        let word = word.to_string_lossy();
        let Some((name, inline)) = flag_parts(&word) else {
            return if has_csr { Vec::new() } else { hosts() };
        };
        let Ok(flag) = Flag::from_str(name, false) else {
            return Vec::new();
        };
        let mut value = inline.map(OsStr::new);
        if inline.is_none() && flag.value().takes_separate_value() {
            let Some(separate_value) = previous.next() else {
                return if !has_csr || flag.allowed_with_csr() {
                    flag.value().complete(&current)
                } else {
                    Vec::new()
                };
            };
            value = Some(separate_value);
        }
        match flag {
            Flag::Csr => has_csr = value.is_some_and(|value| !value.is_empty()),
            Flag::Completion => return Vec::new(),
            _ => {}
        }
    }

    let allowed = |flag: &Flag| !has_csr || flag.allowed_with_csr();
    if let Some((name, Some(value))) = flag_parts(&current) {
        let prefix = &current[..current.len() - value.len()];
        return Flag::from_str(name, false)
            .ok()
            .filter(allowed)
            .map(|flag| {
                flag.value()
                    .complete(value)
                    .into_iter()
                    .map(|candidate| candidate.add_prefix(prefix))
                    .collect()
            })
            .unwrap_or_default();
    }

    let mut candidates = if has_csr { Vec::new() } else { hosts() };
    for flag in Flag::value_variants().iter().copied().filter(allowed) {
        let value = flag.to_possible_value().expect("each flag has a name");
        let names = value.get_name_and_aliases().map(|name| format!("--{name}"));
        candidates.extend(matching_values(&current, names));
    }
    candidates
}

fn matching_values(
    current: &str,
    values: impl IntoIterator<Item = impl AsRef<str> + Into<OsString>>,
) -> Vec<CompletionCandidate> {
    values
        .into_iter()
        .filter(|value| value.as_ref().starts_with(current))
        .map(CompletionCandidate::new)
        .collect()
}

fn parse_bool(value: &str) -> Result<bool> {
    match value {
        "1" | "t" | "T" | "true" | "TRUE" | "True" => Ok(true),
        "0" | "f" | "F" | "false" | "FALSE" | "False" => Ok(false),
        _ => bail!("invalid value {value:?} for boolean flag"),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn strings(values: &[&str]) -> Vec<String> {
        values.iter().map(|value| (*value).to_owned()).collect()
    }

    #[test]
    fn accepts_canonical_caroot_flag() {
        let ParseOutcome::Run(options) = parse(&strings(&["--caroot"])).unwrap() else {
            panic!("expected run outcome");
        };
        assert!(options.caroot);
    }

    #[test]
    fn empty_string_flags_are_unset() {
        let ParseOutcome::Run(options) = parse(&strings(&[
            "--csr=",
            "--cert-file=",
            "--install-cn=",
            "--issue-ou=",
            "localhost",
        ]))
        .unwrap() else {
            panic!("expected run outcome");
        };
        assert!(options.csr.is_none());
        assert!(options.cert_file.is_none());
        assert!(options.install_cn.is_none());
        assert!(options.issue_ou.is_none());
        assert_eq!(options.hosts, strings(&["localhost"]));
    }

    #[test]
    fn rejects_invalid_life_cycle_values() {
        for value in [
            "0".to_owned(),
            "-1".to_owned(),
            "not-a-number".to_owned(),
            (MAX_LIFE_CYCLE_SECONDS + 1).to_string(),
        ] {
            assert!(parse(&["--life-cycle".to_owned(), value, "example.test".to_owned()]).is_err());
        }
    }
}
