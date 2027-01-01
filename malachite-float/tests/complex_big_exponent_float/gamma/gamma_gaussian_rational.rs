// Copyright © 2027 Mikhail Hogrefe
//
// This file is part of Malachite.
//
// Malachite is free software: you can redistribute it and/or modify it under the terms of the GNU
// Lesser General Public License (LGPL) as published by the Free Software Foundation; either version
// 3 of the License, or (at your option) any later version. See <https://www.gnu.org/licenses/>.

use core::str::FromStr;
use malachite_base::num::arithmetic::traits::Conjugate;
use malachite_base::num::basic::traits::One;
use malachite_base::num::conversion::traits::{IsInteger, IsReal};
use malachite_base::rounding_modes::RoundingMode::{self, *};
use malachite_float::complex_big_exponent_float::ComparableComplexBigExponentFloatRef;
use malachite_float::test_util::generators::{
    gaussian_rational_gamma_part_precs_and_rms_gen, gaussian_rational_part_precs_gen,
};
use malachite_float::{BigExponentFloat, ComplexBigExponentFloat};
use malachite_q::gaussian_rational::GaussianRational;
use std::cmp::Ordering::{self, *};

#[test]
fn test_gamma_gaussian_rational_prec_round() {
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
            ComplexBigExponentFloat::gamma_gaussian_rational_prec_round(
                x.clone(),
                prec_re,
                prec_im,
                rm_re,
                rm_im,
            ),
            ComplexBigExponentFloat::gamma_gaussian_rational_prec_round_ref(
                &x, prec_re, prec_im, rm_re, rm_im,
            ),
        ] {
            assert!(z.is_valid());
            assert_eq!(z.to_string(), out);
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
        "0.016+0.0078i",
        Less,
        Greater,
    );
    test(
        "1/3-19i/7",
        1,
        1,
        Ceiling,
        Floor,
        "0.031+0.0039i",
        Greater,
        Less,
    );
    test("1/3-19i/7", 1, 1, Down, Up, "0.016+0.0078i", Less, Greater);
    test("1/3-19i/7", 1, 1, Up, Down, "0.031+0.0039i", Greater, Less);
    test(
        "1/3-19i/7",
        1,
        1,
        Nearest,
        Nearest,
        "0.031+0.0078i",
        Greater,
        Greater,
    );
    test(
        "1/3-19i/7",
        1,
        100,
        Floor,
        Ceiling,
        "0.016+0.0075538759991391905619602577372273i",
        Less,
        Greater,
    );
    test(
        "1/3-19i/7",
        1,
        100,
        Ceiling,
        Floor,
        "0.031+0.007553875999139190561960257737221i",
        Greater,
        Less,
    );
    test(
        "1/3-19i/7",
        1,
        100,
        Down,
        Up,
        "0.016+0.0075538759991391905619602577372273i",
        Less,
        Greater,
    );
    test(
        "1/3-19i/7",
        1,
        100,
        Up,
        Down,
        "0.031+0.007553875999139190561960257737221i",
        Greater,
        Less,
    );
    test(
        "1/3-19i/7",
        1,
        100,
        Nearest,
        Nearest,
        "0.031+0.0075538759991391905619602577372273i",
        Greater,
        Greater,
    );
    test(
        "1/3-19i/7",
        100,
        1,
        Floor,
        Ceiling,
        "0.02892025235678233701505661976526+0.0078i",
        Less,
        Greater,
    );
    test(
        "1/3-19i/7",
        100,
        1,
        Ceiling,
        Floor,
        "0.028920252356782337015056619765283+0.0039i",
        Greater,
        Less,
    );
    test(
        "1/3-19i/7",
        100,
        1,
        Down,
        Up,
        "0.02892025235678233701505661976526+0.0078i",
        Less,
        Greater,
    );
    test(
        "1/3-19i/7",
        100,
        1,
        Up,
        Down,
        "0.028920252356782337015056619765283+0.0039i",
        Greater,
        Less,
    );
    test(
        "1/3-19i/7",
        100,
        1,
        Nearest,
        Nearest,
        "0.02892025235678233701505661976526+0.0078i",
        Less,
        Greater,
    );
    test(
        "1/3-19i/7",
        20,
        53,
        Floor,
        Ceiling,
        "0.02892023+0.0075538759991391913i",
        Less,
        Greater,
    );
    test(
        "1/3-19i/7",
        20,
        53,
        Ceiling,
        Floor,
        "0.028920263+0.0075538759991391905i",
        Greater,
        Less,
    );
    test(
        "1/3-19i/7",
        20,
        53,
        Down,
        Up,
        "0.02892023+0.0075538759991391913i",
        Less,
        Greater,
    );
    test(
        "1/3-19i/7",
        20,
        53,
        Up,
        Down,
        "0.028920263+0.0075538759991391905i",
        Greater,
        Less,
    );
    test(
        "1/3-19i/7",
        20,
        53,
        Nearest,
        Nearest,
        "0.028920263+0.0075538759991391905i",
        Greater,
        Less,
    );
    test("1/3", 10, 5, Nearest, Floor, "2.680", Greater, Equal);
    test("i/3", 10, 5, Nearest, Floor, "-0.4873-2.75i", Less, Less);
    test("1/3+i/2", 10, 5, Nearest, Floor, "0.6738-1.12i", Less, Less);
    test(
        "-1/3+5i/2",
        10,
        5,
        Nearest,
        Floor,
        "-0.001568-0.023i",
        Less,
        Less,
    );
    test(
        "13i/7",
        10,
        5,
        Nearest,
        Floor,
        "0.0032387-0.102i",
        Greater,
        Less,
    );
    test("13/7", 10, 5, Nearest, Floor, "0.94824", Greater, Equal);
    test("-13/7", 10, 5, Nearest, Floor, "4.1172", Greater, Equal);
    test("5/2", 10, 5, Nearest, Floor, "1.3301", Greater, Equal);
    test("6", 10, 5, Nearest, Floor, "120.0", Equal, Equal);
    test("-6", 10, 5, Nearest, Floor, "NaN+NaN*i", Equal, Equal);
    test(
        "2i",
        10,
        5,
        Nearest,
        Floor,
        "0.0099030-0.078i",
        Greater,
        Less,
    );
    test(
        "-5i/3",
        10,
        5,
        Nearest,
        Floor,
        "-0.011398+0.141i",
        Greater,
        Less,
    );
    test("-7/3", 10, 5, Nearest, Floor, "-1.3066", Less, Equal);
    test(
        "100/3+i/7",
        10,
        5,
        Nearest,
        Floor,
        "7.3860e35+3.95e35i",
        Greater,
        Less,
    );
    test(
        "-100/3+i/7",
        10,
        5,
        Nearest,
        Floor,
        "8.412e-38+7.64e-38i",
        Less,
        Less,
    );
    test(
        "1/7+100i/3",
        10,
        5,
        Nearest,
        Floor,
        "3.3798e-24+1.24e-23i",
        Greater,
        Less,
    );
    test(
        "1/3000000+i/7000000",
        10,
        5,
        Nearest,
        Floor,
        "2.5354e6-1.11e6i",
        Greater,
        Less,
    );
    test(
        "-1/3000000-i/7000000",
        10,
        5,
        Nearest,
        Floor,
        "-2.5354e6+1.0e6i",
        Less,
        Less,
    );
    test(
        "-1+i/3000000",
        10,
        5,
        Nearest,
        Floor,
        "-0.4229+2.88e6i",
        Less,
        Less,
    );
    test(
        "-2-i/3000000",
        10,
        5,
        Nearest,
        Floor,
        "0.46143+1.44e6i",
        Greater,
        Less,
    );
    test(
        "-3+i/3000000",
        10,
        5,
        Nearest,
        Floor,
        "-0.2095+4.92e5i",
        Less,
        Less,
    );
    test(
        "4+i/1000000000000000000000000000000",
        10,
        5,
        Nearest,
        Floor,
        "6.0+7.49e-30i",
        Greater,
        Less,
    );
    test(
        "1000000000000/7+i/4",
        10,
        5,
        Nearest,
        Floor,
        "4.0012e1531515354006+5.4e1531515354005i",
        Greater,
        Less,
    );
    test("0", 10, 5, Nearest, Floor, "NaN+NaN*i", Equal, Equal);
    test("1", 10, 5, Nearest, Floor, "1.0", Equal, Equal);
    test("-1", 10, 5, Nearest, Floor, "NaN+NaN*i", Equal, Equal);
    test("-1+i", 10, 5, Nearest, Floor, "-0.17163+0.31i", Less, Less);
    test("3", 10, 5, Nearest, Floor, "2.0", Equal, Equal);
    test("-3", 10, 5, Nearest, Floor, "NaN+NaN*i", Equal, Equal);
    test("-8", 10, 5, Nearest, Floor, "NaN+NaN*i", Equal, Equal);
    test("8/27", 10, 5, Nearest, Floor, "3.031", Greater, Equal);
    test("-8/27", 10, 5, Nearest, Floor, "-4.359", Greater, Equal);
    test("i", 10, 5, Nearest, Floor, "-0.15503-0.50i", Less, Less);
    test(
        "-8i",
        10,
        5,
        Nearest,
        Floor,
        "4.412e-8-3.10e-6i",
        Greater,
        Less,
    );
    test(
        "1/2+i/3",
        10,
        5,
        Nearest,
        Floor,
        "1.180-0.781i",
        Greater,
        Less,
    );
    test(
        "-7/5-i/9",
        10,
        5,
        Nearest,
        Floor,
        "2.4570-0.453i",
        Less,
        Less,
    );
    test(
        "-2+2i",
        10,
        5,
        Nearest,
        Floor,
        "0.01089+0.00513i",
        Less,
        Less,
    );
    test(
        "3/4-i",
        10,
        5,
        Nearest,
        Floor,
        "0.4268+0.281i",
        Greater,
        Less,
    );
    test(
        "1/1000003+i/7",
        10,
        5,
        Nearest,
        Floor,
        "-0.5586-7.0i",
        Greater,
        Less,
    );
    test("5", 20, 20, Exact, Exact, "24.0", Equal, Equal);
    test("-3", 20, 20, Exact, Exact, "NaN+NaN*i", Equal, Equal);
}

#[test]
fn test_gamma_gaussian_rational_prec() {
    let test =
        |s, prec_re: u64, prec_im: u64, out: &str, o_re_out: Ordering, o_im_out: Ordering| {
            let x = GaussianRational::from_str(s).unwrap();
            for (z, o_re, o_im) in [
                ComplexBigExponentFloat::gamma_gaussian_rational_prec(x.clone(), prec_re, prec_im),
                ComplexBigExponentFloat::gamma_gaussian_rational_prec_ref(&x, prec_re, prec_im),
            ] {
                assert!(z.is_valid());
                assert_eq!(z.to_string(), out);
                assert_eq!(o_re, o_re_out);
                assert_eq!(o_im, o_im_out);
            }
        };
    test("1/3-19i/7", 1, 1, "0.031+0.0078i", Greater, Greater);
    test(
        "1/3-19i/7",
        1,
        100,
        "0.031+0.0075538759991391905619602577372273i",
        Greater,
        Greater,
    );
    test(
        "1/3-19i/7",
        100,
        1,
        "0.02892025235678233701505661976526+0.0078i",
        Less,
        Greater,
    );
    test(
        "1/3-19i/7",
        20,
        53,
        "0.028920263+0.0075538759991391905i",
        Greater,
        Less,
    );
    test("1/3", 10, 5, "2.680", Greater, Equal);
    test("i/3", 10, 5, "-0.4873-2.75i", Less, Less);
    test("1/3+i/2", 10, 5, "0.6738-1.12i", Less, Less);
    test("-1/3+5i/2", 10, 5, "-0.001568-0.0225i", Less, Greater);
    test("13i/7", 10, 5, "0.0032387-0.0977i", Greater, Greater);
    test("13/7", 10, 5, "0.94824", Greater, Equal);
    test("-13/7", 10, 5, "4.1172", Greater, Equal);
    test("5/2", 10, 5, "1.3301", Greater, Equal);
    test("6", 10, 5, "120.0", Equal, Equal);
    test("-6", 10, 5, "NaN+NaN*i", Equal, Equal);
    test("2i", 10, 5, "0.0099030-0.0742i", Greater, Greater);
    test("-5i/3", 10, 5, "-0.011398+0.141i", Greater, Less);
    test("-7/3", 10, 5, "-1.3066", Less, Equal);
    test("100/3+i/7", 10, 5, "7.3860e35+3.95e35i", Greater, Less);
    test("-100/3+i/7", 10, 5, "8.412e-38+7.64e-38i", Less, Less);
    test("1/7+100i/3", 10, 5, "3.3798e-24+1.24e-23i", Greater, Less);
    test(
        "1/3000000+i/7000000",
        10,
        5,
        "2.5354e6-1.11e6i",
        Greater,
        Less,
    );
    test(
        "-1/3000000-i/7000000",
        10,
        5,
        "-2.5354e6+1.11e6i",
        Less,
        Greater,
    );
    test("-1+i/3000000", 10, 5, "-0.4229+3.01e6i", Less, Greater);
    test("-2-i/3000000", 10, 5, "0.46143+1.51e6i", Greater, Greater);
    test("-3+i/3000000", 10, 5, "-0.2095+5.08e5i", Less, Greater);
    test(
        "4+i/1000000000000000000000000000000",
        10,
        5,
        "6.0+7.49e-30i",
        Greater,
        Less,
    );
    test(
        "1000000000000/7+i/4",
        10,
        5,
        "4.0012e1531515354006+5.71e1531515354005i",
        Greater,
        Greater,
    );
    test("0", 10, 5, "NaN+NaN*i", Equal, Equal);
    test("1", 10, 5, "1.0", Equal, Equal);
    test("-1", 10, 5, "NaN+NaN*i", Equal, Equal);
    test("-1+i", 10, 5, "-0.17163+0.328i", Less, Greater);
    test("3", 10, 5, "2.0", Equal, Equal);
    test("-3", 10, 5, "NaN+NaN*i", Equal, Equal);
    test("-8", 10, 5, "NaN+NaN*i", Equal, Equal);
    test("8/27", 10, 5, "3.031", Greater, Equal);
    test("-8/27", 10, 5, "-4.359", Greater, Equal);
    test("i", 10, 5, "-0.15503-0.50i", Less, Less);
    test("-8i", 10, 5, "4.412e-8-3.10e-6i", Greater, Less);
    test("1/2+i/3", 10, 5, "1.180-0.75i", Greater, Greater);
    test("-7/5-i/9", 10, 5, "2.4570-0.453i", Less, Less);
    test("-2+2i", 10, 5, "0.01089+0.00537i", Less, Greater);
    test("3/4-i", 10, 5, "0.4268+0.297i", Greater, Greater);
    test("1/1000003+i/7", 10, 5, "-0.5586-6.75i", Greater, Greater);
}

#[test]
#[should_panic]
fn gamma_gaussian_rational_prec_round_fail_1() {
    let x = GaussianRational::from_str("1/3-19i/7").unwrap();
    ComplexBigExponentFloat::gamma_gaussian_rational_prec_round(x, 0, 10, Floor, Floor);
}

#[test]
#[should_panic]
fn gamma_gaussian_rational_prec_round_ref_fail_1() {
    let x = GaussianRational::from_str("1/3-19i/7").unwrap();
    ComplexBigExponentFloat::gamma_gaussian_rational_prec_round_ref(&x, 0, 10, Floor, Floor);
}

#[test]
#[should_panic]
fn gamma_gaussian_rational_prec_round_fail_2() {
    let x = GaussianRational::from_str("1/3-19i/7").unwrap();
    ComplexBigExponentFloat::gamma_gaussian_rational_prec_round(x, 10, 0, Floor, Floor);
}

#[test]
#[should_panic]
fn gamma_gaussian_rational_prec_round_ref_fail_2() {
    let x = GaussianRational::from_str("1/3-19i/7").unwrap();
    ComplexBigExponentFloat::gamma_gaussian_rational_prec_round_ref(&x, 10, 0, Floor, Floor);
}

#[test]
#[should_panic]
fn gamma_gaussian_rational_prec_round_fail_3() {
    let x = GaussianRational::from_str("1/3-19i/7").unwrap();
    ComplexBigExponentFloat::gamma_gaussian_rational_prec_round(x, 5, 5, Exact, Floor);
}

#[test]
#[should_panic]
fn gamma_gaussian_rational_prec_round_ref_fail_3() {
    let x = GaussianRational::from_str("1/3-19i/7").unwrap();
    ComplexBigExponentFloat::gamma_gaussian_rational_prec_round_ref(&x, 5, 5, Exact, Floor);
}

#[test]
#[should_panic]
fn gamma_gaussian_rational_prec_round_fail_4() {
    let x = GaussianRational::from_str("1/3-19i/7").unwrap();
    ComplexBigExponentFloat::gamma_gaussian_rational_prec_round(x, 5, 5, Floor, Exact);
}

#[test]
#[should_panic]
fn gamma_gaussian_rational_prec_round_ref_fail_4() {
    let x = GaussianRational::from_str("1/3-19i/7").unwrap();
    ComplexBigExponentFloat::gamma_gaussian_rational_prec_round_ref(&x, 5, 5, Floor, Exact);
}

#[test]
#[should_panic]
fn gamma_gaussian_rational_prec_fail_1() {
    let x = GaussianRational::from_str("1/3-19i/7").unwrap();
    ComplexBigExponentFloat::gamma_gaussian_rational_prec(x, 0, 10);
}

#[test]
#[should_panic]
fn gamma_gaussian_rational_prec_ref_fail_1() {
    let x = GaussianRational::from_str("1/3-19i/7").unwrap();
    ComplexBigExponentFloat::gamma_gaussian_rational_prec_ref(&x, 0, 10);
}

#[test]
#[should_panic]
fn gamma_gaussian_rational_prec_fail_2() {
    let x = GaussianRational::from_str("1/3-19i/7").unwrap();
    ComplexBigExponentFloat::gamma_gaussian_rational_prec(x, 10, 0);
}

#[test]
#[should_panic]
fn gamma_gaussian_rational_prec_ref_fail_2() {
    let x = GaussianRational::from_str("1/3-19i/7").unwrap();
    ComplexBigExponentFloat::gamma_gaussian_rational_prec_ref(&x, 10, 0);
}

#[allow(clippy::needless_pass_by_value)]
fn gamma_gaussian_rational_prec_round_helper(
    (x, prec_re, prec_im, rm_re, rm_im): (GaussianRational, u64, u64, RoundingMode, RoundingMode),
) {
    let (z, o_re, o_im) = ComplexBigExponentFloat::gamma_gaussian_rational_prec_round_ref(
        &x, prec_re, prec_im, rm_re, rm_im,
    );
    assert!(z.is_valid());
    let (z_alt, o_re_alt, o_im_alt) = ComplexBigExponentFloat::gamma_gaussian_rational_prec_round(
        x.clone(),
        prec_re,
        prec_im,
        rm_re,
        rm_im,
    );
    assert_eq!(
        ComparableComplexBigExponentFloatRef(&z_alt),
        ComparableComplexBigExponentFloatRef(&z)
    );
    assert_eq!(o_re_alt, o_re);
    assert_eq!(o_im_alt, o_im);
    if !z.real.is_nan() {
        // - f(conj(x)) = conj(f(x))
        let (z_alt, o_re_alt, o_im_alt) =
            ComplexBigExponentFloat::gamma_gaussian_rational_prec_round(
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
        // - agrees with the real function on the real axis
        let (y, o) = BigExponentFloat::gamma_rational_prec_round(x.real(), prec_re, rm_re);
        assert_eq!(z.real.is_nan(), y.is_nan());
        assert_eq!(o_re, o);
        if !y.is_nan() {
            assert_eq!(z.real, y);
            assert_eq!(z.imaginary, 0u32);
        }
        assert_eq!(o_im, Equal);
    }
    if !z.real.is_nan()
        && let Ok(y) = ComplexBigExponentFloat::try_from(&x)
    {
        // - agrees with the function of a `ComplexBigExponentFloat`, if x can be converted to one
        let (z_alt, o_re_alt, o_im_alt) = y.gamma_prec_round(prec_re, prec_im, rm_re, rm_im);
        assert_eq!(z_alt, z);
        assert_eq!(o_re_alt, o_re);
        assert_eq!(o_im_alt, o_im);
    }
    let zero_or_pole = x.is_real() && x.real() <= 0u32 && x.real().is_integer();
    if !zero_or_pole {
        // - f(x + 1) = xf(x)
        const PREC: u64 = 100;
        let y = ComplexBigExponentFloat::gamma_gaussian_rational_prec_ref(&x, PREC, PREC).0;
        let y = y.mul_gaussian_rational_prec_val_ref(&x, PREC, PREC).0;
        let y_alt = ComplexBigExponentFloat::gamma_gaussian_rational_prec(
            &x + GaussianRational::ONE,
            PREC,
            PREC,
        )
        .0;
        let difference = y.sub_prec_val_ref(&y_alt, PREC, PREC).0;
        assert!(difference.abs_squared_prec(PREC).0 <= y_alt.abs_squared_prec(PREC).0 >> 180u32);
    }
}

#[test]
fn gamma_gaussian_rational_prec_round_properties() {
    gaussian_rational_gamma_part_precs_and_rms_gen()
        .test_properties(gamma_gaussian_rational_prec_round_helper);
}

#[allow(clippy::needless_pass_by_value)]
fn gamma_gaussian_rational_prec_helper((x, prec_re, prec_im): (GaussianRational, u64, u64)) {
    let (z, o_re, o_im) =
        ComplexBigExponentFloat::gamma_gaussian_rational_prec_ref(&x, prec_re, prec_im);
    assert!(z.is_valid());
    let (z_alt, o_re_alt, o_im_alt) =
        ComplexBigExponentFloat::gamma_gaussian_rational_prec(x.clone(), prec_re, prec_im);
    assert_eq!(
        ComparableComplexBigExponentFloatRef(&z_alt),
        ComparableComplexBigExponentFloatRef(&z)
    );
    assert_eq!(o_re_alt, o_re);
    assert_eq!(o_im_alt, o_im);
    let (z_alt, o_re_alt, o_im_alt) =
        ComplexBigExponentFloat::gamma_gaussian_rational_prec_round_ref(
            &x, prec_re, prec_im, Nearest, Nearest,
        );
    assert_eq!(
        ComparableComplexBigExponentFloatRef(&z_alt),
        ComparableComplexBigExponentFloatRef(&z)
    );
    assert_eq!(o_re_alt, o_re);
    assert_eq!(o_im_alt, o_im);
}

#[test]
fn gamma_gaussian_rational_prec_properties() {
    gaussian_rational_part_precs_gen().test_properties(gamma_gaussian_rational_prec_helper);
}
