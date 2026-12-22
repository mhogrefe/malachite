// Copyright © 2026 Mikhail Hogrefe
//
// This file is part of Malachite.
//
// Malachite is free software: you can redistribute it and/or modify it under the terms of the GNU
// Lesser General Public License (LGPL) as published by the Free Software Foundation; either version
// 3 of the License, or (at your option) any later version. See <https://www.gnu.org/licenses/>.

use crate::num::conversion::traits::WrappingFrom;
use alloc::vec;
use alloc::vec::Vec;
use core::cmp::Ordering;
use core::ops::Range;

/// What every matrix type has in common: a matrix of a fixed height and width, stored as its
/// elements in row-major order.
///
/// The functions here are the ones whose meaning does not depend on what the elements are. Each
/// implementation documents its own complexity and gives its own examples.
///
/// Heights, widths, and indices are [`u64`]s, as the dimensions and indices of
/// [`Vector`](crate::vector::Vector)s are; only [`Index`](core::ops::Index) takes [`usize`]s.
pub trait Matrix: Sized {
    /// The type of an element.
    type Element;

    /// Creates a matrix with the given height and width from a slice of its elements in row-major
    /// order: the first row, then the second, and so on.
    fn from_elements(height: u64, width: u64, xs: &[Self::Element]) -> Self
    where
        Self::Element: Clone;

    /// Creates a matrix with the given height and width from a [`Vec`] of its elements in row-major
    /// order, taking ownership of the [`Vec`].
    fn from_owned_elements(height: u64, width: u64, xs: Vec<Self::Element>) -> Self;

    /// Creates a matrix with the given height and width from a slice of its elements in
    /// column-major order: the first column, then the second, and so on.
    fn from_elements_column_major(height: u64, width: u64, xs: &[Self::Element]) -> Self
    where
        Self::Element: Clone;

    /// Creates a matrix with the given height and width from a [`Vec`] of its elements in
    /// column-major order, taking ownership of the [`Vec`].
    fn from_owned_elements_column_major(height: u64, width: u64, xs: Vec<Self::Element>) -> Self;

    /// Creates a matrix from a slice of its rows, each a slice of elements. The height is the
    /// number of rows and the width is their common length; with no rows, the matrix is 0-by-0.
    fn from_row_slices(rows: &[&[Self::Element]]) -> Self
    where
        Self::Element: Clone;

    /// Returns the zero matrix of a given height and width: every element is 0.
    fn zero(height: u64, width: u64) -> Self;

    /// Returns the identity matrix of a given size: the square matrix whose diagonal elements are 1
    /// and whose other elements are 0.
    fn identity(size: u64) -> Self;

    /// Returns the rectangular identity matrix of a given height and width: the matrix whose
    /// element in row $i$ and column $j$ is 1 if $i = j$ and 0 otherwise.
    ///
    /// It is the identity matrix of the smaller dimension, padded with zero rows or columns; when
    /// the height equals the width it is [`identity`](Self::identity).
    fn rectangular_identity(height: u64, width: u64) -> Self;

    /// Returns a standard basis matrix, also called a matrix unit: the matrix of a given height and
    /// width whose element in row `i` and column `j` is 1 and whose other elements are 0.
    fn standard_basis_matrix(height: u64, width: u64, i: u64, j: u64) -> Self;

    /// Returns a matrix's elements in row-major order as a [`Vec`], cloning them.
    fn to_elements(&self) -> Vec<Self::Element>
    where
        Self::Element: Clone;

    /// Returns a matrix's elements in row-major order as a [`Vec`], taking ownership of the matrix.
    ///
    /// The [`Vec`] is what [`from_owned_elements`](Self::from_owned_elements) would take back,
    /// together with the height and width.
    fn into_elements(self) -> Vec<Self::Element>;

    /// Returns a reference to a matrix's elements in row-major order, as a slice.
    fn elements_ref(&self) -> &[Self::Element];

    /// Returns the height of a matrix: the number of its rows.
    fn height(&self) -> u64;

    /// Returns the width of a matrix: the number of its columns.
    fn width(&self) -> u64;

    /// Determines whether a matrix is square, that is, whether its height equals its width.
    fn is_square(&self) -> bool;

    /// Determines whether every element of a matrix is zero. This includes every matrix with no
    /// elements.
    fn is_zero(&self) -> bool;

    /// Determines whether a matrix is empty, that is, whether it has no elements. A matrix is empty
    /// exactly when its height or its width is zero.
    fn is_empty(&self) -> bool;

    /// Determines whether every element in row `i` of a matrix is zero. Every row of a matrix with
    /// no columns qualifies.
    fn is_zero_row(&self, i: u64) -> bool;

    /// Determines whether rows `i` and `j` of a matrix are equal. A row always equals itself.
    fn equal_rows(&self, i: u64, j: u64) -> bool;

    /// Determines whether columns `i` and `j` of a matrix are equal. A column always equals itself.
    fn equal_columns(&self, i: u64, j: u64) -> bool;

    /// Determines whether a matrix is an identity matrix: a square matrix whose diagonal elements
    /// are 1 and whose other elements are 0. This includes the 0-by-0 matrix.
    fn is_identity(&self) -> bool;

    /// Determines whether a matrix is a rectangular identity matrix: whether its element in row $i$
    /// and column $j$ is 1 if $i = j$ and 0 otherwise. The matrix need not be square, and every
    /// matrix with no elements qualifies.
    ///
    /// A matrix is an identity matrix exactly when it is square and a rectangular identity matrix.
    fn is_rectangular_identity(&self) -> bool;

    /// Determines whether a matrix is a standard basis matrix, returning the row and column of its
    /// 1 if it is.
    ///
    /// A standard basis matrix has a single element equal to 1 and every other element 0, as
    /// [`standard_basis_matrix`](Self::standard_basis_matrix) builds. Returns `None` for every
    /// other matrix, including the zero matrices and the matrices with no elements. When it returns
    /// `Some((i, j))`, the matrix equals `standard_basis_matrix(self.height(), self.width(), i,
    /// j)`.
    fn standard_basis_index(&self) -> Option<(u64, u64)>;

    /// Returns the number of significant bits of a matrix's height, together with whether any of
    /// its elements is negative.
    ///
    /// The bit count is the largest bit length of any element's height (for an integer, its
    /// absolute value), or 0 for a matrix with no elements; this is what
    /// [`Vector::max_bits`](crate::vector::Vector::max_bits) returns for a vector.
    fn max_bits(&self) -> (u64, bool);

    /// Determines whether a matrix is symmetric: square, and equal to its transpose.
    fn is_symmetric(&self) -> bool;

    /// Determines whether a matrix is skew-symmetric: square, and equal to the negative of its
    /// transpose. The diagonal of a skew-symmetric matrix is zero, and a matrix whose elements
    /// cannot be negative is skew-symmetric only if it is a square zero matrix.
    fn is_skew_symmetric(&self) -> bool;

    /// Determines whether a matrix is diagonal: every element off the diagonal, that is, in row $i$
    /// and column $j$ with $i \neq j$, is zero. The matrix need not be square.
    fn is_diagonal(&self) -> bool;

    /// Determines whether a matrix is upper triangular: every element below the diagonal, that is,
    /// in row $i$ and column $j$ with $i > j$, is zero. The matrix need not be square.
    fn is_upper_triangular(&self) -> bool;

    /// Determines whether a matrix is lower triangular: every element above the diagonal, that is,
    /// in row $i$ and column $j$ with $i < j$, is zero. The matrix need not be square.
    fn is_lower_triangular(&self) -> bool;

    /// Sets every element of a matrix to zero, keeping its height and width.
    fn set_zero(&mut self);

    /// Returns the transpose of a matrix, whose rows are the columns of the original.
    fn transpose(&self) -> Self;

    /// Replaces a matrix with its transpose, whose rows are the columns of the original.
    fn transpose_assign(&mut self);

    /// Swaps two rows of a matrix. Swapping a row with itself does nothing.
    fn swap_rows(&mut self, i: u64, j: u64);

    /// Swaps two columns of a matrix. Swapping a column with itself does nothing.
    fn swap_columns(&mut self, i: u64, j: u64);

    /// Reverses the order of the rows of a matrix: row $i$ of an $h$-row matrix becomes row $h - 1
    /// - i$.
    fn reverse_rows(&mut self);

    /// Reverses the order of the columns of a matrix: column $j$ of a $w$-column matrix becomes
    /// column $w - 1 - j$.
    fn reverse_columns(&mut self);

    /// Permutes the rows of a matrix: row $i$ of the result is row `perm[i]` of the original.
    ///
    /// The rows are moved, not cloned: each cycle of the permutation is carried out by swapping
    /// rows.
    ///
    /// # Worst-case complexity
    /// $T(n, h) = O(n + h)$
    ///
    /// $M(h) = O(h)$
    ///
    /// where $T$ is time, $M$ is additional memory, $n$ is the number of elements, and $h$ is the
    /// height of the matrix.
    ///
    /// # Panics
    /// Panics if `perm` is not a permutation of the row indices: if its length is not the height,
    /// or if it contains an index out of range or the same index twice.
    ///
    /// # Examples
    /// ```
    /// use core::str::FromStr;
    /// use malachite_base::matrix::Matrix;
    /// use malachite_base::unsigned_matrix::UnsignedMatrix;
    ///
    /// let mut a = UnsignedMatrix::<u64>::from_str("[1, 2; 3, 4; 5, 6]").unwrap();
    /// a.permute_rows(&[1, 2, 0]);
    /// assert_eq!(a.to_string(), "[3, 4; 5, 6; 1, 2]");
    /// ```
    ///
    /// This is equivalent to `nmod_mat_permute_rows` from `nmod_mat/permute_rows.c`, FLINT
    /// 3.7.0-dev, with a null `perm_store`.
    fn permute_rows(&mut self, perm: &[u64]) {
        let height = usize::wrapping_from(self.height());
        assert_eq!(perm.len(), height, "the permutation has the wrong length");
        let mut seen = vec![false; height];
        for &p in perm {
            let p = usize::wrapping_from(p);
            assert!(p < height && !seen[p], "not a permutation of the rows");
            seen[p] = true;
        }
        // Each cycle is followed from its smallest unvisited index; `seen` now marks the rows still
        // to be placed.
        for i in 0..height {
            if !seen[i] {
                continue;
            }
            seen[i] = false;
            let mut j = i;
            loop {
                let k = usize::wrapping_from(perm[j]);
                if k == i {
                    break;
                }
                self.swap_rows(u64::wrapping_from(j), u64::wrapping_from(k));
                seen[k] = false;
                j = k;
            }
        }
    }

    /// Returns the window of a matrix made of the given ranges of rows and columns, as a new
    /// matrix, cloning its elements.
    ///
    /// The element of the window in row $i$ and column $j$ is the element of the matrix in row
    /// `rows.start` $+ i$ and column `columns.start` $+ j$.
    fn window(&self, rows: Range<u64>, columns: Range<u64>) -> Self
    where
        Self::Element: Clone;

    /// Returns the window of a matrix made of the given ranges of rows and columns, as a new
    /// matrix, taking ownership of the matrix and reusing its storage.
    ///
    /// The result equals what [`window`](Self::window) returns.
    fn into_window(self, rows: Range<u64>, columns: Range<u64>) -> Self;

    /// Returns the matrix obtained by deleting row `i` and column `j`, cloning the other elements.
    ///
    /// The determinant of the result, for a square matrix, is the minor of the matrix at row `i`
    /// and column `j`.
    fn without_row_and_column(&self, i: u64, j: u64) -> Self
    where
        Self::Element: Clone;

    /// Returns the matrix obtained by deleting row `i` and column `j`, taking ownership of the
    /// matrix and reusing its storage.
    ///
    /// The result equals what [`without_row_and_column`](Self::without_row_and_column) returns.
    fn into_without_row_and_column(self, i: u64, j: u64) -> Self;

    /// Overwrites a window of a matrix with the elements of another matrix, cloning them.
    ///
    /// The window starts in row `i` and column `j` and has the shape of `w`: the element of the
    /// matrix in row `i` $+ k$ and column `j` $+ l$ becomes the element of `w` in row $k$ and
    /// column $l$. This is the inverse of [`window`](Self::window).
    fn set_window(&mut self, i: u64, j: u64, w: &Self)
    where
        Self::Element: Clone;

    /// Overwrites a window of a matrix with the elements of another matrix, taking ownership of the
    /// other matrix.
    ///
    /// The result equals what [`set_window`](Self::set_window) produces.
    fn set_window_owned(&mut self, i: u64, j: u64, w: Self);

    /// Returns the vertical concatenation of two matrices of the same width, cloning their
    /// elements: the rows of `self` followed by the rows of `other`.
    fn concat_vertical(&self, other: &Self) -> Self
    where
        Self::Element: Clone;

    /// Returns the vertical concatenation of two matrices of the same width, taking ownership of
    /// both: the rows of `self` followed by the rows of `other`.
    ///
    /// The result equals what [`concat_vertical`](Self::concat_vertical) returns.
    fn into_concat_vertical(self, other: Self) -> Self;

    /// Returns the horizontal concatenation of two matrices of the same height, cloning their
    /// elements: each row of the result is the corresponding row of `self` followed by the
    /// corresponding row of `other`.
    fn concat_horizontal(&self, other: &Self) -> Self
    where
        Self::Element: Clone;

    /// Returns the horizontal concatenation of two matrices of the same height, taking ownership of
    /// both: each row of the result is the corresponding row of `self` followed by the
    /// corresponding row of `other`.
    ///
    /// The result equals what [`concat_horizontal`](Self::concat_horizontal) returns.
    fn into_concat_horizontal(self, other: Self) -> Self;

    /// Partitions the columns of a matrix into classes of equal columns, returning the class of
    /// each column and the number of classes.
    ///
    /// The classes are numbered from 0 in order of first appearance: column 0 is in class 0, and
    /// each column that differs from all the columns before it starts the next class. So two
    /// columns are in the same class exactly when they are equal, and the classes are $0, 1,
    /// \ldots, p - 1$, where $p$ is the number of classes. A matrix with no columns has no classes,
    /// and the columns of a matrix with no rows are all equal.
    ///
    /// The columns are sorted lexicographically, so that equal columns become adjacent, and the
    /// runs of equal columns are then numbered.
    ///
    /// # Worst-case complexity
    /// $T(m, n) = O(mn \log n)$
    ///
    /// $M(n) = O(n)$
    ///
    /// where $T$ is time, $M$ is additional memory, $m$ is the height of the matrix, $n$ is its
    /// width, and comparing two elements takes constant time; for elements of unbounded size, a
    /// comparison costs up to the size of the smaller element.
    ///
    /// # Examples
    /// ```
    /// use core::str::FromStr;
    /// use malachite_base::matrix::Matrix;
    /// use malachite_base::unsigned_matrix::UnsignedMatrix;
    ///
    /// let a = UnsignedMatrix::<u8>::from_str("[1, 2, 1, 3, 2; 4, 5, 4, 6, 5]").unwrap();
    /// assert_eq!(a.column_partition(), (vec![0, 1, 0, 2, 1], 3));
    ///
    /// let a = UnsignedMatrix::<u8>::from_str("[]_{0,3}").unwrap();
    /// assert_eq!(a.column_partition(), (vec![0, 0, 0], 1));
    ///
    /// let a = UnsignedMatrix::<u8>::from_str("[]_{2,0}").unwrap();
    /// assert_eq!(a.column_partition(), (vec![], 0));
    /// ```
    ///
    /// This is equivalent to `fmpz_mat_col_partition` from `fmpz_mat/col_partition.c`, FLINT
    /// 3.7.0-dev, with `short_circuit` set to 0, except that FLINT numbers the classes from 1 in an
    /// order that depends on a hash of the columns.
    #[inline]
    fn column_partition(&self) -> (Vec<u64>, u64)
    where
        Self::Element: Ord,
    {
        column_partition_helper(self.elements_ref(), self.height(), self.width(), u64::MAX).unwrap()
    }

    /// Partitions the columns of a matrix into classes of equal columns, as
    /// [`column_partition`](Self::column_partition) does, unless there are more than `max_classes`
    /// classes, in which case it returns `None`.
    ///
    /// With `max_classes` equal to the height of the matrix, this returns `None` when there are
    /// more classes than rows, as FLINT's `short_circuit` option does.
    ///
    /// # Worst-case complexity
    /// $T(m, n) = O(mn \log n)$
    ///
    /// $M(n) = O(n)$
    ///
    /// where $T$ is time, $M$ is additional memory, $m$ is the height of the matrix, $n$ is its
    /// width, and comparing two elements takes constant time; for elements of unbounded size, a
    /// comparison costs up to the size of the smaller element.
    ///
    /// # Examples
    /// ```
    /// use core::str::FromStr;
    /// use malachite_base::matrix::Matrix;
    /// use malachite_base::unsigned_matrix::UnsignedMatrix;
    ///
    /// let a = UnsignedMatrix::<u8>::from_str("[1, 2, 1, 3, 2; 4, 5, 4, 6, 5]").unwrap();
    /// assert_eq!(
    ///     a.checked_column_partition(3),
    ///     Some((vec![0, 1, 0, 2, 1], 3))
    /// );
    /// assert_eq!(a.checked_column_partition(2), None);
    /// ```
    ///
    /// This is equivalent to `fmpz_mat_col_partition` from `fmpz_mat/col_partition.c`, FLINT
    /// 3.7.0-dev, with `short_circuit` set to 1 and `max_classes` equal to the height of the
    /// matrix, except that FLINT numbers the classes from 1 in an order that depends on a hash of
    /// the columns, and returns 0 where Malachite returns `None`.
    #[inline]
    fn checked_column_partition(&self, max_classes: u64) -> Option<(Vec<u64>, u64)>
    where
        Self::Element: Ord,
    {
        column_partition_helper(
            self.elements_ref(),
            self.height(),
            self.width(),
            max_classes,
        )
    }
}

// The classes of equal columns of the matrix with row-major elements `xs`, numbered in order of
// first appearance, and their number, or `None` if there are more than `max_classes` of them.
fn column_partition_helper<E: Ord>(
    xs: &[E],
    height: u64,
    width: u64,
    max_classes: u64,
) -> Option<(Vec<u64>, u64)> {
    // The dimensions fit in a usize, since the matrix has height * width elements in memory.
    let height = usize::wrapping_from(height);
    let width = usize::wrapping_from(width);
    if width == 0 {
        return Some((Vec::new(), 0));
    }
    let compare = |&a: &usize, &b: &usize| {
        (0..height)
            .map(|i| xs[i * width + a].cmp(&xs[i * width + b]))
            .find(|o| *o != Ordering::Equal)
            .unwrap_or(Ordering::Equal)
    };
    // The columns in sorted order; equal columns are adjacent.
    let mut order: Vec<usize> = (0..width).collect();
    order.sort_unstable_by(compare);
    // `run[j]` is the index of the run of equal columns that contains column j.
    let mut run = vec![0; width];
    let mut runs = 1;
    for k in 1..width {
        if compare(&order[k - 1], &order[k]) != Ordering::Equal {
            runs += 1;
        }
        run[order[k]] = runs - 1;
    }
    if runs > max_classes {
        return None;
    }
    // Number the runs in order of first appearance.
    let mut label = vec![u64::MAX; usize::wrapping_from(runs)];
    let mut next = 0;
    let classes = run
        .into_iter()
        .map(|r| {
            let l = &mut label[usize::wrapping_from(r)];
            if *l == u64::MAX {
                *l = next;
                next += 1;
            }
            *l
        })
        .collect();
    Some((classes, runs))
}
