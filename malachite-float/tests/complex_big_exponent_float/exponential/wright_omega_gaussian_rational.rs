// Copyright © 2026 Mikhail Hogrefe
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
use malachite_float::complex_big_exponent_float::ComparableComplexBigExponentFloatRef;
use malachite_float::test_util::generators::{
    gaussian_rational_part_precs_gen, gaussian_rational_wright_omega_part_precs_and_rms_gen,
};
use malachite_float::{BigExponentFloat, ComplexBigExponentFloat};
use malachite_q::gaussian_rational::GaussianRational;
use std::cmp::Ordering::{self, *};

#[test]
fn test_wright_omega_gaussian_rational_prec_round() {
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
            ComplexBigExponentFloat::wright_omega_gaussian_rational_prec_round(
                x.clone(),
                prec_re,
                prec_im,
                rm_re,
                rm_im,
            ),
            ComplexBigExponentFloat::wright_omega_gaussian_rational_prec_round_ref(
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
        "0.062-1.0i",
        Less,
        Greater,
    );
    test(
        "1/3-19i/7",
        1,
        1,
        Ceiling,
        Floor,
        "0.12-2.0i",
        Greater,
        Less,
    );
    test("1/3-19i/7", 1, 1, Down, Up, "0.062-2.0i", Less, Less);
    test("1/3-19i/7", 1, 1, Up, Down, "0.12-1.0i", Greater, Greater);
    test(
        "1/3-19i/7",
        1,
        1,
        Nearest,
        Nearest,
        "0.12-1.0i",
        Greater,
        Greater,
    );
    test(
        "1/3-19i/7",
        1,
        100,
        Floor,
        Ceiling,
        "0.062-1.2371135330425414180943870187987i",
        Less,
        Greater,
    );
    test(
        "1/3-19i/7",
        1,
        100,
        Ceiling,
        Floor,
        "0.12-1.237113533042541418094387018800i",
        Greater,
        Less,
    );
    test(
        "1/3-19i/7",
        1,
        100,
        Down,
        Up,
        "0.062-1.237113533042541418094387018800i",
        Less,
        Less,
    );
    test(
        "1/3-19i/7",
        1,
        100,
        Up,
        Down,
        "0.12-1.2371135330425414180943870187987i",
        Greater,
        Greater,
    );
    test(
        "1/3-19i/7",
        1,
        100,
        Nearest,
        Nearest,
        "0.12-1.237113533042541418094387018800i",
        Greater,
        Less,
    );
    test(
        "1/3-19i/7",
        100,
        1,
        Floor,
        Ceiling,
        "0.11616330505300647705343270943228-1.0i",
        Less,
        Greater,
    );
    test(
        "1/3-19i/7",
        100,
        1,
        Ceiling,
        Floor,
        "0.1161633050530064770534327094324-2.0i",
        Greater,
        Less,
    );
    test(
        "1/3-19i/7",
        100,
        1,
        Down,
        Up,
        "0.11616330505300647705343270943228-2.0i",
        Less,
        Less,
    );
    test(
        "1/3-19i/7",
        100,
        1,
        Up,
        Down,
        "0.1161633050530064770534327094324-1.0i",
        Greater,
        Greater,
    );
    test(
        "1/3-19i/7",
        100,
        1,
        Nearest,
        Nearest,
        "0.1161633050530064770534327094324-1.0i",
        Greater,
        Greater,
    );
    test(
        "1/3-19i/7",
        20,
        53,
        Floor,
        Ceiling,
        "0.116163-1.2371135330425413i",
        Less,
        Greater,
    );
    test(
        "1/3-19i/7",
        20,
        53,
        Ceiling,
        Floor,
        "0.11616337-1.2371135330425416i",
        Greater,
        Less,
    );
    test(
        "1/3-19i/7",
        20,
        53,
        Down,
        Up,
        "0.116163-1.2371135330425416i",
        Less,
        Less,
    );
    test(
        "1/3-19i/7",
        20,
        53,
        Up,
        Down,
        "0.11616337-1.2371135330425413i",
        Greater,
        Greater,
    );
    test(
        "1/3-19i/7",
        20,
        53,
        Nearest,
        Nearest,
        "0.116163-1.2371135330425413i",
        Less,
        Greater,
    );
    test("1/3", 10, 5, Nearest, Floor, "0.69629", Greater, Equal);
    test("1", 10, 5, Nearest, Floor, "1.0", Equal, Equal);
    test(
        "1+i/3",
        10,
        5,
        Nearest,
        Floor,
        "0.99316+0.164i",
        Greater,
        Less,
    );
    test(
        "-1/3+i",
        10,
        5,
        Nearest,
        Floor,
        "0.3789+0.297i",
        Greater,
        Less,
    );
    test(
        "-1+22i/7",
        10,
        5,
        Nearest,
        Floor,
        "-1.035+0.0352i",
        Greater,
        Less,
    );
    test(
        "-1-355i/113",
        10,
        5,
        Nearest,
        Floor,
        "-1.0-0.000519i",
        Greater,
        Less,
    );
    test(
        "-1-22i/7",
        10,
        5,
        Nearest,
        Floor,
        "-1.035-0.0371i",
        Greater,
        Less,
    );
    test(
        "100/3+i/7",
        10,
        5,
        Nearest,
        Floor,
        "29.94+0.133i",
        Greater,
        Less,
    );
    test(
        "-50/3+i/7",
        10,
        5,
        Nearest,
        Floor,
        "5.716e-8+7.92e-9i",
        Less,
        Less,
    );
    test(
        "-2000/3-i/7",
        10,
        5,
        Nearest,
        Floor,
        "2.9211e-290-4.21e-291i",
        Less,
        Less,
    );
    test(
        "1/7+1000i/3",
        10,
        5,
        Nearest,
        Floor,
        "-5.6641+3.2e2i",
        Less,
        Less,
    );
    test("-7+10i", 10, 5, Nearest, Floor, "-9.50+7.50i", Less, Less);
    test(
        "1000000000000000000000000000000000000000000/3+i/7",
        10,
        5,
        Nearest,
        Floor,
        "3.335e41+0.141i",
        Greater,
        Less,
    );
    test(
        "1/3+1000000000000000000000000000000000000000000i/7",
        10,
        5,
        Nearest,
        Floor,
        "-94.375+1.42e41i",
        Greater,
        Less,
    );
    test(
        "-10000000000/3",
        10,
        5,
        Nearest,
        Floor,
        "9.757e-1447648274",
        Greater,
        Equal,
    );
    test(
        "-10000000000/3+2i/7",
        10,
        5,
        Nearest,
        Floor,
        "9.3594e-1447648274+2.71e-1447648274i",
        Greater,
        Less,
    );
    test(
        "-10000000000-11i/7",
        10,
        5,
        Nearest,
        Floor,
        "-5.869e-4342944823-9.67e-4342944820i",
        Less,
        Less,
    );
    test(
        "-10000000000/3+22i/7",
        10,
        5,
        Nearest,
        Floor,
        "-3.3345e9+0.0012i",
        Less,
        Less,
    );
    test("0", 10, 5, Nearest, Floor, "0.56738", Greater, Equal);
    test("1", 10, 5, Nearest, Floor, "1.0", Equal, Equal);
    test("-1", 10, 5, Nearest, Floor, "0.2783", Less, Equal);
    test(
        "-1+i",
        10,
        5,
        Nearest,
        Floor,
        "0.21021+0.211i",
        Greater,
        Less,
    );
    test("3", 10, 5, Nearest, Floor, "2.2070", Less, Equal);
    test("-3", 10, 5, Nearest, Floor, "0.04749", Greater, Equal);
    test("-8", 10, 5, Nearest, Floor, "0.00033522", Less, Equal);
    test("8/27", 10, 5, Nearest, Floor, "0.68066", Less, Equal);
    test("-8/27", 10, 5, Nearest, Floor, "0.46631", Less, Equal);
    test("i", 10, 5, Nearest, Floor, "0.49170+0.359i", Less, Less);
    test("-8i", 10, 5, Nearest, Floor, "-1.8574-6.25i", Greater, Less);
    test(
        "1/2+i/3",
        10,
        5,
        Nearest,
        Floor,
        "0.75879+0.141i",
        Greater,
        Less,
    );
    test(
        "-7/5-i/9",
        10,
        5,
        Nearest,
        Floor,
        "0.20093-0.020i",
        Greater,
        Less,
    );
    test(
        "-2+2i",
        10,
        5,
        Nearest,
        Floor,
        "-0.04089+0.133i",
        Less,
        Less,
    );
    test(
        "3/4-i",
        10,
        5,
        Nearest,
        Floor,
        "0.812-0.484i",
        Greater,
        Less,
    );
    test(
        "1/1000003+i/7",
        10,
        5,
        Nearest,
        Floor,
        "0.56543+0.0508i",
        Less,
        Less,
    );
    test("1", 20, 20, Exact, Exact, "1.0", Equal, Equal);
}

#[test]
fn test_wright_omega_gaussian_rational_prec() {
    let test =
        |s, prec_re: u64, prec_im: u64, out: &str, o_re_out: Ordering, o_im_out: Ordering| {
            let x = GaussianRational::from_str(s).unwrap();
            for (z, o_re, o_im) in [
                ComplexBigExponentFloat::wright_omega_gaussian_rational_prec(
                    x.clone(),
                    prec_re,
                    prec_im,
                ),
                ComplexBigExponentFloat::wright_omega_gaussian_rational_prec_ref(
                    &x, prec_re, prec_im,
                ),
            ] {
                assert!(z.is_valid());
                assert_eq!(z.to_string(), out);
                assert_eq!(o_re, o_re_out);
                assert_eq!(o_im, o_im_out);
            }
        };
    test("1/3-19i/7", 1, 1, "0.12-1.0i", Greater, Greater);
    test(
        "1/3-19i/7",
        1,
        100,
        "0.12-1.237113533042541418094387018800i",
        Greater,
        Less,
    );
    test(
        "1/3-19i/7",
        100,
        1,
        "0.1161633050530064770534327094324-1.0i",
        Greater,
        Greater,
    );
    test(
        "1/3-19i/7",
        20,
        53,
        "0.116163-1.2371135330425413i",
        Less,
        Greater,
    );
    test("1/3", 10, 5, "0.69629", Greater, Equal);
    test("1", 10, 5, "1.0", Equal, Equal);
    test("1+i/3", 10, 5, "0.99316+0.164i", Greater, Less);
    test("-1/3+i", 10, 5, "0.3789+0.31i", Greater, Greater);
    test("-1+22i/7", 10, 5, "-1.035+0.0371i", Greater, Greater);
    test("-1-355i/113", 10, 5, "-1.0-0.000519i", Greater, Less);
    test("-1-22i/7", 10, 5, "-1.035-0.0371i", Greater, Less);
    test("100/3+i/7", 10, 5, "29.94+0.141i", Greater, Greater);
    test("-50/3+i/7", 10, 5, "5.716e-8+8.38e-9i", Less, Greater);
    test("-2000/3-i/7", 10, 5, "2.9211e-290-4.21e-291i", Less, Less);
    test("1/7+1000i/3", 10, 5, "-5.6641+336.0i", Less, Greater);
    test("-7+10i", 10, 5, "-9.50+7.50i", Less, Less);
    test(
        "1000000000000000000000000000000000000000000/3+i/7",
        10,
        5,
        "3.335e41+0.141i",
        Greater,
        Less,
    );
    test(
        "1/3+1000000000000000000000000000000000000000000i/7",
        10,
        5,
        "-94.375+1.42e41i",
        Greater,
        Less,
    );
    test("-10000000000/3", 10, 5, "9.757e-1447648274", Greater, Equal);
    test(
        "-10000000000/3+2i/7",
        10,
        5,
        "9.3594e-1447648274+2.71e-1447648274i",
        Greater,
        Less,
    );
    test(
        "-10000000000-11i/7",
        10,
        5,
        "-5.869e-4342944823-9.13e-4342944820i",
        Less,
        Greater,
    );
    test(
        "-10000000000/3+22i/7",
        10,
        5,
        "-3.3345e9+0.00128i",
        Less,
        Greater,
    );
    test("0", 10, 5, "0.56738", Greater, Equal);
    test("1", 10, 5, "1.0", Equal, Equal);
    test("-1", 10, 5, "0.2783", Less, Equal);
    test("-1+i", 10, 5, "0.21021+0.211i", Greater, Less);
    test("3", 10, 5, "2.2070", Less, Equal);
    test("-3", 10, 5, "0.04749", Greater, Equal);
    test("-8", 10, 5, "0.00033522", Less, Equal);
    test("8/27", 10, 5, "0.68066", Less, Equal);
    test("-8/27", 10, 5, "0.46631", Less, Equal);
    test("i", 10, 5, "0.49170+0.359i", Less, Less);
    test("-8i", 10, 5, "-1.8574-6.25i", Greater, Less);
    test("1/2+i/3", 10, 5, "0.75879+0.148i", Greater, Greater);
    test("-7/5-i/9", 10, 5, "0.20093-0.0186i", Greater, Greater);
    test("-2+2i", 10, 5, "-0.04089+0.133i", Less, Less);
    test("3/4-i", 10, 5, "0.812-0.469i", Greater, Greater);
    test("1/1000003+i/7", 10, 5, "0.56543+0.0508i", Less, Less);
}

#[test]
#[should_panic]
fn wright_omega_gaussian_rational_prec_round_fail_1() {
    let x = GaussianRational::from_str("1/3-19i/7").unwrap();
    ComplexBigExponentFloat::wright_omega_gaussian_rational_prec_round(x, 0, 10, Floor, Floor);
}

#[test]
#[should_panic]
fn wright_omega_gaussian_rational_prec_round_ref_fail_1() {
    let x = GaussianRational::from_str("1/3-19i/7").unwrap();
    ComplexBigExponentFloat::wright_omega_gaussian_rational_prec_round_ref(&x, 0, 10, Floor, Floor);
}

#[test]
#[should_panic]
fn wright_omega_gaussian_rational_prec_round_fail_2() {
    let x = GaussianRational::from_str("1/3-19i/7").unwrap();
    ComplexBigExponentFloat::wright_omega_gaussian_rational_prec_round(x, 10, 0, Floor, Floor);
}

#[test]
#[should_panic]
fn wright_omega_gaussian_rational_prec_round_ref_fail_2() {
    let x = GaussianRational::from_str("1/3-19i/7").unwrap();
    ComplexBigExponentFloat::wright_omega_gaussian_rational_prec_round_ref(&x, 10, 0, Floor, Floor);
}

#[test]
#[should_panic]
fn wright_omega_gaussian_rational_prec_round_fail_3() {
    let x = GaussianRational::from_str("1/3-19i/7").unwrap();
    ComplexBigExponentFloat::wright_omega_gaussian_rational_prec_round(x, 5, 5, Exact, Floor);
}

#[test]
#[should_panic]
fn wright_omega_gaussian_rational_prec_round_ref_fail_3() {
    let x = GaussianRational::from_str("1/3-19i/7").unwrap();
    ComplexBigExponentFloat::wright_omega_gaussian_rational_prec_round_ref(&x, 5, 5, Exact, Floor);
}

#[test]
#[should_panic]
fn wright_omega_gaussian_rational_prec_round_fail_4() {
    let x = GaussianRational::from_str("1/3-19i/7").unwrap();
    ComplexBigExponentFloat::wright_omega_gaussian_rational_prec_round(x, 5, 5, Floor, Exact);
}

#[test]
#[should_panic]
fn wright_omega_gaussian_rational_prec_round_ref_fail_4() {
    let x = GaussianRational::from_str("1/3-19i/7").unwrap();
    ComplexBigExponentFloat::wright_omega_gaussian_rational_prec_round_ref(&x, 5, 5, Floor, Exact);
}

#[test]
#[should_panic]
fn wright_omega_gaussian_rational_prec_fail_1() {
    let x = GaussianRational::from_str("1/3-19i/7").unwrap();
    ComplexBigExponentFloat::wright_omega_gaussian_rational_prec(x, 0, 10);
}

#[test]
#[should_panic]
fn wright_omega_gaussian_rational_prec_ref_fail_1() {
    let x = GaussianRational::from_str("1/3-19i/7").unwrap();
    ComplexBigExponentFloat::wright_omega_gaussian_rational_prec_ref(&x, 0, 10);
}

#[test]
#[should_panic]
fn wright_omega_gaussian_rational_prec_fail_2() {
    let x = GaussianRational::from_str("1/3-19i/7").unwrap();
    ComplexBigExponentFloat::wright_omega_gaussian_rational_prec(x, 10, 0);
}

#[test]
#[should_panic]
fn wright_omega_gaussian_rational_prec_ref_fail_2() {
    let x = GaussianRational::from_str("1/3-19i/7").unwrap();
    ComplexBigExponentFloat::wright_omega_gaussian_rational_prec_ref(&x, 10, 0);
}

#[allow(clippy::needless_pass_by_value)]
fn wright_omega_gaussian_rational_prec_round_helper(
    (x, prec_re, prec_im, rm_re, rm_im): (GaussianRational, u64, u64, RoundingMode, RoundingMode),
) {
    let (z, o_re, o_im) = ComplexBigExponentFloat::wright_omega_gaussian_rational_prec_round_ref(
        &x, prec_re, prec_im, rm_re, rm_im,
    );
    assert!(z.is_valid());
    let (z_alt, o_re_alt, o_im_alt) =
        ComplexBigExponentFloat::wright_omega_gaussian_rational_prec_round(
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
            ComplexBigExponentFloat::wright_omega_gaussian_rational_prec_round(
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
        // - agrees with the real function
        let (y, o) = BigExponentFloat::wright_omega_rational_prec_round(x.real(), prec_re, rm_re);
        assert_eq!(z.real, y);
        assert_eq!(o_re, o);
        assert_eq!(z.imaginary, 0u32);
        assert_eq!(o_im, Equal);
    }
    if let Ok(y) = ComplexBigExponentFloat::try_from(&x) {
        // - agrees with the function of a `ComplexBigExponentFloat`, if x can be converted to one
        let (z_alt, o_re_alt, o_im_alt) = y.wright_omega_prec_round(prec_re, prec_im, rm_re, rm_im);
        assert_eq!(z_alt, z);
        assert_eq!(o_re_alt, o_re);
        assert_eq!(o_im_alt, o_im);
    }
}

#[test]
fn wright_omega_gaussian_rational_prec_round_properties() {
    gaussian_rational_wright_omega_part_precs_and_rms_gen()
        .test_properties(wright_omega_gaussian_rational_prec_round_helper);
}

#[allow(clippy::needless_pass_by_value)]
fn wright_omega_gaussian_rational_prec_helper((x, prec_re, prec_im): (GaussianRational, u64, u64)) {
    let (z, o_re, o_im) =
        ComplexBigExponentFloat::wright_omega_gaussian_rational_prec_ref(&x, prec_re, prec_im);
    assert!(z.is_valid());
    let (z_alt, o_re_alt, o_im_alt) =
        ComplexBigExponentFloat::wright_omega_gaussian_rational_prec(x.clone(), prec_re, prec_im);
    assert_eq!(
        ComparableComplexBigExponentFloatRef(&z_alt),
        ComparableComplexBigExponentFloatRef(&z)
    );
    assert_eq!(o_re_alt, o_re);
    assert_eq!(o_im_alt, o_im);
    let (z_alt, o_re_alt, o_im_alt) =
        ComplexBigExponentFloat::wright_omega_gaussian_rational_prec_round_ref(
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
fn wright_omega_gaussian_rational_prec_properties() {
    gaussian_rational_part_precs_gen().test_properties(wright_omega_gaussian_rational_prec_helper);
}
