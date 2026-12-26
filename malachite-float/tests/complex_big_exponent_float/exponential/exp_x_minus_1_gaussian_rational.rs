// Copyright © 2026 Mikhail Hogrefe
//
// This file is part of Malachite.
//
// Malachite is free software: you can redistribute it and/or modify it under the terms of the GNU
// Lesser General Public License (LGPL) as published by the Free Software Foundation; either version
// 3 of the License, or (at your option) any later version. See <https://www.gnu.org/licenses/>.

use core::str::FromStr;
use malachite_base::num::arithmetic::traits::Conjugate;
use malachite_base::num::basic::traits::{One, Zero};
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

// Bounds of e^a times a cosine or sine, minus c, rounded
fn bound(
    a: &Rational,
    trig: &dyn Fn(RoundingMode) -> BigExponentFloat,
    c: &BigExponentFloat,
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
    (y * r).sub_prec_round_val_ref(c, prec, rm)
}

#[test]
fn test_exp_x_minus_1_gaussian_rational_prec_round() {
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
            ComplexBigExponentFloat::exp_x_minus_1_gaussian_rational_prec_round_ref(
                &x, prec_re, prec_im, rm_re, rm_im,
            ),
            ComplexBigExponentFloat::exp_x_minus_1_gaussian_rational_prec_round(
                x, prec_re, prec_im, rm_re, rm_im,
            ),
        ] {
            assert!(z.is_valid());
            assert_eq!(z.to_string(), out);
            assert_eq!(o_re, o_re_out);
            assert_eq!(o_im, o_im_out);
        }
    };
    test(
        "3/5-4i/7",
        1,
        1,
        Floor,
        Ceiling,
        "0.50-0.50i",
        Less,
        Greater,
    );
    test("3/5-4i/7", 1, 1, Ceiling, Floor, "1.0-1.0i", Greater, Less);
    test("3/5-4i/7", 1, 1, Down, Up, "0.50-1.0i", Less, Less);
    test("3/5-4i/7", 1, 1, Up, Down, "1.0-0.50i", Greater, Greater);
    test("3/5-4i/7", 1, 1, Nearest, Nearest, "0.50-1.0i", Less, Less);
    test(
        "3/5-4i/7",
        1,
        100,
        Floor,
        Ceiling,
        "0.50-0.98546418805553866846206517161679i",
        Less,
        Greater,
    );
    test(
        "3/5-4i/7",
        1,
        100,
        Ceiling,
        Floor,
        "1.0-0.9854641880555386684620651716176i",
        Greater,
        Less,
    );
    test(
        "3/5-4i/7",
        1,
        100,
        Down,
        Up,
        "0.50-0.9854641880555386684620651716176i",
        Less,
        Less,
    );
    test(
        "3/5-4i/7",
        1,
        100,
        Up,
        Down,
        "1.0-0.98546418805553866846206517161679i",
        Greater,
        Greater,
    );
    test(
        "3/5-4i/7",
        1,
        100,
        Nearest,
        Nearest,
        "0.50-0.98546418805553866846206517161679i",
        Less,
        Greater,
    );
    test(
        "3/5-4i/7",
        100,
        1,
        Floor,
        Ceiling,
        "0.53263735332158253120271140724007-0.50i",
        Less,
        Greater,
    );
    test(
        "3/5-4i/7",
        100,
        1,
        Ceiling,
        Floor,
        "0.5326373533215825312027114072409-1.0i",
        Greater,
        Less,
    );
    test(
        "3/5-4i/7",
        100,
        1,
        Down,
        Up,
        "0.53263735332158253120271140724007-1.0i",
        Less,
        Less,
    );
    test(
        "3/5-4i/7",
        100,
        1,
        Up,
        Down,
        "0.5326373533215825312027114072409-0.50i",
        Greater,
        Greater,
    );
    test(
        "3/5-4i/7",
        100,
        1,
        Nearest,
        Nearest,
        "0.53263735332158253120271140724007-1.0i",
        Less,
        Less,
    );
    test(
        "3/5-4i/7",
        20,
        53,
        Floor,
        Ceiling,
        "0.5326366-0.98546418805553859i",
        Less,
        Greater,
    );
    test(
        "3/5-4i/7",
        20,
        53,
        Ceiling,
        Floor,
        "0.53263760-0.98546418805553870i",
        Greater,
        Less,
    );
    test(
        "3/5-4i/7",
        20,
        53,
        Down,
        Up,
        "0.5326366-0.98546418805553870i",
        Less,
        Less,
    );
    test(
        "3/5-4i/7",
        20,
        53,
        Up,
        Down,
        "0.53263760-0.98546418805553859i",
        Greater,
        Greater,
    );
    test(
        "3/5-4i/7",
        20,
        53,
        Nearest,
        Nearest,
        "0.53263760-0.98546418805553870i",
        Greater,
        Less,
    );
    test("0", 10, 5, Nearest, Floor, "0.0", Equal, Equal);
    test("0", 10, 5, Ceiling, Nearest, "0.0", Equal, Equal);
    test("1", 10, 5, Nearest, Floor, "1.72", Greater, Equal);
    test("1", 10, 5, Ceiling, Nearest, "1.72", Greater, Equal);
    test("-1", 10, 5, Nearest, Floor, "-0.63184", Greater, Equal);
    test("-1", 10, 5, Ceiling, Nearest, "-0.63184", Greater, Equal);
    test("i", 10, 5, Nearest, Floor, "-0.45947+0.812i", Greater, Less);
    test(
        "i",
        10,
        5,
        Ceiling,
        Nearest,
        "-0.45947+0.844i",
        Greater,
        Greater,
    );
    test(
        "-i",
        10,
        5,
        Nearest,
        Floor,
        "-0.45947-0.844i",
        Greater,
        Less,
    );
    test(
        "-i",
        10,
        5,
        Ceiling,
        Nearest,
        "-0.45947-0.844i",
        Greater,
        Less,
    );
    test("2", 10, 5, Nearest, Floor, "6.391", Greater, Equal);
    test("2", 10, 5, Ceiling, Nearest, "6.391", Greater, Equal);
    test(
        "3/5+4i/5",
        10,
        5,
        Nearest,
        Floor,
        "0.2695+1.2i",
        Greater,
        Less,
    );
    test(
        "3/5+4i/5",
        10,
        5,
        Ceiling,
        Nearest,
        "0.2695+1.31i",
        Greater,
        Greater,
    );
    test(
        "-3/4+i",
        10,
        5,
        Nearest,
        Floor,
        "-0.74512+0.391i",
        Less,
        Less,
    );
    test(
        "-3/4+i",
        10,
        5,
        Ceiling,
        Nearest,
        "-0.7441+0.391i",
        Greater,
        Less,
    );
    test(
        "-3/4-i",
        10,
        5,
        Nearest,
        Floor,
        "-0.74512-0.406i",
        Less,
        Less,
    );
    test(
        "-3/4-i",
        10,
        5,
        Ceiling,
        Nearest,
        "-0.7441-0.391i",
        Greater,
        Greater,
    );
    test("4/9", 10, 5, Nearest, Floor, "0.55957", Less, Equal);
    test("4/9", 10, 5, Ceiling, Nearest, "0.5605", Greater, Equal);
    test("-4/9", 10, 5, Nearest, Floor, "-0.35889", Less, Equal);
    test("-4/9", 10, 5, Ceiling, Nearest, "-0.3584", Greater, Equal);
    test("-4i/9", 10, 5, Nearest, Floor, "-0.09717-0.44i", Less, Less);
    test(
        "-4i/9",
        10,
        5,
        Ceiling,
        Nearest,
        "-0.097046-0.44i",
        Greater,
        Less,
    );
    test("1/3", 10, 5, Nearest, Floor, "0.3955", Less, Equal);
    test("1/3", 10, 5, Ceiling, Nearest, "0.39600", Greater, Equal);
    test("-1/3", 10, 5, Nearest, Floor, "-0.28369", Less, Equal);
    test("-1/3", 10, 5, Ceiling, Nearest, "-0.2832", Greater, Equal);
    test(
        "2i/3",
        10,
        5,
        Nearest,
        Floor,
        "-0.21411+0.594i",
        Greater,
        Less,
    );
    test(
        "2i/3",
        10,
        5,
        Ceiling,
        Nearest,
        "-0.21411+0.62i",
        Greater,
        Greater,
    );
    test(
        "-1/3+i/3",
        10,
        5,
        Nearest,
        Floor,
        "-0.32275+0.234i",
        Greater,
        Less,
    );
    test(
        "-1/3+i/3",
        10,
        5,
        Ceiling,
        Nearest,
        "-0.32275+0.234i",
        Greater,
        Less,
    );
    test(
        "-1/3-i/3",
        10,
        5,
        Nearest,
        Floor,
        "-0.32275-0.242i",
        Greater,
        Less,
    );
    test(
        "-1/3-i/3",
        10,
        5,
        Ceiling,
        Nearest,
        "-0.32275-0.234i",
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
        "-0.05505-0.328i",
        Less,
        Less,
    );
    test(
        "1/10000000000000000000000000000000000000000-i/3",
        10,
        5,
        Ceiling,
        Nearest,
        "-0.054993-0.328i",
        Greater,
        Less,
    );
    test(
        "-1/3+i/10000000000000000000000000000000000000000",
        10,
        5,
        Nearest,
        Floor,
        "-0.28369+6.9e-41i",
        Less,
        Less,
    );
    test(
        "-1/3+i/10000000000000000000000000000000000000000",
        10,
        5,
        Ceiling,
        Nearest,
        "-0.2832+7.17e-41i",
        Greater,
        Greater,
    );
    test(
        "i/1099511627776",
        5,
        10,
        Floor,
        Ceiling,
        "-4.1e-25+9.1e-13i",
        Less,
        Greater,
    );
    test(
        "i/1099511627776",
        5,
        10,
        Ceiling,
        Floor,
        "-4.01e-25+9.0861e-13i",
        Greater,
        Less,
    );
    test(
        "i/1099511627776",
        5,
        10,
        Down,
        Up,
        "-4.01e-25+9.1e-13i",
        Greater,
        Greater,
    );
    test(
        "i/1099511627776",
        5,
        10,
        Up,
        Down,
        "-4.1e-25+9.0861e-13i",
        Less,
        Less,
    );
    test(
        "i/1099511627776",
        5,
        10,
        Nearest,
        Nearest,
        "-4.1e-25+9.1e-13i",
        Less,
        Greater,
    );
    test(
        "-1/1099511627776-i/1099511627776",
        5,
        10,
        Floor,
        Ceiling,
        "-9.1e-13-9.0861e-13i",
        Less,
        Greater,
    );
    test(
        "-1/1099511627776-i/1099511627776",
        5,
        10,
        Ceiling,
        Floor,
        "-8.81e-13-9.1e-13i",
        Greater,
        Less,
    );
    test(
        "-1/1099511627776-i/1099511627776",
        5,
        10,
        Down,
        Up,
        "-8.81e-13-9.1e-13i",
        Greater,
        Less,
    );
    test(
        "-1/1099511627776-i/1099511627776",
        5,
        10,
        Up,
        Down,
        "-9.1e-13-9.0861e-13i",
        Less,
        Greater,
    );
    test(
        "-1/1099511627776-i/1099511627776",
        5,
        10,
        Nearest,
        Nearest,
        "-9.1e-13-9.1e-13i",
        Less,
        Less,
    );
    test(
        "1/7253554917687775048237056+i/1099511627776",
        5,
        10,
        Floor,
        Ceiling,
        "-2.84e-25+9.1e-13i",
        Less,
        Greater,
    );
    test(
        "1/7253554917687775048237056+i/1099511627776",
        5,
        10,
        Ceiling,
        Floor,
        "-2.71e-25+9.0861e-13i",
        Greater,
        Less,
    );
    test(
        "1/7253554917687775048237056+i/1099511627776",
        5,
        10,
        Down,
        Up,
        "-2.71e-25+9.1e-13i",
        Greater,
        Greater,
    );
    test(
        "1/7253554917687775048237056+i/1099511627776",
        5,
        10,
        Up,
        Down,
        "-2.84e-25+9.0861e-13i",
        Less,
        Less,
    );
    test(
        "1/7253554917687775048237056+i/1099511627776",
        5,
        10,
        Nearest,
        Nearest,
        "-2.71e-25+9.1e-13i",
        Greater,
        Greater,
    );
    test(
        "1/3626777458843887524118528-i/1099511627776",
        5,
        10,
        Floor,
        Ceiling,
        "-1.42e-25-9.1e-13i",
        Less,
        Greater,
    );
    test(
        "1/3626777458843887524118528-i/1099511627776",
        5,
        10,
        Ceiling,
        Floor,
        "-1.36e-25-9.1127e-13i",
        Greater,
        Less,
    );
    test(
        "1/3626777458843887524118528-i/1099511627776",
        5,
        10,
        Down,
        Up,
        "-1.36e-25-9.1127e-13i",
        Greater,
        Less,
    );
    test(
        "1/3626777458843887524118528-i/1099511627776",
        5,
        10,
        Up,
        Down,
        "-1.42e-25-9.1e-13i",
        Less,
        Greater,
    );
    test(
        "1/3626777458843887524118528-i/1099511627776",
        5,
        10,
        Nearest,
        Nearest,
        "-1.36e-25-9.1e-13i",
        Greater,
        Greater,
    );
    test(
        "1/1099511627776+i/1099511627776",
        5,
        10,
        Floor,
        Ceiling,
        "8.81e-13+9.1127e-13i",
        Less,
        Greater,
    );
    test(
        "1/1099511627776+i/1099511627776",
        5,
        10,
        Ceiling,
        Floor,
        "9.1e-13+9.1e-13i",
        Greater,
        Less,
    );
    test(
        "1/1099511627776+i/1099511627776",
        5,
        10,
        Down,
        Up,
        "8.81e-13+9.1127e-13i",
        Less,
        Greater,
    );
    test(
        "1/1099511627776+i/1099511627776",
        5,
        10,
        Up,
        Down,
        "9.1e-13+9.1e-13i",
        Greater,
        Less,
    );
    test(
        "1/1099511627776+i/1099511627776",
        5,
        10,
        Nearest,
        Nearest,
        "9.1e-13+9.1e-13i",
        Greater,
        Less,
    );
    test(
        "4947802324993/10880332376531662572355584+i/1048576",
        5,
        10,
        Floor,
        Ceiling,
        "2.3e-26+9.5554e-7i",
        Less,
        Greater,
    );
    test(
        "4947802324993/10880332376531662572355584+i/1048576",
        5,
        10,
        Ceiling,
        Floor,
        "2.34e-26+9.5e-7i",
        Greater,
        Less,
    );
    test(
        "4947802324993/10880332376531662572355584+i/1048576",
        5,
        10,
        Down,
        Up,
        "2.3e-26+9.5554e-7i",
        Less,
        Greater,
    );
    test(
        "4947802324993/10880332376531662572355584+i/1048576",
        5,
        10,
        Up,
        Down,
        "2.34e-26+9.5e-7i",
        Greater,
        Less,
    );
    test(
        "4947802324993/10880332376531662572355584+i/1048576",
        5,
        10,
        Nearest,
        Nearest,
        "2.3e-26+9.5e-7i",
        Less,
        Less,
    );
    test(
        "21990232555523/145071098353755500964741120+i/1048576",
        5,
        10,
        Floor,
        Ceiling,
        "-3.13e-13+9.5554e-7i",
        Less,
        Greater,
    );
    test(
        "21990232555523/145071098353755500964741120+i/1048576",
        5,
        10,
        Ceiling,
        Floor,
        "-2.98e-13+9.5e-7i",
        Greater,
        Less,
    );
    test(
        "21990232555523/145071098353755500964741120+i/1048576",
        5,
        10,
        Down,
        Up,
        "-2.98e-13+9.5554e-7i",
        Greater,
        Greater,
    );
    test(
        "21990232555523/145071098353755500964741120+i/1048576",
        5,
        10,
        Up,
        Down,
        "-3.13e-13+9.5e-7i",
        Less,
        Less,
    );
    test(
        "21990232555523/145071098353755500964741120+i/1048576",
        5,
        10,
        Nearest,
        Nearest,
        "-2.98e-13+9.5e-7i",
        Greater,
        Less,
    );
    test(
        "i/3000000000000000000000000000000",
        5,
        10,
        Floor,
        Ceiling,
        "-5.59e-62+3.336e-31i",
        Less,
        Greater,
    );
    test(
        "i/3000000000000000000000000000000",
        5,
        10,
        Ceiling,
        Floor,
        "-5.35e-62+3.3319e-31i",
        Greater,
        Less,
    );
    test(
        "i/3000000000000000000000000000000",
        5,
        10,
        Down,
        Up,
        "-5.35e-62+3.336e-31i",
        Greater,
        Greater,
    );
    test(
        "i/3000000000000000000000000000000",
        5,
        10,
        Up,
        Down,
        "-5.59e-62+3.3319e-31i",
        Less,
        Less,
    );
    test(
        "i/3000000000000000000000000000000",
        5,
        10,
        Nearest,
        Nearest,
        "-5.59e-62+3.3319e-31i",
        Less,
        Less,
    );
    test(
        "1+i/3000000000000000000000000000000",
        5,
        10,
        Floor,
        Ceiling,
        "1.69+9.0750e-31i",
        Less,
        Greater,
    );
    test(
        "1+i/3000000000000000000000000000000",
        5,
        10,
        Ceiling,
        Floor,
        "1.8+9.060e-31i",
        Greater,
        Less,
    );
    test(
        "1+i/3000000000000000000000000000000",
        5,
        10,
        Down,
        Up,
        "1.69+9.0750e-31i",
        Less,
        Greater,
    );
    test(
        "1+i/3000000000000000000000000000000",
        5,
        10,
        Up,
        Down,
        "1.8+9.060e-31i",
        Greater,
        Less,
    );
    test(
        "1+i/3000000000000000000000000000000",
        5,
        10,
        Nearest,
        Nearest,
        "1.69+9.060e-31i",
        Less,
        Less,
    );
    test(
        "1329227995784915872903807060280344577i/1461501637330902918203684832716283019655932542976",
        5,
        10,
        Floor,
        Ceiling,
        "-4.1e-25+9.1e-13i",
        Less,
        Greater,
    );
    test(
        "1329227995784915872903807060280344577i/1461501637330902918203684832716283019655932542976",
        5,
        10,
        Ceiling,
        Floor,
        "-4.01e-25+9.0861e-13i",
        Greater,
        Less,
    );
    test(
        "1329227995784915872903807060280344577i/1461501637330902918203684832716283019655932542976",
        5,
        10,
        Down,
        Up,
        "-4.01e-25+9.1e-13i",
        Greater,
        Greater,
    );
    test(
        "1329227995784915872903807060280344577i/1461501637330902918203684832716283019655932542976",
        5,
        10,
        Up,
        Down,
        "-4.1e-25+9.0861e-13i",
        Less,
        Less,
    );
    test(
        "1329227995784915872903807060280344577i/1461501637330902918203684832716283019655932542976",
        5,
        10,
        Nearest,
        Nearest,
        "-4.1e-25+9.1e-13i",
        Less,
        Greater,
    );
    test(
        "6821210263296961784362792969i/7500000000000000000000000000000000000000",
        5,
        10,
        Floor,
        Ceiling,
        "-4.1e-25+9.1e-13i",
        Less,
        Greater,
    );
    test(
        "6821210263296961784362792969i/7500000000000000000000000000000000000000",
        5,
        10,
        Ceiling,
        Floor,
        "-4.01e-25+9.0861e-13i",
        Greater,
        Less,
    );
    test(
        "6821210263296961784362792969i/7500000000000000000000000000000000000000",
        5,
        10,
        Down,
        Up,
        "-4.01e-25+9.1e-13i",
        Greater,
        Greater,
    );
    test(
        "6821210263296961784362792969i/7500000000000000000000000000000000000000",
        5,
        10,
        Up,
        Down,
        "-4.1e-25+9.0861e-13i",
        Less,
        Less,
    );
    test(
        "6821210263296961784362792969i/7500000000000000000000000000000000000000",
        5,
        10,
        Nearest,
        Nearest,
        "-4.1e-25+9.1e-13i",
        Less,
        Greater,
    );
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
        "-1.0+2.6401e-868588963807i",
        Less,
        Greater,
    );
    test(
        "-2000000000000+i",
        5,
        10,
        Ceiling,
        Floor,
        "-0.969+2.637e-868588963807i",
        Greater,
        Less,
    );
    test(
        "-2000000000000+i",
        5,
        10,
        Down,
        Up,
        "-0.969+2.6401e-868588963807i",
        Greater,
        Greater,
    );
    test(
        "-2000000000000+i",
        5,
        10,
        Up,
        Down,
        "-1.0+2.637e-868588963807i",
        Less,
        Less,
    );
    test(
        "-2000000000000+i",
        5,
        10,
        Nearest,
        Nearest,
        "-1.0+2.6401e-868588963807i",
        Less,
        Greater,
    );
    // - the real part is so close to -1 that only the sign of cos(b) matters
    test(
        "-12+i",
        10,
        5,
        Floor,
        Ceiling,
        "-1.0+5.25e-6i",
        Less,
        Greater,
    );
    test(
        "-12+i",
        10,
        5,
        Ceiling,
        Floor,
        "-0.99902+5.01e-6i",
        Greater,
        Less,
    );
    test(
        "-12+i",
        10,
        5,
        Down,
        Up,
        "-0.99902+5.25e-6i",
        Greater,
        Greater,
    );
    test("-12+i", 10, 5, Up, Down, "-1.0+5.01e-6i", Less, Less);
    test(
        "-12+i",
        10,
        5,
        Nearest,
        Nearest,
        "-1.0+5.25e-6i",
        Less,
        Greater,
    );
    test(
        "-12-2i",
        10,
        5,
        Floor,
        Ceiling,
        "-1.0020-5.48e-6i",
        Less,
        Greater,
    );
    test(
        "-12-2i",
        10,
        5,
        Ceiling,
        Floor,
        "-1.0-5.7e-6i",
        Greater,
        Less,
    );
    test("-12-2i", 10, 5, Down, Up, "-1.0-5.7e-6i", Greater, Less);
    test("-12-2i", 10, 5, Up, Down, "-1.0020-5.48e-6i", Less, Greater);
    test(
        "-12-2i",
        10,
        5,
        Nearest,
        Nearest,
        "-1.0-5.48e-6i",
        Greater,
        Greater,
    );
    // - the real part is not quite that close to -1
    test(
        "-11+i",
        10,
        5,
        Floor,
        Ceiling,
        "-1.0+0.0000143i",
        Less,
        Greater,
    );
    test(
        "-11+i",
        10,
        5,
        Ceiling,
        Floor,
        "-0.99902+0.0000138i",
        Greater,
        Less,
    );
    test(
        "-11+i",
        10,
        5,
        Down,
        Up,
        "-0.99902+0.0000143i",
        Greater,
        Greater,
    );
    test("-11+i", 10, 5, Up, Down, "-1.0+0.0000138i", Less, Less);
    test(
        "-11+i",
        10,
        5,
        Nearest,
        Nearest,
        "-1.0+0.0000138i",
        Less,
        Less,
    );
    // - the real part is computed using a series
    test(
        "1/200000000000000000000+i/10000000000",
        10,
        5,
        Floor,
        Ceiling,
        "-8.341e-42+1.0e-10i",
        Less,
        Greater,
    );
    test(
        "1/200000000000000000000+i/10000000000",
        10,
        5,
        Ceiling,
        Floor,
        "-8.3293e-42+9.82e-11i",
        Greater,
        Less,
    );
    test(
        "1/200000000000000000000+i/10000000000",
        10,
        5,
        Down,
        Up,
        "-8.3293e-42+1.0e-10i",
        Greater,
        Greater,
    );
    test(
        "1/200000000000000000000+i/10000000000",
        10,
        5,
        Up,
        Down,
        "-8.341e-42+9.82e-11i",
        Less,
        Less,
    );
    test(
        "1/200000000000000000000+i/10000000000",
        10,
        5,
        Nearest,
        Nearest,
        "-8.3293e-42+9.82e-11i",
        Greater,
        Less,
    );
    test(
        "i/10000000000",
        10,
        5,
        Floor,
        Ceiling,
        "-5.003e-21+1.0e-10i",
        Less,
        Greater,
    );
    test(
        "i/10000000000",
        10,
        5,
        Ceiling,
        Floor,
        "-4.9962e-21+9.82e-11i",
        Greater,
        Less,
    );
    test(
        "i/10000000000",
        10,
        5,
        Down,
        Up,
        "-4.9962e-21+1.0e-10i",
        Greater,
        Greater,
    );
    test(
        "i/10000000000",
        10,
        5,
        Up,
        Down,
        "-5.003e-21+9.82e-11i",
        Less,
        Less,
    );
    test(
        "i/10000000000",
        10,
        5,
        Nearest,
        Nearest,
        "-5.003e-21+9.82e-11i",
        Less,
        Less,
    );
    // - the partial sums are extremely close to -b^2/2, which has few bits
    test(
        "i/1267650600228229401496703205376",
        10,
        5,
        Floor,
        Ceiling,
        "-3.1e-61+7.9e-31i",
        Less,
        Greater,
    );
    test(
        "i/1267650600228229401496703205376",
        10,
        5,
        Ceiling,
        Floor,
        "-3.1085e-61+7.64e-31i",
        Greater,
        Less,
    );
    test(
        "i/1267650600228229401496703205376",
        10,
        5,
        Down,
        Up,
        "-3.1085e-61+7.9e-31i",
        Greater,
        Greater,
    );
    test(
        "i/1267650600228229401496703205376",
        10,
        5,
        Up,
        Down,
        "-3.1e-61+7.64e-31i",
        Less,
        Less,
    );
    test(
        "i/1267650600228229401496703205376",
        10,
        5,
        Nearest,
        Nearest,
        "-3.1e-61+7.9e-31i",
        Less,
        Greater,
    );
    // - the real part is computed using a series, and the first approximation is not good enough
    test(
        "178405961588272028345090621633927825701843035/\
        392318858461667547739736838950479151006397215279002157056+i/1048576",
        10,
        5,
        Floor,
        Ceiling,
        "-4.6199e-51+1.01e-6i",
        Less,
        Greater,
    );
    test(
        "178405961588272028345090621633927825701843035/\
        392318858461667547739736838950479151006397215279002157056+i/1048576",
        10,
        5,
        Ceiling,
        Floor,
        "-4.615e-51+9.5e-7i",
        Greater,
        Less,
    );
    test(
        "178405961588272028345090621633927825701843035/\
        392318858461667547739736838950479151006397215279002157056+i/1048576",
        10,
        5,
        Down,
        Up,
        "-4.615e-51+1.01e-6i",
        Greater,
        Greater,
    );
    test(
        "178405961588272028345090621633927825701843035/\
        392318858461667547739736838950479151006397215279002157056+i/1048576",
        10,
        5,
        Up,
        Down,
        "-4.6199e-51+9.5e-7i",
        Less,
        Less,
    );
    test(
        "178405961588272028345090621633927825701843035/\
        392318858461667547739736838950479151006397215279002157056+i/1048576",
        10,
        5,
        Nearest,
        Nearest,
        "-4.615e-51+9.5e-7i",
        Greater,
        Less,
    );
    // - the real part is not computed using a series, and the first approximation is not good
    //   enough
    test(
        "709768996513246085/1152921504606846976+i",
        10,
        5,
        Floor,
        Ceiling,
        "-5.031e-19+1.56i",
        Less,
        Greater,
    );
    test(
        "709768996513246085/1152921504606846976+i",
        10,
        5,
        Ceiling,
        Floor,
        "-5.0229e-19+1.5i",
        Greater,
        Less,
    );
    test(
        "709768996513246085/1152921504606846976+i",
        10,
        5,
        Down,
        Up,
        "-5.0229e-19+1.56i",
        Greater,
        Greater,
    );
    test(
        "709768996513246085/1152921504606846976+i",
        10,
        5,
        Up,
        Down,
        "-5.031e-19+1.5i",
        Less,
        Less,
    );
    test(
        "709768996513246085/1152921504606846976+i",
        10,
        5,
        Nearest,
        Nearest,
        "-5.0229e-19+1.56i",
        Greater,
        Greater,
    );
    // - the first approximation of the real part is 0
    test(
        "186061683821968381858105/302231454903657293676544+i",
        10,
        5,
        Floor,
        Ceiling,
        "-6.079e-26+1.56i",
        Less,
        Greater,
    );
    test(
        "186061683821968381858105/302231454903657293676544+i",
        10,
        5,
        Ceiling,
        Floor,
        "-6.0685e-26+1.5i",
        Greater,
        Less,
    );
    test(
        "186061683821968381858105/302231454903657293676544+i",
        10,
        5,
        Down,
        Up,
        "-6.0685e-26+1.56i",
        Greater,
        Greater,
    );
    test(
        "186061683821968381858105/302231454903657293676544+i",
        10,
        5,
        Up,
        Down,
        "-6.079e-26+1.5i",
        Less,
        Less,
    );
    test(
        "186061683821968381858105/302231454903657293676544+i",
        10,
        5,
        Nearest,
        Nearest,
        "-6.0685e-26+1.56i",
        Greater,
        Greater,
    );
    // - at first, the partial sum is too close to a number with few bits to tell which is greater
    test(
        "5848861041986765091590953872227992313205311881417/\
        6277101735386680763835789423207666416102355444464034512896+i/1048576",
        10,
        5,
        Floor,
        Ceiling,
        "9.3041e-10+1.01e-6i",
        Less,
        Greater,
    );
    test(
        "5848861041986765091590953872227992313205311881417/\
        6277101735386680763835789423207666416102355444464034512896+i/1048576",
        10,
        5,
        Ceiling,
        Floor,
        "9.3e-10+9.5e-7i",
        Greater,
        Less,
    );
    test(
        "5848861041986765091590953872227992313205311881417/\
        6277101735386680763835789423207666416102355444464034512896+i/1048576",
        10,
        5,
        Down,
        Up,
        "9.3041e-10+1.01e-6i",
        Less,
        Greater,
    );
    test(
        "5848861041986765091590953872227992313205311881417/\
        6277101735386680763835789423207666416102355444464034512896+i/1048576",
        10,
        5,
        Up,
        Down,
        "9.3e-10+9.5e-7i",
        Greater,
        Less,
    );
    test(
        "5848861041986765091590953872227992313205311881417/\
        6277101735386680763835789423207666416102355444464034512896+i/1048576",
        10,
        5,
        Nearest,
        Nearest,
        "9.3e-10+9.5e-7i",
        Greater,
        Less,
    );
}

#[test]
fn test_exp_x_minus_1_gaussian_rational_prec() {
    let test =
        |x: &str, prec_re: u64, prec_im: u64, out: &str, o_re_out: Ordering, o_im_out: Ordering| {
            let x = GaussianRational::from_str(x).unwrap();
            for (z, o_re, o_im) in [
                ComplexBigExponentFloat::exp_x_minus_1_gaussian_rational_prec_ref(
                    &x, prec_re, prec_im,
                ),
                ComplexBigExponentFloat::exp_x_minus_1_gaussian_rational_prec(x, prec_re, prec_im),
            ] {
                assert!(z.is_valid());
                assert_eq!(z.to_string(), out);
                assert_eq!(o_re, o_re_out);
                assert_eq!(o_im, o_im_out);
            }
        };
    test("3/5-4i/7", 1, 1, "0.50-1.0i", Less, Less);
    test(
        "3/5-4i/7",
        1,
        100,
        "0.50-0.98546418805553866846206517161679i",
        Less,
        Greater,
    );
    test(
        "3/5-4i/7",
        100,
        1,
        "0.53263735332158253120271140724007-1.0i",
        Less,
        Less,
    );
    test(
        "3/5-4i/7",
        20,
        53,
        "0.53263760-0.98546418805553870i",
        Greater,
        Less,
    );
    test("0", 10, 5, "0.0", Equal, Equal);
    test("1", 10, 5, "1.72", Greater, Equal);
    test("-1", 10, 5, "-0.63184", Greater, Equal);
    test("i", 10, 5, "-0.45947+0.844i", Greater, Greater);
    test("-i", 10, 5, "-0.45947-0.844i", Greater, Less);
    test("2", 10, 5, "6.391", Greater, Equal);
    test("3/5+4i/5", 10, 5, "0.2695+1.31i", Greater, Greater);
    test("-3/4+i", 10, 5, "-0.74512+0.391i", Less, Less);
    test("-3/4-i", 10, 5, "-0.74512-0.391i", Less, Greater);
    test("4/9", 10, 5, "0.55957", Less, Equal);
    test("-4/9", 10, 5, "-0.35889", Less, Equal);
    test("-4i/9", 10, 5, "-0.09717-0.44i", Less, Less);
    test("1/3", 10, 5, "0.3955", Less, Equal);
    test("-1/3", 10, 5, "-0.28369", Less, Equal);
    test("2i/3", 10, 5, "-0.21411+0.62i", Greater, Greater);
    test("-1/3+i/3", 10, 5, "-0.32275+0.234i", Greater, Less);
    test("-1/3-i/3", 10, 5, "-0.32275-0.234i", Greater, Greater);
    test("100/3-1000i/7", 10, 5, "-2.5529e13+2.99e14i", Less, Greater);
    test(
        "1/10000000000000000000000000000000000000000-i/3",
        10,
        5,
        "-0.05505-0.328i",
        Less,
        Less,
    );
    test(
        "-1/3+i/10000000000000000000000000000000000000000",
        10,
        5,
        "-0.28369+7.17e-41i",
        Less,
        Greater,
    );
    test("i/1099511627776", 5, 10, "-4.1e-25+9.1e-13i", Less, Greater);
    test(
        "-1/1099511627776-i/1099511627776",
        5,
        10,
        "-9.1e-13-9.1e-13i",
        Less,
        Less,
    );
    test(
        "1/7253554917687775048237056+i/1099511627776",
        5,
        10,
        "-2.71e-25+9.1e-13i",
        Greater,
        Greater,
    );
    test(
        "1/3626777458843887524118528-i/1099511627776",
        5,
        10,
        "-1.36e-25-9.1e-13i",
        Greater,
        Greater,
    );
    test(
        "1/1099511627776+i/1099511627776",
        5,
        10,
        "9.1e-13+9.1e-13i",
        Greater,
        Less,
    );
    test(
        "4947802324993/10880332376531662572355584+i/1048576",
        5,
        10,
        "2.3e-26+9.5e-7i",
        Less,
        Less,
    );
    test(
        "21990232555523/145071098353755500964741120+i/1048576",
        5,
        10,
        "-2.98e-13+9.5e-7i",
        Greater,
        Less,
    );
    test(
        "i/3000000000000000000000000000000",
        5,
        10,
        "-5.59e-62+3.3319e-31i",
        Less,
        Less,
    );
    test(
        "1+i/3000000000000000000000000000000",
        5,
        10,
        "1.69+9.060e-31i",
        Less,
        Less,
    );
    test(
        "1329227995784915872903807060280344577i/1461501637330902918203684832716283019655932542976",
        5,
        10,
        "-4.1e-25+9.1e-13i",
        Less,
        Greater,
    );
    test(
        "6821210263296961784362792969i/7500000000000000000000000000000000000000",
        5,
        10,
        "-4.1e-25+9.1e-13i",
        Less,
        Greater,
    );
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
        "-1.0+2.6401e-868588963807i",
        Less,
        Greater,
    );
}

#[test]
#[should_panic]
fn exp_x_minus_1_gaussian_rational_prec_round_fail_1() {
    ComplexBigExponentFloat::exp_x_minus_1_gaussian_rational_prec_round(
        GaussianRational::from_str("3/5-4i/7").unwrap(),
        0,
        10,
        Floor,
        Floor,
    );
}

#[test]
#[should_panic]
fn exp_x_minus_1_gaussian_rational_prec_round_ref_fail_1() {
    ComplexBigExponentFloat::exp_x_minus_1_gaussian_rational_prec_round_ref(
        &GaussianRational::from_str("3/5-4i/7").unwrap(),
        0,
        10,
        Floor,
        Floor,
    );
}

#[test]
#[should_panic]
fn exp_x_minus_1_gaussian_rational_prec_round_fail_2() {
    ComplexBigExponentFloat::exp_x_minus_1_gaussian_rational_prec_round(
        GaussianRational::from_str("3/5-4i/7").unwrap(),
        10,
        0,
        Floor,
        Floor,
    );
}

#[test]
#[should_panic]
fn exp_x_minus_1_gaussian_rational_prec_round_ref_fail_2() {
    ComplexBigExponentFloat::exp_x_minus_1_gaussian_rational_prec_round_ref(
        &GaussianRational::from_str("3/5-4i/7").unwrap(),
        10,
        0,
        Floor,
        Floor,
    );
}

#[test]
#[should_panic]
fn exp_x_minus_1_gaussian_rational_prec_round_fail_3() {
    ComplexBigExponentFloat::exp_x_minus_1_gaussian_rational_prec_round(
        GaussianRational::from_str("3/5-4i/7").unwrap(),
        5,
        5,
        Exact,
        Floor,
    );
}

#[test]
#[should_panic]
fn exp_x_minus_1_gaussian_rational_prec_round_ref_fail_3() {
    ComplexBigExponentFloat::exp_x_minus_1_gaussian_rational_prec_round_ref(
        &GaussianRational::from_str("3/5-4i/7").unwrap(),
        5,
        5,
        Exact,
        Floor,
    );
}

#[test]
#[should_panic]
fn exp_x_minus_1_gaussian_rational_prec_round_fail_4() {
    ComplexBigExponentFloat::exp_x_minus_1_gaussian_rational_prec_round(
        GaussianRational::from_str("3/5-4i/7").unwrap(),
        5,
        5,
        Floor,
        Exact,
    );
}

#[test]
#[should_panic]
fn exp_x_minus_1_gaussian_rational_prec_round_ref_fail_4() {
    ComplexBigExponentFloat::exp_x_minus_1_gaussian_rational_prec_round_ref(
        &GaussianRational::from_str("3/5-4i/7").unwrap(),
        5,
        5,
        Floor,
        Exact,
    );
}

#[test]
#[should_panic]
fn exp_x_minus_1_gaussian_rational_prec_fail_1() {
    ComplexBigExponentFloat::exp_x_minus_1_gaussian_rational_prec(
        GaussianRational::from_str("3/5-4i/7").unwrap(),
        0,
        10,
    );
}

#[test]
#[should_panic]
fn exp_x_minus_1_gaussian_rational_prec_ref_fail_1() {
    ComplexBigExponentFloat::exp_x_minus_1_gaussian_rational_prec_ref(
        &GaussianRational::from_str("3/5-4i/7").unwrap(),
        0,
        10,
    );
}

#[test]
#[should_panic]
fn exp_x_minus_1_gaussian_rational_prec_fail_2() {
    ComplexBigExponentFloat::exp_x_minus_1_gaussian_rational_prec(
        GaussianRational::from_str("3/5-4i/7").unwrap(),
        10,
        0,
    );
}

#[test]
#[should_panic]
fn exp_x_minus_1_gaussian_rational_prec_ref_fail_2() {
    ComplexBigExponentFloat::exp_x_minus_1_gaussian_rational_prec_ref(
        &GaussianRational::from_str("3/5-4i/7").unwrap(),
        10,
        0,
    );
}

#[allow(clippy::needless_pass_by_value)]
fn exp_x_minus_1_gaussian_rational_prec_round_helper(
    (x, prec_re, prec_im, rm_re, rm_im): (GaussianRational, u64, u64, RoundingMode, RoundingMode),
) {
    let (z, o_re, o_im) = ComplexBigExponentFloat::exp_x_minus_1_gaussian_rational_prec_round_ref(
        &x, prec_re, prec_im, rm_re, rm_im,
    );
    assert!(z.is_valid());
    let (z_alt, o_re_alt, o_im_alt) =
        ComplexBigExponentFloat::exp_x_minus_1_gaussian_rational_prec_round(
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
            bound(&a, &cos, &BigExponentFloat::ONE, prec_re, rm_re, Floor),
            bound(&a, &cos, &BigExponentFloat::ONE, prec_re, rm_re, Ceiling),
        );
        check_part(
            &z.imaginary,
            o_im,
            bound(&a, &sin, &BigExponentFloat::ZERO, prec_im, rm_im, Floor),
            bound(&a, &sin, &BigExponentFloat::ZERO, prec_im, rm_im, Ceiling),
        );
    }
    // - agrees with the function of a `ComplexBigExponentFloat`, if the input can be converted
    //   exactly
    let y_exact = GaussianRational::from(x.numerator_ref());
    let y_float = ComplexBigExponentFloat::from(x.numerator_ref());
    if rm_re != Exact && rm_im != Exact {
        let (z_1, o_re_1, o_im_1) =
            ComplexBigExponentFloat::exp_x_minus_1_gaussian_rational_prec_round_ref(
                &y_exact, prec_re, prec_im, rm_re, rm_im,
            );
        let (z_2, o_re_2, o_im_2) =
            y_float.exp_x_minus_1_prec_round_ref(prec_re, prec_im, rm_re, rm_im);
        assert_eq!(
            ComparableComplexBigExponentFloatRef(&z_1),
            ComparableComplexBigExponentFloatRef(&z_2)
        );
        assert_eq!(o_re_1, o_re_2);
        assert_eq!(o_im_1, o_im_2);
    }
    // - the result for the conjugate is the conjugate of the result
    if x.numerator_ref().imaginary != 0u32 {
        let (z_alt, o_re_alt, o_im_alt) =
            ComplexBigExponentFloat::exp_x_minus_1_gaussian_rational_prec_round(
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
fn exp_x_minus_1_gaussian_rational_prec_round_properties() {
    gaussian_rational_part_precs_and_rms_gen_var_4()
        .test_properties(exp_x_minus_1_gaussian_rational_prec_round_helper);
}

#[allow(clippy::needless_pass_by_value)]
fn exp_x_minus_1_gaussian_rational_prec_helper(
    (x, prec_re, prec_im): (GaussianRational, u64, u64),
) {
    let (z, o_re, o_im) =
        ComplexBigExponentFloat::exp_x_minus_1_gaussian_rational_prec_ref(&x, prec_re, prec_im);
    assert!(z.is_valid());
    let (z_alt, o_re_alt, o_im_alt) =
        ComplexBigExponentFloat::exp_x_minus_1_gaussian_rational_prec(x.clone(), prec_re, prec_im);
    assert_eq!(
        ComparableComplexBigExponentFloatRef(&z_alt),
        ComparableComplexBigExponentFloatRef(&z)
    );
    assert_eq!(o_re_alt, o_re);
    assert_eq!(o_im_alt, o_im);
    let (z_alt, o_re_alt, o_im_alt) =
        ComplexBigExponentFloat::exp_x_minus_1_gaussian_rational_prec_round_ref(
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
fn exp_x_minus_1_gaussian_rational_prec_properties() {
    gaussian_rational_part_precs_gen().test_properties(exp_x_minus_1_gaussian_rational_prec_helper);
}
