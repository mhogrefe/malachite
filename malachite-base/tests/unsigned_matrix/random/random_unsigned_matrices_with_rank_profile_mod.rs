// Copyright © 2026 Mikhail Hogrefe
//
// This file is part of Malachite.
//
// Malachite is free software: you can redistribute it and/or modify it under the terms of the GNU
// Lesser General Public License (LGPL) as published by the Free Software Foundation; either version
// 3 of the License, or (at your option) any later version. See <https://www.gnu.org/licenses/>.

use itertools::Itertools;
use malachite_base::num::basic::unsigneds::PrimitiveUnsigned;
use malachite_base::num::conversion::traits::ExactFrom;
use malachite_base::num::linear_algebra::traits::ModPleDecomposition;
use malachite_base::random::{EXAMPLE_SEED, Seed};
use malachite_base::unsigned_matrix::UnsignedMatrix;
use malachite_base::unsigned_matrix::random::random_unsigned_matrices_with_rank_profile_mod;

// Checks that the rank profile matrix of `a` modulo the prime `m` has its ones at the positions
// `(rows[k], columns[k])`.
fn verify_profile<T: PrimitiveUnsigned>(
    a: &UnsignedMatrix<T>,
    rows: &[u64],
    columns: &[u64],
    m: T,
) {
    let (p, q, _, _, rank) = a.mod_ple_decomposition(m);
    let r = usize::exact_from(rank);
    assert_eq!(r, rows.len());
    let mut actual: Vec<(u64, u64)> = p[..r].iter().copied().zip(q[..r].iter().copied()).collect();
    let mut expected: Vec<(u64, u64)> = rows.iter().copied().zip(columns.iter().copied()).collect();
    actual.sort_unstable();
    expected.sort_unstable();
    assert_eq!(actual, expected);
}

fn random_unsigned_matrices_with_rank_profile_mod_helper(
    height: u64,
    width: u64,
    rows: &[u64],
    columns: &[u64],
    m: u8,
    expected_values: &[&str],
) {
    let xs = random_unsigned_matrices_with_rank_profile_mod(
        EXAMPLE_SEED,
        height,
        width,
        rows,
        columns,
        m,
    )
    .take(20)
    .collect_vec();
    for x in &xs {
        assert!(x.is_valid());
        verify_profile(x, rows, columns, m);
    }
    assert_eq!(
        xs.iter().map(ToString::to_string).collect_vec(),
        expected_values
    );
}

#[test]
fn test_random_unsigned_matrices_with_rank_profile_mod() {
    // 3-by-4, positions (1, 0) and (0, 2), modulo 7
    random_unsigned_matrices_with_rank_profile_mod_helper(
        3,
        4,
        &[1, 0],
        &[0, 2],
        7,
        &[
            "[0, 0, 6, 1; 4, 1, 1, 5; 3, 6, 0, 1]",
            "[0, 0, 1, 2; 5, 6, 2, 2; 2, 1, 5, 5]",
            "[0, 0, 5, 2; 5, 0, 3, 2; 3, 0, 5, 5]",
            "[0, 0, 6, 6; 3, 2, 2, 5; 6, 4, 4, 3]",
            "[0, 0, 3, 5; 6, 2, 0, 5; 0, 0, 6, 3]",
            "[0, 0, 6, 6; 5, 5, 5, 4; 3, 3, 0, 5]",
            "[0, 0, 4, 1; 1, 0, 5, 6; 1, 0, 5, 6]",
            "[0, 0, 2, 0; 6, 6, 6, 2; 5, 5, 3, 4]",
            "[0, 0, 5, 0; 1, 5, 2, 4; 4, 6, 6, 2]",
            "[0, 0, 5, 6; 5, 3, 5, 6; 4, 1, 3, 5]",
            "[0, 0, 4, 0; 6, 4, 4, 0; 4, 5, 5, 0]",
            "[0, 0, 2, 2; 3, 2, 1, 6; 6, 4, 1, 4]",
            "[0, 0, 6, 0; 4, 2, 5, 3; 4, 2, 5, 3]",
            "[0, 0, 6, 4; 4, 1, 5, 5; 1, 2, 0, 1]",
            "[0, 0, 6, 6; 1, 4, 4, 3; 2, 1, 2, 0]",
            "[0, 0, 4, 6; 1, 1, 2, 6; 3, 3, 2, 5]",
            "[0, 0, 3, 5; 2, 5, 5, 6; 0, 0, 2, 1]",
            "[0, 0, 1, 0; 6, 0, 3, 6; 2, 0, 2, 2]",
            "[0, 0, 4, 1; 3, 1, 4, 5; 5, 4, 0, 2]",
            "[0, 0, 4, 5; 1, 4, 2, 5; 2, 1, 6, 2]",
        ],
    );
    // 2-by-2, positions (1, 0) and (0, 1), modulo 2
    random_unsigned_matrices_with_rank_profile_mod_helper(
        2,
        2,
        &[1, 0],
        &[0, 1],
        2,
        &[
            "[0, 1; 1, 1]",
            "[0, 1; 1, 0]",
            "[0, 1; 1, 0]",
            "[0, 1; 1, 1]",
            "[0, 1; 1, 0]",
            "[0, 1; 1, 0]",
            "[0, 1; 1, 1]",
            "[0, 1; 1, 0]",
            "[0, 1; 1, 1]",
            "[0, 1; 1, 1]",
            "[0, 1; 1, 0]",
            "[0, 1; 1, 1]",
            "[0, 1; 1, 0]",
            "[0, 1; 1, 0]",
            "[0, 1; 1, 1]",
            "[0, 1; 1, 1]",
            "[0, 1; 1, 0]",
            "[0, 1; 1, 1]",
            "[0, 1; 1, 1]",
            "[0, 1; 1, 0]",
        ],
    );
    // 3-by-3, no positions, modulo 5
    random_unsigned_matrices_with_rank_profile_mod_helper(
        3,
        3,
        &[],
        &[],
        5,
        &[
            "[0, 0, 0; 0, 0, 0; 0, 0, 0]",
            "[0, 0, 0; 0, 0, 0; 0, 0, 0]",
            "[0, 0, 0; 0, 0, 0; 0, 0, 0]",
            "[0, 0, 0; 0, 0, 0; 0, 0, 0]",
            "[0, 0, 0; 0, 0, 0; 0, 0, 0]",
            "[0, 0, 0; 0, 0, 0; 0, 0, 0]",
            "[0, 0, 0; 0, 0, 0; 0, 0, 0]",
            "[0, 0, 0; 0, 0, 0; 0, 0, 0]",
            "[0, 0, 0; 0, 0, 0; 0, 0, 0]",
            "[0, 0, 0; 0, 0, 0; 0, 0, 0]",
            "[0, 0, 0; 0, 0, 0; 0, 0, 0]",
            "[0, 0, 0; 0, 0, 0; 0, 0, 0]",
            "[0, 0, 0; 0, 0, 0; 0, 0, 0]",
            "[0, 0, 0; 0, 0, 0; 0, 0, 0]",
            "[0, 0, 0; 0, 0, 0; 0, 0, 0]",
            "[0, 0, 0; 0, 0, 0; 0, 0, 0]",
            "[0, 0, 0; 0, 0, 0; 0, 0, 0]",
            "[0, 0, 0; 0, 0, 0; 0, 0, 0]",
            "[0, 0, 0; 0, 0, 0; 0, 0, 0]",
            "[0, 0, 0; 0, 0, 0; 0, 0, 0]",
        ],
    );
    // 5-by-3, positions (4, 2), (2, 0), and (0, 1), modulo 251
    random_unsigned_matrices_with_rank_profile_mod_helper(
        5,
        3,
        &[4, 2, 0],
        &[2, 0, 1],
        251,
        &[
            "[0, 111, 83; 0, 244, 92; 162, 10, 40; 134, 170, 128; 39, 225, 46]",
            "[0, 218, 201; 0, 71, 138; 116, 71, 206; 33, 182, 106; 246, 184, 242]",
            "[0, 82, 144; 0, 56, 31; 34, 182, 229; 50, 97, 0; 114, 106, 129]",
            "[0, 165, 243; 0, 83, 177; 120, 134, 6; 6, 137, 6; 99, 120, 122]",
            "[0, 101, 228; 0, 219, 139; 185, 108, 51; 122, 210, 16; 187, 44, 112]",
            "[0, 190, 235; 0, 88, 56; 240, 232, 106; 245, 60, 86; 33, 179, 108]",
            "[0, 173, 213; 0, 147, 33; 85, 84, 230; 93, 213, 153; 120, 128, 68]",
            "[0, 22, 174; 0, 238, 171; 118, 26, 215; 96, 161, 113; 71, 137, 137]",
            "[0, 57, 208; 0, 117, 242; 94, 57, 44; 228, 174, 143; 207, 98, 126]",
            "[0, 61, 214; 0, 127, 211; 241, 40, 170; 198, 115, 141; 219, 222, 34]",
            "[0, 14, 8; 0, 37, 57; 236, 113, 59; 23, 211, 208; 250, 178, 133]",
            "[0, 172, 115; 0, 111, 64; 237, 10, 206; 215, 54, 233; 246, 20, 187]",
            "[0, 120, 87; 0, 125, 122; 73, 179, 53; 62, 81, 12; 117, 161, 244]",
            "[0, 154, 72; 0, 41, 130; 86, 156, 241; 235, 55, 98; 25, 124, 123]",
            "[0, 105, 170; 0, 36, 130; 17, 136, 168; 103, 229, 89; 215, 176, 153]",
            "[0, 39, 220; 0, 174, 132; 25, 136, 16; 103, 1, 190; 152, 110, 177]",
            "[0, 20, 185; 0, 120, 106; 123, 100, 91; 207, 153, 203; 45, 118, 16]",
            "[0, 159, 22; 0, 101, 145; 129, 36, 242; 17, 195, 91; 90, 149, 87]",
            "[0, 143, 7; 0, 71, 179; 63, 140, 220; 146, 13, 100; 203, 0, 107]",
            "[0, 236, 127; 0, 36, 147; 199, 93, 124; 35, 218, 111; 31, 226, 181]",
        ],
    );
}

// The next output of the SplitMix64 generator with state `seed`.
const fn splitmix64(seed: &mut u64) -> u64 {
    *seed = seed.wrapping_add(0x9e3779b97f4a7c15);
    let mut z = *seed;
    z = (z ^ (z >> 30)).wrapping_mul(0xbf58476d1ce4e5b9);
    z = (z ^ (z >> 27)).wrapping_mul(0x94d049bb133111eb);
    z ^ (z >> 31)
}

// A pseudorandom subset of `0..n` with `k` elements, in pseudorandom order.
fn pseudorandom_positions(n: u64, k: u64, seed: &mut u64) -> Vec<u64> {
    let mut xs: Vec<u64> = (0..n).collect();
    for i in 0..n {
        let j = i + splitmix64(seed) % (n - i);
        xs.swap(usize::exact_from(i), usize::exact_from(j));
    }
    xs.truncate(usize::exact_from(k));
    xs
}

#[test]
fn random_unsigned_matrices_with_rank_profile_mod_properties() {
    // Every output of many shapes, ranks, and positions has the requested rank profile matrix.
    let mut seed = 1;
    for (h, w, m) in [
        (1, 1, 2),
        (3, 5, 2),
        (6, 4, 3),
        (8, 8, 7),
        (12, 20, 1000003),
        (25, 15, 18446744073709551557),
    ] {
        for k in 0..=h.min(w) {
            for _ in 0..3 {
                let rows = pseudorandom_positions(h, k, &mut seed);
                let columns = pseudorandom_positions(w, k, &mut seed);
                let s =
                    Seed::from_bytes(EXAMPLE_SEED.bytes.map(|b| b ^ u8::exact_from(seed & 0xff)));
                for x in random_unsigned_matrices_with_rank_profile_mod::<u64>(
                    s, h, w, &rows, &columns, m,
                )
                .take(5)
                {
                    verify_profile(&x, &rows, &columns, m);
                }
            }
        }
    }
}

#[test]
#[should_panic]
fn random_unsigned_matrices_with_rank_profile_mod_fail_1() {
    // Different numbers of rows and columns.
    random_unsigned_matrices_with_rank_profile_mod(EXAMPLE_SEED, 2, 2, &[0], &[], 5u8);
}

#[test]
#[should_panic]
fn random_unsigned_matrices_with_rank_profile_mod_fail_2() {
    // A row outside the matrix.
    random_unsigned_matrices_with_rank_profile_mod(EXAMPLE_SEED, 2, 2, &[2], &[0], 5u8);
}

#[test]
#[should_panic]
fn random_unsigned_matrices_with_rank_profile_mod_fail_3() {
    // Two positions in the same column.
    random_unsigned_matrices_with_rank_profile_mod(EXAMPLE_SEED, 2, 2, &[0, 1], &[1, 1], 5u8);
}

#[test]
#[should_panic]
fn random_unsigned_matrices_with_rank_profile_mod_fail_4() {
    // The modulus is zero.
    random_unsigned_matrices_with_rank_profile_mod(EXAMPLE_SEED, 2, 2, &[], &[], 0u8);
}

#[test]
#[should_panic]
fn random_unsigned_matrices_with_rank_profile_mod_fail_5() {
    // There is a position, but no nonzero residue modulo 1.
    random_unsigned_matrices_with_rank_profile_mod(EXAMPLE_SEED, 2, 2, &[0], &[0], 1u8);
}
