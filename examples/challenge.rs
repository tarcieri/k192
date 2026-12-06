//! Reproduce the public ECDLP PoC||GTFO point and check a submitted scalar.
use k192::{NonZeroScalar, PublicKey, elliptic_curve::sec1::ToSec1Point};
use sha2::{Digest, Sha256};

const SEED: &[u8] = b"PoC||GTFO-secp192k1";

fn challenge_point() -> PublicKey {
    let mut digest = Sha256::digest(SEED);
    let mut compressed = [0u8; 25];
    compressed[0] = 0x02;
    loop {
        compressed[1..].copy_from_slice(&digest[..24]);
        if let Ok(point) = PublicKey::from_sec1_bytes(&compressed) {
            return point;
        }
        digest = Sha256::digest(digest);
    }
}

fn check_candidate(q: &PublicKey, candidate: &str) -> Result<(), &'static str> {
    let d = candidate
        .parse::<NonZeroScalar>()
        .map_err(|_| "expected a nonzero secp192k1 scalar encoded as 48 hex digits")?;
    if PublicKey::from_secret_scalar(&d) != *q {
        return Err("incorrect scalar");
    }
    Ok(())
}

fn main() -> Result<(), &'static str> {
    let mut args = std::env::args().skip(1);
    let candidate = args.next();
    if args.next().is_some() {
        return Err("expected at most one candidate scalar");
    }

    let q = challenge_point();
    println!("{:x}", q.to_sec1_point(true));
    if let Some(candidate) = candidate {
        check_candidate(&q, &candidate)?;
        println!("dG = Q");
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use k192::AffinePoint;

    #[test]
    fn challenge_point_matches_openssl() {
        assert_eq!(
            format!("{:x}", challenge_point().to_sec1_point(true)),
            "027218f97e3d91623e5072d8dffe7d5e26ab59851c428887f6"
        );
    }

    #[test]
    fn checks_a_known_discrete_log() {
        let g = PublicKey::from_affine(AffinePoint::GENERATOR).unwrap();
        let one = "000000000000000000000000000000000000000000000001";
        assert_eq!(check_candidate(&g, one), Ok(()));
        assert_eq!(
            check_candidate(&challenge_point(), one),
            Err("incorrect scalar")
        );
        assert!(check_candidate(&g, "1").is_err());
    }
}
