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
    complex_float_triple_gaussian_rational_part_precs_and_rms_gen_var_1,
    complex_float_triple_gaussian_rational_part_precs_gen,
    complex_float_triple_gaussian_rational_quadruple_gen,
    complex_float_triple_gaussian_rational_rms_gen_var_1,
};
use malachite_float::{ComparableComplexFloatRef, ComplexBigExponentFloat, ComplexFloat};
use malachite_q::gaussian_rational::GaussianRational;
use std::cmp::Ordering::{self, *};
use std::cmp::max;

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
        let x = ComplexFloat::from_str(x).unwrap();
        let y = ComplexFloat::from_str(y).unwrap();
        let z = ComplexFloat::from_str(z).unwrap();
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
            assert_eq!(ComparableComplexFloatRef(&r).to_string(), out);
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
        assert_eq!(ComparableComplexFloatRef(&r).to_string(), out);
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
        assert_eq!(ComparableComplexFloatRef(&r).to_string(), out);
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
        assert_eq!(ComparableComplexFloatRef(&r).to_string(), out);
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
        assert_eq!(ComparableComplexFloatRef(&r).to_string(), out);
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
        assert_eq!(ComparableComplexFloatRef(&r).to_string(), out);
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
        assert_eq!(ComparableComplexFloatRef(&r).to_string(), out);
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
        assert_eq!(ComparableComplexFloatRef(&r).to_string(), out);
        assert_eq!(o_re, o_re_out);
        assert_eq!(o_im, o_im_out);
        let mut r = x.clone();
        let (o_re, o_im) = r.mul_add_mul_gaussian_rational_prec_round_assign_ref_ref_ref(
            &y, &z, &w, prec_re, prec_im, rm_re, rm_im,
        );
        assert!(r.is_valid());
        assert_eq!(ComparableComplexFloatRef(&r).to_string(), out);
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
        "8.0#1-4.0#1i",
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
        "16.0#1-8.0#1i",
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
        "8.0#1-8.0#1i",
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
        "16.0#1-4.0#1i",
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
        "8.0#1-4.0#1i",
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
        "8.0#1-4.2861054455950610724068199141621#100i",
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
        "16.0#1-4.2861054455950610724068199141684#100i",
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
        "8.0#1-4.2861054455950610724068199141684#100i",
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
        "16.0#1-4.2861054455950610724068199141621#100i",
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
        "8.0#1-4.2861054455950610724068199141621#100i",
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
        "9.7326853124231767568273556077768#100-4.0#1i",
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
        "9.7326853124231767568273556077895#100-8.0#1i",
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
        "9.7326853124231767568273556077768#100-8.0#1i",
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
        "9.7326853124231767568273556077895#100-4.0#1i",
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
        "9.7326853124231767568273556077768#100-4.0#1i",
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
        "9.7326813#20-4.2861054455950605#53i",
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
        "9.7326965#20-4.2861054455950613#53i",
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
        "9.7326813#20-4.2861054455950613#53i",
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
        "9.7326965#20-4.2861054455950605#53i",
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
        "9.7326813#20-4.2861054455950613#53i",
        Less,
        Less,
    );
    test(
        "0.0", "0.0", "0.0", "0", 10, 5, Nearest, Floor, "0.0", Equal, Equal,
    );
    test(
        "-0.0",
        "1.0",
        "-0.0",
        "1",
        10,
        5,
        Nearest,
        Floor,
        "-0.0-0.0i",
        Equal,
        Equal,
    );
    test(
        "-0.0",
        "1.0",
        "-0.0",
        "0",
        10,
        5,
        Nearest,
        Floor,
        "-0.0-0.0i",
        Equal,
        Equal,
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
        "-0.0i",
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
        "-10.000#10+20.0#5i",
        Equal,
        Equal,
    );
    test(
        "1.0",
        "1.0+1.0i",
        "3.0",
        "1/3+i/3",
        10,
        5,
        Nearest,
        Floor,
        "2.0000#10+2.00#5i",
        Equal,
        Equal,
    );
    test(
        "1.0", "1.0+1.0i", "-3.0", "1/3+i/3", 10, 5, Nearest, Floor, "-0.0i", Equal, Equal,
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
        "-3.3320#10+8.50#5i",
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
        "0.33350#10+0.328#5i",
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
        "1.0000#10+1.42e-31#5i",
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
        "-3.1875#10-1.12#5i",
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
        "9.0156#10-2.88#5i",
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
        "9.0156#10-2.88#5i",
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
        "-0.71387#10-2.25#5i",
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
        "-2.8320#10+8.00#5i",
        Greater,
        Less,
    );
    test(
        "0.0", "0.0", "0.0", "0", 10, 5, Floor, Nearest, "-0.0", Equal, Equal,
    );
    test(
        "-0.0", "1.0", "-0.0", "1", 10, 5, Floor, Nearest, "-0.0", Equal, Equal,
    );
    test(
        "-0.0", "1.0", "-0.0", "0", 10, 5, Floor, Nearest, "-0.0", Equal, Equal,
    );
    test(
        "0.0", "1.0", "-0.0", "1-i", 10, 5, Floor, Nearest, "-0.0", Equal, Equal,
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
        "-0.0",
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
        "-10.000#10+20.0#5i",
        Equal,
        Equal,
    );
    test(
        "1.0",
        "1.0+1.0i",
        "3.0",
        "1/3+i/3",
        10,
        5,
        Floor,
        Nearest,
        "2.0000#10+2.00#5i",
        Equal,
        Equal,
    );
    test(
        "1.0", "1.0+1.0i", "-3.0", "1/3+i/3", 10, 5, Floor, Nearest, "-0.0", Equal, Equal,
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
        "-3.3359#10+8.50#5i",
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
        "0.33301#10+0.328#5i",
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
        "1.0000#10+1.42e-31#5i",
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
        "-3.1875#10-1.06#5i",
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
        "9.0000#10-2.75#5i",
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
        "9.0000#10-2.75#5i",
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
        "-0.71387#10-2.25#5i",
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
        "-2.8359#10+8.00#5i",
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
        "-3.0#3+11.0#4i",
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
        "-2.0#3-1.00#4i",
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
        let x = ComplexFloat::from_str(x).unwrap();
        let y = ComplexFloat::from_str(y).unwrap();
        let z = ComplexFloat::from_str(z).unwrap();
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
            assert_eq!(ComparableComplexFloatRef(&r).to_string(), out);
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
        assert_eq!(ComparableComplexFloatRef(&r).to_string(), out);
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
        assert_eq!(ComparableComplexFloatRef(&r).to_string(), out);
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
        assert_eq!(ComparableComplexFloatRef(&r).to_string(), out);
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
        assert_eq!(ComparableComplexFloatRef(&r).to_string(), out);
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
        assert_eq!(ComparableComplexFloatRef(&r).to_string(), out);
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
        assert_eq!(ComparableComplexFloatRef(&r).to_string(), out);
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
        assert_eq!(ComparableComplexFloatRef(&r).to_string(), out);
        assert_eq!(o_re, o_re_out);
        assert_eq!(o_im, o_im_out);
        let mut r = x.clone();
        let (o_re, o_im) =
            r.mul_add_mul_gaussian_rational_prec_assign_ref_ref_ref(&y, &z, &w, prec_re, prec_im);
        assert!(r.is_valid());
        assert_eq!(ComparableComplexFloatRef(&r).to_string(), out);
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
        "8.0#1-4.0#1i",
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
        "8.0#1-4.2861054455950610724068199141621#100i",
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
        "9.7326853124231767568273556077768#100-4.0#1i",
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
        "9.7326813#20-4.2861054455950613#53i",
        Less,
        Less,
    );
    test("0.0", "0.0", "0.0", "0", 10, 5, "0.0", Equal, Equal);
    test("-0.0", "1.0", "-0.0", "1", 10, 5, "-0.0", Equal, Equal);
    test("-0.0", "1.0", "-0.0", "0", 10, 5, "-0.0", Equal, Equal);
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
        "-10.000#10+20.0#5i",
        Equal,
        Equal,
    );
    test(
        "1.0",
        "1.0+1.0i",
        "3.0",
        "1/3+i/3",
        10,
        5,
        "2.0000#10+2.00#5i",
        Equal,
        Equal,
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
        "-3.3320#10+8.50#5i",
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
        "0.33350#10+0.328#5i",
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
        "1.0000#10+1.42e-31#5i",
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
        "-3.1875#10-1.06#5i",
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
        "9.0156#10-2.75#5i",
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
        "9.0156#10-2.75#5i",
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
        "-0.71387#10-2.25#5i",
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
        "-2.8320#10+8.00#5i",
        Greater,
        Less,
    );
}

#[test]
fn test_mul_add_mul_gaussian_rational_round() {
    let test = |x, y, z, w, rm_re, rm_im, out: &str, o_re_out: Ordering, o_im_out: Ordering| {
        let x = ComplexFloat::from_str(x).unwrap();
        let y = ComplexFloat::from_str(y).unwrap();
        let z = ComplexFloat::from_str(z).unwrap();
        let w = GaussianRational::from_str(w).unwrap();
        for (r, o_re, o_im) in [
            x.clone().mul_add_mul_gaussian_rational_round(
                y.clone(),
                z.clone(),
                w.clone(),
                rm_re,
                rm_im,
            ),
            x.clone()
                .mul_add_mul_gaussian_rational_round_val_val_val_ref(
                    y.clone(),
                    z.clone(),
                    &w,
                    rm_re,
                    rm_im,
                ),
            x.clone()
                .mul_add_mul_gaussian_rational_round_val_val_ref_val(
                    y.clone(),
                    &z,
                    w.clone(),
                    rm_re,
                    rm_im,
                ),
            x.clone()
                .mul_add_mul_gaussian_rational_round_val_val_ref_ref(
                    y.clone(),
                    &z,
                    &w,
                    rm_re,
                    rm_im,
                ),
            x.clone()
                .mul_add_mul_gaussian_rational_round_val_ref_val_val(
                    &y,
                    z.clone(),
                    w.clone(),
                    rm_re,
                    rm_im,
                ),
            x.clone()
                .mul_add_mul_gaussian_rational_round_val_ref_val_ref(
                    &y,
                    z.clone(),
                    &w,
                    rm_re,
                    rm_im,
                ),
            x.clone()
                .mul_add_mul_gaussian_rational_round_val_ref_ref_val(
                    &y,
                    &z,
                    w.clone(),
                    rm_re,
                    rm_im,
                ),
            x.clone()
                .mul_add_mul_gaussian_rational_round_val_ref_ref_ref(&y, &z, &w, rm_re, rm_im),
            x.mul_add_mul_gaussian_rational_round_ref_ref_ref_ref(&y, &z, &w, rm_re, rm_im),
        ] {
            assert!(r.is_valid());
            assert_eq!(ComparableComplexFloatRef(&r).to_string(), out);
            assert_eq!(o_re, o_re_out);
            assert_eq!(o_im, o_im_out);
        }
        let mut r = x.clone();
        let (o_re, o_im) = r.mul_add_mul_gaussian_rational_round_assign(
            y.clone(),
            z.clone(),
            w.clone(),
            rm_re,
            rm_im,
        );
        assert!(r.is_valid());
        assert_eq!(ComparableComplexFloatRef(&r).to_string(), out);
        assert_eq!(o_re, o_re_out);
        assert_eq!(o_im, o_im_out);
        let mut r = x.clone();
        let (o_re, o_im) = r.mul_add_mul_gaussian_rational_round_assign_val_val_ref(
            y.clone(),
            z.clone(),
            &w,
            rm_re,
            rm_im,
        );
        assert!(r.is_valid());
        assert_eq!(ComparableComplexFloatRef(&r).to_string(), out);
        assert_eq!(o_re, o_re_out);
        assert_eq!(o_im, o_im_out);
        let mut r = x.clone();
        let (o_re, o_im) = r.mul_add_mul_gaussian_rational_round_assign_val_ref_val(
            y.clone(),
            &z,
            w.clone(),
            rm_re,
            rm_im,
        );
        assert!(r.is_valid());
        assert_eq!(ComparableComplexFloatRef(&r).to_string(), out);
        assert_eq!(o_re, o_re_out);
        assert_eq!(o_im, o_im_out);
        let mut r = x.clone();
        let (o_re, o_im) = r.mul_add_mul_gaussian_rational_round_assign_val_ref_ref(
            y.clone(),
            &z,
            &w,
            rm_re,
            rm_im,
        );
        assert!(r.is_valid());
        assert_eq!(ComparableComplexFloatRef(&r).to_string(), out);
        assert_eq!(o_re, o_re_out);
        assert_eq!(o_im, o_im_out);
        let mut r = x.clone();
        let (o_re, o_im) = r.mul_add_mul_gaussian_rational_round_assign_ref_val_val(
            &y,
            z.clone(),
            w.clone(),
            rm_re,
            rm_im,
        );
        assert!(r.is_valid());
        assert_eq!(ComparableComplexFloatRef(&r).to_string(), out);
        assert_eq!(o_re, o_re_out);
        assert_eq!(o_im, o_im_out);
        let mut r = x.clone();
        let (o_re, o_im) = r.mul_add_mul_gaussian_rational_round_assign_ref_val_ref(
            &y,
            z.clone(),
            &w,
            rm_re,
            rm_im,
        );
        assert!(r.is_valid());
        assert_eq!(ComparableComplexFloatRef(&r).to_string(), out);
        assert_eq!(o_re, o_re_out);
        assert_eq!(o_im, o_im_out);
        let mut r = x.clone();
        let (o_re, o_im) = r.mul_add_mul_gaussian_rational_round_assign_ref_ref_val(
            &y,
            &z,
            w.clone(),
            rm_re,
            rm_im,
        );
        assert!(r.is_valid());
        assert_eq!(ComparableComplexFloatRef(&r).to_string(), out);
        assert_eq!(o_re, o_re_out);
        assert_eq!(o_im, o_im_out);
        let mut r = x.clone();
        let (o_re, o_im) =
            r.mul_add_mul_gaussian_rational_round_assign_ref_ref_ref(&y, &z, &w, rm_re, rm_im);
        assert!(r.is_valid());
        assert_eq!(ComparableComplexFloatRef(&r).to_string(), out);
        assert_eq!(o_re, o_re_out);
        assert_eq!(o_im, o_im_out);
    };
    test(
        "0.33333333-2.7182818i",
        "1.4142136+3.1415927i",
        "-1.6180340+0.5i",
        "-2/3+5i/7",
        Floor,
        Ceiling,
        "9.732685208#27-4.286105394#27i",
        Less,
        Greater,
    );
    test(
        "0.33333333-2.7182818i",
        "1.4142136+3.1415927i",
        "-1.6180340+0.5i",
        "-2/3+5i/7",
        Ceiling,
        Floor,
        "9.732685328#27-4.286105454#27i",
        Greater,
        Less,
    );
    test(
        "0.33333333-2.7182818i",
        "1.4142136+3.1415927i",
        "-1.6180340+0.5i",
        "-2/3+5i/7",
        Down,
        Up,
        "9.732685208#27-4.286105454#27i",
        Less,
        Less,
    );
    test(
        "0.33333333-2.7182818i",
        "1.4142136+3.1415927i",
        "-1.6180340+0.5i",
        "-2/3+5i/7",
        Up,
        Down,
        "9.732685328#27-4.286105394#27i",
        Greater,
        Greater,
    );
    test(
        "0.33333333-2.7182818i",
        "1.4142136+3.1415927i",
        "-1.6180340+0.5i",
        "-2/3+5i/7",
        Nearest,
        Nearest,
        "9.732685328#27-4.286105454#27i",
        Greater,
        Less,
    );
    test(
        "0.0", "0.0", "0.0", "0", Nearest, Floor, "0.0", Equal, Equal,
    );
    test(
        "-0.0",
        "1.0",
        "-0.0",
        "1",
        Nearest,
        Floor,
        "-0.0-0.0i",
        Equal,
        Equal,
    );
    test(
        "-0.0",
        "1.0",
        "-0.0",
        "0",
        Nearest,
        Floor,
        "-0.0-0.0i",
        Equal,
        Equal,
    );
    test(
        "0.0", "1.0", "-0.0", "1-i", Nearest, Floor, "0.0", Equal, Equal,
    );
    test(
        "1.0+2.0i",
        "3.0+4.0i",
        "-1.0-2.0i",
        "3+4i",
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
        "3+4i",
        Nearest,
        Floor,
        "-8.0#2+16.0#2i",
        Greater,
        Less,
    );
    test(
        "1.0",
        "1.0+1.0i",
        "3.0",
        "1/3+i/3",
        Nearest,
        Floor,
        "2.0#2+2.0#2i",
        Equal,
        Equal,
    );
    test(
        "1.0", "1.0+1.0i", "-3.0", "1/3+i/3", Nearest, Floor, "-0.0i", Equal, Equal,
    );
    test(
        "1.0+2.0i",
        "3.0+4.0i",
        "5.0",
        "1/3-2i/7",
        Nearest,
        Floor,
        "-3.5#3+8.0#3i",
        Less,
        Less,
    );
    test(
        "Infinity",
        "1.0+1.0i",
        "1.0",
        "1/3",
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
        Nearest,
        Floor,
        "0.3320#7+0.3320#7i",
        Less,
        Less,
    );
    test(
        "1.0",
        "1.0",
        "1.0e-30",
        "1/3+i/7",
        Nearest,
        Floor,
        "1.000#7+1.417e-31#7i",
        Less,
        Less,
    );
    test(
        "0.0",
        "0.33333333-2.7182818i",
        "1.4142136+3.1415927i",
        "-2/3+5i/7",
        Nearest,
        Floor,
        "-3.186803848#27-1.084242582#27i",
        Greater,
        Less,
    );
    test(
        "0.33333333-2.7182818i",
        "1.4142136+3.1415927i",
        "0.0",
        "-2/3+5i/7",
        Nearest,
        Floor,
        "9.011138797#27-2.797033548#27i",
        Less,
        Less,
    );
    test(
        "0.33333333-2.7182818i",
        "1.4142136+3.1415927i",
        "-1.6180340+0.5i",
        "0",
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
        "i/3",
        Nearest,
        Floor,
        "-0.7138642445#27-2.246877283#27i",
        Less,
        Less,
    );
    test(
        "0.33333333-2.7182818i",
        "0.33333333-2.7182818i",
        "1.4142136+3.1415927i",
        "22/7",
        Nearest,
        Floor,
        "-2.833273560#27+8.061389208#27i",
        Less,
        Less,
    );
    test(
        "0.0", "0.0", "0.0", "0", Floor, Nearest, "-0.0", Equal, Equal,
    );
    test(
        "-0.0", "1.0", "-0.0", "1", Floor, Nearest, "-0.0", Equal, Equal,
    );
    test(
        "-0.0", "1.0", "-0.0", "0", Floor, Nearest, "-0.0", Equal, Equal,
    );
    test(
        "0.0", "1.0", "-0.0", "1-i", Floor, Nearest, "-0.0", Equal, Equal,
    );
    test(
        "1.0+2.0i",
        "3.0+4.0i",
        "-1.0-2.0i",
        "3+4i",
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
        "3+4i",
        Floor,
        Nearest,
        "-12.0#2+16.0#2i",
        Less,
        Less,
    );
    test(
        "1.0",
        "1.0+1.0i",
        "3.0",
        "1/3+i/3",
        Floor,
        Nearest,
        "2.0#2+2.0#2i",
        Equal,
        Equal,
    );
    test(
        "1.0", "1.0+1.0i", "-3.0", "1/3+i/3", Floor, Nearest, "-0.0", Equal, Equal,
    );
    test(
        "1.0+2.0i",
        "3.0+4.0i",
        "5.0",
        "1/3-2i/7",
        Floor,
        Nearest,
        "-3.5#3+8.0#3i",
        Less,
        Less,
    );
    test(
        "Infinity",
        "1.0+1.0i",
        "1.0",
        "1/3",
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
        Floor,
        Nearest,
        "0.3320#7+0.3320#7i",
        Less,
        Less,
    );
    test(
        "1.0",
        "1.0",
        "1.0e-30",
        "1/3+i/7",
        Floor,
        Nearest,
        "1.000#7+1.433e-31#7i",
        Less,
        Greater,
    );
    test(
        "0.0",
        "0.33333333-2.7182818i",
        "1.4142136+3.1415927i",
        "-2/3+5i/7",
        Floor,
        Nearest,
        "-3.186803877#27-1.084242567#27i",
        Less,
        Greater,
    );
    test(
        "0.33333333-2.7182818i",
        "1.4142136+3.1415927i",
        "0.0",
        "-2/3+5i/7",
        Floor,
        Nearest,
        "9.011138797#27-2.797033548#27i",
        Less,
        Less,
    );
    test(
        "0.33333333-2.7182818i",
        "1.4142136+3.1415927i",
        "-1.6180340+0.5i",
        "0",
        Floor,
        Nearest,
        "9.011138797#27-2.797033548#27i",
        Less,
        Less,
    );
    test(
        "0.33333333-2.7182818i",
        "1.0",
        "1.4142136+3.1415927i",
        "i/3",
        Floor,
        Nearest,
        "-0.7138642445#27-2.246877283#27i",
        Less,
        Less,
    );
    test(
        "0.33333333-2.7182818i",
        "0.33333333-2.7182818i",
        "1.4142136+3.1415927i",
        "22/7",
        Floor,
        Nearest,
        "-2.833273560#27+8.061389208#27i",
        Less,
        Less,
    );
}

#[test]
#[should_panic]
fn mul_add_mul_gaussian_rational_prec_round_fail_1() {
    let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    let y = ComplexFloat::from_str("1.4142136+3.1415927i").unwrap();
    let z = ComplexFloat::from_str("-1.6180340+0.5i").unwrap();
    let w = GaussianRational::from_str("-2/3+5i/7").unwrap();
    x.mul_add_mul_gaussian_rational_prec_round(y, z, w, 0, 10, Floor, Floor);
}

#[test]
#[should_panic]
fn mul_add_mul_gaussian_rational_prec_round_val_val_val_ref_fail_1() {
    let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    let y = ComplexFloat::from_str("1.4142136+3.1415927i").unwrap();
    let z = ComplexFloat::from_str("-1.6180340+0.5i").unwrap();
    let w = GaussianRational::from_str("-2/3+5i/7").unwrap();
    x.mul_add_mul_gaussian_rational_prec_round_val_val_val_ref(y, z, &w, 0, 10, Floor, Floor);
}

#[test]
#[should_panic]
fn mul_add_mul_gaussian_rational_prec_round_val_val_ref_val_fail_1() {
    let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    let y = ComplexFloat::from_str("1.4142136+3.1415927i").unwrap();
    let z = ComplexFloat::from_str("-1.6180340+0.5i").unwrap();
    let w = GaussianRational::from_str("-2/3+5i/7").unwrap();
    x.mul_add_mul_gaussian_rational_prec_round_val_val_ref_val(y, &z, w, 0, 10, Floor, Floor);
}

#[test]
#[should_panic]
fn mul_add_mul_gaussian_rational_prec_round_val_val_ref_ref_fail_1() {
    let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    let y = ComplexFloat::from_str("1.4142136+3.1415927i").unwrap();
    let z = ComplexFloat::from_str("-1.6180340+0.5i").unwrap();
    let w = GaussianRational::from_str("-2/3+5i/7").unwrap();
    x.mul_add_mul_gaussian_rational_prec_round_val_val_ref_ref(y, &z, &w, 0, 10, Floor, Floor);
}

#[test]
#[should_panic]
fn mul_add_mul_gaussian_rational_prec_round_val_ref_val_val_fail_1() {
    let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    let y = ComplexFloat::from_str("1.4142136+3.1415927i").unwrap();
    let z = ComplexFloat::from_str("-1.6180340+0.5i").unwrap();
    let w = GaussianRational::from_str("-2/3+5i/7").unwrap();
    x.mul_add_mul_gaussian_rational_prec_round_val_ref_val_val(&y, z, w, 0, 10, Floor, Floor);
}

#[test]
#[should_panic]
fn mul_add_mul_gaussian_rational_prec_round_val_ref_val_ref_fail_1() {
    let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    let y = ComplexFloat::from_str("1.4142136+3.1415927i").unwrap();
    let z = ComplexFloat::from_str("-1.6180340+0.5i").unwrap();
    let w = GaussianRational::from_str("-2/3+5i/7").unwrap();
    x.mul_add_mul_gaussian_rational_prec_round_val_ref_val_ref(&y, z, &w, 0, 10, Floor, Floor);
}

#[test]
#[should_panic]
fn mul_add_mul_gaussian_rational_prec_round_val_ref_ref_val_fail_1() {
    let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    let y = ComplexFloat::from_str("1.4142136+3.1415927i").unwrap();
    let z = ComplexFloat::from_str("-1.6180340+0.5i").unwrap();
    let w = GaussianRational::from_str("-2/3+5i/7").unwrap();
    x.mul_add_mul_gaussian_rational_prec_round_val_ref_ref_val(&y, &z, w, 0, 10, Floor, Floor);
}

#[test]
#[should_panic]
fn mul_add_mul_gaussian_rational_prec_round_val_ref_ref_ref_fail_1() {
    let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    let y = ComplexFloat::from_str("1.4142136+3.1415927i").unwrap();
    let z = ComplexFloat::from_str("-1.6180340+0.5i").unwrap();
    let w = GaussianRational::from_str("-2/3+5i/7").unwrap();
    x.mul_add_mul_gaussian_rational_prec_round_val_ref_ref_ref(&y, &z, &w, 0, 10, Floor, Floor);
}

#[test]
#[should_panic]
fn mul_add_mul_gaussian_rational_prec_round_ref_ref_ref_ref_fail_1() {
    let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    let y = ComplexFloat::from_str("1.4142136+3.1415927i").unwrap();
    let z = ComplexFloat::from_str("-1.6180340+0.5i").unwrap();
    let w = GaussianRational::from_str("-2/3+5i/7").unwrap();
    x.mul_add_mul_gaussian_rational_prec_round_ref_ref_ref_ref(&y, &z, &w, 0, 10, Floor, Floor);
}

#[test]
#[should_panic]
fn mul_add_mul_gaussian_rational_prec_round_assign_fail_1() {
    let mut x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    let y = ComplexFloat::from_str("1.4142136+3.1415927i").unwrap();
    let z = ComplexFloat::from_str("-1.6180340+0.5i").unwrap();
    let w = GaussianRational::from_str("-2/3+5i/7").unwrap();
    x.mul_add_mul_gaussian_rational_prec_round_assign(y, z, w, 0, 10, Floor, Floor);
}

#[test]
#[should_panic]
fn mul_add_mul_gaussian_rational_prec_round_assign_val_val_ref_fail_1() {
    let mut x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    let y = ComplexFloat::from_str("1.4142136+3.1415927i").unwrap();
    let z = ComplexFloat::from_str("-1.6180340+0.5i").unwrap();
    let w = GaussianRational::from_str("-2/3+5i/7").unwrap();
    x.mul_add_mul_gaussian_rational_prec_round_assign_val_val_ref(y, z, &w, 0, 10, Floor, Floor);
}

#[test]
#[should_panic]
fn mul_add_mul_gaussian_rational_prec_round_assign_val_ref_val_fail_1() {
    let mut x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    let y = ComplexFloat::from_str("1.4142136+3.1415927i").unwrap();
    let z = ComplexFloat::from_str("-1.6180340+0.5i").unwrap();
    let w = GaussianRational::from_str("-2/3+5i/7").unwrap();
    x.mul_add_mul_gaussian_rational_prec_round_assign_val_ref_val(y, &z, w, 0, 10, Floor, Floor);
}

#[test]
#[should_panic]
fn mul_add_mul_gaussian_rational_prec_round_assign_val_ref_ref_fail_1() {
    let mut x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    let y = ComplexFloat::from_str("1.4142136+3.1415927i").unwrap();
    let z = ComplexFloat::from_str("-1.6180340+0.5i").unwrap();
    let w = GaussianRational::from_str("-2/3+5i/7").unwrap();
    x.mul_add_mul_gaussian_rational_prec_round_assign_val_ref_ref(y, &z, &w, 0, 10, Floor, Floor);
}

#[test]
#[should_panic]
fn mul_add_mul_gaussian_rational_prec_round_assign_ref_val_val_fail_1() {
    let mut x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    let y = ComplexFloat::from_str("1.4142136+3.1415927i").unwrap();
    let z = ComplexFloat::from_str("-1.6180340+0.5i").unwrap();
    let w = GaussianRational::from_str("-2/3+5i/7").unwrap();
    x.mul_add_mul_gaussian_rational_prec_round_assign_ref_val_val(&y, z, w, 0, 10, Floor, Floor);
}

#[test]
#[should_panic]
fn mul_add_mul_gaussian_rational_prec_round_assign_ref_val_ref_fail_1() {
    let mut x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    let y = ComplexFloat::from_str("1.4142136+3.1415927i").unwrap();
    let z = ComplexFloat::from_str("-1.6180340+0.5i").unwrap();
    let w = GaussianRational::from_str("-2/3+5i/7").unwrap();
    x.mul_add_mul_gaussian_rational_prec_round_assign_ref_val_ref(&y, z, &w, 0, 10, Floor, Floor);
}

#[test]
#[should_panic]
fn mul_add_mul_gaussian_rational_prec_round_assign_ref_ref_val_fail_1() {
    let mut x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    let y = ComplexFloat::from_str("1.4142136+3.1415927i").unwrap();
    let z = ComplexFloat::from_str("-1.6180340+0.5i").unwrap();
    let w = GaussianRational::from_str("-2/3+5i/7").unwrap();
    x.mul_add_mul_gaussian_rational_prec_round_assign_ref_ref_val(&y, &z, w, 0, 10, Floor, Floor);
}

#[test]
#[should_panic]
fn mul_add_mul_gaussian_rational_prec_round_assign_ref_ref_ref_fail_1() {
    let mut x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    let y = ComplexFloat::from_str("1.4142136+3.1415927i").unwrap();
    let z = ComplexFloat::from_str("-1.6180340+0.5i").unwrap();
    let w = GaussianRational::from_str("-2/3+5i/7").unwrap();
    x.mul_add_mul_gaussian_rational_prec_round_assign_ref_ref_ref(&y, &z, &w, 0, 10, Floor, Floor);
}

#[test]
#[should_panic]
fn mul_add_mul_gaussian_rational_prec_round_fail_2() {
    let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    let y = ComplexFloat::from_str("1.4142136+3.1415927i").unwrap();
    let z = ComplexFloat::from_str("-1.6180340+0.5i").unwrap();
    let w = GaussianRational::from_str("-2/3+5i/7").unwrap();
    x.mul_add_mul_gaussian_rational_prec_round(y, z, w, 10, 0, Floor, Floor);
}

#[test]
#[should_panic]
fn mul_add_mul_gaussian_rational_prec_round_ref_ref_ref_ref_fail_2() {
    let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    let y = ComplexFloat::from_str("1.4142136+3.1415927i").unwrap();
    let z = ComplexFloat::from_str("-1.6180340+0.5i").unwrap();
    let w = GaussianRational::from_str("-2/3+5i/7").unwrap();
    x.mul_add_mul_gaussian_rational_prec_round_ref_ref_ref_ref(&y, &z, &w, 10, 0, Floor, Floor);
}

#[test]
#[should_panic]
fn mul_add_mul_gaussian_rational_prec_round_assign_fail_2() {
    let mut x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    let y = ComplexFloat::from_str("1.4142136+3.1415927i").unwrap();
    let z = ComplexFloat::from_str("-1.6180340+0.5i").unwrap();
    let w = GaussianRational::from_str("-2/3+5i/7").unwrap();
    x.mul_add_mul_gaussian_rational_prec_round_assign(y, z, w, 10, 0, Floor, Floor);
}

#[test]
#[should_panic]
fn mul_add_mul_gaussian_rational_prec_round_assign_ref_ref_ref_fail_2() {
    let mut x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    let y = ComplexFloat::from_str("1.4142136+3.1415927i").unwrap();
    let z = ComplexFloat::from_str("-1.6180340+0.5i").unwrap();
    let w = GaussianRational::from_str("-2/3+5i/7").unwrap();
    x.mul_add_mul_gaussian_rational_prec_round_assign_ref_ref_ref(&y, &z, &w, 10, 0, Floor, Floor);
}

#[test]
#[should_panic]
fn mul_add_mul_gaussian_rational_prec_round_fail_3() {
    let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    let y = ComplexFloat::from_str("1.4142136+3.1415927i").unwrap();
    let z = ComplexFloat::from_str("-1.6180340+0.5i").unwrap();
    let w = GaussianRational::from_str("-2/3+5i/7").unwrap();
    x.mul_add_mul_gaussian_rational_prec_round(y, z, w, 5, 5, Exact, Floor);
}

#[test]
#[should_panic]
fn mul_add_mul_gaussian_rational_prec_round_ref_ref_ref_ref_fail_3() {
    let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    let y = ComplexFloat::from_str("1.4142136+3.1415927i").unwrap();
    let z = ComplexFloat::from_str("-1.6180340+0.5i").unwrap();
    let w = GaussianRational::from_str("-2/3+5i/7").unwrap();
    x.mul_add_mul_gaussian_rational_prec_round_ref_ref_ref_ref(&y, &z, &w, 5, 5, Exact, Floor);
}

#[test]
#[should_panic]
fn mul_add_mul_gaussian_rational_prec_round_assign_fail_3() {
    let mut x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    let y = ComplexFloat::from_str("1.4142136+3.1415927i").unwrap();
    let z = ComplexFloat::from_str("-1.6180340+0.5i").unwrap();
    let w = GaussianRational::from_str("-2/3+5i/7").unwrap();
    x.mul_add_mul_gaussian_rational_prec_round_assign(y, z, w, 5, 5, Exact, Floor);
}

#[test]
#[should_panic]
fn mul_add_mul_gaussian_rational_prec_round_assign_ref_ref_ref_fail_3() {
    let mut x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    let y = ComplexFloat::from_str("1.4142136+3.1415927i").unwrap();
    let z = ComplexFloat::from_str("-1.6180340+0.5i").unwrap();
    let w = GaussianRational::from_str("-2/3+5i/7").unwrap();
    x.mul_add_mul_gaussian_rational_prec_round_assign_ref_ref_ref(&y, &z, &w, 5, 5, Exact, Floor);
}

#[test]
#[should_panic]
fn mul_add_mul_gaussian_rational_prec_round_fail_4() {
    let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    let y = ComplexFloat::from_str("1.4142136+3.1415927i").unwrap();
    let z = ComplexFloat::from_str("-1.6180340+0.5i").unwrap();
    let w = GaussianRational::from_str("-2/3+5i/7").unwrap();
    x.mul_add_mul_gaussian_rational_prec_round(y, z, w, 5, 5, Floor, Exact);
}

#[test]
#[should_panic]
fn mul_add_mul_gaussian_rational_prec_round_ref_ref_ref_ref_fail_4() {
    let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    let y = ComplexFloat::from_str("1.4142136+3.1415927i").unwrap();
    let z = ComplexFloat::from_str("-1.6180340+0.5i").unwrap();
    let w = GaussianRational::from_str("-2/3+5i/7").unwrap();
    x.mul_add_mul_gaussian_rational_prec_round_ref_ref_ref_ref(&y, &z, &w, 5, 5, Floor, Exact);
}

#[test]
#[should_panic]
fn mul_add_mul_gaussian_rational_prec_round_assign_fail_4() {
    let mut x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    let y = ComplexFloat::from_str("1.4142136+3.1415927i").unwrap();
    let z = ComplexFloat::from_str("-1.6180340+0.5i").unwrap();
    let w = GaussianRational::from_str("-2/3+5i/7").unwrap();
    x.mul_add_mul_gaussian_rational_prec_round_assign(y, z, w, 5, 5, Floor, Exact);
}

#[test]
#[should_panic]
fn mul_add_mul_gaussian_rational_prec_round_assign_ref_ref_ref_fail_4() {
    let mut x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    let y = ComplexFloat::from_str("1.4142136+3.1415927i").unwrap();
    let z = ComplexFloat::from_str("-1.6180340+0.5i").unwrap();
    let w = GaussianRational::from_str("-2/3+5i/7").unwrap();
    x.mul_add_mul_gaussian_rational_prec_round_assign_ref_ref_ref(&y, &z, &w, 5, 5, Floor, Exact);
}

#[test]
#[should_panic]
fn mul_add_mul_gaussian_rational_prec_fail_1() {
    let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    let y = ComplexFloat::from_str("1.4142136+3.1415927i").unwrap();
    let z = ComplexFloat::from_str("-1.6180340+0.5i").unwrap();
    let w = GaussianRational::from_str("-2/3+5i/7").unwrap();
    x.mul_add_mul_gaussian_rational_prec(y, z, w, 0, 10);
}

#[test]
#[should_panic]
fn mul_add_mul_gaussian_rational_prec_val_val_val_ref_fail_1() {
    let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    let y = ComplexFloat::from_str("1.4142136+3.1415927i").unwrap();
    let z = ComplexFloat::from_str("-1.6180340+0.5i").unwrap();
    let w = GaussianRational::from_str("-2/3+5i/7").unwrap();
    x.mul_add_mul_gaussian_rational_prec_val_val_val_ref(y, z, &w, 0, 10);
}

#[test]
#[should_panic]
fn mul_add_mul_gaussian_rational_prec_val_val_ref_val_fail_1() {
    let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    let y = ComplexFloat::from_str("1.4142136+3.1415927i").unwrap();
    let z = ComplexFloat::from_str("-1.6180340+0.5i").unwrap();
    let w = GaussianRational::from_str("-2/3+5i/7").unwrap();
    x.mul_add_mul_gaussian_rational_prec_val_val_ref_val(y, &z, w, 0, 10);
}

#[test]
#[should_panic]
fn mul_add_mul_gaussian_rational_prec_val_val_ref_ref_fail_1() {
    let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    let y = ComplexFloat::from_str("1.4142136+3.1415927i").unwrap();
    let z = ComplexFloat::from_str("-1.6180340+0.5i").unwrap();
    let w = GaussianRational::from_str("-2/3+5i/7").unwrap();
    x.mul_add_mul_gaussian_rational_prec_val_val_ref_ref(y, &z, &w, 0, 10);
}

#[test]
#[should_panic]
fn mul_add_mul_gaussian_rational_prec_val_ref_val_val_fail_1() {
    let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    let y = ComplexFloat::from_str("1.4142136+3.1415927i").unwrap();
    let z = ComplexFloat::from_str("-1.6180340+0.5i").unwrap();
    let w = GaussianRational::from_str("-2/3+5i/7").unwrap();
    x.mul_add_mul_gaussian_rational_prec_val_ref_val_val(&y, z, w, 0, 10);
}

#[test]
#[should_panic]
fn mul_add_mul_gaussian_rational_prec_val_ref_val_ref_fail_1() {
    let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    let y = ComplexFloat::from_str("1.4142136+3.1415927i").unwrap();
    let z = ComplexFloat::from_str("-1.6180340+0.5i").unwrap();
    let w = GaussianRational::from_str("-2/3+5i/7").unwrap();
    x.mul_add_mul_gaussian_rational_prec_val_ref_val_ref(&y, z, &w, 0, 10);
}

#[test]
#[should_panic]
fn mul_add_mul_gaussian_rational_prec_val_ref_ref_val_fail_1() {
    let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    let y = ComplexFloat::from_str("1.4142136+3.1415927i").unwrap();
    let z = ComplexFloat::from_str("-1.6180340+0.5i").unwrap();
    let w = GaussianRational::from_str("-2/3+5i/7").unwrap();
    x.mul_add_mul_gaussian_rational_prec_val_ref_ref_val(&y, &z, w, 0, 10);
}

#[test]
#[should_panic]
fn mul_add_mul_gaussian_rational_prec_val_ref_ref_ref_fail_1() {
    let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    let y = ComplexFloat::from_str("1.4142136+3.1415927i").unwrap();
    let z = ComplexFloat::from_str("-1.6180340+0.5i").unwrap();
    let w = GaussianRational::from_str("-2/3+5i/7").unwrap();
    x.mul_add_mul_gaussian_rational_prec_val_ref_ref_ref(&y, &z, &w, 0, 10);
}

#[test]
#[should_panic]
fn mul_add_mul_gaussian_rational_prec_ref_ref_ref_ref_fail_1() {
    let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    let y = ComplexFloat::from_str("1.4142136+3.1415927i").unwrap();
    let z = ComplexFloat::from_str("-1.6180340+0.5i").unwrap();
    let w = GaussianRational::from_str("-2/3+5i/7").unwrap();
    x.mul_add_mul_gaussian_rational_prec_ref_ref_ref_ref(&y, &z, &w, 0, 10);
}

#[test]
#[should_panic]
fn mul_add_mul_gaussian_rational_prec_assign_fail_1() {
    let mut x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    let y = ComplexFloat::from_str("1.4142136+3.1415927i").unwrap();
    let z = ComplexFloat::from_str("-1.6180340+0.5i").unwrap();
    let w = GaussianRational::from_str("-2/3+5i/7").unwrap();
    x.mul_add_mul_gaussian_rational_prec_assign(y, z, w, 0, 10);
}

#[test]
#[should_panic]
fn mul_add_mul_gaussian_rational_prec_assign_val_val_ref_fail_1() {
    let mut x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    let y = ComplexFloat::from_str("1.4142136+3.1415927i").unwrap();
    let z = ComplexFloat::from_str("-1.6180340+0.5i").unwrap();
    let w = GaussianRational::from_str("-2/3+5i/7").unwrap();
    x.mul_add_mul_gaussian_rational_prec_assign_val_val_ref(y, z, &w, 0, 10);
}

#[test]
#[should_panic]
fn mul_add_mul_gaussian_rational_prec_assign_val_ref_val_fail_1() {
    let mut x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    let y = ComplexFloat::from_str("1.4142136+3.1415927i").unwrap();
    let z = ComplexFloat::from_str("-1.6180340+0.5i").unwrap();
    let w = GaussianRational::from_str("-2/3+5i/7").unwrap();
    x.mul_add_mul_gaussian_rational_prec_assign_val_ref_val(y, &z, w, 0, 10);
}

#[test]
#[should_panic]
fn mul_add_mul_gaussian_rational_prec_assign_val_ref_ref_fail_1() {
    let mut x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    let y = ComplexFloat::from_str("1.4142136+3.1415927i").unwrap();
    let z = ComplexFloat::from_str("-1.6180340+0.5i").unwrap();
    let w = GaussianRational::from_str("-2/3+5i/7").unwrap();
    x.mul_add_mul_gaussian_rational_prec_assign_val_ref_ref(y, &z, &w, 0, 10);
}

#[test]
#[should_panic]
fn mul_add_mul_gaussian_rational_prec_assign_ref_val_val_fail_1() {
    let mut x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    let y = ComplexFloat::from_str("1.4142136+3.1415927i").unwrap();
    let z = ComplexFloat::from_str("-1.6180340+0.5i").unwrap();
    let w = GaussianRational::from_str("-2/3+5i/7").unwrap();
    x.mul_add_mul_gaussian_rational_prec_assign_ref_val_val(&y, z, w, 0, 10);
}

#[test]
#[should_panic]
fn mul_add_mul_gaussian_rational_prec_assign_ref_val_ref_fail_1() {
    let mut x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    let y = ComplexFloat::from_str("1.4142136+3.1415927i").unwrap();
    let z = ComplexFloat::from_str("-1.6180340+0.5i").unwrap();
    let w = GaussianRational::from_str("-2/3+5i/7").unwrap();
    x.mul_add_mul_gaussian_rational_prec_assign_ref_val_ref(&y, z, &w, 0, 10);
}

#[test]
#[should_panic]
fn mul_add_mul_gaussian_rational_prec_assign_ref_ref_val_fail_1() {
    let mut x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    let y = ComplexFloat::from_str("1.4142136+3.1415927i").unwrap();
    let z = ComplexFloat::from_str("-1.6180340+0.5i").unwrap();
    let w = GaussianRational::from_str("-2/3+5i/7").unwrap();
    x.mul_add_mul_gaussian_rational_prec_assign_ref_ref_val(&y, &z, w, 0, 10);
}

#[test]
#[should_panic]
fn mul_add_mul_gaussian_rational_prec_assign_ref_ref_ref_fail_1() {
    let mut x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    let y = ComplexFloat::from_str("1.4142136+3.1415927i").unwrap();
    let z = ComplexFloat::from_str("-1.6180340+0.5i").unwrap();
    let w = GaussianRational::from_str("-2/3+5i/7").unwrap();
    x.mul_add_mul_gaussian_rational_prec_assign_ref_ref_ref(&y, &z, &w, 0, 10);
}

#[test]
#[should_panic]
fn mul_add_mul_gaussian_rational_prec_fail_2() {
    let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    let y = ComplexFloat::from_str("1.4142136+3.1415927i").unwrap();
    let z = ComplexFloat::from_str("-1.6180340+0.5i").unwrap();
    let w = GaussianRational::from_str("-2/3+5i/7").unwrap();
    x.mul_add_mul_gaussian_rational_prec(y, z, w, 10, 0);
}

#[test]
#[should_panic]
fn mul_add_mul_gaussian_rational_prec_ref_ref_ref_ref_fail_2() {
    let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    let y = ComplexFloat::from_str("1.4142136+3.1415927i").unwrap();
    let z = ComplexFloat::from_str("-1.6180340+0.5i").unwrap();
    let w = GaussianRational::from_str("-2/3+5i/7").unwrap();
    x.mul_add_mul_gaussian_rational_prec_ref_ref_ref_ref(&y, &z, &w, 10, 0);
}

#[test]
#[should_panic]
fn mul_add_mul_gaussian_rational_prec_assign_fail_2() {
    let mut x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    let y = ComplexFloat::from_str("1.4142136+3.1415927i").unwrap();
    let z = ComplexFloat::from_str("-1.6180340+0.5i").unwrap();
    let w = GaussianRational::from_str("-2/3+5i/7").unwrap();
    x.mul_add_mul_gaussian_rational_prec_assign(y, z, w, 10, 0);
}

#[test]
#[should_panic]
fn mul_add_mul_gaussian_rational_prec_assign_ref_ref_ref_fail_2() {
    let mut x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    let y = ComplexFloat::from_str("1.4142136+3.1415927i").unwrap();
    let z = ComplexFloat::from_str("-1.6180340+0.5i").unwrap();
    let w = GaussianRational::from_str("-2/3+5i/7").unwrap();
    x.mul_add_mul_gaussian_rational_prec_assign_ref_ref_ref(&y, &z, &w, 10, 0);
}

#[test]
#[should_panic]
fn mul_add_mul_gaussian_rational_round_fail_1() {
    let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    let y = ComplexFloat::from_str("1.4142136+3.1415927i").unwrap();
    let z = ComplexFloat::from_str("-1.6180340+0.5i").unwrap();
    let w = GaussianRational::from_str("-2/3+5i/7").unwrap();
    x.mul_add_mul_gaussian_rational_round(y, z, w, Exact, Floor);
}

#[test]
#[should_panic]
fn mul_add_mul_gaussian_rational_round_val_val_val_ref_fail_1() {
    let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    let y = ComplexFloat::from_str("1.4142136+3.1415927i").unwrap();
    let z = ComplexFloat::from_str("-1.6180340+0.5i").unwrap();
    let w = GaussianRational::from_str("-2/3+5i/7").unwrap();
    x.mul_add_mul_gaussian_rational_round_val_val_val_ref(y, z, &w, Exact, Floor);
}

#[test]
#[should_panic]
fn mul_add_mul_gaussian_rational_round_val_val_ref_val_fail_1() {
    let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    let y = ComplexFloat::from_str("1.4142136+3.1415927i").unwrap();
    let z = ComplexFloat::from_str("-1.6180340+0.5i").unwrap();
    let w = GaussianRational::from_str("-2/3+5i/7").unwrap();
    x.mul_add_mul_gaussian_rational_round_val_val_ref_val(y, &z, w, Exact, Floor);
}

#[test]
#[should_panic]
fn mul_add_mul_gaussian_rational_round_val_val_ref_ref_fail_1() {
    let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    let y = ComplexFloat::from_str("1.4142136+3.1415927i").unwrap();
    let z = ComplexFloat::from_str("-1.6180340+0.5i").unwrap();
    let w = GaussianRational::from_str("-2/3+5i/7").unwrap();
    x.mul_add_mul_gaussian_rational_round_val_val_ref_ref(y, &z, &w, Exact, Floor);
}

#[test]
#[should_panic]
fn mul_add_mul_gaussian_rational_round_val_ref_val_val_fail_1() {
    let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    let y = ComplexFloat::from_str("1.4142136+3.1415927i").unwrap();
    let z = ComplexFloat::from_str("-1.6180340+0.5i").unwrap();
    let w = GaussianRational::from_str("-2/3+5i/7").unwrap();
    x.mul_add_mul_gaussian_rational_round_val_ref_val_val(&y, z, w, Exact, Floor);
}

#[test]
#[should_panic]
fn mul_add_mul_gaussian_rational_round_val_ref_val_ref_fail_1() {
    let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    let y = ComplexFloat::from_str("1.4142136+3.1415927i").unwrap();
    let z = ComplexFloat::from_str("-1.6180340+0.5i").unwrap();
    let w = GaussianRational::from_str("-2/3+5i/7").unwrap();
    x.mul_add_mul_gaussian_rational_round_val_ref_val_ref(&y, z, &w, Exact, Floor);
}

#[test]
#[should_panic]
fn mul_add_mul_gaussian_rational_round_val_ref_ref_val_fail_1() {
    let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    let y = ComplexFloat::from_str("1.4142136+3.1415927i").unwrap();
    let z = ComplexFloat::from_str("-1.6180340+0.5i").unwrap();
    let w = GaussianRational::from_str("-2/3+5i/7").unwrap();
    x.mul_add_mul_gaussian_rational_round_val_ref_ref_val(&y, &z, w, Exact, Floor);
}

#[test]
#[should_panic]
fn mul_add_mul_gaussian_rational_round_val_ref_ref_ref_fail_1() {
    let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    let y = ComplexFloat::from_str("1.4142136+3.1415927i").unwrap();
    let z = ComplexFloat::from_str("-1.6180340+0.5i").unwrap();
    let w = GaussianRational::from_str("-2/3+5i/7").unwrap();
    x.mul_add_mul_gaussian_rational_round_val_ref_ref_ref(&y, &z, &w, Exact, Floor);
}

#[test]
#[should_panic]
fn mul_add_mul_gaussian_rational_round_ref_ref_ref_ref_fail_1() {
    let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    let y = ComplexFloat::from_str("1.4142136+3.1415927i").unwrap();
    let z = ComplexFloat::from_str("-1.6180340+0.5i").unwrap();
    let w = GaussianRational::from_str("-2/3+5i/7").unwrap();
    x.mul_add_mul_gaussian_rational_round_ref_ref_ref_ref(&y, &z, &w, Exact, Floor);
}

#[test]
#[should_panic]
fn mul_add_mul_gaussian_rational_round_assign_fail_1() {
    let mut x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    let y = ComplexFloat::from_str("1.4142136+3.1415927i").unwrap();
    let z = ComplexFloat::from_str("-1.6180340+0.5i").unwrap();
    let w = GaussianRational::from_str("-2/3+5i/7").unwrap();
    x.mul_add_mul_gaussian_rational_round_assign(y, z, w, Exact, Floor);
}

#[test]
#[should_panic]
fn mul_add_mul_gaussian_rational_round_assign_val_val_ref_fail_1() {
    let mut x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    let y = ComplexFloat::from_str("1.4142136+3.1415927i").unwrap();
    let z = ComplexFloat::from_str("-1.6180340+0.5i").unwrap();
    let w = GaussianRational::from_str("-2/3+5i/7").unwrap();
    x.mul_add_mul_gaussian_rational_round_assign_val_val_ref(y, z, &w, Exact, Floor);
}

#[test]
#[should_panic]
fn mul_add_mul_gaussian_rational_round_assign_val_ref_val_fail_1() {
    let mut x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    let y = ComplexFloat::from_str("1.4142136+3.1415927i").unwrap();
    let z = ComplexFloat::from_str("-1.6180340+0.5i").unwrap();
    let w = GaussianRational::from_str("-2/3+5i/7").unwrap();
    x.mul_add_mul_gaussian_rational_round_assign_val_ref_val(y, &z, w, Exact, Floor);
}

#[test]
#[should_panic]
fn mul_add_mul_gaussian_rational_round_assign_val_ref_ref_fail_1() {
    let mut x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    let y = ComplexFloat::from_str("1.4142136+3.1415927i").unwrap();
    let z = ComplexFloat::from_str("-1.6180340+0.5i").unwrap();
    let w = GaussianRational::from_str("-2/3+5i/7").unwrap();
    x.mul_add_mul_gaussian_rational_round_assign_val_ref_ref(y, &z, &w, Exact, Floor);
}

#[test]
#[should_panic]
fn mul_add_mul_gaussian_rational_round_assign_ref_val_val_fail_1() {
    let mut x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    let y = ComplexFloat::from_str("1.4142136+3.1415927i").unwrap();
    let z = ComplexFloat::from_str("-1.6180340+0.5i").unwrap();
    let w = GaussianRational::from_str("-2/3+5i/7").unwrap();
    x.mul_add_mul_gaussian_rational_round_assign_ref_val_val(&y, z, w, Exact, Floor);
}

#[test]
#[should_panic]
fn mul_add_mul_gaussian_rational_round_assign_ref_val_ref_fail_1() {
    let mut x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    let y = ComplexFloat::from_str("1.4142136+3.1415927i").unwrap();
    let z = ComplexFloat::from_str("-1.6180340+0.5i").unwrap();
    let w = GaussianRational::from_str("-2/3+5i/7").unwrap();
    x.mul_add_mul_gaussian_rational_round_assign_ref_val_ref(&y, z, &w, Exact, Floor);
}

#[test]
#[should_panic]
fn mul_add_mul_gaussian_rational_round_assign_ref_ref_val_fail_1() {
    let mut x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    let y = ComplexFloat::from_str("1.4142136+3.1415927i").unwrap();
    let z = ComplexFloat::from_str("-1.6180340+0.5i").unwrap();
    let w = GaussianRational::from_str("-2/3+5i/7").unwrap();
    x.mul_add_mul_gaussian_rational_round_assign_ref_ref_val(&y, &z, w, Exact, Floor);
}

#[test]
#[should_panic]
fn mul_add_mul_gaussian_rational_round_assign_ref_ref_ref_fail_1() {
    let mut x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    let y = ComplexFloat::from_str("1.4142136+3.1415927i").unwrap();
    let z = ComplexFloat::from_str("-1.6180340+0.5i").unwrap();
    let w = GaussianRational::from_str("-2/3+5i/7").unwrap();
    x.mul_add_mul_gaussian_rational_round_assign_ref_ref_ref(&y, &z, &w, Exact, Floor);
}

#[test]
#[should_panic]
fn mul_add_mul_gaussian_rational_round_fail_2() {
    let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    let y = ComplexFloat::from_str("1.4142136+3.1415927i").unwrap();
    let z = ComplexFloat::from_str("-1.6180340+0.5i").unwrap();
    let w = GaussianRational::from_str("-2/3+5i/7").unwrap();
    x.mul_add_mul_gaussian_rational_round(y, z, w, Floor, Exact);
}

#[test]
#[should_panic]
fn mul_add_mul_gaussian_rational_round_ref_ref_ref_ref_fail_2() {
    let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    let y = ComplexFloat::from_str("1.4142136+3.1415927i").unwrap();
    let z = ComplexFloat::from_str("-1.6180340+0.5i").unwrap();
    let w = GaussianRational::from_str("-2/3+5i/7").unwrap();
    x.mul_add_mul_gaussian_rational_round_ref_ref_ref_ref(&y, &z, &w, Floor, Exact);
}

#[test]
#[should_panic]
fn mul_add_mul_gaussian_rational_round_assign_fail_2() {
    let mut x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    let y = ComplexFloat::from_str("1.4142136+3.1415927i").unwrap();
    let z = ComplexFloat::from_str("-1.6180340+0.5i").unwrap();
    let w = GaussianRational::from_str("-2/3+5i/7").unwrap();
    x.mul_add_mul_gaussian_rational_round_assign(y, z, w, Floor, Exact);
}

#[test]
#[should_panic]
fn mul_add_mul_gaussian_rational_round_assign_ref_ref_ref_fail_2() {
    let mut x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    let y = ComplexFloat::from_str("1.4142136+3.1415927i").unwrap();
    let z = ComplexFloat::from_str("-1.6180340+0.5i").unwrap();
    let w = GaussianRational::from_str("-2/3+5i/7").unwrap();
    x.mul_add_mul_gaussian_rational_round_assign_ref_ref_ref(&y, &z, &w, Floor, Exact);
}

// The exact result, if all the parts are finite.
fn exact_mul_add_mul_gaussian_rational(
    x: &ComplexFloat,
    y: &ComplexFloat,
    z: &ComplexFloat,
    w: &GaussianRational,
) -> Option<GaussianRational> {
    Some(GaussianRational::try_from(x).ok()?.mul_add_mul(
        GaussianRational::try_from(y).ok()?,
        GaussianRational::try_from(z).ok()?,
        w,
    ))
}

#[allow(clippy::needless_pass_by_value)]
fn mul_add_mul_gaussian_rational_prec_round_helper(
    (x, y, z, w, prec_re, prec_im, rm_re, rm_im): (
        ComplexFloat,
        ComplexFloat,
        ComplexFloat,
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
        ComparableComplexFloatRef(&z_alt),
        ComparableComplexFloatRef(&r)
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
        ComparableComplexFloatRef(&z_alt),
        ComparableComplexFloatRef(&r)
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
        ComparableComplexFloatRef(&z_alt),
        ComparableComplexFloatRef(&r)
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
        ComparableComplexFloatRef(&z_alt),
        ComparableComplexFloatRef(&r)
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
        ComparableComplexFloatRef(&z_alt),
        ComparableComplexFloatRef(&r)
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
        ComparableComplexFloatRef(&z_alt),
        ComparableComplexFloatRef(&r)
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
        ComparableComplexFloatRef(&z_alt),
        ComparableComplexFloatRef(&r)
    );
    assert_eq!(o_re_alt, o_re);
    assert_eq!(o_im_alt, o_im);
    let (z_alt, o_re_alt, o_im_alt) = x
        .clone()
        .mul_add_mul_gaussian_rational_prec_round_val_ref_ref_ref(
            &y, &z, &w, prec_re, prec_im, rm_re, rm_im,
        );
    assert_eq!(
        ComparableComplexFloatRef(&z_alt),
        ComparableComplexFloatRef(&r)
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
        ComparableComplexFloatRef(&r_alt),
        ComparableComplexFloatRef(&r)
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
        ComparableComplexFloatRef(&r_alt),
        ComparableComplexFloatRef(&r)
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
        ComparableComplexFloatRef(&r_alt),
        ComparableComplexFloatRef(&r)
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
        ComparableComplexFloatRef(&r_alt),
        ComparableComplexFloatRef(&r)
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
        ComparableComplexFloatRef(&r_alt),
        ComparableComplexFloatRef(&r)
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
        ComparableComplexFloatRef(&r_alt),
        ComparableComplexFloatRef(&r)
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
        ComparableComplexFloatRef(&r_alt),
        ComparableComplexFloatRef(&r)
    );
    assert_eq!(o_re_alt, o_re);
    assert_eq!(o_im_alt, o_im);
    let mut r_alt = x.clone();
    let (o_re_alt, o_im_alt) = r_alt.mul_add_mul_gaussian_rational_prec_round_assign_ref_ref_ref(
        &y, &z, &w, prec_re, prec_im, rm_re, rm_im,
    );
    assert_eq!(
        ComparableComplexFloatRef(&r_alt),
        ComparableComplexFloatRef(&r)
    );
    assert_eq!(o_re_alt, o_re);
    assert_eq!(o_im_alt, o_im);
    // - rounding the exact result gives the same value, except for the signs of zeros
    if let Some(exact) = exact_mul_add_mul_gaussian_rational(&x, &y, &z, &w) {
        let (z_alt, o_re_alt, o_im_alt) =
            ComplexFloat::from_gaussian_rational_prec_round(exact, prec_re, prec_im, rm_re, rm_im);
        assert_eq!(z_alt, r);
        assert_eq!(o_re_alt, o_re);
        assert_eq!(o_im_alt, o_im);
    }
    // - agrees with `ComplexBigExponentFloat`, except for the signs of zeros
    let (z_alt, o_re_alt, o_im_alt) = ComplexBigExponentFloat::from(&x)
        .mul_add_mul_gaussian_rational_prec_round(
            ComplexBigExponentFloat::from(&y),
            ComplexBigExponentFloat::from(&z),
            w.clone(),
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
    // - the same as using the negative of z with the opposite operation
    let (z_alt, o_re_alt, o_im_alt) = x.mul_sub_mul_gaussian_rational_prec_round_ref_ref_ref_ref(
        &y, &-&z, &w, prec_re, prec_im, rm_re, rm_im,
    );
    assert_eq!(
        ComparableComplexFloatRef(&z_alt),
        ComparableComplexFloatRef(&r)
    );
    assert_eq!(o_re_alt, o_re);
    assert_eq!(o_im_alt, o_im);
    // - if w is a `ComplexFloat`, it can be converted first
    if let Ok(w) = ComplexFloat::try_from(&w) {
        let (z_alt, o_re_alt, o_im_alt) =
            x.mul_add_mul_prec_round_ref_ref_ref_ref(&y, &z, &w, prec_re, prec_im, rm_re, rm_im);
        assert_eq!(
            ComparableComplexFloatRef(&z_alt),
            ComparableComplexFloatRef(&r)
        );
        assert_eq!(o_re_alt, o_re);
        assert_eq!(o_im_alt, o_im);
    }
}

#[test]
fn mul_add_mul_gaussian_rational_prec_round_properties() {
    complex_float_triple_gaussian_rational_part_precs_and_rms_gen_var_1()
        .test_properties(mul_add_mul_gaussian_rational_prec_round_helper);
}

#[allow(clippy::needless_pass_by_value)]
fn mul_add_mul_gaussian_rational_prec_helper(
    (x, y, z, w, prec_re, prec_im): (
        ComplexFloat,
        ComplexFloat,
        ComplexFloat,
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
        ComparableComplexFloatRef(&z_alt),
        ComparableComplexFloatRef(&r)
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
        ComparableComplexFloatRef(&z_alt),
        ComparableComplexFloatRef(&r)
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
        ComparableComplexFloatRef(&z_alt),
        ComparableComplexFloatRef(&r)
    );
    assert_eq!(o_re_alt, o_re);
    assert_eq!(o_im_alt, o_im);
    let (z_alt, o_re_alt, o_im_alt) = x
        .clone()
        .mul_add_mul_gaussian_rational_prec_val_val_ref_ref(y.clone(), &z, &w, prec_re, prec_im);
    assert_eq!(
        ComparableComplexFloatRef(&z_alt),
        ComparableComplexFloatRef(&r)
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
        ComparableComplexFloatRef(&z_alt),
        ComparableComplexFloatRef(&r)
    );
    assert_eq!(o_re_alt, o_re);
    assert_eq!(o_im_alt, o_im);
    let (z_alt, o_re_alt, o_im_alt) = x
        .clone()
        .mul_add_mul_gaussian_rational_prec_val_ref_val_ref(&y, z.clone(), &w, prec_re, prec_im);
    assert_eq!(
        ComparableComplexFloatRef(&z_alt),
        ComparableComplexFloatRef(&r)
    );
    assert_eq!(o_re_alt, o_re);
    assert_eq!(o_im_alt, o_im);
    let (z_alt, o_re_alt, o_im_alt) = x
        .clone()
        .mul_add_mul_gaussian_rational_prec_val_ref_ref_val(&y, &z, w.clone(), prec_re, prec_im);
    assert_eq!(
        ComparableComplexFloatRef(&z_alt),
        ComparableComplexFloatRef(&r)
    );
    assert_eq!(o_re_alt, o_re);
    assert_eq!(o_im_alt, o_im);
    let (z_alt, o_re_alt, o_im_alt) = x
        .clone()
        .mul_add_mul_gaussian_rational_prec_val_ref_ref_ref(&y, &z, &w, prec_re, prec_im);
    assert_eq!(
        ComparableComplexFloatRef(&z_alt),
        ComparableComplexFloatRef(&r)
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
        ComparableComplexFloatRef(&r_alt),
        ComparableComplexFloatRef(&r)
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
        ComparableComplexFloatRef(&r_alt),
        ComparableComplexFloatRef(&r)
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
        ComparableComplexFloatRef(&r_alt),
        ComparableComplexFloatRef(&r)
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
        ComparableComplexFloatRef(&r_alt),
        ComparableComplexFloatRef(&r)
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
        ComparableComplexFloatRef(&r_alt),
        ComparableComplexFloatRef(&r)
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
        ComparableComplexFloatRef(&r_alt),
        ComparableComplexFloatRef(&r)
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
        ComparableComplexFloatRef(&r_alt),
        ComparableComplexFloatRef(&r)
    );
    assert_eq!(o_re_alt, o_re);
    assert_eq!(o_im_alt, o_im);
    let mut r_alt = x.clone();
    let (o_re_alt, o_im_alt) =
        r_alt.mul_add_mul_gaussian_rational_prec_assign_ref_ref_ref(&y, &z, &w, prec_re, prec_im);
    assert_eq!(
        ComparableComplexFloatRef(&r_alt),
        ComparableComplexFloatRef(&r)
    );
    assert_eq!(o_re_alt, o_re);
    assert_eq!(o_im_alt, o_im);
    let (z_alt, o_re_alt, o_im_alt) = x.mul_add_mul_gaussian_rational_prec_round_ref_ref_ref_ref(
        &y, &z, &w, prec_re, prec_im, Nearest, Nearest,
    );
    assert_eq!(
        ComparableComplexFloatRef(&z_alt),
        ComparableComplexFloatRef(&r)
    );
    assert_eq!(o_re_alt, o_re);
    assert_eq!(o_im_alt, o_im);
    // - rounding the exact result gives the same value, except for the signs of zeros
    if let Some(exact) = exact_mul_add_mul_gaussian_rational(&x, &y, &z, &w) {
        let (z_alt, o_re_alt, o_im_alt) = ComplexFloat::from_gaussian_rational_prec_round(
            exact, prec_re, prec_im, Nearest, Nearest,
        );
        assert_eq!(z_alt, r);
        assert_eq!(o_re_alt, o_re);
        assert_eq!(o_im_alt, o_im);
    }
    // - agrees with `ComplexBigExponentFloat`, except for the signs of zeros
    let (z_alt, o_re_alt, o_im_alt) = ComplexBigExponentFloat::from(&x)
        .mul_add_mul_gaussian_rational_prec_round(
            ComplexBigExponentFloat::from(&y),
            ComplexBigExponentFloat::from(&z),
            w.clone(),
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
    // - the same as using the negative of z with the opposite operation
    let (z_alt, o_re_alt, o_im_alt) =
        x.mul_sub_mul_gaussian_rational_prec_ref_ref_ref_ref(&y, &-&z, &w, prec_re, prec_im);
    assert_eq!(
        ComparableComplexFloatRef(&z_alt),
        ComparableComplexFloatRef(&r)
    );
    assert_eq!(o_re_alt, o_re);
    assert_eq!(o_im_alt, o_im);
}

#[test]
fn mul_add_mul_gaussian_rational_prec_properties() {
    complex_float_triple_gaussian_rational_part_precs_gen()
        .test_properties(mul_add_mul_gaussian_rational_prec_helper);
}

#[allow(clippy::needless_pass_by_value)]
fn mul_add_mul_gaussian_rational_round_helper(
    (x, y, z, w, rm_re, rm_im): (
        ComplexFloat,
        ComplexFloat,
        ComplexFloat,
        GaussianRational,
        RoundingMode,
        RoundingMode,
    ),
) {
    let (r, o_re, o_im) =
        x.mul_add_mul_gaussian_rational_round_ref_ref_ref_ref(&y, &z, &w, rm_re, rm_im);
    assert!(r.is_valid());
    let (z_alt, o_re_alt, o_im_alt) = x.clone().mul_add_mul_gaussian_rational_round(
        y.clone(),
        z.clone(),
        w.clone(),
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
        .mul_add_mul_gaussian_rational_round_val_val_val_ref(
            y.clone(),
            z.clone(),
            &w,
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
        .mul_add_mul_gaussian_rational_round_val_val_ref_val(
            y.clone(),
            &z,
            w.clone(),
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
        .mul_add_mul_gaussian_rational_round_val_val_ref_ref(y.clone(), &z, &w, rm_re, rm_im);
    assert_eq!(
        ComparableComplexFloatRef(&z_alt),
        ComparableComplexFloatRef(&r)
    );
    assert_eq!(o_re_alt, o_re);
    assert_eq!(o_im_alt, o_im);
    let (z_alt, o_re_alt, o_im_alt) = x
        .clone()
        .mul_add_mul_gaussian_rational_round_val_ref_val_val(
            &y,
            z.clone(),
            w.clone(),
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
        .mul_add_mul_gaussian_rational_round_val_ref_val_ref(&y, z.clone(), &w, rm_re, rm_im);
    assert_eq!(
        ComparableComplexFloatRef(&z_alt),
        ComparableComplexFloatRef(&r)
    );
    assert_eq!(o_re_alt, o_re);
    assert_eq!(o_im_alt, o_im);
    let (z_alt, o_re_alt, o_im_alt) = x
        .clone()
        .mul_add_mul_gaussian_rational_round_val_ref_ref_val(&y, &z, w.clone(), rm_re, rm_im);
    assert_eq!(
        ComparableComplexFloatRef(&z_alt),
        ComparableComplexFloatRef(&r)
    );
    assert_eq!(o_re_alt, o_re);
    assert_eq!(o_im_alt, o_im);
    let (z_alt, o_re_alt, o_im_alt) = x
        .clone()
        .mul_add_mul_gaussian_rational_round_val_ref_ref_ref(&y, &z, &w, rm_re, rm_im);
    assert_eq!(
        ComparableComplexFloatRef(&z_alt),
        ComparableComplexFloatRef(&r)
    );
    assert_eq!(o_re_alt, o_re);
    assert_eq!(o_im_alt, o_im);
    let mut r_alt = x.clone();
    let (o_re_alt, o_im_alt) = r_alt.mul_add_mul_gaussian_rational_round_assign(
        y.clone(),
        z.clone(),
        w.clone(),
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
    let (o_re_alt, o_im_alt) = r_alt.mul_add_mul_gaussian_rational_round_assign_val_val_ref(
        y.clone(),
        z.clone(),
        &w,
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
    let (o_re_alt, o_im_alt) = r_alt.mul_add_mul_gaussian_rational_round_assign_val_ref_val(
        y.clone(),
        &z,
        w.clone(),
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
    let (o_re_alt, o_im_alt) = r_alt.mul_add_mul_gaussian_rational_round_assign_val_ref_ref(
        y.clone(),
        &z,
        &w,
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
    let (o_re_alt, o_im_alt) = r_alt.mul_add_mul_gaussian_rational_round_assign_ref_val_val(
        &y,
        z.clone(),
        w.clone(),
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
    let (o_re_alt, o_im_alt) = r_alt.mul_add_mul_gaussian_rational_round_assign_ref_val_ref(
        &y,
        z.clone(),
        &w,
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
    let (o_re_alt, o_im_alt) = r_alt.mul_add_mul_gaussian_rational_round_assign_ref_ref_val(
        &y,
        &z,
        w.clone(),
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
        r_alt.mul_add_mul_gaussian_rational_round_assign_ref_ref_ref(&y, &z, &w, rm_re, rm_im);
    assert_eq!(
        ComparableComplexFloatRef(&r_alt),
        ComparableComplexFloatRef(&r)
    );
    assert_eq!(o_re_alt, o_re);
    assert_eq!(o_im_alt, o_im);
    let prec = [&x, &y, &z]
        .into_iter()
        .map(|t| max(t.real.significant_bits(), t.imaginary.significant_bits()))
        .max()
        .unwrap_or(1);
    let (z_alt, o_re_alt, o_im_alt) = x.mul_add_mul_gaussian_rational_prec_round_ref_ref_ref_ref(
        &y, &z, &w, prec, prec, rm_re, rm_im,
    );
    assert_eq!(
        ComparableComplexFloatRef(&z_alt),
        ComparableComplexFloatRef(&r)
    );
    assert_eq!(o_re_alt, o_re);
    assert_eq!(o_im_alt, o_im);
    // - rounding the exact result gives the same value, except for the signs of zeros
    if let Some(exact) = exact_mul_add_mul_gaussian_rational(&x, &y, &z, &w) {
        let (z_alt, o_re_alt, o_im_alt) =
            ComplexFloat::from_gaussian_rational_prec_round(exact, prec, prec, rm_re, rm_im);
        assert_eq!(z_alt, r);
        assert_eq!(o_re_alt, o_re);
        assert_eq!(o_im_alt, o_im);
    }
    // - agrees with `ComplexBigExponentFloat`, except for the signs of zeros
    let (z_alt, o_re_alt, o_im_alt) = ComplexBigExponentFloat::from(&x)
        .mul_add_mul_gaussian_rational_prec_round(
            ComplexBigExponentFloat::from(&y),
            ComplexBigExponentFloat::from(&z),
            w.clone(),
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
    // - the same as using the negative of z with the opposite operation
    let (z_alt, o_re_alt, o_im_alt) =
        x.mul_sub_mul_gaussian_rational_round_ref_ref_ref_ref(&y, &-&z, &w, rm_re, rm_im);
    assert_eq!(
        ComparableComplexFloatRef(&z_alt),
        ComparableComplexFloatRef(&r)
    );
    assert_eq!(o_re_alt, o_re);
    assert_eq!(o_im_alt, o_im);
}

#[test]
fn mul_add_mul_gaussian_rational_round_properties() {
    complex_float_triple_gaussian_rational_rms_gen_var_1()
        .test_properties(mul_add_mul_gaussian_rational_round_helper);
}

#[test]
fn test_mul_add_mul_gaussian_rational() {
    let test = |x, y, z, w, out: &str| {
        let x = ComplexFloat::from_str(x).unwrap();
        let y = ComplexFloat::from_str(y).unwrap();
        let z = ComplexFloat::from_str(z).unwrap();
        let w = GaussianRational::from_str(w).unwrap();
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
        "-2/3+5i/7",
        "9.732685328#27-4.286105454#27i",
    );
    test("0.0", "0.0", "0.0", "0", "0.0");
    test("-0.0", "1.0", "-0.0", "1", "-0.0");
    test("-0.0", "1.0", "-0.0", "0", "-0.0");
    test("0.0", "1.0", "-0.0", "1-i", "0.0");
    test("1.0+2.0i", "3.0+4.0i", "-1.0-2.0i", "3+4i", "0.0");
    test("1.0+2.0i", "3.0+4.0i", "1.0+2.0i", "3+4i", "-8.0#2+16.0#2i");
    test("1.0", "1.0+1.0i", "3.0", "1/3+i/3", "2.0#2+2.0#2i");
    test("1.0", "1.0+1.0i", "-3.0", "1/3+i/3", "0.0");
    test("1.0+2.0i", "3.0+4.0i", "5.0", "1/3-2i/7", "-3.5#3+8.0#3i");
    test("Infinity", "1.0+1.0i", "1.0", "1/3", "Infinity+Infinity*i");
    test("Infinity", "1.0+1.0i", "-Infinity", "1/3+i", "NaN+NaN*i");
    test(
        "Infinity",
        "1.0+1.0i",
        "Infinity",
        "1/3+i",
        "Infinity+Infinity*i",
    );
    test("Infinity", "1.0", "1.0", "1", "Infinity+NaN*i");
    test("1.0", "1.0", "Infinity", "1/3", "Infinity+NaN*i");
    test("NaN", "1.0", "1.0", "1/3", "NaN+NaN*i");
    test("1.0", "1.0", "1.0+NaN*i", "1/3", "NaN+NaN*i");
    test("1.0e-30", "1.0", "1.0+1.0i", "1/3", "0.3320#7+0.3320#7i");
    test("1.0", "1.0", "1.0e-30", "1/3+i/7", "1.000#7+1.433e-31#7i");
    test(
        "0.0",
        "0.33333333-2.7182818i",
        "1.4142136+3.1415927i",
        "-2/3+5i/7",
        "-3.186803848#27-1.084242567#27i",
    );
    test(
        "0.33333333-2.7182818i",
        "1.4142136+3.1415927i",
        "0.0",
        "-2/3+5i/7",
        "9.011138797#27-2.797033548#27i",
    );
    test(
        "0.33333333-2.7182818i",
        "1.4142136+3.1415927i",
        "-1.6180340+0.5i",
        "0",
        "9.011138797#27-2.797033548#27i",
    );
    test(
        "0.33333333-2.7182818i",
        "1.0",
        "1.4142136+3.1415927i",
        "i/3",
        "-0.7138642445#27-2.246877283#27i",
    );
    test(
        "0.33333333-2.7182818i",
        "0.33333333-2.7182818i",
        "1.4142136+3.1415927i",
        "22/7",
        "-2.833273560#27+8.061389208#27i",
    );
}

#[test]
fn mul_add_mul_gaussian_rational_properties() {
    complex_float_triple_gaussian_rational_quadruple_gen().test_properties(|(x, y, z, w)| {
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
                &x.mul_add_mul_gaussian_rational_round_ref_ref_ref_ref(
                    &y, &z, &w, Nearest, Nearest
                )
                .0
            ),
            ComparableComplexFloatRef(&r)
        );
    });
}

#[test]
fn mul_add_mul_gaussian_rational_extreme() {
    let test = |x, y, z, w, rm_re, rm_im, out: &str, o_re_out: Ordering, o_im_out: Ordering| {
        let x = ComplexFloat::from_string_base(16, x).unwrap();
        let y = ComplexFloat::from_string_base(16, y).unwrap();
        let z = ComplexFloat::from_string_base(16, z).unwrap();
        let w = GaussianRational::from_str(w).unwrap();
        let (r, o_re, o_im) =
            x.mul_add_mul_gaussian_rational_prec_round(y, z, w, 10, 5, rm_re, rm_im);
        assert!(r.is_valid());
        assert_eq!(ComparableComplexFloatRef(&r).to_string_base(16), out);
        assert_eq!(o_re, o_re_out);
        assert_eq!(o_im, o_im_out);
    };
    test(
        "7.0E+268435455",
        "2.0",
        "-7.0E+268435455",
        "1",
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
        "1",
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
        "1",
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
        "1",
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
        "1",
        Nearest,
        Nearest,
        "7.00E+268435455",
        Equal,
        Equal,
    );
    test(
        "7.0E+268435455",
        "2.0",
        "-7.0E+268435455",
        "4/3+i/3",
        Floor,
        Ceiling,
        "4.aaE+268435455-2.4E+268435455i",
        Less,
        Greater,
    );
    test(
        "7.0E+268435455",
        "2.0",
        "-7.0E+268435455",
        "4/3+i/3",
        Ceiling,
        Floor,
        "4.acE+268435455-2.6E+268435455i",
        Greater,
        Less,
    );
    test(
        "7.0E+268435455",
        "2.0",
        "-7.0E+268435455",
        "4/3+i/3",
        Down,
        Up,
        "4.aaE+268435455-2.6E+268435455i",
        Less,
        Less,
    );
    test(
        "7.0E+268435455",
        "2.0",
        "-7.0E+268435455",
        "4/3+i/3",
        Up,
        Down,
        "4.acE+268435455-2.4E+268435455i",
        Greater,
        Greater,
    );
    test(
        "7.0E+268435455",
        "2.0",
        "-7.0E+268435455",
        "4/3+i/3",
        Nearest,
        Nearest,
        "4.aaE+268435455-2.6E+268435455i",
        Less,
        Less,
    );
    test(
        "7.0E+268435455+7.0E+268435455i",
        "1.0",
        "7.0E+268435455",
        "1/3-i/3",
        Floor,
        Ceiling,
        "7.feE+268435455+4.cE+268435455i",
        Less,
        Greater,
    );
    test(
        "7.0E+268435455+7.0E+268435455i",
        "1.0",
        "7.0E+268435455",
        "1/3-i/3",
        Ceiling,
        Floor,
        "Infinity+4.8E+268435455i",
        Greater,
        Less,
    );
    test(
        "7.0E+268435455+7.0E+268435455i",
        "1.0",
        "7.0E+268435455",
        "1/3-i/3",
        Down,
        Up,
        "7.feE+268435455+4.cE+268435455i",
        Less,
        Greater,
    );
    test(
        "7.0E+268435455+7.0E+268435455i",
        "1.0",
        "7.0E+268435455",
        "1/3-i/3",
        Up,
        Down,
        "Infinity+4.8E+268435455i",
        Greater,
        Less,
    );
    test(
        "7.0E+268435455+7.0E+268435455i",
        "1.0",
        "7.0E+268435455",
        "1/3-i/3",
        Nearest,
        Nearest,
        "Infinity+4.cE+268435455i",
        Greater,
        Greater,
    );
    test(
        "1.0E-268435456",
        "0.4",
        "1.0E-268435456",
        "2/5-4i/5",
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
        "2/5-4i/5",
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
        "2/5-4i/5",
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
        "2/5-4i/5",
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
        "2/5-4i/5",
        Nearest,
        Nearest,
        "1.000E-268435456-1.0E-268435456i",
        Greater,
        Less,
    );
    test(
        "1.0E-200000000",
        "1.0E-200000000",
        "1.0E-200000000",
        "1/3+i/3",
        Floor,
        Ceiling,
        "5.54E-200000001+5.8E-200000001i",
        Less,
        Greater,
    );
    test(
        "1.0E-200000000",
        "1.0E-200000000",
        "1.0E-200000000",
        "1/3+i/3",
        Ceiling,
        Floor,
        "5.56E-200000001+5.4E-200000001i",
        Greater,
        Less,
    );
    test(
        "1.0E-200000000",
        "1.0E-200000000",
        "1.0E-200000000",
        "1/3+i/3",
        Down,
        Up,
        "5.54E-200000001+5.8E-200000001i",
        Less,
        Greater,
    );
    test(
        "1.0E-200000000",
        "1.0E-200000000",
        "1.0E-200000000",
        "1/3+i/3",
        Up,
        Down,
        "5.56E-200000001+5.4E-200000001i",
        Greater,
        Less,
    );
    test(
        "1.0E-200000000",
        "1.0E-200000000",
        "1.0E-200000000",
        "1/3+i/3",
        Nearest,
        Nearest,
        "5.56E-200000001+5.4E-200000001i",
        Greater,
        Less,
    );
    test(
        "1.0E+200000000",
        "1.0E+200000000",
        "1.0E+200000000",
        "1/3",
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
        "1/3",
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
        "1/3",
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
        "1/3",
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
        "1/3",
        Nearest,
        Nearest,
        "Infinity",
        Greater,
        Equal,
    );
    test(
        "1.0E+200000000",
        "1.0E-200000000",
        "1.0E+200000000",
        "1/3+i/7",
        Floor,
        Ceiling,
        "5.54E+199999999+2.6E+199999999i",
        Less,
        Greater,
    );
    test(
        "1.0E+200000000",
        "1.0E-200000000",
        "1.0E+200000000",
        "1/3+i/7",
        Ceiling,
        Floor,
        "5.56E+199999999+2.4E+199999999i",
        Greater,
        Less,
    );
    test(
        "1.0E+200000000",
        "1.0E-200000000",
        "1.0E+200000000",
        "1/3+i/7",
        Down,
        Up,
        "5.54E+199999999+2.6E+199999999i",
        Less,
        Greater,
    );
    test(
        "1.0E+200000000",
        "1.0E-200000000",
        "1.0E+200000000",
        "1/3+i/7",
        Up,
        Down,
        "5.56E+199999999+2.4E+199999999i",
        Greater,
        Less,
    );
    test(
        "1.0E+200000000",
        "1.0E-200000000",
        "1.0E+200000000",
        "1/3+i/7",
        Nearest,
        Nearest,
        "5.56E+199999999+2.4E+199999999i",
        Greater,
        Less,
    );
    test(
        "1.0E-268435456",
        "0.4",
        "1.0E-268435456",
        "1/4+i/2",
        Floor,
        Ceiling,
        "1.0E-268435456i",
        Less,
        Greater,
    );
    test(
        "1.0E-268435456",
        "0.4",
        "1.0E-268435456",
        "1/4+i/2",
        Ceiling,
        Floor,
        "1.000E-268435456",
        Greater,
        Less,
    );
    test(
        "1.0E-268435456",
        "0.4",
        "1.0E-268435456",
        "1/4+i/2",
        Down,
        Up,
        "1.0E-268435456i",
        Less,
        Greater,
    );
    test(
        "1.0E-268435456",
        "0.4",
        "1.0E-268435456",
        "1/4+i/2",
        Up,
        Down,
        "1.000E-268435456",
        Greater,
        Less,
    );
    test(
        "1.0E-268435456",
        "0.4",
        "1.0E-268435456",
        "1/4+i/2",
        Nearest,
        Nearest,
        "0.0",
        Less,
        Less,
    );
    test(
        "1.0E-268435456",
        "0.4",
        "1.0E-268435456",
        "100000001/400000001+i/2",
        Floor,
        Ceiling,
        "1.0E-268435456i",
        Less,
        Greater,
    );
    test(
        "1.0E-268435456",
        "0.4",
        "1.0E-268435456",
        "100000001/400000001+i/2",
        Ceiling,
        Floor,
        "1.000E-268435456",
        Greater,
        Less,
    );
    test(
        "1.0E-268435456",
        "0.4",
        "1.0E-268435456",
        "100000001/400000001+i/2",
        Down,
        Up,
        "1.0E-268435456i",
        Less,
        Greater,
    );
    test(
        "1.0E-268435456",
        "0.4",
        "1.0E-268435456",
        "100000001/400000001+i/2",
        Up,
        Down,
        "1.000E-268435456",
        Greater,
        Less,
    );
    test(
        "1.0E-268435456",
        "0.4",
        "1.0E-268435456",
        "100000001/400000001+i/2",
        Nearest,
        Nearest,
        "1.000E-268435456",
        Greater,
        Less,
    );
    test(
        "1.0E-268435456",
        "0.4",
        "1.0E-268435456",
        "100000000/400000001+i/2",
        Floor,
        Ceiling,
        "1.0E-268435456i",
        Less,
        Greater,
    );
    test(
        "1.0E-268435456",
        "0.4",
        "1.0E-268435456",
        "100000000/400000001+i/2",
        Ceiling,
        Floor,
        "1.000E-268435456",
        Greater,
        Less,
    );
    test(
        "1.0E-268435456",
        "0.4",
        "1.0E-268435456",
        "100000000/400000001+i/2",
        Down,
        Up,
        "1.0E-268435456i",
        Less,
        Greater,
    );
    test(
        "1.0E-268435456",
        "0.4",
        "1.0E-268435456",
        "100000000/400000001+i/2",
        Up,
        Down,
        "1.000E-268435456",
        Greater,
        Less,
    );
    test(
        "1.0E-268435456",
        "0.4",
        "1.0E-268435456",
        "100000000/400000001+i/2",
        Nearest,
        Nearest,
        "0.0",
        Less,
        Less,
    );
}
