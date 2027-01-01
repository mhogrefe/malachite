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
    gaussian_rational_part_precs_gen, gaussian_rational_wright_omega_part_precs_and_rms_gen,
};
use malachite_float::{ComparableComplexFloatRef, ComplexFloat, Float};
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
            ComplexFloat::wright_omega_gaussian_rational_prec_round(
                x.clone(),
                prec_re,
                prec_im,
                rm_re,
                rm_im,
            ),
            ComplexFloat::wright_omega_gaussian_rational_prec_round_ref(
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
        "0.062#1-1.0#1i",
        Less,
        Greater,
    );
    test(
        "1/3-19i/7",
        1,
        1,
        Ceiling,
        Floor,
        "0.12#1-2.0#1i",
        Greater,
        Less,
    );
    test("1/3-19i/7", 1, 1, Down, Up, "0.062#1-2.0#1i", Less, Less);
    test(
        "1/3-19i/7",
        1,
        1,
        Up,
        Down,
        "0.12#1-1.0#1i",
        Greater,
        Greater,
    );
    test(
        "1/3-19i/7",
        1,
        1,
        Nearest,
        Nearest,
        "0.12#1-1.0#1i",
        Greater,
        Greater,
    );
    test(
        "1/3-19i/7",
        1,
        100,
        Floor,
        Ceiling,
        "0.062#1-1.2371135330425414180943870187987#100i",
        Less,
        Greater,
    );
    test(
        "1/3-19i/7",
        1,
        100,
        Ceiling,
        Floor,
        "0.12#1-1.2371135330425414180943870188003#100i",
        Greater,
        Less,
    );
    test(
        "1/3-19i/7",
        1,
        100,
        Down,
        Up,
        "0.062#1-1.2371135330425414180943870188003#100i",
        Less,
        Less,
    );
    test(
        "1/3-19i/7",
        1,
        100,
        Up,
        Down,
        "0.12#1-1.2371135330425414180943870187987#100i",
        Greater,
        Greater,
    );
    test(
        "1/3-19i/7",
        1,
        100,
        Nearest,
        Nearest,
        "0.12#1-1.2371135330425414180943870188003#100i",
        Greater,
        Less,
    );
    test(
        "1/3-19i/7",
        100,
        1,
        Floor,
        Ceiling,
        "0.11616330505300647705343270943228#100-1.0#1i",
        Less,
        Greater,
    );
    test(
        "1/3-19i/7",
        100,
        1,
        Ceiling,
        Floor,
        "0.11616330505300647705343270943238#100-2.0#1i",
        Greater,
        Less,
    );
    test(
        "1/3-19i/7",
        100,
        1,
        Down,
        Up,
        "0.11616330505300647705343270943228#100-2.0#1i",
        Less,
        Less,
    );
    test(
        "1/3-19i/7",
        100,
        1,
        Up,
        Down,
        "0.11616330505300647705343270943238#100-1.0#1i",
        Greater,
        Greater,
    );
    test(
        "1/3-19i/7",
        100,
        1,
        Nearest,
        Nearest,
        "0.11616330505300647705343270943238#100-1.0#1i",
        Greater,
        Greater,
    );
    test(
        "1/3-19i/7",
        20,
        53,
        Floor,
        Ceiling,
        "0.11616325#20-1.2371135330425413#53i",
        Less,
        Greater,
    );
    test(
        "1/3-19i/7",
        20,
        53,
        Ceiling,
        Floor,
        "0.11616337#20-1.2371135330425416#53i",
        Greater,
        Less,
    );
    test(
        "1/3-19i/7",
        20,
        53,
        Down,
        Up,
        "0.11616325#20-1.2371135330425416#53i",
        Less,
        Less,
    );
    test(
        "1/3-19i/7",
        20,
        53,
        Up,
        Down,
        "0.11616337#20-1.2371135330425413#53i",
        Greater,
        Greater,
    );
    test(
        "1/3-19i/7",
        20,
        53,
        Nearest,
        Nearest,
        "0.11616325#20-1.2371135330425413#53i",
        Less,
        Greater,
    );
    test("1/3", 10, 5, Nearest, Floor, "0.69629#10", Greater, Equal);
    test("1", 10, 5, Nearest, Floor, "1.0000#10", Equal, Equal);
    test(
        "1+i/3",
        10,
        5,
        Nearest,
        Floor,
        "0.99316#10+0.164#5i",
        Greater,
        Less,
    );
    test(
        "-1/3+i",
        10,
        5,
        Nearest,
        Floor,
        "0.37891#10+0.297#5i",
        Greater,
        Less,
    );
    test(
        "-1+22i/7",
        10,
        5,
        Nearest,
        Floor,
        "-1.0352#10+0.0352#5i",
        Greater,
        Less,
    );
    test(
        "-1-355i/113",
        10,
        5,
        Nearest,
        Floor,
        "-1.0000#10-0.000519#5i",
        Greater,
        Less,
    );
    test(
        "-1-22i/7",
        10,
        5,
        Nearest,
        Floor,
        "-1.0352#10-0.0371#5i",
        Greater,
        Less,
    );
    test(
        "100/3+i/7",
        10,
        5,
        Nearest,
        Floor,
        "29.938#10+0.133#5i",
        Greater,
        Less,
    );
    test(
        "-50/3+i/7",
        10,
        5,
        Nearest,
        Floor,
        "5.7160e-8#10+7.92e-9#5i",
        Less,
        Less,
    );
    test(
        "-2000/3-i/7",
        10,
        5,
        Nearest,
        Floor,
        "2.9211e-290#10-4.21e-291#5i",
        Less,
        Less,
    );
    test(
        "1/7+1000i/3",
        10,
        5,
        Nearest,
        Floor,
        "-5.6641#10+320.0#5i",
        Less,
        Less,
    );
    test(
        "-7+10i",
        10,
        5,
        Nearest,
        Floor,
        "-9.5000#10+7.50#5i",
        Less,
        Less,
    );
    test(
        "1000000000000000000000000000000000000000000/3+i/7",
        10,
        5,
        Nearest,
        Floor,
        "3.3348e41#10+0.141#5i",
        Greater,
        Less,
    );
    test(
        "1/3+1000000000000000000000000000000000000000000i/7",
        10,
        5,
        Nearest,
        Floor,
        "-94.375#10+1.42e41#5i",
        Greater,
        Less,
    );
    test("-10000000000/3", 10, 5, Nearest, Floor, "0.0", Less, Equal);
    test(
        "-10000000000/3+2i/7",
        10,
        5,
        Nearest,
        Floor,
        "0.0",
        Less,
        Less,
    );
    test(
        "-10000000000-11i/7",
        10,
        5,
        Nearest,
        Floor,
        "-0.0-2.38e-323228497#5i",
        Greater,
        Less,
    );
    test(
        "-10000000000/3+22i/7",
        10,
        5,
        Nearest,
        Floor,
        "-3.3345e9#10+0.00122#5i",
        Less,
        Less,
    );
    test("0", 10, 5, Nearest, Floor, "0.56738#10", Greater, Equal);
    test("1", 10, 5, Nearest, Floor, "1.0000#10", Equal, Equal);
    test("-1", 10, 5, Nearest, Floor, "0.27832#10", Less, Equal);
    test(
        "-1+i",
        10,
        5,
        Nearest,
        Floor,
        "0.21021#10+0.211#5i",
        Greater,
        Less,
    );
    test("3", 10, 5, Nearest, Floor, "2.2070#10", Less, Equal);
    test("-3", 10, 5, Nearest, Floor, "0.047485#10", Greater, Equal);
    test("-8", 10, 5, Nearest, Floor, "0.00033522#10", Less, Equal);
    test("8/27", 10, 5, Nearest, Floor, "0.68066#10", Less, Equal);
    test("-8/27", 10, 5, Nearest, Floor, "0.46631#10", Less, Equal);
    test(
        "i",
        10,
        5,
        Nearest,
        Floor,
        "0.49170#10+0.359#5i",
        Less,
        Less,
    );
    test(
        "-8i",
        10,
        5,
        Nearest,
        Floor,
        "-1.8574#10-6.25#5i",
        Greater,
        Less,
    );
    test(
        "1/2+i/3",
        10,
        5,
        Nearest,
        Floor,
        "0.75879#10+0.141#5i",
        Greater,
        Less,
    );
    test(
        "-7/5-i/9",
        10,
        5,
        Nearest,
        Floor,
        "0.20093#10-0.0195#5i",
        Greater,
        Less,
    );
    test(
        "-2+2i",
        10,
        5,
        Nearest,
        Floor,
        "-0.040894#10+0.133#5i",
        Less,
        Less,
    );
    test(
        "3/4-i",
        10,
        5,
        Nearest,
        Floor,
        "0.81250#10-0.484#5i",
        Greater,
        Less,
    );
    test(
        "1/1000003+i/7",
        10,
        5,
        Nearest,
        Floor,
        "0.56543#10+0.0508#5i",
        Less,
        Less,
    );
    test("1", 20, 20, Exact, Exact, "1.0000000#20", Equal, Equal);
}

#[test]
fn test_wright_omega_gaussian_rational_prec() {
    let test =
        |s, prec_re: u64, prec_im: u64, out: &str, o_re_out: Ordering, o_im_out: Ordering| {
            let x = GaussianRational::from_str(s).unwrap();
            for (z, o_re, o_im) in [
                ComplexFloat::wright_omega_gaussian_rational_prec(x.clone(), prec_re, prec_im),
                ComplexFloat::wright_omega_gaussian_rational_prec_ref(&x, prec_re, prec_im),
            ] {
                assert!(z.is_valid());
                assert_eq!(ComparableComplexFloatRef(&z).to_string(), out);
                assert_eq!(o_re, o_re_out);
                assert_eq!(o_im, o_im_out);
            }
        };
    test("1/3-19i/7", 1, 1, "0.12#1-1.0#1i", Greater, Greater);
    test(
        "1/3-19i/7",
        1,
        100,
        "0.12#1-1.2371135330425414180943870188003#100i",
        Greater,
        Less,
    );
    test(
        "1/3-19i/7",
        100,
        1,
        "0.11616330505300647705343270943238#100-1.0#1i",
        Greater,
        Greater,
    );
    test(
        "1/3-19i/7",
        20,
        53,
        "0.11616325#20-1.2371135330425413#53i",
        Less,
        Greater,
    );
    test("1/3", 10, 5, "0.69629#10", Greater, Equal);
    test("1", 10, 5, "1.0000#10", Equal, Equal);
    test("1+i/3", 10, 5, "0.99316#10+0.164#5i", Greater, Less);
    test("-1/3+i", 10, 5, "0.37891#10+0.312#5i", Greater, Greater);
    test("-1+22i/7", 10, 5, "-1.0352#10+0.0371#5i", Greater, Greater);
    test(
        "-1-355i/113",
        10,
        5,
        "-1.0000#10-0.000519#5i",
        Greater,
        Less,
    );
    test("-1-22i/7", 10, 5, "-1.0352#10-0.0371#5i", Greater, Less);
    test("100/3+i/7", 10, 5, "29.938#10+0.141#5i", Greater, Greater);
    test("-50/3+i/7", 10, 5, "5.7160e-8#10+8.38e-9#5i", Less, Greater);
    test(
        "-2000/3-i/7",
        10,
        5,
        "2.9211e-290#10-4.21e-291#5i",
        Less,
        Less,
    );
    test("1/7+1000i/3", 10, 5, "-5.6641#10+336.0#5i", Less, Greater);
    test("-7+10i", 10, 5, "-9.5000#10+7.50#5i", Less, Less);
    test(
        "1000000000000000000000000000000000000000000/3+i/7",
        10,
        5,
        "3.3348e41#10+0.141#5i",
        Greater,
        Less,
    );
    test(
        "1/3+1000000000000000000000000000000000000000000i/7",
        10,
        5,
        "-94.375#10+1.42e41#5i",
        Greater,
        Less,
    );
    test("-10000000000/3", 10, 5, "0.0", Less, Equal);
    test("-10000000000/3+2i/7", 10, 5, "0.0", Less, Less);
    test("-10000000000-11i/7", 10, 5, "-0.0-0.0i", Greater, Greater);
    test(
        "-10000000000/3+22i/7",
        10,
        5,
        "-3.3345e9#10+0.00128#5i",
        Less,
        Greater,
    );
    test("0", 10, 5, "0.56738#10", Greater, Equal);
    test("1", 10, 5, "1.0000#10", Equal, Equal);
    test("-1", 10, 5, "0.27832#10", Less, Equal);
    test("-1+i", 10, 5, "0.21021#10+0.211#5i", Greater, Less);
    test("3", 10, 5, "2.2070#10", Less, Equal);
    test("-3", 10, 5, "0.047485#10", Greater, Equal);
    test("-8", 10, 5, "0.00033522#10", Less, Equal);
    test("8/27", 10, 5, "0.68066#10", Less, Equal);
    test("-8/27", 10, 5, "0.46631#10", Less, Equal);
    test("i", 10, 5, "0.49170#10+0.359#5i", Less, Less);
    test("-8i", 10, 5, "-1.8574#10-6.25#5i", Greater, Less);
    test("1/2+i/3", 10, 5, "0.75879#10+0.148#5i", Greater, Greater);
    test("-7/5-i/9", 10, 5, "0.20093#10-0.0186#5i", Greater, Greater);
    test("-2+2i", 10, 5, "-0.040894#10+0.133#5i", Less, Less);
    test("3/4-i", 10, 5, "0.81250#10-0.469#5i", Greater, Greater);
    test("1/1000003+i/7", 10, 5, "0.56543#10+0.0508#5i", Less, Less);
}

#[test]
#[should_panic]
fn wright_omega_gaussian_rational_prec_round_fail_1() {
    let x = GaussianRational::from_str("1/3-19i/7").unwrap();
    ComplexFloat::wright_omega_gaussian_rational_prec_round(x, 0, 10, Floor, Floor);
}

#[test]
#[should_panic]
fn wright_omega_gaussian_rational_prec_round_ref_fail_1() {
    let x = GaussianRational::from_str("1/3-19i/7").unwrap();
    ComplexFloat::wright_omega_gaussian_rational_prec_round_ref(&x, 0, 10, Floor, Floor);
}

#[test]
#[should_panic]
fn wright_omega_gaussian_rational_prec_round_fail_2() {
    let x = GaussianRational::from_str("1/3-19i/7").unwrap();
    ComplexFloat::wright_omega_gaussian_rational_prec_round(x, 10, 0, Floor, Floor);
}

#[test]
#[should_panic]
fn wright_omega_gaussian_rational_prec_round_ref_fail_2() {
    let x = GaussianRational::from_str("1/3-19i/7").unwrap();
    ComplexFloat::wright_omega_gaussian_rational_prec_round_ref(&x, 10, 0, Floor, Floor);
}

#[test]
#[should_panic]
fn wright_omega_gaussian_rational_prec_round_fail_3() {
    let x = GaussianRational::from_str("1/3-19i/7").unwrap();
    ComplexFloat::wright_omega_gaussian_rational_prec_round(x, 5, 5, Exact, Floor);
}

#[test]
#[should_panic]
fn wright_omega_gaussian_rational_prec_round_ref_fail_3() {
    let x = GaussianRational::from_str("1/3-19i/7").unwrap();
    ComplexFloat::wright_omega_gaussian_rational_prec_round_ref(&x, 5, 5, Exact, Floor);
}

#[test]
#[should_panic]
fn wright_omega_gaussian_rational_prec_round_fail_4() {
    let x = GaussianRational::from_str("1/3-19i/7").unwrap();
    ComplexFloat::wright_omega_gaussian_rational_prec_round(x, 5, 5, Floor, Exact);
}

#[test]
#[should_panic]
fn wright_omega_gaussian_rational_prec_round_ref_fail_4() {
    let x = GaussianRational::from_str("1/3-19i/7").unwrap();
    ComplexFloat::wright_omega_gaussian_rational_prec_round_ref(&x, 5, 5, Floor, Exact);
}

#[test]
#[should_panic]
fn wright_omega_gaussian_rational_prec_fail_1() {
    let x = GaussianRational::from_str("1/3-19i/7").unwrap();
    ComplexFloat::wright_omega_gaussian_rational_prec(x, 0, 10);
}

#[test]
#[should_panic]
fn wright_omega_gaussian_rational_prec_ref_fail_1() {
    let x = GaussianRational::from_str("1/3-19i/7").unwrap();
    ComplexFloat::wright_omega_gaussian_rational_prec_ref(&x, 0, 10);
}

#[test]
#[should_panic]
fn wright_omega_gaussian_rational_prec_fail_2() {
    let x = GaussianRational::from_str("1/3-19i/7").unwrap();
    ComplexFloat::wright_omega_gaussian_rational_prec(x, 10, 0);
}

#[test]
#[should_panic]
fn wright_omega_gaussian_rational_prec_ref_fail_2() {
    let x = GaussianRational::from_str("1/3-19i/7").unwrap();
    ComplexFloat::wright_omega_gaussian_rational_prec_ref(&x, 10, 0);
}

#[allow(clippy::needless_pass_by_value)]
fn wright_omega_gaussian_rational_prec_round_helper(
    (x, prec_re, prec_im, rm_re, rm_im): (GaussianRational, u64, u64, RoundingMode, RoundingMode),
) {
    let (z, o_re, o_im) = ComplexFloat::wright_omega_gaussian_rational_prec_round_ref(
        &x, prec_re, prec_im, rm_re, rm_im,
    );
    assert!(z.is_valid());
    let (z_alt, o_re_alt, o_im_alt) = ComplexFloat::wright_omega_gaussian_rational_prec_round(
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
        let (z_alt, o_re_alt, o_im_alt) = ComplexFloat::wright_omega_gaussian_rational_prec_round(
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
        let (y, o) = Float::wright_omega_rational_prec_round(x.real(), prec_re, rm_re);
        assert_eq!(z.real, y);
        assert_eq!(o_re, o);
        assert_eq!(z.imaginary, 0u32);
        assert_eq!(o_im, Equal);
    }
    if let Ok(y) = ComplexFloat::try_from(&x) {
        // - agrees with the function of a `ComplexFloat`, if x can be converted to one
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
        ComplexFloat::wright_omega_gaussian_rational_prec_ref(&x, prec_re, prec_im);
    assert!(z.is_valid());
    let (z_alt, o_re_alt, o_im_alt) =
        ComplexFloat::wright_omega_gaussian_rational_prec(x.clone(), prec_re, prec_im);
    assert_eq!(
        ComparableComplexFloatRef(&z_alt),
        ComparableComplexFloatRef(&z)
    );
    assert_eq!(o_re_alt, o_re);
    assert_eq!(o_im_alt, o_im);
    let (z_alt, o_re_alt, o_im_alt) = ComplexFloat::wright_omega_gaussian_rational_prec_round_ref(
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
fn wright_omega_gaussian_rational_prec_properties() {
    gaussian_rational_part_precs_gen().test_properties(wright_omega_gaussian_rational_prec_helper);
}
