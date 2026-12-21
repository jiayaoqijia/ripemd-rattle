// Copyright 2026 The ripemd-rattle Authors
// SPDX-License-Identifier: GPL-3.0-only

// Digests that others published.

use ripemd::{Digest, Ripemd160};

/// Messages, and their digests in hexadecimal
const KNOWN: [(&str, &str); 9] = [
    // The test vectors of the paper and of the authors' page, https://homes.esat.kuleuven.be/~bosselae/ripemd160.html
    ("", "9c1185a5c5e9fc54612808977ee8f548b2258d31"),
    ("a", "0bdc9d2d256b3ee9daae347be6f4dc835a467ffe"),
    ("abc", "8eb208f7e05d987a9b044a8e98c6b087f15a0bfc"),
    ("message digest", "5d0689ef49d2fae572b881b123a85ffa21595f36"),
    ("abcdefghijklmnopqrstuvwxyz", "f71c27109c692c1b56bbdceb5b9d2865b3708dbc"),
    ("abcdbcdecdefdefgefghfghighijhijkijkljklmklmnlmnomnopnopq", "12a053384a9c0c88e405a06c27dcf49ada62eb2b"),
    ("ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789", "b0e20b6e3116640286ed3a87a5713079b21f5189"),
    (
        "12345678901234567890123456789012345678901234567890123456789012345678901234567890",
        "9b752e45573d4b39f4dbd3323cab82bf63326bfb",
    ),
    // The example of the Rust crate's README
    ("Hello world!", "7f772647d88750add82d8e1a7a3e5c0902a346a3"),
];

fn hex(bytes: &[u8]) -> String {
    let digits = b"0123456789abcdef";
    let mut out = String::new();
    for &byte in bytes {
        out.push(digits[(byte >> 4) as usize] as char);
        out.push(digits[(byte & 15) as usize] as char);
    }
    out
}

fn same(what: &str, digest: &[u8], wanted: &str) -> usize {
    if hex(digest) == wanted {
        0
    } else {
        println!("wrong: {}", what);
        1
    }
}

/// How many are wrong, of how many
pub fn check() -> (usize, usize) {
    let mut wrong = 0;
    for (message, digest) in KNOWN {
        wrong += same(message, &Ripemd160::digest(message)[..], digest);
        wrong += same(message, &ripemd::ripemd160(message.as_bytes())[..], digest);
    }

    // 16 MiB of pseudorandom bytes, with the byte 42 after each 1024 (the Rust crate's tests/mod.rs, `ripemd160_rand`)
    let mut hasher = Ripemd160::new();
    let (mut x, mut y, mut z, mut w) = (0x0787_3b4au32, 0xfaab_8ffeu32, 0x1745_980fu32, 0xb0ad_b4f3u32);
    let mut buffer = [0u8; 1024];
    for _ in 0..16 * 1024 {
        for chunk in buffer.chunks_exact_mut(4) {
            let t = x ^ (x << 11);
            x = y;
            y = z;
            z = w;
            w = w ^ (w >> 19) ^ (t ^ (t >> 8));
            chunk.copy_from_slice(&w.to_le_bytes());
        }
        hasher.update(&buffer);
        hasher.update([42]);
    }
    wrong += same("16 MiB", &hasher.finalize()[..], "bcd8c672932125776af3c60eeeb58bbaf206f386");

    // A million times the letter a, in pieces of 1000 (the paper, and the Rust crate's `ripemd160_1mil_a`)
    let mut hasher = Ripemd160::new();
    for _ in 0..1000 {
        hasher.update([b'a'; 1000]);
    }
    wrong += same("a million a", &hasher.finalize()[..], "52783243c1697bdbe16d37f97f68f08325dc1528");
    (wrong, 2 * KNOWN.len() + 2)
}
