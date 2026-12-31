// Copyright © 2026 Mikhail Hogrefe
//
// This file is part of Malachite.
//
// Malachite is free software: you can redistribute it and/or modify it under the terms of the GNU
// Lesser General Public License (LGPL) as published by the Free Software Foundation; either version
// 3 of the License, or (at your option) any later version. See <https://www.gnu.org/licenses/>.

use core::str::FromStr;
use malachite_base::num::arithmetic::traits::Conjugate;
use malachite_base::oracle_row;
use malachite_base::rounding_modes::RoundingMode::{self, *};
use malachite_float::test_util::generators::{
    gaussian_rational_pair_ln_beta_part_precs_and_rms_gen,
    gaussian_rational_pair_power_part_precs_gen,
};
use malachite_float::{
    BigExponentFloat, ComparableComplexFloatRef, ComplexBigExponentFloat, ComplexFloat, Float,
};
use malachite_q::gaussian_rational::GaussianRational;
use std::cmp::Ordering::{self, *};

#[test]
fn test_ln_beta_gaussian_rational_prec_round() {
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
        let (z, o_re, o_im) = ComplexFloat::ln_beta_gaussian_rational_prec_round_ref(
            &x, &y, prec_re, prec_im, rm_re, rm_im,
        );
        oracle_row!(
            "azurite",
            "az_complex_float",
            "ComplexFloat::ln_beta_gaussian_rational_prec_round_ref({}, {}, {prec_re}, {prec_im}, {rm_re}, {rm_im}) = ({:#x}, {o_re:?}, {o_im:?})",
            x,
            y,
            ComparableComplexFloatRef(&z)
        );
        assert!(z.is_valid());
        assert_eq!((o_re, o_im), (o_re_out, o_im_out));
        for (z, o_re, o_im) in [
            ComplexFloat::ln_beta_gaussian_rational_prec_round(
                x.clone(),
                y.clone(),
                prec_re,
                prec_im,
                rm_re,
                rm_im,
            ),
            ComplexFloat::ln_beta_gaussian_rational_prec_round_ref(
                &x, &y, prec_re, prec_im, rm_re, rm_im,
            ),
        ] {
            assert!(z.is_valid());
            assert_eq!(ComparableComplexFloatRef(&z).to_string(), out);
            assert_eq!(o_re, o_re_out);
            assert_eq!(o_im, o_im_out);
        }
    };
    // - general arguments
    test(
        "-2/3+i/5",
        "1/3+i/7",
        1,
        1,
        Floor,
        Ceiling,
        "1.0#1-1.0#1i",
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
        "2.0#1-2.0#1i",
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
        "1.0#1-2.0#1i",
        Less,
        Less,
    );
    test(
        "-2/3+i/5",
        "1/3+i/7",
        1,
        1,
        Up,
        Down,
        "2.0#1-1.0#1i",
        Greater,
        Greater,
    );
    test(
        "-2/3+i/5",
        "1/3+i/7",
        1,
        1,
        Nearest,
        Nearest,
        "1.0#1-1.0#1i",
        Less,
        Greater,
    );
    test(
        "-2/3+i/5",
        "1/3+i/7",
        10,
        5,
        Floor,
        Ceiling,
        "1.1855#10-1.06#5i",
        Less,
        Greater,
    );
    test(
        "-2/3+i/5",
        "1/3+i/7",
        10,
        5,
        Ceiling,
        Floor,
        "1.1875#10-1.12#5i",
        Greater,
        Less,
    );
    test(
        "-2/3+i/5",
        "1/3+i/7",
        10,
        5,
        Down,
        Up,
        "1.1855#10-1.12#5i",
        Less,
        Less,
    );
    test(
        "-2/3+i/5",
        "1/3+i/7",
        10,
        5,
        Up,
        Down,
        "1.1875#10-1.06#5i",
        Greater,
        Greater,
    );
    test(
        "-2/3+i/5",
        "1/3+i/7",
        10,
        5,
        Nearest,
        Nearest,
        "1.1855#10-1.06#5i",
        Less,
        Greater,
    );
    test(
        "-2/3+i/5",
        "1/3+i/7",
        53,
        80,
        Floor,
        Ceiling,
        "1.1859812824315235#53-1.0880752109614024216398615#80i",
        Less,
        Greater,
    );
    test(
        "-2/3+i/5",
        "1/3+i/7",
        53,
        80,
        Ceiling,
        Floor,
        "1.1859812824315237#53-1.0880752109614024216398632#80i",
        Greater,
        Less,
    );
    test(
        "-2/3+i/5",
        "1/3+i/7",
        53,
        80,
        Down,
        Up,
        "1.1859812824315235#53-1.0880752109614024216398632#80i",
        Less,
        Less,
    );
    test(
        "-2/3+i/5",
        "1/3+i/7",
        53,
        80,
        Up,
        Down,
        "1.1859812824315237#53-1.0880752109614024216398615#80i",
        Greater,
        Greater,
    );
    test(
        "-2/3+i/5",
        "1/3+i/7",
        53,
        80,
        Nearest,
        Nearest,
        "1.1859812824315235#53-1.0880752109614024216398632#80i",
        Less,
        Less,
    );
    test(
        "5/2-i/3",
        "-7/3+4i",
        1,
        1,
        Floor,
        Ceiling,
        "-4.0#1-4.0#1i",
        Less,
        Greater,
    );
    test(
        "5/2-i/3",
        "-7/3+4i",
        1,
        1,
        Ceiling,
        Floor,
        "-2.0#1-8.0#1i",
        Greater,
        Less,
    );
    test(
        "5/2-i/3",
        "-7/3+4i",
        1,
        1,
        Down,
        Up,
        "-2.0#1-8.0#1i",
        Greater,
        Less,
    );
    test(
        "5/2-i/3",
        "-7/3+4i",
        1,
        1,
        Up,
        Down,
        "-4.0#1-4.0#1i",
        Less,
        Greater,
    );
    test(
        "5/2-i/3",
        "-7/3+4i",
        1,
        1,
        Nearest,
        Nearest,
        "-4.0#1-4.0#1i",
        Less,
        Greater,
    );
    test(
        "5/2-i/3",
        "-7/3+4i",
        10,
        5,
        Floor,
        Ceiling,
        "-3.9648#10-4.50#5i",
        Less,
        Greater,
    );
    test(
        "5/2-i/3",
        "-7/3+4i",
        10,
        5,
        Ceiling,
        Floor,
        "-3.9609#10-4.75#5i",
        Greater,
        Less,
    );
    test(
        "5/2-i/3",
        "-7/3+4i",
        10,
        5,
        Down,
        Up,
        "-3.9609#10-4.75#5i",
        Greater,
        Less,
    );
    test(
        "5/2-i/3",
        "-7/3+4i",
        10,
        5,
        Up,
        Down,
        "-3.9648#10-4.50#5i",
        Less,
        Greater,
    );
    test(
        "5/2-i/3",
        "-7/3+4i",
        10,
        5,
        Nearest,
        Nearest,
        "-3.9648#10-4.75#5i",
        Less,
        Less,
    );
    test(
        "5/2-i/3",
        "-7/3+4i",
        53,
        80,
        Floor,
        Ceiling,
        "-3.9643327064448814#53-4.6372055224453087797737292#80i",
        Less,
        Greater,
    );
    test(
        "5/2-i/3",
        "-7/3+4i",
        53,
        80,
        Ceiling,
        Floor,
        "-3.9643327064448810#53-4.6372055224453087797737358#80i",
        Greater,
        Less,
    );
    test(
        "5/2-i/3",
        "-7/3+4i",
        53,
        80,
        Down,
        Up,
        "-3.9643327064448810#53-4.6372055224453087797737358#80i",
        Greater,
        Less,
    );
    test(
        "5/2-i/3",
        "-7/3+4i",
        53,
        80,
        Up,
        Down,
        "-3.9643327064448814#53-4.6372055224453087797737292#80i",
        Less,
        Greater,
    );
    test(
        "5/2-i/3",
        "-7/3+4i",
        53,
        80,
        Nearest,
        Nearest,
        "-3.9643327064448814#53-4.6372055224453087797737358#80i",
        Less,
        Less,
    );
    // - a or b is a pole
    test(
        "0",
        "1/3+i",
        10,
        5,
        Nearest,
        Floor,
        "NaN+NaN*i",
        Equal,
        Equal,
    );
    test(
        "1/3+i",
        "-2",
        10,
        5,
        Nearest,
        Floor,
        "NaN+NaN*i",
        Equal,
        Equal,
    );
    // - a and b are real
    test(
        "1/3",
        "2/5",
        10,
        5,
        Nearest,
        Floor,
        "1.5605#10",
        Greater,
        Equal,
    );
    test(
        "1/3",
        "-4/3",
        10,
        5,
        Exact,
        Exact,
        "-Infinity+NaN*i",
        Equal,
        Equal,
    );
    // - a + b is a nonpositive integer
    test(
        "1/3+i/7",
        "-7/3-i/7",
        10,
        5,
        Exact,
        Exact,
        "-Infinity+NaN*i",
        Equal,
        Equal,
    );
    // - b is a positive integer
    test(
        "1/3+i",
        "1",
        10,
        5,
        Nearest,
        Floor,
        "-0.052673#10-1.25#5i",
        Greater,
        Less,
    );
    test(
        "3/5+4i/5",
        "1",
        10,
        5,
        Nearest,
        Floor,
        "-0.938#5i",
        Equal,
        Less,
    );
    test(
        "i/7",
        "3",
        10,
        5,
        Nearest,
        Floor,
        "1.9336#10-1.81#5i",
        Greater,
        Less,
    );
    // - a part is 0 because of a symmetry
    test(
        "1/3+i/7",
        "1/3-i/7",
        20,
        20,
        Nearest,
        Exact,
        "1.4767838#20",
        Less,
        Equal,
    );
    // - a and b are large
    test(
        "1000000000000000000000000000000/3+1000000000000000000000000000000i/3",
        "2000000000000000000000000000000/7+2000000000000000000000000000000i/7",
        20,
        20,
        Nearest,
        Floor,
        "-4.2725796e29#20-4.2725796e29#20i",
        Less,
        Less,
    );
    // - a number is close to an integer
    test(
        "1+i/1000000000000000000000000000000000000000",
        "1/3",
        20,
        20,
        Nearest,
        Floor,
        "1.0986118#20-4.4518201e-40#20i",
        Less,
        Less,
    );
    test(
        "1+i/1000000000000000000000000000000000000000",
        "2-i/3000000000000000000000000000000000000001",
        20,
        20,
        Nearest,
        Floor,
        "-0.69314671#20-1.3333341e-39#20i",
        Greater,
        Less,
    );
    test(
        "2/7+3i",
        "5/7-9000000000000000000000000000000000000001i/3000000000000000000000000000000000000000",
        20,
        20,
        Nearest,
        Floor,
        "-7.5868988#20-0.67319870#20i",
        Greater,
        Less,
    );
    // - the real part is 0
    test(
        "1", "3/5+4i/5", 1, 1, Floor, Ceiling, "-0.50#1i", Equal, Greater,
    );
    test(
        "1", "3/5+4i/5", 1, 1, Nearest, Down, "-0.50#1i", Equal, Greater,
    );
    test(
        "1",
        "3/5+4i/5",
        20,
        53,
        Floor,
        Ceiling,
        "-0.92729521800161219#53i",
        Equal,
        Greater,
    );
    test(
        "1",
        "3/5+4i/5",
        20,
        53,
        Nearest,
        Down,
        "-0.92729521800161219#53i",
        Equal,
        Greater,
    );
    test(
        "2",
        "-1/2+i",
        1,
        1,
        Floor,
        Ceiling,
        "-0.25#1-2.0#1i",
        Less,
        Greater,
    );
    test(
        "2",
        "-1/2+i",
        1,
        1,
        Nearest,
        Down,
        "-0.25#1-2.0#1i",
        Less,
        Greater,
    );
    test(
        "2",
        "-1/2+i",
        20,
        53,
        Floor,
        Ceiling,
        "-0.22314358#20-3.1415926535897931#53i",
        Less,
        Greater,
    );
    test(
        "2",
        "-1/2+i",
        20,
        53,
        Nearest,
        Down,
        "-0.22314358#20-3.1415926535897931#53i",
        Less,
        Greater,
    );
    // - the imaginary part is close to 0, and a - conj(b) is an integer
    test(
        "1/3+i/1000000000000000000",
        "4/3-i/1000000000000000000",
        1,
        1,
        Floor,
        Ceiling,
        "0.50#1-1.7e-18#1i",
        Less,
        Greater,
    );
    test(
        "1/3+i/1000000000000000000",
        "4/3-i/1000000000000000000",
        1,
        1,
        Nearest,
        Down,
        "1.0#1-1.7e-18#1i",
        Greater,
        Greater,
    );
    test(
        "1/3+i/1000000000000000000",
        "4/3-i/1000000000000000000",
        20,
        53,
        Floor,
        Ceiling,
        "0.97454357#20-2.9999999999999998e-18#53i",
        Less,
        Greater,
    );
    test(
        "1/3+i/1000000000000000000",
        "4/3-i/1000000000000000000",
        20,
        53,
        Nearest,
        Down,
        "0.97454357#20-2.9999999999999998e-18#53i",
        Less,
        Greater,
    );
}

// A part of B(a, b) is 0 only because of a rational factor, so that the imaginary part is a multiple
// of pi / 2. If it is 0, Azurite returns NaN, so the rows are not recorded.
#[test]
fn test_ln_beta_gaussian_rational_zero_part() {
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
            ComplexFloat::ln_beta_gaussian_rational_prec_round(
                x.clone(),
                y.clone(),
                prec_re,
                prec_im,
                rm_re,
                rm_im,
            ),
            ComplexFloat::ln_beta_gaussian_rational_prec_round_ref(
                &x, &y, prec_re, prec_im, rm_re, rm_im,
            ),
        ] {
            assert!(z.is_valid());
            assert_eq!(ComparableComplexFloatRef(&z).to_string(), out);
            assert_eq!(o_re, o_re_out);
            assert_eq!(o_im, o_im_out);
        }
    };
    // - a part is 0 only because of the rational factor
    test(
        "7/3-2i/3",
        "1/3+2i/3",
        20,
        20,
        Nearest,
        Nearest,
        "-0.39732313#20-1.5707970#20i",
        Less,
        Less,
    );
    test(
        "i",
        "4-i",
        20,
        20,
        Nearest,
        Nearest,
        "-0.79102039#20-3.1415939#20i",
        Greater,
        Less,
    );
    // - a - conj(b) = 4, and the imaginary part is 0
    test(
        "59/80-109i/80",
        "-261/80+109i/80",
        20,
        20,
        Floor,
        Ceiling,
        "-5.4048843#20",
        Less,
        Equal,
    );
    test(
        "59/80-109i/80",
        "-261/80+109i/80",
        20,
        20,
        Nearest,
        Down,
        "-5.4048843#20",
        Less,
        Equal,
    );
    test(
        "59/80+109i/80",
        "-261/80-109i/80",
        20,
        20,
        Floor,
        Ceiling,
        "-5.4048843#20+18.849579#20i",
        Less,
        Greater,
    );
    test(
        "59/80+109i/80",
        "-261/80-109i/80",
        20,
        20,
        Nearest,
        Down,
        "-5.4048843#20+18.849548#20i",
        Less,
        Less,
    );
}

#[test]
fn test_ln_beta_gaussian_rational_prec() {
    let test = |s,
                t,
                prec_re: u64,
                prec_im: u64,
                out: &str,
                o_re_out: Ordering,
                o_im_out: Ordering| {
        let x = GaussianRational::from_str(s).unwrap();
        let y = GaussianRational::from_str(t).unwrap();
        for (z, o_re, o_im) in [
            ComplexFloat::ln_beta_gaussian_rational_prec(x.clone(), y.clone(), prec_re, prec_im),
            ComplexFloat::ln_beta_gaussian_rational_prec_ref(&x, &y, prec_re, prec_im),
        ] {
            assert!(z.is_valid());
            assert_eq!(ComparableComplexFloatRef(&z).to_string(), out);
            assert_eq!(o_re, o_re_out);
            assert_eq!(o_im, o_im_out);
        }
    };
    test("-2/3+i/5", "1/3+i/7", 1, 1, "1.0#1-1.0#1i", Less, Greater);
    test(
        "-2/3+i/5",
        "1/3+i/7",
        10,
        5,
        "1.1855#10-1.06#5i",
        Less,
        Greater,
    );
    test(
        "-2/3+i/5",
        "1/3+i/7",
        53,
        80,
        "1.1859812824315235#53-1.0880752109614024216398632#80i",
        Less,
        Less,
    );
    test("5/2-i/3", "-7/3+4i", 1, 1, "-4.0#1-4.0#1i", Less, Greater);
    test(
        "5/2-i/3",
        "-7/3+4i",
        10,
        5,
        "-3.9648#10-4.75#5i",
        Less,
        Less,
    );
    test(
        "5/2-i/3",
        "-7/3+4i",
        53,
        80,
        "-3.9643327064448814#53-4.6372055224453087797737358#80i",
        Less,
        Less,
    );
    test("0", "1/3+i", 10, 5, "NaN+NaN*i", Equal, Equal);
    test("1/3+i", "-2", 10, 5, "NaN+NaN*i", Equal, Equal);
    test("1/3", "2/5", 10, 5, "1.5605#10", Greater, Equal);
    test("1/3", "-4/3", 10, 5, "-Infinity+NaN*i", Equal, Equal);
    test("4", "1", 10, 5, "-1.3867#10", Less, Equal);
    test(
        "1/3+i/7",
        "-7/3-i/7",
        10,
        5,
        "-Infinity+NaN*i",
        Equal,
        Equal,
    );
    test("1/3+i", "1", 10, 5, "-0.052673#10-1.25#5i", Greater, Less);
    test("3/5+4i/5", "1", 10, 5, "-0.938#5i", Equal, Less);
    test("i/7", "3", 10, 5, "1.9336#10-1.81#5i", Greater, Less);
    test(
        "1/3+2i/3",
        "2",
        20,
        20,
        "-0.10536051#20-1.5707970#20i",
        Greater,
        Less,
    );
    test(
        "-1/2+i/3",
        "2",
        20,
        20,
        "1.0185699#20-3.1415939#20i",
        Greater,
        Less,
    );
    test("1/3+i/7", "1/3-i/7", 20, 20, "1.4767838#20", Less, Equal);
}

#[test]
#[should_panic]
fn ln_beta_gaussian_rational_prec_round_fail_1() {
    let x = GaussianRational::from_str("-2/3+i/5").unwrap();
    let y = GaussianRational::from_str("1/3+i/7").unwrap();
    ComplexFloat::ln_beta_gaussian_rational_prec_round(x, y, 0, 10, Floor, Floor);
}

#[test]
#[should_panic]
fn ln_beta_gaussian_rational_prec_round_ref_fail_1() {
    let x = GaussianRational::from_str("-2/3+i/5").unwrap();
    let y = GaussianRational::from_str("1/3+i/7").unwrap();
    ComplexFloat::ln_beta_gaussian_rational_prec_round_ref(&x, &y, 0, 10, Floor, Floor);
}

#[test]
#[should_panic]
fn ln_beta_gaussian_rational_prec_round_fail_2() {
    let x = GaussianRational::from_str("-2/3+i/5").unwrap();
    let y = GaussianRational::from_str("1/3+i/7").unwrap();
    ComplexFloat::ln_beta_gaussian_rational_prec_round(x, y, 10, 0, Floor, Floor);
}

#[test]
#[should_panic]
fn ln_beta_gaussian_rational_prec_round_ref_fail_2() {
    let x = GaussianRational::from_str("-2/3+i/5").unwrap();
    let y = GaussianRational::from_str("1/3+i/7").unwrap();
    ComplexFloat::ln_beta_gaussian_rational_prec_round_ref(&x, &y, 10, 0, Floor, Floor);
}

#[test]
#[should_panic]
fn ln_beta_gaussian_rational_prec_round_fail_3() {
    let x = GaussianRational::from_str("-2/3+i/5").unwrap();
    let y = GaussianRational::from_str("1/3+i/7").unwrap();
    ComplexFloat::ln_beta_gaussian_rational_prec_round(x, y, 10, 10, Exact, Floor);
}

#[test]
#[should_panic]
fn ln_beta_gaussian_rational_prec_round_ref_fail_3() {
    let x = GaussianRational::from_str("-2/3+i/5").unwrap();
    let y = GaussianRational::from_str("1/3+i/7").unwrap();
    ComplexFloat::ln_beta_gaussian_rational_prec_round_ref(&x, &y, 10, 10, Exact, Floor);
}

#[test]
#[should_panic]
fn ln_beta_gaussian_rational_prec_round_fail_4() {
    let x = GaussianRational::from_str("-2/3+i/5").unwrap();
    let y = GaussianRational::from_str("1/3+i/7").unwrap();
    ComplexFloat::ln_beta_gaussian_rational_prec_round(x, y, 10, 10, Floor, Exact);
}

#[test]
#[should_panic]
fn ln_beta_gaussian_rational_prec_round_ref_fail_4() {
    let x = GaussianRational::from_str("-2/3+i/5").unwrap();
    let y = GaussianRational::from_str("1/3+i/7").unwrap();
    ComplexFloat::ln_beta_gaussian_rational_prec_round_ref(&x, &y, 10, 10, Floor, Exact);
}

#[test]
#[should_panic]
fn ln_beta_gaussian_rational_prec_fail_1() {
    let x = GaussianRational::from_str("-2/3+i/5").unwrap();
    let y = GaussianRational::from_str("1/3+i/7").unwrap();
    ComplexFloat::ln_beta_gaussian_rational_prec(x, y, 0, 10);
}

#[test]
#[should_panic]
fn ln_beta_gaussian_rational_prec_ref_fail_1() {
    let x = GaussianRational::from_str("-2/3+i/5").unwrap();
    let y = GaussianRational::from_str("1/3+i/7").unwrap();
    ComplexFloat::ln_beta_gaussian_rational_prec_ref(&x, &y, 0, 10);
}

#[test]
#[should_panic]
fn ln_beta_gaussian_rational_prec_fail_2() {
    let x = GaussianRational::from_str("-2/3+i/5").unwrap();
    let y = GaussianRational::from_str("1/3+i/7").unwrap();
    ComplexFloat::ln_beta_gaussian_rational_prec(x, y, 10, 0);
}

#[test]
#[should_panic]
fn ln_beta_gaussian_rational_prec_ref_fail_2() {
    let x = GaussianRational::from_str("-2/3+i/5").unwrap();
    let y = GaussianRational::from_str("1/3+i/7").unwrap();
    ComplexFloat::ln_beta_gaussian_rational_prec_ref(&x, &y, 10, 0);
}

#[allow(clippy::needless_pass_by_value)]
fn ln_beta_gaussian_rational_prec_round_helper(
    (x, y, prec_re, prec_im, rm_re, rm_im): (
        GaussianRational,
        GaussianRational,
        u64,
        u64,
        RoundingMode,
        RoundingMode,
    ),
) {
    let (z, o_re, o_im) = ComplexFloat::ln_beta_gaussian_rational_prec_round_ref(
        &x, &y, prec_re, prec_im, rm_re, rm_im,
    );
    assert!(z.is_valid());
    for (z_alt, o_re_alt, o_im_alt) in [
        ComplexFloat::ln_beta_gaussian_rational_prec_round(
            x.clone(),
            y.clone(),
            prec_re,
            prec_im,
            rm_re,
            rm_im,
        ),
        ComplexFloat::ln_beta_gaussian_rational_prec_round_ref(
            &x, &y, prec_re, prec_im, rm_re, rm_im,
        ),
    ] {
        assert_eq!(
            ComparableComplexFloatRef(&z_alt),
            ComparableComplexFloatRef(&z)
        );
        assert_eq!(o_re_alt, o_re);
        assert_eq!(o_im_alt, o_im);
    }
    // - the function is symmetric
    let (z_alt, o_re_alt, o_im_alt) = ComplexFloat::ln_beta_gaussian_rational_prec_round_ref(
        &y, &x, prec_re, prec_im, rm_re, rm_im,
    );
    assert_eq!(
        ComparableComplexFloatRef(&z_alt),
        ComparableComplexFloatRef(&z)
    );
    assert_eq!(o_re_alt, o_re);
    assert_eq!(o_im_alt, o_im);
    if !z.real.is_nan()
        && !z.imaginary.is_nan()
        && x.imaginary() != 0u32
        && y.imaginary() != 0u32
        && x.imaginary() != -y.imaginary()
    {
        // - ln B(conj(x), conj(y)) = conj(ln B(x, y)), except on the branch cuts
        let (z_alt, o_re_alt, o_im_alt) = ComplexFloat::ln_beta_gaussian_rational_prec_round(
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
    if !z.real.is_nan() && x.imaginary() == 0u32 && y.imaginary() == 0u32 {
        // - agrees with the real function
        let (w, _, o) = Float::ln_abs_beta_rational_prec_round(x.real(), y.real(), prec_re, rm_re);
        assert_eq!(z.real, w);
        assert_eq!(o_re, o);
    }
    // - agrees with `ComplexBigExponentFloat`, which never overflows or underflows
    {
        let (z_alt, o_re_alt, o_im_alt) =
            ComplexBigExponentFloat::ln_beta_gaussian_rational_prec_round_ref(
                &x, &y, prec_re, prec_im, rm_re, rm_im,
            );
        for (w, w_alt, o, o_alt) in
            [(&z.real, z_alt.real, o_re, o_re_alt), (&z.imaginary, z_alt.imaginary, o_im, o_im_alt)]
        {
            if w.is_nan() {
                assert!(w_alt.is_nan());
            } else if w_alt
                .get_exponent()
                .is_none_or(|e| *e >= Float::MIN_EXPONENT && *e <= Float::MAX_EXPONENT)
            {
                assert_eq!(w_alt, BigExponentFloat::from(w));
                assert_eq!(o_alt, o);
            } else {
                // The part overflows or underflows.
                assert!(
                    o != Equal
                        && (w.is_infinite()
                            || *w == 0u32
                            || w.get_exponent().unwrap().unsigned_abs()
                                == Float::MAX_EXPONENT.unsigned_abs())
                );
            }
        }
    }
}

#[test]
fn ln_beta_gaussian_rational_prec_round_properties() {
    gaussian_rational_pair_ln_beta_part_precs_and_rms_gen()
        .test_properties(ln_beta_gaussian_rational_prec_round_helper);
}

#[test]
fn ln_beta_gaussian_rational_prec_properties() {
    gaussian_rational_pair_power_part_precs_gen().test_properties(|(x, y, prec_re, prec_im)| {
        let (z, o_re, o_im) = ComplexFloat::ln_beta_gaussian_rational_prec_round_ref(
            &x, &y, prec_re, prec_im, Nearest, Nearest,
        );
        for (z_alt, o_re_alt, o_im_alt) in [
            ComplexFloat::ln_beta_gaussian_rational_prec(x.clone(), y.clone(), prec_re, prec_im),
            ComplexFloat::ln_beta_gaussian_rational_prec_ref(&x, &y, prec_re, prec_im),
        ] {
            assert_eq!(
                ComparableComplexFloatRef(&z_alt),
                ComparableComplexFloatRef(&z)
            );
            assert_eq!(o_re_alt, o_re);
            assert_eq!(o_im_alt, o_im);
        }
    });
}
