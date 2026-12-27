// Copyright © 2026 Mikhail Hogrefe
//
// This file is part of Malachite.
//
// Malachite is free software: you can redistribute it and/or modify it under the terms of the GNU
// Lesser General Public License (LGPL) as published by the Free Software Foundation; either version
// 3 of the License, or (at your option) any later version. See <https://www.gnu.org/licenses/>.

use core::str::FromStr;
use malachite_base::num::arithmetic::traits::{Conjugate, MulI, Square};
use malachite_base::num::basic::traits::Infinity;
use malachite_base::num::conversion::traits::{FromStringBase, ToStringBase};
use malachite_base::oracle_row;
use malachite_base::rounding_modes::RoundingMode::{self, *};
use malachite_float::big_exponent_float::ComparableBigExponentFloatRef;
use malachite_float::test_util::big_exponent_float::big_exponent_float_exponent_is_small;
use malachite_float::test_util::generators::{
    complex_big_exponent_float_unsigned_pair_gen_var_3,
    complex_big_exponent_float_unsigned_rounding_mode_triple_gen_var_1,
    complex_float_unsigned_rounding_mode_triple_gen_var_1,
};
use malachite_float::{BigExponentFloat, ComplexBigExponentFloat};
use std::cmp::Ordering::{self, *};

#[test]
fn test_abs_prec_round() {
    let test = |s, prec: u64, rm, out: &str, o_out: Ordering| {
        let x = ComplexBigExponentFloat::from_str(s).unwrap();
        for (y, o) in [x.clone().abs_prec_round(prec, rm), x.abs_prec_round_ref(prec, rm)] {
            assert!(y.is_valid());
            assert_eq!(y.to_string(), out);
            assert_eq!(o, o_out);
        }
    };
    test("0.33333333-2.7182818i", 1, Floor, "2.0", Less);
    test("0.33333333-2.7182818i", 1, Ceiling, "4.0", Greater);
    test("0.33333333-2.7182818i", 1, Down, "2.0", Less);
    test("0.33333333-2.7182818i", 1, Up, "4.0", Greater);
    test("0.33333333-2.7182818i", 1, Nearest, "2.0", Less);
    test("0.33333333-2.7182818i", 20, Floor, "2.738640", Less);
    test("0.33333333-2.7182818i", 20, Ceiling, "2.7386436", Greater);
    test("0.33333333-2.7182818i", 20, Down, "2.738640", Less);
    test("0.33333333-2.7182818i", 20, Up, "2.7386436", Greater);
    test("0.33333333-2.7182818i", 20, Nearest, "2.7386436", Greater);
    test(
        "0.33333333-2.7182818i",
        100,
        Floor,
        "2.738643292215180604089811384024",
        Less,
    );
    test(
        "0.33333333-2.7182818i",
        100,
        Ceiling,
        "2.7386432922151806040898113840273",
        Greater,
    );
    test(
        "0.33333333-2.7182818i",
        100,
        Down,
        "2.738643292215180604089811384024",
        Less,
    );
    test(
        "0.33333333-2.7182818i",
        100,
        Up,
        "2.7386432922151806040898113840273",
        Greater,
    );
    test(
        "0.33333333-2.7182818i",
        100,
        Nearest,
        "2.7386432922151806040898113840273",
        Greater,
    );
    test("3.0+4.0i", 3, Exact, "5.0", Equal);
    test("3.0-4.0i", 1, Floor, "4.0", Less);
    test("-3.0+4.0i", 1, Ceiling, "8.0", Greater);
    test("1.0e100-1.0e-100i", 10, Floor, "9.979e99", Less);
    test("1.0e100-1.0e-100i", 10, Ceiling, "9.9964e99", Greater);
    test("1.0e100-1.0e-100i", 10, Nearest, "9.979e99", Less);
    test("Infinity+NaN*i", 1, Floor, "Infinity", Equal);
    test("NaN-Infinity*i", 1, Floor, "Infinity", Equal);
    test("-Infinity+1.0i", 1, Floor, "Infinity", Equal);
    test("-Infinity-Infinity*i", 1, Floor, "Infinity", Equal);
    test("NaN", 1, Floor, "NaN", Equal);
    test("1.0+NaN*i", 1, Floor, "NaN", Equal);
    test("NaN+NaN*i", 1, Floor, "NaN", Equal);
    test("NaN+0.0i", 1, Floor, "NaN", Equal);
    test("0.0", 1, Floor, "0.0", Equal);
    test("-0.0-0.0i", 1, Floor, "0.0", Equal);
    test("1.5-0.0i", 1, Floor, "1.0", Less);
    test("-0.0-1.5i", 1, Floor, "1.0", Less);
    test("-3.0", 1, Floor, "2.0", Less);
    test("1.0+1.0i", 1, Floor, "1.0", Less);
    test("Infinity+NaN*i", 1, Exact, "Infinity", Equal);
    test("NaN", 1, Exact, "NaN", Equal);
    test("0.0", 1, Exact, "0.0", Equal);
}

#[test]
fn test_abs_prec() {
    let test = |s, prec: u64, out: &str, o_out: Ordering| {
        let x = ComplexBigExponentFloat::from_str(s).unwrap();
        for (y, o) in [x.clone().abs_prec(prec), x.abs_prec_ref(prec)] {
            assert!(y.is_valid());
            assert_eq!(y.to_string(), out);
            assert_eq!(o, o_out);
        }
    };
    test("0.33333333-2.7182818i", 1, "2.0", Less);
    test("0.33333333-2.7182818i", 5, "2.75", Greater);
    test("0.33333333-2.7182818i", 20, "2.7386436", Greater);
    test(
        "0.33333333-2.7182818i",
        100,
        "2.7386432922151806040898113840273",
        Greater,
    );
    test("3.0+4.0i", 1, "4.0", Less);
    test("3.0+4.0i", 2, "4.0", Less);
    test("3.0+4.0i", 3, "5.0", Equal);
    test("1.0e100-1.0e-100i", 10, "9.979e99", Less);
    test("Infinity+NaN*i", 1, "Infinity", Equal);
    test("NaN-Infinity*i", 1, "Infinity", Equal);
    test("-Infinity+1.0i", 1, "Infinity", Equal);
    test("-Infinity-Infinity*i", 1, "Infinity", Equal);
    test("NaN", 1, "NaN", Equal);
    test("1.0+NaN*i", 1, "NaN", Equal);
    test("NaN+NaN*i", 1, "NaN", Equal);
    test("NaN+0.0i", 1, "NaN", Equal);
    test("0.0", 1, "0.0", Equal);
    test("-0.0-0.0i", 1, "0.0", Equal);
    test("1.5-0.0i", 1, "2.0", Greater);
    test("-0.0-1.5i", 1, "2.0", Greater);
    test("-3.0", 1, "4.0", Greater);
    test("1.0+1.0i", 1, "1.0", Less);
}

#[test]
#[should_panic]
fn abs_prec_round_fail_1() {
    let x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.abs_prec_round(0, Floor);
}

#[test]
#[should_panic]
fn abs_prec_round_ref_fail_1() {
    let x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.abs_prec_round_ref(0, Floor);
}

#[test]
#[should_panic]
fn abs_prec_round_fail_2() {
    let x = ComplexBigExponentFloat::from_str("Infinity+NaN*i").unwrap();
    x.abs_prec_round(0, Floor);
}

#[test]
#[should_panic]
fn abs_prec_round_ref_fail_2() {
    let x = ComplexBigExponentFloat::from_str("Infinity+NaN*i").unwrap();
    x.abs_prec_round_ref(0, Floor);
}

#[test]
#[should_panic]
fn abs_prec_round_fail_3() {
    let x = ComplexBigExponentFloat::from_str("1.0+2.0i").unwrap();
    x.abs_prec_round(100, Exact);
}

#[test]
#[should_panic]
fn abs_prec_round_ref_fail_3() {
    let x = ComplexBigExponentFloat::from_str("1.0+2.0i").unwrap();
    x.abs_prec_round_ref(100, Exact);
}

#[test]
#[should_panic]
fn abs_prec_round_fail_4() {
    let x = ComplexBigExponentFloat::from_str("3.0+4.0i").unwrap();
    x.abs_prec_round(1, Exact);
}

#[test]
#[should_panic]
fn abs_prec_round_ref_fail_4() {
    let x = ComplexBigExponentFloat::from_str("3.0+4.0i").unwrap();
    x.abs_prec_round_ref(1, Exact);
}

#[test]
#[should_panic]
fn abs_prec_fail_1() {
    let x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.abs_prec(0);
}

#[test]
#[should_panic]
fn abs_prec_ref_fail_1() {
    let x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.abs_prec_ref(0);
}

#[test]
#[should_panic]
fn abs_prec_fail_2() {
    let x = ComplexBigExponentFloat::from_str("Infinity+NaN*i").unwrap();
    x.abs_prec(0);
}

#[test]
#[should_panic]
fn abs_prec_ref_fail_2() {
    let x = ComplexBigExponentFloat::from_str("Infinity+NaN*i").unwrap();
    x.abs_prec_ref(0);
}

// The exact squared absolute value of a finite value, only computed for small exponents.
fn exact_abs_squared(x: &ComplexBigExponentFloat) -> Option<BigExponentFloat> {
    let (a, b) = (&x.real, &x.imaginary);
    if a.is_finite()
        && b.is_finite()
        && big_exponent_float_exponent_is_small(a)
        && big_exponent_float_exponent_is_small(b)
    {
        Some(a.square() + b.square())
    } else {
        None
    }
}

fn abs_prec_round_helper((x, prec, rm): (ComplexBigExponentFloat, u64, RoundingMode)) {
    let (y, o) = x.abs_prec_round_ref(prec, rm);
    assert!(y.is_valid());
    let (z, p) = x.clone().abs_prec_round(prec, rm);
    assert!(z.is_valid());
    assert_eq!(
        ComparableBigExponentFloatRef(&y),
        ComparableBigExponentFloatRef(&z)
    );
    assert_eq!(o, p);
    if rm == Nearest {
        let (z, p) = x.abs_prec_ref(prec);
        assert_eq!(
            ComparableBigExponentFloatRef(&y),
            ComparableBigExponentFloatRef(&z)
        );
        assert_eq!(o, p);
    }

    // - unaffected by negation, conjugation, and multiplication by i
    for w in [-&x, (&x).conjugate(), (&x).mul_i()] {
        let (z, p) = w.abs_prec_round_ref(prec, rm);
        assert_eq!(
            ComparableBigExponentFloatRef(&y),
            ComparableBigExponentFloatRef(&z)
        );
        assert_eq!(o, p);
    }
    // - never negative
    assert!(y.is_nan() || y >= 0u32);
    if x.real.is_infinite() || x.imaginary.is_infinite() {
        assert_eq!(y, BigExponentFloat::INFINITY);
        assert_eq!(o, Equal);
    } else if x.real.is_nan() || x.imaginary.is_nan() {
        assert!(y.is_nan());
        assert_eq!(o, Equal);
    }
    // - the comparison with the exact result is the same as that of the squares
    if let Some(z) = exact_abs_squared(&x) {
        assert_eq!((&y).square().partial_cmp(&z), Some(o));
    }
}

#[test]
fn abs_prec_round_properties() {
    complex_big_exponent_float_unsigned_rounding_mode_triple_gen_var_1()
        .test_properties(abs_prec_round_helper);

    // - the same as for `ComplexFloat`s, when nothing overflows or underflows
    complex_float_unsigned_rounding_mode_triple_gen_var_1().test_properties(|(x, prec, rm)| {
        let (y, o) = x.abs_prec_round_ref(prec, rm);
        let (z, p) = ComplexBigExponentFloat::from(&x).abs_prec_round(prec, rm);
        assert_eq!(
            ComparableBigExponentFloatRef(&BigExponentFloat::from(y)),
            ComparableBigExponentFloatRef(&z)
        );
        assert_eq!(o, p);
    });
}

fn abs_prec_helper((x, prec): (ComplexBigExponentFloat, u64)) {
    let (y, o) = x.abs_prec_ref(prec);
    assert!(y.is_valid());
    let (z, p) = x.clone().abs_prec(prec);
    assert!(z.is_valid());
    assert_eq!(
        ComparableBigExponentFloatRef(&y),
        ComparableBigExponentFloatRef(&z)
    );
    assert_eq!(o, p);
    let (z, p) = x.abs_prec_round_ref(prec, Nearest);
    assert_eq!(
        ComparableBigExponentFloatRef(&y),
        ComparableBigExponentFloatRef(&z)
    );
    assert_eq!(o, p);

    // - unaffected by negation, conjugation, and multiplication by i
    for w in [-&x, (&x).conjugate(), (&x).mul_i()] {
        let (z, p) = w.abs_prec_ref(prec);
        assert_eq!(
            ComparableBigExponentFloatRef(&y),
            ComparableBigExponentFloatRef(&z)
        );
        assert_eq!(o, p);
    }
    // - never negative
    assert!(y.is_nan() || y >= 0u32);
    if x.real.is_infinite() || x.imaginary.is_infinite() {
        assert_eq!(y, BigExponentFloat::INFINITY);
        assert_eq!(o, Equal);
    } else if x.real.is_nan() || x.imaginary.is_nan() {
        assert!(y.is_nan());
        assert_eq!(o, Equal);
    }
    // - the comparison with the exact result is the same as that of the squares
    if let Some(z) = exact_abs_squared(&x) {
        assert_eq!((&y).square().partial_cmp(&z), Some(o));
    }
}

#[test]
fn abs_prec_properties() {
    complex_big_exponent_float_unsigned_pair_gen_var_3().test_properties(abs_prec_helper);
}

#[test]
fn abs_extreme() {
    let test = |s, rm, out: &str, o_out: Ordering| {
        let x = ComplexBigExponentFloat::from_string_base(16, s).unwrap();
        let (y, o) = x.abs_prec_round_ref(10, rm);
        oracle_row!(
            "azurite",
            "az_complex_big_exponent_float",
            "({:#x}).abs_prec_round_ref(10, {rm}) = ({y:#x}, {o:?})",
            ComplexBigExponentFloat::from_string_base(16, s).unwrap()
        );
        assert!(y.is_valid());
        assert_eq!(y.to_string_base(16), out);
        assert_eq!(o, o_out);
    };
    test(
        "1.0E+10000000000000000000000+1.0i",
        Floor,
        "1.0E+10000000000000000000000",
        Less,
    );
    test(
        "1.0E+10000000000000000000000+1.0i",
        Ceiling,
        "1.008E+10000000000000000000000",
        Greater,
    );
    test(
        "1.0E+10000000000000000000000+1.0i",
        Down,
        "1.0E+10000000000000000000000",
        Less,
    );
    test(
        "1.0E+10000000000000000000000+1.0i",
        Up,
        "1.008E+10000000000000000000000",
        Greater,
    );
    test(
        "1.0E+10000000000000000000000+1.0i",
        Nearest,
        "1.0E+10000000000000000000000",
        Less,
    );
    test(
        "3.0E-10000000000000000000000-4.0E-10000000000000000000000i",
        Floor,
        "5.0E-10000000000000000000000",
        Equal,
    );
    test(
        "3.0E-10000000000000000000000-4.0E-10000000000000000000000i",
        Ceiling,
        "5.0E-10000000000000000000000",
        Equal,
    );
    test(
        "3.0E-10000000000000000000000-4.0E-10000000000000000000000i",
        Down,
        "5.0E-10000000000000000000000",
        Equal,
    );
    test(
        "3.0E-10000000000000000000000-4.0E-10000000000000000000000i",
        Up,
        "5.0E-10000000000000000000000",
        Equal,
    );
    test(
        "3.0E-10000000000000000000000-4.0E-10000000000000000000000i",
        Nearest,
        "5.0E-10000000000000000000000",
        Equal,
    );
    test(
        "1.0E+10000000000000000000000+1.0E-10000000000000000000000i",
        Floor,
        "1.0E+10000000000000000000000",
        Less,
    );
    test(
        "1.0E+10000000000000000000000+1.0E-10000000000000000000000i",
        Ceiling,
        "1.008E+10000000000000000000000",
        Greater,
    );
    test(
        "1.0E+10000000000000000000000+1.0E-10000000000000000000000i",
        Down,
        "1.0E+10000000000000000000000",
        Less,
    );
    test(
        "1.0E+10000000000000000000000+1.0E-10000000000000000000000i",
        Up,
        "1.008E+10000000000000000000000",
        Greater,
    );
    test(
        "1.0E+10000000000000000000000+1.0E-10000000000000000000000i",
        Nearest,
        "1.0E+10000000000000000000000",
        Less,
    );
}
