// Copyright © 2026 Mikhail Hogrefe
//
// This file is part of Malachite.
//
// Malachite is free software: you can redistribute it and/or modify it under the terms of the GNU
// Lesser General Public License (LGPL) as published by the Free Software Foundation; either version
// 3 of the License, or (at your option) any later version. See <https://www.gnu.org/licenses/>.

use core::str::FromStr;
use malachite_base::num::arithmetic::traits::SubMul;
use malachite_base::num::conversion::traits::{FromStringBase, ToStringBase};
use malachite_base::oracle_row;
use malachite_base::rounding_modes::RoundingMode::{self, *};
use malachite_float::ComplexBigExponentFloat;
use malachite_float::complex_big_exponent_float::ComparableComplexBigExponentFloatRef;
use malachite_float::test_util::big_exponent_float::big_exponent_float_exponent_is_small;
use malachite_float::test_util::generators::{
    complex_big_exponent_float_pair_gaussian_rational_part_precs_and_rms_gen_var_2,
    complex_big_exponent_float_pair_gaussian_rational_part_precs_gen,
};
use malachite_q::gaussian_rational::GaussianRational;
use std::cmp::Ordering::{self, *};

#[test]
fn test_sub_mul_gaussian_rational_prec_round() {
    let test = |x,
                y,
                z,
                prec_re: u64,
                prec_im: u64,
                rm_re,
                rm_im,
                out: &str,
                o_re_out: Ordering,
                o_im_out: Ordering| {
        let x = ComplexBigExponentFloat::from_str(x).unwrap();
        let y = ComplexBigExponentFloat::from_str(y).unwrap();
        let z = GaussianRational::from_str(z).unwrap();
        for (w, o_re, o_im) in [
            x.clone().sub_mul_gaussian_rational_prec_round(
                y.clone(),
                z.clone(),
                prec_re,
                prec_im,
                rm_re,
                rm_im,
            ),
            x.clone().sub_mul_gaussian_rational_prec_round_val_val_ref(
                y.clone(),
                &z,
                prec_re,
                prec_im,
                rm_re,
                rm_im,
            ),
            x.clone().sub_mul_gaussian_rational_prec_round_val_ref_val(
                &y,
                z.clone(),
                prec_re,
                prec_im,
                rm_re,
                rm_im,
            ),
            x.clone().sub_mul_gaussian_rational_prec_round_val_ref_ref(
                &y, &z, prec_re, prec_im, rm_re, rm_im,
            ),
            x.sub_mul_gaussian_rational_prec_round_ref_val_val(
                y.clone(),
                z.clone(),
                prec_re,
                prec_im,
                rm_re,
                rm_im,
            ),
            x.sub_mul_gaussian_rational_prec_round_ref_val_ref(
                y.clone(),
                &z,
                prec_re,
                prec_im,
                rm_re,
                rm_im,
            ),
            x.sub_mul_gaussian_rational_prec_round_ref_ref_val(
                &y,
                z.clone(),
                prec_re,
                prec_im,
                rm_re,
                rm_im,
            ),
            x.sub_mul_gaussian_rational_prec_round_ref_ref_ref(
                &y, &z, prec_re, prec_im, rm_re, rm_im,
            ),
        ] {
            assert!(w.is_valid());
            assert_eq!(w.to_string(), out);
            assert_eq!(o_re, o_re_out);
            assert_eq!(o_im, o_im_out);
        }
        let mut w = x.clone();
        let (o_re, o_im) = w.sub_mul_gaussian_rational_prec_round_assign(
            y.clone(),
            z.clone(),
            prec_re,
            prec_im,
            rm_re,
            rm_im,
        );
        assert!(w.is_valid());
        assert_eq!(w.to_string(), out);
        assert_eq!(o_re, o_re_out);
        assert_eq!(o_im, o_im_out);
        let mut w = x.clone();
        let (o_re, o_im) = w.sub_mul_gaussian_rational_prec_round_assign_val_ref(
            y.clone(),
            &z,
            prec_re,
            prec_im,
            rm_re,
            rm_im,
        );
        assert!(w.is_valid());
        assert_eq!(w.to_string(), out);
        assert_eq!(o_re, o_re_out);
        assert_eq!(o_im, o_im_out);
        let mut w = x.clone();
        let (o_re, o_im) = w.sub_mul_gaussian_rational_prec_round_assign_ref_val(
            &y,
            z.clone(),
            prec_re,
            prec_im,
            rm_re,
            rm_im,
        );
        assert!(w.is_valid());
        assert_eq!(w.to_string(), out);
        assert_eq!(o_re, o_re_out);
        assert_eq!(o_im, o_im_out);
        let mut w = x.clone();
        let (o_re, o_im) = w.sub_mul_gaussian_rational_prec_round_assign_ref_ref(
            &y, &z, prec_re, prec_im, rm_re, rm_im,
        );
        assert!(w.is_valid());
        assert_eq!(w.to_string(), out);
        assert_eq!(o_re, o_re_out);
        assert_eq!(o_im, o_im_out);
    };
    test(
        "0.33333333-2.7182818i",
        "1.4142136+3.1415927i",
        "-2/3+5i/7",
        1,
        1,
        Floor,
        Ceiling,
        "2.0-1.0i",
        Less,
        Greater,
    );
    test(
        "0.33333333-2.7182818i",
        "1.4142136+3.1415927i",
        "-2/3+5i/7",
        1,
        1,
        Ceiling,
        Floor,
        "4.0-2.0i",
        Greater,
        Less,
    );
    test(
        "0.33333333-2.7182818i",
        "1.4142136+3.1415927i",
        "-2/3+5i/7",
        1,
        1,
        Down,
        Up,
        "2.0-2.0i",
        Less,
        Less,
    );
    test(
        "0.33333333-2.7182818i",
        "1.4142136+3.1415927i",
        "-2/3+5i/7",
        1,
        1,
        Up,
        Down,
        "4.0-1.0i",
        Greater,
        Greater,
    );
    test(
        "0.33333333-2.7182818i",
        "1.4142136+3.1415927i",
        "-2/3+5i/7",
        1,
        1,
        Nearest,
        Nearest,
        "4.0-2.0i",
        Greater,
        Less,
    );
    test(
        "0.33333333-2.7182818i",
        "1.4142136+3.1415927i",
        "-2/3+5i/7",
        1,
        100,
        Floor,
        Ceiling,
        "2.0-1.6340392345473879859561011904754i",
        Less,
        Greater,
    );
    test(
        "0.33333333-2.7182818i",
        "1.4142136+3.1415927i",
        "-2/3+5i/7",
        1,
        100,
        Ceiling,
        Floor,
        "4.0-1.634039234547387985956101190477i",
        Greater,
        Less,
    );
    test(
        "0.33333333-2.7182818i",
        "1.4142136+3.1415927i",
        "-2/3+5i/7",
        1,
        100,
        Down,
        Up,
        "2.0-1.634039234547387985956101190477i",
        Less,
        Less,
    );
    test(
        "0.33333333-2.7182818i",
        "1.4142136+3.1415927i",
        "-2/3+5i/7",
        1,
        100,
        Up,
        Down,
        "4.0-1.6340392345473879859561011904754i",
        Greater,
        Greater,
    );
    test(
        "0.33333333-2.7182818i",
        "1.4142136+3.1415927i",
        "-2/3+5i/7",
        1,
        100,
        Nearest,
        Nearest,
        "4.0-1.634039234547387985956101190477i",
        Greater,
        Less,
    );
    test(
        "0.33333333-2.7182818i",
        "1.4142136+3.1415927i",
        "-2/3+5i/7",
        100,
        1,
        Floor,
        Ceiling,
        "3.52013718727089109874906994047-1.0i",
        Less,
        Greater,
    );
    test(
        "0.33333333-2.7182818i",
        "1.4142136+3.1415927i",
        "-2/3+5i/7",
        100,
        1,
        Ceiling,
        Floor,
        "3.5201371872708910987490699404769-2.0i",
        Greater,
        Less,
    );
    test(
        "0.33333333-2.7182818i",
        "1.4142136+3.1415927i",
        "-2/3+5i/7",
        100,
        1,
        Down,
        Up,
        "3.52013718727089109874906994047-2.0i",
        Less,
        Less,
    );
    test(
        "0.33333333-2.7182818i",
        "1.4142136+3.1415927i",
        "-2/3+5i/7",
        100,
        1,
        Up,
        Down,
        "3.5201371872708910987490699404769-1.0i",
        Greater,
        Greater,
    );
    test(
        "0.33333333-2.7182818i",
        "1.4142136+3.1415927i",
        "-2/3+5i/7",
        100,
        1,
        Nearest,
        Nearest,
        "3.5201371872708910987490699404769-2.0i",
        Greater,
        Less,
    );
    test(
        "0.33333333-2.7182818i",
        "1.4142136+3.1415927i",
        "-2/3+5i/7",
        20,
        53,
        Floor,
        Ceiling,
        "3.520134-1.6340392345473880i",
        Less,
        Greater,
    );
    test(
        "0.33333333-2.7182818i",
        "1.4142136+3.1415927i",
        "-2/3+5i/7",
        20,
        53,
        Ceiling,
        Floor,
        "3.5201378-1.6340392345473882i",
        Greater,
        Less,
    );
    test(
        "0.33333333-2.7182818i",
        "1.4142136+3.1415927i",
        "-2/3+5i/7",
        20,
        53,
        Down,
        Up,
        "3.520134-1.6340392345473882i",
        Less,
        Less,
    );
    test(
        "0.33333333-2.7182818i",
        "1.4142136+3.1415927i",
        "-2/3+5i/7",
        20,
        53,
        Up,
        Down,
        "3.5201378-1.6340392345473880i",
        Greater,
        Greater,
    );
    test(
        "0.33333333-2.7182818i",
        "1.4142136+3.1415927i",
        "-2/3+5i/7",
        20,
        53,
        Nearest,
        Nearest,
        "3.5201378-1.6340392345473880i",
        Greater,
        Greater,
    );
    test(
        "0.0", "0.0", "0", 10, 5, Nearest, Floor, "0.0", Equal, Equal,
    );
    test(
        "-0.0-0.0i",
        "0.0",
        "1",
        10,
        5,
        Nearest,
        Floor,
        "0.0",
        Equal,
        Equal,
    );
    test(
        "-0.0-0.0i",
        "1.0",
        "0",
        10,
        5,
        Nearest,
        Floor,
        "0.0",
        Equal,
        Equal,
    );
    test(
        "-0.0-0.0i",
        "-1.0-1.0i",
        "0",
        10,
        5,
        Nearest,
        Floor,
        "0.0",
        Equal,
        Equal,
    );
    test(
        "0.0", "-0.0", "1-i", 10, 5, Nearest, Floor, "0.0", Equal, Equal,
    );
    test(
        "-5.0+10.0i",
        "1.0+2.0i",
        "3+4i",
        10,
        5,
        Nearest,
        Floor,
        "0.0",
        Equal,
        Equal,
    );
    test(
        "5.0-10.0i",
        "1.0+2.0i",
        "3+4i",
        10,
        5,
        Nearest,
        Floor,
        "10.0-20.0i",
        Equal,
        Equal,
    );
    test(
        "-5.0+9.0i",
        "1.0+2.0i",
        "3+4i",
        10,
        5,
        Nearest,
        Floor,
        "-1.0i",
        Equal,
        Equal,
    );
    test(
        "-1.0-1.0i",
        "3.0",
        "1/3+i/3",
        10,
        5,
        Nearest,
        Floor,
        "-2.0-2.0i",
        Equal,
        Equal,
    );
    test(
        "1.0",
        "Infinity",
        "1+i",
        10,
        5,
        Nearest,
        Floor,
        "-Infinity-Infinity*i",
        Equal,
        Equal,
    );
    test(
        "1.0",
        "Infinity",
        "1/3",
        10,
        5,
        Nearest,
        Floor,
        "-Infinity+NaN*i",
        Equal,
        Equal,
    );
    test(
        "Infinity",
        "1.0",
        "i/3",
        10,
        5,
        Nearest,
        Floor,
        "Infinity-0.344i",
        Equal,
        Less,
    );
    test(
        "Infinity",
        "Infinity",
        "1/3+i",
        10,
        5,
        Nearest,
        Floor,
        "NaN-Infinity*i",
        Equal,
        Equal,
    );
    test(
        "-Infinity",
        "Infinity",
        "1/3+i",
        10,
        5,
        Nearest,
        Floor,
        "-Infinity-Infinity*i",
        Equal,
        Equal,
    );
    test(
        "NaN", "1.0", "1", 10, 5, Nearest, Floor, "NaN", Equal, Equal,
    );
    test(
        "1.0",
        "1.0+NaN*i",
        "1/3",
        10,
        5,
        Nearest,
        Floor,
        "NaN+NaN*i",
        Equal,
        Equal,
    );
    test(
        "1.0e-30",
        "1.0+1.0i",
        "1/3",
        10,
        5,
        Nearest,
        Floor,
        "-0.33350-0.344i",
        Less,
        Less,
    );
    test(
        "1.0",
        "1.0e-30",
        "1/3-i/7",
        10,
        5,
        Nearest,
        Floor,
        "1.0+1.42e-31i",
        Greater,
        Less,
    );
    test(
        "1.0e30",
        "-1.0-1.0i",
        "1/3",
        10,
        5,
        Nearest,
        Floor,
        "1.000e30+0.328i",
        Less,
        Less,
    );
    test(
        "0.0",
        "0.33333333-2.7182818i",
        "22/7-i/3",
        10,
        5,
        Nearest,
        Floor,
        "-0.1416+8.50i",
        Less,
        Less,
    );
    test(
        "0.33333333-2.7182818i",
        "1.0",
        "0",
        10,
        5,
        Nearest,
        Floor,
        "0.33350-2.75i",
        Greater,
        Less,
    );
    test(
        "0.33333333-2.7182818i",
        "0.0",
        "-2/3+5i/7",
        10,
        5,
        Nearest,
        Floor,
        "0.33350-2.75i",
        Greater,
        Less,
    );
    test(
        "0.33333333-2.7182818i",
        "1.0i",
        "1/1000000007",
        10,
        5,
        Nearest,
        Floor,
        "0.33350-2.75i",
        Greater,
        Less,
    );
    test(
        "0.0", "0.0", "0", 10, 5, Floor, Nearest, "0.0", Equal, Equal,
    );
    test(
        "-0.0-0.0i",
        "0.0",
        "1",
        10,
        5,
        Floor,
        Nearest,
        "0.0",
        Equal,
        Equal,
    );
    test(
        "-0.0-0.0i",
        "1.0",
        "0",
        10,
        5,
        Floor,
        Nearest,
        "0.0",
        Equal,
        Equal,
    );
    test(
        "-0.0-0.0i",
        "-1.0-1.0i",
        "0",
        10,
        5,
        Floor,
        Nearest,
        "0.0",
        Equal,
        Equal,
    );
    test(
        "0.0", "-0.0", "1-i", 10, 5, Floor, Nearest, "0.0", Equal, Equal,
    );
    test(
        "-5.0+10.0i",
        "1.0+2.0i",
        "3+4i",
        10,
        5,
        Floor,
        Nearest,
        "0.0",
        Equal,
        Equal,
    );
    test(
        "5.0-10.0i",
        "1.0+2.0i",
        "3+4i",
        10,
        5,
        Floor,
        Nearest,
        "10.0-20.0i",
        Equal,
        Equal,
    );
    test(
        "-5.0+9.0i",
        "1.0+2.0i",
        "3+4i",
        10,
        5,
        Floor,
        Nearest,
        "-1.0i",
        Equal,
        Equal,
    );
    test(
        "-1.0-1.0i",
        "3.0",
        "1/3+i/3",
        10,
        5,
        Floor,
        Nearest,
        "-2.0-2.0i",
        Equal,
        Equal,
    );
    test(
        "1.0",
        "Infinity",
        "1+i",
        10,
        5,
        Floor,
        Nearest,
        "-Infinity-Infinity*i",
        Equal,
        Equal,
    );
    test(
        "1.0",
        "Infinity",
        "1/3",
        10,
        5,
        Floor,
        Nearest,
        "-Infinity+NaN*i",
        Equal,
        Equal,
    );
    test(
        "Infinity",
        "1.0",
        "i/3",
        10,
        5,
        Floor,
        Nearest,
        "Infinity-0.328i",
        Equal,
        Greater,
    );
    test(
        "Infinity",
        "Infinity",
        "1/3+i",
        10,
        5,
        Floor,
        Nearest,
        "NaN-Infinity*i",
        Equal,
        Equal,
    );
    test(
        "-Infinity",
        "Infinity",
        "1/3+i",
        10,
        5,
        Floor,
        Nearest,
        "-Infinity-Infinity*i",
        Equal,
        Equal,
    );
    test(
        "NaN", "1.0", "1", 10, 5, Floor, Nearest, "NaN", Equal, Equal,
    );
    test(
        "1.0",
        "1.0+NaN*i",
        "1/3",
        10,
        5,
        Floor,
        Nearest,
        "NaN+NaN*i",
        Equal,
        Equal,
    );
    test(
        "1.0e-30",
        "1.0+1.0i",
        "1/3",
        10,
        5,
        Floor,
        Nearest,
        "-0.33350-0.328i",
        Less,
        Greater,
    );
    test(
        "1.0",
        "1.0e-30",
        "1/3-i/7",
        10,
        5,
        Floor,
        Nearest,
        "0.99902+1.42e-31i",
        Less,
        Less,
    );
    test(
        "1.0e30",
        "-1.0-1.0i",
        "1/3",
        10,
        5,
        Floor,
        Nearest,
        "1.000e30+0.328i",
        Less,
        Less,
    );
    test(
        "0.0",
        "0.33333333-2.7182818i",
        "22/7-i/3",
        10,
        5,
        Floor,
        Nearest,
        "-0.1416+8.50i",
        Less,
        Less,
    );
    test(
        "0.33333333-2.7182818i",
        "1.0",
        "0",
        10,
        5,
        Floor,
        Nearest,
        "0.3330-2.75i",
        Less,
        Less,
    );
    test(
        "0.33333333-2.7182818i",
        "0.0",
        "-2/3+5i/7",
        10,
        5,
        Floor,
        Nearest,
        "0.3330-2.75i",
        Less,
        Less,
    );
    test(
        "0.33333333-2.7182818i",
        "1.0i",
        "1/1000000007",
        10,
        5,
        Floor,
        Nearest,
        "0.3330-2.75i",
        Less,
        Less,
    );
    test(
        "1.0",
        "1.0+2.0i",
        "3+4i",
        3,
        4,
        Exact,
        Exact,
        "6.0-10.0i",
        Equal,
        Equal,
    );
    test(
        "1.0", "3.0+6.0i", "-1/3+i/3", 3, 4, Exact, Exact, "4.0+1.0i", Equal, Equal,
    );
}

#[test]
fn test_sub_mul_gaussian_rational_prec() {
    let test = |x,
                y,
                z,
                prec_re: u64,
                prec_im: u64,
                out: &str,
                o_re_out: Ordering,
                o_im_out: Ordering| {
        let x = ComplexBigExponentFloat::from_str(x).unwrap();
        let y = ComplexBigExponentFloat::from_str(y).unwrap();
        let z = GaussianRational::from_str(z).unwrap();
        for (w, o_re, o_im) in [
            x.clone()
                .sub_mul_gaussian_rational_prec(y.clone(), z.clone(), prec_re, prec_im),
            x.clone()
                .sub_mul_gaussian_rational_prec_val_val_ref(y.clone(), &z, prec_re, prec_im),
            x.clone()
                .sub_mul_gaussian_rational_prec_val_ref_val(&y, z.clone(), prec_re, prec_im),
            x.clone()
                .sub_mul_gaussian_rational_prec_val_ref_ref(&y, &z, prec_re, prec_im),
            x.sub_mul_gaussian_rational_prec_ref_val_val(y.clone(), z.clone(), prec_re, prec_im),
            x.sub_mul_gaussian_rational_prec_ref_val_ref(y.clone(), &z, prec_re, prec_im),
            x.sub_mul_gaussian_rational_prec_ref_ref_val(&y, z.clone(), prec_re, prec_im),
            x.sub_mul_gaussian_rational_prec_ref_ref_ref(&y, &z, prec_re, prec_im),
        ] {
            assert!(w.is_valid());
            assert_eq!(w.to_string(), out);
            assert_eq!(o_re, o_re_out);
            assert_eq!(o_im, o_im_out);
        }
        let mut w = x.clone();
        let (o_re, o_im) =
            w.sub_mul_gaussian_rational_prec_assign(y.clone(), z.clone(), prec_re, prec_im);
        assert!(w.is_valid());
        assert_eq!(w.to_string(), out);
        assert_eq!(o_re, o_re_out);
        assert_eq!(o_im, o_im_out);
        let mut w = x.clone();
        let (o_re, o_im) =
            w.sub_mul_gaussian_rational_prec_assign_val_ref(y.clone(), &z, prec_re, prec_im);
        assert!(w.is_valid());
        assert_eq!(w.to_string(), out);
        assert_eq!(o_re, o_re_out);
        assert_eq!(o_im, o_im_out);
        let mut w = x.clone();
        let (o_re, o_im) =
            w.sub_mul_gaussian_rational_prec_assign_ref_val(&y, z.clone(), prec_re, prec_im);
        assert!(w.is_valid());
        assert_eq!(w.to_string(), out);
        assert_eq!(o_re, o_re_out);
        assert_eq!(o_im, o_im_out);
        let mut w = x.clone();
        let (o_re, o_im) =
            w.sub_mul_gaussian_rational_prec_assign_ref_ref(&y, &z, prec_re, prec_im);
        assert!(w.is_valid());
        assert_eq!(w.to_string(), out);
        assert_eq!(o_re, o_re_out);
        assert_eq!(o_im, o_im_out);
    };
    test(
        "0.33333333-2.7182818i",
        "1.4142136+3.1415927i",
        "-2/3+5i/7",
        1,
        1,
        "4.0-2.0i",
        Greater,
        Less,
    );
    test(
        "0.33333333-2.7182818i",
        "1.4142136+3.1415927i",
        "-2/3+5i/7",
        1,
        100,
        "4.0-1.634039234547387985956101190477i",
        Greater,
        Less,
    );
    test(
        "0.33333333-2.7182818i",
        "1.4142136+3.1415927i",
        "-2/3+5i/7",
        100,
        1,
        "3.5201371872708910987490699404769-2.0i",
        Greater,
        Less,
    );
    test(
        "0.33333333-2.7182818i",
        "1.4142136+3.1415927i",
        "-2/3+5i/7",
        20,
        53,
        "3.5201378-1.6340392345473880i",
        Greater,
        Greater,
    );
    test("0.0", "0.0", "0", 10, 5, "0.0", Equal, Equal);
    test("-0.0-0.0i", "0.0", "1", 10, 5, "0.0", Equal, Equal);
    test("-0.0-0.0i", "1.0", "0", 10, 5, "0.0", Equal, Equal);
    test("-0.0-0.0i", "-1.0-1.0i", "0", 10, 5, "0.0", Equal, Equal);
    test("0.0", "-0.0", "1-i", 10, 5, "0.0", Equal, Equal);
    test("-5.0+10.0i", "1.0+2.0i", "3+4i", 10, 5, "0.0", Equal, Equal);
    test(
        "5.0-10.0i",
        "1.0+2.0i",
        "3+4i",
        10,
        5,
        "10.0-20.0i",
        Equal,
        Equal,
    );
    test(
        "-5.0+9.0i",
        "1.0+2.0i",
        "3+4i",
        10,
        5,
        "-1.0i",
        Equal,
        Equal,
    );
    test(
        "-1.0-1.0i",
        "3.0",
        "1/3+i/3",
        10,
        5,
        "-2.0-2.0i",
        Equal,
        Equal,
    );
    test(
        "1.0",
        "Infinity",
        "1+i",
        10,
        5,
        "-Infinity-Infinity*i",
        Equal,
        Equal,
    );
    test(
        "1.0",
        "Infinity",
        "1/3",
        10,
        5,
        "-Infinity+NaN*i",
        Equal,
        Equal,
    );
    test(
        "Infinity",
        "1.0",
        "i/3",
        10,
        5,
        "Infinity-0.328i",
        Equal,
        Greater,
    );
    test(
        "Infinity",
        "Infinity",
        "1/3+i",
        10,
        5,
        "NaN-Infinity*i",
        Equal,
        Equal,
    );
    test(
        "-Infinity",
        "Infinity",
        "1/3+i",
        10,
        5,
        "-Infinity-Infinity*i",
        Equal,
        Equal,
    );
    test("NaN", "1.0", "1", 10, 5, "NaN", Equal, Equal);
    test("1.0", "1.0+NaN*i", "1/3", 10, 5, "NaN+NaN*i", Equal, Equal);
    test(
        "1.0e-30",
        "1.0+1.0i",
        "1/3",
        10,
        5,
        "-0.33350-0.328i",
        Less,
        Greater,
    );
    test(
        "1.0",
        "1.0e-30",
        "1/3-i/7",
        10,
        5,
        "1.0+1.42e-31i",
        Greater,
        Less,
    );
    test(
        "1.0e30",
        "-1.0-1.0i",
        "1/3",
        10,
        5,
        "1.000e30+0.328i",
        Less,
        Less,
    );
    test(
        "0.0",
        "0.33333333-2.7182818i",
        "22/7-i/3",
        10,
        5,
        "-0.1416+8.50i",
        Less,
        Less,
    );
    test(
        "0.33333333-2.7182818i",
        "1.0",
        "0",
        10,
        5,
        "0.33350-2.75i",
        Greater,
        Less,
    );
    test(
        "0.33333333-2.7182818i",
        "0.0",
        "-2/3+5i/7",
        10,
        5,
        "0.33350-2.75i",
        Greater,
        Less,
    );
    test(
        "0.33333333-2.7182818i",
        "1.0i",
        "1/1000000007",
        10,
        5,
        "0.33350-2.75i",
        Greater,
        Less,
    );
}

#[test]
#[should_panic]
fn sub_mul_gaussian_rational_prec_round_fail_1() {
    let x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    let y = ComplexBigExponentFloat::from_str("1.4142136+3.1415927i").unwrap();
    let z = GaussianRational::from_str("-2/3+5i/7").unwrap();
    x.sub_mul_gaussian_rational_prec_round(y, z, 0, 10, Floor, Floor);
}

#[test]
#[should_panic]
fn sub_mul_gaussian_rational_prec_round_val_val_ref_fail_1() {
    let x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    let y = ComplexBigExponentFloat::from_str("1.4142136+3.1415927i").unwrap();
    let z = GaussianRational::from_str("-2/3+5i/7").unwrap();
    x.sub_mul_gaussian_rational_prec_round_val_val_ref(y, &z, 0, 10, Floor, Floor);
}

#[test]
#[should_panic]
fn sub_mul_gaussian_rational_prec_round_val_ref_val_fail_1() {
    let x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    let y = ComplexBigExponentFloat::from_str("1.4142136+3.1415927i").unwrap();
    let z = GaussianRational::from_str("-2/3+5i/7").unwrap();
    x.sub_mul_gaussian_rational_prec_round_val_ref_val(&y, z, 0, 10, Floor, Floor);
}

#[test]
#[should_panic]
fn sub_mul_gaussian_rational_prec_round_val_ref_ref_fail_1() {
    let x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    let y = ComplexBigExponentFloat::from_str("1.4142136+3.1415927i").unwrap();
    let z = GaussianRational::from_str("-2/3+5i/7").unwrap();
    x.sub_mul_gaussian_rational_prec_round_val_ref_ref(&y, &z, 0, 10, Floor, Floor);
}

#[test]
#[should_panic]
fn sub_mul_gaussian_rational_prec_round_ref_val_val_fail_1() {
    let x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    let y = ComplexBigExponentFloat::from_str("1.4142136+3.1415927i").unwrap();
    let z = GaussianRational::from_str("-2/3+5i/7").unwrap();
    x.sub_mul_gaussian_rational_prec_round_ref_val_val(y, z, 0, 10, Floor, Floor);
}

#[test]
#[should_panic]
fn sub_mul_gaussian_rational_prec_round_ref_val_ref_fail_1() {
    let x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    let y = ComplexBigExponentFloat::from_str("1.4142136+3.1415927i").unwrap();
    let z = GaussianRational::from_str("-2/3+5i/7").unwrap();
    x.sub_mul_gaussian_rational_prec_round_ref_val_ref(y, &z, 0, 10, Floor, Floor);
}

#[test]
#[should_panic]
fn sub_mul_gaussian_rational_prec_round_ref_ref_val_fail_1() {
    let x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    let y = ComplexBigExponentFloat::from_str("1.4142136+3.1415927i").unwrap();
    let z = GaussianRational::from_str("-2/3+5i/7").unwrap();
    x.sub_mul_gaussian_rational_prec_round_ref_ref_val(&y, z, 0, 10, Floor, Floor);
}

#[test]
#[should_panic]
fn sub_mul_gaussian_rational_prec_round_ref_ref_ref_fail_1() {
    let x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    let y = ComplexBigExponentFloat::from_str("1.4142136+3.1415927i").unwrap();
    let z = GaussianRational::from_str("-2/3+5i/7").unwrap();
    x.sub_mul_gaussian_rational_prec_round_ref_ref_ref(&y, &z, 0, 10, Floor, Floor);
}

#[test]
#[should_panic]
fn sub_mul_gaussian_rational_prec_round_assign_fail_1() {
    let mut x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    let y = ComplexBigExponentFloat::from_str("1.4142136+3.1415927i").unwrap();
    let z = GaussianRational::from_str("-2/3+5i/7").unwrap();
    x.sub_mul_gaussian_rational_prec_round_assign(y, z, 0, 10, Floor, Floor);
}

#[test]
#[should_panic]
fn sub_mul_gaussian_rational_prec_round_assign_val_ref_fail_1() {
    let mut x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    let y = ComplexBigExponentFloat::from_str("1.4142136+3.1415927i").unwrap();
    let z = GaussianRational::from_str("-2/3+5i/7").unwrap();
    x.sub_mul_gaussian_rational_prec_round_assign_val_ref(y, &z, 0, 10, Floor, Floor);
}

#[test]
#[should_panic]
fn sub_mul_gaussian_rational_prec_round_assign_ref_val_fail_1() {
    let mut x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    let y = ComplexBigExponentFloat::from_str("1.4142136+3.1415927i").unwrap();
    let z = GaussianRational::from_str("-2/3+5i/7").unwrap();
    x.sub_mul_gaussian_rational_prec_round_assign_ref_val(&y, z, 0, 10, Floor, Floor);
}

#[test]
#[should_panic]
fn sub_mul_gaussian_rational_prec_round_assign_ref_ref_fail_1() {
    let mut x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    let y = ComplexBigExponentFloat::from_str("1.4142136+3.1415927i").unwrap();
    let z = GaussianRational::from_str("-2/3+5i/7").unwrap();
    x.sub_mul_gaussian_rational_prec_round_assign_ref_ref(&y, &z, 0, 10, Floor, Floor);
}

#[test]
#[should_panic]
fn sub_mul_gaussian_rational_prec_round_fail_2() {
    let x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    let y = ComplexBigExponentFloat::from_str("1.4142136+3.1415927i").unwrap();
    let z = GaussianRational::from_str("-2/3+5i/7").unwrap();
    x.sub_mul_gaussian_rational_prec_round(y, z, 10, 0, Floor, Floor);
}

#[test]
#[should_panic]
fn sub_mul_gaussian_rational_prec_round_val_val_ref_fail_2() {
    let x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    let y = ComplexBigExponentFloat::from_str("1.4142136+3.1415927i").unwrap();
    let z = GaussianRational::from_str("-2/3+5i/7").unwrap();
    x.sub_mul_gaussian_rational_prec_round_val_val_ref(y, &z, 10, 0, Floor, Floor);
}

#[test]
#[should_panic]
fn sub_mul_gaussian_rational_prec_round_val_ref_val_fail_2() {
    let x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    let y = ComplexBigExponentFloat::from_str("1.4142136+3.1415927i").unwrap();
    let z = GaussianRational::from_str("-2/3+5i/7").unwrap();
    x.sub_mul_gaussian_rational_prec_round_val_ref_val(&y, z, 10, 0, Floor, Floor);
}

#[test]
#[should_panic]
fn sub_mul_gaussian_rational_prec_round_val_ref_ref_fail_2() {
    let x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    let y = ComplexBigExponentFloat::from_str("1.4142136+3.1415927i").unwrap();
    let z = GaussianRational::from_str("-2/3+5i/7").unwrap();
    x.sub_mul_gaussian_rational_prec_round_val_ref_ref(&y, &z, 10, 0, Floor, Floor);
}

#[test]
#[should_panic]
fn sub_mul_gaussian_rational_prec_round_ref_val_val_fail_2() {
    let x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    let y = ComplexBigExponentFloat::from_str("1.4142136+3.1415927i").unwrap();
    let z = GaussianRational::from_str("-2/3+5i/7").unwrap();
    x.sub_mul_gaussian_rational_prec_round_ref_val_val(y, z, 10, 0, Floor, Floor);
}

#[test]
#[should_panic]
fn sub_mul_gaussian_rational_prec_round_ref_val_ref_fail_2() {
    let x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    let y = ComplexBigExponentFloat::from_str("1.4142136+3.1415927i").unwrap();
    let z = GaussianRational::from_str("-2/3+5i/7").unwrap();
    x.sub_mul_gaussian_rational_prec_round_ref_val_ref(y, &z, 10, 0, Floor, Floor);
}

#[test]
#[should_panic]
fn sub_mul_gaussian_rational_prec_round_ref_ref_val_fail_2() {
    let x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    let y = ComplexBigExponentFloat::from_str("1.4142136+3.1415927i").unwrap();
    let z = GaussianRational::from_str("-2/3+5i/7").unwrap();
    x.sub_mul_gaussian_rational_prec_round_ref_ref_val(&y, z, 10, 0, Floor, Floor);
}

#[test]
#[should_panic]
fn sub_mul_gaussian_rational_prec_round_ref_ref_ref_fail_2() {
    let x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    let y = ComplexBigExponentFloat::from_str("1.4142136+3.1415927i").unwrap();
    let z = GaussianRational::from_str("-2/3+5i/7").unwrap();
    x.sub_mul_gaussian_rational_prec_round_ref_ref_ref(&y, &z, 10, 0, Floor, Floor);
}

#[test]
#[should_panic]
fn sub_mul_gaussian_rational_prec_round_assign_fail_2() {
    let mut x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    let y = ComplexBigExponentFloat::from_str("1.4142136+3.1415927i").unwrap();
    let z = GaussianRational::from_str("-2/3+5i/7").unwrap();
    x.sub_mul_gaussian_rational_prec_round_assign(y, z, 10, 0, Floor, Floor);
}

#[test]
#[should_panic]
fn sub_mul_gaussian_rational_prec_round_assign_val_ref_fail_2() {
    let mut x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    let y = ComplexBigExponentFloat::from_str("1.4142136+3.1415927i").unwrap();
    let z = GaussianRational::from_str("-2/3+5i/7").unwrap();
    x.sub_mul_gaussian_rational_prec_round_assign_val_ref(y, &z, 10, 0, Floor, Floor);
}

#[test]
#[should_panic]
fn sub_mul_gaussian_rational_prec_round_assign_ref_val_fail_2() {
    let mut x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    let y = ComplexBigExponentFloat::from_str("1.4142136+3.1415927i").unwrap();
    let z = GaussianRational::from_str("-2/3+5i/7").unwrap();
    x.sub_mul_gaussian_rational_prec_round_assign_ref_val(&y, z, 10, 0, Floor, Floor);
}

#[test]
#[should_panic]
fn sub_mul_gaussian_rational_prec_round_assign_ref_ref_fail_2() {
    let mut x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    let y = ComplexBigExponentFloat::from_str("1.4142136+3.1415927i").unwrap();
    let z = GaussianRational::from_str("-2/3+5i/7").unwrap();
    x.sub_mul_gaussian_rational_prec_round_assign_ref_ref(&y, &z, 10, 0, Floor, Floor);
}

#[test]
#[should_panic]
fn sub_mul_gaussian_rational_prec_round_fail_3() {
    let x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    let y = ComplexBigExponentFloat::from_str("1.4142136+3.1415927i").unwrap();
    let z = GaussianRational::from_str("-2/3+5i/7").unwrap();
    x.sub_mul_gaussian_rational_prec_round(y, z, 5, 5, Exact, Floor);
}

#[test]
#[should_panic]
fn sub_mul_gaussian_rational_prec_round_val_val_ref_fail_3() {
    let x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    let y = ComplexBigExponentFloat::from_str("1.4142136+3.1415927i").unwrap();
    let z = GaussianRational::from_str("-2/3+5i/7").unwrap();
    x.sub_mul_gaussian_rational_prec_round_val_val_ref(y, &z, 5, 5, Exact, Floor);
}

#[test]
#[should_panic]
fn sub_mul_gaussian_rational_prec_round_val_ref_val_fail_3() {
    let x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    let y = ComplexBigExponentFloat::from_str("1.4142136+3.1415927i").unwrap();
    let z = GaussianRational::from_str("-2/3+5i/7").unwrap();
    x.sub_mul_gaussian_rational_prec_round_val_ref_val(&y, z, 5, 5, Exact, Floor);
}

#[test]
#[should_panic]
fn sub_mul_gaussian_rational_prec_round_val_ref_ref_fail_3() {
    let x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    let y = ComplexBigExponentFloat::from_str("1.4142136+3.1415927i").unwrap();
    let z = GaussianRational::from_str("-2/3+5i/7").unwrap();
    x.sub_mul_gaussian_rational_prec_round_val_ref_ref(&y, &z, 5, 5, Exact, Floor);
}

#[test]
#[should_panic]
fn sub_mul_gaussian_rational_prec_round_ref_val_val_fail_3() {
    let x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    let y = ComplexBigExponentFloat::from_str("1.4142136+3.1415927i").unwrap();
    let z = GaussianRational::from_str("-2/3+5i/7").unwrap();
    x.sub_mul_gaussian_rational_prec_round_ref_val_val(y, z, 5, 5, Exact, Floor);
}

#[test]
#[should_panic]
fn sub_mul_gaussian_rational_prec_round_ref_val_ref_fail_3() {
    let x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    let y = ComplexBigExponentFloat::from_str("1.4142136+3.1415927i").unwrap();
    let z = GaussianRational::from_str("-2/3+5i/7").unwrap();
    x.sub_mul_gaussian_rational_prec_round_ref_val_ref(y, &z, 5, 5, Exact, Floor);
}

#[test]
#[should_panic]
fn sub_mul_gaussian_rational_prec_round_ref_ref_val_fail_3() {
    let x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    let y = ComplexBigExponentFloat::from_str("1.4142136+3.1415927i").unwrap();
    let z = GaussianRational::from_str("-2/3+5i/7").unwrap();
    x.sub_mul_gaussian_rational_prec_round_ref_ref_val(&y, z, 5, 5, Exact, Floor);
}

#[test]
#[should_panic]
fn sub_mul_gaussian_rational_prec_round_ref_ref_ref_fail_3() {
    let x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    let y = ComplexBigExponentFloat::from_str("1.4142136+3.1415927i").unwrap();
    let z = GaussianRational::from_str("-2/3+5i/7").unwrap();
    x.sub_mul_gaussian_rational_prec_round_ref_ref_ref(&y, &z, 5, 5, Exact, Floor);
}

#[test]
#[should_panic]
fn sub_mul_gaussian_rational_prec_round_assign_fail_3() {
    let mut x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    let y = ComplexBigExponentFloat::from_str("1.4142136+3.1415927i").unwrap();
    let z = GaussianRational::from_str("-2/3+5i/7").unwrap();
    x.sub_mul_gaussian_rational_prec_round_assign(y, z, 5, 5, Exact, Floor);
}

#[test]
#[should_panic]
fn sub_mul_gaussian_rational_prec_round_assign_val_ref_fail_3() {
    let mut x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    let y = ComplexBigExponentFloat::from_str("1.4142136+3.1415927i").unwrap();
    let z = GaussianRational::from_str("-2/3+5i/7").unwrap();
    x.sub_mul_gaussian_rational_prec_round_assign_val_ref(y, &z, 5, 5, Exact, Floor);
}

#[test]
#[should_panic]
fn sub_mul_gaussian_rational_prec_round_assign_ref_val_fail_3() {
    let mut x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    let y = ComplexBigExponentFloat::from_str("1.4142136+3.1415927i").unwrap();
    let z = GaussianRational::from_str("-2/3+5i/7").unwrap();
    x.sub_mul_gaussian_rational_prec_round_assign_ref_val(&y, z, 5, 5, Exact, Floor);
}

#[test]
#[should_panic]
fn sub_mul_gaussian_rational_prec_round_assign_ref_ref_fail_3() {
    let mut x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    let y = ComplexBigExponentFloat::from_str("1.4142136+3.1415927i").unwrap();
    let z = GaussianRational::from_str("-2/3+5i/7").unwrap();
    x.sub_mul_gaussian_rational_prec_round_assign_ref_ref(&y, &z, 5, 5, Exact, Floor);
}

#[test]
#[should_panic]
fn sub_mul_gaussian_rational_prec_round_fail_4() {
    let x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    let y = ComplexBigExponentFloat::from_str("1.4142136+3.1415927i").unwrap();
    let z = GaussianRational::from_str("-2/3+5i/7").unwrap();
    x.sub_mul_gaussian_rational_prec_round(y, z, 5, 5, Floor, Exact);
}

#[test]
#[should_panic]
fn sub_mul_gaussian_rational_prec_round_val_val_ref_fail_4() {
    let x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    let y = ComplexBigExponentFloat::from_str("1.4142136+3.1415927i").unwrap();
    let z = GaussianRational::from_str("-2/3+5i/7").unwrap();
    x.sub_mul_gaussian_rational_prec_round_val_val_ref(y, &z, 5, 5, Floor, Exact);
}

#[test]
#[should_panic]
fn sub_mul_gaussian_rational_prec_round_val_ref_val_fail_4() {
    let x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    let y = ComplexBigExponentFloat::from_str("1.4142136+3.1415927i").unwrap();
    let z = GaussianRational::from_str("-2/3+5i/7").unwrap();
    x.sub_mul_gaussian_rational_prec_round_val_ref_val(&y, z, 5, 5, Floor, Exact);
}

#[test]
#[should_panic]
fn sub_mul_gaussian_rational_prec_round_val_ref_ref_fail_4() {
    let x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    let y = ComplexBigExponentFloat::from_str("1.4142136+3.1415927i").unwrap();
    let z = GaussianRational::from_str("-2/3+5i/7").unwrap();
    x.sub_mul_gaussian_rational_prec_round_val_ref_ref(&y, &z, 5, 5, Floor, Exact);
}

#[test]
#[should_panic]
fn sub_mul_gaussian_rational_prec_round_ref_val_val_fail_4() {
    let x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    let y = ComplexBigExponentFloat::from_str("1.4142136+3.1415927i").unwrap();
    let z = GaussianRational::from_str("-2/3+5i/7").unwrap();
    x.sub_mul_gaussian_rational_prec_round_ref_val_val(y, z, 5, 5, Floor, Exact);
}

#[test]
#[should_panic]
fn sub_mul_gaussian_rational_prec_round_ref_val_ref_fail_4() {
    let x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    let y = ComplexBigExponentFloat::from_str("1.4142136+3.1415927i").unwrap();
    let z = GaussianRational::from_str("-2/3+5i/7").unwrap();
    x.sub_mul_gaussian_rational_prec_round_ref_val_ref(y, &z, 5, 5, Floor, Exact);
}

#[test]
#[should_panic]
fn sub_mul_gaussian_rational_prec_round_ref_ref_val_fail_4() {
    let x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    let y = ComplexBigExponentFloat::from_str("1.4142136+3.1415927i").unwrap();
    let z = GaussianRational::from_str("-2/3+5i/7").unwrap();
    x.sub_mul_gaussian_rational_prec_round_ref_ref_val(&y, z, 5, 5, Floor, Exact);
}

#[test]
#[should_panic]
fn sub_mul_gaussian_rational_prec_round_ref_ref_ref_fail_4() {
    let x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    let y = ComplexBigExponentFloat::from_str("1.4142136+3.1415927i").unwrap();
    let z = GaussianRational::from_str("-2/3+5i/7").unwrap();
    x.sub_mul_gaussian_rational_prec_round_ref_ref_ref(&y, &z, 5, 5, Floor, Exact);
}

#[test]
#[should_panic]
fn sub_mul_gaussian_rational_prec_round_assign_fail_4() {
    let mut x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    let y = ComplexBigExponentFloat::from_str("1.4142136+3.1415927i").unwrap();
    let z = GaussianRational::from_str("-2/3+5i/7").unwrap();
    x.sub_mul_gaussian_rational_prec_round_assign(y, z, 5, 5, Floor, Exact);
}

#[test]
#[should_panic]
fn sub_mul_gaussian_rational_prec_round_assign_val_ref_fail_4() {
    let mut x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    let y = ComplexBigExponentFloat::from_str("1.4142136+3.1415927i").unwrap();
    let z = GaussianRational::from_str("-2/3+5i/7").unwrap();
    x.sub_mul_gaussian_rational_prec_round_assign_val_ref(y, &z, 5, 5, Floor, Exact);
}

#[test]
#[should_panic]
fn sub_mul_gaussian_rational_prec_round_assign_ref_val_fail_4() {
    let mut x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    let y = ComplexBigExponentFloat::from_str("1.4142136+3.1415927i").unwrap();
    let z = GaussianRational::from_str("-2/3+5i/7").unwrap();
    x.sub_mul_gaussian_rational_prec_round_assign_ref_val(&y, z, 5, 5, Floor, Exact);
}

#[test]
#[should_panic]
fn sub_mul_gaussian_rational_prec_round_assign_ref_ref_fail_4() {
    let mut x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    let y = ComplexBigExponentFloat::from_str("1.4142136+3.1415927i").unwrap();
    let z = GaussianRational::from_str("-2/3+5i/7").unwrap();
    x.sub_mul_gaussian_rational_prec_round_assign_ref_ref(&y, &z, 5, 5, Floor, Exact);
}

#[test]
#[should_panic]
fn sub_mul_gaussian_rational_prec_fail_1() {
    let x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    let y = ComplexBigExponentFloat::from_str("1.4142136+3.1415927i").unwrap();
    let z = GaussianRational::from_str("-2/3+5i/7").unwrap();
    x.sub_mul_gaussian_rational_prec(y, z, 0, 10);
}

#[test]
#[should_panic]
fn sub_mul_gaussian_rational_prec_val_val_ref_fail_1() {
    let x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    let y = ComplexBigExponentFloat::from_str("1.4142136+3.1415927i").unwrap();
    let z = GaussianRational::from_str("-2/3+5i/7").unwrap();
    x.sub_mul_gaussian_rational_prec_val_val_ref(y, &z, 0, 10);
}

#[test]
#[should_panic]
fn sub_mul_gaussian_rational_prec_val_ref_val_fail_1() {
    let x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    let y = ComplexBigExponentFloat::from_str("1.4142136+3.1415927i").unwrap();
    let z = GaussianRational::from_str("-2/3+5i/7").unwrap();
    x.sub_mul_gaussian_rational_prec_val_ref_val(&y, z, 0, 10);
}

#[test]
#[should_panic]
fn sub_mul_gaussian_rational_prec_val_ref_ref_fail_1() {
    let x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    let y = ComplexBigExponentFloat::from_str("1.4142136+3.1415927i").unwrap();
    let z = GaussianRational::from_str("-2/3+5i/7").unwrap();
    x.sub_mul_gaussian_rational_prec_val_ref_ref(&y, &z, 0, 10);
}

#[test]
#[should_panic]
fn sub_mul_gaussian_rational_prec_ref_val_val_fail_1() {
    let x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    let y = ComplexBigExponentFloat::from_str("1.4142136+3.1415927i").unwrap();
    let z = GaussianRational::from_str("-2/3+5i/7").unwrap();
    x.sub_mul_gaussian_rational_prec_ref_val_val(y, z, 0, 10);
}

#[test]
#[should_panic]
fn sub_mul_gaussian_rational_prec_ref_val_ref_fail_1() {
    let x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    let y = ComplexBigExponentFloat::from_str("1.4142136+3.1415927i").unwrap();
    let z = GaussianRational::from_str("-2/3+5i/7").unwrap();
    x.sub_mul_gaussian_rational_prec_ref_val_ref(y, &z, 0, 10);
}

#[test]
#[should_panic]
fn sub_mul_gaussian_rational_prec_ref_ref_val_fail_1() {
    let x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    let y = ComplexBigExponentFloat::from_str("1.4142136+3.1415927i").unwrap();
    let z = GaussianRational::from_str("-2/3+5i/7").unwrap();
    x.sub_mul_gaussian_rational_prec_ref_ref_val(&y, z, 0, 10);
}

#[test]
#[should_panic]
fn sub_mul_gaussian_rational_prec_ref_ref_ref_fail_1() {
    let x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    let y = ComplexBigExponentFloat::from_str("1.4142136+3.1415927i").unwrap();
    let z = GaussianRational::from_str("-2/3+5i/7").unwrap();
    x.sub_mul_gaussian_rational_prec_ref_ref_ref(&y, &z, 0, 10);
}

#[test]
#[should_panic]
fn sub_mul_gaussian_rational_prec_assign_fail_1() {
    let mut x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    let y = ComplexBigExponentFloat::from_str("1.4142136+3.1415927i").unwrap();
    let z = GaussianRational::from_str("-2/3+5i/7").unwrap();
    x.sub_mul_gaussian_rational_prec_assign(y, z, 0, 10);
}

#[test]
#[should_panic]
fn sub_mul_gaussian_rational_prec_assign_val_ref_fail_1() {
    let mut x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    let y = ComplexBigExponentFloat::from_str("1.4142136+3.1415927i").unwrap();
    let z = GaussianRational::from_str("-2/3+5i/7").unwrap();
    x.sub_mul_gaussian_rational_prec_assign_val_ref(y, &z, 0, 10);
}

#[test]
#[should_panic]
fn sub_mul_gaussian_rational_prec_assign_ref_val_fail_1() {
    let mut x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    let y = ComplexBigExponentFloat::from_str("1.4142136+3.1415927i").unwrap();
    let z = GaussianRational::from_str("-2/3+5i/7").unwrap();
    x.sub_mul_gaussian_rational_prec_assign_ref_val(&y, z, 0, 10);
}

#[test]
#[should_panic]
fn sub_mul_gaussian_rational_prec_assign_ref_ref_fail_1() {
    let mut x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    let y = ComplexBigExponentFloat::from_str("1.4142136+3.1415927i").unwrap();
    let z = GaussianRational::from_str("-2/3+5i/7").unwrap();
    x.sub_mul_gaussian_rational_prec_assign_ref_ref(&y, &z, 0, 10);
}

#[test]
#[should_panic]
fn sub_mul_gaussian_rational_prec_fail_2() {
    let x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    let y = ComplexBigExponentFloat::from_str("1.4142136+3.1415927i").unwrap();
    let z = GaussianRational::from_str("-2/3+5i/7").unwrap();
    x.sub_mul_gaussian_rational_prec(y, z, 10, 0);
}

#[test]
#[should_panic]
fn sub_mul_gaussian_rational_prec_val_val_ref_fail_2() {
    let x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    let y = ComplexBigExponentFloat::from_str("1.4142136+3.1415927i").unwrap();
    let z = GaussianRational::from_str("-2/3+5i/7").unwrap();
    x.sub_mul_gaussian_rational_prec_val_val_ref(y, &z, 10, 0);
}

#[test]
#[should_panic]
fn sub_mul_gaussian_rational_prec_val_ref_val_fail_2() {
    let x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    let y = ComplexBigExponentFloat::from_str("1.4142136+3.1415927i").unwrap();
    let z = GaussianRational::from_str("-2/3+5i/7").unwrap();
    x.sub_mul_gaussian_rational_prec_val_ref_val(&y, z, 10, 0);
}

#[test]
#[should_panic]
fn sub_mul_gaussian_rational_prec_val_ref_ref_fail_2() {
    let x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    let y = ComplexBigExponentFloat::from_str("1.4142136+3.1415927i").unwrap();
    let z = GaussianRational::from_str("-2/3+5i/7").unwrap();
    x.sub_mul_gaussian_rational_prec_val_ref_ref(&y, &z, 10, 0);
}

#[test]
#[should_panic]
fn sub_mul_gaussian_rational_prec_ref_val_val_fail_2() {
    let x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    let y = ComplexBigExponentFloat::from_str("1.4142136+3.1415927i").unwrap();
    let z = GaussianRational::from_str("-2/3+5i/7").unwrap();
    x.sub_mul_gaussian_rational_prec_ref_val_val(y, z, 10, 0);
}

#[test]
#[should_panic]
fn sub_mul_gaussian_rational_prec_ref_val_ref_fail_2() {
    let x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    let y = ComplexBigExponentFloat::from_str("1.4142136+3.1415927i").unwrap();
    let z = GaussianRational::from_str("-2/3+5i/7").unwrap();
    x.sub_mul_gaussian_rational_prec_ref_val_ref(y, &z, 10, 0);
}

#[test]
#[should_panic]
fn sub_mul_gaussian_rational_prec_ref_ref_val_fail_2() {
    let x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    let y = ComplexBigExponentFloat::from_str("1.4142136+3.1415927i").unwrap();
    let z = GaussianRational::from_str("-2/3+5i/7").unwrap();
    x.sub_mul_gaussian_rational_prec_ref_ref_val(&y, z, 10, 0);
}

#[test]
#[should_panic]
fn sub_mul_gaussian_rational_prec_ref_ref_ref_fail_2() {
    let x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    let y = ComplexBigExponentFloat::from_str("1.4142136+3.1415927i").unwrap();
    let z = GaussianRational::from_str("-2/3+5i/7").unwrap();
    x.sub_mul_gaussian_rational_prec_ref_ref_ref(&y, &z, 10, 0);
}

#[test]
#[should_panic]
fn sub_mul_gaussian_rational_prec_assign_fail_2() {
    let mut x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    let y = ComplexBigExponentFloat::from_str("1.4142136+3.1415927i").unwrap();
    let z = GaussianRational::from_str("-2/3+5i/7").unwrap();
    x.sub_mul_gaussian_rational_prec_assign(y, z, 10, 0);
}

#[test]
#[should_panic]
fn sub_mul_gaussian_rational_prec_assign_val_ref_fail_2() {
    let mut x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    let y = ComplexBigExponentFloat::from_str("1.4142136+3.1415927i").unwrap();
    let z = GaussianRational::from_str("-2/3+5i/7").unwrap();
    x.sub_mul_gaussian_rational_prec_assign_val_ref(y, &z, 10, 0);
}

#[test]
#[should_panic]
fn sub_mul_gaussian_rational_prec_assign_ref_val_fail_2() {
    let mut x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    let y = ComplexBigExponentFloat::from_str("1.4142136+3.1415927i").unwrap();
    let z = GaussianRational::from_str("-2/3+5i/7").unwrap();
    x.sub_mul_gaussian_rational_prec_assign_ref_val(&y, z, 10, 0);
}

#[test]
#[should_panic]
fn sub_mul_gaussian_rational_prec_assign_ref_ref_fail_2() {
    let mut x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    let y = ComplexBigExponentFloat::from_str("1.4142136+3.1415927i").unwrap();
    let z = GaussianRational::from_str("-2/3+5i/7").unwrap();
    x.sub_mul_gaussian_rational_prec_assign_ref_ref(&y, &z, 10, 0);
}

#[allow(clippy::needless_pass_by_value)]
fn sub_mul_gaussian_rational_prec_round_helper(
    (x, y, z, prec_re, prec_im, rm_re, rm_im): (
        ComplexBigExponentFloat,
        ComplexBigExponentFloat,
        GaussianRational,
        u64,
        u64,
        RoundingMode,
        RoundingMode,
    ),
) {
    let (w, o_re, o_im) =
        x.sub_mul_gaussian_rational_prec_round_ref_ref_ref(&y, &z, prec_re, prec_im, rm_re, rm_im);
    assert!(w.is_valid());
    let (z_alt, o_re_alt, o_im_alt) = x.clone().sub_mul_gaussian_rational_prec_round(
        y.clone(),
        z.clone(),
        prec_re,
        prec_im,
        rm_re,
        rm_im,
    );
    assert_eq!(
        ComparableComplexBigExponentFloatRef(&z_alt),
        ComparableComplexBigExponentFloatRef(&w)
    );
    assert_eq!(o_re_alt, o_re);
    assert_eq!(o_im_alt, o_im);
    let (z_alt, o_re_alt, o_im_alt) = x.clone().sub_mul_gaussian_rational_prec_round_val_val_ref(
        y.clone(),
        &z,
        prec_re,
        prec_im,
        rm_re,
        rm_im,
    );
    assert_eq!(
        ComparableComplexBigExponentFloatRef(&z_alt),
        ComparableComplexBigExponentFloatRef(&w)
    );
    assert_eq!(o_re_alt, o_re);
    assert_eq!(o_im_alt, o_im);
    let (z_alt, o_re_alt, o_im_alt) = x.clone().sub_mul_gaussian_rational_prec_round_val_ref_val(
        &y,
        z.clone(),
        prec_re,
        prec_im,
        rm_re,
        rm_im,
    );
    assert_eq!(
        ComparableComplexBigExponentFloatRef(&z_alt),
        ComparableComplexBigExponentFloatRef(&w)
    );
    assert_eq!(o_re_alt, o_re);
    assert_eq!(o_im_alt, o_im);
    let (z_alt, o_re_alt, o_im_alt) = x
        .clone()
        .sub_mul_gaussian_rational_prec_round_val_ref_ref(&y, &z, prec_re, prec_im, rm_re, rm_im);
    assert_eq!(
        ComparableComplexBigExponentFloatRef(&z_alt),
        ComparableComplexBigExponentFloatRef(&w)
    );
    assert_eq!(o_re_alt, o_re);
    assert_eq!(o_im_alt, o_im);
    let (z_alt, o_re_alt, o_im_alt) = x.sub_mul_gaussian_rational_prec_round_ref_val_val(
        y.clone(),
        z.clone(),
        prec_re,
        prec_im,
        rm_re,
        rm_im,
    );
    assert_eq!(
        ComparableComplexBigExponentFloatRef(&z_alt),
        ComparableComplexBigExponentFloatRef(&w)
    );
    assert_eq!(o_re_alt, o_re);
    assert_eq!(o_im_alt, o_im);
    let (z_alt, o_re_alt, o_im_alt) = x.sub_mul_gaussian_rational_prec_round_ref_val_ref(
        y.clone(),
        &z,
        prec_re,
        prec_im,
        rm_re,
        rm_im,
    );
    assert_eq!(
        ComparableComplexBigExponentFloatRef(&z_alt),
        ComparableComplexBigExponentFloatRef(&w)
    );
    assert_eq!(o_re_alt, o_re);
    assert_eq!(o_im_alt, o_im);
    let (z_alt, o_re_alt, o_im_alt) = x.sub_mul_gaussian_rational_prec_round_ref_ref_val(
        &y,
        z.clone(),
        prec_re,
        prec_im,
        rm_re,
        rm_im,
    );
    assert_eq!(
        ComparableComplexBigExponentFloatRef(&z_alt),
        ComparableComplexBigExponentFloatRef(&w)
    );
    assert_eq!(o_re_alt, o_re);
    assert_eq!(o_im_alt, o_im);
    let mut w_alt = x.clone();
    let (o_re_alt, o_im_alt) = w_alt.sub_mul_gaussian_rational_prec_round_assign(
        y.clone(),
        z.clone(),
        prec_re,
        prec_im,
        rm_re,
        rm_im,
    );
    assert_eq!(
        ComparableComplexBigExponentFloatRef(&w_alt),
        ComparableComplexBigExponentFloatRef(&w)
    );
    assert_eq!(o_re_alt, o_re);
    assert_eq!(o_im_alt, o_im);
    let mut w_alt = x.clone();
    let (o_re_alt, o_im_alt) = w_alt.sub_mul_gaussian_rational_prec_round_assign_val_ref(
        y.clone(),
        &z,
        prec_re,
        prec_im,
        rm_re,
        rm_im,
    );
    assert_eq!(
        ComparableComplexBigExponentFloatRef(&w_alt),
        ComparableComplexBigExponentFloatRef(&w)
    );
    assert_eq!(o_re_alt, o_re);
    assert_eq!(o_im_alt, o_im);
    let mut w_alt = x.clone();
    let (o_re_alt, o_im_alt) = w_alt.sub_mul_gaussian_rational_prec_round_assign_ref_val(
        &y,
        z.clone(),
        prec_re,
        prec_im,
        rm_re,
        rm_im,
    );
    assert_eq!(
        ComparableComplexBigExponentFloatRef(&w_alt),
        ComparableComplexBigExponentFloatRef(&w)
    );
    assert_eq!(o_re_alt, o_re);
    assert_eq!(o_im_alt, o_im);
    let mut w_alt = x.clone();
    let (o_re_alt, o_im_alt) = w_alt.sub_mul_gaussian_rational_prec_round_assign_ref_ref(
        &y, &z, prec_re, prec_im, rm_re, rm_im,
    );
    assert_eq!(
        ComparableComplexBigExponentFloatRef(&w_alt),
        ComparableComplexBigExponentFloatRef(&w)
    );
    assert_eq!(o_re_alt, o_re);
    assert_eq!(o_im_alt, o_im);
    // - rounding the exact result gives the same value
    if [&x, &y].into_iter().all(|t| {
        big_exponent_float_exponent_is_small(&t.real)
            && big_exponent_float_exponent_is_small(&t.imaginary)
    }) && let (Ok(x), Ok(y)) = (
        GaussianRational::try_from(&x),
        GaussianRational::try_from(&y),
    ) {
        let (z_alt, o_re_alt, o_im_alt) =
            ComplexBigExponentFloat::from_gaussian_rational_prec_round(
                x.sub_mul(y, &z),
                prec_re,
                prec_im,
                rm_re,
                rm_im,
            );
        assert_eq!(
            ComparableComplexBigExponentFloatRef(&z_alt),
            ComparableComplexBigExponentFloatRef(&w)
        );
        assert_eq!(o_re_alt, o_re);
        assert_eq!(o_im_alt, o_im);
    }
    // - the same as using the negative of y with the opposite operation
    let (z_alt, o_re_alt, o_im_alt) = x
        .add_mul_gaussian_rational_prec_round_ref_ref_ref(&-&y, &z, prec_re, prec_im, rm_re, rm_im);
    assert_eq!(
        ComparableComplexBigExponentFloatRef(&z_alt),
        ComparableComplexBigExponentFloatRef(&w)
    );
    assert_eq!(o_re_alt, o_re);
    assert_eq!(o_im_alt, o_im);
    // - if z is a `ComplexBigExponentFloat`, it can be converted first
    if let Ok(z) = ComplexBigExponentFloat::try_from(&z) {
        let (z_alt, o_re_alt, o_im_alt) =
            x.sub_mul_prec_round_ref_ref_ref(&y, &z, prec_re, prec_im, rm_re, rm_im);
        assert_eq!(
            ComparableComplexBigExponentFloatRef(&z_alt),
            ComparableComplexBigExponentFloatRef(&w)
        );
        assert_eq!(o_re_alt, o_re);
        assert_eq!(o_im_alt, o_im);
    }
}

#[test]
fn sub_mul_gaussian_rational_prec_round_properties() {
    complex_big_exponent_float_pair_gaussian_rational_part_precs_and_rms_gen_var_2()
        .test_properties(sub_mul_gaussian_rational_prec_round_helper);
}

#[allow(clippy::needless_pass_by_value)]
fn sub_mul_gaussian_rational_prec_helper(
    (x, y, z, prec_re, prec_im): (
        ComplexBigExponentFloat,
        ComplexBigExponentFloat,
        GaussianRational,
        u64,
        u64,
    ),
) {
    let (w, o_re, o_im) = x.sub_mul_gaussian_rational_prec_ref_ref_ref(&y, &z, prec_re, prec_im);
    assert!(w.is_valid());
    let (z_alt, o_re_alt, o_im_alt) =
        x.clone()
            .sub_mul_gaussian_rational_prec(y.clone(), z.clone(), prec_re, prec_im);
    assert_eq!(
        ComparableComplexBigExponentFloatRef(&z_alt),
        ComparableComplexBigExponentFloatRef(&w)
    );
    assert_eq!(o_re_alt, o_re);
    assert_eq!(o_im_alt, o_im);
    let (z_alt, o_re_alt, o_im_alt) =
        x.clone()
            .sub_mul_gaussian_rational_prec_val_val_ref(y.clone(), &z, prec_re, prec_im);
    assert_eq!(
        ComparableComplexBigExponentFloatRef(&z_alt),
        ComparableComplexBigExponentFloatRef(&w)
    );
    assert_eq!(o_re_alt, o_re);
    assert_eq!(o_im_alt, o_im);
    let (z_alt, o_re_alt, o_im_alt) =
        x.clone()
            .sub_mul_gaussian_rational_prec_val_ref_val(&y, z.clone(), prec_re, prec_im);
    assert_eq!(
        ComparableComplexBigExponentFloatRef(&z_alt),
        ComparableComplexBigExponentFloatRef(&w)
    );
    assert_eq!(o_re_alt, o_re);
    assert_eq!(o_im_alt, o_im);
    let (z_alt, o_re_alt, o_im_alt) = x
        .clone()
        .sub_mul_gaussian_rational_prec_val_ref_ref(&y, &z, prec_re, prec_im);
    assert_eq!(
        ComparableComplexBigExponentFloatRef(&z_alt),
        ComparableComplexBigExponentFloatRef(&w)
    );
    assert_eq!(o_re_alt, o_re);
    assert_eq!(o_im_alt, o_im);
    let (z_alt, o_re_alt, o_im_alt) =
        x.sub_mul_gaussian_rational_prec_ref_val_val(y.clone(), z.clone(), prec_re, prec_im);
    assert_eq!(
        ComparableComplexBigExponentFloatRef(&z_alt),
        ComparableComplexBigExponentFloatRef(&w)
    );
    assert_eq!(o_re_alt, o_re);
    assert_eq!(o_im_alt, o_im);
    let (z_alt, o_re_alt, o_im_alt) =
        x.sub_mul_gaussian_rational_prec_ref_val_ref(y.clone(), &z, prec_re, prec_im);
    assert_eq!(
        ComparableComplexBigExponentFloatRef(&z_alt),
        ComparableComplexBigExponentFloatRef(&w)
    );
    assert_eq!(o_re_alt, o_re);
    assert_eq!(o_im_alt, o_im);
    let (z_alt, o_re_alt, o_im_alt) =
        x.sub_mul_gaussian_rational_prec_ref_ref_val(&y, z.clone(), prec_re, prec_im);
    assert_eq!(
        ComparableComplexBigExponentFloatRef(&z_alt),
        ComparableComplexBigExponentFloatRef(&w)
    );
    assert_eq!(o_re_alt, o_re);
    assert_eq!(o_im_alt, o_im);
    let mut w_alt = x.clone();
    let (o_re_alt, o_im_alt) =
        w_alt.sub_mul_gaussian_rational_prec_assign(y.clone(), z.clone(), prec_re, prec_im);
    assert_eq!(
        ComparableComplexBigExponentFloatRef(&w_alt),
        ComparableComplexBigExponentFloatRef(&w)
    );
    assert_eq!(o_re_alt, o_re);
    assert_eq!(o_im_alt, o_im);
    let mut w_alt = x.clone();
    let (o_re_alt, o_im_alt) =
        w_alt.sub_mul_gaussian_rational_prec_assign_val_ref(y.clone(), &z, prec_re, prec_im);
    assert_eq!(
        ComparableComplexBigExponentFloatRef(&w_alt),
        ComparableComplexBigExponentFloatRef(&w)
    );
    assert_eq!(o_re_alt, o_re);
    assert_eq!(o_im_alt, o_im);
    let mut w_alt = x.clone();
    let (o_re_alt, o_im_alt) =
        w_alt.sub_mul_gaussian_rational_prec_assign_ref_val(&y, z.clone(), prec_re, prec_im);
    assert_eq!(
        ComparableComplexBigExponentFloatRef(&w_alt),
        ComparableComplexBigExponentFloatRef(&w)
    );
    assert_eq!(o_re_alt, o_re);
    assert_eq!(o_im_alt, o_im);
    let mut w_alt = x.clone();
    let (o_re_alt, o_im_alt) =
        w_alt.sub_mul_gaussian_rational_prec_assign_ref_ref(&y, &z, prec_re, prec_im);
    assert_eq!(
        ComparableComplexBigExponentFloatRef(&w_alt),
        ComparableComplexBigExponentFloatRef(&w)
    );
    assert_eq!(o_re_alt, o_re);
    assert_eq!(o_im_alt, o_im);
    let (z_alt, o_re_alt, o_im_alt) = x.sub_mul_gaussian_rational_prec_round_ref_ref_ref(
        &y, &z, prec_re, prec_im, Nearest, Nearest,
    );
    assert_eq!(
        ComparableComplexBigExponentFloatRef(&z_alt),
        ComparableComplexBigExponentFloatRef(&w)
    );
    assert_eq!(o_re_alt, o_re);
    assert_eq!(o_im_alt, o_im);
    // - rounding the exact result gives the same value
    if [&x, &y].into_iter().all(|t| {
        big_exponent_float_exponent_is_small(&t.real)
            && big_exponent_float_exponent_is_small(&t.imaginary)
    }) && let (Ok(x), Ok(y)) = (
        GaussianRational::try_from(&x),
        GaussianRational::try_from(&y),
    ) {
        let (z_alt, o_re_alt, o_im_alt) =
            ComplexBigExponentFloat::from_gaussian_rational_prec_round(
                x.sub_mul(y, &z),
                prec_re,
                prec_im,
                Nearest,
                Nearest,
            );
        assert_eq!(
            ComparableComplexBigExponentFloatRef(&z_alt),
            ComparableComplexBigExponentFloatRef(&w)
        );
        assert_eq!(o_re_alt, o_re);
        assert_eq!(o_im_alt, o_im);
    }
    // - the same as using the negative of y with the opposite operation
    let (z_alt, o_re_alt, o_im_alt) =
        x.add_mul_gaussian_rational_prec_ref_ref_ref(&-&y, &z, prec_re, prec_im);
    assert_eq!(
        ComparableComplexBigExponentFloatRef(&z_alt),
        ComparableComplexBigExponentFloatRef(&w)
    );
    assert_eq!(o_re_alt, o_re);
    assert_eq!(o_im_alt, o_im);
}

#[test]
fn sub_mul_gaussian_rational_prec_properties() {
    complex_big_exponent_float_pair_gaussian_rational_part_precs_gen()
        .test_properties(sub_mul_gaussian_rational_prec_helper);
}

#[test]
fn sub_mul_gaussian_rational_extreme() {
    let test = |x, y, z, rm_re, rm_im, out: &str, o_re_out: Ordering, o_im_out: Ordering| {
        let x = ComplexBigExponentFloat::from_string_base(16, x).unwrap();
        let y = ComplexBigExponentFloat::from_string_base(16, y).unwrap();
        let z = GaussianRational::from_str(z).unwrap();
        let (w, o_re, o_im) =
            x.sub_mul_gaussian_rational_prec_round_ref_ref_ref(&y, &z, 10, 5, rm_re, rm_im);
        oracle_row!(
            "azurite",
            "az_complex_big_exponent_float",
            "({x:#x}).sub_mul_gaussian_rational_prec_round({y:#x}, {z}, 10, 5, {rm_re}, {rm_im}) = \
             ({w:#x}, {o_re:?}, {o_im:?})"
        );
        assert!(w.is_valid());
        assert_eq!(w.to_string_base(16), out);
        assert_eq!(o_re, o_re_out);
        assert_eq!(o_im, o_im_out);
    };
    test(
        "1.0",
        "1.0E+10000000000000000000000",
        "1/3+i",
        Floor,
        Ceiling,
        "-5.56E+9999999999999999999999-1.0E+10000000000000000000000i",
        Less,
        Equal,
    );
    test(
        "1.0",
        "1.0E+10000000000000000000000",
        "1/3+i",
        Ceiling,
        Floor,
        "-5.54E+9999999999999999999999-1.0E+10000000000000000000000i",
        Greater,
        Equal,
    );
    test(
        "1.0",
        "1.0E+10000000000000000000000",
        "1/3+i",
        Down,
        Up,
        "-5.54E+9999999999999999999999-1.0E+10000000000000000000000i",
        Greater,
        Equal,
    );
    test(
        "1.0",
        "1.0E+10000000000000000000000",
        "1/3+i",
        Up,
        Down,
        "-5.56E+9999999999999999999999-1.0E+10000000000000000000000i",
        Less,
        Equal,
    );
    test(
        "1.0",
        "1.0E+10000000000000000000000",
        "1/3+i",
        Nearest,
        Nearest,
        "-5.56E+9999999999999999999999-1.0E+10000000000000000000000i",
        Less,
        Equal,
    );
    test(
        "1.0E+10000000000000000000000",
        "1.0E+10000000000000000000000+1.0E-10000000000000000000000i",
        "-1",
        Floor,
        Ceiling,
        "2.0E+10000000000000000000000+1.0E-10000000000000000000000i",
        Equal,
        Equal,
    );
    test(
        "1.0E+10000000000000000000000",
        "1.0E+10000000000000000000000+1.0E-10000000000000000000000i",
        "-1",
        Ceiling,
        Floor,
        "2.0E+10000000000000000000000+1.0E-10000000000000000000000i",
        Equal,
        Equal,
    );
    test(
        "1.0E+10000000000000000000000",
        "1.0E+10000000000000000000000+1.0E-10000000000000000000000i",
        "-1",
        Down,
        Up,
        "2.0E+10000000000000000000000+1.0E-10000000000000000000000i",
        Equal,
        Equal,
    );
    test(
        "1.0E+10000000000000000000000",
        "1.0E+10000000000000000000000+1.0E-10000000000000000000000i",
        "-1",
        Up,
        Down,
        "2.0E+10000000000000000000000+1.0E-10000000000000000000000i",
        Equal,
        Equal,
    );
    test(
        "1.0E+10000000000000000000000",
        "1.0E+10000000000000000000000+1.0E-10000000000000000000000i",
        "-1",
        Nearest,
        Nearest,
        "2.0E+10000000000000000000000+1.0E-10000000000000000000000i",
        Equal,
        Equal,
    );
    test(
        "1.0E+10000000000000000000000",
        "1.0E-10000000000000000000000",
        "1/3+i",
        Floor,
        Ceiling,
        "f.fcE+9999999999999999999999-1.0E-10000000000000000000000i",
        Less,
        Equal,
    );
    test(
        "1.0E+10000000000000000000000",
        "1.0E-10000000000000000000000",
        "1/3+i",
        Ceiling,
        Floor,
        "1.0E+10000000000000000000000-1.0E-10000000000000000000000i",
        Greater,
        Equal,
    );
    test(
        "1.0E+10000000000000000000000",
        "1.0E-10000000000000000000000",
        "1/3+i",
        Down,
        Up,
        "f.fcE+9999999999999999999999-1.0E-10000000000000000000000i",
        Less,
        Equal,
    );
    test(
        "1.0E+10000000000000000000000",
        "1.0E-10000000000000000000000",
        "1/3+i",
        Up,
        Down,
        "1.0E+10000000000000000000000-1.0E-10000000000000000000000i",
        Greater,
        Equal,
    );
    test(
        "1.0E+10000000000000000000000",
        "1.0E-10000000000000000000000",
        "1/3+i",
        Nearest,
        Nearest,
        "1.0E+10000000000000000000000-1.0E-10000000000000000000000i",
        Greater,
        Equal,
    );
    test(
        "1.0E-10000000000000000000000",
        "1.0E+10000000000000000000000+3.0i",
        "1/3",
        Floor,
        Ceiling,
        "-5.56E+9999999999999999999999-1.0i",
        Less,
        Equal,
    );
    test(
        "1.0E-10000000000000000000000",
        "1.0E+10000000000000000000000+3.0i",
        "1/3",
        Ceiling,
        Floor,
        "-5.54E+9999999999999999999999-1.0i",
        Greater,
        Equal,
    );
    test(
        "1.0E-10000000000000000000000",
        "1.0E+10000000000000000000000+3.0i",
        "1/3",
        Down,
        Up,
        "-5.54E+9999999999999999999999-1.0i",
        Greater,
        Equal,
    );
    test(
        "1.0E-10000000000000000000000",
        "1.0E+10000000000000000000000+3.0i",
        "1/3",
        Up,
        Down,
        "-5.56E+9999999999999999999999-1.0i",
        Less,
        Equal,
    );
    test(
        "1.0E-10000000000000000000000",
        "1.0E+10000000000000000000000+3.0i",
        "1/3",
        Nearest,
        Nearest,
        "-5.56E+9999999999999999999999-1.0i",
        Less,
        Equal,
    );
    test(
        "-1.0E+10000000000000000000000",
        "3.0E+10000000000000000000000",
        "1/3-i/7",
        Floor,
        Ceiling,
        "-2.0E+10000000000000000000000+7.0E+9999999999999999999999i",
        Equal,
        Greater,
    );
    test(
        "-1.0E+10000000000000000000000",
        "3.0E+10000000000000000000000",
        "1/3-i/7",
        Ceiling,
        Floor,
        "-2.0E+10000000000000000000000+6.cE+9999999999999999999999i",
        Equal,
        Less,
    );
    test(
        "-1.0E+10000000000000000000000",
        "3.0E+10000000000000000000000",
        "1/3-i/7",
        Down,
        Up,
        "-2.0E+10000000000000000000000+7.0E+9999999999999999999999i",
        Equal,
        Greater,
    );
    test(
        "-1.0E+10000000000000000000000",
        "3.0E+10000000000000000000000",
        "1/3-i/7",
        Up,
        Down,
        "-2.0E+10000000000000000000000+6.cE+9999999999999999999999i",
        Equal,
        Less,
    );
    test(
        "-1.0E+10000000000000000000000",
        "3.0E+10000000000000000000000",
        "1/3-i/7",
        Nearest,
        Nearest,
        "-2.0E+10000000000000000000000+6.cE+9999999999999999999999i",
        Equal,
        Less,
    );
}
