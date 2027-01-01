// Copyright © 2027 Mikhail Hogrefe
//
// This file is part of Malachite.
//
// Malachite is free software: you can redistribute it and/or modify it under the terms of the GNU
// Lesser General Public License (LGPL) as published by the Free Software Foundation; either version
// 3 of the License, or (at your option) any later version. See <https://www.gnu.org/licenses/>.

use core::str::FromStr;
use malachite_base::num::arithmetic::traits::Conjugate;
use malachite_base::num::conversion::traits::IsReal;
use malachite_base::rounding_modes::RoundingMode::{self, *};
use malachite_float::test_util::generators::{
    gaussian_rational_ln_gamma_part_precs_and_rms_gen, gaussian_rational_part_precs_gen,
};
use malachite_float::{ComparableComplexFloatRef, ComplexFloat, Float};
use malachite_q::gaussian_rational::GaussianRational;
use std::cmp::Ordering::{self, *};

#[test]
fn test_ln_gamma_gaussian_rational_prec_round() {
    let test = |s,
                prec_re: u64,
                prec_im: u64,
                rm_re,
                rm_im,
                out: &str,
                o_re_out: Ordering,
                o_im_out: Ordering| {
        let x = GaussianRational::from_str(s).unwrap();
        for (z, o_re, o_im) in [
            ComplexFloat::ln_gamma_gaussian_rational_prec_round(
                x.clone(),
                prec_re,
                prec_im,
                rm_re,
                rm_im,
            ),
            ComplexFloat::ln_gamma_gaussian_rational_prec_round_ref(
                &x, prec_re, prec_im, rm_re, rm_im,
            ),
        ] {
            assert!(z.is_valid());
            assert_eq!(ComparableComplexFloatRef(&z).to_string(), out);
            assert_eq!(o_re, o_re_out);
            assert_eq!(o_im, o_im_out);
        }
    };
    test(
        "1/3-19i/7",
        1,
        1,
        Floor,
        Ceiling,
        "-4.0#1+0.50#1i",
        Less,
        Greater,
    );
    test(
        "1/3-19i/7",
        1,
        1,
        Ceiling,
        Floor,
        "-2.0#1+0.25#1i",
        Greater,
        Less,
    );
    test(
        "1/3-19i/7",
        1,
        1,
        Down,
        Up,
        "-2.0#1+0.50#1i",
        Greater,
        Greater,
    );
    test("1/3-19i/7", 1, 1, Up, Down, "-4.0#1+0.25#1i", Less, Less);
    test(
        "1/3-19i/7",
        1,
        1,
        Nearest,
        Nearest,
        "-4.0#1+0.25#1i",
        Less,
        Less,
    );
    test(
        "1/3-19i/7",
        1,
        100,
        Floor,
        Ceiling,
        "-4.0#1+0.25548870615034820420307655137233#100i",
        Less,
        Greater,
    );
    test(
        "1/3-19i/7",
        1,
        100,
        Ceiling,
        Floor,
        "-2.0#1+0.25548870615034820420307655137193#100i",
        Greater,
        Less,
    );
    test(
        "1/3-19i/7",
        1,
        100,
        Down,
        Up,
        "-2.0#1+0.25548870615034820420307655137233#100i",
        Greater,
        Greater,
    );
    test(
        "1/3-19i/7",
        1,
        100,
        Up,
        Down,
        "-4.0#1+0.25548870615034820420307655137193#100i",
        Less,
        Less,
    );
    test(
        "1/3-19i/7",
        1,
        100,
        Nearest,
        Nearest,
        "-4.0#1+0.25548870615034820420307655137193#100i",
        Less,
        Less,
    );
    test(
        "1/3-19i/7",
        100,
        1,
        Floor,
        Ceiling,
        "-3.5102145475467999132929835029513#100+0.50#1i",
        Less,
        Greater,
    );
    test(
        "1/3-19i/7",
        100,
        1,
        Ceiling,
        Floor,
        "-3.5102145475467999132929835029482#100+0.25#1i",
        Greater,
        Less,
    );
    test(
        "1/3-19i/7",
        100,
        1,
        Down,
        Up,
        "-3.5102145475467999132929835029482#100+0.50#1i",
        Greater,
        Greater,
    );
    test(
        "1/3-19i/7",
        100,
        1,
        Up,
        Down,
        "-3.5102145475467999132929835029513#100+0.25#1i",
        Less,
        Less,
    );
    test(
        "1/3-19i/7",
        100,
        1,
        Nearest,
        Nearest,
        "-3.5102145475467999132929835029513#100+0.25#1i",
        Less,
        Less,
    );
    test(
        "1/3-19i/7",
        20,
        53,
        Floor,
        Ceiling,
        "-3.5102158#20+0.25548870615034824#53i",
        Less,
        Greater,
    );
    test(
        "1/3-19i/7",
        20,
        53,
        Ceiling,
        Floor,
        "-3.5102119#20+0.25548870615034819#53i",
        Greater,
        Less,
    );
    test(
        "1/3-19i/7",
        20,
        53,
        Down,
        Up,
        "-3.5102119#20+0.25548870615034824#53i",
        Greater,
        Greater,
    );
    test(
        "1/3-19i/7",
        20,
        53,
        Up,
        Down,
        "-3.5102158#20+0.25548870615034819#53i",
        Less,
        Less,
    );
    test(
        "1/3-19i/7",
        20,
        53,
        Nearest,
        Nearest,
        "-3.5102158#20+0.25548870615034819#53i",
        Less,
        Less,
    );
    test("1/3", 10, 5, Nearest, Floor, "0.98535#10", Less, Equal);
    test(
        "i/3",
        10,
        5,
        Nearest,
        Floor,
        "1.0098#10-1.75#5i",
        Less,
        Less,
    );
    test(
        "1/3+i/2",
        10,
        5,
        Nearest,
        Floor,
        "0.26416#10-1.06#5i",
        Less,
        Less,
    );
    test(
        "-1/3+5i/2",
        10,
        5,
        Nearest,
        Floor,
        "-3.7812#10-1.69#5i",
        Greater,
        Less,
    );
    test(
        "13i/7",
        10,
        5,
        Nearest,
        Floor,
        "-2.3086#10-1.56#5i",
        Less,
        Less,
    );
    test(
        "13/7",
        10,
        5,
        Nearest,
        Floor,
        "-0.053589#10",
        Greater,
        Equal,
    );
    test(
        "-13/7",
        10,
        5,
        Nearest,
        Floor,
        "1.4141#10-6.50#5i",
        Less,
        Less,
    );
    test("5/2", 10, 5, Nearest, Floor, "0.28467#10", Less, Equal);
    test("6", 10, 5, Nearest, Floor, "4.7891#10", Greater, Equal);
    test("-6", 10, 5, Nearest, Floor, "Infinity+NaN*i", Equal, Equal);
    test(
        "2i",
        10,
        5,
        Nearest,
        Floor,
        "-2.5703#10-1.50#5i",
        Less,
        Less,
    );
    test(
        "-5i/3",
        10,
        5,
        Nearest,
        Floor,
        "-1.9551#10+1.62#5i",
        Less,
        Less,
    );
    test(
        "-7/3",
        10,
        5,
        Nearest,
        Floor,
        "0.26660#10-9.50#5i",
        Less,
        Less,
    );
    test(
        "100/3+i/7",
        10,
        5,
        Nearest,
        Floor,
        "82.750#10+0.484#5i",
        Greater,
        Less,
    );
    test(
        "-100/3+i/7",
        10,
        5,
        Nearest,
        Floor,
        "-85.125#10-108.0#5i",
        Less,
        Less,
    );
    test(
        "1/7+100i/3",
        10,
        5,
        Nearest,
        Floor,
        "-52.688#10+80.0#5i",
        Greater,
        Less,
    );
    test(
        "1/3000000+i/7000000",
        10,
        5,
        Nearest,
        Floor,
        "14.828#10-0.406#5i",
        Less,
        Less,
    );
    test(
        "-1/3000000-i/7000000",
        10,
        5,
        Nearest,
        Floor,
        "14.828#10+2.62#5i",
        Less,
        Less,
    );
    test(
        "-3+i/1267650600228229401496703205376",
        10,
        5,
        Nearest,
        Floor,
        "67.500#10-11.0#5i",
        Less,
        Less,
    );
    test(
        "-6-3i/1267650600228229401496703205376",
        10,
        5,
        Nearest,
        Floor,
        "61.625#10+20.0#5i",
        Less,
        Less,
    );
    test(
        "3i/1267650600228229401496703205376",
        10,
        5,
        Nearest,
        Floor,
        "68.250#10-1.62#5i",
        Greater,
        Less,
    );
    test(
        "1/1267650600228229401496703205376+i/2535301200456458802993406410752",
        10,
        5,
        Nearest,
        Floor,
        "69.250#10-0.469#5i",
        Greater,
        Less,
    );
    test(
        "3+i/1267650600228229401496703205376",
        10,
        5,
        Nearest,
        Floor,
        "0.69336#10+7.15e-31#5i",
        Greater,
        Less,
    );
    test(
        "-1+i/3000000",
        10,
        5,
        Nearest,
        Floor,
        "14.922#10-4.75#5i",
        Greater,
        Less,
    );
    test(
        "-2-i/3000000",
        10,
        5,
        Nearest,
        Floor,
        "14.219#10+7.75#5i",
        Less,
        Less,
    );
    test(
        "-3+i/3000000",
        10,
        5,
        Nearest,
        Floor,
        "13.125#10-11.0#5i",
        Greater,
        Less,
    );
    test(
        "4+i/1000000000000000000000000000000",
        10,
        5,
        Nearest,
        Floor,
        "1.7910#10+1.23e-30#5i",
        Less,
        Less,
    );
    test(
        "1000000000000/7+i/4",
        10,
        5,
        Nearest,
        Floor,
        "3.5262e12#10+6.25#5i",
        Less,
        Less,
    );
    test("0", 10, 5, Nearest, Floor, "Infinity+NaN*i", Equal, Equal);
    test("1", 10, 5, Nearest, Floor, "0.0", Equal, Equal);
    test("-1", 10, 5, Nearest, Floor, "Infinity+NaN*i", Equal, Equal);
    test(
        "-1+i",
        10,
        5,
        Nearest,
        Floor,
        "-0.99707#10-4.25#5i",
        Greater,
        Less,
    );
    test("3", 10, 5, Nearest, Floor, "0.69336#10", Greater, Equal);
    test("-3", 10, 5, Nearest, Floor, "Infinity+NaN*i", Equal, Equal);
    test("-8", 10, 5, Nearest, Floor, "Infinity+NaN*i", Equal, Equal);
    test("8/27", 10, 5, Nearest, Floor, "1.1094#10", Greater, Equal);
    test(
        "-8/27",
        10,
        5,
        Nearest,
        Floor,
        "1.4727#10-3.25#5i",
        Less,
        Less,
    );
    test(
        "i",
        10,
        5,
        Nearest,
        Floor,
        "-0.65137#10-1.88#5i",
        Less,
        Less,
    );
    test(
        "-8i",
        10,
        5,
        Nearest,
        Floor,
        "-12.688#10-8.00#5i",
        Less,
        Less,
    );
    test(
        "1/2+i/3",
        10,
        5,
        Nearest,
        Floor,
        "0.33740#10-0.594#5i",
        Greater,
        Less,
    );
    test(
        "-7/5-i/9",
        10,
        5,
        Nearest,
        Floor,
        "0.91602#10+6.00#5i",
        Greater,
        Less,
    );
    test(
        "-2+2i",
        10,
        5,
        Nearest,
        Floor,
        "-4.4141#10-6.00#5i",
        Less,
        Less,
    );
    test(
        "3/4-i",
        10,
        5,
        Nearest,
        Floor,
        "-0.66113#10+0.594#5i",
        Greater,
        Less,
    );
    test(
        "1/1000003+i/7",
        10,
        5,
        Nearest,
        Floor,
        "1.9297#10-1.69#5i",
        Greater,
        Less,
    );
    test("2", 20, 20, Exact, Exact, "0.0", Equal, Equal);
    test("-3", 20, 20, Exact, Exact, "Infinity+NaN*i", Equal, Equal);
}

#[test]
fn test_ln_gamma_gaussian_rational_prec() {
    let test =
        |s, prec_re: u64, prec_im: u64, out: &str, o_re_out: Ordering, o_im_out: Ordering| {
            let x = GaussianRational::from_str(s).unwrap();
            for (z, o_re, o_im) in [
                ComplexFloat::ln_gamma_gaussian_rational_prec(x.clone(), prec_re, prec_im),
                ComplexFloat::ln_gamma_gaussian_rational_prec_ref(&x, prec_re, prec_im),
            ] {
                assert!(z.is_valid());
                assert_eq!(ComparableComplexFloatRef(&z).to_string(), out);
                assert_eq!(o_re, o_re_out);
                assert_eq!(o_im, o_im_out);
            }
        };
    test("1/3-19i/7", 1, 1, "-4.0#1+0.25#1i", Less, Less);
    test(
        "1/3-19i/7",
        1,
        100,
        "-4.0#1+0.25548870615034820420307655137193#100i",
        Less,
        Less,
    );
    test(
        "1/3-19i/7",
        100,
        1,
        "-3.5102145475467999132929835029513#100+0.25#1i",
        Less,
        Less,
    );
    test(
        "1/3-19i/7",
        20,
        53,
        "-3.5102158#20+0.25548870615034819#53i",
        Less,
        Less,
    );
    test("1/3", 10, 5, "0.98535#10", Less, Equal);
    test("i/3", 10, 5, "1.0098#10-1.75#5i", Less, Less);
    test("1/3+i/2", 10, 5, "0.26416#10-1.00#5i", Less, Greater);
    test("-1/3+5i/2", 10, 5, "-3.7812#10-1.62#5i", Greater, Greater);
    test("13i/7", 10, 5, "-2.3086#10-1.56#5i", Less, Less);
    test("13/7", 10, 5, "-0.053589#10", Greater, Equal);
    test("-13/7", 10, 5, "1.4141#10-6.25#5i", Less, Greater);
    test("5/2", 10, 5, "0.28467#10", Less, Equal);
    test("6", 10, 5, "4.7891#10", Greater, Equal);
    test("-6", 10, 5, "Infinity+NaN*i", Equal, Equal);
    test("2i", 10, 5, "-2.5703#10-1.44#5i", Less, Greater);
    test("-5i/3", 10, 5, "-1.9551#10+1.62#5i", Less, Less);
    test("-7/3", 10, 5, "0.26660#10-9.50#5i", Less, Less);
    test("100/3+i/7", 10, 5, "82.750#10+0.500#5i", Greater, Greater);
    test("-100/3+i/7", 10, 5, "-85.125#10-108.0#5i", Less, Less);
    test("1/7+100i/3", 10, 5, "-52.688#10+84.0#5i", Greater, Greater);
    test(
        "1/3000000+i/7000000",
        10,
        5,
        "14.828#10-0.406#5i",
        Less,
        Less,
    );
    test(
        "-1/3000000-i/7000000",
        10,
        5,
        "14.828#10+2.75#5i",
        Less,
        Greater,
    );
    test(
        "-3+i/1267650600228229401496703205376",
        10,
        5,
        "67.500#10-11.0#5i",
        Less,
        Less,
    );
    test(
        "-6-3i/1267650600228229401496703205376",
        10,
        5,
        "61.625#10+20.0#5i",
        Less,
        Less,
    );
    test(
        "3i/1267650600228229401496703205376",
        10,
        5,
        "68.250#10-1.56#5i",
        Greater,
        Greater,
    );
    test(
        "1/1267650600228229401496703205376+i/2535301200456458802993406410752",
        10,
        5,
        "69.250#10-0.469#5i",
        Greater,
        Less,
    );
    test(
        "3+i/1267650600228229401496703205376",
        10,
        5,
        "0.69336#10+7.40e-31#5i",
        Greater,
        Greater,
    );
    test("-1+i/3000000", 10, 5, "14.922#10-4.75#5i", Greater, Less);
    test("-2-i/3000000", 10, 5, "14.219#10+7.75#5i", Less, Less);
    test("-3+i/3000000", 10, 5, "13.125#10-11.0#5i", Greater, Less);
    test(
        "4+i/1000000000000000000000000000000",
        10,
        5,
        "1.7910#10+1.23e-30#5i",
        Less,
        Less,
    );
    test(
        "1000000000000/7+i/4",
        10,
        5,
        "3.5262e12#10+6.50#5i",
        Less,
        Greater,
    );
    test("0", 10, 5, "Infinity+NaN*i", Equal, Equal);
    test("1", 10, 5, "0.0", Equal, Equal);
    test("-1", 10, 5, "Infinity+NaN*i", Equal, Equal);
    test("-1+i", 10, 5, "-0.99707#10-4.25#5i", Greater, Less);
    test("3", 10, 5, "0.69336#10", Greater, Equal);
    test("-3", 10, 5, "Infinity+NaN*i", Equal, Equal);
    test("-8", 10, 5, "Infinity+NaN*i", Equal, Equal);
    test("8/27", 10, 5, "1.1094#10", Greater, Equal);
    test("-8/27", 10, 5, "1.4727#10-3.12#5i", Less, Greater);
    test("i", 10, 5, "-0.65137#10-1.88#5i", Less, Less);
    test("-8i", 10, 5, "-12.688#10-7.75#5i", Less, Greater);
    test("1/2+i/3", 10, 5, "0.33740#10-0.562#5i", Greater, Greater);
    test("-7/5-i/9", 10, 5, "0.91602#10+6.00#5i", Greater, Less);
    test("-2+2i", 10, 5, "-4.4141#10-5.75#5i", Less, Greater);
    test("3/4-i", 10, 5, "-0.66113#10+0.594#5i", Greater, Less);
    test(
        "1/1000003+i/7",
        10,
        5,
        "1.9297#10-1.62#5i",
        Greater,
        Greater,
    );
}

#[test]
#[should_panic]
fn ln_gamma_gaussian_rational_prec_round_fail_1() {
    let x = GaussianRational::from_str("1/3-19i/7").unwrap();
    ComplexFloat::ln_gamma_gaussian_rational_prec_round(x, 0, 10, Floor, Floor);
}

#[test]
#[should_panic]
fn ln_gamma_gaussian_rational_prec_round_ref_fail_1() {
    let x = GaussianRational::from_str("1/3-19i/7").unwrap();
    ComplexFloat::ln_gamma_gaussian_rational_prec_round_ref(&x, 0, 10, Floor, Floor);
}

#[test]
#[should_panic]
fn ln_gamma_gaussian_rational_prec_round_fail_2() {
    let x = GaussianRational::from_str("1/3-19i/7").unwrap();
    ComplexFloat::ln_gamma_gaussian_rational_prec_round(x, 10, 0, Floor, Floor);
}

#[test]
#[should_panic]
fn ln_gamma_gaussian_rational_prec_round_ref_fail_2() {
    let x = GaussianRational::from_str("1/3-19i/7").unwrap();
    ComplexFloat::ln_gamma_gaussian_rational_prec_round_ref(&x, 10, 0, Floor, Floor);
}

#[test]
#[should_panic]
fn ln_gamma_gaussian_rational_prec_round_fail_3() {
    let x = GaussianRational::from_str("1/3-19i/7").unwrap();
    ComplexFloat::ln_gamma_gaussian_rational_prec_round(x, 5, 5, Exact, Floor);
}

#[test]
#[should_panic]
fn ln_gamma_gaussian_rational_prec_round_ref_fail_3() {
    let x = GaussianRational::from_str("1/3-19i/7").unwrap();
    ComplexFloat::ln_gamma_gaussian_rational_prec_round_ref(&x, 5, 5, Exact, Floor);
}

#[test]
#[should_panic]
fn ln_gamma_gaussian_rational_prec_round_fail_4() {
    let x = GaussianRational::from_str("1/3-19i/7").unwrap();
    ComplexFloat::ln_gamma_gaussian_rational_prec_round(x, 5, 5, Floor, Exact);
}

#[test]
#[should_panic]
fn ln_gamma_gaussian_rational_prec_round_ref_fail_4() {
    let x = GaussianRational::from_str("1/3-19i/7").unwrap();
    ComplexFloat::ln_gamma_gaussian_rational_prec_round_ref(&x, 5, 5, Floor, Exact);
}

#[test]
#[should_panic]
fn ln_gamma_gaussian_rational_prec_fail_1() {
    let x = GaussianRational::from_str("1/3-19i/7").unwrap();
    ComplexFloat::ln_gamma_gaussian_rational_prec(x, 0, 10);
}

#[test]
#[should_panic]
fn ln_gamma_gaussian_rational_prec_ref_fail_1() {
    let x = GaussianRational::from_str("1/3-19i/7").unwrap();
    ComplexFloat::ln_gamma_gaussian_rational_prec_ref(&x, 0, 10);
}

#[test]
#[should_panic]
fn ln_gamma_gaussian_rational_prec_fail_2() {
    let x = GaussianRational::from_str("1/3-19i/7").unwrap();
    ComplexFloat::ln_gamma_gaussian_rational_prec(x, 10, 0);
}

#[test]
#[should_panic]
fn ln_gamma_gaussian_rational_prec_ref_fail_2() {
    let x = GaussianRational::from_str("1/3-19i/7").unwrap();
    ComplexFloat::ln_gamma_gaussian_rational_prec_ref(&x, 10, 0);
}

#[allow(clippy::needless_pass_by_value)]
fn ln_gamma_gaussian_rational_prec_round_helper(
    (x, prec_re, prec_im, rm_re, rm_im): (GaussianRational, u64, u64, RoundingMode, RoundingMode),
) {
    let (z, o_re, o_im) =
        ComplexFloat::ln_gamma_gaussian_rational_prec_round_ref(&x, prec_re, prec_im, rm_re, rm_im);
    assert!(z.is_valid());
    let (z_alt, o_re_alt, o_im_alt) = ComplexFloat::ln_gamma_gaussian_rational_prec_round(
        x.clone(),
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
    if !x.is_real() || x.real() > 0u32 {
        // - f(conj(x)) = conj(f(x))
        let (z_alt, o_re_alt, o_im_alt) = ComplexFloat::ln_gamma_gaussian_rational_prec_round(
            (&x).conjugate(),
            prec_re,
            prec_im,
            rm_re,
            -rm_im,
        );
        assert_eq!(z_alt, (&z).conjugate());
        assert_eq!(o_re_alt, o_re);
        assert_eq!(o_im_alt, o_im.reverse());
    }
    if x.is_real() {
        // - the real part agrees with the real function on the real axis
        let (y, _, o) = Float::ln_abs_gamma_rational_prec_round(x.real(), prec_re, rm_re);
        assert_eq!(o_re, o);
        assert_eq!(z.real, y);
        if x.real() > 0u32 {
            assert_eq!(z.imaginary, 0u32);
            assert_eq!(o_im, Equal);
        }
    }
    if !z.imaginary.is_nan()
        && let Ok(y) = ComplexFloat::try_from(&x)
    {
        // - agrees with the function of a `ComplexFloat`, if x can be converted to one
        let (z_alt, o_re_alt, o_im_alt) = y.ln_gamma_prec_round(prec_re, prec_im, rm_re, rm_im);
        assert_eq!(z_alt, z);
        assert_eq!(o_re_alt, o_re);
        assert_eq!(o_im_alt, o_im);
    }
}

#[test]
fn ln_gamma_gaussian_rational_prec_round_properties() {
    gaussian_rational_ln_gamma_part_precs_and_rms_gen()
        .test_properties(ln_gamma_gaussian_rational_prec_round_helper);
}

#[allow(clippy::needless_pass_by_value)]
fn ln_gamma_gaussian_rational_prec_helper((x, prec_re, prec_im): (GaussianRational, u64, u64)) {
    let (z, o_re, o_im) = ComplexFloat::ln_gamma_gaussian_rational_prec_ref(&x, prec_re, prec_im);
    assert!(z.is_valid());
    let (z_alt, o_re_alt, o_im_alt) =
        ComplexFloat::ln_gamma_gaussian_rational_prec(x.clone(), prec_re, prec_im);
    assert_eq!(
        ComparableComplexFloatRef(&z_alt),
        ComparableComplexFloatRef(&z)
    );
    assert_eq!(o_re_alt, o_re);
    assert_eq!(o_im_alt, o_im);
    let (z_alt, o_re_alt, o_im_alt) = ComplexFloat::ln_gamma_gaussian_rational_prec_round_ref(
        &x, prec_re, prec_im, Nearest, Nearest,
    );
    assert_eq!(
        ComparableComplexFloatRef(&z_alt),
        ComparableComplexFloatRef(&z)
    );
    assert_eq!(o_re_alt, o_re);
    assert_eq!(o_im_alt, o_im);
}

#[test]
fn ln_gamma_gaussian_rational_prec_properties() {
    gaussian_rational_part_precs_gen().test_properties(ln_gamma_gaussian_rational_prec_helper);
}
