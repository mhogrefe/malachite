// Copyright © 2026 Mikhail Hogrefe
//
// This file is part of Malachite.
//
// Malachite is free software: you can redistribute it and/or modify it under the terms of the GNU
// Lesser General Public License (LGPL) as published by the Free Software Foundation; either version
// 3 of the License, or (at your option) any later version. See <https://www.gnu.org/licenses/>.

use crate::integer::Integer;
use crate::integer::random::{
    RandomIntegers, StripedRandomIntegers, random_integers, striped_random_integers,
};
use crate::integer_matrix::{IntegerMatrix, shape};
use crate::natural::Natural;
use crate::natural::random::{
    get_random_natural_less_than, get_random_natural_with_bits, get_random_natural_with_up_to_bits,
};
use alloc::vec;
use alloc::vec::Vec;
use core::cmp::min;
use core::iter::{Repeat, repeat};
use malachite_base::matrix::Matrix;
use malachite_base::num::arithmetic::traits::{NegAssign, PowerOf2};
use malachite_base::num::basic::traits::{One, Two, Zero};
use malachite_base::num::conversion::traits::ExactFrom;
use malachite_base::num::factorization::traits::Factor;
use malachite_base::num::logic::traits::LowMask;
use malachite_base::num::random::geometric::{
    GeometricRandomNaturalValues, GeometricRandomSigneds, geometric_random_unsigneds,
};
use malachite_base::num::random::{
    RandomPrimitiveInts, VariableRangeGenerator, random_permutation_with_parity,
    random_primitive_ints,
};
use malachite_base::random::Seed;
use malachite_base::tuples::random::{RandomPairsFromSingle, random_pairs_from_single};

/// Generates random [`IntegerMatrix`]s from an iterator of dimensions and an iterator of elements.
///
/// Each matrix takes its height and width from `dimensions` and then its elements, in row-major
/// order, from `xs`.
///
/// This `struct` is created by [`random_integer_matrices_from_iterator`],
/// [`random_integer_matrices_with_dimensions_from_iterator`], [`random_integer_matrices`],
/// [`random_integer_matrices_with_dimensions`], [`striped_random_integer_matrices`], and
/// [`striped_random_integer_matrices_with_dimensions`],
/// [`random_integer_square_matrices_from_iterator`], [`random_integer_square_matrices`], and
/// [`striped_random_integer_square_matrices`]; see their documentation for more.
#[derive(Clone, Debug)]
pub struct RandomIntegerMatrices<D: Iterator<Item = (u64, u64)>, I: Iterator<Item = Integer>> {
    dimensions: D,
    xs: I,
}

impl<D: Iterator<Item = (u64, u64)>, I: Iterator<Item = Integer>> Iterator
    for RandomIntegerMatrices<D, I>
{
    type Item = IntegerMatrix;

    fn next(&mut self) -> Option<IntegerMatrix> {
        let (height, width) = self.dimensions.next()?;
        Some(IntegerMatrix::from_owned_elements(
            height,
            width,
            (&mut self.xs).take(shape(height, width).2).collect(),
        ))
    }
}

/// The dimensions that the [`IntegerMatrix`] generators of random shape draw on.
pub type RandomMatrixDimensions = RandomPairsFromSingle<GeometricRandomNaturalValues<u64>>;

/// The elements that the unstriped [`IntegerMatrix`] generators draw on.
pub type RandomMatrixElements = RandomIntegers<GeometricRandomSigneds<i64>>;

/// The elements that the striped [`IntegerMatrix`] generators draw on.
pub type StripedRandomMatrixElements = StripedRandomIntegers<GeometricRandomSigneds<i64>>;

/// Generates random [`IntegerMatrix`]s whose elements come from an iterator.
///
/// `xs_gen` is given a seed derived from `seed` and produces the iterator of elements; each matrix
/// takes its elements, in row-major order, from that iterator. This allows any distribution of
/// elements, for example the residues modulo some $m$. The height and width are sampled
/// independently from a geometric distribution with mean `mean_dimension_numerator /
/// mean_dimension_denominator`, so matrices with no rows or no columns are generated with the
/// probability that that distribution gives to 0.
///
/// The iterator produced by `xs_gen` must be infinite, and so is the output.
///
/// # Worst-case complexity per iteration
/// $T(i) = O(n T^\prime(i))$
///
/// $M(i) = O(n M^\prime(i))$
///
/// where $T$ is time, $M$ is additional memory, $i$ is the iteration number, $T^\prime$ and
/// $M^\prime$ are the time and memory functions of the iterator produced by `xs_gen`, and $n$ is
/// the number of elements of the $i$th output.
///
/// # Panics
/// Panics if `mean_dimension_numerator` or `mean_dimension_denominator` are zero, or if, after
/// being reduced to lowest terms, their sum is greater than or equal to $2^{64}$.
///
/// # Examples
/// The elements here are [`Integer`]s from $-8$ to $8$.
/// ```
/// use malachite_base::iterators::prefix_to_string;
/// use malachite_base::random::EXAMPLE_SEED;
/// use malachite_nz::integer::Integer;
/// use malachite_nz::integer::random::uniform_random_integer_inclusive_range;
/// use malachite_nz::integer_matrix::random::random_integer_matrices_from_iterator;
///
/// assert_eq!(
///     prefix_to_string(
///         random_integer_matrices_from_iterator(
///             EXAMPLE_SEED,
///             &|seed| uniform_random_integer_inclusive_range(
///                 seed,
///                 Integer::from(-8),
///                 Integer::from(8)
///             ),
///             2,
///             1
///         ),
///         5
///     ),
///     "[[]_{0,1}, []_{0,11}, []_{2,0}, [-4, 3; -8, 3; 5, 1; 5, 7], []_{6,0}, ...]"
/// );
/// ```
#[inline]
pub fn random_integer_matrices_from_iterator<I: Iterator<Item = Integer>>(
    seed: Seed,
    xs_gen: &dyn Fn(Seed) -> I,
    mean_dimension_numerator: u64,
    mean_dimension_denominator: u64,
) -> RandomIntegerMatrices<RandomMatrixDimensions, I> {
    RandomIntegerMatrices {
        dimensions: random_pairs_from_single(geometric_random_unsigneds(
            seed.fork("dimensions"),
            mean_dimension_numerator,
            mean_dimension_denominator,
        )),
        xs: xs_gen(seed.fork("elements")),
    }
}

/// Generates random [`IntegerMatrix`]s with a given height and width whose elements come from an
/// iterator.
///
/// Each matrix takes its `height * width` elements, in row-major order, from `xs`. This allows any
/// distribution of elements, for example the residues modulo some $m$. If `height` or `width` is 0,
/// the output consists of the matrix of that shape, which has no elements, repeated.
///
/// `xs` must be infinite, and so is the output.
///
/// # Worst-case complexity per iteration
/// $T(i) = O(n T^\prime(i))$
///
/// $M(i) = O(n M^\prime(i))$
///
/// where $T$ is time, $M$ is additional memory, $i$ is the iteration number, $T^\prime$ and
/// $M^\prime$ are the time and memory functions of `xs`, and $n$ is `height * width`.
///
/// # Panics
/// Panics if `height * width` does not fit in a `usize`.
///
/// # Examples
/// The elements here are [`Integer`]s from $-8$ to $8$.
/// ```
/// use malachite_base::iterators::prefix_to_string;
/// use malachite_base::random::EXAMPLE_SEED;
/// use malachite_nz::integer::Integer;
/// use malachite_nz::integer::random::uniform_random_integer_inclusive_range;
/// use malachite_nz::integer_matrix::random::random_integer_matrices_with_dimensions_from_iterator;
///
/// assert_eq!(
///     prefix_to_string(
///         random_integer_matrices_with_dimensions_from_iterator(
///             2,
///             2,
///             uniform_random_integer_inclusive_range(
///                 EXAMPLE_SEED,
///                 Integer::from(-8),
///                 Integer::from(8)
///             )
///         ),
///         5
///     ),
///     "[[-1, 1; 0, 3], [6, 3; -7, -1], [-7, -2; -2, -2], [-1, -3; 4, -1], [7, -1; -1, -3], ...]"
/// );
/// ```
#[inline]
pub fn random_integer_matrices_with_dimensions_from_iterator<I: Iterator<Item = Integer>>(
    height: u64,
    width: u64,
    xs: I,
) -> RandomIntegerMatrices<Repeat<(u64, u64)>, I> {
    shape(height, width);
    RandomIntegerMatrices {
        dimensions: repeat((height, width)),
        xs,
    }
}

/// Generates random [`IntegerMatrix`]s.
///
/// The elements are sampled from [`random_integers`], with a mean bit count of `mean_bits_numerator
/// / mean_bits_denominator`. The height and width are sampled independently from a geometric
/// distribution with mean `mean_dimension_numerator / mean_dimension_denominator`, so matrices with
/// no rows or no columns are generated with the probability that that distribution gives to 0.
///
/// The output length is infinite.
///
/// # Worst-case complexity per iteration
/// $T(i) = O(nb)$
///
/// $M(i) = O(nb)$
///
/// where $T$ is time, $M$ is additional memory, $i$ is the iteration number, $n$ is the number of
/// elements of the $i$th output, and $b$ is `mean_bits_numerator / mean_bits_denominator`.
///
/// # Panics
/// Panics if `mean_bits_numerator` or `mean_bits_denominator` are zero, if
/// `mean_dimension_numerator` or `mean_dimension_denominator` are zero, or if either ratio, after
/// being reduced to lowest terms, has a numerator and denominator whose sum is greater than or
/// equal to $2^{64}$.
///
/// # Examples
/// ```
/// use malachite_base::iterators::prefix_to_string;
/// use malachite_base::random::EXAMPLE_SEED;
/// use malachite_nz::integer_matrix::random::random_integer_matrices;
///
/// assert_eq!(
///     prefix_to_string(random_integer_matrices(EXAMPLE_SEED, 4, 1, 2, 1), 5),
///     "[[]_{0,1}, []_{0,11}, []_{2,0}, [0, 0; -1, 3; -1, -7; 0, 35], []_{6,0}, ...]"
/// );
/// ```
#[inline]
pub fn random_integer_matrices(
    seed: Seed,
    mean_bits_numerator: u64,
    mean_bits_denominator: u64,
    mean_dimension_numerator: u64,
    mean_dimension_denominator: u64,
) -> RandomIntegerMatrices<RandomMatrixDimensions, RandomMatrixElements> {
    random_integer_matrices_from_iterator(
        seed,
        &|seed_2| random_integers(seed_2, mean_bits_numerator, mean_bits_denominator),
        mean_dimension_numerator,
        mean_dimension_denominator,
    )
}

/// Generates random [`IntegerMatrix`]s with a given height and width.
///
/// The elements are sampled from [`random_integers`], with a mean bit count of `mean_bits_numerator
/// / mean_bits_denominator`. If `height` or `width` is 0, the output consists of the matrix of that
/// shape, which has no elements, repeated.
///
/// The output length is infinite.
///
/// # Worst-case complexity per iteration
/// $T(i) = O(nb)$
///
/// $M(i) = O(nb)$
///
/// where $T$ is time, $M$ is additional memory, $i$ is the iteration number, $n$ is `height *
/// width`, and $b$ is `mean_bits_numerator / mean_bits_denominator`.
///
/// # Panics
/// Panics if `height * width` does not fit in a `usize`, if `mean_bits_numerator` or
/// `mean_bits_denominator` are zero, or if, after being reduced to lowest terms, their sum is
/// greater than or equal to $2^{64}$.
///
/// # Examples
/// ```
/// use malachite_base::iterators::prefix_to_string;
/// use malachite_base::random::EXAMPLE_SEED;
/// use malachite_nz::integer_matrix::random::random_integer_matrices_with_dimensions;
///
/// assert_eq!(
///     prefix_to_string(
///         random_integer_matrices_with_dimensions(EXAMPLE_SEED, 2, 3, 4, 1),
///         5
///     ),
///     "[[2, 152, 1; 0, -62, 5282], [0, 28, 4427344568; 79, -11, -7330], [-1, -5667523, 1618; \
///     120, -1, -1006], [-7, -45, -1686; -206, 3, -1], [-1, 2516, 775; 5, 95, 23], ...]"
/// );
/// ```
#[inline]
pub fn random_integer_matrices_with_dimensions(
    seed: Seed,
    height: u64,
    width: u64,
    mean_bits_numerator: u64,
    mean_bits_denominator: u64,
) -> RandomIntegerMatrices<Repeat<(u64, u64)>, RandomMatrixElements> {
    random_integer_matrices_with_dimensions_from_iterator(
        height,
        width,
        random_integers(seed, mean_bits_numerator, mean_bits_denominator),
    )
}

/// Generates random [`IntegerMatrix`]s with striped elements.
///
/// The elements are sampled from [`striped_random_integers`]: each element's bit count has mean
/// `mean_bits_numerator / mean_bits_denominator`, and its bits come in runs whose mean length is
/// `mean_stripe_numerator / mean_stripe_denominator`. A striped element is one whose bits come in
/// long runs, which is what makes the carries and borrows of an arithmetic test interesting.
///
/// The height and width are sampled independently from a geometric distribution with mean
/// `mean_dimension_numerator / mean_dimension_denominator`, so matrices with no rows or no columns
/// are generated with the probability that that distribution gives to 0.
///
/// The output length is infinite.
///
/// # Worst-case complexity per iteration
/// $T(i) = O(nb)$
///
/// $M(i) = O(nb)$
///
/// where $T$ is time, $M$ is additional memory, $i$ is the iteration number, $n$ is the number of
/// elements of the $i$th output, and $b$ is `mean_bits_numerator / mean_bits_denominator`.
///
/// # Panics
/// Panics if `mean_stripe_denominator` is zero, if `mean_stripe_numerator <
/// mean_stripe_denominator`, if `mean_bits_numerator`, `mean_bits_denominator`,
/// `mean_dimension_numerator`, or `mean_dimension_denominator` are zero, or if either of the last
/// two ratios, after being reduced to lowest terms, has a numerator and denominator whose sum is
/// greater than or equal to $2^{64}$.
///
/// # Examples
/// ```
/// use malachite_base::iterators::prefix_to_string;
/// use malachite_base::random::EXAMPLE_SEED;
/// use malachite_nz::integer_matrix::random::striped_random_integer_matrices;
///
/// assert_eq!(
///     prefix_to_string(
///         striped_random_integer_matrices(EXAMPLE_SEED, 16, 1, 4, 1, 2, 1),
///         5
///     ),
///     "[[]_{0,1}, []_{0,11}, []_{2,0}, [0, 0; -1, 3; -1, -7; 0, 48], []_{6,0}, ...]"
/// );
/// ```
#[inline]
pub fn striped_random_integer_matrices(
    seed: Seed,
    mean_stripe_numerator: u64,
    mean_stripe_denominator: u64,
    mean_bits_numerator: u64,
    mean_bits_denominator: u64,
    mean_dimension_numerator: u64,
    mean_dimension_denominator: u64,
) -> RandomIntegerMatrices<RandomMatrixDimensions, StripedRandomMatrixElements> {
    random_integer_matrices_from_iterator(
        seed,
        &|seed_2| {
            striped_random_integers(
                seed_2,
                mean_stripe_numerator,
                mean_stripe_denominator,
                mean_bits_numerator,
                mean_bits_denominator,
            )
        },
        mean_dimension_numerator,
        mean_dimension_denominator,
    )
}

/// Generates random [`IntegerMatrix`]s with a given height and width, with striped elements.
///
/// The elements are striped, as they are in [`striped_random_integer_matrices`]. If `height` or
/// `width` is 0, the output consists of the matrix of that shape, which has no elements, repeated.
///
/// The output length is infinite.
///
/// # Worst-case complexity per iteration
/// $T(i) = O(nb)$
///
/// $M(i) = O(nb)$
///
/// where $T$ is time, $M$ is additional memory, $i$ is the iteration number, $n$ is `height *
/// width`, and $b$ is `mean_bits_numerator / mean_bits_denominator`.
///
/// # Panics
/// Panics if `height * width` does not fit in a `usize`, if `mean_stripe_denominator` is zero, if
/// `mean_stripe_numerator < mean_stripe_denominator`, if `mean_bits_numerator` or
/// `mean_bits_denominator` are zero, or if, after being reduced to lowest terms, their sum is
/// greater than or equal to $2^{64}$.
///
/// # Examples
/// ```
/// use malachite_base::iterators::prefix_to_string;
/// use malachite_base::random::EXAMPLE_SEED;
/// use malachite_nz::integer_matrix::random::striped_random_integer_matrices_with_dimensions;
///
/// assert_eq!(
///     prefix_to_string(
///         striped_random_integer_matrices_with_dimensions(EXAMPLE_SEED, 2, 3, 16, 1, 4, 1),
///         5
///     ),
///     "[[2, 128, 1; 0, -32, 4096], [0, 31, 6442451424; 127, -8, -6145], [-1, -7864320, 1024; 64, \
///     -1, -512], [-7, -32, -1024; -135, 3, -1], [-1, 4095, 512; 6, 127, 19], ...]"
/// );
/// ```
#[inline]
pub fn striped_random_integer_matrices_with_dimensions(
    seed: Seed,
    height: u64,
    width: u64,
    mean_stripe_numerator: u64,
    mean_stripe_denominator: u64,
    mean_bits_numerator: u64,
    mean_bits_denominator: u64,
) -> RandomIntegerMatrices<Repeat<(u64, u64)>, StripedRandomMatrixElements> {
    random_integer_matrices_with_dimensions_from_iterator(
        height,
        width,
        striped_random_integers(
            seed,
            mean_stripe_numerator,
            mean_stripe_denominator,
            mean_bits_numerator,
            mean_bits_denominator,
        ),
    )
}

/// Generates the dimensions of random square matrices: each output is $(n, n)$, with $n$ sampled
/// from a geometric distribution.
///
/// This `struct` is used by [`random_integer_square_matrices_from_iterator`],
/// [`random_integer_square_matrices`], and [`striped_random_integer_square_matrices`]; see their
/// documentation for more.
#[derive(Clone, Debug)]
pub struct RandomSquareMatrixDimensions(GeometricRandomNaturalValues<u64>);

impl Iterator for RandomSquareMatrixDimensions {
    type Item = (u64, u64);

    #[inline]
    fn next(&mut self) -> Option<(u64, u64)> {
        self.0.next().map(|size| (size, size))
    }
}

/// Generates random square [`IntegerMatrix`]s whose elements come from an iterator.
///
/// `xs_gen` is given a seed derived from `seed` and produces the iterator of elements; each matrix
/// takes its elements, in row-major order, from that iterator. This allows any distribution of
/// elements, for example the residues modulo some $m$. The size is sampled from a geometric
/// distribution with mean `mean_size_numerator / mean_size_denominator`, so the 0-by-0 matrix is
/// generated with the probability that that distribution gives to 0.
///
/// The iterator produced by `xs_gen` must be infinite, and so is the output.
///
/// # Worst-case complexity per iteration
/// $T(i) = O(n T^\prime(i))$
///
/// $M(i) = O(n M^\prime(i))$
///
/// where $T$ is time, $M$ is additional memory, $i$ is the iteration number, $T^\prime$ and
/// $M^\prime$ are the time and memory functions of the iterator produced by `xs_gen`, and $n$ is
/// the number of elements of the $i$th output.
///
/// # Panics
/// Panics if `mean_size_numerator` or `mean_size_denominator` are zero, or if, after being reduced
/// to lowest terms, their sum is greater than or equal to $2^{64}$.
///
/// # Examples
/// The elements here are [`Integer`]s from $-8$ to $8$.
/// ```
/// use malachite_base::iterators::prefix_to_string;
/// use malachite_base::random::EXAMPLE_SEED;
/// use malachite_nz::integer::Integer;
/// use malachite_nz::integer::random::uniform_random_integer_inclusive_range;
/// use malachite_nz::integer_matrix::random::random_integer_square_matrices_from_iterator;
///
/// assert_eq!(
///     prefix_to_string(
///         random_integer_square_matrices_from_iterator(
///             EXAMPLE_SEED,
///             &|seed| uniform_random_integer_inclusive_range(
///                 seed,
///                 Integer::from(-8),
///                 Integer::from(8)
///             ),
///             3,
///             2
///         ),
///         5
///     ),
///     "[[]_{0,0}, []_{0,0}, [-4, 3, -8, 3, 5, 1; 5, 7, -7, 6, 4, 2; -6, 5, -4, -1, 2, 1; -1, 3, \
///     -8, 0, -1, 8; 1, 8, -2, 2, -5, -7; 7, -6, 1, 0, 1, 6], []_{0,0}, [-4, -5; 1, 1], ...]"
/// );
/// ```
#[inline]
pub fn random_integer_square_matrices_from_iterator<I: Iterator<Item = Integer>>(
    seed: Seed,
    xs_gen: &dyn Fn(Seed) -> I,
    mean_size_numerator: u64,
    mean_size_denominator: u64,
) -> RandomIntegerMatrices<RandomSquareMatrixDimensions, I> {
    RandomIntegerMatrices {
        dimensions: RandomSquareMatrixDimensions(geometric_random_unsigneds(
            seed.fork("dimensions"),
            mean_size_numerator,
            mean_size_denominator,
        )),
        xs: xs_gen(seed.fork("elements")),
    }
}

/// Generates random square [`IntegerMatrix`]s.
///
/// The elements are sampled from [`random_integers`], with a mean bit count of `mean_bits_numerator
/// / mean_bits_denominator`. The size is sampled from a geometric distribution with mean
/// `mean_size_numerator / mean_size_denominator`, so the 0-by-0 matrix is generated with the
/// probability that that distribution gives to 0.
///
/// The output length is infinite.
///
/// # Worst-case complexity per iteration
/// $T(i) = O(nb)$
///
/// $M(i) = O(nb)$
///
/// where $T$ is time, $M$ is additional memory, $i$ is the iteration number, $n$ is the number of
/// elements of the $i$th output, and $b$ is `mean_bits_numerator / mean_bits_denominator`.
///
/// # Panics
/// Panics if `mean_bits_numerator` or `mean_bits_denominator` are zero, if `mean_size_numerator` or
/// `mean_size_denominator` are zero, or if either ratio, after being reduced to lowest terms, has a
/// numerator and denominator whose sum is greater than or equal to $2^{64}$.
///
/// # Examples
/// ```
/// use malachite_base::iterators::prefix_to_string;
/// use malachite_base::random::EXAMPLE_SEED;
/// use malachite_nz::integer_matrix::random::random_integer_square_matrices;
///
/// assert_eq!(
///     prefix_to_string(random_integer_square_matrices(EXAMPLE_SEED, 4, 1, 3, 2), 5),
///     "[[]_{0,0}, []_{0,0}, [0, 0, -1, 3, -1, -7; 0, 35, 1955, 2354, -1, -34592; 915, -4, -1, \
///     -26, -9, 2; 3, -131, 680, -4, 1, -1; 41, -12, -3598, 3, -3, 0; 0, 30, -4, -40, 1, 0], \
///     []_{0,0}, [3, 743; 60, -1], ...]"
/// );
/// ```
#[inline]
pub fn random_integer_square_matrices(
    seed: Seed,
    mean_bits_numerator: u64,
    mean_bits_denominator: u64,
    mean_size_numerator: u64,
    mean_size_denominator: u64,
) -> RandomIntegerMatrices<RandomSquareMatrixDimensions, RandomMatrixElements> {
    random_integer_square_matrices_from_iterator(
        seed,
        &|seed_2| random_integers(seed_2, mean_bits_numerator, mean_bits_denominator),
        mean_size_numerator,
        mean_size_denominator,
    )
}

/// Generates random square [`IntegerMatrix`]s with striped elements.
///
/// The elements are striped, as they are in [`striped_random_integer_matrices`]. The size is
/// sampled from a geometric distribution with mean `mean_size_numerator / mean_size_denominator`,
/// so the 0-by-0 matrix is generated with the probability that that distribution gives to 0.
///
/// The output length is infinite.
///
/// # Worst-case complexity per iteration
/// $T(i) = O(nb)$
///
/// $M(i) = O(nb)$
///
/// where $T$ is time, $M$ is additional memory, $i$ is the iteration number, $n$ is the number of
/// elements of the $i$th output, and $b$ is `mean_bits_numerator / mean_bits_denominator`.
///
/// # Panics
/// Panics if `mean_stripe_denominator` is zero, if `mean_stripe_numerator <
/// mean_stripe_denominator`, if `mean_bits_numerator`, `mean_bits_denominator`,
/// `mean_size_numerator`, or `mean_size_denominator` are zero, or if either of the last two ratios,
/// after being reduced to lowest terms, has a numerator and denominator whose sum is greater than
/// or equal to $2^{64}$.
///
/// # Examples
/// ```
/// use malachite_base::iterators::prefix_to_string;
/// use malachite_base::random::EXAMPLE_SEED;
/// use malachite_nz::integer_matrix::random::striped_random_integer_square_matrices;
///
/// assert_eq!(
///     prefix_to_string(
///         striped_random_integer_square_matrices(EXAMPLE_SEED, 16, 1, 4, 1, 3, 2),
///         5
///     ),
///     "[[]_{0,0}, []_{0,0}, [0, 0, -1, 3, -1, -7; 0, 48, 1793, 4095, -1, -61440; 512, -7, -1, \
///     -31, -15, 3; 2, -128, 1023, -4, 1, -1; 46, -8, -2048, 2, -3, 0; 0, 31, -4, -32, 1, 0], \
///     []_{0,0}, [2, 512; 32, -1], ...]"
/// );
/// ```
#[inline]
pub fn striped_random_integer_square_matrices(
    seed: Seed,
    mean_stripe_numerator: u64,
    mean_stripe_denominator: u64,
    mean_bits_numerator: u64,
    mean_bits_denominator: u64,
    mean_size_numerator: u64,
    mean_size_denominator: u64,
) -> RandomIntegerMatrices<RandomSquareMatrixDimensions, StripedRandomMatrixElements> {
    random_integer_square_matrices_from_iterator(
        seed,
        &|seed_2| {
            striped_random_integers(
                seed_2,
                mean_stripe_numerator,
                mean_stripe_denominator,
                mean_bits_numerator,
                mean_bits_denominator,
            )
        },
        mean_size_numerator,
        mean_size_denominator,
    )
}

// A random integer whose absolute value has exactly `bits` bits, with a random sign, or 0 if `bits`
// is 0. This is FLINT's `fmpz_randbits`.
fn random_integer_with_bits(
    ranges: &mut VariableRangeGenerator,
    limbs: &mut RandomPrimitiveInts<u64>,
    bits: u64,
) -> Integer {
    let abs = get_random_natural_with_bits(limbs, bits);
    Integer::from_sign_and_abs(ranges.next_bool(), abs)
}

// Places `diagonal` at random positions in a zero matrix of the given shape: element `i` goes to
// row `rows[i]` and column `columns[i]`, for uniformly random permutations `rows` of the rows and
// `columns` of the columns. Returns the matrix and whether the two permutations together are odd.
fn place_permuted_diagonal(
    ranges: &mut VariableRangeGenerator,
    height: u64,
    width: u64,
    diagonal: Vec<Integer>,
) -> (IntegerMatrix, bool) {
    let (h, w, _) = shape(height, width);
    let (rows, rows_odd) = random_permutation_with_parity(ranges, h);
    let (columns, columns_odd) = random_permutation_with_parity(ranges, w);
    let mut m = IntegerMatrix::zero(height, width);
    for (i, x) in diagonal.into_iter().enumerate() {
        m[(rows[i], columns[i])] = x;
    }
    (m, rows_odd != columns_odd)
}

/// Generates random [`IntegerMatrix`]s with a given diagonal, placed at random positions.
///
/// This `struct` is created by [`random_integer_matrices_with_permuted_diagonal`]; see its
/// documentation for more.
#[derive(Clone, Debug)]
pub struct RandomIntegerMatricesWithPermutedDiagonal {
    ranges: VariableRangeGenerator,
    height: u64,
    width: u64,
    diagonal: Vec<Integer>,
}

impl Iterator for RandomIntegerMatricesWithPermutedDiagonal {
    type Item = (IntegerMatrix, bool);

    fn next(&mut self) -> Option<(IntegerMatrix, bool)> {
        Some(place_permuted_diagonal(
            &mut self.ranges,
            self.height,
            self.width,
            self.diagonal.clone(),
        ))
    }
}

/// Generates random [`IntegerMatrix`]s of a given shape whose nonzero elements are a given
/// diagonal, with its rows and columns permuted at random, together with the parity of the
/// permutation.
///
/// Each output starts as the zero matrix with `diagonal[i]` in row $i$ and column $i$, and its rows
/// and columns are then permuted by independent uniformly random permutations. The `bool` is `true`
/// when the two permutations together are odd. For a square matrix whose diagonal has an element
/// for every row, the determinant is then the product of the diagonal elements, negated if the
/// `bool` is `true`.
///
/// The output length is infinite.
///
/// # Worst-case complexity per iteration
/// $T(n, m) = O(n + m)$
///
/// $M(n, m) = O(n + m)$
///
/// where $T$ is time, $M$ is additional memory, $n$ is `height * width`, and $m$ is the total
/// number of bits of the elements of `diagonal`.
///
/// # Panics
/// Panics if `diagonal` has more elements than the smaller of `height` and `width`, or if the
/// number of elements does not fit in a [`usize`].
///
/// # Examples
/// ```
/// use core::str::FromStr;
/// use malachite_base::iterators::prefix_to_string;
/// use malachite_base::random::EXAMPLE_SEED;
/// use malachite_nz::integer::Integer;
/// use malachite_nz::integer_matrix::random::random_integer_matrices_with_permuted_diagonal;
///
/// let diagonal = vec![
///     Integer::from_str("2").unwrap(),
///     Integer::from_str("-3").unwrap(),
///     Integer::from_str("5").unwrap(),
/// ];
/// assert_eq!(
///     prefix_to_string(
///         random_integer_matrices_with_permuted_diagonal(EXAMPLE_SEED, 3, 4, diagonal)
///             .map(|(m, odd)| format!("({m}, {odd})")),
///         3
///     ),
///     "[([0, -3, 0, 0; 0, 0, 0, 5; 2, 0, 0, 0], true), ([0, 2, 0, 0; -3, 0, 0, 0; 0, 0, 5, 0], \
///     true), ([0, 0, 5, 0; 0, -3, 0, 0; 0, 0, 0, 2], false), ...]"
/// );
/// ```
///
/// This is equivalent to `fmpz_mat_randpermdiag` from `fmpz_mat/randpermdiag.c`, FLINT 3.6.0.
pub fn random_integer_matrices_with_permuted_diagonal(
    seed: Seed,
    height: u64,
    width: u64,
    diagonal: Vec<Integer>,
) -> RandomIntegerMatricesWithPermutedDiagonal {
    assert!(
        u64::exact_from(diagonal.len()) <= min(height, width),
        "a diagonal of {} elements does not fit in a {height}-by-{width} matrix",
        diagonal.len()
    );
    shape(height, width);
    RandomIntegerMatricesWithPermutedDiagonal {
        ranges: VariableRangeGenerator::new(seed),
        height,
        width,
        diagonal,
    }
}

/// Generates random [`IntegerMatrix`]s of a given rank.
///
/// This `struct` is created by [`random_integer_matrices_with_rank`]; see its documentation for
/// more.
#[derive(Clone, Debug)]
pub struct RandomIntegerMatricesWithRank {
    ranges: VariableRangeGenerator,
    limbs: RandomPrimitiveInts<u64>,
    height: u64,
    width: u64,
    rank: u64,
    bits: u64,
    up_to: bool,
}

impl Iterator for RandomIntegerMatricesWithRank {
    type Item = IntegerMatrix;

    fn next(&mut self) -> Option<IntegerMatrix> {
        let diagonal = (0..self.rank)
            .map(|_| {
                if self.up_to {
                    let abs = loop {
                        let abs = get_random_natural_with_up_to_bits(&mut self.limbs, self.bits);
                        if abs != 0u32 {
                            break abs;
                        }
                    };
                    Integer::from_sign_and_abs(self.ranges.next_bool(), abs)
                } else {
                    random_integer_with_bits(&mut self.ranges, &mut self.limbs, self.bits)
                }
            })
            .collect();
        Some(place_permuted_diagonal(&mut self.ranges, self.height, self.width, diagonal).0)
    }
}

/// Generates random sparse [`IntegerMatrix`]s of a given shape and rank.
///
/// Each output has exactly `rank` nonzero elements, no two in the same row or column, so its rank
/// is `rank`. Each nonzero element has a random sign and an absolute value with exactly `bits`
/// bits, and they are placed as [`random_integer_matrices_with_permuted_diagonal`] places a
/// diagonal. To turn the outputs into dense matrices of the same rank, pass them to
/// [`random_integer_matrices_from_elementary_operations`].
///
/// The output length is infinite.
///
/// # Worst-case complexity per iteration
/// $T(n, r, b) = O(n + rb)$
///
/// $M(n, r, b) = O(n + rb)$
///
/// where $T$ is time, $M$ is additional memory, $n$ is `height * width`, $r$ is `rank`, and $b$ is
/// `bits`.
///
/// # Panics
/// Panics if `rank` is greater than the smaller of `height` and `width`, if `rank` is positive and
/// `bits` is zero, or if the number of elements does not fit in a [`usize`].
///
/// # Examples
/// ```
/// use malachite_base::iterators::prefix_to_string;
/// use malachite_base::random::EXAMPLE_SEED;
/// use malachite_nz::integer_matrix::random::random_integer_matrices_with_rank;
///
/// assert_eq!(
///     prefix_to_string(
///         random_integer_matrices_with_rank(EXAMPLE_SEED, 3, 4, 2, 3),
///         3
///     ),
///     "[[0, 0, 0, 0; 0, 0, -6, 0; 0, 0, 0, 4], [0, 0, 0, 0; 0, 0, -6, 0; 0, 6, 0, 0], [0, 6, 0, \
///     0; 0, 0, 0, 4; 0, 0, 0, 0], ...]"
/// );
/// ```
///
/// This is equivalent to `fmpz_mat_randrank` from `fmpz_mat/randrank.c`, FLINT 3.6.0, except that
/// the nonzero elements have exactly `bits` bits rather than at most `bits`; for at most `bits`,
/// use [`random_integer_matrices_with_rank_and_up_to_bits`].
pub fn random_integer_matrices_with_rank(
    seed: Seed,
    height: u64,
    width: u64,
    rank: u64,
    bits: u64,
) -> RandomIntegerMatricesWithRank {
    assert!(
        rank <= min(height, width),
        "a {height}-by-{width} matrix cannot have rank {rank}"
    );
    assert!(
        rank == 0 || bits != 0,
        "the nonzero elements of a matrix of positive rank need a positive number of bits"
    );
    shape(height, width);
    RandomIntegerMatricesWithRank {
        ranges: VariableRangeGenerator::new(seed.fork("ranges")),
        limbs: random_primitive_ints(seed.fork("limbs")),
        height,
        width,
        rank,
        bits,
        up_to: false,
    }
}

/// Generates random sparse [`IntegerMatrix`]s of a given shape and rank, whose nonzero elements
/// have at most a given number of bits.
///
/// Each output has exactly `rank` nonzero elements, no two in the same row or column, so its rank
/// is `rank`. Each nonzero element has a random sign and an absolute value chosen uniformly from
/// $[1, 2^b)$, where $b$ is `bits`, and they are placed as
/// [`random_integer_matrices_with_permuted_diagonal`] places a diagonal. To turn the outputs into
/// dense matrices of the same rank, pass them to
/// [`random_integer_matrices_from_elementary_operations`].
///
/// The output length is infinite.
///
/// # Expected complexity per iteration
/// $T(n, r, b) = O(n + rb)$
///
/// $M(n, r, b) = O(n + rb)$
///
/// where $T$ is time, $M$ is additional memory, $n$ is `height * width`, $r$ is `rank`, and $b$ is
/// `bits`.
///
/// # Panics
/// Panics if `rank` is greater than the smaller of `height` and `width`, if `rank` is positive and
/// `bits` is zero, or if the number of elements does not fit in a [`usize`].
///
/// # Examples
/// ```
/// use malachite_base::iterators::prefix_to_string;
/// use malachite_base::random::EXAMPLE_SEED;
/// use malachite_nz::integer_matrix::random::random_integer_matrices_with_rank_and_up_to_bits;
///
/// assert_eq!(
///     prefix_to_string(
///         random_integer_matrices_with_rank_and_up_to_bits(EXAMPLE_SEED, 3, 4, 2, 3),
///         3
///     ),
///     "[[0, 0, 0, 0; 0, 0, -6, 0; 0, 0, 0, 2], [0, 0, 0, 0; 0, 0, -2, 0; 0, 6, 0, 0], [0, 4, 0, 0\
///     ; 0, 0, 0, 7; 0, 0, 0, 0], ...]"
/// );
/// ```
///
/// This is equivalent to `fmpz_mat_randrank` from `fmpz_mat/randrank.c`, FLINT 3.6.0. Like FLINT's
/// `fmpz_randtest_not_zero`, the nonzero elements have at most `bits` bits, though they are
/// distributed differently.
pub fn random_integer_matrices_with_rank_and_up_to_bits(
    seed: Seed,
    height: u64,
    width: u64,
    rank: u64,
    bits: u64,
) -> RandomIntegerMatricesWithRank {
    let mut xs = random_integer_matrices_with_rank(seed, height, width, rank, bits);
    xs.up_to = true;
    xs
}

/// Generates random [`IntegerMatrix`]s with a given determinant.
///
/// This `struct` is created by [`random_integer_matrices_with_determinant`]; see its documentation
/// for more.
#[derive(Clone, Debug)]
pub struct RandomIntegerMatricesWithDeterminant {
    ranges: VariableRangeGenerator,
    size: u64,
    factors: Vec<(Natural, u64)>,
    negative: bool,
    zero: bool,
}

impl Iterator for RandomIntegerMatricesWithDeterminant {
    type Item = IntegerMatrix;

    fn next(&mut self) -> Option<IntegerMatrix> {
        let n = usize::exact_from(self.size);
        if self.zero || n == 0 {
            return Some(IntegerMatrix::zero(self.size, self.size));
        }
        // Spread the prime factors over the diagonal at random.
        let mut diagonal = vec![Natural::ONE; n];
        for (p, e) in &self.factors {
            for _ in 0..*e {
                diagonal[self.ranges.next_less_than(n)] *= p;
            }
        }
        let mut diagonal: Vec<Integer> = diagonal.into_iter().map(Integer::from).collect();
        // An even number of random sign changes leaves the product positive.
        for _ in 0..n << 1 {
            diagonal[self.ranges.next_less_than(n)].neg_assign();
        }
        if self.negative {
            diagonal[0].neg_assign();
        }
        let (mut m, odd) =
            place_permuted_diagonal(&mut self.ranges, self.size, self.size, diagonal);
        // An odd permutation negates the determinant, so negate one nonzero element to undo it.
        if odd {
            m.elements
                .iter_mut()
                .find(|x| **x != 0u32)
                .unwrap()
                .neg_assign();
        }
        Some(m)
    }
}

/// Generates random sparse square [`IntegerMatrix`]s of a given size and determinant.
///
/// Each output is a diagonal matrix with its rows and columns permuted at random, as
/// [`random_integer_matrices_with_permuted_diagonal`] places a diagonal. The prime factors of
/// `determinant`, counted with multiplicity, are distributed at random among the diagonal elements,
/// the signs are chosen at random so that their product has the sign of `determinant`, and one sign
/// is changed when the permutation is odd. The determinant of the output is therefore
/// `determinant`. A zero determinant gives the zero matrix. To turn the outputs into dense matrices
/// with the same determinant, pass them to [`random_integer_matrices_from_elementary_operations`].
///
/// The output length is infinite.
///
/// The determinant is factored once, when the iterator is created; that is the costly step when it
/// has large prime factors.
///
/// # Worst-case complexity per iteration
/// $T(n, m) = O(n^2 + m^2)$
///
/// $M(n, m) = O(n^2 + m)$
///
/// where $T$ is time, $M$ is additional memory, $n$ is `size`, and $m$ is
/// `determinant.significant_bits()`.
///
/// # Panics
/// Panics if `size` is zero and `determinant` is not 1, since the 0-by-0 matrix has determinant 1,
/// or if the number of elements does not fit in a [`usize`].
///
/// # Examples
/// ```
/// use core::str::FromStr;
/// use malachite_base::iterators::prefix_to_string;
/// use malachite_base::random::EXAMPLE_SEED;
/// use malachite_nz::integer::Integer;
/// use malachite_nz::integer_matrix::random::random_integer_matrices_with_determinant;
///
/// assert_eq!(
///     prefix_to_string(
///         random_integer_matrices_with_determinant(
///             EXAMPLE_SEED,
///             3,
///             &Integer::from_str("-60").unwrap()
///         ),
///         3
///     ),
///     "[[6, 0, 0; 0, 0, -5; 0, -2, 0], [-5, 0, 0; 0, -3, 0; 0, 0, -4], [0, 2, 0; 0, 0, 5; -6, \
///     0, 0], ...]"
/// );
/// ```
///
/// This is equivalent to `fmpz_mat_randdet` from `fmpz_mat/randdet.c`, FLINT 3.6.0.
pub fn random_integer_matrices_with_determinant(
    seed: Seed,
    size: u64,
    determinant: &Integer,
) -> RandomIntegerMatricesWithDeterminant {
    assert!(
        size != 0 || *determinant == 1u32,
        "the 0-by-0 matrix has determinant 1, not {determinant}"
    );
    shape(size, size);
    let abs = determinant.unsigned_abs_ref();
    RandomIntegerMatricesWithDeterminant {
        ranges: VariableRangeGenerator::new(seed),
        size,
        factors: if *abs == 0u32 {
            Vec::new()
        } else {
            abs.factor().into_iter().collect()
        },
        negative: *determinant < 0u32,
        zero: *abs == 0u32,
    }
}

/// Applies random elementary row and column operations to [`IntegerMatrix`]s.
///
/// This `struct` is created by [`random_integer_matrices_from_elementary_operations`]; see its
/// documentation for more.
#[derive(Clone, Debug)]
pub struct RandomIntegerMatricesFromElementaryOperations<I: Iterator<Item = IntegerMatrix>> {
    ranges: VariableRangeGenerator,
    xs: I,
    count: u64,
}

impl<I: Iterator<Item = IntegerMatrix>> Iterator
    for RandomIntegerMatricesFromElementaryOperations<I>
{
    type Item = IntegerMatrix;

    fn next(&mut self) -> Option<IntegerMatrix> {
        let mut m = self.xs.next()?;
        let (height, width) = (m.height(), m.width());
        if height == 0 || width == 0 {
            return Some(m);
        }
        for _ in 0..self.count {
            if self.ranges.next_bool() {
                let (i, j) = (
                    self.ranges.next_less_than(height),
                    self.ranges.next_less_than(height),
                );
                if i == j {
                    continue;
                }
                let row_i: Vec<Integer> = m.row_iter(i).cloned().collect();
                if self.ranges.next_bool() {
                    for (y, x) in m.row_iter_mut(j).zip(row_i) {
                        *y += x;
                    }
                } else {
                    for (y, x) in m.row_iter_mut(j).zip(row_i) {
                        *y -= x;
                    }
                }
            } else {
                let (i, j) = (
                    self.ranges.next_less_than(width),
                    self.ranges.next_less_than(width),
                );
                if i == j {
                    continue;
                }
                let column_i: Vec<Integer> = m.column_iter(i).cloned().collect();
                if self.ranges.next_bool() {
                    for (y, x) in m.column_iter_mut(j).zip(column_i) {
                        *y += x;
                    }
                } else {
                    for (y, x) in m.column_iter_mut(j).zip(column_i) {
                        *y -= x;
                    }
                }
            }
        }
        Some(m)
    }
}

/// Applies `count` random elementary row and column operations to each [`IntegerMatrix`] that an
/// iterator generates.
///
/// Each operation chooses, with equal probability, rows or columns, then two of them, $i$ and $j$,
/// uniformly and independently; if they are distinct, it adds row (or column) $i$ to row (or
/// column) $j$, or subtracts it, with equal probability. An operation that picks the same row or
/// column twice is skipped, so at most `count` operations are applied. Such operations preserve the
/// rank, and for a square matrix the determinant, so this turns the sparse outputs of
/// [`random_integer_matrices_with_rank`] and [`random_integer_matrices_with_determinant`] into
/// dense matrices with the same rank or determinant. Matrices with no elements are passed through
/// unchanged.
///
/// The output has the same length as `xs`.
///
/// # Worst-case complexity per iteration
/// $T(n, c) = O(n + cm)$
///
/// $M(n, c) = O(n + cm)$
///
/// where $T$ is time, $M$ is additional memory, $n$ is the total number of bits of the elements of
/// the $i$th output, $c$ is `count`, and $m$ is the total number of bits of its largest row or
/// column.
///
/// # Examples
/// ```
/// use malachite_base::iterators::prefix_to_string;
/// use malachite_base::random::EXAMPLE_SEED;
/// use malachite_nz::integer_matrix::random::{
///     random_integer_matrices_from_elementary_operations, random_integer_matrices_with_rank,
/// };
///
/// assert_eq!(
///     prefix_to_string(
///         random_integer_matrices_from_elementary_operations(
///             EXAMPLE_SEED,
///             random_integer_matrices_with_rank(EXAMPLE_SEED.fork("rank"), 3, 3, 2, 2),
///             10
///         ),
///         3
///     ),
///     "[[-2, 0, 2; -7, -3, 10; -2, 0, 2], [-2, 0, -2; 3, 3, 0; -3, -3, 0], [-2, 11, 2; -2, 2, \
///     2; -2, 5, 2], ...]"
/// );
/// ```
///
/// This is equivalent to `fmpz_mat_randops` from `fmpz_mat/randops.c`, FLINT 3.6.0.
pub fn random_integer_matrices_from_elementary_operations<I: Iterator<Item = IntegerMatrix>>(
    seed: Seed,
    xs: I,
    count: u64,
) -> RandomIntegerMatricesFromElementaryOperations<I> {
    RandomIntegerMatricesFromElementaryOperations {
        ranges: VariableRangeGenerator::new(seed),
        xs,
        count,
    }
}

/// Generates random integer-relation [`IntegerMatrix`]s.
///
/// This `struct` is created by [`random_integer_relation_matrices`]; see its documentation for
/// more.
#[derive(Clone, Debug)]
pub struct RandomIntegerRelationMatrices {
    ranges: VariableRangeGenerator,
    limbs: RandomPrimitiveInts<u64>,
    height: u64,
    bits: u64,
}

impl Iterator for RandomIntegerRelationMatrices {
    type Item = IntegerMatrix;

    fn next(&mut self) -> Option<IntegerMatrix> {
        let (h, w, n) = shape(self.height, self.height + 1);
        let mut elements = vec![Integer::ZERO; n];
        for i in 0..h {
            elements[i * w] =
                random_integer_with_bits(&mut self.ranges, &mut self.limbs, self.bits);
            elements[i * w + i + 1] = Integer::ONE;
        }
        Some(IntegerMatrix::from_owned_elements(
            self.height,
            self.height + 1,
            elements,
        ))
    }
}

/// Generates random [`IntegerMatrix`]s of the shape used to find integer relations by lattice
/// reduction.
///
/// Each output has `height` rows and `height + 1` columns. Its first column consists of random
/// integers whose absolute values have exactly `bits` bits, with random signs, and the remaining
/// columns form the identity matrix:
/// $$
/// \begin{pmatrix}
/// a_0 & 1 & 0 & \cdots & 0 \\\\
/// a_1 & 0 & 1 & \cdots & 0 \\\\
/// \vdots & \vdots & \vdots & \ddots & \vdots \\\\
/// a_{n-1} & 0 & 0 & \cdots & 1
/// \end{pmatrix}.
/// $$
/// If `bits` is zero, the first column is zero.
///
/// The output length is infinite.
///
/// # Worst-case complexity per iteration
/// $T(n, b) = O(n(n + b))$
///
/// $M(n, b) = O(n(n + b))$
///
/// where $T$ is time, $M$ is additional memory, $n$ is `height`, and $b$ is `bits`.
///
/// # Panics
/// Panics if `height + 1` overflows a `u64` or if the number of elements does not fit in a
/// [`usize`].
///
/// # Examples
/// ```
/// use malachite_base::iterators::prefix_to_string;
/// use malachite_base::random::EXAMPLE_SEED;
/// use malachite_nz::integer_matrix::random::random_integer_relation_matrices;
///
/// assert_eq!(
///     prefix_to_string(random_integer_relation_matrices(EXAMPLE_SEED, 3, 10), 3),
///     "[[-694, 1, 0, 0; 664, 0, 1, 0; -690, 0, 0, 1], [990, 1, 0, 0; -674, 0, 1, 0; 956, 0, 0, 1]\
///     , [696, 1, 0, 0; 591, 0, 1, 0; 675, 0, 0, 1], ...]"
/// );
/// ```
///
/// This is equivalent to `fmpz_mat_randintrel` from `fmpz_mat/randintrel.c`, FLINT 3.7.0-dev.
pub fn random_integer_relation_matrices(
    seed: Seed,
    height: u64,
    bits: u64,
) -> RandomIntegerRelationMatrices {
    let width = height
        .checked_add(1)
        .expect("an integer-relation matrix needs one more column than it has rows");
    shape(height, width);
    RandomIntegerRelationMatrices {
        ranges: VariableRangeGenerator::new(seed.fork("ranges")),
        limbs: random_primitive_ints(seed.fork("limbs")),
        height,
        bits,
    }
}

/// Generates random simultaneous Diophantine approximation [`IntegerMatrix`]s.
///
/// This `struct` is created by [`random_simultaneous_diophantine_matrices`]; see its documentation
/// for more.
#[derive(Clone, Debug)]
pub struct RandomSimultaneousDiophantineMatrices {
    ranges: VariableRangeGenerator,
    limbs: RandomPrimitiveInts<u64>,
    size: u64,
    bits: u64,
    first: Integer,
    diagonal: Integer,
}

impl Iterator for RandomSimultaneousDiophantineMatrices {
    type Item = IntegerMatrix;

    fn next(&mut self) -> Option<IntegerMatrix> {
        let (n, _, count) = shape(self.size, self.size);
        let mut elements = vec![Integer::ZERO; count];
        if n != 0 {
            elements[0] = self.first.clone();
            for x in &mut elements[1..n] {
                *x = random_integer_with_bits(&mut self.ranges, &mut self.limbs, self.bits);
            }
            for i in 1..n {
                elements[i * n + i] = self.diagonal.clone();
            }
        }
        Some(IntegerMatrix::from_owned_elements(
            self.size, self.size, elements,
        ))
    }
}

/// Generates random square [`IntegerMatrix`]s of the shape used for simultaneous Diophantine
/// approximation by lattice reduction.
///
/// Each output is `size` by `size` and upper triangular. Its first row is $2^{b'}$, where $b'$ is
/// `bits_2`, followed by random integers whose absolute values have exactly `bits` bits, with
/// random signs; the rest of the diagonal is $2^b$, where $b$ is `bits`, and the remaining elements
/// are zero:
/// $$
/// \begin{pmatrix}
/// 2^{b'} & a_1 & a_2 & \cdots & a_{n-1} \\\\
/// 0 & 2^b & 0 & \cdots & 0 \\\\
/// 0 & 0 & 2^b & \cdots & 0 \\\\
/// \vdots & \vdots & \vdots & \ddots & \vdots \\\\
/// 0 & 0 & 0 & \cdots & 2^b
/// \end{pmatrix}.
/// $$
/// If `size` is zero, the output is the $0 \times 0$ matrix.
///
/// The output length is infinite.
///
/// # Worst-case complexity per iteration
/// $T(n, b, c) = O(n(n + b) + c)$
///
/// $M(n, b, c) = O(n(n + b) + c)$
///
/// where $T$ is time, $M$ is additional memory, $n$ is `size`, $b$ is `bits`, and $c$ is `bits_2`.
///
/// # Panics
/// Panics if the number of elements does not fit in a [`usize`].
///
/// # Examples
/// ```
/// use malachite_base::iterators::prefix_to_string;
/// use malachite_base::random::EXAMPLE_SEED;
/// use malachite_nz::integer_matrix::random::random_simultaneous_diophantine_matrices;
///
/// assert_eq!(
///     prefix_to_string(
///         random_simultaneous_diophantine_matrices(EXAMPLE_SEED, 3, 5, 8),
///         3
///     ),
///     "[[256, -22, 24; 0, 32, 0; 0, 0, 32], [256, -18, 30; 0, 32, 0; 0, 0, 32], [256, -18, 28; 0\
///     , 32, 0; 0, 0, 32], ...]"
/// );
/// ```
///
/// This is equivalent to `fmpz_mat_randsimdioph` from `fmpz_mat/randsimdioph.c`, FLINT 3.7.0-dev,
/// except that the $0 \times 0$ matrix is allowed.
pub fn random_simultaneous_diophantine_matrices(
    seed: Seed,
    size: u64,
    bits: u64,
    bits_2: u64,
) -> RandomSimultaneousDiophantineMatrices {
    shape(size, size);
    RandomSimultaneousDiophantineMatrices {
        ranges: VariableRangeGenerator::new(seed.fork("ranges")),
        limbs: random_primitive_ints(seed.fork("limbs")),
        size,
        bits,
        first: Integer::power_of_2(bits_2),
        diagonal: Integer::power_of_2(bits),
    }
}

/// Generates random NTRU-like [`IntegerMatrix`]s.
///
/// This `struct` is created by [`random_ntru_like_matrices`] and
/// [`random_lower_ntru_like_matrices`]; see their documentation for more.
#[derive(Clone, Debug)]
pub struct RandomNtruLikeMatrices {
    ranges: VariableRangeGenerator,
    limbs: RandomPrimitiveInts<u64>,
    half_size: u64,
    bits: u64,
    q: Integer,
    lower: bool,
}

impl Iterator for RandomNtruLikeMatrices {
    type Item = IntegerMatrix;

    fn next(&mut self) -> Option<IntegerMatrix> {
        let size = self.half_size << 1;
        let (n, _, count) = shape(size, size);
        let d = n >> 1;
        let h: Vec<Integer> = (0..d)
            .map(|_| random_integer_with_bits(&mut self.ranges, &mut self.limbs, self.bits))
            .collect();
        let mut elements = vec![Integer::ZERO; count];
        // The upper form is [I, H; 0, qI] and the lower form is [qI, 0; H, I], where H is the
        // circulant matrix whose element in row i and column j is h[(i + j) mod d].
        let (top, bottom) = if self.lower {
            (self.q.clone(), Integer::ONE)
        } else {
            (Integer::ONE, self.q.clone())
        };
        for i in 0..d {
            elements[i * n + i] = top.clone();
            elements[(i + d) * n + i + d] = bottom.clone();
            for j in 0..d {
                let k = if i + j >= d { i + j - d } else { i + j };
                let position = if self.lower {
                    (i + d) * n + j
                } else {
                    i * n + j + d
                };
                elements[position] = h[k].clone();
            }
        }
        Some(IntegerMatrix::from_owned_elements(size, size, elements))
    }
}

/// Generates random NTRU-like [`IntegerMatrix`]s, with the circulant block above the diagonal.
///
/// Each output is $2d \times 2d$, where $d$ is `half_size`, and has the block form
/// $$
/// \begin{pmatrix} I & H \\\\ 0 & qI \end{pmatrix},
/// $$
/// where $I$ is the $d \times d$ identity matrix and $H$ is the $d \times d$ circulant matrix whose
/// element in row $i$ and column $j$ is $h_{(i + j) \bmod d}$, for $d$ random integers $h_0, h_1,
/// \ldots, h_{d-1}$ whose absolute values have exactly `bits` bits, with random signs. Such
/// lattices resemble those of the NTRU cryptosystem, and are hard inputs for lattice reduction.
///
/// The output length is infinite.
///
/// # Worst-case complexity per iteration
/// $T(d, b, m) = O(d^2(b + m))$
///
/// $M(d, b, m) = O(d^2(b + m))$
///
/// where $T$ is time, $M$ is additional memory, $d$ is `half_size`, $b$ is `bits`, and $m$ is
/// `q.significant_bits()`.
///
/// # Panics
/// Panics if `2 * half_size` overflows a `u64` or if the number of elements does not fit in a
/// [`usize`].
///
/// # Examples
/// ```
/// use core::str::FromStr;
/// use malachite_base::iterators::prefix_to_string;
/// use malachite_base::random::EXAMPLE_SEED;
/// use malachite_nz::integer_matrix::random::random_ntru_like_matrices;
/// use malachite_nz::natural::Natural;
///
/// assert_eq!(
///     prefix_to_string(
///         random_ntru_like_matrices(EXAMPLE_SEED, 2, 4, &Natural::from_str("97").unwrap()),
///         3
///     ),
///     "[[1, 0, -14, 8; 0, 1, 8, -14; 0, 0, 97, 0; 0, 0, 0, 97], [1, 0, -10, 14; 0, 1, 14, -10; 0\
///     , 0, 97, 0; 0, 0, 0, 97], [1, 0, -10, 12; 0, 1, 12, -10; 0, 0, 97, 0; 0, 0, 0, 97], ...]"
/// );
/// ```
///
/// This is equivalent to `fmpz_mat_randntrulike` from `fmpz_mat/randntrulike.c`, FLINT 3.7.0-dev,
/// except that `q` may be any [`Natural`].
#[inline]
pub fn random_ntru_like_matrices(
    seed: Seed,
    half_size: u64,
    bits: u64,
    q: &Natural,
) -> RandomNtruLikeMatrices {
    ntru_like_matrices(seed, half_size, bits, q, false)
}

/// Generates random NTRU-like [`IntegerMatrix`]s, with the circulant block below the diagonal.
///
/// Each output is $2d \times 2d$, where $d$ is `half_size`, and has the block form
/// $$
/// \begin{pmatrix} qI & 0 \\\\ H & I \end{pmatrix},
/// $$
/// where $I$ and $H$ are as in [`random_ntru_like_matrices`].
///
/// The output length is infinite.
///
/// # Worst-case complexity per iteration
/// $T(d, b, m) = O(d^2(b + m))$
///
/// $M(d, b, m) = O(d^2(b + m))$
///
/// where $T$ is time, $M$ is additional memory, $d$ is `half_size`, $b$ is `bits`, and $m$ is
/// `q.significant_bits()`.
///
/// # Panics
/// Panics if `2 * half_size` overflows a `u64` or if the number of elements does not fit in a
/// [`usize`].
///
/// # Examples
/// ```
/// use core::str::FromStr;
/// use malachite_base::iterators::prefix_to_string;
/// use malachite_base::random::EXAMPLE_SEED;
/// use malachite_nz::integer_matrix::random::random_lower_ntru_like_matrices;
/// use malachite_nz::natural::Natural;
///
/// assert_eq!(
///     prefix_to_string(
///         random_lower_ntru_like_matrices(EXAMPLE_SEED, 2, 4, &Natural::from_str("97").unwrap()),
///         3
///     ),
///     "[[97, 0, 0, 0; 0, 97, 0, 0; -14, 8, 1, 0; 8, -14, 0, 1], [97, 0, 0, 0; 0, 97, 0, 0; -10, 1\
///     4, 1, 0; 14, -10, 0, 1], [97, 0, 0, 0; 0, 97, 0, 0; -10, 12, 1, 0; 12, -10, 0, 1], ...]"
/// );
/// ```
///
/// This is equivalent to `fmpz_mat_randntrulike2` from `fmpz_mat/randntrulike2.c`, FLINT 3.7.0-dev,
/// except that `q` may be any [`Natural`].
#[inline]
pub fn random_lower_ntru_like_matrices(
    seed: Seed,
    half_size: u64,
    bits: u64,
    q: &Natural,
) -> RandomNtruLikeMatrices {
    ntru_like_matrices(seed, half_size, bits, q, true)
}

fn ntru_like_matrices(
    seed: Seed,
    half_size: u64,
    bits: u64,
    q: &Natural,
    lower: bool,
) -> RandomNtruLikeMatrices {
    let size = half_size
        .checked_mul(2)
        .expect("the matrix has too many rows to represent");
    shape(size, size);
    RandomNtruLikeMatrices {
        ranges: VariableRangeGenerator::new(seed.fork("ranges")),
        limbs: random_primitive_ints(seed.fork("limbs")),
        half_size,
        bits,
        q: Integer::from(q),
        lower,
    }
}

#[cfg(feature = "std")]
#[inline]
fn pow_f64(x: f64, y: f64) -> f64 {
    x.powf(y)
}

#[cfg(not(feature = "std"))]
#[inline]
fn pow_f64(x: f64, y: f64) -> f64 {
    libm::pow(x, y)
}

/// Generates random Ajtai-style [`IntegerMatrix`]s.
///
/// This `struct` is created by [`random_ajtai_matrices`]; see its documentation for more.
#[derive(Clone, Debug)]
pub struct RandomAjtaiMatrices {
    ranges: VariableRangeGenerator,
    limbs: RandomPrimitiveInts<u64>,
    size: u64,
    // For each column i, 2^b_i - 1, where b_i is the bit size of the column.
    limits: Vec<Natural>,
}

impl Iterator for RandomAjtaiMatrices {
    type Item = IntegerMatrix;

    fn next(&mut self) -> Option<IntegerMatrix> {
        let (n, _, count) = shape(self.size, self.size);
        let mut elements = vec![Integer::ZERO; count];
        for (i, limit) in self.limits.iter().enumerate() {
            let x = get_random_natural_less_than(&mut self.limbs, limit);
            elements[i * n + i] = Integer::from((x + Natural::TWO) >> 1u32);
            for j in i + 1..n {
                let x = get_random_natural_less_than(&mut self.limbs, limit);
                elements[j * n + i] = Integer::from_sign_and_abs(self.ranges.next_bool(), x);
            }
        }
        Some(IntegerMatrix::from_owned_elements(
            self.size, self.size, elements,
        ))
    }
}

/// Generates random lower triangular [`IntegerMatrix`]s whose element sizes shrink down the
/// diagonal, as in Ajtai's worst-case lattices for lattice reduction.
///
/// Each output is `size` by `size` and lower triangular. Column $i$, counting from 0, has the bit
/// size $b_i = \lfloor (2n - i)^\alpha \rfloor$, where $n$ is `size` and $\alpha$ is `alpha`, with
/// the power computed in double precision. The diagonal element of column $i$ is $\lfloor (x + 2)/2
/// \rfloor$ and each element below it is $\pm y$ with a random sign, where $x$ and $y$ are drawn
/// uniformly and independently from $[0, 2^{b_i} - 1)$. The diagonal elements are therefore
/// positive, and at most $2^{b_i - 1}$.
///
/// The output length is infinite.
///
/// # Expected complexity per iteration
/// $T(n, b) = O(n^2 b)$
///
/// $M(n, b) = O(n^2 b)$
///
/// where $T$ is time, $M$ is additional memory, $n$ is `size`, and $b$ is $(2n)^\alpha$.
///
/// # Panics
/// Panics if `alpha` is negative or NaN, or if the number of elements does not fit in a [`usize`].
///
/// # Examples
/// ```
/// use malachite_base::iterators::prefix_to_string;
/// use malachite_base::random::EXAMPLE_SEED;
/// use malachite_nz::integer_matrix::random::random_ajtai_matrices;
///
/// assert_eq!(
///     prefix_to_string(random_ajtai_matrices(EXAMPLE_SEED, 3, 1.5), 3),
///     "[[3676, 0, 0; -8344, 240, 0; 16050, -1186, 95], [5469, 0, 0; 1103, 594, 0; -5283, 401, 98]\
///     , [1834, 0, 0; 3896, 248, 0; 11960, 999, 71], ...]"
/// );
/// ```
///
/// This is equivalent to `fmpz_mat_randajtai` from `fmpz_mat/randajtai.c`, FLINT 3.7.0-dev.
pub fn random_ajtai_matrices(seed: Seed, size: u64, alpha: f64) -> RandomAjtaiMatrices {
    assert!(alpha >= 0.0, "alpha must be nonnegative, but it is {alpha}");
    let n = shape(size, size).0;
    let limits = (0..n)
        .map(|i| {
            #[allow(
                clippy::cast_possible_truncation,
                clippy::cast_precision_loss,
                clippy::cast_sign_loss
            )]
            let bits = pow_f64(((n << 1) - i) as f64, alpha) as u64;
            Natural::low_mask(bits)
        })
        .collect();
    RandomAjtaiMatrices {
        ranges: VariableRangeGenerator::new(seed.fork("ranges")),
        limbs: random_primitive_ints(seed.fork("limbs")),
        size,
        limits,
    }
}
