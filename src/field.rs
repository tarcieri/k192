use crate::params::base::FieldParams;
use elliptic_curve::{
    PrimeField,
    bigint::{U192, modular::ConstMontyParams},
    ops::BatchInvert,
    subtle::{Choice, ConstantTimeEq, CtOption},
};

primefield::monty_field_element! {
    name: FieldElement,
    params: FieldParams,
    uint: U192,
    doc: "A secp192k1 coordinate modulo p."
}

primefield::monty_field_arithmetic! {
    name: FieldElement,
    params: FieldParams,
    uint: U192
}

impl BatchInvert for FieldElement {}

#[cfg(test)]
mod tests {
    use super::{FieldElement, U192};
    primefield::test_primefield!(FieldElement, U192);
}
