// Copyright © 2027 Mikhail Hogrefe
//
// This file is part of Malachite.
//
// Malachite is free software: you can redistribute it and/or modify it under the terms of the GNU
// Lesser General Public License (LGPL) as published by the Free Software Foundation; either version
// 3 of the License, or (at your option) any later version. See <https://www.gnu.org/licenses/>.

use core::str::FromStr;
use malachite_base::num::arithmetic::traits::{SubMul, SubMulAssign};
use malachite_base::num::conversion::traits::{FromStringBase, ToStringBase};
use malachite_base::num::logic::traits::SignificantBits;
use malachite_base::oracle_row;
use malachite_base::rounding_modes::RoundingMode::{self, *};
use malachite_float::complex_big_exponent_float::ComparableComplexBigExponentFloatRef;
use malachite_float::test_util::generators::{
    complex_float_pair_gaussian_rational_part_precs_and_rms_gen_var_2,
    complex_float_pair_gaussian_rational_part_precs_gen,
    complex_float_pair_gaussian_rational_rms_gen_var_2,
    complex_float_pair_gaussian_rational_triple_gen,
};
use malachite_float::{ComparableComplexFloatRef, ComplexBigExponentFloat, ComplexFloat};
use malachite_q::gaussian_rational::GaussianRational;
use std::cmp::Ordering::{self, *};
use std::cmp::max;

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
        let x = ComplexFloat::from_str(x).unwrap();
        let y = ComplexFloat::from_str(y).unwrap();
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
            assert_eq!(ComparableComplexFloatRef(&w).to_string(), out);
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
        assert_eq!(ComparableComplexFloatRef(&w).to_string(), out);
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
        assert_eq!(ComparableComplexFloatRef(&w).to_string(), out);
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
        assert_eq!(ComparableComplexFloatRef(&w).to_string(), out);
        assert_eq!(o_re, o_re_out);
        assert_eq!(o_im, o_im_out);
        let mut w = x.clone();
        let (o_re, o_im) = w.sub_mul_gaussian_rational_prec_round_assign_ref_ref(
            &y, &z, prec_re, prec_im, rm_re, rm_im,
        );
        assert!(w.is_valid());
        assert_eq!(ComparableComplexFloatRef(&w).to_string(), out);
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
        "2.0#1-1.0#1i",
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
        "4.0#1-2.0#1i",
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
        "2.0#1-2.0#1i",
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
        "4.0#1-1.0#1i",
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
        "4.0#1-2.0#1i",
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
        "2.0#1-1.6340392345473879859561011904754#100i",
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
        "4.0#1-1.6340392345473879859561011904769#100i",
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
        "2.0#1-1.6340392345473879859561011904769#100i",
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
        "4.0#1-1.6340392345473879859561011904754#100i",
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
        "4.0#1-1.6340392345473879859561011904769#100i",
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
        "3.5201371872708910987490699404738#100-1.0#1i",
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
        "3.5201371872708910987490699404769#100-2.0#1i",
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
        "3.5201371872708910987490699404738#100-2.0#1i",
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
        "3.5201371872708910987490699404769#100-1.0#1i",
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
        "3.5201371872708910987490699404769#100-2.0#1i",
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
        "3.5201340#20-1.6340392345473880#53i",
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
        "3.5201378#20-1.6340392345473882#53i",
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
        "3.5201340#20-1.6340392345473882#53i",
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
        "3.5201378#20-1.6340392345473880#53i",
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
        "3.5201378#20-1.6340392345473880#53i",
        Greater,
        Greater,
    );
    test(
        "0.0", "0.0", "0", 10, 5, Nearest, Floor, "-0.0i", Equal, Equal,
    );
    test(
        "-0.0-0.0i",
        "0.0",
        "1",
        10,
        5,
        Nearest,
        Floor,
        "-0.0i",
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
        "-0.0i",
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
        "-0.0i",
        Equal,
        Equal,
    );
    test(
        "0.0", "-0.0", "1-i", 10, 5, Nearest, Floor, "-0.0i", Equal, Equal,
    );
    test(
        "-5.0+10.0i",
        "1.0+2.0i",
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
        "5.0-10.0i",
        "1.0+2.0i",
        "3+4i",
        10,
        5,
        Nearest,
        Floor,
        "10.000#10-20.0#5i",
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
        "-1.00#5i",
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
        "-2.0000#10-2.00#5i",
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
        "Infinity-0.344#5i",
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
        "NaN", "1.0", "1", 10, 5, Nearest, Floor, "NaN-0.0i", Equal, Equal,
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
        "-0.33350#10-0.344#5i",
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
        "1.0000#10+1.42e-31#5i",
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
        "1.0003e30#10+0.328#5i",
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
        "-0.14160#10+8.50#5i",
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
        "0.33350#10-2.75#5i",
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
        "0.33350#10-2.75#5i",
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
        "0.33350#10-2.75#5i",
        Greater,
        Less,
    );
    test(
        "0.0", "0.0", "0", 10, 5, Floor, Nearest, "-0.0", Equal, Equal,
    );
    test(
        "-0.0-0.0i",
        "0.0",
        "1",
        10,
        5,
        Floor,
        Nearest,
        "-0.0-0.0i",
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
        "-0.0-0.0i",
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
        "-0.0",
        Equal,
        Equal,
    );
    test(
        "0.0", "-0.0", "1-i", 10, 5, Floor, Nearest, "-0.0", Equal, Equal,
    );
    test(
        "-5.0+10.0i",
        "1.0+2.0i",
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
        "5.0-10.0i",
        "1.0+2.0i",
        "3+4i",
        10,
        5,
        Floor,
        Nearest,
        "10.000#10-20.0#5i",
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
        "-0.0-1.00#5i",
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
        "-2.0000#10-2.00#5i",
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
        "Infinity-0.328#5i",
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
        "-0.33350#10-0.328#5i",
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
        "0.99902#10+1.42e-31#5i",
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
        "1.0003e30#10+0.328#5i",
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
        "-0.14160#10+8.50#5i",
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
        "0.33301#10-2.75#5i",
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
        "0.33301#10-2.75#5i",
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
        "0.33301#10-2.75#5i",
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
        "6.0#3-10.0#4i",
        Equal,
        Equal,
    );
    test(
        "1.0",
        "3.0+6.0i",
        "-1/3+i/3",
        3,
        4,
        Exact,
        Exact,
        "4.0#3+1.00#4i",
        Equal,
        Equal,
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
        let x = ComplexFloat::from_str(x).unwrap();
        let y = ComplexFloat::from_str(y).unwrap();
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
            assert_eq!(ComparableComplexFloatRef(&w).to_string(), out);
            assert_eq!(o_re, o_re_out);
            assert_eq!(o_im, o_im_out);
        }
        let mut w = x.clone();
        let (o_re, o_im) =
            w.sub_mul_gaussian_rational_prec_assign(y.clone(), z.clone(), prec_re, prec_im);
        assert!(w.is_valid());
        assert_eq!(ComparableComplexFloatRef(&w).to_string(), out);
        assert_eq!(o_re, o_re_out);
        assert_eq!(o_im, o_im_out);
        let mut w = x.clone();
        let (o_re, o_im) =
            w.sub_mul_gaussian_rational_prec_assign_val_ref(y.clone(), &z, prec_re, prec_im);
        assert!(w.is_valid());
        assert_eq!(ComparableComplexFloatRef(&w).to_string(), out);
        assert_eq!(o_re, o_re_out);
        assert_eq!(o_im, o_im_out);
        let mut w = x.clone();
        let (o_re, o_im) =
            w.sub_mul_gaussian_rational_prec_assign_ref_val(&y, z.clone(), prec_re, prec_im);
        assert!(w.is_valid());
        assert_eq!(ComparableComplexFloatRef(&w).to_string(), out);
        assert_eq!(o_re, o_re_out);
        assert_eq!(o_im, o_im_out);
        let mut w = x.clone();
        let (o_re, o_im) =
            w.sub_mul_gaussian_rational_prec_assign_ref_ref(&y, &z, prec_re, prec_im);
        assert!(w.is_valid());
        assert_eq!(ComparableComplexFloatRef(&w).to_string(), out);
        assert_eq!(o_re, o_re_out);
        assert_eq!(o_im, o_im_out);
    };
    test(
        "0.33333333-2.7182818i",
        "1.4142136+3.1415927i",
        "-2/3+5i/7",
        1,
        1,
        "4.0#1-2.0#1i",
        Greater,
        Less,
    );
    test(
        "0.33333333-2.7182818i",
        "1.4142136+3.1415927i",
        "-2/3+5i/7",
        1,
        100,
        "4.0#1-1.6340392345473879859561011904769#100i",
        Greater,
        Less,
    );
    test(
        "0.33333333-2.7182818i",
        "1.4142136+3.1415927i",
        "-2/3+5i/7",
        100,
        1,
        "3.5201371872708910987490699404769#100-2.0#1i",
        Greater,
        Less,
    );
    test(
        "0.33333333-2.7182818i",
        "1.4142136+3.1415927i",
        "-2/3+5i/7",
        20,
        53,
        "3.5201378#20-1.6340392345473880#53i",
        Greater,
        Greater,
    );
    test("0.0", "0.0", "0", 10, 5, "0.0", Equal, Equal);
    test("-0.0-0.0i", "0.0", "1", 10, 5, "-0.0i", Equal, Equal);
    test("-0.0-0.0i", "1.0", "0", 10, 5, "-0.0i", Equal, Equal);
    test("-0.0-0.0i", "-1.0-1.0i", "0", 10, 5, "0.0", Equal, Equal);
    test("0.0", "-0.0", "1-i", 10, 5, "0.0", Equal, Equal);
    test("-5.0+10.0i", "1.0+2.0i", "3+4i", 10, 5, "0.0", Equal, Equal);
    test(
        "5.0-10.0i",
        "1.0+2.0i",
        "3+4i",
        10,
        5,
        "10.000#10-20.0#5i",
        Equal,
        Equal,
    );
    test(
        "-5.0+9.0i",
        "1.0+2.0i",
        "3+4i",
        10,
        5,
        "-1.00#5i",
        Equal,
        Equal,
    );
    test(
        "-1.0-1.0i",
        "3.0",
        "1/3+i/3",
        10,
        5,
        "-2.0000#10-2.00#5i",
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
        "Infinity-0.328#5i",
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
        "-0.33350#10-0.328#5i",
        Less,
        Greater,
    );
    test(
        "1.0",
        "1.0e-30",
        "1/3-i/7",
        10,
        5,
        "1.0000#10+1.42e-31#5i",
        Greater,
        Less,
    );
    test(
        "1.0e30",
        "-1.0-1.0i",
        "1/3",
        10,
        5,
        "1.0003e30#10+0.328#5i",
        Less,
        Less,
    );
    test(
        "0.0",
        "0.33333333-2.7182818i",
        "22/7-i/3",
        10,
        5,
        "-0.14160#10+8.50#5i",
        Less,
        Less,
    );
    test(
        "0.33333333-2.7182818i",
        "1.0",
        "0",
        10,
        5,
        "0.33350#10-2.75#5i",
        Greater,
        Less,
    );
    test(
        "0.33333333-2.7182818i",
        "0.0",
        "-2/3+5i/7",
        10,
        5,
        "0.33350#10-2.75#5i",
        Greater,
        Less,
    );
    test(
        "0.33333333-2.7182818i",
        "1.0i",
        "1/1000000007",
        10,
        5,
        "0.33350#10-2.75#5i",
        Greater,
        Less,
    );
}

#[test]
fn test_sub_mul_gaussian_rational_round() {
    let test = |x, y, z, rm_re, rm_im, out: &str, o_re_out: Ordering, o_im_out: Ordering| {
        let x = ComplexFloat::from_str(x).unwrap();
        let y = ComplexFloat::from_str(y).unwrap();
        let z = GaussianRational::from_str(z).unwrap();
        for (w, o_re, o_im) in [
            x.clone()
                .sub_mul_gaussian_rational_round(y.clone(), z.clone(), rm_re, rm_im),
            x.clone()
                .sub_mul_gaussian_rational_round_val_val_ref(y.clone(), &z, rm_re, rm_im),
            x.clone()
                .sub_mul_gaussian_rational_round_val_ref_val(&y, z.clone(), rm_re, rm_im),
            x.clone()
                .sub_mul_gaussian_rational_round_val_ref_ref(&y, &z, rm_re, rm_im),
            x.sub_mul_gaussian_rational_round_ref_val_val(y.clone(), z.clone(), rm_re, rm_im),
            x.sub_mul_gaussian_rational_round_ref_val_ref(y.clone(), &z, rm_re, rm_im),
            x.sub_mul_gaussian_rational_round_ref_ref_val(&y, z.clone(), rm_re, rm_im),
            x.sub_mul_gaussian_rational_round_ref_ref_ref(&y, &z, rm_re, rm_im),
        ] {
            assert!(w.is_valid());
            assert_eq!(ComparableComplexFloatRef(&w).to_string(), out);
            assert_eq!(o_re, o_re_out);
            assert_eq!(o_im, o_im_out);
        }
        let mut w = x.clone();
        let (o_re, o_im) =
            w.sub_mul_gaussian_rational_round_assign(y.clone(), z.clone(), rm_re, rm_im);
        assert!(w.is_valid());
        assert_eq!(ComparableComplexFloatRef(&w).to_string(), out);
        assert_eq!(o_re, o_re_out);
        assert_eq!(o_im, o_im_out);
        let mut w = x.clone();
        let (o_re, o_im) =
            w.sub_mul_gaussian_rational_round_assign_val_ref(y.clone(), &z, rm_re, rm_im);
        assert!(w.is_valid());
        assert_eq!(ComparableComplexFloatRef(&w).to_string(), out);
        assert_eq!(o_re, o_re_out);
        assert_eq!(o_im, o_im_out);
        let mut w = x.clone();
        let (o_re, o_im) =
            w.sub_mul_gaussian_rational_round_assign_ref_val(&y, z.clone(), rm_re, rm_im);
        assert!(w.is_valid());
        assert_eq!(ComparableComplexFloatRef(&w).to_string(), out);
        assert_eq!(o_re, o_re_out);
        assert_eq!(o_im, o_im_out);
        let mut w = x.clone();
        let (o_re, o_im) = w.sub_mul_gaussian_rational_round_assign_ref_ref(&y, &z, rm_re, rm_im);
        assert!(w.is_valid());
        assert_eq!(ComparableComplexFloatRef(&w).to_string(), out);
        assert_eq!(o_re, o_re_out);
        assert_eq!(o_im, o_im_out);
    };
    test(
        "0.33333333-2.7182818i",
        "1.4142136+3.1415927i",
        "-2/3+5i/7",
        Floor,
        Ceiling,
        "3.520137161#27-1.634039223#27i",
        Less,
        Greater,
    );
    test(
        "0.33333333-2.7182818i",
        "1.4142136+3.1415927i",
        "-2/3+5i/7",
        Ceiling,
        Floor,
        "3.520137191#27-1.634039238#27i",
        Greater,
        Less,
    );
    test(
        "0.33333333-2.7182818i",
        "1.4142136+3.1415927i",
        "-2/3+5i/7",
        Down,
        Up,
        "3.520137161#27-1.634039238#27i",
        Less,
        Less,
    );
    test(
        "0.33333333-2.7182818i",
        "1.4142136+3.1415927i",
        "-2/3+5i/7",
        Up,
        Down,
        "3.520137191#27-1.634039223#27i",
        Greater,
        Greater,
    );
    test(
        "0.33333333-2.7182818i",
        "1.4142136+3.1415927i",
        "-2/3+5i/7",
        Nearest,
        Nearest,
        "3.520137191#27-1.634039238#27i",
        Greater,
        Less,
    );
    test("0.0", "0.0", "0", Nearest, Floor, "-0.0i", Equal, Equal);
    test(
        "-0.0-0.0i",
        "0.0",
        "1",
        Nearest,
        Floor,
        "-0.0i",
        Equal,
        Equal,
    );
    test(
        "-0.0-0.0i",
        "1.0",
        "0",
        Nearest,
        Floor,
        "-0.0i",
        Equal,
        Equal,
    );
    test(
        "-0.0-0.0i",
        "-1.0-1.0i",
        "0",
        Nearest,
        Floor,
        "-0.0i",
        Equal,
        Equal,
    );
    test("0.0", "-0.0", "1-i", Nearest, Floor, "-0.0i", Equal, Equal);
    test(
        "-5.0+10.0i",
        "1.0+2.0i",
        "3+4i",
        Nearest,
        Floor,
        "-0.0i",
        Equal,
        Equal,
    );
    test(
        "5.0-10.0i",
        "1.0+2.0i",
        "3+4i",
        Nearest,
        Floor,
        "10.0#3-20.0#3i",
        Equal,
        Equal,
    );
    test(
        "-5.0+9.0i",
        "1.0+2.0i",
        "3+4i",
        Nearest,
        Floor,
        "-1.00#4i",
        Equal,
        Equal,
    );
    test(
        "-1.0-1.0i",
        "3.0",
        "1/3+i/3",
        Nearest,
        Floor,
        "-2.0#2-2.0#2i",
        Equal,
        Equal,
    );
    test(
        "1.0",
        "Infinity",
        "1+i",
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
        Nearest,
        Floor,
        "Infinity-0.50#1i",
        Equal,
        Less,
    );
    test(
        "Infinity",
        "Infinity",
        "1/3+i",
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
        Nearest,
        Floor,
        "-Infinity-Infinity*i",
        Equal,
        Equal,
    );
    test("NaN", "1.0", "1", Nearest, Floor, "NaN-0.0i", Equal, Equal);
    test(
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
        "1.0+1.0i",
        "1/3",
        Nearest,
        Floor,
        "-0.3320#7-0.3359#7i",
        Greater,
        Less,
    );
    test(
        "1.0",
        "1.0e-30",
        "1/3-i/7",
        Nearest,
        Floor,
        "1.000#7+1.417e-31#7i",
        Greater,
        Less,
    );
    test(
        "1.0e30",
        "-1.0-1.0i",
        "1/3",
        Nearest,
        Floor,
        "1.000e30#7+0.3320#7i",
        Less,
        Less,
    );
    test(
        "0.0",
        "0.33333333-2.7182818i",
        "22/7-i/3",
        Nearest,
        Floor,
        "-0.1415250972#27+8.654282451#27i",
        Less,
        Less,
    );
    test(
        "0.33333333-2.7182818i",
        "1.0",
        "0",
        Nearest,
        Floor,
        "0.3333333284#27-2.718281806#27i",
        Equal,
        Equal,
    );
    test(
        "0.33333333-2.7182818i",
        "0.0",
        "-2/3+5i/7",
        Nearest,
        Floor,
        "0.3333333284#27-2.718281806#27i",
        Equal,
        Equal,
    );
    test(
        "0.33333333-2.7182818i",
        "1.0i",
        "1/1000000007",
        Nearest,
        Floor,
        "0.3333333284#27-2.718281835#27i",
        Equal,
        Less,
    );
    test("0.0", "0.0", "0", Floor, Nearest, "-0.0", Equal, Equal);
    test(
        "-0.0-0.0i",
        "0.0",
        "1",
        Floor,
        Nearest,
        "-0.0-0.0i",
        Equal,
        Equal,
    );
    test(
        "-0.0-0.0i",
        "1.0",
        "0",
        Floor,
        Nearest,
        "-0.0-0.0i",
        Equal,
        Equal,
    );
    test(
        "-0.0-0.0i",
        "-1.0-1.0i",
        "0",
        Floor,
        Nearest,
        "-0.0",
        Equal,
        Equal,
    );
    test("0.0", "-0.0", "1-i", Floor, Nearest, "-0.0", Equal, Equal);
    test(
        "-5.0+10.0i",
        "1.0+2.0i",
        "3+4i",
        Floor,
        Nearest,
        "-0.0",
        Equal,
        Equal,
    );
    test(
        "5.0-10.0i",
        "1.0+2.0i",
        "3+4i",
        Floor,
        Nearest,
        "10.0#3-20.0#3i",
        Equal,
        Equal,
    );
    test(
        "-5.0+9.0i",
        "1.0+2.0i",
        "3+4i",
        Floor,
        Nearest,
        "-0.0-1.00#4i",
        Equal,
        Equal,
    );
    test(
        "-1.0-1.0i",
        "3.0",
        "1/3+i/3",
        Floor,
        Nearest,
        "-2.0#2-2.0#2i",
        Equal,
        Equal,
    );
    test(
        "1.0",
        "Infinity",
        "1+i",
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
        Floor,
        Nearest,
        "Infinity-0.25#1i",
        Equal,
        Greater,
    );
    test(
        "Infinity",
        "Infinity",
        "1/3+i",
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
        Floor,
        Nearest,
        "-Infinity-Infinity*i",
        Equal,
        Equal,
    );
    test("NaN", "1.0", "1", Floor, Nearest, "NaN", Equal, Equal);
    test(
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
        "1.0+1.0i",
        "1/3",
        Floor,
        Nearest,
        "-0.3359#7-0.3320#7i",
        Less,
        Greater,
    );
    test(
        "1.0",
        "1.0e-30",
        "1/3-i/7",
        Floor,
        Nearest,
        "0.9922#7+1.433e-31#7i",
        Less,
        Greater,
    );
    test(
        "1.0e30",
        "-1.0-1.0i",
        "1/3",
        Floor,
        Nearest,
        "1.000e30#7+0.3320#7i",
        Less,
        Less,
    );
    test(
        "0.0",
        "0.33333333-2.7182818i",
        "22/7-i/3",
        Floor,
        Nearest,
        "-0.1415250972#27+8.654282451#27i",
        Less,
        Less,
    );
    test(
        "0.33333333-2.7182818i",
        "1.0",
        "0",
        Floor,
        Nearest,
        "0.3333333284#27-2.718281806#27i",
        Equal,
        Equal,
    );
    test(
        "0.33333333-2.7182818i",
        "0.0",
        "-2/3+5i/7",
        Floor,
        Nearest,
        "0.3333333284#27-2.718281806#27i",
        Equal,
        Equal,
    );
    test(
        "0.33333333-2.7182818i",
        "1.0i",
        "1/1000000007",
        Floor,
        Nearest,
        "0.3333333284#27-2.718281806#27i",
        Equal,
        Greater,
    );
}

#[test]
#[should_panic]
fn sub_mul_gaussian_rational_prec_round_fail_1() {
    let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    let y = ComplexFloat::from_str("1.4142136+3.1415927i").unwrap();
    let z = GaussianRational::from_str("-2/3+5i/7").unwrap();
    x.sub_mul_gaussian_rational_prec_round(y, z, 0, 10, Floor, Floor);
}

#[test]
#[should_panic]
fn sub_mul_gaussian_rational_prec_round_val_val_ref_fail_1() {
    let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    let y = ComplexFloat::from_str("1.4142136+3.1415927i").unwrap();
    let z = GaussianRational::from_str("-2/3+5i/7").unwrap();
    x.sub_mul_gaussian_rational_prec_round_val_val_ref(y, &z, 0, 10, Floor, Floor);
}

#[test]
#[should_panic]
fn sub_mul_gaussian_rational_prec_round_val_ref_val_fail_1() {
    let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    let y = ComplexFloat::from_str("1.4142136+3.1415927i").unwrap();
    let z = GaussianRational::from_str("-2/3+5i/7").unwrap();
    x.sub_mul_gaussian_rational_prec_round_val_ref_val(&y, z, 0, 10, Floor, Floor);
}

#[test]
#[should_panic]
fn sub_mul_gaussian_rational_prec_round_val_ref_ref_fail_1() {
    let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    let y = ComplexFloat::from_str("1.4142136+3.1415927i").unwrap();
    let z = GaussianRational::from_str("-2/3+5i/7").unwrap();
    x.sub_mul_gaussian_rational_prec_round_val_ref_ref(&y, &z, 0, 10, Floor, Floor);
}

#[test]
#[should_panic]
fn sub_mul_gaussian_rational_prec_round_ref_val_val_fail_1() {
    let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    let y = ComplexFloat::from_str("1.4142136+3.1415927i").unwrap();
    let z = GaussianRational::from_str("-2/3+5i/7").unwrap();
    x.sub_mul_gaussian_rational_prec_round_ref_val_val(y, z, 0, 10, Floor, Floor);
}

#[test]
#[should_panic]
fn sub_mul_gaussian_rational_prec_round_ref_val_ref_fail_1() {
    let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    let y = ComplexFloat::from_str("1.4142136+3.1415927i").unwrap();
    let z = GaussianRational::from_str("-2/3+5i/7").unwrap();
    x.sub_mul_gaussian_rational_prec_round_ref_val_ref(y, &z, 0, 10, Floor, Floor);
}

#[test]
#[should_panic]
fn sub_mul_gaussian_rational_prec_round_ref_ref_val_fail_1() {
    let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    let y = ComplexFloat::from_str("1.4142136+3.1415927i").unwrap();
    let z = GaussianRational::from_str("-2/3+5i/7").unwrap();
    x.sub_mul_gaussian_rational_prec_round_ref_ref_val(&y, z, 0, 10, Floor, Floor);
}

#[test]
#[should_panic]
fn sub_mul_gaussian_rational_prec_round_ref_ref_ref_fail_1() {
    let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    let y = ComplexFloat::from_str("1.4142136+3.1415927i").unwrap();
    let z = GaussianRational::from_str("-2/3+5i/7").unwrap();
    x.sub_mul_gaussian_rational_prec_round_ref_ref_ref(&y, &z, 0, 10, Floor, Floor);
}

#[test]
#[should_panic]
fn sub_mul_gaussian_rational_prec_round_assign_fail_1() {
    let mut x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    let y = ComplexFloat::from_str("1.4142136+3.1415927i").unwrap();
    let z = GaussianRational::from_str("-2/3+5i/7").unwrap();
    x.sub_mul_gaussian_rational_prec_round_assign(y, z, 0, 10, Floor, Floor);
}

#[test]
#[should_panic]
fn sub_mul_gaussian_rational_prec_round_assign_val_ref_fail_1() {
    let mut x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    let y = ComplexFloat::from_str("1.4142136+3.1415927i").unwrap();
    let z = GaussianRational::from_str("-2/3+5i/7").unwrap();
    x.sub_mul_gaussian_rational_prec_round_assign_val_ref(y, &z, 0, 10, Floor, Floor);
}

#[test]
#[should_panic]
fn sub_mul_gaussian_rational_prec_round_assign_ref_val_fail_1() {
    let mut x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    let y = ComplexFloat::from_str("1.4142136+3.1415927i").unwrap();
    let z = GaussianRational::from_str("-2/3+5i/7").unwrap();
    x.sub_mul_gaussian_rational_prec_round_assign_ref_val(&y, z, 0, 10, Floor, Floor);
}

#[test]
#[should_panic]
fn sub_mul_gaussian_rational_prec_round_assign_ref_ref_fail_1() {
    let mut x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    let y = ComplexFloat::from_str("1.4142136+3.1415927i").unwrap();
    let z = GaussianRational::from_str("-2/3+5i/7").unwrap();
    x.sub_mul_gaussian_rational_prec_round_assign_ref_ref(&y, &z, 0, 10, Floor, Floor);
}

#[test]
#[should_panic]
fn sub_mul_gaussian_rational_prec_round_fail_2() {
    let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    let y = ComplexFloat::from_str("1.4142136+3.1415927i").unwrap();
    let z = GaussianRational::from_str("-2/3+5i/7").unwrap();
    x.sub_mul_gaussian_rational_prec_round(y, z, 10, 0, Floor, Floor);
}

#[test]
#[should_panic]
fn sub_mul_gaussian_rational_prec_round_val_val_ref_fail_2() {
    let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    let y = ComplexFloat::from_str("1.4142136+3.1415927i").unwrap();
    let z = GaussianRational::from_str("-2/3+5i/7").unwrap();
    x.sub_mul_gaussian_rational_prec_round_val_val_ref(y, &z, 10, 0, Floor, Floor);
}

#[test]
#[should_panic]
fn sub_mul_gaussian_rational_prec_round_val_ref_val_fail_2() {
    let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    let y = ComplexFloat::from_str("1.4142136+3.1415927i").unwrap();
    let z = GaussianRational::from_str("-2/3+5i/7").unwrap();
    x.sub_mul_gaussian_rational_prec_round_val_ref_val(&y, z, 10, 0, Floor, Floor);
}

#[test]
#[should_panic]
fn sub_mul_gaussian_rational_prec_round_val_ref_ref_fail_2() {
    let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    let y = ComplexFloat::from_str("1.4142136+3.1415927i").unwrap();
    let z = GaussianRational::from_str("-2/3+5i/7").unwrap();
    x.sub_mul_gaussian_rational_prec_round_val_ref_ref(&y, &z, 10, 0, Floor, Floor);
}

#[test]
#[should_panic]
fn sub_mul_gaussian_rational_prec_round_ref_val_val_fail_2() {
    let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    let y = ComplexFloat::from_str("1.4142136+3.1415927i").unwrap();
    let z = GaussianRational::from_str("-2/3+5i/7").unwrap();
    x.sub_mul_gaussian_rational_prec_round_ref_val_val(y, z, 10, 0, Floor, Floor);
}

#[test]
#[should_panic]
fn sub_mul_gaussian_rational_prec_round_ref_val_ref_fail_2() {
    let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    let y = ComplexFloat::from_str("1.4142136+3.1415927i").unwrap();
    let z = GaussianRational::from_str("-2/3+5i/7").unwrap();
    x.sub_mul_gaussian_rational_prec_round_ref_val_ref(y, &z, 10, 0, Floor, Floor);
}

#[test]
#[should_panic]
fn sub_mul_gaussian_rational_prec_round_ref_ref_val_fail_2() {
    let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    let y = ComplexFloat::from_str("1.4142136+3.1415927i").unwrap();
    let z = GaussianRational::from_str("-2/3+5i/7").unwrap();
    x.sub_mul_gaussian_rational_prec_round_ref_ref_val(&y, z, 10, 0, Floor, Floor);
}

#[test]
#[should_panic]
fn sub_mul_gaussian_rational_prec_round_ref_ref_ref_fail_2() {
    let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    let y = ComplexFloat::from_str("1.4142136+3.1415927i").unwrap();
    let z = GaussianRational::from_str("-2/3+5i/7").unwrap();
    x.sub_mul_gaussian_rational_prec_round_ref_ref_ref(&y, &z, 10, 0, Floor, Floor);
}

#[test]
#[should_panic]
fn sub_mul_gaussian_rational_prec_round_assign_fail_2() {
    let mut x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    let y = ComplexFloat::from_str("1.4142136+3.1415927i").unwrap();
    let z = GaussianRational::from_str("-2/3+5i/7").unwrap();
    x.sub_mul_gaussian_rational_prec_round_assign(y, z, 10, 0, Floor, Floor);
}

#[test]
#[should_panic]
fn sub_mul_gaussian_rational_prec_round_assign_val_ref_fail_2() {
    let mut x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    let y = ComplexFloat::from_str("1.4142136+3.1415927i").unwrap();
    let z = GaussianRational::from_str("-2/3+5i/7").unwrap();
    x.sub_mul_gaussian_rational_prec_round_assign_val_ref(y, &z, 10, 0, Floor, Floor);
}

#[test]
#[should_panic]
fn sub_mul_gaussian_rational_prec_round_assign_ref_val_fail_2() {
    let mut x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    let y = ComplexFloat::from_str("1.4142136+3.1415927i").unwrap();
    let z = GaussianRational::from_str("-2/3+5i/7").unwrap();
    x.sub_mul_gaussian_rational_prec_round_assign_ref_val(&y, z, 10, 0, Floor, Floor);
}

#[test]
#[should_panic]
fn sub_mul_gaussian_rational_prec_round_assign_ref_ref_fail_2() {
    let mut x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    let y = ComplexFloat::from_str("1.4142136+3.1415927i").unwrap();
    let z = GaussianRational::from_str("-2/3+5i/7").unwrap();
    x.sub_mul_gaussian_rational_prec_round_assign_ref_ref(&y, &z, 10, 0, Floor, Floor);
}

#[test]
#[should_panic]
fn sub_mul_gaussian_rational_prec_round_fail_3() {
    let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    let y = ComplexFloat::from_str("1.4142136+3.1415927i").unwrap();
    let z = GaussianRational::from_str("-2/3+5i/7").unwrap();
    x.sub_mul_gaussian_rational_prec_round(y, z, 5, 5, Exact, Floor);
}

#[test]
#[should_panic]
fn sub_mul_gaussian_rational_prec_round_val_val_ref_fail_3() {
    let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    let y = ComplexFloat::from_str("1.4142136+3.1415927i").unwrap();
    let z = GaussianRational::from_str("-2/3+5i/7").unwrap();
    x.sub_mul_gaussian_rational_prec_round_val_val_ref(y, &z, 5, 5, Exact, Floor);
}

#[test]
#[should_panic]
fn sub_mul_gaussian_rational_prec_round_val_ref_val_fail_3() {
    let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    let y = ComplexFloat::from_str("1.4142136+3.1415927i").unwrap();
    let z = GaussianRational::from_str("-2/3+5i/7").unwrap();
    x.sub_mul_gaussian_rational_prec_round_val_ref_val(&y, z, 5, 5, Exact, Floor);
}

#[test]
#[should_panic]
fn sub_mul_gaussian_rational_prec_round_val_ref_ref_fail_3() {
    let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    let y = ComplexFloat::from_str("1.4142136+3.1415927i").unwrap();
    let z = GaussianRational::from_str("-2/3+5i/7").unwrap();
    x.sub_mul_gaussian_rational_prec_round_val_ref_ref(&y, &z, 5, 5, Exact, Floor);
}

#[test]
#[should_panic]
fn sub_mul_gaussian_rational_prec_round_ref_val_val_fail_3() {
    let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    let y = ComplexFloat::from_str("1.4142136+3.1415927i").unwrap();
    let z = GaussianRational::from_str("-2/3+5i/7").unwrap();
    x.sub_mul_gaussian_rational_prec_round_ref_val_val(y, z, 5, 5, Exact, Floor);
}

#[test]
#[should_panic]
fn sub_mul_gaussian_rational_prec_round_ref_val_ref_fail_3() {
    let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    let y = ComplexFloat::from_str("1.4142136+3.1415927i").unwrap();
    let z = GaussianRational::from_str("-2/3+5i/7").unwrap();
    x.sub_mul_gaussian_rational_prec_round_ref_val_ref(y, &z, 5, 5, Exact, Floor);
}

#[test]
#[should_panic]
fn sub_mul_gaussian_rational_prec_round_ref_ref_val_fail_3() {
    let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    let y = ComplexFloat::from_str("1.4142136+3.1415927i").unwrap();
    let z = GaussianRational::from_str("-2/3+5i/7").unwrap();
    x.sub_mul_gaussian_rational_prec_round_ref_ref_val(&y, z, 5, 5, Exact, Floor);
}

#[test]
#[should_panic]
fn sub_mul_gaussian_rational_prec_round_ref_ref_ref_fail_3() {
    let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    let y = ComplexFloat::from_str("1.4142136+3.1415927i").unwrap();
    let z = GaussianRational::from_str("-2/3+5i/7").unwrap();
    x.sub_mul_gaussian_rational_prec_round_ref_ref_ref(&y, &z, 5, 5, Exact, Floor);
}

#[test]
#[should_panic]
fn sub_mul_gaussian_rational_prec_round_assign_fail_3() {
    let mut x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    let y = ComplexFloat::from_str("1.4142136+3.1415927i").unwrap();
    let z = GaussianRational::from_str("-2/3+5i/7").unwrap();
    x.sub_mul_gaussian_rational_prec_round_assign(y, z, 5, 5, Exact, Floor);
}

#[test]
#[should_panic]
fn sub_mul_gaussian_rational_prec_round_assign_val_ref_fail_3() {
    let mut x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    let y = ComplexFloat::from_str("1.4142136+3.1415927i").unwrap();
    let z = GaussianRational::from_str("-2/3+5i/7").unwrap();
    x.sub_mul_gaussian_rational_prec_round_assign_val_ref(y, &z, 5, 5, Exact, Floor);
}

#[test]
#[should_panic]
fn sub_mul_gaussian_rational_prec_round_assign_ref_val_fail_3() {
    let mut x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    let y = ComplexFloat::from_str("1.4142136+3.1415927i").unwrap();
    let z = GaussianRational::from_str("-2/3+5i/7").unwrap();
    x.sub_mul_gaussian_rational_prec_round_assign_ref_val(&y, z, 5, 5, Exact, Floor);
}

#[test]
#[should_panic]
fn sub_mul_gaussian_rational_prec_round_assign_ref_ref_fail_3() {
    let mut x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    let y = ComplexFloat::from_str("1.4142136+3.1415927i").unwrap();
    let z = GaussianRational::from_str("-2/3+5i/7").unwrap();
    x.sub_mul_gaussian_rational_prec_round_assign_ref_ref(&y, &z, 5, 5, Exact, Floor);
}

#[test]
#[should_panic]
fn sub_mul_gaussian_rational_prec_round_fail_4() {
    let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    let y = ComplexFloat::from_str("1.4142136+3.1415927i").unwrap();
    let z = GaussianRational::from_str("-2/3+5i/7").unwrap();
    x.sub_mul_gaussian_rational_prec_round(y, z, 5, 5, Floor, Exact);
}

#[test]
#[should_panic]
fn sub_mul_gaussian_rational_prec_round_val_val_ref_fail_4() {
    let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    let y = ComplexFloat::from_str("1.4142136+3.1415927i").unwrap();
    let z = GaussianRational::from_str("-2/3+5i/7").unwrap();
    x.sub_mul_gaussian_rational_prec_round_val_val_ref(y, &z, 5, 5, Floor, Exact);
}

#[test]
#[should_panic]
fn sub_mul_gaussian_rational_prec_round_val_ref_val_fail_4() {
    let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    let y = ComplexFloat::from_str("1.4142136+3.1415927i").unwrap();
    let z = GaussianRational::from_str("-2/3+5i/7").unwrap();
    x.sub_mul_gaussian_rational_prec_round_val_ref_val(&y, z, 5, 5, Floor, Exact);
}

#[test]
#[should_panic]
fn sub_mul_gaussian_rational_prec_round_val_ref_ref_fail_4() {
    let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    let y = ComplexFloat::from_str("1.4142136+3.1415927i").unwrap();
    let z = GaussianRational::from_str("-2/3+5i/7").unwrap();
    x.sub_mul_gaussian_rational_prec_round_val_ref_ref(&y, &z, 5, 5, Floor, Exact);
}

#[test]
#[should_panic]
fn sub_mul_gaussian_rational_prec_round_ref_val_val_fail_4() {
    let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    let y = ComplexFloat::from_str("1.4142136+3.1415927i").unwrap();
    let z = GaussianRational::from_str("-2/3+5i/7").unwrap();
    x.sub_mul_gaussian_rational_prec_round_ref_val_val(y, z, 5, 5, Floor, Exact);
}

#[test]
#[should_panic]
fn sub_mul_gaussian_rational_prec_round_ref_val_ref_fail_4() {
    let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    let y = ComplexFloat::from_str("1.4142136+3.1415927i").unwrap();
    let z = GaussianRational::from_str("-2/3+5i/7").unwrap();
    x.sub_mul_gaussian_rational_prec_round_ref_val_ref(y, &z, 5, 5, Floor, Exact);
}

#[test]
#[should_panic]
fn sub_mul_gaussian_rational_prec_round_ref_ref_val_fail_4() {
    let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    let y = ComplexFloat::from_str("1.4142136+3.1415927i").unwrap();
    let z = GaussianRational::from_str("-2/3+5i/7").unwrap();
    x.sub_mul_gaussian_rational_prec_round_ref_ref_val(&y, z, 5, 5, Floor, Exact);
}

#[test]
#[should_panic]
fn sub_mul_gaussian_rational_prec_round_ref_ref_ref_fail_4() {
    let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    let y = ComplexFloat::from_str("1.4142136+3.1415927i").unwrap();
    let z = GaussianRational::from_str("-2/3+5i/7").unwrap();
    x.sub_mul_gaussian_rational_prec_round_ref_ref_ref(&y, &z, 5, 5, Floor, Exact);
}

#[test]
#[should_panic]
fn sub_mul_gaussian_rational_prec_round_assign_fail_4() {
    let mut x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    let y = ComplexFloat::from_str("1.4142136+3.1415927i").unwrap();
    let z = GaussianRational::from_str("-2/3+5i/7").unwrap();
    x.sub_mul_gaussian_rational_prec_round_assign(y, z, 5, 5, Floor, Exact);
}

#[test]
#[should_panic]
fn sub_mul_gaussian_rational_prec_round_assign_val_ref_fail_4() {
    let mut x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    let y = ComplexFloat::from_str("1.4142136+3.1415927i").unwrap();
    let z = GaussianRational::from_str("-2/3+5i/7").unwrap();
    x.sub_mul_gaussian_rational_prec_round_assign_val_ref(y, &z, 5, 5, Floor, Exact);
}

#[test]
#[should_panic]
fn sub_mul_gaussian_rational_prec_round_assign_ref_val_fail_4() {
    let mut x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    let y = ComplexFloat::from_str("1.4142136+3.1415927i").unwrap();
    let z = GaussianRational::from_str("-2/3+5i/7").unwrap();
    x.sub_mul_gaussian_rational_prec_round_assign_ref_val(&y, z, 5, 5, Floor, Exact);
}

#[test]
#[should_panic]
fn sub_mul_gaussian_rational_prec_round_assign_ref_ref_fail_4() {
    let mut x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    let y = ComplexFloat::from_str("1.4142136+3.1415927i").unwrap();
    let z = GaussianRational::from_str("-2/3+5i/7").unwrap();
    x.sub_mul_gaussian_rational_prec_round_assign_ref_ref(&y, &z, 5, 5, Floor, Exact);
}

#[test]
#[should_panic]
fn sub_mul_gaussian_rational_prec_fail_1() {
    let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    let y = ComplexFloat::from_str("1.4142136+3.1415927i").unwrap();
    let z = GaussianRational::from_str("-2/3+5i/7").unwrap();
    x.sub_mul_gaussian_rational_prec(y, z, 0, 10);
}

#[test]
#[should_panic]
fn sub_mul_gaussian_rational_prec_val_val_ref_fail_1() {
    let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    let y = ComplexFloat::from_str("1.4142136+3.1415927i").unwrap();
    let z = GaussianRational::from_str("-2/3+5i/7").unwrap();
    x.sub_mul_gaussian_rational_prec_val_val_ref(y, &z, 0, 10);
}

#[test]
#[should_panic]
fn sub_mul_gaussian_rational_prec_val_ref_val_fail_1() {
    let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    let y = ComplexFloat::from_str("1.4142136+3.1415927i").unwrap();
    let z = GaussianRational::from_str("-2/3+5i/7").unwrap();
    x.sub_mul_gaussian_rational_prec_val_ref_val(&y, z, 0, 10);
}

#[test]
#[should_panic]
fn sub_mul_gaussian_rational_prec_val_ref_ref_fail_1() {
    let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    let y = ComplexFloat::from_str("1.4142136+3.1415927i").unwrap();
    let z = GaussianRational::from_str("-2/3+5i/7").unwrap();
    x.sub_mul_gaussian_rational_prec_val_ref_ref(&y, &z, 0, 10);
}

#[test]
#[should_panic]
fn sub_mul_gaussian_rational_prec_ref_val_val_fail_1() {
    let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    let y = ComplexFloat::from_str("1.4142136+3.1415927i").unwrap();
    let z = GaussianRational::from_str("-2/3+5i/7").unwrap();
    x.sub_mul_gaussian_rational_prec_ref_val_val(y, z, 0, 10);
}

#[test]
#[should_panic]
fn sub_mul_gaussian_rational_prec_ref_val_ref_fail_1() {
    let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    let y = ComplexFloat::from_str("1.4142136+3.1415927i").unwrap();
    let z = GaussianRational::from_str("-2/3+5i/7").unwrap();
    x.sub_mul_gaussian_rational_prec_ref_val_ref(y, &z, 0, 10);
}

#[test]
#[should_panic]
fn sub_mul_gaussian_rational_prec_ref_ref_val_fail_1() {
    let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    let y = ComplexFloat::from_str("1.4142136+3.1415927i").unwrap();
    let z = GaussianRational::from_str("-2/3+5i/7").unwrap();
    x.sub_mul_gaussian_rational_prec_ref_ref_val(&y, z, 0, 10);
}

#[test]
#[should_panic]
fn sub_mul_gaussian_rational_prec_ref_ref_ref_fail_1() {
    let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    let y = ComplexFloat::from_str("1.4142136+3.1415927i").unwrap();
    let z = GaussianRational::from_str("-2/3+5i/7").unwrap();
    x.sub_mul_gaussian_rational_prec_ref_ref_ref(&y, &z, 0, 10);
}

#[test]
#[should_panic]
fn sub_mul_gaussian_rational_prec_assign_fail_1() {
    let mut x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    let y = ComplexFloat::from_str("1.4142136+3.1415927i").unwrap();
    let z = GaussianRational::from_str("-2/3+5i/7").unwrap();
    x.sub_mul_gaussian_rational_prec_assign(y, z, 0, 10);
}

#[test]
#[should_panic]
fn sub_mul_gaussian_rational_prec_assign_val_ref_fail_1() {
    let mut x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    let y = ComplexFloat::from_str("1.4142136+3.1415927i").unwrap();
    let z = GaussianRational::from_str("-2/3+5i/7").unwrap();
    x.sub_mul_gaussian_rational_prec_assign_val_ref(y, &z, 0, 10);
}

#[test]
#[should_panic]
fn sub_mul_gaussian_rational_prec_assign_ref_val_fail_1() {
    let mut x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    let y = ComplexFloat::from_str("1.4142136+3.1415927i").unwrap();
    let z = GaussianRational::from_str("-2/3+5i/7").unwrap();
    x.sub_mul_gaussian_rational_prec_assign_ref_val(&y, z, 0, 10);
}

#[test]
#[should_panic]
fn sub_mul_gaussian_rational_prec_assign_ref_ref_fail_1() {
    let mut x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    let y = ComplexFloat::from_str("1.4142136+3.1415927i").unwrap();
    let z = GaussianRational::from_str("-2/3+5i/7").unwrap();
    x.sub_mul_gaussian_rational_prec_assign_ref_ref(&y, &z, 0, 10);
}

#[test]
#[should_panic]
fn sub_mul_gaussian_rational_prec_fail_2() {
    let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    let y = ComplexFloat::from_str("1.4142136+3.1415927i").unwrap();
    let z = GaussianRational::from_str("-2/3+5i/7").unwrap();
    x.sub_mul_gaussian_rational_prec(y, z, 10, 0);
}

#[test]
#[should_panic]
fn sub_mul_gaussian_rational_prec_val_val_ref_fail_2() {
    let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    let y = ComplexFloat::from_str("1.4142136+3.1415927i").unwrap();
    let z = GaussianRational::from_str("-2/3+5i/7").unwrap();
    x.sub_mul_gaussian_rational_prec_val_val_ref(y, &z, 10, 0);
}

#[test]
#[should_panic]
fn sub_mul_gaussian_rational_prec_val_ref_val_fail_2() {
    let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    let y = ComplexFloat::from_str("1.4142136+3.1415927i").unwrap();
    let z = GaussianRational::from_str("-2/3+5i/7").unwrap();
    x.sub_mul_gaussian_rational_prec_val_ref_val(&y, z, 10, 0);
}

#[test]
#[should_panic]
fn sub_mul_gaussian_rational_prec_val_ref_ref_fail_2() {
    let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    let y = ComplexFloat::from_str("1.4142136+3.1415927i").unwrap();
    let z = GaussianRational::from_str("-2/3+5i/7").unwrap();
    x.sub_mul_gaussian_rational_prec_val_ref_ref(&y, &z, 10, 0);
}

#[test]
#[should_panic]
fn sub_mul_gaussian_rational_prec_ref_val_val_fail_2() {
    let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    let y = ComplexFloat::from_str("1.4142136+3.1415927i").unwrap();
    let z = GaussianRational::from_str("-2/3+5i/7").unwrap();
    x.sub_mul_gaussian_rational_prec_ref_val_val(y, z, 10, 0);
}

#[test]
#[should_panic]
fn sub_mul_gaussian_rational_prec_ref_val_ref_fail_2() {
    let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    let y = ComplexFloat::from_str("1.4142136+3.1415927i").unwrap();
    let z = GaussianRational::from_str("-2/3+5i/7").unwrap();
    x.sub_mul_gaussian_rational_prec_ref_val_ref(y, &z, 10, 0);
}

#[test]
#[should_panic]
fn sub_mul_gaussian_rational_prec_ref_ref_val_fail_2() {
    let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    let y = ComplexFloat::from_str("1.4142136+3.1415927i").unwrap();
    let z = GaussianRational::from_str("-2/3+5i/7").unwrap();
    x.sub_mul_gaussian_rational_prec_ref_ref_val(&y, z, 10, 0);
}

#[test]
#[should_panic]
fn sub_mul_gaussian_rational_prec_ref_ref_ref_fail_2() {
    let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    let y = ComplexFloat::from_str("1.4142136+3.1415927i").unwrap();
    let z = GaussianRational::from_str("-2/3+5i/7").unwrap();
    x.sub_mul_gaussian_rational_prec_ref_ref_ref(&y, &z, 10, 0);
}

#[test]
#[should_panic]
fn sub_mul_gaussian_rational_prec_assign_fail_2() {
    let mut x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    let y = ComplexFloat::from_str("1.4142136+3.1415927i").unwrap();
    let z = GaussianRational::from_str("-2/3+5i/7").unwrap();
    x.sub_mul_gaussian_rational_prec_assign(y, z, 10, 0);
}

#[test]
#[should_panic]
fn sub_mul_gaussian_rational_prec_assign_val_ref_fail_2() {
    let mut x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    let y = ComplexFloat::from_str("1.4142136+3.1415927i").unwrap();
    let z = GaussianRational::from_str("-2/3+5i/7").unwrap();
    x.sub_mul_gaussian_rational_prec_assign_val_ref(y, &z, 10, 0);
}

#[test]
#[should_panic]
fn sub_mul_gaussian_rational_prec_assign_ref_val_fail_2() {
    let mut x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    let y = ComplexFloat::from_str("1.4142136+3.1415927i").unwrap();
    let z = GaussianRational::from_str("-2/3+5i/7").unwrap();
    x.sub_mul_gaussian_rational_prec_assign_ref_val(&y, z, 10, 0);
}

#[test]
#[should_panic]
fn sub_mul_gaussian_rational_prec_assign_ref_ref_fail_2() {
    let mut x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    let y = ComplexFloat::from_str("1.4142136+3.1415927i").unwrap();
    let z = GaussianRational::from_str("-2/3+5i/7").unwrap();
    x.sub_mul_gaussian_rational_prec_assign_ref_ref(&y, &z, 10, 0);
}

#[test]
#[should_panic]
fn sub_mul_gaussian_rational_round_fail_1() {
    let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    let y = ComplexFloat::from_str("1.4142136+3.1415927i").unwrap();
    let z = GaussianRational::from_str("-2/3+5i/7").unwrap();
    x.sub_mul_gaussian_rational_round(y, z, Exact, Floor);
}

#[test]
#[should_panic]
fn sub_mul_gaussian_rational_round_val_val_ref_fail_1() {
    let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    let y = ComplexFloat::from_str("1.4142136+3.1415927i").unwrap();
    let z = GaussianRational::from_str("-2/3+5i/7").unwrap();
    x.sub_mul_gaussian_rational_round_val_val_ref(y, &z, Exact, Floor);
}

#[test]
#[should_panic]
fn sub_mul_gaussian_rational_round_val_ref_val_fail_1() {
    let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    let y = ComplexFloat::from_str("1.4142136+3.1415927i").unwrap();
    let z = GaussianRational::from_str("-2/3+5i/7").unwrap();
    x.sub_mul_gaussian_rational_round_val_ref_val(&y, z, Exact, Floor);
}

#[test]
#[should_panic]
fn sub_mul_gaussian_rational_round_val_ref_ref_fail_1() {
    let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    let y = ComplexFloat::from_str("1.4142136+3.1415927i").unwrap();
    let z = GaussianRational::from_str("-2/3+5i/7").unwrap();
    x.sub_mul_gaussian_rational_round_val_ref_ref(&y, &z, Exact, Floor);
}

#[test]
#[should_panic]
fn sub_mul_gaussian_rational_round_ref_val_val_fail_1() {
    let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    let y = ComplexFloat::from_str("1.4142136+3.1415927i").unwrap();
    let z = GaussianRational::from_str("-2/3+5i/7").unwrap();
    x.sub_mul_gaussian_rational_round_ref_val_val(y, z, Exact, Floor);
}

#[test]
#[should_panic]
fn sub_mul_gaussian_rational_round_ref_val_ref_fail_1() {
    let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    let y = ComplexFloat::from_str("1.4142136+3.1415927i").unwrap();
    let z = GaussianRational::from_str("-2/3+5i/7").unwrap();
    x.sub_mul_gaussian_rational_round_ref_val_ref(y, &z, Exact, Floor);
}

#[test]
#[should_panic]
fn sub_mul_gaussian_rational_round_ref_ref_val_fail_1() {
    let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    let y = ComplexFloat::from_str("1.4142136+3.1415927i").unwrap();
    let z = GaussianRational::from_str("-2/3+5i/7").unwrap();
    x.sub_mul_gaussian_rational_round_ref_ref_val(&y, z, Exact, Floor);
}

#[test]
#[should_panic]
fn sub_mul_gaussian_rational_round_ref_ref_ref_fail_1() {
    let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    let y = ComplexFloat::from_str("1.4142136+3.1415927i").unwrap();
    let z = GaussianRational::from_str("-2/3+5i/7").unwrap();
    x.sub_mul_gaussian_rational_round_ref_ref_ref(&y, &z, Exact, Floor);
}

#[test]
#[should_panic]
fn sub_mul_gaussian_rational_round_assign_fail_1() {
    let mut x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    let y = ComplexFloat::from_str("1.4142136+3.1415927i").unwrap();
    let z = GaussianRational::from_str("-2/3+5i/7").unwrap();
    x.sub_mul_gaussian_rational_round_assign(y, z, Exact, Floor);
}

#[test]
#[should_panic]
fn sub_mul_gaussian_rational_round_assign_val_ref_fail_1() {
    let mut x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    let y = ComplexFloat::from_str("1.4142136+3.1415927i").unwrap();
    let z = GaussianRational::from_str("-2/3+5i/7").unwrap();
    x.sub_mul_gaussian_rational_round_assign_val_ref(y, &z, Exact, Floor);
}

#[test]
#[should_panic]
fn sub_mul_gaussian_rational_round_assign_ref_val_fail_1() {
    let mut x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    let y = ComplexFloat::from_str("1.4142136+3.1415927i").unwrap();
    let z = GaussianRational::from_str("-2/3+5i/7").unwrap();
    x.sub_mul_gaussian_rational_round_assign_ref_val(&y, z, Exact, Floor);
}

#[test]
#[should_panic]
fn sub_mul_gaussian_rational_round_assign_ref_ref_fail_1() {
    let mut x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    let y = ComplexFloat::from_str("1.4142136+3.1415927i").unwrap();
    let z = GaussianRational::from_str("-2/3+5i/7").unwrap();
    x.sub_mul_gaussian_rational_round_assign_ref_ref(&y, &z, Exact, Floor);
}

#[test]
#[should_panic]
fn sub_mul_gaussian_rational_round_fail_2() {
    let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    let y = ComplexFloat::from_str("1.4142136+3.1415927i").unwrap();
    let z = GaussianRational::from_str("-2/3+5i/7").unwrap();
    x.sub_mul_gaussian_rational_round(y, z, Floor, Exact);
}

#[test]
#[should_panic]
fn sub_mul_gaussian_rational_round_val_val_ref_fail_2() {
    let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    let y = ComplexFloat::from_str("1.4142136+3.1415927i").unwrap();
    let z = GaussianRational::from_str("-2/3+5i/7").unwrap();
    x.sub_mul_gaussian_rational_round_val_val_ref(y, &z, Floor, Exact);
}

#[test]
#[should_panic]
fn sub_mul_gaussian_rational_round_val_ref_val_fail_2() {
    let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    let y = ComplexFloat::from_str("1.4142136+3.1415927i").unwrap();
    let z = GaussianRational::from_str("-2/3+5i/7").unwrap();
    x.sub_mul_gaussian_rational_round_val_ref_val(&y, z, Floor, Exact);
}

#[test]
#[should_panic]
fn sub_mul_gaussian_rational_round_val_ref_ref_fail_2() {
    let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    let y = ComplexFloat::from_str("1.4142136+3.1415927i").unwrap();
    let z = GaussianRational::from_str("-2/3+5i/7").unwrap();
    x.sub_mul_gaussian_rational_round_val_ref_ref(&y, &z, Floor, Exact);
}

#[test]
#[should_panic]
fn sub_mul_gaussian_rational_round_ref_val_val_fail_2() {
    let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    let y = ComplexFloat::from_str("1.4142136+3.1415927i").unwrap();
    let z = GaussianRational::from_str("-2/3+5i/7").unwrap();
    x.sub_mul_gaussian_rational_round_ref_val_val(y, z, Floor, Exact);
}

#[test]
#[should_panic]
fn sub_mul_gaussian_rational_round_ref_val_ref_fail_2() {
    let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    let y = ComplexFloat::from_str("1.4142136+3.1415927i").unwrap();
    let z = GaussianRational::from_str("-2/3+5i/7").unwrap();
    x.sub_mul_gaussian_rational_round_ref_val_ref(y, &z, Floor, Exact);
}

#[test]
#[should_panic]
fn sub_mul_gaussian_rational_round_ref_ref_val_fail_2() {
    let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    let y = ComplexFloat::from_str("1.4142136+3.1415927i").unwrap();
    let z = GaussianRational::from_str("-2/3+5i/7").unwrap();
    x.sub_mul_gaussian_rational_round_ref_ref_val(&y, z, Floor, Exact);
}

#[test]
#[should_panic]
fn sub_mul_gaussian_rational_round_ref_ref_ref_fail_2() {
    let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    let y = ComplexFloat::from_str("1.4142136+3.1415927i").unwrap();
    let z = GaussianRational::from_str("-2/3+5i/7").unwrap();
    x.sub_mul_gaussian_rational_round_ref_ref_ref(&y, &z, Floor, Exact);
}

#[test]
#[should_panic]
fn sub_mul_gaussian_rational_round_assign_fail_2() {
    let mut x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    let y = ComplexFloat::from_str("1.4142136+3.1415927i").unwrap();
    let z = GaussianRational::from_str("-2/3+5i/7").unwrap();
    x.sub_mul_gaussian_rational_round_assign(y, z, Floor, Exact);
}

#[test]
#[should_panic]
fn sub_mul_gaussian_rational_round_assign_val_ref_fail_2() {
    let mut x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    let y = ComplexFloat::from_str("1.4142136+3.1415927i").unwrap();
    let z = GaussianRational::from_str("-2/3+5i/7").unwrap();
    x.sub_mul_gaussian_rational_round_assign_val_ref(y, &z, Floor, Exact);
}

#[test]
#[should_panic]
fn sub_mul_gaussian_rational_round_assign_ref_val_fail_2() {
    let mut x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    let y = ComplexFloat::from_str("1.4142136+3.1415927i").unwrap();
    let z = GaussianRational::from_str("-2/3+5i/7").unwrap();
    x.sub_mul_gaussian_rational_round_assign_ref_val(&y, z, Floor, Exact);
}

#[test]
#[should_panic]
fn sub_mul_gaussian_rational_round_assign_ref_ref_fail_2() {
    let mut x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    let y = ComplexFloat::from_str("1.4142136+3.1415927i").unwrap();
    let z = GaussianRational::from_str("-2/3+5i/7").unwrap();
    x.sub_mul_gaussian_rational_round_assign_ref_ref(&y, &z, Floor, Exact);
}

// The exact result, if all the parts are finite.
fn exact_sub_mul_gaussian_rational(
    x: &ComplexFloat,
    y: &ComplexFloat,
    z: &GaussianRational,
) -> Option<GaussianRational> {
    Some(
        GaussianRational::try_from(x)
            .ok()?
            .sub_mul(GaussianRational::try_from(y).ok()?, z),
    )
}

#[allow(clippy::needless_pass_by_value)]
fn sub_mul_gaussian_rational_prec_round_helper(
    (x, y, z, prec_re, prec_im, rm_re, rm_im): (
        ComplexFloat,
        ComplexFloat,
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
        ComparableComplexFloatRef(&z_alt),
        ComparableComplexFloatRef(&w)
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
        ComparableComplexFloatRef(&z_alt),
        ComparableComplexFloatRef(&w)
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
        ComparableComplexFloatRef(&z_alt),
        ComparableComplexFloatRef(&w)
    );
    assert_eq!(o_re_alt, o_re);
    assert_eq!(o_im_alt, o_im);
    let (z_alt, o_re_alt, o_im_alt) = x
        .clone()
        .sub_mul_gaussian_rational_prec_round_val_ref_ref(&y, &z, prec_re, prec_im, rm_re, rm_im);
    assert_eq!(
        ComparableComplexFloatRef(&z_alt),
        ComparableComplexFloatRef(&w)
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
        ComparableComplexFloatRef(&z_alt),
        ComparableComplexFloatRef(&w)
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
        ComparableComplexFloatRef(&z_alt),
        ComparableComplexFloatRef(&w)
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
        ComparableComplexFloatRef(&z_alt),
        ComparableComplexFloatRef(&w)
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
        ComparableComplexFloatRef(&w_alt),
        ComparableComplexFloatRef(&w)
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
        ComparableComplexFloatRef(&w_alt),
        ComparableComplexFloatRef(&w)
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
        ComparableComplexFloatRef(&w_alt),
        ComparableComplexFloatRef(&w)
    );
    assert_eq!(o_re_alt, o_re);
    assert_eq!(o_im_alt, o_im);
    let mut w_alt = x.clone();
    let (o_re_alt, o_im_alt) = w_alt.sub_mul_gaussian_rational_prec_round_assign_ref_ref(
        &y, &z, prec_re, prec_im, rm_re, rm_im,
    );
    assert_eq!(
        ComparableComplexFloatRef(&w_alt),
        ComparableComplexFloatRef(&w)
    );
    assert_eq!(o_re_alt, o_re);
    assert_eq!(o_im_alt, o_im);
    // - rounding the exact result gives the same value, except for the signs of zeros
    if let Some(exact) = exact_sub_mul_gaussian_rational(&x, &y, &z) {
        let (z_alt, o_re_alt, o_im_alt) =
            ComplexFloat::from_gaussian_rational_prec_round(exact, prec_re, prec_im, rm_re, rm_im);
        assert_eq!(z_alt, w);
        assert_eq!(o_re_alt, o_re);
        assert_eq!(o_im_alt, o_im);
    }
    // - agrees with `ComplexBigExponentFloat`, except for the signs of zeros
    let (z_alt, o_re_alt, o_im_alt) = ComplexBigExponentFloat::from(&x)
        .sub_mul_gaussian_rational_prec_round(
            ComplexBigExponentFloat::from(&y),
            z.clone(),
            prec_re,
            prec_im,
            rm_re,
            rm_im,
        );
    assert_eq!(
        ComparableComplexBigExponentFloatRef(&z_alt),
        ComparableComplexBigExponentFloatRef(&ComplexBigExponentFloat::from(&w))
    );
    assert_eq!(o_re_alt, o_re);
    assert_eq!(o_im_alt, o_im);
    // - the same as using the negative of y with the opposite operation
    let (z_alt, o_re_alt, o_im_alt) = x
        .add_mul_gaussian_rational_prec_round_ref_ref_ref(&-&y, &z, prec_re, prec_im, rm_re, rm_im);
    assert_eq!(
        ComparableComplexFloatRef(&z_alt),
        ComparableComplexFloatRef(&w)
    );
    assert_eq!(o_re_alt, o_re);
    assert_eq!(o_im_alt, o_im);
    // - if z is a `ComplexFloat`, it can be converted first
    if let Ok(z) = ComplexFloat::try_from(&z) {
        let (z_alt, o_re_alt, o_im_alt) =
            x.sub_mul_prec_round_ref_ref_ref(&y, &z, prec_re, prec_im, rm_re, rm_im);
        assert_eq!(
            ComparableComplexFloatRef(&z_alt),
            ComparableComplexFloatRef(&w)
        );
        assert_eq!(o_re_alt, o_re);
        assert_eq!(o_im_alt, o_im);
    }
}

#[test]
fn sub_mul_gaussian_rational_prec_round_properties() {
    complex_float_pair_gaussian_rational_part_precs_and_rms_gen_var_2()
        .test_properties(sub_mul_gaussian_rational_prec_round_helper);
}

#[allow(clippy::needless_pass_by_value)]
fn sub_mul_gaussian_rational_prec_helper(
    (x, y, z, prec_re, prec_im): (ComplexFloat, ComplexFloat, GaussianRational, u64, u64),
) {
    let (w, o_re, o_im) = x.sub_mul_gaussian_rational_prec_ref_ref_ref(&y, &z, prec_re, prec_im);
    assert!(w.is_valid());
    let (z_alt, o_re_alt, o_im_alt) =
        x.clone()
            .sub_mul_gaussian_rational_prec(y.clone(), z.clone(), prec_re, prec_im);
    assert_eq!(
        ComparableComplexFloatRef(&z_alt),
        ComparableComplexFloatRef(&w)
    );
    assert_eq!(o_re_alt, o_re);
    assert_eq!(o_im_alt, o_im);
    let (z_alt, o_re_alt, o_im_alt) =
        x.clone()
            .sub_mul_gaussian_rational_prec_val_val_ref(y.clone(), &z, prec_re, prec_im);
    assert_eq!(
        ComparableComplexFloatRef(&z_alt),
        ComparableComplexFloatRef(&w)
    );
    assert_eq!(o_re_alt, o_re);
    assert_eq!(o_im_alt, o_im);
    let (z_alt, o_re_alt, o_im_alt) =
        x.clone()
            .sub_mul_gaussian_rational_prec_val_ref_val(&y, z.clone(), prec_re, prec_im);
    assert_eq!(
        ComparableComplexFloatRef(&z_alt),
        ComparableComplexFloatRef(&w)
    );
    assert_eq!(o_re_alt, o_re);
    assert_eq!(o_im_alt, o_im);
    let (z_alt, o_re_alt, o_im_alt) = x
        .clone()
        .sub_mul_gaussian_rational_prec_val_ref_ref(&y, &z, prec_re, prec_im);
    assert_eq!(
        ComparableComplexFloatRef(&z_alt),
        ComparableComplexFloatRef(&w)
    );
    assert_eq!(o_re_alt, o_re);
    assert_eq!(o_im_alt, o_im);
    let (z_alt, o_re_alt, o_im_alt) =
        x.sub_mul_gaussian_rational_prec_ref_val_val(y.clone(), z.clone(), prec_re, prec_im);
    assert_eq!(
        ComparableComplexFloatRef(&z_alt),
        ComparableComplexFloatRef(&w)
    );
    assert_eq!(o_re_alt, o_re);
    assert_eq!(o_im_alt, o_im);
    let (z_alt, o_re_alt, o_im_alt) =
        x.sub_mul_gaussian_rational_prec_ref_val_ref(y.clone(), &z, prec_re, prec_im);
    assert_eq!(
        ComparableComplexFloatRef(&z_alt),
        ComparableComplexFloatRef(&w)
    );
    assert_eq!(o_re_alt, o_re);
    assert_eq!(o_im_alt, o_im);
    let (z_alt, o_re_alt, o_im_alt) =
        x.sub_mul_gaussian_rational_prec_ref_ref_val(&y, z.clone(), prec_re, prec_im);
    assert_eq!(
        ComparableComplexFloatRef(&z_alt),
        ComparableComplexFloatRef(&w)
    );
    assert_eq!(o_re_alt, o_re);
    assert_eq!(o_im_alt, o_im);
    let mut w_alt = x.clone();
    let (o_re_alt, o_im_alt) =
        w_alt.sub_mul_gaussian_rational_prec_assign(y.clone(), z.clone(), prec_re, prec_im);
    assert_eq!(
        ComparableComplexFloatRef(&w_alt),
        ComparableComplexFloatRef(&w)
    );
    assert_eq!(o_re_alt, o_re);
    assert_eq!(o_im_alt, o_im);
    let mut w_alt = x.clone();
    let (o_re_alt, o_im_alt) =
        w_alt.sub_mul_gaussian_rational_prec_assign_val_ref(y.clone(), &z, prec_re, prec_im);
    assert_eq!(
        ComparableComplexFloatRef(&w_alt),
        ComparableComplexFloatRef(&w)
    );
    assert_eq!(o_re_alt, o_re);
    assert_eq!(o_im_alt, o_im);
    let mut w_alt = x.clone();
    let (o_re_alt, o_im_alt) =
        w_alt.sub_mul_gaussian_rational_prec_assign_ref_val(&y, z.clone(), prec_re, prec_im);
    assert_eq!(
        ComparableComplexFloatRef(&w_alt),
        ComparableComplexFloatRef(&w)
    );
    assert_eq!(o_re_alt, o_re);
    assert_eq!(o_im_alt, o_im);
    let mut w_alt = x.clone();
    let (o_re_alt, o_im_alt) =
        w_alt.sub_mul_gaussian_rational_prec_assign_ref_ref(&y, &z, prec_re, prec_im);
    assert_eq!(
        ComparableComplexFloatRef(&w_alt),
        ComparableComplexFloatRef(&w)
    );
    assert_eq!(o_re_alt, o_re);
    assert_eq!(o_im_alt, o_im);
    let (z_alt, o_re_alt, o_im_alt) = x.sub_mul_gaussian_rational_prec_round_ref_ref_ref(
        &y, &z, prec_re, prec_im, Nearest, Nearest,
    );
    assert_eq!(
        ComparableComplexFloatRef(&z_alt),
        ComparableComplexFloatRef(&w)
    );
    assert_eq!(o_re_alt, o_re);
    assert_eq!(o_im_alt, o_im);
    // - rounding the exact result gives the same value, except for the signs of zeros
    if let Some(exact) = exact_sub_mul_gaussian_rational(&x, &y, &z) {
        let (z_alt, o_re_alt, o_im_alt) = ComplexFloat::from_gaussian_rational_prec_round(
            exact, prec_re, prec_im, Nearest, Nearest,
        );
        assert_eq!(z_alt, w);
        assert_eq!(o_re_alt, o_re);
        assert_eq!(o_im_alt, o_im);
    }
    // - agrees with `ComplexBigExponentFloat`, except for the signs of zeros
    let (z_alt, o_re_alt, o_im_alt) = ComplexBigExponentFloat::from(&x)
        .sub_mul_gaussian_rational_prec_round(
            ComplexBigExponentFloat::from(&y),
            z.clone(),
            prec_re,
            prec_im,
            Nearest,
            Nearest,
        );
    assert_eq!(
        ComparableComplexBigExponentFloatRef(&z_alt),
        ComparableComplexBigExponentFloatRef(&ComplexBigExponentFloat::from(&w))
    );
    assert_eq!(o_re_alt, o_re);
    assert_eq!(o_im_alt, o_im);
    // - the same as using the negative of y with the opposite operation
    let (z_alt, o_re_alt, o_im_alt) =
        x.add_mul_gaussian_rational_prec_ref_ref_ref(&-&y, &z, prec_re, prec_im);
    assert_eq!(
        ComparableComplexFloatRef(&z_alt),
        ComparableComplexFloatRef(&w)
    );
    assert_eq!(o_re_alt, o_re);
    assert_eq!(o_im_alt, o_im);
}

#[test]
fn sub_mul_gaussian_rational_prec_properties() {
    complex_float_pair_gaussian_rational_part_precs_gen()
        .test_properties(sub_mul_gaussian_rational_prec_helper);
}

#[allow(clippy::needless_pass_by_value)]
fn sub_mul_gaussian_rational_round_helper(
    (x, y, z, rm_re, rm_im): (
        ComplexFloat,
        ComplexFloat,
        GaussianRational,
        RoundingMode,
        RoundingMode,
    ),
) {
    let (w, o_re, o_im) = x.sub_mul_gaussian_rational_round_ref_ref_ref(&y, &z, rm_re, rm_im);
    assert!(w.is_valid());
    let (z_alt, o_re_alt, o_im_alt) =
        x.clone()
            .sub_mul_gaussian_rational_round(y.clone(), z.clone(), rm_re, rm_im);
    assert_eq!(
        ComparableComplexFloatRef(&z_alt),
        ComparableComplexFloatRef(&w)
    );
    assert_eq!(o_re_alt, o_re);
    assert_eq!(o_im_alt, o_im);
    let (z_alt, o_re_alt, o_im_alt) =
        x.clone()
            .sub_mul_gaussian_rational_round_val_val_ref(y.clone(), &z, rm_re, rm_im);
    assert_eq!(
        ComparableComplexFloatRef(&z_alt),
        ComparableComplexFloatRef(&w)
    );
    assert_eq!(o_re_alt, o_re);
    assert_eq!(o_im_alt, o_im);
    let (z_alt, o_re_alt, o_im_alt) =
        x.clone()
            .sub_mul_gaussian_rational_round_val_ref_val(&y, z.clone(), rm_re, rm_im);
    assert_eq!(
        ComparableComplexFloatRef(&z_alt),
        ComparableComplexFloatRef(&w)
    );
    assert_eq!(o_re_alt, o_re);
    assert_eq!(o_im_alt, o_im);
    let (z_alt, o_re_alt, o_im_alt) = x
        .clone()
        .sub_mul_gaussian_rational_round_val_ref_ref(&y, &z, rm_re, rm_im);
    assert_eq!(
        ComparableComplexFloatRef(&z_alt),
        ComparableComplexFloatRef(&w)
    );
    assert_eq!(o_re_alt, o_re);
    assert_eq!(o_im_alt, o_im);
    let (z_alt, o_re_alt, o_im_alt) =
        x.sub_mul_gaussian_rational_round_ref_val_val(y.clone(), z.clone(), rm_re, rm_im);
    assert_eq!(
        ComparableComplexFloatRef(&z_alt),
        ComparableComplexFloatRef(&w)
    );
    assert_eq!(o_re_alt, o_re);
    assert_eq!(o_im_alt, o_im);
    let (z_alt, o_re_alt, o_im_alt) =
        x.sub_mul_gaussian_rational_round_ref_val_ref(y.clone(), &z, rm_re, rm_im);
    assert_eq!(
        ComparableComplexFloatRef(&z_alt),
        ComparableComplexFloatRef(&w)
    );
    assert_eq!(o_re_alt, o_re);
    assert_eq!(o_im_alt, o_im);
    let (z_alt, o_re_alt, o_im_alt) =
        x.sub_mul_gaussian_rational_round_ref_ref_val(&y, z.clone(), rm_re, rm_im);
    assert_eq!(
        ComparableComplexFloatRef(&z_alt),
        ComparableComplexFloatRef(&w)
    );
    assert_eq!(o_re_alt, o_re);
    assert_eq!(o_im_alt, o_im);
    let mut w_alt = x.clone();
    let (o_re_alt, o_im_alt) =
        w_alt.sub_mul_gaussian_rational_round_assign(y.clone(), z.clone(), rm_re, rm_im);
    assert_eq!(
        ComparableComplexFloatRef(&w_alt),
        ComparableComplexFloatRef(&w)
    );
    assert_eq!(o_re_alt, o_re);
    assert_eq!(o_im_alt, o_im);
    let mut w_alt = x.clone();
    let (o_re_alt, o_im_alt) =
        w_alt.sub_mul_gaussian_rational_round_assign_val_ref(y.clone(), &z, rm_re, rm_im);
    assert_eq!(
        ComparableComplexFloatRef(&w_alt),
        ComparableComplexFloatRef(&w)
    );
    assert_eq!(o_re_alt, o_re);
    assert_eq!(o_im_alt, o_im);
    let mut w_alt = x.clone();
    let (o_re_alt, o_im_alt) =
        w_alt.sub_mul_gaussian_rational_round_assign_ref_val(&y, z.clone(), rm_re, rm_im);
    assert_eq!(
        ComparableComplexFloatRef(&w_alt),
        ComparableComplexFloatRef(&w)
    );
    assert_eq!(o_re_alt, o_re);
    assert_eq!(o_im_alt, o_im);
    let mut w_alt = x.clone();
    let (o_re_alt, o_im_alt) =
        w_alt.sub_mul_gaussian_rational_round_assign_ref_ref(&y, &z, rm_re, rm_im);
    assert_eq!(
        ComparableComplexFloatRef(&w_alt),
        ComparableComplexFloatRef(&w)
    );
    assert_eq!(o_re_alt, o_re);
    assert_eq!(o_im_alt, o_im);
    let prec = [&x, &y]
        .into_iter()
        .map(|t| max(t.real.significant_bits(), t.imaginary.significant_bits()))
        .max()
        .unwrap_or(1);
    let (z_alt, o_re_alt, o_im_alt) =
        x.sub_mul_gaussian_rational_prec_round_ref_ref_ref(&y, &z, prec, prec, rm_re, rm_im);
    assert_eq!(
        ComparableComplexFloatRef(&z_alt),
        ComparableComplexFloatRef(&w)
    );
    assert_eq!(o_re_alt, o_re);
    assert_eq!(o_im_alt, o_im);
    // - rounding the exact result gives the same value, except for the signs of zeros
    if let Some(exact) = exact_sub_mul_gaussian_rational(&x, &y, &z) {
        let (z_alt, o_re_alt, o_im_alt) =
            ComplexFloat::from_gaussian_rational_prec_round(exact, prec, prec, rm_re, rm_im);
        assert_eq!(z_alt, w);
        assert_eq!(o_re_alt, o_re);
        assert_eq!(o_im_alt, o_im);
    }
    // - agrees with `ComplexBigExponentFloat`, except for the signs of zeros
    let (z_alt, o_re_alt, o_im_alt) = ComplexBigExponentFloat::from(&x)
        .sub_mul_gaussian_rational_prec_round(
            ComplexBigExponentFloat::from(&y),
            z.clone(),
            prec,
            prec,
            rm_re,
            rm_im,
        );
    assert_eq!(
        ComparableComplexBigExponentFloatRef(&z_alt),
        ComparableComplexBigExponentFloatRef(&ComplexBigExponentFloat::from(&w))
    );
    assert_eq!(o_re_alt, o_re);
    assert_eq!(o_im_alt, o_im);
    // - the same as using the negative of y with the opposite operation
    let (z_alt, o_re_alt, o_im_alt) =
        x.add_mul_gaussian_rational_round_ref_ref_ref(&-&y, &z, rm_re, rm_im);
    assert_eq!(
        ComparableComplexFloatRef(&z_alt),
        ComparableComplexFloatRef(&w)
    );
    assert_eq!(o_re_alt, o_re);
    assert_eq!(o_im_alt, o_im);
}

#[test]
fn sub_mul_gaussian_rational_round_properties() {
    complex_float_pair_gaussian_rational_rms_gen_var_2()
        .test_properties(sub_mul_gaussian_rational_round_helper);
}

#[test]
fn test_sub_mul_gaussian_rational() {
    let test = |x, y, z, out: &str| {
        let x = ComplexFloat::from_str(x).unwrap();
        let y = ComplexFloat::from_str(y).unwrap();
        let z = GaussianRational::from_str(z).unwrap();
        for w in [
            x.clone().sub_mul(y.clone(), z.clone()),
            x.clone().sub_mul(y.clone(), &z),
            x.clone().sub_mul(&y, z.clone()),
            x.clone().sub_mul(&y, &z),
            (&x).sub_mul(y.clone(), z.clone()),
            (&x).sub_mul(y.clone(), &z),
            (&x).sub_mul(&y, z.clone()),
            (&x).sub_mul(&y, &z),
        ] {
            assert!(w.is_valid());
            assert_eq!(ComparableComplexFloatRef(&w).to_string(), out);
        }
        let mut w = x.clone();
        w.sub_mul_assign(y.clone(), z.clone());
        assert!(w.is_valid());
        assert_eq!(ComparableComplexFloatRef(&w).to_string(), out);
        let mut w = x.clone();
        w.sub_mul_assign(y.clone(), &z);
        assert!(w.is_valid());
        assert_eq!(ComparableComplexFloatRef(&w).to_string(), out);
        let mut w = x.clone();
        w.sub_mul_assign(&y, z.clone());
        assert!(w.is_valid());
        assert_eq!(ComparableComplexFloatRef(&w).to_string(), out);
        let mut w = x.clone();
        w.sub_mul_assign(&y, &z);
        assert!(w.is_valid());
        assert_eq!(ComparableComplexFloatRef(&w).to_string(), out);
    };
    test(
        "0.33333333-2.7182818i",
        "1.4142136+3.1415927i",
        "-2/3+5i/7",
        "3.520137191#27-1.634039238#27i",
    );
    test("0.0", "0.0", "0", "0.0");
    test("-0.0-0.0i", "0.0", "1", "-0.0i");
    test("-0.0-0.0i", "1.0", "0", "-0.0i");
    test("-0.0-0.0i", "-1.0-1.0i", "0", "0.0");
    test("0.0", "-0.0", "1-i", "0.0");
    test("-5.0+10.0i", "1.0+2.0i", "3+4i", "0.0");
    test("5.0-10.0i", "1.0+2.0i", "3+4i", "10.0#3-20.0#3i");
    test("-5.0+9.0i", "1.0+2.0i", "3+4i", "-1.00#4i");
    test("-1.0-1.0i", "3.0", "1/3+i/3", "-2.0#2-2.0#2i");
    test("1.0", "Infinity", "1+i", "-Infinity-Infinity*i");
    test("1.0", "Infinity", "1/3", "-Infinity+NaN*i");
    test("Infinity", "1.0", "i/3", "Infinity-0.25#1i");
    test("Infinity", "Infinity", "1/3+i", "NaN-Infinity*i");
    test("-Infinity", "Infinity", "1/3+i", "-Infinity-Infinity*i");
    test("NaN", "1.0", "1", "NaN");
    test("1.0", "1.0+NaN*i", "1/3", "NaN+NaN*i");
    test("1.0e-30", "1.0+1.0i", "1/3", "-0.3320#7-0.3320#7i");
    test("1.0", "1.0e-30", "1/3-i/7", "1.000#7+1.433e-31#7i");
    test("1.0e30", "-1.0-1.0i", "1/3", "1.000e30#7+0.3320#7i");
    test(
        "0.0",
        "0.33333333-2.7182818i",
        "22/7-i/3",
        "-0.1415250972#27+8.654282451#27i",
    );
    test(
        "0.33333333-2.7182818i",
        "1.0",
        "0",
        "0.3333333284#27-2.718281806#27i",
    );
    test(
        "0.33333333-2.7182818i",
        "0.0",
        "-2/3+5i/7",
        "0.3333333284#27-2.718281806#27i",
    );
    test(
        "0.33333333-2.7182818i",
        "1.0i",
        "1/1000000007",
        "0.3333333284#27-2.718281806#27i",
    );
}

#[test]
fn sub_mul_gaussian_rational_properties() {
    complex_float_pair_gaussian_rational_triple_gen().test_properties(|(x, y, z)| {
        let w = (&x).sub_mul(&y, &z);
        assert!(w.is_valid());
        assert_eq!(
            ComparableComplexFloatRef(&x.clone().sub_mul(y.clone(), z.clone())),
            ComparableComplexFloatRef(&w)
        );
        assert_eq!(
            ComparableComplexFloatRef(&x.clone().sub_mul(y.clone(), &z)),
            ComparableComplexFloatRef(&w)
        );
        assert_eq!(
            ComparableComplexFloatRef(&x.clone().sub_mul(&y, z.clone())),
            ComparableComplexFloatRef(&w)
        );
        assert_eq!(
            ComparableComplexFloatRef(&x.clone().sub_mul(&y, &z)),
            ComparableComplexFloatRef(&w)
        );
        assert_eq!(
            ComparableComplexFloatRef(&(&x).sub_mul(y.clone(), z.clone())),
            ComparableComplexFloatRef(&w)
        );
        assert_eq!(
            ComparableComplexFloatRef(&(&x).sub_mul(y.clone(), &z)),
            ComparableComplexFloatRef(&w)
        );
        assert_eq!(
            ComparableComplexFloatRef(&(&x).sub_mul(&y, z.clone())),
            ComparableComplexFloatRef(&w)
        );
        let mut w_alt = x.clone();
        w_alt.sub_mul_assign(y.clone(), z.clone());
        assert_eq!(
            ComparableComplexFloatRef(&w_alt),
            ComparableComplexFloatRef(&w)
        );
        let mut w_alt = x.clone();
        w_alt.sub_mul_assign(y.clone(), &z);
        assert_eq!(
            ComparableComplexFloatRef(&w_alt),
            ComparableComplexFloatRef(&w)
        );
        let mut w_alt = x.clone();
        w_alt.sub_mul_assign(&y, z.clone());
        assert_eq!(
            ComparableComplexFloatRef(&w_alt),
            ComparableComplexFloatRef(&w)
        );
        let mut w_alt = x.clone();
        w_alt.sub_mul_assign(&y, &z);
        assert_eq!(
            ComparableComplexFloatRef(&w_alt),
            ComparableComplexFloatRef(&w)
        );
        assert_eq!(
            ComparableComplexFloatRef(
                &x.sub_mul_gaussian_rational_round_ref_ref_ref(&y, &z, Nearest, Nearest)
                    .0
            ),
            ComparableComplexFloatRef(&w)
        );
    });
}

#[test]
fn sub_mul_gaussian_rational_extreme() {
    let test = |x, y, z, rm_re, rm_im, out: &str, o_re_out: Ordering, o_im_out: Ordering| {
        let x = ComplexFloat::from_string_base(16, x).unwrap();
        let y = ComplexFloat::from_string_base(16, y).unwrap();
        let z = GaussianRational::from_str(z).unwrap();
        let (w, o_re, o_im) =
            x.sub_mul_gaussian_rational_prec_round_ref_ref_ref(&y, &z, 10, 5, rm_re, rm_im);
        oracle_row!(
            "azurite",
            "az_complex_float",
            "({:#x}).sub_mul_gaussian_rational_prec_round({:#x}, {}, 10, 5, {rm_re}, {rm_im}) = \
             ({:#x}, {o_re:?}, {o_im:?})",
            ComparableComplexFloatRef(&x),
            ComparableComplexFloatRef(&y),
            z,
            ComparableComplexFloatRef(&w)
        );
        assert!(w.is_valid());
        assert_eq!(ComparableComplexFloatRef(&w).to_string_base(16), out);
        assert_eq!(o_re, o_re_out);
        assert_eq!(o_im, o_im_out);
    };
    test(
        "7.0E+268435455",
        "7.0E+268435455",
        "2",
        Floor,
        Ceiling,
        "-7.00E+268435455",
        Equal,
        Equal,
    );
    test(
        "7.0E+268435455",
        "7.0E+268435455",
        "2",
        Ceiling,
        Floor,
        "-7.00E+268435455-0.0i",
        Equal,
        Equal,
    );
    test(
        "7.0E+268435455",
        "7.0E+268435455",
        "2",
        Down,
        Up,
        "-7.00E+268435455",
        Equal,
        Equal,
    );
    test(
        "7.0E+268435455",
        "7.0E+268435455",
        "2",
        Up,
        Down,
        "-7.00E+268435455",
        Equal,
        Equal,
    );
    test(
        "7.0E+268435455",
        "7.0E+268435455",
        "2",
        Nearest,
        Nearest,
        "-7.00E+268435455",
        Equal,
        Equal,
    );
    test(
        "7.0E+268435455",
        "7.0E+268435455",
        "1/3",
        Floor,
        Ceiling,
        "4.aaE+268435455",
        Less,
        Equal,
    );
    test(
        "7.0E+268435455",
        "7.0E+268435455",
        "1/3",
        Ceiling,
        Floor,
        "4.acE+268435455-0.0i",
        Greater,
        Equal,
    );
    test(
        "7.0E+268435455",
        "7.0E+268435455",
        "1/3",
        Down,
        Up,
        "4.aaE+268435455",
        Less,
        Equal,
    );
    test(
        "7.0E+268435455",
        "7.0E+268435455",
        "1/3",
        Up,
        Down,
        "4.acE+268435455",
        Greater,
        Equal,
    );
    test(
        "7.0E+268435455",
        "7.0E+268435455",
        "1/3",
        Nearest,
        Nearest,
        "4.aaE+268435455",
        Less,
        Equal,
    );
    test(
        "-7.0E+268435455+7.0E+268435455i",
        "7.0E+268435455",
        "1-i",
        Floor,
        Ceiling,
        "-Infinity+Infinity*i",
        Less,
        Greater,
    );
    test(
        "-7.0E+268435455+7.0E+268435455i",
        "7.0E+268435455",
        "1-i",
        Ceiling,
        Floor,
        "-7.feE+268435455+7.cE+268435455i",
        Greater,
        Less,
    );
    test(
        "-7.0E+268435455+7.0E+268435455i",
        "7.0E+268435455",
        "1-i",
        Down,
        Up,
        "-7.feE+268435455+Infinity*i",
        Greater,
        Greater,
    );
    test(
        "-7.0E+268435455+7.0E+268435455i",
        "7.0E+268435455",
        "1-i",
        Up,
        Down,
        "-Infinity+7.cE+268435455i",
        Less,
        Less,
    );
    test(
        "-7.0E+268435455+7.0E+268435455i",
        "7.0E+268435455",
        "1-i",
        Nearest,
        Nearest,
        "-Infinity+Infinity*i",
        Less,
        Greater,
    );
    test(
        "1.0E-268435456",
        "1.0E-268435456",
        "2/5-4i/5",
        Floor,
        Ceiling,
        "1.0E-268435456i",
        Less,
        Greater,
    );
    test(
        "1.0E-268435456",
        "1.0E-268435456",
        "2/5-4i/5",
        Ceiling,
        Floor,
        "1.000E-268435456",
        Greater,
        Less,
    );
    test(
        "1.0E-268435456",
        "1.0E-268435456",
        "2/5-4i/5",
        Down,
        Up,
        "1.0E-268435456i",
        Less,
        Greater,
    );
    test(
        "1.0E-268435456",
        "1.0E-268435456",
        "2/5-4i/5",
        Up,
        Down,
        "1.000E-268435456",
        Greater,
        Less,
    );
    test(
        "1.0E-268435456",
        "1.0E-268435456",
        "2/5-4i/5",
        Nearest,
        Nearest,
        "1.000E-268435456+1.0E-268435456i",
        Greater,
        Greater,
    );
    test(
        "0.0",
        "1.0E-268435456",
        "2/5-4i/5",
        Floor,
        Ceiling,
        "-1.000E-268435456+1.0E-268435456i",
        Less,
        Greater,
    );
    test(
        "0.0",
        "1.0E-268435456",
        "2/5-4i/5",
        Ceiling,
        Floor,
        "-0.0",
        Greater,
        Less,
    );
    test(
        "0.0",
        "1.0E-268435456",
        "2/5-4i/5",
        Down,
        Up,
        "-0.0+1.0E-268435456i",
        Greater,
        Greater,
    );
    test(
        "0.0",
        "1.0E-268435456",
        "2/5-4i/5",
        Up,
        Down,
        "-1.000E-268435456",
        Less,
        Less,
    );
    test(
        "0.0",
        "1.0E-268435456",
        "2/5-4i/5",
        Nearest,
        Nearest,
        "-0.0+1.0E-268435456i",
        Greater,
        Greater,
    );
    test(
        "0.0",
        "1.0E-268435456+1.0E-268435456i",
        "1/3-i/7",
        Floor,
        Ceiling,
        "-1.000E-268435456-0.0i",
        Less,
        Greater,
    );
    test(
        "0.0",
        "1.0E-268435456+1.0E-268435456i",
        "1/3-i/7",
        Ceiling,
        Floor,
        "-0.0-1.0E-268435456i",
        Greater,
        Less,
    );
    test(
        "0.0",
        "1.0E-268435456+1.0E-268435456i",
        "1/3-i/7",
        Down,
        Up,
        "-0.0-1.0E-268435456i",
        Greater,
        Less,
    );
    test(
        "0.0",
        "1.0E-268435456+1.0E-268435456i",
        "1/3-i/7",
        Up,
        Down,
        "-1.000E-268435456-0.0i",
        Less,
        Greater,
    );
    test(
        "0.0",
        "1.0E-268435456+1.0E-268435456i",
        "1/3-i/7",
        Nearest,
        Nearest,
        "-0.0-0.0i",
        Greater,
        Greater,
    );
    test(
        "1.0E+200000000",
        "1.0E-200000000",
        "1/3+i/3",
        Floor,
        Ceiling,
        "f.fcE+199999999-5.4E-200000001i",
        Less,
        Greater,
    );
    test(
        "1.0E+200000000",
        "1.0E-200000000",
        "1/3+i/3",
        Ceiling,
        Floor,
        "1.000E+200000000-5.8E-200000001i",
        Greater,
        Less,
    );
    test(
        "1.0E+200000000",
        "1.0E-200000000",
        "1/3+i/3",
        Down,
        Up,
        "f.fcE+199999999-5.8E-200000001i",
        Less,
        Less,
    );
    test(
        "1.0E+200000000",
        "1.0E-200000000",
        "1/3+i/3",
        Up,
        Down,
        "1.000E+200000000-5.4E-200000001i",
        Greater,
        Greater,
    );
    test(
        "1.0E+200000000",
        "1.0E-200000000",
        "1/3+i/3",
        Nearest,
        Nearest,
        "1.000E+200000000-5.4E-200000001i",
        Greater,
        Greater,
    );
    test(
        "0.0",
        "1.0E-268435456",
        "1/2+i/2",
        Floor,
        Ceiling,
        "-1.000E-268435456-0.0i",
        Less,
        Greater,
    );
    test(
        "0.0",
        "1.0E-268435456",
        "1/2+i/2",
        Ceiling,
        Floor,
        "-0.0-1.0E-268435456i",
        Greater,
        Less,
    );
    test(
        "0.0",
        "1.0E-268435456",
        "1/2+i/2",
        Down,
        Up,
        "-0.0-1.0E-268435456i",
        Greater,
        Less,
    );
    test(
        "0.0",
        "1.0E-268435456",
        "1/2+i/2",
        Up,
        Down,
        "-1.000E-268435456-0.0i",
        Less,
        Greater,
    );
    test(
        "0.0",
        "1.0E-268435456",
        "1/2+i/2",
        Nearest,
        Nearest,
        "-0.0-0.0i",
        Greater,
        Greater,
    );
    test(
        "0.0",
        "1.0E-268435456",
        "100000001/200000001+i/2",
        Floor,
        Ceiling,
        "-1.000E-268435456-0.0i",
        Less,
        Greater,
    );
    test(
        "0.0",
        "1.0E-268435456",
        "100000001/200000001+i/2",
        Ceiling,
        Floor,
        "-0.0-1.0E-268435456i",
        Greater,
        Less,
    );
    test(
        "0.0",
        "1.0E-268435456",
        "100000001/200000001+i/2",
        Down,
        Up,
        "-0.0-1.0E-268435456i",
        Greater,
        Less,
    );
    test(
        "0.0",
        "1.0E-268435456",
        "100000001/200000001+i/2",
        Up,
        Down,
        "-1.000E-268435456-0.0i",
        Less,
        Greater,
    );
    test(
        "0.0",
        "1.0E-268435456",
        "100000001/200000001+i/2",
        Nearest,
        Nearest,
        "-1.000E-268435456-0.0i",
        Less,
        Greater,
    );
    test(
        "0.0",
        "1.0E-268435456",
        "100000000/200000001+i/2",
        Floor,
        Ceiling,
        "-1.000E-268435456-0.0i",
        Less,
        Greater,
    );
    test(
        "0.0",
        "1.0E-268435456",
        "100000000/200000001+i/2",
        Ceiling,
        Floor,
        "-0.0-1.0E-268435456i",
        Greater,
        Less,
    );
    test(
        "0.0",
        "1.0E-268435456",
        "100000000/200000001+i/2",
        Down,
        Up,
        "-0.0-1.0E-268435456i",
        Greater,
        Less,
    );
    test(
        "0.0",
        "1.0E-268435456",
        "100000000/200000001+i/2",
        Up,
        Down,
        "-1.000E-268435456-0.0i",
        Less,
        Greater,
    );
    test(
        "0.0",
        "1.0E-268435456",
        "100000000/200000001+i/2",
        Nearest,
        Nearest,
        "-0.0-0.0i",
        Greater,
        Greater,
    );
    test(
        "1.0E-268435456",
        "1.0E-268435456",
        "-1/2-i/2",
        Floor,
        Ceiling,
        "1.800E-268435456+1.0E-268435456i",
        Equal,
        Greater,
    );
    test(
        "1.0E-268435456",
        "1.0E-268435456",
        "-1/2-i/2",
        Ceiling,
        Floor,
        "1.800E-268435456",
        Equal,
        Less,
    );
    test(
        "1.0E-268435456",
        "1.0E-268435456",
        "-1/2-i/2",
        Down,
        Up,
        "1.800E-268435456+1.0E-268435456i",
        Equal,
        Greater,
    );
    test(
        "1.0E-268435456",
        "1.0E-268435456",
        "-1/2-i/2",
        Up,
        Down,
        "1.800E-268435456",
        Equal,
        Less,
    );
    test(
        "1.0E-268435456",
        "1.0E-268435456",
        "-1/2-i/2",
        Nearest,
        Nearest,
        "1.800E-268435456",
        Equal,
        Less,
    );
}
