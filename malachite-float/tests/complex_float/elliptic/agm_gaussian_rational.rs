// Copyright © 2027 Mikhail Hogrefe
//
// This file is part of Malachite.
//
// Malachite is free software: you can redistribute it and/or modify it under the terms of the GNU
// Lesser General Public License (LGPL) as published by the Free Software Foundation; either version
// 3 of the License, or (at your option) any later version. See <https://www.gnu.org/licenses/>.

use core::str::FromStr;
use malachite_base::num::arithmetic::traits::Conjugate;
use malachite_base::num::basic::traits::Zero;
use malachite_base::num::conversion::traits::IsReal;
use malachite_base::rounding_modes::RoundingMode::{self, *};
use malachite_float::test_util::generators::{
    gaussian_rational_pair_agm_part_precs_and_rms_gen, gaussian_rational_pair_power_part_precs_gen,
};
use malachite_float::{ComparableComplexFloatRef, ComplexFloat, Float};
use malachite_q::gaussian_rational::GaussianRational;
use std::cmp::Ordering::{self, *};

#[test]
fn test_agm_gaussian_rational_prec_round() {
    let test = |s,
                t,
                prec_re: u64,
                prec_im: u64,
                rm_re,
                rm_im,
                out: &str,
                o_re_out: Ordering,
                o_im_out: Ordering| {
        let x = GaussianRational::from_str(s).unwrap();
        let y = GaussianRational::from_str(t).unwrap();
        for (z, o_re, o_im) in [
            ComplexFloat::agm_gaussian_rational_prec_round(
                x.clone(),
                y.clone(),
                prec_re,
                prec_im,
                rm_re,
                rm_im,
            ),
            ComplexFloat::agm_gaussian_rational_prec_round_ref(
                &x, &y, prec_re, prec_im, rm_re, rm_im,
            ),
        ] {
            assert!(z.is_valid());
            assert_eq!(ComparableComplexFloatRef(&z).to_string(), out);
            assert_eq!(o_re, o_re_out);
            assert_eq!(o_im, o_im_out);
        }
    };
    test(
        "-2/3+i/5",
        "1/3+i/7",
        1,
        1,
        Floor,
        Ceiling,
        "-0.12#1+0.50#1i",
        Less,
        Greater,
    );
    test(
        "-2/3+i/5",
        "1/3+i/7",
        1,
        1,
        Ceiling,
        Floor,
        "-0.062#1+0.25#1i",
        Greater,
        Less,
    );
    test(
        "-2/3+i/5",
        "1/3+i/7",
        1,
        1,
        Down,
        Up,
        "-0.062#1+0.50#1i",
        Greater,
        Greater,
    );
    test(
        "-2/3+i/5",
        "1/3+i/7",
        1,
        1,
        Up,
        Down,
        "-0.12#1+0.25#1i",
        Less,
        Less,
    );
    test(
        "-2/3+i/5",
        "1/3+i/7",
        1,
        1,
        Nearest,
        Nearest,
        "-0.12#1+0.25#1i",
        Less,
        Less,
    );
    test(
        "-2/3+i/5",
        "1/3+i/7",
        1,
        100,
        Floor,
        Ceiling,
        "-0.12#1+0.32724200911437979277717469154171#100i",
        Less,
        Greater,
    );
    test(
        "-2/3+i/5",
        "1/3+i/7",
        1,
        100,
        Ceiling,
        Floor,
        "-0.062#1+0.32724200911437979277717469154132#100i",
        Greater,
        Less,
    );
    test(
        "-2/3+i/5",
        "1/3+i/7",
        1,
        100,
        Down,
        Up,
        "-0.062#1+0.32724200911437979277717469154171#100i",
        Greater,
        Greater,
    );
    test(
        "-2/3+i/5",
        "1/3+i/7",
        1,
        100,
        Up,
        Down,
        "-0.12#1+0.32724200911437979277717469154132#100i",
        Less,
        Less,
    );
    test(
        "-2/3+i/5",
        "1/3+i/7",
        1,
        100,
        Nearest,
        Nearest,
        "-0.12#1+0.32724200911437979277717469154171#100i",
        Less,
        Greater,
    );
    test(
        "-2/3+i/5",
        "1/3+i/7",
        100,
        1,
        Floor,
        Ceiling,
        "-0.11868761208515669547225038729421#100+0.50#1i",
        Less,
        Greater,
    );
    test(
        "-2/3+i/5",
        "1/3+i/7",
        100,
        1,
        Ceiling,
        Floor,
        "-0.11868761208515669547225038729411#100+0.25#1i",
        Greater,
        Less,
    );
    test(
        "-2/3+i/5",
        "1/3+i/7",
        100,
        1,
        Down,
        Up,
        "-0.11868761208515669547225038729411#100+0.50#1i",
        Greater,
        Greater,
    );
    test(
        "-2/3+i/5",
        "1/3+i/7",
        100,
        1,
        Up,
        Down,
        "-0.11868761208515669547225038729421#100+0.25#1i",
        Less,
        Less,
    );
    test(
        "-2/3+i/5",
        "1/3+i/7",
        100,
        1,
        Nearest,
        Nearest,
        "-0.11868761208515669547225038729421#100+0.25#1i",
        Less,
        Less,
    );
    test(
        "-2/3+i/5",
        "1/3+i/7",
        20,
        53,
        Floor,
        Ceiling,
        "-0.11868763#20+0.32724200911437984#53i",
        Less,
        Greater,
    );
    test(
        "-2/3+i/5",
        "1/3+i/7",
        20,
        53,
        Ceiling,
        Floor,
        "-0.11868751#20+0.32724200911437978#53i",
        Greater,
        Less,
    );
    test(
        "-2/3+i/5",
        "1/3+i/7",
        20,
        53,
        Down,
        Up,
        "-0.11868751#20+0.32724200911437984#53i",
        Greater,
        Greater,
    );
    test(
        "-2/3+i/5",
        "1/3+i/7",
        20,
        53,
        Up,
        Down,
        "-0.11868763#20+0.32724200911437978#53i",
        Less,
        Less,
    );
    test(
        "-2/3+i/5",
        "1/3+i/7",
        20,
        53,
        Nearest,
        Nearest,
        "-0.11868763#20+0.32724200911437978#53i",
        Less,
        Less,
    );
    test("0", "0", 10, 5, Nearest, Floor, "0.0", Equal, Equal);
    test("0", "-2", 10, 5, Nearest, Floor, "0.0", Equal, Equal);
    test("0", "5/3", 10, 5, Nearest, Floor, "0.0", Equal, Equal);
    test("0", "-2i", 10, 5, Nearest, Floor, "0.0", Equal, Equal);
    test("0", "1/3+i/7", 10, 5, Nearest, Floor, "0.0", Equal, Equal);
    test("0", "-1/3+2i/3", 10, 5, Nearest, Floor, "0.0", Equal, Equal);
    test("0", "2/3+i/5", 10, 5, Nearest, Floor, "0.0", Equal, Equal);
    test("0", "-4-16i/3", 10, 5, Nearest, Floor, "0.0", Equal, Equal);
    test("2", "0", 10, 5, Nearest, Floor, "0.0", Equal, Equal);
    test("2", "-2", 10, 5, Nearest, Floor, "0.0", Equal, Equal);
    test(
        "2",
        "5/3",
        10,
        5,
        Nearest,
        Floor,
        "1.8301#10",
        Greater,
        Equal,
    );
    test(
        "2",
        "-2i",
        10,
        5,
        Nearest,
        Floor,
        "1.1973#10-1.25#5i",
        Less,
        Less,
    );
    test(
        "2",
        "1/3+i/7",
        10,
        5,
        Nearest,
        Floor,
        "0.99512#10+0.125#5i",
        Greater,
        Less,
    );
    test(
        "2",
        "-1/3+2i/3",
        10,
        5,
        Nearest,
        Floor,
        "0.76953#10+0.656#5i",
        Greater,
        Less,
    );
    test(
        "2",
        "2/3+i/5",
        10,
        5,
        Nearest,
        Floor,
        "1.2500#10+0.133#5i",
        Greater,
        Less,
    );
    test(
        "2",
        "-4-16i/3",
        10,
        5,
        Nearest,
        Floor,
        "0.24438#10-3.12#5i",
        Greater,
        Less,
    );
    test("-3", "0", 10, 5, Nearest, Floor, "0.0", Equal, Equal);
    test("-3", "-2", 10, 5, Nearest, Floor, "-2.4766#10", Less, Equal);
    test(
        "-3",
        "5/3",
        10,
        5,
        Nearest,
        Floor,
        "-0.60449#10-1.06#5i",
        Greater,
        Less,
    );
    test(
        "-3",
        "-2i",
        10,
        5,
        Nearest,
        Floor,
        "-1.6211#10-1.38#5i",
        Less,
        Less,
    );
    test(
        "-3",
        "1/3+i/7",
        10,
        5,
        Nearest,
        Floor,
        "-0.83203#10+0.625#5i",
        Greater,
        Less,
    );
    test(
        "-3",
        "-1/3+2i/3",
        10,
        5,
        Nearest,
        Floor,
        "-1.4766#10+0.562#5i",
        Less,
        Less,
    );
    test(
        "-3",
        "2/3+i/5",
        10,
        5,
        Nearest,
        Floor,
        "-0.81348#10+0.812#5i",
        Less,
        Less,
    );
    test(
        "-3",
        "-4-16i/3",
        10,
        5,
        Nearest,
        Floor,
        "-3.7578#10-2.38#5i",
        Less,
        Less,
    );
    test("3i", "0", 10, 5, Nearest, Floor, "0.0", Equal, Equal);
    test(
        "3i",
        "-2",
        10,
        5,
        Nearest,
        Floor,
        "-1.3496#10+1.56#5i",
        Less,
        Less,
    );
    test(
        "3i",
        "5/3",
        10,
        5,
        Nearest,
        Floor,
        "1.1934#10+1.50#5i",
        Less,
        Less,
    );
    test(
        "3i",
        "-2i",
        10,
        5,
        Nearest,
        Floor,
        "-1.0195#10+0.531#5i",
        Greater,
        Less,
    );
    test(
        "3i",
        "1/3+i/7",
        10,
        5,
        Nearest,
        Floor,
        "0.40186#10+1.19#5i",
        Less,
        Less,
    );
    test(
        "3i",
        "-1/3+2i/3",
        10,
        5,
        Nearest,
        Floor,
        "-0.26074#10+1.62#5i",
        Greater,
        Less,
    );
    test(
        "3i",
        "2/3+i/5",
        10,
        5,
        Nearest,
        Floor,
        "0.61426#10+1.38#5i",
        Greater,
        Less,
    );
    test(
        "3i",
        "-4-16i/3",
        10,
        5,
        Nearest,
        Floor,
        "-3.1641#10-0.105#5i",
        Greater,
        Less,
    );
    test("3+4i", "0", 10, 5, Nearest, Floor, "0.0", Equal, Equal);
    test(
        "3+4i",
        "-2",
        10,
        5,
        Nearest,
        Floor,
        "-0.36865#10+2.38#5i",
        Greater,
        Less,
    );
    test(
        "3+4i",
        "5/3",
        10,
        5,
        Nearest,
        Floor,
        "2.4688#10+1.62#5i",
        Less,
        Less,
    );
    test(
        "3+4i",
        "-2i",
        10,
        5,
        Nearest,
        Floor,
        "2.3086#10+0.156#5i",
        Less,
        Less,
    );
    test(
        "3+4i",
        "1/3+i/7",
        10,
        5,
        Nearest,
        Floor,
        "1.3535#10+1.38#5i",
        Less,
        Less,
    );
    test(
        "3+4i",
        "-1/3+2i/3",
        10,
        5,
        Nearest,
        Floor,
        "0.71875#10+2.12#5i",
        Greater,
        Less,
    );
    test(
        "3+4i",
        "2/3+i/5",
        10,
        5,
        Nearest,
        Floor,
        "1.6895#10+1.50#5i",
        Less,
        Less,
    );
    test(
        "3+4i",
        "-4-16i/3",
        10,
        5,
        Nearest,
        Floor,
        "1.1582#10-2.25#5i",
        Greater,
        Less,
    );
    test("-6-8i", "0", 10, 5, Nearest, Floor, "0.0", Equal, Equal);
    test(
        "-6-8i",
        "-2",
        10,
        5,
        Nearest,
        Floor,
        "-4.0391#10-3.00#5i",
        Greater,
        Less,
    );
    test(
        "-6-8i",
        "5/3",
        10,
        5,
        Nearest,
        Floor,
        "-0.12207#10-4.25#5i",
        Greater,
        Less,
    );
    test(
        "-6-8i",
        "-2i",
        10,
        5,
        Nearest,
        Floor,
        "-2.1719#10-4.75#5i",
        Less,
        Less,
    );
    test(
        "-6-8i",
        "1/3+i/7",
        10,
        5,
        Nearest,
        Floor,
        "-0.39307#10-3.00#5i",
        Less,
        Less,
    );
    test(
        "-6-8i",
        "-1/3+2i/3",
        10,
        5,
        Nearest,
        Floor,
        "-3.1602#10-1.56#5i",
        Less,
        Less,
    );
    test(
        "-6-8i",
        "2/3+i/5",
        10,
        5,
        Nearest,
        Floor,
        "-0.29150#10-3.38#5i",
        Greater,
        Less,
    );
    test(
        "-6-8i",
        "-4-16i/3",
        10,
        5,
        Nearest,
        Floor,
        "-4.9531#10-6.75#5i",
        Less,
        Less,
    );
    test("1/2-i/4", "0", 10, 5, Nearest, Floor, "0.0", Equal, Equal);
    test(
        "1/2-i/4",
        "-2",
        10,
        5,
        Nearest,
        Floor,
        "-0.57422#10-0.625#5i",
        Less,
        Less,
    );
    test(
        "1/2-i/4",
        "5/3",
        10,
        5,
        Nearest,
        Floor,
        "1.0117#10-0.180#5i",
        Greater,
        Less,
    );
    test(
        "1/2-i/4",
        "-2i",
        10,
        5,
        Nearest,
        Floor,
        "0.40918#10-1.06#5i",
        Less,
        Less,
    );
    test(
        "1/2-i/4",
        "1/3+i/7",
        10,
        5,
        Nearest,
        Floor,
        "0.43359#10-0.0352#5i",
        Greater,
        Less,
    );
    test(
        "1/2-i/4",
        "-1/3+2i/3",
        10,
        5,
        Nearest,
        Floor,
        "0.23926#10+0.312#5i",
        Greater,
        Less,
    );
    test(
        "1/2-i/4",
        "2/3+i/5",
        10,
        5,
        Nearest,
        Floor,
        "0.60254#10-0.0410#5i",
        Greater,
        Less,
    );
    test(
        "1/2-i/4",
        "-4-16i/3",
        10,
        5,
        Nearest,
        Floor,
        "-0.53418#10-2.50#5i",
        Greater,
        Less,
    );
    test("-2/3+i/5", "0", 10, 5, Nearest, Floor, "0.0", Equal, Equal);
    test(
        "-2/3+i/5",
        "-2",
        10,
        5,
        Nearest,
        Floor,
        "-1.2500#10+0.133#5i",
        Less,
        Less,
    );
    test(
        "-2/3+i/5",
        "5/3",
        10,
        5,
        Nearest,
        Floor,
        "0.41895#10+0.562#5i",
        Greater,
        Less,
    );
    test(
        "-2/3+i/5",
        "-2i",
        10,
        5,
        Nearest,
        Floor,
        "-0.63867#10-0.844#5i",
        Greater,
        Less,
    );
    test(
        "-2/3+i/5",
        "1/3+i/7",
        10,
        5,
        Nearest,
        Floor,
        "-0.11865#10+0.312#5i",
        Greater,
        Less,
    );
    test(
        "-2/3+i/5",
        "-1/3+2i/3",
        10,
        5,
        Nearest,
        Floor,
        "-0.52539#10+0.438#5i",
        Less,
        Less,
    );
    test(
        "-2/3+i/5", "2/3+i/5", 10, 5, Nearest, Floor, "0.406#5i", Equal, Less,
    );
    test(
        "-2/3+i/5",
        "-4-16i/3",
        10,
        5,
        Nearest,
        Floor,
        "-2.2422#10-1.56#5i",
        Less,
        Less,
    );
    test("1/3", "0", 10, 5, Nearest, Floor, "0.0", Equal, Equal);
    test(
        "1/3",
        "-2",
        10,
        5,
        Nearest,
        Floor,
        "-0.49658#10-0.500#5i",
        Less,
        Less,
    );
    test(
        "1/3",
        "5/3",
        10,
        5,
        Nearest,
        Floor,
        "0.86816#10",
        Greater,
        Equal,
    );
    test(
        "1/3",
        "-2i",
        10,
        5,
        Nearest,
        Floor,
        "0.39404#10-0.812#5i",
        Greater,
        Less,
    );
    test(
        "1/3",
        "1/3+i/7",
        10,
        5,
        Nearest,
        Floor,
        "0.33691#10+0.0703#5i",
        Less,
        Less,
    );
    test(
        "1/3",
        "-1/3+2i/3",
        10,
        5,
        Nearest,
        Floor,
        "0.12122#10+0.375#5i",
        Less,
        Less,
    );
    test(
        "1/3",
        "2/3+i/5",
        10,
        5,
        Nearest,
        Floor,
        "0.48828#10+0.0820#5i",
        Less,
        Less,
    );
    test(
        "1/3",
        "-4-16i/3",
        10,
        5,
        Nearest,
        Floor,
        "-0.37158#10-2.12#5i",
        Greater,
        Less,
    );
    test("-1/7", "0", 10, 5, Nearest, Floor, "0.0", Equal, Equal);
    test(
        "-1/7",
        "-2",
        10,
        5,
        Nearest,
        Floor,
        "-0.77930#10",
        Greater,
        Equal,
    );
    test(
        "-1/7",
        "5/3",
        10,
        5,
        Nearest,
        Floor,
        "0.40771#10+0.328#5i",
        Greater,
        Less,
    );
    test(
        "-1/7",
        "-2i",
        10,
        5,
        Nearest,
        Floor,
        "-0.26465#10-0.688#5i",
        Less,
        Less,
    );
    test(
        "-1/7",
        "1/3+i/7",
        10,
        5,
        Nearest,
        Floor,
        "0.041260#10+0.148#5i",
        Less,
        Less,
    );
    test(
        "-1/7",
        "-1/3+2i/3",
        10,
        5,
        Nearest,
        Floor,
        "-0.26221#10+0.250#5i",
        Greater,
        Less,
    );
    test(
        "-1/7",
        "2/3+i/5",
        10,
        5,
        Nearest,
        Floor,
        "0.12842#10+0.227#5i",
        Greater,
        Less,
    );
    test(
        "-1/7",
        "-4-16i/3",
        10,
        5,
        Nearest,
        Floor,
        "-1.4395#10-1.38#5i",
        Greater,
        Less,
    );
    test("2/3-i/5", "0", 10, 5, Nearest, Floor, "0.0", Equal, Equal);
    test(
        "2/3-i/5",
        "-2",
        10,
        5,
        Nearest,
        Floor,
        "-0.52246#10-0.656#5i",
        Less,
        Less,
    );
    test(
        "2/3-i/5",
        "5/3",
        10,
        5,
        Nearest,
        Floor,
        "1.1152#10-0.133#5i",
        Less,
        Less,
    );
    test(
        "2/3-i/5",
        "-2i",
        10,
        5,
        Nearest,
        Floor,
        "0.52148#10-1.06#5i",
        Less,
        Less,
    );
    test(
        "2/3-i/5",
        "1/3+i/7",
        10,
        5,
        Nearest,
        Floor,
        "0.50098#10-0.0000687#5i",
        Less,
        Less,
    );
    test(
        "2/3-i/5",
        "-1/3+2i/3",
        10,
        5,
        Nearest,
        Floor,
        "0.29639#10+0.375#5i",
        Less,
        Less,
    );
    test(
        "2/3-i/5",
        "2/3+i/5",
        10,
        5,
        Nearest,
        Floor,
        "0.68164#10",
        Greater,
        Equal,
    );
    test(
        "2/3-i/5",
        "-4-16i/3",
        10,
        5,
        Nearest,
        Floor,
        "-0.39795#10-2.62#5i",
        Greater,
        Less,
    );
    test(
        "1/3+i/2",
        "1/3-500000000000000000000000000001i/1000000000000000000000000000000",
        20,
        20,
        Nearest,
        Floor,
        "0.45729160#20-4.1412986e-31#20i",
        Greater,
        Less,
    );
    test(
        "2/3",
        "-2-8i/3",
        20,
        20,
        Exact,
        Nearest,
        "-1.4109249#20i",
        Equal,
        Greater,
    );
    test(
        "8/3+2i",
        "-2i/3",
        20,
        20,
        Nearest,
        Exact,
        "1.4109249#20",
        Less,
        Equal,
    );
    test("1/3+i/2", "0", 20, 20, Exact, Exact, "0.0", Equal, Equal);
    test(
        "3/4+i/2",
        "3/4+i/2",
        20,
        20,
        Exact,
        Exact,
        "0.75000000#20+0.50000000#20i",
        Equal,
        Equal,
    );
    test(
        "1/3",
        "2/3",
        20,
        20,
        Nearest,
        Exact,
        "0.48559713#20",
        Greater,
        Equal,
    );
    test(
        "1/3+i/2",
        "1/3-i/2",
        20,
        20,
        Nearest,
        Exact,
        "0.45729160#20",
        Greater,
        Equal,
    );
}

#[test]
fn test_agm_gaussian_rational_prec() {
    let test =
        |s, t, prec_re: u64, prec_im: u64, out: &str, o_re_out: Ordering, o_im_out: Ordering| {
            let x = GaussianRational::from_str(s).unwrap();
            let y = GaussianRational::from_str(t).unwrap();
            for (z, o_re, o_im) in [
                ComplexFloat::agm_gaussian_rational_prec_ref(&x, &y, prec_re, prec_im),
                ComplexFloat::agm_gaussian_rational_prec(x, y, prec_re, prec_im),
            ] {
                assert!(z.is_valid());
                assert_eq!(ComparableComplexFloatRef(&z).to_string(), out);
                assert_eq!(o_re, o_re_out);
                assert_eq!(o_im, o_im_out);
            }
        };
    test("-2/3+i/5", "1/3+i/7", 1, 1, "-0.12#1+0.25#1i", Less, Less);
    test(
        "-2/3+i/5",
        "1/3+i/7",
        1,
        100,
        "-0.12#1+0.32724200911437979277717469154171#100i",
        Less,
        Greater,
    );
    test(
        "-2/3+i/5",
        "1/3+i/7",
        100,
        1,
        "-0.11868761208515669547225038729421#100+0.25#1i",
        Less,
        Less,
    );
    test(
        "-2/3+i/5",
        "1/3+i/7",
        20,
        53,
        "-0.11868763#20+0.32724200911437978#53i",
        Less,
        Less,
    );
    test("0", "0", 10, 5, "0.0", Equal, Equal);
    test("0", "-1/3+2i/3", 10, 5, "0.0", Equal, Equal);
    test("2", "5/3", 10, 5, "1.8301#10", Greater, Equal);
    test("2", "-4-16i/3", 10, 5, "0.24438#10-3.12#5i", Greater, Less);
    test(
        "-3",
        "1/3+i/7",
        10,
        5,
        "-0.83203#10+0.656#5i",
        Greater,
        Greater,
    );
    test("3i", "-2", 10, 5, "-1.3496#10+1.62#5i", Less, Greater);
    test("3i", "2/3+i/5", 10, 5, "0.61426#10+1.38#5i", Greater, Less);
    test("3+4i", "-2i", 10, 5, "2.3086#10+0.156#5i", Less, Less);
    test("-6-8i", "0", 10, 5, "0.0", Equal, Equal);
    test(
        "-6-8i",
        "-1/3+2i/3",
        10,
        5,
        "-3.1602#10-1.56#5i",
        Less,
        Less,
    );
    test(
        "1/2-i/4",
        "5/3",
        10,
        5,
        "1.0117#10-0.172#5i",
        Greater,
        Greater,
    );
    test(
        "1/2-i/4",
        "-4-16i/3",
        10,
        5,
        "-0.53418#10-2.38#5i",
        Greater,
        Greater,
    );
    test(
        "-2/3+i/5",
        "1/3+i/7",
        10,
        5,
        "-0.11865#10+0.328#5i",
        Greater,
        Greater,
    );
    test("1/3", "-2", 10, 5, "-0.49658#10-0.484#5i", Less, Greater);
    test(
        "1/3",
        "2/3+i/5",
        10,
        5,
        "0.48828#10+0.0859#5i",
        Less,
        Greater,
    );
    test("-1/7", "-2i", 10, 5, "-0.26465#10-0.688#5i", Less, Less);
    test("2/3-i/5", "0", 10, 5, "0.0", Equal, Equal);
    test(
        "2/3-i/5",
        "-1/3+2i/3",
        10,
        5,
        "0.29639#10+0.375#5i",
        Less,
        Less,
    );
}

#[test]
#[should_panic]
fn agm_gaussian_rational_prec_round_fail_1() {
    let x = GaussianRational::from_str("-2/3+i/5").unwrap();
    let y = GaussianRational::from_str("1/3+i/7").unwrap();
    ComplexFloat::agm_gaussian_rational_prec_round(x, y, 0, 10, Floor, Floor);
}

#[test]
#[should_panic]
fn agm_gaussian_rational_prec_round_ref_fail_1() {
    let x = GaussianRational::from_str("-2/3+i/5").unwrap();
    let y = GaussianRational::from_str("1/3+i/7").unwrap();
    ComplexFloat::agm_gaussian_rational_prec_round_ref(&x, &y, 0, 10, Floor, Floor);
}

#[test]
#[should_panic]
fn agm_gaussian_rational_prec_round_fail_2() {
    let x = GaussianRational::from_str("-2/3+i/5").unwrap();
    let y = GaussianRational::from_str("1/3+i/7").unwrap();
    ComplexFloat::agm_gaussian_rational_prec_round(x, y, 10, 0, Floor, Floor);
}

#[test]
#[should_panic]
fn agm_gaussian_rational_prec_round_ref_fail_2() {
    let x = GaussianRational::from_str("-2/3+i/5").unwrap();
    let y = GaussianRational::from_str("1/3+i/7").unwrap();
    ComplexFloat::agm_gaussian_rational_prec_round_ref(&x, &y, 10, 0, Floor, Floor);
}

#[test]
#[should_panic]
fn agm_gaussian_rational_prec_round_fail_3() {
    let x = GaussianRational::from_str("-2/3+i/5").unwrap();
    let y = GaussianRational::from_str("1/3+i/7").unwrap();
    ComplexFloat::agm_gaussian_rational_prec_round(x, y, 5, 5, Exact, Floor);
}

#[test]
#[should_panic]
fn agm_gaussian_rational_prec_round_ref_fail_3() {
    let x = GaussianRational::from_str("-2/3+i/5").unwrap();
    let y = GaussianRational::from_str("1/3+i/7").unwrap();
    ComplexFloat::agm_gaussian_rational_prec_round_ref(&x, &y, 5, 5, Exact, Floor);
}

#[test]
#[should_panic]
fn agm_gaussian_rational_prec_round_fail_4() {
    let x = GaussianRational::from_str("-2/3+i/5").unwrap();
    let y = GaussianRational::from_str("1/3+i/7").unwrap();
    ComplexFloat::agm_gaussian_rational_prec_round(x, y, 5, 5, Floor, Exact);
}

#[test]
#[should_panic]
fn agm_gaussian_rational_prec_round_ref_fail_4() {
    let x = GaussianRational::from_str("-2/3+i/5").unwrap();
    let y = GaussianRational::from_str("1/3+i/7").unwrap();
    ComplexFloat::agm_gaussian_rational_prec_round_ref(&x, &y, 5, 5, Floor, Exact);
}

#[test]
#[should_panic]
fn agm_gaussian_rational_prec_fail_1() {
    let x = GaussianRational::from_str("-2/3+i/5").unwrap();
    let y = GaussianRational::from_str("1/3+i/7").unwrap();
    ComplexFloat::agm_gaussian_rational_prec(x, y, 0, 10);
}

#[test]
#[should_panic]
fn agm_gaussian_rational_prec_ref_fail_1() {
    let x = GaussianRational::from_str("-2/3+i/5").unwrap();
    let y = GaussianRational::from_str("1/3+i/7").unwrap();
    ComplexFloat::agm_gaussian_rational_prec_ref(&x, &y, 0, 10);
}

#[test]
#[should_panic]
fn agm_gaussian_rational_prec_fail_2() {
    let x = GaussianRational::from_str("-2/3+i/5").unwrap();
    let y = GaussianRational::from_str("1/3+i/7").unwrap();
    ComplexFloat::agm_gaussian_rational_prec(x, y, 10, 0);
}

#[test]
#[should_panic]
fn agm_gaussian_rational_prec_ref_fail_2() {
    let x = GaussianRational::from_str("-2/3+i/5").unwrap();
    let y = GaussianRational::from_str("1/3+i/7").unwrap();
    ComplexFloat::agm_gaussian_rational_prec_ref(&x, &y, 10, 0);
}

#[allow(clippy::needless_pass_by_value)]
fn agm_gaussian_rational_prec_round_helper(
    (x, y, prec_re, prec_im, rm_re, rm_im): (
        GaussianRational,
        GaussianRational,
        u64,
        u64,
        RoundingMode,
        RoundingMode,
    ),
) {
    let (z, o_re, o_im) =
        ComplexFloat::agm_gaussian_rational_prec_round_ref(&x, &y, prec_re, prec_im, rm_re, rm_im);
    assert!(z.is_valid());
    let (z_alt, o_re_alt, o_im_alt) = ComplexFloat::agm_gaussian_rational_prec_round(
        x.clone(),
        y.clone(),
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
    // - AGM(y, x) = AGM(x, y)
    let (z_alt, o_re_alt, o_im_alt) =
        ComplexFloat::agm_gaussian_rational_prec_round_ref(&y, &x, prec_re, prec_im, rm_re, rm_im);
    assert_eq!(
        ComparableComplexFloatRef(&z_alt),
        ComparableComplexFloatRef(&z)
    );
    assert_eq!(o_re_alt, o_re);
    assert_eq!(o_im_alt, o_im);
    let quotient = if x == 0u32 {
        GaussianRational::ZERO
    } else {
        &y / &x
    };
    if !(quotient.is_real() && quotient.real() < 0u32) {
        // - AGM(conj(x), conj(y)) = conj(AGM(x, y))
        let (z_alt, o_re_alt, o_im_alt) = ComplexFloat::agm_gaussian_rational_prec_round(
            (&x).conjugate(),
            (&y).conjugate(),
            prec_re,
            prec_im,
            rm_re,
            -rm_im,
        );
        assert_eq!(z_alt, (&z).conjugate());
        assert_eq!(o_re_alt, o_re);
        assert_eq!(o_im_alt, o_im.reverse());
    }
    // - AGM(-x, -y) = -AGM(x, y)
    let (z_alt, o_re_alt, o_im_alt) =
        ComplexFloat::agm_gaussian_rational_prec_round(-&x, -&y, prec_re, prec_im, -rm_re, -rm_im);
    assert_eq!(z_alt, -&z);
    assert_eq!(o_re_alt, o_re.reverse());
    assert_eq!(o_im_alt, o_im.reverse());
    if x.is_real() && y.is_real() && x.real() > 0u32 && y.real() > 0u32 {
        // - agrees with the real function
        let (w, o) = Float::agm_rational_prec_round(x.real(), y.real(), prec_re, rm_re);
        assert_eq!(z.real, w);
        assert_eq!(o_re, o);
        assert_eq!(z.imaginary, 0u32);
        assert_eq!(o_im, Equal);
    }
    if let (Ok(x), Ok(y)) = (ComplexFloat::try_from(&x), ComplexFloat::try_from(&y)) {
        // - agrees with the function of `ComplexFloat`s, if x and y can be converted
        let (z_alt, o_re_alt, o_im_alt) = x.agm_prec_round(y, prec_re, prec_im, rm_re, rm_im);
        assert_eq!(z_alt, z);
        assert_eq!(o_re_alt, o_re);
        assert_eq!(o_im_alt, o_im);
    }
}

#[test]
fn agm_gaussian_rational_prec_round_properties() {
    gaussian_rational_pair_agm_part_precs_and_rms_gen()
        .test_properties(agm_gaussian_rational_prec_round_helper);
}

#[allow(clippy::needless_pass_by_value)]
fn agm_gaussian_rational_prec_helper(
    (x, y, prec_re, prec_im): (GaussianRational, GaussianRational, u64, u64),
) {
    let (z, o_re, o_im) = ComplexFloat::agm_gaussian_rational_prec_ref(&x, &y, prec_re, prec_im);
    assert!(z.is_valid());
    let (z_alt, o_re_alt, o_im_alt) =
        ComplexFloat::agm_gaussian_rational_prec(x.clone(), y.clone(), prec_re, prec_im);
    assert_eq!(
        ComparableComplexFloatRef(&z_alt),
        ComparableComplexFloatRef(&z)
    );
    assert_eq!(o_re_alt, o_re);
    assert_eq!(o_im_alt, o_im);
    let (z_alt, o_re_alt, o_im_alt) = ComplexFloat::agm_gaussian_rational_prec_round_ref(
        &x, &y, prec_re, prec_im, Nearest, Nearest,
    );
    assert_eq!(
        ComparableComplexFloatRef(&z_alt),
        ComparableComplexFloatRef(&z)
    );
    assert_eq!(o_re_alt, o_re);
    assert_eq!(o_im_alt, o_im);
}

#[test]
fn agm_gaussian_rational_prec_properties() {
    gaussian_rational_pair_power_part_precs_gen()
        .test_properties(agm_gaussian_rational_prec_helper);
}
