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

use crate::num::conversion::traits::ExactFrom;
use crate::num::factorization::qsieve::{QsRelations, QsState};
use alloc::vec::Vec;

// A column of a sparse matrix over GF(2): the rows of its nonzero entries, and the index of the
// relation it came from. The weight of the column is the length of `data`.
//
// This is la_col_t from qsieve.h, FLINT 3.7.0-dev.
#[derive(Clone, Debug, Default)]
pub struct LaCol {
    pub data: Vec<usize>,
    pub orig: usize,
}

impl LaCol {
    // This is insert_col_entry from qsieve.h, FLINT 3.7.0-dev.
    #[inline]
    pub fn insert_entry(&mut self, entry: usize) {
        self.data.push(entry);
    }

    // This is clear_col from qsieve.h, FLINT 3.7.0-dev.
    #[inline]
    pub fn clear(&mut self) {
        self.data.clear();
    }

    #[inline]
    pub const fn weight(&self) -> usize {
        self.data.len()
    }
}

impl QsState {
    // Resets the counts of relations and the large prime counts.
    fn reset_partials(&mut self) {
        self.columns = 0;
        self.num_relations = 0;
        self.full_relation = 0;
        self.num_cycles = 0;
        self.lp_count.clear();
    }

    // Allocates the space for the relations and the matrix.
    //
    // This is qsieve_linalg_init from qsieve/linalg.c, FLINT 3.7.0-dev.
    pub(crate) fn linalg_init(&mut self) {
        self.linalg_init_parameters();
        let num_primes = self.num_primes + usize::exact_from(self.ks_primes);
        self.buffer_size = (num_primes + self.extra_rels) << 1;
        self.matrix = vec![LaCol::default(); self.buffer_size];
        self.y_arr = vec![0; self.buffer_size];
        self.relations = QsRelations::new(self.small_primes);
        self.relation_entries = Vec::new();
        self.relation_end = Vec::new();
        self.prime_count = vec![0; num_primes];
        self.reset_partials();
    }

    // Increases the size of the linear algebra allocations after the factor base is increased.
    //
    // This is qsieve_linalg_realloc from qsieve/linalg.c, FLINT 3.7.0-dev.
    pub(crate) fn linalg_realloc(&mut self) {
        let num_primes = self.num_primes + usize::exact_from(self.ks_primes);
        self.buffer_size = (num_primes + self.extra_rels) << 1;
        self.matrix.clear();
        self.matrix.resize(self.buffer_size, LaCol::default());
        self.y_arr.clear();
        self.y_arr.resize(self.buffer_size, 0);
        self.prime_count = vec![0; num_primes];
        self.linalg_init_parameters();
        self.reset_partials();
    }
}
