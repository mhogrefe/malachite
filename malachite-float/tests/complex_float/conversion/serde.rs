// Copyright © 2026 Mikhail Hogrefe
//
// This file is part of Malachite.
//
// Malachite is free software: you can redistribute it and/or modify it under the terms of the GNU
// Lesser General Public License (LGPL) as published by the Free Software Foundation; either version
// 3 of the License, or (at your option) any later version. See <https://www.gnu.org/licenses/>.

use core::str::FromStr;
use malachite_float::test_util::generators::float_pair_gen;
use malachite_float::{ComparableComplexFloat, ComplexFloat};

#[test]
fn test_serde() {
    let test = |s, out| {
        let z = ComplexFloat::from_str(s).unwrap();
        assert_eq!(serde_json::to_string(&z).unwrap(), out);
        let w: ComplexFloat = serde_json::from_str(out).unwrap();
        assert!(w.is_valid());
        assert_eq!(ComparableComplexFloat(w), ComparableComplexFloat(z));
    };
    test("0.0", "{\"real\":\"0x0.0\",\"imaginary\":\"0x0.0\"}");
    test(
        "-0.0-0.0i",
        "{\"real\":\"-0x0.0\",\"imaginary\":\"-0x0.0\"}",
    );
    test(
        "1.5-2.0i",
        "{\"real\":\"0x1.8#2\",\"imaginary\":\"-0x2.0#1\"}",
    );
    test(
        "NaN+Infinity*i",
        "{\"real\":\"NaN\",\"imaginary\":\"Infinity\"}",
    );
}

#[test]
fn test_deserialize_invalid() {
    for s in [r#"{"real":"xyz","imaginary":"0x0.0"}"#, r#"{"real":"0x0.0"}"#, r#""0x1.8""#] {
        assert!(serde_json::from_str::<ComplexFloat>(s).is_err());
    }
}

#[test]
fn serde_properties() {
    float_pair_gen().test_properties(|(real, imaginary)| {
        let z = ComplexFloat { real, imaginary };
        let s = serde_json::to_string(&z).unwrap();
        let w: ComplexFloat = serde_json::from_str(&s).unwrap();
        let z = ComparableComplexFloat(z);
        assert_eq!(ComparableComplexFloat(w), z);
        // - the wrapper is serialized as the value it wraps
        assert_eq!(serde_json::to_string(&z).unwrap(), s);
        assert_eq!(
            serde_json::from_str::<ComparableComplexFloat>(&s).unwrap(),
            z
        );
    });
}
