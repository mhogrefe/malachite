// Copyright © 2026 Mikhail Hogrefe
//
// This file is part of Malachite.
//
// Malachite is free software: you can redistribute it and/or modify it under the terms of the GNU
// Lesser General Public License (LGPL) as published by the Free Software Foundation; either version
// 3 of the License, or (at your option) any later version. See <https://www.gnu.org/licenses/>.

use malachite_base::num::basic::traits::{I, NaN, NegativeI, NegativeOne, One, OneHalf, Two, Zero};
use malachite_float::{ComparableComplexFloat, ComplexFloat};

#[test]
fn test_constants() {
    let test = |c: ComplexFloat, out| {
        assert!(c.is_valid());
        assert_eq!(ComparableComplexFloat(c).to_string(), out);
    };
    test(ComplexFloat::ZERO, "0.0");
    test(ComplexFloat::ONE, "1.0#1");
    test(ComplexFloat::TWO, "2.0#1");
    test(ComplexFloat::NEGATIVE_ONE, "-1.0#1");
    test(ComplexFloat::ONE_HALF, "0.50#1");
    test(ComplexFloat::I, "1.0#1i");
    test(ComplexFloat::NEGATIVE_I, "-1.0#1i");
    test(ComplexFloat::NAN, "NaN+NaN*i");
    test(ComplexFloat::default(), "NaN+NaN*i");
}
