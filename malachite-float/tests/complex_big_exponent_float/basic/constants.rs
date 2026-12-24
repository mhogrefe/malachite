// Copyright © 2026 Mikhail Hogrefe
//
// This file is part of Malachite.
//
// Malachite is free software: you can redistribute it and/or modify it under the terms of the GNU
// Lesser General Public License (LGPL) as published by the Free Software Foundation; either version
// 3 of the License, or (at your option) any later version. See <https://www.gnu.org/licenses/>.

use malachite_base::num::basic::traits::{I, NaN, NegativeI, NegativeOne, One, OneHalf, Two, Zero};
use malachite_float::big_exponent_float::ComparableBigExponentFloat;
use malachite_float::{BigExponentFloat, ComplexBigExponentFloat};

#[test]
fn test_constants() {
    let test = |c: ComplexBigExponentFloat, real: BigExponentFloat, imaginary: BigExponentFloat| {
        assert!(c.is_valid());
        assert_eq!(
            ComparableBigExponentFloat(c.real),
            ComparableBigExponentFloat(real)
        );
        assert_eq!(
            ComparableBigExponentFloat(c.imaginary),
            ComparableBigExponentFloat(imaginary)
        );
    };
    let zero = BigExponentFloat::ZERO;
    let one = BigExponentFloat::ONE;
    let negative_one = BigExponentFloat::NEGATIVE_ONE;
    test(ComplexBigExponentFloat::ZERO, zero.clone(), zero.clone());
    test(ComplexBigExponentFloat::ONE, one.clone(), zero.clone());
    test(
        ComplexBigExponentFloat::TWO,
        BigExponentFloat::TWO,
        zero.clone(),
    );
    test(
        ComplexBigExponentFloat::NEGATIVE_ONE,
        negative_one.clone(),
        zero.clone(),
    );
    test(
        ComplexBigExponentFloat::ONE_HALF,
        BigExponentFloat::ONE_HALF,
        zero.clone(),
    );
    test(ComplexBigExponentFloat::I, zero.clone(), one);
    test(ComplexBigExponentFloat::NEGATIVE_I, zero, negative_one);
    test(
        ComplexBigExponentFloat::NAN,
        BigExponentFloat::NAN,
        BigExponentFloat::NAN,
    );
    test(
        ComplexBigExponentFloat::default(),
        BigExponentFloat::NAN,
        BigExponentFloat::NAN,
    );
}
