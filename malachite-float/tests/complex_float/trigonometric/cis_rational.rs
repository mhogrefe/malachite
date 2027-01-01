// Copyright © 2027 Mikhail Hogrefe
//
// This file is part of Malachite.
//
// Malachite is free software: you can redistribute it and/or modify it under the terms of the GNU
// Lesser General Public License (LGPL) as published by the Free Software Foundation; either version
// 3 of the License, or (at your option) any later version. See <https://www.gnu.org/licenses/>.

use core::str::FromStr;
use malachite_base::num::arithmetic::traits::Conjugate;
use malachite_base::num::basic::traits::One;
use malachite_base::rounding_modes::RoundingMode::{self, *};
use malachite_float::test_util::generators::{
    rational_cis_part_precs_and_rms_gen, rational_cis_pi_part_precs_and_rms_gen,
    rational_cis_with_period_part_precs_and_rms_gen, rational_part_precs_gen,
    rational_period_part_precs_gen,
};
use malachite_float::{ComparableComplexFloatRef, ComparableFloatRef, ComplexFloat, Float};
use malachite_q::Rational;
use std::cmp::Ordering::{self, *};

#[test]
fn test_cis_rational_prec_round() {
    let test = |s,
                prec_re: u64,
                prec_im: u64,
                rm_re,
                rm_im,
                out: &str,
                o_re_out: Ordering,
                o_im_out: Ordering| {
        let x = Rational::from_str(s).unwrap();
        for (z, o_re, o_im) in [
            ComplexFloat::cis_rational_prec_round_ref(&x, prec_re, prec_im, rm_re, rm_im),
            ComplexFloat::cis_rational_prec_round(x.clone(), prec_re, prec_im, rm_re, rm_im),
        ] {
            assert!(z.is_valid());
            assert_eq!(ComparableComplexFloatRef(&z).to_string(), out);
            assert_eq!(o_re, o_re_out);
            assert_eq!(o_im, o_im_out);
        }
    };
    test("3/5", 1, 1, Floor, Ceiling, "0.50#1+1.0#1i", Less, Greater);
    test("3/5", 1, 1, Ceiling, Floor, "1.0#1+0.50#1i", Greater, Less);
    test("3/5", 1, 1, Down, Up, "0.50#1+1.0#1i", Less, Greater);
    test("3/5", 1, 1, Up, Down, "1.0#1+0.50#1i", Greater, Less);
    test(
        "3/5",
        1,
        1,
        Nearest,
        Nearest,
        "1.0#1+0.50#1i",
        Greater,
        Less,
    );
    test(
        "3/5",
        1,
        100,
        Floor,
        Ceiling,
        "0.50#1+0.56464247339503535720094544565944#100i",
        Less,
        Greater,
    );
    test(
        "3/5",
        1,
        100,
        Ceiling,
        Floor,
        "1.0#1+0.56464247339503535720094544565865#100i",
        Greater,
        Less,
    );
    test(
        "3/5",
        1,
        100,
        Down,
        Up,
        "0.50#1+0.56464247339503535720094544565944#100i",
        Less,
        Greater,
    );
    test(
        "3/5",
        1,
        100,
        Up,
        Down,
        "1.0#1+0.56464247339503535720094544565865#100i",
        Greater,
        Less,
    );
    test(
        "3/5",
        1,
        100,
        Nearest,
        Nearest,
        "1.0#1+0.56464247339503535720094544565865#100i",
        Greater,
        Less,
    );
    test(
        "3/5",
        100,
        1,
        Floor,
        Ceiling,
        "0.82533561490967829724095249895467#100+1.0#1i",
        Less,
        Greater,
    );
    test(
        "3/5",
        100,
        1,
        Ceiling,
        Floor,
        "0.82533561490967829724095249895546#100+0.50#1i",
        Greater,
        Less,
    );
    test(
        "3/5",
        100,
        1,
        Down,
        Up,
        "0.82533561490967829724095249895467#100+1.0#1i",
        Less,
        Greater,
    );
    test(
        "3/5",
        100,
        1,
        Up,
        Down,
        "0.82533561490967829724095249895546#100+0.50#1i",
        Greater,
        Less,
    );
    test(
        "3/5",
        100,
        1,
        Nearest,
        Nearest,
        "0.82533561490967829724095249895546#100+0.50#1i",
        Greater,
        Less,
    );
    test(
        "3/5",
        20,
        53,
        Floor,
        Ceiling,
        "0.82533550#20+0.56464247339503537#53i",
        Less,
        Greater,
    );
    test(
        "3/5",
        20,
        53,
        Ceiling,
        Floor,
        "0.82533646#20+0.56464247339503526#53i",
        Greater,
        Less,
    );
    test(
        "3/5",
        20,
        53,
        Down,
        Up,
        "0.82533550#20+0.56464247339503537#53i",
        Less,
        Greater,
    );
    test(
        "3/5",
        20,
        53,
        Up,
        Down,
        "0.82533646#20+0.56464247339503526#53i",
        Greater,
        Less,
    );
    test(
        "3/5",
        20,
        53,
        Nearest,
        Nearest,
        "0.82533550#20+0.56464247339503537#53i",
        Less,
        Greater,
    );
    test("0", 10, 5, Nearest, Floor, "1.0000#10", Equal, Equal);
    test(
        "1",
        10,
        5,
        Nearest,
        Floor,
        "0.54004#10+0.812#5i",
        Less,
        Less,
    );
    test(
        "-1",
        10,
        5,
        Nearest,
        Floor,
        "0.54004#10-0.844#5i",
        Less,
        Less,
    );
    test(
        "1/2",
        10,
        5,
        Nearest,
        Floor,
        "0.87793#10+0.469#5i",
        Greater,
        Less,
    );
    test(
        "-1/2",
        10,
        5,
        Nearest,
        Floor,
        "0.87793#10-0.484#5i",
        Greater,
        Less,
    );
    test(
        "1/3",
        10,
        5,
        Nearest,
        Floor,
        "0.94531#10+0.312#5i",
        Greater,
        Less,
    );
    test(
        "-2/3",
        10,
        5,
        Nearest,
        Floor,
        "0.78613#10-0.625#5i",
        Greater,
        Less,
    );
    test(
        "3/4",
        10,
        5,
        Nearest,
        Floor,
        "0.73145#10+0.656#5i",
        Less,
        Less,
    );
    test(
        "22/7",
        10,
        5,
        Nearest,
        Floor,
        "-1.0000#10-0.00128#5i",
        Less,
        Less,
    );
    test(
        "-355/113",
        10,
        5,
        Nearest,
        Floor,
        "-1.0000#10+2.53e-7#5i",
        Less,
        Less,
    );
    test(
        "100/3",
        10,
        5,
        Nearest,
        Floor,
        "-0.33984#10+0.938#5i",
        Less,
        Less,
    );
    test(
        "45",
        10,
        5,
        Nearest,
        Floor,
        "0.52539#10+0.844#5i",
        Greater,
        Less,
    );
    test(
        "1/1000000000000000000000",
        10,
        5,
        Nearest,
        Floor,
        "1.0000#10+9.53e-22#5i",
        Greater,
        Less,
    );
    test(
        "1000000000000000000001/3",
        10,
        5,
        Nearest,
        Floor,
        "-0.57617#10+0.812#5i",
        Less,
        Less,
    );
    test("0", 1, 1, Exact, Exact, "1.0#1", Equal, Equal);
}

#[test]
fn test_cis_rational_prec() {
    let test =
        |s, prec_re: u64, prec_im: u64, out: &str, o_re_out: Ordering, o_im_out: Ordering| {
            let x = Rational::from_str(s).unwrap();
            for (z, o_re, o_im) in [
                ComplexFloat::cis_rational_prec_ref(&x, prec_re, prec_im),
                ComplexFloat::cis_rational_prec(x.clone(), prec_re, prec_im),
            ] {
                assert!(z.is_valid());
                assert_eq!(ComparableComplexFloatRef(&z).to_string(), out);
                assert_eq!(o_re, o_re_out);
                assert_eq!(o_im, o_im_out);
            }
        };
    test("3/5", 1, 1, "1.0#1+0.50#1i", Greater, Less);
    test(
        "3/5",
        1,
        100,
        "1.0#1+0.56464247339503535720094544565865#100i",
        Greater,
        Less,
    );
    test(
        "3/5",
        100,
        1,
        "0.82533561490967829724095249895546#100+0.50#1i",
        Greater,
        Less,
    );
    test(
        "3/5",
        20,
        53,
        "0.82533550#20+0.56464247339503537#53i",
        Less,
        Greater,
    );
    test("0", 10, 5, "1.0000#10", Equal, Equal);
    test("1", 10, 5, "0.54004#10+0.844#5i", Less, Greater);
    test("-1", 10, 5, "0.54004#10-0.844#5i", Less, Less);
    test("1/2", 10, 5, "0.87793#10+0.484#5i", Greater, Greater);
    test("-1/2", 10, 5, "0.87793#10-0.484#5i", Greater, Less);
    test("1/3", 10, 5, "0.94531#10+0.328#5i", Greater, Greater);
    test("-2/3", 10, 5, "0.78613#10-0.625#5i", Greater, Less);
    test("3/4", 10, 5, "0.73145#10+0.688#5i", Less, Greater);
    test("22/7", 10, 5, "-1.0000#10-0.00128#5i", Less, Less);
    test("-355/113", 10, 5, "-1.0000#10+2.68e-7#5i", Less, Greater);
    test("100/3", 10, 5, "-0.33984#10+0.938#5i", Less, Less);
    test("45", 10, 5, "0.52539#10+0.844#5i", Greater, Less);
    test(
        "1/1000000000000000000000",
        10,
        5,
        "1.0000#10+1.01e-21#5i",
        Greater,
        Greater,
    );
    test(
        "1000000000000000000001/3",
        10,
        5,
        "-0.57617#10+0.812#5i",
        Less,
        Less,
    );
}

#[test]
#[should_panic]
fn cis_rational_prec_round_fail_1() {
    let x = Rational::from_str("3/5").unwrap();
    ComplexFloat::cis_rational_prec_round(x, 0, 10, Floor, Floor);
}

#[test]
#[should_panic]
fn cis_rational_prec_round_ref_fail_1() {
    let x = Rational::from_str("3/5").unwrap();
    ComplexFloat::cis_rational_prec_round_ref(&x, 0, 10, Floor, Floor);
}

#[test]
#[should_panic]
fn cis_rational_prec_round_fail_2() {
    let x = Rational::from_str("3/5").unwrap();
    ComplexFloat::cis_rational_prec_round(x, 10, 0, Floor, Floor);
}

#[test]
#[should_panic]
fn cis_rational_prec_round_ref_fail_2() {
    let x = Rational::from_str("3/5").unwrap();
    ComplexFloat::cis_rational_prec_round_ref(&x, 10, 0, Floor, Floor);
}

#[test]
#[should_panic]
fn cis_rational_prec_round_fail_3() {
    let x = Rational::from_str("3/5").unwrap();
    ComplexFloat::cis_rational_prec_round(x, 5, 5, Exact, Floor);
}

#[test]
#[should_panic]
fn cis_rational_prec_round_ref_fail_3() {
    let x = Rational::from_str("3/5").unwrap();
    ComplexFloat::cis_rational_prec_round_ref(&x, 5, 5, Exact, Floor);
}

#[test]
#[should_panic]
fn cis_rational_prec_round_fail_4() {
    let x = Rational::from_str("3/5").unwrap();
    ComplexFloat::cis_rational_prec_round(x, 5, 5, Floor, Exact);
}

#[test]
#[should_panic]
fn cis_rational_prec_round_ref_fail_4() {
    let x = Rational::from_str("3/5").unwrap();
    ComplexFloat::cis_rational_prec_round_ref(&x, 5, 5, Floor, Exact);
}

#[test]
#[should_panic]
fn cis_rational_prec_fail_1() {
    let x = Rational::from_str("3/5").unwrap();
    ComplexFloat::cis_rational_prec(x, 0, 10);
}

#[test]
#[should_panic]
fn cis_rational_prec_ref_fail_1() {
    let x = Rational::from_str("3/5").unwrap();
    ComplexFloat::cis_rational_prec_ref(&x, 0, 10);
}

#[test]
#[should_panic]
fn cis_rational_prec_fail_2() {
    let x = Rational::from_str("3/5").unwrap();
    ComplexFloat::cis_rational_prec(x, 10, 0);
}

#[test]
#[should_panic]
fn cis_rational_prec_ref_fail_2() {
    let x = Rational::from_str("3/5").unwrap();
    ComplexFloat::cis_rational_prec_ref(&x, 10, 0);
}

#[allow(clippy::needless_pass_by_value)]
fn cis_rational_prec_round_helper(
    (x, prec_re, prec_im, rm_re, rm_im): (Rational, u64, u64, RoundingMode, RoundingMode),
) {
    let (z, o_re, o_im) =
        ComplexFloat::cis_rational_prec_round_ref(&x, prec_re, prec_im, rm_re, rm_im);
    assert!(z.is_valid());
    let (z_alt, o_re_alt, o_im_alt) =
        ComplexFloat::cis_rational_prec_round(x.clone(), prec_re, prec_im, rm_re, rm_im);
    assert_eq!(
        ComparableComplexFloatRef(&z_alt),
        ComparableComplexFloatRef(&z)
    );
    assert_eq!(o_re_alt, o_re);
    assert_eq!(o_im_alt, o_im);
    // - the parts are the cosine and the sine
    let (y, o) = Float::cos_rational_prec_round_ref(&x, prec_re, rm_re);
    assert_eq!(ComparableFloatRef(&y), ComparableFloatRef(&z.real));
    assert_eq!(o, o_re);
    let (y, o) = Float::sin_rational_prec_round_ref(&x, prec_im, rm_im);
    assert_eq!(ComparableFloatRef(&y), ComparableFloatRef(&z.imaginary));
    assert_eq!(o, o_im);
    // - agrees with the function for any absolute value
    let (z_alt, o_re_alt, o_im_alt) = ComplexFloat::from_polar_form_rational_prec_round_ref(
        &Rational::ONE,
        &x,
        prec_re,
        prec_im,
        rm_re,
        rm_im,
    );
    assert_eq!(
        ComparableComplexFloatRef(&z_alt),
        ComparableComplexFloatRef(&z)
    );
    assert_eq!(o_re_alt, o_re);
    assert_eq!(o_im_alt, o_im);
    if x != 0u32 {
        // - f(-x) = conj(f(x))
        let (z_alt, o_re_alt, o_im_alt) =
            ComplexFloat::cis_rational_prec_round(-&x, prec_re, prec_im, rm_re, -rm_im);
        assert_eq!(
            ComparableComplexFloatRef(&z_alt),
            ComparableComplexFloatRef(&(&z).conjugate())
        );
        assert_eq!(o_re_alt, o_re);
        assert_eq!(o_im_alt, o_im.reverse());
    }
    if let Ok(y) = Float::try_from(&x) {
        // - agrees with the function of a `Float`, if x can be converted to one
        let (z_alt, o_re_alt, o_im_alt) =
            ComplexFloat::cis_prec_round(y, prec_re, prec_im, rm_re, rm_im);
        assert_eq!(
            ComparableComplexFloatRef(&z_alt),
            ComparableComplexFloatRef(&z)
        );
        assert_eq!(o_re_alt, o_re);
        assert_eq!(o_im_alt, o_im);
    }
}

#[test]
fn cis_rational_prec_round_properties() {
    rational_cis_part_precs_and_rms_gen().test_properties(cis_rational_prec_round_helper);
}

#[allow(clippy::needless_pass_by_value)]
fn cis_rational_prec_helper((x, prec_re, prec_im): (Rational, u64, u64)) {
    let (z, o_re, o_im) = ComplexFloat::cis_rational_prec_ref(&x, prec_re, prec_im);
    assert!(z.is_valid());
    let (z_alt, o_re_alt, o_im_alt) = ComplexFloat::cis_rational_prec(x.clone(), prec_re, prec_im);
    assert_eq!(
        ComparableComplexFloatRef(&z_alt),
        ComparableComplexFloatRef(&z)
    );
    assert_eq!(o_re_alt, o_re);
    assert_eq!(o_im_alt, o_im);
    let (z_alt, o_re_alt, o_im_alt) =
        ComplexFloat::cis_rational_prec_round_ref(&x, prec_re, prec_im, Nearest, Nearest);
    assert_eq!(
        ComparableComplexFloatRef(&z_alt),
        ComparableComplexFloatRef(&z)
    );
    assert_eq!(o_re_alt, o_re);
    assert_eq!(o_im_alt, o_im);
}

#[test]
fn cis_rational_prec_properties() {
    rational_part_precs_gen().test_properties(cis_rational_prec_helper);
}

#[test]
fn test_cis_with_period_rational_prec_round() {
    let test = |s,
                u: u64,
                prec_re: u64,
                prec_im: u64,
                rm_re,
                rm_im,
                out: &str,
                o_re_out: Ordering,
                o_im_out: Ordering| {
        let x = Rational::from_str(s).unwrap();
        for (z, o_re, o_im) in [
            ComplexFloat::cis_with_period_rational_prec_round_ref(
                &x, u, prec_re, prec_im, rm_re, rm_im,
            ),
            ComplexFloat::cis_with_period_rational_prec_round(
                x.clone(),
                u,
                prec_re,
                prec_im,
                rm_re,
                rm_im,
            ),
        ] {
            assert!(z.is_valid());
            assert_eq!(ComparableComplexFloatRef(&z).to_string(), out);
            assert_eq!(o_re, o_re_out);
            assert_eq!(o_im, o_im_out);
        }
    };
    test(
        "100/3",
        360,
        1,
        1,
        Floor,
        Ceiling,
        "0.50#1+1.0#1i",
        Less,
        Greater,
    );
    test(
        "100/3",
        360,
        1,
        1,
        Ceiling,
        Floor,
        "1.0#1+0.50#1i",
        Greater,
        Less,
    );
    test("100/3", 360, 1, 1, Down, Up, "0.50#1+1.0#1i", Less, Greater);
    test("100/3", 360, 1, 1, Up, Down, "1.0#1+0.50#1i", Greater, Less);
    test(
        "100/3",
        360,
        1,
        1,
        Nearest,
        Nearest,
        "1.0#1+0.50#1i",
        Greater,
        Less,
    );
    test(
        "100/3",
        360,
        1,
        100,
        Floor,
        Ceiling,
        "0.50#1+0.54950897807080603526278037405033#100i",
        Less,
        Greater,
    );
    test(
        "100/3",
        360,
        1,
        100,
        Ceiling,
        Floor,
        "1.0#1+0.54950897807080603526278037404955#100i",
        Greater,
        Less,
    );
    test(
        "100/3",
        360,
        1,
        100,
        Down,
        Up,
        "0.50#1+0.54950897807080603526278037405033#100i",
        Less,
        Greater,
    );
    test(
        "100/3",
        360,
        1,
        100,
        Up,
        Down,
        "1.0#1+0.54950897807080603526278037404955#100i",
        Greater,
        Less,
    );
    test(
        "100/3",
        360,
        1,
        100,
        Nearest,
        Nearest,
        "1.0#1+0.54950897807080603526278037405033#100i",
        Greater,
        Greater,
    );
    test(
        "100/3",
        360,
        100,
        1,
        Floor,
        Ceiling,
        "0.83548781141293641965382617001951#100+1.0#1i",
        Less,
        Greater,
    );
    test(
        "100/3",
        360,
        100,
        1,
        Ceiling,
        Floor,
        "0.83548781141293641965382617002030#100+0.50#1i",
        Greater,
        Less,
    );
    test(
        "100/3",
        360,
        100,
        1,
        Down,
        Up,
        "0.83548781141293641965382617001951#100+1.0#1i",
        Less,
        Greater,
    );
    test(
        "100/3",
        360,
        100,
        1,
        Up,
        Down,
        "0.83548781141293641965382617002030#100+0.50#1i",
        Greater,
        Less,
    );
    test(
        "100/3",
        360,
        100,
        1,
        Nearest,
        Nearest,
        "0.83548781141293641965382617001951#100+0.50#1i",
        Less,
        Less,
    );
    test(
        "100/3",
        360,
        20,
        53,
        Floor,
        Ceiling,
        "0.83548737#20+0.54950897807080612#53i",
        Less,
        Greater,
    );
    test(
        "100/3",
        360,
        20,
        53,
        Ceiling,
        Floor,
        "0.83548832#20+0.54950897807080601#53i",
        Greater,
        Less,
    );
    test(
        "100/3",
        360,
        20,
        53,
        Down,
        Up,
        "0.83548737#20+0.54950897807080612#53i",
        Less,
        Greater,
    );
    test(
        "100/3",
        360,
        20,
        53,
        Up,
        Down,
        "0.83548832#20+0.54950897807080601#53i",
        Greater,
        Less,
    );
    test(
        "100/3",
        360,
        20,
        53,
        Nearest,
        Nearest,
        "0.83548737#20+0.54950897807080601#53i",
        Less,
        Less,
    );
    test("0", 0, 10, 5, Nearest, Floor, "NaN+NaN*i", Equal, Equal);
    test("0", 1, 10, 5, Nearest, Floor, "1.0000#10", Equal, Equal);
    test("0", 3, 10, 5, Nearest, Floor, "1.0000#10", Equal, Equal);
    test("0", 8, 10, 5, Nearest, Floor, "1.0000#10", Equal, Equal);
    test("0", 360, 10, 5, Nearest, Floor, "1.0000#10", Equal, Equal);
    test("1", 0, 10, 5, Nearest, Floor, "NaN+NaN*i", Equal, Equal);
    test("1", 1, 10, 5, Nearest, Floor, "1.0000#10", Equal, Equal);
    test(
        "1",
        3,
        10,
        5,
        Nearest,
        Floor,
        "-0.50000#10+0.844#5i",
        Equal,
        Less,
    );
    test(
        "1",
        8,
        10,
        5,
        Nearest,
        Floor,
        "0.70703#10+0.688#5i",
        Less,
        Less,
    );
    test(
        "1",
        360,
        10,
        5,
        Nearest,
        Floor,
        "1.0000#10+0.0166#5i",
        Greater,
        Less,
    );
    test("-1", 0, 10, 5, Nearest, Floor, "NaN+NaN*i", Equal, Equal);
    test(
        "-1",
        1,
        10,
        5,
        Nearest,
        Floor,
        "1.0000#10-0.0i",
        Equal,
        Equal,
    );
    test(
        "-1",
        3,
        10,
        5,
        Nearest,
        Floor,
        "-0.50000#10-0.875#5i",
        Equal,
        Less,
    );
    test(
        "-1",
        8,
        10,
        5,
        Nearest,
        Floor,
        "0.70703#10-0.719#5i",
        Less,
        Less,
    );
    test(
        "-1",
        360,
        10,
        5,
        Nearest,
        Floor,
        "1.0000#10-0.0176#5i",
        Greater,
        Less,
    );
    test("1/2", 0, 10, 5, Nearest, Floor, "NaN+NaN*i", Equal, Equal);
    test("1/2", 1, 10, 5, Nearest, Floor, "-1.0000#10", Equal, Equal);
    test(
        "1/2",
        3,
        10,
        5,
        Nearest,
        Floor,
        "0.50000#10+0.844#5i",
        Equal,
        Less,
    );
    test(
        "1/2",
        8,
        10,
        5,
        Nearest,
        Floor,
        "0.92383#10+0.375#5i",
        Less,
        Less,
    );
    test(
        "1/2",
        360,
        10,
        5,
        Nearest,
        Floor,
        "1.0000#10+0.00830#5i",
        Greater,
        Less,
    );
    test("-1/2", 0, 10, 5, Nearest, Floor, "NaN+NaN*i", Equal, Equal);
    test(
        "-1/2",
        1,
        10,
        5,
        Nearest,
        Floor,
        "-1.0000#10-0.0i",
        Equal,
        Equal,
    );
    test(
        "-1/2",
        3,
        10,
        5,
        Nearest,
        Floor,
        "0.50000#10-0.875#5i",
        Equal,
        Less,
    );
    test(
        "-1/2",
        8,
        10,
        5,
        Nearest,
        Floor,
        "0.92383#10-0.391#5i",
        Less,
        Less,
    );
    test(
        "-1/2",
        360,
        10,
        5,
        Nearest,
        Floor,
        "1.0000#10-0.00879#5i",
        Greater,
        Less,
    );
    test("1/3", 0, 10, 5, Nearest, Floor, "NaN+NaN*i", Equal, Equal);
    test(
        "1/3",
        1,
        10,
        5,
        Nearest,
        Floor,
        "-0.50000#10+0.844#5i",
        Equal,
        Less,
    );
    test(
        "1/3",
        3,
        10,
        5,
        Nearest,
        Floor,
        "0.76562#10+0.625#5i",
        Less,
        Less,
    );
    test(
        "1/3",
        8,
        10,
        5,
        Nearest,
        Floor,
        "0.96582#10+0.250#5i",
        Less,
        Less,
    );
    test(
        "1/3",
        360,
        10,
        5,
        Nearest,
        Floor,
        "1.0000#10+0.00562#5i",
        Greater,
        Less,
    );
    test("-2/3", 0, 10, 5, Nearest, Floor, "NaN+NaN*i", Equal, Equal);
    test(
        "-2/3",
        1,
        10,
        5,
        Nearest,
        Floor,
        "-0.50000#10+0.844#5i",
        Equal,
        Less,
    );
    test(
        "-2/3",
        3,
        10,
        5,
        Nearest,
        Floor,
        "0.17358#10-1.00#5i",
        Less,
        Less,
    );
    test(
        "-2/3",
        8,
        10,
        5,
        Nearest,
        Floor,
        "0.86621#10-0.500#5i",
        Greater,
        Equal,
    );
    test(
        "-2/3",
        360,
        10,
        5,
        Nearest,
        Floor,
        "1.0000#10-0.0117#5i",
        Greater,
        Less,
    );
    test("3/4", 0, 10, 5, Nearest, Floor, "NaN+NaN*i", Equal, Equal);
    test("3/4", 1, 10, 5, Nearest, Floor, "-1.00#5i", Equal, Equal);
    test("3/4", 3, 10, 5, Nearest, Floor, "1.00#5i", Equal, Equal);
    test(
        "3/4",
        8,
        10,
        5,
        Nearest,
        Floor,
        "0.83105#10+0.531#5i",
        Less,
        Less,
    );
    test(
        "3/4",
        360,
        10,
        5,
        Nearest,
        Floor,
        "1.0000#10+0.0127#5i",
        Greater,
        Less,
    );
    test("22/7", 0, 10, 5, Nearest, Floor, "NaN+NaN*i", Equal, Equal);
    test(
        "22/7",
        1,
        10,
        5,
        Nearest,
        Floor,
        "0.62305#10+0.781#5i",
        Less,
        Less,
    );
    test(
        "22/7",
        3,
        10,
        5,
        Nearest,
        Floor,
        "0.95605#10+0.281#5i",
        Greater,
        Less,
    );
    test(
        "22/7",
        8,
        10,
        5,
        Nearest,
        Floor,
        "-0.78223#10+0.594#5i",
        Less,
        Less,
    );
    test(
        "22/7",
        360,
        10,
        5,
        Nearest,
        Floor,
        "0.99805#10+0.0547#5i",
        Less,
        Less,
    );
    test(
        "-355/113",
        0,
        10,
        5,
        Nearest,
        Floor,
        "NaN+NaN*i",
        Equal,
        Equal,
    );
    test(
        "-355/113",
        1,
        10,
        5,
        Nearest,
        Floor,
        "0.62988#10-0.781#5i",
        Greater,
        Less,
    );
    test(
        "-355/113",
        3,
        10,
        5,
        Nearest,
        Floor,
        "0.95605#10-0.297#5i",
        Less,
        Less,
    );
    test(
        "-355/113",
        8,
        10,
        5,
        Nearest,
        Floor,
        "-0.78125#10-0.625#5i",
        Less,
        Less,
    );
    test(
        "-355/113",
        360,
        10,
        5,
        Nearest,
        Floor,
        "0.99805#10-0.0566#5i",
        Less,
        Less,
    );
    test("100/3", 0, 10, 5, Nearest, Floor, "NaN+NaN*i", Equal, Equal);
    test(
        "100/3",
        1,
        10,
        5,
        Nearest,
        Floor,
        "-0.50000#10+0.844#5i",
        Equal,
        Less,
    );
    test(
        "100/3",
        3,
        10,
        5,
        Nearest,
        Floor,
        "0.76562#10+0.625#5i",
        Less,
        Less,
    );
    test(
        "100/3",
        8,
        10,
        5,
        Nearest,
        Floor,
        "0.50000#10+0.844#5i",
        Equal,
        Less,
    );
    test(
        "100/3",
        360,
        10,
        5,
        Nearest,
        Floor,
        "0.83594#10+0.531#5i",
        Greater,
        Less,
    );
    test("45", 0, 10, 5, Nearest, Floor, "NaN+NaN*i", Equal, Equal);
    test("45", 1, 10, 5, Nearest, Floor, "1.0000#10", Equal, Equal);
    test("45", 3, 10, 5, Nearest, Floor, "1.0000#10", Equal, Equal);
    test(
        "45",
        8,
        10,
        5,
        Nearest,
        Floor,
        "-0.70703#10-0.719#5i",
        Greater,
        Less,
    );
    test(
        "45",
        360,
        10,
        5,
        Nearest,
        Floor,
        "0.70703#10+0.688#5i",
        Less,
        Less,
    );
    test(
        "1/1000000000000000000000",
        0,
        10,
        5,
        Nearest,
        Floor,
        "NaN+NaN*i",
        Equal,
        Equal,
    );
    test(
        "1/1000000000000000000000",
        1,
        10,
        5,
        Nearest,
        Floor,
        "1.0000#10+6.14e-21#5i",
        Greater,
        Less,
    );
    test(
        "1/1000000000000000000000",
        3,
        10,
        5,
        Nearest,
        Floor,
        "1.0000#10+2.01e-21#5i",
        Greater,
        Less,
    );
    test(
        "1/1000000000000000000000",
        8,
        10,
        5,
        Nearest,
        Floor,
        "1.0000#10+7.68e-22#5i",
        Greater,
        Less,
    );
    test(
        "1/1000000000000000000000",
        360,
        10,
        5,
        Nearest,
        Floor,
        "1.0000#10+1.74e-23#5i",
        Greater,
        Less,
    );
    test(
        "1000000000000000000001/3",
        0,
        10,
        5,
        Nearest,
        Floor,
        "NaN+NaN*i",
        Equal,
        Equal,
    );
    test(
        "1000000000000000000001/3",
        1,
        10,
        5,
        Nearest,
        Floor,
        "-0.50000#10-0.875#5i",
        Equal,
        Less,
    );
    test(
        "1000000000000000000001/3",
        3,
        10,
        5,
        Nearest,
        Floor,
        "0.17358#10+0.969#5i",
        Less,
        Less,
    );
    test(
        "1000000000000000000001/3",
        8,
        10,
        5,
        Nearest,
        Floor,
        "-0.25879#10-0.969#5i",
        Greater,
        Less,
    );
    test(
        "1000000000000000000001/3",
        360,
        10,
        5,
        Nearest,
        Floor,
        "0.89648#10-0.453#5i",
        Greater,
        Less,
    );
    test("90", 360, 1, 1, Exact, Exact, "1.0#1i", Equal, Equal);
    test("180", 360, 1, 1, Exact, Exact, "-1.0#1", Equal, Equal);
}

#[test]
fn test_cis_with_period_rational_prec() {
    let test = |s,
                u: u64,
                prec_re: u64,
                prec_im: u64,
                out: &str,
                o_re_out: Ordering,
                o_im_out: Ordering| {
        let x = Rational::from_str(s).unwrap();
        for (z, o_re, o_im) in [
            ComplexFloat::cis_with_period_rational_prec_ref(&x, u, prec_re, prec_im),
            ComplexFloat::cis_with_period_rational_prec(x.clone(), u, prec_re, prec_im),
        ] {
            assert!(z.is_valid());
            assert_eq!(ComparableComplexFloatRef(&z).to_string(), out);
            assert_eq!(o_re, o_re_out);
            assert_eq!(o_im, o_im_out);
        }
    };
    test("100/3", 360, 1, 1, "1.0#1+0.50#1i", Greater, Less);
    test(
        "100/3",
        360,
        1,
        100,
        "1.0#1+0.54950897807080603526278037405033#100i",
        Greater,
        Greater,
    );
    test(
        "100/3",
        360,
        100,
        1,
        "0.83548781141293641965382617001951#100+0.50#1i",
        Less,
        Less,
    );
    test(
        "100/3",
        360,
        20,
        53,
        "0.83548737#20+0.54950897807080601#53i",
        Less,
        Less,
    );
    test("0", 0, 10, 5, "NaN+NaN*i", Equal, Equal);
    test("0", 1, 10, 5, "1.0000#10", Equal, Equal);
    test("0", 3, 10, 5, "1.0000#10", Equal, Equal);
    test("0", 8, 10, 5, "1.0000#10", Equal, Equal);
    test("0", 360, 10, 5, "1.0000#10", Equal, Equal);
    test("1", 0, 10, 5, "NaN+NaN*i", Equal, Equal);
    test("1", 1, 10, 5, "1.0000#10", Equal, Equal);
    test("1", 3, 10, 5, "-0.50000#10+0.875#5i", Equal, Greater);
    test("1", 8, 10, 5, "0.70703#10+0.719#5i", Less, Greater);
    test("1", 360, 10, 5, "1.0000#10+0.0176#5i", Greater, Greater);
    test("-1", 0, 10, 5, "NaN+NaN*i", Equal, Equal);
    test("-1", 1, 10, 5, "1.0000#10-0.0i", Equal, Equal);
    test("-1", 3, 10, 5, "-0.50000#10-0.875#5i", Equal, Less);
    test("-1", 8, 10, 5, "0.70703#10-0.719#5i", Less, Less);
    test("-1", 360, 10, 5, "1.0000#10-0.0176#5i", Greater, Less);
    test("1/2", 0, 10, 5, "NaN+NaN*i", Equal, Equal);
    test("1/2", 1, 10, 5, "-1.0000#10", Equal, Equal);
    test("1/2", 3, 10, 5, "0.50000#10+0.875#5i", Equal, Greater);
    test("1/2", 8, 10, 5, "0.92383#10+0.375#5i", Less, Less);
    test("1/2", 360, 10, 5, "1.0000#10+0.00879#5i", Greater, Greater);
    test("-1/2", 0, 10, 5, "NaN+NaN*i", Equal, Equal);
    test("-1/2", 1, 10, 5, "-1.0000#10-0.0i", Equal, Equal);
    test("-1/2", 3, 10, 5, "0.50000#10-0.875#5i", Equal, Less);
    test("-1/2", 8, 10, 5, "0.92383#10-0.375#5i", Less, Greater);
    test("-1/2", 360, 10, 5, "1.0000#10-0.00879#5i", Greater, Less);
    test("1/3", 0, 10, 5, "NaN+NaN*i", Equal, Equal);
    test("1/3", 1, 10, 5, "-0.50000#10+0.875#5i", Equal, Greater);
    test("1/3", 3, 10, 5, "0.76562#10+0.656#5i", Less, Greater);
    test("1/3", 8, 10, 5, "0.96582#10+0.266#5i", Less, Greater);
    test("1/3", 360, 10, 5, "1.0000#10+0.00586#5i", Greater, Greater);
    test("-2/3", 0, 10, 5, "NaN+NaN*i", Equal, Equal);
    test("-2/3", 1, 10, 5, "-0.50000#10+0.875#5i", Equal, Greater);
    test("-2/3", 3, 10, 5, "0.17358#10-1.00#5i", Less, Less);
    test("-2/3", 8, 10, 5, "0.86621#10-0.500#5i", Greater, Equal);
    test("-2/3", 360, 10, 5, "1.0000#10-0.0117#5i", Greater, Less);
    test("3/4", 0, 10, 5, "NaN+NaN*i", Equal, Equal);
    test("3/4", 1, 10, 5, "-1.00#5i", Equal, Equal);
    test("3/4", 3, 10, 5, "1.00#5i", Equal, Equal);
    test("3/4", 8, 10, 5, "0.83105#10+0.562#5i", Less, Greater);
    test("3/4", 360, 10, 5, "1.0000#10+0.0132#5i", Greater, Greater);
    test("22/7", 0, 10, 5, "NaN+NaN*i", Equal, Equal);
    test("22/7", 1, 10, 5, "0.62305#10+0.781#5i", Less, Less);
    test("22/7", 3, 10, 5, "0.95605#10+0.297#5i", Greater, Greater);
    test("22/7", 8, 10, 5, "-0.78223#10+0.625#5i", Less, Greater);
    test("22/7", 360, 10, 5, "0.99805#10+0.0547#5i", Less, Less);
    test("-355/113", 0, 10, 5, "NaN+NaN*i", Equal, Equal);
    test("-355/113", 1, 10, 5, "0.62988#10-0.781#5i", Greater, Less);
    test("-355/113", 3, 10, 5, "0.95605#10-0.297#5i", Less, Less);
    test("-355/113", 8, 10, 5, "-0.78125#10-0.625#5i", Less, Less);
    test(
        "-355/113",
        360,
        10,
        5,
        "0.99805#10-0.0547#5i",
        Less,
        Greater,
    );
    test("100/3", 0, 10, 5, "NaN+NaN*i", Equal, Equal);
    test("100/3", 1, 10, 5, "-0.50000#10+0.875#5i", Equal, Greater);
    test("100/3", 3, 10, 5, "0.76562#10+0.656#5i", Less, Greater);
    test("100/3", 8, 10, 5, "0.50000#10+0.875#5i", Equal, Greater);
    test("100/3", 360, 10, 5, "0.83594#10+0.562#5i", Greater, Greater);
    test("45", 0, 10, 5, "NaN+NaN*i", Equal, Equal);
    test("45", 1, 10, 5, "1.0000#10", Equal, Equal);
    test("45", 3, 10, 5, "1.0000#10", Equal, Equal);
    test("45", 8, 10, 5, "-0.70703#10-0.719#5i", Greater, Less);
    test("45", 360, 10, 5, "0.70703#10+0.719#5i", Less, Greater);
    test(
        "1/1000000000000000000000",
        0,
        10,
        5,
        "NaN+NaN*i",
        Equal,
        Equal,
    );
    test(
        "1/1000000000000000000000",
        1,
        10,
        5,
        "1.0000#10+6.35e-21#5i",
        Greater,
        Greater,
    );
    test(
        "1/1000000000000000000000",
        3,
        10,
        5,
        "1.0000#10+2.12e-21#5i",
        Greater,
        Greater,
    );
    test(
        "1/1000000000000000000000",
        8,
        10,
        5,
        "1.0000#10+7.94e-22#5i",
        Greater,
        Greater,
    );
    test(
        "1/1000000000000000000000",
        360,
        10,
        5,
        "1.0000#10+1.74e-23#5i",
        Greater,
        Less,
    );
    test(
        "1000000000000000000001/3",
        0,
        10,
        5,
        "NaN+NaN*i",
        Equal,
        Equal,
    );
    test(
        "1000000000000000000001/3",
        1,
        10,
        5,
        "-0.50000#10-0.875#5i",
        Equal,
        Less,
    );
    test(
        "1000000000000000000001/3",
        3,
        10,
        5,
        "0.17358#10+1.00#5i",
        Less,
        Greater,
    );
    test(
        "1000000000000000000001/3",
        8,
        10,
        5,
        "-0.25879#10-0.969#5i",
        Greater,
        Less,
    );
    test(
        "1000000000000000000001/3",
        360,
        10,
        5,
        "0.89648#10-0.438#5i",
        Greater,
        Greater,
    );
}

#[test]
#[should_panic]
fn cis_with_period_rational_prec_round_fail_1() {
    let x = Rational::from_str("100/3").unwrap();
    ComplexFloat::cis_with_period_rational_prec_round(x, 360, 0, 10, Floor, Floor);
}

#[test]
#[should_panic]
fn cis_with_period_rational_prec_round_ref_fail_1() {
    let x = Rational::from_str("100/3").unwrap();
    ComplexFloat::cis_with_period_rational_prec_round_ref(&x, 360, 0, 10, Floor, Floor);
}

#[test]
#[should_panic]
fn cis_with_period_rational_prec_round_fail_2() {
    let x = Rational::from_str("100/3").unwrap();
    ComplexFloat::cis_with_period_rational_prec_round(x, 360, 10, 0, Floor, Floor);
}

#[test]
#[should_panic]
fn cis_with_period_rational_prec_round_ref_fail_2() {
    let x = Rational::from_str("100/3").unwrap();
    ComplexFloat::cis_with_period_rational_prec_round_ref(&x, 360, 10, 0, Floor, Floor);
}

#[test]
#[should_panic]
fn cis_with_period_rational_prec_round_fail_3() {
    let x = Rational::from_str("100/3").unwrap();
    ComplexFloat::cis_with_period_rational_prec_round(x, 360, 5, 5, Exact, Floor);
}

#[test]
#[should_panic]
fn cis_with_period_rational_prec_round_ref_fail_3() {
    let x = Rational::from_str("100/3").unwrap();
    ComplexFloat::cis_with_period_rational_prec_round_ref(&x, 360, 5, 5, Exact, Floor);
}

#[test]
#[should_panic]
fn cis_with_period_rational_prec_round_fail_4() {
    let x = Rational::from_str("100/3").unwrap();
    ComplexFloat::cis_with_period_rational_prec_round(x, 360, 5, 5, Floor, Exact);
}

#[test]
#[should_panic]
fn cis_with_period_rational_prec_round_ref_fail_4() {
    let x = Rational::from_str("100/3").unwrap();
    ComplexFloat::cis_with_period_rational_prec_round_ref(&x, 360, 5, 5, Floor, Exact);
}

#[test]
#[should_panic]
fn cis_with_period_rational_prec_fail_1() {
    let x = Rational::from_str("100/3").unwrap();
    ComplexFloat::cis_with_period_rational_prec(x, 360, 0, 10);
}

#[test]
#[should_panic]
fn cis_with_period_rational_prec_ref_fail_1() {
    let x = Rational::from_str("100/3").unwrap();
    ComplexFloat::cis_with_period_rational_prec_ref(&x, 360, 0, 10);
}

#[test]
#[should_panic]
fn cis_with_period_rational_prec_fail_2() {
    let x = Rational::from_str("100/3").unwrap();
    ComplexFloat::cis_with_period_rational_prec(x, 360, 10, 0);
}

#[test]
#[should_panic]
fn cis_with_period_rational_prec_ref_fail_2() {
    let x = Rational::from_str("100/3").unwrap();
    ComplexFloat::cis_with_period_rational_prec_ref(&x, 360, 10, 0);
}

#[allow(clippy::needless_pass_by_value)]
fn cis_with_period_rational_prec_round_helper(
    (x, u, prec_re, prec_im, rm_re, rm_im): (Rational, u64, u64, u64, RoundingMode, RoundingMode),
) {
    let (z, o_re, o_im) = ComplexFloat::cis_with_period_rational_prec_round_ref(
        &x, u, prec_re, prec_im, rm_re, rm_im,
    );
    assert!(z.is_valid());
    let (z_alt, o_re_alt, o_im_alt) = ComplexFloat::cis_with_period_rational_prec_round(
        x.clone(),
        u,
        prec_re,
        prec_im,
        rm_re,
        rm_im,
    );
    assert_eq!(
        ComparableComplexFloatRef(&z_alt),
        ComparableComplexFloatRef(&z)
    );
    assert_eq!(o_re_alt, o_re);
    assert_eq!(o_im_alt, o_im);
    // - the parts are the cosine and the sine
    let (y, o) = Float::cos_with_period_rational_prec_round_ref(&x, u, prec_re, rm_re);
    assert_eq!(ComparableFloatRef(&y), ComparableFloatRef(&z.real));
    assert_eq!(o, o_re);
    let (y, o) = Float::sin_with_period_rational_prec_round_ref(&x, u, prec_im, rm_im);
    assert_eq!(ComparableFloatRef(&y), ComparableFloatRef(&z.imaginary));
    assert_eq!(o, o_im);
    // - agrees with the function for any absolute value
    let (z_alt, o_re_alt, o_im_alt) =
        ComplexFloat::from_polar_form_with_period_rational_prec_round_ref(
            &Rational::ONE,
            &x,
            u,
            prec_re,
            prec_im,
            rm_re,
            rm_im,
        );
    assert_eq!(
        ComparableComplexFloatRef(&z_alt),
        ComparableComplexFloatRef(&z)
    );
    assert_eq!(o_re_alt, o_re);
    assert_eq!(o_im_alt, o_im);
    if x != 0u32 {
        // - f(-x) = conj(f(x))
        let (z_alt, o_re_alt, o_im_alt) = ComplexFloat::cis_with_period_rational_prec_round(
            -&x, u, prec_re, prec_im, rm_re, -rm_im,
        );
        assert_eq!(
            ComparableComplexFloatRef(&z_alt),
            ComparableComplexFloatRef(&(&z).conjugate())
        );
        assert_eq!(o_re_alt, o_re);
        assert_eq!(o_im_alt, o_im.reverse());
    }
    if let Ok(y) = Float::try_from(&x) {
        // - agrees with the function of a `Float`, if x can be converted to one
        let (z_alt, o_re_alt, o_im_alt) =
            ComplexFloat::cis_with_period_prec_round(y, u, prec_re, prec_im, rm_re, rm_im);
        assert_eq!(
            ComparableComplexFloatRef(&z_alt),
            ComparableComplexFloatRef(&z)
        );
        assert_eq!(o_re_alt, o_re);
        assert_eq!(o_im_alt, o_im);
    }
}

#[test]
fn cis_with_period_rational_prec_round_properties() {
    rational_cis_with_period_part_precs_and_rms_gen()
        .test_properties(cis_with_period_rational_prec_round_helper);
}

#[allow(clippy::needless_pass_by_value)]
fn cis_with_period_rational_prec_helper((x, u, prec_re, prec_im): (Rational, u64, u64, u64)) {
    let (z, o_re, o_im) = ComplexFloat::cis_with_period_rational_prec_ref(&x, u, prec_re, prec_im);
    assert!(z.is_valid());
    let (z_alt, o_re_alt, o_im_alt) =
        ComplexFloat::cis_with_period_rational_prec(x.clone(), u, prec_re, prec_im);
    assert_eq!(
        ComparableComplexFloatRef(&z_alt),
        ComparableComplexFloatRef(&z)
    );
    assert_eq!(o_re_alt, o_re);
    assert_eq!(o_im_alt, o_im);
    let (z_alt, o_re_alt, o_im_alt) = ComplexFloat::cis_with_period_rational_prec_round_ref(
        &x, u, prec_re, prec_im, Nearest, Nearest,
    );
    assert_eq!(
        ComparableComplexFloatRef(&z_alt),
        ComparableComplexFloatRef(&z)
    );
    assert_eq!(o_re_alt, o_re);
    assert_eq!(o_im_alt, o_im);
}

#[test]
fn cis_with_period_rational_prec_properties() {
    rational_period_part_precs_gen().test_properties(cis_with_period_rational_prec_helper);
}

#[test]
fn test_cis_pi_rational_prec_round() {
    let test = |s,
                prec_re: u64,
                prec_im: u64,
                rm_re,
                rm_im,
                out: &str,
                o_re_out: Ordering,
                o_im_out: Ordering| {
        let x = Rational::from_str(s).unwrap();
        for (z, o_re, o_im) in [
            ComplexFloat::cis_pi_rational_prec_round_ref(&x, prec_re, prec_im, rm_re, rm_im),
            ComplexFloat::cis_pi_rational_prec_round(x.clone(), prec_re, prec_im, rm_re, rm_im),
        ] {
            assert!(z.is_valid());
            assert_eq!(ComparableComplexFloatRef(&z).to_string(), out);
            assert_eq!(o_re, o_re_out);
            assert_eq!(o_im, o_im_out);
        }
    };
    test("3/7", 1, 1, Floor, Ceiling, "0.12#1+1.0#1i", Less, Greater);
    test("3/7", 1, 1, Ceiling, Floor, "0.25#1+0.50#1i", Greater, Less);
    test("3/7", 1, 1, Down, Up, "0.12#1+1.0#1i", Less, Greater);
    test("3/7", 1, 1, Up, Down, "0.25#1+0.50#1i", Greater, Less);
    test(
        "3/7",
        1,
        1,
        Nearest,
        Nearest,
        "0.25#1+1.0#1i",
        Greater,
        Greater,
    );
    test(
        "3/7",
        1,
        100,
        Floor,
        Ceiling,
        "0.12#1+0.97492791218182360701813168299400#100i",
        Less,
        Greater,
    );
    test(
        "3/7",
        1,
        100,
        Ceiling,
        Floor,
        "0.25#1+0.97492791218182360701813168299321#100i",
        Greater,
        Less,
    );
    test(
        "3/7",
        1,
        100,
        Down,
        Up,
        "0.12#1+0.97492791218182360701813168299400#100i",
        Less,
        Greater,
    );
    test(
        "3/7",
        1,
        100,
        Up,
        Down,
        "0.25#1+0.97492791218182360701813168299321#100i",
        Greater,
        Less,
    );
    test(
        "3/7",
        1,
        100,
        Nearest,
        Nearest,
        "0.25#1+0.97492791218182360701813168299400#100i",
        Greater,
        Greater,
    );
    test(
        "3/7",
        100,
        1,
        Floor,
        Ceiling,
        "0.22252093395631440428890256449676#100+1.0#1i",
        Less,
        Greater,
    );
    test(
        "3/7",
        100,
        1,
        Ceiling,
        Floor,
        "0.22252093395631440428890256449696#100+0.50#1i",
        Greater,
        Less,
    );
    test(
        "3/7",
        100,
        1,
        Down,
        Up,
        "0.22252093395631440428890256449676#100+1.0#1i",
        Less,
        Greater,
    );
    test(
        "3/7",
        100,
        1,
        Up,
        Down,
        "0.22252093395631440428890256449696#100+0.50#1i",
        Greater,
        Less,
    );
    test(
        "3/7",
        100,
        1,
        Nearest,
        Nearest,
        "0.22252093395631440428890256449676#100+1.0#1i",
        Less,
        Greater,
    );
    test(
        "3/7",
        20,
        53,
        Floor,
        Ceiling,
        "0.22252083#20+0.97492791218182362#53i",
        Less,
        Greater,
    );
    test(
        "3/7",
        20,
        53,
        Ceiling,
        Floor,
        "0.22252107#20+0.97492791218182351#53i",
        Greater,
        Less,
    );
    test(
        "3/7",
        20,
        53,
        Down,
        Up,
        "0.22252083#20+0.97492791218182362#53i",
        Less,
        Greater,
    );
    test(
        "3/7",
        20,
        53,
        Up,
        Down,
        "0.22252107#20+0.97492791218182351#53i",
        Greater,
        Less,
    );
    test(
        "3/7",
        20,
        53,
        Nearest,
        Nearest,
        "0.22252083#20+0.97492791218182362#53i",
        Less,
        Greater,
    );
    test("0", 10, 5, Nearest, Floor, "1.0000#10", Equal, Equal);
    test("1", 10, 5, Nearest, Floor, "-1.0000#10", Equal, Equal);
    test("-1", 10, 5, Nearest, Floor, "-1.0000#10-0.0i", Equal, Equal);
    test("1/2", 10, 5, Nearest, Floor, "1.00#5i", Equal, Equal);
    test("-1/2", 10, 5, Nearest, Floor, "-1.00#5i", Equal, Equal);
    test(
        "1/3",
        10,
        5,
        Nearest,
        Floor,
        "0.50000#10+0.844#5i",
        Equal,
        Less,
    );
    test(
        "-2/3",
        10,
        5,
        Nearest,
        Floor,
        "-0.50000#10-0.875#5i",
        Equal,
        Less,
    );
    test(
        "3/4",
        10,
        5,
        Nearest,
        Floor,
        "-0.70703#10+0.688#5i",
        Greater,
        Less,
    );
    test(
        "22/7",
        10,
        5,
        Nearest,
        Floor,
        "-0.90137#10-0.438#5i",
        Less,
        Less,
    );
    test(
        "-355/113",
        10,
        5,
        Nearest,
        Floor,
        "-0.90234#10+0.422#5i",
        Greater,
        Less,
    );
    test(
        "100/3",
        10,
        5,
        Nearest,
        Floor,
        "-0.50000#10-0.875#5i",
        Equal,
        Less,
    );
    test("45", 10, 5, Nearest, Floor, "-1.0000#10", Equal, Equal);
    test(
        "1/1000000000000000000000",
        10,
        5,
        Nearest,
        Floor,
        "1.0000#10+3.07e-21#5i",
        Greater,
        Less,
    );
    test(
        "1000000000000000000001/3",
        10,
        5,
        Nearest,
        Floor,
        "0.50000#10-0.875#5i",
        Equal,
        Less,
    );
    test("1/2", 1, 1, Exact, Exact, "1.0#1i", Equal, Equal);
    test("-1", 1, 1, Exact, Exact, "-1.0#1-0.0i", Equal, Equal);
}

#[test]
fn test_cis_pi_rational_prec() {
    let test =
        |s, prec_re: u64, prec_im: u64, out: &str, o_re_out: Ordering, o_im_out: Ordering| {
            let x = Rational::from_str(s).unwrap();
            for (z, o_re, o_im) in [
                ComplexFloat::cis_pi_rational_prec_ref(&x, prec_re, prec_im),
                ComplexFloat::cis_pi_rational_prec(x.clone(), prec_re, prec_im),
            ] {
                assert!(z.is_valid());
                assert_eq!(ComparableComplexFloatRef(&z).to_string(), out);
                assert_eq!(o_re, o_re_out);
                assert_eq!(o_im, o_im_out);
            }
        };
    test("3/7", 1, 1, "0.25#1+1.0#1i", Greater, Greater);
    test(
        "3/7",
        1,
        100,
        "0.25#1+0.97492791218182360701813168299400#100i",
        Greater,
        Greater,
    );
    test(
        "3/7",
        100,
        1,
        "0.22252093395631440428890256449676#100+1.0#1i",
        Less,
        Greater,
    );
    test(
        "3/7",
        20,
        53,
        "0.22252083#20+0.97492791218182362#53i",
        Less,
        Greater,
    );
    test("0", 10, 5, "1.0000#10", Equal, Equal);
    test("1", 10, 5, "-1.0000#10", Equal, Equal);
    test("-1", 10, 5, "-1.0000#10-0.0i", Equal, Equal);
    test("1/2", 10, 5, "1.00#5i", Equal, Equal);
    test("-1/2", 10, 5, "-1.00#5i", Equal, Equal);
    test("1/3", 10, 5, "0.50000#10+0.875#5i", Equal, Greater);
    test("-2/3", 10, 5, "-0.50000#10-0.875#5i", Equal, Less);
    test("3/4", 10, 5, "-0.70703#10+0.719#5i", Greater, Greater);
    test("22/7", 10, 5, "-0.90137#10-0.438#5i", Less, Less);
    test("-355/113", 10, 5, "-0.90234#10+0.438#5i", Greater, Greater);
    test("100/3", 10, 5, "-0.50000#10-0.875#5i", Equal, Less);
    test("45", 10, 5, "-1.0000#10", Equal, Equal);
    test(
        "1/1000000000000000000000",
        10,
        5,
        "1.0000#10+3.18e-21#5i",
        Greater,
        Greater,
    );
    test(
        "1000000000000000000001/3",
        10,
        5,
        "0.50000#10-0.875#5i",
        Equal,
        Less,
    );
}

#[test]
#[should_panic]
fn cis_pi_rational_prec_round_fail_1() {
    let x = Rational::from_str("3/7").unwrap();
    ComplexFloat::cis_pi_rational_prec_round(x, 0, 10, Floor, Floor);
}

#[test]
#[should_panic]
fn cis_pi_rational_prec_round_ref_fail_1() {
    let x = Rational::from_str("3/7").unwrap();
    ComplexFloat::cis_pi_rational_prec_round_ref(&x, 0, 10, Floor, Floor);
}

#[test]
#[should_panic]
fn cis_pi_rational_prec_round_fail_2() {
    let x = Rational::from_str("3/7").unwrap();
    ComplexFloat::cis_pi_rational_prec_round(x, 10, 0, Floor, Floor);
}

#[test]
#[should_panic]
fn cis_pi_rational_prec_round_ref_fail_2() {
    let x = Rational::from_str("3/7").unwrap();
    ComplexFloat::cis_pi_rational_prec_round_ref(&x, 10, 0, Floor, Floor);
}

#[test]
#[should_panic]
fn cis_pi_rational_prec_round_fail_3() {
    let x = Rational::from_str("3/7").unwrap();
    ComplexFloat::cis_pi_rational_prec_round(x, 5, 5, Exact, Floor);
}

#[test]
#[should_panic]
fn cis_pi_rational_prec_round_ref_fail_3() {
    let x = Rational::from_str("3/7").unwrap();
    ComplexFloat::cis_pi_rational_prec_round_ref(&x, 5, 5, Exact, Floor);
}

#[test]
#[should_panic]
fn cis_pi_rational_prec_round_fail_4() {
    let x = Rational::from_str("3/7").unwrap();
    ComplexFloat::cis_pi_rational_prec_round(x, 5, 5, Floor, Exact);
}

#[test]
#[should_panic]
fn cis_pi_rational_prec_round_ref_fail_4() {
    let x = Rational::from_str("3/7").unwrap();
    ComplexFloat::cis_pi_rational_prec_round_ref(&x, 5, 5, Floor, Exact);
}

#[test]
#[should_panic]
fn cis_pi_rational_prec_fail_1() {
    let x = Rational::from_str("3/7").unwrap();
    ComplexFloat::cis_pi_rational_prec(x, 0, 10);
}

#[test]
#[should_panic]
fn cis_pi_rational_prec_ref_fail_1() {
    let x = Rational::from_str("3/7").unwrap();
    ComplexFloat::cis_pi_rational_prec_ref(&x, 0, 10);
}

#[test]
#[should_panic]
fn cis_pi_rational_prec_fail_2() {
    let x = Rational::from_str("3/7").unwrap();
    ComplexFloat::cis_pi_rational_prec(x, 10, 0);
}

#[test]
#[should_panic]
fn cis_pi_rational_prec_ref_fail_2() {
    let x = Rational::from_str("3/7").unwrap();
    ComplexFloat::cis_pi_rational_prec_ref(&x, 10, 0);
}

#[allow(clippy::needless_pass_by_value)]
fn cis_pi_rational_prec_round_helper(
    (x, prec_re, prec_im, rm_re, rm_im): (Rational, u64, u64, RoundingMode, RoundingMode),
) {
    let (z, o_re, o_im) =
        ComplexFloat::cis_pi_rational_prec_round_ref(&x, prec_re, prec_im, rm_re, rm_im);
    assert!(z.is_valid());
    let (z_alt, o_re_alt, o_im_alt) =
        ComplexFloat::cis_pi_rational_prec_round(x.clone(), prec_re, prec_im, rm_re, rm_im);
    assert_eq!(
        ComparableComplexFloatRef(&z_alt),
        ComparableComplexFloatRef(&z)
    );
    assert_eq!(o_re_alt, o_re);
    assert_eq!(o_im_alt, o_im);
    // - the parts are the cosine and the sine
    let (y, o) = Float::cos_pi_rational_prec_round_ref(&x, prec_re, rm_re);
    assert_eq!(ComparableFloatRef(&y), ComparableFloatRef(&z.real));
    assert_eq!(o, o_re);
    let (y, o) = Float::sin_pi_rational_prec_round_ref(&x, prec_im, rm_im);
    assert_eq!(ComparableFloatRef(&y), ComparableFloatRef(&z.imaginary));
    assert_eq!(o, o_im);
    // - agrees with the function for any absolute value
    let (z_alt, o_re_alt, o_im_alt) = ComplexFloat::from_polar_form_pi_rational_prec_round_ref(
        &Rational::ONE,
        &x,
        prec_re,
        prec_im,
        rm_re,
        rm_im,
    );
    assert_eq!(
        ComparableComplexFloatRef(&z_alt),
        ComparableComplexFloatRef(&z)
    );
    assert_eq!(o_re_alt, o_re);
    assert_eq!(o_im_alt, o_im);
    if x != 0u32 {
        // - f(-x) = conj(f(x))
        let (z_alt, o_re_alt, o_im_alt) =
            ComplexFloat::cis_pi_rational_prec_round(-&x, prec_re, prec_im, rm_re, -rm_im);
        assert_eq!(
            ComparableComplexFloatRef(&z_alt),
            ComparableComplexFloatRef(&(&z).conjugate())
        );
        assert_eq!(o_re_alt, o_re);
        assert_eq!(o_im_alt, o_im.reverse());
    }
    // - agrees with the function for angles with a period of 2
    let (z_alt, o_re_alt, o_im_alt) = ComplexFloat::cis_with_period_rational_prec_round_ref(
        &x, 2, prec_re, prec_im, rm_re, rm_im,
    );
    assert_eq!(
        ComparableComplexFloatRef(&z_alt),
        ComparableComplexFloatRef(&z)
    );
    assert_eq!(o_re_alt, o_re);
    assert_eq!(o_im_alt, o_im);
    if let Ok(y) = Float::try_from(&x) {
        // - agrees with the function of a `Float`, if x can be converted to one
        let (z_alt, o_re_alt, o_im_alt) =
            ComplexFloat::cis_pi_prec_round(y, prec_re, prec_im, rm_re, rm_im);
        assert_eq!(
            ComparableComplexFloatRef(&z_alt),
            ComparableComplexFloatRef(&z)
        );
        assert_eq!(o_re_alt, o_re);
        assert_eq!(o_im_alt, o_im);
    }
}

#[test]
fn cis_pi_rational_prec_round_properties() {
    rational_cis_pi_part_precs_and_rms_gen().test_properties(cis_pi_rational_prec_round_helper);
}

#[allow(clippy::needless_pass_by_value)]
fn cis_pi_rational_prec_helper((x, prec_re, prec_im): (Rational, u64, u64)) {
    let (z, o_re, o_im) = ComplexFloat::cis_pi_rational_prec_ref(&x, prec_re, prec_im);
    assert!(z.is_valid());
    let (z_alt, o_re_alt, o_im_alt) =
        ComplexFloat::cis_pi_rational_prec(x.clone(), prec_re, prec_im);
    assert_eq!(
        ComparableComplexFloatRef(&z_alt),
        ComparableComplexFloatRef(&z)
    );
    assert_eq!(o_re_alt, o_re);
    assert_eq!(o_im_alt, o_im);
    let (z_alt, o_re_alt, o_im_alt) =
        ComplexFloat::cis_pi_rational_prec_round_ref(&x, prec_re, prec_im, Nearest, Nearest);
    assert_eq!(
        ComparableComplexFloatRef(&z_alt),
        ComparableComplexFloatRef(&z)
    );
    assert_eq!(o_re_alt, o_re);
    assert_eq!(o_im_alt, o_im);
}

#[test]
fn cis_pi_rational_prec_properties() {
    rational_part_precs_gen().test_properties(cis_pi_rational_prec_helper);
}
