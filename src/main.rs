mod completion;

use anyhow::{Result, bail};
use mkcert::cert::{Ca, generate_certificate, generate_from_csr, normalize_hosts};
use mkcert::cli::{Options, ParseOutcome, completion_candidates};
use mkcert::truststore;
use std::path::PathBuf;

const SHORT_USAGE: &str = r#"Usage of mkcert:

	$ mkcert --install --install-cn "Local CA" --install-o "Example Org"
	Create and install the local CA in the system trust store.

	$ mkcert example.org
	Generate "example.org.pem" and "example.org-key.pem".

	$ mkcert example.com myapp.dev localhost 127.0.0.1 ::1
	Generate "example.com+4.pem" and "example.com+4-key.pem".

	$ mkcert "*.example.it"
	Generate "_wildcard.example.it.pem" and "_wildcard.example.it-key.pem".

	$ mkcert --uninstall
	Uninstall the local CA (but do not delete it).

"#;

const ADVANCED_USAGE: &str = r#"Advanced options:

	--cert-file FILE, --key-file FILE, --p12-file FILE
	    Customize the output paths.

	--client
	    Generate a certificate for client authentication.

	--life-cycle SECONDS
	    Set the issued certificate validity in seconds. The value must be
	    between 1 and 946080000 (30 years). The local CA is unaffected.

	--install-cn VALUE, --install-o VALUE, --install-ou VALUE
	    Set the CN, O and OU of a newly created local CA. CN and O are
	    required when the CA is first created; OU is optional.

	--issue-cn VALUE, --issue-o VALUE, --issue-ou VALUE
	    Set the CN, O and OU of a newly issued certificate. Omitted fields
	    are not included in the certificate.

	--ecdsa
	    Generate a certificate with an ECDSA P-384 key (the default).

	--pkcs12
	    Generate a ".p12" PKCS #12 file, also know as a ".pfx" file,
	    containing the certificate, private key and local CA certificate.

	--csr CSR
	    Generate a certificate based on the supplied CSR. Conflicts with
	    all other flags and arguments except --cert-file and --life-cycle.

	--caroot
	    Print the CA certificate and key storage location.

	--completion SHELL
	    Print completion code for bash, zsh, fish, powershell or elvish.

	$CAROOT (environment variable)
	    Set the CA certificate and key storage location. (This allows
	    maintaining multiple local CAs in parallel.)

	$TRUST_STORES (environment variable)
	    A comma-separated list of trust stores to install the local
	    root CA into. Options are: "system", "java" and "nss" (includes
	    Firefox). Autodetected by default.

"#;

fn main() {
    if let Err(error) = run() {
        eprintln!("ERROR: {error:#}");
        std::process::exit(1);
    }
}

fn run() -> Result<()> {
    if completion::serve(|words, _| Ok(completion_candidates(&words)))? {
        return Ok(());
    }
    let args: Vec<String> = std::env::args_os()
        .skip(1)
        .map(|arg| arg.to_string_lossy().into_owned())
        .collect();
    if args.is_empty() {
        print!("{SHORT_USAGE}");
        return Ok(());
    }

    let options = match mkcert::cli::parse(&args) {
        Ok(ParseOutcome::Run(options)) => options,
        Ok(ParseOutcome::FullHelp) => {
            print!("{SHORT_USAGE}{ADVANCED_USAGE}");
            return Ok(());
        }
        Ok(ParseOutcome::Completion(shell)) => {
            completion::write_registration(shell)?;
            return Ok(());
        }
        Err(error) => {
            eprintln!("{error}");
            print_short_help();
            std::process::exit(2);
        }
    };

    if options.version {
        println!(
            "{}",
            option_env!("MKCERT_VERSION").unwrap_or(env!("CARGO_PKG_VERSION"))
        );
        return Ok(());
    }

    if options.caroot {
        if options.install || options.uninstall {
            bail!("--caroot can't be combined with --install or --uninstall");
        }
        println!("{}", get_caroot()?.display());
        return Ok(());
    }
    validate_options(&options)?;

    let caroot = get_caroot()?;
    let ca = if options.uninstall {
        let Some(ca) = Ca::load_existing(caroot)? else {
            eprintln!("The local CA does not exist; nothing to uninstall.");
            return Ok(());
        };
        ca
    } else {
        Ca::load_or_create(caroot, &options)?
    };
    if options.install {
        truststore::install(&ca)?;
        if options.hosts.is_empty() {
            return Ok(());
        }
    } else if options.uninstall {
        truststore::uninstall(&ca)?;
        return Ok(());
    } else {
        truststore::warn_if_untrusted(&ca)?;
    }

    if let Some(csr) = &options.csr {
        generate_from_csr(&ca, &options, PathBuf::from(csr).as_path())?;
        return Ok(());
    }

    if options.hosts.is_empty() {
        eprint!("{SHORT_USAGE}");
        eprintln!("For more options, run \"mkcert --help\".");
        return Ok(());
    }

    let mut hosts = options.hosts.clone();
    normalize_hosts(&mut hosts)?;
    generate_certificate(&ca, &options, &hosts)
}

fn validate_options(options: &Options) -> Result<()> {
    if options.install && options.uninstall {
        bail!("you can't set --install and --uninstall at the same time");
    }
    if options.csr.is_some() && options.install {
        bail!("can't combine --csr with --install; install the local CA first");
    }
    if !options.install
        && (options.install_cn.is_some()
            || options.install_o.is_some()
            || options.install_ou.is_some())
    {
        bail!("can only use --install-cn, --install-o and --install-ou with --install");
    }
    if options.csr.is_some() && (options.pkcs12 || options.ecdsa || options.client) {
        bail!("can only combine --csr with --cert-file and --life-cycle");
    }
    if options.csr.is_some()
        && (options.issue_cn.is_some() || options.issue_o.is_some() || options.issue_ou.is_some())
    {
        bail!("can't use --issue-cn, --issue-o or --issue-ou with --csr");
    }
    if options.csr.is_some() && !options.hosts.is_empty() {
        bail!("can't specify extra arguments when using --csr");
    }
    if options.life_cycle.is_some() && options.csr.is_none() && options.hosts.is_empty() {
        bail!("can only use --life-cycle when issuing a certificate");
    }
    if options.life_cycle.is_some() && options.uninstall {
        bail!("can't combine --life-cycle with --uninstall");
    }
    Ok(())
}

fn get_caroot() -> Result<PathBuf> {
    if let Some(root) = std::env::var_os("CAROOT").filter(|root| !root.is_empty()) {
        return Ok(PathBuf::from(root));
    }
    default_caroot()
}

#[cfg(target_os = "windows")]
fn default_caroot() -> Result<PathBuf> {
    let root = std::env::var_os("LocalAppData")
        .filter(|root| !root.is_empty())
        .ok_or_else(default_caroot_error)?;
    Ok(PathBuf::from(root).join("mkcert"))
}

#[cfg(target_os = "macos")]
fn default_caroot() -> Result<PathBuf> {
    if let Some(root) = std::env::var_os("XDG_DATA_HOME").filter(|root| !root.is_empty()) {
        return Ok(PathBuf::from(root).join("mkcert"));
    }
    let home = std::env::var_os("HOME")
        .filter(|home| !home.is_empty())
        .ok_or_else(default_caroot_error)?;
    Ok(PathBuf::from(home)
        .join("Library")
        .join("Application Support")
        .join("mkcert"))
}

#[cfg(not(any(target_os = "windows", target_os = "macos")))]
fn default_caroot() -> Result<PathBuf> {
    if let Some(root) = std::env::var_os("XDG_DATA_HOME").filter(|root| !root.is_empty()) {
        return Ok(PathBuf::from(root).join("mkcert"));
    }
    let home = std::env::var_os("HOME")
        .filter(|home| !home.is_empty())
        .ok_or_else(default_caroot_error)?;
    Ok(PathBuf::from(home).join(".local/share/mkcert"))
}

fn default_caroot_error() -> anyhow::Error {
    anyhow::anyhow!("failed to find the default CA location, set one as the CAROOT env var")
}

fn print_short_help() {
    eprint!("{SHORT_USAGE}");
    eprintln!("For more options, run \"mkcert --help\".");
}
