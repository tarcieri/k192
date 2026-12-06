#![no_std]
#![forbid(unsafe_code)]
#![doc = include_str!("../README.md")]

mod field;
mod params;
mod scalar;

pub use elliptic_curve;
pub use scalar::Scalar;

use elliptic_curve::{
    Curve, CurveArithmetic, PrimeCurve, PrimeCurveArithmetic,
    bigint::{Odd, U192},
    consts::U24,
    hazmat::FieldArithmetic,
    point::PointCompression,
};
use field::FieldElement;
use params::ORDER_HEX;
use primeorder::{PrimeCurveParams, mul_backend::VariableOnly, point_arithmetic::EquationAIsZero};

/// SEC 2 secp192k1. FOR THE LOVE OF GOD DO NOT ACTUALLY USE THIS CURVE.
#[derive(Clone, Copy, Debug, Default, Eq, Ord, PartialEq, PartialOrd)]
pub struct Secp192k1;

/// An affine point on the challenge curve.
pub type AffinePoint = primeorder::AffinePoint<Secp192k1>;
/// A projective point on the challenge curve.
pub type ProjectivePoint = primeorder::ProjectivePoint<Secp192k1>;
/// A nonidentity point, with checked SEC1 decoding.
pub type PublicKey = elliptic_curve::PublicKey<Secp192k1>;
/// A canonical nonzero scalar, as required for a challenge submission.
pub type NonZeroScalar = elliptic_curve::NonZeroScalar<Secp192k1>;

impl Curve for Secp192k1 {
    type FieldBytesSize = U24;
    type Uint = U192;
    const ORDER: Odd<U192> = Odd::<U192>::from_be_hex(ORDER_HEX);
}

impl PrimeCurve for Secp192k1 {}

impl PointCompression for Secp192k1 {
    const COMPRESS_POINTS: bool = true;
}

impl CurveArithmetic for Secp192k1 {
    type AffinePoint = AffinePoint;
    type ProjectivePoint = ProjectivePoint;
    type Scalar = Scalar;
}

impl FieldArithmetic for Secp192k1 {
    type FieldElement = FieldElement;
}

impl PrimeCurveArithmetic for Secp192k1 {
    type CurveGroup = ProjectivePoint;
}

// SEC 2 v2, §2.2.1. The curve has prime order and cofactor one.
impl PrimeCurveParams for Secp192k1 {
    type PointArithmetic = EquationAIsZero;
    type Backend = VariableOnly;

    const EQUATION_A: FieldElement = FieldElement::ZERO;
    const EQUATION_B: FieldElement = FieldElement::from_u64(3);
    const GENERATOR: (FieldElement, FieldElement) = (
        FieldElement::from_hex_vartime("db4ff10ec057e9ae26b07d0280b7f4341da5d1b1eae06c7d"),
        FieldElement::from_hex_vartime("9b2f2f6d9c5628a7844163d015be86344082aa88d95e2f9d"),
    );
}
