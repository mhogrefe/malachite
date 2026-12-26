// Copyright © 2026 Mikhail Hogrefe
//
// This file is part of Malachite.
//
// Malachite is free software: you can redistribute it and/or modify it under the terms of the GNU
// Lesser General Public License (LGPL) as published by the Free Software Foundation; either version
// 3 of the License, or (at your option) any later version. See <https://www.gnu.org/licenses/>.

use core::str::FromStr;
use malachite_base::num::arithmetic::traits::{Average, AverageAssign};
use malachite_base::rounding_modes::RoundingMode::*;
use malachite_float::ComplexBigExponentFloat;
use malachite_float::complex_big_exponent_float::ComparableComplexBigExponentFloatRef;
use malachite_float::test_util::big_exponent_float::big_exponent_float_exponent_is_small;
use malachite_float::test_util::generators::{
    complex_big_exponent_float_gen, complex_big_exponent_float_pair_gen_var_1,
    complex_big_exponent_float_pair_part_precs_and_rms_gen_var_1,
    complex_big_exponent_float_pair_part_precs_gen,
};
use malachite_q::gaussian_rational::GaussianRational;
use std::cmp::Ordering::{self, *};

#[test]
fn test_average() {
    let test = |s, t, out: &str| {
        let x = ComplexBigExponentFloat::from_str(s).unwrap();
        let y = ComplexBigExponentFloat::from_str(t).unwrap();
        for z in [
            x.clone().average(y.clone()),
            x.clone().average(&y),
            (&x).average(y.clone()),
            (&x).average(&y),
        ] {
            assert!(z.is_valid());
            assert_eq!(z.to_string(), out);
        }
        let mut z = x.clone();
        z.average_assign(y.clone());
        assert!(z.is_valid());
        assert_eq!(z.to_string(), out);
        let mut z = x;
        z.average_assign(&y);
        assert!(z.is_valid());
        assert_eq!(z.to_string(), out);
    };
    test("0.0", "0.0", "0.0");
    test("1.5-2.0i", "0.5+3.0i", "1.0+0.50i");
    test("1.5-2.0i", "1.5-2.0i", "1.5-2.0i");
    test("1.5-2.0i", "-1.5+2.0i", "0.0");
    test("Infinity+1.0i", "-Infinity+1.0i", "NaN+1.0i");
    test("Infinity+1.0i", "Infinity-1.0i", "Infinity");
    test("NaN+1.0i", "1.0+2.0i", "NaN+1.5i");
    test("1.0+Infinity*i", "2.0+NaN*i", "1.5+NaN*i");
    test("1.0", "1.0i", "0.50+0.50i");
    test(
        "0.33333333-2.7182818i",
        "1.4142136+3.1415927i",
        "0.8737734631+0.211655453i",
    );
}

#[test]
fn test_average_prec_round() {
    let test = |s,
                t,
                prec_re: u64,
                prec_im: u64,
                rm_re,
                rm_im,
                out: &str,
                o_re_out: Ordering,
                o_im_out: Ordering| {
        let x = ComplexBigExponentFloat::from_str(s).unwrap();
        let y = ComplexBigExponentFloat::from_str(t).unwrap();
        for (z, o_re, o_im) in [
            x.clone()
                .average_prec_round(y.clone(), prec_re, prec_im, rm_re, rm_im),
            x.clone()
                .average_prec_round_val_ref(&y, prec_re, prec_im, rm_re, rm_im),
            x.average_prec_round_ref_val(y.clone(), prec_re, prec_im, rm_re, rm_im),
            x.average_prec_round_ref_ref(&y, prec_re, prec_im, rm_re, rm_im),
        ] {
            assert!(z.is_valid());
            assert_eq!(z.to_string(), out);
            assert_eq!((o_re, o_im), (o_re_out, o_im_out));
        }
        let mut z = x.clone();
        assert_eq!(
            z.average_prec_round_assign(y.clone(), prec_re, prec_im, rm_re, rm_im),
            (o_re_out, o_im_out)
        );
        assert!(z.is_valid());
        assert_eq!(z.to_string(), out);
        let mut z = x;
        assert_eq!(
            z.average_prec_round_assign_ref(&y, prec_re, prec_im, rm_re, rm_im),
            (o_re_out, o_im_out)
        );
        assert!(z.is_valid());
        assert_eq!(z.to_string(), out);
    };
    test(
        "0.33333333-2.7182818i",
        "1.4142136+3.1415927i",
        1,
        20,
        Floor,
        Ceiling,
        "0.50+0.2116556i",
        Less,
        Greater,
    );
    test(
        "0.33333333-2.7182818i",
        "1.4142136+3.1415927i",
        1,
        20,
        Ceiling,
        Down,
        "1.0+0.21165538i",
        Greater,
        Less,
    );
    test(
        "0.33333333-2.7182818i",
        "1.4142136+3.1415927i",
        1,
        20,
        Down,
        Up,
        "0.50+0.2116556i",
        Less,
        Greater,
    );
    test(
        "0.33333333-2.7182818i",
        "1.4142136+3.1415927i",
        1,
        20,
        Up,
        Nearest,
        "1.0+0.21165538i",
        Greater,
        Less,
    );
    test(
        "0.33333333-2.7182818i",
        "1.4142136+3.1415927i",
        1,
        20,
        Nearest,
        Floor,
        "1.0+0.21165538i",
        Greater,
        Less,
    );
    test(
        "0.33333333-2.7182818i",
        "1.4142136+3.1415927i",
        10,
        3,
        Floor,
        Ceiling,
        "0.8730+0.22i",
        Less,
        Greater,
    );
    test(
        "0.33333333-2.7182818i",
        "1.4142136+3.1415927i",
        10,
        3,
        Ceiling,
        Down,
        "0.87402+0.19i",
        Greater,
        Less,
    );
    test(
        "0.33333333-2.7182818i",
        "1.4142136+3.1415927i",
        10,
        3,
        Down,
        Up,
        "0.8730+0.22i",
        Less,
        Greater,
    );
    test(
        "0.33333333-2.7182818i",
        "1.4142136+3.1415927i",
        10,
        3,
        Up,
        Nearest,
        "0.87402+0.22i",
        Greater,
        Greater,
    );
    test(
        "0.33333333-2.7182818i",
        "1.4142136+3.1415927i",
        10,
        3,
        Nearest,
        Floor,
        "0.87402+0.19i",
        Greater,
        Less,
    );
    test(
        "1.5-2.0i",
        "0.5+3.0i",
        2,
        3,
        Exact,
        Exact,
        "1.0+0.50i",
        Equal,
        Equal,
    );
    test(
        "Infinity+1.0i",
        "-Infinity+0.75i",
        5,
        1,
        Exact,
        Floor,
        "NaN+0.50i",
        Equal,
        Less,
    );
}

#[test]
fn test_average_prec() {
    let test =
        |s, t, prec_re: u64, prec_im: u64, out: &str, o_re_out: Ordering, o_im_out: Ordering| {
            let x = ComplexBigExponentFloat::from_str(s).unwrap();
            let y = ComplexBigExponentFloat::from_str(t).unwrap();
            for (z, o_re, o_im) in [
                x.clone().average_prec(y.clone(), prec_re, prec_im),
                x.clone().average_prec_val_ref(&y, prec_re, prec_im),
                x.average_prec_ref_val(y.clone(), prec_re, prec_im),
                x.average_prec_ref_ref(&y, prec_re, prec_im),
            ] {
                assert!(z.is_valid());
                assert_eq!(z.to_string(), out);
                assert_eq!((o_re, o_im), (o_re_out, o_im_out));
            }
            let mut z = x.clone();
            assert_eq!(
                z.average_prec_assign(y.clone(), prec_re, prec_im),
                (o_re_out, o_im_out)
            );
            assert!(z.is_valid());
            assert_eq!(z.to_string(), out);
            let mut z = x;
            assert_eq!(
                z.average_prec_assign_ref(&y, prec_re, prec_im),
                (o_re_out, o_im_out)
            );
            assert!(z.is_valid());
            assert_eq!(z.to_string(), out);
        };
    test(
        "0.33333333-2.7182818i",
        "1.4142136+3.1415927i",
        1,
        20,
        "1.0+0.21165538i",
        Greater,
        Less,
    );
    test(
        "0.33333333-2.7182818i",
        "1.4142136+3.1415927i",
        10,
        3,
        "0.87402+0.22i",
        Greater,
        Greater,
    );
    test(
        "0.33333333-2.7182818i",
        "1.4142136+3.1415927i",
        100,
        1,
        "0.8737734631+0.25i",
        Equal,
        Greater,
    );
    test(
        "Infinity+1.0i",
        "-Infinity+0.75i",
        5,
        1,
        "NaN+1.0i",
        Equal,
        Greater,
    );
}

#[test]
#[should_panic]
fn average_prec_round_fail_1() {
    let x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    let y = ComplexBigExponentFloat::from_str("1.4142136+3.1415927i").unwrap();
    x.average_prec_round(y, 0, 5, Floor, Floor);
}

#[test]
#[should_panic]
fn average_prec_round_ref_ref_fail_1() {
    let x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    let y = ComplexBigExponentFloat::from_str("1.4142136+3.1415927i").unwrap();
    x.average_prec_round_ref_ref(&y, 0, 5, Floor, Floor);
}

#[test]
#[should_panic]
fn average_prec_round_assign_fail_1() {
    let mut x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    let y = ComplexBigExponentFloat::from_str("1.4142136+3.1415927i").unwrap();
    x.average_prec_round_assign(y, 0, 5, Floor, Floor);
}

#[test]
#[should_panic]
fn average_prec_round_fail_2() {
    let x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    let y = ComplexBigExponentFloat::from_str("1.4142136+3.1415927i").unwrap();
    x.average_prec_round(y, 5, 0, Floor, Floor);
}

#[test]
#[should_panic]
fn average_prec_round_ref_ref_fail_2() {
    let x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    let y = ComplexBigExponentFloat::from_str("1.4142136+3.1415927i").unwrap();
    x.average_prec_round_ref_ref(&y, 5, 0, Floor, Floor);
}

#[test]
#[should_panic]
fn average_prec_round_assign_fail_2() {
    let mut x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    let y = ComplexBigExponentFloat::from_str("1.4142136+3.1415927i").unwrap();
    x.average_prec_round_assign(y, 5, 0, Floor, Floor);
}

#[test]
#[should_panic]
fn average_prec_round_fail_3() {
    let x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    let y = ComplexBigExponentFloat::from_str("1.4142136+3.1415927i").unwrap();
    x.average_prec_round(y, 1, 100, Exact, Floor);
}

#[test]
#[should_panic]
fn average_prec_round_ref_ref_fail_3() {
    let x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    let y = ComplexBigExponentFloat::from_str("1.4142136+3.1415927i").unwrap();
    x.average_prec_round_ref_ref(&y, 1, 100, Exact, Floor);
}

#[test]
#[should_panic]
fn average_prec_round_assign_fail_3() {
    let mut x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    let y = ComplexBigExponentFloat::from_str("1.4142136+3.1415927i").unwrap();
    x.average_prec_round_assign(y, 1, 100, Exact, Floor);
}

#[test]
#[should_panic]
fn average_prec_round_fail_4() {
    let x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    let y = ComplexBigExponentFloat::from_str("1.4142136+3.1415927i").unwrap();
    x.average_prec_round(y, 100, 1, Floor, Exact);
}

#[test]
#[should_panic]
fn average_prec_round_ref_ref_fail_4() {
    let x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    let y = ComplexBigExponentFloat::from_str("1.4142136+3.1415927i").unwrap();
    x.average_prec_round_ref_ref(&y, 100, 1, Floor, Exact);
}

#[test]
#[should_panic]
fn average_prec_round_assign_fail_4() {
    let mut x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    let y = ComplexBigExponentFloat::from_str("1.4142136+3.1415927i").unwrap();
    x.average_prec_round_assign(y, 100, 1, Floor, Exact);
}

#[test]
#[should_panic]
fn average_prec_fail_1() {
    let x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    let y = ComplexBigExponentFloat::from_str("1.4142136+3.1415927i").unwrap();
    x.average_prec(y, 0, 5);
}

#[test]
#[should_panic]
fn average_prec_ref_ref_fail_1() {
    let x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    let y = ComplexBigExponentFloat::from_str("1.4142136+3.1415927i").unwrap();
    x.average_prec_ref_ref(&y, 0, 5);
}

#[test]
#[should_panic]
fn average_prec_assign_fail_1() {
    let mut x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    let y = ComplexBigExponentFloat::from_str("1.4142136+3.1415927i").unwrap();
    x.average_prec_assign(y, 0, 5);
}

#[test]
#[should_panic]
fn average_prec_fail_2() {
    let x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    let y = ComplexBigExponentFloat::from_str("1.4142136+3.1415927i").unwrap();
    x.average_prec(y, 5, 0);
}

#[test]
#[should_panic]
fn average_prec_ref_ref_fail_2() {
    let x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    let y = ComplexBigExponentFloat::from_str("1.4142136+3.1415927i").unwrap();
    x.average_prec_ref_ref(&y, 5, 0);
}

#[test]
#[should_panic]
fn average_prec_assign_fail_2() {
    let mut x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    let y = ComplexBigExponentFloat::from_str("1.4142136+3.1415927i").unwrap();
    x.average_prec_assign(y, 5, 0);
}

#[test]
fn average_prec_round_properties() {
    complex_big_exponent_float_pair_part_precs_and_rms_gen_var_1().test_properties(
        |(x, y, prec_re, prec_im, rm_re, rm_im)| {
            let (z, o_re, o_im) = x.average_prec_round_ref_ref(&y, prec_re, prec_im, rm_re, rm_im);
            let (w, p_re, p_im) =
                x.clone()
                    .average_prec_round(y.clone(), prec_re, prec_im, rm_re, rm_im);
            assert!(z.is_valid());
            assert_eq!(
                ComparableComplexBigExponentFloatRef(&z),
                ComparableComplexBigExponentFloatRef(&w)
            );
            assert_eq!((o_re, o_im), (p_re, p_im));
            let (w, p_re, p_im) = x
                .clone()
                .average_prec_round_val_ref(&y, prec_re, prec_im, rm_re, rm_im);
            assert!(z.is_valid());
            assert_eq!(
                ComparableComplexBigExponentFloatRef(&z),
                ComparableComplexBigExponentFloatRef(&w)
            );
            assert_eq!((o_re, o_im), (p_re, p_im));
            let (w, p_re, p_im) =
                x.average_prec_round_ref_val(y.clone(), prec_re, prec_im, rm_re, rm_im);
            assert!(z.is_valid());
            assert_eq!(
                ComparableComplexBigExponentFloatRef(&z),
                ComparableComplexBigExponentFloatRef(&w)
            );
            assert_eq!((o_re, o_im), (p_re, p_im));
            let mut w = x.clone();
            let os = w.average_prec_round_assign(y.clone(), prec_re, prec_im, rm_re, rm_im);
            assert!(w.is_valid());
            assert!(z.is_valid());
            assert_eq!(
                ComparableComplexBigExponentFloatRef(&z),
                ComparableComplexBigExponentFloatRef(&w)
            );
            assert_eq!((o_re, o_im), os);
            let mut w = x.clone();
            let os = w.average_prec_round_assign_ref(&y, prec_re, prec_im, rm_re, rm_im);
            assert!(w.is_valid());
            assert!(z.is_valid());
            assert_eq!(
                ComparableComplexBigExponentFloatRef(&z),
                ComparableComplexBigExponentFloatRef(&w)
            );
            assert_eq!((o_re, o_im), os);

            // - each part is the result for the parts
            let (real, p_re) = x.real.average_prec_round_ref_ref(&y.real, prec_re, rm_re);
            let (imaginary, p_im) =
                x.imaginary
                    .average_prec_round_ref_ref(&y.imaginary, prec_im, rm_im);
            let w = ComplexBigExponentFloat { real, imaginary };
            assert!(z.is_valid());
            assert_eq!(
                ComparableComplexBigExponentFloatRef(&z),
                ComparableComplexBigExponentFloatRef(&w)
            );
            assert_eq!((o_re, o_im), (p_re, p_im));
            // - averaging is commutative
            let (w, p_re, p_im) = y.average_prec_round_ref_ref(&x, prec_re, prec_im, rm_re, rm_im);
            assert!(z.is_valid());
            assert_eq!(
                ComparableComplexBigExponentFloatRef(&z),
                ComparableComplexBigExponentFloatRef(&w)
            );
            assert_eq!((o_re, o_im), (p_re, p_im));
            if rm_re == Nearest && rm_im == Nearest {
                let (w, p_re, p_im) = x.average_prec_ref_ref(&y, prec_re, prec_im);
                assert!(z.is_valid());
                assert_eq!(
                    ComparableComplexBigExponentFloatRef(&z),
                    ComparableComplexBigExponentFloatRef(&w)
                );
                assert_eq!((o_re, o_im), (p_re, p_im));
            }
            // - swapping the parts swaps the results
            let (w, p_re, p_im) = ComplexBigExponentFloat {
                real: x.imaginary.clone(),
                imaginary: x.real.clone(),
            }
            .average_prec_round(
                ComplexBigExponentFloat {
                    real: y.imaginary.clone(),
                    imaginary: y.real.clone(),
                },
                prec_im,
                prec_re,
                rm_im,
                rm_re,
            );
            assert_eq!((o_re, o_im), (p_im, p_re));
            assert_eq!(
                ComparableComplexBigExponentFloatRef(&z),
                ComparableComplexBigExponentFloatRef(
                    &(ComplexBigExponentFloat {
                        real: w.imaginary,
                        imaginary: w.real
                    })
                )
            );
            // The exact values are only computed for small exponents.
            if ![&x, &y].iter().all(|z| {
                big_exponent_float_exponent_is_small(&z.real)
                    && big_exponent_float_exponent_is_small(&z.imaginary)
            }) {
                return;
            }
            // - the average of two finite values, computed exactly and then rounded, except that a
            //   zero part
            // may have a different sign
            if let (Ok(p), Ok(q)) = (
                GaussianRational::try_from(&x),
                GaussianRational::try_from(&y),
            ) {
                let (w, p_re, p_im) = ComplexBigExponentFloat::from_gaussian_rational_prec_round(
                    (p + q) >> 1u32,
                    prec_re,
                    prec_im,
                    rm_re,
                    rm_im,
                );
                assert_eq!((o_re, o_im), (p_re, p_im));
                assert_eq!(z, w);
                assert_eq!(z.real.get_prec(), w.real.get_prec());
                assert_eq!(z.imaginary.get_prec(), w.imaginary.get_prec());
            }
        },
    );
}

#[test]
fn average_prec_properties() {
    complex_big_exponent_float_pair_part_precs_gen().test_properties(|(x, y, prec_re, prec_im)| {
        let (z, o_re, o_im) = x.average_prec_ref_ref(&y, prec_re, prec_im);
        let (w, p_re, p_im) = x.clone().average_prec(y.clone(), prec_re, prec_im);
        assert!(z.is_valid());
        assert_eq!(
            ComparableComplexBigExponentFloatRef(&z),
            ComparableComplexBigExponentFloatRef(&w)
        );
        assert_eq!((o_re, o_im), (p_re, p_im));
        let (w, p_re, p_im) = x.clone().average_prec_val_ref(&y, prec_re, prec_im);
        assert!(z.is_valid());
        assert_eq!(
            ComparableComplexBigExponentFloatRef(&z),
            ComparableComplexBigExponentFloatRef(&w)
        );
        assert_eq!((o_re, o_im), (p_re, p_im));
        let (w, p_re, p_im) = x.average_prec_ref_val(y.clone(), prec_re, prec_im);
        assert!(z.is_valid());
        assert_eq!(
            ComparableComplexBigExponentFloatRef(&z),
            ComparableComplexBigExponentFloatRef(&w)
        );
        assert_eq!((o_re, o_im), (p_re, p_im));
        let mut w = x.clone();
        let os = w.average_prec_assign(y.clone(), prec_re, prec_im);
        assert!(w.is_valid());
        assert!(z.is_valid());
        assert_eq!(
            ComparableComplexBigExponentFloatRef(&z),
            ComparableComplexBigExponentFloatRef(&w)
        );
        assert_eq!((o_re, o_im), os);
        let mut w = x.clone();
        let os = w.average_prec_assign_ref(&y, prec_re, prec_im);
        assert!(w.is_valid());
        assert!(z.is_valid());
        assert_eq!(
            ComparableComplexBigExponentFloatRef(&z),
            ComparableComplexBigExponentFloatRef(&w)
        );
        assert_eq!((o_re, o_im), os);

        // - each part is the result for the parts
        let (real, p_re) = x.real.average_prec_ref_ref(&y.real, prec_re);
        let (imaginary, p_im) = x.imaginary.average_prec_ref_ref(&y.imaginary, prec_im);
        let w = ComplexBigExponentFloat { real, imaginary };
        assert!(z.is_valid());
        assert_eq!(
            ComparableComplexBigExponentFloatRef(&z),
            ComparableComplexBigExponentFloatRef(&w)
        );
        assert_eq!((o_re, o_im), (p_re, p_im));
        // - averaging is commutative
        let (w, p_re, p_im) = y.average_prec_ref_ref(&x, prec_re, prec_im);
        assert!(z.is_valid());
        assert_eq!(
            ComparableComplexBigExponentFloatRef(&z),
            ComparableComplexBigExponentFloatRef(&w)
        );
        assert_eq!((o_re, o_im), (p_re, p_im));
        // The exact values are only computed for small exponents.
        if ![&x, &y].iter().all(|z| {
            big_exponent_float_exponent_is_small(&z.real)
                && big_exponent_float_exponent_is_small(&z.imaginary)
        }) {
            return;
        }
        // - the average of two finite values, computed exactly and then rounded, except that a zero
        //   part
        // may have a different sign
        if let (Ok(p), Ok(q)) = (
            GaussianRational::try_from(&x),
            GaussianRational::try_from(&y),
        ) {
            let (w, p_re, p_im) = ComplexBigExponentFloat::from_gaussian_rational_prec(
                (p + q) >> 1u32,
                prec_re,
                prec_im,
            );
            assert_eq!((o_re, o_im), (p_re, p_im));
            assert_eq!(z, w);
            assert_eq!(z.real.get_prec(), w.real.get_prec());
            assert_eq!(z.imaginary.get_prec(), w.imaginary.get_prec());
        }
    });
}

#[test]
fn average_properties() {
    complex_big_exponent_float_pair_gen_var_1().test_properties(|(x, y)| {
        let z = (&x).average(&y);
        assert!(z.is_valid());
        assert_eq!(
            ComparableComplexBigExponentFloatRef(&(x.clone().average(y.clone()))),
            ComparableComplexBigExponentFloatRef(&z)
        );
        assert_eq!(
            ComparableComplexBigExponentFloatRef(&(x.clone().average(&y))),
            ComparableComplexBigExponentFloatRef(&z)
        );
        assert_eq!(
            ComparableComplexBigExponentFloatRef(&((&x).average(y.clone()))),
            ComparableComplexBigExponentFloatRef(&z)
        );
        let mut w = x.clone();
        w.average_assign(y.clone());
        assert!(w.is_valid());
        assert_eq!(
            ComparableComplexBigExponentFloatRef(&w),
            ComparableComplexBigExponentFloatRef(&z)
        );
        let mut w = x.clone();
        w.average_assign(&y);
        assert!(w.is_valid());
        assert_eq!(
            ComparableComplexBigExponentFloatRef(&w),
            ComparableComplexBigExponentFloatRef(&z)
        );

        // - each part is the average of the parts
        let w = ComplexBigExponentFloat {
            real: (&x.real).average(&y.real),
            imaginary: (&x.imaginary).average(&y.imaginary),
        };
        assert_eq!(
            ComparableComplexBigExponentFloatRef(&w),
            ComparableComplexBigExponentFloatRef(&z)
        );
        assert_eq!(
            ComparableComplexBigExponentFloatRef(&z),
            ComparableComplexBigExponentFloatRef(&((&y).average(&x)))
        );
        // - the average is exact
        if let (Ok(p), Ok(q)) = (
            GaussianRational::try_from(&x),
            GaussianRational::try_from(&y),
        ) {
            assert_eq!(GaussianRational::try_from(&z).unwrap(), (p + q) >> 1u32);
        }
    });

    complex_big_exponent_float_gen().test_properties(|x| {
        let z = (&x).average(&-&x);
        for (p, q) in [(&x.real, &z.real), (&x.imaginary, &z.imaginary)] {
            if p.is_finite() {
                assert_eq!(*q, 0u32);
            } else {
                assert!(q.is_nan());
            }
        }
        // - the average of a number and itself
        assert_eq!(
            ComparableComplexBigExponentFloatRef(&((&x).average(&x))),
            ComparableComplexBigExponentFloatRef(&x)
        );
    });
}
