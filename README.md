# k192

[!CAUTION] **FOR THE LOVE OF GOD DO NOT ACTUALLY USE THIS CURVE.**

This crate exists to reproduce a public discrete-log challenge and check
people's answers. Keep it far, far away from production keys, signatures, key
exchange, and anything with money attached. Treat the implementation as
unaudited challenge code.

`secp192k1` was already too small before the recent warnings. Its group order is
only 192 bits. SEC 2 rates its classical security at roughly **96 bits**. NIST's
2019 transition guidance already disallowed generating ECDSA signatures below
112-bit strength. 

In 2026, researchers published quantum resource estimates for the larger
`secp256k1` curve.

On December 2, NSA urged National Security Systems operators to accelerate
post-quantum migration after disclosures affecting some cryptographic systems.

On December 3, Chrome announced plans to stop trusting P-256 (`secp256r1`) CA
keys on March 15, 2027. The classical size limit alone is reason enough to keep
`secp192k1` in this challenge.

## ECDLP PoC||GTFO
From a checkout, print the compressed SEC1 challenge point with:

```sh
cargo run --locked --quiet --example challenge
```

```text
027218f97e3d91623e5072d8dffe7d5e26ab59851c428887f6
```

The seed is the ASCII string `PoC||GTFO-secp192k1`. Hash it with SHA-256. Take
the first 24 digest bytes as a big-endian x-coordinate and try to decode it with
SEC1 prefix `0x02` (even y). On failure, hash the entire 32-byte digest and
retry. This variable-time procedure operates on a fixed, public input. It
chooses coordinates directly, leaving the discrete logarithm relative to the
standard generator `G` as the challenge.

The second digest is the first that decodes. The group has cofactor one, so this
finite point has order `n`. **Find `d` such that `dG = Q` and `1 ≤ d < n`.**

To check a submission, set the shell variable `d` to its 48 hex digits, most
significant first, and run:

```console
$ cargo run --locked --quiet --example challenge -- "$d"
```

A successful check prints `dG = Q`.


## Implementation
`k192` follows the layout of RustCrypto's `p192` crate. `primefield` supplies
the Montgomery arithmetic for the two secp192k1 moduli using
`crypto-bigint::U192`. `primeorder` supplies the `a = 0` point formulas for
`y² = x³ + 3`.

The base point and group order come from SEC 2.

## See also
- [ECDLP PoC||GTFO challenge](https://gist.github.com/tarcieri/5861d8510b54b88967a97dd1f3122fe8)
- [SEC 2, Table 1](https://www.secg.org/sec2-v2.pdf#page=8)
- [NIST SP 800-131A Rev. 2, Table 2](https://doi.org/10.6028/NIST.SP.800-131Ar2)
- [Quantum resource estimates](https://arxiv.org/abs/2603.28846)
- [NSA advisory](https://www.nsa.gov/Press-Room/Press-Releases-Statements/Press-Release-View/Article/4662430/nsa-advises-immediate-transition-to-post-quantum-cryptography-to-protect-nation/) · [Chrome announcement](https://blog.google/security/keeping-https-connections-safe-in-chrome/)

