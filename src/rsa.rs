//! Textbook RSA.
//!
//! Messages are split into blocks and each block is encrypted independently. Every
//! block of plaintext is prefixed with a single 0x01 marker byte before encryption so
//! that:
//!
//! * the integer being encrypted is always strictly less than `n` (a block holds
//!   `k - 2` data bytes, where `k` is the byte length of `n`), and
//! * leading zero bytes in the plaintext survive the integer round trip.
//!
//! Each ciphertext block is exactly `k` bytes long. The format matches the Python
//! implementation.
//!
//! This is an educational implementation: there is no randomized padding (e.g. OAEP),
//! so it must not be used to protect real data.

use std::fmt;

use num_bigint::{BigInt, BigUint};
use num_traits::One;

use crate::codecs::{bytes_to_int, int_to_bytes};
use crate::modular_arithmetic::mod_inv;
use crate::rabin_miller::choose_prime;

const BLOCK_MARKER: u8 = 0x01;

#[derive(Debug, PartialEq, Eq)]
pub enum RsaError {
    /// The modulus is too small to hold any data in a block.
    ModulusTooSmall,
    /// The ciphertext length is not a multiple of the block size.
    InvalidCiphertextLength { block_size: usize },
    /// A decrypted block was malformed: wrong key or corrupted ciphertext.
    DecryptionFailed,
}

impl fmt::Display for RsaError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            RsaError::ModulusTooSmall => write!(f, "modulus is too small to encrypt data"),
            RsaError::InvalidCiphertextLength { block_size } => write!(
                f,
                "ciphertext length must be a multiple of the block size ({block_size})"
            ),
            RsaError::DecryptionFailed => {
                write!(f, "decryption failed: wrong key or corrupted ciphertext")
            }
        }
    }
}

impl std::error::Error for RsaError {}

/// Generate an RSA key pair. Returns (e, d, n), where `n` has exactly `key_size` bits.
///
/// # Panics
///
/// Panics if `e` is even or less than 3, or if `key_size` is less than 32.
pub fn generate_keys(e: &BigUint, key_size: usize) -> (BigUint, BigUint, BigUint) {
    assert!(
        *e >= BigUint::from(3u32) && e.bit(0),
        "public exponent must be odd and at least 3"
    );
    assert!(key_size >= 32, "key size must be at least 32 bits");

    let p_bits = key_size / 2;
    let q_bits = key_size - p_bits;
    let e_int = BigInt::from(e.clone());
    loop {
        let p = choose_prime(p_bits);
        let q = choose_prime(q_bits);
        let n = &p * &q;
        if p == q || n.bits() as usize != key_size {
            continue;
        }

        // For two primes p and q, the totient φ(n) is (p - 1)(q - 1)
        let totient = BigInt::from((&p - BigUint::one()) * (&q - BigUint::one()));
        if let Some(d) = mod_inv(&e_int, &totient) {
            // mod_inv returns a value in [0, totient), so this conversion cannot fail
            let d = d.to_biguint().expect("mod_inv result is non-negative");
            return (e.clone(), d, n);
        }
        // gcd(e, φ(n)) != 1: try again with new primes
    }
}

/// Encrypt an integer: `plain_text^key mod n`. `plain_text` must be less than `n`.
pub fn encrypt_value(plain_text: &BigUint, key: &BigUint, n: &BigUint) -> BigUint {
    debug_assert!(plain_text < n, "plaintext value must be less than n");
    plain_text.modpow(key, n)
}

/// Decrypt an integer: `cipher_text^key mod n`.
pub fn decrypt_value(cipher_text: &BigUint, key: &BigUint, n: &BigUint) -> BigUint {
    cipher_text.modpow(key, n)
}

/// Returns (plaintext data bytes per block, ciphertext bytes per block) for `n`.
fn block_sizes(n: &BigUint) -> Result<(usize, usize), RsaError> {
    let cipher_block = (n.bits() as usize).div_ceil(8);
    // One byte for the marker, and one more so the block's value is less than n
    match cipher_block.checked_sub(2) {
        Some(plain_block) if plain_block > 0 => Ok((plain_block, cipher_block)),
        _ => Err(RsaError::ModulusTooSmall),
    }
}

/// Encrypt a byte string block by block. The output is a whole number of blocks of
/// the byte length of `n`.
pub fn encrypt_bytes(plain_bytes: &[u8], key: &BigUint, n: &BigUint) -> Result<Vec<u8>, RsaError> {
    let (plain_block, cipher_block) = block_sizes(n)?;

    let num_blocks = plain_bytes.len().div_ceil(plain_block);
    let mut encrypted = Vec::with_capacity(num_blocks * cipher_block);
    let mut block = Vec::with_capacity(plain_block + 1);
    for chunk in plain_bytes.chunks(plain_block) {
        block.clear();
        block.push(BLOCK_MARKER);
        block.extend_from_slice(chunk);

        let value = encrypt_value(&bytes_to_int(&block), key, n);
        let bytes = int_to_bytes(&value);
        // Left-pad with zeros so decryption can read fixed-size blocks
        encrypted.resize(encrypted.len() + cipher_block - bytes.len(), 0);
        encrypted.extend_from_slice(&bytes);
    }
    Ok(encrypted)
}

/// Decrypt a byte string produced by [`encrypt_bytes`].
pub fn decrypt_bytes(
    encrypted_bytes: &[u8],
    key: &BigUint,
    n: &BigUint,
) -> Result<Vec<u8>, RsaError> {
    let (plain_block, cipher_block) = block_sizes(n)?;
    if !encrypted_bytes.len().is_multiple_of(cipher_block) {
        return Err(RsaError::InvalidCiphertextLength {
            block_size: cipher_block,
        });
    }

    let mut decrypted = Vec::with_capacity(encrypted_bytes.len() / cipher_block * plain_block);
    for chunk in encrypted_bytes.chunks(cipher_block) {
        let value = decrypt_value(&bytes_to_int(chunk), key, n);
        match int_to_bytes(&value).split_first() {
            Some((&BLOCK_MARKER, data)) => decrypted.extend_from_slice(data),
            _ => return Err(RsaError::DecryptionFailed),
        }
    }
    Ok(decrypted)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::OnceLock;

    fn keys() -> &'static (BigUint, BigUint, BigUint) {
        static KEYS: OnceLock<(BigUint, BigUint, BigUint)> = OnceLock::new();
        KEYS.get_or_init(|| generate_keys(&BigUint::from(65537u32), 512))
    }

    fn round_trip(message: &[u8]) -> Vec<u8> {
        let (e, d, n) = keys();
        let encrypted = encrypt_bytes(message, e, n).unwrap();
        assert_eq!(encrypted.len() % 64, 0);
        decrypt_bytes(&encrypted, d, n).unwrap()
    }

    #[test]
    fn test_key_generation() {
        let (e, d, n) = keys();
        assert_eq!(n.bits(), 512);
        let m = BigUint::from(7u32);
        assert_eq!(m.modpow(e, n).modpow(d, n), m);
    }

    #[test]
    fn test_key_size_is_exact() {
        for key_size in [32usize, 33, 255, 256] {
            let (_, _, n) = generate_keys(&BigUint::from(65537u32), key_size);
            assert_eq!(n.bits() as usize, key_size);
        }
    }

    #[test]
    #[should_panic]
    fn test_even_public_exponent_panics() {
        generate_keys(&BigUint::from(4u32), 64);
    }

    #[test]
    fn test_round_trip() {
        let all_bytes: Vec<u8> = (0..=255u8).cycle().take(768).collect();
        let messages: [&[u8]; 6] = [
            b"",
            b"abcderfg12345678",
            b"\x00\x00leading zeros",
            b"trailing zeros\x00\x00",
            &[0xff; 200], // chunks whose integer value would exceed n without framing
            &all_bytes,
        ];
        for message in messages {
            assert_eq!(round_trip(message), message);
        }
    }

    #[test]
    fn test_round_trip_at_block_boundaries() {
        let (_, _, n) = keys();
        let block = (n.bits() as usize).div_ceil(8) - 2;
        for size in [block - 1, block, block + 1, 2 * block] {
            let message = vec![0x80u8; size];
            assert_eq!(round_trip(&message), message);
        }
    }

    #[test]
    fn test_decrypt_rejects_truncated_ciphertext() {
        let (e, d, n) = keys();
        let encrypted = encrypt_bytes(b"hello", e, n).unwrap();
        assert_eq!(
            decrypt_bytes(&encrypted[..encrypted.len() - 1], d, n),
            Err(RsaError::InvalidCiphertextLength { block_size: 64 })
        );
    }

    #[test]
    fn test_decrypt_with_wrong_key_fails() {
        let (e, _, n) = keys();
        let (_, wrong_d, _) = generate_keys(&BigUint::from(65537u32), 512);
        // Several blocks, so a wrong key passing the marker check by chance is negligible
        let encrypted = encrypt_bytes(&b"secret".repeat(50), e, n).unwrap();
        assert_eq!(
            decrypt_bytes(&encrypted, &wrong_d, n),
            Err(RsaError::DecryptionFailed)
        );
    }

    #[test]
    fn test_modulus_too_small() {
        let n = BigUint::from(0xffffu32);
        let key = BigUint::from(3u32);
        assert_eq!(
            encrypt_bytes(b"x", &key, &n),
            Err(RsaError::ModulusTooSmall)
        );
    }
}
