// Copyright © 2026 Mikhail Hogrefe
//
// This file is part of Malachite.
//
// Malachite is free software: you can redistribute it and/or modify it under the terms of the GNU
// Lesser General Public License (LGPL) as published by the Free Software Foundation; either version
// 3 of the License, or (at your option) any later version. See <https://www.gnu.org/licenses/>.

use core::str::FromStr;
use malachite_float::big_exponent_float::ComparableBigExponentFloatRef;
use malachite_float::complex_big_exponent_float::{
    ComparableComplexBigExponentFloat, ComparableComplexBigExponentFloatRef,
};
use malachite_float::test_util::generators::big_exponent_float_triple_gen;
use malachite_float::{BigExponentFloat, ComplexBigExponentFloat};
use std::cmp::Ordering::*;

fn complex(real: &str, imaginary: &str) -> ComplexBigExponentFloat {
    ComplexBigExponentFloat {
        real: BigExponentFloat::from_str(real).unwrap(),
        imaginary: BigExponentFloat::from_str(imaginary).unwrap(),
    }
}

// All the `ComplexBigExponentFloat`s whose parts are among three values.
fn combinations(
    a: &BigExponentFloat,
    b: &BigExponentFloat,
    c: &BigExponentFloat,
) -> Vec<ComplexBigExponentFloat> {
    let mut out = Vec::new();
    for real in [a, b, c] {
        for imaginary in [a, b, c] {
            out.push(ComplexBigExponentFloat {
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
        complex("NaN", "-Infinity"),
        complex("NaN", "NaN"),
        complex("NaN", "1.0"),
        complex("0.0", "-Infinity"),
        complex("0.0", "-1.0"),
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
                ComparableComplexBigExponentFloatRef(x)
                    .cmp(&ComparableComplexBigExponentFloatRef(y)),
                o
            );
            assert_eq!(
                ComparableComplexBigExponentFloatRef(x)
                    .partial_cmp(&ComparableComplexBigExponentFloatRef(y)),
                Some(o)
            );
            assert_eq!(
                ComparableComplexBigExponentFloat(x.clone())
                    .cmp(&ComparableComplexBigExponentFloat(y.clone())),
                o
            );
            assert_eq!(
                ComparableComplexBigExponentFloat(x.clone())
                    .partial_cmp(&ComparableComplexBigExponentFloat(y.clone())),
                Some(o)
            );
        }
    }
}

#[test]
fn cmp_properties() {
    big_exponent_float_triple_gen().test_properties(|(a, b, c)| {
        let mut xs = combinations(&a, &b, &c);
        for x in &xs {
            for y in &xs {
                let o = ComparableComplexBigExponentFloatRef(x)
                    .cmp(&ComparableComplexBigExponentFloatRef(y));
                assert_eq!(
                    ComparableComplexBigExponentFloatRef(y)
                        .cmp(&ComparableComplexBigExponentFloatRef(x)),
                    o.reverse()
                );
                // - the order agrees with equality
                assert_eq!(
                    o == Equal,
                    ComparableComplexBigExponentFloatRef(x)
                        == ComparableComplexBigExponentFloatRef(y)
                );
                let real_o = ComparableBigExponentFloatRef(&x.real)
                    .cmp(&ComparableBigExponentFloatRef(&y.real));
                if real_o != Equal {
                    assert_eq!(o, real_o);
                }
            }
        }
        // - transitivity: after sorting, every pair is in order
        xs.sort_by(|x, y| {
            ComparableComplexBigExponentFloatRef(x).cmp(&ComparableComplexBigExponentFloatRef(y))
        });
        for (i, x) in xs.iter().enumerate() {
            for y in &xs[i..] {
                assert!(
                    ComparableComplexBigExponentFloatRef(x)
                        <= ComparableComplexBigExponentFloatRef(y)
                );
            }
        }
    });
}
