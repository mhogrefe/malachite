// Copyright © 2026 Mikhail Hogrefe
//
// Uses code adopted from the FLINT Library.
//
//      Copyright © 2026 Fredrik Johansson
//
// This file is part of Malachite.
//
// Malachite is free software: you can redistribute it and/or modify it under the terms of the GNU
// Lesser General Public License (LGPL) as published by the Free Software Foundation; either version
// 3 of the License, or (at your option) any later version. See <https://www.gnu.org/licenses/>.

use crate::natural::factorization::ecpp::form_compose::form_compose;
use crate::natural::factorization::ecpp::form_pow::form_pow;
use alloc::vec;
use alloc::vec::Vec;
use malachite_base::fail_on_untested_path;
use malachite_base::num::conversion::traits::ExactFrom;
use malachite_base::num::modular::traits::DivisibleBy;

// The largest prime factor of n > 1.
fn largest_prime_factor(n: usize) -> usize {
    let mut rest = n;
    let mut largest = 1;
    let mut q = 2;
    while rest > 1 {
        if rest.divisible_by(q) {
            largest = q;
            while rest.divisible_by(q) {
                rest /= q;
            }
        }
        q += 1;
    }
    largest
}

// A composition series 1 = S_0 < S_1 < ... < S_L = Cl(d) of the class group, with prime quotients
// p_i = |S_i / S_{i-1}|, for the reduced forms `forms` of discriminant d (in the order of
// `reduced_forms`): perm lists the indices of the forms so that the first |S_i| of them are the
// elements of S_i, and consecutive blocks of |S_i| are cosets of S_i; degs = [p_L, ..., p_1] are
// the relative degrees of the field tower from the bottom (degs[L - 1] = p_1 = |S_1|, the order of
// the first generator). Each new generator is, among the first 16 classes outside the current
// subgroup, one whose order modulo it has the largest prime factor p, raised to make its order p:
// the large primes become the top levels of the tower (where the Kummer descent applies) and 2 and
// 3 the bottom (radicals).
//
// The forms are those of `reduced_forms(d)`, -2^30 < d < 0. Any order of them gives a valid
// series, but FLINT's order gives FLINT's series, and with it FLINT's tower. Returns None if the
// principal form is missing (when d is not 0 or 1 mod 4, the list is empty) or the forms are not
// the distinct elements of a group under composition.
//
// The time is O(h (log h + log |d|)), with h the class number: the orders of the candidates take
// at most 16 h / |S| compositions and lookups at a level with current subgroup S, so O(h) over all
// levels, and the cosets take another h. The memory is O(h).
//
// This is equivalent to `_classgroup_series` from `ecpp/tower.c`, FLINT 3.7.0-dev, with
// `_form_table` and `_form_index`.
pub fn class_group_series(forms: &[(i64, i64, i64)], d: i64) -> Option<(Vec<usize>, Vec<usize>)> {
    let h = forms.len();
    // the forms sorted by (a, b), for lookup
    let mut table: Vec<(i64, i64, usize)> = forms
        .iter()
        .enumerate()
        .map(|(i, &(a, b, _))| (a, b, i))
        .collect();
    table.sort_unstable();
    let index = |f: (i64, i64, i64)| -> Option<usize> {
        table
            .binary_search_by(|&(a, b, _)| (a, b).cmp(&(f.0, f.1)))
            .ok()
            .map(|k| table[k].2)
    };
    // the principal form
    let principal = forms.iter().position(|f| f.0 == 1)?;
    let mut perm = vec![0; h];
    perm[0] = principal;
    let mut in_subgroup = vec![false; h];
    in_subgroup[principal] = true;
    let mut size = 1;
    let mut degs = Vec::new();
    while size < h {
        // an element x outside the subgroup of prime order p modulo it, with p the largest prime
        // factor of the order of x modulo the subgroup, among the first few candidates
        let mut best: Option<(usize, usize, usize)> = None;
        let mut candidates = 0;
        for cand in 0..h {
            if candidates == 16 {
                break;
            }
            if in_subgroup[cand] {
                continue;
            }
            candidates += 1;
            let x = forms[cand];
            let mut t = x;
            let mut ord = 1;
            while !index(t).is_some_and(|k| in_subgroup[k]) {
                t = form_compose(t, x, d);
                ord += 1;
                if ord > h {
                    return None;
                }
            }
            if ord == 1 {
                // x is outside the subgroup but its lookup is inside, so the forms are not distinct
                return None;
            }
            let p = largest_prime_factor(ord);
            if best.is_none_or(|(best_p, _, _)| p > best_p) {
                best = Some((p, cand, ord));
            }
        }
        // there is a candidate, since fewer than h forms are in the subgroup
        let (p, idx, ord) = best.unwrap();
        let mut x = forms[idx];
        if ord != p {
            // x^(ord/p) has order p modulo the subgroup
            x = form_pow(x, u64::exact_from(ord / p), d);
        }
        // the new subgroup: S, xS, x^2 S, ..., x^(p-1) S
        for k in 1..p {
            for i in 0..size {
                let t = form_compose(x, forms[perm[(k - 1) * size + i]], d);
                let pos = index(t)?;
                if in_subgroup[pos] {
                    // only possible if the forms are not a group
                    fail_on_untested_path("class_group_series, a coset collision");
                    return None;
                }
                perm[k * size + i] = pos;
                in_subgroup[pos] = true;
            }
        }
        size *= p;
        degs.push(p);
    }
    // the degrees were found from the top (S_1 first)
    degs.reverse();
    Some((perm, degs))
}
