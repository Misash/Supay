mod izkp;
mod nizkp;

pub fn izkp() {
    izkp::izkp_schnorr();
}

pub fn nizkp() {
    nizkp::nizkp_fiat_shamir();
}



