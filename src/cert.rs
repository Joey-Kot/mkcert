use crate::cli::Options;
use crate::util::{create_dir_all, path_exists, write_file};
use crate::{ROOT_KEY_NAME, ROOT_NAME};
use anyhow::{Context, Result, anyhow, bail};
use email_address::EmailAddress;
use num_bigint::BigUint;
use p12_keystore::{
    Certificate as P12Certificate, KeyStore, KeyStoreEntry, PrivateKey as P12PrivateKey,
    PrivateKeyChain,
};
use p384::ecdsa::SigningKey;
use p384::elliptic_curve::Generate;
use p384::pkcs8::{DecodePrivateKey, EncodePrivateKey, EncodePublicKey};
use rand::RngExt;
use regex::Regex;
use sha1::{Digest as _, Sha1};
use std::fs;
use std::net::{IpAddr, Ipv4Addr, Ipv6Addr};
use std::path::{Path, PathBuf};
use std::str::FromStr;
use time::macros::format_description;
use time::{Date, Duration, Month, OffsetDateTime};
use url::Url;
use x509_cert::builder::profile::BuilderProfile;
use x509_cert::builder::{Builder, CertificateBuilder};
use x509_cert::der::asn1::{Ia5String, OctetString};
use x509_cert::der::{Decode, Encode};
use x509_cert::ext::pkix::name::GeneralName;
use x509_cert::ext::pkix::{
    AuthorityKeyIdentifier, BasicConstraints, ExtendedKeyUsage, KeyUsage, KeyUsages,
    SubjectAltName, SubjectKeyIdentifier,
};
use x509_cert::ext::{Extension, Extensions};
use x509_cert::name::Name;
use x509_cert::request::CertReq;
use x509_cert::serial_number::SerialNumber;
use x509_cert::spki::{ObjectIdentifier, SubjectPublicKeyInfoRef};
use x509_cert::time::{Time, Validity};
use x509_cert::{Certificate, SubjectPublicKeyInfo, TbsCertificate};
use x509_parser::certification_request::X509CertificationRequest;
use x509_parser::extensions::{GeneralName as ParsedGeneralName, ParsedExtension};
use x509_parser::prelude::{FromDer, X509Certificate};

const OID_KEY_USAGE: &str = "2.5.29.15";
const OID_SUBJECT_KEY_IDENTIFIER: &str = "2.5.29.14";
const OID_SUBJECT_ALT_NAME: &str = "2.5.29.17";
const OID_BASIC_CONSTRAINTS: &str = "2.5.29.19";
const OID_AUTHORITY_KEY_IDENTIFIER: &str = "2.5.29.35";
const OID_EXTENDED_KEY_USAGE: &str = "2.5.29.37";

const OID_SERVER_AUTH: &str = "1.3.6.1.5.5.7.3.1";
const OID_CLIENT_AUTH: &str = "1.3.6.1.5.5.7.3.2";
const OID_EMAIL_PROTECTION: &str = "1.3.6.1.5.5.7.3.4";

#[derive(Clone)]
struct RawProfile {
    subject: Name,
    issuer: Name,
    extensions: Extensions,
}

impl BuilderProfile for RawProfile {
    fn get_issuer(&self, _subject: &Name) -> Name {
        self.issuer.clone()
    }

    fn get_subject(&self) -> Name {
        self.subject.clone()
    }

    fn build_extensions(
        &self,
        _spk: SubjectPublicKeyInfoRef<'_>,
        _issuer_spk: SubjectPublicKeyInfoRef<'_>,
        _tbs: &TbsCertificate,
    ) -> x509_cert::builder::Result<Extensions> {
        Ok(self.extensions.clone())
    }
}

pub struct Ca {
    pub root: PathBuf,
    pub cert: Certificate,
    pub cert_der: Vec<u8>,
    pub key: Option<SigningKey>,
    pub subject_key_id: Vec<u8>,
    pub serial_decimal: String,
}

impl Ca {
    pub fn load_or_create(root: PathBuf, options: &Options) -> Result<Self> {
        create_dir_all(&root, 0o755).context("failed to create the CAROOT")?;
        if !path_exists(root.join(ROOT_NAME)) {
            if !options.install {
                bail!(
                    "the local CA does not exist; create it with --install, --install-cn and --install-o"
                );
            }
            if options.csr.is_some()
                || !options.hosts.is_empty()
                || options.issue_cn.is_some()
                || options.issue_o.is_some()
                || options.issue_ou.is_some()
            {
                bail!(
                    "can't issue a certificate while creating the local CA; finish --install first, then run a separate issuance command"
                );
            }
            if options.install_cn.is_none() || options.install_o.is_none() {
                bail!("--install-cn and --install-o are required when creating a new local CA");
            }
            Self::new_ca(&root, options)?;
        }

        Self::load(root)
    }

    pub fn load_existing(root: PathBuf) -> Result<Option<Self>> {
        if !path_exists(root.join(ROOT_NAME)) {
            return Ok(None);
        }

        Self::load(root).map(Some)
    }

    fn load(root: PathBuf) -> Result<Self> {
        let cert_path = root.join(ROOT_NAME);
        let cert_pem = fs::read(&cert_path).context("failed to read the CA certificate")?;
        let cert_block = pem::parse(&cert_pem)
            .map_err(|_| anyhow!("failed to read the CA certificate: unexpected content"))?;
        if cert_block.tag() != "CERTIFICATE" {
            bail!("failed to read the CA certificate: unexpected content");
        }
        let cert_der = cert_block.contents().to_vec();
        let cert =
            Certificate::from_der(&cert_der).context("failed to parse the CA certificate")?;

        let subject_key_id = subject_key_id_from_certificate(&cert)?;
        let serial_decimal =
            BigUint::from_bytes_be(cert.tbs_certificate().serial_number().as_bytes())
                .to_str_radix(10);

        let key_path = root.join(ROOT_KEY_NAME);
        let key = if path_exists(&key_path) {
            let key_pem = fs::read(&key_path).context("failed to read the CA key")?;
            let key_block = pem::parse(&key_pem)
                .map_err(|_| anyhow!("failed to read the CA key: unexpected content"))?;
            if key_block.tag() != "PRIVATE KEY" {
                bail!("failed to read the CA key: unexpected content");
            }
            Some(
                SigningKey::from_pkcs8_der(key_block.contents())
                    .context("failed to parse the CA key")?,
            )
        } else {
            None
        };

        if let Some(key) = &key {
            let cert_public_key = cert
                .tbs_certificate()
                .subject_public_key_info()
                .to_der()
                .context("failed to encode the CA certificate public key")?;
            let private_key_public = public_key_info_for_ecdsa(key)?
                .to_der()
                .context("failed to encode the CA private key public key")?;
            if cert_public_key != private_key_public {
                bail!("the CA certificate and private key do not match");
            }
        }

        Ok(Self {
            root,
            cert,
            cert_der,
            key,
            subject_key_id,
            serial_decimal,
        })
    }

    pub fn cert_path(&self) -> PathBuf {
        self.root.join(ROOT_NAME)
    }

    pub fn unique_name(&self) -> String {
        format!("mkcert development CA {}", self.serial_decimal)
    }

    fn new_ca(root: &Path, options: &Options) -> Result<()> {
        let mut rng = rand::rng();
        let key = SigningKey::generate_from_rng(&mut rng);
        let public_key = public_key_info_for_ecdsa(&key)?;
        let subject = distinguished_name(
            options.install_cn.as_deref(),
            options.install_o.as_deref(),
            options.install_ou.as_deref(),
        )
        .context("failed to create CA subject")?;
        let skid = Sha1::digest(key.verifying_key().to_sec1_point(false).as_bytes()).to_vec();

        let extensions = vec![
            make_extension(
                OID_SUBJECT_KEY_IDENTIFIER,
                false,
                &SubjectKeyIdentifier(OctetString::new(skid.clone())?),
            )?,
            make_extension(
                OID_KEY_USAGE,
                true,
                &KeyUsage(KeyUsages::KeyCertSign.into()),
            )?,
            make_extension(
                OID_BASIC_CONSTRAINTS,
                true,
                &BasicConstraints {
                    ca: true,
                    path_len_constraint: Some(0),
                },
            )?,
        ];
        let profile = RawProfile {
            subject: subject.clone(),
            issuer: subject,
            extensions,
        };
        let (validity, _) = certificate_validity(None)?;
        let builder =
            CertificateBuilder::new(profile, random_serial_number()?, validity, public_key)
                .context("failed to create CA certificate")?;
        let cert = builder
            .build::<_, p384::ecdsa::DerSignature>(&key)
            .context("failed to generate CA certificate")?;
        let cert_der = cert.to_der().context("failed to encode CA certificate")?;
        let key_der = key.to_pkcs8_der().context("failed to encode CA key")?;

        write_file(
            &root.join(ROOT_KEY_NAME),
            pem::encode(&pem::Pem::new("PRIVATE KEY", key_der.as_bytes())).as_bytes(),
            0o400,
        )
        .context("failed to save CA key")?;
        write_file(
            &root.join(ROOT_NAME),
            pem::encode(&pem::Pem::new("CERTIFICATE", cert_der)).as_bytes(),
            0o644,
        )
        .context("failed to save CA certificate")?;

        eprintln!("Created a new local CA 💥\n");
        Ok(())
    }
}

pub fn normalize_hosts(hosts: &mut [String]) -> Result<()> {
    let hostname = Regex::new(r"(?i)^(\*\.)?[0-9a-z_-]([0-9a-z._-]*[0-9a-z_-])?$")?;
    for name in hosts {
        if classify_non_dns(name).is_some() {
            continue;
        }

        let original = name.clone();
        let ascii = idna::domain_to_ascii(&original).map_err(|error| {
            anyhow!("{original:?} is not a valid hostname, IP, URL or email: {error}")
        })?;
        if !hostname.is_match(&ascii) {
            bail!("{original:?} is not a valid hostname, IP, URL or email");
        }
        *name = ascii;
    }
    Ok(())
}

pub fn generate_certificate(ca: &Ca, options: &Options, hosts: &[String]) -> Result<()> {
    let ca_key = ca.key.as_ref().ok_or_else(|| {
        anyhow!("can't create new certificates because the CA key (rootCA-key.pem) is missing")
    })?;
    let mut rng = rand::rng();
    let leaf_key = SigningKey::generate_from_rng(&mut rng);
    let mut names = Vec::with_capacity(hosts.len());
    let mut has_server_name = false;
    let mut has_email = false;

    for host in hosts {
        match classify_host(host)? {
            HostKind::Ip(ip) => {
                names.push(GeneralName::from(ip));
                has_server_name = true;
            }
            HostKind::Email(email) => {
                names.push(GeneralName::Rfc822Name(ia5(&email)?));
                has_email = true;
            }
            HostKind::Uri(uri) => {
                names.push(GeneralName::UniformResourceIdentifier(ia5(&uri)?));
                has_server_name = true;
            }
            HostKind::Dns(dns) => {
                names.push(GeneralName::DnsName(ia5(&dns)?));
                has_server_name = true;
            }
        }
    }

    let subject = distinguished_name(
        options.issue_cn.as_deref(),
        options.issue_o.as_deref(),
        options.issue_ou.as_deref(),
    )
    .context("failed to create certificate subject")?;

    let mut eku = Vec::new();
    if options.client {
        eku.push(oid(OID_CLIENT_AUTH)?);
    }
    if has_server_name {
        eku.push(oid(OID_SERVER_AUTH)?);
    }
    if has_email {
        eku.push(oid(OID_EMAIL_PROTECTION)?);
    }

    let extensions = vec![
        make_extension(
            OID_KEY_USAGE,
            true,
            &KeyUsage(KeyUsages::DigitalSignature | KeyUsages::KeyEncipherment),
        )?,
        make_extension(OID_EXTENDED_KEY_USAGE, false, &ExtendedKeyUsage(eku))?,
        make_extension(
            OID_SUBJECT_ALT_NAME,
            subject.is_empty(),
            &SubjectAltName(names),
        )?,
        authority_key_identifier_extension(&ca.subject_key_id)?,
    ];
    let profile = RawProfile {
        subject,
        issuer: ca.cert.tbs_certificate().subject().clone(),
        extensions,
    };
    let (validity, expiration) = certificate_validity(options.life_cycle)?;
    let builder = CertificateBuilder::new(
        profile,
        random_serial_number()?,
        validity,
        public_key_info_for_ecdsa(&leaf_key)?,
    )
    .context("failed to create certificate")?;
    let cert = builder
        .build::<_, p384::ecdsa::DerSignature>(ca_key)
        .context("failed to generate certificate")?;
    let cert_der = cert.to_der().context("failed to encode certificate")?;
    let key_der = leaf_key
        .to_pkcs8_der()
        .context("failed to encode certificate key")?
        .as_bytes()
        .to_vec();
    let (cert_file, key_file, p12_file) = file_names(options, hosts);

    if options.pkcs12 {
        let private_key = P12PrivateKey::from_der(&key_der)
            .context("failed to encode the PKCS#12 private key")?;
        let certificate = P12Certificate::from_der(&cert_der)
            .context("failed to encode the PKCS#12 certificate")?;
        let ca_certificate = P12Certificate::from_der(&ca.cert_der)
            .context("failed to encode the PKCS#12 CA certificate")?;
        let local_key_id = Sha1::digest(&cert_der).to_vec();
        let key_chain =
            PrivateKeyChain::new(local_key_id, private_key, [certificate, ca_certificate]);
        let mut key_store = KeyStore::new();
        key_store.add_entry(&hosts[0], KeyStoreEntry::PrivateKeyChain(key_chain));
        let pfx = key_store
            .writer("changeit")
            .write()
            .context("failed to generate PKCS#12")?;
        write_file(&p12_file, &pfx, 0o600).context("failed to save PKCS#12")?;
    } else {
        let cert_pem = pem::encode(&pem::Pem::new("CERTIFICATE", cert_der));
        let key_pem = pem::encode(&pem::Pem::new("PRIVATE KEY", key_der));
        if cert_file == key_file {
            let mut combined = cert_pem.into_bytes();
            combined.extend_from_slice(key_pem.as_bytes());
            write_file(&key_file, &combined, 0o600)
                .context("failed to save certificate and key")?;
        } else {
            write_file(&cert_file, cert_pem.as_bytes(), 0o644)
                .context("failed to save certificate")?;
            write_file(&key_file, key_pem.as_bytes(), 0o600)
                .context("failed to save certificate key")?;
        }
    }

    print_hosts(hosts);
    if options.pkcs12 {
        eprintln!("\nThe PKCS#12 bundle is at \"{}\" ✅", p12_file.display());
        eprintln!(
            "\nThe PKCS#12 encryption password is the compatibility default \"changeit\" ℹ️\n"
        );
    } else if cert_file == key_file {
        eprintln!(
            "\nThe certificate and key are at \"{}\" ✅\n",
            cert_file.display()
        );
    } else {
        eprintln!(
            "\nThe certificate is at \"{}\" and the key at \"{}\" ✅\n",
            cert_file.display(),
            key_file.display()
        );
    }
    print_expiration(expiration)?;
    Ok(())
}

pub fn generate_from_csr(ca: &Ca, options: &Options, csr_path: &Path) -> Result<()> {
    let ca_key = ca.key.as_ref().ok_or_else(|| {
        anyhow!("can't create new certificates because the CA key (rootCA-key.pem) is missing")
    })?;
    let csr_pem = fs::read(csr_path).context("failed to read the CSR")?;
    let csr_block =
        pem::parse(&csr_pem).map_err(|_| anyhow!("failed to read the CSR: unexpected content"))?;
    if csr_block.tag() != "CERTIFICATE REQUEST" && csr_block.tag() != "NEW CERTIFICATE REQUEST" {
        bail!(
            "failed to read the CSR: expected CERTIFICATE REQUEST, got {}",
            csr_block.tag()
        );
    }
    let csr_der = csr_block.contents();
    let (_, parsed_csr) = X509CertificationRequest::from_der(csr_der)
        .map_err(|error| anyhow!("failed to parse the CSR: {error}"))?;
    parsed_csr
        .verify_signature()
        .map_err(|error| anyhow!("invalid CSR signature: {error}"))?;

    let common_name = parsed_csr
        .certification_request_info
        .subject
        .iter_common_name()
        .next()
        .and_then(|name| name.as_str().ok())
        .unwrap_or("")
        .to_owned();
    let mut has_email = false;
    if let Some(requested) = parsed_csr.requested_extensions() {
        for extension in requested {
            if let ParsedExtension::SubjectAlternativeName(san) = extension {
                has_email |= san
                    .general_names
                    .iter()
                    .any(|name| matches!(name, ParsedGeneralName::RFC822Name(_)));
            }
        }
    }

    let csr = CertReq::from_der(csr_der).context("failed to parse the CSR")?;
    let requested_extensions = csr
        .info
        .attributes
        .iter()
        .find(|attribute| attribute.oid.to_string() == "1.2.840.113549.1.9.14")
        .and_then(|attribute| attribute.values.get(0))
        .map(|value| value.decode_as::<Extensions>())
        .transpose()
        .context("failed to parse requested CSR extensions")?
        .unwrap_or_default();

    let mut default_eku = vec![oid(OID_SERVER_AUTH)?];
    if has_email {
        default_eku.push(oid(OID_EMAIL_PROTECTION)?);
    }
    let mut extensions = vec![
        make_extension(
            OID_KEY_USAGE,
            true,
            &KeyUsage(KeyUsages::DigitalSignature | KeyUsages::KeyEncipherment),
        )?,
        make_extension(
            OID_EXTENDED_KEY_USAGE,
            false,
            &ExtendedKeyUsage(default_eku),
        )?,
        make_extension(
            OID_SUBJECT_ALT_NAME,
            false,
            &SubjectAltName(vec![GeneralName::DnsName(ia5(&common_name)?)]),
        )?,
        authority_key_identifier_extension(&ca.subject_key_id)?,
    ];

    for requested in requested_extensions {
        extensions.retain(|extension| extension.extn_id != requested.extn_id);
        extensions.push(requested);
    }

    let profile = RawProfile {
        subject: csr.info.subject,
        issuer: ca.cert.tbs_certificate().subject().clone(),
        extensions,
    };
    let (validity, expiration) = certificate_validity(options.life_cycle)?;
    let builder = CertificateBuilder::new(
        profile,
        random_serial_number()?,
        validity,
        csr.info.public_key,
    )
    .context("failed to create certificate")?;
    let cert = builder
        .build::<_, p384::ecdsa::DerSignature>(ca_key)
        .context("failed to generate certificate")?;
    let cert_der = cert.to_der().context("failed to encode certificate")?;
    let hosts = hosts_from_certificate(&cert_der)?;
    let (cert_file, _, _) = file_names(options, &hosts);
    let cert_pem = pem::encode(&pem::Pem::new("CERTIFICATE", cert_der));
    write_file(&cert_file, cert_pem.as_bytes(), 0o644).context("failed to save certificate")?;

    print_hosts(&hosts);
    eprintln!("\nThe certificate is at \"{}\" ✅\n", cert_file.display());
    print_expiration(expiration)?;
    Ok(())
}

pub fn file_names(options: &Options, hosts: &[String]) -> (PathBuf, PathBuf, PathBuf) {
    let mut default_name = default_name_for_host(&hosts[0]);
    if hosts.len() > 1 {
        default_name.push('+');
        default_name.push_str(&(hosts.len() - 1).to_string());
    }
    if options.client {
        default_name.push_str("-client");
    }

    let cert = options
        .cert_file
        .as_ref()
        .map(PathBuf::from)
        .unwrap_or_else(|| PathBuf::from(format!("./{default_name}.pem")));
    let key = options
        .key_file
        .as_ref()
        .map(PathBuf::from)
        .unwrap_or_else(|| PathBuf::from(format!("./{default_name}-key.pem")));
    let p12 = options
        .p12_file
        .as_ref()
        .map(PathBuf::from)
        .unwrap_or_else(|| PathBuf::from(format!("./{default_name}.p12")));
    (cert, key, p12)
}

fn default_name_for_host(host: &str) -> String {
    let uri_host = Url::parse(host)
        .ok()
        .and_then(|uri| uri.host_str().map(str::to_owned));
    let source = uri_host.as_deref().unwrap_or(host);
    let wildcard = source.replace('*', "_wildcard");
    let sanitized: String = wildcard
        .chars()
        .map(|character| {
            if character.is_ascii_alphanumeric() || matches!(character, '.' | '_' | '-' | '+' | '@')
            {
                character
            } else {
                '_'
            }
        })
        .collect();

    if sanitized.is_empty() || sanitized == "." || sanitized == ".." {
        "certificate".to_owned()
    } else {
        sanitized
    }
}

fn public_key_info_for_ecdsa(key: &SigningKey) -> Result<SubjectPublicKeyInfo> {
    let der = key
        .verifying_key()
        .to_public_key_der()
        .context("failed to encode public key")?;
    SubjectPublicKeyInfo::from_der(der.as_bytes()).context("failed to parse public key")
}

fn subject_key_id_from_certificate(cert: &Certificate) -> Result<Vec<u8>> {
    if let Some(extension) = cert.tbs_certificate().extensions().and_then(|extensions| {
        extensions
            .iter()
            .find(|extension| extension.extn_id.to_string() == OID_SUBJECT_KEY_IDENTIFIER)
    }) {
        let skid = SubjectKeyIdentifier::from_der(extension.extn_value.as_bytes())
            .context("failed to parse the CA subject key identifier")?;
        return Ok(skid.0.as_bytes().to_vec());
    }
    Ok(Sha1::digest(
        cert.tbs_certificate()
            .subject_public_key_info()
            .subject_public_key
            .raw_bytes(),
    )
    .to_vec())
}

fn make_extension<T: Encode>(oid_value: &str, critical: bool, value: &T) -> Result<Extension> {
    Ok(Extension {
        extn_id: oid(oid_value)?,
        critical,
        extn_value: OctetString::new(value.to_der()?)?,
    })
}

fn authority_key_identifier_extension(key_id: &[u8]) -> Result<Extension> {
    make_extension(
        OID_AUTHORITY_KEY_IDENTIFIER,
        false,
        &AuthorityKeyIdentifier {
            key_identifier: Some(OctetString::new(key_id.to_vec())?),
            authority_cert_issuer: None,
            authority_cert_serial_number: None,
        },
    )
}

fn oid(value: &str) -> Result<ObjectIdentifier> {
    value
        .parse()
        .map_err(|error| anyhow!("invalid object identifier {value}: {error}"))
}

fn ia5(value: &str) -> Result<Ia5String> {
    Ia5String::new(value.as_bytes())
        .map_err(|error| anyhow!("{value:?} cannot be encoded as an IA5String: {error}"))
}

fn random_serial_number() -> Result<SerialNumber> {
    let mut rng = rand::rng();
    loop {
        let bytes: [u8; 16] = rng.random();
        if bytes.iter().any(|byte| *byte != 0) {
            return SerialNumber::new(&bytes).context("failed to generate serial number");
        }
    }
}

fn certificate_validity(life_cycle_seconds: Option<i64>) -> Result<(Validity, OffsetDateTime)> {
    let now = OffsetDateTime::now_utc().replace_nanosecond(0)?;
    let expiration = match life_cycle_seconds {
        Some(seconds) => now
            .checked_add(Duration::seconds(seconds))
            .ok_or_else(|| anyhow!("certificate expiration is out of range"))?,
        None => add_years(now, 30)?,
    };
    Ok((
        Validity::new(to_x509_time(now)?, to_x509_time(expiration)?),
        expiration,
    ))
}

fn add_years(value: OffsetDateTime, years: i32) -> Result<OffsetDateTime> {
    let target_year = value.year() + years;
    if let Ok(date) = Date::from_calendar_date(target_year, value.month(), value.day()) {
        return Ok(value.replace_date(date));
    }
    if value.month() == Month::February && value.day() == 29 {
        let march_first = Date::from_calendar_date(target_year, Month::March, 1)?;
        return Ok(value.replace_date(march_first));
    }
    Ok(value + Duration::days(i64::from(years) * 365))
}

fn to_x509_time(value: OffsetDateTime) -> Result<Time> {
    let text = format!(
        "{:04}-{:02}-{:02}T{:02}:{:02}:{:02}Z",
        value.year(),
        value.month() as u8,
        value.day(),
        value.hour(),
        value.minute(),
        value.second()
    );
    Time::from_str(&text).with_context(|| format!("failed to encode certificate time {text}"))
}

enum HostKind {
    Dns(String),
    Ip(IpAddr),
    Email(String),
    Uri(String),
}

fn classify_non_dns(value: &str) -> Option<HostKind> {
    if let Ok(ip) = value.parse::<IpAddr>() {
        return Some(HostKind::Ip(ip));
    }
    if EmailAddress::from_str(value).is_ok() {
        return Some(HostKind::Email(value.to_owned()));
    }
    if let Ok(uri) = Url::parse(value)
        && uri.host_str().is_some_and(|host| !host.is_empty())
    {
        return Some(HostKind::Uri(value.to_owned()));
    }
    None
}

fn classify_host(value: &str) -> Result<HostKind> {
    Ok(classify_non_dns(value).unwrap_or_else(|| HostKind::Dns(value.to_owned())))
}

fn escape_dn_value(value: &str) -> String {
    let mut escaped = String::with_capacity(value.len());
    for (index, character) in value.chars().enumerate() {
        if matches!(character, ',' | '+' | '"' | '\\' | '<' | '>' | ';' | '=')
            || (index == 0 && (character == ' ' || character == '#'))
        {
            escaped.push('\\');
        }
        escaped.push(character);
    }
    if escaped.ends_with(' ') && !escaped.ends_with("\\ ") {
        escaped.insert(escaped.len() - 1, '\\');
    }
    escaped
}

fn distinguished_name(cn: Option<&str>, o: Option<&str>, ou: Option<&str>) -> Result<Name> {
    let mut attributes = Vec::with_capacity(3);
    if let Some(value) = cn {
        attributes.push(format!("CN={}", escape_dn_value(value)));
    }
    if let Some(value) = o {
        attributes.push(format!("O={}", escape_dn_value(value)));
    }
    if let Some(value) = ou {
        attributes.push(format!("OU={}", escape_dn_value(value)));
    }
    if attributes.is_empty() {
        return Ok(Name::default());
    }
    Name::from_str(&attributes.join(",")).context("invalid distinguished name")
}

fn print_hosts(hosts: &[String]) {
    let second_level_wildcard = Regex::new(r"(?i)^\*\.[0-9a-z_-]+$").expect("valid regex");
    eprintln!("\nCreated a new certificate valid for the following names 📜");
    for host in hosts {
        eprintln!(" - {host:?}");
        if second_level_wildcard.is_match(host) {
            eprintln!(
                "   Warning: many browsers don't support second-level wildcards like {host:?} ⚠️"
            );
        }
    }
    if let Some(host) = hosts.iter().find(|host| host.starts_with("*.")) {
        eprintln!(
            "\nReminder: X.509 wildcards only go one level deep, so this won't match a.b.{} ℹ️",
            &host[2..]
        );
    }
}

fn print_expiration(expiration: OffsetDateTime) -> Result<()> {
    let format = format_description!("[day padding:none] [month repr:long] [year]");
    eprintln!("It will expire on {} 🗓\n", expiration.format(&format)?);
    Ok(())
}

fn hosts_from_certificate(cert_der: &[u8]) -> Result<Vec<String>> {
    let (_, certificate) = X509Certificate::from_der(cert_der)
        .map_err(|error| anyhow!("failed to parse generated certificate: {error}"))?;
    let mut dns = Vec::new();
    let mut email = Vec::new();
    let mut ips = Vec::new();
    let mut uris = Vec::new();
    if let Some(san) = certificate
        .subject_alternative_name()
        .context("failed to parse generated certificate SAN")?
    {
        for name in &san.value.general_names {
            match name {
                ParsedGeneralName::DNSName(value) => dns.push((*value).to_owned()),
                ParsedGeneralName::RFC822Name(value) => email.push((*value).to_owned()),
                ParsedGeneralName::URI(value) => uris.push((*value).to_owned()),
                ParsedGeneralName::IPAddress(bytes) => match bytes.len() {
                    4 => ips.push(
                        IpAddr::V4(Ipv4Addr::new(bytes[0], bytes[1], bytes[2], bytes[3]))
                            .to_string(),
                    ),
                    16 => {
                        let octets: [u8; 16] = (*bytes)
                            .try_into()
                            .map_err(|_| anyhow!("invalid IPv6 SAN"))?;
                        ips.push(IpAddr::V6(Ipv6Addr::from(octets)).to_string());
                    }
                    _ => {}
                },
                _ => {}
            }
        }
    }
    dns.extend(email);
    dns.extend(ips);
    dns.extend(uris);
    if dns.is_empty() {
        dns.push(String::new());
    }
    Ok(dns)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn file_names_match_the_go_implementation() {
        let options = Options::default();
        let hosts = vec![
            "*.example.test".to_owned(),
            "localhost".to_owned(),
            "::1".to_owned(),
        ];
        let (cert, key, p12) = file_names(&options, &hosts);
        assert_eq!(cert, PathBuf::from("./_wildcard.example.test+2.pem"));
        assert_eq!(key, PathBuf::from("./_wildcard.example.test+2-key.pem"));
        assert_eq!(p12, PathBuf::from("./_wildcard.example.test+2.p12"));
    }

    #[test]
    fn normalizes_internationalized_names() {
        let mut hosts = vec!["bücher.example".to_owned(), "127.0.0.1".to_owned()];
        normalize_hosts(&mut hosts).unwrap();
        assert_eq!(hosts[0], "xn--bcher-kva.example");
        assert_eq!(hosts[1], "127.0.0.1");
    }

    #[test]
    fn uri_default_file_names_use_the_uri_host() {
        let options = Options::default();
        let hosts = vec!["https://example.test/path?query=value".to_owned()];
        let (cert, key, p12) = file_names(&options, &hosts);
        assert_eq!(cert, PathBuf::from("./example.test.pem"));
        assert_eq!(key, PathBuf::from("./example.test-key.pem"));
        assert_eq!(p12, PathBuf::from("./example.test.p12"));
    }
}
