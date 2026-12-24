// Copyright © 2026 Mikhail Hogrefe
//
// This file is part of Malachite.
//
// Malachite is free software: you can redistribute it and/or modify it under the terms of the GNU
// Lesser General Public License (LGPL) as published by the Free Software Foundation; either version
// 3 of the License, or (at your option) any later version. See <https://www.gnu.org/licenses/>.

use core::str::FromStr;
use malachite_base::num::arithmetic::traits::{CanonicalUnitIPow, DivI, MulI, MulIPow};
use malachite_base::num::comparison::traits::PartialOrdAbs;
use malachite_float::ComplexBigExponentFloat;
use malachite_float::complex_big_exponent_float::ComparableComplexBigExponentFloatRef;
use malachite_float::test_util::generators::{
    complex_big_exponent_float_gen, complex_big_exponent_float_gen_var_4,
};
use malachite_q::gaussian_rational::GaussianRational;
use std::cmp::Ordering::*;

#[test]
fn test_canonical_unit_i_pow() {
    let test = |s, out| {
        assert_eq!(
            ComplexBigExponentFloat::from_str(s)
                .unwrap()
                .canonical_unit_i_pow(),
            out
        );
    };
    test("0.0", 0);
    test("1.0", 0);
    test("1.0i", 3);
    test("-1.0", 2);
    test("-1.0i", 1);
    test("1.5-2.0i", 1);
    test("NaN", 3);
    test("NaN+NaN*i", 0);
    test("Infinity", 0);
    test("-Infinity*i", 1);
    test("NaN+Infinity*i", 3);
    test("1.0+NaN*i", 0);
    test("2.0+1.0i", 0);
    test("2.0-1.0i", 0);
    test("1.0+2.0i", 3);
    test("-1.0+2.0i", 3);
    test("-2.0+1.0i", 2);
    test("-2.0-1.0i", 2);
    test("-1.0-2.0i", 1);
    test("1.0-2.0i", 1);
    test("1.0+1.0i", 0);
    test("-1.0+1.0i", 3);
    test("-1.0-1.0i", 2);
    test("1.0-1.0i", 1);
    test("Infinity+Infinity*i", 0);
    test("-Infinity+Infinity*i", 3);
    test("-Infinity-Infinity*i", 2);
    test("Infinity-Infinity*i", 1);
    test("5.0-Infinity*i", 1);
    test("NaN*i", 0);
    test("NaN+1.0i", 3);
    test("NaN-1.0i", 1);
    test("-1.0+NaN*i", 2);
    test("-Infinity+NaN*i", 2);
}

#[test]
fn canonical_unit_i_pow_properties() {
    complex_big_exponent_float_gen().test_properties(|x| {
        let k = x.canonical_unit_i_pow();
        assert!(k < 4);
        if x.real.is_nan() && x.imaginary.is_nan() {
            assert_eq!(k, 0);
            return;
        }
        let y = (&x).mul_i_pow(k);
        assert_eq!(y.canonical_unit_i_pow(), 0);
        // - The real part is not negative, and is at least as large as the imaginary part.
        assert!(!y.real.is_nan() && !y.real.is_sign_negative());
        match y.real.partial_cmp_abs(&y.imaginary) {
            None => assert!(y.imaginary.is_nan()),
            Some(o) => {
                assert_ne!(o, Less);
                assert!(o == Greater || !y.imaginary.is_sign_negative());
            }
        }
        if x == 0u32 {
            assert_eq!(k, 0);
        }
        // - All the rotations are brought to the same value.
        for j in 1..4 {
            let z = (&x).mul_i_pow(j);
            assert_eq!(
                ComparableComplexBigExponentFloatRef(&(&z).mul_i_pow(z.canonical_unit_i_pow())),
                ComparableComplexBigExponentFloatRef(&y)
            );
        }
        // - A zero has no sign, so 0, and NaN and 0 together, are unchanged by a half turn. Then
        // more than one power of i gives the canonical form.
        if ComparableComplexBigExponentFloatRef(&-&x) == ComparableComplexBigExponentFloatRef(&x) {
            return;
        }
        // - Rotating x by i^j shifts the required correction by -j.
        assert_eq!((&x).mul_i().canonical_unit_i_pow(), (k + 3) % 4);
        assert_eq!((-&x).canonical_unit_i_pow(), (k + 2) % 4);
        assert_eq!((&x).div_i().canonical_unit_i_pow(), (k + 1) % 4);
    });

    complex_big_exponent_float_gen_var_4().test_properties(|x| {
        // - finite nonzero values behave as `GaussianRational`s do
        if x != 0u32
            && let Ok(q) = GaussianRational::try_from(&x)
        {
            assert_eq!(x.canonical_unit_i_pow(), q.canonical_unit_i_pow());
        }
    });
}
