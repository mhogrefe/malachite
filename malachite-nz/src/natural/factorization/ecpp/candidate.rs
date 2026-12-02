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

// A candidate for one step of the ECPP prover: a discriminant D with 4n = t^2 + |D| v^2, the order
// m of a curve with complex multiplication by D, and its large factor q, with what the realisation
// needs to find a root of the class polynomial. The p_i^* (with q0) and their square roots modulo n
// hold exactly g entries each.
//
// This is equivalent to `ecpp_cand_struct` from `ecpp/prove.c`, FLINT 3.7.0-dev.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct EcppCandidate {
    pub d: i64,
    pub h: i64,
    // the degree of the genus factor of H_D
    pub o: i64,
    // the estimated realisation cost
    pub cost: f64,
    pub use_tower: bool,
    // D or 4D
    pub d_tower: i64,
    // whether v is even in 4n = t^2 + |D| v^2
    pub veven: bool,
    pub g: i64,
    // the p_i^* and q0
    pub pstar: Vec<i64>,
    // their square roots modulo n
    pub sqrts: Vec<Natural>,
    pub m: Natural,
    pub q: Natural,
}

// The outcome of a search of the ECPP prover that can also find n composite: FLINT's return values
// 1, 0, and -1. Composite is a claim that an inverse modulo n did not exist, not a factor.
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum EcppSearch<T> {
    Found(T),
    NotFound,
    Composite,
}
