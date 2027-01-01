// Copyright © 2027 Mikhail Hogrefe
//
// This file is part of Malachite.
//
// Malachite is free software: you can redistribute it and/or modify it under the terms of the GNU
// Lesser General Public License (LGPL) as published by the Free Software Foundation; either version
// 3 of the License, or (at your option) any later version. See <https://www.gnu.org/licenses/>.

use core::str::FromStr;
use malachite_base::num::logic::traits::SignificantBits;
use malachite_base::oracle_row;
use malachite_base::rounding_modes::RoundingMode::{self, *};
use malachite_float::test_util::generators::{
    complex_float_gaussian_rational_ln_beta_part_precs_and_rms_gen,
    complex_float_gaussian_rational_ln_beta_rms_gen,
    complex_float_gaussian_rational_part_precs_gen,
};
use malachite_float::{ComparableFloatRef, ComplexFloat};
use malachite_q::gaussian_rational::GaussianRational;
use std::cmp::Ordering::{self, *};
use std::cmp::max;

#[test]
fn test_ln_abs_beta_complex_float_gaussian_rational_prec_round() {
    let test = |s, t, prec: u64, rm: RoundingMode, out: &str, o_out: Ordering| {
        let x = ComplexFloat::from_str(s).unwrap();
        let y = GaussianRational::from_str(t).unwrap();
        let (z, o) = x.ln_abs_beta_complex_float_gaussian_rational_prec_round_ref_ref(&y, prec, rm);
        oracle_row!(
            "azurite",
            "az_complex_float",
            "({:#x}).ln_abs_beta_complex_float_gaussian_rational_prec_round_ref_ref({}, {prec}, {rm}) = ({:#x}, {o:?})",
            malachite_float::ComparableComplexFloatRef(&x),
            y,
            ComparableFloatRef(&z)
        );
        assert!(z.is_valid());
        assert_eq!(o, o_out);
        for (z, o) in [
            x.clone()
                .ln_abs_beta_complex_float_gaussian_rational_prec_round(y.clone(), prec, rm),
            x.clone()
                .ln_abs_beta_complex_float_gaussian_rational_prec_round_val_ref(&y, prec, rm),
            x.ln_abs_beta_complex_float_gaussian_rational_prec_round_ref_val(y.clone(), prec, rm),
            x.ln_abs_beta_complex_float_gaussian_rational_prec_round_ref_ref(&y, prec, rm),
        ] {
            assert!(z.is_valid());
            assert_eq!(ComparableFloatRef(&z).to_string(), out);
            assert_eq!(o, o_out);
        }
    };
    test("0.33333333-2.7182818i", "3/2+i/3", 1, Floor, "-4.0#1", Less);
    test(
        "0.33333333-2.7182818i",
        "3/2+i/3",
        1,
        Ceiling,
        "-2.0#1",
        Greater,
    );
    test(
        "0.33333333-2.7182818i",
        "3/2+i/3",
        1,
        Down,
        "-2.0#1",
        Greater,
    );
    test("0.33333333-2.7182818i", "3/2+i/3", 1, Up, "-4.0#1", Less);
    test(
        "0.33333333-2.7182818i",
        "3/2+i/3",
        1,
        Nearest,
        "-2.0#1",
        Greater,
    );
    test(
        "0.33333333-2.7182818i",
        "3/2+i/3",
        10,
        Floor,
        "-2.0781#10",
        Less,
    );
    test(
        "0.33333333-2.7182818i",
        "3/2+i/3",
        10,
        Ceiling,
        "-2.0742#10",
        Greater,
    );
    test(
        "0.33333333-2.7182818i",
        "3/2+i/3",
        10,
        Down,
        "-2.0742#10",
        Greater,
    );
    test(
        "0.33333333-2.7182818i",
        "3/2+i/3",
        10,
        Up,
        "-2.0781#10",
        Less,
    );
    test(
        "0.33333333-2.7182818i",
        "3/2+i/3",
        10,
        Nearest,
        "-2.0781#10",
        Less,
    );
    test(
        "0.33333333-2.7182818i",
        "3/2+i/3",
        53,
        Floor,
        "-2.0765266201027930#53",
        Less,
    );
    test(
        "0.33333333-2.7182818i",
        "3/2+i/3",
        53,
        Ceiling,
        "-2.0765266201027925#53",
        Greater,
    );
    test(
        "0.33333333-2.7182818i",
        "3/2+i/3",
        53,
        Down,
        "-2.0765266201027925#53",
        Greater,
    );
    test(
        "0.33333333-2.7182818i",
        "3/2+i/3",
        53,
        Up,
        "-2.0765266201027930#53",
        Less,
    );
    test(
        "0.33333333-2.7182818i",
        "3/2+i/3",
        53,
        Nearest,
        "-2.0765266201027930#53",
        Less,
    );
    test("-3.1415927+0.1i", "5/2-4i/7", 1, Floor, "-1.0#1", Less);
    test(
        "-3.1415927+0.1i",
        "5/2-4i/7",
        1,
        Ceiling,
        "-0.50#1",
        Greater,
    );
    test("-3.1415927+0.1i", "5/2-4i/7", 1, Down, "-0.50#1", Greater);
    test("-3.1415927+0.1i", "5/2-4i/7", 1, Up, "-1.0#1", Less);
    test(
        "-3.1415927+0.1i",
        "5/2-4i/7",
        1,
        Nearest,
        "-0.50#1",
        Greater,
    );
    test(
        "-3.1415927+0.1i",
        "5/2-4i/7",
        10,
        Floor,
        "-0.52832#10",
        Less,
    );
    test(
        "-3.1415927+0.1i",
        "5/2-4i/7",
        10,
        Ceiling,
        "-0.52734#10",
        Greater,
    );
    test(
        "-3.1415927+0.1i",
        "5/2-4i/7",
        10,
        Down,
        "-0.52734#10",
        Greater,
    );
    test("-3.1415927+0.1i", "5/2-4i/7", 10, Up, "-0.52832#10", Less);
    test(
        "-3.1415927+0.1i",
        "5/2-4i/7",
        10,
        Nearest,
        "-0.52734#10",
        Greater,
    );
    test(
        "-3.1415927+0.1i",
        "5/2-4i/7",
        53,
        Floor,
        "-0.52747117849906311#53",
        Less,
    );
    test(
        "-3.1415927+0.1i",
        "5/2-4i/7",
        53,
        Ceiling,
        "-0.52747117849906300#53",
        Greater,
    );
    test(
        "-3.1415927+0.1i",
        "5/2-4i/7",
        53,
        Down,
        "-0.52747117849906300#53",
        Greater,
    );
    test(
        "-3.1415927+0.1i",
        "5/2-4i/7",
        53,
        Up,
        "-0.52747117849906311#53",
        Less,
    );
    test(
        "-3.1415927+0.1i",
        "5/2-4i/7",
        53,
        Nearest,
        "-0.52747117849906300#53",
        Greater,
    );
    test("0.0", "1/3+i", 10, Nearest, "NaN", Equal);
    test("1.5+0.5i", "-2", 10, Nearest, "NaN", Equal);
    test("NaN", "1/3", 10, Nearest, "NaN", Equal);
    test("1.0+Infinity*i", "1/3", 10, Nearest, "NaN", Equal);
    test("Infinity", "1/3", 10, Nearest, "NaN", Equal);
    test("1.5", "2/3", 10, Nearest, "0.10327#10", Greater);
    test("1.5-0.0i", "2/3", 10, Nearest, "0.10327#10", Greater);
    test("1.5+0.5i", "-3/2-i/2", 10, Exact, "-Infinity", Equal);
    test("0.75+1.0i", "5/4", 20, Nearest, "-0.45527315#20", Greater);
    test("2.0", "1/3+i/3", 20, Nearest, "0.43404436#20", Greater);
    test(
        "1.0+1.0e-10000i",
        "1/3+i",
        20,
        Nearest,
        "-0.052680254#20",
        Greater,
    );
    test("1.0e-10000i", "1/3", 20, Nearest, "23025.844#20", Less);
    test("1.0e1000+1.0i", "1/3+i", 20, Nearest, "-768.17383#20", Less);
    test("1.0i", "4-i", 20, Nearest, "-0.79102039#20", Greater);
}

#[test]
fn test_ln_abs_beta_complex_float_gaussian_rational_prec() {
    let test = |s, t, prec: u64, out: &str, o_out: Ordering| {
        let x = ComplexFloat::from_str(s).unwrap();
        let y = GaussianRational::from_str(t).unwrap();
        for (z, o) in [
            x.clone()
                .ln_abs_beta_complex_float_gaussian_rational_prec(y.clone(), prec),
            x.clone()
                .ln_abs_beta_complex_float_gaussian_rational_prec_val_ref(&y, prec),
            x.ln_abs_beta_complex_float_gaussian_rational_prec_ref_val(y.clone(), prec),
            x.ln_abs_beta_complex_float_gaussian_rational_prec_ref_ref(&y, prec),
        ] {
            assert!(z.is_valid());
            assert_eq!(ComparableFloatRef(&z).to_string(), out);
            assert_eq!(o, o_out);
        }
    };
    test("0.33333333-2.7182818i", "3/2+i/3", 1, "-2.0#1", Greater);
    test("0.33333333-2.7182818i", "3/2+i/3", 10, "-2.0781#10", Less);
    test(
        "0.33333333-2.7182818i",
        "3/2+i/3",
        53,
        "-2.0765266201027930#53",
        Less,
    );
    test("-3.1415927+0.1i", "5/2-4i/7", 1, "-0.50#1", Greater);
    test("-3.1415927+0.1i", "5/2-4i/7", 10, "-0.52734#10", Greater);
    test(
        "-3.1415927+0.1i",
        "5/2-4i/7",
        53,
        "-0.52747117849906300#53",
        Greater,
    );
    test("0.0", "1/3+i", 10, "NaN", Equal);
    test("1.5+0.5i", "-2", 10, "NaN", Equal);
    test("NaN", "1/3", 10, "NaN", Equal);
    test("1.0+Infinity*i", "1/3", 10, "NaN", Equal);
    test("Infinity", "1/3", 10, "NaN", Equal);
    test("1.5", "2/3", 10, "0.10327#10", Greater);
    test("1.5-0.0i", "2/3", 10, "0.10327#10", Greater);
    test("0.5", "1", 10, "0.69336#10", Greater);
    test("1.0+1.0i", "1", 10, "-0.34668#10", Less);
    test("1.5+0.5i", "-3/2-i/2", 10, "-Infinity", Equal);
    test("1.0i", "4-i", 20, "-0.79102039#20", Greater);
    test("0.75+1.0i", "5/4", 20, "-0.45527315#20", Greater);
}

#[test]
fn test_ln_abs_beta_complex_float_gaussian_rational_round() {
    let test = |s, t, rm: RoundingMode, out: &str, o_out: Ordering| {
        let x = ComplexFloat::from_str(s).unwrap();
        let y = GaussianRational::from_str(t).unwrap();
        for (z, o) in [
            x.clone()
                .ln_abs_beta_complex_float_gaussian_rational_round(y.clone(), rm),
            x.clone()
                .ln_abs_beta_complex_float_gaussian_rational_round_val_ref(&y, rm),
            x.ln_abs_beta_complex_float_gaussian_rational_round_ref_val(y.clone(), rm),
            x.ln_abs_beta_complex_float_gaussian_rational_round_ref_ref(&y, rm),
        ] {
            assert!(z.is_valid());
            assert_eq!(ComparableFloatRef(&z).to_string(), out);
            assert_eq!(o, o_out);
        }
    };
    test(
        "0.33333333-2.7182818i",
        "3/2+i/3",
        Floor,
        "-2.076526642#27",
        Less,
    );
    test(
        "0.33333333-2.7182818i",
        "3/2+i/3",
        Ceiling,
        "-2.076526612#27",
        Greater,
    );
    test(
        "0.33333333-2.7182818i",
        "3/2+i/3",
        Down,
        "-2.076526612#27",
        Greater,
    );
    test(
        "0.33333333-2.7182818i",
        "3/2+i/3",
        Up,
        "-2.076526642#27",
        Less,
    );
    test(
        "0.33333333-2.7182818i",
        "3/2+i/3",
        Nearest,
        "-2.076526612#27",
        Greater,
    );
    test(
        "-3.1415927+0.1i",
        "5/2-4i/7",
        Floor,
        "-0.5274711847#27",
        Less,
    );
    test(
        "-3.1415927+0.1i",
        "5/2-4i/7",
        Ceiling,
        "-0.5274711773#27",
        Greater,
    );
    test(
        "-3.1415927+0.1i",
        "5/2-4i/7",
        Down,
        "-0.5274711773#27",
        Greater,
    );
    test("-3.1415927+0.1i", "5/2-4i/7", Up, "-0.5274711847#27", Less);
    test(
        "-3.1415927+0.1i",
        "5/2-4i/7",
        Nearest,
        "-0.5274711773#27",
        Greater,
    );
    test("0.5", "1", Floor, "0.50#1", Less);
    test("0.5", "1", Ceiling, "1.0#1", Greater);
    test("0.5", "1", Down, "0.50#1", Less);
    test("0.5", "1", Up, "1.0#1", Greater);
    test("0.5", "1", Nearest, "0.50#1", Less);
    test("0.0", "3/2", Floor, "NaN", Equal);
    test("0.0", "3/2", Ceiling, "NaN", Equal);
    test("0.0", "3/2", Down, "NaN", Equal);
    test("0.0", "3/2", Up, "NaN", Equal);
    test("0.0", "3/2", Nearest, "NaN", Equal);
}

#[test]
#[should_panic]
fn ln_abs_beta_complex_float_gaussian_rational_prec_round_fail_1() {
    let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    let y = GaussianRational::from_str("3/2+i/3").unwrap();
    x.ln_abs_beta_complex_float_gaussian_rational_prec_round(y, 0, Floor);
}

#[test]
#[should_panic]
fn ln_abs_beta_complex_float_gaussian_rational_prec_round_val_ref_fail_1() {
    let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    let y = GaussianRational::from_str("3/2+i/3").unwrap();
    x.ln_abs_beta_complex_float_gaussian_rational_prec_round_val_ref(&y, 0, Floor);
}

#[test]
#[should_panic]
fn ln_abs_beta_complex_float_gaussian_rational_prec_round_ref_val_fail_1() {
    let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    let y = GaussianRational::from_str("3/2+i/3").unwrap();
    x.ln_abs_beta_complex_float_gaussian_rational_prec_round_ref_val(y, 0, Floor);
}

#[test]
#[should_panic]
fn ln_abs_beta_complex_float_gaussian_rational_prec_round_ref_ref_fail_1() {
    let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    let y = GaussianRational::from_str("3/2+i/3").unwrap();
    x.ln_abs_beta_complex_float_gaussian_rational_prec_round_ref_ref(&y, 0, Floor);
}

#[test]
#[should_panic]
fn ln_abs_beta_complex_float_gaussian_rational_prec_round_fail_2() {
    let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    let y = GaussianRational::from_str("3/2+i/3").unwrap();
    x.ln_abs_beta_complex_float_gaussian_rational_prec_round(y, 10, Exact);
}

#[test]
#[should_panic]
fn ln_abs_beta_complex_float_gaussian_rational_prec_round_val_ref_fail_2() {
    let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    let y = GaussianRational::from_str("3/2+i/3").unwrap();
    x.ln_abs_beta_complex_float_gaussian_rational_prec_round_val_ref(&y, 10, Exact);
}

#[test]
#[should_panic]
fn ln_abs_beta_complex_float_gaussian_rational_prec_round_ref_val_fail_2() {
    let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    let y = GaussianRational::from_str("3/2+i/3").unwrap();
    x.ln_abs_beta_complex_float_gaussian_rational_prec_round_ref_val(y, 10, Exact);
}

#[test]
#[should_panic]
fn ln_abs_beta_complex_float_gaussian_rational_prec_round_ref_ref_fail_2() {
    let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    let y = GaussianRational::from_str("3/2+i/3").unwrap();
    x.ln_abs_beta_complex_float_gaussian_rational_prec_round_ref_ref(&y, 10, Exact);
}

#[test]
#[should_panic]
fn ln_abs_beta_complex_float_gaussian_rational_prec_fail() {
    let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    let y = GaussianRational::from_str("3/2+i/3").unwrap();
    x.ln_abs_beta_complex_float_gaussian_rational_prec(y, 0);
}

#[test]
#[should_panic]
fn ln_abs_beta_complex_float_gaussian_rational_prec_val_ref_fail() {
    let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    let y = GaussianRational::from_str("3/2+i/3").unwrap();
    x.ln_abs_beta_complex_float_gaussian_rational_prec_val_ref(&y, 0);
}

#[test]
#[should_panic]
fn ln_abs_beta_complex_float_gaussian_rational_prec_ref_val_fail() {
    let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    let y = GaussianRational::from_str("3/2+i/3").unwrap();
    x.ln_abs_beta_complex_float_gaussian_rational_prec_ref_val(y, 0);
}

#[test]
#[should_panic]
fn ln_abs_beta_complex_float_gaussian_rational_prec_ref_ref_fail() {
    let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    let y = GaussianRational::from_str("3/2+i/3").unwrap();
    x.ln_abs_beta_complex_float_gaussian_rational_prec_ref_ref(&y, 0);
}

#[test]
#[should_panic]
fn ln_abs_beta_complex_float_gaussian_rational_round_fail() {
    let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    let y = GaussianRational::from_str("3/2+i/3").unwrap();
    x.ln_abs_beta_complex_float_gaussian_rational_round(y, Exact);
}

#[test]
#[should_panic]
fn ln_abs_beta_complex_float_gaussian_rational_round_val_ref_fail() {
    let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    let y = GaussianRational::from_str("3/2+i/3").unwrap();
    x.ln_abs_beta_complex_float_gaussian_rational_round_val_ref(&y, Exact);
}

#[test]
#[should_panic]
fn ln_abs_beta_complex_float_gaussian_rational_round_ref_val_fail() {
    let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    let y = GaussianRational::from_str("3/2+i/3").unwrap();
    x.ln_abs_beta_complex_float_gaussian_rational_round_ref_val(y, Exact);
}

#[test]
#[should_panic]
fn ln_abs_beta_complex_float_gaussian_rational_round_ref_ref_fail() {
    let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    let y = GaussianRational::from_str("3/2+i/3").unwrap();
    x.ln_abs_beta_complex_float_gaussian_rational_round_ref_ref(&y, Exact);
}

#[test]
fn ln_abs_beta_complex_float_gaussian_rational_prec_round_properties() {
    complex_float_gaussian_rational_ln_beta_part_precs_and_rms_gen().test_properties(
        |(x, y, prec, prec_im, rm, _)| {
            let (z, o) =
                x.ln_abs_beta_complex_float_gaussian_rational_prec_round_ref_ref(&y, prec, rm);
            assert!(z.is_valid());
            for (z_alt, o_alt) in [
                x.clone()
                    .ln_abs_beta_complex_float_gaussian_rational_prec_round(y.clone(), prec, rm),
                x.clone()
                    .ln_abs_beta_complex_float_gaussian_rational_prec_round_val_ref(&y, prec, rm),
                x.ln_abs_beta_complex_float_gaussian_rational_prec_round_ref_val(
                    y.clone(),
                    prec,
                    rm,
                ),
                x.ln_abs_beta_complex_float_gaussian_rational_prec_round_ref_ref(&y, prec, rm),
            ] {
                assert_eq!(ComparableFloatRef(&z_alt), ComparableFloatRef(&z));
                assert_eq!(o_alt, o);
            }
            // - this is the real part of the logarithm
            let (w, o_alt, _) = x.ln_beta_complex_float_gaussian_rational_prec_round_ref_ref(
                &y, prec, prec_im, rm, Nearest,
            );
            assert_eq!(ComparableFloatRef(&w.real), ComparableFloatRef(&z));
            assert_eq!(o_alt, o);
        },
    );
}

#[test]
fn ln_abs_beta_complex_float_gaussian_rational_prec_properties() {
    complex_float_gaussian_rational_part_precs_gen().test_properties(|(x, y, prec, _)| {
        let (z, o) =
            x.ln_abs_beta_complex_float_gaussian_rational_prec_round_ref_ref(&y, prec, Nearest);
        for (z_alt, o_alt) in [
            x.clone()
                .ln_abs_beta_complex_float_gaussian_rational_prec(y.clone(), prec),
            x.clone()
                .ln_abs_beta_complex_float_gaussian_rational_prec_val_ref(&y, prec),
            x.ln_abs_beta_complex_float_gaussian_rational_prec_ref_val(y.clone(), prec),
            x.ln_abs_beta_complex_float_gaussian_rational_prec_ref_ref(&y, prec),
        ] {
            assert_eq!(ComparableFloatRef(&z_alt), ComparableFloatRef(&z));
            assert_eq!(o_alt, o);
        }
    });
}

#[test]
fn ln_abs_beta_complex_float_gaussian_rational_round_properties() {
    complex_float_gaussian_rational_ln_beta_rms_gen().test_properties(|(x, y, rm, _)| {
        let prec = max(x.real.significant_bits(), x.imaginary.significant_bits());
        let (z, o) = x.ln_abs_beta_complex_float_gaussian_rational_prec_round_ref_ref(&y, prec, rm);
        for (z_alt, o_alt) in [
            x.clone()
                .ln_abs_beta_complex_float_gaussian_rational_round(y.clone(), rm),
            x.clone()
                .ln_abs_beta_complex_float_gaussian_rational_round_val_ref(&y, rm),
            x.ln_abs_beta_complex_float_gaussian_rational_round_ref_val(y.clone(), rm),
            x.ln_abs_beta_complex_float_gaussian_rational_round_ref_ref(&y, rm),
        ] {
            assert_eq!(ComparableFloatRef(&z_alt), ComparableFloatRef(&z));
            assert_eq!(o_alt, o);
        }
    });
}
