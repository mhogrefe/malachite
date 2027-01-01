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
use malachite_float::complex_big_exponent_float::ComparableComplexBigExponentFloatRef;
use malachite_float::test_util::generators::{
    gaussian_rational_pow_integer_part_precs_gen, gaussian_rational_tree_t_part_precs_and_rms_gen,
};
use malachite_float::{BigExponentFloat, ComplexBigExponentFloat};
use malachite_nz::integer::Integer;
use malachite_q::gaussian_rational::GaussianRational;
use std::cmp::Ordering::{self, *};

#[test]
fn test_tree_t_gaussian_rational_prec_round() {
    let test = |s,
                k: i64,
                prec_re: u64,
                prec_im: u64,
                rm_re,
                rm_im,
                out: &str,
                o_re_out: Ordering,
                o_im_out: Ordering| {
        let k = &Integer::from(k);
        let x = GaussianRational::from_str(s).unwrap();
        for (z, o_re, o_im) in [
            ComplexBigExponentFloat::tree_t_gaussian_rational_prec_round(
                x.clone(),
                k,
                prec_re,
                prec_im,
                rm_re,
                rm_im,
            ),
            ComplexBigExponentFloat::tree_t_gaussian_rational_prec_round_ref(
                &x, k, prec_re, prec_im, rm_re, rm_im,
            ),
        ] {
            assert!(z.is_valid());
            assert_eq!(z.to_string(), out);
            assert_eq!(o_re, o_re_out);
            assert_eq!(o_im, o_im_out);
        }
    };
    test(
        "1/3-19i/7",
        1,
        1,
        1,
        Floor,
        Ceiling,
        "0.50-4.0i",
        Less,
        Greater,
    );
    test(
        "1/3-19i/7",
        1,
        1,
        1,
        Ceiling,
        Floor,
        "1.0-8.0i",
        Greater,
        Less,
    );
    test("1/3-19i/7", 1, 1, 1, Down, Up, "0.50-8.0i", Less, Less);
    test("1/3-19i/7", 1, 1, 1, Up, Down, "1.0-4.0i", Greater, Greater);
    test(
        "1/3-19i/7",
        1,
        1,
        1,
        Nearest,
        Nearest,
        "1.0-8.0i",
        Greater,
        Less,
    );
    test(
        "1/3-19i/7",
        1,
        1,
        100,
        Floor,
        Ceiling,
        "0.50-6.2724071180529260745086526666303i",
        Less,
        Greater,
    );
    test(
        "1/3-19i/7",
        1,
        1,
        100,
        Ceiling,
        Floor,
        "1.0-6.27240711805292607450865266664i",
        Greater,
        Less,
    );
    test(
        "1/3-19i/7",
        1,
        1,
        100,
        Down,
        Up,
        "0.50-6.27240711805292607450865266664i",
        Less,
        Less,
    );
    test(
        "1/3-19i/7",
        1,
        1,
        100,
        Up,
        Down,
        "1.0-6.2724071180529260745086526666303i",
        Greater,
        Greater,
    );
    test(
        "1/3-19i/7",
        1,
        1,
        100,
        Nearest,
        Nearest,
        "1.0-6.27240711805292607450865266664i",
        Greater,
        Less,
    );
    test(
        "1/3-19i/7",
        1,
        100,
        1,
        Floor,
        Ceiling,
        "0.839014012407739257776031064575-4.0i",
        Less,
        Greater,
    );
    test(
        "1/3-19i/7",
        1,
        100,
        1,
        Ceiling,
        Floor,
        "0.83901401240773925777603106457591-8.0i",
        Greater,
        Less,
    );
    test(
        "1/3-19i/7",
        1,
        100,
        1,
        Down,
        Up,
        "0.839014012407739257776031064575-8.0i",
        Less,
        Less,
    );
    test(
        "1/3-19i/7",
        1,
        100,
        1,
        Up,
        Down,
        "0.83901401240773925777603106457591-4.0i",
        Greater,
        Greater,
    );
    test(
        "1/3-19i/7",
        1,
        100,
        1,
        Nearest,
        Nearest,
        "0.839014012407739257776031064575-8.0i",
        Less,
        Less,
    );
    test(
        "1/3-19i/7",
        1,
        20,
        53,
        Floor,
        Ceiling,
        "0.83901310-6.2724071180529259i",
        Less,
        Greater,
    );
    test(
        "1/3-19i/7",
        1,
        20,
        53,
        Ceiling,
        Floor,
        "0.8390141-6.2724071180529268i",
        Greater,
        Less,
    );
    test(
        "1/3-19i/7",
        1,
        20,
        53,
        Down,
        Up,
        "0.83901310-6.2724071180529268i",
        Less,
        Less,
    );
    test(
        "1/3-19i/7",
        1,
        20,
        53,
        Up,
        Down,
        "0.8390141-6.2724071180529259i",
        Greater,
        Greater,
    );
    test(
        "1/3-19i/7",
        1,
        20,
        53,
        Nearest,
        Nearest,
        "0.8390141-6.2724071180529259i",
        Greater,
        Greater,
    );
    test("0", 0, 10, 5, Nearest, Floor, "0.0", Equal, Equal);
    test("0", 1, 10, 5, Nearest, Floor, "Infinity-3.25i", Equal, Less);
    test(
        "0",
        -1,
        10,
        5,
        Nearest,
        Floor,
        "Infinity+3.12i",
        Equal,
        Less,
    );
    test("0", 2, 10, 5, Nearest, Floor, "Infinity-9.50i", Equal, Less);
    test(
        "0",
        -3,
        10,
        5,
        Nearest,
        Floor,
        "Infinity+15.5i",
        Equal,
        Less,
    );
    test("1", 0, 10, 5, Nearest, Floor, "0.3184-1.38i", Greater, Less);
    test("1", 1, 10, 5, Nearest, Floor, "2.06-7.75i", Greater, Less);
    test(
        "1",
        -1,
        10,
        5,
        Nearest,
        Floor,
        "0.3184+1.31i",
        Greater,
        Less,
    );
    test("1", 2, 10, 5, Nearest, Floor, "2.6523-14.0i", Less, Less);
    test("1", -3, 10, 5, Nearest, Floor, "2.6523+13.5i", Less, Less);
    test("-1", 0, 10, 5, Nearest, Floor, "-0.56738", Less, Equal);
    test("-1", 1, 10, 5, Nearest, Floor, "1.5332-4.50i", Less, Less);
    test("-1", -1, 10, 5, Nearest, Floor, "1.5332+4.25i", Less, Less);
    test(
        "-1",
        2,
        10,
        5,
        Nearest,
        Floor,
        "2.4023-11.0i",
        Greater,
        Less,
    );
    test(
        "-1",
        -3,
        10,
        5,
        Nearest,
        Floor,
        "2.8555+17.0i",
        Greater,
        Less,
    );
    test("1/3", 0, 10, 5, Nearest, Floor, "0.6191", Greater, Equal);
    test(
        "1/3",
        1,
        10,
        5,
        Nearest,
        Floor,
        "3.1914-7.50i",
        Greater,
        Less,
    );
    test("1/3", -1, 10, 5, Nearest, Floor, "1.512", Less, Equal);
    test(
        "1/3",
        2,
        10,
        5,
        Nearest,
        Floor,
        "3.766-14.0i",
        Greater,
        Less,
    );
    test(
        "1/3",
        -3,
        10,
        5,
        Nearest,
        Floor,
        "3.766+13.5i",
        Greater,
        Less,
    );
    test("4/11", 0, 10, 5, Nearest, Floor, "0.8555", Greater, Equal);
    test(
        "4/11",
        1,
        10,
        5,
        Nearest,
        Floor,
        "3.102-7.50i",
        Greater,
        Less,
    );
    test("4/11", -1, 10, 5, Nearest, Floor, "1.160", Greater, Equal);
    test("4/11", 2, 10, 5, Nearest, Floor, "3.6758-14.0i", Less, Less);
    test(
        "4/11",
        -3,
        10,
        5,
        Nearest,
        Floor,
        "3.6758+13.5i",
        Less,
        Less,
    );
    test(
        "7/19",
        0,
        10,
        5,
        Nearest,
        Floor,
        "0.99902-0.055i",
        Greater,
        Less,
    );
    test("7/19", 1, 10, 5, Nearest, Floor, "3.086-7.50i", Less, Less);
    test(
        "7/19",
        -1,
        10,
        5,
        Nearest,
        Floor,
        "0.99902+0.0527i",
        Greater,
        Less,
    );
    test(
        "7/19",
        2,
        10,
        5,
        Nearest,
        Floor,
        "3.664-14.0i",
        Greater,
        Less,
    );
    test(
        "7/19",
        -3,
        10,
        5,
        Nearest,
        Floor,
        "3.664+13.5i",
        Greater,
        Less,
    );
    test("1/4", 0, 10, 5, Nearest, Floor, "0.3574", Greater, Equal);
    test("1/4", 1, 10, 5, Nearest, Floor, "3.4883-7.50i", Less, Less);
    test("1/4", -1, 10, 5, Nearest, Floor, "2.1523", Less, Equal);
    test("1/4", 2, 10, 5, Nearest, Floor, "4.0547-14.0i", Less, Less);
    test("1/4", -3, 10, 5, Nearest, Floor, "4.0547+13.5i", Less, Less);
    test(
        "i",
        0,
        10,
        5,
        Nearest,
        Floor,
        "-0.37451+0.562i",
        Greater,
        Less,
    );
    test("i", 1, 10, 5, Nearest, Floor, "1.090-2.88i", Greater, Less);
    test("i", -1, 10, 5, Nearest, Floor, "1.8340+5.75i", Less, Less);
    test("i", 2, 10, 5, Nearest, Floor, "2.2461-9.50i", Less, Less);
    test(
        "i",
        -3,
        10,
        5,
        Nearest,
        Floor,
        "2.9414+18.0i",
        Greater,
        Less,
    );
    test("-2i", 0, 10, 5, Nearest, Floor, "-0.6836-0.75i", Less, Less);
    test(
        "-2i",
        1,
        10,
        5,
        Nearest,
        Floor,
        "1.133-6.25i",
        Greater,
        Less,
    );
    test(
        "-2i",
        -1,
        10,
        5,
        Nearest,
        Floor,
        "0.41650+3.0i",
        Greater,
        Less,
    );
    test(
        "-2i",
        2,
        10,
        5,
        Nearest,
        Floor,
        "1.8379-12.5i",
        Greater,
        Less,
    );
    test(
        "-2i",
        -3,
        10,
        5,
        Nearest,
        Floor,
        "2.06+15.5i",
        Greater,
        Less,
    );
    test(
        "4/11+i/1000",
        0,
        10,
        5,
        Nearest,
        Floor,
        "0.85449+0.016i",
        Greater,
        Less,
    );
    test(
        "4/11+i/1000",
        1,
        10,
        5,
        Nearest,
        Floor,
        "1.1621-0.0205i",
        Greater,
        Less,
    );
    test(
        "4/11+i/1000",
        -1,
        10,
        5,
        Nearest,
        Floor,
        "3.102+7.25i",
        Greater,
        Less,
    );
    test(
        "4/11+i/1000",
        2,
        10,
        5,
        Nearest,
        Floor,
        "3.102-7.50i",
        Greater,
        Less,
    );
    test(
        "4/11+i/1000",
        -3,
        10,
        5,
        Nearest,
        Floor,
        "4.0391+20.0i",
        Greater,
        Less,
    );
    test(
        "4/11-i/1000",
        0,
        10,
        5,
        Nearest,
        Floor,
        "0.85449-0.0166i",
        Greater,
        Less,
    );
    test(
        "4/11-i/1000",
        1,
        10,
        5,
        Nearest,
        Floor,
        "3.102-7.50i",
        Greater,
        Less,
    );
    test(
        "4/11-i/1000",
        -1,
        10,
        5,
        Nearest,
        Floor,
        "1.1621+0.020i",
        Greater,
        Less,
    );
    test(
        "4/11-i/1000",
        2,
        10,
        5,
        Nearest,
        Floor,
        "3.6758-14.0i",
        Greater,
        Less,
    );
    test(
        "4/11-i/1000",
        -3,
        10,
        5,
        Nearest,
        Floor,
        "3.6758+13.5i",
        Less,
        Less,
    );
    test(
        "-7/5-i/9",
        0,
        10,
        5,
        Nearest,
        Floor,
        "-0.69824-0.0332i",
        Less,
        Less,
    );
    test(
        "-7/5-i/9",
        1,
        10,
        5,
        Nearest,
        Floor,
        "1.2051-4.75i",
        Less,
        Less,
    );
    test(
        "-7/5-i/9",
        -1,
        10,
        5,
        Nearest,
        Floor,
        "1.1699+4.25i",
        Less,
        Less,
    );
    test(
        "-7/5-i/9",
        2,
        10,
        5,
        Nearest,
        Floor,
        "2.0664-11.0i",
        Greater,
        Less,
    );
    test(
        "-7/5-i/9",
        -3,
        10,
        5,
        Nearest,
        Floor,
        "2.508+17.0i",
        Greater,
        Less,
    );
    test(
        "22/7+i/3",
        0,
        10,
        5,
        Nearest,
        Floor,
        "-0.5391+1.8i",
        Greater,
        Less,
    );
    test(
        "22/7+i/3",
        1,
        10,
        5,
        Nearest,
        Floor,
        "-0.4707-1.94i",
        Less,
        Less,
    );
    test(
        "22/7+i/3",
        -1,
        10,
        5,
        Nearest,
        Floor,
        "0.8887+7.50i",
        Greater,
        Less,
    );
    test(
        "22/7+i/3",
        2,
        10,
        5,
        Nearest,
        Floor,
        "0.9160-8.0i",
        Greater,
        Less,
    );
    test(
        "22/7+i/3",
        -3,
        10,
        5,
        Nearest,
        Floor,
        "1.859+20.0i",
        Less,
        Less,
    );
    test(
        "1/1000003+i/7",
        0,
        10,
        5,
        Nearest,
        Floor,
        "-0.019379+0.133i",
        Greater,
        Less,
    );
    test(
        "1/1000003+i/7",
        1,
        10,
        5,
        Nearest,
        Floor,
        "3.320-2.25i",
        Greater,
        Less,
    );
    test(
        "1/1000003+i/7",
        -1,
        10,
        5,
        Nearest,
        Floor,
        "3.88+5.50i",
        Greater,
        Less,
    );
    test(
        "1/1000003+i/7",
        2,
        10,
        5,
        Nearest,
        Floor,
        "4.2422-9.00i",
        Greater,
        Less,
    );
    test(
        "1/1000003+i/7",
        -3,
        10,
        5,
        Nearest,
        Floor,
        "4.8984+18.0i",
        Less,
        Less,
    );
    test("0", 0, 20, 20, Exact, Exact, "0.0", Equal, Equal);
}

#[test]
fn test_tree_t_gaussian_rational_prec() {
    let test = |s,
                k: i64,
                prec_re: u64,
                prec_im: u64,
                out: &str,
                o_re_out: Ordering,
                o_im_out: Ordering| {
        let k = &Integer::from(k);
        let x = GaussianRational::from_str(s).unwrap();
        for (z, o_re, o_im) in [
            ComplexBigExponentFloat::tree_t_gaussian_rational_prec(x.clone(), k, prec_re, prec_im),
            ComplexBigExponentFloat::tree_t_gaussian_rational_prec_ref(&x, k, prec_re, prec_im),
        ] {
            assert!(z.is_valid());
            assert_eq!(z.to_string(), out);
            assert_eq!(o_re, o_re_out);
            assert_eq!(o_im, o_im_out);
        }
    };
    test("1/3-19i/7", 1, 1, 1, "1.0-8.0i", Greater, Less);
    test(
        "1/3-19i/7",
        1,
        1,
        100,
        "1.0-6.27240711805292607450865266664i",
        Greater,
        Less,
    );
    test(
        "1/3-19i/7",
        1,
        100,
        1,
        "0.839014012407739257776031064575-8.0i",
        Less,
        Less,
    );
    test(
        "1/3-19i/7",
        1,
        20,
        53,
        "0.8390141-6.2724071180529259i",
        Greater,
        Greater,
    );
    test("0", 0, 10, 5, "0.0", Equal, Equal);
    test("0", -1, 10, 5, "Infinity+3.12i", Equal, Less);
    test("1", 0, 10, 5, "0.3184-1.31i", Greater, Greater);
    test("1", -1, 10, 5, "0.3184+1.31i", Greater, Less);
    test("-1", 0, 10, 5, "-0.56738", Less, Equal);
    test("-1", -1, 10, 5, "1.5332+4.50i", Less, Greater);
    test("1/3", 0, 10, 5, "0.6191", Greater, Equal);
    test("1/3", -1, 10, 5, "1.512", Less, Equal);
    test("4/11", 0, 10, 5, "0.8555", Greater, Equal);
    test("4/11", -1, 10, 5, "1.160", Greater, Equal);
    test("7/19", 0, 10, 5, "0.99902-0.055i", Greater, Less);
    test("7/19", -1, 10, 5, "0.99902+0.055i", Greater, Greater);
    test("1/4", 0, 10, 5, "0.3574", Greater, Equal);
    test("1/4", -1, 10, 5, "2.1523", Less, Equal);
    test("i", 0, 10, 5, "-0.37451+0.562i", Greater, Less);
    test("i", -1, 10, 5, "1.8340+6.0i", Less, Greater);
    test("-2i", 0, 10, 5, "-0.6836-0.75i", Less, Less);
    test("-2i", -1, 10, 5, "0.41650+3.0i", Greater, Less);
    test("4/11+i/1000", 0, 10, 5, "0.85449+0.0166i", Greater, Greater);
    test("4/11+i/1000", -1, 10, 5, "3.102+7.50i", Greater, Greater);
    test("4/11-i/1000", 0, 10, 5, "0.85449-0.0166i", Greater, Less);
    test("4/11-i/1000", -1, 10, 5, "1.1621+0.020i", Greater, Less);
    test("-7/5-i/9", 0, 10, 5, "-0.69824-0.0332i", Less, Less);
    test("-7/5-i/9", -1, 10, 5, "1.1699+4.25i", Less, Less);
    test("22/7+i/3", 0, 10, 5, "-0.5391+1.8i", Greater, Less);
    test("22/7+i/3", -1, 10, 5, "0.8887+7.75i", Greater, Greater);
    test(
        "1/1000003+i/7",
        0,
        10,
        5,
        "-0.019379+0.141i",
        Greater,
        Greater,
    );
    test("1/1000003+i/7", -1, 10, 5, "3.88+5.75i", Greater, Greater);
}

// Branches near and beyond the limits of an `i64`. The working precision must grow with the branch.
#[test]
fn tree_t_gaussian_rational_large_branch() {
    let test = |s,
                k,
                prec_re: u64,
                prec_im: u64,
                rm_re,
                rm_im,
                out: &str,
                o_re_out: Ordering,
                o_im_out: Ordering| {
        let x = GaussianRational::from_str(s).unwrap();
        let k = Integer::from_str(k).unwrap();
        let (z, o_re, o_im) = ComplexBigExponentFloat::tree_t_gaussian_rational_prec_round_ref(
            &x, &k, prec_re, prec_im, rm_re, rm_im,
        );
        assert!(z.is_valid());
        assert_eq!(z.to_string(), out);
        assert_eq!(o_re, o_re_out);
        assert_eq!(o_im, o_im_out);
    };
    test(
        "1/3-19i/7",
        "9223372036854775807",
        20,
        53,
        Nearest,
        Floor,
        "44.50012-5.7952155664616989e19i",
        Less,
        Less,
    );
    test(
        "1/3-19i/7",
        "-9223372036854775809",
        20,
        53,
        Nearest,
        Floor,
        "44.50012+5.7952155664616980e19i",
        Less,
        Less,
    );
    test(
        "1/3-19i/7",
        "1000000000000000000000000000000",
        20,
        53,
        Nearest,
        Floor,
        "69.90942-6.2831853071795876e30i",
        Greater,
        Less,
    );
    test(
        "2",
        "9223372036854775807",
        20,
        53,
        Nearest,
        Floor,
        "44.81299-5.7952155664616989e19i",
        Less,
        Less,
    );
    test(
        "2",
        "-9223372036854775809",
        20,
        53,
        Nearest,
        Floor,
        "44.81299+5.7952155664616980e19i",
        Less,
        Less,
    );
    test(
        "2",
        "1000000000000000000000000000000",
        20,
        53,
        Nearest,
        Floor,
        "70.222290-6.2831853071795876e30i",
        Greater,
        Less,
    );
    test(
        "1/5",
        "9223372036854775807",
        20,
        53,
        Nearest,
        Floor,
        "47.11560-5.7952155664616989e19i",
        Greater,
        Less,
    );
    test(
        "1/5",
        "-9223372036854775809",
        20,
        53,
        Nearest,
        Floor,
        "47.11560+5.7952155664616980e19i",
        Greater,
        Less,
    );
    test(
        "1/5",
        "1000000000000000000000000000000",
        20,
        53,
        Nearest,
        Floor,
        "72.52490-6.2831853071795876e30i",
        Greater,
        Less,
    );
}

#[test]
#[should_panic]
fn tree_t_gaussian_rational_prec_round_fail_1() {
    let x = GaussianRational::from_str("1/3-19i/7").unwrap();
    ComplexBigExponentFloat::tree_t_gaussian_rational_prec_round(
        x,
        &Integer::from(3),
        0,
        10,
        Floor,
        Floor,
    );
}

#[test]
#[should_panic]
fn tree_t_gaussian_rational_prec_round_ref_fail_1() {
    let x = GaussianRational::from_str("1/3-19i/7").unwrap();
    ComplexBigExponentFloat::tree_t_gaussian_rational_prec_round_ref(
        &x,
        &Integer::from(3),
        0,
        10,
        Floor,
        Floor,
    );
}

#[test]
#[should_panic]
fn tree_t_gaussian_rational_prec_round_fail_2() {
    let x = GaussianRational::from_str("1/3-19i/7").unwrap();
    ComplexBigExponentFloat::tree_t_gaussian_rational_prec_round(
        x,
        &Integer::from(3),
        10,
        0,
        Floor,
        Floor,
    );
}

#[test]
#[should_panic]
fn tree_t_gaussian_rational_prec_round_ref_fail_2() {
    let x = GaussianRational::from_str("1/3-19i/7").unwrap();
    ComplexBigExponentFloat::tree_t_gaussian_rational_prec_round_ref(
        &x,
        &Integer::from(3),
        10,
        0,
        Floor,
        Floor,
    );
}

#[test]
#[should_panic]
fn tree_t_gaussian_rational_prec_round_fail_3() {
    let x = GaussianRational::from_str("1/3-19i/7").unwrap();
    ComplexBigExponentFloat::tree_t_gaussian_rational_prec_round(
        x,
        &Integer::from(3),
        5,
        5,
        Exact,
        Floor,
    );
}

#[test]
#[should_panic]
fn tree_t_gaussian_rational_prec_round_ref_fail_3() {
    let x = GaussianRational::from_str("1/3-19i/7").unwrap();
    ComplexBigExponentFloat::tree_t_gaussian_rational_prec_round_ref(
        &x,
        &Integer::from(3),
        5,
        5,
        Exact,
        Floor,
    );
}

#[test]
#[should_panic]
fn tree_t_gaussian_rational_prec_round_fail_4() {
    let x = GaussianRational::from_str("1/3-19i/7").unwrap();
    ComplexBigExponentFloat::tree_t_gaussian_rational_prec_round(
        x,
        &Integer::from(3),
        5,
        5,
        Floor,
        Exact,
    );
}

#[test]
#[should_panic]
fn tree_t_gaussian_rational_prec_round_ref_fail_4() {
    let x = GaussianRational::from_str("1/3-19i/7").unwrap();
    ComplexBigExponentFloat::tree_t_gaussian_rational_prec_round_ref(
        &x,
        &Integer::from(3),
        5,
        5,
        Floor,
        Exact,
    );
}

#[test]
#[should_panic]
fn tree_t_gaussian_rational_prec_fail_1() {
    let x = GaussianRational::from_str("1/3-19i/7").unwrap();
    ComplexBigExponentFloat::tree_t_gaussian_rational_prec(x, &Integer::from(3), 0, 10);
}

#[test]
#[should_panic]
fn tree_t_gaussian_rational_prec_ref_fail_1() {
    let x = GaussianRational::from_str("1/3-19i/7").unwrap();
    ComplexBigExponentFloat::tree_t_gaussian_rational_prec_ref(&x, &Integer::from(3), 0, 10);
}

#[test]
#[should_panic]
fn tree_t_gaussian_rational_prec_fail_2() {
    let x = GaussianRational::from_str("1/3-19i/7").unwrap();
    ComplexBigExponentFloat::tree_t_gaussian_rational_prec(x, &Integer::from(3), 10, 0);
}

#[test]
#[should_panic]
fn tree_t_gaussian_rational_prec_ref_fail_2() {
    let x = GaussianRational::from_str("1/3-19i/7").unwrap();
    ComplexBigExponentFloat::tree_t_gaussian_rational_prec_ref(&x, &Integer::from(3), 10, 0);
}

#[allow(clippy::needless_pass_by_value)]
fn tree_t_gaussian_rational_prec_round_helper(
    (x, k, prec_re, prec_im, rm_re, rm_im): (
        GaussianRational,
        Integer,
        u64,
        u64,
        RoundingMode,
        RoundingMode,
    ),
) {
    let (z, o_re, o_im) = ComplexBigExponentFloat::tree_t_gaussian_rational_prec_round_ref(
        &x, &k, prec_re, prec_im, rm_re, rm_im,
    );
    assert!(z.is_valid());
    let (z_alt, o_re_alt, o_im_alt) = ComplexBigExponentFloat::tree_t_gaussian_rational_prec_round(
        x.clone(),
        &k,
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
    if !x.is_real() {
        // - T_k(conj(x)) = conj(T_-k(x))
        let (z_alt, o_re_alt, o_im_alt) =
            ComplexBigExponentFloat::tree_t_gaussian_rational_prec_round(
                x.clone().conjugate(),
                &-&k,
                prec_re,
                prec_im,
                rm_re,
                -rm_im,
            );
        assert_eq!(z_alt, (&z).conjugate());
        assert_eq!(o_re_alt, o_re);
        assert_eq!(o_im_alt, o_im.reverse());
    }
    if !z.imaginary.is_nan() {
        // - the sign of the branch is the opposite of that of the imaginary part
        if k > 0u32 {
            assert!(z.imaginary <= 0u32);
        } else if k < 0u32 {
            assert!(z.imaginary >= 0u32);
        }
    }
    if k == 0u32
        && x.is_real()
        && !BigExponentFloat::tree_t0_rational_prec(x.real(), 1)
            .0
            .is_nan()
    {
        // - agrees with the real function
        let (y, o) = BigExponentFloat::tree_t0_rational_prec_round(x.real(), prec_re, rm_re);
        assert_eq!(z.real, y);
        assert_eq!(o_re, o);
        assert_eq!(z.imaginary, 0u32);
        assert_eq!(o_im, Equal);
    }
    if k == -1i32
        && x.is_real()
        && x.real() > 0u32
        && !BigExponentFloat::tree_t_minus_1_rational_prec(x.real(), 1)
            .0
            .is_nan()
    {
        // - agrees with the real function
        let (y, o) = BigExponentFloat::tree_t_minus_1_rational_prec_round(x.real(), prec_re, rm_re);
        assert_eq!(z.real, y);
        assert_eq!(o_re, o);
        assert_eq!(z.imaginary, 0u32);
        assert_eq!(o_im, Equal);
    }
    if let Ok(y) = ComplexBigExponentFloat::try_from(&x) {
        // - agrees with the function of a `ComplexBigExponentFloat`, if x can be converted to one
        let (z_alt, o_re_alt, o_im_alt) = y.tree_t_prec_round(&k, prec_re, prec_im, rm_re, rm_im);
        assert_eq!(z_alt, z);
        assert_eq!(o_re_alt, o_re);
        assert_eq!(o_im_alt, o_im);
    }
}

#[test]
fn tree_t_gaussian_rational_prec_round_properties() {
    gaussian_rational_tree_t_part_precs_and_rms_gen()
        .test_properties(tree_t_gaussian_rational_prec_round_helper);
}

#[allow(clippy::needless_pass_by_value)]
fn tree_t_gaussian_rational_prec_helper(
    (x, k, prec_re, prec_im): (GaussianRational, Integer, u64, u64),
) {
    let (z, o_re, o_im) =
        ComplexBigExponentFloat::tree_t_gaussian_rational_prec_ref(&x, &k, prec_re, prec_im);
    assert!(z.is_valid());
    let (z_alt, o_re_alt, o_im_alt) =
        ComplexBigExponentFloat::tree_t_gaussian_rational_prec(x.clone(), &k, prec_re, prec_im);
    assert_eq!(
        ComparableComplexBigExponentFloatRef(&z_alt),
        ComparableComplexBigExponentFloatRef(&z)
    );
    assert_eq!(o_re_alt, o_re);
    assert_eq!(o_im_alt, o_im);
    let (z_alt, o_re_alt, o_im_alt) =
        ComplexBigExponentFloat::tree_t_gaussian_rational_prec_round_ref(
            &x, &k, prec_re, prec_im, Nearest, Nearest,
        );
    assert_eq!(
        ComparableComplexBigExponentFloatRef(&z_alt),
        ComparableComplexBigExponentFloatRef(&z)
    );
    assert_eq!(o_re_alt, o_re);
    assert_eq!(o_im_alt, o_im);
}

#[test]
fn tree_t_gaussian_rational_prec_properties() {
    gaussian_rational_pow_integer_part_precs_gen()
        .test_properties(tree_t_gaussian_rational_prec_helper);
}
