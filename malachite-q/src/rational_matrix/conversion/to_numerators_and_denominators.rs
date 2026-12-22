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
use malachite_nz::integer::Integer;
use malachite_nz::integer_matrix::IntegerMatrix;
use malachite_nz::natural::Natural;
use malachite_nz::natural_matrix::NaturalMatrix;

impl RationalMatrix {
    /// Splits a [`RationalMatrix`] into a matrix of the [`Integer`] numerators of its elements and
    /// a matrix of their positive [`Natural`] denominators.
    ///
    /// Each element keeps its own denominator, so element $(i, j)$ is the quotient of element $(i,
    /// j)$ of the first matrix by element $(i, j)$ of the second, in lowest terms. Both matrices
    /// have the shape of the input. This is FLINT's `fmpq_mat_get_fmpz_mat_entrywise`. For a single
    /// common denominator, use
    /// [`to_numerators_and_denominator`](RationalMatrix::to_numerators_and_denominator).
    ///
    /// # Worst-case complexity
    /// $T(n) = O(n)$
    ///
    /// $M(n) = O(n)$
    ///
    /// where $T$ is time, $M$ is additional memory, and $n$ is the total number of bits of the
    /// elements' numerators and denominators.
    ///
    /// # Examples
    /// ```
    /// use core::str::FromStr;
    /// use malachite_q::rational_matrix::RationalMatrix;
    ///
    /// let a = RationalMatrix::from_str("[1/2, -2/3; 5, 1/4]").unwrap();
    /// let (ns, ds) = a.to_numerators_and_denominators();
    /// assert_eq!(ns.to_string(), "[1, -2; 5, 1]");
    /// assert_eq!(ds.to_string(), "[2, 3; 1, 4]");
    /// ```
    pub fn to_numerators_and_denominators(&self) -> (IntegerMatrix, NaturalMatrix) {
        let (height, width) = (self.height(), self.width());
        let (numerators, denominators): (Vec<Integer>, Vec<Natural>) = self
            .elements
            .iter()
            .map(|x| {
                (
                    Integer::from_sign_and_abs_ref(*x >= 0u32, x.numerator_ref()),
                    x.denominator_ref().clone(),
                )
            })
            .unzip();
        (
            IntegerMatrix::from_owned_elements(height, width, numerators),
            NaturalMatrix::from_owned_elements(height, width, denominators),
        )
    }

    /// Splits a [`RationalMatrix`] into a matrix of the [`Integer`] numerators of its elements and
    /// a matrix of their positive [`Natural`] denominators, taking the matrix by value.
    ///
    /// This is [`to_numerators_and_denominators`](RationalMatrix::to_numerators_and_denominators),
    /// except that the numerators and denominators are moved out of the elements rather than
    /// cloned.
    ///
    /// # Worst-case complexity
    /// $T(n) = O(n)$
    ///
    /// $M(n) = O(n)$
    ///
    /// where $T$ is time, $M$ is additional memory, and $n$ is the number of elements.
    ///
    /// # Examples
    /// ```
    /// use core::str::FromStr;
    /// use malachite_q::rational_matrix::RationalMatrix;
    ///
    /// let a = RationalMatrix::from_str("[1/2, -2/3; 5, 1/4]").unwrap();
    /// let (ns, ds) = a.into_numerators_and_denominators();
    /// assert_eq!(ns.to_string(), "[1, -2; 5, 1]");
    /// assert_eq!(ds.to_string(), "[2, 3; 1, 4]");
    /// ```
    pub fn into_numerators_and_denominators(self) -> (IntegerMatrix, NaturalMatrix) {
        let (height, width) = (self.height(), self.width());
        let (numerators, denominators): (Vec<Integer>, Vec<Natural>) = self
            .elements
            .into_iter()
            .map(|x| {
                let sign = x >= 0u32;
                let (n, d) = x.into_numerator_and_denominator();
                (Integer::from_sign_and_abs(sign, n), d)
            })
            .unzip();
        (
            IntegerMatrix::from_owned_elements(height, width, numerators),
            NaturalMatrix::from_owned_elements(height, width, denominators),
        )
    }
}
