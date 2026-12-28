// Copyright © 2026 Mikhail Hogrefe
//
// This file is part of Malachite.
//
// Malachite is free software: you can redistribute it and/or modify it under the terms of the GNU
// Lesser General Public License (LGPL) as published by the Free Software Foundation; either version
// 3 of the License, or (at your option) any later version. See <https://www.gnu.org/licenses/>.

use core::str::FromStr;
use malachite_base::num::arithmetic::traits::{Conjugate, Reciprocal};
use malachite_base::num::conversion::traits::IsReal;
use malachite_base::rounding_modes::RoundingMode::{self, *};
use malachite_float::ComplexBigExponentFloat;
use malachite_float::complex_big_exponent_float::ComparableComplexBigExponentFloatRef;
use malachite_float::test_util::generators::{
    gaussian_rational_acoth_part_precs_and_rms_gen, gaussian_rational_part_precs_gen,
};
use malachite_q::gaussian_rational::GaussianRational;
use std::cmp::Ordering::{self, *};

#[test]
fn test_acoth_gaussian_rational_prec_round() {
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
            ComplexBigExponentFloat::acoth_gaussian_rational_prec_round(
                x.clone(),
                prec_re,
                prec_im,
                rm_re,
                rm_im,
            ),
            ComplexBigExponentFloat::acoth_gaussian_rational_prec_round_ref(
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
        "0.031+0.50i",
        Less,
        Greater,
    );
    test(
        "1/3-19i/7",
        1,
        1,
        Ceiling,
        Floor,
        "0.062+0.25i",
        Greater,
        Less,
    );
    test("1/3-19i/7", 1, 1, Down, Up, "0.031+0.50i", Less, Greater);
    test("1/3-19i/7", 1, 1, Up, Down, "0.062+0.25i", Greater, Less);
    test(
        "1/3-19i/7",
        1,
        1,
        Nearest,
        Nearest,
        "0.031+0.25i",
        Less,
        Less,
    );
    test(
        "1/3-19i/7",
        1,
        100,
        Floor,
        Ceiling,
        "0.031+0.34872596356695276535897851019894i",
        Less,
        Greater,
    );
    test(
        "1/3-19i/7",
        1,
        100,
        Ceiling,
        Floor,
        "0.062+0.3487259635669527653589785101985i",
        Greater,
        Less,
    );
    test(
        "1/3-19i/7",
        1,
        100,
        Down,
        Up,
        "0.031+0.34872596356695276535897851019894i",
        Less,
        Greater,
    );
    test(
        "1/3-19i/7",
        1,
        100,
        Up,
        Down,
        "0.062+0.3487259635669527653589785101985i",
        Greater,
        Less,
    );
    test(
        "1/3-19i/7",
        1,
        100,
        Nearest,
        Nearest,
        "0.031+0.34872596356695276535897851019894i",
        Less,
        Greater,
    );
    test(
        "1/3-19i/7",
        100,
        1,
        Floor,
        Ceiling,
        "0.039396652856402299986674052354979+0.50i",
        Less,
        Greater,
    );
    test(
        "1/3-19i/7",
        100,
        1,
        Ceiling,
        Floor,
        "0.03939665285640229998667405235503+0.25i",
        Greater,
        Less,
    );
    test(
        "1/3-19i/7",
        100,
        1,
        Down,
        Up,
        "0.039396652856402299986674052354979+0.50i",
        Less,
        Greater,
    );
    test(
        "1/3-19i/7",
        100,
        1,
        Up,
        Down,
        "0.03939665285640229998667405235503+0.25i",
        Greater,
        Less,
    );
    test(
        "1/3-19i/7",
        100,
        1,
        Nearest,
        Nearest,
        "0.03939665285640229998667405235503+0.25i",
        Greater,
        Less,
    );
    test(
        "1/3-19i/7",
        20,
        53,
        Floor,
        Ceiling,
        "0.03939664+0.34872596356695279i",
        Less,
        Greater,
    );
    test(
        "1/3-19i/7",
        20,
        53,
        Ceiling,
        Floor,
        "0.039396703+0.34872596356695273i",
        Greater,
        Less,
    );
    test(
        "1/3-19i/7",
        20,
        53,
        Down,
        Up,
        "0.03939664+0.34872596356695279i",
        Less,
        Greater,
    );
    test(
        "1/3-19i/7",
        20,
        53,
        Up,
        Down,
        "0.039396703+0.34872596356695273i",
        Greater,
        Less,
    );
    test(
        "1/3-19i/7",
        20,
        53,
        Nearest,
        Nearest,
        "0.03939664+0.34872596356695279i",
        Less,
        Greater,
    );
    test("1/3", 10, 5, Nearest, Floor, "0.3467-1.62i", Greater, Less);
    test("-1/3", 10, 5, Nearest, Floor, "-0.3467-1.62i", Less, Less);
    test("4/3", 10, 5, Nearest, Floor, "0.9727", Less, Equal);
    test("-4/3", 10, 5, Nearest, Floor, "-0.9727", Greater, Equal);
    test("i/3", 10, 5, Nearest, Floor, "-1.2i", Equal, Less);
    test("4i/3", 10, 5, Nearest, Floor, "-0.656i", Equal, Less);
    test("-4i/3", 10, 5, Nearest, Floor, "0.62i", Equal, Less);
    test(
        "3/5+4i/5",
        10,
        5,
        Nearest,
        Floor,
        "0.3467-0.812i",
        Greater,
        Less,
    );
    test(
        "1/3+i",
        10,
        5,
        Nearest,
        Floor,
        "0.1636-0.781i",
        Greater,
        Less,
    );
    test("1+i/3", 10, 5, Nearest, Floor, "0.9023-0.719i", Less, Less);
    test("0", 10, 5, Nearest, Floor, "-1.62i", Equal, Less);
    test("1", 10, 5, Nearest, Floor, "Infinity", Equal, Equal);
    test("-1", 10, 5, Nearest, Floor, "-Infinity", Equal, Equal);
    test(
        "-1+i",
        10,
        5,
        Nearest,
        Floor,
        "-0.4023-0.562i",
        Greater,
        Less,
    );
    test("3", 10, 5, Nearest, Floor, "0.3467", Greater, Equal);
    test("-3", 10, 5, Nearest, Floor, "-0.3467", Less, Equal);
    test("-8", 10, 5, Nearest, Floor, "-0.12573", Less, Equal);
    test("8/27", 10, 5, Nearest, Floor, "0.3057-1.62i", Greater, Less);
    test("-8/27", 10, 5, Nearest, Floor, "-0.3057-1.62i", Less, Less);
    test("i", 10, 5, Nearest, Floor, "-0.812i", Equal, Less);
    test("-8i", 10, 5, Nearest, Floor, "0.121i", Equal, Less);
    test(
        "1/2+i/3",
        10,
        5,
        Nearest,
        Floor,
        "0.46924-1.19i",
        Less,
        Less,
    );
    test(
        "-7/5-i/9",
        10,
        5,
        Nearest,
        Floor,
        "-0.87793+0.11i",
        Less,
        Less,
    );
    test(
        "-2+2i",
        10,
        5,
        Nearest,
        Floor,
        "-0.2388-0.266i",
        Greater,
        Less,
    );
    test(
        "3/4-i",
        10,
        5,
        Nearest,
        Floor,
        "0.33545+0.62i",
        Greater,
        Less,
    );
    test(
        "1/1000003+i/7",
        10,
        5,
        Nearest,
        Floor,
        "9.798e-7-1.44i",
        Less,
        Less,
    );
    test("1", 20, 20, Exact, Exact, "Infinity", Equal, Equal);
    test("-1", 20, 20, Exact, Exact, "-Infinity", Equal, Equal);
}

#[test]
fn test_acoth_gaussian_rational_prec() {
    let test =
        |s, prec_re: u64, prec_im: u64, out: &str, o_re_out: Ordering, o_im_out: Ordering| {
            let x = GaussianRational::from_str(s).unwrap();
            for (z, o_re, o_im) in [
                ComplexBigExponentFloat::acoth_gaussian_rational_prec(x.clone(), prec_re, prec_im),
                ComplexBigExponentFloat::acoth_gaussian_rational_prec_ref(&x, prec_re, prec_im),
            ] {
                assert!(z.is_valid());
                assert_eq!(z.to_string(), out);
                assert_eq!(o_re, o_re_out);
                assert_eq!(o_im, o_im_out);
            }
        };
    test("1/3-19i/7", 1, 1, "0.031+0.25i", Less, Less);
    test(
        "1/3-19i/7",
        1,
        100,
        "0.031+0.34872596356695276535897851019894i",
        Less,
        Greater,
    );
    test(
        "1/3-19i/7",
        100,
        1,
        "0.03939665285640229998667405235503+0.25i",
        Greater,
        Less,
    );
    test(
        "1/3-19i/7",
        20,
        53,
        "0.03939664+0.34872596356695279i",
        Less,
        Greater,
    );
    test("1/3", 10, 5, "0.3467-1.56i", Greater, Greater);
    test("-1/3", 10, 5, "-0.3467-1.56i", Less, Greater);
    test("4/3", 10, 5, "0.9727", Less, Equal);
    test("-4/3", 10, 5, "-0.9727", Greater, Equal);
    test("i/3", 10, 5, "-1.2i", Equal, Less);
    test("4i/3", 10, 5, "-0.656i", Equal, Less);
    test("-4i/3", 10, 5, "0.656i", Equal, Greater);
    test("3/5+4i/5", 10, 5, "0.3467-0.781i", Greater, Greater);
    test("1/3+i", 10, 5, "0.1636-0.75i", Greater, Greater);
    test("1+i/3", 10, 5, "0.9023-0.688i", Less, Greater);
    test("0", 10, 5, "-1.56i", Equal, Greater);
    test("1", 10, 5, "Infinity", Equal, Equal);
    test("-1", 10, 5, "-Infinity", Equal, Equal);
    test("-1+i", 10, 5, "-0.4023-0.562i", Greater, Less);
    test("3", 10, 5, "0.3467", Greater, Equal);
    test("-3", 10, 5, "-0.3467", Less, Equal);
    test("-8", 10, 5, "-0.12573", Less, Equal);
    test("8/27", 10, 5, "0.3057-1.56i", Greater, Greater);
    test("-8/27", 10, 5, "-0.3057-1.56i", Less, Greater);
    test("i", 10, 5, "-0.781i", Equal, Greater);
    test("-8i", 10, 5, "0.12i", Equal, Greater);
    test("1/2+i/3", 10, 5, "0.46924-1.19i", Less, Less);
    test("-7/5-i/9", 10, 5, "-0.87793+0.113i", Less, Greater);
    test("-2+2i", 10, 5, "-0.2388-0.266i", Greater, Less);
    test("3/4-i", 10, 5, "0.33545+0.656i", Greater, Greater);
    test("1/1000003+i/7", 10, 5, "9.798e-7-1.44i", Less, Less);
}

#[test]
#[should_panic]
fn acoth_gaussian_rational_prec_round_fail_1() {
    let x = GaussianRational::from_str("1/3-19i/7").unwrap();
    ComplexBigExponentFloat::acoth_gaussian_rational_prec_round(x, 0, 10, Floor, Floor);
}

#[test]
#[should_panic]
fn acoth_gaussian_rational_prec_round_ref_fail_1() {
    let x = GaussianRational::from_str("1/3-19i/7").unwrap();
    ComplexBigExponentFloat::acoth_gaussian_rational_prec_round_ref(&x, 0, 10, Floor, Floor);
}

#[test]
#[should_panic]
fn acoth_gaussian_rational_prec_round_fail_2() {
    let x = GaussianRational::from_str("1/3-19i/7").unwrap();
    ComplexBigExponentFloat::acoth_gaussian_rational_prec_round(x, 10, 0, Floor, Floor);
}

#[test]
#[should_panic]
fn acoth_gaussian_rational_prec_round_ref_fail_2() {
    let x = GaussianRational::from_str("1/3-19i/7").unwrap();
    ComplexBigExponentFloat::acoth_gaussian_rational_prec_round_ref(&x, 10, 0, Floor, Floor);
}

#[test]
#[should_panic]
fn acoth_gaussian_rational_prec_round_fail_3() {
    let x = GaussianRational::from_str("1/3-19i/7").unwrap();
    ComplexBigExponentFloat::acoth_gaussian_rational_prec_round(x, 5, 5, Exact, Floor);
}

#[test]
#[should_panic]
fn acoth_gaussian_rational_prec_round_ref_fail_3() {
    let x = GaussianRational::from_str("1/3-19i/7").unwrap();
    ComplexBigExponentFloat::acoth_gaussian_rational_prec_round_ref(&x, 5, 5, Exact, Floor);
}

#[test]
#[should_panic]
fn acoth_gaussian_rational_prec_round_fail_4() {
    let x = GaussianRational::from_str("1/3-19i/7").unwrap();
    ComplexBigExponentFloat::acoth_gaussian_rational_prec_round(x, 5, 5, Floor, Exact);
}

#[test]
#[should_panic]
fn acoth_gaussian_rational_prec_round_ref_fail_4() {
    let x = GaussianRational::from_str("1/3-19i/7").unwrap();
    ComplexBigExponentFloat::acoth_gaussian_rational_prec_round_ref(&x, 5, 5, Floor, Exact);
}

#[test]
#[should_panic]
fn acoth_gaussian_rational_prec_fail_1() {
    let x = GaussianRational::from_str("1/3-19i/7").unwrap();
    ComplexBigExponentFloat::acoth_gaussian_rational_prec(x, 0, 10);
}

#[test]
#[should_panic]
fn acoth_gaussian_rational_prec_ref_fail_1() {
    let x = GaussianRational::from_str("1/3-19i/7").unwrap();
    ComplexBigExponentFloat::acoth_gaussian_rational_prec_ref(&x, 0, 10);
}

#[test]
#[should_panic]
fn acoth_gaussian_rational_prec_fail_2() {
    let x = GaussianRational::from_str("1/3-19i/7").unwrap();
    ComplexBigExponentFloat::acoth_gaussian_rational_prec(x, 10, 0);
}

#[test]
#[should_panic]
fn acoth_gaussian_rational_prec_ref_fail_2() {
    let x = GaussianRational::from_str("1/3-19i/7").unwrap();
    ComplexBigExponentFloat::acoth_gaussian_rational_prec_ref(&x, 10, 0);
}

#[allow(clippy::needless_pass_by_value)]
fn acoth_gaussian_rational_prec_round_helper(
    (x, prec_re, prec_im, rm_re, rm_im): (GaussianRational, u64, u64, RoundingMode, RoundingMode),
) {
    let (z, o_re, o_im) = ComplexBigExponentFloat::acoth_gaussian_rational_prec_round_ref(
        &x, prec_re, prec_im, rm_re, rm_im,
    );
    assert!(z.is_valid());
    let (z_alt, o_re_alt, o_im_alt) = ComplexBigExponentFloat::acoth_gaussian_rational_prec_round(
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
    if !x.is_real() {
        // - f(conj(x)) = conj(f(x))
        let (z_alt, o_re_alt, o_im_alt) =
            ComplexBigExponentFloat::acoth_gaussian_rational_prec_round(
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
    if !x.is_real() {
        // - f(-x) = -f(x)
        let (z_alt, o_re_alt, o_im_alt) =
            ComplexBigExponentFloat::acoth_gaussian_rational_prec_round(
                -&x, prec_re, prec_im, -rm_re, -rm_im,
            );
        assert_eq!(z_alt, -&z);
        assert_eq!(o_re_alt, o_re.reverse());
        assert_eq!(o_im_alt, o_im.reverse());
    }
    if !x.is_real() {
        // - f(x) = iacot(ix)
        let ix = GaussianRational::from_real_and_imaginary(-x.imaginary(), x.real());
        let (y, o_im_alt, o_re_alt) =
            ComplexBigExponentFloat::acot_gaussian_rational_prec_round_ref(
                &ix, prec_im, prec_re, rm_im, -rm_re,
            );
        let z_alt = ComplexBigExponentFloat {
            real: -y.imaginary,
            imaginary: y.real,
        };
        assert_eq!(z_alt, z);
        assert_eq!(o_re_alt.reverse(), o_re);
        assert_eq!(o_im_alt, o_im);
    }
    if !x.is_real() && x.real() != 0u32 {
        // - agrees with the inverse hyperbolic tangent of the reciprocal
        let (z_alt, o_re_alt, o_im_alt) =
            ComplexBigExponentFloat::atanh_gaussian_rational_prec_round(
                (&x).reciprocal(),
                prec_re,
                prec_im,
                rm_re,
                rm_im,
            );
        assert_eq!(z_alt, z);
        assert_eq!(o_re_alt, o_re);
        assert_eq!(o_im_alt, o_im);
    }
    if let Ok(y) = ComplexBigExponentFloat::try_from(&x) {
        // - agrees with the function of a `ComplexBigExponentFloat`, if x can be converted to one
        let (z_alt, o_re_alt, o_im_alt) = y.acoth_prec_round(prec_re, prec_im, rm_re, rm_im);
        assert_eq!(z_alt, z);
        assert_eq!(o_re_alt, o_re);
        assert_eq!(o_im_alt, o_im);
    }
}

#[test]
fn acoth_gaussian_rational_prec_round_properties() {
    gaussian_rational_acoth_part_precs_and_rms_gen()
        .test_properties(acoth_gaussian_rational_prec_round_helper);
}

#[allow(clippy::needless_pass_by_value)]
fn acoth_gaussian_rational_prec_helper((x, prec_re, prec_im): (GaussianRational, u64, u64)) {
    let (z, o_re, o_im) =
        ComplexBigExponentFloat::acoth_gaussian_rational_prec_ref(&x, prec_re, prec_im);
    assert!(z.is_valid());
    let (z_alt, o_re_alt, o_im_alt) =
        ComplexBigExponentFloat::acoth_gaussian_rational_prec(x.clone(), prec_re, prec_im);
    assert_eq!(
        ComparableComplexBigExponentFloatRef(&z_alt),
        ComparableComplexBigExponentFloatRef(&z)
    );
    assert_eq!(o_re_alt, o_re);
    assert_eq!(o_im_alt, o_im);
    let (z_alt, o_re_alt, o_im_alt) =
        ComplexBigExponentFloat::acoth_gaussian_rational_prec_round_ref(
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
fn acoth_gaussian_rational_prec_properties() {
    gaussian_rational_part_precs_gen().test_properties(acoth_gaussian_rational_prec_helper);
}
