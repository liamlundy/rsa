import pytest
from rsa.rsa import (
    decrypt_bytes,
    encrypt_bytes,
    generate_keys,
    sign_message,
    verify_signature,
)


@pytest.fixture(scope="module")
def keys():
    return generate_keys(key_size=512)


def test_key_generation(keys):
    e, d, n = keys
    assert e == 65537
    assert n.bit_length() == 512
    assert pow(pow(7, e, n), d, n) == 7


@pytest.mark.parametrize("key_size", [32, 33, 255, 256])
def test_key_size_is_exact(key_size):
    _, _, n = generate_keys(key_size=key_size)
    assert n.bit_length() == key_size


@pytest.mark.parametrize("e", [0, 1, 2, 4, 65536])
def test_invalid_public_exponent(e):
    with pytest.raises(ValueError):
        generate_keys(e=e, key_size=64)


@pytest.mark.parametrize(
    "message",
    [
        b"",
        b"abcderfg12345678",
        "unicode: héllo wörld ✓".encode(),
        b"\x00\x00leading zeros",
        b"trailing zeros\x00\x00",
        b"\xff" * 200,  # chunks whose integer value would exceed n without framing
        bytes(range(256)) * 3,
    ],
)
def test_encrypt_decrypt_round_trip(keys, message):
    e, d, n = keys
    encrypted = encrypt_bytes(message, e, n)
    assert len(encrypted) % 64 == 0
    assert decrypt_bytes(encrypted, d, n) == message


def test_round_trip_at_block_boundaries(keys):
    e, d, n = keys
    block = (n.bit_length() + 7) // 8 - 2
    for size in [block - 1, block, block + 1, 2 * block]:
        message = b"\x80" * size
        assert decrypt_bytes(encrypt_bytes(message, e, n), d, n) == message


def test_decrypt_rejects_truncated_ciphertext(keys):
    e, d, n = keys
    encrypted = encrypt_bytes(b"hello", e, n)
    with pytest.raises(ValueError):
        decrypt_bytes(encrypted[:-1], d, n)


def test_decrypt_with_wrong_key_fails():
    e, _, n = generate_keys(key_size=512)
    _, wrong_d, _ = generate_keys(key_size=512)
    # Several blocks, so a wrong key passing the marker check by chance is negligible
    encrypted = encrypt_bytes(b"secret" * 50, e, n)
    with pytest.raises(ValueError):
        decrypt_bytes(encrypted, wrong_d, n)


def test_sign_and_verify(keys):
    e, d, n = keys
    signature = sign_message(b"message", d, n)
    assert len(signature) == 64
    assert verify_signature(b"message", signature, e, n)
    assert not verify_signature(b"tampered", signature, e, n)
