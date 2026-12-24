// Copyright © 2026 Mikhail Hogrefe
//
// This file is part of Malachite.
//
// Malachite is free software: you can redistribute it and/or modify it under the terms of the GNU
// Lesser General Public License (LGPL) as published by the Free Software Foundation; either version
// 3 of the License, or (at your option) any later version. See <https://www.gnu.org/licenses/>.

use itertools::Itertools;
use malachite_float::ComparableComplexFloat;
use malachite_float::complex_float::exhaustive::exhaustive_real_complex_floats;

#[test]
fn test_exhaustive_real_complex_floats() {
    assert_eq!(
        exhaustive_real_complex_floats()
            .take(50)
            .inspect(|z| assert!(z.is_valid()))
            .map(|z| ComparableComplexFloat(z).to_string())
            .collect_vec(),
        [
            "NaN",
            "Infinity",
            "-Infinity",
            "0.0",
            "-0.0",
            "1.0#1",
            "-1.0#1",
            "2.0#1",
            "-2.0#1",
            "1.0#2",
            "-1.0#2",
            "2.0#2",
            "-2.0#2",
            "0.50#1",
            "-0.50#1",
            "4.0#1",
            "-4.0#1",
            "0.50#2",
            "-0.50#2",
            "4.0#2",
            "-4.0#2",
            "1.5#2",
            "-1.5#2",
            "3.0#2",
            "-3.0#2",
            "1.0#3",
            "-1.0#3",
            "2.0#3",
            "-2.0#3",
            "0.75#2",
            "-0.75#2",
            "6.0#2",
            "-6.0#2",
            "0.50#3",
            "-0.50#3",
            "4.0#3",
            "-4.0#3",
            "0.25#1",
            "-0.25#1",
            "8.0#1",
            "-8.0#1",
            "0.25#2",
            "-0.25#2",
            "8.0#2",
            "-8.0#2",
            "0.12#1",
            "-0.12#1",
            "16.0#1",
            "-16.0#1",
            "0.12#2",
        ]
    );
    // no repetitions
    assert!(
        exhaustive_real_complex_floats()
            .take(10000)
            .map(|z| ComparableComplexFloat(z).to_string())
            .all_unique()
    );
}
