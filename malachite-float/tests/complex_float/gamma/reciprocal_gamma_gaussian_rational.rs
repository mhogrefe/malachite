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
    gaussian_rational_part_precs_gen, gaussian_rational_reciprocal_gamma_part_precs_and_rms_gen,
};
use malachite_float::{ComparableComplexFloatRef, ComplexFloat, Float};
use malachite_q::gaussian_rational::GaussianRational;
use std::cmp::Ordering::{self, *};

#[test]
fn test_reciprocal_gamma_gaussian_rational_prec_round() {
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
            ComplexFloat::reciprocal_gamma_gaussian_rational_prec_round(
                x.clone(),
                prec_re,
                prec_im,
                rm_re,
                rm_im,
            ),
            ComplexFloat::reciprocal_gamma_gaussian_rational_prec_round_ref(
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
        "32.0#1-8.0#1i",
        Less,
        Greater,
    );
    test(
        "1/3-19i/7",
        1,
        1,
        Ceiling,
        Floor,
        "64.0#1-16.0#1i",
        Greater,
        Less,
    );
    test("1/3-19i/7", 1, 1, Down, Up, "32.0#1-16.0#1i", Less, Less);
    test(
        "1/3-19i/7",
        1,
        1,
        Up,
        Down,
        "64.0#1-8.0#1i",
        Greater,
        Greater,
    );
    test(
        "1/3-19i/7",
        1,
        1,
        Nearest,
        Nearest,
        "32.0#1-8.0#1i",
        Less,
        Greater,
    );
    test(
        "1/3-19i/7",
        1,
        100,
        Floor,
        Ceiling,
        "32.0#1-8.4548025159814738732968971886380#100i",
        Less,
        Greater,
    );
    test(
        "1/3-19i/7",
        1,
        100,
        Ceiling,
        Floor,
        "64.0#1-8.4548025159814738732968971886506#100i",
        Greater,
        Less,
    );
    test(
        "1/3-19i/7",
        1,
        100,
        Down,
        Up,
        "32.0#1-8.4548025159814738732968971886506#100i",
        Less,
        Less,
    );
    test(
        "1/3-19i/7",
        1,
        100,
        Up,
        Down,
        "64.0#1-8.4548025159814738732968971886380#100i",
        Greater,
        Greater,
    );
    test(
        "1/3-19i/7",
        1,
        100,
        Nearest,
        Nearest,
        "32.0#1-8.4548025159814738732968971886506#100i",
        Less,
        Less,
    );
    test(
        "1/3-19i/7",
        100,
        1,
        Floor,
        Ceiling,
        "32.369477923228605354462720942807#100-8.0#1i",
        Less,
        Greater,
    );
    test(
        "1/3-19i/7",
        100,
        1,
        Ceiling,
        Floor,
        "32.369477923228605354462720942858#100-16.0#1i",
        Greater,
        Less,
    );
    test(
        "1/3-19i/7",
        100,
        1,
        Down,
        Up,
        "32.369477923228605354462720942807#100-16.0#1i",
        Less,
        Less,
    );
    test(
        "1/3-19i/7",
        100,
        1,
        Up,
        Down,
        "32.369477923228605354462720942858#100-8.0#1i",
        Greater,
        Greater,
    );
    test(
        "1/3-19i/7",
        100,
        1,
        Nearest,
        Nearest,
        "32.369477923228605354462720942858#100-8.0#1i",
        Greater,
        Greater,
    );
    test(
        "1/3-19i/7",
        20,
        53,
        Floor,
        Ceiling,
        "32.369446#20-8.4548025159814735#53i",
        Less,
        Greater,
    );
    test(
        "1/3-19i/7",
        20,
        53,
        Ceiling,
        Floor,
        "32.369507#20-8.4548025159814753#53i",
        Greater,
        Less,
    );
    test(
        "1/3-19i/7",
        20,
        53,
        Down,
        Up,
        "32.369446#20-8.4548025159814753#53i",
        Less,
        Less,
    );
    test(
        "1/3-19i/7",
        20,
        53,
        Up,
        Down,
        "32.369507#20-8.4548025159814735#53i",
        Greater,
        Greater,
    );
    test(
        "1/3-19i/7",
        20,
        53,
        Nearest,
        Nearest,
        "32.369507#20-8.4548025159814735#53i",
        Greater,
        Greater,
    );
    test("1/3", 10, 5, Nearest, Floor, "0.37305#10", Less, Equal);
    test(
        "i/3",
        10,
        5,
        Nearest,
        Floor,
        "-0.064575#10+0.344#5i",
        Greater,
        Less,
    );
    test(
        "1/3+i/2",
        10,
        5,
        Nearest,
        Floor,
        "0.39746#10+0.656#5i",
        Greater,
        Less,
    );
    test(
        "-1/3+5i/2",
        10,
        5,
        Nearest,
        Floor,
        "-3.0195#10+42.0#5i",
        Less,
        Less,
    );
    test(
        "13i/7",
        10,
        5,
        Nearest,
        Floor,
        "0.32715#10+10.0#5i",
        Greater,
        Less,
    );
    test("13/7", 10, 5, Nearest, Floor, "1.0547#10", Less, Equal);
    test("-13/7", 10, 5, Nearest, Floor, "0.24316#10", Greater, Equal);
    test("5/2", 10, 5, Nearest, Floor, "0.75195#10", Less, Equal);
    test("6", 10, 5, Nearest, Floor, "0.0083313#10", Less, Equal);
    test("-6", 10, 5, Nearest, Floor, "0.0", Equal, Equal);
    test("2i", 10, 5, Nearest, Floor, "1.6875#10+12.5#5i", Less, Less);
    test(
        "-5i/3",
        10,
        5,
        Nearest,
        Floor,
        "-0.56836#10-7.25#5i",
        Less,
        Less,
    );
    test("-7/3", 10, 5, Nearest, Floor, "-0.76562#10", Greater, Equal);
    test(
        "100/3+i/7",
        10,
        5,
        Nearest,
        Floor,
        "1.0447e-36#10-5.88e-37#5i",
        Greater,
        Less,
    );
    test(
        "-100/3+i/7",
        10,
        5,
        Nearest,
        Floor,
        "6.4696e36#10-5.98e36#5i",
        Greater,
        Less,
    );
    test(
        "1/7+100i/3",
        10,
        5,
        Nearest,
        Floor,
        "1.9849e22#10-7.56e22#5i",
        Greater,
        Less,
    );
    test(
        "1/3000000+i/7000000",
        10,
        5,
        Nearest,
        Floor,
        "3.3341e-7#10+1.42e-7#5i",
        Greater,
        Less,
    );
    test(
        "-1/3000000-i/7000000",
        10,
        5,
        Nearest,
        Floor,
        "-3.3341e-7#10-1.49e-7#5i",
        Less,
        Less,
    );
    test(
        "-3+i/1267650600228229401496703205376",
        10,
        5,
        Nearest,
        Floor,
        "-4.6916e-60#10-4.93e-30#5i",
        Less,
        Less,
    );
    test(
        "-6-3i/1267650600228229401496703205376",
        10,
        5,
        Nearest,
        Floor,
        "7.5473e-57#10-1.72e-27#5i",
        Less,
        Less,
    );
    test(
        "3i/1267650600228229401496703205376",
        10,
        5,
        Nearest,
        Floor,
        "-3.2331e-60#10+2.37e-30#5i",
        Less,
        Less,
    );
    test(
        "1/1267650600228229401496703205376+i/2535301200456458802993406410752",
        10,
        5,
        Nearest,
        Floor,
        "7.8886e-31#10+3.94e-31#5i",
        Less,
        Less,
    );
    test(
        "3+i/1267650600228229401496703205376",
        10,
        5,
        Nearest,
        Floor,
        "0.50000#10-3.70e-31#5i",
        Greater,
        Less,
    );
    test(
        "-1+i/3000000",
        10,
        5,
        Nearest,
        Floor,
        "-4.6962e-14#10-3.43e-7#5i",
        Greater,
        Less,
    );
    test(
        "-2-i/3000000",
        10,
        5,
        Nearest,
        Floor,
        "2.0517e-13#10-6.85e-7#5i",
        Greater,
        Less,
    );
    test(
        "-3+i/3000000",
        10,
        5,
        Nearest,
        Floor,
        "-8.3755e-13#10-2.03e-6#5i",
        Less,
        Less,
    );
    test(
        "4+i/1000000000000000000000000000000",
        10,
        5,
        Nearest,
        Floor,
        "0.16675#10-2.10e-31#5i",
        Greater,
        Less,
    );
    test(
        "1000000000000/7+i/4",
        10,
        5,
        Nearest,
        Floor,
        "-2.38e-323228497#5i",
        Less,
        Less,
    );
    test("0", 10, 5, Nearest, Floor, "0.0", Equal, Equal);
    test("1", 10, 5, Nearest, Floor, "1.0000#10", Equal, Equal);
    test("-1", 10, 5, Nearest, Floor, "0.0", Equal, Equal);
    test(
        "-1+i",
        10,
        5,
        Nearest,
        Floor,
        "-1.2617#10-2.50#5i",
        Less,
        Less,
    );
    test("3", 10, 5, Nearest, Floor, "0.50000#10", Equal, Equal);
    test("-3", 10, 5, Nearest, Floor, "0.0", Equal, Equal);
    test("-8", 10, 5, Nearest, Floor, "0.0", Equal, Equal);
    test("8/27", 10, 5, Nearest, Floor, "0.33008#10", Greater, Equal);
    test(
        "-8/27",
        10,
        5,
        Nearest,
        Floor,
        "-0.22925#10",
        Greater,
        Equal,
    );
    test(
        "i",
        10,
        5,
        Nearest,
        Floor,
        "-0.56934#10+1.81#5i",
        Greater,
        Less,
    );
    test(
        "-8i",
        10,
        5,
        Nearest,
        Floor,
        "4616.0#10+3.11e5#5i",
        Less,
        Less,
    );
    test(
        "1/2+i/3",
        10,
        5,
        Nearest,
        Floor,
        "0.60059#10+0.375#5i",
        Greater,
        Less,
    );
    test(
        "-7/5-i/9",
        10,
        5,
        Nearest,
        Floor,
        "0.39355#10+0.0703#5i",
        Less,
        Less,
    );
    test(
        "-2+2i",
        10,
        5,
        Nearest,
        Floor,
        "74.250#10-38.0#5i",
        Less,
        Less,
    );
    test(
        "3/4-i",
        10,
        5,
        Nearest,
        Floor,
        "1.6016#10-1.12#5i",
        Less,
        Less,
    );
    test(
        "1/1000003+i/7",
        10,
        5,
        Nearest,
        Floor,
        "-0.011795#10+0.141#5i",
        Greater,
        Less,
    );
    test("3", 20, 20, Exact, Exact, "0.50000000#20", Equal, Equal);
    test("-3", 20, 20, Exact, Exact, "0.0", Equal, Equal);
}

#[test]
fn test_reciprocal_gamma_gaussian_rational_prec() {
    let test =
        |s, prec_re: u64, prec_im: u64, out: &str, o_re_out: Ordering, o_im_out: Ordering| {
            let x = GaussianRational::from_str(s).unwrap();
            for (z, o_re, o_im) in [
                ComplexFloat::reciprocal_gamma_gaussian_rational_prec(x.clone(), prec_re, prec_im),
                ComplexFloat::reciprocal_gamma_gaussian_rational_prec_ref(&x, prec_re, prec_im),
            ] {
                assert!(z.is_valid());
                assert_eq!(ComparableComplexFloatRef(&z).to_string(), out);
                assert_eq!(o_re, o_re_out);
                assert_eq!(o_im, o_im_out);
            }
        };
    test("1/3-19i/7", 1, 1, "32.0#1-8.0#1i", Less, Greater);
    test(
        "1/3-19i/7",
        1,
        100,
        "32.0#1-8.4548025159814738732968971886506#100i",
        Less,
        Less,
    );
    test(
        "1/3-19i/7",
        100,
        1,
        "32.369477923228605354462720942858#100-8.0#1i",
        Greater,
        Greater,
    );
    test(
        "1/3-19i/7",
        20,
        53,
        "32.369507#20-8.4548025159814735#53i",
        Greater,
        Greater,
    );
    test("1/3", 10, 5, "0.37305#10", Less, Equal);
    test("i/3", 10, 5, "-0.064575#10+0.359#5i", Greater, Greater);
    test("1/3+i/2", 10, 5, "0.39746#10+0.656#5i", Greater, Less);
    test("-1/3+5i/2", 10, 5, "-3.0195#10+44.0#5i", Less, Greater);
    test("13i/7", 10, 5, "0.32715#10+10.0#5i", Greater, Less);
    test("13/7", 10, 5, "1.0547#10", Less, Equal);
    test("-13/7", 10, 5, "0.24316#10", Greater, Equal);
    test("5/2", 10, 5, "0.75195#10", Less, Equal);
    test("6", 10, 5, "0.0083313#10", Less, Equal);
    test("-6", 10, 5, "0.0", Equal, Equal);
    test("2i", 10, 5, "1.6875#10+13.0#5i", Less, Greater);
    test("-5i/3", 10, 5, "-0.56836#10-7.00#5i", Less, Greater);
    test("-7/3", 10, 5, "-0.76562#10", Greater, Equal);
    test(
        "100/3+i/7",
        10,
        5,
        "1.0447e-36#10-5.64e-37#5i",
        Greater,
        Greater,
    );
    test(
        "-100/3+i/7",
        10,
        5,
        "6.4696e36#10-5.98e36#5i",
        Greater,
        Less,
    );
    test(
        "1/7+100i/3",
        10,
        5,
        "1.9849e22#10-7.32e22#5i",
        Greater,
        Greater,
    );
    test(
        "1/3000000+i/7000000",
        10,
        5,
        "3.3341e-7#10+1.42e-7#5i",
        Greater,
        Less,
    );
    test(
        "-1/3000000-i/7000000",
        10,
        5,
        "-3.3341e-7#10-1.42e-7#5i",
        Less,
        Greater,
    );
    test(
        "-3+i/1267650600228229401496703205376",
        10,
        5,
        "-4.6916e-60#10-4.73e-30#5i",
        Less,
        Greater,
    );
    test(
        "-6-3i/1267650600228229401496703205376",
        10,
        5,
        "7.5473e-57#10-1.72e-27#5i",
        Less,
        Less,
    );
    test(
        "3i/1267650600228229401496703205376",
        10,
        5,
        "-3.2331e-60#10+2.37e-30#5i",
        Less,
        Less,
    );
    test(
        "1/1267650600228229401496703205376+i/2535301200456458802993406410752",
        10,
        5,
        "7.8886e-31#10+3.94e-31#5i",
        Less,
        Less,
    );
    test(
        "3+i/1267650600228229401496703205376",
        10,
        5,
        "0.50000#10-3.70e-31#5i",
        Greater,
        Less,
    );
    test(
        "-1+i/3000000",
        10,
        5,
        "-4.6962e-14#10-3.28e-7#5i",
        Greater,
        Greater,
    );
    test(
        "-2-i/3000000",
        10,
        5,
        "2.0517e-13#10-6.56e-7#5i",
        Greater,
        Greater,
    );
    test(
        "-3+i/3000000",
        10,
        5,
        "-8.3755e-13#10-2.03e-6#5i",
        Less,
        Less,
    );
    test(
        "4+i/1000000000000000000000000000000",
        10,
        5,
        "0.16675#10-2.10e-31#5i",
        Greater,
        Less,
    );
    test("1000000000000/7+i/4", 10, 5, "-0.0i", Less, Greater);
    test("0", 10, 5, "0.0", Equal, Equal);
    test("1", 10, 5, "1.0000#10", Equal, Equal);
    test("-1", 10, 5, "0.0", Equal, Equal);
    test("-1+i", 10, 5, "-1.2617#10-2.38#5i", Less, Greater);
    test("3", 10, 5, "0.50000#10", Equal, Equal);
    test("-3", 10, 5, "0.0", Equal, Equal);
    test("-8", 10, 5, "0.0", Equal, Equal);
    test("8/27", 10, 5, "0.33008#10", Greater, Equal);
    test("-8/27", 10, 5, "-0.22925#10", Greater, Equal);
    test("i", 10, 5, "-0.56934#10+1.81#5i", Greater, Less);
    test("-8i", 10, 5, "4616.0#10+3.28e5#5i", Less, Greater);
    test("1/2+i/3", 10, 5, "0.60059#10+0.391#5i", Greater, Greater);
    test("-7/5-i/9", 10, 5, "0.39355#10+0.0703#5i", Less, Less);
    test("-2+2i", 10, 5, "74.250#10-36.0#5i", Less, Greater);
    test("3/4-i", 10, 5, "1.6016#10-1.06#5i", Less, Greater);
    test(
        "1/1000003+i/7",
        10,
        5,
        "-0.011795#10+0.148#5i",
        Greater,
        Greater,
    );
}

#[test]
#[should_panic]
fn reciprocal_gamma_gaussian_rational_prec_round_fail_1() {
    let x = GaussianRational::from_str("1/3-19i/7").unwrap();
    ComplexFloat::reciprocal_gamma_gaussian_rational_prec_round(x, 0, 10, Floor, Floor);
}

#[test]
#[should_panic]
fn reciprocal_gamma_gaussian_rational_prec_round_ref_fail_1() {
    let x = GaussianRational::from_str("1/3-19i/7").unwrap();
    ComplexFloat::reciprocal_gamma_gaussian_rational_prec_round_ref(&x, 0, 10, Floor, Floor);
}

#[test]
#[should_panic]
fn reciprocal_gamma_gaussian_rational_prec_round_fail_2() {
    let x = GaussianRational::from_str("1/3-19i/7").unwrap();
    ComplexFloat::reciprocal_gamma_gaussian_rational_prec_round(x, 10, 0, Floor, Floor);
}

#[test]
#[should_panic]
fn reciprocal_gamma_gaussian_rational_prec_round_ref_fail_2() {
    let x = GaussianRational::from_str("1/3-19i/7").unwrap();
    ComplexFloat::reciprocal_gamma_gaussian_rational_prec_round_ref(&x, 10, 0, Floor, Floor);
}

#[test]
#[should_panic]
fn reciprocal_gamma_gaussian_rational_prec_round_fail_3() {
    let x = GaussianRational::from_str("1/3-19i/7").unwrap();
    ComplexFloat::reciprocal_gamma_gaussian_rational_prec_round(x, 5, 5, Exact, Floor);
}

#[test]
#[should_panic]
fn reciprocal_gamma_gaussian_rational_prec_round_ref_fail_3() {
    let x = GaussianRational::from_str("1/3-19i/7").unwrap();
    ComplexFloat::reciprocal_gamma_gaussian_rational_prec_round_ref(&x, 5, 5, Exact, Floor);
}

#[test]
#[should_panic]
fn reciprocal_gamma_gaussian_rational_prec_round_fail_4() {
    let x = GaussianRational::from_str("1/3-19i/7").unwrap();
    ComplexFloat::reciprocal_gamma_gaussian_rational_prec_round(x, 5, 5, Floor, Exact);
}

#[test]
#[should_panic]
fn reciprocal_gamma_gaussian_rational_prec_round_ref_fail_4() {
    let x = GaussianRational::from_str("1/3-19i/7").unwrap();
    ComplexFloat::reciprocal_gamma_gaussian_rational_prec_round_ref(&x, 5, 5, Floor, Exact);
}

#[test]
#[should_panic]
fn reciprocal_gamma_gaussian_rational_prec_fail_1() {
    let x = GaussianRational::from_str("1/3-19i/7").unwrap();
    ComplexFloat::reciprocal_gamma_gaussian_rational_prec(x, 0, 10);
}

#[test]
#[should_panic]
fn reciprocal_gamma_gaussian_rational_prec_ref_fail_1() {
    let x = GaussianRational::from_str("1/3-19i/7").unwrap();
    ComplexFloat::reciprocal_gamma_gaussian_rational_prec_ref(&x, 0, 10);
}

#[test]
#[should_panic]
fn reciprocal_gamma_gaussian_rational_prec_fail_2() {
    let x = GaussianRational::from_str("1/3-19i/7").unwrap();
    ComplexFloat::reciprocal_gamma_gaussian_rational_prec(x, 10, 0);
}

#[test]
#[should_panic]
fn reciprocal_gamma_gaussian_rational_prec_ref_fail_2() {
    let x = GaussianRational::from_str("1/3-19i/7").unwrap();
    ComplexFloat::reciprocal_gamma_gaussian_rational_prec_ref(&x, 10, 0);
}

#[allow(clippy::needless_pass_by_value)]
fn reciprocal_gamma_gaussian_rational_prec_round_helper(
    (x, prec_re, prec_im, rm_re, rm_im): (GaussianRational, u64, u64, RoundingMode, RoundingMode),
) {
    let (z, o_re, o_im) = ComplexFloat::reciprocal_gamma_gaussian_rational_prec_round_ref(
        &x, prec_re, prec_im, rm_re, rm_im,
    );
    assert!(z.is_valid());
    let (z_alt, o_re_alt, o_im_alt) = ComplexFloat::reciprocal_gamma_gaussian_rational_prec_round(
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
    // - f(conj(x)) = conj(f(x))
    let (z_alt, o_re_alt, o_im_alt) = ComplexFloat::reciprocal_gamma_gaussian_rational_prec_round(
        (&x).conjugate(),
        prec_re,
        prec_im,
        rm_re,
        -rm_im,
    );
    assert_eq!(z_alt, (&z).conjugate());
    assert_eq!(o_re_alt, o_re);
    assert_eq!(o_im_alt, o_im.reverse());
    if x.is_real() {
        // - the real part agrees with the real function on the real axis
        let (y, o) = Float::reciprocal_gamma_rational_prec_round(x.real(), prec_re, rm_re);
        assert_eq!(o_re, o);
        assert_eq!(z.real, y);
        assert_eq!(z.imaginary, 0u32);
        assert_eq!(o_im, Equal);
        assert!(z.imaginary.is_sign_positive());
    }
    if let Ok(y) = ComplexFloat::try_from(&x) {
        // - agrees with the function of a `ComplexFloat`, if x can be converted to one
        let (z_alt, o_re_alt, o_im_alt) =
            y.reciprocal_gamma_prec_round(prec_re, prec_im, rm_re, rm_im);
        assert_eq!(z_alt, z);
        assert_eq!(o_re_alt, o_re);
        assert_eq!(o_im_alt, o_im);
    }
}

#[test]
fn reciprocal_gamma_gaussian_rational_prec_round_properties() {
    gaussian_rational_reciprocal_gamma_part_precs_and_rms_gen()
        .test_properties(reciprocal_gamma_gaussian_rational_prec_round_helper);
}

#[allow(clippy::needless_pass_by_value)]
fn reciprocal_gamma_gaussian_rational_prec_helper(
    (x, prec_re, prec_im): (GaussianRational, u64, u64),
) {
    let (z, o_re, o_im) =
        ComplexFloat::reciprocal_gamma_gaussian_rational_prec_ref(&x, prec_re, prec_im);
    assert!(z.is_valid());
    let (z_alt, o_re_alt, o_im_alt) =
        ComplexFloat::reciprocal_gamma_gaussian_rational_prec(x.clone(), prec_re, prec_im);
    assert_eq!(
        ComparableComplexFloatRef(&z_alt),
        ComparableComplexFloatRef(&z)
    );
    assert_eq!(o_re_alt, o_re);
    assert_eq!(o_im_alt, o_im);
    let (z_alt, o_re_alt, o_im_alt) =
        ComplexFloat::reciprocal_gamma_gaussian_rational_prec_round_ref(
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
fn reciprocal_gamma_gaussian_rational_prec_properties() {
    gaussian_rational_part_precs_gen()
        .test_properties(reciprocal_gamma_gaussian_rational_prec_helper);
}
