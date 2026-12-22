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
use malachite_nz::natural::Natural;
use malachite_nz::natural_matrix::NaturalMatrix;
use malachite_nz::test_util::generators::natural_matrix_natural_matrix_unsigned_triple_gen_var_2;

// A matrix of the shape of the product of `a` and `b`, reduced modulo $2^k$, from a fixed
// pseudorandom sequence chosen by `seed`; each element is reduced from two limbs.
fn derived_matrix(a: &NaturalMatrix, b: &NaturalMatrix, pow: u64, seed: u64) -> NaturalMatrix {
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
        elements.push(x.mod_power_of_2(pow));
    }
    NaturalMatrix::from_owned_elements(a.height(), b.width(), elements)
}

#[test]
fn test_mod_power_of_2_sub_mul_matrix() {
    let test = |c, a, b, pow: u64, out| {
        let c = NaturalMatrix::from_str(c).unwrap();
        let a = NaturalMatrix::from_str(a).unwrap();
        let b = NaturalMatrix::from_str(b).unwrap();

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
    test("[3]", "[4]", "[2]", 3, "[3]");
    test(
        "[1, 2; 3, 4]",
        "[1, 2; 3, 4]",
        "[5, 6; 7, 0]",
        3,
        "[6, 4; 0, 2]",
    );
    test(
        "[0, 0; 0, 0]",
        "[0, 0; 0, 0]",
        "[0, 0; 0, 0]",
        0,
        "[0, 0; 0, 0]",
    );
    test(
        "[1, 18446744073709551616]",
        "[3, 18446744073709551616]",
        "[18446744073709551615, 3; 4, 5]",
        100,
        "[1267650600099102192980736344068, 1267650600154442425201864998903]",
    );
    test(
        "[18446744073709551615]",
        "[18446744073709551614]",
        "[18446744073709551613]",
        64,
        "[18446744073709551609]",
    );
}

#[test]
#[should_panic]
fn mod_power_of_2_sub_mul_matrix_fail_1() {
    // The width of the first factor is not the height of the second.
    let c = NaturalMatrix::from_str("[0, 0]").unwrap();
    let a = NaturalMatrix::from_str("[1, 2]").unwrap();
    let b = NaturalMatrix::from_str("[1, 2]").unwrap();
    let _ = c.mod_power_of_2_sub_mul(a, b, 3);
}

#[test]
#[should_panic]
fn mod_power_of_2_sub_mul_matrix_fail_2() {
    // The matrix that is added to does not have the shape of the product.
    let c = NaturalMatrix::from_str("[0, 0]").unwrap();
    let a = NaturalMatrix::from_str("[1]").unwrap();
    let b = NaturalMatrix::from_str("[1]").unwrap();
    let _ = c.mod_power_of_2_sub_mul(a, b, 3);
}

#[test]
#[should_panic]
fn mod_power_of_2_sub_mul_matrix_fail_3() {
    // `self` is not reduced.
    let c = NaturalMatrix::from_str("[8]").unwrap();
    let a = NaturalMatrix::from_str("[1]").unwrap();
    let b = NaturalMatrix::from_str("[1]").unwrap();
    let _ = c.mod_power_of_2_sub_mul(a, b, 3);
}

#[test]
#[should_panic]
fn mod_power_of_2_sub_mul_matrix_fail_4() {
    // The first factor is not reduced.
    let c = NaturalMatrix::from_str("[1]").unwrap();
    let a = NaturalMatrix::from_str("[8]").unwrap();
    let b = NaturalMatrix::from_str("[1]").unwrap();
    let _ = c.mod_power_of_2_sub_mul(a, b, 3);
}

#[test]
#[should_panic]
fn mod_power_of_2_sub_mul_matrix_fail_5() {
    // The second factor is not reduced.
    let c = NaturalMatrix::from_str("[1]").unwrap();
    let a = NaturalMatrix::from_str("[1]").unwrap();
    let b = NaturalMatrix::from_str("[8]").unwrap();
    let _ = c.mod_power_of_2_sub_mul(a, b, 3);
}

#[test]
#[should_panic]
fn mod_power_of_2_sub_mul_matrix_assign_fail() {
    let mut c = NaturalMatrix::from_str("[0, 0]").unwrap();
    c.mod_power_of_2_sub_mul_assign(
        NaturalMatrix::from_str("[1]").unwrap(),
        NaturalMatrix::from_str("[1]").unwrap(),
        3,
    );
}

#[test]
fn mod_power_of_2_sub_mul_matrix_properties() {
    let mut seed = 0;
    natural_matrix_natural_matrix_unsigned_triple_gen_var_2().test_properties(|(a, b, pow)| {
        let c = derived_matrix(&a, &b, pow, seed);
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
        let zero = NaturalMatrix::zero(a.height(), b.width());
        assert_eq!(
            zero.clone().mod_power_of_2_sub_mul(&a, &b, pow),
            product.mod_power_of_2_neg(pow)
        );
    });
}
