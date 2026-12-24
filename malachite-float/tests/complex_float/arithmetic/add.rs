// Copyright © 2026 Mikhail Hogrefe
//
// This file is part of Malachite.
//
// Malachite is free software: you can redistribute it and/or modify it under the terms of the GNU
// Lesser General Public License (LGPL) as published by the Free Software Foundation; either version
// 3 of the License, or (at your option) any later version. See <https://www.gnu.org/licenses/>.

use core::str::FromStr;
use malachite_base::num::logic::traits::SignificantBits;
use malachite_base::rounding_modes::RoundingMode::*;
use malachite_float::test_util::generators::{
    complex_float_gen, complex_float_pair_gen, complex_float_pair_part_precs_and_rms_gen_var_1,
    complex_float_pair_part_precs_gen, complex_float_pair_rms_gen_var_1,
};
use malachite_float::{ComparableComplexFloatRef, ComplexFloat};
use malachite_q::gaussian_rational::GaussianRational;
use std::cmp::Ordering::{self, *};
use std::cmp::max;

#[test]
fn test_add() {
    let test = |s, t, out: &str| {
        let x = ComplexFloat::from_str(s).unwrap();
        let y = ComplexFloat::from_str(t).unwrap();
        for z in [x.clone() + y.clone(), x.clone() + &y, &x + y.clone(), &x + &y] {
            assert!(z.is_valid());
            assert_eq!(ComparableComplexFloatRef(&z).to_string(), out);
        }
        let mut z = x.clone();
        z += y.clone();
        assert!(z.is_valid());
        assert_eq!(ComparableComplexFloatRef(&z).to_string(), out);
        let mut z = x;
        z += &y;
        assert!(z.is_valid());
        assert_eq!(ComparableComplexFloatRef(&z).to_string(), out);
    };
    test("0.0", "0.0", "0.0");
    test("1.5-2.0i", "0.5+3.0i", "2.0#2+1.0#2i");
    test("1.5-2.0i", "1.5-2.0i", "3.0#2-4.0#1i");
    test("1.5-2.0i", "-1.5+2.0i", "0.0");
    test("Infinity+1.0i", "-Infinity+1.0i", "NaN+2.0#1i");
    test("Infinity+1.0i", "Infinity-1.0i", "Infinity");
    test("NaN+1.0i", "1.0+2.0i", "NaN+4.0#1i");
    test("1.0+Infinity*i", "2.0+NaN*i", "4.0#1+NaN*i");
    test("1.0", "1.0i", "1.0#1+1.0#1i");
    test(
        "0.33333333-2.7182818i",
        "1.4142136+3.1415927i",
        "1.747546926#27+0.4233109057#27i",
    );
    test("-0.0-0.0i", "-0.0-0.0i", "-0.0-0.0i");
    test("-0.0-0.0i", "0.0", "0.0");
    test("0.0", "-0.0-0.0i", "0.0");
}

#[test]
fn test_add_prec_round() {
    let test = |s,
                t,
                prec_re: u64,
                prec_im: u64,
                rm_re,
                rm_im,
                out: &str,
                o_re_out: Ordering,
                o_im_out: Ordering| {
        let x = ComplexFloat::from_str(s).unwrap();
        let y = ComplexFloat::from_str(t).unwrap();
        for (z, o_re, o_im) in [
            x.clone()
                .add_prec_round(y.clone(), prec_re, prec_im, rm_re, rm_im),
            x.clone()
                .add_prec_round_val_ref(&y, prec_re, prec_im, rm_re, rm_im),
            x.add_prec_round_ref_val(y.clone(), prec_re, prec_im, rm_re, rm_im),
            x.add_prec_round_ref_ref(&y, prec_re, prec_im, rm_re, rm_im),
        ] {
            assert!(z.is_valid());
            assert_eq!(ComparableComplexFloatRef(&z).to_string(), out);
            assert_eq!((o_re, o_im), (o_re_out, o_im_out));
        }
        let mut z = x.clone();
        assert_eq!(
            z.add_prec_round_assign(y.clone(), prec_re, prec_im, rm_re, rm_im),
            (o_re_out, o_im_out)
        );
        assert!(z.is_valid());
        assert_eq!(ComparableComplexFloatRef(&z).to_string(), out);
        let mut z = x;
        assert_eq!(
            z.add_prec_round_assign_ref(&y, prec_re, prec_im, rm_re, rm_im),
            (o_re_out, o_im_out)
        );
        assert!(z.is_valid());
        assert_eq!(ComparableComplexFloatRef(&z).to_string(), out);
    };
    test(
        "0.33333333-2.7182818i",
        "1.4142136+3.1415927i",
        1,
        20,
        Floor,
        Ceiling,
        "1.0#1+0.42331123#20i",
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
        "2.0#1+0.42331076#20i",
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
        "1.0#1+0.42331123#20i",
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
        "2.0#1+0.42331076#20i",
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
        "2.0#1+0.42331076#20i",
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
        "1.7461#10+0.44#3i",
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
        "1.7480#10+0.38#3i",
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
        "1.7461#10+0.44#3i",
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
        "1.7480#10+0.44#3i",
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
        "1.7480#10+0.38#3i",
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
        "2.0#2+1.0#3i",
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
        "NaN+1.0#1i",
        Equal,
        Less,
    );
}

#[test]
fn test_add_prec() {
    let test =
        |s, t, prec_re: u64, prec_im: u64, out: &str, o_re_out: Ordering, o_im_out: Ordering| {
            let x = ComplexFloat::from_str(s).unwrap();
            let y = ComplexFloat::from_str(t).unwrap();
            for (z, o_re, o_im) in [
                x.clone().add_prec(y.clone(), prec_re, prec_im),
                x.clone().add_prec_val_ref(&y, prec_re, prec_im),
                x.add_prec_ref_val(y.clone(), prec_re, prec_im),
                x.add_prec_ref_ref(&y, prec_re, prec_im),
            ] {
                assert!(z.is_valid());
                assert_eq!(ComparableComplexFloatRef(&z).to_string(), out);
                assert_eq!((o_re, o_im), (o_re_out, o_im_out));
            }
            let mut z = x.clone();
            assert_eq!(
                z.add_prec_assign(y.clone(), prec_re, prec_im),
                (o_re_out, o_im_out)
            );
            assert!(z.is_valid());
            assert_eq!(ComparableComplexFloatRef(&z).to_string(), out);
            let mut z = x;
            assert_eq!(
                z.add_prec_assign_ref(&y, prec_re, prec_im),
                (o_re_out, o_im_out)
            );
            assert!(z.is_valid());
            assert_eq!(ComparableComplexFloatRef(&z).to_string(), out);
        };
    test(
        "0.33333333-2.7182818i",
        "1.4142136+3.1415927i",
        1,
        20,
        "2.0#1+0.42331076#20i",
        Greater,
        Less,
    );
    test(
        "0.33333333-2.7182818i",
        "1.4142136+3.1415927i",
        10,
        3,
        "1.7480#10+0.44#3i",
        Greater,
        Greater,
    );
    test(
        "0.33333333-2.7182818i",
        "1.4142136+3.1415927i",
        100,
        1,
        "1.7475469261407852172851562500000#100+0.50#1i",
        Equal,
        Greater,
    );
    test(
        "Infinity+1.0i",
        "-Infinity+0.75i",
        5,
        1,
        "NaN+2.0#1i",
        Equal,
        Greater,
    );
}

#[test]
fn test_add_round() {
    let test = |s, t, rm_re, rm_im, out: &str, o_re_out: Ordering, o_im_out: Ordering| {
        let x = ComplexFloat::from_str(s).unwrap();
        let y = ComplexFloat::from_str(t).unwrap();
        for (z, o_re, o_im) in [
            x.clone().add_round(y.clone(), rm_re, rm_im),
            x.clone().add_round_val_ref(&y, rm_re, rm_im),
            x.add_round_ref_val(y.clone(), rm_re, rm_im),
            x.add_round_ref_ref(&y, rm_re, rm_im),
        ] {
            assert!(z.is_valid());
            assert_eq!(ComparableComplexFloatRef(&z).to_string(), out);
            assert_eq!((o_re, o_im), (o_re_out, o_im_out));
        }
        let mut z = x.clone();
        assert_eq!(
            z.add_round_assign(y.clone(), rm_re, rm_im),
            (o_re_out, o_im_out)
        );
        assert!(z.is_valid());
        assert_eq!(ComparableComplexFloatRef(&z).to_string(), out);
        let mut z = x;
        assert_eq!(
            z.add_round_assign_ref(&y, rm_re, rm_im),
            (o_re_out, o_im_out)
        );
        assert!(z.is_valid());
        assert_eq!(ComparableComplexFloatRef(&z).to_string(), out);
    };
    test(
        "0.33333333-2.7182818i",
        "1.4142136+3.1415927i",
        Floor,
        Ceiling,
        "1.747546926#27+0.4233109057#27i",
        Equal,
        Equal,
    );
    test(
        "0.33333333-2.7182818i",
        "1.4142136+3.1415927i",
        Ceiling,
        Down,
        "1.747546926#27+0.4233109057#27i",
        Equal,
        Equal,
    );
    test(
        "0.33333333-2.7182818i",
        "1.4142136+3.1415927i",
        Down,
        Up,
        "1.747546926#27+0.4233109057#27i",
        Equal,
        Equal,
    );
    test(
        "0.33333333-2.7182818i",
        "1.4142136+3.1415927i",
        Up,
        Nearest,
        "1.747546926#27+0.4233109057#27i",
        Equal,
        Equal,
    );
    test(
        "0.33333333-2.7182818i",
        "1.4142136+3.1415927i",
        Nearest,
        Floor,
        "1.747546926#27+0.4233109057#27i",
        Equal,
        Equal,
    );
    test(
        "1.5-2.0i",
        "0.5-2.0i",
        Exact,
        Exact,
        "2.0#2-4.0#1i",
        Equal,
        Equal,
    );
}

#[test]
#[should_panic]
fn add_prec_round_fail_1() {
    let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    let y = ComplexFloat::from_str("1.4142136+3.1415927i").unwrap();
    x.add_prec_round(y, 0, 5, Floor, Floor);
}

#[test]
#[should_panic]
fn add_prec_round_ref_ref_fail_1() {
    let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    let y = ComplexFloat::from_str("1.4142136+3.1415927i").unwrap();
    x.add_prec_round_ref_ref(&y, 0, 5, Floor, Floor);
}

#[test]
#[should_panic]
fn add_prec_round_assign_fail_1() {
    let mut x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    let y = ComplexFloat::from_str("1.4142136+3.1415927i").unwrap();
    x.add_prec_round_assign(y, 0, 5, Floor, Floor);
}

#[test]
#[should_panic]
fn add_prec_round_fail_2() {
    let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    let y = ComplexFloat::from_str("1.4142136+3.1415927i").unwrap();
    x.add_prec_round(y, 5, 0, Floor, Floor);
}

#[test]
#[should_panic]
fn add_prec_round_ref_ref_fail_2() {
    let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    let y = ComplexFloat::from_str("1.4142136+3.1415927i").unwrap();
    x.add_prec_round_ref_ref(&y, 5, 0, Floor, Floor);
}

#[test]
#[should_panic]
fn add_prec_round_assign_fail_2() {
    let mut x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    let y = ComplexFloat::from_str("1.4142136+3.1415927i").unwrap();
    x.add_prec_round_assign(y, 5, 0, Floor, Floor);
}

#[test]
#[should_panic]
fn add_prec_round_fail_3() {
    let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    let y = ComplexFloat::from_str("1.4142136+3.1415927i").unwrap();
    x.add_prec_round(y, 1, 100, Exact, Floor);
}

#[test]
#[should_panic]
fn add_prec_round_ref_ref_fail_3() {
    let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    let y = ComplexFloat::from_str("1.4142136+3.1415927i").unwrap();
    x.add_prec_round_ref_ref(&y, 1, 100, Exact, Floor);
}

#[test]
#[should_panic]
fn add_prec_round_assign_fail_3() {
    let mut x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    let y = ComplexFloat::from_str("1.4142136+3.1415927i").unwrap();
    x.add_prec_round_assign(y, 1, 100, Exact, Floor);
}

#[test]
#[should_panic]
fn add_prec_round_fail_4() {
    let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    let y = ComplexFloat::from_str("1.4142136+3.1415927i").unwrap();
    x.add_prec_round(y, 100, 1, Floor, Exact);
}

#[test]
#[should_panic]
fn add_prec_round_ref_ref_fail_4() {
    let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    let y = ComplexFloat::from_str("1.4142136+3.1415927i").unwrap();
    x.add_prec_round_ref_ref(&y, 100, 1, Floor, Exact);
}

#[test]
#[should_panic]
fn add_prec_round_assign_fail_4() {
    let mut x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    let y = ComplexFloat::from_str("1.4142136+3.1415927i").unwrap();
    x.add_prec_round_assign(y, 100, 1, Floor, Exact);
}

#[test]
#[should_panic]
fn add_prec_fail_1() {
    let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    let y = ComplexFloat::from_str("1.4142136+3.1415927i").unwrap();
    x.add_prec(y, 0, 5);
}

#[test]
#[should_panic]
fn add_prec_ref_ref_fail_1() {
    let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    let y = ComplexFloat::from_str("1.4142136+3.1415927i").unwrap();
    x.add_prec_ref_ref(&y, 0, 5);
}

#[test]
#[should_panic]
fn add_prec_assign_fail_1() {
    let mut x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    let y = ComplexFloat::from_str("1.4142136+3.1415927i").unwrap();
    x.add_prec_assign(y, 0, 5);
}

#[test]
#[should_panic]
fn add_prec_fail_2() {
    let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    let y = ComplexFloat::from_str("1.4142136+3.1415927i").unwrap();
    x.add_prec(y, 5, 0);
}

#[test]
#[should_panic]
fn add_prec_ref_ref_fail_2() {
    let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    let y = ComplexFloat::from_str("1.4142136+3.1415927i").unwrap();
    x.add_prec_ref_ref(&y, 5, 0);
}

#[test]
#[should_panic]
fn add_prec_assign_fail_2() {
    let mut x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    let y = ComplexFloat::from_str("1.4142136+3.1415927i").unwrap();
    x.add_prec_assign(y, 5, 0);
}

#[test]
#[should_panic]
fn add_round_fail_1() {
    let x = ComplexFloat::from_str("1.0+1.0i").unwrap();
    let y = ComplexFloat::from_str("0.75+0.75i").unwrap();
    x.add_round(y, Exact, Floor);
}

#[test]
#[should_panic]
fn add_round_ref_ref_fail_1() {
    let x = ComplexFloat::from_str("1.0+1.0i").unwrap();
    let y = ComplexFloat::from_str("0.75+0.75i").unwrap();
    x.add_round_ref_ref(&y, Exact, Floor);
}

#[test]
#[should_panic]
fn add_round_assign_fail_1() {
    let mut x = ComplexFloat::from_str("1.0+1.0i").unwrap();
    let y = ComplexFloat::from_str("0.75+0.75i").unwrap();
    x.add_round_assign(y, Exact, Floor);
}

#[test]
#[should_panic]
fn add_round_fail_2() {
    let x = ComplexFloat::from_str("1.0+1.0i").unwrap();
    let y = ComplexFloat::from_str("0.75+0.75i").unwrap();
    x.add_round(y, Floor, Exact);
}

#[test]
#[should_panic]
fn add_round_ref_ref_fail_2() {
    let x = ComplexFloat::from_str("1.0+1.0i").unwrap();
    let y = ComplexFloat::from_str("0.75+0.75i").unwrap();
    x.add_round_ref_ref(&y, Floor, Exact);
}

#[test]
#[should_panic]
fn add_round_assign_fail_2() {
    let mut x = ComplexFloat::from_str("1.0+1.0i").unwrap();
    let y = ComplexFloat::from_str("0.75+0.75i").unwrap();
    x.add_round_assign(y, Floor, Exact);
}

#[test]
fn add_prec_round_properties() {
    complex_float_pair_part_precs_and_rms_gen_var_1().test_properties(
        |(x, y, prec_re, prec_im, rm_re, rm_im)| {
            let (z, o_re, o_im) = x.add_prec_round_ref_ref(&y, prec_re, prec_im, rm_re, rm_im);
            let (w, p_re, p_im) =
                x.clone()
                    .add_prec_round(y.clone(), prec_re, prec_im, rm_re, rm_im);
            assert!(z.is_valid());
            assert_eq!(ComparableComplexFloatRef(&z), ComparableComplexFloatRef(&w));
            assert_eq!((o_re, o_im), (p_re, p_im));
            let (w, p_re, p_im) = x
                .clone()
                .add_prec_round_val_ref(&y, prec_re, prec_im, rm_re, rm_im);
            assert!(z.is_valid());
            assert_eq!(ComparableComplexFloatRef(&z), ComparableComplexFloatRef(&w));
            assert_eq!((o_re, o_im), (p_re, p_im));
            let (w, p_re, p_im) =
                x.add_prec_round_ref_val(y.clone(), prec_re, prec_im, rm_re, rm_im);
            assert!(z.is_valid());
            assert_eq!(ComparableComplexFloatRef(&z), ComparableComplexFloatRef(&w));
            assert_eq!((o_re, o_im), (p_re, p_im));
            let mut w = x.clone();
            let os = w.add_prec_round_assign(y.clone(), prec_re, prec_im, rm_re, rm_im);
            assert!(w.is_valid());
            assert!(z.is_valid());
            assert_eq!(ComparableComplexFloatRef(&z), ComparableComplexFloatRef(&w));
            assert_eq!((o_re, o_im), os);
            let mut w = x.clone();
            let os = w.add_prec_round_assign_ref(&y, prec_re, prec_im, rm_re, rm_im);
            assert!(w.is_valid());
            assert!(z.is_valid());
            assert_eq!(ComparableComplexFloatRef(&z), ComparableComplexFloatRef(&w));
            assert_eq!((o_re, o_im), os);

            // - each part is the result for the parts
            let (real, p_re) = x.real.add_prec_round_ref_ref(&y.real, prec_re, rm_re);
            let (imaginary, p_im) =
                x.imaginary
                    .add_prec_round_ref_ref(&y.imaginary, prec_im, rm_im);
            let w = ComplexFloat { real, imaginary };
            assert!(z.is_valid());
            assert_eq!(ComparableComplexFloatRef(&z), ComparableComplexFloatRef(&w));
            assert_eq!((o_re, o_im), (p_re, p_im));
            // - addition is commutative
            let (w, p_re, p_im) = y.add_prec_round_ref_ref(&x, prec_re, prec_im, rm_re, rm_im);
            assert!(z.is_valid());
            assert_eq!(ComparableComplexFloatRef(&z), ComparableComplexFloatRef(&w));
            assert_eq!((o_re, o_im), (p_re, p_im));
            if rm_re == Nearest && rm_im == Nearest {
                let (w, p_re, p_im) = x.add_prec_ref_ref(&y, prec_re, prec_im);
                assert!(z.is_valid());
                assert_eq!(ComparableComplexFloatRef(&z), ComparableComplexFloatRef(&w));
                assert_eq!((o_re, o_im), (p_re, p_im));
            }
            // - swapping the parts swaps the results
            let (w, p_re, p_im) = ComplexFloat {
                real: x.imaginary.clone(),
                imaginary: x.real.clone(),
            }
            .add_prec_round(
                ComplexFloat {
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
                ComparableComplexFloatRef(&z),
                ComparableComplexFloatRef(
                    &(ComplexFloat {
                        real: w.imaginary,
                        imaginary: w.real
                    })
                )
            );
            // - the sum of two finite values, computed exactly and then rounded, except that a zero
            //   part
            // may have a different sign
            if let (Ok(p), Ok(q)) = (
                GaussianRational::try_from(&x),
                GaussianRational::try_from(&y),
            ) {
                let (w, p_re, p_im) = ComplexFloat::from_gaussian_rational_prec_round(
                    p + q,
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
fn add_prec_properties() {
    complex_float_pair_part_precs_gen().test_properties(|(x, y, prec_re, prec_im)| {
        let (z, o_re, o_im) = x.add_prec_ref_ref(&y, prec_re, prec_im);
        let (w, p_re, p_im) = x.clone().add_prec(y.clone(), prec_re, prec_im);
        assert!(z.is_valid());
        assert_eq!(ComparableComplexFloatRef(&z), ComparableComplexFloatRef(&w));
        assert_eq!((o_re, o_im), (p_re, p_im));
        let (w, p_re, p_im) = x.clone().add_prec_val_ref(&y, prec_re, prec_im);
        assert!(z.is_valid());
        assert_eq!(ComparableComplexFloatRef(&z), ComparableComplexFloatRef(&w));
        assert_eq!((o_re, o_im), (p_re, p_im));
        let (w, p_re, p_im) = x.add_prec_ref_val(y.clone(), prec_re, prec_im);
        assert!(z.is_valid());
        assert_eq!(ComparableComplexFloatRef(&z), ComparableComplexFloatRef(&w));
        assert_eq!((o_re, o_im), (p_re, p_im));
        let mut w = x.clone();
        let os = w.add_prec_assign(y.clone(), prec_re, prec_im);
        assert!(w.is_valid());
        assert!(z.is_valid());
        assert_eq!(ComparableComplexFloatRef(&z), ComparableComplexFloatRef(&w));
        assert_eq!((o_re, o_im), os);
        let mut w = x.clone();
        let os = w.add_prec_assign_ref(&y, prec_re, prec_im);
        assert!(w.is_valid());
        assert!(z.is_valid());
        assert_eq!(ComparableComplexFloatRef(&z), ComparableComplexFloatRef(&w));
        assert_eq!((o_re, o_im), os);

        // - each part is the result for the parts
        let (real, p_re) = x.real.add_prec_ref_ref(&y.real, prec_re);
        let (imaginary, p_im) = x.imaginary.add_prec_ref_ref(&y.imaginary, prec_im);
        let w = ComplexFloat { real, imaginary };
        assert!(z.is_valid());
        assert_eq!(ComparableComplexFloatRef(&z), ComparableComplexFloatRef(&w));
        assert_eq!((o_re, o_im), (p_re, p_im));
        // - addition is commutative
        let (w, p_re, p_im) = y.add_prec_ref_ref(&x, prec_re, prec_im);
        assert!(z.is_valid());
        assert_eq!(ComparableComplexFloatRef(&z), ComparableComplexFloatRef(&w));
        assert_eq!((o_re, o_im), (p_re, p_im));
        // - the sum of two finite values, computed exactly and then rounded, except that a zero
        //   part
        // may have a different sign
        if let (Ok(p), Ok(q)) = (
            GaussianRational::try_from(&x),
            GaussianRational::try_from(&y),
        ) {
            let (w, p_re, p_im) =
                ComplexFloat::from_gaussian_rational_prec(p + q, prec_re, prec_im);
            assert_eq!((o_re, o_im), (p_re, p_im));
            assert_eq!(z, w);
            assert_eq!(z.real.get_prec(), w.real.get_prec());
            assert_eq!(z.imaginary.get_prec(), w.imaginary.get_prec());
        }
    });
}

#[test]
fn add_round_properties() {
    complex_float_pair_rms_gen_var_1().test_properties(|(x, y, rm_re, rm_im)| {
        let (z, o_re, o_im) = x.add_round_ref_ref(&y, rm_re, rm_im);
        let (w, p_re, p_im) = x.clone().add_round(y.clone(), rm_re, rm_im);
        assert!(z.is_valid());
        assert_eq!(ComparableComplexFloatRef(&z), ComparableComplexFloatRef(&w));
        assert_eq!((o_re, o_im), (p_re, p_im));
        let (w, p_re, p_im) = x.clone().add_round_val_ref(&y, rm_re, rm_im);
        assert!(z.is_valid());
        assert_eq!(ComparableComplexFloatRef(&z), ComparableComplexFloatRef(&w));
        assert_eq!((o_re, o_im), (p_re, p_im));
        let (w, p_re, p_im) = x.add_round_ref_val(y.clone(), rm_re, rm_im);
        assert!(z.is_valid());
        assert_eq!(ComparableComplexFloatRef(&z), ComparableComplexFloatRef(&w));
        assert_eq!((o_re, o_im), (p_re, p_im));
        let mut w = x.clone();
        let os = w.add_round_assign(y.clone(), rm_re, rm_im);
        assert!(w.is_valid());
        assert!(z.is_valid());
        assert_eq!(ComparableComplexFloatRef(&z), ComparableComplexFloatRef(&w));
        assert_eq!((o_re, o_im), os);
        let mut w = x.clone();
        let os = w.add_round_assign_ref(&y, rm_re, rm_im);
        assert!(w.is_valid());
        assert!(z.is_valid());
        assert_eq!(ComparableComplexFloatRef(&z), ComparableComplexFloatRef(&w));
        assert_eq!((o_re, o_im), os);

        // - each part is the result for the parts
        let (real, p_re) = x.real.add_round_ref_ref(&y.real, rm_re);
        let (imaginary, p_im) = x.imaginary.add_round_ref_ref(&y.imaginary, rm_im);
        let w = ComplexFloat { real, imaginary };
        assert!(z.is_valid());
        assert_eq!(ComparableComplexFloatRef(&z), ComparableComplexFloatRef(&w));
        assert_eq!((o_re, o_im), (p_re, p_im));
        // - addition is commutative
        let (w, p_re, p_im) = y.add_round_ref_ref(&x, rm_re, rm_im);
        assert!(z.is_valid());
        assert_eq!(ComparableComplexFloatRef(&z), ComparableComplexFloatRef(&w));
        assert_eq!((o_re, o_im), (p_re, p_im));
        if rm_re == Nearest && rm_im == Nearest {
            assert_eq!(
                ComparableComplexFloatRef(&z),
                ComparableComplexFloatRef(&(&x + &y))
            );
        }
        // - the precisions are the maximum ones
        let (w, p_re, p_im) = x.add_prec_round_ref_ref(
            &y,
            max(x.real.significant_bits(), y.real.significant_bits()),
            max(
                x.imaginary.significant_bits(),
                y.imaginary.significant_bits(),
            ),
            rm_re,
            rm_im,
        );
        assert!(z.is_valid());
        assert_eq!(ComparableComplexFloatRef(&z), ComparableComplexFloatRef(&w));
        assert_eq!((o_re, o_im), (p_re, p_im));
    });
}

#[test]
fn add_properties() {
    complex_float_pair_gen().test_properties(|(x, y)| {
        let z = &x + &y;
        assert!(z.is_valid());
        assert_eq!(
            ComparableComplexFloatRef(&(x.clone() + y.clone())),
            ComparableComplexFloatRef(&z)
        );
        assert_eq!(
            ComparableComplexFloatRef(&(x.clone() + &y)),
            ComparableComplexFloatRef(&z)
        );
        assert_eq!(
            ComparableComplexFloatRef(&(&x + y.clone())),
            ComparableComplexFloatRef(&z)
        );
        let mut w = x.clone();
        w += y.clone();
        assert!(w.is_valid());
        assert_eq!(ComparableComplexFloatRef(&w), ComparableComplexFloatRef(&z));
        let mut w = x.clone();
        w += &y;
        assert!(w.is_valid());
        assert_eq!(ComparableComplexFloatRef(&w), ComparableComplexFloatRef(&z));

        // - each part is the sum of the parts
        let w = ComplexFloat {
            real: &x.real + &y.real,
            imaginary: &x.imaginary + &y.imaginary,
        };
        assert_eq!(ComparableComplexFloatRef(&w), ComparableComplexFloatRef(&z));
        assert_eq!(
            ComparableComplexFloatRef(&z),
            ComparableComplexFloatRef(&(&y + &x))
        );
    });

    complex_float_gen().test_properties(|x| {
        let z = &x + &-&x;
        for (p, q) in [(&x.real, &z.real), (&x.imaginary, &z.imaginary)] {
            if p.is_finite() {
                assert_eq!(*q, 0u32);
            } else {
                assert!(q.is_nan());
            }
        }
        // - doubling
        assert_eq!(
            ComparableComplexFloatRef(&(&x + &x)),
            ComparableComplexFloatRef(&(&x << 1u32))
        );
    });
}
