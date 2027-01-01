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
    gaussian_rational_gudermannian_part_precs_and_rms_gen, gaussian_rational_part_precs_gen,
};
use malachite_float::{ComparableComplexFloatRef, ComplexFloat, Float};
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
            ComplexFloat::gudermannian_gaussian_rational_prec_round(
                x.clone(),
                prec_re,
                prec_im,
                rm_re,
                rm_im,
            ),
            ComplexFloat::gudermannian_gaussian_rational_prec_round_ref(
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
        "2.0#1-0.25#1i",
        Less,
        Greater,
    );
    test(
        "1/3-19i/7",
        1,
        1,
        Ceiling,
        Floor,
        "4.0#1-0.50#1i",
        Greater,
        Less,
    );
    test("1/3-19i/7", 1, 1, Down, Up, "2.0#1-0.50#1i", Less, Less);
    test(
        "1/3-19i/7",
        1,
        1,
        Up,
        Down,
        "4.0#1-0.25#1i",
        Greater,
        Greater,
    );
    test(
        "1/3-19i/7",
        1,
        1,
        Nearest,
        Nearest,
        "2.0#1-0.50#1i",
        Less,
        Less,
    );
    test(
        "1/3-19i/7",
        1,
        100,
        Floor,
        Ceiling,
        "2.0#1-0.41465472653626764277499529423755#100i",
        Less,
        Greater,
    );
    test(
        "1/3-19i/7",
        1,
        100,
        Ceiling,
        Floor,
        "4.0#1-0.41465472653626764277499529423795#100i",
        Greater,
        Less,
    );
    test(
        "1/3-19i/7",
        1,
        100,
        Down,
        Up,
        "2.0#1-0.41465472653626764277499529423795#100i",
        Less,
        Less,
    );
    test(
        "1/3-19i/7",
        1,
        100,
        Up,
        Down,
        "4.0#1-0.41465472653626764277499529423755#100i",
        Greater,
        Greater,
    );
    test(
        "1/3-19i/7",
        1,
        100,
        Nearest,
        Nearest,
        "2.0#1-0.41465472653626764277499529423755#100i",
        Less,
        Greater,
    );
    test(
        "1/3-19i/7",
        100,
        1,
        Floor,
        Ceiling,
        "2.7845005412869558689238267992092#100-0.25#1i",
        Less,
        Greater,
    );
    test(
        "1/3-19i/7",
        100,
        1,
        Ceiling,
        Floor,
        "2.7845005412869558689238267992124#100-0.50#1i",
        Greater,
        Less,
    );
    test(
        "1/3-19i/7",
        100,
        1,
        Down,
        Up,
        "2.7845005412869558689238267992092#100-0.50#1i",
        Less,
        Less,
    );
    test(
        "1/3-19i/7",
        100,
        1,
        Up,
        Down,
        "2.7845005412869558689238267992124#100-0.25#1i",
        Greater,
        Greater,
    );
    test(
        "1/3-19i/7",
        100,
        1,
        Nearest,
        Nearest,
        "2.7845005412869558689238267992124#100-0.50#1i",
        Greater,
        Less,
    );
    test(
        "1/3-19i/7",
        20,
        53,
        Floor,
        Ceiling,
        "2.7845001#20-0.41465472653626761#53i",
        Less,
        Greater,
    );
    test(
        "1/3-19i/7",
        20,
        53,
        Ceiling,
        Floor,
        "2.7845039#20-0.41465472653626767#53i",
        Greater,
        Less,
    );
    test(
        "1/3-19i/7",
        20,
        53,
        Down,
        Up,
        "2.7845001#20-0.41465472653626767#53i",
        Less,
        Less,
    );
    test(
        "1/3-19i/7",
        20,
        53,
        Up,
        Down,
        "2.7845039#20-0.41465472653626761#53i",
        Greater,
        Greater,
    );
    test(
        "1/3-19i/7",
        20,
        53,
        Nearest,
        Nearest,
        "2.7845001#20-0.41465472653626767#53i",
        Less,
        Less,
    );
    test("1/3", 10, 5, Nearest, Floor, "0.32715#10", Less, Equal);
    test("i/3", 10, 5, Nearest, Floor, "0.328#5i", Equal, Less);
    test(
        "1/3+i/2",
        10,
        5,
        Nearest,
        Floor,
        "0.36914#10+0.484#5i",
        Less,
        Less,
    );
    test(
        "-1/3+5i/2",
        10,
        5,
        Nearest,
        Floor,
        "-2.7422#10+0.625#5i",
        Less,
        Less,
    );
    test(
        "13i/7",
        10,
        5,
        Nearest,
        Floor,
        "3.1406#10+1.88#5i",
        Less,
        Less,
    );
    test("13/7", 10, 5, Nearest, Floor, "1.2617#10", Greater, Equal);
    test("9/4", 10, 5, Nearest, Floor, "1.3613#10", Greater, Equal);
    test("2", 10, 5, Nearest, Floor, "1.3027#10", Greater, Equal);
    test("2i", 10, 5, Nearest, Floor, "3.1406#10+1.50#5i", Less, Less);
    test(
        "-5i/3",
        10,
        5,
        Nearest,
        Floor,
        "3.1406#10-3.12#5i",
        Less,
        Less,
    );
    test("-7/3", 10, 5, Nearest, Floor, "-1.3770#10", Greater, Equal);
    test(
        "100/3+i/7",
        10,
        5,
        Nearest,
        Floor,
        "1.5703#10+9.44e-16#5i",
        Less,
        Less,
    );
    test(
        "-100/3+i/7",
        10,
        5,
        Nearest,
        Floor,
        "-1.5703#10+9.44e-16#5i",
        Greater,
        Less,
    );
    test(
        "1/7+100i/3",
        10,
        5,
        Nearest,
        Floor,
        "2.7422#10+1.62#5i",
        Less,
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
        "1.0323e-30#10+0.250#5i",
        Greater,
        Less,
    );
    test("0", 10, 5, Nearest, Floor, "0.0", Equal, Equal);
    test("1", 10, 5, Nearest, Floor, "0.86621#10", Greater, Equal);
    test("-1", 10, 5, Nearest, Floor, "-0.86621#10", Less, Equal);
    test(
        "-1+i",
        10,
        5,
        Nearest,
        Floor,
        "-1.1406#10+0.594#5i",
        Less,
        Less,
    );
    test("3", 10, 5, Nearest, Floor, "1.4707#10", Less, Equal);
    test("-3", 10, 5, Nearest, Floor, "-1.4707#10", Greater, Equal);
    test("-8", 10, 5, Nearest, Floor, "-1.5703#10", Less, Equal);
    test("8/27", 10, 5, Nearest, Floor, "0.29199#10", Less, Equal);
    test(
        "-8/27",
        10,
        5,
        Nearest,
        Floor,
        "-0.29199#10",
        Greater,
        Equal,
    );
    test("i", 10, 5, Nearest, Floor, "1.19#5i", Equal, Less);
    test(
        "-8i",
        10,
        5,
        Nearest,
        Floor,
        "3.1406#10-2.62#5i",
        Less,
        Less,
    );
    test(
        "1/2+i/3",
        10,
        5,
        Nearest,
        Floor,
        "0.50391#10+0.297#5i",
        Less,
        Less,
    );
    test(
        "-7/5-i/9",
        10,
        5,
        Nearest,
        Floor,
        "-1.0898#10-0.0527#5i",
        Less,
        Less,
    );
    test(
        "-2+2i",
        10,
        5,
        Nearest,
        Floor,
        "-1.6855#10+0.242#5i",
        Less,
        Less,
    );
    test(
        "3/4-i",
        10,
        5,
        Nearest,
        Floor,
        "0.98926#10-0.781#5i",
        Less,
        Less,
    );
    test(
        "1/1000003+i/7",
        10,
        5,
        Nearest,
        Floor,
        "1.0096e-6#10+0.141#5i",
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
                ComplexFloat::gudermannian_gaussian_rational_prec(x.clone(), prec_re, prec_im),
                ComplexFloat::gudermannian_gaussian_rational_prec_ref(&x, prec_re, prec_im),
            ] {
                assert!(z.is_valid());
                assert_eq!(ComparableComplexFloatRef(&z).to_string(), out);
                assert_eq!(o_re, o_re_out);
                assert_eq!(o_im, o_im_out);
            }
        };
    test("1/3-19i/7", 1, 1, "2.0#1-0.50#1i", Less, Less);
    test(
        "1/3-19i/7",
        1,
        100,
        "2.0#1-0.41465472653626764277499529423755#100i",
        Less,
        Greater,
    );
    test(
        "1/3-19i/7",
        100,
        1,
        "2.7845005412869558689238267992124#100-0.50#1i",
        Greater,
        Less,
    );
    test(
        "1/3-19i/7",
        20,
        53,
        "2.7845001#20-0.41465472653626767#53i",
        Less,
        Less,
    );
    test("1/3", 10, 5, "0.32715#10", Less, Equal);
    test("i/3", 10, 5, "0.344#5i", Equal, Greater);
    test("1/3+i/2", 10, 5, "0.36914#10+0.484#5i", Less, Less);
    test("-1/3+5i/2", 10, 5, "-2.7422#10+0.656#5i", Less, Greater);
    test("13i/7", 10, 5, "3.1406#10+1.94#5i", Less, Greater);
    test("13/7", 10, 5, "1.2617#10", Greater, Equal);
    test("9/4", 10, 5, "1.3613#10", Greater, Equal);
    test("2", 10, 5, "1.3027#10", Greater, Equal);
    test("2i", 10, 5, "3.1406#10+1.50#5i", Less, Less);
    test("-5i/3", 10, 5, "3.1406#10-3.00#5i", Less, Greater);
    test("-7/3", 10, 5, "-1.3770#10", Greater, Equal);
    test("100/3+i/7", 10, 5, "1.5703#10+9.44e-16#5i", Less, Less);
    test("-100/3+i/7", 10, 5, "-1.5703#10+9.44e-16#5i", Greater, Less);
    test("1/7+100i/3", 10, 5, "2.7422#10+1.69#5i", Less, Greater);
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
        "1.0323e-30#10+0.250#5i",
        Greater,
        Less,
    );
    test("0", 10, 5, "0.0", Equal, Equal);
    test("1", 10, 5, "0.86621#10", Greater, Equal);
    test("-1", 10, 5, "-0.86621#10", Less, Equal);
    test("-1+i", 10, 5, "-1.1406#10+0.625#5i", Less, Greater);
    test("3", 10, 5, "1.4707#10", Less, Equal);
    test("-3", 10, 5, "-1.4707#10", Greater, Equal);
    test("-8", 10, 5, "-1.5703#10", Less, Equal);
    test("8/27", 10, 5, "0.29199#10", Less, Equal);
    test("-8/27", 10, 5, "-0.29199#10", Greater, Equal);
    test("i", 10, 5, "1.25#5i", Equal, Greater);
    test("-8i", 10, 5, "3.1406#10-2.62#5i", Less, Less);
    test("1/2+i/3", 10, 5, "0.50391#10+0.297#5i", Less, Less);
    test("-7/5-i/9", 10, 5, "-1.0898#10-0.0508#5i", Less, Greater);
    test("-2+2i", 10, 5, "-1.6855#10+0.250#5i", Less, Greater);
    test("3/4-i", 10, 5, "0.98926#10-0.781#5i", Less, Less);
    test("1/1000003+i/7", 10, 5, "1.0096e-6#10+0.141#5i", Less, Less);
}

#[test]
#[should_panic]
fn gudermannian_gaussian_rational_prec_round_fail_1() {
    let x = GaussianRational::from_str("1/3-19i/7").unwrap();
    ComplexFloat::gudermannian_gaussian_rational_prec_round(x, 0, 10, Floor, Floor);
}

#[test]
#[should_panic]
fn gudermannian_gaussian_rational_prec_round_ref_fail_1() {
    let x = GaussianRational::from_str("1/3-19i/7").unwrap();
    ComplexFloat::gudermannian_gaussian_rational_prec_round_ref(&x, 0, 10, Floor, Floor);
}

#[test]
#[should_panic]
fn gudermannian_gaussian_rational_prec_round_fail_2() {
    let x = GaussianRational::from_str("1/3-19i/7").unwrap();
    ComplexFloat::gudermannian_gaussian_rational_prec_round(x, 10, 0, Floor, Floor);
}

#[test]
#[should_panic]
fn gudermannian_gaussian_rational_prec_round_ref_fail_2() {
    let x = GaussianRational::from_str("1/3-19i/7").unwrap();
    ComplexFloat::gudermannian_gaussian_rational_prec_round_ref(&x, 10, 0, Floor, Floor);
}

#[test]
#[should_panic]
fn gudermannian_gaussian_rational_prec_round_fail_3() {
    let x = GaussianRational::from_str("1/3-19i/7").unwrap();
    ComplexFloat::gudermannian_gaussian_rational_prec_round(x, 5, 5, Exact, Floor);
}

#[test]
#[should_panic]
fn gudermannian_gaussian_rational_prec_round_ref_fail_3() {
    let x = GaussianRational::from_str("1/3-19i/7").unwrap();
    ComplexFloat::gudermannian_gaussian_rational_prec_round_ref(&x, 5, 5, Exact, Floor);
}

#[test]
#[should_panic]
fn gudermannian_gaussian_rational_prec_round_fail_4() {
    let x = GaussianRational::from_str("1/3-19i/7").unwrap();
    ComplexFloat::gudermannian_gaussian_rational_prec_round(x, 5, 5, Floor, Exact);
}

#[test]
#[should_panic]
fn gudermannian_gaussian_rational_prec_round_ref_fail_4() {
    let x = GaussianRational::from_str("1/3-19i/7").unwrap();
    ComplexFloat::gudermannian_gaussian_rational_prec_round_ref(&x, 5, 5, Floor, Exact);
}

#[test]
#[should_panic]
fn gudermannian_gaussian_rational_prec_fail_1() {
    let x = GaussianRational::from_str("1/3-19i/7").unwrap();
    ComplexFloat::gudermannian_gaussian_rational_prec(x, 0, 10);
}

#[test]
#[should_panic]
fn gudermannian_gaussian_rational_prec_ref_fail_1() {
    let x = GaussianRational::from_str("1/3-19i/7").unwrap();
    ComplexFloat::gudermannian_gaussian_rational_prec_ref(&x, 0, 10);
}

#[test]
#[should_panic]
fn gudermannian_gaussian_rational_prec_fail_2() {
    let x = GaussianRational::from_str("1/3-19i/7").unwrap();
    ComplexFloat::gudermannian_gaussian_rational_prec(x, 10, 0);
}

#[test]
#[should_panic]
fn gudermannian_gaussian_rational_prec_ref_fail_2() {
    let x = GaussianRational::from_str("1/3-19i/7").unwrap();
    ComplexFloat::gudermannian_gaussian_rational_prec_ref(&x, 10, 0);
}

#[allow(clippy::needless_pass_by_value)]
fn gudermannian_gaussian_rational_prec_round_helper(
    (x, prec_re, prec_im, rm_re, rm_im): (GaussianRational, u64, u64, RoundingMode, RoundingMode),
) {
    let (z, o_re, o_im) = ComplexFloat::gudermannian_gaussian_rational_prec_round_ref(
        &x, prec_re, prec_im, rm_re, rm_im,
    );
    assert!(z.is_valid());
    let (z_alt, o_re_alt, o_im_alt) = ComplexFloat::gudermannian_gaussian_rational_prec_round(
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
        let (z_alt, o_re_alt, o_im_alt) = ComplexFloat::gudermannian_gaussian_rational_prec_round(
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
        let (z_alt, o_re_alt, o_im_alt) = ComplexFloat::gudermannian_gaussian_rational_prec_round(
            -&x, prec_re, prec_im, -rm_re, -rm_im,
        );
        assert_eq!(z_alt, -&z);
        assert_eq!(o_re_alt, o_re.reverse());
        assert_eq!(o_im_alt, o_im.reverse());
    }
    // - the parts of the inverse function are exchanged, if those of x are
    let y = GaussianRational::from_real_and_imaginary(x.imaginary(), x.real());
    let (y, o_im_alt, o_re_alt) =
        ComplexFloat::inverse_gudermannian_gaussian_rational_prec_round_ref(
            &y, prec_im, prec_re, rm_im, rm_re,
        );
    let z_alt = ComplexFloat {
        real: y.imaginary,
        imaginary: y.real,
    };
    assert_eq!(z_alt, z);
    assert_eq!(o_re_alt, o_re);
    assert_eq!(o_im_alt, o_im);
    if x.is_real() {
        // - agrees with the real function on the real axis
        let (y, o) = Float::gudermannian_rational_prec_round(x.real(), prec_re, rm_re);
        assert_eq!(z.real, y);
        assert_eq!(o_re, o);
        assert_eq!(z.imaginary, 0u32);
        assert_eq!(o_im, Equal);
    }
    if let Ok(y) = ComplexFloat::try_from(&x) {
        // - agrees with the function of a `ComplexFloat`, if x can be converted to one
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
        ComplexFloat::gudermannian_gaussian_rational_prec_ref(&x, prec_re, prec_im);
    assert!(z.is_valid());
    let (z_alt, o_re_alt, o_im_alt) =
        ComplexFloat::gudermannian_gaussian_rational_prec(x.clone(), prec_re, prec_im);
    assert_eq!(
        ComparableComplexFloatRef(&z_alt),
        ComparableComplexFloatRef(&z)
    );
    assert_eq!(o_re_alt, o_re);
    assert_eq!(o_im_alt, o_im);
    let (z_alt, o_re_alt, o_im_alt) = ComplexFloat::gudermannian_gaussian_rational_prec_round_ref(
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
fn gudermannian_gaussian_rational_prec_properties() {
    gaussian_rational_part_precs_gen().test_properties(gudermannian_gaussian_rational_prec_helper);
}
