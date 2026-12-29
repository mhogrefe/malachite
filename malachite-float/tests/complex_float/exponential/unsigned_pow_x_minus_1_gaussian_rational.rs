// Copyright © 2026 Mikhail Hogrefe
//
// This file is part of Malachite.
//
// Malachite is free software: you can redistribute it and/or modify it under the terms of the GNU
// Lesser General Public License (LGPL) as published by the Free Software Foundation; either version
// 3 of the License, or (at your option) any later version. See <https://www.gnu.org/licenses/>.

use core::str::FromStr;
use malachite_base::num::arithmetic::traits::Conjugate;
use malachite_base::num::basic::traits::Two;
use malachite_base::rounding_modes::RoundingMode::{self, *};
use malachite_float::test_util::generators::{
    gaussian_rational_unsigned_base_part_precs_gen,
    gaussian_rational_unsigned_pow_x_minus_1_part_precs_and_rms_gen,
};
use malachite_float::{ComparableComplexFloatRef, ComparableFloatRef, ComplexFloat};
use malachite_q::gaussian_rational::GaussianRational;
use std::cmp::Ordering::{self, *};

#[test]
fn test_unsigned_pow_x_minus_1_gaussian_rational_prec_round() {
    let test = |s,
                base: u64,
                prec_re: u64,
                prec_im: u64,
                rm_re,
                rm_im,
                out: &str,
                o_re_out: Ordering,
                o_im_out: Ordering| {
        let x = GaussianRational::from_str(s).unwrap();
        for (z, o_re, o_im) in [
            ComplexFloat::unsigned_pow_x_minus_1_gaussian_rational_prec_round_ref(
                base, &x, prec_re, prec_im, rm_re, rm_im,
            ),
            ComplexFloat::unsigned_pow_x_minus_1_gaussian_rational_prec_round(
                base, x, prec_re, prec_im, rm_re, rm_im,
            ),
        ] {
            assert!(z.is_valid());
            assert_eq!(ComparableComplexFloatRef(&z).to_string(), out);
            assert_eq!(o_re, o_re_out);
            assert_eq!(o_im, o_im_out);
        }
    };
    test(
        "3/5-4i/7",
        3,
        1,
        1,
        Floor,
        Ceiling,
        "0.50#1-1.0#1i",
        Less,
        Greater,
    );
    test(
        "3/5-4i/7",
        3,
        1,
        1,
        Ceiling,
        Floor,
        "1.0#1-2.0#1i",
        Greater,
        Less,
    );
    test("3/5-4i/7", 3, 1, 1, Down, Up, "0.50#1-2.0#1i", Less, Less);
    test(
        "3/5-4i/7",
        3,
        1,
        1,
        Up,
        Down,
        "1.0#1-1.0#1i",
        Greater,
        Greater,
    );
    test(
        "3/5-4i/7",
        3,
        1,
        1,
        Nearest,
        Nearest,
        "0.50#1-1.0#1i",
        Less,
        Greater,
    );
    test(
        "3/5-4i/7",
        3,
        1,
        100,
        Floor,
        Ceiling,
        "0.50#1-1.1354510574815103404947008422029#100i",
        Less,
        Greater,
    );
    test(
        "3/5-4i/7",
        3,
        1,
        100,
        Ceiling,
        Floor,
        "1.0#1-1.1354510574815103404947008422044#100i",
        Greater,
        Less,
    );
    test(
        "3/5-4i/7",
        3,
        1,
        100,
        Down,
        Up,
        "0.50#1-1.1354510574815103404947008422044#100i",
        Less,
        Less,
    );
    test(
        "3/5-4i/7",
        3,
        1,
        100,
        Up,
        Down,
        "1.0#1-1.1354510574815103404947008422029#100i",
        Greater,
        Greater,
    );
    test(
        "3/5-4i/7",
        3,
        1,
        100,
        Nearest,
        Nearest,
        "0.50#1-1.1354510574815103404947008422029#100i",
        Less,
        Greater,
    );
    test(
        "3/5-4i/7",
        3,
        100,
        1,
        Floor,
        Ceiling,
        "0.56459059018986557323275986137042#100-1.0#1i",
        Less,
        Greater,
    );
    test(
        "3/5-4i/7",
        3,
        100,
        1,
        Ceiling,
        Floor,
        "0.56459059018986557323275986137121#100-2.0#1i",
        Greater,
        Less,
    );
    test(
        "3/5-4i/7",
        3,
        100,
        1,
        Down,
        Up,
        "0.56459059018986557323275986137042#100-2.0#1i",
        Less,
        Less,
    );
    test(
        "3/5-4i/7",
        3,
        100,
        1,
        Up,
        Down,
        "0.56459059018986557323275986137121#100-1.0#1i",
        Greater,
        Greater,
    );
    test(
        "3/5-4i/7",
        3,
        100,
        1,
        Nearest,
        Nearest,
        "0.56459059018986557323275986137042#100-1.0#1i",
        Less,
        Greater,
    );
    test(
        "3/5-4i/7",
        3,
        10,
        20,
        Floor,
        Ceiling,
        "0.56445#10-1.1354504#20i",
        Less,
        Greater,
    );
    test(
        "3/5-4i/7",
        3,
        10,
        20,
        Ceiling,
        Floor,
        "0.56543#10-1.1354523#20i",
        Greater,
        Less,
    );
    test(
        "3/5-4i/7",
        3,
        10,
        20,
        Down,
        Up,
        "0.56445#10-1.1354523#20i",
        Less,
        Less,
    );
    test(
        "3/5-4i/7",
        3,
        10,
        20,
        Up,
        Down,
        "0.56543#10-1.1354504#20i",
        Greater,
        Greater,
    );
    test(
        "3/5-4i/7",
        3,
        10,
        20,
        Nearest,
        Nearest,
        "0.56445#10-1.1354504#20i",
        Less,
        Greater,
    );
    test(
        "3/5-4i/7",
        3,
        100,
        100,
        Floor,
        Ceiling,
        "0.56459059018986557323275986137042#100-1.1354510574815103404947008422029#100i",
        Less,
        Greater,
    );
    test(
        "3/5-4i/7",
        3,
        100,
        100,
        Ceiling,
        Floor,
        "0.56459059018986557323275986137121#100-1.1354510574815103404947008422044#100i",
        Greater,
        Less,
    );
    test(
        "3/5-4i/7",
        3,
        100,
        100,
        Down,
        Up,
        "0.56459059018986557323275986137042#100-1.1354510574815103404947008422044#100i",
        Less,
        Less,
    );
    test(
        "3/5-4i/7",
        3,
        100,
        100,
        Up,
        Down,
        "0.56459059018986557323275986137121#100-1.1354510574815103404947008422029#100i",
        Greater,
        Greater,
    );
    test(
        "3/5-4i/7",
        3,
        100,
        100,
        Nearest,
        Nearest,
        "0.56459059018986557323275986137042#100-1.1354510574815103404947008422029#100i",
        Less,
        Greater,
    );
    test(
        "3/5-4i/7",
        2,
        10,
        20,
        Floor,
        Ceiling,
        "0.39795#10-0.58477592#20i",
        Less,
        Greater,
    );
    test(
        "3/5-4i/7",
        2,
        10,
        20,
        Nearest,
        Nearest,
        "0.39844#10-0.58477688#20i",
        Greater,
        Less,
    );
    test(
        "3/5-4i/7",
        4,
        10,
        20,
        Floor,
        Ceiling,
        "0.61328#10-1.6354637#20i",
        Less,
        Greater,
    );
    test(
        "3/5-4i/7",
        4,
        10,
        20,
        Nearest,
        Nearest,
        "0.61328#10-1.6354656#20i",
        Less,
        Less,
    );
    test(
        "3/5-4i/7",
        7,
        10,
        20,
        Floor,
        Ceiling,
        "0.42334#10-2.8816376#20i",
        Less,
        Greater,
    );
    test(
        "3/5-4i/7",
        7,
        10,
        20,
        Nearest,
        Nearest,
        "0.42334#10-2.8816414#20i",
        Less,
        Less,
    );
    test(
        "3/5-4i/7",
        10,
        10,
        20,
        Floor,
        Ceiling,
        "0.0043335#10-3.8523026#20i",
        Less,
        Greater,
    );
    test(
        "3/5-4i/7",
        10,
        10,
        20,
        Nearest,
        Nearest,
        "0.0043335#10-3.8523026#20i",
        Less,
        Greater,
    );
    test(
        "3/5-4i/7",
        27,
        10,
        20,
        Floor,
        Ceiling,
        "-3.2227#10-6.8746796#20i",
        Less,
        Greater,
    );
    test(
        "3/5-4i/7",
        27,
        10,
        20,
        Nearest,
        Nearest,
        "-3.2227#10-6.8746796#20i",
        Less,
        Greater,
    );
    test(
        "3/5-4i/7",
        100,
        10,
        20,
        Floor,
        Ceiling,
        "-14.844#10-7.7380066#20i",
        Less,
        Greater,
    );
    test(
        "3/5-4i/7",
        100,
        10,
        20,
        Nearest,
        Nearest,
        "-14.828#10-7.7380142#20i",
        Greater,
        Less,
    );
    test(
        "3/5-4i/7",
        1000,
        10,
        20,
        Floor,
        Ceiling,
        "-44.750#10+45.511780#20i",
        Less,
        Greater,
    );
    test(
        "3/5-4i/7",
        1000,
        10,
        20,
        Nearest,
        Nearest,
        "-44.688#10+45.511780#20i",
        Greater,
        Greater,
    );
    test(
        "3/5-4i/7",
        18446744073709551615,
        10,
        20,
        Floor,
        Ceiling,
        "3.5380e11#10-7.7963330e10#20i",
        Less,
        Greater,
    );
    test(
        "3/5-4i/7",
        18446744073709551615,
        10,
        20,
        Nearest,
        Nearest,
        "3.5433e11#10-7.7963461e10#20i",
        Greater,
        Less,
    );
    test(
        "3/5-4i/7",
        0,
        10,
        20,
        Floor,
        Ceiling,
        "-1.0000#10",
        Equal,
        Equal,
    );
    test(
        "3/5-4i/7",
        0,
        10,
        20,
        Nearest,
        Nearest,
        "-1.0000#10",
        Equal,
        Equal,
    );
    test("3/5-4i/7", 1, 10, 20, Floor, Ceiling, "0.0", Equal, Equal);
    test("3/5-4i/7", 1, 10, 20, Nearest, Nearest, "0.0", Equal, Equal);
    test("0", 3, 10, 20, Floor, Ceiling, "0.0", Equal, Equal);
    test("0", 3, 10, 20, Nearest, Nearest, "0.0", Equal, Equal);
    test("0", 4, 10, 20, Floor, Ceiling, "0.0", Equal, Equal);
    test("0", 4, 10, 20, Nearest, Nearest, "0.0", Equal, Equal);
    test("1", 3, 10, 20, Floor, Ceiling, "2.0000#10", Equal, Equal);
    test("1", 3, 10, 20, Nearest, Nearest, "2.0000#10", Equal, Equal);
    test("1", 4, 10, 20, Floor, Ceiling, "3.0000#10", Equal, Equal);
    test("1", 4, 10, 20, Nearest, Nearest, "3.0000#10", Equal, Equal);
    test("-1", 3, 10, 20, Floor, Ceiling, "-0.66699#10", Less, Equal);
    test(
        "-1",
        3,
        10,
        20,
        Nearest,
        Nearest,
        "-0.66699#10",
        Less,
        Equal,
    );
    test("-1", 4, 10, 20, Floor, Ceiling, "-0.75000#10", Equal, Equal);
    test(
        "-1",
        4,
        10,
        20,
        Nearest,
        Nearest,
        "-0.75000#10",
        Equal,
        Equal,
    );
    test("2", 3, 10, 20, Floor, Ceiling, "8.0000#10", Equal, Equal);
    test("2", 3, 10, 20, Nearest, Nearest, "8.0000#10", Equal, Equal);
    test("2", 4, 10, 20, Floor, Ceiling, "15.000#10", Equal, Equal);
    test("2", 4, 10, 20, Nearest, Nearest, "15.000#10", Equal, Equal);
    test("-3", 3, 10, 20, Floor, Ceiling, "-0.96387#10", Less, Equal);
    test(
        "-3",
        3,
        10,
        20,
        Nearest,
        Nearest,
        "-0.96289#10",
        Greater,
        Equal,
    );
    test("-3", 4, 10, 20, Floor, Ceiling, "-0.98438#10", Equal, Equal);
    test(
        "-3",
        4,
        10,
        20,
        Nearest,
        Nearest,
        "-0.98438#10",
        Equal,
        Equal,
    );
    test("1/2", 3, 10, 20, Floor, Ceiling, "0.73145#10", Less, Equal);
    test(
        "1/2",
        3,
        10,
        20,
        Nearest,
        Nearest,
        "0.73242#10",
        Greater,
        Equal,
    );
    test("1/2", 4, 10, 20, Floor, Ceiling, "1.0000#10", Equal, Equal);
    test(
        "1/2",
        4,
        10,
        20,
        Nearest,
        Nearest,
        "1.0000#10",
        Equal,
        Equal,
    );
    test(
        "-1/2",
        3,
        10,
        20,
        Floor,
        Ceiling,
        "-0.42285#10",
        Less,
        Equal,
    );
    test(
        "-1/2",
        3,
        10,
        20,
        Nearest,
        Nearest,
        "-0.42285#10",
        Less,
        Equal,
    );
    test(
        "-1/2",
        4,
        10,
        20,
        Floor,
        Ceiling,
        "-0.50000#10",
        Equal,
        Equal,
    );
    test(
        "-1/2",
        4,
        10,
        20,
        Nearest,
        Nearest,
        "-0.50000#10",
        Equal,
        Equal,
    );
    test("3/2", 3, 10, 20, Floor, Ceiling, "4.1953#10", Less, Equal);
    test("3/2", 3, 10, 20, Nearest, Nearest, "4.1953#10", Less, Equal);
    test("3/2", 4, 10, 20, Floor, Ceiling, "7.0000#10", Equal, Equal);
    test(
        "3/2",
        4,
        10,
        20,
        Nearest,
        Nearest,
        "7.0000#10",
        Equal,
        Equal,
    );
    test("2/3", 3, 10, 20, Floor, Ceiling, "1.0801#10", Less, Equal);
    test("2/3", 3, 10, 20, Nearest, Nearest, "1.0801#10", Less, Equal);
    test("2/3", 4, 10, 20, Floor, Ceiling, "1.5195#10", Less, Equal);
    test("2/3", 4, 10, 20, Nearest, Nearest, "1.5195#10", Less, Equal);
    test(
        "-1/3",
        3,
        10,
        20,
        Floor,
        Ceiling,
        "-0.30664#10",
        Less,
        Equal,
    );
    test(
        "-1/3",
        3,
        10,
        20,
        Nearest,
        Nearest,
        "-0.30664#10",
        Less,
        Equal,
    );
    test(
        "-1/3",
        4,
        10,
        20,
        Floor,
        Ceiling,
        "-0.37012#10",
        Less,
        Equal,
    );
    test(
        "-1/3",
        4,
        10,
        20,
        Nearest,
        Nearest,
        "-0.37012#10",
        Less,
        Equal,
    );
    test(
        "i",
        3,
        10,
        20,
        Floor,
        Ceiling,
        "-0.54590#10+0.89057732#20i",
        Less,
        Greater,
    );
    test(
        "i",
        3,
        10,
        20,
        Nearest,
        Nearest,
        "-0.54492#10+0.89057732#20i",
        Greater,
        Greater,
    );
    test(
        "i",
        4,
        10,
        20,
        Floor,
        Ceiling,
        "-0.81738#10+0.98302841#20i",
        Less,
        Greater,
    );
    test(
        "i",
        4,
        10,
        20,
        Nearest,
        Nearest,
        "-0.81641#10+0.98302746#20i",
        Greater,
        Less,
    );
    test(
        "-i",
        3,
        10,
        20,
        Floor,
        Ceiling,
        "-0.54590#10-0.89057636#20i",
        Less,
        Greater,
    );
    test(
        "-i",
        3,
        10,
        20,
        Nearest,
        Nearest,
        "-0.54492#10-0.89057732#20i",
        Greater,
        Less,
    );
    test(
        "-i",
        4,
        10,
        20,
        Floor,
        Ceiling,
        "-0.81738#10-0.98302746#20i",
        Less,
        Greater,
    );
    test(
        "-i",
        4,
        10,
        20,
        Nearest,
        Nearest,
        "-0.81641#10-0.98302746#20i",
        Greater,
        Greater,
    );
    test(
        "1/2+i",
        3,
        10,
        20,
        Floor,
        Ceiling,
        "-0.21240#10+1.5425262#20i",
        Less,
        Greater,
    );
    test(
        "1/2+i",
        3,
        10,
        20,
        Nearest,
        Nearest,
        "-0.21216#10+1.5425243#20i",
        Greater,
        Less,
    );
    test(
        "1/2+i",
        4,
        10,
        20,
        Floor,
        Ceiling,
        "-0.63379#10+1.9660568#20i",
        Less,
        Greater,
    );
    test(
        "1/2+i",
        4,
        10,
        20,
        Nearest,
        Nearest,
        "-0.63281#10+1.9660549#20i",
        Greater,
        Less,
    );
    test(
        "20+i/3",
        3,
        10,
        20,
        Floor,
        Ceiling,
        "3.2548e9#10+1.2485263e9#20i",
        Less,
        Greater,
    );
    test(
        "20+i/3",
        3,
        10,
        20,
        Nearest,
        Nearest,
        "3.2548e9#10+1.2485263e9#20i",
        Less,
        Greater,
    );
    test(
        "20+i/3",
        4,
        10,
        20,
        Floor,
        Ceiling,
        "9.8355e11#10+4.9019250e11#20i",
        Less,
        Greater,
    );
    test(
        "20+i/3",
        4,
        10,
        20,
        Nearest,
        Nearest,
        "9.8462e11#10+4.9019198e11#20i",
        Greater,
        Less,
    );
    test(
        "-100+i",
        3,
        10,
        20,
        Floor,
        Ceiling,
        "-1.0000#10+1.7280102e-48#20i",
        Less,
        Greater,
    );
    test(
        "-100+i",
        3,
        10,
        20,
        Nearest,
        Nearest,
        "-1.0000#10+1.7280102e-48#20i",
        Less,
        Greater,
    );
    test(
        "-100+i",
        4,
        10,
        20,
        Floor,
        Ceiling,
        "-1.0000#10+6.1174008e-61#20i",
        Less,
        Greater,
    );
    test(
        "-100+i",
        4,
        10,
        20,
        Nearest,
        Nearest,
        "-1.0000#10+6.1173949e-61#20i",
        Less,
        Less,
    );
    test(
        "-100+2i",
        3,
        10,
        20,
        Floor,
        Ceiling,
        "-1.0020#10+1.5719093e-48#20i",
        Less,
        Greater,
    );
    test(
        "-100+2i",
        3,
        10,
        20,
        Nearest,
        Nearest,
        "-1.0000#10+1.5719093e-48#20i",
        Greater,
        Greater,
    );
    test(
        "-100+2i",
        4,
        10,
        20,
        Floor,
        Ceiling,
        "-1.0020#10+2.2445593e-61#20i",
        Less,
        Greater,
    );
    test(
        "-100+2i",
        4,
        10,
        20,
        Nearest,
        Nearest,
        "-1.0000#10+2.2445593e-61#20i",
        Greater,
        Greater,
    );
    test("-100", 3, 10, 20, Floor, Ceiling, "-1.0000#10", Less, Equal);
    test(
        "-100",
        3,
        10,
        20,
        Nearest,
        Nearest,
        "-1.0000#10",
        Less,
        Equal,
    );
    test("-100", 4, 10, 20, Floor, Ceiling, "-1.0000#10", Less, Equal);
    test(
        "-100",
        4,
        10,
        20,
        Nearest,
        Nearest,
        "-1.0000#10",
        Less,
        Equal,
    );
    test(
        "1/1267650600228229401496703205376",
        3,
        10,
        20,
        Floor,
        Ceiling,
        "8.6590e-31#10",
        Less,
        Equal,
    );
    test(
        "1/1267650600228229401496703205376",
        3,
        10,
        20,
        Nearest,
        Nearest,
        "8.6590e-31#10",
        Less,
        Equal,
    );
    test(
        "1/1267650600228229401496703205376",
        4,
        10,
        20,
        Floor,
        Ceiling,
        "1.0924e-30#10",
        Less,
        Equal,
    );
    test(
        "1/1267650600228229401496703205376",
        4,
        10,
        20,
        Nearest,
        Nearest,
        "1.0939e-30#10",
        Greater,
        Equal,
    );
    test(
        "i/1267650600228229401496703205376",
        3,
        10,
        20,
        Floor,
        Ceiling,
        "-3.7557e-61#10+8.6665343e-31#20i",
        Less,
        Greater,
    );
    test(
        "i/1267650600228229401496703205376",
        3,
        10,
        20,
        Nearest,
        Nearest,
        "-3.7557e-61#10+8.6665192e-31#20i",
        Less,
        Less,
    );
    test(
        "i/1267650600228229401496703205376",
        4,
        10,
        20,
        Floor,
        Ceiling,
        "-5.9799e-61#10+1.0935942e-30#20i",
        Less,
        Greater,
    );
    test(
        "i/1267650600228229401496703205376",
        4,
        10,
        20,
        Nearest,
        Nearest,
        "-5.9799e-61#10+1.0935927e-30#20i",
        Less,
        Less,
    );
    test(
        "5+i/1267650600228229401496703205376",
        3,
        10,
        20,
        Floor,
        Ceiling,
        "241.75#10+2.1059659e-28#20i",
        Less,
        Greater,
    );
    test(
        "5+i/1267650600228229401496703205376",
        3,
        10,
        20,
        Nearest,
        Nearest,
        "242.00#10+2.1059659e-28#20i",
        Greater,
        Greater,
    );
    test(
        "5+i/1267650600228229401496703205376",
        4,
        10,
        20,
        Floor,
        Ceiling,
        "1022.0#10+1.1198404e-27#20i",
        Less,
        Greater,
    );
    test(
        "5+i/1267650600228229401496703205376",
        4,
        10,
        20,
        Nearest,
        Nearest,
        "1023.0#10+1.1198389e-27#20i",
        Greater,
        Less,
    );
    test(
        "-2-i/1267650600228229401496703205376",
        3,
        10,
        20,
        Floor,
        Ceiling,
        "-0.88965#10-9.6294616e-32#20i",
        Less,
        Greater,
    );
    test(
        "-2-i/1267650600228229401496703205376",
        3,
        10,
        20,
        Nearest,
        Nearest,
        "-0.88867#10-9.6294710e-32#20i",
        Greater,
        Less,
    );
    test(
        "-2-i/1267650600228229401496703205376",
        4,
        10,
        20,
        Floor,
        Ceiling,
        "-0.93848#10-6.8349542e-32#20i",
        Less,
        Greater,
    );
    test(
        "-2-i/1267650600228229401496703205376",
        4,
        10,
        20,
        Nearest,
        Nearest,
        "-0.93750#10-6.8349542e-32#20i",
        Greater,
        Greater,
    );
    test(
        "1/3+i/1267650600228229401496703205376",
        3,
        10,
        20,
        Floor,
        Ceiling,
        "0.44189#10+1.2499300e-30#20i",
        Less,
        Greater,
    );
    test(
        "1/3+i/1267650600228229401496703205376",
        3,
        10,
        20,
        Nearest,
        Nearest,
        "0.44238#10+1.2499285e-30#20i",
        Greater,
        Less,
    );
    test(
        "1/3+i/1267650600228229401496703205376",
        4,
        10,
        20,
        Floor,
        Ceiling,
        "0.58691#10+1.7359731e-30#20i",
        Less,
        Greater,
    );
    test(
        "1/3+i/1267650600228229401496703205376",
        4,
        10,
        20,
        Nearest,
        Nearest,
        "0.58691#10+1.7359701e-30#20i",
        Less,
        Less,
    );
    test("0", 0, 10, 20, Floor, Ceiling, "0.0", Equal, Equal);
    test("0", 0, 10, 20, Nearest, Nearest, "0.0", Equal, Equal);
    test("0", 1, 10, 20, Floor, Ceiling, "0.0", Equal, Equal);
    test("0", 1, 10, 20, Nearest, Nearest, "0.0", Equal, Equal);
    test("1", 0, 10, 20, Floor, Ceiling, "-1.0000#10", Equal, Equal);
    test("1", 0, 10, 20, Nearest, Nearest, "-1.0000#10", Equal, Equal);
    test("1", 1, 10, 20, Floor, Ceiling, "0.0", Equal, Equal);
    test("1", 1, 10, 20, Nearest, Nearest, "0.0", Equal, Equal);
    test("-1", 0, 10, 20, Floor, Ceiling, "Infinity", Equal, Equal);
    test("-1", 0, 10, 20, Nearest, Nearest, "Infinity", Equal, Equal);
    test("-1", 1, 10, 20, Floor, Ceiling, "0.0", Equal, Equal);
    test("-1", 1, 10, 20, Nearest, Nearest, "0.0", Equal, Equal);
    test("2", 0, 10, 20, Floor, Ceiling, "-1.0000#10", Equal, Equal);
    test("2", 0, 10, 20, Nearest, Nearest, "-1.0000#10", Equal, Equal);
    test("2", 1, 10, 20, Floor, Ceiling, "0.0", Equal, Equal);
    test("2", 1, 10, 20, Nearest, Nearest, "0.0", Equal, Equal);
    test("-3", 0, 10, 20, Floor, Ceiling, "Infinity", Equal, Equal);
    test("-3", 0, 10, 20, Nearest, Nearest, "Infinity", Equal, Equal);
    test("-3", 1, 10, 20, Floor, Ceiling, "0.0", Equal, Equal);
    test("-3", 1, 10, 20, Nearest, Nearest, "0.0", Equal, Equal);
    test("1/2", 0, 10, 20, Floor, Ceiling, "-1.0000#10", Equal, Equal);
    test(
        "1/2",
        0,
        10,
        20,
        Nearest,
        Nearest,
        "-1.0000#10",
        Equal,
        Equal,
    );
    test("1/2", 1, 10, 20, Floor, Ceiling, "0.0", Equal, Equal);
    test("1/2", 1, 10, 20, Nearest, Nearest, "0.0", Equal, Equal);
    test("-1/2", 0, 10, 20, Floor, Ceiling, "Infinity", Equal, Equal);
    test(
        "-1/2", 0, 10, 20, Nearest, Nearest, "Infinity", Equal, Equal,
    );
    test("-1/2", 1, 10, 20, Floor, Ceiling, "0.0", Equal, Equal);
    test("-1/2", 1, 10, 20, Nearest, Nearest, "0.0", Equal, Equal);
    test("3/2", 0, 10, 20, Floor, Ceiling, "-1.0000#10", Equal, Equal);
    test(
        "3/2",
        0,
        10,
        20,
        Nearest,
        Nearest,
        "-1.0000#10",
        Equal,
        Equal,
    );
    test("3/2", 1, 10, 20, Floor, Ceiling, "0.0", Equal, Equal);
    test("3/2", 1, 10, 20, Nearest, Nearest, "0.0", Equal, Equal);
    test("2/3", 0, 10, 20, Floor, Ceiling, "-1.0000#10", Equal, Equal);
    test(
        "2/3",
        0,
        10,
        20,
        Nearest,
        Nearest,
        "-1.0000#10",
        Equal,
        Equal,
    );
    test("2/3", 1, 10, 20, Floor, Ceiling, "0.0", Equal, Equal);
    test("2/3", 1, 10, 20, Nearest, Nearest, "0.0", Equal, Equal);
    test("-1/3", 0, 10, 20, Floor, Ceiling, "Infinity", Equal, Equal);
    test(
        "-1/3", 0, 10, 20, Nearest, Nearest, "Infinity", Equal, Equal,
    );
    test("-1/3", 1, 10, 20, Floor, Ceiling, "0.0", Equal, Equal);
    test("-1/3", 1, 10, 20, Nearest, Nearest, "0.0", Equal, Equal);
    test("i", 0, 10, 20, Floor, Ceiling, "NaN+NaN*i", Equal, Equal);
    test("i", 0, 10, 20, Nearest, Nearest, "NaN+NaN*i", Equal, Equal);
    test("i", 1, 10, 20, Floor, Ceiling, "0.0", Equal, Equal);
    test("i", 1, 10, 20, Nearest, Nearest, "0.0", Equal, Equal);
    test("-i", 0, 10, 20, Floor, Ceiling, "NaN+NaN*i", Equal, Equal);
    test("-i", 0, 10, 20, Nearest, Nearest, "NaN+NaN*i", Equal, Equal);
    test("-i", 1, 10, 20, Floor, Ceiling, "0.0", Equal, Equal);
    test("-i", 1, 10, 20, Nearest, Nearest, "0.0", Equal, Equal);
    test(
        "1/2+i",
        0,
        10,
        20,
        Floor,
        Ceiling,
        "-1.0000#10",
        Equal,
        Equal,
    );
    test(
        "1/2+i",
        0,
        10,
        20,
        Nearest,
        Nearest,
        "-1.0000#10",
        Equal,
        Equal,
    );
    test("1/2+i", 1, 10, 20, Floor, Ceiling, "0.0", Equal, Equal);
    test("1/2+i", 1, 10, 20, Nearest, Nearest, "0.0", Equal, Equal);
    test(
        "20+i/3",
        0,
        10,
        20,
        Floor,
        Ceiling,
        "-1.0000#10",
        Equal,
        Equal,
    );
    test(
        "20+i/3",
        0,
        10,
        20,
        Nearest,
        Nearest,
        "-1.0000#10",
        Equal,
        Equal,
    );
    test("20+i/3", 1, 10, 20, Floor, Ceiling, "0.0", Equal, Equal);
    test("20+i/3", 1, 10, 20, Nearest, Nearest, "0.0", Equal, Equal);
    test(
        "-100+i",
        0,
        10,
        20,
        Floor,
        Ceiling,
        "Infinity+NaN*i",
        Equal,
        Equal,
    );
    test(
        "-100+i",
        0,
        10,
        20,
        Nearest,
        Nearest,
        "Infinity+NaN*i",
        Equal,
        Equal,
    );
    test("-100+i", 1, 10, 20, Floor, Ceiling, "0.0", Equal, Equal);
    test("-100+i", 1, 10, 20, Nearest, Nearest, "0.0", Equal, Equal);
    test(
        "-100+2i",
        0,
        10,
        20,
        Floor,
        Ceiling,
        "Infinity+NaN*i",
        Equal,
        Equal,
    );
    test(
        "-100+2i",
        0,
        10,
        20,
        Nearest,
        Nearest,
        "Infinity+NaN*i",
        Equal,
        Equal,
    );
    test("-100+2i", 1, 10, 20, Floor, Ceiling, "0.0", Equal, Equal);
    test("-100+2i", 1, 10, 20, Nearest, Nearest, "0.0", Equal, Equal);
    test("-100", 0, 10, 20, Floor, Ceiling, "Infinity", Equal, Equal);
    test(
        "-100", 0, 10, 20, Nearest, Nearest, "Infinity", Equal, Equal,
    );
    test("-100", 1, 10, 20, Floor, Ceiling, "0.0", Equal, Equal);
    test("-100", 1, 10, 20, Nearest, Nearest, "0.0", Equal, Equal);
    test(
        "1/1267650600228229401496703205376",
        0,
        10,
        20,
        Floor,
        Ceiling,
        "-1.0000#10",
        Equal,
        Equal,
    );
    test(
        "1/1267650600228229401496703205376",
        0,
        10,
        20,
        Nearest,
        Nearest,
        "-1.0000#10",
        Equal,
        Equal,
    );
    test(
        "1/1267650600228229401496703205376",
        1,
        10,
        20,
        Floor,
        Ceiling,
        "0.0",
        Equal,
        Equal,
    );
    test(
        "1/1267650600228229401496703205376",
        1,
        10,
        20,
        Nearest,
        Nearest,
        "0.0",
        Equal,
        Equal,
    );
    test(
        "i/1267650600228229401496703205376",
        0,
        10,
        20,
        Floor,
        Ceiling,
        "NaN+NaN*i",
        Equal,
        Equal,
    );
    test(
        "i/1267650600228229401496703205376",
        0,
        10,
        20,
        Nearest,
        Nearest,
        "NaN+NaN*i",
        Equal,
        Equal,
    );
    test(
        "i/1267650600228229401496703205376",
        1,
        10,
        20,
        Floor,
        Ceiling,
        "0.0",
        Equal,
        Equal,
    );
    test(
        "i/1267650600228229401496703205376",
        1,
        10,
        20,
        Nearest,
        Nearest,
        "0.0",
        Equal,
        Equal,
    );
    test(
        "5+i/1267650600228229401496703205376",
        0,
        10,
        20,
        Floor,
        Ceiling,
        "-1.0000#10",
        Equal,
        Equal,
    );
    test(
        "5+i/1267650600228229401496703205376",
        0,
        10,
        20,
        Nearest,
        Nearest,
        "-1.0000#10",
        Equal,
        Equal,
    );
    test(
        "5+i/1267650600228229401496703205376",
        1,
        10,
        20,
        Floor,
        Ceiling,
        "0.0",
        Equal,
        Equal,
    );
    test(
        "5+i/1267650600228229401496703205376",
        1,
        10,
        20,
        Nearest,
        Nearest,
        "0.0",
        Equal,
        Equal,
    );
    test(
        "-2-i/1267650600228229401496703205376",
        0,
        10,
        20,
        Floor,
        Ceiling,
        "Infinity+NaN*i",
        Equal,
        Equal,
    );
    test(
        "-2-i/1267650600228229401496703205376",
        0,
        10,
        20,
        Nearest,
        Nearest,
        "Infinity+NaN*i",
        Equal,
        Equal,
    );
    test(
        "-2-i/1267650600228229401496703205376",
        1,
        10,
        20,
        Floor,
        Ceiling,
        "0.0",
        Equal,
        Equal,
    );
    test(
        "-2-i/1267650600228229401496703205376",
        1,
        10,
        20,
        Nearest,
        Nearest,
        "0.0",
        Equal,
        Equal,
    );
    test(
        "1/3+i/1267650600228229401496703205376",
        0,
        10,
        20,
        Floor,
        Ceiling,
        "-1.0000#10",
        Equal,
        Equal,
    );
    test(
        "1/3+i/1267650600228229401496703205376",
        0,
        10,
        20,
        Nearest,
        Nearest,
        "-1.0000#10",
        Equal,
        Equal,
    );
    test(
        "1/3+i/1267650600228229401496703205376",
        1,
        10,
        20,
        Floor,
        Ceiling,
        "0.0",
        Equal,
        Equal,
    );
    test(
        "1/3+i/1267650600228229401496703205376",
        1,
        10,
        20,
        Nearest,
        Nearest,
        "0.0",
        Equal,
        Equal,
    );
    test(
        "-9/10+i",
        18446744073709551615,
        10,
        20,
        Floor,
        Ceiling,
        "-1.0000#10+1.6943289e-18#20i",
        Less,
        Greater,
    );
    test(
        "-9/10+i",
        18446744073709551615,
        10,
        20,
        Nearest,
        Nearest,
        "-1.0000#10+1.6943289e-18#20i",
        Less,
        Greater,
    );
    test(
        "-1/2-i",
        18446744073709551615,
        10,
        20,
        Floor,
        Ceiling,
        "-1.0000#10-8.6171847e-11#20i",
        Less,
        Greater,
    );
    test(
        "-1/2-i",
        18446744073709551615,
        10,
        20,
        Nearest,
        Nearest,
        "-1.0000#10-8.6171847e-11#20i",
        Less,
        Greater,
    );
    test("3/2", 4, 10, 20, Exact, Exact, "7.0000#10", Equal, Equal);
    test("5", 3, 10, 20, Exact, Exact, "242.00#10", Equal, Equal);
    test("-3", 2, 10, 20, Exact, Exact, "-0.87500#10", Equal, Equal);
}

#[test]
fn test_unsigned_pow_x_minus_1_gaussian_rational_prec() {
    let test = |s,
                base: u64,
                prec_re: u64,
                prec_im: u64,
                out: &str,
                o_re_out: Ordering,
                o_im_out: Ordering| {
        let x = GaussianRational::from_str(s).unwrap();
        for (z, o_re, o_im) in [
            ComplexFloat::unsigned_pow_x_minus_1_gaussian_rational_prec_ref(
                base, &x, prec_re, prec_im,
            ),
            ComplexFloat::unsigned_pow_x_minus_1_gaussian_rational_prec(base, x, prec_re, prec_im),
        ] {
            assert!(z.is_valid());
            assert_eq!(ComparableComplexFloatRef(&z).to_string(), out);
            assert_eq!(o_re, o_re_out);
            assert_eq!(o_im, o_im_out);
        }
    };
    test("3/5-4i/7", 3, 1, 1, "0.50#1-1.0#1i", Less, Greater);
    test(
        "3/5-4i/7",
        3,
        1,
        100,
        "0.50#1-1.1354510574815103404947008422029#100i",
        Less,
        Greater,
    );
    test(
        "3/5-4i/7",
        3,
        100,
        1,
        "0.56459059018986557323275986137042#100-1.0#1i",
        Less,
        Greater,
    );
    test(
        "3/5-4i/7",
        3,
        100,
        100,
        "0.56459059018986557323275986137042#100-1.1354510574815103404947008422029#100i",
        Less,
        Greater,
    );
    test(
        "3/5-4i/7",
        2,
        10,
        20,
        "0.39844#10-0.58477688#20i",
        Greater,
        Less,
    );
    test(
        "3/5-4i/7",
        4,
        10,
        20,
        "0.61328#10-1.6354656#20i",
        Less,
        Less,
    );
    test(
        "3/5-4i/7",
        7,
        10,
        20,
        "0.42334#10-2.8816414#20i",
        Less,
        Less,
    );
    test(
        "3/5-4i/7",
        10,
        10,
        20,
        "0.0043335#10-3.8523026#20i",
        Less,
        Greater,
    );
    test(
        "3/5-4i/7",
        27,
        10,
        20,
        "-3.2227#10-6.8746796#20i",
        Less,
        Greater,
    );
    test(
        "3/5-4i/7",
        100,
        10,
        20,
        "-14.828#10-7.7380142#20i",
        Greater,
        Less,
    );
    test(
        "3/5-4i/7",
        1000,
        10,
        20,
        "-44.688#10+45.511780#20i",
        Greater,
        Greater,
    );
    test(
        "3/5-4i/7",
        18446744073709551615,
        10,
        20,
        "3.5433e11#10-7.7963461e10#20i",
        Greater,
        Less,
    );
    test("3/5-4i/7", 0, 10, 20, "-1.0000#10", Equal, Equal);
    test("3/5-4i/7", 1, 10, 20, "0.0", Equal, Equal);
    test("0", 3, 10, 20, "0.0", Equal, Equal);
    test("0", 4, 10, 20, "0.0", Equal, Equal);
    test("1", 3, 10, 20, "2.0000#10", Equal, Equal);
    test("1", 4, 10, 20, "3.0000#10", Equal, Equal);
    test("-1", 3, 10, 20, "-0.66699#10", Less, Equal);
    test("-1", 4, 10, 20, "-0.75000#10", Equal, Equal);
    test("2", 3, 10, 20, "8.0000#10", Equal, Equal);
    test("2", 4, 10, 20, "15.000#10", Equal, Equal);
    test("-3", 3, 10, 20, "-0.96289#10", Greater, Equal);
    test("-3", 4, 10, 20, "-0.98438#10", Equal, Equal);
    test("1/2", 3, 10, 20, "0.73242#10", Greater, Equal);
    test("1/2", 4, 10, 20, "1.0000#10", Equal, Equal);
    test("-1/2", 3, 10, 20, "-0.42285#10", Less, Equal);
    test("-1/2", 4, 10, 20, "-0.50000#10", Equal, Equal);
    test("3/2", 3, 10, 20, "4.1953#10", Less, Equal);
    test("3/2", 4, 10, 20, "7.0000#10", Equal, Equal);
    test("2/3", 3, 10, 20, "1.0801#10", Less, Equal);
    test("2/3", 4, 10, 20, "1.5195#10", Less, Equal);
    test("-1/3", 3, 10, 20, "-0.30664#10", Less, Equal);
    test("-1/3", 4, 10, 20, "-0.37012#10", Less, Equal);
    test(
        "i",
        3,
        10,
        20,
        "-0.54492#10+0.89057732#20i",
        Greater,
        Greater,
    );
    test("i", 4, 10, 20, "-0.81641#10+0.98302746#20i", Greater, Less);
    test("-i", 3, 10, 20, "-0.54492#10-0.89057732#20i", Greater, Less);
    test(
        "-i",
        4,
        10,
        20,
        "-0.81641#10-0.98302746#20i",
        Greater,
        Greater,
    );
    test(
        "1/2+i",
        3,
        10,
        20,
        "-0.21216#10+1.5425243#20i",
        Greater,
        Less,
    );
    test(
        "1/2+i",
        4,
        10,
        20,
        "-0.63281#10+1.9660549#20i",
        Greater,
        Less,
    );
    test(
        "20+i/3",
        3,
        10,
        20,
        "3.2548e9#10+1.2485263e9#20i",
        Less,
        Greater,
    );
    test(
        "20+i/3",
        4,
        10,
        20,
        "9.8462e11#10+4.9019198e11#20i",
        Greater,
        Less,
    );
    test(
        "-100+i",
        3,
        10,
        20,
        "-1.0000#10+1.7280102e-48#20i",
        Less,
        Greater,
    );
    test(
        "-100+i",
        4,
        10,
        20,
        "-1.0000#10+6.1173949e-61#20i",
        Less,
        Less,
    );
    test(
        "-100+2i",
        3,
        10,
        20,
        "-1.0000#10+1.5719093e-48#20i",
        Greater,
        Greater,
    );
    test(
        "-100+2i",
        4,
        10,
        20,
        "-1.0000#10+2.2445593e-61#20i",
        Greater,
        Greater,
    );
    test("-100", 3, 10, 20, "-1.0000#10", Less, Equal);
    test("-100", 4, 10, 20, "-1.0000#10", Less, Equal);
    test(
        "1/1267650600228229401496703205376",
        3,
        10,
        20,
        "8.6590e-31#10",
        Less,
        Equal,
    );
    test(
        "1/1267650600228229401496703205376",
        4,
        10,
        20,
        "1.0939e-30#10",
        Greater,
        Equal,
    );
    test(
        "i/1267650600228229401496703205376",
        3,
        10,
        20,
        "-3.7557e-61#10+8.6665192e-31#20i",
        Less,
        Less,
    );
    test(
        "i/1267650600228229401496703205376",
        4,
        10,
        20,
        "-5.9799e-61#10+1.0935927e-30#20i",
        Less,
        Less,
    );
    test(
        "5+i/1267650600228229401496703205376",
        3,
        10,
        20,
        "242.00#10+2.1059659e-28#20i",
        Greater,
        Greater,
    );
    test(
        "5+i/1267650600228229401496703205376",
        4,
        10,
        20,
        "1023.0#10+1.1198389e-27#20i",
        Greater,
        Less,
    );
    test(
        "-2-i/1267650600228229401496703205376",
        3,
        10,
        20,
        "-0.88867#10-9.6294710e-32#20i",
        Greater,
        Less,
    );
    test(
        "-2-i/1267650600228229401496703205376",
        4,
        10,
        20,
        "-0.93750#10-6.8349542e-32#20i",
        Greater,
        Greater,
    );
    test(
        "1/3+i/1267650600228229401496703205376",
        3,
        10,
        20,
        "0.44238#10+1.2499285e-30#20i",
        Greater,
        Less,
    );
    test(
        "1/3+i/1267650600228229401496703205376",
        4,
        10,
        20,
        "0.58691#10+1.7359701e-30#20i",
        Less,
        Less,
    );
    test("0", 0, 10, 20, "0.0", Equal, Equal);
    test("0", 1, 10, 20, "0.0", Equal, Equal);
    test("1", 0, 10, 20, "-1.0000#10", Equal, Equal);
    test("1", 1, 10, 20, "0.0", Equal, Equal);
    test("-1", 0, 10, 20, "Infinity", Equal, Equal);
    test("-1", 1, 10, 20, "0.0", Equal, Equal);
    test("2", 0, 10, 20, "-1.0000#10", Equal, Equal);
    test("2", 1, 10, 20, "0.0", Equal, Equal);
    test("-3", 0, 10, 20, "Infinity", Equal, Equal);
    test("-3", 1, 10, 20, "0.0", Equal, Equal);
    test("1/2", 0, 10, 20, "-1.0000#10", Equal, Equal);
    test("1/2", 1, 10, 20, "0.0", Equal, Equal);
    test("-1/2", 0, 10, 20, "Infinity", Equal, Equal);
    test("-1/2", 1, 10, 20, "0.0", Equal, Equal);
    test("3/2", 0, 10, 20, "-1.0000#10", Equal, Equal);
    test("3/2", 1, 10, 20, "0.0", Equal, Equal);
    test("2/3", 0, 10, 20, "-1.0000#10", Equal, Equal);
    test("2/3", 1, 10, 20, "0.0", Equal, Equal);
    test("-1/3", 0, 10, 20, "Infinity", Equal, Equal);
    test("-1/3", 1, 10, 20, "0.0", Equal, Equal);
    test("i", 0, 10, 20, "NaN+NaN*i", Equal, Equal);
    test("i", 1, 10, 20, "0.0", Equal, Equal);
    test("-i", 0, 10, 20, "NaN+NaN*i", Equal, Equal);
    test("-i", 1, 10, 20, "0.0", Equal, Equal);
    test("1/2+i", 0, 10, 20, "-1.0000#10", Equal, Equal);
    test("1/2+i", 1, 10, 20, "0.0", Equal, Equal);
    test("20+i/3", 0, 10, 20, "-1.0000#10", Equal, Equal);
    test("20+i/3", 1, 10, 20, "0.0", Equal, Equal);
    test("-100+i", 0, 10, 20, "Infinity+NaN*i", Equal, Equal);
    test("-100+i", 1, 10, 20, "0.0", Equal, Equal);
    test("-100+2i", 0, 10, 20, "Infinity+NaN*i", Equal, Equal);
    test("-100+2i", 1, 10, 20, "0.0", Equal, Equal);
    test("-100", 0, 10, 20, "Infinity", Equal, Equal);
    test("-100", 1, 10, 20, "0.0", Equal, Equal);
    test(
        "1/1267650600228229401496703205376",
        0,
        10,
        20,
        "-1.0000#10",
        Equal,
        Equal,
    );
    test(
        "1/1267650600228229401496703205376",
        1,
        10,
        20,
        "0.0",
        Equal,
        Equal,
    );
    test(
        "i/1267650600228229401496703205376",
        0,
        10,
        20,
        "NaN+NaN*i",
        Equal,
        Equal,
    );
    test(
        "i/1267650600228229401496703205376",
        1,
        10,
        20,
        "0.0",
        Equal,
        Equal,
    );
    test(
        "5+i/1267650600228229401496703205376",
        0,
        10,
        20,
        "-1.0000#10",
        Equal,
        Equal,
    );
    test(
        "5+i/1267650600228229401496703205376",
        1,
        10,
        20,
        "0.0",
        Equal,
        Equal,
    );
    test(
        "-2-i/1267650600228229401496703205376",
        0,
        10,
        20,
        "Infinity+NaN*i",
        Equal,
        Equal,
    );
    test(
        "-2-i/1267650600228229401496703205376",
        1,
        10,
        20,
        "0.0",
        Equal,
        Equal,
    );
    test(
        "1/3+i/1267650600228229401496703205376",
        0,
        10,
        20,
        "-1.0000#10",
        Equal,
        Equal,
    );
    test(
        "1/3+i/1267650600228229401496703205376",
        1,
        10,
        20,
        "0.0",
        Equal,
        Equal,
    );
    test(
        "-9/10+i",
        18446744073709551615,
        10,
        20,
        "-1.0000#10+1.6943289e-18#20i",
        Less,
        Greater,
    );
    test(
        "-1/2-i",
        18446744073709551615,
        10,
        20,
        "-1.0000#10-8.6171847e-11#20i",
        Less,
        Greater,
    );
}

#[test]
#[should_panic]
fn unsigned_pow_x_minus_1_gaussian_rational_prec_round_fail_1() {
    ComplexFloat::unsigned_pow_x_minus_1_gaussian_rational_prec_round(
        3,
        GaussianRational::from_str("3/5-4i/7").unwrap(),
        0,
        10,
        Floor,
        Floor,
    );
}

#[test]
#[should_panic]
fn unsigned_pow_x_minus_1_gaussian_rational_prec_round_ref_fail_1() {
    ComplexFloat::unsigned_pow_x_minus_1_gaussian_rational_prec_round_ref(
        3,
        &GaussianRational::from_str("3/5-4i/7").unwrap(),
        0,
        10,
        Floor,
        Floor,
    );
}

#[test]
#[should_panic]
fn unsigned_pow_x_minus_1_gaussian_rational_prec_round_fail_2() {
    ComplexFloat::unsigned_pow_x_minus_1_gaussian_rational_prec_round(
        1,
        GaussianRational::from_str("3/5-4i/7").unwrap(),
        0,
        10,
        Floor,
        Floor,
    );
}

#[test]
#[should_panic]
fn unsigned_pow_x_minus_1_gaussian_rational_prec_round_ref_fail_2() {
    ComplexFloat::unsigned_pow_x_minus_1_gaussian_rational_prec_round_ref(
        1,
        &GaussianRational::from_str("3/5-4i/7").unwrap(),
        0,
        10,
        Floor,
        Floor,
    );
}

#[test]
#[should_panic]
fn unsigned_pow_x_minus_1_gaussian_rational_prec_round_fail_3() {
    ComplexFloat::unsigned_pow_x_minus_1_gaussian_rational_prec_round(
        3,
        GaussianRational::from_str("3/5-4i/7").unwrap(),
        10,
        0,
        Floor,
        Floor,
    );
}

#[test]
#[should_panic]
fn unsigned_pow_x_minus_1_gaussian_rational_prec_round_ref_fail_3() {
    ComplexFloat::unsigned_pow_x_minus_1_gaussian_rational_prec_round_ref(
        3,
        &GaussianRational::from_str("3/5-4i/7").unwrap(),
        10,
        0,
        Floor,
        Floor,
    );
}

#[test]
#[should_panic]
fn unsigned_pow_x_minus_1_gaussian_rational_prec_round_fail_4() {
    ComplexFloat::unsigned_pow_x_minus_1_gaussian_rational_prec_round(
        1,
        GaussianRational::from_str("3/5-4i/7").unwrap(),
        10,
        0,
        Floor,
        Floor,
    );
}

#[test]
#[should_panic]
fn unsigned_pow_x_minus_1_gaussian_rational_prec_round_ref_fail_4() {
    ComplexFloat::unsigned_pow_x_minus_1_gaussian_rational_prec_round_ref(
        1,
        &GaussianRational::from_str("3/5-4i/7").unwrap(),
        10,
        0,
        Floor,
        Floor,
    );
}

#[test]
#[should_panic]
fn unsigned_pow_x_minus_1_gaussian_rational_prec_round_fail_5() {
    ComplexFloat::unsigned_pow_x_minus_1_gaussian_rational_prec_round(
        3,
        GaussianRational::from_str("3/5-4i/7").unwrap(),
        5,
        5,
        Exact,
        Floor,
    );
}

#[test]
#[should_panic]
fn unsigned_pow_x_minus_1_gaussian_rational_prec_round_ref_fail_5() {
    ComplexFloat::unsigned_pow_x_minus_1_gaussian_rational_prec_round_ref(
        3,
        &GaussianRational::from_str("3/5-4i/7").unwrap(),
        5,
        5,
        Exact,
        Floor,
    );
}

#[test]
#[should_panic]
fn unsigned_pow_x_minus_1_gaussian_rational_prec_round_fail_6() {
    ComplexFloat::unsigned_pow_x_minus_1_gaussian_rational_prec_round(
        3,
        GaussianRational::from_str("3/5-4i/7").unwrap(),
        5,
        5,
        Floor,
        Exact,
    );
}

#[test]
#[should_panic]
fn unsigned_pow_x_minus_1_gaussian_rational_prec_round_ref_fail_6() {
    ComplexFloat::unsigned_pow_x_minus_1_gaussian_rational_prec_round_ref(
        3,
        &GaussianRational::from_str("3/5-4i/7").unwrap(),
        5,
        5,
        Floor,
        Exact,
    );
}

#[test]
#[should_panic]
fn unsigned_pow_x_minus_1_gaussian_rational_prec_fail_1() {
    ComplexFloat::unsigned_pow_x_minus_1_gaussian_rational_prec(
        3,
        GaussianRational::from_str("3/5-4i/7").unwrap(),
        0,
        10,
    );
}

#[test]
#[should_panic]
fn unsigned_pow_x_minus_1_gaussian_rational_prec_ref_fail_1() {
    ComplexFloat::unsigned_pow_x_minus_1_gaussian_rational_prec_ref(
        3,
        &GaussianRational::from_str("3/5-4i/7").unwrap(),
        0,
        10,
    );
}

#[test]
#[should_panic]
fn unsigned_pow_x_minus_1_gaussian_rational_prec_fail_2() {
    ComplexFloat::unsigned_pow_x_minus_1_gaussian_rational_prec(
        1,
        GaussianRational::from_str("3/5-4i/7").unwrap(),
        0,
        10,
    );
}

#[test]
#[should_panic]
fn unsigned_pow_x_minus_1_gaussian_rational_prec_ref_fail_2() {
    ComplexFloat::unsigned_pow_x_minus_1_gaussian_rational_prec_ref(
        1,
        &GaussianRational::from_str("3/5-4i/7").unwrap(),
        0,
        10,
    );
}

#[test]
#[should_panic]
fn unsigned_pow_x_minus_1_gaussian_rational_prec_fail_3() {
    ComplexFloat::unsigned_pow_x_minus_1_gaussian_rational_prec(
        3,
        GaussianRational::from_str("3/5-4i/7").unwrap(),
        10,
        0,
    );
}

#[test]
#[should_panic]
fn unsigned_pow_x_minus_1_gaussian_rational_prec_ref_fail_3() {
    ComplexFloat::unsigned_pow_x_minus_1_gaussian_rational_prec_ref(
        3,
        &GaussianRational::from_str("3/5-4i/7").unwrap(),
        10,
        0,
    );
}

#[test]
#[should_panic]
fn unsigned_pow_x_minus_1_gaussian_rational_prec_fail_4() {
    ComplexFloat::unsigned_pow_x_minus_1_gaussian_rational_prec(
        1,
        GaussianRational::from_str("3/5-4i/7").unwrap(),
        10,
        0,
    );
}

#[test]
#[should_panic]
fn unsigned_pow_x_minus_1_gaussian_rational_prec_ref_fail_4() {
    ComplexFloat::unsigned_pow_x_minus_1_gaussian_rational_prec_ref(
        1,
        &GaussianRational::from_str("3/5-4i/7").unwrap(),
        10,
        0,
    );
}

#[allow(clippy::needless_pass_by_value)]
fn unsigned_pow_x_minus_1_gaussian_rational_prec_round_helper(
    (x, base, prec_re, prec_im, rm_re, rm_im): (
        GaussianRational,
        u64,
        u64,
        u64,
        RoundingMode,
        RoundingMode,
    ),
) {
    let (z, o_re, o_im) = ComplexFloat::unsigned_pow_x_minus_1_gaussian_rational_prec_round_ref(
        base, &x, prec_re, prec_im, rm_re, rm_im,
    );
    assert!(z.is_valid());
    let (z_alt, o_re_alt, o_im_alt) =
        ComplexFloat::unsigned_pow_x_minus_1_gaussian_rational_prec_round(
            base,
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
    // - the result for the conjugate is the conjugate of the result
    if base > 1 && x.numerator_ref().imaginary != 0u32 {
        let (z_alt, o_re_alt, o_im_alt) =
            ComplexFloat::unsigned_pow_x_minus_1_gaussian_rational_prec_round(
                base,
                (&x).conjugate(),
                prec_re,
                prec_im,
                rm_re,
                -rm_im,
            );
        assert_eq!(
            ComparableComplexFloatRef(&z_alt),
            ComparableComplexFloatRef(&(&z).conjugate())
        );
        assert_eq!(o_re_alt, o_re);
        assert_eq!(o_im_alt, o_im.reverse());
    }
    // - agrees with `power_of_2_x_minus_1_gaussian_rational`, if the base is 2
    if base == 2 {
        let (z_alt, o_re_alt, o_im_alt) =
            ComplexFloat::power_of_2_x_minus_1_gaussian_rational_prec_round_ref(
                &x, prec_re, prec_im, rm_re, rm_im,
            );
        assert_eq!(
            ComparableComplexFloatRef(&z_alt),
            ComparableComplexFloatRef(&z)
        );
        assert_eq!(o_re_alt, o_re);
        assert_eq!(o_im_alt, o_im);
    }
    // - agrees with `power_of_10_x_minus_1_gaussian_rational`, if the base is 10
    if base == 10 {
        let (z_alt, o_re_alt, o_im_alt) =
            ComplexFloat::power_of_10_x_minus_1_gaussian_rational_prec_round_ref(
                &x, prec_re, prec_im, rm_re, rm_im,
            );
        assert_eq!(
            ComparableComplexFloatRef(&z_alt),
            ComparableComplexFloatRef(&z)
        );
        assert_eq!(o_re_alt, o_re);
        assert_eq!(o_im_alt, o_im);
    }
    // - the power of the square of the base is the power of the base with twice the exponent
    if base > 1 && base < 0x1_0000_0000 && true && rm_re != Exact && rm_im != Exact {
        let (z_alt, o_re_alt, o_im_alt) =
            ComplexFloat::unsigned_pow_x_minus_1_gaussian_rational_prec_round_ref(
                base * base,
                &x,
                prec_re,
                prec_im,
                rm_re,
                rm_im,
            );
        let (z_alt_2, o_re_alt_2, o_im_alt_2) =
            ComplexFloat::unsigned_pow_x_minus_1_gaussian_rational_prec_round(
                base,
                &x * GaussianRational::TWO,
                prec_re,
                prec_im,
                rm_re,
                rm_im,
            );
        assert_eq!(z_alt, z_alt_2);
        assert_eq!(o_re_alt, o_re_alt_2);
        assert_eq!(o_im_alt, o_im_alt_2);
    }
    // - the imaginary part is that of the power
    let (z_alt, _, o_im_alt) = ComplexFloat::unsigned_pow_gaussian_rational_prec_round_ref(
        base, &x, prec_re, prec_im, Floor, rm_im,
    );
    assert_eq!(
        ComparableFloatRef(&z_alt.imaginary),
        ComparableFloatRef(&z.imaginary)
    );
    assert_eq!(o_im_alt, o_im);
}

#[test]
fn unsigned_pow_x_minus_1_gaussian_rational_prec_round_properties() {
    gaussian_rational_unsigned_pow_x_minus_1_part_precs_and_rms_gen()
        .test_properties(unsigned_pow_x_minus_1_gaussian_rational_prec_round_helper);
}

#[allow(clippy::needless_pass_by_value)]
fn unsigned_pow_x_minus_1_gaussian_rational_prec_helper(
    (x, base, prec_re, prec_im): (GaussianRational, u64, u64, u64),
) {
    let (z, o_re, o_im) =
        ComplexFloat::unsigned_pow_x_minus_1_gaussian_rational_prec_ref(base, &x, prec_re, prec_im);
    assert!(z.is_valid());
    let (z_alt, o_re_alt, o_im_alt) = ComplexFloat::unsigned_pow_x_minus_1_gaussian_rational_prec(
        base,
        x.clone(),
        prec_re,
        prec_im,
    );
    assert_eq!(
        ComparableComplexFloatRef(&z_alt),
        ComparableComplexFloatRef(&z)
    );
    assert_eq!(o_re_alt, o_re);
    assert_eq!(o_im_alt, o_im);
    let (z_alt, o_re_alt, o_im_alt) =
        ComplexFloat::unsigned_pow_x_minus_1_gaussian_rational_prec_round_ref(
            base, &x, prec_re, prec_im, Nearest, Nearest,
        );
    assert_eq!(
        ComparableComplexFloatRef(&z_alt),
        ComparableComplexFloatRef(&z)
    );
    assert_eq!(o_re_alt, o_re);
    assert_eq!(o_im_alt, o_im);
}

#[test]
fn unsigned_pow_x_minus_1_gaussian_rational_prec_properties() {
    gaussian_rational_unsigned_base_part_precs_gen()
        .test_properties(unsigned_pow_x_minus_1_gaussian_rational_prec_helper);
}
