use num_bigint::BigInt;
use crate::utils::module;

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
    module(&(random_number - challenge * secret), prime)
}
