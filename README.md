<p align="center">
  <img src="docs/logo.svg" width="112" alt="" />
</p>

<h1 align="center">ripemd-rattle</h1>

<p align="center">
  <strong>RIPEMD-160 for the formats that need it, proved equal to its authors' definition</strong>
  <br />
  With the interface of the Rust crate <a href="https://github.com/RustCrypto/hashes/tree/master/ripemd"><code>ripemd</code></a>, in <a href="https://github.com/anthropics/rattle">Rattle</a>
</p>

<p align="center">
  <a href="#formal-verification"><img src="https://img.shields.io/badge/proofs-machine--checked-brightgreen" alt="proofs: machine-checked" /></a>
  <img src="https://img.shields.io/badge/unsafe-none-brightgreen" alt="unsafe: none" />
  <img src="https://img.shields.io/badge/axioms-none-brightgreen" alt="axioms: none" />
  <a href="#tests"><img src="https://img.shields.io/badge/tested%20against%20ripemd%200.2.0-19%2C605%20cases-blue" alt="tested against ripemd 0.2.0: 19,605 cases" /></a>
</p>

<p align="center">
  <a href="https://github.com/anthropics/rattle/tree/3237c1496bb7566637d2bacf51c67d8c984d4e56"><img src="https://img.shields.io/badge/Rattle-3237c1496-blue?logo=anthropic&amp;logoColor=white" alt="Rattle: 3237c1496" /></a>
  <img src="https://img.shields.io/badge/platform-x86--64%20Linux-555555?logo=linux&amp;logoColor=white" alt="platform: x86-64 Linux" />
  <a href="#use-it-with-an-ai-model"><img src="https://img.shields.io/badge/AI%20skill-included-d97757?logo=claude&amp;logoColor=white" alt="AI skill: included" /></a>
  <a href="LICENSE"><img src="https://img.shields.io/badge/license-GPL--3.0-a42e2b?logo=gnu&amp;logoColor=white" alt="license: GPL-3.0" /></a>
</p>

<p align="center">
  <a href="#quickstart">Quickstart</a> &middot;
  <a href="#formal-verification">Formal verification</a> &middot;
  <a href="#what-it-took">What it took</a> &middot;
  <a href="#design">Design</a> &middot;
  <a href="#api">API</a> &middot;
  <a href="#tests">Tests</a> &middot;
  <a href="#benchmarks">Benchmarks</a> &middot;
  <a href="#use-it-with-an-ai-model">AI skill</a> &middot;
  <a href="#faq">FAQ</a>
</p>

---

> [!WARNING]
> **This is a research project, and it isn't ready for production.** Rattle is itself a research preview, and
> nobody has audited this code for security. The interface may change without notice.

> [!IMPORTANT]
> - **Tested and not proved:** that the results are those of the Rust crate, and what `{:?}` prints.
> - **Missing:** RIPEMD-128, RIPEMD-256 and RIPEMD-320, which the crate also has. [The rest](#what-is-missing).
> - **RIPEMD-160 is an old hash function, from 1996.** The proofs say that the code computes it. They say nothing about
>   how hard it is to find two messages with the same digest, so take it only where a format asks for it.

Some formats have RIPEMD-160 built in: Bitcoin's addresses, OpenPGP's older keys, and one of Ethereum's precompiled
contracts. This library computes it with the interface of the Rust crate, so the message may come at once or in pieces.

```rust
use ripemd::{Digest, Ripemd160};

let mut hasher = Ripemd160::new();
hasher.update(b"message ");
hasher.update("digest");
let checksum: [u8; 20] = hasher.finalize();
assert!(checksum[..4] == [0x5d, 0x06, 0x89, 0xef]);

// The same at once
assert!(Ripemd160::digest(b"message digest") == checksum);
```

| Claim | Basis |
|:--|:--|
| The digest is the one that the [paper](https://homes.esat.kuleuven.be/~bosselae/ripemd160.html) defines, for every message of whole bytes and every way to cut it into pieces | **Proved** |
| Nothing reads or writes memory that it shouldn't, and no call panics | **Proved**, for every input |
| It gives the same results as the Rust crate, in 19,605 cases, and 11 published digests | **Tested** |
| It takes 1.3 to 1.8 times as long as the Rust crate | **Measured**, on one machine |
| The time of a call doesn't depend on the message | **No claim** |
| It is hard to find two messages with one digest | **No claim** |

**Related work.**
[joshuaTTL/evm-rattle](https://github.com/joshuaTTL/evm-rattle/blob/1d129db617c9990e59bea24f4829e3adf5fc7452/precompiles/src/ripemd160.rt),
another Ethereum virtual machine in Rattle, has a function for a whole message, also with a proved contract. This
library adds a hasher that takes the message in pieces, and the interface of the Rust crate. Its buffer and padding are
those of [openssl-rattle](https://github.com/jiayaoqijia/openssl-rattle) and
[md-5-rattle](https://github.com/jiayaoqijia/md-5-rattle), by the same author.

## Features

- **The interface of `ripemd` 0.2.0**: `new`, `update`, `chain_update`, `finalize`, `finalize_reset`, `reset`, `digest`
  and the others of the trait `Digest`, with the same names.
- **`ripemd160`**, a plain function for a message that is there at once.
- **Proved from a short definition** with the names of the paper's pseudo-code. The proof checker also computes the
  definition's tables from the rules that the paper gives for them.
- **No `unsafe`.**

## Quickstart

You need x86-64 Linux with AVX2, gcc, Python 3 and [Bazelisk](https://bazel.build/install/bazelisk), installed as
`bazel`. Rattle has no package manager and no binary release, so build its compiler from source first. That takes four
to six hours, needs [rustup](https://rustup.rs) and 32 GiB of memory, and has to be done once. Rattle's
[README](https://github.com/anthropics/rattle/blob/3237c1496bb7566637d2bacf51c67d8c984d4e56/rattle/README.md#building-from-source)
says more.

```bash
# Rattle, at the commit that this repository is proved with
git clone https://github.com/anthropics/rattle.git
git -C rattle checkout 3237c1496
(cd rattle/antt && rustup target add x86_64-unknown-linux-musl)
(cd rattle/rattle && ./bootstrap.sh)

# This repository, beside it
git clone https://github.com/jiayaoqijia/ripemd-rattle.git
cd ripemd-rattle
```

Then check every proof, and run the tests:

```bash
bazel build //...
bazel test //ripemd:ripemd_test
bazel run //example

# Write the test cases with the Rust crate, and replay them with the proved program
mkdir -p tests/vectors
(cd tests/oracle && cargo run --release -- ../vectors/ripemd.txt)
bazel run //tests/vector_test -- $PWD/tests/vectors/ripemd.txt
```

The first build also checks the proofs of Rattle's standard library, which took about half an hour on 8 cores. This
library's own proofs take a minute or two.

### In your own project

Add both modules to your `MODULE.bazel`, with the paths of your checkouts:

```starlark
bazel_dep(name = "rattle")
local_path_override(module_name = "rattle", path = "../rattle/rattle")

bazel_dep(name = "ripemd_rattle")
local_path_override(module_name = "ripemd_rattle", path = "../ripemd-rattle")
```

and depend on the library in your `BUILD.bazel`:

```starlark
load("@rattle//bazel:rules.bzl", "rattle_binary")

rattle_binary(
    name = "app",
    deps = [
        "@rattle//library/std",
        "@ripemd_rattle//ripemd",
    ],
)
```

## Formal verification

`bazel build` checks the proof of every contract, and makes no executable if one fails. The contracts rest on a
definition of RIPEMD-160 on numbers and lists of bytes, [`ripemd/specs/Paper.antt`](ripemd/specs/Paper.antt), with the
names of the pseudo-code in the paper's appendix A. These are its main parts:

```
step j x k n [ A, B, C, D, E ] =
    let T = (rol n ((A + f j B C D + x + k) % 2 ^ 32) + E) % 2 ^ 32 in
    [ E, T, B, rol 10 C, D ]

compress h bytes = combine h (left 80 (words 16 bytes) h) (right 80 (words 16 bytes) h)

hash (suc i) bytes = compress (hash i bytes) (block bytes i)

ripemd160 message = to_bytes (hash (length (pad message) / 64) (pad message))
```

[`Checks.antt`](ripemd/proofs/Checks.antt) tests this definition without any of the code. The proof checker computes the
digests of four messages from it, two of them from the paper. It computes the constants from the roots of 2, 3, 5 and 7,
the orders of the words from the paper's two permutations, and the turns of both lines from one table by word. And it
checks that the padding ends at a whole block, and that fewer zeros wouldn't do.

```mermaid
flowchart LR
    src["<b>ripemd/src</b><br/>code with contracts"] --> rattle["<b>rattle</b><br/>the compiler"]
    specs["<b>ripemd/specs</b><br/>the paper as a definition"] --> rattle
    rattle --> goals["proof goals"]
    goals --> antt{"<b>AnTT</b><br/>the proof checker"}
    proofs["<b>ripemd/proofs</b><br/>answers to the goals"] --> antt
    antt -- "each goal is proved" --> exe["x86-64 executable"]
    antt -- "a goal is open" --> stop["no executable"]
    classDef good fill:#d3f9d8,stroke:#2b8a3e,color:#1b1b1b
    classDef bad fill:#ffe3e3,stroke:#c92a2a,color:#1b1b1b
    class exe good
    class stop bad
```

### What is proved

A contract sees a hasher by the message that it has got: `after message` is the hasher after that message, in whatever
pieces it came. So every way to cut a message gives the same digest.

| Function | Promise |
|:--|:--|
| `new`, `default`, `reset` | The hasher is `after []` |
| `update`, `chain_update` | From `after message` it becomes `after (message ++ bytes)` |
| `new_with_prefix` | The hasher is `after bytes` |
| `finalize`, `finalize_into` | From `after message` they give `ripemd160 message` |
| `finalize_reset`, `finalize_into_reset` | The same, and the hasher is `after []` again |
| `digest`, and the function `ripemd160` | They give `ripemd160 bytes` |
| `clone` | The same hasher |
| `output_size` | 20 |

A length of 2^64 bits and more is taken modulo 2^64, as in MD4, whose padding this is.

### What the proofs rest on

> [!NOTE]
> Formal verification is never absolute. It moves the trust from the code to a smaller set of things.

- **The definition and the contracts.** A proof shows that the code does what they say, not that they say what you
  want. Compare the definition with the standard, and read the contracts of the functions that you use.
- **Rattle.** The proof is as good as AnTT's checker, the front end that reads the source, the contracts of the standard
  library, and the model of the processor and of Linux. Rattle's [threat
  model](https://github.com/anthropics/rattle/blob/3237c1496bb7566637d2bacf51c67d8c984d4e56/rattle/docs/THREAT_MODEL.md)
  lists these, with the holes that are known.
- **The whole program.** Rattle gives its guarantee to an executable, and the contracts of a library hold in one that
  it has verified. [`tests/vector_test`](tests/vector_test) is such a program.

**The proofs say nothing about time.** The source has no branch and no table index that depends on the bytes of the
message, only on its length. But no proof covers that, and the compiler behind Rattle, rustc, can add branches that the
source lacks. So don't count on it for a secret message. The hasher isn't overwritten when it goes away either. A
program can still end because it has no stack or heap left.

[SOUNDNESS.md](SOUNDNESS.md) has the whole list.

## What it took

Lines, without comments and blank ones:

| Code | Contracts and specification | Proofs |
|--:|--:|--:|
| 411 | 199 | 1,049 |

Two parts take most of it: that a line of 80 steps keeps its five variables in changing places, and that the buffer
holds what the message says, however it was cut.

## Design

```mermaid
flowchart LR
    msg["pieces of<br/>the message"] --> buf["<b>buffer</b><br/>up to 63 bytes"]
    msg --> block["block<br/>16 words"]
    buf -- "when full" --> block
    buf -- "at the end" --> pad["<b>padding</b><br/>0x80, zeros, length"]
    pad --> block
    block --> left["<b>left line</b><br/>80 steps"]
    block --> right["<b>right line</b><br/>80 steps"]
    state["hash value<br/>5 words"] --> left
    state --> right
    left --> sum["<b>sum</b> with the<br/>old hash value"]
    right --> sum
    sum --> state
    state --> out["digest<br/>20 bytes"]
    classDef step fill:#d0ebff,stroke:#1971c2,color:#1b1b1b
    classDef done fill:#d3f9d8,stroke:#2b8a3e,color:#1b1b1b
    class buf,pad,left,right,sum step
    class out done
```

Both lines read the same block and start from the same hash value. They take the words in another order, use the five
functions in the opposite order, and have other constants. Each loop does five steps at a time, so that the five
variables are back in their places after each turn, and the code never moves them.

The hasher hashes whole blocks straight from the caller's bytes. Only the bytes before the first whole block and after
the last one go through its buffer.

## API

| Part | Available |
|:--|:--|
| `Digest` | `new`, `new_with_prefix`, `update`, `chain_update`, `finalize`, `finalize_into`, `finalize_reset`, `finalize_into_reset`, `reset`, `output_size`, `digest` |
| `Ripemd160` | `Digest`, `Default`, `Clone`, `Debug` |
| Not in the Rust crate | The function `ripemd160`, and `Digest::update_bytes`, which takes a `&[u8]` only |

As in the crate, the methods come from the trait, so your code has to `use ripemd::Digest`.

### What is missing

- `Ripemd128`, `Ripemd256` and `Ripemd320`.
- The module `block_api`.
- The other traits of the crate `digest`: `DynDigest`, `FixedOutput`, `Update`, `Reset`, the one for HMAC, and the
  object identifier.
- `SerializableState`, and the feature `zeroize`, which overwrites a hasher when it goes away.
- A `no_std` build.

### What differs

- A digest is a `[u8; 20]`. In the crate it is an `Array<u8, U20>` of the crate `hybrid-array`. Code that uses
  `&digest[..]` works with both.
- `Digest` is a trait of this library, so another library's hash function can't be put in its place.

## Use it with an AI model

[`skills/ripemd-rattle`](skills/ripemd-rattle/SKILL.md) is a skill for Claude Code and other tools that read
[Agent Skills](https://agentskills.io). It tells the model how to add the library to a project, what each function
promises, and how to use that in a proof. In Claude Code:

```
/plugin marketplace add jiayaoqijia/ripemd-rattle
/plugin install ripemd-rattle@ripemd-rattle
```

Or copy the folder into your tool's folder of skills:

```bash
cp -r skills/ripemd-rattle ~/.claude/skills/
```

Then ask for what you need, for example:

> Write a function that computes the RIPEMD-160 digest of a file in pieces, and prove which bytes are hashed.

Rattle's own [two skills](https://github.com/anthropics/rattle/tree/3237c1496bb7566637d2bacf51c67d8c984d4e56/skills)
help with the language and its proofs, so install them too.

## Layout

| Folder | Contents |
|:--|:--|
| [`ripemd/src`](ripemd/src) | The code, with its contracts |
| [`ripemd/specs`](ripemd/specs) | The paper as a definition, and the words of the contracts |
| [`ripemd/lemmas`](ripemd/lemmas) | For callers: a digest has 20 bytes |
| [`ripemd/proofs`](ripemd/proofs) | The proofs |
| [`example`](example) | A small program with contracts and their proof, to start from |
| [`skills`](skills) | The [skill for AI models](#use-it-with-an-ai-model) |
| [`tests/oracle`](tests/oracle) | A Rust program that writes test cases with the Rust crate |
| [`tests/vector_test`](tests/vector_test) | The proved program that replays them |
| [`bench`](bench) | The benchmarks, here and in Rust |

## Tests

The proved program computes 19,605 cases, and compares each with what the Rust crate 0.2.0 gives. A third of them hash a
message at once, in every way that there is. A third hash it three times by the same hasher, in up to eight random
pieces, with copies of the hasher that go on in another way. A third use pieces of one length from 1 to 130 bytes. The
lengths are all from 0 to 1,100, some around 64 KiB and 1 MiB, 3,000,001 and 200 random ones. The bytes are random, all
0, all 255, all high or counting up.

The same program checks 11 published digests: the nine of the paper, one of them for a million letters, and two from the
Rust crate, one of them for 16 MiB of pseudorandom bytes. `bazel test` runs the tests that came with evm-rattle, with
lengths at which the padding changes. The [quickstart](#quickstart) has the commands.

<details>
<summary><b>Thirty-two planted bugs, and the build refused each of them</b></summary>

A contract can be proved and still say too little. As a check on that, these bugs were planted one at a time:

- `chain_update` adds the data twice
- `new_with_prefix` forgets the prefix
- `digest` hashes nothing
- `finalize_into_reset` gives the digest of the empty message
- a digit of the initial hash value is wrong
- the padding starts with 0x01 and not with 0x80
- the last bytes get one block where two are needed, and two where one is
- the length is in bytes and not in bits
- the length stands 8 bytes too early
- a piece counts one byte too much
- a full buffer isn't hashed
- a buffer that just gets full waits for the next piece
- the bytes after the last block are lost
- each step hashes the first block
- `finalize_reset` doesn't reset
- `reset` keeps the hash value
- a clone has an empty buffer
- `output_size` is that of MD5
- the second function lacks the complement
- the right line takes the functions in the order of the left
- a digit of a constant of the left line is wrong
- the first turn of the right line is by 9
- the right line starts with word 6
- a step turns `c` by 11
- two sums take each other's word of the right line
- the 16 words of a block are in the opposite order
- `ripemd160` starts its padding with 0x81
- `ripemd160` gives the length in units of two bits
- `ripemd160` hashes the last block first
- `ripemd160` leaves out a whole block
- `ripemd160` takes one block where two are needed, and two where one is
- `ripemd160` gives the words of the digest in the opposite order

Some proofs name the steps of the code, so a build also refuses a change there that does no harm. Each bug was
therefore read against its contract too, and breaks it.

</details>

## Benchmarks

The lower the better. `Rust` is `ripemd` 0.2.0, compiled by rustc 1.97 with LTO. Rattle always uses AVX2, and the last
column lets Rust do that too.

| What | This crate | Rust | Rust with AVX2 |
|:--|--:|--:|--:|
| A message of 0 bytes | 488 ns | 282 ns | 294 ns |
| A message of 16 bytes | 483 ns | 283 ns | 289 ns |
| A message of 64 bytes | 975 ns | 553 ns | 559 ns |
| A message of 256 bytes | 2,417 ns | 1,365 ns | 1,376 ns |
| A message of 1,024 bytes | 8,030 ns | 4,629 ns | 4,685 ns |
| A message of 16,384 bytes | 120.9 µs | 69.8 µs | 70.0 µs |
| A message of 1,048,576 bytes | 7.86 ms | 4.68 ms | 4.46 ms |
| `update` with 13 bytes | 105 ns | 81 ns | 59 ns |
| `update` with 100 bytes | 760 ns | 432 ns | 426 ns |
| `finalize_reset` after 20 bytes | 485 ns | 281 ns | 265 ns |

For long messages, that is 0.13 GB/s here and 0.22 GB/s in Rust. The Rust crate writes out all 160 steps with their
constants. This one has two loops that take the constants from tables, as the paper does.

These are the best of 9 runs on a shared cloud machine (Intel Xeon at 2.2 GHz) that others used at the same time, so
small differences mean little. `bazel run //bench` and `cargo run --release` in `bench/rust` time the same source.

## FAQ

### Should I use RIPEMD-160 for something new?

No. SHA-256 is the usual choice, and [openssl-rattle](https://github.com/jiayaoqijia/openssl-rattle) has it in Rattle,
with proofs. RIPEMD-160 is for formats that already contain it.

### Does the proof protect me from collisions?

No. It says that the function is RIPEMD-160, and nothing about how strong that is. A digest has 160 bits, and `ripemd160
a ≡ ripemd160 b` doesn't give `a ≡ b`.

### Is it ready for production?

No. Rattle is a research preview, and this code has had no security audit and has no users yet.

### Can I use it from Rust or C?

No. Rattle looks like Rust, but it's a language of its own, and there is no C interface. Use `ripemd` there.

### Do I have to read the proofs?

No. Each build checks them, and refuses a proof with a hole or with an axiom that the build file doesn't list. None
is listed here. Read the contracts in `src` and the definitions in `specs`.

### What happens if I change the code?

The build fails until the proofs fit again. `bazel run //ripemd:ripemd.dev` is faster than a build and lists the goals
that are open, but it gives no verdict.

### Why is there no CI badge?

There is no CI. Checking the proofs needs a large machine, so each version is built and tested on a Linux machine
before it is pushed.

## Security

Nobody has audited this code, and nothing here says how strong RIPEMD-160 is. If you think that you have found a
security bug, please report it [privately](https://github.com/jiayaoqijia/ripemd-rattle/security/advisories/new), and
not in a public issue. [SECURITY.md](SECURITY.md) says what counts as one. A contract that is proved but says the wrong
thing does.

## Contributing

Issues and pull requests are welcome. [CONTRIBUTING.md](CONTRIBUTING.md) says what a change needs.

## License and credits

ripemd-rattle is free software under the [GNU General Public License, version 3](LICENSE). You may use, study, change
and share it. If you distribute a program that contains it, that program has to be under a compatible license, with its
source.

**The code comes from
[evm-rattle](https://github.com/jiayaoqijia/evm-rattle/tree/bce29775f6f12dc9f1b207d9915d56b1e7da2fa7)**, an Ethereum
virtual machine in Rattle by the same author, at commit `bce2977`.

| Files | Compared with evm-rattle |
|:--|:--|
| `ripemd/src/compression.rt`, `tests.rt`, `ripemd/lemmas`, `ripemd/proofs/Checks.antt`, `Compression.antt`, `Lists.antt`, `Message.antt`, `Words.antt` | Unchanged, but for copyright lines and the names of modules |
| `ripemd/src/message.rt` | The function `digest` can now be used by the hasher |
| `ripemd/specs/Paper.antt` | Was `specs/Lib.antt`, unchanged |
| `ripemd/src/lib.rt`, `ripemd/specs/Lib.antt`, `ripemd/proofs/Lib.antt`, `ripemd/proofs/Invariants.antt` | Additions for the hasher |
| All others | New: the hasher, its proofs, the example, the tests against the Rust crate, the benchmarks, the pages |

The interface follows [`ripemd`](https://github.com/RustCrypto/hashes/tree/master/ripemd) and
[`digest`](https://github.com/RustCrypto/traits/tree/master/digest) by the RustCrypto developers, which are under the
MIT or Apache-2.0 license, as you choose. RIPEMD-160 is by Hans Dobbertin, Antoon Bosselaers and Bart Preneel. None of
them has a part in this library. The buffer and its proofs come from openssl-rattle. [THIRD_PARTY.md](THIRD_PARTY.md)
says what comes from where.

The layout of this page follows [mlkem-native](https://github.com/pq-code-package/mlkem-native) and
[ETH2030](https://github.com/alt-research/eth2030).
