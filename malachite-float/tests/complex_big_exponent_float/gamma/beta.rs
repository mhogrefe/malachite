// Copyright © 2026 Mikhail Hogrefe
//
// This file is part of Malachite.
//
// Malachite is free software: you can redistribute it and/or modify it under the terms of the GNU
// Lesser General Public License (LGPL) as published by the Free Software Foundation; either version
// 3 of the License, or (at your option) any later version. See <https://www.gnu.org/licenses/>.

use core::str::FromStr;
use malachite_base::num::arithmetic::traits::Conjugate;
use malachite_base::num::conversion::traits::{FromStringBase, ToStringBase};
use malachite_base::oracle_row;
use malachite_base::rounding_modes::RoundingMode::{self, *};
use malachite_float::ComplexBigExponentFloat;
use malachite_float::complex_big_exponent_float::ComparableComplexBigExponentFloatRef;
use malachite_float::test_util::generators::{
    complex_big_exponent_float_beta_part_precs_and_rms_gen,
    complex_big_exponent_float_beta_part_precs_and_rms_gen_var_1,
    complex_big_exponent_float_beta_part_precs_gen,
};
use std::cmp::Ordering::{self, *};

#[test]
fn test_beta_prec_round() {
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
        let (z, o_re, o_im) = x.beta_prec_round_ref_ref(&y, prec_re, prec_im, rm_re, rm_im);
        oracle_row!(
            "azurite",
            "az_complex_big_exponent_float",
            "({:#x}).beta_prec_round_ref_ref({:#x}, {prec_re}, {prec_im}, {rm_re}, {rm_im}) = ({:#x}, {o_re:?}, {o_im:?})",
            x,
            y,
            z
        );
        assert!(z.is_valid());
        assert_eq!((o_re, o_im), (o_re_out, o_im_out));
        let mut z_1 = x.clone();
        let (o_re_1, o_im_1) =
            z_1.beta_prec_round_assign(y.clone(), prec_re, prec_im, rm_re, rm_im);
        let mut z_2 = x.clone();
        let (o_re_2, o_im_2) = z_2.beta_prec_round_assign_ref(&y, prec_re, prec_im, rm_re, rm_im);
        for (z, o_re, o_im) in [
            x.clone()
                .beta_prec_round(y.clone(), prec_re, prec_im, rm_re, rm_im),
            x.clone()
                .beta_prec_round_val_ref(&y, prec_re, prec_im, rm_re, rm_im),
            x.beta_prec_round_ref_val(y.clone(), prec_re, prec_im, rm_re, rm_im),
            x.beta_prec_round_ref_ref(&y, prec_re, prec_im, rm_re, rm_im),
            (z_1, o_re_1, o_im_1),
            (z_2, o_re_2, o_im_2),
        ] {
            assert!(z.is_valid());
            assert_eq!(z.to_string(), out);
            assert_eq!(o_re, o_re_out);
            assert_eq!(o_im, o_im_out);
        }
    };
    // - general arguments
    test(
        "0.33333333-2.7182818i",
        "1.5+0.5i",
        1,
        1,
        Floor,
        Ceiling,
        "0.00049+0.12i",
        Less,
        Greater,
    );
    test(
        "0.33333333-2.7182818i",
        "1.5+0.5i",
        1,
        1,
        Ceiling,
        Floor,
        "0.00098+0.062i",
        Greater,
        Less,
    );
    test(
        "0.33333333-2.7182818i",
        "1.5+0.5i",
        1,
        1,
        Down,
        Up,
        "0.00049+0.12i",
        Less,
        Greater,
    );
    test(
        "0.33333333-2.7182818i",
        "1.5+0.5i",
        1,
        1,
        Up,
        Down,
        "0.00098+0.062i",
        Greater,
        Less,
    );
    test(
        "0.33333333-2.7182818i",
        "1.5+0.5i",
        1,
        1,
        Nearest,
        Nearest,
        "0.00049+0.12i",
        Less,
        Greater,
    );
    test(
        "0.33333333-2.7182818i",
        "1.5+0.5i",
        10,
        5,
        Floor,
        Ceiling,
        "0.0006790+0.102i",
        Less,
        Greater,
    );
    test(
        "0.33333333-2.7182818i",
        "1.5+0.5i",
        10,
        5,
        Ceiling,
        Floor,
        "0.00067997+0.0977i",
        Greater,
        Less,
    );
    test(
        "0.33333333-2.7182818i",
        "1.5+0.5i",
        10,
        5,
        Down,
        Up,
        "0.0006790+0.102i",
        Less,
        Greater,
    );
    test(
        "0.33333333-2.7182818i",
        "1.5+0.5i",
        10,
        5,
        Up,
        Down,
        "0.00067997+0.0977i",
        Greater,
        Less,
    );
    test(
        "0.33333333-2.7182818i",
        "1.5+0.5i",
        10,
        5,
        Nearest,
        Nearest,
        "0.0006790+0.0977i",
        Less,
        Less,
    );
    test(
        "0.33333333-2.7182818i",
        "1.5+0.5i",
        53,
        80,
        Floor,
        Ceiling,
        "0.00067920900451825432+0.099051278554104063148404885i",
        Less,
        Greater,
    );
    test(
        "0.33333333-2.7182818i",
        "1.5+0.5i",
        53,
        80,
        Ceiling,
        Floor,
        "0.00067920900451825443+0.09905127855410406314840478i",
        Greater,
        Less,
    );
    test(
        "0.33333333-2.7182818i",
        "1.5+0.5i",
        53,
        80,
        Down,
        Up,
        "0.00067920900451825432+0.099051278554104063148404885i",
        Less,
        Greater,
    );
    test(
        "0.33333333-2.7182818i",
        "1.5+0.5i",
        53,
        80,
        Up,
        Down,
        "0.00067920900451825443+0.09905127855410406314840478i",
        Greater,
        Less,
    );
    test(
        "0.33333333-2.7182818i",
        "1.5+0.5i",
        53,
        80,
        Nearest,
        Nearest,
        "0.00067920900451825443+0.09905127855410406314840478i",
        Greater,
        Less,
    );
    test(
        "-3.1415927+0.1i",
        "2.5-1.25i",
        1,
        1,
        Floor,
        Ceiling,
        "-4.0+1.0i",
        Less,
        Greater,
    );
    test(
        "-3.1415927+0.1i",
        "2.5-1.25i",
        1,
        1,
        Ceiling,
        Floor,
        "-2.0+0.50i",
        Greater,
        Less,
    );
    test(
        "-3.1415927+0.1i",
        "2.5-1.25i",
        1,
        1,
        Down,
        Up,
        "-2.0+1.0i",
        Greater,
        Greater,
    );
    test(
        "-3.1415927+0.1i",
        "2.5-1.25i",
        1,
        1,
        Up,
        Down,
        "-4.0+0.50i",
        Less,
        Less,
    );
    test(
        "-3.1415927+0.1i",
        "2.5-1.25i",
        1,
        1,
        Nearest,
        Nearest,
        "-2.0+1.0i",
        Greater,
        Greater,
    );
    test(
        "-3.1415927+0.1i",
        "2.5-1.25i",
        10,
        5,
        Floor,
        Ceiling,
        "-2.273+0.88i",
        Less,
        Greater,
    );
    test(
        "-3.1415927+0.1i",
        "2.5-1.25i",
        10,
        5,
        Ceiling,
        Floor,
        "-2.2695+0.844i",
        Greater,
        Less,
    );
    test(
        "-3.1415927+0.1i",
        "2.5-1.25i",
        10,
        5,
        Down,
        Up,
        "-2.2695+0.88i",
        Greater,
        Greater,
    );
    test(
        "-3.1415927+0.1i",
        "2.5-1.25i",
        10,
        5,
        Up,
        Down,
        "-2.273+0.844i",
        Less,
        Less,
    );
    test(
        "-3.1415927+0.1i",
        "2.5-1.25i",
        10,
        5,
        Nearest,
        Nearest,
        "-2.2695+0.88i",
        Greater,
        Greater,
    );
    test(
        "-3.1415927+0.1i",
        "2.5-1.25i",
        53,
        80,
        Floor,
        Ceiling,
        "-2.2705270599684595+0.86506008335051706352640226i",
        Less,
        Greater,
    );
    test(
        "-3.1415927+0.1i",
        "2.5-1.25i",
        53,
        80,
        Ceiling,
        Floor,
        "-2.2705270599684590+0.8650600833505170635264014i",
        Greater,
        Less,
    );
    test(
        "-3.1415927+0.1i",
        "2.5-1.25i",
        53,
        80,
        Down,
        Up,
        "-2.2705270599684590+0.86506008335051706352640226i",
        Greater,
        Greater,
    );
    test(
        "-3.1415927+0.1i",
        "2.5-1.25i",
        53,
        80,
        Up,
        Down,
        "-2.2705270599684595+0.8650600833505170635264014i",
        Less,
        Less,
    );
    test(
        "-3.1415927+0.1i",
        "2.5-1.25i",
        53,
        80,
        Nearest,
        Nearest,
        "-2.2705270599684590+0.8650600833505170635264014i",
        Greater,
        Less,
    );
    test(
        "100.0+3.0i",
        "-20.5+7.0i",
        1,
        1,
        Floor,
        Ceiling,
        "4.4e12+8.8e12i",
        Less,
        Greater,
    );
    test(
        "100.0+3.0i",
        "-20.5+7.0i",
        1,
        1,
        Ceiling,
        Floor,
        "8.8e12+4.4e12i",
        Greater,
        Less,
    );
    test(
        "100.0+3.0i",
        "-20.5+7.0i",
        1,
        1,
        Down,
        Up,
        "4.4e12+8.8e12i",
        Less,
        Greater,
    );
    test(
        "100.0+3.0i",
        "-20.5+7.0i",
        1,
        1,
        Up,
        Down,
        "8.8e12+4.4e12i",
        Greater,
        Less,
    );
    test(
        "100.0+3.0i",
        "-20.5+7.0i",
        1,
        1,
        Nearest,
        Nearest,
        "4.4e12+8.8e12i",
        Less,
        Greater,
    );
    test(
        "100.0+3.0i",
        "-20.5+7.0i",
        10,
        5,
        Floor,
        Ceiling,
        "4.9220e12+6.87e12i",
        Less,
        Greater,
    );
    test(
        "100.0+3.0i",
        "-20.5+7.0i",
        10,
        5,
        Ceiling,
        Floor,
        "4.931e12+6.6e12i",
        Greater,
        Less,
    );
    test(
        "100.0+3.0i",
        "-20.5+7.0i",
        10,
        5,
        Down,
        Up,
        "4.9220e12+6.87e12i",
        Less,
        Greater,
    );
    test(
        "100.0+3.0i",
        "-20.5+7.0i",
        10,
        5,
        Up,
        Down,
        "4.931e12+6.6e12i",
        Greater,
        Less,
    );
    test(
        "100.0+3.0i",
        "-20.5+7.0i",
        10,
        5,
        Nearest,
        Nearest,
        "4.9220e12+6.87e12i",
        Less,
        Greater,
    );
    test(
        "100.0+3.0i",
        "-20.5+7.0i",
        53,
        80,
        Floor,
        Ceiling,
        "4922039460671.953+6773092385387.205461040285i",
        Less,
        Greater,
    );
    test(
        "100.0+3.0i",
        "-20.5+7.0i",
        53,
        80,
        Ceiling,
        Floor,
        "4922039460671.9541+6773092385387.2054610402774i",
        Greater,
        Less,
    );
    test(
        "100.0+3.0i",
        "-20.5+7.0i",
        53,
        80,
        Down,
        Up,
        "4922039460671.953+6773092385387.205461040285i",
        Less,
        Greater,
    );
    test(
        "100.0+3.0i",
        "-20.5+7.0i",
        53,
        80,
        Up,
        Down,
        "4922039460671.9541+6773092385387.2054610402774i",
        Greater,
        Less,
    );
    test(
        "100.0+3.0i",
        "-20.5+7.0i",
        53,
        80,
        Nearest,
        Nearest,
        "4922039460671.953+6773092385387.205461040285i",
        Less,
        Greater,
    );
    test(
        "0.001+0.002i",
        "4.0-0.5i",
        1,
        1,
        Floor,
        Ceiling,
        "1.3e2-2.6e2i",
        Less,
        Greater,
    );
    test(
        "0.001+0.002i",
        "4.0-0.5i",
        1,
        1,
        Ceiling,
        Floor,
        "2.6e2-5.1e2i",
        Greater,
        Less,
    );
    test(
        "0.001+0.002i",
        "4.0-0.5i",
        1,
        1,
        Down,
        Up,
        "1.3e2-5.1e2i",
        Less,
        Less,
    );
    test(
        "0.001+0.002i",
        "4.0-0.5i",
        1,
        1,
        Up,
        Down,
        "2.6e2-2.6e2i",
        Greater,
        Greater,
    );
    test(
        "0.001+0.002i",
        "4.0-0.5i",
        1,
        1,
        Nearest,
        Nearest,
        "2.6e2-5.1e2i",
        Greater,
        Less,
    );
    test(
        "0.001+0.002i",
        "4.0-0.5i",
        10,
        5,
        Floor,
        Ceiling,
        "202.75-400.0i",
        Less,
        Greater,
    );
    test(
        "0.001+0.002i",
        "4.0-0.5i",
        10,
        5,
        Ceiling,
        Floor,
        "203.0-416.0i",
        Greater,
        Less,
    );
    test(
        "0.001+0.002i",
        "4.0-0.5i",
        10,
        5,
        Down,
        Up,
        "202.75-416.0i",
        Less,
        Less,
    );
    test(
        "0.001+0.002i",
        "4.0-0.5i",
        10,
        5,
        Up,
        Down,
        "203.0-400.0i",
        Greater,
        Greater,
    );
    test(
        "0.001+0.002i",
        "4.0-0.5i",
        10,
        5,
        Nearest,
        Nearest,
        "203.0-416.0i",
        Greater,
        Less,
    );
    test(
        "0.001+0.002i",
        "4.0-0.5i",
        53,
        80,
        Floor,
        Ceiling,
        "202.95962675227395-409.45466366587421453416986i",
        Less,
        Greater,
    );
    test(
        "0.001+0.002i",
        "4.0-0.5i",
        53,
        80,
        Ceiling,
        Floor,
        "202.95962675227398-409.4546636658742145341703i",
        Greater,
        Less,
    );
    test(
        "0.001+0.002i",
        "4.0-0.5i",
        53,
        80,
        Down,
        Up,
        "202.95962675227395-409.4546636658742145341703i",
        Less,
        Less,
    );
    test(
        "0.001+0.002i",
        "4.0-0.5i",
        53,
        80,
        Up,
        Down,
        "202.95962675227398-409.45466366587421453416986i",
        Greater,
        Greater,
    );
    test(
        "0.001+0.002i",
        "4.0-0.5i",
        53,
        80,
        Nearest,
        Nearest,
        "202.95962675227395-409.4546636658742145341703i",
        Less,
        Less,
    );
    // - a part is NaN or infinite
    test(
        "NaN",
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
        "1.0+NaN*i",
        "1.5",
        10,
        5,
        Nearest,
        Floor,
        "NaN+NaN*i",
        Equal,
        Equal,
    );
    test(
        "1.5+0.5i",
        "NaN",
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
        "1.5",
        10,
        5,
        Nearest,
        Floor,
        "NaN+NaN*i",
        Equal,
        Equal,
    );
    test(
        "1.5+Infinity*i",
        "1.5",
        10,
        5,
        Nearest,
        Floor,
        "NaN+NaN*i",
        Equal,
        Equal,
    );
    test(
        "1.5",
        "-Infinity",
        10,
        5,
        Nearest,
        Floor,
        "NaN+NaN*i",
        Equal,
        Equal,
    );
    test(
        "2.0",
        "1.0-Infinity*i",
        10,
        5,
        Nearest,
        Floor,
        "NaN+NaN*i",
        Equal,
        Equal,
    );
    // - a or b is a pole
    test(
        "0.0",
        "1.5+0.5i",
        10,
        5,
        Nearest,
        Floor,
        "NaN+NaN*i",
        Equal,
        Equal,
    );
    test(
        "1.5+0.5i",
        "-2.0",
        10,
        5,
        Nearest,
        Floor,
        "NaN+NaN*i",
        Equal,
        Equal,
    );
    test(
        "-1.0",
        "2.0",
        10,
        5,
        Nearest,
        Floor,
        "NaN+NaN*i",
        Equal,
        Equal,
    );
    test(
        "0.0",
        "0.0",
        10,
        5,
        Nearest,
        Floor,
        "NaN+NaN*i",
        Equal,
        Equal,
    );
    // - a and b are real
    test("1.5", "2.5", 10, 5, Nearest, Floor, "0.1963", Less, Equal);
    test(
        "1.5+0.0i", "2.5+0.0i", 10, 5, Nearest, Floor, "0.1963", Less, Equal,
    );
    test(
        "1.5+0.0i", "2.5+0.0i", 10, 5, Nearest, Floor, "0.1963", Less, Equal,
    );
    test(
        "-0.5", "2.0+0.0i", 10, 5, Nearest, Floor, "-4.0", Equal, Equal,
    );
    test("0.5", "-1.5", 10, 5, Nearest, Floor, "0.0", Equal, Equal);
    test(
        "0.5+0.0i",
        "-1.5+0.0i",
        10,
        5,
        Nearest,
        Floor,
        "0.0",
        Equal,
        Equal,
    );
    test("3.0", "2.0", 10, 5, Floor, Exact, "0.08325", Less, Equal);
    test("0.5", "1.0", 10, 5, Exact, Exact, "2.0", Equal, Equal);
    // - a + b is a nonpositive integer
    test(
        "1.5+0.5i",
        "-1.5-0.5i",
        10,
        5,
        Exact,
        Exact,
        "0.0",
        Equal,
        Equal,
    );
    test(
        "0.25-3.0i",
        "-4.25+3.0i",
        10,
        5,
        Exact,
        Exact,
        "0.0",
        Equal,
        Equal,
    );
    // - b is a positive integer
    test(
        "1.0+1.0i",
        "1.0",
        10,
        5,
        Exact,
        Exact,
        "0.50-0.50i",
        Equal,
        Equal,
    );
    test(
        "1.0",
        "2.0-2.0i",
        10,
        5,
        Exact,
        Exact,
        "0.25+0.25i",
        Equal,
        Equal,
    );
    test(
        "2.0+1.0i",
        "3.0",
        10,
        5,
        Nearest,
        Floor,
        "0.03528-0.0605i",
        Less,
        Less,
    );
    test(
        "-4.0+0.25i",
        "9.0",
        10,
        5,
        Nearest,
        Floor,
        "-272.0i",
        Equal,
        Less,
    );
    test(
        "0.125+0.375i",
        "2.0",
        10,
        20,
        Exact,
        Nearest,
        "-2.1333351i",
        Equal,
        Less,
    );
    test(
        "0.5+0.5i",
        "70.0",
        20,
        20,
        Nearest,
        Floor,
        "-0.12947631-0.03536117i",
        Less,
        Less,
    );
    // - b is an integer, and a part is 0 because of a symmetry
    test(
        "-32.0+1.0i",
        "65.0",
        20,
        20,
        Exact,
        Nearest,
        "-5.141009e17i",
        Equal,
        Greater,
    );
    test(
        "66.0",
        "-32.5+1.0i",
        20,
        20,
        Nearest,
        Exact,
        "-1.0160466e18",
        Less,
        Equal,
    );
    test(
        "-499.5+3.0i",
        "1000.0",
        20,
        20,
        Nearest,
        Exact,
        "6.980436e295",
        Greater,
        Equal,
    );
    // - b = conj(a)
    test(
        "1.5+0.5i",
        "1.5-0.5i",
        20,
        20,
        Nearest,
        Exact,
        "0.3130102",
        Greater,
        Equal,
    );
    test(
        "-2.3+7.0i",
        "-2.3-7.0i",
        20,
        20,
        Nearest,
        Exact,
        "-5.109142e-13",
        Greater,
        Equal,
    );
    // - a + b = 1
    test(
        "-3.0+2.0i",
        "4.0-2.0i",
        20,
        20,
        Exact,
        Nearest,
        "0.0117335i",
        Equal,
        Greater,
    );
    test(
        "1.5+1.0i",
        "-0.5-1.0i",
        20,
        20,
        Nearest,
        Exact,
        "-0.2710152",
        Less,
        Equal,
    );
    test(
        "0.25+1.0i",
        "0.75-1.0i",
        20,
        20,
        Nearest,
        Floor,
        "0.19235-0.19163537i",
        Greater,
        Less,
    );
    // - a + b is an integer, and a part is 0 only because of the rational factor
    test(
        "2.5+1.0i",
        "0.5-1.0i",
        20,
        20,
        Nearest,
        Floor,
        "-0.03387690+0.27101469i",
        Less,
        Less,
    );
    // - a - conj(b) is an integer, and a part is 0 only because of the rational factor
    test(
        "2.125-0.25i",
        "0.125+0.25i",
        20,
        20,
        Nearest,
        Floor,
        "0.71865940-2.874641i",
        Less,
        Less,
    );
}

// A part of the result is 0 only because of a rational factor. The rows are not recorded for Azurite,
// which returns NaN for them.
#[test]
fn test_beta_zero_part() {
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
        let mut z_1 = x.clone();
        let (o_re_1, o_im_1) =
            z_1.beta_prec_round_assign(y.clone(), prec_re, prec_im, rm_re, rm_im);
        let mut z_2 = x.clone();
        let (o_re_2, o_im_2) = z_2.beta_prec_round_assign_ref(&y, prec_re, prec_im, rm_re, rm_im);
        for (z, o_re, o_im) in [
            x.clone()
                .beta_prec_round(y.clone(), prec_re, prec_im, rm_re, rm_im),
            x.clone()
                .beta_prec_round_val_ref(&y, prec_re, prec_im, rm_re, rm_im),
            x.beta_prec_round_ref_val(y.clone(), prec_re, prec_im, rm_re, rm_im),
            x.beta_prec_round_ref_ref(&y, prec_re, prec_im, rm_re, rm_im),
            (z_1, o_re_1, o_im_1),
            (z_2, o_re_2, o_im_2),
        ] {
            assert!(z.is_valid());
            assert_eq!(z.to_string(), out);
            assert_eq!(o_re, o_re_out);
            assert_eq!(o_im, o_im_out);
        }
    };
    // - a + b is an integer, and a part is 0 only because of the rational factor
    test(
        "1.0i",
        "4.0-1.0i",
        20,
        20,
        Nearest,
        Exact,
        "-0.4533815",
        Greater,
        Equal,
    );
    test(
        "4.0+1.0i",
        "-1.0i",
        20,
        20,
        Nearest,
        Exact,
        "-0.4533815",
        Greater,
        Equal,
    );
    // - a - conj(b) is an integer, and a part is 0 only because of the rational factor
    test(
        "2.125-0.375i",
        "0.125+0.375i",
        20,
        20,
        Exact,
        Nearest,
        "-1.944263i",
        Equal,
        Less,
    );
    test(
        "0.125+0.375i",
        "2.125-0.375i",
        20,
        20,
        Exact,
        Nearest,
        "-1.944263i",
        Equal,
        Less,
    );
}

// Inputs whose parts are huge or tiny, so that a part of the result may be extremely small, or
// extremely close to 0 or to a number with few bits.
#[test]
fn test_beta_extreme() {
    let test = |s,
                t,
                prec_re: u64,
                prec_im: u64,
                rm_re,
                rm_im,
                out: &str,
                o_re_out: Ordering,
                o_im_out: Ordering| {
        let x = ComplexBigExponentFloat::from_string_base(16, s).unwrap();
        let y = ComplexBigExponentFloat::from_string_base(16, t).unwrap();
        let mut z_1 = x.clone();
        let (o_re_1, o_im_1) =
            z_1.beta_prec_round_assign(y.clone(), prec_re, prec_im, rm_re, rm_im);
        let mut z_2 = x.clone();
        let (o_re_2, o_im_2) = z_2.beta_prec_round_assign_ref(&y, prec_re, prec_im, rm_re, rm_im);
        for (z, o_re, o_im) in [
            x.clone()
                .beta_prec_round(y.clone(), prec_re, prec_im, rm_re, rm_im),
            x.clone()
                .beta_prec_round_val_ref(&y, prec_re, prec_im, rm_re, rm_im),
            x.beta_prec_round_ref_val(y.clone(), prec_re, prec_im, rm_re, rm_im),
            x.beta_prec_round_ref_ref(&y, prec_re, prec_im, rm_re, rm_im),
            (z_1, o_re_1, o_im_1),
            (z_2, o_re_2, o_im_2),
        ] {
            assert!(z.is_valid());
            assert_eq!(z.to_string_base(16), out);
            assert_eq!(o_re, o_re_out);
            assert_eq!(o_im, o_im_out);
        }
    };
    // - both arguments are close to small integers
    test(
        "1.0+1.0E-100000000i",
        "1.0+3.0E-100000000i",
        20,
        30,
        Nearest,
        Down,
        "1.0-3.fffffffE-100000000i",
        Greater,
        Greater,
    );
    test(
        "2.0+1.0E-1000i",
        "-3.0E-200000+1.0E-70000000i",
        20,
        30,
        Nearest,
        Down,
        "-5.55558E+199999-a.51a6624E-1001i",
        Less,
        Greater,
    );
    test(
        "1.0E-1000+1.0E-100000i",
        "-3.0-1.0E-100000i",
        20,
        30,
        Nearest,
        Down,
        "1.0E+1000+f.ffffffcE+99999i",
        Greater,
        Less,
    );
    test(
        "1.0+1.0E-20i",
        "2.0-3.0E-20i",
        20,
        30,
        Nearest,
        Down,
        "0.8-9.b2e00ecE-61i",
        Greater,
        Greater,
    );
    test(
        "1.4E-807635-2.0E-22327i",
        "1.0+2.0E-22327i",
        20,
        30,
        Nearest,
        Down,
        "5.0E-762982+7.ffffffeE+22326i",
        Greater,
        Less,
    );
    test(
        "6.0E-8286+8.0E-96i",
        "-1.4E-19597-8.0E-96i",
        20,
        30,
        Nearest,
        Down,
        "1.8E-8095+1.1ffffff8E-16285i",
        Greater,
        Less,
    );
    test(
        "4.0E-4000i",
        "-4.0E-4000i",
        20,
        30,
        Nearest,
        Down,
        "0.0",
        Equal,
        Equal,
    );
    test(
        "1.0+4.0E-4000i",
        "-4.0E-4000i",
        20,
        30,
        Nearest,
        Down,
        "3.fffffffE+3999i",
        Equal,
        Less,
    );
    test(
        "1.0+1.0E-2000i",
        "2.0-3.0E-2000i",
        20,
        30,
        Nearest,
        Down,
        "0.8-9.b2e00ecE-6001i",
        Greater,
        Greater,
    );
    test(
        "-21.0+2.0E-120317i",
        "-2.8E-4276060",
        20,
        30,
        Nearest,
        Down,
        "-6.66668E+4276059-8.0E+120316i",
        Less,
        Greater,
    );
    // - one argument is close to a small integer
    test(
        "0.8",
        "1.0+1.0E-100000000i",
        20,
        30,
        Nearest,
        Down,
        "2.0-1.3a37a02E-100000000i",
        Greater,
        Greater,
    );
    test(
        "1.8+2.0i",
        "1.0E-100000000+1.0E-90000000i",
        20,
        30,
        Nearest,
        Down,
        "1.0E+80000000-f.ffffffcE+89999999i",
        Greater,
        Greater,
    );
    test(
        "8.0E+7046+1.0i",
        "-2.8E-13656",
        20,
        30,
        Nearest,
        Down,
        "-6.66668E+13655-2.0E-7047i",
        Less,
        Greater,
    );
    test(
        "1.0E+5000000+1.0i",
        "2.0+1.0E-100i",
        20,
        30,
        Nearest,
        Down,
        "1.0E-10000000-d.3881f3E-10000095i",
        Greater,
        Greater,
    );
    test(
        "-0.8+1.0E-3000i",
        "2.0-1.0E-5000i",
        20,
        30,
        Nearest,
        Down,
        "-4.0+1.8b90bfb8E-5000i",
        Less,
        Less,
    );
    test(
        "8.0E+3-1.0E-50000i",
        "1.0+1.0E-100000i",
        20,
        30,
        Nearest,
        Down,
        "0.0002+3.fffffffE-50008i",
        Greater,
        Less,
    );
    test(
        "1.0E+40+1.0E+25i",
        "-1.0E-5000",
        30,
        150,
        Nearest,
        Down,
        "-1.0E+5000-f.fffffffffffffffffffffffffffffaaaaaaa8E-16i",
        Greater,
        Greater,
    );
    test(
        "1.0E+30+1.0E+10i",
        "-1.0E-5000",
        30,
        135,
        Nearest,
        Down,
        "-1.0E+5000-1.0000000000000000000000000000007ffcE-20i",
        Greater,
        Greater,
    );
    test(
        "-5.4+c8.0i",
        "1.0E-1000",
        20,
        30,
        Nearest,
        Down,
        "1.0E+1000-1.997b5a6i",
        Greater,
        Greater,
    );
    test(
        "-5.4+1.0i",
        "1.0E-1000i",
        20,
        30,
        Nearest,
        Down,
        "-2.5aac8-1.0E+1000i",
        Less,
        Greater,
    );
    test(
        "1.0E+10+1.0E+10i",
        "1.0+1.0E-1000i",
        20,
        30,
        Nearest,
        Down,
        "8.0E-11-8.0E-11i",
        Greater,
        Greater,
    );
    // - one argument is close to a large negative integer
    test(
        "-1.0E+100000+1.0E-100000i",
        "2.0+3.0E-100000i",
        20,
        30,
        Nearest,
        Down,
        "4.0E-200000-3.2c47d64E-299995i",
        Less,
        Greater,
    );
    test(
        "-2.0E+6441753+a.0E-379074i",
        "-4.0E-1469516",
        20,
        30,
        Nearest,
        Down,
        "-4.0E+1469515-1.99999998E+379073i",
        Greater,
        Greater,
    );
    test(
        "-1.0E+100+1.0E-30i",
        "2.0",
        20,
        30,
        Nearest,
        Down,
        "1.0E-200+2.0E-330i",
        Less,
        Less,
    );
    test(
        "-1.0E+1000000+1.0E-1000i",
        "1.0+1.0E-1000i",
        20,
        30,
        Nearest,
        Down,
        "-2.0E-1000000+5.49cda98E-1000995i",
        Less,
        Less,
    );
    test(
        "-1.0E+1000+1.0E-50i",
        "2.0+3.0E-50i",
        430,
        430,
        Nearest,
        Down,
        "3.fffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffff7c1478750f31ecE-2000-8.1f1fdc2e0d559e6ae181af4d0f0838ee421c1603bb265c75bc926ca0341017f251a460cf83a48e0dde0a2fe66f2c73dbb08185132bE-2047i",
        Greater,
        Greater,
    );
    // - a + b is close to an integer
    test(
        "2.0i",
        "1.0E-100000000-2.0i",
        20,
        30,
        Nearest,
        Down,
        "1.807cE-100000002-2.bc12625E-200000002i",
        Greater,
        Greater,
    );
    test(
        "1.0+2.0i",
        "1.0E-100000000-2.0i",
        20,
        30,
        Nearest,
        Down,
        "5.7825E-100000002+0.0300f7f62i",
        Greater,
        Less,
    );
    test(
        "-3.0+1.0E-1000i",
        "4.0-1.0E-1000i",
        20,
        30,
        Nearest,
        Down,
        "f.ffffffcE+999i",
        Equal,
        Less,
    );
    test(
        "-1.0E+20+1.0E-1000i",
        "1.0E+20+1.0E-1005i",
        20,
        30,
        Nearest,
        Down,
        "1.0E-20+3.80772e6E-1019i",
        Less,
        Less,
    );
    test(
        "2.0i",
        "4.0-2.0i",
        20,
        30,
        Nearest,
        Down,
        "-0.0702428+0.0902e7e24i",
        Greater,
        Less,
    );
    test(
        "1.8+3.0i",
        "-6.8-3.0i",
        20,
        30,
        Nearest,
        Down,
        "0.0",
        Equal,
        Equal,
    );
    test(
        "2.0i",
        "1.0E-50-2.0i",
        430,
        440,
        Nearest,
        Down,
        "1.807bfb1000073b284c375d0fd48965da7ddbe10ec784941284b7181572a0d5b020c339587d90821dbf990157c63a1ccf62d07c81488E-52-2.bc1262543bcf9a0dbf86edaf5d3043d9bcd758a86997c04814881464984ff8e2d11679ae042061bb053f538576d36d09348a5e5a3c6caE-102i",
        Greater,
        Greater,
    );
    test(
        "10000000000000000.0",
        "-10000000000000000.0000000001+1.0E-20i",
        20,
        30,
        Nearest,
        Down,
        "1.0E-16+2.cf04a65E-35i",
        Greater,
        Less,
    );
    test(
        "10000000000000000.0000000001+1.0E-20i",
        "-10000000000000000.0+3.0E-20i",
        20,
        30,
        Nearest,
        Down,
        "1.55556E-16-5.5555554E-7i",
        Greater,
        Greater,
    );
    test(
        "1.4+1.0E+20i",
        "0.c-1.0E+20i",
        20,
        30,
        Nearest,
        Down,
        "5.c0408E-1369821799811779301554553+5.c040846E-1369821799811779301554553i",
        Less,
        Less,
    );
    // - a or b is large
    test(
        "1.0E+100000",
        "1.8+2.0i",
        20,
        30,
        Nearest,
        Down,
        "2.8d6bcE-150001-2.800eb88E-150001i",
        Greater,
        Greater,
    );
    test(
        "1.8+2.0i",
        "1.0E+100000+1.0i",
        20,
        30,
        Nearest,
        Down,
        "2.8d6bcE-150001-2.800eb88E-150001i",
        Greater,
        Greater,
    );
    test(
        "-1.0E+100+3.0i",
        "2.4+1.0i",
        20,
        30,
        Nearest,
        Down,
        "b.7113E-225-1.0824189E-224i",
        Greater,
        Greater,
    );
    test(
        "1.0E+100+3.0i",
        "-2.4+1.0i",
        20,
        30,
        Nearest,
        Down,
        "-1.0f468E+224-1.bc126d98E+224i",
        Greater,
        Greater,
    );
    test(
        "1.0E+20i",
        "2.8-1.0E+20i",
        20,
        30,
        Nearest,
        Down,
        "-4.53818E-1369821799811779301554543+4.538173cE-1369821799811779301554543i",
        Less,
        Less,
    );
    test(
        "1.0E+20i",
        "2.8-1.3E+20i",
        20,
        30,
        Nearest,
        Down,
        "-2.ee7c4E-1369821799811779301554582+7.96665f8E-1369821799811779301554582i",
        Greater,
        Less,
    );
    test(
        "-8.4-1.4E+11429i",
        "-0.4+1.4E+11429i",
        20,
        30,
        Nearest,
        Down,
        "-2.50af4E-10925874505219709505807445436290534146376082974292100032539238557610476173035672867955532506406270264760933998289905719447801785799162173756215503113660832778395895760375254055233468758999300199944156432017211701492601565314305548069183572609317623728823471106764931618331484633914080645386380979695885610663775754644652656315350523752290039173347231965437645026403469025598313116528152172298963788784898053774378548914549493133038389619375485308934930152328365430907261818083129605384538139089835897580800064192610477723624394272448499462432880544347045896308811883853312797015365955912168208490823088211454256653965678847404371804651349090439871794850643760227401495416441656720220982187109384573431721146200859127067113329938946959956104173017320201442170824874483295668651335196042344304758894642145605336335360757997294270178524650835684670022229350999297139445754894299994635265212374058367690828665573081799796399912640447019938559914260463634835264072902953808603688302204932799358714048936382400699041415704129575333514547150036383890101227707200056678493773123904963387786426724447977552014791012681872109682085050385750345554295300832692386130769288989206491464568341284414077757351478075356674922975418851428930002593592949999308342197434197575245233153549626689980373514118541072991604917978920465819322794128157972371288190701052064957319610284384362125653776575111729439529307017844177781879146021014707822447179700182791555289248807000265419729796140460363891938312145277113904296569150743841089926856853285938441368241060680563098787846510025745205979075643353270442992640092941829510865795482200501026036234773588386175139488692922816419233608917804118839707557401441140176733172960559004690707045587557278974694849485248364427060040530243002650143920534619270491394259233915501038497047052501124328255235986745643253291709875563687640628374933122075717581514586149459041716989517159949725992866553633082620574022467530630501170142415480472213417676640925123728429519442405465648370206404557223425699337927980909875370333675076266193012200112788159878893176712673778532152973961655098941570451792987525129688162540089210560043990911766610526029019011602111537520960596332426695230474198391252221161052973099895410169571637067755082962888094434807761343680338958816248923541146337824435686203294181758782407425145347731537877478767076206913756575525745610802997282375832462442728157683418965487247896288713224740807339741654682778821327031661844966301098473055574538046191342164012953370408605054931879476457033992262409731475618350512132824393407145475648589017008004451525541118761822567396568841662668729819369238182145005837301833717584807730835488236165892499935788128453558798327844066029989964081843422258938562223856939521894560384986642708470589160787536600365432551666850475818712032614570428670952152792152955133423790608703985428072267868346384242864334773882221426483295498416728234188810335054616428789000376850673212571578492050156738697316590904547941772574954851393951673228298576354340767381539455564411291797339533918971921167622478072412463382184159949071301690685778390593160541222526687354122096954675463163209580544066557429266906630232654024910289437620765217534952571530174489851131357132226422848362435093718942748235928270879250853507018200974482677667375330822819255836196750602743232069587088239524351961701094760720000187102146055445782531589499821766390413655601804114847459117331066792816687721510146104474390917990279189302872172882732283630871229640716063058821697058648946432208407316242757135615976424957324234314432727774407783492013573234649990650650278450222891161718859970808340051107574364579534426741937752831485894629148229434596795054031599310558353346012296480414483304813492775014476056948852666888372454387962952404973646954780692459036604619748417057297427470219834380448267867903429617600341487886296239683823022708393876634340434511445672878696152743326834667011745864012369142697070084495695272007353234307100480300547303355588007923821270449944841927832104467819269102253887272335584114458953315649823064327520396280195369175043639166466991971454234262886595388021699282648170825775939936342493408818441741649873269800300499047311539582301897862918910856384129024397611455731778173121815247778163659513272334298886147927052727606614675446626245760218545956539851205559882779808677817895913697445052545978547987017414107917593496022826887120779456830227118575227039108168672286863979528530055326728157214391752611621850415409065174995345758011026798052798278280248870585965159093579112349177168406784206451484356539592946166247738022258906090551423388567494195902498594680161045440963635492151650075924421487437540034630846431580331131901271320127816120083852160154327872149834357960855975162676808987069709085776268298991459160443951511499012731387262199309979310219159282766119862171543803294847113129523467592930869631344462393629542934390042192881021346133800893692118594493377762414256655933413441064681149932213410142106077437997937456851586455570545781849211893131996442163605021863111633811714309045921522616778698212073375418507731462550669704978993748047513435823737104816949252634788132654670697684228388985188249331058569588567776968648077383510490074262563559448397590582550544136252677609778608901630053201819389296477439095763025404328694197851722161675457047049214735274486793684944907361988696780399187086658039021375804703559446948859615704548392429436397931336149582531694444506555234152335027015119441460206202771695811341966934880030747966479726441646396091513736775092888013366843002874332959738526995761316447849901246731756771773792793768628807543627993161023120962307259777605368397833786735642480228487297261513073213892860318408435179427618306484411873941002901724480672900709569547607395722966029842290350968096896467331595780899883666704114633571825996048434731507018595560892435612006314551180950929645156044543233020868599477243880757280883952063511144069709572757862773125833919266201204332162043926802437834527960542601728058907784641334425251302602054186113939410933846567471185799695912595729310776512558932510157921598963542654224474747420326147511855950765128626039517116808698211510240382851354169831651209922802017640482255915629737422728919914822529611696003423848217411421935830129729895952523991416646515203526686446190831301241370682654771386662469253578480724068815129949367858786143611591243956287867911044035725455672012187837153510274555799887778067348110959470044097669943267506122380497936274733341241614336629657384731806823216825115300117994568804453749196318063317116984835728497787815547394524135017275686620268584111298919182421871925828131904305286301786872983381086296392834798116271304021762165164680869580888353601811005768155789258629505176053287622901120157491147967793514693180820543142974112032529590612997605485220983779210272894341107710376221069823987936623026837443989195723611559241513346779937894201128096034282044968092787853661968626665950370879792712775787052398080720866765167845970804092150865719661743294899867298771490545986304261363878229636912892519863948769589089131206941462707987321714078677118782289352232287900179669384532864186526596586925972922811099629193548944198098475096749290602014683628344654736480591564155191155197909597310526423076726265433583231118746331033040605254589617394931818338322002942656275230790935876745111414629909967206548892977711395483610587532190390995673608193702776916707763196516354661908945474598433733054587448388487938206683491176886184758006627484962085397597299745200134396030118153291145829780631780145881494791545570594475108112469925858978524801529986643937962109664113645381378704406367838610421344569656444795491381217051157758211508289890794978714064574435780386000077735346803393792345975449232842763044272079955171049921640288123009620560816979574887969103742410479165102719827323329095036271361485933110308585601000443441045351718628076610023675288989575026998687960289554852398088414675444975236050695873975542859781307166251574434402725313994016012133795426776342843480664366023101302588135827063060573026636640602998847991682632019164754413760119877151324510661751208460135849634815614569557810164989342925608261538679797173946051339813201537172976842282488559024037337280969068076631875900268332554173227908496851621492482639923501755223552048810293103604863096162363777403793387382132097312529884408514963380394118957440022832461283750444430636238609128985342221988110072047631556070791910799094780072465792791401947845001143967723205963938153034481014410949629619794783937434971192924955929655920852834155326251324830104460378909653418901433728530805986089200696224707335707683554778893746779201138197622147804167484380499210221863826884435637655154492032131986340112562876086359905920516021653734801074894536806647791267727192665144743844085960929940688283769269899965359864951258601835853111401700802657204773953614150706570544856879551488501793242010958879211558417218482265251973018127448544108573773207726053895759072302854338529590498298858396293719438992144672785921578575717803544245363883608086273542476381789837368546292590633347060202083038461548432625273422452554563722985249972259139981302278518930006820224890914881166842538901081521583481556824411444376188232762092029426818381149532421945561455306256402801853402584009331868596565140477483057514152884666516285692079259056257074736621481102821985304821993103633603539152833616130087051429564764699239469376186891924103964871119452580756081586712868256037613383239572374954922485045063824136339637988881561908465798522249410770800474466762794266260976358464936036975830920954916367478633519221335121561439418452119201405968010610956427177661299255908348333766870734893313524022087078057231375203138658657463567030159418774583973758792176242612786229409662470217421857159462121990654181973596687586354811760276381324046614990711199664612512152280520519462406537095868289803605392958938323561723971699466882988222159221924519401343332098296019350048634359793452480900685617080293631588145123681895367809551104027933793824809045476661943952352670650422065475494419737664973966390031350244977271114737916199162694315298315635966039373952460982593619352571969055842564075963198196249270969673410013948701384023303806741979270123809450163933974360543353490739213466250627291578508085764943393353671523190808509832705549761931315669509472461425315614010374477435383175794721240724771885595700315617996492996662773093791467990962137509381501405934162238625151943580530652053667092238023897945063545932612574486113335256811138418269385095209773032031060981003540991571169256850021433064356904341317300281900049898649289893265635272525791482595178031567072626047069336686552051404779253144817809971639859420017820736168195024337039388239813483498905880700162854250465944979138923951577811874843609014451618813722847454916114032310521851479834056682600754332987897609980413804737142677208857948979616998594500426539043006559981663103803627114877784212089036922776428998123412043662386645707933386754416467553709548461975805248482690877355035853611911961178385554907939050556338098468985493317558071164260671862627834795090204320099637674714251207578485496335638176120888298951691983929821032770343567882836817195996470128944936644855406677931691445343474432912667380848445044625325712561194714753033160832174886886115270419122595991547998419857873453731784955075081623413349049041317343731513870257078358677220657831250915292974653707581167172880073659006360856880076418145888419548654076493852863566856427344097688678707651882033525553187519141478864113143515425501653000922851283400970363478619384454826536209515929672443342812725774796556855763209909534077790387039442320190991966576882432428851057197936175203460282008502980962711123552573196762449824494112518919874464394580035937101205479564490755677650244148467277294056621532858377401891742477442363573317847009837832144412365060679757557102128329327658292005182814627197000955130251351171102226263030586619356318950596160473490294092167049614831477818755913535289834429997652151371811218447597266574336300740409834146152213523462320620345238879640527267573421412730126409553493386438147342320167615113710485292063422733789973776448297963422922328090286515393369606336200480810972909020399006756686235580038663148982092276338653553485553811249694569636938266488393419459017465396173021414895882910549745747862574538644041517728312813517341873277381853019840130432036313987797009823612795855081955732986452462886775308472252448379399813498082190107088056975488173011092809397950013877254462378958824386862906555960733247911306570094567466037314004872257230190396728890057508335386064301263452118271578258894848747895569345430968274188943306680512175941545726071520182619752043787807010231608463470233381321420014987169900835792032536259493674332505388094479951617489076661567129870662660623149414823861423998761982792586751022653251964265665088460506238113574915358330863545951737628382552781341148603525499520523885925542959343615914113819869563503111707636132056656931430641834404564770900852470024647096144645605071676318369140684793561185174150082615435010942111548732876170135232179412346305185842516238279520839679258521544581831099543793064815720175414658590797247899203752989619856733379991436937871925246043868839826390302726615286209822823776551340618878536203238987463419237069811580799446033565476411447117612109842587024179534458797224560881296462542147322880280228901867460689451552754004652865595239425885799934931526474514827331700971581058883656432648402558075957120074559293102055047222056180486639888150328768022667402447374445241471690112567842973468655293496563244496374987780312453231653017138158164514946061103933364180237368923-4.66199daE-10925874505219709505807445436290534146376082974292100032539238557610476173035672867955532506406270264760933998289905719447801785799162173756215503113660832778395895760375254055233468758999300199944156432017211701492601565314305548069183572609317623728823471106764931618331484633914080645386380979695885610663775754644652656315350523752290039173347231965437645026403469025598313116528152172298963788784898053774378548914549493133038389619375485308934930152328365430907261818083129605384538139089835897580800064192610477723624394272448499462432880544347045896308811883853312797015365955912168208490823088211454256653965678847404371804651349090439871794850643760227401495416441656720220982187109384573431721146200859127067113329938946959956104173017320201442170824874483295668651335196042344304758894642145605336335360757997294270178524650835684670022229350999297139445754894299994635265212374058367690828665573081799796399912640447019938559914260463634835264072902953808603688302204932799358714048936382400699041415704129575333514547150036383890101227707200056678493773123904963387786426724447977552014791012681872109682085050385750345554295300832692386130769288989206491464568341284414077757351478075356674922975418851428930002593592949999308342197434197575245233153549626689980373514118541072991604917978920465819322794128157972371288190701052064957319610284384362125653776575111729439529307017844177781879146021014707822447179700182791555289248807000265419729796140460363891938312145277113904296569150743841089926856853285938441368241060680563098787846510025745205979075643353270442992640092941829510865795482200501026036234773588386175139488692922816419233608917804118839707557401441140176733172960559004690707045587557278974694849485248364427060040530243002650143920534619270491394259233915501038497047052501124328255235986745643253291709875563687640628374933122075717581514586149459041716989517159949725992866553633082620574022467530630501170142415480472213417676640925123728429519442405465648370206404557223425699337927980909875370333675076266193012200112788159878893176712673778532152973961655098941570451792987525129688162540089210560043990911766610526029019011602111537520960596332426695230474198391252221161052973099895410169571637067755082962888094434807761343680338958816248923541146337824435686203294181758782407425145347731537877478767076206913756575525745610802997282375832462442728157683418965487247896288713224740807339741654682778821327031661844966301098473055574538046191342164012953370408605054931879476457033992262409731475618350512132824393407145475648589017008004451525541118761822567396568841662668729819369238182145005837301833717584807730835488236165892499935788128453558798327844066029989964081843422258938562223856939521894560384986642708470589160787536600365432551666850475818712032614570428670952152792152955133423790608703985428072267868346384242864334773882221426483295498416728234188810335054616428789000376850673212571578492050156738697316590904547941772574954851393951673228298576354340767381539455564411291797339533918971921167622478072412463382184159949071301690685778390593160541222526687354122096954675463163209580544066557429266906630232654024910289437620765217534952571530174489851131357132226422848362435093718942748235928270879250853507018200974482677667375330822819255836196750602743232069587088239524351961701094760720000187102146055445782531589499821766390413655601804114847459117331066792816687721510146104474390917990279189302872172882732283630871229640716063058821697058648946432208407316242757135615976424957324234314432727774407783492013573234649990650650278450222891161718859970808340051107574364579534426741937752831485894629148229434596795054031599310558353346012296480414483304813492775014476056948852666888372454387962952404973646954780692459036604619748417057297427470219834380448267867903429617600341487886296239683823022708393876634340434511445672878696152743326834667011745864012369142697070084495695272007353234307100480300547303355588007923821270449944841927832104467819269102253887272335584114458953315649823064327520396280195369175043639166466991971454234262886595388021699282648170825775939936342493408818441741649873269800300499047311539582301897862918910856384129024397611455731778173121815247778163659513272334298886147927052727606614675446626245760218545956539851205559882779808677817895913697445052545978547987017414107917593496022826887120779456830227118575227039108168672286863979528530055326728157214391752611621850415409065174995345758011026798052798278280248870585965159093579112349177168406784206451484356539592946166247738022258906090551423388567494195902498594680161045440963635492151650075924421487437540034630846431580331131901271320127816120083852160154327872149834357960855975162676808987069709085776268298991459160443951511499012731387262199309979310219159282766119862171543803294847113129523467592930869631344462393629542934390042192881021346133800893692118594493377762414256655933413441064681149932213410142106077437997937456851586455570545781849211893131996442163605021863111633811714309045921522616778698212073375418507731462550669704978993748047513435823737104816949252634788132654670697684228388985188249331058569588567776968648077383510490074262563559448397590582550544136252677609778608901630053201819389296477439095763025404328694197851722161675457047049214735274486793684944907361988696780399187086658039021375804703559446948859615704548392429436397931336149582531694444506555234152335027015119441460206202771695811341966934880030747966479726441646396091513736775092888013366843002874332959738526995761316447849901246731756771773792793768628807543627993161023120962307259777605368397833786735642480228487297261513073213892860318408435179427618306484411873941002901724480672900709569547607395722966029842290350968096896467331595780899883666704114633571825996048434731507018595560892435612006314551180950929645156044543233020868599477243880757280883952063511144069709572757862773125833919266201204332162043926802437834527960542601728058907784641334425251302602054186113939410933846567471185799695912595729310776512558932510157921598963542654224474747420326147511855950765128626039517116808698211510240382851354169831651209922802017640482255915629737422728919914822529611696003423848217411421935830129729895952523991416646515203526686446190831301241370682654771386662469253578480724068815129949367858786143611591243956287867911044035725455672012187837153510274555799887778067348110959470044097669943267506122380497936274733341241614336629657384731806823216825115300117994568804453749196318063317116984835728497787815547394524135017275686620268584111298919182421871925828131904305286301786872983381086296392834798116271304021762165164680869580888353601811005768155789258629505176053287622901120157491147967793514693180820543142974112032529590612997605485220983779210272894341107710376221069823987936623026837443989195723611559241513346779937894201128096034282044968092787853661968626665950370879792712775787052398080720866765167845970804092150865719661743294899867298771490545986304261363878229636912892519863948769589089131206941462707987321714078677118782289352232287900179669384532864186526596586925972922811099629193548944198098475096749290602014683628344654736480591564155191155197909597310526423076726265433583231118746331033040605254589617394931818338322002942656275230790935876745111414629909967206548892977711395483610587532190390995673608193702776916707763196516354661908945474598433733054587448388487938206683491176886184758006627484962085397597299745200134396030118153291145829780631780145881494791545570594475108112469925858978524801529986643937962109664113645381378704406367838610421344569656444795491381217051157758211508289890794978714064574435780386000077735346803393792345975449232842763044272079955171049921640288123009620560816979574887969103742410479165102719827323329095036271361485933110308585601000443441045351718628076610023675288989575026998687960289554852398088414675444975236050695873975542859781307166251574434402725313994016012133795426776342843480664366023101302588135827063060573026636640602998847991682632019164754413760119877151324510661751208460135849634815614569557810164989342925608261538679797173946051339813201537172976842282488559024037337280969068076631875900268332554173227908496851621492482639923501755223552048810293103604863096162363777403793387382132097312529884408514963380394118957440022832461283750444430636238609128985342221988110072047631556070791910799094780072465792791401947845001143967723205963938153034481014410949629619794783937434971192924955929655920852834155326251324830104460378909653418901433728530805986089200696224707335707683554778893746779201138197622147804167484380499210221863826884435637655154492032131986340112562876086359905920516021653734801074894536806647791267727192665144743844085960929940688283769269899965359864951258601835853111401700802657204773953614150706570544856879551488501793242010958879211558417218482265251973018127448544108573773207726053895759072302854338529590498298858396293719438992144672785921578575717803544245363883608086273542476381789837368546292590633347060202083038461548432625273422452554563722985249972259139981302278518930006820224890914881166842538901081521583481556824411444376188232762092029426818381149532421945561455306256402801853402584009331868596565140477483057514152884666516285692079259056257074736621481102821985304821993103633603539152833616130087051429564764699239469376186891924103964871119452580756081586712868256037613383239572374954922485045063824136339637988881561908465798522249410770800474466762794266260976358464936036975830920954916367478633519221335121561439418452119201405968010610956427177661299255908348333766870734893313524022087078057231375203138658657463567030159418774583973758792176242612786229409662470217421857159462121990654181973596687586354811760276381324046614990711199664612512152280520519462406537095868289803605392958938323561723971699466882988222159221924519401343332098296019350048634359793452480900685617080293631588145123681895367809551104027933793824809045476661943952352670650422065475494419737664973966390031350244977271114737916199162694315298315635966039373952460982593619352571969055842564075963198196249270969673410013948701384023303806741979270123809450163933974360543353490739213466250627291578508085764943393353671523190808509832705549761931315669509472461425315614010374477435383175794721240724771885595700315617996492996662773093791467990962137509381501405934162238625151943580530652053667092238023897945063545932612574486113335256811138418269385095209773032031060981003540991571169256850021433064356904341317300281900049898649289893265635272525791482595178031567072626047069336686552051404779253144817809971639859420017820736168195024337039388239813483498905880700162854250465944979138923951577811874843609014451618813722847454916114032310521851479834056682600754332987897609980413804737142677208857948979616998594500426539043006559981663103803627114877784212089036922776428998123412043662386645707933386754416467553709548461975805248482690877355035853611911961178385554907939050556338098468985493317558071164260671862627834795090204320099637674714251207578485496335638176120888298951691983929821032770343567882836817195996470128944936644855406677931691445343474432912667380848445044625325712561194714753033160832174886886115270419122595991547998419857873453731784955075081623413349049041317343731513870257078358677220657831250915292974653707581167172880073659006360856880076418145888419548654076493852863566856427344097688678707651882033525553187519141478864113143515425501653000922851283400970363478619384454826536209515929672443342812725774796556855763209909534077790387039442320190991966576882432428851057197936175203460282008502980962711123552573196762449824494112518919874464394580035937101205479564490755677650244148467277294056621532858377401891742477442363573317847009837832144412365060679757557102128329327658292005182814627197000955130251351171102226263030586619356318950596160473490294092167049614831477818755913535289834429997652151371811218447597266574336300740409834146152213523462320620345238879640527267573421412730126409553493386438147342320167615113710485292063422733789973776448297963422922328090286515393369606336200480810972909020399006756686235580038663148982092276338653553485553811249694569636938266488393419459017465396173021414895882910549745747862574538644041517728312813517341873277381853019840130432036313987797009823612795855081955732986452462886775308472252448379399813498082190107088056975488173011092809397950013877254462378958824386862906555960733247911306570094567466037314004872257230190396728890057508335386064301263452118271578258894848747895569345430968274188943306680512175941545726071520182619752043787807010231608463470233381321420014987169900835792032536259493674332505388094479951617489076661567129870662660623149414823861423998761982792586751022653251964265665088460506238113574915358330863545951737628382552781341148603525499520523885925542959343615914113819869563503111707636132056656931430641834404564770900852470024647096144645605071676318369140684793561185174150082615435010942111548732876170135232179412346305185842516238279520839679258521544581831099543793064815720175414658590797247899203752989619856733379991436937871925246043868839826390302726615286209822823776551340618878536203238987463419237069811580799446033565476411447117612109842587024179534458797224560881296462542147322880280228901867460689451552754004652865595239425885799934931526474514827331700971581058883656432648402558075957120074559293102055047222056180486639888150328768022667402447374445241471690112567842973468655293496563244496374987780312453231653017138158164514946061103933364180237380351i",
        Less,
        Greater,
    );
    test(
        "-1.0E+30+3.0i",
        "1.0E+30",
        20,
        30,
        Nearest,
        Down,
        "-9.8e7fE-32-2.e43d80bE-32i",
        Less,
        Greater,
    );
    test(
        "1.0E+30+1.0i",
        "3.0-1.0i",
        20,
        30,
        Nearest,
        Down,
        "1.6836eE-90+d.c4743c8E-91i",
        Less,
        Less,
    );
    // - a - conj(b) is an integer that is not small
    test(
        "100.4+1.0i",
        "0.4-1.0i",
        20,
        30,
        Nearest,
        Down,
        "0.1ae914+0.1420cf51i",
        Less,
        Less,
    );
    // - large arguments with a small result
    test(
        "1.0E+20",
        "1.0E+20+3.0i",
        20,
        30,
        Nearest,
        Down,
        "-1.b9f22E-604462909807314587353098-3.189ca84E-604462909807314587353098i",
        Less,
        Greater,
    );
    test(
        "1.0E+20",
        "-3.8E+20+1.0i",
        20,
        30,
        Nearest,
        Down,
        "2.241d4E-913017648183076732341900+b.fb71b08E-913017648183076732341901i",
        Greater,
        Less,
    );
    test(
        "-1.0E+20+1.0i",
        "-3.0E+20+1.0i",
        20,
        30,
        Nearest,
        Down,
        "-1.3f7aE+980775071547176333625326+2.114c206E+980775071547176333625325i",
        Less,
        Less,
    );
}

#[test]
fn test_beta_prec() {
    let test =
        |s, t, prec_re: u64, prec_im: u64, out: &str, o_re_out: Ordering, o_im_out: Ordering| {
            let x = ComplexBigExponentFloat::from_str(s).unwrap();
            let y = ComplexBigExponentFloat::from_str(t).unwrap();
            let mut z_1 = x.clone();
            let (o_re_1, o_im_1) = z_1.beta_prec_assign(y.clone(), prec_re, prec_im);
            let mut z_2 = x.clone();
            let (o_re_2, o_im_2) = z_2.beta_prec_assign_ref(&y, prec_re, prec_im);
            for (z, o_re, o_im) in [
                x.clone().beta_prec(y.clone(), prec_re, prec_im),
                x.clone().beta_prec_val_ref(&y, prec_re, prec_im),
                x.beta_prec_ref_val(y.clone(), prec_re, prec_im),
                x.beta_prec_ref_ref(&y, prec_re, prec_im),
                (z_1, o_re_1, o_im_1),
                (z_2, o_re_2, o_im_2),
            ] {
                assert!(z.is_valid());
                assert_eq!(z.to_string(), out);
                assert_eq!(o_re, o_re_out);
                assert_eq!(o_im, o_im_out);
            }
        };
    test(
        "0.33333333-2.7182818i",
        "1.5+0.5i",
        1,
        1,
        "0.00049+0.12i",
        Less,
        Greater,
    );
    test(
        "0.33333333-2.7182818i",
        "1.5+0.5i",
        10,
        5,
        "0.0006790+0.0977i",
        Less,
        Less,
    );
    test(
        "0.33333333-2.7182818i",
        "1.5+0.5i",
        53,
        80,
        "0.00067920900451825443+0.09905127855410406314840478i",
        Greater,
        Less,
    );
    test(
        "-3.1415927+0.1i",
        "2.5-1.25i",
        1,
        1,
        "-2.0+1.0i",
        Greater,
        Greater,
    );
    test(
        "-3.1415927+0.1i",
        "2.5-1.25i",
        10,
        5,
        "-2.2695+0.88i",
        Greater,
        Greater,
    );
    test(
        "-3.1415927+0.1i",
        "2.5-1.25i",
        53,
        80,
        "-2.2705270599684590+0.8650600833505170635264014i",
        Greater,
        Less,
    );
    test(
        "100.0+3.0i",
        "-20.5+7.0i",
        1,
        1,
        "4.4e12+8.8e12i",
        Less,
        Greater,
    );
    test(
        "100.0+3.0i",
        "-20.5+7.0i",
        10,
        5,
        "4.9220e12+6.87e12i",
        Less,
        Greater,
    );
    test(
        "100.0+3.0i",
        "-20.5+7.0i",
        53,
        80,
        "4922039460671.953+6773092385387.205461040285i",
        Less,
        Greater,
    );
    test(
        "0.001+0.002i",
        "4.0-0.5i",
        1,
        1,
        "2.6e2-5.1e2i",
        Greater,
        Less,
    );
    test(
        "0.001+0.002i",
        "4.0-0.5i",
        10,
        5,
        "203.0-416.0i",
        Greater,
        Less,
    );
    test(
        "0.001+0.002i",
        "4.0-0.5i",
        53,
        80,
        "202.95962675227395-409.4546636658742145341703i",
        Less,
        Less,
    );
    test("NaN", "1.0+1.0i", 10, 5, "NaN+NaN*i", Equal, Equal);
    test("1.0+NaN*i", "1.5", 10, 5, "NaN+NaN*i", Equal, Equal);
    test("1.5+0.5i", "NaN", 10, 5, "NaN+NaN*i", Equal, Equal);
    test("Infinity", "1.0+1.0i", 10, 5, "NaN+NaN*i", Equal, Equal);
    test("Infinity", "1.5", 10, 5, "NaN+NaN*i", Equal, Equal);
    test("1.5+Infinity*i", "1.5", 10, 5, "NaN+NaN*i", Equal, Equal);
    test("1.5", "-Infinity", 10, 5, "NaN+NaN*i", Equal, Equal);
    test("2.0", "1.0-Infinity*i", 10, 5, "NaN+NaN*i", Equal, Equal);
    test("0.0", "1.5+0.5i", 10, 5, "NaN+NaN*i", Equal, Equal);
    test("1.5+0.5i", "-2.0", 10, 5, "NaN+NaN*i", Equal, Equal);
    test("-1.0", "2.0", 10, 5, "NaN+NaN*i", Equal, Equal);
    test("0.0", "0.0", 10, 5, "NaN+NaN*i", Equal, Equal);
}

#[test]
#[should_panic]
fn beta_prec_round_fail_1() {
    let x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    let y = ComplexBigExponentFloat::from_str("1.5+0.5i").unwrap();
    x.beta_prec_round(y, 0, 10, Floor, Floor);
}

#[test]
#[should_panic]
fn beta_prec_round_val_ref_fail_1() {
    let x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    let y = ComplexBigExponentFloat::from_str("1.5+0.5i").unwrap();
    x.beta_prec_round_val_ref(&y, 0, 10, Floor, Floor);
}

#[test]
#[should_panic]
fn beta_prec_round_ref_val_fail_1() {
    let x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    let y = ComplexBigExponentFloat::from_str("1.5+0.5i").unwrap();
    x.beta_prec_round_ref_val(y, 0, 10, Floor, Floor);
}

#[test]
#[should_panic]
fn beta_prec_round_ref_ref_fail_1() {
    let x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    let y = ComplexBigExponentFloat::from_str("1.5+0.5i").unwrap();
    x.beta_prec_round_ref_ref(&y, 0, 10, Floor, Floor);
}

#[test]
#[should_panic]
fn beta_prec_round_assign_fail_1() {
    let mut x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    let y = ComplexBigExponentFloat::from_str("1.5+0.5i").unwrap();
    x.beta_prec_round_assign(y, 0, 10, Floor, Floor);
}

#[test]
#[should_panic]
fn beta_prec_round_assign_ref_fail_1() {
    let mut x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    let y = ComplexBigExponentFloat::from_str("1.5+0.5i").unwrap();
    x.beta_prec_round_assign_ref(&y, 0, 10, Floor, Floor);
}

#[test]
#[should_panic]
fn beta_prec_round_fail_2() {
    let x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    let y = ComplexBigExponentFloat::from_str("1.5+0.5i").unwrap();
    x.beta_prec_round(y, 10, 0, Floor, Floor);
}

#[test]
#[should_panic]
fn beta_prec_round_val_ref_fail_2() {
    let x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    let y = ComplexBigExponentFloat::from_str("1.5+0.5i").unwrap();
    x.beta_prec_round_val_ref(&y, 10, 0, Floor, Floor);
}

#[test]
#[should_panic]
fn beta_prec_round_ref_val_fail_2() {
    let x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    let y = ComplexBigExponentFloat::from_str("1.5+0.5i").unwrap();
    x.beta_prec_round_ref_val(y, 10, 0, Floor, Floor);
}

#[test]
#[should_panic]
fn beta_prec_round_ref_ref_fail_2() {
    let x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    let y = ComplexBigExponentFloat::from_str("1.5+0.5i").unwrap();
    x.beta_prec_round_ref_ref(&y, 10, 0, Floor, Floor);
}

#[test]
#[should_panic]
fn beta_prec_round_assign_fail_2() {
    let mut x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    let y = ComplexBigExponentFloat::from_str("1.5+0.5i").unwrap();
    x.beta_prec_round_assign(y, 10, 0, Floor, Floor);
}

#[test]
#[should_panic]
fn beta_prec_round_assign_ref_fail_2() {
    let mut x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    let y = ComplexBigExponentFloat::from_str("1.5+0.5i").unwrap();
    x.beta_prec_round_assign_ref(&y, 10, 0, Floor, Floor);
}

#[test]
#[should_panic]
fn beta_prec_round_fail_3() {
    let x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    let y = ComplexBigExponentFloat::from_str("1.5+0.5i").unwrap();
    x.beta_prec_round(y, 10, 10, Exact, Floor);
}

#[test]
#[should_panic]
fn beta_prec_round_val_ref_fail_3() {
    let x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    let y = ComplexBigExponentFloat::from_str("1.5+0.5i").unwrap();
    x.beta_prec_round_val_ref(&y, 10, 10, Exact, Floor);
}

#[test]
#[should_panic]
fn beta_prec_round_ref_val_fail_3() {
    let x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    let y = ComplexBigExponentFloat::from_str("1.5+0.5i").unwrap();
    x.beta_prec_round_ref_val(y, 10, 10, Exact, Floor);
}

#[test]
#[should_panic]
fn beta_prec_round_ref_ref_fail_3() {
    let x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    let y = ComplexBigExponentFloat::from_str("1.5+0.5i").unwrap();
    x.beta_prec_round_ref_ref(&y, 10, 10, Exact, Floor);
}

#[test]
#[should_panic]
fn beta_prec_round_assign_fail_3() {
    let mut x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    let y = ComplexBigExponentFloat::from_str("1.5+0.5i").unwrap();
    x.beta_prec_round_assign(y, 10, 10, Exact, Floor);
}

#[test]
#[should_panic]
fn beta_prec_round_assign_ref_fail_3() {
    let mut x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    let y = ComplexBigExponentFloat::from_str("1.5+0.5i").unwrap();
    x.beta_prec_round_assign_ref(&y, 10, 10, Exact, Floor);
}

#[test]
#[should_panic]
fn beta_prec_round_fail_4() {
    let x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    let y = ComplexBigExponentFloat::from_str("1.5+0.5i").unwrap();
    x.beta_prec_round(y, 10, 10, Floor, Exact);
}

#[test]
#[should_panic]
fn beta_prec_round_val_ref_fail_4() {
    let x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    let y = ComplexBigExponentFloat::from_str("1.5+0.5i").unwrap();
    x.beta_prec_round_val_ref(&y, 10, 10, Floor, Exact);
}

#[test]
#[should_panic]
fn beta_prec_round_ref_val_fail_4() {
    let x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    let y = ComplexBigExponentFloat::from_str("1.5+0.5i").unwrap();
    x.beta_prec_round_ref_val(y, 10, 10, Floor, Exact);
}

#[test]
#[should_panic]
fn beta_prec_round_ref_ref_fail_4() {
    let x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    let y = ComplexBigExponentFloat::from_str("1.5+0.5i").unwrap();
    x.beta_prec_round_ref_ref(&y, 10, 10, Floor, Exact);
}

#[test]
#[should_panic]
fn beta_prec_round_assign_fail_4() {
    let mut x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    let y = ComplexBigExponentFloat::from_str("1.5+0.5i").unwrap();
    x.beta_prec_round_assign(y, 10, 10, Floor, Exact);
}

#[test]
#[should_panic]
fn beta_prec_round_assign_ref_fail_4() {
    let mut x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    let y = ComplexBigExponentFloat::from_str("1.5+0.5i").unwrap();
    x.beta_prec_round_assign_ref(&y, 10, 10, Floor, Exact);
}

#[test]
#[should_panic]
fn beta_prec_fail_1() {
    let x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    let y = ComplexBigExponentFloat::from_str("1.5+0.5i").unwrap();
    x.beta_prec(y, 0, 10);
}

#[test]
#[should_panic]
fn beta_prec_val_ref_fail_1() {
    let x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    let y = ComplexBigExponentFloat::from_str("1.5+0.5i").unwrap();
    x.beta_prec_val_ref(&y, 0, 10);
}

#[test]
#[should_panic]
fn beta_prec_ref_val_fail_1() {
    let x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    let y = ComplexBigExponentFloat::from_str("1.5+0.5i").unwrap();
    x.beta_prec_ref_val(y, 0, 10);
}

#[test]
#[should_panic]
fn beta_prec_ref_ref_fail_1() {
    let x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    let y = ComplexBigExponentFloat::from_str("1.5+0.5i").unwrap();
    x.beta_prec_ref_ref(&y, 0, 10);
}

#[test]
#[should_panic]
fn beta_prec_assign_fail_1() {
    let mut x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    let y = ComplexBigExponentFloat::from_str("1.5+0.5i").unwrap();
    x.beta_prec_assign(y, 0, 10);
}

#[test]
#[should_panic]
fn beta_prec_assign_ref_fail_1() {
    let mut x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    let y = ComplexBigExponentFloat::from_str("1.5+0.5i").unwrap();
    x.beta_prec_assign_ref(&y, 0, 10);
}

#[test]
#[should_panic]
fn beta_prec_fail_2() {
    let x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    let y = ComplexBigExponentFloat::from_str("1.5+0.5i").unwrap();
    x.beta_prec(y, 10, 0);
}

#[test]
#[should_panic]
fn beta_prec_val_ref_fail_2() {
    let x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    let y = ComplexBigExponentFloat::from_str("1.5+0.5i").unwrap();
    x.beta_prec_val_ref(&y, 10, 0);
}

#[test]
#[should_panic]
fn beta_prec_ref_val_fail_2() {
    let x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    let y = ComplexBigExponentFloat::from_str("1.5+0.5i").unwrap();
    x.beta_prec_ref_val(y, 10, 0);
}

#[test]
#[should_panic]
fn beta_prec_ref_ref_fail_2() {
    let x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    let y = ComplexBigExponentFloat::from_str("1.5+0.5i").unwrap();
    x.beta_prec_ref_ref(&y, 10, 0);
}

#[test]
#[should_panic]
fn beta_prec_assign_fail_2() {
    let mut x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    let y = ComplexBigExponentFloat::from_str("1.5+0.5i").unwrap();
    x.beta_prec_assign(y, 10, 0);
}

#[test]
#[should_panic]
fn beta_prec_assign_ref_fail_2() {
    let mut x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    let y = ComplexBigExponentFloat::from_str("1.5+0.5i").unwrap();
    x.beta_prec_assign_ref(&y, 10, 0);
}

#[allow(clippy::needless_pass_by_value)]
fn beta_prec_round_helper(
    (x, y, prec_re, prec_im, rm_re, rm_im): (
        ComplexBigExponentFloat,
        ComplexBigExponentFloat,
        u64,
        u64,
        RoundingMode,
        RoundingMode,
    ),
) {
    let (z, o_re, o_im) = x.beta_prec_round_ref_ref(&y, prec_re, prec_im, rm_re, rm_im);
    assert!(z.is_valid());
    let mut z_1 = x.clone();
    let (o_re_1, o_im_1) = z_1.beta_prec_round_assign(y.clone(), prec_re, prec_im, rm_re, rm_im);
    let mut z_2 = x.clone();
    let (o_re_2, o_im_2) = z_2.beta_prec_round_assign_ref(&y, prec_re, prec_im, rm_re, rm_im);
    for (z_alt, o_re_alt, o_im_alt) in [
        x.clone()
            .beta_prec_round(y.clone(), prec_re, prec_im, rm_re, rm_im),
        x.clone()
            .beta_prec_round_val_ref(&y, prec_re, prec_im, rm_re, rm_im),
        x.beta_prec_round_ref_val(y.clone(), prec_re, prec_im, rm_re, rm_im),
        x.beta_prec_round_ref_ref(&y, prec_re, prec_im, rm_re, rm_im),
        (z_1, o_re_1, o_im_1),
        (z_2, o_re_2, o_im_2),
    ] {
        assert_eq!(
            ComparableComplexBigExponentFloatRef(&z_alt),
            ComparableComplexBigExponentFloatRef(&z)
        );
        assert_eq!(o_re_alt, o_re);
        assert_eq!(o_im_alt, o_im);
    }
    // - B(y, x) = B(x, y)
    let (z_alt, o_re_alt, o_im_alt) = y.beta_prec_round_ref_ref(&x, prec_re, prec_im, rm_re, rm_im);
    assert_eq!(
        ComparableComplexBigExponentFloatRef(&z_alt),
        ComparableComplexBigExponentFloatRef(&z)
    );
    assert_eq!(o_re_alt, o_re);
    assert_eq!(o_im_alt, o_im);
    if !z.real.is_nan() {
        // - B(conj(x), conj(y)) = conj(B(x, y))
        let (z_alt, o_re_alt, o_im_alt) =
            (&x).conjugate()
                .beta_prec_round((&y).conjugate(), prec_re, prec_im, rm_re, -rm_im);
        assert_eq!(z_alt, (&z).conjugate());
        assert_eq!(o_re_alt, o_re);
        assert_eq!(o_im_alt, o_im.reverse());
    }
    if !z.real.is_nan() && x.imaginary == 0u32 && y.imaginary == 0u32 {
        // - agrees with the real function
        let (w, o) = x
            .real
            .clone()
            .beta_prec_round(y.real.clone(), prec_re, rm_re);
        assert_eq!(z.real, w);
        assert_eq!(o_re, o);
        assert_eq!(z.imaginary, 0u32);
        assert_eq!(o_im, Equal);
    }
}

#[test]
fn beta_prec_round_properties() {
    complex_big_exponent_float_beta_part_precs_and_rms_gen()
        .test_properties(beta_prec_round_helper);
    complex_big_exponent_float_beta_part_precs_and_rms_gen_var_1()
        .test_properties(beta_prec_round_helper);
}

#[test]
fn beta_prec_properties() {
    complex_big_exponent_float_beta_part_precs_gen().test_properties(|(x, y, prec_re, prec_im)| {
        let (z, o_re, o_im) = x.beta_prec_round_ref_ref(&y, prec_re, prec_im, Nearest, Nearest);
        let mut z_1 = x.clone();
        let (o_re_1, o_im_1) = z_1.beta_prec_assign(y.clone(), prec_re, prec_im);
        let mut z_2 = x.clone();
        let (o_re_2, o_im_2) = z_2.beta_prec_assign_ref(&y, prec_re, prec_im);
        for (z_alt, o_re_alt, o_im_alt) in [
            x.clone().beta_prec(y.clone(), prec_re, prec_im),
            x.clone().beta_prec_val_ref(&y, prec_re, prec_im),
            x.beta_prec_ref_val(y.clone(), prec_re, prec_im),
            x.beta_prec_ref_ref(&y, prec_re, prec_im),
            (z_1, o_re_1, o_im_1),
            (z_2, o_re_2, o_im_2),
        ] {
            assert_eq!(
                ComparableComplexBigExponentFloatRef(&z_alt),
                ComparableComplexBigExponentFloatRef(&z)
            );
            assert_eq!(o_re_alt, o_re);
            assert_eq!(o_im_alt, o_im);
        }
    });
}
