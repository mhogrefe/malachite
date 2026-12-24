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
fn test_exhaustive_finite_complex_big_exponent_floats() {
    assert_eq!(
        exhaustive_finite_complex_big_exponent_floats()
            .take(50)
            .inspect(|z| assert!(z.is_valid()))
            .map(|z| z.to_debug_string())
            .collect_vec(),
        [
            "0x0.0",
            "0x1.0",
            "0x1.0i",
            "0x1.0+0x1.0i",
            "-0x1.0",
            "0x2.0",
            "-0x1.0+0x1.0i",
            "0x2.0+0x1.0i",
            "-0x1.0i",
            "0x1.0-0x1.0i",
            "0x2.0i",
            "0x1.0+0x2.0i",
            "-0x1.0-0x1.0i",
            "0x2.0-0x1.0i",
            "-0x1.0+0x2.0i",
            "0x2.0+0x2.0i",
            "-0x2.0",
            "0x1.8",
            "-0x2.0+0x1.0i",
            "0x1.8+0x1.0i",
            "-0x1.8",
            "0x3.0",
            "-0x1.8+0x1.0i",
            "0x3.0+0x1.0i",
            "-0x2.0-0x1.0i",
            "0x1.8-0x1.0i",
            "-0x2.0+0x2.0i",
            "0x1.8+0x2.0i",
            "-0x1.8-0x1.0i",
            "0x3.0-0x1.0i",
            "-0x1.8+0x2.0i",
            "0x3.0+0x2.0i",
            "-0x2.0i",
            "0x1.0-0x2.0i",
            "0x1.8i",
            "0x1.0+0x1.8i",
            "-0x1.0-0x2.0i",
            "0x2.0-0x2.0i",
            "-0x1.0+0x1.8i",
            "0x2.0+0x1.8i",
            "-0x1.8i",
            "0x1.0-0x1.8i",
            "0x3.0i",
            "0x1.0+0x3.0i",
            "-0x1.0-0x1.8i",
            "0x2.0-0x1.8i",
            "-0x1.0+0x3.0i",
            "0x2.0+0x3.0i",
            "-0x2.0-0x2.0i",
            "0x1.8-0x2.0i",
        ]
    );
    // no repetitions
    assert!(
        exhaustive_finite_complex_big_exponent_floats()
            .take(10000)
            .map(|z| z.to_debug_string())
            .all_unique()
    );
}
