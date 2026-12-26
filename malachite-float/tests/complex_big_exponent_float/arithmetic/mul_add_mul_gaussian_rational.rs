// Copyright © 2026 Mikhail Hogrefe
//
// This file is part of Malachite.
//
// Malachite is free software: you can redistribute it and/or modify it under the terms of the GNU
// Lesser General Public License (LGPL) as published by the Free Software Foundation; either version
// 3 of the License, or (at your option) any later version. See <https://www.gnu.org/licenses/>.

use core::str::FromStr;
use malachite_base::num::arithmetic::traits::MulAddMul;
use malachite_base::num::conversion::traits::{FromStringBase, ToStringBase};
use malachite_base::rounding_modes::RoundingMode::{self, *};
use malachite_float::ComplexBigExponentFloat;
use malachite_float::complex_big_exponent_float::ComparableComplexBigExponentFloatRef;
use malachite_float::test_util::big_exponent_float::big_exponent_float_exponent_is_small;
use malachite_float::test_util::generators::{
    complex_big_exponent_float_triple_gaussian_rational_part_precs_and_rms_gen_var_1,
    complex_big_exponent_float_triple_gaussian_rational_part_precs_gen,
};
use malachite_q::gaussian_rational::GaussianRational;
use std::cmp::Ordering::{self, *};

#[test]
fn test_mul_add_mul_gaussian_rational_prec_round() {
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
        let w = GaussianRational::from_str(w).unwrap();
        for (r, o_re, o_im) in [
            x.clone().mul_add_mul_gaussian_rational_prec_round(
                y.clone(),
                z.clone(),
                w.clone(),
                prec_re,
                prec_im,
                rm_re,
                rm_im,
            ),
            x.clone()
                .mul_add_mul_gaussian_rational_prec_round_val_val_val_ref(
                    y.clone(),
                    z.clone(),
                    &w,
                    prec_re,
                    prec_im,
                    rm_re,
                    rm_im,
                ),
            x.clone()
                .mul_add_mul_gaussian_rational_prec_round_val_val_ref_val(
                    y.clone(),
                    &z,
                    w.clone(),
                    prec_re,
                    prec_im,
                    rm_re,
                    rm_im,
                ),
            x.clone()
                .mul_add_mul_gaussian_rational_prec_round_val_val_ref_ref(
                    y.clone(),
                    &z,
                    &w,
                    prec_re,
                    prec_im,
                    rm_re,
                    rm_im,
                ),
            x.clone()
                .mul_add_mul_gaussian_rational_prec_round_val_ref_val_val(
                    &y,
                    z.clone(),
                    w.clone(),
                    prec_re,
                    prec_im,
                    rm_re,
                    rm_im,
                ),
            x.clone()
                .mul_add_mul_gaussian_rational_prec_round_val_ref_val_ref(
                    &y,
                    z.clone(),
                    &w,
                    prec_re,
                    prec_im,
                    rm_re,
                    rm_im,
                ),
            x.clone()
                .mul_add_mul_gaussian_rational_prec_round_val_ref_ref_val(
                    &y,
                    &z,
                    w.clone(),
                    prec_re,
                    prec_im,
                    rm_re,
                    rm_im,
                ),
            x.clone()
                .mul_add_mul_gaussian_rational_prec_round_val_ref_ref_ref(
                    &y, &z, &w, prec_re, prec_im, rm_re, rm_im,
                ),
            x.mul_add_mul_gaussian_rational_prec_round_ref_ref_ref_ref(
                &y, &z, &w, prec_re, prec_im, rm_re, rm_im,
            ),
        ] {
            assert!(r.is_valid());
            assert_eq!(r.to_string(), out);
            assert_eq!(o_re, o_re_out);
            assert_eq!(o_im, o_im_out);
        }
        let mut r = x.clone();
        let (o_re, o_im) = r.mul_add_mul_gaussian_rational_prec_round_assign(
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
        let (o_re, o_im) = r.mul_add_mul_gaussian_rational_prec_round_assign_val_val_ref(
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
        let (o_re, o_im) = r.mul_add_mul_gaussian_rational_prec_round_assign_val_ref_val(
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
        let (o_re, o_im) = r.mul_add_mul_gaussian_rational_prec_round_assign_val_ref_ref(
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
        let (o_re, o_im) = r.mul_add_mul_gaussian_rational_prec_round_assign_ref_val_val(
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
        let (o_re, o_im) = r.mul_add_mul_gaussian_rational_prec_round_assign_ref_val_ref(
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
        let (o_re, o_im) = r.mul_add_mul_gaussian_rational_prec_round_assign_ref_ref_val(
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
        let (o_re, o_im) = r.mul_add_mul_gaussian_rational_prec_round_assign_ref_ref_ref(
            &y, &z, &w, prec_re, prec_im, rm_re, rm_im,
        );
        assert!(r.is_valid());
        assert_eq!(r.to_string(), out);
        assert_eq!(o_re, o_re_out);
        assert_eq!(o_im, o_im_out);
    };
    test(
        "0.33333333-2.7182818i",
        "1.4142136+3.1415927i",
        "-1.6180340+0.5i",
        "-2/3+5i/7",
        1,
        1,
        Floor,
        Ceiling,
        "8.0-4.0i",
        Less,
        Greater,
    );
    test(
        "0.33333333-2.7182818i",
        "1.4142136+3.1415927i",
        "-1.6180340+0.5i",
        "-2/3+5i/7",
        1,
        1,
        Ceiling,
        Floor,
        "16.0-8.0i",
        Greater,
        Less,
    );
    test(
        "0.33333333-2.7182818i",
        "1.4142136+3.1415927i",
        "-1.6180340+0.5i",
        "-2/3+5i/7",
        1,
        1,
        Down,
        Up,
        "8.0-8.0i",
        Less,
        Less,
    );
    test(
        "0.33333333-2.7182818i",
        "1.4142136+3.1415927i",
        "-1.6180340+0.5i",
        "-2/3+5i/7",
        1,
        1,
        Up,
        Down,
        "16.0-4.0i",
        Greater,
        Greater,
    );
    test(
        "0.33333333-2.7182818i",
        "1.4142136+3.1415927i",
        "-1.6180340+0.5i",
        "-2/3+5i/7",
        1,
        1,
        Nearest,
        Nearest,
        "8.0-4.0i",
        Less,
        Greater,
    );
    test(
        "0.33333333-2.7182818i",
        "1.4142136+3.1415927i",
        "-1.6180340+0.5i",
        "-2/3+5i/7",
        1,
        100,
        Floor,
        Ceiling,
        "8.0-4.286105445595061072406819914162i",
        Less,
        Greater,
    );
    test(
        "0.33333333-2.7182818i",
        "1.4142136+3.1415927i",
        "-1.6180340+0.5i",
        "-2/3+5i/7",
        1,
        100,
        Ceiling,
        Floor,
        "16.0-4.2861054455950610724068199141684i",
        Greater,
        Less,
    );
    test(
        "0.33333333-2.7182818i",
        "1.4142136+3.1415927i",
        "-1.6180340+0.5i",
        "-2/3+5i/7",
        1,
        100,
        Down,
        Up,
        "8.0-4.2861054455950610724068199141684i",
        Less,
        Less,
    );
    test(
        "0.33333333-2.7182818i",
        "1.4142136+3.1415927i",
        "-1.6180340+0.5i",
        "-2/3+5i/7",
        1,
        100,
        Up,
        Down,
        "16.0-4.286105445595061072406819914162i",
        Greater,
        Greater,
    );
    test(
        "0.33333333-2.7182818i",
        "1.4142136+3.1415927i",
        "-1.6180340+0.5i",
        "-2/3+5i/7",
        1,
        100,
        Nearest,
        Nearest,
        "8.0-4.286105445595061072406819914162i",
        Less,
        Greater,
    );
    test(
        "0.33333333-2.7182818i",
        "1.4142136+3.1415927i",
        "-1.6180340+0.5i",
        "-2/3+5i/7",
        100,
        1,
        Floor,
        Ceiling,
        "9.7326853124231767568273556077768-4.0i",
        Less,
        Greater,
    );
    test(
        "0.33333333-2.7182818i",
        "1.4142136+3.1415927i",
        "-1.6180340+0.5i",
        "-2/3+5i/7",
        100,
        1,
        Ceiling,
        Floor,
        "9.732685312423176756827355607789-8.0i",
        Greater,
        Less,
    );
    test(
        "0.33333333-2.7182818i",
        "1.4142136+3.1415927i",
        "-1.6180340+0.5i",
        "-2/3+5i/7",
        100,
        1,
        Down,
        Up,
        "9.7326853124231767568273556077768-8.0i",
        Less,
        Less,
    );
    test(
        "0.33333333-2.7182818i",
        "1.4142136+3.1415927i",
        "-1.6180340+0.5i",
        "-2/3+5i/7",
        100,
        1,
        Up,
        Down,
        "9.732685312423176756827355607789-4.0i",
        Greater,
        Greater,
    );
    test(
        "0.33333333-2.7182818i",
        "1.4142136+3.1415927i",
        "-1.6180340+0.5i",
        "-2/3+5i/7",
        100,
        1,
        Nearest,
        Nearest,
        "9.7326853124231767568273556077768-4.0i",
        Less,
        Greater,
    );
    test(
        "0.33333333-2.7182818i",
        "1.4142136+3.1415927i",
        "-1.6180340+0.5i",
        "-2/3+5i/7",
        20,
        53,
        Floor,
        Ceiling,
        "9.7326813-4.2861054455950605i",
        Less,
        Greater,
    );
    test(
        "0.33333333-2.7182818i",
        "1.4142136+3.1415927i",
        "-1.6180340+0.5i",
        "-2/3+5i/7",
        20,
        53,
        Ceiling,
        Floor,
        "9.732697-4.2861054455950613i",
        Greater,
        Less,
    );
    test(
        "0.33333333-2.7182818i",
        "1.4142136+3.1415927i",
        "-1.6180340+0.5i",
        "-2/3+5i/7",
        20,
        53,
        Down,
        Up,
        "9.7326813-4.2861054455950613i",
        Less,
        Less,
    );
    test(
        "0.33333333-2.7182818i",
        "1.4142136+3.1415927i",
        "-1.6180340+0.5i",
        "-2/3+5i/7",
        20,
        53,
        Up,
        Down,
        "9.732697-4.2861054455950605i",
        Greater,
        Greater,
    );
    test(
        "0.33333333-2.7182818i",
        "1.4142136+3.1415927i",
        "-1.6180340+0.5i",
        "-2/3+5i/7",
        20,
        53,
        Nearest,
        Nearest,
        "9.7326813-4.2861054455950613i",
        Less,
        Less,
    );
    test(
        "0.0", "0.0", "0.0", "0", 10, 5, Nearest, Floor, "0.0", Equal, Equal,
    );
    test(
        "-0.0", "1.0", "-0.0", "1", 10, 5, Nearest, Floor, "0.0", Equal, Equal,
    );
    test(
        "-0.0", "1.0", "-0.0", "0", 10, 5, Nearest, Floor, "0.0", Equal, Equal,
    );
    test(
        "0.0", "1.0", "-0.0", "1-i", 10, 5, Nearest, Floor, "0.0", Equal, Equal,
    );
    test(
        "1.0+2.0i",
        "3.0+4.0i",
        "-1.0-2.0i",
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
        "1.0+2.0i",
        "3.0+4.0i",
        "1.0+2.0i",
        "3+4i",
        10,
        5,
        Nearest,
        Floor,
        "-10.0+20.0i",
        Equal,
        Equal,
    );
    test(
        "1.0", "1.0+1.0i", "3.0", "1/3+i/3", 10, 5, Nearest, Floor, "2.0+2.0i", Equal, Equal,
    );
    test(
        "1.0", "1.0+1.0i", "-3.0", "1/3+i/3", 10, 5, Nearest, Floor, "0.0", Equal, Equal,
    );
    test(
        "1.0+2.0i",
        "3.0+4.0i",
        "5.0",
        "1/3-2i/7",
        10,
        5,
        Nearest,
        Floor,
        "-3.3320+8.50i",
        Greater,
        Less,
    );
    test(
        "Infinity",
        "1.0+1.0i",
        "1.0",
        "1/3",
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
        "Infinity",
        "1.0+1.0i",
        "Infinity",
        "1/3+i",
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
        "1.0",
        "1.0",
        "1",
        10,
        5,
        Nearest,
        Floor,
        "Infinity+NaN*i",
        Equal,
        Equal,
    );
    test(
        "1.0",
        "1.0",
        "Infinity",
        "1/3",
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
        "1.0",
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
        "1.0",
        "1.0+1.0i",
        "1/3",
        10,
        5,
        Nearest,
        Floor,
        "0.33350+0.328i",
        Greater,
        Less,
    );
    test(
        "1.0",
        "1.0",
        "1.0e-30",
        "1/3+i/7",
        10,
        5,
        Nearest,
        Floor,
        "1.0+1.42e-31i",
        Less,
        Less,
    );
    test(
        "0.0",
        "0.33333333-2.7182818i",
        "1.4142136+3.1415927i",
        "-2/3+5i/7",
        10,
        5,
        Nearest,
        Floor,
        "-3.19-1.12i",
        Less,
        Less,
    );
    test(
        "0.33333333-2.7182818i",
        "1.4142136+3.1415927i",
        "0.0",
        "-2/3+5i/7",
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
        "1.4142136+3.1415927i",
        "-1.6180340+0.5i",
        "0",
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
        "i/3",
        10,
        5,
        Nearest,
        Floor,
        "-0.71387-2.25i",
        Less,
        Less,
    );
    test(
        "0.33333333-2.7182818i",
        "0.33333333-2.7182818i",
        "1.4142136+3.1415927i",
        "22/7",
        10,
        5,
        Nearest,
        Floor,
        "-2.8320+8.0i",
        Greater,
        Less,
    );
    test(
        "0.0", "0.0", "0.0", "0", 10, 5, Floor, Nearest, "0.0", Equal, Equal,
    );
    test(
        "-0.0", "1.0", "-0.0", "1", 10, 5, Floor, Nearest, "0.0", Equal, Equal,
    );
    test(
        "-0.0", "1.0", "-0.0", "0", 10, 5, Floor, Nearest, "0.0", Equal, Equal,
    );
    test(
        "0.0", "1.0", "-0.0", "1-i", 10, 5, Floor, Nearest, "0.0", Equal, Equal,
    );
    test(
        "1.0+2.0i",
        "3.0+4.0i",
        "-1.0-2.0i",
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
        "1.0+2.0i",
        "3.0+4.0i",
        "1.0+2.0i",
        "3+4i",
        10,
        5,
        Floor,
        Nearest,
        "-10.0+20.0i",
        Equal,
        Equal,
    );
    test(
        "1.0", "1.0+1.0i", "3.0", "1/3+i/3", 10, 5, Floor, Nearest, "2.0+2.0i", Equal, Equal,
    );
    test(
        "1.0", "1.0+1.0i", "-3.0", "1/3+i/3", 10, 5, Floor, Nearest, "0.0", Equal, Equal,
    );
    test(
        "1.0+2.0i",
        "3.0+4.0i",
        "5.0",
        "1/3-2i/7",
        10,
        5,
        Floor,
        Nearest,
        "-3.336+8.50i",
        Less,
        Less,
    );
    test(
        "Infinity",
        "1.0+1.0i",
        "1.0",
        "1/3",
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
        "1/3+i",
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
        "1.0+1.0i",
        "Infinity",
        "1/3+i",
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
        "1.0",
        "1.0",
        "1",
        10,
        5,
        Floor,
        Nearest,
        "Infinity+NaN*i",
        Equal,
        Equal,
    );
    test(
        "1.0",
        "1.0",
        "Infinity",
        "1/3",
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
        "1.0",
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
        "1.0",
        "1.0+1.0i",
        "1/3",
        10,
        5,
        Floor,
        Nearest,
        "0.3330+0.328i",
        Less,
        Less,
    );
    test(
        "1.0",
        "1.0",
        "1.0e-30",
        "1/3+i/7",
        10,
        5,
        Floor,
        Nearest,
        "1.0+1.42e-31i",
        Less,
        Less,
    );
    test(
        "0.0",
        "0.33333333-2.7182818i",
        "1.4142136+3.1415927i",
        "-2/3+5i/7",
        10,
        5,
        Floor,
        Nearest,
        "-3.19-1.06i",
        Less,
        Greater,
    );
    test(
        "0.33333333-2.7182818i",
        "1.4142136+3.1415927i",
        "0.0",
        "-2/3+5i/7",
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
        "1.4142136+3.1415927i",
        "-1.6180340+0.5i",
        "0",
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
        "i/3",
        10,
        5,
        Floor,
        Nearest,
        "-0.71387-2.25i",
        Less,
        Less,
    );
    test(
        "0.33333333-2.7182818i",
        "0.33333333-2.7182818i",
        "1.4142136+3.1415927i",
        "22/7",
        10,
        5,
        Floor,
        Nearest,
        "-2.836+8.0i",
        Less,
        Less,
    );
    test(
        "1.0+2.0i",
        "3.0+4.0i",
        "1.0",
        "2+i",
        3,
        4,
        Exact,
        Exact,
        "-3.0+11.0i",
        Equal,
        Equal,
    );
    test(
        "1.0",
        "1.0",
        "3.0+6.0i",
        "-1/3+i/3",
        3,
        4,
        Exact,
        Exact,
        "-2.0-1.0i",
        Equal,
        Equal,
    );
}

#[test]
fn test_mul_add_mul_gaussian_rational_prec() {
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
        let w = GaussianRational::from_str(w).unwrap();
        for (r, o_re, o_im) in [
            x.clone().mul_add_mul_gaussian_rational_prec(
                y.clone(),
                z.clone(),
                w.clone(),
                prec_re,
                prec_im,
            ),
            x.clone()
                .mul_add_mul_gaussian_rational_prec_val_val_val_ref(
                    y.clone(),
                    z.clone(),
                    &w,
                    prec_re,
                    prec_im,
                ),
            x.clone()
                .mul_add_mul_gaussian_rational_prec_val_val_ref_val(
                    y.clone(),
                    &z,
                    w.clone(),
                    prec_re,
                    prec_im,
                ),
            x.clone()
                .mul_add_mul_gaussian_rational_prec_val_val_ref_ref(
                    y.clone(),
                    &z,
                    &w,
                    prec_re,
                    prec_im,
                ),
            x.clone()
                .mul_add_mul_gaussian_rational_prec_val_ref_val_val(
                    &y,
                    z.clone(),
                    w.clone(),
                    prec_re,
                    prec_im,
                ),
            x.clone()
                .mul_add_mul_gaussian_rational_prec_val_ref_val_ref(
                    &y,
                    z.clone(),
                    &w,
                    prec_re,
                    prec_im,
                ),
            x.clone()
                .mul_add_mul_gaussian_rational_prec_val_ref_ref_val(
                    &y,
                    &z,
                    w.clone(),
                    prec_re,
                    prec_im,
                ),
            x.clone()
                .mul_add_mul_gaussian_rational_prec_val_ref_ref_ref(&y, &z, &w, prec_re, prec_im),
            x.mul_add_mul_gaussian_rational_prec_ref_ref_ref_ref(&y, &z, &w, prec_re, prec_im),
        ] {
            assert!(r.is_valid());
            assert_eq!(r.to_string(), out);
            assert_eq!(o_re, o_re_out);
            assert_eq!(o_im, o_im_out);
        }
        let mut r = x.clone();
        let (o_re, o_im) = r.mul_add_mul_gaussian_rational_prec_assign(
            y.clone(),
            z.clone(),
            w.clone(),
            prec_re,
            prec_im,
        );
        assert!(r.is_valid());
        assert_eq!(r.to_string(), out);
        assert_eq!(o_re, o_re_out);
        assert_eq!(o_im, o_im_out);
        let mut r = x.clone();
        let (o_re, o_im) = r.mul_add_mul_gaussian_rational_prec_assign_val_val_ref(
            y.clone(),
            z.clone(),
            &w,
            prec_re,
            prec_im,
        );
        assert!(r.is_valid());
        assert_eq!(r.to_string(), out);
        assert_eq!(o_re, o_re_out);
        assert_eq!(o_im, o_im_out);
        let mut r = x.clone();
        let (o_re, o_im) = r.mul_add_mul_gaussian_rational_prec_assign_val_ref_val(
            y.clone(),
            &z,
            w.clone(),
            prec_re,
            prec_im,
        );
        assert!(r.is_valid());
        assert_eq!(r.to_string(), out);
        assert_eq!(o_re, o_re_out);
        assert_eq!(o_im, o_im_out);
        let mut r = x.clone();
        let (o_re, o_im) = r.mul_add_mul_gaussian_rational_prec_assign_val_ref_ref(
            y.clone(),
            &z,
            &w,
            prec_re,
            prec_im,
        );
        assert!(r.is_valid());
        assert_eq!(r.to_string(), out);
        assert_eq!(o_re, o_re_out);
        assert_eq!(o_im, o_im_out);
        let mut r = x.clone();
        let (o_re, o_im) = r.mul_add_mul_gaussian_rational_prec_assign_ref_val_val(
            &y,
            z.clone(),
            w.clone(),
            prec_re,
            prec_im,
        );
        assert!(r.is_valid());
        assert_eq!(r.to_string(), out);
        assert_eq!(o_re, o_re_out);
        assert_eq!(o_im, o_im_out);
        let mut r = x.clone();
        let (o_re, o_im) = r.mul_add_mul_gaussian_rational_prec_assign_ref_val_ref(
            &y,
            z.clone(),
            &w,
            prec_re,
            prec_im,
        );
        assert!(r.is_valid());
        assert_eq!(r.to_string(), out);
        assert_eq!(o_re, o_re_out);
        assert_eq!(o_im, o_im_out);
        let mut r = x.clone();
        let (o_re, o_im) = r.mul_add_mul_gaussian_rational_prec_assign_ref_ref_val(
            &y,
            &z,
            w.clone(),
            prec_re,
            prec_im,
        );
        assert!(r.is_valid());
        assert_eq!(r.to_string(), out);
        assert_eq!(o_re, o_re_out);
        assert_eq!(o_im, o_im_out);
        let mut r = x.clone();
        let (o_re, o_im) =
            r.mul_add_mul_gaussian_rational_prec_assign_ref_ref_ref(&y, &z, &w, prec_re, prec_im);
        assert!(r.is_valid());
        assert_eq!(r.to_string(), out);
        assert_eq!(o_re, o_re_out);
        assert_eq!(o_im, o_im_out);
    };
    test(
        "0.33333333-2.7182818i",
        "1.4142136+3.1415927i",
        "-1.6180340+0.5i",
        "-2/3+5i/7",
        1,
        1,
        "8.0-4.0i",
        Less,
        Greater,
    );
    test(
        "0.33333333-2.7182818i",
        "1.4142136+3.1415927i",
        "-1.6180340+0.5i",
        "-2/3+5i/7",
        1,
        100,
        "8.0-4.286105445595061072406819914162i",
        Less,
        Greater,
    );
    test(
        "0.33333333-2.7182818i",
        "1.4142136+3.1415927i",
        "-1.6180340+0.5i",
        "-2/3+5i/7",
        100,
        1,
        "9.7326853124231767568273556077768-4.0i",
        Less,
        Greater,
    );
    test(
        "0.33333333-2.7182818i",
        "1.4142136+3.1415927i",
        "-1.6180340+0.5i",
        "-2/3+5i/7",
        20,
        53,
        "9.7326813-4.2861054455950613i",
        Less,
        Less,
    );
    test("0.0", "0.0", "0.0", "0", 10, 5, "0.0", Equal, Equal);
    test("-0.0", "1.0", "-0.0", "1", 10, 5, "0.0", Equal, Equal);
    test("-0.0", "1.0", "-0.0", "0", 10, 5, "0.0", Equal, Equal);
    test("0.0", "1.0", "-0.0", "1-i", 10, 5, "0.0", Equal, Equal);
    test(
        "1.0+2.0i",
        "3.0+4.0i",
        "-1.0-2.0i",
        "3+4i",
        10,
        5,
        "0.0",
        Equal,
        Equal,
    );
    test(
        "1.0+2.0i",
        "3.0+4.0i",
        "1.0+2.0i",
        "3+4i",
        10,
        5,
        "-10.0+20.0i",
        Equal,
        Equal,
    );
    test(
        "1.0", "1.0+1.0i", "3.0", "1/3+i/3", 10, 5, "2.0+2.0i", Equal, Equal,
    );
    test(
        "1.0", "1.0+1.0i", "-3.0", "1/3+i/3", 10, 5, "0.0", Equal, Equal,
    );
    test(
        "1.0+2.0i",
        "3.0+4.0i",
        "5.0",
        "1/3-2i/7",
        10,
        5,
        "-3.3320+8.50i",
        Greater,
        Less,
    );
    test(
        "Infinity",
        "1.0+1.0i",
        "1.0",
        "1/3",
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
        "1/3+i",
        10,
        5,
        "NaN+NaN*i",
        Equal,
        Equal,
    );
    test(
        "Infinity",
        "1.0+1.0i",
        "Infinity",
        "1/3+i",
        10,
        5,
        "Infinity+Infinity*i",
        Equal,
        Equal,
    );
    test(
        "Infinity",
        "1.0",
        "1.0",
        "1",
        10,
        5,
        "Infinity+NaN*i",
        Equal,
        Equal,
    );
    test(
        "1.0",
        "1.0",
        "Infinity",
        "1/3",
        10,
        5,
        "Infinity+NaN*i",
        Equal,
        Equal,
    );
    test("NaN", "1.0", "1.0", "1/3", 10, 5, "NaN+NaN*i", Equal, Equal);
    test(
        "1.0",
        "1.0",
        "1.0+NaN*i",
        "1/3",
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
        "1/3",
        10,
        5,
        "0.33350+0.328i",
        Greater,
        Less,
    );
    test(
        "1.0",
        "1.0",
        "1.0e-30",
        "1/3+i/7",
        10,
        5,
        "1.0+1.42e-31i",
        Less,
        Less,
    );
    test(
        "0.0",
        "0.33333333-2.7182818i",
        "1.4142136+3.1415927i",
        "-2/3+5i/7",
        10,
        5,
        "-3.19-1.06i",
        Less,
        Greater,
    );
    test(
        "0.33333333-2.7182818i",
        "1.4142136+3.1415927i",
        "0.0",
        "-2/3+5i/7",
        10,
        5,
        "9.0156-2.75i",
        Greater,
        Greater,
    );
    test(
        "0.33333333-2.7182818i",
        "1.4142136+3.1415927i",
        "-1.6180340+0.5i",
        "0",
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
        "i/3",
        10,
        5,
        "-0.71387-2.25i",
        Less,
        Less,
    );
    test(
        "0.33333333-2.7182818i",
        "0.33333333-2.7182818i",
        "1.4142136+3.1415927i",
        "22/7",
        10,
        5,
        "-2.8320+8.0i",
        Greater,
        Less,
    );
}

#[test]
#[should_panic]
fn mul_add_mul_gaussian_rational_prec_round_fail_1() {
    let x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    let y = ComplexBigExponentFloat::from_str("1.4142136+3.1415927i").unwrap();
    let z = ComplexBigExponentFloat::from_str("-1.6180340+0.5i").unwrap();
    let w = GaussianRational::from_str("-2/3+5i/7").unwrap();
    x.mul_add_mul_gaussian_rational_prec_round(y, z, w, 0, 10, Floor, Floor);
}

#[test]
#[should_panic]
fn mul_add_mul_gaussian_rational_prec_round_val_val_val_ref_fail_1() {
    let x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    let y = ComplexBigExponentFloat::from_str("1.4142136+3.1415927i").unwrap();
    let z = ComplexBigExponentFloat::from_str("-1.6180340+0.5i").unwrap();
    let w = GaussianRational::from_str("-2/3+5i/7").unwrap();
    x.mul_add_mul_gaussian_rational_prec_round_val_val_val_ref(y, z, &w, 0, 10, Floor, Floor);
}

#[test]
#[should_panic]
fn mul_add_mul_gaussian_rational_prec_round_val_val_ref_val_fail_1() {
    let x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    let y = ComplexBigExponentFloat::from_str("1.4142136+3.1415927i").unwrap();
    let z = ComplexBigExponentFloat::from_str("-1.6180340+0.5i").unwrap();
    let w = GaussianRational::from_str("-2/3+5i/7").unwrap();
    x.mul_add_mul_gaussian_rational_prec_round_val_val_ref_val(y, &z, w, 0, 10, Floor, Floor);
}

#[test]
#[should_panic]
fn mul_add_mul_gaussian_rational_prec_round_val_val_ref_ref_fail_1() {
    let x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    let y = ComplexBigExponentFloat::from_str("1.4142136+3.1415927i").unwrap();
    let z = ComplexBigExponentFloat::from_str("-1.6180340+0.5i").unwrap();
    let w = GaussianRational::from_str("-2/3+5i/7").unwrap();
    x.mul_add_mul_gaussian_rational_prec_round_val_val_ref_ref(y, &z, &w, 0, 10, Floor, Floor);
}

#[test]
#[should_panic]
fn mul_add_mul_gaussian_rational_prec_round_val_ref_val_val_fail_1() {
    let x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    let y = ComplexBigExponentFloat::from_str("1.4142136+3.1415927i").unwrap();
    let z = ComplexBigExponentFloat::from_str("-1.6180340+0.5i").unwrap();
    let w = GaussianRational::from_str("-2/3+5i/7").unwrap();
    x.mul_add_mul_gaussian_rational_prec_round_val_ref_val_val(&y, z, w, 0, 10, Floor, Floor);
}

#[test]
#[should_panic]
fn mul_add_mul_gaussian_rational_prec_round_val_ref_val_ref_fail_1() {
    let x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    let y = ComplexBigExponentFloat::from_str("1.4142136+3.1415927i").unwrap();
    let z = ComplexBigExponentFloat::from_str("-1.6180340+0.5i").unwrap();
    let w = GaussianRational::from_str("-2/3+5i/7").unwrap();
    x.mul_add_mul_gaussian_rational_prec_round_val_ref_val_ref(&y, z, &w, 0, 10, Floor, Floor);
}

#[test]
#[should_panic]
fn mul_add_mul_gaussian_rational_prec_round_val_ref_ref_val_fail_1() {
    let x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    let y = ComplexBigExponentFloat::from_str("1.4142136+3.1415927i").unwrap();
    let z = ComplexBigExponentFloat::from_str("-1.6180340+0.5i").unwrap();
    let w = GaussianRational::from_str("-2/3+5i/7").unwrap();
    x.mul_add_mul_gaussian_rational_prec_round_val_ref_ref_val(&y, &z, w, 0, 10, Floor, Floor);
}

#[test]
#[should_panic]
fn mul_add_mul_gaussian_rational_prec_round_val_ref_ref_ref_fail_1() {
    let x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    let y = ComplexBigExponentFloat::from_str("1.4142136+3.1415927i").unwrap();
    let z = ComplexBigExponentFloat::from_str("-1.6180340+0.5i").unwrap();
    let w = GaussianRational::from_str("-2/3+5i/7").unwrap();
    x.mul_add_mul_gaussian_rational_prec_round_val_ref_ref_ref(&y, &z, &w, 0, 10, Floor, Floor);
}

#[test]
#[should_panic]
fn mul_add_mul_gaussian_rational_prec_round_ref_ref_ref_ref_fail_1() {
    let x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    let y = ComplexBigExponentFloat::from_str("1.4142136+3.1415927i").unwrap();
    let z = ComplexBigExponentFloat::from_str("-1.6180340+0.5i").unwrap();
    let w = GaussianRational::from_str("-2/3+5i/7").unwrap();
    x.mul_add_mul_gaussian_rational_prec_round_ref_ref_ref_ref(&y, &z, &w, 0, 10, Floor, Floor);
}

#[test]
#[should_panic]
fn mul_add_mul_gaussian_rational_prec_round_assign_fail_1() {
    let mut x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    let y = ComplexBigExponentFloat::from_str("1.4142136+3.1415927i").unwrap();
    let z = ComplexBigExponentFloat::from_str("-1.6180340+0.5i").unwrap();
    let w = GaussianRational::from_str("-2/3+5i/7").unwrap();
    x.mul_add_mul_gaussian_rational_prec_round_assign(y, z, w, 0, 10, Floor, Floor);
}

#[test]
#[should_panic]
fn mul_add_mul_gaussian_rational_prec_round_assign_val_val_ref_fail_1() {
    let mut x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    let y = ComplexBigExponentFloat::from_str("1.4142136+3.1415927i").unwrap();
    let z = ComplexBigExponentFloat::from_str("-1.6180340+0.5i").unwrap();
    let w = GaussianRational::from_str("-2/3+5i/7").unwrap();
    x.mul_add_mul_gaussian_rational_prec_round_assign_val_val_ref(y, z, &w, 0, 10, Floor, Floor);
}

#[test]
#[should_panic]
fn mul_add_mul_gaussian_rational_prec_round_assign_val_ref_val_fail_1() {
    let mut x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    let y = ComplexBigExponentFloat::from_str("1.4142136+3.1415927i").unwrap();
    let z = ComplexBigExponentFloat::from_str("-1.6180340+0.5i").unwrap();
    let w = GaussianRational::from_str("-2/3+5i/7").unwrap();
    x.mul_add_mul_gaussian_rational_prec_round_assign_val_ref_val(y, &z, w, 0, 10, Floor, Floor);
}

#[test]
#[should_panic]
fn mul_add_mul_gaussian_rational_prec_round_assign_val_ref_ref_fail_1() {
    let mut x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    let y = ComplexBigExponentFloat::from_str("1.4142136+3.1415927i").unwrap();
    let z = ComplexBigExponentFloat::from_str("-1.6180340+0.5i").unwrap();
    let w = GaussianRational::from_str("-2/3+5i/7").unwrap();
    x.mul_add_mul_gaussian_rational_prec_round_assign_val_ref_ref(y, &z, &w, 0, 10, Floor, Floor);
}

#[test]
#[should_panic]
fn mul_add_mul_gaussian_rational_prec_round_assign_ref_val_val_fail_1() {
    let mut x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    let y = ComplexBigExponentFloat::from_str("1.4142136+3.1415927i").unwrap();
    let z = ComplexBigExponentFloat::from_str("-1.6180340+0.5i").unwrap();
    let w = GaussianRational::from_str("-2/3+5i/7").unwrap();
    x.mul_add_mul_gaussian_rational_prec_round_assign_ref_val_val(&y, z, w, 0, 10, Floor, Floor);
}

#[test]
#[should_panic]
fn mul_add_mul_gaussian_rational_prec_round_assign_ref_val_ref_fail_1() {
    let mut x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    let y = ComplexBigExponentFloat::from_str("1.4142136+3.1415927i").unwrap();
    let z = ComplexBigExponentFloat::from_str("-1.6180340+0.5i").unwrap();
    let w = GaussianRational::from_str("-2/3+5i/7").unwrap();
    x.mul_add_mul_gaussian_rational_prec_round_assign_ref_val_ref(&y, z, &w, 0, 10, Floor, Floor);
}

#[test]
#[should_panic]
fn mul_add_mul_gaussian_rational_prec_round_assign_ref_ref_val_fail_1() {
    let mut x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    let y = ComplexBigExponentFloat::from_str("1.4142136+3.1415927i").unwrap();
    let z = ComplexBigExponentFloat::from_str("-1.6180340+0.5i").unwrap();
    let w = GaussianRational::from_str("-2/3+5i/7").unwrap();
    x.mul_add_mul_gaussian_rational_prec_round_assign_ref_ref_val(&y, &z, w, 0, 10, Floor, Floor);
}

#[test]
#[should_panic]
fn mul_add_mul_gaussian_rational_prec_round_assign_ref_ref_ref_fail_1() {
    let mut x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    let y = ComplexBigExponentFloat::from_str("1.4142136+3.1415927i").unwrap();
    let z = ComplexBigExponentFloat::from_str("-1.6180340+0.5i").unwrap();
    let w = GaussianRational::from_str("-2/3+5i/7").unwrap();
    x.mul_add_mul_gaussian_rational_prec_round_assign_ref_ref_ref(&y, &z, &w, 0, 10, Floor, Floor);
}

#[test]
#[should_panic]
fn mul_add_mul_gaussian_rational_prec_round_fail_2() {
    let x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    let y = ComplexBigExponentFloat::from_str("1.4142136+3.1415927i").unwrap();
    let z = ComplexBigExponentFloat::from_str("-1.6180340+0.5i").unwrap();
    let w = GaussianRational::from_str("-2/3+5i/7").unwrap();
    x.mul_add_mul_gaussian_rational_prec_round(y, z, w, 10, 0, Floor, Floor);
}

#[test]
#[should_panic]
fn mul_add_mul_gaussian_rational_prec_round_ref_ref_ref_ref_fail_2() {
    let x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    let y = ComplexBigExponentFloat::from_str("1.4142136+3.1415927i").unwrap();
    let z = ComplexBigExponentFloat::from_str("-1.6180340+0.5i").unwrap();
    let w = GaussianRational::from_str("-2/3+5i/7").unwrap();
    x.mul_add_mul_gaussian_rational_prec_round_ref_ref_ref_ref(&y, &z, &w, 10, 0, Floor, Floor);
}

#[test]
#[should_panic]
fn mul_add_mul_gaussian_rational_prec_round_assign_fail_2() {
    let mut x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    let y = ComplexBigExponentFloat::from_str("1.4142136+3.1415927i").unwrap();
    let z = ComplexBigExponentFloat::from_str("-1.6180340+0.5i").unwrap();
    let w = GaussianRational::from_str("-2/3+5i/7").unwrap();
    x.mul_add_mul_gaussian_rational_prec_round_assign(y, z, w, 10, 0, Floor, Floor);
}

#[test]
#[should_panic]
fn mul_add_mul_gaussian_rational_prec_round_assign_ref_ref_ref_fail_2() {
    let mut x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    let y = ComplexBigExponentFloat::from_str("1.4142136+3.1415927i").unwrap();
    let z = ComplexBigExponentFloat::from_str("-1.6180340+0.5i").unwrap();
    let w = GaussianRational::from_str("-2/3+5i/7").unwrap();
    x.mul_add_mul_gaussian_rational_prec_round_assign_ref_ref_ref(&y, &z, &w, 10, 0, Floor, Floor);
}

#[test]
#[should_panic]
fn mul_add_mul_gaussian_rational_prec_round_fail_3() {
    let x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    let y = ComplexBigExponentFloat::from_str("1.4142136+3.1415927i").unwrap();
    let z = ComplexBigExponentFloat::from_str("-1.6180340+0.5i").unwrap();
    let w = GaussianRational::from_str("-2/3+5i/7").unwrap();
    x.mul_add_mul_gaussian_rational_prec_round(y, z, w, 5, 5, Exact, Floor);
}

#[test]
#[should_panic]
fn mul_add_mul_gaussian_rational_prec_round_ref_ref_ref_ref_fail_3() {
    let x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    let y = ComplexBigExponentFloat::from_str("1.4142136+3.1415927i").unwrap();
    let z = ComplexBigExponentFloat::from_str("-1.6180340+0.5i").unwrap();
    let w = GaussianRational::from_str("-2/3+5i/7").unwrap();
    x.mul_add_mul_gaussian_rational_prec_round_ref_ref_ref_ref(&y, &z, &w, 5, 5, Exact, Floor);
}

#[test]
#[should_panic]
fn mul_add_mul_gaussian_rational_prec_round_assign_fail_3() {
    let mut x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    let y = ComplexBigExponentFloat::from_str("1.4142136+3.1415927i").unwrap();
    let z = ComplexBigExponentFloat::from_str("-1.6180340+0.5i").unwrap();
    let w = GaussianRational::from_str("-2/3+5i/7").unwrap();
    x.mul_add_mul_gaussian_rational_prec_round_assign(y, z, w, 5, 5, Exact, Floor);
}

#[test]
#[should_panic]
fn mul_add_mul_gaussian_rational_prec_round_assign_ref_ref_ref_fail_3() {
    let mut x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    let y = ComplexBigExponentFloat::from_str("1.4142136+3.1415927i").unwrap();
    let z = ComplexBigExponentFloat::from_str("-1.6180340+0.5i").unwrap();
    let w = GaussianRational::from_str("-2/3+5i/7").unwrap();
    x.mul_add_mul_gaussian_rational_prec_round_assign_ref_ref_ref(&y, &z, &w, 5, 5, Exact, Floor);
}

#[test]
#[should_panic]
fn mul_add_mul_gaussian_rational_prec_round_fail_4() {
    let x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    let y = ComplexBigExponentFloat::from_str("1.4142136+3.1415927i").unwrap();
    let z = ComplexBigExponentFloat::from_str("-1.6180340+0.5i").unwrap();
    let w = GaussianRational::from_str("-2/3+5i/7").unwrap();
    x.mul_add_mul_gaussian_rational_prec_round(y, z, w, 5, 5, Floor, Exact);
}

#[test]
#[should_panic]
fn mul_add_mul_gaussian_rational_prec_round_ref_ref_ref_ref_fail_4() {
    let x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    let y = ComplexBigExponentFloat::from_str("1.4142136+3.1415927i").unwrap();
    let z = ComplexBigExponentFloat::from_str("-1.6180340+0.5i").unwrap();
    let w = GaussianRational::from_str("-2/3+5i/7").unwrap();
    x.mul_add_mul_gaussian_rational_prec_round_ref_ref_ref_ref(&y, &z, &w, 5, 5, Floor, Exact);
}

#[test]
#[should_panic]
fn mul_add_mul_gaussian_rational_prec_round_assign_fail_4() {
    let mut x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    let y = ComplexBigExponentFloat::from_str("1.4142136+3.1415927i").unwrap();
    let z = ComplexBigExponentFloat::from_str("-1.6180340+0.5i").unwrap();
    let w = GaussianRational::from_str("-2/3+5i/7").unwrap();
    x.mul_add_mul_gaussian_rational_prec_round_assign(y, z, w, 5, 5, Floor, Exact);
}

#[test]
#[should_panic]
fn mul_add_mul_gaussian_rational_prec_round_assign_ref_ref_ref_fail_4() {
    let mut x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    let y = ComplexBigExponentFloat::from_str("1.4142136+3.1415927i").unwrap();
    let z = ComplexBigExponentFloat::from_str("-1.6180340+0.5i").unwrap();
    let w = GaussianRational::from_str("-2/3+5i/7").unwrap();
    x.mul_add_mul_gaussian_rational_prec_round_assign_ref_ref_ref(&y, &z, &w, 5, 5, Floor, Exact);
}

#[test]
#[should_panic]
fn mul_add_mul_gaussian_rational_prec_fail_1() {
    let x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    let y = ComplexBigExponentFloat::from_str("1.4142136+3.1415927i").unwrap();
    let z = ComplexBigExponentFloat::from_str("-1.6180340+0.5i").unwrap();
    let w = GaussianRational::from_str("-2/3+5i/7").unwrap();
    x.mul_add_mul_gaussian_rational_prec(y, z, w, 0, 10);
}

#[test]
#[should_panic]
fn mul_add_mul_gaussian_rational_prec_val_val_val_ref_fail_1() {
    let x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    let y = ComplexBigExponentFloat::from_str("1.4142136+3.1415927i").unwrap();
    let z = ComplexBigExponentFloat::from_str("-1.6180340+0.5i").unwrap();
    let w = GaussianRational::from_str("-2/3+5i/7").unwrap();
    x.mul_add_mul_gaussian_rational_prec_val_val_val_ref(y, z, &w, 0, 10);
}

#[test]
#[should_panic]
fn mul_add_mul_gaussian_rational_prec_val_val_ref_val_fail_1() {
    let x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    let y = ComplexBigExponentFloat::from_str("1.4142136+3.1415927i").unwrap();
    let z = ComplexBigExponentFloat::from_str("-1.6180340+0.5i").unwrap();
    let w = GaussianRational::from_str("-2/3+5i/7").unwrap();
    x.mul_add_mul_gaussian_rational_prec_val_val_ref_val(y, &z, w, 0, 10);
}

#[test]
#[should_panic]
fn mul_add_mul_gaussian_rational_prec_val_val_ref_ref_fail_1() {
    let x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    let y = ComplexBigExponentFloat::from_str("1.4142136+3.1415927i").unwrap();
    let z = ComplexBigExponentFloat::from_str("-1.6180340+0.5i").unwrap();
    let w = GaussianRational::from_str("-2/3+5i/7").unwrap();
    x.mul_add_mul_gaussian_rational_prec_val_val_ref_ref(y, &z, &w, 0, 10);
}

#[test]
#[should_panic]
fn mul_add_mul_gaussian_rational_prec_val_ref_val_val_fail_1() {
    let x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    let y = ComplexBigExponentFloat::from_str("1.4142136+3.1415927i").unwrap();
    let z = ComplexBigExponentFloat::from_str("-1.6180340+0.5i").unwrap();
    let w = GaussianRational::from_str("-2/3+5i/7").unwrap();
    x.mul_add_mul_gaussian_rational_prec_val_ref_val_val(&y, z, w, 0, 10);
}

#[test]
#[should_panic]
fn mul_add_mul_gaussian_rational_prec_val_ref_val_ref_fail_1() {
    let x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    let y = ComplexBigExponentFloat::from_str("1.4142136+3.1415927i").unwrap();
    let z = ComplexBigExponentFloat::from_str("-1.6180340+0.5i").unwrap();
    let w = GaussianRational::from_str("-2/3+5i/7").unwrap();
    x.mul_add_mul_gaussian_rational_prec_val_ref_val_ref(&y, z, &w, 0, 10);
}

#[test]
#[should_panic]
fn mul_add_mul_gaussian_rational_prec_val_ref_ref_val_fail_1() {
    let x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    let y = ComplexBigExponentFloat::from_str("1.4142136+3.1415927i").unwrap();
    let z = ComplexBigExponentFloat::from_str("-1.6180340+0.5i").unwrap();
    let w = GaussianRational::from_str("-2/3+5i/7").unwrap();
    x.mul_add_mul_gaussian_rational_prec_val_ref_ref_val(&y, &z, w, 0, 10);
}

#[test]
#[should_panic]
fn mul_add_mul_gaussian_rational_prec_val_ref_ref_ref_fail_1() {
    let x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    let y = ComplexBigExponentFloat::from_str("1.4142136+3.1415927i").unwrap();
    let z = ComplexBigExponentFloat::from_str("-1.6180340+0.5i").unwrap();
    let w = GaussianRational::from_str("-2/3+5i/7").unwrap();
    x.mul_add_mul_gaussian_rational_prec_val_ref_ref_ref(&y, &z, &w, 0, 10);
}

#[test]
#[should_panic]
fn mul_add_mul_gaussian_rational_prec_ref_ref_ref_ref_fail_1() {
    let x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    let y = ComplexBigExponentFloat::from_str("1.4142136+3.1415927i").unwrap();
    let z = ComplexBigExponentFloat::from_str("-1.6180340+0.5i").unwrap();
    let w = GaussianRational::from_str("-2/3+5i/7").unwrap();
    x.mul_add_mul_gaussian_rational_prec_ref_ref_ref_ref(&y, &z, &w, 0, 10);
}

#[test]
#[should_panic]
fn mul_add_mul_gaussian_rational_prec_assign_fail_1() {
    let mut x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    let y = ComplexBigExponentFloat::from_str("1.4142136+3.1415927i").unwrap();
    let z = ComplexBigExponentFloat::from_str("-1.6180340+0.5i").unwrap();
    let w = GaussianRational::from_str("-2/3+5i/7").unwrap();
    x.mul_add_mul_gaussian_rational_prec_assign(y, z, w, 0, 10);
}

#[test]
#[should_panic]
fn mul_add_mul_gaussian_rational_prec_assign_val_val_ref_fail_1() {
    let mut x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    let y = ComplexBigExponentFloat::from_str("1.4142136+3.1415927i").unwrap();
    let z = ComplexBigExponentFloat::from_str("-1.6180340+0.5i").unwrap();
    let w = GaussianRational::from_str("-2/3+5i/7").unwrap();
    x.mul_add_mul_gaussian_rational_prec_assign_val_val_ref(y, z, &w, 0, 10);
}

#[test]
#[should_panic]
fn mul_add_mul_gaussian_rational_prec_assign_val_ref_val_fail_1() {
    let mut x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    let y = ComplexBigExponentFloat::from_str("1.4142136+3.1415927i").unwrap();
    let z = ComplexBigExponentFloat::from_str("-1.6180340+0.5i").unwrap();
    let w = GaussianRational::from_str("-2/3+5i/7").unwrap();
    x.mul_add_mul_gaussian_rational_prec_assign_val_ref_val(y, &z, w, 0, 10);
}

#[test]
#[should_panic]
fn mul_add_mul_gaussian_rational_prec_assign_val_ref_ref_fail_1() {
    let mut x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    let y = ComplexBigExponentFloat::from_str("1.4142136+3.1415927i").unwrap();
    let z = ComplexBigExponentFloat::from_str("-1.6180340+0.5i").unwrap();
    let w = GaussianRational::from_str("-2/3+5i/7").unwrap();
    x.mul_add_mul_gaussian_rational_prec_assign_val_ref_ref(y, &z, &w, 0, 10);
}

#[test]
#[should_panic]
fn mul_add_mul_gaussian_rational_prec_assign_ref_val_val_fail_1() {
    let mut x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    let y = ComplexBigExponentFloat::from_str("1.4142136+3.1415927i").unwrap();
    let z = ComplexBigExponentFloat::from_str("-1.6180340+0.5i").unwrap();
    let w = GaussianRational::from_str("-2/3+5i/7").unwrap();
    x.mul_add_mul_gaussian_rational_prec_assign_ref_val_val(&y, z, w, 0, 10);
}

#[test]
#[should_panic]
fn mul_add_mul_gaussian_rational_prec_assign_ref_val_ref_fail_1() {
    let mut x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    let y = ComplexBigExponentFloat::from_str("1.4142136+3.1415927i").unwrap();
    let z = ComplexBigExponentFloat::from_str("-1.6180340+0.5i").unwrap();
    let w = GaussianRational::from_str("-2/3+5i/7").unwrap();
    x.mul_add_mul_gaussian_rational_prec_assign_ref_val_ref(&y, z, &w, 0, 10);
}

#[test]
#[should_panic]
fn mul_add_mul_gaussian_rational_prec_assign_ref_ref_val_fail_1() {
    let mut x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    let y = ComplexBigExponentFloat::from_str("1.4142136+3.1415927i").unwrap();
    let z = ComplexBigExponentFloat::from_str("-1.6180340+0.5i").unwrap();
    let w = GaussianRational::from_str("-2/3+5i/7").unwrap();
    x.mul_add_mul_gaussian_rational_prec_assign_ref_ref_val(&y, &z, w, 0, 10);
}

#[test]
#[should_panic]
fn mul_add_mul_gaussian_rational_prec_assign_ref_ref_ref_fail_1() {
    let mut x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    let y = ComplexBigExponentFloat::from_str("1.4142136+3.1415927i").unwrap();
    let z = ComplexBigExponentFloat::from_str("-1.6180340+0.5i").unwrap();
    let w = GaussianRational::from_str("-2/3+5i/7").unwrap();
    x.mul_add_mul_gaussian_rational_prec_assign_ref_ref_ref(&y, &z, &w, 0, 10);
}

#[test]
#[should_panic]
fn mul_add_mul_gaussian_rational_prec_fail_2() {
    let x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    let y = ComplexBigExponentFloat::from_str("1.4142136+3.1415927i").unwrap();
    let z = ComplexBigExponentFloat::from_str("-1.6180340+0.5i").unwrap();
    let w = GaussianRational::from_str("-2/3+5i/7").unwrap();
    x.mul_add_mul_gaussian_rational_prec(y, z, w, 10, 0);
}

#[test]
#[should_panic]
fn mul_add_mul_gaussian_rational_prec_ref_ref_ref_ref_fail_2() {
    let x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    let y = ComplexBigExponentFloat::from_str("1.4142136+3.1415927i").unwrap();
    let z = ComplexBigExponentFloat::from_str("-1.6180340+0.5i").unwrap();
    let w = GaussianRational::from_str("-2/3+5i/7").unwrap();
    x.mul_add_mul_gaussian_rational_prec_ref_ref_ref_ref(&y, &z, &w, 10, 0);
}

#[test]
#[should_panic]
fn mul_add_mul_gaussian_rational_prec_assign_fail_2() {
    let mut x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    let y = ComplexBigExponentFloat::from_str("1.4142136+3.1415927i").unwrap();
    let z = ComplexBigExponentFloat::from_str("-1.6180340+0.5i").unwrap();
    let w = GaussianRational::from_str("-2/3+5i/7").unwrap();
    x.mul_add_mul_gaussian_rational_prec_assign(y, z, w, 10, 0);
}

#[test]
#[should_panic]
fn mul_add_mul_gaussian_rational_prec_assign_ref_ref_ref_fail_2() {
    let mut x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    let y = ComplexBigExponentFloat::from_str("1.4142136+3.1415927i").unwrap();
    let z = ComplexBigExponentFloat::from_str("-1.6180340+0.5i").unwrap();
    let w = GaussianRational::from_str("-2/3+5i/7").unwrap();
    x.mul_add_mul_gaussian_rational_prec_assign_ref_ref_ref(&y, &z, &w, 10, 0);
}

#[allow(clippy::needless_pass_by_value)]
fn mul_add_mul_gaussian_rational_prec_round_helper(
    (x, y, z, w, prec_re, prec_im, rm_re, rm_im): (
        ComplexBigExponentFloat,
        ComplexBigExponentFloat,
        ComplexBigExponentFloat,
        GaussianRational,
        u64,
        u64,
        RoundingMode,
        RoundingMode,
    ),
) {
    let (r, o_re, o_im) = x.mul_add_mul_gaussian_rational_prec_round_ref_ref_ref_ref(
        &y, &z, &w, prec_re, prec_im, rm_re, rm_im,
    );
    assert!(r.is_valid());
    let (z_alt, o_re_alt, o_im_alt) = x.clone().mul_add_mul_gaussian_rational_prec_round(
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
    let (z_alt, o_re_alt, o_im_alt) = x
        .clone()
        .mul_add_mul_gaussian_rational_prec_round_val_val_val_ref(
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
    let (z_alt, o_re_alt, o_im_alt) = x
        .clone()
        .mul_add_mul_gaussian_rational_prec_round_val_val_ref_val(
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
    let (z_alt, o_re_alt, o_im_alt) = x
        .clone()
        .mul_add_mul_gaussian_rational_prec_round_val_val_ref_ref(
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
    let (z_alt, o_re_alt, o_im_alt) = x
        .clone()
        .mul_add_mul_gaussian_rational_prec_round_val_ref_val_val(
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
    let (z_alt, o_re_alt, o_im_alt) = x
        .clone()
        .mul_add_mul_gaussian_rational_prec_round_val_ref_val_ref(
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
    let (z_alt, o_re_alt, o_im_alt) = x
        .clone()
        .mul_add_mul_gaussian_rational_prec_round_val_ref_ref_val(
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
        .mul_add_mul_gaussian_rational_prec_round_val_ref_ref_ref(
            &y, &z, &w, prec_re, prec_im, rm_re, rm_im,
        );
    assert_eq!(
        ComparableComplexBigExponentFloatRef(&z_alt),
        ComparableComplexBigExponentFloatRef(&r)
    );
    assert_eq!(o_re_alt, o_re);
    assert_eq!(o_im_alt, o_im);
    let mut r_alt = x.clone();
    let (o_re_alt, o_im_alt) = r_alt.mul_add_mul_gaussian_rational_prec_round_assign(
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
    let (o_re_alt, o_im_alt) = r_alt.mul_add_mul_gaussian_rational_prec_round_assign_val_val_ref(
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
    let (o_re_alt, o_im_alt) = r_alt.mul_add_mul_gaussian_rational_prec_round_assign_val_ref_val(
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
    let (o_re_alt, o_im_alt) = r_alt.mul_add_mul_gaussian_rational_prec_round_assign_val_ref_ref(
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
    let (o_re_alt, o_im_alt) = r_alt.mul_add_mul_gaussian_rational_prec_round_assign_ref_val_val(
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
    let (o_re_alt, o_im_alt) = r_alt.mul_add_mul_gaussian_rational_prec_round_assign_ref_val_ref(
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
    let (o_re_alt, o_im_alt) = r_alt.mul_add_mul_gaussian_rational_prec_round_assign_ref_ref_val(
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
    let (o_re_alt, o_im_alt) = r_alt.mul_add_mul_gaussian_rational_prec_round_assign_ref_ref_ref(
        &y, &z, &w, prec_re, prec_im, rm_re, rm_im,
    );
    assert_eq!(
        ComparableComplexBigExponentFloatRef(&r_alt),
        ComparableComplexBigExponentFloatRef(&r)
    );
    assert_eq!(o_re_alt, o_re);
    assert_eq!(o_im_alt, o_im);
    // - rounding the exact result gives the same value
    if [&x, &y, &z].into_iter().all(|t| {
        big_exponent_float_exponent_is_small(&t.real)
            && big_exponent_float_exponent_is_small(&t.imaginary)
    }) && let (Ok(x), Ok(y), Ok(z)) = (
        GaussianRational::try_from(&x),
        GaussianRational::try_from(&y),
        GaussianRational::try_from(&z),
    ) {
        let (z_alt, o_re_alt, o_im_alt) =
            ComplexBigExponentFloat::from_gaussian_rational_prec_round(
                x.mul_add_mul(y, z, &w),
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
    }
    // - the same as using the negative of z with the opposite operation
    let (z_alt, o_re_alt, o_im_alt) = x.mul_sub_mul_gaussian_rational_prec_round_ref_ref_ref_ref(
        &y, &-&z, &w, prec_re, prec_im, rm_re, rm_im,
    );
    assert_eq!(
        ComparableComplexBigExponentFloatRef(&z_alt),
        ComparableComplexBigExponentFloatRef(&r)
    );
    assert_eq!(o_re_alt, o_re);
    assert_eq!(o_im_alt, o_im);
    // - if w is a `ComplexBigExponentFloat`, it can be converted first
    if let Ok(w) = ComplexBigExponentFloat::try_from(&w) {
        let (z_alt, o_re_alt, o_im_alt) =
            x.mul_add_mul_prec_round_ref_ref_ref_ref(&y, &z, &w, prec_re, prec_im, rm_re, rm_im);
        assert_eq!(
            ComparableComplexBigExponentFloatRef(&z_alt),
            ComparableComplexBigExponentFloatRef(&r)
        );
        assert_eq!(o_re_alt, o_re);
        assert_eq!(o_im_alt, o_im);
    }
}

#[test]
fn mul_add_mul_gaussian_rational_prec_round_properties() {
    complex_big_exponent_float_triple_gaussian_rational_part_precs_and_rms_gen_var_1()
        .test_properties(mul_add_mul_gaussian_rational_prec_round_helper);
}

#[allow(clippy::needless_pass_by_value)]
fn mul_add_mul_gaussian_rational_prec_helper(
    (x, y, z, w, prec_re, prec_im): (
        ComplexBigExponentFloat,
        ComplexBigExponentFloat,
        ComplexBigExponentFloat,
        GaussianRational,
        u64,
        u64,
    ),
) {
    let (r, o_re, o_im) =
        x.mul_add_mul_gaussian_rational_prec_ref_ref_ref_ref(&y, &z, &w, prec_re, prec_im);
    assert!(r.is_valid());
    let (z_alt, o_re_alt, o_im_alt) = x.clone().mul_add_mul_gaussian_rational_prec(
        y.clone(),
        z.clone(),
        w.clone(),
        prec_re,
        prec_im,
    );
    assert_eq!(
        ComparableComplexBigExponentFloatRef(&z_alt),
        ComparableComplexBigExponentFloatRef(&r)
    );
    assert_eq!(o_re_alt, o_re);
    assert_eq!(o_im_alt, o_im);
    let (z_alt, o_re_alt, o_im_alt) = x
        .clone()
        .mul_add_mul_gaussian_rational_prec_val_val_val_ref(
            y.clone(),
            z.clone(),
            &w,
            prec_re,
            prec_im,
        );
    assert_eq!(
        ComparableComplexBigExponentFloatRef(&z_alt),
        ComparableComplexBigExponentFloatRef(&r)
    );
    assert_eq!(o_re_alt, o_re);
    assert_eq!(o_im_alt, o_im);
    let (z_alt, o_re_alt, o_im_alt) = x
        .clone()
        .mul_add_mul_gaussian_rational_prec_val_val_ref_val(
            y.clone(),
            &z,
            w.clone(),
            prec_re,
            prec_im,
        );
    assert_eq!(
        ComparableComplexBigExponentFloatRef(&z_alt),
        ComparableComplexBigExponentFloatRef(&r)
    );
    assert_eq!(o_re_alt, o_re);
    assert_eq!(o_im_alt, o_im);
    let (z_alt, o_re_alt, o_im_alt) = x
        .clone()
        .mul_add_mul_gaussian_rational_prec_val_val_ref_ref(y.clone(), &z, &w, prec_re, prec_im);
    assert_eq!(
        ComparableComplexBigExponentFloatRef(&z_alt),
        ComparableComplexBigExponentFloatRef(&r)
    );
    assert_eq!(o_re_alt, o_re);
    assert_eq!(o_im_alt, o_im);
    let (z_alt, o_re_alt, o_im_alt) = x
        .clone()
        .mul_add_mul_gaussian_rational_prec_val_ref_val_val(
            &y,
            z.clone(),
            w.clone(),
            prec_re,
            prec_im,
        );
    assert_eq!(
        ComparableComplexBigExponentFloatRef(&z_alt),
        ComparableComplexBigExponentFloatRef(&r)
    );
    assert_eq!(o_re_alt, o_re);
    assert_eq!(o_im_alt, o_im);
    let (z_alt, o_re_alt, o_im_alt) = x
        .clone()
        .mul_add_mul_gaussian_rational_prec_val_ref_val_ref(&y, z.clone(), &w, prec_re, prec_im);
    assert_eq!(
        ComparableComplexBigExponentFloatRef(&z_alt),
        ComparableComplexBigExponentFloatRef(&r)
    );
    assert_eq!(o_re_alt, o_re);
    assert_eq!(o_im_alt, o_im);
    let (z_alt, o_re_alt, o_im_alt) = x
        .clone()
        .mul_add_mul_gaussian_rational_prec_val_ref_ref_val(&y, &z, w.clone(), prec_re, prec_im);
    assert_eq!(
        ComparableComplexBigExponentFloatRef(&z_alt),
        ComparableComplexBigExponentFloatRef(&r)
    );
    assert_eq!(o_re_alt, o_re);
    assert_eq!(o_im_alt, o_im);
    let (z_alt, o_re_alt, o_im_alt) = x
        .clone()
        .mul_add_mul_gaussian_rational_prec_val_ref_ref_ref(&y, &z, &w, prec_re, prec_im);
    assert_eq!(
        ComparableComplexBigExponentFloatRef(&z_alt),
        ComparableComplexBigExponentFloatRef(&r)
    );
    assert_eq!(o_re_alt, o_re);
    assert_eq!(o_im_alt, o_im);
    let mut r_alt = x.clone();
    let (o_re_alt, o_im_alt) = r_alt.mul_add_mul_gaussian_rational_prec_assign(
        y.clone(),
        z.clone(),
        w.clone(),
        prec_re,
        prec_im,
    );
    assert_eq!(
        ComparableComplexBigExponentFloatRef(&r_alt),
        ComparableComplexBigExponentFloatRef(&r)
    );
    assert_eq!(o_re_alt, o_re);
    assert_eq!(o_im_alt, o_im);
    let mut r_alt = x.clone();
    let (o_re_alt, o_im_alt) = r_alt.mul_add_mul_gaussian_rational_prec_assign_val_val_ref(
        y.clone(),
        z.clone(),
        &w,
        prec_re,
        prec_im,
    );
    assert_eq!(
        ComparableComplexBigExponentFloatRef(&r_alt),
        ComparableComplexBigExponentFloatRef(&r)
    );
    assert_eq!(o_re_alt, o_re);
    assert_eq!(o_im_alt, o_im);
    let mut r_alt = x.clone();
    let (o_re_alt, o_im_alt) = r_alt.mul_add_mul_gaussian_rational_prec_assign_val_ref_val(
        y.clone(),
        &z,
        w.clone(),
        prec_re,
        prec_im,
    );
    assert_eq!(
        ComparableComplexBigExponentFloatRef(&r_alt),
        ComparableComplexBigExponentFloatRef(&r)
    );
    assert_eq!(o_re_alt, o_re);
    assert_eq!(o_im_alt, o_im);
    let mut r_alt = x.clone();
    let (o_re_alt, o_im_alt) = r_alt.mul_add_mul_gaussian_rational_prec_assign_val_ref_ref(
        y.clone(),
        &z,
        &w,
        prec_re,
        prec_im,
    );
    assert_eq!(
        ComparableComplexBigExponentFloatRef(&r_alt),
        ComparableComplexBigExponentFloatRef(&r)
    );
    assert_eq!(o_re_alt, o_re);
    assert_eq!(o_im_alt, o_im);
    let mut r_alt = x.clone();
    let (o_re_alt, o_im_alt) = r_alt.mul_add_mul_gaussian_rational_prec_assign_ref_val_val(
        &y,
        z.clone(),
        w.clone(),
        prec_re,
        prec_im,
    );
    assert_eq!(
        ComparableComplexBigExponentFloatRef(&r_alt),
        ComparableComplexBigExponentFloatRef(&r)
    );
    assert_eq!(o_re_alt, o_re);
    assert_eq!(o_im_alt, o_im);
    let mut r_alt = x.clone();
    let (o_re_alt, o_im_alt) = r_alt.mul_add_mul_gaussian_rational_prec_assign_ref_val_ref(
        &y,
        z.clone(),
        &w,
        prec_re,
        prec_im,
    );
    assert_eq!(
        ComparableComplexBigExponentFloatRef(&r_alt),
        ComparableComplexBigExponentFloatRef(&r)
    );
    assert_eq!(o_re_alt, o_re);
    assert_eq!(o_im_alt, o_im);
    let mut r_alt = x.clone();
    let (o_re_alt, o_im_alt) = r_alt.mul_add_mul_gaussian_rational_prec_assign_ref_ref_val(
        &y,
        &z,
        w.clone(),
        prec_re,
        prec_im,
    );
    assert_eq!(
        ComparableComplexBigExponentFloatRef(&r_alt),
        ComparableComplexBigExponentFloatRef(&r)
    );
    assert_eq!(o_re_alt, o_re);
    assert_eq!(o_im_alt, o_im);
    let mut r_alt = x.clone();
    let (o_re_alt, o_im_alt) =
        r_alt.mul_add_mul_gaussian_rational_prec_assign_ref_ref_ref(&y, &z, &w, prec_re, prec_im);
    assert_eq!(
        ComparableComplexBigExponentFloatRef(&r_alt),
        ComparableComplexBigExponentFloatRef(&r)
    );
    assert_eq!(o_re_alt, o_re);
    assert_eq!(o_im_alt, o_im);
    let (z_alt, o_re_alt, o_im_alt) = x.mul_add_mul_gaussian_rational_prec_round_ref_ref_ref_ref(
        &y, &z, &w, prec_re, prec_im, Nearest, Nearest,
    );
    assert_eq!(
        ComparableComplexBigExponentFloatRef(&z_alt),
        ComparableComplexBigExponentFloatRef(&r)
    );
    assert_eq!(o_re_alt, o_re);
    assert_eq!(o_im_alt, o_im);
    // - rounding the exact result gives the same value
    if [&x, &y, &z].into_iter().all(|t| {
        big_exponent_float_exponent_is_small(&t.real)
            && big_exponent_float_exponent_is_small(&t.imaginary)
    }) && let (Ok(x), Ok(y), Ok(z)) = (
        GaussianRational::try_from(&x),
        GaussianRational::try_from(&y),
        GaussianRational::try_from(&z),
    ) {
        let (z_alt, o_re_alt, o_im_alt) =
            ComplexBigExponentFloat::from_gaussian_rational_prec_round(
                x.mul_add_mul(y, z, &w),
                prec_re,
                prec_im,
                Nearest,
                Nearest,
            );
        assert_eq!(
            ComparableComplexBigExponentFloatRef(&z_alt),
            ComparableComplexBigExponentFloatRef(&r)
        );
        assert_eq!(o_re_alt, o_re);
        assert_eq!(o_im_alt, o_im);
    }
    // - the same as using the negative of z with the opposite operation
    let (z_alt, o_re_alt, o_im_alt) =
        x.mul_sub_mul_gaussian_rational_prec_ref_ref_ref_ref(&y, &-&z, &w, prec_re, prec_im);
    assert_eq!(
        ComparableComplexBigExponentFloatRef(&z_alt),
        ComparableComplexBigExponentFloatRef(&r)
    );
    assert_eq!(o_re_alt, o_re);
    assert_eq!(o_im_alt, o_im);
}

#[test]
fn mul_add_mul_gaussian_rational_prec_properties() {
    complex_big_exponent_float_triple_gaussian_rational_part_precs_gen()
        .test_properties(mul_add_mul_gaussian_rational_prec_helper);
}

#[test]
fn mul_add_mul_gaussian_rational_extreme() {
    let test = |x, y, z, w, rm_re, rm_im, out: &str, o_re_out: Ordering, o_im_out: Ordering| {
        let x = ComplexBigExponentFloat::from_string_base(16, x).unwrap();
        let y = ComplexBigExponentFloat::from_string_base(16, y).unwrap();
        let z = ComplexBigExponentFloat::from_string_base(16, z).unwrap();
        let w = GaussianRational::from_str(w).unwrap();
        let (r, o_re, o_im) =
            x.mul_add_mul_gaussian_rational_prec_round(y, z, w, 10, 5, rm_re, rm_im);
        assert!(r.is_valid());
        assert_eq!(r.to_string_base(16), out);
        assert_eq!(o_re, o_re_out);
        assert_eq!(o_im, o_im_out);
    };
    test(
        "1.0E+10000000000000000000000",
        "1.0E-10000000000000000000000+1.0i",
        "1.0",
        "1/3+i",
        Floor,
        Ceiling,
        "1.55+1.1E+10000000000000000000000i",
        Less,
        Greater,
    );
    test(
        "1.0E+10000000000000000000000",
        "1.0E-10000000000000000000000+1.0i",
        "1.0",
        "1/3+i",
        Ceiling,
        Floor,
        "1.558+1.0E+10000000000000000000000i",
        Greater,
        Less,
    );
    test(
        "1.0E+10000000000000000000000",
        "1.0E-10000000000000000000000+1.0i",
        "1.0",
        "1/3+i",
        Down,
        Up,
        "1.55+1.1E+10000000000000000000000i",
        Less,
        Greater,
    );
    test(
        "1.0E+10000000000000000000000",
        "1.0E-10000000000000000000000+1.0i",
        "1.0",
        "1/3+i",
        Up,
        Down,
        "1.558+1.0E+10000000000000000000000i",
        Greater,
        Less,
    );
    test(
        "1.0E+10000000000000000000000",
        "1.0E-10000000000000000000000+1.0i",
        "1.0",
        "1/3+i",
        Nearest,
        Nearest,
        "1.558+1.0E+10000000000000000000000i",
        Greater,
        Less,
    );
    test(
        "1.0E+10000000000000000000000+1.0E-10000000000000000000000i",
        "1.0",
        "1.0E+10000000000000000000000",
        "1",
        Floor,
        Ceiling,
        "2.0E+10000000000000000000000+1.0E-10000000000000000000000i",
        Equal,
        Equal,
    );
    test(
        "1.0E+10000000000000000000000+1.0E-10000000000000000000000i",
        "1.0",
        "1.0E+10000000000000000000000",
        "1",
        Ceiling,
        Floor,
        "2.0E+10000000000000000000000+1.0E-10000000000000000000000i",
        Equal,
        Equal,
    );
    test(
        "1.0E+10000000000000000000000+1.0E-10000000000000000000000i",
        "1.0",
        "1.0E+10000000000000000000000",
        "1",
        Down,
        Up,
        "2.0E+10000000000000000000000+1.0E-10000000000000000000000i",
        Equal,
        Equal,
    );
    test(
        "1.0E+10000000000000000000000+1.0E-10000000000000000000000i",
        "1.0",
        "1.0E+10000000000000000000000",
        "1",
        Up,
        Down,
        "2.0E+10000000000000000000000+1.0E-10000000000000000000000i",
        Equal,
        Equal,
    );
    test(
        "1.0E+10000000000000000000000+1.0E-10000000000000000000000i",
        "1.0",
        "1.0E+10000000000000000000000",
        "1",
        Nearest,
        Nearest,
        "2.0E+10000000000000000000000+1.0E-10000000000000000000000i",
        Equal,
        Equal,
    );
    test(
        "1.0E+10000000000000000000000",
        "1.0E+10000000000000000000000",
        "3.0",
        "-1/3+i/7",
        Floor,
        Ceiling,
        "f.fcE+19999999999999999999999+0.7i",
        Less,
        Greater,
    );
    test(
        "1.0E+10000000000000000000000",
        "1.0E+10000000000000000000000",
        "3.0",
        "-1/3+i/7",
        Ceiling,
        Floor,
        "1.0E+20000000000000000000000+0.6ci",
        Greater,
        Less,
    );
    test(
        "1.0E+10000000000000000000000",
        "1.0E+10000000000000000000000",
        "3.0",
        "-1/3+i/7",
        Down,
        Up,
        "f.fcE+19999999999999999999999+0.7i",
        Less,
        Greater,
    );
    test(
        "1.0E+10000000000000000000000",
        "1.0E+10000000000000000000000",
        "3.0",
        "-1/3+i/7",
        Up,
        Down,
        "1.0E+20000000000000000000000+0.6ci",
        Greater,
        Less,
    );
    test(
        "1.0E+10000000000000000000000",
        "1.0E+10000000000000000000000",
        "3.0",
        "-1/3+i/7",
        Nearest,
        Nearest,
        "1.0E+20000000000000000000000+0.6ci",
        Greater,
        Less,
    );
    test(
        "1.0",
        "1.0",
        "1.0E+10000000000000000000000+3.0i",
        "1/3",
        Floor,
        Ceiling,
        "5.54E+9999999999999999999999+1.0i",
        Less,
        Equal,
    );
    test(
        "1.0",
        "1.0",
        "1.0E+10000000000000000000000+3.0i",
        "1/3",
        Ceiling,
        Floor,
        "5.56E+9999999999999999999999+1.0i",
        Greater,
        Equal,
    );
    test(
        "1.0",
        "1.0",
        "1.0E+10000000000000000000000+3.0i",
        "1/3",
        Down,
        Up,
        "5.54E+9999999999999999999999+1.0i",
        Less,
        Equal,
    );
    test(
        "1.0",
        "1.0",
        "1.0E+10000000000000000000000+3.0i",
        "1/3",
        Up,
        Down,
        "5.56E+9999999999999999999999+1.0i",
        Greater,
        Equal,
    );
    test(
        "1.0",
        "1.0",
        "1.0E+10000000000000000000000+3.0i",
        "1/3",
        Nearest,
        Nearest,
        "5.56E+9999999999999999999999+1.0i",
        Greater,
        Equal,
    );
}
