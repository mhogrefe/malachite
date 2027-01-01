// Copyright © 2027 Mikhail Hogrefe
//
// This file is part of Malachite.
//
// Malachite is free software: you can redistribute it and/or modify it under the terms of the GNU
// Lesser General Public License (LGPL) as published by the Free Software Foundation; either version
// 3 of the License, or (at your option) any later version. See <https://www.gnu.org/licenses/>.

use core::str::FromStr;
use malachite_base::num::arithmetic::traits::Conjugate;
use malachite_base::num::conversion::traits::{FromStringBase, ToStringBase};
use malachite_base::num::gamma::traits::{Beta, BetaAssign};
use malachite_base::oracle_row;
use malachite_base::rounding_modes::RoundingMode::{self, *};
use malachite_float::test_util::generators::{
    complex_float_beta_part_precs_and_rms_gen, complex_float_beta_rms_gen, complex_float_pair_gen,
    complex_float_pair_part_precs_gen,
};
use malachite_float::{
    BigExponentFloat, ComparableComplexFloatRef, ComplexBigExponentFloat, ComplexFloat, Float,
};
use std::cmp::Ordering::{self, *};
use std::cmp::max;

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
        let x = ComplexFloat::from_str(s).unwrap();
        let y = ComplexFloat::from_str(t).unwrap();
        let (z, o_re, o_im) = x.beta_prec_round_ref_ref(&y, prec_re, prec_im, rm_re, rm_im);
        oracle_row!(
            "azurite",
            "az_complex_float",
            "({:#x}).beta_prec_round_ref_ref({:#x}, {prec_re}, {prec_im}, {rm_re}, {rm_im}) = ({:#x}, {o_re:?}, {o_im:?})",
            ComparableComplexFloatRef(&x),
            ComparableComplexFloatRef(&y),
            ComparableComplexFloatRef(&z)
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
            assert_eq!(ComparableComplexFloatRef(&z).to_string(), out);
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
        "0.00049#1+0.12#1i",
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
        "0.00098#1+0.062#1i",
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
        "0.00049#1+0.12#1i",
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
        "0.00098#1+0.062#1i",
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
        "0.00049#1+0.12#1i",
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
        "0.00067902#10+0.102#5i",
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
        "0.00067997#10+0.0977#5i",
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
        "0.00067902#10+0.102#5i",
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
        "0.00067997#10+0.0977#5i",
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
        "0.00067902#10+0.0977#5i",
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
        "0.00067920900451825432#53+0.099051278554104063148404885#80i",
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
        "0.00067920900451825443#53+0.099051278554104063148404782#80i",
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
        "0.00067920900451825432#53+0.099051278554104063148404885#80i",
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
        "0.00067920900451825443#53+0.099051278554104063148404782#80i",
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
        "0.00067920900451825443#53+0.099051278554104063148404782#80i",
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
        "-4.0#1+1.0#1i",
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
        "-2.0#1+0.50#1i",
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
        "-2.0#1+1.0#1i",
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
        "-4.0#1+0.50#1i",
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
        "-2.0#1+1.0#1i",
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
        "-2.2734#10+0.875#5i",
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
        "-2.2695#10+0.844#5i",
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
        "-2.2695#10+0.875#5i",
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
        "-2.2734#10+0.844#5i",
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
        "-2.2695#10+0.875#5i",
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
        "-2.2705270599684595#53+0.86506008335051706352640226#80i",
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
        "-2.2705270599684590#53+0.86506008335051706352640143#80i",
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
        "-2.2705270599684590#53+0.86506008335051706352640226#80i",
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
        "-2.2705270599684595#53+0.86506008335051706352640143#80i",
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
        "-2.2705270599684590#53+0.86506008335051706352640143#80i",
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
        "4.4e12#1+8.8e12#1i",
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
        "8.8e12#1+4.4e12#1i",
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
        "4.4e12#1+8.8e12#1i",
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
        "8.8e12#1+4.4e12#1i",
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
        "4.4e12#1+8.8e12#1i",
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
        "4.9220e12#10+6.87e12#5i",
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
        "4.9306e12#10+6.60e12#5i",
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
        "4.9220e12#10+6.87e12#5i",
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
        "4.9306e12#10+6.60e12#5i",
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
        "4.9220e12#10+6.87e12#5i",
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
        "4922039460671.9531#53+6773092385387.2054610402847#80i",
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
        "4922039460671.9541#53+6773092385387.2054610402774#80i",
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
        "4922039460671.9531#53+6773092385387.2054610402847#80i",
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
        "4922039460671.9541#53+6773092385387.2054610402774#80i",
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
        "4922039460671.9531#53+6773092385387.2054610402847#80i",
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
        "1.3e2#1-2.6e2#1i",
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
        "2.6e2#1-5.1e2#1i",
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
        "1.3e2#1-5.1e2#1i",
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
        "2.6e2#1-2.6e2#1i",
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
        "2.6e2#1-5.1e2#1i",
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
        "202.75#10-400.0#5i",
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
        "203.00#10-416.0#5i",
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
        "202.75#10-416.0#5i",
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
        "203.00#10-400.0#5i",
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
        "203.00#10-416.0#5i",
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
        "202.95962675227395#53-409.45466366587421453416986#80i",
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
        "202.95962675227398#53-409.45466366587421453417029#80i",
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
        "202.95962675227395#53-409.45466366587421453417029#80i",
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
        "202.95962675227398#53-409.45466366587421453416986#80i",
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
        "202.95962675227395#53-409.45466366587421453417029#80i",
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
    test(
        "1.5",
        "2.5",
        10,
        5,
        Nearest,
        Floor,
        "0.19629#10",
        Less,
        Equal,
    );
    test(
        "1.5+0.0i",
        "2.5-0.0i",
        10,
        5,
        Nearest,
        Floor,
        "0.19629#10",
        Less,
        Equal,
    );
    test(
        "1.5-0.0i",
        "2.5-0.0i",
        10,
        5,
        Nearest,
        Floor,
        "0.19629#10-0.0i",
        Less,
        Equal,
    );
    test(
        "-0.5",
        "2.0-0.0i",
        10,
        5,
        Nearest,
        Floor,
        "-4.0000#10",
        Equal,
        Equal,
    );
    test("0.5", "-1.5", 10, 5, Nearest, Floor, "0.0", Equal, Equal);
    test(
        "0.5-0.0i",
        "-1.5-0.0i",
        10,
        5,
        Nearest,
        Floor,
        "-0.0i",
        Equal,
        Equal,
    );
    test(
        "3.0",
        "2.0",
        10,
        5,
        Floor,
        Exact,
        "0.083252#10",
        Less,
        Equal,
    );
    test("0.5", "1.0", 10, 5, Exact, Exact, "2.0000#10", Equal, Equal);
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
        "0.50000#10-0.500#5i",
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
        "0.25000#10+0.250#5i",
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
        "0.035278#10-0.0605#5i",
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
        "-272.0#5i",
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
        "-2.1333351#20i",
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
        "-0.12947631#20-0.035361171#20i",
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
        "-5.1410085e17#20i",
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
        "-1.0160466e18#20",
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
        "6.9804359e295#20",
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
        "0.31301022#20",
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
        "-5.1091423e-13#20",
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
        "0.011733532#20i",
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
        "-0.27101517#20",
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
        "0.19235229#20-0.19163537#20i",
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
        "-0.033876896#20+0.27101469#20i",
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
        "0.71865940#20-2.8746414#20i",
        Less,
        Less,
    );
}

// A part of the result is 0 only because of a rational factor. The rows are not recorded for
// Azurite, which returns NaN for them.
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
        let x = ComplexFloat::from_str(s).unwrap();
        let y = ComplexFloat::from_str(t).unwrap();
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
            assert_eq!(ComparableComplexFloatRef(&z).to_string(), out);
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
        "-0.45338154#20",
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
        "-0.45338154#20",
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
        "-1.9442635#20i",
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
        "-1.9442635#20i",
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
        let x = ComplexFloat::from_string_base(16, s).unwrap();
        let y = ComplexFloat::from_string_base(16, t).unwrap();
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
            assert_eq!(ComparableComplexFloatRef(&z).to_string_base(16), out);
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
        "1.00000-3.fffffffE-100000000i",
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
        "1.00000E+1000+f.ffffffcE+99999i",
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
        "0.80000-9.b2e00ecE-61i",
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
        "5.00000E-762982+7.ffffffeE+22326i",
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
        "1.80000E-8095+1.1ffffff8E-16285i",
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
        "0.80000-9.b2e00ecE-6001i",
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
        "-6.66668E+4276059-8.0000000E+120316i",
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
        "2.00000-1.3a37a020E-100000000i",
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
        "1.00000E+80000000-f.ffffffcE+89999999i",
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
        "-6.66668E+13655-2.0000000E-7047i",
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
        "1.00000E-10000000-d.3881f30E-10000095i",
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
        "-4.00000+1.8b90bfb8E-5000i",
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
        "0.000200000+3.fffffffE-50008i",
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
        "-1.00000000E+5000-f.fffffffffffffffffffffffffffffaaaaaaa8E-16i",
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
        "-1.00000000E+5000-1.0000000000000000000000000000007ffcE-20i",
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
        "1.00000E+1000-1.997b5a60i",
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
        "-2.5aac8-1.00000000E+1000i",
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
        "8.0000E-11-8.0000000E-11i",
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
        "4.00000E-200000-3.2c47d64E-299995i",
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
        "-4.00000E+1469515-1.99999998E+379073i",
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
        "1.00000E-200+2.0000000E-330i",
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
        "-2.00000E-1000000+5.49cda98E-1000995i",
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
        "3.fffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffff7c1478750f31ecE-2000-8.1f1fdc2e0d559e6ae181af4d0f0838ee421c1603bb265c75bc926ca0341017f251a460cf83a48e0dde0a2fe66f2c73dbb08185132b0E-2047i",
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
        "1.807c0E-100000002-2.bc12625E-200000002i",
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
        "5.78250E-100000002+0.0300f7f62i",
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
        "1.00000E-20+3.80772e6E-1019i",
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
        "1.807bfb1000073b284c375d0fd48965da7ddbe10ec784941284b7181572a0d5b020c339587d90821dbf990157c63a1ccf62d07c814880E-52-2.bc1262543bcf9a0dbf86edaf5d3043d9bcd758a86997c04814881464984ff8e2d11679ae042061bb053f538576d36d09348a5e5a3c6ca0E-102i",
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
        "1.00000E-16+2.cf04a65E-35i",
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
        "0.0",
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
        "b.7113E-225-1.08241890E-224i",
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
        "-0.0",
        Greater,
        Less,
    );
    test(
        "1.0E+20i",
        "2.8-1.3E+20i",
        20,
        30,
        Nearest,
        Down,
        "-0.0",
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
        "-0.0-0.0i",
        Greater,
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
        "0.1ae914+0.1420cf510i",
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
        "-0.0-0.0i",
        Greater,
        Greater,
    );
    test(
        "1.0E+20",
        "-3.8E+20+1.0i",
        20,
        30,
        Nearest,
        Down,
        "0.0",
        Less,
        Less,
    );
    test(
        "-1.0E+20+1.0i",
        "-3.0E+20+1.0i",
        20,
        30,
        Nearest,
        Down,
        "-Infinity+7.ffffffeE+268435455i",
        Less,
        Less,
    );
}

#[test]
fn test_beta_prec() {
    let test =
        |s, t, prec_re: u64, prec_im: u64, out: &str, o_re_out: Ordering, o_im_out: Ordering| {
            let x = ComplexFloat::from_str(s).unwrap();
            let y = ComplexFloat::from_str(t).unwrap();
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
                assert_eq!(ComparableComplexFloatRef(&z).to_string(), out);
                assert_eq!(o_re, o_re_out);
                assert_eq!(o_im, o_im_out);
            }
        };
    test(
        "0.33333333-2.7182818i",
        "1.5+0.5i",
        1,
        1,
        "0.00049#1+0.12#1i",
        Less,
        Greater,
    );
    test(
        "0.33333333-2.7182818i",
        "1.5+0.5i",
        10,
        5,
        "0.00067902#10+0.0977#5i",
        Less,
        Less,
    );
    test(
        "0.33333333-2.7182818i",
        "1.5+0.5i",
        53,
        80,
        "0.00067920900451825443#53+0.099051278554104063148404782#80i",
        Greater,
        Less,
    );
    test(
        "-3.1415927+0.1i",
        "2.5-1.25i",
        1,
        1,
        "-2.0#1+1.0#1i",
        Greater,
        Greater,
    );
    test(
        "-3.1415927+0.1i",
        "2.5-1.25i",
        10,
        5,
        "-2.2695#10+0.875#5i",
        Greater,
        Greater,
    );
    test(
        "-3.1415927+0.1i",
        "2.5-1.25i",
        53,
        80,
        "-2.2705270599684590#53+0.86506008335051706352640143#80i",
        Greater,
        Less,
    );
    test(
        "100.0+3.0i",
        "-20.5+7.0i",
        1,
        1,
        "4.4e12#1+8.8e12#1i",
        Less,
        Greater,
    );
    test(
        "100.0+3.0i",
        "-20.5+7.0i",
        10,
        5,
        "4.9220e12#10+6.87e12#5i",
        Less,
        Greater,
    );
    test(
        "100.0+3.0i",
        "-20.5+7.0i",
        53,
        80,
        "4922039460671.9531#53+6773092385387.2054610402847#80i",
        Less,
        Greater,
    );
    test(
        "0.001+0.002i",
        "4.0-0.5i",
        1,
        1,
        "2.6e2#1-5.1e2#1i",
        Greater,
        Less,
    );
    test(
        "0.001+0.002i",
        "4.0-0.5i",
        10,
        5,
        "203.00#10-416.0#5i",
        Greater,
        Less,
    );
    test(
        "0.001+0.002i",
        "4.0-0.5i",
        53,
        80,
        "202.95962675227395#53-409.45466366587421453417029#80i",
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
fn test_beta_round() {
    let test = |s, t, rm_re, rm_im, out: &str, o_re_out: Ordering, o_im_out: Ordering| {
        let x = ComplexFloat::from_str(s).unwrap();
        let y = ComplexFloat::from_str(t).unwrap();
        let mut z_1 = x.clone();
        let (o_re_1, o_im_1) = z_1.beta_round_assign(y.clone(), rm_re, rm_im);
        let mut z_2 = x.clone();
        let (o_re_2, o_im_2) = z_2.beta_round_assign_ref(&y, rm_re, rm_im);
        for (z, o_re, o_im) in [
            x.clone().beta_round(y.clone(), rm_re, rm_im),
            x.clone().beta_round_val_ref(&y, rm_re, rm_im),
            x.beta_round_ref_val(y.clone(), rm_re, rm_im),
            x.beta_round_ref_ref(&y, rm_re, rm_im),
            (z_1, o_re_1, o_im_1),
            (z_2, o_re_2, o_im_2),
        ] {
            assert!(z.is_valid());
            assert_eq!(ComparableComplexFloatRef(&z).to_string(), out);
            assert_eq!(o_re, o_re_out);
            assert_eq!(o_im, o_im_out);
        }
    };
    test(
        "0.33333333-2.7182818i",
        "1.5+0.5i",
        Floor,
        Ceiling,
        "0.0006792089989#27+0.09905127902#27i",
        Less,
        Greater,
    );
    test(
        "0.33333333-2.7182818i",
        "1.5+0.5i",
        Ceiling,
        Floor,
        "0.0006792090062#27+0.09905127808#27i",
        Greater,
        Less,
    );
    test(
        "0.33333333-2.7182818i",
        "1.5+0.5i",
        Down,
        Up,
        "0.0006792089989#27+0.09905127902#27i",
        Less,
        Greater,
    );
    test(
        "0.33333333-2.7182818i",
        "1.5+0.5i",
        Up,
        Down,
        "0.0006792090062#27+0.09905127808#27i",
        Greater,
        Less,
    );
    test(
        "0.33333333-2.7182818i",
        "1.5+0.5i",
        Nearest,
        Nearest,
        "0.0006792090062#27+0.09905127902#27i",
        Greater,
        Greater,
    );
    test(
        "-3.1415927+0.1i",
        "2.5-1.25i",
        Floor,
        Ceiling,
        "-2.270527065#27+0.8650600836#27i",
        Less,
        Greater,
    );
    test(
        "-3.1415927+0.1i",
        "2.5-1.25i",
        Ceiling,
        Floor,
        "-2.270527035#27+0.8650600761#27i",
        Greater,
        Less,
    );
    test(
        "-3.1415927+0.1i",
        "2.5-1.25i",
        Down,
        Up,
        "-2.270527035#27+0.8650600836#27i",
        Greater,
        Greater,
    );
    test(
        "-3.1415927+0.1i",
        "2.5-1.25i",
        Up,
        Down,
        "-2.270527065#27+0.8650600761#27i",
        Less,
        Less,
    );
    test(
        "-3.1415927+0.1i",
        "2.5-1.25i",
        Nearest,
        Nearest,
        "-2.270527065#27+0.8650600836#27i",
        Less,
        Greater,
    );
    test(
        "100.0+3.0i",
        "-20.5+7.0i",
        Floor,
        Ceiling,
        "4.81e12#6+6.87e12#6i",
        Less,
        Greater,
    );
    test(
        "100.0+3.0i",
        "-20.5+7.0i",
        Ceiling,
        Floor,
        "4.95e12#6+6.73e12#6i",
        Greater,
        Less,
    );
    test(
        "100.0+3.0i",
        "-20.5+7.0i",
        Down,
        Up,
        "4.81e12#6+6.87e12#6i",
        Less,
        Greater,
    );
    test(
        "100.0+3.0i",
        "-20.5+7.0i",
        Up,
        Down,
        "4.95e12#6+6.73e12#6i",
        Greater,
        Less,
    );
    test(
        "100.0+3.0i",
        "-20.5+7.0i",
        Nearest,
        Nearest,
        "4.95e12#6+6.73e12#6i",
        Greater,
        Less,
    );
    test(
        "0.001+0.002i",
        "4.0-0.5i",
        Floor,
        Ceiling,
        "192.0#4-384.0#4i",
        Less,
        Greater,
    );
    test(
        "0.001+0.002i",
        "4.0-0.5i",
        Ceiling,
        Floor,
        "208.0#4-416.0#4i",
        Greater,
        Less,
    );
    test(
        "0.001+0.002i",
        "4.0-0.5i",
        Down,
        Up,
        "192.0#4-416.0#4i",
        Less,
        Less,
    );
    test(
        "0.001+0.002i",
        "4.0-0.5i",
        Up,
        Down,
        "208.0#4-384.0#4i",
        Greater,
        Greater,
    );
    test(
        "0.001+0.002i",
        "4.0-0.5i",
        Nearest,
        Nearest,
        "208.0#4-416.0#4i",
        Greater,
        Less,
    );
    test("0.5", "1.0", Floor, Ceiling, "2.0#1", Equal, Equal);
    test("0.5", "1.0", Ceiling, Floor, "2.0#1", Equal, Equal);
    test("0.5", "1.0", Down, Up, "2.0#1", Equal, Equal);
    test("0.5", "1.0", Up, Down, "2.0#1", Equal, Equal);
    test("0.5", "1.0", Nearest, Nearest, "2.0#1", Equal, Equal);
    test("0.0", "1.5", Floor, Ceiling, "NaN+NaN*i", Equal, Equal);
    test("0.0", "1.5", Ceiling, Floor, "NaN+NaN*i", Equal, Equal);
    test("0.0", "1.5", Down, Up, "NaN+NaN*i", Equal, Equal);
    test("0.0", "1.5", Up, Down, "NaN+NaN*i", Equal, Equal);
    test("0.0", "1.5", Nearest, Nearest, "NaN+NaN*i", Equal, Equal);
    test(
        "1.5+0.5i", "1.5-0.5i", Floor, Ceiling, "0.25#2", Less, Equal,
    );
    test(
        "1.5+0.5i", "1.5-0.5i", Ceiling, Floor, "0.38#2", Greater, Equal,
    );
    test("1.5+0.5i", "1.5-0.5i", Down, Up, "0.25#2", Less, Equal);
    test("1.5+0.5i", "1.5-0.5i", Up, Down, "0.38#2", Greater, Equal);
    test(
        "1.5+0.5i", "1.5-0.5i", Nearest, Nearest, "0.38#2", Greater, Equal,
    );
}

#[test]
#[should_panic]
fn beta_prec_round_fail_1() {
    let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    let y = ComplexFloat::from_str("1.5+0.5i").unwrap();
    x.beta_prec_round(y, 0, 10, Floor, Floor);
}

#[test]
#[should_panic]
fn beta_prec_round_val_ref_fail_1() {
    let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    let y = ComplexFloat::from_str("1.5+0.5i").unwrap();
    x.beta_prec_round_val_ref(&y, 0, 10, Floor, Floor);
}

#[test]
#[should_panic]
fn beta_prec_round_ref_val_fail_1() {
    let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    let y = ComplexFloat::from_str("1.5+0.5i").unwrap();
    x.beta_prec_round_ref_val(y, 0, 10, Floor, Floor);
}

#[test]
#[should_panic]
fn beta_prec_round_ref_ref_fail_1() {
    let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    let y = ComplexFloat::from_str("1.5+0.5i").unwrap();
    x.beta_prec_round_ref_ref(&y, 0, 10, Floor, Floor);
}

#[test]
#[should_panic]
fn beta_prec_round_assign_fail_1() {
    let mut x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    let y = ComplexFloat::from_str("1.5+0.5i").unwrap();
    x.beta_prec_round_assign(y, 0, 10, Floor, Floor);
}

#[test]
#[should_panic]
fn beta_prec_round_assign_ref_fail_1() {
    let mut x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    let y = ComplexFloat::from_str("1.5+0.5i").unwrap();
    x.beta_prec_round_assign_ref(&y, 0, 10, Floor, Floor);
}

#[test]
#[should_panic]
fn beta_prec_round_fail_2() {
    let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    let y = ComplexFloat::from_str("1.5+0.5i").unwrap();
    x.beta_prec_round(y, 10, 0, Floor, Floor);
}

#[test]
#[should_panic]
fn beta_prec_round_val_ref_fail_2() {
    let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    let y = ComplexFloat::from_str("1.5+0.5i").unwrap();
    x.beta_prec_round_val_ref(&y, 10, 0, Floor, Floor);
}

#[test]
#[should_panic]
fn beta_prec_round_ref_val_fail_2() {
    let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    let y = ComplexFloat::from_str("1.5+0.5i").unwrap();
    x.beta_prec_round_ref_val(y, 10, 0, Floor, Floor);
}

#[test]
#[should_panic]
fn beta_prec_round_ref_ref_fail_2() {
    let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    let y = ComplexFloat::from_str("1.5+0.5i").unwrap();
    x.beta_prec_round_ref_ref(&y, 10, 0, Floor, Floor);
}

#[test]
#[should_panic]
fn beta_prec_round_assign_fail_2() {
    let mut x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    let y = ComplexFloat::from_str("1.5+0.5i").unwrap();
    x.beta_prec_round_assign(y, 10, 0, Floor, Floor);
}

#[test]
#[should_panic]
fn beta_prec_round_assign_ref_fail_2() {
    let mut x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    let y = ComplexFloat::from_str("1.5+0.5i").unwrap();
    x.beta_prec_round_assign_ref(&y, 10, 0, Floor, Floor);
}

#[test]
#[should_panic]
fn beta_prec_round_fail_3() {
    let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    let y = ComplexFloat::from_str("1.5+0.5i").unwrap();
    x.beta_prec_round(y, 10, 10, Exact, Floor);
}

#[test]
#[should_panic]
fn beta_prec_round_val_ref_fail_3() {
    let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    let y = ComplexFloat::from_str("1.5+0.5i").unwrap();
    x.beta_prec_round_val_ref(&y, 10, 10, Exact, Floor);
}

#[test]
#[should_panic]
fn beta_prec_round_ref_val_fail_3() {
    let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    let y = ComplexFloat::from_str("1.5+0.5i").unwrap();
    x.beta_prec_round_ref_val(y, 10, 10, Exact, Floor);
}

#[test]
#[should_panic]
fn beta_prec_round_ref_ref_fail_3() {
    let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    let y = ComplexFloat::from_str("1.5+0.5i").unwrap();
    x.beta_prec_round_ref_ref(&y, 10, 10, Exact, Floor);
}

#[test]
#[should_panic]
fn beta_prec_round_assign_fail_3() {
    let mut x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    let y = ComplexFloat::from_str("1.5+0.5i").unwrap();
    x.beta_prec_round_assign(y, 10, 10, Exact, Floor);
}

#[test]
#[should_panic]
fn beta_prec_round_assign_ref_fail_3() {
    let mut x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    let y = ComplexFloat::from_str("1.5+0.5i").unwrap();
    x.beta_prec_round_assign_ref(&y, 10, 10, Exact, Floor);
}

#[test]
#[should_panic]
fn beta_prec_round_fail_4() {
    let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    let y = ComplexFloat::from_str("1.5+0.5i").unwrap();
    x.beta_prec_round(y, 10, 10, Floor, Exact);
}

#[test]
#[should_panic]
fn beta_prec_round_val_ref_fail_4() {
    let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    let y = ComplexFloat::from_str("1.5+0.5i").unwrap();
    x.beta_prec_round_val_ref(&y, 10, 10, Floor, Exact);
}

#[test]
#[should_panic]
fn beta_prec_round_ref_val_fail_4() {
    let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    let y = ComplexFloat::from_str("1.5+0.5i").unwrap();
    x.beta_prec_round_ref_val(y, 10, 10, Floor, Exact);
}

#[test]
#[should_panic]
fn beta_prec_round_ref_ref_fail_4() {
    let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    let y = ComplexFloat::from_str("1.5+0.5i").unwrap();
    x.beta_prec_round_ref_ref(&y, 10, 10, Floor, Exact);
}

#[test]
#[should_panic]
fn beta_prec_round_assign_fail_4() {
    let mut x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    let y = ComplexFloat::from_str("1.5+0.5i").unwrap();
    x.beta_prec_round_assign(y, 10, 10, Floor, Exact);
}

#[test]
#[should_panic]
fn beta_prec_round_assign_ref_fail_4() {
    let mut x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    let y = ComplexFloat::from_str("1.5+0.5i").unwrap();
    x.beta_prec_round_assign_ref(&y, 10, 10, Floor, Exact);
}

#[test]
#[should_panic]
fn beta_prec_fail_1() {
    let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    let y = ComplexFloat::from_str("1.5+0.5i").unwrap();
    x.beta_prec(y, 0, 10);
}

#[test]
#[should_panic]
fn beta_prec_val_ref_fail_1() {
    let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    let y = ComplexFloat::from_str("1.5+0.5i").unwrap();
    x.beta_prec_val_ref(&y, 0, 10);
}

#[test]
#[should_panic]
fn beta_prec_ref_val_fail_1() {
    let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    let y = ComplexFloat::from_str("1.5+0.5i").unwrap();
    x.beta_prec_ref_val(y, 0, 10);
}

#[test]
#[should_panic]
fn beta_prec_ref_ref_fail_1() {
    let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    let y = ComplexFloat::from_str("1.5+0.5i").unwrap();
    x.beta_prec_ref_ref(&y, 0, 10);
}

#[test]
#[should_panic]
fn beta_prec_assign_fail_1() {
    let mut x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    let y = ComplexFloat::from_str("1.5+0.5i").unwrap();
    x.beta_prec_assign(y, 0, 10);
}

#[test]
#[should_panic]
fn beta_prec_assign_ref_fail_1() {
    let mut x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    let y = ComplexFloat::from_str("1.5+0.5i").unwrap();
    x.beta_prec_assign_ref(&y, 0, 10);
}

#[test]
#[should_panic]
fn beta_prec_fail_2() {
    let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    let y = ComplexFloat::from_str("1.5+0.5i").unwrap();
    x.beta_prec(y, 10, 0);
}

#[test]
#[should_panic]
fn beta_prec_val_ref_fail_2() {
    let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    let y = ComplexFloat::from_str("1.5+0.5i").unwrap();
    x.beta_prec_val_ref(&y, 10, 0);
}

#[test]
#[should_panic]
fn beta_prec_ref_val_fail_2() {
    let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    let y = ComplexFloat::from_str("1.5+0.5i").unwrap();
    x.beta_prec_ref_val(y, 10, 0);
}

#[test]
#[should_panic]
fn beta_prec_ref_ref_fail_2() {
    let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    let y = ComplexFloat::from_str("1.5+0.5i").unwrap();
    x.beta_prec_ref_ref(&y, 10, 0);
}

#[test]
#[should_panic]
fn beta_prec_assign_fail_2() {
    let mut x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    let y = ComplexFloat::from_str("1.5+0.5i").unwrap();
    x.beta_prec_assign(y, 10, 0);
}

#[test]
#[should_panic]
fn beta_prec_assign_ref_fail_2() {
    let mut x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    let y = ComplexFloat::from_str("1.5+0.5i").unwrap();
    x.beta_prec_assign_ref(&y, 10, 0);
}

#[test]
#[should_panic]
fn beta_round_fail_1() {
    let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    let y = ComplexFloat::from_str("1.5+0.5i").unwrap();
    x.beta_round(y, Exact, Floor);
}

#[test]
#[should_panic]
fn beta_round_val_ref_fail_1() {
    let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    let y = ComplexFloat::from_str("1.5+0.5i").unwrap();
    x.beta_round_val_ref(&y, Exact, Floor);
}

#[test]
#[should_panic]
fn beta_round_ref_val_fail_1() {
    let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    let y = ComplexFloat::from_str("1.5+0.5i").unwrap();
    x.beta_round_ref_val(y, Exact, Floor);
}

#[test]
#[should_panic]
fn beta_round_ref_ref_fail_1() {
    let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    let y = ComplexFloat::from_str("1.5+0.5i").unwrap();
    x.beta_round_ref_ref(&y, Exact, Floor);
}

#[test]
#[should_panic]
fn beta_round_assign_fail_1() {
    let mut x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    let y = ComplexFloat::from_str("1.5+0.5i").unwrap();
    x.beta_round_assign(y, Exact, Floor);
}

#[test]
#[should_panic]
fn beta_round_assign_ref_fail_1() {
    let mut x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    let y = ComplexFloat::from_str("1.5+0.5i").unwrap();
    x.beta_round_assign_ref(&y, Exact, Floor);
}

#[test]
#[should_panic]
fn beta_round_fail_2() {
    let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    let y = ComplexFloat::from_str("1.5+0.5i").unwrap();
    x.beta_round(y, Floor, Exact);
}

#[test]
#[should_panic]
fn beta_round_val_ref_fail_2() {
    let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    let y = ComplexFloat::from_str("1.5+0.5i").unwrap();
    x.beta_round_val_ref(&y, Floor, Exact);
}

#[test]
#[should_panic]
fn beta_round_ref_val_fail_2() {
    let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    let y = ComplexFloat::from_str("1.5+0.5i").unwrap();
    x.beta_round_ref_val(y, Floor, Exact);
}

#[test]
#[should_panic]
fn beta_round_ref_ref_fail_2() {
    let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    let y = ComplexFloat::from_str("1.5+0.5i").unwrap();
    x.beta_round_ref_ref(&y, Floor, Exact);
}

#[test]
#[should_panic]
fn beta_round_assign_fail_2() {
    let mut x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    let y = ComplexFloat::from_str("1.5+0.5i").unwrap();
    x.beta_round_assign(y, Floor, Exact);
}

#[test]
#[should_panic]
fn beta_round_assign_ref_fail_2() {
    let mut x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    let y = ComplexFloat::from_str("1.5+0.5i").unwrap();
    x.beta_round_assign_ref(&y, Floor, Exact);
}

// The beta function of `ComplexBigExponentFloat`s takes much time and memory if they are so large
// that its logarithm is large, too.
fn has_small_exponents(x: &ComplexFloat) -> bool {
    [&x.real, &x.imaginary]
        .into_iter()
        .all(|x| x.get_exponent().is_none_or(|e| e <= 1000))
}

#[allow(clippy::needless_pass_by_value)]
fn beta_prec_round_helper(
    (x, y, prec_re, prec_im, rm_re, rm_im): (
        ComplexFloat,
        ComplexFloat,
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
            ComparableComplexFloatRef(&z_alt),
            ComparableComplexFloatRef(&z)
        );
        assert_eq!(o_re_alt, o_re);
        assert_eq!(o_im_alt, o_im);
    }
    // - B(y, x) = B(x, y)
    let (z_alt, o_re_alt, o_im_alt) = y.beta_prec_round_ref_ref(&x, prec_re, prec_im, rm_re, rm_im);
    assert_eq!(
        ComparableComplexFloatRef(&z_alt),
        ComparableComplexFloatRef(&z)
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
    // - agrees with `ComplexBigExponentFloat`, which never overflows or underflows
    if has_small_exponents(&x) && has_small_exponents(&y) {
        let (z_alt, o_re_alt, o_im_alt) = ComplexBigExponentFloat::from(&x).beta_prec_round(
            ComplexBigExponentFloat::from(&y),
            prec_re,
            prec_im,
            rm_re,
            rm_im,
        );
        for (w, w_alt, o, o_alt) in
            [(&z.real, z_alt.real, o_re, o_re_alt), (&z.imaginary, z_alt.imaginary, o_im, o_im_alt)]
        {
            if w.is_nan() {
                assert!(w_alt.is_nan());
            } else if w_alt
                .get_exponent()
                .is_none_or(|e| *e >= Float::MIN_EXPONENT && *e <= Float::MAX_EXPONENT)
            {
                assert_eq!(w_alt, BigExponentFloat::from(w));
                assert_eq!(o_alt, o);
            } else {
                // The part overflows or underflows.
                assert!(
                    o != Equal
                        && (w.is_infinite()
                            || *w == 0u32
                            || w.get_exponent().unwrap().unsigned_abs()
                                == Float::MAX_EXPONENT.unsigned_abs())
                );
            }
        }
    }
}

#[test]
fn beta_prec_round_properties() {
    complex_float_beta_part_precs_and_rms_gen().test_properties(beta_prec_round_helper);
}

#[test]
fn beta_prec_properties() {
    complex_float_pair_part_precs_gen().test_properties(|(x, y, prec_re, prec_im)| {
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
                ComparableComplexFloatRef(&z_alt),
                ComparableComplexFloatRef(&z)
            );
            assert_eq!(o_re_alt, o_re);
            assert_eq!(o_im_alt, o_im);
        }
    });
}

#[test]
fn beta_round_properties() {
    complex_float_beta_rms_gen().test_properties(|(x, y, rm_re, rm_im)| {
        let prec = max(
            max(
                x.real.get_prec().unwrap_or(1),
                x.imaginary.get_prec().unwrap_or(1),
            ),
            max(
                y.real.get_prec().unwrap_or(1),
                y.imaginary.get_prec().unwrap_or(1),
            ),
        );
        let (z, o_re, o_im) = x.beta_prec_round_ref_ref(&y, prec, prec, rm_re, rm_im);
        let mut z_1 = x.clone();
        let (o_re_1, o_im_1) = z_1.beta_round_assign(y.clone(), rm_re, rm_im);
        let mut z_2 = x.clone();
        let (o_re_2, o_im_2) = z_2.beta_round_assign_ref(&y, rm_re, rm_im);
        for (z_alt, o_re_alt, o_im_alt) in [
            x.clone().beta_round(y.clone(), rm_re, rm_im),
            x.clone().beta_round_val_ref(&y, rm_re, rm_im),
            x.beta_round_ref_val(y.clone(), rm_re, rm_im),
            x.beta_round_ref_ref(&y, rm_re, rm_im),
            (z_1, o_re_1, o_im_1),
            (z_2, o_re_2, o_im_2),
        ] {
            assert_eq!(
                ComparableComplexFloatRef(&z_alt),
                ComparableComplexFloatRef(&z)
            );
            assert_eq!(o_re_alt, o_re);
            assert_eq!(o_im_alt, o_im);
        }
    });
}

#[test]
fn test_beta() {
    let test = |s, t, out| {
        let x = ComplexFloat::from_str(s).unwrap();
        let y = ComplexFloat::from_str(t).unwrap();
        let mut z_1 = x.clone();
        z_1.beta_assign(y.clone());
        let mut z_2 = x.clone();
        z_2.beta_assign(&y);
        for z in [
            x.clone().beta(y.clone()),
            x.clone().beta(&y),
            (&x).beta(y.clone()),
            (&x).beta(&y),
            z_1,
            z_2,
        ] {
            assert!(z.is_valid());
            assert_eq!(ComparableComplexFloatRef(&z).to_string(), out);
        }
    };
    test(
        "0.33333333-2.7182818i",
        "1.5+0.5i",
        "0.0006792090062#27+0.09905127902#27i",
    );
    test(
        "-3.1415927+0.1i",
        "2.5-1.25i",
        "-2.270527065#27+0.8650600836#27i",
    );
    test("100.0+3.0i", "-20.5+7.0i", "4.95e12#6+6.73e12#6i");
    test("0.001+0.002i", "4.0-0.5i", "208.0#4-416.0#4i");
    test("0.5", "1.0", "2.0#1");
    test("0.0", "1.5", "NaN+NaN*i");
    test("1.5+0.5i", "1.5-0.5i", "0.38#2");
}

#[test]
fn beta_properties() {
    complex_float_pair_gen().test_properties(|(x, y)| {
        let z = x.beta_round_ref_ref(&y, Nearest, Nearest).0;
        let mut z_1 = x.clone();
        z_1.beta_assign(y.clone());
        let mut z_2 = x.clone();
        z_2.beta_assign(&y);
        for z_alt in [
            x.clone().beta(y.clone()),
            x.clone().beta(&y),
            (&x).beta(y.clone()),
            (&x).beta(&y),
            z_1,
            z_2,
        ] {
            assert_eq!(
                ComparableComplexFloatRef(&z_alt),
                ComparableComplexFloatRef(&z)
            );
        }
    });
}
