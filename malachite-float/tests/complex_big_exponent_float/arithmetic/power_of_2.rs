// Copyright © 2026 Mikhail Hogrefe
//
// This file is part of Malachite.
//
// Malachite is free software: you can redistribute it and/or modify it under the terms of the GNU
// Lesser General Public License (LGPL) as published by the Free Software Foundation; either version
// 3 of the License, or (at your option) any later version. See <https://www.gnu.org/licenses/>.

use malachite_base::num::arithmetic::traits::{IsPowerOf2, PowerOf2};
use malachite_base::num::basic::traits::One;
use malachite_base::test_util::generators::{signed_gen_var_5, unsigned_gen_var_5};
use malachite_float::complex_big_exponent_float::ComparableComplexBigExponentFloatRef;
use malachite_float::{BigExponentFloat, ComplexBigExponentFloat};
use malachite_q::gaussian_rational::GaussianRational;

#[test]
fn test_power_of_2() {
    let test = |pow: u64, out| {
        let x = ComplexBigExponentFloat::power_of_2(pow);
        assert!(x.is_valid());
        assert_eq!(x.to_string(), out);
    };
    test(0, "1.0");
    test(1, "2.0");
    test(2, "4.0");
    test(3, "8.0");
    test(32, "4.3e9");
    test(100, "1.3e30");

    let test = |pow: i64, out| {
        let x = ComplexBigExponentFloat::power_of_2(pow);
        assert!(x.is_valid());
        assert_eq!(x.to_string(), out);
    };
    test(0, "1.0");
    test(1, "2.0");
    test(3, "8.0");
    test(100, "1.3e30");
    test(-1, "0.50");
    test(-2, "0.25");
    test(-32, "2.3e-10");
    test(-100, "7.9e-31");
}

#[test]
fn power_of_2_properties() {
    unsigned_gen_var_5::<u64>().test_properties(|pow| {
        let x = ComplexBigExponentFloat::power_of_2(pow);
        assert!(x.is_valid());
        assert_eq!(x.real, BigExponentFloat::power_of_2(pow));
        assert_eq!(x.imaginary, 0u32);
        assert!(x.is_power_of_2());
        assert_eq!(
            ComparableComplexBigExponentFloatRef(&x),
            ComparableComplexBigExponentFloatRef(&(ComplexBigExponentFloat::ONE << pow))
        );
        assert_eq!(
            GaussianRational::try_from(&x).unwrap(),
            GaussianRational::power_of_2(pow)
        );
    });

    signed_gen_var_5::<i64>().test_properties(|pow| {
        let x = ComplexBigExponentFloat::power_of_2(pow);
        assert!(x.is_valid());
        assert_eq!(x.real, BigExponentFloat::power_of_2(pow));
        assert_eq!(x.imaginary, 0u32);
        assert!(x.is_power_of_2());
        assert_eq!(
            ComparableComplexBigExponentFloatRef(&x),
            ComparableComplexBigExponentFloatRef(&(ComplexBigExponentFloat::ONE << pow))
        );
        assert_eq!(
            GaussianRational::try_from(&x).unwrap(),
            GaussianRational::power_of_2(pow)
        );
    });
}
