// Copyright © 2026 Mikhail Hogrefe
//
// This file is part of Malachite.
//
// Malachite is free software: you can redistribute it and/or modify it under the terms of the GNU
// Lesser General Public License (LGPL) as published by the Free Software Foundation; either version
// 3 of the License, or (at your option) any later version. See <https://www.gnu.org/licenses/>.

use core::str::FromStr;
use malachite_base::num::arithmetic::traits::{MulAddMul, MulAddMulAssign};
use malachite_base::num::conversion::traits::{FromStringBase, ToStringBase};
use malachite_base::num::logic::traits::SignificantBits;
use malachite_base::rounding_modes::RoundingMode::{self, *};
use malachite_float::complex_big_exponent_float::ComparableComplexBigExponentFloatRef;
use malachite_float::test_util::generators::{
    complex_float_quadruple_gen, complex_float_quadruple_part_precs_and_rms_gen_var_1,
    complex_float_quadruple_part_precs_gen, complex_float_quadruple_rms_gen_var_1,
};
use malachite_float::{ComparableComplexFloatRef, ComplexBigExponentFloat, ComplexFloat};
use malachite_q::gaussian_rational::GaussianRational;
use std::cmp::Ordering::{self, *};
use std::cmp::max;

#[test]
fn test_mul_add_mul_prec_round() {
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
        let x = ComplexFloat::from_str(x).unwrap();
        let y = ComplexFloat::from_str(y).unwrap();
        let z = ComplexFloat::from_str(z).unwrap();
        let w = ComplexFloat::from_str(w).unwrap();
        for (r, o_re, o_im) in [
            x.clone().mul_add_mul_prec_round(
                y.clone(),
                z.clone(),
                w.clone(),
                prec_re,
                prec_im,
                rm_re,
                rm_im,
            ),
            x.clone().mul_add_mul_prec_round_val_val_val_ref(
                y.clone(),
                z.clone(),
                &w,
                prec_re,
                prec_im,
                rm_re,
                rm_im,
            ),
            x.clone().mul_add_mul_prec_round_val_val_ref_val(
                y.clone(),
                &z,
                w.clone(),
                prec_re,
                prec_im,
                rm_re,
                rm_im,
            ),
            x.clone().mul_add_mul_prec_round_val_val_ref_ref(
                y.clone(),
                &z,
                &w,
                prec_re,
                prec_im,
                rm_re,
                rm_im,
            ),
            x.clone().mul_add_mul_prec_round_val_ref_val_val(
                &y,
                z.clone(),
                w.clone(),
                prec_re,
                prec_im,
                rm_re,
                rm_im,
            ),
            x.clone().mul_add_mul_prec_round_val_ref_val_ref(
                &y,
                z.clone(),
                &w,
                prec_re,
                prec_im,
                rm_re,
                rm_im,
            ),
            x.clone().mul_add_mul_prec_round_val_ref_ref_val(
                &y,
                &z,
                w.clone(),
                prec_re,
                prec_im,
                rm_re,
                rm_im,
            ),
            x.clone()
                .mul_add_mul_prec_round_val_ref_ref_ref(&y, &z, &w, prec_re, prec_im, rm_re, rm_im),
            x.mul_add_mul_prec_round_ref_ref_ref_ref(&y, &z, &w, prec_re, prec_im, rm_re, rm_im),
        ] {
            assert!(r.is_valid());
            assert_eq!(ComparableComplexFloatRef(&r).to_string(), out);
            assert_eq!(o_re, o_re_out);
            assert_eq!(o_im, o_im_out);
        }
        let mut r = x.clone();
        let (o_re, o_im) = r.mul_add_mul_prec_round_assign(
            y.clone(),
            z.clone(),
            w.clone(),
            prec_re,
            prec_im,
            rm_re,
            rm_im,
        );
        assert!(r.is_valid());
        assert_eq!(ComparableComplexFloatRef(&r).to_string(), out);
        assert_eq!(o_re, o_re_out);
        assert_eq!(o_im, o_im_out);
        let mut r = x.clone();
        let (o_re, o_im) = r.mul_add_mul_prec_round_assign_val_val_ref(
            y.clone(),
            z.clone(),
            &w,
            prec_re,
            prec_im,
            rm_re,
            rm_im,
        );
        assert!(r.is_valid());
        assert_eq!(ComparableComplexFloatRef(&r).to_string(), out);
        assert_eq!(o_re, o_re_out);
        assert_eq!(o_im, o_im_out);
        let mut r = x.clone();
        let (o_re, o_im) = r.mul_add_mul_prec_round_assign_val_ref_val(
            y.clone(),
            &z,
            w.clone(),
            prec_re,
            prec_im,
            rm_re,
            rm_im,
        );
        assert!(r.is_valid());
        assert_eq!(ComparableComplexFloatRef(&r).to_string(), out);
        assert_eq!(o_re, o_re_out);
        assert_eq!(o_im, o_im_out);
        let mut r = x.clone();
        let (o_re, o_im) = r.mul_add_mul_prec_round_assign_val_ref_ref(
            y.clone(),
            &z,
            &w,
            prec_re,
            prec_im,
            rm_re,
            rm_im,
        );
        assert!(r.is_valid());
        assert_eq!(ComparableComplexFloatRef(&r).to_string(), out);
        assert_eq!(o_re, o_re_out);
        assert_eq!(o_im, o_im_out);
        let mut r = x.clone();
        let (o_re, o_im) = r.mul_add_mul_prec_round_assign_ref_val_val(
            &y,
            z.clone(),
            w.clone(),
            prec_re,
            prec_im,
            rm_re,
            rm_im,
        );
        assert!(r.is_valid());
        assert_eq!(ComparableComplexFloatRef(&r).to_string(), out);
        assert_eq!(o_re, o_re_out);
        assert_eq!(o_im, o_im_out);
        let mut r = x.clone();
        let (o_re, o_im) = r.mul_add_mul_prec_round_assign_ref_val_ref(
            &y,
            z.clone(),
            &w,
            prec_re,
            prec_im,
            rm_re,
            rm_im,
        );
        assert!(r.is_valid());
        assert_eq!(ComparableComplexFloatRef(&r).to_string(), out);
        assert_eq!(o_re, o_re_out);
        assert_eq!(o_im, o_im_out);
        let mut r = x.clone();
        let (o_re, o_im) = r.mul_add_mul_prec_round_assign_ref_ref_val(
            &y,
            &z,
            w.clone(),
            prec_re,
            prec_im,
            rm_re,
            rm_im,
        );
        assert!(r.is_valid());
        assert_eq!(ComparableComplexFloatRef(&r).to_string(), out);
        assert_eq!(o_re, o_re_out);
        assert_eq!(o_im, o_im_out);
        let mut r = x.clone();
        let (o_re, o_im) =
            r.mul_add_mul_prec_round_assign_ref_ref_ref(&y, &z, &w, prec_re, prec_im, rm_re, rm_im);
        assert!(r.is_valid());
        assert_eq!(ComparableComplexFloatRef(&r).to_string(), out);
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
        "4.0#1-2.0#1i",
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
        "8.0#1-4.0#1i",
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
        "4.0#1-4.0#1i",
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
        "8.0#1-2.0#1i",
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
        "8.0#1-2.0#1i",
        Greater,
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
        "4.0#1-2.8479886501673186138816618040437#100i",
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
        "8.0#1-2.8479886501673186138816618040437#100i",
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
        "4.0#1-2.8479886501673186138816618040437#100i",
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
        "8.0#1-2.8479886501673186138816618040437#100i",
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
        "8.0#1-2.8479886501673186138816618040437#100i",
        Greater,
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
        "7.7420160230721641880791139556095#100-2.0#1i",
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
        "7.7420160230721641880791139556095#100-4.0#1i",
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
        "7.7420160230721641880791139556095#100-4.0#1i",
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
        "7.7420160230721641880791139556095#100-2.0#1i",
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
        "7.7420160230721641880791139556095#100-2.0#1i",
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
        "7.7420120#20-2.8479886501673186#53i",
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
        "7.7420197#20-2.8479886501673186#53i",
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
        "7.7420120#20-2.8479886501673186#53i",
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
        "7.7420197#20-2.8479886501673186#53i",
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
        "7.7420197#20-2.8479886501673186#53i",
        Greater,
        Equal,
    );
    test(
        "0.0", "0.0", "0.0", "0.0", 10, 5, Nearest, Floor, "0.0", Equal, Equal,
    );
    test(
        "-0.0",
        "1.0",
        "-0.0",
        "1.0",
        10,
        5,
        Nearest,
        Floor,
        "-0.0-0.0i",
        Equal,
        Equal,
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
        "-0.0i",
        Equal,
        Equal,
    );
    test(
        "1.0+2.0i",
        "3.0+4.0i",
        "1.0+2.0i",
        "3.0+4.0i",
        10,
        5,
        Nearest,
        Floor,
        "-10.000#10+20.0#5i",
        Equal,
        Equal,
    );
    test(
        "1.0+2.0i", "3.0+4.0i", "5.0", "1.0-2.0i", 10, 5, Nearest, Floor, "-0.0i", Equal, Equal,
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
        "NaN+NaN*i",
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
        "Infinity+Infinity*i",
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
        "1.0000#10+1.00#5i",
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
        "1.0000#10+9.86e-31#5i",
        Less,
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
        "-3.8594#10-4.50#5i",
        Less,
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
        "9.0156#10-2.88#5i",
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
        "-2.8086#10-1.31#5i",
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
        Nearest,
        Floor,
        "-15.141#10+7.00#5i",
        Greater,
        Less,
    );
    test(
        "0.0", "0.0", "0.0", "0.0", 10, 5, Floor, Nearest, "-0.0", Equal, Equal,
    );
    test(
        "-0.0", "1.0", "-0.0", "1.0", 10, 5, Floor, Nearest, "-0.0", Equal, Equal,
    );
    test(
        "0.0", "1.0", "-0.0", "1.0-0.0i", 10, 5, Floor, Nearest, "-0.0", Equal, Equal,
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
        "-0.0",
        Equal,
        Equal,
    );
    test(
        "1.0+2.0i",
        "3.0+4.0i",
        "1.0+2.0i",
        "3.0+4.0i",
        10,
        5,
        Floor,
        Nearest,
        "-10.000#10+20.0#5i",
        Equal,
        Equal,
    );
    test(
        "1.0+2.0i", "3.0+4.0i", "5.0", "1.0-2.0i", 10, 5, Floor, Nearest, "-0.0", Equal, Equal,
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
        "NaN+NaN*i",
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
        "Infinity+Infinity*i",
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
        "1.0000#10+1.00#5i",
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
        "1.0000#10+9.86e-31#5i",
        Less,
        Less,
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
        "-3.8594#10-4.50#5i",
        Less,
        Less,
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
        "9.0000#10-2.75#5i",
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
        "-2.8086#10-1.31#5i",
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
        "-15.156#10+7.00#5i",
        Less,
        Less,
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
        "-3.0#3+11.0#4i",
        Equal,
        Equal,
    );
}

#[test]
fn test_mul_add_mul_prec() {
    let test = |x,
                y,
                z,
                w,
                prec_re: u64,
                prec_im: u64,
                out: &str,
                o_re_out: Ordering,
                o_im_out: Ordering| {
        let x = ComplexFloat::from_str(x).unwrap();
        let y = ComplexFloat::from_str(y).unwrap();
        let z = ComplexFloat::from_str(z).unwrap();
        let w = ComplexFloat::from_str(w).unwrap();
        for (r, o_re, o_im) in [
            x.clone()
                .mul_add_mul_prec(y.clone(), z.clone(), w.clone(), prec_re, prec_im),
            x.clone()
                .mul_add_mul_prec_val_val_val_ref(y.clone(), z.clone(), &w, prec_re, prec_im),
            x.clone()
                .mul_add_mul_prec_val_val_ref_val(y.clone(), &z, w.clone(), prec_re, prec_im),
            x.clone()
                .mul_add_mul_prec_val_val_ref_ref(y.clone(), &z, &w, prec_re, prec_im),
            x.clone()
                .mul_add_mul_prec_val_ref_val_val(&y, z.clone(), w.clone(), prec_re, prec_im),
            x.clone()
                .mul_add_mul_prec_val_ref_val_ref(&y, z.clone(), &w, prec_re, prec_im),
            x.clone()
                .mul_add_mul_prec_val_ref_ref_val(&y, &z, w.clone(), prec_re, prec_im),
            x.clone()
                .mul_add_mul_prec_val_ref_ref_ref(&y, &z, &w, prec_re, prec_im),
            x.mul_add_mul_prec_ref_ref_ref_ref(&y, &z, &w, prec_re, prec_im),
        ] {
            assert!(r.is_valid());
            assert_eq!(ComparableComplexFloatRef(&r).to_string(), out);
            assert_eq!(o_re, o_re_out);
            assert_eq!(o_im, o_im_out);
        }
        let mut r = x.clone();
        let (o_re, o_im) =
            r.mul_add_mul_prec_assign(y.clone(), z.clone(), w.clone(), prec_re, prec_im);
        assert!(r.is_valid());
        assert_eq!(ComparableComplexFloatRef(&r).to_string(), out);
        assert_eq!(o_re, o_re_out);
        assert_eq!(o_im, o_im_out);
        let mut r = x.clone();
        let (o_re, o_im) =
            r.mul_add_mul_prec_assign_val_val_ref(y.clone(), z.clone(), &w, prec_re, prec_im);
        assert!(r.is_valid());
        assert_eq!(ComparableComplexFloatRef(&r).to_string(), out);
        assert_eq!(o_re, o_re_out);
        assert_eq!(o_im, o_im_out);
        let mut r = x.clone();
        let (o_re, o_im) =
            r.mul_add_mul_prec_assign_val_ref_val(y.clone(), &z, w.clone(), prec_re, prec_im);
        assert!(r.is_valid());
        assert_eq!(ComparableComplexFloatRef(&r).to_string(), out);
        assert_eq!(o_re, o_re_out);
        assert_eq!(o_im, o_im_out);
        let mut r = x.clone();
        let (o_re, o_im) =
            r.mul_add_mul_prec_assign_val_ref_ref(y.clone(), &z, &w, prec_re, prec_im);
        assert!(r.is_valid());
        assert_eq!(ComparableComplexFloatRef(&r).to_string(), out);
        assert_eq!(o_re, o_re_out);
        assert_eq!(o_im, o_im_out);
        let mut r = x.clone();
        let (o_re, o_im) =
            r.mul_add_mul_prec_assign_ref_val_val(&y, z.clone(), w.clone(), prec_re, prec_im);
        assert!(r.is_valid());
        assert_eq!(ComparableComplexFloatRef(&r).to_string(), out);
        assert_eq!(o_re, o_re_out);
        assert_eq!(o_im, o_im_out);
        let mut r = x.clone();
        let (o_re, o_im) =
            r.mul_add_mul_prec_assign_ref_val_ref(&y, z.clone(), &w, prec_re, prec_im);
        assert!(r.is_valid());
        assert_eq!(ComparableComplexFloatRef(&r).to_string(), out);
        assert_eq!(o_re, o_re_out);
        assert_eq!(o_im, o_im_out);
        let mut r = x.clone();
        let (o_re, o_im) =
            r.mul_add_mul_prec_assign_ref_ref_val(&y, &z, w.clone(), prec_re, prec_im);
        assert!(r.is_valid());
        assert_eq!(ComparableComplexFloatRef(&r).to_string(), out);
        assert_eq!(o_re, o_re_out);
        assert_eq!(o_im, o_im_out);
        let mut r = x.clone();
        let (o_re, o_im) = r.mul_add_mul_prec_assign_ref_ref_ref(&y, &z, &w, prec_re, prec_im);
        assert!(r.is_valid());
        assert_eq!(ComparableComplexFloatRef(&r).to_string(), out);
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
        "8.0#1-2.0#1i",
        Greater,
        Greater,
    );
    test(
        "0.33333333-2.7182818i",
        "1.4142136+3.1415927i",
        "-1.6180340+0.5i",
        "0.70710678+0.25i",
        1,
        100,
        "8.0#1-2.8479886501673186138816618040437#100i",
        Greater,
        Equal,
    );
    test(
        "0.33333333-2.7182818i",
        "1.4142136+3.1415927i",
        "-1.6180340+0.5i",
        "0.70710678+0.25i",
        100,
        1,
        "7.7420160230721641880791139556095#100-2.0#1i",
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
        "7.7420197#20-2.8479886501673186#53i",
        Greater,
        Equal,
    );
    test("0.0", "0.0", "0.0", "0.0", 10, 5, "0.0", Equal, Equal);
    test("-0.0", "1.0", "-0.0", "1.0", 10, 5, "-0.0", Equal, Equal);
    test("0.0", "1.0", "-0.0", "1.0-0.0i", 10, 5, "0.0", Equal, Equal);
    test(
        "1.0+2.0i",
        "3.0+4.0i",
        "-1.0-2.0i",
        "3.0+4.0i",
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
        "3.0+4.0i",
        10,
        5,
        "-10.000#10+20.0#5i",
        Equal,
        Equal,
    );
    test(
        "1.0+2.0i", "3.0+4.0i", "5.0", "1.0-2.0i", 10, 5, "0.0", Equal, Equal,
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
        "NaN+NaN*i",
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
        "Infinity+Infinity*i",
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
        "1.0000#10+1.00#5i",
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
        "1.0000#10+9.86e-31#5i",
        Less,
        Less,
    );
    test(
        "0.0",
        "0.33333333-2.7182818i",
        "1.4142136+3.1415927i",
        "-1.6180340+0.5i",
        10,
        5,
        "-3.8594#10-4.50#5i",
        Less,
        Less,
    );
    test(
        "0.33333333-2.7182818i",
        "1.4142136+3.1415927i",
        "0.0",
        "-1.6180340+0.5i",
        10,
        5,
        "9.0156#10-2.75#5i",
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
        "-2.8086#10-1.31#5i",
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
        "-15.141#10+7.00#5i",
        Greater,
        Less,
    );
}

#[test]
fn test_mul_add_mul_round() {
    let test = |x, y, z, w, rm_re, rm_im, out: &str, o_re_out: Ordering, o_im_out: Ordering| {
        let x = ComplexFloat::from_str(x).unwrap();
        let y = ComplexFloat::from_str(y).unwrap();
        let z = ComplexFloat::from_str(z).unwrap();
        let w = ComplexFloat::from_str(w).unwrap();
        for (r, o_re, o_im) in [
            x.clone()
                .mul_add_mul_round(y.clone(), z.clone(), w.clone(), rm_re, rm_im),
            x.clone()
                .mul_add_mul_round_val_val_val_ref(y.clone(), z.clone(), &w, rm_re, rm_im),
            x.clone()
                .mul_add_mul_round_val_val_ref_val(y.clone(), &z, w.clone(), rm_re, rm_im),
            x.clone()
                .mul_add_mul_round_val_val_ref_ref(y.clone(), &z, &w, rm_re, rm_im),
            x.clone()
                .mul_add_mul_round_val_ref_val_val(&y, z.clone(), w.clone(), rm_re, rm_im),
            x.clone()
                .mul_add_mul_round_val_ref_val_ref(&y, z.clone(), &w, rm_re, rm_im),
            x.clone()
                .mul_add_mul_round_val_ref_ref_val(&y, &z, w.clone(), rm_re, rm_im),
            x.clone()
                .mul_add_mul_round_val_ref_ref_ref(&y, &z, &w, rm_re, rm_im),
            x.mul_add_mul_round_ref_ref_ref_ref(&y, &z, &w, rm_re, rm_im),
        ] {
            assert!(r.is_valid());
            assert_eq!(ComparableComplexFloatRef(&r).to_string(), out);
            assert_eq!(o_re, o_re_out);
            assert_eq!(o_im, o_im_out);
        }
        let mut r = x.clone();
        let (o_re, o_im) =
            r.mul_add_mul_round_assign(y.clone(), z.clone(), w.clone(), rm_re, rm_im);
        assert!(r.is_valid());
        assert_eq!(ComparableComplexFloatRef(&r).to_string(), out);
        assert_eq!(o_re, o_re_out);
        assert_eq!(o_im, o_im_out);
        let mut r = x.clone();
        let (o_re, o_im) =
            r.mul_add_mul_round_assign_val_val_ref(y.clone(), z.clone(), &w, rm_re, rm_im);
        assert!(r.is_valid());
        assert_eq!(ComparableComplexFloatRef(&r).to_string(), out);
        assert_eq!(o_re, o_re_out);
        assert_eq!(o_im, o_im_out);
        let mut r = x.clone();
        let (o_re, o_im) =
            r.mul_add_mul_round_assign_val_ref_val(y.clone(), &z, w.clone(), rm_re, rm_im);
        assert!(r.is_valid());
        assert_eq!(ComparableComplexFloatRef(&r).to_string(), out);
        assert_eq!(o_re, o_re_out);
        assert_eq!(o_im, o_im_out);
        let mut r = x.clone();
        let (o_re, o_im) = r.mul_add_mul_round_assign_val_ref_ref(y.clone(), &z, &w, rm_re, rm_im);
        assert!(r.is_valid());
        assert_eq!(ComparableComplexFloatRef(&r).to_string(), out);
        assert_eq!(o_re, o_re_out);
        assert_eq!(o_im, o_im_out);
        let mut r = x.clone();
        let (o_re, o_im) =
            r.mul_add_mul_round_assign_ref_val_val(&y, z.clone(), w.clone(), rm_re, rm_im);
        assert!(r.is_valid());
        assert_eq!(ComparableComplexFloatRef(&r).to_string(), out);
        assert_eq!(o_re, o_re_out);
        assert_eq!(o_im, o_im_out);
        let mut r = x.clone();
        let (o_re, o_im) = r.mul_add_mul_round_assign_ref_val_ref(&y, z.clone(), &w, rm_re, rm_im);
        assert!(r.is_valid());
        assert_eq!(ComparableComplexFloatRef(&r).to_string(), out);
        assert_eq!(o_re, o_re_out);
        assert_eq!(o_im, o_im_out);
        let mut r = x.clone();
        let (o_re, o_im) = r.mul_add_mul_round_assign_ref_ref_val(&y, &z, w.clone(), rm_re, rm_im);
        assert!(r.is_valid());
        assert_eq!(ComparableComplexFloatRef(&r).to_string(), out);
        assert_eq!(o_re, o_re_out);
        assert_eq!(o_im, o_im_out);
        let mut r = x.clone();
        let (o_re, o_im) = r.mul_add_mul_round_assign_ref_ref_ref(&y, &z, &w, rm_re, rm_im);
        assert!(r.is_valid());
        assert_eq!(ComparableComplexFloatRef(&r).to_string(), out);
        assert_eq!(o_re, o_re_out);
        assert_eq!(o_im, o_im_out);
    };
    test(
        "0.33333333-2.7182818i",
        "1.4142136+3.1415927i",
        "-1.6180340+0.5i",
        "0.70710678+0.25i",
        Floor,
        Ceiling,
        "7.742016017#27-2.847988635#27i",
        Less,
        Greater,
    );
    test(
        "0.33333333-2.7182818i",
        "1.4142136+3.1415927i",
        "-1.6180340+0.5i",
        "0.70710678+0.25i",
        Ceiling,
        Floor,
        "7.742016077#27-2.847988665#27i",
        Greater,
        Less,
    );
    test(
        "0.33333333-2.7182818i",
        "1.4142136+3.1415927i",
        "-1.6180340+0.5i",
        "0.70710678+0.25i",
        Down,
        Up,
        "7.742016017#27-2.847988665#27i",
        Less,
        Less,
    );
    test(
        "0.33333333-2.7182818i",
        "1.4142136+3.1415927i",
        "-1.6180340+0.5i",
        "0.70710678+0.25i",
        Up,
        Down,
        "7.742016077#27-2.847988635#27i",
        Greater,
        Greater,
    );
    test(
        "0.33333333-2.7182818i",
        "1.4142136+3.1415927i",
        "-1.6180340+0.5i",
        "0.70710678+0.25i",
        Nearest,
        Nearest,
        "7.742016017#27-2.847988635#27i",
        Less,
        Greater,
    );
    test(
        "0.0", "0.0", "0.0", "0.0", Nearest, Floor, "0.0", Equal, Equal,
    );
    test(
        "-0.0",
        "1.0",
        "-0.0",
        "1.0",
        Nearest,
        Floor,
        "-0.0-0.0i",
        Equal,
        Equal,
    );
    test(
        "0.0", "1.0", "-0.0", "1.0-0.0i", Nearest, Floor, "0.0", Equal, Equal,
    );
    test(
        "1.0+2.0i",
        "3.0+4.0i",
        "-1.0-2.0i",
        "3.0+4.0i",
        Nearest,
        Floor,
        "-0.0i",
        Equal,
        Equal,
    );
    test(
        "1.0+2.0i",
        "3.0+4.0i",
        "1.0+2.0i",
        "3.0+4.0i",
        Nearest,
        Floor,
        "-8.0#2+16.0#2i",
        Greater,
        Less,
    );
    test(
        "1.0+2.0i", "3.0+4.0i", "5.0", "1.0-2.0i", Nearest, Floor, "-0.0i", Equal, Equal,
    );
    test(
        "Infinity",
        "1.0+1.0i",
        "1.0",
        "1.0",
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
        "1.0+1.0i",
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
        "1.0",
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
        Nearest,
        Floor,
        "1.000#7+1.000#7i",
        Less,
        Equal,
    );
    test(
        "1.0",
        "1.0",
        "1.0e-30",
        "1.0+1.0i",
        Nearest,
        Floor,
        "1.000#7+9.984e-31#7i",
        Less,
        Equal,
    );
    test(
        "0.0",
        "0.33333333-2.7182818i",
        "1.4142136+3.1415927i",
        "-1.6180340+0.5i",
        Nearest,
        Floor,
        "-3.859042048#27-4.376097083#27i",
        Less,
        Less,
    );
    test(
        "0.33333333-2.7182818i",
        "1.4142136+3.1415927i",
        "0.0",
        "-1.6180340+0.5i",
        Nearest,
        Floor,
        "9.011138797#27-2.797033548#27i",
        Less,
        Less,
    );
    test(
        "0.33333333-2.7182818i",
        "1.0",
        "1.4142136+3.1415927i",
        "1.0i",
        Nearest,
        Floor,
        "-2.808259368#27-1.304068208#27i",
        Greater,
        Equal,
    );
    test(
        "0.33333333-2.7182818i",
        "0.33333333-2.7182818i",
        "1.4142136+3.1415927i",
        "1.4142136+3.1415927i",
        Nearest,
        Floor,
        "-15.14754951#27+7.073578417#27i",
        Greater,
        Less,
    );
}

#[test]
#[should_panic]
fn mul_add_mul_prec_round_fail_1() {
    let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    let y = ComplexFloat::from_str("1.4142136+3.1415927i").unwrap();
    let z = ComplexFloat::from_str("-1.6180340+0.5i").unwrap();
    let w = ComplexFloat::from_str("0.70710678+0.25i").unwrap();
    x.mul_add_mul_prec_round(y, z, w, 0, 10, Floor, Floor);
}

#[test]
#[should_panic]
fn mul_add_mul_prec_round_val_val_val_ref_fail_1() {
    let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    let y = ComplexFloat::from_str("1.4142136+3.1415927i").unwrap();
    let z = ComplexFloat::from_str("-1.6180340+0.5i").unwrap();
    let w = ComplexFloat::from_str("0.70710678+0.25i").unwrap();
    x.mul_add_mul_prec_round_val_val_val_ref(y, z, &w, 0, 10, Floor, Floor);
}

#[test]
#[should_panic]
fn mul_add_mul_prec_round_val_val_ref_val_fail_1() {
    let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    let y = ComplexFloat::from_str("1.4142136+3.1415927i").unwrap();
    let z = ComplexFloat::from_str("-1.6180340+0.5i").unwrap();
    let w = ComplexFloat::from_str("0.70710678+0.25i").unwrap();
    x.mul_add_mul_prec_round_val_val_ref_val(y, &z, w, 0, 10, Floor, Floor);
}

#[test]
#[should_panic]
fn mul_add_mul_prec_round_val_val_ref_ref_fail_1() {
    let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    let y = ComplexFloat::from_str("1.4142136+3.1415927i").unwrap();
    let z = ComplexFloat::from_str("-1.6180340+0.5i").unwrap();
    let w = ComplexFloat::from_str("0.70710678+0.25i").unwrap();
    x.mul_add_mul_prec_round_val_val_ref_ref(y, &z, &w, 0, 10, Floor, Floor);
}

#[test]
#[should_panic]
fn mul_add_mul_prec_round_val_ref_val_val_fail_1() {
    let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    let y = ComplexFloat::from_str("1.4142136+3.1415927i").unwrap();
    let z = ComplexFloat::from_str("-1.6180340+0.5i").unwrap();
    let w = ComplexFloat::from_str("0.70710678+0.25i").unwrap();
    x.mul_add_mul_prec_round_val_ref_val_val(&y, z, w, 0, 10, Floor, Floor);
}

#[test]
#[should_panic]
fn mul_add_mul_prec_round_val_ref_val_ref_fail_1() {
    let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    let y = ComplexFloat::from_str("1.4142136+3.1415927i").unwrap();
    let z = ComplexFloat::from_str("-1.6180340+0.5i").unwrap();
    let w = ComplexFloat::from_str("0.70710678+0.25i").unwrap();
    x.mul_add_mul_prec_round_val_ref_val_ref(&y, z, &w, 0, 10, Floor, Floor);
}

#[test]
#[should_panic]
fn mul_add_mul_prec_round_val_ref_ref_val_fail_1() {
    let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    let y = ComplexFloat::from_str("1.4142136+3.1415927i").unwrap();
    let z = ComplexFloat::from_str("-1.6180340+0.5i").unwrap();
    let w = ComplexFloat::from_str("0.70710678+0.25i").unwrap();
    x.mul_add_mul_prec_round_val_ref_ref_val(&y, &z, w, 0, 10, Floor, Floor);
}

#[test]
#[should_panic]
fn mul_add_mul_prec_round_val_ref_ref_ref_fail_1() {
    let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    let y = ComplexFloat::from_str("1.4142136+3.1415927i").unwrap();
    let z = ComplexFloat::from_str("-1.6180340+0.5i").unwrap();
    let w = ComplexFloat::from_str("0.70710678+0.25i").unwrap();
    x.mul_add_mul_prec_round_val_ref_ref_ref(&y, &z, &w, 0, 10, Floor, Floor);
}

#[test]
#[should_panic]
fn mul_add_mul_prec_round_ref_ref_ref_ref_fail_1() {
    let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    let y = ComplexFloat::from_str("1.4142136+3.1415927i").unwrap();
    let z = ComplexFloat::from_str("-1.6180340+0.5i").unwrap();
    let w = ComplexFloat::from_str("0.70710678+0.25i").unwrap();
    x.mul_add_mul_prec_round_ref_ref_ref_ref(&y, &z, &w, 0, 10, Floor, Floor);
}

#[test]
#[should_panic]
fn mul_add_mul_prec_round_assign_fail_1() {
    let mut x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    let y = ComplexFloat::from_str("1.4142136+3.1415927i").unwrap();
    let z = ComplexFloat::from_str("-1.6180340+0.5i").unwrap();
    let w = ComplexFloat::from_str("0.70710678+0.25i").unwrap();
    x.mul_add_mul_prec_round_assign(y, z, w, 0, 10, Floor, Floor);
}

#[test]
#[should_panic]
fn mul_add_mul_prec_round_assign_val_val_ref_fail_1() {
    let mut x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    let y = ComplexFloat::from_str("1.4142136+3.1415927i").unwrap();
    let z = ComplexFloat::from_str("-1.6180340+0.5i").unwrap();
    let w = ComplexFloat::from_str("0.70710678+0.25i").unwrap();
    x.mul_add_mul_prec_round_assign_val_val_ref(y, z, &w, 0, 10, Floor, Floor);
}

#[test]
#[should_panic]
fn mul_add_mul_prec_round_assign_val_ref_val_fail_1() {
    let mut x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    let y = ComplexFloat::from_str("1.4142136+3.1415927i").unwrap();
    let z = ComplexFloat::from_str("-1.6180340+0.5i").unwrap();
    let w = ComplexFloat::from_str("0.70710678+0.25i").unwrap();
    x.mul_add_mul_prec_round_assign_val_ref_val(y, &z, w, 0, 10, Floor, Floor);
}

#[test]
#[should_panic]
fn mul_add_mul_prec_round_assign_val_ref_ref_fail_1() {
    let mut x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    let y = ComplexFloat::from_str("1.4142136+3.1415927i").unwrap();
    let z = ComplexFloat::from_str("-1.6180340+0.5i").unwrap();
    let w = ComplexFloat::from_str("0.70710678+0.25i").unwrap();
    x.mul_add_mul_prec_round_assign_val_ref_ref(y, &z, &w, 0, 10, Floor, Floor);
}

#[test]
#[should_panic]
fn mul_add_mul_prec_round_assign_ref_val_val_fail_1() {
    let mut x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    let y = ComplexFloat::from_str("1.4142136+3.1415927i").unwrap();
    let z = ComplexFloat::from_str("-1.6180340+0.5i").unwrap();
    let w = ComplexFloat::from_str("0.70710678+0.25i").unwrap();
    x.mul_add_mul_prec_round_assign_ref_val_val(&y, z, w, 0, 10, Floor, Floor);
}

#[test]
#[should_panic]
fn mul_add_mul_prec_round_assign_ref_val_ref_fail_1() {
    let mut x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    let y = ComplexFloat::from_str("1.4142136+3.1415927i").unwrap();
    let z = ComplexFloat::from_str("-1.6180340+0.5i").unwrap();
    let w = ComplexFloat::from_str("0.70710678+0.25i").unwrap();
    x.mul_add_mul_prec_round_assign_ref_val_ref(&y, z, &w, 0, 10, Floor, Floor);
}

#[test]
#[should_panic]
fn mul_add_mul_prec_round_assign_ref_ref_val_fail_1() {
    let mut x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    let y = ComplexFloat::from_str("1.4142136+3.1415927i").unwrap();
    let z = ComplexFloat::from_str("-1.6180340+0.5i").unwrap();
    let w = ComplexFloat::from_str("0.70710678+0.25i").unwrap();
    x.mul_add_mul_prec_round_assign_ref_ref_val(&y, &z, w, 0, 10, Floor, Floor);
}

#[test]
#[should_panic]
fn mul_add_mul_prec_round_assign_ref_ref_ref_fail_1() {
    let mut x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    let y = ComplexFloat::from_str("1.4142136+3.1415927i").unwrap();
    let z = ComplexFloat::from_str("-1.6180340+0.5i").unwrap();
    let w = ComplexFloat::from_str("0.70710678+0.25i").unwrap();
    x.mul_add_mul_prec_round_assign_ref_ref_ref(&y, &z, &w, 0, 10, Floor, Floor);
}

#[test]
#[should_panic]
fn mul_add_mul_prec_round_fail_2() {
    let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    let y = ComplexFloat::from_str("1.4142136+3.1415927i").unwrap();
    let z = ComplexFloat::from_str("-1.6180340+0.5i").unwrap();
    let w = ComplexFloat::from_str("0.70710678+0.25i").unwrap();
    x.mul_add_mul_prec_round(y, z, w, 10, 0, Floor, Floor);
}

#[test]
#[should_panic]
fn mul_add_mul_prec_round_ref_ref_ref_ref_fail_2() {
    let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    let y = ComplexFloat::from_str("1.4142136+3.1415927i").unwrap();
    let z = ComplexFloat::from_str("-1.6180340+0.5i").unwrap();
    let w = ComplexFloat::from_str("0.70710678+0.25i").unwrap();
    x.mul_add_mul_prec_round_ref_ref_ref_ref(&y, &z, &w, 10, 0, Floor, Floor);
}

#[test]
#[should_panic]
fn mul_add_mul_prec_round_assign_fail_2() {
    let mut x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    let y = ComplexFloat::from_str("1.4142136+3.1415927i").unwrap();
    let z = ComplexFloat::from_str("-1.6180340+0.5i").unwrap();
    let w = ComplexFloat::from_str("0.70710678+0.25i").unwrap();
    x.mul_add_mul_prec_round_assign(y, z, w, 10, 0, Floor, Floor);
}

#[test]
#[should_panic]
fn mul_add_mul_prec_round_assign_ref_ref_ref_fail_2() {
    let mut x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    let y = ComplexFloat::from_str("1.4142136+3.1415927i").unwrap();
    let z = ComplexFloat::from_str("-1.6180340+0.5i").unwrap();
    let w = ComplexFloat::from_str("0.70710678+0.25i").unwrap();
    x.mul_add_mul_prec_round_assign_ref_ref_ref(&y, &z, &w, 10, 0, Floor, Floor);
}

#[test]
#[should_panic]
fn mul_add_mul_prec_round_fail_3() {
    let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    let y = ComplexFloat::from_str("1.4142136+3.1415927i").unwrap();
    let z = ComplexFloat::from_str("-1.6180340+0.5i").unwrap();
    let w = ComplexFloat::from_str("0.70710678+0.25i").unwrap();
    x.mul_add_mul_prec_round(y, z, w, 5, 5, Exact, Floor);
}

#[test]
#[should_panic]
fn mul_add_mul_prec_round_ref_ref_ref_ref_fail_3() {
    let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    let y = ComplexFloat::from_str("1.4142136+3.1415927i").unwrap();
    let z = ComplexFloat::from_str("-1.6180340+0.5i").unwrap();
    let w = ComplexFloat::from_str("0.70710678+0.25i").unwrap();
    x.mul_add_mul_prec_round_ref_ref_ref_ref(&y, &z, &w, 5, 5, Exact, Floor);
}

#[test]
#[should_panic]
fn mul_add_mul_prec_round_assign_fail_3() {
    let mut x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    let y = ComplexFloat::from_str("1.4142136+3.1415927i").unwrap();
    let z = ComplexFloat::from_str("-1.6180340+0.5i").unwrap();
    let w = ComplexFloat::from_str("0.70710678+0.25i").unwrap();
    x.mul_add_mul_prec_round_assign(y, z, w, 5, 5, Exact, Floor);
}

#[test]
#[should_panic]
fn mul_add_mul_prec_round_assign_ref_ref_ref_fail_3() {
    let mut x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    let y = ComplexFloat::from_str("1.4142136+3.1415927i").unwrap();
    let z = ComplexFloat::from_str("-1.6180340+0.5i").unwrap();
    let w = ComplexFloat::from_str("0.70710678+0.25i").unwrap();
    x.mul_add_mul_prec_round_assign_ref_ref_ref(&y, &z, &w, 5, 5, Exact, Floor);
}

#[test]
#[should_panic]
fn mul_add_mul_prec_round_fail_4() {
    let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    let y = ComplexFloat::from_str("1.4142136+3.1415927i").unwrap();
    let z = ComplexFloat::from_str("-1.6180340+0.5i").unwrap();
    let w = ComplexFloat::from_str("0.70710678+0.25i").unwrap();
    x.mul_add_mul_prec_round(y, z, w, 5, 5, Floor, Exact);
}

#[test]
#[should_panic]
fn mul_add_mul_prec_round_ref_ref_ref_ref_fail_4() {
    let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    let y = ComplexFloat::from_str("1.4142136+3.1415927i").unwrap();
    let z = ComplexFloat::from_str("-1.6180340+0.5i").unwrap();
    let w = ComplexFloat::from_str("0.70710678+0.25i").unwrap();
    x.mul_add_mul_prec_round_ref_ref_ref_ref(&y, &z, &w, 5, 5, Floor, Exact);
}

#[test]
#[should_panic]
fn mul_add_mul_prec_round_assign_fail_4() {
    let mut x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    let y = ComplexFloat::from_str("1.4142136+3.1415927i").unwrap();
    let z = ComplexFloat::from_str("-1.6180340+0.5i").unwrap();
    let w = ComplexFloat::from_str("0.70710678+0.25i").unwrap();
    x.mul_add_mul_prec_round_assign(y, z, w, 5, 5, Floor, Exact);
}

#[test]
#[should_panic]
fn mul_add_mul_prec_round_assign_ref_ref_ref_fail_4() {
    let mut x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    let y = ComplexFloat::from_str("1.4142136+3.1415927i").unwrap();
    let z = ComplexFloat::from_str("-1.6180340+0.5i").unwrap();
    let w = ComplexFloat::from_str("0.70710678+0.25i").unwrap();
    x.mul_add_mul_prec_round_assign_ref_ref_ref(&y, &z, &w, 5, 5, Floor, Exact);
}

#[test]
#[should_panic]
fn mul_add_mul_prec_fail_1() {
    let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    let y = ComplexFloat::from_str("1.4142136+3.1415927i").unwrap();
    let z = ComplexFloat::from_str("-1.6180340+0.5i").unwrap();
    let w = ComplexFloat::from_str("0.70710678+0.25i").unwrap();
    x.mul_add_mul_prec(y, z, w, 0, 10);
}

#[test]
#[should_panic]
fn mul_add_mul_prec_val_val_val_ref_fail_1() {
    let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    let y = ComplexFloat::from_str("1.4142136+3.1415927i").unwrap();
    let z = ComplexFloat::from_str("-1.6180340+0.5i").unwrap();
    let w = ComplexFloat::from_str("0.70710678+0.25i").unwrap();
    x.mul_add_mul_prec_val_val_val_ref(y, z, &w, 0, 10);
}

#[test]
#[should_panic]
fn mul_add_mul_prec_val_val_ref_val_fail_1() {
    let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    let y = ComplexFloat::from_str("1.4142136+3.1415927i").unwrap();
    let z = ComplexFloat::from_str("-1.6180340+0.5i").unwrap();
    let w = ComplexFloat::from_str("0.70710678+0.25i").unwrap();
    x.mul_add_mul_prec_val_val_ref_val(y, &z, w, 0, 10);
}

#[test]
#[should_panic]
fn mul_add_mul_prec_val_val_ref_ref_fail_1() {
    let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    let y = ComplexFloat::from_str("1.4142136+3.1415927i").unwrap();
    let z = ComplexFloat::from_str("-1.6180340+0.5i").unwrap();
    let w = ComplexFloat::from_str("0.70710678+0.25i").unwrap();
    x.mul_add_mul_prec_val_val_ref_ref(y, &z, &w, 0, 10);
}

#[test]
#[should_panic]
fn mul_add_mul_prec_val_ref_val_val_fail_1() {
    let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    let y = ComplexFloat::from_str("1.4142136+3.1415927i").unwrap();
    let z = ComplexFloat::from_str("-1.6180340+0.5i").unwrap();
    let w = ComplexFloat::from_str("0.70710678+0.25i").unwrap();
    x.mul_add_mul_prec_val_ref_val_val(&y, z, w, 0, 10);
}

#[test]
#[should_panic]
fn mul_add_mul_prec_val_ref_val_ref_fail_1() {
    let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    let y = ComplexFloat::from_str("1.4142136+3.1415927i").unwrap();
    let z = ComplexFloat::from_str("-1.6180340+0.5i").unwrap();
    let w = ComplexFloat::from_str("0.70710678+0.25i").unwrap();
    x.mul_add_mul_prec_val_ref_val_ref(&y, z, &w, 0, 10);
}

#[test]
#[should_panic]
fn mul_add_mul_prec_val_ref_ref_val_fail_1() {
    let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    let y = ComplexFloat::from_str("1.4142136+3.1415927i").unwrap();
    let z = ComplexFloat::from_str("-1.6180340+0.5i").unwrap();
    let w = ComplexFloat::from_str("0.70710678+0.25i").unwrap();
    x.mul_add_mul_prec_val_ref_ref_val(&y, &z, w, 0, 10);
}

#[test]
#[should_panic]
fn mul_add_mul_prec_val_ref_ref_ref_fail_1() {
    let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    let y = ComplexFloat::from_str("1.4142136+3.1415927i").unwrap();
    let z = ComplexFloat::from_str("-1.6180340+0.5i").unwrap();
    let w = ComplexFloat::from_str("0.70710678+0.25i").unwrap();
    x.mul_add_mul_prec_val_ref_ref_ref(&y, &z, &w, 0, 10);
}

#[test]
#[should_panic]
fn mul_add_mul_prec_ref_ref_ref_ref_fail_1() {
    let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    let y = ComplexFloat::from_str("1.4142136+3.1415927i").unwrap();
    let z = ComplexFloat::from_str("-1.6180340+0.5i").unwrap();
    let w = ComplexFloat::from_str("0.70710678+0.25i").unwrap();
    x.mul_add_mul_prec_ref_ref_ref_ref(&y, &z, &w, 0, 10);
}

#[test]
#[should_panic]
fn mul_add_mul_prec_assign_fail_1() {
    let mut x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    let y = ComplexFloat::from_str("1.4142136+3.1415927i").unwrap();
    let z = ComplexFloat::from_str("-1.6180340+0.5i").unwrap();
    let w = ComplexFloat::from_str("0.70710678+0.25i").unwrap();
    x.mul_add_mul_prec_assign(y, z, w, 0, 10);
}

#[test]
#[should_panic]
fn mul_add_mul_prec_assign_val_val_ref_fail_1() {
    let mut x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    let y = ComplexFloat::from_str("1.4142136+3.1415927i").unwrap();
    let z = ComplexFloat::from_str("-1.6180340+0.5i").unwrap();
    let w = ComplexFloat::from_str("0.70710678+0.25i").unwrap();
    x.mul_add_mul_prec_assign_val_val_ref(y, z, &w, 0, 10);
}

#[test]
#[should_panic]
fn mul_add_mul_prec_assign_val_ref_val_fail_1() {
    let mut x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    let y = ComplexFloat::from_str("1.4142136+3.1415927i").unwrap();
    let z = ComplexFloat::from_str("-1.6180340+0.5i").unwrap();
    let w = ComplexFloat::from_str("0.70710678+0.25i").unwrap();
    x.mul_add_mul_prec_assign_val_ref_val(y, &z, w, 0, 10);
}

#[test]
#[should_panic]
fn mul_add_mul_prec_assign_val_ref_ref_fail_1() {
    let mut x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    let y = ComplexFloat::from_str("1.4142136+3.1415927i").unwrap();
    let z = ComplexFloat::from_str("-1.6180340+0.5i").unwrap();
    let w = ComplexFloat::from_str("0.70710678+0.25i").unwrap();
    x.mul_add_mul_prec_assign_val_ref_ref(y, &z, &w, 0, 10);
}

#[test]
#[should_panic]
fn mul_add_mul_prec_assign_ref_val_val_fail_1() {
    let mut x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    let y = ComplexFloat::from_str("1.4142136+3.1415927i").unwrap();
    let z = ComplexFloat::from_str("-1.6180340+0.5i").unwrap();
    let w = ComplexFloat::from_str("0.70710678+0.25i").unwrap();
    x.mul_add_mul_prec_assign_ref_val_val(&y, z, w, 0, 10);
}

#[test]
#[should_panic]
fn mul_add_mul_prec_assign_ref_val_ref_fail_1() {
    let mut x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    let y = ComplexFloat::from_str("1.4142136+3.1415927i").unwrap();
    let z = ComplexFloat::from_str("-1.6180340+0.5i").unwrap();
    let w = ComplexFloat::from_str("0.70710678+0.25i").unwrap();
    x.mul_add_mul_prec_assign_ref_val_ref(&y, z, &w, 0, 10);
}

#[test]
#[should_panic]
fn mul_add_mul_prec_assign_ref_ref_val_fail_1() {
    let mut x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    let y = ComplexFloat::from_str("1.4142136+3.1415927i").unwrap();
    let z = ComplexFloat::from_str("-1.6180340+0.5i").unwrap();
    let w = ComplexFloat::from_str("0.70710678+0.25i").unwrap();
    x.mul_add_mul_prec_assign_ref_ref_val(&y, &z, w, 0, 10);
}

#[test]
#[should_panic]
fn mul_add_mul_prec_assign_ref_ref_ref_fail_1() {
    let mut x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    let y = ComplexFloat::from_str("1.4142136+3.1415927i").unwrap();
    let z = ComplexFloat::from_str("-1.6180340+0.5i").unwrap();
    let w = ComplexFloat::from_str("0.70710678+0.25i").unwrap();
    x.mul_add_mul_prec_assign_ref_ref_ref(&y, &z, &w, 0, 10);
}

#[test]
#[should_panic]
fn mul_add_mul_prec_fail_2() {
    let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    let y = ComplexFloat::from_str("1.4142136+3.1415927i").unwrap();
    let z = ComplexFloat::from_str("-1.6180340+0.5i").unwrap();
    let w = ComplexFloat::from_str("0.70710678+0.25i").unwrap();
    x.mul_add_mul_prec(y, z, w, 10, 0);
}

#[test]
#[should_panic]
fn mul_add_mul_prec_ref_ref_ref_ref_fail_2() {
    let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    let y = ComplexFloat::from_str("1.4142136+3.1415927i").unwrap();
    let z = ComplexFloat::from_str("-1.6180340+0.5i").unwrap();
    let w = ComplexFloat::from_str("0.70710678+0.25i").unwrap();
    x.mul_add_mul_prec_ref_ref_ref_ref(&y, &z, &w, 10, 0);
}

#[test]
#[should_panic]
fn mul_add_mul_prec_assign_fail_2() {
    let mut x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    let y = ComplexFloat::from_str("1.4142136+3.1415927i").unwrap();
    let z = ComplexFloat::from_str("-1.6180340+0.5i").unwrap();
    let w = ComplexFloat::from_str("0.70710678+0.25i").unwrap();
    x.mul_add_mul_prec_assign(y, z, w, 10, 0);
}

#[test]
#[should_panic]
fn mul_add_mul_prec_assign_ref_ref_ref_fail_2() {
    let mut x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    let y = ComplexFloat::from_str("1.4142136+3.1415927i").unwrap();
    let z = ComplexFloat::from_str("-1.6180340+0.5i").unwrap();
    let w = ComplexFloat::from_str("0.70710678+0.25i").unwrap();
    x.mul_add_mul_prec_assign_ref_ref_ref(&y, &z, &w, 10, 0);
}

#[test]
#[should_panic]
fn mul_add_mul_round_fail_1() {
    let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    let y = ComplexFloat::from_str("1.4142136+3.1415927i").unwrap();
    let z = ComplexFloat::from_str("-1.6180340+0.5i").unwrap();
    let w = ComplexFloat::from_str("0.70710678+0.25i").unwrap();
    x.mul_add_mul_round(y, z, w, Exact, Floor);
}

#[test]
#[should_panic]
fn mul_add_mul_round_val_val_val_ref_fail_1() {
    let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    let y = ComplexFloat::from_str("1.4142136+3.1415927i").unwrap();
    let z = ComplexFloat::from_str("-1.6180340+0.5i").unwrap();
    let w = ComplexFloat::from_str("0.70710678+0.25i").unwrap();
    x.mul_add_mul_round_val_val_val_ref(y, z, &w, Exact, Floor);
}

#[test]
#[should_panic]
fn mul_add_mul_round_val_val_ref_val_fail_1() {
    let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    let y = ComplexFloat::from_str("1.4142136+3.1415927i").unwrap();
    let z = ComplexFloat::from_str("-1.6180340+0.5i").unwrap();
    let w = ComplexFloat::from_str("0.70710678+0.25i").unwrap();
    x.mul_add_mul_round_val_val_ref_val(y, &z, w, Exact, Floor);
}

#[test]
#[should_panic]
fn mul_add_mul_round_val_val_ref_ref_fail_1() {
    let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    let y = ComplexFloat::from_str("1.4142136+3.1415927i").unwrap();
    let z = ComplexFloat::from_str("-1.6180340+0.5i").unwrap();
    let w = ComplexFloat::from_str("0.70710678+0.25i").unwrap();
    x.mul_add_mul_round_val_val_ref_ref(y, &z, &w, Exact, Floor);
}

#[test]
#[should_panic]
fn mul_add_mul_round_val_ref_val_val_fail_1() {
    let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    let y = ComplexFloat::from_str("1.4142136+3.1415927i").unwrap();
    let z = ComplexFloat::from_str("-1.6180340+0.5i").unwrap();
    let w = ComplexFloat::from_str("0.70710678+0.25i").unwrap();
    x.mul_add_mul_round_val_ref_val_val(&y, z, w, Exact, Floor);
}

#[test]
#[should_panic]
fn mul_add_mul_round_val_ref_val_ref_fail_1() {
    let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    let y = ComplexFloat::from_str("1.4142136+3.1415927i").unwrap();
    let z = ComplexFloat::from_str("-1.6180340+0.5i").unwrap();
    let w = ComplexFloat::from_str("0.70710678+0.25i").unwrap();
    x.mul_add_mul_round_val_ref_val_ref(&y, z, &w, Exact, Floor);
}

#[test]
#[should_panic]
fn mul_add_mul_round_val_ref_ref_val_fail_1() {
    let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    let y = ComplexFloat::from_str("1.4142136+3.1415927i").unwrap();
    let z = ComplexFloat::from_str("-1.6180340+0.5i").unwrap();
    let w = ComplexFloat::from_str("0.70710678+0.25i").unwrap();
    x.mul_add_mul_round_val_ref_ref_val(&y, &z, w, Exact, Floor);
}

#[test]
#[should_panic]
fn mul_add_mul_round_val_ref_ref_ref_fail_1() {
    let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    let y = ComplexFloat::from_str("1.4142136+3.1415927i").unwrap();
    let z = ComplexFloat::from_str("-1.6180340+0.5i").unwrap();
    let w = ComplexFloat::from_str("0.70710678+0.25i").unwrap();
    x.mul_add_mul_round_val_ref_ref_ref(&y, &z, &w, Exact, Floor);
}

#[test]
#[should_panic]
fn mul_add_mul_round_ref_ref_ref_ref_fail_1() {
    let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    let y = ComplexFloat::from_str("1.4142136+3.1415927i").unwrap();
    let z = ComplexFloat::from_str("-1.6180340+0.5i").unwrap();
    let w = ComplexFloat::from_str("0.70710678+0.25i").unwrap();
    x.mul_add_mul_round_ref_ref_ref_ref(&y, &z, &w, Exact, Floor);
}

#[test]
#[should_panic]
fn mul_add_mul_round_assign_fail_1() {
    let mut x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    let y = ComplexFloat::from_str("1.4142136+3.1415927i").unwrap();
    let z = ComplexFloat::from_str("-1.6180340+0.5i").unwrap();
    let w = ComplexFloat::from_str("0.70710678+0.25i").unwrap();
    x.mul_add_mul_round_assign(y, z, w, Exact, Floor);
}

#[test]
#[should_panic]
fn mul_add_mul_round_assign_val_val_ref_fail_1() {
    let mut x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    let y = ComplexFloat::from_str("1.4142136+3.1415927i").unwrap();
    let z = ComplexFloat::from_str("-1.6180340+0.5i").unwrap();
    let w = ComplexFloat::from_str("0.70710678+0.25i").unwrap();
    x.mul_add_mul_round_assign_val_val_ref(y, z, &w, Exact, Floor);
}

#[test]
#[should_panic]
fn mul_add_mul_round_assign_val_ref_val_fail_1() {
    let mut x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    let y = ComplexFloat::from_str("1.4142136+3.1415927i").unwrap();
    let z = ComplexFloat::from_str("-1.6180340+0.5i").unwrap();
    let w = ComplexFloat::from_str("0.70710678+0.25i").unwrap();
    x.mul_add_mul_round_assign_val_ref_val(y, &z, w, Exact, Floor);
}

#[test]
#[should_panic]
fn mul_add_mul_round_assign_val_ref_ref_fail_1() {
    let mut x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    let y = ComplexFloat::from_str("1.4142136+3.1415927i").unwrap();
    let z = ComplexFloat::from_str("-1.6180340+0.5i").unwrap();
    let w = ComplexFloat::from_str("0.70710678+0.25i").unwrap();
    x.mul_add_mul_round_assign_val_ref_ref(y, &z, &w, Exact, Floor);
}

#[test]
#[should_panic]
fn mul_add_mul_round_assign_ref_val_val_fail_1() {
    let mut x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    let y = ComplexFloat::from_str("1.4142136+3.1415927i").unwrap();
    let z = ComplexFloat::from_str("-1.6180340+0.5i").unwrap();
    let w = ComplexFloat::from_str("0.70710678+0.25i").unwrap();
    x.mul_add_mul_round_assign_ref_val_val(&y, z, w, Exact, Floor);
}

#[test]
#[should_panic]
fn mul_add_mul_round_assign_ref_val_ref_fail_1() {
    let mut x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    let y = ComplexFloat::from_str("1.4142136+3.1415927i").unwrap();
    let z = ComplexFloat::from_str("-1.6180340+0.5i").unwrap();
    let w = ComplexFloat::from_str("0.70710678+0.25i").unwrap();
    x.mul_add_mul_round_assign_ref_val_ref(&y, z, &w, Exact, Floor);
}

#[test]
#[should_panic]
fn mul_add_mul_round_assign_ref_ref_val_fail_1() {
    let mut x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    let y = ComplexFloat::from_str("1.4142136+3.1415927i").unwrap();
    let z = ComplexFloat::from_str("-1.6180340+0.5i").unwrap();
    let w = ComplexFloat::from_str("0.70710678+0.25i").unwrap();
    x.mul_add_mul_round_assign_ref_ref_val(&y, &z, w, Exact, Floor);
}

#[test]
#[should_panic]
fn mul_add_mul_round_assign_ref_ref_ref_fail_1() {
    let mut x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    let y = ComplexFloat::from_str("1.4142136+3.1415927i").unwrap();
    let z = ComplexFloat::from_str("-1.6180340+0.5i").unwrap();
    let w = ComplexFloat::from_str("0.70710678+0.25i").unwrap();
    x.mul_add_mul_round_assign_ref_ref_ref(&y, &z, &w, Exact, Floor);
}

#[test]
#[should_panic]
fn mul_add_mul_round_fail_2() {
    let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    let y = ComplexFloat::from_str("1.4142136+3.1415927i").unwrap();
    let z = ComplexFloat::from_str("-1.6180340+0.5i").unwrap();
    let w = ComplexFloat::from_str("0.70710678+0.25i").unwrap();
    x.mul_add_mul_round(y, z, w, Floor, Exact);
}

#[test]
#[should_panic]
fn mul_add_mul_round_ref_ref_ref_ref_fail_2() {
    let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    let y = ComplexFloat::from_str("1.4142136+3.1415927i").unwrap();
    let z = ComplexFloat::from_str("-1.6180340+0.5i").unwrap();
    let w = ComplexFloat::from_str("0.70710678+0.25i").unwrap();
    x.mul_add_mul_round_ref_ref_ref_ref(&y, &z, &w, Floor, Exact);
}

#[test]
#[should_panic]
fn mul_add_mul_round_assign_fail_2() {
    let mut x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    let y = ComplexFloat::from_str("1.4142136+3.1415927i").unwrap();
    let z = ComplexFloat::from_str("-1.6180340+0.5i").unwrap();
    let w = ComplexFloat::from_str("0.70710678+0.25i").unwrap();
    x.mul_add_mul_round_assign(y, z, w, Floor, Exact);
}

#[test]
#[should_panic]
fn mul_add_mul_round_assign_ref_ref_ref_fail_2() {
    let mut x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    let y = ComplexFloat::from_str("1.4142136+3.1415927i").unwrap();
    let z = ComplexFloat::from_str("-1.6180340+0.5i").unwrap();
    let w = ComplexFloat::from_str("0.70710678+0.25i").unwrap();
    x.mul_add_mul_round_assign_ref_ref_ref(&y, &z, &w, Floor, Exact);
}

// The exact result, if all the parts are finite.
fn exact_mul_add_mul(
    x: &ComplexFloat,
    y: &ComplexFloat,
    z: &ComplexFloat,
    w: &ComplexFloat,
) -> Option<GaussianRational> {
    Some(GaussianRational::try_from(x).ok()?.mul_add_mul(
        GaussianRational::try_from(y).ok()?,
        GaussianRational::try_from(z).ok()?,
        GaussianRational::try_from(w).ok()?,
    ))
}

#[allow(clippy::needless_pass_by_value)]
fn mul_add_mul_prec_round_helper(
    (x, y, z, w, prec_re, prec_im, rm_re, rm_im): (
        ComplexFloat,
        ComplexFloat,
        ComplexFloat,
        ComplexFloat,
        u64,
        u64,
        RoundingMode,
        RoundingMode,
    ),
) {
    let (r, o_re, o_im) =
        x.mul_add_mul_prec_round_ref_ref_ref_ref(&y, &z, &w, prec_re, prec_im, rm_re, rm_im);
    assert!(r.is_valid());
    let (z_alt, o_re_alt, o_im_alt) = x.clone().mul_add_mul_prec_round(
        y.clone(),
        z.clone(),
        w.clone(),
        prec_re,
        prec_im,
        rm_re,
        rm_im,
    );
    assert_eq!(
        ComparableComplexFloatRef(&z_alt),
        ComparableComplexFloatRef(&r)
    );
    assert_eq!(o_re_alt, o_re);
    assert_eq!(o_im_alt, o_im);
    let (z_alt, o_re_alt, o_im_alt) = x.clone().mul_add_mul_prec_round_val_val_val_ref(
        y.clone(),
        z.clone(),
        &w,
        prec_re,
        prec_im,
        rm_re,
        rm_im,
    );
    assert_eq!(
        ComparableComplexFloatRef(&z_alt),
        ComparableComplexFloatRef(&r)
    );
    assert_eq!(o_re_alt, o_re);
    assert_eq!(o_im_alt, o_im);
    let (z_alt, o_re_alt, o_im_alt) = x.clone().mul_add_mul_prec_round_val_val_ref_val(
        y.clone(),
        &z,
        w.clone(),
        prec_re,
        prec_im,
        rm_re,
        rm_im,
    );
    assert_eq!(
        ComparableComplexFloatRef(&z_alt),
        ComparableComplexFloatRef(&r)
    );
    assert_eq!(o_re_alt, o_re);
    assert_eq!(o_im_alt, o_im);
    let (z_alt, o_re_alt, o_im_alt) = x.clone().mul_add_mul_prec_round_val_val_ref_ref(
        y.clone(),
        &z,
        &w,
        prec_re,
        prec_im,
        rm_re,
        rm_im,
    );
    assert_eq!(
        ComparableComplexFloatRef(&z_alt),
        ComparableComplexFloatRef(&r)
    );
    assert_eq!(o_re_alt, o_re);
    assert_eq!(o_im_alt, o_im);
    let (z_alt, o_re_alt, o_im_alt) = x.clone().mul_add_mul_prec_round_val_ref_val_val(
        &y,
        z.clone(),
        w.clone(),
        prec_re,
        prec_im,
        rm_re,
        rm_im,
    );
    assert_eq!(
        ComparableComplexFloatRef(&z_alt),
        ComparableComplexFloatRef(&r)
    );
    assert_eq!(o_re_alt, o_re);
    assert_eq!(o_im_alt, o_im);
    let (z_alt, o_re_alt, o_im_alt) = x.clone().mul_add_mul_prec_round_val_ref_val_ref(
        &y,
        z.clone(),
        &w,
        prec_re,
        prec_im,
        rm_re,
        rm_im,
    );
    assert_eq!(
        ComparableComplexFloatRef(&z_alt),
        ComparableComplexFloatRef(&r)
    );
    assert_eq!(o_re_alt, o_re);
    assert_eq!(o_im_alt, o_im);
    let (z_alt, o_re_alt, o_im_alt) = x.clone().mul_add_mul_prec_round_val_ref_ref_val(
        &y,
        &z,
        w.clone(),
        prec_re,
        prec_im,
        rm_re,
        rm_im,
    );
    assert_eq!(
        ComparableComplexFloatRef(&z_alt),
        ComparableComplexFloatRef(&r)
    );
    assert_eq!(o_re_alt, o_re);
    assert_eq!(o_im_alt, o_im);
    let (z_alt, o_re_alt, o_im_alt) = x
        .clone()
        .mul_add_mul_prec_round_val_ref_ref_ref(&y, &z, &w, prec_re, prec_im, rm_re, rm_im);
    assert_eq!(
        ComparableComplexFloatRef(&z_alt),
        ComparableComplexFloatRef(&r)
    );
    assert_eq!(o_re_alt, o_re);
    assert_eq!(o_im_alt, o_im);
    let mut r_alt = x.clone();
    let (o_re_alt, o_im_alt) = r_alt.mul_add_mul_prec_round_assign(
        y.clone(),
        z.clone(),
        w.clone(),
        prec_re,
        prec_im,
        rm_re,
        rm_im,
    );
    assert_eq!(
        ComparableComplexFloatRef(&r_alt),
        ComparableComplexFloatRef(&r)
    );
    assert_eq!(o_re_alt, o_re);
    assert_eq!(o_im_alt, o_im);
    let mut r_alt = x.clone();
    let (o_re_alt, o_im_alt) = r_alt.mul_add_mul_prec_round_assign_val_val_ref(
        y.clone(),
        z.clone(),
        &w,
        prec_re,
        prec_im,
        rm_re,
        rm_im,
    );
    assert_eq!(
        ComparableComplexFloatRef(&r_alt),
        ComparableComplexFloatRef(&r)
    );
    assert_eq!(o_re_alt, o_re);
    assert_eq!(o_im_alt, o_im);
    let mut r_alt = x.clone();
    let (o_re_alt, o_im_alt) = r_alt.mul_add_mul_prec_round_assign_val_ref_val(
        y.clone(),
        &z,
        w.clone(),
        prec_re,
        prec_im,
        rm_re,
        rm_im,
    );
    assert_eq!(
        ComparableComplexFloatRef(&r_alt),
        ComparableComplexFloatRef(&r)
    );
    assert_eq!(o_re_alt, o_re);
    assert_eq!(o_im_alt, o_im);
    let mut r_alt = x.clone();
    let (o_re_alt, o_im_alt) = r_alt.mul_add_mul_prec_round_assign_val_ref_ref(
        y.clone(),
        &z,
        &w,
        prec_re,
        prec_im,
        rm_re,
        rm_im,
    );
    assert_eq!(
        ComparableComplexFloatRef(&r_alt),
        ComparableComplexFloatRef(&r)
    );
    assert_eq!(o_re_alt, o_re);
    assert_eq!(o_im_alt, o_im);
    let mut r_alt = x.clone();
    let (o_re_alt, o_im_alt) = r_alt.mul_add_mul_prec_round_assign_ref_val_val(
        &y,
        z.clone(),
        w.clone(),
        prec_re,
        prec_im,
        rm_re,
        rm_im,
    );
    assert_eq!(
        ComparableComplexFloatRef(&r_alt),
        ComparableComplexFloatRef(&r)
    );
    assert_eq!(o_re_alt, o_re);
    assert_eq!(o_im_alt, o_im);
    let mut r_alt = x.clone();
    let (o_re_alt, o_im_alt) = r_alt.mul_add_mul_prec_round_assign_ref_val_ref(
        &y,
        z.clone(),
        &w,
        prec_re,
        prec_im,
        rm_re,
        rm_im,
    );
    assert_eq!(
        ComparableComplexFloatRef(&r_alt),
        ComparableComplexFloatRef(&r)
    );
    assert_eq!(o_re_alt, o_re);
    assert_eq!(o_im_alt, o_im);
    let mut r_alt = x.clone();
    let (o_re_alt, o_im_alt) = r_alt.mul_add_mul_prec_round_assign_ref_ref_val(
        &y,
        &z,
        w.clone(),
        prec_re,
        prec_im,
        rm_re,
        rm_im,
    );
    assert_eq!(
        ComparableComplexFloatRef(&r_alt),
        ComparableComplexFloatRef(&r)
    );
    assert_eq!(o_re_alt, o_re);
    assert_eq!(o_im_alt, o_im);
    let mut r_alt = x.clone();
    let (o_re_alt, o_im_alt) =
        r_alt.mul_add_mul_prec_round_assign_ref_ref_ref(&y, &z, &w, prec_re, prec_im, rm_re, rm_im);
    assert_eq!(
        ComparableComplexFloatRef(&r_alt),
        ComparableComplexFloatRef(&r)
    );
    assert_eq!(o_re_alt, o_re);
    assert_eq!(o_im_alt, o_im);
    // - rounding the exact result gives the same value, except for the signs of zeros
    if let Some(exact) = exact_mul_add_mul(&x, &y, &z, &w) {
        let (z_alt, o_re_alt, o_im_alt) =
            ComplexFloat::from_gaussian_rational_prec_round(exact, prec_re, prec_im, rm_re, rm_im);
        assert_eq!(z_alt, r);
        assert_eq!(o_re_alt, o_re);
        assert_eq!(o_im_alt, o_im);
    }
    // - agrees with `ComplexBigExponentFloat`, except for the signs of zeros
    let (z_alt, o_re_alt, o_im_alt) = ComplexBigExponentFloat::from(&x).mul_add_mul_prec_round(
        ComplexBigExponentFloat::from(&y),
        ComplexBigExponentFloat::from(&z),
        ComplexBigExponentFloat::from(&w),
        prec_re,
        prec_im,
        rm_re,
        rm_im,
    );
    assert_eq!(
        ComparableComplexBigExponentFloatRef(&z_alt),
        ComparableComplexBigExponentFloatRef(&ComplexBigExponentFloat::from(&r))
    );
    assert_eq!(o_re_alt, o_re);
    assert_eq!(o_im_alt, o_im);
    // - multiplication is commutative
    let (z_alt, o_re_alt, o_im_alt) =
        y.mul_add_mul_prec_round_ref_ref_ref_ref(&x, &w, &z, prec_re, prec_im, rm_re, rm_im);
    assert_eq!(
        ComparableComplexFloatRef(&z_alt),
        ComparableComplexFloatRef(&r)
    );
    assert_eq!(o_re_alt, o_re);
    assert_eq!(o_im_alt, o_im);
    // - addition is commutative
    let (z_alt, o_re_alt, o_im_alt) =
        z.mul_add_mul_prec_round_ref_ref_ref_ref(&w, &x, &y, prec_re, prec_im, rm_re, rm_im);
    assert_eq!(
        ComparableComplexFloatRef(&z_alt),
        ComparableComplexFloatRef(&r)
    );
    assert_eq!(o_re_alt, o_re);
    assert_eq!(o_im_alt, o_im);
    // - the same as a dot product
    let (z_alt, o_re_alt, o_im_alt) = ComplexFloat::dot_prec_round(
        &[x.clone(), z.clone()],
        &[y.clone(), w.clone()],
        prec_re,
        prec_im,
        rm_re,
        rm_im,
    );
    assert_eq!(
        ComparableComplexFloatRef(&z_alt),
        ComparableComplexFloatRef(&r)
    );
    assert_eq!(o_re_alt, o_re);
    assert_eq!(o_im_alt, o_im);
}

#[test]
fn mul_add_mul_prec_round_properties() {
    complex_float_quadruple_part_precs_and_rms_gen_var_1()
        .test_properties(mul_add_mul_prec_round_helper);
}

#[allow(clippy::needless_pass_by_value)]
fn mul_add_mul_prec_helper(
    (x, y, z, w, prec_re, prec_im): (
        ComplexFloat,
        ComplexFloat,
        ComplexFloat,
        ComplexFloat,
        u64,
        u64,
    ),
) {
    let (r, o_re, o_im) = x.mul_add_mul_prec_ref_ref_ref_ref(&y, &z, &w, prec_re, prec_im);
    assert!(r.is_valid());
    let (z_alt, o_re_alt, o_im_alt) =
        x.clone()
            .mul_add_mul_prec(y.clone(), z.clone(), w.clone(), prec_re, prec_im);
    assert_eq!(
        ComparableComplexFloatRef(&z_alt),
        ComparableComplexFloatRef(&r)
    );
    assert_eq!(o_re_alt, o_re);
    assert_eq!(o_im_alt, o_im);
    let (z_alt, o_re_alt, o_im_alt) =
        x.clone()
            .mul_add_mul_prec_val_val_val_ref(y.clone(), z.clone(), &w, prec_re, prec_im);
    assert_eq!(
        ComparableComplexFloatRef(&z_alt),
        ComparableComplexFloatRef(&r)
    );
    assert_eq!(o_re_alt, o_re);
    assert_eq!(o_im_alt, o_im);
    let (z_alt, o_re_alt, o_im_alt) =
        x.clone()
            .mul_add_mul_prec_val_val_ref_val(y.clone(), &z, w.clone(), prec_re, prec_im);
    assert_eq!(
        ComparableComplexFloatRef(&z_alt),
        ComparableComplexFloatRef(&r)
    );
    assert_eq!(o_re_alt, o_re);
    assert_eq!(o_im_alt, o_im);
    let (z_alt, o_re_alt, o_im_alt) =
        x.clone()
            .mul_add_mul_prec_val_val_ref_ref(y.clone(), &z, &w, prec_re, prec_im);
    assert_eq!(
        ComparableComplexFloatRef(&z_alt),
        ComparableComplexFloatRef(&r)
    );
    assert_eq!(o_re_alt, o_re);
    assert_eq!(o_im_alt, o_im);
    let (z_alt, o_re_alt, o_im_alt) =
        x.clone()
            .mul_add_mul_prec_val_ref_val_val(&y, z.clone(), w.clone(), prec_re, prec_im);
    assert_eq!(
        ComparableComplexFloatRef(&z_alt),
        ComparableComplexFloatRef(&r)
    );
    assert_eq!(o_re_alt, o_re);
    assert_eq!(o_im_alt, o_im);
    let (z_alt, o_re_alt, o_im_alt) =
        x.clone()
            .mul_add_mul_prec_val_ref_val_ref(&y, z.clone(), &w, prec_re, prec_im);
    assert_eq!(
        ComparableComplexFloatRef(&z_alt),
        ComparableComplexFloatRef(&r)
    );
    assert_eq!(o_re_alt, o_re);
    assert_eq!(o_im_alt, o_im);
    let (z_alt, o_re_alt, o_im_alt) =
        x.clone()
            .mul_add_mul_prec_val_ref_ref_val(&y, &z, w.clone(), prec_re, prec_im);
    assert_eq!(
        ComparableComplexFloatRef(&z_alt),
        ComparableComplexFloatRef(&r)
    );
    assert_eq!(o_re_alt, o_re);
    assert_eq!(o_im_alt, o_im);
    let (z_alt, o_re_alt, o_im_alt) = x
        .clone()
        .mul_add_mul_prec_val_ref_ref_ref(&y, &z, &w, prec_re, prec_im);
    assert_eq!(
        ComparableComplexFloatRef(&z_alt),
        ComparableComplexFloatRef(&r)
    );
    assert_eq!(o_re_alt, o_re);
    assert_eq!(o_im_alt, o_im);
    let mut r_alt = x.clone();
    let (o_re_alt, o_im_alt) =
        r_alt.mul_add_mul_prec_assign(y.clone(), z.clone(), w.clone(), prec_re, prec_im);
    assert_eq!(
        ComparableComplexFloatRef(&r_alt),
        ComparableComplexFloatRef(&r)
    );
    assert_eq!(o_re_alt, o_re);
    assert_eq!(o_im_alt, o_im);
    let mut r_alt = x.clone();
    let (o_re_alt, o_im_alt) =
        r_alt.mul_add_mul_prec_assign_val_val_ref(y.clone(), z.clone(), &w, prec_re, prec_im);
    assert_eq!(
        ComparableComplexFloatRef(&r_alt),
        ComparableComplexFloatRef(&r)
    );
    assert_eq!(o_re_alt, o_re);
    assert_eq!(o_im_alt, o_im);
    let mut r_alt = x.clone();
    let (o_re_alt, o_im_alt) =
        r_alt.mul_add_mul_prec_assign_val_ref_val(y.clone(), &z, w.clone(), prec_re, prec_im);
    assert_eq!(
        ComparableComplexFloatRef(&r_alt),
        ComparableComplexFloatRef(&r)
    );
    assert_eq!(o_re_alt, o_re);
    assert_eq!(o_im_alt, o_im);
    let mut r_alt = x.clone();
    let (o_re_alt, o_im_alt) =
        r_alt.mul_add_mul_prec_assign_val_ref_ref(y.clone(), &z, &w, prec_re, prec_im);
    assert_eq!(
        ComparableComplexFloatRef(&r_alt),
        ComparableComplexFloatRef(&r)
    );
    assert_eq!(o_re_alt, o_re);
    assert_eq!(o_im_alt, o_im);
    let mut r_alt = x.clone();
    let (o_re_alt, o_im_alt) =
        r_alt.mul_add_mul_prec_assign_ref_val_val(&y, z.clone(), w.clone(), prec_re, prec_im);
    assert_eq!(
        ComparableComplexFloatRef(&r_alt),
        ComparableComplexFloatRef(&r)
    );
    assert_eq!(o_re_alt, o_re);
    assert_eq!(o_im_alt, o_im);
    let mut r_alt = x.clone();
    let (o_re_alt, o_im_alt) =
        r_alt.mul_add_mul_prec_assign_ref_val_ref(&y, z.clone(), &w, prec_re, prec_im);
    assert_eq!(
        ComparableComplexFloatRef(&r_alt),
        ComparableComplexFloatRef(&r)
    );
    assert_eq!(o_re_alt, o_re);
    assert_eq!(o_im_alt, o_im);
    let mut r_alt = x.clone();
    let (o_re_alt, o_im_alt) =
        r_alt.mul_add_mul_prec_assign_ref_ref_val(&y, &z, w.clone(), prec_re, prec_im);
    assert_eq!(
        ComparableComplexFloatRef(&r_alt),
        ComparableComplexFloatRef(&r)
    );
    assert_eq!(o_re_alt, o_re);
    assert_eq!(o_im_alt, o_im);
    let mut r_alt = x.clone();
    let (o_re_alt, o_im_alt) =
        r_alt.mul_add_mul_prec_assign_ref_ref_ref(&y, &z, &w, prec_re, prec_im);
    assert_eq!(
        ComparableComplexFloatRef(&r_alt),
        ComparableComplexFloatRef(&r)
    );
    assert_eq!(o_re_alt, o_re);
    assert_eq!(o_im_alt, o_im);
    let (z_alt, o_re_alt, o_im_alt) =
        x.mul_add_mul_prec_round_ref_ref_ref_ref(&y, &z, &w, prec_re, prec_im, Nearest, Nearest);
    assert_eq!(
        ComparableComplexFloatRef(&z_alt),
        ComparableComplexFloatRef(&r)
    );
    assert_eq!(o_re_alt, o_re);
    assert_eq!(o_im_alt, o_im);
    // - rounding the exact result gives the same value, except for the signs of zeros
    if let Some(exact) = exact_mul_add_mul(&x, &y, &z, &w) {
        let (z_alt, o_re_alt, o_im_alt) = ComplexFloat::from_gaussian_rational_prec_round(
            exact, prec_re, prec_im, Nearest, Nearest,
        );
        assert_eq!(z_alt, r);
        assert_eq!(o_re_alt, o_re);
        assert_eq!(o_im_alt, o_im);
    }
    // - agrees with `ComplexBigExponentFloat`, except for the signs of zeros
    let (z_alt, o_re_alt, o_im_alt) = ComplexBigExponentFloat::from(&x).mul_add_mul_prec_round(
        ComplexBigExponentFloat::from(&y),
        ComplexBigExponentFloat::from(&z),
        ComplexBigExponentFloat::from(&w),
        prec_re,
        prec_im,
        Nearest,
        Nearest,
    );
    assert_eq!(
        ComparableComplexBigExponentFloatRef(&z_alt),
        ComparableComplexBigExponentFloatRef(&ComplexBigExponentFloat::from(&r))
    );
    assert_eq!(o_re_alt, o_re);
    assert_eq!(o_im_alt, o_im);
    // - multiplication is commutative
    let (z_alt, o_re_alt, o_im_alt) =
        y.mul_add_mul_prec_ref_ref_ref_ref(&x, &w, &z, prec_re, prec_im);
    assert_eq!(
        ComparableComplexFloatRef(&z_alt),
        ComparableComplexFloatRef(&r)
    );
    assert_eq!(o_re_alt, o_re);
    assert_eq!(o_im_alt, o_im);
    // - addition is commutative
    let (z_alt, o_re_alt, o_im_alt) =
        z.mul_add_mul_prec_ref_ref_ref_ref(&w, &x, &y, prec_re, prec_im);
    assert_eq!(
        ComparableComplexFloatRef(&z_alt),
        ComparableComplexFloatRef(&r)
    );
    assert_eq!(o_re_alt, o_re);
    assert_eq!(o_im_alt, o_im);
    // - the same as a dot product
    let (z_alt, o_re_alt, o_im_alt) = ComplexFloat::dot_prec(
        &[x.clone(), z.clone()],
        &[y.clone(), w.clone()],
        prec_re,
        prec_im,
    );
    assert_eq!(
        ComparableComplexFloatRef(&z_alt),
        ComparableComplexFloatRef(&r)
    );
    assert_eq!(o_re_alt, o_re);
    assert_eq!(o_im_alt, o_im);
}

#[test]
fn mul_add_mul_prec_properties() {
    complex_float_quadruple_part_precs_gen().test_properties(mul_add_mul_prec_helper);
}

#[allow(clippy::needless_pass_by_value)]
fn mul_add_mul_round_helper(
    (x, y, z, w, rm_re, rm_im): (
        ComplexFloat,
        ComplexFloat,
        ComplexFloat,
        ComplexFloat,
        RoundingMode,
        RoundingMode,
    ),
) {
    let (r, o_re, o_im) = x.mul_add_mul_round_ref_ref_ref_ref(&y, &z, &w, rm_re, rm_im);
    assert!(r.is_valid());
    let (z_alt, o_re_alt, o_im_alt) =
        x.clone()
            .mul_add_mul_round(y.clone(), z.clone(), w.clone(), rm_re, rm_im);
    assert_eq!(
        ComparableComplexFloatRef(&z_alt),
        ComparableComplexFloatRef(&r)
    );
    assert_eq!(o_re_alt, o_re);
    assert_eq!(o_im_alt, o_im);
    let (z_alt, o_re_alt, o_im_alt) =
        x.clone()
            .mul_add_mul_round_val_val_val_ref(y.clone(), z.clone(), &w, rm_re, rm_im);
    assert_eq!(
        ComparableComplexFloatRef(&z_alt),
        ComparableComplexFloatRef(&r)
    );
    assert_eq!(o_re_alt, o_re);
    assert_eq!(o_im_alt, o_im);
    let (z_alt, o_re_alt, o_im_alt) =
        x.clone()
            .mul_add_mul_round_val_val_ref_val(y.clone(), &z, w.clone(), rm_re, rm_im);
    assert_eq!(
        ComparableComplexFloatRef(&z_alt),
        ComparableComplexFloatRef(&r)
    );
    assert_eq!(o_re_alt, o_re);
    assert_eq!(o_im_alt, o_im);
    let (z_alt, o_re_alt, o_im_alt) =
        x.clone()
            .mul_add_mul_round_val_val_ref_ref(y.clone(), &z, &w, rm_re, rm_im);
    assert_eq!(
        ComparableComplexFloatRef(&z_alt),
        ComparableComplexFloatRef(&r)
    );
    assert_eq!(o_re_alt, o_re);
    assert_eq!(o_im_alt, o_im);
    let (z_alt, o_re_alt, o_im_alt) =
        x.clone()
            .mul_add_mul_round_val_ref_val_val(&y, z.clone(), w.clone(), rm_re, rm_im);
    assert_eq!(
        ComparableComplexFloatRef(&z_alt),
        ComparableComplexFloatRef(&r)
    );
    assert_eq!(o_re_alt, o_re);
    assert_eq!(o_im_alt, o_im);
    let (z_alt, o_re_alt, o_im_alt) =
        x.clone()
            .mul_add_mul_round_val_ref_val_ref(&y, z.clone(), &w, rm_re, rm_im);
    assert_eq!(
        ComparableComplexFloatRef(&z_alt),
        ComparableComplexFloatRef(&r)
    );
    assert_eq!(o_re_alt, o_re);
    assert_eq!(o_im_alt, o_im);
    let (z_alt, o_re_alt, o_im_alt) =
        x.clone()
            .mul_add_mul_round_val_ref_ref_val(&y, &z, w.clone(), rm_re, rm_im);
    assert_eq!(
        ComparableComplexFloatRef(&z_alt),
        ComparableComplexFloatRef(&r)
    );
    assert_eq!(o_re_alt, o_re);
    assert_eq!(o_im_alt, o_im);
    let (z_alt, o_re_alt, o_im_alt) = x
        .clone()
        .mul_add_mul_round_val_ref_ref_ref(&y, &z, &w, rm_re, rm_im);
    assert_eq!(
        ComparableComplexFloatRef(&z_alt),
        ComparableComplexFloatRef(&r)
    );
    assert_eq!(o_re_alt, o_re);
    assert_eq!(o_im_alt, o_im);
    let mut r_alt = x.clone();
    let (o_re_alt, o_im_alt) =
        r_alt.mul_add_mul_round_assign(y.clone(), z.clone(), w.clone(), rm_re, rm_im);
    assert_eq!(
        ComparableComplexFloatRef(&r_alt),
        ComparableComplexFloatRef(&r)
    );
    assert_eq!(o_re_alt, o_re);
    assert_eq!(o_im_alt, o_im);
    let mut r_alt = x.clone();
    let (o_re_alt, o_im_alt) =
        r_alt.mul_add_mul_round_assign_val_val_ref(y.clone(), z.clone(), &w, rm_re, rm_im);
    assert_eq!(
        ComparableComplexFloatRef(&r_alt),
        ComparableComplexFloatRef(&r)
    );
    assert_eq!(o_re_alt, o_re);
    assert_eq!(o_im_alt, o_im);
    let mut r_alt = x.clone();
    let (o_re_alt, o_im_alt) =
        r_alt.mul_add_mul_round_assign_val_ref_val(y.clone(), &z, w.clone(), rm_re, rm_im);
    assert_eq!(
        ComparableComplexFloatRef(&r_alt),
        ComparableComplexFloatRef(&r)
    );
    assert_eq!(o_re_alt, o_re);
    assert_eq!(o_im_alt, o_im);
    let mut r_alt = x.clone();
    let (o_re_alt, o_im_alt) =
        r_alt.mul_add_mul_round_assign_val_ref_ref(y.clone(), &z, &w, rm_re, rm_im);
    assert_eq!(
        ComparableComplexFloatRef(&r_alt),
        ComparableComplexFloatRef(&r)
    );
    assert_eq!(o_re_alt, o_re);
    assert_eq!(o_im_alt, o_im);
    let mut r_alt = x.clone();
    let (o_re_alt, o_im_alt) =
        r_alt.mul_add_mul_round_assign_ref_val_val(&y, z.clone(), w.clone(), rm_re, rm_im);
    assert_eq!(
        ComparableComplexFloatRef(&r_alt),
        ComparableComplexFloatRef(&r)
    );
    assert_eq!(o_re_alt, o_re);
    assert_eq!(o_im_alt, o_im);
    let mut r_alt = x.clone();
    let (o_re_alt, o_im_alt) =
        r_alt.mul_add_mul_round_assign_ref_val_ref(&y, z.clone(), &w, rm_re, rm_im);
    assert_eq!(
        ComparableComplexFloatRef(&r_alt),
        ComparableComplexFloatRef(&r)
    );
    assert_eq!(o_re_alt, o_re);
    assert_eq!(o_im_alt, o_im);
    let mut r_alt = x.clone();
    let (o_re_alt, o_im_alt) =
        r_alt.mul_add_mul_round_assign_ref_ref_val(&y, &z, w.clone(), rm_re, rm_im);
    assert_eq!(
        ComparableComplexFloatRef(&r_alt),
        ComparableComplexFloatRef(&r)
    );
    assert_eq!(o_re_alt, o_re);
    assert_eq!(o_im_alt, o_im);
    let mut r_alt = x.clone();
    let (o_re_alt, o_im_alt) = r_alt.mul_add_mul_round_assign_ref_ref_ref(&y, &z, &w, rm_re, rm_im);
    assert_eq!(
        ComparableComplexFloatRef(&r_alt),
        ComparableComplexFloatRef(&r)
    );
    assert_eq!(o_re_alt, o_re);
    assert_eq!(o_im_alt, o_im);
    let prec = [&x, &y, &z, &w]
        .into_iter()
        .map(|t| max(t.real.significant_bits(), t.imaginary.significant_bits()))
        .max()
        .unwrap_or(1);
    let (z_alt, o_re_alt, o_im_alt) =
        x.mul_add_mul_prec_round_ref_ref_ref_ref(&y, &z, &w, prec, prec, rm_re, rm_im);
    assert_eq!(
        ComparableComplexFloatRef(&z_alt),
        ComparableComplexFloatRef(&r)
    );
    assert_eq!(o_re_alt, o_re);
    assert_eq!(o_im_alt, o_im);
    // - rounding the exact result gives the same value, except for the signs of zeros
    if let Some(exact) = exact_mul_add_mul(&x, &y, &z, &w) {
        let (z_alt, o_re_alt, o_im_alt) =
            ComplexFloat::from_gaussian_rational_prec_round(exact, prec, prec, rm_re, rm_im);
        assert_eq!(z_alt, r);
        assert_eq!(o_re_alt, o_re);
        assert_eq!(o_im_alt, o_im);
    }
    // - agrees with `ComplexBigExponentFloat`, except for the signs of zeros
    let (z_alt, o_re_alt, o_im_alt) = ComplexBigExponentFloat::from(&x).mul_add_mul_prec_round(
        ComplexBigExponentFloat::from(&y),
        ComplexBigExponentFloat::from(&z),
        ComplexBigExponentFloat::from(&w),
        prec,
        prec,
        rm_re,
        rm_im,
    );
    assert_eq!(
        ComparableComplexBigExponentFloatRef(&z_alt),
        ComparableComplexBigExponentFloatRef(&ComplexBigExponentFloat::from(&r))
    );
    assert_eq!(o_re_alt, o_re);
    assert_eq!(o_im_alt, o_im);
    // - multiplication is commutative
    let (z_alt, o_re_alt, o_im_alt) = y.mul_add_mul_round_ref_ref_ref_ref(&x, &w, &z, rm_re, rm_im);
    assert_eq!(
        ComparableComplexFloatRef(&z_alt),
        ComparableComplexFloatRef(&r)
    );
    assert_eq!(o_re_alt, o_re);
    assert_eq!(o_im_alt, o_im);
    // - addition is commutative
    let (z_alt, o_re_alt, o_im_alt) = z.mul_add_mul_round_ref_ref_ref_ref(&w, &x, &y, rm_re, rm_im);
    assert_eq!(
        ComparableComplexFloatRef(&z_alt),
        ComparableComplexFloatRef(&r)
    );
    assert_eq!(o_re_alt, o_re);
    assert_eq!(o_im_alt, o_im);
    // - the same as a dot product
    let (z_alt, o_re_alt, o_im_alt) = ComplexFloat::dot_round(
        &[x.clone(), z.clone()],
        &[y.clone(), w.clone()],
        rm_re,
        rm_im,
    );
    assert_eq!(
        ComparableComplexFloatRef(&z_alt),
        ComparableComplexFloatRef(&r)
    );
    assert_eq!(o_re_alt, o_re);
    assert_eq!(o_im_alt, o_im);
}

#[test]
fn mul_add_mul_round_properties() {
    complex_float_quadruple_rms_gen_var_1().test_properties(mul_add_mul_round_helper);
}

#[test]
fn test_mul_add_mul() {
    let test = |x, y, z, w, out: &str| {
        let x = ComplexFloat::from_str(x).unwrap();
        let y = ComplexFloat::from_str(y).unwrap();
        let z = ComplexFloat::from_str(z).unwrap();
        let w = ComplexFloat::from_str(w).unwrap();
        for r in [
            x.clone().mul_add_mul(y.clone(), z.clone(), w.clone()),
            x.clone().mul_add_mul(y.clone(), z.clone(), &w),
            x.clone().mul_add_mul(y.clone(), &z, w.clone()),
            x.clone().mul_add_mul(y.clone(), &z, &w),
            x.clone().mul_add_mul(&y, z.clone(), w.clone()),
            x.clone().mul_add_mul(&y, z.clone(), &w),
            x.clone().mul_add_mul(&y, &z, w.clone()),
            x.clone().mul_add_mul(&y, &z, &w),
            (&x).mul_add_mul(&y, &z, &w),
        ] {
            assert!(r.is_valid());
            assert_eq!(ComparableComplexFloatRef(&r).to_string(), out);
        }
        let mut r = x.clone();
        r.mul_add_mul_assign(y.clone(), z.clone(), w.clone());
        assert!(r.is_valid());
        assert_eq!(ComparableComplexFloatRef(&r).to_string(), out);
        let mut r = x.clone();
        r.mul_add_mul_assign(y.clone(), z.clone(), &w);
        assert!(r.is_valid());
        assert_eq!(ComparableComplexFloatRef(&r).to_string(), out);
        let mut r = x.clone();
        r.mul_add_mul_assign(y.clone(), &z, w.clone());
        assert!(r.is_valid());
        assert_eq!(ComparableComplexFloatRef(&r).to_string(), out);
        let mut r = x.clone();
        r.mul_add_mul_assign(y.clone(), &z, &w);
        assert!(r.is_valid());
        assert_eq!(ComparableComplexFloatRef(&r).to_string(), out);
        let mut r = x.clone();
        r.mul_add_mul_assign(&y, z.clone(), w.clone());
        assert!(r.is_valid());
        assert_eq!(ComparableComplexFloatRef(&r).to_string(), out);
        let mut r = x.clone();
        r.mul_add_mul_assign(&y, z.clone(), &w);
        assert!(r.is_valid());
        assert_eq!(ComparableComplexFloatRef(&r).to_string(), out);
        let mut r = x.clone();
        r.mul_add_mul_assign(&y, &z, w.clone());
        assert!(r.is_valid());
        assert_eq!(ComparableComplexFloatRef(&r).to_string(), out);
        let mut r = x.clone();
        r.mul_add_mul_assign(&y, &z, &w);
        assert!(r.is_valid());
        assert_eq!(ComparableComplexFloatRef(&r).to_string(), out);
    };
    test(
        "0.33333333-2.7182818i",
        "1.4142136+3.1415927i",
        "-1.6180340+0.5i",
        "0.70710678+0.25i",
        "7.742016017#27-2.847988635#27i",
    );
    test("0.0", "0.0", "0.0", "0.0", "0.0");
    test("-0.0", "1.0", "-0.0", "1.0", "-0.0");
    test("0.0", "1.0", "-0.0", "1.0-0.0i", "0.0");
    test("1.0+2.0i", "3.0+4.0i", "-1.0-2.0i", "3.0+4.0i", "0.0");
    test(
        "1.0+2.0i",
        "3.0+4.0i",
        "1.0+2.0i",
        "3.0+4.0i",
        "-8.0#2+16.0#2i",
    );
    test("1.0+2.0i", "3.0+4.0i", "5.0", "1.0-2.0i", "0.0");
    test("Infinity", "1.0+1.0i", "1.0", "1.0", "Infinity+Infinity*i");
    test("Infinity", "1.0+1.0i", "-Infinity", "1.0+1.0i", "NaN+NaN*i");
    test(
        "Infinity",
        "1.0+1.0i",
        "Infinity",
        "1.0+1.0i",
        "Infinity+Infinity*i",
    );
    test("Infinity", "1.0", "1.0", "1.0", "Infinity+NaN*i");
    test("NaN", "1.0", "1.0", "1.0", "NaN+NaN*i");
    test("1.0", "1.0", "1.0+NaN*i", "1.0", "NaN+NaN*i");
    test("1.0e-30", "1.0", "1.0+1.0i", "1.0", "1.000#7+1.000#7i");
    test("1.0", "1.0", "1.0e-30", "1.0+1.0i", "1.000#7+9.984e-31#7i");
    test(
        "0.0",
        "0.33333333-2.7182818i",
        "1.4142136+3.1415927i",
        "-1.6180340+0.5i",
        "-3.859042048#27-4.376097023#27i",
    );
    test(
        "0.33333333-2.7182818i",
        "1.4142136+3.1415927i",
        "0.0",
        "-1.6180340+0.5i",
        "9.011138797#27-2.797033548#27i",
    );
    test(
        "0.33333333-2.7182818i",
        "1.0",
        "1.4142136+3.1415927i",
        "1.0i",
        "-2.808259368#27-1.304068208#27i",
    );
    test(
        "0.33333333-2.7182818i",
        "0.33333333-2.7182818i",
        "1.4142136+3.1415927i",
        "1.4142136+3.1415927i",
        "-15.14754951#27+7.073578417#27i",
    );
}

#[test]
fn mul_add_mul_properties() {
    complex_float_quadruple_gen().test_properties(|(x, y, z, w)| {
        let r = (&x).mul_add_mul(&y, &z, &w);
        assert!(r.is_valid());
        assert_eq!(
            ComparableComplexFloatRef(&x.clone().mul_add_mul(y.clone(), z.clone(), w.clone())),
            ComparableComplexFloatRef(&r)
        );
        assert_eq!(
            ComparableComplexFloatRef(&x.clone().mul_add_mul(y.clone(), z.clone(), &w)),
            ComparableComplexFloatRef(&r)
        );
        assert_eq!(
            ComparableComplexFloatRef(&x.clone().mul_add_mul(y.clone(), &z, w.clone())),
            ComparableComplexFloatRef(&r)
        );
        assert_eq!(
            ComparableComplexFloatRef(&x.clone().mul_add_mul(y.clone(), &z, &w)),
            ComparableComplexFloatRef(&r)
        );
        assert_eq!(
            ComparableComplexFloatRef(&x.clone().mul_add_mul(&y, z.clone(), w.clone())),
            ComparableComplexFloatRef(&r)
        );
        assert_eq!(
            ComparableComplexFloatRef(&x.clone().mul_add_mul(&y, z.clone(), &w)),
            ComparableComplexFloatRef(&r)
        );
        assert_eq!(
            ComparableComplexFloatRef(&x.clone().mul_add_mul(&y, &z, w.clone())),
            ComparableComplexFloatRef(&r)
        );
        assert_eq!(
            ComparableComplexFloatRef(&x.clone().mul_add_mul(&y, &z, &w)),
            ComparableComplexFloatRef(&r)
        );
        let mut r_alt = x.clone();
        r_alt.mul_add_mul_assign(y.clone(), z.clone(), w.clone());
        assert_eq!(
            ComparableComplexFloatRef(&r_alt),
            ComparableComplexFloatRef(&r)
        );
        let mut r_alt = x.clone();
        r_alt.mul_add_mul_assign(y.clone(), z.clone(), &w);
        assert_eq!(
            ComparableComplexFloatRef(&r_alt),
            ComparableComplexFloatRef(&r)
        );
        let mut r_alt = x.clone();
        r_alt.mul_add_mul_assign(y.clone(), &z, w.clone());
        assert_eq!(
            ComparableComplexFloatRef(&r_alt),
            ComparableComplexFloatRef(&r)
        );
        let mut r_alt = x.clone();
        r_alt.mul_add_mul_assign(y.clone(), &z, &w);
        assert_eq!(
            ComparableComplexFloatRef(&r_alt),
            ComparableComplexFloatRef(&r)
        );
        let mut r_alt = x.clone();
        r_alt.mul_add_mul_assign(&y, z.clone(), w.clone());
        assert_eq!(
            ComparableComplexFloatRef(&r_alt),
            ComparableComplexFloatRef(&r)
        );
        let mut r_alt = x.clone();
        r_alt.mul_add_mul_assign(&y, z.clone(), &w);
        assert_eq!(
            ComparableComplexFloatRef(&r_alt),
            ComparableComplexFloatRef(&r)
        );
        let mut r_alt = x.clone();
        r_alt.mul_add_mul_assign(&y, &z, w.clone());
        assert_eq!(
            ComparableComplexFloatRef(&r_alt),
            ComparableComplexFloatRef(&r)
        );
        let mut r_alt = x.clone();
        r_alt.mul_add_mul_assign(&y, &z, &w);
        assert_eq!(
            ComparableComplexFloatRef(&r_alt),
            ComparableComplexFloatRef(&r)
        );
        assert_eq!(
            ComparableComplexFloatRef(
                &x.mul_add_mul_round_ref_ref_ref_ref(&y, &z, &w, Nearest, Nearest)
                    .0
            ),
            ComparableComplexFloatRef(&r)
        );
    });
}

#[test]
fn mul_add_mul_extreme() {
    let test = |x, y, z, w, rm_re, rm_im, out: &str, o_re_out: Ordering, o_im_out: Ordering| {
        let x = ComplexFloat::from_string_base(16, x).unwrap();
        let y = ComplexFloat::from_string_base(16, y).unwrap();
        let z = ComplexFloat::from_string_base(16, z).unwrap();
        let w = ComplexFloat::from_string_base(16, w).unwrap();
        let (r, o_re, o_im) = x.mul_add_mul_prec_round(y, z, w, 10, 5, rm_re, rm_im);
        assert!(r.is_valid());
        assert_eq!(ComparableComplexFloatRef(&r).to_string_base(16), out);
        assert_eq!(o_re, o_re_out);
        assert_eq!(o_im, o_im_out);
    };
    test(
        "7.0E+268435455",
        "2.0",
        "-7.0E+268435455",
        "1.0",
        Floor,
        Ceiling,
        "7.00E+268435455",
        Equal,
        Equal,
    );
    test(
        "7.0E+268435455",
        "2.0",
        "-7.0E+268435455",
        "1.0",
        Ceiling,
        Floor,
        "7.00E+268435455-0.0i",
        Equal,
        Equal,
    );
    test(
        "7.0E+268435455",
        "2.0",
        "-7.0E+268435455",
        "1.0",
        Down,
        Up,
        "7.00E+268435455",
        Equal,
        Equal,
    );
    test(
        "7.0E+268435455",
        "2.0",
        "-7.0E+268435455",
        "1.0",
        Up,
        Down,
        "7.00E+268435455",
        Equal,
        Equal,
    );
    test(
        "7.0E+268435455",
        "2.0",
        "-7.0E+268435455",
        "1.0",
        Nearest,
        Nearest,
        "7.00E+268435455",
        Equal,
        Equal,
    );
    test(
        "7.0E+268435455+7.0E+268435455i",
        "1.0",
        "7.0E+268435455",
        "1.0-1.0i",
        Floor,
        Ceiling,
        "7.feE+268435455",
        Less,
        Equal,
    );
    test(
        "7.0E+268435455+7.0E+268435455i",
        "1.0",
        "7.0E+268435455",
        "1.0-1.0i",
        Ceiling,
        Floor,
        "Infinity-0.0i",
        Greater,
        Equal,
    );
    test(
        "7.0E+268435455+7.0E+268435455i",
        "1.0",
        "7.0E+268435455",
        "1.0-1.0i",
        Down,
        Up,
        "7.feE+268435455",
        Less,
        Equal,
    );
    test(
        "7.0E+268435455+7.0E+268435455i",
        "1.0",
        "7.0E+268435455",
        "1.0-1.0i",
        Up,
        Down,
        "Infinity",
        Greater,
        Equal,
    );
    test(
        "7.0E+268435455+7.0E+268435455i",
        "1.0",
        "7.0E+268435455",
        "1.0-1.0i",
        Nearest,
        Nearest,
        "Infinity",
        Greater,
        Equal,
    );
    test(
        "1.0E-268435456",
        "0.4",
        "1.0E-268435456",
        "0.4-0.8i",
        Floor,
        Ceiling,
        "-0.0i",
        Less,
        Greater,
    );
    test(
        "1.0E-268435456",
        "0.4",
        "1.0E-268435456",
        "0.4-0.8i",
        Ceiling,
        Floor,
        "1.000E-268435456-1.0E-268435456i",
        Greater,
        Less,
    );
    test(
        "1.0E-268435456",
        "0.4",
        "1.0E-268435456",
        "0.4-0.8i",
        Down,
        Up,
        "-1.0E-268435456i",
        Less,
        Less,
    );
    test(
        "1.0E-268435456",
        "0.4",
        "1.0E-268435456",
        "0.4-0.8i",
        Up,
        Down,
        "1.000E-268435456-0.0i",
        Greater,
        Greater,
    );
    test(
        "1.0E-268435456",
        "0.4",
        "1.0E-268435456",
        "0.4-0.8i",
        Nearest,
        Nearest,
        "-0.0i",
        Less,
        Greater,
    );
    test(
        "1.0E-200000000",
        "1.0E-200000000",
        "1.0E-200000000",
        "1.0E-200000000i",
        Floor,
        Ceiling,
        "1.0E-268435456i",
        Less,
        Greater,
    );
    test(
        "1.0E-200000000",
        "1.0E-200000000",
        "1.0E-200000000",
        "1.0E-200000000i",
        Ceiling,
        Floor,
        "1.000E-268435456",
        Greater,
        Less,
    );
    test(
        "1.0E-200000000",
        "1.0E-200000000",
        "1.0E-200000000",
        "1.0E-200000000i",
        Down,
        Up,
        "1.0E-268435456i",
        Less,
        Greater,
    );
    test(
        "1.0E-200000000",
        "1.0E-200000000",
        "1.0E-200000000",
        "1.0E-200000000i",
        Up,
        Down,
        "1.000E-268435456",
        Greater,
        Less,
    );
    test(
        "1.0E-200000000",
        "1.0E-200000000",
        "1.0E-200000000",
        "1.0E-200000000i",
        Nearest,
        Nearest,
        "0.0",
        Less,
        Less,
    );
    test(
        "1.0E+200000000",
        "1.0E+200000000",
        "1.0E+200000000",
        "1.0E+200000000",
        Floor,
        Ceiling,
        "7.feE+268435455",
        Less,
        Equal,
    );
    test(
        "1.0E+200000000",
        "1.0E+200000000",
        "1.0E+200000000",
        "1.0E+200000000",
        Ceiling,
        Floor,
        "Infinity",
        Greater,
        Equal,
    );
    test(
        "1.0E+200000000",
        "1.0E+200000000",
        "1.0E+200000000",
        "1.0E+200000000",
        Down,
        Up,
        "7.feE+268435455",
        Less,
        Equal,
    );
    test(
        "1.0E+200000000",
        "1.0E+200000000",
        "1.0E+200000000",
        "1.0E+200000000",
        Up,
        Down,
        "Infinity",
        Greater,
        Equal,
    );
    test(
        "1.0E+200000000",
        "1.0E+200000000",
        "1.0E+200000000",
        "1.0E+200000000",
        Nearest,
        Nearest,
        "Infinity",
        Greater,
        Equal,
    );
}
