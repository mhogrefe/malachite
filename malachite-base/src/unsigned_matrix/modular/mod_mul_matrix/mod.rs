// Copyright © 2026 Mikhail Hogrefe
//
// Uses code adapted from the FLINT Library.
//
//      Copyright © 2010 Fredrik Johansson
//
//      Copyright © 2020 William Hart
//
//      Copyright © 2020 Daniel Schultz
//
// This file is part of Malachite.
//
// Malachite is free software: you can redistribute it and/or modify it under the terms of the GNU
// Lesser General Public License (LGPL) as published by the Free Software Foundation; either version
// 3 of the License, or (at your option) any later version. See <https://www.gnu.org/licenses/>.

use crate::num::basic::integers::PrimitiveInt;
use crate::num::basic::unsigneds::PrimitiveUnsigned;
use crate::num::modular::traits::{ModIsReduced, ModMul, ModMulAssign};
use crate::unsigned_matrix::UnsignedMatrix;
use crate::unsigned_matrix::modular::mod_mul_matrix::classical::{
    Strides, matrix_mod_mul_classical_op, matrix_mod_mul_classical_op_strided,
};
use crate::unsigned_matrix::modular::mod_mul_matrix::strassen::{block, matrix_mod_mul_strassen};
use alloc::vec;
use alloc::vec::Vec;

/// The classical algorithm.
pub mod classical;
/// Strassen's algorithm.
pub mod strassen;

// The shape of a matrix product: the first factor is `ar` by `br`, and the second is `br` by `bc`.
crate_test_struct! {
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
ProductShape {
    pub ar: usize,
    pub br: usize,
    pub bc: usize,
}}

// What the classical algorithm does with a product: sets the output to it, adds it to the elements
// already in the output, or subtracts it from them.
crate_test_enum! {
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
ModMulOp {
    Set,
    Add,
    Sub,
}}

// The smallest dimension at which the product of two matrices modulo `m` uses Strassen's algorithm
// rather than the classical one: 400 for moduli below 2048 with 64-bit words, and 200 otherwise.
//
// This is the cutoff from `nmod_mat_mul` in `nmod_mat/mul.c`, FLINT 3.6.0.
pub(crate) fn classical_cutoff<T: PrimitiveUnsigned>(m: T) -> usize {
    if T::WIDTH == u64::WIDTH && m < T::wrapping_from(2048u16) {
        400
    } else {
        200
    }
}

// Returns the elements of the product of the matrices with elements `xs` and `ys`, all reduced
// modulo `m`, which must be positive, choosing between the classical algorithm and Strassen's.
//
// This is equivalent to `nmod_mat_mul` from `nmod_mat/mul.c`, FLINT 3.6.0, with one thread and
// without BLAS.
crate_test_fn! {matrix_mod_mul<T: PrimitiveUnsigned>(
    xs: &[T],
    ys: &[T],
    shape: ProductShape,
    m: T,
) -> Vec<T> {
    let ProductShape { ar, br, bc } = shape;
    if ar.min(br).min(bc) < classical_cutoff(m) {
        let mut out = vec![T::ZERO; ar * bc];
        matrix_mod_mul_classical_op(&mut out, ModMulOp::Set, xs, ys, shape, m);
        out
    } else {
        matrix_mod_mul_strassen(xs, ys, shape, m)
    }
}}

// Adds the product of the matrices with elements `xs` and `ys` to the matrix with elements `out`,
// or subtracts it, as `op` says, all reduced modulo `m`, which must be positive; `op` must be `Add`
// or `Sub`. The output and the first matrix may be blocks of larger matrices, with the row strides
// `strides`. Below the cutoff for Strassen's algorithm, the classical algorithm adds or subtracts
// each dot product as it is computed, reading and writing the blocks in place; otherwise, the
// product is computed, from a copy of the first matrix if it is a block, and then added or
// subtracted.
//
// This is equivalent to `nmod_mat_addmul` from `nmod_mat/addmul.c` and `nmod_mat_submul` from
// `nmod_mat/submul.c`, FLINT 3.6.0, with one thread and with the output the same as the matrix that
// is added to or subtracted from.
pub(crate) fn matrix_mod_add_or_sub_mul<T: PrimitiveUnsigned>(
    out: &mut [T],
    op: ModMulOp,
    xs: &[T],
    strides: Strides,
    ys: &[T],
    shape: ProductShape,
    m: T,
) {
    debug_assert_ne!(op, ModMulOp::Set);
    let ProductShape { ar, br, bc } = shape;
    if ar.min(br).min(bc) < classical_cutoff(m) {
        matrix_mod_mul_classical_op_strided(out, op, xs, strides, ys, shape, m);
    } else {
        let product = if strides.xs == br {
            matrix_mod_mul(&xs[..ar * br], ys, shape, m)
        } else {
            matrix_mod_mul(&block(xs, strides.xs, 0..ar, 0..br), ys, shape, m)
        };
        for (i, p_row) in product.chunks_exact(bc).enumerate() {
            let out_row = &mut out[i * strides.out..i * strides.out + bc];
            if op == ModMulOp::Add {
                for (z, &p) in out_row.iter_mut().zip(p_row) {
                    z.mod_add_assign(p, m);
                }
            } else {
                for (z, &p) in out_row.iter_mut().zip(p_row) {
                    z.mod_sub_assign(p, m);
                }
            }
        }
    }
}

// Checks the arguments of a matrix product modulo `m`: `m` is positive, the width of the first
// matrix is the height of the second, and the elements of both are reduced.
fn assert_arguments<T: PrimitiveUnsigned>(a: &UnsignedMatrix<T>, b: &UnsignedMatrix<T>, m: T) {
    assert_ne!(m, T::ZERO, "m cannot be zero");
    assert_eq!(
        a.width, b.height,
        "the width of the first matrix must equal the height of the second"
    );
    assert!(
        a.mod_is_reduced(&m),
        "the first matrix must be reduced mod m, but {a} has an element >= {m}"
    );
    assert!(
        b.mod_is_reduced(&m),
        "the second matrix must be reduced mod m, but {b} has an element >= {m}"
    );
}

const fn product_shape<T: PrimitiveUnsigned>(
    a: &UnsignedMatrix<T>,
    b: &UnsignedMatrix<T>,
) -> ProductShape {
    ProductShape {
        ar: a.height,
        br: b.height,
        bc: b.width,
    }
}

fn mod_mul_matrix<T: PrimitiveUnsigned>(
    a: &UnsignedMatrix<T>,
    b: &UnsignedMatrix<T>,
    m: T,
) -> UnsignedMatrix<T> {
    assert_arguments(a, b, m);
    UnsignedMatrix {
        elements: matrix_mod_mul(&a.elements, &b.elements, product_shape(a, b), m),
        height: a.height,
        width: b.width,
    }
}

fn mod_mul_matrix_assign<T: PrimitiveUnsigned>(
    a: &mut UnsignedMatrix<T>,
    b: &UnsignedMatrix<T>,
    m: T,
) {
    assert_arguments(a, b, m);
    let shape = product_shape(a, b);
    let product = matrix_mod_mul(&a.elements, &b.elements, shape, m);
    // Keep the storage of `a`.
    a.elements.clear();
    a.elements.extend_from_slice(&product);
    a.width = b.width;
}

// Adds `a * b` to `c` modulo `m`, or subtracts it, as `op` says, after checking the arguments: `m`
// is positive, the width of `a` is the height of `b`, `c` has the shape of the product, and the
// elements of all three are reduced.
pub(crate) fn mod_add_or_sub_mul_matrix_assign<T: PrimitiveUnsigned>(
    c: &mut UnsignedMatrix<T>,
    op: ModMulOp,
    a: &UnsignedMatrix<T>,
    b: &UnsignedMatrix<T>,
    m: T,
) {
    assert_arguments(a, b, m);
    assert_eq!(
        (c.height, c.width),
        (a.height, b.width),
        "the matrix that is added to or subtracted from must have the shape of the product"
    );
    assert!(
        c.mod_is_reduced(&m),
        "self must be reduced mod m, but {c} has an element >= {m}"
    );
    let shape = product_shape(a, b);
    let strides = Strides {
        out: shape.bc,
        xs: shape.br,
    };
    matrix_mod_add_or_sub_mul(
        &mut c.elements,
        op,
        &a.elements,
        strides,
        &b.elements,
        shape,
        m,
    );
}

impl<T: PrimitiveUnsigned> ModMul<Self, T> for UnsignedMatrix<T> {
    type Output = Self;

    /// Multiplies two [`UnsignedMatrix`]es modulo a number $m$, taking both by value.
    ///
    /// The elements of both matrices must already be reduced modulo $m$. The product $AB$ of an $h
    /// \times k$ matrix $A$ and a $k \times w$ matrix $B$ is the $h \times w$ matrix whose element
    /// in row $i$ and column $j$ is the dot product of row $i$ of $A$ with column $j$ of $B$,
    /// reduced modulo $m$:
    ///
    /// $$
    /// f(A, B, m)_{ij} = \left ( \sum_{l=0}^{k-1} A_{il}B_{lj} \right ) \bmod m.
    /// $$
    ///
    /// When $k$ is 0, the product is the $h \times w$ zero matrix.
    ///
    /// # Worst-case complexity
    /// $T(h, k, w) = O(hkw)$
    ///
    /// $M(h, k, w) = O(hk + kw + hw)$
    ///
    /// where $T$ is time, $M$ is additional memory, $h$ is the height of the first matrix, $k$ is
    /// its width, and $w$ is the width of the second matrix.
    ///
    /// # Panics
    /// Panics if `m` is zero, if the width of the first matrix is not the height of the second, or
    /// if any element of either is greater than or equal to `m`.
    ///
    /// # Examples
    /// ```
    /// use core::str::FromStr;
    /// use malachite_base::num::modular::traits::ModMul;
    /// use malachite_base::unsigned_matrix::UnsignedMatrix;
    ///
    /// let a = UnsignedMatrix::<u8>::from_str("[1, 2; 3, 4]").unwrap();
    /// let b = UnsignedMatrix::<u8>::from_str("[5, 6; 0, 1]").unwrap();
    /// assert_eq!(a.mod_mul(b, 7).to_string(), "[5, 1; 1, 1]");
    ///
    /// let a = UnsignedMatrix::<u8>::from_str("[1, 2, 3; 4, 5, 6]").unwrap();
    /// let b = UnsignedMatrix::<u8>::from_str("[1, 0; 2, 1; 0, 3]").unwrap();
    /// assert_eq!(a.mod_mul(b, 10).to_string(), "[5, 1; 4, 3]");
    /// ```
    ///
    /// This is equivalent to `nmod_mat_mul` from `nmod_mat/mul.c`, FLINT 3.6.0, with one thread and
    /// without BLAS, except that it panics if the dimensions are incompatible, which FLINT checks
    /// only in debug builds.
    #[inline]
    fn mod_mul(self, other: Self, m: T) -> Self {
        mod_mul_matrix(&self, &other, m)
    }
}

impl<T: PrimitiveUnsigned> ModMul<&Self, T> for UnsignedMatrix<T> {
    type Output = Self;

    /// Multiplies two [`UnsignedMatrix`]es modulo a number $m$, taking the first by value and the
    /// second by reference.
    ///
    /// The elements of both matrices must already be reduced modulo $m$. The product $AB$ of an $h
    /// \times k$ matrix $A$ and a $k \times w$ matrix $B$ is the $h \times w$ matrix whose element
    /// in row $i$ and column $j$ is the dot product of row $i$ of $A$ with column $j$ of $B$,
    /// reduced modulo $m$:
    ///
    /// $$
    /// f(A, B, m)_{ij} = \left ( \sum_{l=0}^{k-1} A_{il}B_{lj} \right ) \bmod m.
    /// $$
    ///
    /// When $k$ is 0, the product is the $h \times w$ zero matrix.
    ///
    /// # Worst-case complexity
    /// $T(h, k, w) = O(hkw)$
    ///
    /// $M(h, k, w) = O(hk + kw + hw)$
    ///
    /// where $T$ is time, $M$ is additional memory, $h$ is the height of the first matrix, $k$ is
    /// its width, and $w$ is the width of the second matrix.
    ///
    /// # Panics
    /// Panics if `m` is zero, if the width of the first matrix is not the height of the second, or
    /// if any element of either is greater than or equal to `m`.
    ///
    /// # Examples
    /// ```
    /// use core::str::FromStr;
    /// use malachite_base::num::modular::traits::ModMul;
    /// use malachite_base::unsigned_matrix::UnsignedMatrix;
    ///
    /// let a = UnsignedMatrix::<u8>::from_str("[1, 2; 3, 4]").unwrap();
    /// let b = UnsignedMatrix::<u8>::from_str("[5, 6; 0, 1]").unwrap();
    /// assert_eq!(a.mod_mul(&b, 7).to_string(), "[5, 1; 1, 1]");
    ///
    /// let a = UnsignedMatrix::<u8>::from_str("[1, 2, 3; 4, 5, 6]").unwrap();
    /// let b = UnsignedMatrix::<u8>::from_str("[1, 0; 2, 1; 0, 3]").unwrap();
    /// assert_eq!(a.mod_mul(&b, 10).to_string(), "[5, 1; 4, 3]");
    /// ```
    ///
    /// This is equivalent to `nmod_mat_mul` from `nmod_mat/mul.c`, FLINT 3.6.0, with one thread and
    /// without BLAS, except that it panics if the dimensions are incompatible, which FLINT checks
    /// only in debug builds.
    #[inline]
    fn mod_mul(self, other: &Self, m: T) -> Self {
        mod_mul_matrix(&self, other, m)
    }
}

impl<T: PrimitiveUnsigned> ModMul<UnsignedMatrix<T>, T> for &UnsignedMatrix<T> {
    type Output = UnsignedMatrix<T>;

    /// Multiplies two [`UnsignedMatrix`]es modulo a number $m$, taking the first by reference and
    /// the second by value.
    ///
    /// The elements of both matrices must already be reduced modulo $m$. The product $AB$ of an $h
    /// \times k$ matrix $A$ and a $k \times w$ matrix $B$ is the $h \times w$ matrix whose element
    /// in row $i$ and column $j$ is the dot product of row $i$ of $A$ with column $j$ of $B$,
    /// reduced modulo $m$:
    ///
    /// $$
    /// f(A, B, m)_{ij} = \left ( \sum_{l=0}^{k-1} A_{il}B_{lj} \right ) \bmod m.
    /// $$
    ///
    /// When $k$ is 0, the product is the $h \times w$ zero matrix.
    ///
    /// # Worst-case complexity
    /// $T(h, k, w) = O(hkw)$
    ///
    /// $M(h, k, w) = O(hk + kw + hw)$
    ///
    /// where $T$ is time, $M$ is additional memory, $h$ is the height of the first matrix, $k$ is
    /// its width, and $w$ is the width of the second matrix.
    ///
    /// # Panics
    /// Panics if `m` is zero, if the width of the first matrix is not the height of the second, or
    /// if any element of either is greater than or equal to `m`.
    ///
    /// # Examples
    /// ```
    /// use core::str::FromStr;
    /// use malachite_base::num::modular::traits::ModMul;
    /// use malachite_base::unsigned_matrix::UnsignedMatrix;
    ///
    /// let a = UnsignedMatrix::<u8>::from_str("[1, 2; 3, 4]").unwrap();
    /// let b = UnsignedMatrix::<u8>::from_str("[5, 6; 0, 1]").unwrap();
    /// assert_eq!((&a).mod_mul(b, 7).to_string(), "[5, 1; 1, 1]");
    ///
    /// let a = UnsignedMatrix::<u8>::from_str("[1, 2, 3; 4, 5, 6]").unwrap();
    /// let b = UnsignedMatrix::<u8>::from_str("[1, 0; 2, 1; 0, 3]").unwrap();
    /// assert_eq!((&a).mod_mul(b, 10).to_string(), "[5, 1; 4, 3]");
    /// ```
    ///
    /// This is equivalent to `nmod_mat_mul` from `nmod_mat/mul.c`, FLINT 3.6.0, with one thread and
    /// without BLAS, except that it panics if the dimensions are incompatible, which FLINT checks
    /// only in debug builds.
    #[inline]
    fn mod_mul(self, other: UnsignedMatrix<T>, m: T) -> UnsignedMatrix<T> {
        mod_mul_matrix(self, &other, m)
    }
}

impl<T: PrimitiveUnsigned> ModMul<&UnsignedMatrix<T>, T> for &UnsignedMatrix<T> {
    type Output = UnsignedMatrix<T>;

    /// Multiplies two [`UnsignedMatrix`]es modulo a number $m$, taking both by reference.
    ///
    /// The elements of both matrices must already be reduced modulo $m$. The product $AB$ of an $h
    /// \times k$ matrix $A$ and a $k \times w$ matrix $B$ is the $h \times w$ matrix whose element
    /// in row $i$ and column $j$ is the dot product of row $i$ of $A$ with column $j$ of $B$,
    /// reduced modulo $m$:
    ///
    /// $$
    /// f(A, B, m)_{ij} = \left ( \sum_{l=0}^{k-1} A_{il}B_{lj} \right ) \bmod m.
    /// $$
    ///
    /// When $k$ is 0, the product is the $h \times w$ zero matrix.
    ///
    /// # Worst-case complexity
    /// $T(h, k, w) = O(hkw)$
    ///
    /// $M(h, k, w) = O(hk + kw + hw)$
    ///
    /// where $T$ is time, $M$ is additional memory, $h$ is the height of the first matrix, $k$ is
    /// its width, and $w$ is the width of the second matrix.
    ///
    /// # Panics
    /// Panics if `m` is zero, if the width of the first matrix is not the height of the second, or
    /// if any element of either is greater than or equal to `m`.
    ///
    /// # Examples
    /// ```
    /// use core::str::FromStr;
    /// use malachite_base::num::modular::traits::ModMul;
    /// use malachite_base::unsigned_matrix::UnsignedMatrix;
    ///
    /// let a = UnsignedMatrix::<u8>::from_str("[1, 2; 3, 4]").unwrap();
    /// let b = UnsignedMatrix::<u8>::from_str("[5, 6; 0, 1]").unwrap();
    /// assert_eq!((&a).mod_mul(&b, 7).to_string(), "[5, 1; 1, 1]");
    ///
    /// let a = UnsignedMatrix::<u8>::from_str("[1, 2, 3; 4, 5, 6]").unwrap();
    /// let b = UnsignedMatrix::<u8>::from_str("[1, 0; 2, 1; 0, 3]").unwrap();
    /// assert_eq!((&a).mod_mul(&b, 10).to_string(), "[5, 1; 4, 3]");
    /// ```
    ///
    /// This is equivalent to `nmod_mat_mul` from `nmod_mat/mul.c`, FLINT 3.6.0, with one thread and
    /// without BLAS, except that it panics if the dimensions are incompatible, which FLINT checks
    /// only in debug builds.
    #[inline]
    fn mod_mul(self, other: &UnsignedMatrix<T>, m: T) -> UnsignedMatrix<T> {
        mod_mul_matrix(self, other, m)
    }
}

impl<T: PrimitiveUnsigned> ModMulAssign<Self, T> for UnsignedMatrix<T> {
    /// Multiplies an [`UnsignedMatrix`] by another modulo a number $m$ in place, taking the second
    /// by value.
    ///
    /// The elements of both matrices must already be reduced modulo $m$. The product $AB$ of an $h
    /// \times k$ matrix $A$ and a $k \times w$ matrix $B$ is the $h \times w$ matrix whose element
    /// in row $i$ and column $j$ is the dot product of row $i$ of $A$ with column $j$ of $B$,
    /// reduced modulo $m$:
    ///
    /// $$
    /// f(A, B, m)_{ij} = \left ( \sum_{l=0}^{k-1} A_{il}B_{lj} \right ) \bmod m.
    /// $$
    ///
    /// When $k$ is 0, the product is the $h \times w$ zero matrix.
    ///
    /// # Worst-case complexity
    /// $T(h, k, w) = O(hkw)$
    ///
    /// $M(h, k, w) = O(hk + kw + hw)$
    ///
    /// where $T$ is time, $M$ is additional memory, $h$ is the height of the first matrix, $k$ is
    /// its width, and $w$ is the width of the second matrix.
    ///
    /// # Panics
    /// Panics if `m` is zero, if the width of the first matrix is not the height of the second, or
    /// if any element of either is greater than or equal to `m`.
    ///
    /// # Examples
    /// ```
    /// use core::str::FromStr;
    /// use malachite_base::num::modular::traits::ModMulAssign;
    /// use malachite_base::unsigned_matrix::UnsignedMatrix;
    ///
    /// let mut a = UnsignedMatrix::<u8>::from_str("[1, 2; 3, 4]").unwrap();
    /// a.mod_mul_assign(UnsignedMatrix::from_str("[0, 1; 1, 0]").unwrap(), 5);
    /// assert_eq!(a.to_string(), "[2, 1; 4, 3]");
    ///
    /// let mut a = UnsignedMatrix::<u8>::from_str("[1, 2, 3; 4, 5, 6]").unwrap();
    /// a.mod_mul_assign(UnsignedMatrix::from_str("[1, 0; 2, 1; 0, 3]").unwrap(), 10);
    /// assert_eq!(a.to_string(), "[5, 1; 4, 3]");
    /// ```
    ///
    /// This is equivalent to `nmod_mat_mul` from `nmod_mat/mul.c`, FLINT 3.6.0, with one thread and
    /// without BLAS, except that it panics if the dimensions are incompatible, which FLINT checks
    /// only in debug builds.
    #[inline]
    fn mod_mul_assign(&mut self, other: Self, m: T) {
        mod_mul_matrix_assign(self, &other, m);
    }
}

impl<T: PrimitiveUnsigned> ModMulAssign<&Self, T> for UnsignedMatrix<T> {
    /// Multiplies an [`UnsignedMatrix`] by another modulo a number $m$ in place, taking the second
    /// by reference.
    ///
    /// The elements of both matrices must already be reduced modulo $m$. The product $AB$ of an $h
    /// \times k$ matrix $A$ and a $k \times w$ matrix $B$ is the $h \times w$ matrix whose element
    /// in row $i$ and column $j$ is the dot product of row $i$ of $A$ with column $j$ of $B$,
    /// reduced modulo $m$:
    ///
    /// $$
    /// f(A, B, m)_{ij} = \left ( \sum_{l=0}^{k-1} A_{il}B_{lj} \right ) \bmod m.
    /// $$
    ///
    /// When $k$ is 0, the product is the $h \times w$ zero matrix.
    ///
    /// # Worst-case complexity
    /// $T(h, k, w) = O(hkw)$
    ///
    /// $M(h, k, w) = O(hk + kw + hw)$
    ///
    /// where $T$ is time, $M$ is additional memory, $h$ is the height of the first matrix, $k$ is
    /// its width, and $w$ is the width of the second matrix.
    ///
    /// # Panics
    /// Panics if `m` is zero, if the width of the first matrix is not the height of the second, or
    /// if any element of either is greater than or equal to `m`.
    ///
    /// # Examples
    /// ```
    /// use core::str::FromStr;
    /// use malachite_base::num::modular::traits::ModMulAssign;
    /// use malachite_base::unsigned_matrix::UnsignedMatrix;
    ///
    /// let mut a = UnsignedMatrix::<u8>::from_str("[1, 2; 3, 4]").unwrap();
    /// a.mod_mul_assign(&UnsignedMatrix::from_str("[0, 1; 1, 0]").unwrap(), 5);
    /// assert_eq!(a.to_string(), "[2, 1; 4, 3]");
    ///
    /// let mut a = UnsignedMatrix::<u8>::from_str("[1, 2, 3; 4, 5, 6]").unwrap();
    /// a.mod_mul_assign(&UnsignedMatrix::from_str("[1, 0; 2, 1; 0, 3]").unwrap(), 10);
    /// assert_eq!(a.to_string(), "[5, 1; 4, 3]");
    /// ```
    ///
    /// This is equivalent to `nmod_mat_mul` from `nmod_mat/mul.c`, FLINT 3.6.0, with one thread and
    /// without BLAS, except that it panics if the dimensions are incompatible, which FLINT checks
    /// only in debug builds.
    #[inline]
    fn mod_mul_assign(&mut self, other: &Self, m: T) {
        mod_mul_matrix_assign(self, other, m);
    }
}
