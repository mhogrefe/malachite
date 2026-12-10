// Copyright © 2026 Mikhail Hogrefe
//
// This file is part of Malachite.
//
// Malachite is free software: you can redistribute it and/or modify it under the terms of the GNU
// Lesser General Public License (LGPL) as published by the Free Software Foundation; either version
// 3 of the License, or (at your option) any later version. See <https://www.gnu.org/licenses/>.

use crate::natural::factorization::factor_trial::{
    factor_pairs, factors_product, is_inline, verify_inline_factorization,
};
use core::str::FromStr;
use malachite_base::num::arithmetic::traits::Parity;
use malachite_base::num::basic::traits::Zero;
use malachite_base::num::conversion::traits::ExactFrom;
use malachite_base::num::factorization::traits::{IsPrime, Primes};
use malachite_base::num::modular::traits::DivisibleBy;
use malachite_nz::natural::Natural;
use malachite_nz::natural::factorization::factor_trial::natural_factor_trial_range;
use malachite_nz::test_util::generators::natural_gen_var_2;

#[test]
fn test_natural_factor_trial_range() {
    let test =
        |x: &str, start: usize, num_primes: usize, out: &[(&str, u64)], complete_out: bool| {
            let (factors, complete) =
                natural_factor_trial_range(&Natural::from_str(x).unwrap(), start, num_primes);
            let out: Vec<(String, u64)> = out.iter().map(|&(p, e)| (p.to_string(), e)).collect();
            assert_eq!(factor_pairs(&factors), out);
            assert_eq!(complete, complete_out);
        };
    // - in natural_factor_trial_range
    // - n inline in natural_factor_trial_range
    test("1", 0, 0, &[], true);
    test("12", 5, 0, &[("2", 2), ("3", 1)], true);
    // - start == 0 in natural_factor_trial_range
    // - in limbs_remove_2exp
    // - bits != 0 in limbs_remove_2exp
    // - shift_bits != 0 in limbs_remove_2exp
    // - n even in natural_factor_trial_range
    // - in limbs_factor_trial
    // - no prime found in limbs_factor_trial
    // - window finds no prime in natural_factor_trial_range
    // - x == 1 in natural_factor_trial_range
    test("4611686018427387904", 0, 0, &[("2", 62)], true);
    // - start != 0 in natural_factor_trial_range
    // - in limbs_divisible_by_odd_limb
    // - xs.len() == 1 in limbs_divisible_by_odd_limb
    // - trial_start == trial_stop in natural_factor_trial_range
    test("4611686018427387904", 1, 10, &[], false);
    test("3541774862152233910272", 0, 0, &[("2", 70)], false);
    // - prime found in limbs_factor_trial
    // - window finds prime in natural_factor_trial_range
    // - in remove_found_prime
    test(
        "3541774862152233910272",
        0,
        10,
        &[("2", 70), ("3", 1)],
        true,
    );
    // - xs.len() > 1 in limbs_divisible_by_odd_limb
    test("3541774862152233910272", 1, 10, &[("3", 1)], false);
    test("3541774862152233910272", 2, 10, &[], false);
    // - bits == 0 in limbs_remove_2exp
    // - high limb becomes 0 in remove_found_prime
    test("18446744073709551617", 0, 30000, &[("274177", 1)], false);
    test("717897987691852588770249", 0, 1, &[], false);
    // - p^2 divides in remove_found_prime
    // - p^3 divides in remove_found_prime
    // - p^k divides in remove_found_prime
    // - p divides after the p^k divisions in remove_found_prime
    test("717897987691852588770249", 0, 2, &[("3", 50)], true);
    test("717897987691852588770249", 2, 2, &[], false);
    test("5570730176784211237046058999", 0, 10, &[("3", 2)], false);
    test("212306716737442717145199804073", 0, 10, &[("7", 3)], false);
    test(
        "265252859812191058636308480000000",
        0,
        10,
        &[
            ("2", 26),
            ("3", 14),
            ("5", 7),
            ("7", 4),
            ("11", 2),
            ("13", 2),
            ("17", 1),
            ("19", 1),
            ("23", 1),
            ("29", 1),
        ],
        true,
    );
    test("7779834176888972337603546173159", 0, 1500, &[], false);
    test(
        "7779834176888972337603546173159",
        0,
        1501,
        &[("12569", 1)],
        false,
    );
    test(
        "7779834176888972337603546173159",
        1000,
        501,
        &[("12569", 1)],
        false,
    );
    test("7779834176888972337603546173159", 1501, 3000, &[], false);
    test(
        "38855170162658521774216853844010343",
        0,
        1000,
        &[("7919", 1)],
        false,
    );
    test(
        "38855170162658521774216853844010343",
        0,
        1001,
        &[("7919", 1), ("7927", 1)],
        false,
    );
    test(
        "38855170162658521774216853844010343",
        999,
        2,
        &[("7919", 1), ("7927", 1)],
        false,
    );
    test(
        "30605751221644063603537046129726862938858880417357699941677674125947653317671686746551529\
        142247757334993914788870172636886426390775900315422684292790697455984122547693027195460400\
        801221577625217685425596535690350678872526432189626429936520457644883038890975394348962543\
        605322598077652127082243763944912012867867536830571229368194364995646049816645022771650018\
        517654646934011222603472972406633325858350687015016979416885035375213755491028912640715715\
        483028228493795263658014523523315693648223343679925459409527682060806223281238738388081704\
        9600000000000000000000000000000000000000000000000000000000000000000000000000",
        0,
        100,
        &[
            ("2", 296),
            ("3", 148),
            ("5", 74),
            ("7", 48),
            ("11", 29),
            ("13", 24),
            ("17", 18),
            ("19", 15),
            ("23", 13),
            ("29", 10),
            ("31", 9),
            ("37", 8),
            ("41", 7),
            ("43", 6),
            ("47", 6),
            ("53", 5),
            ("59", 5),
            ("61", 4),
            ("67", 4),
            ("71", 4),
            ("73", 4),
            ("79", 3),
            ("83", 3),
            ("89", 3),
            ("97", 3),
            ("101", 2),
            ("103", 2),
            ("107", 2),
            ("109", 2),
            ("113", 2),
            ("127", 2),
            ("131", 2),
            ("137", 2),
            ("139", 2),
            ("149", 2),
            ("151", 1),
            ("157", 1),
            ("163", 1),
            ("167", 1),
            ("173", 1),
            ("179", 1),
            ("181", 1),
            ("191", 1),
            ("193", 1),
            ("197", 1),
            ("199", 1),
            ("211", 1),
            ("223", 1),
            ("227", 1),
            ("229", 1),
            ("233", 1),
            ("239", 1),
            ("241", 1),
            ("251", 1),
            ("257", 1),
            ("263", 1),
            ("269", 1),
            ("271", 1),
            ("277", 1),
            ("281", 1),
            ("283", 1),
            ("293", 1),
        ],
        true,
    );
    #[cfg(not(feature = "32_bit_limbs"))]
    {
        test(
            "4611686018427387903",
            0,
            0,
            &[("3", 1), ("715827883", 1), ("2147483647", 1)],
            true,
        );
    }
    #[cfg(feature = "32_bit_limbs")]
    {
        test("4611686018427387903", 0, 0, &[], false);
    }
}

#[test]
#[should_panic]
fn natural_factor_trial_range_fail() {
    natural_factor_trial_range(&Natural::ZERO, 0, 10);
}

#[test]
fn natural_factor_trial_range_properties() {
    let primes: Vec<u64> = u64::primes().take(5100).collect();
    natural_gen_var_2().test_properties(|n| {
        for (start, num_primes) in [(0, 0), (0, 1), (0, 100), (1, 1000), (5, 3000), (100, 5000)] {
            let (factors, complete) = natural_factor_trial_range(&n, start, num_primes);
            if is_inline(&n) {
                assert!(complete);
                verify_inline_factorization(&n, &factors);
                continue;
            }
            let product = factors_product(&factors);
            assert!((&n).divisible_by(&product));
            let cofactor = &n / product;
            assert_eq!(complete, cofactor == 1u32);
            // 2 is removed separately, when start is 0
            let first = start.max(1);
            let tried = &primes[first..(start + num_primes).max(first)];
            for pair in factors.factors.windows(2) {
                assert!(pair[0].0 < pair[1].0);
            }
            for (p, e) in &factors.factors {
                assert_ne!(*e, 0);
                assert!(p.is_prime());
                if *p == 2u32 {
                    assert_eq!(start, 0);
                } else {
                    assert!(tried.contains(&u64::exact_from(p)));
                }
            }
            if start == 0 {
                assert!(cofactor.odd());
            }
            for &p in tried {
                assert!(!(&cofactor).divisible_by(Natural::from(p)));
            }
        }
    });
}
