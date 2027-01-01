// Copyright © 2027 Mikhail Hogrefe
//
// This file is part of Malachite.
//
// Malachite is free software: you can redistribute it and/or modify it under the terms of the GNU
// Lesser General Public License (LGPL) as published by the Free Software Foundation; either version
// 3 of the License, or (at your option) any later version. See <https://www.gnu.org/licenses/>.

use core::str::FromStr;
use malachite_base::num::arithmetic::traits::Conjugate;
use malachite_base::num::conversion::traits::{FromStringBase, ToStringBase};
use malachite_base::oracle_row;
use malachite_base::rounding_modes::RoundingMode::{self, *};
use malachite_float::ComplexBigExponentFloat;
use malachite_float::complex_big_exponent_float::ComparableComplexBigExponentFloatRef;
use malachite_float::test_util::generators::{
    complex_big_exponent_float_asech_part_precs_and_rms_gen,
    complex_big_exponent_float_part_precs_gen,
};
use std::cmp::Ordering::{self, *};

#[test]
fn test_asech_prec_round() {
    let test = |s,
                prec_re: u64,
                prec_im: u64,
                rm_re,
                rm_im,
                out: &str,
                o_re_out: Ordering,
                o_im_out: Ordering| {
        let x = ComplexBigExponentFloat::from_str(s).unwrap();
        let mut z_1 = x.clone();
        let (o_re_1, o_im_1) = z_1.asech_prec_round_assign(prec_re, prec_im, rm_re, rm_im);
        for (z, o_re, o_im) in [
            x.clone().asech_prec_round(prec_re, prec_im, rm_re, rm_im),
            x.asech_prec_round_ref(prec_re, prec_im, rm_re, rm_im),
            (z_1, o_re_1, o_im_1),
        ] {
            assert!(z.is_valid());
            assert_eq!(z.to_string(), out);
            assert_eq!(o_re, o_re_out);
            assert_eq!(o_im, o_im_out);
        }
    };
    test(
        "0.33333333-2.7182818i",
        1,
        1,
        Floor,
        Ceiling,
        "0.25+2.0i",
        Less,
        Greater,
    );
    test(
        "0.33333333-2.7182818i",
        1,
        1,
        Ceiling,
        Floor,
        "0.50+1.0i",
        Greater,
        Less,
    );
    test(
        "0.33333333-2.7182818i",
        1,
        1,
        Down,
        Up,
        "0.25+2.0i",
        Less,
        Greater,
    );
    test(
        "0.33333333-2.7182818i",
        1,
        1,
        Up,
        Down,
        "0.50+1.0i",
        Greater,
        Less,
    );
    test(
        "0.33333333-2.7182818i",
        1,
        1,
        Nearest,
        Nearest,
        "0.25+2.0i",
        Less,
        Greater,
    );
    test(
        "0.33333333-2.7182818i",
        1,
        100,
        Floor,
        Ceiling,
        "0.25+1.529004566005854839239860355951i",
        Less,
        Greater,
    );
    test(
        "0.33333333-2.7182818i",
        1,
        100,
        Ceiling,
        Floor,
        "0.50+1.5290045660058548392398603559496i",
        Greater,
        Less,
    );
    test(
        "0.33333333-2.7182818i",
        1,
        100,
        Down,
        Up,
        "0.25+1.529004566005854839239860355951i",
        Less,
        Greater,
    );
    test(
        "0.33333333-2.7182818i",
        1,
        100,
        Up,
        Down,
        "0.50+1.5290045660058548392398603559496i",
        Greater,
        Less,
    );
    test(
        "0.33333333-2.7182818i",
        1,
        100,
        Nearest,
        Nearest,
        "0.25+1.529004566005854839239860355951i",
        Less,
        Greater,
    );
    test(
        "0.33333333-2.7182818i",
        100,
        1,
        Floor,
        Ceiling,
        "0.35522809214877623394010257366061+2.0i",
        Less,
        Greater,
    );
    test(
        "0.33333333-2.7182818i",
        100,
        1,
        Ceiling,
        Floor,
        "0.355228092148776233940102573661+1.0i",
        Greater,
        Less,
    );
    test(
        "0.33333333-2.7182818i",
        100,
        1,
        Down,
        Up,
        "0.35522809214877623394010257366061+2.0i",
        Less,
        Greater,
    );
    test(
        "0.33333333-2.7182818i",
        100,
        1,
        Up,
        Down,
        "0.355228092148776233940102573661+1.0i",
        Greater,
        Less,
    );
    test(
        "0.33333333-2.7182818i",
        100,
        1,
        Nearest,
        Nearest,
        "0.35522809214877623394010257366061+2.0i",
        Less,
        Greater,
    );
    test(
        "0.33333333-2.7182818i",
        20,
        53,
        Floor,
        Ceiling,
        "0.35522795+1.5290045660058549i",
        Less,
        Greater,
    );
    test(
        "0.33333333-2.7182818i",
        20,
        53,
        Ceiling,
        Floor,
        "0.3552284+1.5290045660058547i",
        Greater,
        Less,
    );
    test(
        "0.33333333-2.7182818i",
        20,
        53,
        Down,
        Up,
        "0.35522795+1.5290045660058549i",
        Less,
        Greater,
    );
    test(
        "0.33333333-2.7182818i",
        20,
        53,
        Up,
        Down,
        "0.3552284+1.5290045660058547i",
        Greater,
        Less,
    );
    test(
        "0.33333333-2.7182818i",
        20,
        53,
        Nearest,
        Nearest,
        "0.35522795+1.5290045660058549i",
        Less,
        Greater,
    );
    test("NaN", 10, 5, Nearest, Floor, "NaN+NaN*i", Equal, Equal);
    test("NaN-0.0i", 10, 5, Nearest, Floor, "NaN+NaN*i", Equal, Equal);
    test(
        "NaN+NaN*i",
        10,
        5,
        Nearest,
        Floor,
        "NaN+NaN*i",
        Equal,
        Equal,
    );
    test(
        "1.0+NaN*i",
        10,
        5,
        Nearest,
        Floor,
        "NaN+NaN*i",
        Equal,
        Equal,
    );
    test("NaN+1.0i", 10, 5, Nearest, Floor, "NaN+NaN*i", Equal, Equal);
    test(
        "1.0+Infinity*i",
        10,
        5,
        Nearest,
        Floor,
        "-1.62i",
        Equal,
        Less,
    );
    test(
        "NaN-Infinity*i",
        10,
        5,
        Nearest,
        Floor,
        "1.56i",
        Equal,
        Less,
    );
    test("Infinity", 10, 5, Nearest, Floor, "-1.62i", Equal, Less);
    test(
        "Infinity-0.0i",
        10,
        5,
        Nearest,
        Floor,
        "-1.62i",
        Equal,
        Less,
    );
    test("Infinity-2.0i", 10, 5, Nearest, Floor, "1.56i", Equal, Less);
    test(
        "Infinity+Infinity*i",
        10,
        5,
        Nearest,
        Floor,
        "-1.62i",
        Equal,
        Less,
    );
    test(
        "Infinity+NaN*i",
        10,
        5,
        Nearest,
        Floor,
        "-1.62i",
        Equal,
        Less,
    );
    test("-Infinity", 10, 5, Nearest, Floor, "-1.62i", Equal, Less);
    test(
        "-Infinity-0.0i",
        10,
        5,
        Nearest,
        Floor,
        "-1.62i",
        Equal,
        Less,
    );
    test(
        "-Infinity+1.0i",
        10,
        5,
        Nearest,
        Floor,
        "-1.62i",
        Equal,
        Less,
    );
    test(
        "-Infinity-Infinity*i",
        10,
        5,
        Nearest,
        Floor,
        "1.56i",
        Equal,
        Less,
    );
    test("0.0", 10, 5, Nearest, Floor, "Infinity", Equal, Equal);
    test("-0.0", 10, 5, Nearest, Floor, "Infinity", Equal, Equal);
    test("-0.0i", 10, 5, Nearest, Floor, "Infinity", Equal, Equal);
    test("-0.0-0.0i", 10, 5, Nearest, Floor, "Infinity", Equal, Equal);
    test("1.0", 10, 5, Nearest, Floor, "0.0", Equal, Equal);
    test("1.0-0.0i", 10, 5, Nearest, Floor, "0.0", Equal, Equal);
    test("-1.0", 10, 5, Nearest, Floor, "-3.25i", Equal, Less);
    test("-1.0-0.0i", 10, 5, Nearest, Floor, "-3.25i", Equal, Less);
    test(
        "1.0i",
        10,
        5,
        Nearest,
        Floor,
        "0.88184-1.62i",
        Greater,
        Less,
    );
    test(
        "-1.0i",
        10,
        5,
        Nearest,
        Floor,
        "0.88184+1.56i",
        Greater,
        Less,
    );
    test(
        "-1.0+1.0i",
        10,
        5,
        Nearest,
        Floor,
        "0.53027-2.12i",
        Less,
        Less,
    );
    test(
        "-1.0-1.0i",
        10,
        5,
        Nearest,
        Floor,
        "0.53027+2.0i",
        Less,
        Less,
    );
    test("-2.0", 10, 5, Nearest, Floor, "-2.12i", Equal, Less);
    test("-2.0-0.0i", 10, 5, Nearest, Floor, "-2.12i", Equal, Less);
    test("-3.0-0.0i", 10, 5, Nearest, Floor, "-1.94i", Equal, Less);
    test(
        "-2.0+1.0i",
        10,
        5,
        Nearest,
        Floor,
        "0.21558-2.0i",
        Less,
        Less,
    );
    test("2.0", 10, 5, Nearest, Floor, "-1.06i", Equal, Less);
    test(
        "0.5-0.5i",
        10,
        5,
        Nearest,
        Floor,
        "1.0605+0.88i",
        Less,
        Less,
    );
    test(
        "1.0e-30-1.0e-30i",
        10,
        5,
        Nearest,
        Floor,
        "69.375+0.781i",
        Less,
        Less,
    );
    test("-0.5", 10, 5, Nearest, Floor, "1.316-3.25i", Less, Less);
    test(
        "3.0+4.0i",
        10,
        5,
        Nearest,
        Floor,
        "0.16040-1.5i",
        Less,
        Less,
    );
    test(
        "0.6+0.8i",
        10,
        5,
        Nearest,
        Floor,
        "0.7832-1.12i",
        Greater,
        Less,
    );
    test(
        "-0.4+0.8i",
        10,
        5,
        Nearest,
        Floor,
        "0.9141-1.94i",
        Less,
        Less,
    );
    test(
        "2.0-2.0i",
        10,
        5,
        Nearest,
        Floor,
        "0.2549+1.31i",
        Less,
        Less,
    );
    test(
        "-1.5-1.5i",
        10,
        5,
        Nearest,
        Floor,
        "0.34424+1.88i",
        Less,
        Less,
    );
    test(
        "2.5i",
        10,
        5,
        Nearest,
        Floor,
        "0.39014-1.62i",
        Greater,
        Less,
    );
    test(
        "-0.0-3.0i",
        10,
        5,
        Nearest,
        Floor,
        "0.32764+1.56i",
        Greater,
        Less,
    );
    test(
        "Infinity+1.0i",
        10,
        5,
        Nearest,
        Floor,
        "-1.62i",
        Equal,
        Less,
    );
    test(
        "-Infinity-1.0i",
        10,
        5,
        Nearest,
        Floor,
        "1.56i",
        Equal,
        Less,
    );
    test(
        "2.0+Infinity*i",
        10,
        5,
        Nearest,
        Floor,
        "-1.62i",
        Equal,
        Less,
    );
    test(
        "-2.0-Infinity*i",
        10,
        5,
        Nearest,
        Floor,
        "1.56i",
        Equal,
        Less,
    );
    test(
        "-Infinity+Infinity*i",
        10,
        5,
        Nearest,
        Floor,
        "-1.62i",
        Equal,
        Less,
    );
    test("8.0i", 10, 5, Nearest, Floor, "0.12463-1.62i", Less, Less);
    test(
        "-0.0+2.0i",
        10,
        5,
        Nearest,
        Floor,
        "0.4814-1.62i",
        Greater,
        Less,
    );
    test("2.0-0.0i", 10, 5, Nearest, Floor, "-1.06i", Equal, Less);
    test("0.5", 10, 5, Nearest, Floor, "1.316", Less, Equal);
    test(
        "-0.5-0.0i",
        10,
        5,
        Nearest,
        Floor,
        "1.316-3.25i",
        Less,
        Less,
    );
    test("0.5i", 10, 5, Nearest, Floor, "1.4434-1.62i", Less, Less);
    test(
        "-0.0-0.5i",
        10,
        5,
        Nearest,
        Floor,
        "1.4434+1.56i",
        Less,
        Less,
    );
    test(
        "1.25+0.75i",
        10,
        5,
        Nearest,
        Floor,
        "0.40869-1.0i",
        Greater,
        Less,
    );
    test(
        "2.0+NaN*i",
        10,
        5,
        Nearest,
        Floor,
        "NaN+NaN*i",
        Equal,
        Equal,
    );
    test("NaN+0.0i", 10, 5, Nearest, Floor, "NaN+NaN*i", Equal, Equal);
    test(
        "-0.0+NaN*i",
        10,
        5,
        Nearest,
        Floor,
        "NaN-1.62i",
        Equal,
        Less,
    );
    test(
        "NaN+Infinity*i",
        10,
        5,
        Nearest,
        Floor,
        "-1.62i",
        Equal,
        Less,
    );
    test(
        "-Infinity+NaN*i",
        10,
        5,
        Nearest,
        Floor,
        "-1.62i",
        Equal,
        Less,
    );
    test(
        "-0.0-1.0i",
        10,
        5,
        Nearest,
        Floor,
        "0.88184+1.56i",
        Greater,
        Less,
    );
    test("1.0", 20, 20, Exact, Exact, "0.0", Equal, Equal);
    test("0.0", 20, 20, Exact, Exact, "Infinity", Equal, Equal);
    test("NaN", 20, 20, Exact, Exact, "NaN+NaN*i", Equal, Equal);
}

#[test]
fn test_asech_prec() {
    let test =
        |s, prec_re: u64, prec_im: u64, out: &str, o_re_out: Ordering, o_im_out: Ordering| {
            let x = ComplexBigExponentFloat::from_str(s).unwrap();
            let mut z_1 = x.clone();
            let (o_re_1, o_im_1) = z_1.asech_prec_assign(prec_re, prec_im);
            for (z, o_re, o_im) in [
                x.clone().asech_prec(prec_re, prec_im),
                x.asech_prec_ref(prec_re, prec_im),
                (z_1, o_re_1, o_im_1),
            ] {
                assert!(z.is_valid());
                assert_eq!(z.to_string(), out);
                assert_eq!(o_re, o_re_out);
                assert_eq!(o_im, o_im_out);
            }
        };
    test("0.33333333-2.7182818i", 1, 1, "0.25+2.0i", Less, Greater);
    test(
        "0.33333333-2.7182818i",
        1,
        100,
        "0.25+1.529004566005854839239860355951i",
        Less,
        Greater,
    );
    test(
        "0.33333333-2.7182818i",
        100,
        1,
        "0.35522809214877623394010257366061+2.0i",
        Less,
        Greater,
    );
    test(
        "0.33333333-2.7182818i",
        20,
        53,
        "0.35522795+1.5290045660058549i",
        Less,
        Greater,
    );
    test("NaN", 10, 5, "NaN+NaN*i", Equal, Equal);
    test("NaN-0.0i", 10, 5, "NaN+NaN*i", Equal, Equal);
    test("NaN+NaN*i", 10, 5, "NaN+NaN*i", Equal, Equal);
    test("1.0+NaN*i", 10, 5, "NaN+NaN*i", Equal, Equal);
    test("NaN+1.0i", 10, 5, "NaN+NaN*i", Equal, Equal);
    test("1.0+Infinity*i", 10, 5, "-1.56i", Equal, Greater);
    test("NaN-Infinity*i", 10, 5, "1.56i", Equal, Less);
    test("Infinity", 10, 5, "-1.56i", Equal, Greater);
    test("Infinity-0.0i", 10, 5, "-1.56i", Equal, Greater);
    test("Infinity-2.0i", 10, 5, "1.56i", Equal, Less);
    test("Infinity+Infinity*i", 10, 5, "-1.56i", Equal, Greater);
    test("Infinity+NaN*i", 10, 5, "-1.56i", Equal, Greater);
    test("-Infinity", 10, 5, "-1.56i", Equal, Greater);
    test("-Infinity-0.0i", 10, 5, "-1.56i", Equal, Greater);
    test("-Infinity+1.0i", 10, 5, "-1.56i", Equal, Greater);
    test("-Infinity-Infinity*i", 10, 5, "1.56i", Equal, Less);
    test("0.0", 10, 5, "Infinity", Equal, Equal);
    test("-0.0", 10, 5, "Infinity", Equal, Equal);
    test("-0.0i", 10, 5, "Infinity", Equal, Equal);
    test("-0.0-0.0i", 10, 5, "Infinity", Equal, Equal);
    test("1.0", 10, 5, "0.0", Equal, Equal);
    test("1.0-0.0i", 10, 5, "0.0", Equal, Equal);
    test("-1.0", 10, 5, "-3.12i", Equal, Greater);
    test("-1.0-0.0i", 10, 5, "-3.12i", Equal, Greater);
    test("1.0i", 10, 5, "0.88184-1.56i", Greater, Greater);
    test("-1.0i", 10, 5, "0.88184+1.56i", Greater, Less);
    test("-1.0+1.0i", 10, 5, "0.53027-2.0i", Less, Greater);
    test("-1.0-1.0i", 10, 5, "0.53027+2.0i", Less, Less);
    test("-2.0", 10, 5, "-2.12i", Equal, Less);
    test("-2.0-0.0i", 10, 5, "-2.12i", Equal, Less);
    test("-3.0-0.0i", 10, 5, "-1.94i", Equal, Less);
    test("-2.0+1.0i", 10, 5, "0.21558-2.0i", Less, Less);
    test("2.0", 10, 5, "-1.06i", Equal, Less);
    test("0.5-0.5i", 10, 5, "1.0605+0.906i", Less, Greater);
    test("1.0e-30-1.0e-30i", 10, 5, "69.375+0.781i", Less, Less);
    test("-0.5", 10, 5, "1.316-3.12i", Less, Greater);
    test("3.0+4.0i", 10, 5, "0.16040-1.44i", Less, Greater);
    test("0.6+0.8i", 10, 5, "0.7832-1.12i", Greater, Less);
    test("-0.4+0.8i", 10, 5, "0.9141-1.94i", Less, Less);
    test("2.0-2.0i", 10, 5, "0.2549+1.31i", Less, Less);
    test("-1.5-1.5i", 10, 5, "0.34424+1.88i", Less, Less);
    test("2.5i", 10, 5, "0.39014-1.56i", Greater, Greater);
    test("-0.0-3.0i", 10, 5, "0.32764+1.56i", Greater, Less);
    test("Infinity+1.0i", 10, 5, "-1.56i", Equal, Greater);
    test("-Infinity-1.0i", 10, 5, "1.56i", Equal, Less);
    test("2.0+Infinity*i", 10, 5, "-1.56i", Equal, Greater);
    test("-2.0-Infinity*i", 10, 5, "1.56i", Equal, Less);
    test("-Infinity+Infinity*i", 10, 5, "-1.56i", Equal, Greater);
    test("8.0i", 10, 5, "0.12463-1.56i", Less, Greater);
    test("-0.0+2.0i", 10, 5, "0.4814-1.56i", Greater, Greater);
    test("2.0-0.0i", 10, 5, "-1.06i", Equal, Less);
    test("0.5", 10, 5, "1.316", Less, Equal);
    test("-0.5-0.0i", 10, 5, "1.316-3.12i", Less, Greater);
    test("0.5i", 10, 5, "1.4434-1.56i", Less, Greater);
    test("-0.0-0.5i", 10, 5, "1.4434+1.56i", Less, Less);
    test("1.25+0.75i", 10, 5, "0.40869-1.0i", Greater, Less);
    test("2.0+NaN*i", 10, 5, "NaN+NaN*i", Equal, Equal);
    test("NaN+0.0i", 10, 5, "NaN+NaN*i", Equal, Equal);
    test("-0.0+NaN*i", 10, 5, "NaN-1.56i", Equal, Greater);
    test("NaN+Infinity*i", 10, 5, "-1.56i", Equal, Greater);
    test("-Infinity+NaN*i", 10, 5, "-1.56i", Equal, Greater);
    test("-0.0-1.0i", 10, 5, "0.88184+1.56i", Greater, Less);
}

#[test]
#[should_panic]
fn asech_prec_round_fail_1() {
    let x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.asech_prec_round(0, 10, Floor, Floor);
}

#[test]
#[should_panic]
fn asech_prec_round_ref_fail_1() {
    let x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.asech_prec_round_ref(0, 10, Floor, Floor);
}

#[test]
#[should_panic]
fn asech_prec_round_assign_fail_1() {
    let mut x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.asech_prec_round_assign(0, 10, Floor, Floor);
}

#[test]
#[should_panic]
fn asech_prec_round_fail_2() {
    let x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.asech_prec_round(10, 0, Floor, Floor);
}

#[test]
#[should_panic]
fn asech_prec_round_ref_fail_2() {
    let x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.asech_prec_round_ref(10, 0, Floor, Floor);
}

#[test]
#[should_panic]
fn asech_prec_round_assign_fail_2() {
    let mut x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.asech_prec_round_assign(10, 0, Floor, Floor);
}

#[test]
#[should_panic]
fn asech_prec_round_fail_3() {
    let x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.asech_prec_round(5, 5, Exact, Floor);
}

#[test]
#[should_panic]
fn asech_prec_round_ref_fail_3() {
    let x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.asech_prec_round_ref(5, 5, Exact, Floor);
}

#[test]
#[should_panic]
fn asech_prec_round_assign_fail_3() {
    let mut x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.asech_prec_round_assign(5, 5, Exact, Floor);
}

#[test]
#[should_panic]
fn asech_prec_round_fail_4() {
    let x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.asech_prec_round(5, 5, Floor, Exact);
}

#[test]
#[should_panic]
fn asech_prec_round_ref_fail_4() {
    let x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.asech_prec_round_ref(5, 5, Floor, Exact);
}

#[test]
#[should_panic]
fn asech_prec_round_assign_fail_4() {
    let mut x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.asech_prec_round_assign(5, 5, Floor, Exact);
}

#[test]
#[should_panic]
fn asech_prec_fail_1() {
    let x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.asech_prec(0, 10);
}

#[test]
#[should_panic]
fn asech_prec_ref_fail_1() {
    let x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.asech_prec_ref(0, 10);
}

#[test]
#[should_panic]
fn asech_prec_assign_fail_1() {
    let mut x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.asech_prec_assign(0, 10);
}

#[test]
#[should_panic]
fn asech_prec_fail_2() {
    let x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.asech_prec(10, 0);
}

#[test]
#[should_panic]
fn asech_prec_ref_fail_2() {
    let x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.asech_prec_ref(10, 0);
}

#[test]
#[should_panic]
fn asech_prec_assign_fail_2() {
    let mut x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.asech_prec_assign(10, 0);
}

#[allow(clippy::needless_pass_by_value)]
fn asech_prec_round_helper(
    (x, prec_re, prec_im, rm_re, rm_im): (
        ComplexBigExponentFloat,
        u64,
        u64,
        RoundingMode,
        RoundingMode,
    ),
) {
    let (z, o_re, o_im) = x.asech_prec_round_ref(prec_re, prec_im, rm_re, rm_im);
    assert!(z.is_valid());
    let mut z_1 = x.clone();
    let (o_re_1, o_im_1) = z_1.asech_prec_round_assign(prec_re, prec_im, rm_re, rm_im);
    for (z_alt, o_re_alt, o_im_alt) in
        [x.clone().asech_prec_round(prec_re, prec_im, rm_re, rm_im), (z_1, o_re_1, o_im_1)]
    {
        assert_eq!(
            ComparableComplexBigExponentFloatRef(&z_alt),
            ComparableComplexBigExponentFloatRef(&z)
        );
        assert_eq!(o_re_alt, o_re);
        assert_eq!(o_im_alt, o_im);
    }
    if x.imaginary != 0u32 && !x.imaginary.is_nan() {
        // - f(conj(x)) = conj(f(x))
        let (z_alt, o_re_alt, o_im_alt) = (&x)
            .conjugate()
            .asech_prec_round(prec_re, prec_im, rm_re, -rm_im);
        assert_eq!(
            ComparableComplexBigExponentFloatRef(&z_alt),
            ComparableComplexBigExponentFloatRef(&(&z).conjugate())
        );
        assert_eq!(o_re_alt, o_re);
        assert_eq!(o_im_alt, o_im.reverse());
    }
    // - f(x) is i or -i times the inverse secant of x
    let (z_alt, o_re_alt, o_im_alt) = if x.imaginary < 0u32 {
        let (y, o_re_alt, o_im_alt) = x.asec_prec_round_ref(prec_im, prec_re, rm_im, -rm_re);
        (
            ComplexBigExponentFloat {
                real: -y.imaginary,
                imaginary: y.real,
            },
            o_im_alt.reverse(),
            o_re_alt,
        )
    } else {
        let (y, o_re_alt, o_im_alt) = x.asec_prec_round_ref(prec_im, prec_re, -rm_im, rm_re);
        (
            ComplexBigExponentFloat {
                real: y.imaginary,
                imaginary: -y.real,
            },
            o_im_alt,
            o_re_alt.reverse(),
        )
    };
    assert_eq!(
        ComparableComplexBigExponentFloatRef(&z_alt),
        ComparableComplexBigExponentFloatRef(&z)
    );
    assert_eq!(o_re_alt, o_re);
    assert_eq!(o_im_alt, o_im);
    // - agrees with the function of a `BigExponentFloat` on the real axis
    if x.imaginary == 0u32 && x.real > 0u32 && x.real <= 1u32 {
        let (y, o) = x.real.asech_prec_round_ref(prec_re, rm_re);
        assert_eq!(z.real, y);
        assert_eq!(o_re, o);
        assert_eq!(z.imaginary, 0u32);
        assert_eq!(o_im, Equal);
    }
}

#[test]
fn asech_prec_round_properties() {
    complex_big_exponent_float_asech_part_precs_and_rms_gen()
        .test_properties(asech_prec_round_helper);
}

#[allow(clippy::needless_pass_by_value)]
fn asech_prec_helper((x, prec_re, prec_im): (ComplexBigExponentFloat, u64, u64)) {
    let (z, o_re, o_im) = x.asech_prec_ref(prec_re, prec_im);
    assert!(z.is_valid());
    let mut z_1 = x.clone();
    let (o_re_1, o_im_1) = z_1.asech_prec_assign(prec_re, prec_im);
    for (z_alt, o_re_alt, o_im_alt) in
        [x.clone().asech_prec(prec_re, prec_im), (z_1, o_re_1, o_im_1)]
    {
        assert_eq!(
            ComparableComplexBigExponentFloatRef(&z_alt),
            ComparableComplexBigExponentFloatRef(&z)
        );
        assert_eq!(o_re_alt, o_re);
        assert_eq!(o_im_alt, o_im);
    }
    let (z_alt, o_re_alt, o_im_alt) = x.asech_prec_round_ref(prec_re, prec_im, Nearest, Nearest);
    assert_eq!(
        ComparableComplexBigExponentFloatRef(&z_alt),
        ComparableComplexBigExponentFloatRef(&z)
    );
    assert_eq!(o_re_alt, o_re);
    assert_eq!(o_im_alt, o_im);
}

#[test]
fn asech_prec_properties() {
    complex_big_exponent_float_part_precs_gen().test_properties(asech_prec_helper);
}

// Inputs whose parts are huge or tiny, or have very different sizes, so that a part of the result
// may be extremely close to a number with few bits.
#[test]
fn asech_extreme() {
    let test = |s, rm_re, rm_im, out: &str, o_re_out: Ordering, o_im_out: Ordering| {
        let x = ComplexBigExponentFloat::from_string_base(16, s).unwrap();
        let (z, o_re, o_im) = x.asech_prec_round(5, 10, rm_re, rm_im);
        oracle_row!(
            "azurite",
            "az_complex_big_exponent_float",
            "({:#x}).asech_prec_round(5, 10, {rm_re}, {rm_im}) = ({z:#x}, {o_re:?}, {o_im:?})",
            ComplexBigExponentFloat::from_string_base(16, s).unwrap()
        );
        assert!(z.is_valid());
        assert_eq!(z.to_string_base(16), out);
        assert_eq!(o_re, o_re_out);
        assert_eq!(o_im, o_im_out);
    };
    test(
        "1.0E-10000000000000000000000",
        Floor,
        Ceiling,
        "5.cE+18",
        Less,
        Equal,
    );
    test(
        "1.0E-10000000000000000000000",
        Ceiling,
        Floor,
        "6.0E+18",
        Greater,
        Equal,
    );
    test(
        "1.0E-10000000000000000000000",
        Down,
        Up,
        "5.cE+18",
        Less,
        Equal,
    );
    test(
        "1.0E-10000000000000000000000",
        Up,
        Down,
        "6.0E+18",
        Greater,
        Equal,
    );
    test(
        "1.0E-10000000000000000000000",
        Nearest,
        Nearest,
        "5.cE+18",
        Less,
        Equal,
    );
    test(
        "1.0E-10000000000000000000000i",
        Floor,
        Ceiling,
        "5.cE+18-1.92i",
        Less,
        Greater,
    );
    test(
        "1.0E-10000000000000000000000i",
        Ceiling,
        Floor,
        "6.0E+18-1.928i",
        Greater,
        Less,
    );
    test(
        "1.0E-10000000000000000000000i",
        Down,
        Up,
        "5.cE+18-1.928i",
        Less,
        Less,
    );
    test(
        "1.0E-10000000000000000000000i",
        Up,
        Down,
        "6.0E+18-1.92i",
        Greater,
        Greater,
    );
    test(
        "1.0E-10000000000000000000000i",
        Nearest,
        Nearest,
        "5.cE+18-1.92i",
        Less,
        Greater,
    );
    test(
        "1.0E-10000000000000000000000+1.0E-10000000000000000000000i",
        Floor,
        Ceiling,
        "5.cE+18-0.c9i",
        Less,
        Greater,
    );
    test(
        "1.0E-10000000000000000000000+1.0E-10000000000000000000000i",
        Ceiling,
        Floor,
        "6.0E+18-0.c94i",
        Greater,
        Less,
    );
    test(
        "1.0E-10000000000000000000000+1.0E-10000000000000000000000i",
        Down,
        Up,
        "5.cE+18-0.c94i",
        Less,
        Less,
    );
    test(
        "1.0E-10000000000000000000000+1.0E-10000000000000000000000i",
        Up,
        Down,
        "6.0E+18-0.c9i",
        Greater,
        Greater,
    );
    test(
        "1.0E-10000000000000000000000+1.0E-10000000000000000000000i",
        Nearest,
        Nearest,
        "5.cE+18-0.c9i",
        Less,
        Greater,
    );
    test(
        "1.0E-10000000000000000000000+1.0E-20000000000000000000000i",
        Floor,
        Ceiling,
        "5.cE+18-1.0E-10000000000000000000000i",
        Less,
        Greater,
    );
    test(
        "1.0E-10000000000000000000000+1.0E-20000000000000000000000i",
        Ceiling,
        Floor,
        "6.0E+18-1.008E-10000000000000000000000i",
        Greater,
        Less,
    );
    test(
        "1.0E-10000000000000000000000+1.0E-20000000000000000000000i",
        Down,
        Up,
        "5.cE+18-1.008E-10000000000000000000000i",
        Less,
        Less,
    );
    test(
        "1.0E-10000000000000000000000+1.0E-20000000000000000000000i",
        Up,
        Down,
        "6.0E+18-1.0E-10000000000000000000000i",
        Greater,
        Greater,
    );
    test(
        "1.0E-10000000000000000000000+1.0E-20000000000000000000000i",
        Nearest,
        Nearest,
        "5.cE+18-1.0E-10000000000000000000000i",
        Less,
        Greater,
    );
    test(
        "1.0E-20000000000000000000000+1.0E-10000000000000000000000i",
        Floor,
        Ceiling,
        "5.cE+18-1.92i",
        Less,
        Greater,
    );
    test(
        "1.0E-20000000000000000000000+1.0E-10000000000000000000000i",
        Ceiling,
        Floor,
        "6.0E+18-1.928i",
        Greater,
        Less,
    );
    test(
        "1.0E-20000000000000000000000+1.0E-10000000000000000000000i",
        Down,
        Up,
        "5.cE+18-1.928i",
        Less,
        Less,
    );
    test(
        "1.0E-20000000000000000000000+1.0E-10000000000000000000000i",
        Up,
        Down,
        "6.0E+18-1.92i",
        Greater,
        Greater,
    );
    test(
        "1.0E-20000000000000000000000+1.0E-10000000000000000000000i",
        Nearest,
        Nearest,
        "5.cE+18-1.92i",
        Less,
        Greater,
    );
    test(
        "3.0E-10000000000000000000000-5.0E-10000000000000000000000i",
        Floor,
        Ceiling,
        "5.cE+18+1.08i",
        Less,
        Greater,
    );
    test(
        "3.0E-10000000000000000000000-5.0E-10000000000000000000000i",
        Ceiling,
        Floor,
        "6.0E+18+1.078i",
        Greater,
        Less,
    );
    test(
        "3.0E-10000000000000000000000-5.0E-10000000000000000000000i",
        Down,
        Up,
        "5.cE+18+1.08i",
        Less,
        Greater,
    );
    test(
        "3.0E-10000000000000000000000-5.0E-10000000000000000000000i",
        Up,
        Down,
        "6.0E+18+1.078i",
        Greater,
        Less,
    );
    test(
        "3.0E-10000000000000000000000-5.0E-10000000000000000000000i",
        Nearest,
        Nearest,
        "5.cE+18+1.08i",
        Less,
        Greater,
    );
    test(
        "1.0+1.0E-10000000000000000000000i",
        Floor,
        Ceiling,
        "f.8E-5000000000000000000001-1.0E-5000000000000000000000i",
        Less,
        Greater,
    );
    test(
        "1.0+1.0E-10000000000000000000000i",
        Ceiling,
        Floor,
        "1.0E-5000000000000000000000-1.008E-5000000000000000000000i",
        Greater,
        Less,
    );
    test(
        "1.0+1.0E-10000000000000000000000i",
        Down,
        Up,
        "f.8E-5000000000000000000001-1.008E-5000000000000000000000i",
        Less,
        Less,
    );
    test(
        "1.0+1.0E-10000000000000000000000i",
        Up,
        Down,
        "1.0E-5000000000000000000000-1.0E-5000000000000000000000i",
        Greater,
        Greater,
    );
    test(
        "1.0+1.0E-10000000000000000000000i",
        Nearest,
        Nearest,
        "1.0E-5000000000000000000000-1.0E-5000000000000000000000i",
        Greater,
        Greater,
    );
    test(
        "-1.0+1.0E-10000000000000000000000i",
        Floor,
        Ceiling,
        "f.8E-5000000000000000000001-3.24i",
        Less,
        Greater,
    );
    test(
        "-1.0+1.0E-10000000000000000000000i",
        Ceiling,
        Floor,
        "1.0E-5000000000000000000000-3.25i",
        Greater,
        Less,
    );
    test(
        "-1.0+1.0E-10000000000000000000000i",
        Down,
        Up,
        "f.8E-5000000000000000000001-3.25i",
        Less,
        Less,
    );
    test(
        "-1.0+1.0E-10000000000000000000000i",
        Up,
        Down,
        "1.0E-5000000000000000000000-3.24i",
        Greater,
        Greater,
    );
    test(
        "-1.0+1.0E-10000000000000000000000i",
        Nearest,
        Nearest,
        "1.0E-5000000000000000000000-3.24i",
        Greater,
        Greater,
    );
    test(
        "1.0+1.0E-20000000000000000000000i",
        Floor,
        Ceiling,
        "f.8E-10000000000000000000001-1.0E-10000000000000000000000i",
        Less,
        Greater,
    );
    test(
        "1.0+1.0E-20000000000000000000000i",
        Ceiling,
        Floor,
        "1.0E-10000000000000000000000-1.008E-10000000000000000000000i",
        Greater,
        Less,
    );
    test(
        "1.0+1.0E-20000000000000000000000i",
        Down,
        Up,
        "f.8E-10000000000000000000001-1.008E-10000000000000000000000i",
        Less,
        Less,
    );
    test(
        "1.0+1.0E-20000000000000000000000i",
        Up,
        Down,
        "1.0E-10000000000000000000000-1.0E-10000000000000000000000i",
        Greater,
        Greater,
    );
    test(
        "1.0+1.0E-20000000000000000000000i",
        Nearest,
        Nearest,
        "1.0E-10000000000000000000000-1.0E-10000000000000000000000i",
        Greater,
        Greater,
    );
    test(
        "1.0E-10000000000000000000000+1.0i",
        Floor,
        Ceiling,
        "0.e-1.92i",
        Less,
        Greater,
    );
    test(
        "1.0E-10000000000000000000000+1.0i",
        Ceiling,
        Floor,
        "0.e8-1.928i",
        Greater,
        Less,
    );
    test(
        "1.0E-10000000000000000000000+1.0i",
        Down,
        Up,
        "0.e-1.928i",
        Less,
        Less,
    );
    test(
        "1.0E-10000000000000000000000+1.0i",
        Up,
        Down,
        "0.e8-1.92i",
        Greater,
        Greater,
    );
    test(
        "1.0E-10000000000000000000000+1.0i",
        Nearest,
        Nearest,
        "0.e-1.92i",
        Less,
        Greater,
    );
    test(
        "-1.0E-10000000000000000000000-1.0i",
        Floor,
        Ceiling,
        "0.e+1.928i",
        Less,
        Greater,
    );
    test(
        "-1.0E-10000000000000000000000-1.0i",
        Ceiling,
        Floor,
        "0.e8+1.92i",
        Greater,
        Less,
    );
    test(
        "-1.0E-10000000000000000000000-1.0i",
        Down,
        Up,
        "0.e+1.928i",
        Less,
        Greater,
    );
    test(
        "-1.0E-10000000000000000000000-1.0i",
        Up,
        Down,
        "0.e8+1.92i",
        Greater,
        Less,
    );
    test(
        "-1.0E-10000000000000000000000-1.0i",
        Nearest,
        Nearest,
        "0.e+1.92i",
        Less,
        Less,
    );
    test(
        "1.0E-20000000000000000000000+1.0i",
        Floor,
        Ceiling,
        "0.e-1.92i",
        Less,
        Greater,
    );
    test(
        "1.0E-20000000000000000000000+1.0i",
        Ceiling,
        Floor,
        "0.e8-1.928i",
        Greater,
        Less,
    );
    test(
        "1.0E-20000000000000000000000+1.0i",
        Down,
        Up,
        "0.e-1.928i",
        Less,
        Less,
    );
    test(
        "1.0E-20000000000000000000000+1.0i",
        Up,
        Down,
        "0.e8-1.92i",
        Greater,
        Greater,
    );
    test(
        "1.0E-20000000000000000000000+1.0i",
        Nearest,
        Nearest,
        "0.e-1.92i",
        Less,
        Greater,
    );
    test(
        "1.4+3.0E-10000000000000000000000i",
        Floor,
        Ceiling,
        "3.2E-10000000000000000000000-0.a48i",
        Less,
        Greater,
    );
    test(
        "1.4+3.0E-10000000000000000000000i",
        Ceiling,
        Floor,
        "3.4E-10000000000000000000000-0.a4ci",
        Greater,
        Less,
    );
    test(
        "1.4+3.0E-10000000000000000000000i",
        Down,
        Up,
        "3.2E-10000000000000000000000-0.a4ci",
        Less,
        Less,
    );
    test(
        "1.4+3.0E-10000000000000000000000i",
        Up,
        Down,
        "3.4E-10000000000000000000000-0.a48i",
        Greater,
        Greater,
    );
    test(
        "1.4+3.0E-10000000000000000000000i",
        Nearest,
        Nearest,
        "3.4E-10000000000000000000000-0.a4ci",
        Greater,
        Less,
    );
    test(
        "-1.4+3.0E-10000000000000000000000i",
        Floor,
        Ceiling,
        "3.2E-10000000000000000000000-2.7fi",
        Less,
        Greater,
    );
    test(
        "-1.4+3.0E-10000000000000000000000i",
        Ceiling,
        Floor,
        "3.4E-10000000000000000000000-2.8i",
        Greater,
        Less,
    );
    test(
        "-1.4+3.0E-10000000000000000000000i",
        Down,
        Up,
        "3.2E-10000000000000000000000-2.8i",
        Less,
        Less,
    );
    test(
        "-1.4+3.0E-10000000000000000000000i",
        Up,
        Down,
        "3.4E-10000000000000000000000-2.7fi",
        Greater,
        Greater,
    );
    test(
        "-1.4+3.0E-10000000000000000000000i",
        Nearest,
        Nearest,
        "3.4E-10000000000000000000000-2.8i",
        Greater,
        Less,
    );
    test(
        "2.0+1.0E-10000000000000000000000i",
        Floor,
        Ceiling,
        "4.8E-10000000000000000000001-1.0ci",
        Less,
        Greater,
    );
    test(
        "2.0+1.0E-10000000000000000000000i",
        Ceiling,
        Floor,
        "4.cE-10000000000000000000001-1.0c8i",
        Greater,
        Less,
    );
    test(
        "2.0+1.0E-10000000000000000000000i",
        Down,
        Up,
        "4.8E-10000000000000000000001-1.0c8i",
        Less,
        Less,
    );
    test(
        "2.0+1.0E-10000000000000000000000i",
        Up,
        Down,
        "4.cE-10000000000000000000001-1.0ci",
        Greater,
        Greater,
    );
    test(
        "2.0+1.0E-10000000000000000000000i",
        Nearest,
        Nearest,
        "4.8E-10000000000000000000001-1.0ci",
        Less,
        Greater,
    );
    test(
        "1.0E-10000000000000000000000+2.0i",
        Floor,
        Ceiling,
        "0.78-1.92i",
        Less,
        Greater,
    );
    test(
        "1.0E-10000000000000000000000+2.0i",
        Ceiling,
        Floor,
        "0.7c-1.928i",
        Greater,
        Less,
    );
    test(
        "1.0E-10000000000000000000000+2.0i",
        Down,
        Up,
        "0.78-1.928i",
        Less,
        Less,
    );
    test(
        "1.0E-10000000000000000000000+2.0i",
        Up,
        Down,
        "0.7c-1.92i",
        Greater,
        Greater,
    );
    test(
        "1.0E-10000000000000000000000+2.0i",
        Nearest,
        Nearest,
        "0.7c-1.92i",
        Greater,
        Greater,
    );
    test(
        "0.8+1.0E-10000000000000000000000i",
        Floor,
        Ceiling,
        "1.5-2.4fE-10000000000000000000000i",
        Less,
        Greater,
    );
    test(
        "0.8+1.0E-10000000000000000000000i",
        Ceiling,
        Floor,
        "1.6-2.5E-10000000000000000000000i",
        Greater,
        Less,
    );
    test(
        "0.8+1.0E-10000000000000000000000i",
        Down,
        Up,
        "1.5-2.5E-10000000000000000000000i",
        Less,
        Less,
    );
    test(
        "0.8+1.0E-10000000000000000000000i",
        Up,
        Down,
        "1.6-2.4fE-10000000000000000000000i",
        Greater,
        Greater,
    );
    test(
        "0.8+1.0E-10000000000000000000000i",
        Nearest,
        Nearest,
        "1.5-2.4fE-10000000000000000000000i",
        Less,
        Greater,
    );
    test(
        "1.0E-10000000000000000000000+0.8i",
        Floor,
        Ceiling,
        "1.7-1.92i",
        Less,
        Greater,
    );
    test(
        "1.0E-10000000000000000000000+0.8i",
        Ceiling,
        Floor,
        "1.8-1.928i",
        Greater,
        Less,
    );
    test(
        "1.0E-10000000000000000000000+0.8i",
        Down,
        Up,
        "1.7-1.928i",
        Less,
        Less,
    );
    test(
        "1.0E-10000000000000000000000+0.8i",
        Up,
        Down,
        "1.8-1.92i",
        Greater,
        Greater,
    );
    test(
        "1.0E-10000000000000000000000+0.8i",
        Nearest,
        Nearest,
        "1.7-1.92i",
        Less,
        Greater,
    );
    test(
        "1.0E+10000000000000000000000",
        Floor,
        Ceiling,
        "-1.92i",
        Equal,
        Greater,
    );
    test(
        "1.0E+10000000000000000000000",
        Ceiling,
        Floor,
        "-1.928i",
        Equal,
        Less,
    );
    test(
        "1.0E+10000000000000000000000",
        Down,
        Up,
        "-1.928i",
        Equal,
        Less,
    );
    test(
        "1.0E+10000000000000000000000",
        Up,
        Down,
        "-1.92i",
        Equal,
        Greater,
    );
    test(
        "1.0E+10000000000000000000000",
        Nearest,
        Nearest,
        "-1.92i",
        Equal,
        Greater,
    );
    test(
        "-1.0E+10000000000000000000000i",
        Floor,
        Ceiling,
        "f.8E-10000000000000000000001+1.928i",
        Less,
        Greater,
    );
    test(
        "-1.0E+10000000000000000000000i",
        Ceiling,
        Floor,
        "1.0E-10000000000000000000000+1.92i",
        Greater,
        Less,
    );
    test(
        "-1.0E+10000000000000000000000i",
        Down,
        Up,
        "f.8E-10000000000000000000001+1.928i",
        Less,
        Greater,
    );
    test(
        "-1.0E+10000000000000000000000i",
        Up,
        Down,
        "1.0E-10000000000000000000000+1.92i",
        Greater,
        Less,
    );
    test(
        "-1.0E+10000000000000000000000i",
        Nearest,
        Nearest,
        "1.0E-10000000000000000000000+1.92i",
        Greater,
        Less,
    );
    test(
        "1.0E+10000000000000000000000+1.0i",
        Floor,
        Ceiling,
        "f.8E-20000000000000000000001-1.92i",
        Less,
        Greater,
    );
    test(
        "1.0E+10000000000000000000000+1.0i",
        Ceiling,
        Floor,
        "1.0E-20000000000000000000000-1.928i",
        Greater,
        Less,
    );
    test(
        "1.0E+10000000000000000000000+1.0i",
        Down,
        Up,
        "f.8E-20000000000000000000001-1.928i",
        Less,
        Less,
    );
    test(
        "1.0E+10000000000000000000000+1.0i",
        Up,
        Down,
        "1.0E-20000000000000000000000-1.92i",
        Greater,
        Greater,
    );
    test(
        "1.0E+10000000000000000000000+1.0i",
        Nearest,
        Nearest,
        "1.0E-20000000000000000000000-1.92i",
        Greater,
        Greater,
    );
    test(
        "1.0-1.0E+10000000000000000000000i",
        Floor,
        Ceiling,
        "f.8E-10000000000000000000001+1.928i",
        Less,
        Greater,
    );
    test(
        "1.0-1.0E+10000000000000000000000i",
        Ceiling,
        Floor,
        "1.0E-10000000000000000000000+1.92i",
        Greater,
        Less,
    );
    test(
        "1.0-1.0E+10000000000000000000000i",
        Down,
        Up,
        "f.8E-10000000000000000000001+1.928i",
        Less,
        Greater,
    );
    test(
        "1.0-1.0E+10000000000000000000000i",
        Up,
        Down,
        "1.0E-10000000000000000000000+1.92i",
        Greater,
        Less,
    );
    test(
        "1.0-1.0E+10000000000000000000000i",
        Nearest,
        Nearest,
        "1.0E-10000000000000000000000+1.92i",
        Greater,
        Less,
    );
    test(
        "1.0E+10000000000000000000000+1.0E+10000000000000000000000i",
        Floor,
        Ceiling,
        "8.0E-10000000000000000000001-1.92i",
        Less,
        Greater,
    );
    test(
        "1.0E+10000000000000000000000+1.0E+10000000000000000000000i",
        Ceiling,
        Floor,
        "8.8E-10000000000000000000001-1.928i",
        Greater,
        Less,
    );
    test(
        "1.0E+10000000000000000000000+1.0E+10000000000000000000000i",
        Down,
        Up,
        "8.0E-10000000000000000000001-1.928i",
        Less,
        Less,
    );
    test(
        "1.0E+10000000000000000000000+1.0E+10000000000000000000000i",
        Up,
        Down,
        "8.8E-10000000000000000000001-1.92i",
        Greater,
        Greater,
    );
    test(
        "1.0E+10000000000000000000000+1.0E+10000000000000000000000i",
        Nearest,
        Nearest,
        "8.0E-10000000000000000000001-1.92i",
        Less,
        Greater,
    );
    test(
        "1.0E+10000000000000000000000+1.0E-10000000000000000000000i",
        Floor,
        Ceiling,
        "1.0E-30000000000000000000000-1.92i",
        Less,
        Greater,
    );
    test(
        "1.0E+10000000000000000000000+1.0E-10000000000000000000000i",
        Ceiling,
        Floor,
        "1.1E-30000000000000000000000-1.928i",
        Greater,
        Less,
    );
    test(
        "1.0E+10000000000000000000000+1.0E-10000000000000000000000i",
        Down,
        Up,
        "1.0E-30000000000000000000000-1.928i",
        Less,
        Less,
    );
    test(
        "1.0E+10000000000000000000000+1.0E-10000000000000000000000i",
        Up,
        Down,
        "1.1E-30000000000000000000000-1.92i",
        Greater,
        Greater,
    );
    test(
        "1.0E+10000000000000000000000+1.0E-10000000000000000000000i",
        Nearest,
        Nearest,
        "1.0E-30000000000000000000000-1.92i",
        Less,
        Greater,
    );
    test(
        "1.0E-10000000000000000000000+1.0E+10000000000000000000000i",
        Floor,
        Ceiling,
        "f.8E-10000000000000000000001-1.92i",
        Less,
        Greater,
    );
    test(
        "1.0E-10000000000000000000000+1.0E+10000000000000000000000i",
        Ceiling,
        Floor,
        "1.0E-10000000000000000000000-1.928i",
        Greater,
        Less,
    );
    test(
        "1.0E-10000000000000000000000+1.0E+10000000000000000000000i",
        Down,
        Up,
        "f.8E-10000000000000000000001-1.928i",
        Less,
        Less,
    );
    test(
        "1.0E-10000000000000000000000+1.0E+10000000000000000000000i",
        Up,
        Down,
        "1.0E-10000000000000000000000-1.92i",
        Greater,
        Greater,
    );
    test(
        "1.0E-10000000000000000000000+1.0E+10000000000000000000000i",
        Nearest,
        Nearest,
        "1.0E-10000000000000000000000-1.92i",
        Greater,
        Greater,
    );
    test(
        "3.0E+10000000000000000000000-5.0E+10000000000000000000000i",
        Floor,
        Ceiling,
        "2.4E-10000000000000000000001+1.928i",
        Less,
        Greater,
    );
    test(
        "3.0E+10000000000000000000000-5.0E+10000000000000000000000i",
        Ceiling,
        Floor,
        "2.6E-10000000000000000000001+1.92i",
        Greater,
        Less,
    );
    test(
        "3.0E+10000000000000000000000-5.0E+10000000000000000000000i",
        Down,
        Up,
        "2.4E-10000000000000000000001+1.928i",
        Less,
        Greater,
    );
    test(
        "3.0E+10000000000000000000000-5.0E+10000000000000000000000i",
        Up,
        Down,
        "2.6E-10000000000000000000001+1.92i",
        Greater,
        Less,
    );
    test(
        "3.0E+10000000000000000000000-5.0E+10000000000000000000000i",
        Nearest,
        Nearest,
        "2.6E-10000000000000000000001+1.92i",
        Greater,
        Less,
    );
    test("1.4+0.ci", Floor, Ceiling, "0.68-0.ff4i", Less, Greater);
    test("1.4+0.ci", Ceiling, Floor, "0.6c-0.ff8i", Greater, Less);
    test("1.4+0.ci", Down, Up, "0.68-0.ff8i", Less, Less);
    test("1.4+0.ci", Up, Down, "0.6c-0.ff4i", Greater, Greater);
    test("1.4+0.ci", Nearest, Nearest, "0.68-0.ff8i", Less, Less);
    test("-2.2+1.ei", Floor, Ceiling, "0.3c-1.d48i", Less, Greater);
    test("-2.2+1.ei", Ceiling, Floor, "0.3e-1.d5i", Greater, Less);
    test("-2.2+1.ei", Down, Up, "0.3c-1.d5i", Less, Less);
    test("-2.2+1.ei", Up, Down, "0.3e-1.d48i", Greater, Greater);
    test(
        "-2.2+1.ei",
        Nearest,
        Nearest,
        "0.3e-1.d48i",
        Greater,
        Greater,
    );
    test(
        "0.ffffffffffffffffffffffff+0.000000000001i",
        Floor,
        Ceiling,
        "1.0E-6-f.fcE-7i",
        Less,
        Greater,
    );
    test(
        "0.ffffffffffffffffffffffff+0.000000000001i",
        Ceiling,
        Floor,
        "1.1E-6-1.0E-6i",
        Greater,
        Less,
    );
    test(
        "0.ffffffffffffffffffffffff+0.000000000001i",
        Down,
        Up,
        "1.0E-6-1.0E-6i",
        Less,
        Less,
    );
    test(
        "0.ffffffffffffffffffffffff+0.000000000001i",
        Up,
        Down,
        "1.1E-6-f.fcE-7i",
        Greater,
        Greater,
    );
    test(
        "0.ffffffffffffffffffffffff+0.000000000001i",
        Nearest,
        Nearest,
        "1.0E-6-1.0E-6i",
        Less,
        Less,
    );
    test(
        "0.b504f333f9de6484+0.b504f333f9de6484i",
        Floor,
        Ceiling,
        "0.c-0.ff8i",
        Less,
        Greater,
    );
    test(
        "0.b504f333f9de6484+0.b504f333f9de6484i",
        Ceiling,
        Floor,
        "0.c8-0.ffci",
        Greater,
        Less,
    );
    test(
        "0.b504f333f9de6484+0.b504f333f9de6484i",
        Down,
        Up,
        "0.c-0.ffci",
        Less,
        Less,
    );
    test(
        "0.b504f333f9de6484+0.b504f333f9de6484i",
        Up,
        Down,
        "0.c8-0.ff8i",
        Greater,
        Greater,
    );
    test(
        "0.b504f333f9de6484+0.b504f333f9de6484i",
        Nearest,
        Nearest,
        "0.c-0.ffci",
        Less,
        Less,
    );
}
