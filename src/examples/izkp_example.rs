use num_bigint::BigInt;

fn exec() {
    println!("SUPAY CLI - ZKP example ");

    let secret = BigInt::from(3);

    //public
    let prime = BigInt::from(17);
    let generator = BigInt::from(5);
    let public_key = generator.pow(secret);


    //1. prover generates the commitment
    let random_number =  rand::thread_rng().gen_range(0..prime);
    let commitment = supay::zkp::izkp::prover::commitment(&random_number,
                                                        &generator, 
                                                        &prime);
    println!("Prover's sends commitment: {}", commitment);

    //2. verifier generates the challenge
    let challenge = supay::zkp::izkp::verifier::generate_challenge(&prime);
    println!("Verifier's generated challenge: {}", challenge);

    //3. prover generates the proof
    let proof = supay::zkp::izkp::prover::generate_proof(&generator, 
                                                        &prime, 
                                                        &random_number, 
                                                        &challenge, 
                                                        &secret);
    println!("Prover's generated proof: {}", proof);

    //4. verifier verifies the proof
    let is_valid = supay::zkp::izkp::verifier::verify_proof(&generator, 
                                                        &prime, 
                                                        &public_key, 
                                                        &challenge, 
                                                        &proof);
    println!("Verifier's verifies the proof: {}", is_valid);
}
