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
    gaussian_rational_inverse_gudermannian_part_precs_and_rms_gen, gaussian_rational_part_precs_gen,
};
use malachite_float::{BigExponentFloat, ComplexBigExponentFloat};
use malachite_q::gaussian_rational::GaussianRational;
use std::cmp::Ordering::{self, *};

#[test]
fn test_inverse_gudermannian_gaussian_rational_prec_round() {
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
            ComplexBigExponentFloat::inverse_gudermannian_gaussian_rational_prec_round(
                x.clone(),
                prec_re,
                prec_im,
                rm_re,
                rm_im,
            ),
            ComplexBigExponentFloat::inverse_gudermannian_gaussian_rational_prec_round_ref(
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
        "0.031-1.0i",
        Less,
        Greater,
    );
    test(
        "1/3-19i/7",
        1,
        1,
        Ceiling,
        Floor,
        "0.062-2.0i",
        Greater,
        Less,
    );
    test("1/3-19i/7", 1, 1, Down, Up, "0.031-2.0i", Less, Less);
    test("1/3-19i/7", 1, 1, Up, Down, "0.062-1.0i", Greater, Greater);
    test(
        "1/3-19i/7",
        1,
        1,
        Nearest,
        Nearest,
        "0.031-1.0i",
        Less,
        Greater,
    );
    test(
        "1/3-19i/7",
        1,
        100,
        Floor,
        Ceiling,
        "0.031-1.445690058036929473254767683449i",
        Less,
        Greater,
    );
    test(
        "1/3-19i/7",
        1,
        100,
        Ceiling,
        Floor,
        "0.062-1.4456900580369294732547676834505i",
        Greater,
        Less,
    );
    test(
        "1/3-19i/7",
        1,
        100,
        Down,
        Up,
        "0.031-1.4456900580369294732547676834505i",
        Less,
        Less,
    );
    test(
        "1/3-19i/7",
        1,
        100,
        Up,
        Down,
        "0.062-1.445690058036929473254767683449i",
        Greater,
        Greater,
    );
    test(
        "1/3-19i/7",
        1,
        100,
        Nearest,
        Nearest,
        "0.031-1.4456900580369294732547676834505i",
        Less,
        Less,
    );
    test(
        "1/3-19i/7",
        100,
        1,
        Floor,
        Ceiling,
        "0.043192146711602652128160616173922-1.0i",
        Less,
        Greater,
    );
    test(
        "1/3-19i/7",
        100,
        1,
        Ceiling,
        Floor,
        "0.04319214671160265212816061617397-2.0i",
        Greater,
        Less,
    );
    test(
        "1/3-19i/7",
        100,
        1,
        Down,
        Up,
        "0.043192146711602652128160616173922-2.0i",
        Less,
        Less,
    );
    test(
        "1/3-19i/7",
        100,
        1,
        Up,
        Down,
        "0.04319214671160265212816061617397-1.0i",
        Greater,
        Greater,
    );
    test(
        "1/3-19i/7",
        100,
        1,
        Nearest,
        Nearest,
        "0.04319214671160265212816061617397-1.0i",
        Greater,
        Greater,
    );
    test(
        "1/3-19i/7",
        20,
        53,
        Floor,
        Ceiling,
        "0.043192089-1.4456900580369294i",
        Less,
        Greater,
    );
    test(
        "1/3-19i/7",
        20,
        53,
        Ceiling,
        Floor,
        "0.04319215-1.4456900580369296i",
        Greater,
        Less,
    );
    test(
        "1/3-19i/7",
        20,
        53,
        Down,
        Up,
        "0.043192089-1.4456900580369296i",
        Less,
        Less,
    );
    test(
        "1/3-19i/7",
        20,
        53,
        Up,
        Down,
        "0.04319215-1.4456900580369294i",
        Greater,
        Greater,
    );
    test(
        "1/3-19i/7",
        20,
        53,
        Nearest,
        Nearest,
        "0.04319215-1.4456900580369294i",
        Greater,
        Greater,
    );
    test("1/3", 10, 5, Nearest, Floor, "0.3398", Greater, Equal);
    test("i/3", 10, 5, Nearest, Floor, "0.31i", Equal, Less);
    test(
        "1/3+i/2",
        10,
        5,
        Nearest,
        Floor,
        "0.2988+0.50i",
        Greater,
        Less,
    );
    test(
        "-1/3+5i/2",
        10,
        5,
        Nearest,
        Floor,
        "-0.053406+1.38i",
        Greater,
        Less,
    );
    test("13i/7", 10, 5, Nearest, Floor, "1.2i", Equal, Less);
    test("13/7", 10, 5, Nearest, Floor, "1.94+3.12i", Greater, Less);
    test("9/4", 10, 5, Nearest, Floor, "1.0410+3.12i", Greater, Less);
    test("2", 10, 5, Nearest, Floor, "1.523+3.12i", Less, Less);
    test("2i", 10, 5, Nearest, Floor, "1.2i", Equal, Less);
    test("-5i/3", 10, 5, Nearest, Floor, "-1.2i", Equal, Less);
    test(
        "-7/3",
        10,
        5,
        Nearest,
        Floor,
        "-0.9141+3.12i",
        Greater,
        Less,
    );
    test(
        "100/3+i/7",
        10,
        5,
        Nearest,
        Floor,
        "1.6660+2.62i",
        Greater,
        Less,
    );
    test(
        "-100/3+i/7",
        10,
        5,
        Nearest,
        Floor,
        "-1.6660+2.62i",
        Less,
        Less,
    );
    test(
        "1/7+100i/3",
        10,
        5,
        Nearest,
        Floor,
        "9.506e-16+1.56i",
        Greater,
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
        "9.6913e-31+0.242i",
        Less,
        Less,
    );
    test("0", 10, 5, Nearest, Floor, "0.0", Equal, Equal);
    test("1", 10, 5, Nearest, Floor, "1.227", Greater, Equal);
    test("-1", 10, 5, Nearest, Floor, "-1.227", Less, Equal);
    test(
        "-1+i",
        10,
        5,
        Nearest,
        Floor,
        "-0.6113+1.12i",
        Greater,
        Less,
    );
    test("3", 10, 5, Nearest, Floor, "0.1421+3.12i", Greater, Less);
    test("-3", 10, 5, Nearest, Floor, "-0.1421+3.12i", Less, Less);
    test("-8", 10, 5, Nearest, Floor, "-2.617+3.12i", Less, Less);
    test("8/27", 10, 5, Nearest, Floor, "0.3008", Greater, Equal);
    test("-8/27", 10, 5, Nearest, Floor, "-0.3008", Less, Equal);
    test("i", 10, 5, Nearest, Floor, "0.844i", Equal, Less);
    test("-8i", 10, 5, Nearest, Floor, "-1.62i", Equal, Less);
    test(
        "1/2+i/3",
        10,
        5,
        Nearest,
        Floor,
        "0.48975+0.359i",
        Greater,
        Less,
    );
    test(
        "-7/5-i/9",
        10,
        5,
        Nearest,
        Floor,
        "-2.281-0.594i",
        Greater,
        Less,
    );
    test("-2+2i", 10, 5, Nearest, Floor, "-0.2466+1.62i", Less, Less);
    test(
        "3/4-i",
        10,
        5,
        Nearest,
        Floor,
        "0.4746-1.06i",
        Greater,
        Less,
    );
    test(
        "1/1000003+i/7",
        10,
        5,
        Nearest,
        Floor,
        "9.8906e-7+0.141i",
        Less,
        Less,
    );
    test("0", 20, 20, Exact, Exact, "0.0", Equal, Equal);
}

#[test]
fn test_inverse_gudermannian_gaussian_rational_prec() {
    let test =
        |s, prec_re: u64, prec_im: u64, out: &str, o_re_out: Ordering, o_im_out: Ordering| {
            let x = GaussianRational::from_str(s).unwrap();
            for (z, o_re, o_im) in [
                ComplexBigExponentFloat::inverse_gudermannian_gaussian_rational_prec(
                    x.clone(),
                    prec_re,
                    prec_im,
                ),
                ComplexBigExponentFloat::inverse_gudermannian_gaussian_rational_prec_ref(
                    &x, prec_re, prec_im,
                ),
            ] {
                assert!(z.is_valid());
                assert_eq!(z.to_string(), out);
                assert_eq!(o_re, o_re_out);
                assert_eq!(o_im, o_im_out);
            }
        };
    test("1/3-19i/7", 1, 1, "0.031-1.0i", Less, Greater);
    test(
        "1/3-19i/7",
        1,
        100,
        "0.031-1.4456900580369294732547676834505i",
        Less,
        Less,
    );
    test(
        "1/3-19i/7",
        100,
        1,
        "0.04319214671160265212816061617397-1.0i",
        Greater,
        Greater,
    );
    test(
        "1/3-19i/7",
        20,
        53,
        "0.04319215-1.4456900580369294i",
        Greater,
        Greater,
    );
    test("1/3", 10, 5, "0.3398", Greater, Equal);
    test("i/3", 10, 5, "0.328i", Equal, Greater);
    test("1/3+i/2", 10, 5, "0.2988+0.50i", Greater, Less);
    test("-1/3+5i/2", 10, 5, "-0.053406+1.44i", Greater, Greater);
    test("13i/7", 10, 5, "1.2i", Equal, Less);
    test("13/7", 10, 5, "1.94+3.12i", Greater, Less);
    test("9/4", 10, 5, "1.0410+3.12i", Greater, Less);
    test("2", 10, 5, "1.523+3.12i", Less, Less);
    test("2i", 10, 5, "1.31i", Equal, Greater);
    test("-5i/3", 10, 5, "-1.19i", Equal, Greater);
    test("-7/3", 10, 5, "-0.9141+3.12i", Greater, Less);
    test("100/3+i/7", 10, 5, "1.6660+2.75i", Greater, Greater);
    test("-100/3+i/7", 10, 5, "-1.6660+2.75i", Less, Greater);
    test("1/7+100i/3", 10, 5, "9.506e-16+1.56i", Greater, Less);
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
        "9.6913e-31+0.25i",
        Less,
        Greater,
    );
    test("0", 10, 5, "0.0", Equal, Equal);
    test("1", 10, 5, "1.227", Greater, Equal);
    test("-1", 10, 5, "-1.227", Less, Equal);
    test("-1+i", 10, 5, "-0.6113+1.12i", Greater, Less);
    test("3", 10, 5, "0.1421+3.12i", Greater, Less);
    test("-3", 10, 5, "-0.1421+3.12i", Less, Less);
    test("-8", 10, 5, "-2.617+3.12i", Less, Less);
    test("8/27", 10, 5, "0.3008", Greater, Equal);
    test("-8/27", 10, 5, "-0.3008", Less, Equal);
    test("i", 10, 5, "0.88i", Equal, Greater);
    test("-8i", 10, 5, "-1.56i", Equal, Greater);
    test("1/2+i/3", 10, 5, "0.48975+0.38i", Greater, Greater);
    test("-7/5-i/9", 10, 5, "-2.281-0.594i", Greater, Less);
    test("-2+2i", 10, 5, "-0.2466+1.69i", Less, Greater);
    test("3/4-i", 10, 5, "0.4746-1.0i", Greater, Greater);
    test("1/1000003+i/7", 10, 5, "9.8906e-7+0.141i", Less, Less);
}

#[test]
#[should_panic]
fn inverse_gudermannian_gaussian_rational_prec_round_fail_1() {
    let x = GaussianRational::from_str("1/3-19i/7").unwrap();
    ComplexBigExponentFloat::inverse_gudermannian_gaussian_rational_prec_round(
        x, 0, 10, Floor, Floor,
    );
}

#[test]
#[should_panic]
fn inverse_gudermannian_gaussian_rational_prec_round_ref_fail_1() {
    let x = GaussianRational::from_str("1/3-19i/7").unwrap();
    ComplexBigExponentFloat::inverse_gudermannian_gaussian_rational_prec_round_ref(
        &x, 0, 10, Floor, Floor,
    );
}

#[test]
#[should_panic]
fn inverse_gudermannian_gaussian_rational_prec_round_fail_2() {
    let x = GaussianRational::from_str("1/3-19i/7").unwrap();
    ComplexBigExponentFloat::inverse_gudermannian_gaussian_rational_prec_round(
        x, 10, 0, Floor, Floor,
    );
}

#[test]
#[should_panic]
fn inverse_gudermannian_gaussian_rational_prec_round_ref_fail_2() {
    let x = GaussianRational::from_str("1/3-19i/7").unwrap();
    ComplexBigExponentFloat::inverse_gudermannian_gaussian_rational_prec_round_ref(
        &x, 10, 0, Floor, Floor,
    );
}

#[test]
#[should_panic]
fn inverse_gudermannian_gaussian_rational_prec_round_fail_3() {
    let x = GaussianRational::from_str("1/3-19i/7").unwrap();
    ComplexBigExponentFloat::inverse_gudermannian_gaussian_rational_prec_round(
        x, 5, 5, Exact, Floor,
    );
}

#[test]
#[should_panic]
fn inverse_gudermannian_gaussian_rational_prec_round_ref_fail_3() {
    let x = GaussianRational::from_str("1/3-19i/7").unwrap();
    ComplexBigExponentFloat::inverse_gudermannian_gaussian_rational_prec_round_ref(
        &x, 5, 5, Exact, Floor,
    );
}

#[test]
#[should_panic]
fn inverse_gudermannian_gaussian_rational_prec_round_fail_4() {
    let x = GaussianRational::from_str("1/3-19i/7").unwrap();
    ComplexBigExponentFloat::inverse_gudermannian_gaussian_rational_prec_round(
        x, 5, 5, Floor, Exact,
    );
}

#[test]
#[should_panic]
fn inverse_gudermannian_gaussian_rational_prec_round_ref_fail_4() {
    let x = GaussianRational::from_str("1/3-19i/7").unwrap();
    ComplexBigExponentFloat::inverse_gudermannian_gaussian_rational_prec_round_ref(
        &x, 5, 5, Floor, Exact,
    );
}

#[test]
#[should_panic]
fn inverse_gudermannian_gaussian_rational_prec_fail_1() {
    let x = GaussianRational::from_str("1/3-19i/7").unwrap();
    ComplexBigExponentFloat::inverse_gudermannian_gaussian_rational_prec(x, 0, 10);
}

#[test]
#[should_panic]
fn inverse_gudermannian_gaussian_rational_prec_ref_fail_1() {
    let x = GaussianRational::from_str("1/3-19i/7").unwrap();
    ComplexBigExponentFloat::inverse_gudermannian_gaussian_rational_prec_ref(&x, 0, 10);
}

#[test]
#[should_panic]
fn inverse_gudermannian_gaussian_rational_prec_fail_2() {
    let x = GaussianRational::from_str("1/3-19i/7").unwrap();
    ComplexBigExponentFloat::inverse_gudermannian_gaussian_rational_prec(x, 10, 0);
}

#[test]
#[should_panic]
fn inverse_gudermannian_gaussian_rational_prec_ref_fail_2() {
    let x = GaussianRational::from_str("1/3-19i/7").unwrap();
    ComplexBigExponentFloat::inverse_gudermannian_gaussian_rational_prec_ref(&x, 10, 0);
}

#[allow(clippy::needless_pass_by_value)]
fn inverse_gudermannian_gaussian_rational_prec_round_helper(
    (x, prec_re, prec_im, rm_re, rm_im): (GaussianRational, u64, u64, RoundingMode, RoundingMode),
) {
    let (z, o_re, o_im) =
        ComplexBigExponentFloat::inverse_gudermannian_gaussian_rational_prec_round_ref(
            &x, prec_re, prec_im, rm_re, rm_im,
        );
    assert!(z.is_valid());
    let (z_alt, o_re_alt, o_im_alt) =
        ComplexBigExponentFloat::inverse_gudermannian_gaussian_rational_prec_round(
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
            ComplexBigExponentFloat::inverse_gudermannian_gaussian_rational_prec_round(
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
            ComplexBigExponentFloat::inverse_gudermannian_gaussian_rational_prec_round(
                -&x, prec_re, prec_im, -rm_re, -rm_im,
            );
        assert_eq!(z_alt, -&z);
        assert_eq!(o_re_alt, o_re.reverse());
        assert_eq!(o_im_alt, o_im.reverse());
    }
    // - the parts of the Gudermannian function are exchanged, if those of x are
    let y = GaussianRational::from_real_and_imaginary(x.imaginary(), x.real());
    let (y, o_im_alt, o_re_alt) =
        ComplexBigExponentFloat::gudermannian_gaussian_rational_prec_round_ref(
            &y, prec_im, prec_re, rm_im, rm_re,
        );
    let z_alt = ComplexBigExponentFloat {
        real: y.imaginary,
        imaginary: y.real,
    };
    assert_eq!(z_alt, z);
    assert_eq!(o_re_alt, o_re);
    assert_eq!(o_im_alt, o_im);
    if x.real() == 0u32 {
        // - agrees with the real function on the imaginary axis
        let (y, o) =
            BigExponentFloat::gudermannian_rational_prec_round(x.imaginary(), prec_im, rm_im);
        assert_eq!(z.imaginary, y);
        assert_eq!(o_im, o);
        assert_eq!(z.real, 0u32);
        assert_eq!(o_re, Equal);
    }
    if let Ok(y) = ComplexBigExponentFloat::try_from(&x) {
        // - agrees with the function of a `ComplexBigExponentFloat`, if x can be converted to one
        let (z_alt, o_re_alt, o_im_alt) =
            y.inverse_gudermannian_prec_round(prec_re, prec_im, rm_re, rm_im);
        assert_eq!(z_alt, z);
        assert_eq!(o_re_alt, o_re);
        assert_eq!(o_im_alt, o_im);
    }
}

#[test]
fn inverse_gudermannian_gaussian_rational_prec_round_properties() {
    gaussian_rational_inverse_gudermannian_part_precs_and_rms_gen()
        .test_properties(inverse_gudermannian_gaussian_rational_prec_round_helper);
}

#[allow(clippy::needless_pass_by_value)]
fn inverse_gudermannian_gaussian_rational_prec_helper(
    (x, prec_re, prec_im): (GaussianRational, u64, u64),
) {
    let (z, o_re, o_im) = ComplexBigExponentFloat::inverse_gudermannian_gaussian_rational_prec_ref(
        &x, prec_re, prec_im,
    );
    assert!(z.is_valid());
    let (z_alt, o_re_alt, o_im_alt) =
        ComplexBigExponentFloat::inverse_gudermannian_gaussian_rational_prec(
            x.clone(),
            prec_re,
            prec_im,
        );
    assert_eq!(
        ComparableComplexBigExponentFloatRef(&z_alt),
        ComparableComplexBigExponentFloatRef(&z)
    );
    assert_eq!(o_re_alt, o_re);
    assert_eq!(o_im_alt, o_im);
    let (z_alt, o_re_alt, o_im_alt) =
        ComplexBigExponentFloat::inverse_gudermannian_gaussian_rational_prec_round_ref(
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
fn inverse_gudermannian_gaussian_rational_prec_properties() {
    gaussian_rational_part_precs_gen()
        .test_properties(inverse_gudermannian_gaussian_rational_prec_helper);
}
