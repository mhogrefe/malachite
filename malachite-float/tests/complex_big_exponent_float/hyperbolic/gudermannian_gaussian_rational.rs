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
    gaussian_rational_gudermannian_part_precs_and_rms_gen, gaussian_rational_part_precs_gen,
};
use malachite_float::{BigExponentFloat, ComplexBigExponentFloat};
use malachite_q::gaussian_rational::GaussianRational;
use std::cmp::Ordering::{self, *};

#[test]
fn test_gudermannian_gaussian_rational_prec_round() {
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
            ComplexBigExponentFloat::gudermannian_gaussian_rational_prec_round(
                x.clone(),
                prec_re,
                prec_im,
                rm_re,
                rm_im,
            ),
            ComplexBigExponentFloat::gudermannian_gaussian_rational_prec_round_ref(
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
        "2.0-0.25i",
        Less,
        Greater,
    );
    test(
        "1/3-19i/7",
        1,
        1,
        Ceiling,
        Floor,
        "4.0-0.50i",
        Greater,
        Less,
    );
    test("1/3-19i/7", 1, 1, Down, Up, "2.0-0.50i", Less, Less);
    test("1/3-19i/7", 1, 1, Up, Down, "4.0-0.25i", Greater, Greater);
    test("1/3-19i/7", 1, 1, Nearest, Nearest, "2.0-0.50i", Less, Less);
    test(
        "1/3-19i/7",
        1,
        100,
        Floor,
        Ceiling,
        "2.0-0.41465472653626764277499529423755i",
        Less,
        Greater,
    );
    test(
        "1/3-19i/7",
        1,
        100,
        Ceiling,
        Floor,
        "4.0-0.4146547265362676427749952942379i",
        Greater,
        Less,
    );
    test(
        "1/3-19i/7",
        1,
        100,
        Down,
        Up,
        "2.0-0.4146547265362676427749952942379i",
        Less,
        Less,
    );
    test(
        "1/3-19i/7",
        1,
        100,
        Up,
        Down,
        "4.0-0.41465472653626764277499529423755i",
        Greater,
        Greater,
    );
    test(
        "1/3-19i/7",
        1,
        100,
        Nearest,
        Nearest,
        "2.0-0.41465472653626764277499529423755i",
        Less,
        Greater,
    );
    test(
        "1/3-19i/7",
        100,
        1,
        Floor,
        Ceiling,
        "2.7845005412869558689238267992092-0.25i",
        Less,
        Greater,
    );
    test(
        "1/3-19i/7",
        100,
        1,
        Ceiling,
        Floor,
        "2.784500541286955868923826799212-0.50i",
        Greater,
        Less,
    );
    test(
        "1/3-19i/7",
        100,
        1,
        Down,
        Up,
        "2.7845005412869558689238267992092-0.50i",
        Less,
        Less,
    );
    test(
        "1/3-19i/7",
        100,
        1,
        Up,
        Down,
        "2.784500541286955868923826799212-0.25i",
        Greater,
        Greater,
    );
    test(
        "1/3-19i/7",
        100,
        1,
        Nearest,
        Nearest,
        "2.784500541286955868923826799212-0.50i",
        Greater,
        Less,
    );
    test(
        "1/3-19i/7",
        20,
        53,
        Floor,
        Ceiling,
        "2.784500-0.41465472653626761i",
        Less,
        Greater,
    );
    test(
        "1/3-19i/7",
        20,
        53,
        Ceiling,
        Floor,
        "2.7845039-0.41465472653626767i",
        Greater,
        Less,
    );
    test(
        "1/3-19i/7",
        20,
        53,
        Down,
        Up,
        "2.784500-0.41465472653626767i",
        Less,
        Less,
    );
    test(
        "1/3-19i/7",
        20,
        53,
        Up,
        Down,
        "2.7845039-0.41465472653626761i",
        Greater,
        Greater,
    );
    test(
        "1/3-19i/7",
        20,
        53,
        Nearest,
        Nearest,
        "2.784500-0.41465472653626767i",
        Less,
        Less,
    );
    test("1/3", 10, 5, Nearest, Floor, "0.3271", Less, Equal);
    test("i/3", 10, 5, Nearest, Floor, "0.328i", Equal, Less);
    test(
        "1/3+i/2",
        10,
        5,
        Nearest,
        Floor,
        "0.3691+0.484i",
        Less,
        Less,
    );
    test(
        "-1/3+5i/2",
        10,
        5,
        Nearest,
        Floor,
        "-2.742+0.62i",
        Less,
        Less,
    );
    test("13i/7", 10, 5, Nearest, Floor, "3.141+1.88i", Less, Less);
    test("13/7", 10, 5, Nearest, Floor, "1.262", Greater, Equal);
    test("9/4", 10, 5, Nearest, Floor, "1.3613", Greater, Equal);
    test("2", 10, 5, Nearest, Floor, "1.3027", Greater, Equal);
    test("2i", 10, 5, Nearest, Floor, "3.141+1.5i", Less, Less);
    test("-5i/3", 10, 5, Nearest, Floor, "3.141-3.12i", Less, Less);
    test("-7/3", 10, 5, Nearest, Floor, "-1.3770", Greater, Equal);
    test(
        "100/3+i/7",
        10,
        5,
        Nearest,
        Floor,
        "1.570+9.44e-16i",
        Less,
        Less,
    );
    test(
        "-100/3+i/7",
        10,
        5,
        Nearest,
        Floor,
        "-1.570+9.44e-16i",
        Greater,
        Less,
    );
    test(
        "1/7+100i/3",
        10,
        5,
        Nearest,
        Floor,
        "2.742+1.62i",
        Less,
        Less,
    );
    test(
        "1/3000000+i/7000000",
        10,
        5,
        Nearest,
        Floor,
        "3.334e-7+1.42e-7i",
        Greater,
        Less,
    );
    test(
        "1/1000000000000000000000000000000+i/4",
        10,
        5,
        Nearest,
        Floor,
        "1.032e-30+0.25i",
        Greater,
        Less,
    );
    test("0", 10, 5, Nearest, Floor, "0.0", Equal, Equal);
    test("1", 10, 5, Nearest, Floor, "0.86621", Greater, Equal);
    test("-1", 10, 5, Nearest, Floor, "-0.86621", Less, Equal);
    test("-1+i", 10, 5, Nearest, Floor, "-1.141+0.594i", Less, Less);
    test("3", 10, 5, Nearest, Floor, "1.4707", Less, Equal);
    test("-3", 10, 5, Nearest, Floor, "-1.4707", Greater, Equal);
    test("-8", 10, 5, Nearest, Floor, "-1.570", Less, Equal);
    test("8/27", 10, 5, Nearest, Floor, "0.2920", Less, Equal);
    test("-8/27", 10, 5, Nearest, Floor, "-0.2920", Greater, Equal);
    test("i", 10, 5, Nearest, Floor, "1.19i", Equal, Less);
    test("-8i", 10, 5, Nearest, Floor, "3.141-2.62i", Less, Less);
    test(
        "1/2+i/3",
        10,
        5,
        Nearest,
        Floor,
        "0.5039+0.297i",
        Less,
        Less,
    );
    test(
        "-7/5-i/9",
        10,
        5,
        Nearest,
        Floor,
        "-1.090-0.0527i",
        Less,
        Less,
    );
    test("-2+2i", 10, 5, Nearest, Floor, "-1.6855+0.242i", Less, Less);
    test("3/4-i", 10, 5, Nearest, Floor, "0.98926-0.781i", Less, Less);
    test(
        "1/1000003+i/7",
        10,
        5,
        Nearest,
        Floor,
        "1.010e-6+0.141i",
        Less,
        Less,
    );
    test("0", 20, 20, Exact, Exact, "0.0", Equal, Equal);
}

#[test]
fn test_gudermannian_gaussian_rational_prec() {
    let test =
        |s, prec_re: u64, prec_im: u64, out: &str, o_re_out: Ordering, o_im_out: Ordering| {
            let x = GaussianRational::from_str(s).unwrap();
            for (z, o_re, o_im) in [
                ComplexBigExponentFloat::gudermannian_gaussian_rational_prec(
                    x.clone(),
                    prec_re,
                    prec_im,
                ),
                ComplexBigExponentFloat::gudermannian_gaussian_rational_prec_ref(
                    &x, prec_re, prec_im,
                ),
            ] {
                assert!(z.is_valid());
                assert_eq!(z.to_string(), out);
                assert_eq!(o_re, o_re_out);
                assert_eq!(o_im, o_im_out);
            }
        };
    test("1/3-19i/7", 1, 1, "2.0-0.50i", Less, Less);
    test(
        "1/3-19i/7",
        1,
        100,
        "2.0-0.41465472653626764277499529423755i",
        Less,
        Greater,
    );
    test(
        "1/3-19i/7",
        100,
        1,
        "2.784500541286955868923826799212-0.50i",
        Greater,
        Less,
    );
    test(
        "1/3-19i/7",
        20,
        53,
        "2.784500-0.41465472653626767i",
        Less,
        Less,
    );
    test("1/3", 10, 5, "0.3271", Less, Equal);
    test("i/3", 10, 5, "0.344i", Equal, Greater);
    test("1/3+i/2", 10, 5, "0.3691+0.484i", Less, Less);
    test("-1/3+5i/2", 10, 5, "-2.742+0.656i", Less, Greater);
    test("13i/7", 10, 5, "3.141+1.94i", Less, Greater);
    test("13/7", 10, 5, "1.262", Greater, Equal);
    test("9/4", 10, 5, "1.3613", Greater, Equal);
    test("2", 10, 5, "1.3027", Greater, Equal);
    test("2i", 10, 5, "3.141+1.5i", Less, Less);
    test("-5i/3", 10, 5, "3.141-3.0i", Less, Greater);
    test("-7/3", 10, 5, "-1.3770", Greater, Equal);
    test("100/3+i/7", 10, 5, "1.570+9.44e-16i", Less, Less);
    test("-100/3+i/7", 10, 5, "-1.570+9.44e-16i", Greater, Less);
    test("1/7+100i/3", 10, 5, "2.742+1.69i", Less, Greater);
    test(
        "1/3000000+i/7000000",
        10,
        5,
        "3.334e-7+1.42e-7i",
        Greater,
        Less,
    );
    test(
        "1/1000000000000000000000000000000+i/4",
        10,
        5,
        "1.032e-30+0.25i",
        Greater,
        Less,
    );
    test("0", 10, 5, "0.0", Equal, Equal);
    test("1", 10, 5, "0.86621", Greater, Equal);
    test("-1", 10, 5, "-0.86621", Less, Equal);
    test("-1+i", 10, 5, "-1.141+0.62i", Less, Greater);
    test("3", 10, 5, "1.4707", Less, Equal);
    test("-3", 10, 5, "-1.4707", Greater, Equal);
    test("-8", 10, 5, "-1.570", Less, Equal);
    test("8/27", 10, 5, "0.2920", Less, Equal);
    test("-8/27", 10, 5, "-0.2920", Greater, Equal);
    test("i", 10, 5, "1.2i", Equal, Greater);
    test("-8i", 10, 5, "3.141-2.62i", Less, Less);
    test("1/2+i/3", 10, 5, "0.5039+0.297i", Less, Less);
    test("-7/5-i/9", 10, 5, "-1.090-0.0508i", Less, Greater);
    test("-2+2i", 10, 5, "-1.6855+0.25i", Less, Greater);
    test("3/4-i", 10, 5, "0.98926-0.781i", Less, Less);
    test("1/1000003+i/7", 10, 5, "1.010e-6+0.141i", Less, Less);
}

#[test]
#[should_panic]
fn gudermannian_gaussian_rational_prec_round_fail_1() {
    let x = GaussianRational::from_str("1/3-19i/7").unwrap();
    ComplexBigExponentFloat::gudermannian_gaussian_rational_prec_round(x, 0, 10, Floor, Floor);
}

#[test]
#[should_panic]
fn gudermannian_gaussian_rational_prec_round_ref_fail_1() {
    let x = GaussianRational::from_str("1/3-19i/7").unwrap();
    ComplexBigExponentFloat::gudermannian_gaussian_rational_prec_round_ref(&x, 0, 10, Floor, Floor);
}

#[test]
#[should_panic]
fn gudermannian_gaussian_rational_prec_round_fail_2() {
    let x = GaussianRational::from_str("1/3-19i/7").unwrap();
    ComplexBigExponentFloat::gudermannian_gaussian_rational_prec_round(x, 10, 0, Floor, Floor);
}

#[test]
#[should_panic]
fn gudermannian_gaussian_rational_prec_round_ref_fail_2() {
    let x = GaussianRational::from_str("1/3-19i/7").unwrap();
    ComplexBigExponentFloat::gudermannian_gaussian_rational_prec_round_ref(&x, 10, 0, Floor, Floor);
}

#[test]
#[should_panic]
fn gudermannian_gaussian_rational_prec_round_fail_3() {
    let x = GaussianRational::from_str("1/3-19i/7").unwrap();
    ComplexBigExponentFloat::gudermannian_gaussian_rational_prec_round(x, 5, 5, Exact, Floor);
}

#[test]
#[should_panic]
fn gudermannian_gaussian_rational_prec_round_ref_fail_3() {
    let x = GaussianRational::from_str("1/3-19i/7").unwrap();
    ComplexBigExponentFloat::gudermannian_gaussian_rational_prec_round_ref(&x, 5, 5, Exact, Floor);
}

#[test]
#[should_panic]
fn gudermannian_gaussian_rational_prec_round_fail_4() {
    let x = GaussianRational::from_str("1/3-19i/7").unwrap();
    ComplexBigExponentFloat::gudermannian_gaussian_rational_prec_round(x, 5, 5, Floor, Exact);
}

#[test]
#[should_panic]
fn gudermannian_gaussian_rational_prec_round_ref_fail_4() {
    let x = GaussianRational::from_str("1/3-19i/7").unwrap();
    ComplexBigExponentFloat::gudermannian_gaussian_rational_prec_round_ref(&x, 5, 5, Floor, Exact);
}

#[test]
#[should_panic]
fn gudermannian_gaussian_rational_prec_fail_1() {
    let x = GaussianRational::from_str("1/3-19i/7").unwrap();
    ComplexBigExponentFloat::gudermannian_gaussian_rational_prec(x, 0, 10);
}

#[test]
#[should_panic]
fn gudermannian_gaussian_rational_prec_ref_fail_1() {
    let x = GaussianRational::from_str("1/3-19i/7").unwrap();
    ComplexBigExponentFloat::gudermannian_gaussian_rational_prec_ref(&x, 0, 10);
}

#[test]
#[should_panic]
fn gudermannian_gaussian_rational_prec_fail_2() {
    let x = GaussianRational::from_str("1/3-19i/7").unwrap();
    ComplexBigExponentFloat::gudermannian_gaussian_rational_prec(x, 10, 0);
}

#[test]
#[should_panic]
fn gudermannian_gaussian_rational_prec_ref_fail_2() {
    let x = GaussianRational::from_str("1/3-19i/7").unwrap();
    ComplexBigExponentFloat::gudermannian_gaussian_rational_prec_ref(&x, 10, 0);
}

#[allow(clippy::needless_pass_by_value)]
fn gudermannian_gaussian_rational_prec_round_helper(
    (x, prec_re, prec_im, rm_re, rm_im): (GaussianRational, u64, u64, RoundingMode, RoundingMode),
) {
    let (z, o_re, o_im) = ComplexBigExponentFloat::gudermannian_gaussian_rational_prec_round_ref(
        &x, prec_re, prec_im, rm_re, rm_im,
    );
    assert!(z.is_valid());
    let (z_alt, o_re_alt, o_im_alt) =
        ComplexBigExponentFloat::gudermannian_gaussian_rational_prec_round(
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
            ComplexBigExponentFloat::gudermannian_gaussian_rational_prec_round(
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
    if x.real() != 0u32 {
        // - f(-x) = -f(x)
        let (z_alt, o_re_alt, o_im_alt) =
            ComplexBigExponentFloat::gudermannian_gaussian_rational_prec_round(
                -&x, prec_re, prec_im, -rm_re, -rm_im,
            );
        assert_eq!(z_alt, -&z);
        assert_eq!(o_re_alt, o_re.reverse());
        assert_eq!(o_im_alt, o_im.reverse());
    }
    // - the parts of the inverse function are exchanged, if those of x are
    let y = GaussianRational::from_real_and_imaginary(x.imaginary(), x.real());
    let (y, o_im_alt, o_re_alt) =
        ComplexBigExponentFloat::inverse_gudermannian_gaussian_rational_prec_round_ref(
            &y, prec_im, prec_re, rm_im, rm_re,
        );
    let z_alt = ComplexBigExponentFloat {
        real: y.imaginary,
        imaginary: y.real,
    };
    assert_eq!(z_alt, z);
    assert_eq!(o_re_alt, o_re);
    assert_eq!(o_im_alt, o_im);
    if x.is_real() {
        // - agrees with the real function on the real axis
        let (y, o) = BigExponentFloat::gudermannian_rational_prec_round(x.real(), prec_re, rm_re);
        assert_eq!(z.real, y);
        assert_eq!(o_re, o);
        assert_eq!(z.imaginary, 0u32);
        assert_eq!(o_im, Equal);
    }
    if let Ok(y) = ComplexBigExponentFloat::try_from(&x) {
        // - agrees with the function of a `ComplexBigExponentFloat`, if x can be converted to one
        let (z_alt, o_re_alt, o_im_alt) = y.gudermannian_prec_round(prec_re, prec_im, rm_re, rm_im);
        assert_eq!(z_alt, z);
        assert_eq!(o_re_alt, o_re);
        assert_eq!(o_im_alt, o_im);
    }
}

#[test]
fn gudermannian_gaussian_rational_prec_round_properties() {
    gaussian_rational_gudermannian_part_precs_and_rms_gen()
        .test_properties(gudermannian_gaussian_rational_prec_round_helper);
}

#[allow(clippy::needless_pass_by_value)]
fn gudermannian_gaussian_rational_prec_helper((x, prec_re, prec_im): (GaussianRational, u64, u64)) {
    let (z, o_re, o_im) =
        ComplexBigExponentFloat::gudermannian_gaussian_rational_prec_ref(&x, prec_re, prec_im);
    assert!(z.is_valid());
    let (z_alt, o_re_alt, o_im_alt) =
        ComplexBigExponentFloat::gudermannian_gaussian_rational_prec(x.clone(), prec_re, prec_im);
    assert_eq!(
        ComparableComplexBigExponentFloatRef(&z_alt),
        ComparableComplexBigExponentFloatRef(&z)
    );
    assert_eq!(o_re_alt, o_re);
    assert_eq!(o_im_alt, o_im);
    let (z_alt, o_re_alt, o_im_alt) =
        ComplexBigExponentFloat::gudermannian_gaussian_rational_prec_round_ref(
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
fn gudermannian_gaussian_rational_prec_properties() {
    gaussian_rational_part_precs_gen().test_properties(gudermannian_gaussian_rational_prec_helper);
}
