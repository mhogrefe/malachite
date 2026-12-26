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
use malachite_float::{ComparableComplexFloatRef, ComplexFloat, Float};
use malachite_q::gaussian_rational::GaussianRational;

#[test]
fn test_power_of_2() {
    let test = |pow: u64, out| {
        let x = ComplexFloat::power_of_2(pow);
        assert!(x.is_valid());
        assert_eq!(ComparableComplexFloatRef(&x).to_string(), out);
    };
    test(0, "1.0#1");
    test(1, "2.0#1");
    test(2, "4.0#1");
    test(3, "8.0#1");
    test(32, "4.3e9#1");
    test(100, "1.3e30#1");
    test(1099511627776, "Infinity");

    let test = |pow: i64, out| {
        let x = ComplexFloat::power_of_2(pow);
        assert!(x.is_valid());
        assert_eq!(ComparableComplexFloatRef(&x).to_string(), out);
    };
    test(0, "1.0#1");
    test(1, "2.0#1");
    test(3, "8.0#1");
    test(100, "1.3e30#1");
    test(-1, "0.50#1");
    test(-2, "0.25#1");
    test(-32, "2.3e-10#1");
    test(-100, "7.9e-31#1");
    test(1099511627776, "Infinity");
    test(-1099511627776, "0.0");
}

#[test]
fn power_of_2_properties() {
    unsigned_gen_var_5::<u64>().test_properties(|pow| {
        let x = ComplexFloat::power_of_2(pow);
        assert!(x.is_valid());
        assert_eq!(x.real, Float::power_of_2(pow));
        assert_eq!(x.imaginary, 0u32);
        assert!(x.is_power_of_2());
        assert_eq!(
            ComparableComplexFloatRef(&x),
            ComparableComplexFloatRef(&(ComplexFloat::ONE << pow))
        );
        assert_eq!(
            GaussianRational::try_from(&x).unwrap(),
            GaussianRational::power_of_2(pow)
        );
    });

    signed_gen_var_5::<i64>().test_properties(|pow| {
        let x = ComplexFloat::power_of_2(pow);
        assert!(x.is_valid());
        assert_eq!(x.real, Float::power_of_2(pow));
        assert_eq!(x.imaginary, 0u32);
        assert!(x.is_power_of_2());
        assert_eq!(
            ComparableComplexFloatRef(&x),
            ComparableComplexFloatRef(&(ComplexFloat::ONE << pow))
        );
        assert_eq!(
            GaussianRational::try_from(&x).unwrap(),
            GaussianRational::power_of_2(pow)
        );
    });
}
