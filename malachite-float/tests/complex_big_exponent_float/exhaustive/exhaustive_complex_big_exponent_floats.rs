// Copyright © 2026 Mikhail Hogrefe
//
// This file is part of Malachite.
//
// Malachite is free software: you can redistribute it and/or modify it under the terms of the GNU
// Lesser General Public License (LGPL) as published by the Free Software Foundation; either version
// 3 of the License, or (at your option) any later version. See <https://www.gnu.org/licenses/>.

use itertools::Itertools;
use malachite_base::strings::ToDebugString;
use malachite_float::complex_big_exponent_float::exhaustive::exhaustive_complex_big_exponent_floats;

#[test]
fn test_exhaustive_complex_big_exponent_floats() {
    assert_eq!(
        exhaustive_complex_big_exponent_floats()
            .take(50)
            .inspect(|z| assert!(z.is_valid()))
            .map(|z| z.to_debug_string())
            .collect_vec(),
        [
            "NaN+NaN*i",
            "Infinity+NaN*i",
            "NaN+Infinity*i",
            "Infinity+Infinity*i",
            "-Infinity+NaN*i",
            "NaN*i",
            "-Infinity+Infinity*i",
            "Infinity*i",
            "NaN-Infinity*i",
            "Infinity-Infinity*i",
            "NaN",
            "Infinity",
            "-Infinity-Infinity*i",
            "-Infinity*i",
            "-Infinity",
            "0x0.0",
            "0x1.0+NaN*i",
            "-0x1.0+NaN*i",
            "0x1.0+Infinity*i",
            "-0x1.0+Infinity*i",
            "0x2.0+NaN*i",
            "-0x2.0+NaN*i",
            "0x2.0+Infinity*i",
            "-0x2.0+Infinity*i",
            "0x1.0-Infinity*i",
            "-0x1.0-Infinity*i",
            "0x1.0",
            "-0x1.0",
            "0x2.0-Infinity*i",
            "-0x2.0-Infinity*i",
            "0x2.0",
            "-0x2.0",
            "NaN+0x1.0i",
            "Infinity+0x1.0i",
            "NaN-0x1.0i",
            "Infinity-0x1.0i",
            "-Infinity+0x1.0i",
            "0x1.0i",
            "-Infinity-0x1.0i",
            "-0x1.0i",
            "NaN+0x2.0i",
            "Infinity+0x2.0i",
            "NaN-0x2.0i",
            "Infinity-0x2.0i",
            "-Infinity+0x2.0i",
            "0x2.0i",
            "-Infinity-0x2.0i",
            "-0x2.0i",
            "0x1.0+0x1.0i",
            "-0x1.0+0x1.0i",
        ]
    );
    // no repetitions
    assert!(
        exhaustive_complex_big_exponent_floats()
            .take(10000)
            .map(|z| z.to_debug_string())
            .all_unique()
    );
}
