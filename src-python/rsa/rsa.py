"""
Textbook RSA.

Messages are split into blocks and each block is encrypted independently. Every
block of plaintext is prefixed with a single 0x01 marker byte before encryption so
that:

* the integer being encrypted is always strictly less than ``n`` (a block holds
  ``k - 2`` data bytes, where ``k`` is the byte length of ``n``), and
* leading zero bytes in the plaintext survive the integer round trip.

Each ciphertext block is exactly ``k`` bytes long.

This is an educational implementation: there is no randomized padding (e.g. OAEP),
so it must not be used to protect real data.
"""

import hashlib

from .utils.codecs import bytes_to_int, int_to_bytes
from .utils.modular_arithmetic import mod_inv
from .utils.rabin_miller import choose_prime

_BLOCK_MARKER = b"\x01"


def generate_keys(*, e: int = 65537, key_size: int = 2048) -> tuple[int, int, int]:
    """
    Generate a public and private key pair for RSA encryption. The public key consists
    of the exponent 'e' and modulus 'n', while the private key consists of the exponent
    'd' and modulus 'n'. Two distinct primes 'p' and 'q' are chosen so that their
    product 'n' has exactly 'key_size' bits, and 'e' is invertible modulo φ(n).

    Args:
        e (int, optional): The public exponent. Must be odd and at least 3. Defaults
            to 65537, which is a common choice for RSA.
        key_size (int, optional): The desired key size in bits. Defaults to 2048.
    Returns:
        tuple[int, int, int]: A tuple containing the public exponent 'e', private
            exponent 'd', and modulus 'n'.
    Raises:
        ValueError: If 'e' or 'key_size' is invalid.
    """
    if e < 3 or e % 2 == 0:
        raise ValueError("Public exponent e must be odd and at least 3")
    if key_size < 32:
        raise ValueError("Key size must be at least 32 bits")

    p_bits = key_size // 2
    q_bits = key_size - p_bits
    while True:
        p = choose_prime(p_bits)
        q = choose_prime(q_bits)
        n = p * q
        if p == q or n.bit_length() != key_size:
            continue

        # For two primes p and q, the totient φ(n) is (p - 1)(q - 1)
        totient = (p - 1) * (q - 1)
        try:
            d = mod_inv(e, totient)
        except ValueError:
            # gcd(e, φ(n)) != 1: try again with new primes
            continue
        return e, d, n


def encrypt_value(plain_text: int, key: int, n: int) -> int:
    """
    Encrypt an integer using the RSA encryption algorithm: plain_text^key mod n.

    Args:
        plain_text (int): The plaintext, which must satisfy 0 <= plain_text < n.
        key (int): The encryption key (public exponent).
        n (int): The modulus used for encryption.
    Returns:
        int: The ciphertext.
    Raises:
        ValueError: If plain_text is out of range.
    """
    if not 0 <= plain_text < n:
        raise ValueError("Plaintext value must be in the range [0, n)")
    return pow(plain_text, key, n)


def decrypt_value(cipher_text: int, key: int, n: int) -> int:
    """
    Decrypt an integer using the RSA decryption algorithm: cipher_text^key mod n.

    Args:
        cipher_text (int): The ciphertext.
        key (int): The decryption key (private exponent).
        n (int): The modulus used for decryption.
    Returns:
        int: The plaintext.
    """
    return pow(cipher_text, key, n)


def _block_sizes(n: int) -> tuple[int, int]:
    """Return (plaintext data bytes per block, ciphertext bytes per block) for n."""
    cipher_block = (n.bit_length() + 7) // 8
    plain_block = cipher_block - 2  # one byte for the marker, one so value < n
    if plain_block < 1:
        raise ValueError("Modulus is too small to encrypt data")
    return plain_block, cipher_block


def encrypt_bytes(plain_bytes: bytes, key: int, n: int) -> bytes:
    """
    Encrypt a byte string block by block with key 'key' and modulus 'n'.

    Args:
        plain_bytes (bytes): The plaintext message.
        key (int): The encryption key (public exponent).
        n (int): The modulus used for encryption.
    Returns:
        bytes: The encrypted message, a whole number of blocks of the byte length
            of 'n'.
    """
    plain_block, cipher_block = _block_sizes(n)

    encrypted = bytearray()
    for i in range(0, len(plain_bytes), plain_block):
        value = bytes_to_int(_BLOCK_MARKER + plain_bytes[i : i + plain_block])
        encrypted += int_to_bytes(encrypt_value(value, key, n)).rjust(
            cipher_block, b"\x00"
        )
    return bytes(encrypted)


def decrypt_bytes(encrypted_bytes: bytes, key: int, n: int) -> bytes:
    """
    Decrypt a byte string produced by 'encrypt_bytes' with key 'key' and modulus 'n'.

    Args:
        encrypted_bytes (bytes): The encrypted message.
        key (int): The decryption key (private exponent).
        n (int): The modulus used for decryption.
    Returns:
        bytes: The decrypted message.
    Raises:
        ValueError: If the ciphertext is malformed or the key does not match.
    """
    _, cipher_block = _block_sizes(n)
    if len(encrypted_bytes) % cipher_block != 0:
        raise ValueError(
            f"Ciphertext length must be a multiple of the block size ({cipher_block})"
        )

    decrypted = bytearray()
    for i in range(0, len(encrypted_bytes), cipher_block):
        value = bytes_to_int(encrypted_bytes[i : i + cipher_block])
        block = int_to_bytes(decrypt_value(value, key, n))
        if not block.startswith(_BLOCK_MARKER):
            raise ValueError("Decryption failed: wrong key or corrupted ciphertext")
        decrypted += block[1:]
    return bytes(decrypted)


def sign_message(message: bytes, key: int, n: int) -> bytes:
    """
    Sign a message with textbook RSA. The message is hashed with SHA-256 and the
    digest is raised to the private exponent. The signature can be checked with
    'verify_signature' and the matching public key.

    Args:
        message (bytes): The message to be signed.
        key (int): The signing key (private exponent).
        n (int): The modulus used for signing. Must be larger than 256 bits.
    Returns:
        bytes: The signature, the byte length of 'n'.
    """
    digest = bytes_to_int(hashlib.sha256(message).digest())
    signature = encrypt_value(digest, key, n)
    return int_to_bytes(signature).rjust((n.bit_length() + 7) // 8, b"\x00")


def verify_signature(message: bytes, signature: bytes, key: int, n: int) -> bool:
    """
    Check a signature produced by 'sign_message'.

    Args:
        message (bytes): The message that was signed.
        signature (bytes): The signature to check.
        key (int): The verification key (public exponent).
        n (int): The modulus.
    Returns:
        bool: True if the signature is valid for the message.
    """
    digest = bytes_to_int(hashlib.sha256(message).digest())
    return decrypt_value(bytes_to_int(signature), key, n) == digest
