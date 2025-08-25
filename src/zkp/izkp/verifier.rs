use num_bigint::BigInt;
use crate::utils::module;
use rand::Rng;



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
    let max_u32 = u32::MAX as u64;
    let random_u32 = rand::thread_rng().gen_range(0..max_u32);
    module(&BigInt::from(random_u32), prime)
}