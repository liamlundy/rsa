# RSA

[![CI](https://github.com/liamlundy/rsa/actions/workflows/ci.yml/badge.svg?branch=master)](https://github.com/liamlundy/rsa/actions/workflows/ci.yml)
[![License: MIT](https://img.shields.io/badge/license-MIT-blue.svg)](LICENSE.md)
[![Python 3.14+](https://img.shields.io/badge/python-3.14%2B-3776AB.svg?logo=python&logoColor=white)](pyproject.toml)
[![Rust 1.87+](https://img.shields.io/badge/rust-1.87%2B-CE422B.svg?logo=rust&logoColor=white)](Cargo.toml)

A from-scratch implementation of textbook RSA in two languages:

- **Python** (`src-python/rsa`): pure Python, no dependencies beyond `click` for the CLI.
- **Rust** (`src/`): built on `num-bigint`.

Both implementations share the same key file and ciphertext formats, so a file
encrypted by one can be decrypted by the other.

> **Warning:** this is an educational project. It uses textbook RSA with no
> randomized padding (such as OAEP) and has not been audited. Do not use it to
> protect real data.

## How it works

- **Key generation:** two distinct random primes `p` and `q` are found with the
  Miller-Rabin primality test, chosen so that `n = p·q` has exactly the requested
  number of bits. The private exponent `d` is the inverse of `e` modulo
  `φ(n) = (p−1)(q−1)`, computed with the extended Euclidean algorithm.
- **Encryption:** the input is split into blocks of `k − 2` bytes, where `k` is the
  byte length of `n`. Each block is prefixed with a `0x01` marker byte, which keeps
  its value below `n` and preserves leading zero bytes, then encrypted as
  `c = m^e mod n`. Each ciphertext block is written as exactly `k` bytes.
- **Decryption:** each `k`-byte block is decrypted as `m = c^d mod n` and the marker
  byte is checked and removed. A wrong key or corrupted ciphertext is reported as an
  error.
- **Signing (Python only):** `sign_message` raises the SHA-256 digest of a message to
  the private exponent; `verify_signature` checks it with the public key.

## Python

Requires Python 3.14 or newer (tested on 3.14 and 3.15) and [uv](https://docs.astral.sh/uv/).

```sh
uv sync
uv run rsa-cli generate-keys --key-size 2048 --key-name my_key
uv run rsa-cli encrypt-file --input-file message.txt --output-file encrypted.bin -k my_key.public
uv run rsa-cli decrypt-file --input-file encrypted.bin --output-file decrypted.txt -k my_key.private
```

As a library:

```python
from rsa.rsa import decrypt_bytes, encrypt_bytes, generate_keys

e, d, n = generate_keys(key_size=2048)
ciphertext = encrypt_bytes(b"hello", e, n)
assert decrypt_bytes(ciphertext, d, n) == b"hello"
```

## Rust

Requires Rust 1.87 or newer.

```sh
cargo run --release -- generate-keys --key-size 2048 --key-name my_key
cargo run --release -- encrypt-file --input-file message.txt --output-file encrypted.bin -k my_key.public
cargo run --release -- decrypt-file --input-file encrypted.bin --output-file decrypted.txt -k my_key.private
```

## CLI reference

The commands and options are the same for both implementations.

| Command | Options |
| --- | --- |
| `generate-keys` | `-e` public exponent (default `65537`, must be odd and ≥ 3), `--key-size` bits (default `2048`, minimum `32`), `--key-name` output prefix (default `rsa_key`) |
| `encrypt-file` | `--input-file` (required), `--output-file` (default `encrypted.txt`), `-k`/`--public-key-file` (required) |
| `decrypt-file` | `--input-file` (required), `--output-file` (default `decrypted.txt`), `-k`/`--private-key-file` (required) |

`generate-keys` writes `<name>.public` and `<name>.private`. Each is a plain text
file with a header line followed by the exponent and the modulus in decimal:

```
Public Key
65537
<n>
```

Input files can contain any bytes, not just text.

## Development

```sh
./scripts/test.sh    # Python tests with coverage, then Rust tests
./scripts/lint.sh    # ruff, cargo fmt --check, clippy
./scripts/format.sh  # ruff format and fix, cargo fmt
./scripts/bench.sh   # pytest-benchmark and criterion benchmarks
```

## License

MIT. See [LICENSE.md](LICENSE.md).
