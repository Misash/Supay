use num_bigint::BigInt;

fn main() {
    println!("SUPAY CLI - Cryptography library ");

    supay::zkp::izkp();
    supay::zkp::nizkp();

    let result = supay::utils::module(&BigInt::from(25), &BigInt::from(5));
    println!("Module result: {}", result);
}
