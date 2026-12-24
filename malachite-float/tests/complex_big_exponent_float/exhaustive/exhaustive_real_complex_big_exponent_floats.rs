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
fn test_exhaustive_real_complex_big_exponent_floats() {
    assert_eq!(
        exhaustive_real_complex_big_exponent_floats()
            .take(50)
            .inspect(|z| assert!(z.is_valid()))
            .map(|z| z.to_debug_string())
            .collect_vec(),
        [
            "NaN",
            "Infinity",
            "-Infinity",
            "0x0.0",
            "0x1.0",
            "-0x1.0",
            "0x2.0",
            "-0x2.0",
            "0x1.8",
            "-0x1.8",
            "0x3.0",
            "-0x3.0",
            "0x0.8",
            "-0x0.8",
            "0x4.0",
            "-0x4.0",
            "0x0.c",
            "-0x0.c",
            "0x6.0",
            "-0x6.0",
            "0x1.4",
            "-0x1.4",
            "0x2.8",
            "-0x2.8",
            "0x1.c",
            "-0x1.c",
            "0x3.8",
            "-0x3.8",
            "0x0.a",
            "-0x0.a",
            "0x5.0",
            "-0x5.0",
            "0x0.e",
            "-0x0.e",
            "0x7.0",
            "-0x7.0",
            "0x0.4",
            "-0x0.4",
            "0x8.0",
            "-0x8.0",
            "0x0.6",
            "-0x0.6",
            "0xc.0",
            "-0xc.0",
            "0x0.2",
            "-0x0.2",
            "0x1.0E+1",
            "-0x1.0E+1",
            "0x0.3",
            "-0x0.3",
        ]
    );
    // no repetitions
    assert!(
        exhaustive_real_complex_big_exponent_floats()
            .take(10000)
            .map(|z| z.to_debug_string())
            .all_unique()
    );
}
