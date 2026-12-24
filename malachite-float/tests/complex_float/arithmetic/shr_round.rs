// Copyright © 2026 Mikhail Hogrefe
//
// This file is part of Malachite.
//
// Malachite is free software: you can redistribute it and/or modify it under the terms of the GNU
// Lesser General Public License (LGPL) as published by the Free Software Foundation; either version
// 3 of the License, or (at your option) any later version. See <https://www.gnu.org/licenses/>.

use core::str::FromStr;
use malachite_base::num::arithmetic::traits::ShrRound;
use malachite_base::num::basic::signeds::PrimitiveSigned;
use malachite_base::num::basic::unsigneds::PrimitiveUnsigned;
use malachite_base::num::conversion::traits::{ExactFrom, ToStringBase};
use malachite_base::rounding_modes::RoundingMode::*;
use malachite_float::test_util::generators::{
    complex_float_signed_part_precs_and_rms_gen_var_2, complex_float_signed_part_precs_gen,
    complex_float_signed_rms_gen_var_2, complex_float_unsigned_part_precs_and_rms_gen_var_2,
    complex_float_unsigned_part_precs_gen, complex_float_unsigned_rms_gen_var_2,
};
use malachite_float::{ComparableComplexFloatRef, ComplexFloat, Float};
use malachite_q::gaussian_rational::GaussianRational;
use std::cmp::Ordering::{self, *};
use std::ops::Shr;

#[test]
fn test_shr_round() {
    let test = |s, bits: i64, rm_re, rm_im, out: &str, o_re_out: Ordering, o_im_out: Ordering| {
        let x = ComplexFloat::from_str(s).unwrap();
        for (z, o_re, o_im) in
            [x.clone().shr_round(bits, rm_re, rm_im), x.shr_round_ref(bits, rm_re, rm_im)]
        {
            assert!(z.is_valid());
            assert_eq!(ComparableComplexFloatRef(&z).to_string_base(16), out);
            assert_eq!((o_re, o_im), (o_re_out, o_im_out));
        }
        let mut z = x;
        assert_eq!(z.shr_round_assign(bits, rm_re, rm_im), (o_re_out, o_im_out));
        assert!(z.is_valid());
        assert_eq!(ComparableComplexFloatRef(&z).to_string_base(16), out);
    };
    test("1.5-2.0i", 10, Exact, Exact, "0.006-0.008i", Equal, Equal);
    test(
        "1.5-2.0i",
        -10,
        Exact,
        Exact,
        "6.0E+2-8.0E+2i",
        Equal,
        Equal,
    );
    test(
        "Infinity+NaN*i",
        5,
        Exact,
        Exact,
        "Infinity+NaN*i",
        Equal,
        Equal,
    );
    test(
        "1.0-1.0i",
        -i64::from(Float::MAX_EXPONENT),
        Floor,
        Floor,
        "4.0E+268435455-Infinity*i",
        Less,
        Less,
    );
    test(
        "1.0-1.0i",
        -i64::from(Float::MAX_EXPONENT),
        Ceiling,
        Ceiling,
        "Infinity-4.0E+268435455i",
        Greater,
        Greater,
    );
    test(
        "1.0-1.0i",
        -i64::from(Float::MAX_EXPONENT),
        Down,
        Down,
        "4.0E+268435455-4.0E+268435455i",
        Less,
        Greater,
    );
    test(
        "1.0-1.0i",
        -i64::from(Float::MAX_EXPONENT),
        Up,
        Up,
        "Infinity-Infinity*i",
        Greater,
        Less,
    );
    test(
        "1.0-1.0i",
        -i64::from(Float::MAX_EXPONENT),
        Nearest,
        Nearest,
        "Infinity-Infinity*i",
        Greater,
        Less,
    );
    test(
        "0.25-0.25i",
        1 - i64::from(Float::MIN_EXPONENT),
        Floor,
        Floor,
        "-1.0E-268435456i",
        Less,
        Less,
    );
    test(
        "0.25-0.25i",
        1 - i64::from(Float::MIN_EXPONENT),
        Ceiling,
        Ceiling,
        "1.0E-268435456-0.0i",
        Greater,
        Greater,
    );
    test(
        "0.25-0.25i",
        1 - i64::from(Float::MIN_EXPONENT),
        Down,
        Down,
        "-0.0i",
        Less,
        Greater,
    );
    test(
        "0.25-0.25i",
        1 - i64::from(Float::MIN_EXPONENT),
        Up,
        Up,
        "1.0E-268435456-1.0E-268435456i",
        Greater,
        Less,
    );
    test(
        "0.25-0.25i",
        1 - i64::from(Float::MIN_EXPONENT),
        Nearest,
        Nearest,
        "-0.0i",
        Less,
        Greater,
    );
    test(
        "-0.75+0.75i",
        1 - i64::from(Float::MIN_EXPONENT),
        Floor,
        Floor,
        "-1.0E-268435456",
        Less,
        Less,
    );
    test(
        "-0.75+0.75i",
        1 - i64::from(Float::MIN_EXPONENT),
        Ceiling,
        Ceiling,
        "-0.0+1.0E-268435456i",
        Greater,
        Greater,
    );
    test(
        "-0.75+0.75i",
        1 - i64::from(Float::MIN_EXPONENT),
        Down,
        Down,
        "-0.0",
        Greater,
        Less,
    );
    test(
        "-0.75+0.75i",
        1 - i64::from(Float::MIN_EXPONENT),
        Up,
        Up,
        "-1.0E-268435456+1.0E-268435456i",
        Less,
        Greater,
    );
    test(
        "-0.75+0.75i",
        1 - i64::from(Float::MIN_EXPONENT),
        Nearest,
        Nearest,
        "-1.0E-268435456+1.0E-268435456i",
        Less,
        Greater,
    );
}

#[test]
fn test_shr_prec_round() {
    let test = |s,
                bits: i64,
                prec_re: u64,
                prec_im: u64,
                rm_re,
                rm_im,
                out: &str,
                o_re_out: Ordering,
                o_im_out: Ordering| {
        let x = ComplexFloat::from_str(s).unwrap();
        for (z, o_re, o_im) in [
            x.clone()
                .shr_prec_round(bits, prec_re, prec_im, rm_re, rm_im),
            x.shr_prec_round_ref(bits, prec_re, prec_im, rm_re, rm_im),
        ] {
            assert!(z.is_valid());
            assert_eq!(ComparableComplexFloatRef(&z).to_string_base(16), out);
            assert_eq!((o_re, o_im), (o_re_out, o_im_out));
        }
        let mut z = x;
        assert_eq!(
            z.shr_prec_round_assign(bits, prec_re, prec_im, rm_re, rm_im),
            (o_re_out, o_im_out)
        );
        assert!(z.is_valid());
        assert_eq!(ComparableComplexFloatRef(&z).to_string_base(16), out);
    };
    test(
        "0.33333333-2.7182818i",
        3,
        1,
        20,
        Floor,
        Ceiling,
        "0.08-0.56fc28i",
        Less,
        Greater,
    );
    test(
        "0.33333333-2.7182818i",
        3,
        1,
        20,
        Ceiling,
        Down,
        "0.1-0.56fc28i",
        Greater,
        Greater,
    );
    test(
        "0.33333333-2.7182818i",
        3,
        1,
        20,
        Down,
        Up,
        "0.08-0.56fc30i",
        Less,
        Less,
    );
    test(
        "0.33333333-2.7182818i",
        3,
        1,
        20,
        Up,
        Nearest,
        "0.1-0.56fc28i",
        Greater,
        Greater,
    );
    test(
        "0.33333333-2.7182818i",
        3,
        1,
        20,
        Nearest,
        Floor,
        "0.08-0.56fc30i",
        Less,
        Less,
    );
    test(
        "0.33333333-2.7182818i",
        -3,
        10,
        3,
        Floor,
        Ceiling,
        "2.aa-14.0i",
        Less,
        Greater,
    );
    test(
        "0.33333333-2.7182818i",
        -3,
        10,
        3,
        Ceiling,
        Down,
        "2.ab-14.0i",
        Greater,
        Greater,
    );
    test(
        "0.33333333-2.7182818i",
        -3,
        10,
        3,
        Down,
        Up,
        "2.aa-18.0i",
        Less,
        Less,
    );
    test(
        "0.33333333-2.7182818i",
        -3,
        10,
        3,
        Up,
        Nearest,
        "2.ab-14.0i",
        Greater,
        Greater,
    );
    test(
        "0.33333333-2.7182818i",
        -3,
        10,
        3,
        Nearest,
        Floor,
        "2.ab-18.0i",
        Greater,
        Less,
    );
    test(
        "1.5-2.0i",
        10,
        2,
        1,
        Exact,
        Exact,
        "0.006-0.008i",
        Equal,
        Equal,
    );
    test(
        "1.0-1.0i",
        -i64::from(Float::MAX_EXPONENT),
        2,
        3,
        Down,
        Up,
        "6.0E+268435455-Infinity*i",
        Less,
        Less,
    );
    test("NaN+1.0i", 1, 1, 1, Exact, Exact, "NaN+0.8i", Equal, Equal);
}

#[test]
fn test_shr_prec() {
    let test = |s,
                bits: i64,
                prec_re: u64,
                prec_im: u64,
                out: &str,
                o_re_out: Ordering,
                o_im_out: Ordering| {
        let x = ComplexFloat::from_str(s).unwrap();
        for (z, o_re, o_im) in
            [x.clone().shr_prec(bits, prec_re, prec_im), x.shr_prec_ref(bits, prec_re, prec_im)]
        {
            assert!(z.is_valid());
            assert_eq!(ComparableComplexFloatRef(&z).to_string_base(16), out);
            assert_eq!((o_re, o_im), (o_re_out, o_im_out));
        }
        let mut z = x;
        assert_eq!(
            z.shr_prec_assign(bits, prec_re, prec_im),
            (o_re_out, o_im_out)
        );
        assert!(z.is_valid());
        assert_eq!(ComparableComplexFloatRef(&z).to_string_base(16), out);
    };
    test(
        "0.33333333-2.7182818i",
        3,
        1,
        20,
        "0.08-0.56fc28i",
        Less,
        Greater,
    );
    test(
        "0.33333333-2.7182818i",
        -3,
        10,
        3,
        "2.ab-14.0i",
        Greater,
        Greater,
    );
    test(
        "0.33333333-2.7182818i",
        0,
        100,
        1,
        "0.55555540000000000000000000-2.0i",
        Equal,
        Greater,
    );
    test(
        "1.0-1.0i",
        -i64::from(Float::MAX_EXPONENT),
        2,
        3,
        "Infinity-Infinity*i",
        Greater,
        Less,
    );
    test("NaN+1.0i", 1, 1, 1, "NaN+0.8i", Equal, Equal);
}

#[test]
#[should_panic]
fn shr_round_fail_1() {
    let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.shr_round(-i64::from(i32::MAX), Exact, Down);
}

#[test]
#[should_panic]
fn shr_round_ref_fail_1() {
    let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.shr_round_ref(-i64::from(i32::MAX), Exact, Down);
}

#[test]
#[should_panic]
fn shr_round_assign_fail_1() {
    let mut x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.shr_round_assign(-i64::from(i32::MAX), Exact, Down);
}

#[test]
#[should_panic]
fn shr_round_fail_2() {
    let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.shr_round(-i64::from(i32::MAX), Down, Exact);
}

#[test]
#[should_panic]
fn shr_round_ref_fail_2() {
    let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.shr_round_ref(-i64::from(i32::MAX), Down, Exact);
}

#[test]
#[should_panic]
fn shr_round_assign_fail_2() {
    let mut x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.shr_round_assign(-i64::from(i32::MAX), Down, Exact);
}

#[test]
#[should_panic]
fn shr_prec_round_fail_1() {
    let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.shr_prec_round(1, 0, 5, Floor, Floor);
}

#[test]
#[should_panic]
fn shr_prec_round_ref_fail_1() {
    let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.shr_prec_round_ref(1, 0, 5, Floor, Floor);
}

#[test]
#[should_panic]
fn shr_prec_round_assign_fail_1() {
    let mut x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.shr_prec_round_assign(1, 0, 5, Floor, Floor);
}

#[test]
#[should_panic]
fn shr_prec_round_fail_2() {
    let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.shr_prec_round(1, 5, 0, Floor, Floor);
}

#[test]
#[should_panic]
fn shr_prec_round_ref_fail_2() {
    let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.shr_prec_round_ref(1, 5, 0, Floor, Floor);
}

#[test]
#[should_panic]
fn shr_prec_round_assign_fail_2() {
    let mut x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.shr_prec_round_assign(1, 5, 0, Floor, Floor);
}

#[test]
#[should_panic]
fn shr_prec_round_fail_3() {
    let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.shr_prec_round(1, 1, 100, Exact, Floor);
}

#[test]
#[should_panic]
fn shr_prec_round_ref_fail_3() {
    let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.shr_prec_round_ref(1, 1, 100, Exact, Floor);
}

#[test]
#[should_panic]
fn shr_prec_round_assign_fail_3() {
    let mut x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.shr_prec_round_assign(1, 1, 100, Exact, Floor);
}

#[test]
#[should_panic]
fn shr_prec_round_fail_4() {
    let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.shr_prec_round(1, 100, 1, Floor, Exact);
}

#[test]
#[should_panic]
fn shr_prec_round_ref_fail_4() {
    let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.shr_prec_round_ref(1, 100, 1, Floor, Exact);
}

#[test]
#[should_panic]
fn shr_prec_round_assign_fail_4() {
    let mut x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.shr_prec_round_assign(1, 100, 1, Floor, Exact);
}

#[test]
#[should_panic]
fn shr_prec_fail_1() {
    let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.shr_prec(1, 0, 5);
}

#[test]
#[should_panic]
fn shr_prec_ref_fail_1() {
    let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.shr_prec_ref(1, 0, 5);
}

#[test]
#[should_panic]
fn shr_prec_assign_fail_1() {
    let mut x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.shr_prec_assign(1, 0, 5);
}

#[test]
#[should_panic]
fn shr_prec_fail_2() {
    let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.shr_prec(1, 5, 0);
}

#[test]
#[should_panic]
fn shr_prec_ref_fail_2() {
    let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.shr_prec_ref(1, 5, 0);
}

#[test]
#[should_panic]
fn shr_prec_assign_fail_2() {
    let mut x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.shr_prec_assign(1, 5, 0);
}

fn shr_round_properties_helper_unsigned<T: PrimitiveUnsigned>()
where
    for<'a> &'a ComplexFloat: Shr<T, Output = ComplexFloat>,
    for<'a> &'a Float: ShrRound<T, Output = Float>,
{
    complex_float_unsigned_rms_gen_var_2::<T>().test_properties(|(x, i, rm_re, rm_im)| {
        let (z, o_re, o_im) = x.shr_round_ref(i, rm_re, rm_im);
        let (w, p_re, p_im) = x.clone().shr_round(i, rm_re, rm_im);
        assert!(z.is_valid());
        assert_eq!(ComparableComplexFloatRef(&z), ComparableComplexFloatRef(&w));
        assert_eq!((o_re, o_im), (p_re, p_im));
        let mut w = x.clone();
        let os = w.shr_round_assign(i, rm_re, rm_im);
        assert!(w.is_valid());
        assert!(z.is_valid());
        assert_eq!(ComparableComplexFloatRef(&z), ComparableComplexFloatRef(&w));
        assert_eq!((o_re, o_im), os);

        // - each part is the result for the part
        let (real, p_re) = (&x.real).shr_round(i, rm_re);
        let (imaginary, p_im) = (&x.imaginary).shr_round(i, rm_im);
        let w = ComplexFloat { real, imaginary };
        assert!(z.is_valid());
        assert_eq!(ComparableComplexFloatRef(&z), ComparableComplexFloatRef(&w));
        assert_eq!((o_re, o_im), (p_re, p_im));
        if rm_re == Nearest && rm_im == Nearest {
            assert_eq!(
                ComparableComplexFloatRef(&z),
                ComparableComplexFloatRef(&(&x >> i))
            );
        }
    });
}

fn shr_round_properties_helper_signed<T: PrimitiveSigned>()
where
    for<'a> &'a ComplexFloat: Shr<T, Output = ComplexFloat>,
    for<'a> &'a Float: ShrRound<T, Output = Float>,
{
    complex_float_signed_rms_gen_var_2::<T>().test_properties(|(x, i, rm_re, rm_im)| {
        let (z, o_re, o_im) = x.shr_round_ref(i, rm_re, rm_im);
        let (w, p_re, p_im) = x.clone().shr_round(i, rm_re, rm_im);
        assert!(z.is_valid());
        assert_eq!(ComparableComplexFloatRef(&z), ComparableComplexFloatRef(&w));
        assert_eq!((o_re, o_im), (p_re, p_im));
        let mut w = x.clone();
        let os = w.shr_round_assign(i, rm_re, rm_im);
        assert!(w.is_valid());
        assert!(z.is_valid());
        assert_eq!(ComparableComplexFloatRef(&z), ComparableComplexFloatRef(&w));
        assert_eq!((o_re, o_im), os);

        // - each part is the result for the part
        let (real, p_re) = (&x.real).shr_round(i, rm_re);
        let (imaginary, p_im) = (&x.imaginary).shr_round(i, rm_im);
        let w = ComplexFloat { real, imaginary };
        assert!(z.is_valid());
        assert_eq!(ComparableComplexFloatRef(&z), ComparableComplexFloatRef(&w));
        assert_eq!((o_re, o_im), (p_re, p_im));
        if rm_re == Nearest && rm_im == Nearest {
            assert_eq!(
                ComparableComplexFloatRef(&z),
                ComparableComplexFloatRef(&(&x >> i))
            );
        }
        if i != T::MIN {
            let (w, p_re, p_im) = x.shl_round_ref(-i, rm_re, rm_im);
            assert!(z.is_valid());
            assert_eq!(ComparableComplexFloatRef(&z), ComparableComplexFloatRef(&w));
            assert_eq!((o_re, o_im), (p_re, p_im));
        }
    });
}

#[test]
fn shr_round_properties() {
    apply_fn_to_unsigneds!(shr_round_properties_helper_unsigned);
    apply_fn_to_signeds!(shr_round_properties_helper_signed);
}

fn shr_prec_round_properties_helper_unsigned<T: PrimitiveUnsigned>()
where
    i64: TryFrom<T>,
{
    complex_float_unsigned_part_precs_and_rms_gen_var_2::<T>().test_properties(
        |(x, i, prec_re, prec_im, rm_re, rm_im)| {
            let (z, o_re, o_im) = x.shr_prec_round_ref(i, prec_re, prec_im, rm_re, rm_im);
            let (w, p_re, p_im) = x.clone().shr_prec_round(i, prec_re, prec_im, rm_re, rm_im);
            assert!(z.is_valid());
            assert_eq!(ComparableComplexFloatRef(&z), ComparableComplexFloatRef(&w));
            assert_eq!((o_re, o_im), (p_re, p_im));
            let mut w = x.clone();
            let os = w.shr_prec_round_assign(i, prec_re, prec_im, rm_re, rm_im);
            assert!(w.is_valid());
            assert!(z.is_valid());
            assert_eq!(ComparableComplexFloatRef(&z), ComparableComplexFloatRef(&w));
            assert_eq!((o_re, o_im), os);

            // - each part is the result for the part
            let (real, p_re) = x.real.shr_prec_round_ref(i, prec_re, rm_re);
            let (imaginary, p_im) = x.imaginary.shr_prec_round_ref(i, prec_im, rm_im);
            let w = ComplexFloat { real, imaginary };
            assert!(z.is_valid());
            assert_eq!(ComparableComplexFloatRef(&z), ComparableComplexFloatRef(&w));
            assert_eq!((o_re, o_im), (p_re, p_im));
            // - the shifted value of a finite value, computed exactly and then rounded, except that
            //   a zero
            // part may have a different sign
            if let Ok(q) = GaussianRational::try_from(&x) {
                let (w, p_re, p_im) = ComplexFloat::from_gaussian_rational_prec_round(
                    q >> i64::exact_from(i),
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

fn shr_prec_round_properties_helper_signed<T: PrimitiveSigned>()
where
    i64: TryFrom<T>,
{
    complex_float_signed_part_precs_and_rms_gen_var_2::<T>().test_properties(
        |(x, i, prec_re, prec_im, rm_re, rm_im)| {
            let (z, o_re, o_im) = x.shr_prec_round_ref(i, prec_re, prec_im, rm_re, rm_im);
            let (w, p_re, p_im) = x.clone().shr_prec_round(i, prec_re, prec_im, rm_re, rm_im);
            assert!(z.is_valid());
            assert_eq!(ComparableComplexFloatRef(&z), ComparableComplexFloatRef(&w));
            assert_eq!((o_re, o_im), (p_re, p_im));
            let mut w = x.clone();
            let os = w.shr_prec_round_assign(i, prec_re, prec_im, rm_re, rm_im);
            assert!(w.is_valid());
            assert!(z.is_valid());
            assert_eq!(ComparableComplexFloatRef(&z), ComparableComplexFloatRef(&w));
            assert_eq!((o_re, o_im), os);

            // - each part is the result for the part
            let (real, p_re) = x.real.shr_prec_round_ref(i, prec_re, rm_re);
            let (imaginary, p_im) = x.imaginary.shr_prec_round_ref(i, prec_im, rm_im);
            let w = ComplexFloat { real, imaginary };
            assert!(z.is_valid());
            assert_eq!(ComparableComplexFloatRef(&z), ComparableComplexFloatRef(&w));
            assert_eq!((o_re, o_im), (p_re, p_im));
            // - the shifted value of a finite value, computed exactly and then rounded, except that
            //   a zero
            // part may have a different sign
            if let Ok(q) = GaussianRational::try_from(&x) {
                let (w, p_re, p_im) = ComplexFloat::from_gaussian_rational_prec_round(
                    q >> i64::exact_from(i),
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
            if i != T::MIN {
                let (w, p_re, p_im) = x.shl_prec_round_ref(-i, prec_re, prec_im, rm_re, rm_im);
                assert!(z.is_valid());
                assert_eq!(ComparableComplexFloatRef(&z), ComparableComplexFloatRef(&w));
                assert_eq!((o_re, o_im), (p_re, p_im));
            }
        },
    );
}

#[test]
fn shr_prec_round_properties() {
    apply_fn_to_unsigneds!(shr_prec_round_properties_helper_unsigned);
    apply_fn_to_signeds!(shr_prec_round_properties_helper_signed);
}

fn shr_prec_properties_helper_unsigned<T: PrimitiveUnsigned>()
where
    i64: TryFrom<T>,
{
    complex_float_unsigned_part_precs_gen::<T>().test_properties(|(x, i, prec_re, prec_im)| {
        let (z, o_re, o_im) = x.shr_prec_ref(i, prec_re, prec_im);
        let (w, p_re, p_im) = x.clone().shr_prec(i, prec_re, prec_im);
        assert!(z.is_valid());
        assert_eq!(ComparableComplexFloatRef(&z), ComparableComplexFloatRef(&w));
        assert_eq!((o_re, o_im), (p_re, p_im));
        let mut w = x.clone();
        let os = w.shr_prec_assign(i, prec_re, prec_im);
        assert!(w.is_valid());
        assert!(z.is_valid());
        assert_eq!(ComparableComplexFloatRef(&z), ComparableComplexFloatRef(&w));
        assert_eq!((o_re, o_im), os);

        // - each part is the result for the part
        let (real, p_re) = x.real.shr_prec_ref(i, prec_re);
        let (imaginary, p_im) = x.imaginary.shr_prec_ref(i, prec_im);
        let w = ComplexFloat { real, imaginary };
        assert!(z.is_valid());
        assert_eq!(ComparableComplexFloatRef(&z), ComparableComplexFloatRef(&w));
        assert_eq!((o_re, o_im), (p_re, p_im));
        // - the shifted value of a finite value, computed exactly and then rounded, except that a
        //   zero
        // part may have a different sign
        if let Ok(q) = GaussianRational::try_from(&x) {
            let (w, p_re, p_im) = ComplexFloat::from_gaussian_rational_prec(
                q >> i64::exact_from(i),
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

fn shr_prec_properties_helper_signed<T: PrimitiveSigned>()
where
    i64: TryFrom<T>,
{
    complex_float_signed_part_precs_gen::<T>().test_properties(|(x, i, prec_re, prec_im)| {
        let (z, o_re, o_im) = x.shr_prec_ref(i, prec_re, prec_im);
        let (w, p_re, p_im) = x.clone().shr_prec(i, prec_re, prec_im);
        assert!(z.is_valid());
        assert_eq!(ComparableComplexFloatRef(&z), ComparableComplexFloatRef(&w));
        assert_eq!((o_re, o_im), (p_re, p_im));
        let mut w = x.clone();
        let os = w.shr_prec_assign(i, prec_re, prec_im);
        assert!(w.is_valid());
        assert!(z.is_valid());
        assert_eq!(ComparableComplexFloatRef(&z), ComparableComplexFloatRef(&w));
        assert_eq!((o_re, o_im), os);

        // - each part is the result for the part
        let (real, p_re) = x.real.shr_prec_ref(i, prec_re);
        let (imaginary, p_im) = x.imaginary.shr_prec_ref(i, prec_im);
        let w = ComplexFloat { real, imaginary };
        assert!(z.is_valid());
        assert_eq!(ComparableComplexFloatRef(&z), ComparableComplexFloatRef(&w));
        assert_eq!((o_re, o_im), (p_re, p_im));
        // - the shifted value of a finite value, computed exactly and then rounded, except that a
        //   zero
        // part may have a different sign
        if let Ok(q) = GaussianRational::try_from(&x) {
            let (w, p_re, p_im) = ComplexFloat::from_gaussian_rational_prec(
                q >> i64::exact_from(i),
                prec_re,
                prec_im,
            );
            assert_eq!((o_re, o_im), (p_re, p_im));
            assert_eq!(z, w);
            assert_eq!(z.real.get_prec(), w.real.get_prec());
            assert_eq!(z.imaginary.get_prec(), w.imaginary.get_prec());
        }
        if i != T::MIN {
            let (w, p_re, p_im) = x.shl_prec_ref(-i, prec_re, prec_im);
            assert!(z.is_valid());
            assert_eq!(ComparableComplexFloatRef(&z), ComparableComplexFloatRef(&w));
            assert_eq!((o_re, o_im), (p_re, p_im));
        }
    });
}

#[test]
fn shr_prec_properties() {
    apply_fn_to_unsigneds!(shr_prec_properties_helper_unsigned);
    apply_fn_to_signeds!(shr_prec_properties_helper_signed);
}
