// Copyright © 2026 Mikhail Hogrefe
//
// This file is part of Malachite.
//
// Malachite is free software: you can redistribute it and/or modify it under the terms of the GNU
// Lesser General Public License (LGPL) as published by the Free Software Foundation; either version
// 3 of the License, or (at your option) any later version. See <https://www.gnu.org/licenses/>.

use crate::rational_matrix::RationalMatrix;
use alloc::vec::Vec;
use malachite_base::matrix::Matrix;
use malachite_base::num::basic::traits::Zero;
use malachite_base::num::modular::traits::{Mod, ModInverse, ModMul, ModNeg};
use malachite_nz::natural::Natural;
use malachite_nz::natural_matrix::NaturalMatrix;

impl RationalMatrix {
    /// Reduces every element of a [`RationalMatrix`] modulo a [`Natural`] $m$, returning a
    /// [`NaturalMatrix`] of residues, or `None` if some element's denominator is not invertible
    /// modulo $m$.
    ///
    /// An element $n/d$ in lowest terms becomes the residue $r$ in $[0, m)$ with $n \equiv rd \pmod
    /// m$, which exists exactly when $d$ and $m$ are coprime. The result has the shape of the
    /// input. Modulo 1, every residue is 0. This is FLINT's `fmpq_mat_get_fmpz_mat_mod_fmpz`,
    /// except that FLINT does not report a denominator that is not invertible and leaves the
    /// corresponding entry undefined.
    ///
    /// $$
    /// f(A, m) = R, \quad \text{where} \quad R_{ij} \equiv A_{ij} \pmod m \quad \text{and} \quad 0
    /// \leq R_{ij} < m.
    /// $$
    ///
    /// # Worst-case complexity
    /// $T(n, k) = O(k n \log^2 n \log\log n)$
    ///
    /// $M(n) = O(n \log n)$
    ///
    /// where $T$ is time, $M$ is additional memory, $n$ is the maximum number of bits of the
    /// elements' numerators and denominators and of $m$, and $k$ is the number of elements.
    ///
    /// # Panics
    /// Panics if $m$ is zero.
    ///
    /// # Examples
    /// ```
    /// use core::str::FromStr;
    /// use malachite_nz::natural::Natural;
    /// use malachite_q::rational_matrix::RationalMatrix;
    ///
    /// let a = RationalMatrix::from_str("[1/2, -2/3; 5, 1/4]").unwrap();
    /// assert_eq!(
    ///     a.mod_natural(&Natural::from(7u32)).unwrap().to_string(),
    ///     "[4, 4; 5, 2]"
    /// );
    /// // 2 has no inverse modulo 6.
    /// assert_eq!(a.mod_natural(&Natural::from(6u32)), None);
    /// ```
    pub fn mod_natural(&self, m: &Natural) -> Option<NaturalMatrix> {
        assert_ne!(*m, 0u32, "the modulus must be nonzero");
        let (height, width) = (self.height(), self.width());
        if *m == 1u32 {
            return Some(NaturalMatrix::zero(height, width));
        }
        // Consecutive elements often share a denominator, so the last inverse is kept.
        let mut last_d: Option<&Natural> = None;
        let mut inverse = Natural::ZERO;
        let mut residues = Vec::with_capacity(self.elements.len());
        for x in &self.elements {
            let d = x.denominator_ref();
            if last_d != Some(d) {
                let d_mod = d.mod_op(m);
                if d_mod == 0u32 {
                    return None;
                }
                inverse = d_mod.mod_inverse(m)?;
                last_d = Some(d);
            }
            let r = x.numerator_ref().mod_op(m).mod_mul(&inverse, m);
            residues.push(if *x < 0u32 && r != 0u32 {
                r.mod_neg(m)
            } else {
                r
            });
        }
        Some(NaturalMatrix::from_owned_elements(height, width, residues))
    }
}
