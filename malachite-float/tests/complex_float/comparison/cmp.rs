// Copyright © 2026 Mikhail Hogrefe
//
// This file is part of Malachite.
//
// Malachite is free software: you can redistribute it and/or modify it under the terms of the GNU
// Lesser General Public License (LGPL) as published by the Free Software Foundation; either version
// 3 of the License, or (at your option) any later version. See <https://www.gnu.org/licenses/>.

use core::str::FromStr;
use malachite_float::test_util::generators::float_triple_gen;
use malachite_float::{
    ComparableComplexFloat, ComparableComplexFloatRef, ComparableFloatRef, ComplexFloat, Float,
};
use std::cmp::Ordering::*;

fn complex(real: &str, imaginary: &str) -> ComplexFloat {
    ComplexFloat {
        real: Float::from_str(real).unwrap(),
        imaginary: Float::from_str(imaginary).unwrap(),
    }
}

// All the `ComplexFloat`s whose parts are among three values.
fn combinations(a: &Float, b: &Float, c: &Float) -> Vec<ComplexFloat> {
    let mut out = Vec::new();
    for real in [a, b, c] {
        for imaginary in [a, b, c] {
            out.push(ComplexFloat {
                real: real.clone(),
                imaginary: imaginary.clone(),
            });
        }
    }
    out
}

#[test]
fn test_cmp() {
    // - the values, in increasing order
    let xs = [
        complex("-Infinity", "1.0"),
        complex("-1.0", "Infinity"),
        complex("-0.0", "1.0"),
        complex("NaN", "-Infinity"),
        complex("NaN", "NaN"),
        complex("NaN", "1.0"),
        complex("0.0", "-Infinity"),
        complex("0.0", "-1.0"),
        complex("0.0", "-0.0"),
        complex("0.0", "NaN"),
        complex("0.0", "0.0"),
        complex("0.0", "1.0"),
        complex("1.0", "-1.0"),
        complex("1.0", "0.0"),
        complex("Infinity", "-1.0"),
        complex("Infinity", "Infinity"),
    ];
    for (i, x) in xs.iter().enumerate() {
        for (j, y) in xs.iter().enumerate() {
            let o = i.cmp(&j);
            assert_eq!(
                ComparableComplexFloatRef(x).cmp(&ComparableComplexFloatRef(y)),
                o
            );
            assert_eq!(
                ComparableComplexFloatRef(x).partial_cmp(&ComparableComplexFloatRef(y)),
                Some(o)
            );
            assert_eq!(
                ComparableComplexFloat(x.clone()).cmp(&ComparableComplexFloat(y.clone())),
                o
            );
            assert_eq!(
                ComparableComplexFloat(x.clone()).partial_cmp(&ComparableComplexFloat(y.clone())),
                Some(o)
            );
        }
    }
}

#[test]
fn cmp_properties() {
    float_triple_gen().test_properties(|(a, b, c)| {
        let mut xs = combinations(&a, &b, &c);
        for x in &xs {
            for y in &xs {
                let o = ComparableComplexFloatRef(x).cmp(&ComparableComplexFloatRef(y));
                assert_eq!(
                    ComparableComplexFloatRef(y).cmp(&ComparableComplexFloatRef(x)),
                    o.reverse()
                );
                // - the order agrees with equality
                assert_eq!(
                    o == Equal,
                    ComparableComplexFloatRef(x) == ComparableComplexFloatRef(y)
                );
                let real_o = ComparableFloatRef(&x.real).cmp(&ComparableFloatRef(&y.real));
                if real_o != Equal {
                    assert_eq!(o, real_o);
                }
            }
        }
        // - transitivity: after sorting, every pair is in order
        xs.sort_by(|x, y| ComparableComplexFloatRef(x).cmp(&ComparableComplexFloatRef(y)));
        for (i, x) in xs.iter().enumerate() {
            for y in &xs[i..] {
                assert!(ComparableComplexFloatRef(x) <= ComparableComplexFloatRef(y));
            }
        }
    });
}
