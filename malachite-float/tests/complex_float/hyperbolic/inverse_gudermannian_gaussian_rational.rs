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
    gaussian_rational_inverse_gudermannian_part_precs_and_rms_gen, gaussian_rational_part_precs_gen,
};
use malachite_float::{ComparableComplexFloatRef, ComplexFloat, Float};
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
            ComplexFloat::inverse_gudermannian_gaussian_rational_prec_round(
                x.clone(),
                prec_re,
                prec_im,
                rm_re,
                rm_im,
            ),
            ComplexFloat::inverse_gudermannian_gaussian_rational_prec_round_ref(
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
        "0.031#1-1.0#1i",
        Less,
        Greater,
    );
    test(
        "1/3-19i/7",
        1,
        1,
        Ceiling,
        Floor,
        "0.062#1-2.0#1i",
        Greater,
        Less,
    );
    test("1/3-19i/7", 1, 1, Down, Up, "0.031#1-2.0#1i", Less, Less);
    test(
        "1/3-19i/7",
        1,
        1,
        Up,
        Down,
        "0.062#1-1.0#1i",
        Greater,
        Greater,
    );
    test(
        "1/3-19i/7",
        1,
        1,
        Nearest,
        Nearest,
        "0.031#1-1.0#1i",
        Less,
        Greater,
    );
    test(
        "1/3-19i/7",
        1,
        100,
        Floor,
        Ceiling,
        "0.031#1-1.4456900580369294732547676834489#100i",
        Less,
        Greater,
    );
    test(
        "1/3-19i/7",
        1,
        100,
        Ceiling,
        Floor,
        "0.062#1-1.4456900580369294732547676834505#100i",
        Greater,
        Less,
    );
    test(
        "1/3-19i/7",
        1,
        100,
        Down,
        Up,
        "0.031#1-1.4456900580369294732547676834505#100i",
        Less,
        Less,
    );
    test(
        "1/3-19i/7",
        1,
        100,
        Up,
        Down,
        "0.062#1-1.4456900580369294732547676834489#100i",
        Greater,
        Greater,
    );
    test(
        "1/3-19i/7",
        1,
        100,
        Nearest,
        Nearest,
        "0.031#1-1.4456900580369294732547676834505#100i",
        Less,
        Less,
    );
    test(
        "1/3-19i/7",
        100,
        1,
        Floor,
        Ceiling,
        "0.043192146711602652128160616173922#100-1.0#1i",
        Less,
        Greater,
    );
    test(
        "1/3-19i/7",
        100,
        1,
        Ceiling,
        Floor,
        "0.043192146711602652128160616173972#100-2.0#1i",
        Greater,
        Less,
    );
    test(
        "1/3-19i/7",
        100,
        1,
        Down,
        Up,
        "0.043192146711602652128160616173922#100-2.0#1i",
        Less,
        Less,
    );
    test(
        "1/3-19i/7",
        100,
        1,
        Up,
        Down,
        "0.043192146711602652128160616173972#100-1.0#1i",
        Greater,
        Greater,
    );
    test(
        "1/3-19i/7",
        100,
        1,
        Nearest,
        Nearest,
        "0.043192146711602652128160616173972#100-1.0#1i",
        Greater,
        Greater,
    );
    test(
        "1/3-19i/7",
        20,
        53,
        Floor,
        Ceiling,
        "0.043192089#20-1.4456900580369294#53i",
        Less,
        Greater,
    );
    test(
        "1/3-19i/7",
        20,
        53,
        Ceiling,
        Floor,
        "0.043192148#20-1.4456900580369296#53i",
        Greater,
        Less,
    );
    test(
        "1/3-19i/7",
        20,
        53,
        Down,
        Up,
        "0.043192089#20-1.4456900580369296#53i",
        Less,
        Less,
    );
    test(
        "1/3-19i/7",
        20,
        53,
        Up,
        Down,
        "0.043192148#20-1.4456900580369294#53i",
        Greater,
        Greater,
    );
    test(
        "1/3-19i/7",
        20,
        53,
        Nearest,
        Nearest,
        "0.043192148#20-1.4456900580369294#53i",
        Greater,
        Greater,
    );
    test("1/3", 10, 5, Nearest, Floor, "0.33984#10", Greater, Equal);
    test("i/3", 10, 5, Nearest, Floor, "0.312#5i", Equal, Less);
    test(
        "1/3+i/2",
        10,
        5,
        Nearest,
        Floor,
        "0.29883#10+0.500#5i",
        Greater,
        Less,
    );
    test(
        "-1/3+5i/2",
        10,
        5,
        Nearest,
        Floor,
        "-0.053406#10+1.38#5i",
        Greater,
        Less,
    );
    test("13i/7", 10, 5, Nearest, Floor, "1.25#5i", Equal, Less);
    test(
        "13/7",
        10,
        5,
        Nearest,
        Floor,
        "1.9375#10+3.12#5i",
        Greater,
        Less,
    );
    test(
        "9/4",
        10,
        5,
        Nearest,
        Floor,
        "1.0410#10+3.12#5i",
        Greater,
        Less,
    );
    test("2", 10, 5, Nearest, Floor, "1.5234#10+3.12#5i", Less, Less);
    test("2i", 10, 5, Nearest, Floor, "1.25#5i", Equal, Less);
    test("-5i/3", 10, 5, Nearest, Floor, "-1.25#5i", Equal, Less);
    test(
        "-7/3",
        10,
        5,
        Nearest,
        Floor,
        "-0.91406#10+3.12#5i",
        Greater,
        Less,
    );
    test(
        "100/3+i/7",
        10,
        5,
        Nearest,
        Floor,
        "1.6660#10+2.62#5i",
        Greater,
        Less,
    );
    test(
        "-100/3+i/7",
        10,
        5,
        Nearest,
        Floor,
        "-1.6660#10+2.62#5i",
        Less,
        Less,
    );
    test(
        "1/7+100i/3",
        10,
        5,
        Nearest,
        Floor,
        "9.5063e-16#10+1.56#5i",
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
        "1/1000000000000000000000000000000+i/4",
        10,
        5,
        Nearest,
        Floor,
        "9.6913e-31#10+0.242#5i",
        Less,
        Less,
    );
    test("0", 10, 5, Nearest, Floor, "0.0", Equal, Equal);
    test("1", 10, 5, Nearest, Floor, "1.2266#10", Greater, Equal);
    test("-1", 10, 5, Nearest, Floor, "-1.2266#10", Less, Equal);
    test(
        "-1+i",
        10,
        5,
        Nearest,
        Floor,
        "-0.61133#10+1.12#5i",
        Greater,
        Less,
    );
    test(
        "3",
        10,
        5,
        Nearest,
        Floor,
        "0.14209#10+3.12#5i",
        Greater,
        Less,
    );
    test(
        "-3",
        10,
        5,
        Nearest,
        Floor,
        "-0.14209#10+3.12#5i",
        Less,
        Less,
    );
    test(
        "-8",
        10,
        5,
        Nearest,
        Floor,
        "-2.6172#10+3.12#5i",
        Less,
        Less,
    );
    test("8/27", 10, 5, Nearest, Floor, "0.30078#10", Greater, Equal);
    test("-8/27", 10, 5, Nearest, Floor, "-0.30078#10", Less, Equal);
    test("i", 10, 5, Nearest, Floor, "0.844#5i", Equal, Less);
    test("-8i", 10, 5, Nearest, Floor, "-1.62#5i", Equal, Less);
    test(
        "1/2+i/3",
        10,
        5,
        Nearest,
        Floor,
        "0.48975#10+0.359#5i",
        Greater,
        Less,
    );
    test(
        "-7/5-i/9",
        10,
        5,
        Nearest,
        Floor,
        "-2.2812#10-0.594#5i",
        Greater,
        Less,
    );
    test(
        "-2+2i",
        10,
        5,
        Nearest,
        Floor,
        "-0.24658#10+1.62#5i",
        Less,
        Less,
    );
    test(
        "3/4-i",
        10,
        5,
        Nearest,
        Floor,
        "0.47461#10-1.06#5i",
        Greater,
        Less,
    );
    test(
        "1/1000003+i/7",
        10,
        5,
        Nearest,
        Floor,
        "9.8906e-7#10+0.141#5i",
        Less,
        Less,
    );
    test("0", 20, 20, Exact, Exact, "0.0", Equal, Equal);
}

#[test]
fn test_inverse_gudermannian_gaussian_rational_prec() {
    let test = |s,
                prec_re: u64,
                prec_im: u64,
                out: &str,
                o_re_out: Ordering,
                o_im_out: Ordering| {
        let x = GaussianRational::from_str(s).unwrap();
        for (z, o_re, o_im) in [
            ComplexFloat::inverse_gudermannian_gaussian_rational_prec(x.clone(), prec_re, prec_im),
            ComplexFloat::inverse_gudermannian_gaussian_rational_prec_ref(&x, prec_re, prec_im),
        ] {
            assert!(z.is_valid());
            assert_eq!(ComparableComplexFloatRef(&z).to_string(), out);
            assert_eq!(o_re, o_re_out);
            assert_eq!(o_im, o_im_out);
        }
    };
    test("1/3-19i/7", 1, 1, "0.031#1-1.0#1i", Less, Greater);
    test(
        "1/3-19i/7",
        1,
        100,
        "0.031#1-1.4456900580369294732547676834505#100i",
        Less,
        Less,
    );
    test(
        "1/3-19i/7",
        100,
        1,
        "0.043192146711602652128160616173972#100-1.0#1i",
        Greater,
        Greater,
    );
    test(
        "1/3-19i/7",
        20,
        53,
        "0.043192148#20-1.4456900580369294#53i",
        Greater,
        Greater,
    );
    test("1/3", 10, 5, "0.33984#10", Greater, Equal);
    test("i/3", 10, 5, "0.328#5i", Equal, Greater);
    test("1/3+i/2", 10, 5, "0.29883#10+0.500#5i", Greater, Less);
    test("-1/3+5i/2", 10, 5, "-0.053406#10+1.44#5i", Greater, Greater);
    test("13i/7", 10, 5, "1.25#5i", Equal, Less);
    test("13/7", 10, 5, "1.9375#10+3.12#5i", Greater, Less);
    test("9/4", 10, 5, "1.0410#10+3.12#5i", Greater, Less);
    test("2", 10, 5, "1.5234#10+3.12#5i", Less, Less);
    test("2i", 10, 5, "1.31#5i", Equal, Greater);
    test("-5i/3", 10, 5, "-1.19#5i", Equal, Greater);
    test("-7/3", 10, 5, "-0.91406#10+3.12#5i", Greater, Less);
    test("100/3+i/7", 10, 5, "1.6660#10+2.75#5i", Greater, Greater);
    test("-100/3+i/7", 10, 5, "-1.6660#10+2.75#5i", Less, Greater);
    test("1/7+100i/3", 10, 5, "9.5063e-16#10+1.56#5i", Greater, Less);
    test(
        "1/3000000+i/7000000",
        10,
        5,
        "3.3341e-7#10+1.42e-7#5i",
        Greater,
        Less,
    );
    test(
        "1/1000000000000000000000000000000+i/4",
        10,
        5,
        "9.6913e-31#10+0.250#5i",
        Less,
        Greater,
    );
    test("0", 10, 5, "0.0", Equal, Equal);
    test("1", 10, 5, "1.2266#10", Greater, Equal);
    test("-1", 10, 5, "-1.2266#10", Less, Equal);
    test("-1+i", 10, 5, "-0.61133#10+1.12#5i", Greater, Less);
    test("3", 10, 5, "0.14209#10+3.12#5i", Greater, Less);
    test("-3", 10, 5, "-0.14209#10+3.12#5i", Less, Less);
    test("-8", 10, 5, "-2.6172#10+3.12#5i", Less, Less);
    test("8/27", 10, 5, "0.30078#10", Greater, Equal);
    test("-8/27", 10, 5, "-0.30078#10", Less, Equal);
    test("i", 10, 5, "0.875#5i", Equal, Greater);
    test("-8i", 10, 5, "-1.56#5i", Equal, Greater);
    test("1/2+i/3", 10, 5, "0.48975#10+0.375#5i", Greater, Greater);
    test("-7/5-i/9", 10, 5, "-2.2812#10-0.594#5i", Greater, Less);
    test("-2+2i", 10, 5, "-0.24658#10+1.69#5i", Less, Greater);
    test("3/4-i", 10, 5, "0.47461#10-1.00#5i", Greater, Greater);
    test("1/1000003+i/7", 10, 5, "9.8906e-7#10+0.141#5i", Less, Less);
}

#[test]
#[should_panic]
fn inverse_gudermannian_gaussian_rational_prec_round_fail_1() {
    let x = GaussianRational::from_str("1/3-19i/7").unwrap();
    ComplexFloat::inverse_gudermannian_gaussian_rational_prec_round(x, 0, 10, Floor, Floor);
}

#[test]
#[should_panic]
fn inverse_gudermannian_gaussian_rational_prec_round_ref_fail_1() {
    let x = GaussianRational::from_str("1/3-19i/7").unwrap();
    ComplexFloat::inverse_gudermannian_gaussian_rational_prec_round_ref(&x, 0, 10, Floor, Floor);
}

#[test]
#[should_panic]
fn inverse_gudermannian_gaussian_rational_prec_round_fail_2() {
    let x = GaussianRational::from_str("1/3-19i/7").unwrap();
    ComplexFloat::inverse_gudermannian_gaussian_rational_prec_round(x, 10, 0, Floor, Floor);
}

#[test]
#[should_panic]
fn inverse_gudermannian_gaussian_rational_prec_round_ref_fail_2() {
    let x = GaussianRational::from_str("1/3-19i/7").unwrap();
    ComplexFloat::inverse_gudermannian_gaussian_rational_prec_round_ref(&x, 10, 0, Floor, Floor);
}

#[test]
#[should_panic]
fn inverse_gudermannian_gaussian_rational_prec_round_fail_3() {
    let x = GaussianRational::from_str("1/3-19i/7").unwrap();
    ComplexFloat::inverse_gudermannian_gaussian_rational_prec_round(x, 5, 5, Exact, Floor);
}

#[test]
#[should_panic]
fn inverse_gudermannian_gaussian_rational_prec_round_ref_fail_3() {
    let x = GaussianRational::from_str("1/3-19i/7").unwrap();
    ComplexFloat::inverse_gudermannian_gaussian_rational_prec_round_ref(&x, 5, 5, Exact, Floor);
}

#[test]
#[should_panic]
fn inverse_gudermannian_gaussian_rational_prec_round_fail_4() {
    let x = GaussianRational::from_str("1/3-19i/7").unwrap();
    ComplexFloat::inverse_gudermannian_gaussian_rational_prec_round(x, 5, 5, Floor, Exact);
}

#[test]
#[should_panic]
fn inverse_gudermannian_gaussian_rational_prec_round_ref_fail_4() {
    let x = GaussianRational::from_str("1/3-19i/7").unwrap();
    ComplexFloat::inverse_gudermannian_gaussian_rational_prec_round_ref(&x, 5, 5, Floor, Exact);
}

#[test]
#[should_panic]
fn inverse_gudermannian_gaussian_rational_prec_fail_1() {
    let x = GaussianRational::from_str("1/3-19i/7").unwrap();
    ComplexFloat::inverse_gudermannian_gaussian_rational_prec(x, 0, 10);
}

#[test]
#[should_panic]
fn inverse_gudermannian_gaussian_rational_prec_ref_fail_1() {
    let x = GaussianRational::from_str("1/3-19i/7").unwrap();
    ComplexFloat::inverse_gudermannian_gaussian_rational_prec_ref(&x, 0, 10);
}

#[test]
#[should_panic]
fn inverse_gudermannian_gaussian_rational_prec_fail_2() {
    let x = GaussianRational::from_str("1/3-19i/7").unwrap();
    ComplexFloat::inverse_gudermannian_gaussian_rational_prec(x, 10, 0);
}

#[test]
#[should_panic]
fn inverse_gudermannian_gaussian_rational_prec_ref_fail_2() {
    let x = GaussianRational::from_str("1/3-19i/7").unwrap();
    ComplexFloat::inverse_gudermannian_gaussian_rational_prec_ref(&x, 10, 0);
}

#[allow(clippy::needless_pass_by_value)]
fn inverse_gudermannian_gaussian_rational_prec_round_helper(
    (x, prec_re, prec_im, rm_re, rm_im): (GaussianRational, u64, u64, RoundingMode, RoundingMode),
) {
    let (z, o_re, o_im) = ComplexFloat::inverse_gudermannian_gaussian_rational_prec_round_ref(
        &x, prec_re, prec_im, rm_re, rm_im,
    );
    assert!(z.is_valid());
    let (z_alt, o_re_alt, o_im_alt) =
        ComplexFloat::inverse_gudermannian_gaussian_rational_prec_round(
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
    if !x.is_real() {
        // - f(conj(x)) = conj(f(x))
        let (z_alt, o_re_alt, o_im_alt) =
            ComplexFloat::inverse_gudermannian_gaussian_rational_prec_round(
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
            ComplexFloat::inverse_gudermannian_gaussian_rational_prec_round(
                -&x, prec_re, prec_im, -rm_re, -rm_im,
            );
        assert_eq!(z_alt, -&z);
        assert_eq!(o_re_alt, o_re.reverse());
        assert_eq!(o_im_alt, o_im.reverse());
    }
    // - the parts of the Gudermannian function are exchanged, if those of x are
    let y = GaussianRational::from_real_and_imaginary(x.imaginary(), x.real());
    let (y, o_im_alt, o_re_alt) = ComplexFloat::gudermannian_gaussian_rational_prec_round_ref(
        &y, prec_im, prec_re, rm_im, rm_re,
    );
    let z_alt = ComplexFloat {
        real: y.imaginary,
        imaginary: y.real,
    };
    assert_eq!(z_alt, z);
    assert_eq!(o_re_alt, o_re);
    assert_eq!(o_im_alt, o_im);
    if x.real() == 0u32 {
        // - agrees with the real function on the imaginary axis
        let (y, o) = Float::gudermannian_rational_prec_round(x.imaginary(), prec_im, rm_im);
        assert_eq!(z.imaginary, y);
        assert_eq!(o_im, o);
        assert_eq!(z.real, 0u32);
        assert_eq!(o_re, Equal);
    }
    if let Ok(y) = ComplexFloat::try_from(&x) {
        // - agrees with the function of a `ComplexFloat`, if x can be converted to one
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
    let (z, o_re, o_im) =
        ComplexFloat::inverse_gudermannian_gaussian_rational_prec_ref(&x, prec_re, prec_im);
    assert!(z.is_valid());
    let (z_alt, o_re_alt, o_im_alt) =
        ComplexFloat::inverse_gudermannian_gaussian_rational_prec(x.clone(), prec_re, prec_im);
    assert_eq!(
        ComparableComplexFloatRef(&z_alt),
        ComparableComplexFloatRef(&z)
    );
    assert_eq!(o_re_alt, o_re);
    assert_eq!(o_im_alt, o_im);
    let (z_alt, o_re_alt, o_im_alt) =
        ComplexFloat::inverse_gudermannian_gaussian_rational_prec_round_ref(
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
fn inverse_gudermannian_gaussian_rational_prec_properties() {
    gaussian_rational_part_precs_gen()
        .test_properties(inverse_gudermannian_gaussian_rational_prec_helper);
}
