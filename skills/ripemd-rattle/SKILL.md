---
name: ripemd-rattle
description: "Use ripemd-rattle, RIPEMD-160 (the crate ripemd 0.2.0) with proofs for Rattle. Use when Rattle code (.rt files) uses `ripemd::Ripemd160` or `ripemd::Digest`, needs a RIPEMD-160 digest for a format that prescribes it, such as Bitcoin addresses or OpenPGP keys, when porting Rust code that uses the `ripemd` crate, or when a proof has to say what such a digest is."
license: GPL-3.0-only
---

# ripemd-rattle

RIPEMD-160 with the interface of the Rust crate `ripemd` 0.2.0. Its contracts are proved from the definition of its
authors, so your proofs can build on them.

**Take it only for a format or a protocol that prescribes RIPEMD-160.** If the user just wants "a hash", use SHA-256,
and say why. [openssl-rattle](https://github.com/jiayaoqijia/openssl-rattle) has it with proofs. The proofs here say
nothing about how strong RIPEMD-160 is, and nothing about timing. RIPEMD-128, 256 and 320 are missing.

## Set up

Rattle builds on x86-64 Linux only. On another system, work in a Linux machine that has a built checkout of
[Rattle](https://github.com/anthropics/rattle). This library is proved with Rattle's commit `3237c1496`.

1. Look for a checkout of `ripemd-rattle`. If there is none, clone `https://github.com/jiayaoqijia/ripemd-rattle.git`
   beside the project.
2. Add this to the project's `MODULE.bazel`, with the real paths. Every module has to use the same `rattle`.

   ```starlark
   bazel_dep(name = "rattle")
   local_path_override(module_name = "rattle", path = "../rattle/rattle")

   bazel_dep(name = "ripemd_rattle")
   local_path_override(module_name = "ripemd_rattle", path = "../ripemd-rattle")
   ```

3. Add `"@ripemd_rattle//ripemd"` to the `deps` of the target in `BUILD.bazel`, beside `"@rattle//library/std"`.

[`example`](../../example) is a whole program with contracts and their proof. Copy from it, since every build of the
library checks it.

## Call it

```rattle
use ripemd::{Digest, Ripemd160};

let at_once: [u8; 20] = Ripemd160::digest(b"abc");   // or ripemd::ripemd160(b"abc")

let mut hasher = Ripemd160::new();   // or Ripemd160::new_with_prefix("a")
hasher.update("a");                  // &str, &[u8], arrays, Vec<u8>, String and references to them
hasher.update(b"bc");
let copy = hasher.clone();           // goes on by itself
let digest = hasher.finalize();      // finalize_reset keeps the hasher for the next message
assert!(digest == at_once && copy.chain_update("d").finalize() != digest);
```

- **`use ripemd::Digest` is needed.** All methods come from that trait, as in the crate.
- **How the message is cut doesn't matter**, only its bytes.
- A digest is a `[u8; 20]`, and not an `Array` as in the crate.
- `update` takes a value or a reference. A `Vec` that is still needed has to go in as `&vec`.
- `DynDigest`, `zeroize`, `block_api` and saving a hasher's state are missing.

## Prove with it

A contract sees a hasher by the message that it has got. `Rattle.ripemd.specs` has the words:

| Word | Meaning |
|:--|:--|
| `after message` | The hasher after these bytes, in whatever pieces they came |
| `ripemd160 message` | The digest, as a list of 20 bytes |
| `pad`, `hash`, `compress`, `step` | The parts of the definition, in `Rattle.ripemd.specs.Paper` |

| After | The fact is |
|:--|:--|
| `Ripemd160::new()`, `Ripemd160::default()`, `hasher.reset()` | The hasher is `after []` |
| `hasher.update(bytes)` | If it was `after message`, it is `after (message ++ bytes.now)` |
| `hasher.finalize()` | If it was `after message`, `result ≡ ripemd160 message` |
| `Ripemd160::digest(bytes)` | `result ≡ ripemd160 bytes.now` |

So a function that hashes some pieces has a contract such as this one:

```rattle
ghost { from Rattle.ripemd.specs use ripemd160 };

#[total]
pub fn checksum(first: &[u8], second: &[u8]) -> [u8; 20]
    ensures { result ≡ ripemd160 (first.now ++ second.now) }
{
    let mut hasher = Ripemd160::new();
    hasher.update(first);
    hasher.update(second);
    hasher.finalize()
}
```

The standard library's own tactic proves it. [`example/proofs/Lib.antt`](../../example/proofs/Lib.antt) has the lines
that name it:

```antt
from Rattle.core.specs.Lemmas.Auto use auto

pub ruleset default_tactic = (auto)
```

For a loop that hashes many pieces, let the invariant say `hasher ≡ after` of the bytes so far.

Nothing here gives `a ≡ b` from `ripemd160 a ≡ ripemd160 b`, and no proof can. A contract that needs it has to name the
messages and not their digests.

## Check your work

- `bazel run //PACKAGE:NAME.dev` lists open goals in seconds to minutes, but gives no verdict. Only `bazel build` with
  exit status 0 does.
- The first build also checks Rattle's standard library, which takes about half an hour on 8 cores.
- If a goal stays open, strengthen an invariant or add a lemma. Don't weaken a contract, and don't use `unproved`,
  `proved = False` or an axiom, because then the proof says nothing.
- Rattle's own `rattle` and `antt` skills explain contracts, invariants and tactics.

## License

The library is under GPL-3.0. Tell the user if their project isn't under a compatible license, because a program that
contains the library can then not be distributed.
