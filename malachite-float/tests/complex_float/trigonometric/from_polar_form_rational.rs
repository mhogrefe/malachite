// Copyright © 2026 Mikhail Hogrefe
//
// This file is part of Malachite.
//
// Malachite is free software: you can redistribute it and/or modify it under the terms of the GNU
// Lesser General Public License (LGPL) as published by the Free Software Foundation; either version
// 3 of the License, or (at your option) any later version. See <https://www.gnu.org/licenses/>.

use core::str::FromStr;
use malachite_base::num::arithmetic::traits::Conjugate;
use malachite_base::rounding_modes::RoundingMode::{self, *};
use malachite_float::complex_big_exponent_float::ComparableComplexBigExponentFloatRef;
use malachite_float::test_util::generators::{
    rational_pair_part_precs_and_rms_gen_var_1, rational_pair_part_precs_and_rms_gen_var_2,
    rational_pair_part_precs_gen, rational_pair_period_part_precs_and_rms_gen,
    rational_pair_period_part_precs_gen,
};
use malachite_float::{ComparableComplexFloatRef, ComplexBigExponentFloat, ComplexFloat};
use malachite_q::Rational;
use std::cmp::Ordering::{self, *};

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
            ComplexFloat::from_polar_form_rational_prec_round_ref(
                &r, &theta, prec_re, prec_im, rm_re, rm_im,
            ),
            ComplexFloat::from_polar_form_rational_prec_round(
                r, theta, prec_re, prec_im, rm_re, rm_im,
            ),
        ] {
            assert!(z.is_valid());
            assert_eq!(ComparableComplexFloatRef(&z).to_string(), out);
            assert_eq!(o_re, o_re_out);
            assert_eq!(o_im, o_im_out);
        }
    };
    test(
        "7/5",
        "2/3",
        1,
        1,
        Floor,
        Ceiling,
        "1.0#1+1.0#1i",
        Less,
        Greater,
    );
    test(
        "7/5",
        "2/3",
        1,
        1,
        Ceiling,
        Floor,
        "2.0#1+0.50#1i",
        Greater,
        Less,
    );
    test("7/5", "2/3", 1, 1, Down, Up, "1.0#1+1.0#1i", Less, Greater);
    test("7/5", "2/3", 1, 1, Up, Down, "2.0#1+0.50#1i", Greater, Less);
    test(
        "7/5",
        "2/3",
        1,
        1,
        Nearest,
        Nearest,
        "1.0#1+1.0#1i",
        Less,
        Greater,
    );
    test(
        "7/5",
        "2/3",
        1,
        100,
        Floor,
        Ceiling,
        "1.0#1+0.86571772429763181084984104709038#100i",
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
        "2.0#1+0.86571772429763181084984104708959#100i",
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
        "1.0#1+0.86571772429763181084984104709038#100i",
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
        "2.0#1+0.86571772429763181084984104708959#100i",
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
        "1.0#1+0.86571772429763181084984104708959#100i",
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
        "1.1002421650877272010139119914906#100+1.0#1i",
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
        "1.1002421650877272010139119914922#100+0.50#1i",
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
        "1.1002421650877272010139119914906#100+1.0#1i",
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
        "1.1002421650877272010139119914922#100+0.50#1i",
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
        "1.1002421650877272010139119914922#100+1.0#1i",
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
        "1.1002407#20+0.86571772429763183#53i",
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
        "1.1002426#20+0.86571772429763172#53i",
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
        "1.1002407#20+0.86571772429763183#53i",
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
        "1.1002426#20+0.86571772429763172#53i",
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
        "1.1002426#20+0.86571772429763183#53i",
        Greater,
        Greater,
    );
    test("0", "0", 10, 5, Nearest, Floor, "0.0", Equal, Equal);
    test("0", "0", 10, 5, Ceiling, Nearest, "0.0", Equal, Equal);
    test("0", "-1/3", 10, 5, Nearest, Floor, "0.0", Equal, Equal);
    test("0", "-1/3", 10, 5, Ceiling, Nearest, "0.0", Equal, Equal);
    test(
        "7/5",
        "0",
        10,
        5,
        Nearest,
        Floor,
        "1.4004#10",
        Greater,
        Equal,
    );
    test(
        "7/5",
        "0",
        10,
        5,
        Ceiling,
        Nearest,
        "1.4004#10",
        Greater,
        Equal,
    );
    test(
        "-7/5",
        "0",
        10,
        5,
        Nearest,
        Floor,
        "-1.4004#10",
        Less,
        Equal,
    );
    test(
        "-7/5",
        "0",
        10,
        5,
        Ceiling,
        Nearest,
        "-1.3984#10",
        Greater,
        Equal,
    );
    test(
        "1/3",
        "0",
        10,
        5,
        Nearest,
        Floor,
        "0.33350#10",
        Greater,
        Equal,
    );
    test(
        "1/3",
        "0",
        10,
        5,
        Ceiling,
        Nearest,
        "0.33350#10",
        Greater,
        Equal,
    );
    test(
        "-7/5",
        "2/3",
        10,
        5,
        Nearest,
        Floor,
        "-1.0996#10-0.875#5i",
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
        "-1.0996#10-0.875#5i",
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
        "1.0996#10-0.875#5i",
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
        "1.1016#10-0.875#5i",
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
        "0.57520#10-0.344#5i",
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
        "0.57520#10-0.344#5i",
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
        "-1.0000#10-0.00128#5i",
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
        "-0.99902#10-0.00128#5i",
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
        "1.44#5+1.3642e-12#10i",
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
        "1.50#5+1.3625e-12#10i",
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
        "1.44#5+1.3642e-12#10i",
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
        "1.50#5+1.3625e-12#10i",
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
        "1.50#5+1.3642e-12#10i",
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
        "-3.00#5+9.0949e-13#10i",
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
        "-2.88#5+9.0861e-13#10i",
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
        "-2.88#5+9.0949e-13#10i",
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
        "-3.00#5+9.0861e-13#10i",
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
        "-3.00#5+9.0949e-13#10i",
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
        "1.44#5+1.5008e-20#10i",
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
        "1.50#5+1.4982e-20#10i",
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
        "1.44#5+1.5008e-20#10i",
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
        "1.50#5+1.4982e-20#10i",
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
        "1.50#5+1.5008e-20#10i",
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
        "0.328#5+9.0949e-13#10i",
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
        "0.344#5+9.0861e-13#10i",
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
        "0.328#5+9.0949e-13#10i",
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
        "0.344#5+9.0861e-13#10i",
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
        "0.328#5+9.0949e-13#10i",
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
        "0.969#5+9.0949e-13#10i",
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
        "1.00#5+9.0861e-13#10i",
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
        "0.969#5+9.0949e-13#10i",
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
        "1.00#5+9.0861e-13#10i",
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
        "1.00#5+9.0949e-13#10i",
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
        "0.969#5+9.0949e-13#10i",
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
        "1.00#5+9.0861e-13#10i",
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
        "0.969#5+9.0949e-13#10i",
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
        "1.00#5+9.0861e-13#10i",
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
        "1.00#5+9.0949e-13#10i",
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
        "0.50#1+9.1e-13#1i",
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
        "1.0#1+4.5e-13#1i",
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
        "0.50#1+9.1e-13#1i",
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
        "1.0#1+4.5e-13#1i",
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
        "1.0#1+9.1e-13#1i",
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
            ComplexFloat::from_polar_form_rational_prec_ref(&r, &theta, prec_re, prec_im),
            ComplexFloat::from_polar_form_rational_prec(r, theta, prec_re, prec_im),
        ] {
            assert!(z.is_valid());
            assert_eq!(ComparableComplexFloatRef(&z).to_string(), out);
            assert_eq!(o_re, o_re_out);
            assert_eq!(o_im, o_im_out);
        }
    };
    test("7/5", "2/3", 1, 1, "1.0#1+1.0#1i", Less, Greater);
    test(
        "7/5",
        "2/3",
        1,
        100,
        "1.0#1+0.86571772429763181084984104708959#100i",
        Less,
        Less,
    );
    test(
        "7/5",
        "2/3",
        100,
        1,
        "1.1002421650877272010139119914922#100+1.0#1i",
        Greater,
        Greater,
    );
    test(
        "7/5",
        "2/3",
        20,
        53,
        "1.1002426#20+0.86571772429763183#53i",
        Greater,
        Greater,
    );
    test("0", "0", 10, 5, "0.0", Equal, Equal);
    test("0", "-1/3", 10, 5, "0.0", Equal, Equal);
    test("7/5", "0", 10, 5, "1.4004#10", Greater, Equal);
    test("-7/5", "0", 10, 5, "-1.4004#10", Less, Equal);
    test("1/3", "0", 10, 5, "0.33350#10", Greater, Equal);
    test("-7/5", "2/3", 10, 5, "-1.0996#10-0.875#5i", Greater, Less);
    test("7/5", "-2/3", 10, 5, "1.0996#10-0.875#5i", Less, Less);
    test("2/3", "100", 10, 5, "0.57520#10-0.344#5i", Greater, Less);
    test("1", "22/7", 10, 5, "-1.0000#10-0.00128#5i", Less, Less);
    // - the angle is tiny, and r and r * theta are dyadic
    test(
        "3/2",
        "1/1099511627776",
        5,
        10,
        "1.50#5+1.3642e-12#10i",
        Greater,
        Greater,
    );
    test(
        "-3",
        "-1/3298534883328",
        5,
        10,
        "-3.00#5+9.0949e-13#10i",
        Less,
        Greater,
    );
    // - the angle is tiny, and r is dyadic, but r * theta is not
    test(
        "3/2",
        "1/100000000000000000000",
        5,
        10,
        "1.50#5+1.5008e-20#10i",
        Greater,
        Greater,
    );
    // - the angle is tiny, and r * theta is dyadic, but r is not
    test(
        "1/3",
        "3/1099511627776",
        5,
        10,
        "0.328#5+9.0949e-13#10i",
        Less,
        Greater,
    );
    // - the angle is tiny, but r has too many bits for nudging: *g > -Integer::from(b + 1)
    test(
        "1329227995784915872903807060280344577/1329227995784915872903807060280344576",
        "1/1099511627776",
        5,
        10,
        "1.00#5+9.0949e-13#10i",
        Greater,
        Greater,
    );
    // - the first approximations are not good enough
    test(
        "30000000000000000000000000000000000000001/30000000000000000000000000000000000000000",
        "1/1099511627776",
        5,
        10,
        "1.00#5+9.0949e-13#10i",
        Greater,
        Greater,
    );
    test(
        "30000000000000000000000000000000000000001/30000000000000000000000000000000000000000",
        "1/1099511627776",
        1,
        1,
        "1.0#1+9.1e-13#1i",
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
            ComplexFloat::from_polar_form_with_period_rational_prec_round_ref(
                &r, &theta, u, prec_re, prec_im, rm_re, rm_im,
            ),
            ComplexFloat::from_polar_form_with_period_rational_prec_round(
                r, theta, u, prec_re, prec_im, rm_re, rm_im,
            ),
        ] {
            assert!(z.is_valid());
            assert_eq!(ComparableComplexFloatRef(&z).to_string(), out);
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
        "0.50#1+2.0#1i",
        Less,
        Greater,
    );
    test(
        "7/5",
        "200/3",
        360,
        1,
        1,
        Ceiling,
        Floor,
        "1.0#1+1.0#1i",
        Greater,
        Less,
    );
    test(
        "7/5",
        "200/3",
        360,
        1,
        1,
        Down,
        Up,
        "0.50#1+2.0#1i",
        Less,
        Greater,
    );
    test(
        "7/5",
        "200/3",
        360,
        1,
        1,
        Up,
        Down,
        "1.0#1+1.0#1i",
        Greater,
        Less,
    );
    test(
        "7/5",
        "200/3",
        360,
        1,
        1,
        Nearest,
        Nearest,
        "0.50#1+1.0#1i",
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
        "0.50#1+1.2855025496323836206625459814420#100i",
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
        "1.0#1+1.2855025496323836206625459814404#100i",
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
        "0.50#1+1.2855025496323836206625459814420#100i",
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
        "1.0#1+1.2855025496323836206625459814404#100i",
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
        "0.50#1+1.2855025496323836206625459814404#100i",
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
        "0.55451167245481955317446074825286#100+2.0#1i",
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
        "0.55451167245481955317446074825365#100+1.0#1i",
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
        "0.55451167245481955317446074825286#100+2.0#1i",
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
        "0.55451167245481955317446074825365#100+1.0#1i",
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
        "0.55451167245481955317446074825365#100+1.0#1i",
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
        "0.55451107#20+1.2855025496323838#53i",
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
        "0.55451202#20+1.2855025496323835#53i",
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
        "0.55451107#20+1.2855025496323838#53i",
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
        "0.55451202#20+1.2855025496323835#53i",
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
        "0.55451202#20+1.2855025496323835#53i",
        Greater,
        Less,
    );
    test(
        "2/3",
        "0",
        360,
        10,
        5,
        Nearest,
        Floor,
        "0.66699#10",
        Greater,
        Equal,
    );
    test(
        "2/3",
        "0",
        360,
        10,
        5,
        Ceiling,
        Nearest,
        "0.66699#10",
        Greater,
        Equal,
    );
    test(
        "2/3",
        "30",
        360,
        10,
        5,
        Nearest,
        Floor,
        "0.57715#10+0.328#5i",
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
        "0.57812#10+0.328#5i",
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
        "0.47119#10+0.469#5i",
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
        "0.47168#10+0.469#5i",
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
        "0.33350#10+0.562#5i",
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
        "0.33350#10+0.562#5i",
        Greater,
        Less,
    );
    test(
        "2/3", "90", 360, 10, 5, Nearest, Floor, "0.656#5i", Equal, Less,
    );
    test(
        "2/3", "90", 360, 10, 5, Ceiling, Nearest, "0.656#5i", Equal, Less,
    );
    test(
        "2/3",
        "120",
        360,
        10,
        5,
        Nearest,
        Floor,
        "-0.33350#10+0.562#5i",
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
        "-0.33301#10+0.562#5i",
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
        "-0.47119#10+0.469#5i",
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
        "-0.47119#10+0.469#5i",
        Greater,
        Less,
    );
    test(
        "2/3",
        "180",
        360,
        10,
        5,
        Nearest,
        Floor,
        "-0.66699#10",
        Less,
        Equal,
    );
    test(
        "2/3",
        "180",
        360,
        10,
        5,
        Ceiling,
        Nearest,
        "-0.66602#10",
        Greater,
        Equal,
    );
    test(
        "2/3",
        "270",
        360,
        10,
        5,
        Nearest,
        Floor,
        "-0.688#5i",
        Equal,
        Less,
    );
    test(
        "2/3",
        "270",
        360,
        10,
        5,
        Ceiling,
        Nearest,
        "-0.656#5i",
        Equal,
        Greater,
    );
    test(
        "2/3",
        "360",
        360,
        10,
        5,
        Nearest,
        Floor,
        "0.66699#10",
        Greater,
        Equal,
    );
    test(
        "2/3",
        "360",
        360,
        10,
        5,
        Ceiling,
        Nearest,
        "0.66699#10",
        Greater,
        Equal,
    );
    test(
        "2/3",
        "-90",
        360,
        10,
        5,
        Nearest,
        Floor,
        "-0.688#5i",
        Equal,
        Less,
    );
    test(
        "2/3",
        "-90",
        360,
        10,
        5,
        Ceiling,
        Nearest,
        "-0.656#5i",
        Equal,
        Greater,
    );
    test(
        "2/3",
        "-180",
        360,
        10,
        5,
        Nearest,
        Floor,
        "-0.66699#10-0.0i",
        Less,
        Equal,
    );
    test(
        "2/3",
        "-180",
        360,
        10,
        5,
        Ceiling,
        Nearest,
        "-0.66602#10-0.0i",
        Greater,
        Equal,
    );
    test(
        "2/3",
        "1000/3",
        360,
        10,
        5,
        Nearest,
        Floor,
        "0.59570#10-0.312#5i",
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
        "0.59668#10-0.297#5i",
        Greater,
        Greater,
    );
    test(
        "-2/3",
        "90",
        360,
        10,
        5,
        Nearest,
        Floor,
        "-0.0-0.688#5i",
        Equal,
        Less,
    );
    test(
        "-2/3",
        "90",
        360,
        10,
        5,
        Ceiling,
        Nearest,
        "-0.0-0.656#5i",
        Equal,
        Greater,
    );
    test(
        "-2/3",
        "180",
        360,
        10,
        5,
        Nearest,
        Floor,
        "0.66699#10-0.0i",
        Greater,
        Equal,
    );
    test(
        "-2/3",
        "180",
        360,
        10,
        5,
        Ceiling,
        Nearest,
        "0.66699#10-0.0i",
        Greater,
        Equal,
    );
    test(
        "-2/3",
        "-90",
        360,
        10,
        5,
        Nearest,
        Floor,
        "-0.0+0.656#5i",
        Equal,
        Less,
    );
    test(
        "-2/3",
        "-90",
        360,
        10,
        5,
        Ceiling,
        Nearest,
        "-0.0+0.656#5i",
        Equal,
        Less,
    );
    test(
        "-2/3",
        "-60",
        360,
        10,
        5,
        Nearest,
        Floor,
        "-0.33350#10+0.562#5i",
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
        "-0.33301#10+0.562#5i",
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
        "-0.70020#10-1.25#5i",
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
        "0.24316#10+1.38#5i",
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
        "1.4004#10+3.12e-17#5i",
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
        "1.44#5+2.3814e-14#10i",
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
        "1.50#5+2.3787e-14#10i",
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
        "1.44#5+2.3814e-14#10i",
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
        "1.50#5+2.3787e-14#10i",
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
        "1.50#5+2.3814e-14#10i",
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
        "0.328#5-1.7625e-15#10i",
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
        "0.344#5-1.7642e-15#10i",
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
        "0.328#5-1.7642e-15#10i",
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
        "0.344#5-1.7625e-15#10i",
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
        "0.328#5-1.7642e-15#10i",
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
        "1.0#1+1.7320499#20i",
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
            ComplexFloat::from_polar_form_with_period_rational_prec_ref(
                &r, &theta, u, prec_re, prec_im,
            ),
            ComplexFloat::from_polar_form_with_period_rational_prec(r, theta, u, prec_re, prec_im),
        ] {
            assert!(z.is_valid());
            assert_eq!(ComparableComplexFloatRef(&z).to_string(), out);
            assert_eq!(o_re, o_re_out);
            assert_eq!(o_im, o_im_out);
        }
    };
    test("7/5", "200/3", 360, 1, 1, "0.50#1+1.0#1i", Less, Less);
    test(
        "7/5",
        "200/3",
        360,
        1,
        100,
        "0.50#1+1.2855025496323836206625459814404#100i",
        Less,
        Less,
    );
    test(
        "7/5",
        "200/3",
        360,
        100,
        1,
        "0.55451167245481955317446074825365#100+1.0#1i",
        Greater,
        Less,
    );
    test(
        "7/5",
        "200/3",
        360,
        20,
        53,
        "0.55451202#20+1.2855025496323835#53i",
        Greater,
        Less,
    );
    test("2/3", "0", 360, 10, 5, "0.66699#10", Greater, Equal);
    test("2/3", "30", 360, 10, 5, "0.57715#10+0.328#5i", Less, Less);
    test("2/3", "45", 360, 10, 5, "0.47119#10+0.469#5i", Less, Less);
    test(
        "2/3",
        "60",
        360,
        10,
        5,
        "0.33350#10+0.562#5i",
        Greater,
        Less,
    );
    test("2/3", "90", 360, 10, 5, "0.656#5i", Equal, Less);
    test("2/3", "120", 360, 10, 5, "-0.33350#10+0.562#5i", Less, Less);
    test(
        "2/3",
        "135",
        360,
        10,
        5,
        "-0.47119#10+0.469#5i",
        Greater,
        Less,
    );
    test("2/3", "180", 360, 10, 5, "-0.66699#10", Less, Equal);
    test("2/3", "270", 360, 10, 5, "-0.656#5i", Equal, Greater);
    test("2/3", "360", 360, 10, 5, "0.66699#10", Greater, Equal);
    test("2/3", "-90", 360, 10, 5, "-0.656#5i", Equal, Greater);
    test("2/3", "-180", 360, 10, 5, "-0.66699#10-0.0i", Less, Equal);
    test(
        "2/3",
        "1000/3",
        360,
        10,
        5,
        "0.59570#10-0.297#5i",
        Less,
        Greater,
    );
    test("-2/3", "90", 360, 10, 5, "-0.0-0.656#5i", Equal, Greater);
    test("-2/3", "180", 360, 10, 5, "0.66699#10-0.0i", Greater, Equal);
    test("-2/3", "-90", 360, 10, 5, "-0.0+0.656#5i", Equal, Less);
    test(
        "-2/3",
        "-60",
        360,
        10,
        5,
        "-0.33350#10+0.562#5i",
        Less,
        Less,
    );
    test("7/5", "200/3", 0, 10, 5, "NaN+NaN*i", Equal, Equal);
    test("0", "1", 0, 10, 5, "0.0", Equal, Equal);
    test(
        "7/5",
        "200/3",
        1,
        10,
        5,
        "-0.70020#10-1.19#5i",
        Less,
        Greater,
    );
    test("0", "1", 1, 10, 5, "0.0", Equal, Equal);
    test(
        "7/5",
        "200/3",
        3,
        10,
        5,
        "0.24316#10+1.38#5i",
        Greater,
        Less,
    );
    test("0", "1", 3, 10, 5, "0.0", Equal, Equal);
    test(
        "7/5",
        "200/3",
        18446744073709551615,
        10,
        5,
        "1.4004#10+3.12e-17#5i",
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
        "1.50#5+2.3814e-14#10i",
        Greater,
        Greater,
    );
    test(
        "1/3",
        "-1/3298534883328",
        360,
        5,
        10,
        "0.328#5-1.7642e-15#10i",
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
            ComplexFloat::from_polar_form_pi_rational_prec_round_ref(
                &r, &theta, prec_re, prec_im, rm_re, rm_im,
            ),
            ComplexFloat::from_polar_form_pi_rational_prec_round(
                r, theta, prec_re, prec_im, rm_re, rm_im,
            ),
        ] {
            assert!(z.is_valid());
            assert_eq!(ComparableComplexFloatRef(&z).to_string(), out);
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
        "0.50#1+2.0#1i",
        Less,
        Greater,
    );
    test(
        "7/5",
        "2/7",
        1,
        1,
        Ceiling,
        Floor,
        "1.0#1+1.0#1i",
        Greater,
        Less,
    );
    test("7/5", "2/7", 1, 1, Down, Up, "0.50#1+2.0#1i", Less, Greater);
    test("7/5", "2/7", 1, 1, Up, Down, "1.0#1+1.0#1i", Greater, Less);
    test(
        "7/5",
        "2/7",
        1,
        1,
        Nearest,
        Nearest,
        "1.0#1+1.0#1i",
        Greater,
        Less,
    );
    test(
        "7/5",
        "2/7",
        1,
        100,
        Floor,
        Ceiling,
        "0.50#1+1.0945640754552417321918223373441#100i",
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
        "1.0#1+1.0945640754552417321918223373425#100i",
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
        "0.50#1+1.0945640754552417321918223373441#100i",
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
        "1.0#1+1.0945640754552417321918223373425#100i",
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
        "1.0#1+1.0945640754552417321918223373441#100i",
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
        "0.87288572260222694273500683760577#100+2.0#1i",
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
        "0.87288572260222694273500683760656#100+1.0#1i",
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
        "0.87288572260222694273500683760577#100+2.0#1i",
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
        "0.87288572260222694273500683760656#100+1.0#1i",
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
        "0.87288572260222694273500683760577#100+1.0#1i",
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
        "0.87288570#20+1.0945640754552419#53i",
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
        "0.87288666#20+1.0945640754552417#53i",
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
        "0.87288570#20+1.0945640754552419#53i",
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
        "0.87288666#20+1.0945640754552417#53i",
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
        "0.87288570#20+1.0945640754552417#53i",
        Less,
        Less,
    );
    test(
        "2/3",
        "0",
        10,
        5,
        Nearest,
        Floor,
        "0.66699#10",
        Greater,
        Equal,
    );
    test(
        "2/3",
        "0",
        10,
        5,
        Ceiling,
        Nearest,
        "0.66699#10",
        Greater,
        Equal,
    );
    test(
        "2/3",
        "1/6",
        10,
        5,
        Nearest,
        Floor,
        "0.57715#10+0.328#5i",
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
        "0.57812#10+0.328#5i",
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
        "0.47119#10+0.469#5i",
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
        "0.47168#10+0.469#5i",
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
        "0.33350#10+0.562#5i",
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
        "0.33350#10+0.562#5i",
        Greater,
        Less,
    );
    test("2/3", "1/2", 10, 5, Nearest, Floor, "0.656#5i", Equal, Less);
    test(
        "2/3", "1/2", 10, 5, Ceiling, Nearest, "0.656#5i", Equal, Less,
    );
    test(
        "2/3",
        "2/3",
        10,
        5,
        Nearest,
        Floor,
        "-0.33350#10+0.562#5i",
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
        "-0.33301#10+0.562#5i",
        Greater,
        Less,
    );
    test(
        "2/3",
        "1",
        10,
        5,
        Nearest,
        Floor,
        "-0.66699#10",
        Less,
        Equal,
    );
    test(
        "2/3",
        "1",
        10,
        5,
        Ceiling,
        Nearest,
        "-0.66602#10",
        Greater,
        Equal,
    );
    test(
        "2/3",
        "3/2",
        10,
        5,
        Nearest,
        Floor,
        "-0.688#5i",
        Equal,
        Less,
    );
    test(
        "2/3",
        "3/2",
        10,
        5,
        Ceiling,
        Nearest,
        "-0.656#5i",
        Equal,
        Greater,
    );
    test(
        "2/3",
        "2",
        10,
        5,
        Nearest,
        Floor,
        "0.66699#10",
        Greater,
        Equal,
    );
    test(
        "2/3",
        "2",
        10,
        5,
        Ceiling,
        Nearest,
        "0.66699#10",
        Greater,
        Equal,
    );
    test(
        "2/3",
        "-1/2",
        10,
        5,
        Nearest,
        Floor,
        "-0.688#5i",
        Equal,
        Less,
    );
    test(
        "2/3",
        "-1/2",
        10,
        5,
        Ceiling,
        Nearest,
        "-0.656#5i",
        Equal,
        Greater,
    );
    test(
        "2/3",
        "-1",
        10,
        5,
        Nearest,
        Floor,
        "-0.66699#10-0.0i",
        Less,
        Equal,
    );
    test(
        "2/3",
        "-1",
        10,
        5,
        Ceiling,
        Nearest,
        "-0.66602#10-0.0i",
        Greater,
        Equal,
    );
    test(
        "2/3",
        "1/7",
        10,
        5,
        Nearest,
        Floor,
        "0.60059#10+0.281#5i",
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
        "0.60156#10+0.297#5i",
        Greater,
        Greater,
    );
    test(
        "-2/3",
        "1/2",
        10,
        5,
        Nearest,
        Floor,
        "-0.0-0.688#5i",
        Equal,
        Less,
    );
    test(
        "-2/3",
        "1/2",
        10,
        5,
        Ceiling,
        Nearest,
        "-0.0-0.656#5i",
        Equal,
        Greater,
    );
    test(
        "-2/3",
        "1",
        10,
        5,
        Nearest,
        Floor,
        "0.66699#10-0.0i",
        Greater,
        Equal,
    );
    test(
        "-2/3",
        "1",
        10,
        5,
        Ceiling,
        Nearest,
        "0.66699#10-0.0i",
        Greater,
        Equal,
    );
    test(
        "-2/3",
        "-1/2",
        10,
        5,
        Nearest,
        Floor,
        "-0.0+0.656#5i",
        Equal,
        Less,
    );
    test(
        "-2/3",
        "-1/2",
        10,
        5,
        Ceiling,
        Nearest,
        "-0.0+0.656#5i",
        Equal,
        Less,
    );
    // - the angle is tiny
    test(
        "3/2",
        "1/1099511627776",
        5,
        10,
        Floor,
        Ceiling,
        "1.44#5+4.2917e-12#10i",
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
        "1.50#5+4.2846e-12#10i",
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
        "1.44#5+4.2917e-12#10i",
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
        "1.50#5+4.2846e-12#10i",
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
        "1.50#5+4.2846e-12#10i",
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
        "0.328#5-3.1708e-13#10i",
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
        "0.344#5-3.1752e-13#10i",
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
        "0.328#5-3.1752e-13#10i",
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
        "0.344#5-3.1708e-13#10i",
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
        "0.328#5-3.1752e-13#10i",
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
        "1.0#1+1.7320499#20i",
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
            ComplexFloat::from_polar_form_pi_rational_prec_ref(&r, &theta, prec_re, prec_im),
            ComplexFloat::from_polar_form_pi_rational_prec(r, theta, prec_re, prec_im),
        ] {
            assert!(z.is_valid());
            assert_eq!(ComparableComplexFloatRef(&z).to_string(), out);
            assert_eq!(o_re, o_re_out);
            assert_eq!(o_im, o_im_out);
        }
    };
    test("7/5", "2/7", 1, 1, "1.0#1+1.0#1i", Greater, Less);
    test(
        "7/5",
        "2/7",
        1,
        100,
        "1.0#1+1.0945640754552417321918223373441#100i",
        Greater,
        Greater,
    );
    test(
        "7/5",
        "2/7",
        100,
        1,
        "0.87288572260222694273500683760577#100+1.0#1i",
        Less,
        Less,
    );
    test(
        "7/5",
        "2/7",
        20,
        53,
        "0.87288570#20+1.0945640754552417#53i",
        Less,
        Less,
    );
    test("2/3", "0", 10, 5, "0.66699#10", Greater, Equal);
    test("2/3", "1/6", 10, 5, "0.57715#10+0.328#5i", Less, Less);
    test("2/3", "1/4", 10, 5, "0.47119#10+0.469#5i", Less, Less);
    test("2/3", "1/3", 10, 5, "0.33350#10+0.562#5i", Greater, Less);
    test("2/3", "1/2", 10, 5, "0.656#5i", Equal, Less);
    test("2/3", "2/3", 10, 5, "-0.33350#10+0.562#5i", Less, Less);
    test("2/3", "1", 10, 5, "-0.66699#10", Less, Equal);
    test("2/3", "3/2", 10, 5, "-0.656#5i", Equal, Greater);
    test("2/3", "2", 10, 5, "0.66699#10", Greater, Equal);
    test("2/3", "-1/2", 10, 5, "-0.656#5i", Equal, Greater);
    test("2/3", "-1", 10, 5, "-0.66699#10-0.0i", Less, Equal);
    test("2/3", "1/7", 10, 5, "0.60059#10+0.297#5i", Less, Greater);
    test("-2/3", "1/2", 10, 5, "-0.0-0.656#5i", Equal, Greater);
    test("-2/3", "1", 10, 5, "0.66699#10-0.0i", Greater, Equal);
    test("-2/3", "-1/2", 10, 5, "-0.0+0.656#5i", Equal, Less);
    // - the angle is tiny
    test(
        "3/2",
        "1/1099511627776",
        5,
        10,
        "1.50#5+4.2846e-12#10i",
        Greater,
        Less,
    );
    test(
        "1/3",
        "-1/3298534883328",
        5,
        10,
        "0.328#5-3.1752e-13#10i",
        Less,
        Less,
    );
}

#[test]
#[should_panic]
fn from_polar_form_rational_prec_round_fail_1() {
    ComplexFloat::from_polar_form_rational_prec_round(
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
    ComplexFloat::from_polar_form_rational_prec_round_ref(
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
    ComplexFloat::from_polar_form_rational_prec_round(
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
    ComplexFloat::from_polar_form_rational_prec_round_ref(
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
    ComplexFloat::from_polar_form_rational_prec_round(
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
    ComplexFloat::from_polar_form_rational_prec_round_ref(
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
    ComplexFloat::from_polar_form_rational_prec_round(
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
    ComplexFloat::from_polar_form_rational_prec_round_ref(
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
    ComplexFloat::from_polar_form_rational_prec(
        Rational::from_str("7/5").unwrap(),
        Rational::from_str("2/3").unwrap(),
        0,
        10,
    );
}

#[test]
#[should_panic]
fn from_polar_form_rational_prec_ref_fail_1() {
    ComplexFloat::from_polar_form_rational_prec_ref(
        &Rational::from_str("7/5").unwrap(),
        &Rational::from_str("2/3").unwrap(),
        0,
        10,
    );
}

#[test]
#[should_panic]
fn from_polar_form_rational_prec_fail_2() {
    ComplexFloat::from_polar_form_rational_prec(
        Rational::from_str("7/5").unwrap(),
        Rational::from_str("2/3").unwrap(),
        10,
        0,
    );
}

#[test]
#[should_panic]
fn from_polar_form_rational_prec_ref_fail_2() {
    ComplexFloat::from_polar_form_rational_prec_ref(
        &Rational::from_str("7/5").unwrap(),
        &Rational::from_str("2/3").unwrap(),
        10,
        0,
    );
}

#[test]
#[should_panic]
fn from_polar_form_with_period_rational_prec_round_fail_1() {
    ComplexFloat::from_polar_form_with_period_rational_prec_round(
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
    ComplexFloat::from_polar_form_with_period_rational_prec_round_ref(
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
    ComplexFloat::from_polar_form_with_period_rational_prec_round(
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
    ComplexFloat::from_polar_form_with_period_rational_prec_round_ref(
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
    ComplexFloat::from_polar_form_with_period_rational_prec_round(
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
    ComplexFloat::from_polar_form_with_period_rational_prec_round_ref(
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
    ComplexFloat::from_polar_form_with_period_rational_prec_round(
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
    ComplexFloat::from_polar_form_with_period_rational_prec_round_ref(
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
    ComplexFloat::from_polar_form_with_period_rational_prec(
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
    ComplexFloat::from_polar_form_with_period_rational_prec_ref(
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
    ComplexFloat::from_polar_form_with_period_rational_prec(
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
    ComplexFloat::from_polar_form_with_period_rational_prec_ref(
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
    ComplexFloat::from_polar_form_pi_rational_prec_round(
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
    ComplexFloat::from_polar_form_pi_rational_prec_round_ref(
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
    ComplexFloat::from_polar_form_pi_rational_prec_round(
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
    ComplexFloat::from_polar_form_pi_rational_prec_round_ref(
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
    ComplexFloat::from_polar_form_pi_rational_prec_round(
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
    ComplexFloat::from_polar_form_pi_rational_prec_round_ref(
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
    ComplexFloat::from_polar_form_pi_rational_prec_round(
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
    ComplexFloat::from_polar_form_pi_rational_prec_round_ref(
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
    ComplexFloat::from_polar_form_pi_rational_prec(
        Rational::from_str("7/5").unwrap(),
        Rational::from_str("2/7").unwrap(),
        0,
        10,
    );
}

#[test]
#[should_panic]
fn from_polar_form_pi_rational_prec_ref_fail_1() {
    ComplexFloat::from_polar_form_pi_rational_prec_ref(
        &Rational::from_str("7/5").unwrap(),
        &Rational::from_str("2/7").unwrap(),
        0,
        10,
    );
}

#[test]
#[should_panic]
fn from_polar_form_pi_rational_prec_fail_2() {
    ComplexFloat::from_polar_form_pi_rational_prec(
        Rational::from_str("7/5").unwrap(),
        Rational::from_str("2/7").unwrap(),
        10,
        0,
    );
}

#[test]
#[should_panic]
fn from_polar_form_pi_rational_prec_ref_fail_2() {
    ComplexFloat::from_polar_form_pi_rational_prec_ref(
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
    let (z, o_re, o_im) = ComplexFloat::from_polar_form_rational_prec_round_ref(
        &r, &theta, prec_re, prec_im, rm_re, rm_im,
    );
    assert!(z.is_valid());
    let (z_alt, o_re_alt, o_im_alt) = ComplexFloat::from_polar_form_rational_prec_round(
        r.clone(),
        theta.clone(),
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
    // - agrees with `ComplexBigExponentFloat`, if nothing overflows or underflows
    if z.real.is_finite() && z.real != 0u32 && z.imaginary.is_finite() && z.imaginary != 0u32 {
        let (z_alt, o_re_alt, o_im_alt) =
            ComplexBigExponentFloat::from_polar_form_rational_prec_round_ref(
                &r, &theta, prec_re, prec_im, rm_re, rm_im,
            );
        assert_eq!(
            ComparableComplexBigExponentFloatRef(&z_alt),
            ComparableComplexBigExponentFloatRef(&ComplexBigExponentFloat::from(&z))
        );
        assert_eq!(o_re_alt, o_re);
        assert_eq!(o_im_alt, o_im);
    }
    // - the opposite angle gives the conjugate
    let (z_alt, o_re_alt, o_im_alt) = ComplexFloat::from_polar_form_rational_prec_round(
        r.clone(),
        -&theta,
        prec_re,
        prec_im,
        rm_re,
        -rm_im,
    );
    if theta != 0u32 && r != 0u32 {
        assert_eq!(
            ComparableComplexFloatRef(&z_alt),
            ComparableComplexFloatRef(&(&z).conjugate())
        );
    }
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
        ComplexFloat::from_polar_form_rational_prec_ref(&r, &theta, prec_re, prec_im);
    assert!(z.is_valid());
    let (z_alt, o_re_alt, o_im_alt) =
        ComplexFloat::from_polar_form_rational_prec(r.clone(), theta.clone(), prec_re, prec_im);
    assert_eq!(
        ComparableComplexFloatRef(&z_alt),
        ComparableComplexFloatRef(&z)
    );
    assert_eq!(o_re_alt, o_re);
    assert_eq!(o_im_alt, o_im);
    let (z_alt, o_re_alt, o_im_alt) = ComplexFloat::from_polar_form_rational_prec_round_ref(
        &r, &theta, prec_re, prec_im, Nearest, Nearest,
    );
    assert_eq!(
        ComparableComplexFloatRef(&z_alt),
        ComparableComplexFloatRef(&z)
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
    let (z, o_re, o_im) = ComplexFloat::from_polar_form_with_period_rational_prec_round_ref(
        &r, &theta, u, prec_re, prec_im, rm_re, rm_im,
    );
    assert!(z.is_valid());
    let (z_alt, o_re_alt, o_im_alt) = ComplexFloat::from_polar_form_with_period_rational_prec_round(
        r.clone(),
        theta.clone(),
        u,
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
    // - agrees with `ComplexBigExponentFloat`, if nothing overflows or underflows
    if z.real.is_finite() && z.real != 0u32 && z.imaginary.is_finite() && z.imaginary != 0u32 {
        let (z_alt, o_re_alt, o_im_alt) =
            ComplexBigExponentFloat::from_polar_form_with_period_rational_prec_round_ref(
                &r, &theta, u, prec_re, prec_im, rm_re, rm_im,
            );
        assert_eq!(
            ComparableComplexBigExponentFloatRef(&z_alt),
            ComparableComplexBigExponentFloatRef(&ComplexBigExponentFloat::from(&z))
        );
        assert_eq!(o_re_alt, o_re);
        assert_eq!(o_im_alt, o_im);
    }
    // - the opposite angle gives the conjugate
    let (z_alt, o_re_alt, o_im_alt) = ComplexFloat::from_polar_form_with_period_rational_prec_round(
        r.clone(),
        -&theta,
        u,
        prec_re,
        prec_im,
        rm_re,
        -rm_im,
    );
    if theta != 0u32 && r != 0u32 {
        assert_eq!(
            ComparableComplexFloatRef(&z_alt),
            ComparableComplexFloatRef(&(&z).conjugate())
        );
    }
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
    let (z, o_re, o_im) = ComplexFloat::from_polar_form_with_period_rational_prec_ref(
        &r, &theta, u, prec_re, prec_im,
    );
    assert!(z.is_valid());
    let (z_alt, o_re_alt, o_im_alt) = ComplexFloat::from_polar_form_with_period_rational_prec(
        r.clone(),
        theta.clone(),
        u,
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
        ComplexFloat::from_polar_form_with_period_rational_prec_round_ref(
            &r, &theta, u, prec_re, prec_im, Nearest, Nearest,
        );
    assert_eq!(
        ComparableComplexFloatRef(&z_alt),
        ComparableComplexFloatRef(&z)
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
    let (z, o_re, o_im) = ComplexFloat::from_polar_form_pi_rational_prec_round_ref(
        &r, &theta, prec_re, prec_im, rm_re, rm_im,
    );
    assert!(z.is_valid());
    let (z_alt, o_re_alt, o_im_alt) = ComplexFloat::from_polar_form_pi_rational_prec_round(
        r.clone(),
        theta.clone(),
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
    // - agrees with `ComplexBigExponentFloat`, if nothing overflows or underflows
    if z.real.is_finite() && z.real != 0u32 && z.imaginary.is_finite() && z.imaginary != 0u32 {
        let (z_alt, o_re_alt, o_im_alt) =
            ComplexBigExponentFloat::from_polar_form_pi_rational_prec_round_ref(
                &r, &theta, prec_re, prec_im, rm_re, rm_im,
            );
        assert_eq!(
            ComparableComplexBigExponentFloatRef(&z_alt),
            ComparableComplexBigExponentFloatRef(&ComplexBigExponentFloat::from(&z))
        );
        assert_eq!(o_re_alt, o_re);
        assert_eq!(o_im_alt, o_im);
    }
    // - the opposite angle gives the conjugate
    let (z_alt, o_re_alt, o_im_alt) = ComplexFloat::from_polar_form_pi_rational_prec_round(
        r.clone(),
        -&theta,
        prec_re,
        prec_im,
        rm_re,
        -rm_im,
    );
    if theta != 0u32 && r != 0u32 {
        assert_eq!(
            ComparableComplexFloatRef(&z_alt),
            ComparableComplexFloatRef(&(&z).conjugate())
        );
    }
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
        ComplexFloat::from_polar_form_pi_rational_prec_ref(&r, &theta, prec_re, prec_im);
    assert!(z.is_valid());
    let (z_alt, o_re_alt, o_im_alt) =
        ComplexFloat::from_polar_form_pi_rational_prec(r.clone(), theta.clone(), prec_re, prec_im);
    assert_eq!(
        ComparableComplexFloatRef(&z_alt),
        ComparableComplexFloatRef(&z)
    );
    assert_eq!(o_re_alt, o_re);
    assert_eq!(o_im_alt, o_im);
    let (z_alt, o_re_alt, o_im_alt) = ComplexFloat::from_polar_form_pi_rational_prec_round_ref(
        &r, &theta, prec_re, prec_im, Nearest, Nearest,
    );
    assert_eq!(
        ComparableComplexFloatRef(&z_alt),
        ComparableComplexFloatRef(&z)
    );
    assert_eq!(o_re_alt, o_re);
    assert_eq!(o_im_alt, o_im);
}

#[test]
fn from_polar_form_pi_rational_prec_properties() {
    rational_pair_part_precs_gen().test_properties(from_polar_form_pi_rational_prec_helper);
}
