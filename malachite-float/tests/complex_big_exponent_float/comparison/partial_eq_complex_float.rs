// Copyright © 2026 Mikhail Hogrefe
//
// This file is part of Malachite.
//
// Malachite is free software: you can redistribute it and/or modify it under the terms of the GNU
// Lesser General Public License (LGPL) as published by the Free Software Foundation; either version
// 3 of the License, or (at your option) any later version. See <https://www.gnu.org/licenses/>.

use core::str::FromStr;
use malachite_float::test_util::big_exponent_float::float_to_big_exponent_float;
use malachite_float::test_util::generators::{
    big_exponent_float_float_pair_gen, float_quadruple_gen,
};
use malachite_float::{BigExponentFloat, ComplexBigExponentFloat, ComplexFloat, Float};

#[test]
fn test_partial_eq_complex_float() {
    let test = |a, b, c, d, out| {
        let x = ComplexBigExponentFloat {
            real: BigExponentFloat::from_str(a).unwrap(),
            imaginary: BigExponentFloat::from_str(b).unwrap(),
        };
        let y = ComplexFloat {
            real: Float::from_str(c).unwrap(),
            imaginary: Float::from_str(d).unwrap(),
        };
        assert_eq!(x == y, out);
        assert_eq!(y == x, out);
    };
    test("0.0", "0.0", "0.0", "0.0", true);
    test("0.0", "0.0", "-0.0", "-0.0", true);
    test("1.0", "-0.5", "1.0", "-0.5", true);
    test("1.0", "-0.5", "1.0", "0.5", false);
    test("1.0", "-0.5", "-0.5", "1.0", false);
    test("Infinity", "1.0", "Infinity", "1.0", true);
    test("Infinity", "1.0", "-Infinity", "1.0", false);
    test("NaN", "1.0", "NaN", "1.0", false);
    test("1.0", "NaN", "1.0", "NaN", false);
    test("NaN", "NaN", "NaN", "NaN", false);
}

#[test]
fn partial_eq_complex_float_properties() {
    big_exponent_float_float_pair_gen().test_properties(|(x, y)| {
        let eq = x == y;
        let x = ComplexBigExponentFloat {
            real: x.clone(),
            imaginary: x,
        };
        let y = ComplexFloat {
            real: y.clone(),
            imaginary: y,
        };
        assert_eq!(x == y, eq);
        assert_eq!(y == x, eq);
    });

    // - agreement with the equality of `ComplexFloat`s
    float_quadruple_gen().test_properties(|(a, b, c, d)| {
        let x = ComplexBigExponentFloat {
            real: float_to_big_exponent_float(&a),
            imaginary: float_to_big_exponent_float(&b),
        };
        let y = ComplexFloat {
            real: a,
            imaginary: b,
        };
        let z = ComplexFloat {
            real: c,
            imaginary: d,
        };
        assert_eq!(x == z, y == z);
        assert_eq!(z == x, y == z);
        assert_eq!(x == y, !y.real.is_nan() && !y.imaginary.is_nan());
    });
}
