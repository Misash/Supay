use num_bigint::BigInt;

fn main() {
    println!("SUPAY CLI - ZKP example ");

    // Secret key 
    let secret = BigInt::from(3);

    // Public parameters
    let prime = BigInt::from(17);
    let generator = BigInt::from(5);
    let public_key = generator.modpow(&secret, &prime);

    //1. prover generates the commitment with a random number
    let random_number = supay::zkp::izkp::prover::generate_random_number(&prime);
    let commitment = supay::zkp::izkp::prover::commitment(&random_number,
                                                        &generator, 
                                                        &prime);
                                                        
    println!("Prover's generated random number: {}", random_number);
    println!("Prover's sends commitment: {}", commitment);

    //2. verifier generates the challenge
    let challenge = supay::zkp::izkp::verifier::generate_challenge(&prime);
    println!("Verifier's generated challenge: {}", challenge);

    //3. prover generates the proof
    let proof = supay::zkp::izkp::prover::generate_proof(
                                                        &prime, 
                                                        &random_number, 
                                                        &challenge,
                                                        &secret);
    println!("Prover's generated proof: {}", proof);

    //4. verifier verifies the proof
    let is_valid = supay::zkp::izkp::verifier::verify_proof(&commitment,
                                                            &generator, 
                                                            &proof, 
                                                            &public_key, 
                                                            &challenge, 
                                                            &prime);


    println!("Verifier's verifies the proof: {}", is_valid);
}
