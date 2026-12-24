// Copyright © 2026 Mikhail Hogrefe
//
// This file is part of Malachite.
//
// Malachite is free software: you can redistribute it and/or modify it under the terms of the GNU
// Lesser General Public License (LGPL) as published by the Free Software Foundation; either version
// 3 of the License, or (at your option) any later version. See <https://www.gnu.org/licenses/>.

use itertools::Itertools;
use malachite_base::strings::ToDebugString;
use malachite_float::complex_big_exponent_float::exhaustive::*;

#[test]
fn test_exhaustive_imaginary_complex_big_exponent_floats() {
    assert_eq!(
        exhaustive_imaginary_complex_big_exponent_floats()
            .take(50)
            .inspect(|z| assert!(z.is_valid()))
            .map(|z| z.to_debug_string())
            .collect_vec(),
        [
            "NaN*i",
            "Infinity*i",
            "-Infinity*i",
            "0x0.0",
            "0x1.0i",
            "-0x1.0i",
            "0x2.0i",
            "-0x2.0i",
            "0x1.8i",
            "-0x1.8i",
            "0x3.0i",
            "-0x3.0i",
            "0x0.8i",
            "-0x0.8i",
            "0x4.0i",
            "-0x4.0i",
            "0x0.ci",
            "-0x0.ci",
            "0x6.0i",
            "-0x6.0i",
            "0x1.4i",
            "-0x1.4i",
            "0x2.8i",
            "-0x2.8i",
            "0x1.ci",
            "-0x1.ci",
            "0x3.8i",
            "-0x3.8i",
            "0x0.ai",
            "-0x0.ai",
            "0x5.0i",
            "-0x5.0i",
            "0x0.ei",
            "-0x0.ei",
            "0x7.0i",
            "-0x7.0i",
            "0x0.4i",
            "-0x0.4i",
            "0x8.0i",
            "-0x8.0i",
            "0x0.6i",
            "-0x0.6i",
            "0xc.0i",
            "-0xc.0i",
            "0x0.2i",
            "-0x0.2i",
            "0x1.0E+1i",
            "-0x1.0E+1i",
            "0x0.3i",
            "-0x0.3i",
        ]
    );
    // no repetitions
    assert!(
        exhaustive_imaginary_complex_big_exponent_floats()
            .take(10000)
            .map(|z| z.to_debug_string())
            .all_unique()
    );
}
