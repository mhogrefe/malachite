// Copyright © 2026 Mikhail Hogrefe
//
// This file is part of Malachite.
//
// Malachite is free software: you can redistribute it and/or modify it under the terms of the GNU
// Lesser General Public License (LGPL) as published by the Free Software Foundation; either version
// 3 of the License, or (at your option) any later version. See <https://www.gnu.org/licenses/>.

use core::str::FromStr;
use malachite_base::num::arithmetic::traits::{Conjugate, IsPowerOf2};
use malachite_base::num::conversion::traits::{FromStringBase, ToStringBase};
use malachite_base::rounding_modes::RoundingMode::{self, *};
use malachite_float::ComplexBigExponentFloat;
use malachite_float::big_exponent_float::ComparableBigExponentFloatRef;
use malachite_float::complex_big_exponent_float::ComparableComplexBigExponentFloatRef;
use malachite_float::test_util::big_exponent_float::big_exponent_float_exponent_is_small;
use malachite_float::test_util::generators::{
    complex_big_exponent_float_base_part_precs_and_rms_gen_var_1,
    complex_big_exponent_float_base_part_precs_gen,
};
use malachite_q::gaussian_rational::GaussianRational;
use std::cmp::Ordering::{self, *};

#[test]
fn test_log_base_prec_round() {
    let test = |s,
                base: u64,
                prec_re: u64,
                prec_im: u64,
                rm_re,
                rm_im,
                out: &str,
                o_re_out: Ordering,
                o_im_out: Ordering| {
        let x = ComplexBigExponentFloat::from_str(s).unwrap();
        let mut z_alt = x.clone();
        let (o_re_alt, o_im_alt) =
            z_alt.log_base_prec_round_assign(base, prec_re, prec_im, rm_re, rm_im);
        for (z, o_re, o_im) in [
            x.log_base_prec_round_ref(base, prec_re, prec_im, rm_re, rm_im),
            x.log_base_prec_round(base, prec_re, prec_im, rm_re, rm_im),
            (z_alt, o_re_alt, o_im_alt),
        ] {
            assert!(z.is_valid());
            assert_eq!(z.to_string(), out);
            assert_eq!(o_re, o_re_out);
            assert_eq!(o_im, o_im_out);
        }
    };
    test(
        "0.33333333-2.7182818i",
        3,
        1,
        1,
        Floor,
        Ceiling,
        "0.50-1.0i",
        Less,
        Greater,
    );
    test(
        "0.33333333-2.7182818i",
        3,
        1,
        1,
        Ceiling,
        Floor,
        "1.0-2.0i",
        Greater,
        Less,
    );
    test(
        "0.33333333-2.7182818i",
        3,
        1,
        1,
        Down,
        Up,
        "0.50-2.0i",
        Less,
        Less,
    );
    test(
        "0.33333333-2.7182818i",
        3,
        1,
        1,
        Up,
        Down,
        "1.0-1.0i",
        Greater,
        Greater,
    );
    test(
        "0.33333333-2.7182818i",
        3,
        1,
        1,
        Nearest,
        Nearest,
        "1.0-1.0i",
        Greater,
        Greater,
    );
    test(
        "0.33333333-2.7182818i",
        3,
        1,
        100,
        Floor,
        Ceiling,
        "0.50-1.3187354907051701477853281934798i",
        Less,
        Greater,
    );
    test(
        "0.33333333-2.7182818i",
        3,
        1,
        100,
        Ceiling,
        Floor,
        "1.0-1.318735490705170147785328193481i",
        Greater,
        Less,
    );
    test(
        "0.33333333-2.7182818i",
        3,
        1,
        100,
        Down,
        Up,
        "0.50-1.318735490705170147785328193481i",
        Less,
        Less,
    );
    test(
        "0.33333333-2.7182818i",
        3,
        1,
        100,
        Up,
        Down,
        "1.0-1.3187354907051701477853281934798i",
        Greater,
        Greater,
    );
    test(
        "0.33333333-2.7182818i",
        3,
        1,
        100,
        Nearest,
        Nearest,
        "1.0-1.3187354907051701477853281934798i",
        Greater,
        Greater,
    );
    test(
        "0.33333333-2.7182818i",
        3,
        100,
        1,
        Floor,
        Ceiling,
        "0.9170320224327070222948406434158-1.0i",
        Less,
        Greater,
    );
    test(
        "0.33333333-2.7182818i",
        3,
        100,
        1,
        Ceiling,
        Floor,
        "0.91703202243270702229484064341656-2.0i",
        Greater,
        Less,
    );
    test(
        "0.33333333-2.7182818i",
        3,
        100,
        1,
        Down,
        Up,
        "0.9170320224327070222948406434158-2.0i",
        Less,
        Less,
    );
    test(
        "0.33333333-2.7182818i",
        3,
        100,
        1,
        Up,
        Down,
        "0.91703202243270702229484064341656-1.0i",
        Greater,
        Greater,
    );
    test(
        "0.33333333-2.7182818i",
        3,
        100,
        1,
        Nearest,
        Nearest,
        "0.9170320224327070222948406434158-1.0i",
        Less,
        Greater,
    );
    test(
        "0.33333333-2.7182818i",
        3,
        20,
        53,
        Floor,
        Ceiling,
        "0.91703129-1.3187354907051700i",
        Less,
        Greater,
    );
    test(
        "0.33333333-2.7182818i",
        3,
        20,
        53,
        Ceiling,
        Floor,
        "0.9170322-1.3187354907051703i",
        Greater,
        Less,
    );
    test(
        "0.33333333-2.7182818i",
        3,
        20,
        53,
        Down,
        Up,
        "0.91703129-1.3187354907051703i",
        Less,
        Less,
    );
    test(
        "0.33333333-2.7182818i",
        3,
        20,
        53,
        Up,
        Down,
        "0.9170322-1.3187354907051700i",
        Greater,
        Greater,
    );
    test(
        "0.33333333-2.7182818i",
        3,
        20,
        53,
        Nearest,
        Nearest,
        "0.9170322-1.3187354907051700i",
        Greater,
        Greater,
    );
    test("NaN", 3, 10, 5, Nearest, Floor, "NaN+NaN*i", Equal, Equal);
    test(
        "NaN-0.0i",
        3,
        10,
        5,
        Nearest,
        Floor,
        "NaN+NaN*i",
        Equal,
        Equal,
    );
    test(
        "NaN+NaN*i",
        3,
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
        3,
        10,
        5,
        Nearest,
        Floor,
        "NaN+NaN*i",
        Equal,
        Equal,
    );
    test(
        "NaN+1.0i",
        3,
        10,
        5,
        Nearest,
        Floor,
        "NaN+NaN*i",
        Equal,
        Equal,
    );
    test(
        "1.0+Infinity*i",
        3,
        10,
        5,
        Nearest,
        Floor,
        "Infinity+1.38i",
        Equal,
        Less,
    );
    test(
        "NaN-Infinity*i",
        3,
        10,
        5,
        Nearest,
        Floor,
        "Infinity+NaN*i",
        Equal,
        Equal,
    );
    test(
        "Infinity", 3, 10, 5, Nearest, Floor, "Infinity", Equal, Equal,
    );
    test(
        "Infinity-0.0i",
        3,
        10,
        5,
        Nearest,
        Floor,
        "Infinity",
        Equal,
        Equal,
    );
    test(
        "Infinity-2.0i",
        3,
        10,
        5,
        Nearest,
        Floor,
        "Infinity",
        Equal,
        Equal,
    );
    test(
        "Infinity+Infinity*i",
        3,
        10,
        5,
        Nearest,
        Floor,
        "Infinity+0.688i",
        Equal,
        Less,
    );
    test(
        "Infinity+NaN*i",
        3,
        10,
        5,
        Nearest,
        Floor,
        "Infinity+NaN*i",
        Equal,
        Equal,
    );
    test(
        "-Infinity",
        3,
        10,
        5,
        Nearest,
        Floor,
        "Infinity+2.75i",
        Equal,
        Less,
    );
    test(
        "-Infinity-0.0i",
        3,
        10,
        5,
        Nearest,
        Floor,
        "Infinity+2.75i",
        Equal,
        Less,
    );
    test(
        "-Infinity+1.0i",
        3,
        10,
        5,
        Nearest,
        Floor,
        "Infinity+2.75i",
        Equal,
        Less,
    );
    test(
        "-Infinity-Infinity*i",
        3,
        10,
        5,
        Nearest,
        Floor,
        "Infinity-2.25i",
        Equal,
        Less,
    );
    test("0.0", 3, 10, 5, Nearest, Floor, "-Infinity", Equal, Equal);
    test("-0.0", 3, 10, 5, Nearest, Floor, "-Infinity", Equal, Equal);
    test("-0.0i", 3, 10, 5, Nearest, Floor, "-Infinity", Equal, Equal);
    test(
        "-0.0-0.0i",
        3,
        10,
        5,
        Nearest,
        Floor,
        "-Infinity",
        Equal,
        Equal,
    );
    test("1.0", 3, 10, 5, Nearest, Floor, "0.0", Equal, Equal);
    test("1.0-0.0i", 3, 10, 5, Nearest, Floor, "0.0", Equal, Equal);
    test("-1.0", 3, 10, 5, Nearest, Floor, "2.75i", Equal, Less);
    test("-1.0-0.0i", 3, 10, 5, Nearest, Floor, "2.75i", Equal, Less);
    test("1.0i", 3, 10, 5, Nearest, Floor, "1.38i", Equal, Less);
    test("-1.0i", 3, 10, 5, Nearest, Floor, "-1.44i", Equal, Less);
    test(
        "-1.0+1.0i",
        3,
        10,
        5,
        Nearest,
        Floor,
        "0.3154+2.12i",
        Less,
        Less,
    );
    test(
        "-1.0-1.0i",
        3,
        10,
        5,
        Nearest,
        Floor,
        "0.3154-2.25i",
        Less,
        Less,
    );
    test("-2.0", 3, 10, 5, Nearest, Floor, "0.6309+2.75i", Less, Less);
    test(
        "-2.0-0.0i",
        3,
        10,
        5,
        Nearest,
        Floor,
        "0.6309+2.75i",
        Less,
        Less,
    );
    test(
        "-3.0-0.0i",
        3,
        10,
        5,
        Nearest,
        Floor,
        "1.0+2.75i",
        Equal,
        Less,
    );
    test(
        "-2.0+1.0i",
        3,
        10,
        5,
        Nearest,
        Floor,
        "0.7324+2.38i",
        Less,
        Less,
    );
    test("2.0", 3, 10, 5, Nearest, Floor, "0.6309", Less, Equal);
    test(
        "0.5-0.5i",
        3,
        10,
        5,
        Nearest,
        Floor,
        "-0.3154-0.719i",
        Greater,
        Less,
    );
    test(
        "1.0e30-1.0i",
        3,
        10,
        5,
        Nearest,
        Floor,
        "62.88-9.37e-31i",
        Less,
        Less,
    );
    test(
        "1.0e-30-1.0e-30i",
        3,
        10,
        5,
        Nearest,
        Floor,
        "-62.562-0.719i",
        Greater,
        Less,
    );
    test(
        "-0.5",
        3,
        10,
        5,
        Nearest,
        Floor,
        "-0.6309+2.75i",
        Greater,
        Less,
    );
    test(
        "3.0+4.0i",
        3,
        10,
        5,
        Nearest,
        Floor,
        "1.465+0.844i",
        Less,
        Less,
    );
    test(
        "0.6+0.8i",
        3,
        10,
        5,
        Nearest,
        Floor,
        "0.022552+0.812i",
        Greater,
        Less,
    );
    test(
        "-0.4+0.8i",
        3,
        10,
        5,
        Nearest,
        Floor,
        "-0.08740+1.81i",
        Greater,
        Less,
    );
    test("9.0", 3, 10, 5, Nearest, Floor, "2.0", Equal, Equal);
    test("-3.0i", 3, 10, 5, Nearest, Floor, "1.0-1.44i", Equal, Less);
    test("81.0", 3, 10, 5, Nearest, Floor, "4.0", Equal, Equal);
    test("-27.0", 3, 10, 5, Nearest, Floor, "3.0+2.75i", Equal, Less);
    test(
        "0.33333333-2.7182818i",
        2,
        10,
        5,
        Nearest,
        Floor,
        "1.453-2.12i",
        Less,
        Less,
    );
    test("9.0", 2, 10, 5, Nearest, Floor, "3.172", Greater, Equal);
    test("5.0", 2, 10, 5, Nearest, Floor, "2.320", Less, Equal);
    test(
        "0.33333333-2.7182818i",
        4,
        10,
        5,
        Nearest,
        Floor,
        "0.7266-1.06i",
        Less,
        Less,
    );
    test("9.0", 4, 10, 5, Nearest, Floor, "1.586", Greater, Equal);
    test("5.0", 4, 10, 5, Nearest, Floor, "1.160", Less, Equal);
    test(
        "0.33333333-2.7182818i",
        5,
        10,
        5,
        Nearest,
        Floor,
        "0.62598-0.906i",
        Greater,
        Less,
    );
    test("9.0", 5, 10, 5, Nearest, Floor, "1.3652", Greater, Equal);
    test("5.0", 5, 10, 5, Nearest, Floor, "1.0", Equal, Equal);
    test(
        "0.33333333-2.7182818i",
        10,
        10,
        5,
        Nearest,
        Floor,
        "0.44-0.656i",
        Less,
        Less,
    );
    test("9.0", 10, 10, 5, Nearest, Floor, "0.95410", Less, Equal);
    test("5.0", 10, 10, 5, Nearest, Floor, "0.6992", Greater, Equal);
    test(
        "Infinity", 10, 10, 5, Nearest, Floor, "Infinity", Equal, Equal,
    );
    test("0.0", 10, 10, 5, Nearest, Floor, "-Infinity", Equal, Equal);
    test(
        "-0.0-0.0i",
        10,
        10,
        5,
        Nearest,
        Floor,
        "-Infinity",
        Equal,
        Equal,
    );
    test("-1.0", 10, 10, 5, Nearest, Floor, "1.31i", Equal, Less);
    test(
        "0.33333333-2.7182818i",
        25,
        10,
        5,
        Nearest,
        Floor,
        "0.31299-0.453i",
        Greater,
        Less,
    );
    test("9.0", 25, 10, 5, Nearest, Floor, "0.68262", Greater, Equal);
    test("5.0", 25, 10, 5, Nearest, Floor, "0.50", Equal, Equal);
    test(
        "0.33333333-2.7182818i",
        1000,
        10,
        5,
        Nearest,
        Floor,
        "0.14575-0.211i",
        Less,
        Less,
    );
    test("9.0", 1000, 10, 5, Nearest, Floor, "0.31787", Less, Equal);
    test("5.0", 1000, 10, 5, Nearest, Floor, "0.2329", Less, Equal);
    test(
        "0.33333333-2.7182818i",
        18446744073709551615,
        10,
        5,
        Nearest,
        Floor,
        "0.02271-0.0332i",
        Less,
        Less,
    );
    test(
        "9.0",
        18446744073709551615,
        10,
        5,
        Nearest,
        Floor,
        "0.04956",
        Greater,
        Equal,
    );
    test(
        "5.0",
        18446744073709551615,
        10,
        5,
        Nearest,
        Floor,
        "0.03625",
        Less,
        Equal,
    );
    test("1.0", 3, 1, 1, Exact, Exact, "0.0", Equal, Equal);
    test("0.0", 3, 1, 1, Exact, Exact, "-Infinity", Equal, Equal);
    test("Infinity", 3, 1, 1, Exact, Exact, "Infinity", Equal, Equal);
    test("NaN", 3, 1, 1, Exact, Exact, "NaN+NaN*i", Equal, Equal);
    test("9.0", 3, 2, 1, Exact, Exact, "2.0", Equal, Equal);
}

#[test]
fn test_log_base_prec() {
    let test = |s,
                base: u64,
                prec_re: u64,
                prec_im: u64,
                out: &str,
                o_re_out: Ordering,
                o_im_out: Ordering| {
        let x = ComplexBigExponentFloat::from_str(s).unwrap();
        let mut z_alt = x.clone();
        let (o_re_alt, o_im_alt) = z_alt.log_base_prec_assign(base, prec_re, prec_im);
        for (z, o_re, o_im) in [
            x.log_base_prec_ref(base, prec_re, prec_im),
            x.log_base_prec(base, prec_re, prec_im),
            (z_alt, o_re_alt, o_im_alt),
        ] {
            assert!(z.is_valid());
            assert_eq!(z.to_string(), out);
            assert_eq!(o_re, o_re_out);
            assert_eq!(o_im, o_im_out);
        }
    };
    test(
        "0.33333333-2.7182818i",
        3,
        1,
        1,
        "1.0-1.0i",
        Greater,
        Greater,
    );
    test(
        "0.33333333-2.7182818i",
        3,
        1,
        100,
        "1.0-1.3187354907051701477853281934798i",
        Greater,
        Greater,
    );
    test(
        "0.33333333-2.7182818i",
        3,
        100,
        1,
        "0.9170320224327070222948406434158-1.0i",
        Less,
        Greater,
    );
    test(
        "0.33333333-2.7182818i",
        3,
        20,
        53,
        "0.9170322-1.3187354907051700i",
        Greater,
        Greater,
    );
    test("NaN", 3, 10, 5, "NaN+NaN*i", Equal, Equal);
    test("NaN-0.0i", 3, 10, 5, "NaN+NaN*i", Equal, Equal);
    test("NaN+NaN*i", 3, 10, 5, "NaN+NaN*i", Equal, Equal);
    test("1.0+NaN*i", 3, 10, 5, "NaN+NaN*i", Equal, Equal);
    test("NaN+1.0i", 3, 10, 5, "NaN+NaN*i", Equal, Equal);
    test("1.0+Infinity*i", 3, 10, 5, "Infinity+1.44i", Equal, Greater);
    test("NaN-Infinity*i", 3, 10, 5, "Infinity+NaN*i", Equal, Equal);
    test("Infinity", 3, 10, 5, "Infinity", Equal, Equal);
    test("Infinity-0.0i", 3, 10, 5, "Infinity", Equal, Equal);
    test("Infinity-2.0i", 3, 10, 5, "Infinity", Equal, Equal);
    test(
        "Infinity+Infinity*i",
        3,
        10,
        5,
        "Infinity+0.719i",
        Equal,
        Greater,
    );
    test("Infinity+NaN*i", 3, 10, 5, "Infinity+NaN*i", Equal, Equal);
    test("-Infinity", 3, 10, 5, "Infinity+2.88i", Equal, Greater);
    test("-Infinity-0.0i", 3, 10, 5, "Infinity+2.88i", Equal, Greater);
    test("-Infinity+1.0i", 3, 10, 5, "Infinity+2.88i", Equal, Greater);
    test(
        "-Infinity-Infinity*i",
        3,
        10,
        5,
        "Infinity-2.12i",
        Equal,
        Greater,
    );
    test("0.0", 3, 10, 5, "-Infinity", Equal, Equal);
    test("-0.0", 3, 10, 5, "-Infinity", Equal, Equal);
    test("-0.0i", 3, 10, 5, "-Infinity", Equal, Equal);
    test("-0.0-0.0i", 3, 10, 5, "-Infinity", Equal, Equal);
    test("1.0", 3, 10, 5, "0.0", Equal, Equal);
    test("1.0-0.0i", 3, 10, 5, "0.0", Equal, Equal);
    test("-1.0", 3, 10, 5, "2.88i", Equal, Greater);
    test("-1.0-0.0i", 3, 10, 5, "2.88i", Equal, Greater);
    test("1.0i", 3, 10, 5, "1.44i", Equal, Greater);
    test("-1.0i", 3, 10, 5, "-1.44i", Equal, Less);
    test("-1.0+1.0i", 3, 10, 5, "0.3154+2.12i", Less, Less);
    test("-1.0-1.0i", 3, 10, 5, "0.3154-2.12i", Less, Greater);
    test("-2.0", 3, 10, 5, "0.6309+2.88i", Less, Greater);
    test("-2.0-0.0i", 3, 10, 5, "0.6309+2.88i", Less, Greater);
    test("-3.0-0.0i", 3, 10, 5, "1.0+2.88i", Equal, Greater);
    test("-2.0+1.0i", 3, 10, 5, "0.7324+2.5i", Less, Greater);
    test("2.0", 3, 10, 5, "0.6309", Less, Equal);
    test("0.5-0.5i", 3, 10, 5, "-0.3154-0.719i", Greater, Less);
    test("1.0e30-1.0i", 3, 10, 5, "62.88-8.87e-31i", Less, Greater);
    test(
        "1.0e-30-1.0e-30i",
        3,
        10,
        5,
        "-62.562-0.719i",
        Greater,
        Less,
    );
    test("-0.5", 3, 10, 5, "-0.6309+2.88i", Greater, Greater);
    test("3.0+4.0i", 3, 10, 5, "1.465+0.844i", Less, Less);
    test("0.6+0.8i", 3, 10, 5, "0.022552+0.844i", Greater, Greater);
    test("-0.4+0.8i", 3, 10, 5, "-0.08740+1.88i", Greater, Greater);
    test("9.0", 3, 10, 5, "2.0", Equal, Equal);
    test("-3.0i", 3, 10, 5, "1.0-1.44i", Equal, Less);
    test("81.0", 3, 10, 5, "4.0", Equal, Equal);
    test("-27.0", 3, 10, 5, "3.0+2.88i", Equal, Greater);
    test("0.33333333-2.7182818i", 2, 10, 5, "1.453-2.12i", Less, Less);
    test("9.0", 2, 10, 5, "3.172", Greater, Equal);
    test("5.0", 2, 10, 5, "2.320", Less, Equal);
    test(
        "0.33333333-2.7182818i",
        4,
        10,
        5,
        "0.7266-1.06i",
        Less,
        Less,
    );
    test("9.0", 4, 10, 5, "1.586", Greater, Equal);
    test("5.0", 4, 10, 5, "1.160", Less, Equal);
    test(
        "0.33333333-2.7182818i",
        5,
        10,
        5,
        "0.62598-0.906i",
        Greater,
        Less,
    );
    test("9.0", 5, 10, 5, "1.3652", Greater, Equal);
    test("5.0", 5, 10, 5, "1.0", Equal, Equal);
    test(
        "0.33333333-2.7182818i",
        10,
        10,
        5,
        "0.44-0.62i",
        Less,
        Greater,
    );
    test("9.0", 10, 10, 5, "0.95410", Less, Equal);
    test("5.0", 10, 10, 5, "0.6992", Greater, Equal);
    test("Infinity", 10, 10, 5, "Infinity", Equal, Equal);
    test("0.0", 10, 10, 5, "-Infinity", Equal, Equal);
    test("-0.0-0.0i", 10, 10, 5, "-Infinity", Equal, Equal);
    test("-1.0", 10, 10, 5, "1.38i", Equal, Greater);
    test(
        "0.33333333-2.7182818i",
        25,
        10,
        5,
        "0.31299-0.453i",
        Greater,
        Less,
    );
    test("9.0", 25, 10, 5, "0.68262", Greater, Equal);
    test("5.0", 25, 10, 5, "0.50", Equal, Equal);
    test(
        "0.33333333-2.7182818i",
        1000,
        10,
        5,
        "0.14575-0.211i",
        Less,
        Less,
    );
    test("9.0", 1000, 10, 5, "0.31787", Less, Equal);
    test("5.0", 1000, 10, 5, "0.2329", Less, Equal);
    test(
        "0.33333333-2.7182818i",
        18446744073709551615,
        10,
        5,
        "0.02271-0.0332i",
        Less,
        Less,
    );
    test(
        "9.0",
        18446744073709551615,
        10,
        5,
        "0.04956",
        Greater,
        Equal,
    );
    test("5.0", 18446744073709551615, 10, 5, "0.03625", Less, Equal);
}

#[test]
#[should_panic]
fn log_base_prec_round_fail_1() {
    let x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.log_base_prec_round(3, 0, 10, Floor, Floor);
}

#[test]
#[should_panic]
fn log_base_prec_round_ref_fail_1() {
    let x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.log_base_prec_round_ref(3, 0, 10, Floor, Floor);
}

#[test]
#[should_panic]
fn log_base_prec_round_assign_fail_1() {
    let mut x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.log_base_prec_round_assign(3, 0, 10, Floor, Floor);
}

#[test]
#[should_panic]
fn log_base_prec_round_fail_2() {
    let x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.log_base_prec_round(3, 10, 0, Floor, Floor);
}

#[test]
#[should_panic]
fn log_base_prec_round_ref_fail_2() {
    let x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.log_base_prec_round_ref(3, 10, 0, Floor, Floor);
}

#[test]
#[should_panic]
fn log_base_prec_round_assign_fail_2() {
    let mut x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.log_base_prec_round_assign(3, 10, 0, Floor, Floor);
}

#[test]
#[should_panic]
fn log_base_prec_round_fail_3() {
    let x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.log_base_prec_round(3, 5, 5, Exact, Floor);
}

#[test]
#[should_panic]
fn log_base_prec_round_ref_fail_3() {
    let x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.log_base_prec_round_ref(3, 5, 5, Exact, Floor);
}

#[test]
#[should_panic]
fn log_base_prec_round_assign_fail_3() {
    let mut x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.log_base_prec_round_assign(3, 5, 5, Exact, Floor);
}

#[test]
#[should_panic]
fn log_base_prec_round_fail_4() {
    let x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.log_base_prec_round(3, 5, 5, Floor, Exact);
}

#[test]
#[should_panic]
fn log_base_prec_round_ref_fail_4() {
    let x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.log_base_prec_round_ref(3, 5, 5, Floor, Exact);
}

#[test]
#[should_panic]
fn log_base_prec_round_assign_fail_4() {
    let mut x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.log_base_prec_round_assign(3, 5, 5, Floor, Exact);
}

#[test]
#[should_panic]
fn log_base_prec_fail_1() {
    let x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.log_base_prec(3, 0, 10);
}

#[test]
#[should_panic]
fn log_base_prec_ref_fail_1() {
    let x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.log_base_prec_ref(3, 0, 10);
}

#[test]
#[should_panic]
fn log_base_prec_assign_fail_1() {
    let mut x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.log_base_prec_assign(3, 0, 10);
}

#[test]
#[should_panic]
fn log_base_prec_fail_2() {
    let x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.log_base_prec(3, 10, 0);
}

#[test]
#[should_panic]
fn log_base_prec_ref_fail_2() {
    let x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.log_base_prec_ref(3, 10, 0);
}

#[test]
#[should_panic]
fn log_base_prec_assign_fail_2() {
    let mut x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.log_base_prec_assign(3, 10, 0);
}

#[test]
#[should_panic]
fn log_base_prec_round_fail_5() {
    let x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.log_base_prec_round(0, 10, 10, Floor, Floor);
}

#[test]
#[should_panic]
fn log_base_prec_round_ref_fail_5() {
    let x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.log_base_prec_round_ref(0, 10, 10, Floor, Floor);
}

#[test]
#[should_panic]
fn log_base_prec_round_assign_fail_5() {
    let mut x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.log_base_prec_round_assign(0, 10, 10, Floor, Floor);
}

#[test]
#[should_panic]
fn log_base_prec_fail_3() {
    let x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.log_base_prec(0, 10, 10);
}

#[test]
#[should_panic]
fn log_base_prec_ref_fail_3() {
    let x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.log_base_prec_ref(0, 10, 10);
}

#[test]
#[should_panic]
fn log_base_prec_assign_fail_3() {
    let mut x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.log_base_prec_assign(0, 10, 10);
}

#[test]
#[should_panic]
fn log_base_prec_round_fail_6() {
    let x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.log_base_prec_round(1, 10, 10, Floor, Floor);
}

#[test]
#[should_panic]
fn log_base_prec_round_ref_fail_6() {
    let x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.log_base_prec_round_ref(1, 10, 10, Floor, Floor);
}

#[test]
#[should_panic]
fn log_base_prec_round_assign_fail_6() {
    let mut x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.log_base_prec_round_assign(1, 10, 10, Floor, Floor);
}

#[test]
#[should_panic]
fn log_base_prec_fail_4() {
    let x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.log_base_prec(1, 10, 10);
}

#[test]
#[should_panic]
fn log_base_prec_ref_fail_4() {
    let x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.log_base_prec_ref(1, 10, 10);
}

#[test]
#[should_panic]
fn log_base_prec_assign_fail_4() {
    let mut x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.log_base_prec_assign(1, 10, 10);
}

#[allow(clippy::needless_pass_by_value)]
fn log_base_prec_round_helper(
    (x, base, prec_re, prec_im, rm_re, rm_im): (
        ComplexBigExponentFloat,
        u64,
        u64,
        u64,
        RoundingMode,
        RoundingMode,
    ),
) {
    let (z, o_re, o_im) = x.log_base_prec_round_ref(base, prec_re, prec_im, rm_re, rm_im);
    assert!(z.is_valid());
    let (z_alt, o_re_alt, o_im_alt) = x
        .clone()
        .log_base_prec_round(base, prec_re, prec_im, rm_re, rm_im);
    assert_eq!(
        ComparableComplexBigExponentFloatRef(&z_alt),
        ComparableComplexBigExponentFloatRef(&z)
    );
    assert_eq!(o_re_alt, o_re);
    assert_eq!(o_im_alt, o_im);
    let mut z_alt = x.clone();
    let (o_re_alt, o_im_alt) =
        z_alt.log_base_prec_round_assign(base, prec_re, prec_im, rm_re, rm_im);
    assert_eq!(
        ComparableComplexBigExponentFloatRef(&z_alt),
        ComparableComplexBigExponentFloatRef(&z)
    );
    assert_eq!(o_re_alt, o_re);
    assert_eq!(o_im_alt, o_im);
    // - the result for the conjugate is the conjugate of the result
    if x.imaginary != 0u32 && !x.imaginary.is_nan() {
        let (z_alt, o_re_alt, o_im_alt) = (&x)
            .conjugate()
            .log_base_prec_round(base, prec_re, prec_im, rm_re, -rm_im);
        assert_eq!(
            ComparableComplexBigExponentFloatRef(&z_alt),
            ComparableComplexBigExponentFloatRef(&(&z).conjugate())
        );
        assert_eq!(o_re_alt, o_re);
        assert_eq!(o_im_alt, o_im.reverse());
    }
    // - agrees with `log_base_power_of_2`, if the base is a power of 2
    if base.is_power_of_2() {
        let (z_alt, o_re_alt, o_im_alt) = x.log_base_power_of_2_prec_round_ref(
            i64::from(base.trailing_zeros()),
            prec_re,
            prec_im,
            rm_re,
            rm_im,
        );
        assert_eq!(
            ComparableComplexBigExponentFloatRef(&z_alt),
            ComparableComplexBigExponentFloatRef(&z)
        );
        assert_eq!(o_re_alt, o_re);
        assert_eq!(o_im_alt, o_im);
    }
    // - agrees with the logarithm of a `BigExponentFloat`, if the input is real and has a real
    //   logarithm
    if x.imaginary == 0u32 && x.real > 0u32 {
        let (real, o) = x.real.log_base_prec_round_ref(base, prec_re, rm_re);
        assert_eq!(
            ComparableBigExponentFloatRef(&z.real),
            ComparableBigExponentFloatRef(&real)
        );
        assert_eq!(o_re, o);
        assert_eq!(z.imaginary, 0u32);
    }
    if x.real.is_finite()
        && x.imaginary.is_finite()
        && big_exponent_float_exponent_is_small(&x.real)
        && big_exponent_float_exponent_is_small(&x.imaginary)
    {
        // - agrees with the function of a `GaussianRational`, except for the signs of zeros
        let q = GaussianRational::try_from(&x).unwrap();
        {
            let (z_alt, o_re_alt, o_im_alt) =
                ComplexBigExponentFloat::log_base_gaussian_rational_prec_round(
                    q, base, prec_re, prec_im, rm_re, rm_im,
                );
            assert_eq!(z_alt, z);
            assert_eq!(o_re_alt, o_re);
            assert_eq!(o_im_alt, o_im);
        }
    }
}

#[test]
fn log_base_prec_round_properties() {
    complex_big_exponent_float_base_part_precs_and_rms_gen_var_1()
        .test_properties(log_base_prec_round_helper);
}

#[allow(clippy::needless_pass_by_value)]
fn log_base_prec_helper((x, base, prec_re, prec_im): (ComplexBigExponentFloat, u64, u64, u64)) {
    let (z, o_re, o_im) = x.log_base_prec_ref(base, prec_re, prec_im);
    assert!(z.is_valid());
    let (z_alt, o_re_alt, o_im_alt) = x.clone().log_base_prec(base, prec_re, prec_im);
    assert_eq!(
        ComparableComplexBigExponentFloatRef(&z_alt),
        ComparableComplexBigExponentFloatRef(&z)
    );
    assert_eq!(o_re_alt, o_re);
    assert_eq!(o_im_alt, o_im);
    let mut z_alt = x.clone();
    let (o_re_alt, o_im_alt) = z_alt.log_base_prec_assign(base, prec_re, prec_im);
    assert_eq!(
        ComparableComplexBigExponentFloatRef(&z_alt),
        ComparableComplexBigExponentFloatRef(&z)
    );
    assert_eq!(o_re_alt, o_re);
    assert_eq!(o_im_alt, o_im);
    let (z_alt, o_re_alt, o_im_alt) =
        x.log_base_prec_round_ref(base, prec_re, prec_im, Nearest, Nearest);
    assert_eq!(
        ComparableComplexBigExponentFloatRef(&z_alt),
        ComparableComplexBigExponentFloatRef(&z)
    );
    assert_eq!(o_re_alt, o_re);
    assert_eq!(o_im_alt, o_im);
    // - the result for the conjugate is the conjugate of the result
    if x.imaginary != 0u32 && !x.imaginary.is_nan() {
        let (z_alt, o_re_alt, o_im_alt) = (&x).conjugate().log_base_prec(base, prec_re, prec_im);
        assert_eq!(
            ComparableComplexBigExponentFloatRef(&z_alt),
            ComparableComplexBigExponentFloatRef(&(&z).conjugate())
        );
        assert_eq!(o_re_alt, o_re);
        assert_eq!(o_im_alt, o_im.reverse());
    }
}

#[test]
fn log_base_prec_properties() {
    complex_big_exponent_float_base_part_precs_gen().test_properties(log_base_prec_helper);
}

// Inputs for which the result is rational or extremely close to a number with few bits, and other
// values that need care.
#[test]
fn log_base_extreme() {
    let test = |s, rm_re, rm_im, out: &str, o_re_out: Ordering, o_im_out: Ordering| {
        let x = ComplexBigExponentFloat::from_string_base(16, s).unwrap();
        let (z, o_re, o_im) = x.log_base_prec_round(3, 5, 10, rm_re, rm_im);
        assert!(z.is_valid());
        assert_eq!(z.to_string_base(16), out);
        assert_eq!(o_re, o_re_out);
        assert_eq!(o_im, o_im_out);
    };
    test(
        "9.0+1.0E-10000000000000000000000i",
        Floor,
        Ceiling,
        "2.0+1.9e8E-10000000000000000000001i",
        Less,
        Greater,
    );
    test(
        "9.0+1.0E-10000000000000000000000i",
        Ceiling,
        Floor,
        "2.2+1.9eE-10000000000000000000001i",
        Greater,
        Less,
    );
    test(
        "9.0+1.0E-10000000000000000000000i",
        Down,
        Up,
        "2.0+1.9e8E-10000000000000000000001i",
        Less,
        Greater,
    );
    test(
        "9.0+1.0E-10000000000000000000000i",
        Up,
        Down,
        "2.2+1.9eE-10000000000000000000001i",
        Greater,
        Less,
    );
    test(
        "9.0+1.0E-10000000000000000000000i",
        Nearest,
        Nearest,
        "2.0+1.9e8E-10000000000000000000001i",
        Less,
        Greater,
    );
    test(
        "1.0E-10000000000000000000000-9.0i",
        Floor,
        Ceiling,
        "2.0-1.6ei",
        Less,
        Greater,
    );
    test(
        "1.0E-10000000000000000000000-9.0i",
        Ceiling,
        Floor,
        "2.2-1.6e8i",
        Greater,
        Less,
    );
    test(
        "1.0E-10000000000000000000000-9.0i",
        Down,
        Up,
        "2.0-1.6e8i",
        Less,
        Less,
    );
    test(
        "1.0E-10000000000000000000000-9.0i",
        Up,
        Down,
        "2.2-1.6ei",
        Greater,
        Greater,
    );
    test(
        "1.0E-10000000000000000000000-9.0i",
        Nearest,
        Nearest,
        "2.0-1.6ei",
        Less,
        Greater,
    );
    test(
        "a.0+1.0E-10000000000000000000000i",
        Floor,
        Ceiling,
        "2.0+1.75E-10000000000000000000001i",
        Less,
        Greater,
    );
    test(
        "a.0+1.0E-10000000000000000000000i",
        Ceiling,
        Floor,
        "2.2+1.748E-10000000000000000000001i",
        Greater,
        Less,
    );
    test(
        "a.0+1.0E-10000000000000000000000i",
        Down,
        Up,
        "2.0+1.75E-10000000000000000000001i",
        Less,
        Greater,
    );
    test(
        "a.0+1.0E-10000000000000000000000i",
        Up,
        Down,
        "2.2+1.748E-10000000000000000000001i",
        Greater,
        Less,
    );
    test(
        "a.0+1.0E-10000000000000000000000i",
        Nearest,
        Nearest,
        "2.2+1.75E-10000000000000000000001i",
        Greater,
        Greater,
    );
    test(
        "1.0+1.0E-10000000000000000000000i",
        Floor,
        Ceiling,
        "7.4E-20000000000000000000001+e.94E-10000000000000000000001i",
        Less,
        Greater,
    );
    test(
        "1.0+1.0E-10000000000000000000000i",
        Ceiling,
        Floor,
        "7.8E-20000000000000000000001+e.9E-10000000000000000000001i",
        Greater,
        Less,
    );
    test(
        "1.0+1.0E-10000000000000000000000i",
        Down,
        Up,
        "7.4E-20000000000000000000001+e.94E-10000000000000000000001i",
        Less,
        Greater,
    );
    test(
        "1.0+1.0E-10000000000000000000000i",
        Up,
        Down,
        "7.8E-20000000000000000000001+e.9E-10000000000000000000001i",
        Greater,
        Less,
    );
    test(
        "1.0+1.0E-10000000000000000000000i",
        Nearest,
        Nearest,
        "7.4E-20000000000000000000001+e.9E-10000000000000000000001i",
        Less,
        Less,
    );
    test(
        "1.0E-10000000000000000000000+1.0i",
        Floor,
        Ceiling,
        "7.4E-20000000000000000000001+1.6e8i",
        Less,
        Greater,
    );
    test(
        "1.0E-10000000000000000000000+1.0i",
        Ceiling,
        Floor,
        "7.8E-20000000000000000000001+1.6ei",
        Greater,
        Less,
    );
    test(
        "1.0E-10000000000000000000000+1.0i",
        Down,
        Up,
        "7.4E-20000000000000000000001+1.6e8i",
        Less,
        Greater,
    );
    test(
        "1.0E-10000000000000000000000+1.0i",
        Up,
        Down,
        "7.8E-20000000000000000000001+1.6ei",
        Greater,
        Less,
    );
    test(
        "1.0E-10000000000000000000000+1.0i",
        Nearest,
        Nearest,
        "7.4E-20000000000000000000001+1.6ei",
        Less,
        Less,
    );
    test(
        "1.0E-10000000000000000000000+1.0E-10000000000000000000000i",
        Floor,
        Ceiling,
        "-5.8E+18+0.b74i",
        Less,
        Greater,
    );
    test(
        "1.0E-10000000000000000000000+1.0E-10000000000000000000000i",
        Ceiling,
        Floor,
        "-5.4E+18+0.b7i",
        Greater,
        Less,
    );
    test(
        "1.0E-10000000000000000000000+1.0E-10000000000000000000000i",
        Down,
        Up,
        "-5.4E+18+0.b74i",
        Greater,
        Greater,
    );
    test(
        "1.0E-10000000000000000000000+1.0E-10000000000000000000000i",
        Up,
        Down,
        "-5.8E+18+0.b7i",
        Less,
        Less,
    );
    test(
        "1.0E-10000000000000000000000+1.0E-10000000000000000000000i",
        Nearest,
        Nearest,
        "-5.4E+18+0.b7i",
        Greater,
        Less,
    );
    test(
        "1.0E-10000000000000000000000i",
        Floor,
        Ceiling,
        "-5.8E+18+1.6e8i",
        Less,
        Greater,
    );
    test(
        "1.0E-10000000000000000000000i",
        Ceiling,
        Floor,
        "-5.4E+18+1.6ei",
        Greater,
        Less,
    );
    test(
        "1.0E-10000000000000000000000i",
        Down,
        Up,
        "-5.4E+18+1.6e8i",
        Greater,
        Greater,
    );
    test(
        "1.0E-10000000000000000000000i",
        Up,
        Down,
        "-5.8E+18+1.6ei",
        Less,
        Less,
    );
    test(
        "1.0E-10000000000000000000000i",
        Nearest,
        Nearest,
        "-5.4E+18+1.6ei",
        Greater,
        Less,
    );
    test(
        "1.0E+10000000000000000000000+1.0i",
        Floor,
        Ceiling,
        "5.4E+18+e.94E-10000000000000000000001i",
        Less,
        Greater,
    );
    test(
        "1.0E+10000000000000000000000+1.0i",
        Ceiling,
        Floor,
        "5.8E+18+e.9E-10000000000000000000001i",
        Greater,
        Less,
    );
    test(
        "1.0E+10000000000000000000000+1.0i",
        Down,
        Up,
        "5.4E+18+e.94E-10000000000000000000001i",
        Less,
        Greater,
    );
    test(
        "1.0E+10000000000000000000000+1.0i",
        Up,
        Down,
        "5.8E+18+e.9E-10000000000000000000001i",
        Greater,
        Less,
    );
    test(
        "1.0E+10000000000000000000000+1.0i",
        Nearest,
        Nearest,
        "5.4E+18+e.9E-10000000000000000000001i",
        Less,
        Less,
    );
    test(
        "-8.0E-20000000000000000000001+1.0E-10000000000000000000000i",
        Floor,
        Ceiling,
        "-5.8E+18+1.6e8i",
        Less,
        Greater,
    );
    test(
        "-8.0E-20000000000000000000001+1.0E-10000000000000000000000i",
        Ceiling,
        Floor,
        "-5.4E+18+1.6ei",
        Greater,
        Less,
    );
    test(
        "-8.0E-20000000000000000000001+1.0E-10000000000000000000000i",
        Down,
        Up,
        "-5.4E+18+1.6e8i",
        Greater,
        Greater,
    );
    test(
        "-8.0E-20000000000000000000001+1.0E-10000000000000000000000i",
        Up,
        Down,
        "-5.8E+18+1.6ei",
        Less,
        Less,
    );
    test(
        "-8.0E-20000000000000000000001+1.0E-10000000000000000000000i",
        Nearest,
        Nearest,
        "-5.4E+18+1.6ei",
        Greater,
        Less,
    );
    test("3.0+1.0i", Floor, Ceiling, "1.0+0.4bi", Less, Greater);
    test("3.0+1.0i", Ceiling, Floor, "1.1+0.4aei", Greater, Less);
    test("3.0+1.0i", Down, Up, "1.0+0.4bi", Less, Greater);
    test("3.0+1.0i", Up, Down, "1.1+0.4aei", Greater, Less);
    test("3.0+1.0i", Nearest, Nearest, "1.1+0.4bi", Greater, Greater);
    test("2.0+1.0i", Floor, Ceiling, "0.b8+0.6c2i", Less, Greater);
    test("2.0+1.0i", Ceiling, Floor, "0.c+0.6ci", Greater, Less);
    test("2.0+1.0i", Down, Up, "0.b8+0.6c2i", Less, Greater);
    test("2.0+1.0i", Up, Down, "0.c+0.6ci", Greater, Less);
    test("2.0+1.0i", Nearest, Nearest, "0.b8+0.6ci", Less, Less);
}

// Inputs that reach each branch of the computation of the real part.
#[test]
fn log_base_branches() {
    let test = |s,
                base: u64,
                prec_re: u64,
                prec_im: u64,
                rm_re,
                rm_im,
                out: &str,
                o_re_out: Ordering,
                o_im_out: Ordering| {
        let x = ComplexBigExponentFloat::from_string_base(16, s).unwrap();
        let (z, o_re, o_im) = x.log_base_prec_round(base, prec_re, prec_im, rm_re, rm_im);
        assert!(z.is_valid());
        assert_eq!(z.to_string_base(16), out);
        assert_eq!(o_re, o_re_out);
        assert_eq!(o_im, o_im_out);
    };
    // - the first approximation of the real part is not decisive
    test(
        "8.0-1.0E-40i",
        18446744073709551615,
        2,
        3,
        Down,
        Up,
        "0.0c-c.0E-43i",
        Less,
        Less,
    );
    test(
        "2.0-1.0E-300i",
        18446744073709551615,
        2,
        3,
        Down,
        Down,
        "0.04-2.8E-302i",
        Less,
        Greater,
    );
    // - the rounded |w|^2 is a rational power of b, but its logarithm has too many bits
    test(
        "1.0E-300+2.0i",
        8,
        100,
        130,
        Up,
        Up,
        "0.55555555555555555555555558+0.c1617583ce947bd8d1089ac804987ab4i",
        Greater,
        Greater,
    );
    test(
        "10.0+1.0E-300i",
        8,
        2,
        3,
        Up,
        Ceiling,
        "1.8+8.0E-302i",
        Greater,
        Greater,
    );
    // - the real part is slightly greater than a number with few bits
    test("1.0E-40-3.0i", 3, 2, 3, Up, Up, "1.8-1.8i", Greater, Less);
    test("1.0E-40+8.0i", 4, 2, 3, Up, Down, "2.0+1.0i", Greater, Less);
}
