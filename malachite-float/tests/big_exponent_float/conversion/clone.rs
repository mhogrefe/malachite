// Copyright © 2026 Mikhail Hogrefe
//
// This file is part of Malachite.
//
// Malachite is free software: you can redistribute it and/or modify it under the terms of the GNU
// Lesser General Public License (LGPL) as published by the Free Software Foundation; either version
// 3 of the License, or (at your option) any later version. See <https://www.gnu.org/licenses/>.

use malachite_base::num::basic::traits::{Infinity, NaN, NegativeInfinity, Zero};
use malachite_float::BigExponentFloat;
use malachite_float::big_exponent_float::ComparableBigExponentFloat;
use malachite_float::test_util::generators::big_exponent_float_pair_gen;

#[test]
fn test_clone_and_clone_from() {
    let test = |x: BigExponentFloat, y: BigExponentFloat| {
        let y_clone = y.clone();
        assert!(y_clone.is_valid());
        assert_eq!(
            ComparableBigExponentFloat(y_clone),
            ComparableBigExponentFloat(y.clone())
        );

        let mut x = x;
        x.clone_from(&y);
        assert!(x.is_valid());
        assert_eq!(ComparableBigExponentFloat(x), ComparableBigExponentFloat(y));
    };
    let values = [
        BigExponentFloat::NAN,
        BigExponentFloat::INFINITY,
        BigExponentFloat::NEGATIVE_INFINITY,
        BigExponentFloat::ZERO,
        BigExponentFloat::from(1.5),
        BigExponentFloat::from(-0.1),
        BigExponentFloat::from(1.0e300),
    ];
    // - every pair of special and finite values, in both directions
    for x in &values {
        for y in &values {
            test(x.clone(), y.clone());
        }
    }
}

#[test]
fn clone_and_clone_from_properties() {
    big_exponent_float_pair_gen().test_properties(|(x, y)| {
        let mut mut_x = x.clone();
        assert!(mut_x.is_valid());
        assert_eq!(
            ComparableBigExponentFloat(mut_x.clone()),
            ComparableBigExponentFloat(x)
        );
        mut_x.clone_from(&y);
        assert!(mut_x.is_valid());
        assert_eq!(
            ComparableBigExponentFloat(mut_x),
            ComparableBigExponentFloat(y)
        );
    });
}
