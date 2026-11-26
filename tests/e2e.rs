use assert_cmd::Command;
use p12_keystore::{KeyStore, Pkcs12ImportPolicy};
use p384::ecdsa::SigningKey;
use p384::elliptic_curve::Generate;
use p384::pkcs8::DecodePrivateKey;
use std::fs;
use std::net::{IpAddr, Ipv4Addr};
use std::str::FromStr;
use tempfile::tempdir;
use x509_cert::builder::Builder;
use x509_cert::der::EncodePem;
use x509_cert::der::asn1::{Ia5String, OctetString};
use x509_cert::der::pem::LineEnding;
use x509_cert::ext::Extension;
use x509_cert::ext::pkix::SubjectAltName;
use x509_cert::ext::pkix::name::GeneralName;
use x509_cert::name::Name;
use x509_cert::request::RequestBuilder;
use x509_cert::spki::ObjectIdentifier;
use x509_parser::extensions::{GeneralName as ParsedGeneralName, ParsedExtension};
use x509_parser::prelude::{FromDer, X509Certificate};

fn command(root: &std::path::Path, cwd: &std::path::Path) -> Command {
    let mut command = Command::cargo_bin("mkcert").expect("mkcert binary");
    command
        .current_dir(cwd)
        .env("CAROOT", root)
        .env("TRUST_STORES", "none");
    command
}

fn install_ca(root: &std::path::Path, cwd: &std::path::Path, common_name: &str) {
    command(root, cwd)
        .args([
            "--install",
            "--install-cn",
            common_name,
            "--install-o",
            "mkcert tests",
        ])
        .assert()
        .success();
}

#[test]
fn completion_works_without_a_ca() {
    let temp = tempdir().unwrap();
    let caroot = temp.path().join("ca");
    for shell in ["bash", "zsh", "fish", "powershell", "elvish"] {
        command(&caroot, temp.path())
            .args(["--completion", shell])
            .assert()
            .success()
            .stdout(predicates::str::contains("--_complete"));
    }
    command(&caroot, temp.path())
        .args(["--_complete", "words"])
        .write_stdin("mkcert\0--ecdsa=f\0")
        .assert()
        .success()
        .stdout("--ecdsa=false\n");
    command(&caroot, temp.path())
        .args(["--_complete", "words"])
        .write_stdin("mkcert\0localhost\0--cert-f\0")
        .assert()
        .success()
        .stdout("");
    assert!(!caroot.exists());
}

#[test]
fn generates_p384_certificate_signed_by_the_p384_local_ca() {
    let temp = tempdir().unwrap();
    let caroot = temp.path().join("ca");
    install_ca(&caroot, temp.path(), "Test Root CA");
    command(&caroot, temp.path())
        .args(["example.test", "127.0.0.1", "user@example.test"])
        .assert()
        .success();

    let cert_pem = fs::read(temp.path().join("example.test+2.pem")).unwrap();
    let cert_der = pem::parse(cert_pem).unwrap().contents().to_vec();
    let (_, cert) = X509Certificate::from_der(&cert_der).unwrap();
    let ca_der = pem::parse(fs::read(caroot.join("rootCA.pem")).unwrap())
        .unwrap()
        .contents()
        .to_vec();
    let (_, ca) = X509Certificate::from_der(&ca_der).unwrap();
    cert.verify_signature(Some(ca.public_key())).unwrap();

    assert_eq!(ca.subject().iter().count(), 2);
    assert_eq!(ca.issuer(), ca.subject());
    assert_eq!(cert.subject().iter().count(), 0);
    assert_eq!(cert.issuer(), ca.subject());

    let san = cert.subject_alternative_name().unwrap().unwrap();
    assert!(san.critical);
    assert!(
        san.value
            .general_names
            .iter()
            .any(|name| matches!(name, ParsedGeneralName::DNSName("example.test")))
    );
    assert!(san.value.general_names.iter().any(
        |name| matches!(name, ParsedGeneralName::IPAddress(bytes) if *bytes == [127, 0, 0, 1])
    ));
    assert!(
        san.value
            .general_names
            .iter()
            .any(|name| matches!(name, ParsedGeneralName::RFC822Name("user@example.test")))
    );

    let key_pem =
        pem::parse(fs::read(temp.path().join("example.test+2-key.pem")).unwrap()).unwrap();
    let key = SigningKey::from_pkcs8_der(key_pem.contents()).unwrap();
    assert_eq!(
        cert.public_key().subject_public_key.data.as_ref(),
        key.verifying_key().to_sec1_point(false).as_bytes()
    );

    let ca_key_pem = pem::parse(fs::read(caroot.join("rootCA-key.pem")).unwrap()).unwrap();
    let ca_key = SigningKey::from_pkcs8_der(ca_key_pem.contents()).unwrap();
    assert_eq!(
        ca.public_key().subject_public_key.data.as_ref(),
        ca_key.verifying_key().to_sec1_point(false).as_bytes()
    );

    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        assert_eq!(
            fs::metadata(caroot.join("rootCA-key.pem"))
                .unwrap()
                .permissions()
                .mode()
                & 0o777,
            0o400
        );
        assert_eq!(
            fs::metadata(temp.path().join("example.test+2-key.pem"))
                .unwrap()
                .permissions()
                .mode()
                & 0o777,
            0o600
        );
    }
}

#[test]
fn life_cycle_only_changes_the_requested_issued_certificate() {
    const ONE_HOUR_SECONDS: i64 = 60 * 60;
    const THIRTY_COMMON_YEARS_SECONDS: i64 = 30 * 365 * 24 * 60 * 60;
    const THIRTY_LEAP_YEARS_SECONDS: i64 = 30 * 366 * 24 * 60 * 60;

    let temp = tempdir().unwrap();
    let caroot = temp.path().join("ca");
    install_ca(&caroot, temp.path(), "Lifetime Test Root CA");

    command(&caroot, temp.path())
        .args(["--life-cycle=3600", "short.example.test"])
        .assert()
        .success();
    command(&caroot, temp.path())
        .arg("default.example.test")
        .assert()
        .success();

    let short_der = pem::parse(fs::read(temp.path().join("short.example.test.pem")).unwrap())
        .unwrap()
        .contents()
        .to_vec();
    let (_, short) = X509Certificate::from_der(&short_der).unwrap();
    let default_der = pem::parse(fs::read(temp.path().join("default.example.test.pem")).unwrap())
        .unwrap()
        .contents()
        .to_vec();
    let (_, default) = X509Certificate::from_der(&default_der).unwrap();
    let root_der = pem::parse(fs::read(caroot.join("rootCA.pem")).unwrap())
        .unwrap()
        .contents()
        .to_vec();
    let (_, root) = X509Certificate::from_der(&root_der).unwrap();

    let short_lifetime =
        short.validity().not_after.timestamp() - short.validity().not_before.timestamp();
    assert_eq!(short_lifetime, ONE_HOUR_SECONDS);

    for cert in [&default, &root] {
        let lifetime =
            cert.validity().not_after.timestamp() - cert.validity().not_before.timestamp();
        assert!((THIRTY_COMMON_YEARS_SECONDS..=THIRTY_LEAP_YEARS_SECONDS).contains(&lifetime));
    }
}

#[test]
fn writes_configured_issuer_and_subject_names() {
    let temp = tempdir().unwrap();
    let caroot = temp.path().join("ca");
    command(&caroot, temp.path())
        .args([
            "--install",
            "--install-cn",
            "Local, Root CA",
            "--install-o=Example + Root",
            "--install-ou",
            "Development CA",
        ])
        .assert()
        .success();
    command(&caroot, temp.path())
        .args([
            "--issue-cn",
            "service.example.test",
            "--issue-o=Example Service",
            "--issue-ou",
            "Web Team",
            "example.test",
        ])
        .assert()
        .success();

    let ca_der = pem::parse(fs::read(caroot.join("rootCA.pem")).unwrap())
        .unwrap()
        .contents()
        .to_vec();
    let (_, ca) = X509Certificate::from_der(&ca_der).unwrap();
    let cert_der = pem::parse(fs::read(temp.path().join("example.test.pem")).unwrap())
        .unwrap()
        .contents()
        .to_vec();
    let (_, cert) = X509Certificate::from_der(&cert_der).unwrap();

    assert_eq!(ca.subject().iter().count(), 3);
    assert_eq!(
        ca.subject()
            .iter_common_name()
            .next()
            .unwrap()
            .as_str()
            .unwrap(),
        "Local, Root CA"
    );
    assert_eq!(
        ca.subject()
            .iter_organization()
            .next()
            .unwrap()
            .as_str()
            .unwrap(),
        "Example + Root"
    );
    assert_eq!(
        ca.subject()
            .iter_organizational_unit()
            .next()
            .unwrap()
            .as_str()
            .unwrap(),
        "Development CA"
    );
    assert_eq!(cert.issuer(), ca.subject());
    assert_eq!(cert.subject().iter().count(), 3);
    assert_eq!(
        cert.subject()
            .iter_common_name()
            .next()
            .unwrap()
            .as_str()
            .unwrap(),
        "service.example.test"
    );
    assert_eq!(
        cert.subject()
            .iter_organization()
            .next()
            .unwrap()
            .as_str()
            .unwrap(),
        "Example Service"
    );
    assert_eq!(
        cert.subject()
            .iter_organizational_unit()
            .next()
            .unwrap()
            .as_str()
            .unwrap(),
        "Web Team"
    );
    assert!(!cert.subject_alternative_name().unwrap().unwrap().critical);
}

#[test]
fn generates_modern_pkcs12_with_ecdsa_key() {
    let temp = tempdir().unwrap();
    let caroot = temp.path().join("ca");
    command(&caroot, temp.path())
        .args([
            "--install",
            "--install-cn",
            "PKCS12 Root",
            "--install-o",
            "PKCS12 Test",
        ])
        .assert()
        .success();
    command(&caroot, temp.path())
        .args([
            "--ecdsa",
            "--pkcs12",
            "--p12-file",
            "bundle.p12",
            "p12.example.test",
        ])
        .assert()
        .success();

    let bundle = fs::read(temp.path().join("bundle.p12")).unwrap();
    let key_store = KeyStore::from_pkcs12(&bundle, "changeit", Pkcs12ImportPolicy::Strict).unwrap();
    let (_, key_chain) = key_store.private_key_chain().unwrap();
    assert_eq!(key_chain.certs().len(), 2);
    let (_, leaf) = X509Certificate::from_der(key_chain.certs()[0].as_der()).unwrap();
    let (_, root) = X509Certificate::from_der(key_chain.certs()[1].as_der()).unwrap();
    assert_eq!(leaf.subject().iter().count(), 0);
    assert_eq!(root.subject().iter().count(), 2);
    assert_eq!(leaf.subject().iter_common_name().count(), 0);
    assert_eq!(leaf.subject().iter_organization().count(), 0);
    assert_eq!(leaf.subject().iter_organizational_unit().count(), 0);
    assert_eq!(
        root.subject()
            .iter_organization()
            .next()
            .unwrap()
            .as_str()
            .unwrap(),
        "PKCS12 Test"
    );
    assert_eq!(root.subject().iter_organizational_unit().count(), 0);

    const PBES2_OID: &[u8] = &[
        0x06, 0x09, 0x2a, 0x86, 0x48, 0x86, 0xf7, 0x0d, 0x01, 0x05, 0x0d,
    ];
    const AES_256_CBC_OID: &[u8] = &[
        0x06, 0x09, 0x60, 0x86, 0x48, 0x01, 0x65, 0x03, 0x04, 0x01, 0x2a,
    ];
    assert!(
        bundle
            .windows(PBES2_OID.len())
            .any(|window| window == PBES2_OID)
    );
    assert!(
        bundle
            .windows(AES_256_CBC_OID.len())
            .any(|window| window == AES_256_CBC_OID)
    );
}

#[test]
fn generates_uri_only_certificate_with_safe_default_paths() {
    let temp = tempdir().unwrap();
    let caroot = temp.path().join("ca");
    install_ca(&caroot, temp.path(), "URI Test Root CA");
    command(&caroot, temp.path())
        .arg("https://uri.example.test/path")
        .assert()
        .success();

    assert!(temp.path().join("uri.example.test.pem").is_file());
    assert!(temp.path().join("uri.example.test-key.pem").is_file());
}

#[test]
fn rejects_a_mismatched_ca_certificate_and_private_key() {
    let temp = tempdir().unwrap();
    let caroot_a = temp.path().join("ca-a");
    let caroot_b = temp.path().join("ca-b");

    install_ca(&caroot_a, temp.path(), "Root CA A");
    install_ca(&caroot_b, temp.path(), "Root CA B");
    command(&caroot_a, temp.path())
        .arg("a.example.test")
        .assert()
        .success();
    command(&caroot_b, temp.path())
        .arg("b.example.test")
        .assert()
        .success();

    fs::remove_file(caroot_a.join("rootCA-key.pem")).unwrap();
    fs::copy(
        caroot_b.join("rootCA-key.pem"),
        caroot_a.join("rootCA-key.pem"),
    )
    .unwrap();

    command(&caroot_a, temp.path())
        .arg("mismatch.example.test")
        .assert()
        .failure()
        .stderr(predicates::str::contains(
            "the CA certificate and private key do not match",
        ));
}

#[test]
fn uninstall_does_not_create_a_new_ca() {
    let temp = tempdir().unwrap();
    let caroot = temp.path().join("missing-ca");

    command(&caroot, temp.path())
        .arg("--uninstall")
        .assert()
        .success()
        .stderr(predicates::str::contains("nothing to uninstall"));

    assert!(!caroot.exists());
}

#[test]
fn new_ca_requires_identity_and_a_separate_install_step() {
    let temp = tempdir().unwrap();
    let missing_ca = temp.path().join("missing-ca");

    command(&missing_ca, temp.path())
        .arg("example.test")
        .assert()
        .failure()
        .stderr(predicates::str::contains(
            "create it with --install, --install-cn and --install-o",
        ));
    command(&missing_ca, temp.path())
        .arg("--install")
        .assert()
        .failure()
        .stderr(predicates::str::contains(
            "--install-cn and --install-o are required",
        ));
    command(&missing_ca, temp.path())
        .args(["--install", "--install-cn", "Incomplete Root"])
        .assert()
        .failure()
        .stderr(predicates::str::contains(
            "--install-cn and --install-o are required",
        ));
    command(&missing_ca, temp.path())
        .args(["--install", "--install-o", "Incomplete Org"])
        .assert()
        .failure()
        .stderr(predicates::str::contains(
            "--install-cn and --install-o are required",
        ));
    command(&missing_ca, temp.path())
        .args([
            "--install",
            "--install-cn",
            "Combined Root",
            "--install-o",
            "Combined Org",
            "example.test",
        ])
        .assert()
        .failure()
        .stderr(predicates::str::contains(
            "can't issue a certificate while creating the local CA",
        ));
    command(&missing_ca, temp.path())
        .args([
            "--install",
            "--install-cn",
            "Combined Root",
            "--install-o",
            "Combined Org",
            "--issue-cn",
            "example.test",
        ])
        .assert()
        .failure()
        .stderr(predicates::str::contains(
            "can't issue a certificate while creating the local CA",
        ));
    command(&missing_ca, temp.path())
        .args([
            "--install",
            "--install-cn",
            "Combined Root",
            "--install-o",
            "Combined Org",
            "--csr",
            "request.csr",
        ])
        .assert()
        .failure()
        .stderr(predicates::str::contains(
            "can't combine --csr with --install",
        ));
    assert!(!missing_ca.join("rootCA.pem").exists());

    install_ca(&missing_ca, temp.path(), "Complete Root");
    command(&missing_ca, temp.path())
        .arg("--install")
        .assert()
        .success();
}

#[test]
fn csr_subject_public_key_and_raw_extensions_are_preserved() {
    let temp = tempdir().unwrap();
    let caroot = temp.path().join("ca");
    let mut rng = rand::rng();
    let key = SigningKey::generate_from_rng(&mut rng);
    let subject = Name::from_str("CN=csr.example.test,O=CSR Test").unwrap();
    let mut builder = RequestBuilder::new(subject).unwrap();
    builder
        .add_extension(&SubjectAltName(vec![
            GeneralName::DnsName(Ia5String::new(b"csr.example.test").unwrap()),
            GeneralName::from(IpAddr::V4(Ipv4Addr::new(10, 0, 0, 1))),
        ]))
        .unwrap();
    let custom_oid: ObjectIdentifier = "1.2.3.4".parse().unwrap();
    builder
        .add_extension(Extension {
            extn_id: custom_oid,
            critical: true,
            extn_value: OctetString::new(vec![0x04, 0x03, b'f', b'o', b'o']).unwrap(),
        })
        .unwrap();
    let csr = builder.build::<_, p384::ecdsa::DerSignature>(&key).unwrap();
    fs::write(
        temp.path().join("request.csr"),
        csr.to_pem(LineEnding::LF).unwrap(),
    )
    .unwrap();

    install_ca(&caroot, temp.path(), "CSR Test Root CA");
    command(&caroot, temp.path())
        .args([
            "--csr",
            "request.csr",
            "--cert-file",
            "csr-cert.pem",
            "--life-cycle",
            "7200",
        ])
        .assert()
        .success();

    let cert_der = pem::parse(fs::read(temp.path().join("csr-cert.pem")).unwrap())
        .unwrap()
        .contents()
        .to_vec();
    let (_, cert) = X509Certificate::from_der(&cert_der).unwrap();
    let custom = cert
        .iter_extensions()
        .find(|extension| extension.oid.to_id_string() == "1.2.3.4")
        .unwrap();
    assert!(custom.critical);
    assert_eq!(custom.value, [0x04, 0x03, b'f', b'o', b'o']);
    assert!(matches!(
        custom.parsed_extension(),
        ParsedExtension::UnsupportedExtension { .. }
    ));
    assert_eq!(
        cert.public_key().subject_public_key.data.as_ref(),
        key.verifying_key().to_sec1_point(false).as_bytes()
    );
    assert_eq!(
        cert.validity().not_after.timestamp() - cert.validity().not_before.timestamp(),
        7200
    );
}
