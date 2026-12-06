use crate::{Secp192k1, params::scalar::ScalarParams};
use elliptic_curve::{
    Curve, PrimeField,
    bigint::{U192, modular::ConstMontyParams},
    scalar::{FromUintUnchecked, IsHigh},
    subtle::{Choice, ConstantTimeEq, ConstantTimeGreater, CtOption},
};

primefield::monty_field_element! {
    name: Scalar,
    params: ScalarParams,
    uint: U192,
    doc: "A secp192k1 scalar modulo the order of the standard generator."
}

primefield::monty_field_arithmetic! {
    name: Scalar,
    params: ScalarParams,
    uint: U192
}

primefield::monty_field_reduce! {
    name: Scalar,
    params: ScalarParams,
    uint: U192,
}

elliptic_curve::scalar_impls!(Secp192k1, Scalar);
primeorder::wnaf::impl_wnaf_size_for_scalar!(Scalar);

impl AsRef<Scalar> for Scalar {
    fn as_ref(&self) -> &Self {
        self
    }
}

impl FromUintUnchecked for Scalar {
    type Uint = U192;

    fn from_uint_unchecked(uint: U192) -> Self {
        Self::from_uint_unchecked(uint)
    }
}

impl IsHigh for Scalar {
    fn is_high(&self) -> Choice {
        const HALF_ORDER: U192 = Secp192k1::ORDER.as_ref().shr_vartime(1);
        self.to_canonical().ct_gt(&HALF_ORDER)
    }
}

#[cfg(test)]
mod tests {
    use super::{Scalar, U192};
    primefield::test_primefield!(Scalar, U192);
}
