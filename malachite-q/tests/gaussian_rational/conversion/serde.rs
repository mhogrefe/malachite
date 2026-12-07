// Copyright © 2026 Mikhail Hogrefe
//
// This file is part of Malachite.
//
// Malachite is free software: you can redistribute it and/or modify it under the terms of the GNU
// Lesser General Public License (LGPL) as published by the Free Software Foundation; either version
// 3 of the License, or (at your option) any later version. See <https://www.gnu.org/licenses/>.

use malachite_base::test_util::generators::string_gen;
use malachite_q::gaussian_rational::GaussianRational;
use malachite_q::test_util::generators::gaussian_rational_gen;
use std::str::FromStr;

#[test]
fn test_serde() {
    let test = |s, out| {
        let g = GaussianRational::from_str(s).unwrap();
        assert_eq!(serde_json::to_string(&g).unwrap(), out);
        assert_eq!(serde_json::from_str::<GaussianRational>(out).unwrap(), g);
    };
    test(
        "0",
        "{\"numerator\":{\"real\":\"0x0\",\"imaginary\":\"0x0\"},\"denominator\":\"0x1\"}",
    );
    test(
        "-i",
        "{\"numerator\":{\"real\":\"0x0\",\"imaginary\":\"-0x1\"},\"denominator\":\"0x1\"}",
    );
    // 2/3-5i/6 is (4-5i)/6.
    test(
        "2/3-5i/6",
        "{\"numerator\":{\"real\":\"0x4\",\"imaginary\":\"-0x5\"},\"denominator\":\"0x6\"}",
    );
}

#[test]
fn test_serde_invalid() {
    // Deserializing goes through a validating conversion, so an encoding that no `GaussianRational`
    // could have produced is rejected rather than yielding one that violates `is_valid`.
    let test = |s: &str, message| {
        assert_eq!(
            serde_json::from_str::<GaussianRational>(s)
                .unwrap_err()
                .to_string(),
            message
        );
    };
    test(
        "{\"numerator\":{\"real\":\"0x1\",\"imaginary\":\"0x0\"},\"denominator\":\"0x0\"}",
        "Denominator is zero",
    );
    test(
        "{\"numerator\":{\"real\":\"0x0\",\"imaginary\":\"0x0\"},\"denominator\":\"0x2\"}",
        "Zero's denominator is not 1",
    );
    // Each part shares a factor with the denominator, and the factor is common to all three.
    test(
        "{\"numerator\":{\"real\":\"0x2\",\"imaginary\":\"0x4\"},\"denominator\":\"0x6\"}",
        "Numerator and denominator are not relatively prime",
    );
    test(
        "{\"numerator\":{\"real\":\"0x6\",\"imaginary\":\"-0x3\"},\"denominator\":\"0x9\"}",
        "Numerator and denominator are not relatively prime",
    );
    // Each part shares a factor with the denominator, but no factor is common to all three, so this
    // is (2+3i)/6 = 1/3+i/2, which is valid.
    assert_eq!(
        serde_json::from_str::<GaussianRational>(
            "{\"numerator\":{\"real\":\"0x2\",\"imaginary\":\"0x3\"},\"denominator\":\"0x6\"}"
        )
        .unwrap(),
        GaussianRational::from_str("1/3+i/2").unwrap()
    );
}

#[test]
fn serde_properties() {
    gaussian_rational_gen().test_properties(|x| {
        let s = serde_json::to_string(&x).unwrap();
        let y = serde_json::from_str::<GaussianRational>(&s).unwrap();
        assert!(y.is_valid());
        assert_eq!(y, x);
    });

    string_gen().test_properties(|s| {
        // Whatever an arbitrary string deserializes to, if anything, is a valid `GaussianRational`.
        if let Ok(x) = serde_json::from_str::<GaussianRational>(&s) {
            assert!(x.is_valid());
        }
    });
}
