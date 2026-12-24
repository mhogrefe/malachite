// Copyright © 2026 Mikhail Hogrefe
//
// This file is part of Malachite.
//
// Malachite is free software: you can redistribute it and/or modify it under the terms of the GNU
// Lesser General Public License (LGPL) as published by the Free Software Foundation; either version
// 3 of the License, or (at your option) any later version. See <https://www.gnu.org/licenses/>.

use core::str::FromStr;
use malachite_base::num::basic::traits::{One, Zero};
use malachite_float::test_util::generators::float_triple_gen;
use malachite_float::{
    ComparableComplexFloat, ComparableComplexFloatRef, ComparableFloatRef, ComplexFloat, Float,
};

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
fn test_eq() {
    let test = |a, b, c, d, eq, comparable_eq| {
        let x = complex(a, b);
        let y = complex(c, d);
        assert_eq!(x == y, eq);
        assert_eq!(y == x, eq);
        assert_eq!(
            ComparableComplexFloatRef(&x) == ComparableComplexFloatRef(&y),
            comparable_eq
        );
        assert_eq!(
            ComparableComplexFloat(x) == ComparableComplexFloat(y),
            comparable_eq
        );
    };
    test("0.0", "0.0", "0.0", "0.0", true, true);
    test("0.0", "0.0", "-0.0", "0.0", true, false);
    test("0.0", "0.0", "0.0", "-0.0", true, false);
    test("1.0", "2.0", "1.0", "2.0", true, true);
    test("1.0", "2.0", "2.0", "1.0", false, false);
    test("1.0", "2.0", "1.0", "-2.0", false, false);
    test("NaN", "0.0", "NaN", "0.0", false, true);
    test("0.0", "NaN", "0.0", "NaN", false, true);
    test("NaN", "NaN", "NaN", "NaN", false, true);
    test("NaN", "0.0", "0.0", "NaN", false, false);
    test("Infinity", "1.0", "Infinity", "1.0", true, true);
    test("Infinity", "1.0", "-Infinity", "1.0", false, false);

    // - parts with the same value but different precisions
    let x = ComplexFloat::ONE;
    let y = ComplexFloat {
        real: Float::one_prec(100),
        imaginary: Float::ZERO,
    };
    assert!(x == y);
    assert!(ComparableComplexFloatRef(&x) != ComparableComplexFloatRef(&y));
}

#[test]
fn eq_properties() {
    float_triple_gen().test_properties(|(a, b, c)| {
        let xs = combinations(&a, &b, &c);
        for x in &xs {
            // - unwrapped values are equal to themselves unless a part is NaN
            assert_eq!(*x == x.clone(), !x.real.is_nan() && !x.imaginary.is_nan());
            assert!(ComparableComplexFloatRef(x) == ComparableComplexFloatRef(&x.clone()));
            for y in &xs {
                let eq = x == y;
                assert_eq!(eq, x.real == y.real && x.imaginary == y.imaginary);
                assert_eq!(y == x, eq);

                let comparable_eq = ComparableComplexFloatRef(x) == ComparableComplexFloatRef(y);
                assert_eq!(
                    comparable_eq,
                    ComparableFloatRef(&x.real) == ComparableFloatRef(&y.real)
                        && ComparableFloatRef(&x.imaginary) == ComparableFloatRef(&y.imaginary)
                );
                assert_eq!(
                    ComparableComplexFloatRef(y) == ComparableComplexFloatRef(x),
                    comparable_eq
                );
                assert_eq!(
                    ComparableComplexFloat(x.clone()) == ComparableComplexFloat(y.clone()),
                    comparable_eq
                );
            }
        }
    });
}
