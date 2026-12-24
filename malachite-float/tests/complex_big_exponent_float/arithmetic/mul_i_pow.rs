// Copyright © 2026 Mikhail Hogrefe
//
// This file is part of Malachite.
//
// Malachite is free software: you can redistribute it and/or modify it under the terms of the GNU
// Lesser General Public License (LGPL) as published by the Free Software Foundation; either version
// 3 of the License, or (at your option) any later version. See <https://www.gnu.org/licenses/>.

use core::str::FromStr;
use malachite_base::num::arithmetic::traits::{DivI, MulI, MulIPow, MulIPowAssign};
use malachite_base::num::modular::traits::ModPowerOf2;
use malachite_float::ComplexBigExponentFloat;
use malachite_float::complex_big_exponent_float::ComparableComplexBigExponentFloatRef;
use malachite_float::test_util::generators::complex_big_exponent_float_unsigned_pair_gen;

#[test]
fn test_mul_i_pow() {
    let test = |s, k, out| {
        let x = ComplexBigExponentFloat::from_str(s).unwrap();
        assert_eq!(x.clone().mul_i_pow(k).to_string(), out);
        assert_eq!((&x).mul_i_pow(k).to_string(), out);
        let mut y = x;
        y.mul_i_pow_assign(k);
        assert!(y.is_valid());
        assert_eq!(y.to_string(), out);
    };
    test("0.0", 0, "0.0");
    test("0.0", 1, "0.0");
    test("0.0", 2, "0.0");
    test("0.0", 3, "0.0");
    test("0.0", 4, "0.0");
    test("0.0", 1000000000001, "0.0");
    test("0.0", u64::MAX, "0.0");
    test("1.0", 0, "1.0");
    test("1.0", 1, "1.0i");
    test("1.0", 2, "-1.0");
    test("1.0", 3, "-1.0i");
    test("1.0", 4, "1.0");
    test("1.0", 1000000000001, "1.0i");
    test("1.0", u64::MAX, "-1.0i");
    test("1.5-2.0i", 0, "1.5-2.0i");
    test("1.5-2.0i", 1, "2.0+1.5i");
    test("1.5-2.0i", 2, "-1.5+2.0i");
    test("1.5-2.0i", 3, "-2.0-1.5i");
    test("1.5-2.0i", 4, "1.5-2.0i");
    test("1.5-2.0i", 1000000000001, "2.0+1.5i");
    test("1.5-2.0i", u64::MAX, "-2.0-1.5i");
    test("Infinity+NaN*i", 0, "Infinity+NaN*i");
    test("Infinity+NaN*i", 1, "NaN+Infinity*i");
    test("Infinity+NaN*i", 2, "-Infinity+NaN*i");
    test("Infinity+NaN*i", 3, "NaN-Infinity*i");
    test("Infinity+NaN*i", 4, "Infinity+NaN*i");
    test("Infinity+NaN*i", 1000000000001, "NaN+Infinity*i");
    test("Infinity+NaN*i", u64::MAX, "NaN-Infinity*i");
}

#[test]
fn mul_i_pow_properties() {
    complex_big_exponent_float_unsigned_pair_gen::<u64>().test_properties(|(x, k)| {
        let y = (&x).mul_i_pow(k);
        assert!(y.is_valid());
        assert_eq!(
            ComparableComplexBigExponentFloatRef(&x.clone().mul_i_pow(k)),
            ComparableComplexBigExponentFloatRef(&y)
        );
        let mut y_alt = x.clone();
        y_alt.mul_i_pow_assign(k);
        assert!(y_alt.is_valid());
        assert_eq!(
            ComparableComplexBigExponentFloatRef(&y_alt),
            ComparableComplexBigExponentFloatRef(&y)
        );

        let expected = match k.mod_power_of_2(2) {
            0 => x.clone(),
            1 => (&x).mul_i(),
            2 => -&x,
            _ => (&x).div_i(),
        };
        assert_eq!(
            ComparableComplexBigExponentFloatRef(&y),
            ComparableComplexBigExponentFloatRef(&expected)
        );
        // - only the exponent modulo 4 matters (wrapping preserves the residue)
        assert_eq!(
            ComparableComplexBigExponentFloatRef(&(&x).mul_i_pow(k.wrapping_add(4))),
            ComparableComplexBigExponentFloatRef(&y)
        );
        // - i^(-k) = i^(3k) undoes i^k
        assert_eq!(
            ComparableComplexBigExponentFloatRef(&(&y).mul_i_pow(k.wrapping_mul(3))),
            ComparableComplexBigExponentFloatRef(&x)
        );
    });
}
