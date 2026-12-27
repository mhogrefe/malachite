// Copyright © 2026 Mikhail Hogrefe
//
// This file is part of Malachite.
//
// Malachite is free software: you can redistribute it and/or modify it under the terms of the GNU
// Lesser General Public License (LGPL) as published by the Free Software Foundation; either version
// 3 of the License, or (at your option) any later version. See <https://www.gnu.org/licenses/>.

use core::str::FromStr;
use malachite_base::num::arithmetic::traits::{
    Abs, AbsAssign, AbsSquared, Conjugate, Hypot, MulI, Square,
};
use malachite_base::num::basic::traits::{Infinity, Zero};
use malachite_base::num::conversion::traits::{ExactFrom, FromStringBase, ToStringBase};
use malachite_base::num::logic::traits::SignificantBits;
use malachite_base::oracle_row;
use malachite_base::rounding_modes::RoundingMode::{self, *};
use malachite_base::test_util::generators::common::GenConfig;
use malachite_float::test_util::generators::{
    complex_float_gen, complex_float_rounding_mode_pair_gen_var_1,
    complex_float_unsigned_pair_gen_var_3, complex_float_unsigned_rounding_mode_triple_gen_var_1,
    float_gen,
};
use malachite_float::{ComparableComplexFloatRef, ComparableFloatRef, ComplexFloat, Float};
use malachite_q::Rational;
use malachite_q::gaussian_rational::GaussianRational;
use std::cmp::Ordering::{self, *};
use std::cmp::max;

#[test]
fn test_abs_prec_round() {
    let test = |s, prec: u64, rm, out: &str, o_out: Ordering| {
        let x = ComplexFloat::from_str(s).unwrap();
        for (y, o) in [x.clone().abs_prec_round(prec, rm), x.abs_prec_round_ref(prec, rm)] {
            assert!(y.is_valid());
            assert_eq!(ComparableFloatRef(&y).to_string(), out);
            assert_eq!(o, o_out);
        }
    };
    test("0.33333333-2.7182818i", 1, Floor, "2.0#1", Less);
    test("0.33333333-2.7182818i", 1, Ceiling, "4.0#1", Greater);
    test("0.33333333-2.7182818i", 1, Down, "2.0#1", Less);
    test("0.33333333-2.7182818i", 1, Up, "4.0#1", Greater);
    test("0.33333333-2.7182818i", 1, Nearest, "2.0#1", Less);
    test("0.33333333-2.7182818i", 20, Floor, "2.7386398#20", Less);
    test(
        "0.33333333-2.7182818i",
        20,
        Ceiling,
        "2.7386436#20",
        Greater,
    );
    test("0.33333333-2.7182818i", 20, Down, "2.7386398#20", Less);
    test("0.33333333-2.7182818i", 20, Up, "2.7386436#20", Greater);
    test(
        "0.33333333-2.7182818i",
        20,
        Nearest,
        "2.7386436#20",
        Greater,
    );
    test(
        "0.33333333-2.7182818i",
        100,
        Floor,
        "2.7386432922151806040898113840241#100",
        Less,
    );
    test(
        "0.33333333-2.7182818i",
        100,
        Ceiling,
        "2.7386432922151806040898113840273#100",
        Greater,
    );
    test(
        "0.33333333-2.7182818i",
        100,
        Down,
        "2.7386432922151806040898113840241#100",
        Less,
    );
    test(
        "0.33333333-2.7182818i",
        100,
        Up,
        "2.7386432922151806040898113840273#100",
        Greater,
    );
    test(
        "0.33333333-2.7182818i",
        100,
        Nearest,
        "2.7386432922151806040898113840273#100",
        Greater,
    );
    test("3.0+4.0i", 3, Exact, "5.0#3", Equal);
    test("3.0-4.0i", 1, Floor, "4.0#1", Less);
    test("-3.0+4.0i", 1, Ceiling, "8.0#1", Greater);
    test("1.0e100-1.0e-100i", 10, Floor, "9.9793e99#10", Less);
    test("1.0e100-1.0e-100i", 10, Ceiling, "9.9964e99#10", Greater);
    test("1.0e100-1.0e-100i", 10, Nearest, "9.9793e99#10", Less);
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
    test("1.5-0.0i", 1, Floor, "1.0#1", Less);
    test("-0.0-1.5i", 1, Floor, "1.0#1", Less);
    test("-3.0", 1, Floor, "2.0#1", Less);
    test("1.0+1.0i", 1, Floor, "1.0#1", Less);
    test("Infinity+NaN*i", 1, Exact, "Infinity", Equal);
    test("NaN", 1, Exact, "NaN", Equal);
    test("0.0", 1, Exact, "0.0", Equal);
}

#[test]
fn test_abs_prec() {
    let test = |s, prec: u64, out: &str, o_out: Ordering| {
        let x = ComplexFloat::from_str(s).unwrap();
        for (y, o) in [x.clone().abs_prec(prec), x.abs_prec_ref(prec)] {
            assert!(y.is_valid());
            assert_eq!(ComparableFloatRef(&y).to_string(), out);
            assert_eq!(o, o_out);
        }
    };
    test("0.33333333-2.7182818i", 1, "2.0#1", Less);
    test("0.33333333-2.7182818i", 5, "2.75#5", Greater);
    test("0.33333333-2.7182818i", 20, "2.7386436#20", Greater);
    test(
        "0.33333333-2.7182818i",
        100,
        "2.7386432922151806040898113840273#100",
        Greater,
    );
    test("3.0+4.0i", 1, "4.0#1", Less);
    test("3.0+4.0i", 2, "4.0#2", Less);
    test("3.0+4.0i", 3, "5.0#3", Equal);
    test("1.0e100-1.0e-100i", 10, "9.9793e99#10", Less);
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
    test("1.5-0.0i", 1, "2.0#1", Greater);
    test("-0.0-1.5i", 1, "2.0#1", Greater);
    test("-3.0", 1, "4.0#1", Greater);
    test("1.0+1.0i", 1, "1.0#1", Less);
}

#[test]
fn test_abs_round() {
    let test = |s, rm, out: &str, o_out: Ordering| {
        let x = ComplexFloat::from_str(s).unwrap();
        for (y, o) in [x.clone().abs_round(rm), x.abs_round_ref(rm)] {
            assert!(y.is_valid());
            assert_eq!(ComparableFloatRef(&y).to_string(), out);
            assert_eq!(o, o_out);
        }
    };
    test("0.33333333-2.7182818i", Floor, "2.738643289#27", Less);
    test("0.33333333-2.7182818i", Ceiling, "2.738643318#27", Greater);
    test("0.33333333-2.7182818i", Down, "2.738643289#27", Less);
    test("0.33333333-2.7182818i", Up, "2.738643318#27", Greater);
    test("0.33333333-2.7182818i", Nearest, "2.738643289#27", Less);
    test("20.0+21.0i", Exact, "29.0#5", Equal);
    test("3.0+4.0i", Floor, "4.0#2", Less);
    test("1.0e100-1.0e-100i", Floor, "9.979e99#7", Less);
    test("1.0e100-1.0e-100i", Up, "1.012e100#7", Greater);
    test("Infinity+NaN*i", Up, "Infinity", Equal);
    test("NaN-Infinity*i", Up, "Infinity", Equal);
    test("-Infinity+1.0i", Up, "Infinity", Equal);
    test("-Infinity-Infinity*i", Up, "Infinity", Equal);
    test("NaN", Up, "NaN", Equal);
    test("1.0+NaN*i", Up, "NaN", Equal);
    test("NaN+NaN*i", Up, "NaN", Equal);
    test("NaN+0.0i", Up, "NaN", Equal);
    test("0.0", Up, "0.0", Equal);
    test("-0.0-0.0i", Up, "0.0", Equal);
    test("1.5-0.0i", Up, "1.5#2", Equal);
    test("-0.0-1.5i", Up, "1.5#2", Equal);
    test("-3.0", Up, "3.0#2", Equal);
    test("1.0+1.0i", Up, "2.0#1", Greater);
}

#[test]
#[should_panic]
fn abs_prec_round_fail_1() {
    let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.abs_prec_round(0, Floor);
}

#[test]
#[should_panic]
fn abs_prec_round_ref_fail_1() {
    let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.abs_prec_round_ref(0, Floor);
}

#[test]
#[should_panic]
fn abs_prec_round_fail_2() {
    let x = ComplexFloat::from_str("Infinity+NaN*i").unwrap();
    x.abs_prec_round(0, Floor);
}

#[test]
#[should_panic]
fn abs_prec_round_ref_fail_2() {
    let x = ComplexFloat::from_str("Infinity+NaN*i").unwrap();
    x.abs_prec_round_ref(0, Floor);
}

#[test]
#[should_panic]
fn abs_prec_round_fail_3() {
    let x = ComplexFloat::from_str("1.0+2.0i").unwrap();
    x.abs_prec_round(100, Exact);
}

#[test]
#[should_panic]
fn abs_prec_round_ref_fail_3() {
    let x = ComplexFloat::from_str("1.0+2.0i").unwrap();
    x.abs_prec_round_ref(100, Exact);
}

#[test]
#[should_panic]
fn abs_prec_round_fail_4() {
    let x = ComplexFloat::from_str("3.0+4.0i").unwrap();
    x.abs_prec_round(1, Exact);
}

#[test]
#[should_panic]
fn abs_prec_round_ref_fail_4() {
    let x = ComplexFloat::from_str("3.0+4.0i").unwrap();
    x.abs_prec_round_ref(1, Exact);
}

#[test]
#[should_panic]
fn abs_prec_fail_1() {
    let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.abs_prec(0);
}

#[test]
#[should_panic]
fn abs_prec_ref_fail_1() {
    let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.abs_prec_ref(0);
}

#[test]
#[should_panic]
fn abs_prec_fail_2() {
    let x = ComplexFloat::from_str("Infinity+NaN*i").unwrap();
    x.abs_prec(0);
}

#[test]
#[should_panic]
fn abs_prec_ref_fail_2() {
    let x = ComplexFloat::from_str("Infinity+NaN*i").unwrap();
    x.abs_prec_ref(0);
}

#[test]
#[should_panic]
fn abs_round_fail_1() {
    let x = ComplexFloat::from_str("1.0+2.0i").unwrap();
    x.abs_round(Exact);
}

#[test]
#[should_panic]
fn abs_round_ref_fail_1() {
    let x = ComplexFloat::from_str("1.0+2.0i").unwrap();
    x.abs_round_ref(Exact);
}

fn abs_prec_round_helper((x, prec, rm): (ComplexFloat, u64, RoundingMode)) {
    let (y, o) = x.abs_prec_round_ref(prec, rm);
    assert!(y.is_valid());
    let (z, p) = x.clone().abs_prec_round(prec, rm);
    assert!(z.is_valid());
    assert_eq!(ComparableFloatRef(&y), ComparableFloatRef(&z));
    assert_eq!(o, p);
    if rm == Nearest {
        let (z, p) = x.abs_prec_ref(prec);
        assert_eq!(ComparableFloatRef(&y), ComparableFloatRef(&z));
        assert_eq!(o, p);
    }

    // - unaffected by negation, conjugation, and multiplication by i
    for w in [-&x, (&x).conjugate(), (&x).mul_i()] {
        let (z, p) = w.abs_prec_round_ref(prec, rm);
        assert_eq!(ComparableFloatRef(&y), ComparableFloatRef(&z));
        assert_eq!(o, p);
    }
    // - never negative, not even a negative zero
    assert!(y.is_nan() || !y.is_sign_negative());
    if let Some(p) = y.get_prec() {
        assert_eq!(p, prec);
    }
    if x.real.is_infinite() || x.imaginary.is_infinite() {
        assert_eq!(y, Float::INFINITY);
        assert_eq!(o, Equal);
    } else if x.real.is_nan() || x.imaginary.is_nan() {
        assert!(y.is_nan());
        assert_eq!(o, Equal);
    }
    // - the comparison with the exact result is the same as that of the squares
    if let Ok(z) = GaussianRational::try_from(&x) {
        assert_eq!(Rational::exact_from(&y).square().cmp(&z.abs_squared()), o);
    }
}

#[test]
fn abs_prec_round_properties() {
    complex_float_unsigned_rounding_mode_triple_gen_var_1().test_properties(abs_prec_round_helper);

    // - large values
    complex_float_unsigned_rounding_mode_triple_gen_var_1()
        .test_properties_with_config(&large_config(), abs_prec_round_helper);
}

fn abs_prec_helper((x, prec): (ComplexFloat, u64)) {
    let (y, o) = x.abs_prec_ref(prec);
    assert!(y.is_valid());
    let (z, p) = x.clone().abs_prec(prec);
    assert!(z.is_valid());
    assert_eq!(ComparableFloatRef(&y), ComparableFloatRef(&z));
    assert_eq!(o, p);
    let (z, p) = x.abs_prec_round_ref(prec, Nearest);
    assert_eq!(ComparableFloatRef(&y), ComparableFloatRef(&z));
    assert_eq!(o, p);

    // - unaffected by negation, conjugation, and multiplication by i
    for w in [-&x, (&x).conjugate(), (&x).mul_i()] {
        let (z, p) = w.abs_prec_ref(prec);
        assert_eq!(ComparableFloatRef(&y), ComparableFloatRef(&z));
        assert_eq!(o, p);
    }
    // - never negative, not even a negative zero
    assert!(y.is_nan() || !y.is_sign_negative());
    if let Some(p) = y.get_prec() {
        assert_eq!(p, prec);
    }
    if x.real.is_infinite() || x.imaginary.is_infinite() {
        assert_eq!(y, Float::INFINITY);
        assert_eq!(o, Equal);
    } else if x.real.is_nan() || x.imaginary.is_nan() {
        assert!(y.is_nan());
        assert_eq!(o, Equal);
    }
    // - the comparison with the exact result is the same as that of the squares
    if let Ok(z) = GaussianRational::try_from(&x) {
        assert_eq!(Rational::exact_from(&y).square().cmp(&z.abs_squared()), o);
    }
}

#[test]
fn abs_prec_properties() {
    complex_float_unsigned_pair_gen_var_3().test_properties(abs_prec_helper);

    // - large values
    complex_float_unsigned_pair_gen_var_3()
        .test_properties_with_config(&large_config(), abs_prec_helper);
}

fn abs_round_helper((x, rm): (ComplexFloat, RoundingMode)) {
    let (y, o) = x.abs_round_ref(rm);
    assert!(y.is_valid());
    let (z, p) = x.clone().abs_round(rm);
    assert!(z.is_valid());
    assert_eq!(ComparableFloatRef(&y), ComparableFloatRef(&z));
    assert_eq!(o, p);
    let prec = max(x.real.significant_bits(), x.imaginary.significant_bits());
    let (z, p) = x.abs_prec_round_ref(prec, rm);
    assert_eq!(ComparableFloatRef(&y), ComparableFloatRef(&z));
    assert_eq!(o, p);
    if rm == Nearest {
        let (z, p) = x.abs_prec_ref(prec);
        assert_eq!(ComparableFloatRef(&y), ComparableFloatRef(&z));
        assert_eq!(o, p);
    }

    // - unaffected by negation, conjugation, and multiplication by i
    for w in [-&x, (&x).conjugate(), (&x).mul_i()] {
        let (z, p) = w.abs_round_ref(rm);
        assert_eq!(ComparableFloatRef(&y), ComparableFloatRef(&z));
        assert_eq!(o, p);
    }
    // - never negative, not even a negative zero
    assert!(y.is_nan() || !y.is_sign_negative());
    if let Some(p) = y.get_prec() {
        assert_eq!(p, prec);
    }
    if x.real.is_infinite() || x.imaginary.is_infinite() {
        assert_eq!(y, Float::INFINITY);
        assert_eq!(o, Equal);
    } else if x.real.is_nan() || x.imaginary.is_nan() {
        assert!(y.is_nan());
        assert_eq!(o, Equal);
    }
    // - the comparison with the exact result is the same as that of the squares
    if let Ok(z) = GaussianRational::try_from(&x) {
        assert_eq!(Rational::exact_from(&y).square().cmp(&z.abs_squared()), o);
    }
}

#[test]
fn abs_round_properties() {
    complex_float_rounding_mode_pair_gen_var_1().test_properties(abs_round_helper);

    // - large values
    complex_float_rounding_mode_pair_gen_var_1()
        .test_properties_with_config(&large_config(), abs_round_helper);
}

fn large_config() -> GenConfig {
    let mut config = GenConfig::new();
    config.insert("mean_precision_n", 2048);
    config.insert("mean_small_n", 1024);
    config.insert("mean_stripe_n", 256);
    config
}

#[test]
fn test_abs() {
    let test = |s, out: &str| {
        let x = ComplexFloat::from_str(s).unwrap();
        for y in [x.clone().abs(), (&x).abs()] {
            assert!(y.is_valid());
            assert_eq!(ComparableFloatRef(&y).to_string(), out);
        }
        let mut z = x;
        z.abs_assign();
        assert!(z.is_valid());
        assert_eq!(ComparableComplexFloatRef(&z).to_string(), out);
    };
    test("0.33333333-2.7182818i", "2.738643289#27");
    test("3.0+4.0i", "4.0#2");
    test("20.0-21.0i", "29.0#5");
    test("1.0e100-1.0e-100i", "9.979e99#7");
    test("Infinity+NaN*i", "Infinity");
    test("NaN-Infinity*i", "Infinity");
    test("-Infinity+1.0i", "Infinity");
    test("-Infinity-Infinity*i", "Infinity");
    test("NaN", "NaN");
    test("1.0+NaN*i", "NaN");
    test("NaN+NaN*i", "NaN");
    test("NaN+0.0i", "NaN");
    test("0.0", "0.0");
    test("-0.0-0.0i", "0.0");
    test("1.5-0.0i", "1.5#2");
    test("-0.0-1.5i", "1.5#2");
    test("-3.0", "3.0#2");
    test("1.0+1.0i", "1.0#1");
}

#[test]
fn abs_properties() {
    complex_float_gen().test_properties(|x| {
        let y = (&x).abs();
        assert!(y.is_valid());
        let z = x.clone().abs();
        assert!(z.is_valid());
        assert_eq!(ComparableFloatRef(&y), ComparableFloatRef(&z));
        let mut z = x.clone();
        z.abs_assign();
        assert!(z.is_valid());
        assert_eq!(ComparableFloatRef(&z.real), ComparableFloatRef(&y));
        assert_eq!(
            ComparableFloatRef(&z.imaginary),
            ComparableFloatRef(&Float::ZERO)
        );
        let z = x.abs_round_ref(Nearest).0;
        assert_eq!(ComparableFloatRef(&y), ComparableFloatRef(&z));
        let z = (&x.imaginary).hypot(&x.real);
        assert_eq!(ComparableFloatRef(&y), ComparableFloatRef(&z));
    });

    // - for a real value, the same as for its real part
    float_gen().test_properties(|x| {
        let y = ComplexFloat::from(&x).abs();
        let z = (&x).abs();
        assert_eq!(ComparableFloatRef(&y), ComparableFloatRef(&z));
    });
}

#[test]
fn abs_extreme() {
    let test = |s, rm, out: &str, o_out: Ordering| {
        let x = ComplexFloat::from_string_base(16, s).unwrap();
        let (y, o) = x.abs_prec_round_ref(10, rm);
        oracle_row!(
            "azurite",
            "az_complex_float",
            "({:#x}).abs_prec_round_ref(10, {rm}) = ({:#x}, {o:?})",
            ComparableComplexFloatRef(&ComplexFloat::from_string_base(16, s).unwrap()),
            ComparableFloatRef(&y)
        );
        assert!(y.is_valid());
        assert_eq!(ComparableFloatRef(&y).to_string_base(16), out);
        assert_eq!(o, o_out);
    };
    test(
        "4.0E+268435455+4.0E+268435455i",
        Floor,
        "5.a8E+268435455",
        Less,
    );
    test(
        "4.0E+268435455+4.0E+268435455i",
        Ceiling,
        "5.aaE+268435455",
        Greater,
    );
    test(
        "4.0E+268435455+4.0E+268435455i",
        Down,
        "5.a8E+268435455",
        Less,
    );
    test(
        "4.0E+268435455+4.0E+268435455i",
        Up,
        "5.aaE+268435455",
        Greater,
    );
    test(
        "4.0E+268435455+4.0E+268435455i",
        Nearest,
        "5.a8E+268435455",
        Less,
    );
    test(
        "7.0E+268435455-7.0E+268435455i",
        Floor,
        "7.feE+268435455",
        Less,
    );
    test(
        "7.0E+268435455-7.0E+268435455i",
        Ceiling,
        "Infinity",
        Greater,
    );
    test(
        "7.0E+268435455-7.0E+268435455i",
        Down,
        "7.feE+268435455",
        Less,
    );
    test("7.0E+268435455-7.0E+268435455i", Up, "Infinity", Greater);
    test(
        "7.0E+268435455-7.0E+268435455i",
        Nearest,
        "Infinity",
        Greater,
    );
    test(
        "4.0E+268435455+1.0E-268435456i",
        Floor,
        "4.00E+268435455",
        Less,
    );
    test(
        "4.0E+268435455+1.0E-268435456i",
        Ceiling,
        "4.02E+268435455",
        Greater,
    );
    test(
        "4.0E+268435455+1.0E-268435456i",
        Down,
        "4.00E+268435455",
        Less,
    );
    test(
        "4.0E+268435455+1.0E-268435456i",
        Up,
        "4.02E+268435455",
        Greater,
    );
    test(
        "4.0E+268435455+1.0E-268435456i",
        Nearest,
        "4.00E+268435455",
        Less,
    );
    test(
        "-1.0E-268435456+1.0E-268435456i",
        Floor,
        "1.6a0E-268435456",
        Less,
    );
    test(
        "-1.0E-268435456+1.0E-268435456i",
        Ceiling,
        "1.6a8E-268435456",
        Greater,
    );
    test(
        "-1.0E-268435456+1.0E-268435456i",
        Down,
        "1.6a0E-268435456",
        Less,
    );
    test(
        "-1.0E-268435456+1.0E-268435456i",
        Up,
        "1.6a8E-268435456",
        Greater,
    );
    test(
        "-1.0E-268435456+1.0E-268435456i",
        Nearest,
        "1.6a0E-268435456",
        Less,
    );
    test(
        "3.0E-268435456+4.0E-268435456i",
        Floor,
        "5.00E-268435456",
        Equal,
    );
    test(
        "3.0E-268435456+4.0E-268435456i",
        Ceiling,
        "5.00E-268435456",
        Equal,
    );
    test(
        "3.0E-268435456+4.0E-268435456i",
        Down,
        "5.00E-268435456",
        Equal,
    );
    test(
        "3.0E-268435456+4.0E-268435456i",
        Up,
        "5.00E-268435456",
        Equal,
    );
    test(
        "3.0E-268435456+4.0E-268435456i",
        Nearest,
        "5.00E-268435456",
        Equal,
    );
}
