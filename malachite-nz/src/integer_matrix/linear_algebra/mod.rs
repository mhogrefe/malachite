// Copyright © 2026 Mikhail Hogrefe
//
// This file is part of Malachite.
//
// Malachite is free software: you can redistribute it and/or modify it under the terms of the GNU
// Lesser General Public License (LGPL) as published by the Free Software Foundation; either version
// 3 of the License, or (at your option) any later version. See <https://www.gnu.org/licenses/>.

#[cfg(doc)]
use malachite_base::num::linear_algebra::traits::{
    Adjugate, CharacteristicPolynomial, Cofactor, Determinant, DeterminantSign, ElementaryDivisors,
    Gram, HermiteNormalForm, HermiteNormalFormAssign, MinimalPolynomial, Minor, Nullspace,
    Permanent, Rank, ReducedRowEchelonForm, ReducedRowEchelonFormAssign, SimilarityTransform,
    SimilarityTransformAssign, SmithNormalForm, SmithNormalFormAndTransforms,
    SmithNormalFormAssign, Solve, Trace,
};

crate_test_mod! {
    /// Solving a linear system of any shape by solving the system of the pivot rows and columns of
    /// an LU decomposition modulo a prime. Internal machinery for [`Solve`], public only under
    /// `test_build`.
    can_solve_auto
}
crate_test_mod! {
    /// Solving a linear system of any shape by Dixon's p-adic lifting. Internal machinery for
    /// malachite-q's `RationalMatrix` solvers, public only under `test_build`.
    can_solve_dixon
}
crate_test_mod! {
    /// Solving a linear system of any shape with the multimodular algorithm. Internal machinery for
    /// malachite-q's `RationalMatrix` solvers, public only under `test_build`.
    can_solve_multi_mod
}
crate_test_mod! {
    /// Certifying, from an LU decomposition modulo a prime, the rank of an integer matrix. Internal
    /// machinery for [`Solve`], public only under `test_build`.
    certify_lu_mod_p
}
/// Implementations of [`Adjugate`], for computing the adjugates of square matrices.
pub mod adjugate;
/// Implementations of [`CharacteristicPolynomial`], for computing the characteristic polynomial of
/// a square matrix.
pub mod characteristic_polynomial;
/// A bound on the coefficients of the characteristic polynomial of a square matrix.
pub mod characteristic_polynomial_bound;
/// Implementations of [`Cofactor`], for computing the cofactors of square matrices.
pub mod cofactor;
/// Implementations of [`Determinant`], for computing the determinants of square integer matrices.
pub mod determinant;
/// The method [`determinant_bound`](super::IntegerMatrix::determinant_bound), an upper bound for
/// the absolute value of the determinant from Hadamard's inequality.
pub mod determinant_bound;
crate_test_mod! {
    /// A divisor of the determinant of a square integer matrix, found by solving a linear system.
    /// Internal machinery for [`Determinant`], public only under `test_build`.
    determinant_divisor
}
/// Implementations of [`DeterminantSign`], for determining the signs of the determinants of square
/// integer matrices.
pub mod determinant_sign;
/// Implementations of [`ElementaryDivisors`], for computing the elementary divisors of integer
/// matrices.
pub mod elementary_divisors;
/// Implementations of [`FractionFreeLuDecomposition`][fflu], for computing a fraction-free LU
/// decomposition of a matrix.
///
/// [fflu]: malachite_base::num::linear_algebra::traits::FractionFreeLuDecomposition
pub mod fraction_free_lu_decomposition;
/// Implementations of [`Gram`], for computing the Gram matrices of the rows of matrices.
pub mod gram;
/// Implementations of [`HermiteNormalForm`] and [`HermiteNormalFormAssign`], for computing the
/// Hermite normal forms of integer matrices.
pub mod hermite_normal_form;
/// Implementations of [`HermiteNormalFormAndTransform`][hnft], for computing the Hermite normal
/// forms of integer matrices together with transformation matrices.
///
/// [hnft]: malachite_base::num::linear_algebra::traits::HermiteNormalFormAndTransform
pub mod hermite_normal_form_and_transform;
crate_test_mod! {
    /// The algorithm of Pernet and Stein for computing Hermite normal forms. Internal machinery for
    /// [`HermiteNormalForm`], public only under `test_build`.
    hermite_normal_form_pernet_stein
}
/// Implementations of [`Inverse`](malachite_base::num::arithmetic::traits::Inverse), for inverting
/// square integer matrices.
pub mod inverse;
/// The method [`is_in_hermite_normal_form`](super::IntegerMatrix::is_in_hermite_normal_form), which
/// checks whether a matrix is in Hermite normal form.
pub mod is_in_hermite_normal_form;
/// An implementation of [`IsLllReduced`][ilr], for determining whether the rows of an integer
/// matrix are LLL-reduced.
///
/// [ilr]: malachite_base::num::linear_algebra::traits::IsLllReduced
pub mod is_lll_reduced;
/// An implementation of [`IsLllReducedGram`][ilrg], for determining whether an integer matrix is
/// the Gram matrix of an LLL-reduced basis.
///
/// [ilrg]: malachite_base::num::linear_algebra::traits::IsLllReducedGram
pub mod is_lll_reduced_gram;
/// Implementations of [`IsLllReducedGramWithRemoval`][ilrgr], for determining whether an integer
/// matrix is the Gram matrix of a basis that is LLL-reduced with removal.
///
/// [ilrgr]: malachite_base::num::linear_algebra::traits::IsLllReducedGramWithRemoval
pub mod is_lll_reduced_gram_with_removal;
/// Implementations of [`IsLllReducedWithRemoval`][ilrr], for determining whether the rows of an
/// integer matrix are LLL-reduced with removal.
///
/// [ilrr]: malachite_base::num::linear_algebra::traits::IsLllReducedWithRemoval
pub mod is_lll_reduced_with_removal;
crate_test_mod! {
    /// A floating-point test, with rigorous error bounds, of whether the rows of an integer matrix
    /// form an LLL-reduced basis. Internal machinery for [`IsLllReduced`][ilr], public only under
    /// `test_build`.
    ///
    /// [ilr]: malachite_base::num::linear_algebra::traits::IsLllReduced
    is_lll_reduced_d
}
crate_test_mod! {
    /// A multiprecision floating-point test, with rigorous error bounds, of whether the rows of an
    /// integer matrix form an LLL-reduced basis. Internal machinery for [`LllReduce`][lr], public
    /// only under `test_build`.
    ///
    /// [lr]: malachite_base::num::linear_algebra::traits::LllReduce
    is_lll_reduced_mpf
}
crate_test_mod! {
    /// A check of whether a matrix is in fraction-free reduced row echelon form with a given
    /// denominator and rank. Internal machinery for the rank certificates of [`Solve`] and a future
    /// reduced row echelon form, public only under `test_build`.
    is_in_reduced_row_echelon_form_with_rank
}
/// The method [`is_in_smith_normal_form`](super::IntegerMatrix::is_in_smith_normal_form), which
/// checks whether a matrix is in Smith normal form.
pub mod is_in_smith_normal_form;
crate_test_mod! {
    /// A packed representation of the rows of a basis, with each element in a fixed number of
    /// limbs, for the floating-point LLL algorithms. Internal machinery for [`LllReduce`][lr],
    /// public only under `test_build`.
    ///
    /// [lr]: malachite_base::num::linear_algebra::traits::LllReduce
    lll_packed
}
crate_test_mod! {
    /// A binary floating-point type with a chosen precision, for the Gram–Schmidt data of the
    /// multiprecision $L^2$ algorithm. Internal machinery for [`LllReduce`][lr], public only under
    /// `test_build`.
    ///
    /// [lr]: malachite_base::num::linear_algebra::traits::LllReduce
    lll_float
}
/// Implementations of [`LllReduce`][lr] and [`LllReduceAssign`][lra], for LLL-reducing the rows of
/// integer matrices.
///
/// [lr]: malachite_base::num::linear_algebra::traits::LllReduce [lra]:
/// malachite_base::num::linear_algebra::traits::LllReduceAssign
pub mod lll_reduce;
/// Implementations of [`LllReduceAndTransform`][lrt], for LLL-reducing the rows of integer matrices
/// together with transformation matrices.
///
/// [lrt]: malachite_base::num::linear_algebra::traits::LllReduceAndTransform
pub mod lll_reduce_and_transform;
crate_test_mod! {
    /// The $L^2$ algorithm of Nguyen and Stehlé with double-precision Gram–Schmidt data.
    /// Internal machinery for [`LllReduce`][lr], public only under `test_build`.
    ///
    /// [lr]: malachite_base::num::linear_algebra::traits::LllReduce
    lll_reduce_l2
}
crate_test_mod! {
    /// The $L^2$ algorithm of Nguyen and Stehlé with double-precision Gram–Schmidt data, for a
    /// basis given by its Gram matrix. Internal machinery for LLL reduction of Gram matrices,
    /// public only under `test_build`.
    lll_reduce_l2_gram
}
crate_test_mod! {
    /// The $L^2$ algorithm of Nguyen and Stehlé with multiprecision Gram–Schmidt data, for a
    /// basis given by its Gram matrix. Internal machinery for LLL reduction of Gram matrices,
    /// public only under `test_build`.
    lll_reduce_l2_mpf_gram
}
crate_test_mod! {
    /// The $L^2$ algorithm of Nguyen and Stehlé with multiprecision Gram–Schmidt data. Internal
    /// machinery for [`LllReduce`][lr], public only under `test_build`.
    ///
    /// [lr]: malachite_base::num::linear_algebra::traits::LllReduce
    lll_reduce_l2_mpf
}
/// Implementations of [`LllReduceGram`][lrg] and [`LllReduceGramAssign`][lrga], for LLL-reducing
/// bases given by their Gram matrices.
///
/// [lrg]: malachite_base::num::linear_algebra::traits::LllReduceGram [lrga]:
/// malachite_base::num::linear_algebra::traits::LllReduceGramAssign
pub mod lll_reduce_gram;
/// Implementations of [`LllReduceGramAndTransform`][lrgt], for LLL-reducing bases given by their
/// Gram matrices together with transformation matrices.
///
/// [lrgt]: malachite_base::num::linear_algebra::traits::LllReduceGramAndTransform
pub mod lll_reduce_gram_and_transform;
/// Implementations of [`LllReduceGramWithRemoval`][lrgr] and
/// [`LllReduceGramWithRemovalAssign`][lrgra], for LLL-reducing bases given by their Gram matrices
/// with removal.
///
/// [lrgr]: malachite_base::num::linear_algebra::traits::LllReduceGramWithRemoval [lrgra]:
/// malachite_base::num::linear_algebra::traits::LllReduceGramWithRemovalAssign
pub mod lll_reduce_gram_with_removal;
/// Implementations of [`LllReduceGramWithRemovalAndTransform`][lrgrt], for LLL-reducing bases given
/// by their Gram matrices with removal, together with transformation matrices.
///
/// [lrgrt]: malachite_base::num::linear_algebra::traits::LllReduceGramWithRemovalAndTransform
pub mod lll_reduce_gram_with_removal_and_transform;
/// The original LLL algorithm, for LLL-reducing linearly independent rows of integer matrices.
pub mod lll_reduce_original;
/// Storjohann's modified LLL algorithm, for LLL-reducing linearly independent rows of integer
/// matrices.
pub mod lll_reduce_storjohann;
/// Storjohann's modified LLL algorithm applied to truncated copies of a matrix, for LLL-reducing
/// linearly independent rows of integer matrices with large elements.
pub mod lll_reduce_storjohann_ulll;
/// Implementations of [`LllReduceWithRemoval`][lrr] and [`LllReduceWithRemovalAssign`][lrra], for
/// LLL-reducing the rows of integer matrices with removal.
///
/// [lrr]: malachite_base::num::linear_algebra::traits::LllReduceWithRemoval [lrra]:
/// malachite_base::num::linear_algebra::traits::LllReduceWithRemovalAssign
pub mod lll_reduce_with_removal;
/// Implementations of [`LllReduceWithRemovalAndTransform`][lrrt], for LLL-reducing the rows of
/// integer matrices with removal, together with transformation matrices.
///
/// [lrrt]: malachite_base::num::linear_algebra::traits::LllReduceWithRemovalAndTransform
pub mod lll_reduce_with_removal_and_transform;
crate_test_mod! {
    /// ULLL, which LLL-reduces a matrix with large elements by repeatedly reducing a truncated copy
    /// of it. Internal machinery for [`LllReduce`][lr], public only under `test_build`.
    ///
    /// [lr]: malachite_base::num::linear_algebra::traits::LllReduce
    lll_reduce_ulll
}
/// Implementations of [`MinimalPolynomial`], for computing the minimal polynomial of a square
/// matrix.
pub mod minimal_polynomial;
/// Implementations of [`Minor`], for computing the minors of square matrices.
pub mod minor;
/// Implementations of [`Nullspace`], for finding bases of the right nullspaces of integer matrices.
pub mod nullspace;
/// Implementations of [`Permanent`], for computing the permanents of square integer matrices.
pub mod permanent;
/// Implementations of [`Rank`], for finding the ranks of integer matrices.
pub mod rank;
/// Implementations of [`ReducedRowEchelonForm`] and [`ReducedRowEchelonFormAssign`], for finding
/// the fraction-free reduced row echelon forms of integer matrices.
pub mod reduced_row_echelon_form;
/// Implementations of [`SimilarityTransform`] and [`SimilarityTransformAssign`], for applying the
/// similarity transform of FLINT's `fmpz_mat_similarity` to a square matrix.
pub mod similarity_transform;
/// Implementations of [`SmithNormalForm`] and [`SmithNormalFormAssign`], for computing the Smith
/// normal forms of integer matrices.
pub mod smith_normal_form;
/// Implementations of [`SmithNormalFormAndTransforms`], for computing the Smith normal forms of
/// integer matrices together with transformation matrices.
pub mod smith_normal_form_and_transforms;
/// Implementations of [`Solve`], for solving linear systems over the rationals with integer
/// matrices.
pub mod solve;
/// The method [`solve_bounds`](super::IntegerMatrix::solve_bounds), upper bounds for the numerators
/// and denominators of the solution of a linear system.
pub mod solve_bounds;
crate_test_mod! {
    /// Solving a square linear system by Dixon's p-adic lifting. Internal machinery for [`Solve`],
    /// public only under `test_build`.
    solve_dixon
}
crate_test_mod! {
    /// Solving a square linear system with the multimodular algorithm. Internal machinery for
    /// [`Solve`], public only under `test_build`.
    solve_multi_mod
}
/// The method [`submatrix_determinant_bound`](super::IntegerMatrix::submatrix_determinant_bound),
/// an upper bound for the absolute values of the determinants of the square submatrices of a
/// matrix.
pub mod submatrix_determinant_bound;
/// An implementation of [`Trace`], the sum of the diagonal elements of a square matrix.
pub mod trace;
crate_test_mod! {
    /// LU decompositions of integer matrices modulo word-sized primes, and the solving of systems
    /// with them. Internal machinery for [`Solve`], public only under `test_build`.
    word_lu
}
