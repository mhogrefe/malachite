// Copyright © 2026 Mikhail Hogrefe
//
// This file is part of Malachite.
//
// Malachite is free software: you can redistribute it and/or modify it under the terms of the GNU
// Lesser General Public License (LGPL) as published by the Free Software Foundation; either version
// 3 of the License, or (at your option) any later version. See <https://www.gnu.org/licenses/>.

use core::str::FromStr;
use malachite_base::num::conversion::traits::ToStringBase;
use malachite_base::strings::{
    ToBinaryString, ToDebugString, ToLowerHexString, ToOctalString, ToUpperHexString,
};
use malachite_float::big_exponent_float::ComparableBigExponentFloatRef;
use malachite_float::complex_big_exponent_float::{
    ComparableComplexBigExponentFloat, ComparableComplexBigExponentFloatRef,
};
use malachite_float::test_util::generators::big_exponent_float_pair_gen;
use malachite_float::{BigExponentFloat, ComplexBigExponentFloat};
use std::panic::catch_unwind;

#[test]
fn test_to_string() {
    let test = |s, out, out_hex, out_binary| {
        let z = ComplexBigExponentFloat::from_str(s).unwrap();
        assert_eq!(z.to_string(), out);
        assert_eq!(z.to_debug_string(), out_hex);
        assert_eq!(
            ComparableComplexBigExponentFloatRef(&z).to_debug_string(),
            out_hex
        );
        assert_eq!(format!("{z:#x}"), out_hex);
        assert_eq!(format!("{z:#b}"), out_binary);
    };
    test("0.0", "0.0", "0x0.0", "0b0.0");
    test("1.5", "1.5", "0x1.8", "0b1.1");
    test("-1.5", "-1.5", "-0x1.8", "-0b1.1");
    test("1.5i", "1.5i", "0x1.8i", "0b1.1i");
    test("-1.5i", "-1.5i", "-0x1.8i", "-0b1.1i");
    test("1.5-3.0i", "1.5-3.0i", "0x1.8-0x3.0i", "0b1.1-0b11.0i");
    test("-1.5+3.0i", "-1.5+3.0i", "-0x1.8+0x3.0i", "-0b1.1+0b11.0i");
    test("NaN", "NaN", "NaN", "NaN");
    test("NaN*i", "NaN*i", "NaN*i", "NaN*i");
    test("NaN+NaN*i", "NaN+NaN*i", "NaN+NaN*i", "NaN+NaN*i");
    test("NaN-1.5i", "NaN-1.5i", "NaN-0x1.8i", "NaN-0b1.1i");
    test(
        "1.5+Infinity*i",
        "1.5+Infinity*i",
        "0x1.8+Infinity*i",
        "0b1.1+Infinity*i",
    );
    test(
        "-Infinity-Infinity*i",
        "-Infinity-Infinity*i",
        "-Infinity-Infinity*i",
        "-Infinity-Infinity*i",
    );
}

#[test]
fn test_to_string_base() {
    let test = |s, base, out, out_upper| {
        let z = ComplexBigExponentFloat::from_str(s).unwrap();
        assert_eq!(z.to_string_base(base), out);
        assert_eq!(z.to_string_base_upper(base), out_upper);
    };
    test("1.5-10.0i", 2, "1.1-1.01E3i", "1.1-1.01E3i");
    test("1.5-10.0i", 16, "1.8-a.0i", "1.8-A.0i");
    // - `i` is a digit from base 19 up
    test("1.5-10.0i", 32, "1.g-a.0*i", "1.G-A.0*i");
    test("18.0i", 32, "i.0*i", "I.0*i");
    test("18.0", 32, "i.0", "I.0");
    test("NaN+Infinity*i", 16, "NaN+Infinity*i", "NaN+Infinity*i");
    test("NaN+Infinity*i", 36, "NaN+Infinity*i", "NaN+Infinity*i");
}

#[test]
fn to_string_base_fail() {
    let z = ComplexBigExponentFloat::from_str("1.5-10.0i").unwrap();
    assert_panic!(z.to_string_base(1));
    assert_panic!(z.to_string_base(37));
    assert_panic!(z.to_string_base_upper(1));
    assert_panic!(z.to_string_base_upper(37));
}

// Writes `z` in a base less than 19, given a function that writes its parts, deciding which parts
// to write by looking at their strings.
fn join(z: &ComplexBigExponentFloat, to_string: &dyn Fn(&BigExponentFloat) -> String) -> String {
    let positive_zero = to_string(&BigExponentFloat::from(0u8));
    let real = to_string(&z.real);
    let imaginary = to_string(&z.imaginary);
    if imaginary == positive_zero {
        return real;
    }
    let suffix = if imaginary.ends_with(['N', 'y']) {
        "*i"
    } else {
        "i"
    };
    let sign = if real == positive_zero || imaginary.starts_with('-') {
        ""
    } else {
        "+"
    };
    let real = if real == positive_zero { "" } else { &real };
    format!("{real}{sign}{imaginary}{suffix}")
}

#[test]
fn to_string_properties() {
    big_exponent_float_pair_gen().test_properties(|(real, imaginary)| {
        let z = ComplexBigExponentFloat { real, imaginary };
        assert_eq!(z.to_string(), join(&z, &ToString::to_string));
        assert_eq!(z.to_debug_string(), join(&z, &|x| x.to_debug_string()));
        assert_eq!(
            ComparableComplexBigExponentFloatRef(&z).to_debug_string(),
            join(&z, &|x| ComparableBigExponentFloatRef(x).to_debug_string())
        );
        assert_eq!(
            ComparableComplexBigExponentFloat(z.clone()).to_debug_string(),
            ComparableComplexBigExponentFloatRef(&z).to_debug_string()
        );
        assert_eq!(
            z.to_lower_hex_string(),
            join(&z, &|x| x.to_lower_hex_string())
        );
        assert_eq!(
            ComparableComplexBigExponentFloatRef(&z).to_lower_hex_string(),
            join(&z, &|x| ComparableBigExponentFloatRef(x)
                .to_lower_hex_string())
        );
        assert_eq!(
            ComparableComplexBigExponentFloat(z.clone()).to_lower_hex_string(),
            ComparableComplexBigExponentFloatRef(&z).to_lower_hex_string()
        );
        assert_eq!(format!("{z:#x}"), join(&z, &|x| format!("{x:#x}")));
        assert_eq!(
            format!("{:#x}", ComparableComplexBigExponentFloatRef(&z)),
            join(&z, &|x| format!("{:#x}", ComparableBigExponentFloatRef(x)))
        );
        assert_eq!(
            format!("{:#x}", ComparableComplexBigExponentFloat(z.clone())),
            format!("{:#x}", ComparableComplexBigExponentFloatRef(&z))
        );
        assert_eq!(
            z.to_upper_hex_string(),
            join(&z, &|x| x.to_upper_hex_string())
        );
        assert_eq!(
            ComparableComplexBigExponentFloatRef(&z).to_upper_hex_string(),
            join(&z, &|x| ComparableBigExponentFloatRef(x)
                .to_upper_hex_string())
        );
        assert_eq!(
            ComparableComplexBigExponentFloat(z.clone()).to_upper_hex_string(),
            ComparableComplexBigExponentFloatRef(&z).to_upper_hex_string()
        );
        assert_eq!(format!("{z:#X}"), join(&z, &|x| format!("{x:#X}")));
        assert_eq!(
            format!("{:#X}", ComparableComplexBigExponentFloatRef(&z)),
            join(&z, &|x| format!("{:#X}", ComparableBigExponentFloatRef(x)))
        );
        assert_eq!(
            format!("{:#X}", ComparableComplexBigExponentFloat(z.clone())),
            format!("{:#X}", ComparableComplexBigExponentFloatRef(&z))
        );
        assert_eq!(z.to_binary_string(), join(&z, &|x| x.to_binary_string()));
        assert_eq!(
            ComparableComplexBigExponentFloatRef(&z).to_binary_string(),
            join(&z, &|x| ComparableBigExponentFloatRef(x).to_binary_string())
        );
        assert_eq!(
            ComparableComplexBigExponentFloat(z.clone()).to_binary_string(),
            ComparableComplexBigExponentFloatRef(&z).to_binary_string()
        );
        assert_eq!(format!("{z:#b}"), join(&z, &|x| format!("{x:#b}")));
        assert_eq!(
            format!("{:#b}", ComparableComplexBigExponentFloatRef(&z)),
            join(&z, &|x| format!("{:#b}", ComparableBigExponentFloatRef(x)))
        );
        assert_eq!(
            format!("{:#b}", ComparableComplexBigExponentFloat(z.clone())),
            format!("{:#b}", ComparableComplexBigExponentFloatRef(&z))
        );
        assert_eq!(z.to_octal_string(), join(&z, &|x| x.to_octal_string()));
        assert_eq!(
            ComparableComplexBigExponentFloatRef(&z).to_octal_string(),
            join(&z, &|x| ComparableBigExponentFloatRef(x).to_octal_string())
        );
        assert_eq!(
            ComparableComplexBigExponentFloat(z.clone()).to_octal_string(),
            ComparableComplexBigExponentFloatRef(&z).to_octal_string()
        );
        assert_eq!(format!("{z:#o}"), join(&z, &|x| format!("{x:#o}")));
        assert_eq!(
            format!("{:#o}", ComparableComplexBigExponentFloatRef(&z)),
            join(&z, &|x| format!("{:#o}", ComparableBigExponentFloatRef(x)))
        );
        assert_eq!(
            format!("{:#o}", ComparableComplexBigExponentFloat(z.clone())),
            format!("{:#o}", ComparableComplexBigExponentFloatRef(&z))
        );
        assert_eq!(z.to_string_base(10), z.to_string());
        assert_eq!(z.to_string_base(16), z.to_lower_hex_string());
        assert_eq!(z.to_string_base_upper(16), z.to_upper_hex_string());
        assert_eq!(z.to_string_base(2), z.to_binary_string());
        assert_eq!(z.to_string_base(8), z.to_octal_string());
    });
}
