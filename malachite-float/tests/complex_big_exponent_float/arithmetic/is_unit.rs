// Copyright © 2026 Mikhail Hogrefe
//
// This file is part of Malachite.
//
// Malachite is free software: you can redistribute it and/or modify it under the terms of the GNU
// Lesser General Public License (LGPL) as published by the Free Software Foundation; either version
// 3 of the License, or (at your option) any later version. See <https://www.gnu.org/licenses/>.

use core::str::FromStr;
use malachite_base::num::arithmetic::traits::{IsUnit, MulI};
use malachite_float::ComplexBigExponentFloat;
use malachite_float::test_util::generators::{
    big_exponent_float_gen, complex_big_exponent_float_gen,
};

#[test]
fn test_is_unit() {
    let test = |s, out| {
        assert_eq!(ComplexBigExponentFloat::from_str(s).unwrap().is_unit(), out);
    };
    test("1.5-2.0i", true);
    test("1.0i", true);
    test("0.0", false);
    test("Infinity", false);
    test("1.0+NaN*i", false);
    test("1.0", true);
    test("NaN", false);
    test("NaN+NaN*i", false);
    test("1.0-Infinity*i", false);
}

#[test]
fn is_unit_properties() {
    complex_big_exponent_float_gen().test_properties(|x| {
        assert_eq!(
            x.is_unit(),
            x.real.is_unit() && x.imaginary.is_finite()
                || x.imaginary.is_unit() && x.real.is_finite()
        );
        assert_eq!((&x).mul_i().is_unit(), x.is_unit());
        assert_eq!((-&x).is_unit(), x.is_unit());
    });

    // - real values behave as they do in the real type
    big_exponent_float_gen().test_properties(|x| {
        assert_eq!(ComplexBigExponentFloat::from(&x).is_unit(), x.is_unit());
    });
}
