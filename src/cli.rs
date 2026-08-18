use anyhow::{Result, bail};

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
    ShortHelp,
    FullHelp,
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
        if arg == "-" || !arg.starts_with('-') {
            options.hosts.extend_from_slice(&args[i..]);
            break;
        }

        let raw = arg
            .strip_prefix("--")
            .or_else(|| arg.strip_prefix('-'))
            .expect("flag prefix checked");
        if raw.is_empty() {
            options.hosts.extend_from_slice(&args[i..]);
            break;
        }
        let (name, inline_value) = match raw.split_once('=') {
            Some((name, value)) => (name, Some(value)),
            None => (raw, None),
        };

        macro_rules! bool_flag {
            ($field:ident) => {{
                options.$field = match inline_value {
                    Some(value) => parse_bool(value)?,
                    None => true,
                };
            }};
        }

        macro_rules! string_flag {
            ($field:ident) => {{
                let value = match inline_value {
                    Some(value) => value.to_owned(),
                    None => {
                        i += 1;
                        if i >= args.len() {
                            bail!("flag needs an argument: --{name}");
                        }
                        args[i].clone()
                    }
                };
                options.$field = (!value.is_empty()).then_some(value);
            }};
        }

        match name {
            "install" => bool_flag!(install),
            "uninstall" => bool_flag!(uninstall),
            "install-cn" => string_flag!(install_cn),
            "install-o" => string_flag!(install_o),
            "install-ou" => string_flag!(install_ou),
            "issue-cn" => string_flag!(issue_cn),
            "issue-o" => string_flag!(issue_o),
            "issue-ou" => string_flag!(issue_ou),
            "pkcs12" => bool_flag!(pkcs12),
            "ecdsa" => bool_flag!(ecdsa),
            "client" => bool_flag!(client),
            "life-cycle" => {
                let value = match inline_value {
                    Some(value) => value,
                    None => {
                        i += 1;
                        if i >= args.len() {
                            bail!("flag needs an argument: --{name}");
                        }
                        &args[i]
                    }
                };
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
            "caroot" | "CAROOT" => bool_flag!(caroot),
            "version" => bool_flag!(version),
            "csr" => string_flag!(csr),
            "cert-file" => string_flag!(cert_file),
            "key-file" => string_flag!(key_file),
            "p12-file" => string_flag!(p12_file),
            "help" => {
                let enabled = match inline_value {
                    Some(value) => parse_bool(value)?,
                    None => true,
                };
                if enabled {
                    return Ok(ParseOutcome::FullHelp);
                }
            }
            "h" => return Ok(ParseOutcome::ShortHelp),
            _ => bail!("flag provided but not defined: --{name}"),
        }
        i += 1;
    }

    Ok(ParseOutcome::Run(Box::new(options)))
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
    fn accepts_go_style_single_dash_flags() {
        let parsed = parse(&strings(&[
            "-install",
            "-ecdsa=false",
            "-cert-file",
            "out.pem",
            "example.test",
            "-client",
        ]))
        .unwrap();
        let ParseOutcome::Run(options) = parsed else {
            panic!("expected run outcome");
        };
        assert!(options.install);
        assert!(!options.ecdsa);
        assert_eq!(options.cert_file.as_deref(), Some("out.pem"));
        assert_eq!(options.hosts, strings(&["example.test", "-client"]));
    }

    #[test]
    fn accepts_double_dash_flags() {
        let ParseOutcome::Run(options) = parse(&strings(&[
            "--install",
            "--install-cn",
            "Local Root CA",
            "--install-o=Example Org",
            "--install-ou",
            "Development",
            "--issue-cn",
            "example.test",
            "--issue-o=Example Service",
            "--issue-ou",
            "Web",
            "--pkcs12",
            "localhost",
        ]))
        .unwrap() else {
            panic!("expected run outcome");
        };
        assert!(options.install);
        assert_eq!(options.install_cn.as_deref(), Some("Local Root CA"));
        assert_eq!(options.install_o.as_deref(), Some("Example Org"));
        assert_eq!(options.install_ou.as_deref(), Some("Development"));
        assert_eq!(options.issue_cn.as_deref(), Some("example.test"));
        assert_eq!(options.issue_o.as_deref(), Some("Example Service"));
        assert_eq!(options.issue_ou.as_deref(), Some("Web"));
        assert!(options.pkcs12);
        assert_eq!(options.hosts, strings(&["localhost"]));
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
    fn help_can_be_explicitly_disabled() {
        let ParseOutcome::Run(options) = parse(&strings(&["--help=false", "localhost"])).unwrap()
        else {
            panic!("expected run outcome");
        };
        assert_eq!(options.hosts, strings(&["localhost"]));
    }

    #[test]
    fn accepts_life_cycle_in_seconds() {
        let ParseOutcome::Run(options) =
            parse(&strings(&["--life-cycle=3600", "example.test"])).unwrap()
        else {
            panic!("expected run outcome");
        };
        assert_eq!(options.life_cycle, Some(3600));
        assert_eq!(options.hosts, strings(&["example.test"]));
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
