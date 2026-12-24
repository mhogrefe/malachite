// Copyright © 2026 Mikhail Hogrefe
//
// This file is part of Malachite.
//
// Malachite is free software: you can redistribute it and/or modify it under the terms of the GNU
// Lesser General Public License (LGPL) as published by the Free Software Foundation; either version
// 3 of the License, or (at your option) any later version. See <https://www.gnu.org/licenses/>.

use malachite_base::num::basic::traits::{I, NaN, NegativeI, NegativeOne, One, OneHalf, Two, Zero};
use malachite_float::ComplexBigExponentFloat;

#[test]
fn test_constants() {
    let test = |c: ComplexBigExponentFloat, out| {
        assert!(c.is_valid());
        assert_eq!(c.to_string(), out);
    };
    test(ComplexBigExponentFloat::ZERO, "0.0");
    test(ComplexBigExponentFloat::ONE, "1.0");
    test(ComplexBigExponentFloat::TWO, "2.0");
    test(ComplexBigExponentFloat::NEGATIVE_ONE, "-1.0");
    test(ComplexBigExponentFloat::ONE_HALF, "0.50");
    test(ComplexBigExponentFloat::I, "1.0i");
    test(ComplexBigExponentFloat::NEGATIVE_I, "-1.0i");
    test(ComplexBigExponentFloat::NAN, "NaN+NaN*i");
    test(ComplexBigExponentFloat::default(), "NaN+NaN*i");
}
