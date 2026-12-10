// Copyright © 2026 Mikhail Hogrefe
//
// Uses code adopted from the FLINT Library.
//
//      Copyright © 2015 FLINT authors
//
// This file is part of Malachite.
//
// Malachite is free software: you can redistribute it and/or modify it under the terms of the GNU
// Lesser General Public License (LGPL) as published by the Free Software Foundation; either version
// 3 of the License, or (at your option) any later version. See <https://www.gnu.org/licenses/>.

use crate::natural::Natural;
use crate::natural::factorization::factor::NaturalFactors;
use alloc::vec;
use alloc::vec::Vec;
use malachite_base::num::arithmetic::traits::DivExactAssign;
use malachite_base::num::number_theory::traits::Gcd;

// Whether the factor (m, e) is 1. Every exponent in a refinement is positive, so only the base is
// checked.
//
// This is fr_node_is_one from fmpz_factor/refine.c, FLINT 3.7.0-dev, which also follows the
// convention 0^0 = 1.
fn is_one((m, _): &(Natural, u64)) -> bool {
    *m == 1u32
}

// Refines the pair m1^e1, m2^e2 into a list of factors, some of which may be 1, whose bases are
// pairwise coprime and whose product is m1^e1 m2^e2. Requires m1 and m2 greater than 1. Neighboring
// factors with nontrivial bases are replaced by their quotients by their gcd, with the gcd inserted
// between them, until no two neighbors with nontrivial bases are left.
//
// This is pair_refine_unreduced from fmpz_factor/refine.c, FLINT 3.7.0-dev.
fn pair_refine_unreduced(m1: Natural, e1: u64, m2: Natural, e2: u64) -> Vec<(Natural, u64)> {
    // FLINT returns an empty list if both bases are 1, but neither ever is
    debug_assert!(m1 != 1u32 && m2 != 1u32);
    let mut list = vec![(m1, e1), (m2, e2)];
    let mut boring = false;
    while !boring {
        boring = true;
        let mut i = 0;
        while i + 1 < list.len() {
            if !is_one(&list[i]) && !is_one(&list[i + 1]) {
                let d = (&list[i].0).gcd(&list[i + 1].0);
                list[i].0.div_exact_assign(&d);
                list[i + 1].0.div_exact_assign(&d);
                let e = list[i].1 + list[i + 1].1;
                // the new factor becomes the next neighbor of factor i
                list.insert(i + 1, (d, e));
                boring = false;
            } else {
                i += 1;
            }
        }
    }
    list
}

// This is pair_refine from fmpz_factor/refine.c, FLINT 3.7.0-dev: `pair_refine_unreduced` with the
// factors that are 1 removed.
fn pair_refine(m1: Natural, e1: u64, m2: Natural, e2: u64) -> Vec<(Natural, u64)> {
    let mut list = pair_refine_unreduced(m1, e1, m2, e2);
    list.retain(|f| !is_one(f));
    list
}

// Adds the factor m^e, with m > 1, to the refinement `list`, a list of factors whose bases are
// pairwise coprime, returning a refinement of the product of both.
//
// This is augment_refinement from fmpz_factor/refine.c, FLINT 3.7.0-dev. FLINT stops early when the
// running factor becomes 1 and then drops the next factor of the list; but the running factor is
// the first factor of a list with the factors that are 1 removed, so it never becomes 1, and every
// factor of the list is processed.
fn augment_refinement(m: &Natural, e: u64, list: Vec<(Natural, u64)>) -> Vec<(Natural, u64)> {
    let mut m = m.clone();
    let mut e = e;
    let mut out = Vec::new();
    // the factors of the list are never 1, so none is skipped as FLINT would
    for (b, f_e) in list {
        let mut refined = pair_refine(m, e, b, f_e).into_iter();
        (m, e) = refined.next().unwrap();
        out.extend(refined);
    }
    // neither the pieces, which `pair_refine` filtered, nor m is 1, so FLINT's final removal of the
    // factors that are 1 removes nothing
    out.push((m, e));
    out
}

// Returns a factorization of the product of the factors of `factors` whose bases are pairwise
// coprime and greater than 1, sorted by base, or `None` if the product is 0 (a base of 0 has a
// positive exponent). Factors with exponent 0, or with base 1, are ignored.
//
// The refinement is computed as described by Bach, Driscoll, and Shallit, "Factor refinement",
// Journal of Algorithms 15 (1993): each factor is added in turn to a refinement of the previous
// ones.
//
// This is fmpz_factor_refine from fmpz_factor/refine.c, FLINT 3.7.0-dev, for factorizations with
// positive sign.
crate_test_fn! {natural_factor_refine(factors: &NaturalFactors) -> Option<NaturalFactors> {
    if factors.factors.iter().any(|(b, e)| *e != 0 && *b == 0u32) {
        return None;
    }
    let mut list = Vec::new();
    for (b, e) in &factors.factors {
        if *e != 0 && *b != 1u32 {
            list = augment_refinement(b, *e, list);
        }
    }
    list.sort_by(|x, y| x.0.cmp(&y.0));
    Some(NaturalFactors { factors: list })
}}
