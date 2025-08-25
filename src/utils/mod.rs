use num_bigint::{BigInt, RandBigInt};
use num_traits::Signed;
use rand::thread_rng;

pub fn module(a: &BigInt, n: &BigInt) -> BigInt {
    let mut r = a % n;
    if r.is_negative() {
        r += n;
    }
    r
}

pub fn random_bigint(upper_bound: &BigInt) -> BigInt {
    let mut rng = thread_rng();
    rng.gen_bigint_range(&BigInt::from(0), upper_bound)
}

pub fn random_bigint_bits(bits: u64) -> BigInt {
    let mut rng = thread_rng();
    rng.gen_bigint(bits)
}
