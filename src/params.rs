//! SEC 2 §2.2.1 base-field modulus and generator order.
#![allow(
    deprecated,
    reason = "primefield 0.14.0 uses Uint::bits in monty_field_params!"
)]

pub(super) const ORDER_HEX: &str = "fffffffffffffffffffffffe26f2fc170f69466a74defd8d";

pub(super) mod base {
    use elliptic_curve::bigint::U192;

    primefield::monty_field_params! {
        name: FieldParams,
        modulus: "fffffffffffffffffffffffffffffffffffffffeffffee37",
        uint: U192,
        byte_order: primefield::ByteOrder::BigEndian,
        multiplicative_generator: 3,
        doc: "Base field of secp192k1."
    }
}

pub(super) mod scalar {
    use super::ORDER_HEX;
    use elliptic_curve::bigint::U192;

    primefield::monty_field_params! {
        name: ScalarParams,
        modulus: ORDER_HEX,
        uint: U192,
        byte_order: primefield::ByteOrder::BigEndian,
        multiplicative_generator: 2,
        doc: "Scalar field of secp192k1."
    }
}
