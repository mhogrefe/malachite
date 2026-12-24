// Copyright © 2026 Mikhail Hogrefe
//
// This file is part of Malachite.
//
// Malachite is free software: you can redistribute it and/or modify it under the terms of the GNU
// Lesser General Public License (LGPL) as published by the Free Software Foundation; either version
// 3 of the License, or (at your option) any later version. See <https://www.gnu.org/licenses/>.

use core::str::FromStr;
use malachite_base::num::arithmetic::traits::{IsPowerOf2, MulI};
use malachite_float::ComplexBigExponentFloat;
use malachite_float::test_util::generators::{
    big_exponent_float_gen, complex_big_exponent_float_gen,
};

#[test]
fn test_is_power_of_2() {
    let test = |s, out| {
        assert_eq!(
            ComplexBigExponentFloat::from_str(s)
                .unwrap()
                .is_power_of_2(),
            out
        );
    };
    test("8.0", true);
    test("0.125", true);
    test("-8.0", false);
    test("3.0", false);
    test("8.0i", false);
    test("8.0+8.0i", false);
    test("0.0", false);
    test("Infinity", false);
    test("1.0", true);
    test("NaN", false);
    test("8.0+NaN*i", false);
    test("8.0+Infinity*i", false);
}

#[test]
fn is_power_of_2_properties() {
    complex_big_exponent_float_gen().test_properties(|x| {
        assert_eq!(
            x.is_power_of_2(),
            x.imaginary == 0u32 && x.real.is_power_of_2()
        );
        assert!(!(&x).mul_i().is_power_of_2() || !x.is_power_of_2());
        if x.is_power_of_2() {
            assert!(!(-&x).is_power_of_2());
            assert!((&x << 1u32).is_power_of_2() && (&x >> 1u32).is_power_of_2());
        }
    });

    // - real values behave as they do in the real type
    big_exponent_float_gen().test_properties(|x| {
        assert_eq!(
            ComplexBigExponentFloat::from(&x).is_power_of_2(),
            x.is_power_of_2()
        );
    });
}
