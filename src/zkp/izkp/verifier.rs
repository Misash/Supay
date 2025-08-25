use num_bigint::BigInt;
use crate::utils::module;


pub fn verify_proof -> bool(
    commitment: &BigInt,
    generator: &BigInt, 
    proof: &BigInt, 
    public_key: &BigInt, 
    challenge: &BigInt, 
    prime: &BigInt) -> bool {
    let left = module(commitment, prime);
    let right = module(&(generator.pow(proof) * public_key.pow(challenge)), prime);
    left == right
}

pub fn generate_challenge -> BigInt(
    prime: &BigInt) -> BigInt {
    rand::thread_rng().gen_range(0..prime);
}