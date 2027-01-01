// Copyright © 2027 Mikhail Hogrefe
//
// This file is part of Malachite.
//
// Malachite is free software: you can redistribute it and/or modify it under the terms of the GNU
// Lesser General Public License (LGPL) as published by the Free Software Foundation; either version
// 3 of the License, or (at your option) any later version. See <https://www.gnu.org/licenses/>.

use core::str::FromStr;
use malachite_base::num::arithmetic::traits::Conjugate;
use malachite_base::num::conversion::traits::{FromStringBase, ToStringBase};
use malachite_base::oracle_row;
use malachite_base::rounding_modes::RoundingMode::{self, *};
use malachite_float::ComplexBigExponentFloat;
use malachite_float::big_exponent_float::ComparableBigExponentFloatRef;
use malachite_float::test_util::generators::{
    complex_big_exponent_float_ln_abs_gamma_prec_and_rm_gen,
    complex_big_exponent_float_unsigned_pair_gen_var_4,
};
use std::cmp::Ordering::{self, *};

#[test]
fn test_ln_abs_gamma_prec_round() {
    let test = |s, prec: u64, rm, out: &str, o_out: Ordering| {
        let x = ComplexBigExponentFloat::from_str(s).unwrap();
        for (y, o) in
            [x.clone().ln_abs_gamma_prec_round(prec, rm), x.ln_abs_gamma_prec_round_ref(prec, rm)]
        {
            assert!(y.is_valid());
            assert_eq!(ComparableBigExponentFloatRef(&y).to_string(), out);
            assert_eq!(o, o_out);
        }
    };
    test("0.33333333-2.7182818i", 1, Floor, "-4.0", Less);
    test("0.33333333-2.7182818i", 1, Ceiling, "-2.0", Greater);
    test("0.33333333-2.7182818i", 1, Down, "-2.0", Greater);
    test("0.33333333-2.7182818i", 1, Up, "-4.0", Less);
    test("0.33333333-2.7182818i", 1, Nearest, "-4.0", Less);
    test("0.33333333-2.7182818i", 20, Floor, "-3.5167427", Less);
    test("0.33333333-2.7182818i", 20, Ceiling, "-3.516739", Greater);
    test("0.33333333-2.7182818i", 20, Down, "-3.516739", Greater);
    test("0.33333333-2.7182818i", 20, Up, "-3.5167427", Less);
    test("0.33333333-2.7182818i", 20, Nearest, "-3.516739", Greater);
    test(
        "0.33333333-2.7182818i",
        100,
        Floor,
        "-3.516739379420071498594518447936",
        Less,
    );
    test(
        "0.33333333-2.7182818i",
        100,
        Ceiling,
        "-3.5167393794200714985945184479325",
        Greater,
    );
    test(
        "0.33333333-2.7182818i",
        100,
        Down,
        "-3.5167393794200714985945184479325",
        Greater,
    );
    test(
        "0.33333333-2.7182818i",
        100,
        Up,
        "-3.516739379420071498594518447936",
        Less,
    );
    test(
        "0.33333333-2.7182818i",
        100,
        Nearest,
        "-3.516739379420071498594518447936",
        Less,
    );
    test("0.0", 10, Nearest, "Infinity", Equal);
    test("-0.0", 10, Nearest, "Infinity", Equal);
    test("1.0", 10, Nearest, "0.0", Equal);
    test("2.0", 10, Nearest, "0.0", Equal);
    test("-1.0", 10, Nearest, "Infinity", Equal);
    test("-2.5", 10, Nearest, "-0.056213", Greater);
    test("0.5", 10, Nearest, "0.5723", Less);
    test("3.0", 10, Nearest, "0.6934", Greater);
    test("NaN", 10, Nearest, "NaN", Equal);
    test("Infinity", 10, Nearest, "Infinity", Equal);
    test("-Infinity", 10, Nearest, "Infinity", Equal);
    test("1.0+NaN*i", 10, Nearest, "NaN", Equal);
    test("Infinity+2.0i", 10, Nearest, "Infinity", Equal);
    test("-Infinity-2.0i", 10, Nearest, "-Infinity", Equal);
    test("2.0+Infinity*i", 10, Nearest, "-Infinity", Equal);
    test("-2.0-Infinity*i", 10, Nearest, "-Infinity", Equal);
    test("Infinity+Infinity*i", 10, Nearest, "NaN", Equal);
    test("-Infinity-Infinity*i", 10, Nearest, "NaN", Equal);
    test("Infinity+NaN*i", 10, Nearest, "NaN", Equal);
    test("1.0i", 10, Nearest, "-0.65137", Less);
    test("-1.0i", 10, Nearest, "-0.65137", Less);
    test("2.0+2.0i", 10, Nearest, "-1.0723", Less);
    test("-0.5-3.0i", 10, Nearest, "-4.906", Less);
    test("1.0+1.0e-10i", 10, Nearest, "-8.232e-21", Less);
    test("2.0+1.0e-10i", 10, Nearest, "-3.2260e-21", Greater);
    test("3.0-1.0e-10i", 10, Nearest, "0.6934", Greater);
    test("-3.0+1.0e-10i", 10, Nearest, "21.219", Less);
    test("-30.25+0.125i", 10, Nearest, "-74.125", Greater);
    test("200.0-100.0i", 10, Nearest, "834.0", Greater);
    test("4.0+30.0i", 10, Nearest, "-34.312", Less);
    test("2.0", 20, Exact, "0.0", Equal);
    test("-1.0", 20, Exact, "Infinity", Equal);
    test("NaN", 20, Exact, "NaN", Equal);
    test("2.0+Infinity*i", 20, Exact, "-Infinity", Equal);
}

#[test]
fn test_ln_abs_gamma_prec() {
    let test = |s, prec: u64, out: &str, o_out: Ordering| {
        let x = ComplexBigExponentFloat::from_str(s).unwrap();
        for (y, o) in [x.clone().ln_abs_gamma_prec(prec), x.ln_abs_gamma_prec_ref(prec)] {
            assert!(y.is_valid());
            assert_eq!(ComparableBigExponentFloatRef(&y).to_string(), out);
            assert_eq!(o, o_out);
        }
    };
    test("0.33333333-2.7182818i", 1, "-4.0", Less);
    test("0.33333333-2.7182818i", 10, "-3.516", Greater);
    test(
        "0.33333333-2.7182818i",
        100,
        "-3.516739379420071498594518447936",
        Less,
    );
    test("0.0", 10, "Infinity", Equal);
    test("-0.0", 10, "Infinity", Equal);
    test("1.0", 10, "0.0", Equal);
    test("2.0", 10, "0.0", Equal);
    test("-1.0", 10, "Infinity", Equal);
    test("-2.5", 10, "-0.056213", Greater);
    test("0.5", 10, "0.5723", Less);
    test("3.0", 10, "0.6934", Greater);
    test("NaN", 10, "NaN", Equal);
    test("Infinity", 10, "Infinity", Equal);
    test("-Infinity", 10, "Infinity", Equal);
    test("1.0+NaN*i", 10, "NaN", Equal);
}

#[test]
#[should_panic]
fn ln_abs_gamma_prec_round_fail_1() {
    let x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.ln_abs_gamma_prec_round(0, Floor);
}

#[test]
#[should_panic]
fn ln_abs_gamma_prec_round_ref_fail_1() {
    let x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.ln_abs_gamma_prec_round_ref(0, Floor);
}

#[test]
#[should_panic]
fn ln_abs_gamma_prec_round_fail_2() {
    let x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.ln_abs_gamma_prec_round(5, Exact);
}

#[test]
#[should_panic]
fn ln_abs_gamma_prec_round_ref_fail_2() {
    let x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.ln_abs_gamma_prec_round_ref(5, Exact);
}

#[test]
#[should_panic]
fn ln_abs_gamma_prec_fail_1() {
    let x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.ln_abs_gamma_prec(0);
}

#[test]
#[should_panic]
fn ln_abs_gamma_prec_ref_fail_1() {
    let x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.ln_abs_gamma_prec_ref(0);
}

#[allow(clippy::needless_pass_by_value)]
fn ln_abs_gamma_prec_round_helper((x, prec, rm): (ComplexBigExponentFloat, u64, RoundingMode)) {
    let (y, o) = x.ln_abs_gamma_prec_round_ref(prec, rm);
    assert!(y.is_valid());
    let (y_alt, o_alt) = x.clone().ln_abs_gamma_prec_round(prec, rm);
    assert_eq!(
        ComparableBigExponentFloatRef(&y_alt),
        ComparableBigExponentFloatRef(&y)
    );
    assert_eq!(o_alt, o);
    // - the real part of the logarithm
    let (z, o_alt, _) = x.ln_gamma_prec_round_ref(prec, 1, rm, Nearest);
    assert_eq!(
        ComparableBigExponentFloatRef(&z.real),
        ComparableBigExponentFloatRef(&y)
    );
    assert_eq!(o_alt, o);
    // - f(conj(x)) = f(x)
    let (y_alt, o_alt) = (&x).conjugate().ln_abs_gamma_prec_round(prec, rm);
    assert_eq!(
        ComparableBigExponentFloatRef(&y_alt),
        ComparableBigExponentFloatRef(&y)
    );
    assert_eq!(o_alt, o);
}

#[test]
fn ln_abs_gamma_prec_round_properties() {
    complex_big_exponent_float_ln_abs_gamma_prec_and_rm_gen()
        .test_properties(ln_abs_gamma_prec_round_helper);
}

#[allow(clippy::needless_pass_by_value)]
fn ln_abs_gamma_prec_helper((x, prec): (ComplexBigExponentFloat, u64)) {
    let (y, o) = x.ln_abs_gamma_prec_ref(prec);
    assert!(y.is_valid());
    let (y_alt, o_alt) = x.clone().ln_abs_gamma_prec(prec);
    assert_eq!(
        ComparableBigExponentFloatRef(&y_alt),
        ComparableBigExponentFloatRef(&y)
    );
    assert_eq!(o_alt, o);
    let (y_alt, o_alt) = x.ln_abs_gamma_prec_round_ref(prec, Nearest);
    assert_eq!(
        ComparableBigExponentFloatRef(&y_alt),
        ComparableBigExponentFloatRef(&y)
    );
    assert_eq!(o_alt, o);
}

#[test]
fn ln_abs_gamma_prec_properties() {
    complex_big_exponent_float_unsigned_pair_gen_var_4().test_properties(ln_abs_gamma_prec_helper);
}

// Inputs whose parts are huge or tiny, or have very different sizes
#[test]
fn ln_abs_gamma_extreme() {
    let test = |s, rm, out: &str, o_out: Ordering| {
        let x = ComplexBigExponentFloat::from_string_base(16, s).unwrap();
        let (y, o) = x.ln_abs_gamma_prec_round_ref(10, rm);
        // Azurite takes too long for some of the inputs that are very large.
        if !s.contains("E+") {
            oracle_row!(
                "azurite",
                "az_complex_big_exponent_float",
                "({:#x}).ln_abs_gamma_prec_round_ref(10, {rm}) = ({y:#x}, {o:?})",
                x
            );
        }
        assert!(y.is_valid());
        assert_eq!(ComparableBigExponentFloatRef(&y).to_string_base(16), out);
        assert_eq!(o, o_out);
    };
    test("1.0E-10000000000000000000000", Floor, "5.deE+18", Less);
    test("1.0E-10000000000000000000000", Up, "5.eE+18", Greater);
    test("1.0E-10000000000000000000000", Nearest, "5.eE+18", Greater);
    test("-1.0E-10000000000000000000000", Floor, "5.deE+18", Less);
    test("-1.0E-10000000000000000000000", Up, "5.eE+18", Greater);
    test("-1.0E-10000000000000000000000", Nearest, "5.eE+18", Greater);
    test("1.0E-10000000000000000000000i", Floor, "5.deE+18", Less);
    test("1.0E-10000000000000000000000i", Up, "5.eE+18", Greater);
    test("1.0E-10000000000000000000000i", Nearest, "5.eE+18", Greater);
    test(
        "1.0E-10000000000000000000000+1.0E-10000000000000000000000i",
        Floor,
        "5.deE+18",
        Less,
    );
    test(
        "1.0E-10000000000000000000000+1.0E-10000000000000000000000i",
        Up,
        "5.eE+18",
        Greater,
    );
    test(
        "1.0E-10000000000000000000000+1.0E-10000000000000000000000i",
        Nearest,
        "5.eE+18",
        Greater,
    );
    test(
        "-3.0E-10000000000000000000000+1.0E-10000000000000000000001i",
        Floor,
        "5.deE+18",
        Less,
    );
    test(
        "-3.0E-10000000000000000000000+1.0E-10000000000000000000001i",
        Up,
        "5.eE+18",
        Greater,
    );
    test(
        "-3.0E-10000000000000000000000+1.0E-10000000000000000000001i",
        Nearest,
        "5.eE+18",
        Greater,
    );
    test(
        "1.0E-10000000000000000000001-7.0E-10000000000000000000000i",
        Floor,
        "5.deE+18",
        Less,
    );
    test(
        "1.0E-10000000000000000000001-7.0E-10000000000000000000000i",
        Up,
        "5.eE+18",
        Greater,
    );
    test(
        "1.0E-10000000000000000000001-7.0E-10000000000000000000000i",
        Nearest,
        "5.eE+18",
        Greater,
    );
    test(
        "1.0+1.0E-10000000000000000000000i",
        Floor,
        "-d.2cE-20000000000000000000001",
        Less,
    );
    test(
        "1.0+1.0E-10000000000000000000000i",
        Up,
        "-d.2cE-20000000000000000000001",
        Less,
    );
    test(
        "1.0+1.0E-10000000000000000000000i",
        Nearest,
        "-d.28E-20000000000000000000001",
        Greater,
    );
    test(
        "2.0+1.0E-10000000000000000000000i",
        Floor,
        "-5.2aE-20000000000000000000001",
        Less,
    );
    test(
        "2.0+1.0E-10000000000000000000000i",
        Up,
        "-5.2aE-20000000000000000000001",
        Less,
    );
    test(
        "2.0+1.0E-10000000000000000000000i",
        Nearest,
        "-5.28E-20000000000000000000001",
        Greater,
    );
    test("7.0-1.0E-10000000000000000000000i", Floor, "6.94", Less);
    test("7.0-1.0E-10000000000000000000000i", Up, "6.96", Greater);
    test("7.0-1.0E-10000000000000000000000i", Nearest, "6.94", Less);
    test(
        "-1.0+1.0E-10000000000000000000000i",
        Floor,
        "5.deE+18",
        Less,
    );
    test("-1.0+1.0E-10000000000000000000000i", Up, "5.eE+18", Greater);
    test(
        "-1.0+1.0E-10000000000000000000000i",
        Nearest,
        "5.eE+18",
        Greater,
    );
    test(
        "-1.0+3.0E-10000000000000000000000i",
        Floor,
        "5.deE+18",
        Less,
    );
    test("-1.0+3.0E-10000000000000000000000i", Up, "5.eE+18", Greater);
    test(
        "-1.0+3.0E-10000000000000000000000i",
        Nearest,
        "5.eE+18",
        Greater,
    );
    test(
        "-2.0-1.0E-10000000000000000000000i",
        Floor,
        "5.deE+18",
        Less,
    );
    test("-2.0-1.0E-10000000000000000000000i", Up, "5.eE+18", Greater);
    test(
        "-2.0-1.0E-10000000000000000000000i",
        Nearest,
        "5.eE+18",
        Greater,
    );
    test(
        "-3.0+1.0E-10000000000000000000000i",
        Floor,
        "5.deE+18",
        Less,
    );
    test("-3.0+1.0E-10000000000000000000000i", Up, "5.eE+18", Greater);
    test(
        "-3.0+1.0E-10000000000000000000000i",
        Nearest,
        "5.eE+18",
        Greater,
    );
    test("0.8+1.0E-10000000000000000000000i", Floor, "0.928", Less);
    test("0.8+1.0E-10000000000000000000000i", Up, "0.92c", Greater);
    test("0.8+1.0E-10000000000000000000000i", Nearest, "0.928", Less);
    test("-0.8+1.0E-10000000000000000000000i", Floor, "1.438", Less);
    test("-0.8+1.0E-10000000000000000000000i", Up, "1.44", Greater);
    test(
        "-0.8+1.0E-10000000000000000000000i",
        Nearest,
        "1.44",
        Greater,
    );
    test("-7.8-1.0E-10000000000000000000000i", Floor, "-8.68", Less);
    test("-7.8-1.0E-10000000000000000000000i", Up, "-8.68", Less);
    test("-7.8-1.0E-10000000000000000000000i", Nearest, "-8.68", Less);
    test(
        "1.762d86356be3f-1.0E-10000000000000000000000i",
        Floor,
        "-0.1f2",
        Less,
    );
    test(
        "1.762d86356be3f-1.0E-10000000000000000000000i",
        Up,
        "-0.1f2",
        Less,
    );
    test(
        "1.762d86356be3f-1.0E-10000000000000000000000i",
        Nearest,
        "-0.1f18",
        Greater,
    );
    test(
        "1.762d86356be4-1.0E-10000000000000000000000i",
        Floor,
        "-0.1f2",
        Less,
    );
    test(
        "1.762d86356be4-1.0E-10000000000000000000000i",
        Up,
        "-0.1f2",
        Less,
    );
    test(
        "1.762d86356be4-1.0E-10000000000000000000000i",
        Nearest,
        "-0.1f18",
        Greater,
    );
    test("1.0E-10000000000000000000000+1.0i", Floor, "-0.a6c", Less);
    test("1.0E-10000000000000000000000+1.0i", Up, "-0.a6c", Less);
    test("1.0E-10000000000000000000000+1.0i", Nearest, "-0.a6c", Less);
    test("0.000004+0.000004i", Floor, "e.e4", Less);
    test("0.000004+0.000004i", Up, "e.e8", Greater);
    test("0.000004+0.000004i", Nearest, "e.e8", Greater);
    test("0.000004i", Floor, "f.3c", Less);
    test("0.000004i", Up, "f.4", Greater);
    test("0.000004i", Nearest, "f.4", Greater);
    test("1.0E-10+1.0i", Floor, "-0.a6c", Less);
    test("1.0E-10+1.0i", Up, "-0.a6c", Less);
    test("1.0E-10+1.0i", Nearest, "-0.a6c", Less);
    test(
        "1.0E+20+1.0E-10000000000000000000000i",
        Floor,
        "3.67E+21",
        Less,
    );
    test(
        "1.0E+20+1.0E-10000000000000000000000i",
        Up,
        "3.68E+21",
        Greater,
    );
    test(
        "1.0E+20+1.0E-10000000000000000000000i",
        Nearest,
        "3.67E+21",
        Less,
    );
    test("1.0E+20+1.0E+16i", Floor, "3.67E+21", Less);
    test("1.0E+20+1.0E+16i", Up, "3.68E+21", Greater);
    test("1.0E+20+1.0E+16i", Nearest, "3.67E+21", Less);
    test("-1.0E+20+3.0E+16i", Floor, "-3.68E+21", Less);
    test("-1.0E+20+3.0E+16i", Up, "-3.68E+21", Less);
    test("-1.0E+20+3.0E+16i", Nearest, "-3.67E+21", Greater);
    test("1.0+1.0E+20i", Floor, "-1.928E+20", Less);
    test("1.0+1.0E+20i", Up, "-1.928E+20", Less);
    test("1.0+1.0E+20i", Nearest, "-1.92E+20", Greater);
    test("a.0E+20+3.0i", Floor, "2.37E+22", Less);
    test("a.0E+20+3.0i", Up, "2.38E+22", Greater);
    test("a.0E+20+3.0i", Nearest, "2.38E+22", Greater);
    test("1.0E+7+1.0E+8i", Floor, "-2.f4E+7", Less);
    test("1.0E+7+1.0E+8i", Up, "-2.f4E+7", Less);
    test("1.0E+7+1.0E+8i", Nearest, "-2.f4E+7", Less);
    test(
        "1.0E-5000000000000000000000+1.0E-10000000000000000000000i",
        Floor,
        "2.efE+18",
        Less,
    );
    test(
        "1.0E-5000000000000000000000+1.0E-10000000000000000000000i",
        Up,
        "2.fE+18",
        Greater,
    );
    test(
        "1.0E-5000000000000000000000+1.0E-10000000000000000000000i",
        Nearest,
        "2.fE+18",
        Greater,
    );
    test(
        "1.0E-5000000000000000000000-7.0E-10000000000000000000003i",
        Floor,
        "2.efE+18",
        Less,
    );
    test(
        "1.0E-5000000000000000000000-7.0E-10000000000000000000003i",
        Up,
        "2.fE+18",
        Greater,
    );
    test(
        "1.0E-5000000000000000000000-7.0E-10000000000000000000003i",
        Nearest,
        "2.fE+18",
        Greater,
    );
    test(
        "1.0E-5000000000000000000000+1.0E-7500000000000000000000i",
        Floor,
        "2.efE+18",
        Less,
    );
    test(
        "1.0E-5000000000000000000000+1.0E-7500000000000000000000i",
        Up,
        "2.fE+18",
        Greater,
    );
    test(
        "1.0E-5000000000000000000000+1.0E-7500000000000000000000i",
        Nearest,
        "2.fE+18",
        Greater,
    );
    test("1.0E-10+1.0E-20i", Floor, "1b.b8", Less);
    test("1.0E-10+1.0E-20i", Up, "1b.c", Greater);
    test("1.0E-10+1.0E-20i", Nearest, "1b.b8", Less);
    test("1.0E-10+1.0E-18i", Floor, "1b.b8", Less);
    test("1.0E-10+1.0E-18i", Up, "1b.c", Greater);
    test("1.0E-10+1.0E-18i", Nearest, "1b.b8", Less);
    test("3.0-1.0E-10000000000000000000000i", Floor, "0.b14", Less);
    test("3.0-1.0E-10000000000000000000000i", Up, "0.b18", Greater);
    test(
        "3.0-1.0E-10000000000000000000000i",
        Nearest,
        "0.b18",
        Greater,
    );
    test("4.0+1.0E-10000000000000000000000i", Floor, "1.ca8", Less);
    test("4.0+1.0E-10000000000000000000000i", Up, "1.cb", Greater);
    test("4.0+1.0E-10000000000000000000000i", Nearest, "1.ca8", Less);
    test(
        "-6.0+1.0E-10000000000000000000000i",
        Floor,
        "5.deE+18",
        Less,
    );
    test("-6.0+1.0E-10000000000000000000000i", Up, "5.eE+18", Greater);
    test(
        "-6.0+1.0E-10000000000000000000000i",
        Nearest,
        "5.eE+18",
        Greater,
    );
    test(
        "-5.0+3.0E-10000000000000000000000i",
        Floor,
        "5.deE+18",
        Less,
    );
    test("-5.0+3.0E-10000000000000000000000i", Up, "5.eE+18", Greater);
    test(
        "-5.0+3.0E-10000000000000000000000i",
        Nearest,
        "5.eE+18",
        Greater,
    );
    test(
        "1.0E-5000000000000000000000+1.0E-6000000000000000000000i",
        Floor,
        "2.efE+18",
        Less,
    );
    test(
        "1.0E-5000000000000000000000+1.0E-6000000000000000000000i",
        Up,
        "2.fE+18",
        Greater,
    );
    test(
        "1.0E-5000000000000000000000+1.0E-6000000000000000000000i",
        Nearest,
        "2.fE+18",
        Greater,
    );
}
