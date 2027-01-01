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
use malachite_float::big_exponent_float::ComparableBigExponentFloatRef;
use malachite_float::test_util::generators::{
    complex_big_exponent_float_unsigned_pair_gen_var_3,
    complex_big_exponent_float_unsigned_rounding_mode_triple_gen_var_3,
    complex_big_exponent_float_unsigned_rounding_mode_triple_gen_var_4,
    complex_big_exponent_float_unsigned_unsigned_rounding_mode_quadruple_gen_var_1,
    complex_big_exponent_float_unsigned_unsigned_triple_gen_var_1,
    complex_float_unsigned_rounding_mode_triple_gen_var_3,
    complex_float_unsigned_rounding_mode_triple_gen_var_4,
    complex_float_unsigned_unsigned_rounding_mode_quadruple_gen_var_1,
};
use malachite_float::{BigExponentFloat, ComplexBigExponentFloat};
use std::cmp::Ordering::{self, *};

#[test]
fn test_arg_prec_round() {
    let test = |s, prec: u64, rm, out: &str, o_out: Ordering| {
        let x = ComplexBigExponentFloat::from_str(s).unwrap();
        for (y, o) in [x.clone().arg_prec_round(prec, rm), x.arg_prec_round_ref(prec, rm)] {
            assert!(y.is_valid());
            assert_eq!(y.to_string(), out);
            assert_eq!(o, o_out);
        }
    };
    test("0.33333333-2.7182818i", 1, Floor, "-2.0", Less);
    test("0.33333333-2.7182818i", 1, Ceiling, "-1.0", Greater);
    test("0.33333333-2.7182818i", 1, Down, "-1.0", Greater);
    test("0.33333333-2.7182818i", 1, Up, "-2.0", Less);
    test("0.33333333-2.7182818i", 1, Nearest, "-1.0", Greater);
    test("0.33333333-2.7182818i", 20, Floor, "-1.448780", Less);
    test("0.33333333-2.7182818i", 20, Ceiling, "-1.4487782", Greater);
    test("0.33333333-2.7182818i", 20, Down, "-1.4487782", Greater);
    test("0.33333333-2.7182818i", 20, Up, "-1.448780", Less);
    test("0.33333333-2.7182818i", 20, Nearest, "-1.4487782", Greater);
    test(
        "0.33333333-2.7182818i",
        100,
        Floor,
        "-1.4487790155914696712147260604722",
        Less,
    );
    test(
        "0.33333333-2.7182818i",
        100,
        Ceiling,
        "-1.448779015591469671214726060471",
        Greater,
    );
    test(
        "0.33333333-2.7182818i",
        100,
        Down,
        "-1.448779015591469671214726060471",
        Greater,
    );
    test(
        "0.33333333-2.7182818i",
        100,
        Up,
        "-1.4487790155914696712147260604722",
        Less,
    );
    test(
        "0.33333333-2.7182818i",
        100,
        Nearest,
        "-1.4487790155914696712147260604722",
        Less,
    );
    test("Infinity+NaN*i", 10, Nearest, "NaN", Equal);
    test("NaN-Infinity*i", 10, Nearest, "NaN", Equal);
    test("NaN", 10, Nearest, "NaN", Equal);
    test("1.0+NaN*i", 10, Nearest, "NaN", Equal);
    test("-Infinity+1.0i", 10, Nearest, "3.141", Less);
    test("-Infinity-1.0i", 10, Nearest, "-3.141", Greater);
    test("Infinity-1.0i", 10, Nearest, "0.0", Equal);
    test("Infinity+Infinity*i", 10, Nearest, "0.7852", Less);
    test("-Infinity-Infinity*i", 10, Nearest, "-2.3555", Greater);
    test("-Infinity+Infinity*i", 10, Nearest, "2.3555", Less);
    test("2.0-Infinity*i", 10, Nearest, "-1.570", Greater);
    test("0.0", 10, Nearest, "0.0", Equal);
    test("-0.0", 10, Nearest, "0.0", Equal);
    test("-0.0i", 10, Nearest, "0.0", Equal);
    test("-0.0-0.0i", 10, Nearest, "0.0", Equal);
    test("1.5-0.0i", 10, Nearest, "0.0", Equal);
    test("1.5", 10, Nearest, "0.0", Equal);
    test("-1.5", 10, Nearest, "3.141", Less);
    test("-1.5-0.0i", 10, Nearest, "3.141", Less);
    test("-0.0+1.5i", 10, Nearest, "1.570", Less);
    test("-1.5i", 10, Nearest, "-1.570", Greater);
    test("-Infinity", 10, Nearest, "3.141", Less);
    test("1.0+1.0i", 10, Nearest, "0.7852", Less);
    test("-1.0+1.0i", 10, Nearest, "2.3555", Less);
    test("NaN", 1, Exact, "NaN", Equal);
    test("1.5", 1, Exact, "0.0", Equal);
    test("0.0", 1, Exact, "0.0", Equal);
}

#[test]
fn test_arg_prec() {
    let test = |s, prec: u64, out: &str, o_out: Ordering| {
        let x = ComplexBigExponentFloat::from_str(s).unwrap();
        for (y, o) in [x.clone().arg_prec(prec), x.arg_prec_ref(prec)] {
            assert!(y.is_valid());
            assert_eq!(y.to_string(), out);
            assert_eq!(o, o_out);
        }
    };
    test("0.33333333-2.7182818i", 1, "-1.0", Greater);
    test("0.33333333-2.7182818i", 5, "-1.44", Greater);
    test(
        "0.33333333-2.7182818i",
        100,
        "-1.4487790155914696712147260604722",
        Less,
    );
    test("Infinity+NaN*i", 10, "NaN", Equal);
    test("NaN-Infinity*i", 10, "NaN", Equal);
    test("NaN", 10, "NaN", Equal);
    test("1.0+NaN*i", 10, "NaN", Equal);
    test("-Infinity+1.0i", 10, "3.141", Less);
    test("-Infinity-1.0i", 10, "-3.141", Greater);
    test("Infinity-1.0i", 10, "0.0", Equal);
    test("Infinity+Infinity*i", 10, "0.7852", Less);
    test("-Infinity-Infinity*i", 10, "-2.3555", Greater);
    test("-Infinity+Infinity*i", 10, "2.3555", Less);
    test("2.0-Infinity*i", 10, "-1.570", Greater);
    test("0.0", 10, "0.0", Equal);
    test("-0.0", 10, "0.0", Equal);
    test("-0.0i", 10, "0.0", Equal);
    test("-0.0-0.0i", 10, "0.0", Equal);
    test("1.5-0.0i", 10, "0.0", Equal);
    test("1.5", 10, "0.0", Equal);
    test("-1.5", 10, "3.141", Less);
    test("-1.5-0.0i", 10, "3.141", Less);
    test("-0.0+1.5i", 10, "1.570", Less);
    test("-1.5i", 10, "-1.570", Greater);
    test("-Infinity", 10, "3.141", Less);
    test("1.0+1.0i", 10, "0.7852", Less);
    test("-1.0+1.0i", 10, "2.3555", Less);
}

#[test]
#[should_panic]
fn arg_prec_round_fail_1() {
    let x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.arg_prec_round(0, Floor);
}

#[test]
#[should_panic]
fn arg_prec_round_ref_fail_1() {
    let x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.arg_prec_round_ref(0, Floor);
}

#[test]
#[should_panic]
fn arg_prec_round_fail_2() {
    let x = ComplexBigExponentFloat::from_str("NaN").unwrap();
    x.arg_prec_round(0, Floor);
}

#[test]
#[should_panic]
fn arg_prec_round_ref_fail_2() {
    let x = ComplexBigExponentFloat::from_str("NaN").unwrap();
    x.arg_prec_round_ref(0, Floor);
}

#[test]
#[should_panic]
fn arg_prec_round_fail_3() {
    let x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.arg_prec_round(100, Exact);
}

#[test]
#[should_panic]
fn arg_prec_round_ref_fail_3() {
    let x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.arg_prec_round_ref(100, Exact);
}

#[test]
#[should_panic]
fn arg_prec_fail_1() {
    let x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.arg_prec(0);
}

#[test]
#[should_panic]
fn arg_prec_ref_fail_1() {
    let x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.arg_prec_ref(0);
}

fn arg_prec_round_helper((x, prec, rm): (ComplexBigExponentFloat, u64, RoundingMode)) {
    let (y, o) = x.arg_prec_round_ref(prec, rm);
    assert!(y.is_valid());
    let (z, p) = x.clone().arg_prec_round(prec, rm);
    assert!(z.is_valid());
    assert_eq!(
        ComparableBigExponentFloatRef(&y),
        ComparableBigExponentFloatRef(&z)
    );
    assert_eq!(o, p);
    let (z, p) = x.imaginary.atan2_prec_round_ref_ref(&x.real, prec, rm);
    assert_eq!(
        ComparableBigExponentFloatRef(&y),
        ComparableBigExponentFloatRef(&z)
    );
    assert_eq!(o, p);
    if rm == Nearest {
        let (z, p) = x.arg_prec_ref(prec);
        assert_eq!(
            ComparableBigExponentFloatRef(&y),
            ComparableBigExponentFloatRef(&z)
        );
        assert_eq!(o, p);
    }
    // - the argument of the conjugate is the opposite, except on the real axis
    if !y.is_nan() && x.imaginary != 0u32 {
        let (z, p) = (&x).conjugate().arg_prec_round(prec, -rm);
        assert_eq!(
            ComparableBigExponentFloatRef(&-&y),
            ComparableBigExponentFloatRef(&z)
        );
        assert_eq!(o.reverse(), p);
    }
    // - unaffected by scaling
    let (z, p) = (&x << 5u32).arg_prec_round(prec, rm);
    assert_eq!(
        ComparableBigExponentFloatRef(&y),
        ComparableBigExponentFloatRef(&z)
    );
    assert_eq!(o, p);
    // - the sign is that of the imaginary part
    if y != 0u32 && !y.is_nan() {
        assert_eq!(y.is_sign_negative(), x.imaginary.is_sign_negative());
    }
}

#[test]
fn arg_prec_round_properties() {
    complex_big_exponent_float_unsigned_rounding_mode_triple_gen_var_3()
        .test_properties(arg_prec_round_helper);

    // - the same as for `ComplexFloat`s without negative zeros, when nothing underflows
    complex_float_unsigned_rounding_mode_triple_gen_var_3().test_properties(|(x, prec, rm)| {
        if x.real == 0u32 || x.imaginary == 0u32 {
            return;
        }
        let (y, o) = x.arg_prec_round_ref(prec, rm);
        let (z, p) = ComplexBigExponentFloat::from(&x).arg_prec_round(prec, rm);
        assert_eq!(
            ComparableBigExponentFloatRef(&BigExponentFloat::from(y)),
            ComparableBigExponentFloatRef(&z)
        );
        assert_eq!(o, p);
    });
}

fn arg_prec_helper((x, prec): (ComplexBigExponentFloat, u64)) {
    let (y, o) = x.arg_prec_ref(prec);
    assert!(y.is_valid());
    let (z, p) = x.clone().arg_prec(prec);
    assert!(z.is_valid());
    assert_eq!(
        ComparableBigExponentFloatRef(&y),
        ComparableBigExponentFloatRef(&z)
    );
    assert_eq!(o, p);
    let (z, p) = x.imaginary.atan2_prec_ref_ref(&x.real, prec);
    assert_eq!(
        ComparableBigExponentFloatRef(&y),
        ComparableBigExponentFloatRef(&z)
    );
    assert_eq!(o, p);
    // - the argument of the conjugate is the opposite, except on the real axis
    if !y.is_nan() && x.imaginary != 0u32 {
        let (z, p) = (&x).conjugate().arg_prec(prec);
        assert_eq!(
            ComparableBigExponentFloatRef(&-&y),
            ComparableBigExponentFloatRef(&z)
        );
        assert_eq!(o.reverse(), p);
    }
    // - unaffected by scaling
    let (z, p) = (&x << 5u32).arg_prec(prec);
    assert_eq!(
        ComparableBigExponentFloatRef(&y),
        ComparableBigExponentFloatRef(&z)
    );
    assert_eq!(o, p);
    // - the sign is that of the imaginary part
    if y != 0u32 && !y.is_nan() {
        assert_eq!(y.is_sign_negative(), x.imaginary.is_sign_negative());
    }
}

#[test]
fn arg_prec_properties() {
    complex_big_exponent_float_unsigned_pair_gen_var_3().test_properties(arg_prec_helper);
}

#[test]
fn arg_extreme() {
    let test = |s, rm, out: &str, o_out: Ordering| {
        let x = ComplexBigExponentFloat::from_string_base(16, s).unwrap();
        let (y, o) = x.arg_prec_round_ref(10, rm);
        oracle_row!(
            "azurite",
            "az_complex_big_exponent_float",
            "({:#x}).arg_prec_round_ref(10, {rm}) = ({y:#x}, {o:?})",
            ComplexBigExponentFloat::from_string_base(16, s).unwrap()
        );
        assert!(y.is_valid());
        assert_eq!(y.to_string_base(16), out);
        assert_eq!(o, o_out);
    };
    test(
        "1.0E+10000000000000000000000+1.0i",
        Floor,
        "f.fcE-10000000000000000000001",
        Less,
    );
    test(
        "1.0E+10000000000000000000000+1.0i",
        Ceiling,
        "1.0E-10000000000000000000000",
        Greater,
    );
    test(
        "1.0E+10000000000000000000000+1.0i",
        Down,
        "f.fcE-10000000000000000000001",
        Less,
    );
    test(
        "1.0E+10000000000000000000000+1.0i",
        Up,
        "1.0E-10000000000000000000000",
        Greater,
    );
    test(
        "1.0E+10000000000000000000000+1.0i",
        Nearest,
        "1.0E-10000000000000000000000",
        Greater,
    );
    test(
        "1.0E+10000000000000000000000-1.0E-10000000000000000000000i",
        Floor,
        "-1.0E-20000000000000000000000",
        Less,
    );
    test(
        "1.0E+10000000000000000000000-1.0E-10000000000000000000000i",
        Ceiling,
        "-f.fcE-20000000000000000000001",
        Greater,
    );
    test(
        "1.0E+10000000000000000000000-1.0E-10000000000000000000000i",
        Down,
        "-f.fcE-20000000000000000000001",
        Greater,
    );
    test(
        "1.0E+10000000000000000000000-1.0E-10000000000000000000000i",
        Up,
        "-1.0E-20000000000000000000000",
        Less,
    );
    test(
        "1.0E+10000000000000000000000-1.0E-10000000000000000000000i",
        Nearest,
        "-1.0E-20000000000000000000000",
        Less,
    );
    test(
        "1.0E-10000000000000000000000+1.0E+10000000000000000000000i",
        Floor,
        "1.92",
        Less,
    );
    test(
        "1.0E-10000000000000000000000+1.0E+10000000000000000000000i",
        Ceiling,
        "1.928",
        Greater,
    );
    test(
        "1.0E-10000000000000000000000+1.0E+10000000000000000000000i",
        Down,
        "1.92",
        Less,
    );
    test(
        "1.0E-10000000000000000000000+1.0E+10000000000000000000000i",
        Up,
        "1.928",
        Greater,
    );
    test(
        "1.0E-10000000000000000000000+1.0E+10000000000000000000000i",
        Nearest,
        "1.92",
        Less,
    );
    test(
        "-1.0E+10000000000000000000000-1.0E-10000000000000000000000i",
        Floor,
        "-3.25",
        Less,
    );
    test(
        "-1.0E+10000000000000000000000-1.0E-10000000000000000000000i",
        Ceiling,
        "-3.24",
        Greater,
    );
    test(
        "-1.0E+10000000000000000000000-1.0E-10000000000000000000000i",
        Down,
        "-3.24",
        Greater,
    );
    test(
        "-1.0E+10000000000000000000000-1.0E-10000000000000000000000i",
        Up,
        "-3.25",
        Less,
    );
    test(
        "-1.0E+10000000000000000000000-1.0E-10000000000000000000000i",
        Nearest,
        "-3.24",
        Greater,
    );
    test(
        "3.0E-10000000000000000000000+4.0E-10000000000000000000000i",
        Floor,
        "0.ed4",
        Less,
    );
    test(
        "3.0E-10000000000000000000000+4.0E-10000000000000000000000i",
        Ceiling,
        "0.ed8",
        Greater,
    );
    test(
        "3.0E-10000000000000000000000+4.0E-10000000000000000000000i",
        Down,
        "0.ed4",
        Less,
    );
    test(
        "3.0E-10000000000000000000000+4.0E-10000000000000000000000i",
        Up,
        "0.ed8",
        Greater,
    );
    test(
        "3.0E-10000000000000000000000+4.0E-10000000000000000000000i",
        Nearest,
        "0.ed8",
        Greater,
    );
}

#[test]
fn test_arg_with_period_prec_round() {
    let test = |s, u: u64, prec: u64, rm, out: &str, o_out: Ordering| {
        let x = ComplexBigExponentFloat::from_str(s).unwrap();
        for (y, o) in [
            x.clone().arg_with_period_prec_round(u, prec, rm),
            x.arg_with_period_prec_round_ref(u, prec, rm),
        ] {
            assert!(y.is_valid());
            assert_eq!(y.to_string(), out);
            assert_eq!(o, o_out);
        }
    };
    test("0.33333333-2.7182818i", 360, 1, Floor, "-1.3e2", Less);
    test("0.33333333-2.7182818i", 360, 1, Ceiling, "-64.0", Greater);
    test("0.33333333-2.7182818i", 360, 1, Down, "-64.0", Greater);
    test("0.33333333-2.7182818i", 360, 1, Up, "-1.3e2", Less);
    test("0.33333333-2.7182818i", 360, 1, Nearest, "-64.0", Greater);
    test("0.33333333-2.7182818i", 360, 20, Floor, "-83.00903", Less);
    test(
        "0.33333333-2.7182818i",
        360,
        20,
        Ceiling,
        "-83.008911",
        Greater,
    );
    test(
        "0.33333333-2.7182818i",
        360,
        20,
        Down,
        "-83.008911",
        Greater,
    );
    test("0.33333333-2.7182818i", 360, 20, Up, "-83.00903", Less);
    test(
        "0.33333333-2.7182818i",
        360,
        20,
        Nearest,
        "-83.008911",
        Greater,
    );
    test(
        "0.33333333-2.7182818i",
        360,
        100,
        Floor,
        "-83.00892304050930032439580462689",
        Less,
    );
    test(
        "0.33333333-2.7182818i",
        360,
        100,
        Ceiling,
        "-83.008923040509300324395804626792",
        Greater,
    );
    test(
        "0.33333333-2.7182818i",
        360,
        100,
        Down,
        "-83.008923040509300324395804626792",
        Greater,
    );
    test(
        "0.33333333-2.7182818i",
        360,
        100,
        Up,
        "-83.00892304050930032439580462689",
        Less,
    );
    test(
        "0.33333333-2.7182818i",
        360,
        100,
        Nearest,
        "-83.008923040509300324395804626792",
        Greater,
    );
    test("Infinity+NaN*i", 360, 10, Nearest, "NaN", Equal);
    test("NaN-Infinity*i", 360, 10, Nearest, "NaN", Equal);
    test("NaN", 360, 10, Nearest, "NaN", Equal);
    test("1.0+NaN*i", 360, 10, Nearest, "NaN", Equal);
    test("-Infinity+1.0i", 360, 10, Nearest, "180.0", Equal);
    test("-Infinity-1.0i", 360, 10, Nearest, "-180.0", Equal);
    test("Infinity-1.0i", 360, 10, Nearest, "0.0", Equal);
    test("Infinity+Infinity*i", 360, 10, Nearest, "45.0", Equal);
    test("-Infinity-Infinity*i", 360, 10, Nearest, "-135.0", Equal);
    test("-Infinity+Infinity*i", 360, 10, Nearest, "135.0", Equal);
    test("2.0-Infinity*i", 360, 10, Nearest, "-90.0", Equal);
    test("0.0", 360, 10, Nearest, "0.0", Equal);
    test("-0.0", 360, 10, Nearest, "0.0", Equal);
    test("-0.0i", 360, 10, Nearest, "0.0", Equal);
    test("-0.0-0.0i", 360, 10, Nearest, "0.0", Equal);
    test("1.5-0.0i", 360, 10, Nearest, "0.0", Equal);
    test("1.5", 360, 10, Nearest, "0.0", Equal);
    test("-1.5", 360, 10, Nearest, "180.0", Equal);
    test("-1.5-0.0i", 360, 10, Nearest, "180.0", Equal);
    test("-0.0+1.5i", 360, 10, Nearest, "90.0", Equal);
    test("-1.5i", 360, 10, Nearest, "-90.0", Equal);
    test("-Infinity", 360, 10, Nearest, "180.0", Equal);
    test("1.0+1.0i", 360, 10, Nearest, "45.0", Equal);
    test("-1.0+1.0i", 360, 10, Nearest, "135.0", Equal);
    test("NaN", 360, 1, Exact, "NaN", Equal);
    test("1.5", 360, 1, Exact, "0.0", Equal);
    test("0.0", 360, 1, Exact, "0.0", Equal);
    test("0.33333333-2.7182818i", 7, 1, Floor, "-2.0", Less);
    test("0.33333333-2.7182818i", 7, 1, Ceiling, "-1.0", Greater);
    test("0.33333333-2.7182818i", 7, 1, Down, "-1.0", Greater);
    test("0.33333333-2.7182818i", 7, 1, Up, "-2.0", Less);
    test("0.33333333-2.7182818i", 7, 1, Nearest, "-2.0", Less);
    test("0.33333333-2.7182818i", 7, 20, Floor, "-1.614063", Less);
    test(
        "0.33333333-2.7182818i",
        7,
        20,
        Ceiling,
        "-1.6140614",
        Greater,
    );
    test("0.33333333-2.7182818i", 7, 20, Down, "-1.6140614", Greater);
    test("0.33333333-2.7182818i", 7, 20, Up, "-1.614063", Less);
    test("0.33333333-2.7182818i", 7, 20, Nearest, "-1.614063", Less);
    test(
        "0.33333333-2.7182818i",
        7,
        100,
        Floor,
        "-1.614062392454347506307696201077",
        Less,
    );
    test(
        "0.33333333-2.7182818i",
        7,
        100,
        Ceiling,
        "-1.6140623924543475063076962010751",
        Greater,
    );
    test(
        "0.33333333-2.7182818i",
        7,
        100,
        Down,
        "-1.6140623924543475063076962010751",
        Greater,
    );
    test(
        "0.33333333-2.7182818i",
        7,
        100,
        Up,
        "-1.614062392454347506307696201077",
        Less,
    );
    test(
        "0.33333333-2.7182818i",
        7,
        100,
        Nearest,
        "-1.614062392454347506307696201077",
        Less,
    );
    test("Infinity+NaN*i", 7, 10, Nearest, "NaN", Equal);
    test("NaN-Infinity*i", 7, 10, Nearest, "NaN", Equal);
    test("NaN", 7, 10, Nearest, "NaN", Equal);
    test("1.0+NaN*i", 7, 10, Nearest, "NaN", Equal);
    test("-Infinity+1.0i", 7, 10, Nearest, "3.5", Equal);
    test("-Infinity-1.0i", 7, 10, Nearest, "-3.5", Equal);
    test("Infinity-1.0i", 7, 10, Nearest, "0.0", Equal);
    test("Infinity+Infinity*i", 7, 10, Nearest, "0.88", Equal);
    test("-Infinity-Infinity*i", 7, 10, Nearest, "-2.62", Equal);
    test("-Infinity+Infinity*i", 7, 10, Nearest, "2.62", Equal);
    test("2.0-Infinity*i", 7, 10, Nearest, "-1.8", Equal);
    test("0.0", 7, 10, Nearest, "0.0", Equal);
    test("-0.0", 7, 10, Nearest, "0.0", Equal);
    test("-0.0i", 7, 10, Nearest, "0.0", Equal);
    test("-0.0-0.0i", 7, 10, Nearest, "0.0", Equal);
    test("1.5-0.0i", 7, 10, Nearest, "0.0", Equal);
    test("1.5", 7, 10, Nearest, "0.0", Equal);
    test("-1.5", 7, 10, Nearest, "3.5", Equal);
    test("-1.5-0.0i", 7, 10, Nearest, "3.5", Equal);
    test("-0.0+1.5i", 7, 10, Nearest, "1.8", Equal);
    test("-1.5i", 7, 10, Nearest, "-1.8", Equal);
    test("-Infinity", 7, 10, Nearest, "3.5", Equal);
    test("1.0+1.0i", 7, 10, Nearest, "0.88", Equal);
    test("-1.0+1.0i", 7, 10, Nearest, "2.62", Equal);
    test("NaN", 7, 1, Exact, "NaN", Equal);
    test("1.5", 7, 1, Exact, "0.0", Equal);
    test("0.0", 7, 1, Exact, "0.0", Equal);
    test("0.33333333-2.7182818i", 0, 10, Exact, "0.0", Equal);
    test("-1.5", 0, 10, Exact, "0.0", Equal);
    test("NaN", 0, 10, Exact, "NaN", Equal);
    test("1.0+1.0i", 360, 10, Exact, "45.0", Equal);
    test("-Infinity+Infinity*i", 360, 8, Exact, "135.0", Equal);
}

#[test]
fn test_arg_with_period_prec() {
    let test = |s, u: u64, prec: u64, out: &str, o_out: Ordering| {
        let x = ComplexBigExponentFloat::from_str(s).unwrap();
        for (y, o) in [x.clone().arg_with_period_prec(u, prec), x.arg_with_period_prec_ref(u, prec)]
        {
            assert!(y.is_valid());
            assert_eq!(y.to_string(), out);
            assert_eq!(o, o_out);
        }
    };
    test("0.33333333-2.7182818i", 360, 1, "-64.0", Greater);
    test("0.33333333-2.7182818i", 360, 5, "-84.0", Less);
    test(
        "0.33333333-2.7182818i",
        360,
        100,
        "-83.008923040509300324395804626792",
        Greater,
    );
    test("Infinity+NaN*i", 360, 10, "NaN", Equal);
    test("NaN-Infinity*i", 360, 10, "NaN", Equal);
    test("NaN", 360, 10, "NaN", Equal);
    test("1.0+NaN*i", 360, 10, "NaN", Equal);
    test("-Infinity+1.0i", 360, 10, "180.0", Equal);
    test("-Infinity-1.0i", 360, 10, "-180.0", Equal);
    test("Infinity-1.0i", 360, 10, "0.0", Equal);
    test("Infinity+Infinity*i", 360, 10, "45.0", Equal);
    test("-Infinity-Infinity*i", 360, 10, "-135.0", Equal);
    test("-Infinity+Infinity*i", 360, 10, "135.0", Equal);
    test("2.0-Infinity*i", 360, 10, "-90.0", Equal);
    test("0.0", 360, 10, "0.0", Equal);
    test("-0.0", 360, 10, "0.0", Equal);
    test("-0.0i", 360, 10, "0.0", Equal);
    test("-0.0-0.0i", 360, 10, "0.0", Equal);
    test("1.5-0.0i", 360, 10, "0.0", Equal);
    test("1.5", 360, 10, "0.0", Equal);
    test("-1.5", 360, 10, "180.0", Equal);
    test("-1.5-0.0i", 360, 10, "180.0", Equal);
    test("-0.0+1.5i", 360, 10, "90.0", Equal);
    test("-1.5i", 360, 10, "-90.0", Equal);
    test("-Infinity", 360, 10, "180.0", Equal);
    test("1.0+1.0i", 360, 10, "45.0", Equal);
    test("-1.0+1.0i", 360, 10, "135.0", Equal);
    test("0.33333333-2.7182818i", 7, 1, "-2.0", Less);
    test("0.33333333-2.7182818i", 7, 5, "-1.62", Less);
    test(
        "0.33333333-2.7182818i",
        7,
        100,
        "-1.614062392454347506307696201077",
        Less,
    );
    test("Infinity+NaN*i", 7, 10, "NaN", Equal);
    test("NaN-Infinity*i", 7, 10, "NaN", Equal);
    test("NaN", 7, 10, "NaN", Equal);
    test("1.0+NaN*i", 7, 10, "NaN", Equal);
    test("-Infinity+1.0i", 7, 10, "3.5", Equal);
    test("-Infinity-1.0i", 7, 10, "-3.5", Equal);
    test("Infinity-1.0i", 7, 10, "0.0", Equal);
    test("Infinity+Infinity*i", 7, 10, "0.88", Equal);
    test("-Infinity-Infinity*i", 7, 10, "-2.62", Equal);
    test("-Infinity+Infinity*i", 7, 10, "2.62", Equal);
    test("2.0-Infinity*i", 7, 10, "-1.8", Equal);
    test("0.0", 7, 10, "0.0", Equal);
    test("-0.0", 7, 10, "0.0", Equal);
    test("-0.0i", 7, 10, "0.0", Equal);
    test("-0.0-0.0i", 7, 10, "0.0", Equal);
    test("1.5-0.0i", 7, 10, "0.0", Equal);
    test("1.5", 7, 10, "0.0", Equal);
    test("-1.5", 7, 10, "3.5", Equal);
    test("-1.5-0.0i", 7, 10, "3.5", Equal);
    test("-0.0+1.5i", 7, 10, "1.8", Equal);
    test("-1.5i", 7, 10, "-1.8", Equal);
    test("-Infinity", 7, 10, "3.5", Equal);
    test("1.0+1.0i", 7, 10, "0.88", Equal);
    test("-1.0+1.0i", 7, 10, "2.62", Equal);
    test("0.33333333-2.7182818i", 0, 10, "0.0", Equal);
    test("-1.5", 0, 10, "0.0", Equal);
    test("NaN", 0, 10, "NaN", Equal);
}

#[test]
#[should_panic]
fn arg_with_period_prec_round_fail_1() {
    let x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.arg_with_period_prec_round(360, 0, Floor);
}

#[test]
#[should_panic]
fn arg_with_period_prec_round_ref_fail_1() {
    let x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.arg_with_period_prec_round_ref(360, 0, Floor);
}

#[test]
#[should_panic]
fn arg_with_period_prec_round_fail_2() {
    let x = ComplexBigExponentFloat::from_str("NaN").unwrap();
    x.arg_with_period_prec_round(360, 0, Floor);
}

#[test]
#[should_panic]
fn arg_with_period_prec_round_ref_fail_2() {
    let x = ComplexBigExponentFloat::from_str("NaN").unwrap();
    x.arg_with_period_prec_round_ref(360, 0, Floor);
}

#[test]
#[should_panic]
fn arg_with_period_prec_round_fail_3() {
    let x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.arg_with_period_prec_round(360, 100, Exact);
}

#[test]
#[should_panic]
fn arg_with_period_prec_round_ref_fail_3() {
    let x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.arg_with_period_prec_round_ref(360, 100, Exact);
}

#[test]
#[should_panic]
fn arg_with_period_prec_fail_1() {
    let x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.arg_with_period_prec(360, 0);
}

#[test]
#[should_panic]
fn arg_with_period_prec_ref_fail_1() {
    let x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.arg_with_period_prec_ref(360, 0);
}

fn arg_with_period_prec_round_helper(
    (x, u, prec, rm): (ComplexBigExponentFloat, u64, u64, RoundingMode),
) {
    let (y, o) = x.arg_with_period_prec_round_ref(u, prec, rm);
    assert!(y.is_valid());
    let (z, p) = x.clone().arg_with_period_prec_round(u, prec, rm);
    assert!(z.is_valid());
    assert_eq!(
        ComparableBigExponentFloatRef(&y),
        ComparableBigExponentFloatRef(&z)
    );
    assert_eq!(o, p);
    let (z, p) = x
        .imaginary
        .atan2_with_period_prec_round_ref_ref(&x.real, u, prec, rm);
    assert_eq!(
        ComparableBigExponentFloatRef(&y),
        ComparableBigExponentFloatRef(&z)
    );
    assert_eq!(o, p);
    if rm == Nearest {
        let (z, p) = x.arg_with_period_prec_ref(u, prec);
        assert_eq!(
            ComparableBigExponentFloatRef(&y),
            ComparableBigExponentFloatRef(&z)
        );
        assert_eq!(o, p);
    }
    // - the argument of the conjugate is the opposite, except on the real axis
    if !y.is_nan() && x.imaginary != 0u32 {
        let (z, p) = (&x).conjugate().arg_with_period_prec_round(u, prec, -rm);
        assert_eq!(
            ComparableBigExponentFloatRef(&-&y),
            ComparableBigExponentFloatRef(&z)
        );
        assert_eq!(o.reverse(), p);
    }
    // - unaffected by scaling
    let (z, p) = (&x << 5u32).arg_with_period_prec_round(u, prec, rm);
    assert_eq!(
        ComparableBigExponentFloatRef(&y),
        ComparableBigExponentFloatRef(&z)
    );
    assert_eq!(o, p);
    // - the sign is that of the imaginary part
    if y != 0u32 && !y.is_nan() {
        assert_eq!(y.is_sign_negative(), x.imaginary.is_sign_negative());
    }
}

#[test]
fn arg_with_period_prec_round_properties() {
    complex_big_exponent_float_unsigned_unsigned_rounding_mode_quadruple_gen_var_1()
        .test_properties(arg_with_period_prec_round_helper);

    // - the same as for `ComplexFloat`s without negative zeros, when nothing underflows
    complex_float_unsigned_unsigned_rounding_mode_quadruple_gen_var_1().test_properties(
        |(x, u, prec, rm)| {
            if x.real == 0u32 || x.imaginary == 0u32 {
                return;
            }
            let (y, o) = x.arg_with_period_prec_round_ref(u, prec, rm);
            let (z, p) = ComplexBigExponentFloat::from(&x).arg_with_period_prec_round(u, prec, rm);
            assert_eq!(
                ComparableBigExponentFloatRef(&BigExponentFloat::from(y)),
                ComparableBigExponentFloatRef(&z)
            );
            assert_eq!(o, p);
        },
    );
}

fn arg_with_period_prec_helper((x, u, prec): (ComplexBigExponentFloat, u64, u64)) {
    let (y, o) = x.arg_with_period_prec_ref(u, prec);
    assert!(y.is_valid());
    let (z, p) = x.clone().arg_with_period_prec(u, prec);
    assert!(z.is_valid());
    assert_eq!(
        ComparableBigExponentFloatRef(&y),
        ComparableBigExponentFloatRef(&z)
    );
    assert_eq!(o, p);
    let (z, p) = x.imaginary.atan2_with_period_prec_ref_ref(&x.real, u, prec);
    assert_eq!(
        ComparableBigExponentFloatRef(&y),
        ComparableBigExponentFloatRef(&z)
    );
    assert_eq!(o, p);
    // - the argument of the conjugate is the opposite, except on the real axis
    if !y.is_nan() && x.imaginary != 0u32 {
        let (z, p) = (&x).conjugate().arg_with_period_prec(u, prec);
        assert_eq!(
            ComparableBigExponentFloatRef(&-&y),
            ComparableBigExponentFloatRef(&z)
        );
        assert_eq!(o.reverse(), p);
    }
    // - unaffected by scaling
    let (z, p) = (&x << 5u32).arg_with_period_prec(u, prec);
    assert_eq!(
        ComparableBigExponentFloatRef(&y),
        ComparableBigExponentFloatRef(&z)
    );
    assert_eq!(o, p);
    // - the sign is that of the imaginary part
    if y != 0u32 && !y.is_nan() {
        assert_eq!(y.is_sign_negative(), x.imaginary.is_sign_negative());
    }
}

#[test]
fn arg_with_period_prec_properties() {
    complex_big_exponent_float_unsigned_unsigned_triple_gen_var_1()
        .test_properties(arg_with_period_prec_helper);
}

#[test]
fn arg_with_period_extreme() {
    let test = |s, rm, out: &str, o_out: Ordering| {
        let x = ComplexBigExponentFloat::from_string_base(16, s).unwrap();
        let (y, o) = x.arg_with_period_prec_round_ref(360, 10, rm);
        assert!(y.is_valid());
        assert_eq!(y.to_string_base(16), out);
        assert_eq!(o, o_out);
    };
    test(
        "1.0E+10000000000000000000000+1.0i",
        Floor,
        "3.94E-9999999999999999999999",
        Less,
    );
    test(
        "1.0E+10000000000000000000000+1.0i",
        Ceiling,
        "3.95E-9999999999999999999999",
        Greater,
    );
    test(
        "1.0E+10000000000000000000000+1.0i",
        Down,
        "3.94E-9999999999999999999999",
        Less,
    );
    test(
        "1.0E+10000000000000000000000+1.0i",
        Up,
        "3.95E-9999999999999999999999",
        Greater,
    );
    test(
        "1.0E+10000000000000000000000+1.0i",
        Nearest,
        "3.95E-9999999999999999999999",
        Greater,
    );
    test(
        "1.0E+10000000000000000000000-1.0E-10000000000000000000000i",
        Floor,
        "-3.95E-19999999999999999999999",
        Less,
    );
    test(
        "1.0E+10000000000000000000000-1.0E-10000000000000000000000i",
        Ceiling,
        "-3.94E-19999999999999999999999",
        Greater,
    );
    test(
        "1.0E+10000000000000000000000-1.0E-10000000000000000000000i",
        Down,
        "-3.94E-19999999999999999999999",
        Greater,
    );
    test(
        "1.0E+10000000000000000000000-1.0E-10000000000000000000000i",
        Up,
        "-3.95E-19999999999999999999999",
        Less,
    );
    test(
        "1.0E+10000000000000000000000-1.0E-10000000000000000000000i",
        Nearest,
        "-3.95E-19999999999999999999999",
        Less,
    );
    test(
        "1.0E-10000000000000000000000+1.0E+10000000000000000000000i",
        Floor,
        "59.e",
        Less,
    );
    test(
        "1.0E-10000000000000000000000+1.0E+10000000000000000000000i",
        Ceiling,
        "5a.0",
        Greater,
    );
    test(
        "1.0E-10000000000000000000000+1.0E+10000000000000000000000i",
        Down,
        "59.e",
        Less,
    );
    test(
        "1.0E-10000000000000000000000+1.0E+10000000000000000000000i",
        Up,
        "5a.0",
        Greater,
    );
    test(
        "1.0E-10000000000000000000000+1.0E+10000000000000000000000i",
        Nearest,
        "5a.0",
        Greater,
    );
    test(
        "-1.0E+10000000000000000000000-1.0E-10000000000000000000000i",
        Floor,
        "-b4.0",
        Less,
    );
    test(
        "-1.0E+10000000000000000000000-1.0E-10000000000000000000000i",
        Ceiling,
        "-b3.c",
        Greater,
    );
    test(
        "-1.0E+10000000000000000000000-1.0E-10000000000000000000000i",
        Down,
        "-b3.c",
        Greater,
    );
    test(
        "-1.0E+10000000000000000000000-1.0E-10000000000000000000000i",
        Up,
        "-b4.0",
        Less,
    );
    test(
        "-1.0E+10000000000000000000000-1.0E-10000000000000000000000i",
        Nearest,
        "-b4.0",
        Less,
    );
    test(
        "3.0E-10000000000000000000000+4.0E-10000000000000000000000i",
        Floor,
        "35.2",
        Less,
    );
    test(
        "3.0E-10000000000000000000000+4.0E-10000000000000000000000i",
        Ceiling,
        "35.3",
        Greater,
    );
    test(
        "3.0E-10000000000000000000000+4.0E-10000000000000000000000i",
        Down,
        "35.2",
        Less,
    );
    test(
        "3.0E-10000000000000000000000+4.0E-10000000000000000000000i",
        Up,
        "35.3",
        Greater,
    );
    test(
        "3.0E-10000000000000000000000+4.0E-10000000000000000000000i",
        Nearest,
        "35.2",
        Less,
    );
}

#[test]
fn test_arg_pi_prec_round() {
    let test = |s, prec: u64, rm, out: &str, o_out: Ordering| {
        let x = ComplexBigExponentFloat::from_str(s).unwrap();
        for (y, o) in [x.clone().arg_pi_prec_round(prec, rm), x.arg_pi_prec_round_ref(prec, rm)] {
            assert!(y.is_valid());
            assert_eq!(y.to_string(), out);
            assert_eq!(o, o_out);
        }
    };
    test("0.33333333-2.7182818i", 1, Floor, "-0.50", Less);
    test("0.33333333-2.7182818i", 1, Ceiling, "-0.25", Greater);
    test("0.33333333-2.7182818i", 1, Down, "-0.25", Greater);
    test("0.33333333-2.7182818i", 1, Up, "-0.50", Less);
    test("0.33333333-2.7182818i", 1, Nearest, "-0.50", Less);
    test("0.33333333-2.7182818i", 20, Floor, "-0.46116114", Less);
    test("0.33333333-2.7182818i", 20, Ceiling, "-0.4611607", Greater);
    test("0.33333333-2.7182818i", 20, Down, "-0.4611607", Greater);
    test("0.33333333-2.7182818i", 20, Up, "-0.46116114", Less);
    test("0.33333333-2.7182818i", 20, Nearest, "-0.4611607", Greater);
    test(
        "0.33333333-2.7182818i",
        100,
        Floor,
        "-0.46116068355838500180219891459363",
        Less,
    );
    test(
        "0.33333333-2.7182818i",
        100,
        Ceiling,
        "-0.4611606835583850018021989145932",
        Greater,
    );
    test(
        "0.33333333-2.7182818i",
        100,
        Down,
        "-0.4611606835583850018021989145932",
        Greater,
    );
    test(
        "0.33333333-2.7182818i",
        100,
        Up,
        "-0.46116068355838500180219891459363",
        Less,
    );
    test(
        "0.33333333-2.7182818i",
        100,
        Nearest,
        "-0.4611606835583850018021989145932",
        Greater,
    );
    test("Infinity+NaN*i", 10, Nearest, "NaN", Equal);
    test("NaN-Infinity*i", 10, Nearest, "NaN", Equal);
    test("NaN", 10, Nearest, "NaN", Equal);
    test("1.0+NaN*i", 10, Nearest, "NaN", Equal);
    test("-Infinity+1.0i", 10, Nearest, "1.0", Equal);
    test("-Infinity-1.0i", 10, Nearest, "-1.0", Equal);
    test("Infinity-1.0i", 10, Nearest, "0.0", Equal);
    test("Infinity+Infinity*i", 10, Nearest, "0.25", Equal);
    test("-Infinity-Infinity*i", 10, Nearest, "-0.75", Equal);
    test("-Infinity+Infinity*i", 10, Nearest, "0.75", Equal);
    test("2.0-Infinity*i", 10, Nearest, "-0.50", Equal);
    test("0.0", 10, Nearest, "0.0", Equal);
    test("-0.0", 10, Nearest, "0.0", Equal);
    test("-0.0i", 10, Nearest, "0.0", Equal);
    test("-0.0-0.0i", 10, Nearest, "0.0", Equal);
    test("1.5-0.0i", 10, Nearest, "0.0", Equal);
    test("1.5", 10, Nearest, "0.0", Equal);
    test("-1.5", 10, Nearest, "1.0", Equal);
    test("-1.5-0.0i", 10, Nearest, "1.0", Equal);
    test("-0.0+1.5i", 10, Nearest, "0.50", Equal);
    test("-1.5i", 10, Nearest, "-0.50", Equal);
    test("-Infinity", 10, Nearest, "1.0", Equal);
    test("1.0+1.0i", 10, Nearest, "0.25", Equal);
    test("-1.0+1.0i", 10, Nearest, "0.75", Equal);
    test("NaN", 1, Exact, "NaN", Equal);
    test("1.5", 1, Exact, "0.0", Equal);
    test("0.0", 1, Exact, "0.0", Equal);
    test("-1.0+1.0i", 2, Exact, "0.75", Equal);
    test("-1.5", 1, Exact, "1.0", Equal);
}

#[test]
fn test_arg_pi_prec() {
    let test = |s, prec: u64, out: &str, o_out: Ordering| {
        let x = ComplexBigExponentFloat::from_str(s).unwrap();
        for (y, o) in [x.clone().arg_pi_prec(prec), x.arg_pi_prec_ref(prec)] {
            assert!(y.is_valid());
            assert_eq!(y.to_string(), out);
            assert_eq!(o, o_out);
        }
    };
    test("0.33333333-2.7182818i", 1, "-0.50", Less);
    test("0.33333333-2.7182818i", 5, "-0.469", Less);
    test(
        "0.33333333-2.7182818i",
        100,
        "-0.4611606835583850018021989145932",
        Greater,
    );
    test("Infinity+NaN*i", 10, "NaN", Equal);
    test("NaN-Infinity*i", 10, "NaN", Equal);
    test("NaN", 10, "NaN", Equal);
    test("1.0+NaN*i", 10, "NaN", Equal);
    test("-Infinity+1.0i", 10, "1.0", Equal);
    test("-Infinity-1.0i", 10, "-1.0", Equal);
    test("Infinity-1.0i", 10, "0.0", Equal);
    test("Infinity+Infinity*i", 10, "0.25", Equal);
    test("-Infinity-Infinity*i", 10, "-0.75", Equal);
    test("-Infinity+Infinity*i", 10, "0.75", Equal);
    test("2.0-Infinity*i", 10, "-0.50", Equal);
    test("0.0", 10, "0.0", Equal);
    test("-0.0", 10, "0.0", Equal);
    test("-0.0i", 10, "0.0", Equal);
    test("-0.0-0.0i", 10, "0.0", Equal);
    test("1.5-0.0i", 10, "0.0", Equal);
    test("1.5", 10, "0.0", Equal);
    test("-1.5", 10, "1.0", Equal);
    test("-1.5-0.0i", 10, "1.0", Equal);
    test("-0.0+1.5i", 10, "0.50", Equal);
    test("-1.5i", 10, "-0.50", Equal);
    test("-Infinity", 10, "1.0", Equal);
    test("1.0+1.0i", 10, "0.25", Equal);
    test("-1.0+1.0i", 10, "0.75", Equal);
    test("-1.0+1.0i", 1, "1.0", Greater);
}

#[test]
#[should_panic]
fn arg_pi_prec_round_fail_1() {
    let x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.arg_pi_prec_round(0, Floor);
}

#[test]
#[should_panic]
fn arg_pi_prec_round_ref_fail_1() {
    let x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.arg_pi_prec_round_ref(0, Floor);
}

#[test]
#[should_panic]
fn arg_pi_prec_round_fail_2() {
    let x = ComplexBigExponentFloat::from_str("NaN").unwrap();
    x.arg_pi_prec_round(0, Floor);
}

#[test]
#[should_panic]
fn arg_pi_prec_round_ref_fail_2() {
    let x = ComplexBigExponentFloat::from_str("NaN").unwrap();
    x.arg_pi_prec_round_ref(0, Floor);
}

#[test]
#[should_panic]
fn arg_pi_prec_round_fail_3() {
    let x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.arg_pi_prec_round(100, Exact);
}

#[test]
#[should_panic]
fn arg_pi_prec_round_ref_fail_3() {
    let x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.arg_pi_prec_round_ref(100, Exact);
}

#[test]
#[should_panic]
fn arg_pi_prec_fail_1() {
    let x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.arg_pi_prec(0);
}

#[test]
#[should_panic]
fn arg_pi_prec_ref_fail_1() {
    let x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.arg_pi_prec_ref(0);
}

fn arg_pi_prec_round_helper((x, prec, rm): (ComplexBigExponentFloat, u64, RoundingMode)) {
    let (y, o) = x.arg_pi_prec_round_ref(prec, rm);
    assert!(y.is_valid());
    let (z, p) = x.clone().arg_pi_prec_round(prec, rm);
    assert!(z.is_valid());
    assert_eq!(
        ComparableBigExponentFloatRef(&y),
        ComparableBigExponentFloatRef(&z)
    );
    assert_eq!(o, p);
    let (z, p) = x.imaginary.atan2_pi_prec_round_ref_ref(&x.real, prec, rm);
    assert_eq!(
        ComparableBigExponentFloatRef(&y),
        ComparableBigExponentFloatRef(&z)
    );
    assert_eq!(o, p);
    if rm == Nearest {
        let (z, p) = x.arg_pi_prec_ref(prec);
        assert_eq!(
            ComparableBigExponentFloatRef(&y),
            ComparableBigExponentFloatRef(&z)
        );
        assert_eq!(o, p);
    }
    let (z, p) = x.arg_with_period_prec_round_ref(2, prec, rm);
    assert_eq!(
        ComparableBigExponentFloatRef(&y),
        ComparableBigExponentFloatRef(&z)
    );
    assert_eq!(o, p);
    // - the argument of the conjugate is the opposite, except on the real axis
    if !y.is_nan() && x.imaginary != 0u32 {
        let (z, p) = (&x).conjugate().arg_pi_prec_round(prec, -rm);
        assert_eq!(
            ComparableBigExponentFloatRef(&-&y),
            ComparableBigExponentFloatRef(&z)
        );
        assert_eq!(o.reverse(), p);
    }
    // - unaffected by scaling
    let (z, p) = (&x << 5u32).arg_pi_prec_round(prec, rm);
    assert_eq!(
        ComparableBigExponentFloatRef(&y),
        ComparableBigExponentFloatRef(&z)
    );
    assert_eq!(o, p);
    // - the sign is that of the imaginary part
    if y != 0u32 && !y.is_nan() {
        assert_eq!(y.is_sign_negative(), x.imaginary.is_sign_negative());
    }
}

#[test]
fn arg_pi_prec_round_properties() {
    complex_big_exponent_float_unsigned_rounding_mode_triple_gen_var_4()
        .test_properties(arg_pi_prec_round_helper);

    // - the same as for `ComplexFloat`s without negative zeros, when nothing underflows
    complex_float_unsigned_rounding_mode_triple_gen_var_4().test_properties(|(x, prec, rm)| {
        if x.real == 0u32 || x.imaginary == 0u32 {
            return;
        }
        let (y, o) = x.arg_pi_prec_round_ref(prec, rm);
        let (z, p) = ComplexBigExponentFloat::from(&x).arg_pi_prec_round(prec, rm);
        assert_eq!(
            ComparableBigExponentFloatRef(&BigExponentFloat::from(y)),
            ComparableBigExponentFloatRef(&z)
        );
        assert_eq!(o, p);
    });
}

fn arg_pi_prec_helper((x, prec): (ComplexBigExponentFloat, u64)) {
    let (y, o) = x.arg_pi_prec_ref(prec);
    assert!(y.is_valid());
    let (z, p) = x.clone().arg_pi_prec(prec);
    assert!(z.is_valid());
    assert_eq!(
        ComparableBigExponentFloatRef(&y),
        ComparableBigExponentFloatRef(&z)
    );
    assert_eq!(o, p);
    let (z, p) = x.imaginary.atan2_pi_prec_ref_ref(&x.real, prec);
    assert_eq!(
        ComparableBigExponentFloatRef(&y),
        ComparableBigExponentFloatRef(&z)
    );
    assert_eq!(o, p);
    let (z, p) = x.arg_with_period_prec_ref(2, prec);
    assert_eq!(
        ComparableBigExponentFloatRef(&y),
        ComparableBigExponentFloatRef(&z)
    );
    assert_eq!(o, p);
    // - the argument of the conjugate is the opposite, except on the real axis
    if !y.is_nan() && x.imaginary != 0u32 {
        let (z, p) = (&x).conjugate().arg_pi_prec(prec);
        assert_eq!(
            ComparableBigExponentFloatRef(&-&y),
            ComparableBigExponentFloatRef(&z)
        );
        assert_eq!(o.reverse(), p);
    }
    // - unaffected by scaling
    let (z, p) = (&x << 5u32).arg_pi_prec(prec);
    assert_eq!(
        ComparableBigExponentFloatRef(&y),
        ComparableBigExponentFloatRef(&z)
    );
    assert_eq!(o, p);
    // - the sign is that of the imaginary part
    if y != 0u32 && !y.is_nan() {
        assert_eq!(y.is_sign_negative(), x.imaginary.is_sign_negative());
    }
}

#[test]
fn arg_pi_prec_properties() {
    complex_big_exponent_float_unsigned_pair_gen_var_3().test_properties(arg_pi_prec_helper);
}

#[test]
fn arg_pi_extreme() {
    let test = |s, rm, out: &str, o_out: Ordering| {
        let x = ComplexBigExponentFloat::from_string_base(16, s).unwrap();
        let (y, o) = x.arg_pi_prec_round_ref(10, rm);
        assert!(y.is_valid());
        assert_eq!(y.to_string_base(16), out);
        assert_eq!(o, o_out);
    };
    test(
        "1.0E+10000000000000000000000+1.0i",
        Floor,
        "5.16E-10000000000000000000001",
        Less,
    );
    test(
        "1.0E+10000000000000000000000+1.0i",
        Ceiling,
        "5.18E-10000000000000000000001",
        Greater,
    );
    test(
        "1.0E+10000000000000000000000+1.0i",
        Down,
        "5.16E-10000000000000000000001",
        Less,
    );
    test(
        "1.0E+10000000000000000000000+1.0i",
        Up,
        "5.18E-10000000000000000000001",
        Greater,
    );
    test(
        "1.0E+10000000000000000000000+1.0i",
        Nearest,
        "5.18E-10000000000000000000001",
        Greater,
    );
    test(
        "1.0E+10000000000000000000000-1.0E-10000000000000000000000i",
        Floor,
        "-5.18E-20000000000000000000001",
        Less,
    );
    test(
        "1.0E+10000000000000000000000-1.0E-10000000000000000000000i",
        Ceiling,
        "-5.16E-20000000000000000000001",
        Greater,
    );
    test(
        "1.0E+10000000000000000000000-1.0E-10000000000000000000000i",
        Down,
        "-5.16E-20000000000000000000001",
        Greater,
    );
    test(
        "1.0E+10000000000000000000000-1.0E-10000000000000000000000i",
        Up,
        "-5.18E-20000000000000000000001",
        Less,
    );
    test(
        "1.0E+10000000000000000000000-1.0E-10000000000000000000000i",
        Nearest,
        "-5.18E-20000000000000000000001",
        Less,
    );
    test(
        "1.0E-10000000000000000000000+1.0E+10000000000000000000000i",
        Floor,
        "0.7fe",
        Less,
    );
    test(
        "1.0E-10000000000000000000000+1.0E+10000000000000000000000i",
        Ceiling,
        "0.8",
        Greater,
    );
    test(
        "1.0E-10000000000000000000000+1.0E+10000000000000000000000i",
        Down,
        "0.7fe",
        Less,
    );
    test(
        "1.0E-10000000000000000000000+1.0E+10000000000000000000000i",
        Up,
        "0.8",
        Greater,
    );
    test(
        "1.0E-10000000000000000000000+1.0E+10000000000000000000000i",
        Nearest,
        "0.8",
        Greater,
    );
    test(
        "-1.0E+10000000000000000000000-1.0E-10000000000000000000000i",
        Floor,
        "-1.0",
        Less,
    );
    test(
        "-1.0E+10000000000000000000000-1.0E-10000000000000000000000i",
        Ceiling,
        "-0.ffc",
        Greater,
    );
    test(
        "-1.0E+10000000000000000000000-1.0E-10000000000000000000000i",
        Down,
        "-0.ffc",
        Greater,
    );
    test(
        "-1.0E+10000000000000000000000-1.0E-10000000000000000000000i",
        Up,
        "-1.0",
        Less,
    );
    test(
        "-1.0E+10000000000000000000000-1.0E-10000000000000000000000i",
        Nearest,
        "-1.0",
        Less,
    );
    test(
        "3.0E-10000000000000000000000+4.0E-10000000000000000000000i",
        Floor,
        "0.4b8",
        Less,
    );
    test(
        "3.0E-10000000000000000000000+4.0E-10000000000000000000000i",
        Ceiling,
        "0.4ba",
        Greater,
    );
    test(
        "3.0E-10000000000000000000000+4.0E-10000000000000000000000i",
        Down,
        "0.4b8",
        Less,
    );
    test(
        "3.0E-10000000000000000000000+4.0E-10000000000000000000000i",
        Up,
        "0.4ba",
        Greater,
    );
    test(
        "3.0E-10000000000000000000000+4.0E-10000000000000000000000i",
        Nearest,
        "0.4ba",
        Greater,
    );
}
