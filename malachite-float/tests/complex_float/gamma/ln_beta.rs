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
use malachite_base::num::gamma::traits::{LnBeta, LnBetaAssign};
use malachite_base::oracle_row;
use malachite_base::rounding_modes::RoundingMode::{self, *};
use malachite_float::test_util::generators::{
    complex_float_ln_beta_part_precs_and_rms_gen, complex_float_ln_beta_rms_gen,
    complex_float_pair_gen, complex_float_pair_part_precs_gen,
};
use malachite_float::{
    BigExponentFloat, ComparableComplexFloatRef, ComplexBigExponentFloat, ComplexFloat, Float,
};
use std::cmp::Ordering::{self, *};
use std::cmp::max;

#[test]
fn test_ln_beta_prec_round() {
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
        let (z, o_re, o_im) = x.ln_beta_prec_round_ref_ref(&y, prec_re, prec_im, rm_re, rm_im);
        oracle_row!(
            "azurite",
            "az_complex_float",
            "({:#x}).ln_beta_prec_round_ref_ref({:#x}, {prec_re}, {prec_im}, {rm_re}, {rm_im}) = ({:#x}, {o_re:?}, {o_im:?})",
            ComparableComplexFloatRef(&x),
            ComparableComplexFloatRef(&y),
            ComparableComplexFloatRef(&z)
        );
        assert!(z.is_valid());
        assert_eq!((o_re, o_im), (o_re_out, o_im_out));
        let mut z_1 = x.clone();
        let (o_re_1, o_im_1) =
            z_1.ln_beta_prec_round_assign(y.clone(), prec_re, prec_im, rm_re, rm_im);
        let mut z_2 = x.clone();
        let (o_re_2, o_im_2) =
            z_2.ln_beta_prec_round_assign_ref(&y, prec_re, prec_im, rm_re, rm_im);
        for (z, o_re, o_im) in [
            x.clone()
                .ln_beta_prec_round(y.clone(), prec_re, prec_im, rm_re, rm_im),
            x.clone()
                .ln_beta_prec_round_val_ref(&y, prec_re, prec_im, rm_re, rm_im),
            x.ln_beta_prec_round_ref_val(y.clone(), prec_re, prec_im, rm_re, rm_im),
            x.ln_beta_prec_round_ref_ref(&y, prec_re, prec_im, rm_re, rm_im),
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
        "-4.0#1+2.0#1i",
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
        "-2.0#1+1.0#1i",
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
        "-2.0#1+2.0#1i",
        Greater,
        Greater,
    );
    test(
        "0.33333333-2.7182818i",
        "1.5+0.5i",
        1,
        1,
        Up,
        Down,
        "-4.0#1+1.0#1i",
        Less,
        Less,
    );
    test(
        "0.33333333-2.7182818i",
        "1.5+0.5i",
        1,
        1,
        Nearest,
        Nearest,
        "-2.0#1+2.0#1i",
        Greater,
        Greater,
    );
    test(
        "0.33333333-2.7182818i",
        "1.5+0.5i",
        10,
        5,
        Floor,
        Ceiling,
        "-2.3125#10+1.62#5i",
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
        "-2.3086#10+1.56#5i",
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
        "-2.3086#10+1.62#5i",
        Greater,
        Greater,
    );
    test(
        "0.33333333-2.7182818i",
        "1.5+0.5i",
        10,
        5,
        Up,
        Down,
        "-2.3125#10+1.56#5i",
        Less,
        Less,
    );
    test(
        "0.33333333-2.7182818i",
        "1.5+0.5i",
        10,
        5,
        Nearest,
        Nearest,
        "-2.3125#10+1.56#5i",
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
        "-2.3120940880844487#53+1.5639392890144240754910148#80i",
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
        "-2.3120940880844483#53+1.5639392890144240754910131#80i",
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
        "-2.3120940880844483#53+1.5639392890144240754910148#80i",
        Greater,
        Greater,
    );
    test(
        "0.33333333-2.7182818i",
        "1.5+0.5i",
        53,
        80,
        Up,
        Down,
        "-2.3120940880844487#53+1.5639392890144240754910131#80i",
        Less,
        Less,
    );
    test(
        "0.33333333-2.7182818i",
        "1.5+0.5i",
        53,
        80,
        Nearest,
        Nearest,
        "-2.3120940880844483#53+1.5639392890144240754910148#80i",
        Greater,
        Greater,
    );
    test(
        "-3.1415927+0.1i",
        "2.5-1.25i",
        1,
        1,
        Floor,
        Ceiling,
        "0.50#1-16.0#1i",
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
        "1.0#1-32.0#1i",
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
        "0.50#1-32.0#1i",
        Less,
        Less,
    );
    test(
        "-3.1415927+0.1i",
        "2.5-1.25i",
        1,
        1,
        Up,
        Down,
        "1.0#1-16.0#1i",
        Greater,
        Greater,
    );
    test(
        "-3.1415927+0.1i",
        "2.5-1.25i",
        1,
        1,
        Nearest,
        Nearest,
        "1.0#1-16.0#1i",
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
        "0.88770#10-16.0#5i",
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
        "0.88867#10-17.0#5i",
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
        "0.88770#10-17.0#5i",
        Less,
        Less,
    );
    test(
        "-3.1415927+0.1i",
        "2.5-1.25i",
        10,
        5,
        Up,
        Down,
        "0.88867#10-16.0#5i",
        Greater,
        Greater,
    );
    test(
        "-3.1415927+0.1i",
        "2.5-1.25i",
        10,
        5,
        Nearest,
        Nearest,
        "0.88770#10-16.0#5i",
        Less,
        Greater,
    );
    test(
        "-3.1415927+0.1i",
        "2.5-1.25i",
        53,
        80,
        Floor,
        Ceiling,
        "0.88778303702300809#53-16.071979682564697974753800#80i",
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
        "0.88778303702300820#53-16.071979682564697974753827#80i",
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
        "0.88778303702300809#53-16.071979682564697974753827#80i",
        Less,
        Less,
    );
    test(
        "-3.1415927+0.1i",
        "2.5-1.25i",
        53,
        80,
        Up,
        Down,
        "0.88778303702300820#53-16.071979682564697974753800#80i",
        Greater,
        Greater,
    );
    test(
        "-3.1415927+0.1i",
        "2.5-1.25i",
        53,
        80,
        Nearest,
        Nearest,
        "0.88778303702300820#53-16.071979682564697974753800#80i",
        Greater,
        Greater,
    );
    test(
        "100.0+3.0i",
        "-20.5+7.0i",
        1,
        1,
        Floor,
        Ceiling,
        "16.0#1-64.0#1i",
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
        "32.0#1-1.3e2#1i",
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
        "16.0#1-1.3e2#1i",
        Less,
        Less,
    );
    test(
        "100.0+3.0i",
        "-20.5+7.0i",
        1,
        1,
        Up,
        Down,
        "32.0#1-64.0#1i",
        Greater,
        Greater,
    );
    test(
        "100.0+3.0i",
        "-20.5+7.0i",
        1,
        1,
        Nearest,
        Nearest,
        "32.0#1-64.0#1i",
        Greater,
        Greater,
    );
    test(
        "100.0+3.0i",
        "-20.5+7.0i",
        10,
        5,
        Floor,
        Ceiling,
        "29.750#10-72.0#5i",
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
        "29.781#10-76.0#5i",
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
        "29.750#10-76.0#5i",
        Less,
        Less,
    );
    test(
        "100.0+3.0i",
        "-20.5+7.0i",
        10,
        5,
        Up,
        Down,
        "29.781#10-72.0#5i",
        Greater,
        Greater,
    );
    test(
        "100.0+3.0i",
        "-20.5+7.0i",
        10,
        5,
        Nearest,
        Nearest,
        "29.750#10-76.0#5i",
        Less,
        Less,
    );
    test(
        "100.0+3.0i",
        "-20.5+7.0i",
        53,
        80,
        Floor,
        Ceiling,
        "29.755991449483808#53-74.455852159206777531437751#80i",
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
        "29.755991449483812#53-74.455852159206777531437857#80i",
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
        "29.755991449483808#53-74.455852159206777531437857#80i",
        Less,
        Less,
    );
    test(
        "100.0+3.0i",
        "-20.5+7.0i",
        53,
        80,
        Up,
        Down,
        "29.755991449483812#53-74.455852159206777531437751#80i",
        Greater,
        Greater,
    );
    test(
        "100.0+3.0i",
        "-20.5+7.0i",
        53,
        80,
        Nearest,
        Nearest,
        "29.755991449483808#53-74.455852159206777531437857#80i",
        Less,
        Less,
    );
    test(
        "0.001+0.002i",
        "4.0-0.5i",
        1,
        1,
        Floor,
        Ceiling,
        "4.0#1-1.0#1i",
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
        "8.0#1-2.0#1i",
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
        "4.0#1-2.0#1i",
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
        "8.0#1-1.0#1i",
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
        "8.0#1-1.0#1i",
        Greater,
        Greater,
    );
    test(
        "0.001+0.002i",
        "4.0-0.5i",
        10,
        5,
        Floor,
        Ceiling,
        "6.1172#10-1.06#5i",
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
        "6.1250#10-1.12#5i",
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
        "6.1172#10-1.12#5i",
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
        "6.1250#10-1.06#5i",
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
        "6.1250#10-1.12#5i",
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
        "6.1246755662543526#53-1.1106084530577680731738456#80i",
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
        "6.1246755662543535#53-1.1106084530577680731738472#80i",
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
        "6.1246755662543526#53-1.1106084530577680731738472#80i",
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
        "6.1246755662543535#53-1.1106084530577680731738456#80i",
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
        "6.1246755662543526#53-1.1106084530577680731738456#80i",
        Less,
        Greater,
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
        "-1.6270#10",
        Greater,
        Equal,
    );
    test(
        "1.5+0.0i",
        "2.5-0.0i",
        10,
        5,
        Nearest,
        Floor,
        "-1.6270#10",
        Greater,
        Equal,
    );
    test(
        "1.5-0.0i",
        "2.5-0.0i",
        10,
        5,
        Nearest,
        Floor,
        "-1.6270#10-0.0i",
        Greater,
        Equal,
    );
    test(
        "-0.5",
        "2.0-0.0i",
        10,
        5,
        Nearest,
        Floor,
        "1.3867#10-3.25#5i",
        Greater,
        Less,
    );
    test(
        "0.5",
        "-1.5",
        10,
        5,
        Nearest,
        Floor,
        "-Infinity+NaN*i",
        Equal,
        Equal,
    );
    test(
        "0.5-0.0i",
        "-1.5-0.0i",
        10,
        5,
        Nearest,
        Floor,
        "-Infinity+NaN*i",
        Equal,
        Equal,
    );
    test("3.0", "2.0", 10, 5, Floor, Exact, "-2.4883#10", Less, Equal);
    // - a + b is a nonpositive integer
    test(
        "1.5+0.5i",
        "-1.5-0.5i",
        10,
        5,
        Exact,
        Exact,
        "-Infinity+NaN*i",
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
        "-Infinity+NaN*i",
        Equal,
        Equal,
    );
    // - b is a positive integer
    test(
        "2.0+1.0i",
        "3.0",
        10,
        5,
        Nearest,
        Floor,
        "-2.6797#10-1.06#5i",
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
        "5.5469#10-14.5#5i",
        Less,
        Less,
    );
    test(
        "0.5+0.5i",
        "70.0",
        20,
        20,
        Nearest,
        Floor,
        "-2.0082893#20-2.8749886#20i",
        Less,
        Less,
    );
    // - b is an integer, and a part is 0 because of a symmetry
    // - b = conj(a)
    test(
        "1.5+0.5i",
        "1.5-0.5i",
        20,
        20,
        Nearest,
        Exact,
        "-1.1615200#20",
        Less,
        Equal,
    );
    // - a + b = 1
    test(
        "0.25+1.0i",
        "0.75-1.0i",
        20,
        20,
        Nearest,
        Floor,
        "-1.3037167#20-0.78353119#20i",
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
        "-1.2978287#20+1.6951504#20i",
        Greater,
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
        "1.0862389#20-1.3258190#20i",
        Less,
        Less,
    );
    // - the real part is 0
    test(
        "1.0", "1.0*i", 1, 1, Floor, Ceiling, "-1.0#1i", Equal, Greater,
    );
    test(
        "1.0", "1.0*i", 1, 1, Nearest, Down, "-1.0#1i", Equal, Greater,
    );
    test(
        "1.0",
        "1.0*i",
        20,
        53,
        Floor,
        Ceiling,
        "-1.5707963267948966#53i",
        Equal,
        Greater,
    );
    test(
        "1.0",
        "1.0*i",
        20,
        53,
        Nearest,
        Down,
        "-1.5707963267948966#53i",
        Equal,
        Greater,
    );
    test(
        "1.0", "0.0-1.0i", 1, 1, Floor, Ceiling, "2.0#1i", Equal, Greater,
    );
    test(
        "1.0", "0.0-1.0i", 1, 1, Nearest, Down, "1.0#1i", Equal, Less,
    );
    test(
        "1.0",
        "0.0-1.0i",
        20,
        53,
        Floor,
        Ceiling,
        "1.5707963267948968#53i",
        Equal,
        Greater,
    );
    test(
        "1.0",
        "0.0-1.0i",
        20,
        53,
        Nearest,
        Down,
        "1.5707963267948966#53i",
        Equal,
        Less,
    );
    test(
        "1.0*i", "1.0", 1, 1, Floor, Ceiling, "-1.0#1i", Equal, Greater,
    );
    test(
        "1.0*i", "1.0", 1, 1, Nearest, Down, "-1.0#1i", Equal, Greater,
    );
    test(
        "1.0*i",
        "1.0",
        20,
        53,
        Floor,
        Ceiling,
        "-1.5707963267948966#53i",
        Equal,
        Greater,
    );
    test(
        "1.0*i",
        "1.0",
        20,
        53,
        Nearest,
        Down,
        "-1.5707963267948966#53i",
        Equal,
        Greater,
    );
    // - the real part is close to 0
    test(
        "1.0",
        "1.0+1.0e-30i",
        1,
        1,
        Floor,
        Ceiling,
        "-6.2e-61#1-7.9e-31#1i",
        Less,
        Greater,
    );
    test(
        "1.0",
        "1.0+1.0e-30i",
        1,
        1,
        Nearest,
        Down,
        "-6.2e-61#1-7.9e-31#1i",
        Less,
        Greater,
    );
    test(
        "1.0",
        "1.0+1.0e-30i",
        20,
        53,
        Floor,
        Ceiling,
        "-4.9840336e-61#20-9.9840208317034289e-31#53i",
        Less,
        Greater,
    );
    test(
        "1.0",
        "1.0+1.0e-30i",
        20,
        53,
        Nearest,
        Down,
        "-4.9840336e-61#20-9.9840208317034289e-31#53i",
        Less,
        Greater,
    );
    test(
        "1.0+1.0e-30i",
        "1.0*i",
        1,
        1,
        Floor,
        Ceiling,
        "7.9e-31#1-1.0#1i",
        Less,
        Greater,
    );
    test(
        "1.0+1.0e-30i",
        "1.0*i",
        1,
        1,
        Nearest,
        Down,
        "7.9e-31#1-1.0#1i",
        Less,
        Greater,
    );
    test(
        "1.0+1.0e-30i",
        "1.0*i",
        20,
        53,
        Floor,
        Ceiling,
        "1.0749533e-30#20-1.5707963267948966#53i",
        Less,
        Greater,
    );
    test(
        "1.0+1.0e-30i",
        "1.0*i",
        20,
        53,
        Nearest,
        Down,
        "1.0749533e-30#20-1.5707963267948966#53i",
        Less,
        Greater,
    );
    test(
        "1.0-1.0e-20i",
        "1.0+3.0e-20i",
        1,
        1,
        Floor,
        Ceiling,
        "-7.3e-40#1-1.4e-20#1i",
        Less,
        Greater,
    );
    test(
        "1.0-1.0e-20i",
        "1.0+3.0e-20i",
        1,
        1,
        Nearest,
        Down,
        "-7.3e-40#1-1.4e-20#1i",
        Less,
        Greater,
    );
    test(
        "1.0-1.0e-20i",
        "1.0+3.0e-20i",
        20,
        53,
        Floor,
        Ceiling,
        "-6.9463136e-40#20-2.0117032497289630e-20#53i",
        Less,
        Greater,
    );
    test(
        "1.0-1.0e-20i",
        "1.0+3.0e-20i",
        20,
        53,
        Nearest,
        Down,
        "-6.9463136e-40#20-2.0117032497289630e-20#53i",
        Less,
        Greater,
    );
    // - the imaginary part is close to 0
    test(
        "1.0",
        "2.0+1.0e-30i",
        1,
        1,
        Floor,
        Ceiling,
        "-1.0#1-3.9e-31#1i",
        Less,
        Greater,
    );
    test(
        "1.0",
        "2.0+1.0e-30i",
        1,
        1,
        Nearest,
        Down,
        "-0.50#1-3.9e-31#1i",
        Greater,
        Greater,
    );
    test(
        "1.0",
        "2.0+1.0e-30i",
        20,
        53,
        Floor,
        Ceiling,
        "-0.69314766#20-4.9920104158517145e-31#53i",
        Less,
        Greater,
    );
    test(
        "1.0",
        "2.0+1.0e-30i",
        20,
        53,
        Nearest,
        Down,
        "-0.69314671#20-4.9920104158517145e-31#53i",
        Greater,
        Greater,
    );
    test(
        "0.5+1.0e-30i",
        "1.5-1.0e-30i",
        1,
        1,
        Floor,
        Ceiling,
        "0.25#1-1.6e-30#1i",
        Less,
        Greater,
    );
    test(
        "0.5+1.0e-30i",
        "1.5-1.0e-30i",
        1,
        1,
        Nearest,
        Down,
        "0.50#1-1.6e-30#1i",
        Greater,
        Greater,
    );
    test(
        "0.5+1.0e-30i",
        "1.5-1.0e-30i",
        20,
        53,
        Floor,
        Ceiling,
        "0.45158243#20-1.9968041663406858e-30#53i",
        Less,
        Greater,
    );
    test(
        "0.5+1.0e-30i",
        "1.5-1.0e-30i",
        20,
        53,
        Nearest,
        Down,
        "0.45158291#20-1.9968041663406858e-30#53i",
        Greater,
        Greater,
    );
    test(
        "1.0e-30",
        "2.0+3.0i",
        1,
        1,
        Floor,
        Ceiling,
        "64.0#1-7.9e-31#1i",
        Less,
        Greater,
    );
    test(
        "1.0e-30",
        "2.0+3.0i",
        1,
        1,
        Nearest,
        Down,
        "64.0#1-7.9e-31#1i",
        Less,
        Greater,
    );
    test(
        "1.0e-30",
        "2.0+3.0i",
        20,
        53,
        Floor,
        Ceiling,
        "69.079102#20-1.1023653731888415e-30#53i",
        Less,
        Greater,
    );
    test(
        "1.0e-30",
        "2.0+3.0i",
        20,
        53,
        Nearest,
        Down,
        "69.079102#20-1.1023653731888415e-30#53i",
        Less,
        Greater,
    );
    test(
        "1.0e-30+1.0i",
        "2.0e-30-1.0i",
        1,
        1,
        Floor,
        Ceiling,
        "-1.3e2#1-1.6e-30#1i",
        Less,
        Greater,
    );
    test(
        "1.0e-30+1.0i",
        "2.0e-30-1.0i",
        1,
        1,
        Nearest,
        Down,
        "-64.0#1-1.6e-30#1i",
        Greater,
        Greater,
    );
    test(
        "1.0e-30+1.0i",
        "2.0e-30-1.0i",
        20,
        53,
        Floor,
        Ceiling,
        "-69.282471#20-2.0733556950584192e-30#53i",
        Less,
        Greater,
    );
    test(
        "1.0e-30+1.0i",
        "2.0e-30-1.0i",
        20,
        53,
        Nearest,
        Down,
        "-69.282349#20-2.0733556950584192e-30#53i",
        Greater,
        Greater,
    );
    // - the multiples of pi do not cancel
    test(
        "-2.5+1.0e-9i",
        "0.25-3.0i",
        1,
        1,
        Floor,
        Ceiling,
        "2.0#1-8.0#1i",
        Less,
        Greater,
    );
    test(
        "-2.5+1.0e-9i",
        "0.25-3.0i",
        1,
        1,
        Nearest,
        Down,
        "2.0#1-8.0#1i",
        Less,
        Greater,
    );
    test(
        "-2.5+1.0e-9i",
        "0.25-3.0i",
        20,
        53,
        Floor,
        Ceiling,
        "2.9986992#20-14.473202244951967#53i",
        Less,
        Greater,
    );
    test(
        "-2.5+1.0e-9i",
        "0.25-3.0i",
        20,
        53,
        Nearest,
        Down,
        "2.9987030#20-14.473202244951967#53i",
        Greater,
        Greater,
    );
    test(
        "-2.5",
        "0.75+2.0i",
        1,
        1,
        Floor,
        Ceiling,
        "2.0#1-4.0#1i",
        Less,
        Greater,
    );
    test(
        "-2.5",
        "0.75+2.0i",
        1,
        1,
        Nearest,
        Down,
        "2.0#1-4.0#1i",
        Less,
        Greater,
    );
    test(
        "-2.5",
        "0.75+2.0i",
        20,
        53,
        Floor,
        Ceiling,
        "2.0225754#20-4.4201899612322970#53i",
        Less,
        Greater,
    );
    test(
        "-2.5",
        "0.75+2.0i",
        20,
        53,
        Nearest,
        Down,
        "2.0225792#20-4.4201899612322970#53i",
        Greater,
        Greater,
    );
    test(
        "-7.25-0.5i",
        "-3.5+0.5i",
        1,
        1,
        Floor,
        Ceiling,
        "4.0#1+64.0#1i",
        Less,
        Greater,
    );
    test(
        "-7.25-0.5i",
        "-3.5+0.5i",
        1,
        1,
        Nearest,
        Down,
        "4.0#1+32.0#1i",
        Less,
        Less,
    );
    test(
        "-7.25-0.5i",
        "-3.5+0.5i",
        20,
        53,
        Floor,
        Ceiling,
        "4.4541779#20+46.052853533889348#53i",
        Less,
        Greater,
    );
    test(
        "-7.25-0.5i",
        "-3.5+0.5i",
        20,
        53,
        Nearest,
        Down,
        "4.4541779#20+46.052853533889341#53i",
        Less,
        Less,
    );
    // - a is large
    test(
        "1.0e30+4.0i",
        "0.5",
        1,
        1,
        Floor,
        Ceiling,
        "-64.0#1-1.6e-30#1i",
        Less,
        Greater,
    );
    test(
        "1.0e30+4.0i",
        "0.5",
        1,
        1,
        Nearest,
        Down,
        "-32.0#1-1.6e-30#1i",
        Greater,
        Greater,
    );
    test(
        "1.0e30+4.0i",
        "0.5",
        20,
        53,
        Floor,
        Ceiling,
        "-33.966553#20-1.9994890270948415e-30#53i",
        Less,
        Greater,
    );
    test(
        "1.0e30+4.0i",
        "0.5",
        20,
        53,
        Nearest,
        Down,
        "-33.966553#20-1.9994890270948415e-30#53i",
        Less,
        Greater,
    );
    test(
        "-1.0e30+4.0i",
        "0.5+3.0i",
        1,
        1,
        Floor,
        Ceiling,
        "-32.0#1-1.3e2#1i",
        Less,
        Greater,
    );
    test(
        "-1.0e30+4.0i",
        "0.5+3.0i",
        1,
        1,
        Nearest,
        Down,
        "-32.0#1-1.3e2#1i",
        Less,
        Greater,
    );
    test(
        "-1.0e30+4.0i",
        "0.5+3.0i",
        20,
        53,
        Floor,
        Ceiling,
        "-28.907593#20-208.49440198245696#53i",
        Less,
        Greater,
    );
    test(
        "-1.0e30+4.0i",
        "0.5+3.0i",
        20,
        53,
        Nearest,
        Down,
        "-28.907562#20-208.49440198245696#53i",
        Greater,
        Greater,
    );
    test(
        "1.0e30",
        "-0.5+1.0i",
        1,
        1,
        Floor,
        Ceiling,
        "32.0#1-64.0#1i",
        Less,
        Greater,
    );
    test(
        "1.0e30",
        "-0.5+1.0i",
        1,
        1,
        Nearest,
        Down,
        "32.0#1-64.0#1i",
        Less,
        Greater,
    );
    test(
        "1.0e30",
        "-0.5+1.0i",
        20,
        53,
        Floor,
        Ceiling,
        "33.774536#20-72.067259969054433#53i",
        Less,
        Greater,
    );
    test(
        "1.0e30",
        "-0.5+1.0i",
        20,
        53,
        Nearest,
        Down,
        "33.774536#20-72.067259969054433#53i",
        Less,
        Greater,
    );
    test(
        "1.0e30*i",
        "2.5",
        1,
        1,
        Floor,
        Ceiling,
        "-2.6e2#1-2.0#1i",
        Less,
        Greater,
    );
    test(
        "1.0e30*i",
        "2.5",
        1,
        1,
        Nearest,
        Down,
        "-1.3e2#1-2.0#1i",
        Greater,
        Greater,
    );
    test(
        "1.0e30*i",
        "2.5",
        20,
        53,
        Floor,
        Ceiling,
        "-172.40991#20-3.9269908169872414#53i",
        Less,
        Greater,
    );
    test(
        "1.0e30*i",
        "2.5",
        20,
        53,
        Nearest,
        Down,
        "-172.40991#20-3.9269908169872414#53i",
        Less,
        Greater,
    );
    // - a + b is much smaller than a and b
    test(
        "1.0e30+3.0e29i",
        "-1.0e30+4.0i",
        1,
        1,
        Floor,
        Ceiling,
        "3.2e29#1-1.3e30#1i",
        Less,
        Greater,
    );
    test(
        "1.0e30+3.0e29i",
        "-1.0e30+4.0i",
        1,
        1,
        Nearest,
        Down,
        "3.2e29#1-1.3e30#1i",
        Less,
        Greater,
    );
    test(
        "1.0e30+3.0e29i",
        "-1.0e30+4.0i",
        20,
        53,
        Floor,
        Ceiling,
        "4.2636577e29#20-2.4772680040173636e30#53i",
        Less,
        Greater,
    );
    test(
        "1.0e30+3.0e29i",
        "-1.0e30+4.0i",
        20,
        53,
        Nearest,
        Down,
        "4.2636638e29#20-2.4772680040173636e30#53i",
        Greater,
        Greater,
    );
    test(
        "-1.0e30",
        "1.0e30+2.0i",
        1,
        1,
        Floor,
        Ceiling,
        "NaN+NaN*i",
        Equal,
        Equal,
    );
    test(
        "-1.0e30",
        "1.0e30+2.0i",
        1,
        1,
        Nearest,
        Down,
        "NaN+NaN*i",
        Equal,
        Equal,
    );
    test(
        "-1.0e30",
        "1.0e30+2.0i",
        20,
        53,
        Floor,
        Ceiling,
        "NaN+NaN*i",
        Equal,
        Equal,
    );
    test(
        "-1.0e30",
        "1.0e30+2.0i",
        20,
        53,
        Nearest,
        Down,
        "NaN+NaN*i",
        Equal,
        Equal,
    );
    // - a and b are large
    test(
        "1.0e30+2.0e30i",
        "3.0e29-1.0e30i",
        1,
        1,
        Floor,
        Ceiling,
        "-5.1e30#1+1.3e30#1i",
        Less,
        Greater,
    );
    test(
        "1.0e30+2.0e30i",
        "3.0e29-1.0e30i",
        1,
        1,
        Nearest,
        Down,
        "-2.5e30#1+6.3e29#1i",
        Greater,
        Less,
    );
    test(
        "1.0e30+2.0e30i",
        "3.0e29-1.0e30i",
        20,
        53,
        Floor,
        Ceiling,
        "-2.6639551e30#20+9.4372021540859057e29#53i",
        Less,
        Greater,
    );
    test(
        "1.0e30+2.0e30i",
        "3.0e29-1.0e30i",
        20,
        53,
        Nearest,
        Down,
        "-2.6639551e30#20+9.4372021540859043e29#53i",
        Less,
        Less,
    );
    test(
        "-1.0e30+2.0e25i",
        "-3.0e29-1.0e24i",
        1,
        1,
        Floor,
        Ceiling,
        "6.3e29#1+2.5e30#1i",
        Less,
        Greater,
    );
    test(
        "-1.0e30+2.0e25i",
        "-3.0e29-1.0e24i",
        1,
        1,
        Nearest,
        Down,
        "6.3e29#1+1.3e30#1i",
        Less,
        Less,
    );
    test(
        "-1.0e30+2.0e25i",
        "-3.0e29-1.0e24i",
        20,
        53,
        Floor,
        Ceiling,
        "7.0171132e29#20+1.8823222566021379e30#53i",
        Less,
        Greater,
    );
    test(
        "-1.0e30+2.0e25i",
        "-3.0e29-1.0e24i",
        20,
        53,
        Nearest,
        Down,
        "7.0171253e29#20+1.8823222566021377e30#53i",
        Greater,
        Less,
    );
    test(
        "-1.0e30+2.0e25i",
        "-3.0e29+1.0e24i",
        1,
        1,
        Floor,
        Ceiling,
        "6.3e29#1-4.8e24#1i",
        Less,
        Greater,
    );
    test(
        "-1.0e30+2.0e25i",
        "-3.0e29+1.0e24i",
        1,
        1,
        Nearest,
        Down,
        "6.3e29#1-4.8e24#1i",
        Less,
        Greater,
    );
    test(
        "-1.0e30+2.0e25i",
        "-3.0e29+1.0e24i",
        20,
        53,
        Floor,
        Ceiling,
        "7.0171737e29#20-6.6951381628750334e24#53i",
        Less,
        Greater,
    );
    test(
        "-1.0e30+2.0e25i",
        "-3.0e29+1.0e24i",
        20,
        53,
        Nearest,
        Down,
        "7.0171857e29#20-6.6951381628750334e24#53i",
        Greater,
        Greater,
    );
    test(
        "-1.0e30-2.0e25i",
        "-3.0e29-1.0e26i",
        1,
        1,
        Floor,
        Ceiling,
        "6.3e29#1+1.5e26#1i",
        Less,
        Greater,
    );
    test(
        "-1.0e30-2.0e25i",
        "-3.0e29-1.0e26i",
        1,
        1,
        Nearest,
        Down,
        "6.3e29#1+7.7e25#1i",
        Less,
        Less,
    );
    test(
        "-1.0e30-2.0e25i",
        "-3.0e29-1.0e26i",
        20,
        53,
        Floor,
        Ceiling,
        "7.0171737e29#20+1.5248684873880037e26#53i",
        Less,
        Greater,
    );
    test(
        "-1.0e30-2.0e25i",
        "-3.0e29-1.0e26i",
        20,
        53,
        Nearest,
        Down,
        "7.0171857e29#20+1.5248684873880035e26#53i",
        Greater,
        Less,
    );
    test(
        "-1.0e30-2.0e24i",
        "-3.0e29+1.0e25i",
        1,
        1,
        Floor,
        Ceiling,
        "6.3e29#1+1.0e31#1i",
        Less,
        Greater,
    );
    test(
        "-1.0e30-2.0e24i",
        "-3.0e29+1.0e25i",
        1,
        1,
        Nearest,
        Down,
        "6.3e29#1+5.1e30#1i",
        Less,
        Less,
    );
    test(
        "-1.0e30-2.0e24i",
        "-3.0e29+1.0e25i",
        20,
        53,
        Floor,
        Ceiling,
        "7.0170528e29#20+6.2847768733107037e30#53i",
        Less,
        Greater,
    );
    test(
        "-1.0e30-2.0e24i",
        "-3.0e29+1.0e25i",
        20,
        53,
        Nearest,
        Down,
        "7.0170528e29#20+6.2847768733107026e30#53i",
        Less,
        Less,
    );
    test(
        "1.0e30*i",
        "0.0-1.0e28i",
        1,
        1,
        Floor,
        Ceiling,
        "-4.0e28#1+7.9e28#1i",
        Less,
        Greater,
    );
    test(
        "1.0e30*i",
        "0.0-1.0e28i",
        1,
        1,
        Nearest,
        Down,
        "-4.0e28#1+4.0e28#1i",
        Less,
        Less,
    );
    test(
        "1.0e30*i",
        "0.0-1.0e28i",
        20,
        53,
        Floor,
        Ceiling,
        "-3.1598979e28#20+5.6271670967386596e28#53i",
        Less,
        Greater,
    );
    test(
        "1.0e30*i",
        "0.0-1.0e28i",
        20,
        53,
        Nearest,
        Down,
        "-3.1598979e28#20+5.6271670967386587e28#53i",
        Less,
        Less,
    );
    test(
        "0.0-1.0e30i",
        "1.0e28*i",
        1,
        1,
        Floor,
        Ceiling,
        "-4.0e28#1-4.0e28#1i",
        Less,
        Greater,
    );
    test(
        "0.0-1.0e30i",
        "1.0e28*i",
        1,
        1,
        Nearest,
        Down,
        "-4.0e28#1-4.0e28#1i",
        Less,
        Greater,
    );
    test(
        "0.0-1.0e30i",
        "1.0e28*i",
        20,
        53,
        Floor,
        Ceiling,
        "-3.1598979e28#20-5.6271670967386587e28#53i",
        Less,
        Greater,
    );
    test(
        "0.0-1.0e30i",
        "1.0e28*i",
        20,
        53,
        Nearest,
        Down,
        "-3.1598979e28#20-5.6271670967386587e28#53i",
        Less,
        Greater,
    );
    test(
        "1.0e30+1.0i",
        "-1.0e28",
        1,
        1,
        Floor,
        Ceiling,
        "NaN+NaN*i",
        Equal,
        Equal,
    );
    test(
        "1.0e30+1.0i",
        "-1.0e28",
        1,
        1,
        Nearest,
        Down,
        "NaN+NaN*i",
        Equal,
        Equal,
    );
    test(
        "1.0e30+1.0i",
        "-1.0e28",
        20,
        53,
        Floor,
        Ceiling,
        "NaN+NaN*i",
        Equal,
        Equal,
    );
    test(
        "1.0e30+1.0i",
        "-1.0e28",
        20,
        53,
        Nearest,
        Down,
        "NaN+NaN*i",
        Equal,
        Equal,
    );
    // - b is much smaller than a, and the numbers are close to an axis
    test(
        "1.0e90+1.0i",
        "1.0e30",
        1,
        1,
        Floor,
        Ceiling,
        "-1.6e32#1-6.2e-61#1i",
        Less,
        Greater,
    );
    test(
        "1.0e90+1.0i",
        "1.0e30",
        1,
        1,
        Nearest,
        Down,
        "-1.6e32#1-6.2e-61#1i",
        Less,
        Greater,
    );
    test(
        "1.0e90+1.0i",
        "1.0e30",
        20,
        53,
        Floor,
        Ceiling,
        "-1.3919305e32#20-9.9765800486345279e-61#53i",
        Less,
        Greater,
    );
    test(
        "1.0e90+1.0i",
        "1.0e30",
        20,
        53,
        Nearest,
        Down,
        "-1.3919305e32#20-9.9765800486345279e-61#53i",
        Less,
        Greater,
    );
    test(
        "1.0e90+1.0i",
        "1.0e30+1.0e-90i",
        1,
        1,
        Floor,
        Ceiling,
        "-1.6e32#1-6.2e-61#1i",
        Less,
        Greater,
    );
    test(
        "1.0e90+1.0i",
        "1.0e30+1.0e-90i",
        1,
        1,
        Nearest,
        Down,
        "-1.6e32#1-6.2e-61#1i",
        Less,
        Greater,
    );
    test(
        "1.0e90+1.0i",
        "1.0e30+1.0e-90i",
        20,
        53,
        Floor,
        Ceiling,
        "-1.3919305e32#20-9.9765800486345279e-61#53i",
        Less,
        Greater,
    );
    test(
        "1.0e90+1.0i",
        "1.0e30+1.0e-90i",
        20,
        53,
        Nearest,
        Down,
        "-1.3919305e32#20-9.9765800486345279e-61#53i",
        Less,
        Greater,
    );
    test(
        "1.0e60+1.0e90i",
        "1.0e40*i",
        1,
        1,
        Floor,
        Ceiling,
        "-1.7e10#1-7.0e41#1i",
        Less,
        Greater,
    );
    test(
        "1.0e60+1.0e90i",
        "1.0e40*i",
        1,
        1,
        Nearest,
        Down,
        "-8.6e9#1-7.0e41#1i",
        Greater,
        Greater,
    );
    test(
        "1.0e60+1.0e90i",
        "1.0e40*i",
        20,
        53,
        Floor,
        Ceiling,
        "-1.0055680e10#20-1.1657314594966679e42#53i",
        Less,
        Greater,
    );
    test(
        "1.0e60+1.0e90i",
        "1.0e40*i",
        20,
        53,
        Nearest,
        Down,
        "-1.0055680e10#20-1.1657314594966679e42#53i",
        Less,
        Greater,
    );
    test(
        "-1.0e60-1.0e90i",
        "1.0e-60-1.0e40i",
        1,
        1,
        Floor,
        Ceiling,
        "8.6e9#1+1.4e42#1i",
        Less,
        Greater,
    );
    test(
        "-1.0e60-1.0e90i",
        "1.0e-60-1.0e40i",
        1,
        1,
        Nearest,
        Down,
        "8.6e9#1+7.0e41#1i",
        Less,
        Less,
    );
    test(
        "-1.0e60-1.0e90i",
        "1.0e-60-1.0e40i",
        20,
        53,
        Floor,
        Ceiling,
        "1.0055664e10#20+1.1657314594966681e42#53i",
        Less,
        Greater,
    );
    test(
        "-1.0e60-1.0e90i",
        "1.0e-60-1.0e40i",
        20,
        53,
        Nearest,
        Down,
        "1.0055680e10#20+1.1657314594966679e42#53i",
        Greater,
        Less,
    );
    // - a part is small, but not very small
    test(
        "1.0",
        "1.0+7.0e-6i",
        1,
        1,
        Floor,
        Ceiling,
        "-2.9e-11#1-3.8e-6#1i",
        Less,
        Greater,
    );
    test(
        "1.0",
        "1.0+7.0e-6i",
        1,
        1,
        Nearest,
        Down,
        "-2.9e-11#1-3.8e-6#1i",
        Less,
        Greater,
    );
    test(
        "1.0",
        "1.0+7.0e-6i",
        20,
        53,
        Floor,
        Ceiling,
        "-2.4316549e-11#20-6.9737434386076513e-6#53i",
        Less,
        Greater,
    );
    test(
        "1.0",
        "1.0+7.0e-6i",
        20,
        53,
        Nearest,
        Down,
        "-2.4316549e-11#20-6.9737434386076513e-6#53i",
        Less,
        Greater,
    );
    test(
        "1.0",
        "1.0+0.0033i",
        1,
        1,
        Floor,
        Ceiling,
        "-7.6e-6#1-0.0020#1i",
        Less,
        Greater,
    );
    test(
        "1.0",
        "1.0+0.0033i",
        1,
        1,
        Nearest,
        Down,
        "-3.8e-6#1-0.0020#1i",
        Greater,
        Greater,
    );
    test(
        "1.0",
        "1.0+0.0033i",
        20,
        53,
        Floor,
        Ceiling,
        "-5.4314442e-6#20-0.0032958865031883079#53i",
        Less,
        Greater,
    );
    test(
        "1.0",
        "1.0+0.0033i",
        20,
        53,
        Nearest,
        Down,
        "-5.4314442e-6#20-0.0032958865031883079#53i",
        Less,
        Greater,
    );
    test(
        "0.5+0.43325965i",
        "1.5-0.43325965i",
        1,
        1,
        Floor,
        Ceiling,
        "-7.5e-9#1-0.50#1i",
        Less,
        Greater,
    );
    test(
        "0.5+0.43325965i",
        "1.5-0.43325965i",
        1,
        1,
        Nearest,
        Down,
        "-7.5e-9#1-0.50#1i",
        Less,
        Greater,
    );
    test(
        "0.5+0.43325965i",
        "1.5-0.43325965i",
        20,
        53,
        Floor,
        Ceiling,
        "-5.8361564e-9#20-0.71400653759899302#53i",
        Less,
        Greater,
    );
    test(
        "0.5+0.43325965i",
        "1.5-0.43325965i",
        20,
        53,
        Nearest,
        Down,
        "-5.8361564e-9#20-0.71400653759899302#53i",
        Less,
        Greater,
    );
    // - b is almost conj(a)
    test(
        "2.5+1.0i",
        "2.50000000000000000001-1.0i",
        1,
        1,
        Floor,
        Ceiling,
        "-4.0#1-3.4e-21#1i",
        Less,
        Greater,
    );
    test(
        "2.5+1.0i",
        "2.50000000000000000001-1.0i",
        1,
        1,
        Nearest,
        Down,
        "-4.0#1-3.4e-21#1i",
        Less,
        Greater,
    );
    test(
        "2.5+1.0i",
        "2.50000000000000000001-1.0i",
        20,
        53,
        Floor,
        Ceiling,
        "-3.0818367#20-4.6476515885726688e-21#53i",
        Less,
        Greater,
    );
    test(
        "2.5+1.0i",
        "2.50000000000000000001-1.0i",
        20,
        53,
        Nearest,
        Down,
        "-3.0818367#20-4.6476515885726688e-21#53i",
        Less,
        Greater,
    );
    // - the numbers are large, and have opposite directions, or almost
    test(
        "1.0e30+1.0e30i",
        "-5.0e29-4.0e29i",
        1,
        1,
        Floor,
        Ceiling,
        "-6.3e29#1+2.5e30#1i",
        Less,
        Greater,
    );
    test(
        "1.0e30+1.0e30i",
        "-5.0e29-4.0e29i",
        1,
        1,
        Nearest,
        Down,
        "-6.3e29#1+1.3e30#1i",
        Less,
        Less,
    );
    test(
        "1.0e30+1.0e30i",
        "-5.0e29-4.0e29i",
        20,
        53,
        Floor,
        Ceiling,
        "-5.5690800e29#20+2.2547488858750188e30#53i",
        Less,
        Greater,
    );
    test(
        "1.0e30+1.0e30i",
        "-5.0e29-4.0e29i",
        20,
        53,
        Nearest,
        Down,
        "-5.5690800e29#20+2.2547488858750186e30#53i",
        Less,
        Less,
    );
    test(
        "-1.0e30+1.0e25i",
        "-3.0e29-1.0e25i",
        1,
        1,
        Floor,
        Ceiling,
        "-Infinity+NaN*i",
        Equal,
        Equal,
    );
    test(
        "-1.0e30+1.0e25i",
        "-3.0e29-1.0e25i",
        1,
        1,
        Nearest,
        Down,
        "-Infinity+NaN*i",
        Equal,
        Equal,
    );
    test(
        "-1.0e30+1.0e25i",
        "-3.0e29-1.0e25i",
        20,
        53,
        Floor,
        Ceiling,
        "-Infinity+NaN*i",
        Equal,
        Equal,
    );
    test(
        "-1.0e30+1.0e25i",
        "-3.0e29-1.0e25i",
        20,
        53,
        Nearest,
        Down,
        "-Infinity+NaN*i",
        Equal,
        Equal,
    );
    test(
        "1.0e40*i",
        "1.0e60+1.0e90i",
        1,
        1,
        Floor,
        Ceiling,
        "-1.7e10#1-7.0e41#1i",
        Less,
        Greater,
    );
    test(
        "1.0e40*i",
        "1.0e60+1.0e90i",
        1,
        1,
        Nearest,
        Down,
        "-8.6e9#1-7.0e41#1i",
        Greater,
        Greater,
    );
    test(
        "1.0e40*i",
        "1.0e60+1.0e90i",
        20,
        53,
        Floor,
        Ceiling,
        "-1.0055680e10#20-1.1657314594966679e42#53i",
        Less,
        Greater,
    );
    test(
        "1.0e40*i",
        "1.0e60+1.0e90i",
        20,
        53,
        Nearest,
        Down,
        "-1.0055680e10#20-1.1657314594966679e42#53i",
        Less,
        Greater,
    );
    // - a + b is a large negative real number
    test(
        "-73786976294838206464.5+2.0i",
        "-73786976294838206464.0-2.0i",
        1,
        1,
        Floor,
        Ceiling,
        "7.4e19#1+5.9e20#1i",
        Less,
        Greater,
    );
    test(
        "-73786976294838206464.5+2.0i",
        "-73786976294838206464.0-2.0i",
        1,
        1,
        Nearest,
        Down,
        "7.4e19#1+3.0e20#1i",
        Less,
        Less,
    );
    test(
        "-73786976294838206464.5+2.0i",
        "-73786976294838206464.0-2.0i",
        20,
        53,
        Floor,
        Ceiling,
        "1.0229040e20#20+4.6361724531693591e20#53i",
        Less,
        Greater,
    );
    test(
        "-73786976294838206464.5+2.0i",
        "-73786976294838206464.0-2.0i",
        20,
        53,
        Nearest,
        Down,
        "1.0229040e20#20+4.6361724531693584e20#53i",
        Less,
        Less,
    );
    // - a = b = 1
    test("1.0", "1.0", 1, 1, Floor, Ceiling, "0.0", Equal, Equal);
    test("1.0", "1.0", 1, 1, Nearest, Down, "0.0", Equal, Equal);
    test("1.0", "1.0", 20, 53, Floor, Ceiling, "0.0", Equal, Equal);
    test("1.0", "1.0", 20, 53, Nearest, Down, "0.0", Equal, Equal);
    // - b is a large real number, and a + b is small
    test(
        "-73786976294838206464.0+2.0i",
        "73786976294838206464.5",
        1,
        1,
        Floor,
        Ceiling,
        "-32.0#1-1.5e20#1i",
        Less,
        Greater,
    );
    test(
        "-73786976294838206464.0+2.0i",
        "73786976294838206464.5",
        1,
        1,
        Nearest,
        Down,
        "-32.0#1-1.5e20#1i",
        Less,
        Greater,
    );
    test(
        "-73786976294838206464.0+2.0i",
        "73786976294838206464.5",
        20,
        53,
        Floor,
        Ceiling,
        "-25.096527#20-2.3180862265846792e20#53i",
        Less,
        Greater,
    );
    test(
        "-73786976294838206464.0+2.0i",
        "73786976294838206464.5",
        20,
        53,
        Nearest,
        Down,
        "-25.096497#20-2.3180862265846792e20#53i",
        Greater,
        Greater,
    );
    test(
        "73786976294838206464.5",
        "-73786976294838206464.0+2.0i",
        1,
        1,
        Floor,
        Ceiling,
        "-32.0#1-1.5e20#1i",
        Less,
        Greater,
    );
    test(
        "73786976294838206464.5",
        "-73786976294838206464.0+2.0i",
        1,
        1,
        Nearest,
        Down,
        "-32.0#1-1.5e20#1i",
        Less,
        Greater,
    );
    test(
        "73786976294838206464.5",
        "-73786976294838206464.0+2.0i",
        20,
        53,
        Floor,
        Ceiling,
        "-25.096527#20-2.3180862265846792e20#53i",
        Less,
        Greater,
    );
    test(
        "73786976294838206464.5",
        "-73786976294838206464.0+2.0i",
        20,
        53,
        Nearest,
        Down,
        "-25.096497#20-2.3180862265846792e20#53i",
        Greater,
        Greater,
    );
    // - a + b is negative, and the imaginary part is a multiple of pi
    test(
        "-2.5",
        "0.75",
        1,
        1,
        Floor,
        Ceiling,
        "-1.0#1-2.0#1i",
        Less,
        Greater,
    );
    test(
        "-2.5",
        "0.75",
        1,
        1,
        Nearest,
        Down,
        "-1.0#1-2.0#1i",
        Less,
        Greater,
    );
    test(
        "-2.5",
        "0.75",
        20,
        53,
        Floor,
        Ceiling,
        "-0.86905193#20-3.1415926535897931#53i",
        Less,
        Greater,
    );
    test(
        "-2.5",
        "0.75",
        20,
        53,
        Nearest,
        Down,
        "-0.86905193#20-3.1415926535897931#53i",
        Less,
        Greater,
    );
    test(
        "-1.25+1.0i",
        "-1.25-1.0i",
        1,
        1,
        Floor,
        Ceiling,
        "-4.0#1+16.0#1i",
        Less,
        Greater,
    );
    test(
        "-1.25+1.0i",
        "-1.25-1.0i",
        1,
        1,
        Nearest,
        Down,
        "-2.0#1+8.0#1i",
        Greater,
        Less,
    );
    test(
        "-1.25+1.0i",
        "-1.25-1.0i",
        20,
        53,
        Floor,
        Ceiling,
        "-2.2680664#20+9.4247779607693811#53i",
        Less,
        Greater,
    );
    test(
        "-1.25+1.0i",
        "-1.25-1.0i",
        20,
        53,
        Nearest,
        Down,
        "-2.2680664#20+9.4247779607693793#53i",
        Less,
        Less,
    );
    // - a is large and close to the negative real axis, with a high precision
    test(
        "-1.0e20+0.25i",
        "-3.0e19-0.5i",
        120,
        150,
        Floor,
        Ceiling,
        "70270919886717508095.345728050436799328#120-630229692852709687288.33788756916846677929203058#150i",
        Less,
        Greater,
    );
    test(
        "-1.0e20+0.25i",
        "-3.0e19-0.5i",
        120,
        150,
        Nearest,
        Down,
        "70270919886717508095.345728050436799328#120-630229692852709687288.33788756916846677929203058#150i",
        Less,
        Greater,
    );
    test(
        "-1.0e20+0.25i",
        "4.0e19-0.5i",
        120,
        150,
        Floor,
        Ceiling,
        "-67363149284514292659.021486167612734475#120-505270357200879318259.11213446825682448018642497#150i",
        Less,
        Greater,
    );
    test(
        "-1.0e20+0.25i",
        "4.0e19-0.5i",
        120,
        150,
        Nearest,
        Down,
        "-67363149284514292659.021486167612734475#120-505270357200879318259.11213446825682448018642497#150i",
        Less,
        Greater,
    );
}

// A part of B(a, b) is 0 only because of a rational factor, so that the imaginary part is a multiple
// of pi / 2. If it is 0, Azurite returns NaN, so the rows are not recorded.
#[test]
fn test_ln_beta_zero_part() {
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
            z_1.ln_beta_prec_round_assign(y.clone(), prec_re, prec_im, rm_re, rm_im);
        let mut z_2 = x.clone();
        let (o_re_2, o_im_2) =
            z_2.ln_beta_prec_round_assign_ref(&y, prec_re, prec_im, rm_re, rm_im);
        for (z, o_re, o_im) in [
            x.clone()
                .ln_beta_prec_round(y.clone(), prec_re, prec_im, rm_re, rm_im),
            x.clone()
                .ln_beta_prec_round_val_ref(&y, prec_re, prec_im, rm_re, rm_im),
            x.ln_beta_prec_round_ref_val(y.clone(), prec_re, prec_im, rm_re, rm_im),
            x.ln_beta_prec_round_ref_ref(&y, prec_re, prec_im, rm_re, rm_im),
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
        Nearest,
        "-0.79102039#20-3.1415939#20i",
        Greater,
        Less,
    );
    test(
        "4.0+1.0i",
        "-1.0i",
        20,
        20,
        Nearest,
        Nearest,
        "-0.79102039#20+3.1415939#20i",
        Greater,
        Greater,
    );
    // - a - conj(b) is an integer, and a part is 0 only because of the rational factor
    test(
        "2.125-0.375i",
        "0.125+0.375i",
        20,
        20,
        Nearest,
        Nearest,
        "0.66488266#20-1.5707970#20i",
        Less,
        Less,
    );
    test(
        "0.125+0.375i",
        "2.125-0.375i",
        20,
        20,
        Nearest,
        Nearest,
        "0.66488266#20-1.5707970#20i",
        Less,
        Less,
    );
}

// Inputs whose parts are huge or tiny, so that a part of the result may be extremely small, or
// extremely close to 0 or to a number with few bits.
#[test]
fn test_ln_beta_extreme() {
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
            z_1.ln_beta_prec_round_assign(y.clone(), prec_re, prec_im, rm_re, rm_im);
        let mut z_2 = x.clone();
        let (o_re_2, o_im_2) =
            z_2.ln_beta_prec_round_assign_ref(&y, prec_re, prec_im, rm_re, rm_im);
        for (z, o_re, o_im) in [
            x.clone()
                .ln_beta_prec_round(y.clone(), prec_re, prec_im, rm_re, rm_im),
            x.clone()
                .ln_beta_prec_round_val_ref(&y, prec_re, prec_im, rm_re, rm_im),
            x.ln_beta_prec_round_ref_val(y.clone(), prec_re, prec_im, rm_re, rm_im),
            x.ln_beta_prec_round_ref_ref(&y, prec_re, prec_im, rm_re, rm_im),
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
        "-3.10b0cE-200000000-3.fffffffE-100000000i",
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
        "87615.0-3.243f6a8i",
        Greater,
        Greater,
    );
    test(
        "1.0E-1000+1.0E-100000i",
        "-3.0-1.0E-100000i",
        20,
        30,
        Nearest,
        Down,
        "43b0b.0+14.6b9c340i",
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
        "-0.b1721-1.365c01d8E-60i",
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
        "f1ce.e+1.921fb540i",
        Less,
        Less,
    );
    test(
        "6.0E-8286+8.0E-96i",
        "-1.4E-19597-8.0E-96i",
        20,
        30,
        Nearest,
        Down,
        "-57ab.b0+c.0000000E-8191i",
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
        "-Infinity+NaN*i",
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
        "2b50.f8+1.921fb540i",
        Greater,
        Less,
    );
    test(
        "1.0+1.0E-2000i",
        "2.0-3.0E-2000i",
        20,
        30,
        Nearest,
        Down,
        "-0.b1721-1.365c01d8E-6000i",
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
        "b.4e79E+5-3.243f6a8i",
        Greater,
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
        "0.b1721-9.d1bd010E-100000001i",
        Less,
        Greater,
    );
    test(
        "1.8+2.0i",
        "1.0E-100000000+1.0E-90000000i",
        20,
        30,
        Nearest,
        Down,
        "e.df92E+6-1.921fb540i",
        Less,
        Greater,
    );
    test(
        "8.0E+7046+1.0i",
        "-2.8E-13656",
        20,
        30,
        Nearest,
        Down,
        "93e5.9-3.243f6a8i",
        Greater,
        Greater,
    );
    test(
        "1.0E+5000000+1.0i",
        "2.0+1.0E-100i",
        20,
        30,
        Nearest,
        Down,
        "-1.a7104E+6-d.3881f30E-95i",
        Less,
        Greater,
    );
    test(
        "-0.8+1.0E-3000i",
        "2.0-1.0E-5000i",
        20,
        30,
        Nearest,
        Down,
        "1.62e42-3.243f6a8i",
        Less,
        Greater,
    );
    test(
        "8.0E+3-1.0E-50000i",
        "1.0+1.0E-100000i",
        20,
        30,
        Nearest,
        Down,
        "-a.65af+1.fffffff8E-50004i",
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
        "3626.f191-3.243f6a8885a308d313198a2e03707344a4093i",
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
        "3626.f191-3.243f6a8885a308d313198a2e03707344a0i",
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
        "ad4.97-1.997b5a60E-1000i",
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
        "ad4.97-1.921fb540i",
        Greater,
        Greater,
    );
    test(
        "1.0E+10+1.0E+10i",
        "1.0+1.0E-1000i",
        20,
        30,
        Nearest,
        Down,
        "-1c.128c-0.c90fdaa0i",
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
        "-87614.0-6.487ed50i",
        Greater,
        Greater,
    );
    test(
        "-2.0E+6441753+a.0E-379074i",
        "-4.0E-1469516",
        20,
        30,
        Nearest,
        Down,
        "3e2b7c.0-3.243f6a8i",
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
        "-22a.848-6.487ed50i",
        Greater,
        Greater,
    );
    test(
        "-1.0E+1000000+1.0E-1000i",
        "1.0+1.0E-1000i",
        20,
        30,
        Nearest,
        Down,
        "-2a4e6c.0-3.243f6a8i",
        Greater,
        Greater,
    );
    test(
        "-1.0E+1000+1.0E-50i",
        "2.0+3.0E-50i",
        430,
        430,
        Nearest,
        Down,
        "-15a7.ca88d06ceffb450d77e4e74b60b6f74f300beb303f0ba2bf04ffbe1587b3e7b174fa892a28fa3f41cf3686f071d99ad21850edd58-6.487ed5110b4611a62633145c06e0e68948127044533e63c08cdd65ea0df352be10570100adc10aa8851925ad566b8ab073a205f0632i",
        Less,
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
        "-1.086a2E+7-1.d2206d10E-100000000i",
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
        "-4.71ff8+1.921fb540i",
        Less,
        Less,
    );
    test(
        "-3.0+1.0E-1000i",
        "4.0-1.0E-1000i",
        20,
        30,
        Nearest,
        Down,
        "ad4.97-a.feddf4ci",
        Greater,
        Greater,
    );
    test(
        "-1.0E+20+1.0E-1000i",
        "1.0E+20+1.0E-1005i",
        20,
        30,
        Nearest,
        Down,
        "-37.73a8-3.243f6a8E+20i",
        Less,
        Greater,
    );
    test(
        "2.0i",
        "4.0-2.0i",
        20,
        30,
        Nearest,
        Down,
        "-3.1c32c-4.0d24ffci",
        Greater,
        Greater,
    );
    test(
        "1.8+3.0i",
        "-6.8-3.0i",
        20,
        30,
        Nearest,
        Down,
        "-Infinity+NaN*i",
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
        "-8f.c4944f9c6f1938dd0bee195760575ae1cb533dd41bc4a4a4466542ae49ebc8848bb202f727212596068bee78ba8934927cb91c27ec-1.d2206d13445a9722ce4cf77b19ccf3e9b6ff8e2d14425edc2e7ab4e8baca2429e26e048b0aa56f1e6a226a16f5b392af82b5496d00fb0cE-50i",
        Less,
        Greater,
    );
    test(
        "10000000000000000.0",
        "-10000000000000000.0000000001+1.0E-20i",
        20,
        30,
        Nearest,
        Down,
        "-2c.5c84-3.243f6a8E+16i",
        Greater,
        Greater,
    );
    test(
        "10000000000000000.0000000001+1.0E-20i",
        "-10000000000000000.0+3.0E-20i",
        20,
        30,
        Nearest,
        Down,
        "-11.bbf0-3.243f6a8E+16i",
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
        "-3.243f8E+20+0.c90fdaa0i",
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
        "-65892.0-87615.02ci",
        Less,
        Greater,
    );
    test(
        "1.8+2.0i",
        "1.0E+100000+1.0i",
        20,
        30,
        Nearest,
        Down,
        "-65892.0-87615.02ci",
        Less,
        Greater,
    );
    test(
        "-1.0E+100+3.0i",
        "2.4+1.0i",
        20,
        30,
        Nearest,
        Down,
        "-26c.d50-11b.b54498i",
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
        "26d.c50-11c.dccdf0i",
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
        "-3.243f8E+20-3.ed4f452i",
        Less,
        Greater,
    );
    test(
        "1.0E+20i",
        "2.8-1.3E+20i",
        20,
        30,
        Nearest,
        Down,
        "-3.243f8E+20-8.497e594E+19i",
        Less,
        Greater,
    );
    test(
        "-8.4-1.4E+11429i",
        "-0.4+1.4E+11429i",
        20,
        30,
        Nearest,
        Down,
        "-3.ed4f4E+11429+28.d73868i",
        Greater,
        Less,
    );
    test(
        "-1.0E+30+3.0i",
        "1.0E+30",
        20,
        30,
        Nearest,
        Down,
        "-56.6bf8-3.243f6a8E+30i",
        Greater,
        Greater,
    );
    test(
        "1.0E+30+1.0i",
        "3.0-1.0i",
        20,
        30,
        Nearest,
        Down,
        "-f9.086+52.3af212i",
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
        "-2.07ce8+6.ece601ai",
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
        "-1.62e42E+20-2.145647ei",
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
        "-2.180ccE+20-3.243f6a8E+20i",
        Less,
        Greater,
    );
    test(
        "-1.0E+20+1.0i",
        "-3.0E+20+1.0i",
        20,
        30,
        Nearest,
        Down,
        "2.3fd4cE+20-3.3ea96d7i",
        Less,
        Greater,
    );
    // - the numbers are close to an axis, and a part of the result is close to a number with few bits
    test(
        "1.8+4.0E-10000000i",
        "1.0",
        1,
        1,
        Floor,
        Ceiling,
        "-0.8-2.0E-10000000i",
        Less,
        Greater,
    );
    test(
        "1.8+4.0E-10000000i",
        "1.0",
        1,
        1,
        Nearest,
        Down,
        "-0.8-2.0E-10000000i",
        Less,
        Greater,
    );
    test(
        "1.8+4.0E-10000000i",
        "1.0",
        20,
        53,
        Floor,
        Ceiling,
        "-0.67cc90-2.aaaaaaaaaaaaaE-10000000i",
        Less,
        Greater,
    );
    test(
        "1.8+4.0E-10000000i",
        "1.0",
        20,
        53,
        Nearest,
        Down,
        "-0.67cc90-2.aaaaaaaaaaaaaE-10000000i",
        Less,
        Greater,
    );
    test(
        "1.0E+100+1.0i",
        "0.8",
        1,
        1,
        Floor,
        Ceiling,
        "-1.0E+2-8.0E-101i",
        Less,
        Greater,
    );
    test(
        "1.0E+100+1.0i",
        "0.8",
        1,
        1,
        Nearest,
        Down,
        "-8.0E+1-8.0E-101i",
        Greater,
        Greater,
    );
    test(
        "1.0E+100+1.0i",
        "0.8",
        20,
        53,
        Floor,
        Ceiling,
        "-8a.0ea-8.0000000000000E-101i",
        Less,
        Greater,
    );
    test(
        "1.0E+100+1.0i",
        "0.8",
        20,
        53,
        Nearest,
        Down,
        "-8a.0ea-8.0000000000000E-101i",
        Less,
        Greater,
    );
    test(
        "1.0E+100000+1.0i",
        "0.8",
        1,
        1,
        Floor,
        Ceiling,
        "-4.0E+4-8.0E-100001i",
        Less,
        Greater,
    );
    test(
        "1.0E+100000+1.0i",
        "0.8",
        1,
        1,
        Nearest,
        Down,
        "-2.0E+4-8.0E-100001i",
        Greater,
        Greater,
    );
    test(
        "1.0E+100000+1.0i",
        "0.8",
        20,
        53,
        Floor,
        Ceiling,
        "-21d85.0-8.0000000000000E-100001i",
        Less,
        Greater,
    );
    test(
        "1.0E+100000+1.0i",
        "0.8",
        20,
        53,
        Nearest,
        Down,
        "-21d84.c-8.0000000000000E-100001i",
        Greater,
        Greater,
    );
    test(
        "1.0E+100000+1.0i",
        "0.8+1.0E-300000i",
        1,
        1,
        Floor,
        Ceiling,
        "-4.0E+4-8.0E-100001i",
        Less,
        Greater,
    );
    test(
        "1.0E+100000+1.0i",
        "0.8+1.0E-300000i",
        1,
        1,
        Nearest,
        Down,
        "-2.0E+4-8.0E-100001i",
        Greater,
        Greater,
    );
    test(
        "1.0E+100000+1.0i",
        "0.8+1.0E-300000i",
        20,
        53,
        Floor,
        Ceiling,
        "-21d85.0-8.0000000000000E-100001i",
        Less,
        Greater,
    );
    test(
        "1.0E+100000+1.0i",
        "0.8+1.0E-300000i",
        20,
        53,
        Nearest,
        Down,
        "-21d84.c-8.0000000000000E-100001i",
        Greater,
        Greater,
    );
    test(
        "1.0E+100000+1.0i",
        "1.0E+50000+1.0E-300000i",
        1,
        1,
        Floor,
        Ceiling,
        "-4.0E+50004-8.0E-50001i",
        Less,
        Greater,
    );
    test(
        "1.0E+100000+1.0i",
        "1.0E+50000+1.0E-300000i",
        1,
        1,
        Nearest,
        Down,
        "-2.0E+50004-8.0E-50001i",
        Greater,
        Greater,
    );
    test(
        "1.0E+100000+1.0i",
        "1.0E+50000+1.0E-300000i",
        20,
        53,
        Floor,
        Ceiling,
        "-2.1d868E+50004-f.ffffffffffff8E-50001i",
        Less,
        Greater,
    );
    test(
        "1.0E+100000+1.0i",
        "1.0E+50000+1.0E-300000i",
        20,
        53,
        Nearest,
        Down,
        "-2.1d868E+50004-f.ffffffffffff8E-50001i",
        Less,
        Greater,
    );
    test(
        "-3.0E+139440+1.2E+172870i",
        "6.0E+142970*i",
        1,
        1,
        Floor,
        Ceiling,
        "8.0E+109540-4.0E+142974i",
        Less,
        Greater,
    );
    test(
        "-3.0E+139440+1.2E+172870i",
        "6.0E+142970*i",
        1,
        1,
        Nearest,
        Down,
        "1.0E+109541-4.0E+142974i",
        Greater,
        Greater,
    );
    test(
        "-3.0E+139440+1.2E+172870i",
        "6.0E+142970*i",
        20,
        53,
        Floor,
        Ceiling,
        "f.ffffE+109540-7.96f65f771c020E+142974i",
        Less,
        Greater,
    );
    test(
        "-3.0E+139440+1.2E+172870i",
        "6.0E+142970*i",
        20,
        53,
        Nearest,
        Down,
        "1.00000E+109541-7.96f65f771c020E+142974i",
        Greater,
        Greater,
    );
    test(
        "3.0E+139440-1.2E+172870i",
        "1.0E-9000-6.0E+142970i",
        1,
        1,
        Floor,
        Ceiling,
        "-1.0E+109541+8.0E+142974i",
        Less,
        Greater,
    );
    test(
        "3.0E+139440-1.2E+172870i",
        "1.0E-9000-6.0E+142970i",
        1,
        1,
        Nearest,
        Down,
        "-1.0E+109541+4.0E+142974i",
        Less,
        Less,
    );
    test(
        "3.0E+139440-1.2E+172870i",
        "1.0E-9000-6.0E+142970i",
        20,
        53,
        Floor,
        Ceiling,
        "-1.00000E+109541+7.96f65f771c024E+142974i",
        Less,
        Greater,
    );
    test(
        "3.0E+139440-1.2E+172870i",
        "1.0E-9000-6.0E+142970i",
        20,
        53,
        Nearest,
        Down,
        "-1.00000E+109541+7.96f65f771c020E+142974i",
        Less,
        Less,
    );
    test(
        "0.8+1.0E-100000i",
        "1.8-1.0E-100000i",
        1,
        1,
        Floor,
        Ceiling,
        "0.4-1.0E-100000i",
        Less,
        Greater,
    );
    test(
        "0.8+1.0E-100000i",
        "1.8-1.0E-100000i",
        1,
        1,
        Nearest,
        Down,
        "0.8-1.0E-100000i",
        Greater,
        Greater,
    );
    test(
        "0.8+1.0E-100000i",
        "1.8-1.0E-100000i",
        20,
        53,
        Floor,
        Ceiling,
        "0.739ae8-1.fffffffffffffE-100000i",
        Less,
        Greater,
    );
    test(
        "0.8+1.0E-100000i",
        "1.8-1.0E-100000i",
        20,
        53,
        Nearest,
        Down,
        "0.739af0-1.fffffffffffffE-100000i",
        Greater,
        Greater,
    );
    test(
        "1.0",
        "1.0+1.0E-100000i",
        1,
        1,
        Floor,
        Ceiling,
        "-8.0E-200001-8.0E-100001i",
        Less,
        Greater,
    );
    test(
        "1.0",
        "1.0+1.0E-100000i",
        1,
        1,
        Nearest,
        Down,
        "-8.0E-200001-8.0E-100001i",
        Less,
        Greater,
    );
    test(
        "1.0",
        "1.0+1.0E-100000i",
        20,
        53,
        Floor,
        Ceiling,
        "-8.0000E-200001-f.ffffffffffff8E-100001i",
        Less,
        Greater,
    );
    test(
        "1.0",
        "1.0+1.0E-100000i",
        20,
        53,
        Nearest,
        Down,
        "-8.0000E-200001-f.ffffffffffff8E-100001i",
        Less,
        Greater,
    );
    test(
        "0.8",
        "1.0E+100000+1.0i",
        1,
        1,
        Floor,
        Ceiling,
        "-4.0E+4-8.0E-100001i",
        Less,
        Greater,
    );
    test(
        "0.8",
        "1.0E+100000+1.0i",
        1,
        1,
        Nearest,
        Down,
        "-2.0E+4-8.0E-100001i",
        Greater,
        Greater,
    );
    test(
        "0.8",
        "1.0E+100000+1.0i",
        20,
        53,
        Floor,
        Ceiling,
        "-21d85.0-8.0000000000000E-100001i",
        Less,
        Greater,
    );
    test(
        "0.8",
        "1.0E+100000+1.0i",
        20,
        53,
        Nearest,
        Down,
        "-21d84.c-8.0000000000000E-100001i",
        Greater,
        Greater,
    );
    test(
        "1.0E-9000-6.0E+142970i",
        "3.0E+139440-1.2E+172870i",
        1,
        1,
        Floor,
        Ceiling,
        "-1.0E+109541+8.0E+142974i",
        Less,
        Greater,
    );
    test(
        "1.0E-9000-6.0E+142970i",
        "3.0E+139440-1.2E+172870i",
        1,
        1,
        Nearest,
        Down,
        "-1.0E+109541+4.0E+142974i",
        Less,
        Less,
    );
    test(
        "1.0E-9000-6.0E+142970i",
        "3.0E+139440-1.2E+172870i",
        20,
        53,
        Floor,
        Ceiling,
        "-1.00000E+109541+7.96f65f771c024E+142974i",
        Less,
        Greater,
    );
    test(
        "1.0E-9000-6.0E+142970i",
        "3.0E+139440-1.2E+172870i",
        20,
        53,
        Nearest,
        Down,
        "-1.00000E+109541+7.96f65f771c020E+142974i",
        Less,
        Less,
    );
    test(
        "1.0E+100000i",
        "1.0E+99999i",
        1,
        1,
        Floor,
        Ceiling,
        "-4.0E+4-2.0E+99999i",
        Less,
        Greater,
    );
    test(
        "1.0E+100000i",
        "1.0E+99999i",
        1,
        1,
        Nearest,
        Down,
        "-2.0E+4-2.0E+99999i",
        Greater,
        Greater,
    );
    test(
        "1.0E+100000i",
        "1.0E+99999i",
        20,
        53,
        Floor,
        Ceiling,
        "-21d83.4-3.cd9efe3fdb046E+99999i",
        Less,
        Greater,
    );
    test(
        "1.0E+100000i",
        "1.0E+99999i",
        20,
        53,
        Nearest,
        Down,
        "-21d83.0-3.cd9efe3fdb046E+99999i",
        Greater,
        Greater,
    );
    test(
        "1.8E+100000+1.0E+100000i",
        "1.8E+100000-1.0E+100000i",
        1,
        1,
        Floor,
        Ceiling,
        "-4.0E+100000",
        Less,
        Equal,
    );
    test(
        "1.8E+100000+1.0E+100000i",
        "1.8E+100000-1.0E+100000i",
        1,
        1,
        Nearest,
        Down,
        "-2.0E+100000",
        Greater,
        Equal,
    );
    test(
        "1.8E+100000+1.0E+100000i",
        "1.8E+100000-1.0E+100000i",
        20,
        53,
        Floor,
        Ceiling,
        "-2.b4304E+100000",
        Less,
        Equal,
    );
    test(
        "1.8E+100000+1.0E+100000i",
        "1.8E+100000-1.0E+100000i",
        20,
        53,
        Nearest,
        Down,
        "-2.b4304E+100000",
        Less,
        Equal,
    );
}

#[test]
fn test_ln_beta_prec() {
    let test =
        |s, t, prec_re: u64, prec_im: u64, out: &str, o_re_out: Ordering, o_im_out: Ordering| {
            let x = ComplexFloat::from_str(s).unwrap();
            let y = ComplexFloat::from_str(t).unwrap();
            let mut z_1 = x.clone();
            let (o_re_1, o_im_1) = z_1.ln_beta_prec_assign(y.clone(), prec_re, prec_im);
            let mut z_2 = x.clone();
            let (o_re_2, o_im_2) = z_2.ln_beta_prec_assign_ref(&y, prec_re, prec_im);
            for (z, o_re, o_im) in [
                x.clone().ln_beta_prec(y.clone(), prec_re, prec_im),
                x.clone().ln_beta_prec_val_ref(&y, prec_re, prec_im),
                x.ln_beta_prec_ref_val(y.clone(), prec_re, prec_im),
                x.ln_beta_prec_ref_ref(&y, prec_re, prec_im),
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
        "-2.0#1+2.0#1i",
        Greater,
        Greater,
    );
    test(
        "0.33333333-2.7182818i",
        "1.5+0.5i",
        10,
        5,
        "-2.3125#10+1.56#5i",
        Less,
        Less,
    );
    test(
        "0.33333333-2.7182818i",
        "1.5+0.5i",
        53,
        80,
        "-2.3120940880844483#53+1.5639392890144240754910148#80i",
        Greater,
        Greater,
    );
    test(
        "-3.1415927+0.1i",
        "2.5-1.25i",
        1,
        1,
        "1.0#1-16.0#1i",
        Greater,
        Greater,
    );
    test(
        "-3.1415927+0.1i",
        "2.5-1.25i",
        10,
        5,
        "0.88770#10-16.0#5i",
        Less,
        Greater,
    );
    test(
        "-3.1415927+0.1i",
        "2.5-1.25i",
        53,
        80,
        "0.88778303702300820#53-16.071979682564697974753800#80i",
        Greater,
        Greater,
    );
    test(
        "100.0+3.0i",
        "-20.5+7.0i",
        1,
        1,
        "32.0#1-64.0#1i",
        Greater,
        Greater,
    );
    test(
        "100.0+3.0i",
        "-20.5+7.0i",
        10,
        5,
        "29.750#10-76.0#5i",
        Less,
        Less,
    );
    test(
        "100.0+3.0i",
        "-20.5+7.0i",
        53,
        80,
        "29.755991449483808#53-74.455852159206777531437857#80i",
        Less,
        Less,
    );
    test(
        "0.001+0.002i",
        "4.0-0.5i",
        1,
        1,
        "8.0#1-1.0#1i",
        Greater,
        Greater,
    );
    test(
        "0.001+0.002i",
        "4.0-0.5i",
        10,
        5,
        "6.1250#10-1.12#5i",
        Greater,
        Less,
    );
    test(
        "0.001+0.002i",
        "4.0-0.5i",
        53,
        80,
        "6.1246755662543526#53-1.1106084530577680731738456#80i",
        Less,
        Greater,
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
fn test_ln_beta_round() {
    let test = |s, t, rm_re, rm_im, out: &str, o_re_out: Ordering, o_im_out: Ordering| {
        let x = ComplexFloat::from_str(s).unwrap();
        let y = ComplexFloat::from_str(t).unwrap();
        let mut z_1 = x.clone();
        let (o_re_1, o_im_1) = z_1.ln_beta_round_assign(y.clone(), rm_re, rm_im);
        let mut z_2 = x.clone();
        let (o_re_2, o_im_2) = z_2.ln_beta_round_assign_ref(&y, rm_re, rm_im);
        for (z, o_re, o_im) in [
            x.clone().ln_beta_round(y.clone(), rm_re, rm_im),
            x.clone().ln_beta_round_val_ref(&y, rm_re, rm_im),
            x.ln_beta_round_ref_val(y.clone(), rm_re, rm_im),
            x.ln_beta_round_ref_ref(&y, rm_re, rm_im),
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
        "-2.312094092#27+1.563939303#27i",
        Less,
        Greater,
    );
    test(
        "0.33333333-2.7182818i",
        "1.5+0.5i",
        Ceiling,
        Floor,
        "-2.312094063#27+1.563939288#27i",
        Greater,
        Less,
    );
    test(
        "0.33333333-2.7182818i",
        "1.5+0.5i",
        Down,
        Up,
        "-2.312094063#27+1.563939303#27i",
        Greater,
        Greater,
    );
    test(
        "0.33333333-2.7182818i",
        "1.5+0.5i",
        Up,
        Down,
        "-2.312094092#27+1.563939288#27i",
        Less,
        Less,
    );
    test(
        "0.33333333-2.7182818i",
        "1.5+0.5i",
        Nearest,
        Nearest,
        "-2.312094092#27+1.563939288#27i",
        Less,
        Less,
    );
    test(
        "-3.1415927+0.1i",
        "2.5-1.25i",
        Floor,
        Ceiling,
        "0.8877830356#27-16.07197952#27i",
        Less,
        Greater,
    );
    test(
        "-3.1415927+0.1i",
        "2.5-1.25i",
        Ceiling,
        Floor,
        "0.8877830431#27-16.07197976#27i",
        Greater,
        Less,
    );
    test(
        "-3.1415927+0.1i",
        "2.5-1.25i",
        Down,
        Up,
        "0.8877830356#27-16.07197976#27i",
        Less,
        Less,
    );
    test(
        "-3.1415927+0.1i",
        "2.5-1.25i",
        Up,
        Down,
        "0.8877830431#27-16.07197952#27i",
        Greater,
        Greater,
    );
    test(
        "-3.1415927+0.1i",
        "2.5-1.25i",
        Nearest,
        Nearest,
        "0.8877830356#27-16.07197976#27i",
        Less,
        Less,
    );
    test(
        "100.0+3.0i",
        "-20.5+7.0i",
        Floor,
        Ceiling,
        "29.5#6-74.0#6i",
        Less,
        Greater,
    );
    test(
        "100.0+3.0i",
        "-20.5+7.0i",
        Ceiling,
        Floor,
        "30.0#6-76.0#6i",
        Greater,
        Less,
    );
    test(
        "100.0+3.0i",
        "-20.5+7.0i",
        Down,
        Up,
        "29.5#6-76.0#6i",
        Less,
        Less,
    );
    test(
        "100.0+3.0i",
        "-20.5+7.0i",
        Up,
        Down,
        "30.0#6-74.0#6i",
        Greater,
        Greater,
    );
    test(
        "100.0+3.0i",
        "-20.5+7.0i",
        Nearest,
        Nearest,
        "30.0#6-74.0#6i",
        Greater,
        Greater,
    );
    test(
        "0.001+0.002i",
        "4.0-0.5i",
        Floor,
        Ceiling,
        "6.00#4-1.00#4i",
        Less,
        Greater,
    );
    test(
        "0.001+0.002i",
        "4.0-0.5i",
        Ceiling,
        Floor,
        "6.50#4-1.12#4i",
        Greater,
        Less,
    );
    test(
        "0.001+0.002i",
        "4.0-0.5i",
        Down,
        Up,
        "6.00#4-1.12#4i",
        Less,
        Less,
    );
    test(
        "0.001+0.002i",
        "4.0-0.5i",
        Up,
        Down,
        "6.50#4-1.00#4i",
        Greater,
        Greater,
    );
    test(
        "0.001+0.002i",
        "4.0-0.5i",
        Nearest,
        Nearest,
        "6.00#4-1.12#4i",
        Less,
        Less,
    );
    test("0.5", "1.0", Floor, Ceiling, "0.50#1", Less, Equal);
    test("0.5", "1.0", Ceiling, Floor, "1.0#1", Greater, Equal);
    test("0.5", "1.0", Down, Up, "0.50#1", Less, Equal);
    test("0.5", "1.0", Up, Down, "1.0#1", Greater, Equal);
    test("0.5", "1.0", Nearest, Nearest, "0.50#1", Less, Equal);
    test("0.0", "1.5", Floor, Ceiling, "NaN+NaN*i", Equal, Equal);
    test("0.0", "1.5", Ceiling, Floor, "NaN+NaN*i", Equal, Equal);
    test("0.0", "1.5", Down, Up, "NaN+NaN*i", Equal, Equal);
    test("0.0", "1.5", Up, Down, "NaN+NaN*i", Equal, Equal);
    test("0.0", "1.5", Nearest, Nearest, "NaN+NaN*i", Equal, Equal);
    test(
        "1.5+0.5i", "1.5-0.5i", Floor, Ceiling, "-1.5#2", Less, Equal,
    );
    test(
        "1.5+0.5i", "1.5-0.5i", Ceiling, Floor, "-1.0#2", Greater, Equal,
    );
    test("1.5+0.5i", "1.5-0.5i", Down, Up, "-1.0#2", Greater, Equal);
    test("1.5+0.5i", "1.5-0.5i", Up, Down, "-1.5#2", Less, Equal);
    test(
        "1.5+0.5i", "1.5-0.5i", Nearest, Nearest, "-1.0#2", Greater, Equal,
    );
}

#[test]
#[should_panic]
fn ln_beta_prec_round_fail_1() {
    let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    let y = ComplexFloat::from_str("1.5+0.5i").unwrap();
    x.ln_beta_prec_round(y, 0, 10, Floor, Floor);
}

#[test]
#[should_panic]
fn ln_beta_prec_round_val_ref_fail_1() {
    let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    let y = ComplexFloat::from_str("1.5+0.5i").unwrap();
    x.ln_beta_prec_round_val_ref(&y, 0, 10, Floor, Floor);
}

#[test]
#[should_panic]
fn ln_beta_prec_round_ref_val_fail_1() {
    let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    let y = ComplexFloat::from_str("1.5+0.5i").unwrap();
    x.ln_beta_prec_round_ref_val(y, 0, 10, Floor, Floor);
}

#[test]
#[should_panic]
fn ln_beta_prec_round_ref_ref_fail_1() {
    let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    let y = ComplexFloat::from_str("1.5+0.5i").unwrap();
    x.ln_beta_prec_round_ref_ref(&y, 0, 10, Floor, Floor);
}

#[test]
#[should_panic]
fn ln_beta_prec_round_assign_fail_1() {
    let mut x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    let y = ComplexFloat::from_str("1.5+0.5i").unwrap();
    x.ln_beta_prec_round_assign(y, 0, 10, Floor, Floor);
}

#[test]
#[should_panic]
fn ln_beta_prec_round_assign_ref_fail_1() {
    let mut x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    let y = ComplexFloat::from_str("1.5+0.5i").unwrap();
    x.ln_beta_prec_round_assign_ref(&y, 0, 10, Floor, Floor);
}

#[test]
#[should_panic]
fn ln_beta_prec_round_fail_2() {
    let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    let y = ComplexFloat::from_str("1.5+0.5i").unwrap();
    x.ln_beta_prec_round(y, 10, 0, Floor, Floor);
}

#[test]
#[should_panic]
fn ln_beta_prec_round_val_ref_fail_2() {
    let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    let y = ComplexFloat::from_str("1.5+0.5i").unwrap();
    x.ln_beta_prec_round_val_ref(&y, 10, 0, Floor, Floor);
}

#[test]
#[should_panic]
fn ln_beta_prec_round_ref_val_fail_2() {
    let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    let y = ComplexFloat::from_str("1.5+0.5i").unwrap();
    x.ln_beta_prec_round_ref_val(y, 10, 0, Floor, Floor);
}

#[test]
#[should_panic]
fn ln_beta_prec_round_ref_ref_fail_2() {
    let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    let y = ComplexFloat::from_str("1.5+0.5i").unwrap();
    x.ln_beta_prec_round_ref_ref(&y, 10, 0, Floor, Floor);
}

#[test]
#[should_panic]
fn ln_beta_prec_round_assign_fail_2() {
    let mut x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    let y = ComplexFloat::from_str("1.5+0.5i").unwrap();
    x.ln_beta_prec_round_assign(y, 10, 0, Floor, Floor);
}

#[test]
#[should_panic]
fn ln_beta_prec_round_assign_ref_fail_2() {
    let mut x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    let y = ComplexFloat::from_str("1.5+0.5i").unwrap();
    x.ln_beta_prec_round_assign_ref(&y, 10, 0, Floor, Floor);
}

#[test]
#[should_panic]
fn ln_beta_prec_round_fail_3() {
    let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    let y = ComplexFloat::from_str("1.5+0.5i").unwrap();
    x.ln_beta_prec_round(y, 10, 10, Exact, Floor);
}

#[test]
#[should_panic]
fn ln_beta_prec_round_val_ref_fail_3() {
    let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    let y = ComplexFloat::from_str("1.5+0.5i").unwrap();
    x.ln_beta_prec_round_val_ref(&y, 10, 10, Exact, Floor);
}

#[test]
#[should_panic]
fn ln_beta_prec_round_ref_val_fail_3() {
    let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    let y = ComplexFloat::from_str("1.5+0.5i").unwrap();
    x.ln_beta_prec_round_ref_val(y, 10, 10, Exact, Floor);
}

#[test]
#[should_panic]
fn ln_beta_prec_round_ref_ref_fail_3() {
    let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    let y = ComplexFloat::from_str("1.5+0.5i").unwrap();
    x.ln_beta_prec_round_ref_ref(&y, 10, 10, Exact, Floor);
}

#[test]
#[should_panic]
fn ln_beta_prec_round_assign_fail_3() {
    let mut x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    let y = ComplexFloat::from_str("1.5+0.5i").unwrap();
    x.ln_beta_prec_round_assign(y, 10, 10, Exact, Floor);
}

#[test]
#[should_panic]
fn ln_beta_prec_round_assign_ref_fail_3() {
    let mut x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    let y = ComplexFloat::from_str("1.5+0.5i").unwrap();
    x.ln_beta_prec_round_assign_ref(&y, 10, 10, Exact, Floor);
}

#[test]
#[should_panic]
fn ln_beta_prec_round_fail_4() {
    let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    let y = ComplexFloat::from_str("1.5+0.5i").unwrap();
    x.ln_beta_prec_round(y, 10, 10, Floor, Exact);
}

#[test]
#[should_panic]
fn ln_beta_prec_round_val_ref_fail_4() {
    let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    let y = ComplexFloat::from_str("1.5+0.5i").unwrap();
    x.ln_beta_prec_round_val_ref(&y, 10, 10, Floor, Exact);
}

#[test]
#[should_panic]
fn ln_beta_prec_round_ref_val_fail_4() {
    let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    let y = ComplexFloat::from_str("1.5+0.5i").unwrap();
    x.ln_beta_prec_round_ref_val(y, 10, 10, Floor, Exact);
}

#[test]
#[should_panic]
fn ln_beta_prec_round_ref_ref_fail_4() {
    let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    let y = ComplexFloat::from_str("1.5+0.5i").unwrap();
    x.ln_beta_prec_round_ref_ref(&y, 10, 10, Floor, Exact);
}

#[test]
#[should_panic]
fn ln_beta_prec_round_assign_fail_4() {
    let mut x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    let y = ComplexFloat::from_str("1.5+0.5i").unwrap();
    x.ln_beta_prec_round_assign(y, 10, 10, Floor, Exact);
}

#[test]
#[should_panic]
fn ln_beta_prec_round_assign_ref_fail_4() {
    let mut x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    let y = ComplexFloat::from_str("1.5+0.5i").unwrap();
    x.ln_beta_prec_round_assign_ref(&y, 10, 10, Floor, Exact);
}

#[test]
#[should_panic]
fn ln_beta_prec_fail_1() {
    let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    let y = ComplexFloat::from_str("1.5+0.5i").unwrap();
    x.ln_beta_prec(y, 0, 10);
}

#[test]
#[should_panic]
fn ln_beta_prec_val_ref_fail_1() {
    let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    let y = ComplexFloat::from_str("1.5+0.5i").unwrap();
    x.ln_beta_prec_val_ref(&y, 0, 10);
}

#[test]
#[should_panic]
fn ln_beta_prec_ref_val_fail_1() {
    let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    let y = ComplexFloat::from_str("1.5+0.5i").unwrap();
    x.ln_beta_prec_ref_val(y, 0, 10);
}

#[test]
#[should_panic]
fn ln_beta_prec_ref_ref_fail_1() {
    let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    let y = ComplexFloat::from_str("1.5+0.5i").unwrap();
    x.ln_beta_prec_ref_ref(&y, 0, 10);
}

#[test]
#[should_panic]
fn ln_beta_prec_assign_fail_1() {
    let mut x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    let y = ComplexFloat::from_str("1.5+0.5i").unwrap();
    x.ln_beta_prec_assign(y, 0, 10);
}

#[test]
#[should_panic]
fn ln_beta_prec_assign_ref_fail_1() {
    let mut x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    let y = ComplexFloat::from_str("1.5+0.5i").unwrap();
    x.ln_beta_prec_assign_ref(&y, 0, 10);
}

#[test]
#[should_panic]
fn ln_beta_prec_fail_2() {
    let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    let y = ComplexFloat::from_str("1.5+0.5i").unwrap();
    x.ln_beta_prec(y, 10, 0);
}

#[test]
#[should_panic]
fn ln_beta_prec_val_ref_fail_2() {
    let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    let y = ComplexFloat::from_str("1.5+0.5i").unwrap();
    x.ln_beta_prec_val_ref(&y, 10, 0);
}

#[test]
#[should_panic]
fn ln_beta_prec_ref_val_fail_2() {
    let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    let y = ComplexFloat::from_str("1.5+0.5i").unwrap();
    x.ln_beta_prec_ref_val(y, 10, 0);
}

#[test]
#[should_panic]
fn ln_beta_prec_ref_ref_fail_2() {
    let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    let y = ComplexFloat::from_str("1.5+0.5i").unwrap();
    x.ln_beta_prec_ref_ref(&y, 10, 0);
}

#[test]
#[should_panic]
fn ln_beta_prec_assign_fail_2() {
    let mut x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    let y = ComplexFloat::from_str("1.5+0.5i").unwrap();
    x.ln_beta_prec_assign(y, 10, 0);
}

#[test]
#[should_panic]
fn ln_beta_prec_assign_ref_fail_2() {
    let mut x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    let y = ComplexFloat::from_str("1.5+0.5i").unwrap();
    x.ln_beta_prec_assign_ref(&y, 10, 0);
}

#[test]
#[should_panic]
fn ln_beta_round_fail_1() {
    let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    let y = ComplexFloat::from_str("1.5+0.5i").unwrap();
    x.ln_beta_round(y, Exact, Floor);
}

#[test]
#[should_panic]
fn ln_beta_round_val_ref_fail_1() {
    let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    let y = ComplexFloat::from_str("1.5+0.5i").unwrap();
    x.ln_beta_round_val_ref(&y, Exact, Floor);
}

#[test]
#[should_panic]
fn ln_beta_round_ref_val_fail_1() {
    let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    let y = ComplexFloat::from_str("1.5+0.5i").unwrap();
    x.ln_beta_round_ref_val(y, Exact, Floor);
}

#[test]
#[should_panic]
fn ln_beta_round_ref_ref_fail_1() {
    let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    let y = ComplexFloat::from_str("1.5+0.5i").unwrap();
    x.ln_beta_round_ref_ref(&y, Exact, Floor);
}

#[test]
#[should_panic]
fn ln_beta_round_assign_fail_1() {
    let mut x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    let y = ComplexFloat::from_str("1.5+0.5i").unwrap();
    x.ln_beta_round_assign(y, Exact, Floor);
}

#[test]
#[should_panic]
fn ln_beta_round_assign_ref_fail_1() {
    let mut x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    let y = ComplexFloat::from_str("1.5+0.5i").unwrap();
    x.ln_beta_round_assign_ref(&y, Exact, Floor);
}

#[test]
#[should_panic]
fn ln_beta_round_fail_2() {
    let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    let y = ComplexFloat::from_str("1.5+0.5i").unwrap();
    x.ln_beta_round(y, Floor, Exact);
}

#[test]
#[should_panic]
fn ln_beta_round_val_ref_fail_2() {
    let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    let y = ComplexFloat::from_str("1.5+0.5i").unwrap();
    x.ln_beta_round_val_ref(&y, Floor, Exact);
}

#[test]
#[should_panic]
fn ln_beta_round_ref_val_fail_2() {
    let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    let y = ComplexFloat::from_str("1.5+0.5i").unwrap();
    x.ln_beta_round_ref_val(y, Floor, Exact);
}

#[test]
#[should_panic]
fn ln_beta_round_ref_ref_fail_2() {
    let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    let y = ComplexFloat::from_str("1.5+0.5i").unwrap();
    x.ln_beta_round_ref_ref(&y, Floor, Exact);
}

#[test]
#[should_panic]
fn ln_beta_round_assign_fail_2() {
    let mut x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    let y = ComplexFloat::from_str("1.5+0.5i").unwrap();
    x.ln_beta_round_assign(y, Floor, Exact);
}

#[test]
#[should_panic]
fn ln_beta_round_assign_ref_fail_2() {
    let mut x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    let y = ComplexFloat::from_str("1.5+0.5i").unwrap();
    x.ln_beta_round_assign_ref(&y, Floor, Exact);
}

#[allow(clippy::needless_pass_by_value)]
fn ln_beta_prec_round_helper(
    (x, y, prec_re, prec_im, rm_re, rm_im): (
        ComplexFloat,
        ComplexFloat,
        u64,
        u64,
        RoundingMode,
        RoundingMode,
    ),
) {
    let (z, o_re, o_im) = x.ln_beta_prec_round_ref_ref(&y, prec_re, prec_im, rm_re, rm_im);
    assert!(z.is_valid());
    let mut z_1 = x.clone();
    let (o_re_1, o_im_1) = z_1.ln_beta_prec_round_assign(y.clone(), prec_re, prec_im, rm_re, rm_im);
    let mut z_2 = x.clone();
    let (o_re_2, o_im_2) = z_2.ln_beta_prec_round_assign_ref(&y, prec_re, prec_im, rm_re, rm_im);
    for (z_alt, o_re_alt, o_im_alt) in [
        x.clone()
            .ln_beta_prec_round(y.clone(), prec_re, prec_im, rm_re, rm_im),
        x.clone()
            .ln_beta_prec_round_val_ref(&y, prec_re, prec_im, rm_re, rm_im),
        x.ln_beta_prec_round_ref_val(y.clone(), prec_re, prec_im, rm_re, rm_im),
        x.ln_beta_prec_round_ref_ref(&y, prec_re, prec_im, rm_re, rm_im),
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
    // - the function is symmetric
    let (z_alt, o_re_alt, o_im_alt) =
        y.ln_beta_prec_round_ref_ref(&x, prec_re, prec_im, rm_re, rm_im);
    assert_eq!(
        ComparableComplexFloatRef(&z_alt),
        ComparableComplexFloatRef(&z)
    );
    assert_eq!(o_re_alt, o_re);
    assert_eq!(o_im_alt, o_im);
    if !z.real.is_nan()
        && !z.imaginary.is_nan()
        && x.imaginary != 0u32
        && y.imaginary != 0u32
        && x.imaginary != -&y.imaginary
    {
        // - ln B(conj(x), conj(y)) = conj(ln B(x, y)), except on the branch cuts
        let (z_alt, o_re_alt, o_im_alt) =
            (&x).conjugate()
                .ln_beta_prec_round((&y).conjugate(), prec_re, prec_im, rm_re, -rm_im);
        assert_eq!(z_alt, (&z).conjugate());
        assert_eq!(o_re_alt, o_re);
        assert_eq!(o_im_alt, o_im.reverse());
    }
    if !z.real.is_nan() && x.imaginary == 0u32 && y.imaginary == 0u32 {
        // - agrees with the real function
        let (w, _, o) = x
            .real
            .clone()
            .ln_abs_beta_prec_round(y.real.clone(), prec_re, rm_re);
        assert_eq!(z.real, w);
        assert_eq!(o_re, o);
    }
    // - agrees with `ComplexBigExponentFloat`, which never overflows or underflows
    {
        let (z_alt, o_re_alt, o_im_alt) = ComplexBigExponentFloat::from(&x).ln_beta_prec_round(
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
fn ln_beta_prec_round_properties() {
    complex_float_ln_beta_part_precs_and_rms_gen().test_properties(ln_beta_prec_round_helper);
}

#[test]
fn ln_beta_prec_properties() {
    complex_float_pair_part_precs_gen().test_properties(|(x, y, prec_re, prec_im)| {
        let (z, o_re, o_im) = x.ln_beta_prec_round_ref_ref(&y, prec_re, prec_im, Nearest, Nearest);
        let mut z_1 = x.clone();
        let (o_re_1, o_im_1) = z_1.ln_beta_prec_assign(y.clone(), prec_re, prec_im);
        let mut z_2 = x.clone();
        let (o_re_2, o_im_2) = z_2.ln_beta_prec_assign_ref(&y, prec_re, prec_im);
        for (z_alt, o_re_alt, o_im_alt) in [
            x.clone().ln_beta_prec(y.clone(), prec_re, prec_im),
            x.clone().ln_beta_prec_val_ref(&y, prec_re, prec_im),
            x.ln_beta_prec_ref_val(y.clone(), prec_re, prec_im),
            x.ln_beta_prec_ref_ref(&y, prec_re, prec_im),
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
fn ln_beta_round_properties() {
    complex_float_ln_beta_rms_gen().test_properties(|(x, y, rm_re, rm_im)| {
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
        let (z, o_re, o_im) = x.ln_beta_prec_round_ref_ref(&y, prec, prec, rm_re, rm_im);
        let mut z_1 = x.clone();
        let (o_re_1, o_im_1) = z_1.ln_beta_round_assign(y.clone(), rm_re, rm_im);
        let mut z_2 = x.clone();
        let (o_re_2, o_im_2) = z_2.ln_beta_round_assign_ref(&y, rm_re, rm_im);
        for (z_alt, o_re_alt, o_im_alt) in [
            x.clone().ln_beta_round(y.clone(), rm_re, rm_im),
            x.clone().ln_beta_round_val_ref(&y, rm_re, rm_im),
            x.ln_beta_round_ref_val(y.clone(), rm_re, rm_im),
            x.ln_beta_round_ref_ref(&y, rm_re, rm_im),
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
fn test_ln_beta() {
    let test = |s, t, out| {
        let x = ComplexFloat::from_str(s).unwrap();
        let y = ComplexFloat::from_str(t).unwrap();
        let mut z_1 = x.clone();
        z_1.ln_beta_assign(y.clone());
        let mut z_2 = x.clone();
        z_2.ln_beta_assign(&y);
        for z in [
            x.clone().ln_beta(y.clone()),
            x.clone().ln_beta(&y),
            (&x).ln_beta(y.clone()),
            (&x).ln_beta(&y),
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
        "-2.312094092#27+1.563939288#27i",
    );
    test(
        "-3.1415927+0.1i",
        "2.5-1.25i",
        "0.8877830356#27-16.07197976#27i",
    );
    test("100.0+3.0i", "-20.5+7.0i", "30.0#6-74.0#6i");
    test("0.001+0.002i", "4.0-0.5i", "6.00#4-1.12#4i");
    test("0.5", "1.0", "0.50#1");
    test("0.0", "1.5", "NaN+NaN*i");
    test("1.5+0.5i", "1.5-0.5i", "-1.0#2");
}

#[test]
fn ln_beta_properties() {
    complex_float_pair_gen().test_properties(|(x, y)| {
        let z = x.ln_beta_round_ref_ref(&y, Nearest, Nearest).0;
        let mut z_1 = x.clone();
        z_1.ln_beta_assign(y.clone());
        let mut z_2 = x.clone();
        z_2.ln_beta_assign(&y);
        for z_alt in [
            x.clone().ln_beta(y.clone()),
            x.clone().ln_beta(&y),
            (&x).ln_beta(y.clone()),
            (&x).ln_beta(&y),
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
