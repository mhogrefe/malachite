// Copyright © 2026 Mikhail Hogrefe
//
// This file is part of Malachite.
//
// Malachite is free software: you can redistribute it and/or modify it under the terms of the GNU
// Lesser General Public License (LGPL) as published by the Free Software Foundation; either version
// 3 of the License, or (at your option) any later version. See <https://www.gnu.org/licenses/>.

use core::str::FromStr;
use malachite_base::num::conversion::traits::{FromStringBase, ToStringBase};
use malachite_base::strings::{
    ToBinaryString, ToDebugString, ToLowerHexString, ToOctalString, ToUpperHexString,
};
use malachite_float::big_exponent_float::ComparableBigExponentFloatRef;
use malachite_float::complex_big_exponent_float::ComparableComplexBigExponentFloatRef;
use malachite_float::test_util::generators::big_exponent_float_pair_gen;
use malachite_float::{BigExponentFloat, ComplexBigExponentFloat};
use std::panic::catch_unwind;

#[test]
fn test_from_str() {
    let test = |s, out: Option<&str>| {
        let z = ComplexBigExponentFloat::from_str(s).ok();
        assert!(z.as_ref().is_none_or(ComplexBigExponentFloat::is_valid));
        assert_eq!(z.map(|z| z.to_string()).as_deref(), out);
    };
    test("0", Some("0.0"));
    test("1", Some("1.0"));
    test("1.5", Some("1.5"));
    test("i", Some("1.0i"));
    test("-i", Some("-1.0i"));
    test("1.5+i", Some("1.5+1.0i"));
    test("1.5-i", Some("1.5-1.0i"));
    test("2-3i", Some("2.0-3.0i"));
    test("0+0i", Some("0.0"));
    test("0i", Some("0.0"));
    test("1.5-2.0*i", Some("1.5-2.0i"));
    test("1.5+NaNi", Some("1.5+NaN*i"));
    test("1.5+NaN*i", Some("1.5+NaN*i"));
    test("-Infinity*i", Some("-Infinity*i"));
    test("NaN-Infinity*i", Some("NaN-Infinity*i"));
    test("1.3e30", Some("1.31e30"));
    test("1.3e30i", Some("1.31e30i"));
    test("7.9e-31i", Some("7.9e-31i"));
    test("1.3e30-7.9e-31i", Some("1.31e30-7.9e-31i"));
    test("7.9e-31+1.3e30i", Some("7.9e-31+1.31e30i"));
    test("7.9e-31-i", Some("7.9e-31-1.0i"));

    // - invalid strings
    test("", None);
    test(" ", None);
    test("+", None);
    test("-", None);
    test("*i", None);
    test("1.5+*i", None);
    test("1.5-*i", None);
    test("ii", None);
    test("2ii", None);
    test("i+1", None);
    test("2.0i+1.5", None);
    test("1.5 + 2.0i", None);
    test("1.5+-2.0i", None);
    test("1.5--2.0i", None);
    test("1.5++2.0i", None);
    test("1.5i2", None);
    test("1.5*2i", None);
    test("1.5+2.0", None);
    test("1.5+2.0j", None);
    test("(1.5 2.0)", None);
    test("1.5+2.0I", None);
    test("abc", None);
    test("1.5+abci", None);
    test("abc+1.5i", None);
    test("1.5+2.0+3.0i", None);
}

#[test]
fn test_from_string_base() {
    let test = |base, s, out: Option<&str>| {
        let z = ComplexBigExponentFloat::from_string_base(base, s);
        assert!(z.as_ref().is_none_or(ComplexBigExponentFloat::is_valid));
        assert_eq!(z.map(|z| z.to_string()).as_deref(), out);
    };
    test(16, "1.8-a.0i", Some("1.5-10.0i"));
    test(16, "0x1.8-0xa.0i", Some("1.5-10.0i"));
    test(16, "1.8-A.0i", Some("1.5-10.0i"));
    test(16, "1.e+2.0i", Some("1.88+2.0i"));
    test(16, "1.E-0x2.0i", Some("1.88-2.0i"));
    test(16, "0x1.E+NaN*i", Some("1.88+NaN*i"));
    test(16, "1.0E+1i", Some("16.0i"));
    test(16, "1.0E+1+1.0E-1i", Some("16.0+0.062i"));
    test(16, "1.e+2i", Some("2.6e2i"));
    test(16, "1.EE+1-1.EE-1i", Some("30.0-0.117i"));
    test(32, "i.0*i", Some("18.0i"));
    test(32, "i.0", Some("18.0"));
    test(32, "i.0+i.0*i", Some("18.0+18.0i"));
    test(32, "i", Some("18.0"));
    test(36, "NaN+Infinity*i", Some("NaN+Infinity*i"));
    test(2, "1.1-1010.0i", Some("1.5-10.0i"));
    test(18, "1.9-1.0i", Some("1.5-1.0i"));

    // - without a `*`, `i` is a digit from base 19 up
    test(20, "1.0+i", None);
    test(16, "1.0+g.0i", None);
}

#[test]
fn from_string_base_fail() {
    assert_panic!(ComplexBigExponentFloat::from_string_base(1, "1.0"));
    assert_panic!(ComplexBigExponentFloat::from_string_base(37, "1.0"));
    assert_panic!(ComplexBigExponentFloat::from_string_base(1, "1.0+1.0i"));
    assert_panic!(ComplexBigExponentFloat::from_string_base(37, "1.0+1.0*i"));
}

#[test]
fn from_string_properties() {
    let mut i = 0;
    big_exponent_float_pair_gen().test_properties(|(real, imaginary)| {
        let z = ComplexBigExponentFloat { real, imaginary };
        // - the forms in power-of-2 bases round-trip exactly
        for (base, s) in [
            (2, z.to_binary_string()),
            (2, format!("{z:#b}")),
            (4, z.to_string_base(4)),
            (8, z.to_octal_string()),
            (8, format!("{z:#o}")),
            (16, z.to_lower_hex_string()),
            (16, format!("{z:#x}")),
            (16, z.to_upper_hex_string()),
            (16, format!("{z:#X}")),
            (16, z.to_debug_string()),
            (32, z.to_string_base(32)),
            (32, z.to_string_base_upper(32)),
        ] {
            let w = ComplexBigExponentFloat::from_string_base(base, &s).unwrap();
            assert!(w.is_valid());
            assert_eq!(
                ComparableComplexBigExponentFloatRef(&w),
                ComparableComplexBigExponentFloatRef(&z)
            );
        }

        // - in every base, the parts of a string that was written are read separately
        let base = 2 + u8::try_from(i % 35).unwrap();
        i += 1;
        let part = |x: &BigExponentFloat| {
            BigExponentFloat::from_string_base(base, &x.to_string_base(base)).unwrap()
        };
        let real = part(&z.real);
        let imaginary = part(&z.imaginary);
        for s in [z.to_string_base(base), z.to_string_base_upper(base)] {
            let w = ComplexBigExponentFloat::from_string_base(base, &s).unwrap();
            assert_eq!(
                ComparableBigExponentFloatRef(&w.real),
                ComparableBigExponentFloatRef(&real)
            );
            assert_eq!(
                ComparableBigExponentFloatRef(&w.imaginary),
                ComparableBigExponentFloatRef(&imaginary)
            );
        }
    });
}
