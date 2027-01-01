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
    gaussian_rational_gamma_part_precs_and_rms_gen, gaussian_rational_part_precs_gen,
};
use malachite_float::{ComparableComplexFloatRef, ComplexFloat, Float};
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
            ComplexFloat::gamma_gaussian_rational_prec_round(
                x.clone(),
                prec_re,
                prec_im,
                rm_re,
                rm_im,
            ),
            ComplexFloat::gamma_gaussian_rational_prec_round_ref(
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
        "0.016#1+0.0078#1i",
        Less,
        Greater,
    );
    test(
        "1/3-19i/7",
        1,
        1,
        Ceiling,
        Floor,
        "0.031#1+0.0039#1i",
        Greater,
        Less,
    );
    test(
        "1/3-19i/7",
        1,
        1,
        Down,
        Up,
        "0.016#1+0.0078#1i",
        Less,
        Greater,
    );
    test(
        "1/3-19i/7",
        1,
        1,
        Up,
        Down,
        "0.031#1+0.0039#1i",
        Greater,
        Less,
    );
    test(
        "1/3-19i/7",
        1,
        1,
        Nearest,
        Nearest,
        "0.031#1+0.0078#1i",
        Greater,
        Greater,
    );
    test(
        "1/3-19i/7",
        1,
        100,
        Floor,
        Ceiling,
        "0.016#1+0.0075538759991391905619602577372273#100i",
        Less,
        Greater,
    );
    test(
        "1/3-19i/7",
        1,
        100,
        Ceiling,
        Floor,
        "0.031#1+0.0075538759991391905619602577372212#100i",
        Greater,
        Less,
    );
    test(
        "1/3-19i/7",
        1,
        100,
        Down,
        Up,
        "0.016#1+0.0075538759991391905619602577372273#100i",
        Less,
        Greater,
    );
    test(
        "1/3-19i/7",
        1,
        100,
        Up,
        Down,
        "0.031#1+0.0075538759991391905619602577372212#100i",
        Greater,
        Less,
    );
    test(
        "1/3-19i/7",
        1,
        100,
        Nearest,
        Nearest,
        "0.031#1+0.0075538759991391905619602577372273#100i",
        Greater,
        Greater,
    );
    test(
        "1/3-19i/7",
        100,
        1,
        Floor,
        Ceiling,
        "0.028920252356782337015056619765259#100+0.0078#1i",
        Less,
        Greater,
    );
    test(
        "1/3-19i/7",
        100,
        1,
        Ceiling,
        Floor,
        "0.028920252356782337015056619765283#100+0.0039#1i",
        Greater,
        Less,
    );
    test(
        "1/3-19i/7",
        100,
        1,
        Down,
        Up,
        "0.028920252356782337015056619765259#100+0.0078#1i",
        Less,
        Greater,
    );
    test(
        "1/3-19i/7",
        100,
        1,
        Up,
        Down,
        "0.028920252356782337015056619765283#100+0.0039#1i",
        Greater,
        Less,
    );
    test(
        "1/3-19i/7",
        100,
        1,
        Nearest,
        Nearest,
        "0.028920252356782337015056619765259#100+0.0078#1i",
        Less,
        Greater,
    );
    test(
        "1/3-19i/7",
        20,
        53,
        Floor,
        Ceiling,
        "0.028920233#20+0.0075538759991391913#53i",
        Less,
        Greater,
    );
    test(
        "1/3-19i/7",
        20,
        53,
        Ceiling,
        Floor,
        "0.028920263#20+0.0075538759991391905#53i",
        Greater,
        Less,
    );
    test(
        "1/3-19i/7",
        20,
        53,
        Down,
        Up,
        "0.028920233#20+0.0075538759991391913#53i",
        Less,
        Greater,
    );
    test(
        "1/3-19i/7",
        20,
        53,
        Up,
        Down,
        "0.028920263#20+0.0075538759991391905#53i",
        Greater,
        Less,
    );
    test(
        "1/3-19i/7",
        20,
        53,
        Nearest,
        Nearest,
        "0.028920263#20+0.0075538759991391905#53i",
        Greater,
        Less,
    );
    test("1/3", 10, 5, Nearest, Floor, "2.6797#10", Greater, Equal);
    test(
        "i/3",
        10,
        5,
        Nearest,
        Floor,
        "-0.48730#10-2.75#5i",
        Less,
        Less,
    );
    test(
        "1/3+i/2",
        10,
        5,
        Nearest,
        Floor,
        "0.67383#10-1.12#5i",
        Less,
        Less,
    );
    test(
        "-1/3+5i/2",
        10,
        5,
        Nearest,
        Floor,
        "-0.0015678#10-0.0234#5i",
        Less,
        Less,
    );
    test(
        "13i/7",
        10,
        5,
        Nearest,
        Floor,
        "0.0032387#10-0.102#5i",
        Greater,
        Less,
    );
    test("13/7", 10, 5, Nearest, Floor, "0.94824#10", Greater, Equal);
    test("-13/7", 10, 5, Nearest, Floor, "4.1172#10", Greater, Equal);
    test("5/2", 10, 5, Nearest, Floor, "1.3301#10", Greater, Equal);
    test("6", 10, 5, Nearest, Floor, "120.00#10", Equal, Equal);
    test("-6", 10, 5, Nearest, Floor, "NaN+NaN*i", Equal, Equal);
    test(
        "2i",
        10,
        5,
        Nearest,
        Floor,
        "0.0099030#10-0.0781#5i",
        Greater,
        Less,
    );
    test(
        "-5i/3",
        10,
        5,
        Nearest,
        Floor,
        "-0.011398#10+0.141#5i",
        Greater,
        Less,
    );
    test("-7/3", 10, 5, Nearest, Floor, "-1.3066#10", Less, Equal);
    test(
        "100/3+i/7",
        10,
        5,
        Nearest,
        Floor,
        "7.3860e35#10+3.95e35#5i",
        Greater,
        Less,
    );
    test(
        "-100/3+i/7",
        10,
        5,
        Nearest,
        Floor,
        "8.4121e-38#10+7.64e-38#5i",
        Less,
        Less,
    );
    test(
        "1/7+100i/3",
        10,
        5,
        Nearest,
        Floor,
        "3.3798e-24#10+1.24e-23#5i",
        Greater,
        Less,
    );
    test(
        "1/3000000+i/7000000",
        10,
        5,
        Nearest,
        Floor,
        "2.5354e6#10-1.11e6#5i",
        Greater,
        Less,
    );
    test(
        "-1/3000000-i/7000000",
        10,
        5,
        Nearest,
        Floor,
        "-2.5354e6#10+1.05e6#5i",
        Less,
        Less,
    );
    test(
        "-1+i/3000000",
        10,
        5,
        Nearest,
        Floor,
        "-0.42285#10+2.88e6#5i",
        Less,
        Less,
    );
    test(
        "-2-i/3000000",
        10,
        5,
        Nearest,
        Floor,
        "0.46143#10+1.44e6#5i",
        Greater,
        Less,
    );
    test(
        "-3+i/3000000",
        10,
        5,
        Nearest,
        Floor,
        "-0.20947#10+4.92e5#5i",
        Less,
        Less,
    );
    test(
        "4+i/1000000000000000000000000000000",
        10,
        5,
        Nearest,
        Floor,
        "6.0000#10+7.49e-30#5i",
        Greater,
        Less,
    );
    test(
        "1000000000000/7+i/4",
        10,
        5,
        Nearest,
        Floor,
        "Infinity+2.03e323228496#5i",
        Greater,
        Less,
    );
    test("0", 10, 5, Nearest, Floor, "NaN+NaN*i", Equal, Equal);
    test("1", 10, 5, Nearest, Floor, "1.0000#10", Equal, Equal);
    test("-1", 10, 5, Nearest, Floor, "NaN+NaN*i", Equal, Equal);
    test(
        "-1+i",
        10,
        5,
        Nearest,
        Floor,
        "-0.17163#10+0.312#5i",
        Less,
        Less,
    );
    test("3", 10, 5, Nearest, Floor, "2.0000#10", Equal, Equal);
    test("-3", 10, 5, Nearest, Floor, "NaN+NaN*i", Equal, Equal);
    test("-8", 10, 5, Nearest, Floor, "NaN+NaN*i", Equal, Equal);
    test("8/27", 10, 5, Nearest, Floor, "3.0312#10", Greater, Equal);
    test("-8/27", 10, 5, Nearest, Floor, "-4.3594#10", Greater, Equal);
    test(
        "i",
        10,
        5,
        Nearest,
        Floor,
        "-0.15503#10-0.500#5i",
        Less,
        Less,
    );
    test(
        "-8i",
        10,
        5,
        Nearest,
        Floor,
        "4.4121e-8#10-3.10e-6#5i",
        Greater,
        Less,
    );
    test(
        "1/2+i/3",
        10,
        5,
        Nearest,
        Floor,
        "1.1797#10-0.781#5i",
        Greater,
        Less,
    );
    test(
        "-7/5-i/9",
        10,
        5,
        Nearest,
        Floor,
        "2.4570#10-0.453#5i",
        Less,
        Less,
    );
    test(
        "-2+2i",
        10,
        5,
        Nearest,
        Floor,
        "0.010895#10+0.00513#5i",
        Less,
        Less,
    );
    test(
        "3/4-i",
        10,
        5,
        Nearest,
        Floor,
        "0.42676#10+0.281#5i",
        Greater,
        Less,
    );
    test(
        "1/1000003+i/7",
        10,
        5,
        Nearest,
        Floor,
        "-0.55859#10-7.00#5i",
        Greater,
        Less,
    );
    test("5", 20, 20, Exact, Exact, "24.000000#20", Equal, Equal);
    test("-3", 20, 20, Exact, Exact, "NaN+NaN*i", Equal, Equal);
}

#[test]
fn test_gamma_gaussian_rational_prec() {
    let test =
        |s, prec_re: u64, prec_im: u64, out: &str, o_re_out: Ordering, o_im_out: Ordering| {
            let x = GaussianRational::from_str(s).unwrap();
            for (z, o_re, o_im) in [
                ComplexFloat::gamma_gaussian_rational_prec(x.clone(), prec_re, prec_im),
                ComplexFloat::gamma_gaussian_rational_prec_ref(&x, prec_re, prec_im),
            ] {
                assert!(z.is_valid());
                assert_eq!(ComparableComplexFloatRef(&z).to_string(), out);
                assert_eq!(o_re, o_re_out);
                assert_eq!(o_im, o_im_out);
            }
        };
    test("1/3-19i/7", 1, 1, "0.031#1+0.0078#1i", Greater, Greater);
    test(
        "1/3-19i/7",
        1,
        100,
        "0.031#1+0.0075538759991391905619602577372273#100i",
        Greater,
        Greater,
    );
    test(
        "1/3-19i/7",
        100,
        1,
        "0.028920252356782337015056619765259#100+0.0078#1i",
        Less,
        Greater,
    );
    test(
        "1/3-19i/7",
        20,
        53,
        "0.028920263#20+0.0075538759991391905#53i",
        Greater,
        Less,
    );
    test("1/3", 10, 5, "2.6797#10", Greater, Equal);
    test("i/3", 10, 5, "-0.48730#10-2.75#5i", Less, Less);
    test("1/3+i/2", 10, 5, "0.67383#10-1.12#5i", Less, Less);
    test("-1/3+5i/2", 10, 5, "-0.0015678#10-0.0225#5i", Less, Greater);
    test("13i/7", 10, 5, "0.0032387#10-0.0977#5i", Greater, Greater);
    test("13/7", 10, 5, "0.94824#10", Greater, Equal);
    test("-13/7", 10, 5, "4.1172#10", Greater, Equal);
    test("5/2", 10, 5, "1.3301#10", Greater, Equal);
    test("6", 10, 5, "120.00#10", Equal, Equal);
    test("-6", 10, 5, "NaN+NaN*i", Equal, Equal);
    test("2i", 10, 5, "0.0099030#10-0.0742#5i", Greater, Greater);
    test("-5i/3", 10, 5, "-0.011398#10+0.141#5i", Greater, Less);
    test("-7/3", 10, 5, "-1.3066#10", Less, Equal);
    test("100/3+i/7", 10, 5, "7.3860e35#10+3.95e35#5i", Greater, Less);
    test("-100/3+i/7", 10, 5, "8.4121e-38#10+7.64e-38#5i", Less, Less);
    test(
        "1/7+100i/3",
        10,
        5,
        "3.3798e-24#10+1.24e-23#5i",
        Greater,
        Less,
    );
    test(
        "1/3000000+i/7000000",
        10,
        5,
        "2.5354e6#10-1.11e6#5i",
        Greater,
        Less,
    );
    test(
        "-1/3000000-i/7000000",
        10,
        5,
        "-2.5354e6#10+1.11e6#5i",
        Less,
        Greater,
    );
    test(
        "-1+i/3000000",
        10,
        5,
        "-0.42285#10+3.01e6#5i",
        Less,
        Greater,
    );
    test(
        "-2-i/3000000",
        10,
        5,
        "0.46143#10+1.51e6#5i",
        Greater,
        Greater,
    );
    test(
        "-3+i/3000000",
        10,
        5,
        "-0.20947#10+5.08e5#5i",
        Less,
        Greater,
    );
    test(
        "4+i/1000000000000000000000000000000",
        10,
        5,
        "6.0000#10+7.49e-30#5i",
        Greater,
        Less,
    );
    test(
        "1000000000000/7+i/4",
        10,
        5,
        "Infinity+Infinity*i",
        Greater,
        Greater,
    );
    test("0", 10, 5, "NaN+NaN*i", Equal, Equal);
    test("1", 10, 5, "1.0000#10", Equal, Equal);
    test("-1", 10, 5, "NaN+NaN*i", Equal, Equal);
    test("-1+i", 10, 5, "-0.17163#10+0.328#5i", Less, Greater);
    test("3", 10, 5, "2.0000#10", Equal, Equal);
    test("-3", 10, 5, "NaN+NaN*i", Equal, Equal);
    test("-8", 10, 5, "NaN+NaN*i", Equal, Equal);
    test("8/27", 10, 5, "3.0312#10", Greater, Equal);
    test("-8/27", 10, 5, "-4.3594#10", Greater, Equal);
    test("i", 10, 5, "-0.15503#10-0.500#5i", Less, Less);
    test("-8i", 10, 5, "4.4121e-8#10-3.10e-6#5i", Greater, Less);
    test("1/2+i/3", 10, 5, "1.1797#10-0.750#5i", Greater, Greater);
    test("-7/5-i/9", 10, 5, "2.4570#10-0.453#5i", Less, Less);
    test("-2+2i", 10, 5, "0.010895#10+0.00537#5i", Less, Greater);
    test("3/4-i", 10, 5, "0.42676#10+0.297#5i", Greater, Greater);
    test(
        "1/1000003+i/7",
        10,
        5,
        "-0.55859#10-6.75#5i",
        Greater,
        Greater,
    );
}

#[test]
#[should_panic]
fn gamma_gaussian_rational_prec_round_fail_1() {
    let x = GaussianRational::from_str("1/3-19i/7").unwrap();
    ComplexFloat::gamma_gaussian_rational_prec_round(x, 0, 10, Floor, Floor);
}

#[test]
#[should_panic]
fn gamma_gaussian_rational_prec_round_ref_fail_1() {
    let x = GaussianRational::from_str("1/3-19i/7").unwrap();
    ComplexFloat::gamma_gaussian_rational_prec_round_ref(&x, 0, 10, Floor, Floor);
}

#[test]
#[should_panic]
fn gamma_gaussian_rational_prec_round_fail_2() {
    let x = GaussianRational::from_str("1/3-19i/7").unwrap();
    ComplexFloat::gamma_gaussian_rational_prec_round(x, 10, 0, Floor, Floor);
}

#[test]
#[should_panic]
fn gamma_gaussian_rational_prec_round_ref_fail_2() {
    let x = GaussianRational::from_str("1/3-19i/7").unwrap();
    ComplexFloat::gamma_gaussian_rational_prec_round_ref(&x, 10, 0, Floor, Floor);
}

#[test]
#[should_panic]
fn gamma_gaussian_rational_prec_round_fail_3() {
    let x = GaussianRational::from_str("1/3-19i/7").unwrap();
    ComplexFloat::gamma_gaussian_rational_prec_round(x, 5, 5, Exact, Floor);
}

#[test]
#[should_panic]
fn gamma_gaussian_rational_prec_round_ref_fail_3() {
    let x = GaussianRational::from_str("1/3-19i/7").unwrap();
    ComplexFloat::gamma_gaussian_rational_prec_round_ref(&x, 5, 5, Exact, Floor);
}

#[test]
#[should_panic]
fn gamma_gaussian_rational_prec_round_fail_4() {
    let x = GaussianRational::from_str("1/3-19i/7").unwrap();
    ComplexFloat::gamma_gaussian_rational_prec_round(x, 5, 5, Floor, Exact);
}

#[test]
#[should_panic]
fn gamma_gaussian_rational_prec_round_ref_fail_4() {
    let x = GaussianRational::from_str("1/3-19i/7").unwrap();
    ComplexFloat::gamma_gaussian_rational_prec_round_ref(&x, 5, 5, Floor, Exact);
}

#[test]
#[should_panic]
fn gamma_gaussian_rational_prec_fail_1() {
    let x = GaussianRational::from_str("1/3-19i/7").unwrap();
    ComplexFloat::gamma_gaussian_rational_prec(x, 0, 10);
}

#[test]
#[should_panic]
fn gamma_gaussian_rational_prec_ref_fail_1() {
    let x = GaussianRational::from_str("1/3-19i/7").unwrap();
    ComplexFloat::gamma_gaussian_rational_prec_ref(&x, 0, 10);
}

#[test]
#[should_panic]
fn gamma_gaussian_rational_prec_fail_2() {
    let x = GaussianRational::from_str("1/3-19i/7").unwrap();
    ComplexFloat::gamma_gaussian_rational_prec(x, 10, 0);
}

#[test]
#[should_panic]
fn gamma_gaussian_rational_prec_ref_fail_2() {
    let x = GaussianRational::from_str("1/3-19i/7").unwrap();
    ComplexFloat::gamma_gaussian_rational_prec_ref(&x, 10, 0);
}

#[allow(clippy::needless_pass_by_value)]
fn gamma_gaussian_rational_prec_round_helper(
    (x, prec_re, prec_im, rm_re, rm_im): (GaussianRational, u64, u64, RoundingMode, RoundingMode),
) {
    let (z, o_re, o_im) =
        ComplexFloat::gamma_gaussian_rational_prec_round_ref(&x, prec_re, prec_im, rm_re, rm_im);
    assert!(z.is_valid());
    let (z_alt, o_re_alt, o_im_alt) =
        ComplexFloat::gamma_gaussian_rational_prec_round(x.clone(), prec_re, prec_im, rm_re, rm_im);
    assert_eq!(
        ComparableComplexFloatRef(&z_alt),
        ComparableComplexFloatRef(&z)
    );
    assert_eq!(o_re_alt, o_re);
    assert_eq!(o_im_alt, o_im);
    if !z.real.is_nan() {
        // - f(conj(x)) = conj(f(x))
        let (z_alt, o_re_alt, o_im_alt) = ComplexFloat::gamma_gaussian_rational_prec_round(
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
        let (y, o) = Float::gamma_rational_prec_round(x.real(), prec_re, rm_re);
        if y.is_finite() {
            assert_eq!(z.real, y);
            assert_eq!(o_re, o);
            assert_eq!(z.imaginary, 0u32);
            assert!(z.imaginary.is_sign_positive());
        }
        assert_eq!(o_im, Equal);
    }
    if !z.real.is_nan()
        && let Ok(y) = ComplexFloat::try_from(&x)
    {
        // - agrees with the function of a `ComplexFloat`, if x can be converted to one
        let (z_alt, o_re_alt, o_im_alt) = y.gamma_prec_round(prec_re, prec_im, rm_re, rm_im);
        assert_eq!(z_alt, z);
        assert_eq!(o_re_alt, o_re);
        assert_eq!(o_im_alt, o_im);
    }
}

#[test]
fn gamma_gaussian_rational_prec_round_properties() {
    gaussian_rational_gamma_part_precs_and_rms_gen()
        .test_properties(gamma_gaussian_rational_prec_round_helper);
}

#[allow(clippy::needless_pass_by_value)]
fn gamma_gaussian_rational_prec_helper((x, prec_re, prec_im): (GaussianRational, u64, u64)) {
    let (z, o_re, o_im) = ComplexFloat::gamma_gaussian_rational_prec_ref(&x, prec_re, prec_im);
    assert!(z.is_valid());
    let (z_alt, o_re_alt, o_im_alt) =
        ComplexFloat::gamma_gaussian_rational_prec(x.clone(), prec_re, prec_im);
    assert_eq!(
        ComparableComplexFloatRef(&z_alt),
        ComparableComplexFloatRef(&z)
    );
    assert_eq!(o_re_alt, o_re);
    assert_eq!(o_im_alt, o_im);
    let (z_alt, o_re_alt, o_im_alt) = ComplexFloat::gamma_gaussian_rational_prec_round_ref(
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
fn gamma_gaussian_rational_prec_properties() {
    gaussian_rational_part_precs_gen().test_properties(gamma_gaussian_rational_prec_helper);
}
