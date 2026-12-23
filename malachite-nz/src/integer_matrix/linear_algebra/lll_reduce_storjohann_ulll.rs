// Copyright © 2026 Mikhail Hogrefe
//
// Uses code adopted from the FLINT Library.
//
//      Copyright © 2009, 2010 William Hart
//
//      Copyright © 2009, 2010 Andy Novocin
//
//      Copyright © 2014 Abhinav Baid
//
// This file is part of Malachite.
//
// Malachite is free software: you can redistribute it and/or modify it under the terms of the GNU
// Lesser General Public License (LGPL) as published by the Free Software Foundation; either version
// 3 of the License, or (at your option) any later version. See <https://www.gnu.org/licenses/>.

use crate::integer_matrix::IntegerMatrix;
use crate::integer_matrix::linear_algebra::lll_reduce_storjohann::lll_storjohann;
use crate::integer_matrix::linear_algebra::lll_reduce_ulll::{max_bits, set_truncated};
use alloc::vec::Vec;
use malachite_base::num::linear_algebra::lll::LllParams;

// ULLL with Storjohann's algorithm as the reduction: while the elements of `fm` have more than
// `new_size` bits, the matrix [I | T], where T is `fm` truncated to `new_size` bits, is reduced,
// and its left block, the transformation that reduced T, is applied to `fm`; once that stops
// shrinking the elements enough, `fm` itself is reduced. Returns `false` if the rows of `fm` turn
// out to be linearly dependent, in which case `fm` has been changed by unimodular row operations
// only.
//
// This is equivalent to `fmpz_lll_storjohann_ulll` from `fmpz_lll/storjohann_ulll.c`, FLINT
// 3.7.0-dev, for a basis.
fn lll_storjohann_ulll(fm: &mut IntegerMatrix, new_size: u64, params: LllParams) -> bool {
    let r = fm.height;
    let mut mbits = max_bits(fm);
    let mut prev_mbits = mbits;
    let mut big_td = IntegerMatrix {
        elements: Vec::new(),
        height: 0,
        width: 0,
    };
    let mut full_prec = mbits <= new_size;
    if !full_prec {
        set_truncated(&mut big_td, fm, mbits - new_size);
    }
    loop {
        if full_prec {
            return lll_storjohann(fm, params);
        }
        // The rows of [I | T] are linearly independent.
        assert!(lll_storjohann(&mut big_td, params));
        let w = big_td.width;
        let is_u_i = (0..r).all(|i| {
            big_td.elements[i * w..i * w + r]
                .iter()
                .enumerate()
                .all(|(j, x)| *x == u32::from(i == j))
        });
        if !is_u_i {
            let mut u_elements = Vec::with_capacity(r * r);
            for row in big_td.elements.chunks_exact(w) {
                u_elements.extend_from_slice(&row[..r]);
            }
            let u = IntegerMatrix {
                elements: u_elements,
                height: r,
                width: r,
            };
            *fm = &u * &*fm;
        }
        mbits = max_bits(fm);
        if mbits > new_size && mbits + (new_size >> 2) <= prev_mbits && !is_u_i {
            set_truncated(&mut big_td, fm, mbits - new_size);
        } else {
            full_prec = true;
        }
        prev_mbits = mbits;
    }
}

impl IntegerMatrix {
    /// LLL-reduces the linearly independent rows of an [`IntegerMatrix`] in place, by Storjohann's
    /// modified algorithm applied to truncated copies of the matrix, giving the same basis as
    /// FLINT's `fmpz_lll_storjohann_ulll`.
    ///
    /// The rows of the result are a $(\delta, \eta)$-LLL-reduced basis of the lattice that the rows
    /// of the input generate, in the sense of [`LllParams`]. While the elements of the matrix $A$
    /// have more than `new_size` bits, the algorithm reduces the matrix $(I \mid \lfloor A/2^e
    /// \rfloor)$, where $e$ leaves the truncated elements with at most `new_size` bits, by
    /// [`lll_reduce_storjohann_assign`](IntegerMatrix::lll_reduce_storjohann_assign), and
    /// multiplies $A$ on the left by the transformation found in the identity block. It stops
    /// truncating when the transformation is the identity or the elements shrink by fewer than
    /// `new_size` / 4 bits, and finishes by reducing $A$ itself in the same way. Most of the work
    /// is then done on numbers of about `new_size` bits. The basis is the one that FLINT's
    /// `fmpz_lll_storjohann_ulll` gives for the same matrix, `new_size`, $\delta$, and $\eta$.
    ///
    /// # Worst-case complexity
    /// $T(d, n, b) = O(d^4 (d + n) b^2 \log (db) \log\log (db))$
    ///
    /// $M(d, n, b) = O(d^2 (d + n) b)$
    ///
    /// where $T$ is time, $M$ is additional memory, $d$ is the height of the matrix, $n$ is its
    /// width, and $b$ is the maximum number of significant bits of its elements.
    ///
    /// # Panics
    /// Panics if the rows are linearly dependent.
    ///
    /// # Examples
    /// ```
    /// use core::str::FromStr;
    /// use malachite_base::num::linear_algebra::lll::LllParams;
    /// use malachite_nz::integer_matrix::IntegerMatrix;
    ///
    /// let mut a = IntegerMatrix::from_str("[1, 1, 1; -1, 0, 2; 3, 5, 6]").unwrap();
    /// a.lll_reduce_storjohann_ulll_assign(LllParams::default(), 2);
    /// assert_eq!(a.to_string(), "[0, 1, 0; 1, 0, 1; -1, 0, 2]");
    /// ```
    ///
    /// This is equivalent to `fmpz_lll_storjohann_ulll` from `fmpz_lll/storjohann_ulll.c`, FLINT
    /// 3.7.0-dev, for a basis, except that Storjohann's modulus is computed exactly, as in
    /// [`lll_reduce_storjohann_assign`](IntegerMatrix::lll_reduce_storjohann_assign).
    pub fn lll_reduce_storjohann_ulll_assign(&mut self, params: LllParams, new_size: u64) {
        assert!(
            lll_storjohann_ulll(self, new_size, params),
            "the rows of the matrix must be linearly independent"
        );
    }
}
