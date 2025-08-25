use num_bigint::BigInt;
use crate::utils::{module, random_bigint};

pub fn commitment(
    random_number: &BigInt,
    generator: &BigInt, 
    prime: &BigInt) -> BigInt {
    module(&generator.modpow(random_number, prime), prime)
}


pub fn generate_proof(
    prime: &BigInt,
    random_number: &BigInt, 
    challenge: &BigInt,
    secret: &BigInt) -> BigInt {
    let phi = prime - BigInt::from(1);
    module(&(random_number - challenge * secret), &phi)
}


pub fn generate_random_number(prime: &BigInt) -> BigInt {
    let mut r = random_bigint(prime);
    if r == BigInt::from(0) {
        r = BigInt::from(1);
    }
    r
}
