// Copyright © 2027 Mikhail Hogrefe
//
// This file is part of Malachite.
//
// Malachite is free software: you can redistribute it and/or modify it under the terms of the GNU
// Lesser General Public License (LGPL) as published by the Free Software Foundation; either version
// 3 of the License, or (at your option) any later version. See <https://www.gnu.org/licenses/>.

use core::str::FromStr;
use malachite_base::num::arithmetic::traits::{AbsSquared, AbsSquaredAssign, Conjugate, MulI};
use malachite_base::num::basic::traits::{Infinity, Zero};
use malachite_base::num::conversion::traits::{FromStringBase, ToStringBase};
use malachite_base::num::logic::traits::SignificantBits;
use malachite_base::oracle_row;
use malachite_base::rounding_modes::RoundingMode::{self, *};
use malachite_base::test_util::generators::common::GenConfig;
use malachite_float::test_util::generators::{
    complex_float_gen, complex_float_rounding_mode_pair_gen_var_2,
    complex_float_unsigned_pair_gen_var_3, complex_float_unsigned_rounding_mode_triple_gen_var_2,
    float_gen,
};
use malachite_float::{ComparableComplexFloatRef, ComparableFloatRef, ComplexFloat, Float};
use malachite_q::gaussian_rational::GaussianRational;
use std::cmp::Ordering::{self, *};
use std::cmp::max;

#[test]
fn test_abs_squared_prec_round() {
    let test = |s, prec: u64, rm, out: &str, o_out: Ordering| {
        let x = ComplexFloat::from_str(s).unwrap();
        for (y, o) in
            [x.clone().abs_squared_prec_round(prec, rm), x.abs_squared_prec_round_ref(prec, rm)]
        {
            assert!(y.is_valid());
            assert_eq!(ComparableFloatRef(&y).to_string(), out);
            assert_eq!(o, o_out);
        }
    };
    test("0.33333333-2.7182818i", 1, Floor, "4.0#1", Less);
    test("0.33333333-2.7182818i", 1, Ceiling, "8.0#1", Greater);
    test("0.33333333-2.7182818i", 1, Down, "4.0#1", Less);
    test("0.33333333-2.7182818i", 1, Up, "8.0#1", Greater);
    test("0.33333333-2.7182818i", 1, Nearest, "8.0#1", Greater);
    test("0.33333333-2.7182818i", 20, Floor, "7.5001602#20", Less);
    test(
        "0.33333333-2.7182818i",
        20,
        Ceiling,
        "7.5001678#20",
        Greater,
    );
    test("0.33333333-2.7182818i", 20, Down, "7.5001602#20", Less);
    test("0.33333333-2.7182818i", 20, Up, "7.5001678#20", Greater);
    test(
        "0.33333333-2.7182818i",
        20,
        Nearest,
        "7.5001678#20",
        Greater,
    );
    test(
        "0.33333333-2.7182818i",
        100,
        Floor,
        "7.5001670819952030999644421171979#100",
        Equal,
    );
    test(
        "0.33333333-2.7182818i",
        100,
        Ceiling,
        "7.5001670819952030999644421171979#100",
        Equal,
    );
    test(
        "0.33333333-2.7182818i",
        100,
        Down,
        "7.5001670819952030999644421171979#100",
        Equal,
    );
    test(
        "0.33333333-2.7182818i",
        100,
        Up,
        "7.5001670819952030999644421171979#100",
        Equal,
    );
    test(
        "0.33333333-2.7182818i",
        100,
        Nearest,
        "7.5001670819952030999644421171979#100",
        Equal,
    );
    test("3.0+4.0i", 5, Exact, "25.0#5", Equal);
    test("3.0-4.0i", 1, Floor, "16.0#1", Less);
    test("-3.0+4.0i", 1, Ceiling, "32.0#1", Greater);
    test("1.0e100-1.0e-100i", 10, Floor, "9.9568e199#10", Less);
    test("1.0e100-1.0e-100i", 10, Ceiling, "9.9718e199#10", Greater);
    test("1.0e100-1.0e-100i", 10, Nearest, "9.9568e199#10", Less);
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
    test("1.5-0.0i", 1, Floor, "2.0#1", Less);
    test("-0.0-1.5i", 1, Floor, "2.0#1", Less);
    test("-3.0", 1, Floor, "8.0#1", Less);
    test("1.0+1.0i", 1, Floor, "2.0#1", Equal);
    test("Infinity+NaN*i", 1, Exact, "Infinity", Equal);
    test("NaN", 1, Exact, "NaN", Equal);
    test("0.0", 1, Exact, "0.0", Equal);
}

#[test]
fn test_abs_squared_prec() {
    let test = |s, prec: u64, out: &str, o_out: Ordering| {
        let x = ComplexFloat::from_str(s).unwrap();
        for (y, o) in [x.clone().abs_squared_prec(prec), x.abs_squared_prec_ref(prec)] {
            assert!(y.is_valid());
            assert_eq!(ComparableFloatRef(&y).to_string(), out);
            assert_eq!(o, o_out);
        }
    };
    test("0.33333333-2.7182818i", 1, "8.0#1", Greater);
    test("0.33333333-2.7182818i", 5, "7.50#5", Less);
    test("0.33333333-2.7182818i", 20, "7.5001678#20", Greater);
    test(
        "0.33333333-2.7182818i",
        100,
        "7.5001670819952030999644421171979#100",
        Equal,
    );
    test("3.0+4.0i", 1, "32.0#1", Greater);
    test("3.0+4.0i", 2, "24.0#2", Less);
    test("3.0+4.0i", 3, "24.0#3", Less);
    test("1.0e100-1.0e-100i", 10, "9.9568e199#10", Less);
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
    test("1.5-0.0i", 1, "2.0#1", Less);
    test("-0.0-1.5i", 1, "2.0#1", Less);
    test("-3.0", 1, "8.0#1", Less);
    test("1.0+1.0i", 1, "2.0#1", Equal);
}

#[test]
fn test_abs_squared_round() {
    let test = |s, rm, out: &str, o_out: Ordering| {
        let x = ComplexFloat::from_str(s).unwrap();
        for (y, o) in [x.clone().abs_squared_round(rm), x.abs_squared_round_ref(rm)] {
            assert!(y.is_valid());
            assert_eq!(ComparableFloatRef(&y).to_string(), out);
            assert_eq!(o, o_out);
        }
    };
    test("0.33333333-2.7182818i", Floor, "7.500167072#27", Less);
    test("0.33333333-2.7182818i", Ceiling, "7.500167131#27", Greater);
    test("0.33333333-2.7182818i", Down, "7.500167072#27", Less);
    test("0.33333333-2.7182818i", Up, "7.500167131#27", Greater);
    test("0.33333333-2.7182818i", Nearest, "7.500167072#27", Less);
    test("1.0+1.0i", Exact, "2.0#1", Equal);
    test("3.0+4.0i", Floor, "24.0#2", Less);
    test("1.0e100-1.0e-100i", Floor, "9.927e199#7", Less);
    test("1.0e100-1.0e-100i", Up, "1.005e200#7", Greater);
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
    test("1.5-0.0i", Up, "3.0#2", Greater);
    test("-0.0-1.5i", Up, "3.0#2", Greater);
    test("-3.0", Up, "12.0#2", Greater);
    test("1.0+1.0i", Up, "2.0#1", Equal);
}

#[test]
#[should_panic]
fn abs_squared_prec_round_fail_1() {
    let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.abs_squared_prec_round(0, Floor);
}

#[test]
#[should_panic]
fn abs_squared_prec_round_ref_fail_1() {
    let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.abs_squared_prec_round_ref(0, Floor);
}

#[test]
#[should_panic]
fn abs_squared_prec_round_fail_2() {
    let x = ComplexFloat::from_str("Infinity+NaN*i").unwrap();
    x.abs_squared_prec_round(0, Floor);
}

#[test]
#[should_panic]
fn abs_squared_prec_round_ref_fail_2() {
    let x = ComplexFloat::from_str("Infinity+NaN*i").unwrap();
    x.abs_squared_prec_round_ref(0, Floor);
}

#[test]
#[should_panic]
fn abs_squared_prec_round_fail_3() {
    let x = ComplexFloat::from_str("3.0+4.0i").unwrap();
    x.abs_squared_prec_round(1, Exact);
}

#[test]
#[should_panic]
fn abs_squared_prec_round_ref_fail_3() {
    let x = ComplexFloat::from_str("3.0+4.0i").unwrap();
    x.abs_squared_prec_round_ref(1, Exact);
}

#[test]
#[should_panic]
fn abs_squared_prec_fail_1() {
    let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.abs_squared_prec(0);
}

#[test]
#[should_panic]
fn abs_squared_prec_ref_fail_1() {
    let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.abs_squared_prec_ref(0);
}

#[test]
#[should_panic]
fn abs_squared_prec_fail_2() {
    let x = ComplexFloat::from_str("Infinity+NaN*i").unwrap();
    x.abs_squared_prec(0);
}

#[test]
#[should_panic]
fn abs_squared_prec_ref_fail_2() {
    let x = ComplexFloat::from_str("Infinity+NaN*i").unwrap();
    x.abs_squared_prec_ref(0);
}

#[test]
#[should_panic]
fn abs_squared_round_fail_1() {
    let x = ComplexFloat::from_str("1.0+2.0i").unwrap();
    x.abs_squared_round(Exact);
}

#[test]
#[should_panic]
fn abs_squared_round_ref_fail_1() {
    let x = ComplexFloat::from_str("1.0+2.0i").unwrap();
    x.abs_squared_round_ref(Exact);
}

fn abs_squared_prec_round_helper((x, prec, rm): (ComplexFloat, u64, RoundingMode)) {
    let (y, o) = x.abs_squared_prec_round_ref(prec, rm);
    assert!(y.is_valid());
    let (z, p) = x.clone().abs_squared_prec_round(prec, rm);
    assert!(z.is_valid());
    assert_eq!(ComparableFloatRef(&y), ComparableFloatRef(&z));
    assert_eq!(o, p);
    if rm == Nearest {
        let (z, p) = x.abs_squared_prec_ref(prec);
        assert_eq!(ComparableFloatRef(&y), ComparableFloatRef(&z));
        assert_eq!(o, p);
    }

    // - unaffected by negation, conjugation, and multiplication by i
    for w in [-&x, (&x).conjugate(), (&x).mul_i()] {
        let (z, p) = w.abs_squared_prec_round_ref(prec, rm);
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
    // - the squared absolute value of finite values, computed exactly and then rounded
    if let Ok(z) = GaussianRational::try_from(&x) {
        let (z, p) = Float::from_rational_prec_round(z.abs_squared(), prec, rm);
        assert_eq!(ComparableFloatRef(&y), ComparableFloatRef(&z));
        assert_eq!(o, p);
    }
}

#[test]
fn abs_squared_prec_round_properties() {
    complex_float_unsigned_rounding_mode_triple_gen_var_2()
        .test_properties(abs_squared_prec_round_helper);

    // - large values
    complex_float_unsigned_rounding_mode_triple_gen_var_2()
        .test_properties_with_config(&large_config(), abs_squared_prec_round_helper);
}

fn abs_squared_prec_helper((x, prec): (ComplexFloat, u64)) {
    let (y, o) = x.abs_squared_prec_ref(prec);
    assert!(y.is_valid());
    let (z, p) = x.clone().abs_squared_prec(prec);
    assert!(z.is_valid());
    assert_eq!(ComparableFloatRef(&y), ComparableFloatRef(&z));
    assert_eq!(o, p);
    let (z, p) = x.abs_squared_prec_round_ref(prec, Nearest);
    assert_eq!(ComparableFloatRef(&y), ComparableFloatRef(&z));
    assert_eq!(o, p);

    // - unaffected by negation, conjugation, and multiplication by i
    for w in [-&x, (&x).conjugate(), (&x).mul_i()] {
        let (z, p) = w.abs_squared_prec_ref(prec);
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
    // - the squared absolute value of finite values, computed exactly and then rounded
    if let Ok(z) = GaussianRational::try_from(&x) {
        let (z, p) = Float::from_rational_prec_round(z.abs_squared(), prec, Nearest);
        assert_eq!(ComparableFloatRef(&y), ComparableFloatRef(&z));
        assert_eq!(o, p);
    }
}

#[test]
fn abs_squared_prec_properties() {
    complex_float_unsigned_pair_gen_var_3().test_properties(abs_squared_prec_helper);

    // - large values
    complex_float_unsigned_pair_gen_var_3()
        .test_properties_with_config(&large_config(), abs_squared_prec_helper);
}

fn abs_squared_round_helper((x, rm): (ComplexFloat, RoundingMode)) {
    let (y, o) = x.abs_squared_round_ref(rm);
    assert!(y.is_valid());
    let (z, p) = x.clone().abs_squared_round(rm);
    assert!(z.is_valid());
    assert_eq!(ComparableFloatRef(&y), ComparableFloatRef(&z));
    assert_eq!(o, p);
    let prec = max(x.real.significant_bits(), x.imaginary.significant_bits());
    let (z, p) = x.abs_squared_prec_round_ref(prec, rm);
    assert_eq!(ComparableFloatRef(&y), ComparableFloatRef(&z));
    assert_eq!(o, p);
    if rm == Nearest {
        let (z, p) = x.abs_squared_prec_ref(prec);
        assert_eq!(ComparableFloatRef(&y), ComparableFloatRef(&z));
        assert_eq!(o, p);
    }

    // - unaffected by negation, conjugation, and multiplication by i
    for w in [-&x, (&x).conjugate(), (&x).mul_i()] {
        let (z, p) = w.abs_squared_round_ref(rm);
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
    // - the squared absolute value of finite values, computed exactly and then rounded
    if let Ok(z) = GaussianRational::try_from(&x) {
        let (z, p) = Float::from_rational_prec_round(z.abs_squared(), prec, rm);
        assert_eq!(ComparableFloatRef(&y), ComparableFloatRef(&z));
        assert_eq!(o, p);
    }
}

#[test]
fn abs_squared_round_properties() {
    complex_float_rounding_mode_pair_gen_var_2().test_properties(abs_squared_round_helper);

    // - large values
    complex_float_rounding_mode_pair_gen_var_2()
        .test_properties_with_config(&large_config(), abs_squared_round_helper);
}

fn large_config() -> GenConfig {
    let mut config = GenConfig::new();
    config.insert("mean_precision_n", 2048);
    config.insert("mean_small_n", 1024);
    config.insert("mean_stripe_n", 256);
    config
}

#[test]
fn test_abs_squared() {
    let test = |s, out: &str| {
        let x = ComplexFloat::from_str(s).unwrap();
        for y in [x.clone().abs_squared(), (&x).abs_squared()] {
            assert!(y.is_valid());
            assert_eq!(ComparableFloatRef(&y).to_string(), out);
        }
        let mut z = x;
        z.abs_squared_assign();
        assert!(z.is_valid());
        assert_eq!(ComparableComplexFloatRef(&z).to_string(), out);
    };
    test("0.33333333-2.7182818i", "7.500167072#27");
    test("3.0+4.0i", "24.0#2");
    test("20.0-21.0i", "832.0#5");
    test("1.0e100-1.0e-100i", "9.927e199#7");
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
    test("1.5-0.0i", "2.0#2");
    test("-0.0-1.5i", "2.0#2");
    test("-3.0", "8.0#2");
    test("1.0+1.0i", "2.0#1");
}

#[test]
fn abs_squared_properties() {
    complex_float_gen().test_properties(|x| {
        let y = (&x).abs_squared();
        assert!(y.is_valid());
        let z = x.clone().abs_squared();
        assert!(z.is_valid());
        assert_eq!(ComparableFloatRef(&y), ComparableFloatRef(&z));
        let mut z = x.clone();
        z.abs_squared_assign();
        assert!(z.is_valid());
        assert_eq!(ComparableFloatRef(&z.real), ComparableFloatRef(&y));
        assert_eq!(
            ComparableFloatRef(&z.imaginary),
            ComparableFloatRef(&Float::ZERO)
        );
        let z = x.abs_squared_round_ref(Nearest).0;
        assert_eq!(ComparableFloatRef(&y), ComparableFloatRef(&z));
        // - the product of x and its conjugate
        if x.real.is_finite() && x.imaginary.is_finite() {
            let z = &x * (&x).conjugate();
            assert_eq!(z.real, y);
            assert_eq!(z.imaginary, 0u32);
        }
    });

    // - for a real value, the same as for its real part
    float_gen().test_properties(|x| {
        let y = ComplexFloat::from(&x).abs_squared();
        let z = (&x).abs_squared();
        assert_eq!(ComparableFloatRef(&y), ComparableFloatRef(&z));
    });
}

#[test]
fn abs_squared_extreme() {
    let test = |s, rm, out: &str, o_out: Ordering| {
        let x = ComplexFloat::from_string_base(16, s).unwrap();
        let (y, o) = x.abs_squared_prec_round_ref(10, rm);
        oracle_row!(
            "azurite",
            "az_complex_float",
            "({:#x}).abs_squared_prec_round_ref(10, {rm}) = ({:#x}, {o:?})",
            ComparableComplexFloatRef(&ComplexFloat::from_string_base(16, s).unwrap()),
            ComparableFloatRef(&y)
        );
        assert!(y.is_valid());
        assert_eq!(ComparableFloatRef(&y).to_string_base(16), out);
        assert_eq!(o, o_out);
    };
    test("1.0E+200000000+1.0i", Floor, "7.feE+268435455", Less);
    test("1.0E+200000000+1.0i", Ceiling, "Infinity", Greater);
    test("1.0E+200000000+1.0i", Down, "7.feE+268435455", Less);
    test("1.0E+200000000+1.0i", Up, "Infinity", Greater);
    test("1.0E+200000000+1.0i", Nearest, "Infinity", Greater);
    test(
        "2.0E+134217727+2.0E+134217727i",
        Floor,
        "8.00E+268435454",
        Equal,
    );
    test(
        "2.0E+134217727+2.0E+134217727i",
        Ceiling,
        "8.00E+268435454",
        Equal,
    );
    test(
        "2.0E+134217727+2.0E+134217727i",
        Down,
        "8.00E+268435454",
        Equal,
    );
    test(
        "2.0E+134217727+2.0E+134217727i",
        Up,
        "8.00E+268435454",
        Equal,
    );
    test(
        "2.0E+134217727+2.0E+134217727i",
        Nearest,
        "8.00E+268435454",
        Equal,
    );
    test(
        "1.0E+100000000+1.0E-200000000i",
        Floor,
        "1.000E+200000000",
        Less,
    );
    test(
        "1.0E+100000000+1.0E-200000000i",
        Ceiling,
        "1.008E+200000000",
        Greater,
    );
    test(
        "1.0E+100000000+1.0E-200000000i",
        Down,
        "1.000E+200000000",
        Less,
    );
    test(
        "1.0E+100000000+1.0E-200000000i",
        Up,
        "1.008E+200000000",
        Greater,
    );
    test(
        "1.0E+100000000+1.0E-200000000i",
        Nearest,
        "1.000E+200000000",
        Less,
    );
    test("3.0E-200000000+1.0i", Floor, "1.000", Less);
    test("3.0E-200000000+1.0i", Ceiling, "1.008", Greater);
    test("3.0E-200000000+1.0i", Down, "1.000", Less);
    test("3.0E-200000000+1.0i", Up, "1.008", Greater);
    test("3.0E-200000000+1.0i", Nearest, "1.000", Less);
    test("1.0E-200000000+3.0E-200000000i", Floor, "0.0", Less);
    test(
        "1.0E-200000000+3.0E-200000000i",
        Ceiling,
        "1.000E-268435456",
        Greater,
    );
    test("1.0E-200000000+3.0E-200000000i", Down, "0.0", Less);
    test(
        "1.0E-200000000+3.0E-200000000i",
        Up,
        "1.000E-268435456",
        Greater,
    );
    test("1.0E-200000000+3.0E-200000000i", Nearest, "0.0", Less);
    test("0.8E-134217728+0.8E-134217728i", Floor, "0.0", Less);
    test(
        "0.8E-134217728+0.8E-134217728i",
        Ceiling,
        "1.000E-268435456",
        Greater,
    );
    test("0.8E-134217728+0.8E-134217728i", Down, "0.0", Less);
    test(
        "0.8E-134217728+0.8E-134217728i",
        Up,
        "1.000E-268435456",
        Greater,
    );
    test("0.8E-134217728+0.8E-134217728i", Nearest, "0.0", Less);
    test("0.8E-134217728+0.9E-134217728i", Floor, "0.0", Less);
    test(
        "0.8E-134217728+0.9E-134217728i",
        Ceiling,
        "1.000E-268435456",
        Greater,
    );
    test("0.8E-134217728+0.9E-134217728i", Down, "0.0", Less);
    test(
        "0.8E-134217728+0.9E-134217728i",
        Up,
        "1.000E-268435456",
        Greater,
    );
    test(
        "0.8E-134217728+0.9E-134217728i",
        Nearest,
        "1.000E-268435456",
        Greater,
    );
    test(
        "3.0E-100000000+1.0E-200000000i",
        Floor,
        "9.00E-200000000",
        Less,
    );
    test(
        "3.0E-100000000+1.0E-200000000i",
        Ceiling,
        "9.04E-200000000",
        Greater,
    );
    test(
        "3.0E-100000000+1.0E-200000000i",
        Down,
        "9.00E-200000000",
        Less,
    );
    test(
        "3.0E-100000000+1.0E-200000000i",
        Up,
        "9.04E-200000000",
        Greater,
    );
    test(
        "3.0E-100000000+1.0E-200000000i",
        Nearest,
        "9.00E-200000000",
        Less,
    );
    test(
        "3.0E-134217728+1.0E-134217729i",
        Floor,
        "9.00E-268435456",
        Less,
    );
    test(
        "3.0E-134217728+1.0E-134217729i",
        Ceiling,
        "9.04E-268435456",
        Greater,
    );
    test(
        "3.0E-134217728+1.0E-134217729i",
        Down,
        "9.00E-268435456",
        Less,
    );
    test(
        "3.0E-134217728+1.0E-134217729i",
        Up,
        "9.04E-268435456",
        Greater,
    );
    test(
        "3.0E-134217728+1.0E-134217729i",
        Nearest,
        "9.00E-268435456",
        Less,
    );
}
