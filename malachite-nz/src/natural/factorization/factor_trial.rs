// Copyright © 2026 Mikhail Hogrefe
//
// Uses code adopted from the FLINT Library.
//
//      Copyright © 2010 Fredrik Johansson
//
//      Copyright © 2020 William Hart
//
// This file is part of Malachite.
//
// Malachite is free software: you can redistribute it and/or modify it under the terms of the GNU
// Lesser General Public License (LGPL) as published by the Free Software Foundation; either version
// 3 of the License, or (at your option) any later version. See <https://www.gnu.org/licenses/>.

use crate::natural::Natural;
use crate::natural::arithmetic::div_exact::limbs_div_exact_limb_in_place;
use crate::natural::arithmetic::shr::limbs_slice_shr_in_place;
use crate::natural::factorization::factor::{FactorList, factor_limb, fits_in_fmpz_coefficient};
use crate::natural::factorization::remove_power::limbs_remove;
use crate::natural::logic::trailing_zeros::limbs_trailing_zeros;
use crate::natural::modular::divisible_by::limbs_divisible_by_limb;
use crate::natural::modular::mod_op::limbs_mod_limb;
use crate::platform::{DoubleLimb, Limb};
use alloc::vec::Vec;
use core::cmp::min;
use malachite_base::num::basic::integers::PrimitiveInt;
use malachite_base::num::basic::traits::Two;
use malachite_base::num::conversion::traits::{ExactFrom, WrappingFrom};
#[cfg(feature = "32_bit_limbs")]
use malachite_base::num::factorization::factor::TRIAL_INVERSES_32 as TRIAL_INVERSES;
#[cfg(not(feature = "32_bit_limbs"))]
use malachite_base::num::factorization::factor::TRIAL_INVERSES_64 as TRIAL_INVERSES;
use malachite_base::num::factorization::factor::TRIAL_PRIMES;
use malachite_base::num::factorization::traits::Primes;
use malachite_base::num::modular::traits::DivisibleBy;
use malachite_base::num::number_theory::traits::Gcd;

// Whether the nonzero `xs` is divisible by the odd `d`; unlike `limbs_divisible_by_limb`, `xs` may
// have a single limb.
//
// This is flint_mpn_divisible_1_odd from mpn_extras.h, FLINT 3.7.0-dev.
fn limbs_divisible_by_odd_limb(xs: &[Limb], d: Limb) -> bool {
    if let [x] = xs {
        x.divisible_by(d)
    } else {
        limbs_divisible_by_limb(xs, d)
    }
}

// Removes the factors of 2 from the nonzero value `xs`, returning their number. The result is
// normalized: `xs` is truncated to drop its zero high limbs.
//
// This is flint_mpn_remove_2exp from mpn_extras/remove_2exp.c, FLINT 3.7.0-dev.
crate_test_fn! {limbs_remove_2exp(xs: &mut Vec<Limb>) -> u64 {
    let bits = limbs_trailing_zeros(xs);
    if bits == 0 {
        return 0;
    }
    let shift_limbs = usize::exact_from(bits >> Limb::LOG_WIDTH);
    let shift_bits = bits & Limb::WIDTH_MASK;
    xs.drain(..shift_limbs);
    if shift_bits != 0 {
        limbs_slice_shr_in_place(xs, shift_bits);
        if *xs.last().unwrap() == 0 {
            xs.pop();
        }
    }
    bits
}}

// The number of primes less than 2^16 whose product always fits in a limb. `limbs_factor_trial`
// takes one remainder for each group of this many primes, and the leaves of the trial division tree
// are products of this many primes.
const SMALL_PRIMES_PER_LIMB: usize = (Limb::WIDTH >> 4) as usize;

// Finds the first prime, among the primes with indices in [start, stop) in the sequence of primes
// (2 has index 0), that divides `xs`, returning its index and the prime. `start` must be positive,
// and `xs` odd and nonzero.
//
// The primes less than 2^16 are taken from a table, in groups of `SMALL_PRIMES_PER_LIMB`: the
// remainder of `xs` modulo the product of a group is computed, and then that remainder is tested
// for divisibility by each prime of the group with a precomputed inverse. Larger primes are
// generated and tested one at a time.
//
// This is flint_mpn_factor_trial from mpn_extras/factor_trial.c, FLINT 3.7.0-dev, which tests the
// primes one at a time.
crate_test_fn! {limbs_factor_trial(xs: &[Limb], start: usize, stop: usize) -> Option<(usize, u64)> {
    let table_stop = min(stop, TRIAL_PRIMES.len());
    let mut i = start;
    while i < table_stop {
        let end = min(i + SMALL_PRIMES_PER_LIMB, table_stop);
        let group = &TRIAL_PRIMES[i..end];
        let product: Limb = group.iter().map(|&p| Limb::from(p)).product();
        let r = if let [x] = xs {
            x % product
        } else {
            limbs_mod_limb::<DoubleLimb, Limb>(xs, product)
        };
        for (j, (&p, &(inverse, limit))) in group.iter().zip(&TRIAL_INVERSES[i..end]).enumerate() {
            // r is divisible by the odd p exactly when r times the inverse of p, modulo
            // 2^Limb::WIDTH, is at most floor((2^Limb::WIDTH - 1) / p)
            if r.wrapping_mul(inverse) <= limit {
                return Some((i + j, u64::from(p)));
            }
        }
        i = end;
    }
    if i < stop {
        for (j, p) in u64::primes().skip(i).take(stop - i).enumerate() {
            if limbs_divisible_by_odd_limb(xs, Limb::exact_from(p)) {
                return Some((i + j, p));
            }
        }
    }
    None
}}

// The number of primes covered by the trial division tree: the primes less than 2^15.
pub(crate) const TRIAL_TREE_PRIMES: usize = 3512;

// The number of levels in the tree.
const TRIAL_TREE_LEVELS: usize = 13 - (Limb::WIDTH >> 5) as usize;

// The first `TRIAL_TREE_PRIMES` primes, and a product tree of them. Level 0 of the tree holds the
// products of groups of `SMALL_PRIMES_PER_LIMB` consecutive primes (the leaves), and each later
// level the products of pairs of entries of the level below (an unpaired last entry is carried up
// unchanged).
//
// FLINT stores each level as an array of fixed-size limb blocks, computed once and cached; here the
// entries are `Natural`s, and the tree is built once per thread and cached when the `std` feature
// is enabled, and built on each use otherwise.
struct TrialTree {
    primes: Vec<u64>,
    levels: Vec<Vec<Natural>>,
}

impl TrialTree {
    fn new() -> Self {
        let primes: Vec<u64> = u64::primes().take(TRIAL_TREE_PRIMES).collect();
        let mut levels = Vec::with_capacity(TRIAL_TREE_LEVELS);
        levels.push(
            primes
                .chunks(SMALL_PRIMES_PER_LIMB)
                // the primes are less than 2^15, so a leaf's product fits in a limb
                .map(|chunk| {
                    Natural::from(
                        chunk
                            .iter()
                            .map(|&p| Limb::wrapping_from(p))
                            .product::<Limb>(),
                    )
                })
                .collect::<Vec<Natural>>(),
        );
        for m in 0..TRIAL_TREE_LEVELS - 1 {
            let next = levels[m]
                .chunks(2)
                .map(|pair| match pair {
                    [a, b] => a * b,
                    [a] => a.clone(),
                    _ => unreachable!(),
                })
                .collect::<Vec<Natural>>();
            levels.push(next);
        }
        Self { primes, levels }
    }

    // Appends to `factors` the indices, in increasing order, of the primes among the first
    // `num_primes` (rounded up to a multiple of `SMALL_PRIMES_PER_LIMB`) that divide `xs`, and
    // returns their number. Requires `num_primes <= TRIAL_TREE_PRIMES`, and `xs` odd and nonzero.
    fn factor(&self, factors: &mut Vec<usize>, xs: &[Limb], num_primes: usize) -> usize {
        assert!(num_primes <= TRIAL_TREE_PRIMES);
        // the top level used: the one whose first entry covers the first num_primes primes
        let m = usize::wrapping_from(
            (usize::BITS - num_primes.leading_zeros())
                .saturating_sub(const { (Limb::WIDTH >> 5) as u32 }),
        );
        let x = Natural::from_limbs_asc(xs);
        let g = x.gcd(&self.levels[m][0]);
        if g == 1u32 {
            return 0;
        }
        let num_leaves = num_primes.div_ceil(SMALL_PRIMES_PER_LIMB);
        if num_leaves == 0 {
            return 0;
        }
        let start = factors.len();
        TrialTreeSearch {
            tree: self,
            xs,
            num_leaves,
        }
        .descend(factors, m, 0, &g);
        factors.len() - start
    }
}

#[cfg(feature = "std")]
std::thread_local! {
    static TRIAL_TREE: TrialTree = TrialTree::new();
}

// Calls `f` with the trial division tree: with the `std` feature, this thread's cached tree, and
// otherwise a newly built one.
fn with_trial_tree<T>(f: impl FnOnce(&TrialTree) -> T) -> T {
    #[cfg(feature = "std")]
    {
        let mut f = Some(f);
        // `try_with` fails only while the thread is being torn down; then a new tree is built.
        if let Ok(out) = TRIAL_TREE.try_with(|tree| f.take().unwrap()(tree)) {
            return out;
        }
        f.unwrap()(&TrialTree::new())
    }
    #[cfg(not(feature = "std"))]
    {
        f(&TrialTree::new())
    }
}

// A search of a `TrialTree` for the primes in its first `num_leaves` leaves that divide `xs`.
struct TrialTreeSearch<'a> {
    tree: &'a TrialTree,
    xs: &'a [Limb],
    num_leaves: usize,
}

impl TrialTreeSearch<'_> {
    // Appends to `factors` the index of every prime below entry `entry` of level `level` that
    // divides `xs`, given g = gcd(`xs`, that entry) != 1. Subtrees whose entry is coprime to `xs`
    // are skipped.
    fn descend(&self, factors: &mut Vec<usize>, level: usize, entry: usize, g: &Natural) {
        if level == 0 {
            // check divisibility by the primes of this leaf
            for (j, &p) in self
                .tree
                .primes
                .iter()
                .enumerate()
                .skip(entry * SMALL_PRIMES_PER_LIMB)
                .take(SMALL_PRIMES_PER_LIMB)
            {
                if limbs_divisible_by_odd_limb(self.xs, Limb::wrapping_from(p)) {
                    factors.push(j);
                }
            }
            return;
        }
        for child in [entry << 1, (entry << 1) + 1] {
            // Only the leaves for the first num_primes primes are visited. This also stops before a
            // missing child (the right child of an unpaired entry that was carried up), since level
            // - 1 has ceil(l / 2^(level - 1)) entries, where l >= num_leaves is the number of
            // leaves.
            if child << (level - 1) >= self.num_leaves {
                break;
            }
            let g_child = g.gcd(&self.tree.levels[level - 1][child]);
            if g_child != 1u32 {
                self.descend(factors, level - 1, child, &g_child);
            }
        }
    }
}

// Appends to `factors` the indices, in increasing order, of the primes among the first `num_primes`
// (rounded up to a multiple of `SMALL_PRIMES_PER_LIMB`) that divide `xs`, and returns their number.
// Requires `num_primes <= TRIAL_TREE_PRIMES`, and `xs` odd and nonzero.
//
// The gcd of `xs` with the product of the first primes is taken, and then, going down a product
// tree, with the products of ever smaller groups of them; a group whose gcd is 1 is skipped, and
// the primes of the remaining groups at the bottom are tested individually.
//
// This is flint_mpn_factor_trial_tree from mpn_extras/factor_trial_tree.c, FLINT 3.7.0-dev, as a
// recursive descent. FLINT walks the bottom level in order, recomputing the gcds along the path
// from the top only where the path changes; since each entry divides the one above it, the gcd at
// each entry is the gcd of `xs` with that entry, which is computed here directly from the gcd one
// level up.
crate_test_fn! {limbs_factor_trial_tree(
    factors: &mut Vec<usize>,
    xs: &[Limb],
    num_primes: usize,
) -> usize {
    with_trial_tree(|tree| tree.factor(factors, xs, num_primes))
}}

// Divides the odd prime `p`, which divides `xs`, out of `xs` as many times as it divides it, and
// returns the number of times. `xs` stays normalized.
//
// This is the code that removes a prime found by trial division in fmpz_factor_trial (and
// fmpz_factor_trial_range and fmpz_factor) from fmpz_factor/factor_trial.c, FLINT 3.7.0-dev: p is
// divided out once or twice directly, and from the third time on by
// flint_mpn_remove_power_ascending. Here the higher powers are removed by in-place divisions by
// p^k, the largest power of p that fits in a limb, at most four times, and then by p; only if p^k
// still divides after four divisions is the rest removed by `limbs_remove`, which computes the same
// as FLINT's function.
pub(crate) fn remove_found_prime(xs: &mut Vec<Limb>, p: Limb) -> u64 {
    let normalize = |xs: &mut Vec<Limb>| {
        if *xs.last().unwrap() == 0 {
            xs.pop();
        }
    };
    let mut exp = 1;
    limbs_div_exact_limb_in_place(xs, p);
    normalize(xs);
    // check if p^2 divides n
    if limbs_divisible_by_odd_limb(xs, p) {
        limbs_div_exact_limb_in_place(xs, p);
        normalize(xs);
        exp = 2;
    }
    // if we're up to cubes, then maybe there are higher powers
    if exp == 2 && limbs_divisible_by_odd_limb(xs, p) {
        limbs_div_exact_limb_in_place(xs, p);
        normalize(xs);
        exp = 3;
        // Divide in place by the largest power of p that fits in a limb, a few times, and then by
        // p; only for higher powers is `limbs_remove` used, whose allocations would dominate here.
        let mut pk = p;
        let mut k = 1;
        while let Some(q) = pk.checked_mul(p) {
            pk = q;
            k += 1;
        }
        let mut divisions = 0;
        while divisions < 4 && limbs_divisible_by_odd_limb(xs, pk) {
            limbs_div_exact_limb_in_place(xs, pk);
            normalize(xs);
            exp += k;
            divisions += 1;
        }
        if divisions == 4 {
            let mut quotient = Vec::new();
            let higher = limbs_remove(&mut quotient, xs, &[p], usize::MAX);
            if higher != 0 {
                *xs = quotient;
            }
            exp += u64::exact_from(higher);
        } else {
            while limbs_divisible_by_odd_limb(xs, p) {
                limbs_div_exact_limb_in_place(xs, p);
                normalize(xs);
                exp += 1;
            }
        }
    }
    exp
}

// Divides the odd, nonzero `xs` by every prime among the first `num_primes` (rounded up to a
// multiple of `SMALL_PRIMES_PER_LIMB`) that divides it, as many times as it divides it, appending
// the primes, in increasing order, with their exponents to `factors`. `xs` stays normalized.
// Requires `num_primes <= TRIAL_TREE_PRIMES`.
//
// This is the trial division step of fmpz_factor_trial from fmpz_factor/factor_trial.c and of
// _fmpz_factor_smooth from fmpz_factor/factor_smooth.c, FLINT 3.7.0-dev.
pub(crate) fn remove_trial_tree_primes(
    factors: &mut FactorList,
    xs: &mut Vec<Limb>,
    num_primes: usize,
) {
    let found: Vec<u64> = with_trial_tree(|tree| {
        let mut idx = Vec::new();
        tree.factor(&mut idx, xs, num_primes);
        idx.into_iter()
            .map(|i| {
                // xs is odd, so 2, the prime with index 0, is never found
                debug_assert_ne!(i, 0);
                tree.primes[i]
            })
            .collect()
    });
    for p in found {
        let exp = remove_found_prime(xs, Limb::exact_from(p));
        factors.append(Natural::from(p), exp);
    }
}

// Factors `n` by trial division by the first `num_primes` primes, returning the factors found and
// whether the factorization is complete; factors of 2 are removed whatever `num_primes` is. If the
// factorization is not complete, the last factor is the remaining cofactor, with exponent 1, and it
// has no prime factors among the primes tried. Values that FLINT holds inline (less than 2^62 with
// 64-bit limbs, and 2^30 with 32-bit limbs) are factored completely.
//
// Requires `n` nonzero and `num_primes <= TRIAL_TREE_PRIMES`.
//
// This is fmpz_factor_trial from fmpz_factor/factor_trial.c, FLINT 3.7.0-dev, for positive `n`.
crate_test_fn! {natural_factor_trial(n: &Natural, num_primes: usize) -> (FactorList, bool) {
    assert!(num_primes <= TRIAL_TREE_PRIMES, "Number of primes must be in 0..3512");
    assert_ne!(*n, 0u32);
    if fits_in_fmpz_coefficient(n) {
        return (factor_limb(Limb::exact_from(n)), true);
    }
    let mut factors = FactorList::default();
    let mut xs = n.to_limbs_asc();
    // factor out powers of two
    let exp = limbs_remove_2exp(&mut xs);
    if exp != 0 {
        factors.append(Natural::TWO, exp);
    }
    remove_trial_tree_primes(&mut factors, &mut xs, num_primes);
    // any factor left?
    if xs == [1] {
        (factors, true)
    } else {
        factors.append(Natural::from_owned_limbs_asc(xs), 1);
        (factors, false)
    }
}}

// Factors `n` by trial division by the `num_primes` primes starting with the one with index `start`
// (2 has index 0), returning the factors found and whether the factorization is complete. Unlike
// `natural_factor_trial`, the remaining cofactor is not included. Values that FLINT holds inline
// (less than 2^62 with 64-bit limbs, and 2^30 with 32-bit limbs) are factored completely.
//
// The primes are tried in windows of 1000, and while a window yields a prime, the next window
// starts right after it.
//
// Requires `n` nonzero.
//
// This is fmpz_factor_trial_range from fmpz_factor/factor_trial_range.c, FLINT 3.7.0-dev, for
// positive `n`.
crate_test_fn! {natural_factor_trial_range(
    n: &Natural,
    start: usize,
    num_primes: usize,
) -> (FactorList, bool) {
    assert_ne!(*n, 0u32);
    if fits_in_fmpz_coefficient(n) {
        return (factor_limb(Limb::exact_from(n)), true);
    }
    let mut factors = FactorList::default();
    let mut xs = n.to_limbs_asc();
    // factor out powers of two
    if start == 0 {
        let exp = limbs_remove_2exp(&mut xs);
        if exp != 0 {
            factors.append(Natural::TWO, exp);
        }
    }
    let mut trial_start = start.max(1);
    let end = start + num_primes;
    let mut trial_stop = (start + 1000).min(end);
    loop {
        trial_start = if let Some((found, p)) = limbs_factor_trial(&xs, trial_start, trial_stop) {
            let exp = remove_found_prime(&mut xs, Limb::exact_from(p));
            factors.append(Natural::from(p), exp);
            // Continue using only trial division whilst it is successful. This allows quickly
            // factoring huge highly composite numbers such as factorials.
            found + 1
        } else {
            trial_stop
        };
        trial_stop = (trial_start + 1000).min(end);
        if xs == [1] || trial_start == trial_stop {
            break;
        }
    }
    let complete = xs == [1];
    (factors, complete)
}}
