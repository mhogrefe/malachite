// Copyright © 2026 Mikhail Hogrefe
//
// This file is part of Malachite.
//
// Malachite is free software: you can redistribute it and/or modify it under the terms of the GNU
// Lesser General Public License (LGPL) as published by the Free Software Foundation; either version
// 3 of the License, or (at your option) any later version. See <https://www.gnu.org/licenses/>.

use core::str::FromStr;
use malachite_base::matrix::Matrix;
use malachite_base::num::modular::traits::{
    ModPowerOf2, ModPowerOf2AddMul, ModPowerOf2IsReduced, ModPowerOf2Mul, ModPowerOf2Neg,
    ModPowerOf2Sub, ModPowerOf2SubMul, ModPowerOf2SubMulAssign,
};
use malachite_base::test_util::generators::*;
use malachite_base::unsigned_matrix::UnsignedMatrix;

// A matrix of words reduced modulo $2^k$, from a fixed pseudorandom sequence chosen by
// `seed`.
fn pseudorandom_matrix(height: u64, width: u64, pow: u64, seed: u64) -> UnsignedMatrix<u64> {
    let mut state = seed.wrapping_mul(0x9e37_79b9_7f4a_7c15) | 1;
    let mut elements = Vec::new();
    for _ in 0..height * width {
        state ^= state << 13;
        state ^= state >> 7;
        state ^= state << 17;
        elements.push(state.mod_power_of_2(pow));
    }
    UnsignedMatrix::from_owned_elements(height, width, elements)
}

#[test]
fn test_mod_power_of_2_sub_mul_matrix() {
    let test = |c, a, b, pow: u64, out| {
        let c = UnsignedMatrix::<u8>::from_str(c).unwrap();
        let a = UnsignedMatrix::<u8>::from_str(a).unwrap();
        let b = UnsignedMatrix::<u8>::from_str(b).unwrap();

        let r = c.clone().mod_power_of_2_sub_mul(a.clone(), b.clone(), pow);
        assert!(r.is_valid());
        assert_eq!(r.to_string(), out);
        assert_eq!(c.clone().mod_power_of_2_sub_mul(a.clone(), &b, pow), r);
        assert_eq!(c.clone().mod_power_of_2_sub_mul(&a, b.clone(), pow), r);
        assert_eq!(c.clone().mod_power_of_2_sub_mul(&a, &b, pow), r);
        assert_eq!((&c).mod_power_of_2_sub_mul(&a, &b, pow), r);
        let mut d = c.clone();
        d.mod_power_of_2_sub_mul_assign(a.clone(), b.clone(), pow);
        assert_eq!(d, r);
        let mut d = c.clone();
        d.mod_power_of_2_sub_mul_assign(a.clone(), &b, pow);
        assert_eq!(d, r);
        let mut d = c.clone();
        d.mod_power_of_2_sub_mul_assign(&a, b.clone(), pow);
        assert_eq!(d, r);
        let mut d = c.clone();
        d.mod_power_of_2_sub_mul_assign(&a, &b, pow);
        assert_eq!(d, r);
    };
    test("[]_{0,0}", "[]_{0,0}", "[]_{0,0}", 3, "[]_{0,0}");
    test(
        "[1, 2, 3; 4, 0, 1]",
        "[]_{2,0}",
        "[]_{0,3}",
        3,
        "[1, 2, 3; 4, 0, 1]",
    );
    test("[]_{0,2}", "[]_{0,3}", "[1, 2; 3, 4; 0, 1]", 3, "[]_{0,2}");
    test("[3]", "[4]", "[2]", 3, "[3]");
    test(
        "[1, 2; 3, 4]",
        "[1, 2; 3, 4]",
        "[5, 6; 7, 0]",
        3,
        "[6, 4; 0, 2]",
    );
    test(
        "[6, 5; 4, 3]",
        "[1, 2, 3; 4, 5, 6]",
        "[6, 5; 4, 3; 2, 1]",
        4,
        "[2, 7; 12, 10]",
    );
    test(
        "[0, 0; 0, 0]",
        "[0, 0; 0, 0]",
        "[0, 0; 0, 0]",
        0,
        "[0, 0; 0, 0]",
    );
    test(
        "[255, 0; 1, 100]",
        "[200, 250; 100, 7]",
        "[254, 253; 3, 128]",
        8,
        "[161, 88; 180, 16]",
    );
}

#[test]
fn test_mod_power_of_2_sub_mul_matrix_algorithms() {
    let test = |height, inner, width, pow, seed| {
        let a = pseudorandom_matrix(height, inner, pow, seed);
        let b = pseudorandom_matrix(inner, width, pow, seed + 100);
        let c = pseudorandom_matrix(height, width, pow, seed + 200);
        let expected = (&c).mod_power_of_2_sub((&a).mod_power_of_2_mul(&b, pow), pow);
        assert_eq!((&c).mod_power_of_2_sub_mul(&a, &b, pow), expected);
        let mut d = c.clone();
        d.mod_power_of_2_sub_mul_assign(&a, &b, pow);
        assert_eq!(d, expected);
    };
    for pow in [1, 8, 33, 64] {
        // Small dimensions: an addition is fused into the classical product.
        test(3, 4, 5, pow, 1);
        // Dimensions of at least 48, the cutoff for Strassen's algorithm with 64-bit words: the
        // product is computed first.
        test(48, 49, 50, pow, 2);
    }
    // The inner dimension is 0, and the modulus is 1.
    test(3, 0, 2, 5, 3);
    test(4, 5, 6, 0, 4);
}

#[test]
#[should_panic]
fn mod_power_of_2_sub_mul_matrix_fail_1() {
    // `pow` is greater than the width of the type.
    let c = UnsignedMatrix::<u8>::from_str("[0]").unwrap();
    let a = UnsignedMatrix::<u8>::from_str("[0]").unwrap();
    let b = UnsignedMatrix::<u8>::from_str("[0]").unwrap();
    let _ = c.mod_power_of_2_sub_mul(a, b, 9);
}

#[test]
#[should_panic]
fn mod_power_of_2_sub_mul_matrix_fail_2() {
    // The width of the first factor is not the height of the second.
    let c = UnsignedMatrix::<u8>::from_str("[0, 0]").unwrap();
    let a = UnsignedMatrix::<u8>::from_str("[1, 2]").unwrap();
    let b = UnsignedMatrix::<u8>::from_str("[1, 2]").unwrap();
    let _ = c.mod_power_of_2_sub_mul(a, b, 3);
}

#[test]
#[should_panic]
fn mod_power_of_2_sub_mul_matrix_fail_3() {
    // The matrix that is added to does not have the shape of the product.
    let c = UnsignedMatrix::<u8>::from_str("[0, 0]").unwrap();
    let a = UnsignedMatrix::<u8>::from_str("[1]").unwrap();
    let b = UnsignedMatrix::<u8>::from_str("[1]").unwrap();
    let _ = c.mod_power_of_2_sub_mul(a, b, 3);
}

#[test]
#[should_panic]
fn mod_power_of_2_sub_mul_matrix_fail_4() {
    // `self` is not reduced.
    let c = UnsignedMatrix::<u8>::from_str("[8]").unwrap();
    let a = UnsignedMatrix::<u8>::from_str("[1]").unwrap();
    let b = UnsignedMatrix::<u8>::from_str("[1]").unwrap();
    let _ = c.mod_power_of_2_sub_mul(a, b, 3);
}

#[test]
#[should_panic]
fn mod_power_of_2_sub_mul_matrix_fail_5() {
    // The first factor is not reduced.
    let c = UnsignedMatrix::<u8>::from_str("[1]").unwrap();
    let a = UnsignedMatrix::<u8>::from_str("[8]").unwrap();
    let b = UnsignedMatrix::<u8>::from_str("[1]").unwrap();
    let _ = c.mod_power_of_2_sub_mul(a, b, 3);
}

#[test]
#[should_panic]
fn mod_power_of_2_sub_mul_matrix_fail_6() {
    // The second factor is not reduced.
    let c = UnsignedMatrix::<u8>::from_str("[1]").unwrap();
    let a = UnsignedMatrix::<u8>::from_str("[1]").unwrap();
    let b = UnsignedMatrix::<u8>::from_str("[8]").unwrap();
    let _ = c.mod_power_of_2_sub_mul(a, b, 3);
}

#[test]
#[should_panic]
fn mod_power_of_2_sub_mul_matrix_assign_fail() {
    let mut c = UnsignedMatrix::<u8>::from_str("[0, 0]").unwrap();
    c.mod_power_of_2_sub_mul_assign(
        UnsignedMatrix::<u8>::from_str("[1]").unwrap(),
        UnsignedMatrix::<u8>::from_str("[1]").unwrap(),
        3,
    );
}

#[test]
fn mod_power_of_2_sub_mul_matrix_properties() {
    let mut seed = 0;
    unsigned_matrix_unsigned_matrix_unsigned_triple_gen_var_4().test_properties(|(a, b, pow)| {
        let c = pseudorandom_matrix(a.height(), b.width(), pow, seed);
        seed += 1;
        let r = (&c).mod_power_of_2_sub_mul(&a, &b, pow);
        assert!(r.is_valid());
        assert!(r.mod_power_of_2_is_reduced(pow));
        assert_eq!((r.height(), r.width()), (c.height(), c.width()));
        assert_eq!(
            c.clone().mod_power_of_2_sub_mul(a.clone(), b.clone(), pow),
            r
        );
        let mut d = c.clone();
        d.mod_power_of_2_sub_mul_assign(&a, &b, pow);
        assert_eq!(d, r);
        // The result is `self` minus the product.
        let product = (&a).mod_power_of_2_mul(&b, pow);
        assert_eq!((&c).mod_power_of_2_sub(&product, pow), r);
        // Adding the product again restores `self`.
        assert_eq!(r.mod_power_of_2_add_mul(&a, &b, pow), c);
        let zero = UnsignedMatrix::zero(a.height(), b.width());
        assert_eq!(
            zero.clone().mod_power_of_2_sub_mul(&a, &b, pow),
            product.mod_power_of_2_neg(pow)
        );
    });
}
