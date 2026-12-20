use num_bigint::{BigUint, RandBigInt};
use num_traits::{One, Zero};
use rand::thread_rng;

pub fn is_prime(n: &BigUint, k: u32) -> bool {
    let zero = BigUint::zero();
    let one = BigUint::one();
    let two = BigUint::from(2u32);

    if n < &two {
        return false;
    }
    if n == &two || n == &BigUint::from(3u32) {
        return true;
    }
    if n % &two == zero {
        return false;
    }

    // Write n-1 as 2^r * d where d is odd
    let n_minus_1 = n - &one;
    let mut r = 0u32;
    let mut d = n_minus_1.clone();
    while &d % &two == BigUint::zero() {
        r += 1;
        d /= &two;
    }
    // r >= 1 here: n is odd so n-1 is even, guaranteeing at least one iteration above.

    let mut rng = thread_rng();

    'outer: for _ in 0..k {
        let a = rng.gen_biguint_range(&two, &(n - &one));
        let mut x = a.modpow(&d, n);

        if x == one || x == n_minus_1 {
            continue;
        }

        // Use `1..r` instead of `0..r-1` to avoid a u32 underflow if r were ever 0.
        for _ in 1..r {
            x = x.modpow(&two, n);
            if x == n_minus_1 {
                continue 'outer;
            }
        }
        return false;
    }

    true
}

pub fn get_random_odd_number(num_bits: usize) -> BigUint {
    assert!(num_bits > 1, "Number of bits must be at least 2");

    let mut rng = thread_rng();
    let lower = BigUint::one() << (num_bits - 2);
    let upper = (BigUint::one() << (num_bits - 1)) - BigUint::one();
    // gen_biguint_range is [lower, upper), so upper+1 to make it inclusive
    let r = rng.gen_biguint_range(&lower, &(upper + BigUint::one()));
    r * BigUint::from(2u32) + BigUint::one()
}

pub fn choose_prime(num_bits: usize) -> BigUint {
    let mut n = get_random_odd_number(num_bits);
    while !is_prime(&n, 5) {
        n = get_random_odd_number(num_bits);
    }
    n
}

#[cfg(test)]
mod tests {
    use super::*;

    // -----------------------------------------------------------------------
    // is_prime
    // -----------------------------------------------------------------------

    #[test]
    fn test_is_prime_base_cases() {
        assert!(!is_prime(&BigUint::from(0u32), 5));
        assert!(!is_prime(&BigUint::from(1u32), 5));
        assert!(is_prime(&BigUint::from(2u32), 5));
        assert!(is_prime(&BigUint::from(3u32), 5));
        assert!(!is_prime(&BigUint::from(4u32), 5));
    }

    #[test]
    fn test_is_prime_small_primes() {
        let primes: &[u32] = &[
            5, 7, 11, 13, 17, 19, 23, 29, 31, 37, 41, 43, 47, 101, 104729,
        ];
        for &p in primes {
            assert!(is_prime(&BigUint::from(p), 5), "{p} should be prime");
        }
    }

    #[test]
    fn test_is_prime_small_composites() {
        let composites: &[u32] = &[9, 10, 15, 21, 25, 27, 49, 100, 1000];
        for &c in composites {
            assert!(!is_prime(&BigUint::from(c), 5), "{c} should be composite");
        }
    }

    #[test]
    fn test_is_prime_even_numbers() {
        for n in [6u32, 8, 100, 1024, 65536] {
            assert!(!is_prime(&BigUint::from(n), 5), "{n} should not be prime");
        }
    }

    // -----------------------------------------------------------------------
    // get_random_odd_number
    // -----------------------------------------------------------------------

    #[test]
    #[should_panic]
    fn test_get_random_odd_number_panics_on_one_bit() {
        get_random_odd_number(1);
    }

    #[test]
    fn test_get_random_odd_number_is_always_odd() {
        let two = BigUint::from(2u32);
        for bits in [2, 4, 8, 16, 64] {
            for _ in 0..50 {
                let n = get_random_odd_number(bits);
                assert_eq!(
                    &n % &two,
                    BigUint::one(),
                    "result should be odd for bits={bits}"
                );
            }
        }
    }

    #[test]
    fn test_get_random_odd_number_has_correct_bit_length() {
        for bits in [2usize, 4, 8, 16, 64] {
            for _ in 0..50 {
                let n = get_random_odd_number(bits);
                assert_eq!(
                    n.bits() as usize,
                    bits,
                    "bit length should be {bits}, got {}",
                    n.bits()
                );
            }
        }
    }

    // -----------------------------------------------------------------------
    // choose_prime
    // -----------------------------------------------------------------------

    #[test]
    fn test_choose_prime_result_is_prime() {
        for bits in [8usize, 16, 32] {
            let p = choose_prime(bits);
            assert!(
                is_prime(&p, 10),
                "choose_prime({bits}) returned {p}, which is not prime"
            );
        }
    }

    #[test]
    fn test_choose_prime_has_correct_bit_length() {
        for bits in [8usize, 16, 32] {
            let p = choose_prime(bits);
            assert_eq!(
                p.bits() as usize,
                bits,
                "choose_prime({bits}) should have {bits} bits, got {}",
                p.bits()
            );
        }
    }
}
