// Copyright © 2026 Mikhail Hogrefe
//
// This file is part of Malachite.
//
// Malachite is free software: you can redistribute it and/or modify it under the terms of the GNU
// Lesser General Public License (LGPL) as published by the Free Software Foundation; either version
// 3 of the License, or (at your option) any later version. See <https://www.gnu.org/licenses/>.

use core::str::FromStr;
use malachite_base::num::arithmetic::traits::Conjugate;
use malachite_base::rounding_modes::RoundingMode::{self, *};
use malachite_float::ComplexBigExponentFloat;
use malachite_float::big_exponent_float::ComparableBigExponentFloatRef;
use malachite_float::test_util::generators::{
    gaussian_rational_ln_abs_gamma_prec_and_rm_gen, gaussian_rational_unsigned_pair_gen_var_1,
};
use malachite_q::gaussian_rational::GaussianRational;
use std::cmp::Ordering::{self, *};

#[test]
fn test_ln_abs_gamma_gaussian_rational_prec_round() {
    let test = |s, prec: u64, rm, out: &str, o_out: Ordering| {
        let x = GaussianRational::from_str(s).unwrap();
        for (y, o) in [
            ComplexBigExponentFloat::ln_abs_gamma_gaussian_rational_prec_round(x.clone(), prec, rm),
            ComplexBigExponentFloat::ln_abs_gamma_gaussian_rational_prec_round_ref(&x, prec, rm),
        ] {
            assert!(y.is_valid());
            assert_eq!(ComparableBigExponentFloatRef(&y).to_string(), out);
            assert_eq!(o, o_out);
        }
    };
    test("1/3-19i/7", 1, Floor, "-4.0", Less);
    test("1/3-19i/7", 1, Ceiling, "-2.0", Greater);
    test("1/3-19i/7", 1, Down, "-2.0", Greater);
    test("1/3-19i/7", 1, Up, "-4.0", Less);
    test("1/3-19i/7", 1, Nearest, "-4.0", Less);
    test("1/3-19i/7", 20, Floor, "-3.510216", Less);
    test("1/3-19i/7", 20, Ceiling, "-3.5102119", Greater);
    test("1/3-19i/7", 20, Down, "-3.5102119", Greater);
    test("1/3-19i/7", 20, Up, "-3.510216", Less);
    test("1/3-19i/7", 20, Nearest, "-3.510216", Less);
    test(
        "1/3-19i/7",
        100,
        Floor,
        "-3.5102145475467999132929835029513",
        Less,
    );
    test(
        "1/3-19i/7",
        100,
        Ceiling,
        "-3.510214547546799913292983502948",
        Greater,
    );
    test(
        "1/3-19i/7",
        100,
        Down,
        "-3.510214547546799913292983502948",
        Greater,
    );
    test(
        "1/3-19i/7",
        100,
        Up,
        "-3.5102145475467999132929835029513",
        Less,
    );
    test(
        "1/3-19i/7",
        100,
        Nearest,
        "-3.5102145475467999132929835029513",
        Less,
    );
    test("0", 10, Nearest, "Infinity", Equal);
    test("1", 10, Nearest, "0.0", Equal);
    test("2", 10, Nearest, "0.0", Equal);
    test("-3", 10, Nearest, "Infinity", Equal);
    test("5/2", 10, Nearest, "0.28467", Less);
    test("-7/3", 10, Nearest, "0.2666", Less);
    test("i", 10, Nearest, "-0.65137", Less);
    test("1/3+i/2", 10, Nearest, "0.26416", Less);
    test("-1/3+5i/2", 10, Nearest, "-3.781", Greater);
    test(
        "1+i/1000000000000000000000000000000",
        10,
        Nearest,
        "-8.2285e-61",
        Less,
    );
    test(
        "2-i/1000000000000000000000000000000",
        10,
        Nearest,
        "-3.2270e-61",
        Less,
    );
    test("-100/3+i/7", 10, Nearest, "-85.125", Less);
    test("1/7+100i/3", 10, Nearest, "-52.688", Greater);
    test("2", 20, Exact, "0.0", Equal);
    test("-3", 20, Exact, "Infinity", Equal);
}

#[test]
fn test_ln_abs_gamma_gaussian_rational_prec() {
    let test = |s, prec: u64, out: &str, o_out: Ordering| {
        let x = GaussianRational::from_str(s).unwrap();
        for (y, o) in [
            ComplexBigExponentFloat::ln_abs_gamma_gaussian_rational_prec(x.clone(), prec),
            ComplexBigExponentFloat::ln_abs_gamma_gaussian_rational_prec_ref(&x, prec),
        ] {
            assert!(y.is_valid());
            assert_eq!(ComparableBigExponentFloatRef(&y).to_string(), out);
            assert_eq!(o, o_out);
        }
    };
    test("1/3-19i/7", 1, "-4.0", Less);
    test("1/3-19i/7", 10, "-3.5117", Less);
    test("1/3-19i/7", 100, "-3.5102145475467999132929835029513", Less);
    test("0", 10, "Infinity", Equal);
    test("1", 10, "0.0", Equal);
    test("2", 10, "0.0", Equal);
    test("-3", 10, "Infinity", Equal);
    test("5/2", 10, "0.28467", Less);
    test("-7/3", 10, "0.2666", Less);
    test("i", 10, "-0.65137", Less);
    test("1/3+i/2", 10, "0.26416", Less);
    test("-1/3+5i/2", 10, "-3.781", Greater);
    test(
        "1+i/1000000000000000000000000000000",
        10,
        "-8.2285e-61",
        Less,
    );
    test(
        "2-i/1000000000000000000000000000000",
        10,
        "-3.2270e-61",
        Less,
    );
    test("-100/3+i/7", 10, "-85.125", Less);
}

#[test]
#[should_panic]
fn ln_abs_gamma_gaussian_rational_prec_round_fail_1() {
    let x = GaussianRational::from_str("1/3-19i/7").unwrap();
    ComplexBigExponentFloat::ln_abs_gamma_gaussian_rational_prec_round(x, 0, Floor);
}

#[test]
#[should_panic]
fn ln_abs_gamma_gaussian_rational_prec_round_ref_fail_1() {
    let x = GaussianRational::from_str("1/3-19i/7").unwrap();
    ComplexBigExponentFloat::ln_abs_gamma_gaussian_rational_prec_round_ref(&x, 0, Floor);
}

#[test]
#[should_panic]
fn ln_abs_gamma_gaussian_rational_prec_round_fail_2() {
    let x = GaussianRational::from_str("1/3-19i/7").unwrap();
    ComplexBigExponentFloat::ln_abs_gamma_gaussian_rational_prec_round(x, 5, Exact);
}

#[test]
#[should_panic]
fn ln_abs_gamma_gaussian_rational_prec_round_ref_fail_2() {
    let x = GaussianRational::from_str("1/3-19i/7").unwrap();
    ComplexBigExponentFloat::ln_abs_gamma_gaussian_rational_prec_round_ref(&x, 5, Exact);
}

#[test]
#[should_panic]
fn ln_abs_gamma_gaussian_rational_prec_fail_1() {
    let x = GaussianRational::from_str("1/3-19i/7").unwrap();
    ComplexBigExponentFloat::ln_abs_gamma_gaussian_rational_prec(x, 0);
}

#[test]
#[should_panic]
fn ln_abs_gamma_gaussian_rational_prec_ref_fail_1() {
    let x = GaussianRational::from_str("1/3-19i/7").unwrap();
    ComplexBigExponentFloat::ln_abs_gamma_gaussian_rational_prec_ref(&x, 0);
}

#[allow(clippy::needless_pass_by_value)]
fn ln_abs_gamma_gaussian_rational_prec_round_helper(
    (x, prec, rm): (GaussianRational, u64, RoundingMode),
) {
    let (y, o) =
        ComplexBigExponentFloat::ln_abs_gamma_gaussian_rational_prec_round_ref(&x, prec, rm);
    assert!(y.is_valid());
    let (y_alt, o_alt) =
        ComplexBigExponentFloat::ln_abs_gamma_gaussian_rational_prec_round(x.clone(), prec, rm);
    assert_eq!(
        ComparableBigExponentFloatRef(&y_alt),
        ComparableBigExponentFloatRef(&y)
    );
    assert_eq!(o_alt, o);
    // - the real part of the logarithm
    let (z, o_alt, _) = ComplexBigExponentFloat::ln_gamma_gaussian_rational_prec_round_ref(
        &x, prec, 1, rm, Nearest,
    );
    assert_eq!(
        ComparableBigExponentFloatRef(&z.real),
        ComparableBigExponentFloatRef(&y)
    );
    assert_eq!(o_alt, o);
    // - f(conj(x)) = f(x)
    let (y_alt, o_alt) = ComplexBigExponentFloat::ln_abs_gamma_gaussian_rational_prec_round(
        (&x).conjugate(),
        prec,
        rm,
    );
    assert_eq!(
        ComparableBigExponentFloatRef(&y_alt),
        ComparableBigExponentFloatRef(&y)
    );
    assert_eq!(o_alt, o);
    if let Ok(x) = ComplexBigExponentFloat::try_from(&x) {
        // - agrees with the function of a `ComplexBigExponentFloat`, if x can be converted to one
        let (y_alt, o_alt) = x.ln_abs_gamma_prec_round(prec, rm);
        assert_eq!(
            ComparableBigExponentFloatRef(&y_alt),
            ComparableBigExponentFloatRef(&y)
        );
        assert_eq!(o_alt, o);
    }
}

#[test]
fn ln_abs_gamma_gaussian_rational_prec_round_properties() {
    gaussian_rational_ln_abs_gamma_prec_and_rm_gen()
        .test_properties(ln_abs_gamma_gaussian_rational_prec_round_helper);
}

#[allow(clippy::needless_pass_by_value)]
fn ln_abs_gamma_gaussian_rational_prec_helper((x, prec): (GaussianRational, u64)) {
    let (y, o) = ComplexBigExponentFloat::ln_abs_gamma_gaussian_rational_prec_ref(&x, prec);
    assert!(y.is_valid());
    let (y_alt, o_alt) =
        ComplexBigExponentFloat::ln_abs_gamma_gaussian_rational_prec(x.clone(), prec);
    assert_eq!(
        ComparableBigExponentFloatRef(&y_alt),
        ComparableBigExponentFloatRef(&y)
    );
    assert_eq!(o_alt, o);
    let (y_alt, o_alt) =
        ComplexBigExponentFloat::ln_abs_gamma_gaussian_rational_prec_round_ref(&x, prec, Nearest);
    assert_eq!(
        ComparableBigExponentFloatRef(&y_alt),
        ComparableBigExponentFloatRef(&y)
    );
    assert_eq!(o_alt, o);
}

#[test]
fn ln_abs_gamma_gaussian_rational_prec_properties() {
    gaussian_rational_unsigned_pair_gen_var_1()
        .test_properties(ln_abs_gamma_gaussian_rational_prec_helper);
}
