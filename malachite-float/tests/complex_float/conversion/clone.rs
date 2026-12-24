// Copyright © 2026 Mikhail Hogrefe
//
// This file is part of Malachite.
//
// Malachite is free software: you can redistribute it and/or modify it under the terms of the GNU
// Lesser General Public License (LGPL) as published by the Free Software Foundation; either version
// 3 of the License, or (at your option) any later version. See <https://www.gnu.org/licenses/>.

use malachite_base::num::basic::traits::{Infinity, NaN, NegativeInfinity, NegativeZero, Zero};
use malachite_float::test_util::generators::float_pair_gen;
use malachite_float::{ComparableFloat, ComplexFloat, Float};

fn assert_identical(x: &ComplexFloat, y: &ComplexFloat) {
    assert!(x.is_valid());
    assert_eq!(
        ComparableFloat(x.real.clone()),
        ComparableFloat(y.real.clone())
    );
    assert_eq!(
        ComparableFloat(x.imaginary.clone()),
        ComparableFloat(y.imaginary.clone())
    );
}

#[test]
fn test_clone_and_clone_from() {
    let parts = [
        Float::NAN,
        Float::INFINITY,
        Float::NEGATIVE_INFINITY,
        Float::ZERO,
        Float::NEGATIVE_ZERO,
        Float::from(1.5),
        Float::from(-0.1),
        Float::from(1.0e300),
    ];
    let mut values = Vec::new();
    for real in &parts {
        for imaginary in &parts {
            values.push(ComplexFloat {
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
    float_pair_gen().test_properties(|(a, b)| {
        let x = ComplexFloat {
            real: a.clone(),
            imaginary: b.clone(),
        };
        let y = ComplexFloat {
            real: b,
            imaginary: a,
        };
        let mut mut_x = x.clone();
        assert_identical(&mut_x, &x);
        mut_x.clone_from(&y);
        assert_identical(&mut_x, &y);
    });
}
