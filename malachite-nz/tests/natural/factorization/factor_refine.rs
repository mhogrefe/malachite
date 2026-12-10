// Copyright © 2026 Mikhail Hogrefe
//
// This file is part of Malachite.
//
// Malachite is free software: you can redistribute it and/or modify it under the terms of the GNU
// Lesser General Public License (LGPL) as published by the Free Software Foundation; either version
// 3 of the License, or (at your option) any later version. See <https://www.gnu.org/licenses/>.

use core::str::FromStr;
use malachite_base::num::arithmetic::traits::{DivAssignRem, Pow};
use malachite_base::num::basic::traits::One;
use malachite_base::num::number_theory::traits::Gcd;
use malachite_nz::natural::Natural;
use malachite_nz::natural::factorization::factor::NaturalFactors;
use malachite_nz::natural::factorization::factor_refine::natural_factor_refine;
use malachite_nz::test_util::generators::natural_vec_gen;

#[test]
fn test_natural_factor_refine() {
    let test = |xs: &[(&str, u64)], out: Option<&[(&str, u64)]>| {
        let factors = NaturalFactors {
            factors: xs
                .iter()
                .map(|&(b, e)| (Natural::from_str(b).unwrap(), e))
                .collect(),
        };
        let refined = natural_factor_refine(&factors).map(|f| {
            f.factors
                .iter()
                .map(|(b, e)| (b.to_string(), *e))
                .collect::<Vec<_>>()
        });
        let out = out.map(|out| {
            out.iter()
                .map(|&(b, e)| (b.to_string(), e))
                .collect::<Vec<_>>()
        });
        assert_eq!(refined, out);
    };
    // - in natural_factor_refine
    test(&[], Some(&[]));
    // - zero product in natural_factor_refine
    test(&[("0", 1)], None);
    // - factor skipped in natural_factor_refine
    test(&[("0", 0)], Some(&[]));
    test(&[("1", 5)], Some(&[]));
    test(&[("0", 0), ("5", 1)], Some(&[("5", 1)]));
    test(&[("5", 1), ("0", 2)], None);
    // - d != 1 in pair_refine_unreduced
    // - m == 1 in is_one
    // - a neighbor is 1 in pair_refine_unreduced
    // - d == 1 in pair_refine_unreduced
    // - more factors in augment_refinement
    test(&[("12", 1), ("18", 2)], Some(&[("2", 4), ("3", 5)]));
    test(&[("6", 1), ("6", 1)], Some(&[("6", 2)]));
    test(&[("4", 1), ("6", 1)], Some(&[("2", 3), ("3", 1)]));
    test(&[("6", 1), ("35", 1)], Some(&[("6", 1), ("35", 1)]));
    test(
        &[("10", 1), ("15", 1), ("21", 1)],
        Some(&[("2", 1), ("3", 2), ("5", 2), ("7", 1)]),
    );
    test(
        &[("30", 2), ("42", 1), ("35", 3)],
        Some(&[("5", 5), ("6", 3), ("7", 4)]),
    );
    test(&[("2", 0), ("3", 1), ("1", 7)], Some(&[("3", 1)]));
    test(
        &[("18446744073709551616", 1), ("6", 1)],
        Some(&[("2", 65), ("3", 1)]),
    );
    test(
        &[("340282366920938463463374607431768211457", 1), ("18446744073709551617", 2)],
        Some(&[("18446744073709551617", 2), ("340282366920938463463374607431768211457", 1)]),
    );
    test(
        &[("36", 1), ("24", 1), ("54", 1), ("100", 1)],
        Some(&[("2", 8), ("3", 6), ("25", 1)]),
    );
}

// The product of the factors, with 0^0 = 1.
fn product(factors: &NaturalFactors) -> Natural {
    factors
        .factors
        .iter()
        .filter(|(_, e)| *e != 0)
        .map(|(b, e)| b.pow(*e))
        .product()
}

// A factorization built from xs, whose bases share factors: the bases are the products of
// neighboring elements, cyclically, and the exponents cycle through 0, 1, and 2.
fn factors_from_vec(xs: &[Natural]) -> NaturalFactors {
    let len = xs.len();
    NaturalFactors {
        factors: (0..len)
            .map(|i| (&xs[i] * &xs[(i + 1) % len], (i % 3) as u64))
            .collect(),
    }
}

#[test]
fn natural_factor_refine_properties() {
    natural_vec_gen().test_properties(|xs| {
        let factors = factors_from_vec(&xs);
        let refined = natural_factor_refine(&factors);
        let has_zero = factors.factors.iter().any(|(b, e)| *e != 0 && *b == 0u32);
        assert_eq!(refined.is_none(), has_zero);
        let Some(refined) = refined else {
            return;
        };
        assert_eq!(product(&refined), product(&factors));
        let bases: Vec<&Natural> = refined.factors.iter().map(|(b, _)| b).collect();
        for (i, b) in bases.iter().enumerate() {
            assert!(**b > 1u32);
            assert_ne!(refined.factors[i].1, 0);
            for c in &bases[i + 1..] {
                assert!(b < c);
                assert_eq!((*b).gcd(*c), 1u32);
            }
        }
        // each base of the input is a product of powers of the refined bases
        for (b, e) in &factors.factors {
            if *e == 0 {
                continue;
            }
            let mut b = b.clone();
            for c in &bases {
                loop {
                    let mut q = b.clone();
                    if q.div_assign_rem(*c) != 0u32 {
                        break;
                    }
                    b = q;
                }
            }
            assert_eq!(b, Natural::ONE);
        }
        assert_eq!(natural_factor_refine(&refined).unwrap(), refined);
    });
}
