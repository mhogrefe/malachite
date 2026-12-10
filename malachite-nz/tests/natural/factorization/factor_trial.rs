// Copyright © 2026 Mikhail Hogrefe
//
// This file is part of Malachite.
//
// Malachite is free software: you can redistribute it and/or modify it under the terms of the GNU
// Lesser General Public License (LGPL) as published by the Free Software Foundation; either version
// 3 of the License, or (at your option) any later version. See <https://www.gnu.org/licenses/>.

use core::str::FromStr;
use malachite_base::num::arithmetic::traits::{Parity, Pow};
use malachite_base::num::basic::integers::PrimitiveInt;
use malachite_base::num::basic::traits::{One, Zero};
use malachite_base::num::conversion::traits::{ExactFrom, WrappingFrom};
use malachite_base::num::factorization::traits::{Factor, IsPrime, Primes};
use malachite_base::num::logic::traits::SignificantBits;
use malachite_base::num::modular::traits::DivisibleBy;
use malachite_base::test_util::generators::unsigned_vec_gen_var_1;
use malachite_nz::natural::Natural;
use malachite_nz::natural::factorization::factor::FactorList;
use malachite_nz::natural::factorization::factor_trial::{
    limbs_factor_trial, limbs_factor_trial_tree, limbs_remove_2exp, natural_factor_trial,
};
use malachite_nz::platform::Limb;
use malachite_nz::test_util::generators::natural_gen_var_2;

pub(crate) fn factor_pairs(factors: &FactorList) -> Vec<(String, u64)> {
    factors
        .factors
        .iter()
        .map(|(p, e)| (p.to_string(), *e))
        .collect()
}

// The product of the factors raised to their exponents.
pub(crate) fn factors_product(factors: &FactorList) -> Natural {
    factors.factors.iter().map(|(p, e)| p.pow(*e)).product()
}

// For `n` that FLINT holds inline, checks that `factors` is the prime factorization of `n`, in some
// order.
pub(crate) fn verify_inline_factorization(n: &Natural, factors: &FactorList) {
    let mut sorted = factors.factors.clone();
    sorted.sort_unstable();
    let expected: Vec<(Natural, u64)> = Limb::exact_from(n)
        .factor()
        .into_iter()
        .map(|(p, e)| (Natural::from(p), u64::from(e)))
        .collect();
    assert_eq!(sorted, expected);
}

// Whether FLINT holds `n` inline in an fmpz.
pub(crate) fn is_inline(n: &Natural) -> bool {
    n.significant_bits() <= Limb::WIDTH - 2
}

// The number of primes the trial division tree tries when asked for the first `num_primes`: it
// tests the primes in groups of `Limb::WIDTH / 16`.
fn tree_primes_tried(num_primes: usize) -> usize {
    num_primes.next_multiple_of(usize::wrapping_from(Limb::WIDTH >> 4))
}

#[test]
fn test_limbs_remove_2exp() {
    let test = |x: &str, bits_out: u64, out: &str| {
        let mut xs = Natural::from_str(x).unwrap().to_limbs_asc();
        let bits = limbs_remove_2exp(&mut xs);
        assert_eq!(bits, bits_out);
        assert_eq!(Natural::from_owned_limbs_asc(xs).to_string(), out);
    };
    // - in limbs_remove_2exp
    // - bits == 0 in limbs_remove_2exp
    test("1", 0, "1");
    // - bits != 0 in limbs_remove_2exp
    // - shift_bits != 0 in limbs_remove_2exp
    test("2", 1, "1");
    test("12", 2, "3");
    // - shift_bits == 0 in limbs_remove_2exp
    test("18446744073709551616", 64, "1");
    test("340282366920938463463374607431768211456", 128, "1");
    test("3541774862152233910272", 70, "3");
    test("36893488147419103232", 65, "1");
    test("18446744073709551617", 0, "18446744073709551617");
    test("4294967296", 32, "1");
    // - high limb becomes 0 in limbs_remove_2exp
    test("18446744073709551618", 1, "9223372036854775809");
    test("12884901888", 32, "3");
}

#[test]
fn limbs_remove_2exp_properties() {
    unsigned_vec_gen_var_1::<Limb>().test_properties(|xs| {
        let x = Natural::from_limbs_asc(&xs);
        let mut ys = xs.clone();
        let bits = limbs_remove_2exp(&mut ys);
        assert_ne!(*ys.last().unwrap(), 0);
        assert_eq!(Some(bits), x.trailing_zeros());
        let y = Natural::from_owned_limbs_asc(ys);
        assert!(y.odd());
        assert_eq!(y << bits, x);
    });
}

#[test]
fn test_limbs_factor_trial() {
    let test = |x: &str, start: usize, stop: usize, out: Option<(usize, u64)>| {
        let xs = Natural::from_str(x).unwrap().to_limbs_asc();
        assert_eq!(limbs_factor_trial(&xs, start, stop), out);
    };
    // - in limbs_factor_trial
    // - no prime found in limbs_factor_trial
    test("1", 1, 1, None);
    // - i < table_stop in limbs_factor_trial
    // - let [x] = xs in limbs_factor_trial
    test("1", 1, 100, None);
    // - prime in a table group found in limbs_factor_trial
    test("3", 1, 100, Some((1, 3)));
    test("15", 2, 100, Some((2, 5)));
    test("15", 3, 100, None);
    // - xs.len() > 1 in limbs_factor_trial
    test("7779834176888972337603546173159", 1, 1000, None);
    test(
        "7779834176888972337603546173159",
        1000,
        2000,
        Some((1500, 12569)),
    );
    test("7779834176888972337603546173159", 1501, 2000, None);
    test("18446744073709551617", 1, 3000, None);
    // - i < stop after the table in limbs_factor_trial
    // - prime after the table found in limbs_factor_trial
    test("18446744073709551617", 1, 30000, Some((23973, 274177)));
    test("18446744073709551617", 23974, 30000, None);
}

#[test]
fn limbs_factor_trial_properties() {
    let primes: Vec<u64> = u64::primes().take(7001).collect();
    natural_gen_var_2().test_properties(|n| {
        let x = (n << 1u32) | Natural::ONE;
        let xs = x.to_limbs_asc();
        for (start, stop) in [(1, 1), (1, 10), (5, 100), (100, 1000), (6530, 6560), (6600, 7000)] {
            let out = limbs_factor_trial(&xs, start, stop);
            let expected = (start..stop)
                .find(|&i| (&x).divisible_by(Natural::from(primes[i])))
                .map(|i| (i, primes[i]));
            assert_eq!(out, expected);
        }
    });
}

#[test]
fn test_limbs_factor_trial_tree() {
    let test = |x: &str, num_primes: usize, count_out: usize, out: &[usize]| {
        let xs = Natural::from_str(x).unwrap().to_limbs_asc();
        let mut factors = Vec::new();
        let count = limbs_factor_trial_tree(&mut factors, &xs, num_primes);
        assert_eq!(count, count_out);
        assert_eq!(factors, out);
    };
    // - in limbs_factor_trial_tree
    // - in trial_tree
    // - g == 1 in limbs_factor_trial_tree
    test("1", 0, 0, &[]);
    test("1", 3512, 0, &[]);
    // - num_leaves == 0 in limbs_factor_trial_tree
    test("15", 0, 0, &[]);
    // - descend in limbs_factor_trial_tree
    // - in trial_tree_descend
    // - g_child != 1 in trial_tree_descend
    // - level == 0 in trial_tree_descend
    // - in limbs_divisible_by_odd_limb
    // - xs.len() == 1 in limbs_divisible_by_odd_limb
    // - leaf prime divides in trial_tree_descend
    // - g_child == 1 in trial_tree_descend
    test("15", 3512, 2, &[1, 2]);
    test("618970019642690137449562111", 3512, 0, &[]);
    // - xs.len() > 1 in limbs_divisible_by_odd_limb
    test("5570730176784211237046058999", 3512, 1, &[1]);
    test("9284550294640352061743431665", 3512, 2, &[1, 2]);
    // - child beyond num_leaves in trial_tree_descend
    test("7779834176888972337603546173159", 1500, 0, &[]);
    test("7779834176888972337603546173159", 1501, 1, &[1500]);
    test("7779834176888972337603546173159", 3512, 1, &[1500]);
    test("20270649173278459311335709573139", 3511, 1, &[3511]);
    test("20270649173278459311335709573139", 3512, 1, &[3511]);
    test("20284266513710598494359599939581", 3512, 0, &[]);
    test("717897987691852588770249", 3512, 1, &[1]);
    test("18446744073709551617", 3512, 0, &[]);
    test("38855170162658521774216853844010343", 3512, 2, &[999, 1000]);
    #[cfg(not(feature = "32_bit_limbs"))]
    {
        test("15", 1, 2, &[1, 2]);
        test("9284550294640352061743431665", 1, 2, &[1, 2]);
    }
    #[cfg(feature = "32_bit_limbs")]
    {
        test("15", 1, 1, &[1]);
        test("9284550294640352061743431665", 1, 1, &[1]);
    }
}

#[test]
fn limbs_factor_trial_tree_properties() {
    let primes: Vec<u64> = u64::primes().take(3512).collect();
    natural_gen_var_2().test_properties(|n| {
        let x = (n << 1u32) | Natural::ONE;
        let xs = x.to_limbs_asc();
        for num_primes in [0, 1, 3, 10, 100, 3512] {
            // factors already in the list are kept
            let mut factors = vec![usize::MAX];
            let count = limbs_factor_trial_tree(&mut factors, &xs, num_primes);
            assert_eq!(count, factors.len() - 1);
            let expected: Vec<usize> = (0..tree_primes_tried(num_primes))
                .filter(|&i| (&x).divisible_by(Natural::from(primes[i])))
                .collect();
            assert_eq!(factors[1..], expected);
        }
    });
}

#[test]
fn test_natural_factor_trial() {
    let test = |x: &str, num_primes: usize, out: &[(&str, u64)], complete_out: bool| {
        let (factors, complete) = natural_factor_trial(&Natural::from_str(x).unwrap(), num_primes);
        let out: Vec<(String, u64)> = out.iter().map(|&(p, e)| (p.to_string(), e)).collect();
        assert_eq!(factor_pairs(&factors), out);
        assert_eq!(complete, complete_out);
    };
    // - in natural_factor_trial
    // - n inline in natural_factor_trial
    test("1", 0, &[], true);
    test("1", 3512, &[], true);
    test("12", 0, &[("2", 2), ("3", 1)], true);
    // - in limbs_remove_2exp
    // - bits != 0 in limbs_remove_2exp
    // - shift_bits != 0 in limbs_remove_2exp
    // - n even in natural_factor_trial
    // - in limbs_factor_trial_tree
    // - in trial_tree
    // - g == 1 in limbs_factor_trial_tree
    // - no cofactor in natural_factor_trial
    test("4611686018427387904", 0, &[("2", 62)], true);
    test("4611686018427387904", 3512, &[("2", 62)], true);
    // - bits == 0 in limbs_remove_2exp
    // - cofactor in natural_factor_trial
    test(
        "18446744073709551617",
        3512,
        &[("18446744073709551617", 1)],
        false,
    );
    // - descend in limbs_factor_trial_tree
    // - in trial_tree_descend
    // - g_child != 1 in trial_tree_descend
    // - level == 0 in trial_tree_descend
    // - in limbs_divisible_by_odd_limb
    // - xs.len() > 1 in limbs_divisible_by_odd_limb
    // - leaf prime divides in trial_tree_descend
    // - g_child == 1 in trial_tree_descend
    // - tree finds primes in natural_factor_trial
    // - in remove_found_prime
    // - p^2 divides in remove_found_prime
    // - p^3 divides in remove_found_prime
    // - p^k divides in remove_found_prime
    // - p divides after the p^k divisions in remove_found_prime
    test("717897987691852588770249", 3512, &[("3", 50)], true);
    // - divisions == 4 in remove_found_prime
    test(
        "84731721481811352692368231699849843534022374737746596795456228138204232653667586890619285\
        547903175428062767992742533929343618324845613304056433925447688359029808518388111",
        3512,
        &[("3", 300), ("618970019642690137449562111", 1)],
        false,
    );
    test(
        "5570730176784211237046058999",
        3512,
        &[("3", 2), ("618970019642690137449562111", 1)],
        false,
    );
    test(
        "212306716737442717145199804073",
        3512,
        &[("7", 3), ("618970019642690137449562111", 1)],
        false,
    );
    // - xs.len() == 1 in limbs_divisible_by_odd_limb
    test(
        "265252859812191058636308480000000",
        3512,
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
    // - num_leaves == 0 in limbs_factor_trial_tree
    test(
        "9284550294640352061743431665",
        0,
        &[("9284550294640352061743431665", 1)],
        false,
    );
    // - child beyond num_leaves in trial_tree_descend
    test(
        "7779834176888972337603546173159",
        1500,
        &[("7779834176888972337603546173159", 1)],
        false,
    );
    test(
        "7779834176888972337603546173159",
        1501,
        &[("12569", 1), ("618970019642690137449562111", 1)],
        false,
    );
    test(
        "20270649173278459311335709573139",
        3512,
        &[("32749", 1), ("618970019642690137449562111", 1)],
        false,
    );
    test(
        "20284266513710598494359599939581",
        3512,
        &[("20284266513710598494359599939581", 1)],
        false,
    );
    test("3541774862152233910272", 0, &[("2", 70), ("3", 1)], false);
    test("3541774862152233910272", 3512, &[("2", 70), ("3", 1)], true);
    test(
        "38855170162658521774216853844010343",
        3512,
        &[("7919", 1), ("7927", 1), ("618970019642690137449562111", 1)],
        false,
    );
    #[cfg(not(feature = "32_bit_limbs"))]
    {
        test(
            "4611686018427387903",
            0,
            &[("3", 1), ("715827883", 1), ("2147483647", 1)],
            true,
        );
        test(
            "9284550294640352061743431665",
            1,
            &[("3", 1), ("5", 1), ("618970019642690137449562111", 1)],
            false,
        );
    }
    #[cfg(feature = "32_bit_limbs")]
    {
        test(
            "4611686018427387903",
            0,
            &[("4611686018427387903", 1)],
            false,
        );
        test(
            "9284550294640352061743431665",
            1,
            &[("3", 1), ("3094850098213450687247810555", 1)],
            false,
        );
    }
}

#[test]
#[should_panic]
fn natural_factor_trial_fail_1() {
    natural_factor_trial(&Natural::ZERO, 10);
}

#[test]
#[should_panic]
fn natural_factor_trial_fail_2() {
    natural_factor_trial(&Natural::from(10u32), 3513);
}

#[test]
fn natural_factor_trial_properties() {
    let primes: Vec<u64> = u64::primes().take(3512).collect();
    natural_gen_var_2().test_properties(|n| {
        for num_primes in [0, 1, 10, 100, 3512] {
            let (factors, complete) = natural_factor_trial(&n, num_primes);
            assert_eq!(factors_product(&factors), n);
            if is_inline(&n) {
                assert!(complete);
                verify_inline_factorization(&n, &factors);
                continue;
            }
            let tried = &primes[..tree_primes_tried(num_primes)];
            let (found, cofactor) = if complete {
                (&factors.factors[..], None)
            } else {
                let ((cofactor, e), found) = factors.factors.split_last().unwrap();
                assert_eq!(*e, 1);
                (found, Some(cofactor))
            };
            for pair in found.windows(2) {
                assert!(pair[0].0 < pair[1].0);
            }
            for (p, e) in found {
                assert_ne!(*e, 0);
                assert!(p.is_prime());
                assert!(*p == 2u32 || tried.contains(&u64::exact_from(p)));
            }
            if let Some(cofactor) = cofactor {
                assert!(*cofactor > 1u32);
                assert!(cofactor.odd());
                for &p in tried {
                    assert!(!cofactor.divisible_by(Natural::from(p)));
                }
            }
        }
    });
}
