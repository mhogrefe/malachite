// Copyright © 2026 Mikhail Hogrefe
//
// This file is part of Malachite.
//
// Malachite is free software: you can redistribute it and/or modify it under the terms of the GNU
// Lesser General Public License (LGPL) as published by the Free Software Foundation; either version
// 3 of the License, or (at your option) any later version. See <https://www.gnu.org/licenses/>.

use core::str::FromStr;
use malachite_base::num::arithmetic::traits::Conjugate;
use malachite_base::num::conversion::traits::{IsInteger, IsReal};
use malachite_base::rounding_modes::RoundingMode::{self, *};
use malachite_float::test_util::generators::{
    gaussian_rational_digamma_part_precs_and_rms_gen, gaussian_rational_part_precs_gen,
};
use malachite_float::{ComparableComplexFloatRef, ComplexFloat, Float};
use malachite_q::gaussian_rational::GaussianRational;
use std::cmp::Ordering::{self, *};

#[test]
fn test_digamma_gaussian_rational_prec_round() {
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
            ComplexFloat::digamma_gaussian_rational_prec_round(
                x.clone(),
                prec_re,
                prec_im,
                rm_re,
                rm_im,
            ),
            ComplexFloat::digamma_gaussian_rational_prec_round_ref(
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
        "0.50#1-1.0#1i",
        Less,
        Greater,
    );
    test(
        "1/3-19i/7",
        1,
        1,
        Ceiling,
        Floor,
        "1.0#1-2.0#1i",
        Greater,
        Less,
    );
    test("1/3-19i/7", 1, 1, Down, Up, "0.50#1-2.0#1i", Less, Less);
    test(
        "1/3-19i/7",
        1,
        1,
        Up,
        Down,
        "1.0#1-1.0#1i",
        Greater,
        Greater,
    );
    test(
        "1/3-19i/7",
        1,
        1,
        Nearest,
        Nearest,
        "1.0#1-2.0#1i",
        Greater,
        Less,
    );
    test(
        "1/3-19i/7",
        1,
        100,
        Floor,
        Ceiling,
        "0.50#1-1.6328489339683438277698341505484#100i",
        Less,
        Greater,
    );
    test(
        "1/3-19i/7",
        1,
        100,
        Ceiling,
        Floor,
        "1.0#1-1.6328489339683438277698341505500#100i",
        Greater,
        Less,
    );
    test(
        "1/3-19i/7",
        1,
        100,
        Down,
        Up,
        "0.50#1-1.6328489339683438277698341505500#100i",
        Less,
        Less,
    );
    test(
        "1/3-19i/7",
        1,
        100,
        Up,
        Down,
        "1.0#1-1.6328489339683438277698341505484#100i",
        Greater,
        Greater,
    );
    test(
        "1/3-19i/7",
        1,
        100,
        Nearest,
        Nearest,
        "1.0#1-1.6328489339683438277698341505500#100i",
        Greater,
        Less,
    );
    test(
        "1/3-19i/7",
        100,
        1,
        Floor,
        Ceiling,
        "0.99467845802556129807641301273512#100-1.0#1i",
        Less,
        Greater,
    );
    test(
        "1/3-19i/7",
        100,
        1,
        Ceiling,
        Floor,
        "0.99467845802556129807641301273591#100-2.0#1i",
        Greater,
        Less,
    );
    test(
        "1/3-19i/7",
        100,
        1,
        Down,
        Up,
        "0.99467845802556129807641301273512#100-2.0#1i",
        Less,
        Less,
    );
    test(
        "1/3-19i/7",
        100,
        1,
        Up,
        Down,
        "0.99467845802556129807641301273591#100-1.0#1i",
        Greater,
        Greater,
    );
    test(
        "1/3-19i/7",
        100,
        1,
        Nearest,
        Nearest,
        "0.99467845802556129807641301273591#100-2.0#1i",
        Greater,
        Less,
    );
    test(
        "1/3-19i/7",
        20,
        53,
        Floor,
        Ceiling,
        "0.99467754#20-1.6328489339683436#53i",
        Less,
        Greater,
    );
    test(
        "1/3-19i/7",
        20,
        53,
        Ceiling,
        Floor,
        "0.99467850#20-1.6328489339683439#53i",
        Greater,
        Less,
    );
    test(
        "1/3-19i/7",
        20,
        53,
        Down,
        Up,
        "0.99467754#20-1.6328489339683439#53i",
        Less,
        Less,
    );
    test(
        "1/3-19i/7",
        20,
        53,
        Up,
        Down,
        "0.99467850#20-1.6328489339683436#53i",
        Greater,
        Greater,
    );
    test(
        "1/3-19i/7",
        20,
        53,
        Nearest,
        Nearest,
        "0.99467850#20-1.6328489339683439#53i",
        Greater,
        Less,
    );
    test("1/3", 10, 5, Nearest, Floor, "-3.1328#10", Less, Equal);
    test(
        "i/3",
        10,
        5,
        Nearest,
        Floor,
        "-0.45508#10+3.50#5i",
        Greater,
        Less,
    );
    test(
        "1/3+i/2",
        10,
        5,
        Nearest,
        Floor,
        "-0.92871#10+1.88#5i",
        Greater,
        Less,
    );
    test(
        "-1/3+5i/2",
        10,
        5,
        Nearest,
        Floor,
        "0.96387#10+1.88#5i",
        Less,
        Less,
    );
    test(
        "13i/7",
        10,
        5,
        Nearest,
        Floor,
        "0.64453#10+1.81#5i",
        Greater,
        Less,
    );
    test("13/7", 10, 5, Nearest, Floor, "0.32617#10", Less, Equal);
    test("-13/7", 10, 5, Nearest, Floor, "-5.6562#10", Greater, Equal);
    test("5/2", 10, 5, Nearest, Floor, "0.70312#10", Less, Equal);
    test("6", 10, 5, Nearest, Floor, "1.7070#10", Greater, Equal);
    test("-6", 10, 5, Nearest, Floor, "NaN+NaN*i", Equal, Equal);
    test(
        "2i",
        10,
        5,
        Nearest,
        Floor,
        "0.71484#10+1.81#5i",
        Greater,
        Less,
    );
    test(
        "-5i/3",
        10,
        5,
        Nearest,
        Floor,
        "0.54199#10-1.88#5i",
        Less,
        Less,
    );
    test("-7/3", 10, 5, Nearest, Floor, "2.8594#10", Less, Equal);
    test(
        "100/3+i/7",
        10,
        5,
        Nearest,
        Floor,
        "3.4922#10+0.00415#5i",
        Greater,
        Less,
    );
    test(
        "-100/3+i/7",
        10,
        5,
        Nearest,
        Floor,
        "4.9297#10+1.62#5i",
        Less,
        Less,
    );
    test(
        "1/7+100i/3",
        10,
        5,
        Nearest,
        Floor,
        "3.5078#10+1.56#5i",
        Greater,
        Less,
    );
    test(
        "1/3000000+i/7000000",
        10,
        5,
        Nearest,
        Floor,
        "-2.5354e6#10+1.05e6#5i",
        Less,
        Less,
    );
    test(
        "-1/3000000-i/7000000",
        10,
        5,
        Nearest,
        Floor,
        "2.5354e6#10-1.11e6#5i",
        Greater,
        Less,
    );
    test(
        "-3+i/1267650600228229401496703205376",
        10,
        5,
        Nearest,
        Floor,
        "1.2559#10+1.27e30#5i",
        Less,
        Less,
    );
    test(
        "-6-3i/1267650600228229401496703205376",
        10,
        5,
        Nearest,
        Floor,
        "1.8730#10-4.36e29#5i",
        Greater,
        Less,
    );
    test(
        "3i/1267650600228229401496703205376",
        10,
        5,
        Nearest,
        Floor,
        "-0.57715#10+4.16e29#5i",
        Greater,
        Less,
    );
    test(
        "1/1267650600228229401496703205376+i/2535301200456458802993406410752",
        10,
        5,
        Nearest,
        Floor,
        "-1.0139e30#10+4.95e29#5i",
        Greater,
        Less,
    );
    test(
        "3+i/1267650600228229401496703205376",
        10,
        5,
        Nearest,
        Floor,
        "0.92285#10+3.08e-31#5i",
        Greater,
        Less,
    );
    test(
        "-1+i/3000000",
        10,
        5,
        Nearest,
        Floor,
        "0.42285#10+2.88e6#5i",
        Greater,
        Less,
    );
    test(
        "-2-i/3000000",
        10,
        5,
        Nearest,
        Floor,
        "0.92285#10-3.01e6#5i",
        Greater,
        Less,
    );
    test(
        "-3+i/3000000",
        10,
        5,
        Nearest,
        Floor,
        "1.2559#10+2.88e6#5i",
        Less,
        Less,
    );
    test(
        "4+i/1000000000000000000000000000000",
        10,
        5,
        Nearest,
        Floor,
        "1.2559#10+2.83e-31#5i",
        Less,
        Less,
    );
    test(
        "1000000000000/7+i/4",
        10,
        5,
        Nearest,
        Floor,
        "25.688#10+1.71e-12#5i",
        Greater,
        Less,
    );
    test("0", 10, 5, Nearest, Floor, "NaN+NaN*i", Equal, Equal);
    test("1", 10, 5, Nearest, Floor, "-0.57715#10", Greater, Equal);
    test("-1", 10, 5, Nearest, Floor, "NaN+NaN*i", Equal, Equal);
    test(
        "-1+i",
        10,
        5,
        Nearest,
        Floor,
        "0.59473#10+2.50#5i",
        Greater,
        Less,
    );
    test("3", 10, 5, Nearest, Floor, "0.92285#10", Greater, Equal);
    test("-3", 10, 5, Nearest, Floor, "NaN+NaN*i", Equal, Equal);
    test("-8", 10, 5, Nearest, Floor, "NaN+NaN*i", Equal, Equal);
    test("8/27", 10, 5, Nearest, Floor, "-3.5469#10", Greater, Equal);
    test("-8/27", 10, 5, Nearest, Floor, "2.1641#10", Less, Equal);
    test(
        "i",
        10,
        5,
        Nearest,
        Floor,
        "0.094604#10+2.00#5i",
        Less,
        Less,
    );
    test(
        "-8i",
        10,
        5,
        Nearest,
        Floor,
        "2.0820#10-1.69#5i",
        Greater,
        Less,
    );
    test(
        "1/2+i/3",
        10,
        5,
        Nearest,
        Floor,
        "-1.3047#10+1.19#5i",
        Less,
        Less,
    );
    test(
        "-7/5-i/9",
        10,
        5,
        Nearest,
        Floor,
        "1.5488#10-1.12#5i",
        Less,
        Less,
    );
    test(
        "-2+2i",
        10,
        5,
        Nearest,
        Floor,
        "1.1641#10+2.38#5i",
        Less,
        Less,
    );
    test(
        "3/4-i",
        10,
        5,
        Nearest,
        Floor,
        "-0.0050964#10-1.31#5i",
        Less,
        Less,
    );
    test(
        "1/1000003+i/7",
        10,
        5,
        Nearest,
        Floor,
        "-0.55273#10+7.00#5i",
        Greater,
        Less,
    );
    test("-3", 20, 20, Exact, Exact, "NaN+NaN*i", Equal, Equal);
}

#[test]
fn test_digamma_gaussian_rational_prec() {
    let test =
        |s, prec_re: u64, prec_im: u64, out: &str, o_re_out: Ordering, o_im_out: Ordering| {
            let x = GaussianRational::from_str(s).unwrap();
            for (z, o_re, o_im) in [
                ComplexFloat::digamma_gaussian_rational_prec(x.clone(), prec_re, prec_im),
                ComplexFloat::digamma_gaussian_rational_prec_ref(&x, prec_re, prec_im),
            ] {
                assert!(z.is_valid());
                assert_eq!(ComparableComplexFloatRef(&z).to_string(), out);
                assert_eq!(o_re, o_re_out);
                assert_eq!(o_im, o_im_out);
            }
        };
    test("1/3-19i/7", 1, 1, "1.0#1-2.0#1i", Greater, Less);
    test(
        "1/3-19i/7",
        1,
        100,
        "1.0#1-1.6328489339683438277698341505500#100i",
        Greater,
        Less,
    );
    test(
        "1/3-19i/7",
        100,
        1,
        "0.99467845802556129807641301273591#100-2.0#1i",
        Greater,
        Less,
    );
    test(
        "1/3-19i/7",
        20,
        53,
        "0.99467850#20-1.6328489339683439#53i",
        Greater,
        Less,
    );
    test("1/3", 10, 5, "-3.1328#10", Less, Equal);
    test("i/3", 10, 5, "-0.45508#10+3.50#5i", Greater, Less);
    test("1/3+i/2", 10, 5, "-0.92871#10+1.88#5i", Greater, Less);
    test("-1/3+5i/2", 10, 5, "0.96387#10+1.88#5i", Less, Less);
    test("13i/7", 10, 5, "0.64453#10+1.81#5i", Greater, Less);
    test("13/7", 10, 5, "0.32617#10", Less, Equal);
    test("-13/7", 10, 5, "-5.6562#10", Greater, Equal);
    test("5/2", 10, 5, "0.70312#10", Less, Equal);
    test("6", 10, 5, "1.7070#10", Greater, Equal);
    test("-6", 10, 5, "NaN+NaN*i", Equal, Equal);
    test("2i", 10, 5, "0.71484#10+1.81#5i", Greater, Less);
    test("-5i/3", 10, 5, "0.54199#10-1.88#5i", Less, Less);
    test("-7/3", 10, 5, "2.8594#10", Less, Equal);
    test("100/3+i/7", 10, 5, "3.4922#10+0.00439#5i", Greater, Greater);
    test("-100/3+i/7", 10, 5, "4.9297#10+1.69#5i", Less, Greater);
    test("1/7+100i/3", 10, 5, "3.5078#10+1.56#5i", Greater, Less);
    test(
        "1/3000000+i/7000000",
        10,
        5,
        "-2.5354e6#10+1.11e6#5i",
        Less,
        Greater,
    );
    test(
        "-1/3000000-i/7000000",
        10,
        5,
        "2.5354e6#10-1.11e6#5i",
        Greater,
        Less,
    );
    test(
        "-3+i/1267650600228229401496703205376",
        10,
        5,
        "1.2559#10+1.27e30#5i",
        Less,
        Less,
    );
    test(
        "-6-3i/1267650600228229401496703205376",
        10,
        5,
        "1.8730#10-4.16e29#5i",
        Greater,
        Greater,
    );
    test(
        "3i/1267650600228229401496703205376",
        10,
        5,
        "-0.57715#10+4.16e29#5i",
        Greater,
        Less,
    );
    test(
        "1/1267650600228229401496703205376+i/2535301200456458802993406410752",
        10,
        5,
        "-1.0139e30#10+5.15e29#5i",
        Greater,
        Greater,
    );
    test(
        "3+i/1267650600228229401496703205376",
        10,
        5,
        "0.92285#10+3.08e-31#5i",
        Greater,
        Less,
    );
    test(
        "-1+i/3000000",
        10,
        5,
        "0.42285#10+3.01e6#5i",
        Greater,
        Greater,
    );
    test("-2-i/3000000", 10, 5, "0.92285#10-3.01e6#5i", Greater, Less);
    test("-3+i/3000000", 10, 5, "1.2559#10+3.01e6#5i", Less, Greater);
    test(
        "4+i/1000000000000000000000000000000",
        10,
        5,
        "1.2559#10+2.83e-31#5i",
        Less,
        Less,
    );
    test(
        "1000000000000/7+i/4",
        10,
        5,
        "25.688#10+1.76e-12#5i",
        Greater,
        Greater,
    );
    test("0", 10, 5, "NaN+NaN*i", Equal, Equal);
    test("1", 10, 5, "-0.57715#10", Greater, Equal);
    test("-1", 10, 5, "NaN+NaN*i", Equal, Equal);
    test("-1+i", 10, 5, "0.59473#10+2.62#5i", Greater, Greater);
    test("3", 10, 5, "0.92285#10", Greater, Equal);
    test("-3", 10, 5, "NaN+NaN*i", Equal, Equal);
    test("-8", 10, 5, "NaN+NaN*i", Equal, Equal);
    test("8/27", 10, 5, "-3.5469#10", Greater, Equal);
    test("-8/27", 10, 5, "2.1641#10", Less, Equal);
    test("i", 10, 5, "0.094604#10+2.12#5i", Less, Greater);
    test("-8i", 10, 5, "2.0820#10-1.62#5i", Greater, Greater);
    test("1/2+i/3", 10, 5, "-1.3047#10+1.25#5i", Less, Greater);
    test("-7/5-i/9", 10, 5, "1.5488#10-1.12#5i", Less, Less);
    test("-2+2i", 10, 5, "1.1641#10+2.50#5i", Less, Greater);
    test("3/4-i", 10, 5, "-0.0050964#10-1.31#5i", Less, Less);
    test(
        "1/1000003+i/7",
        10,
        5,
        "-0.55273#10+7.25#5i",
        Greater,
        Greater,
    );
}

#[test]
#[should_panic]
fn digamma_gaussian_rational_prec_round_fail_1() {
    let x = GaussianRational::from_str("1/3-19i/7").unwrap();
    ComplexFloat::digamma_gaussian_rational_prec_round(x, 0, 10, Floor, Floor);
}

#[test]
#[should_panic]
fn digamma_gaussian_rational_prec_round_ref_fail_1() {
    let x = GaussianRational::from_str("1/3-19i/7").unwrap();
    ComplexFloat::digamma_gaussian_rational_prec_round_ref(&x, 0, 10, Floor, Floor);
}

#[test]
#[should_panic]
fn digamma_gaussian_rational_prec_round_fail_2() {
    let x = GaussianRational::from_str("1/3-19i/7").unwrap();
    ComplexFloat::digamma_gaussian_rational_prec_round(x, 10, 0, Floor, Floor);
}

#[test]
#[should_panic]
fn digamma_gaussian_rational_prec_round_ref_fail_2() {
    let x = GaussianRational::from_str("1/3-19i/7").unwrap();
    ComplexFloat::digamma_gaussian_rational_prec_round_ref(&x, 10, 0, Floor, Floor);
}

#[test]
#[should_panic]
fn digamma_gaussian_rational_prec_round_fail_3() {
    let x = GaussianRational::from_str("1/3-19i/7").unwrap();
    ComplexFloat::digamma_gaussian_rational_prec_round(x, 5, 5, Exact, Floor);
}

#[test]
#[should_panic]
fn digamma_gaussian_rational_prec_round_ref_fail_3() {
    let x = GaussianRational::from_str("1/3-19i/7").unwrap();
    ComplexFloat::digamma_gaussian_rational_prec_round_ref(&x, 5, 5, Exact, Floor);
}

#[test]
#[should_panic]
fn digamma_gaussian_rational_prec_round_fail_4() {
    let x = GaussianRational::from_str("1/3-19i/7").unwrap();
    ComplexFloat::digamma_gaussian_rational_prec_round(x, 5, 5, Floor, Exact);
}

#[test]
#[should_panic]
fn digamma_gaussian_rational_prec_round_ref_fail_4() {
    let x = GaussianRational::from_str("1/3-19i/7").unwrap();
    ComplexFloat::digamma_gaussian_rational_prec_round_ref(&x, 5, 5, Floor, Exact);
}

#[test]
#[should_panic]
fn digamma_gaussian_rational_prec_fail_1() {
    let x = GaussianRational::from_str("1/3-19i/7").unwrap();
    ComplexFloat::digamma_gaussian_rational_prec(x, 0, 10);
}

#[test]
#[should_panic]
fn digamma_gaussian_rational_prec_ref_fail_1() {
    let x = GaussianRational::from_str("1/3-19i/7").unwrap();
    ComplexFloat::digamma_gaussian_rational_prec_ref(&x, 0, 10);
}

#[test]
#[should_panic]
fn digamma_gaussian_rational_prec_fail_2() {
    let x = GaussianRational::from_str("1/3-19i/7").unwrap();
    ComplexFloat::digamma_gaussian_rational_prec(x, 10, 0);
}

#[test]
#[should_panic]
fn digamma_gaussian_rational_prec_ref_fail_2() {
    let x = GaussianRational::from_str("1/3-19i/7").unwrap();
    ComplexFloat::digamma_gaussian_rational_prec_ref(&x, 10, 0);
}

#[allow(clippy::needless_pass_by_value)]
fn digamma_gaussian_rational_prec_round_helper(
    (x, prec_re, prec_im, rm_re, rm_im): (GaussianRational, u64, u64, RoundingMode, RoundingMode),
) {
    let (z, o_re, o_im) =
        ComplexFloat::digamma_gaussian_rational_prec_round_ref(&x, prec_re, prec_im, rm_re, rm_im);
    assert!(z.is_valid());
    let (z_alt, o_re_alt, o_im_alt) = ComplexFloat::digamma_gaussian_rational_prec_round(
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
    if !z.imaginary.is_nan() {
        // - f(conj(x)) = conj(f(x))
        let (z_alt, o_re_alt, o_im_alt) = ComplexFloat::digamma_gaussian_rational_prec_round(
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
        let a = x.real();
        assert_eq!(z.imaginary.is_nan(), z.real.is_nan());
        if z.real.is_nan() {
            assert!(a <= 0u32 && a.is_integer());
        } else {
            let (y, o) = Float::digamma_rational_prec_round(a, prec_re, rm_re);
            assert_eq!(z.real, y);
            assert_eq!(o_re, o);
            assert_eq!(z.imaginary, 0u32);
            assert_eq!(o_im, Equal);
        }
    }
    if !z.imaginary.is_nan()
        && let Ok(y) = ComplexFloat::try_from(&x)
    {
        // - agrees with the function of a `ComplexFloat`, if x can be converted to one
        let (z_alt, o_re_alt, o_im_alt) = y.digamma_prec_round(prec_re, prec_im, rm_re, rm_im);
        assert_eq!(z_alt, z);
        assert_eq!(o_re_alt, o_re);
        assert_eq!(o_im_alt, o_im);
    }
}

#[test]
fn digamma_gaussian_rational_prec_round_properties() {
    gaussian_rational_digamma_part_precs_and_rms_gen()
        .test_properties(digamma_gaussian_rational_prec_round_helper);
}

#[allow(clippy::needless_pass_by_value)]
fn digamma_gaussian_rational_prec_helper((x, prec_re, prec_im): (GaussianRational, u64, u64)) {
    let (z, o_re, o_im) = ComplexFloat::digamma_gaussian_rational_prec_ref(&x, prec_re, prec_im);
    assert!(z.is_valid());
    let (z_alt, o_re_alt, o_im_alt) =
        ComplexFloat::digamma_gaussian_rational_prec(x.clone(), prec_re, prec_im);
    assert_eq!(
        ComparableComplexFloatRef(&z_alt),
        ComparableComplexFloatRef(&z)
    );
    assert_eq!(o_re_alt, o_re);
    assert_eq!(o_im_alt, o_im);
    let (z_alt, o_re_alt, o_im_alt) = ComplexFloat::digamma_gaussian_rational_prec_round_ref(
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
fn digamma_gaussian_rational_prec_properties() {
    gaussian_rational_part_precs_gen().test_properties(digamma_gaussian_rational_prec_helper);
}
