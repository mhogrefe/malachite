// Copyright © 2026 Mikhail Hogrefe
//
// Uses code adopted from the FLINT Library.
//
//      Copyright © 2006, 2011, 2016 William Hart
//
//      Copyright © 2015 Nitin Kumar
//
// This file is part of Malachite.
//
// Malachite is free software: you can redistribute it and/or modify it under the terms of the GNU
// Lesser General Public License (LGPL) as published by the Free Software Foundation; either version
// 3 of the License, or (at your option) any later version. See <https://www.gnu.org/licenses/>.

use crate::natural::Natural;
use crate::natural::factorization::qsieve::QsState;
use alloc::vec;
use alloc::vec::Vec;
use malachite_base::fail_on_untested_path;
use malachite_base::num::conversion::traits::ExactFrom;
use malachite_base::num::factorization::factor::FlintRandomState;
use malachite_base::num::factorization::qsieve::block_lanczos::{block_lanczos, reduce_matrix};
use malachite_base::num::factorization::qsieve::factor::u128_qsieve_factor;
use malachite_base::num::factorization::traits::{IsProbablePrime, RemovePower};
use malachite_base::num::logic::traits::{BitAccess, SignificantBits};
use malachite_base::num::number_theory::traits::Gcd;

// Refines n by the factors found so far, so that every entry of the result is a product of prime
// powers of n, and their product, with the exponents, is n. Each factor is taken against every
// entry, and exponents are multiplied through a split.
//
// This is qsieve_refine from qsieve/factor.c, FLINT 3.7.0-dev.
fn refine(n: &Natural, facs: &[Natural]) -> Vec<(Natural, u64)> {
    let mut factors = vec![(n.clone(), 1)];
    for f in facs {
        let mut k = 0;
        while k < factors.len() {
            let mult = factors[k].1;
            let temp = (&factors[k].0).gcd(f);
            if temp != 1u32 && temp != factors[k].0 {
                let (temp2, e) = (&factors[k].0).remove_power(&temp);
                factors[k] = (temp, e * mult);
                if temp2 != 1u32 {
                    factors.push((temp2, mult));
                }
            }
            k += 1;
        }
    }
    factors
}

// Is every entry of the refinement of n by `facs` a probable prime?
//
// This is qsieve_refine_is_complete from qsieve/factor.c, FLINT 3.7.0-dev.
fn refine_is_complete(n: &Natural, facs: &[Natural]) -> bool {
    refine(n, facs).iter().all(|(p, _)| p.is_probable_prime())
}

// The factors found when a small factor p of n turns up: p to its multiplicity, and the cofactor.
fn small_factor_result(n: &Natural, p: u64) -> Vec<(Natural, u64)> {
    let (cofactor, expt) = n.remove_power(&Natural::from(p));
    let mut factors = vec![(Natural::from(p), expt)];
    if cofactor != 1u32 {
        factors.push((cofactor, 1));
    }
    factors
}

crate_test_fn! {natural_qsieve_factor(n: &Natural) -> Vec<(Natural, u64)> {
    // Finds at least one nontrivial factor of n with the self-initializing multiple polynomial
    // quadratic sieve with the single large prime variation. Assumes that n is odd, composite, and
    // not a perfect power. Returns factors of n with exponents whose product is n; the factors need
    // not be prime. Inputs below 2^128 are handled by the two-limb sieve.
    //
    // This is qsieve_factor_with_tune from qsieve/factor.c, FLINT 3.7.0-dev, with the tuning of
    // qsieve_factor, single-threaded, and with the square roots computed modulo n rather than kn
    // (see `QsRelations`). Where FLINT factors a cofactor itself (with fmpz_factor_no_trial), this
    // returns it, for the caller to factor.
    if let Ok(n) = u128::try_from(n) {
        return u128_qsieve_factor(n)
            .into_iter()
            .map(|(f, e)| (Natural::from(f), e))
            .collect();
    }
    let mut qs = QsState::init(n.clone());
    // Knuth-Schroeppel: compute a multiplier k such that there are many small primes modulo which
    // kn is a quadratic residue; if a small factor of n is found during this process, it is
    // returned
    let small_factor = qs.knuth_schroeppel();
    if small_factor != 0 {
        return small_factor_result(n, small_factor);
    }
    qs.kn = &qs.n * Natural::from(qs.k);
    qs.bits = qs.kn.significant_bits();
    // compute the factor base primes and the associated data
    let small_factor = qs.primes_init();
    if small_factor != 0 {
        return small_factor_result(n, small_factor);
    }
    // create space for all the relations and matrix information
    qs.linalg_init();
    let mut sieve = vec![0u8; qs.sieve_buffer_len()];
    qs.compute_second_prime();
    loop {
        // The polynomial initialization and sieving. FLINT restarts with reinit_A when the factor
        // base has not changed since a failed attempt, but every failure here increases the factor
        // base, after which the polynomials are set up from scratch. If initialization fails,
        // increase the factor base.
        if qs.init_a() {
            loop {
                qs.collect_relations(&mut sieve);
                // We need extra_rels more relations than primes we sieve with. num_cycles, kept up
                // to date as partial relations are found, is the number of full relations they
                // combine to, except that it counts duplicates; when there are too few,
                // process_relation lowers num_cycles by the shortfall.
                if i64::exact_from(qs.full_relation) + qs.num_cycles
                    >= i64::exact_from(qs.num_primes + qs.extra_rels)
                {
                    let ok = qs.process_relation();
                    if ok == -1 {
                        return small_factor_result(n, qs.small_factor);
                    }
                    if ok == 1 {
                        // reduce the matrix: some light filtering
                        let num_primes = qs.num_primes;
                        qs.num_primes += usize::exact_from(qs.ks_primes);
                        let (nrows, ncols) = reduce_matrix(
                            qs.extra_rels,
                            num_primes,
                            num_primes + qs.extra_rels,
                            &mut qs.matrix,
                        );
                        // block Lanczos: find extra_rels nullspace vectors, if they exist,
                        // repeating until it succeeds
                        let mut state = FlintRandomState::new();
                        let nullrows = loop {
                            if let Some(x) = block_lanczos(&mut state, nrows, ncols, &qs.matrix) {
                                break x;
                            }
                        };
                        // the mask of nullspace vectors
                        let mask = nullrows[..ncols].iter().fold(0, |m, &w| m | w);
                        // square root: compute X and Y, and take the gcd of X - Y with n
                        let mut facs = Vec::new();
                        for i in 0..64 {
                            if mask.get_bit(i) {
                                let (x, y) = qs.square_root(&nullrows, ncols, i);
                                let d = if x >= y { x - y } else { &qs.n - (y - x) };
                                let g = (&qs.n).gcd(d);
                                // have a factor
                                if g != qs.n && g != 1u32 {
                                    facs.push(g);
                                    // Stop as soon as refining n by the factors collected so far
                                    // leaves only primes.
                                    if refine_is_complete(&qs.n, &facs) {
                                        break;
                                    }
                                }
                            }
                        }
                        if !facs.is_empty() {
                            return refine(&qs.n, &facs);
                        }
                        // factoring failed: start the relations over, with more primes
                        fail_on_untested_path(
                            "natural qsieve, factor, no square root gave a factor",
                        );
                        qs.relations_reset();
                        qs.num_primes = num_primes;
                        break;
                    }
                }
                if !qs.next_a() {
                    fail_on_untested_path("natural qsieve, factor, ran out of A's");
                    break;
                }
            }
        }
        // We ran out of A's, or the linear algebra failed: increase the factor base.
        let delta = (qs.num_primes / 10).max(100);
        let small_factor = qs.primes_increment(delta);
        qs.compute_second_prime();
        if small_factor != 0 {
            return small_factor_result(n, small_factor);
        }
        qs.linalg_realloc();
        // The factor base was extended by appending primes, so the relations found so far are still
        // valid: count them again, rather than effectively starting over.
        for j in 0..qs.relations.len() {
            fail_on_untested_path("natural qsieve, factor, recounting relations");
            let lp = qs.relations.lp[j];
            if lp == 1 {
                qs.full_relation += 1;
            } else {
                qs.add_partial(lp);
            }
        }
    }
}}
