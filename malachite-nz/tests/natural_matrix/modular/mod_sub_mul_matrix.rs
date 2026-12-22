// Copyright © 2026 Mikhail Hogrefe
//
// This file is part of Malachite.
//
// Malachite is free software: you can redistribute it and/or modify it under the terms of the GNU
// Lesser General Public License (LGPL) as published by the Free Software Foundation; either version
// 3 of the License, or (at your option) any later version. See <https://www.gnu.org/licenses/>.

use core::str::FromStr;
use malachite_base::matrix::Matrix;
use malachite_base::num::basic::traits::Zero;
use malachite_base::num::modular::traits::{
    ModAddMul, ModIsReduced, ModMul, ModNeg, ModSub, ModSubMul, ModSubMulAssign,
};
use malachite_nz::natural::Natural;
use malachite_nz::natural_matrix::NaturalMatrix;
use malachite_nz::test_util::generators::natural_matrix_natural_matrix_natural_triple_gen_var_2;

// A matrix of the shape of the product of `a` and `b`, reduced modulo `m`, from a fixed
// pseudorandom sequence chosen by `seed`; each element is reduced from two limbs.
fn derived_matrix(a: &NaturalMatrix, b: &NaturalMatrix, m: &Natural, seed: u64) -> NaturalMatrix {
    let mut state = seed.wrapping_mul(0x9e37_79b9_7f4a_7c15) | 1;
    let mut next = || {
        state ^= state << 13;
        state ^= state >> 7;
        state ^= state << 17;
        state
    };
    let mut elements = Vec::new();
    for _ in 0..a.height() * b.width() {
        let x = Natural::from(next()) << 64u32 | Natural::from(next());
        elements.push(x % m);
    }
    NaturalMatrix::from_owned_elements(a.height(), b.width(), elements)
}

#[test]
fn test_mod_sub_mul_matrix() {
    let test = |c, a, b, m, out| {
        let c = NaturalMatrix::from_str(c).unwrap();
        let a = NaturalMatrix::from_str(a).unwrap();
        let b = NaturalMatrix::from_str(b).unwrap();
        let m = Natural::from_str(m).unwrap();
        let r = c.clone().mod_sub_mul(a.clone(), b.clone(), m.clone());
        assert!(r.is_valid());
        assert_eq!(r.to_string(), out);
        assert_eq!(c.clone().mod_sub_mul(a.clone(), b.clone(), &m), r);
        assert_eq!(c.clone().mod_sub_mul(a.clone(), &b, m.clone()), r);
        assert_eq!(c.clone().mod_sub_mul(a.clone(), &b, &m), r);
        assert_eq!(c.clone().mod_sub_mul(&a, b.clone(), m.clone()), r);
        assert_eq!(c.clone().mod_sub_mul(&a, b.clone(), &m), r);
        assert_eq!(c.clone().mod_sub_mul(&a, &b, m.clone()), r);
        assert_eq!(c.clone().mod_sub_mul(&a, &b, &m), r);
        assert_eq!((&c).mod_sub_mul(&a, &b, &m), r);
        let mut d = c.clone();
        d.mod_sub_mul_assign(a.clone(), b.clone(), m.clone());
        assert_eq!(d, r);
        let mut d = c.clone();
        d.mod_sub_mul_assign(a.clone(), b.clone(), &m);
        assert_eq!(d, r);
        let mut d = c.clone();
        d.mod_sub_mul_assign(a.clone(), &b, m.clone());
        assert_eq!(d, r);
        let mut d = c.clone();
        d.mod_sub_mul_assign(a.clone(), &b, &m);
        assert_eq!(d, r);
        let mut d = c.clone();
        d.mod_sub_mul_assign(&a, b.clone(), m.clone());
        assert_eq!(d, r);
        let mut d = c.clone();
        d.mod_sub_mul_assign(&a, b.clone(), &m);
        assert_eq!(d, r);
        let mut d = c.clone();
        d.mod_sub_mul_assign(&a, &b, m.clone());
        assert_eq!(d, r);
        let mut d = c.clone();
        d.mod_sub_mul_assign(&a, &b, &m);
        assert_eq!(d, r);
    };
    test("[]_{0,0}", "[]_{0,0}", "[]_{0,0}", "5", "[]_{0,0}");
    test(
        "[1, 2, 3; 4, 0, 1]",
        "[]_{2,0}",
        "[]_{0,3}",
        "5",
        "[1, 2, 3; 4, 0, 1]",
    );
    test("[3]", "[4]", "[2]", "5", "[0]");
    test(
        "[1, 2; 3, 4]",
        "[1, 2; 3, 4]",
        "[5, 6; 7, 8]",
        "9",
        "[0, 7; 5, 8]",
    );
    test(
        "[6, 5; 4, 3]",
        "[1, 2, 3; 4, 5, 6]",
        "[6, 5; 4, 3; 2, 1]",
        "7",
        "[0, 5; 4, 4]",
    );
    test(
        "[0, 0; 0, 0]",
        "[0, 0; 0, 0]",
        "[0, 0; 0, 0]",
        "1",
        "[0, 0; 0, 0]",
    );
    test(
        "[1, 18446744073709551616]",
        "[3, 18446744073709551616]",
        "[18446744073709551615, 3; 4, 5]",
        "1000000000000000000000000000057",
        "[999999999870872791484033138749, 999999999926213023705161793584]",
    );
    test(
        "[18446744073709551612]",
        "[18446744073709551614]",
        "[18446744073709551613]",
        "18446744073709551615",
        "[18446744073709551610]",
    );
}

#[test]
#[should_panic]
fn mod_sub_mul_matrix_fail_1() {
    // The modulus is zero.
    let c = NaturalMatrix::from_str("[0]").unwrap();
    let a = NaturalMatrix::from_str("[0]").unwrap();
    let b = NaturalMatrix::from_str("[0]").unwrap();
    let _ = c.mod_sub_mul(a, b, Natural::ZERO);
}

#[test]
#[should_panic]
fn mod_sub_mul_matrix_fail_2() {
    // The width of the first factor is not the height of the second.
    let c = NaturalMatrix::from_str("[0, 0]").unwrap();
    let a = NaturalMatrix::from_str("[1, 2]").unwrap();
    let b = NaturalMatrix::from_str("[1, 2]").unwrap();
    let _ = c.mod_sub_mul(a, b, Natural::from(5u32));
}

#[test]
#[should_panic]
fn mod_sub_mul_matrix_fail_3() {
    // The matrix that is added to does not have the shape of the product.
    let c = NaturalMatrix::from_str("[0, 0]").unwrap();
    let a = NaturalMatrix::from_str("[1]").unwrap();
    let b = NaturalMatrix::from_str("[1]").unwrap();
    let _ = c.mod_sub_mul(a, b, Natural::from(5u32));
}

#[test]
#[should_panic]
fn mod_sub_mul_matrix_fail_4() {
    // `self` is not reduced.
    let c = NaturalMatrix::from_str("[5]").unwrap();
    let a = NaturalMatrix::from_str("[1]").unwrap();
    let b = NaturalMatrix::from_str("[1]").unwrap();
    let _ = c.mod_sub_mul(a, b, Natural::from(5u32));
}

#[test]
#[should_panic]
fn mod_sub_mul_matrix_fail_5() {
    // The first factor is not reduced.
    let c = NaturalMatrix::from_str("[1]").unwrap();
    let a = NaturalMatrix::from_str("[5]").unwrap();
    let b = NaturalMatrix::from_str("[1]").unwrap();
    let _ = c.mod_sub_mul(a, b, Natural::from(5u32));
}

#[test]
#[should_panic]
fn mod_sub_mul_matrix_fail_6() {
    // The second factor is not reduced.
    let c = NaturalMatrix::from_str("[1]").unwrap();
    let a = NaturalMatrix::from_str("[1]").unwrap();
    let b = NaturalMatrix::from_str("[5]").unwrap();
    let _ = c.mod_sub_mul(a, b, Natural::from(5u32));
}

#[test]
#[should_panic]
fn mod_sub_mul_matrix_assign_fail() {
    let mut c = NaturalMatrix::from_str("[0, 0]").unwrap();
    c.mod_sub_mul_assign(
        NaturalMatrix::from_str("[1]").unwrap(),
        NaturalMatrix::from_str("[1]").unwrap(),
        Natural::from(5u32),
    );
}

#[test]
fn mod_sub_mul_matrix_properties() {
    let mut seed = 0;
    natural_matrix_natural_matrix_natural_triple_gen_var_2().test_properties(|(a, b, m)| {
        let c = derived_matrix(&a, &b, &m, seed);
        seed += 1;
        let r = (&c).mod_sub_mul(&a, &b, &m);
        assert!(r.is_valid());
        assert!(r.mod_is_reduced(&m));
        assert_eq!((r.height(), r.width()), (c.height(), c.width()));
        assert_eq!(c.clone().mod_sub_mul(a.clone(), b.clone(), m.clone()), r);
        let mut d = c.clone();
        d.mod_sub_mul_assign(&a, &b, &m);
        assert_eq!(d, r);
        // The result is `self` minus the product.
        let product = (&a).mod_mul(&b, &m);
        assert_eq!((&c).mod_sub(&product, &m), r);
        // Adding the product again restores `self`.
        assert_eq!(r.mod_add_mul(&a, &b, &m), c);
        let zero = NaturalMatrix::zero(a.height(), b.width());
        assert_eq!(zero.clone().mod_sub_mul(&a, &b, &m), product.mod_neg(&m));
    });
}
