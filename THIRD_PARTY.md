# Third-party sources

What is new here is under the [GNU General Public License, version 3](LICENSE). This page lists what comes from
elsewhere, and whose terms still hold for it.

## evm-rattle

By the same author, under the GNU General Public License, version 3. These files come from its folder
[`ripemd160`](https://github.com/jiayaoqijia/evm-rattle/tree/bce29775f6f12dc9f1b207d9915d56b1e7da2fa7/ripemd160), at
commit `bce29775f6f12dc9f1b207d9915d56b1e7da2fa7`, and have its copyright line:

| Files | Changes |
|:--|:--|
| `ripemd/src/compression.rt`, `ripemd/src/tests.rt`, `ripemd/lemmas/Digest.antt`, `ripemd/specs/Lemmas.antt`, and in `ripemd/proofs` `Checks`, `Compression`, `Lists`, `Message` and `Words` | None but copyright lines and the names of modules |
| `ripemd/specs/Paper.antt` | None. It was `specs/Lib.antt` there |
| `ripemd/src/message.rt` | `digest` is visible in the crate |
| `ripemd/src/lib.rt`, `ripemd/proofs/Lib.antt`, `ripemd/proofs/Invariants.antt` | Additions for the hasher |

evm-rattle names the authors of the algorithm as the source of these files: Hans Dobbertin, Antoon Bosselaers and Bart
Preneel, *RIPEMD-160: A Strengthened Version of RIPEMD*, 1996. It is a published algorithm, and none of their code is
here.

## openssl-rattle, md-5-rattle and sha1-rattle

By the same author, under the GNU General Public License, version 3. The buffer and what is proved about it are adapted
from the SHA-256 of [openssl-rattle](https://github.com/jiayaoqijia/openssl-rattle/tree/main/crypto/sha256), by way of
[md-5-rattle](https://github.com/jiayaoqijia/md-5-rattle):

- `ripemd/src/hasher.rt`, `ripemd/src/digest.rt`
- `ripemd/specs/Internal.antt`, `ripemd/specs/State.antt`
- `ripemd/proofs/Chain.antt`, `Final.antt`, `Hashers.antt`, `Messages.antt`, `Update.antt`

The example, the tests against the Rust crate and the benchmarks are adapted from md-5-rattle and
[sha1-rattle](https://github.com/jiayaoqijia/sha1-rattle).

## OpenSSL

Copyright The OpenSSL Project Authors, under the [Apache License 2.0](licenses/openssl/LICENSE). The buffer in
`ripemd/src/hasher.rt` comes from openssl-rattle, where its structure follows `include/crypto/md32_common.h`. It is a
modified port, and says so at its top. No other file here follows one of OpenSSL's.

## The Rust crates `ripemd` and `digest`

By the RustCrypto developers, under the [MIT](licenses/ripemd/LICENSE-MIT) or
[Apache-2.0](licenses/ripemd/LICENSE-APACHE) license, as you choose.

| Files | Follow |
|:--|:--|
| `ripemd/src/digest.rt` | The names and signatures of the trait `Digest` in `digest` |
| `ripemd/src/hasher.rt` | The names and signatures of `Ripemd160` in `ripemd` 0.2.0 |
| `tests/vector_test/src/published.rs` | The sentence of its README, and its test with 16 MiB |

`tests/oracle` and `bench/rust` depend on the crate, and `cargo` downloads it. No copy of it is in this repository.

## The random numbers of the tests

`tests/vector_test/src/bytes.rs` has SplitMix64, by Sebastiano Vigna, which is in the public domain.

## Needed to build

[Rattle](https://github.com/anthropics/rattle) and its standard library are under the Apache License 2.0. They aren't
part of this repository, but a program that you build contains parts of them.
