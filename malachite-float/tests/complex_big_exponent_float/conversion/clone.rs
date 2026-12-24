// Copyright © 2026 Mikhail Hogrefe
//
// This file is part of Malachite.
//
// Malachite is free software: you can redistribute it and/or modify it under the terms of the GNU
// Lesser General Public License (LGPL) as published by the Free Software Foundation; either version
// 3 of the License, or (at your option) any later version. See <https://www.gnu.org/licenses/>.

use malachite_base::num::basic::traits::{Infinity, NaN, NegativeInfinity, Zero};
use malachite_float::big_exponent_float::ComparableBigExponentFloat;
use malachite_float::test_util::generators::big_exponent_float_pair_gen;
use malachite_float::{BigExponentFloat, ComplexBigExponentFloat};

fn assert_identical(x: &ComplexBigExponentFloat, y: &ComplexBigExponentFloat) {
    assert!(x.is_valid());
    assert_eq!(
        ComparableBigExponentFloat(x.real.clone()),
        ComparableBigExponentFloat(y.real.clone())
    );
    assert_eq!(
        ComparableBigExponentFloat(x.imaginary.clone()),
        ComparableBigExponentFloat(y.imaginary.clone())
    );
}

#[test]
fn test_clone_and_clone_from() {
    let parts = [
        BigExponentFloat::NAN,
        BigExponentFloat::INFINITY,
        BigExponentFloat::NEGATIVE_INFINITY,
        BigExponentFloat::ZERO,
        BigExponentFloat::from(1.5),
        BigExponentFloat::from(-0.1),
        BigExponentFloat::from(1.0e300),
    ];
    let mut values = Vec::new();
    for real in &parts {
        for imaginary in &parts {
            values.push(ComplexBigExponentFloat {
                real: real.clone(),
                imaginary: imaginary.clone(),
            });
        }
    }
    // - every pair of values with special and finite parts, in both directions
    for x in &values {
        assert_identical(&x.clone(), x);
        for y in &values {
            let mut mut_x = x.clone();
            mut_x.clone_from(y);
            assert_identical(&mut_x, y);
        }
    }
}

#[test]
fn clone_and_clone_from_properties() {
    big_exponent_float_pair_gen().test_properties(|(a, b)| {
        let x = ComplexBigExponentFloat {
            real: a.clone(),
            imaginary: b.clone(),
        };
        let y = ComplexBigExponentFloat {
            real: b,
            imaginary: a,
        };
        let mut mut_x = x.clone();
        assert_identical(&mut_x, &x);
        mut_x.clone_from(&y);
        assert_identical(&mut_x, &y);
    });
}
