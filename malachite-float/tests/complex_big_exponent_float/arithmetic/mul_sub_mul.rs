// Copyright © 2026 Mikhail Hogrefe
//
// This file is part of Malachite.
//
// Malachite is free software: you can redistribute it and/or modify it under the terms of the GNU
// Lesser General Public License (LGPL) as published by the Free Software Foundation; either version
// 3 of the License, or (at your option) any later version. See <https://www.gnu.org/licenses/>.

use core::str::FromStr;
use malachite_base::num::arithmetic::traits::{MulSubMul, MulSubMulAssign};
use malachite_base::num::conversion::traits::{FromStringBase, ToStringBase};
use malachite_base::rounding_modes::RoundingMode::{self, *};
use malachite_float::ComplexBigExponentFloat;
use malachite_float::complex_big_exponent_float::ComparableComplexBigExponentFloatRef;
use malachite_float::test_util::big_exponent_float::big_exponent_float_exponent_is_small;
use malachite_float::test_util::generators::{
    complex_big_exponent_float_quadruple_gen_var_1,
    complex_big_exponent_float_quadruple_part_precs_and_rms_gen_var_2,
    complex_big_exponent_float_quadruple_part_precs_gen,
};
use std::cmp::Ordering::{self, *};

#[test]
fn test_mul_sub_mul_prec_round() {
    let test = |x,
                y,
                z,
                w,
                prec_re: u64,
                prec_im: u64,
                rm_re,
                rm_im,
                out: &str,
                o_re_out: Ordering,
                o_im_out: Ordering| {
        let x = ComplexBigExponentFloat::from_str(x).unwrap();
        let y = ComplexBigExponentFloat::from_str(y).unwrap();
        let z = ComplexBigExponentFloat::from_str(z).unwrap();
        let w = ComplexBigExponentFloat::from_str(w).unwrap();
        for (r, o_re, o_im) in [
            x.clone().mul_sub_mul_prec_round(
                y.clone(),
                z.clone(),
                w.clone(),
                prec_re,
                prec_im,
                rm_re,
                rm_im,
            ),
            x.clone().mul_sub_mul_prec_round_val_val_val_ref(
                y.clone(),
                z.clone(),
                &w,
                prec_re,
                prec_im,
                rm_re,
                rm_im,
            ),
            x.clone().mul_sub_mul_prec_round_val_val_ref_val(
                y.clone(),
                &z,
                w.clone(),
                prec_re,
                prec_im,
                rm_re,
                rm_im,
            ),
            x.clone().mul_sub_mul_prec_round_val_val_ref_ref(
                y.clone(),
                &z,
                &w,
                prec_re,
                prec_im,
                rm_re,
                rm_im,
            ),
            x.clone().mul_sub_mul_prec_round_val_ref_val_val(
                &y,
                z.clone(),
                w.clone(),
                prec_re,
                prec_im,
                rm_re,
                rm_im,
            ),
            x.clone().mul_sub_mul_prec_round_val_ref_val_ref(
                &y,
                z.clone(),
                &w,
                prec_re,
                prec_im,
                rm_re,
                rm_im,
            ),
            x.clone().mul_sub_mul_prec_round_val_ref_ref_val(
                &y,
                &z,
                w.clone(),
                prec_re,
                prec_im,
                rm_re,
                rm_im,
            ),
            x.clone()
                .mul_sub_mul_prec_round_val_ref_ref_ref(&y, &z, &w, prec_re, prec_im, rm_re, rm_im),
            x.mul_sub_mul_prec_round_ref_ref_ref_ref(&y, &z, &w, prec_re, prec_im, rm_re, rm_im),
        ] {
            assert!(r.is_valid());
            assert_eq!(r.to_string(), out);
            assert_eq!(o_re, o_re_out);
            assert_eq!(o_im, o_im_out);
        }
        let mut r = x.clone();
        let (o_re, o_im) = r.mul_sub_mul_prec_round_assign(
            y.clone(),
            z.clone(),
            w.clone(),
            prec_re,
            prec_im,
            rm_re,
            rm_im,
        );
        assert!(r.is_valid());
        assert_eq!(r.to_string(), out);
        assert_eq!(o_re, o_re_out);
        assert_eq!(o_im, o_im_out);
        let mut r = x.clone();
        let (o_re, o_im) = r.mul_sub_mul_prec_round_assign_val_val_ref(
            y.clone(),
            z.clone(),
            &w,
            prec_re,
            prec_im,
            rm_re,
            rm_im,
        );
        assert!(r.is_valid());
        assert_eq!(r.to_string(), out);
        assert_eq!(o_re, o_re_out);
        assert_eq!(o_im, o_im_out);
        let mut r = x.clone();
        let (o_re, o_im) = r.mul_sub_mul_prec_round_assign_val_ref_val(
            y.clone(),
            &z,
            w.clone(),
            prec_re,
            prec_im,
            rm_re,
            rm_im,
        );
        assert!(r.is_valid());
        assert_eq!(r.to_string(), out);
        assert_eq!(o_re, o_re_out);
        assert_eq!(o_im, o_im_out);
        let mut r = x.clone();
        let (o_re, o_im) = r.mul_sub_mul_prec_round_assign_val_ref_ref(
            y.clone(),
            &z,
            &w,
            prec_re,
            prec_im,
            rm_re,
            rm_im,
        );
        assert!(r.is_valid());
        assert_eq!(r.to_string(), out);
        assert_eq!(o_re, o_re_out);
        assert_eq!(o_im, o_im_out);
        let mut r = x.clone();
        let (o_re, o_im) = r.mul_sub_mul_prec_round_assign_ref_val_val(
            &y,
            z.clone(),
            w.clone(),
            prec_re,
            prec_im,
            rm_re,
            rm_im,
        );
        assert!(r.is_valid());
        assert_eq!(r.to_string(), out);
        assert_eq!(o_re, o_re_out);
        assert_eq!(o_im, o_im_out);
        let mut r = x.clone();
        let (o_re, o_im) = r.mul_sub_mul_prec_round_assign_ref_val_ref(
            &y,
            z.clone(),
            &w,
            prec_re,
            prec_im,
            rm_re,
            rm_im,
        );
        assert!(r.is_valid());
        assert_eq!(r.to_string(), out);
        assert_eq!(o_re, o_re_out);
        assert_eq!(o_im, o_im_out);
        let mut r = x.clone();
        let (o_re, o_im) = r.mul_sub_mul_prec_round_assign_ref_ref_val(
            &y,
            &z,
            w.clone(),
            prec_re,
            prec_im,
            rm_re,
            rm_im,
        );
        assert!(r.is_valid());
        assert_eq!(r.to_string(), out);
        assert_eq!(o_re, o_re_out);
        assert_eq!(o_im, o_im_out);
        let mut r = x.clone();
        let (o_re, o_im) =
            r.mul_sub_mul_prec_round_assign_ref_ref_ref(&y, &z, &w, prec_re, prec_im, rm_re, rm_im);
        assert!(r.is_valid());
        assert_eq!(r.to_string(), out);
        assert_eq!(o_re, o_re_out);
        assert_eq!(o_im, o_im_out);
    };
    test(
        "0.33333333-2.7182818i",
        "1.4142136+3.1415927i",
        "-1.6180340+0.5i",
        "0.70710678+0.25i",
        1,
        1,
        Floor,
        Ceiling,
        "8.0-2.0i",
        Less,
        Greater,
    );
    test(
        "0.33333333-2.7182818i",
        "1.4142136+3.1415927i",
        "-1.6180340+0.5i",
        "0.70710678+0.25i",
        1,
        1,
        Ceiling,
        Floor,
        "16.0-4.0i",
        Greater,
        Less,
    );
    test(
        "0.33333333-2.7182818i",
        "1.4142136+3.1415927i",
        "-1.6180340+0.5i",
        "0.70710678+0.25i",
        1,
        1,
        Down,
        Up,
        "8.0-4.0i",
        Less,
        Less,
    );
    test(
        "0.33333333-2.7182818i",
        "1.4142136+3.1415927i",
        "-1.6180340+0.5i",
        "0.70710678+0.25i",
        1,
        1,
        Up,
        Down,
        "16.0-2.0i",
        Greater,
        Greater,
    );
    test(
        "0.33333333-2.7182818i",
        "1.4142136+3.1415927i",
        "-1.6180340+0.5i",
        "0.70710678+0.25i",
        1,
        1,
        Nearest,
        Nearest,
        "8.0-2.0i",
        Less,
        Greater,
    );
    test(
        "0.33333333-2.7182818i",
        "1.4142136+3.1415927i",
        "-1.6180340+0.5i",
        "0.70710678+0.25i",
        1,
        100,
        Floor,
        Ceiling,
        "8.0-2.7460784241202796i",
        Less,
        Equal,
    );
    test(
        "0.33333333-2.7182818i",
        "1.4142136+3.1415927i",
        "-1.6180340+0.5i",
        "0.70710678+0.25i",
        1,
        100,
        Ceiling,
        Floor,
        "16.0-2.7460784241202796i",
        Greater,
        Equal,
    );
    test(
        "0.33333333-2.7182818i",
        "1.4142136+3.1415927i",
        "-1.6180340+0.5i",
        "0.70710678+0.25i",
        1,
        100,
        Down,
        Up,
        "8.0-2.7460784241202796i",
        Less,
        Equal,
    );
    test(
        "0.33333333-2.7182818i",
        "1.4142136+3.1415927i",
        "-1.6180340+0.5i",
        "0.70710678+0.25i",
        1,
        100,
        Up,
        Down,
        "16.0-2.7460784241202796i",
        Greater,
        Equal,
    );
    test(
        "0.33333333-2.7182818i",
        "1.4142136+3.1415927i",
        "-1.6180340+0.5i",
        "0.70710678+0.25i",
        1,
        100,
        Nearest,
        Nearest,
        "8.0-2.7460784241202796i",
        Less,
        Equal,
    );
    test(
        "0.33333333-2.7182818i",
        "1.4142136+3.1415927i",
        "-1.6180340+0.5i",
        "0.70710678+0.25i",
        100,
        1,
        Floor,
        Ceiling,
        "10.280261642506437-2.0i",
        Equal,
        Greater,
    );
    test(
        "0.33333333-2.7182818i",
        "1.4142136+3.1415927i",
        "-1.6180340+0.5i",
        "0.70710678+0.25i",
        100,
        1,
        Ceiling,
        Floor,
        "10.280261642506437-4.0i",
        Equal,
        Less,
    );
    test(
        "0.33333333-2.7182818i",
        "1.4142136+3.1415927i",
        "-1.6180340+0.5i",
        "0.70710678+0.25i",
        100,
        1,
        Down,
        Up,
        "10.280261642506437-4.0i",
        Equal,
        Less,
    );
    test(
        "0.33333333-2.7182818i",
        "1.4142136+3.1415927i",
        "-1.6180340+0.5i",
        "0.70710678+0.25i",
        100,
        1,
        Up,
        Down,
        "10.280261642506437-2.0i",
        Equal,
        Greater,
    );
    test(
        "0.33333333-2.7182818i",
        "1.4142136+3.1415927i",
        "-1.6180340+0.5i",
        "0.70710678+0.25i",
        100,
        1,
        Nearest,
        Nearest,
        "10.280261642506437-2.0i",
        Equal,
        Greater,
    );
    test(
        "0.33333333-2.7182818i",
        "1.4142136+3.1415927i",
        "-1.6180340+0.5i",
        "0.70710678+0.25i",
        20,
        53,
        Floor,
        Ceiling,
        "10.280258-2.7460784241202796i",
        Less,
        Equal,
    );
    test(
        "0.33333333-2.7182818i",
        "1.4142136+3.1415927i",
        "-1.6180340+0.5i",
        "0.70710678+0.25i",
        20,
        53,
        Ceiling,
        Floor,
        "10.2803-2.7460784241202796i",
        Greater,
        Equal,
    );
    test(
        "0.33333333-2.7182818i",
        "1.4142136+3.1415927i",
        "-1.6180340+0.5i",
        "0.70710678+0.25i",
        20,
        53,
        Down,
        Up,
        "10.280258-2.7460784241202796i",
        Less,
        Equal,
    );
    test(
        "0.33333333-2.7182818i",
        "1.4142136+3.1415927i",
        "-1.6180340+0.5i",
        "0.70710678+0.25i",
        20,
        53,
        Up,
        Down,
        "10.2803-2.7460784241202796i",
        Greater,
        Equal,
    );
    test(
        "0.33333333-2.7182818i",
        "1.4142136+3.1415927i",
        "-1.6180340+0.5i",
        "0.70710678+0.25i",
        20,
        53,
        Nearest,
        Nearest,
        "10.280258-2.7460784241202796i",
        Less,
        Equal,
    );
    test(
        "0.0", "0.0", "0.0", "0.0", 10, 5, Nearest, Floor, "0.0", Equal, Equal,
    );
    test(
        "-0.0", "1.0", "-0.0", "1.0", 10, 5, Nearest, Floor, "0.0", Equal, Equal,
    );
    test(
        "0.0", "1.0", "-0.0", "1.0-0.0i", 10, 5, Nearest, Floor, "0.0", Equal, Equal,
    );
    test(
        "1.0+2.0i",
        "3.0+4.0i",
        "-1.0-2.0i",
        "3.0+4.0i",
        10,
        5,
        Nearest,
        Floor,
        "-10.0+20.0i",
        Equal,
        Equal,
    );
    test(
        "1.0+2.0i", "3.0+4.0i", "1.0+2.0i", "3.0+4.0i", 10, 5, Nearest, Floor, "0.0", Equal, Equal,
    );
    test(
        "1.0+2.0i",
        "3.0+4.0i",
        "5.0",
        "1.0-2.0i",
        10,
        5,
        Nearest,
        Floor,
        "-10.0+20.0i",
        Equal,
        Equal,
    );
    test(
        "Infinity",
        "1.0+1.0i",
        "1.0",
        "1.0",
        10,
        5,
        Nearest,
        Floor,
        "Infinity+Infinity*i",
        Equal,
        Equal,
    );
    test(
        "Infinity",
        "1.0+1.0i",
        "-Infinity",
        "1.0+1.0i",
        10,
        5,
        Nearest,
        Floor,
        "Infinity+Infinity*i",
        Equal,
        Equal,
    );
    test(
        "Infinity",
        "1.0+1.0i",
        "Infinity",
        "1.0+1.0i",
        10,
        5,
        Nearest,
        Floor,
        "NaN+NaN*i",
        Equal,
        Equal,
    );
    test(
        "Infinity",
        "1.0",
        "1.0",
        "1.0",
        10,
        5,
        Nearest,
        Floor,
        "Infinity+NaN*i",
        Equal,
        Equal,
    );
    test(
        "NaN",
        "1.0",
        "1.0",
        "1.0",
        10,
        5,
        Nearest,
        Floor,
        "NaN+NaN*i",
        Equal,
        Equal,
    );
    test(
        "1.0",
        "1.0",
        "1.0+NaN*i",
        "1.0",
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
        "1.0",
        "1.0+1.0i",
        "1.0",
        10,
        5,
        Nearest,
        Floor,
        "-1.0-1.0i",
        Less,
        Equal,
    );
    test(
        "1.0",
        "1.0",
        "1.0e-30",
        "1.0+1.0i",
        10,
        5,
        Nearest,
        Floor,
        "1.0-1.04e-30i",
        Greater,
        Less,
    );
    test(
        "0.0",
        "0.33333333-2.7182818i",
        "1.4142136+3.1415927i",
        "-1.6180340+0.5i",
        10,
        5,
        Nearest,
        Floor,
        "3.859+4.25i",
        Greater,
        Less,
    );
    test(
        "0.33333333-2.7182818i",
        "1.4142136+3.1415927i",
        "0.0",
        "-1.6180340+0.5i",
        10,
        5,
        Nearest,
        Floor,
        "9.0156-2.88i",
        Greater,
        Less,
    );
    test(
        "0.33333333-2.7182818i",
        "1.0",
        "1.4142136+3.1415927i",
        "1.0i",
        10,
        5,
        Nearest,
        Floor,
        "3.477-4.25i",
        Greater,
        Less,
    );
    test(
        "0.33333333-2.7182818i",
        "0.33333333-2.7182818i",
        "1.4142136+3.1415927i",
        "1.4142136+3.1415927i",
        10,
        5,
        Nearest,
        Floor,
        "0.5918-11.0i",
        Greater,
        Less,
    );
    test(
        "0.0", "0.0", "0.0", "0.0", 10, 5, Floor, Nearest, "0.0", Equal, Equal,
    );
    test(
        "-0.0", "1.0", "-0.0", "1.0", 10, 5, Floor, Nearest, "0.0", Equal, Equal,
    );
    test(
        "0.0", "1.0", "-0.0", "1.0-0.0i", 10, 5, Floor, Nearest, "0.0", Equal, Equal,
    );
    test(
        "1.0+2.0i",
        "3.0+4.0i",
        "-1.0-2.0i",
        "3.0+4.0i",
        10,
        5,
        Floor,
        Nearest,
        "-10.0+20.0i",
        Equal,
        Equal,
    );
    test(
        "1.0+2.0i", "3.0+4.0i", "1.0+2.0i", "3.0+4.0i", 10, 5, Floor, Nearest, "0.0", Equal, Equal,
    );
    test(
        "1.0+2.0i",
        "3.0+4.0i",
        "5.0",
        "1.0-2.0i",
        10,
        5,
        Floor,
        Nearest,
        "-10.0+20.0i",
        Equal,
        Equal,
    );
    test(
        "Infinity",
        "1.0+1.0i",
        "1.0",
        "1.0",
        10,
        5,
        Floor,
        Nearest,
        "Infinity+Infinity*i",
        Equal,
        Equal,
    );
    test(
        "Infinity",
        "1.0+1.0i",
        "-Infinity",
        "1.0+1.0i",
        10,
        5,
        Floor,
        Nearest,
        "Infinity+Infinity*i",
        Equal,
        Equal,
    );
    test(
        "Infinity",
        "1.0+1.0i",
        "Infinity",
        "1.0+1.0i",
        10,
        5,
        Floor,
        Nearest,
        "NaN+NaN*i",
        Equal,
        Equal,
    );
    test(
        "Infinity",
        "1.0",
        "1.0",
        "1.0",
        10,
        5,
        Floor,
        Nearest,
        "Infinity+NaN*i",
        Equal,
        Equal,
    );
    test(
        "NaN",
        "1.0",
        "1.0",
        "1.0",
        10,
        5,
        Floor,
        Nearest,
        "NaN+NaN*i",
        Equal,
        Equal,
    );
    test(
        "1.0",
        "1.0",
        "1.0+NaN*i",
        "1.0",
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
        "1.0",
        "1.0+1.0i",
        "1.0",
        10,
        5,
        Floor,
        Nearest,
        "-1.0-1.0i",
        Less,
        Equal,
    );
    test(
        "1.0",
        "1.0",
        "1.0e-30",
        "1.0+1.0i",
        10,
        5,
        Floor,
        Nearest,
        "0.99902-9.9e-31i",
        Less,
        Greater,
    );
    test(
        "0.0",
        "0.33333333-2.7182818i",
        "1.4142136+3.1415927i",
        "-1.6180340+0.5i",
        10,
        5,
        Floor,
        Nearest,
        "3.8555+4.50i",
        Less,
        Greater,
    );
    test(
        "0.33333333-2.7182818i",
        "1.4142136+3.1415927i",
        "0.0",
        "-1.6180340+0.5i",
        10,
        5,
        Floor,
        Nearest,
        "9.00-2.75i",
        Less,
        Greater,
    );
    test(
        "0.33333333-2.7182818i",
        "1.0",
        "1.4142136+3.1415927i",
        "1.0i",
        10,
        5,
        Floor,
        Nearest,
        "3.4727-4.25i",
        Less,
        Less,
    );
    test(
        "0.33333333-2.7182818i",
        "0.33333333-2.7182818i",
        "1.4142136+3.1415927i",
        "1.4142136+3.1415927i",
        10,
        5,
        Floor,
        Nearest,
        "0.59082-10.5i",
        Less,
        Greater,
    );
    test(
        "1.0+2.0i",
        "3.0+4.0i",
        "1.0",
        "2.0+1.0i",
        3,
        4,
        Exact,
        Exact,
        "-7.0+9.00i",
        Equal,
        Equal,
    );
}

#[test]
fn test_mul_sub_mul_prec() {
    let test = |x,
                y,
                z,
                w,
                prec_re: u64,
                prec_im: u64,
                out: &str,
                o_re_out: Ordering,
                o_im_out: Ordering| {
        let x = ComplexBigExponentFloat::from_str(x).unwrap();
        let y = ComplexBigExponentFloat::from_str(y).unwrap();
        let z = ComplexBigExponentFloat::from_str(z).unwrap();
        let w = ComplexBigExponentFloat::from_str(w).unwrap();
        for (r, o_re, o_im) in [
            x.clone()
                .mul_sub_mul_prec(y.clone(), z.clone(), w.clone(), prec_re, prec_im),
            x.clone()
                .mul_sub_mul_prec_val_val_val_ref(y.clone(), z.clone(), &w, prec_re, prec_im),
            x.clone()
                .mul_sub_mul_prec_val_val_ref_val(y.clone(), &z, w.clone(), prec_re, prec_im),
            x.clone()
                .mul_sub_mul_prec_val_val_ref_ref(y.clone(), &z, &w, prec_re, prec_im),
            x.clone()
                .mul_sub_mul_prec_val_ref_val_val(&y, z.clone(), w.clone(), prec_re, prec_im),
            x.clone()
                .mul_sub_mul_prec_val_ref_val_ref(&y, z.clone(), &w, prec_re, prec_im),
            x.clone()
                .mul_sub_mul_prec_val_ref_ref_val(&y, &z, w.clone(), prec_re, prec_im),
            x.clone()
                .mul_sub_mul_prec_val_ref_ref_ref(&y, &z, &w, prec_re, prec_im),
            x.mul_sub_mul_prec_ref_ref_ref_ref(&y, &z, &w, prec_re, prec_im),
        ] {
            assert!(r.is_valid());
            assert_eq!(r.to_string(), out);
            assert_eq!(o_re, o_re_out);
            assert_eq!(o_im, o_im_out);
        }
        let mut r = x.clone();
        let (o_re, o_im) =
            r.mul_sub_mul_prec_assign(y.clone(), z.clone(), w.clone(), prec_re, prec_im);
        assert!(r.is_valid());
        assert_eq!(r.to_string(), out);
        assert_eq!(o_re, o_re_out);
        assert_eq!(o_im, o_im_out);
        let mut r = x.clone();
        let (o_re, o_im) =
            r.mul_sub_mul_prec_assign_val_val_ref(y.clone(), z.clone(), &w, prec_re, prec_im);
        assert!(r.is_valid());
        assert_eq!(r.to_string(), out);
        assert_eq!(o_re, o_re_out);
        assert_eq!(o_im, o_im_out);
        let mut r = x.clone();
        let (o_re, o_im) =
            r.mul_sub_mul_prec_assign_val_ref_val(y.clone(), &z, w.clone(), prec_re, prec_im);
        assert!(r.is_valid());
        assert_eq!(r.to_string(), out);
        assert_eq!(o_re, o_re_out);
        assert_eq!(o_im, o_im_out);
        let mut r = x.clone();
        let (o_re, o_im) =
            r.mul_sub_mul_prec_assign_val_ref_ref(y.clone(), &z, &w, prec_re, prec_im);
        assert!(r.is_valid());
        assert_eq!(r.to_string(), out);
        assert_eq!(o_re, o_re_out);
        assert_eq!(o_im, o_im_out);
        let mut r = x.clone();
        let (o_re, o_im) =
            r.mul_sub_mul_prec_assign_ref_val_val(&y, z.clone(), w.clone(), prec_re, prec_im);
        assert!(r.is_valid());
        assert_eq!(r.to_string(), out);
        assert_eq!(o_re, o_re_out);
        assert_eq!(o_im, o_im_out);
        let mut r = x.clone();
        let (o_re, o_im) =
            r.mul_sub_mul_prec_assign_ref_val_ref(&y, z.clone(), &w, prec_re, prec_im);
        assert!(r.is_valid());
        assert_eq!(r.to_string(), out);
        assert_eq!(o_re, o_re_out);
        assert_eq!(o_im, o_im_out);
        let mut r = x.clone();
        let (o_re, o_im) =
            r.mul_sub_mul_prec_assign_ref_ref_val(&y, &z, w.clone(), prec_re, prec_im);
        assert!(r.is_valid());
        assert_eq!(r.to_string(), out);
        assert_eq!(o_re, o_re_out);
        assert_eq!(o_im, o_im_out);
        let mut r = x.clone();
        let (o_re, o_im) = r.mul_sub_mul_prec_assign_ref_ref_ref(&y, &z, &w, prec_re, prec_im);
        assert!(r.is_valid());
        assert_eq!(r.to_string(), out);
        assert_eq!(o_re, o_re_out);
        assert_eq!(o_im, o_im_out);
    };
    test(
        "0.33333333-2.7182818i",
        "1.4142136+3.1415927i",
        "-1.6180340+0.5i",
        "0.70710678+0.25i",
        1,
        1,
        "8.0-2.0i",
        Less,
        Greater,
    );
    test(
        "0.33333333-2.7182818i",
        "1.4142136+3.1415927i",
        "-1.6180340+0.5i",
        "0.70710678+0.25i",
        1,
        100,
        "8.0-2.7460784241202796i",
        Less,
        Equal,
    );
    test(
        "0.33333333-2.7182818i",
        "1.4142136+3.1415927i",
        "-1.6180340+0.5i",
        "0.70710678+0.25i",
        100,
        1,
        "10.280261642506437-2.0i",
        Equal,
        Greater,
    );
    test(
        "0.33333333-2.7182818i",
        "1.4142136+3.1415927i",
        "-1.6180340+0.5i",
        "0.70710678+0.25i",
        20,
        53,
        "10.280258-2.7460784241202796i",
        Less,
        Equal,
    );
    test("0.0", "0.0", "0.0", "0.0", 10, 5, "0.0", Equal, Equal);
    test("-0.0", "1.0", "-0.0", "1.0", 10, 5, "0.0", Equal, Equal);
    test("0.0", "1.0", "-0.0", "1.0-0.0i", 10, 5, "0.0", Equal, Equal);
    test(
        "1.0+2.0i",
        "3.0+4.0i",
        "-1.0-2.0i",
        "3.0+4.0i",
        10,
        5,
        "-10.0+20.0i",
        Equal,
        Equal,
    );
    test(
        "1.0+2.0i", "3.0+4.0i", "1.0+2.0i", "3.0+4.0i", 10, 5, "0.0", Equal, Equal,
    );
    test(
        "1.0+2.0i",
        "3.0+4.0i",
        "5.0",
        "1.0-2.0i",
        10,
        5,
        "-10.0+20.0i",
        Equal,
        Equal,
    );
    test(
        "Infinity",
        "1.0+1.0i",
        "1.0",
        "1.0",
        10,
        5,
        "Infinity+Infinity*i",
        Equal,
        Equal,
    );
    test(
        "Infinity",
        "1.0+1.0i",
        "-Infinity",
        "1.0+1.0i",
        10,
        5,
        "Infinity+Infinity*i",
        Equal,
        Equal,
    );
    test(
        "Infinity",
        "1.0+1.0i",
        "Infinity",
        "1.0+1.0i",
        10,
        5,
        "NaN+NaN*i",
        Equal,
        Equal,
    );
    test(
        "Infinity",
        "1.0",
        "1.0",
        "1.0",
        10,
        5,
        "Infinity+NaN*i",
        Equal,
        Equal,
    );
    test("NaN", "1.0", "1.0", "1.0", 10, 5, "NaN+NaN*i", Equal, Equal);
    test(
        "1.0",
        "1.0",
        "1.0+NaN*i",
        "1.0",
        10,
        5,
        "NaN+NaN*i",
        Equal,
        Equal,
    );
    test(
        "1.0e-30",
        "1.0",
        "1.0+1.0i",
        "1.0",
        10,
        5,
        "-1.0-1.0i",
        Less,
        Equal,
    );
    test(
        "1.0",
        "1.0",
        "1.0e-30",
        "1.0+1.0i",
        10,
        5,
        "1.0-9.9e-31i",
        Greater,
        Greater,
    );
    test(
        "0.0",
        "0.33333333-2.7182818i",
        "1.4142136+3.1415927i",
        "-1.6180340+0.5i",
        10,
        5,
        "3.859+4.50i",
        Greater,
        Greater,
    );
    test(
        "0.33333333-2.7182818i",
        "1.4142136+3.1415927i",
        "0.0",
        "-1.6180340+0.5i",
        10,
        5,
        "9.0156-2.75i",
        Greater,
        Greater,
    );
    test(
        "0.33333333-2.7182818i",
        "1.0",
        "1.4142136+3.1415927i",
        "1.0i",
        10,
        5,
        "3.477-4.25i",
        Greater,
        Less,
    );
    test(
        "0.33333333-2.7182818i",
        "0.33333333-2.7182818i",
        "1.4142136+3.1415927i",
        "1.4142136+3.1415927i",
        10,
        5,
        "0.5918-10.5i",
        Greater,
        Greater,
    );
}

#[test]
#[should_panic]
fn mul_sub_mul_prec_round_fail_1() {
    let x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    let y = ComplexBigExponentFloat::from_str("1.4142136+3.1415927i").unwrap();
    let z = ComplexBigExponentFloat::from_str("-1.6180340+0.5i").unwrap();
    let w = ComplexBigExponentFloat::from_str("0.70710678+0.25i").unwrap();
    x.mul_sub_mul_prec_round(y, z, w, 0, 10, Floor, Floor);
}

#[test]
#[should_panic]
fn mul_sub_mul_prec_round_val_val_val_ref_fail_1() {
    let x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    let y = ComplexBigExponentFloat::from_str("1.4142136+3.1415927i").unwrap();
    let z = ComplexBigExponentFloat::from_str("-1.6180340+0.5i").unwrap();
    let w = ComplexBigExponentFloat::from_str("0.70710678+0.25i").unwrap();
    x.mul_sub_mul_prec_round_val_val_val_ref(y, z, &w, 0, 10, Floor, Floor);
}

#[test]
#[should_panic]
fn mul_sub_mul_prec_round_val_val_ref_val_fail_1() {
    let x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    let y = ComplexBigExponentFloat::from_str("1.4142136+3.1415927i").unwrap();
    let z = ComplexBigExponentFloat::from_str("-1.6180340+0.5i").unwrap();
    let w = ComplexBigExponentFloat::from_str("0.70710678+0.25i").unwrap();
    x.mul_sub_mul_prec_round_val_val_ref_val(y, &z, w, 0, 10, Floor, Floor);
}

#[test]
#[should_panic]
fn mul_sub_mul_prec_round_val_val_ref_ref_fail_1() {
    let x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    let y = ComplexBigExponentFloat::from_str("1.4142136+3.1415927i").unwrap();
    let z = ComplexBigExponentFloat::from_str("-1.6180340+0.5i").unwrap();
    let w = ComplexBigExponentFloat::from_str("0.70710678+0.25i").unwrap();
    x.mul_sub_mul_prec_round_val_val_ref_ref(y, &z, &w, 0, 10, Floor, Floor);
}

#[test]
#[should_panic]
fn mul_sub_mul_prec_round_val_ref_val_val_fail_1() {
    let x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    let y = ComplexBigExponentFloat::from_str("1.4142136+3.1415927i").unwrap();
    let z = ComplexBigExponentFloat::from_str("-1.6180340+0.5i").unwrap();
    let w = ComplexBigExponentFloat::from_str("0.70710678+0.25i").unwrap();
    x.mul_sub_mul_prec_round_val_ref_val_val(&y, z, w, 0, 10, Floor, Floor);
}

#[test]
#[should_panic]
fn mul_sub_mul_prec_round_val_ref_val_ref_fail_1() {
    let x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    let y = ComplexBigExponentFloat::from_str("1.4142136+3.1415927i").unwrap();
    let z = ComplexBigExponentFloat::from_str("-1.6180340+0.5i").unwrap();
    let w = ComplexBigExponentFloat::from_str("0.70710678+0.25i").unwrap();
    x.mul_sub_mul_prec_round_val_ref_val_ref(&y, z, &w, 0, 10, Floor, Floor);
}

#[test]
#[should_panic]
fn mul_sub_mul_prec_round_val_ref_ref_val_fail_1() {
    let x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    let y = ComplexBigExponentFloat::from_str("1.4142136+3.1415927i").unwrap();
    let z = ComplexBigExponentFloat::from_str("-1.6180340+0.5i").unwrap();
    let w = ComplexBigExponentFloat::from_str("0.70710678+0.25i").unwrap();
    x.mul_sub_mul_prec_round_val_ref_ref_val(&y, &z, w, 0, 10, Floor, Floor);
}

#[test]
#[should_panic]
fn mul_sub_mul_prec_round_val_ref_ref_ref_fail_1() {
    let x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    let y = ComplexBigExponentFloat::from_str("1.4142136+3.1415927i").unwrap();
    let z = ComplexBigExponentFloat::from_str("-1.6180340+0.5i").unwrap();
    let w = ComplexBigExponentFloat::from_str("0.70710678+0.25i").unwrap();
    x.mul_sub_mul_prec_round_val_ref_ref_ref(&y, &z, &w, 0, 10, Floor, Floor);
}

#[test]
#[should_panic]
fn mul_sub_mul_prec_round_ref_ref_ref_ref_fail_1() {
    let x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    let y = ComplexBigExponentFloat::from_str("1.4142136+3.1415927i").unwrap();
    let z = ComplexBigExponentFloat::from_str("-1.6180340+0.5i").unwrap();
    let w = ComplexBigExponentFloat::from_str("0.70710678+0.25i").unwrap();
    x.mul_sub_mul_prec_round_ref_ref_ref_ref(&y, &z, &w, 0, 10, Floor, Floor);
}

#[test]
#[should_panic]
fn mul_sub_mul_prec_round_assign_fail_1() {
    let mut x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    let y = ComplexBigExponentFloat::from_str("1.4142136+3.1415927i").unwrap();
    let z = ComplexBigExponentFloat::from_str("-1.6180340+0.5i").unwrap();
    let w = ComplexBigExponentFloat::from_str("0.70710678+0.25i").unwrap();
    x.mul_sub_mul_prec_round_assign(y, z, w, 0, 10, Floor, Floor);
}

#[test]
#[should_panic]
fn mul_sub_mul_prec_round_assign_val_val_ref_fail_1() {
    let mut x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    let y = ComplexBigExponentFloat::from_str("1.4142136+3.1415927i").unwrap();
    let z = ComplexBigExponentFloat::from_str("-1.6180340+0.5i").unwrap();
    let w = ComplexBigExponentFloat::from_str("0.70710678+0.25i").unwrap();
    x.mul_sub_mul_prec_round_assign_val_val_ref(y, z, &w, 0, 10, Floor, Floor);
}

#[test]
#[should_panic]
fn mul_sub_mul_prec_round_assign_val_ref_val_fail_1() {
    let mut x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    let y = ComplexBigExponentFloat::from_str("1.4142136+3.1415927i").unwrap();
    let z = ComplexBigExponentFloat::from_str("-1.6180340+0.5i").unwrap();
    let w = ComplexBigExponentFloat::from_str("0.70710678+0.25i").unwrap();
    x.mul_sub_mul_prec_round_assign_val_ref_val(y, &z, w, 0, 10, Floor, Floor);
}

#[test]
#[should_panic]
fn mul_sub_mul_prec_round_assign_val_ref_ref_fail_1() {
    let mut x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    let y = ComplexBigExponentFloat::from_str("1.4142136+3.1415927i").unwrap();
    let z = ComplexBigExponentFloat::from_str("-1.6180340+0.5i").unwrap();
    let w = ComplexBigExponentFloat::from_str("0.70710678+0.25i").unwrap();
    x.mul_sub_mul_prec_round_assign_val_ref_ref(y, &z, &w, 0, 10, Floor, Floor);
}

#[test]
#[should_panic]
fn mul_sub_mul_prec_round_assign_ref_val_val_fail_1() {
    let mut x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    let y = ComplexBigExponentFloat::from_str("1.4142136+3.1415927i").unwrap();
    let z = ComplexBigExponentFloat::from_str("-1.6180340+0.5i").unwrap();
    let w = ComplexBigExponentFloat::from_str("0.70710678+0.25i").unwrap();
    x.mul_sub_mul_prec_round_assign_ref_val_val(&y, z, w, 0, 10, Floor, Floor);
}

#[test]
#[should_panic]
fn mul_sub_mul_prec_round_assign_ref_val_ref_fail_1() {
    let mut x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    let y = ComplexBigExponentFloat::from_str("1.4142136+3.1415927i").unwrap();
    let z = ComplexBigExponentFloat::from_str("-1.6180340+0.5i").unwrap();
    let w = ComplexBigExponentFloat::from_str("0.70710678+0.25i").unwrap();
    x.mul_sub_mul_prec_round_assign_ref_val_ref(&y, z, &w, 0, 10, Floor, Floor);
}

#[test]
#[should_panic]
fn mul_sub_mul_prec_round_assign_ref_ref_val_fail_1() {
    let mut x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    let y = ComplexBigExponentFloat::from_str("1.4142136+3.1415927i").unwrap();
    let z = ComplexBigExponentFloat::from_str("-1.6180340+0.5i").unwrap();
    let w = ComplexBigExponentFloat::from_str("0.70710678+0.25i").unwrap();
    x.mul_sub_mul_prec_round_assign_ref_ref_val(&y, &z, w, 0, 10, Floor, Floor);
}

#[test]
#[should_panic]
fn mul_sub_mul_prec_round_assign_ref_ref_ref_fail_1() {
    let mut x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    let y = ComplexBigExponentFloat::from_str("1.4142136+3.1415927i").unwrap();
    let z = ComplexBigExponentFloat::from_str("-1.6180340+0.5i").unwrap();
    let w = ComplexBigExponentFloat::from_str("0.70710678+0.25i").unwrap();
    x.mul_sub_mul_prec_round_assign_ref_ref_ref(&y, &z, &w, 0, 10, Floor, Floor);
}

#[test]
#[should_panic]
fn mul_sub_mul_prec_round_fail_2() {
    let x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    let y = ComplexBigExponentFloat::from_str("1.4142136+3.1415927i").unwrap();
    let z = ComplexBigExponentFloat::from_str("-1.6180340+0.5i").unwrap();
    let w = ComplexBigExponentFloat::from_str("0.70710678+0.25i").unwrap();
    x.mul_sub_mul_prec_round(y, z, w, 10, 0, Floor, Floor);
}

#[test]
#[should_panic]
fn mul_sub_mul_prec_round_ref_ref_ref_ref_fail_2() {
    let x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    let y = ComplexBigExponentFloat::from_str("1.4142136+3.1415927i").unwrap();
    let z = ComplexBigExponentFloat::from_str("-1.6180340+0.5i").unwrap();
    let w = ComplexBigExponentFloat::from_str("0.70710678+0.25i").unwrap();
    x.mul_sub_mul_prec_round_ref_ref_ref_ref(&y, &z, &w, 10, 0, Floor, Floor);
}

#[test]
#[should_panic]
fn mul_sub_mul_prec_round_assign_fail_2() {
    let mut x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    let y = ComplexBigExponentFloat::from_str("1.4142136+3.1415927i").unwrap();
    let z = ComplexBigExponentFloat::from_str("-1.6180340+0.5i").unwrap();
    let w = ComplexBigExponentFloat::from_str("0.70710678+0.25i").unwrap();
    x.mul_sub_mul_prec_round_assign(y, z, w, 10, 0, Floor, Floor);
}

#[test]
#[should_panic]
fn mul_sub_mul_prec_round_assign_ref_ref_ref_fail_2() {
    let mut x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    let y = ComplexBigExponentFloat::from_str("1.4142136+3.1415927i").unwrap();
    let z = ComplexBigExponentFloat::from_str("-1.6180340+0.5i").unwrap();
    let w = ComplexBigExponentFloat::from_str("0.70710678+0.25i").unwrap();
    x.mul_sub_mul_prec_round_assign_ref_ref_ref(&y, &z, &w, 10, 0, Floor, Floor);
}

#[test]
#[should_panic]
fn mul_sub_mul_prec_round_fail_3() {
    let x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    let y = ComplexBigExponentFloat::from_str("1.4142136+3.1415927i").unwrap();
    let z = ComplexBigExponentFloat::from_str("-1.6180340+0.5i").unwrap();
    let w = ComplexBigExponentFloat::from_str("0.70710678+0.25i").unwrap();
    x.mul_sub_mul_prec_round(y, z, w, 5, 5, Exact, Floor);
}

#[test]
#[should_panic]
fn mul_sub_mul_prec_round_ref_ref_ref_ref_fail_3() {
    let x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    let y = ComplexBigExponentFloat::from_str("1.4142136+3.1415927i").unwrap();
    let z = ComplexBigExponentFloat::from_str("-1.6180340+0.5i").unwrap();
    let w = ComplexBigExponentFloat::from_str("0.70710678+0.25i").unwrap();
    x.mul_sub_mul_prec_round_ref_ref_ref_ref(&y, &z, &w, 5, 5, Exact, Floor);
}

#[test]
#[should_panic]
fn mul_sub_mul_prec_round_assign_fail_3() {
    let mut x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    let y = ComplexBigExponentFloat::from_str("1.4142136+3.1415927i").unwrap();
    let z = ComplexBigExponentFloat::from_str("-1.6180340+0.5i").unwrap();
    let w = ComplexBigExponentFloat::from_str("0.70710678+0.25i").unwrap();
    x.mul_sub_mul_prec_round_assign(y, z, w, 5, 5, Exact, Floor);
}

#[test]
#[should_panic]
fn mul_sub_mul_prec_round_assign_ref_ref_ref_fail_3() {
    let mut x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    let y = ComplexBigExponentFloat::from_str("1.4142136+3.1415927i").unwrap();
    let z = ComplexBigExponentFloat::from_str("-1.6180340+0.5i").unwrap();
    let w = ComplexBigExponentFloat::from_str("0.70710678+0.25i").unwrap();
    x.mul_sub_mul_prec_round_assign_ref_ref_ref(&y, &z, &w, 5, 5, Exact, Floor);
}

#[test]
#[should_panic]
fn mul_sub_mul_prec_round_fail_4() {
    let x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    let y = ComplexBigExponentFloat::from_str("1.4142136+3.1415927i").unwrap();
    let z = ComplexBigExponentFloat::from_str("-1.6180340+0.5i").unwrap();
    let w = ComplexBigExponentFloat::from_str("0.70710678+0.25i").unwrap();
    x.mul_sub_mul_prec_round(y, z, w, 5, 5, Floor, Exact);
}

#[test]
#[should_panic]
fn mul_sub_mul_prec_round_ref_ref_ref_ref_fail_4() {
    let x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    let y = ComplexBigExponentFloat::from_str("1.4142136+3.1415927i").unwrap();
    let z = ComplexBigExponentFloat::from_str("-1.6180340+0.5i").unwrap();
    let w = ComplexBigExponentFloat::from_str("0.70710678+0.25i").unwrap();
    x.mul_sub_mul_prec_round_ref_ref_ref_ref(&y, &z, &w, 5, 5, Floor, Exact);
}

#[test]
#[should_panic]
fn mul_sub_mul_prec_round_assign_fail_4() {
    let mut x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    let y = ComplexBigExponentFloat::from_str("1.4142136+3.1415927i").unwrap();
    let z = ComplexBigExponentFloat::from_str("-1.6180340+0.5i").unwrap();
    let w = ComplexBigExponentFloat::from_str("0.70710678+0.25i").unwrap();
    x.mul_sub_mul_prec_round_assign(y, z, w, 5, 5, Floor, Exact);
}

#[test]
#[should_panic]
fn mul_sub_mul_prec_round_assign_ref_ref_ref_fail_4() {
    let mut x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    let y = ComplexBigExponentFloat::from_str("1.4142136+3.1415927i").unwrap();
    let z = ComplexBigExponentFloat::from_str("-1.6180340+0.5i").unwrap();
    let w = ComplexBigExponentFloat::from_str("0.70710678+0.25i").unwrap();
    x.mul_sub_mul_prec_round_assign_ref_ref_ref(&y, &z, &w, 5, 5, Floor, Exact);
}

#[test]
#[should_panic]
fn mul_sub_mul_prec_fail_1() {
    let x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    let y = ComplexBigExponentFloat::from_str("1.4142136+3.1415927i").unwrap();
    let z = ComplexBigExponentFloat::from_str("-1.6180340+0.5i").unwrap();
    let w = ComplexBigExponentFloat::from_str("0.70710678+0.25i").unwrap();
    x.mul_sub_mul_prec(y, z, w, 0, 10);
}

#[test]
#[should_panic]
fn mul_sub_mul_prec_val_val_val_ref_fail_1() {
    let x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    let y = ComplexBigExponentFloat::from_str("1.4142136+3.1415927i").unwrap();
    let z = ComplexBigExponentFloat::from_str("-1.6180340+0.5i").unwrap();
    let w = ComplexBigExponentFloat::from_str("0.70710678+0.25i").unwrap();
    x.mul_sub_mul_prec_val_val_val_ref(y, z, &w, 0, 10);
}

#[test]
#[should_panic]
fn mul_sub_mul_prec_val_val_ref_val_fail_1() {
    let x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    let y = ComplexBigExponentFloat::from_str("1.4142136+3.1415927i").unwrap();
    let z = ComplexBigExponentFloat::from_str("-1.6180340+0.5i").unwrap();
    let w = ComplexBigExponentFloat::from_str("0.70710678+0.25i").unwrap();
    x.mul_sub_mul_prec_val_val_ref_val(y, &z, w, 0, 10);
}

#[test]
#[should_panic]
fn mul_sub_mul_prec_val_val_ref_ref_fail_1() {
    let x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    let y = ComplexBigExponentFloat::from_str("1.4142136+3.1415927i").unwrap();
    let z = ComplexBigExponentFloat::from_str("-1.6180340+0.5i").unwrap();
    let w = ComplexBigExponentFloat::from_str("0.70710678+0.25i").unwrap();
    x.mul_sub_mul_prec_val_val_ref_ref(y, &z, &w, 0, 10);
}

#[test]
#[should_panic]
fn mul_sub_mul_prec_val_ref_val_val_fail_1() {
    let x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    let y = ComplexBigExponentFloat::from_str("1.4142136+3.1415927i").unwrap();
    let z = ComplexBigExponentFloat::from_str("-1.6180340+0.5i").unwrap();
    let w = ComplexBigExponentFloat::from_str("0.70710678+0.25i").unwrap();
    x.mul_sub_mul_prec_val_ref_val_val(&y, z, w, 0, 10);
}

#[test]
#[should_panic]
fn mul_sub_mul_prec_val_ref_val_ref_fail_1() {
    let x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    let y = ComplexBigExponentFloat::from_str("1.4142136+3.1415927i").unwrap();
    let z = ComplexBigExponentFloat::from_str("-1.6180340+0.5i").unwrap();
    let w = ComplexBigExponentFloat::from_str("0.70710678+0.25i").unwrap();
    x.mul_sub_mul_prec_val_ref_val_ref(&y, z, &w, 0, 10);
}

#[test]
#[should_panic]
fn mul_sub_mul_prec_val_ref_ref_val_fail_1() {
    let x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    let y = ComplexBigExponentFloat::from_str("1.4142136+3.1415927i").unwrap();
    let z = ComplexBigExponentFloat::from_str("-1.6180340+0.5i").unwrap();
    let w = ComplexBigExponentFloat::from_str("0.70710678+0.25i").unwrap();
    x.mul_sub_mul_prec_val_ref_ref_val(&y, &z, w, 0, 10);
}

#[test]
#[should_panic]
fn mul_sub_mul_prec_val_ref_ref_ref_fail_1() {
    let x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    let y = ComplexBigExponentFloat::from_str("1.4142136+3.1415927i").unwrap();
    let z = ComplexBigExponentFloat::from_str("-1.6180340+0.5i").unwrap();
    let w = ComplexBigExponentFloat::from_str("0.70710678+0.25i").unwrap();
    x.mul_sub_mul_prec_val_ref_ref_ref(&y, &z, &w, 0, 10);
}

#[test]
#[should_panic]
fn mul_sub_mul_prec_ref_ref_ref_ref_fail_1() {
    let x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    let y = ComplexBigExponentFloat::from_str("1.4142136+3.1415927i").unwrap();
    let z = ComplexBigExponentFloat::from_str("-1.6180340+0.5i").unwrap();
    let w = ComplexBigExponentFloat::from_str("0.70710678+0.25i").unwrap();
    x.mul_sub_mul_prec_ref_ref_ref_ref(&y, &z, &w, 0, 10);
}

#[test]
#[should_panic]
fn mul_sub_mul_prec_assign_fail_1() {
    let mut x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    let y = ComplexBigExponentFloat::from_str("1.4142136+3.1415927i").unwrap();
    let z = ComplexBigExponentFloat::from_str("-1.6180340+0.5i").unwrap();
    let w = ComplexBigExponentFloat::from_str("0.70710678+0.25i").unwrap();
    x.mul_sub_mul_prec_assign(y, z, w, 0, 10);
}

#[test]
#[should_panic]
fn mul_sub_mul_prec_assign_val_val_ref_fail_1() {
    let mut x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    let y = ComplexBigExponentFloat::from_str("1.4142136+3.1415927i").unwrap();
    let z = ComplexBigExponentFloat::from_str("-1.6180340+0.5i").unwrap();
    let w = ComplexBigExponentFloat::from_str("0.70710678+0.25i").unwrap();
    x.mul_sub_mul_prec_assign_val_val_ref(y, z, &w, 0, 10);
}

#[test]
#[should_panic]
fn mul_sub_mul_prec_assign_val_ref_val_fail_1() {
    let mut x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    let y = ComplexBigExponentFloat::from_str("1.4142136+3.1415927i").unwrap();
    let z = ComplexBigExponentFloat::from_str("-1.6180340+0.5i").unwrap();
    let w = ComplexBigExponentFloat::from_str("0.70710678+0.25i").unwrap();
    x.mul_sub_mul_prec_assign_val_ref_val(y, &z, w, 0, 10);
}

#[test]
#[should_panic]
fn mul_sub_mul_prec_assign_val_ref_ref_fail_1() {
    let mut x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    let y = ComplexBigExponentFloat::from_str("1.4142136+3.1415927i").unwrap();
    let z = ComplexBigExponentFloat::from_str("-1.6180340+0.5i").unwrap();
    let w = ComplexBigExponentFloat::from_str("0.70710678+0.25i").unwrap();
    x.mul_sub_mul_prec_assign_val_ref_ref(y, &z, &w, 0, 10);
}

#[test]
#[should_panic]
fn mul_sub_mul_prec_assign_ref_val_val_fail_1() {
    let mut x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    let y = ComplexBigExponentFloat::from_str("1.4142136+3.1415927i").unwrap();
    let z = ComplexBigExponentFloat::from_str("-1.6180340+0.5i").unwrap();
    let w = ComplexBigExponentFloat::from_str("0.70710678+0.25i").unwrap();
    x.mul_sub_mul_prec_assign_ref_val_val(&y, z, w, 0, 10);
}

#[test]
#[should_panic]
fn mul_sub_mul_prec_assign_ref_val_ref_fail_1() {
    let mut x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    let y = ComplexBigExponentFloat::from_str("1.4142136+3.1415927i").unwrap();
    let z = ComplexBigExponentFloat::from_str("-1.6180340+0.5i").unwrap();
    let w = ComplexBigExponentFloat::from_str("0.70710678+0.25i").unwrap();
    x.mul_sub_mul_prec_assign_ref_val_ref(&y, z, &w, 0, 10);
}

#[test]
#[should_panic]
fn mul_sub_mul_prec_assign_ref_ref_val_fail_1() {
    let mut x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    let y = ComplexBigExponentFloat::from_str("1.4142136+3.1415927i").unwrap();
    let z = ComplexBigExponentFloat::from_str("-1.6180340+0.5i").unwrap();
    let w = ComplexBigExponentFloat::from_str("0.70710678+0.25i").unwrap();
    x.mul_sub_mul_prec_assign_ref_ref_val(&y, &z, w, 0, 10);
}

#[test]
#[should_panic]
fn mul_sub_mul_prec_assign_ref_ref_ref_fail_1() {
    let mut x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    let y = ComplexBigExponentFloat::from_str("1.4142136+3.1415927i").unwrap();
    let z = ComplexBigExponentFloat::from_str("-1.6180340+0.5i").unwrap();
    let w = ComplexBigExponentFloat::from_str("0.70710678+0.25i").unwrap();
    x.mul_sub_mul_prec_assign_ref_ref_ref(&y, &z, &w, 0, 10);
}

#[test]
#[should_panic]
fn mul_sub_mul_prec_fail_2() {
    let x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    let y = ComplexBigExponentFloat::from_str("1.4142136+3.1415927i").unwrap();
    let z = ComplexBigExponentFloat::from_str("-1.6180340+0.5i").unwrap();
    let w = ComplexBigExponentFloat::from_str("0.70710678+0.25i").unwrap();
    x.mul_sub_mul_prec(y, z, w, 10, 0);
}

#[test]
#[should_panic]
fn mul_sub_mul_prec_ref_ref_ref_ref_fail_2() {
    let x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    let y = ComplexBigExponentFloat::from_str("1.4142136+3.1415927i").unwrap();
    let z = ComplexBigExponentFloat::from_str("-1.6180340+0.5i").unwrap();
    let w = ComplexBigExponentFloat::from_str("0.70710678+0.25i").unwrap();
    x.mul_sub_mul_prec_ref_ref_ref_ref(&y, &z, &w, 10, 0);
}

#[test]
#[should_panic]
fn mul_sub_mul_prec_assign_fail_2() {
    let mut x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    let y = ComplexBigExponentFloat::from_str("1.4142136+3.1415927i").unwrap();
    let z = ComplexBigExponentFloat::from_str("-1.6180340+0.5i").unwrap();
    let w = ComplexBigExponentFloat::from_str("0.70710678+0.25i").unwrap();
    x.mul_sub_mul_prec_assign(y, z, w, 10, 0);
}

#[test]
#[should_panic]
fn mul_sub_mul_prec_assign_ref_ref_ref_fail_2() {
    let mut x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    let y = ComplexBigExponentFloat::from_str("1.4142136+3.1415927i").unwrap();
    let z = ComplexBigExponentFloat::from_str("-1.6180340+0.5i").unwrap();
    let w = ComplexBigExponentFloat::from_str("0.70710678+0.25i").unwrap();
    x.mul_sub_mul_prec_assign_ref_ref_ref(&y, &z, &w, 10, 0);
}

#[allow(clippy::needless_pass_by_value)]
fn mul_sub_mul_prec_round_helper(
    (x, y, z, w, prec_re, prec_im, rm_re, rm_im): (
        ComplexBigExponentFloat,
        ComplexBigExponentFloat,
        ComplexBigExponentFloat,
        ComplexBigExponentFloat,
        u64,
        u64,
        RoundingMode,
        RoundingMode,
    ),
) {
    let (r, o_re, o_im) =
        x.mul_sub_mul_prec_round_ref_ref_ref_ref(&y, &z, &w, prec_re, prec_im, rm_re, rm_im);
    assert!(r.is_valid());
    let (z_alt, o_re_alt, o_im_alt) = x.clone().mul_sub_mul_prec_round(
        y.clone(),
        z.clone(),
        w.clone(),
        prec_re,
        prec_im,
        rm_re,
        rm_im,
    );
    assert_eq!(
        ComparableComplexBigExponentFloatRef(&z_alt),
        ComparableComplexBigExponentFloatRef(&r)
    );
    assert_eq!(o_re_alt, o_re);
    assert_eq!(o_im_alt, o_im);
    let (z_alt, o_re_alt, o_im_alt) = x.clone().mul_sub_mul_prec_round_val_val_val_ref(
        y.clone(),
        z.clone(),
        &w,
        prec_re,
        prec_im,
        rm_re,
        rm_im,
    );
    assert_eq!(
        ComparableComplexBigExponentFloatRef(&z_alt),
        ComparableComplexBigExponentFloatRef(&r)
    );
    assert_eq!(o_re_alt, o_re);
    assert_eq!(o_im_alt, o_im);
    let (z_alt, o_re_alt, o_im_alt) = x.clone().mul_sub_mul_prec_round_val_val_ref_val(
        y.clone(),
        &z,
        w.clone(),
        prec_re,
        prec_im,
        rm_re,
        rm_im,
    );
    assert_eq!(
        ComparableComplexBigExponentFloatRef(&z_alt),
        ComparableComplexBigExponentFloatRef(&r)
    );
    assert_eq!(o_re_alt, o_re);
    assert_eq!(o_im_alt, o_im);
    let (z_alt, o_re_alt, o_im_alt) = x.clone().mul_sub_mul_prec_round_val_val_ref_ref(
        y.clone(),
        &z,
        &w,
        prec_re,
        prec_im,
        rm_re,
        rm_im,
    );
    assert_eq!(
        ComparableComplexBigExponentFloatRef(&z_alt),
        ComparableComplexBigExponentFloatRef(&r)
    );
    assert_eq!(o_re_alt, o_re);
    assert_eq!(o_im_alt, o_im);
    let (z_alt, o_re_alt, o_im_alt) = x.clone().mul_sub_mul_prec_round_val_ref_val_val(
        &y,
        z.clone(),
        w.clone(),
        prec_re,
        prec_im,
        rm_re,
        rm_im,
    );
    assert_eq!(
        ComparableComplexBigExponentFloatRef(&z_alt),
        ComparableComplexBigExponentFloatRef(&r)
    );
    assert_eq!(o_re_alt, o_re);
    assert_eq!(o_im_alt, o_im);
    let (z_alt, o_re_alt, o_im_alt) = x.clone().mul_sub_mul_prec_round_val_ref_val_ref(
        &y,
        z.clone(),
        &w,
        prec_re,
        prec_im,
        rm_re,
        rm_im,
    );
    assert_eq!(
        ComparableComplexBigExponentFloatRef(&z_alt),
        ComparableComplexBigExponentFloatRef(&r)
    );
    assert_eq!(o_re_alt, o_re);
    assert_eq!(o_im_alt, o_im);
    let (z_alt, o_re_alt, o_im_alt) = x.clone().mul_sub_mul_prec_round_val_ref_ref_val(
        &y,
        &z,
        w.clone(),
        prec_re,
        prec_im,
        rm_re,
        rm_im,
    );
    assert_eq!(
        ComparableComplexBigExponentFloatRef(&z_alt),
        ComparableComplexBigExponentFloatRef(&r)
    );
    assert_eq!(o_re_alt, o_re);
    assert_eq!(o_im_alt, o_im);
    let (z_alt, o_re_alt, o_im_alt) = x
        .clone()
        .mul_sub_mul_prec_round_val_ref_ref_ref(&y, &z, &w, prec_re, prec_im, rm_re, rm_im);
    assert_eq!(
        ComparableComplexBigExponentFloatRef(&z_alt),
        ComparableComplexBigExponentFloatRef(&r)
    );
    assert_eq!(o_re_alt, o_re);
    assert_eq!(o_im_alt, o_im);
    let mut r_alt = x.clone();
    let (o_re_alt, o_im_alt) = r_alt.mul_sub_mul_prec_round_assign(
        y.clone(),
        z.clone(),
        w.clone(),
        prec_re,
        prec_im,
        rm_re,
        rm_im,
    );
    assert_eq!(
        ComparableComplexBigExponentFloatRef(&r_alt),
        ComparableComplexBigExponentFloatRef(&r)
    );
    assert_eq!(o_re_alt, o_re);
    assert_eq!(o_im_alt, o_im);
    let mut r_alt = x.clone();
    let (o_re_alt, o_im_alt) = r_alt.mul_sub_mul_prec_round_assign_val_val_ref(
        y.clone(),
        z.clone(),
        &w,
        prec_re,
        prec_im,
        rm_re,
        rm_im,
    );
    assert_eq!(
        ComparableComplexBigExponentFloatRef(&r_alt),
        ComparableComplexBigExponentFloatRef(&r)
    );
    assert_eq!(o_re_alt, o_re);
    assert_eq!(o_im_alt, o_im);
    let mut r_alt = x.clone();
    let (o_re_alt, o_im_alt) = r_alt.mul_sub_mul_prec_round_assign_val_ref_val(
        y.clone(),
        &z,
        w.clone(),
        prec_re,
        prec_im,
        rm_re,
        rm_im,
    );
    assert_eq!(
        ComparableComplexBigExponentFloatRef(&r_alt),
        ComparableComplexBigExponentFloatRef(&r)
    );
    assert_eq!(o_re_alt, o_re);
    assert_eq!(o_im_alt, o_im);
    let mut r_alt = x.clone();
    let (o_re_alt, o_im_alt) = r_alt.mul_sub_mul_prec_round_assign_val_ref_ref(
        y.clone(),
        &z,
        &w,
        prec_re,
        prec_im,
        rm_re,
        rm_im,
    );
    assert_eq!(
        ComparableComplexBigExponentFloatRef(&r_alt),
        ComparableComplexBigExponentFloatRef(&r)
    );
    assert_eq!(o_re_alt, o_re);
    assert_eq!(o_im_alt, o_im);
    let mut r_alt = x.clone();
    let (o_re_alt, o_im_alt) = r_alt.mul_sub_mul_prec_round_assign_ref_val_val(
        &y,
        z.clone(),
        w.clone(),
        prec_re,
        prec_im,
        rm_re,
        rm_im,
    );
    assert_eq!(
        ComparableComplexBigExponentFloatRef(&r_alt),
        ComparableComplexBigExponentFloatRef(&r)
    );
    assert_eq!(o_re_alt, o_re);
    assert_eq!(o_im_alt, o_im);
    let mut r_alt = x.clone();
    let (o_re_alt, o_im_alt) = r_alt.mul_sub_mul_prec_round_assign_ref_val_ref(
        &y,
        z.clone(),
        &w,
        prec_re,
        prec_im,
        rm_re,
        rm_im,
    );
    assert_eq!(
        ComparableComplexBigExponentFloatRef(&r_alt),
        ComparableComplexBigExponentFloatRef(&r)
    );
    assert_eq!(o_re_alt, o_re);
    assert_eq!(o_im_alt, o_im);
    let mut r_alt = x.clone();
    let (o_re_alt, o_im_alt) = r_alt.mul_sub_mul_prec_round_assign_ref_ref_val(
        &y,
        &z,
        w.clone(),
        prec_re,
        prec_im,
        rm_re,
        rm_im,
    );
    assert_eq!(
        ComparableComplexBigExponentFloatRef(&r_alt),
        ComparableComplexBigExponentFloatRef(&r)
    );
    assert_eq!(o_re_alt, o_re);
    assert_eq!(o_im_alt, o_im);
    let mut r_alt = x.clone();
    let (o_re_alt, o_im_alt) =
        r_alt.mul_sub_mul_prec_round_assign_ref_ref_ref(&y, &z, &w, prec_re, prec_im, rm_re, rm_im);
    assert_eq!(
        ComparableComplexBigExponentFloatRef(&r_alt),
        ComparableComplexBigExponentFloatRef(&r)
    );
    assert_eq!(o_re_alt, o_re);
    assert_eq!(o_im_alt, o_im);
    // - rounding the exact result gives the same value
    if [&x, &y, &z, &w].into_iter().all(|t| {
        big_exponent_float_exponent_is_small(&t.real)
            && big_exponent_float_exponent_is_small(&t.imaginary)
    }) {
        let (z_alt, o_re_alt, o_im_alt) = (&x)
            .mul_sub_mul(&y, &z, &w)
            .round_to_prec_round(prec_re, prec_im, rm_re, rm_im);
        assert_eq!(
            ComparableComplexBigExponentFloatRef(&z_alt),
            ComparableComplexBigExponentFloatRef(&r)
        );
        assert_eq!(o_re_alt, o_re);
        assert_eq!(o_im_alt, o_im);
    }
    // - multiplication is commutative
    let (z_alt, o_re_alt, o_im_alt) =
        y.mul_sub_mul_prec_round_ref_ref_ref_ref(&x, &w, &z, prec_re, prec_im, rm_re, rm_im);
    assert_eq!(
        ComparableComplexBigExponentFloatRef(&z_alt),
        ComparableComplexBigExponentFloatRef(&r)
    );
    assert_eq!(o_re_alt, o_re);
    assert_eq!(o_im_alt, o_im);
    // - the same as adding the product of the negative
    let (z_alt, o_re_alt, o_im_alt) =
        x.mul_add_mul_prec_round_ref_ref_ref_ref(&y, &-&z, &w, prec_re, prec_im, rm_re, rm_im);
    assert_eq!(
        ComparableComplexBigExponentFloatRef(&z_alt),
        ComparableComplexBigExponentFloatRef(&r)
    );
    assert_eq!(o_re_alt, o_re);
    assert_eq!(o_im_alt, o_im);
}

#[test]
fn mul_sub_mul_prec_round_properties() {
    complex_big_exponent_float_quadruple_part_precs_and_rms_gen_var_2()
        .test_properties(mul_sub_mul_prec_round_helper);
}

#[allow(clippy::needless_pass_by_value)]
fn mul_sub_mul_prec_helper(
    (x, y, z, w, prec_re, prec_im): (
        ComplexBigExponentFloat,
        ComplexBigExponentFloat,
        ComplexBigExponentFloat,
        ComplexBigExponentFloat,
        u64,
        u64,
    ),
) {
    let (r, o_re, o_im) = x.mul_sub_mul_prec_ref_ref_ref_ref(&y, &z, &w, prec_re, prec_im);
    assert!(r.is_valid());
    let (z_alt, o_re_alt, o_im_alt) =
        x.clone()
            .mul_sub_mul_prec(y.clone(), z.clone(), w.clone(), prec_re, prec_im);
    assert_eq!(
        ComparableComplexBigExponentFloatRef(&z_alt),
        ComparableComplexBigExponentFloatRef(&r)
    );
    assert_eq!(o_re_alt, o_re);
    assert_eq!(o_im_alt, o_im);
    let (z_alt, o_re_alt, o_im_alt) =
        x.clone()
            .mul_sub_mul_prec_val_val_val_ref(y.clone(), z.clone(), &w, prec_re, prec_im);
    assert_eq!(
        ComparableComplexBigExponentFloatRef(&z_alt),
        ComparableComplexBigExponentFloatRef(&r)
    );
    assert_eq!(o_re_alt, o_re);
    assert_eq!(o_im_alt, o_im);
    let (z_alt, o_re_alt, o_im_alt) =
        x.clone()
            .mul_sub_mul_prec_val_val_ref_val(y.clone(), &z, w.clone(), prec_re, prec_im);
    assert_eq!(
        ComparableComplexBigExponentFloatRef(&z_alt),
        ComparableComplexBigExponentFloatRef(&r)
    );
    assert_eq!(o_re_alt, o_re);
    assert_eq!(o_im_alt, o_im);
    let (z_alt, o_re_alt, o_im_alt) =
        x.clone()
            .mul_sub_mul_prec_val_val_ref_ref(y.clone(), &z, &w, prec_re, prec_im);
    assert_eq!(
        ComparableComplexBigExponentFloatRef(&z_alt),
        ComparableComplexBigExponentFloatRef(&r)
    );
    assert_eq!(o_re_alt, o_re);
    assert_eq!(o_im_alt, o_im);
    let (z_alt, o_re_alt, o_im_alt) =
        x.clone()
            .mul_sub_mul_prec_val_ref_val_val(&y, z.clone(), w.clone(), prec_re, prec_im);
    assert_eq!(
        ComparableComplexBigExponentFloatRef(&z_alt),
        ComparableComplexBigExponentFloatRef(&r)
    );
    assert_eq!(o_re_alt, o_re);
    assert_eq!(o_im_alt, o_im);
    let (z_alt, o_re_alt, o_im_alt) =
        x.clone()
            .mul_sub_mul_prec_val_ref_val_ref(&y, z.clone(), &w, prec_re, prec_im);
    assert_eq!(
        ComparableComplexBigExponentFloatRef(&z_alt),
        ComparableComplexBigExponentFloatRef(&r)
    );
    assert_eq!(o_re_alt, o_re);
    assert_eq!(o_im_alt, o_im);
    let (z_alt, o_re_alt, o_im_alt) =
        x.clone()
            .mul_sub_mul_prec_val_ref_ref_val(&y, &z, w.clone(), prec_re, prec_im);
    assert_eq!(
        ComparableComplexBigExponentFloatRef(&z_alt),
        ComparableComplexBigExponentFloatRef(&r)
    );
    assert_eq!(o_re_alt, o_re);
    assert_eq!(o_im_alt, o_im);
    let (z_alt, o_re_alt, o_im_alt) = x
        .clone()
        .mul_sub_mul_prec_val_ref_ref_ref(&y, &z, &w, prec_re, prec_im);
    assert_eq!(
        ComparableComplexBigExponentFloatRef(&z_alt),
        ComparableComplexBigExponentFloatRef(&r)
    );
    assert_eq!(o_re_alt, o_re);
    assert_eq!(o_im_alt, o_im);
    let mut r_alt = x.clone();
    let (o_re_alt, o_im_alt) =
        r_alt.mul_sub_mul_prec_assign(y.clone(), z.clone(), w.clone(), prec_re, prec_im);
    assert_eq!(
        ComparableComplexBigExponentFloatRef(&r_alt),
        ComparableComplexBigExponentFloatRef(&r)
    );
    assert_eq!(o_re_alt, o_re);
    assert_eq!(o_im_alt, o_im);
    let mut r_alt = x.clone();
    let (o_re_alt, o_im_alt) =
        r_alt.mul_sub_mul_prec_assign_val_val_ref(y.clone(), z.clone(), &w, prec_re, prec_im);
    assert_eq!(
        ComparableComplexBigExponentFloatRef(&r_alt),
        ComparableComplexBigExponentFloatRef(&r)
    );
    assert_eq!(o_re_alt, o_re);
    assert_eq!(o_im_alt, o_im);
    let mut r_alt = x.clone();
    let (o_re_alt, o_im_alt) =
        r_alt.mul_sub_mul_prec_assign_val_ref_val(y.clone(), &z, w.clone(), prec_re, prec_im);
    assert_eq!(
        ComparableComplexBigExponentFloatRef(&r_alt),
        ComparableComplexBigExponentFloatRef(&r)
    );
    assert_eq!(o_re_alt, o_re);
    assert_eq!(o_im_alt, o_im);
    let mut r_alt = x.clone();
    let (o_re_alt, o_im_alt) =
        r_alt.mul_sub_mul_prec_assign_val_ref_ref(y.clone(), &z, &w, prec_re, prec_im);
    assert_eq!(
        ComparableComplexBigExponentFloatRef(&r_alt),
        ComparableComplexBigExponentFloatRef(&r)
    );
    assert_eq!(o_re_alt, o_re);
    assert_eq!(o_im_alt, o_im);
    let mut r_alt = x.clone();
    let (o_re_alt, o_im_alt) =
        r_alt.mul_sub_mul_prec_assign_ref_val_val(&y, z.clone(), w.clone(), prec_re, prec_im);
    assert_eq!(
        ComparableComplexBigExponentFloatRef(&r_alt),
        ComparableComplexBigExponentFloatRef(&r)
    );
    assert_eq!(o_re_alt, o_re);
    assert_eq!(o_im_alt, o_im);
    let mut r_alt = x.clone();
    let (o_re_alt, o_im_alt) =
        r_alt.mul_sub_mul_prec_assign_ref_val_ref(&y, z.clone(), &w, prec_re, prec_im);
    assert_eq!(
        ComparableComplexBigExponentFloatRef(&r_alt),
        ComparableComplexBigExponentFloatRef(&r)
    );
    assert_eq!(o_re_alt, o_re);
    assert_eq!(o_im_alt, o_im);
    let mut r_alt = x.clone();
    let (o_re_alt, o_im_alt) =
        r_alt.mul_sub_mul_prec_assign_ref_ref_val(&y, &z, w.clone(), prec_re, prec_im);
    assert_eq!(
        ComparableComplexBigExponentFloatRef(&r_alt),
        ComparableComplexBigExponentFloatRef(&r)
    );
    assert_eq!(o_re_alt, o_re);
    assert_eq!(o_im_alt, o_im);
    let mut r_alt = x.clone();
    let (o_re_alt, o_im_alt) =
        r_alt.mul_sub_mul_prec_assign_ref_ref_ref(&y, &z, &w, prec_re, prec_im);
    assert_eq!(
        ComparableComplexBigExponentFloatRef(&r_alt),
        ComparableComplexBigExponentFloatRef(&r)
    );
    assert_eq!(o_re_alt, o_re);
    assert_eq!(o_im_alt, o_im);
    let (z_alt, o_re_alt, o_im_alt) =
        x.mul_sub_mul_prec_round_ref_ref_ref_ref(&y, &z, &w, prec_re, prec_im, Nearest, Nearest);
    assert_eq!(
        ComparableComplexBigExponentFloatRef(&z_alt),
        ComparableComplexBigExponentFloatRef(&r)
    );
    assert_eq!(o_re_alt, o_re);
    assert_eq!(o_im_alt, o_im);
    // - rounding the exact result gives the same value
    if [&x, &y, &z, &w].into_iter().all(|t| {
        big_exponent_float_exponent_is_small(&t.real)
            && big_exponent_float_exponent_is_small(&t.imaginary)
    }) {
        let (z_alt, o_re_alt, o_im_alt) = (&x)
            .mul_sub_mul(&y, &z, &w)
            .round_to_prec_round(prec_re, prec_im, Nearest, Nearest);
        assert_eq!(
            ComparableComplexBigExponentFloatRef(&z_alt),
            ComparableComplexBigExponentFloatRef(&r)
        );
        assert_eq!(o_re_alt, o_re);
        assert_eq!(o_im_alt, o_im);
    }
    // - multiplication is commutative
    let (z_alt, o_re_alt, o_im_alt) =
        y.mul_sub_mul_prec_ref_ref_ref_ref(&x, &w, &z, prec_re, prec_im);
    assert_eq!(
        ComparableComplexBigExponentFloatRef(&z_alt),
        ComparableComplexBigExponentFloatRef(&r)
    );
    assert_eq!(o_re_alt, o_re);
    assert_eq!(o_im_alt, o_im);
    // - the same as adding the product of the negative
    let (z_alt, o_re_alt, o_im_alt) =
        x.mul_add_mul_prec_ref_ref_ref_ref(&y, &-&z, &w, prec_re, prec_im);
    assert_eq!(
        ComparableComplexBigExponentFloatRef(&z_alt),
        ComparableComplexBigExponentFloatRef(&r)
    );
    assert_eq!(o_re_alt, o_re);
    assert_eq!(o_im_alt, o_im);
}

#[test]
fn mul_sub_mul_prec_properties() {
    complex_big_exponent_float_quadruple_part_precs_gen().test_properties(mul_sub_mul_prec_helper);
}

#[test]
fn test_mul_sub_mul() {
    let test = |x, y, z, w, out: &str| {
        let x = ComplexBigExponentFloat::from_str(x).unwrap();
        let y = ComplexBigExponentFloat::from_str(y).unwrap();
        let z = ComplexBigExponentFloat::from_str(z).unwrap();
        let w = ComplexBigExponentFloat::from_str(w).unwrap();
        for r in [
            x.clone().mul_sub_mul(y.clone(), z.clone(), w.clone()),
            x.clone().mul_sub_mul(y.clone(), z.clone(), &w),
            x.clone().mul_sub_mul(y.clone(), &z, w.clone()),
            x.clone().mul_sub_mul(y.clone(), &z, &w),
            x.clone().mul_sub_mul(&y, z.clone(), w.clone()),
            x.clone().mul_sub_mul(&y, z.clone(), &w),
            x.clone().mul_sub_mul(&y, &z, w.clone()),
            x.clone().mul_sub_mul(&y, &z, &w),
            (&x).mul_sub_mul(&y, &z, &w),
        ] {
            assert!(r.is_valid());
            assert_eq!(r.to_string(), out);
        }
        let mut r = x.clone();
        r.mul_sub_mul_assign(y.clone(), z.clone(), w.clone());
        assert!(r.is_valid());
        assert_eq!(r.to_string(), out);
        let mut r = x.clone();
        r.mul_sub_mul_assign(y.clone(), z.clone(), &w);
        assert!(r.is_valid());
        assert_eq!(r.to_string(), out);
        let mut r = x.clone();
        r.mul_sub_mul_assign(y.clone(), &z, w.clone());
        assert!(r.is_valid());
        assert_eq!(r.to_string(), out);
        let mut r = x.clone();
        r.mul_sub_mul_assign(y.clone(), &z, &w);
        assert!(r.is_valid());
        assert_eq!(r.to_string(), out);
        let mut r = x.clone();
        r.mul_sub_mul_assign(&y, z.clone(), w.clone());
        assert!(r.is_valid());
        assert_eq!(r.to_string(), out);
        let mut r = x.clone();
        r.mul_sub_mul_assign(&y, z.clone(), &w);
        assert!(r.is_valid());
        assert_eq!(r.to_string(), out);
        let mut r = x.clone();
        r.mul_sub_mul_assign(&y, &z, w.clone());
        assert!(r.is_valid());
        assert_eq!(r.to_string(), out);
        let mut r = x.clone();
        r.mul_sub_mul_assign(&y, &z, &w);
        assert!(r.is_valid());
        assert_eq!(r.to_string(), out);
    };
    test(
        "0.33333333-2.7182818i",
        "1.4142136+3.1415927i",
        "-1.6180340+0.5i",
        "0.70710678+0.25i",
        "10.280261642506437-2.7460784241202796i",
    );
    test("0.0", "0.0", "0.0", "0.0", "0.0");
    test("-0.0", "1.0", "-0.0", "1.0", "0.0");
    test("0.0", "1.0", "-0.0", "1.0-0.0i", "0.0");
    test(
        "1.0+2.0i",
        "3.0+4.0i",
        "-1.0-2.0i",
        "3.0+4.0i",
        "-10.0+20.0i",
    );
    test("1.0+2.0i", "3.0+4.0i", "1.0+2.0i", "3.0+4.0i", "0.0");
    test("1.0+2.0i", "3.0+4.0i", "5.0", "1.0-2.0i", "-10.0+20.0i");
    test("Infinity", "1.0+1.0i", "1.0", "1.0", "Infinity+Infinity*i");
    test(
        "Infinity",
        "1.0+1.0i",
        "-Infinity",
        "1.0+1.0i",
        "Infinity+Infinity*i",
    );
    test("Infinity", "1.0+1.0i", "Infinity", "1.0+1.0i", "NaN+NaN*i");
    test("Infinity", "1.0", "1.0", "1.0", "Infinity+NaN*i");
    test("NaN", "1.0", "1.0", "1.0", "NaN+NaN*i");
    test("1.0", "1.0", "1.0+NaN*i", "1.0", "NaN+NaN*i");
    test(
        "1.0e-30",
        "1.0",
        "1.0+1.0i",
        "1.0",
        "-0.999999999999999999999999999999002-1.0i",
    );
    test(
        "1.0",
        "1.0",
        "1.0e-30",
        "1.0+1.0i",
        "0.999999999999999999999999999999002-9.984e-31i",
    );
    test(
        "0.0",
        "0.33333333-2.7182818i",
        "1.4142136+3.1415927i",
        "-1.6180340+0.5i",
        "3.859042047371155+4.3760970382297550i",
    );
    test(
        "0.33333333-2.7182818i",
        "1.4142136+3.1415927i",
        "0.0",
        "-1.6180340+0.5i",
        "9.01113883278930050-2.7970335371437991i",
    );
    test(
        "0.33333333-2.7182818i",
        "1.0",
        "1.4142136+3.1415927i",
        "1.0i",
        "3.474926040-4.13249540i",
    );
    test(
        "0.33333333-2.7182818i",
        "0.33333333-2.7182818i",
        "1.4142136+3.1415927i",
        "1.4142136+3.1415927i",
        "0.59165979660334433-10.697954105065447i",
    );
}

#[test]
fn mul_sub_mul_properties() {
    complex_big_exponent_float_quadruple_gen_var_1().test_properties(|(x, y, z, w)| {
        let r = (&x).mul_sub_mul(&y, &z, &w);
        assert!(r.is_valid());
        assert_eq!(
            ComparableComplexBigExponentFloatRef(&x.clone().mul_sub_mul(
                y.clone(),
                z.clone(),
                w.clone()
            )),
            ComparableComplexBigExponentFloatRef(&r)
        );
        assert_eq!(
            ComparableComplexBigExponentFloatRef(&x.clone().mul_sub_mul(y.clone(), z.clone(), &w)),
            ComparableComplexBigExponentFloatRef(&r)
        );
        assert_eq!(
            ComparableComplexBigExponentFloatRef(&x.clone().mul_sub_mul(y.clone(), &z, w.clone())),
            ComparableComplexBigExponentFloatRef(&r)
        );
        assert_eq!(
            ComparableComplexBigExponentFloatRef(&x.clone().mul_sub_mul(y.clone(), &z, &w)),
            ComparableComplexBigExponentFloatRef(&r)
        );
        assert_eq!(
            ComparableComplexBigExponentFloatRef(&x.clone().mul_sub_mul(&y, z.clone(), w.clone())),
            ComparableComplexBigExponentFloatRef(&r)
        );
        assert_eq!(
            ComparableComplexBigExponentFloatRef(&x.clone().mul_sub_mul(&y, z.clone(), &w)),
            ComparableComplexBigExponentFloatRef(&r)
        );
        assert_eq!(
            ComparableComplexBigExponentFloatRef(&x.clone().mul_sub_mul(&y, &z, w.clone())),
            ComparableComplexBigExponentFloatRef(&r)
        );
        assert_eq!(
            ComparableComplexBigExponentFloatRef(&x.clone().mul_sub_mul(&y, &z, &w)),
            ComparableComplexBigExponentFloatRef(&r)
        );
        let mut r_alt = x.clone();
        r_alt.mul_sub_mul_assign(y.clone(), z.clone(), w.clone());
        assert_eq!(
            ComparableComplexBigExponentFloatRef(&r_alt),
            ComparableComplexBigExponentFloatRef(&r)
        );
        let mut r_alt = x.clone();
        r_alt.mul_sub_mul_assign(y.clone(), z.clone(), &w);
        assert_eq!(
            ComparableComplexBigExponentFloatRef(&r_alt),
            ComparableComplexBigExponentFloatRef(&r)
        );
        let mut r_alt = x.clone();
        r_alt.mul_sub_mul_assign(y.clone(), &z, w.clone());
        assert_eq!(
            ComparableComplexBigExponentFloatRef(&r_alt),
            ComparableComplexBigExponentFloatRef(&r)
        );
        let mut r_alt = x.clone();
        r_alt.mul_sub_mul_assign(y.clone(), &z, &w);
        assert_eq!(
            ComparableComplexBigExponentFloatRef(&r_alt),
            ComparableComplexBigExponentFloatRef(&r)
        );
        let mut r_alt = x.clone();
        r_alt.mul_sub_mul_assign(&y, z.clone(), w.clone());
        assert_eq!(
            ComparableComplexBigExponentFloatRef(&r_alt),
            ComparableComplexBigExponentFloatRef(&r)
        );
        let mut r_alt = x.clone();
        r_alt.mul_sub_mul_assign(&y, z.clone(), &w);
        assert_eq!(
            ComparableComplexBigExponentFloatRef(&r_alt),
            ComparableComplexBigExponentFloatRef(&r)
        );
        let mut r_alt = x.clone();
        r_alt.mul_sub_mul_assign(&y, &z, w.clone());
        assert_eq!(
            ComparableComplexBigExponentFloatRef(&r_alt),
            ComparableComplexBigExponentFloatRef(&r)
        );
        let mut r_alt = x.clone();
        r_alt.mul_sub_mul_assign(&y, &z, &w);
        assert_eq!(
            ComparableComplexBigExponentFloatRef(&r_alt),
            ComparableComplexBigExponentFloatRef(&r)
        );
        if [&x, &y, &z, &w]
            .into_iter()
            .all(|t| t.real.is_finite() && t.imaginary.is_finite())
        {
            assert_eq!(
                ComparableComplexBigExponentFloatRef(&(&x * &y - &z * &w)),
                ComparableComplexBigExponentFloatRef(&r)
            );
        }
    });
}

#[test]
fn mul_sub_mul_extreme() {
    let test = |x, y, z, w, rm_re, rm_im, out: &str, o_re_out: Ordering, o_im_out: Ordering| {
        let x = ComplexBigExponentFloat::from_string_base(16, x).unwrap();
        let y = ComplexBigExponentFloat::from_string_base(16, y).unwrap();
        let z = ComplexBigExponentFloat::from_string_base(16, z).unwrap();
        let w = ComplexBigExponentFloat::from_string_base(16, w).unwrap();
        let (r, o_re, o_im) = x.mul_sub_mul_prec_round(y, z, w, 10, 5, rm_re, rm_im);
        assert!(r.is_valid());
        assert_eq!(r.to_string_base(16), out);
        assert_eq!(o_re, o_re_out);
        assert_eq!(o_im, o_im_out);
    };
    test(
        "1.0E+10000000000000000000000",
        "1.0E-10000000000000000000000+1.0i",
        "1.0",
        "1.0",
        Floor,
        Ceiling,
        "1.0E+10000000000000000000000i",
        Equal,
        Equal,
    );
    test(
        "1.0E+10000000000000000000000",
        "1.0E-10000000000000000000000+1.0i",
        "1.0",
        "1.0",
        Ceiling,
        Floor,
        "1.0E+10000000000000000000000i",
        Equal,
        Equal,
    );
    test(
        "1.0E+10000000000000000000000",
        "1.0E-10000000000000000000000+1.0i",
        "1.0",
        "1.0",
        Down,
        Up,
        "1.0E+10000000000000000000000i",
        Equal,
        Equal,
    );
    test(
        "1.0E+10000000000000000000000",
        "1.0E-10000000000000000000000+1.0i",
        "1.0",
        "1.0",
        Up,
        Down,
        "1.0E+10000000000000000000000i",
        Equal,
        Equal,
    );
    test(
        "1.0E+10000000000000000000000",
        "1.0E-10000000000000000000000+1.0i",
        "1.0",
        "1.0",
        Nearest,
        Nearest,
        "1.0E+10000000000000000000000i",
        Equal,
        Equal,
    );
    test(
        "1.0E+10000000000000000000000+1.0E-10000000000000000000000i",
        "1.0",
        "1.0E+10000000000000000000000",
        "1.0",
        Floor,
        Ceiling,
        "1.0E-10000000000000000000000i",
        Equal,
        Equal,
    );
    test(
        "1.0E+10000000000000000000000+1.0E-10000000000000000000000i",
        "1.0",
        "1.0E+10000000000000000000000",
        "1.0",
        Ceiling,
        Floor,
        "1.0E-10000000000000000000000i",
        Equal,
        Equal,
    );
    test(
        "1.0E+10000000000000000000000+1.0E-10000000000000000000000i",
        "1.0",
        "1.0E+10000000000000000000000",
        "1.0",
        Down,
        Up,
        "1.0E-10000000000000000000000i",
        Equal,
        Equal,
    );
    test(
        "1.0E+10000000000000000000000+1.0E-10000000000000000000000i",
        "1.0",
        "1.0E+10000000000000000000000",
        "1.0",
        Up,
        Down,
        "1.0E-10000000000000000000000i",
        Equal,
        Equal,
    );
    test(
        "1.0E+10000000000000000000000+1.0E-10000000000000000000000i",
        "1.0",
        "1.0E+10000000000000000000000",
        "1.0",
        Nearest,
        Nearest,
        "1.0E-10000000000000000000000i",
        Equal,
        Equal,
    );
    test(
        "1.0E+10000000000000000000000",
        "1.0E+10000000000000000000000",
        "-1.0E+10000000000000000000000",
        "1.0E+10000000000000000000000",
        Floor,
        Ceiling,
        "2.0E+20000000000000000000000",
        Equal,
        Equal,
    );
    test(
        "1.0E+10000000000000000000000",
        "1.0E+10000000000000000000000",
        "-1.0E+10000000000000000000000",
        "1.0E+10000000000000000000000",
        Ceiling,
        Floor,
        "2.0E+20000000000000000000000",
        Equal,
        Equal,
    );
    test(
        "1.0E+10000000000000000000000",
        "1.0E+10000000000000000000000",
        "-1.0E+10000000000000000000000",
        "1.0E+10000000000000000000000",
        Down,
        Up,
        "2.0E+20000000000000000000000",
        Equal,
        Equal,
    );
    test(
        "1.0E+10000000000000000000000",
        "1.0E+10000000000000000000000",
        "-1.0E+10000000000000000000000",
        "1.0E+10000000000000000000000",
        Up,
        Down,
        "2.0E+20000000000000000000000",
        Equal,
        Equal,
    );
    test(
        "1.0E+10000000000000000000000",
        "1.0E+10000000000000000000000",
        "-1.0E+10000000000000000000000",
        "1.0E+10000000000000000000000",
        Nearest,
        Nearest,
        "2.0E+20000000000000000000000",
        Equal,
        Equal,
    );
}
