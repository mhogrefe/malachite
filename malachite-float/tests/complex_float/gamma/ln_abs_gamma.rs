// Copyright © 2026 Mikhail Hogrefe
//
// This file is part of Malachite.
//
// Malachite is free software: you can redistribute it and/or modify it under the terms of the GNU
// Lesser General Public License (LGPL) as published by the Free Software Foundation; either version
// 3 of the License, or (at your option) any later version. See <https://www.gnu.org/licenses/>.

use core::str::FromStr;
use malachite_base::num::arithmetic::traits::Conjugate;
use malachite_base::num::conversion::traits::{FromStringBase, ToStringBase};
use malachite_base::num::logic::traits::SignificantBits;
use malachite_base::oracle_row;
use malachite_base::rounding_modes::RoundingMode::{self, *};
use malachite_float::test_util::generators::{
    complex_float_ln_abs_gamma_prec_and_rm_gen, complex_float_ln_abs_gamma_rm_gen,
    complex_float_unsigned_pair_gen_var_3,
};
use malachite_float::{ComparableFloatRef, ComplexFloat};
use std::cmp::Ordering::{self, *};
use std::cmp::max;

#[test]
fn test_ln_abs_gamma_prec_round() {
    let test = |s, prec: u64, rm, out: &str, o_out: Ordering| {
        let x = ComplexFloat::from_str(s).unwrap();
        for (y, o) in
            [x.clone().ln_abs_gamma_prec_round(prec, rm), x.ln_abs_gamma_prec_round_ref(prec, rm)]
        {
            assert!(y.is_valid());
            assert_eq!(ComparableFloatRef(&y).to_string(), out);
            assert_eq!(o, o_out);
        }
    };
    test("0.33333333-2.7182818i", 1, Floor, "-4.0#1", Less);
    test("0.33333333-2.7182818i", 1, Ceiling, "-2.0#1", Greater);
    test("0.33333333-2.7182818i", 1, Down, "-2.0#1", Greater);
    test("0.33333333-2.7182818i", 1, Up, "-4.0#1", Less);
    test("0.33333333-2.7182818i", 1, Nearest, "-4.0#1", Less);
    test("0.33333333-2.7182818i", 20, Floor, "-3.5167427#20", Less);
    test(
        "0.33333333-2.7182818i",
        20,
        Ceiling,
        "-3.5167389#20",
        Greater,
    );
    test("0.33333333-2.7182818i", 20, Down, "-3.5167389#20", Greater);
    test("0.33333333-2.7182818i", 20, Up, "-3.5167427#20", Less);
    test(
        "0.33333333-2.7182818i",
        20,
        Nearest,
        "-3.5167389#20",
        Greater,
    );
    test(
        "0.33333333-2.7182818i",
        100,
        Floor,
        "-3.5167393794200714985945184479356#100",
        Less,
    );
    test(
        "0.33333333-2.7182818i",
        100,
        Ceiling,
        "-3.5167393794200714985945184479325#100",
        Greater,
    );
    test(
        "0.33333333-2.7182818i",
        100,
        Down,
        "-3.5167393794200714985945184479325#100",
        Greater,
    );
    test(
        "0.33333333-2.7182818i",
        100,
        Up,
        "-3.5167393794200714985945184479356#100",
        Less,
    );
    test(
        "0.33333333-2.7182818i",
        100,
        Nearest,
        "-3.5167393794200714985945184479356#100",
        Less,
    );
    test("0.0", 10, Nearest, "Infinity", Equal);
    test("-0.0", 10, Nearest, "Infinity", Equal);
    test("1.0", 10, Nearest, "0.0", Equal);
    test("2.0", 10, Nearest, "0.0", Equal);
    test("-1.0", 10, Nearest, "Infinity", Equal);
    test("-2.5", 10, Nearest, "-0.056213#10", Greater);
    test("0.5", 10, Nearest, "0.57227#10", Less);
    test("3.0", 10, Nearest, "0.69336#10", Greater);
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
    test("1.0i", 10, Nearest, "-0.65137#10", Less);
    test("-1.0i", 10, Nearest, "-0.65137#10", Less);
    test("2.0+2.0i", 10, Nearest, "-1.0723#10", Less);
    test("-0.5-3.0i", 10, Nearest, "-4.9062#10", Less);
    test("1.0+1.0e-10i", 10, Nearest, "-8.2321e-21#10", Less);
    test("2.0+1.0e-10i", 10, Nearest, "-3.2260e-21#10", Greater);
    test("3.0-1.0e-10i", 10, Nearest, "0.69336#10", Greater);
    test("-3.0+1.0e-10i", 10, Nearest, "21.219#10", Less);
    test("-30.25+0.125i", 10, Nearest, "-74.125#10", Greater);
    test("200.0-100.0i", 10, Nearest, "834.00#10", Greater);
    test("4.0+30.0i", 10, Nearest, "-34.312#10", Less);
    test("2.0", 20, Exact, "0.0", Equal);
    test("-1.0", 20, Exact, "Infinity", Equal);
    test("NaN", 20, Exact, "NaN", Equal);
    test("2.0+Infinity*i", 20, Exact, "-Infinity", Equal);
}

#[test]
fn test_ln_abs_gamma_prec() {
    let test = |s, prec: u64, out: &str, o_out: Ordering| {
        let x = ComplexFloat::from_str(s).unwrap();
        for (y, o) in [x.clone().ln_abs_gamma_prec(prec), x.ln_abs_gamma_prec_ref(prec)] {
            assert!(y.is_valid());
            assert_eq!(ComparableFloatRef(&y).to_string(), out);
            assert_eq!(o, o_out);
        }
    };
    test("0.33333333-2.7182818i", 1, "-4.0#1", Less);
    test("0.33333333-2.7182818i", 10, "-3.5156#10", Greater);
    test(
        "0.33333333-2.7182818i",
        100,
        "-3.5167393794200714985945184479356#100",
        Less,
    );
    test("0.0", 10, "Infinity", Equal);
    test("-0.0", 10, "Infinity", Equal);
    test("1.0", 10, "0.0", Equal);
    test("2.0", 10, "0.0", Equal);
    test("-1.0", 10, "Infinity", Equal);
    test("-2.5", 10, "-0.056213#10", Greater);
    test("0.5", 10, "0.57227#10", Less);
    test("3.0", 10, "0.69336#10", Greater);
    test("NaN", 10, "NaN", Equal);
    test("Infinity", 10, "Infinity", Equal);
    test("-Infinity", 10, "Infinity", Equal);
    test("1.0+NaN*i", 10, "NaN", Equal);
}

#[test]
fn test_ln_abs_gamma_round() {
    let test = |s, rm, out: &str, o_out: Ordering| {
        let x = ComplexFloat::from_str(s).unwrap();
        for (y, o) in [x.clone().ln_abs_gamma_round(rm), x.ln_abs_gamma_round_ref(rm)] {
            assert!(y.is_valid());
            assert_eq!(ComparableFloatRef(&y).to_string(), out);
            assert_eq!(o, o_out);
        }
    };
    test("0.33333333-2.7182818i", Floor, "-3.516739398#27", Less);
    test("0.33333333-2.7182818i", Ceiling, "-3.516739368#27", Greater);
    test("0.33333333-2.7182818i", Down, "-3.516739368#27", Greater);
    test("0.33333333-2.7182818i", Up, "-3.516739398#27", Less);
    test("0.33333333-2.7182818i", Nearest, "-3.516739368#27", Greater);
    test("0.0", Nearest, "Infinity", Equal);
    test("-0.0", Nearest, "Infinity", Equal);
    test("1.0", Nearest, "0.0", Equal);
    test("2.0", Nearest, "0.0", Equal);
    test("-1.0", Nearest, "Infinity", Equal);
    test("-2.5", Nearest, "-0.055#3", Greater);
    test("0.5", Nearest, "0.50#1", Less);
    test("3.0", Nearest, "0.75#2", Greater);
    test("NaN", Nearest, "NaN", Equal);
    test("Infinity", Nearest, "Infinity", Equal);
    test("-Infinity", Nearest, "Infinity", Equal);
    test("1.0+NaN*i", Nearest, "NaN", Equal);
    test("Infinity+2.0i", Nearest, "Infinity", Equal);
    test("-Infinity-2.0i", Nearest, "-Infinity", Equal);
    test("2.0+Infinity*i", Nearest, "-Infinity", Equal);
    test("-2.0-Infinity*i", Nearest, "-Infinity", Equal);
    test("Infinity+Infinity*i", Nearest, "NaN", Equal);
    test("-Infinity-Infinity*i", Nearest, "NaN", Equal);
    test("Infinity+NaN*i", Nearest, "NaN", Equal);
    test("1.0i", Nearest, "-0.50#1", Greater);
    test("-1.0i", Nearest, "-0.50#1", Greater);
    test("2.0+2.0i", Nearest, "-1.0#1", Greater);
    test("-0.5-3.0i", Nearest, "-4.0#2", Greater);
    test("1.0+1.0e-10i", Nearest, "-8.259e-21#7", Less);
    test("2.0+1.0e-10i", Nearest, "-3.229e-21#7", Less);
    test("3.0-1.0e-10i", Nearest, "0.6953#7", Greater);
    test("-3.0+1.0e-10i", Nearest, "21.25#7", Greater);
    test("-30.25+0.125i", Nearest, "-74.00#7", Greater);
    test("200.0-100.0i", Nearest, "832.0#5", Less);
    test("4.0+30.0i", Nearest, "-36.0#4", Less);
}

#[test]
#[should_panic]
fn ln_abs_gamma_prec_round_fail_1() {
    let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.ln_abs_gamma_prec_round(0, Floor);
}

#[test]
#[should_panic]
fn ln_abs_gamma_prec_round_ref_fail_1() {
    let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.ln_abs_gamma_prec_round_ref(0, Floor);
}

#[test]
#[should_panic]
fn ln_abs_gamma_prec_round_fail_2() {
    let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.ln_abs_gamma_prec_round(5, Exact);
}

#[test]
#[should_panic]
fn ln_abs_gamma_prec_round_ref_fail_2() {
    let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.ln_abs_gamma_prec_round_ref(5, Exact);
}

#[test]
#[should_panic]
fn ln_abs_gamma_prec_fail_1() {
    let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.ln_abs_gamma_prec(0);
}

#[test]
#[should_panic]
fn ln_abs_gamma_prec_ref_fail_1() {
    let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.ln_abs_gamma_prec_ref(0);
}

#[test]
#[should_panic]
fn ln_abs_gamma_round_fail_1() {
    let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.ln_abs_gamma_round(Exact);
}

#[test]
#[should_panic]
fn ln_abs_gamma_round_ref_fail_1() {
    let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.ln_abs_gamma_round_ref(Exact);
}

#[allow(clippy::needless_pass_by_value)]
fn ln_abs_gamma_prec_round_helper((x, prec, rm): (ComplexFloat, u64, RoundingMode)) {
    let (y, o) = x.ln_abs_gamma_prec_round_ref(prec, rm);
    assert!(y.is_valid());
    let (y_alt, o_alt) = x.clone().ln_abs_gamma_prec_round(prec, rm);
    assert_eq!(ComparableFloatRef(&y_alt), ComparableFloatRef(&y));
    assert_eq!(o_alt, o);
    // - the real part of the logarithm
    let (z, o_alt, _) = x.ln_gamma_prec_round_ref(prec, 1, rm, Nearest);
    assert_eq!(ComparableFloatRef(&z.real), ComparableFloatRef(&y));
    assert_eq!(o_alt, o);
    // - f(conj(x)) = f(x)
    let (y_alt, o_alt) = (&x).conjugate().ln_abs_gamma_prec_round(prec, rm);
    assert_eq!(ComparableFloatRef(&y_alt), ComparableFloatRef(&y));
    assert_eq!(o_alt, o);
}

#[test]
fn ln_abs_gamma_prec_round_properties() {
    complex_float_ln_abs_gamma_prec_and_rm_gen().test_properties(ln_abs_gamma_prec_round_helper);
}

#[allow(clippy::needless_pass_by_value)]
fn ln_abs_gamma_prec_helper((x, prec): (ComplexFloat, u64)) {
    let (y, o) = x.ln_abs_gamma_prec_ref(prec);
    assert!(y.is_valid());
    let (y_alt, o_alt) = x.clone().ln_abs_gamma_prec(prec);
    assert_eq!(ComparableFloatRef(&y_alt), ComparableFloatRef(&y));
    assert_eq!(o_alt, o);
    let (y_alt, o_alt) = x.ln_abs_gamma_prec_round_ref(prec, Nearest);
    assert_eq!(ComparableFloatRef(&y_alt), ComparableFloatRef(&y));
    assert_eq!(o_alt, o);
}

#[test]
fn ln_abs_gamma_prec_properties() {
    complex_float_unsigned_pair_gen_var_3().test_properties(ln_abs_gamma_prec_helper);
}

#[allow(clippy::needless_pass_by_value)]
fn ln_abs_gamma_round_helper((x, rm): (ComplexFloat, RoundingMode)) {
    let (y, o) = x.ln_abs_gamma_round_ref(rm);
    assert!(y.is_valid());
    let (y_alt, o_alt) = x.clone().ln_abs_gamma_round(rm);
    assert_eq!(ComparableFloatRef(&y_alt), ComparableFloatRef(&y));
    assert_eq!(o_alt, o);
    let prec = max(x.real.significant_bits(), x.imaginary.significant_bits());
    let (y_alt, o_alt) = x.ln_abs_gamma_prec_round_ref(prec, rm);
    assert_eq!(ComparableFloatRef(&y_alt), ComparableFloatRef(&y));
    assert_eq!(o_alt, o);
}

#[test]
fn ln_abs_gamma_round_properties() {
    complex_float_ln_abs_gamma_rm_gen().test_properties(ln_abs_gamma_round_helper);
}

// Inputs whose parts are huge or tiny, or have very different sizes
#[test]
fn ln_abs_gamma_extreme() {
    let test = |s, rm, out: &str, o_out: Ordering| {
        let x = ComplexFloat::from_string_base(16, s).unwrap();
        let (y, o) = x.ln_abs_gamma_prec_round_ref(10, rm);
        // Azurite takes too long for some of the inputs that are very large.
        if !s.contains("E+") {
            oracle_row!(
                "azurite",
                "az_complex_float",
                "({:#x}).ln_abs_gamma_prec_round_ref(10, {rm}) = ({:#x}, {o:?})",
                malachite_float::ComparableComplexFloatRef(&x),
                ComparableFloatRef(&y)
            );
        }
        assert!(y.is_valid());
        assert_eq!(ComparableFloatRef(&y).to_string_base(16), out);
        assert_eq!(o, o_out);
    };
    test("1.0E-8000000", Floor, "1.520E+6", Less);
    test("1.0E-8000000", Up, "1.528E+6", Greater);
    test("1.0E-8000000", Nearest, "1.528E+6", Greater);
    test("-1.0E-8000000", Floor, "1.520E+6", Less);
    test("-1.0E-8000000", Up, "1.528E+6", Greater);
    test("-1.0E-8000000", Nearest, "1.528E+6", Greater);
    test("1.0E-8000000i", Floor, "1.520E+6", Less);
    test("1.0E-8000000i", Up, "1.528E+6", Greater);
    test("1.0E-8000000i", Nearest, "1.528E+6", Greater);
    test("1.0E-8000000+1.0E-8000000i", Floor, "1.520E+6", Less);
    test("1.0E-8000000+1.0E-8000000i", Up, "1.528E+6", Greater);
    test("1.0E-8000000+1.0E-8000000i", Nearest, "1.528E+6", Greater);
    test("-3.0E-8000000+1.0E-8000001i", Floor, "1.520E+6", Less);
    test("-3.0E-8000000+1.0E-8000001i", Up, "1.528E+6", Greater);
    test("-3.0E-8000000+1.0E-8000001i", Nearest, "1.528E+6", Greater);
    test("1.0E-8000001-7.0E-8000000i", Floor, "1.520E+6", Less);
    test("1.0E-8000001-7.0E-8000000i", Up, "1.528E+6", Greater);
    test("1.0E-8000001-7.0E-8000000i", Nearest, "1.528E+6", Greater);
    test("1.0+1.0E-8000000i", Floor, "-d.2cE-16000001", Less);
    test("1.0+1.0E-8000000i", Up, "-d.2cE-16000001", Less);
    test("1.0+1.0E-8000000i", Nearest, "-d.28E-16000001", Greater);
    test("2.0+1.0E-8000000i", Floor, "-5.2aE-16000001", Less);
    test("2.0+1.0E-8000000i", Up, "-5.2aE-16000001", Less);
    test("2.0+1.0E-8000000i", Nearest, "-5.28E-16000001", Greater);
    test("7.0-1.0E-8000000i", Floor, "6.94", Less);
    test("7.0-1.0E-8000000i", Up, "6.96", Greater);
    test("7.0-1.0E-8000000i", Nearest, "6.94", Less);
    test("-1.0+1.0E-8000000i", Floor, "1.520E+6", Less);
    test("-1.0+1.0E-8000000i", Up, "1.528E+6", Greater);
    test("-1.0+1.0E-8000000i", Nearest, "1.528E+6", Greater);
    test("-1.0+3.0E-8000000i", Floor, "1.520E+6", Less);
    test("-1.0+3.0E-8000000i", Up, "1.528E+6", Greater);
    test("-1.0+3.0E-8000000i", Nearest, "1.528E+6", Greater);
    test("-2.0-1.0E-8000000i", Floor, "1.520E+6", Less);
    test("-2.0-1.0E-8000000i", Up, "1.528E+6", Greater);
    test("-2.0-1.0E-8000000i", Nearest, "1.528E+6", Greater);
    test("-3.0+1.0E-8000000i", Floor, "1.520E+6", Less);
    test("-3.0+1.0E-8000000i", Up, "1.528E+6", Greater);
    test("-3.0+1.0E-8000000i", Nearest, "1.528E+6", Greater);
    test("0.8+1.0E-8000000i", Floor, "0.928", Less);
    test("0.8+1.0E-8000000i", Up, "0.92c", Greater);
    test("0.8+1.0E-8000000i", Nearest, "0.928", Less);
    test("-0.8+1.0E-8000000i", Floor, "1.438", Less);
    test("-0.8+1.0E-8000000i", Up, "1.440", Greater);
    test("-0.8+1.0E-8000000i", Nearest, "1.440", Greater);
    test("-7.8-1.0E-8000000i", Floor, "-8.68", Less);
    test("-7.8-1.0E-8000000i", Up, "-8.68", Less);
    test("-7.8-1.0E-8000000i", Nearest, "-8.68", Less);
    test("1.762d86356be3f-1.0E-8000000i", Floor, "-0.1f20", Less);
    test("1.762d86356be3f-1.0E-8000000i", Up, "-0.1f20", Less);
    test("1.762d86356be3f-1.0E-8000000i", Nearest, "-0.1f18", Greater);
    test("1.762d86356be4-1.0E-8000000i", Floor, "-0.1f20", Less);
    test("1.762d86356be4-1.0E-8000000i", Up, "-0.1f20", Less);
    test("1.762d86356be4-1.0E-8000000i", Nearest, "-0.1f18", Greater);
    test("1.0E-8000000+1.0i", Floor, "-0.a6c", Less);
    test("1.0E-8000000+1.0i", Up, "-0.a6c", Less);
    test("1.0E-8000000+1.0i", Nearest, "-0.a6c", Less);
    test("0.000004+0.000004i", Floor, "e.e4", Less);
    test("0.000004+0.000004i", Up, "e.e8", Greater);
    test("0.000004+0.000004i", Nearest, "e.e8", Greater);
    test("0.000004i", Floor, "f.3c", Less);
    test("0.000004i", Up, "f.40", Greater);
    test("0.000004i", Nearest, "f.40", Greater);
    test("1.0E-10+1.0i", Floor, "-0.a6c", Less);
    test("1.0E-10+1.0i", Up, "-0.a6c", Less);
    test("1.0E-10+1.0i", Nearest, "-0.a6c", Less);
    test("1.0E+268435000+1.0i", Floor, "2.c5E+268435007", Less);
    test("1.0E+268435000+1.0i", Up, "2.c6E+268435007", Greater);
    test("1.0E+268435000+1.0i", Nearest, "2.c6E+268435007", Greater);
    test(
        "1.0E+268435000+1.0E-268435000i",
        Floor,
        "2.c5E+268435007",
        Less,
    );
    test(
        "1.0E+268435000+1.0E-268435000i",
        Up,
        "2.c6E+268435007",
        Greater,
    );
    test(
        "1.0E+268435000+1.0E-268435000i",
        Nearest,
        "2.c6E+268435007",
        Greater,
    );
    test(
        "1.0E+268435000-1.0E-8000000i",
        Floor,
        "2.c5E+268435007",
        Less,
    );
    test(
        "1.0E+268435000-1.0E-8000000i",
        Up,
        "2.c6E+268435007",
        Greater,
    );
    test(
        "1.0E+268435000-1.0E-8000000i",
        Nearest,
        "2.c6E+268435007",
        Greater,
    );
    test("-1.0E+268435000+1.0i", Floor, "-2.c6E+268435007", Less);
    test("-1.0E+268435000+1.0i", Up, "-2.c6E+268435007", Less);
    test("-1.0E+268435000+1.0i", Nearest, "-2.c6E+268435007", Less);
    test(
        "-1.0E+268435000+1.0E-268435000i",
        Floor,
        "-2.c6E+268435007",
        Less,
    );
    test(
        "-1.0E+268435000+1.0E-268435000i",
        Up,
        "-2.c6E+268435007",
        Less,
    );
    test(
        "-1.0E+268435000+1.0E-268435000i",
        Nearest,
        "-2.c6E+268435007",
        Less,
    );
    test("1.0E+100+1.0E+90i", Floor, "1.140E+102", Less);
    test("1.0E+100+1.0E+90i", Up, "1.148E+102", Greater);
    test("1.0E+100+1.0E+90i", Nearest, "1.148E+102", Greater);
    test("-1.0E+100+3.0E+90i", Floor, "-1.148E+102", Less);
    test("-1.0E+100+3.0E+90i", Up, "-1.148E+102", Less);
    test("-1.0E+100+3.0E+90i", Nearest, "-1.148E+102", Less);
    test("1.0+1.0E+100i", Floor, "-1.928E+100", Less);
    test("1.0+1.0E+100i", Up, "-1.928E+100", Less);
    test("1.0+1.0E+100i", Nearest, "-1.920E+100", Greater);
    test("1.0E+100i", Floor, "-1.928E+100", Less);
    test("1.0E+100i", Up, "-1.928E+100", Less);
    test("1.0E+100i", Nearest, "-1.920E+100", Greater);
    test("a.0E+20+3.0i", Floor, "2.37E+22", Less);
    test("a.0E+20+3.0i", Up, "2.38E+22", Greater);
    test("a.0E+20+3.0i", Nearest, "2.38E+22", Greater);
    test("1.0E+7+1.0E+8i", Floor, "-2.f4E+7", Less);
    test("1.0E+7+1.0E+8i", Up, "-2.f4E+7", Less);
    test("1.0E+7+1.0E+8i", Nearest, "-2.f4E+7", Less);
    test(
        "1.762d86356be3f6e1a9c8865e0a4f06b1535f48637884c0e9f18+0.0i",
        Floor,
        "-0.1f20",
        Less,
    );
    test(
        "1.762d86356be3f6e1a9c8865e0a4f06b1535f48637884c0e9f18+0.0i",
        Up,
        "-0.1f20",
        Less,
    );
    test(
        "1.762d86356be3f6e1a9c8865e0a4f06b1535f48637884c0e9f18+0.0i",
        Nearest,
        "-0.1f18",
        Greater,
    );
    test(
        "-0.810b9582f71300966b82202dffae0af5021a42a72a15e76f0c8+0.0i",
        Floor,
        "1.438",
        Less,
    );
    test(
        "-0.810b9582f71300966b82202dffae0af5021a42a72a15e76f0c8+0.0i",
        Up,
        "1.440",
        Greater,
    );
    test(
        "-0.810b9582f71300966b82202dffae0af5021a42a72a15e76f0c8+0.0i",
        Nearest,
        "1.440",
        Greater,
    );
    test(
        "-1.92d0cbc289d4a12262d144a30e3ebeec2e41697ab4d99b825e2+0.0i",
        Floor,
        "0.d54",
        Less,
    );
    test(
        "-1.92d0cbc289d4a12262d144a30e3ebeec2e41697ab4d99b825e2+0.0i",
        Up,
        "0.d58",
        Greater,
    );
    test(
        "-1.92d0cbc289d4a12262d144a30e3ebeec2e41697ab4d99b825e2+0.0i",
        Nearest,
        "0.d58",
        Greater,
    );
    test("-28.4+0.0i", Floor, "-6d.e", Less);
    test("-28.4+0.0i", Up, "-6d.e", Less);
    test("-28.4+0.0i", Nearest, "-6d.c", Greater);
    test("30.8+0.0i", Floor, "8a.8", Less);
    test("30.8+0.0i", Up, "8a.c", Greater);
    test("30.8+0.0i", Nearest, "8a.c", Greater);
    test(
        "1.762d86356be3f6e1a9c8865e0a4f06b1535f48637884c0e9f18-0.0i",
        Floor,
        "-0.1f20",
        Less,
    );
    test(
        "1.762d86356be3f6e1a9c8865e0a4f06b1535f48637884c0e9f18-0.0i",
        Up,
        "-0.1f20",
        Less,
    );
    test(
        "1.762d86356be3f6e1a9c8865e0a4f06b1535f48637884c0e9f18-0.0i",
        Nearest,
        "-0.1f18",
        Greater,
    );
    test(
        "-0.810b9582f71300966b82202dffae0af5021a42a72a15e76f0c8-0.0i",
        Floor,
        "1.438",
        Less,
    );
    test(
        "-0.810b9582f71300966b82202dffae0af5021a42a72a15e76f0c8-0.0i",
        Up,
        "1.440",
        Greater,
    );
    test(
        "-0.810b9582f71300966b82202dffae0af5021a42a72a15e76f0c8-0.0i",
        Nearest,
        "1.440",
        Greater,
    );
    test(
        "-1.92d0cbc289d4a12262d144a30e3ebeec2e41697ab4d99b825e2-0.0i",
        Floor,
        "0.d54",
        Less,
    );
    test(
        "-1.92d0cbc289d4a12262d144a30e3ebeec2e41697ab4d99b825e2-0.0i",
        Up,
        "0.d58",
        Greater,
    );
    test(
        "-1.92d0cbc289d4a12262d144a30e3ebeec2e41697ab4d99b825e2-0.0i",
        Nearest,
        "0.d58",
        Greater,
    );
    test("-28.4-0.0i", Floor, "-6d.e", Less);
    test("-28.4-0.0i", Up, "-6d.e", Less);
    test("-28.4-0.0i", Nearest, "-6d.c", Greater);
    test("30.8-0.0i", Floor, "8a.8", Less);
    test("30.8-0.0i", Up, "8a.c", Greater);
    test("30.8-0.0i", Nearest, "8a.c", Greater);
    test("4.0E+17+8.478199b5d909d0cE+18i", Floor, "35e.0", Less);
    test("4.0E+17+8.478199b5d909d0cE+18i", Up, "35f.0", Greater);
    test("4.0E+17+8.478199b5d909d0cE+18i", Nearest, "35f.0", Greater);
    test("-4.0E+17+8.478199b5d909d0cE+18i", Floor, "-1.a08E+19", Less);
    test("-4.0E+17+8.478199b5d909d0cE+18i", Up, "-1.a08E+19", Less);
    test(
        "-4.0E+17+8.478199b5d909d0cE+18i",
        Nearest,
        "-1.a00E+19",
        Greater,
    );
    test("1.0E-4000000+1.0E-8000000i", Floor, "a.90E+5", Less);
    test("1.0E-4000000+1.0E-8000000i", Up, "a.94E+5", Greater);
    test("1.0E-4000000+1.0E-8000000i", Nearest, "a.94E+5", Greater);
    test("1.0E-4000000+7.0E-8000003i", Floor, "a.90E+5", Less);
    test("1.0E-4000000+7.0E-8000003i", Up, "a.94E+5", Greater);
    test("1.0E-4000000+7.0E-8000003i", Nearest, "a.94E+5", Greater);
    test("3.0E-1+1.0E-8000000i", Floor, "1.978", Less);
    test("3.0E-1+1.0E-8000000i", Up, "1.980", Greater);
    test("3.0E-1+1.0E-8000000i", Nearest, "1.978", Less);
    test("1.0E-4000000+1.0E-6000000i", Floor, "a.90E+5", Less);
    test("1.0E-4000000+1.0E-6000000i", Up, "a.94E+5", Greater);
    test("1.0E-4000000+1.0E-6000000i", Nearest, "a.94E+5", Greater);
    test("1.0E-10+1.0E-20i", Floor, "1b.b8", Less);
    test("1.0E-10+1.0E-20i", Up, "1b.c0", Greater);
    test("1.0E-10+1.0E-20i", Nearest, "1b.b8", Less);
    test("1.0E-10+1.0E-18i", Floor, "1b.b8", Less);
    test("1.0E-10+1.0E-18i", Up, "1b.c0", Greater);
    test("1.0E-10+1.0E-18i", Nearest, "1b.b8", Less);
    test("3.0-1.0E-8000000i", Floor, "0.b14", Less);
    test("3.0-1.0E-8000000i", Up, "0.b18", Greater);
    test("3.0-1.0E-8000000i", Nearest, "0.b18", Greater);
    test("4.0+1.0E-8000000i", Floor, "1.ca8", Less);
    test("4.0+1.0E-8000000i", Up, "1.cb0", Greater);
    test("4.0+1.0E-8000000i", Nearest, "1.ca8", Less);
    test("-6.0+1.0E-8000000i", Floor, "1.520E+6", Less);
    test("-6.0+1.0E-8000000i", Up, "1.528E+6", Greater);
    test("-6.0+1.0E-8000000i", Nearest, "1.528E+6", Greater);
    test("-5.0+3.0E-8000000i", Floor, "1.520E+6", Less);
    test("-5.0+3.0E-8000000i", Up, "1.528E+6", Greater);
    test("-5.0+3.0E-8000000i", Nearest, "1.528E+6", Greater);
    test("-20.0+1.0E-8000000i", Floor, "1.520E+6", Less);
    test("-20.0+1.0E-8000000i", Up, "1.528E+6", Greater);
    test("-20.0+1.0E-8000000i", Nearest, "1.528E+6", Greater);
    test("1.0E-4000000+1.0E-5000000i", Floor, "a.90E+5", Less);
    test("1.0E-4000000+1.0E-5000000i", Up, "a.94E+5", Greater);
    test("1.0E-4000000+1.0E-5000000i", Nearest, "a.94E+5", Greater);
}
