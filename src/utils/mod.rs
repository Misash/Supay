use num_bigint::BigInt;
use num_traits::Signed;

pub fn module(a: &BigInt, n: &BigInt) -> BigInt {
    let mut r = a % n;
    if r.is_negative() {
        r += n;
    }
    r
}
