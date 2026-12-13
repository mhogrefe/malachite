// Copyright © 2026 Mikhail Hogrefe
//
// This file is part of Malachite.
//
// Malachite is free software: you can redistribute it and/or modify it under the terms of the GNU
// Lesser General Public License (LGPL) as published by the Free Software Foundation; either version
// 3 of the License, or (at your option) any later version. See <https://www.gnu.org/licenses/>.

use itertools::Itertools;
use malachite_base::num::factorization::traits::IsProbablePrime;
use malachite_base::num::logic::traits::SignificantBits;
use malachite_base::random::EXAMPLE_SEED;
use malachite_base::test_util::stats::common_values_map::common_values_map;
use malachite_nz::natural::random::random_probable_primes;
use std::panic::catch_unwind;

fn random_probable_primes_helper(
    mean_bits_numerator: u64,
    mean_bits_denominator: u64,
    expected_values: &[&str],
) {
    let values = random_probable_primes(EXAMPLE_SEED, mean_bits_numerator, mean_bits_denominator)
        .take(20)
        .map(|p| p.to_string())
        .collect_vec();
    assert_eq!(
        values.iter().map(String::as_str).collect_vec(),
        expected_values
    );
}

fn random_probable_primes_common_values_helper(
    mean_bits_numerator: u64,
    mean_bits_denominator: u64,
    expected_common_values: &[(&str, usize)],
) {
    let common_values = common_values_map(
        100000,
        10,
        random_probable_primes(EXAMPLE_SEED, mean_bits_numerator, mean_bits_denominator),
    )
    .into_iter()
    .map(|(p, freq)| (p.to_string(), freq))
    .collect_vec();
    assert_eq!(
        common_values
            .iter()
            .map(|(p, freq)| (p.as_str(), *freq))
            .collect_vec(),
        expected_common_values
    );
}

#[test]
fn test_random_probable_primes() {
    random_probable_primes_helper(
        3,
        1,
        &[
            "2", "61", "2", "47", "11", "19", "5", "3", "2", "2", "2", "2", "7", "5", "2", "2",
            "5", "7", "2", "2",
        ],
    );
    random_probable_primes_helper(
        10,
        1,
        &[
            "7",
            "19",
            "991",
            "1805015791",
            "23",
            "13",
            "97",
            "1201",
            "613",
            "497276407",
            "5",
            "67",
            "2",
            "7",
            "2066963",
            "23",
            "2",
            "17",
            "35081",
            "25096285369542209",
        ],
    );
    random_probable_primes_helper(
        64,
        1,
        &[
            "260470113452502819075498569632009",
            "973837498573",
            "295129",
            "20416522888291821635885492759089",
            "177332594179213260169363258080065930663117",
            "468120292711554721751488993877995771",
            "4210523223419893",
            "191",
            "1723",
            "209917466681878371629",
            "3511612314508137036980828103797260031049774631",
            "1227053",
            "1719249486071390306097783136448402716849",
            "6091",
            "749237299",
            "35077796723",
            "69264221307821",
            "12674763046749399054637",
            "1153",
            "95988350124242539",
        ],
    );

    random_probable_primes_common_values_helper(
        3,
        1,
        &[
            ("3", 25033),
            ("2", 24838),
            ("7", 12675),
            ("5", 12336),
            ("13", 6339),
            ("11", 6228),
            ("19", 1287),
            ("23", 1272),
            ("17", 1261),
            ("31", 1248),
        ],
    );
    random_probable_primes_common_values_helper(
        4,
        1,
        &[
            ("3", 16686),
            ("2", 16613),
            ("7", 11300),
            ("5", 11114),
            ("13", 7469),
            ("11", 7317),
            ("17", 2015),
            ("19", 1978),
            ("31", 1962),
            ("23", 1958),
        ],
    );
}

#[test]
fn random_probable_primes_fail() {
    assert_panic!(random_probable_primes(EXAMPLE_SEED, 0, 1));
    assert_panic!(random_probable_primes(EXAMPLE_SEED, 1, 0));
    assert_panic!(random_probable_primes(EXAMPLE_SEED, 2, 1));
}

#[test]
fn random_probable_primes_properties() {
    for p in random_probable_primes(EXAMPLE_SEED, 32, 1).take(1000) {
        assert!(p.is_probable_prime());
        assert!(p.significant_bits() >= 2);
    }
}
