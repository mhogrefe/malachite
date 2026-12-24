// Copyright © 2026 Mikhail Hogrefe
//
// This file is part of Malachite.
//
// Malachite is free software: you can redistribute it and/or modify it under the terms of the GNU
// Lesser General Public License (LGPL) as published by the Free Software Foundation; either version
// 3 of the License, or (at your option) any later version. See <https://www.gnu.org/licenses/>.

use itertools::Itertools;
use malachite_float::ComparableComplexFloat;
use malachite_float::complex_float::exhaustive::exhaustive_finite_complex_floats;

#[test]
fn test_exhaustive_finite_complex_floats() {
    assert_eq!(
        exhaustive_finite_complex_floats()
            .take(50)
            .inspect(|z| assert!(z.is_valid()))
            .map(|z| ComparableComplexFloat(z).to_string())
            .collect_vec(),
        [
            "0.0",
            "-0.0",
            "-0.0i",
            "-0.0-0.0i",
            "1.0#1",
            "-1.0#1",
            "1.0#1-0.0i",
            "-1.0#1-0.0i",
            "1.0#1i",
            "-0.0+1.0#1i",
            "-1.0#1i",
            "-0.0-1.0#1i",
            "1.0#1+1.0#1i",
            "-1.0#1+1.0#1i",
            "1.0#1-1.0#1i",
            "-1.0#1-1.0#1i",
            "2.0#1",
            "-2.0#1",
            "2.0#1-0.0i",
            "-2.0#1-0.0i",
            "1.0#2",
            "-1.0#2",
            "1.0#2-0.0i",
            "-1.0#2-0.0i",
            "2.0#1+1.0#1i",
            "-2.0#1+1.0#1i",
            "2.0#1-1.0#1i",
            "-2.0#1-1.0#1i",
            "1.0#2+1.0#1i",
            "-1.0#2+1.0#1i",
            "1.0#2-1.0#1i",
            "-1.0#2-1.0#1i",
            "2.0#1i",
            "-0.0+2.0#1i",
            "-2.0#1i",
            "-0.0-2.0#1i",
            "1.0#1+2.0#1i",
            "-1.0#1+2.0#1i",
            "1.0#1-2.0#1i",
            "-1.0#1-2.0#1i",
            "1.0#2i",
            "-0.0+1.0#2i",
            "-1.0#2i",
            "-0.0-1.0#2i",
            "1.0#1+1.0#2i",
            "-1.0#1+1.0#2i",
            "1.0#1-1.0#2i",
            "-1.0#1-1.0#2i",
            "2.0#1+2.0#1i",
            "-2.0#1+2.0#1i",
        ]
    );
    // no repetitions
    assert!(
        exhaustive_finite_complex_floats()
            .take(10000)
            .map(|z| ComparableComplexFloat(z).to_string())
            .all_unique()
    );
}
