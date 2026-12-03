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

use crate::natural::Natural;
use alloc::vec::Vec;
use malachite_base::num::modular::traits::Mod;

// x mod m_i for each of the moduli m_i (all positive), by a remainder tree: x is reduced modulo the
// product of all the moduli, then modulo the products of the halves, and so on down. With B the
// total number of bits of the moduli and k their number, the time is O(M(B) log k) plus that of
// reducing x modulo the product.
//
// Panics if `ms` is empty.
//
// FLINT does this with `fmpz_multi_mod_precomp` (after reducing x modulo the product once).
pub fn remainder_tree(x: &Natural, ms: &[Natural]) -> Vec<Natural> {
    fn pair_products(level: &[Natural]) -> Vec<Natural> {
        level
            .chunks(2)
            .map(|c| {
                if c.len() == 2 {
                    &c[0] * &c[1]
                } else {
                    c[0].clone()
                }
            })
            .collect()
    }
    // the product tree above the moduli, from the products of pairs of moduli up to the root
    let mut levels: Vec<Vec<Natural>> = Vec::new();
    if ms.len() > 1 {
        levels.push(pair_products(ms));
        while levels.last().unwrap().len() > 1 {
            let next = pair_products(levels.last().unwrap());
            levels.push(next);
        }
    }
    let root = levels.last().map_or(&ms[0], |level| &level[0]);
    let mut rs: Vec<Natural> = Vec::from([x.mod_op(root)]);
    for level in levels
        .iter()
        .rev()
        .skip(1)
        .map(Vec::as_slice)
        .chain(core::iter::once(ms))
    {
        rs = level
            .iter()
            .enumerate()
            .map(|(i, m)| (&rs[i >> 1]).mod_op(m))
            .collect();
    }
    rs
}
