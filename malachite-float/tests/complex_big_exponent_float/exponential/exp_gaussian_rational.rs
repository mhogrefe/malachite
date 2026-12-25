// Copyright © 2026 Mikhail Hogrefe
//
// This file is part of Malachite.
//
// Malachite is free software: you can redistribute it and/or modify it under the terms of the GNU
// Lesser General Public License (LGPL) as published by the Free Software Foundation; either version
// 3 of the License, or (at your option) any later version. See <https://www.gnu.org/licenses/>.

use core::str::FromStr;
use malachite_base::num::arithmetic::traits::Conjugate;
use malachite_base::rounding_modes::RoundingMode::{self, *};
use malachite_float::complex_big_exponent_float::ComparableComplexBigExponentFloatRef;
use malachite_float::test_util::generators::{
    gaussian_rational_part_precs_and_rms_gen_var_4, gaussian_rational_part_precs_gen,
};
use malachite_float::{BigExponentFloat, ComplexBigExponentFloat};
use malachite_q::Rational;
use malachite_q::gaussian_rational::GaussianRational;
use std::cmp::Ordering::{self, *};

// Checks a part of the result by rounding a lower and an upper bound.
fn check_part(
    part: &BigExponentFloat,
    o: Ordering,
    (lower, o_lower): (BigExponentFloat, Ordering),
    (upper, o_upper): (BigExponentFloat, Ordering),
) {
    assert!(*part >= lower);
    assert!(*part <= upper);
    if lower == upper && o_lower == o_upper {
        assert_eq!(o, o_lower);
    }
}

// Bounds of e^a times a cosine or sine, rounded
fn bound(
    a: &Rational,
    trig: &dyn Fn(RoundingMode) -> BigExponentFloat,
    prec: u64,
    rm: RoundingMode,
    bound_rm: RoundingMode,
) -> (BigExponentFloat, Ordering) {
    let y = trig(bound_rm);
    let r = BigExponentFloat::exp_rational_prec_round_ref(
        a,
        prec + 100,
        if y < 0u32 { -bound_rm } else { bound_rm },
    )
    .0;
    (y * r).round_to_prec_round(prec, rm)
}

#[test]
fn test_exp_gaussian_rational_prec_round() {
    let test = |x: &str,
                prec_re: u64,
                prec_im: u64,
                rm_re,
                rm_im,
                out: &str,
                o_re_out: Ordering,
                o_im_out: Ordering| {
        let x = GaussianRational::from_str(x).unwrap();
        for (z, o_re, o_im) in [
            ComplexBigExponentFloat::exp_gaussian_rational_prec_round_ref(
                &x, prec_re, prec_im, rm_re, rm_im,
            ),
            ComplexBigExponentFloat::exp_gaussian_rational_prec_round(
                x, prec_re, prec_im, rm_re, rm_im,
            ),
        ] {
            assert!(z.is_valid());
            assert_eq!(z.to_string(), out);
            assert_eq!(o_re, o_re_out);
            assert_eq!(o_im, o_im_out);
        }
    };
    test("3/5-4i/7", 1, 1, Floor, Ceiling, "1.0-0.50i", Less, Greater);
    test("3/5-4i/7", 1, 1, Ceiling, Floor, "2.0-1.0i", Greater, Less);
    test("3/5-4i/7", 1, 1, Down, Up, "1.0-1.0i", Less, Less);
    test("3/5-4i/7", 1, 1, Up, Down, "2.0-0.50i", Greater, Greater);
    test(
        "3/5-4i/7", 1, 1, Nearest, Nearest, "2.0-1.0i", Greater, Less,
    );
    test(
        "3/5-4i/7",
        1,
        100,
        Floor,
        Ceiling,
        "1.0-0.98546418805553866846206517161679i",
        Less,
        Greater,
    );
    test(
        "3/5-4i/7",
        1,
        100,
        Ceiling,
        Floor,
        "2.0-0.9854641880555386684620651716176i",
        Greater,
        Less,
    );
    test(
        "3/5-4i/7",
        1,
        100,
        Down,
        Up,
        "1.0-0.9854641880555386684620651716176i",
        Less,
        Less,
    );
    test(
        "3/5-4i/7",
        1,
        100,
        Up,
        Down,
        "2.0-0.98546418805553866846206517161679i",
        Greater,
        Greater,
    );
    test(
        "3/5-4i/7",
        1,
        100,
        Nearest,
        Nearest,
        "2.0-0.98546418805553866846206517161679i",
        Greater,
        Greater,
    );
    test(
        "3/5-4i/7",
        100,
        1,
        Floor,
        Ceiling,
        "1.532637353321582531202711407239-0.50i",
        Less,
        Greater,
    );
    test(
        "3/5-4i/7",
        100,
        1,
        Ceiling,
        Floor,
        "1.5326373533215825312027114072409-1.0i",
        Greater,
        Less,
    );
    test(
        "3/5-4i/7",
        100,
        1,
        Down,
        Up,
        "1.532637353321582531202711407239-1.0i",
        Less,
        Less,
    );
    test(
        "3/5-4i/7",
        100,
        1,
        Up,
        Down,
        "1.5326373533215825312027114072409-0.50i",
        Greater,
        Greater,
    );
    test(
        "3/5-4i/7",
        100,
        1,
        Nearest,
        Nearest,
        "1.5326373533215825312027114072409-1.0i",
        Greater,
        Less,
    );
    test(
        "3/5-4i/7",
        20,
        53,
        Floor,
        Ceiling,
        "1.5326366-0.98546418805553859i",
        Less,
        Greater,
    );
    test(
        "3/5-4i/7",
        20,
        53,
        Ceiling,
        Floor,
        "1.532639-0.98546418805553870i",
        Greater,
        Less,
    );
    test(
        "3/5-4i/7",
        20,
        53,
        Down,
        Up,
        "1.5326366-0.98546418805553870i",
        Less,
        Less,
    );
    test(
        "3/5-4i/7",
        20,
        53,
        Up,
        Down,
        "1.532639-0.98546418805553859i",
        Greater,
        Greater,
    );
    test(
        "3/5-4i/7",
        20,
        53,
        Nearest,
        Nearest,
        "1.5326366-0.98546418805553870i",
        Less,
        Less,
    );
    test("0", 10, 5, Nearest, Floor, "1.0", Equal, Equal);
    test("0", 10, 5, Ceiling, Nearest, "1.0", Equal, Equal);
    test("1", 10, 5, Nearest, Floor, "2.719", Greater, Equal);
    test("1", 10, 5, Ceiling, Nearest, "2.719", Greater, Equal);
    test("-1", 10, 5, Nearest, Floor, "0.36768", Less, Equal);
    test("-1", 10, 5, Ceiling, Nearest, "0.3682", Greater, Equal);
    test("i", 10, 5, Nearest, Floor, "0.54004+0.812i", Less, Less);
    test(
        "i",
        10,
        5,
        Ceiling,
        Nearest,
        "0.5410+0.844i",
        Greater,
        Greater,
    );
    test("-i", 10, 5, Nearest, Floor, "0.54004-0.844i", Less, Less);
    test(
        "-i",
        10,
        5,
        Ceiling,
        Nearest,
        "0.5410-0.844i",
        Greater,
        Less,
    );
    test("2", 10, 5, Nearest, Floor, "7.391", Greater, Equal);
    test("2", 10, 5, Ceiling, Nearest, "7.391", Greater, Equal);
    test(
        "3/5+4i/5",
        10,
        5,
        Nearest,
        Floor,
        "1.270+1.2i",
        Greater,
        Less,
    );
    test(
        "3/5+4i/5",
        10,
        5,
        Ceiling,
        Nearest,
        "1.270+1.31i",
        Greater,
        Greater,
    );
    test(
        "-3/4+i",
        10,
        5,
        Nearest,
        Floor,
        "0.25537+0.391i",
        Greater,
        Less,
    );
    test(
        "-3/4+i",
        10,
        5,
        Ceiling,
        Nearest,
        "0.25537+0.391i",
        Greater,
        Less,
    );
    test(
        "-3/4-i",
        10,
        5,
        Nearest,
        Floor,
        "0.25537-0.406i",
        Greater,
        Less,
    );
    test(
        "-3/4-i",
        10,
        5,
        Ceiling,
        Nearest,
        "0.25537-0.391i",
        Greater,
        Greater,
    );
    test("4/9", 10, 5, Nearest, Floor, "1.5605", Greater, Equal);
    test("4/9", 10, 5, Ceiling, Nearest, "1.5605", Greater, Equal);
    test("-4/9", 10, 5, Nearest, Floor, "0.64160", Greater, Equal);
    test("-4/9", 10, 5, Ceiling, Nearest, "0.64160", Greater, Equal);
    test(
        "-4i/9",
        10,
        5,
        Nearest,
        Floor,
        "0.90332-0.44i",
        Greater,
        Less,
    );
    test(
        "-4i/9",
        10,
        5,
        Ceiling,
        Nearest,
        "0.90332-0.44i",
        Greater,
        Less,
    );
    test("1/3", 10, 5, Nearest, Floor, "1.3965", Greater, Equal);
    test("1/3", 10, 5, Ceiling, Nearest, "1.3965", Greater, Equal);
    test("-1/3", 10, 5, Nearest, Floor, "0.7168", Greater, Equal);
    test("-1/3", 10, 5, Ceiling, Nearest, "0.7168", Greater, Equal);
    test(
        "2i/3",
        10,
        5,
        Nearest,
        Floor,
        "0.78613+0.594i",
        Greater,
        Less,
    );
    test(
        "2i/3",
        10,
        5,
        Ceiling,
        Nearest,
        "0.78613+0.62i",
        Greater,
        Greater,
    );
    test(
        "-1/3+i/3",
        10,
        5,
        Nearest,
        Floor,
        "0.67676+0.234i",
        Less,
        Less,
    );
    test(
        "-1/3+i/3",
        10,
        5,
        Ceiling,
        Nearest,
        "0.6777+0.234i",
        Greater,
        Less,
    );
    test(
        "-1/3-i/3",
        10,
        5,
        Nearest,
        Floor,
        "0.67676-0.242i",
        Less,
        Less,
    );
    test(
        "-1/3-i/3",
        10,
        5,
        Ceiling,
        Nearest,
        "0.6777-0.234i",
        Greater,
        Greater,
    );
    test(
        "100/3-1000i/7",
        10,
        5,
        Nearest,
        Floor,
        "-2.5529e13+2.8e14i",
        Less,
        Less,
    );
    test(
        "100/3-1000i/7",
        10,
        5,
        Ceiling,
        Nearest,
        "-2.549e13+2.99e14i",
        Greater,
        Greater,
    );
    test(
        "1/10000000000000000000000000000000000000000-i/3",
        10,
        5,
        Nearest,
        Floor,
        "0.9453-0.328i",
        Greater,
        Less,
    );
    test(
        "1/10000000000000000000000000000000000000000-i/3",
        10,
        5,
        Ceiling,
        Nearest,
        "0.9453-0.328i",
        Greater,
        Less,
    );
    test(
        "-1/3+i/10000000000000000000000000000000000000000",
        10,
        5,
        Nearest,
        Floor,
        "0.7168+6.9e-41i",
        Greater,
        Less,
    );
    test(
        "-1/3+i/10000000000000000000000000000000000000000",
        10,
        5,
        Ceiling,
        Nearest,
        "0.7168+7.17e-41i",
        Greater,
        Greater,
    );
    // - exceeds_limit(a, b, 2) and exceeds_limit(a, b, 6) are Some(false)
    test(
        "i/1099511627776",
        5,
        10,
        Floor,
        Ceiling,
        "0.969+9.1e-13i",
        Less,
        Greater,
    );
    test(
        "i/1099511627776",
        5,
        10,
        Ceiling,
        Floor,
        "1.0+9.0861e-13i",
        Greater,
        Less,
    );
    test(
        "i/1099511627776",
        5,
        10,
        Down,
        Up,
        "0.969+9.1e-13i",
        Less,
        Greater,
    );
    test(
        "i/1099511627776",
        5,
        10,
        Up,
        Down,
        "1.0+9.0861e-13i",
        Greater,
        Less,
    );
    test(
        "i/1099511627776",
        5,
        10,
        Nearest,
        Nearest,
        "1.0+9.1e-13i",
        Greater,
        Greater,
    );
    test(
        "-1/1099511627776-i/1099511627776",
        5,
        10,
        Floor,
        Ceiling,
        "0.969-9.0861e-13i",
        Less,
        Greater,
    );
    test(
        "-1/1099511627776-i/1099511627776",
        5,
        10,
        Ceiling,
        Floor,
        "1.0-9.1e-13i",
        Greater,
        Less,
    );
    test(
        "-1/1099511627776-i/1099511627776",
        5,
        10,
        Down,
        Up,
        "0.969-9.1e-13i",
        Less,
        Less,
    );
    test(
        "-1/1099511627776-i/1099511627776",
        5,
        10,
        Up,
        Down,
        "1.0-9.0861e-13i",
        Greater,
        Greater,
    );
    test(
        "-1/1099511627776-i/1099511627776",
        5,
        10,
        Nearest,
        Nearest,
        "1.0-9.1e-13i",
        Greater,
        Less,
    );
    test(
        "1/7253554917687775048237056+i/1099511627776",
        5,
        10,
        Floor,
        Ceiling,
        "0.969+9.1e-13i",
        Less,
        Greater,
    );
    test(
        "1/7253554917687775048237056+i/1099511627776",
        5,
        10,
        Ceiling,
        Floor,
        "1.0+9.0861e-13i",
        Greater,
        Less,
    );
    test(
        "1/7253554917687775048237056+i/1099511627776",
        5,
        10,
        Down,
        Up,
        "0.969+9.1e-13i",
        Less,
        Greater,
    );
    test(
        "1/7253554917687775048237056+i/1099511627776",
        5,
        10,
        Up,
        Down,
        "1.0+9.0861e-13i",
        Greater,
        Less,
    );
    test(
        "1/7253554917687775048237056+i/1099511627776",
        5,
        10,
        Nearest,
        Nearest,
        "1.0+9.1e-13i",
        Greater,
        Greater,
    );
    // - exceeds_limit(a, b, 2) is Some(false) and exceeds_limit(a, b, 6) is Some(true)
    test(
        "1/3626777458843887524118528-i/1099511627776",
        5,
        10,
        Floor,
        Ceiling,
        "0.969-9.1e-13i",
        Less,
        Greater,
    );
    test(
        "1/3626777458843887524118528-i/1099511627776",
        5,
        10,
        Ceiling,
        Floor,
        "1.0-9.1127e-13i",
        Greater,
        Less,
    );
    test(
        "1/3626777458843887524118528-i/1099511627776",
        5,
        10,
        Down,
        Up,
        "0.969-9.1127e-13i",
        Less,
        Less,
    );
    test(
        "1/3626777458843887524118528-i/1099511627776",
        5,
        10,
        Up,
        Down,
        "1.0-9.1e-13i",
        Greater,
        Greater,
    );
    test(
        "1/3626777458843887524118528-i/1099511627776",
        5,
        10,
        Nearest,
        Nearest,
        "1.0-9.1e-13i",
        Greater,
        Greater,
    );
    // - exceeds_limit(a, b, 2) is Some(true)
    test(
        "1/1099511627776+i/1099511627776",
        5,
        10,
        Floor,
        Ceiling,
        "1.0+9.1127e-13i",
        Less,
        Greater,
    );
    test(
        "1/1099511627776+i/1099511627776",
        5,
        10,
        Ceiling,
        Floor,
        "1.06+9.1e-13i",
        Greater,
        Less,
    );
    test(
        "1/1099511627776+i/1099511627776",
        5,
        10,
        Down,
        Up,
        "1.0+9.1127e-13i",
        Less,
        Greater,
    );
    test(
        "1/1099511627776+i/1099511627776",
        5,
        10,
        Up,
        Down,
        "1.06+9.1e-13i",
        Greater,
        Less,
    );
    test(
        "1/1099511627776+i/1099511627776",
        5,
        10,
        Nearest,
        Nearest,
        "1.0+9.1e-13i",
        Less,
        Less,
    );
    // - exceeds_limit(a, b, 2) is None
    test(
        "4947802324993/10880332376531662572355584+i/1048576",
        5,
        10,
        Floor,
        Ceiling,
        "1.0+9.5554e-7i",
        Less,
        Greater,
    );
    test(
        "4947802324993/10880332376531662572355584+i/1048576",
        5,
        10,
        Ceiling,
        Floor,
        "1.06+9.5e-7i",
        Greater,
        Less,
    );
    test(
        "4947802324993/10880332376531662572355584+i/1048576",
        5,
        10,
        Down,
        Up,
        "1.0+9.5554e-7i",
        Less,
        Greater,
    );
    test(
        "4947802324993/10880332376531662572355584+i/1048576",
        5,
        10,
        Up,
        Down,
        "1.06+9.5e-7i",
        Greater,
        Less,
    );
    test(
        "4947802324993/10880332376531662572355584+i/1048576",
        5,
        10,
        Nearest,
        Nearest,
        "1.0+9.5e-7i",
        Less,
        Less,
    );
    // - exceeds_limit(a, b, 6) is None
    test(
        "21990232555523/145071098353755500964741120+i/1048576",
        5,
        10,
        Floor,
        Ceiling,
        "0.969+9.5554e-7i",
        Less,
        Greater,
    );
    test(
        "21990232555523/145071098353755500964741120+i/1048576",
        5,
        10,
        Ceiling,
        Floor,
        "1.0+9.5e-7i",
        Greater,
        Less,
    );
    test(
        "21990232555523/145071098353755500964741120+i/1048576",
        5,
        10,
        Down,
        Up,
        "0.969+9.5554e-7i",
        Less,
        Greater,
    );
    test(
        "21990232555523/145071098353755500964741120+i/1048576",
        5,
        10,
        Up,
        Down,
        "1.0+9.5e-7i",
        Greater,
        Less,
    );
    test(
        "21990232555523/145071098353755500964741120+i/1048576",
        5,
        10,
        Nearest,
        Nearest,
        "1.0+9.5e-7i",
        Greater,
        Less,
    );
    // - the imaginary part of the input is tiny, but not dyadic
    test(
        "i/3000000000000000000000000000000",
        5,
        10,
        Floor,
        Ceiling,
        "0.969+3.336e-31i",
        Less,
        Greater,
    );
    test(
        "i/3000000000000000000000000000000",
        5,
        10,
        Ceiling,
        Floor,
        "1.0+3.3319e-31i",
        Greater,
        Less,
    );
    test(
        "i/3000000000000000000000000000000",
        5,
        10,
        Down,
        Up,
        "0.969+3.336e-31i",
        Less,
        Greater,
    );
    test(
        "i/3000000000000000000000000000000",
        5,
        10,
        Up,
        Down,
        "1.0+3.3319e-31i",
        Greater,
        Less,
    );
    test(
        "i/3000000000000000000000000000000",
        5,
        10,
        Nearest,
        Nearest,
        "1.0+3.3319e-31i",
        Greater,
        Less,
    );
    test(
        "1+i/3000000000000000000000000000000",
        5,
        10,
        Floor,
        Ceiling,
        "2.62+9.0750e-31i",
        Less,
        Greater,
    );
    test(
        "1+i/3000000000000000000000000000000",
        5,
        10,
        Ceiling,
        Floor,
        "2.75+9.060e-31i",
        Greater,
        Less,
    );
    test(
        "1+i/3000000000000000000000000000000",
        5,
        10,
        Down,
        Up,
        "2.62+9.0750e-31i",
        Less,
        Greater,
    );
    test(
        "1+i/3000000000000000000000000000000",
        5,
        10,
        Up,
        Down,
        "2.75+9.060e-31i",
        Greater,
        Less,
    );
    test(
        "1+i/3000000000000000000000000000000",
        5,
        10,
        Nearest,
        Nearest,
        "2.75+9.060e-31i",
        Greater,
        Less,
    );
    // - the imaginary part of the input is tiny, but has too many bits for nudging
    test(
        "1329227995784915872903807060280344577i/1461501637330902918203684832716283019655932542976",
        5,
        10,
        Floor,
        Ceiling,
        "0.969+9.1e-13i",
        Less,
        Greater,
    );
    test(
        "1329227995784915872903807060280344577i/1461501637330902918203684832716283019655932542976",
        5,
        10,
        Ceiling,
        Floor,
        "1.0+9.0861e-13i",
        Greater,
        Less,
    );
    test(
        "1329227995784915872903807060280344577i/1461501637330902918203684832716283019655932542976",
        5,
        10,
        Down,
        Up,
        "0.969+9.1e-13i",
        Less,
        Greater,
    );
    test(
        "1329227995784915872903807060280344577i/1461501637330902918203684832716283019655932542976",
        5,
        10,
        Up,
        Down,
        "1.0+9.0861e-13i",
        Greater,
        Less,
    );
    test(
        "1329227995784915872903807060280344577i/1461501637330902918203684832716283019655932542976",
        5,
        10,
        Nearest,
        Nearest,
        "1.0+9.1e-13i",
        Greater,
        Greater,
    );
    // - the first approximation of the imaginary part is not good enough
    test(
        "6821210263296961784362792969i/7500000000000000000000000000000000000000",
        5,
        10,
        Floor,
        Ceiling,
        "0.969+9.1e-13i",
        Less,
        Greater,
    );
    test(
        "6821210263296961784362792969i/7500000000000000000000000000000000000000",
        5,
        10,
        Ceiling,
        Floor,
        "1.0+9.0861e-13i",
        Greater,
        Less,
    );
    test(
        "6821210263296961784362792969i/7500000000000000000000000000000000000000",
        5,
        10,
        Down,
        Up,
        "0.969+9.1e-13i",
        Less,
        Greater,
    );
    test(
        "6821210263296961784362792969i/7500000000000000000000000000000000000000",
        5,
        10,
        Up,
        Down,
        "1.0+9.0861e-13i",
        Greater,
        Less,
    );
    test(
        "6821210263296961784362792969i/7500000000000000000000000000000000000000",
        5,
        10,
        Nearest,
        Nearest,
        "1.0+9.1e-13i",
        Greater,
        Greater,
    );
    // - a.floor_log_base_2_abs() >= EXP_LIMIT
    test(
        "2000000000000+i",
        5,
        10,
        Floor,
        Ceiling,
        "1.7e868588963806+2.687e868588963806i",
        Less,
        Greater,
    );
    test(
        "2000000000000+i",
        5,
        10,
        Ceiling,
        Floor,
        "1.78e868588963806+2.6833e868588963806i",
        Greater,
        Less,
    );
    test(
        "2000000000000+i",
        5,
        10,
        Down,
        Up,
        "1.7e868588963806+2.687e868588963806i",
        Less,
        Greater,
    );
    test(
        "2000000000000+i",
        5,
        10,
        Up,
        Down,
        "1.78e868588963806+2.6833e868588963806i",
        Greater,
        Less,
    );
    test(
        "2000000000000+i",
        5,
        10,
        Nearest,
        Nearest,
        "1.7e868588963806+2.6833e868588963806i",
        Less,
        Less,
    );
    test(
        "-2000000000000+i",
        5,
        10,
        Floor,
        Ceiling,
        "1.68e-868588963807+2.6401e-868588963807i",
        Less,
        Greater,
    );
    test(
        "-2000000000000+i",
        5,
        10,
        Ceiling,
        Floor,
        "1.77e-868588963807+2.637e-868588963807i",
        Greater,
        Less,
    );
    test(
        "-2000000000000+i",
        5,
        10,
        Down,
        Up,
        "1.68e-868588963807+2.6401e-868588963807i",
        Less,
        Greater,
    );
    test(
        "-2000000000000+i",
        5,
        10,
        Up,
        Down,
        "1.77e-868588963807+2.637e-868588963807i",
        Greater,
        Less,
    );
    test(
        "-2000000000000+i",
        5,
        10,
        Nearest,
        Nearest,
        "1.68e-868588963807+2.6401e-868588963807i",
        Less,
        Greater,
    );
}

#[test]
fn test_exp_gaussian_rational_prec() {
    let test =
        |x: &str, prec_re: u64, prec_im: u64, out: &str, o_re_out: Ordering, o_im_out: Ordering| {
            let x = GaussianRational::from_str(x).unwrap();
            for (z, o_re, o_im) in [
                ComplexBigExponentFloat::exp_gaussian_rational_prec_ref(&x, prec_re, prec_im),
                ComplexBigExponentFloat::exp_gaussian_rational_prec(x, prec_re, prec_im),
            ] {
                assert!(z.is_valid());
                assert_eq!(z.to_string(), out);
                assert_eq!(o_re, o_re_out);
                assert_eq!(o_im, o_im_out);
            }
        };
    test("3/5-4i/7", 1, 1, "2.0-1.0i", Greater, Less);
    test(
        "3/5-4i/7",
        1,
        100,
        "2.0-0.98546418805553866846206517161679i",
        Greater,
        Greater,
    );
    test(
        "3/5-4i/7",
        100,
        1,
        "1.5326373533215825312027114072409-1.0i",
        Greater,
        Less,
    );
    test(
        "3/5-4i/7",
        20,
        53,
        "1.5326366-0.98546418805553870i",
        Less,
        Less,
    );
    test("0", 10, 5, "1.0", Equal, Equal);
    test("1", 10, 5, "2.719", Greater, Equal);
    test("-1", 10, 5, "0.36768", Less, Equal);
    test("i", 10, 5, "0.54004+0.844i", Less, Greater);
    test("-i", 10, 5, "0.54004-0.844i", Less, Less);
    test("2", 10, 5, "7.391", Greater, Equal);
    test("3/5+4i/5", 10, 5, "1.270+1.31i", Greater, Greater);
    test("-3/4+i", 10, 5, "0.25537+0.391i", Greater, Less);
    test("-3/4-i", 10, 5, "0.25537-0.391i", Greater, Greater);
    test("4/9", 10, 5, "1.5605", Greater, Equal);
    test("-4/9", 10, 5, "0.64160", Greater, Equal);
    test("-4i/9", 10, 5, "0.90332-0.44i", Greater, Less);
    test("1/3", 10, 5, "1.3965", Greater, Equal);
    test("-1/3", 10, 5, "0.7168", Greater, Equal);
    test("2i/3", 10, 5, "0.78613+0.62i", Greater, Greater);
    test("-1/3+i/3", 10, 5, "0.67676+0.234i", Less, Less);
    test("-1/3-i/3", 10, 5, "0.67676-0.234i", Less, Greater);
    test("100/3-1000i/7", 10, 5, "-2.5529e13+2.99e14i", Less, Greater);
    test(
        "1/10000000000000000000000000000000000000000-i/3",
        10,
        5,
        "0.9453-0.328i",
        Greater,
        Less,
    );
    test(
        "-1/3+i/10000000000000000000000000000000000000000",
        10,
        5,
        "0.7168+7.17e-41i",
        Greater,
        Greater,
    );
    // - exceeds_limit(a, b, 2) and exceeds_limit(a, b, 6) are Some(false)
    test("i/1099511627776", 5, 10, "1.0+9.1e-13i", Greater, Greater);
    test(
        "-1/1099511627776-i/1099511627776",
        5,
        10,
        "1.0-9.1e-13i",
        Greater,
        Less,
    );
    test(
        "1/7253554917687775048237056+i/1099511627776",
        5,
        10,
        "1.0+9.1e-13i",
        Greater,
        Greater,
    );
    // - exceeds_limit(a, b, 2) is Some(false) and exceeds_limit(a, b, 6) is Some(true)
    test(
        "1/3626777458843887524118528-i/1099511627776",
        5,
        10,
        "1.0-9.1e-13i",
        Greater,
        Greater,
    );
    // - exceeds_limit(a, b, 2) is Some(true)
    test(
        "1/1099511627776+i/1099511627776",
        5,
        10,
        "1.0+9.1e-13i",
        Less,
        Less,
    );
    // - exceeds_limit(a, b, 2) is None
    test(
        "4947802324993/10880332376531662572355584+i/1048576",
        5,
        10,
        "1.0+9.5e-7i",
        Less,
        Less,
    );
    // - exceeds_limit(a, b, 6) is None
    test(
        "21990232555523/145071098353755500964741120+i/1048576",
        5,
        10,
        "1.0+9.5e-7i",
        Greater,
        Less,
    );
    // - the imaginary part of the input is tiny, but not dyadic
    test(
        "i/3000000000000000000000000000000",
        5,
        10,
        "1.0+3.3319e-31i",
        Greater,
        Less,
    );
    test(
        "1+i/3000000000000000000000000000000",
        5,
        10,
        "2.75+9.060e-31i",
        Greater,
        Less,
    );
    // - the imaginary part of the input is tiny, but has too many bits for nudging
    test(
        "1329227995784915872903807060280344577i/1461501637330902918203684832716283019655932542976",
        5,
        10,
        "1.0+9.1e-13i",
        Greater,
        Greater,
    );
    // - the first approximation of the imaginary part is not good enough
    test(
        "6821210263296961784362792969i/7500000000000000000000000000000000000000",
        5,
        10,
        "1.0+9.1e-13i",
        Greater,
        Greater,
    );
    // - a.floor_log_base_2_abs() >= EXP_LIMIT
    test(
        "2000000000000+i",
        5,
        10,
        "1.7e868588963806+2.6833e868588963806i",
        Less,
        Less,
    );
    test(
        "-2000000000000+i",
        5,
        10,
        "1.68e-868588963807+2.6401e-868588963807i",
        Less,
        Greater,
    );
}

#[test]
#[should_panic]
fn exp_gaussian_rational_prec_round_fail_1() {
    ComplexBigExponentFloat::exp_gaussian_rational_prec_round(
        GaussianRational::from_str("3/5-4i/7").unwrap(),
        0,
        10,
        Floor,
        Floor,
    );
}

#[test]
#[should_panic]
fn exp_gaussian_rational_prec_round_ref_fail_1() {
    ComplexBigExponentFloat::exp_gaussian_rational_prec_round_ref(
        &GaussianRational::from_str("3/5-4i/7").unwrap(),
        0,
        10,
        Floor,
        Floor,
    );
}

#[test]
#[should_panic]
fn exp_gaussian_rational_prec_round_fail_2() {
    ComplexBigExponentFloat::exp_gaussian_rational_prec_round(
        GaussianRational::from_str("3/5-4i/7").unwrap(),
        10,
        0,
        Floor,
        Floor,
    );
}

#[test]
#[should_panic]
fn exp_gaussian_rational_prec_round_ref_fail_2() {
    ComplexBigExponentFloat::exp_gaussian_rational_prec_round_ref(
        &GaussianRational::from_str("3/5-4i/7").unwrap(),
        10,
        0,
        Floor,
        Floor,
    );
}

#[test]
#[should_panic]
fn exp_gaussian_rational_prec_round_fail_3() {
    ComplexBigExponentFloat::exp_gaussian_rational_prec_round(
        GaussianRational::from_str("3/5-4i/7").unwrap(),
        5,
        5,
        Exact,
        Floor,
    );
}

#[test]
#[should_panic]
fn exp_gaussian_rational_prec_round_ref_fail_3() {
    ComplexBigExponentFloat::exp_gaussian_rational_prec_round_ref(
        &GaussianRational::from_str("3/5-4i/7").unwrap(),
        5,
        5,
        Exact,
        Floor,
    );
}

#[test]
#[should_panic]
fn exp_gaussian_rational_prec_round_fail_4() {
    ComplexBigExponentFloat::exp_gaussian_rational_prec_round(
        GaussianRational::from_str("3/5-4i/7").unwrap(),
        5,
        5,
        Floor,
        Exact,
    );
}

#[test]
#[should_panic]
fn exp_gaussian_rational_prec_round_ref_fail_4() {
    ComplexBigExponentFloat::exp_gaussian_rational_prec_round_ref(
        &GaussianRational::from_str("3/5-4i/7").unwrap(),
        5,
        5,
        Floor,
        Exact,
    );
}

#[test]
#[should_panic]
fn exp_gaussian_rational_prec_fail_1() {
    ComplexBigExponentFloat::exp_gaussian_rational_prec(
        GaussianRational::from_str("3/5-4i/7").unwrap(),
        0,
        10,
    );
}

#[test]
#[should_panic]
fn exp_gaussian_rational_prec_ref_fail_1() {
    ComplexBigExponentFloat::exp_gaussian_rational_prec_ref(
        &GaussianRational::from_str("3/5-4i/7").unwrap(),
        0,
        10,
    );
}

#[test]
#[should_panic]
fn exp_gaussian_rational_prec_fail_2() {
    ComplexBigExponentFloat::exp_gaussian_rational_prec(
        GaussianRational::from_str("3/5-4i/7").unwrap(),
        10,
        0,
    );
}

#[test]
#[should_panic]
fn exp_gaussian_rational_prec_ref_fail_2() {
    ComplexBigExponentFloat::exp_gaussian_rational_prec_ref(
        &GaussianRational::from_str("3/5-4i/7").unwrap(),
        10,
        0,
    );
}

#[allow(clippy::needless_pass_by_value)]
fn exp_gaussian_rational_prec_round_helper(
    (x, prec_re, prec_im, rm_re, rm_im): (GaussianRational, u64, u64, RoundingMode, RoundingMode),
) {
    let (z, o_re, o_im) = ComplexBigExponentFloat::exp_gaussian_rational_prec_round_ref(
        &x, prec_re, prec_im, rm_re, rm_im,
    );
    assert!(z.is_valid());
    let (z_alt, o_re_alt, o_im_alt) = ComplexBigExponentFloat::exp_gaussian_rational_prec_round(
        x.clone(),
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
    let (a, b) = (x.real(), x.imaginary());
    if b != 0u32 {
        // The parts are transcendental.
        assert_ne!(o_re, Equal);
        assert_ne!(o_im, Equal);
        let cos = |rm| BigExponentFloat::cos_rational_prec_round_ref(&b, prec_re + 100, rm).0;
        let sin = |rm| BigExponentFloat::sin_rational_prec_round_ref(&b, prec_im + 100, rm).0;
        check_part(
            &z.real,
            o_re,
            bound(&a, &cos, prec_re, rm_re, Floor),
            bound(&a, &cos, prec_re, rm_re, Ceiling),
        );
        check_part(
            &z.imaginary,
            o_im,
            bound(&a, &sin, prec_im, rm_im, Floor),
            bound(&a, &sin, prec_im, rm_im, Ceiling),
        );
    }
    // - agrees with the function of a `ComplexBigExponentFloat`, if the input can be converted
    //   exactly
    let y_exact = GaussianRational::from(x.numerator_ref());
    let y_float = ComplexBigExponentFloat::from(x.numerator_ref());
    if rm_re != Exact && rm_im != Exact {
        let (z_1, o_re_1, o_im_1) = ComplexBigExponentFloat::exp_gaussian_rational_prec_round_ref(
            &y_exact, prec_re, prec_im, rm_re, rm_im,
        );
        let (z_2, o_re_2, o_im_2) = y_float.exp_prec_round_ref(prec_re, prec_im, rm_re, rm_im);
        assert_eq!(
            ComparableComplexBigExponentFloatRef(&z_1),
            ComparableComplexBigExponentFloatRef(&z_2)
        );
        assert_eq!(o_re_1, o_re_2);
        assert_eq!(o_im_1, o_im_2);
    }
    // - the result for the conjugate is the conjugate of the result
    if x.numerator_ref().imaginary != 0u32 {
        let (z_alt, o_re_alt, o_im_alt) = ComplexBigExponentFloat::exp_gaussian_rational_prec_round(
            (&x).conjugate(),
            prec_re,
            prec_im,
            rm_re,
            -rm_im,
        );
        assert_eq!(
            ComparableComplexBigExponentFloatRef(&z_alt),
            ComparableComplexBigExponentFloatRef(&(&z).conjugate())
        );
        assert_eq!(o_re_alt, o_re);
        assert_eq!(o_im_alt, o_im.reverse());
    }
}

#[test]
fn exp_gaussian_rational_prec_round_properties() {
    gaussian_rational_part_precs_and_rms_gen_var_4()
        .test_properties(exp_gaussian_rational_prec_round_helper);
}

#[allow(clippy::needless_pass_by_value)]
fn exp_gaussian_rational_prec_helper((x, prec_re, prec_im): (GaussianRational, u64, u64)) {
    let (z, o_re, o_im) =
        ComplexBigExponentFloat::exp_gaussian_rational_prec_ref(&x, prec_re, prec_im);
    assert!(z.is_valid());
    let (z_alt, o_re_alt, o_im_alt) =
        ComplexBigExponentFloat::exp_gaussian_rational_prec(x.clone(), prec_re, prec_im);
    assert_eq!(
        ComparableComplexBigExponentFloatRef(&z_alt),
        ComparableComplexBigExponentFloatRef(&z)
    );
    assert_eq!(o_re_alt, o_re);
    assert_eq!(o_im_alt, o_im);
    let (z_alt, o_re_alt, o_im_alt) = ComplexBigExponentFloat::exp_gaussian_rational_prec_round_ref(
        &x, prec_re, prec_im, Nearest, Nearest,
    );
    assert_eq!(
        ComparableComplexBigExponentFloatRef(&z_alt),
        ComparableComplexBigExponentFloatRef(&z)
    );
    assert_eq!(o_re_alt, o_re);
    assert_eq!(o_im_alt, o_im);
}

#[test]
fn exp_gaussian_rational_prec_properties() {
    gaussian_rational_part_precs_gen().test_properties(exp_gaussian_rational_prec_helper);
}
