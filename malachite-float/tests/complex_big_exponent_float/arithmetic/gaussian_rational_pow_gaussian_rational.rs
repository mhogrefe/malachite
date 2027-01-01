// Copyright © 2027 Mikhail Hogrefe
//
// This file is part of Malachite.
//
// Malachite is free software: you can redistribute it and/or modify it under the terms of the GNU
// Lesser General Public License (LGPL) as published by the Free Software Foundation; either version
// 3 of the License, or (at your option) any later version. See <https://www.gnu.org/licenses/>.

use core::str::FromStr;
use malachite_base::num::arithmetic::traits::{Conjugate, Pow};
use malachite_base::rounding_modes::RoundingMode::{self, *};
use malachite_float::ComplexBigExponentFloat;
use malachite_float::complex_big_exponent_float::ComparableComplexBigExponentFloatRef;
use malachite_float::test_util::generators::{
    gaussian_rational_pair_power_part_precs_and_rms_gen,
    gaussian_rational_pair_power_part_precs_gen,
};
use malachite_q::gaussian_rational::GaussianRational;
use std::cmp::Ordering::{self, *};

#[test]
fn test_gaussian_rational_pow_gaussian_rational_prec_round() {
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
            ComplexBigExponentFloat::gaussian_rational_pow_gaussian_rational_prec_round(
                x.clone(),
                y.clone(),
                prec_re,
                prec_im,
                rm_re,
                rm_im,
            ),
            ComplexBigExponentFloat::gaussian_rational_pow_gaussian_rational_prec_round_ref(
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
        "0.25+0.50i",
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
        "0.50+0.25i",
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
        "0.25+0.50i",
        Less,
        Greater,
    );
    test(
        "-2/3+i/5",
        "1/3+i/7",
        1,
        1,
        Up,
        Down,
        "0.50+0.25i",
        Greater,
        Less,
    );
    test(
        "-2/3+i/5",
        "1/3+i/7",
        1,
        1,
        Nearest,
        Nearest,
        "0.25+0.50i",
        Less,
        Greater,
    );
    test(
        "-2/3+i/5",
        "1/3+i/7",
        1,
        100,
        Floor,
        Ceiling,
        "0.25+0.4613819635383962925739724465306i",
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
        "0.50+0.46138196353839629257397244653024i",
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
        "0.25+0.4613819635383962925739724465306i",
        Less,
        Greater,
    );
    test(
        "-2/3+i/5",
        "1/3+i/7",
        1,
        100,
        Up,
        Down,
        "0.50+0.46138196353839629257397244653024i",
        Greater,
        Less,
    );
    test(
        "-2/3+i/5",
        "1/3+i/7",
        1,
        100,
        Nearest,
        Nearest,
        "0.25+0.46138196353839629257397244653024i",
        Less,
        Less,
    );
    test(
        "-2/3+i/5",
        "1/3+i/7",
        100,
        1,
        Floor,
        Ceiling,
        "0.36742734073210101090887673480126+0.50i",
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
        "0.3674273407321010109088767348017+0.25i",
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
        "0.36742734073210101090887673480126+0.50i",
        Less,
        Greater,
    );
    test(
        "-2/3+i/5",
        "1/3+i/7",
        100,
        1,
        Up,
        Down,
        "0.3674273407321010109088767348017+0.25i",
        Greater,
        Less,
    );
    test(
        "-2/3+i/5",
        "1/3+i/7",
        100,
        1,
        Nearest,
        Nearest,
        "0.36742734073210101090887673480126+0.50i",
        Less,
        Greater,
    );
    test(
        "-2/3+i/5",
        "1/3+i/7",
        20,
        53,
        Floor,
        Ceiling,
        "0.3674269+0.46138196353839633i",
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
        "0.36742735+0.46138196353839628i",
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
        "0.3674269+0.46138196353839633i",
        Less,
        Greater,
    );
    test(
        "-2/3+i/5",
        "1/3+i/7",
        20,
        53,
        Up,
        Down,
        "0.36742735+0.46138196353839628i",
        Greater,
        Less,
    );
    test(
        "-2/3+i/5",
        "1/3+i/7",
        20,
        53,
        Nearest,
        Nearest,
        "0.36742735+0.46138196353839628i",
        Greater,
        Less,
    );
    test("0", "0", 10, 5, Nearest, Floor, "1.0", Equal, Equal);
    test("0", "1", 10, 5, Nearest, Floor, "0.0", Equal, Equal);
    test("0", "-1", 10, 5, Nearest, Floor, "NaN+NaN*i", Equal, Equal);
    test("0", "2", 10, 5, Nearest, Floor, "0.0", Equal, Equal);
    test("0", "1/2", 10, 5, Nearest, Floor, "0.0", Equal, Equal);
    test(
        "0",
        "-1/2",
        10,
        5,
        Nearest,
        Floor,
        "NaN+NaN*i",
        Equal,
        Equal,
    );
    test("0", "1/3", 10, 5, Nearest, Floor, "0.0", Equal, Equal);
    test("0", "2/3", 10, 5, Nearest, Floor, "0.0", Equal, Equal);
    test(
        "0",
        "-5/6",
        10,
        5,
        Nearest,
        Floor,
        "NaN+NaN*i",
        Equal,
        Equal,
    );
    test("0", "i", 10, 5, Nearest, Floor, "NaN+NaN*i", Equal, Equal);
    test("0", "i/3", 10, 5, Nearest, Floor, "NaN+NaN*i", Equal, Equal);
    test("0", "1/3+i/2", 10, 5, Nearest, Floor, "0.0", Equal, Equal);
    test("1", "0", 10, 5, Nearest, Floor, "1.0", Equal, Equal);
    test("1", "1", 10, 5, Nearest, Floor, "1.0", Equal, Equal);
    test("1", "-1", 10, 5, Nearest, Floor, "1.0", Equal, Equal);
    test("1", "2", 10, 5, Nearest, Floor, "1.0", Equal, Equal);
    test("1", "1/2", 10, 5, Nearest, Floor, "1.0", Equal, Equal);
    test("1", "-1/2", 10, 5, Nearest, Floor, "1.0", Equal, Equal);
    test("1", "1/3", 10, 5, Nearest, Floor, "1.0", Equal, Equal);
    test("1", "2/3", 10, 5, Nearest, Floor, "1.0", Equal, Equal);
    test("1", "-5/6", 10, 5, Nearest, Floor, "1.0", Equal, Equal);
    test("1", "i", 10, 5, Nearest, Floor, "1.0", Equal, Equal);
    test("1", "i/3", 10, 5, Nearest, Floor, "1.0", Equal, Equal);
    test("1", "1/3+i/2", 10, 5, Nearest, Floor, "1.0", Equal, Equal);
    test("-1", "0", 10, 5, Nearest, Floor, "1.0", Equal, Equal);
    test("-1", "1", 10, 5, Nearest, Floor, "-1.0", Equal, Equal);
    test("-1", "-1", 10, 5, Nearest, Floor, "-1.0", Equal, Equal);
    test("-1", "2", 10, 5, Nearest, Floor, "1.0", Equal, Equal);
    test("-1", "1/2", 10, 5, Nearest, Floor, "1.0i", Equal, Equal);
    test("-1", "-1/2", 10, 5, Nearest, Floor, "-1.0i", Equal, Equal);
    test(
        "-1",
        "1/3",
        10,
        5,
        Nearest,
        Floor,
        "0.50+0.844i",
        Equal,
        Less,
    );
    test(
        "-1",
        "2/3",
        10,
        5,
        Nearest,
        Floor,
        "-0.50+0.844i",
        Equal,
        Less,
    );
    test(
        "-1",
        "-5/6",
        10,
        5,
        Nearest,
        Floor,
        "-0.86621-0.50i",
        Less,
        Equal,
    );
    test("-1", "i", 10, 5, Nearest, Floor, "0.04321", Less, Equal);
    test(
        "-1", "i/3", 10, 5, Nearest, Floor, "0.35107", Greater, Equal,
    );
    test(
        "-1",
        "1/3+i/2",
        10,
        5,
        Nearest,
        Floor,
        "0.10388+0.180i",
        Less,
        Less,
    );
    test("i", "0", 10, 5, Nearest, Floor, "1.0", Equal, Equal);
    test("i", "1", 10, 5, Nearest, Floor, "1.0i", Equal, Equal);
    test("i", "-1", 10, 5, Nearest, Floor, "-1.0i", Equal, Equal);
    test("i", "2", 10, 5, Nearest, Floor, "-1.0", Equal, Equal);
    test(
        "i",
        "1/2",
        10,
        5,
        Nearest,
        Floor,
        "0.7070+0.688i",
        Less,
        Less,
    );
    test(
        "i",
        "-1/2",
        10,
        5,
        Nearest,
        Floor,
        "0.7070-0.719i",
        Less,
        Less,
    );
    test(
        "i",
        "1/3",
        10,
        5,
        Nearest,
        Floor,
        "0.86621+0.50i",
        Greater,
        Equal,
    );
    test(
        "i",
        "2/3",
        10,
        5,
        Nearest,
        Floor,
        "0.50+0.844i",
        Equal,
        Less,
    );
    test(
        "i",
        "-5/6",
        10,
        5,
        Nearest,
        Floor,
        "0.2588-0.969i",
        Less,
        Less,
    );
    test("i", "i", 10, 5, Nearest, Floor, "0.20776", Less, Equal);
    test("i", "i/3", 10, 5, Nearest, Floor, "0.59277", Greater, Equal);
    test(
        "i",
        "1/3+i/2",
        10,
        5,
        Nearest,
        Floor,
        "0.39502+0.227i",
        Greater,
        Less,
    );
    test("-i", "0", 10, 5, Nearest, Floor, "1.0", Equal, Equal);
    test("-i", "1", 10, 5, Nearest, Floor, "-1.0i", Equal, Equal);
    test("-i", "-1", 10, 5, Nearest, Floor, "1.0i", Equal, Equal);
    test("-i", "2", 10, 5, Nearest, Floor, "-1.0", Equal, Equal);
    test(
        "-i",
        "1/2",
        10,
        5,
        Nearest,
        Floor,
        "0.7070-0.719i",
        Less,
        Less,
    );
    test(
        "-i",
        "-1/2",
        10,
        5,
        Nearest,
        Floor,
        "0.7070+0.688i",
        Less,
        Less,
    );
    test(
        "-i",
        "1/3",
        10,
        5,
        Nearest,
        Floor,
        "0.86621-0.50i",
        Greater,
        Equal,
    );
    test(
        "-i",
        "2/3",
        10,
        5,
        Nearest,
        Floor,
        "0.50-0.88i",
        Equal,
        Less,
    );
    test(
        "-i",
        "-5/6",
        10,
        5,
        Nearest,
        Floor,
        "0.2588+0.938i",
        Less,
        Less,
    );
    test("-i", "i", 10, 5, Nearest, Floor, "4.812", Greater, Equal);
    test("-i", "i/3", 10, 5, Nearest, Floor, "1.69", Less, Equal);
    test(
        "-i",
        "1/3+i/2",
        10,
        5,
        Nearest,
        Floor,
        "1.9004-1.12i",
        Greater,
        Less,
    );
    test("2/3", "0", 10, 5, Nearest, Floor, "1.0", Equal, Equal);
    test("2/3", "1", 10, 5, Nearest, Floor, "0.66699", Greater, Equal);
    test("2/3", "-1", 10, 5, Nearest, Floor, "1.5", Equal, Equal);
    test("2/3", "2", 10, 5, Nearest, Floor, "0.4443", Less, Equal);
    test("2/3", "1/2", 10, 5, Nearest, Floor, "0.8164", Less, Equal);
    test("2/3", "-1/2", 10, 5, Nearest, Floor, "1.2246", Less, Equal);
    test(
        "2/3", "1/3", 10, 5, Nearest, Floor, "0.87402", Greater, Equal,
    );
    test("2/3", "2/3", 10, 5, Nearest, Floor, "0.76270", Less, Equal);
    test(
        "2/3", "-5/6", 10, 5, Nearest, Floor, "1.402", Greater, Equal,
    );
    test(
        "2/3",
        "i",
        10,
        5,
        Nearest,
        Floor,
        "0.91895-0.406i",
        Greater,
        Less,
    );
    test(
        "2/3",
        "i/3",
        10,
        5,
        Nearest,
        Floor,
        "0.99121-0.141i",
        Greater,
        Less,
    );
    test(
        "2/3",
        "1/3+i/2",
        10,
        5,
        Nearest,
        Floor,
        "0.8555-0.180i",
        Less,
        Less,
    );
    test("-2/3", "0", 10, 5, Nearest, Floor, "1.0", Equal, Equal);
    test("-2/3", "1", 10, 5, Nearest, Floor, "-0.66699", Less, Equal);
    test("-2/3", "-1", 10, 5, Nearest, Floor, "-1.5", Equal, Equal);
    test("-2/3", "2", 10, 5, Nearest, Floor, "0.4443", Less, Equal);
    test("-2/3", "1/2", 10, 5, Nearest, Floor, "0.812i", Equal, Less);
    test("-2/3", "-1/2", 10, 5, Nearest, Floor, "-1.2i", Equal, Less);
    test(
        "-2/3",
        "1/3",
        10,
        5,
        Nearest,
        Floor,
        "0.43701+0.75i",
        Greater,
        Less,
    );
    test(
        "-2/3",
        "2/3",
        10,
        5,
        Nearest,
        Floor,
        "-0.38135+0.656i",
        Greater,
        Less,
    );
    test(
        "-2/3",
        "-5/6",
        10,
        5,
        Nearest,
        Floor,
        "-1.215-0.719i",
        Less,
        Less,
    );
    test(
        "-2/3",
        "i",
        10,
        5,
        Nearest,
        Floor,
        "0.039734-0.0176i",
        Greater,
        Less,
    );
    test(
        "-2/3",
        "i/3",
        10,
        5,
        Nearest,
        Floor,
        "0.3477-0.0488i",
        Less,
        Less,
    );
    test(
        "-2/3",
        "1/3+i/2",
        10,
        5,
        Nearest,
        Floor,
        "0.1206+0.133i",
        Less,
        Less,
    );
    test("-2", "0", 10, 5, Nearest, Floor, "1.0", Equal, Equal);
    test("-2", "1", 10, 5, Nearest, Floor, "-2.0", Equal, Equal);
    test("-2", "-1", 10, 5, Nearest, Floor, "-0.50", Equal, Equal);
    test("-2", "2", 10, 5, Nearest, Floor, "4.0", Equal, Equal);
    test("-2", "1/2", 10, 5, Nearest, Floor, "1.38i", Equal, Less);
    test("-2", "-1/2", 10, 5, Nearest, Floor, "-0.719i", Equal, Less);
    test(
        "-2",
        "1/3",
        10,
        5,
        Nearest,
        Floor,
        "0.62988+1.06i",
        Less,
        Less,
    );
    test(
        "-2",
        "2/3",
        10,
        5,
        Nearest,
        Floor,
        "-0.79395+1.31i",
        Less,
        Less,
    );
    test(
        "-2",
        "-5/6",
        10,
        5,
        Nearest,
        Floor,
        "-0.48584-0.281i",
        Greater,
        Less,
    );
    test(
        "-2",
        "i",
        10,
        5,
        Nearest,
        Floor,
        "0.033264+0.027i",
        Greater,
        Less,
    );
    test(
        "-2",
        "i/3",
        10,
        5,
        Nearest,
        Floor,
        "0.3418+0.078i",
        Greater,
        Less,
    );
    test(
        "-2",
        "1/3+i/2",
        10,
        5,
        Nearest,
        Floor,
        "0.04614+0.25i",
        Greater,
        Less,
    );
    test("-8", "0", 10, 5, Nearest, Floor, "1.0", Equal, Equal);
    test("-8", "1", 10, 5, Nearest, Floor, "-8.0", Equal, Equal);
    test("-8", "-1", 10, 5, Nearest, Floor, "-0.12", Equal, Equal);
    test("-8", "2", 10, 5, Nearest, Floor, "64.0", Equal, Equal);
    test("-8", "1/2", 10, 5, Nearest, Floor, "2.75i", Equal, Less);
    test("-8", "-1/2", 10, 5, Nearest, Floor, "-0.359i", Equal, Less);
    test("-8", "1/3", 10, 5, Nearest, Floor, "1.0+1.69i", Equal, Less);
    test(
        "-8",
        "2/3",
        10,
        5,
        Nearest,
        Floor,
        "-2.0+3.38i",
        Equal,
        Less,
    );
    test(
        "-8",
        "-5/6",
        10,
        5,
        Nearest,
        Floor,
        "-0.15308-0.0898i",
        Greater,
        Less,
    );
    test(
        "-8",
        "i",
        10,
        5,
        Nearest,
        Floor,
        "-0.02106+0.0371i",
        Less,
        Less,
    );
    test(
        "-8",
        "i/3",
        10,
        5,
        Nearest,
        Floor,
        "0.27002+0.22i",
        Greater,
        Less,
    );
    test(
        "-8",
        "1/3+i/2",
        10,
        5,
        Nearest,
        Floor,
        "-0.2051+0.359i",
        Greater,
        Less,
    );
    test("-27/8", "0", 10, 5, Nearest, Floor, "1.0", Equal, Equal);
    test("-27/8", "1", 10, 5, Nearest, Floor, "-3.38", Equal, Equal);
    test(
        "-27/8", "-1", 10, 5, Nearest, Floor, "-0.29639", Less, Equal,
    );
    test("-27/8", "2", 10, 5, Nearest, Floor, "11.391", Equal, Equal);
    test("-27/8", "1/2", 10, 5, Nearest, Floor, "1.81i", Equal, Less);
    test(
        "-27/8", "-1/2", 10, 5, Nearest, Floor, "-0.562i", Equal, Less,
    );
    test(
        "-27/8",
        "1/3",
        10,
        5,
        Nearest,
        Floor,
        "0.75+1.2i",
        Equal,
        Less,
    );
    test(
        "-27/8",
        "2/3",
        10,
        5,
        Nearest,
        Floor,
        "-1.12+1.94i",
        Equal,
        Less,
    );
    test(
        "-27/8",
        "-5/6",
        10,
        5,
        Nearest,
        Floor,
        "-0.3145-0.19i",
        Less,
        Less,
    );
    test(
        "-27/8",
        "i",
        10,
        5,
        Nearest,
        Floor,
        "0.014999+0.039i",
        Greater,
        Less,
    );
    test(
        "-27/8",
        "i/3",
        10,
        5,
        Nearest,
        Floor,
        "0.3223+0.133i",
        Less,
        Less,
    );
    test(
        "-27/8",
        "1/3+i/2",
        10,
        5,
        Nearest,
        Floor,
        "-0.026337+0.297i",
        Greater,
        Less,
    );
    test("2i/3", "0", 10, 5, Nearest, Floor, "1.0", Equal, Equal);
    test("2i/3", "1", 10, 5, Nearest, Floor, "0.656i", Equal, Less);
    test("2i/3", "-1", 10, 5, Nearest, Floor, "-1.5i", Equal, Equal);
    test(
        "2i/3", "2", 10, 5, Nearest, Floor, "-0.4443", Greater, Equal,
    );
    test(
        "2i/3",
        "1/2",
        10,
        5,
        Nearest,
        Floor,
        "0.57715+0.562i",
        Less,
        Less,
    );
    test(
        "2i/3",
        "-1/2",
        10,
        5,
        Nearest,
        Floor,
        "0.86621-0.88i",
        Greater,
        Less,
    );
    test(
        "2i/3",
        "1/3",
        10,
        5,
        Nearest,
        Floor,
        "0.75684+0.422i",
        Greater,
        Less,
    );
    test(
        "2i/3",
        "2/3",
        10,
        5,
        Nearest,
        Floor,
        "0.38135+0.656i",
        Less,
        Less,
    );
    test(
        "2i/3",
        "-5/6",
        10,
        5,
        Nearest,
        Floor,
        "0.36279-1.38i",
        Less,
        Less,
    );
    test(
        "2i/3",
        "i",
        10,
        5,
        Nearest,
        Floor,
        "0.1909-0.0820i",
        Less,
        Less,
    );
    test(
        "2i/3",
        "i/3",
        10,
        5,
        Nearest,
        Floor,
        "0.58691-0.0820i",
        Less,
        Less,
    );
    test(
        "2i/3",
        "1/3+i/2",
        10,
        5,
        Nearest,
        Floor,
        "0.3779+0.12i",
        Less,
        Less,
    );
    test("1/3+i/3", "0", 10, 5, Nearest, Floor, "1.0", Equal, Equal);
    test(
        "1/3+i/3",
        "1",
        10,
        5,
        Nearest,
        Floor,
        "0.33350+0.328i",
        Greater,
        Less,
    );
    test(
        "1/3+i/3", "-1", 10, 5, Nearest, Floor, "1.5-1.5i", Equal, Equal,
    );
    test("1/3+i/3", "2", 10, 5, Nearest, Floor, "0.22i", Equal, Less);
    test(
        "1/3+i/3",
        "1/2",
        10,
        5,
        Nearest,
        Floor,
        "0.6348+0.25i",
        Greater,
        Less,
    );
    test(
        "1/3+i/3",
        "-1/2",
        10,
        5,
        Nearest,
        Floor,
        "1.3457-0.562i",
        Greater,
        Less,
    );
    test(
        "1/3+i/3",
        "1/3",
        10,
        5,
        Nearest,
        Floor,
        "0.7520+0.195i",
        Greater,
        Less,
    );
    test(
        "1/3+i/3",
        "2/3",
        10,
        5,
        Nearest,
        Floor,
        "0.52441+0.297i",
        Less,
        Less,
    );
    test(
        "1/3+i/3",
        "-5/6",
        10,
        5,
        Nearest,
        Floor,
        "1.484-1.19i",
        Less,
        Less,
    );
    test(
        "1/3+i/3",
        "i",
        10,
        5,
        Nearest,
        Floor,
        "0.3330-0.31i",
        Greater,
        Less,
    );
    test(
        "1/3+i/3",
        "i/3",
        10,
        5,
        Nearest,
        Floor,
        "0.7461-0.195i",
        Greater,
        Less,
    );
    test(
        "1/3+i/3",
        "1/3+i/2",
        10,
        5,
        Nearest,
        Floor,
        "0.52246-0.0605i",
        Greater,
        Less,
    );
    test("-1/3+i/3", "0", 10, 5, Nearest, Floor, "1.0", Equal, Equal);
    test(
        "-1/3+i/3",
        "1",
        10,
        5,
        Nearest,
        Floor,
        "-0.33350+0.328i",
        Less,
        Less,
    );
    test(
        "-1/3+i/3",
        "-1",
        10,
        5,
        Nearest,
        Floor,
        "-1.5-1.5i",
        Equal,
        Equal,
    );
    test(
        "-1/3+i/3", "2", 10, 5, Nearest, Floor, "-0.227i", Equal, Less,
    );
    test(
        "-1/3+i/3",
        "1/2",
        10,
        5,
        Nearest,
        Floor,
        "0.2627+0.62i",
        Less,
        Less,
    );
    test(
        "-1/3+i/3",
        "-1/2",
        10,
        5,
        Nearest,
        Floor,
        "0.55762-1.38i",
        Greater,
        Less,
    );
    test(
        "-1/3+i/3",
        "1/3",
        10,
        5,
        Nearest,
        Floor,
        "0.5508+0.531i",
        Greater,
        Less,
    );
    test(
        "-1/3+i/3", "2/3", 10, 5, Nearest, Floor, "0.594i", Equal, Less,
    );
    test(
        "-1/3+i/3",
        "-5/6",
        10,
        5,
        Nearest,
        Floor,
        "-0.71582-1.8i",
        Greater,
        Less,
    );
    test(
        "-1/3+i/3",
        "i",
        10,
        5,
        Nearest,
        Floor,
        "0.069214-0.0664i",
        Less,
        Less,
    );
    test(
        "-1/3+i/3",
        "i/3",
        10,
        5,
        Nearest,
        Floor,
        "0.44189-0.113i",
        Greater,
        Less,
    );
    test(
        "-1/3+i/3",
        "1/3+i/2",
        10,
        5,
        Nearest,
        Floor,
        "0.2197+0.094i",
        Less,
        Less,
    );
    test("3/5+4i/5", "0", 10, 5, Nearest, Floor, "1.0", Equal, Equal);
    test(
        "3/5+4i/5",
        "1",
        10,
        5,
        Nearest,
        Floor,
        "0.5996+0.781i",
        Less,
        Less,
    );
    test(
        "3/5+4i/5",
        "-1",
        10,
        5,
        Nearest,
        Floor,
        "0.5996-0.812i",
        Less,
        Less,
    );
    test(
        "3/5+4i/5",
        "2",
        10,
        5,
        Nearest,
        Floor,
        "-0.27979+0.938i",
        Greater,
        Less,
    );
    test(
        "3/5+4i/5",
        "1/2",
        10,
        5,
        Nearest,
        Floor,
        "0.8945+0.44i",
        Greater,
        Less,
    );
    test(
        "3/5+4i/5",
        "-1/2",
        10,
        5,
        Nearest,
        Floor,
        "0.8945-0.453i",
        Greater,
        Less,
    );
    test(
        "3/5+4i/5",
        "1/3",
        10,
        5,
        Nearest,
        Floor,
        "0.95215+0.297i",
        Less,
        Less,
    );
    test(
        "3/5+4i/5",
        "2/3",
        10,
        5,
        Nearest,
        Floor,
        "0.8145+0.562i",
        Less,
        Less,
    );
    test(
        "3/5+4i/5",
        "-5/6",
        10,
        5,
        Nearest,
        Floor,
        "0.71582-0.719i",
        Less,
        Less,
    );
    test(
        "3/5+4i/5", "i", 10, 5, Nearest, Floor, "0.3955", Less, Equal,
    );
    test(
        "3/5+4i/5", "i/3", 10, 5, Nearest, Floor, "0.734", Greater, Equal,
    );
    test(
        "3/5+4i/5",
        "1/3+i/2",
        10,
        5,
        Nearest,
        Floor,
        "0.5996+0.19i",
        Greater,
        Less,
    );
    test(
        "-7/25+24i/25",
        "0",
        10,
        5,
        Nearest,
        Floor,
        "1.0",
        Equal,
        Equal,
    );
    test(
        "-7/25+24i/25",
        "1",
        10,
        5,
        Nearest,
        Floor,
        "-0.27979+0.938i",
        Greater,
        Less,
    );
    test(
        "-7/25+24i/25",
        "-1",
        10,
        5,
        Nearest,
        Floor,
        "-0.27979-0.969i",
        Greater,
        Less,
    );
    test(
        "-7/25+24i/25",
        "2",
        10,
        5,
        Nearest,
        Floor,
        "-0.84277-0.562i",
        Greater,
        Less,
    );
    test(
        "-7/25+24i/25",
        "1/2",
        10,
        5,
        Nearest,
        Floor,
        "0.5996+0.781i",
        Less,
        Less,
    );
    test(
        "-7/25+24i/25",
        "-1/2",
        10,
        5,
        Nearest,
        Floor,
        "0.5996-0.812i",
        Less,
        Less,
    );
    test(
        "-7/25+24i/25",
        "1/3",
        10,
        5,
        Nearest,
        Floor,
        "0.8145+0.562i",
        Less,
        Less,
    );
    test(
        "-7/25+24i/25",
        "2/3",
        10,
        5,
        Nearest,
        Floor,
        "0.328+0.938i",
        Less,
        Less,
    );
    test(
        "-7/25+24i/25",
        "-5/6",
        10,
        5,
        Nearest,
        Floor,
        "0.025299-1.0i",
        Less,
        Less,
    );
    test(
        "-7/25+24i/25",
        "i",
        10,
        5,
        Nearest,
        Floor,
        "0.15649",
        Less,
        Equal,
    );
    test(
        "-7/25+24i/25",
        "i/3",
        10,
        5,
        Nearest,
        Floor,
        "0.5391",
        Greater,
        Equal,
    );
    test(
        "-7/25+24i/25",
        "1/3+i/2",
        10,
        5,
        Nearest,
        Floor,
        "0.3223+0.227i",
        Less,
        Less,
    );
    test("2/3-i/5", "0", 10, 5, Nearest, Floor, "1.0", Equal, Equal);
    test(
        "2/3-i/5",
        "1",
        10,
        5,
        Nearest,
        Floor,
        "0.66699-0.203i",
        Greater,
        Less,
    );
    test(
        "2/3-i/5",
        "-1",
        10,
        5,
        Nearest,
        Floor,
        "1.3770+0.406i",
        Greater,
        Less,
    );
    test(
        "2/3-i/5",
        "2",
        10,
        5,
        Nearest,
        Floor,
        "0.4043-0.281i",
        Less,
        Less,
    );
    test(
        "2/3-i/5",
        "1/2",
        10,
        5,
        Nearest,
        Floor,
        "0.82520-0.12i",
        Less,
        Less,
    );
    test(
        "2/3-i/5",
        "-1/2",
        10,
        5,
        Nearest,
        Floor,
        "1.1855+0.172i",
        Less,
        Less,
    );
    test(
        "2/3-i/5",
        "1/3",
        10,
        5,
        Nearest,
        Floor,
        "0.88184-0.0898i",
        Less,
        Less,
    );
    test(
        "2/3-i/5",
        "2/3",
        10,
        5,
        Nearest,
        Floor,
        "0.77051-0.16i",
        Less,
        Less,
    );
    test(
        "2/3-i/5",
        "-5/6",
        10,
        5,
        Nearest,
        Floor,
        "1.31+0.31i",
        Less,
        Less,
    );
    test(
        "2/3-i/5",
        "i",
        10,
        5,
        Nearest,
        Floor,
        "1.2520-0.484i",
        Greater,
        Less,
    );
    test(
        "2/3-i/5",
        "i/3",
        10,
        5,
        Nearest,
        Floor,
        "1.09-0.133i",
        Less,
        Less,
    );
    test(
        "2/3-i/5",
        "1/3+i/2",
        10,
        5,
        Nearest,
        Floor,
        "0.98535-0.297i",
        Less,
        Less,
    );
    test(
        "-8",
        "1/3",
        5,
        10,
        Floor,
        Ceiling,
        "1.0+1.7324i",
        Equal,
        Greater,
    );
    test(
        "-8", "1/3", 60, 3, Nearest, Nearest, "1.0+1.8i", Equal, Greater,
    );
    test(
        "-27",
        "1/6",
        5,
        10,
        Floor,
        Ceiling,
        "1.5+0.86621i",
        Equal,
        Greater,
    );
    test(
        "-27",
        "1/6",
        60,
        3,
        Nearest,
        Nearest,
        "1.5+0.88i",
        Equal,
        Greater,
    );
    test(
        "-27/8",
        "5/6",
        5,
        10,
        Floor,
        Ceiling,
        "-2.5+1.379i",
        Less,
        Greater,
    );
    test(
        "-27/8",
        "5/6",
        60,
        3,
        Nearest,
        Nearest,
        "-2.3864853865045978949+1.5i",
        Less,
        Greater,
    );
    test(
        "-27/8",
        "-7/6",
        5,
        10,
        Floor,
        Ceiling,
        "-0.211+0.12097i",
        Less,
        Greater,
    );
    test(
        "-27/8",
        "-7/6",
        60,
        3,
        Nearest,
        Nearest,
        "-0.2095131203515696369+0.12i",
        Greater,
        Greater,
    );
    test(
        "i",
        "1/3",
        5,
        10,
        Floor,
        Ceiling,
        "0.844+0.50i",
        Less,
        Equal,
    );
    test(
        "i",
        "1/3",
        60,
        3,
        Nearest,
        Nearest,
        "0.8660254037844386469+0.50i",
        Greater,
        Equal,
    );
    test(
        "i",
        "2/3",
        5,
        10,
        Floor,
        Ceiling,
        "0.50+0.86621i",
        Equal,
        Greater,
    );
    test(
        "i",
        "2/3",
        60,
        3,
        Nearest,
        Nearest,
        "0.50+0.88i",
        Equal,
        Greater,
    );
    test(
        "-1+i", "2/3", 5, 10, Floor, Ceiling, "1.262i", Equal, Greater,
    );
    test("-1+i", "2/3", 60, 3, Nearest, Nearest, "1.2i", Equal, Less);
    test(
        "-7/25+24i/25",
        "1/2",
        5,
        10,
        Floor,
        Ceiling,
        "0.594+0.8008i",
        Less,
        Greater,
    );
    test(
        "-7/25+24i/25",
        "1/2",
        60,
        3,
        Nearest,
        Nearest,
        "0.6000000000000000003+0.75i",
        Greater,
        Less,
    );
    test(
        "-7/25+24i/25",
        "-3/2",
        5,
        10,
        Floor,
        Ceiling,
        "-0.938-0.352i",
        Less,
        Greater,
    );
    test(
        "-7/25+24i/25",
        "-3/2",
        60,
        3,
        Nearest,
        Nearest,
        "-0.9360000000000000004-0.38i",
        Less,
        Less,
    );
    test(
        "-2+2i", "1/3", 5, 10, Floor, Ceiling, "1.0+1.0i", Equal, Equal,
    );
    test(
        "-2+2i", "1/3", 60, 3, Nearest, Nearest, "1.0+1.0i", Equal, Equal,
    );
    test(
        "-11-2i",
        "1/3",
        5,
        10,
        Floor,
        Ceiling,
        "1.19-1.8652i",
        Less,
        Greater,
    );
    test(
        "-11-2i",
        "1/3",
        60,
        3,
        Nearest,
        Nearest,
        "1.232050807568877294-1.8i",
        Greater,
        Greater,
    );
    test(
        "-527-336i",
        "1/8",
        5,
        10,
        Floor,
        Ceiling,
        "2.0-0.7070i",
        Less,
        Greater,
    );
    test(
        "-527-336i",
        "1/8",
        60,
        3,
        Nearest,
        Nearest,
        "2.121320343559642572-0.75i",
        Less,
        Less,
    );
    test("1/2+i/2", "-4", 5, 10, Floor, Ceiling, "-4.0", Equal, Equal);
    test(
        "1/2+i/2", "-4", 60, 3, Nearest, Nearest, "-4.0", Equal, Equal,
    );
    test(
        "3/5+4i/5", "i/3", 5, 10, Floor, Ceiling, "0.719", Less, Equal,
    );
    test(
        "3/5+4i/5",
        "i/3",
        60,
        3,
        Nearest,
        Nearest,
        "0.734108525787705218",
        Less,
        Equal,
    );
    test(
        "-1", "1/2+i/3", 5, 10, Floor, Ceiling, "0.35107i", Equal, Greater,
    );
    test(
        "-1", "1/2+i/3", 60, 3, Nearest, Nearest, "0.38i", Equal, Greater,
    );
    test("8/27", "2/3", 5, 10, Floor, Ceiling, "0.44", Less, Equal);
    test(
        "8/27",
        "2/3",
        60,
        3,
        Nearest,
        Nearest,
        "0.44444444444444444449",
        Greater,
        Equal,
    );
    test(
        "-8/27",
        "7/3",
        5,
        10,
        Floor,
        Ceiling,
        "0.0283+0.050720i",
        Less,
        Greater,
    );
    test(
        "-8/27",
        "7/3",
        60,
        3,
        Nearest,
        Nearest,
        "0.02926383173296753543+0.047i",
        Less,
        Less,
    );
    test(
        "-38/3125+41i/3125",
        "1/5",
        5,
        10,
        Floor,
        Ceiling,
        "0.391+0.2002i",
        Less,
        Greater,
    );
    test(
        "-38/3125+41i/3125",
        "1/5",
        60,
        3,
        Nearest,
        Nearest,
        "0.40000000000000000009+0.19i",
        Greater,
        Less,
    );
    test(
        "-38/3125+41i/3125",
        "-3/5",
        5,
        10,
        Floor,
        Ceiling,
        "2.0-11.0i",
        Equal,
        Equal,
    );
    test(
        "-38/3125+41i/3125",
        "-3/5",
        60,
        3,
        Nearest,
        Nearest,
        "2.0-12.0i",
        Equal,
        Less,
    );
    test(
        "2/3-i/5",
        "7",
        5,
        10,
        Floor,
        Ceiling,
        "-0.0371-0.07056i",
        Less,
        Greater,
    );
    test(
        "2/3-i/5",
        "7",
        60,
        3,
        Nearest,
        Nearest,
        "-0.035795694558756287142-0.078i",
        Greater,
        Less,
    );
    test(
        "2/3-i/5",
        "-7",
        5,
        10,
        Floor,
        Ceiling,
        "-5.75+11.28i",
        Less,
        Greater,
    );
    test(
        "2/3-i/5",
        "-7",
        60,
        3,
        Nearest,
        Nearest,
        "-5.716404268276255377+12.0i",
        Greater,
        Greater,
    );
    test(
        "1/3",
        "1000000",
        5,
        10,
        Floor,
        Ceiling,
        "5.41e-477122",
        Less,
        Equal,
    );
    test(
        "1/3",
        "1000000",
        60,
        3,
        Nearest,
        Nearest,
        "5.562632099157128866e-477122",
        Greater,
        Equal,
    );
    test(
        "1/3",
        "-1000001/3",
        5,
        10,
        Floor,
        Ceiling,
        "3.7e159040",
        Less,
        Equal,
    );
    test(
        "1/3",
        "-1000001/3",
        60,
        3,
        Nearest,
        Nearest,
        "3.778159651634946064e159040",
        Less,
        Equal,
    );
    test(
        "2/3+i/7",
        "12345",
        5,
        10,
        Floor,
        Ceiling,
        "-1.27e-2056-3.184e-2054i",
        Less,
        Greater,
    );
    test(
        "2/3+i/7",
        "12345",
        60,
        3,
        Nearest,
        Nearest,
        "-1.2457008202826777436e-2056-3.0e-2054i",
        Greater,
        Greater,
    );
    test(
        "-729/4096",
        "5/12",
        5,
        10,
        Floor,
        Ceiling,
        "0.12+0.4707i",
        Less,
        Greater,
    );
    test(
        "-729/4096",
        "5/12",
        60,
        3,
        Nearest,
        Nearest,
        "0.1260809257736325269+0.50i",
        Greater,
        Greater,
    );
    test("4/9", "-3/2", 5, 10, Floor, Ceiling, "3.38", Equal, Equal);
    test("4/9", "-3/2", 60, 3, Nearest, Nearest, "3.38", Equal, Equal);
    test("-8", "1/3", 5, 10, Exact, Floor, "1.0+1.730i", Equal, Less);
    test("3/5+4i/5", "i/3", 5, 1, Floor, Exact, "0.719", Less, Equal);
    test("1/2+i/2", "-4", 1, 1, Exact, Exact, "-4.0", Equal, Equal);
}

#[test]
fn test_gaussian_rational_pow_gaussian_rational_prec() {
    let test =
        |s, t, prec_re: u64, prec_im: u64, out: &str, o_re_out: Ordering, o_im_out: Ordering| {
            let x = GaussianRational::from_str(s).unwrap();
            let y = GaussianRational::from_str(t).unwrap();
            for (z, o_re, o_im) in [
                ComplexBigExponentFloat::gaussian_rational_pow_gaussian_rational_prec(
                    x.clone(),
                    y.clone(),
                    prec_re,
                    prec_im,
                ),
                ComplexBigExponentFloat::gaussian_rational_pow_gaussian_rational_prec_ref(
                    &x, &y, prec_re, prec_im,
                ),
            ] {
                assert!(z.is_valid());
                assert_eq!(z.to_string(), out);
                assert_eq!(o_re, o_re_out);
                assert_eq!(o_im, o_im_out);
            }
        };
    test("-2/3+i/5", "1/3+i/7", 1, 1, "0.25+0.50i", Less, Greater);
    test(
        "-2/3+i/5",
        "1/3+i/7",
        1,
        100,
        "0.25+0.46138196353839629257397244653024i",
        Less,
        Less,
    );
    test(
        "-2/3+i/5",
        "1/3+i/7",
        100,
        1,
        "0.36742734073210101090887673480126+0.50i",
        Less,
        Greater,
    );
    test(
        "-2/3+i/5",
        "1/3+i/7",
        20,
        53,
        "0.36742735+0.46138196353839628i",
        Greater,
        Less,
    );
    test("0", "0", 10, 5, "1.0", Equal, Equal);
    test("0", "1/3+i/2", 10, 5, "0.0", Equal, Equal);
    test("1", "i/3", 10, 5, "1.0", Equal, Equal);
    test("-1", "i", 10, 5, "0.04321", Less, Equal);
    test("i", "-5/6", 10, 5, "0.2588-0.969i", Less, Less);
    test("-i", "2/3", 10, 5, "0.50-0.88i", Equal, Less);
    test("2/3", "1/3", 10, 5, "0.87402", Greater, Equal);
    test("-2/3", "-1/2", 10, 5, "-1.2i", Equal, Less);
    test("-2", "1/2", 10, 5, "1.44i", Equal, Greater);
    test("-8", "2", 10, 5, "64.0", Equal, Equal);
    test("-27/8", "-1", 10, 5, "-0.29639", Less, Equal);
    test("2i/3", "1", 10, 5, "0.656i", Equal, Less);
    test("1/3+i/3", "0", 10, 5, "1.0", Equal, Equal);
    test(
        "1/3+i/3",
        "1/3+i/2",
        10,
        5,
        "0.52246-0.0605i",
        Greater,
        Less,
    );
    test("-1/3+i/3", "i/3", 10, 5, "0.44189-0.113i", Greater, Less);
    test("3/5+4i/5", "i", 10, 5, "0.3955", Less, Equal);
    test("-7/25+24i/25", "-5/6", 10, 5, "0.025299-1.0i", Less, Less);
    test("2/3-i/5", "2/3", 10, 5, "0.77051-0.148i", Less, Greater);
}

#[test]
#[should_panic]
fn gaussian_rational_pow_gaussian_rational_prec_round_fail_1() {
    let x = GaussianRational::from_str("-2/3+i/5").unwrap();
    let y = GaussianRational::from_str("1/3+i/7").unwrap();
    ComplexBigExponentFloat::gaussian_rational_pow_gaussian_rational_prec_round(
        x, y, 0, 10, Floor, Floor,
    );
}

#[test]
#[should_panic]
fn gaussian_rational_pow_gaussian_rational_prec_round_ref_fail_1() {
    let x = GaussianRational::from_str("-2/3+i/5").unwrap();
    let y = GaussianRational::from_str("1/3+i/7").unwrap();
    ComplexBigExponentFloat::gaussian_rational_pow_gaussian_rational_prec_round_ref(
        &x, &y, 0, 10, Floor, Floor,
    );
}

#[test]
#[should_panic]
fn gaussian_rational_pow_gaussian_rational_prec_round_fail_2() {
    let x = GaussianRational::from_str("-2/3+i/5").unwrap();
    let y = GaussianRational::from_str("1/3+i/7").unwrap();
    ComplexBigExponentFloat::gaussian_rational_pow_gaussian_rational_prec_round(
        x, y, 10, 0, Floor, Floor,
    );
}

#[test]
#[should_panic]
fn gaussian_rational_pow_gaussian_rational_prec_round_ref_fail_2() {
    let x = GaussianRational::from_str("-2/3+i/5").unwrap();
    let y = GaussianRational::from_str("1/3+i/7").unwrap();
    ComplexBigExponentFloat::gaussian_rational_pow_gaussian_rational_prec_round_ref(
        &x, &y, 10, 0, Floor, Floor,
    );
}

#[test]
#[should_panic]
fn gaussian_rational_pow_gaussian_rational_prec_round_fail_3() {
    let x = GaussianRational::from_str("-2/3+i/5").unwrap();
    let y = GaussianRational::from_str("1/3+i/7").unwrap();
    ComplexBigExponentFloat::gaussian_rational_pow_gaussian_rational_prec_round(
        x, y, 5, 5, Exact, Floor,
    );
}

#[test]
#[should_panic]
fn gaussian_rational_pow_gaussian_rational_prec_round_ref_fail_3() {
    let x = GaussianRational::from_str("-2/3+i/5").unwrap();
    let y = GaussianRational::from_str("1/3+i/7").unwrap();
    ComplexBigExponentFloat::gaussian_rational_pow_gaussian_rational_prec_round_ref(
        &x, &y, 5, 5, Exact, Floor,
    );
}

#[test]
#[should_panic]
fn gaussian_rational_pow_gaussian_rational_prec_round_fail_4() {
    let x = GaussianRational::from_str("-2/3+i/5").unwrap();
    let y = GaussianRational::from_str("1/3+i/7").unwrap();
    ComplexBigExponentFloat::gaussian_rational_pow_gaussian_rational_prec_round(
        x, y, 5, 5, Floor, Exact,
    );
}

#[test]
#[should_panic]
fn gaussian_rational_pow_gaussian_rational_prec_round_ref_fail_4() {
    let x = GaussianRational::from_str("-2/3+i/5").unwrap();
    let y = GaussianRational::from_str("1/3+i/7").unwrap();
    ComplexBigExponentFloat::gaussian_rational_pow_gaussian_rational_prec_round_ref(
        &x, &y, 5, 5, Floor, Exact,
    );
}

#[test]
#[should_panic]
fn gaussian_rational_pow_gaussian_rational_prec_fail_1() {
    let x = GaussianRational::from_str("-2/3+i/5").unwrap();
    let y = GaussianRational::from_str("1/3+i/7").unwrap();
    ComplexBigExponentFloat::gaussian_rational_pow_gaussian_rational_prec(x, y, 0, 10);
}

#[test]
#[should_panic]
fn gaussian_rational_pow_gaussian_rational_prec_ref_fail_1() {
    let x = GaussianRational::from_str("-2/3+i/5").unwrap();
    let y = GaussianRational::from_str("1/3+i/7").unwrap();
    ComplexBigExponentFloat::gaussian_rational_pow_gaussian_rational_prec_ref(&x, &y, 0, 10);
}

#[test]
#[should_panic]
fn gaussian_rational_pow_gaussian_rational_prec_fail_2() {
    let x = GaussianRational::from_str("-2/3+i/5").unwrap();
    let y = GaussianRational::from_str("1/3+i/7").unwrap();
    ComplexBigExponentFloat::gaussian_rational_pow_gaussian_rational_prec(x, y, 10, 0);
}

#[test]
#[should_panic]
fn gaussian_rational_pow_gaussian_rational_prec_ref_fail_2() {
    let x = GaussianRational::from_str("-2/3+i/5").unwrap();
    let y = GaussianRational::from_str("1/3+i/7").unwrap();
    ComplexBigExponentFloat::gaussian_rational_pow_gaussian_rational_prec_ref(&x, &y, 10, 0);
}

#[allow(clippy::needless_pass_by_value)]
fn gaussian_rational_pow_gaussian_rational_prec_round_helper(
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
        ComplexBigExponentFloat::gaussian_rational_pow_gaussian_rational_prec_round_ref(
            &x, &y, prec_re, prec_im, rm_re, rm_im,
        );
    assert!(z.is_valid());
    let (z_alt, o_re_alt, o_im_alt) =
        ComplexBigExponentFloat::gaussian_rational_pow_gaussian_rational_prec_round(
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
    // - x^conj(y) = conj(conj(x)^y)
    if x.numerator_ref().imaginary != 0u32 && z.imaginary != 0u32 {
        let (z_alt, o_re_alt, o_im_alt) =
            ComplexBigExponentFloat::gaussian_rational_pow_gaussian_rational_prec_round(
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
    // - agrees with an exact power, if the exponent is a small integer
    if let Ok(n) = i64::try_from(&y)
        && n.unsigned_abs() < 100
        && x != 0u32
    {
        let (z_alt, o_re_alt, o_im_alt) =
            ComplexBigExponentFloat::from_gaussian_rational_prec_round(
                (&x).pow(n),
                prec_re,
                prec_im,
                rm_re,
                rm_im,
            );
        assert_eq!(z_alt, z);
        assert_eq!(o_re_alt, o_re);
        assert_eq!(o_im_alt, o_im);
    }
}

#[test]
fn gaussian_rational_pow_gaussian_rational_prec_round_properties() {
    gaussian_rational_pair_power_part_precs_and_rms_gen()
        .test_properties(gaussian_rational_pow_gaussian_rational_prec_round_helper);
}

#[allow(clippy::needless_pass_by_value)]
fn gaussian_rational_pow_gaussian_rational_prec_helper(
    (x, y, prec_re, prec_im): (GaussianRational, GaussianRational, u64, u64),
) {
    let (z, o_re, o_im) = ComplexBigExponentFloat::gaussian_rational_pow_gaussian_rational_prec_ref(
        &x, &y, prec_re, prec_im,
    );
    assert!(z.is_valid());
    let (z_alt, o_re_alt, o_im_alt) =
        ComplexBigExponentFloat::gaussian_rational_pow_gaussian_rational_prec(
            x.clone(),
            y.clone(),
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
        ComplexBigExponentFloat::gaussian_rational_pow_gaussian_rational_prec_round_ref(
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
fn gaussian_rational_pow_gaussian_rational_prec_properties() {
    gaussian_rational_pair_power_part_precs_gen()
        .test_properties(gaussian_rational_pow_gaussian_rational_prec_helper);
}
