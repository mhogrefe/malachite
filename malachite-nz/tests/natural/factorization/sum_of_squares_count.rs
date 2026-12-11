// Copyright © 2026 Mikhail Hogrefe
//
// This file is part of Malachite.
//
// Malachite is free software: you can redistribute it and/or modify it under the terms of the GNU
// Lesser General Public License (LGPL) as published by the Free Software Foundation; either version
// 3 of the License, or (at your option) any later version. See <https://www.gnu.org/licenses/>.

use core::str::FromStr;
use malachite_base::num::arithmetic::traits::Parity;
use malachite_base::num::factorization::traits::{CheckedSumOfSquaresCount, SumOfSquaresCount};
use malachite_base::test_util::generators::unsigned_gen_var_5;
use malachite_nz::natural::Natural;

#[test]
fn test_sum_of_squares_count() {
    let test = |n: &str, k: u64, out: &str| {
        let n = Natural::from_str(n).unwrap();
        assert_eq!(n.sum_of_squares_count(k).to_string(), out);
    };
    // - in Natural::sum_of_squares_count
    // - self == 0 || k == 0 in Natural::sum_of_squares_count
    test("0", 0, "1");
    test("0", 1, "1");
    test("0", 2, "1");
    test("0", 3, "1");
    test("0", 4, "1");
    test("0", 5, "1");
    test("0", 6, "1");
    test("0", 7, "1");
    test("0", 8, "1");
    test("0", 12, "1");
    test("0", 24, "1");
    test("1", 0, "0");
    // - k == 1 in Natural::sum_of_squares_count
    // - self.is_square() in Natural::sum_of_squares_count
    test("1", 1, "2");
    // - k == 2 in Natural::sum_of_squares_count
    // - in sum_of_two_squares
    test("1", 2, "4");
    // - k == 3 || k == 5 in Natural::sum_of_squares_count
    test("1", 3, "6");
    // - k == 4 in Natural::sum_of_squares_count
    // - in sum_of_four_squares
    // - n is odd in sum_of_four_squares
    test("1", 4, "8");
    test("1", 5, "10");
    // - k >= 6 in Natural::sum_of_squares_count
    // - in sum_of_squares_series
    test("1", 6, "12");
    test("1", 7, "14");
    test("1", 8, "16");
    test("1", 12, "24");
    test("1", 24, "48");
    test("2", 0, "0");
    test("2", 1, "0");
    test("2", 2, "4");
    test("2", 3, "12");
    // - n is even in sum_of_four_squares
    test("2", 4, "24");
    test("2", 5, "40");
    test("2", 6, "60");
    test("2", 7, "84");
    test("2", 8, "112");
    test("2", 12, "264");
    test("2", 24, "1104");
    test("3", 0, "0");
    test("3", 1, "0");
    // - p = 3 mod 4 and e is odd in sum_of_two_squares
    test("3", 2, "0");
    test("3", 3, "8");
    test("3", 4, "32");
    test("3", 5, "80");
    test("3", 6, "160");
    test("3", 7, "280");
    test("3", 8, "448");
    test("3", 12, "1760");
    test("3", 24, "16192");
    test("5", 0, "0");
    test("5", 1, "0");
    // - p = 1 mod 4 in sum_of_two_squares
    test("5", 2, "8");
    test("5", 3, "24");
    test("5", 4, "48");
    test("5", 5, "112");
    test("5", 6, "312");
    test("5", 7, "840");
    test("5", 8, "2016");
    test("5", 12, "25872");
    test("5", 24, "1362336");
    test("10", 0, "0");
    test("10", 1, "0");
    test("10", 2, "8");
    test("10", 3, "24");
    test("10", 4, "144");
    test("10", 5, "560");
    test("10", 6, "1560");
    test("10", 7, "4424");
    test("10", 8, "14112");
    test("10", 12, "825264");
    test("10", 24, "2319457632");
    test("25", 0, "0");
    test("25", 1, "2");
    test("25", 2, "12");
    test("25", 3, "30");
    test("25", 4, "248");
    test("25", 5, "1210");
    test("25", 6, "7812");
    test("25", 7, "43414");
    test("25", 8, "252016");
    test("25", 12, "78146664");
    test("25", 24, "55204237463376");
    test("100", 0, "0");
    test("100", 1, "2");
    test("100", 2, "12");
    test("100", 3, "30");
    test("100", 4, "744");
    test("100", 5, "10890");
    test("100", 6, "164052");
    test("100", 7, "1779974");
    test("100", 8, "17893136");
    test("100", 12, "77602957944");
    test("100", 24, "231661488924694883376");
    test("1000", 0, "0");
    test("1000", 1, "0");
    test("1000", 2, "16");
    test("1000", 3, "144");
    test("1000", 4, "3744");
    test("1000", 5, "352800");
    test("1000", 6, "16601520");
    test("1000", 7, "567006384");
    test("1000", 8, "18365675328");
    test("1000", 12, "7744910011828704");
    test("1000", 24, "23166160116752063808769181343168");
    test("50", 100, "2109033349862458331004146385259368508477960104");
    test("10", 1000, "269731563988486651274877600");
    test("1267650600228229401496703205376", 0, "0");
    test("1267650600228229401496703205376", 1, "2");
    test("1267650600228229401496703205376", 2, "4");
    test("1267650600228229401496703205376", 4, "24");
    test("1267650600228229401496703205377", 0, "0");
    test("1267650600228229401496703205377", 1, "0");
    test("1267650600228229401496703205377", 2, "256");
    test(
        "1267650600228229401496703205377",
        4,
        "10764733653634795556745360572928",
    );
    test("9094947017729282379150390625", 0, "0");
    test("9094947017729282379150390625", 1, "2");
    test("9094947017729282379150390625", 2, "164");
    test(
        "9094947017729282379150390625",
        4,
        "90949470177292823791503906248",
    );
    test("1539402065765344754542881", 0, "0");
    test("1539402065765344754542881", 1, "2");
    test("1539402065765344754542881", 2, "84");
    test("1539402065765344754542881", 4, "19929872011924998344822568");
    test("18446744073709551617", 0, "0");
    test("18446744073709551617", 1, "0");
    test("18446744073709551617", 2, "16");
    test("18446744073709551617", 4, "147574490833049092128");
    test("1000000000000000000000000000000", 0, "0");
    test("1000000000000000000000000000000", 1, "2");
    test("1000000000000000000000000000000", 2, "124");
    test(
        "1000000000000000000000000000000",
        4,
        "27939677238464355468744",
    );
    test("1000000", 3, "750");
    test("1000000", 5, "11057207850");
    test("999999", 3, "0");
    test("1099511627776", 1, "2");
    test("12157665459056928801", 2, "4");
}

// The numbers of squares tried for each n.
const KS: [u64; 11] = [0, 1, 2, 3, 4, 5, 6, 7, 8, 12, 24];

#[test]
fn sum_of_squares_count_properties() {
    // For k = 3 and k = 5 the time taken grows with sqrt(n), and for k >= 6 with n, so n is kept
    // small.
    unsigned_gen_var_5::<u64>().test_properties(|n| {
        for k in KS {
            let r = Natural::from(n).sum_of_squares_count(k);
            // the same value computed in 128 bits, where it is representable
            if let Some(r_128) = u128::from(n).checked_sum_of_squares_count(k) {
                assert_eq!(r, r_128);
            }
            // sign changes pair up the representations of a positive n
            if n != 0 {
                assert!(r.even());
            }
        }
    });

    // r_(a + b)(n) is the sum of r_a(i) r_b(n - i)
    for n in 0u64..60 {
        for (a, b) in [(3, 3), (5, 7), (12, 12), (24, 24)] {
            let sum: Natural = (0..=n)
                .map(|i| {
                    Natural::from(i).sum_of_squares_count(a)
                        * Natural::from(n - i).sum_of_squares_count(b)
                })
                .sum();
            assert_eq!(Natural::from(n).sum_of_squares_count(a + b), sum);
        }
    }
}
