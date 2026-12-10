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

use crate::fail_on_untested_path;
use crate::num::arithmetic::traits::Parity;
use crate::num::conversion::traits::ExactFrom;
use crate::num::factorization::qsieve::{QsRelations, QsState};
use crate::num::modular::traits::ModInverse;
use alloc::vec::Vec;
use core::cmp::Ordering::{self, *};

// Compares relation i of `rels1` and relation j of `rels2` by large prime, number of factors,
// factors, and small prime exponents.
//
// This is qsieve_compare_relation from qsieve/large_prime_variant.c, FLINT 3.7.0-dev.
#[doc(hidden)]
pub fn compare_relation<Y: Clone>(
    rels1: &QsRelations<Y>,
    i: usize,
    rels2: &QsRelations<Y>,
    j: usize,
) -> Ordering {
    let (f1, f2) = (rels1.factor(i), rels2.factor(j));
    rels1.lp[i]
        .cmp(&rels2.lp[j])
        .then(f1.len().cmp(&f2.len()))
        .then_with(|| {
            for (a, b) in f1.iter().zip(f2.iter()) {
                let c = a.ind.cmp(&b.ind).then(a.exp.cmp(&b.exp));
                if c != Equal {
                    return c;
                }
            }
            Equal
        })
        .then_with(|| rels1.small(i).cmp(rels2.small(j)))
}

// Sorts a list of indices of relations by the relations, and removes the indices of duplicates from
// it.
//
// This is qsieve_remove_duplicates from qsieve/large_prime_variant.c, FLINT 3.7.0-dev, with a
// stable sort in place of qsort; relations that compare equal are duplicates, and the first of each
// run is kept.
#[doc(hidden)]
pub fn remove_duplicates<Y: Clone>(rels: &QsRelations<Y>, list: &mut Vec<usize>) {
    if list.len() < 2 {
        fail_on_untested_path("qsieve, remove_duplicates, fewer than 2 relations");
        return;
    }
    list.sort_by(|&i, &j| compare_relation(rels, i, rels, j));
    list.dedup_by(|&mut j, &mut i| compare_relation(rels, i, rels, j) == Equal);
}

// Appends to `out` the full relation that relations i and j of `rels`, partials with the same large
// prime p, combine to, given its square root y. The product of the relations is a full relation
// times p^2: its exponents are the sums of the exponents, and its square root is Y = Y_1 Y_2 / p,
// which the caller computes.
//
// This is qsieve_combine_relations from qsieve/large_prime_variant.c, FLINT 3.7.0-dev, for a cycle
// of length two.
#[doc(hidden)]
pub fn merge_relations<Y: Clone>(
    out: &mut QsRelations<Y>,
    rels: &QsRelations<Y>,
    i: usize,
    j: usize,
    y: Y,
) {
    out.lp.push(1);
    out.y.push(y);
    for (&a, &b) in rels.small(i).iter().zip(rels.small(j)) {
        out.small.push(a + b);
    }
    // the factors, sorted by index, with the entries with equal index merged
    let start = out.factor.len();
    out.factor.extend_from_slice(rels.factor(i));
    out.factor.extend_from_slice(rels.factor(j));
    let factor = &mut out.factor[start..];
    factor.sort_by_key(|f| f.ind);
    let mut len = 0;
    for k in 0..factor.len() {
        if len != 0 && factor[len - 1].ind == factor[k].ind {
            factor[len - 1].exp += factor[k].exp;
        } else {
            factor[len] = factor[k];
            len += 1;
        }
    }
    out.factor.truncate(start + len);
    out.factor_end.push(out.factor.len());
}

// Appends to `out` the full relation that relations i and j of `rels`, partials with the same large
// prime p, combine to (see `merge_relations`). If p is not coprime to n, appends nothing and
// returns `Err` of p if p divides n, and of 0 otherwise.
//
// This is qsieve_combine_relations from qsieve/large_prime_variant.c, FLINT 3.7.0-dev, for a cycle
// of length two, working modulo n rather than kn (see `QsRelations`).
fn combine_relations(
    out: &mut QsRelations<u128>,
    n: u128,
    rels: &QsRelations<u128>,
    i: usize,
    j: usize,
    p: u64,
) -> Result<(), u64> {
    let Some(t) = (u128::from(p) % n).mod_inverse(n) else {
        // p shares a factor with n; FLINT records it if it divides n
        return Err(if n.is_multiple_of(u128::from(p)) {
            p
        } else {
            0
        });
    };
    let y = mul_mod_u128(mul_mod_u128(rels.y[i], rels.y[j], n), t, n);
    merge_relations(out, rels, i, j, y);
    Ok(())
}

// Reduces a signed value modulo n.
pub(crate) const fn signed_mod(y: i128, n: u128) -> u128 {
    let r = y.unsigned_abs() % n;
    if y < 0 && r != 0 { n - r } else { r }
}

// Computes a b mod n.
pub(crate) fn mul_mod_u128(a: u128, b: u128, n: u128) -> u128 {
    use crate::num::modular::traits::ModMul;
    a.mod_mul(b, n)
}

impl QsState {
    // Adds a full (prime == 1) or partial relation to the store. The factors and small prime
    // exponents are those of the sieving thread's polynomial data.
    //
    // This is qsieve_add_relation from qsieve/large_prime_variant.c, FLINT 3.7.0-dev.
    pub(crate) fn add_relation(&mut self, prime: u64, y: u128) {
        let num_factors = self.poly.num_factors;
        self.relations.push(
            prime,
            y,
            &self.poly.small[..self.small_primes],
            &self.poly.factor[..num_factors],
        );
    }

    // Counts a partial relation with large prime `prime`. Every partial after the first with the
    // same large prime contributes a full relation.
    //
    // This is qsieve_add_partial_edge from qsieve/large_prime_variant.c, FLINT 3.7.0-dev,
    // specialized to single large primes. FLINT keeps the graph whose vertices are the large primes
    // and 1, with an edge prime -- prime2 for every partial (prime2 = 1 for a single large prime),
    // and counts its independent cycles with a union-find forest. When every edge has 1 as an
    // endpoint, a partial closes a cycle exactly when its prime has occurred before.
    pub(crate) fn add_partial(&mut self, prime: u64) {
        let count = self.lp_count.entry(prime).or_insert(0);
        *count += 1;
        if *count > 1 {
            self.num_cycles += 1;
        }
    }

    // Processes the relations found so far. Returns 1 if there are enough relations, which are then
    // in the matrix; 0 if more are needed; and -1 if a small factor of n was found, which is then
    // in `self.small_factor`.
    //
    // This is qsieve_process_relation from qsieve/large_prime_variant.c, FLINT 3.7.0-dev,
    // specialized to single large primes. FLINT combines the partials along the cycles of the large
    // prime graph (see `add_partial`): it finds a spanning forest by breadth-first search from the
    // vertex 1, and every edge not in the forest closes a cycle with the tree paths from its
    // endpoints. When every edge has 1 as an endpoint, the forest edge for a large prime p is the
    // first partial with p, in sorted order, and every later partial with p closes the cycle made
    // of itself and that first one; the relations are produced in the same order as FLINT's.
    pub(crate) fn process_relation(&mut self) -> i32 {
        // Take the full relations, and the partials whose large prime occurs in at least two
        // partials, since only those can be combined.
        let rels = &self.relations;
        let lp_count = &self.lp_count;
        let mut list: Vec<usize> = (0..rels.len())
            .filter(|&i| rels.lp[i] == 1 || lp_count[&rels.lp[i]] > 1)
            .collect();
        // this sorts by large prime, so the full relations come first
        remove_duplicates(rels, &mut list);
        let num_fulls = list.iter().take_while(|&&i| rels.lp[i] == 1).count();
        let mut rlist = QsRelations::new(rels.stride);
        for &i in &list[..num_fulls] {
            rlist.push_from(rels, i);
        }
        // the first partial with the current large prime
        let mut first = num_fulls;
        for k in num_fulls + 1..list.len() {
            let p = rels.lp[list[k]];
            if p != rels.lp[list[first]] {
                first = k;
                continue;
            }
            if let Err(small_factor) =
                combine_relations(&mut rlist, self.n, rels, list[k], list[first], p)
            {
                if small_factor != 0 {
                    self.small_factor = small_factor;
                }
                return -1;
            }
        }
        // Only the first num_primes factor base primes are sieved with, so only those can appear in
        // a relation, and extra_rels more relations than that are needed.
        let num_relations2 = self.num_primes + self.extra_rels;
        if rlist.len() < num_relations2 {
            // Not enough (the estimate counts duplicates): keep the relations and go back to
            // sieving, lowering the estimate by the shortfall.
            self.num_cycles -= i64::exact_from(num_relations2 - rlist.len());
            0
        } else {
            // only the first num_relations2 relations are sorted and used
            let mut order: Vec<usize> = (0..num_relations2).collect();
            order.sort_by(|&i, &j| compare_relation(&rlist, i, &rlist, j));
            self.insert_relation(&rlist, &order);
            1
        }
    }

    // Puts a list of relations into the matrix, and records their factorizations and square roots.
    //
    // This is qsieve_insert_relation from qsieve/large_prime_variant.c, FLINT 3.7.0-dev.
    fn insert_relation(&mut self, rels: &QsRelations<u128>, order: &[usize]) {
        self.num_relations = 0;
        self.relation_entries.clear();
        self.relation_end.clear();
        for (j, &r) in order.iter().enumerate() {
            let col = &mut self.matrix[j];
            col.clear();
            for (i, &e) in rels.small(r).iter().enumerate() {
                if e.odd() {
                    col.insert_entry(i);
                }
                if e != 0 {
                    self.relation_entries.push((i, e));
                }
            }
            for f in rels.factor(r) {
                if f.exp.odd() {
                    col.insert_entry(f.ind);
                }
                self.relation_entries.push((f.ind, f.exp));
            }
            self.relation_end.push(self.relation_entries.len());
            col.orig = self.num_relations;
            self.y_arr[self.num_relations] = rels.y[r];
            self.num_relations += 1;
        }
        self.columns = self.num_relations;
    }

    // Discards all relations found so far.
    //
    // This is qsieve_relations_reset from qsieve/large_prime_variant.c, FLINT 3.7.0-dev.
    pub(crate) fn relations_reset(&mut self) {
        self.relations.clear();
    }
}
