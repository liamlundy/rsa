use criterion::{BenchmarkId, Criterion, criterion_group, criterion_main};
use num_bigint::BigUint;

use rsa_rust::rabin_miller::{choose_prime, is_prime};
use rsa_rust::rsa::{decrypt_bytes, encrypt_bytes, generate_keys};

const SHORT_MESSAGE: &[u8] = b"Hello, RSA benchmark!";
const LONG_MESSAGE: &[u8] = &[b'A'; 4096];

// ---------------------------------------------------------------------------
// Key generation
// ---------------------------------------------------------------------------

fn bench_keygen(c: &mut Criterion) {
    let e = BigUint::from(65537u32);
    let mut group = c.benchmark_group("keygen");
    for key_size in [512usize, 1024] {
        group.bench_with_input(
            BenchmarkId::from_parameter(format!("{key_size}bit")),
            &key_size,
            |b, &ks| b.iter(|| generate_keys(&e, ks)),
        );
    }
    group.finish();
}

// ---------------------------------------------------------------------------
// Encryption
// ---------------------------------------------------------------------------

fn bench_encrypt(c: &mut Criterion) {
    let e = BigUint::from(65537u32);
    let mut group = c.benchmark_group("encrypt");
    for key_size in [512usize, 1024, 2048] {
        let (pub_key, _, n) = generate_keys(&e, key_size);
        group.bench_with_input(
            BenchmarkId::new("short", format!("{key_size}bit")),
            &(&pub_key, &n),
            |b, (k, n)| b.iter(|| encrypt_bytes(SHORT_MESSAGE, k, n)),
        );
        group.bench_with_input(
            BenchmarkId::new("long_4k", format!("{key_size}bit")),
            &(&pub_key, &n),
            |b, (k, n)| b.iter(|| encrypt_bytes(LONG_MESSAGE, k, n)),
        );
    }
    group.finish();
}

// ---------------------------------------------------------------------------
// Decryption
// ---------------------------------------------------------------------------

fn bench_decrypt(c: &mut Criterion) {
    let e = BigUint::from(65537u32);
    let mut group = c.benchmark_group("decrypt");
    for key_size in [512usize, 1024, 2048] {
        let (pub_key, priv_key, n) = generate_keys(&e, key_size);
        let short_enc = encrypt_bytes(SHORT_MESSAGE, &pub_key, &n).unwrap();
        let long_enc = encrypt_bytes(LONG_MESSAGE, &pub_key, &n).unwrap();
        group.bench_with_input(
            BenchmarkId::new("short", format!("{key_size}bit")),
            &(&priv_key, &n, &short_enc),
            |b, (k, n, ct)| b.iter(|| decrypt_bytes(ct, k, n)),
        );
        group.bench_with_input(
            BenchmarkId::new("long_4k", format!("{key_size}bit")),
            &(&priv_key, &n, &long_enc),
            |b, (k, n, ct)| b.iter(|| decrypt_bytes(ct, k, n)),
        );
    }
    group.finish();
}

// ---------------------------------------------------------------------------
// Primality / prime generation
// ---------------------------------------------------------------------------

fn bench_is_prime(c: &mut Criterion) {
    // Small known prime
    let small_prime = BigUint::from(104729u32);
    // 1024-bit prime from RFC 2409 (Oakley Group 2), the same input as the Python
    // benchmark
    let large_prime = BigUint::parse_bytes(
        concat!(
            "ffffffffffffffffc90fdaa22168c234c4c6628b80dc1cd1",
            "29024e088a67cc74020bbea63b139b22514a08798e3404dd",
            "ef9519b3cd3a431b302b0a6df25f14374fe1356d6d51c245",
            "e485b576625e7ec6f44c42e9a637ed6b0bff5cb6f406b7ed",
            "ee386bfb5a899fa5ae9f24117c4b1fe649286651ece65381",
            "ffffffffffffffff",
        )
        .as_bytes(),
        16,
    )
    .unwrap();

    let mut group = c.benchmark_group("is_prime");
    group.bench_function("small_104729", |b| b.iter(|| is_prime(&small_prime, 5)));
    group.bench_function("large_1024bit", |b| b.iter(|| is_prime(&large_prime, 5)));
    group.finish();
}

fn bench_choose_prime(c: &mut Criterion) {
    let mut group = c.benchmark_group("choose_prime");
    for bits in [128usize, 256] {
        group.bench_with_input(
            BenchmarkId::from_parameter(format!("{bits}bit")),
            &bits,
            |b, &n| b.iter(|| choose_prime(n)),
        );
    }
    group.finish();
}

criterion_group!(
    benches,
    bench_keygen,
    bench_encrypt,
    bench_decrypt,
    bench_is_prime,
    bench_choose_prime
);
criterion_main!(benches);
