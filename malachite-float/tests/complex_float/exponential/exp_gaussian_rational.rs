// Copyright © 2026 Mikhail Hogrefe
//
// This file is part of Malachite.
//
// Malachite is free software: you can redistribute it and/or modify it under the terms of the GNU
// Lesser General Public License (LGPL) as published by the Free Software Foundation; either version
// 3 of the License, or (at your option) any later version. See <https://www.gnu.org/licenses/>.

use core::str::FromStr;
use malachite_base::num::arithmetic::traits::Conjugate;
use malachite_base::num::comparison::traits::PartialOrdAbs;
use malachite_base::rounding_modes::RoundingMode::{self, *};
use malachite_float::complex_big_exponent_float::ComparableComplexBigExponentFloatRef;
use malachite_float::test_util::generators::{
    gaussian_rational_part_precs_and_rms_gen_var_4, gaussian_rational_part_precs_gen,
};
use malachite_float::{ComparableComplexFloatRef, ComplexBigExponentFloat, ComplexFloat};
use malachite_q::gaussian_rational::GaussianRational;
use std::cmp::Ordering::{self, *};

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
            ComplexFloat::exp_gaussian_rational_prec_round_ref(&x, prec_re, prec_im, rm_re, rm_im),
            ComplexFloat::exp_gaussian_rational_prec_round(x, prec_re, prec_im, rm_re, rm_im),
        ] {
            assert!(z.is_valid());
            assert_eq!(ComparableComplexFloatRef(&z).to_string(), out);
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
        "1.0#1-0.50#1i",
        Less,
        Greater,
    );
    test(
        "3/5-4i/7",
        1,
        1,
        Ceiling,
        Floor,
        "2.0#1-1.0#1i",
        Greater,
        Less,
    );
    test("3/5-4i/7", 1, 1, Down, Up, "1.0#1-1.0#1i", Less, Less);
    test(
        "3/5-4i/7",
        1,
        1,
        Up,
        Down,
        "2.0#1-0.50#1i",
        Greater,
        Greater,
    );
    test(
        "3/5-4i/7",
        1,
        1,
        Nearest,
        Nearest,
        "2.0#1-1.0#1i",
        Greater,
        Less,
    );
    test(
        "3/5-4i/7",
        1,
        100,
        Floor,
        Ceiling,
        "1.0#1-0.98546418805553866846206517161679#100i",
        Less,
        Greater,
    );
    test(
        "3/5-4i/7",
        1,
        100,
        Ceiling,
        Floor,
        "2.0#1-0.98546418805553866846206517161758#100i",
        Greater,
        Less,
    );
    test(
        "3/5-4i/7",
        1,
        100,
        Down,
        Up,
        "1.0#1-0.98546418805553866846206517161758#100i",
        Less,
        Less,
    );
    test(
        "3/5-4i/7",
        1,
        100,
        Up,
        Down,
        "2.0#1-0.98546418805553866846206517161679#100i",
        Greater,
        Greater,
    );
    test(
        "3/5-4i/7",
        1,
        100,
        Nearest,
        Nearest,
        "2.0#1-0.98546418805553866846206517161679#100i",
        Greater,
        Greater,
    );
    test(
        "3/5-4i/7",
        100,
        1,
        Floor,
        Ceiling,
        "1.5326373533215825312027114072393#100-0.50#1i",
        Less,
        Greater,
    );
    test(
        "3/5-4i/7",
        100,
        1,
        Ceiling,
        Floor,
        "1.5326373533215825312027114072409#100-1.0#1i",
        Greater,
        Less,
    );
    test(
        "3/5-4i/7",
        100,
        1,
        Down,
        Up,
        "1.5326373533215825312027114072393#100-1.0#1i",
        Less,
        Less,
    );
    test(
        "3/5-4i/7",
        100,
        1,
        Up,
        Down,
        "1.5326373533215825312027114072409#100-0.50#1i",
        Greater,
        Greater,
    );
    test(
        "3/5-4i/7",
        100,
        1,
        Nearest,
        Nearest,
        "1.5326373533215825312027114072409#100-1.0#1i",
        Greater,
        Less,
    );
    test(
        "3/5-4i/7",
        20,
        53,
        Floor,
        Ceiling,
        "1.5326366#20-0.98546418805553859#53i",
        Less,
        Greater,
    );
    test(
        "3/5-4i/7",
        20,
        53,
        Ceiling,
        Floor,
        "1.5326385#20-0.98546418805553870#53i",
        Greater,
        Less,
    );
    test(
        "3/5-4i/7",
        20,
        53,
        Down,
        Up,
        "1.5326366#20-0.98546418805553870#53i",
        Less,
        Less,
    );
    test(
        "3/5-4i/7",
        20,
        53,
        Up,
        Down,
        "1.5326385#20-0.98546418805553859#53i",
        Greater,
        Greater,
    );
    test(
        "3/5-4i/7",
        20,
        53,
        Nearest,
        Nearest,
        "1.5326366#20-0.98546418805553870#53i",
        Less,
        Less,
    );
    test("0", 10, 5, Nearest, Floor, "1.0000#10", Equal, Equal);
    test("0", 10, 5, Ceiling, Nearest, "1.0000#10", Equal, Equal);
    test("1", 10, 5, Nearest, Floor, "2.7188#10", Greater, Equal);
    test("1", 10, 5, Ceiling, Nearest, "2.7188#10", Greater, Equal);
    test("-1", 10, 5, Nearest, Floor, "0.36768#10", Less, Equal);
    test("-1", 10, 5, Ceiling, Nearest, "0.36816#10", Greater, Equal);
    test(
        "i",
        10,
        5,
        Nearest,
        Floor,
        "0.54004#10+0.812#5i",
        Less,
        Less,
    );
    test(
        "i",
        10,
        5,
        Ceiling,
        Nearest,
        "0.54102#10+0.844#5i",
        Greater,
        Greater,
    );
    test(
        "-i",
        10,
        5,
        Nearest,
        Floor,
        "0.54004#10-0.844#5i",
        Less,
        Less,
    );
    test(
        "-i",
        10,
        5,
        Ceiling,
        Nearest,
        "0.54102#10-0.844#5i",
        Greater,
        Less,
    );
    test("2", 10, 5, Nearest, Floor, "7.3906#10", Greater, Equal);
    test("2", 10, 5, Ceiling, Nearest, "7.3906#10", Greater, Equal);
    test(
        "3/5+4i/5",
        10,
        5,
        Nearest,
        Floor,
        "1.2695#10+1.25#5i",
        Greater,
        Less,
    );
    test(
        "3/5+4i/5",
        10,
        5,
        Ceiling,
        Nearest,
        "1.2695#10+1.31#5i",
        Greater,
        Greater,
    );
    test(
        "-3/4+i",
        10,
        5,
        Nearest,
        Floor,
        "0.25537#10+0.391#5i",
        Greater,
        Less,
    );
    test(
        "-3/4+i",
        10,
        5,
        Ceiling,
        Nearest,
        "0.25537#10+0.391#5i",
        Greater,
        Less,
    );
    test(
        "-3/4-i",
        10,
        5,
        Nearest,
        Floor,
        "0.25537#10-0.406#5i",
        Greater,
        Less,
    );
    test(
        "-3/4-i",
        10,
        5,
        Ceiling,
        Nearest,
        "0.25537#10-0.391#5i",
        Greater,
        Greater,
    );
    test("4/9", 10, 5, Nearest, Floor, "1.5605#10", Greater, Equal);
    test("4/9", 10, 5, Ceiling, Nearest, "1.5605#10", Greater, Equal);
    test("-4/9", 10, 5, Nearest, Floor, "0.64160#10", Greater, Equal);
    test(
        "-4/9",
        10,
        5,
        Ceiling,
        Nearest,
        "0.64160#10",
        Greater,
        Equal,
    );
    test(
        "-4i/9",
        10,
        5,
        Nearest,
        Floor,
        "0.90332#10-0.438#5i",
        Greater,
        Less,
    );
    test(
        "-4i/9",
        10,
        5,
        Ceiling,
        Nearest,
        "0.90332#10-0.438#5i",
        Greater,
        Less,
    );
    test("1/3", 10, 5, Nearest, Floor, "1.3965#10", Greater, Equal);
    test("1/3", 10, 5, Ceiling, Nearest, "1.3965#10", Greater, Equal);
    test("-1/3", 10, 5, Nearest, Floor, "0.71680#10", Greater, Equal);
    test(
        "-1/3",
        10,
        5,
        Ceiling,
        Nearest,
        "0.71680#10",
        Greater,
        Equal,
    );
    test(
        "2i/3",
        10,
        5,
        Nearest,
        Floor,
        "0.78613#10+0.594#5i",
        Greater,
        Less,
    );
    test(
        "2i/3",
        10,
        5,
        Ceiling,
        Nearest,
        "0.78613#10+0.625#5i",
        Greater,
        Greater,
    );
    test(
        "-1/3+i/3",
        10,
        5,
        Nearest,
        Floor,
        "0.67676#10+0.234#5i",
        Less,
        Less,
    );
    test(
        "-1/3+i/3",
        10,
        5,
        Ceiling,
        Nearest,
        "0.67773#10+0.234#5i",
        Greater,
        Less,
    );
    test(
        "-1/3-i/3",
        10,
        5,
        Nearest,
        Floor,
        "0.67676#10-0.242#5i",
        Less,
        Less,
    );
    test(
        "-1/3-i/3",
        10,
        5,
        Ceiling,
        Nearest,
        "0.67773#10-0.234#5i",
        Greater,
        Greater,
    );
    test(
        "100/3-1000i/7",
        10,
        5,
        Nearest,
        Floor,
        "-2.5529e13#10+2.81e14#5i",
        Less,
        Less,
    );
    test(
        "100/3-1000i/7",
        10,
        5,
        Ceiling,
        Nearest,
        "-2.5495e13#10+2.99e14#5i",
        Greater,
        Greater,
    );
    test(
        "1/10000000000000000000000000000000000000000-i/3",
        10,
        5,
        Nearest,
        Floor,
        "0.94531#10-0.328#5i",
        Greater,
        Less,
    );
    test(
        "1/10000000000000000000000000000000000000000-i/3",
        10,
        5,
        Ceiling,
        Nearest,
        "0.94531#10-0.328#5i",
        Greater,
        Less,
    );
    test(
        "-1/3+i/10000000000000000000000000000000000000000",
        10,
        5,
        Nearest,
        Floor,
        "0.71680#10+6.89e-41#5i",
        Greater,
        Less,
    );
    test(
        "-1/3+i/10000000000000000000000000000000000000000",
        10,
        5,
        Ceiling,
        Nearest,
        "0.71680#10+7.17e-41#5i",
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
        "0.969#5+9.0949e-13#10i",
        Less,
        Greater,
    );
    test(
        "i/1099511627776",
        5,
        10,
        Ceiling,
        Floor,
        "1.00#5+9.0861e-13#10i",
        Greater,
        Less,
    );
    test(
        "i/1099511627776",
        5,
        10,
        Down,
        Up,
        "0.969#5+9.0949e-13#10i",
        Less,
        Greater,
    );
    test(
        "i/1099511627776",
        5,
        10,
        Up,
        Down,
        "1.00#5+9.0861e-13#10i",
        Greater,
        Less,
    );
    test(
        "i/1099511627776",
        5,
        10,
        Nearest,
        Nearest,
        "1.00#5+9.0949e-13#10i",
        Greater,
        Greater,
    );
    test(
        "-1/1099511627776-i/1099511627776",
        5,
        10,
        Floor,
        Ceiling,
        "0.969#5-9.0861e-13#10i",
        Less,
        Greater,
    );
    test(
        "-1/1099511627776-i/1099511627776",
        5,
        10,
        Ceiling,
        Floor,
        "1.00#5-9.0949e-13#10i",
        Greater,
        Less,
    );
    test(
        "-1/1099511627776-i/1099511627776",
        5,
        10,
        Down,
        Up,
        "0.969#5-9.0949e-13#10i",
        Less,
        Less,
    );
    test(
        "-1/1099511627776-i/1099511627776",
        5,
        10,
        Up,
        Down,
        "1.00#5-9.0861e-13#10i",
        Greater,
        Greater,
    );
    test(
        "-1/1099511627776-i/1099511627776",
        5,
        10,
        Nearest,
        Nearest,
        "1.00#5-9.0949e-13#10i",
        Greater,
        Less,
    );
    test(
        "1/7253554917687775048237056+i/1099511627776",
        5,
        10,
        Floor,
        Ceiling,
        "0.969#5+9.0949e-13#10i",
        Less,
        Greater,
    );
    test(
        "1/7253554917687775048237056+i/1099511627776",
        5,
        10,
        Ceiling,
        Floor,
        "1.00#5+9.0861e-13#10i",
        Greater,
        Less,
    );
    test(
        "1/7253554917687775048237056+i/1099511627776",
        5,
        10,
        Down,
        Up,
        "0.969#5+9.0949e-13#10i",
        Less,
        Greater,
    );
    test(
        "1/7253554917687775048237056+i/1099511627776",
        5,
        10,
        Up,
        Down,
        "1.00#5+9.0861e-13#10i",
        Greater,
        Less,
    );
    test(
        "1/7253554917687775048237056+i/1099511627776",
        5,
        10,
        Nearest,
        Nearest,
        "1.00#5+9.0949e-13#10i",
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
        "0.969#5-9.0949e-13#10i",
        Less,
        Greater,
    );
    test(
        "1/3626777458843887524118528-i/1099511627776",
        5,
        10,
        Ceiling,
        Floor,
        "1.00#5-9.1127e-13#10i",
        Greater,
        Less,
    );
    test(
        "1/3626777458843887524118528-i/1099511627776",
        5,
        10,
        Down,
        Up,
        "0.969#5-9.1127e-13#10i",
        Less,
        Less,
    );
    test(
        "1/3626777458843887524118528-i/1099511627776",
        5,
        10,
        Up,
        Down,
        "1.00#5-9.0949e-13#10i",
        Greater,
        Greater,
    );
    test(
        "1/3626777458843887524118528-i/1099511627776",
        5,
        10,
        Nearest,
        Nearest,
        "1.00#5-9.0949e-13#10i",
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
        "1.00#5+9.1127e-13#10i",
        Less,
        Greater,
    );
    test(
        "1/1099511627776+i/1099511627776",
        5,
        10,
        Ceiling,
        Floor,
        "1.06#5+9.0949e-13#10i",
        Greater,
        Less,
    );
    test(
        "1/1099511627776+i/1099511627776",
        5,
        10,
        Down,
        Up,
        "1.00#5+9.1127e-13#10i",
        Less,
        Greater,
    );
    test(
        "1/1099511627776+i/1099511627776",
        5,
        10,
        Up,
        Down,
        "1.06#5+9.0949e-13#10i",
        Greater,
        Less,
    );
    test(
        "1/1099511627776+i/1099511627776",
        5,
        10,
        Nearest,
        Nearest,
        "1.00#5+9.0949e-13#10i",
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
        "1.00#5+9.5554e-7#10i",
        Less,
        Greater,
    );
    test(
        "4947802324993/10880332376531662572355584+i/1048576",
        5,
        10,
        Ceiling,
        Floor,
        "1.06#5+9.5367e-7#10i",
        Greater,
        Less,
    );
    test(
        "4947802324993/10880332376531662572355584+i/1048576",
        5,
        10,
        Down,
        Up,
        "1.00#5+9.5554e-7#10i",
        Less,
        Greater,
    );
    test(
        "4947802324993/10880332376531662572355584+i/1048576",
        5,
        10,
        Up,
        Down,
        "1.06#5+9.5367e-7#10i",
        Greater,
        Less,
    );
    test(
        "4947802324993/10880332376531662572355584+i/1048576",
        5,
        10,
        Nearest,
        Nearest,
        "1.00#5+9.5367e-7#10i",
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
        "0.969#5+9.5554e-7#10i",
        Less,
        Greater,
    );
    test(
        "21990232555523/145071098353755500964741120+i/1048576",
        5,
        10,
        Ceiling,
        Floor,
        "1.00#5+9.5367e-7#10i",
        Greater,
        Less,
    );
    test(
        "21990232555523/145071098353755500964741120+i/1048576",
        5,
        10,
        Down,
        Up,
        "0.969#5+9.5554e-7#10i",
        Less,
        Greater,
    );
    test(
        "21990232555523/145071098353755500964741120+i/1048576",
        5,
        10,
        Up,
        Down,
        "1.00#5+9.5367e-7#10i",
        Greater,
        Less,
    );
    test(
        "21990232555523/145071098353755500964741120+i/1048576",
        5,
        10,
        Nearest,
        Nearest,
        "1.00#5+9.5367e-7#10i",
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
        "0.969#5+3.3357e-31#10i",
        Less,
        Greater,
    );
    test(
        "i/3000000000000000000000000000000",
        5,
        10,
        Ceiling,
        Floor,
        "1.00#5+3.3319e-31#10i",
        Greater,
        Less,
    );
    test(
        "i/3000000000000000000000000000000",
        5,
        10,
        Down,
        Up,
        "0.969#5+3.3357e-31#10i",
        Less,
        Greater,
    );
    test(
        "i/3000000000000000000000000000000",
        5,
        10,
        Up,
        Down,
        "1.00#5+3.3319e-31#10i",
        Greater,
        Less,
    );
    test(
        "i/3000000000000000000000000000000",
        5,
        10,
        Nearest,
        Nearest,
        "1.00#5+3.3319e-31#10i",
        Greater,
        Less,
    );
    test(
        "1+i/3000000000000000000000000000000",
        5,
        10,
        Floor,
        Ceiling,
        "2.62#5+9.0750e-31#10i",
        Less,
        Greater,
    );
    test(
        "1+i/3000000000000000000000000000000",
        5,
        10,
        Ceiling,
        Floor,
        "2.75#5+9.0596e-31#10i",
        Greater,
        Less,
    );
    test(
        "1+i/3000000000000000000000000000000",
        5,
        10,
        Down,
        Up,
        "2.62#5+9.0750e-31#10i",
        Less,
        Greater,
    );
    test(
        "1+i/3000000000000000000000000000000",
        5,
        10,
        Up,
        Down,
        "2.75#5+9.0596e-31#10i",
        Greater,
        Less,
    );
    test(
        "1+i/3000000000000000000000000000000",
        5,
        10,
        Nearest,
        Nearest,
        "2.75#5+9.0596e-31#10i",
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
        "0.969#5+9.0949e-13#10i",
        Less,
        Greater,
    );
    test(
        "1329227995784915872903807060280344577i/1461501637330902918203684832716283019655932542976",
        5,
        10,
        Ceiling,
        Floor,
        "1.00#5+9.0861e-13#10i",
        Greater,
        Less,
    );
    test(
        "1329227995784915872903807060280344577i/1461501637330902918203684832716283019655932542976",
        5,
        10,
        Down,
        Up,
        "0.969#5+9.0949e-13#10i",
        Less,
        Greater,
    );
    test(
        "1329227995784915872903807060280344577i/1461501637330902918203684832716283019655932542976",
        5,
        10,
        Up,
        Down,
        "1.00#5+9.0861e-13#10i",
        Greater,
        Less,
    );
    test(
        "1329227995784915872903807060280344577i/1461501637330902918203684832716283019655932542976",
        5,
        10,
        Nearest,
        Nearest,
        "1.00#5+9.0949e-13#10i",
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
        "0.969#5+9.0949e-13#10i",
        Less,
        Greater,
    );
    test(
        "6821210263296961784362792969i/7500000000000000000000000000000000000000",
        5,
        10,
        Ceiling,
        Floor,
        "1.00#5+9.0861e-13#10i",
        Greater,
        Less,
    );
    test(
        "6821210263296961784362792969i/7500000000000000000000000000000000000000",
        5,
        10,
        Down,
        Up,
        "0.969#5+9.0949e-13#10i",
        Less,
        Greater,
    );
    test(
        "6821210263296961784362792969i/7500000000000000000000000000000000000000",
        5,
        10,
        Up,
        Down,
        "1.00#5+9.0861e-13#10i",
        Greater,
        Less,
    );
    test(
        "6821210263296961784362792969i/7500000000000000000000000000000000000000",
        5,
        10,
        Nearest,
        Nearest,
        "1.00#5+9.0949e-13#10i",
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
        "2.03e323228496#5+Infinity*i",
        Less,
        Greater,
    );
    test(
        "2000000000000+i",
        5,
        10,
        Ceiling,
        Floor,
        "Infinity+2.0965e323228496#10i",
        Greater,
        Less,
    );
    test(
        "2000000000000+i",
        5,
        10,
        Down,
        Up,
        "2.03e323228496#5+Infinity*i",
        Less,
        Greater,
    );
    test(
        "2000000000000+i",
        5,
        10,
        Up,
        Down,
        "Infinity+2.0965e323228496#10i",
        Greater,
        Less,
    );
    test(
        "2000000000000+i",
        5,
        10,
        Nearest,
        Nearest,
        "Infinity+Infinity*i",
        Greater,
        Greater,
    );
    test(
        "-2000000000000+i",
        5,
        10,
        Floor,
        Ceiling,
        "2.3826e-323228497#10i",
        Less,
        Greater,
    );
    test(
        "-2000000000000+i",
        5,
        10,
        Ceiling,
        Floor,
        "2.38e-323228497#5",
        Greater,
        Less,
    );
    test(
        "-2000000000000+i",
        5,
        10,
        Down,
        Up,
        "2.3826e-323228497#10i",
        Less,
        Greater,
    );
    test(
        "-2000000000000+i",
        5,
        10,
        Up,
        Down,
        "2.38e-323228497#5",
        Greater,
        Less,
    );
    test(
        "-2000000000000+i",
        5,
        10,
        Nearest,
        Nearest,
        "0.0",
        Less,
        Less,
    );
}

#[test]
fn test_exp_gaussian_rational_prec() {
    let test =
        |x: &str, prec_re: u64, prec_im: u64, out: &str, o_re_out: Ordering, o_im_out: Ordering| {
            let x = GaussianRational::from_str(x).unwrap();
            for (z, o_re, o_im) in [
                ComplexFloat::exp_gaussian_rational_prec_ref(&x, prec_re, prec_im),
                ComplexFloat::exp_gaussian_rational_prec(x, prec_re, prec_im),
            ] {
                assert!(z.is_valid());
                assert_eq!(ComparableComplexFloatRef(&z).to_string(), out);
                assert_eq!(o_re, o_re_out);
                assert_eq!(o_im, o_im_out);
            }
        };
    test("3/5-4i/7", 1, 1, "2.0#1-1.0#1i", Greater, Less);
    test(
        "3/5-4i/7",
        1,
        100,
        "2.0#1-0.98546418805553866846206517161679#100i",
        Greater,
        Greater,
    );
    test(
        "3/5-4i/7",
        100,
        1,
        "1.5326373533215825312027114072409#100-1.0#1i",
        Greater,
        Less,
    );
    test(
        "3/5-4i/7",
        20,
        53,
        "1.5326366#20-0.98546418805553870#53i",
        Less,
        Less,
    );
    test("0", 10, 5, "1.0000#10", Equal, Equal);
    test("1", 10, 5, "2.7188#10", Greater, Equal);
    test("-1", 10, 5, "0.36768#10", Less, Equal);
    test("i", 10, 5, "0.54004#10+0.844#5i", Less, Greater);
    test("-i", 10, 5, "0.54004#10-0.844#5i", Less, Less);
    test("2", 10, 5, "7.3906#10", Greater, Equal);
    test("3/5+4i/5", 10, 5, "1.2695#10+1.31#5i", Greater, Greater);
    test("-3/4+i", 10, 5, "0.25537#10+0.391#5i", Greater, Less);
    test("-3/4-i", 10, 5, "0.25537#10-0.391#5i", Greater, Greater);
    test("4/9", 10, 5, "1.5605#10", Greater, Equal);
    test("-4/9", 10, 5, "0.64160#10", Greater, Equal);
    test("-4i/9", 10, 5, "0.90332#10-0.438#5i", Greater, Less);
    test("1/3", 10, 5, "1.3965#10", Greater, Equal);
    test("-1/3", 10, 5, "0.71680#10", Greater, Equal);
    test("2i/3", 10, 5, "0.78613#10+0.625#5i", Greater, Greater);
    test("-1/3+i/3", 10, 5, "0.67676#10+0.234#5i", Less, Less);
    test("-1/3-i/3", 10, 5, "0.67676#10-0.234#5i", Less, Greater);
    test(
        "100/3-1000i/7",
        10,
        5,
        "-2.5529e13#10+2.99e14#5i",
        Less,
        Greater,
    );
    test(
        "1/10000000000000000000000000000000000000000-i/3",
        10,
        5,
        "0.94531#10-0.328#5i",
        Greater,
        Less,
    );
    test(
        "-1/3+i/10000000000000000000000000000000000000000",
        10,
        5,
        "0.71680#10+7.17e-41#5i",
        Greater,
        Greater,
    );
    // - exceeds_limit(a, b, 2) and exceeds_limit(a, b, 6) are Some(false)
    test(
        "i/1099511627776",
        5,
        10,
        "1.00#5+9.0949e-13#10i",
        Greater,
        Greater,
    );
    test(
        "-1/1099511627776-i/1099511627776",
        5,
        10,
        "1.00#5-9.0949e-13#10i",
        Greater,
        Less,
    );
    test(
        "1/7253554917687775048237056+i/1099511627776",
        5,
        10,
        "1.00#5+9.0949e-13#10i",
        Greater,
        Greater,
    );
    // - exceeds_limit(a, b, 2) is Some(false) and exceeds_limit(a, b, 6) is Some(true)
    test(
        "1/3626777458843887524118528-i/1099511627776",
        5,
        10,
        "1.00#5-9.0949e-13#10i",
        Greater,
        Greater,
    );
    // - exceeds_limit(a, b, 2) is Some(true)
    test(
        "1/1099511627776+i/1099511627776",
        5,
        10,
        "1.00#5+9.0949e-13#10i",
        Less,
        Less,
    );
    // - exceeds_limit(a, b, 2) is None
    test(
        "4947802324993/10880332376531662572355584+i/1048576",
        5,
        10,
        "1.00#5+9.5367e-7#10i",
        Less,
        Less,
    );
    // - exceeds_limit(a, b, 6) is None
    test(
        "21990232555523/145071098353755500964741120+i/1048576",
        5,
        10,
        "1.00#5+9.5367e-7#10i",
        Greater,
        Less,
    );
    // - the imaginary part of the input is tiny, but not dyadic
    test(
        "i/3000000000000000000000000000000",
        5,
        10,
        "1.00#5+3.3319e-31#10i",
        Greater,
        Less,
    );
    test(
        "1+i/3000000000000000000000000000000",
        5,
        10,
        "2.75#5+9.0596e-31#10i",
        Greater,
        Less,
    );
    // - the imaginary part of the input is tiny, but has too many bits for nudging
    test(
        "1329227995784915872903807060280344577i/1461501637330902918203684832716283019655932542976",
        5,
        10,
        "1.00#5+9.0949e-13#10i",
        Greater,
        Greater,
    );
    // - the first approximation of the imaginary part is not good enough
    test(
        "6821210263296961784362792969i/7500000000000000000000000000000000000000",
        5,
        10,
        "1.00#5+9.0949e-13#10i",
        Greater,
        Greater,
    );
    // - a.floor_log_base_2_abs() >= EXP_LIMIT
    test(
        "2000000000000+i",
        5,
        10,
        "Infinity+Infinity*i",
        Greater,
        Greater,
    );
    test("-2000000000000+i", 5, 10, "0.0", Less, Less);
}

#[test]
#[should_panic]
fn exp_gaussian_rational_prec_round_fail_1() {
    ComplexFloat::exp_gaussian_rational_prec_round(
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
    ComplexFloat::exp_gaussian_rational_prec_round_ref(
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
    ComplexFloat::exp_gaussian_rational_prec_round(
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
    ComplexFloat::exp_gaussian_rational_prec_round_ref(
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
    ComplexFloat::exp_gaussian_rational_prec_round(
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
    ComplexFloat::exp_gaussian_rational_prec_round_ref(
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
    ComplexFloat::exp_gaussian_rational_prec_round(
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
    ComplexFloat::exp_gaussian_rational_prec_round_ref(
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
    ComplexFloat::exp_gaussian_rational_prec(
        GaussianRational::from_str("3/5-4i/7").unwrap(),
        0,
        10,
    );
}

#[test]
#[should_panic]
fn exp_gaussian_rational_prec_ref_fail_1() {
    ComplexFloat::exp_gaussian_rational_prec_ref(
        &GaussianRational::from_str("3/5-4i/7").unwrap(),
        0,
        10,
    );
}

#[test]
#[should_panic]
fn exp_gaussian_rational_prec_fail_2() {
    ComplexFloat::exp_gaussian_rational_prec(
        GaussianRational::from_str("3/5-4i/7").unwrap(),
        10,
        0,
    );
}

#[test]
#[should_panic]
fn exp_gaussian_rational_prec_ref_fail_2() {
    ComplexFloat::exp_gaussian_rational_prec_ref(
        &GaussianRational::from_str("3/5-4i/7").unwrap(),
        10,
        0,
    );
}

#[allow(clippy::needless_pass_by_value)]
fn exp_gaussian_rational_prec_round_helper(
    (x, prec_re, prec_im, rm_re, rm_im): (GaussianRational, u64, u64, RoundingMode, RoundingMode),
) {
    let (z, o_re, o_im) =
        ComplexFloat::exp_gaussian_rational_prec_round_ref(&x, prec_re, prec_im, rm_re, rm_im);
    assert!(z.is_valid());
    let (z_alt, o_re_alt, o_im_alt) =
        ComplexFloat::exp_gaussian_rational_prec_round(x.clone(), prec_re, prec_im, rm_re, rm_im);
    assert_eq!(
        ComparableComplexFloatRef(&z_alt),
        ComparableComplexFloatRef(&z)
    );
    assert_eq!(o_re_alt, o_re);
    assert_eq!(o_im_alt, o_im);
    // - agrees with `ComplexBigExponentFloat`, if nothing overflows or underflows
    if x.real().lt_abs(&(1u32 << 28))
        && z.real.is_finite()
        && z.real != 0u32
        && z.imaginary.is_finite()
        && z.imaginary != 0u32
    {
        let (z_alt, o_re_alt, o_im_alt) =
            ComplexBigExponentFloat::exp_gaussian_rational_prec_round_ref(
                &x, prec_re, prec_im, rm_re, rm_im,
            );
        assert_eq!(
            ComparableComplexBigExponentFloatRef(&z_alt),
            ComparableComplexBigExponentFloatRef(&ComplexBigExponentFloat::from(&z))
        );
        assert_eq!(o_re_alt, o_re);
        assert_eq!(o_im_alt, o_im);
    }
    // - the result for the conjugate is the conjugate of the result
    if x.numerator_ref().imaginary != 0u32 {
        let (z_alt, o_re_alt, o_im_alt) = ComplexFloat::exp_gaussian_rational_prec_round(
            (&x).conjugate(),
            prec_re,
            prec_im,
            rm_re,
            -rm_im,
        );
        assert_eq!(
            ComparableComplexFloatRef(&z_alt),
            ComparableComplexFloatRef(&(&z).conjugate())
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
    let (z, o_re, o_im) = ComplexFloat::exp_gaussian_rational_prec_ref(&x, prec_re, prec_im);
    assert!(z.is_valid());
    let (z_alt, o_re_alt, o_im_alt) =
        ComplexFloat::exp_gaussian_rational_prec(x.clone(), prec_re, prec_im);
    assert_eq!(
        ComparableComplexFloatRef(&z_alt),
        ComparableComplexFloatRef(&z)
    );
    assert_eq!(o_re_alt, o_re);
    assert_eq!(o_im_alt, o_im);
    let (z_alt, o_re_alt, o_im_alt) =
        ComplexFloat::exp_gaussian_rational_prec_round_ref(&x, prec_re, prec_im, Nearest, Nearest);
    assert_eq!(
        ComparableComplexFloatRef(&z_alt),
        ComparableComplexFloatRef(&z)
    );
    assert_eq!(o_re_alt, o_re);
    assert_eq!(o_im_alt, o_im);
}

#[test]
fn exp_gaussian_rational_prec_properties() {
    gaussian_rational_part_precs_gen().test_properties(exp_gaussian_rational_prec_helper);
}
