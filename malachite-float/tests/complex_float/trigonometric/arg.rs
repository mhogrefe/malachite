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
use malachite_base::num::trigonometric::traits::{Arg, Atan2};
use malachite_base::oracle_row;
use malachite_base::rounding_modes::RoundingMode::{self, *};
use malachite_float::test_util::generators::{
    complex_float_gen, complex_float_rounding_mode_pair_gen_var_3,
    complex_float_rounding_mode_pair_gen_var_4, complex_float_unsigned_pair_gen_var_3,
    complex_float_unsigned_rounding_mode_triple_gen_var_3,
    complex_float_unsigned_rounding_mode_triple_gen_var_4,
    complex_float_unsigned_rounding_mode_triple_gen_var_5,
    complex_float_unsigned_unsigned_rounding_mode_quadruple_gen_var_1,
    complex_float_unsigned_unsigned_triple_gen_var_1,
};
use malachite_float::{ComparableFloatRef, ComplexFloat};
use std::cmp::Ordering::{self, *};
use std::cmp::max;

#[test]
fn test_arg_prec_round() {
    let test = |s, prec: u64, rm, out: &str, o_out: Ordering| {
        let x = ComplexFloat::from_str(s).unwrap();
        for (y, o) in [x.clone().arg_prec_round(prec, rm), x.arg_prec_round_ref(prec, rm)] {
            assert!(y.is_valid());
            assert_eq!(ComparableFloatRef(&y).to_string(), out);
            assert_eq!(o, o_out);
        }
    };
    test("0.33333333-2.7182818i", 1, Floor, "-2.0#1", Less);
    test("0.33333333-2.7182818i", 1, Ceiling, "-1.0#1", Greater);
    test("0.33333333-2.7182818i", 1, Down, "-1.0#1", Greater);
    test("0.33333333-2.7182818i", 1, Up, "-2.0#1", Less);
    test("0.33333333-2.7182818i", 1, Nearest, "-1.0#1", Greater);
    test("0.33333333-2.7182818i", 20, Floor, "-1.4487801#20", Less);
    test(
        "0.33333333-2.7182818i",
        20,
        Ceiling,
        "-1.4487782#20",
        Greater,
    );
    test("0.33333333-2.7182818i", 20, Down, "-1.4487782#20", Greater);
    test("0.33333333-2.7182818i", 20, Up, "-1.4487801#20", Less);
    test(
        "0.33333333-2.7182818i",
        20,
        Nearest,
        "-1.4487782#20",
        Greater,
    );
    test(
        "0.33333333-2.7182818i",
        100,
        Floor,
        "-1.4487790155914696712147260604722#100",
        Less,
    );
    test(
        "0.33333333-2.7182818i",
        100,
        Ceiling,
        "-1.4487790155914696712147260604706#100",
        Greater,
    );
    test(
        "0.33333333-2.7182818i",
        100,
        Down,
        "-1.4487790155914696712147260604706#100",
        Greater,
    );
    test(
        "0.33333333-2.7182818i",
        100,
        Up,
        "-1.4487790155914696712147260604722#100",
        Less,
    );
    test(
        "0.33333333-2.7182818i",
        100,
        Nearest,
        "-1.4487790155914696712147260604722#100",
        Less,
    );
    test("Infinity+NaN*i", 10, Nearest, "NaN", Equal);
    test("NaN-Infinity*i", 10, Nearest, "NaN", Equal);
    test("NaN", 10, Nearest, "NaN", Equal);
    test("1.0+NaN*i", 10, Nearest, "NaN", Equal);
    test("-Infinity+1.0i", 10, Nearest, "3.1406#10", Less);
    test("-Infinity-1.0i", 10, Nearest, "-3.1406#10", Greater);
    test("Infinity-1.0i", 10, Nearest, "-0.0", Equal);
    test("Infinity+Infinity*i", 10, Nearest, "0.78516#10", Less);
    test("-Infinity-Infinity*i", 10, Nearest, "-2.3555#10", Greater);
    test("-Infinity+Infinity*i", 10, Nearest, "2.3555#10", Less);
    test("2.0-Infinity*i", 10, Nearest, "-1.5703#10", Greater);
    test("0.0", 10, Nearest, "0.0", Equal);
    test("-0.0", 10, Nearest, "3.1406#10", Less);
    test("-0.0i", 10, Nearest, "-0.0", Equal);
    test("-0.0-0.0i", 10, Nearest, "-3.1406#10", Greater);
    test("1.5-0.0i", 10, Nearest, "-0.0", Equal);
    test("1.5", 10, Nearest, "0.0", Equal);
    test("-1.5", 10, Nearest, "3.1406#10", Less);
    test("-1.5-0.0i", 10, Nearest, "-3.1406#10", Greater);
    test("-0.0+1.5i", 10, Nearest, "1.5703#10", Less);
    test("-1.5i", 10, Nearest, "-1.5703#10", Greater);
    test("-Infinity", 10, Nearest, "3.1406#10", Less);
    test("1.0+1.0i", 10, Nearest, "0.78516#10", Less);
    test("-1.0+1.0i", 10, Nearest, "2.3555#10", Less);
    test("NaN", 1, Exact, "NaN", Equal);
    test("1.5", 1, Exact, "0.0", Equal);
    test("0.0", 1, Exact, "0.0", Equal);
}

#[test]
fn test_arg_prec() {
    let test = |s, prec: u64, out: &str, o_out: Ordering| {
        let x = ComplexFloat::from_str(s).unwrap();
        for (y, o) in [x.clone().arg_prec(prec), x.arg_prec_ref(prec)] {
            assert!(y.is_valid());
            assert_eq!(ComparableFloatRef(&y).to_string(), out);
            assert_eq!(o, o_out);
        }
    };
    test("0.33333333-2.7182818i", 1, "-1.0#1", Greater);
    test("0.33333333-2.7182818i", 5, "-1.44#5", Greater);
    test(
        "0.33333333-2.7182818i",
        100,
        "-1.4487790155914696712147260604722#100",
        Less,
    );
    test("Infinity+NaN*i", 10, "NaN", Equal);
    test("NaN-Infinity*i", 10, "NaN", Equal);
    test("NaN", 10, "NaN", Equal);
    test("1.0+NaN*i", 10, "NaN", Equal);
    test("-Infinity+1.0i", 10, "3.1406#10", Less);
    test("-Infinity-1.0i", 10, "-3.1406#10", Greater);
    test("Infinity-1.0i", 10, "-0.0", Equal);
    test("Infinity+Infinity*i", 10, "0.78516#10", Less);
    test("-Infinity-Infinity*i", 10, "-2.3555#10", Greater);
    test("-Infinity+Infinity*i", 10, "2.3555#10", Less);
    test("2.0-Infinity*i", 10, "-1.5703#10", Greater);
    test("0.0", 10, "0.0", Equal);
    test("-0.0", 10, "3.1406#10", Less);
    test("-0.0i", 10, "-0.0", Equal);
    test("-0.0-0.0i", 10, "-3.1406#10", Greater);
    test("1.5-0.0i", 10, "-0.0", Equal);
    test("1.5", 10, "0.0", Equal);
    test("-1.5", 10, "3.1406#10", Less);
    test("-1.5-0.0i", 10, "-3.1406#10", Greater);
    test("-0.0+1.5i", 10, "1.5703#10", Less);
    test("-1.5i", 10, "-1.5703#10", Greater);
    test("-Infinity", 10, "3.1406#10", Less);
    test("1.0+1.0i", 10, "0.78516#10", Less);
    test("-1.0+1.0i", 10, "2.3555#10", Less);
}

#[test]
fn test_arg_round() {
    let test = |s, rm, out: &str, o_out: Ordering| {
        let x = ComplexFloat::from_str(s).unwrap();
        for (y, o) in [x.clone().arg_round(rm), x.arg_round_ref(rm)] {
            assert!(y.is_valid());
            assert_eq!(ComparableFloatRef(&y).to_string(), out);
            assert_eq!(o, o_out);
        }
    };
    test("0.33333333-2.7182818i", Floor, "-1.448779017#27", Less);
    test("0.33333333-2.7182818i", Ceiling, "-1.448779002#27", Greater);
    test("0.33333333-2.7182818i", Down, "-1.448779002#27", Greater);
    test("0.33333333-2.7182818i", Up, "-1.448779017#27", Less);
    test("0.33333333-2.7182818i", Nearest, "-1.448779017#27", Less);
    test("Infinity+NaN*i", Down, "NaN", Equal);
    test("NaN-Infinity*i", Down, "NaN", Equal);
    test("NaN", Down, "NaN", Equal);
    test("1.0+NaN*i", Down, "NaN", Equal);
    test("-Infinity+1.0i", Down, "2.0#1", Less);
    test("-Infinity-1.0i", Down, "-2.0#1", Greater);
    test("Infinity-1.0i", Down, "-0.0", Equal);
    test("Infinity+Infinity*i", Down, "0.50#1", Less);
    test("-Infinity-Infinity*i", Down, "-2.0#1", Greater);
    test("-Infinity+Infinity*i", Down, "2.0#1", Less);
    test("2.0-Infinity*i", Down, "-1.0#1", Greater);
    test("0.0", Down, "0.0", Equal);
    test("-0.0", Down, "2.0#1", Less);
    test("-0.0i", Down, "-0.0", Equal);
    test("-0.0-0.0i", Down, "-2.0#1", Greater);
    test("1.5-0.0i", Down, "-0.0", Equal);
    test("1.5", Down, "0.0", Equal);
    test("-1.5", Down, "3.0#2", Less);
    test("-1.5-0.0i", Down, "-3.0#2", Greater);
    test("-0.0+1.5i", Down, "1.5#2", Less);
    test("-1.5i", Down, "-1.5#2", Greater);
    test("-Infinity", Down, "2.0#1", Less);
    test("1.0+1.0i", Down, "0.50#1", Less);
    test("-1.0+1.0i", Down, "2.0#1", Less);
}

#[test]
#[should_panic]
fn arg_prec_round_fail_1() {
    let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.arg_prec_round(0, Floor);
}

#[test]
#[should_panic]
fn arg_prec_round_ref_fail_1() {
    let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.arg_prec_round_ref(0, Floor);
}

#[test]
#[should_panic]
fn arg_prec_round_fail_2() {
    let x = ComplexFloat::from_str("NaN").unwrap();
    x.arg_prec_round(0, Floor);
}

#[test]
#[should_panic]
fn arg_prec_round_ref_fail_2() {
    let x = ComplexFloat::from_str("NaN").unwrap();
    x.arg_prec_round_ref(0, Floor);
}

#[test]
#[should_panic]
fn arg_prec_round_fail_3() {
    let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.arg_prec_round(100, Exact);
}

#[test]
#[should_panic]
fn arg_prec_round_ref_fail_3() {
    let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.arg_prec_round_ref(100, Exact);
}

#[test]
#[should_panic]
fn arg_prec_fail_1() {
    let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.arg_prec(0);
}

#[test]
#[should_panic]
fn arg_prec_ref_fail_1() {
    let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.arg_prec_ref(0);
}

#[test]
#[should_panic]
fn arg_round_fail_1() {
    let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.arg_round(Exact);
}

#[test]
#[should_panic]
fn arg_round_ref_fail_1() {
    let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.arg_round_ref(Exact);
}

fn arg_prec_round_helper((x, prec, rm): (ComplexFloat, u64, RoundingMode)) {
    let (y, o) = x.arg_prec_round_ref(prec, rm);
    assert!(y.is_valid());
    let (z, p) = x.clone().arg_prec_round(prec, rm);
    assert!(z.is_valid());
    assert_eq!(ComparableFloatRef(&y), ComparableFloatRef(&z));
    assert_eq!(o, p);
    let (z, p) = x.imaginary.atan2_prec_round_ref_ref(&x.real, prec, rm);
    assert_eq!(ComparableFloatRef(&y), ComparableFloatRef(&z));
    assert_eq!(o, p);
    if rm == Nearest {
        let (z, p) = x.arg_prec_ref(prec);
        assert_eq!(ComparableFloatRef(&y), ComparableFloatRef(&z));
        assert_eq!(o, p);
    }
    // - the argument of the conjugate is the opposite
    if !y.is_nan() {
        let (z, p) = (&x).conjugate().arg_prec_round(prec, -rm);
        assert_eq!(ComparableFloatRef(&-&y), ComparableFloatRef(&z));
        assert_eq!(o.reverse(), p);
    }
    // - unaffected by scaling
    let (z, p) = (&x << 5u32).arg_prec_round(prec, rm);
    assert_eq!(ComparableFloatRef(&y), ComparableFloatRef(&z));
    assert_eq!(o, p);
    // - the sign is that of the imaginary part
    if y != 0u32 && !y.is_nan() {
        assert_eq!(y.is_sign_negative(), x.imaginary.is_sign_negative());
    }
}

#[test]
fn arg_prec_round_properties() {
    complex_float_unsigned_rounding_mode_triple_gen_var_3().test_properties(arg_prec_round_helper);
}

fn arg_prec_helper((x, prec): (ComplexFloat, u64)) {
    let (y, o) = x.arg_prec_ref(prec);
    assert!(y.is_valid());
    let (z, p) = x.clone().arg_prec(prec);
    assert!(z.is_valid());
    assert_eq!(ComparableFloatRef(&y), ComparableFloatRef(&z));
    assert_eq!(o, p);
    let (z, p) = x.imaginary.atan2_prec_ref_ref(&x.real, prec);
    assert_eq!(ComparableFloatRef(&y), ComparableFloatRef(&z));
    assert_eq!(o, p);
    // - the argument of the conjugate is the opposite
    if !y.is_nan() {
        let (z, p) = (&x).conjugate().arg_prec(prec);
        assert_eq!(ComparableFloatRef(&-&y), ComparableFloatRef(&z));
        assert_eq!(o.reverse(), p);
    }
    // - unaffected by scaling
    let (z, p) = (&x << 5u32).arg_prec(prec);
    assert_eq!(ComparableFloatRef(&y), ComparableFloatRef(&z));
    assert_eq!(o, p);
    // - the sign is that of the imaginary part
    if y != 0u32 && !y.is_nan() {
        assert_eq!(y.is_sign_negative(), x.imaginary.is_sign_negative());
    }
}

#[test]
fn arg_prec_properties() {
    complex_float_unsigned_pair_gen_var_3().test_properties(arg_prec_helper);
}

fn arg_round_helper((x, rm): (ComplexFloat, RoundingMode)) {
    let (y, o) = x.arg_round_ref(rm);
    assert!(y.is_valid());
    let (z, p) = x.clone().arg_round(rm);
    assert!(z.is_valid());
    assert_eq!(ComparableFloatRef(&y), ComparableFloatRef(&z));
    assert_eq!(o, p);
    let (z, p) = x.imaginary.atan2_round_ref_ref(&x.real, rm);
    assert_eq!(ComparableFloatRef(&y), ComparableFloatRef(&z));
    assert_eq!(o, p);
    let prec = max(x.real.significant_bits(), x.imaginary.significant_bits());
    let (z, p) = x.arg_prec_round_ref(prec, rm);
    assert_eq!(ComparableFloatRef(&y), ComparableFloatRef(&z));
    assert_eq!(o, p);
    if rm == Nearest {
        let (z, p) = x.arg_prec_ref(prec);
        assert_eq!(ComparableFloatRef(&y), ComparableFloatRef(&z));
        assert_eq!(o, p);
    }
    // - the argument of the conjugate is the opposite
    if !y.is_nan() {
        let (z, p) = (&x).conjugate().arg_round(-rm);
        assert_eq!(ComparableFloatRef(&-&y), ComparableFloatRef(&z));
        assert_eq!(o.reverse(), p);
    }
    // - unaffected by scaling
    let (z, p) = (&x << 5u32).arg_round(rm);
    assert_eq!(ComparableFloatRef(&y), ComparableFloatRef(&z));
    assert_eq!(o, p);
    // - the sign is that of the imaginary part
    if y != 0u32 && !y.is_nan() {
        assert_eq!(y.is_sign_negative(), x.imaginary.is_sign_negative());
    }
}

#[test]
fn arg_round_properties() {
    complex_float_rounding_mode_pair_gen_var_3().test_properties(arg_round_helper);
}

#[test]
fn arg_extreme() {
    let test = |s, rm, out: &str, o_out: Ordering| {
        let x = ComplexFloat::from_string_base(16, s).unwrap();
        let (y, o) = x.arg_prec_round_ref(10, rm);
        oracle_row!(
            "azurite",
            "az_complex_float",
            "({:#x}).arg_prec_round_ref(10, {rm}) = ({:#x}, {o:?})",
            malachite_float::ComparableComplexFloatRef(
                &ComplexFloat::from_string_base(16, s).unwrap()
            ),
            ComparableFloatRef(&y)
        );
        assert!(y.is_valid());
        assert_eq!(ComparableFloatRef(&y).to_string_base(16), out);
        assert_eq!(o, o_out);
    };
    test("1.0E+200000000+1.0i", Floor, "f.fcE-200000001", Less);
    test("1.0E+200000000+1.0i", Ceiling, "1.000E-200000000", Greater);
    test("1.0E+200000000+1.0i", Down, "f.fcE-200000001", Less);
    test("1.0E+200000000+1.0i", Up, "1.000E-200000000", Greater);
    test("1.0E+200000000+1.0i", Nearest, "1.000E-200000000", Greater);
    test(
        "1.0E+200000000-1.0E-200000000i",
        Floor,
        "-1.000E-268435456",
        Less,
    );
    test("1.0E+200000000-1.0E-200000000i", Ceiling, "-0.0", Greater);
    test("1.0E+200000000-1.0E-200000000i", Down, "-0.0", Greater);
    test(
        "1.0E+200000000-1.0E-200000000i",
        Up,
        "-1.000E-268435456",
        Less,
    );
    test("1.0E+200000000-1.0E-200000000i", Nearest, "-0.0", Greater);
    test("1.0E-200000000+1.0E+200000000i", Floor, "1.920", Less);
    test("1.0E-200000000+1.0E+200000000i", Ceiling, "1.928", Greater);
    test("1.0E-200000000+1.0E+200000000i", Down, "1.920", Less);
    test("1.0E-200000000+1.0E+200000000i", Up, "1.928", Greater);
    test("1.0E-200000000+1.0E+200000000i", Nearest, "1.920", Less);
    test("-1.0E+200000000+1.0E-200000000i", Floor, "3.24", Less);
    test("-1.0E+200000000+1.0E-200000000i", Ceiling, "3.25", Greater);
    test("-1.0E+200000000+1.0E-200000000i", Down, "3.24", Less);
    test("-1.0E+200000000+1.0E-200000000i", Up, "3.25", Greater);
    test("-1.0E+200000000+1.0E-200000000i", Nearest, "3.24", Less);
    test("1.0E+134217728+1.0E-134217728i", Floor, "0.0", Less);
    test(
        "1.0E+134217728+1.0E-134217728i",
        Ceiling,
        "1.000E-268435456",
        Greater,
    );
    test("1.0E+134217728+1.0E-134217728i", Down, "0.0", Less);
    test(
        "1.0E+134217728+1.0E-134217728i",
        Up,
        "1.000E-268435456",
        Greater,
    );
    test(
        "1.0E+134217728+1.0E-134217728i",
        Nearest,
        "1.000E-268435456",
        Greater,
    );
    test(
        "7.0E+268435455-1.0E-268435456i",
        Floor,
        "-1.000E-268435456",
        Less,
    );
    test("7.0E+268435455-1.0E-268435456i", Ceiling, "-0.0", Greater);
    test("7.0E+268435455-1.0E-268435456i", Down, "-0.0", Greater);
    test(
        "7.0E+268435455-1.0E-268435456i",
        Up,
        "-1.000E-268435456",
        Less,
    );
    test("7.0E+268435455-1.0E-268435456i", Nearest, "-0.0", Greater);
}

#[test]
fn test_arg_with_period_prec_round() {
    let test = |s, u: u64, prec: u64, rm, out: &str, o_out: Ordering| {
        let x = ComplexFloat::from_str(s).unwrap();
        for (y, o) in [
            x.clone().arg_with_period_prec_round(u, prec, rm),
            x.arg_with_period_prec_round_ref(u, prec, rm),
        ] {
            assert!(y.is_valid());
            assert_eq!(ComparableFloatRef(&y).to_string(), out);
            assert_eq!(o, o_out);
        }
    };
    test("0.33333333-2.7182818i", 360, 1, Floor, "-1.3e2#1", Less);
    test("0.33333333-2.7182818i", 360, 1, Ceiling, "-64.0#1", Greater);
    test("0.33333333-2.7182818i", 360, 1, Down, "-64.0#1", Greater);
    test("0.33333333-2.7182818i", 360, 1, Up, "-1.3e2#1", Less);
    test("0.33333333-2.7182818i", 360, 1, Nearest, "-64.0#1", Greater);
    test(
        "0.33333333-2.7182818i",
        360,
        20,
        Floor,
        "-83.009033#20",
        Less,
    );
    test(
        "0.33333333-2.7182818i",
        360,
        20,
        Ceiling,
        "-83.008911#20",
        Greater,
    );
    test(
        "0.33333333-2.7182818i",
        360,
        20,
        Down,
        "-83.008911#20",
        Greater,
    );
    test("0.33333333-2.7182818i", 360, 20, Up, "-83.009033#20", Less);
    test(
        "0.33333333-2.7182818i",
        360,
        20,
        Nearest,
        "-83.008911#20",
        Greater,
    );
    test(
        "0.33333333-2.7182818i",
        360,
        100,
        Floor,
        "-83.008923040509300324395804626893#100",
        Less,
    );
    test(
        "0.33333333-2.7182818i",
        360,
        100,
        Ceiling,
        "-83.008923040509300324395804626792#100",
        Greater,
    );
    test(
        "0.33333333-2.7182818i",
        360,
        100,
        Down,
        "-83.008923040509300324395804626792#100",
        Greater,
    );
    test(
        "0.33333333-2.7182818i",
        360,
        100,
        Up,
        "-83.008923040509300324395804626893#100",
        Less,
    );
    test(
        "0.33333333-2.7182818i",
        360,
        100,
        Nearest,
        "-83.008923040509300324395804626792#100",
        Greater,
    );
    test("Infinity+NaN*i", 360, 10, Nearest, "NaN", Equal);
    test("NaN-Infinity*i", 360, 10, Nearest, "NaN", Equal);
    test("NaN", 360, 10, Nearest, "NaN", Equal);
    test("1.0+NaN*i", 360, 10, Nearest, "NaN", Equal);
    test("-Infinity+1.0i", 360, 10, Nearest, "180.00#10", Equal);
    test("-Infinity-1.0i", 360, 10, Nearest, "-180.00#10", Equal);
    test("Infinity-1.0i", 360, 10, Nearest, "-0.0", Equal);
    test("Infinity+Infinity*i", 360, 10, Nearest, "45.000#10", Equal);
    test(
        "-Infinity-Infinity*i",
        360,
        10,
        Nearest,
        "-135.00#10",
        Equal,
    );
    test("-Infinity+Infinity*i", 360, 10, Nearest, "135.00#10", Equal);
    test("2.0-Infinity*i", 360, 10, Nearest, "-90.000#10", Equal);
    test("0.0", 360, 10, Nearest, "0.0", Equal);
    test("-0.0", 360, 10, Nearest, "180.00#10", Equal);
    test("-0.0i", 360, 10, Nearest, "-0.0", Equal);
    test("-0.0-0.0i", 360, 10, Nearest, "-180.00#10", Equal);
    test("1.5-0.0i", 360, 10, Nearest, "-0.0", Equal);
    test("1.5", 360, 10, Nearest, "0.0", Equal);
    test("-1.5", 360, 10, Nearest, "180.00#10", Equal);
    test("-1.5-0.0i", 360, 10, Nearest, "-180.00#10", Equal);
    test("-0.0+1.5i", 360, 10, Nearest, "90.000#10", Equal);
    test("-1.5i", 360, 10, Nearest, "-90.000#10", Equal);
    test("-Infinity", 360, 10, Nearest, "180.00#10", Equal);
    test("1.0+1.0i", 360, 10, Nearest, "45.000#10", Equal);
    test("-1.0+1.0i", 360, 10, Nearest, "135.00#10", Equal);
    test("NaN", 360, 1, Exact, "NaN", Equal);
    test("1.5", 360, 1, Exact, "0.0", Equal);
    test("0.0", 360, 1, Exact, "0.0", Equal);
    test("0.33333333-2.7182818i", 7, 1, Floor, "-2.0#1", Less);
    test("0.33333333-2.7182818i", 7, 1, Ceiling, "-1.0#1", Greater);
    test("0.33333333-2.7182818i", 7, 1, Down, "-1.0#1", Greater);
    test("0.33333333-2.7182818i", 7, 1, Up, "-2.0#1", Less);
    test("0.33333333-2.7182818i", 7, 1, Nearest, "-2.0#1", Less);
    test("0.33333333-2.7182818i", 7, 20, Floor, "-1.6140633#20", Less);
    test(
        "0.33333333-2.7182818i",
        7,
        20,
        Ceiling,
        "-1.6140614#20",
        Greater,
    );
    test(
        "0.33333333-2.7182818i",
        7,
        20,
        Down,
        "-1.6140614#20",
        Greater,
    );
    test("0.33333333-2.7182818i", 7, 20, Up, "-1.6140633#20", Less);
    test(
        "0.33333333-2.7182818i",
        7,
        20,
        Nearest,
        "-1.6140633#20",
        Less,
    );
    test(
        "0.33333333-2.7182818i",
        7,
        100,
        Floor,
        "-1.6140623924543475063076962010767#100",
        Less,
    );
    test(
        "0.33333333-2.7182818i",
        7,
        100,
        Ceiling,
        "-1.6140623924543475063076962010751#100",
        Greater,
    );
    test(
        "0.33333333-2.7182818i",
        7,
        100,
        Down,
        "-1.6140623924543475063076962010751#100",
        Greater,
    );
    test(
        "0.33333333-2.7182818i",
        7,
        100,
        Up,
        "-1.6140623924543475063076962010767#100",
        Less,
    );
    test(
        "0.33333333-2.7182818i",
        7,
        100,
        Nearest,
        "-1.6140623924543475063076962010767#100",
        Less,
    );
    test("Infinity+NaN*i", 7, 10, Nearest, "NaN", Equal);
    test("NaN-Infinity*i", 7, 10, Nearest, "NaN", Equal);
    test("NaN", 7, 10, Nearest, "NaN", Equal);
    test("1.0+NaN*i", 7, 10, Nearest, "NaN", Equal);
    test("-Infinity+1.0i", 7, 10, Nearest, "3.5000#10", Equal);
    test("-Infinity-1.0i", 7, 10, Nearest, "-3.5000#10", Equal);
    test("Infinity-1.0i", 7, 10, Nearest, "-0.0", Equal);
    test("Infinity+Infinity*i", 7, 10, Nearest, "0.87500#10", Equal);
    test("-Infinity-Infinity*i", 7, 10, Nearest, "-2.6250#10", Equal);
    test("-Infinity+Infinity*i", 7, 10, Nearest, "2.6250#10", Equal);
    test("2.0-Infinity*i", 7, 10, Nearest, "-1.7500#10", Equal);
    test("0.0", 7, 10, Nearest, "0.0", Equal);
    test("-0.0", 7, 10, Nearest, "3.5000#10", Equal);
    test("-0.0i", 7, 10, Nearest, "-0.0", Equal);
    test("-0.0-0.0i", 7, 10, Nearest, "-3.5000#10", Equal);
    test("1.5-0.0i", 7, 10, Nearest, "-0.0", Equal);
    test("1.5", 7, 10, Nearest, "0.0", Equal);
    test("-1.5", 7, 10, Nearest, "3.5000#10", Equal);
    test("-1.5-0.0i", 7, 10, Nearest, "-3.5000#10", Equal);
    test("-0.0+1.5i", 7, 10, Nearest, "1.7500#10", Equal);
    test("-1.5i", 7, 10, Nearest, "-1.7500#10", Equal);
    test("-Infinity", 7, 10, Nearest, "3.5000#10", Equal);
    test("1.0+1.0i", 7, 10, Nearest, "0.87500#10", Equal);
    test("-1.0+1.0i", 7, 10, Nearest, "2.6250#10", Equal);
    test("NaN", 7, 1, Exact, "NaN", Equal);
    test("1.5", 7, 1, Exact, "0.0", Equal);
    test("0.0", 7, 1, Exact, "0.0", Equal);
    test("0.33333333-2.7182818i", 0, 10, Exact, "-0.0", Equal);
    test("-1.5", 0, 10, Exact, "0.0", Equal);
    test("NaN", 0, 10, Exact, "NaN", Equal);
    test("1.0+1.0i", 360, 10, Exact, "45.000#10", Equal);
    test("-Infinity+Infinity*i", 360, 8, Exact, "135.0#8", Equal);
}

#[test]
fn test_arg_with_period_prec() {
    let test = |s, u: u64, prec: u64, out: &str, o_out: Ordering| {
        let x = ComplexFloat::from_str(s).unwrap();
        for (y, o) in [x.clone().arg_with_period_prec(u, prec), x.arg_with_period_prec_ref(u, prec)]
        {
            assert!(y.is_valid());
            assert_eq!(ComparableFloatRef(&y).to_string(), out);
            assert_eq!(o, o_out);
        }
    };
    test("0.33333333-2.7182818i", 360, 1, "-64.0#1", Greater);
    test("0.33333333-2.7182818i", 360, 5, "-84.0#5", Less);
    test(
        "0.33333333-2.7182818i",
        360,
        100,
        "-83.008923040509300324395804626792#100",
        Greater,
    );
    test("Infinity+NaN*i", 360, 10, "NaN", Equal);
    test("NaN-Infinity*i", 360, 10, "NaN", Equal);
    test("NaN", 360, 10, "NaN", Equal);
    test("1.0+NaN*i", 360, 10, "NaN", Equal);
    test("-Infinity+1.0i", 360, 10, "180.00#10", Equal);
    test("-Infinity-1.0i", 360, 10, "-180.00#10", Equal);
    test("Infinity-1.0i", 360, 10, "-0.0", Equal);
    test("Infinity+Infinity*i", 360, 10, "45.000#10", Equal);
    test("-Infinity-Infinity*i", 360, 10, "-135.00#10", Equal);
    test("-Infinity+Infinity*i", 360, 10, "135.00#10", Equal);
    test("2.0-Infinity*i", 360, 10, "-90.000#10", Equal);
    test("0.0", 360, 10, "0.0", Equal);
    test("-0.0", 360, 10, "180.00#10", Equal);
    test("-0.0i", 360, 10, "-0.0", Equal);
    test("-0.0-0.0i", 360, 10, "-180.00#10", Equal);
    test("1.5-0.0i", 360, 10, "-0.0", Equal);
    test("1.5", 360, 10, "0.0", Equal);
    test("-1.5", 360, 10, "180.00#10", Equal);
    test("-1.5-0.0i", 360, 10, "-180.00#10", Equal);
    test("-0.0+1.5i", 360, 10, "90.000#10", Equal);
    test("-1.5i", 360, 10, "-90.000#10", Equal);
    test("-Infinity", 360, 10, "180.00#10", Equal);
    test("1.0+1.0i", 360, 10, "45.000#10", Equal);
    test("-1.0+1.0i", 360, 10, "135.00#10", Equal);
    test("0.33333333-2.7182818i", 7, 1, "-2.0#1", Less);
    test("0.33333333-2.7182818i", 7, 5, "-1.62#5", Less);
    test(
        "0.33333333-2.7182818i",
        7,
        100,
        "-1.6140623924543475063076962010767#100",
        Less,
    );
    test("Infinity+NaN*i", 7, 10, "NaN", Equal);
    test("NaN-Infinity*i", 7, 10, "NaN", Equal);
    test("NaN", 7, 10, "NaN", Equal);
    test("1.0+NaN*i", 7, 10, "NaN", Equal);
    test("-Infinity+1.0i", 7, 10, "3.5000#10", Equal);
    test("-Infinity-1.0i", 7, 10, "-3.5000#10", Equal);
    test("Infinity-1.0i", 7, 10, "-0.0", Equal);
    test("Infinity+Infinity*i", 7, 10, "0.87500#10", Equal);
    test("-Infinity-Infinity*i", 7, 10, "-2.6250#10", Equal);
    test("-Infinity+Infinity*i", 7, 10, "2.6250#10", Equal);
    test("2.0-Infinity*i", 7, 10, "-1.7500#10", Equal);
    test("0.0", 7, 10, "0.0", Equal);
    test("-0.0", 7, 10, "3.5000#10", Equal);
    test("-0.0i", 7, 10, "-0.0", Equal);
    test("-0.0-0.0i", 7, 10, "-3.5000#10", Equal);
    test("1.5-0.0i", 7, 10, "-0.0", Equal);
    test("1.5", 7, 10, "0.0", Equal);
    test("-1.5", 7, 10, "3.5000#10", Equal);
    test("-1.5-0.0i", 7, 10, "-3.5000#10", Equal);
    test("-0.0+1.5i", 7, 10, "1.7500#10", Equal);
    test("-1.5i", 7, 10, "-1.7500#10", Equal);
    test("-Infinity", 7, 10, "3.5000#10", Equal);
    test("1.0+1.0i", 7, 10, "0.87500#10", Equal);
    test("-1.0+1.0i", 7, 10, "2.6250#10", Equal);
    test("0.33333333-2.7182818i", 0, 10, "-0.0", Equal);
    test("-1.5", 0, 10, "0.0", Equal);
    test("NaN", 0, 10, "NaN", Equal);
}

#[test]
fn test_arg_with_period_round() {
    let test = |s, u: u64, rm, out: &str, o_out: Ordering| {
        let x = ComplexFloat::from_str(s).unwrap();
        for (y, o) in [x.clone().arg_with_period_round(u, rm), x.arg_with_period_round_ref(u, rm)] {
            assert!(y.is_valid());
            assert_eq!(ComparableFloatRef(&y).to_string(), out);
            assert_eq!(o, o_out);
        }
    };
    test("0.33333333-2.7182818i", 360, Floor, "-83.00892353#27", Less);
    test(
        "0.33333333-2.7182818i",
        360,
        Ceiling,
        "-83.00892258#27",
        Greater,
    );
    test(
        "0.33333333-2.7182818i",
        360,
        Down,
        "-83.00892258#27",
        Greater,
    );
    test("0.33333333-2.7182818i", 360, Up, "-83.00892353#27", Less);
    test(
        "0.33333333-2.7182818i",
        360,
        Nearest,
        "-83.00892258#27",
        Greater,
    );
    test("Infinity+NaN*i", 360, Down, "NaN", Equal);
    test("NaN-Infinity*i", 360, Down, "NaN", Equal);
    test("NaN", 360, Down, "NaN", Equal);
    test("1.0+NaN*i", 360, Down, "NaN", Equal);
    test("-Infinity+1.0i", 360, Down, "1.3e2#1", Less);
    test("-Infinity-1.0i", 360, Down, "-1.3e2#1", Greater);
    test("Infinity-1.0i", 360, Down, "-0.0", Equal);
    test("Infinity+Infinity*i", 360, Down, "32.0#1", Less);
    test("-Infinity-Infinity*i", 360, Down, "-1.3e2#1", Greater);
    test("-Infinity+Infinity*i", 360, Down, "1.3e2#1", Less);
    test("2.0-Infinity*i", 360, Down, "-64.0#1", Greater);
    test("0.0", 360, Down, "0.0", Equal);
    test("-0.0", 360, Down, "1.3e2#1", Less);
    test("-0.0i", 360, Down, "-0.0", Equal);
    test("-0.0-0.0i", 360, Down, "-1.3e2#1", Greater);
    test("1.5-0.0i", 360, Down, "-0.0", Equal);
    test("1.5", 360, Down, "0.0", Equal);
    test("-1.5", 360, Down, "1.3e2#2", Less);
    test("-1.5-0.0i", 360, Down, "-1.3e2#2", Greater);
    test("-0.0+1.5i", 360, Down, "64.0#2", Less);
    test("-1.5i", 360, Down, "-64.0#2", Greater);
    test("-Infinity", 360, Down, "1.3e2#1", Less);
    test("1.0+1.0i", 360, Down, "32.0#1", Less);
    test("-1.0+1.0i", 360, Down, "1.3e2#1", Less);
    test("0.33333333-2.7182818i", 7, Floor, "-1.614062399#27", Less);
    test(
        "0.33333333-2.7182818i",
        7,
        Ceiling,
        "-1.614062384#27",
        Greater,
    );
    test("0.33333333-2.7182818i", 7, Down, "-1.614062384#27", Greater);
    test("0.33333333-2.7182818i", 7, Up, "-1.614062399#27", Less);
    test("0.33333333-2.7182818i", 7, Nearest, "-1.614062399#27", Less);
    test("Infinity+NaN*i", 7, Down, "NaN", Equal);
    test("NaN-Infinity*i", 7, Down, "NaN", Equal);
    test("NaN", 7, Down, "NaN", Equal);
    test("1.0+NaN*i", 7, Down, "NaN", Equal);
    test("-Infinity+1.0i", 7, Down, "2.0#1", Less);
    test("-Infinity-1.0i", 7, Down, "-2.0#1", Greater);
    test("Infinity-1.0i", 7, Down, "-0.0", Equal);
    test("Infinity+Infinity*i", 7, Down, "0.50#1", Less);
    test("-Infinity-Infinity*i", 7, Down, "-2.0#1", Greater);
    test("-Infinity+Infinity*i", 7, Down, "2.0#1", Less);
    test("2.0-Infinity*i", 7, Down, "-1.0#1", Greater);
    test("0.0", 7, Down, "0.0", Equal);
    test("-0.0", 7, Down, "2.0#1", Less);
    test("-0.0i", 7, Down, "-0.0", Equal);
    test("-0.0-0.0i", 7, Down, "-2.0#1", Greater);
    test("1.5-0.0i", 7, Down, "-0.0", Equal);
    test("1.5", 7, Down, "0.0", Equal);
    test("-1.5", 7, Down, "3.0#2", Less);
    test("-1.5-0.0i", 7, Down, "-3.0#2", Greater);
    test("-0.0+1.5i", 7, Down, "1.5#2", Less);
    test("-1.5i", 7, Down, "-1.5#2", Greater);
    test("-Infinity", 7, Down, "2.0#1", Less);
    test("1.0+1.0i", 7, Down, "0.50#1", Less);
    test("-1.0+1.0i", 7, Down, "2.0#1", Less);
    test("0.33333333-2.7182818i", 0, Exact, "-0.0", Equal);
    test("-1.5", 0, Exact, "0.0", Equal);
    test("NaN", 0, Exact, "NaN", Equal);
}

#[test]
#[should_panic]
fn arg_with_period_prec_round_fail_1() {
    let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.arg_with_period_prec_round(360, 0, Floor);
}

#[test]
#[should_panic]
fn arg_with_period_prec_round_ref_fail_1() {
    let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.arg_with_period_prec_round_ref(360, 0, Floor);
}

#[test]
#[should_panic]
fn arg_with_period_prec_round_fail_2() {
    let x = ComplexFloat::from_str("NaN").unwrap();
    x.arg_with_period_prec_round(360, 0, Floor);
}

#[test]
#[should_panic]
fn arg_with_period_prec_round_ref_fail_2() {
    let x = ComplexFloat::from_str("NaN").unwrap();
    x.arg_with_period_prec_round_ref(360, 0, Floor);
}

#[test]
#[should_panic]
fn arg_with_period_prec_round_fail_3() {
    let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.arg_with_period_prec_round(360, 100, Exact);
}

#[test]
#[should_panic]
fn arg_with_period_prec_round_ref_fail_3() {
    let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.arg_with_period_prec_round_ref(360, 100, Exact);
}

#[test]
#[should_panic]
fn arg_with_period_prec_fail_1() {
    let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.arg_with_period_prec(360, 0);
}

#[test]
#[should_panic]
fn arg_with_period_prec_ref_fail_1() {
    let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.arg_with_period_prec_ref(360, 0);
}

#[test]
#[should_panic]
fn arg_with_period_round_fail_1() {
    let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.arg_with_period_round(360, Exact);
}

#[test]
#[should_panic]
fn arg_with_period_round_ref_fail_1() {
    let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.arg_with_period_round_ref(360, Exact);
}

fn arg_with_period_prec_round_helper((x, u, prec, rm): (ComplexFloat, u64, u64, RoundingMode)) {
    let (y, o) = x.arg_with_period_prec_round_ref(u, prec, rm);
    assert!(y.is_valid());
    let (z, p) = x.clone().arg_with_period_prec_round(u, prec, rm);
    assert!(z.is_valid());
    assert_eq!(ComparableFloatRef(&y), ComparableFloatRef(&z));
    assert_eq!(o, p);
    let (z, p) = x
        .imaginary
        .atan2_with_period_prec_round_ref_ref(&x.real, u, prec, rm);
    assert_eq!(ComparableFloatRef(&y), ComparableFloatRef(&z));
    assert_eq!(o, p);
    if rm == Nearest {
        let (z, p) = x.arg_with_period_prec_ref(u, prec);
        assert_eq!(ComparableFloatRef(&y), ComparableFloatRef(&z));
        assert_eq!(o, p);
    }
    // - the argument of the conjugate is the opposite
    if !y.is_nan() {
        let (z, p) = (&x).conjugate().arg_with_period_prec_round(u, prec, -rm);
        assert_eq!(ComparableFloatRef(&-&y), ComparableFloatRef(&z));
        assert_eq!(o.reverse(), p);
    }
    // - unaffected by scaling
    let (z, p) = (&x << 5u32).arg_with_period_prec_round(u, prec, rm);
    assert_eq!(ComparableFloatRef(&y), ComparableFloatRef(&z));
    assert_eq!(o, p);
    // - the sign is that of the imaginary part
    if y != 0u32 && !y.is_nan() {
        assert_eq!(y.is_sign_negative(), x.imaginary.is_sign_negative());
    }
}

#[test]
fn arg_with_period_prec_round_properties() {
    complex_float_unsigned_unsigned_rounding_mode_quadruple_gen_var_1()
        .test_properties(arg_with_period_prec_round_helper);
}

fn arg_with_period_prec_helper((x, u, prec): (ComplexFloat, u64, u64)) {
    let (y, o) = x.arg_with_period_prec_ref(u, prec);
    assert!(y.is_valid());
    let (z, p) = x.clone().arg_with_period_prec(u, prec);
    assert!(z.is_valid());
    assert_eq!(ComparableFloatRef(&y), ComparableFloatRef(&z));
    assert_eq!(o, p);
    let (z, p) = x.imaginary.atan2_with_period_prec_ref_ref(&x.real, u, prec);
    assert_eq!(ComparableFloatRef(&y), ComparableFloatRef(&z));
    assert_eq!(o, p);
    // - the argument of the conjugate is the opposite
    if !y.is_nan() {
        let (z, p) = (&x).conjugate().arg_with_period_prec(u, prec);
        assert_eq!(ComparableFloatRef(&-&y), ComparableFloatRef(&z));
        assert_eq!(o.reverse(), p);
    }
    // - unaffected by scaling
    let (z, p) = (&x << 5u32).arg_with_period_prec(u, prec);
    assert_eq!(ComparableFloatRef(&y), ComparableFloatRef(&z));
    assert_eq!(o, p);
    // - the sign is that of the imaginary part
    if y != 0u32 && !y.is_nan() {
        assert_eq!(y.is_sign_negative(), x.imaginary.is_sign_negative());
    }
}

#[test]
fn arg_with_period_prec_properties() {
    complex_float_unsigned_unsigned_triple_gen_var_1().test_properties(arg_with_period_prec_helper);
}

fn arg_with_period_round_helper((x, u, rm): (ComplexFloat, u64, RoundingMode)) {
    let (y, o) = x.arg_with_period_round_ref(u, rm);
    assert!(y.is_valid());
    let (z, p) = x.clone().arg_with_period_round(u, rm);
    assert!(z.is_valid());
    assert_eq!(ComparableFloatRef(&y), ComparableFloatRef(&z));
    assert_eq!(o, p);
    let (z, p) = x.imaginary.atan2_with_period_round_ref_ref(&x.real, u, rm);
    assert_eq!(ComparableFloatRef(&y), ComparableFloatRef(&z));
    assert_eq!(o, p);
    let prec = max(x.real.significant_bits(), x.imaginary.significant_bits());
    let (z, p) = x.arg_with_period_prec_round_ref(u, prec, rm);
    assert_eq!(ComparableFloatRef(&y), ComparableFloatRef(&z));
    assert_eq!(o, p);
    if rm == Nearest {
        let (z, p) = x.arg_with_period_prec_ref(u, prec);
        assert_eq!(ComparableFloatRef(&y), ComparableFloatRef(&z));
        assert_eq!(o, p);
    }
    // - the argument of the conjugate is the opposite
    if !y.is_nan() {
        let (z, p) = (&x).conjugate().arg_with_period_round(u, -rm);
        assert_eq!(ComparableFloatRef(&-&y), ComparableFloatRef(&z));
        assert_eq!(o.reverse(), p);
    }
    // - unaffected by scaling
    let (z, p) = (&x << 5u32).arg_with_period_round(u, rm);
    assert_eq!(ComparableFloatRef(&y), ComparableFloatRef(&z));
    assert_eq!(o, p);
    // - the sign is that of the imaginary part
    if y != 0u32 && !y.is_nan() {
        assert_eq!(y.is_sign_negative(), x.imaginary.is_sign_negative());
    }
}

#[test]
fn arg_with_period_round_properties() {
    complex_float_unsigned_rounding_mode_triple_gen_var_5()
        .test_properties(arg_with_period_round_helper);
}

#[test]
fn arg_with_period_extreme() {
    let test = |s, rm, out: &str, o_out: Ordering| {
        let x = ComplexFloat::from_string_base(16, s).unwrap();
        let (y, o) = x.arg_with_period_prec_round_ref(360, 10, rm);
        assert!(y.is_valid());
        assert_eq!(ComparableFloatRef(&y).to_string_base(16), out);
        assert_eq!(o, o_out);
    };
    test("1.0E+200000000+1.0i", Floor, "3.94E-199999999", Less);
    test("1.0E+200000000+1.0i", Ceiling, "3.95E-199999999", Greater);
    test("1.0E+200000000+1.0i", Down, "3.94E-199999999", Less);
    test("1.0E+200000000+1.0i", Up, "3.95E-199999999", Greater);
    test("1.0E+200000000+1.0i", Nearest, "3.95E-199999999", Greater);
    test(
        "1.0E+200000000-1.0E-200000000i",
        Floor,
        "-1.000E-268435456",
        Less,
    );
    test("1.0E+200000000-1.0E-200000000i", Ceiling, "-0.0", Greater);
    test("1.0E+200000000-1.0E-200000000i", Down, "-0.0", Greater);
    test(
        "1.0E+200000000-1.0E-200000000i",
        Up,
        "-1.000E-268435456",
        Less,
    );
    test("1.0E+200000000-1.0E-200000000i", Nearest, "-0.0", Greater);
    test("1.0E-200000000+1.0E+200000000i", Floor, "59.e", Less);
    test("1.0E-200000000+1.0E+200000000i", Ceiling, "5a.0", Greater);
    test("1.0E-200000000+1.0E+200000000i", Down, "59.e", Less);
    test("1.0E-200000000+1.0E+200000000i", Up, "5a.0", Greater);
    test("1.0E-200000000+1.0E+200000000i", Nearest, "5a.0", Greater);
    test("-1.0E+200000000+1.0E-200000000i", Floor, "b3.c", Less);
    test("-1.0E+200000000+1.0E-200000000i", Ceiling, "b4.0", Greater);
    test("-1.0E+200000000+1.0E-200000000i", Down, "b3.c", Less);
    test("-1.0E+200000000+1.0E-200000000i", Up, "b4.0", Greater);
    test("-1.0E+200000000+1.0E-200000000i", Nearest, "b4.0", Greater);
    test(
        "1.0E+134217728+1.0E-134217728i",
        Floor,
        "3.94E-268435455",
        Less,
    );
    test(
        "1.0E+134217728+1.0E-134217728i",
        Ceiling,
        "3.95E-268435455",
        Greater,
    );
    test(
        "1.0E+134217728+1.0E-134217728i",
        Down,
        "3.94E-268435455",
        Less,
    );
    test(
        "1.0E+134217728+1.0E-134217728i",
        Up,
        "3.95E-268435455",
        Greater,
    );
    test(
        "1.0E+134217728+1.0E-134217728i",
        Nearest,
        "3.95E-268435455",
        Greater,
    );
    test(
        "7.0E+268435455-1.0E-268435456i",
        Floor,
        "-1.000E-268435456",
        Less,
    );
    test("7.0E+268435455-1.0E-268435456i", Ceiling, "-0.0", Greater);
    test("7.0E+268435455-1.0E-268435456i", Down, "-0.0", Greater);
    test(
        "7.0E+268435455-1.0E-268435456i",
        Up,
        "-1.000E-268435456",
        Less,
    );
    test("7.0E+268435455-1.0E-268435456i", Nearest, "-0.0", Greater);
}

#[test]
fn test_arg_pi_prec_round() {
    let test = |s, prec: u64, rm, out: &str, o_out: Ordering| {
        let x = ComplexFloat::from_str(s).unwrap();
        for (y, o) in [x.clone().arg_pi_prec_round(prec, rm), x.arg_pi_prec_round_ref(prec, rm)] {
            assert!(y.is_valid());
            assert_eq!(ComparableFloatRef(&y).to_string(), out);
            assert_eq!(o, o_out);
        }
    };
    test("0.33333333-2.7182818i", 1, Floor, "-0.50#1", Less);
    test("0.33333333-2.7182818i", 1, Ceiling, "-0.25#1", Greater);
    test("0.33333333-2.7182818i", 1, Down, "-0.25#1", Greater);
    test("0.33333333-2.7182818i", 1, Up, "-0.50#1", Less);
    test("0.33333333-2.7182818i", 1, Nearest, "-0.50#1", Less);
    test("0.33333333-2.7182818i", 20, Floor, "-0.46116114#20", Less);
    test(
        "0.33333333-2.7182818i",
        20,
        Ceiling,
        "-0.46116066#20",
        Greater,
    );
    test("0.33333333-2.7182818i", 20, Down, "-0.46116066#20", Greater);
    test("0.33333333-2.7182818i", 20, Up, "-0.46116114#20", Less);
    test(
        "0.33333333-2.7182818i",
        20,
        Nearest,
        "-0.46116066#20",
        Greater,
    );
    test(
        "0.33333333-2.7182818i",
        100,
        Floor,
        "-0.46116068355838500180219891459363#100",
        Less,
    );
    test(
        "0.33333333-2.7182818i",
        100,
        Ceiling,
        "-0.46116068355838500180219891459324#100",
        Greater,
    );
    test(
        "0.33333333-2.7182818i",
        100,
        Down,
        "-0.46116068355838500180219891459324#100",
        Greater,
    );
    test(
        "0.33333333-2.7182818i",
        100,
        Up,
        "-0.46116068355838500180219891459363#100",
        Less,
    );
    test(
        "0.33333333-2.7182818i",
        100,
        Nearest,
        "-0.46116068355838500180219891459324#100",
        Greater,
    );
    test("Infinity+NaN*i", 10, Nearest, "NaN", Equal);
    test("NaN-Infinity*i", 10, Nearest, "NaN", Equal);
    test("NaN", 10, Nearest, "NaN", Equal);
    test("1.0+NaN*i", 10, Nearest, "NaN", Equal);
    test("-Infinity+1.0i", 10, Nearest, "1.0000#10", Equal);
    test("-Infinity-1.0i", 10, Nearest, "-1.0000#10", Equal);
    test("Infinity-1.0i", 10, Nearest, "-0.0", Equal);
    test("Infinity+Infinity*i", 10, Nearest, "0.25000#10", Equal);
    test("-Infinity-Infinity*i", 10, Nearest, "-0.75000#10", Equal);
    test("-Infinity+Infinity*i", 10, Nearest, "0.75000#10", Equal);
    test("2.0-Infinity*i", 10, Nearest, "-0.50000#10", Equal);
    test("0.0", 10, Nearest, "0.0", Equal);
    test("-0.0", 10, Nearest, "1.0000#10", Equal);
    test("-0.0i", 10, Nearest, "-0.0", Equal);
    test("-0.0-0.0i", 10, Nearest, "-1.0000#10", Equal);
    test("1.5-0.0i", 10, Nearest, "-0.0", Equal);
    test("1.5", 10, Nearest, "0.0", Equal);
    test("-1.5", 10, Nearest, "1.0000#10", Equal);
    test("-1.5-0.0i", 10, Nearest, "-1.0000#10", Equal);
    test("-0.0+1.5i", 10, Nearest, "0.50000#10", Equal);
    test("-1.5i", 10, Nearest, "-0.50000#10", Equal);
    test("-Infinity", 10, Nearest, "1.0000#10", Equal);
    test("1.0+1.0i", 10, Nearest, "0.25000#10", Equal);
    test("-1.0+1.0i", 10, Nearest, "0.75000#10", Equal);
    test("NaN", 1, Exact, "NaN", Equal);
    test("1.5", 1, Exact, "0.0", Equal);
    test("0.0", 1, Exact, "0.0", Equal);
    test("-1.0+1.0i", 2, Exact, "0.75#2", Equal);
    test("-1.5", 1, Exact, "1.0#1", Equal);
}

#[test]
fn test_arg_pi_prec() {
    let test = |s, prec: u64, out: &str, o_out: Ordering| {
        let x = ComplexFloat::from_str(s).unwrap();
        for (y, o) in [x.clone().arg_pi_prec(prec), x.arg_pi_prec_ref(prec)] {
            assert!(y.is_valid());
            assert_eq!(ComparableFloatRef(&y).to_string(), out);
            assert_eq!(o, o_out);
        }
    };
    test("0.33333333-2.7182818i", 1, "-0.50#1", Less);
    test("0.33333333-2.7182818i", 5, "-0.469#5", Less);
    test(
        "0.33333333-2.7182818i",
        100,
        "-0.46116068355838500180219891459324#100",
        Greater,
    );
    test("Infinity+NaN*i", 10, "NaN", Equal);
    test("NaN-Infinity*i", 10, "NaN", Equal);
    test("NaN", 10, "NaN", Equal);
    test("1.0+NaN*i", 10, "NaN", Equal);
    test("-Infinity+1.0i", 10, "1.0000#10", Equal);
    test("-Infinity-1.0i", 10, "-1.0000#10", Equal);
    test("Infinity-1.0i", 10, "-0.0", Equal);
    test("Infinity+Infinity*i", 10, "0.25000#10", Equal);
    test("-Infinity-Infinity*i", 10, "-0.75000#10", Equal);
    test("-Infinity+Infinity*i", 10, "0.75000#10", Equal);
    test("2.0-Infinity*i", 10, "-0.50000#10", Equal);
    test("0.0", 10, "0.0", Equal);
    test("-0.0", 10, "1.0000#10", Equal);
    test("-0.0i", 10, "-0.0", Equal);
    test("-0.0-0.0i", 10, "-1.0000#10", Equal);
    test("1.5-0.0i", 10, "-0.0", Equal);
    test("1.5", 10, "0.0", Equal);
    test("-1.5", 10, "1.0000#10", Equal);
    test("-1.5-0.0i", 10, "-1.0000#10", Equal);
    test("-0.0+1.5i", 10, "0.50000#10", Equal);
    test("-1.5i", 10, "-0.50000#10", Equal);
    test("-Infinity", 10, "1.0000#10", Equal);
    test("1.0+1.0i", 10, "0.25000#10", Equal);
    test("-1.0+1.0i", 10, "0.75000#10", Equal);
    test("-1.0+1.0i", 1, "1.0#1", Greater);
}

#[test]
fn test_arg_pi_round() {
    let test = |s, rm, out: &str, o_out: Ordering| {
        let x = ComplexFloat::from_str(s).unwrap();
        for (y, o) in [x.clone().arg_pi_round(rm), x.arg_pi_round_ref(rm)] {
            assert!(y.is_valid());
            assert_eq!(ComparableFloatRef(&y).to_string(), out);
            assert_eq!(o, o_out);
        }
    };
    test("0.33333333-2.7182818i", Floor, "-0.4611606859#27", Less);
    test(
        "0.33333333-2.7182818i",
        Ceiling,
        "-0.4611606821#27",
        Greater,
    );
    test("0.33333333-2.7182818i", Down, "-0.4611606821#27", Greater);
    test("0.33333333-2.7182818i", Up, "-0.4611606859#27", Less);
    test(
        "0.33333333-2.7182818i",
        Nearest,
        "-0.4611606821#27",
        Greater,
    );
    test("Infinity+NaN*i", Down, "NaN", Equal);
    test("NaN-Infinity*i", Down, "NaN", Equal);
    test("NaN", Down, "NaN", Equal);
    test("1.0+NaN*i", Down, "NaN", Equal);
    test("-Infinity+1.0i", Down, "1.0#1", Equal);
    test("-Infinity-1.0i", Down, "-1.0#1", Equal);
    test("Infinity-1.0i", Down, "-0.0", Equal);
    test("Infinity+Infinity*i", Down, "0.25#1", Equal);
    test("-Infinity-Infinity*i", Down, "-0.50#1", Greater);
    test("-Infinity+Infinity*i", Down, "0.50#1", Less);
    test("2.0-Infinity*i", Down, "-0.50#1", Equal);
    test("0.0", Down, "0.0", Equal);
    test("-0.0", Down, "1.0#1", Equal);
    test("-0.0i", Down, "-0.0", Equal);
    test("-0.0-0.0i", Down, "-1.0#1", Equal);
    test("1.5-0.0i", Down, "-0.0", Equal);
    test("1.5", Down, "0.0", Equal);
    test("-1.5", Down, "1.0#2", Equal);
    test("-1.5-0.0i", Down, "-1.0#2", Equal);
    test("-0.0+1.5i", Down, "0.50#2", Equal);
    test("-1.5i", Down, "-0.50#2", Equal);
    test("-Infinity", Down, "1.0#1", Equal);
    test("1.0+1.0i", Down, "0.25#1", Equal);
    test("-1.0+1.0i", Down, "0.50#1", Less);
    test("-1.5", Exact, "1.0#2", Equal);
    test("1.0+1.0i", Exact, "0.25#1", Equal);
}

#[test]
#[should_panic]
fn arg_pi_prec_round_fail_1() {
    let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.arg_pi_prec_round(0, Floor);
}

#[test]
#[should_panic]
fn arg_pi_prec_round_ref_fail_1() {
    let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.arg_pi_prec_round_ref(0, Floor);
}

#[test]
#[should_panic]
fn arg_pi_prec_round_fail_2() {
    let x = ComplexFloat::from_str("NaN").unwrap();
    x.arg_pi_prec_round(0, Floor);
}

#[test]
#[should_panic]
fn arg_pi_prec_round_ref_fail_2() {
    let x = ComplexFloat::from_str("NaN").unwrap();
    x.arg_pi_prec_round_ref(0, Floor);
}

#[test]
#[should_panic]
fn arg_pi_prec_round_fail_3() {
    let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.arg_pi_prec_round(100, Exact);
}

#[test]
#[should_panic]
fn arg_pi_prec_round_ref_fail_3() {
    let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.arg_pi_prec_round_ref(100, Exact);
}

#[test]
#[should_panic]
fn arg_pi_prec_fail_1() {
    let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.arg_pi_prec(0);
}

#[test]
#[should_panic]
fn arg_pi_prec_ref_fail_1() {
    let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.arg_pi_prec_ref(0);
}

#[test]
#[should_panic]
fn arg_pi_round_fail_1() {
    let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.arg_pi_round(Exact);
}

#[test]
#[should_panic]
fn arg_pi_round_ref_fail_1() {
    let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.arg_pi_round_ref(Exact);
}

fn arg_pi_prec_round_helper((x, prec, rm): (ComplexFloat, u64, RoundingMode)) {
    let (y, o) = x.arg_pi_prec_round_ref(prec, rm);
    assert!(y.is_valid());
    let (z, p) = x.clone().arg_pi_prec_round(prec, rm);
    assert!(z.is_valid());
    assert_eq!(ComparableFloatRef(&y), ComparableFloatRef(&z));
    assert_eq!(o, p);
    let (z, p) = x.imaginary.atan2_pi_prec_round_ref_ref(&x.real, prec, rm);
    assert_eq!(ComparableFloatRef(&y), ComparableFloatRef(&z));
    assert_eq!(o, p);
    if rm == Nearest {
        let (z, p) = x.arg_pi_prec_ref(prec);
        assert_eq!(ComparableFloatRef(&y), ComparableFloatRef(&z));
        assert_eq!(o, p);
    }
    let (z, p) = x.arg_with_period_prec_round_ref(2, prec, rm);
    assert_eq!(ComparableFloatRef(&y), ComparableFloatRef(&z));
    assert_eq!(o, p);
    // - the argument of the conjugate is the opposite
    if !y.is_nan() {
        let (z, p) = (&x).conjugate().arg_pi_prec_round(prec, -rm);
        assert_eq!(ComparableFloatRef(&-&y), ComparableFloatRef(&z));
        assert_eq!(o.reverse(), p);
    }
    // - unaffected by scaling
    let (z, p) = (&x << 5u32).arg_pi_prec_round(prec, rm);
    assert_eq!(ComparableFloatRef(&y), ComparableFloatRef(&z));
    assert_eq!(o, p);
    // - the sign is that of the imaginary part
    if y != 0u32 && !y.is_nan() {
        assert_eq!(y.is_sign_negative(), x.imaginary.is_sign_negative());
    }
}

#[test]
fn arg_pi_prec_round_properties() {
    complex_float_unsigned_rounding_mode_triple_gen_var_4()
        .test_properties(arg_pi_prec_round_helper);
}

fn arg_pi_prec_helper((x, prec): (ComplexFloat, u64)) {
    let (y, o) = x.arg_pi_prec_ref(prec);
    assert!(y.is_valid());
    let (z, p) = x.clone().arg_pi_prec(prec);
    assert!(z.is_valid());
    assert_eq!(ComparableFloatRef(&y), ComparableFloatRef(&z));
    assert_eq!(o, p);
    let (z, p) = x.imaginary.atan2_pi_prec_ref_ref(&x.real, prec);
    assert_eq!(ComparableFloatRef(&y), ComparableFloatRef(&z));
    assert_eq!(o, p);
    let (z, p) = x.arg_with_period_prec_ref(2, prec);
    assert_eq!(ComparableFloatRef(&y), ComparableFloatRef(&z));
    assert_eq!(o, p);
    // - the argument of the conjugate is the opposite
    if !y.is_nan() {
        let (z, p) = (&x).conjugate().arg_pi_prec(prec);
        assert_eq!(ComparableFloatRef(&-&y), ComparableFloatRef(&z));
        assert_eq!(o.reverse(), p);
    }
    // - unaffected by scaling
    let (z, p) = (&x << 5u32).arg_pi_prec(prec);
    assert_eq!(ComparableFloatRef(&y), ComparableFloatRef(&z));
    assert_eq!(o, p);
    // - the sign is that of the imaginary part
    if y != 0u32 && !y.is_nan() {
        assert_eq!(y.is_sign_negative(), x.imaginary.is_sign_negative());
    }
}

#[test]
fn arg_pi_prec_properties() {
    complex_float_unsigned_pair_gen_var_3().test_properties(arg_pi_prec_helper);
}

fn arg_pi_round_helper((x, rm): (ComplexFloat, RoundingMode)) {
    let (y, o) = x.arg_pi_round_ref(rm);
    assert!(y.is_valid());
    let (z, p) = x.clone().arg_pi_round(rm);
    assert!(z.is_valid());
    assert_eq!(ComparableFloatRef(&y), ComparableFloatRef(&z));
    assert_eq!(o, p);
    let (z, p) = x.imaginary.atan2_pi_round_ref_ref(&x.real, rm);
    assert_eq!(ComparableFloatRef(&y), ComparableFloatRef(&z));
    assert_eq!(o, p);
    let prec = max(x.real.significant_bits(), x.imaginary.significant_bits());
    let (z, p) = x.arg_pi_prec_round_ref(prec, rm);
    assert_eq!(ComparableFloatRef(&y), ComparableFloatRef(&z));
    assert_eq!(o, p);
    if rm == Nearest {
        let (z, p) = x.arg_pi_prec_ref(prec);
        assert_eq!(ComparableFloatRef(&y), ComparableFloatRef(&z));
        assert_eq!(o, p);
    }
    let (z, p) = x.arg_with_period_round_ref(2, rm);
    assert_eq!(ComparableFloatRef(&y), ComparableFloatRef(&z));
    assert_eq!(o, p);
    // - the argument of the conjugate is the opposite
    if !y.is_nan() {
        let (z, p) = (&x).conjugate().arg_pi_round(-rm);
        assert_eq!(ComparableFloatRef(&-&y), ComparableFloatRef(&z));
        assert_eq!(o.reverse(), p);
    }
    // - unaffected by scaling
    let (z, p) = (&x << 5u32).arg_pi_round(rm);
    assert_eq!(ComparableFloatRef(&y), ComparableFloatRef(&z));
    assert_eq!(o, p);
    // - the sign is that of the imaginary part
    if y != 0u32 && !y.is_nan() {
        assert_eq!(y.is_sign_negative(), x.imaginary.is_sign_negative());
    }
}

#[test]
fn arg_pi_round_properties() {
    complex_float_rounding_mode_pair_gen_var_4().test_properties(arg_pi_round_helper);
}

#[test]
fn arg_pi_extreme() {
    let test = |s, rm, out: &str, o_out: Ordering| {
        let x = ComplexFloat::from_string_base(16, s).unwrap();
        let (y, o) = x.arg_pi_prec_round_ref(10, rm);
        assert!(y.is_valid());
        assert_eq!(ComparableFloatRef(&y).to_string_base(16), out);
        assert_eq!(o, o_out);
    };
    test("1.0E+200000000+1.0i", Floor, "5.16E-200000001", Less);
    test("1.0E+200000000+1.0i", Ceiling, "5.18E-200000001", Greater);
    test("1.0E+200000000+1.0i", Down, "5.16E-200000001", Less);
    test("1.0E+200000000+1.0i", Up, "5.18E-200000001", Greater);
    test("1.0E+200000000+1.0i", Nearest, "5.18E-200000001", Greater);
    test(
        "1.0E+200000000-1.0E-200000000i",
        Floor,
        "-1.000E-268435456",
        Less,
    );
    test("1.0E+200000000-1.0E-200000000i", Ceiling, "-0.0", Greater);
    test("1.0E+200000000-1.0E-200000000i", Down, "-0.0", Greater);
    test(
        "1.0E+200000000-1.0E-200000000i",
        Up,
        "-1.000E-268435456",
        Less,
    );
    test("1.0E+200000000-1.0E-200000000i", Nearest, "-0.0", Greater);
    test("1.0E-200000000+1.0E+200000000i", Floor, "0.7fe", Less);
    test("1.0E-200000000+1.0E+200000000i", Ceiling, "0.800", Greater);
    test("1.0E-200000000+1.0E+200000000i", Down, "0.7fe", Less);
    test("1.0E-200000000+1.0E+200000000i", Up, "0.800", Greater);
    test("1.0E-200000000+1.0E+200000000i", Nearest, "0.800", Greater);
    test("-1.0E+200000000+1.0E-200000000i", Floor, "0.ffc", Less);
    test("-1.0E+200000000+1.0E-200000000i", Ceiling, "1.000", Greater);
    test("-1.0E+200000000+1.0E-200000000i", Down, "0.ffc", Less);
    test("-1.0E+200000000+1.0E-200000000i", Up, "1.000", Greater);
    test("-1.0E+200000000+1.0E-200000000i", Nearest, "1.000", Greater);
    test("1.0E+134217728+1.0E-134217728i", Floor, "0.0", Less);
    test(
        "1.0E+134217728+1.0E-134217728i",
        Ceiling,
        "1.000E-268435456",
        Greater,
    );
    test("1.0E+134217728+1.0E-134217728i", Down, "0.0", Less);
    test(
        "1.0E+134217728+1.0E-134217728i",
        Up,
        "1.000E-268435456",
        Greater,
    );
    test("1.0E+134217728+1.0E-134217728i", Nearest, "0.0", Less);
    test(
        "7.0E+268435455-1.0E-268435456i",
        Floor,
        "-1.000E-268435456",
        Less,
    );
    test("7.0E+268435455-1.0E-268435456i", Ceiling, "-0.0", Greater);
    test("7.0E+268435455-1.0E-268435456i", Down, "-0.0", Greater);
    test(
        "7.0E+268435455-1.0E-268435456i",
        Up,
        "-1.000E-268435456",
        Less,
    );
    test("7.0E+268435455-1.0E-268435456i", Nearest, "-0.0", Greater);
}

#[test]
fn test_arg() {
    let test = |s, out: &str| {
        let x = ComplexFloat::from_str(s).unwrap();
        for y in [x.clone().arg(), (&x).arg()] {
            assert!(y.is_valid());
            assert_eq!(ComparableFloatRef(&y).to_string(), out);
        }
    };
    test("0.33333333-2.7182818i", "-1.448779017#27");
    test("Infinity+NaN*i", "NaN");
    test("NaN-Infinity*i", "NaN");
    test("NaN", "NaN");
    test("1.0+NaN*i", "NaN");
    test("-Infinity+1.0i", "4.0#1");
    test("-Infinity-1.0i", "-4.0#1");
    test("Infinity-1.0i", "-0.0");
    test("Infinity+Infinity*i", "1.0#1");
    test("-Infinity-Infinity*i", "-2.0#1");
    test("-Infinity+Infinity*i", "2.0#1");
    test("2.0-Infinity*i", "-2.0#1");
    test("0.0", "0.0");
    test("-0.0", "4.0#1");
    test("-0.0i", "-0.0");
    test("-0.0-0.0i", "-4.0#1");
    test("1.5-0.0i", "-0.0");
    test("1.5", "0.0");
    test("-1.5", "3.0#2");
    test("-1.5-0.0i", "-3.0#2");
    test("-0.0+1.5i", "1.5#2");
    test("-1.5i", "-1.5#2");
    test("-Infinity", "4.0#1");
    test("1.0+1.0i", "1.0#1");
    test("-1.0+1.0i", "2.0#1");
}

#[test]
fn arg_properties() {
    complex_float_gen().test_properties(|x| {
        let y = (&x).arg();
        assert!(y.is_valid());
        assert_eq!(ComparableFloatRef(&x.clone().arg()), ComparableFloatRef(&y));
        assert_eq!(
            ComparableFloatRef(&x.arg_round_ref(Nearest).0),
            ComparableFloatRef(&y)
        );
        assert_eq!(
            ComparableFloatRef(&(&x.imaginary).atan2(&x.real)),
            ComparableFloatRef(&y)
        );
    });
}
