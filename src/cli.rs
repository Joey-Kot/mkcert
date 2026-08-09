use anyhow::{Result, bail};

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Options {
    pub install: bool,
    pub uninstall: bool,
    pub pkcs12: bool,
    pub ecdsa: bool,
    pub client: bool,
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
    Run(Options),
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
                            bail!("flag needs an argument: -{name}");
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
            "pkcs12" => bool_flag!(pkcs12),
            "ecdsa" => bool_flag!(ecdsa),
            "client" => bool_flag!(client),
            "CAROOT" => bool_flag!(caroot),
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
            _ => bail!("flag provided but not defined: -{name}"),
        }
        i += 1;
    }

    Ok(ParseOutcome::Run(options))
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
        let ParseOutcome::Run(options) = parse(&strings(&["--pkcs12", "localhost"])).unwrap()
        else {
            panic!("expected run outcome");
        };
        assert!(options.pkcs12);
        assert_eq!(options.hosts, strings(&["localhost"]));
    }

    #[test]
    fn empty_string_flags_keep_the_go_defaults() {
        let ParseOutcome::Run(options) =
            parse(&strings(&["-csr=", "-cert-file=", "localhost"])).unwrap()
        else {
            panic!("expected run outcome");
        };
        assert!(options.csr.is_none());
        assert!(options.cert_file.is_none());
        assert_eq!(options.hosts, strings(&["localhost"]));
    }

    #[test]
    fn help_can_be_explicitly_disabled() {
        let ParseOutcome::Run(options) = parse(&strings(&["-help=false", "localhost"])).unwrap()
        else {
            panic!("expected run outcome");
        };
        assert_eq!(options.hosts, strings(&["localhost"]));
    }
}
