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
use malachite_base::num::basic::traits::Zero;
use malachite_base::num::conversion::traits::ExactFrom;
use malachite_base::num::factorization::qsieve::QsRelations;
use malachite_base::num::factorization::qsieve::linalg::LaCol;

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
        self.y_arr = vec![Natural::ZERO; self.buffer_size];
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
        self.y_arr.resize(self.buffer_size, Natural::ZERO);
        self.prime_count = vec![0; num_primes];
        self.linalg_init_parameters();
        self.reset_partials();
    }
}
