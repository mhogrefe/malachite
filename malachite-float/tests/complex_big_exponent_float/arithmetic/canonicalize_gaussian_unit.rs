// Copyright © 2026 Mikhail Hogrefe
//
// This file is part of Malachite.
//
// Malachite is free software: you can redistribute it and/or modify it under the terms of the GNU
// Lesser General Public License (LGPL) as published by the Free Software Foundation; either version
// 3 of the License, or (at your option) any later version. See <https://www.gnu.org/licenses/>.

use core::str::FromStr;
use malachite_base::num::arithmetic::traits::{
    CanonicalUnitIPow, CanonicalizeGaussianUnit, CanonicalizeGaussianUnitAssign, DivI, MulI,
    MulIPow,
};
use malachite_float::ComplexBigExponentFloat;
use malachite_float::complex_big_exponent_float::ComparableComplexBigExponentFloatRef;
use malachite_float::test_util::generators::complex_big_exponent_float_gen;

#[test]
fn test_canonicalize_gaussian_unit() {
    let test = |s, out| {
        let x = ComplexBigExponentFloat::from_str(s).unwrap();
        assert_eq!(x.clone().canonicalize_gaussian_unit().to_string(), out);
        assert_eq!((&x).canonicalize_gaussian_unit().to_string(), out);
        let mut y = x;
        y.canonicalize_gaussian_unit_assign();
        assert!(y.is_valid());
        assert_eq!(y.to_string(), out);
    };
    test("0.0", "0.0");
    test("1.0", "1.0");
    test("1.0i", "1.0");
    test("-1.0", "1.0");
    test("-1.0i", "1.0");
    test("1.5-2.0i", "2.0+1.5i");
    test("NaN", "NaN*i");
    test("NaN+NaN*i", "NaN+NaN*i");
    test("Infinity", "Infinity");
    test("-Infinity*i", "Infinity");
    test("NaN+Infinity*i", "Infinity+NaN*i");
    test("1.0+NaN*i", "1.0+NaN*i");
    test("2.0+1.0i", "2.0+1.0i");
    test("2.0-1.0i", "2.0-1.0i");
    test("1.0+2.0i", "2.0-1.0i");
    test("-1.0+2.0i", "2.0+1.0i");
    test("-2.0+1.0i", "2.0-1.0i");
    test("-2.0-1.0i", "2.0+1.0i");
    test("-1.0-2.0i", "2.0-1.0i");
    test("1.0-2.0i", "2.0+1.0i");
    test("1.0+1.0i", "1.0+1.0i");
    test("-1.0+1.0i", "1.0+1.0i");
    test("-1.0-1.0i", "1.0+1.0i");
    test("1.0-1.0i", "1.0+1.0i");
    test("Infinity+Infinity*i", "Infinity+Infinity*i");
    test("-Infinity+Infinity*i", "Infinity+Infinity*i");
    test("-Infinity-Infinity*i", "Infinity+Infinity*i");
    test("Infinity-Infinity*i", "Infinity+Infinity*i");
    test("5.0-Infinity*i", "Infinity+5.0i");
    test("NaN*i", "NaN*i");
    test("NaN+1.0i", "1.0+NaN*i");
    test("NaN-1.0i", "1.0+NaN*i");
    test("-1.0+NaN*i", "1.0+NaN*i");
    test("-Infinity+NaN*i", "Infinity+NaN*i");
}

#[test]
fn canonicalize_gaussian_unit_properties() {
    complex_big_exponent_float_gen().test_properties(|x| {
        let y = (&x).canonicalize_gaussian_unit();
        assert!(y.is_valid());
        assert_eq!(
            ComparableComplexBigExponentFloatRef(&x.clone().canonicalize_gaussian_unit()),
            ComparableComplexBigExponentFloatRef(&y)
        );
        let mut y_alt = x.clone();
        y_alt.canonicalize_gaussian_unit_assign();
        assert!(y_alt.is_valid());
        assert_eq!(
            ComparableComplexBigExponentFloatRef(&y_alt),
            ComparableComplexBigExponentFloatRef(&y)
        );

        assert_eq!(
            ComparableComplexBigExponentFloatRef(&(&x).mul_i_pow(x.canonical_unit_i_pow())),
            ComparableComplexBigExponentFloatRef(&y)
        );
        assert_eq!(
            ComparableComplexBigExponentFloatRef(&(&y).canonicalize_gaussian_unit()),
            ComparableComplexBigExponentFloatRef(&y)
        );
        // - The four Gaussian associates have the same canonical form, unless both parts are NaN,
        //   when
        // they are identical anyway.
        assert_eq!(
            ComparableComplexBigExponentFloatRef(&(&x).mul_i().canonicalize_gaussian_unit()),
            ComparableComplexBigExponentFloatRef(&y)
        );
        assert_eq!(
            ComparableComplexBigExponentFloatRef(&(-&x).canonicalize_gaussian_unit()),
            ComparableComplexBigExponentFloatRef(&y)
        );
        assert_eq!(
            ComparableComplexBigExponentFloatRef(&(&x).div_i().canonicalize_gaussian_unit()),
            ComparableComplexBigExponentFloatRef(&y)
        );
    });
}
