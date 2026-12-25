// Copyright © 2026 Mikhail Hogrefe
//
// This file is part of Malachite.
//
// Malachite is free software: you can redistribute it and/or modify it under the terms of the GNU
// Lesser General Public License (LGPL) as published by the Free Software Foundation; either version
// 3 of the License, or (at your option) any later version. See <https://www.gnu.org/licenses/>.

use core::str::FromStr;
use malachite_base::num::arithmetic::traits::Conjugate;
use malachite_base::num::conversion::traits::ExactFrom;
use malachite_base::rounding_modes::RoundingMode::{self, *};
use malachite_float::complex_big_exponent_float::ComparableComplexBigExponentFloatRef;
use malachite_float::test_util::generators::{
    rational_pair_part_precs_and_rms_gen_var_1, rational_pair_part_precs_and_rms_gen_var_2,
    rational_pair_part_precs_gen, rational_pair_period_part_precs_and_rms_gen,
    rational_pair_period_part_precs_gen,
};
use malachite_float::{BigExponentFloat, ComplexBigExponentFloat};
use malachite_q::Rational;
use std::cmp::Ordering::{self, *};

// Checks a part of the result by rounding a lower and an upper bound.
fn check_part(
    part: &BigExponentFloat,
    o: Ordering,
    (lower, o_lower): (BigExponentFloat, Ordering),
    (upper, o_upper): (BigExponentFloat, Ordering),
) {
    assert!(*part >= lower);
    assert!(*part <= upper);
    if lower == upper && o_lower == o_upper {
        assert_eq!(o, o_lower);
    }
}

// Bounds of r times a cosine or sine, rounded
fn bound(
    r: &Rational,
    trig: &dyn Fn(RoundingMode) -> BigExponentFloat,
    prec: u64,
    rm: RoundingMode,
    bound_rm: RoundingMode,
) -> (BigExponentFloat, Ordering) {
    let y = trig(if *r < 0u32 { -bound_rm } else { bound_rm });
    BigExponentFloat::from_rational_prec_round(r * Rational::exact_from(&y), prec, rm)
}

#[test]
fn test_from_polar_form_rational_prec_round() {
    let test = |r: &str,
                theta: &str,
                prec_re: u64,
                prec_im: u64,
                rm_re,
                rm_im,
                out: &str,
                o_re_out: Ordering,
                o_im_out: Ordering| {
        let r = Rational::from_str(r).unwrap();
        let theta = Rational::from_str(theta).unwrap();
        for (z, o_re, o_im) in [
            ComplexBigExponentFloat::from_polar_form_rational_prec_round_ref(
                &r, &theta, prec_re, prec_im, rm_re, rm_im,
            ),
            ComplexBigExponentFloat::from_polar_form_rational_prec_round(
                r, theta, prec_re, prec_im, rm_re, rm_im,
            ),
        ] {
            assert!(z.is_valid());
            assert_eq!(z.to_string(), out);
            assert_eq!(o_re, o_re_out);
            assert_eq!(o_im, o_im_out);
        }
    };
    test(
        "7/5", "2/3", 1, 1, Floor, Ceiling, "1.0+1.0i", Less, Greater,
    );
    test(
        "7/5",
        "2/3",
        1,
        1,
        Ceiling,
        Floor,
        "2.0+0.50i",
        Greater,
        Less,
    );
    test("7/5", "2/3", 1, 1, Down, Up, "1.0+1.0i", Less, Greater);
    test("7/5", "2/3", 1, 1, Up, Down, "2.0+0.50i", Greater, Less);
    test(
        "7/5", "2/3", 1, 1, Nearest, Nearest, "1.0+1.0i", Less, Greater,
    );
    test(
        "7/5",
        "2/3",
        1,
        100,
        Floor,
        Ceiling,
        "1.0+0.86571772429763181084984104709038i",
        Less,
        Greater,
    );
    test(
        "7/5",
        "2/3",
        1,
        100,
        Ceiling,
        Floor,
        "2.0+0.8657177242976318108498410470896i",
        Greater,
        Less,
    );
    test(
        "7/5",
        "2/3",
        1,
        100,
        Down,
        Up,
        "1.0+0.86571772429763181084984104709038i",
        Less,
        Greater,
    );
    test(
        "7/5",
        "2/3",
        1,
        100,
        Up,
        Down,
        "2.0+0.8657177242976318108498410470896i",
        Greater,
        Less,
    );
    test(
        "7/5",
        "2/3",
        1,
        100,
        Nearest,
        Nearest,
        "1.0+0.8657177242976318108498410470896i",
        Less,
        Less,
    );
    test(
        "7/5",
        "2/3",
        100,
        1,
        Floor,
        Ceiling,
        "1.100242165087727201013911991491+1.0i",
        Less,
        Greater,
    );
    test(
        "7/5",
        "2/3",
        100,
        1,
        Ceiling,
        Floor,
        "1.1002421650877272010139119914922+0.50i",
        Greater,
        Less,
    );
    test(
        "7/5",
        "2/3",
        100,
        1,
        Down,
        Up,
        "1.100242165087727201013911991491+1.0i",
        Less,
        Greater,
    );
    test(
        "7/5",
        "2/3",
        100,
        1,
        Up,
        Down,
        "1.1002421650877272010139119914922+0.50i",
        Greater,
        Less,
    );
    test(
        "7/5",
        "2/3",
        100,
        1,
        Nearest,
        Nearest,
        "1.1002421650877272010139119914922+1.0i",
        Greater,
        Greater,
    );
    test(
        "7/5",
        "2/3",
        20,
        53,
        Floor,
        Ceiling,
        "1.1002407+0.86571772429763183i",
        Less,
        Greater,
    );
    test(
        "7/5",
        "2/3",
        20,
        53,
        Ceiling,
        Floor,
        "1.100243+0.8657177242976317i",
        Greater,
        Less,
    );
    test(
        "7/5",
        "2/3",
        20,
        53,
        Down,
        Up,
        "1.1002407+0.86571772429763183i",
        Less,
        Greater,
    );
    test(
        "7/5",
        "2/3",
        20,
        53,
        Up,
        Down,
        "1.100243+0.8657177242976317i",
        Greater,
        Less,
    );
    test(
        "7/5",
        "2/3",
        20,
        53,
        Nearest,
        Nearest,
        "1.100243+0.86571772429763183i",
        Greater,
        Greater,
    );
    test("0", "0", 10, 5, Nearest, Floor, "0.0", Equal, Equal);
    test("0", "0", 10, 5, Ceiling, Nearest, "0.0", Equal, Equal);
    test("0", "-1/3", 10, 5, Nearest, Floor, "0.0", Equal, Equal);
    test("0", "-1/3", 10, 5, Ceiling, Nearest, "0.0", Equal, Equal);
    test("7/5", "0", 10, 5, Nearest, Floor, "1.4004", Greater, Equal);
    test(
        "7/5", "0", 10, 5, Ceiling, Nearest, "1.4004", Greater, Equal,
    );
    test("-7/5", "0", 10, 5, Nearest, Floor, "-1.4004", Less, Equal);
    test(
        "-7/5", "0", 10, 5, Ceiling, Nearest, "-1.398", Greater, Equal,
    );
    test("1/3", "0", 10, 5, Nearest, Floor, "0.33350", Greater, Equal);
    test(
        "1/3", "0", 10, 5, Ceiling, Nearest, "0.33350", Greater, Equal,
    );
    test(
        "-7/5",
        "2/3",
        10,
        5,
        Nearest,
        Floor,
        "-1.0996-0.88i",
        Greater,
        Less,
    );
    test(
        "-7/5",
        "2/3",
        10,
        5,
        Ceiling,
        Nearest,
        "-1.0996-0.88i",
        Greater,
        Less,
    );
    test(
        "7/5",
        "-2/3",
        10,
        5,
        Nearest,
        Floor,
        "1.0996-0.88i",
        Less,
        Less,
    );
    test(
        "7/5",
        "-2/3",
        10,
        5,
        Ceiling,
        Nearest,
        "1.102-0.88i",
        Greater,
        Less,
    );
    test(
        "2/3",
        "100",
        10,
        5,
        Nearest,
        Floor,
        "0.57520-0.344i",
        Greater,
        Less,
    );
    test(
        "2/3",
        "100",
        10,
        5,
        Ceiling,
        Nearest,
        "0.57520-0.344i",
        Greater,
        Less,
    );
    test(
        "1",
        "22/7",
        10,
        5,
        Nearest,
        Floor,
        "-1.0-0.00128i",
        Less,
        Less,
    );
    test(
        "1",
        "22/7",
        10,
        5,
        Ceiling,
        Nearest,
        "-0.99902-0.00128i",
        Greater,
        Less,
    );
    // - the angle is tiny, and r and r * theta are dyadic
    test(
        "3/2",
        "1/1099511627776",
        5,
        10,
        Floor,
        Ceiling,
        "1.44+1.4e-12i",
        Less,
        Greater,
    );
    test(
        "3/2",
        "1/1099511627776",
        5,
        10,
        Ceiling,
        Floor,
        "1.5+1.3625e-12i",
        Greater,
        Less,
    );
    test(
        "3/2",
        "1/1099511627776",
        5,
        10,
        Down,
        Up,
        "1.44+1.4e-12i",
        Less,
        Greater,
    );
    test(
        "3/2",
        "1/1099511627776",
        5,
        10,
        Up,
        Down,
        "1.5+1.3625e-12i",
        Greater,
        Less,
    );
    test(
        "3/2",
        "1/1099511627776",
        5,
        10,
        Nearest,
        Nearest,
        "1.5+1.4e-12i",
        Greater,
        Greater,
    );
    test(
        "-3",
        "-1/3298534883328",
        5,
        10,
        Floor,
        Ceiling,
        "-3.0+9.1e-13i",
        Less,
        Greater,
    );
    test(
        "-3",
        "-1/3298534883328",
        5,
        10,
        Ceiling,
        Floor,
        "-2.88+9.0861e-13i",
        Greater,
        Less,
    );
    test(
        "-3",
        "-1/3298534883328",
        5,
        10,
        Down,
        Up,
        "-2.88+9.1e-13i",
        Greater,
        Greater,
    );
    test(
        "-3",
        "-1/3298534883328",
        5,
        10,
        Up,
        Down,
        "-3.0+9.0861e-13i",
        Less,
        Less,
    );
    test(
        "-3",
        "-1/3298534883328",
        5,
        10,
        Nearest,
        Nearest,
        "-3.0+9.1e-13i",
        Less,
        Greater,
    );
    // - the angle is tiny, and r is dyadic, but r * theta is not
    test(
        "3/2",
        "1/100000000000000000000",
        5,
        10,
        Floor,
        Ceiling,
        "1.44+1.5008e-20i",
        Less,
        Greater,
    );
    test(
        "3/2",
        "1/100000000000000000000",
        5,
        10,
        Ceiling,
        Floor,
        "1.5+1.498e-20i",
        Greater,
        Less,
    );
    test(
        "3/2",
        "1/100000000000000000000",
        5,
        10,
        Down,
        Up,
        "1.44+1.5008e-20i",
        Less,
        Greater,
    );
    test(
        "3/2",
        "1/100000000000000000000",
        5,
        10,
        Up,
        Down,
        "1.5+1.498e-20i",
        Greater,
        Less,
    );
    test(
        "3/2",
        "1/100000000000000000000",
        5,
        10,
        Nearest,
        Nearest,
        "1.5+1.5008e-20i",
        Greater,
        Greater,
    );
    // - the angle is tiny, and r * theta is dyadic, but r is not
    test(
        "1/3",
        "3/1099511627776",
        5,
        10,
        Floor,
        Ceiling,
        "0.328+9.1e-13i",
        Less,
        Greater,
    );
    test(
        "1/3",
        "3/1099511627776",
        5,
        10,
        Ceiling,
        Floor,
        "0.344+9.0861e-13i",
        Greater,
        Less,
    );
    test(
        "1/3",
        "3/1099511627776",
        5,
        10,
        Down,
        Up,
        "0.328+9.1e-13i",
        Less,
        Greater,
    );
    test(
        "1/3",
        "3/1099511627776",
        5,
        10,
        Up,
        Down,
        "0.344+9.0861e-13i",
        Greater,
        Less,
    );
    test(
        "1/3",
        "3/1099511627776",
        5,
        10,
        Nearest,
        Nearest,
        "0.328+9.1e-13i",
        Less,
        Greater,
    );
    // - the angle is tiny, but r has too many bits for nudging: *g > -Integer::from(b + 1)
    test(
        "1329227995784915872903807060280344577/1329227995784915872903807060280344576",
        "1/1099511627776",
        5,
        10,
        Floor,
        Ceiling,
        "0.969+9.1e-13i",
        Less,
        Greater,
    );
    test(
        "1329227995784915872903807060280344577/1329227995784915872903807060280344576",
        "1/1099511627776",
        5,
        10,
        Ceiling,
        Floor,
        "1.0+9.0861e-13i",
        Greater,
        Less,
    );
    test(
        "1329227995784915872903807060280344577/1329227995784915872903807060280344576",
        "1/1099511627776",
        5,
        10,
        Down,
        Up,
        "0.969+9.1e-13i",
        Less,
        Greater,
    );
    test(
        "1329227995784915872903807060280344577/1329227995784915872903807060280344576",
        "1/1099511627776",
        5,
        10,
        Up,
        Down,
        "1.0+9.0861e-13i",
        Greater,
        Less,
    );
    test(
        "1329227995784915872903807060280344577/1329227995784915872903807060280344576",
        "1/1099511627776",
        5,
        10,
        Nearest,
        Nearest,
        "1.0+9.1e-13i",
        Greater,
        Greater,
    );
    // - the first approximations are not good enough
    test(
        "30000000000000000000000000000000000000001/30000000000000000000000000000000000000000",
        "1/1099511627776",
        5,
        10,
        Floor,
        Ceiling,
        "0.969+9.1e-13i",
        Less,
        Greater,
    );
    test(
        "30000000000000000000000000000000000000001/30000000000000000000000000000000000000000",
        "1/1099511627776",
        5,
        10,
        Ceiling,
        Floor,
        "1.0+9.0861e-13i",
        Greater,
        Less,
    );
    test(
        "30000000000000000000000000000000000000001/30000000000000000000000000000000000000000",
        "1/1099511627776",
        5,
        10,
        Down,
        Up,
        "0.969+9.1e-13i",
        Less,
        Greater,
    );
    test(
        "30000000000000000000000000000000000000001/30000000000000000000000000000000000000000",
        "1/1099511627776",
        5,
        10,
        Up,
        Down,
        "1.0+9.0861e-13i",
        Greater,
        Less,
    );
    test(
        "30000000000000000000000000000000000000001/30000000000000000000000000000000000000000",
        "1/1099511627776",
        5,
        10,
        Nearest,
        Nearest,
        "1.0+9.1e-13i",
        Greater,
        Greater,
    );
    test(
        "30000000000000000000000000000000000000001/30000000000000000000000000000000000000000",
        "1/1099511627776",
        1,
        1,
        Floor,
        Ceiling,
        "0.50+9.1e-13i",
        Less,
        Greater,
    );
    test(
        "30000000000000000000000000000000000000001/30000000000000000000000000000000000000000",
        "1/1099511627776",
        1,
        1,
        Ceiling,
        Floor,
        "1.0+4.5e-13i",
        Greater,
        Less,
    );
    test(
        "30000000000000000000000000000000000000001/30000000000000000000000000000000000000000",
        "1/1099511627776",
        1,
        1,
        Down,
        Up,
        "0.50+9.1e-13i",
        Less,
        Greater,
    );
    test(
        "30000000000000000000000000000000000000001/30000000000000000000000000000000000000000",
        "1/1099511627776",
        1,
        1,
        Up,
        Down,
        "1.0+4.5e-13i",
        Greater,
        Less,
    );
    test(
        "30000000000000000000000000000000000000001/30000000000000000000000000000000000000000",
        "1/1099511627776",
        1,
        1,
        Nearest,
        Nearest,
        "1.0+9.1e-13i",
        Greater,
        Greater,
    );
}

#[test]
fn test_from_polar_form_rational_prec() {
    let test = |r: &str,
                theta: &str,
                prec_re: u64,
                prec_im: u64,
                out: &str,
                o_re_out: Ordering,
                o_im_out: Ordering| {
        let r = Rational::from_str(r).unwrap();
        let theta = Rational::from_str(theta).unwrap();
        for (z, o_re, o_im) in [
            ComplexBigExponentFloat::from_polar_form_rational_prec_ref(
                &r, &theta, prec_re, prec_im,
            ),
            ComplexBigExponentFloat::from_polar_form_rational_prec(r, theta, prec_re, prec_im),
        ] {
            assert!(z.is_valid());
            assert_eq!(z.to_string(), out);
            assert_eq!(o_re, o_re_out);
            assert_eq!(o_im, o_im_out);
        }
    };
    test("7/5", "2/3", 1, 1, "1.0+1.0i", Less, Greater);
    test(
        "7/5",
        "2/3",
        1,
        100,
        "1.0+0.8657177242976318108498410470896i",
        Less,
        Less,
    );
    test(
        "7/5",
        "2/3",
        100,
        1,
        "1.1002421650877272010139119914922+1.0i",
        Greater,
        Greater,
    );
    test(
        "7/5",
        "2/3",
        20,
        53,
        "1.100243+0.86571772429763183i",
        Greater,
        Greater,
    );
    test("0", "0", 10, 5, "0.0", Equal, Equal);
    test("0", "-1/3", 10, 5, "0.0", Equal, Equal);
    test("7/5", "0", 10, 5, "1.4004", Greater, Equal);
    test("-7/5", "0", 10, 5, "-1.4004", Less, Equal);
    test("1/3", "0", 10, 5, "0.33350", Greater, Equal);
    test("-7/5", "2/3", 10, 5, "-1.0996-0.88i", Greater, Less);
    test("7/5", "-2/3", 10, 5, "1.0996-0.88i", Less, Less);
    test("2/3", "100", 10, 5, "0.57520-0.344i", Greater, Less);
    test("1", "22/7", 10, 5, "-1.0-0.00128i", Less, Less);
    // - the angle is tiny, and r and r * theta are dyadic
    test(
        "3/2",
        "1/1099511627776",
        5,
        10,
        "1.5+1.4e-12i",
        Greater,
        Greater,
    );
    test(
        "-3",
        "-1/3298534883328",
        5,
        10,
        "-3.0+9.1e-13i",
        Less,
        Greater,
    );
    // - the angle is tiny, and r is dyadic, but r * theta is not
    test(
        "3/2",
        "1/100000000000000000000",
        5,
        10,
        "1.5+1.5008e-20i",
        Greater,
        Greater,
    );
    // - the angle is tiny, and r * theta is dyadic, but r is not
    test(
        "1/3",
        "3/1099511627776",
        5,
        10,
        "0.328+9.1e-13i",
        Less,
        Greater,
    );
    // - the angle is tiny, but r has too many bits for nudging: *g > -Integer::from(b + 1)
    test(
        "1329227995784915872903807060280344577/1329227995784915872903807060280344576",
        "1/1099511627776",
        5,
        10,
        "1.0+9.1e-13i",
        Greater,
        Greater,
    );
    // - the first approximations are not good enough
    test(
        "30000000000000000000000000000000000000001/30000000000000000000000000000000000000000",
        "1/1099511627776",
        5,
        10,
        "1.0+9.1e-13i",
        Greater,
        Greater,
    );
    test(
        "30000000000000000000000000000000000000001/30000000000000000000000000000000000000000",
        "1/1099511627776",
        1,
        1,
        "1.0+9.1e-13i",
        Greater,
        Greater,
    );
}

#[test]
fn test_from_polar_form_with_period_rational_prec_round() {
    let test = |r: &str,
                theta: &str,
                u: u64,
                prec_re: u64,
                prec_im: u64,
                rm_re,
                rm_im,
                out: &str,
                o_re_out: Ordering,
                o_im_out: Ordering| {
        let r = Rational::from_str(r).unwrap();
        let theta = Rational::from_str(theta).unwrap();
        for (z, o_re, o_im) in [
            ComplexBigExponentFloat::from_polar_form_with_period_rational_prec_round_ref(
                &r, &theta, u, prec_re, prec_im, rm_re, rm_im,
            ),
            ComplexBigExponentFloat::from_polar_form_with_period_rational_prec_round(
                r, theta, u, prec_re, prec_im, rm_re, rm_im,
            ),
        ] {
            assert!(z.is_valid());
            assert_eq!(z.to_string(), out);
            assert_eq!(o_re, o_re_out);
            assert_eq!(o_im, o_im_out);
        }
    };
    test(
        "7/5",
        "200/3",
        360,
        1,
        1,
        Floor,
        Ceiling,
        "0.50+2.0i",
        Less,
        Greater,
    );
    test(
        "7/5", "200/3", 360, 1, 1, Ceiling, Floor, "1.0+1.0i", Greater, Less,
    );
    test(
        "7/5",
        "200/3",
        360,
        1,
        1,
        Down,
        Up,
        "0.50+2.0i",
        Less,
        Greater,
    );
    test(
        "7/5", "200/3", 360, 1, 1, Up, Down, "1.0+1.0i", Greater, Less,
    );
    test(
        "7/5",
        "200/3",
        360,
        1,
        1,
        Nearest,
        Nearest,
        "0.50+1.0i",
        Less,
        Less,
    );
    test(
        "7/5",
        "200/3",
        360,
        1,
        100,
        Floor,
        Ceiling,
        "0.50+1.2855025496323836206625459814420i",
        Less,
        Greater,
    );
    test(
        "7/5",
        "200/3",
        360,
        1,
        100,
        Ceiling,
        Floor,
        "1.0+1.285502549632383620662545981440i",
        Greater,
        Less,
    );
    test(
        "7/5",
        "200/3",
        360,
        1,
        100,
        Down,
        Up,
        "0.50+1.2855025496323836206625459814420i",
        Less,
        Greater,
    );
    test(
        "7/5",
        "200/3",
        360,
        1,
        100,
        Up,
        Down,
        "1.0+1.285502549632383620662545981440i",
        Greater,
        Less,
    );
    test(
        "7/5",
        "200/3",
        360,
        1,
        100,
        Nearest,
        Nearest,
        "0.50+1.285502549632383620662545981440i",
        Less,
        Less,
    );
    test(
        "7/5",
        "200/3",
        360,
        100,
        1,
        Floor,
        Ceiling,
        "0.5545116724548195531744607482529+2.0i",
        Less,
        Greater,
    );
    test(
        "7/5",
        "200/3",
        360,
        100,
        1,
        Ceiling,
        Floor,
        "0.55451167245481955317446074825365+1.0i",
        Greater,
        Less,
    );
    test(
        "7/5",
        "200/3",
        360,
        100,
        1,
        Down,
        Up,
        "0.5545116724548195531744607482529+2.0i",
        Less,
        Greater,
    );
    test(
        "7/5",
        "200/3",
        360,
        100,
        1,
        Up,
        Down,
        "0.55451167245481955317446074825365+1.0i",
        Greater,
        Less,
    );
    test(
        "7/5",
        "200/3",
        360,
        100,
        1,
        Nearest,
        Nearest,
        "0.55451167245481955317446074825365+1.0i",
        Greater,
        Less,
    );
    test(
        "7/5",
        "200/3",
        360,
        20,
        53,
        Floor,
        Ceiling,
        "0.55451107+1.2855025496323838i",
        Less,
        Greater,
    );
    test(
        "7/5",
        "200/3",
        360,
        20,
        53,
        Ceiling,
        Floor,
        "0.5545120+1.2855025496323835i",
        Greater,
        Less,
    );
    test(
        "7/5",
        "200/3",
        360,
        20,
        53,
        Down,
        Up,
        "0.55451107+1.2855025496323838i",
        Less,
        Greater,
    );
    test(
        "7/5",
        "200/3",
        360,
        20,
        53,
        Up,
        Down,
        "0.5545120+1.2855025496323835i",
        Greater,
        Less,
    );
    test(
        "7/5",
        "200/3",
        360,
        20,
        53,
        Nearest,
        Nearest,
        "0.5545120+1.2855025496323835i",
        Greater,
        Less,
    );
    test(
        "2/3", "0", 360, 10, 5, Nearest, Floor, "0.66699", Greater, Equal,
    );
    test(
        "2/3", "0", 360, 10, 5, Ceiling, Nearest, "0.66699", Greater, Equal,
    );
    test(
        "2/3",
        "30",
        360,
        10,
        5,
        Nearest,
        Floor,
        "0.57715+0.328i",
        Less,
        Less,
    );
    test(
        "2/3",
        "30",
        360,
        10,
        5,
        Ceiling,
        Nearest,
        "0.578+0.328i",
        Greater,
        Less,
    );
    test(
        "2/3",
        "45",
        360,
        10,
        5,
        Nearest,
        Floor,
        "0.47119+0.469i",
        Less,
        Less,
    );
    test(
        "2/3",
        "45",
        360,
        10,
        5,
        Ceiling,
        Nearest,
        "0.4717+0.469i",
        Greater,
        Less,
    );
    test(
        "2/3",
        "60",
        360,
        10,
        5,
        Nearest,
        Floor,
        "0.33350+0.562i",
        Greater,
        Less,
    );
    test(
        "2/3",
        "60",
        360,
        10,
        5,
        Ceiling,
        Nearest,
        "0.33350+0.562i",
        Greater,
        Less,
    );
    test(
        "2/3", "90", 360, 10, 5, Nearest, Floor, "0.656i", Equal, Less,
    );
    test(
        "2/3", "90", 360, 10, 5, Ceiling, Nearest, "0.656i", Equal, Less,
    );
    test(
        "2/3",
        "120",
        360,
        10,
        5,
        Nearest,
        Floor,
        "-0.33350+0.562i",
        Less,
        Less,
    );
    test(
        "2/3",
        "120",
        360,
        10,
        5,
        Ceiling,
        Nearest,
        "-0.3330+0.562i",
        Greater,
        Less,
    );
    test(
        "2/3",
        "135",
        360,
        10,
        5,
        Nearest,
        Floor,
        "-0.47119+0.469i",
        Greater,
        Less,
    );
    test(
        "2/3",
        "135",
        360,
        10,
        5,
        Ceiling,
        Nearest,
        "-0.47119+0.469i",
        Greater,
        Less,
    );
    test(
        "2/3", "180", 360, 10, 5, Nearest, Floor, "-0.66699", Less, Equal,
    );
    test(
        "2/3", "180", 360, 10, 5, Ceiling, Nearest, "-0.6660", Greater, Equal,
    );
    test(
        "2/3", "270", 360, 10, 5, Nearest, Floor, "-0.688i", Equal, Less,
    );
    test(
        "2/3", "270", 360, 10, 5, Ceiling, Nearest, "-0.656i", Equal, Greater,
    );
    test(
        "2/3", "360", 360, 10, 5, Nearest, Floor, "0.66699", Greater, Equal,
    );
    test(
        "2/3", "360", 360, 10, 5, Ceiling, Nearest, "0.66699", Greater, Equal,
    );
    test(
        "2/3", "-90", 360, 10, 5, Nearest, Floor, "-0.688i", Equal, Less,
    );
    test(
        "2/3", "-90", 360, 10, 5, Ceiling, Nearest, "-0.656i", Equal, Greater,
    );
    test(
        "2/3", "-180", 360, 10, 5, Nearest, Floor, "-0.66699", Less, Equal,
    );
    test(
        "2/3", "-180", 360, 10, 5, Ceiling, Nearest, "-0.6660", Greater, Equal,
    );
    test(
        "2/3",
        "1000/3",
        360,
        10,
        5,
        Nearest,
        Floor,
        "0.5957-0.31i",
        Less,
        Less,
    );
    test(
        "2/3",
        "1000/3",
        360,
        10,
        5,
        Ceiling,
        Nearest,
        "0.59668-0.297i",
        Greater,
        Greater,
    );
    test(
        "-2/3", "90", 360, 10, 5, Nearest, Floor, "-0.688i", Equal, Less,
    );
    test(
        "-2/3", "90", 360, 10, 5, Ceiling, Nearest, "-0.656i", Equal, Greater,
    );
    test(
        "-2/3", "180", 360, 10, 5, Nearest, Floor, "0.66699", Greater, Equal,
    );
    test(
        "-2/3", "180", 360, 10, 5, Ceiling, Nearest, "0.66699", Greater, Equal,
    );
    test(
        "-2/3", "-90", 360, 10, 5, Nearest, Floor, "0.656i", Equal, Less,
    );
    test(
        "-2/3", "-90", 360, 10, 5, Ceiling, Nearest, "0.656i", Equal, Less,
    );
    test(
        "-2/3",
        "-60",
        360,
        10,
        5,
        Nearest,
        Floor,
        "-0.33350+0.562i",
        Less,
        Less,
    );
    test(
        "-2/3",
        "-60",
        360,
        10,
        5,
        Ceiling,
        Nearest,
        "-0.3330+0.562i",
        Greater,
        Less,
    );
    test(
        "7/5",
        "200/3",
        0,
        10,
        5,
        Nearest,
        Floor,
        "NaN+NaN*i",
        Equal,
        Equal,
    );
    test("0", "1", 0, 10, 5, Nearest, Floor, "0.0", Equal, Equal);
    test(
        "7/5",
        "200/3",
        1,
        10,
        5,
        Nearest,
        Floor,
        "-0.70020-1.2i",
        Less,
        Less,
    );
    test("0", "1", 1, 10, 5, Nearest, Floor, "0.0", Equal, Equal);
    test(
        "7/5",
        "200/3",
        3,
        10,
        5,
        Nearest,
        Floor,
        "0.2432+1.38i",
        Greater,
        Less,
    );
    test("0", "1", 3, 10, 5, Nearest, Floor, "0.0", Equal, Equal);
    test(
        "7/5",
        "200/3",
        18446744073709551615,
        10,
        5,
        Nearest,
        Floor,
        "1.4004+3.12e-17i",
        Greater,
        Less,
    );
    test(
        "0",
        "1",
        18446744073709551615,
        10,
        5,
        Nearest,
        Floor,
        "0.0",
        Equal,
        Equal,
    );
    // - the angle is tiny
    test(
        "3/2",
        "1/1099511627776",
        360,
        5,
        10,
        Floor,
        Ceiling,
        "1.44+2.381e-14i",
        Less,
        Greater,
    );
    test(
        "3/2",
        "1/1099511627776",
        360,
        5,
        10,
        Ceiling,
        Floor,
        "1.5+2.3787e-14i",
        Greater,
        Less,
    );
    test(
        "3/2",
        "1/1099511627776",
        360,
        5,
        10,
        Down,
        Up,
        "1.44+2.381e-14i",
        Less,
        Greater,
    );
    test(
        "3/2",
        "1/1099511627776",
        360,
        5,
        10,
        Up,
        Down,
        "1.5+2.3787e-14i",
        Greater,
        Less,
    );
    test(
        "3/2",
        "1/1099511627776",
        360,
        5,
        10,
        Nearest,
        Nearest,
        "1.5+2.381e-14i",
        Greater,
        Greater,
    );
    test(
        "1/3",
        "-1/3298534883328",
        360,
        5,
        10,
        Floor,
        Ceiling,
        "0.328-1.762e-15i",
        Less,
        Greater,
    );
    test(
        "1/3",
        "-1/3298534883328",
        360,
        5,
        10,
        Ceiling,
        Floor,
        "0.344-1.7642e-15i",
        Greater,
        Less,
    );
    test(
        "1/3",
        "-1/3298534883328",
        360,
        5,
        10,
        Down,
        Up,
        "0.328-1.7642e-15i",
        Less,
        Less,
    );
    test(
        "1/3",
        "-1/3298534883328",
        360,
        5,
        10,
        Up,
        Down,
        "0.344-1.762e-15i",
        Greater,
        Greater,
    );
    test(
        "1/3",
        "-1/3298534883328",
        360,
        5,
        10,
        Nearest,
        Nearest,
        "0.328-1.7642e-15i",
        Less,
        Less,
    );
    test(
        "2",
        "60",
        360,
        1,
        20,
        Exact,
        Nearest,
        "1.0+1.7320499i",
        Equal,
        Less,
    );
}

#[test]
fn test_from_polar_form_with_period_rational_prec() {
    let test = |r: &str,
                theta: &str,
                u: u64,
                prec_re: u64,
                prec_im: u64,
                out: &str,
                o_re_out: Ordering,
                o_im_out: Ordering| {
        let r = Rational::from_str(r).unwrap();
        let theta = Rational::from_str(theta).unwrap();
        for (z, o_re, o_im) in [
            ComplexBigExponentFloat::from_polar_form_with_period_rational_prec_ref(
                &r, &theta, u, prec_re, prec_im,
            ),
            ComplexBigExponentFloat::from_polar_form_with_period_rational_prec(
                r, theta, u, prec_re, prec_im,
            ),
        ] {
            assert!(z.is_valid());
            assert_eq!(z.to_string(), out);
            assert_eq!(o_re, o_re_out);
            assert_eq!(o_im, o_im_out);
        }
    };
    test("7/5", "200/3", 360, 1, 1, "0.50+1.0i", Less, Less);
    test(
        "7/5",
        "200/3",
        360,
        1,
        100,
        "0.50+1.285502549632383620662545981440i",
        Less,
        Less,
    );
    test(
        "7/5",
        "200/3",
        360,
        100,
        1,
        "0.55451167245481955317446074825365+1.0i",
        Greater,
        Less,
    );
    test(
        "7/5",
        "200/3",
        360,
        20,
        53,
        "0.5545120+1.2855025496323835i",
        Greater,
        Less,
    );
    test("2/3", "0", 360, 10, 5, "0.66699", Greater, Equal);
    test("2/3", "30", 360, 10, 5, "0.57715+0.328i", Less, Less);
    test("2/3", "45", 360, 10, 5, "0.47119+0.469i", Less, Less);
    test("2/3", "60", 360, 10, 5, "0.33350+0.562i", Greater, Less);
    test("2/3", "90", 360, 10, 5, "0.656i", Equal, Less);
    test("2/3", "120", 360, 10, 5, "-0.33350+0.562i", Less, Less);
    test("2/3", "135", 360, 10, 5, "-0.47119+0.469i", Greater, Less);
    test("2/3", "180", 360, 10, 5, "-0.66699", Less, Equal);
    test("2/3", "270", 360, 10, 5, "-0.656i", Equal, Greater);
    test("2/3", "360", 360, 10, 5, "0.66699", Greater, Equal);
    test("2/3", "-90", 360, 10, 5, "-0.656i", Equal, Greater);
    test("2/3", "-180", 360, 10, 5, "-0.66699", Less, Equal);
    test("2/3", "1000/3", 360, 10, 5, "0.5957-0.297i", Less, Greater);
    test("-2/3", "90", 360, 10, 5, "-0.656i", Equal, Greater);
    test("-2/3", "180", 360, 10, 5, "0.66699", Greater, Equal);
    test("-2/3", "-90", 360, 10, 5, "0.656i", Equal, Less);
    test("-2/3", "-60", 360, 10, 5, "-0.33350+0.562i", Less, Less);
    test("7/5", "200/3", 0, 10, 5, "NaN+NaN*i", Equal, Equal);
    test("0", "1", 0, 10, 5, "0.0", Equal, Equal);
    test("7/5", "200/3", 1, 10, 5, "-0.70020-1.19i", Less, Greater);
    test("0", "1", 1, 10, 5, "0.0", Equal, Equal);
    test("7/5", "200/3", 3, 10, 5, "0.2432+1.38i", Greater, Less);
    test("0", "1", 3, 10, 5, "0.0", Equal, Equal);
    test(
        "7/5",
        "200/3",
        18446744073709551615,
        10,
        5,
        "1.4004+3.12e-17i",
        Greater,
        Less,
    );
    test("0", "1", 18446744073709551615, 10, 5, "0.0", Equal, Equal);
    // - the angle is tiny
    test(
        "3/2",
        "1/1099511627776",
        360,
        5,
        10,
        "1.5+2.381e-14i",
        Greater,
        Greater,
    );
    test(
        "1/3",
        "-1/3298534883328",
        360,
        5,
        10,
        "0.328-1.7642e-15i",
        Less,
        Less,
    );
}

#[test]
fn test_from_polar_form_pi_rational_prec_round() {
    let test = |r: &str,
                theta: &str,
                prec_re: u64,
                prec_im: u64,
                rm_re,
                rm_im,
                out: &str,
                o_re_out: Ordering,
                o_im_out: Ordering| {
        let r = Rational::from_str(r).unwrap();
        let theta = Rational::from_str(theta).unwrap();
        for (z, o_re, o_im) in [
            ComplexBigExponentFloat::from_polar_form_pi_rational_prec_round_ref(
                &r, &theta, prec_re, prec_im, rm_re, rm_im,
            ),
            ComplexBigExponentFloat::from_polar_form_pi_rational_prec_round(
                r, theta, prec_re, prec_im, rm_re, rm_im,
            ),
        ] {
            assert!(z.is_valid());
            assert_eq!(z.to_string(), out);
            assert_eq!(o_re, o_re_out);
            assert_eq!(o_im, o_im_out);
        }
    };
    test(
        "7/5",
        "2/7",
        1,
        1,
        Floor,
        Ceiling,
        "0.50+2.0i",
        Less,
        Greater,
    );
    test(
        "7/5", "2/7", 1, 1, Ceiling, Floor, "1.0+1.0i", Greater, Less,
    );
    test("7/5", "2/7", 1, 1, Down, Up, "0.50+2.0i", Less, Greater);
    test("7/5", "2/7", 1, 1, Up, Down, "1.0+1.0i", Greater, Less);
    test(
        "7/5", "2/7", 1, 1, Nearest, Nearest, "1.0+1.0i", Greater, Less,
    );
    test(
        "7/5",
        "2/7",
        1,
        100,
        Floor,
        Ceiling,
        "0.50+1.094564075455241732191822337344i",
        Less,
        Greater,
    );
    test(
        "7/5",
        "2/7",
        1,
        100,
        Ceiling,
        Floor,
        "1.0+1.0945640754552417321918223373425i",
        Greater,
        Less,
    );
    test(
        "7/5",
        "2/7",
        1,
        100,
        Down,
        Up,
        "0.50+1.094564075455241732191822337344i",
        Less,
        Greater,
    );
    test(
        "7/5",
        "2/7",
        1,
        100,
        Up,
        Down,
        "1.0+1.0945640754552417321918223373425i",
        Greater,
        Less,
    );
    test(
        "7/5",
        "2/7",
        1,
        100,
        Nearest,
        Nearest,
        "1.0+1.094564075455241732191822337344i",
        Greater,
        Greater,
    );
    test(
        "7/5",
        "2/7",
        100,
        1,
        Floor,
        Ceiling,
        "0.87288572260222694273500683760577+2.0i",
        Less,
        Greater,
    );
    test(
        "7/5",
        "2/7",
        100,
        1,
        Ceiling,
        Floor,
        "0.8728857226022269427350068376066+1.0i",
        Greater,
        Less,
    );
    test(
        "7/5",
        "2/7",
        100,
        1,
        Down,
        Up,
        "0.87288572260222694273500683760577+2.0i",
        Less,
        Greater,
    );
    test(
        "7/5",
        "2/7",
        100,
        1,
        Up,
        Down,
        "0.8728857226022269427350068376066+1.0i",
        Greater,
        Less,
    );
    test(
        "7/5",
        "2/7",
        100,
        1,
        Nearest,
        Nearest,
        "0.87288572260222694273500683760577+1.0i",
        Less,
        Less,
    );
    test(
        "7/5",
        "2/7",
        20,
        53,
        Floor,
        Ceiling,
        "0.87288570+1.0945640754552419i",
        Less,
        Greater,
    );
    test(
        "7/5",
        "2/7",
        20,
        53,
        Ceiling,
        Floor,
        "0.8728867+1.0945640754552417i",
        Greater,
        Less,
    );
    test(
        "7/5",
        "2/7",
        20,
        53,
        Down,
        Up,
        "0.87288570+1.0945640754552419i",
        Less,
        Greater,
    );
    test(
        "7/5",
        "2/7",
        20,
        53,
        Up,
        Down,
        "0.8728867+1.0945640754552417i",
        Greater,
        Less,
    );
    test(
        "7/5",
        "2/7",
        20,
        53,
        Nearest,
        Nearest,
        "0.87288570+1.0945640754552417i",
        Less,
        Less,
    );
    test("2/3", "0", 10, 5, Nearest, Floor, "0.66699", Greater, Equal);
    test(
        "2/3", "0", 10, 5, Ceiling, Nearest, "0.66699", Greater, Equal,
    );
    test(
        "2/3",
        "1/6",
        10,
        5,
        Nearest,
        Floor,
        "0.57715+0.328i",
        Less,
        Less,
    );
    test(
        "2/3",
        "1/6",
        10,
        5,
        Ceiling,
        Nearest,
        "0.578+0.328i",
        Greater,
        Less,
    );
    test(
        "2/3",
        "1/4",
        10,
        5,
        Nearest,
        Floor,
        "0.47119+0.469i",
        Less,
        Less,
    );
    test(
        "2/3",
        "1/4",
        10,
        5,
        Ceiling,
        Nearest,
        "0.4717+0.469i",
        Greater,
        Less,
    );
    test(
        "2/3",
        "1/3",
        10,
        5,
        Nearest,
        Floor,
        "0.33350+0.562i",
        Greater,
        Less,
    );
    test(
        "2/3",
        "1/3",
        10,
        5,
        Ceiling,
        Nearest,
        "0.33350+0.562i",
        Greater,
        Less,
    );
    test("2/3", "1/2", 10, 5, Nearest, Floor, "0.656i", Equal, Less);
    test("2/3", "1/2", 10, 5, Ceiling, Nearest, "0.656i", Equal, Less);
    test(
        "2/3",
        "2/3",
        10,
        5,
        Nearest,
        Floor,
        "-0.33350+0.562i",
        Less,
        Less,
    );
    test(
        "2/3",
        "2/3",
        10,
        5,
        Ceiling,
        Nearest,
        "-0.3330+0.562i",
        Greater,
        Less,
    );
    test("2/3", "1", 10, 5, Nearest, Floor, "-0.66699", Less, Equal);
    test(
        "2/3", "1", 10, 5, Ceiling, Nearest, "-0.6660", Greater, Equal,
    );
    test("2/3", "3/2", 10, 5, Nearest, Floor, "-0.688i", Equal, Less);
    test(
        "2/3", "3/2", 10, 5, Ceiling, Nearest, "-0.656i", Equal, Greater,
    );
    test("2/3", "2", 10, 5, Nearest, Floor, "0.66699", Greater, Equal);
    test(
        "2/3", "2", 10, 5, Ceiling, Nearest, "0.66699", Greater, Equal,
    );
    test("2/3", "-1/2", 10, 5, Nearest, Floor, "-0.688i", Equal, Less);
    test(
        "2/3", "-1/2", 10, 5, Ceiling, Nearest, "-0.656i", Equal, Greater,
    );
    test("2/3", "-1", 10, 5, Nearest, Floor, "-0.66699", Less, Equal);
    test(
        "2/3", "-1", 10, 5, Ceiling, Nearest, "-0.6660", Greater, Equal,
    );
    test(
        "2/3",
        "1/7",
        10,
        5,
        Nearest,
        Floor,
        "0.60059+0.281i",
        Less,
        Less,
    );
    test(
        "2/3",
        "1/7",
        10,
        5,
        Ceiling,
        Nearest,
        "0.6016+0.297i",
        Greater,
        Greater,
    );
    test("-2/3", "1/2", 10, 5, Nearest, Floor, "-0.688i", Equal, Less);
    test(
        "-2/3", "1/2", 10, 5, Ceiling, Nearest, "-0.656i", Equal, Greater,
    );
    test(
        "-2/3", "1", 10, 5, Nearest, Floor, "0.66699", Greater, Equal,
    );
    test(
        "-2/3", "1", 10, 5, Ceiling, Nearest, "0.66699", Greater, Equal,
    );
    test("-2/3", "-1/2", 10, 5, Nearest, Floor, "0.656i", Equal, Less);
    test(
        "-2/3", "-1/2", 10, 5, Ceiling, Nearest, "0.656i", Equal, Less,
    );
    // - the angle is tiny
    test(
        "3/2",
        "1/1099511627776",
        5,
        10,
        Floor,
        Ceiling,
        "1.44+4.292e-12i",
        Less,
        Greater,
    );
    test(
        "3/2",
        "1/1099511627776",
        5,
        10,
        Ceiling,
        Floor,
        "1.5+4.2846e-12i",
        Greater,
        Less,
    );
    test(
        "3/2",
        "1/1099511627776",
        5,
        10,
        Down,
        Up,
        "1.44+4.292e-12i",
        Less,
        Greater,
    );
    test(
        "3/2",
        "1/1099511627776",
        5,
        10,
        Up,
        Down,
        "1.5+4.2846e-12i",
        Greater,
        Less,
    );
    test(
        "3/2",
        "1/1099511627776",
        5,
        10,
        Nearest,
        Nearest,
        "1.5+4.2846e-12i",
        Greater,
        Less,
    );
    test(
        "1/3",
        "-1/3298534883328",
        5,
        10,
        Floor,
        Ceiling,
        "0.328-3.171e-13i",
        Less,
        Greater,
    );
    test(
        "1/3",
        "-1/3298534883328",
        5,
        10,
        Ceiling,
        Floor,
        "0.344-3.1752e-13i",
        Greater,
        Less,
    );
    test(
        "1/3",
        "-1/3298534883328",
        5,
        10,
        Down,
        Up,
        "0.328-3.1752e-13i",
        Less,
        Less,
    );
    test(
        "1/3",
        "-1/3298534883328",
        5,
        10,
        Up,
        Down,
        "0.344-3.171e-13i",
        Greater,
        Greater,
    );
    test(
        "1/3",
        "-1/3298534883328",
        5,
        10,
        Nearest,
        Nearest,
        "0.328-3.1752e-13i",
        Less,
        Less,
    );
    test(
        "2",
        "1/3",
        1,
        20,
        Exact,
        Nearest,
        "1.0+1.7320499i",
        Equal,
        Less,
    );
}

#[test]
fn test_from_polar_form_pi_rational_prec() {
    let test = |r: &str,
                theta: &str,
                prec_re: u64,
                prec_im: u64,
                out: &str,
                o_re_out: Ordering,
                o_im_out: Ordering| {
        let r = Rational::from_str(r).unwrap();
        let theta = Rational::from_str(theta).unwrap();
        for (z, o_re, o_im) in [
            ComplexBigExponentFloat::from_polar_form_pi_rational_prec_ref(
                &r, &theta, prec_re, prec_im,
            ),
            ComplexBigExponentFloat::from_polar_form_pi_rational_prec(r, theta, prec_re, prec_im),
        ] {
            assert!(z.is_valid());
            assert_eq!(z.to_string(), out);
            assert_eq!(o_re, o_re_out);
            assert_eq!(o_im, o_im_out);
        }
    };
    test("7/5", "2/7", 1, 1, "1.0+1.0i", Greater, Less);
    test(
        "7/5",
        "2/7",
        1,
        100,
        "1.0+1.094564075455241732191822337344i",
        Greater,
        Greater,
    );
    test(
        "7/5",
        "2/7",
        100,
        1,
        "0.87288572260222694273500683760577+1.0i",
        Less,
        Less,
    );
    test(
        "7/5",
        "2/7",
        20,
        53,
        "0.87288570+1.0945640754552417i",
        Less,
        Less,
    );
    test("2/3", "0", 10, 5, "0.66699", Greater, Equal);
    test("2/3", "1/6", 10, 5, "0.57715+0.328i", Less, Less);
    test("2/3", "1/4", 10, 5, "0.47119+0.469i", Less, Less);
    test("2/3", "1/3", 10, 5, "0.33350+0.562i", Greater, Less);
    test("2/3", "1/2", 10, 5, "0.656i", Equal, Less);
    test("2/3", "2/3", 10, 5, "-0.33350+0.562i", Less, Less);
    test("2/3", "1", 10, 5, "-0.66699", Less, Equal);
    test("2/3", "3/2", 10, 5, "-0.656i", Equal, Greater);
    test("2/3", "2", 10, 5, "0.66699", Greater, Equal);
    test("2/3", "-1/2", 10, 5, "-0.656i", Equal, Greater);
    test("2/3", "-1", 10, 5, "-0.66699", Less, Equal);
    test("2/3", "1/7", 10, 5, "0.60059+0.297i", Less, Greater);
    test("-2/3", "1/2", 10, 5, "-0.656i", Equal, Greater);
    test("-2/3", "1", 10, 5, "0.66699", Greater, Equal);
    test("-2/3", "-1/2", 10, 5, "0.656i", Equal, Less);
    // - the angle is tiny
    test(
        "3/2",
        "1/1099511627776",
        5,
        10,
        "1.5+4.2846e-12i",
        Greater,
        Less,
    );
    test(
        "1/3",
        "-1/3298534883328",
        5,
        10,
        "0.328-3.1752e-13i",
        Less,
        Less,
    );
}

#[test]
#[should_panic]
fn from_polar_form_rational_prec_round_fail_1() {
    ComplexBigExponentFloat::from_polar_form_rational_prec_round(
        Rational::from_str("7/5").unwrap(),
        Rational::from_str("2/3").unwrap(),
        0,
        10,
        Floor,
        Floor,
    );
}

#[test]
#[should_panic]
fn from_polar_form_rational_prec_round_ref_fail_1() {
    ComplexBigExponentFloat::from_polar_form_rational_prec_round_ref(
        &Rational::from_str("7/5").unwrap(),
        &Rational::from_str("2/3").unwrap(),
        0,
        10,
        Floor,
        Floor,
    );
}

#[test]
#[should_panic]
fn from_polar_form_rational_prec_round_fail_2() {
    ComplexBigExponentFloat::from_polar_form_rational_prec_round(
        Rational::from_str("7/5").unwrap(),
        Rational::from_str("2/3").unwrap(),
        10,
        0,
        Floor,
        Floor,
    );
}

#[test]
#[should_panic]
fn from_polar_form_rational_prec_round_ref_fail_2() {
    ComplexBigExponentFloat::from_polar_form_rational_prec_round_ref(
        &Rational::from_str("7/5").unwrap(),
        &Rational::from_str("2/3").unwrap(),
        10,
        0,
        Floor,
        Floor,
    );
}

#[test]
#[should_panic]
fn from_polar_form_rational_prec_round_fail_3() {
    ComplexBigExponentFloat::from_polar_form_rational_prec_round(
        Rational::from_str("7/5").unwrap(),
        Rational::from_str("2/3").unwrap(),
        5,
        5,
        Exact,
        Floor,
    );
}

#[test]
#[should_panic]
fn from_polar_form_rational_prec_round_ref_fail_3() {
    ComplexBigExponentFloat::from_polar_form_rational_prec_round_ref(
        &Rational::from_str("7/5").unwrap(),
        &Rational::from_str("2/3").unwrap(),
        5,
        5,
        Exact,
        Floor,
    );
}

#[test]
#[should_panic]
fn from_polar_form_rational_prec_round_fail_4() {
    ComplexBigExponentFloat::from_polar_form_rational_prec_round(
        Rational::from_str("7/5").unwrap(),
        Rational::from_str("2/3").unwrap(),
        5,
        5,
        Floor,
        Exact,
    );
}

#[test]
#[should_panic]
fn from_polar_form_rational_prec_round_ref_fail_4() {
    ComplexBigExponentFloat::from_polar_form_rational_prec_round_ref(
        &Rational::from_str("7/5").unwrap(),
        &Rational::from_str("2/3").unwrap(),
        5,
        5,
        Floor,
        Exact,
    );
}

#[test]
#[should_panic]
fn from_polar_form_rational_prec_fail_1() {
    ComplexBigExponentFloat::from_polar_form_rational_prec(
        Rational::from_str("7/5").unwrap(),
        Rational::from_str("2/3").unwrap(),
        0,
        10,
    );
}

#[test]
#[should_panic]
fn from_polar_form_rational_prec_ref_fail_1() {
    ComplexBigExponentFloat::from_polar_form_rational_prec_ref(
        &Rational::from_str("7/5").unwrap(),
        &Rational::from_str("2/3").unwrap(),
        0,
        10,
    );
}

#[test]
#[should_panic]
fn from_polar_form_rational_prec_fail_2() {
    ComplexBigExponentFloat::from_polar_form_rational_prec(
        Rational::from_str("7/5").unwrap(),
        Rational::from_str("2/3").unwrap(),
        10,
        0,
    );
}

#[test]
#[should_panic]
fn from_polar_form_rational_prec_ref_fail_2() {
    ComplexBigExponentFloat::from_polar_form_rational_prec_ref(
        &Rational::from_str("7/5").unwrap(),
        &Rational::from_str("2/3").unwrap(),
        10,
        0,
    );
}

#[test]
#[should_panic]
fn from_polar_form_with_period_rational_prec_round_fail_1() {
    ComplexBigExponentFloat::from_polar_form_with_period_rational_prec_round(
        Rational::from_str("7/5").unwrap(),
        Rational::from_str("200/3").unwrap(),
        360,
        0,
        10,
        Floor,
        Floor,
    );
}

#[test]
#[should_panic]
fn from_polar_form_with_period_rational_prec_round_ref_fail_1() {
    ComplexBigExponentFloat::from_polar_form_with_period_rational_prec_round_ref(
        &Rational::from_str("7/5").unwrap(),
        &Rational::from_str("200/3").unwrap(),
        360,
        0,
        10,
        Floor,
        Floor,
    );
}

#[test]
#[should_panic]
fn from_polar_form_with_period_rational_prec_round_fail_2() {
    ComplexBigExponentFloat::from_polar_form_with_period_rational_prec_round(
        Rational::from_str("7/5").unwrap(),
        Rational::from_str("200/3").unwrap(),
        360,
        10,
        0,
        Floor,
        Floor,
    );
}

#[test]
#[should_panic]
fn from_polar_form_with_period_rational_prec_round_ref_fail_2() {
    ComplexBigExponentFloat::from_polar_form_with_period_rational_prec_round_ref(
        &Rational::from_str("7/5").unwrap(),
        &Rational::from_str("200/3").unwrap(),
        360,
        10,
        0,
        Floor,
        Floor,
    );
}

#[test]
#[should_panic]
fn from_polar_form_with_period_rational_prec_round_fail_3() {
    ComplexBigExponentFloat::from_polar_form_with_period_rational_prec_round(
        Rational::from_str("7/5").unwrap(),
        Rational::from_str("200/3").unwrap(),
        360,
        5,
        5,
        Exact,
        Floor,
    );
}

#[test]
#[should_panic]
fn from_polar_form_with_period_rational_prec_round_ref_fail_3() {
    ComplexBigExponentFloat::from_polar_form_with_period_rational_prec_round_ref(
        &Rational::from_str("7/5").unwrap(),
        &Rational::from_str("200/3").unwrap(),
        360,
        5,
        5,
        Exact,
        Floor,
    );
}

#[test]
#[should_panic]
fn from_polar_form_with_period_rational_prec_round_fail_4() {
    ComplexBigExponentFloat::from_polar_form_with_period_rational_prec_round(
        Rational::from_str("7/5").unwrap(),
        Rational::from_str("200/3").unwrap(),
        360,
        5,
        5,
        Floor,
        Exact,
    );
}

#[test]
#[should_panic]
fn from_polar_form_with_period_rational_prec_round_ref_fail_4() {
    ComplexBigExponentFloat::from_polar_form_with_period_rational_prec_round_ref(
        &Rational::from_str("7/5").unwrap(),
        &Rational::from_str("200/3").unwrap(),
        360,
        5,
        5,
        Floor,
        Exact,
    );
}

#[test]
#[should_panic]
fn from_polar_form_with_period_rational_prec_fail_1() {
    ComplexBigExponentFloat::from_polar_form_with_period_rational_prec(
        Rational::from_str("7/5").unwrap(),
        Rational::from_str("200/3").unwrap(),
        360,
        0,
        10,
    );
}

#[test]
#[should_panic]
fn from_polar_form_with_period_rational_prec_ref_fail_1() {
    ComplexBigExponentFloat::from_polar_form_with_period_rational_prec_ref(
        &Rational::from_str("7/5").unwrap(),
        &Rational::from_str("200/3").unwrap(),
        360,
        0,
        10,
    );
}

#[test]
#[should_panic]
fn from_polar_form_with_period_rational_prec_fail_2() {
    ComplexBigExponentFloat::from_polar_form_with_period_rational_prec(
        Rational::from_str("7/5").unwrap(),
        Rational::from_str("200/3").unwrap(),
        360,
        10,
        0,
    );
}

#[test]
#[should_panic]
fn from_polar_form_with_period_rational_prec_ref_fail_2() {
    ComplexBigExponentFloat::from_polar_form_with_period_rational_prec_ref(
        &Rational::from_str("7/5").unwrap(),
        &Rational::from_str("200/3").unwrap(),
        360,
        10,
        0,
    );
}

#[test]
#[should_panic]
fn from_polar_form_pi_rational_prec_round_fail_1() {
    ComplexBigExponentFloat::from_polar_form_pi_rational_prec_round(
        Rational::from_str("7/5").unwrap(),
        Rational::from_str("2/7").unwrap(),
        0,
        10,
        Floor,
        Floor,
    );
}

#[test]
#[should_panic]
fn from_polar_form_pi_rational_prec_round_ref_fail_1() {
    ComplexBigExponentFloat::from_polar_form_pi_rational_prec_round_ref(
        &Rational::from_str("7/5").unwrap(),
        &Rational::from_str("2/7").unwrap(),
        0,
        10,
        Floor,
        Floor,
    );
}

#[test]
#[should_panic]
fn from_polar_form_pi_rational_prec_round_fail_2() {
    ComplexBigExponentFloat::from_polar_form_pi_rational_prec_round(
        Rational::from_str("7/5").unwrap(),
        Rational::from_str("2/7").unwrap(),
        10,
        0,
        Floor,
        Floor,
    );
}

#[test]
#[should_panic]
fn from_polar_form_pi_rational_prec_round_ref_fail_2() {
    ComplexBigExponentFloat::from_polar_form_pi_rational_prec_round_ref(
        &Rational::from_str("7/5").unwrap(),
        &Rational::from_str("2/7").unwrap(),
        10,
        0,
        Floor,
        Floor,
    );
}

#[test]
#[should_panic]
fn from_polar_form_pi_rational_prec_round_fail_3() {
    ComplexBigExponentFloat::from_polar_form_pi_rational_prec_round(
        Rational::from_str("7/5").unwrap(),
        Rational::from_str("2/7").unwrap(),
        5,
        5,
        Exact,
        Floor,
    );
}

#[test]
#[should_panic]
fn from_polar_form_pi_rational_prec_round_ref_fail_3() {
    ComplexBigExponentFloat::from_polar_form_pi_rational_prec_round_ref(
        &Rational::from_str("7/5").unwrap(),
        &Rational::from_str("2/7").unwrap(),
        5,
        5,
        Exact,
        Floor,
    );
}

#[test]
#[should_panic]
fn from_polar_form_pi_rational_prec_round_fail_4() {
    ComplexBigExponentFloat::from_polar_form_pi_rational_prec_round(
        Rational::from_str("7/5").unwrap(),
        Rational::from_str("2/7").unwrap(),
        5,
        5,
        Floor,
        Exact,
    );
}

#[test]
#[should_panic]
fn from_polar_form_pi_rational_prec_round_ref_fail_4() {
    ComplexBigExponentFloat::from_polar_form_pi_rational_prec_round_ref(
        &Rational::from_str("7/5").unwrap(),
        &Rational::from_str("2/7").unwrap(),
        5,
        5,
        Floor,
        Exact,
    );
}

#[test]
#[should_panic]
fn from_polar_form_pi_rational_prec_fail_1() {
    ComplexBigExponentFloat::from_polar_form_pi_rational_prec(
        Rational::from_str("7/5").unwrap(),
        Rational::from_str("2/7").unwrap(),
        0,
        10,
    );
}

#[test]
#[should_panic]
fn from_polar_form_pi_rational_prec_ref_fail_1() {
    ComplexBigExponentFloat::from_polar_form_pi_rational_prec_ref(
        &Rational::from_str("7/5").unwrap(),
        &Rational::from_str("2/7").unwrap(),
        0,
        10,
    );
}

#[test]
#[should_panic]
fn from_polar_form_pi_rational_prec_fail_2() {
    ComplexBigExponentFloat::from_polar_form_pi_rational_prec(
        Rational::from_str("7/5").unwrap(),
        Rational::from_str("2/7").unwrap(),
        10,
        0,
    );
}

#[test]
#[should_panic]
fn from_polar_form_pi_rational_prec_ref_fail_2() {
    ComplexBigExponentFloat::from_polar_form_pi_rational_prec_ref(
        &Rational::from_str("7/5").unwrap(),
        &Rational::from_str("2/7").unwrap(),
        10,
        0,
    );
}

#[allow(clippy::needless_pass_by_value)]
fn from_polar_form_rational_prec_round_helper(
    (r, theta, prec_re, prec_im, rm_re, rm_im): (
        Rational,
        Rational,
        u64,
        u64,
        RoundingMode,
        RoundingMode,
    ),
) {
    let (z, o_re, o_im) = ComplexBigExponentFloat::from_polar_form_rational_prec_round_ref(
        &r, &theta, prec_re, prec_im, rm_re, rm_im,
    );
    assert!(z.is_valid());
    let (z_alt, o_re_alt, o_im_alt) = ComplexBigExponentFloat::from_polar_form_rational_prec_round(
        r.clone(),
        theta.clone(),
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
    let cos = |rm| BigExponentFloat::cos_rational_prec_round_ref(&theta, prec_re + 100, rm).0;
    let sin = |rm| BigExponentFloat::sin_rational_prec_round_ref(&theta, prec_im + 100, rm).0;
    check_part(
        &z.real,
        o_re,
        bound(&r, &cos, prec_re, rm_re, Floor),
        bound(&r, &cos, prec_re, rm_re, Ceiling),
    );
    check_part(
        &z.imaginary,
        o_im,
        bound(&r, &sin, prec_im, rm_im, Floor),
        bound(&r, &sin, prec_im, rm_im, Ceiling),
    );
    // - agrees with the function of `BigExponentFloat`s, if the inputs can be converted exactly
    if rm_re != Exact && rm_im != Exact {
        let (r, theta) = (r.numerator_ref(), theta.numerator_ref());
        let (z_1, o_re_1, o_im_1) = ComplexBigExponentFloat::from_polar_form_rational_prec_round(
            Rational::from(r),
            Rational::from(theta),
            prec_re,
            prec_im,
            rm_re,
            rm_im,
        );
        let (z_2, o_re_2, o_im_2) = ComplexBigExponentFloat::from_polar_form_prec_round(
            BigExponentFloat::from(r),
            BigExponentFloat::from(theta),
            prec_re,
            prec_im,
            rm_re,
            rm_im,
        );
        assert_eq!(
            ComparableComplexBigExponentFloatRef(&z_1),
            ComparableComplexBigExponentFloatRef(&z_2)
        );
        assert_eq!(o_re_1, o_re_2);
        assert_eq!(o_im_1, o_im_2);
    }
    // - the opposite angle gives the conjugate
    let (z_alt, o_re_alt, o_im_alt) = ComplexBigExponentFloat::from_polar_form_rational_prec_round(
        r.clone(),
        -&theta,
        prec_re,
        prec_im,
        rm_re,
        -rm_im,
    );
    assert_eq!(
        ComparableComplexBigExponentFloatRef(&z_alt),
        ComparableComplexBigExponentFloatRef(&(&z).conjugate())
    );
    assert_eq!(o_re_alt, o_re);
    assert_eq!(o_im_alt, o_im.reverse());
}

#[test]
fn from_polar_form_rational_prec_round_properties() {
    rational_pair_part_precs_and_rms_gen_var_1()
        .test_properties(from_polar_form_rational_prec_round_helper);
}

#[allow(clippy::needless_pass_by_value)]
fn from_polar_form_rational_prec_helper(
    (r, theta, prec_re, prec_im): (Rational, Rational, u64, u64),
) {
    let (z, o_re, o_im) =
        ComplexBigExponentFloat::from_polar_form_rational_prec_ref(&r, &theta, prec_re, prec_im);
    assert!(z.is_valid());
    let (z_alt, o_re_alt, o_im_alt) = ComplexBigExponentFloat::from_polar_form_rational_prec(
        r.clone(),
        theta.clone(),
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
        ComplexBigExponentFloat::from_polar_form_rational_prec_round_ref(
            &r, &theta, prec_re, prec_im, Nearest, Nearest,
        );
    assert_eq!(
        ComparableComplexBigExponentFloatRef(&z_alt),
        ComparableComplexBigExponentFloatRef(&z)
    );
    assert_eq!(o_re_alt, o_re);
    assert_eq!(o_im_alt, o_im);
}

#[test]
fn from_polar_form_rational_prec_properties() {
    rational_pair_part_precs_gen().test_properties(from_polar_form_rational_prec_helper);
}

#[allow(clippy::needless_pass_by_value)]
fn from_polar_form_with_period_rational_prec_round_helper(
    (r, theta, u, prec_re, prec_im, rm_re, rm_im): (
        Rational,
        Rational,
        u64,
        u64,
        u64,
        RoundingMode,
        RoundingMode,
    ),
) {
    let (z, o_re, o_im) =
        ComplexBigExponentFloat::from_polar_form_with_period_rational_prec_round_ref(
            &r, &theta, u, prec_re, prec_im, rm_re, rm_im,
        );
    assert!(z.is_valid());
    let (z_alt, o_re_alt, o_im_alt) =
        ComplexBigExponentFloat::from_polar_form_with_period_rational_prec_round(
            r.clone(),
            theta.clone(),
            u,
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
    if u != 0 {
        let cos = |rm| {
            BigExponentFloat::cos_with_period_rational_prec_round_ref(&theta, u, prec_re + 100, rm)
                .0
        };
        let sin = |rm| {
            BigExponentFloat::sin_with_period_rational_prec_round_ref(&theta, u, prec_im + 100, rm)
                .0
        };
        check_part(
            &z.real,
            o_re,
            bound(&r, &cos, prec_re, rm_re, Floor),
            bound(&r, &cos, prec_re, rm_re, Ceiling),
        );
        check_part(
            &z.imaginary,
            o_im,
            bound(&r, &sin, prec_im, rm_im, Floor),
            bound(&r, &sin, prec_im, rm_im, Ceiling),
        );
    }
    // - agrees with the function of `BigExponentFloat`s, if the inputs can be converted exactly
    if rm_re != Exact && rm_im != Exact {
        let (r, theta) = (r.numerator_ref(), theta.numerator_ref());
        let (z_1, o_re_1, o_im_1) =
            ComplexBigExponentFloat::from_polar_form_with_period_rational_prec_round(
                Rational::from(r),
                Rational::from(theta),
                u,
                prec_re,
                prec_im,
                rm_re,
                rm_im,
            );
        let (z_2, o_re_2, o_im_2) = ComplexBigExponentFloat::from_polar_form_with_period_prec_round(
            BigExponentFloat::from(r),
            BigExponentFloat::from(theta),
            u,
            prec_re,
            prec_im,
            rm_re,
            rm_im,
        );
        assert_eq!(
            ComparableComplexBigExponentFloatRef(&z_1),
            ComparableComplexBigExponentFloatRef(&z_2)
        );
        assert_eq!(o_re_1, o_re_2);
        assert_eq!(o_im_1, o_im_2);
    }
    // - the opposite angle gives the conjugate
    let (z_alt, o_re_alt, o_im_alt) =
        ComplexBigExponentFloat::from_polar_form_with_period_rational_prec_round(
            r.clone(),
            -&theta,
            u,
            prec_re,
            prec_im,
            rm_re,
            -rm_im,
        );
    assert_eq!(
        ComparableComplexBigExponentFloatRef(&z_alt),
        ComparableComplexBigExponentFloatRef(&(&z).conjugate())
    );
    assert_eq!(o_re_alt, o_re);
    assert_eq!(o_im_alt, o_im.reverse());
}

#[test]
fn from_polar_form_with_period_rational_prec_round_properties() {
    rational_pair_period_part_precs_and_rms_gen()
        .test_properties(from_polar_form_with_period_rational_prec_round_helper);
}

#[allow(clippy::needless_pass_by_value)]
fn from_polar_form_with_period_rational_prec_helper(
    (r, theta, u, prec_re, prec_im): (Rational, Rational, u64, u64, u64),
) {
    let (z, o_re, o_im) = ComplexBigExponentFloat::from_polar_form_with_period_rational_prec_ref(
        &r, &theta, u, prec_re, prec_im,
    );
    assert!(z.is_valid());
    let (z_alt, o_re_alt, o_im_alt) =
        ComplexBigExponentFloat::from_polar_form_with_period_rational_prec(
            r.clone(),
            theta.clone(),
            u,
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
        ComplexBigExponentFloat::from_polar_form_with_period_rational_prec_round_ref(
            &r, &theta, u, prec_re, prec_im, Nearest, Nearest,
        );
    assert_eq!(
        ComparableComplexBigExponentFloatRef(&z_alt),
        ComparableComplexBigExponentFloatRef(&z)
    );
    assert_eq!(o_re_alt, o_re);
    assert_eq!(o_im_alt, o_im);
}

#[test]
fn from_polar_form_with_period_rational_prec_properties() {
    rational_pair_period_part_precs_gen()
        .test_properties(from_polar_form_with_period_rational_prec_helper);
}

#[allow(clippy::needless_pass_by_value)]
fn from_polar_form_pi_rational_prec_round_helper(
    (r, theta, prec_re, prec_im, rm_re, rm_im): (
        Rational,
        Rational,
        u64,
        u64,
        RoundingMode,
        RoundingMode,
    ),
) {
    let (z, o_re, o_im) = ComplexBigExponentFloat::from_polar_form_pi_rational_prec_round_ref(
        &r, &theta, prec_re, prec_im, rm_re, rm_im,
    );
    assert!(z.is_valid());
    let (z_alt, o_re_alt, o_im_alt) =
        ComplexBigExponentFloat::from_polar_form_pi_rational_prec_round(
            r.clone(),
            theta.clone(),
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
    let cos = |rm| BigExponentFloat::cos_pi_rational_prec_round_ref(&theta, prec_re + 100, rm).0;
    let sin = |rm| BigExponentFloat::sin_pi_rational_prec_round_ref(&theta, prec_im + 100, rm).0;
    check_part(
        &z.real,
        o_re,
        bound(&r, &cos, prec_re, rm_re, Floor),
        bound(&r, &cos, prec_re, rm_re, Ceiling),
    );
    check_part(
        &z.imaginary,
        o_im,
        bound(&r, &sin, prec_im, rm_im, Floor),
        bound(&r, &sin, prec_im, rm_im, Ceiling),
    );
    // - agrees with the function of `BigExponentFloat`s, if the inputs can be converted exactly
    if rm_re != Exact && rm_im != Exact {
        let (r, theta) = (r.numerator_ref(), theta.numerator_ref());
        let (z_1, o_re_1, o_im_1) = ComplexBigExponentFloat::from_polar_form_pi_rational_prec_round(
            Rational::from(r),
            Rational::from(theta),
            prec_re,
            prec_im,
            rm_re,
            rm_im,
        );
        let (z_2, o_re_2, o_im_2) = ComplexBigExponentFloat::from_polar_form_pi_prec_round(
            BigExponentFloat::from(r),
            BigExponentFloat::from(theta),
            prec_re,
            prec_im,
            rm_re,
            rm_im,
        );
        assert_eq!(
            ComparableComplexBigExponentFloatRef(&z_1),
            ComparableComplexBigExponentFloatRef(&z_2)
        );
        assert_eq!(o_re_1, o_re_2);
        assert_eq!(o_im_1, o_im_2);
    }
    // - the opposite angle gives the conjugate
    let (z_alt, o_re_alt, o_im_alt) =
        ComplexBigExponentFloat::from_polar_form_pi_rational_prec_round(
            r.clone(),
            -&theta,
            prec_re,
            prec_im,
            rm_re,
            -rm_im,
        );
    assert_eq!(
        ComparableComplexBigExponentFloatRef(&z_alt),
        ComparableComplexBigExponentFloatRef(&(&z).conjugate())
    );
    assert_eq!(o_re_alt, o_re);
    assert_eq!(o_im_alt, o_im.reverse());
}

#[test]
fn from_polar_form_pi_rational_prec_round_properties() {
    rational_pair_part_precs_and_rms_gen_var_2()
        .test_properties(from_polar_form_pi_rational_prec_round_helper);
}

#[allow(clippy::needless_pass_by_value)]
fn from_polar_form_pi_rational_prec_helper(
    (r, theta, prec_re, prec_im): (Rational, Rational, u64, u64),
) {
    let (z, o_re, o_im) =
        ComplexBigExponentFloat::from_polar_form_pi_rational_prec_ref(&r, &theta, prec_re, prec_im);
    assert!(z.is_valid());
    let (z_alt, o_re_alt, o_im_alt) = ComplexBigExponentFloat::from_polar_form_pi_rational_prec(
        r.clone(),
        theta.clone(),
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
        ComplexBigExponentFloat::from_polar_form_pi_rational_prec_round_ref(
            &r, &theta, prec_re, prec_im, Nearest, Nearest,
        );
    assert_eq!(
        ComparableComplexBigExponentFloatRef(&z_alt),
        ComparableComplexBigExponentFloatRef(&z)
    );
    assert_eq!(o_re_alt, o_re);
    assert_eq!(o_im_alt, o_im);
}

#[test]
fn from_polar_form_pi_rational_prec_properties() {
    rational_pair_part_precs_gen().test_properties(from_polar_form_pi_rational_prec_helper);
}
