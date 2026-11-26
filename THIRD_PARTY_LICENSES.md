# Third-party licenses

This inventory covers the ordinary and build-time Rust dependencies reachable
from the six release targets listed in `README.md`. Test-only dependencies are
not included in release archives.

License files copied from Cargo registry packages are de-duplicated by SHA-256
content hash. Their filenames use the first 16 hexadecimal characters of the
source file hash, so one stored text can be referenced by multiple packages.

## Upstream project

This Rust implementation is derived from
[FiloSottile/mkcert](https://github.com/FiloSottile/mkcert). The upstream
BSD-3-Clause license is preserved in
[mkcert-upstream-BSD-3-Clause.txt](THIRD_PARTY_LICENSES/mkcert-upstream-BSD-3-Clause.txt).

## Rust dependencies

| Package | Version | Declared license | Included license files |
| --- | --- | --- | --- |
| [aead](https://crates.io/crates/aead/0.6.1) | 0.6.1 | MIT OR Apache-2.0 | [33b32a251d445c5c](THIRD_PARTY_LICENSES/33b32a251d445c5c.txt)<br>[b1cf9a3333ca7815](THIRD_PARTY_LICENSES/b1cf9a3333ca7815.txt) |
| [aes](https://crates.io/crates/aes/0.9.2) | 0.9.2 | MIT OR Apache-2.0 | [25f77efa393854f7](THIRD_PARTY_LICENSES/25f77efa393854f7.txt)<br>[a9040321c3712d8f](THIRD_PARTY_LICENSES/a9040321c3712d8f.txt) |
| [aes-gcm](https://crates.io/crates/aes-gcm/0.11.0) | 0.11.0 | Apache-2.0 OR MIT | [a9040321c3712d8f](THIRD_PARTY_LICENSES/a9040321c3712d8f.txt)<br>[b8c6939380a400f5](THIRD_PARTY_LICENSES/b8c6939380a400f5.txt) |
| [aho-corasick](https://crates.io/crates/aho-corasick/1.1.5) | 1.1.5 | Unlicense OR MIT | [01c266bced4a434d](THIRD_PARTY_LICENSES/01c266bced4a434d.txt)<br>[0f96a83840e146e4](THIRD_PARTY_LICENSES/0f96a83840e146e4.txt)<br>[7e12e5df4bae12cb](THIRD_PARTY_LICENSES/7e12e5df4bae12cb.txt) |
| [anstyle](https://crates.io/crates/anstyle/1.0.14) | 1.0.14 | MIT OR Apache-2.0 | [6efb0476a1cc0850](THIRD_PARTY_LICENSES/6efb0476a1cc0850.txt)<br>[c6596eb7be8581c1](THIRD_PARTY_LICENSES/c6596eb7be8581c1.txt) |
| [anyhow](https://crates.io/crates/anyhow/1.0.104) | 1.0.104 | MIT OR Apache-2.0 | [23f18e03dc49df91](THIRD_PARTY_LICENSES/23f18e03dc49df91.txt)<br>[62c7a1e35f564068](THIRD_PARTY_LICENSES/62c7a1e35f564068.txt) |
| [asn1-rs](https://crates.io/crates/asn1-rs/0.7.2) | 0.7.2 | MIT OR Apache-2.0 | [a5c61b93b6ee1d10](THIRD_PARTY_LICENSES/a5c61b93b6ee1d10.txt)<br>[a60eea8175145316](THIRD_PARTY_LICENSES/a60eea8175145316.txt) |
| [asn1-rs-derive](https://crates.io/crates/asn1-rs-derive/0.6.0) | 0.6.0 | MIT OR Apache-2.0 | [a5c61b93b6ee1d10](THIRD_PARTY_LICENSES/a5c61b93b6ee1d10.txt)<br>[a60eea8175145316](THIRD_PARTY_LICENSES/a60eea8175145316.txt) |
| [asn1-rs-impl](https://crates.io/crates/asn1-rs-impl/0.2.0) | 0.2.0 | MIT/Apache-2.0 | [a5c61b93b6ee1d10](THIRD_PARTY_LICENSES/a5c61b93b6ee1d10.txt)<br>[a60eea8175145316](THIRD_PARTY_LICENSES/a60eea8175145316.txt) |
| [autocfg](https://crates.io/crates/autocfg/1.5.1) | 1.5.1 | Apache-2.0 OR MIT | [27995d58ad5c1145](THIRD_PARTY_LICENSES/27995d58ad5c1145.txt)<br>[a60eea8175145316](THIRD_PARTY_LICENSES/a60eea8175145316.txt) |
| [base16ct](https://crates.io/crates/base16ct/1.0.0) | 1.0.0 | Apache-2.0 OR MIT | [54fb6dfe99a6906f](THIRD_PARTY_LICENSES/54fb6dfe99a6906f.txt)<br>[a9040321c3712d8f](THIRD_PARTY_LICENSES/a9040321c3712d8f.txt) |
| [base64](https://crates.io/crates/base64/0.22.1) | 0.22.1 | MIT OR Apache-2.0 | [0dd882e53de11566](THIRD_PARTY_LICENSES/0dd882e53de11566.txt)<br>[a60eea8175145316](THIRD_PARTY_LICENSES/a60eea8175145316.txt) |
| [base64ct](https://crates.io/crates/base64ct/1.8.3) | 1.8.3 | Apache-2.0 OR MIT | [2d1c57bff28344b9](THIRD_PARTY_LICENSES/2d1c57bff28344b9.txt)<br>[a9040321c3712d8f](THIRD_PARTY_LICENSES/a9040321c3712d8f.txt) |
| [bitflags](https://crates.io/crates/bitflags/2.13.1) | 2.13.1 | MIT OR Apache-2.0 | [6485b8ed310d3f03](THIRD_PARTY_LICENSES/6485b8ed310d3f03.txt)<br>[a60eea8175145316](THIRD_PARTY_LICENSES/a60eea8175145316.txt) |
| [block-buffer](https://crates.io/crates/block-buffer/0.10.4) | 0.10.4 | MIT OR Apache-2.0 | [a9040321c3712d8f](THIRD_PARTY_LICENSES/a9040321c3712d8f.txt)<br>[d5c22aa3118d240e](THIRD_PARTY_LICENSES/d5c22aa3118d240e.txt) |
| [block-buffer](https://crates.io/crates/block-buffer/0.12.1) | 0.12.1 | MIT OR Apache-2.0 | [98181e7249d0c017](THIRD_PARTY_LICENSES/98181e7249d0c017.txt)<br>[a9040321c3712d8f](THIRD_PARTY_LICENSES/a9040321c3712d8f.txt) |
| [block-padding](https://crates.io/crates/block-padding/0.4.2) | 0.4.2 | MIT OR Apache-2.0 | [98181e7249d0c017](THIRD_PARTY_LICENSES/98181e7249d0c017.txt)<br>[a9040321c3712d8f](THIRD_PARTY_LICENSES/a9040321c3712d8f.txt) |
| [cbc](https://crates.io/crates/cbc/0.2.1) | 0.2.1 | MIT OR Apache-2.0 | [63af4bea227c94d0](THIRD_PARTY_LICENSES/63af4bea227c94d0.txt)<br>[a9040321c3712d8f](THIRD_PARTY_LICENSES/a9040321c3712d8f.txt) |
| [cc](https://crates.io/crates/cc/1.4.2) | 1.4.2 | MIT OR Apache-2.0 | [378f5840b258e277](THIRD_PARTY_LICENSES/378f5840b258e277.txt)<br>[a60eea8175145316](THIRD_PARTY_LICENSES/a60eea8175145316.txt) |
| [cfg-if](https://crates.io/crates/cfg-if/1.0.4) | 1.0.4 | MIT OR Apache-2.0 | [378f5840b258e277](THIRD_PARTY_LICENSES/378f5840b258e277.txt)<br>[a60eea8175145316](THIRD_PARTY_LICENSES/a60eea8175145316.txt) |
| [chacha20](https://crates.io/crates/chacha20/0.10.2) | 0.10.2 | MIT OR Apache-2.0 | [a9040321c3712d8f](THIRD_PARTY_LICENSES/a9040321c3712d8f.txt)<br>[b8c6939380a400f5](THIRD_PARTY_LICENSES/b8c6939380a400f5.txt) |
| [cipher](https://crates.io/crates/cipher/0.5.2) | 0.5.2 | MIT OR Apache-2.0 | [950d712c518a02fc](THIRD_PARTY_LICENSES/950d712c518a02fc.txt)<br>[a9040321c3712d8f](THIRD_PARTY_LICENSES/a9040321c3712d8f.txt) |
| [clap](https://crates.io/crates/clap/4.6.7) | 4.6.7 | MIT OR Apache-2.0 | [249fdb6694467dd6](THIRD_PARTY_LICENSES/249fdb6694467dd6.txt)<br>[6efb0476a1cc0850](THIRD_PARTY_LICENSES/6efb0476a1cc0850.txt) |
| [clap_builder](https://crates.io/crates/clap_builder/4.6.7) | 4.6.7 | MIT OR Apache-2.0 | [249fdb6694467dd6](THIRD_PARTY_LICENSES/249fdb6694467dd6.txt)<br>[6efb0476a1cc0850](THIRD_PARTY_LICENSES/6efb0476a1cc0850.txt) |
| [clap_complete](https://crates.io/crates/clap_complete/4.6.12) | 4.6.12 | MIT OR Apache-2.0 | [249fdb6694467dd6](THIRD_PARTY_LICENSES/249fdb6694467dd6.txt)<br>[6efb0476a1cc0850](THIRD_PARTY_LICENSES/6efb0476a1cc0850.txt) |
| [clap_derive](https://crates.io/crates/clap_derive/4.6.7) | 4.6.7 | MIT OR Apache-2.0 | [249fdb6694467dd6](THIRD_PARTY_LICENSES/249fdb6694467dd6.txt)<br>[6efb0476a1cc0850](THIRD_PARTY_LICENSES/6efb0476a1cc0850.txt) |
| [clap_lex](https://crates.io/crates/clap_lex/1.1.2) | 1.1.2 | MIT OR Apache-2.0 | [249fdb6694467dd6](THIRD_PARTY_LICENSES/249fdb6694467dd6.txt)<br>[6efb0476a1cc0850](THIRD_PARTY_LICENSES/6efb0476a1cc0850.txt) |
| [cmov](https://crates.io/crates/cmov/0.5.4) | 0.5.4 | Apache-2.0 OR MIT | [70c9d40f1f9545c3](THIRD_PARTY_LICENSES/70c9d40f1f9545c3.txt)<br>[cfc7749b96f63bd3](THIRD_PARTY_LICENSES/cfc7749b96f63bd3.txt) |
| [cms](https://crates.io/crates/cms/0.3.0-pre.1) | 0.3.0-pre.1 | Apache-2.0 OR MIT | [a9040321c3712d8f](THIRD_PARTY_LICENSES/a9040321c3712d8f.txt)<br>[ae9baa7beea91027](THIRD_PARTY_LICENSES/ae9baa7beea91027.txt) |
| [const-oid](https://crates.io/crates/const-oid/0.10.2) | 0.10.2 | Apache-2.0 OR MIT | [73b9dc2e79c73089](THIRD_PARTY_LICENSES/73b9dc2e79c73089.txt)<br>[a9040321c3712d8f](THIRD_PARTY_LICENSES/a9040321c3712d8f.txt) |
| [core-foundation](https://crates.io/crates/core-foundation/0.10.1) | 0.10.1 | MIT OR Apache-2.0 | [62065228e42caebc](THIRD_PARTY_LICENSES/62065228e42caebc.txt)<br>[a60eea8175145316](THIRD_PARTY_LICENSES/a60eea8175145316.txt) |
| [core-foundation-sys](https://crates.io/crates/core-foundation-sys/0.8.7) | 0.8.7 | MIT OR Apache-2.0 | [62065228e42caebc](THIRD_PARTY_LICENSES/62065228e42caebc.txt)<br>[a60eea8175145316](THIRD_PARTY_LICENSES/a60eea8175145316.txt) |
| [cpubits](https://crates.io/crates/cpubits/0.1.1) | 0.1.1 | MIT OR Apache-2.0 | [003736bc98408b53](THIRD_PARTY_LICENSES/003736bc98408b53.txt)<br>[a9040321c3712d8f](THIRD_PARTY_LICENSES/a9040321c3712d8f.txt) |
| [cpufeatures](https://crates.io/crates/cpufeatures/0.2.17) | 0.2.17 | MIT OR Apache-2.0 | [a9040321c3712d8f](THIRD_PARTY_LICENSES/a9040321c3712d8f.txt)<br>[ae9baa7beea91027](THIRD_PARTY_LICENSES/ae9baa7beea91027.txt) |
| [cpufeatures](https://crates.io/crates/cpufeatures/0.3.0) | 0.3.0 | MIT OR Apache-2.0 | [a9040321c3712d8f](THIRD_PARTY_LICENSES/a9040321c3712d8f.txt)<br>[ae9baa7beea91027](THIRD_PARTY_LICENSES/ae9baa7beea91027.txt) |
| [crypto-bigint](https://crates.io/crates/crypto-bigint/0.7.5) | 0.7.5 | Apache-2.0 OR MIT | [57a4d75c1d095bb9](THIRD_PARTY_LICENSES/57a4d75c1d095bb9.txt)<br>[a9040321c3712d8f](THIRD_PARTY_LICENSES/a9040321c3712d8f.txt) |
| [crypto-common](https://crates.io/crates/crypto-common/0.1.7) | 0.1.7 | MIT OR Apache-2.0 | [3521672491a34794](THIRD_PARTY_LICENSES/3521672491a34794.txt)<br>[a9040321c3712d8f](THIRD_PARTY_LICENSES/a9040321c3712d8f.txt) |
| [crypto-common](https://crates.io/crates/crypto-common/0.2.2) | 0.2.2 | MIT OR Apache-2.0 | [a9040321c3712d8f](THIRD_PARTY_LICENSES/a9040321c3712d8f.txt)<br>[d2e7ec5355c96eea](THIRD_PARTY_LICENSES/d2e7ec5355c96eea.txt) |
| [ctr](https://crates.io/crates/ctr/0.10.1) | 0.10.1 | MIT OR Apache-2.0 | [63af4bea227c94d0](THIRD_PARTY_LICENSES/63af4bea227c94d0.txt)<br>[a9040321c3712d8f](THIRD_PARTY_LICENSES/a9040321c3712d8f.txt) |
| [ctutils](https://crates.io/crates/ctutils/0.4.2) | 0.4.2 | Apache-2.0 OR MIT | [91585c36e4fb9ab4](THIRD_PARTY_LICENSES/91585c36e4fb9ab4.txt)<br>[cfc7749b96f63bd3](THIRD_PARTY_LICENSES/cfc7749b96f63bd3.txt) |
| [data-encoding](https://crates.io/crates/data-encoding/2.11.1) | 2.11.1 | MIT | [b68ad1a3367b8254](THIRD_PARTY_LICENSES/b68ad1a3367b8254.txt) |
| [der](https://crates.io/crates/der/0.8.1) | 0.8.1 | Apache-2.0 OR MIT | [73b9dc2e79c73089](THIRD_PARTY_LICENSES/73b9dc2e79c73089.txt)<br>[a9040321c3712d8f](THIRD_PARTY_LICENSES/a9040321c3712d8f.txt) |
| [der-parser](https://crates.io/crates/der-parser/10.0.0) | 10.0.0 | MIT OR Apache-2.0 | [a5c61b93b6ee1d10](THIRD_PARTY_LICENSES/a5c61b93b6ee1d10.txt)<br>[a60eea8175145316](THIRD_PARTY_LICENSES/a60eea8175145316.txt) |
| [der_derive](https://crates.io/crates/der_derive/0.8.0) | 0.8.0 | Apache-2.0 OR MIT | [a9040321c3712d8f](THIRD_PARTY_LICENSES/a9040321c3712d8f.txt)<br>[ae9baa7beea91027](THIRD_PARTY_LICENSES/ae9baa7beea91027.txt) |
| [deranged](https://crates.io/crates/deranged/0.5.8) | 0.5.8 | MIT OR Apache-2.0 | [231c837c45eb53f1](THIRD_PARTY_LICENSES/231c837c45eb53f1.txt)<br>[edd65bdd88957a20](THIRD_PARTY_LICENSES/edd65bdd88957a20.txt) |
| [digest](https://crates.io/crates/digest/0.10.7) | 0.10.7 | MIT OR Apache-2.0 | [9e0dfd2dd4173a53](THIRD_PARTY_LICENSES/9e0dfd2dd4173a53.txt)<br>[a9040321c3712d8f](THIRD_PARTY_LICENSES/a9040321c3712d8f.txt) |
| [digest](https://crates.io/crates/digest/0.11.3) | 0.11.3 | MIT OR Apache-2.0 | [a9040321c3712d8f](THIRD_PARTY_LICENSES/a9040321c3712d8f.txt)<br>[af59cea35d7f5e27](THIRD_PARTY_LICENSES/af59cea35d7f5e27.txt) |
| [displaydoc](https://crates.io/crates/displaydoc/0.2.7) | 0.2.7 | MIT OR Apache-2.0 | [23f18e03dc49df91](THIRD_PARTY_LICENSES/23f18e03dc49df91.txt)<br>[a60eea8175145316](THIRD_PARTY_LICENSES/a60eea8175145316.txt) |
| [ecdsa](https://crates.io/crates/ecdsa/0.17.0) | 0.17.0 | Apache-2.0 OR MIT | [78779d420019e6b4](THIRD_PARTY_LICENSES/78779d420019e6b4.txt)<br>[9aa4f92bfcde293e](THIRD_PARTY_LICENSES/9aa4f92bfcde293e.txt) |
| [elliptic-curve](https://crates.io/crates/elliptic-curve/0.14.1) | 0.14.1 | Apache-2.0 OR MIT | [a9040321c3712d8f](THIRD_PARTY_LICENSES/a9040321c3712d8f.txt)<br>[d8c4ab431f20da84](THIRD_PARTY_LICENSES/d8c4ab431f20da84.txt) |
| [email_address](https://crates.io/crates/email_address/0.2.9) | 0.2.9 | MIT | [39712155836e5c10](THIRD_PARTY_LICENSES/39712155836e5c10.txt) |
| [equivalent](https://crates.io/crates/equivalent/1.0.2) | 1.0.2 | Apache-2.0 OR MIT | [7365cc8878a1d7ce](THIRD_PARTY_LICENSES/7365cc8878a1d7ce.txt)<br>[a60eea8175145316](THIRD_PARTY_LICENSES/a60eea8175145316.txt) |
| [errno](https://crates.io/crates/errno/0.3.14) | 0.3.14 | MIT OR Apache-2.0 | [8764a597675778dd](THIRD_PARTY_LICENSES/8764a597675778dd.txt)<br>[a60eea8175145316](THIRD_PARTY_LICENSES/a60eea8175145316.txt) |
| [fastrand](https://crates.io/crates/fastrand/2.5.0) | 2.5.0 | Apache-2.0 OR MIT | [23f18e03dc49df91](THIRD_PARTY_LICENSES/23f18e03dc49df91.txt)<br>[a60eea8175145316](THIRD_PARTY_LICENSES/a60eea8175145316.txt) |
| [ff](https://crates.io/crates/ff/0.14.0) | 0.14.0 | MIT/Apache-2.0 | [3708458dee7f359a](THIRD_PARTY_LICENSES/3708458dee7f359a.txt)<br>[8d0c1d1d4b2bebf5](THIRD_PARTY_LICENSES/8d0c1d1d4b2bebf5.txt) |
| [find-msvc-tools](https://crates.io/crates/find-msvc-tools/0.1.10) | 0.1.10 | MIT OR Apache-2.0 | [378f5840b258e277](THIRD_PARTY_LICENSES/378f5840b258e277.txt)<br>[a60eea8175145316](THIRD_PARTY_LICENSES/a60eea8175145316.txt) |
| [flagset](https://crates.io/crates/flagset/0.4.7) | 0.4.7 | Apache-2.0 | [cfc7749b96f63bd3](THIRD_PARTY_LICENSES/cfc7749b96f63bd3.txt) |
| [form_urlencoded](https://crates.io/crates/form_urlencoded/1.2.2) | 1.2.2 | MIT OR Apache-2.0 | [20c7855c364d57ea](THIRD_PARTY_LICENSES/20c7855c364d57ea.txt)<br>[a60eea8175145316](THIRD_PARTY_LICENSES/a60eea8175145316.txt) |
| [generic-array](https://crates.io/crates/generic-array/0.14.7) | 0.14.7 | MIT | [c09aae9d3c77b531](THIRD_PARTY_LICENSES/c09aae9d3c77b531.txt) |
| [getrandom](https://crates.io/crates/getrandom/0.2.17) | 0.2.17 | MIT OR Apache-2.0 | [42fa16951ce7f24b](THIRD_PARTY_LICENSES/42fa16951ce7f24b.txt)<br>[aaff376532ea30a0](THIRD_PARTY_LICENSES/aaff376532ea30a0.txt) |
| [getrandom](https://crates.io/crates/getrandom/0.4.3) | 0.4.3 | MIT OR Apache-2.0 | [523a42c25d245dde](THIRD_PARTY_LICENSES/523a42c25d245dde.txt)<br>[aaff376532ea30a0](THIRD_PARTY_LICENSES/aaff376532ea30a0.txt) |
| [ghash](https://crates.io/crates/ghash/0.6.0) | 0.6.0 | Apache-2.0 OR MIT | [a9040321c3712d8f](THIRD_PARTY_LICENSES/a9040321c3712d8f.txt)<br>[b8c6939380a400f5](THIRD_PARTY_LICENSES/b8c6939380a400f5.txt) |
| [glob](https://crates.io/crates/glob/0.3.4) | 0.3.4 | MIT OR Apache-2.0 | [6485b8ed310d3f03](THIRD_PARTY_LICENSES/6485b8ed310d3f03.txt)<br>[a60eea8175145316](THIRD_PARTY_LICENSES/a60eea8175145316.txt) |
| [group](https://crates.io/crates/group/0.14.0) | 0.14.0 | MIT/Apache-2.0 | [23f18e03dc49df91](THIRD_PARTY_LICENSES/23f18e03dc49df91.txt)<br>[7429802d3e67e330](THIRD_PARTY_LICENSES/7429802d3e67e330.txt)<br>[a60eea8175145316](THIRD_PARTY_LICENSES/a60eea8175145316.txt) |
| [hashbrown](https://crates.io/crates/hashbrown/0.17.1) | 0.17.1 | MIT OR Apache-2.0 | [a60eea8175145316](THIRD_PARTY_LICENSES/a60eea8175145316.txt)<br>[ff8f68cb076caf8c](THIRD_PARTY_LICENSES/ff8f68cb076caf8c.txt) |
| [heck](https://crates.io/crates/heck/0.5.0) | 0.5.0 | MIT OR Apache-2.0 | [7b63ecd5f1902af1](THIRD_PARTY_LICENSES/7b63ecd5f1902af1.txt)<br>[a60eea8175145316](THIRD_PARTY_LICENSES/a60eea8175145316.txt) |
| [hex](https://crates.io/crates/hex/0.4.3) | 0.4.3 | MIT OR Apache-2.0 | [c6596eb7be8581c1](THIRD_PARTY_LICENSES/c6596eb7be8581c1.txt)<br>[f7bdb3426d045cd5](THIRD_PARTY_LICENSES/f7bdb3426d045cd5.txt) |
| [hmac](https://crates.io/crates/hmac/0.13.0) | 0.13.0 | MIT OR Apache-2.0 | [9e0dfd2dd4173a53](THIRD_PARTY_LICENSES/9e0dfd2dd4173a53.txt)<br>[a9040321c3712d8f](THIRD_PARTY_LICENSES/a9040321c3712d8f.txt) |
| [hybrid-array](https://crates.io/crates/hybrid-array/0.4.14) | 0.4.14 | MIT OR Apache-2.0 | [70c9d40f1f9545c3](THIRD_PARTY_LICENSES/70c9d40f1f9545c3.txt)<br>[a9040321c3712d8f](THIRD_PARTY_LICENSES/a9040321c3712d8f.txt) |
| [icu_collections](https://crates.io/crates/icu_collections/2.2.0) | 2.2.0 | Unicode-3.0 | [f367c1b8e1aa2624](THIRD_PARTY_LICENSES/f367c1b8e1aa2624.txt) |
| [icu_locale_core](https://crates.io/crates/icu_locale_core/2.2.0) | 2.2.0 | Unicode-3.0 | [f367c1b8e1aa2624](THIRD_PARTY_LICENSES/f367c1b8e1aa2624.txt) |
| [icu_normalizer](https://crates.io/crates/icu_normalizer/2.2.0) | 2.2.0 | Unicode-3.0 | [f367c1b8e1aa2624](THIRD_PARTY_LICENSES/f367c1b8e1aa2624.txt) |
| [icu_normalizer_data](https://crates.io/crates/icu_normalizer_data/2.2.0) | 2.2.0 | Unicode-3.0 | [f367c1b8e1aa2624](THIRD_PARTY_LICENSES/f367c1b8e1aa2624.txt) |
| [icu_properties](https://crates.io/crates/icu_properties/2.2.0) | 2.2.0 | Unicode-3.0 | [f367c1b8e1aa2624](THIRD_PARTY_LICENSES/f367c1b8e1aa2624.txt) |
| [icu_properties_data](https://crates.io/crates/icu_properties_data/2.2.0) | 2.2.0 | Unicode-3.0 | [f367c1b8e1aa2624](THIRD_PARTY_LICENSES/f367c1b8e1aa2624.txt) |
| [icu_provider](https://crates.io/crates/icu_provider/2.2.0) | 2.2.0 | Unicode-3.0 | [f367c1b8e1aa2624](THIRD_PARTY_LICENSES/f367c1b8e1aa2624.txt) |
| [idna](https://crates.io/crates/idna/1.1.0) | 1.1.0 | MIT OR Apache-2.0 | [a60eea8175145316](THIRD_PARTY_LICENSES/a60eea8175145316.txt)<br>[b38f11f6096706e6](THIRD_PARTY_LICENSES/b38f11f6096706e6.txt) |
| [idna_adapter](https://crates.io/crates/idna_adapter/1.2.2) | 1.2.2 | Apache-2.0 OR MIT | [8b43ce8accd61e9d](THIRD_PARTY_LICENSES/8b43ce8accd61e9d.txt)<br>[a60eea8175145316](THIRD_PARTY_LICENSES/a60eea8175145316.txt) |
| [indexmap](https://crates.io/crates/indexmap/2.14.0) | 2.14.0 | Apache-2.0 OR MIT | [a60eea8175145316](THIRD_PARTY_LICENSES/a60eea8175145316.txt)<br>[ecc269ef87fd38a1](THIRD_PARTY_LICENSES/ecc269ef87fd38a1.txt) |
| [inout](https://crates.io/crates/inout/0.2.2) | 0.2.2 | MIT OR Apache-2.0 | [a07fcacc3c60de4d](THIRD_PARTY_LICENSES/a07fcacc3c60de4d.txt)<br>[a9040321c3712d8f](THIRD_PARTY_LICENSES/a9040321c3712d8f.txt) |
| [is_executable](https://crates.io/crates/is_executable/1.0.6) | 1.0.6 | MIT OR Apache-2.0 | [7b63ecd5f1902af1](THIRD_PARTY_LICENSES/7b63ecd5f1902af1.txt)<br>[a60eea8175145316](THIRD_PARTY_LICENSES/a60eea8175145316.txt) |
| [lazy_static](https://crates.io/crates/lazy_static/1.5.0) | 1.5.0 | MIT OR Apache-2.0 | [0621878e61f0d0fd](THIRD_PARTY_LICENSES/0621878e61f0d0fd.txt)<br>[a60eea8175145316](THIRD_PARTY_LICENSES/a60eea8175145316.txt) |
| [libc](https://crates.io/crates/libc/0.2.189) | 0.2.189 | MIT OR Apache-2.0 | [123a331b5dbf04c3](THIRD_PARTY_LICENSES/123a331b5dbf04c3.txt)<br>[62c7a1e35f564068](THIRD_PARTY_LICENSES/62c7a1e35f564068.txt) |
| [linux-raw-sys](https://crates.io/crates/linux-raw-sys/0.12.1) | 0.12.1 | Apache-2.0 WITH LLVM-exception OR Apache-2.0 OR MIT | [23f18e03dc49df91](THIRD_PARTY_LICENSES/23f18e03dc49df91.txt)<br>[268872b9816f90fd](THIRD_PARTY_LICENSES/268872b9816f90fd.txt)<br>[3290ae0fbc9ddb77](THIRD_PARTY_LICENSES/3290ae0fbc9ddb77.txt)<br>[a60eea8175145316](THIRD_PARTY_LICENSES/a60eea8175145316.txt) |
| [litemap](https://crates.io/crates/litemap/0.8.2) | 0.8.2 | Unicode-3.0 | [f367c1b8e1aa2624](THIRD_PARTY_LICENSES/f367c1b8e1aa2624.txt) |
| [memchr](https://crates.io/crates/memchr/2.8.3) | 2.8.3 | Unlicense OR MIT | [01c266bced4a434d](THIRD_PARTY_LICENSES/01c266bced4a434d.txt)<br>[0f96a83840e146e4](THIRD_PARTY_LICENSES/0f96a83840e146e4.txt)<br>[7e12e5df4bae12cb](THIRD_PARTY_LICENSES/7e12e5df4bae12cb.txt) |
| [minimal-lexical](https://crates.io/crates/minimal-lexical/0.2.1) | 0.2.1 | MIT/Apache-2.0 | [23f18e03dc49df91](THIRD_PARTY_LICENSES/23f18e03dc49df91.txt)<br>[8173d5c29b4f956d](THIRD_PARTY_LICENSES/8173d5c29b4f956d.txt)<br>[dbe1fff0fb1314b6](THIRD_PARTY_LICENSES/dbe1fff0fb1314b6.txt) |
| [nom](https://crates.io/crates/nom/7.1.3) | 7.1.3 | MIT | [4dbda04344456f09](THIRD_PARTY_LICENSES/4dbda04344456f09.txt) |
| [num-bigint](https://crates.io/crates/num-bigint/0.4.8) | 0.4.8 | MIT OR Apache-2.0 | [6485b8ed310d3f03](THIRD_PARTY_LICENSES/6485b8ed310d3f03.txt)<br>[a60eea8175145316](THIRD_PARTY_LICENSES/a60eea8175145316.txt) |
| [num-conv](https://crates.io/crates/num-conv/0.2.2) | 0.2.2 | MIT OR Apache-2.0 | [0d542e0c8804e39a](THIRD_PARTY_LICENSES/0d542e0c8804e39a.txt)<br>[e2e245f2b566d0bf](THIRD_PARTY_LICENSES/e2e245f2b566d0bf.txt) |
| [num-integer](https://crates.io/crates/num-integer/0.1.46) | 0.1.46 | MIT OR Apache-2.0 | [6485b8ed310d3f03](THIRD_PARTY_LICENSES/6485b8ed310d3f03.txt)<br>[a60eea8175145316](THIRD_PARTY_LICENSES/a60eea8175145316.txt) |
| [num-traits](https://crates.io/crates/num-traits/0.2.19) | 0.2.19 | MIT OR Apache-2.0 | [6485b8ed310d3f03](THIRD_PARTY_LICENSES/6485b8ed310d3f03.txt)<br>[a60eea8175145316](THIRD_PARTY_LICENSES/a60eea8175145316.txt) |
| [oid-registry](https://crates.io/crates/oid-registry/0.8.1) | 0.8.1 | MIT OR Apache-2.0 | [a5c61b93b6ee1d10](THIRD_PARTY_LICENSES/a5c61b93b6ee1d10.txt)<br>[a60eea8175145316](THIRD_PARTY_LICENSES/a60eea8175145316.txt) |
| [once_cell](https://crates.io/crates/once_cell/1.21.4) | 1.21.4 | MIT OR Apache-2.0 | [23f18e03dc49df91](THIRD_PARTY_LICENSES/23f18e03dc49df91.txt)<br>[a60eea8175145316](THIRD_PARTY_LICENSES/a60eea8175145316.txt) |
| [openssl-probe](https://crates.io/crates/openssl-probe/0.2.1) | 0.2.1 | MIT OR Apache-2.0 | [378f5840b258e277](THIRD_PARTY_LICENSES/378f5840b258e277.txt)<br>[a60eea8175145316](THIRD_PARTY_LICENSES/a60eea8175145316.txt) |
| [p12-keystore](https://crates.io/crates/p12-keystore/0.3.1) | 0.3.1 | MIT/Apache-2.0 | [23f18e03dc49df91](THIRD_PARTY_LICENSES/23f18e03dc49df91.txt)<br>[a60eea8175145316](THIRD_PARTY_LICENSES/a60eea8175145316.txt) |
| [p384](https://crates.io/crates/p384/0.14.0) | 0.14.0 | Apache-2.0 OR MIT | [02168781a5b59970](THIRD_PARTY_LICENSES/02168781a5b59970.txt)<br>[a9040321c3712d8f](THIRD_PARTY_LICENSES/a9040321c3712d8f.txt) |
| [pbkdf2](https://crates.io/crates/pbkdf2/0.13.0) | 0.13.0 | MIT OR Apache-2.0 | [8ea5cea8ddecc46a](THIRD_PARTY_LICENSES/8ea5cea8ddecc46a.txt)<br>[a9040321c3712d8f](THIRD_PARTY_LICENSES/a9040321c3712d8f.txt) |
| [pem](https://crates.io/crates/pem/3.0.6) | 3.0.6 | MIT | [b7c76ff4466a3aeb](THIRD_PARTY_LICENSES/b7c76ff4466a3aeb.txt) |
| [pem-rfc7468](https://crates.io/crates/pem-rfc7468/1.0.0) | 1.0.0 | Apache-2.0 OR MIT | [4148e7b027fba018](THIRD_PARTY_LICENSES/4148e7b027fba018.txt)<br>[a9040321c3712d8f](THIRD_PARTY_LICENSES/a9040321c3712d8f.txt) |
| [percent-encoding](https://crates.io/crates/percent-encoding/2.3.2) | 2.3.2 | MIT OR Apache-2.0 | [a60eea8175145316](THIRD_PARTY_LICENSES/a60eea8175145316.txt)<br>[b38f11f6096706e6](THIRD_PARTY_LICENSES/b38f11f6096706e6.txt) |
| [pkcs12](https://crates.io/crates/pkcs12/0.2.0-pre.0) | 0.2.0-pre.0 | Apache-2.0 OR MIT | [785180b590be2cb3](THIRD_PARTY_LICENSES/785180b590be2cb3.txt)<br>[a9040321c3712d8f](THIRD_PARTY_LICENSES/a9040321c3712d8f.txt) |
| [pkcs5](https://crates.io/crates/pkcs5/0.8.1) | 0.8.1 | Apache-2.0 OR MIT | [57a4d75c1d095bb9](THIRD_PARTY_LICENSES/57a4d75c1d095bb9.txt)<br>[a9040321c3712d8f](THIRD_PARTY_LICENSES/a9040321c3712d8f.txt) |
| [pkcs8](https://crates.io/crates/pkcs8/0.11.0) | 0.11.0 | Apache-2.0 OR MIT | [73b9dc2e79c73089](THIRD_PARTY_LICENSES/73b9dc2e79c73089.txt)<br>[a9040321c3712d8f](THIRD_PARTY_LICENSES/a9040321c3712d8f.txt) |
| [plist](https://crates.io/crates/plist/1.10.0) | 1.10.0 | MIT | [5b0ae40d1a35f7ae](THIRD_PARTY_LICENSES/5b0ae40d1a35f7ae.txt) |
| [polyval](https://crates.io/crates/polyval/0.7.3) | 0.7.3 | Apache-2.0 OR MIT | [a9040321c3712d8f](THIRD_PARTY_LICENSES/a9040321c3712d8f.txt)<br>[b8c6939380a400f5](THIRD_PARTY_LICENSES/b8c6939380a400f5.txt) |
| [potential_utf](https://crates.io/crates/potential_utf/0.1.5) | 0.1.5 | Unicode-3.0 | [f367c1b8e1aa2624](THIRD_PARTY_LICENSES/f367c1b8e1aa2624.txt) |
| [powerfmt](https://crates.io/crates/powerfmt/0.2.0) | 0.2.0 | MIT OR Apache-2.0 | [070dbc7dda03a292](THIRD_PARTY_LICENSES/070dbc7dda03a292.txt)<br>[155420c6403d4e0f](THIRD_PARTY_LICENSES/155420c6403d4e0f.txt) |
| [primefield](https://crates.io/crates/primefield/0.14.0) | 0.14.0 | Apache-2.0 OR MIT | [4621bda86773a67b](THIRD_PARTY_LICENSES/4621bda86773a67b.txt)<br>[a9040321c3712d8f](THIRD_PARTY_LICENSES/a9040321c3712d8f.txt) |
| [primeorder](https://crates.io/crates/primeorder/0.14.0) | 0.14.0 | Apache-2.0 OR MIT | [233b95ccbf90dc67](THIRD_PARTY_LICENSES/233b95ccbf90dc67.txt)<br>[a9040321c3712d8f](THIRD_PARTY_LICENSES/a9040321c3712d8f.txt) |
| [proc-macro2](https://crates.io/crates/proc-macro2/1.0.107) | 1.0.107 | MIT OR Apache-2.0 | [23f18e03dc49df91](THIRD_PARTY_LICENSES/23f18e03dc49df91.txt)<br>[62c7a1e35f564068](THIRD_PARTY_LICENSES/62c7a1e35f564068.txt) |
| [quick-xml](https://crates.io/crates/quick-xml/0.41.0) | 0.41.0 | MIT | [5b2c207dcf571267](THIRD_PARTY_LICENSES/5b2c207dcf571267.txt) |
| [quote](https://crates.io/crates/quote/1.0.47) | 1.0.47 | MIT OR Apache-2.0 | [23f18e03dc49df91](THIRD_PARTY_LICENSES/23f18e03dc49df91.txt)<br>[62c7a1e35f564068](THIRD_PARTY_LICENSES/62c7a1e35f564068.txt) |
| [rand](https://crates.io/crates/rand/0.10.2) | 0.10.2 | MIT OR Apache-2.0 | [209fbbe0ad52d923](THIRD_PARTY_LICENSES/209fbbe0ad52d923.txt)<br>[35242e7a83f69875](THIRD_PARTY_LICENSES/35242e7a83f69875.txt)<br>[90eb64f0279b0d94](THIRD_PARTY_LICENSES/90eb64f0279b0d94.txt) |
| [rand_core](https://crates.io/crates/rand_core/0.10.1) | 0.10.1 | MIT OR Apache-2.0 | [6df43f6f4b5d4587](THIRD_PARTY_LICENSES/6df43f6f4b5d4587.txt)<br>[8b6e9feec03e7c9a](THIRD_PARTY_LICENSES/8b6e9feec03e7c9a.txt)<br>[92b81db30f7ab6d6](THIRD_PARTY_LICENSES/92b81db30f7ab6d6.txt) |
| [regex](https://crates.io/crates/regex/1.13.1) | 1.13.1 | MIT OR Apache-2.0 | [6485b8ed310d3f03](THIRD_PARTY_LICENSES/6485b8ed310d3f03.txt)<br>[a60eea8175145316](THIRD_PARTY_LICENSES/a60eea8175145316.txt) |
| [regex-automata](https://crates.io/crates/regex-automata/0.4.18) | 0.4.18 | MIT OR Apache-2.0 | [6485b8ed310d3f03](THIRD_PARTY_LICENSES/6485b8ed310d3f03.txt)<br>[a60eea8175145316](THIRD_PARTY_LICENSES/a60eea8175145316.txt) |
| [regex-syntax](https://crates.io/crates/regex-syntax/0.8.11) | 0.8.11 | MIT OR Apache-2.0 | [6485b8ed310d3f03](THIRD_PARTY_LICENSES/6485b8ed310d3f03.txt)<br>[74db5baf44a41b10](THIRD_PARTY_LICENSES/74db5baf44a41b10.txt)<br>[a60eea8175145316](THIRD_PARTY_LICENSES/a60eea8175145316.txt) |
| [rfc6979](https://crates.io/crates/rfc6979/0.6.0) | 0.6.0 | Apache-2.0 OR MIT | [78779d420019e6b4](THIRD_PARTY_LICENSES/78779d420019e6b4.txt)<br>[9aa4f92bfcde293e](THIRD_PARTY_LICENSES/9aa4f92bfcde293e.txt) |
| [ring](https://crates.io/crates/ring/0.17.14) | 0.17.14 | Apache-2.0 AND ISC | [005fc765ddc5115d](THIRD_PARTY_LICENSES/005fc765ddc5115d.txt)<br>[6ee2ed6c77710de9](THIRD_PARTY_LICENSES/6ee2ed6c77710de9.txt)<br>[9eacbcb81be66084](THIRD_PARTY_LICENSES/9eacbcb81be66084.txt)<br>[a60eea8175145316](THIRD_PARTY_LICENSES/a60eea8175145316.txt)<br>[b3d734001a94efff](THIRD_PARTY_LICENSES/b3d734001a94efff.txt)<br>[f025ccfb7dfb6bdf](THIRD_PARTY_LICENSES/f025ccfb7dfb6bdf.txt) |
| [rusticata-macros](https://crates.io/crates/rusticata-macros/4.1.0) | 4.1.0 | MIT/Apache-2.0 | [a5c61b93b6ee1d10](THIRD_PARTY_LICENSES/a5c61b93b6ee1d10.txt)<br>[a60eea8175145316](THIRD_PARTY_LICENSES/a60eea8175145316.txt) |
| [rustix](https://crates.io/crates/rustix/1.1.4) | 1.1.4 | Apache-2.0 WITH LLVM-exception OR Apache-2.0 OR MIT | [23f18e03dc49df91](THIRD_PARTY_LICENSES/23f18e03dc49df91.txt)<br>[268872b9816f90fd](THIRD_PARTY_LICENSES/268872b9816f90fd.txt)<br>[377c2e7c53250cc5](THIRD_PARTY_LICENSES/377c2e7c53250cc5.txt)<br>[a60eea8175145316](THIRD_PARTY_LICENSES/a60eea8175145316.txt) |
| [rustls-native-certs](https://crates.io/crates/rustls-native-certs/0.8.4) | 0.8.4 | Apache-2.0 OR ISC OR MIT | [709e3175b4212f7b](THIRD_PARTY_LICENSES/709e3175b4212f7b.txt)<br>[7cfafc877eccc46c](THIRD_PARTY_LICENSES/7cfafc877eccc46c.txt)<br>[a60eea8175145316](THIRD_PARTY_LICENSES/a60eea8175145316.txt)<br>[d75967ce788187f8](THIRD_PARTY_LICENSES/d75967ce788187f8.txt) |
| [rustls-pki-types](https://crates.io/crates/rustls-pki-types/1.15.1) | 1.15.1 | MIT OR Apache-2.0 | [45fd05c4865e7c35](THIRD_PARTY_LICENSES/45fd05c4865e7c35.txt)<br>[9117d922e6671255](THIRD_PARTY_LICENSES/9117d922e6671255.txt) |
| [salsa20](https://crates.io/crates/salsa20/0.11.0) | 0.11.0 | MIT OR Apache-2.0 | [6bfc9e0412997fc0](THIRD_PARTY_LICENSES/6bfc9e0412997fc0.txt)<br>[a9040321c3712d8f](THIRD_PARTY_LICENSES/a9040321c3712d8f.txt) |
| [schannel](https://crates.io/crates/schannel/0.1.29) | 0.1.29 | MIT | [aa72991ac35b4de0](THIRD_PARTY_LICENSES/aa72991ac35b4de0.txt) |
| [scrypt](https://crates.io/crates/scrypt/0.12.0) | 0.12.0 | MIT OR Apache-2.0 | [57a4d75c1d095bb9](THIRD_PARTY_LICENSES/57a4d75c1d095bb9.txt)<br>[a9040321c3712d8f](THIRD_PARTY_LICENSES/a9040321c3712d8f.txt) |
| [sec1](https://crates.io/crates/sec1/0.8.1) | 0.8.1 | Apache-2.0 OR MIT | [57a4d75c1d095bb9](THIRD_PARTY_LICENSES/57a4d75c1d095bb9.txt)<br>[a9040321c3712d8f](THIRD_PARTY_LICENSES/a9040321c3712d8f.txt) |
| [security-framework](https://crates.io/crates/security-framework/3.7.0) | 3.7.0 | MIT OR Apache-2.0 | [91e934255ba3b2f2](THIRD_PARTY_LICENSES/91e934255ba3b2f2.txt)<br>[a60eea8175145316](THIRD_PARTY_LICENSES/a60eea8175145316.txt) |
| [security-framework-sys](https://crates.io/crates/security-framework-sys/2.17.0) | 2.17.0 | MIT OR Apache-2.0 | [91e934255ba3b2f2](THIRD_PARTY_LICENSES/91e934255ba3b2f2.txt)<br>[a60eea8175145316](THIRD_PARTY_LICENSES/a60eea8175145316.txt) |
| [serde](https://crates.io/crates/serde/1.0.229) | 1.0.229 | MIT OR Apache-2.0 | [23f18e03dc49df91](THIRD_PARTY_LICENSES/23f18e03dc49df91.txt)<br>[62c7a1e35f564068](THIRD_PARTY_LICENSES/62c7a1e35f564068.txt) |
| [serde_core](https://crates.io/crates/serde_core/1.0.229) | 1.0.229 | MIT OR Apache-2.0 | [23f18e03dc49df91](THIRD_PARTY_LICENSES/23f18e03dc49df91.txt)<br>[62c7a1e35f564068](THIRD_PARTY_LICENSES/62c7a1e35f564068.txt) |
| [serdect](https://crates.io/crates/serdect/0.4.3) | 0.4.3 | Apache-2.0 OR MIT | [2ca9996043628ad4](THIRD_PARTY_LICENSES/2ca9996043628ad4.txt)<br>[cfc7749b96f63bd3](THIRD_PARTY_LICENSES/cfc7749b96f63bd3.txt) |
| [sha1](https://crates.io/crates/sha1/0.10.7) | 0.10.7 | MIT OR Apache-2.0 | [a9040321c3712d8f](THIRD_PARTY_LICENSES/a9040321c3712d8f.txt)<br>[b4eb00df6e2a4d22](THIRD_PARTY_LICENSES/b4eb00df6e2a4d22.txt) |
| [sha1](https://crates.io/crates/sha1/0.11.0) | 0.11.0 | MIT OR Apache-2.0 | [831e0f43ad0bf014](THIRD_PARTY_LICENSES/831e0f43ad0bf014.txt)<br>[a9040321c3712d8f](THIRD_PARTY_LICENSES/a9040321c3712d8f.txt) |
| [sha2](https://crates.io/crates/sha2/0.11.0) | 0.11.0 | MIT OR Apache-2.0 | [831e0f43ad0bf014](THIRD_PARTY_LICENSES/831e0f43ad0bf014.txt)<br>[a9040321c3712d8f](THIRD_PARTY_LICENSES/a9040321c3712d8f.txt) |
| [shlex](https://crates.io/crates/shlex/2.0.1) | 2.0.1 | MIT OR Apache-2.0 | [4455bf75a9115410](THIRD_PARTY_LICENSES/4455bf75a9115410.txt)<br>[553fffcd9b1cb158](THIRD_PARTY_LICENSES/553fffcd9b1cb158.txt) |
| [signature](https://crates.io/crates/signature/3.0.0) | 3.0.0 | Apache-2.0 OR MIT | [9aa4f92bfcde293e](THIRD_PARTY_LICENSES/9aa4f92bfcde293e.txt)<br>[a9040321c3712d8f](THIRD_PARTY_LICENSES/a9040321c3712d8f.txt) |
| [smallvec](https://crates.io/crates/smallvec/1.15.2) | 1.15.2 | MIT OR Apache-2.0 | [0b28172679e0009b](THIRD_PARTY_LICENSES/0b28172679e0009b.txt)<br>[a60eea8175145316](THIRD_PARTY_LICENSES/a60eea8175145316.txt) |
| [spki](https://crates.io/crates/spki/0.8.0) | 0.8.0 | Apache-2.0 OR MIT | [57a4d75c1d095bb9](THIRD_PARTY_LICENSES/57a4d75c1d095bb9.txt)<br>[a9040321c3712d8f](THIRD_PARTY_LICENSES/a9040321c3712d8f.txt) |
| [stable_deref_trait](https://crates.io/crates/stable_deref_trait/1.2.1) | 1.2.1 | MIT OR Apache-2.0 | [5e05b024f653a5ce](THIRD_PARTY_LICENSES/5e05b024f653a5ce.txt)<br>[a60eea8175145316](THIRD_PARTY_LICENSES/a60eea8175145316.txt) |
| [subtle](https://crates.io/crates/subtle/2.6.1) | 2.6.1 | BSD-3-Clause | [d1fc1bc0d155df60](THIRD_PARTY_LICENSES/d1fc1bc0d155df60.txt) |
| [syn](https://crates.io/crates/syn/2.0.119) | 2.0.119 | MIT OR Apache-2.0 | [23f18e03dc49df91](THIRD_PARTY_LICENSES/23f18e03dc49df91.txt)<br>[62c7a1e35f564068](THIRD_PARTY_LICENSES/62c7a1e35f564068.txt) |
| [syn](https://crates.io/crates/syn/3.0.3) | 3.0.3 | MIT OR Apache-2.0 | [23f18e03dc49df91](THIRD_PARTY_LICENSES/23f18e03dc49df91.txt)<br>[62c7a1e35f564068](THIRD_PARTY_LICENSES/62c7a1e35f564068.txt) |
| [synstructure](https://crates.io/crates/synstructure/0.13.2) | 0.13.2 | MIT | [219920e865eee70b](THIRD_PARTY_LICENSES/219920e865eee70b.txt) |
| [tempfile](https://crates.io/crates/tempfile/3.27.0) | 3.27.0 | MIT OR Apache-2.0 | [8b427f5bc5017645](THIRD_PARTY_LICENSES/8b427f5bc5017645.txt)<br>[a60eea8175145316](THIRD_PARTY_LICENSES/a60eea8175145316.txt) |
| [thiserror](https://crates.io/crates/thiserror/2.0.20) | 2.0.20 | MIT OR Apache-2.0 | [23f18e03dc49df91](THIRD_PARTY_LICENSES/23f18e03dc49df91.txt)<br>[62c7a1e35f564068](THIRD_PARTY_LICENSES/62c7a1e35f564068.txt) |
| [thiserror-impl](https://crates.io/crates/thiserror-impl/2.0.20) | 2.0.20 | MIT OR Apache-2.0 | [23f18e03dc49df91](THIRD_PARTY_LICENSES/23f18e03dc49df91.txt)<br>[62c7a1e35f564068](THIRD_PARTY_LICENSES/62c7a1e35f564068.txt) |
| [time](https://crates.io/crates/time/0.3.55) | 0.3.55 | MIT OR Apache-2.0 | [0d542e0c8804e39a](THIRD_PARTY_LICENSES/0d542e0c8804e39a.txt)<br>[2537228d9a1b44a5](THIRD_PARTY_LICENSES/2537228d9a1b44a5.txt) |
| [time-core](https://crates.io/crates/time-core/0.1.9) | 0.1.9 | MIT OR Apache-2.0 | [0d542e0c8804e39a](THIRD_PARTY_LICENSES/0d542e0c8804e39a.txt)<br>[2537228d9a1b44a5](THIRD_PARTY_LICENSES/2537228d9a1b44a5.txt) |
| [time-macros](https://crates.io/crates/time-macros/0.2.32) | 0.2.32 | MIT OR Apache-2.0 | [0d542e0c8804e39a](THIRD_PARTY_LICENSES/0d542e0c8804e39a.txt)<br>[2537228d9a1b44a5](THIRD_PARTY_LICENSES/2537228d9a1b44a5.txt) |
| [tinystr](https://crates.io/crates/tinystr/0.8.3) | 0.8.3 | Unicode-3.0 | [f367c1b8e1aa2624](THIRD_PARTY_LICENSES/f367c1b8e1aa2624.txt) |
| [tls_codec](https://crates.io/crates/tls_codec/0.4.2) | 0.4.2 | Apache-2.0 OR MIT | [904801faf3f18503](THIRD_PARTY_LICENSES/904801faf3f18503.txt)<br>[a9040321c3712d8f](THIRD_PARTY_LICENSES/a9040321c3712d8f.txt) |
| [tls_codec_derive](https://crates.io/crates/tls_codec_derive/0.4.2) | 0.4.2 | Apache-2.0 OR MIT | [904801faf3f18503](THIRD_PARTY_LICENSES/904801faf3f18503.txt)<br>[a9040321c3712d8f](THIRD_PARTY_LICENSES/a9040321c3712d8f.txt) |
| [typenum](https://crates.io/crates/typenum/1.20.1) | 1.20.1 | MIT OR Apache-2.0 | [516b24e051bf5630](THIRD_PARTY_LICENSES/516b24e051bf5630.txt)<br>[a825bd853ab71619](THIRD_PARTY_LICENSES/a825bd853ab71619.txt)<br>[db11fec9946737df](THIRD_PARTY_LICENSES/db11fec9946737df.txt) |
| [unicode-ident](https://crates.io/crates/unicode-ident/1.0.24) | 1.0.24 | (MIT OR Apache-2.0) AND Unicode-3.0 | [23f18e03dc49df91](THIRD_PARTY_LICENSES/23f18e03dc49df91.txt)<br>[62c7a1e35f564068](THIRD_PARTY_LICENSES/62c7a1e35f564068.txt)<br>[f7db81051789b729](THIRD_PARTY_LICENSES/f7db81051789b729.txt) |
| [universal-hash](https://crates.io/crates/universal-hash/0.6.1) | 0.6.1 | MIT OR Apache-2.0 | [a9040321c3712d8f](THIRD_PARTY_LICENSES/a9040321c3712d8f.txt)<br>[efa52eb70a774b62](THIRD_PARTY_LICENSES/efa52eb70a774b62.txt) |
| [untrusted](https://crates.io/crates/untrusted/0.9.0) | 0.9.0 | ISC | [7abd9b6960dcf7d4](THIRD_PARTY_LICENSES/7abd9b6960dcf7d4.txt) |
| [url](https://crates.io/crates/url/2.5.8) | 2.5.8 | MIT OR Apache-2.0 | [a60eea8175145316](THIRD_PARTY_LICENSES/a60eea8175145316.txt)<br>[b38f11f6096706e6](THIRD_PARTY_LICENSES/b38f11f6096706e6.txt) |
| [utf8_iter](https://crates.io/crates/utf8_iter/1.0.4) | 1.0.4 | Apache-2.0 OR MIT | [3fa4ca83dcc92378](THIRD_PARTY_LICENSES/3fa4ca83dcc92378.txt)<br>[c30152c94a6d75e0](THIRD_PARTY_LICENSES/c30152c94a6d75e0.txt)<br>[cfc7749b96f63bd3](THIRD_PARTY_LICENSES/cfc7749b96f63bd3.txt) |
| [version_check](https://crates.io/crates/version_check/0.9.5) | 0.9.5 | MIT/Apache-2.0 | [a60eea8175145316](THIRD_PARTY_LICENSES/a60eea8175145316.txt)<br>[b7e650f3fce5c532](THIRD_PARTY_LICENSES/b7e650f3fce5c532.txt) |
| [which](https://crates.io/crates/which/8.0.5) | 8.0.5 | MIT | [0041560f5d419c30](THIRD_PARTY_LICENSES/0041560f5d419c30.txt) |
| [windows](https://crates.io/crates/windows/0.52.0) | 0.52.0 | MIT OR Apache-2.0 | [c16f8dcf1a368b83](THIRD_PARTY_LICENSES/c16f8dcf1a368b83.txt)<br>[c2cfccb812fe4821](THIRD_PARTY_LICENSES/c2cfccb812fe4821.txt) |
| [windows-core](https://crates.io/crates/windows-core/0.52.0) | 0.52.0 | MIT OR Apache-2.0 | [c16f8dcf1a368b83](THIRD_PARTY_LICENSES/c16f8dcf1a368b83.txt)<br>[c2cfccb812fe4821](THIRD_PARTY_LICENSES/c2cfccb812fe4821.txt) |
| [windows-link](https://crates.io/crates/windows-link/0.2.1) | 0.2.1 | MIT OR Apache-2.0 | [c16f8dcf1a368b83](THIRD_PARTY_LICENSES/c16f8dcf1a368b83.txt)<br>[c2cfccb812fe4821](THIRD_PARTY_LICENSES/c2cfccb812fe4821.txt) |
| [windows-sys](https://crates.io/crates/windows-sys/0.52.0) | 0.52.0 | MIT OR Apache-2.0 | [c16f8dcf1a368b83](THIRD_PARTY_LICENSES/c16f8dcf1a368b83.txt)<br>[c2cfccb812fe4821](THIRD_PARTY_LICENSES/c2cfccb812fe4821.txt) |
| [windows-sys](https://crates.io/crates/windows-sys/0.61.2) | 0.61.2 | MIT OR Apache-2.0 | [c16f8dcf1a368b83](THIRD_PARTY_LICENSES/c16f8dcf1a368b83.txt)<br>[c2cfccb812fe4821](THIRD_PARTY_LICENSES/c2cfccb812fe4821.txt) |
| [windows-targets](https://crates.io/crates/windows-targets/0.52.6) | 0.52.6 | MIT OR Apache-2.0 | [c16f8dcf1a368b83](THIRD_PARTY_LICENSES/c16f8dcf1a368b83.txt)<br>[c2cfccb812fe4821](THIRD_PARTY_LICENSES/c2cfccb812fe4821.txt) |
| [windows_aarch64_msvc](https://crates.io/crates/windows_aarch64_msvc/0.52.6) | 0.52.6 | MIT OR Apache-2.0 | [c16f8dcf1a368b83](THIRD_PARTY_LICENSES/c16f8dcf1a368b83.txt)<br>[c2cfccb812fe4821](THIRD_PARTY_LICENSES/c2cfccb812fe4821.txt) |
| [windows_x86_64_msvc](https://crates.io/crates/windows_x86_64_msvc/0.52.6) | 0.52.6 | MIT OR Apache-2.0 | [c16f8dcf1a368b83](THIRD_PARTY_LICENSES/c16f8dcf1a368b83.txt)<br>[c2cfccb812fe4821](THIRD_PARTY_LICENSES/c2cfccb812fe4821.txt) |
| [wnaf](https://crates.io/crates/wnaf/0.14.1) | 0.14.1 | Apache-2.0 OR MIT | [a9040321c3712d8f](THIRD_PARTY_LICENSES/a9040321c3712d8f.txt)<br>[c1c9d5ca65122bab](THIRD_PARTY_LICENSES/c1c9d5ca65122bab.txt) |
| [writeable](https://crates.io/crates/writeable/0.6.3) | 0.6.3 | Unicode-3.0 | [f367c1b8e1aa2624](THIRD_PARTY_LICENSES/f367c1b8e1aa2624.txt) |
| [x509-cert](https://crates.io/crates/x509-cert/0.3.0) | 0.3.0 | Apache-2.0 OR MIT | [4148e7b027fba018](THIRD_PARTY_LICENSES/4148e7b027fba018.txt)<br>[a9040321c3712d8f](THIRD_PARTY_LICENSES/a9040321c3712d8f.txt) |
| [x509-parser](https://crates.io/crates/x509-parser/0.18.1) | 0.18.1 | MIT OR Apache-2.0 | [a5c61b93b6ee1d10](THIRD_PARTY_LICENSES/a5c61b93b6ee1d10.txt)<br>[a60eea8175145316](THIRD_PARTY_LICENSES/a60eea8175145316.txt) |
| [yoke](https://crates.io/crates/yoke/0.8.3) | 0.8.3 | Unicode-3.0 | [f367c1b8e1aa2624](THIRD_PARTY_LICENSES/f367c1b8e1aa2624.txt) |
| [yoke-derive](https://crates.io/crates/yoke-derive/0.8.2) | 0.8.2 | Unicode-3.0 | [f367c1b8e1aa2624](THIRD_PARTY_LICENSES/f367c1b8e1aa2624.txt) |
| [zerofrom](https://crates.io/crates/zerofrom/0.1.8) | 0.1.8 | Unicode-3.0 | [f367c1b8e1aa2624](THIRD_PARTY_LICENSES/f367c1b8e1aa2624.txt) |
| [zerofrom-derive](https://crates.io/crates/zerofrom-derive/0.1.7) | 0.1.7 | Unicode-3.0 | [f367c1b8e1aa2624](THIRD_PARTY_LICENSES/f367c1b8e1aa2624.txt) |
| [zeroize](https://crates.io/crates/zeroize/1.9.0) | 1.9.0 | Apache-2.0 OR MIT | [8c7516d4b27b1e49](THIRD_PARTY_LICENSES/8c7516d4b27b1e49.txt)<br>[cfc7749b96f63bd3](THIRD_PARTY_LICENSES/cfc7749b96f63bd3.txt) |
| [zeroize_derive](https://crates.io/crates/zeroize_derive/1.5.0) | 1.5.0 | Apache-2.0 OR MIT | [b8c6939380a400f5](THIRD_PARTY_LICENSES/b8c6939380a400f5.txt)<br>[cfc7749b96f63bd3](THIRD_PARTY_LICENSES/cfc7749b96f63bd3.txt) |
| [zerotrie](https://crates.io/crates/zerotrie/0.2.4) | 0.2.4 | Unicode-3.0 | [f367c1b8e1aa2624](THIRD_PARTY_LICENSES/f367c1b8e1aa2624.txt) |
| [zerovec](https://crates.io/crates/zerovec/0.11.6) | 0.11.6 | Unicode-3.0 | [f367c1b8e1aa2624](THIRD_PARTY_LICENSES/f367c1b8e1aa2624.txt) |
| [zerovec-derive](https://crates.io/crates/zerovec-derive/0.11.3) | 0.11.3 | Unicode-3.0 | [f367c1b8e1aa2624](THIRD_PARTY_LICENSES/f367c1b8e1aa2624.txt) |

### Packaging notes

- `asn1-rs-impl 0.2.0` does not include separate license files in its
  crates.io package. It is part of the `asn1-rs` project and is mapped to that
  project's included MIT and Apache-2.0 texts.
- `p12-keystore 0.3.1` declares `MIT/Apache-2.0` but does not package
  separate license files. It is mapped to the complete MIT and Apache-2.0
  texts already included by other Rust dependencies.
- Some packages contain additional license files for bundled or generated
  source. Those files are retained and listed alongside the package's declared
  Cargo license expression.
