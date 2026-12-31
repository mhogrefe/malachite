// Copyright © 2026 Mikhail Hogrefe
//
// This file is part of Malachite.
//
// Malachite is free software: you can redistribute it and/or modify it under the terms of the GNU
// Lesser General Public License (LGPL) as published by the Free Software Foundation; either version
// 3 of the License, or (at your option) any later version. See <https://www.gnu.org/licenses/>.

use core::str::FromStr;
use malachite_base::oracle_row;
use malachite_base::rounding_modes::RoundingMode::{self, *};
use malachite_float::ComplexBigExponentFloat;
use malachite_float::big_exponent_float::ComparableBigExponentFloatRef;
use malachite_float::test_util::generators::{
    gaussian_rational_pair_ln_beta_part_precs_and_rms_gen,
    gaussian_rational_pair_power_part_precs_gen,
};
use malachite_q::gaussian_rational::GaussianRational;
use std::cmp::Ordering::{self, *};

#[test]
fn test_ln_abs_beta_gaussian_rational_prec_round() {
    let test = |s, t, prec: u64, rm: RoundingMode, out: &str, o_out: Ordering| {
        let x = GaussianRational::from_str(s).unwrap();
        let y = GaussianRational::from_str(t).unwrap();
        let (z, o) =
            ComplexBigExponentFloat::ln_abs_beta_gaussian_rational_prec_round_ref(&x, &y, prec, rm);
        oracle_row!(
            "azurite",
            "az_complex_big_exponent_float",
            "ComplexBigExponentFloat::ln_abs_beta_gaussian_rational_prec_round_ref({}, {}, {prec}, {rm}) = ({:#x}, {o:?})",
            x,
            y,
            z
        );
        assert!(z.is_valid());
        assert_eq!(o, o_out);
        for (z, o) in [
            ComplexBigExponentFloat::ln_abs_beta_gaussian_rational_prec_round(
                x.clone(),
                y.clone(),
                prec,
                rm,
            ),
            ComplexBigExponentFloat::ln_abs_beta_gaussian_rational_prec_round_ref(&x, &y, prec, rm),
        ] {
            assert!(z.is_valid());
            assert_eq!(z.to_string(), out);
            assert_eq!(o, o_out);
        }
    };
    test("-2/3+i/5", "1/3+i/7", 1, Floor, "1.0", Less);
    test("-2/3+i/5", "1/3+i/7", 1, Ceiling, "2.0", Greater);
    test("-2/3+i/5", "1/3+i/7", 1, Down, "1.0", Less);
    test("-2/3+i/5", "1/3+i/7", 1, Up, "2.0", Greater);
    test("-2/3+i/5", "1/3+i/7", 1, Nearest, "1.0", Less);
    test("-2/3+i/5", "1/3+i/7", 10, Floor, "1.1855", Less);
    test("-2/3+i/5", "1/3+i/7", 10, Ceiling, "1.19", Greater);
    test("-2/3+i/5", "1/3+i/7", 10, Down, "1.1855", Less);
    test("-2/3+i/5", "1/3+i/7", 10, Up, "1.19", Greater);
    test("-2/3+i/5", "1/3+i/7", 10, Nearest, "1.1855", Less);
    test("-2/3+i/5", "1/3+i/7", 53, Floor, "1.185981282431523", Less);
    test(
        "-2/3+i/5",
        "1/3+i/7",
        53,
        Ceiling,
        "1.1859812824315237",
        Greater,
    );
    test("-2/3+i/5", "1/3+i/7", 53, Down, "1.185981282431523", Less);
    test("-2/3+i/5", "1/3+i/7", 53, Up, "1.1859812824315237", Greater);
    test(
        "-2/3+i/5",
        "1/3+i/7",
        53,
        Nearest,
        "1.185981282431523",
        Less,
    );
    test("5/2-i/3", "-7/3+4i", 1, Floor, "-4.0", Less);
    test("5/2-i/3", "-7/3+4i", 1, Ceiling, "-2.0", Greater);
    test("5/2-i/3", "-7/3+4i", 1, Down, "-2.0", Greater);
    test("5/2-i/3", "-7/3+4i", 1, Up, "-4.0", Less);
    test("5/2-i/3", "-7/3+4i", 1, Nearest, "-4.0", Less);
    test("5/2-i/3", "-7/3+4i", 10, Floor, "-3.9648", Less);
    test("5/2-i/3", "-7/3+4i", 10, Ceiling, "-3.961", Greater);
    test("5/2-i/3", "-7/3+4i", 10, Down, "-3.961", Greater);
    test("5/2-i/3", "-7/3+4i", 10, Up, "-3.9648", Less);
    test("5/2-i/3", "-7/3+4i", 10, Nearest, "-3.9648", Less);
    test("5/2-i/3", "-7/3+4i", 53, Floor, "-3.9643327064448814", Less);
    test(
        "5/2-i/3",
        "-7/3+4i",
        53,
        Ceiling,
        "-3.9643327064448810",
        Greater,
    );
    test(
        "5/2-i/3",
        "-7/3+4i",
        53,
        Down,
        "-3.9643327064448810",
        Greater,
    );
    test("5/2-i/3", "-7/3+4i", 53, Up, "-3.9643327064448814", Less);
    test(
        "5/2-i/3",
        "-7/3+4i",
        53,
        Nearest,
        "-3.9643327064448814",
        Less,
    );
    test("0", "1/3+i", 10, Nearest, "NaN", Equal);
    test("1/3+i", "-2", 10, Nearest, "NaN", Equal);
    test("1/3", "2/5", 10, Nearest, "1.5605", Greater);
    test("1/3", "-4/3", 10, Exact, "-Infinity", Equal);
    test("1/3+i/7", "-7/3-i/7", 10, Exact, "-Infinity", Equal);
    test("1/3+i", "1", 10, Nearest, "-0.052673", Greater);
    test("3/5+4i/5", "1", 10, Nearest, "0.0", Equal);
    test("i/7", "3", 10, Nearest, "1.934", Greater);
    test("1/3+i/7", "1/3-i/7", 20, Nearest, "1.476784", Less);
    test(
        "1000000000000000000000000000000/3+1000000000000000000000000000000i/3",
        "2000000000000000000000000000000/7+2000000000000000000000000000000i/7",
        20,
        Nearest,
        "-4.2725796e29",
        Less,
    );
    test(
        "1+i/1000000000000000000000000000000000000000",
        "1/3",
        20,
        Nearest,
        "1.0986118",
        Less,
    );
    test(
        "1+i/1000000000000000000000000000000000000000",
        "2-i/3000000000000000000000000000000000000001",
        20,
        Nearest,
        "-0.69314671",
        Greater,
    );
    test(
        "2/7+3i",
        "5/7-9000000000000000000000000000000000000001i/3000000000000000000000000000000000000000",
        20,
        Nearest,
        "-7.586899",
        Greater,
    );
    test("7/3-2i/3", "1/3+2i/3", 20, Nearest, "-0.39732313", Less);
    test("i", "4-i", 20, Nearest, "-0.79102039", Greater);
    test("1", "3/5+4i/5", 1, Floor, "0.0", Equal);
    test("1", "3/5+4i/5", 1, Nearest, "0.0", Equal);
    test("1", "3/5+4i/5", 20, Floor, "0.0", Equal);
    test("1", "3/5+4i/5", 20, Nearest, "0.0", Equal);
    test("2", "-1/2+i", 1, Floor, "-0.25", Less);
    test("2", "-1/2+i", 1, Nearest, "-0.25", Less);
    test("2", "-1/2+i", 20, Floor, "-0.2231436", Less);
    test("2", "-1/2+i", 20, Nearest, "-0.2231436", Less);
    test(
        "1/3+i/1000000000000000000",
        "4/3-i/1000000000000000000",
        1,
        Floor,
        "0.50",
        Less,
    );
    test(
        "1/3+i/1000000000000000000",
        "4/3-i/1000000000000000000",
        1,
        Nearest,
        "1.0",
        Greater,
    );
    test(
        "1/3+i/1000000000000000000",
        "4/3-i/1000000000000000000",
        20,
        Floor,
        "0.97454357",
        Less,
    );
    test(
        "1/3+i/1000000000000000000",
        "4/3-i/1000000000000000000",
        20,
        Nearest,
        "0.97454357",
        Less,
    );
}

#[test]
fn test_ln_abs_beta_gaussian_rational_prec() {
    let test = |s, t, prec: u64, out: &str, o_out: Ordering| {
        let x = GaussianRational::from_str(s).unwrap();
        let y = GaussianRational::from_str(t).unwrap();
        for (z, o) in [
            ComplexBigExponentFloat::ln_abs_beta_gaussian_rational_prec(x.clone(), y.clone(), prec),
            ComplexBigExponentFloat::ln_abs_beta_gaussian_rational_prec_ref(&x, &y, prec),
        ] {
            assert!(z.is_valid());
            assert_eq!(z.to_string(), out);
            assert_eq!(o, o_out);
        }
    };
    test("-2/3+i/5", "1/3+i/7", 1, "1.0", Less);
    test("-2/3+i/5", "1/3+i/7", 10, "1.1855", Less);
    test("-2/3+i/5", "1/3+i/7", 53, "1.185981282431523", Less);
    test("5/2-i/3", "-7/3+4i", 1, "-4.0", Less);
    test("5/2-i/3", "-7/3+4i", 10, "-3.9648", Less);
    test("5/2-i/3", "-7/3+4i", 53, "-3.9643327064448814", Less);
    test("0", "1/3+i", 10, "NaN", Equal);
    test("1/3+i", "-2", 10, "NaN", Equal);
    test("1/3", "2/5", 10, "1.5605", Greater);
    test("1/3", "-4/3", 10, "-Infinity", Equal);
    test("4", "1", 10, "-1.387", Less);
    test("1/3+i/7", "-7/3-i/7", 10, "-Infinity", Equal);
    test("1/3+i", "1", 10, "-0.052673", Greater);
    test("3/5+4i/5", "1", 10, "0.0", Equal);
    test("i/7", "3", 10, "1.934", Greater);
    test("1/3+2i/3", "2", 20, "-0.1053605", Greater);
    test("-1/2+i/3", "2", 20, "1.018570", Greater);
    test("1/3+i/7", "1/3-i/7", 20, "1.476784", Less);
}

#[test]
#[should_panic]
fn ln_abs_beta_gaussian_rational_prec_round_fail_1() {
    let x = GaussianRational::from_str("-2/3+i/5").unwrap();
    let y = GaussianRational::from_str("1/3+i/7").unwrap();
    ComplexBigExponentFloat::ln_abs_beta_gaussian_rational_prec_round(x, y, 0, Floor);
}

#[test]
#[should_panic]
fn ln_abs_beta_gaussian_rational_prec_round_ref_fail_1() {
    let x = GaussianRational::from_str("-2/3+i/5").unwrap();
    let y = GaussianRational::from_str("1/3+i/7").unwrap();
    ComplexBigExponentFloat::ln_abs_beta_gaussian_rational_prec_round_ref(&x, &y, 0, Floor);
}

#[test]
#[should_panic]
fn ln_abs_beta_gaussian_rational_prec_round_fail_2() {
    let x = GaussianRational::from_str("-2/3+i/5").unwrap();
    let y = GaussianRational::from_str("1/3+i/7").unwrap();
    ComplexBigExponentFloat::ln_abs_beta_gaussian_rational_prec_round(x, y, 10, Exact);
}

#[test]
#[should_panic]
fn ln_abs_beta_gaussian_rational_prec_round_ref_fail_2() {
    let x = GaussianRational::from_str("-2/3+i/5").unwrap();
    let y = GaussianRational::from_str("1/3+i/7").unwrap();
    ComplexBigExponentFloat::ln_abs_beta_gaussian_rational_prec_round_ref(&x, &y, 10, Exact);
}

#[test]
#[should_panic]
fn ln_abs_beta_gaussian_rational_prec_fail() {
    let x = GaussianRational::from_str("-2/3+i/5").unwrap();
    let y = GaussianRational::from_str("1/3+i/7").unwrap();
    ComplexBigExponentFloat::ln_abs_beta_gaussian_rational_prec(x, y, 0);
}

#[test]
#[should_panic]
fn ln_abs_beta_gaussian_rational_prec_ref_fail() {
    let x = GaussianRational::from_str("-2/3+i/5").unwrap();
    let y = GaussianRational::from_str("1/3+i/7").unwrap();
    ComplexBigExponentFloat::ln_abs_beta_gaussian_rational_prec_ref(&x, &y, 0);
}

#[test]
fn ln_abs_beta_gaussian_rational_prec_round_properties() {
    gaussian_rational_pair_ln_beta_part_precs_and_rms_gen().test_properties(
        |(x, y, prec, prec_im, rm, _)| {
            let (z, o) = ComplexBigExponentFloat::ln_abs_beta_gaussian_rational_prec_round_ref(
                &x, &y, prec, rm,
            );
            assert!(z.is_valid());
            for (z_alt, o_alt) in [
                ComplexBigExponentFloat::ln_abs_beta_gaussian_rational_prec_round(
                    x.clone(),
                    y.clone(),
                    prec,
                    rm,
                ),
                ComplexBigExponentFloat::ln_abs_beta_gaussian_rational_prec_round_ref(
                    &x, &y, prec, rm,
                ),
            ] {
                assert_eq!(
                    ComparableBigExponentFloatRef(&z_alt),
                    ComparableBigExponentFloatRef(&z)
                );
                assert_eq!(o_alt, o);
            }
            // - this is the real part of the logarithm
            let (w, o_alt, _) = ComplexBigExponentFloat::ln_beta_gaussian_rational_prec_round_ref(
                &x, &y, prec, prec_im, rm, Nearest,
            );
            assert_eq!(
                ComparableBigExponentFloatRef(&w.real),
                ComparableBigExponentFloatRef(&z)
            );
            assert_eq!(o_alt, o);
        },
    );
}

#[test]
fn ln_abs_beta_gaussian_rational_prec_properties() {
    gaussian_rational_pair_power_part_precs_gen().test_properties(|(x, y, prec, _)| {
        let (z, o) = ComplexBigExponentFloat::ln_abs_beta_gaussian_rational_prec_round_ref(
            &x, &y, prec, Nearest,
        );
        for (z_alt, o_alt) in [
            ComplexBigExponentFloat::ln_abs_beta_gaussian_rational_prec(x.clone(), y.clone(), prec),
            ComplexBigExponentFloat::ln_abs_beta_gaussian_rational_prec_ref(&x, &y, prec),
        ] {
            assert_eq!(
                ComparableBigExponentFloatRef(&z_alt),
                ComparableBigExponentFloatRef(&z)
            );
            assert_eq!(o_alt, o);
        }
    });
}
