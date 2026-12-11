// Copyright © 2026 Mikhail Hogrefe
//
// This file is part of Malachite.
//
// Malachite is free software: you can redistribute it and/or modify it under the terms of the GNU
// Lesser General Public License (LGPL) as published by the Free Software Foundation; either version
// 3 of the License, or (at your option) any later version. See <https://www.gnu.org/licenses/>.

use itertools::Itertools;
use malachite_base::num::factorization::traits::SumOfSquaresCount;
use malachite_base::polynomial::Polynomial;
use malachite_base::polynomial::special::traits::SumOfSquaresCountSeries;
use malachite_base::test_util::generators::unsigned_gen_var_5;
use malachite_nz::natural::Natural;
use malachite_nz::natural_polynomial::NaturalPolynomial;

#[test]
fn test_sum_of_squares_count_series() {
    let test = |k: u64, len: u64, out: &str| {
        let p = NaturalPolynomial::sum_of_squares_count_series(k, len);
        assert!(p.is_valid());
        assert_eq!(
            format!("[{}]", (0..len).map(|i| p.coefficient(i)).join(", ")),
            out
        );
    };
    // - in NaturalPolynomial::sum_of_squares_count_series
    // - k == 0 || n <= 1 in NaturalPolynomial::sum_of_squares_count_series
    // - n == 0 in NaturalPolynomial::sum_of_squares_count_series
    test(0, 0, "[]");
    test(0, 1, "[1]");
    test(0, 5, "[1, 0, 0, 0, 0]");
    test(1, 0, "[]");
    test(1, 1, "[1]");
    // - k == 1 in NaturalPolynomial::sum_of_squares_count_series
    test(
        1,
        20,
        "[1, 2, 0, 0, 2, 0, 0, 0, 0, 2, 0, 0, 0, 0, 0, 0, 2, 0, 0, 0]",
    );
    // - k == 2 in NaturalPolynomial::sum_of_squares_count_series
    test(
        2,
        20,
        "[1, 4, 4, 0, 4, 8, 0, 0, 4, 4, 8, 0, 0, 8, 0, 0, 4, 8, 4, 0]",
    );
    // - k == 3 in NaturalPolynomial::sum_of_squares_count_series
    test(
        3,
        20,
        "[1, 6, 12, 8, 6, 24, 24, 0, 12, 30, 24, 24, 8, 24, 48, 0, 6, 48, 36, 24]",
    );
    // - k.even() in NaturalPolynomial::sum_of_squares_count_series
    test(
        4,
        20,
        "[1, 8, 24, 32, 24, 48, 96, 64, 24, 104, 144, 96, 96, 112, 192, 192, 24, 144, 312, 160]",
    );
    // - k > 3 and k is odd in NaturalPolynomial::sum_of_squares_count_series
    test(
        5,
        20,
        "[1, 10, 40, 80, 90, 112, 240, 320, 200, 250, 560, 560, 400, 560, 800, 960, 730, 480, 1240\
        , 1520]",
    );
    test(
        6,
        20,
        "[1, 12, 60, 160, 252, 312, 544, 960, 1020, 876, 1560, 2400, 2080, 2040, 3264, 4160, 4092, \
        3480, 4380, 7200]",
    );
    test(
        7,
        20,
        "[1, 14, 84, 280, 574, 840, 1288, 2368, 3444, 3542, 4424, 7560, 9240, 8456, 11088, 16576, \
        18494, 17808, 19740, 27720]",
    );
    test(
        24,
        10,
        "[1, 48, 1104, 16192, 170064, 1362336, 8662720, 44981376, 195082320, 721175536]",
    );
}

// The numbers of squares tried for each length.
const KS: [u64; 10] = [0, 1, 2, 3, 4, 5, 6, 7, 12, 24];

#[test]
fn sum_of_squares_count_series_properties() {
    unsigned_gen_var_5::<u64>().test_properties(|len| {
        let len = len % 200;
        for k in KS {
            let p = NaturalPolynomial::sum_of_squares_count_series(k, len);
            assert!(p.is_valid());
            assert!(p.len() <= len);
            for n in 0..len {
                assert_eq!(*p.coefficient(n), Natural::from(n).sum_of_squares_count(k));
            }
        }
    });
}
