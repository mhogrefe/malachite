// Copyright © 2026 Mikhail Hogrefe
//
// This file is part of Malachite.
//
// Malachite is free software: you can redistribute it and/or modify it under the terms of the GNU
// Lesser General Public License (LGPL) as published by the Free Software Foundation; either version
// 3 of the License, or (at your option) any later version. See <https://www.gnu.org/licenses/>.

use itertools::Itertools;
use malachite_float::ComparableComplexFloat;
use malachite_float::complex_float::exhaustive::exhaustive_imaginary_complex_floats;

#[test]
fn test_exhaustive_imaginary_complex_floats() {
    assert_eq!(
        exhaustive_imaginary_complex_floats()
            .take(50)
            .inspect(|z| assert!(z.is_valid()))
            .map(|z| ComparableComplexFloat(z).to_string())
            .collect_vec(),
        [
            "NaN*i",
            "Infinity*i",
            "-Infinity*i",
            "0.0",
            "-0.0i",
            "1.0#1i",
            "-1.0#1i",
            "2.0#1i",
            "-2.0#1i",
            "1.0#2i",
            "-1.0#2i",
            "2.0#2i",
            "-2.0#2i",
            "0.50#1i",
            "-0.50#1i",
            "4.0#1i",
            "-4.0#1i",
            "0.50#2i",
            "-0.50#2i",
            "4.0#2i",
            "-4.0#2i",
            "1.5#2i",
            "-1.5#2i",
            "3.0#2i",
            "-3.0#2i",
            "1.0#3i",
            "-1.0#3i",
            "2.0#3i",
            "-2.0#3i",
            "0.75#2i",
            "-0.75#2i",
            "6.0#2i",
            "-6.0#2i",
            "0.50#3i",
            "-0.50#3i",
            "4.0#3i",
            "-4.0#3i",
            "0.25#1i",
            "-0.25#1i",
            "8.0#1i",
            "-8.0#1i",
            "0.25#2i",
            "-0.25#2i",
            "8.0#2i",
            "-8.0#2i",
            "0.12#1i",
            "-0.12#1i",
            "16.0#1i",
            "-16.0#1i",
            "0.12#2i",
        ]
    );
    // no repetitions
    assert!(
        exhaustive_imaginary_complex_floats()
            .take(10000)
            .map(|z| ComparableComplexFloat(z).to_string())
            .all_unique()
    );
}
