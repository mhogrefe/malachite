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
    gaussian_rational_pair_beta_part_precs_and_rms_gen, gaussian_rational_pair_power_part_precs_gen,
};
use malachite_float::{
    BigExponentFloat, ComparableComplexFloatRef, ComplexBigExponentFloat, ComplexFloat, Float,
};
use malachite_q::gaussian_rational::GaussianRational;
use std::cmp::Ordering::{self, *};

#[test]
fn test_beta_gaussian_rational_prec_round() {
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
        let (z, o_re, o_im) = ComplexFloat::beta_gaussian_rational_prec_round_ref(
            &x, &y, prec_re, prec_im, rm_re, rm_im,
        );
        oracle_row!(
            "azurite",
            "az_complex_float",
            "ComplexFloat::beta_gaussian_rational_prec_round_ref({}, {}, {prec_re}, {prec_im}, {rm_re}, {rm_im}) = ({:#x}, {o_re:?}, {o_im:?})",
            x,
            y,
            ComparableComplexFloatRef(&z)
        );
        assert!(z.is_valid());
        assert_eq!((o_re, o_im), (o_re_out, o_im_out));
        for (z, o_re, o_im) in [
            ComplexFloat::beta_gaussian_rational_prec_round(
                x.clone(),
                y.clone(),
                prec_re,
                prec_im,
                rm_re,
                rm_im,
            ),
            ComplexFloat::beta_gaussian_rational_prec_round_ref(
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
        "1.0#1-2.0#1i",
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
        "2.0#1-4.0#1i",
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
        "1.0#1-4.0#1i",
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
        "2.0#1-2.0#1i",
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
        "2.0#1-2.0#1i",
        Greater,
        Greater,
    );
    test(
        "-2/3+i/5",
        "1/3+i/7",
        10,
        5,
        Floor,
        Ceiling,
        "1.5195#10-2.88#5i",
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
        "1.5215#10-3.00#5i",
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
        "1.5195#10-3.00#5i",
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
        "1.5215#10-2.88#5i",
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
        "1.5195#10-2.88#5i",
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
        "1.5197141817145132#53-2.8998062057794716162812168#80i",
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
        "1.5197141817145134#53-2.8998062057794716162812201#80i",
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
        "1.5197141817145132#53-2.8998062057794716162812201#80i",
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
        "1.5197141817145134#53-2.8998062057794716162812168#80i",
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
        "1.5197141817145132#53-2.8998062057794716162812201#80i",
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
        "-0.0020#1+0.031#1i",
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
        "-0.00098#1+0.016#1i",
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
        "-0.00098#1+0.031#1i",
        Greater,
        Greater,
    );
    test(
        "5/2-i/3",
        "-7/3+4i",
        1,
        1,
        Up,
        Down,
        "-0.0020#1+0.016#1i",
        Less,
        Less,
    );
    test(
        "5/2-i/3",
        "-7/3+4i",
        1,
        1,
        Nearest,
        Nearest,
        "-0.00098#1+0.016#1i",
        Greater,
        Less,
    );
    test(
        "5/2-i/3",
        "-7/3+4i",
        10,
        5,
        Floor,
        Ceiling,
        "-0.0014267#10+0.0195#5i",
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
        "-0.0014248#10+0.0186#5i",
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
        "-0.0014248#10+0.0195#5i",
        Greater,
        Greater,
    );
    test(
        "5/2-i/3",
        "-7/3+4i",
        10,
        5,
        Up,
        Down,
        "-0.0014267#10+0.0186#5i",
        Less,
        Less,
    );
    test(
        "5/2-i/3",
        "-7/3+4i",
        10,
        5,
        Nearest,
        Nearest,
        "-0.0014248#10+0.0186#5i",
        Greater,
        Less,
    );
    test(
        "5/2-i/3",
        "-7/3+4i",
        53,
        80,
        Floor,
        Ceiling,
        "-0.0014256904981627791#53+0.018927078654603225708728092#80i",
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
        "-0.0014256904981627789#53+0.018927078654603225708728066#80i",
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
        "-0.0014256904981627789#53+0.018927078654603225708728092#80i",
        Greater,
        Greater,
    );
    test(
        "5/2-i/3",
        "-7/3+4i",
        53,
        80,
        Up,
        Down,
        "-0.0014256904981627791#53+0.018927078654603225708728066#80i",
        Less,
        Less,
    );
    test(
        "5/2-i/3",
        "-7/3+4i",
        53,
        80,
        Nearest,
        Nearest,
        "-0.0014256904981627791#53+0.018927078654603225708728092#80i",
        Less,
        Greater,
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
        "4.7578#10",
        Less,
        Equal,
    );
    test("1/3", "-4/3", 10, 5, Exact, Exact, "0.0", Equal, Equal);
    test("4", "1", 10, 5, Exact, Exact, "0.25000#10", Equal, Equal);
    // - a + b is a nonpositive integer
    test(
        "1/3+i/7", "-7/3-i/7", 10, 5, Exact, Exact, "0.0", Equal, Equal,
    );
    // - b is a positive integer
    test(
        "1/3+i",
        "1",
        10,
        5,
        Nearest,
        Floor,
        "0.29980#10-0.906#5i",
        Less,
        Less,
    );
    test(
        "3/5+4i/5",
        "1",
        10,
        5,
        Nearest,
        Floor,
        "0.59961#10-0.812#5i",
        Less,
        Less,
    );
    test(
        "i/7",
        "3",
        10,
        5,
        Nearest,
        Floor,
        "-1.4629#10-7.00#5i",
        Less,
        Less,
    );
    test(
        "1/3+2i/3",
        "2",
        20,
        20,
        Exact,
        Nearest,
        "-0.89999962#20i",
        Equal,
        Greater,
    );
    test(
        "-1/2+i/3",
        "2",
        20,
        20,
        Nearest,
        Exact,
        "-2.7692299#20",
        Greater,
        Equal,
    );
    // - a part is 0 because of a symmetry
    test(
        "1/3+i/7",
        "1/3-i/7",
        20,
        20,
        Nearest,
        Exact,
        "4.3788452#20",
        Greater,
        Equal,
    );
    test(
        "4+i/3",
        "-3-i/3",
        20,
        20,
        Exact,
        Nearest,
        "-2.5145493#20i",
        Equal,
        Less,
    );
    test(
        "-32+i/3",
        "65",
        20,
        20,
        Exact,
        Nearest,
        "-4.6240005e18#20i",
        Equal,
        Less,
    );
    // - a and b are large
    test(
        "1000000000000000000000000000000/3+1000000000000000000000000000000i/3",
        "2000000000000000000000000000000/7+2000000000000000000000000000000i/7",
        20,
        20,
        Nearest,
        Floor,
        "-0.0",
        Greater,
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
        "3.0000000#20-1.3355467e-39#20i",
        Greater,
        Less,
    );
    test(
        "1+i/1000000000000000000000000000000000000000",
        "2-i/3000000000000000000000000000000000000001",
        20,
        20,
        Nearest,
        Floor,
        "0.50000000#20-6.6666704e-40#20i",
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
        "0.00039642770#20-0.00031614071#20i",
        Greater,
        Less,
    );
}

// A part of the result is 0 only because of a rational factor. The rows are not recorded for
// Azurite, which returns NaN for them.
#[test]
fn test_beta_gaussian_rational_zero_part() {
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
            ComplexFloat::beta_gaussian_rational_prec_round(
                x.clone(),
                y.clone(),
                prec_re,
                prec_im,
                rm_re,
                rm_im,
            ),
            ComplexFloat::beta_gaussian_rational_prec_round_ref(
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
        Exact,
        Nearest,
        "-0.67211723#20i",
        Equal,
        Less,
    );
    test(
        "i",
        "4-i",
        20,
        20,
        Nearest,
        Exact,
        "-0.45338154#20",
        Greater,
        Equal,
    );
}

#[test]
fn test_beta_gaussian_rational_prec() {
    let test =
        |s, t, prec_re: u64, prec_im: u64, out: &str, o_re_out: Ordering, o_im_out: Ordering| {
            let x = GaussianRational::from_str(s).unwrap();
            let y = GaussianRational::from_str(t).unwrap();
            for (z, o_re, o_im) in [
                ComplexFloat::beta_gaussian_rational_prec(x.clone(), y.clone(), prec_re, prec_im),
                ComplexFloat::beta_gaussian_rational_prec_ref(&x, &y, prec_re, prec_im),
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
        "2.0#1-2.0#1i",
        Greater,
        Greater,
    );
    test(
        "-2/3+i/5",
        "1/3+i/7",
        10,
        5,
        "1.5195#10-2.88#5i",
        Less,
        Greater,
    );
    test(
        "-2/3+i/5",
        "1/3+i/7",
        53,
        80,
        "1.5197141817145132#53-2.8998062057794716162812201#80i",
        Less,
        Less,
    );
    test(
        "5/2-i/3",
        "-7/3+4i",
        1,
        1,
        "-0.00098#1+0.016#1i",
        Greater,
        Less,
    );
    test(
        "5/2-i/3",
        "-7/3+4i",
        10,
        5,
        "-0.0014248#10+0.0186#5i",
        Greater,
        Less,
    );
    test(
        "5/2-i/3",
        "-7/3+4i",
        53,
        80,
        "-0.0014256904981627791#53+0.018927078654603225708728092#80i",
        Less,
        Greater,
    );
    test("0", "1/3+i", 10, 5, "NaN+NaN*i", Equal, Equal);
    test("1/3+i", "-2", 10, 5, "NaN+NaN*i", Equal, Equal);
    test("1/3", "2/5", 10, 5, "4.7578#10", Less, Equal);
    test("1/3", "-4/3", 10, 5, "0.0", Equal, Equal);
    test("4", "1", 10, 5, "0.25000#10", Equal, Equal);
    test("1/3+i/7", "-7/3-i/7", 10, 5, "0.0", Equal, Equal);
    test("1/3+i", "1", 10, 5, "0.29980#10-0.906#5i", Less, Less);
    test("3/5+4i/5", "1", 10, 5, "0.59961#10-0.812#5i", Less, Less);
    test("i/7", "3", 10, 5, "-1.4629#10-6.75#5i", Less, Greater);
    test("1/3+2i/3", "2", 20, 20, "-0.89999962#20i", Equal, Greater);
    test("-1/2+i/3", "2", 20, 20, "-2.7692299#20", Greater, Equal);
    test("1/3+i/7", "1/3-i/7", 20, 20, "4.3788452#20", Greater, Equal);
}

#[test]
#[should_panic]
fn beta_gaussian_rational_prec_round_fail_1() {
    let x = GaussianRational::from_str("-2/3+i/5").unwrap();
    let y = GaussianRational::from_str("1/3+i/7").unwrap();
    ComplexFloat::beta_gaussian_rational_prec_round(x, y, 0, 10, Floor, Floor);
}

#[test]
#[should_panic]
fn beta_gaussian_rational_prec_round_ref_fail_1() {
    let x = GaussianRational::from_str("-2/3+i/5").unwrap();
    let y = GaussianRational::from_str("1/3+i/7").unwrap();
    ComplexFloat::beta_gaussian_rational_prec_round_ref(&x, &y, 0, 10, Floor, Floor);
}

#[test]
#[should_panic]
fn beta_gaussian_rational_prec_round_fail_2() {
    let x = GaussianRational::from_str("-2/3+i/5").unwrap();
    let y = GaussianRational::from_str("1/3+i/7").unwrap();
    ComplexFloat::beta_gaussian_rational_prec_round(x, y, 10, 0, Floor, Floor);
}

#[test]
#[should_panic]
fn beta_gaussian_rational_prec_round_ref_fail_2() {
    let x = GaussianRational::from_str("-2/3+i/5").unwrap();
    let y = GaussianRational::from_str("1/3+i/7").unwrap();
    ComplexFloat::beta_gaussian_rational_prec_round_ref(&x, &y, 10, 0, Floor, Floor);
}

#[test]
#[should_panic]
fn beta_gaussian_rational_prec_round_fail_3() {
    let x = GaussianRational::from_str("-2/3+i/5").unwrap();
    let y = GaussianRational::from_str("1/3+i/7").unwrap();
    ComplexFloat::beta_gaussian_rational_prec_round(x, y, 10, 10, Exact, Floor);
}

#[test]
#[should_panic]
fn beta_gaussian_rational_prec_round_ref_fail_3() {
    let x = GaussianRational::from_str("-2/3+i/5").unwrap();
    let y = GaussianRational::from_str("1/3+i/7").unwrap();
    ComplexFloat::beta_gaussian_rational_prec_round_ref(&x, &y, 10, 10, Exact, Floor);
}

#[test]
#[should_panic]
fn beta_gaussian_rational_prec_round_fail_4() {
    let x = GaussianRational::from_str("-2/3+i/5").unwrap();
    let y = GaussianRational::from_str("1/3+i/7").unwrap();
    ComplexFloat::beta_gaussian_rational_prec_round(x, y, 10, 10, Floor, Exact);
}

#[test]
#[should_panic]
fn beta_gaussian_rational_prec_round_ref_fail_4() {
    let x = GaussianRational::from_str("-2/3+i/5").unwrap();
    let y = GaussianRational::from_str("1/3+i/7").unwrap();
    ComplexFloat::beta_gaussian_rational_prec_round_ref(&x, &y, 10, 10, Floor, Exact);
}

#[test]
#[should_panic]
fn beta_gaussian_rational_prec_fail_1() {
    let x = GaussianRational::from_str("-2/3+i/5").unwrap();
    let y = GaussianRational::from_str("1/3+i/7").unwrap();
    ComplexFloat::beta_gaussian_rational_prec(x, y, 0, 10);
}

#[test]
#[should_panic]
fn beta_gaussian_rational_prec_ref_fail_1() {
    let x = GaussianRational::from_str("-2/3+i/5").unwrap();
    let y = GaussianRational::from_str("1/3+i/7").unwrap();
    ComplexFloat::beta_gaussian_rational_prec_ref(&x, &y, 0, 10);
}

#[test]
#[should_panic]
fn beta_gaussian_rational_prec_fail_2() {
    let x = GaussianRational::from_str("-2/3+i/5").unwrap();
    let y = GaussianRational::from_str("1/3+i/7").unwrap();
    ComplexFloat::beta_gaussian_rational_prec(x, y, 10, 0);
}

#[test]
#[should_panic]
fn beta_gaussian_rational_prec_ref_fail_2() {
    let x = GaussianRational::from_str("-2/3+i/5").unwrap();
    let y = GaussianRational::from_str("1/3+i/7").unwrap();
    ComplexFloat::beta_gaussian_rational_prec_ref(&x, &y, 10, 0);
}

#[allow(clippy::needless_pass_by_value)]
fn beta_gaussian_rational_prec_round_helper(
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
        ComplexFloat::beta_gaussian_rational_prec_round_ref(&x, &y, prec_re, prec_im, rm_re, rm_im);
    assert!(z.is_valid());
    for (z_alt, o_re_alt, o_im_alt) in [
        ComplexFloat::beta_gaussian_rational_prec_round(
            x.clone(),
            y.clone(),
            prec_re,
            prec_im,
            rm_re,
            rm_im,
        ),
        ComplexFloat::beta_gaussian_rational_prec_round_ref(&x, &y, prec_re, prec_im, rm_re, rm_im),
    ] {
        assert_eq!(
            ComparableComplexFloatRef(&z_alt),
            ComparableComplexFloatRef(&z)
        );
        assert_eq!(o_re_alt, o_re);
        assert_eq!(o_im_alt, o_im);
    }
    // - B(y, x) = B(x, y)
    let (z_alt, o_re_alt, o_im_alt) =
        ComplexFloat::beta_gaussian_rational_prec_round_ref(&y, &x, prec_re, prec_im, rm_re, rm_im);
    assert_eq!(
        ComparableComplexFloatRef(&z_alt),
        ComparableComplexFloatRef(&z)
    );
    assert_eq!(o_re_alt, o_re);
    assert_eq!(o_im_alt, o_im);
    if !z.real.is_nan() {
        // - B(conj(x), conj(y)) = conj(B(x, y))
        let (z_alt, o_re_alt, o_im_alt) = ComplexFloat::beta_gaussian_rational_prec_round(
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
        let (w, o) = Float::beta_rational_prec_round(x.real(), y.real(), prec_re, rm_re);
        assert_eq!(z.real, w);
        assert_eq!(o_re, o);
        assert_eq!(z.imaginary, 0u32);
        assert_eq!(o_im, Equal);
    }
    // - agrees with `ComplexBigExponentFloat`, which never overflows or underflows
    {
        let (z_alt, o_re_alt, o_im_alt) =
            ComplexBigExponentFloat::beta_gaussian_rational_prec_round_ref(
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
fn beta_gaussian_rational_prec_round_properties() {
    gaussian_rational_pair_beta_part_precs_and_rms_gen()
        .test_properties(beta_gaussian_rational_prec_round_helper);
}

#[test]
fn beta_gaussian_rational_prec_properties() {
    gaussian_rational_pair_power_part_precs_gen().test_properties(|(x, y, prec_re, prec_im)| {
        let (z, o_re, o_im) = ComplexFloat::beta_gaussian_rational_prec_round_ref(
            &x, &y, prec_re, prec_im, Nearest, Nearest,
        );
        for (z_alt, o_re_alt, o_im_alt) in [
            ComplexFloat::beta_gaussian_rational_prec(x.clone(), y.clone(), prec_re, prec_im),
            ComplexFloat::beta_gaussian_rational_prec_ref(&x, &y, prec_re, prec_im),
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
