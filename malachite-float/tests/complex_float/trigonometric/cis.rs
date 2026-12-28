// Copyright © 2026 Mikhail Hogrefe
//
// This file is part of Malachite.
//
// Malachite is free software: you can redistribute it and/or modify it under the terms of the GNU
// Lesser General Public License (LGPL) as published by the Free Software Foundation; either version
// 3 of the License, or (at your option) any later version. See <https://www.gnu.org/licenses/>.

use core::str::FromStr;
use malachite_base::num::arithmetic::traits::Conjugate;
use malachite_base::num::basic::traits::One;
use malachite_base::num::conversion::traits::{FromStringBase, ToStringBase};
use malachite_base::num::logic::traits::SignificantBits;
use malachite_base::num::trigonometric::traits::Cis;
use malachite_base::oracle_row;
use malachite_base::rounding_modes::RoundingMode::{self, *};
use malachite_float::test_util::generators::{
    float_cis_part_precs_and_rms_gen, float_cis_pi_part_precs_and_rms_gen, float_cis_pi_rms_gen,
    float_cis_rms_gen, float_cis_with_period_part_precs_and_rms_gen, float_cis_with_period_rms_gen,
    float_gen, float_part_precs_gen, float_period_part_precs_gen,
};
use malachite_float::{ComparableComplexFloatRef, ComparableFloatRef, ComplexFloat, Float};
use std::cmp::Ordering::{self, *};

#[test]
fn test_cis_prec_round() {
    let test = |s,
                prec_re: u64,
                prec_im: u64,
                rm_re,
                rm_im,
                out: &str,
                o_re_out: Ordering,
                o_im_out: Ordering| {
        let x = Float::from_str(s).unwrap();
        for (z, o_re, o_im) in [
            ComplexFloat::cis_prec_round_ref(&x, prec_re, prec_im, rm_re, rm_im),
            ComplexFloat::cis_prec_round(x.clone(), prec_re, prec_im, rm_re, rm_im),
        ] {
            assert!(z.is_valid());
            assert_eq!(ComparableComplexFloatRef(&z).to_string(), out);
            assert_eq!(o_re, o_re_out);
            assert_eq!(o_im, o_im_out);
        }
    };
    test(
        "2.7182818",
        1,
        1,
        Floor,
        Ceiling,
        "-1.0#1+0.50#1i",
        Less,
        Greater,
    );
    test(
        "2.7182818",
        1,
        1,
        Ceiling,
        Floor,
        "-0.50#1+0.25#1i",
        Greater,
        Less,
    );
    test(
        "2.7182818",
        1,
        1,
        Down,
        Up,
        "-0.50#1+0.50#1i",
        Greater,
        Greater,
    );
    test("2.7182818", 1, 1, Up, Down, "-1.0#1+0.25#1i", Less, Less);
    test(
        "2.7182818",
        1,
        1,
        Nearest,
        Nearest,
        "-1.0#1+0.50#1i",
        Less,
        Greater,
    );
    test(
        "2.7182818",
        1,
        100,
        Floor,
        Ceiling,
        "-1.0#1+0.41078131142150900016331687131533#100i",
        Less,
        Greater,
    );
    test(
        "2.7182818",
        1,
        100,
        Ceiling,
        Floor,
        "-0.50#1+0.41078131142150900016331687131493#100i",
        Greater,
        Less,
    );
    test(
        "2.7182818",
        1,
        100,
        Down,
        Up,
        "-0.50#1+0.41078131142150900016331687131533#100i",
        Greater,
        Greater,
    );
    test(
        "2.7182818",
        1,
        100,
        Up,
        Down,
        "-1.0#1+0.41078131142150900016331687131493#100i",
        Less,
        Less,
    );
    test(
        "2.7182818",
        1,
        100,
        Nearest,
        Nearest,
        "-1.0#1+0.41078131142150900016331687131493#100i",
        Less,
        Less,
    );
    test(
        "2.7182818",
        100,
        1,
        Floor,
        Ceiling,
        "-0.91173390536209918853486166198381#100+0.50#1i",
        Less,
        Greater,
    );
    test(
        "2.7182818",
        100,
        1,
        Ceiling,
        Floor,
        "-0.91173390536209918853486166198302#100+0.25#1i",
        Greater,
        Less,
    );
    test(
        "2.7182818",
        100,
        1,
        Down,
        Up,
        "-0.91173390536209918853486166198302#100+0.50#1i",
        Greater,
        Greater,
    );
    test(
        "2.7182818",
        100,
        1,
        Up,
        Down,
        "-0.91173390536209918853486166198381#100+0.25#1i",
        Less,
        Less,
    );
    test(
        "2.7182818",
        100,
        1,
        Nearest,
        Nearest,
        "-0.91173390536209918853486166198302#100+0.50#1i",
        Greater,
        Greater,
    );
    test(
        "2.7182818",
        20,
        53,
        Floor,
        Ceiling,
        "-0.91173458#20+0.41078131142150903#53i",
        Less,
        Greater,
    );
    test(
        "2.7182818",
        20,
        53,
        Ceiling,
        Floor,
        "-0.91173363#20+0.41078131142150898#53i",
        Greater,
        Less,
    );
    test(
        "2.7182818",
        20,
        53,
        Down,
        Up,
        "-0.91173363#20+0.41078131142150903#53i",
        Greater,
        Greater,
    );
    test(
        "2.7182818",
        20,
        53,
        Up,
        Down,
        "-0.91173458#20+0.41078131142150898#53i",
        Less,
        Less,
    );
    test(
        "2.7182818",
        20,
        53,
        Nearest,
        Nearest,
        "-0.91173363#20+0.41078131142150898#53i",
        Greater,
        Less,
    );
    test("0.0", 10, 5, Nearest, Floor, "1.0000#10", Equal, Equal);
    test(
        "-0.0",
        10,
        5,
        Nearest,
        Floor,
        "1.0000#10-0.0i",
        Equal,
        Equal,
    );
    test("NaN", 10, 5, Nearest, Floor, "NaN+NaN*i", Equal, Equal);
    test("Infinity", 10, 5, Nearest, Floor, "NaN+NaN*i", Equal, Equal);
    test(
        "-Infinity",
        10,
        5,
        Nearest,
        Floor,
        "NaN+NaN*i",
        Equal,
        Equal,
    );
    test(
        "1.0",
        10,
        5,
        Nearest,
        Floor,
        "0.54004#10+0.812#5i",
        Less,
        Less,
    );
    test(
        "-1.0",
        10,
        5,
        Nearest,
        Floor,
        "0.54004#10-0.844#5i",
        Less,
        Less,
    );
    test(
        "0.5",
        10,
        5,
        Nearest,
        Floor,
        "0.87793#10+0.469#5i",
        Greater,
        Less,
    );
    test(
        "-0.5",
        10,
        5,
        Nearest,
        Floor,
        "0.87793#10-0.484#5i",
        Greater,
        Less,
    );
    test(
        "0.25",
        10,
        5,
        Nearest,
        Floor,
        "0.96875#10+0.242#5i",
        Less,
        Less,
    );
    test(
        "-0.75",
        10,
        5,
        Nearest,
        Floor,
        "0.73145#10-0.688#5i",
        Less,
        Less,
    );
    test(
        "2.0",
        10,
        5,
        Nearest,
        Floor,
        "-0.41602#10+0.906#5i",
        Greater,
        Less,
    );
    test(
        "3.0",
        10,
        5,
        Nearest,
        Floor,
        "-0.99023#10+0.141#5i",
        Less,
        Less,
    );
    test(
        "100.0",
        10,
        5,
        Nearest,
        Floor,
        "0.86230#10-0.531#5i",
        Less,
        Less,
    );
    test(
        "3.1415927",
        10,
        5,
        Nearest,
        Floor,
        "-1.0000#10-5.77e-8#5i",
        Less,
        Less,
    );
    test(
        "-1.5707964",
        10,
        5,
        Nearest,
        Floor,
        "-7.3458e-8#10-1.00#5i",
        Greater,
        Less,
    );
    test(
        "1.0e-20",
        10,
        5,
        Nearest,
        Floor,
        "1.0000#10+9.74e-21#5i",
        Greater,
        Less,
    );
    test(
        "-1.0e20",
        10,
        5,
        Nearest,
        Floor,
        "0.89551#10-0.453#5i",
        Less,
        Less,
    );
    test("0.0", 1, 1, Exact, Exact, "1.0#1", Equal, Equal);
    test("NaN", 1, 1, Exact, Exact, "NaN+NaN*i", Equal, Equal);
}

#[test]
fn test_cis_prec() {
    let test =
        |s, prec_re: u64, prec_im: u64, out: &str, o_re_out: Ordering, o_im_out: Ordering| {
            let x = Float::from_str(s).unwrap();
            for (z, o_re, o_im) in [
                ComplexFloat::cis_prec_ref(&x, prec_re, prec_im),
                ComplexFloat::cis_prec(x.clone(), prec_re, prec_im),
            ] {
                assert!(z.is_valid());
                assert_eq!(ComparableComplexFloatRef(&z).to_string(), out);
                assert_eq!(o_re, o_re_out);
                assert_eq!(o_im, o_im_out);
            }
        };
    test("2.7182818", 1, 1, "-1.0#1+0.50#1i", Less, Greater);
    test(
        "2.7182818",
        1,
        100,
        "-1.0#1+0.41078131142150900016331687131493#100i",
        Less,
        Less,
    );
    test(
        "2.7182818",
        100,
        1,
        "-0.91173390536209918853486166198302#100+0.50#1i",
        Greater,
        Greater,
    );
    test(
        "2.7182818",
        20,
        53,
        "-0.91173363#20+0.41078131142150898#53i",
        Greater,
        Less,
    );
    test("0.0", 10, 5, "1.0000#10", Equal, Equal);
    test("-0.0", 10, 5, "1.0000#10-0.0i", Equal, Equal);
    test("NaN", 10, 5, "NaN+NaN*i", Equal, Equal);
    test("Infinity", 10, 5, "NaN+NaN*i", Equal, Equal);
    test("-Infinity", 10, 5, "NaN+NaN*i", Equal, Equal);
    test("1.0", 10, 5, "0.54004#10+0.844#5i", Less, Greater);
    test("-1.0", 10, 5, "0.54004#10-0.844#5i", Less, Less);
    test("0.5", 10, 5, "0.87793#10+0.484#5i", Greater, Greater);
    test("-0.5", 10, 5, "0.87793#10-0.484#5i", Greater, Less);
    test("0.25", 10, 5, "0.96875#10+0.250#5i", Less, Greater);
    test("-0.75", 10, 5, "0.73145#10-0.688#5i", Less, Less);
    test("2.0", 10, 5, "-0.41602#10+0.906#5i", Greater, Less);
    test("3.0", 10, 5, "-0.99023#10+0.141#5i", Less, Less);
    test("100.0", 10, 5, "0.86230#10-0.500#5i", Less, Greater);
    test("3.1415927", 10, 5, "-1.0000#10-5.77e-8#5i", Less, Less);
    test("-1.5707964", 10, 5, "-7.3458e-8#10-1.00#5i", Greater, Less);
    test("1.0e-20", 10, 5, "1.0000#10+9.74e-21#5i", Greater, Less);
    test("-1.0e20", 10, 5, "0.89551#10-0.438#5i", Less, Greater);
}

#[test]
fn test_cis_round() {
    let test = |s, rm_re, rm_im, out: &str, o_re_out: Ordering, o_im_out: Ordering| {
        let x = Float::from_str(s).unwrap();
        for (z, o_re, o_im) in [
            ComplexFloat::cis_round_ref(&x, rm_re, rm_im),
            ComplexFloat::cis_round(x.clone(), rm_re, rm_im),
        ] {
            assert!(z.is_valid());
            assert_eq!(ComparableComplexFloatRef(&z).to_string(), out);
            assert_eq!(o_re, o_re_out);
            assert_eq!(o_im, o_im_out);
        }
    };
    test(
        "2.7182818",
        Floor,
        Ceiling,
        "-0.9117339104#27+0.4107813127#27i",
        Less,
        Greater,
    );
    test(
        "2.7182818",
        Ceiling,
        Floor,
        "-0.9117339030#27+0.4107813090#27i",
        Greater,
        Less,
    );
    test(
        "2.7182818",
        Down,
        Up,
        "-0.9117339030#27+0.4107813127#27i",
        Greater,
        Greater,
    );
    test(
        "2.7182818",
        Up,
        Down,
        "-0.9117339104#27+0.4107813090#27i",
        Less,
        Less,
    );
    test(
        "2.7182818",
        Nearest,
        Nearest,
        "-0.9117339030#27+0.4107813127#27i",
        Greater,
        Greater,
    );
    test("0.0", Nearest, Floor, "1.0#1", Equal, Equal);
    test("-0.0", Nearest, Floor, "1.0#1-0.0i", Equal, Equal);
    test("NaN", Nearest, Floor, "NaN+NaN*i", Equal, Equal);
    test("Infinity", Nearest, Floor, "NaN+NaN*i", Equal, Equal);
    test("-Infinity", Nearest, Floor, "NaN+NaN*i", Equal, Equal);
    test("1.0", Nearest, Floor, "0.50#1+0.50#1i", Less, Less);
    test("-1.0", Nearest, Floor, "0.50#1-1.0#1i", Less, Less);
    test("0.5", Nearest, Floor, "1.0#1+0.25#1i", Greater, Less);
    test("-0.5", Nearest, Floor, "1.0#1-0.50#1i", Greater, Less);
    test("0.25", Nearest, Floor, "1.0#1+0.12#1i", Greater, Less);
    test("-0.75", Nearest, Floor, "0.75#2-0.75#2i", Greater, Less);
    test("2.0", Nearest, Floor, "-0.50#1+0.50#1i", Less, Less);
    test("3.0", Nearest, Floor, "-1.0#2+0.12#2i", Less, Less);
    test("100.0", Nearest, Floor, "0.875#5-0.531#5i", Greater, Less);
    test(
        "3.1415927",
        Nearest,
        Floor,
        "-1.000000000#27-5.762045774e-8#27i",
        Less,
        Less,
    );
    test(
        "-1.5707964",
        Nearest,
        Floor,
        "-7.351371245e-8#27-1.000000000#27i",
        Less,
        Less,
    );
    test(
        "1.0e-20",
        Nearest,
        Floor,
        "1.000#7+9.847e-21#7i",
        Greater,
        Less,
    );
    test(
        "-1.0e20",
        Nearest,
        Floor,
        "0.8984#7-0.4453#7i",
        Greater,
        Less,
    );
}

#[test]
#[should_panic]
fn cis_prec_round_fail_1() {
    let x = Float::from_str("2.7182818").unwrap();
    ComplexFloat::cis_prec_round(x, 0, 10, Floor, Floor);
}

#[test]
#[should_panic]
fn cis_prec_round_ref_fail_1() {
    let x = Float::from_str("2.7182818").unwrap();
    ComplexFloat::cis_prec_round_ref(&x, 0, 10, Floor, Floor);
}

#[test]
#[should_panic]
fn cis_prec_round_fail_2() {
    let x = Float::from_str("2.7182818").unwrap();
    ComplexFloat::cis_prec_round(x, 10, 0, Floor, Floor);
}

#[test]
#[should_panic]
fn cis_prec_round_ref_fail_2() {
    let x = Float::from_str("2.7182818").unwrap();
    ComplexFloat::cis_prec_round_ref(&x, 10, 0, Floor, Floor);
}

#[test]
#[should_panic]
fn cis_prec_round_fail_3() {
    let x = Float::from_str("2.7182818").unwrap();
    ComplexFloat::cis_prec_round(x, 5, 5, Exact, Floor);
}

#[test]
#[should_panic]
fn cis_prec_round_ref_fail_3() {
    let x = Float::from_str("2.7182818").unwrap();
    ComplexFloat::cis_prec_round_ref(&x, 5, 5, Exact, Floor);
}

#[test]
#[should_panic]
fn cis_prec_round_fail_4() {
    let x = Float::from_str("2.7182818").unwrap();
    ComplexFloat::cis_prec_round(x, 5, 5, Floor, Exact);
}

#[test]
#[should_panic]
fn cis_prec_round_ref_fail_4() {
    let x = Float::from_str("2.7182818").unwrap();
    ComplexFloat::cis_prec_round_ref(&x, 5, 5, Floor, Exact);
}

#[test]
#[should_panic]
fn cis_prec_fail_1() {
    let x = Float::from_str("2.7182818").unwrap();
    ComplexFloat::cis_prec(x, 0, 10);
}

#[test]
#[should_panic]
fn cis_prec_ref_fail_1() {
    let x = Float::from_str("2.7182818").unwrap();
    ComplexFloat::cis_prec_ref(&x, 0, 10);
}

#[test]
#[should_panic]
fn cis_prec_fail_2() {
    let x = Float::from_str("2.7182818").unwrap();
    ComplexFloat::cis_prec(x, 10, 0);
}

#[test]
#[should_panic]
fn cis_prec_ref_fail_2() {
    let x = Float::from_str("2.7182818").unwrap();
    ComplexFloat::cis_prec_ref(&x, 10, 0);
}

#[test]
#[should_panic]
fn cis_round_fail_1() {
    let x = Float::from_str("2.7182818").unwrap();
    ComplexFloat::cis_round(x, Exact, Floor);
}

#[test]
#[should_panic]
fn cis_round_ref_fail_1() {
    let x = Float::from_str("2.7182818").unwrap();
    ComplexFloat::cis_round_ref(&x, Exact, Floor);
}

#[test]
#[should_panic]
fn cis_round_fail_2() {
    let x = Float::from_str("2.7182818").unwrap();
    ComplexFloat::cis_round(x, Floor, Exact);
}

#[test]
#[should_panic]
fn cis_round_ref_fail_2() {
    let x = Float::from_str("2.7182818").unwrap();
    ComplexFloat::cis_round_ref(&x, Floor, Exact);
}

#[allow(clippy::needless_pass_by_value)]
fn cis_prec_round_helper(
    (x, prec_re, prec_im, rm_re, rm_im): (Float, u64, u64, RoundingMode, RoundingMode),
) {
    let (z, o_re, o_im) = ComplexFloat::cis_prec_round_ref(&x, prec_re, prec_im, rm_re, rm_im);
    assert!(z.is_valid());
    let (z_alt, o_re_alt, o_im_alt) =
        ComplexFloat::cis_prec_round(x.clone(), prec_re, prec_im, rm_re, rm_im);
    assert_eq!(
        ComparableComplexFloatRef(&z_alt),
        ComparableComplexFloatRef(&z)
    );
    assert_eq!(o_re_alt, o_re);
    assert_eq!(o_im_alt, o_im);
    // - the parts are the cosine and the sine
    let (y, o) = x.cos_prec_round_ref(prec_re, rm_re);
    assert_eq!(ComparableFloatRef(&y), ComparableFloatRef(&z.real));
    assert_eq!(o, o_re);
    let (y, o) = x.sin_prec_round_ref(prec_im, rm_im);
    assert_eq!(ComparableFloatRef(&y), ComparableFloatRef(&z.imaginary));
    assert_eq!(o, o_im);
    // - agrees with the function for any absolute value
    let (z_alt, o_re_alt, o_im_alt) = ComplexFloat::from_polar_form_prec_round_ref(
        &Float::ONE,
        &x,
        prec_re,
        prec_im,
        rm_re,
        rm_im,
    );
    assert_eq!(
        ComparableComplexFloatRef(&z_alt),
        ComparableComplexFloatRef(&z)
    );
    assert_eq!(o_re_alt, o_re);
    assert_eq!(o_im_alt, o_im);
    if !x.is_nan() {
        // - f(-x) = conj(f(x))
        let (z_alt, o_re_alt, o_im_alt) =
            ComplexFloat::cis_prec_round(-&x, prec_re, prec_im, rm_re, -rm_im);
        assert_eq!(
            ComparableComplexFloatRef(&z_alt),
            ComparableComplexFloatRef(&(&z).conjugate())
        );
        assert_eq!(o_re_alt, o_re);
        assert_eq!(o_im_alt, o_im.reverse());
    }
}

#[test]
fn cis_prec_round_properties() {
    float_cis_part_precs_and_rms_gen().test_properties(cis_prec_round_helper);
}

#[allow(clippy::needless_pass_by_value)]
fn cis_prec_helper((x, prec_re, prec_im): (Float, u64, u64)) {
    let (z, o_re, o_im) = ComplexFloat::cis_prec_ref(&x, prec_re, prec_im);
    assert!(z.is_valid());
    let (z_alt, o_re_alt, o_im_alt) = ComplexFloat::cis_prec(x.clone(), prec_re, prec_im);
    assert_eq!(
        ComparableComplexFloatRef(&z_alt),
        ComparableComplexFloatRef(&z)
    );
    assert_eq!(o_re_alt, o_re);
    assert_eq!(o_im_alt, o_im);
    let (z_alt, o_re_alt, o_im_alt) =
        ComplexFloat::cis_prec_round_ref(&x, prec_re, prec_im, Nearest, Nearest);
    assert_eq!(
        ComparableComplexFloatRef(&z_alt),
        ComparableComplexFloatRef(&z)
    );
    assert_eq!(o_re_alt, o_re);
    assert_eq!(o_im_alt, o_im);
}

#[test]
fn cis_prec_properties() {
    float_part_precs_gen().test_properties(cis_prec_helper);
}

#[allow(clippy::needless_pass_by_value)]
fn cis_round_helper((x, rm_re, rm_im): (Float, RoundingMode, RoundingMode)) {
    let (z, o_re, o_im) = ComplexFloat::cis_round_ref(&x, rm_re, rm_im);
    assert!(z.is_valid());
    let (z_alt, o_re_alt, o_im_alt) = ComplexFloat::cis_round(x.clone(), rm_re, rm_im);
    assert_eq!(
        ComparableComplexFloatRef(&z_alt),
        ComparableComplexFloatRef(&z)
    );
    assert_eq!(o_re_alt, o_re);
    assert_eq!(o_im_alt, o_im);
    let prec = x.significant_bits();
    let (z_alt, o_re_alt, o_im_alt) =
        ComplexFloat::cis_prec_round_ref(&x, prec, prec, rm_re, rm_im);
    assert_eq!(
        ComparableComplexFloatRef(&z_alt),
        ComparableComplexFloatRef(&z)
    );
    assert_eq!(o_re_alt, o_re);
    assert_eq!(o_im_alt, o_im);
}

#[test]
fn cis_round_properties() {
    float_cis_rms_gen().test_properties(cis_round_helper);
}

#[test]
fn test_cis_with_period_prec_round() {
    let test = |s,
                u: u64,
                prec_re: u64,
                prec_im: u64,
                rm_re,
                rm_im,
                out: &str,
                o_re_out: Ordering,
                o_im_out: Ordering| {
        let x = Float::from_str(s).unwrap();
        for (z, o_re, o_im) in [
            ComplexFloat::cis_with_period_prec_round_ref(&x, u, prec_re, prec_im, rm_re, rm_im),
            ComplexFloat::cis_with_period_prec_round(x.clone(), u, prec_re, prec_im, rm_re, rm_im),
        ] {
            assert!(z.is_valid());
            assert_eq!(ComparableComplexFloatRef(&z).to_string(), out);
            assert_eq!(o_re, o_re_out);
            assert_eq!(o_im, o_im_out);
        }
    };
    test(
        "100.0",
        360,
        1,
        1,
        Floor,
        Ceiling,
        "-0.25#1+1.0#1i",
        Less,
        Greater,
    );
    test(
        "100.0",
        360,
        1,
        1,
        Ceiling,
        Floor,
        "-0.12#1+0.50#1i",
        Greater,
        Less,
    );
    test(
        "100.0",
        360,
        1,
        1,
        Down,
        Up,
        "-0.12#1+1.0#1i",
        Greater,
        Greater,
    );
    test("100.0", 360, 1, 1, Up, Down, "-0.25#1+0.50#1i", Less, Less);
    test(
        "100.0",
        360,
        1,
        1,
        Nearest,
        Nearest,
        "-0.12#1+1.0#1i",
        Greater,
        Greater,
    );
    test(
        "100.0",
        360,
        1,
        100,
        Floor,
        Ceiling,
        "-0.25#1+0.98480775301220805936674302458979#100i",
        Less,
        Greater,
    );
    test(
        "100.0",
        360,
        1,
        100,
        Ceiling,
        Floor,
        "-0.12#1+0.98480775301220805936674302458900#100i",
        Greater,
        Less,
    );
    test(
        "100.0",
        360,
        1,
        100,
        Down,
        Up,
        "-0.12#1+0.98480775301220805936674302458979#100i",
        Greater,
        Greater,
    );
    test(
        "100.0",
        360,
        1,
        100,
        Up,
        Down,
        "-0.25#1+0.98480775301220805936674302458900#100i",
        Less,
        Less,
    );
    test(
        "100.0",
        360,
        1,
        100,
        Nearest,
        Nearest,
        "-0.12#1+0.98480775301220805936674302458979#100i",
        Greater,
        Greater,
    );
    test(
        "100.0",
        360,
        100,
        1,
        Floor,
        Ceiling,
        "-0.17364817766693034885171662676942#100+1.0#1i",
        Less,
        Greater,
    );
    test(
        "100.0",
        360,
        100,
        1,
        Ceiling,
        Floor,
        "-0.17364817766693034885171662676923#100+0.50#1i",
        Greater,
        Less,
    );
    test(
        "100.0",
        360,
        100,
        1,
        Down,
        Up,
        "-0.17364817766693034885171662676923#100+1.0#1i",
        Greater,
        Greater,
    );
    test(
        "100.0",
        360,
        100,
        1,
        Up,
        Down,
        "-0.17364817766693034885171662676942#100+0.50#1i",
        Less,
        Less,
    );
    test(
        "100.0",
        360,
        100,
        1,
        Nearest,
        Nearest,
        "-0.17364817766693034885171662676923#100+1.0#1i",
        Greater,
        Greater,
    );
    test(
        "100.0",
        360,
        20,
        53,
        Floor,
        Ceiling,
        "-0.17364836#20+0.98480775301220813#53i",
        Less,
        Greater,
    );
    test(
        "100.0",
        360,
        20,
        53,
        Ceiling,
        Floor,
        "-0.17364812#20+0.98480775301220802#53i",
        Greater,
        Less,
    );
    test(
        "100.0",
        360,
        20,
        53,
        Down,
        Up,
        "-0.17364812#20+0.98480775301220813#53i",
        Greater,
        Greater,
    );
    test(
        "100.0",
        360,
        20,
        53,
        Up,
        Down,
        "-0.17364836#20+0.98480775301220802#53i",
        Less,
        Less,
    );
    test(
        "100.0",
        360,
        20,
        53,
        Nearest,
        Nearest,
        "-0.17364812#20+0.98480775301220802#53i",
        Greater,
        Less,
    );
    test("0.0", 0, 10, 5, Nearest, Floor, "NaN+NaN*i", Equal, Equal);
    test("0.0", 1, 10, 5, Nearest, Floor, "1.0000#10", Equal, Equal);
    test("0.0", 3, 10, 5, Nearest, Floor, "1.0000#10", Equal, Equal);
    test("0.0", 8, 10, 5, Nearest, Floor, "1.0000#10", Equal, Equal);
    test("0.0", 360, 10, 5, Nearest, Floor, "1.0000#10", Equal, Equal);
    test("-0.0", 0, 10, 5, Nearest, Floor, "NaN+NaN*i", Equal, Equal);
    test(
        "-0.0",
        1,
        10,
        5,
        Nearest,
        Floor,
        "1.0000#10-0.0i",
        Equal,
        Equal,
    );
    test(
        "-0.0",
        3,
        10,
        5,
        Nearest,
        Floor,
        "1.0000#10-0.0i",
        Equal,
        Equal,
    );
    test(
        "-0.0",
        8,
        10,
        5,
        Nearest,
        Floor,
        "1.0000#10-0.0i",
        Equal,
        Equal,
    );
    test(
        "-0.0",
        360,
        10,
        5,
        Nearest,
        Floor,
        "1.0000#10-0.0i",
        Equal,
        Equal,
    );
    test("NaN", 0, 10, 5, Nearest, Floor, "NaN+NaN*i", Equal, Equal);
    test("NaN", 1, 10, 5, Nearest, Floor, "NaN+NaN*i", Equal, Equal);
    test("NaN", 3, 10, 5, Nearest, Floor, "NaN+NaN*i", Equal, Equal);
    test("NaN", 8, 10, 5, Nearest, Floor, "NaN+NaN*i", Equal, Equal);
    test("NaN", 360, 10, 5, Nearest, Floor, "NaN+NaN*i", Equal, Equal);
    test(
        "Infinity",
        0,
        10,
        5,
        Nearest,
        Floor,
        "NaN+NaN*i",
        Equal,
        Equal,
    );
    test(
        "Infinity",
        1,
        10,
        5,
        Nearest,
        Floor,
        "NaN+NaN*i",
        Equal,
        Equal,
    );
    test(
        "Infinity",
        3,
        10,
        5,
        Nearest,
        Floor,
        "NaN+NaN*i",
        Equal,
        Equal,
    );
    test(
        "Infinity",
        8,
        10,
        5,
        Nearest,
        Floor,
        "NaN+NaN*i",
        Equal,
        Equal,
    );
    test(
        "Infinity",
        360,
        10,
        5,
        Nearest,
        Floor,
        "NaN+NaN*i",
        Equal,
        Equal,
    );
    test(
        "-Infinity",
        0,
        10,
        5,
        Nearest,
        Floor,
        "NaN+NaN*i",
        Equal,
        Equal,
    );
    test(
        "-Infinity",
        1,
        10,
        5,
        Nearest,
        Floor,
        "NaN+NaN*i",
        Equal,
        Equal,
    );
    test(
        "-Infinity",
        3,
        10,
        5,
        Nearest,
        Floor,
        "NaN+NaN*i",
        Equal,
        Equal,
    );
    test(
        "-Infinity",
        8,
        10,
        5,
        Nearest,
        Floor,
        "NaN+NaN*i",
        Equal,
        Equal,
    );
    test(
        "-Infinity",
        360,
        10,
        5,
        Nearest,
        Floor,
        "NaN+NaN*i",
        Equal,
        Equal,
    );
    test("1.0", 0, 10, 5, Nearest, Floor, "NaN+NaN*i", Equal, Equal);
    test("1.0", 1, 10, 5, Nearest, Floor, "1.0000#10", Equal, Equal);
    test(
        "1.0",
        3,
        10,
        5,
        Nearest,
        Floor,
        "-0.50000#10+0.844#5i",
        Equal,
        Less,
    );
    test(
        "1.0",
        8,
        10,
        5,
        Nearest,
        Floor,
        "0.70703#10+0.688#5i",
        Less,
        Less,
    );
    test(
        "1.0",
        360,
        10,
        5,
        Nearest,
        Floor,
        "1.0000#10+0.0166#5i",
        Greater,
        Less,
    );
    test("-1.0", 0, 10, 5, Nearest, Floor, "NaN+NaN*i", Equal, Equal);
    test(
        "-1.0",
        1,
        10,
        5,
        Nearest,
        Floor,
        "1.0000#10-0.0i",
        Equal,
        Equal,
    );
    test(
        "-1.0",
        3,
        10,
        5,
        Nearest,
        Floor,
        "-0.50000#10-0.875#5i",
        Equal,
        Less,
    );
    test(
        "-1.0",
        8,
        10,
        5,
        Nearest,
        Floor,
        "0.70703#10-0.719#5i",
        Less,
        Less,
    );
    test(
        "-1.0",
        360,
        10,
        5,
        Nearest,
        Floor,
        "1.0000#10-0.0176#5i",
        Greater,
        Less,
    );
    test("0.5", 0, 10, 5, Nearest, Floor, "NaN+NaN*i", Equal, Equal);
    test("0.5", 1, 10, 5, Nearest, Floor, "-1.0000#10", Equal, Equal);
    test(
        "0.5",
        3,
        10,
        5,
        Nearest,
        Floor,
        "0.50000#10+0.844#5i",
        Equal,
        Less,
    );
    test(
        "0.5",
        8,
        10,
        5,
        Nearest,
        Floor,
        "0.92383#10+0.375#5i",
        Less,
        Less,
    );
    test(
        "0.5",
        360,
        10,
        5,
        Nearest,
        Floor,
        "1.0000#10+0.00830#5i",
        Greater,
        Less,
    );
    test("-0.5", 0, 10, 5, Nearest, Floor, "NaN+NaN*i", Equal, Equal);
    test(
        "-0.5",
        1,
        10,
        5,
        Nearest,
        Floor,
        "-1.0000#10-0.0i",
        Equal,
        Equal,
    );
    test(
        "-0.5",
        3,
        10,
        5,
        Nearest,
        Floor,
        "0.50000#10-0.875#5i",
        Equal,
        Less,
    );
    test(
        "-0.5",
        8,
        10,
        5,
        Nearest,
        Floor,
        "0.92383#10-0.391#5i",
        Less,
        Less,
    );
    test(
        "-0.5",
        360,
        10,
        5,
        Nearest,
        Floor,
        "1.0000#10-0.00879#5i",
        Greater,
        Less,
    );
    test("0.25", 0, 10, 5, Nearest, Floor, "NaN+NaN*i", Equal, Equal);
    test("0.25", 1, 10, 5, Nearest, Floor, "1.00#5i", Equal, Equal);
    test(
        "0.25",
        3,
        10,
        5,
        Nearest,
        Floor,
        "0.86621#10+0.500#5i",
        Greater,
        Equal,
    );
    test(
        "0.25",
        8,
        10,
        5,
        Nearest,
        Floor,
        "0.98047#10+0.188#5i",
        Less,
        Less,
    );
    test(
        "0.25",
        360,
        10,
        5,
        Nearest,
        Floor,
        "1.0000#10+0.00415#5i",
        Greater,
        Less,
    );
    test("-0.75", 0, 10, 5, Nearest, Floor, "NaN+NaN*i", Equal, Equal);
    test("-0.75", 1, 10, 5, Nearest, Floor, "1.00#5i", Equal, Equal);
    test("-0.75", 3, 10, 5, Nearest, Floor, "-1.00#5i", Equal, Equal);
    test(
        "-0.75",
        8,
        10,
        5,
        Nearest,
        Floor,
        "0.83105#10-0.562#5i",
        Less,
        Less,
    );
    test(
        "-0.75",
        360,
        10,
        5,
        Nearest,
        Floor,
        "1.0000#10-0.0132#5i",
        Greater,
        Less,
    );
    test("2.0", 0, 10, 5, Nearest, Floor, "NaN+NaN*i", Equal, Equal);
    test("2.0", 1, 10, 5, Nearest, Floor, "1.0000#10", Equal, Equal);
    test(
        "2.0",
        3,
        10,
        5,
        Nearest,
        Floor,
        "-0.50000#10-0.875#5i",
        Equal,
        Less,
    );
    test("2.0", 8, 10, 5, Nearest, Floor, "1.00#5i", Equal, Equal);
    test(
        "2.0",
        360,
        10,
        5,
        Nearest,
        Floor,
        "0.99902#10+0.0332#5i",
        Less,
        Less,
    );
    test("3.0", 0, 10, 5, Nearest, Floor, "NaN+NaN*i", Equal, Equal);
    test("3.0", 1, 10, 5, Nearest, Floor, "1.0000#10", Equal, Equal);
    test("3.0", 3, 10, 5, Nearest, Floor, "1.0000#10", Equal, Equal);
    test(
        "3.0",
        8,
        10,
        5,
        Nearest,
        Floor,
        "-0.70703#10+0.688#5i",
        Greater,
        Less,
    );
    test(
        "3.0",
        360,
        10,
        5,
        Nearest,
        Floor,
        "0.99902#10+0.0508#5i",
        Greater,
        Less,
    );
    test("100.0", 0, 10, 5, Nearest, Floor, "NaN+NaN*i", Equal, Equal);
    test("100.0", 1, 10, 5, Nearest, Floor, "1.0000#10", Equal, Equal);
    test(
        "100.0",
        3,
        10,
        5,
        Nearest,
        Floor,
        "-0.50000#10+0.844#5i",
        Equal,
        Less,
    );
    test(
        "100.0",
        8,
        10,
        5,
        Nearest,
        Floor,
        "-1.0000#10",
        Equal,
        Equal,
    );
    test(
        "100.0",
        360,
        10,
        5,
        Nearest,
        Floor,
        "-0.17358#10+0.969#5i",
        Greater,
        Less,
    );
    test(
        "3.1415927",
        0,
        10,
        5,
        Nearest,
        Floor,
        "NaN+NaN*i",
        Equal,
        Equal,
    );
    test(
        "3.1415927",
        1,
        10,
        5,
        Nearest,
        Floor,
        "0.62988#10+0.750#5i",
        Greater,
        Less,
    );
    test(
        "3.1415927",
        3,
        10,
        5,
        Nearest,
        Floor,
        "0.95605#10+0.281#5i",
        Less,
        Less,
    );
    test(
        "3.1415927",
        8,
        10,
        5,
        Nearest,
        Floor,
        "-0.78125#10+0.594#5i",
        Less,
        Less,
    );
    test(
        "3.1415927",
        360,
        10,
        5,
        Nearest,
        Floor,
        "0.99805#10+0.0547#5i",
        Less,
        Less,
    );
    test(
        "-1.5707964",
        0,
        10,
        5,
        Nearest,
        Floor,
        "NaN+NaN*i",
        Equal,
        Equal,
    );
    test(
        "-1.5707964",
        1,
        10,
        5,
        Nearest,
        Floor,
        "-0.90234#10+0.422#5i",
        Greater,
        Less,
    );
    test(
        "-1.5707964",
        3,
        10,
        5,
        Nearest,
        Floor,
        "-0.98926#10+0.141#5i",
        Less,
        Less,
    );
    test(
        "-1.5707964",
        8,
        10,
        5,
        Nearest,
        Floor,
        "0.33057#10-0.969#5i",
        Less,
        Less,
    );
    test(
        "-1.5707964",
        360,
        10,
        5,
        Nearest,
        Floor,
        "1.0000#10-0.0283#5i",
        Greater,
        Less,
    );
    test(
        "1.0e-20",
        0,
        10,
        5,
        Nearest,
        Floor,
        "NaN+NaN*i",
        Equal,
        Equal,
    );
    test(
        "1.0e-20",
        1,
        10,
        5,
        Nearest,
        Floor,
        "1.0000#10+6.10e-20#5i",
        Greater,
        Less,
    );
    test(
        "1.0e-20",
        3,
        10,
        5,
        Nearest,
        Floor,
        "1.0000#10+2.03e-20#5i",
        Greater,
        Less,
    );
    test(
        "1.0e-20",
        8,
        10,
        5,
        Nearest,
        Floor,
        "1.0000#10+7.62e-21#5i",
        Greater,
        Less,
    );
    test(
        "1.0e-20",
        360,
        10,
        5,
        Nearest,
        Floor,
        "1.0000#10+1.72e-22#5i",
        Greater,
        Less,
    );
    test(
        "-1.0e20",
        0,
        10,
        5,
        Nearest,
        Floor,
        "NaN+NaN*i",
        Equal,
        Equal,
    );
    test(
        "-1.0e20",
        1,
        10,
        5,
        Nearest,
        Floor,
        "1.0000#10-0.0i",
        Equal,
        Equal,
    );
    test(
        "-1.0e20",
        3,
        10,
        5,
        Nearest,
        Floor,
        "1.0000#10-0.0i",
        Equal,
        Equal,
    );
    test(
        "-1.0e20",
        8,
        10,
        5,
        Nearest,
        Floor,
        "1.0000#10-0.0i",
        Equal,
        Equal,
    );
    test(
        "-1.0e20",
        360,
        10,
        5,
        Nearest,
        Floor,
        "0.66895#10+0.719#5i",
        Less,
        Less,
    );
    test("90.0", 360, 1, 1, Exact, Exact, "1.0#1i", Equal, Equal);
    test(
        "-180.0",
        360,
        1,
        1,
        Exact,
        Exact,
        "-1.0#1-0.0i",
        Equal,
        Equal,
    );
    test(
        "Infinity",
        360,
        1,
        1,
        Exact,
        Exact,
        "NaN+NaN*i",
        Equal,
        Equal,
    );
}

#[test]
fn test_cis_with_period_prec() {
    let test = |s,
                u: u64,
                prec_re: u64,
                prec_im: u64,
                out: &str,
                o_re_out: Ordering,
                o_im_out: Ordering| {
        let x = Float::from_str(s).unwrap();
        for (z, o_re, o_im) in [
            ComplexFloat::cis_with_period_prec_ref(&x, u, prec_re, prec_im),
            ComplexFloat::cis_with_period_prec(x.clone(), u, prec_re, prec_im),
        ] {
            assert!(z.is_valid());
            assert_eq!(ComparableComplexFloatRef(&z).to_string(), out);
            assert_eq!(o_re, o_re_out);
            assert_eq!(o_im, o_im_out);
        }
    };
    test("100.0", 360, 1, 1, "-0.12#1+1.0#1i", Greater, Greater);
    test(
        "100.0",
        360,
        1,
        100,
        "-0.12#1+0.98480775301220805936674302458979#100i",
        Greater,
        Greater,
    );
    test(
        "100.0",
        360,
        100,
        1,
        "-0.17364817766693034885171662676923#100+1.0#1i",
        Greater,
        Greater,
    );
    test(
        "100.0",
        360,
        20,
        53,
        "-0.17364812#20+0.98480775301220802#53i",
        Greater,
        Less,
    );
    test("0.0", 0, 10, 5, "NaN+NaN*i", Equal, Equal);
    test("0.0", 1, 10, 5, "1.0000#10", Equal, Equal);
    test("0.0", 3, 10, 5, "1.0000#10", Equal, Equal);
    test("0.0", 8, 10, 5, "1.0000#10", Equal, Equal);
    test("0.0", 360, 10, 5, "1.0000#10", Equal, Equal);
    test("-0.0", 0, 10, 5, "NaN+NaN*i", Equal, Equal);
    test("-0.0", 1, 10, 5, "1.0000#10-0.0i", Equal, Equal);
    test("-0.0", 3, 10, 5, "1.0000#10-0.0i", Equal, Equal);
    test("-0.0", 8, 10, 5, "1.0000#10-0.0i", Equal, Equal);
    test("-0.0", 360, 10, 5, "1.0000#10-0.0i", Equal, Equal);
    test("NaN", 0, 10, 5, "NaN+NaN*i", Equal, Equal);
    test("NaN", 1, 10, 5, "NaN+NaN*i", Equal, Equal);
    test("NaN", 3, 10, 5, "NaN+NaN*i", Equal, Equal);
    test("NaN", 8, 10, 5, "NaN+NaN*i", Equal, Equal);
    test("NaN", 360, 10, 5, "NaN+NaN*i", Equal, Equal);
    test("Infinity", 0, 10, 5, "NaN+NaN*i", Equal, Equal);
    test("Infinity", 1, 10, 5, "NaN+NaN*i", Equal, Equal);
    test("Infinity", 3, 10, 5, "NaN+NaN*i", Equal, Equal);
    test("Infinity", 8, 10, 5, "NaN+NaN*i", Equal, Equal);
    test("Infinity", 360, 10, 5, "NaN+NaN*i", Equal, Equal);
    test("-Infinity", 0, 10, 5, "NaN+NaN*i", Equal, Equal);
    test("-Infinity", 1, 10, 5, "NaN+NaN*i", Equal, Equal);
    test("-Infinity", 3, 10, 5, "NaN+NaN*i", Equal, Equal);
    test("-Infinity", 8, 10, 5, "NaN+NaN*i", Equal, Equal);
    test("-Infinity", 360, 10, 5, "NaN+NaN*i", Equal, Equal);
    test("1.0", 0, 10, 5, "NaN+NaN*i", Equal, Equal);
    test("1.0", 1, 10, 5, "1.0000#10", Equal, Equal);
    test("1.0", 3, 10, 5, "-0.50000#10+0.875#5i", Equal, Greater);
    test("1.0", 8, 10, 5, "0.70703#10+0.719#5i", Less, Greater);
    test("1.0", 360, 10, 5, "1.0000#10+0.0176#5i", Greater, Greater);
    test("-1.0", 0, 10, 5, "NaN+NaN*i", Equal, Equal);
    test("-1.0", 1, 10, 5, "1.0000#10-0.0i", Equal, Equal);
    test("-1.0", 3, 10, 5, "-0.50000#10-0.875#5i", Equal, Less);
    test("-1.0", 8, 10, 5, "0.70703#10-0.719#5i", Less, Less);
    test("-1.0", 360, 10, 5, "1.0000#10-0.0176#5i", Greater, Less);
    test("0.5", 0, 10, 5, "NaN+NaN*i", Equal, Equal);
    test("0.5", 1, 10, 5, "-1.0000#10", Equal, Equal);
    test("0.5", 3, 10, 5, "0.50000#10+0.875#5i", Equal, Greater);
    test("0.5", 8, 10, 5, "0.92383#10+0.375#5i", Less, Less);
    test("0.5", 360, 10, 5, "1.0000#10+0.00879#5i", Greater, Greater);
    test("-0.5", 0, 10, 5, "NaN+NaN*i", Equal, Equal);
    test("-0.5", 1, 10, 5, "-1.0000#10-0.0i", Equal, Equal);
    test("-0.5", 3, 10, 5, "0.50000#10-0.875#5i", Equal, Less);
    test("-0.5", 8, 10, 5, "0.92383#10-0.375#5i", Less, Greater);
    test("-0.5", 360, 10, 5, "1.0000#10-0.00879#5i", Greater, Less);
    test("0.25", 0, 10, 5, "NaN+NaN*i", Equal, Equal);
    test("0.25", 1, 10, 5, "1.00#5i", Equal, Equal);
    test("0.25", 3, 10, 5, "0.86621#10+0.500#5i", Greater, Equal);
    test("0.25", 8, 10, 5, "0.98047#10+0.195#5i", Less, Greater);
    test("0.25", 360, 10, 5, "1.0000#10+0.00439#5i", Greater, Greater);
    test("-0.75", 0, 10, 5, "NaN+NaN*i", Equal, Equal);
    test("-0.75", 1, 10, 5, "1.00#5i", Equal, Equal);
    test("-0.75", 3, 10, 5, "-1.00#5i", Equal, Equal);
    test("-0.75", 8, 10, 5, "0.83105#10-0.562#5i", Less, Less);
    test("-0.75", 360, 10, 5, "1.0000#10-0.0132#5i", Greater, Less);
    test("2.0", 0, 10, 5, "NaN+NaN*i", Equal, Equal);
    test("2.0", 1, 10, 5, "1.0000#10", Equal, Equal);
    test("2.0", 3, 10, 5, "-0.50000#10-0.875#5i", Equal, Less);
    test("2.0", 8, 10, 5, "1.00#5i", Equal, Equal);
    test("2.0", 360, 10, 5, "0.99902#10+0.0352#5i", Less, Greater);
    test("3.0", 0, 10, 5, "NaN+NaN*i", Equal, Equal);
    test("3.0", 1, 10, 5, "1.0000#10", Equal, Equal);
    test("3.0", 3, 10, 5, "1.0000#10", Equal, Equal);
    test("3.0", 8, 10, 5, "-0.70703#10+0.719#5i", Greater, Greater);
    test("3.0", 360, 10, 5, "0.99902#10+0.0527#5i", Greater, Greater);
    test("100.0", 0, 10, 5, "NaN+NaN*i", Equal, Equal);
    test("100.0", 1, 10, 5, "1.0000#10", Equal, Equal);
    test("100.0", 3, 10, 5, "-0.50000#10+0.875#5i", Equal, Greater);
    test("100.0", 8, 10, 5, "-1.0000#10", Equal, Equal);
    test("100.0", 360, 10, 5, "-0.17358#10+1.00#5i", Greater, Greater);
    test("3.1415927", 0, 10, 5, "NaN+NaN*i", Equal, Equal);
    test(
        "3.1415927",
        1,
        10,
        5,
        "0.62988#10+0.781#5i",
        Greater,
        Greater,
    );
    test("3.1415927", 3, 10, 5, "0.95605#10+0.297#5i", Less, Greater);
    test("3.1415927", 8, 10, 5, "-0.78125#10+0.625#5i", Less, Greater);
    test("3.1415927", 360, 10, 5, "0.99805#10+0.0547#5i", Less, Less);
    test("-1.5707964", 0, 10, 5, "NaN+NaN*i", Equal, Equal);
    test(
        "-1.5707964",
        1,
        10,
        5,
        "-0.90234#10+0.438#5i",
        Greater,
        Greater,
    );
    test(
        "-1.5707964",
        3,
        10,
        5,
        "-0.98926#10+0.148#5i",
        Less,
        Greater,
    );
    test("-1.5707964", 8, 10, 5, "0.33057#10-0.938#5i", Less, Greater);
    test(
        "-1.5707964",
        360,
        10,
        5,
        "1.0000#10-0.0273#5i",
        Greater,
        Greater,
    );
    test("1.0e-20", 0, 10, 5, "NaN+NaN*i", Equal, Equal);
    test("1.0e-20", 1, 10, 5, "1.0000#10+6.10e-20#5i", Greater, Less);
    test(
        "1.0e-20",
        3,
        10,
        5,
        "1.0000#10+2.12e-20#5i",
        Greater,
        Greater,
    );
    test("1.0e-20", 8, 10, 5, "1.0000#10+7.62e-21#5i", Greater, Less);
    test(
        "1.0e-20",
        360,
        10,
        5,
        "1.0000#10+1.72e-22#5i",
        Greater,
        Less,
    );
    test("-1.0e20", 0, 10, 5, "NaN+NaN*i", Equal, Equal);
    test("-1.0e20", 1, 10, 5, "1.0000#10-0.0i", Equal, Equal);
    test("-1.0e20", 3, 10, 5, "1.0000#10-0.0i", Equal, Equal);
    test("-1.0e20", 8, 10, 5, "1.0000#10-0.0i", Equal, Equal);
    test("-1.0e20", 360, 10, 5, "0.66895#10+0.750#5i", Less, Greater);
}

#[test]
fn test_cis_with_period_round() {
    let test = |s, u: u64, rm_re, rm_im, out: &str, o_re_out: Ordering, o_im_out: Ordering| {
        let x = Float::from_str(s).unwrap();
        for (z, o_re, o_im) in [
            ComplexFloat::cis_with_period_round_ref(&x, u, rm_re, rm_im),
            ComplexFloat::cis_with_period_round(x.clone(), u, rm_re, rm_im),
        ] {
            assert!(z.is_valid());
            assert_eq!(ComparableComplexFloatRef(&z).to_string(), out);
            assert_eq!(o_re, o_re_out);
            assert_eq!(o_im, o_im_out);
        }
    };
    test(
        "100.0",
        360,
        Floor,
        Ceiling,
        "-0.180#5+1.00#5i",
        Less,
        Greater,
    );
    test(
        "100.0",
        360,
        Ceiling,
        Floor,
        "-0.172#5+0.969#5i",
        Greater,
        Less,
    );
    test("100.0", 360, Down, Up, "-0.172#5+1.00#5i", Greater, Greater);
    test("100.0", 360, Up, Down, "-0.180#5+0.969#5i", Less, Less);
    test(
        "100.0",
        360,
        Nearest,
        Nearest,
        "-0.172#5+1.00#5i",
        Greater,
        Greater,
    );
    test("0.0", 0, Nearest, Floor, "NaN+NaN*i", Equal, Equal);
    test("0.0", 1, Nearest, Floor, "1.0#1", Equal, Equal);
    test("0.0", 3, Nearest, Floor, "1.0#1", Equal, Equal);
    test("0.0", 8, Nearest, Floor, "1.0#1", Equal, Equal);
    test("0.0", 360, Nearest, Floor, "1.0#1", Equal, Equal);
    test("-0.0", 0, Nearest, Floor, "NaN+NaN*i", Equal, Equal);
    test("-0.0", 1, Nearest, Floor, "1.0#1-0.0i", Equal, Equal);
    test("-0.0", 3, Nearest, Floor, "1.0#1-0.0i", Equal, Equal);
    test("-0.0", 8, Nearest, Floor, "1.0#1-0.0i", Equal, Equal);
    test("-0.0", 360, Nearest, Floor, "1.0#1-0.0i", Equal, Equal);
    test("NaN", 0, Nearest, Floor, "NaN+NaN*i", Equal, Equal);
    test("NaN", 1, Nearest, Floor, "NaN+NaN*i", Equal, Equal);
    test("NaN", 3, Nearest, Floor, "NaN+NaN*i", Equal, Equal);
    test("NaN", 8, Nearest, Floor, "NaN+NaN*i", Equal, Equal);
    test("NaN", 360, Nearest, Floor, "NaN+NaN*i", Equal, Equal);
    test("Infinity", 0, Nearest, Floor, "NaN+NaN*i", Equal, Equal);
    test("Infinity", 1, Nearest, Floor, "NaN+NaN*i", Equal, Equal);
    test("Infinity", 3, Nearest, Floor, "NaN+NaN*i", Equal, Equal);
    test("Infinity", 8, Nearest, Floor, "NaN+NaN*i", Equal, Equal);
    test("Infinity", 360, Nearest, Floor, "NaN+NaN*i", Equal, Equal);
    test("-Infinity", 0, Nearest, Floor, "NaN+NaN*i", Equal, Equal);
    test("-Infinity", 1, Nearest, Floor, "NaN+NaN*i", Equal, Equal);
    test("-Infinity", 3, Nearest, Floor, "NaN+NaN*i", Equal, Equal);
    test("-Infinity", 8, Nearest, Floor, "NaN+NaN*i", Equal, Equal);
    test("-Infinity", 360, Nearest, Floor, "NaN+NaN*i", Equal, Equal);
    test("1.0", 0, Nearest, Floor, "NaN+NaN*i", Equal, Equal);
    test("1.0", 1, Nearest, Floor, "1.0#1", Equal, Equal);
    test("1.0", 3, Nearest, Floor, "-0.50#1+0.50#1i", Equal, Less);
    test("1.0", 8, Nearest, Floor, "0.50#1+0.50#1i", Less, Less);
    test("1.0", 360, Nearest, Floor, "1.0#1+0.016#1i", Greater, Less);
    test("-1.0", 0, Nearest, Floor, "NaN+NaN*i", Equal, Equal);
    test("-1.0", 1, Nearest, Floor, "1.0#1-0.0i", Equal, Equal);
    test("-1.0", 3, Nearest, Floor, "-0.50#1-1.0#1i", Equal, Less);
    test("-1.0", 8, Nearest, Floor, "0.50#1-1.0#1i", Less, Less);
    test("-1.0", 360, Nearest, Floor, "1.0#1-0.031#1i", Greater, Less);
    test("0.5", 0, Nearest, Floor, "NaN+NaN*i", Equal, Equal);
    test("0.5", 1, Nearest, Floor, "-1.0#1", Equal, Equal);
    test("0.5", 3, Nearest, Floor, "0.50#1+0.50#1i", Equal, Less);
    test("0.5", 8, Nearest, Floor, "1.0#1+0.25#1i", Greater, Less);
    test("0.5", 360, Nearest, Floor, "1.0#1+0.0078#1i", Greater, Less);
    test("-0.5", 0, Nearest, Floor, "NaN+NaN*i", Equal, Equal);
    test("-0.5", 1, Nearest, Floor, "-1.0#1-0.0i", Equal, Equal);
    test("-0.5", 3, Nearest, Floor, "0.50#1-1.0#1i", Equal, Less);
    test("-0.5", 8, Nearest, Floor, "1.0#1-0.50#1i", Greater, Less);
    test("-0.5", 360, Nearest, Floor, "1.0#1-0.016#1i", Greater, Less);
    test("0.25", 0, Nearest, Floor, "NaN+NaN*i", Equal, Equal);
    test("0.25", 1, Nearest, Floor, "1.0#1i", Equal, Equal);
    test("0.25", 3, Nearest, Floor, "1.0#1+0.50#1i", Greater, Equal);
    test("0.25", 8, Nearest, Floor, "1.0#1+0.12#1i", Greater, Less);
    test(
        "0.25",
        360,
        Nearest,
        Floor,
        "1.0#1+0.0039#1i",
        Greater,
        Less,
    );
    test("-0.75", 0, Nearest, Floor, "NaN+NaN*i", Equal, Equal);
    test("-0.75", 1, Nearest, Floor, "1.0#2i", Equal, Equal);
    test("-0.75", 3, Nearest, Floor, "-1.0#2i", Equal, Equal);
    test("-0.75", 8, Nearest, Floor, "0.75#2-0.75#2i", Less, Less);
    test(
        "-0.75",
        360,
        Nearest,
        Floor,
        "1.0#2-0.016#2i",
        Greater,
        Less,
    );
    test("2.0", 0, Nearest, Floor, "NaN+NaN*i", Equal, Equal);
    test("2.0", 1, Nearest, Floor, "1.0#1", Equal, Equal);
    test("2.0", 3, Nearest, Floor, "-0.50#1-1.0#1i", Equal, Less);
    test("2.0", 8, Nearest, Floor, "1.0#1i", Equal, Equal);
    test("2.0", 360, Nearest, Floor, "1.0#1+0.031#1i", Greater, Less);
    test("3.0", 0, Nearest, Floor, "NaN+NaN*i", Equal, Equal);
    test("3.0", 1, Nearest, Floor, "1.0#2", Equal, Equal);
    test("3.0", 3, Nearest, Floor, "1.0#2", Equal, Equal);
    test("3.0", 8, Nearest, Floor, "-0.75#2+0.50#2i", Less, Less);
    test("3.0", 360, Nearest, Floor, "1.0#2+0.047#2i", Greater, Less);
    test("100.0", 0, Nearest, Floor, "NaN+NaN*i", Equal, Equal);
    test("100.0", 1, Nearest, Floor, "1.00#5", Equal, Equal);
    test("100.0", 3, Nearest, Floor, "-0.500#5+0.844#5i", Equal, Less);
    test("100.0", 8, Nearest, Floor, "-1.00#5", Equal, Equal);
    test(
        "100.0",
        360,
        Nearest,
        Floor,
        "-0.172#5+0.969#5i",
        Greater,
        Less,
    );
    test("3.1415927", 0, Nearest, Floor, "NaN+NaN*i", Equal, Equal);
    test(
        "3.1415927",
        1,
        Nearest,
        Floor,
        "0.6296814457#27+0.7768534422#27i",
        Greater,
        Less,
    );
    test(
        "3.1415927",
        3,
        Nearest,
        Floor,
        "0.9563500285#27+0.2922235765#27i",
        Less,
        Less,
    );
    test(
        "3.1415927",
        8,
        Nearest,
        Floor,
        "-0.7812119201#27+0.6242659166#27i",
        Greater,
        Less,
    );
    test(
        "3.1415927",
        360,
        Nearest,
        Floor,
        "0.9984971508#27+0.05480366573#27i",
        Greater,
        Less,
    );
    test("-1.5707964", 0, Nearest, Floor, "NaN+NaN*i", Equal, Equal);
    test(
        "-1.5707964",
        1,
        Nearest,
        Floor,
        "-0.9026851654#27+0.4303016327#27i",
        Less,
        Less,
    );
    test(
        "-1.5707964",
        3,
        Nearest,
        Floor,
        "-0.9890272915#27+0.1477329079#27i",
        Greater,
        Less,
    );
    test(
        "-1.5707964",
        8,
        Nearest,
        Floor,
        "0.3307476640#27-0.9437192306#27i",
        Less,
        Less,
    );
    test(
        "-1.5707964",
        360,
        Nearest,
        Floor,
        "0.9996242151#27-0.02741213492#27i",
        Less,
        Less,
    );
    test("1.0e-20", 0, Nearest, Floor, "NaN+NaN*i", Equal, Equal);
    test(
        "1.0e-20",
        1,
        Nearest,
        Floor,
        "1.000#7+6.183e-20#7i",
        Greater,
        Less,
    );
    test(
        "1.0e-20",
        3,
        Nearest,
        Floor,
        "1.000#7+2.075e-20#7i",
        Greater,
        Less,
    );
    test(
        "1.0e-20",
        8,
        Nearest,
        Floor,
        "1.000#7+7.729e-21#7i",
        Greater,
        Less,
    );
    test(
        "1.0e-20",
        360,
        Nearest,
        Floor,
        "1.000#7+1.721e-22#7i",
        Greater,
        Less,
    );
    test("-1.0e20", 0, Nearest, Floor, "NaN+NaN*i", Equal, Equal);
    test("-1.0e20", 1, Nearest, Floor, "1.000#7-0.0i", Equal, Equal);
    test("-1.0e20", 3, Nearest, Floor, "1.000#7-0.0i", Equal, Equal);
    test("-1.0e20", 8, Nearest, Floor, "1.000#7-0.0i", Equal, Equal);
    test(
        "-1.0e20",
        360,
        Nearest,
        Floor,
        "0.6719#7+0.7422#7i",
        Greater,
        Less,
    );
}

#[test]
#[should_panic]
fn cis_with_period_prec_round_fail_1() {
    let x = Float::from_str("100.0").unwrap();
    ComplexFloat::cis_with_period_prec_round(x, 360, 0, 10, Floor, Floor);
}

#[test]
#[should_panic]
fn cis_with_period_prec_round_ref_fail_1() {
    let x = Float::from_str("100.0").unwrap();
    ComplexFloat::cis_with_period_prec_round_ref(&x, 360, 0, 10, Floor, Floor);
}

#[test]
#[should_panic]
fn cis_with_period_prec_round_fail_2() {
    let x = Float::from_str("100.0").unwrap();
    ComplexFloat::cis_with_period_prec_round(x, 360, 10, 0, Floor, Floor);
}

#[test]
#[should_panic]
fn cis_with_period_prec_round_ref_fail_2() {
    let x = Float::from_str("100.0").unwrap();
    ComplexFloat::cis_with_period_prec_round_ref(&x, 360, 10, 0, Floor, Floor);
}

#[test]
#[should_panic]
fn cis_with_period_prec_round_fail_3() {
    let x = Float::from_str("100.0").unwrap();
    ComplexFloat::cis_with_period_prec_round(x, 360, 5, 5, Exact, Floor);
}

#[test]
#[should_panic]
fn cis_with_period_prec_round_ref_fail_3() {
    let x = Float::from_str("100.0").unwrap();
    ComplexFloat::cis_with_period_prec_round_ref(&x, 360, 5, 5, Exact, Floor);
}

#[test]
#[should_panic]
fn cis_with_period_prec_round_fail_4() {
    let x = Float::from_str("100.0").unwrap();
    ComplexFloat::cis_with_period_prec_round(x, 360, 5, 5, Floor, Exact);
}

#[test]
#[should_panic]
fn cis_with_period_prec_round_ref_fail_4() {
    let x = Float::from_str("100.0").unwrap();
    ComplexFloat::cis_with_period_prec_round_ref(&x, 360, 5, 5, Floor, Exact);
}

#[test]
#[should_panic]
fn cis_with_period_prec_fail_1() {
    let x = Float::from_str("100.0").unwrap();
    ComplexFloat::cis_with_period_prec(x, 360, 0, 10);
}

#[test]
#[should_panic]
fn cis_with_period_prec_ref_fail_1() {
    let x = Float::from_str("100.0").unwrap();
    ComplexFloat::cis_with_period_prec_ref(&x, 360, 0, 10);
}

#[test]
#[should_panic]
fn cis_with_period_prec_fail_2() {
    let x = Float::from_str("100.0").unwrap();
    ComplexFloat::cis_with_period_prec(x, 360, 10, 0);
}

#[test]
#[should_panic]
fn cis_with_period_prec_ref_fail_2() {
    let x = Float::from_str("100.0").unwrap();
    ComplexFloat::cis_with_period_prec_ref(&x, 360, 10, 0);
}

#[test]
#[should_panic]
fn cis_with_period_round_fail_1() {
    let x = Float::from_str("100.0").unwrap();
    ComplexFloat::cis_with_period_round(x, 360, Exact, Floor);
}

#[test]
#[should_panic]
fn cis_with_period_round_ref_fail_1() {
    let x = Float::from_str("100.0").unwrap();
    ComplexFloat::cis_with_period_round_ref(&x, 360, Exact, Floor);
}

#[test]
#[should_panic]
fn cis_with_period_round_fail_2() {
    let x = Float::from_str("100.0").unwrap();
    ComplexFloat::cis_with_period_round(x, 360, Floor, Exact);
}

#[test]
#[should_panic]
fn cis_with_period_round_ref_fail_2() {
    let x = Float::from_str("100.0").unwrap();
    ComplexFloat::cis_with_period_round_ref(&x, 360, Floor, Exact);
}

#[allow(clippy::needless_pass_by_value)]
fn cis_with_period_prec_round_helper(
    (x, u, prec_re, prec_im, rm_re, rm_im): (Float, u64, u64, u64, RoundingMode, RoundingMode),
) {
    let (z, o_re, o_im) =
        ComplexFloat::cis_with_period_prec_round_ref(&x, u, prec_re, prec_im, rm_re, rm_im);
    assert!(z.is_valid());
    let (z_alt, o_re_alt, o_im_alt) =
        ComplexFloat::cis_with_period_prec_round(x.clone(), u, prec_re, prec_im, rm_re, rm_im);
    assert_eq!(
        ComparableComplexFloatRef(&z_alt),
        ComparableComplexFloatRef(&z)
    );
    assert_eq!(o_re_alt, o_re);
    assert_eq!(o_im_alt, o_im);
    // - the parts are the cosine and the sine
    let (y, o) = x.cos_with_period_prec_round_ref(u, prec_re, rm_re);
    assert_eq!(ComparableFloatRef(&y), ComparableFloatRef(&z.real));
    assert_eq!(o, o_re);
    let (y, o) = x.sin_with_period_prec_round_ref(u, prec_im, rm_im);
    assert_eq!(ComparableFloatRef(&y), ComparableFloatRef(&z.imaginary));
    assert_eq!(o, o_im);
    // - agrees with the function for any absolute value
    let (z_alt, o_re_alt, o_im_alt) = ComplexFloat::from_polar_form_with_period_prec_round_ref(
        &Float::ONE,
        &x,
        u,
        prec_re,
        prec_im,
        rm_re,
        rm_im,
    );
    assert_eq!(
        ComparableComplexFloatRef(&z_alt),
        ComparableComplexFloatRef(&z)
    );
    assert_eq!(o_re_alt, o_re);
    assert_eq!(o_im_alt, o_im);
    if !x.is_nan() {
        // - f(-x) = conj(f(x))
        let (z_alt, o_re_alt, o_im_alt) =
            ComplexFloat::cis_with_period_prec_round(-&x, u, prec_re, prec_im, rm_re, -rm_im);
        assert_eq!(
            ComparableComplexFloatRef(&z_alt),
            ComparableComplexFloatRef(&(&z).conjugate())
        );
        assert_eq!(o_re_alt, o_re);
        assert_eq!(o_im_alt, o_im.reverse());
    }
}

#[test]
fn cis_with_period_prec_round_properties() {
    float_cis_with_period_part_precs_and_rms_gen()
        .test_properties(cis_with_period_prec_round_helper);
}

#[allow(clippy::needless_pass_by_value)]
fn cis_with_period_prec_helper((x, u, prec_re, prec_im): (Float, u64, u64, u64)) {
    let (z, o_re, o_im) = ComplexFloat::cis_with_period_prec_ref(&x, u, prec_re, prec_im);
    assert!(z.is_valid());
    let (z_alt, o_re_alt, o_im_alt) =
        ComplexFloat::cis_with_period_prec(x.clone(), u, prec_re, prec_im);
    assert_eq!(
        ComparableComplexFloatRef(&z_alt),
        ComparableComplexFloatRef(&z)
    );
    assert_eq!(o_re_alt, o_re);
    assert_eq!(o_im_alt, o_im);
    let (z_alt, o_re_alt, o_im_alt) =
        ComplexFloat::cis_with_period_prec_round_ref(&x, u, prec_re, prec_im, Nearest, Nearest);
    assert_eq!(
        ComparableComplexFloatRef(&z_alt),
        ComparableComplexFloatRef(&z)
    );
    assert_eq!(o_re_alt, o_re);
    assert_eq!(o_im_alt, o_im);
}

#[test]
fn cis_with_period_prec_properties() {
    float_period_part_precs_gen().test_properties(cis_with_period_prec_helper);
}

#[allow(clippy::needless_pass_by_value)]
fn cis_with_period_round_helper((x, u, rm_re, rm_im): (Float, u64, RoundingMode, RoundingMode)) {
    let (z, o_re, o_im) = ComplexFloat::cis_with_period_round_ref(&x, u, rm_re, rm_im);
    assert!(z.is_valid());
    let (z_alt, o_re_alt, o_im_alt) =
        ComplexFloat::cis_with_period_round(x.clone(), u, rm_re, rm_im);
    assert_eq!(
        ComparableComplexFloatRef(&z_alt),
        ComparableComplexFloatRef(&z)
    );
    assert_eq!(o_re_alt, o_re);
    assert_eq!(o_im_alt, o_im);
    let prec = x.significant_bits();
    let (z_alt, o_re_alt, o_im_alt) =
        ComplexFloat::cis_with_period_prec_round_ref(&x, u, prec, prec, rm_re, rm_im);
    assert_eq!(
        ComparableComplexFloatRef(&z_alt),
        ComparableComplexFloatRef(&z)
    );
    assert_eq!(o_re_alt, o_re);
    assert_eq!(o_im_alt, o_im);
}

#[test]
fn cis_with_period_round_properties() {
    float_cis_with_period_rms_gen().test_properties(cis_with_period_round_helper);
}

#[test]
fn test_cis_pi_prec_round() {
    let test = |s,
                prec_re: u64,
                prec_im: u64,
                rm_re,
                rm_im,
                out: &str,
                o_re_out: Ordering,
                o_im_out: Ordering| {
        let x = Float::from_str(s).unwrap();
        for (z, o_re, o_im) in [
            ComplexFloat::cis_pi_prec_round_ref(&x, prec_re, prec_im, rm_re, rm_im),
            ComplexFloat::cis_pi_prec_round(x.clone(), prec_re, prec_im, rm_re, rm_im),
        ] {
            assert!(z.is_valid());
            assert_eq!(ComparableComplexFloatRef(&z).to_string(), out);
            assert_eq!(o_re, o_re_out);
            assert_eq!(o_im, o_im_out);
        }
    };
    test("0.7", 1, 1, Floor, Ceiling, "-1.0#1+1.0#1i", Less, Greater);
    test(
        "0.7",
        1,
        1,
        Ceiling,
        Floor,
        "-0.50#1+0.50#1i",
        Greater,
        Less,
    );
    test("0.7", 1, 1, Down, Up, "-0.50#1+1.0#1i", Greater, Greater);
    test("0.7", 1, 1, Up, Down, "-1.0#1+0.50#1i", Less, Less);
    test(
        "0.7",
        1,
        1,
        Nearest,
        Nearest,
        "-0.50#1+1.0#1i",
        Greater,
        Greater,
    );
    test(
        "0.7",
        1,
        100,
        Floor,
        Ceiling,
        "-1.0#1+0.83146961230254523707878837761816#100i",
        Less,
        Greater,
    );
    test(
        "0.7",
        1,
        100,
        Ceiling,
        Floor,
        "-0.50#1+0.83146961230254523707878837761737#100i",
        Greater,
        Less,
    );
    test(
        "0.7",
        1,
        100,
        Down,
        Up,
        "-0.50#1+0.83146961230254523707878837761816#100i",
        Greater,
        Greater,
    );
    test(
        "0.7",
        1,
        100,
        Up,
        Down,
        "-1.0#1+0.83146961230254523707878837761737#100i",
        Less,
        Less,
    );
    test(
        "0.7",
        1,
        100,
        Nearest,
        Nearest,
        "-0.50#1+0.83146961230254523707878837761816#100i",
        Greater,
        Greater,
    );
    test(
        "0.7",
        100,
        1,
        Floor,
        Ceiling,
        "-0.55557023301960222474283081394853#100+1.0#1i",
        Less,
        Greater,
    );
    test(
        "0.7",
        100,
        1,
        Ceiling,
        Floor,
        "-0.55557023301960222474283081394775#100+0.50#1i",
        Greater,
        Less,
    );
    test(
        "0.7",
        100,
        1,
        Down,
        Up,
        "-0.55557023301960222474283081394775#100+1.0#1i",
        Greater,
        Greater,
    );
    test(
        "0.7",
        100,
        1,
        Up,
        Down,
        "-0.55557023301960222474283081394853#100+0.50#1i",
        Less,
        Less,
    );
    test(
        "0.7",
        100,
        1,
        Nearest,
        Nearest,
        "-0.55557023301960222474283081394853#100+1.0#1i",
        Less,
        Greater,
    );
    test(
        "0.7",
        20,
        53,
        Floor,
        Ceiling,
        "-0.55557060#20+0.83146961230254535#53i",
        Less,
        Greater,
    );
    test(
        "0.7",
        20,
        53,
        Ceiling,
        Floor,
        "-0.55556965#20+0.83146961230254524#53i",
        Greater,
        Less,
    );
    test(
        "0.7",
        20,
        53,
        Down,
        Up,
        "-0.55556965#20+0.83146961230254535#53i",
        Greater,
        Greater,
    );
    test(
        "0.7",
        20,
        53,
        Up,
        Down,
        "-0.55557060#20+0.83146961230254524#53i",
        Less,
        Less,
    );
    test(
        "0.7",
        20,
        53,
        Nearest,
        Nearest,
        "-0.55557060#20+0.83146961230254524#53i",
        Less,
        Less,
    );
    test("0.0", 10, 5, Nearest, Floor, "1.0000#10", Equal, Equal);
    test(
        "-0.0",
        10,
        5,
        Nearest,
        Floor,
        "1.0000#10-0.0i",
        Equal,
        Equal,
    );
    test("NaN", 10, 5, Nearest, Floor, "NaN+NaN*i", Equal, Equal);
    test("Infinity", 10, 5, Nearest, Floor, "NaN+NaN*i", Equal, Equal);
    test(
        "-Infinity",
        10,
        5,
        Nearest,
        Floor,
        "NaN+NaN*i",
        Equal,
        Equal,
    );
    test("1.0", 10, 5, Nearest, Floor, "-1.0000#10", Equal, Equal);
    test(
        "-1.0",
        10,
        5,
        Nearest,
        Floor,
        "-1.0000#10-0.0i",
        Equal,
        Equal,
    );
    test("0.5", 10, 5, Nearest, Floor, "1.00#5i", Equal, Equal);
    test("-0.5", 10, 5, Nearest, Floor, "-1.00#5i", Equal, Equal);
    test(
        "0.25",
        10,
        5,
        Nearest,
        Floor,
        "0.70703#10+0.688#5i",
        Less,
        Less,
    );
    test(
        "-0.75",
        10,
        5,
        Nearest,
        Floor,
        "-0.70703#10-0.719#5i",
        Greater,
        Less,
    );
    test("2.0", 10, 5, Nearest, Floor, "1.0000#10", Equal, Equal);
    test("3.0", 10, 5, Nearest, Floor, "-1.0000#10", Equal, Equal);
    test("100.0", 10, 5, Nearest, Floor, "1.0000#10", Equal, Equal);
    test(
        "3.1415927",
        10,
        5,
        Nearest,
        Floor,
        "-0.90234#10-0.438#5i",
        Greater,
        Less,
    );
    test(
        "-1.5707964",
        10,
        5,
        Nearest,
        Floor,
        "0.22070#10+0.969#5i",
        Greater,
        Less,
    );
    test(
        "1.0e-20",
        10,
        5,
        Nearest,
        Floor,
        "1.0000#10+3.05e-20#5i",
        Greater,
        Less,
    );
    test(
        "-1.0e20",
        10,
        5,
        Nearest,
        Floor,
        "1.0000#10-0.0i",
        Equal,
        Equal,
    );
    test("0.5", 1, 1, Exact, Exact, "1.0#1i", Equal, Equal);
    test("-1.0", 1, 1, Exact, Exact, "-1.0#1-0.0i", Equal, Equal);
    test("NaN", 1, 1, Exact, Exact, "NaN+NaN*i", Equal, Equal);
}

#[test]
fn test_cis_pi_prec() {
    let test =
        |s, prec_re: u64, prec_im: u64, out: &str, o_re_out: Ordering, o_im_out: Ordering| {
            let x = Float::from_str(s).unwrap();
            for (z, o_re, o_im) in [
                ComplexFloat::cis_pi_prec_ref(&x, prec_re, prec_im),
                ComplexFloat::cis_pi_prec(x.clone(), prec_re, prec_im),
            ] {
                assert!(z.is_valid());
                assert_eq!(ComparableComplexFloatRef(&z).to_string(), out);
                assert_eq!(o_re, o_re_out);
                assert_eq!(o_im, o_im_out);
            }
        };
    test("0.7", 1, 1, "-0.50#1+1.0#1i", Greater, Greater);
    test(
        "0.7",
        1,
        100,
        "-0.50#1+0.83146961230254523707878837761816#100i",
        Greater,
        Greater,
    );
    test(
        "0.7",
        100,
        1,
        "-0.55557023301960222474283081394853#100+1.0#1i",
        Less,
        Greater,
    );
    test(
        "0.7",
        20,
        53,
        "-0.55557060#20+0.83146961230254524#53i",
        Less,
        Less,
    );
    test("0.0", 10, 5, "1.0000#10", Equal, Equal);
    test("-0.0", 10, 5, "1.0000#10-0.0i", Equal, Equal);
    test("NaN", 10, 5, "NaN+NaN*i", Equal, Equal);
    test("Infinity", 10, 5, "NaN+NaN*i", Equal, Equal);
    test("-Infinity", 10, 5, "NaN+NaN*i", Equal, Equal);
    test("1.0", 10, 5, "-1.0000#10", Equal, Equal);
    test("-1.0", 10, 5, "-1.0000#10-0.0i", Equal, Equal);
    test("0.5", 10, 5, "1.00#5i", Equal, Equal);
    test("-0.5", 10, 5, "-1.00#5i", Equal, Equal);
    test("0.25", 10, 5, "0.70703#10+0.719#5i", Less, Greater);
    test("-0.75", 10, 5, "-0.70703#10-0.719#5i", Greater, Less);
    test("2.0", 10, 5, "1.0000#10", Equal, Equal);
    test("3.0", 10, 5, "-1.0000#10", Equal, Equal);
    test("100.0", 10, 5, "1.0000#10", Equal, Equal);
    test("3.1415927", 10, 5, "-0.90234#10-0.438#5i", Greater, Less);
    test("-1.5707964", 10, 5, "0.22070#10+0.969#5i", Greater, Less);
    test("1.0e-20", 10, 5, "1.0000#10+3.05e-20#5i", Greater, Less);
    test("-1.0e20", 10, 5, "1.0000#10-0.0i", Equal, Equal);
}

#[test]
fn test_cis_pi_round() {
    let test = |s, rm_re, rm_im, out: &str, o_re_out: Ordering, o_im_out: Ordering| {
        let x = Float::from_str(s).unwrap();
        for (z, o_re, o_im) in [
            ComplexFloat::cis_pi_round_ref(&x, rm_re, rm_im),
            ComplexFloat::cis_pi_round(x.clone(), rm_re, rm_im),
        ] {
            assert!(z.is_valid());
            assert_eq!(ComparableComplexFloatRef(&z).to_string(), out);
            assert_eq!(o_re, o_re_out);
            assert_eq!(o_im, o_im_out);
        }
    };
    test("0.7", Floor, Ceiling, "-0.562#4+0.875#4i", Less, Greater);
    test("0.7", Ceiling, Floor, "-0.500#4+0.812#4i", Greater, Less);
    test("0.7", Down, Up, "-0.500#4+0.875#4i", Greater, Greater);
    test("0.7", Up, Down, "-0.562#4+0.812#4i", Less, Less);
    test("0.7", Nearest, Nearest, "-0.562#4+0.812#4i", Less, Less);
    test("0.0", Nearest, Floor, "1.0#1", Equal, Equal);
    test("-0.0", Nearest, Floor, "1.0#1-0.0i", Equal, Equal);
    test("NaN", Nearest, Floor, "NaN+NaN*i", Equal, Equal);
    test("Infinity", Nearest, Floor, "NaN+NaN*i", Equal, Equal);
    test("-Infinity", Nearest, Floor, "NaN+NaN*i", Equal, Equal);
    test("1.0", Nearest, Floor, "-1.0#1", Equal, Equal);
    test("-1.0", Nearest, Floor, "-1.0#1-0.0i", Equal, Equal);
    test("0.5", Nearest, Floor, "1.0#1i", Equal, Equal);
    test("-0.5", Nearest, Floor, "-1.0#1i", Equal, Equal);
    test("0.25", Nearest, Floor, "0.50#1+0.50#1i", Less, Less);
    test("-0.75", Nearest, Floor, "-0.75#2-0.75#2i", Less, Less);
    test("2.0", Nearest, Floor, "1.0#1", Equal, Equal);
    test("3.0", Nearest, Floor, "-1.0#2", Equal, Equal);
    test("100.0", Nearest, Floor, "1.00#5", Equal, Equal);
    test(
        "3.1415927",
        Nearest,
        Floor,
        "-0.9026852846#27-0.4303013831#27i",
        Less,
        Less,
    );
    test(
        "-1.5707964",
        Nearest,
        Floor,
        "0.2205842659#27+0.9753679186#27i",
        Less,
        Less,
    );
    test(
        "1.0e-20",
        Nearest,
        Floor,
        "1.000#7+3.092e-20#7i",
        Greater,
        Less,
    );
    test("-1.0e20", Nearest, Floor, "1.000#7-0.0i", Equal, Equal);
}

#[test]
#[should_panic]
fn cis_pi_prec_round_fail_1() {
    let x = Float::from_str("0.7").unwrap();
    ComplexFloat::cis_pi_prec_round(x, 0, 10, Floor, Floor);
}

#[test]
#[should_panic]
fn cis_pi_prec_round_ref_fail_1() {
    let x = Float::from_str("0.7").unwrap();
    ComplexFloat::cis_pi_prec_round_ref(&x, 0, 10, Floor, Floor);
}

#[test]
#[should_panic]
fn cis_pi_prec_round_fail_2() {
    let x = Float::from_str("0.7").unwrap();
    ComplexFloat::cis_pi_prec_round(x, 10, 0, Floor, Floor);
}

#[test]
#[should_panic]
fn cis_pi_prec_round_ref_fail_2() {
    let x = Float::from_str("0.7").unwrap();
    ComplexFloat::cis_pi_prec_round_ref(&x, 10, 0, Floor, Floor);
}

#[test]
#[should_panic]
fn cis_pi_prec_round_fail_3() {
    let x = Float::from_str("0.7").unwrap();
    ComplexFloat::cis_pi_prec_round(x, 5, 5, Exact, Floor);
}

#[test]
#[should_panic]
fn cis_pi_prec_round_ref_fail_3() {
    let x = Float::from_str("0.7").unwrap();
    ComplexFloat::cis_pi_prec_round_ref(&x, 5, 5, Exact, Floor);
}

#[test]
#[should_panic]
fn cis_pi_prec_round_fail_4() {
    let x = Float::from_str("0.7").unwrap();
    ComplexFloat::cis_pi_prec_round(x, 5, 5, Floor, Exact);
}

#[test]
#[should_panic]
fn cis_pi_prec_round_ref_fail_4() {
    let x = Float::from_str("0.7").unwrap();
    ComplexFloat::cis_pi_prec_round_ref(&x, 5, 5, Floor, Exact);
}

#[test]
#[should_panic]
fn cis_pi_prec_fail_1() {
    let x = Float::from_str("0.7").unwrap();
    ComplexFloat::cis_pi_prec(x, 0, 10);
}

#[test]
#[should_panic]
fn cis_pi_prec_ref_fail_1() {
    let x = Float::from_str("0.7").unwrap();
    ComplexFloat::cis_pi_prec_ref(&x, 0, 10);
}

#[test]
#[should_panic]
fn cis_pi_prec_fail_2() {
    let x = Float::from_str("0.7").unwrap();
    ComplexFloat::cis_pi_prec(x, 10, 0);
}

#[test]
#[should_panic]
fn cis_pi_prec_ref_fail_2() {
    let x = Float::from_str("0.7").unwrap();
    ComplexFloat::cis_pi_prec_ref(&x, 10, 0);
}

#[test]
#[should_panic]
fn cis_pi_round_fail_1() {
    let x = Float::from_str("0.7").unwrap();
    ComplexFloat::cis_pi_round(x, Exact, Floor);
}

#[test]
#[should_panic]
fn cis_pi_round_ref_fail_1() {
    let x = Float::from_str("0.7").unwrap();
    ComplexFloat::cis_pi_round_ref(&x, Exact, Floor);
}

#[test]
#[should_panic]
fn cis_pi_round_fail_2() {
    let x = Float::from_str("0.7").unwrap();
    ComplexFloat::cis_pi_round(x, Floor, Exact);
}

#[test]
#[should_panic]
fn cis_pi_round_ref_fail_2() {
    let x = Float::from_str("0.7").unwrap();
    ComplexFloat::cis_pi_round_ref(&x, Floor, Exact);
}

#[allow(clippy::needless_pass_by_value)]
fn cis_pi_prec_round_helper(
    (x, prec_re, prec_im, rm_re, rm_im): (Float, u64, u64, RoundingMode, RoundingMode),
) {
    let (z, o_re, o_im) = ComplexFloat::cis_pi_prec_round_ref(&x, prec_re, prec_im, rm_re, rm_im);
    assert!(z.is_valid());
    let (z_alt, o_re_alt, o_im_alt) =
        ComplexFloat::cis_pi_prec_round(x.clone(), prec_re, prec_im, rm_re, rm_im);
    assert_eq!(
        ComparableComplexFloatRef(&z_alt),
        ComparableComplexFloatRef(&z)
    );
    assert_eq!(o_re_alt, o_re);
    assert_eq!(o_im_alt, o_im);
    // - the parts are the cosine and the sine
    let (y, o) = x.cos_pi_prec_round_ref(prec_re, rm_re);
    assert_eq!(ComparableFloatRef(&y), ComparableFloatRef(&z.real));
    assert_eq!(o, o_re);
    let (y, o) = x.sin_pi_prec_round_ref(prec_im, rm_im);
    assert_eq!(ComparableFloatRef(&y), ComparableFloatRef(&z.imaginary));
    assert_eq!(o, o_im);
    // - agrees with the function for any absolute value
    let (z_alt, o_re_alt, o_im_alt) = ComplexFloat::from_polar_form_pi_prec_round_ref(
        &Float::ONE,
        &x,
        prec_re,
        prec_im,
        rm_re,
        rm_im,
    );
    assert_eq!(
        ComparableComplexFloatRef(&z_alt),
        ComparableComplexFloatRef(&z)
    );
    assert_eq!(o_re_alt, o_re);
    assert_eq!(o_im_alt, o_im);
    if !x.is_nan() {
        // - f(-x) = conj(f(x))
        let (z_alt, o_re_alt, o_im_alt) =
            ComplexFloat::cis_pi_prec_round(-&x, prec_re, prec_im, rm_re, -rm_im);
        assert_eq!(
            ComparableComplexFloatRef(&z_alt),
            ComparableComplexFloatRef(&(&z).conjugate())
        );
        assert_eq!(o_re_alt, o_re);
        assert_eq!(o_im_alt, o_im.reverse());
    }
    // - agrees with the function for angles with a period of 2
    let (z_alt, o_re_alt, o_im_alt) =
        ComplexFloat::cis_with_period_prec_round_ref(&x, 2, prec_re, prec_im, rm_re, rm_im);
    assert_eq!(
        ComparableComplexFloatRef(&z_alt),
        ComparableComplexFloatRef(&z)
    );
    assert_eq!(o_re_alt, o_re);
    assert_eq!(o_im_alt, o_im);
}

#[test]
fn cis_pi_prec_round_properties() {
    float_cis_pi_part_precs_and_rms_gen().test_properties(cis_pi_prec_round_helper);
}

#[allow(clippy::needless_pass_by_value)]
fn cis_pi_prec_helper((x, prec_re, prec_im): (Float, u64, u64)) {
    let (z, o_re, o_im) = ComplexFloat::cis_pi_prec_ref(&x, prec_re, prec_im);
    assert!(z.is_valid());
    let (z_alt, o_re_alt, o_im_alt) = ComplexFloat::cis_pi_prec(x.clone(), prec_re, prec_im);
    assert_eq!(
        ComparableComplexFloatRef(&z_alt),
        ComparableComplexFloatRef(&z)
    );
    assert_eq!(o_re_alt, o_re);
    assert_eq!(o_im_alt, o_im);
    let (z_alt, o_re_alt, o_im_alt) =
        ComplexFloat::cis_pi_prec_round_ref(&x, prec_re, prec_im, Nearest, Nearest);
    assert_eq!(
        ComparableComplexFloatRef(&z_alt),
        ComparableComplexFloatRef(&z)
    );
    assert_eq!(o_re_alt, o_re);
    assert_eq!(o_im_alt, o_im);
}

#[test]
fn cis_pi_prec_properties() {
    float_part_precs_gen().test_properties(cis_pi_prec_helper);
}

#[allow(clippy::needless_pass_by_value)]
fn cis_pi_round_helper((x, rm_re, rm_im): (Float, RoundingMode, RoundingMode)) {
    let (z, o_re, o_im) = ComplexFloat::cis_pi_round_ref(&x, rm_re, rm_im);
    assert!(z.is_valid());
    let (z_alt, o_re_alt, o_im_alt) = ComplexFloat::cis_pi_round(x.clone(), rm_re, rm_im);
    assert_eq!(
        ComparableComplexFloatRef(&z_alt),
        ComparableComplexFloatRef(&z)
    );
    assert_eq!(o_re_alt, o_re);
    assert_eq!(o_im_alt, o_im);
    let prec = x.significant_bits();
    let (z_alt, o_re_alt, o_im_alt) =
        ComplexFloat::cis_pi_prec_round_ref(&x, prec, prec, rm_re, rm_im);
    assert_eq!(
        ComparableComplexFloatRef(&z_alt),
        ComparableComplexFloatRef(&z)
    );
    assert_eq!(o_re_alt, o_re);
    assert_eq!(o_im_alt, o_im);
}

#[test]
fn cis_pi_round_properties() {
    float_cis_pi_rms_gen().test_properties(cis_pi_round_helper);
}

// Tiny angles, angles close to a multiple of a quarter of a turn, and large ones.
#[test]
fn cis_extreme() {
    let test = |s, rm_re, rm_im, out: &str, o_re_out: Ordering, o_im_out: Ordering| {
        let x = Float::from_string_base(16, s).unwrap();
        let (z, o_re, o_im) = ComplexFloat::cis_prec_round_ref(&x, 5, 10, rm_re, rm_im);
        oracle_row!(
            "azurite",
            "az_complex_float",
            "ComplexFloat::cis_prec_round_ref(&{:#x}, 5, 10, {rm_re}, {rm_im}) = ({:#x}, {o_re:?}, \
            {o_im:?})",
            ComparableFloatRef(&x),
            ComparableComplexFloatRef(&z)
        );
        assert!(z.is_valid());
        assert_eq!(ComparableComplexFloatRef(&z).to_string_base(16), out);
        assert_eq!(o_re, o_re_out);
        assert_eq!(o_im, o_im_out);
    };
    test(
        "1.0E-100000000",
        Floor,
        Ceiling,
        "0.f8+1.000E-100000000i",
        Less,
        Greater,
    );
    test(
        "1.0E-100000000",
        Ceiling,
        Floor,
        "1.0+f.fcE-100000001i",
        Greater,
        Less,
    );
    test(
        "1.0E-100000000",
        Down,
        Up,
        "0.f8+1.000E-100000000i",
        Less,
        Greater,
    );
    test(
        "1.0E-100000000",
        Up,
        Down,
        "1.0+f.fcE-100000001i",
        Greater,
        Less,
    );
    test(
        "1.0E-100000000",
        Nearest,
        Nearest,
        "1.0+1.000E-100000000i",
        Greater,
        Greater,
    );
    test(
        "-1.0E-100000000",
        Floor,
        Ceiling,
        "0.f8-f.fcE-100000001i",
        Less,
        Greater,
    );
    test(
        "-1.0E-100000000",
        Ceiling,
        Floor,
        "1.0-1.000E-100000000i",
        Greater,
        Less,
    );
    test(
        "-1.0E-100000000",
        Down,
        Up,
        "0.f8-1.000E-100000000i",
        Less,
        Less,
    );
    test(
        "-1.0E-100000000",
        Up,
        Down,
        "1.0-f.fcE-100000001i",
        Greater,
        Greater,
    );
    test(
        "-1.0E-100000000",
        Nearest,
        Nearest,
        "1.0-1.000E-100000000i",
        Greater,
        Less,
    );
    test(
        "3.0E-100000000",
        Floor,
        Ceiling,
        "0.f8+3.00E-100000000i",
        Less,
        Greater,
    );
    test(
        "3.0E-100000000",
        Ceiling,
        Floor,
        "1.0+2.ffE-100000000i",
        Greater,
        Less,
    );
    test(
        "3.0E-100000000",
        Down,
        Up,
        "0.f8+3.00E-100000000i",
        Less,
        Greater,
    );
    test(
        "3.0E-100000000",
        Up,
        Down,
        "1.0+2.ffE-100000000i",
        Greater,
        Less,
    );
    test(
        "3.0E-100000000",
        Nearest,
        Nearest,
        "1.0+3.00E-100000000i",
        Greater,
        Greater,
    );
    test("1.0E-10", Floor, Ceiling, "0.f8+1.000E-10i", Less, Greater);
    test("1.0E-10", Ceiling, Floor, "1.0+f.fcE-11i", Greater, Less);
    test("1.0E-10", Down, Up, "0.f8+1.000E-10i", Less, Greater);
    test("1.0E-10", Up, Down, "1.0+f.fcE-11i", Greater, Less);
    test(
        "1.0E-10",
        Nearest,
        Nearest,
        "1.0+1.000E-10i",
        Greater,
        Greater,
    );
    test(
        "1.921fb54442d18469898cc517",
        Floor,
        Ceiling,
        "1.bE-26+1.000i",
        Less,
        Greater,
    );
    test(
        "1.921fb54442d18469898cc517",
        Ceiling,
        Floor,
        "1.cE-26+0.ffci",
        Greater,
        Less,
    );
    test(
        "1.921fb54442d18469898cc517",
        Down,
        Up,
        "1.bE-26+1.000i",
        Less,
        Greater,
    );
    test(
        "1.921fb54442d18469898cc517",
        Up,
        Down,
        "1.cE-26+0.ffci",
        Greater,
        Less,
    );
    test(
        "1.921fb54442d18469898cc517",
        Nearest,
        Nearest,
        "1.cE-26+1.000i",
        Greater,
        Greater,
    );
    test(
        "-3.243f6a8885a308d313198a2e",
        Floor,
        Ceiling,
        "-1.0-3.70E-26i",
        Less,
        Greater,
    );
    test(
        "-3.243f6a8885a308d313198a2e",
        Ceiling,
        Floor,
        "-0.f8-3.71E-26i",
        Greater,
        Less,
    );
    test(
        "-3.243f6a8885a308d313198a2e",
        Down,
        Up,
        "-0.f8-3.71E-26i",
        Greater,
        Less,
    );
    test(
        "-3.243f6a8885a308d313198a2e",
        Up,
        Down,
        "-1.0-3.70E-26i",
        Less,
        Greater,
    );
    test(
        "-3.243f6a8885a308d313198a2e",
        Nearest,
        Nearest,
        "-1.0-3.70E-26i",
        Less,
        Greater,
    );
    test("1.0E+20", Floor, Ceiling, "0.80-0.db8i", Less, Greater);
    test("1.0E+20", Ceiling, Floor, "0.88-0.dbci", Greater, Less);
    test("1.0E+20", Down, Up, "0.80-0.dbci", Less, Less);
    test("1.0E+20", Up, Down, "0.88-0.db8i", Greater, Greater);
    test("1.0E+20", Nearest, Nearest, "0.80-0.dbci", Less, Less);
    test("-7.0E+30", Floor, Ceiling, "0.e8-0.6a8i", Less, Greater);
    test("-7.0E+30", Ceiling, Floor, "0.f0-0.6aai", Greater, Less);
    test("-7.0E+30", Down, Up, "0.e8-0.6aai", Less, Less);
    test("-7.0E+30", Up, Down, "0.f0-0.6a8i", Greater, Greater);
    test("-7.0E+30", Nearest, Nearest, "0.e8-0.6aai", Less, Less);
    test(
        "1.0E-268435456",
        Floor,
        Ceiling,
        "0.f8+1.000E-268435456i",
        Less,
        Greater,
    );
    test("1.0E-268435456", Ceiling, Floor, "1.0", Greater, Less);
    test(
        "1.0E-268435456",
        Down,
        Up,
        "0.f8+1.000E-268435456i",
        Less,
        Greater,
    );
    test("1.0E-268435456", Up, Down, "1.0", Greater, Less);
    test(
        "1.0E-268435456",
        Nearest,
        Nearest,
        "1.0+1.000E-268435456i",
        Greater,
        Greater,
    );
}

// Tiny angles, angles close to a multiple of a quarter of a turn, and large ones.
#[test]
fn cis_pi_extreme() {
    let test = |s, rm_re, rm_im, out: &str, o_re_out: Ordering, o_im_out: Ordering| {
        let x = Float::from_string_base(16, s).unwrap();
        let (z, o_re, o_im) = ComplexFloat::cis_pi_prec_round_ref(&x, 5, 10, rm_re, rm_im);
        oracle_row!(
            "azurite",
            "az_complex_float",
            "ComplexFloat::cis_pi_prec_round_ref(&{:#x}, 5, 10, {rm_re}, {rm_im}) = ({:#x}, \
            {o_re:?}, {o_im:?})",
            ComparableFloatRef(&x),
            ComparableComplexFloatRef(&z)
        );
        assert!(z.is_valid());
        assert_eq!(ComparableComplexFloatRef(&z).to_string_base(16), out);
        assert_eq!(o_re, o_re_out);
        assert_eq!(o_im, o_im_out);
    };
    test(
        "1.0E-100000000",
        Floor,
        Ceiling,
        "0.f8+3.25E-100000000i",
        Less,
        Greater,
    );
    test(
        "1.0E-100000000",
        Ceiling,
        Floor,
        "1.0+3.24E-100000000i",
        Greater,
        Less,
    );
    test(
        "1.0E-100000000",
        Down,
        Up,
        "0.f8+3.25E-100000000i",
        Less,
        Greater,
    );
    test(
        "1.0E-100000000",
        Up,
        Down,
        "1.0+3.24E-100000000i",
        Greater,
        Less,
    );
    test(
        "1.0E-100000000",
        Nearest,
        Nearest,
        "1.0+3.24E-100000000i",
        Greater,
        Less,
    );
    test(
        "-1.0E-100000000",
        Floor,
        Ceiling,
        "0.f8-3.24E-100000000i",
        Less,
        Greater,
    );
    test(
        "-1.0E-100000000",
        Ceiling,
        Floor,
        "1.0-3.25E-100000000i",
        Greater,
        Less,
    );
    test(
        "-1.0E-100000000",
        Down,
        Up,
        "0.f8-3.25E-100000000i",
        Less,
        Less,
    );
    test(
        "-1.0E-100000000",
        Up,
        Down,
        "1.0-3.24E-100000000i",
        Greater,
        Greater,
    );
    test(
        "-1.0E-100000000",
        Nearest,
        Nearest,
        "1.0-3.24E-100000000i",
        Greater,
        Greater,
    );
    test(
        "3.0E-100000000",
        Floor,
        Ceiling,
        "0.f8+9.70E-100000000i",
        Less,
        Greater,
    );
    test(
        "3.0E-100000000",
        Ceiling,
        Floor,
        "1.0+9.6cE-100000000i",
        Greater,
        Less,
    );
    test(
        "3.0E-100000000",
        Down,
        Up,
        "0.f8+9.70E-100000000i",
        Less,
        Greater,
    );
    test(
        "3.0E-100000000",
        Up,
        Down,
        "1.0+9.6cE-100000000i",
        Greater,
        Less,
    );
    test(
        "3.0E-100000000",
        Nearest,
        Nearest,
        "1.0+9.6cE-100000000i",
        Greater,
        Less,
    );
    test("1.0E-10", Floor, Ceiling, "0.f8+3.25E-10i", Less, Greater);
    test("1.0E-10", Ceiling, Floor, "1.0+3.24E-10i", Greater, Less);
    test("1.0E-10", Down, Up, "0.f8+3.25E-10i", Less, Greater);
    test("1.0E-10", Up, Down, "1.0+3.24E-10i", Greater, Less);
    test("1.0E-10", Nearest, Nearest, "1.0+3.24E-10i", Greater, Less);
    test(
        "1.921fb54442d18469898cc517",
        Floor,
        Ceiling,
        "0.38-0.f98i",
        Less,
        Greater,
    );
    test(
        "1.921fb54442d18469898cc517",
        Ceiling,
        Floor,
        "0.3a-0.f9ci",
        Greater,
        Less,
    );
    test(
        "1.921fb54442d18469898cc517",
        Down,
        Up,
        "0.38-0.f9ci",
        Less,
        Less,
    );
    test(
        "1.921fb54442d18469898cc517",
        Up,
        Down,
        "0.3a-0.f98i",
        Greater,
        Greater,
    );
    test(
        "1.921fb54442d18469898cc517",
        Nearest,
        Nearest,
        "0.38-0.f9ci",
        Less,
        Less,
    );
    test(
        "-3.243f6a8885a308d313198a2e",
        Floor,
        Ceiling,
        "-0.e8+0.6e4i",
        Less,
        Greater,
    );
    test(
        "-3.243f6a8885a308d313198a2e",
        Ceiling,
        Floor,
        "-0.e0+0.6e2i",
        Greater,
        Less,
    );
    test(
        "-3.243f6a8885a308d313198a2e",
        Down,
        Up,
        "-0.e0+0.6e4i",
        Greater,
        Greater,
    );
    test(
        "-3.243f6a8885a308d313198a2e",
        Up,
        Down,
        "-0.e8+0.6e2i",
        Less,
        Less,
    );
    test(
        "-3.243f6a8885a308d313198a2e",
        Nearest,
        Nearest,
        "-0.e8+0.6e2i",
        Less,
        Less,
    );
    test("1.0E+20", Floor, Ceiling, "1.0", Equal, Equal);
    test("1.0E+20", Ceiling, Floor, "1.0", Equal, Equal);
    test("1.0E+20", Down, Up, "1.0", Equal, Equal);
    test("1.0E+20", Up, Down, "1.0", Equal, Equal);
    test("1.0E+20", Nearest, Nearest, "1.0", Equal, Equal);
    test("-7.0E+30", Floor, Ceiling, "1.0-0.0i", Equal, Equal);
    test("-7.0E+30", Ceiling, Floor, "1.0-0.0i", Equal, Equal);
    test("-7.0E+30", Down, Up, "1.0-0.0i", Equal, Equal);
    test("-7.0E+30", Up, Down, "1.0-0.0i", Equal, Equal);
    test("-7.0E+30", Nearest, Nearest, "1.0-0.0i", Equal, Equal);
    test("1.0E+100000000", Floor, Ceiling, "1.0", Equal, Equal);
    test("1.0E+100000000", Ceiling, Floor, "1.0", Equal, Equal);
    test("1.0E+100000000", Down, Up, "1.0", Equal, Equal);
    test("1.0E+100000000", Up, Down, "1.0", Equal, Equal);
    test("1.0E+100000000", Nearest, Nearest, "1.0", Equal, Equal);
    test(
        "0.80000000000000000001",
        Floor,
        Ceiling,
        "-3.4E-20+1.000i",
        Less,
        Greater,
    );
    test(
        "0.80000000000000000001",
        Ceiling,
        Floor,
        "-3.2E-20+0.ffci",
        Greater,
        Less,
    );
    test(
        "0.80000000000000000001",
        Down,
        Up,
        "-3.2E-20+1.000i",
        Greater,
        Greater,
    );
    test(
        "0.80000000000000000001",
        Up,
        Down,
        "-3.4E-20+0.ffci",
        Less,
        Less,
    );
    test(
        "0.80000000000000000001",
        Nearest,
        Nearest,
        "-3.2E-20+1.000i",
        Greater,
        Greater,
    );
    test(
        "1.0E-268435456",
        Floor,
        Ceiling,
        "0.f8+3.25E-268435456i",
        Less,
        Greater,
    );
    test(
        "1.0E-268435456",
        Ceiling,
        Floor,
        "1.0+3.24E-268435456i",
        Greater,
        Less,
    );
    test(
        "1.0E-268435456",
        Down,
        Up,
        "0.f8+3.25E-268435456i",
        Less,
        Greater,
    );
    test(
        "1.0E-268435456",
        Up,
        Down,
        "1.0+3.24E-268435456i",
        Greater,
        Less,
    );
    test(
        "1.0E-268435456",
        Nearest,
        Nearest,
        "1.0+3.24E-268435456i",
        Greater,
        Less,
    );
}

#[test]
fn test_cis() {
    let test = |s, out: &str| {
        let x = Float::from_str(s).unwrap();
        for z in [ComplexFloat::cis(&x), ComplexFloat::cis(x.clone())] {
            assert!(z.is_valid());
            assert_eq!(ComparableComplexFloatRef(&z).to_string(), out);
        }
    };
    test("2.7182818", "-0.9117339030#27+0.4107813127#27i");
    test("0.0", "1.0#1");
    test("-0.0", "1.0#1-0.0i");
    test("NaN", "NaN+NaN*i");
    test("Infinity", "NaN+NaN*i");
    test("-Infinity", "NaN+NaN*i");
    test("1.0", "0.50#1+1.0#1i");
    test("-1.0", "0.50#1-1.0#1i");
    test("0.5", "1.0#1+0.50#1i");
    test("-0.5", "1.0#1-0.50#1i");
    test("0.25", "1.0#1+0.25#1i");
    test("-0.75", "0.75#2-0.75#2i");
    test("2.0", "-0.50#1+1.0#1i");
    test("3.0", "-1.0#2+0.12#2i");
    test("100.0", "0.875#5-0.500#5i");
    test("3.1415927", "-1.000000000#27-5.762045774e-8#27i");
    test("-1.5707964", "-7.351371245e-8#27-1.000000000#27i");
    test("1.0e-20", "1.000#7+9.953e-21#7i");
    test("-1.0e20", "0.8984#7-0.4453#7i");
}

#[test]
fn cis_properties() {
    float_gen().test_properties(|x| {
        let z = ComplexFloat::cis(&x);
        assert!(z.is_valid());
        assert_eq!(
            ComparableComplexFloatRef(&ComplexFloat::cis(x.clone())),
            ComparableComplexFloatRef(&z)
        );
        assert_eq!(
            ComparableComplexFloatRef(&ComplexFloat::cis_round_ref(&x, Nearest, Nearest).0),
            ComparableComplexFloatRef(&z)
        );
    });
}
