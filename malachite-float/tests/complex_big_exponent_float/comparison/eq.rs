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
fn test_eq() {
    let test = |a, b, c, d, eq, comparable_eq| {
        let x = complex(a, b);
        let y = complex(c, d);
        assert_eq!(x == y, eq);
        assert_eq!(y == x, eq);
        assert_eq!(
            ComparableComplexBigExponentFloatRef(&x) == ComparableComplexBigExponentFloatRef(&y),
            comparable_eq
        );
        assert_eq!(
            ComparableComplexBigExponentFloat(x) == ComparableComplexBigExponentFloat(y),
            comparable_eq
        );
    };
    test("0.0", "0.0", "0.0", "0.0", true, true);
    test("1.0", "2.0", "1.0", "2.0", true, true);
    test("1.0", "2.0", "2.0", "1.0", false, false);
    test("1.0", "2.0", "1.0", "-2.0", false, false);
    test("NaN", "0.0", "NaN", "0.0", false, true);
    test("0.0", "NaN", "0.0", "NaN", false, true);
    test("NaN", "NaN", "NaN", "NaN", false, true);
    test("NaN", "0.0", "0.0", "NaN", false, false);
    test("Infinity", "1.0", "Infinity", "1.0", true, true);
    test("Infinity", "1.0", "-Infinity", "1.0", false, false);
}

#[test]
fn eq_properties() {
    big_exponent_float_triple_gen().test_properties(|(a, b, c)| {
        let xs = combinations(&a, &b, &c);
        for x in &xs {
            // - unwrapped values are equal to themselves unless a part is NaN
            assert_eq!(*x == x.clone(), !x.real.is_nan() && !x.imaginary.is_nan());
            assert!(
                ComparableComplexBigExponentFloatRef(x)
                    == ComparableComplexBigExponentFloatRef(&x.clone())
            );
            for y in &xs {
                let eq = x == y;
                assert_eq!(eq, x.real == y.real && x.imaginary == y.imaginary);
                assert_eq!(y == x, eq);

                let comparable_eq = ComparableComplexBigExponentFloatRef(x)
                    == ComparableComplexBigExponentFloatRef(y);
                assert_eq!(
                    comparable_eq,
                    ComparableBigExponentFloatRef(&x.real)
                        == ComparableBigExponentFloatRef(&y.real)
                        && ComparableBigExponentFloatRef(&x.imaginary)
                            == ComparableBigExponentFloatRef(&y.imaginary)
                );
                assert_eq!(
                    ComparableComplexBigExponentFloatRef(y)
                        == ComparableComplexBigExponentFloatRef(x),
                    comparable_eq
                );
                assert_eq!(
                    ComparableComplexBigExponentFloat(x.clone())
                        == ComparableComplexBigExponentFloat(y.clone()),
                    comparable_eq
                );
            }
        }
    });
}
