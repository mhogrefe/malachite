// Copyright © 2026 Mikhail Hogrefe
//
// This file is part of Malachite.
//
// Malachite is free software: you can redistribute it and/or modify it under the terms of the GNU
// Lesser General Public License (LGPL) as published by the Free Software Foundation; either version
// 3 of the License, or (at your option) any later version. See <https://www.gnu.org/licenses/>.

use core::str::FromStr;
use malachite_base::num::arithmetic::traits::{Conjugate, DivI, DivIAssign, MulI};
use malachite_float::ComplexBigExponentFloat;
use malachite_float::complex_big_exponent_float::ComparableComplexBigExponentFloatRef;
use malachite_float::test_util::generators::{
    complex_big_exponent_float_gen, complex_big_exponent_float_gen_var_4,
};
use malachite_q::gaussian_rational::GaussianRational;

#[test]
fn test_div_i() {
    let test = |s, out| {
        let x = ComplexBigExponentFloat::from_str(s).unwrap();
        let y = x.clone().div_i();
        assert!(y.is_valid());
        assert_eq!(y.to_string(), out);

        let y = (&x).div_i();
        assert!(y.is_valid());
        assert_eq!(y.to_string(), out);

        let mut y = x;
        y.div_i_assign();
        assert!(y.is_valid());
        assert_eq!(y.to_string(), out);
    };
    test("0.0", "0.0");
    test("1.0", "-1.0i");
    test("1.0i", "1.0");
    test("-1.0", "1.0i");
    test("-1.0i", "-1.0");
    test("1.5-2.0i", "-2.0-1.5i");
    test("NaN", "NaN*i");
    test("NaN+NaN*i", "NaN+NaN*i");
    test("Infinity", "-Infinity*i");
    test("-Infinity*i", "-Infinity");
    test("NaN+Infinity*i", "Infinity+NaN*i");
    test("1.0+NaN*i", "NaN-1.0i");
}

#[test]
fn div_i_properties() {
    complex_big_exponent_float_gen().test_properties(|x| {
        let y = (&x).div_i();
        assert!(y.is_valid());
        assert_eq!(
            ComparableComplexBigExponentFloatRef(&x.clone().div_i()),
            ComparableComplexBigExponentFloatRef(&y)
        );
        let mut y_alt = x.clone();
        y_alt.div_i_assign();
        assert!(y_alt.is_valid());
        assert_eq!(
            ComparableComplexBigExponentFloatRef(&y_alt),
            ComparableComplexBigExponentFloatRef(&y)
        );

        assert_eq!(
            ComparableComplexBigExponentFloatRef(&(&y).mul_i()),
            ComparableComplexBigExponentFloatRef(&x)
        );
        assert_eq!(
            ComparableComplexBigExponentFloatRef(&(&y).div_i()),
            ComparableComplexBigExponentFloatRef(&-&x)
        );
        assert_eq!(
            ComparableComplexBigExponentFloatRef(&(&y).conjugate()),
            ComparableComplexBigExponentFloatRef(&(&x).conjugate().mul_i())
        );
    });

    complex_big_exponent_float_gen_var_4().test_properties(|x| {
        let y = (&x).div_i();
        // - finite values behave as `GaussianRational`s do, except for the signs of zeros
        if let (Ok(p), Ok(q)) = (
            GaussianRational::try_from(&x),
            GaussianRational::try_from(&y),
        ) {
            assert_eq!(p.div_i(), q);
        }
    });
}
