// Copyright © 2026 Mikhail Hogrefe
//
// This file is part of Malachite.
//
// Malachite is free software: you can redistribute it and/or modify it under the terms of the GNU
// Lesser General Public License (LGPL) as published by the Free Software Foundation; either version
// 3 of the License, or (at your option) any later version. See <https://www.gnu.org/licenses/>.

use malachite_base::num::arithmetic::traits::FloorSqrt;
use malachite_base::num::basic::unsigneds::PrimitiveUnsigned;
use malachite_base::num::conversion::traits::WrappingFrom;
use malachite_base::num::factorization::traits::CheckedSumOfSquaresCount;
use malachite_base::oracle_row;
use malachite_base::test_util::generators::unsigned_gen_var_5;

fn checked_sum_of_squares_count_helper<
    T: CheckedSumOfSquaresCount<Output = T> + PrimitiveUnsigned,
>() {
    let test = |n: &str, k: u64, out: &str| {
        oracle_row!(
            "flint",
            "arith_sum_of_squares",
            "sum_of_squares_count({n}, {k}) = {out}"
        );
        if let Ok(n) = T::from_str(n) {
            assert_eq!(n.checked_sum_of_squares_count(k), T::from_str(out).ok());
        }
    };
    // - in checked_sum_of_squares_count
    // - n == 0 || k == 0 in checked_sum_of_squares_count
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
    // - k == 1 in checked_sum_of_squares_count
    test("1", 1, "2");
    // - k == 2 in checked_sum_of_squares_count
    // - in sum_of_two_squares
    test("1", 2, "4");
    // - k == 3 || k == 5 in checked_sum_of_squares_count
    // - in checked_sum_of_squares_recursive
    // - j > 0 in checked_sum_of_squares_recursive
    // - next_j > n in checked_sum_of_squares_recursive
    test("1", 3, "6");
    // - k == 4 in checked_sum_of_squares_count
    // - in checked_sum_of_four_squares
    // - n is odd in checked_sum_of_four_squares
    test("1", 4, "8");
    test("1", 5, "10");
    // - k >= 6 in checked_sum_of_squares_count
    // - in checked_sum_of_squares_series
    // - in sum_of_squares_series_mod_power_of_2
    // - k.even() in sum_of_squares_series_mod_power_of_2
    // - c is certified in checked_sum_of_squares_series
    test("1", 6, "12");
    // - k > 3 and k is odd in sum_of_squares_series_mod_power_of_2
    test("1", 7, "14");
    test("1", 8, "16");
    test("1", 12, "24");
    test("1", 24, "48");
    test("2", 0, "0");
    test("2", 1, "0");
    test("2", 2, "4");
    test("2", 3, "12");
    // - n is even in checked_sum_of_four_squares
    test("2", 4, "24");
    test("2", 5, "40");
    // - modulus_bits < bound_bits in checked_sum_of_squares_series
    // - in sum_of_squares_series_mod
    // - k.even() in sum_of_squares_series_mod
    test("2", 6, "60");
    // - k > 3 and k is odd in sum_of_squares_series_mod
    test("2", 7, "84");
    test("2", 8, "112");
    // - r_k(n) mod q != c mod q in checked_sum_of_squares_series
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
    test("4", 0, "0");
    test("4", 1, "2");
    test("4", 2, "4");
    test("4", 3, "6");
    test("4", 4, "24");
    test("4", 5, "90");
    test("4", 6, "252");
    test("4", 7, "574");
    test("4", 8, "1136");
    test("4", 12, "7944");
    test("4", 24, "170064");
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
    test("7", 0, "0");
    test("7", 1, "0");
    test("7", 2, "0");
    test("7", 3, "0");
    test("7", 4, "64");
    // - the sum overflows in checked_sum_of_squares_recursive
    test("7", 5, "320");
    test("7", 6, "960");
    test("7", 7, "2368");
    test("7", 8, "5504");
    test("7", 12, "133056");
    test("7", 24, "44981376");
    test("8", 0, "0");
    test("8", 1, "0");
    test("8", 2, "4");
    test("8", 3, "12");
    test("8", 4, "24");
    test("8", 5, "200");
    test("8", 6, "1020");
    test("8", 7, "3444");
    test("8", 8, "9328");
    test("8", 12, "253704");
    test("8", 24, "195082320");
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
    test("12", 0, "0");
    test("12", 1, "0");
    test("12", 2, "0");
    test("12", 3, "8");
    test("12", 4, "96");
    test("12", 5, "400");
    test("12", 6, "2080");
    test("12", 7, "9240");
    test("12", 8, "31808");
    test("12", 12, "1938336");
    test("12", 24, "17231109824");
    // - 2 r_(k - 1)(n - j) overflows in checked_sum_of_squares_recursive
    test("16", 5, "730");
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
    test("50", 0, "0");
    test("50", 1, "0");
    test("50", 2, "12");
    test("50", 3, "84");
    // - 24 sigma(odd part) overflows in checked_sum_of_four_squares
    test("50", 4, "744");
    // - r_(k - 1)(n - j) overflows in checked_sum_of_squares_recursive
    test("50", 5, "5240");
    test("50", 6, "39060");
    test("50", 7, "264684");
    test("50", 8, "1764112");
    test("50", 12, "2578950264");
    test("50", 24, "113005551388237872");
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
    test("127", 0, "0");
    test("127", 1, "0");
    test("127", 2, "0");
    test("127", 3, "0");
    // - 8 sigma(n) overflows in checked_sum_of_four_squares
    test("127", 4, "1024");
    test("127", 5, "25600");
    test("127", 6, "322560");
    test("127", 7, "3315200");
    test("127", 8, "32774144");
    test("127", 12, "264312339456");
    test("127", 24, "3209836151570962384896");
    test("128", 0, "0");
    test("128", 1, "0");
    test("128", 2, "4");
    test("128", 3, "12");
    test("128", 4, "24");
    test("128", 5, "11720");
    test("128", 6, "262140");
    test("128", 7, "3551604");
    test("128", 8, "38347888");
    test("128", 12, "266010877704");
    test("128", 24, "3500771050951804303440");
    test("255", 0, "0");
    test("255", 1, "0");
    test("255", 2, "0");
    // - j + 2i + 1 overflows in checked_sum_of_squares_recursive
    test("255", 3, "0");
    // - sigma(n) overflows in checked_sum_of_four_squares
    test("255", 4, "3456");
    test("255", 5, "64000");
    test("255", 6, "1206400");
    test("255", 7, "19891200");
    test("255", 8, "277385472");
    test("255", 12, "8663899204224");
    test("255", 24, "6864143916296797544823552");
    test("256", 0, "0");
    test("256", 1, "2");
    test("256", 2, "4");
    test("256", 3, "6");
    test("256", 4, "24");
    test("256", 5, "46810");
    test("256", 6, "1048572");
    test("256", 7, "18942014");
    test("256", 8, "306783344");
    test("256", 12, "8512348086024");
    test("256", 24, "7169579146713766961723472");
    test("1000", 0, "0");
    test("1000", 1, "0");
    test("1000", 2, "16");
    test("1000", 3, "144");
    test("1000", 4, "3744");
    test("1000", 5, "352800");
    test("65535", 0, "0");
    test("65535", 1, "0");
    test("65535", 2, "0");
    test("65535", 3, "0");
    test("65535", 4, "891648");
    test("65535", 5, "275374080");
    test("65536", 0, "0");
    test("65536", 1, "2");
    test("65536", 2, "4");
    test("65536", 3, "6");
    test("65536", 4, "24");
    test("65536", 5, "191739610");
    test("1000", 6, "16601520");
    test("1000", 7, "567006384");
    test("1000", 8, "18365675328");
    test("4294967295", 0, "0");
    test("4294967295", 1, "0");
    test("4294967295", 2, "0");
    test("4294967295", 4, "58436826624");
    test("4294967296", 0, "0");
    test("4294967296", 1, "2");
    test("4294967296", 2, "4");
    test("4294967296", 4, "24");
    test("18446744073709551557", 0, "0");
    test("18446744073709551557", 1, "0");
    test("18446744073709551557", 2, "8");
    test("18446744073709551557", 4, "147573952589676412464");
    test("18446744073709551615", 0, "0");
    test("18446744073709551615", 1, "0");
    test("18446744073709551615", 2, "0");
    test("18446744073709551615", 4, "251375847913519110144");
    test("18446744073709551617", 0, "0");
    test("18446744073709551617", 1, "0");
    test("18446744073709551617", 2, "16");
    test("18446744073709551617", 4, "147574490833049092128");
    test("340282366920938463463374607431768211297", 0, "0");
    test("340282366920938463463374607431768211297", 1, "0");
    test("340282366920938463463374607431768211297", 2, "8");
    test(
        "340282366920938463463374607431768211297",
        4,
        "2722258935367507707706996859454145690384",
    );
    test("340282366920938463463374607431768211455", 0, "0");
    test("340282366920938463463374607431768211455", 1, "0");
    test("340282366920938463463374607431768211455", 2, "0");
    test(
        "340282366920938463463374607431768211455",
        4,
        "4637082845445446084002240540379704418304",
    );
    test("1000000", 3, "750");
    test("1000000", 5, "11057207850");
    test("999999", 3, "0");
}

#[test]
fn test_checked_sum_of_squares_count() {
    checked_sum_of_squares_count_helper::<u8>();
    checked_sum_of_squares_count_helper::<u16>();
    checked_sum_of_squares_count_helper::<u32>();
    checked_sum_of_squares_count_helper::<u64>();
    checked_sum_of_squares_count_helper::<usize>();
    checked_sum_of_squares_count_helper::<u128>();
}

// The numbers of squares tried for each n.
const KS: [u64; 11] = [0, 1, 2, 3, 4, 5, 6, 7, 8, 12, 24];

fn checked_sum_of_squares_count_properties_helper<
    T: CheckedSumOfSquaresCount<Output = T> + PrimitiveUnsigned,
>() {
    // For k = 3 and k = 5 the time taken grows with sqrt(n), and for k >= 6 with n, so n is kept
    // small, and smaller still for k >= 6.
    unsigned_gen_var_5::<T>().test_properties(|n| {
        let n_128: u128 = n.wrapping_into();
        for k in KS {
            if k >= 6 && n_128 >= 256 {
                continue;
            }
            let r = n.checked_sum_of_squares_count(k);
            // the same value computed in 128 bits
            let expected = n_128
                .checked_sum_of_squares_count(k)
                .and_then(|r| T::convertible_from(r).then(|| T::wrapping_from(r)));
            assert_eq!(r, expected);
            // sign changes pair up the representations of a positive n
            if let Some(r) = r
                && n != T::ZERO
            {
                assert!(r.even());
            }
        }
    });
}

#[test]
fn checked_sum_of_squares_count_properties() {
    checked_sum_of_squares_count_properties_helper::<u8>();
    checked_sum_of_squares_count_properties_helper::<u16>();
    checked_sum_of_squares_count_properties_helper::<u32>();
    checked_sum_of_squares_count_properties_helper::<u64>();
    checked_sum_of_squares_count_properties_helper::<usize>();
    checked_sum_of_squares_count_properties_helper::<u128>();

    // r_(a + b)(n) is the sum of r_a(i) r_b(n - i)
    for n in 0u64..100 {
        for (a, b) in [(1, 1), (1, 2), (2, 2), (3, 3), (2, 4), (4, 4), (5, 7), (12, 12)] {
            let sum: u128 = (0..=n)
                .map(|i| {
                    u128::from(i).checked_sum_of_squares_count(a).unwrap()
                        * u128::from(n - i).checked_sum_of_squares_count(b).unwrap()
                })
                .sum();
            assert_eq!(u128::from(n).checked_sum_of_squares_count(a + b), Some(sum));
        }
    }

    // compare with a direct count for small n and k = 1 and 2
    for n in 0u64..1000 {
        let s = i64::wrapping_from(n.floor_sqrt());
        let r_2 = (-s..=s)
            .flat_map(|x| (-s..=s).map(move |y| (x, y)))
            .filter(|&(x, y)| x * x + y * y == i64::wrapping_from(n))
            .count();
        let r_1 = (-s..=s).filter(|&x| x * x == i64::wrapping_from(n)).count();
        assert_eq!(
            n.checked_sum_of_squares_count(1),
            Some(u64::wrapping_from(r_1))
        );
        assert_eq!(
            n.checked_sum_of_squares_count(2),
            Some(u64::wrapping_from(r_2))
        );
    }
}
