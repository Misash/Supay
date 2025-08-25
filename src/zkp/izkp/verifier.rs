use num_bigint::BigInt;
use crate::utils::{module, random_bigint};

pub fn verify_proof(
    commitment: &BigInt,
    generator: &BigInt, 
    proof: &BigInt, 
    public_key: &BigInt, 
    challenge: &BigInt, 
    prime: &BigInt) -> bool {
    let left = module(commitment, prime);
    let right = module(&(generator.modpow(proof, prime) * public_key.modpow(challenge, prime)), prime);
    left == right
}

pub fn generate_challenge(
    prime: &BigInt) -> BigInt {
    random_bigint(prime)
}