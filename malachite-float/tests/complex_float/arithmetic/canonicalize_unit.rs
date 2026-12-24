// Copyright © 2026 Mikhail Hogrefe
//
// This file is part of Malachite.
//
// Malachite is free software: you can redistribute it and/or modify it under the terms of the GNU
// Lesser General Public License (LGPL) as published by the Free Software Foundation; either version
// 3 of the License, or (at your option) any later version. See <https://www.gnu.org/licenses/>.

use core::str::FromStr;
use malachite_base::num::arithmetic::traits::{
    CanonicalizeGaussianUnit, CanonicalizeUnit, CanonicalizeUnitAssign, IsUnit,
};
use malachite_float::test_util::generators::{complex_float_gen, float_gen};
use malachite_float::{ComparableComplexFloat, ComparableComplexFloatRef, ComplexFloat};

#[test]
fn test_canonicalize_unit() {
    let test = |s, out| {
        let x = ComplexFloat::from_str(s).unwrap();
        let y = x.clone().canonicalize_unit();
        assert!(y.is_valid());
        assert_eq!(y.to_string(), out);
        let y = (&x).canonicalize_unit();
        assert_eq!(y.to_string(), out);
        let mut y = x;
        y.canonicalize_unit_assign();
        assert_eq!(y.to_string(), out);
    };
    test("0.0", "0.0");
    test("1.0", "1.0");
    test("1.0i", "1.0");
    test("-1.0", "1.0");
    test("-1.0i", "1.0");
    test("1.5-2.0i", "1.0");
    test("NaN", "NaN");
    test("NaN+NaN*i", "NaN");
    test("Infinity", "Infinity");
    test("-Infinity*i", "Infinity");
    test("NaN+Infinity*i", "Infinity");
    test("1.0+NaN*i", "NaN");
    test("-0.0", "0.0");
    test("-0.0i", "0.0");
    test("-0.0-0.0i", "0.0");
    test("1.0-0.0i", "1.0");
    test("2.0+1.0i", "1.0");
    test("2.0-1.0i", "1.0");
    test("1.0+2.0i", "1.0");
    test("-1.0+2.0i", "1.0");
    test("-2.0+1.0i", "1.0");
    test("-2.0-1.0i", "1.0");
    test("-1.0-2.0i", "1.0");
    test("1.0-2.0i", "1.0");
    test("1.0+1.0i", "1.0");
    test("-1.0+1.0i", "1.0");
    test("-1.0-1.0i", "1.0");
    test("1.0-1.0i", "1.0");
    test("Infinity+Infinity*i", "Infinity");
    test("-Infinity+Infinity*i", "Infinity");
    test("-Infinity-Infinity*i", "Infinity");
    test("Infinity-Infinity*i", "Infinity");
    test("5.0-Infinity*i", "Infinity");
    test("NaN*i", "NaN");
    test("NaN+1.0i", "NaN");
    test("NaN-1.0i", "NaN");
    test("-1.0+NaN*i", "NaN");
    test("-Infinity+NaN*i", "Infinity");
}

// The precision is the larger one, and that of the nonzero part if the other is zero.
#[test]
fn test_canonicalize_unit_precision() {
    let test = |s, out| {
        let x = ComplexFloat::from_str(s).unwrap();
        assert_eq!(
            ComparableComplexFloat(x.canonicalize_unit()).to_string(),
            out
        );
    };
    test("1.0#10+1.0#20i", "1.0000000#20");
    test("1.0#20+1.0#10i", "1.0000000#20");
    test("1.0#20", "1.0000000#20");
    test("-1.0#20i", "1.0000000#20");
}

#[test]
fn canonicalize_unit_properties() {
    complex_float_gen().test_properties(|x| {
        let y = (&x).canonicalize_unit();
        assert!(y.is_valid());
        assert_eq!(
            ComparableComplexFloatRef(&x.clone().canonicalize_unit()),
            ComparableComplexFloatRef(&y)
        );
        let mut y_alt = x.clone();
        y_alt.canonicalize_unit_assign();
        assert!(y_alt.is_valid());
        assert_eq!(
            ComparableComplexFloatRef(&y_alt),
            ComparableComplexFloatRef(&y)
        );

        assert_eq!(x.is_unit(), y == 1u32);
        assert_eq!(y.is_unit(), x.is_unit());
        assert!(y.imaginary == 0u32 && y.imaginary.is_sign_positive());
        assert_eq!(
            ComparableComplexFloatRef(&(&y).canonicalize_unit()),
            ComparableComplexFloatRef(&y)
        );
        assert_eq!(
            ComparableComplexFloatRef(&(&x).canonicalize_gaussian_unit().canonicalize_unit()),
            ComparableComplexFloatRef(&y)
        );
    });

    // - real values behave as they do in the real type
    float_gen().test_properties(|x| {
        assert_eq!(
            ComparableComplexFloatRef(&ComplexFloat::from(&x).canonicalize_unit()),
            ComparableComplexFloatRef(&ComplexFloat::from(x.canonicalize_unit()))
        );
    });
}
