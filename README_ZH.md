[English](README.md) | [简体中文](README_ZH.md)

# mkcert

`mkcert` 是一个命令行工具，用于创建本地证书颁发机构（CA）和受本机信任的开发证书。这个 Rust 重写版本的根 CA 和默认签发证书均使用 ECDSA P-384。

本项目 fork 并修改自 [FiloSottile/mkcert](https://github.com/FiloSottile/mkcert)。

> [!WARNING]
> `rootCA-key.pem` 能够签发被所有已安装该本地 CA 的设备所信任的证书。请勿分享此文件。

## 下载

滚动更新的 [`Latest`](https://github.com/Joey-Kot/mkcert/releases/tag/Latest) Release 会在每次从 `main` 分支成功构建后被覆盖。

| 平台 | 架构 | 安装包 | 哈希 |
| --- | --- | --- | --- |
| Linux | x86_64 | [下载](https://github.com/Joey-Kot/mkcert/releases/download/Latest/mkcert-linux-x86_64.tar.gz) | [sha256](https://github.com/Joey-Kot/mkcert/releases/download/Latest/mkcert-linux-x86_64.tar.gz.sha256) |
| Linux | arm64 | [下载](https://github.com/Joey-Kot/mkcert/releases/download/Latest/mkcert-linux-arm64.tar.gz) | [sha256](https://github.com/Joey-Kot/mkcert/releases/download/Latest/mkcert-linux-arm64.tar.gz.sha256) |
| Windows | x86_64 | [下载](https://github.com/Joey-Kot/mkcert/releases/download/Latest/mkcert-windows-x86_64.zip) | [sha256](https://github.com/Joey-Kot/mkcert/releases/download/Latest/mkcert-windows-x86_64.zip.sha256) |
| Windows | arm64 | [下载](https://github.com/Joey-Kot/mkcert/releases/download/Latest/mkcert-windows-arm64.zip) | [sha256](https://github.com/Joey-Kot/mkcert/releases/download/Latest/mkcert-windows-arm64.zip.sha256) |
| macOS | x86_64 | [下载](https://github.com/Joey-Kot/mkcert/releases/download/Latest/mkcert-macos-x86_64.zip) | [sha256](https://github.com/Joey-Kot/mkcert/releases/download/Latest/mkcert-macos-x86_64.zip.sha256) |
| macOS | arm64 | [下载](https://github.com/Joey-Kot/mkcert/releases/download/Latest/mkcert-macos-arm64.zip) | [sha256](https://github.com/Joey-Kot/mkcert/releases/download/Latest/mkcert-macos-arm64.zip.sha256) |

请在解压前验证下载文件。

Linux：

```console
sha256sum --check mkcert-linux-x86_64.tar.gz.sha256
```

macOS：

```console
shasum -a 256 --check mkcert-macos-arm64.zip.sha256
```

Windows PowerShell：

```powershell
$expected = (Get-Content .\mkcert-windows-x86_64.zip.sha256).Split()[0]
$actual = (Get-FileHash .\mkcert-windows-x86_64.zip -Algorithm SHA256).Hash.ToLowerInvariant()
$actual -eq $expected
```

每个压缩包均包含可执行文件、`README.md`、`README_ZH.md`、`LICENSE`、`NOTICE`、`AUTHORS`、`THIRD_PARTY_LICENSES.md` 和去重后的第三方许可证文本。

## 使用方法

所有选项均以 `--` 开头，并且必须放在证书名称之前。运行 `mkcert --help` 可查看完整的命令行帮助。

### 安装本地 CA

创建本地 CA，并将其安装到检测到的信任库中。首次创建 CA 时必须提供 `--install-cn` 和 `--install-o`，`--install-ou` 为可选项：

```console
mkcert --install \
  --install-cn "本地开发 CA" \
  --install-o "示例组织" \
  --install-ou "开发部门"
```

CN 和 O 会写入 CA 证书；未提供 `--install-ou` 时，OU 不会写入。这些参数只影响 `CAROOT` 中新 CA 的创建；CA 创建后，后续命令不需要再次提供。

首次创建 CA 时，签发证书必须作为独立步骤执行。创建并安装 CA 后，再运行一条命令签发证书：

```console
mkcert localhost 127.0.0.1 ::1
```

### 生成证书

当前 `CAROOT` 中必须已存在通过 `mkcert --install` 创建的 CA。

为单个域名生成证书：

```console
mkcert example.test
```

该命令会在当前目录中生成 `example.test.pem` 和 `example.test-key.pem`。

可以按秒指定所签发证书的有效期：

```console
mkcert --life-cycle 86400 example.test
```

`--life-cycle` 接受大于零且不超过 `946080000` 的整数（最长 30 年）。未指定时，所签发证书的有效期仍为 30 年。该参数不会改变本地根 CA 固定的 30 年有效期。

可以指定所签发证书的 CN、O 和 OU：

```console
mkcert \
  --issue-cn "service.example.test" \
  --issue-o "示例组织" \
  --issue-ou "Web 团队" \
  example.test
```

三个字段均为可选项。未提供 `--issue-cn`、`--issue-o` 或 `--issue-ou` 时，对应字段不会写入所签发的证书。命令末尾的主机名仍会写入主题备用名称（SAN）扩展。

生成一张包含多个域名、通配符域名、IPv4 地址和 IPv6 地址的证书：

```console
mkcert example.test "*.example.test" localhost 127.0.0.1 ::1
```

生成包含电子邮件地址和 URI 主题备用名称的证书：

```console
mkcert user@example.test https://example.test
```

国际化域名会自动转换为 ASCII 表示形式。

### 指定输出路径

```console
mkcert --cert-file ./certs/example.pem --key-file ./certs/example-key.pem example.test
```

将 `--cert-file` 和 `--key-file` 设置为同一路径，可以把证书和私钥写入同一个 PEM 文件：

```console
mkcert --cert-file ./certs/example-combined.pem --key-file ./certs/example-combined.pem example.test
```

### 生成客户端证书

```console
mkcert --client --cert-file client.pem --key-file client-key.pem client.example.test
```

生成的证书包含客户端身份验证扩展密钥用途。如果证书中包含域名、IP 地址或 URI，还会包含服务器身份验证用途。

### 生成 PKCS#12 文件

```console
mkcert --pkcs12 --p12-file example.p12 example.test
```

`.p12` 文件包含证书、私钥和本地 CA 证书，使用 PBES2、PBKDF2、AES-256-CBC 和 HMAC-SHA256，其兼容密码为 `changeit`。

### 签署已有 CSR

使用 OpenSSL 创建 CSR，然后通过本地 CA 签署：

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

`--csr` 会保留 CSR 中的公钥和请求扩展。该选项只能与 `--cert-file` 和 `--life-cycle` 组合使用；签署 CSR 前必须先创建并安装本地 CA。

### 选择 CA 目录

显示当前使用的 CA 目录：

```console
mkcert --caroot
```

在 Linux 或 macOS 上使用独立 CA：

```console
CAROOT="$HOME/.local/share/mkcert-project-a" mkcert --install \
  --install-cn "项目 A 本地 CA" \
  --install-o "示例组织"
```

在 Windows PowerShell 中使用独立 CA：

```powershell
$env:CAROOT = "$HOME\mkcert-project-a"
mkcert --install --install-cn "项目 A 本地 CA" --install-o "示例组织"
```

该目录包含 `rootCA.pem` 和 `rootCA-key.pem`。可以将 CA 证书分发给需要信任它的设备，但 CA 私钥必须保密。

### 选择信任库

默认情况下，程序会自动检测支持的信任库。将 `TRUST_STORES` 设置为以逗号分隔的 `system`、`nss` 和 `java` 子集，可以限制要操作的信任库：

```console
TRUST_STORES=system,nss mkcert --install \
  --install-cn "本地开发 CA" \
  --install-o "示例组织"
```

Windows PowerShell：

```powershell
$env:TRUST_STORES = "system,nss"
mkcert --install --install-cn "本地开发 CA" --install-o "示例组织"
```

### 从信任库中移除 CA

```console
mkcert --uninstall
```

该命令会从已启用的信任库中移除本地 CA，但不会删除 `CAROOT` 中的 CA 文件。

### 显示帮助和版本

```console
mkcert --help
mkcert --version
```

`--ecdsa` 会显式选择 ECDSA P-384，而这已经是默认算法。

## Shell 补全

将 `mkcert` 放入 `PATH` 后，在对应 Shell 里运行命令即可为当前会话启用补全。

| Shell | 启用命令 |
| --- | --- |
| Bash | `source <(mkcert --completion bash)` |
| Zsh | `source <(mkcert --completion zsh)` |
| Fish | `mkcert --completion fish \| source` |
| PowerShell | `mkcert --completion powershell \| Out-String \| Invoke-Expression` |
| Elvish | `eval (mkcert --completion elvish \| slurp)` |

如果 Zsh 尚未初始化补全，先运行 `autoload -Uz compinit && compinit`。要在新会话中自动启用，把对应命令加到 Shell 的启动配置。

补全包括双横线选项、`=` 后的布尔值、文件路径和常用本地主机名。

## 架构

```mermaid
flowchart TD
    CLI["命令行和环境变量<br/>参数、CAROOT、TRUST_STORES"] --> Parser["命令行解析与校验"]
    Parser --> CA["CA 生命周期<br/>加载现有 CA，或在安装时创建"]
    CA --> Root["ECDSA P-384 根 CA<br/>rootCA.pem + rootCA-key.pem"]

    Parser --> Route{"签发模式"}
    Route --> Names["名称和选项<br/>域名、IP、电子邮件、URI"]
    Route --> CSR["已有 CSR<br/>验证签名并读取扩展"]
    Names --> Issue["证书构建器<br/>生成 ECDSA P-384 叶证书密钥"]
    CSR --> IssueCSR["证书构建器<br/>保留 CSR 公钥"]
    Root --> Issue
    Root --> IssueCSR
    Issue --> PEM["PEM 证书和 PKCS#8 私钥"]
    Issue --> P12["PKCS#12 文件"]
    IssueCSR --> Signed["已签署的 PEM 证书"]

    Parser --> Trust["信任库协调器"]
    Root --> Trust
    Trust --> System["系统信任库<br/>Linux、macOS、Windows"]
    Trust --> NSS["NSS 数据库<br/>Firefox、Chrome/Chromium"]
    Trust --> Java["Java cacerts"]
```

根 CA 和新生成的叶证书均使用 ECDSA P-384。通过 CSR 签发时会保留 CSR 自带的公钥，生成的证书仍由 P-384 根 CA 签署。各平台的系统信任库实现在编译时选择，可选的 NSS 和 Java 集成则在运行时检测。

## 环境要求

使用预编译包不需要安装 Rust。Release 支持 Linux、macOS 和 Windows 的 x86_64 与 arm64 架构。

- 安装或移除系统 CA 可能需要管理员权限。

- Linux 系统信任库集成需要受支持的 CA 目录及其对应的更新命令，例如 `update-ca-certificates`、`update-ca-trust` 或 `trust`。

- Firefox 和 Chromium 系浏览器的 NSS 集成需要 `certutil`。请根据平台使用 `apt install libnss3-tools`、`dnf install nss-tools`、`pacman -S nss`、`zypper install mozilla-nss-tools` 或 `brew install nss` 安装。

- Java 信任库集成需要设置 `JAVA_HOME`，并提供可用的 `keytool` 和能够检测到的 `cacerts` 文件。

- 从源码构建需要 Rust 1.99.1、Cargo、Git，以及目标平台对应的本地链接器或工具链。

`mkcert` 仅用于本地开发。它不会签发受公共信任的证书，不应作为生产环境 CA 使用。

## 从源码构建

```console
git clone https://github.com/Joey-Kot/mkcert.git
cd mkcert
rustup toolchain install 1.99.1
cargo +1.99.1 build --release --locked
cargo +1.99.1 test --all-targets --locked
```

Linux 和 macOS 的可执行文件位于 `target/release/mkcert`，Windows 的可执行文件位于 `target\release\mkcert.exe`。

项目工具链固定为 Rust 1.99.1。Release 工作流使用同一版本，并构建以下目标：

| 平台 | 架构 | Rust 目标 |
| --- | --- | --- |
| Linux | x86_64 | `x86_64-unknown-linux-gnu` |
| Linux | arm64 | `aarch64-unknown-linux-gnu` |
| Windows | x86_64 | `x86_64-pc-windows-msvc` |
| Windows | arm64 | `aarch64-pc-windows-msvc` |
| macOS | x86_64 | `x86_64-apple-darwin` |
| macOS | arm64 | `aarch64-apple-darwin` |

## 许可证

本项目采用 [MIT 许可证](LICENSE)。项目归属信息请参阅 [NOTICE](NOTICE)。

上游 mkcert 的 BSD-3-Clause 许可声明保存在 [THIRD_PARTY_LICENSES/mkcert-upstream-BSD-3-Clause.txt](THIRD_PARTY_LICENSES/mkcert-upstream-BSD-3-Clause.txt) 中。Rust 依赖许可证列于 [THIRD_PARTY_LICENSES.md](THIRD_PARTY_LICENSES.md)，去重后的许可证文本存放在 [THIRD_PARTY_LICENSES](THIRD_PARTY_LICENSES/) 目录中。
