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
use malachite_float::complex_big_exponent_float::ComparableComplexBigExponentFloatRef;
use malachite_float::test_util::generators::{
    gaussian_rational_pair_agm_part_precs_and_rms_gen, gaussian_rational_pair_power_part_precs_gen,
};
use malachite_float::{BigExponentFloat, ComplexBigExponentFloat};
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
            ComplexBigExponentFloat::agm_gaussian_rational_prec_round(
                x.clone(),
                y.clone(),
                prec_re,
                prec_im,
                rm_re,
                rm_im,
            ),
            ComplexBigExponentFloat::agm_gaussian_rational_prec_round_ref(
                &x, &y, prec_re, prec_im, rm_re, rm_im,
            ),
        ] {
            assert!(z.is_valid());
            assert_eq!(z.to_string(), out);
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
        "-0.12+0.50i",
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
        "-0.062+0.25i",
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
        "-0.062+0.50i",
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
        "-0.12+0.25i",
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
        "-0.12+0.25i",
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
        "-0.12+0.32724200911437979277717469154171i",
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
        "-0.062+0.3272420091143797927771746915413i",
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
        "-0.062+0.32724200911437979277717469154171i",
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
        "-0.12+0.3272420091143797927771746915413i",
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
        "-0.12+0.32724200911437979277717469154171i",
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
        "-0.11868761208515669547225038729421+0.50i",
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
        "-0.1186876120851566954722503872941+0.25i",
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
        "-0.1186876120851566954722503872941+0.50i",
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
        "-0.11868761208515669547225038729421+0.25i",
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
        "-0.11868761208515669547225038729421+0.25i",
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
        "-0.1186876+0.32724200911437984i",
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
        "-0.11868751+0.32724200911437978i",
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
        "-0.11868751+0.32724200911437984i",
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
        "-0.1186876+0.32724200911437978i",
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
        "-0.1186876+0.32724200911437978i",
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
    test("2", "5/3", 10, 5, Nearest, Floor, "1.8301", Greater, Equal);
    test("2", "-2i", 10, 5, Nearest, Floor, "1.1973-1.2i", Less, Less);
    test(
        "2",
        "1/3+i/7",
        10,
        5,
        Nearest,
        Floor,
        "0.99512+0.12i",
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
        "0.7695+0.656i",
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
        "1.2+0.133i",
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
        "0.24438-3.12i",
        Greater,
        Less,
    );
    test("-3", "0", 10, 5, Nearest, Floor, "0.0", Equal, Equal);
    test("-3", "-2", 10, 5, Nearest, Floor, "-2.477", Less, Equal);
    test(
        "-3",
        "5/3",
        10,
        5,
        Nearest,
        Floor,
        "-0.60449-1.06i",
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
        "-1.621-1.38i",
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
        "-0.8320+0.62i",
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
        "-1.477+0.562i",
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
        "-0.81348+0.812i",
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
        "-3.758-2.38i",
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
        "-1.3496+1.56i",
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
        "1.1934+1.5i",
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
        "-1.020+0.531i",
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
        "0.40186+1.19i",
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
        "-0.2607+1.62i",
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
        "0.61426+1.38i",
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
        "-3.164-0.105i",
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
        "-0.36865+2.38i",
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
        "2.469+1.62i",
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
        "2.3086+0.16i",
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
        "1.3535+1.38i",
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
        "0.719+2.12i",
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
        "1.6895+1.5i",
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
        "1.1582-2.25i",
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
        "-4.0391-3.0i",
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
        "-0.1221-4.25i",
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
        "-2.172-4.75i",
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
        "-0.39307-3.0i",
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
        "-3.1602-1.56i",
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
        "-0.29150-3.38i",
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
        "-4.953-6.75i",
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
        "-0.5742-0.62i",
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
        "1.012-0.180i",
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
        "0.4092-1.06i",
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
        "0.4336-0.0352i",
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
        "0.2393+0.31i",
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
        "0.60254-0.0410i",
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
        "-0.53418-2.5i",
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
        "-1.2+0.133i",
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
        "0.4189+0.562i",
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
        "-0.6387-0.844i",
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
        "-0.1187+0.31i",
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
        "-0.5254+0.44i",
        Less,
        Less,
    );
    test(
        "-2/3+i/5", "2/3+i/5", 10, 5, Nearest, Floor, "0.406i", Equal, Less,
    );
    test(
        "-2/3+i/5",
        "-4-16i/3",
        10,
        5,
        Nearest,
        Floor,
        "-2.242-1.56i",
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
        "-0.49658-0.50i",
        Less,
        Less,
    );
    test(
        "1/3", "5/3", 10, 5, Nearest, Floor, "0.86816", Greater, Equal,
    );
    test(
        "1/3",
        "-2i",
        10,
        5,
        Nearest,
        Floor,
        "0.39404-0.812i",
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
        "0.3369+0.0703i",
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
        "0.12122+0.38i",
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
        "0.4883+0.0820i",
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
        "-0.37158-2.12i",
        Greater,
        Less,
    );
    test("-1/7", "0", 10, 5, Nearest, Floor, "0.0", Equal, Equal);
    test(
        "-1/7", "-2", 10, 5, Nearest, Floor, "-0.7793", Greater, Equal,
    );
    test(
        "-1/7",
        "5/3",
        10,
        5,
        Nearest,
        Floor,
        "0.40771+0.328i",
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
        "-0.2646-0.688i",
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
        "0.04126+0.148i",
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
        "-0.26221+0.25i",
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
        "0.1284+0.227i",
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
        "-1.4395-1.38i",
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
        "-0.52246-0.656i",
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
        "1.1152-0.133i",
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
        "0.5215-1.06i",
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
        "0.50098-0.0000687i",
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
        "0.29639+0.38i",
        Less,
        Less,
    );
    test(
        "2/3-i/5", "2/3+i/5", 10, 5, Nearest, Floor, "0.6816", Greater, Equal,
    );
    test(
        "2/3-i/5",
        "-4-16i/3",
        10,
        5,
        Nearest,
        Floor,
        "-0.39795-2.62i",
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
        "0.4572916-4.1412986e-31i",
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
        "-1.4109249i",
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
        "1.4109249",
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
        "0.75+0.50i",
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
        "0.48559713",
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
        "0.4572916",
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
                ComplexBigExponentFloat::agm_gaussian_rational_prec_ref(&x, &y, prec_re, prec_im),
                ComplexBigExponentFloat::agm_gaussian_rational_prec(x, y, prec_re, prec_im),
            ] {
                assert!(z.is_valid());
                assert_eq!(z.to_string(), out);
                assert_eq!(o_re, o_re_out);
                assert_eq!(o_im, o_im_out);
            }
        };
    test("-2/3+i/5", "1/3+i/7", 1, 1, "-0.12+0.25i", Less, Less);
    test(
        "-2/3+i/5",
        "1/3+i/7",
        1,
        100,
        "-0.12+0.32724200911437979277717469154171i",
        Less,
        Greater,
    );
    test(
        "-2/3+i/5",
        "1/3+i/7",
        100,
        1,
        "-0.11868761208515669547225038729421+0.25i",
        Less,
        Less,
    );
    test(
        "-2/3+i/5",
        "1/3+i/7",
        20,
        53,
        "-0.1186876+0.32724200911437978i",
        Less,
        Less,
    );
    test("0", "0", 10, 5, "0.0", Equal, Equal);
    test("0", "-1/3+2i/3", 10, 5, "0.0", Equal, Equal);
    test("2", "5/3", 10, 5, "1.8301", Greater, Equal);
    test("2", "-4-16i/3", 10, 5, "0.24438-3.12i", Greater, Less);
    test("-3", "1/3+i/7", 10, 5, "-0.8320+0.656i", Greater, Greater);
    test("3i", "-2", 10, 5, "-1.3496+1.62i", Less, Greater);
    test("3i", "2/3+i/5", 10, 5, "0.61426+1.38i", Greater, Less);
    test("3+4i", "-2i", 10, 5, "2.3086+0.16i", Less, Less);
    test("-6-8i", "0", 10, 5, "0.0", Equal, Equal);
    test("-6-8i", "-1/3+2i/3", 10, 5, "-3.1602-1.56i", Less, Less);
    test("1/2-i/4", "5/3", 10, 5, "1.012-0.172i", Greater, Greater);
    test(
        "1/2-i/4",
        "-4-16i/3",
        10,
        5,
        "-0.53418-2.38i",
        Greater,
        Greater,
    );
    test(
        "-2/3+i/5",
        "1/3+i/7",
        10,
        5,
        "-0.1187+0.328i",
        Greater,
        Greater,
    );
    test("1/3", "-2", 10, 5, "-0.49658-0.484i", Less, Greater);
    test("1/3", "2/3+i/5", 10, 5, "0.4883+0.0859i", Less, Greater);
    test("-1/7", "-2i", 10, 5, "-0.2646-0.688i", Less, Less);
    test("2/3-i/5", "0", 10, 5, "0.0", Equal, Equal);
    test("2/3-i/5", "-1/3+2i/3", 10, 5, "0.29639+0.38i", Less, Less);
}

#[test]
#[should_panic]
fn agm_gaussian_rational_prec_round_fail_1() {
    let x = GaussianRational::from_str("-2/3+i/5").unwrap();
    let y = GaussianRational::from_str("1/3+i/7").unwrap();
    ComplexBigExponentFloat::agm_gaussian_rational_prec_round(x, y, 0, 10, Floor, Floor);
}

#[test]
#[should_panic]
fn agm_gaussian_rational_prec_round_ref_fail_1() {
    let x = GaussianRational::from_str("-2/3+i/5").unwrap();
    let y = GaussianRational::from_str("1/3+i/7").unwrap();
    ComplexBigExponentFloat::agm_gaussian_rational_prec_round_ref(&x, &y, 0, 10, Floor, Floor);
}

#[test]
#[should_panic]
fn agm_gaussian_rational_prec_round_fail_2() {
    let x = GaussianRational::from_str("-2/3+i/5").unwrap();
    let y = GaussianRational::from_str("1/3+i/7").unwrap();
    ComplexBigExponentFloat::agm_gaussian_rational_prec_round(x, y, 10, 0, Floor, Floor);
}

#[test]
#[should_panic]
fn agm_gaussian_rational_prec_round_ref_fail_2() {
    let x = GaussianRational::from_str("-2/3+i/5").unwrap();
    let y = GaussianRational::from_str("1/3+i/7").unwrap();
    ComplexBigExponentFloat::agm_gaussian_rational_prec_round_ref(&x, &y, 10, 0, Floor, Floor);
}

#[test]
#[should_panic]
fn agm_gaussian_rational_prec_round_fail_3() {
    let x = GaussianRational::from_str("-2/3+i/5").unwrap();
    let y = GaussianRational::from_str("1/3+i/7").unwrap();
    ComplexBigExponentFloat::agm_gaussian_rational_prec_round(x, y, 5, 5, Exact, Floor);
}

#[test]
#[should_panic]
fn agm_gaussian_rational_prec_round_ref_fail_3() {
    let x = GaussianRational::from_str("-2/3+i/5").unwrap();
    let y = GaussianRational::from_str("1/3+i/7").unwrap();
    ComplexBigExponentFloat::agm_gaussian_rational_prec_round_ref(&x, &y, 5, 5, Exact, Floor);
}

#[test]
#[should_panic]
fn agm_gaussian_rational_prec_round_fail_4() {
    let x = GaussianRational::from_str("-2/3+i/5").unwrap();
    let y = GaussianRational::from_str("1/3+i/7").unwrap();
    ComplexBigExponentFloat::agm_gaussian_rational_prec_round(x, y, 5, 5, Floor, Exact);
}

#[test]
#[should_panic]
fn agm_gaussian_rational_prec_round_ref_fail_4() {
    let x = GaussianRational::from_str("-2/3+i/5").unwrap();
    let y = GaussianRational::from_str("1/3+i/7").unwrap();
    ComplexBigExponentFloat::agm_gaussian_rational_prec_round_ref(&x, &y, 5, 5, Floor, Exact);
}

#[test]
#[should_panic]
fn agm_gaussian_rational_prec_fail_1() {
    let x = GaussianRational::from_str("-2/3+i/5").unwrap();
    let y = GaussianRational::from_str("1/3+i/7").unwrap();
    ComplexBigExponentFloat::agm_gaussian_rational_prec(x, y, 0, 10);
}

#[test]
#[should_panic]
fn agm_gaussian_rational_prec_ref_fail_1() {
    let x = GaussianRational::from_str("-2/3+i/5").unwrap();
    let y = GaussianRational::from_str("1/3+i/7").unwrap();
    ComplexBigExponentFloat::agm_gaussian_rational_prec_ref(&x, &y, 0, 10);
}

#[test]
#[should_panic]
fn agm_gaussian_rational_prec_fail_2() {
    let x = GaussianRational::from_str("-2/3+i/5").unwrap();
    let y = GaussianRational::from_str("1/3+i/7").unwrap();
    ComplexBigExponentFloat::agm_gaussian_rational_prec(x, y, 10, 0);
}

#[test]
#[should_panic]
fn agm_gaussian_rational_prec_ref_fail_2() {
    let x = GaussianRational::from_str("-2/3+i/5").unwrap();
    let y = GaussianRational::from_str("1/3+i/7").unwrap();
    ComplexBigExponentFloat::agm_gaussian_rational_prec_ref(&x, &y, 10, 0);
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
    let (z, o_re, o_im) = ComplexBigExponentFloat::agm_gaussian_rational_prec_round_ref(
        &x, &y, prec_re, prec_im, rm_re, rm_im,
    );
    assert!(z.is_valid());
    let (z_alt, o_re_alt, o_im_alt) = ComplexBigExponentFloat::agm_gaussian_rational_prec_round(
        x.clone(),
        y.clone(),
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
    // - AGM(y, x) = AGM(x, y)
    let (z_alt, o_re_alt, o_im_alt) = ComplexBigExponentFloat::agm_gaussian_rational_prec_round_ref(
        &y, &x, prec_re, prec_im, rm_re, rm_im,
    );
    assert_eq!(
        ComparableComplexBigExponentFloatRef(&z_alt),
        ComparableComplexBigExponentFloatRef(&z)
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
        let (z_alt, o_re_alt, o_im_alt) = ComplexBigExponentFloat::agm_gaussian_rational_prec_round(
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
    let (z_alt, o_re_alt, o_im_alt) = ComplexBigExponentFloat::agm_gaussian_rational_prec_round(
        -&x, -&y, prec_re, prec_im, -rm_re, -rm_im,
    );
    assert_eq!(z_alt, -&z);
    assert_eq!(o_re_alt, o_re.reverse());
    assert_eq!(o_im_alt, o_im.reverse());
    if x.is_real() && y.is_real() && x.real() > 0u32 && y.real() > 0u32 {
        // - agrees with the real function
        let (w, o) = BigExponentFloat::agm_rational_prec_round(x.real(), y.real(), prec_re, rm_re);
        assert_eq!(z.real, w);
        assert_eq!(o_re, o);
        assert_eq!(z.imaginary, 0u32);
        assert_eq!(o_im, Equal);
    }
    if let (Ok(x), Ok(y)) = (
        ComplexBigExponentFloat::try_from(&x),
        ComplexBigExponentFloat::try_from(&y),
    ) {
        // - agrees with the function of `ComplexBigExponentFloat`s, if x and y can be converted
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
    let (z, o_re, o_im) =
        ComplexBigExponentFloat::agm_gaussian_rational_prec_ref(&x, &y, prec_re, prec_im);
    assert!(z.is_valid());
    let (z_alt, o_re_alt, o_im_alt) =
        ComplexBigExponentFloat::agm_gaussian_rational_prec(x.clone(), y.clone(), prec_re, prec_im);
    assert_eq!(
        ComparableComplexBigExponentFloatRef(&z_alt),
        ComparableComplexBigExponentFloatRef(&z)
    );
    assert_eq!(o_re_alt, o_re);
    assert_eq!(o_im_alt, o_im);
    let (z_alt, o_re_alt, o_im_alt) = ComplexBigExponentFloat::agm_gaussian_rational_prec_round_ref(
        &x, &y, prec_re, prec_im, Nearest, Nearest,
    );
    assert_eq!(
        ComparableComplexBigExponentFloatRef(&z_alt),
        ComparableComplexBigExponentFloatRef(&z)
    );
    assert_eq!(o_re_alt, o_re);
    assert_eq!(o_im_alt, o_im);
}

#[test]
fn agm_gaussian_rational_prec_properties() {
    gaussian_rational_pair_power_part_precs_gen()
        .test_properties(agm_gaussian_rational_prec_helper);
}
