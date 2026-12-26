// Copyright © 2026 Mikhail Hogrefe
//
// This file is part of Malachite.
//
// Malachite is free software: you can redistribute it and/or modify it under the terms of the GNU
// Lesser General Public License (LGPL) as published by the Free Software Foundation; either version
// 3 of the License, or (at your option) any later version. See <https://www.gnu.org/licenses/>.

use core::str::FromStr;
use malachite_base::num::conversion::traits::IsGaussianInteger;
use malachite_base::rounding_modes::RoundingMode::{self, *};
use malachite_float::test_util::generators::{
    complex_float_gen, complex_float_part_precs_and_rms_gen_var_8, complex_float_part_precs_gen,
    complex_float_rms_gen_var_7,
};
use malachite_float::{ComparableComplexFloatRef, ComplexFloat};
use std::cmp::Ordering::{self, *};

#[test]
fn test_round_to_integer_prec_round() {
    let test = |s,
                prec_re: u64,
                prec_im: u64,
                rm_re: RoundingMode,
                rm_im: RoundingMode,
                out: &str,
                o_re_out: Ordering,
                o_im_out: Ordering| {
        let x = ComplexFloat::from_str(s).unwrap();
        for (z, o_re, o_im) in [
            x.round_to_integer_prec_round_ref(prec_re, prec_im, rm_re, rm_im),
            x.round_to_integer_prec_round(prec_re, prec_im, rm_re, rm_im),
        ] {
            assert!(z.is_valid());
            assert_eq!(ComparableComplexFloatRef(&z).to_string(), out);
            assert_eq!(o_re, o_re_out);
            assert_eq!(o_im, o_im_out);
        }
    };
    test("0.0", 1, 20, Floor, Ceiling, "0.0", Equal, Equal);
    test("0.0", 1, 20, Ceiling, Floor, "0.0", Equal, Equal);
    test("0.0", 1, 20, Down, Up, "0.0", Equal, Equal);
    test("0.0", 1, 20, Up, Down, "0.0", Equal, Equal);
    test("0.0", 1, 20, Nearest, Nearest, "0.0", Equal, Equal);
    test("0.0", 20, 2, Floor, Ceiling, "0.0", Equal, Equal);
    test("0.0", 20, 2, Ceiling, Floor, "0.0", Equal, Equal);
    test("0.0", 20, 2, Down, Up, "0.0", Equal, Equal);
    test("0.0", 20, 2, Up, Down, "0.0", Equal, Equal);
    test("0.0", 20, 2, Nearest, Nearest, "0.0", Equal, Equal);
    test(
        "-0.0-0.0i",
        1,
        20,
        Floor,
        Ceiling,
        "-0.0-0.0i",
        Equal,
        Equal,
    );
    test(
        "-0.0-0.0i",
        1,
        20,
        Ceiling,
        Floor,
        "-0.0-0.0i",
        Equal,
        Equal,
    );
    test("-0.0-0.0i", 1, 20, Down, Up, "-0.0-0.0i", Equal, Equal);
    test("-0.0-0.0i", 1, 20, Up, Down, "-0.0-0.0i", Equal, Equal);
    test(
        "-0.0-0.0i",
        1,
        20,
        Nearest,
        Nearest,
        "-0.0-0.0i",
        Equal,
        Equal,
    );
    test(
        "-0.0-0.0i",
        20,
        2,
        Floor,
        Ceiling,
        "-0.0-0.0i",
        Equal,
        Equal,
    );
    test(
        "-0.0-0.0i",
        20,
        2,
        Ceiling,
        Floor,
        "-0.0-0.0i",
        Equal,
        Equal,
    );
    test("-0.0-0.0i", 20, 2, Down, Up, "-0.0-0.0i", Equal, Equal);
    test("-0.0-0.0i", 20, 2, Up, Down, "-0.0-0.0i", Equal, Equal);
    test(
        "-0.0-0.0i",
        20,
        2,
        Nearest,
        Nearest,
        "-0.0-0.0i",
        Equal,
        Equal,
    );
    test(
        "NaN+2.5i",
        1,
        20,
        Floor,
        Ceiling,
        "NaN+3.0000000#20i",
        Equal,
        Greater,
    );
    test(
        "NaN+2.5i",
        1,
        20,
        Ceiling,
        Floor,
        "NaN+2.0000000#20i",
        Equal,
        Less,
    );
    test(
        "NaN+2.5i",
        1,
        20,
        Down,
        Up,
        "NaN+3.0000000#20i",
        Equal,
        Greater,
    );
    test(
        "NaN+2.5i",
        1,
        20,
        Up,
        Down,
        "NaN+2.0000000#20i",
        Equal,
        Less,
    );
    test(
        "NaN+2.5i",
        1,
        20,
        Nearest,
        Nearest,
        "NaN+2.0000000#20i",
        Equal,
        Less,
    );
    test(
        "NaN+2.5i",
        20,
        2,
        Floor,
        Ceiling,
        "NaN+3.0#2i",
        Equal,
        Greater,
    );
    test("NaN+2.5i", 20, 2, Ceiling, Floor, "NaN+2.0#2i", Equal, Less);
    test("NaN+2.5i", 20, 2, Down, Up, "NaN+3.0#2i", Equal, Greater);
    test("NaN+2.5i", 20, 2, Up, Down, "NaN+2.0#2i", Equal, Less);
    test(
        "NaN+2.5i",
        20,
        2,
        Nearest,
        Nearest,
        "NaN+2.0#2i",
        Equal,
        Less,
    );
    test(
        "2.5+NaN*i",
        1,
        20,
        Floor,
        Ceiling,
        "2.0#1+NaN*i",
        Less,
        Equal,
    );
    test(
        "2.5+NaN*i",
        1,
        20,
        Ceiling,
        Floor,
        "4.0#1+NaN*i",
        Greater,
        Equal,
    );
    test("2.5+NaN*i", 1, 20, Down, Up, "2.0#1+NaN*i", Less, Equal);
    test("2.5+NaN*i", 1, 20, Up, Down, "4.0#1+NaN*i", Greater, Equal);
    test(
        "2.5+NaN*i",
        1,
        20,
        Nearest,
        Nearest,
        "2.0#1+NaN*i",
        Less,
        Equal,
    );
    test(
        "2.5+NaN*i",
        20,
        2,
        Floor,
        Ceiling,
        "2.0000000#20+NaN*i",
        Less,
        Equal,
    );
    test(
        "2.5+NaN*i",
        20,
        2,
        Ceiling,
        Floor,
        "3.0000000#20+NaN*i",
        Greater,
        Equal,
    );
    test(
        "2.5+NaN*i",
        20,
        2,
        Down,
        Up,
        "2.0000000#20+NaN*i",
        Less,
        Equal,
    );
    test(
        "2.5+NaN*i",
        20,
        2,
        Up,
        Down,
        "3.0000000#20+NaN*i",
        Greater,
        Equal,
    );
    test(
        "2.5+NaN*i",
        20,
        2,
        Nearest,
        Nearest,
        "2.0000000#20+NaN*i",
        Less,
        Equal,
    );
    test(
        "Infinity-Infinity*i",
        1,
        20,
        Floor,
        Ceiling,
        "Infinity-Infinity*i",
        Equal,
        Equal,
    );
    test(
        "Infinity-Infinity*i",
        1,
        20,
        Ceiling,
        Floor,
        "Infinity-Infinity*i",
        Equal,
        Equal,
    );
    test(
        "Infinity-Infinity*i",
        1,
        20,
        Down,
        Up,
        "Infinity-Infinity*i",
        Equal,
        Equal,
    );
    test(
        "Infinity-Infinity*i",
        1,
        20,
        Up,
        Down,
        "Infinity-Infinity*i",
        Equal,
        Equal,
    );
    test(
        "Infinity-Infinity*i",
        1,
        20,
        Nearest,
        Nearest,
        "Infinity-Infinity*i",
        Equal,
        Equal,
    );
    test(
        "Infinity-Infinity*i",
        20,
        2,
        Floor,
        Ceiling,
        "Infinity-Infinity*i",
        Equal,
        Equal,
    );
    test(
        "Infinity-Infinity*i",
        20,
        2,
        Ceiling,
        Floor,
        "Infinity-Infinity*i",
        Equal,
        Equal,
    );
    test(
        "Infinity-Infinity*i",
        20,
        2,
        Down,
        Up,
        "Infinity-Infinity*i",
        Equal,
        Equal,
    );
    test(
        "Infinity-Infinity*i",
        20,
        2,
        Up,
        Down,
        "Infinity-Infinity*i",
        Equal,
        Equal,
    );
    test(
        "Infinity-Infinity*i",
        20,
        2,
        Nearest,
        Nearest,
        "Infinity-Infinity*i",
        Equal,
        Equal,
    );
    test(
        "-Infinity+0.75i",
        1,
        20,
        Floor,
        Ceiling,
        "-Infinity+1.0000000#20i",
        Equal,
        Greater,
    );
    test(
        "-Infinity+0.75i",
        1,
        20,
        Ceiling,
        Floor,
        "-Infinity",
        Equal,
        Less,
    );
    test(
        "-Infinity+0.75i",
        1,
        20,
        Down,
        Up,
        "-Infinity+1.0000000#20i",
        Equal,
        Greater,
    );
    test("-Infinity+0.75i", 1, 20, Up, Down, "-Infinity", Equal, Less);
    test(
        "-Infinity+0.75i",
        1,
        20,
        Nearest,
        Nearest,
        "-Infinity+1.0000000#20i",
        Equal,
        Greater,
    );
    test(
        "-Infinity+0.75i",
        20,
        2,
        Floor,
        Ceiling,
        "-Infinity+1.0#2i",
        Equal,
        Greater,
    );
    test(
        "-Infinity+0.75i",
        20,
        2,
        Ceiling,
        Floor,
        "-Infinity",
        Equal,
        Less,
    );
    test(
        "-Infinity+0.75i",
        20,
        2,
        Down,
        Up,
        "-Infinity+1.0#2i",
        Equal,
        Greater,
    );
    test("-Infinity+0.75i", 20, 2, Up, Down, "-Infinity", Equal, Less);
    test(
        "-Infinity+0.75i",
        20,
        2,
        Nearest,
        Nearest,
        "-Infinity+1.0#2i",
        Equal,
        Greater,
    );
    test(
        "2.5-2.5i",
        1,
        20,
        Floor,
        Ceiling,
        "2.0#1-2.0000000#20i",
        Less,
        Greater,
    );
    test(
        "2.5-2.5i",
        1,
        20,
        Ceiling,
        Floor,
        "4.0#1-3.0000000#20i",
        Greater,
        Less,
    );
    test(
        "2.5-2.5i",
        1,
        20,
        Down,
        Up,
        "2.0#1-3.0000000#20i",
        Less,
        Less,
    );
    test(
        "2.5-2.5i",
        1,
        20,
        Up,
        Down,
        "4.0#1-2.0000000#20i",
        Greater,
        Greater,
    );
    test(
        "2.5-2.5i",
        1,
        20,
        Nearest,
        Nearest,
        "2.0#1-2.0000000#20i",
        Less,
        Greater,
    );
    test(
        "2.5-2.5i",
        20,
        2,
        Floor,
        Ceiling,
        "2.0000000#20-2.0#2i",
        Less,
        Greater,
    );
    test(
        "2.5-2.5i",
        20,
        2,
        Ceiling,
        Floor,
        "3.0000000#20-3.0#2i",
        Greater,
        Less,
    );
    test(
        "2.5-2.5i",
        20,
        2,
        Down,
        Up,
        "2.0000000#20-3.0#2i",
        Less,
        Less,
    );
    test(
        "2.5-2.5i",
        20,
        2,
        Up,
        Down,
        "3.0000000#20-2.0#2i",
        Greater,
        Greater,
    );
    test(
        "2.5-2.5i",
        20,
        2,
        Nearest,
        Nearest,
        "2.0000000#20-2.0#2i",
        Less,
        Greater,
    );
    test(
        "3.5-3.5i",
        1,
        20,
        Floor,
        Ceiling,
        "2.0#1-3.0000000#20i",
        Less,
        Greater,
    );
    test(
        "3.5-3.5i",
        1,
        20,
        Ceiling,
        Floor,
        "4.0#1-4.0000000#20i",
        Greater,
        Less,
    );
    test(
        "3.5-3.5i",
        1,
        20,
        Down,
        Up,
        "2.0#1-4.0000000#20i",
        Less,
        Less,
    );
    test(
        "3.5-3.5i",
        1,
        20,
        Up,
        Down,
        "4.0#1-3.0000000#20i",
        Greater,
        Greater,
    );
    test(
        "3.5-3.5i",
        1,
        20,
        Nearest,
        Nearest,
        "4.0#1-4.0000000#20i",
        Greater,
        Less,
    );
    test(
        "3.5-3.5i",
        20,
        2,
        Floor,
        Ceiling,
        "3.0000000#20-3.0#2i",
        Less,
        Greater,
    );
    test(
        "3.5-3.5i",
        20,
        2,
        Ceiling,
        Floor,
        "4.0000000#20-4.0#2i",
        Greater,
        Less,
    );
    test(
        "3.5-3.5i",
        20,
        2,
        Down,
        Up,
        "3.0000000#20-4.0#2i",
        Less,
        Less,
    );
    test(
        "3.5-3.5i",
        20,
        2,
        Up,
        Down,
        "4.0000000#20-3.0#2i",
        Greater,
        Greater,
    );
    test(
        "3.5-3.5i",
        20,
        2,
        Nearest,
        Nearest,
        "4.0000000#20-4.0#2i",
        Greater,
        Less,
    );
    test(
        "10.5+7.0i",
        1,
        20,
        Floor,
        Ceiling,
        "8.0#1+7.0000000#20i",
        Less,
        Equal,
    );
    test(
        "10.5+7.0i",
        1,
        20,
        Ceiling,
        Floor,
        "16.0#1+7.0000000#20i",
        Greater,
        Equal,
    );
    test(
        "10.5+7.0i",
        1,
        20,
        Down,
        Up,
        "8.0#1+7.0000000#20i",
        Less,
        Equal,
    );
    test(
        "10.5+7.0i",
        1,
        20,
        Up,
        Down,
        "16.0#1+7.0000000#20i",
        Greater,
        Equal,
    );
    test(
        "10.5+7.0i",
        1,
        20,
        Nearest,
        Nearest,
        "8.0#1+7.0000000#20i",
        Less,
        Equal,
    );
    test(
        "10.5+7.0i",
        20,
        2,
        Floor,
        Ceiling,
        "10.000000#20+8.0#2i",
        Less,
        Greater,
    );
    test(
        "10.5+7.0i",
        20,
        2,
        Ceiling,
        Floor,
        "11.000000#20+6.0#2i",
        Greater,
        Less,
    );
    test(
        "10.5+7.0i",
        20,
        2,
        Down,
        Up,
        "10.000000#20+8.0#2i",
        Less,
        Greater,
    );
    test(
        "10.5+7.0i",
        20,
        2,
        Up,
        Down,
        "11.000000#20+6.0#2i",
        Greater,
        Less,
    );
    test(
        "10.5+7.0i",
        20,
        2,
        Nearest,
        Nearest,
        "10.000000#20+8.0#2i",
        Less,
        Greater,
    );
    test(
        "-0.3+0.3i",
        1,
        20,
        Floor,
        Ceiling,
        "-1.0#1+1.0000000#20i",
        Less,
        Greater,
    );
    test("-0.3+0.3i", 1, 20, Ceiling, Floor, "-0.0", Greater, Less);
    test(
        "-0.3+0.3i",
        1,
        20,
        Down,
        Up,
        "-0.0+1.0000000#20i",
        Greater,
        Greater,
    );
    test("-0.3+0.3i", 1, 20, Up, Down, "-1.0#1", Less, Less);
    test("-0.3+0.3i", 1, 20, Nearest, Nearest, "-0.0", Greater, Less);
    test(
        "-0.3+0.3i",
        20,
        2,
        Floor,
        Ceiling,
        "-1.0000000#20+1.0#2i",
        Less,
        Greater,
    );
    test("-0.3+0.3i", 20, 2, Ceiling, Floor, "-0.0", Greater, Less);
    test(
        "-0.3+0.3i",
        20,
        2,
        Down,
        Up,
        "-0.0+1.0#2i",
        Greater,
        Greater,
    );
    test("-0.3+0.3i", 20, 2, Up, Down, "-1.0000000#20", Less, Less);
    test("-0.3+0.3i", 20, 2, Nearest, Nearest, "-0.0", Greater, Less);
    test("0.5-0.5i", 1, 20, Floor, Ceiling, "-0.0i", Less, Greater);
    test(
        "0.5-0.5i",
        1,
        20,
        Ceiling,
        Floor,
        "1.0#1-1.0000000#20i",
        Greater,
        Less,
    );
    test("0.5-0.5i", 1, 20, Down, Up, "-1.0000000#20i", Less, Less);
    test("0.5-0.5i", 1, 20, Up, Down, "1.0#1-0.0i", Greater, Greater);
    test("0.5-0.5i", 1, 20, Nearest, Nearest, "-0.0i", Less, Greater);
    test("0.5-0.5i", 20, 2, Floor, Ceiling, "-0.0i", Less, Greater);
    test(
        "0.5-0.5i",
        20,
        2,
        Ceiling,
        Floor,
        "1.0000000#20-1.0#2i",
        Greater,
        Less,
    );
    test("0.5-0.5i", 20, 2, Down, Up, "-1.0#2i", Less, Less);
    test(
        "0.5-0.5i",
        20,
        2,
        Up,
        Down,
        "1.0000000#20-0.0i",
        Greater,
        Greater,
    );
    test("0.5-0.5i", 20, 2, Nearest, Nearest, "-0.0i", Less, Greater);
    test(
        "1.0e30+1.0e-30i",
        1,
        20,
        Floor,
        Ceiling,
        "6.3e29#1+1.0000000#20i",
        Less,
        Greater,
    );
    test(
        "1.0e30+1.0e-30i",
        1,
        20,
        Ceiling,
        Floor,
        "1.3e30#1",
        Greater,
        Less,
    );
    test(
        "1.0e30+1.0e-30i",
        1,
        20,
        Down,
        Up,
        "6.3e29#1+1.0000000#20i",
        Less,
        Greater,
    );
    test(
        "1.0e30+1.0e-30i",
        1,
        20,
        Up,
        Down,
        "1.3e30#1",
        Greater,
        Less,
    );
    test(
        "1.0e30+1.0e-30i",
        1,
        20,
        Nearest,
        Nearest,
        "1.3e30#1",
        Greater,
        Less,
    );
    test(
        "1.0e30+1.0e-30i",
        20,
        2,
        Floor,
        Ceiling,
        "1.0002556e30#20+1.0#2i",
        Equal,
        Greater,
    );
    test(
        "1.0e30+1.0e-30i",
        20,
        2,
        Ceiling,
        Floor,
        "1.0002556e30#20",
        Equal,
        Less,
    );
    test(
        "1.0e30+1.0e-30i",
        20,
        2,
        Down,
        Up,
        "1.0002556e30#20+1.0#2i",
        Equal,
        Greater,
    );
    test(
        "1.0e30+1.0e-30i",
        20,
        2,
        Up,
        Down,
        "1.0002556e30#20",
        Equal,
        Less,
    );
    test(
        "1.0e30+1.0e-30i",
        20,
        2,
        Nearest,
        Nearest,
        "1.0002556e30#20",
        Equal,
        Less,
    );
    test(
        "3.0-4.0i",
        1,
        20,
        Floor,
        Ceiling,
        "2.0#1-4.0000000#20i",
        Less,
        Equal,
    );
    test(
        "3.0-4.0i",
        1,
        20,
        Ceiling,
        Floor,
        "4.0#1-4.0000000#20i",
        Greater,
        Equal,
    );
    test(
        "3.0-4.0i",
        1,
        20,
        Down,
        Up,
        "2.0#1-4.0000000#20i",
        Less,
        Equal,
    );
    test(
        "3.0-4.0i",
        1,
        20,
        Up,
        Down,
        "4.0#1-4.0000000#20i",
        Greater,
        Equal,
    );
    test(
        "3.0-4.0i",
        1,
        20,
        Nearest,
        Nearest,
        "4.0#1-4.0000000#20i",
        Greater,
        Equal,
    );
    test(
        "3.0-4.0i",
        20,
        2,
        Floor,
        Ceiling,
        "3.0000000#20-4.0#2i",
        Equal,
        Equal,
    );
    test(
        "3.0-4.0i",
        20,
        2,
        Ceiling,
        Floor,
        "3.0000000#20-4.0#2i",
        Equal,
        Equal,
    );
    test(
        "3.0-4.0i",
        20,
        2,
        Down,
        Up,
        "3.0000000#20-4.0#2i",
        Equal,
        Equal,
    );
    test(
        "3.0-4.0i",
        20,
        2,
        Up,
        Down,
        "3.0000000#20-4.0#2i",
        Equal,
        Equal,
    );
    test(
        "3.0-4.0i",
        20,
        2,
        Nearest,
        Nearest,
        "3.0000000#20-4.0#2i",
        Equal,
        Equal,
    );
    test(
        "-1000000.75+0.99999999i",
        1,
        20,
        Floor,
        Ceiling,
        "-1.0e6#1+1.0000000#20i",
        Less,
        Greater,
    );
    test(
        "-1000000.75+0.99999999i",
        1,
        20,
        Ceiling,
        Floor,
        "-5.2e5#1",
        Greater,
        Less,
    );
    test(
        "-1000000.75+0.99999999i",
        1,
        20,
        Down,
        Up,
        "-5.2e5#1+1.0000000#20i",
        Greater,
        Greater,
    );
    test(
        "-1000000.75+0.99999999i",
        1,
        20,
        Up,
        Down,
        "-1.0e6#1",
        Less,
        Less,
    );
    test(
        "-1000000.75+0.99999999i",
        1,
        20,
        Nearest,
        Nearest,
        "-1.0e6#1+1.0000000#20i",
        Less,
        Greater,
    );
    test(
        "-1000000.75+0.99999999i",
        20,
        2,
        Floor,
        Ceiling,
        "-1000001.0#20+1.0#2i",
        Less,
        Greater,
    );
    test(
        "-1000000.75+0.99999999i",
        20,
        2,
        Ceiling,
        Floor,
        "-1000000.0#20",
        Greater,
        Less,
    );
    test(
        "-1000000.75+0.99999999i",
        20,
        2,
        Down,
        Up,
        "-1000000.0#20+1.0#2i",
        Greater,
        Greater,
    );
    test(
        "-1000000.75+0.99999999i",
        20,
        2,
        Up,
        Down,
        "-1000001.0#20",
        Less,
        Less,
    );
    test(
        "-1000000.75+0.99999999i",
        20,
        2,
        Nearest,
        Nearest,
        "-1000001.0#20+1.0#2i",
        Less,
        Greater,
    );
    test(
        "0.33333333-2.7182818i",
        1,
        20,
        Floor,
        Ceiling,
        "-2.0000000#20i",
        Less,
        Greater,
    );
    test(
        "0.33333333-2.7182818i",
        1,
        20,
        Ceiling,
        Floor,
        "1.0#1-3.0000000#20i",
        Greater,
        Less,
    );
    test(
        "0.33333333-2.7182818i",
        1,
        20,
        Down,
        Up,
        "-3.0000000#20i",
        Less,
        Less,
    );
    test(
        "0.33333333-2.7182818i",
        1,
        20,
        Up,
        Down,
        "1.0#1-2.0000000#20i",
        Greater,
        Greater,
    );
    test(
        "0.33333333-2.7182818i",
        1,
        20,
        Nearest,
        Nearest,
        "-3.0000000#20i",
        Less,
        Less,
    );
    test(
        "0.33333333-2.7182818i",
        20,
        2,
        Floor,
        Ceiling,
        "-2.0#2i",
        Less,
        Greater,
    );
    test(
        "0.33333333-2.7182818i",
        20,
        2,
        Ceiling,
        Floor,
        "1.0000000#20-3.0#2i",
        Greater,
        Less,
    );
    test(
        "0.33333333-2.7182818i",
        20,
        2,
        Down,
        Up,
        "-3.0#2i",
        Less,
        Less,
    );
    test(
        "0.33333333-2.7182818i",
        20,
        2,
        Up,
        Down,
        "1.0000000#20-2.0#2i",
        Greater,
        Greater,
    );
    test(
        "0.33333333-2.7182818i",
        20,
        2,
        Nearest,
        Nearest,
        "-3.0#2i",
        Less,
        Less,
    );
}

#[test]
#[should_panic]
fn round_to_integer_prec_round_fail_1() {
    ComplexFloat::from_str("2.0+3.0i")
        .unwrap()
        .round_to_integer_prec_round(0, 5, Floor, Floor);
}

#[test]
#[should_panic]
fn round_to_integer_prec_round_ref_fail_1() {
    ComplexFloat::from_str("2.0+3.0i")
        .unwrap()
        .round_to_integer_prec_round_ref(0, 5, Floor, Floor);
}

#[test]
#[should_panic]
fn round_to_integer_prec_round_fail_2() {
    ComplexFloat::from_str("2.0+3.0i")
        .unwrap()
        .round_to_integer_prec_round(5, 0, Floor, Floor);
}

#[test]
#[should_panic]
fn round_to_integer_prec_round_ref_fail_2() {
    ComplexFloat::from_str("2.0+3.0i")
        .unwrap()
        .round_to_integer_prec_round_ref(5, 0, Floor, Floor);
}

#[test]
#[should_panic]
fn round_to_integer_prec_round_fail_3() {
    ComplexFloat::from_str("2.0+3.0i")
        .unwrap()
        .round_to_integer_prec_round(5, 5, Exact, Floor);
}

#[test]
#[should_panic]
fn round_to_integer_prec_round_ref_fail_3() {
    ComplexFloat::from_str("2.0+3.0i")
        .unwrap()
        .round_to_integer_prec_round_ref(5, 5, Exact, Floor);
}

#[test]
#[should_panic]
fn round_to_integer_prec_round_fail_4() {
    ComplexFloat::from_str("2.0+3.0i")
        .unwrap()
        .round_to_integer_prec_round(5, 5, Floor, Exact);
}

#[test]
#[should_panic]
fn round_to_integer_prec_round_ref_fail_4() {
    ComplexFloat::from_str("2.0+3.0i")
        .unwrap()
        .round_to_integer_prec_round_ref(5, 5, Floor, Exact);
}

#[test]
fn round_to_integer_prec_round_properties() {
    complex_float_part_precs_and_rms_gen_var_8().test_properties(
        |(x, prec_re, prec_im, rm_re, rm_im)| {
            let (z, o_re, o_im) = x.round_to_integer_prec_round_ref(prec_re, prec_im, rm_re, rm_im);
            assert!(z.is_valid());
            let (z_alt, o_re_alt, o_im_alt) = x
                .clone()
                .round_to_integer_prec_round(prec_re, prec_im, rm_re, rm_im);
            assert_eq!(
                ComparableComplexFloatRef(&z_alt),
                ComparableComplexFloatRef(&z)
            );
            assert_eq!((o_re_alt, o_im_alt), (o_re, o_im));
            // - each part is the result for that part
            let (real, o_re_alt, _) = x.real.round_to_integer_prec_round_ref(prec_re, rm_re);
            let (imaginary, o_im_alt, _) =
                x.imaginary.round_to_integer_prec_round_ref(prec_im, rm_im);
            assert_eq!(
                ComparableComplexFloatRef(&(ComplexFloat { real, imaginary })),
                ComparableComplexFloatRef(&z)
            );
            assert_eq!((o_re_alt, o_im_alt), (o_re, o_im));
            if x.real.is_finite() && x.imaginary.is_finite() {
                assert!(z.is_gaussian_integer());
            }
        },
    );
}

#[test]
fn test_round_to_integer_prec() {
    let test =
        |s, prec_re: u64, prec_im: u64, out: &str, o_re_out: Ordering, o_im_out: Ordering| {
            let x = ComplexFloat::from_str(s).unwrap();
            for (z, o_re, o_im) in [
                x.round_to_integer_prec_ref(prec_re, prec_im),
                x.round_to_integer_prec(prec_re, prec_im),
            ] {
                assert!(z.is_valid());
                assert_eq!(ComparableComplexFloatRef(&z).to_string(), out);
                assert_eq!(o_re, o_re_out);
                assert_eq!(o_im, o_im_out);
            }
        };
    test("0.0", 1, 20, "0.0", Equal, Equal);
    test("0.0", 20, 2, "0.0", Equal, Equal);
    test("-0.0-0.0i", 1, 20, "-0.0-0.0i", Equal, Equal);
    test("-0.0-0.0i", 20, 2, "-0.0-0.0i", Equal, Equal);
    test("NaN+2.5i", 1, 20, "NaN+2.0000000#20i", Equal, Less);
    test("NaN+2.5i", 20, 2, "NaN+2.0#2i", Equal, Less);
    test("2.5+NaN*i", 1, 20, "2.0#1+NaN*i", Less, Equal);
    test("2.5+NaN*i", 20, 2, "2.0000000#20+NaN*i", Less, Equal);
    test(
        "Infinity-Infinity*i",
        1,
        20,
        "Infinity-Infinity*i",
        Equal,
        Equal,
    );
    test(
        "Infinity-Infinity*i",
        20,
        2,
        "Infinity-Infinity*i",
        Equal,
        Equal,
    );
    test(
        "-Infinity+0.75i",
        1,
        20,
        "-Infinity+1.0000000#20i",
        Equal,
        Greater,
    );
    test("-Infinity+0.75i", 20, 2, "-Infinity+1.0#2i", Equal, Greater);
    test("2.5-2.5i", 1, 20, "2.0#1-2.0000000#20i", Less, Greater);
    test("2.5-2.5i", 20, 2, "2.0000000#20-2.0#2i", Less, Greater);
    test("3.5-3.5i", 1, 20, "4.0#1-4.0000000#20i", Greater, Less);
    test("3.5-3.5i", 20, 2, "4.0000000#20-4.0#2i", Greater, Less);
    test("10.5+7.0i", 1, 20, "8.0#1+7.0000000#20i", Less, Equal);
    test("10.5+7.0i", 20, 2, "10.000000#20+8.0#2i", Less, Greater);
    test("-0.3+0.3i", 1, 20, "-0.0", Greater, Less);
    test("-0.3+0.3i", 20, 2, "-0.0", Greater, Less);
    test("0.5-0.5i", 1, 20, "-0.0i", Less, Greater);
    test("0.5-0.5i", 20, 2, "-0.0i", Less, Greater);
    test("1.0e30+1.0e-30i", 1, 20, "1.3e30#1", Greater, Less);
    test("1.0e30+1.0e-30i", 20, 2, "1.0002556e30#20", Equal, Less);
    test("3.0-4.0i", 1, 20, "4.0#1-4.0000000#20i", Greater, Equal);
    test("3.0-4.0i", 20, 2, "3.0000000#20-4.0#2i", Equal, Equal);
    test(
        "-1000000.75+0.99999999i",
        1,
        20,
        "-1.0e6#1+1.0000000#20i",
        Less,
        Greater,
    );
    test(
        "-1000000.75+0.99999999i",
        20,
        2,
        "-1000001.0#20+1.0#2i",
        Less,
        Greater,
    );
    test("0.33333333-2.7182818i", 1, 20, "-3.0000000#20i", Less, Less);
    test("0.33333333-2.7182818i", 20, 2, "-3.0#2i", Less, Less);
}

#[test]
#[should_panic]
fn round_to_integer_prec_fail_1() {
    ComplexFloat::from_str("2.0+3.0i")
        .unwrap()
        .round_to_integer_prec(0, 5);
}

#[test]
#[should_panic]
fn round_to_integer_prec_ref_fail_1() {
    ComplexFloat::from_str("2.0+3.0i")
        .unwrap()
        .round_to_integer_prec_ref(0, 5);
}

#[test]
#[should_panic]
fn round_to_integer_prec_fail_2() {
    ComplexFloat::from_str("2.0+3.0i")
        .unwrap()
        .round_to_integer_prec(5, 0);
}

#[test]
#[should_panic]
fn round_to_integer_prec_ref_fail_2() {
    ComplexFloat::from_str("2.0+3.0i")
        .unwrap()
        .round_to_integer_prec_ref(5, 0);
}

#[test]
fn round_to_integer_prec_properties() {
    complex_float_part_precs_gen().test_properties(|(x, prec_re, prec_im)| {
        let (z, o_re, o_im) = x.round_to_integer_prec_ref(prec_re, prec_im);
        assert!(z.is_valid());
        let (z_alt, o_re_alt, o_im_alt) = x.clone().round_to_integer_prec(prec_re, prec_im);
        assert_eq!(
            ComparableComplexFloatRef(&z_alt),
            ComparableComplexFloatRef(&z)
        );
        assert_eq!((o_re_alt, o_im_alt), (o_re, o_im));
        // - each part is the result for that part
        let (real, o_re_alt, _) = x.real.round_to_integer_prec_ref(prec_re);
        let (imaginary, o_im_alt, _) = x.imaginary.round_to_integer_prec_ref(prec_im);
        assert_eq!(
            ComparableComplexFloatRef(&(ComplexFloat { real, imaginary })),
            ComparableComplexFloatRef(&z)
        );
        assert_eq!((o_re_alt, o_im_alt), (o_re, o_im));
        if x.real.is_finite() && x.imaginary.is_finite() {
            assert!(z.is_gaussian_integer());
        }
    });
}

#[test]
fn test_round_to_integer_round() {
    let test = |s,
                rm_re: RoundingMode,
                rm_im: RoundingMode,
                out: &str,
                o_re_out: Ordering,
                o_im_out: Ordering| {
        let x = ComplexFloat::from_str(s).unwrap();
        for (z, o_re, o_im) in
            [x.round_to_integer_round_ref(rm_re, rm_im), x.round_to_integer_round(rm_re, rm_im)]
        {
            assert!(z.is_valid());
            assert_eq!(ComparableComplexFloatRef(&z).to_string(), out);
            assert_eq!(o_re, o_re_out);
            assert_eq!(o_im, o_im_out);
        }
    };
    test("0.0", Floor, Ceiling, "0.0", Equal, Equal);
    test("0.0", Ceiling, Floor, "0.0", Equal, Equal);
    test("0.0", Down, Up, "0.0", Equal, Equal);
    test("0.0", Up, Down, "0.0", Equal, Equal);
    test("0.0", Nearest, Nearest, "0.0", Equal, Equal);
    test("-0.0-0.0i", Floor, Ceiling, "-0.0-0.0i", Equal, Equal);
    test("-0.0-0.0i", Ceiling, Floor, "-0.0-0.0i", Equal, Equal);
    test("-0.0-0.0i", Down, Up, "-0.0-0.0i", Equal, Equal);
    test("-0.0-0.0i", Up, Down, "-0.0-0.0i", Equal, Equal);
    test("-0.0-0.0i", Nearest, Nearest, "-0.0-0.0i", Equal, Equal);
    test("NaN+2.5i", Floor, Ceiling, "NaN+3.0#3i", Equal, Greater);
    test("NaN+2.5i", Ceiling, Floor, "NaN+2.0#3i", Equal, Less);
    test("NaN+2.5i", Down, Up, "NaN+3.0#3i", Equal, Greater);
    test("NaN+2.5i", Up, Down, "NaN+2.0#3i", Equal, Less);
    test("NaN+2.5i", Nearest, Nearest, "NaN+2.0#3i", Equal, Less);
    test("2.5+NaN*i", Floor, Ceiling, "2.0#3+NaN*i", Less, Equal);
    test("2.5+NaN*i", Ceiling, Floor, "3.0#3+NaN*i", Greater, Equal);
    test("2.5+NaN*i", Down, Up, "2.0#3+NaN*i", Less, Equal);
    test("2.5+NaN*i", Up, Down, "3.0#3+NaN*i", Greater, Equal);
    test("2.5+NaN*i", Nearest, Nearest, "2.0#3+NaN*i", Less, Equal);
    test(
        "Infinity-Infinity*i",
        Floor,
        Ceiling,
        "Infinity-Infinity*i",
        Equal,
        Equal,
    );
    test(
        "Infinity-Infinity*i",
        Ceiling,
        Floor,
        "Infinity-Infinity*i",
        Equal,
        Equal,
    );
    test(
        "Infinity-Infinity*i",
        Down,
        Up,
        "Infinity-Infinity*i",
        Equal,
        Equal,
    );
    test(
        "Infinity-Infinity*i",
        Up,
        Down,
        "Infinity-Infinity*i",
        Equal,
        Equal,
    );
    test(
        "Infinity-Infinity*i",
        Nearest,
        Nearest,
        "Infinity-Infinity*i",
        Equal,
        Equal,
    );
    test(
        "-Infinity+0.75i",
        Floor,
        Ceiling,
        "-Infinity+1.0#2i",
        Equal,
        Greater,
    );
    test("-Infinity+0.75i", Ceiling, Floor, "-Infinity", Equal, Less);
    test(
        "-Infinity+0.75i",
        Down,
        Up,
        "-Infinity+1.0#2i",
        Equal,
        Greater,
    );
    test("-Infinity+0.75i", Up, Down, "-Infinity", Equal, Less);
    test(
        "-Infinity+0.75i",
        Nearest,
        Nearest,
        "-Infinity+1.0#2i",
        Equal,
        Greater,
    );
    test("2.5-2.5i", Floor, Ceiling, "2.0#3-2.0#3i", Less, Greater);
    test("2.5-2.5i", Ceiling, Floor, "3.0#3-3.0#3i", Greater, Less);
    test("2.5-2.5i", Down, Up, "2.0#3-3.0#3i", Less, Less);
    test("2.5-2.5i", Up, Down, "3.0#3-2.0#3i", Greater, Greater);
    test("2.5-2.5i", Nearest, Nearest, "2.0#3-2.0#3i", Less, Greater);
    test("3.5-3.5i", Floor, Ceiling, "3.0#3-3.0#3i", Less, Greater);
    test("3.5-3.5i", Ceiling, Floor, "4.0#3-4.0#3i", Greater, Less);
    test("3.5-3.5i", Down, Up, "3.0#3-4.0#3i", Less, Less);
    test("3.5-3.5i", Up, Down, "4.0#3-3.0#3i", Greater, Greater);
    test("3.5-3.5i", Nearest, Nearest, "4.0#3-4.0#3i", Greater, Less);
    test("10.5+7.0i", Floor, Ceiling, "10.0#5+7.0#3i", Less, Equal);
    test("10.5+7.0i", Ceiling, Floor, "11.0#5+7.0#3i", Greater, Equal);
    test("10.5+7.0i", Down, Up, "10.0#5+7.0#3i", Less, Equal);
    test("10.5+7.0i", Up, Down, "11.0#5+7.0#3i", Greater, Equal);
    test("10.5+7.0i", Nearest, Nearest, "10.0#5+7.0#3i", Less, Equal);
    test(
        "-0.3+0.3i",
        Floor,
        Ceiling,
        "-1.00#4+1.00#4i",
        Less,
        Greater,
    );
    test("-0.3+0.3i", Ceiling, Floor, "-0.0", Greater, Less);
    test("-0.3+0.3i", Down, Up, "-0.0+1.00#4i", Greater, Greater);
    test("-0.3+0.3i", Up, Down, "-1.00#4", Less, Less);
    test("-0.3+0.3i", Nearest, Nearest, "-0.0", Greater, Less);
    test("0.5-0.5i", Floor, Ceiling, "-0.0i", Less, Greater);
    test("0.5-0.5i", Ceiling, Floor, "1.0#1-1.0#1i", Greater, Less);
    test("0.5-0.5i", Down, Up, "-1.0#1i", Less, Less);
    test("0.5-0.5i", Up, Down, "1.0#1-0.0i", Greater, Greater);
    test("0.5-0.5i", Nearest, Nearest, "-0.0i", Less, Greater);
    test(
        "1.0e30+1.0e-30i",
        Floor,
        Ceiling,
        "1.000e30#7+1.000#7i",
        Equal,
        Greater,
    );
    test("1.0e30+1.0e-30i", Ceiling, Floor, "1.000e30#7", Equal, Less);
    test(
        "1.0e30+1.0e-30i",
        Down,
        Up,
        "1.000e30#7+1.000#7i",
        Equal,
        Greater,
    );
    test("1.0e30+1.0e-30i", Up, Down, "1.000e30#7", Equal, Less);
    test(
        "1.0e30+1.0e-30i",
        Nearest,
        Nearest,
        "1.000e30#7",
        Equal,
        Less,
    );
    test("3.0-4.0i", Floor, Ceiling, "3.0#2-4.0#1i", Equal, Equal);
    test("3.0-4.0i", Ceiling, Floor, "3.0#2-4.0#1i", Equal, Equal);
    test("3.0-4.0i", Down, Up, "3.0#2-4.0#1i", Equal, Equal);
    test("3.0-4.0i", Up, Down, "3.0#2-4.0#1i", Equal, Equal);
    test("3.0-4.0i", Nearest, Nearest, "3.0#2-4.0#1i", Equal, Equal);
    test(
        "-1000000.75+0.99999999i",
        Floor,
        Ceiling,
        "-1000001.0#22+1.000000000#27i",
        Less,
        Greater,
    );
    test(
        "-1000000.75+0.99999999i",
        Ceiling,
        Floor,
        "-1000000.0#22",
        Greater,
        Less,
    );
    test(
        "-1000000.75+0.99999999i",
        Down,
        Up,
        "-1000000.0#22+1.000000000#27i",
        Greater,
        Greater,
    );
    test(
        "-1000000.75+0.99999999i",
        Up,
        Down,
        "-1000001.0#22",
        Less,
        Less,
    );
    test(
        "-1000000.75+0.99999999i",
        Nearest,
        Nearest,
        "-1000001.0#22+1.000000000#27i",
        Less,
        Greater,
    );
    test(
        "0.33333333-2.7182818i",
        Floor,
        Ceiling,
        "-2.000000000#27i",
        Less,
        Greater,
    );
    test(
        "0.33333333-2.7182818i",
        Ceiling,
        Floor,
        "1.000000000#27-3.000000000#27i",
        Greater,
        Less,
    );
    test(
        "0.33333333-2.7182818i",
        Down,
        Up,
        "-3.000000000#27i",
        Less,
        Less,
    );
    test(
        "0.33333333-2.7182818i",
        Up,
        Down,
        "1.000000000#27-2.000000000#27i",
        Greater,
        Greater,
    );
    test(
        "0.33333333-2.7182818i",
        Nearest,
        Nearest,
        "-3.000000000#27i",
        Less,
        Less,
    );
}

#[test]
#[should_panic]
fn round_to_integer_round_fail_1() {
    ComplexFloat::from_str("2.0+3.0i")
        .unwrap()
        .round_to_integer_round(Exact, Floor);
}

#[test]
#[should_panic]
fn round_to_integer_round_ref_fail_1() {
    ComplexFloat::from_str("2.0+3.0i")
        .unwrap()
        .round_to_integer_round_ref(Exact, Floor);
}

#[test]
#[should_panic]
fn round_to_integer_round_fail_2() {
    ComplexFloat::from_str("2.0+3.0i")
        .unwrap()
        .round_to_integer_round(Floor, Exact);
}

#[test]
#[should_panic]
fn round_to_integer_round_ref_fail_2() {
    ComplexFloat::from_str("2.0+3.0i")
        .unwrap()
        .round_to_integer_round_ref(Floor, Exact);
}

#[test]
fn round_to_integer_round_properties() {
    complex_float_rms_gen_var_7().test_properties(|(x, rm_re, rm_im)| {
        let (z, o_re, o_im) = x.round_to_integer_round_ref(rm_re, rm_im);
        assert!(z.is_valid());
        let (z_alt, o_re_alt, o_im_alt) = x.clone().round_to_integer_round(rm_re, rm_im);
        assert_eq!(
            ComparableComplexFloatRef(&z_alt),
            ComparableComplexFloatRef(&z)
        );
        assert_eq!((o_re_alt, o_im_alt), (o_re, o_im));
        // - each part is the result for that part
        let (real, o_re_alt, _) = x.real.round_to_integer_round_ref(rm_re);
        let (imaginary, o_im_alt, _) = x.imaginary.round_to_integer_round_ref(rm_im);
        assert_eq!(
            ComparableComplexFloatRef(&(ComplexFloat { real, imaginary })),
            ComparableComplexFloatRef(&z)
        );
        assert_eq!((o_re_alt, o_im_alt), (o_re, o_im));
        if x.real.is_finite() && x.imaginary.is_finite() {
            assert!(z.is_gaussian_integer());
            // - the result is exact if and only if the input is a Gaussian integer
            assert_eq!((o_re, o_im) == (Equal, Equal), x.is_gaussian_integer());
        }
    });
}

#[test]
fn test_round_to_integer() {
    let test = |s, out: &str, o_re_out: Ordering, o_im_out: Ordering| {
        let x = ComplexFloat::from_str(s).unwrap();
        for (z, o_re, o_im) in [x.round_to_integer_ref(), x.round_to_integer()] {
            assert!(z.is_valid());
            assert_eq!(ComparableComplexFloatRef(&z).to_string(), out);
            assert_eq!(o_re, o_re_out);
            assert_eq!(o_im, o_im_out);
        }
    };
    test("0.0", "0.0", Equal, Equal);
    test("-0.0-0.0i", "-0.0-0.0i", Equal, Equal);
    test("NaN+2.5i", "NaN+2.0#3i", Equal, Less);
    test("2.5+NaN*i", "2.0#3+NaN*i", Less, Equal);
    test("Infinity-Infinity*i", "Infinity-Infinity*i", Equal, Equal);
    test("-Infinity+0.75i", "-Infinity+1.0#2i", Equal, Greater);
    test("2.5-2.5i", "2.0#3-2.0#3i", Less, Greater);
    test("3.5-3.5i", "4.0#3-4.0#3i", Greater, Less);
    test("10.5+7.0i", "10.0#5+7.0#3i", Less, Equal);
    test("-0.3+0.3i", "-0.0", Greater, Less);
    test("0.5-0.5i", "-0.0i", Less, Greater);
    test("1.0e30+1.0e-30i", "1.000e30#7", Equal, Less);
    test("3.0-4.0i", "3.0#2-4.0#1i", Equal, Equal);
    test(
        "-1000000.75+0.99999999i",
        "-1000001.0#22+1.000000000#27i",
        Less,
        Greater,
    );
    test("0.33333333-2.7182818i", "-3.000000000#27i", Less, Less);
}

#[test]
fn round_to_integer_properties() {
    complex_float_gen().test_properties(|x| {
        let (z, o_re, o_im) = x.round_to_integer_ref();
        assert!(z.is_valid());
        let (z_alt, o_re_alt, o_im_alt) = x.clone().round_to_integer();
        assert_eq!(
            ComparableComplexFloatRef(&z_alt),
            ComparableComplexFloatRef(&z)
        );
        assert_eq!((o_re_alt, o_im_alt), (o_re, o_im));
        // - each part is the result for that part
        let (real, o_re_alt, _) = x.real.round_to_integer_ref();
        let (imaginary, o_im_alt, _) = x.imaginary.round_to_integer_ref();
        assert_eq!(
            ComparableComplexFloatRef(&(ComplexFloat { real, imaginary })),
            ComparableComplexFloatRef(&z)
        );
        assert_eq!((o_re_alt, o_im_alt), (o_re, o_im));
        if x.real.is_finite() && x.imaginary.is_finite() {
            assert!(z.is_gaussian_integer());
            // - the result is exact if and only if the input is a Gaussian integer
            assert_eq!((o_re, o_im) == (Equal, Equal), x.is_gaussian_integer());
        }
    });
}
