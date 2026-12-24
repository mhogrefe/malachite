// Copyright © 2026 Mikhail Hogrefe
//
// This file is part of Malachite.
//
// Malachite is free software: you can redistribute it and/or modify it under the terms of the GNU
// Lesser General Public License (LGPL) as published by the Free Software Foundation; either version
// 3 of the License, or (at your option) any later version. See <https://www.gnu.org/licenses/>.

use malachite_base::num::basic::traits::{I, NaN, NegativeI, NegativeOne, One, OneHalf, Two, Zero};
use malachite_float::{ComparableFloat, ComplexFloat, Float};

#[test]
fn test_constants() {
    let test = |c: ComplexFloat, real: Float, imaginary: Float| {
        assert!(c.is_valid());
        assert_eq!(ComparableFloat(c.real), ComparableFloat(real));
        assert_eq!(ComparableFloat(c.imaginary), ComparableFloat(imaginary));
    };
    let zero = Float::ZERO;
    let one = Float::ONE;
    let negative_one = Float::NEGATIVE_ONE;
    test(ComplexFloat::ZERO, zero.clone(), zero.clone());
    test(ComplexFloat::ONE, one.clone(), zero.clone());
    test(ComplexFloat::TWO, Float::TWO, zero.clone());
    test(
        ComplexFloat::NEGATIVE_ONE,
        negative_one.clone(),
        zero.clone(),
    );
    test(ComplexFloat::ONE_HALF, Float::ONE_HALF, zero.clone());
    test(ComplexFloat::I, zero.clone(), one);
    test(ComplexFloat::NEGATIVE_I, zero, negative_one);
    test(ComplexFloat::NAN, Float::NAN, Float::NAN);
    test(ComplexFloat::default(), Float::NAN, Float::NAN);
}
