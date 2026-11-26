[English](README.md) | [简体中文](README_ZH.md)

# mkcert

`mkcert` is a command-line tool for creating a local certificate authority (CA) and locally trusted development certificates. This Rust rewrite uses ECDSA P-384 for both the root CA and certificates issued by default.

Forked and modified from [FiloSottile/mkcert](https://github.com/FiloSottile/mkcert).

> [!WARNING]
> `rootCA-key.pem` can issue certificates trusted by every device on which the local CA is installed. Never share this file.

## Downloads

The rolling [`Latest`](https://github.com/Joey-Kot/mkcert/releases/tag/Latest) release is replaced after every successful build from `main`.

| Platform | Architecture | Package | Hash |
| --- | --- | --- | --- |
| Linux | x86_64 | [Download](https://github.com/Joey-Kot/mkcert/releases/download/Latest/mkcert-linux-x86_64.tar.gz) | [sha256](https://github.com/Joey-Kot/mkcert/releases/download/Latest/mkcert-linux-x86_64.tar.gz.sha256) |
| Linux | arm64 | [Download](https://github.com/Joey-Kot/mkcert/releases/download/Latest/mkcert-linux-arm64.tar.gz) | [sha256](https://github.com/Joey-Kot/mkcert/releases/download/Latest/mkcert-linux-arm64.tar.gz.sha256) |
| Windows | x86_64 | [Download](https://github.com/Joey-Kot/mkcert/releases/download/Latest/mkcert-windows-x86_64.zip) | [sha256](https://github.com/Joey-Kot/mkcert/releases/download/Latest/mkcert-windows-x86_64.zip.sha256) |
| Windows | arm64 | [Download](https://github.com/Joey-Kot/mkcert/releases/download/Latest/mkcert-windows-arm64.zip) | [sha256](https://github.com/Joey-Kot/mkcert/releases/download/Latest/mkcert-windows-arm64.zip.sha256) |
| macOS | x86_64 | [Download](https://github.com/Joey-Kot/mkcert/releases/download/Latest/mkcert-macos-x86_64.zip) | [sha256](https://github.com/Joey-Kot/mkcert/releases/download/Latest/mkcert-macos-x86_64.zip.sha256) |
| macOS | arm64 | [Download](https://github.com/Joey-Kot/mkcert/releases/download/Latest/mkcert-macos-arm64.zip) | [sha256](https://github.com/Joey-Kot/mkcert/releases/download/Latest/mkcert-macos-arm64.zip.sha256) |

Verify a downloaded package before extracting it.

Linux:

```console
sha256sum --check mkcert-linux-x86_64.tar.gz.sha256
```

macOS:

```console
shasum -a 256 --check mkcert-macos-arm64.zip.sha256
```

Windows PowerShell:

```powershell
$expected = (Get-Content .\mkcert-windows-x86_64.zip.sha256).Split()[0]
$actual = (Get-FileHash .\mkcert-windows-x86_64.zip -Algorithm SHA256).Hash.ToLowerInvariant()
$actual -eq $expected
```

Each archive contains the executable, `README.md`, `README_ZH.md`, `LICENSE`, `NOTICE`, `AUTHORS`, `THIRD_PARTY_LICENSES.md`, and the deduplicated third-party license texts.

## How to use

All options start with `--` and must appear before certificate names. Run `mkcert --help` for the complete command-line help.

### Install the local CA

Create the local CA and install it into the detected trust stores. `--install-cn` and `--install-o` are required when the CA is first created; `--install-ou` is optional:

```console
mkcert --install \
  --install-cn "Local Development CA" \
  --install-o "Example Organization" \
  --install-ou "Development"
```

The CN and O are written to the CA certificate. An omitted `--install-ou` field is not included. These options only affect creation of a new CA in `CAROOT`; after the CA exists, subsequent commands do not need them.

When creating a new CA, certificate issuance must be a separate step. After the CA has been created and installed, run another command to issue a certificate:

```console
mkcert localhost 127.0.0.1 ::1
```

### Generate a certificate

The active `CAROOT` must already contain a CA created with `mkcert --install`.

Generate a certificate for one DNS name:

```console
mkcert example.test
```

This creates `example.test.pem` and `example.test-key.pem` in the current directory.

Set the issued certificate validity in seconds:

```console
mkcert --life-cycle 86400 example.test
```

`--life-cycle` accepts a positive integer up to `946080000` seconds (30 years). If it is omitted, issued certificates remain valid for 30 years. This option never changes the 30-year validity of the local root CA.

Set the CN, O, and OU of the issued certificate:

```console
mkcert \
  --issue-cn "service.example.test" \
  --issue-o "Example Organization" \
  --issue-ou "Web Team" \
  example.test
```

Each field is optional. An omitted `--issue-cn`, `--issue-o`, or `--issue-ou` field is not included in the issued certificate. The host arguments are still written to the Subject Alternative Name extension.

Generate one certificate containing multiple DNS names, wildcards, IPv4 addresses, and IPv6 addresses:

```console
mkcert example.test "*.example.test" localhost 127.0.0.1 ::1
```

Generate a certificate containing email and URI Subject Alternative Names:

```console
mkcert user@example.test https://example.test
```

Internationalized domain names are converted to their ASCII representation automatically.

### Select output paths

```console
mkcert --cert-file ./certs/example.pem --key-file ./certs/example-key.pem example.test
```

Set the same path for `--cert-file` and `--key-file` to write the certificate and private key into one PEM file:

```console
mkcert --cert-file ./certs/example-combined.pem --key-file ./certs/example-combined.pem example.test
```

### Generate a client certificate

```console
mkcert --client --cert-file client.pem --key-file client-key.pem client.example.test
```

The generated certificate includes the client authentication extended key usage. If DNS, IP, or URI names are present, it also includes server authentication.

### Generate a PKCS#12 bundle

```console
mkcert --pkcs12 --p12-file example.p12 example.test
```

The `.p12` file contains the certificate, private key, and local CA certificate. It uses PBES2, PBKDF2, AES-256-CBC, and HMAC-SHA256; its compatibility password is `changeit`.

### Sign an existing CSR

Create a CSR with OpenSSL and sign it with the local CA:

```console
openssl req -new -newkey ec \
  -pkeyopt ec_paramgen_curve:secp384r1 \
  -nodes \
  -keyout request-key.pem \
  -out request.csr \
  -subj "/CN=csr.example.test" \
  -addext "subjectAltName=DNS:csr.example.test,IP:127.0.0.1"

mkcert --csr request.csr --cert-file request-cert.pem
```

`--csr` preserves the CSR public key and requested extensions. It can only be combined with `--cert-file` and `--life-cycle`; create and install the local CA before signing a CSR.

### Choose the CA directory

Print the active CA directory:

```console
mkcert --caroot
```

Use a separate CA on Linux or macOS:

```console
CAROOT="$HOME/.local/share/mkcert-project-a" mkcert --install \
  --install-cn "Project A Local CA" \
  --install-o "Example Organization"
```

Use a separate CA in Windows PowerShell:

```powershell
$env:CAROOT = "$HOME\mkcert-project-a"
mkcert --install --install-cn "Project A Local CA" --install-o "Example Organization"
```

The directory contains `rootCA.pem` and `rootCA-key.pem`. The CA certificate may be distributed to devices that need to trust it; the CA private key must remain secret.

### Choose trust stores

By default, supported trust stores are detected automatically. Set `TRUST_STORES` to a comma-separated subset of `system`, `nss`, and `java`:

```console
TRUST_STORES=system,nss mkcert --install \
  --install-cn "Local Development CA" \
  --install-o "Example Organization"
```

Windows PowerShell:

```powershell
$env:TRUST_STORES = "system,nss"
mkcert --install --install-cn "Local Development CA" --install-o "Example Organization"
```

### Remove the CA from trust stores

```console
mkcert --uninstall
```

This removes the local CA from enabled trust stores but does not delete the CA files from `CAROOT`.

### Show help and version

```console
mkcert --help
mkcert --version
```

`--ecdsa` explicitly selects ECDSA P-384, which is already the default.

## Shell completion

With `mkcert` on your `PATH`, run the command for your shell to enable completion in the current session.

| Shell | Command |
| --- | --- |
| Bash | `source <(mkcert --completion bash)` |
| Zsh | `source <(mkcert --completion zsh)` |
| Fish | `mkcert --completion fish \| source` |
| PowerShell | `mkcert --completion powershell \| Out-String \| Invoke-Expression` |
| Elvish | `eval (mkcert --completion elvish \| slurp)` |

If Zsh completion has yet to be initialized, run `autoload -Uz compinit && compinit` first. For future sessions, add the corresponding command to your shell startup configuration.

Completion includes double-dash options, boolean values after `=`, file paths, and common local host names.

## Architecture

```mermaid
flowchart TD
    CLI["Command line and environment<br/>arguments, CAROOT, TRUST_STORES"] --> Parser["CLI parser and validation"]
    Parser --> CA["CA lifecycle<br/>load existing or create during installation"]
    CA --> Root["ECDSA P-384 root CA<br/>rootCA.pem + rootCA-key.pem"]

    Parser --> Route{"Issuance mode"}
    Route --> Names["Names and options<br/>DNS, IP, email, URI"]
    Route --> CSR["Existing CSR<br/>verify signature and read extensions"]
    Names --> Issue["Certificate builder<br/>new ECDSA P-384 leaf key"]
    CSR --> IssueCSR["Certificate builder<br/>preserved CSR public key"]
    Root --> Issue
    Root --> IssueCSR
    Issue --> PEM["PEM certificate and PKCS#8 private key"]
    Issue --> P12["PKCS#12 bundle"]
    IssueCSR --> Signed["Signed PEM certificate"]

    Parser --> Trust["Trust-store coordinator"]
    Root --> Trust
    Trust --> System["System trust store<br/>Linux, macOS, Windows"]
    Trust --> NSS["NSS databases<br/>Firefox, Chrome/Chromium"]
    Trust --> Java["Java cacerts"]
```

The root CA and newly generated leaf certificates use ECDSA P-384. Certificate requests keep their own public key, while the resulting certificate is signed by the P-384 root CA. Platform-specific trust-store implementations are selected at compile time, with optional NSS and Java integrations detected at runtime.

## Requirements

Prebuilt packages do not require a Rust installation. Supported release targets are Linux, macOS, and Windows on x86_64 and arm64.

- Installing or removing a system CA may require administrator privileges.

- Linux system-store integration requires a supported CA directory and its corresponding update command, such as `update-ca-certificates`, `update-ca-trust`, or `trust`.

- Firefox and Chromium-family NSS integration requires `certutil`. Install it with `apt install libnss3-tools`, `dnf install nss-tools`, `pacman -S nss`, `zypper install mozilla-nss-tools`, or `brew install nss`, as appropriate for the platform.

- Java trust-store integration requires `JAVA_HOME`, a usable `keytool`, and a discoverable `cacerts` file.

- Building from source requires Rust 1.99.1, Cargo, Git, and the native linker/toolchain for the target platform.

`mkcert` is intended for local development only. It does not issue publicly trusted certificates and should not be used as a production CA.

## Build from source

```console
git clone https://github.com/Joey-Kot/mkcert.git
cd mkcert
rustup toolchain install 1.99.1
cargo +1.99.1 build --release --locked
cargo +1.99.1 test --all-targets --locked
```

The executable is written to `target/release/mkcert` on Linux and macOS, or `target\release\mkcert.exe` on Windows.

The project toolchain is pinned to Rust 1.99.1. The release workflow uses the same version and builds these targets:

| Platform | Architecture | Rust target |
| --- | --- | --- |
| Linux | x86_64 | `x86_64-unknown-linux-gnu` |
| Linux | arm64 | `aarch64-unknown-linux-gnu` |
| Windows | x86_64 | `x86_64-pc-windows-msvc` |
| Windows | arm64 | `aarch64-pc-windows-msvc` |
| macOS | x86_64 | `x86_64-apple-darwin` |
| macOS | arm64 | `aarch64-apple-darwin` |

## License

This project is licensed under the [MIT License](LICENSE). See [NOTICE](NOTICE) for project attribution.

The upstream mkcert BSD-3-Clause notice is preserved in [THIRD_PARTY_LICENSES/mkcert-upstream-BSD-3-Clause.txt](THIRD_PARTY_LICENSES/mkcert-upstream-BSD-3-Clause.txt). Rust dependency licenses are listed in [THIRD_PARTY_LICENSES.md](THIRD_PARTY_LICENSES.md), with deduplicated license texts stored in [THIRD_PARTY_LICENSES](THIRD_PARTY_LICENSES/).
