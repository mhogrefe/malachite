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
    ModAddMul, ModIsReduced, ModMul, ModNeg, ModSub, ModSubMul, ModSubMulAssign,
};
use malachite_base::test_util::generators::*;
use malachite_base::unsigned_matrix::UnsignedMatrix;

// A matrix of words reduced modulo `m`, from a fixed pseudorandom sequence chosen by
// `seed`.
fn pseudorandom_matrix(height: u64, width: u64, m: u64, seed: u64) -> UnsignedMatrix<u64> {
    let mut state = seed.wrapping_mul(0x9e37_79b9_7f4a_7c15) | 1;
    let mut elements = Vec::new();
    for _ in 0..height * width {
        state ^= state << 13;
        state ^= state >> 7;
        state ^= state << 17;
        elements.push(state % m);
    }
    UnsignedMatrix::from_owned_elements(height, width, elements)
}

#[test]
fn test_mod_sub_mul_matrix() {
    let test = |c, a, b, m: u8, out| {
        let c = UnsignedMatrix::<u8>::from_str(c).unwrap();
        let a = UnsignedMatrix::<u8>::from_str(a).unwrap();
        let b = UnsignedMatrix::<u8>::from_str(b).unwrap();

        let r = c.clone().mod_sub_mul(a.clone(), b.clone(), m);
        assert!(r.is_valid());
        assert_eq!(r.to_string(), out);
        assert_eq!(c.clone().mod_sub_mul(a.clone(), &b, m), r);
        assert_eq!(c.clone().mod_sub_mul(&a, b.clone(), m), r);
        assert_eq!(c.clone().mod_sub_mul(&a, &b, m), r);
        assert_eq!((&c).mod_sub_mul(&a, &b, m), r);
        let mut d = c.clone();
        d.mod_sub_mul_assign(a.clone(), b.clone(), m);
        assert_eq!(d, r);
        let mut d = c.clone();
        d.mod_sub_mul_assign(a.clone(), &b, m);
        assert_eq!(d, r);
        let mut d = c.clone();
        d.mod_sub_mul_assign(&a, b.clone(), m);
        assert_eq!(d, r);
        let mut d = c.clone();
        d.mod_sub_mul_assign(&a, &b, m);
        assert_eq!(d, r);
    };
    test("[]_{0,0}", "[]_{0,0}", "[]_{0,0}", 5, "[]_{0,0}");
    test(
        "[1, 2, 3; 4, 0, 1]",
        "[]_{2,0}",
        "[]_{0,3}",
        5,
        "[1, 2, 3; 4, 0, 1]",
    );
    test("[]_{0,2}", "[]_{0,3}", "[1, 2; 3, 4; 0, 1]", 5, "[]_{0,2}");
    test("[3]", "[4]", "[2]", 5, "[0]");
    test(
        "[1, 2; 3, 4]",
        "[1, 2; 3, 4]",
        "[5, 6; 7, 8]",
        9,
        "[0, 7; 5, 8]",
    );
    test(
        "[6, 5; 4, 3]",
        "[1, 2, 3; 4, 5, 6]",
        "[6, 5; 4, 3; 2, 1]",
        7,
        "[0, 5; 4, 4]",
    );
    test(
        "[0, 0; 0, 0]",
        "[0, 0; 0, 0]",
        "[0, 0; 0, 0]",
        1,
        "[0, 0; 0, 0]",
    );
    test(
        "[254, 0; 1, 100]",
        "[200, 250; 100, 7]",
        "[254, 253; 3, 128]",
        255,
        "[214, 20; 80, 169]",
    );
}

#[test]
fn test_mod_sub_mul_matrix_algorithms() {
    let test = |height, inner, width, m, seed| {
        let a = pseudorandom_matrix(height, inner, m, seed);
        let b = pseudorandom_matrix(inner, width, m, seed + 100);
        let c = pseudorandom_matrix(height, width, m, seed + 200);
        let expected = (&c).mod_sub((&a).mod_mul(&b, m), m);
        assert_eq!((&c).mod_sub_mul(&a, &b, m), expected);
        let mut d = c.clone();
        d.mod_sub_mul_assign(&a, &b, m);
        assert_eq!(d, expected);
    };
    for m in [2, 7, 1 << 32, (1 << 63) + 25, u64::MAX] {
        // Small dimensions: each dot product is added or subtracted as it is computed.
        test(3, 4, 5, m, 1);
        test(21, 22, 23, m, 2);
    }
    // Dimensions of at least 200, the cutoff for Strassen's algorithm with moduli of at least
    // 2048: the product is computed first.
    test(200, 201, 202, (1 << 63) + 25, 3);
    // The inner dimension is 0, and the modulus is 1.
    test(3, 0, 2, 5, 4);
    test(4, 5, 6, 1, 5);
}

#[test]
#[should_panic]
fn mod_sub_mul_matrix_fail_1() {
    // The modulus is zero.
    let c = UnsignedMatrix::<u8>::from_str("[0]").unwrap();
    let a = UnsignedMatrix::<u8>::from_str("[0]").unwrap();
    let b = UnsignedMatrix::<u8>::from_str("[0]").unwrap();
    let _ = c.mod_sub_mul(a, b, 0);
}

#[test]
#[should_panic]
fn mod_sub_mul_matrix_fail_2() {
    // The width of the first factor is not the height of the second.
    let c = UnsignedMatrix::<u8>::from_str("[0, 0]").unwrap();
    let a = UnsignedMatrix::<u8>::from_str("[1, 2]").unwrap();
    let b = UnsignedMatrix::<u8>::from_str("[1, 2]").unwrap();
    let _ = c.mod_sub_mul(a, b, 5);
}

#[test]
#[should_panic]
fn mod_sub_mul_matrix_fail_3() {
    // The matrix that is added to does not have the shape of the product.
    let c = UnsignedMatrix::<u8>::from_str("[0, 0]").unwrap();
    let a = UnsignedMatrix::<u8>::from_str("[1]").unwrap();
    let b = UnsignedMatrix::<u8>::from_str("[1]").unwrap();
    let _ = c.mod_sub_mul(a, b, 5);
}

#[test]
#[should_panic]
fn mod_sub_mul_matrix_fail_4() {
    // `self` is not reduced.
    let c = UnsignedMatrix::<u8>::from_str("[5]").unwrap();
    let a = UnsignedMatrix::<u8>::from_str("[1]").unwrap();
    let b = UnsignedMatrix::<u8>::from_str("[1]").unwrap();
    let _ = c.mod_sub_mul(a, b, 5);
}

#[test]
#[should_panic]
fn mod_sub_mul_matrix_fail_5() {
    // The first factor is not reduced.
    let c = UnsignedMatrix::<u8>::from_str("[1]").unwrap();
    let a = UnsignedMatrix::<u8>::from_str("[5]").unwrap();
    let b = UnsignedMatrix::<u8>::from_str("[1]").unwrap();
    let _ = c.mod_sub_mul(a, b, 5);
}

#[test]
#[should_panic]
fn mod_sub_mul_matrix_fail_6() {
    // The second factor is not reduced.
    let c = UnsignedMatrix::<u8>::from_str("[1]").unwrap();
    let a = UnsignedMatrix::<u8>::from_str("[1]").unwrap();
    let b = UnsignedMatrix::<u8>::from_str("[5]").unwrap();
    let _ = c.mod_sub_mul(a, b, 5);
}

#[test]
#[should_panic]
fn mod_sub_mul_matrix_assign_fail() {
    let mut c = UnsignedMatrix::<u8>::from_str("[0, 0]").unwrap();
    c.mod_sub_mul_assign(
        UnsignedMatrix::<u8>::from_str("[1]").unwrap(),
        UnsignedMatrix::<u8>::from_str("[1]").unwrap(),
        5,
    );
}

#[test]
fn mod_sub_mul_matrix_properties() {
    let mut seed = 0;
    unsigned_matrix_unsigned_matrix_unsigned_triple_gen_var_3().test_properties(|(a, b, m)| {
        let c = pseudorandom_matrix(a.height(), b.width(), m, seed);
        seed += 1;
        let r = (&c).mod_sub_mul(&a, &b, m);
        assert!(r.is_valid());
        assert!(r.mod_is_reduced(&m));
        assert_eq!((r.height(), r.width()), (c.height(), c.width()));
        assert_eq!(c.clone().mod_sub_mul(a.clone(), b.clone(), m), r);
        let mut d = c.clone();
        d.mod_sub_mul_assign(&a, &b, m);
        assert_eq!(d, r);
        // The result is `self` minus the product.
        let product = (&a).mod_mul(&b, m);
        assert_eq!((&c).mod_sub(&product, m), r);
        // Adding the product again restores `self`.
        assert_eq!(r.mod_add_mul(&a, &b, m), c);
        let zero = UnsignedMatrix::zero(a.height(), b.width());
        assert_eq!(zero.clone().mod_sub_mul(&a, &b, m), product.mod_neg(m));
    });
}
