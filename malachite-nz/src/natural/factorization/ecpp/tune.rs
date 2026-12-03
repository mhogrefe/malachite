// Copyright © 2026 Mikhail Hogrefe
//
// Uses code adopted from the FLINT Library.
//
//      Copyright © 2026 Fredrik Johansson
//
// This file is part of Malachite.
//
// Malachite is free software: you can redistribute it and/or modify it under the terms of the GNU
// Lesser General Public License (LGPL) as published by the Free Software Foundation; either version
// 3 of the License, or (at your option) any later version. See <https://www.gnu.org/licenses/>.

// Size dependent parameters: bits, largest prime of the set, class number bound, trial division
// exponent. The class number bound and the trial division exponent follow PARI/GP (with one more
// bit of trial division from 2000 bits on); the prime set is smaller than PARI's.
//
// This is `ecpp_tune` from `ecpp/prove.c`, FLINT 3.7.0-dev.
const ECPP_TUNE: [[i64; 4]; 19] = [
    [300, 100, 4, 16],
    [400, 120, 5, 17],
    [600, 150, 6, 18],
    [700, 250, 8, 20],
    [1000, 350, 14, 21],
    [1200, 400, 16, 21],
    [1500, 450, 18, 22],
    [2000, 450, 22, 23],
    [2500, 500, 26, 24],
    [3000, 500, 32, 24],
    [3500, 500, 38, 25],
    [4000, 500, 44, 25],
    [4500, 550, 50, 25],
    [5000, 600, 56, 26],
    [6000, 700, 68, 27],
    [7000, 800, 80, 27],
    [8000, 900, 92, 28],
    [9000, 1000, 104, 29],
    [10000, 1100, 116, 30],
];

// (pmax, hmax, tdivexp) for an n of the given number of bits: the largest prime of the set, the
// class number bound, and the trial division exponent; extrapolated beyond the table. The time is
// O(1).
//
// This is equivalent to `_ecpp_tune` from `ecpp/prove.c`, FLINT 3.7.0-dev.
pub fn ecpp_tune(bits: i64) -> (i64, i64, i64) {
    if let Some(row) = ECPP_TUNE.iter().find(|row| bits <= row[0]) {
        (row[1], row[2], row[3])
    } else {
        let row = &ECPP_TUNE[ECPP_TUNE.len() - 1];
        let excess = bits - row[0];
        (
            row[1] + (excess << 1) / 5,
            row[2] + excess / 80,
            core::cmp::min(30, row[3] + excess / 4000),
        )
    }
}
