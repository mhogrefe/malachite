// Copyright © 2026 Mikhail Hogrefe
//
// This file is part of Malachite.
//
// Malachite is free software: you can redistribute it and/or modify it under the terms of the GNU
// Lesser General Public License (LGPL) as published by the Free Software Foundation; either version
// 3 of the License, or (at your option) any later version. See <https://www.gnu.org/licenses/>.

use core::str::FromStr;
use malachite_base::num::basic::traits::Zero;
use malachite_float::big_exponent_float::ComparableBigExponentFloatRef;
use malachite_float::{BigExponentFloat, ComplexBigExponentFloat};
use malachite_nz::integer::Integer;
use malachite_nz::test_util::generators::integer_gen;

#[test]
fn test_from_integer() {
    let test = |s, real, imaginary| {
        let x = Integer::from_str(s).unwrap();
        for z in [ComplexBigExponentFloat::from(&x), ComplexBigExponentFloat::from(x)] {
            assert!(z.is_valid());
            assert_eq!(z.real.to_string(), real);
            assert_eq!(z.imaginary.to_string(), imaginary);
        }
    };
    test("0", "0.0", "0.0");
    test("1", "1.0", "0.0");
    test("123", "123.0", "0.0");
    test("1000000000000", "1.000000000e12", "0.0");
    test("-1", "-1.0", "0.0");
    test("-123", "-123.0", "0.0");
}

#[test]
fn from_integer_properties() {
    integer_gen().test_properties(|x| {
        let z = ComplexBigExponentFloat::from(&x);
        assert!(z.is_valid());
        let real = BigExponentFloat::from(&x);
        let imaginary = BigExponentFloat::ZERO;
        assert_eq!(
            ComparableBigExponentFloatRef(&z.real),
            ComparableBigExponentFloatRef(&real)
        );
        assert_eq!(
            ComparableBigExponentFloatRef(&z.imaginary),
            ComparableBigExponentFloatRef(&imaginary)
        );
        assert!(z == x);
        assert_eq!(Integer::try_from(&z).unwrap(), x);
        let w = ComplexBigExponentFloat::from(x);
        assert_eq!(
            ComparableBigExponentFloatRef(&w.real),
            ComparableBigExponentFloatRef(&real)
        );
        assert_eq!(
            ComparableBigExponentFloatRef(&w.imaginary),
            ComparableBigExponentFloatRef(&imaginary)
        );
    });
}
