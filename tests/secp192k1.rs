use k192::{
    NonZeroScalar, ProjectivePoint, PublicKey, Scalar,
    elliptic_curve::{bigint::U192, sec1::ToSec1Point},
};

#[test]
fn scalar_multiples_match_openssl() {
    // Compressed SEC1 outputs from OpenSSL's named secp192k1 group.
    for (d, sec1) in [
        (
            "000000000000000000000000000000000000000000000001",
            "03db4ff10ec057e9ae26b07d0280b7f4341da5d1b1eae06c7d",
        ),
        (
            "000000000000000000000000000000000000000000000002",
            "03f091cf6331b1747684f5d2549cd1d4b3a8bed93b94f93cb6",
        ),
        (
            "000000000000000000000000000000000000000000000003",
            "026e43b7dcae2fd5e0bf2a1ba7615ca3b9065487c9a67b4583",
        ),
        (
            "0123456789abcdef0123456789abcdef0123456789abcdef",
            "02d0cb7c126cbcdb3521f5e23880fc4dde1f1afd4bea9ec419",
        ),
        (
            "fffffffffffffffffffffffe26f2fc170f69466a74defd8c",
            "02db4ff10ec057e9ae26b07d0280b7f4341da5d1b1eae06c7d",
        ),
    ] {
        let scalar: NonZeroScalar = d.parse().unwrap();
        let public = PublicKey::from_secret_scalar(&scalar);
        assert_eq!(format!("{:x}", public.to_sec1_point(true)), sec1);
        for compressed in [true, false] {
            let encoded = public.to_sec1_point(compressed);
            assert_eq!(
                PublicKey::from_sec1_bytes(encoded.as_bytes()).unwrap(),
                public
            );
        }
    }
}

#[test]
fn generator_order_and_identity() {
    let g = ProjectivePoint::GENERATOR;
    let identity = ProjectivePoint::IDENTITY;
    let n_minus_one: NonZeroScalar = "fffffffffffffffffffffffe26f2fc170f69466a74defd8c"
        .parse()
        .unwrap();
    assert_eq!(g * n_minus_one.as_ref() + g, identity);
    assert_eq!(g * Scalar::ZERO, identity);
    assert_eq!(g + identity, g);
    assert_eq!(g + g + g, g * Scalar::from(3u64));
}

#[test]
fn rejects_invalid_scalar_representations() {
    for invalid in [
        "000000000000000000000000000000000000000000000000", // zero
        "fffffffffffffffffffffffe26f2fc170f69466a74defd8d", // n
        "fffffffffffffffffffffffe26f2fc170f69466a74defd8e", // n + 1
    ] {
        assert!(invalid.parse::<NonZeroScalar>().is_err());
    }
}

#[test]
fn rejects_invalid_sec1_points() {
    assert!(PublicKey::from_sec1_bytes(&[0]).is_err()); // infinity
    let mut compressed = [0u8; 25];
    compressed[0] = 2;
    for x in [
        "5499a4c10ac1b1aee92c6fa06ace59b4039e5885e71300ab", // first challenge digest, no y
        "fffffffffffffffffffffffffffffffffffffffeffffee38", // p + 1, would lift as x = 1
    ] {
        compressed[1..].copy_from_slice(&U192::from_be_hex(x).to_be_bytes());
        assert!(PublicKey::from_sec1_bytes(&compressed).is_err());
    }
    let mut uncompressed = ProjectivePoint::GENERATOR
        .to_sec1_point(false)
        .as_bytes()
        .to_vec();
    *uncompressed.last_mut().unwrap() ^= 1;
    assert!(PublicKey::from_sec1_bytes(&uncompressed).is_err());
}
