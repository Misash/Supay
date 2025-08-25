use num_bigint::BigInt;
use crate::utils::module;

pub fn commitment -> BigInt(
    random_number: &BigInt,
    generator: &BigInt, 
    prime: &BigInt) -> BigInt {
    module(&generator.pow(random_number), prime)
}


pub fn generate_proof -> BigInt(
    generator: &BigInt, 
    prime: &BigInt,
    random_number: &BigInt, 
    challenge: &BigInt,
    secret: &BigInt) -> BigInt {
    module(&random_number - challenge * secret, prime);
}
