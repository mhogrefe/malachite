// Copyright © 2026 Mikhail Hogrefe
//
// This file is part of Malachite.
//
// Malachite is free software: you can redistribute it and/or modify it under the terms of the GNU
// Lesser General Public License (LGPL) as published by the Free Software Foundation; either version
// 3 of the License, or (at your option) any later version. See <https://www.gnu.org/licenses/>.

use core::str::FromStr;
use malachite_base::num::arithmetic::traits::AbsSquared;
use malachite_base::rounding_modes::RoundingMode::{self, *};
use malachite_float::big_exponent_float::ComparableBigExponentFloatRef;
use malachite_float::test_util::generators::{
    gaussian_rational_unsigned_pair_gen_var_1,
    gaussian_rational_unsigned_rounding_mode_triple_gen_var_1,
};
use malachite_float::{BigExponentFloat, ComplexBigExponentFloat};
use malachite_q::gaussian_rational::GaussianRational;
use std::cmp::Ordering::{self, *};

#[test]
fn test_abs_gaussian_rational_prec_round() {
    let test = |x: &str, prec: u64, rm, out: &str, o_out: Ordering| {
        let x = GaussianRational::from_str(x).unwrap();
        for (y, o) in [
            ComplexBigExponentFloat::abs_gaussian_rational_prec_round_ref(&x, prec, rm),
            ComplexBigExponentFloat::abs_gaussian_rational_prec_round(x, prec, rm),
        ] {
            assert!(y.is_valid());
            assert_eq!(y.to_string(), out);
            assert_eq!(o, o_out);
        }
    };
    test("3/5-4i/7", 1, Floor, "0.50", Less);
    test("3/5-4i/7", 1, Ceiling, "1.0", Greater);
    test("3/5-4i/7", 1, Down, "0.50", Less);
    test("3/5-4i/7", 1, Up, "1.0", Greater);
    test("3/5-4i/7", 1, Nearest, "1.0", Greater);
    test(
        "3/5-4i/7",
        100,
        Floor,
        "0.82857142857142857142857142857123",
        Less,
    );
    test(
        "3/5-4i/7",
        100,
        Ceiling,
        "0.8285714285714285714285714285720",
        Greater,
    );
    test(
        "3/5-4i/7",
        100,
        Down,
        "0.82857142857142857142857142857123",
        Less,
    );
    test(
        "3/5-4i/7",
        100,
        Up,
        "0.8285714285714285714285714285720",
        Greater,
    );
    test(
        "3/5-4i/7",
        100,
        Nearest,
        "0.82857142857142857142857142857123",
        Less,
    );
    test("3/5-4i/7", 20, Floor, "0.8285713", Less);
    test("3/5-4i/7", 20, Ceiling, "0.82857227", Greater);
    test("3/5-4i/7", 20, Down, "0.8285713", Less);
    test("3/5-4i/7", 20, Up, "0.82857227", Greater);
    test("3/5-4i/7", 20, Nearest, "0.8285713", Less);
    test("0", 10, Nearest, "0.0", Equal);
    test("0", 10, Ceiling, "0.0", Equal);
    test("1", 10, Nearest, "1.0", Equal);
    test("1", 10, Ceiling, "1.0", Equal);
    test("-1", 10, Nearest, "1.0", Equal);
    test("-1", 10, Ceiling, "1.0", Equal);
    test("i", 10, Nearest, "1.0", Equal);
    test("i", 10, Ceiling, "1.0", Equal);
    test("-i", 10, Nearest, "1.0", Equal);
    test("-i", 10, Ceiling, "1.0", Equal);
    test("2", 10, Nearest, "2.0", Equal);
    test("2", 10, Ceiling, "2.0", Equal);
    test("3/5+4i/5", 10, Nearest, "1.0", Equal);
    test("3/5+4i/5", 10, Ceiling, "1.0", Equal);
    test("-3/4+i", 10, Nearest, "1.2", Equal);
    test("-3/4+i", 10, Ceiling, "1.2", Equal);
    test("-3/4-i", 10, Nearest, "1.2", Equal);
    test("-3/4-i", 10, Ceiling, "1.2", Equal);
    test("4/9", 10, Nearest, "0.4443", Less);
    test("4/9", 10, Ceiling, "0.44482", Greater);
    test("-4/9", 10, Nearest, "0.4443", Less);
    test("-4/9", 10, Ceiling, "0.44482", Greater);
    test("-4i/9", 10, Nearest, "0.4443", Less);
    test("-4i/9", 10, Ceiling, "0.44482", Greater);
    test("1/3", 10, Nearest, "0.33350", Greater);
    test("1/3", 10, Ceiling, "0.33350", Greater);
    test("-1/3", 10, Nearest, "0.33350", Greater);
    test("-1/3", 10, Ceiling, "0.33350", Greater);
    test("2i/3", 10, Nearest, "0.66699", Greater);
    test("2i/3", 10, Ceiling, "0.66699", Greater);
    test("-1/3+i/3", 10, Nearest, "0.47119", Less);
    test("-1/3+i/3", 10, Ceiling, "0.4717", Greater);
    test("-1/3-i/3", 10, Nearest, "0.47119", Less);
    test("-1/3-i/3", 10, Ceiling, "0.4717", Greater);
    test("100/3-1000i/7", 10, Nearest, "146.75", Greater);
    test("100/3-1000i/7", 10, Ceiling, "146.75", Greater);
    test(
        "1/10000000000000000000000000000000000000000-i/3",
        10,
        Nearest,
        "0.33350",
        Greater,
    );
    test(
        "1/10000000000000000000000000000000000000000-i/3",
        10,
        Ceiling,
        "0.33350",
        Greater,
    );
    test(
        "-1/3+i/10000000000000000000000000000000000000000",
        10,
        Nearest,
        "0.33350",
        Greater,
    );
    test(
        "-1/3+i/10000000000000000000000000000000000000000",
        10,
        Ceiling,
        "0.33350",
        Greater,
    );
    test("3/5+4i/5", 1, Exact, "1.0", Equal);
}

#[test]
fn test_abs_gaussian_rational_prec() {
    let test = |x: &str, prec: u64, out: &str, o_out: Ordering| {
        let x = GaussianRational::from_str(x).unwrap();
        for (y, o) in [
            ComplexBigExponentFloat::abs_gaussian_rational_prec_ref(&x, prec),
            ComplexBigExponentFloat::abs_gaussian_rational_prec(x, prec),
        ] {
            assert!(y.is_valid());
            assert_eq!(y.to_string(), out);
            assert_eq!(o, o_out);
        }
    };
    test("3/5-4i/7", 1, "1.0", Greater);
    test("3/5-4i/7", 100, "0.82857142857142857142857142857123", Less);
    test("3/5-4i/7", 20, "0.8285713", Less);
    test("0", 10, "0.0", Equal);
    test("1", 10, "1.0", Equal);
    test("-1", 10, "1.0", Equal);
    test("i", 10, "1.0", Equal);
    test("-i", 10, "1.0", Equal);
    test("2", 10, "2.0", Equal);
    test("3/5+4i/5", 10, "1.0", Equal);
    test("-3/4+i", 10, "1.2", Equal);
    test("-3/4-i", 10, "1.2", Equal);
    test("4/9", 10, "0.4443", Less);
    test("-4/9", 10, "0.4443", Less);
    test("-4i/9", 10, "0.4443", Less);
    test("1/3", 10, "0.33350", Greater);
    test("-1/3", 10, "0.33350", Greater);
    test("2i/3", 10, "0.66699", Greater);
    test("-1/3+i/3", 10, "0.47119", Less);
    test("-1/3-i/3", 10, "0.47119", Less);
    test("100/3-1000i/7", 10, "146.75", Greater);
    test(
        "1/10000000000000000000000000000000000000000-i/3",
        10,
        "0.33350",
        Greater,
    );
    test(
        "-1/3+i/10000000000000000000000000000000000000000",
        10,
        "0.33350",
        Greater,
    );
}

#[test]
#[should_panic]
fn abs_gaussian_rational_prec_round_fail_1() {
    ComplexBigExponentFloat::abs_gaussian_rational_prec_round(
        GaussianRational::from_str("3/5-4i/7").unwrap(),
        0,
        Floor,
    );
}

#[test]
#[should_panic]
fn abs_gaussian_rational_prec_round_ref_fail_1() {
    ComplexBigExponentFloat::abs_gaussian_rational_prec_round_ref(
        &GaussianRational::from_str("3/5-4i/7").unwrap(),
        0,
        Floor,
    );
}

#[test]
#[should_panic]
fn abs_gaussian_rational_prec_round_fail_2() {
    ComplexBigExponentFloat::abs_gaussian_rational_prec_round(
        GaussianRational::from_str("3/5-4i/7").unwrap(),
        5,
        Exact,
    );
}

#[test]
#[should_panic]
fn abs_gaussian_rational_prec_round_ref_fail_2() {
    ComplexBigExponentFloat::abs_gaussian_rational_prec_round_ref(
        &GaussianRational::from_str("3/5-4i/7").unwrap(),
        5,
        Exact,
    );
}

#[test]
#[should_panic]
fn abs_gaussian_rational_prec_fail_1() {
    ComplexBigExponentFloat::abs_gaussian_rational_prec(
        GaussianRational::from_str("3/5-4i/7").unwrap(),
        0,
    );
}

#[test]
#[should_panic]
fn abs_gaussian_rational_prec_ref_fail_1() {
    ComplexBigExponentFloat::abs_gaussian_rational_prec_ref(
        &GaussianRational::from_str("3/5-4i/7").unwrap(),
        0,
    );
}

#[allow(clippy::needless_pass_by_value)]
fn abs_gaussian_rational_prec_round_helper((x, prec, rm): (GaussianRational, u64, RoundingMode)) {
    let (y, o) = ComplexBigExponentFloat::abs_gaussian_rational_prec_round_ref(&x, prec, rm);
    assert!(y.is_valid());
    let (y_alt, o_alt) =
        ComplexBigExponentFloat::abs_gaussian_rational_prec_round(x.clone(), prec, rm);
    assert_eq!(
        ComparableBigExponentFloatRef(&y_alt),
        ComparableBigExponentFloatRef(&y)
    );
    assert_eq!(o_alt, o);
    // - the absolute value is the square root of a `Rational`
    let (y_alt, o_alt) = BigExponentFloat::sqrt_rational_prec_round((&x).abs_squared(), prec, rm);
    assert_eq!(
        ComparableBigExponentFloatRef(&y_alt),
        ComparableBigExponentFloatRef(&y)
    );
    assert_eq!(o_alt, o);
    // - agrees with the function of a `ComplexBigExponentFloat`, if the input can be converted
    //   exactly
    let y_exact = GaussianRational::from(x.numerator_ref());
    let y_float = ComplexBigExponentFloat::from(x.numerator_ref());
    if rm != Exact {
        let (y_1, o_1) =
            ComplexBigExponentFloat::abs_gaussian_rational_prec_round_ref(&y_exact, prec, rm);
        let (y_2, o_2) = y_float.abs_prec_round_ref(prec, rm);
        assert_eq!(
            ComparableBigExponentFloatRef(&y_1),
            ComparableBigExponentFloatRef(&y_2)
        );
        assert_eq!(o_1, o_2);
    }
}

#[test]
fn abs_gaussian_rational_prec_round_properties() {
    gaussian_rational_unsigned_rounding_mode_triple_gen_var_1()
        .test_properties(abs_gaussian_rational_prec_round_helper);
}

#[allow(clippy::needless_pass_by_value)]
fn abs_gaussian_rational_prec_helper((x, prec): (GaussianRational, u64)) {
    let (y, o) = ComplexBigExponentFloat::abs_gaussian_rational_prec_ref(&x, prec);
    assert!(y.is_valid());
    let (y_alt, o_alt) = ComplexBigExponentFloat::abs_gaussian_rational_prec(x.clone(), prec);
    assert_eq!(
        ComparableBigExponentFloatRef(&y_alt),
        ComparableBigExponentFloatRef(&y)
    );
    assert_eq!(o_alt, o);
    let (y_alt, o_alt) =
        ComplexBigExponentFloat::abs_gaussian_rational_prec_round_ref(&x, prec, Nearest);
    assert_eq!(
        ComparableBigExponentFloatRef(&y_alt),
        ComparableBigExponentFloatRef(&y)
    );
    assert_eq!(o_alt, o);
}

#[test]
fn abs_gaussian_rational_prec_properties() {
    gaussian_rational_unsigned_pair_gen_var_1().test_properties(abs_gaussian_rational_prec_helper);
}
