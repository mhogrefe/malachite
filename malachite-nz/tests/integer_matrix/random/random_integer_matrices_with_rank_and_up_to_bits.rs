// Copyright © 2026 Mikhail Hogrefe
//
// This file is part of Malachite.
//
// Malachite is free software: you can redistribute it and/or modify it under the terms of the GNU
// Lesser General Public License (LGPL) as published by the Free Software Foundation; either version
// 3 of the License, or (at your option) any later version. See <https://www.gnu.org/licenses/>.

use itertools::Itertools;
use malachite_base::random::EXAMPLE_SEED;
use malachite_nz::integer_matrix::random::random_integer_matrices_with_rank_and_up_to_bits;

fn random_integer_matrices_with_rank_and_up_to_bits_helper(
    height: u64,
    width: u64,
    rank: u64,
    bits: u64,
    expected_values: &[&str],
) {
    assert_eq!(
        random_integer_matrices_with_rank_and_up_to_bits(EXAMPLE_SEED, height, width, rank, bits)
            .map(|m| m.to_string())
            .take(20)
            .collect_vec(),
        expected_values
    );
}

#[test]
fn test_random_integer_matrices_with_rank_and_up_to_bits() {
    // 3-by-4, rank 2, up to 3 bits
    random_integer_matrices_with_rank_and_up_to_bits_helper(
        3,
        4,
        2,
        3,
        &[
            "[0, 0, 0, 0; 0, 0, -6, 0; 0, 0, 0, 2]",
            "[0, 0, 0, 0; 0, 0, -2, 0; 0, 6, 0, 0]",
            "[0, 4, 0, 0; 0, 0, 0, 7; 0, 0, 0, 0]",
            "[0, 0, 0, 3; 2, 0, 0, 0; 0, 0, 0, 0]",
            "[0, -3, 0, 0; 0, 0, -1, 0; 0, 0, 0, 0]",
            "[0, -6, 0, 0; 0, 0, 0, 2; 0, 0, 0, 0]",
            "[0, 0, 0, -7; 0, 0, -5, 0; 0, 0, 0, 0]",
            "[0, 0, 0, 0; 0, -6, 0, 0; 0, 0, 0, -6]",
            "[0, 0, 5, 0; 0, 0, 0, 0; 7, 0, 0, 0]",
            "[0, 0, -4, 0; 0, 0, 0, 0; 0, 2, 0, 0]",
            "[-1, 0, 0, 0; 0, 0, 0, 0; 0, 0, 0, 7]",
            "[0, 0, 7, 0; 0, 0, 0, 0; 0, 0, 0, 7]",
            "[0, 0, 0, 0; -4, 0, 0, 0; 0, 0, 4, 0]",
            "[0, 0, 0, 0; 0, 0, 3, 0; 0, 0, 0, -6]",
            "[0, 0, 0, 0; -6, 0, 0, 0; 0, 0, 5, 0]",
            "[0, 0, 0, -6; -5, 0, 0, 0; 0, 0, 0, 0]",
            "[-6, 0, 0, 0; 0, 0, 0, 0; 0, 0, -4, 0]",
            "[0, 0, 0, 0; 0, 0, -5, 0; 0, 0, 0, 7]",
            "[0, 0, 6, 0; 0, 0, 0, 0; -2, 0, 0, 0]",
            "[3, 0, 0, 0; 0, 0, 0, 4; 0, 0, 0, 0]",
        ],
    );
    // 2-by-2, rank 2, up to 1 bit
    random_integer_matrices_with_rank_and_up_to_bits_helper(
        2,
        2,
        2,
        1,
        &[
            "[1, 0; 0, -1]",
            "[0, -1; 1, 0]",
            "[0, 1; 1, 0]",
            "[0, 1; 1, 0]",
            "[0, -1; -1, 0]",
            "[-1, 0; 0, 1]",
            "[-1, 0; 0, -1]",
            "[0, -1; 1, 0]",
            "[-1, 0; 0, -1]",
            "[1, 0; 0, 1]",
            "[0, -1; 1, 0]",
            "[0, 1; -1, 0]",
            "[1, 0; 0, 1]",
            "[0, 1; -1, 0]",
            "[0, 1; 1, 0]",
            "[-1, 0; 0, -1]",
            "[0, 1; -1, 0]",
            "[0, -1; -1, 0]",
            "[0, -1; 1, 0]",
            "[-1, 0; 0, 1]",
        ],
    );
    // 4-by-4, rank 0
    random_integer_matrices_with_rank_and_up_to_bits_helper(
        4,
        4,
        0,
        5,
        &[
            "[0, 0, 0, 0; 0, 0, 0, 0; 0, 0, 0, 0; 0, 0, 0, 0]",
            "[0, 0, 0, 0; 0, 0, 0, 0; 0, 0, 0, 0; 0, 0, 0, 0]",
            "[0, 0, 0, 0; 0, 0, 0, 0; 0, 0, 0, 0; 0, 0, 0, 0]",
            "[0, 0, 0, 0; 0, 0, 0, 0; 0, 0, 0, 0; 0, 0, 0, 0]",
            "[0, 0, 0, 0; 0, 0, 0, 0; 0, 0, 0, 0; 0, 0, 0, 0]",
            "[0, 0, 0, 0; 0, 0, 0, 0; 0, 0, 0, 0; 0, 0, 0, 0]",
            "[0, 0, 0, 0; 0, 0, 0, 0; 0, 0, 0, 0; 0, 0, 0, 0]",
            "[0, 0, 0, 0; 0, 0, 0, 0; 0, 0, 0, 0; 0, 0, 0, 0]",
            "[0, 0, 0, 0; 0, 0, 0, 0; 0, 0, 0, 0; 0, 0, 0, 0]",
            "[0, 0, 0, 0; 0, 0, 0, 0; 0, 0, 0, 0; 0, 0, 0, 0]",
            "[0, 0, 0, 0; 0, 0, 0, 0; 0, 0, 0, 0; 0, 0, 0, 0]",
            "[0, 0, 0, 0; 0, 0, 0, 0; 0, 0, 0, 0; 0, 0, 0, 0]",
            "[0, 0, 0, 0; 0, 0, 0, 0; 0, 0, 0, 0; 0, 0, 0, 0]",
            "[0, 0, 0, 0; 0, 0, 0, 0; 0, 0, 0, 0; 0, 0, 0, 0]",
            "[0, 0, 0, 0; 0, 0, 0, 0; 0, 0, 0, 0; 0, 0, 0, 0]",
            "[0, 0, 0, 0; 0, 0, 0, 0; 0, 0, 0, 0; 0, 0, 0, 0]",
            "[0, 0, 0, 0; 0, 0, 0, 0; 0, 0, 0, 0; 0, 0, 0, 0]",
            "[0, 0, 0, 0; 0, 0, 0, 0; 0, 0, 0, 0; 0, 0, 0, 0]",
            "[0, 0, 0, 0; 0, 0, 0, 0; 0, 0, 0, 0; 0, 0, 0, 0]",
            "[0, 0, 0, 0; 0, 0, 0, 0; 0, 0, 0, 0; 0, 0, 0, 0]",
        ],
    );
    // 3-by-3, rank 3, up to 10 bits
    random_integer_matrices_with_rank_and_up_to_bits_helper(
        3,
        3,
        3,
        10,
        &[
            "[0, 0, -182; -690, 0, 0; 0, 152, 0]",
            "[0, 0, 162; 0, 956, 0; -478, 0, 0]",
            "[-163, 0, 0; 0, 696, 0; 0, 0, 79]",
            "[707, 0, 0; 0, 0, -401; 0, -162, 0]",
            "[-824, 0, 0; 0, 0, -696; 0, -594, 0]",
            "[-999, 0, 0; 0, 0, -397; 0, 494, 0]",
            "[0, 0, 206; 0, 662, 0; -733, 0, 0]",
            "[0, 0, 751; 0, -442, 0; 468, 0, 0]",
            "[775, 0, 0; 0, 0, 921; 0, -991, 0]",
            "[0, -628, 0; 0, 0, 407; 780, 0, 0]",
            "[0, 352, 0; 0, 0, -499; -550, 0, 0]",
            "[0, -5, 0; -382, 0, 0; 0, 0, -176]",
            "[0, 0, -126; 925, 0, 0; 0, 612, 0]",
            "[414, 0, 0; 0, -581, 0; 0, 0, 575]",
            "[0, 0, 806; -924, 0, 0; 0, 666, 0]",
            "[776, 0, 0; 0, 0, 987; 0, -503, 0]",
            "[0, 0, -195; -111, 0, 0; 0, -194, 0]",
            "[0, 373, 0; 530, 0, 0; 0, 0, 807]",
            "[0, 0, -55; 0, -138, 0; 753, 0, 0]",
            "[0, -264, 0; -853, 0, 0; 0, 0, 459]",
        ],
    );
}

#[test]
#[should_panic]
fn random_integer_matrices_with_rank_and_up_to_bits_fail_1() {
    let _ = random_integer_matrices_with_rank_and_up_to_bits(EXAMPLE_SEED, 2, 3, 3, 1);
}

#[test]
#[should_panic]
fn random_integer_matrices_with_rank_and_up_to_bits_fail_2() {
    let _ = random_integer_matrices_with_rank_and_up_to_bits(EXAMPLE_SEED, 2, 3, 1, 0);
}
