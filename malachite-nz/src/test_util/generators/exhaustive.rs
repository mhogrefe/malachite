// Copyright © 2026 Mikhail Hogrefe
//
// This file is part of Malachite.
//
// Malachite is free software: you can redistribute it and/or modify it under the terms of the GNU
// Lesser General Public License (LGPL) as published by the Free Software Foundation; either version
// 3 of the License, or (at your option) any later version. See <https://www.gnu.org/licenses/>.

use crate::gaussian_integer::GaussianInteger;
use crate::gaussian_integer::exhaustive::{
    exhaustive_gaussian_integers, exhaustive_imaginary_gaussian_integers,
    exhaustive_real_gaussian_integers,
};
use crate::integer::Integer;
use crate::integer::exhaustive::{
    exhaustive_integer_inclusive_range, exhaustive_integer_range, exhaustive_integers,
    exhaustive_natural_integers, exhaustive_negative_integers, exhaustive_nonzero_integers,
};
use crate::integer::logic::bit_access::limbs_vec_clear_bit_neg;
use crate::integer_matrix::IntegerMatrix;
use crate::integer_matrix::exhaustive::{
    exhaustive_integer_matrices, exhaustive_integer_matrices_with_dimensions,
    exhaustive_integer_matrices_with_dimensions_from_iterator, exhaustive_integer_square_matrices,
};
use crate::integer_polynomial::IntegerPolynomial;
use crate::integer_polynomial::exhaustive::{
    exhaustive_integer_polynomials, exhaustive_integer_polynomials_min_degree,
};
use crate::integer_vector::IntegerVector;
use crate::integer_vector::arithmetic::scalar_mul::integers_mul_scalar;
use crate::integer_vector::exhaustive::{
    exhaustive_integer_vectors, exhaustive_integer_vectors_with_dimension,
};
use crate::mag::Mag;
use crate::mag::exhaustive::exhaustive_mags;
use crate::natural::Natural;
use crate::natural::arithmetic::add::{limbs_vec_add_in_place_left, limbs_vec_add_limb_in_place};
use crate::natural::arithmetic::div_exact::{
    limbs_modular_invert_limb, limbs_modular_invert_scratch_len,
};
use crate::natural::arithmetic::div_mod::{
    limbs_div_mod_barrett_is_len, limbs_div_mod_barrett_scratch_len, limbs_invert_limb,
    limbs_two_limb_inverse_helper,
};
use crate::natural::arithmetic::mul::limb::{
    limbs_slice_mul_limb_in_place, limbs_vec_mul_limb_in_place,
};
use crate::natural::arithmetic::mul::limbs_mul;
use crate::natural::arithmetic::mul::mul_mod::limbs_mul_mod_base_pow_n_minus_1_next_size;
use crate::natural::arithmetic::mul::toom::{
    limbs_mul_greater_to_out_toom_6h_input_sizes_valid,
    limbs_mul_greater_to_out_toom_8h_input_sizes_valid,
    limbs_mul_greater_to_out_toom_22_input_sizes_valid,
    limbs_mul_greater_to_out_toom_32_input_sizes_valid,
    limbs_mul_greater_to_out_toom_33_input_sizes_valid,
    limbs_mul_greater_to_out_toom_42_input_sizes_valid,
    limbs_mul_greater_to_out_toom_43_input_sizes_valid,
    limbs_mul_greater_to_out_toom_44_input_sizes_valid,
    limbs_mul_greater_to_out_toom_52_input_sizes_valid,
    limbs_mul_greater_to_out_toom_53_input_sizes_valid,
    limbs_mul_greater_to_out_toom_54_input_sizes_valid,
    limbs_mul_greater_to_out_toom_62_input_sizes_valid,
    limbs_mul_greater_to_out_toom_63_input_sizes_valid,
};
use crate::natural::arithmetic::square::{
    limbs_square_to_out_toom_3_input_size_valid, limbs_square_to_out_toom_4_input_size_valid,
    limbs_square_to_out_toom_6_input_size_valid, limbs_square_to_out_toom_8_input_size_valid,
};
use crate::natural::arithmetic::sub::{limbs_sub_greater_in_place_left, limbs_sub_limb_in_place};
use crate::natural::comparison::cmp::limbs_cmp;
use crate::natural::conversion::digits::general_digits::{
    GET_STR_PRECOMPUTE_THRESHOLD, limbs_digit_count, limbs_per_digit_in_base,
};
use crate::natural::exhaustive::{
    ExhaustiveNaturalRange, exhaustive_natural_inclusive_range, exhaustive_natural_range,
    exhaustive_natural_range_to_infinity, exhaustive_naturals, exhaustive_positive_naturals,
};
use crate::natural::logic::significant_bits::limbs_significant_bits;
use crate::natural::modular::eq_mod::{
    limbs_eq_limb_mod_limb, limbs_eq_limb_mod_ref_ref, limbs_eq_mod_limb_ref_ref,
    limbs_eq_mod_ref_ref_ref,
};
use crate::natural::modular::mod_mul::limbs_precompute_mod_mul_two_limbs;
use crate::natural::modular::mod_power_of_2::limbs_slice_mod_power_of_2_in_place;
use crate::natural::modular::mod_power_of_2_square::SQRLO_DC_THRESHOLD_LIMIT;
use crate::natural::number_theory::binomial_coefficient::{
    BIN_GOETGHELUCK_THRESHOLD, BIN_UIUI_RECURSIVE_SMALLDC,
};
use crate::natural::number_theory::gcd::half_gcd::HalfGcdMatrix1;
use crate::natural_matrix::NaturalMatrix;
use crate::natural_matrix::exhaustive::{
    exhaustive_natural_matrices, exhaustive_natural_matrices_with_dimensions,
    exhaustive_natural_matrices_with_dimensions_from_iterator, exhaustive_natural_square_matrices,
};
use crate::natural_polynomial::NaturalPolynomial;
use crate::natural_polynomial::exhaustive::{
    exhaustive_natural_polynomials, exhaustive_natural_polynomials_min_degree,
};
use crate::natural_vector::NaturalVector;
use crate::natural_vector::exhaustive::{
    exhaustive_natural_vectors, exhaustive_natural_vectors_with_dimension,
};
use crate::platform::{
    DoubleLimb, Limb, ODD_CENTRAL_BINOMIAL_OFFSET, ODD_CENTRAL_BINOMIAL_TABLE_LIMIT,
    ODD_FACTORIAL_EXTTABLE_LIMIT, ODD_FACTORIAL_TABLE_LIMIT, SQR_TOOM2_THRESHOLD,
};
use crate::test_util::extra_variadic::{
    exhaustive_quadruples_from_single, exhaustive_quadruples_xxxy,
    exhaustive_quadruples_xxxy_custom_output, exhaustive_quadruples_xxyz,
    exhaustive_quadruples_xyxz, exhaustive_quadruples_xyyx, exhaustive_quadruples_xyyz,
    exhaustive_quintuples_xyyyz, exhaustive_sextuples_from_single, exhaustive_triples_from_single,
    exhaustive_triples_xxy, exhaustive_triples_xxy_custom_output, exhaustive_triples_xyx,
};
use crate::test_util::generators::common::{
    GMP_FORMAT_COMBO_COUNT, exhaustive_ss, exhaustive_ss_var_48, exhaustive_ss_var_57,
    exhaustive_ss_var_59, gmp_format_string_from_parts, has_full_column_rank, has_full_row_rank,
    integer_relation_matrix, ss_spec_var_29, ss_spec_var_30, ss_spec_var_31, ss_spec_var_32,
    ss_spec_var_33, ss_spec_var_34, ss_spec_var_35, ss_spec_var_36, ss_spec_var_37, ss_spec_var_38,
    ss_spec_var_39, ss_spec_var_40, ss_spec_var_41, ss_spec_var_42, ss_spec_var_43, ss_spec_var_44,
    ss_spec_var_45, ss_spec_var_46, ss_spec_var_47, ss_spec_var_49, ss_spec_var_50, ss_spec_var_51,
    ss_spec_var_52, ss_spec_var_53, ss_spec_var_54, ss_spec_var_55, ss_spec_var_56, ss_spec_var_58,
};
use crate::test_util::generators::{
    LARGE_PRIMES, factors_of_limb_max, integer_vecs_mul_is_tiny_1, integer_vecs_mul_is_tiny_2,
    limbs_odd_factorial_valid, matrix_positions, natural_discrete_log_triple,
    natural_matrix_positions,
};
use crate::test_util::natural::number_theory::gcd::{OwnedHalfGcdMatrix, half_gcd_matrix_create};
use crate::test_util::natural_matrix::linear_algebra::mod_solve::natural_matrix_mod_solve_naive;
use core::str::FromStr;
use itertools::Itertools;
use malachite_base::bools::exhaustive::{ExhaustiveBools, exhaustive_bools};
use malachite_base::foer_sequences::FoerSequence;
use malachite_base::foer_sequences::exhaustive::exhaustive_foer_sequences;
use malachite_base::iterators::bit_distributor::BitDistributorOutputType;
use malachite_base::iterators::iter_windows;
use malachite_base::matrix::Matrix;
use malachite_base::num::arithmetic::traits::{
    AddMul, ArithmeticCheckedShl, DivRound, FloorRoot, FloorSqrt, Height, HeightRef, Parity,
    PowerOf2, Square,
};
use malachite_base::num::basic::floats::PrimitiveFloat;
use malachite_base::num::basic::integers::PrimitiveInt;
use malachite_base::num::basic::signeds::PrimitiveSigned;
use malachite_base::num::basic::traits::{NegativeOne, One, Two, Zero};
use malachite_base::num::basic::unsigneds::PrimitiveUnsigned;
use malachite_base::num::comparison::traits::OrdProducts;
use malachite_base::num::conversion::from::UnsignedFromFloatError;
use malachite_base::num::conversion::string::options::ToSciOptions;
use malachite_base::num::conversion::string::options::exhaustive::exhaustive_to_sci_options;
use malachite_base::num::conversion::traits::{
    ConvertibleFrom, ExactFrom, SaturatingFrom, ToSci, WrappingFrom,
};
use malachite_base::num::exhaustive::{
    PrimitiveIntIncreasingRange, exhaustive_natural_signeds, exhaustive_positive_primitive_ints,
    exhaustive_primitive_floats, exhaustive_signeds, exhaustive_unsigneds,
    primitive_int_increasing_inclusive_range, primitive_int_increasing_range,
};
use malachite_base::num::factorization::prime_sieve::n_to_bit;
use malachite_base::num::factorization::traits::IsProbablePrime;
use malachite_base::num::iterators::{bit_distributor_sequence, ruler_sequence};
use malachite_base::num::logic::traits::{
    BitAccess, BitConvertible, LeadingZeros, SignificantBits,
};
use malachite_base::num::modular::traits::{
    DivisibleBy, DivisibleByPowerOf2, EqMod, EqModPowerOf2, ModIsReduced, ModMul, ModPowerOf2Mul,
};
use malachite_base::num::number_theory::traits::CoprimeWith;
use malachite_base::options::exhaustive::exhaustive_options;
use malachite_base::orderings::exhaustive::exhaustive_orderings;
use malachite_base::polynomial::Polynomial;
use malachite_base::polynomial::arithmetic::traits::{ComposePowerOfX, MulPowerOfX};
use malachite_base::rounding_modes::RoundingMode::{self, *};
use malachite_base::rounding_modes::exhaustive::exhaustive_rounding_modes;
use malachite_base::slices::slice_trailing_zeros;
use malachite_base::test_util::generators::common::{
    It, permute_1_3_2, permute_2_1, reshape_1_2_to_3, reshape_1_3_to_4, reshape_2_1_to_3,
    reshape_2_2_to_4,
};
use malachite_base::test_util::generators::exhaustive::{
    UnsignedVecPairLenGenerator1, UnsignedVecPairLenGenerator2, UnsignedVecQuadrupleLenGenerator1,
    UnsignedVecTripleLenGenerator1, UnsignedVecTripleXYYLenGenerator,
    exhaustive_dependent_pairs_from_fn, exhaustive_dependent_pairs_from_fn_balanced,
    exhaustive_index_vecs, exhaustive_tuples_by_dimension, exhaustive_unsigned_gen_var_28,
    exhaustive_unsigned_pair_gen_var_20, exhaustive_unsigned_pair_gen_var_24,
    exhaustive_unsigned_vec_unsigned_pair_gen_var_17, exhaustive_window_bounds,
};
use malachite_base::test_util::generators::{
    exhaustive_pairs_big_small, exhaustive_pairs_big_tiny, square_matrix_positions,
    square_matrix_positions_with,
};
use malachite_base::tuples::exhaustive::{
    ExhaustiveDependentPairsYsGenerator, exhaustive_dependent_pairs,
    exhaustive_ordered_unique_pairs, exhaustive_pairs, exhaustive_pairs_from_single,
    exhaustive_quadruples, exhaustive_triples, exhaustive_triples_custom_output,
    exhaustive_triples_xyy, exhaustive_triples_xyy_custom_output, lex_pairs,
};
use malachite_base::unsigned_matrix::UnsignedMatrix;
use malachite_base::unsigned_matrix::exhaustive::{
    exhaustive_unsigned_matrices, exhaustive_unsigned_matrices_with_dimensions_from_iterator,
};
use malachite_base::unsigned_polynomial::UnsignedPolynomial;
use malachite_base::unsigned_polynomial::exhaustive::exhaustive_unsigned_polynomials;
use malachite_base::unsigned_vector::UnsignedVector;
use malachite_base::unsigned_vector::exhaustive::exhaustive_unsigned_vectors;
use malachite_base::vecs::exhaustive::{
    ExhaustiveVecs, LexFixedLengthVecsFromSingle, exhaustive_vecs,
    exhaustive_vecs_fixed_length_from_single, exhaustive_vecs_length_range,
    exhaustive_vecs_min_length, lex_vecs_fixed_length_from_single,
};
use num::{BigInt, BigUint};
use std::cmp::{
    Ordering::{self, *},
    max,
};
use std::iter::once;
use std::marker::PhantomData;
use std::ops::{Shl, Shr};

// -- GaussianInteger --

// The index is kept small on purpose. `mutate_coefficient` grows a polynomial to reach whatever
// index it is handed, so an index drawn from the whole of `u64` would ask for a `Vec` of that many
// coefficients.
pub fn exhaustive_natural_polynomial_unsigned_pair_gen_var_1() -> It<(NaturalPolynomial, u64)> {
    Box::new(exhaustive_pairs_big_tiny(
        exhaustive_natural_polynomials(),
        primitive_int_increasing_inclusive_range(0, 19),
    ))
}

pub fn exhaustive_natural_polynomial_unsigned_unsigned_triple_gen_var_5()
-> It<(NaturalPolynomial, u64, u64)> {
    Box::new(
        exhaustive_triples_xyy(
            exhaustive_natural_polynomials(),
            primitive_int_increasing_inclusive_range(0, 19),
        )
        .map(|(p, start, len)| (p, start, start + len)),
    )
}

pub fn exhaustive_natural_polynomial_unsigned_pair_gen_var_2() -> It<(NaturalPolynomial, u64)> {
    Box::new(
        exhaustive_natural_polynomial_unsigned_pair_gen_var_1()
            .filter(|&(_, k)| k != 0)
            .map(|(p, k)| (p.compose_power_of_x(k), k)),
    )
}

pub fn exhaustive_natural_polynomial_unsigned_pair_gen_var_3<T: PrimitiveUnsigned>()
-> It<(NaturalPolynomial, T)> {
    Box::new(exhaustive_pairs_big_tiny(
        exhaustive_natural_polynomials(),
        exhaustive_unsigneds(),
    ))
}

pub fn exhaustive_natural_polynomial_unsigned_pair_gen_var_4() -> It<(NaturalPolynomial, u64)> {
    Box::new(
        exhaustive_pairs_big_tiny(
            exhaustive_natural_polynomials(),
            exhaustive_unsigneds::<u64>(),
        )
        .map(|(p, k)| {
            let bits = max(p.height_significant_bits(), 1) + k;
            (p, bits)
        }),
    )
}

pub fn exhaustive_natural_polynomial_unsigned_pair_gen_var_5() -> It<(NaturalPolynomial, u64)> {
    Box::new(exhaustive_pairs_big_tiny(
        exhaustive_natural_polynomials(),
        primitive_int_increasing_inclusive_range(0, 148),
    ))
}

pub fn exhaustive_natural_polynomial_unsigned_pair_gen_var_6() -> It<(NaturalPolynomial, u64)> {
    Box::new(exhaustive_natural_polynomial_unsigned_pair_gen_var_5().filter(|(p, _)| p.len() == 2))
}

pub fn exhaustive_natural_polynomial_unsigned_unsigned_triple_gen_var_3()
-> It<(NaturalPolynomial, u64, u64)> {
    Box::new(exhaustive_triples_xyy(
        exhaustive_natural_polynomials(),
        exhaustive_unsigneds::<u64>(),
    ))
}

pub fn exhaustive_integer_polynomial_pair_gen() -> It<(IntegerPolynomial, IntegerPolynomial)> {
    Box::new(exhaustive_pairs_from_single(
        exhaustive_integer_polynomials(),
    ))
}

pub fn exhaustive_integer_polynomial_pair_gen_var_7() -> It<(IntegerPolynomial, IntegerPolynomial)>
{
    exhaustive_integer_polynomial_pair_gen()
}

pub fn exhaustive_integer_polynomial_pair_gen_var_1() -> It<(IntegerPolynomial, IntegerPolynomial)>
{
    Box::new(exhaustive_pairs(
        exhaustive_integer_polynomials_min_degree(4),
        exhaustive_integer_polynomials_min_degree(2),
    ))
}

pub fn exhaustive_integer_polynomial_pair_gen_var_2() -> It<(IntegerPolynomial, IntegerPolynomial)>
{
    Box::new(
        exhaustive_triples(
            exhaustive_integer_polynomials_min_degree(4),
            exhaustive_integers(),
            exhaustive_nonzero_integers(),
        )
        .map(|(p, a, b)| (p, IntegerPolynomial::from_coefficients_asc(vec![a, b]))),
    )
}

pub fn exhaustive_integer_polynomial_pair_gen_var_3() -> It<(IntegerPolynomial, IntegerPolynomial)>
{
    Box::new(
        exhaustive_integer_polynomial_pair_gen().filter(|(_, q)| *q != IntegerPolynomial::ZERO),
    )
}

pub fn exhaustive_integer_polynomial_pair_gen_var_4() -> It<(IntegerPolynomial, IntegerPolynomial)>
{
    Box::new(exhaustive_integer_polynomial_pair_gen_var_3().map(|(p, q)| (&p * &q, q)))
}

pub fn exhaustive_integer_polynomial_pair_gen_var_5() -> It<(IntegerPolynomial, IntegerPolynomial)>
{
    Box::new(
        exhaustive_integer_polynomial_pair_gen_var_4().filter(|(_, q)| {
            q.coefficients_asc().len() > 1 || q.coefficients_asc()[0].unsigned_abs_ref() != &1u32
        }),
    )
}

pub fn exhaustive_integer_polynomial_pair_gen_var_6() -> It<(IntegerPolynomial, IntegerPolynomial)>
{
    Box::new(
        exhaustive_triples_xxy(exhaustive_integer_polynomials(), exhaustive_bools()).map(
            |(p, q, positive)| {
                let mut ys = q.into_coefficients_asc();
                ys.push(if positive {
                    Integer::ONE
                } else {
                    Integer::NEGATIVE_ONE
                });
                (p, IntegerPolynomial::from_coefficients_asc(ys))
            },
        ),
    )
}

pub fn exhaustive_integer_polynomial_integer_polynomial_unsigned_triple_gen_var_1()
-> It<(IntegerPolynomial, IntegerPolynomial, u64)> {
    Box::new(exhaustive_triples_xxy(
        exhaustive_integer_polynomials(),
        primitive_int_increasing_inclusive_range(0, 19),
    ))
}

// Triples `(p, q, len)` where `q` has constant coefficient 0 and `len` is at most 19.
pub fn exhaustive_integer_polynomial_integer_polynomial_unsigned_triple_gen_var_2()
-> It<(IntegerPolynomial, IntegerPolynomial, u64)> {
    Box::new(
        exhaustive_triples_xxy(
            exhaustive_integer_polynomials(),
            primitive_int_increasing_inclusive_range(0, 19),
        )
        .map(|(p, q, len)| (p, q.mul_power_of_x(1), len)),
    )
}

// Triples `(p, q, len)` where `q` has constant coefficient 0 and `len` is at most 1000.
pub fn exhaustive_integer_polynomial_integer_polynomial_unsigned_triple_gen_var_3()
-> It<(IntegerPolynomial, IntegerPolynomial, u64)> {
    Box::new(
        exhaustive_triples_xxy(
            exhaustive_integer_polynomials(),
            primitive_int_increasing_inclusive_range(0, 1000),
        )
        .map(|(p, q, len)| (p, q.mul_power_of_x(1), len)),
    )
}

// Triples `(r * q, q, len)` where the constant coefficient of `q` is nonzero and `len` is at most
// 19.
pub fn exhaustive_integer_polynomial_integer_polynomial_unsigned_triple_gen_var_4()
-> It<(IntegerPolynomial, IntegerPolynomial, u64)> {
    Box::new(
        exhaustive_triples_xxy(
            exhaustive_integer_polynomials(),
            primitive_int_increasing_inclusive_range(0, 19),
        )
        .filter(|(_, q, _)| q.coefficients_asc().first().is_some_and(|c| *c != 0u32))
        .map(|(r, q, len)| (r * &q, q, len)),
    )
}

// Triples `(p, q, len)` where the constant coefficient of `q` is 1 or -1 and `len` is at most 19.
pub fn exhaustive_integer_polynomial_integer_polynomial_unsigned_triple_gen_var_5()
-> It<(IntegerPolynomial, IntegerPolynomial, u64)> {
    Box::new(
        exhaustive_quadruples_xxyz(
            exhaustive_integer_polynomials(),
            exhaustive_bools(),
            primitive_int_increasing_inclusive_range(0, 19),
        )
        .map(|(p, q, positive, len)| (p, unit_constant_polynomial(q, positive), len)),
    )
}

// Quadruples `(p, q, low, high)` where `low <= high <= 19`.
pub fn exhaustive_integer_polynomial_integer_polynomial_unsigned_unsigned_quadruple_gen_var_1()
-> It<(IntegerPolynomial, IntegerPolynomial, u64, u64)> {
    Box::new(
        exhaustive_triples_xxy(
            exhaustive_integer_polynomials(),
            exhaustive_pairs_from_single(primitive_int_increasing_inclusive_range(0, 19))
                .filter(|&(low, high)| low <= high),
        )
        .map(|(p, q, (low, high))| (p, q, low, high)),
    )
}

pub fn exhaustive_integer_polynomial_triple_gen()
-> It<(IntegerPolynomial, IntegerPolynomial, IntegerPolynomial)> {
    Box::new(exhaustive_triples_from_single(
        exhaustive_integer_polynomials(),
    ))
}

pub fn exhaustive_integer_polynomial_signed_pair_gen<T: PrimitiveSigned>()
-> It<(IntegerPolynomial, T)> {
    Box::new(exhaustive_pairs(
        exhaustive_integer_polynomials(),
        exhaustive_signeds(),
    ))
}

pub fn exhaustive_integer_polynomial_gaussian_integer_pair_gen()
-> It<(IntegerPolynomial, GaussianInteger)> {
    Box::new(exhaustive_pairs(
        exhaustive_integer_polynomials(),
        exhaustive_gaussian_integers(),
    ))
}

pub fn exhaustive_integer_polynomial_integer_pair_gen() -> It<(IntegerPolynomial, Integer)> {
    Box::new(exhaustive_pairs(
        exhaustive_integer_polynomials(),
        exhaustive_integers(),
    ))
}

pub fn exhaustive_integer_polynomial_integer_integer_triple_gen()
-> It<(IntegerPolynomial, Integer, Integer)> {
    Box::new(exhaustive_triples_xyy(
        exhaustive_integer_polynomials(),
        exhaustive_integers(),
    ))
}

pub fn exhaustive_integer_polynomial_integer_vec_pair_gen() -> It<(IntegerPolynomial, Vec<Integer>)>
{
    Box::new(exhaustive_pairs(
        exhaustive_integer_polynomials(),
        exhaustive_vecs(exhaustive_integers()),
    ))
}

pub fn exhaustive_integer_polynomial_integer_pair_gen_var_1() -> It<(IntegerPolynomial, Integer)> {
    Box::new(exhaustive_pairs(
        exhaustive_integer_polynomials(),
        exhaustive_nonzero_integers(),
    ))
}

pub fn exhaustive_integer_polynomial_integer_pair_gen_var_2() -> It<(IntegerPolynomial, Integer)> {
    Box::new(exhaustive_pairs(
        exhaustive_integer_polynomials_min_degree(50),
        exhaustive_integers(),
    ))
}

pub fn exhaustive_integer_polynomial_integer_pair_gen_var_3() -> It<(IntegerPolynomial, Integer)> {
    Box::new(
        exhaustive_integer_polynomial_integer_pair_gen_var_1().map(|(p, c)| {
            (
                IntegerPolynomial::from_coefficients_asc(integers_mul_scalar(
                    p.coefficients_asc(),
                    &c,
                )),
                c,
            )
        }),
    )
}

pub fn exhaustive_integer_polynomial_integer_pair_gen_var_4() -> It<(IntegerPolynomial, Integer)> {
    Box::new(exhaustive_pairs(
        exhaustive_integer_polynomials(),
        exhaustive_integer_inclusive_range(Integer::from(-3), Integer::from(3)),
    ))
}

pub fn exhaustive_integer_polynomial_natural_pair_gen() -> It<(IntegerPolynomial, Natural)> {
    Box::new(exhaustive_pairs(
        exhaustive_integer_polynomials(),
        exhaustive_naturals(),
    ))
}

pub fn exhaustive_integer_polynomial_natural_pair_gen_var_1() -> It<(IntegerPolynomial, Natural)> {
    Box::new(exhaustive_pairs(
        exhaustive_integer_polynomials(),
        exhaustive_positive_naturals(),
    ))
}

pub fn exhaustive_integer_polynomial_natural_polynomial_pair_gen()
-> It<(IntegerPolynomial, NaturalPolynomial)> {
    Box::new(exhaustive_pairs(
        exhaustive_integer_polynomials(),
        exhaustive_natural_polynomials(),
    ))
}

pub fn exhaustive_integer_polynomial_natural_polynomial_unsigned_triple_gen_var_1()
-> It<(IntegerPolynomial, NaturalPolynomial, u64)> {
    Box::new(exhaustive_triples(
        exhaustive_integer_polynomials(),
        exhaustive_natural_polynomials(),
        primitive_int_increasing_inclusive_range(0, 19),
    ))
}

pub fn exhaustive_integer_polynomial_unsigned_polynomial_pair_gen<T: PrimitiveUnsigned>()
-> It<(IntegerPolynomial, UnsignedPolynomial<T>)> {
    Box::new(exhaustive_pairs(
        exhaustive_integer_polynomials(),
        exhaustive_unsigned_polynomials(),
    ))
}

pub fn exhaustive_integer_polynomial_unsigned_polynomial_unsigned_triple_gen_var_1<
    T: PrimitiveUnsigned,
>() -> It<(IntegerPolynomial, UnsignedPolynomial<T>, u64)> {
    Box::new(exhaustive_triples(
        exhaustive_integer_polynomials(),
        exhaustive_unsigned_polynomials(),
        primitive_int_increasing_inclusive_range(0, 19),
    ))
}

pub fn exhaustive_integer_polynomial_unsigned_pair_gen<T: PrimitiveUnsigned>()
-> It<(IntegerPolynomial, T)> {
    Box::new(exhaustive_pairs(
        exhaustive_integer_polynomials(),
        exhaustive_unsigneds(),
    ))
}

pub fn exhaustive_integer_polynomial_unsigned_pair_gen_var_1() -> It<(IntegerPolynomial, u64)> {
    Box::new(exhaustive_pairs_big_tiny(
        exhaustive_integer_polynomials(),
        primitive_int_increasing_inclusive_range(0, 19),
    ))
}

pub fn exhaustive_integer_polynomial_unsigned_unsigned_triple_gen_var_3()
-> It<(IntegerPolynomial, u64, u64)> {
    Box::new(
        exhaustive_triples_xyy(
            exhaustive_integer_polynomials(),
            primitive_int_increasing_inclusive_range(0, 19),
        )
        .map(|(p, start, len)| (p, start, start + len)),
    )
}

pub fn exhaustive_integer_polynomial_unsigned_pair_gen_var_2() -> It<(IntegerPolynomial, u64)> {
    Box::new(
        exhaustive_integer_polynomial_unsigned_pair_gen_var_1()
            .filter(|&(_, k)| k != 0)
            .map(|(p, k)| (p.compose_power_of_x(k), k)),
    )
}

pub fn exhaustive_integer_polynomial_unsigned_pair_gen_var_3<T: PrimitiveUnsigned>()
-> It<(IntegerPolynomial, T)> {
    Box::new(exhaustive_pairs_big_tiny(
        exhaustive_integer_polynomials(),
        exhaustive_unsigneds(),
    ))
}

pub fn exhaustive_integer_polynomial_unsigned_pair_gen_var_4() -> It<(IntegerPolynomial, u64)> {
    Box::new(
        exhaustive_pairs_big_tiny(
            exhaustive_integer_polynomials(),
            exhaustive_unsigneds::<u64>(),
        )
        .map(|(p, k)| {
            let bits = p.height_significant_bits() + 1 + k;
            (p, bits)
        }),
    )
}

pub fn exhaustive_integer_polynomial_unsigned_pair_gen_var_5() -> It<(IntegerPolynomial, u64)> {
    Box::new(exhaustive_pairs_big_tiny(
        exhaustive_integer_polynomials(),
        primitive_int_increasing_inclusive_range(0, 148),
    ))
}

pub fn exhaustive_integer_polynomial_unsigned_pair_gen_var_6() -> It<(IntegerPolynomial, u64)> {
    Box::new(exhaustive_integer_polynomial_unsigned_pair_gen_var_5().filter(|(p, _)| p.len() == 2))
}

// The polynomial `1 + x * q` or `-1 + x * q`.
fn unit_constant_polynomial(q: IntegerPolynomial, positive: bool) -> IntegerPolynomial {
    let one = IntegerPolynomial::one();
    q.mul_power_of_x(1) + if positive { one } else { -one }
}

// Pairs `(p, len)` where the constant coefficient of `p` is 1 or -1 and `len` is at most 19.
pub fn exhaustive_integer_polynomial_unsigned_pair_gen_var_7() -> It<(IntegerPolynomial, u64)> {
    Box::new(
        exhaustive_triples(
            exhaustive_integer_polynomials(),
            exhaustive_bools(),
            primitive_int_increasing_inclusive_range(0, 19),
        )
        .map(|(q, positive, len)| (unit_constant_polynomial(q, positive), len)),
    )
}

pub fn exhaustive_integer_polynomial_unsigned_unsigned_triple_gen_var_1()
-> It<(IntegerPolynomial, u64, u64)> {
    Box::new(
        exhaustive_triples(
            exhaustive_integer_polynomials(),
            exhaustive_unsigneds::<u64>(),
            exhaustive_positive_primitive_ints::<u64>(),
        )
        .filter(|&(_, x, m)| x < m),
    )
}

pub fn exhaustive_integer_polynomial_unsigned_unsigned_triple_gen_var_2()
-> It<(IntegerPolynomial, u64, u64)> {
    Box::new(exhaustive_triples_xyy(
        exhaustive_integer_polynomials(),
        exhaustive_unsigneds::<u64>(),
    ))
}

pub fn exhaustive_natural_polynomial_gen() -> It<NaturalPolynomial> {
    Box::new(exhaustive_natural_polynomials())
}

pub fn exhaustive_natural_polynomial_pair_gen() -> It<(NaturalPolynomial, NaturalPolynomial)> {
    Box::new(exhaustive_pairs_from_single(
        exhaustive_natural_polynomials(),
    ))
}

pub fn exhaustive_natural_polynomial_pair_gen_var_1() -> It<(NaturalPolynomial, NaturalPolynomial)>
{
    Box::new(exhaustive_pairs(
        exhaustive_natural_polynomials_min_degree(4),
        exhaustive_natural_polynomials_min_degree(2),
    ))
}

pub fn exhaustive_natural_polynomial_pair_gen_var_2() -> It<(NaturalPolynomial, NaturalPolynomial)>
{
    Box::new(
        exhaustive_triples(
            exhaustive_natural_polynomials_min_degree(4),
            exhaustive_naturals(),
            exhaustive_positive_naturals(),
        )
        .map(|(p, a, b)| (p, NaturalPolynomial::from_coefficients_asc(vec![a, b]))),
    )
}

pub fn exhaustive_natural_polynomial_triple_gen()
-> It<(NaturalPolynomial, NaturalPolynomial, NaturalPolynomial)> {
    Box::new(exhaustive_triples_from_single(
        exhaustive_natural_polynomials(),
    ))
}

pub fn exhaustive_natural_polynomial_unsigned_pair_gen<T: PrimitiveUnsigned>()
-> It<(NaturalPolynomial, T)> {
    Box::new(exhaustive_pairs(
        exhaustive_natural_polynomials(),
        exhaustive_unsigneds(),
    ))
}

pub fn exhaustive_natural_polynomial_unsigned_polynomial_pair_gen<T: PrimitiveUnsigned>()
-> It<(NaturalPolynomial, UnsignedPolynomial<T>)> {
    Box::new(exhaustive_pairs(
        exhaustive_natural_polynomials(),
        exhaustive_unsigned_polynomials(),
    ))
}

pub fn exhaustive_natural_polynomial_unsigned_polynomial_unsigned_triple_gen_var_1<
    T: PrimitiveUnsigned,
>() -> It<(NaturalPolynomial, UnsignedPolynomial<T>, u64)> {
    Box::new(exhaustive_triples(
        exhaustive_natural_polynomials(),
        exhaustive_unsigned_polynomials(),
        primitive_int_increasing_inclusive_range(0, 19),
    ))
}

pub fn exhaustive_natural_polynomial_natural_pair_gen() -> It<(NaturalPolynomial, Natural)> {
    Box::new(exhaustive_pairs(
        exhaustive_natural_polynomials(),
        exhaustive_naturals(),
    ))
}

pub fn exhaustive_natural_polynomial_natural_natural_triple_gen()
-> It<(NaturalPolynomial, Natural, Natural)> {
    Box::new(exhaustive_triples_xyy(
        exhaustive_natural_polynomials(),
        exhaustive_naturals(),
    ))
}

pub fn exhaustive_natural_polynomial_natural_pair_gen_var_1() -> It<(NaturalPolynomial, Natural)> {
    Box::new(exhaustive_pairs(
        exhaustive_natural_polynomials(),
        exhaustive_positive_naturals(),
    ))
}

pub fn exhaustive_natural_polynomial_natural_pair_gen_var_2() -> It<(NaturalPolynomial, Natural)> {
    Box::new(exhaustive_pairs(
        exhaustive_natural_polynomials_min_degree(50),
        exhaustive_naturals(),
    ))
}

pub fn exhaustive_natural_polynomial_natural_pair_gen_var_3() -> It<(NaturalPolynomial, Natural)> {
    Box::new(exhaustive_pairs(
        exhaustive_natural_polynomials(),
        exhaustive_natural_inclusive_range(Natural::ZERO, Natural::from(3u32)),
    ))
}

pub fn exhaustive_natural_polynomial_natural_pair_gen_var_4() -> It<(NaturalPolynomial, Natural)> {
    Box::new(
        exhaustive_pairs(
            exhaustive_natural_polynomials(),
            exhaustive_prime_naturals(),
        )
        .filter(|(p, m)| p.mod_is_reduced(m)),
    )
}

pub fn exhaustive_natural_polynomial_natural_unsigned_triple_gen_var_1()
-> It<(NaturalPolynomial, Natural, u64)> {
    Box::new(
        exhaustive_triples(
            exhaustive_natural_polynomials(),
            exhaustive_naturals(),
            exhaustive_unsigneds::<u64>(),
        )
        .map(|(p, x, mut pow)| {
            pow += max(p.height_significant_bits(), x.significant_bits());
            (p, x, pow)
        }),
    )
}

pub fn exhaustive_natural_polynomial_natural_unsigned_triple_gen_var_2()
-> It<(NaturalPolynomial, Natural, u64)> {
    Box::new(
        exhaustive_triples(
            exhaustive_natural_polynomials_min_degree(50),
            exhaustive_naturals(),
            exhaustive_unsigneds::<u64>(),
        )
        .map(|(p, x, mut pow)| {
            pow += max(p.height_significant_bits(), x.significant_bits());
            (p, x, pow)
        }),
    )
}

pub fn exhaustive_natural_polynomial_natural_unsigned_triple_gen_var_3()
-> It<(NaturalPolynomial, Natural, u64)> {
    Box::new(
        exhaustive_triples(
            exhaustive_natural_polynomials(),
            exhaustive_natural_inclusive_range(Natural::ZERO, Natural::from(3u32)),
            exhaustive_unsigneds::<u64>(),
        )
        .map(|(p, x, mut pow)| {
            pow += max(p.height_significant_bits(), x.significant_bits());
            (p, x, pow)
        }),
    )
}

pub fn exhaustive_natural_polynomial_natural_natural_unsigned_quadruple_gen_var_1()
-> It<(NaturalPolynomial, Natural, Natural, u64)> {
    Box::new(
        exhaustive_quadruples_xyyz(
            exhaustive_natural_polynomials(),
            exhaustive_naturals(),
            exhaustive_unsigneds::<u64>(),
        )
        .map(|(p, x, y, mut pow)| {
            pow += max(
                p.height_significant_bits(),
                max(x.significant_bits(), y.significant_bits()),
            );
            (p, x, y, pow)
        }),
    )
}

pub fn exhaustive_natural_polynomial_unsigned_unsigned_triple_gen_var_1<T: PrimitiveUnsigned>()
-> It<(NaturalPolynomial, T, u64)> {
    Box::new(
        exhaustive_triples_custom_output(
            exhaustive_natural_polynomials(),
            exhaustive_unsigneds::<T>(),
            exhaustive_unsigneds::<u64>(),
            BitDistributorOutputType::normal(1),
            BitDistributorOutputType::tiny(),
            BitDistributorOutputType::tiny(),
        )
        .map(|(p, bits, mut pow)| {
            pow += p.height_significant_bits();
            (p, bits, pow)
        }),
    )
}

pub fn exhaustive_natural_polynomial_unsigned_unsigned_triple_gen_var_4()
-> It<(NaturalPolynomial, u64, u64)> {
    Box::new(
        exhaustive_triples_xyy(
            exhaustive_natural_polynomials(),
            exhaustive_unsigneds::<u64>(),
        )
        .map(|(p, e, mut pow)| {
            pow += p.height_significant_bits();
            (p, e, pow)
        }),
    )
}

pub fn exhaustive_natural_polynomial_unsigned_unsigned_unsigned_quadruple_gen_var_1()
-> It<(NaturalPolynomial, u64, u64, u64)> {
    Box::new(
        exhaustive_quadruples_xyyz(
            exhaustive_natural_polynomials(),
            exhaustive_unsigneds::<u64>(),
            exhaustive_unsigneds::<u64>(),
        )
        .map(|(p, e, len, mut pow)| {
            pow += p.height_significant_bits();
            (p, e, len, pow)
        }),
    )
}

pub fn exhaustive_natural_polynomial_natural_polynomial_unsigned_triple_gen_var_1()
-> It<(NaturalPolynomial, NaturalPolynomial, u64)> {
    Box::new(
        exhaustive_triples_xxy(
            exhaustive_natural_polynomials(),
            exhaustive_unsigneds::<u64>(),
        )
        .map(|(p, q, mut pow)| {
            pow += max(p.height_significant_bits(), q.height_significant_bits());
            (p, q, pow)
        }),
    )
}

pub fn exhaustive_natural_polynomial_natural_polynomial_unsigned_triple_gen_var_2()
-> It<(NaturalPolynomial, NaturalPolynomial, u64)> {
    Box::new(exhaustive_triples_xxy(
        exhaustive_natural_polynomials(),
        primitive_int_increasing_inclusive_range(0, 19),
    ))
}

// Quadruples `(p, q, low, high)` where `low <= high <= 19`.
pub fn exhaustive_natural_polynomial_natural_polynomial_unsigned_unsigned_quadruple_gen_var_1()
-> It<(NaturalPolynomial, NaturalPolynomial, u64, u64)> {
    Box::new(
        exhaustive_triples_xxy(
            exhaustive_natural_polynomials(),
            exhaustive_pairs_from_single(primitive_int_increasing_inclusive_range(0, 19))
                .filter(|&(low, high)| low <= high),
        )
        .map(|(p, q, (low, high))| (p, q, low, high)),
    )
}

pub fn exhaustive_natural_polynomial_pair_unsigned_unsigned_quadruple_gen_var_1()
-> It<(NaturalPolynomial, NaturalPolynomial, u64, u64)> {
    Box::new(
        exhaustive_quadruples_xxyz(
            exhaustive_natural_polynomials(),
            primitive_int_increasing_inclusive_range(0, 19),
            exhaustive_unsigneds::<u64>(),
        )
        .map(|(p, q, len, mut pow)| {
            pow += max(p.height_significant_bits(), q.height_significant_bits());
            (p, q, len, pow)
        }),
    )
}

pub fn exhaustive_natural_polynomial_pair_unsigned_unsigned_quadruple_gen_var_2()
-> It<(NaturalPolynomial, NaturalPolynomial, u64, u64)> {
    Box::new(
        exhaustive_quadruples_xxyz(
            exhaustive_natural_polynomials(),
            primitive_int_increasing_inclusive_range(0, 19),
            exhaustive_unsigneds::<u64>(),
        )
        .map(|(p, q, len, mut pow)| {
            pow += max(p.height_significant_bits(), q.height_significant_bits());
            (p, q.mul_power_of_x(1), len, pow)
        }),
    )
}

pub fn exhaustive_natural_polynomial_pair_unsigned_unsigned_quadruple_gen_var_3()
-> It<(NaturalPolynomial, NaturalPolynomial, u64, u64)> {
    Box::new(
        exhaustive_quadruples_xxyz(
            exhaustive_natural_polynomials(),
            primitive_int_increasing_inclusive_range(0, 1000),
            exhaustive_unsigneds::<u64>(),
        )
        .map(|(p, q, len, mut pow)| {
            pow += max(p.height_significant_bits(), q.height_significant_bits());
            (p, q.mul_power_of_x(1), len, pow)
        }),
    )
}

pub fn exhaustive_natural_polynomial_pair_unsigned_natural_quadruple_gen_var_1()
-> It<(NaturalPolynomial, NaturalPolynomial, u64, Natural)> {
    Box::new(
        exhaustive_quadruples_xxyz(
            exhaustive_natural_polynomials(),
            primitive_int_increasing_inclusive_range(0, 19),
            exhaustive_naturals(),
        )
        .map(|(p, q, len, m)| {
            let m = max(p.height_ref(), q.height_ref()) + m + Natural::ONE;
            (p, q, len, m)
        }),
    )
}

pub fn exhaustive_natural_polynomial_pair_unsigned_natural_quadruple_gen_var_4()
-> It<(NaturalPolynomial, NaturalPolynomial, u64, Natural)> {
    Box::new(
        exhaustive_quadruples_xxyz(
            exhaustive_natural_polynomials(),
            primitive_int_increasing_inclusive_range(0, 19),
            exhaustive_naturals(),
        )
        .map(|(p, q, len, m)| {
            let m = max(p.height_ref(), q.height_ref()) + m + Natural::ONE;
            (p, q, len, m)
        })
        .filter(|(_, q, _, m)| q.coefficient(0).coprime_with(m)),
    )
}

pub fn exhaustive_natural_polynomial_pair_unsigned_natural_quadruple_gen_var_5()
-> It<(NaturalPolynomial, NaturalPolynomial, u64, Natural)> {
    Box::new(
        exhaustive_quadruples_xxyz(
            exhaustive_natural_polynomials(),
            primitive_int_increasing_inclusive_range(0, 1000),
            exhaustive_naturals(),
        )
        .map(|(p, q, len, m)| {
            let m = max(p.height_ref(), q.height_ref()) + m + Natural::ONE;
            (p, q, len, m)
        })
        .filter(|(_, q, _, m)| q.coefficient(0).coprime_with(m)),
    )
}

pub fn exhaustive_natural_polynomial_pair_unsigned_unsigned_quadruple_gen_var_4()
-> It<(NaturalPolynomial, NaturalPolynomial, u64, u64)> {
    Box::new(
        exhaustive_quadruples_xxyz(
            exhaustive_natural_polynomials(),
            primitive_int_increasing_inclusive_range(0, 19),
            exhaustive_unsigneds::<u64>(),
        )
        .map(|(p, q, len, mut pow)| {
            pow += max(p.height_significant_bits(), q.height_significant_bits());
            (p, q, len, pow)
        })
        .filter(|(_, q, _, pow)| *pow == 0 || q.coefficient(0).odd()),
    )
}

pub fn exhaustive_natural_polynomial_pair_unsigned_unsigned_quadruple_gen_var_5()
-> It<(NaturalPolynomial, NaturalPolynomial, u64, u64)> {
    Box::new(
        exhaustive_quadruples_xxyz(
            exhaustive_natural_polynomials(),
            primitive_int_increasing_inclusive_range(0, 1000),
            exhaustive_unsigneds::<u64>(),
        )
        .map(|(p, q, len, mut pow)| {
            pow += max(p.height_significant_bits(), q.height_significant_bits());
            (p, q, len, pow)
        })
        .filter(|(_, q, _, pow)| *pow == 0 || q.coefficient(0).odd()),
    )
}

pub fn exhaustive_natural_polynomial_pair_unsigned_natural_quadruple_gen_var_2()
-> It<(NaturalPolynomial, NaturalPolynomial, u64, Natural)> {
    Box::new(
        exhaustive_quadruples_xxyz(
            exhaustive_natural_polynomials(),
            primitive_int_increasing_inclusive_range(0, 19),
            exhaustive_naturals(),
        )
        .map(|(p, q, len, m)| {
            let m = max(p.height_ref(), q.height_ref()) + m + Natural::ONE;
            (p, q.mul_power_of_x(1), len, m)
        }),
    )
}

pub fn exhaustive_natural_polynomial_pair_unsigned_natural_quadruple_gen_var_3()
-> It<(NaturalPolynomial, NaturalPolynomial, u64, Natural)> {
    Box::new(
        exhaustive_quadruples_xxyz(
            exhaustive_natural_polynomials(),
            primitive_int_increasing_inclusive_range(0, 1000),
            exhaustive_naturals(),
        )
        .map(|(p, q, len, m)| {
            let m = max(p.height_ref(), q.height_ref()) + m + Natural::ONE;
            (p, q.mul_power_of_x(1), len, m)
        }),
    )
}

pub fn exhaustive_natural_polynomial_natural_polynomial_natural_triple_gen_var_1()
-> It<(NaturalPolynomial, NaturalPolynomial, Natural)> {
    Box::new(
        exhaustive_triples_xxy(exhaustive_natural_polynomials(), exhaustive_naturals()).map(
            |(p, q, m)| {
                let m = max(p.height_ref(), q.height_ref()) + m + Natural::ONE;
                (p, q, m)
            },
        ),
    )
}

pub fn exhaustive_natural_polynomial_natural_polynomial_natural_triple_gen_var_2()
-> It<(NaturalPolynomial, NaturalPolynomial, Natural)> {
    Box::new(
        exhaustive_natural_polynomial_natural_polynomial_natural_triple_gen_var_1().filter(
            |(_, q, m)| {
                q.coefficients_asc()
                    .last()
                    .is_some_and(|y| y.coprime_with(m))
            },
        ),
    )
}

pub fn exhaustive_natural_polynomial_natural_polynomial_natural_triple_gen_var_3()
-> It<(NaturalPolynomial, NaturalPolynomial, Natural)> {
    Box::new(
        exhaustive_natural_polynomial_natural_polynomial_natural_triple_gen_var_2()
            .map(|(p, q, m)| ((&q).mod_mul(&p, &m), q, m)),
    )
}

pub fn exhaustive_natural_polynomial_natural_polynomial_natural_triple_gen_var_4()
-> It<(NaturalPolynomial, NaturalPolynomial, Natural)> {
    Box::new(
        exhaustive_natural_polynomial_natural_polynomial_natural_triple_gen_var_3()
            .filter(|(_, q, _)| q.coefficients_asc().len() > 1),
    )
}

pub fn exhaustive_natural_polynomial_natural_polynomial_natural_triple_gen_var_5()
-> It<(NaturalPolynomial, NaturalPolynomial, Natural)> {
    Box::new(
        exhaustive_triples_xxy(
            exhaustive_natural_polynomials(),
            exhaustive_prime_naturals(),
        )
        .filter(|(p, q, m)| p.mod_is_reduced(m) && q.mod_is_reduced(m)),
    )
}

pub fn exhaustive_natural_polynomial_natural_natural_triple_gen_var_1()
-> It<(NaturalPolynomial, Natural, Natural)> {
    Box::new(
        exhaustive_triples_xyy(exhaustive_natural_polynomials(), exhaustive_naturals()).map(
            |(p, x, m)| {
                let m = max(p.height_ref(), &x) + m + Natural::ONE;
                (p, x, m)
            },
        ),
    )
}

pub fn exhaustive_natural_polynomial_natural_natural_triple_gen_var_2()
-> It<(NaturalPolynomial, Natural, Natural)> {
    Box::new(
        exhaustive_triples_xyy(
            exhaustive_natural_polynomials_min_degree(50),
            exhaustive_naturals(),
        )
        .map(|(p, x, m)| {
            let m = max(p.height_ref(), &x) + m + Natural::ONE;
            (p, x, m)
        }),
    )
}

pub fn exhaustive_natural_polynomial_natural_natural_triple_gen_var_3()
-> It<(NaturalPolynomial, Natural, Natural)> {
    Box::new(
        exhaustive_triples(
            exhaustive_natural_polynomials(),
            exhaustive_natural_inclusive_range(Natural::ZERO, Natural::from(3u32)),
            exhaustive_naturals(),
        )
        .map(|(p, x, m)| {
            let m = max(p.height_ref(), &x) + m + Natural::ONE;
            (p, x, m)
        }),
    )
}

pub fn exhaustive_natural_polynomial_natural_natural_natural_quadruple_gen_var_1()
-> It<(NaturalPolynomial, Natural, Natural, Natural)> {
    Box::new(
        exhaustive_quadruples_xyyz(
            exhaustive_natural_polynomials(),
            exhaustive_naturals(),
            exhaustive_naturals(),
        )
        .map(|(p, x, y, m)| {
            let m = max(p.height_ref(), max(&x, &y)) + m + Natural::ONE;
            (p, x, y, m)
        }),
    )
}

pub fn exhaustive_natural_polynomial_unsigned_natural_triple_gen_var_1<T: PrimitiveUnsigned>()
-> It<(NaturalPolynomial, T, Natural)> {
    Box::new(
        exhaustive_triples_custom_output(
            exhaustive_natural_polynomials(),
            exhaustive_unsigneds::<T>(),
            exhaustive_naturals(),
            BitDistributorOutputType::normal(1),
            BitDistributorOutputType::tiny(),
            BitDistributorOutputType::normal(1),
        )
        .map(|(p, bits, m)| {
            let m = p.height_ref() + m + Natural::ONE;
            (p, bits, m)
        }),
    )
}

pub fn exhaustive_natural_polynomial_unsigned_natural_triple_gen_var_3()
-> It<(NaturalPolynomial, u64, Natural)> {
    Box::new(
        exhaustive_triples(
            exhaustive_natural_polynomials(),
            exhaustive_unsigneds::<u64>(),
            exhaustive_naturals(),
        )
        .map(|(p, e, m)| {
            let m = p.height_ref() + m + Natural::ONE;
            (p, e, m)
        }),
    )
}

pub fn exhaustive_natural_polynomial_unsigned_natural_triple_gen_var_4()
-> It<(NaturalPolynomial, u64, Natural)> {
    Box::new(
        exhaustive_triples(
            exhaustive_natural_polynomials(),
            primitive_int_increasing_inclusive_range(0, 1000),
            exhaustive_naturals(),
        )
        .map(|(p, e, m)| {
            let m = p.height_ref() + m + Natural::ONE;
            (p, e, m)
        }),
    )
}

pub fn exhaustive_natural_polynomial_unsigned_unsigned_triple_gen_var_6()
-> It<(NaturalPolynomial, u64, u64)> {
    Box::new(
        exhaustive_triples(
            exhaustive_natural_polynomials(),
            primitive_int_increasing_inclusive_range(0, 1000),
            exhaustive_unsigneds::<u64>(),
        )
        .map(|(p, len, mut pow)| {
            pow += p.height_significant_bits();
            (p, len, pow)
        }),
    )
}

pub fn exhaustive_natural_polynomial_unsigned_unsigned_natural_quadruple_gen_var_1()
-> It<(NaturalPolynomial, u64, u64, Natural)> {
    Box::new(
        exhaustive_quadruples_xyyz(
            exhaustive_natural_polynomials(),
            exhaustive_unsigneds::<u64>(),
            exhaustive_naturals(),
        )
        .map(|(p, e, len, m)| {
            let m = p.height_ref() + m + Natural::ONE;
            (p, e, len, m)
        }),
    )
}

pub fn exhaustive_natural_polynomial_unsigned_natural_triple_gen_var_2()
-> It<(NaturalPolynomial, u64, Natural)> {
    Box::new(
        exhaustive_triples(
            exhaustive_natural_polynomials(),
            primitive_int_increasing_inclusive_range(0, 7),
            exhaustive_naturals(),
        )
        .map(|(p, n, m)| {
            let m = p.height_ref() + m + Natural::ONE;
            (p, n, m)
        }),
    )
}

pub fn exhaustive_natural_polynomial_unsigned_unsigned_triple_gen_var_2()
-> It<(NaturalPolynomial, u64, u64)> {
    Box::new(
        exhaustive_triples(
            exhaustive_natural_polynomials(),
            primitive_int_increasing_inclusive_range(0, 7),
            exhaustive_unsigneds::<u64>(),
        )
        .map(|(p, n, mut pow)| {
            pow += p.height_significant_bits();
            (p, n, pow)
        }),
    )
}

pub fn exhaustive_natural_polynomial_natural_vec_pair_gen() -> It<(NaturalPolynomial, Vec<Natural>)>
{
    Box::new(exhaustive_pairs(
        exhaustive_natural_polynomials(),
        exhaustive_vecs(exhaustive_naturals()),
    ))
}

pub fn exhaustive_natural_polynomial_natural_vec_natural_triple_gen_var_1()
-> It<(NaturalPolynomial, Vec<Natural>, Natural)> {
    Box::new(
        exhaustive_triples(
            exhaustive_natural_polynomials(),
            exhaustive_vecs(exhaustive_naturals()),
            exhaustive_naturals(),
        )
        .map(|(p, xs, m)| {
            let m = xs.iter().fold(p.height_ref().clone(), |max, x| {
                if *x > max { x.clone() } else { max }
            }) + m
                + Natural::ONE;
            (p, xs, m)
        }),
    )
}

pub fn exhaustive_natural_polynomial_natural_vec_unsigned_triple_gen_var_1()
-> It<(NaturalPolynomial, Vec<Natural>, u64)> {
    Box::new(
        exhaustive_triples(
            exhaustive_natural_polynomials(),
            exhaustive_vecs(exhaustive_naturals()),
            exhaustive_unsigneds::<u64>(),
        )
        .map(|(p, xs, mut pow)| {
            pow += xs
                .iter()
                .map(SignificantBits::significant_bits)
                .fold(p.height_significant_bits(), max);
            (p, xs, pow)
        }),
    )
}

pub fn exhaustive_natural_polynomial_gaussian_integer_pair_gen()
-> It<(NaturalPolynomial, GaussianInteger)> {
    Box::new(exhaustive_pairs(
        exhaustive_natural_polynomials(),
        exhaustive_gaussian_integers(),
    ))
}

pub fn exhaustive_natural_polynomial_integer_pair_gen() -> It<(NaturalPolynomial, Integer)> {
    Box::new(exhaustive_pairs(
        exhaustive_natural_polynomials(),
        exhaustive_integers(),
    ))
}

pub fn exhaustive_integer_polynomial_gen() -> It<IntegerPolynomial> {
    Box::new(exhaustive_integer_polynomials())
}

pub fn exhaustive_gaussian_integer_gen() -> It<GaussianInteger> {
    Box::new(exhaustive_gaussian_integers())
}

pub fn exhaustive_gaussian_integer_pair_gen() -> It<(GaussianInteger, GaussianInteger)> {
    Box::new(exhaustive_pairs_from_single(exhaustive_gaussian_integers()))
}

pub fn exhaustive_gaussian_integer_pair_gen_var_1() -> It<(GaussianInteger, GaussianInteger)> {
    Box::new(
        exhaustive_pairs(
            exhaustive_gaussian_integers(),
            exhaustive_gaussian_integers().filter(|x| x.real != 0u32 || x.imaginary != 0u32),
        )
        .map(|(x, y)| (x * &y, y)),
    )
}

pub fn exhaustive_gaussian_integer_pair_gen_var_2() -> It<(GaussianInteger, GaussianInteger)> {
    exhaustive_gaussian_integer_pair_gen_var_1()
}

pub fn exhaustive_gaussian_integer_pair_gen_var_3() -> It<(GaussianInteger, GaussianInteger)> {
    Box::new(exhaustive_pairs(
        exhaustive_gaussian_integers(),
        exhaustive_gaussian_integers().filter(|x| x.real != 0u32 || x.imaginary != 0u32),
    ))
}

pub fn exhaustive_gaussian_integer_triple_gen()
-> It<(GaussianInteger, GaussianInteger, GaussianInteger)> {
    Box::new(exhaustive_triples_from_single(
        exhaustive_gaussian_integers(),
    ))
}

pub fn exhaustive_gaussian_integer_quadruple_gen() -> It<(
    GaussianInteger,
    GaussianInteger,
    GaussianInteger,
    GaussianInteger,
)> {
    Box::new(exhaustive_quadruples_from_single(
        exhaustive_gaussian_integers(),
    ))
}

// All purely real `GaussianInteger`s.
pub fn exhaustive_gaussian_integer_gen_var_1() -> It<GaussianInteger> {
    Box::new(exhaustive_real_gaussian_integers())
}

// All purely imaginary `GaussianInteger`s.
pub fn exhaustive_gaussian_integer_gen_var_2() -> It<GaussianInteger> {
    Box::new(exhaustive_imaginary_gaussian_integers())
}

pub fn exhaustive_gaussian_integer_gen_var_3() -> It<GaussianInteger> {
    Box::new(exhaustive_gaussian_integers().filter(|x| x.real != 0u32 || x.imaginary != 0u32))
}

pub fn exhaustive_gaussian_integer_gen_var_4() -> It<GaussianInteger> {
    Box::new(exhaustive_gaussian_integers().map(Square::square))
}

// -- (GaussianInteger, Integer) --

pub fn exhaustive_gaussian_integer_integer_pair_gen() -> It<(GaussianInteger, Integer)> {
    Box::new(exhaustive_pairs(
        exhaustive_gaussian_integers(),
        exhaustive_integers(),
    ))
}

// -- (GaussianInteger, Natural) --

pub fn exhaustive_gaussian_integer_natural_pair_gen() -> It<(GaussianInteger, Natural)> {
    Box::new(exhaustive_pairs(
        exhaustive_gaussian_integers(),
        exhaustive_naturals(),
    ))
}

pub fn exhaustive_gaussian_integer_natural_pair_gen_var_1() -> It<(GaussianInteger, Natural)> {
    Box::new(exhaustive_pairs(
        exhaustive_gaussian_integers(),
        exhaustive_positive_naturals(),
    ))
}

// -- (GaussianInteger, PrimitiveFloat) --

pub fn exhaustive_gaussian_integer_primitive_float_pair_gen<T: PrimitiveFloat>()
-> It<(GaussianInteger, T)> {
    Box::new(exhaustive_pairs(
        exhaustive_gaussian_integers(),
        exhaustive_primitive_floats(),
    ))
}

// -- (GaussianInteger, PrimitiveUnsigned) (small shift amounts) --

pub fn exhaustive_gaussian_integer_unsigned_pair_gen_var_1<T: PrimitiveUnsigned>()
-> It<(GaussianInteger, T)> {
    Box::new(exhaustive_pairs_big_tiny(
        exhaustive_gaussian_integers(),
        exhaustive_unsigneds(),
    ))
}

pub fn exhaustive_gaussian_integer_unsigned_pair_gen_var_2<T: PrimitiveUnsigned>()
-> It<(GaussianInteger, T)> {
    Box::new(exhaustive_pairs_big_tiny(
        exhaustive_gaussian_integers(),
        exhaustive_positive_primitive_ints(),
    ))
}

// -- (GaussianInteger, PrimitiveSigned) --

pub fn exhaustive_gaussian_integer_signed_pair_gen<T: PrimitiveSigned>() -> It<(GaussianInteger, T)>
{
    Box::new(exhaustive_pairs(
        exhaustive_gaussian_integers(),
        exhaustive_signeds(),
    ))
}

// -- (GaussianInteger, PrimitiveUnsigned) --

pub fn exhaustive_gaussian_integer_unsigned_pair_gen<T: PrimitiveUnsigned>()
-> It<(GaussianInteger, T)> {
    Box::new(exhaustive_pairs(
        exhaustive_gaussian_integers(),
        exhaustive_unsigneds(),
    ))
}

// -- Integer --

pub fn exhaustive_integer_gen() -> It<Integer> {
    Box::new(exhaustive_integers())
}

pub fn exhaustive_integer_gen_var_1<T: PrimitiveFloat>() -> It<Integer>
where
    Natural: TryFrom<T, Error = UnsignedFromFloatError>,
{
    Box::new(
        once(Integer::ZERO).chain(
            lex_pairs(
                exhaustive_positive_float_naturals::<T>(0),
                exhaustive_bools(),
            )
            .map(|(n, b)| Integer::from_sign_and_abs(b, n)),
        ),
    )
}

pub fn exhaustive_integer_gen_var_2<T: for<'a> ConvertibleFrom<&'a Natural> + PrimitiveFloat>()
-> It<Integer> {
    Box::new(
        lex_pairs(exhaustive_natural_gen_var_4::<T>(), exhaustive_bools())
            .map(|(n, b)| Integer::from_sign_and_abs(b, n)),
    )
}

pub fn exhaustive_integer_gen_var_3<T: PrimitiveFloat>() -> It<Integer>
where
    Natural: TryFrom<T, Error = UnsignedFromFloatError>,
{
    Box::new(
        lex_pairs(exhaustive_natural_gen_var_5::<T>(), exhaustive_bools())
            .map(|(n, b)| Integer::from_sign_and_abs(b, n)),
    )
}

pub fn exhaustive_integer_gen_var_4() -> It<Integer> {
    Box::new(exhaustive_natural_integers())
}

pub fn exhaustive_integer_gen_var_5<T: PrimitiveUnsigned>() -> It<Integer>
where
    Integer: From<T>,
{
    Box::new(exhaustive_unsigneds::<T>().map(Integer::from))
}

pub fn exhaustive_integer_gen_var_6<T: PrimitiveSigned>() -> It<Integer>
where
    Integer: From<T>,
{
    Box::new(exhaustive_natural_signeds::<T>().map(Integer::from))
}

pub fn exhaustive_integer_gen_var_7() -> It<Integer> {
    Box::new(exhaustive_negative_integers())
}

pub fn exhaustive_integer_gen_var_8() -> It<Integer> {
    Box::new(exhaustive_nonzero_integers())
}

pub fn exhaustive_integer_gen_var_9() -> It<Integer> {
    Box::new(exhaustive_natural_integers().map(|n| (n << 1u32) | Integer::ONE))
}

// -- (Integer, Integer) --

pub fn exhaustive_integer_pair_gen() -> It<(Integer, Integer)> {
    Box::new(exhaustive_pairs_from_single(exhaustive_integers()))
}

pub fn exhaustive_integer_pair_gen_var_1() -> It<(Integer, Integer)> {
    Box::new(exhaustive_pairs(
        exhaustive_integers(),
        exhaustive_nonzero_integers(),
    ))
}

pub fn exhaustive_integer_pair_gen_var_2() -> It<(Integer, Integer)> {
    Box::new(
        exhaustive_pairs(exhaustive_integers(), exhaustive_nonzero_integers())
            .map(|(x, y)| (x * &y, y)),
    )
}

pub fn exhaustive_integer_pair_gen_var_3() -> It<(Integer, Integer)> {
    Box::new(
        exhaustive_pairs(exhaustive_integers(), exhaustive_nonzero_integers())
            .filter(|(x, y)| !x.divisible_by(y)),
    )
}

pub fn exhaustive_integer_pair_gen_var_4() -> It<(Integer, Integer)> {
    Box::new(
        exhaustive_pairs(exhaustive_integers(), exhaustive_natural_integers())
            .map(|(a, n)| (a, (n << 1u32) | Integer::ONE)),
    )
}

pub fn exhaustive_integer_pair_gen_var_5() -> It<(Integer, Integer)> {
    Box::new(
        exhaustive_pairs_from_single(exhaustive_integers())
            .filter(|(x, y)| x.unsigned_abs_ref().coprime_with(y.unsigned_abs_ref())),
    )
}

pub fn exhaustive_integer_pair_gen_var_6() -> It<(Integer, Integer)> {
    Box::new(
        exhaustive_pairs_from_single(
            exhaustive_natural_integers().map(|n| (n << 1u32) | Integer::ONE),
        )
        .filter(|(x, y)| x.unsigned_abs_ref().coprime_with(y.unsigned_abs_ref())),
    )
}

pub fn exhaustive_integer_pair_gen_var_7() -> It<(Integer, Integer)> {
    Box::new(exhaustive_pairs_big_tiny(
        exhaustive_integers(),
        exhaustive_unsigneds::<Limb>().map(Integer::from),
    ))
}

pub fn exhaustive_integer_pair_gen_var_9() -> It<(Integer, Integer)> {
    Box::new(
        exhaustive_pairs(exhaustive_integers(), exhaustive_integers())
            .filter(|(_, y): &(Integer, Integer)| *y > 1u32 || *y < -1i32),
    )
}

// -- (Integer, Integer, Integer) --

pub fn exhaustive_integer_triple_gen() -> It<(Integer, Integer, Integer)> {
    Box::new(exhaustive_triples_from_single(exhaustive_integers()))
}

pub fn exhaustive_integer_quadruple_gen() -> It<(Integer, Integer, Integer, Integer)> {
    Box::new(exhaustive_quadruples_from_single(exhaustive_integers()))
}

pub fn exhaustive_integer_triple_gen_var_1() -> It<(Integer, Integer, Integer)> {
    Box::new(exhaustive_triples_from_single(exhaustive_natural_integers()))
}

pub fn exhaustive_integer_triple_gen_var_2() -> It<(Integer, Integer, Integer)> {
    Box::new(
        exhaustive_triples_xxy(exhaustive_integers(), exhaustive_natural_integers())
            .map(|(a, b, n)| (a, b, (n << 1u32) | Integer::ONE)),
    )
}

pub fn exhaustive_integer_triple_gen_var_3() -> It<(Integer, Integer, Integer)> {
    Box::new(
        exhaustive_triples_xyy(exhaustive_integers(), exhaustive_natural_integers())
            .map(|(a, m, n)| (a, (m << 1u32) | Integer::ONE, (n << 1u32) | Integer::ONE)),
    )
}

// -- (Integer, Integer, Integer, PrimitiveUnsigned) --

pub fn exhaustive_integer_integer_integer_unsigned_quadruple_gen_var_1<T: PrimitiveUnsigned>()
-> It<(Integer, Integer, Integer, T)> {
    Box::new(exhaustive_quadruples_xxxy_custom_output(
        exhaustive_integers(),
        exhaustive_unsigneds::<T>(),
        BitDistributorOutputType::normal(1),
        BitDistributorOutputType::normal(1),
        BitDistributorOutputType::normal(1),
        BitDistributorOutputType::tiny(),
    ))
}

// -- (Integer, Integer, Natural) --

pub fn exhaustive_integer_integer_natural_triple_gen() -> It<(Integer, Integer, Natural)> {
    Box::new(exhaustive_triples_xxy(
        exhaustive_integers(),
        exhaustive_naturals(),
    ))
}

pub fn exhaustive_integer_integer_natural_triple_gen_var_1() -> It<(Integer, Integer, Natural)> {
    Box::new(
        exhaustive_triples_xxy(exhaustive_integers(), exhaustive_naturals())
            .map(|(x, y, m)| ((&y).add_mul(&x, &Integer::from(&m)), y, m)),
    )
}

pub fn exhaustive_integer_integer_natural_triple_gen_var_2() -> It<(Integer, Integer, Natural)> {
    Box::new(
        exhaustive_triples_xxy(exhaustive_integers(), exhaustive_naturals())
            .filter(|(x, y, m)| !x.eq_mod(y, m)),
    )
}

// -- (Integer, Integer, PrimitiveFloat) --

pub fn exhaustive_integer_integer_primitive_float_triple_gen<T: PrimitiveFloat>()
-> It<(Integer, Integer, T)> {
    Box::new(exhaustive_triples_xxy(
        exhaustive_integers(),
        exhaustive_primitive_floats(),
    ))
}

// -- (Integer, Integer, PrimitiveSigned) --

pub fn exhaustive_integer_integer_signed_triple_gen<T: PrimitiveSigned>()
-> It<(Integer, Integer, T)> {
    Box::new(exhaustive_triples_xxy(
        exhaustive_integers(),
        exhaustive_signeds::<T>(),
    ))
}

// -- (Integer, Integer, PrimitiveUnsigned) --

pub fn exhaustive_integer_integer_unsigned_triple_gen<T: PrimitiveUnsigned>()
-> It<(Integer, Integer, T)> {
    Box::new(exhaustive_triples_xxy(
        exhaustive_integers(),
        exhaustive_unsigneds::<T>(),
    ))
}

pub fn exhaustive_integer_integer_unsigned_triple_gen_var_1<T: PrimitiveUnsigned>()
-> It<(Integer, Integer, T)> {
    Box::new(exhaustive_triples_xxy_custom_output(
        exhaustive_integers(),
        exhaustive_unsigneds::<T>(),
        BitDistributorOutputType::normal(1),
        BitDistributorOutputType::normal(1),
        BitDistributorOutputType::tiny(),
    ))
}

pub fn exhaustive_integer_integer_unsigned_triple_gen_var_2<T: PrimitiveUnsigned>()
-> It<(Integer, Integer, T)>
where
    Integer: Shl<T, Output = Integer>,
{
    Box::new(
        exhaustive_triples_xxy_custom_output(
            exhaustive_integers(),
            exhaustive_unsigneds::<T>(),
            BitDistributorOutputType::normal(1),
            BitDistributorOutputType::normal(1),
            BitDistributorOutputType::tiny(),
        )
        .map(|(x, y, pow)| ((x << pow) + &y, y, pow)),
    )
}

pub fn exhaustive_integer_integer_unsigned_triple_gen_var_3<T: PrimitiveUnsigned>()
-> It<(Integer, Integer, T)> {
    Box::new(
        exhaustive_triples_xxy_custom_output(
            exhaustive_integers(),
            exhaustive_unsigneds::<T>(),
            BitDistributorOutputType::normal(1),
            BitDistributorOutputType::normal(1),
            BitDistributorOutputType::tiny(),
        )
        .filter(|&(ref x, ref y, pow)| !x.eq_mod_power_of_2(y, pow.exact_into())),
    )
}

// -- (Integer, Integer, RoundingMode) --

pub fn exhaustive_integer_integer_rounding_mode_triple_gen_var_1()
-> It<(Integer, Integer, RoundingMode)> {
    Box::new(
        exhaustive_triples(
            exhaustive_integers(),
            exhaustive_nonzero_integers(),
            exhaustive_rounding_modes(),
        )
        .map(|(x, y, rm)| {
            if rm == Exact {
                (x * &y, y, rm)
            } else {
                (x, y, rm)
            }
        }),
    )
}

pub(crate) fn round_to_multiple_integer_filter_map(
    x: Integer,
    y: Integer,
    rm: RoundingMode,
) -> Option<(Integer, Integer, RoundingMode)> {
    if x == y {
        Some((x, y, rm))
    } else if y == 0u32 {
        if rm == Down || rm == if x >= 0u32 { Floor } else { Ceiling } || rm == Nearest {
            Some((x, y, rm))
        } else {
            None
        }
    } else if rm == Exact {
        Some((x * &y, y, rm))
    } else {
        Some((x, y, rm))
    }
}

pub fn exhaustive_integer_integer_rounding_mode_triple_gen_var_2()
-> It<(Integer, Integer, RoundingMode)> {
    Box::new(
        exhaustive_triples(
            exhaustive_integers(),
            exhaustive_nonzero_integers(),
            exhaustive_rounding_modes(),
        )
        .filter_map(|(x, y, rm)| round_to_multiple_integer_filter_map(x, y, rm)),
    )
}

pub fn exhaustive_integer_integer_rounding_mode_triple_gen_var_3()
-> It<(Integer, Integer, RoundingMode)> {
    Box::new(
        exhaustive_triples(
            exhaustive_integers(),
            exhaustive_integers(),
            exhaustive_rounding_modes(),
        )
        .filter(|(x, y, rm)| *rm != Exact || x.even() == y.even()),
    )
}

// -- (Integer, Natural) --

pub fn exhaustive_integer_natural_pair_gen() -> It<(Integer, Natural)> {
    Box::new(exhaustive_pairs(
        exhaustive_integers(),
        exhaustive_naturals(),
    ))
}

// -- (Integer, Natural, Natural) --

pub fn exhaustive_integer_natural_natural_triple_gen() -> It<(Integer, Natural, Natural)> {
    Box::new(exhaustive_triples_xyy(
        exhaustive_integers(),
        exhaustive_naturals(),
    ))
}

// -- (Integer, Natural, Natural, Natural) --

pub fn exhaustive_integer_natural_natural_natural_quadruple_gen_var_1()
-> It<(Integer, Natural, Natural, Natural)> {
    Box::new(
        exhaustive_pairs(
            exhaustive_quadruples_from_single(exhaustive_naturals()),
            exhaustive_bools(),
        )
        .map(|((a, e1, b, e2), neg)| {
            let m1 = &a + e1 + Natural::ONE;
            let m2 = &b + e2 + Natural::ONE;
            let r1 = if neg {
                Integer::from(a) - Integer::from(&m1)
            } else {
                Integer::from(a)
            };
            (r1, m1, b, m2)
        }),
    )
}

// -- (Integer, PrimitiveFloat) --

pub fn exhaustive_integer_primitive_float_pair_gen<T: PrimitiveFloat>() -> It<(Integer, T)> {
    Box::new(exhaustive_pairs(
        exhaustive_integers(),
        exhaustive_primitive_floats(),
    ))
}

// -- (Integer, PrimitiveFloat, PrimitiveFloat) --

pub fn exhaustive_integer_primitive_float_primitive_float_triple_gen<T: PrimitiveFloat>()
-> It<(Integer, T, T)> {
    Box::new(exhaustive_triples_xyy(
        exhaustive_integers(),
        exhaustive_primitive_floats(),
    ))
}

// -- (Integer, PrimitiveSigned) --

pub fn exhaustive_integer_signed_pair_gen<T: PrimitiveSigned>() -> It<(Integer, T)> {
    Box::new(exhaustive_pairs(
        exhaustive_integers(),
        exhaustive_signeds(),
    ))
}

pub fn exhaustive_integer_signed_pair_gen_var_1<T: PrimitiveSigned>() -> It<(Integer, T)> {
    Box::new(exhaustive_pairs_big_tiny(
        exhaustive_integers(),
        exhaustive_signeds(),
    ))
}

// -- (Integer, PrimitiveSigned, PrimitiveSigned) --

pub fn exhaustive_integer_signed_signed_triple_gen<T: PrimitiveSigned>() -> It<(Integer, T, T)> {
    Box::new(exhaustive_triples_xyy(
        exhaustive_integers(),
        exhaustive_signeds::<T>(),
    ))
}

// -- (Integer, PrimitiveSigned, PrimitiveUnsigned) --

pub fn exhaustive_integer_signed_unsigned_triple_gen_var_1<
    T: PrimitiveSigned,
    U: PrimitiveUnsigned,
>() -> It<(Integer, T, U)> {
    Box::new(exhaustive_triples_custom_output(
        exhaustive_integers(),
        exhaustive_signeds::<T>(),
        exhaustive_positive_primitive_ints::<U>(),
        BitDistributorOutputType::normal(1),
        BitDistributorOutputType::tiny(),
        BitDistributorOutputType::tiny(),
    ))
}

// -- (Integer, PrimitiveSigned, RoundingMode) --

pub fn exhaustive_integer_signed_rounding_mode_triple_gen_var_1<T: PrimitiveSigned>()
-> It<(Integer, T, RoundingMode)>
where
    Integer: Shr<T, Output = Integer>,
{
    Box::new(
        lex_pairs(
            exhaustive_pairs_big_small(exhaustive_integers(), exhaustive_signeds::<T>()),
            exhaustive_rounding_modes(),
        )
        .map(|((n, i), rm)| {
            (
                if i < T::ZERO && rm == Exact {
                    n >> i
                } else {
                    n
                },
                i,
                rm,
            )
        }),
    )
}

pub fn exhaustive_integer_signed_rounding_mode_triple_gen_var_2<T: PrimitiveSigned>()
-> It<(Integer, T, RoundingMode)>
where
    Integer: Shl<T, Output = Integer>,
{
    Box::new(
        lex_pairs(
            exhaustive_pairs_big_small(exhaustive_integers(), exhaustive_signeds::<T>()),
            exhaustive_rounding_modes(),
        )
        .map(|((n, i), rm)| {
            (
                if i > T::ZERO && rm == Exact {
                    n << i
                } else {
                    n
                },
                i,
                rm,
            )
        }),
    )
}

// -- (Integer, PrimitiveUnsigned) --

pub fn exhaustive_integer_unsigned_pair_gen<T: PrimitiveUnsigned>() -> It<(Integer, T)> {
    Box::new(exhaustive_pairs(
        exhaustive_integers(),
        exhaustive_unsigneds(),
    ))
}

pub fn exhaustive_integer_unsigned_pair_gen_var_1<T: PrimitiveUnsigned>() -> It<(Integer, T)> {
    Box::new(lex_pairs(
        exhaustive_integers(),
        primitive_int_increasing_inclusive_range(T::TWO, T::from(36u8)),
    ))
}

pub fn exhaustive_integer_unsigned_pair_gen_var_2<T: PrimitiveUnsigned>() -> It<(Integer, T)> {
    Box::new(exhaustive_pairs_big_tiny(
        exhaustive_integers(),
        exhaustive_unsigneds(),
    ))
}

pub fn exhaustive_integer_unsigned_pair_gen_var_3<T: PrimitiveUnsigned>() -> It<(Integer, T)> {
    Box::new(
        exhaustive_pairs_big_tiny(
            exhaustive_natural_integers(),
            exhaustive_positive_primitive_ints(),
        )
        .interleave(exhaustive_pairs_big_tiny(
            exhaustive_negative_integers(),
            exhaustive_unsigneds::<T>()
                .filter_map(|i| i.arithmetic_checked_shl(1).map(|j| j | T::ONE)),
        )),
    )
}

struct IntegerDivisibleByP2PairsGenerator;

impl ExhaustiveDependentPairsYsGenerator<u64, Integer, It<Integer>>
    for IntegerDivisibleByP2PairsGenerator
{
    #[inline]
    fn get_ys(&self, pow: &u64) -> It<Integer> {
        let pow = *pow;
        if pow == 0 {
            Box::new(exhaustive_integers())
        } else {
            Box::new(exhaustive_integers().map(move |k| k << pow))
        }
    }
}

pub fn exhaustive_integer_unsigned_pair_gen_var_4<T: PrimitiveUnsigned>() -> It<(Integer, T)> {
    permute_2_1(Box::new(
        exhaustive_dependent_pairs(
            ruler_sequence(),
            exhaustive_unsigneds(),
            IntegerDivisibleByP2PairsGenerator,
        )
        .map(|(x, y)| (T::exact_from(x), y)),
    ))
}

pub fn exhaustive_integer_unsigned_pair_gen_var_5<T: PrimitiveUnsigned>() -> It<(Integer, T)> {
    Box::new(
        exhaustive_pairs_big_tiny(exhaustive_integers(), exhaustive_unsigneds::<T>())
            .filter(|(x, y)| !x.divisible_by_power_of_2(y.exact_into())),
    )
}

pub fn exhaustive_integer_unsigned_pair_gen_var_6<T: PrimitiveUnsigned>() -> It<(Integer, T)> {
    Box::new(exhaustive_pairs_big_tiny(
        exhaustive_integers(),
        exhaustive_positive_primitive_ints(),
    ))
}

// -- (Integer, PrimitiveUnsigned, bool) --

pub fn exhaustive_integer_unsigned_bool_triple_gen_var_1<T: PrimitiveUnsigned>()
-> It<(Integer, T, bool)> {
    Box::new(exhaustive_triples_custom_output(
        exhaustive_integers(),
        exhaustive_unsigneds(),
        exhaustive_bools(),
        BitDistributorOutputType::normal(1),
        BitDistributorOutputType::tiny(),
        BitDistributorOutputType::normal(1),
    ))
}

// -- (Integer, PrimitiveUnsigned, Natural) --

pub fn exhaustive_integer_unsigned_natural_triple_gen<T: PrimitiveUnsigned>()
-> It<(Integer, T, Natural)> {
    Box::new(exhaustive_triples(
        exhaustive_integers(),
        exhaustive_unsigneds(),
        exhaustive_naturals(),
    ))
}

// -- (Integer, PrimitiveUnsigned, PrimitiveUnsigned) --

type T1<T> = It<(Integer, T, T)>;
pub fn exhaustive_integer_unsigned_unsigned_triple_gen<T: PrimitiveUnsigned>() -> T1<T> {
    Box::new(exhaustive_triples_xyy(
        exhaustive_integers(),
        exhaustive_unsigneds::<T>(),
    ))
}

pub fn exhaustive_integer_unsigned_unsigned_triple_gen_var_1<
    T: PrimitiveUnsigned,
    U: PrimitiveUnsigned,
>() -> It<(Integer, T, U)> {
    permute_1_3_2(reshape_2_1_to_3(Box::new(lex_pairs(
        exhaustive_pairs_big_tiny(exhaustive_integers(), exhaustive_unsigneds()),
        primitive_int_increasing_inclusive_range(T::TWO, T::from(36u8)),
    ))))
}

pub fn exhaustive_integer_unsigned_unsigned_triple_gen_var_2<T: PrimitiveUnsigned>()
-> It<(Integer, T, T)> {
    Box::new(
        exhaustive_triples_xyy_custom_output(
            exhaustive_integers(),
            exhaustive_unsigneds::<T>(),
            BitDistributorOutputType::normal(1),
            BitDistributorOutputType::tiny(),
            BitDistributorOutputType::tiny(),
        )
        .filter_map(|(x, y, z)| y.checked_add(z).map(|new_z| (x, y, new_z))),
    )
}

pub fn exhaustive_integer_unsigned_unsigned_triple_gen_var_3<T: PrimitiveUnsigned>()
-> It<(Integer, T, T)> {
    Box::new(exhaustive_triples_xyy_custom_output(
        exhaustive_integers(),
        exhaustive_unsigneds::<T>(),
        BitDistributorOutputType::normal(1),
        BitDistributorOutputType::tiny(),
        BitDistributorOutputType::tiny(),
    ))
}

// -- (Integer, PrimitiveUnsigned, PrimitiveUnsigned, Natural) --

pub fn exhaustive_integer_unsigned_unsigned_natural_quadruple_gen_var_1<T: PrimitiveUnsigned>()
-> It<(Integer, T, T, Natural)> {
    Box::new(
        exhaustive_quadruples_xyyz(
            exhaustive_integers(),
            exhaustive_unsigneds::<T>(),
            exhaustive_naturals(),
        )
        .filter(|(_, y, z, _)| y < z),
    )
}

// -- (Integer, PrimitiveUnsigned, RoundingMode) --

pub fn exhaustive_integer_unsigned_rounding_mode_triple_gen_var_1()
-> It<(Integer, u64, RoundingMode)> {
    Box::new(
        exhaustive_triples_custom_output(
            exhaustive_integers(),
            exhaustive_unsigneds::<u64>(),
            exhaustive_rounding_modes(),
            BitDistributorOutputType::normal(1),
            BitDistributorOutputType::tiny(),
            BitDistributorOutputType::tiny(),
        )
        .map(|(n, u, rm)| {
            if rm == Exact {
                (n << u, u, rm)
            } else {
                (n, u, rm)
            }
        }),
    )
}

pub fn exhaustive_integer_unsigned_rounding_mode_triple_gen_var_2<T: PrimitiveUnsigned>()
-> It<(Integer, T, RoundingMode)>
where
    Integer: Shl<T, Output = Integer>,
{
    Box::new(
        lex_pairs(
            exhaustive_pairs_big_small(exhaustive_integers(), exhaustive_unsigneds::<T>()),
            exhaustive_rounding_modes(),
        )
        .map(|((n, u), rm)| (if rm == Exact { n << u } else { n }, u, rm)),
    )
}

// vars 3 and 4 are in malachite-float.

pub fn exhaustive_integer_unsigned_rounding_mode_triple_gen_var_5<T: PrimitiveUnsigned>()
-> It<(Integer, T, RoundingMode)> {
    Box::new(exhaustive_triples_custom_output(
        exhaustive_integers(),
        exhaustive_unsigneds::<T>(),
        exhaustive_rounding_modes(),
        BitDistributorOutputType::normal(1),
        BitDistributorOutputType::tiny(),
        BitDistributorOutputType::tiny(),
    ))
}

// -- (Integer, u64, RoundingMode, Ordering) --

pub fn exhaustive_integer_unsigned_rounding_mode_ordering_quadruple_gen_var_1()
-> It<(Integer, u64, RoundingMode, Ordering)> {
    Box::new(
        lex_pairs(
            exhaustive_integer_unsigned_rounding_mode_triple_gen_var_2::<u64>(),
            exhaustive_orderings(),
        )
        .filter(|((_, _, rm), o)| *o == Equal || *rm != Exact)
        .map(|((n, bits, rm), o)| (n, bits, rm, o)),
    )
}

// -- (Integer, RoundingMode) --

pub fn exhaustive_integer_rounding_mode_pair_gen() -> It<(Integer, RoundingMode)> {
    Box::new(lex_pairs(
        exhaustive_integers(),
        exhaustive_rounding_modes(),
    ))
}

pub fn exhaustive_integer_rounding_mode_pair_gen_var_1<
    T: for<'a> ConvertibleFrom<&'a Integer> + PrimitiveFloat,
>() -> It<(Integer, RoundingMode)> {
    Box::new(
        lex_pairs(exhaustive_integers(), exhaustive_rounding_modes())
            .filter(|&(ref n, rm)| rm != Exact || T::convertible_from(n)),
    )
}

pub fn exhaustive_integer_rounding_mode_pair_gen_var_2() -> It<(Integer, RoundingMode)> {
    Box::new(lex_pairs(
        exhaustive_nonzero_integers(),
        exhaustive_rounding_modes(),
    ))
}

// -- (Integer, String) --

// All `(Integer, String)` where the `String` is a valid single-conversion `%Z` printf format
// string. The format strings are assembled from their parts (see `gmp_format_string_from_parts`),
// so every output is valid by construction; the field width and precision are capped so the strings
// and their outputs stay small.
pub fn exhaustive_integer_string_pair_gen_var_1() -> It<(Integer, String)> {
    Box::new(exhaustive_pairs(
        exhaustive_integers(),
        exhaustive_triples(
            primitive_int_increasing_inclusive_range(0, GMP_FORMAT_COMBO_COUNT - 1),
            exhaustive_options(primitive_int_increasing_inclusive_range(0u64, 30)),
            exhaustive_options(primitive_int_increasing_inclusive_range(0u64, 20)),
        )
        .map(|(combo, width, prec)| gmp_format_string_from_parts(combo, width, prec)),
    ))
}

// -- (Integer, ToSciOptions) --

pub fn exhaustive_integer_to_sci_options_pair_gen() -> It<(Integer, ToSciOptions)> {
    Box::new(exhaustive_pairs(
        exhaustive_integers(),
        exhaustive_to_sci_options(),
    ))
}

pub fn exhaustive_integer_to_sci_options_pair_gen_var_1() -> It<(Integer, ToSciOptions)> {
    Box::new(
        exhaustive_pairs(exhaustive_integers(), exhaustive_to_sci_options())
            .filter(|(x, options)| x.fmt_sci_valid(*options)),
    )
}

// -- (Integer, Vec<bool>) --

struct IntegerBoolVecPairGenerator1;

impl
    ExhaustiveDependentPairsYsGenerator<
        Integer,
        Vec<bool>,
        LexFixedLengthVecsFromSingle<ExhaustiveBools>,
    > for IntegerBoolVecPairGenerator1
{
    #[inline]
    fn get_ys(&self, x: &Integer) -> LexFixedLengthVecsFromSingle<ExhaustiveBools> {
        lex_vecs_fixed_length_from_single(
            u64::exact_from(x.to_twos_complement_limbs_asc().len()),
            exhaustive_bools(),
        )
    }
}

pub fn exhaustive_integer_bool_vec_pair_gen_var_1() -> It<(Integer, Vec<bool>)> {
    Box::new(exhaustive_dependent_pairs(
        bit_distributor_sequence(
            BitDistributorOutputType::normal(1),
            BitDistributorOutputType::normal(1),
        ),
        exhaustive_integers(),
        IntegerBoolVecPairGenerator1,
    ))
}

struct IntegerBoolVecPairGenerator2;

impl
    ExhaustiveDependentPairsYsGenerator<
        Integer,
        Vec<bool>,
        LexFixedLengthVecsFromSingle<ExhaustiveBools>,
    > for IntegerBoolVecPairGenerator2
{
    #[inline]
    fn get_ys(&self, x: &Integer) -> LexFixedLengthVecsFromSingle<ExhaustiveBools> {
        lex_vecs_fixed_length_from_single(
            u64::exact_from(x.to_bits_asc().len()),
            exhaustive_bools(),
        )
    }
}

pub fn exhaustive_integer_bool_vec_pair_gen_var_2() -> It<(Integer, Vec<bool>)> {
    Box::new(exhaustive_dependent_pairs(
        bit_distributor_sequence(
            BitDistributorOutputType::normal(1),
            BitDistributorOutputType::normal(1),
        ),
        exhaustive_integers(),
        IntegerBoolVecPairGenerator2,
    ))
}

// -- Mag --

pub fn exhaustive_mag_gen() -> It<Mag> {
    Box::new(exhaustive_mags())
}

// Zero or at least 1.
pub fn exhaustive_mag_gen_var_1() -> It<Mag> {
    Box::new(exhaustive_mags().filter(|x| x.is_zero() || x.mantissa_and_exponent().1 > 0))
}

// -- (Mag, Mag) --

pub fn exhaustive_mag_pair_gen() -> It<(Mag, Mag)> {
    Box::new(exhaustive_pairs_from_single(exhaustive_mags()))
}

// -- (Mag, Mag, Mag) --

pub fn exhaustive_mag_triple_gen() -> It<(Mag, Mag, Mag)> {
    Box::new(exhaustive_triples_from_single(exhaustive_mags()))
}

// -- (Mag, PrimitiveUnsigned) --

pub fn exhaustive_mag_unsigned_pair_gen() -> It<(Mag, u64)> {
    Box::new(exhaustive_pairs(exhaustive_mags(), exhaustive_unsigneds()))
}

// The unsigned is positive.
pub fn exhaustive_mag_unsigned_pair_gen_var_1() -> It<(Mag, u64)> {
    Box::new(exhaustive_pairs(
        exhaustive_mags(),
        exhaustive_positive_primitive_ints(),
    ))
}

// -- Natural --

pub fn exhaustive_natural_gen() -> It<Natural> {
    Box::new(exhaustive_naturals())
}

pub fn exhaustive_natural_gen_var_1() -> It<Natural> {
    Box::new(exhaustive_natural_range_to_infinity(Natural::TWO))
}

pub fn exhaustive_natural_gen_var_2() -> It<Natural> {
    Box::new(exhaustive_positive_naturals())
}

struct ExhaustivePositiveFloatNaturals<T: PrimitiveFloat> {
    phantom: PhantomData<*const T>,
    done: bool,
    exponent: i64,
    limit: u64,
    mantissa: u64,
    max_finite: Natural,
}

impl<T: PrimitiveFloat> Iterator for ExhaustivePositiveFloatNaturals<T>
where
    Natural: TryFrom<T>,
{
    type Item = Natural;

    fn next(&mut self) -> Option<Natural> {
        if self.done {
            None
        } else {
            let n: Natural = ExactFrom::exact_from(self.mantissa);
            let n = n << self.exponent;
            if n == self.max_finite {
                self.done = true;
            } else {
                self.mantissa += 1;
                if self.mantissa == self.limit {
                    self.mantissa >>= 1;
                    self.exponent += 1;
                    self.limit = u64::power_of_2(T::MANTISSA_WIDTH + 1);
                }
            }
            Some(n)
        }
    }
}

fn exhaustive_positive_float_naturals<T: PrimitiveFloat>(
    start_exponent: i64,
) -> ExhaustivePositiveFloatNaturals<T>
where
    Natural: TryFrom<T, Error = UnsignedFromFloatError>,
{
    ExhaustivePositiveFloatNaturals {
        phantom: PhantomData,
        done: false,
        exponent: start_exponent,
        limit: u64::power_of_2(T::MANTISSA_WIDTH + 1),
        mantissa: if start_exponent == 0 {
            1
        } else {
            u64::power_of_2(T::MANTISSA_WIDTH)
        },
        max_finite: Natural::exact_from(T::MAX_FINITE),
    }
}

pub fn exhaustive_natural_gen_var_3<T: PrimitiveFloat>() -> It<Natural>
where
    Natural: TryFrom<T, Error = UnsignedFromFloatError>,
{
    Box::new(once(Natural::ZERO).chain(exhaustive_positive_float_naturals::<T>(0)))
}

pub fn exhaustive_natural_gen_var_4<T: for<'a> ConvertibleFrom<&'a Natural> + PrimitiveFloat>()
-> It<Natural> {
    Box::new(
        exhaustive_natural_range_to_infinity(
            Natural::power_of_2(T::MANTISSA_WIDTH + 1) | Natural::ONE,
        )
        .filter(|n| !T::convertible_from(n)),
    )
}

pub fn exhaustive_natural_gen_var_5<T: PrimitiveFloat>() -> It<Natural>
where
    Natural: TryFrom<T, Error = UnsignedFromFloatError>,
{
    Box::new(
        iter_windows(2, exhaustive_positive_float_naturals::<T>(1)).filter_map(|xs| {
            let mut xs = xs.into_iter();
            let a = xs.next().unwrap();
            let diff = xs.next().unwrap() - &a;
            if diff.even() {
                // This happens almost always
                Some(a + (diff >> 1u32))
            } else {
                None
            }
        }),
    )
}

pub fn exhaustive_natural_gen_var_6<T: PrimitiveUnsigned>() -> It<Natural>
where
    Natural: From<T>,
{
    Box::new(exhaustive_unsigneds::<T>().map(Natural::from))
}

pub fn exhaustive_natural_gen_var_7<T: PrimitiveSigned>() -> It<Natural>
where
    Natural: ExactFrom<T>,
{
    Box::new(exhaustive_natural_signeds::<T>().map(Natural::exact_from))
}

pub fn exhaustive_natural_gen_var_8() -> It<Natural> {
    Box::new(exhaustive_naturals().map(|n| (n << 1u32) | Natural::ONE))
}

pub fn exhaustive_natural_gen_var_10() -> It<Natural> {
    Box::new(exhaustive_naturals().map(|n| (n << 1u32) + Natural::power_of_2(128) + Natural::ONE))
}

pub fn exhaustive_natural_gen_var_11() -> It<Natural> {
    Box::new(exhaustive_natural_gen_var_10().filter(Natural::is_probable_prime))
}

pub fn exhaustive_natural_gen_var_9() -> It<Natural> {
    Box::new(exhaustive_naturals().filter(Natural::is_probable_prime))
}

// -- (Natural, bool) --

pub fn exhaustive_natural_bool_pair_gen() -> It<(Natural, bool)> {
    Box::new(lex_pairs(exhaustive_naturals(), exhaustive_bools()))
}

// -- (Natural, Integer, Natural) --

pub fn exhaustive_natural_integer_natural_triple_gen() -> It<(Natural, Integer, Natural)> {
    Box::new(exhaustive_triples_xyx(
        exhaustive_naturals(),
        exhaustive_integers(),
    ))
}

// -- (Natural, Natural) --

pub fn exhaustive_natural_pair_gen() -> It<(Natural, Natural)> {
    Box::new(exhaustive_pairs_from_single(exhaustive_naturals()))
}

pub fn exhaustive_natural_pair_gen_var_1() -> It<(Natural, Natural)> {
    Box::new(exhaustive_pairs(
        exhaustive_natural_range_to_infinity(Natural::power_of_2(Limb::WIDTH)),
        exhaustive_natural_range_to_infinity(Natural::TWO),
    ))
}

pub fn exhaustive_natural_pair_gen_var_2() -> It<(Natural, Natural)> {
    Box::new(exhaustive_pairs(
        exhaustive_naturals(),
        exhaustive_natural_range_to_infinity(Natural::TWO),
    ))
}

pub fn exhaustive_natural_pair_gen_var_3() -> It<(Natural, Natural)> {
    Box::new(exhaustive_pairs(
        exhaustive_positive_naturals(),
        exhaustive_natural_range_to_infinity(Natural::TWO),
    ))
}

pub fn exhaustive_natural_pair_gen_var_4() -> It<(Natural, Natural)> {
    Box::new(
        exhaustive_triples_from_single(exhaustive_naturals())
            .map(|(x, y, z)| (x * &y, y * z))
            .unique(),
    )
}

pub fn exhaustive_natural_pair_gen_var_5() -> It<(Natural, Natural)> {
    Box::new(exhaustive_pairs(
        exhaustive_naturals(),
        exhaustive_positive_naturals(),
    ))
}

pub fn exhaustive_natural_pair_gen_var_6() -> It<(Natural, Natural)> {
    Box::new(
        exhaustive_pairs(exhaustive_naturals(), exhaustive_positive_naturals())
            .map(|(x, y)| (x * &y, y)),
    )
}

pub fn exhaustive_natural_pair_gen_var_7() -> It<(Natural, Natural)> {
    Box::new(
        exhaustive_pairs(exhaustive_naturals(), exhaustive_positive_naturals())
            .filter(|(x, y)| !x.divisible_by(y)),
    )
}

pub fn exhaustive_natural_pair_gen_var_8() -> It<(Natural, Natural)> {
    Box::new(exhaustive_ordered_unique_pairs(exhaustive_naturals()))
}

pub fn exhaustive_natural_pair_gen_var_9() -> It<(Natural, Natural)> {
    Box::new(exhaustive_pairs_from_single(exhaustive_positive_naturals()))
}

pub fn exhaustive_natural_pair_gen_var_10() -> It<(Natural, Natural)> {
    // TODO
    Box::new(exhaustive_pairs_from_single(exhaustive_naturals()).filter(|(x, y)| x >= y))
}

pub fn exhaustive_natural_pair_gen_var_11() -> It<(Natural, Natural)> {
    Box::new(exhaustive_ordered_unique_pairs(
        exhaustive_positive_naturals(),
    ))
}

pub fn exhaustive_natural_pair_gen_var_12() -> It<(Natural, Natural)> {
    Box::new(
        exhaustive_pairs_from_single(exhaustive_naturals())
            .map(|(a, n)| (a, (n << 1u32) | Natural::ONE)),
    )
}

pub fn exhaustive_natural_pair_gen_var_13() -> It<(Natural, Natural)> {
    Box::new(
        exhaustive_pairs_from_single(exhaustive_naturals().map(|n| (n << 1u32) | Natural::ONE))
            .filter(|(x, y)| x.coprime_with(y)),
    )
}

pub fn exhaustive_natural_pair_gen_var_14() -> It<(Natural, Natural)> {
    Box::new(exhaustive_pairs_from_single(exhaustive_naturals()).filter(|(x, y)| x.coprime_with(y)))
}

pub fn exhaustive_natural_pair_gen_var_15() -> It<(Natural, Natural)> {
    Box::new(exhaustive_pairs_big_tiny(
        exhaustive_naturals(),
        exhaustive_unsigneds::<Limb>().map(Natural::from),
    ))
}

pub fn exhaustive_natural_pair_gen_var_16() -> It<(Natural, Natural)> {
    Box::new(exhaustive_pairs(
        exhaustive_naturals(),
        exhaustive_naturals().skip(2),
    ))
}

// -- (Natural, Natural, bool) --

pub fn exhaustive_natural_natural_bool_triple_gen_var_1() -> It<(Natural, Natural, bool)> {
    reshape_2_1_to_3(Box::new(lex_pairs(
        exhaustive_pairs(exhaustive_naturals(), exhaustive_positive_naturals()),
        exhaustive_bools(),
    )))
}

// -- (Natural, Natural, Natural) --

pub fn exhaustive_natural_triple_gen() -> It<(Natural, Natural, Natural)> {
    Box::new(exhaustive_triples_from_single(exhaustive_naturals()))
}

pub fn exhaustive_natural_quadruple_gen() -> It<(Natural, Natural, Natural, Natural)> {
    Box::new(exhaustive_quadruples_from_single(exhaustive_naturals()))
}

pub fn exhaustive_natural_triple_gen_var_1() -> It<(Natural, Natural, Natural)> {
    Box::new(
        exhaustive_triples_from_single(exhaustive_naturals())
            .map(|(x, y, m)| ((&y).add_mul(&x, &m), y, m)),
    )
}

pub fn exhaustive_natural_triple_gen_var_2() -> It<(Natural, Natural, Natural)> {
    Box::new(
        exhaustive_triples_from_single(exhaustive_naturals()).filter(|(x, y, m)| !x.eq_mod(y, m)),
    )
}

pub fn exhaustive_natural_triple_gen_var_3() -> It<(Natural, Natural, Natural)> {
    Box::new(
        exhaustive_triples_from_single(exhaustive_naturals()).map(|(x, y, z)| {
            let z = max(&x, &y) + z + Natural::ONE;
            (x, y, z)
        }),
    )
}

pub fn exhaustive_natural_triple_gen_var_12() -> It<(Natural, Natural, Natural)> {
    Box::new(exhaustive_natural_triple_gen_var_3().filter_map(natural_discrete_log_triple))
}

pub fn exhaustive_natural_triple_gen_var_10() -> It<(Natural, Natural, Natural)> {
    Box::new(exhaustive_triples_from_single(exhaustive_naturals()).map(
        |(a, e, l): (Natural, Natural, Natural)| {
            let r2 = &a + e;
            (a, r2, l)
        },
    ))
}

pub fn exhaustive_natural_triple_gen_var_4() -> It<(Natural, Natural, Natural)> {
    Box::new(exhaustive_triples_xxy(
        exhaustive_naturals(),
        exhaustive_positive_naturals(),
    ))
}

pub fn exhaustive_natural_triple_gen_var_5() -> It<(Natural, Natural, Natural)> {
    Box::new(
        exhaustive_triples_from_single(exhaustive_naturals()).map(|(x, y, mut z)| {
            z += &x;
            z += Natural::ONE;
            (x, y, z)
        }),
    )
}

pub fn exhaustive_natural_triple_gen_var_6() -> It<(Natural, Natural, Natural)> {
    Box::new(exhaustive_triples_from_single(
        exhaustive_positive_naturals(),
    ))
}

pub fn exhaustive_natural_triple_gen_var_7() -> It<(Natural, Natural, Natural)> {
    Box::new(
        exhaustive_triples_from_single(exhaustive_naturals())
            .map(|(x, y, z)| (x.add_mul(&y, &z), y, z)),
    )
}

pub fn exhaustive_natural_triple_gen_var_8() -> It<(Natural, Natural, Natural)> {
    Box::new(
        exhaustive_triples_from_single(exhaustive_naturals())
            .map(|(a, b, n)| (a, b, (n << 1u32) | Natural::ONE)),
    )
}

pub fn exhaustive_natural_triple_gen_var_9() -> It<(Natural, Natural, Natural)> {
    Box::new(
        exhaustive_triples_from_single(exhaustive_naturals())
            .map(|(a, m, n)| (a, (m << 1u32) | Natural::ONE, (n << 1u32) | Natural::ONE)),
    )
}

pub fn exhaustive_natural_triple_gen_var_11() -> It<(Natural, Natural, Natural)> {
    Box::new(exhaustive_naturals().flat_map(|n| {
        let lo = (&n).floor_root(3) + Natural::ONE;
        let hi = (&n).floor_sqrt();
        let mut triples = Vec::new();
        let mut s = lo;
        while s <= hi {
            let mut r = Natural::ONE;
            while r < s {
                if (&r).coprime_with(&s) {
                    triples.push((n.clone(), r.clone(), s.clone()));
                }
                r += Natural::ONE;
            }
            s += Natural::ONE;
        }
        triples
    }))
}

// -- (Natural, Natural, Natural, Natural) --

pub fn exhaustive_natural_quadruple_gen_var_1() -> It<(Natural, Natural, Natural, Natural)> {
    Box::new(
        exhaustive_quadruples_from_single(exhaustive_naturals()).map(|(x, y, z, w)| {
            let w = max!(&x, &y, &z) + w + Natural::ONE;
            (x, y, z, w)
        }),
    )
}

pub fn exhaustive_natural_natural_natural_unsigned_natural_quintuple_gen_var_1()
-> It<(Natural, Natural, Natural, u64, Natural)> {
    Box::new(
        exhaustive_pairs_big_tiny(
            exhaustive_natural_quadruple_gen_var_1(),
            exhaustive_unsigneds::<u64>(),
        )
        .map(|((x, y, z, m), bits)| (x, y, z, bits, m)),
    )
}

pub fn exhaustive_natural_quadruple_gen_var_2() -> It<(Natural, Natural, Natural, Natural)> {
    Box::new(
        exhaustive_quadruples_from_single(exhaustive_naturals()).map(|(x, y, z, mut w)| {
            w += max!(&x, &y);
            w += Natural::ONE;
            (x, y, z, w)
        }),
    )
}

pub fn exhaustive_natural_quadruple_gen_var_3() -> It<(Natural, Natural, Natural, Natural)> {
    Box::new(
        exhaustive_quadruples_from_single(exhaustive_naturals()).map(|(x, y, z, mut w)| {
            w += &x;
            w += Natural::ONE;
            (x, y, z, w)
        }),
    )
}

pub fn exhaustive_natural_quadruple_gen_var_4() -> It<(Natural, Natural, Natural, Natural)> {
    Box::new(
        exhaustive_natural_quadruple_gen()
            .filter(|(x, y, z, w)| Natural::cmp_products(x, y, z, w) != Less),
    )
}

pub fn exhaustive_natural_quadruple_gen_var_5() -> It<(Natural, Natural, Natural, Natural)> {
    Box::new(
        exhaustive_quadruples_from_single(exhaustive_naturals()).map(|(a, e1, b, e2)| {
            let m1 = &a + e1 + Natural::ONE;
            let m2 = &b + e2 + Natural::ONE;
            (a, m1, b, m2)
        }),
    )
}

// -- (Natural, Natural, Natural, PrimitiveUnsigned) --

pub fn exhaustive_natural_natural_natural_unsigned_quadruple_gen_var_1<T: PrimitiveUnsigned>()
-> It<(Natural, Natural, Natural, T)> {
    Box::new(exhaustive_quadruples_xxxy_custom_output(
        exhaustive_naturals(),
        exhaustive_unsigneds::<T>(),
        BitDistributorOutputType::normal(1),
        BitDistributorOutputType::normal(1),
        BitDistributorOutputType::normal(1),
        BitDistributorOutputType::tiny(),
    ))
}

pub fn exhaustive_natural_natural_natural_unsigned_quadruple_gen_var_2()
-> It<(Natural, Natural, Natural, u64)> {
    Box::new(
        exhaustive_quadruples_xxxy(exhaustive_naturals(), exhaustive_unsigneds::<u64>()).map(
            |(x, y, z, mut m)| {
                m += max!(
                    x.significant_bits(),
                    y.significant_bits(),
                    z.significant_bits()
                );
                (x, y, z, m)
            },
        ),
    )
}

pub fn exhaustive_natural_natural_natural_unsigned_unsigned_quintuple_gen_var_1()
-> It<(Natural, Natural, Natural, u64, u64)> {
    Box::new(
        exhaustive_pairs_big_tiny(
            exhaustive_natural_natural_natural_unsigned_quadruple_gen_var_2(),
            exhaustive_unsigneds::<u64>(),
        )
        .map(|((x, y, z, pow), bits)| (x, y, z, bits, pow)),
    )
}

pub fn exhaustive_natural_natural_natural_unsigned_quadruple_gen_var_3()
-> It<(Natural, Natural, Natural, u64)> {
    Box::new(
        exhaustive_quadruples_xxxy(exhaustive_naturals(), exhaustive_unsigneds::<u64>()).map(
            |(x, y, z, mut m)| {
                m += max(x.significant_bits(), y.significant_bits());
                (x, y, z, m)
            },
        ),
    )
}

pub fn exhaustive_natural_natural_natural_unsigned_quadruple_gen_var_4()
-> It<(Natural, Natural, Natural, u64)> {
    Box::new(
        exhaustive_quadruples_xxxy(exhaustive_naturals(), exhaustive_unsigneds::<u64>()).map(
            |(x, y, z, mut m)| {
                m += x.significant_bits();
                (x, y, z, m)
            },
        ),
    )
}

// -- (Natural, Natural, PrimitiveFloat) --

pub fn exhaustive_natural_natural_primitive_float_triple_gen<T: PrimitiveFloat>()
-> It<(Natural, Natural, T)> {
    Box::new(exhaustive_triples_xxy(
        exhaustive_naturals(),
        exhaustive_primitive_floats(),
    ))
}

// -- (Natural, Natural, PrimitiveSigned) --

pub fn exhaustive_natural_natural_signed_triple_gen<T: PrimitiveSigned>()
-> It<(Natural, Natural, T)> {
    Box::new(exhaustive_triples_xxy(
        exhaustive_naturals(),
        exhaustive_signeds::<T>(),
    ))
}

pub fn exhaustive_natural_natural_signed_triple_gen_var_1<T: PrimitiveSigned>()
-> It<(Natural, Natural, T)> {
    reshape_2_1_to_3(Box::new(exhaustive_pairs_big_small(
        exhaustive_ordered_unique_pairs(exhaustive_naturals()),
        exhaustive_signeds(),
    )))
}

// -- (Natural, Natural, PrimitiveUnsigned) --

pub fn exhaustive_natural_natural_unsigned_triple_gen<T: PrimitiveUnsigned>()
-> It<(Natural, Natural, T)> {
    Box::new(exhaustive_triples_xxy(
        exhaustive_naturals(),
        exhaustive_unsigneds::<T>(),
    ))
}

pub fn exhaustive_natural_natural_unsigned_triple_gen_var_1<T: PrimitiveUnsigned>()
-> It<(Natural, Natural, T)> {
    Box::new(exhaustive_triples_xxy_custom_output(
        exhaustive_naturals(),
        exhaustive_unsigneds::<T>(),
        BitDistributorOutputType::normal(1),
        BitDistributorOutputType::normal(1),
        BitDistributorOutputType::tiny(),
    ))
}

pub fn exhaustive_natural_natural_unsigned_triple_gen_var_2<T: PrimitiveUnsigned>()
-> It<(Natural, Natural, T)>
where
    Natural: Shl<T, Output = Natural>,
{
    Box::new(
        exhaustive_triples_xxy_custom_output(
            exhaustive_naturals(),
            exhaustive_unsigneds::<T>(),
            BitDistributorOutputType::normal(1),
            BitDistributorOutputType::normal(1),
            BitDistributorOutputType::tiny(),
        )
        .map(|(x, y, pow)| ((x << pow) + &y, y, pow)),
    )
}

pub fn exhaustive_natural_natural_unsigned_triple_gen_var_3<T: PrimitiveUnsigned>()
-> It<(Natural, Natural, T)> {
    Box::new(
        exhaustive_triples_xxy_custom_output(
            exhaustive_naturals(),
            exhaustive_unsigneds::<T>(),
            BitDistributorOutputType::normal(1),
            BitDistributorOutputType::normal(1),
            BitDistributorOutputType::tiny(),
        )
        .filter(|&(ref x, ref y, pow)| !x.eq_mod_power_of_2(y, pow.exact_into())),
    )
}

pub fn exhaustive_natural_natural_unsigned_triple_gen_var_4() -> It<(Natural, Natural, u64)> {
    Box::new(
        exhaustive_triples_xxy(exhaustive_naturals(), exhaustive_unsigneds::<u64>()).map(
            |(x, y, mut m)| {
                m += max(x.significant_bits(), y.significant_bits());
                (x, y, m)
            },
        ),
    )
}

pub fn exhaustive_natural_natural_unsigned_triple_gen_var_5() -> It<(Natural, Natural, u64)> {
    Box::new(
        exhaustive_triples_xxy(exhaustive_naturals(), exhaustive_unsigneds::<u64>()).map(
            |(x, y, mut m)| {
                m += x.significant_bits();
                (x, y, m)
            },
        ),
    )
}

pub fn exhaustive_natural_natural_unsigned_triple_gen_var_6<T: PrimitiveUnsigned>()
-> It<(Natural, Natural, T)> {
    reshape_2_1_to_3(Box::new(exhaustive_pairs_big_small(
        exhaustive_ordered_unique_pairs(exhaustive_naturals()),
        exhaustive_unsigneds(),
    )))
}

// -- (Natural, Natural, RoundingMode) --

pub fn exhaustive_natural_natural_rounding_mode_triple_gen_var_1()
-> It<(Natural, Natural, RoundingMode)> {
    Box::new(
        exhaustive_triples(
            exhaustive_naturals(),
            exhaustive_positive_naturals(),
            exhaustive_rounding_modes(),
        )
        .map(|(x, y, rm)| {
            if rm == Exact {
                (x * &y, y, rm)
            } else {
                (x, y, rm)
            }
        }),
    )
}

pub(crate) fn round_to_multiple_natural_filter_map(
    x: Natural,
    y: Natural,
    rm: RoundingMode,
) -> Option<(Natural, Natural, RoundingMode)> {
    if x == y {
        Some((x, y, rm))
    } else if y == 0u32 {
        if rm == Down || rm == Floor || rm == Nearest {
            Some((x, y, rm))
        } else {
            None
        }
    } else if rm == Exact {
        Some((x * &y, y, rm))
    } else {
        Some((x, y, rm))
    }
}

pub fn exhaustive_natural_natural_rounding_mode_triple_gen_var_2()
-> It<(Natural, Natural, RoundingMode)> {
    Box::new(
        exhaustive_triples(
            exhaustive_naturals(),
            exhaustive_positive_naturals(),
            exhaustive_rounding_modes(),
        )
        .filter_map(|(x, y, rm)| round_to_multiple_natural_filter_map(x, y, rm)),
    )
}

pub fn exhaustive_natural_natural_rounding_mode_triple_gen_var_3()
-> It<(Natural, Natural, RoundingMode)> {
    Box::new(
        exhaustive_triples(
            exhaustive_naturals(),
            exhaustive_naturals(),
            exhaustive_rounding_modes(),
        )
        .filter(|(x, y, rm)| *rm != Exact || x.even() == y.even()),
    )
}

// -- (Natural, PrimitiveFloat) --

pub fn exhaustive_natural_primitive_float_pair_gen<T: PrimitiveFloat>() -> It<(Natural, T)> {
    Box::new(exhaustive_pairs(
        exhaustive_naturals(),
        exhaustive_primitive_floats(),
    ))
}

// -- (Natural, PrimitiveFloat, PrimitiveFloat) --

pub fn exhaustive_natural_primitive_float_primitive_float_triple_gen<T: PrimitiveFloat>()
-> It<(Natural, T, T)> {
    Box::new(exhaustive_triples_xyy(
        exhaustive_naturals(),
        exhaustive_primitive_floats(),
    ))
}

// -- (Natural, PrimitiveInt) --

pub fn exhaustive_natural_primitive_int_pair_gen_var_1<
    T: PrimitiveInt + SaturatingFrom<U>,
    U: PrimitiveInt,
>() -> It<(Natural, T)> {
    Box::new(exhaustive_pairs_big_tiny(
        exhaustive_naturals(),
        primitive_int_increasing_inclusive_range(T::TWO, T::saturating_from(U::MAX)),
    ))
}

pub fn exhaustive_natural_primitive_int_pair_gen_var_2<T: PrimitiveInt>() -> It<(Natural, T)> {
    Box::new(exhaustive_pairs_big_tiny(
        exhaustive_naturals(),
        primitive_int_increasing_inclusive_range(T::TWO, T::MAX),
    ))
}

pub fn exhaustive_natural_primitive_int_pair_gen_var_3<T: PrimitiveInt>() -> It<(Natural, T)> {
    Box::new(exhaustive_pairs_big_tiny(
        exhaustive_naturals(),
        exhaustive_positive_primitive_ints(),
    ))
}

pub fn exhaustive_natural_primitive_int_pair_gen_var_4<T: PrimitiveInt>() -> It<(Natural, T)> {
    Box::new(exhaustive_pairs_big_tiny(
        exhaustive_positive_naturals(),
        exhaustive_positive_primitive_ints(),
    ))
}

// -- (Natural, PrimitiveInt, PrimitiveUnsigned) --

pub fn exhaustive_natural_primitive_int_unsigned_triple_gen_var_3<
    T: PrimitiveInt,
    U: PrimitiveUnsigned,
>() -> It<(Natural, T, U)> {
    Box::new(exhaustive_triples_custom_output(
        exhaustive_naturals(),
        exhaustive_positive_primitive_ints(),
        exhaustive_unsigneds(),
        BitDistributorOutputType::normal(1),
        BitDistributorOutputType::tiny(),
        BitDistributorOutputType::tiny(),
    ))
}

// -- (Natural, PrimitiveSigned) --

pub fn exhaustive_natural_signed_pair_gen<T: PrimitiveSigned>() -> It<(Natural, T)> {
    Box::new(exhaustive_pairs(
        exhaustive_naturals(),
        exhaustive_signeds(),
    ))
}

pub fn exhaustive_natural_signed_pair_gen_var_1<T: PrimitiveSigned>() -> It<(Natural, T)> {
    Box::new(exhaustive_pairs(
        exhaustive_naturals(),
        exhaustive_natural_signeds(),
    ))
}

pub fn exhaustive_natural_signed_pair_gen_var_2<T: PrimitiveSigned>() -> It<(Natural, T)> {
    Box::new(exhaustive_pairs_big_tiny(
        exhaustive_naturals(),
        exhaustive_signeds(),
    ))
}

pub fn exhaustive_natural_signed_pair_gen_var_3<T: PrimitiveSigned>() -> It<(Natural, T)> {
    Box::new(exhaustive_pairs(
        exhaustive_positive_naturals(),
        exhaustive_signeds(),
    ))
}

struct NaturalBitsMultipleOfLimbBitsGenerator;

impl ExhaustiveDependentPairsYsGenerator<u64, Natural, It<Natural>>
    for NaturalBitsMultipleOfLimbBitsGenerator
{
    #[inline]
    fn get_ys(&self, pow: &u64) -> It<Natural> {
        let p = Natural::power_of_2(pow << Limb::LOG_WIDTH);
        Box::new(exhaustive_natural_range(&p >> 1u32, p))
    }
}

pub fn exhaustive_natural_signed_pair_gen_var_4<T: PrimitiveSigned>() -> It<(Natural, T)> {
    Box::new(exhaustive_pairs_big_tiny(
        exhaustive_dependent_pairs(
            ruler_sequence(),
            exhaustive_positive_primitive_ints(),
            NaturalBitsMultipleOfLimbBitsGenerator,
        )
        .map(|p| p.1),
        exhaustive_signeds(),
    ))
}

// -- (Natural, PrimitiveSigned, PrimitiveSigned) --

pub fn exhaustive_natural_signed_signed_triple_gen<T: PrimitiveSigned>() -> It<(Natural, T, T)> {
    Box::new(exhaustive_triples_xyy(
        exhaustive_naturals(),
        exhaustive_signeds::<T>(),
    ))
}

// -- (Natural, PrimitiveSigned, PrimitiveUnsigned) --

pub fn exhaustive_natural_signed_unsigned_triple_gen_var_1<T: PrimitiveSigned>()
-> It<(Natural, T, u64)> {
    Box::new(
        exhaustive_triples_custom_output(
            exhaustive_naturals(),
            exhaustive_signeds::<T>(),
            exhaustive_unsigneds::<u64>(),
            BitDistributorOutputType::normal(1),
            BitDistributorOutputType::tiny(),
            BitDistributorOutputType::tiny(),
        )
        .map(|(x, y, mut m)| {
            m += x.significant_bits();
            (x, y, m)
        }),
    )
}

pub fn exhaustive_natural_signed_unsigned_triple_gen_var_2<
    T: PrimitiveSigned,
    U: PrimitiveUnsigned,
>() -> It<(Natural, T, U)> {
    Box::new(exhaustive_triples_custom_output(
        exhaustive_naturals(),
        exhaustive_signeds::<T>(),
        exhaustive_positive_primitive_ints::<U>(),
        BitDistributorOutputType::normal(1),
        BitDistributorOutputType::tiny(),
        BitDistributorOutputType::tiny(),
    ))
}

// -- (Natural, PrimitiveSigned, RoundingMode) --

pub fn exhaustive_natural_signed_rounding_mode_triple_gen_var_1<T: PrimitiveSigned>()
-> It<(Natural, T, RoundingMode)>
where
    Natural: Shr<T, Output = Natural>,
{
    Box::new(
        lex_pairs(
            exhaustive_pairs_big_small(exhaustive_naturals(), exhaustive_signeds::<T>()),
            exhaustive_rounding_modes(),
        )
        .map(|((n, i), rm)| {
            (
                if i < T::ZERO && rm == Exact {
                    n >> i
                } else {
                    n
                },
                i,
                rm,
            )
        }),
    )
}

pub fn exhaustive_natural_signed_rounding_mode_triple_gen_var_2<T: PrimitiveSigned>()
-> It<(Natural, T, RoundingMode)>
where
    Natural: Shl<T, Output = Natural>,
{
    Box::new(
        lex_pairs(
            exhaustive_pairs_big_small(exhaustive_naturals(), exhaustive_signeds::<T>()),
            exhaustive_rounding_modes(),
        )
        .map(|((n, i), rm)| {
            (
                if i > T::ZERO && rm == Exact {
                    n << i
                } else {
                    n
                },
                i,
                rm,
            )
        }),
    )
}

// -- (Natural, PrimitiveUnsigned) --

pub fn exhaustive_natural_unsigned_pair_gen<T: PrimitiveUnsigned>() -> It<(Natural, T)> {
    Box::new(exhaustive_pairs(
        exhaustive_naturals(),
        exhaustive_unsigneds(),
    ))
}

pub fn exhaustive_natural_unsigned_pair_gen_var_1<T: PrimitiveUnsigned>() -> It<(Natural, T)> {
    Box::new(lex_pairs(
        exhaustive_naturals(),
        primitive_int_increasing_inclusive_range(T::TWO, T::from(36u8)),
    ))
}

pub fn exhaustive_natural_unsigned_pair_gen_var_2<T: PrimitiveUnsigned>() -> It<(Natural, T)> {
    Box::new(exhaustive_pairs_big_tiny(
        exhaustive_naturals(),
        exhaustive_unsigneds(),
    ))
}

pub fn exhaustive_natural_unsigned_pair_gen_var_3<T: PrimitiveUnsigned>() -> It<(Natural, T)> {
    Box::new(exhaustive_pairs_big_tiny(
        exhaustive_natural_range_to_infinity(Natural::TWO),
        exhaustive_unsigneds(),
    ))
}

pub fn exhaustive_natural_unsigned_pair_gen_var_4<T: PrimitiveInt>() -> It<(Natural, u64)> {
    Box::new(exhaustive_pairs_big_tiny(
        exhaustive_naturals(),
        primitive_int_increasing_inclusive_range(1, T::WIDTH),
    ))
}

struct NaturalDivisibleByP2PairsGenerator;

impl ExhaustiveDependentPairsYsGenerator<u64, Natural, It<Natural>>
    for NaturalDivisibleByP2PairsGenerator
{
    #[inline]
    fn get_ys(&self, pow: &u64) -> It<Natural> {
        let pow = *pow;
        if pow == 0 {
            Box::new(exhaustive_naturals())
        } else {
            Box::new(exhaustive_naturals().map(move |k| k << pow))
        }
    }
}

pub fn exhaustive_natural_unsigned_pair_gen_var_5<T: PrimitiveUnsigned>() -> It<(Natural, T)> {
    permute_2_1(Box::new(
        exhaustive_dependent_pairs(
            ruler_sequence(),
            exhaustive_unsigneds(),
            NaturalDivisibleByP2PairsGenerator,
        )
        .map(|(x, y)| (T::exact_from(x), y)),
    ))
}

pub fn exhaustive_natural_unsigned_pair_gen_var_6<T: PrimitiveUnsigned>() -> It<(Natural, T)> {
    Box::new(
        exhaustive_pairs_big_tiny(exhaustive_naturals(), exhaustive_unsigneds::<T>())
            .filter(|(x, y)| !x.divisible_by_power_of_2(y.exact_into())),
    )
}

pub fn exhaustive_natural_unsigned_pair_gen_var_7() -> It<(Natural, u64)> {
    Box::new(
        exhaustive_pairs(exhaustive_naturals(), exhaustive_unsigneds::<u64>()).map(|(x, mut m)| {
            m += x.significant_bits();
            (x, m)
        }),
    )
}

pub fn exhaustive_natural_unsigned_pair_gen_var_11() -> It<(Natural, u64)> {
    Box::new((0..=12u64).flat_map(|pow| {
        exhaustive_natural_range(Natural::ZERO, Natural::power_of_2(pow)).map(move |x| (x, pow))
    }))
}

pub fn exhaustive_natural_unsigned_pair_gen_var_8<T: PrimitiveUnsigned>() -> It<(Natural, T)> {
    Box::new(exhaustive_pairs(
        exhaustive_positive_naturals(),
        exhaustive_unsigneds(),
    ))
}

pub fn exhaustive_natural_unsigned_pair_gen_var_9<T: PrimitiveUnsigned>() -> It<(Natural, T)> {
    Box::new(exhaustive_pairs_big_tiny(
        exhaustive_positive_naturals(),
        exhaustive_unsigneds(),
    ))
}

pub fn exhaustive_natural_unsigned_pair_gen_var_10() -> It<(Natural, u64)> {
    Box::new(
        exhaustive_pairs(
            exhaustive_positive_naturals(),
            exhaustive_unsigneds::<u64>(),
        )
        .map(|(x, mut m)| {
            m += x.significant_bits();
            (x, m)
        }),
    )
}

// -- (Natural, PrimitiveUnsigned, bool) --

pub fn exhaustive_natural_unsigned_bool_triple_gen_var_1<T: PrimitiveUnsigned>()
-> It<(Natural, T, bool)> {
    Box::new(exhaustive_triples_custom_output(
        exhaustive_naturals(),
        exhaustive_unsigneds(),
        exhaustive_bools(),
        BitDistributorOutputType::normal(1),
        BitDistributorOutputType::tiny(),
        BitDistributorOutputType::normal(1),
    ))
}

// -- (Natural, PrimitiveUnsigned, PrimitiveUnsigned) --

type T2<T> = It<(Natural, T, T)>;
pub fn exhaustive_natural_unsigned_unsigned_triple_gen<T: PrimitiveUnsigned>() -> T2<T> {
    Box::new(exhaustive_triples_xyy(
        exhaustive_naturals(),
        exhaustive_unsigneds::<T>(),
    ))
}

pub fn exhaustive_natural_unsigned_unsigned_triple_gen_var_1<
    T: PrimitiveUnsigned,
    U: PrimitiveUnsigned,
>() -> It<(Natural, T, U)> {
    permute_1_3_2(reshape_2_1_to_3(Box::new(lex_pairs(
        exhaustive_pairs_big_tiny(exhaustive_naturals(), exhaustive_unsigneds()),
        primitive_int_increasing_inclusive_range(T::TWO, T::from(36u8)),
    ))))
}

pub fn exhaustive_natural_unsigned_unsigned_triple_gen_var_2<
    T: PrimitiveUnsigned,
    U: PrimitiveInt,
>() -> It<(Natural, u64, T)> {
    permute_1_3_2(reshape_2_1_to_3(Box::new(lex_pairs(
        exhaustive_pairs_big_tiny(exhaustive_naturals(), exhaustive_unsigneds()),
        primitive_int_increasing_inclusive_range(1, U::WIDTH),
    ))))
}

pub fn exhaustive_natural_unsigned_unsigned_triple_gen_var_3<T: PrimitiveUnsigned>()
-> It<(Natural, T, T)> {
    Box::new(
        exhaustive_triples_xyy_custom_output(
            exhaustive_naturals(),
            exhaustive_unsigneds(),
            BitDistributorOutputType::normal(1),
            BitDistributorOutputType::tiny(),
            BitDistributorOutputType::tiny(),
        )
        .filter_map(|(x, y, z): (Natural, T, T)| y.checked_add(z).map(|new_z| (x, y, new_z))),
    )
}

pub fn exhaustive_natural_unsigned_unsigned_triple_gen_var_4<T: PrimitiveUnsigned>()
-> It<(Natural, T, T)> {
    Box::new(exhaustive_triples_xyy_custom_output(
        exhaustive_naturals(),
        exhaustive_unsigneds(),
        BitDistributorOutputType::normal(1),
        BitDistributorOutputType::tiny(),
        BitDistributorOutputType::tiny(),
    ))
}

pub fn exhaustive_natural_unsigned_unsigned_triple_gen_var_5<T: PrimitiveUnsigned>()
-> It<(Natural, T, u64)> {
    Box::new(
        exhaustive_triples_custom_output(
            exhaustive_naturals(),
            exhaustive_unsigneds::<T>(),
            exhaustive_unsigneds::<u64>(),
            BitDistributorOutputType::normal(1),
            BitDistributorOutputType::tiny(),
            BitDistributorOutputType::tiny(),
        )
        .map(|(x, y, mut m)| {
            m += x.significant_bits();
            (x, y, m)
        }),
    )
}

// -- (Natural, PrimitiveUnsigned, PrimitiveUnsigned, Natural) --

pub fn exhaustive_natural_unsigned_unsigned_natural_quadruple_gen_var_1<T: PrimitiveUnsigned>()
-> It<(Natural, T, T, Natural)> {
    Box::new(
        exhaustive_quadruples_xyyx(exhaustive_naturals(), exhaustive_unsigneds())
            .filter(|(_, y, z, _)| y < z),
    )
}

// -- (Natural, PrimitiveUnsigned, RoundingMode) --

pub fn exhaustive_natural_unsigned_rounding_mode_triple_gen_var_1<T: PrimitiveUnsigned>()
-> It<(Natural, T, RoundingMode)>
where
    Natural: Shl<T, Output = Natural>,
{
    Box::new(
        lex_pairs(
            exhaustive_pairs_big_small(exhaustive_naturals(), exhaustive_unsigneds()),
            exhaustive_rounding_modes(),
        )
        .map(|((n, u), rm)| {
            if rm == Exact {
                (n << u, u, rm)
            } else {
                (n, u, rm)
            }
        }),
    )
}

// var 2 is in malachite-float

// -- (Natural, u64, RoundingMode, Ordering) --

// Valid inputs to `Natural::shr_round_with_ordering`: an inexact `Ordering` excludes `Exact`, and
// excludes `Floor` and `Down` for 0 when the exact value lies just below it.
pub(crate) fn shr_round_with_ordering_natural_valid(
    n: &Natural,
    rm: RoundingMode,
    o: Ordering,
) -> bool {
    o == Equal || rm != Exact && !(o == Greater && *n == 0u32 && (rm == Floor || rm == Down))
}

pub fn exhaustive_natural_unsigned_rounding_mode_ordering_quadruple_gen_var_1()
-> It<(Natural, u64, RoundingMode, Ordering)> {
    Box::new(
        lex_pairs(
            exhaustive_natural_unsigned_rounding_mode_triple_gen_var_1::<u64>(),
            exhaustive_orderings(),
        )
        .filter(|((n, _, rm), o)| shr_round_with_ordering_natural_valid(n, *rm, *o))
        .map(|((n, bits, rm), o)| (n, bits, rm, o)),
    )
}

// -- (Natural, PrimitiveUnsigned, Vec<bool>) --

struct NaturalUnsignedBoolVecPairGenerator;

impl
    ExhaustiveDependentPairsYsGenerator<
        (Natural, u64),
        Vec<bool>,
        LexFixedLengthVecsFromSingle<ExhaustiveBools>,
    > for NaturalUnsignedBoolVecPairGenerator
{
    #[inline]
    fn get_ys(&self, p: &(Natural, u64)) -> LexFixedLengthVecsFromSingle<ExhaustiveBools> {
        lex_vecs_fixed_length_from_single(
            p.0.significant_bits().div_round(p.1, Up).0,
            exhaustive_bools(),
        )
    }
}

pub fn exhaustive_natural_unsigned_bool_vec_triple_gen_var_1() -> It<(Natural, u64, Vec<bool>)> {
    reshape_2_1_to_3(Box::new(exhaustive_dependent_pairs(
        bit_distributor_sequence(
            BitDistributorOutputType::normal(1),
            BitDistributorOutputType::normal(1),
        ),
        exhaustive_pairs_big_tiny(exhaustive_naturals(), exhaustive_positive_primitive_ints()),
        NaturalUnsignedBoolVecPairGenerator,
    )))
}

pub fn exhaustive_natural_unsigned_bool_vec_triple_gen_var_2<T: PrimitiveInt>()
-> It<(Natural, u64, Vec<bool>)> {
    reshape_2_1_to_3(Box::new(exhaustive_dependent_pairs(
        bit_distributor_sequence(
            BitDistributorOutputType::normal(1),
            BitDistributorOutputType::normal(1),
        ),
        lex_pairs(
            exhaustive_naturals(),
            primitive_int_increasing_inclusive_range(1, T::WIDTH),
        ),
        NaturalUnsignedBoolVecPairGenerator,
    )))
}

// -- (Natural, RoundingMode) --

pub fn exhaustive_natural_rounding_mode_pair_gen() -> It<(Natural, RoundingMode)> {
    Box::new(lex_pairs(
        exhaustive_naturals(),
        exhaustive_rounding_modes(),
    ))
}

pub fn exhaustive_natural_rounding_mode_pair_gen_var_1<
    T: for<'a> ConvertibleFrom<&'a Natural> + PrimitiveFloat,
>() -> It<(Natural, RoundingMode)> {
    Box::new(
        lex_pairs(exhaustive_naturals(), exhaustive_rounding_modes())
            .filter(|&(ref n, rm)| rm != Exact || T::convertible_from(n)),
    )
}

pub fn exhaustive_natural_rounding_mode_pair_gen_var_2() -> It<(Natural, RoundingMode)> {
    Box::new(lex_pairs(
        exhaustive_positive_naturals(),
        exhaustive_rounding_modes(),
    ))
}

// -- (Natural, String) --

// All `(Natural, String)` where the `String` is a valid single-conversion `%Z` printf format
// string. The format strings are assembled from their parts (see `gmp_format_string_from_parts`),
// so every output is valid by construction; the field width and precision are capped so the strings
// and their outputs stay small.
pub fn exhaustive_natural_string_pair_gen_var_1() -> It<(Natural, String)> {
    Box::new(exhaustive_pairs(
        exhaustive_naturals(),
        exhaustive_triples(
            primitive_int_increasing_inclusive_range(0, GMP_FORMAT_COMBO_COUNT - 1),
            exhaustive_options(primitive_int_increasing_inclusive_range(0u64, 30)),
            exhaustive_options(primitive_int_increasing_inclusive_range(0u64, 20)),
        )
        .map(|(combo, width, prec)| gmp_format_string_from_parts(combo, width, prec)),
    ))
}

// -- (Natural, ToSciOptions) --

pub fn exhaustive_natural_to_sci_options_pair_gen() -> It<(Natural, ToSciOptions)> {
    Box::new(exhaustive_pairs(
        exhaustive_naturals(),
        exhaustive_to_sci_options(),
    ))
}

pub fn exhaustive_natural_to_sci_options_pair_gen_var_1() -> It<(Natural, ToSciOptions)> {
    Box::new(
        exhaustive_pairs(exhaustive_naturals(), exhaustive_to_sci_options())
            .filter(|(x, options)| x.fmt_sci_valid(*options)),
    )
}

// -- (Natural, Vec<bool>) --

struct NaturalBoolVecPairGenerator1;

impl
    ExhaustiveDependentPairsYsGenerator<
        Natural,
        Vec<bool>,
        LexFixedLengthVecsFromSingle<ExhaustiveBools>,
    > for NaturalBoolVecPairGenerator1
{
    #[inline]
    fn get_ys(&self, x: &Natural) -> LexFixedLengthVecsFromSingle<ExhaustiveBools> {
        lex_vecs_fixed_length_from_single(x.limb_count(), exhaustive_bools())
    }
}

pub fn exhaustive_natural_bool_vec_pair_gen_var_1() -> It<(Natural, Vec<bool>)> {
    Box::new(exhaustive_dependent_pairs(
        bit_distributor_sequence(
            BitDistributorOutputType::normal(1),
            BitDistributorOutputType::normal(1),
        ),
        exhaustive_naturals(),
        NaturalBoolVecPairGenerator1,
    ))
}

struct NaturalBoolVecPairGenerator2;

impl
    ExhaustiveDependentPairsYsGenerator<
        Natural,
        Vec<bool>,
        LexFixedLengthVecsFromSingle<ExhaustiveBools>,
    > for NaturalBoolVecPairGenerator2
{
    #[inline]
    fn get_ys(&self, x: &Natural) -> LexFixedLengthVecsFromSingle<ExhaustiveBools> {
        lex_vecs_fixed_length_from_single(x.significant_bits(), exhaustive_bools())
    }
}

pub fn exhaustive_natural_bool_vec_pair_gen_var_2() -> It<(Natural, Vec<bool>)> {
    Box::new(exhaustive_dependent_pairs(
        bit_distributor_sequence(
            BitDistributorOutputType::normal(1),
            BitDistributorOutputType::normal(1),
        ),
        exhaustive_naturals(),
        NaturalBoolVecPairGenerator2,
    ))
}

// -- (PrimitiveUnsigned, bool)

pub fn exhaustive_unsigned_bool_pair_gen_var_1() -> It<(usize, bool)> {
    Box::new(
        lex_pairs(exhaustive_unsigneds(), exhaustive_bools())
            .filter(|&(n, b)| limbs_odd_factorial_valid(n, b)),
    )
}

// -- (PrimitiveUnsigned, PrimitiveUnsigned) --

// vars 1 through 31 are in malachite-base.

pub fn exhaustive_unsigned_pair_gen_var_32<T: PrimitiveUnsigned>() -> It<(T, T)> {
    // TODO
    Box::new(
        exhaustive_pairs(
            exhaustive_unsigneds(),
            primitive_int_increasing_inclusive_range(
                T::exact_from(ODD_FACTORIAL_TABLE_LIMIT + 1),
                T::MAX,
            ),
        )
        .filter(|&(n, k)| n >= k),
    )
}

pub fn exhaustive_unsigned_pair_gen_var_33<T: PrimitiveUnsigned>() -> It<(T, T)> {
    // TODO
    Box::new(
        exhaustive_pairs(
            exhaustive_unsigneds(),
            primitive_int_increasing_inclusive_range(
                T::TWO,
                T::wrapping_from(ODD_FACTORIAL_TABLE_LIMIT),
            ),
        )
        .filter(|&(n, k)| n >= k),
    )
}

pub fn exhaustive_unsigned_pair_gen_var_34<T: PrimitiveUnsigned>() -> It<(T, T)> {
    Box::new(
        exhaustive_pairs(
            primitive_int_increasing_inclusive_range(
                T::from(4u8),
                T::wrapping_from(ODD_FACTORIAL_EXTTABLE_LIMIT),
            ),
            primitive_int_increasing_inclusive_range(
                T::TWO,
                T::wrapping_from(ODD_FACTORIAL_EXTTABLE_LIMIT - 2),
            ),
        )
        .filter(|&(n, k)| n >= k + T::TWO),
    )
}

pub fn exhaustive_unsigned_pair_gen_var_35<T: PrimitiveUnsigned>() -> It<(T, T)> {
    Box::new(
        exhaustive_pairs(
            primitive_int_increasing_inclusive_range(
                T::wrapping_from((ODD_CENTRAL_BINOMIAL_OFFSET << 1) + 1),
                T::MAX,
            ),
            primitive_int_increasing_inclusive_range(
                T::wrapping_from((ODD_CENTRAL_BINOMIAL_OFFSET << 1) - 1),
                T::wrapping_from(
                    (if BIN_UIUI_RECURSIVE_SMALLDC {
                        ODD_CENTRAL_BINOMIAL_TABLE_LIMIT
                    } else {
                        ODD_FACTORIAL_TABLE_LIMIT
                    }) << 1,
                ),
            ),
        )
        .filter(|&(n, k)| n >= k + T::TWO),
    )
}

#[allow(clippy::useless_conversion)]
pub fn exhaustive_unsigned_pair_gen_var_36() -> It<(Limb, Limb)> {
    Box::new(
        exhaustive_pairs(
            primitive_int_increasing_inclusive_range(
                Limb::wrapping_from(BIN_GOETGHELUCK_THRESHOLD) << 1,
                Limb::MAX,
            ),
            primitive_int_increasing_inclusive_range(
                Limb::wrapping_from(BIN_GOETGHELUCK_THRESHOLD),
                Limb::MAX,
            ),
        )
        .filter(|&(n, k)| {
            n >= k + 5
                && k > (n >> 4)
                && n_to_bit(u64::from(n - k)) < n_to_bit(u64::from(n))
                && k <= n - k
        }),
    )
}

// -- (PrimitiveUnsigned * 6) --

// var 1 is in malachite-base.

pub fn exhaustive_unsigned_sextuple_gen_var_2() -> It<(Limb, Limb, Limb, Limb, Limb, Limb)> {
    Box::new(
        exhaustive_pairs(
            exhaustive_pairs(
                exhaustive_unsigned_pair_gen_var_20(),
                exhaustive_unsigned_pair_gen_var_24(),
            )
            .filter(|&(n, d)| n < d),
            exhaustive_unsigneds(),
        )
        .map(|(((n_2, n_1), (d_1, d_0)), n_0)| {
            (
                n_2,
                n_1,
                n_0,
                d_1,
                d_0,
                limbs_two_limb_inverse_helper(d_1, d_0),
            )
        }),
    )
}

// -- (String, String, String) --

pub fn exhaustive_string_triple_gen_var_1() -> It<(String, String, String)> {
    Box::new(exhaustive_naturals().map(|x| {
        (
            serde_json::to_string(&BigUint::from(&x)).unwrap(),
            serde_json::to_string(&rug::Integer::from(&x)).unwrap(),
            serde_json::to_string(&x).unwrap(),
        )
    }))
}

pub fn exhaustive_string_triple_gen_var_2() -> It<(String, String, String)> {
    Box::new(exhaustive_integers().map(|x| {
        (
            serde_json::to_string(&BigInt::from(&x)).unwrap(),
            serde_json::to_string(&rug::Integer::from(&x)).unwrap(),
            serde_json::to_string(&x).unwrap(),
        )
    }))
}

// var 3 is in malachite-q.

// -- Vec<GaussianInteger> --

pub fn exhaustive_gaussian_integer_vec_gen() -> It<Vec<GaussianInteger>> {
    Box::new(exhaustive_vecs(exhaustive_gaussian_integers()))
}

// -- Vec<Integer> --

pub fn exhaustive_integer_vec_gen() -> It<Vec<Integer>> {
    Box::new(exhaustive_vecs(exhaustive_integers()))
}

// -- (Vec<Integer>, Integer) --

pub fn exhaustive_integer_vec_integer_pair_gen() -> It<(Vec<Integer>, Integer)> {
    Box::new(exhaustive_pairs(
        exhaustive_vecs(exhaustive_integers()),
        exhaustive_integers(),
    ))
}

// -- (Vec<Integer>, Natural) --

pub fn exhaustive_integer_vec_natural_pair_gen() -> It<(Vec<Integer>, Natural)> {
    Box::new(exhaustive_pairs(
        exhaustive_vecs(exhaustive_integers()),
        exhaustive_naturals(),
    ))
}

// -- (Vec<Integer>, Vec<Integer>, Integer) --

pub fn exhaustive_integer_vec_integer_vec_integer_triple_gen()
-> It<(Vec<Integer>, Vec<Integer>, Integer)> {
    Box::new(exhaustive_triples_xxy(
        exhaustive_vecs(exhaustive_integers()),
        exhaustive_integers(),
    ))
}

pub fn exhaustive_integer_vec_integer_vec_integer_triple_gen_var_1()
-> It<(Vec<Integer>, Vec<Integer>, Integer)> {
    Box::new(
        exhaustive_pairs(
            exhaustive_vecs(exhaustive_pairs_from_single(exhaustive_integers())),
            exhaustive_integers(),
        )
        .map(|(pairs, x)| {
            let (xs, ys) = pairs.into_iter().unzip();
            (xs, ys, x)
        }),
    )
}

// -- Vec<Integer> (polynomial multiplication) --

// Generates, for each `x`, the `u64`s in an inclusive range that depends on `x`.
struct IntegerVecsRangeGenerator<X>(fn(&X) -> (u64, u64));

impl<X: Clone> ExhaustiveDependentPairsYsGenerator<X, u64, It<u64>>
    for IntegerVecsRangeGenerator<X>
{
    #[inline]
    fn get_ys(&self, x: &X) -> It<u64> {
        let (a, b) = (self.0)(x);
        Box::new(primitive_int_increasing_inclusive_range(a, b))
    }
}

// Generates, for each `x`, the pairs of `u64`s `(y, z)` with `y < z <= max`, where `max` depends on
// `x`.
struct IntegerVecsOrderedPairGenerator<X>(fn(&X) -> u64);

impl<X: Clone> ExhaustiveDependentPairsYsGenerator<X, (u64, u64), It<(u64, u64)>>
    for IntegerVecsOrderedPairGenerator<X>
{
    #[inline]
    fn get_ys(&self, x: &X) -> It<(u64, u64)> {
        Box::new(exhaustive_ordered_unique_pairs(
            primitive_int_increasing_inclusive_range(0, (self.0)(x)),
        ))
    }
}

fn integer_vec_len(xs: &[Integer]) -> u64 {
    u64::exact_from(xs.len())
}

fn integer_vec_pair_len(p: &(Vec<Integer>, Vec<Integer>)) -> u64 {
    u64::exact_from(p.0.len() + p.1.len())
}

fn dependent_index_sequence() -> It<usize> {
    Box::new(bit_distributor_sequence(
        BitDistributorOutputType::normal(1),
        BitDistributorOutputType::normal(1),
    ))
}

pub fn exhaustive_integer_vec_gen_var_1() -> It<Vec<Integer>> {
    Box::new(exhaustive_vecs_min_length(1, exhaustive_integers()))
}

pub fn exhaustive_integer_vec_gen_var_2() -> It<Vec<Integer>> {
    Box::new(exhaustive_integer_vec_gen_var_1().filter(|xs| integer_vecs_mul_is_tiny_1(xs, xs)))
}

pub fn exhaustive_integer_vec_gen_var_3() -> It<Vec<Integer>> {
    Box::new(exhaustive_integer_vec_gen_var_1().filter(|xs| integer_vecs_mul_is_tiny_2(xs, xs)))
}

pub fn exhaustive_integer_vec_pair_gen_var_1() -> It<(Vec<Integer>, Vec<Integer>)> {
    Box::new(exhaustive_pairs_from_single(exhaustive_vecs_min_length(
        1,
        exhaustive_integers(),
    )))
}

pub fn exhaustive_integer_vec_pair_gen_var_2() -> It<(Vec<Integer>, Vec<Integer>)> {
    Box::new(
        exhaustive_integer_vec_pair_gen_var_1()
            .filter(|(xs, ys)| integer_vecs_mul_is_tiny_1(xs, ys)),
    )
}

pub fn exhaustive_integer_vec_pair_gen_var_3() -> It<(Vec<Integer>, Vec<Integer>)> {
    Box::new(
        exhaustive_integer_vec_pair_gen_var_1()
            .filter(|(xs, ys)| integer_vecs_mul_is_tiny_2(xs, ys)),
    )
}

fn exhaustive_integer_vec_unsigned_pair_gen_helper(
    xss: It<Vec<Integer>>,
) -> It<(Vec<Integer>, u64)> {
    Box::new(exhaustive_dependent_pairs(
        dependent_index_sequence(),
        xss,
        IntegerVecsRangeGenerator(|xs: &Vec<Integer>| (1, (integer_vec_len(xs) << 1) - 1)),
    ))
}

pub fn exhaustive_integer_vec_unsigned_pair_gen_var_1() -> It<(Vec<Integer>, u64)> {
    exhaustive_integer_vec_unsigned_pair_gen_helper(exhaustive_integer_vec_gen_var_1())
}

pub fn exhaustive_integer_vec_unsigned_pair_gen_var_2() -> It<(Vec<Integer>, u64)> {
    exhaustive_integer_vec_unsigned_pair_gen_helper(exhaustive_integer_vec_gen_var_2())
}

pub fn exhaustive_integer_vec_unsigned_pair_gen_var_3() -> It<(Vec<Integer>, u64)> {
    exhaustive_integer_vec_unsigned_pair_gen_helper(exhaustive_integer_vec_gen_var_3())
}

fn exhaustive_integer_vec_unsigned_unsigned_triple_gen_helper(
    xss: It<Vec<Integer>>,
) -> It<(Vec<Integer>, u64, u64)> {
    Box::new(
        exhaustive_dependent_pairs(
            dependent_index_sequence(),
            xss,
            IntegerVecsOrderedPairGenerator(|xs: &Vec<Integer>| (integer_vec_len(xs) << 1) - 1),
        )
        .map(|(xs, (lo, hi))| (xs, lo, hi)),
    )
}

pub fn exhaustive_integer_vec_unsigned_unsigned_triple_gen_var_1() -> It<(Vec<Integer>, u64, u64)> {
    exhaustive_integer_vec_unsigned_unsigned_triple_gen_helper(exhaustive_integer_vec_gen_var_1())
}

pub fn exhaustive_integer_vec_unsigned_unsigned_triple_gen_var_2() -> It<(Vec<Integer>, u64, u64)> {
    exhaustive_integer_vec_unsigned_unsigned_triple_gen_helper(exhaustive_integer_vec_gen_var_2())
}

pub fn exhaustive_integer_vec_unsigned_unsigned_triple_gen_var_3() -> It<(Vec<Integer>, u64, u64)> {
    exhaustive_integer_vec_unsigned_unsigned_triple_gen_helper(exhaustive_integer_vec_gen_var_3())
}

fn exhaustive_integer_vec_integer_vec_unsigned_triple_gen_helper(
    pairs: It<(Vec<Integer>, Vec<Integer>)>,
    min: u64,
) -> It<(Vec<Integer>, Vec<Integer>, u64)> {
    let range: fn(&(Vec<Integer>, Vec<Integer>)) -> (u64, u64) = if min == 0 {
        |p| (0, integer_vec_pair_len(p) - 1)
    } else {
        |p| (1, integer_vec_pair_len(p) - 1)
    };
    Box::new(
        exhaustive_dependent_pairs(
            dependent_index_sequence(),
            pairs,
            IntegerVecsRangeGenerator(range),
        )
        .map(|((xs, ys), n)| (xs, ys, n)),
    )
}

pub fn exhaustive_integer_vec_integer_vec_unsigned_triple_gen_var_1()
-> It<(Vec<Integer>, Vec<Integer>, u64)> {
    exhaustive_integer_vec_integer_vec_unsigned_triple_gen_helper(
        exhaustive_integer_vec_pair_gen_var_1(),
        1,
    )
}

pub fn exhaustive_integer_vec_integer_vec_unsigned_triple_gen_var_2()
-> It<(Vec<Integer>, Vec<Integer>, u64)> {
    exhaustive_integer_vec_integer_vec_unsigned_triple_gen_helper(
        exhaustive_integer_vec_pair_gen_var_2(),
        1,
    )
}

pub fn exhaustive_integer_vec_integer_vec_unsigned_triple_gen_var_3()
-> It<(Vec<Integer>, Vec<Integer>, u64)> {
    exhaustive_integer_vec_integer_vec_unsigned_triple_gen_helper(
        exhaustive_integer_vec_pair_gen_var_3(),
        1,
    )
}

pub fn exhaustive_integer_vec_integer_vec_unsigned_triple_gen_var_4()
-> It<(Vec<Integer>, Vec<Integer>, u64)> {
    exhaustive_integer_vec_integer_vec_unsigned_triple_gen_helper(
        exhaustive_integer_vec_pair_gen_var_1(),
        0,
    )
}

fn exhaustive_integer_vec_integer_vec_unsigned_unsigned_quadruple_gen_helper(
    pairs: It<(Vec<Integer>, Vec<Integer>)>,
) -> It<(Vec<Integer>, Vec<Integer>, u64, u64)> {
    Box::new(
        exhaustive_dependent_pairs(
            dependent_index_sequence(),
            pairs,
            IntegerVecsOrderedPairGenerator(|p: &(Vec<Integer>, Vec<Integer>)| {
                integer_vec_pair_len(p) - 1
            }),
        )
        .map(|((xs, ys), (lo, hi))| (xs, ys, lo, hi)),
    )
}

pub fn exhaustive_integer_vec_integer_vec_unsigned_unsigned_quadruple_gen_var_1()
-> It<(Vec<Integer>, Vec<Integer>, u64, u64)> {
    exhaustive_integer_vec_integer_vec_unsigned_unsigned_quadruple_gen_helper(
        exhaustive_integer_vec_pair_gen_var_1(),
    )
}

pub fn exhaustive_integer_vec_integer_vec_unsigned_unsigned_quadruple_gen_var_2()
-> It<(Vec<Integer>, Vec<Integer>, u64, u64)> {
    exhaustive_integer_vec_integer_vec_unsigned_unsigned_quadruple_gen_helper(
        exhaustive_integer_vec_pair_gen_var_2(),
    )
}

pub fn exhaustive_integer_vec_integer_vec_unsigned_unsigned_quadruple_gen_var_3()
-> It<(Vec<Integer>, Vec<Integer>, u64, u64)> {
    exhaustive_integer_vec_integer_vec_unsigned_unsigned_quadruple_gen_helper(
        exhaustive_integer_vec_pair_gen_var_3(),
    )
}

pub fn exhaustive_integer_vec_pair_gen_var_4() -> It<(Vec<Integer>, Vec<Integer>)> {
    Box::new(
        exhaustive_vecs_min_length(1, exhaustive_pairs_from_single(exhaustive_integers()))
            .map(|pairs| pairs.into_iter().unzip()),
    )
}

pub fn exhaustive_integer_vec_unsigned_pair_gen_var_4() -> It<(Vec<Integer>, u64)> {
    Box::new(exhaustive_dependent_pairs(
        dependent_index_sequence(),
        exhaustive_integer_vec_gen_var_1(),
        IntegerVecsRangeGenerator(|xs: &Vec<Integer>| (1, integer_vec_len(xs))),
    ))
}

pub fn exhaustive_integer_vec_integer_vec_unsigned_triple_gen_var_5()
-> It<(Vec<Integer>, Vec<Integer>, u64)> {
    Box::new(
        exhaustive_dependent_pairs(
            dependent_index_sequence(),
            exhaustive_integer_vec_pair_gen_var_1(),
            IntegerVecsRangeGenerator(|(xs, ys): &(Vec<Integer>, Vec<Integer>)| {
                (1, integer_vec_len(xs).min(integer_vec_len(ys)))
            }),
        )
        .map(|((xs, ys), n)| (xs, ys, n)),
    )
}

// -- IntegerMatrix --

pub fn exhaustive_integer_matrix_gen() -> It<IntegerMatrix> {
    Box::new(exhaustive_integer_matrices())
}

pub fn exhaustive_integer_matrix_gen_var_5() -> It<IntegerMatrix> {
    Box::new(exhaustive_integer_matrix_gen().filter(|a| a.width() == a.height() + 1))
}

// Each matrix paired with each pair of its column indices. A matrix has finitely many, so this
// reaches every triple exactly once.
pub fn exhaustive_integer_matrix_unsigned_unsigned_triple_gen_var_3()
-> It<(IntegerMatrix, u64, u64)> {
    Box::new(exhaustive_integer_matrix_gen().flat_map(|m| {
        let n = m.width();
        let pairs: Vec<(u64, u64)> = (0..n).flat_map(|i| (0..n).map(move |j| (i, j))).collect();
        pairs.into_iter().map(move |(i, j)| (m.clone(), i, j))
    }))
}

// Each matrix paired with each pair of its row indices. A matrix has finitely many, so this reaches
// every triple exactly once.
pub fn exhaustive_integer_matrix_unsigned_unsigned_triple_gen_var_2()
-> It<(IntegerMatrix, u64, u64)> {
    Box::new(exhaustive_integer_matrix_gen().flat_map(|m| {
        let n = m.height();
        let pairs: Vec<(u64, u64)> = (0..n).flat_map(|i| (0..n).map(move |j| (i, j))).collect();
        pairs.into_iter().map(move |(i, j)| (m.clone(), i, j))
    }))
}

// Each matrix paired with each of its windows. A matrix has finitely many, so this reaches every
// tuple exactly once.
pub fn exhaustive_integer_matrix_unsigned_unsigned_unsigned_unsigned_quintuple_gen_var_1()
-> It<(IntegerMatrix, u64, u64, u64, u64)> {
    Box::new(exhaustive_integer_matrix_gen().flat_map(|m| {
        exhaustive_window_bounds(m.height(), m.width())
            .map(move |(r1, r2, c1, c2)| (m.clone(), r1, r2, c1, c2))
    }))
}

// Each pair of matrices with each position at which the second fits in the first. A pair has
// finitely many, so this reaches every tuple exactly once.
pub fn exhaustive_integer_matrix_integer_matrix_unsigned_unsigned_quadruple_gen_var_1()
-> It<(IntegerMatrix, IntegerMatrix, u64, u64)> {
    Box::new(exhaustive_integer_matrix_pair_gen().flat_map(|(m, w)| {
        let (height, width) = (m.height(), m.width());
        let (window_height, window_width) = (w.height(), w.width());
        let positions: Vec<(u64, u64)> = if window_height <= height && window_width <= width {
            (0..=height - window_height)
                .flat_map(|i| (0..=width - window_width).map(move |j| (i, j)))
                .collect()
        } else {
            Vec::new()
        };
        positions
            .into_iter()
            .map(move |(i, j)| (m.clone(), w.clone(), i, j))
    }))
}

pub fn exhaustive_integer_matrix_natural_matrix_pair_gen() -> It<(IntegerMatrix, NaturalMatrix)> {
    Box::new(exhaustive_pairs(
        exhaustive_integer_matrices(),
        exhaustive_natural_matrices(),
    ))
}

pub fn exhaustive_integer_matrix_gen_var_1() -> It<IntegerMatrix> {
    Box::new(exhaustive_integer_square_matrices())
}

pub fn exhaustive_integer_matrix_unsigned_unsigned_triple_gen_var_4()
-> It<(IntegerMatrix, u64, u64)> {
    Box::new(exhaustive_integer_matrix_gen_var_1().flat_map(square_matrix_positions))
}

pub fn exhaustive_integer_matrix_gen_var_4() -> It<IntegerMatrix> {
    Box::new(exhaustive_integer_matrix_gen_var_1().filter(|a| a.height() <= 8))
}

pub fn exhaustive_integer_matrix_gen_var_2() -> It<IntegerMatrix> {
    Box::new(exhaustive_integer_matrix_gen_var_1().filter(|a| a.height() <= 4))
}

pub fn exhaustive_integer_matrix_gen_var_3() -> It<IntegerMatrix> {
    Box::new(exhaustive_integer_matrices().filter(has_full_column_rank))
}

pub fn exhaustive_integer_matrix_gen_var_6() -> It<IntegerMatrix> {
    Box::new(exhaustive_integer_matrices().filter(has_full_row_rank))
}

pub fn exhaustive_integer_matrix_gen_var_7() -> It<IntegerMatrix> {
    Box::new(exhaustive_vecs_min_length(1, exhaustive_integers()).map(integer_relation_matrix))
}

pub fn exhaustive_integer_matrix_pair_gen() -> It<(IntegerMatrix, IntegerMatrix)> {
    Box::new(exhaustive_pairs_from_single(exhaustive_integer_matrix_gen()))
}

pub fn exhaustive_integer_matrix_natural_pair_gen() -> It<(IntegerMatrix, Natural)> {
    Box::new(exhaustive_pairs(
        exhaustive_integer_matrices(),
        exhaustive_naturals(),
    ))
}

pub fn exhaustive_integer_matrix_integer_pair_gen() -> It<(IntegerMatrix, Integer)> {
    Box::new(exhaustive_pairs(
        exhaustive_integer_matrices(),
        exhaustive_integers(),
    ))
}

pub fn exhaustive_integer_matrix_triple_gen() -> It<(IntegerMatrix, IntegerMatrix, IntegerMatrix)> {
    Box::new(exhaustive_triples_from_single(
        exhaustive_integer_matrix_gen(),
    ))
}

// Pairs of matrices of the same shape: every shape, and for each shape every pair of matrices of
// that shape.
pub fn exhaustive_integer_matrix_pair_gen_var_1() -> It<(IntegerMatrix, IntegerMatrix)> {
    fn ys((height, width): (u64, u64)) -> It<(IntegerMatrix, IntegerMatrix)> {
        Box::new(exhaustive_pairs_from_single(
            exhaustive_integer_matrices_with_dimensions(height, width),
        ))
    }
    Box::new(
        exhaustive_dependent_pairs_from_fn(
            Box::new(exhaustive_pairs_from_single(exhaustive_unsigneds::<u64>())),
            ys,
        )
        .map(|(_, p)| p),
    )
}

pub fn exhaustive_integer_matrix_integer_matrix_integer_triple_gen_var_1()
-> It<(IntegerMatrix, IntegerMatrix, Integer)> {
    Box::new(
        exhaustive_pairs(
            exhaustive_integer_matrix_pair_gen_var_1(),
            exhaustive_integers(),
        )
        .map(|((a, b), c)| (a, b, c)),
    )
}

// Pairs of matrices of the same width: every triple of two heights and a width, and for each triple
// every pair of matrices of those shapes.
pub fn exhaustive_integer_matrix_pair_gen_var_2() -> It<(IntegerMatrix, IntegerMatrix)> {
    fn ys((h1, h2, width): (u64, u64, u64)) -> It<(IntegerMatrix, IntegerMatrix)> {
        Box::new(exhaustive_pairs(
            exhaustive_integer_matrices_with_dimensions(h1, width),
            exhaustive_integer_matrices_with_dimensions(h2, width),
        ))
    }
    Box::new(
        exhaustive_dependent_pairs_from_fn(
            Box::new(exhaustive_triples_from_single(exhaustive_unsigneds::<u64>())),
            ys,
        )
        .map(|(_, p)| p),
    )
}

// Pairs of matrices that can be multiplied: the width of the first is the height of the second.
pub fn exhaustive_integer_matrix_pair_gen_var_4() -> It<(IntegerMatrix, IntegerMatrix)> {
    fn ys((height, inner, width): (u64, u64, u64)) -> It<(IntegerMatrix, IntegerMatrix)> {
        Box::new(exhaustive_pairs(
            exhaustive_integer_matrices_with_dimensions(height, inner),
            exhaustive_integer_matrices_with_dimensions(inner, width),
        ))
    }
    Box::new(
        exhaustive_dependent_pairs_from_fn(
            Box::new(exhaustive_triples_from_single(exhaustive_unsigneds::<u64>())),
            ys,
        )
        .map(|(_, p)| p),
    )
}

// Pairs of matrices that can be multiplied, where every element fits in a small `fmpz`: it has at
// most `Limb::WIDTH - 2` significant bits.
pub fn exhaustive_integer_matrix_pair_gen_var_5() -> It<(IntegerMatrix, IntegerMatrix)> {
    fn ys((height, inner, width): (u64, u64, u64)) -> It<(IntegerMatrix, IntegerMatrix)> {
        Box::new(exhaustive_pairs(
            exhaustive_integer_matrices_with_dimensions(height, inner),
            exhaustive_integer_matrices_with_dimensions(inner, width),
        ))
    }
    Box::new(
        exhaustive_dependent_pairs_from_fn(
            Box::new(exhaustive_triples_from_single(exhaustive_unsigneds::<u64>())),
            ys,
        )
        .map(|(_, p)| p)
        .filter(|(a, b)| {
            a.elements
                .iter()
                .chain(&b.elements)
                .all(|x| x.significant_bits() <= Limb::WIDTH - 2)
        }),
    )
}

// Pairs of matrices that can be multiplied, where every element fits in a signed double limb.
pub fn exhaustive_integer_matrix_pair_gen_var_6() -> It<(IntegerMatrix, IntegerMatrix)> {
    fn ys((height, inner, width): (u64, u64, u64)) -> It<(IntegerMatrix, IntegerMatrix)> {
        Box::new(exhaustive_pairs(
            exhaustive_integer_matrices_with_dimensions(height, inner),
            exhaustive_integer_matrices_with_dimensions(inner, width),
        ))
    }
    Box::new(
        exhaustive_dependent_pairs_from_fn(
            Box::new(exhaustive_triples_from_single(exhaustive_unsigneds::<u64>())),
            ys,
        )
        .map(|(_, p)| p)
        .filter(|(a, b)| {
            a.elements
                .iter()
                .chain(&b.elements)
                .all(|x| x.significant_bits() < Limb::WIDTH << 1)
        }),
    )
}

pub fn exhaustive_integer_matrix_pair_gen_var_7() -> It<(IntegerMatrix, IntegerMatrix)> {
    fn ys((n, width): (u64, u64)) -> It<(IntegerMatrix, IntegerMatrix)> {
        Box::new(exhaustive_pairs(
            exhaustive_integer_matrices_with_dimensions(n, n),
            exhaustive_integer_matrices_with_dimensions(n, width),
        ))
    }
    Box::new(
        exhaustive_dependent_pairs_from_fn_balanced(
            Box::new(exhaustive_pairs_from_single(exhaustive_unsigneds::<u64>())),
            ys,
        )
        .map(|(_, p)| p),
    )
}

pub fn exhaustive_integer_matrix_pair_gen_var_8() -> It<(IntegerMatrix, IntegerMatrix)> {
    Box::new(exhaustive_integer_matrix_pair_gen_var_7().filter(|(a, _)| a.height() <= 3))
}

// Pairs of matrices of the same height: every triple of a height and two widths, and for each
// triple every pair of matrices of those shapes.
pub fn exhaustive_integer_matrix_pair_gen_var_3() -> It<(IntegerMatrix, IntegerMatrix)> {
    fn ys((height, w1, w2): (u64, u64, u64)) -> It<(IntegerMatrix, IntegerMatrix)> {
        Box::new(exhaustive_pairs(
            exhaustive_integer_matrices_with_dimensions(height, w1),
            exhaustive_integer_matrices_with_dimensions(height, w2),
        ))
    }
    Box::new(
        exhaustive_dependent_pairs_from_fn(
            Box::new(exhaustive_triples_from_single(exhaustive_unsigneds::<u64>())),
            ys,
        )
        .map(|(_, p)| p),
    )
}

// A matrix and a vector whose dimension is the height of the matrix.
pub fn exhaustive_integer_matrix_integer_vector_pair_gen_var_2()
-> It<(IntegerMatrix, IntegerVector)> {
    fn ys((height, width): (u64, u64)) -> It<(IntegerMatrix, IntegerVector)> {
        Box::new(exhaustive_pairs(
            exhaustive_integer_matrices_with_dimensions(height, width),
            exhaustive_integer_vectors_with_dimension(height),
        ))
    }
    Box::new(
        exhaustive_dependent_pairs_from_fn(
            Box::new(exhaustive_pairs_from_single(exhaustive_unsigneds::<u64>())),
            ys,
        )
        .map(|(_, p)| p),
    )
}

// A matrix and a vector whose dimension is the width of the matrix.
pub fn exhaustive_integer_matrix_integer_vector_pair_gen_var_1()
-> It<(IntegerMatrix, IntegerVector)> {
    fn ys((height, width): (u64, u64)) -> It<(IntegerMatrix, IntegerVector)> {
        Box::new(exhaustive_pairs(
            exhaustive_integer_matrices_with_dimensions(height, width),
            exhaustive_integer_vectors_with_dimension(width),
        ))
    }
    Box::new(
        exhaustive_dependent_pairs_from_fn(
            Box::new(exhaustive_pairs_from_single(exhaustive_unsigneds::<u64>())),
            ys,
        )
        .map(|(_, p)| p),
    )
}

// Triples of matrices of the same shape.
pub fn exhaustive_integer_matrix_triple_gen_var_1()
-> It<(IntegerMatrix, IntegerMatrix, IntegerMatrix)> {
    fn ys((height, width): (u64, u64)) -> It<(IntegerMatrix, IntegerMatrix, IntegerMatrix)> {
        Box::new(exhaustive_triples_from_single(
            exhaustive_integer_matrices_with_dimensions(height, width),
        ))
    }
    Box::new(
        exhaustive_dependent_pairs_from_fn(
            Box::new(exhaustive_pairs_from_single(exhaustive_unsigneds::<u64>())),
            ys,
        )
        .map(|(_, t)| t),
    )
}

pub fn exhaustive_integer_matrix_unsigned_unsigned_triple_gen() -> It<(IntegerMatrix, u64, u64)> {
    Box::new(
        exhaustive_pairs(
            exhaustive_integer_matrix_gen(),
            exhaustive_pairs_from_single(exhaustive_unsigneds::<u64>()),
        )
        .map(|(m, (i, j))| (m, i, j)),
    )
}

// Each matrix paired with each of its positions. A matrix has finitely many, so this reaches every
// triple, and no index is reduced from an arbitrary integer.
pub fn exhaustive_integer_matrix_unsigned_unsigned_triple_gen_var_1()
-> It<(IntegerMatrix, usize, usize)> {
    Box::new(exhaustive_integer_matrix_gen().flat_map(matrix_positions))
}

// Each matrix paired with each of its row indices. A matrix has finitely many, so this reaches
// every pair, and no index is reduced from an arbitrary integer.
pub fn exhaustive_integer_matrix_unsigned_pair_gen_var_2() -> It<(IntegerMatrix, u64)> {
    Box::new(
        exhaustive_integer_matrix_gen().flat_map(|m| (0..m.height()).map(move |i| (m.clone(), i))),
    )
}

// Each square matrix paired with each of its row indices, and then with every `Integer`.
pub fn exhaustive_integer_matrix_unsigned_integer_triple_gen_var_1()
-> It<(IntegerMatrix, u64, Integer)> {
    Box::new(
        exhaustive_pairs(
            exhaustive_integer_matrix_gen_var_1()
                .flat_map(|m| (0..m.height()).map(move |r| (m.clone(), r))),
            exhaustive_integers(),
        )
        .map(|((m, r), d)| (m, r, d)),
    )
}

// Each matrix paired with each of its column indices. A matrix has finitely many, so this reaches
// every pair, and no index is reduced from an arbitrary integer.
pub fn exhaustive_integer_matrix_unsigned_pair_gen_var_3() -> It<(IntegerMatrix, u64)> {
    Box::new(
        exhaustive_integer_matrix_gen().flat_map(|m| (0..m.width()).map(move |i| (m.clone(), i))),
    )
}

pub fn exhaustive_integer_matrix_unsigned_integer_vector_triple_gen_var_1()
-> It<(IntegerMatrix, u64, IntegerVector)> {
    Box::new(
        exhaustive_dependent_pairs_from_fn(
            exhaustive_integer_matrix_unsigned_pair_gen_var_2(),
            |(m, _)| {
                Box::new(exhaustive_integer_vectors_with_dimension(u64::exact_from(
                    m.width(),
                )))
            },
        )
        .map(|((m, i), v)| (m, i, v)),
    )
}

pub fn exhaustive_integer_matrix_unsigned_integer_vector_triple_gen_var_2()
-> It<(IntegerMatrix, u64, IntegerVector)> {
    Box::new(
        exhaustive_dependent_pairs_from_fn(
            exhaustive_integer_matrix_unsigned_pair_gen_var_3(),
            |(m, _)| {
                Box::new(exhaustive_integer_vectors_with_dimension(u64::exact_from(
                    m.height(),
                )))
            },
        )
        .map(|((m, i), v)| (m, i, v)),
    )
}

// -- IntegerVector --

pub fn exhaustive_integer_vector_gen() -> It<IntegerVector> {
    Box::new(exhaustive_integer_vectors())
}

pub fn exhaustive_integer_vector_gen_var_1() -> It<IntegerVector> {
    Box::new(exhaustive_integer_vectors_with_dimension(3))
}

pub fn exhaustive_integer_vector_pair_gen() -> It<(IntegerVector, IntegerVector)> {
    Box::new(exhaustive_pairs_from_single(exhaustive_integer_vectors()))
}

// Each vector paired with each of its indices. A vector has finitely many, so this reaches every
// pair, and no index is reduced from an arbitrary integer.
pub fn exhaustive_integer_vector_unsigned_pair_gen_var_1() -> It<(IntegerVector, usize)> {
    Box::new(
        exhaustive_integer_vectors()
            .flat_map(|v| (0..v.elements.len()).map(move |i| (v.clone(), i))),
    )
}

pub fn exhaustive_integer_vector_natural_vector_pair_gen() -> It<(IntegerVector, NaturalVector)> {
    Box::new(exhaustive_pairs(
        exhaustive_integer_vectors(),
        exhaustive_natural_vectors(),
    ))
}

pub fn exhaustive_integer_vector_unsigned_vector_pair_gen<T: PrimitiveUnsigned>()
-> It<(IntegerVector, UnsignedVector<T>)> {
    Box::new(exhaustive_pairs(
        exhaustive_integer_vectors(),
        exhaustive_unsigned_vectors(),
    ))
}

pub fn exhaustive_integer_vector_triple_gen() -> It<(IntegerVector, IntegerVector, IntegerVector)> {
    Box::new(exhaustive_triples_from_single(exhaustive_integer_vectors()))
}

pub fn exhaustive_integer_vector_pair_gen_var_1() -> It<(IntegerVector, IntegerVector)> {
    exhaustive_tuples_by_dimension(|dimension| {
        Box::new(exhaustive_pairs_from_single(
            exhaustive_integer_vectors_with_dimension(dimension),
        ))
    })
}

pub fn exhaustive_integer_vector_integer_vector_integer_triple_gen_var_1()
-> It<(IntegerVector, IntegerVector, Integer)> {
    exhaustive_tuples_by_dimension(|dimension| {
        Box::new(
            exhaustive_pairs(
                exhaustive_pairs_from_single(exhaustive_integer_vectors_with_dimension(dimension)),
                exhaustive_integers(),
            )
            .map(|((v, w), c)| (v, w, c)),
        )
    })
}

pub fn exhaustive_integer_vector_integer_vector_integer_unsigned_quadruple_gen_var_1()
-> It<(IntegerVector, IntegerVector, Integer, u64)> {
    Box::new(
        exhaustive_pairs_big_tiny(
            exhaustive_integer_vector_integer_vector_integer_triple_gen_var_1(),
            exhaustive_unsigneds::<u64>(),
        )
        .map(|((v, w, c), bits)| (v, w, c, bits)),
    )
}

pub fn exhaustive_integer_vector_triple_gen_var_1()
-> It<(IntegerVector, IntegerVector, IntegerVector)> {
    exhaustive_tuples_by_dimension(|dimension| {
        Box::new(exhaustive_triples_from_single(
            exhaustive_integer_vectors_with_dimension(dimension),
        ))
    })
}

pub fn exhaustive_integer_vector_pair_gen_var_2() -> It<(IntegerVector, IntegerVector)> {
    Box::new(exhaustive_pairs_from_single(
        exhaustive_integer_vectors_with_dimension(3),
    ))
}

pub fn exhaustive_integer_vector_triple_gen_var_2()
-> It<(IntegerVector, IntegerVector, IntegerVector)> {
    Box::new(exhaustive_triples_from_single(
        exhaustive_integer_vectors_with_dimension(3),
    ))
}

// -- NaturalMatrix --

pub fn exhaustive_natural_matrix_gen() -> It<NaturalMatrix> {
    Box::new(exhaustive_natural_matrices())
}

// Each matrix paired with each pair of its column indices. A matrix has finitely many, so this
// reaches every triple exactly once.
pub fn exhaustive_natural_matrix_unsigned_unsigned_triple_gen_var_4()
-> It<(NaturalMatrix, u64, u64)> {
    Box::new(exhaustive_natural_matrix_gen().flat_map(|m| {
        let n = m.width();
        let pairs: Vec<(u64, u64)> = (0..n).flat_map(|i| (0..n).map(move |j| (i, j))).collect();
        pairs.into_iter().map(move |(i, j)| (m.clone(), i, j))
    }))
}

// Each matrix paired with each pair of its row indices. A matrix has finitely many, so this reaches
// every triple exactly once.
pub fn exhaustive_natural_matrix_unsigned_unsigned_triple_gen_var_3()
-> It<(NaturalMatrix, u64, u64)> {
    Box::new(exhaustive_natural_matrix_gen().flat_map(|m| {
        let n = m.height();
        let pairs: Vec<(u64, u64)> = (0..n).flat_map(|i| (0..n).map(move |j| (i, j))).collect();
        pairs.into_iter().map(move |(i, j)| (m.clone(), i, j))
    }))
}

// Each matrix paired with each of its windows. A matrix has finitely many, so this reaches every
// tuple exactly once.
pub fn exhaustive_natural_matrix_unsigned_unsigned_unsigned_unsigned_quintuple_gen_var_1()
-> It<(NaturalMatrix, u64, u64, u64, u64)> {
    Box::new(exhaustive_natural_matrix_gen().flat_map(|m| {
        exhaustive_window_bounds(m.height(), m.width())
            .map(move |(r1, r2, c1, c2)| (m.clone(), r1, r2, c1, c2))
    }))
}

// Each pair of matrices with each position at which the second fits in the first. A pair has
// finitely many, so this reaches every tuple exactly once.
pub fn exhaustive_natural_matrix_natural_matrix_unsigned_unsigned_quadruple_gen_var_1()
-> It<(NaturalMatrix, NaturalMatrix, u64, u64)> {
    Box::new(exhaustive_natural_matrix_pair_gen().flat_map(|(m, w)| {
        let (height, width) = (m.height(), m.width());
        let (window_height, window_width) = (w.height(), w.width());
        let positions: Vec<(u64, u64)> = if window_height <= height && window_width <= width {
            (0..=height - window_height)
                .flat_map(|i| (0..=width - window_width).map(move |j| (i, j)))
                .collect()
        } else {
            Vec::new()
        };
        positions
            .into_iter()
            .map(move |(i, j)| (m.clone(), w.clone(), i, j))
    }))
}

pub fn exhaustive_natural_matrix_unsigned_pair_gen() -> It<(NaturalMatrix, u64)> {
    Box::new(exhaustive_pairs_big_tiny(
        exhaustive_natural_matrices(),
        primitive_int_increasing_inclusive_range(0, 19),
    ))
}

pub fn exhaustive_natural_matrix_unsigned_pair_gen_var_7() -> It<(NaturalMatrix, u64)> {
    Box::new(exhaustive_pairs_big_tiny(
        exhaustive_natural_square_matrices(),
        primitive_int_increasing_inclusive_range(0, 19),
    ))
}

pub fn exhaustive_integer_matrix_unsigned_pair_gen() -> It<(IntegerMatrix, u64)> {
    Box::new(exhaustive_pairs_big_tiny(
        exhaustive_integer_matrices(),
        primitive_int_increasing_inclusive_range(0, 19),
    ))
}

pub fn exhaustive_integer_matrix_unsigned_pair_gen_var_5() -> It<(IntegerMatrix, u64)> {
    Box::new(exhaustive_pairs_big_tiny(
        exhaustive_integer_square_matrices(),
        primitive_int_increasing_inclusive_range(0, 19),
    ))
}

pub fn exhaustive_natural_matrix_unsigned_pair_gen_var_1<T: PrimitiveUnsigned>()
-> It<(NaturalMatrix, T)> {
    Box::new(exhaustive_pairs(
        exhaustive_natural_matrices(),
        exhaustive_unsigneds(),
    ))
}

pub fn exhaustive_natural_matrix_unsigned_pair_gen_var_5<T: PrimitiveUnsigned>()
-> It<(NaturalMatrix, T)> {
    Box::new(exhaustive_pairs_big_tiny(
        exhaustive_natural_matrices(),
        exhaustive_unsigneds(),
    ))
}

pub fn exhaustive_natural_matrix_signed_pair_gen_var_1<T: PrimitiveSigned>()
-> It<(NaturalMatrix, T)> {
    Box::new(exhaustive_pairs_big_tiny(
        exhaustive_natural_matrices(),
        exhaustive_signeds(),
    ))
}

pub fn exhaustive_natural_matrix_unsigned_rounding_mode_triple_gen_var_1<T: PrimitiveUnsigned>()
-> It<(NaturalMatrix, T, RoundingMode)>
where
    NaturalMatrix: Shl<T, Output = NaturalMatrix>,
{
    Box::new(
        lex_pairs(
            exhaustive_pairs_big_tiny(exhaustive_natural_matrices(), exhaustive_unsigneds::<T>()),
            exhaustive_rounding_modes(),
        )
        .map(|((v, i), rm)| (if rm == Exact { v << i } else { v }, i, rm)),
    )
}

pub fn exhaustive_natural_matrix_signed_rounding_mode_triple_gen_var_1<T: PrimitiveSigned>()
-> It<(NaturalMatrix, T, RoundingMode)>
where
    NaturalMatrix: Shr<T, Output = NaturalMatrix>,
{
    Box::new(
        lex_pairs(
            exhaustive_pairs_big_tiny(exhaustive_natural_matrices(), exhaustive_signeds::<T>()),
            exhaustive_rounding_modes(),
        )
        .map(|((v, i), rm)| {
            (
                if i < T::ZERO && rm == Exact {
                    v >> i
                } else {
                    v
                },
                i,
                rm,
            )
        }),
    )
}

pub fn exhaustive_natural_matrix_signed_rounding_mode_triple_gen_var_2<T: PrimitiveSigned>()
-> It<(NaturalMatrix, T, RoundingMode)>
where
    NaturalMatrix: Shl<T, Output = NaturalMatrix>,
{
    Box::new(
        lex_pairs(
            exhaustive_pairs_big_tiny(exhaustive_natural_matrices(), exhaustive_signeds::<T>()),
            exhaustive_rounding_modes(),
        )
        .map(|((v, i), rm)| {
            (
                if i > T::ZERO && rm == Exact {
                    v << i
                } else {
                    v
                },
                i,
                rm,
            )
        }),
    )
}

pub fn exhaustive_integer_matrix_unsigned_pair_gen_var_1<T: PrimitiveUnsigned>()
-> It<(IntegerMatrix, T)> {
    Box::new(exhaustive_pairs(
        exhaustive_integer_matrices(),
        exhaustive_unsigneds(),
    ))
}

pub fn exhaustive_integer_matrix_unsigned_pair_gen_var_4<T: PrimitiveUnsigned>()
-> It<(IntegerMatrix, T)> {
    Box::new(exhaustive_pairs_big_tiny(
        exhaustive_integer_matrices(),
        exhaustive_unsigneds(),
    ))
}

pub fn exhaustive_integer_matrix_signed_pair_gen_var_1<T: PrimitiveSigned>()
-> It<(IntegerMatrix, T)> {
    Box::new(exhaustive_pairs_big_tiny(
        exhaustive_integer_matrices(),
        exhaustive_signeds(),
    ))
}

pub fn exhaustive_integer_matrix_unsigned_rounding_mode_triple_gen_var_1<T: PrimitiveUnsigned>()
-> It<(IntegerMatrix, T, RoundingMode)>
where
    IntegerMatrix: Shl<T, Output = IntegerMatrix>,
{
    Box::new(
        lex_pairs(
            exhaustive_pairs_big_tiny(exhaustive_integer_matrices(), exhaustive_unsigneds::<T>()),
            exhaustive_rounding_modes(),
        )
        .map(|((v, i), rm)| (if rm == Exact { v << i } else { v }, i, rm)),
    )
}

pub fn exhaustive_integer_matrix_signed_rounding_mode_triple_gen_var_1<T: PrimitiveSigned>()
-> It<(IntegerMatrix, T, RoundingMode)>
where
    IntegerMatrix: Shr<T, Output = IntegerMatrix>,
{
    Box::new(
        lex_pairs(
            exhaustive_pairs_big_tiny(exhaustive_integer_matrices(), exhaustive_signeds::<T>()),
            exhaustive_rounding_modes(),
        )
        .map(|((v, i), rm)| {
            (
                if i < T::ZERO && rm == Exact {
                    v >> i
                } else {
                    v
                },
                i,
                rm,
            )
        }),
    )
}

pub fn exhaustive_integer_matrix_signed_rounding_mode_triple_gen_var_2<T: PrimitiveSigned>()
-> It<(IntegerMatrix, T, RoundingMode)>
where
    IntegerMatrix: Shl<T, Output = IntegerMatrix>,
{
    Box::new(
        lex_pairs(
            exhaustive_pairs_big_tiny(exhaustive_integer_matrices(), exhaustive_signeds::<T>()),
            exhaustive_rounding_modes(),
        )
        .map(|((v, i), rm)| {
            (
                if i > T::ZERO && rm == Exact {
                    v << i
                } else {
                    v
                },
                i,
                rm,
            )
        }),
    )
}

pub fn exhaustive_natural_matrix_natural_pair_gen_var_1() -> It<(NaturalMatrix, Natural)> {
    Box::new(exhaustive_pairs(
        exhaustive_natural_matrices(),
        exhaustive_positive_naturals(),
    ))
}

pub fn exhaustive_natural_matrix_natural_pair_gen_var_7() -> It<(NaturalMatrix, Natural)> {
    Box::new(exhaustive_natural_matrix_natural_pair_gen_var_1().map(|(a, c)| (a * &c, c)))
}

pub fn exhaustive_natural_matrix_natural_pair_gen_var_2() -> It<(NaturalMatrix, Natural)> {
    Box::new(
        exhaustive_pairs(exhaustive_natural_matrices(), exhaustive_naturals()).map(|(a, m)| {
            let m = a.elements.iter().max().cloned().unwrap_or_default() + m + Natural::ONE;
            (a, m)
        }),
    )
}

pub fn exhaustive_natural_matrix_natural_pair_gen_var_10() -> It<(NaturalMatrix, Natural)> {
    Box::new(
        exhaustive_natural_matrix_natural_pair_gen_var_2()
            .filter(|(a, _)| a.width() == a.height() + 1),
    )
}

pub fn exhaustive_natural_matrix_natural_pair_gen_var_8() -> It<(NaturalMatrix, Natural)> {
    Box::new(exhaustive_natural_matrix_natural_pair_gen_var_2().filter(|(_, m)| *m > 2u32))
}

pub fn exhaustive_natural_matrix_natural_pair_gen_var_3() -> It<(NaturalMatrix, Natural)> {
    Box::new(
        exhaustive_pairs(exhaustive_natural_square_matrices(), exhaustive_naturals()).map(
            |(a, m)| {
                let m = a.elements.iter().max().cloned().unwrap_or_default() + m + Natural::ONE;
                (a, m)
            },
        ),
    )
}

pub fn exhaustive_natural_matrix_natural_pair_gen_var_9() -> It<(NaturalMatrix, Natural)> {
    Box::new(exhaustive_natural_matrix_natural_pair_gen_var_3().filter(|(a, _)| a.height() <= 8))
}

pub fn exhaustive_natural_matrix_unsigned_unsigned_natural_quadruple_gen_var_1()
-> It<(NaturalMatrix, u64, u64, Natural)> {
    Box::new(
        exhaustive_natural_matrix_natural_pair_gen_var_3()
            .flat_map(|(a, x)| square_matrix_positions_with(a, x)),
    )
}

// A matrix, a scalar, and a power of 2 that every element and the scalar are less than.
pub fn exhaustive_natural_matrix_natural_unsigned_triple_gen_var_1()
-> It<(NaturalMatrix, Natural, u64)> {
    Box::new(
        exhaustive_pairs_big_tiny(
            exhaustive_pairs(exhaustive_natural_matrices(), exhaustive_naturals()),
            exhaustive_unsigneds::<u64>(),
        )
        .map(|((a, c), pow)| {
            let bits = a
                .elements
                .iter()
                .chain(core::iter::once(&c))
                .map(SignificantBits::significant_bits)
                .max()
                .unwrap_or(0);
            (a, c, pow + bits)
        }),
    )
}

pub fn exhaustive_natural_matrix_unsigned_natural_unsigned_quadruple_gen_var_1()
-> It<(NaturalMatrix, u64, Natural, u64)> {
    Box::new(
        exhaustive_natural_matrix_natural_unsigned_triple_gen_var_1()
            .filter(|(a, _, _)| a.height() == a.width())
            .flat_map(|(a, d, m)| (0..a.height()).map(move |r| (a.clone(), r, d.clone(), m))),
    )
}

// A matrix, a scalar, and a modulus that every element and the scalar are less than.
pub fn exhaustive_natural_matrix_natural_natural_triple_gen_var_1()
-> It<(NaturalMatrix, Natural, Natural)> {
    Box::new(
        exhaustive_pairs(
            exhaustive_pairs(exhaustive_natural_matrices(), exhaustive_naturals()),
            exhaustive_naturals(),
        )
        .map(|((a, c), k)| {
            let max = a.elements.iter().chain(core::iter::once(&c)).max().cloned();
            let m = max.unwrap_or_default() + k + Natural::ONE;
            (a, c, m)
        }),
    )
}

pub fn exhaustive_natural_matrix_unsigned_natural_natural_quadruple_gen_var_1()
-> It<(NaturalMatrix, u64, Natural, Natural)> {
    Box::new(
        exhaustive_natural_matrix_natural_natural_triple_gen_var_1()
            .filter(|(a, _, _)| a.height() == a.width())
            .flat_map(|(a, d, m)| {
                (0..a.height()).map(move |r| (a.clone(), r, d.clone(), m.clone()))
            }),
    )
}

// Pairs of matrices of the same shape and a power of 2 that every element is less than.
pub fn exhaustive_natural_matrix_natural_matrix_unsigned_triple_gen_var_1()
-> It<(NaturalMatrix, NaturalMatrix, u64)> {
    fn ys((height, width): (u64, u64)) -> It<(NaturalMatrix, NaturalMatrix, u64)> {
        Box::new(
            exhaustive_pairs(
                exhaustive_pairs_from_single(exhaustive_natural_matrices_with_dimensions(
                    height, width,
                )),
                exhaustive_unsigneds::<u64>(),
            )
            .map(|((a, b), pow)| {
                let bits = a
                    .elements
                    .iter()
                    .chain(&b.elements)
                    .map(SignificantBits::significant_bits)
                    .max()
                    .unwrap_or(0);
                (a, b, pow + bits)
            }),
        )
    }
    Box::new(
        exhaustive_dependent_pairs_from_fn(
            Box::new(exhaustive_pairs_from_single(exhaustive_unsigneds::<u64>())),
            ys,
        )
        .map(|(_, t)| t),
    )
}

// Triples of matrices of the same shape and a power of 2 that every element is less than.
pub fn exhaustive_natural_matrix_natural_matrix_natural_matrix_unsigned_quadruple_gen_var_1()
-> It<(NaturalMatrix, NaturalMatrix, NaturalMatrix, u64)> {
    fn ys((height, width): (u64, u64)) -> It<(NaturalMatrix, NaturalMatrix, NaturalMatrix, u64)> {
        Box::new(
            exhaustive_pairs(
                exhaustive_triples_from_single(exhaustive_natural_matrices_with_dimensions(
                    height, width,
                )),
                exhaustive_unsigneds::<u64>(),
            )
            .map(|((a, b, c), pow)| {
                let bits = a
                    .elements
                    .iter()
                    .chain(&b.elements)
                    .chain(&c.elements)
                    .map(SignificantBits::significant_bits)
                    .max()
                    .unwrap_or(0);
                (a, b, c, pow + bits)
            }),
        )
    }
    Box::new(
        exhaustive_dependent_pairs_from_fn(
            Box::new(exhaustive_pairs_from_single(exhaustive_unsigneds::<u64>())),
            ys,
        )
        .map(|(_, t)| t),
    )
}

// Pairs of matrices of the same shape and a modulus that every element is less than.
pub fn exhaustive_natural_matrix_natural_matrix_natural_triple_gen_var_1()
-> It<(NaturalMatrix, NaturalMatrix, Natural)> {
    fn ys((height, width): (u64, u64)) -> It<(NaturalMatrix, NaturalMatrix, Natural)> {
        Box::new(
            exhaustive_pairs(
                exhaustive_pairs_from_single(exhaustive_natural_matrices_with_dimensions(
                    height, width,
                )),
                exhaustive_naturals(),
            )
            .map(|((a, b), k)| {
                let max = a.elements.iter().chain(&b.elements).max().cloned();
                let m = max.unwrap_or_default() + k + Natural::ONE;
                (a, b, m)
            }),
        )
    }
    Box::new(
        exhaustive_dependent_pairs_from_fn(
            Box::new(exhaustive_pairs_from_single(exhaustive_unsigneds::<u64>())),
            ys,
        )
        .map(|(_, t)| t),
    )
}

pub fn exhaustive_natural_matrix_natural_matrix_natural_triple_gen_var_2()
-> It<(NaturalMatrix, NaturalMatrix, Natural)> {
    Box::new(
        exhaustive_pairs(
            exhaustive_natural_matrix_pair_gen_var_4(),
            exhaustive_naturals(),
        )
        .map(|((a, b), k)| {
            let max = a.elements.iter().chain(&b.elements).max().cloned();
            let m = max.unwrap_or_default() + k + Natural::ONE;
            (a, b, m)
        }),
    )
}

pub fn exhaustive_natural_matrix_natural_matrix_natural_triple_gen_var_3()
-> It<(NaturalMatrix, NaturalMatrix, Natural)> {
    Box::new(
        exhaustive_pairs(exhaustive_natural_matrix_pair_gen(), exhaustive_naturals()).map(
            |((a, b), k)| {
                let max = a.elements.iter().chain(&b.elements).max().cloned();
                let m = max.unwrap_or_default() + k + Natural::ONE;
                (a, b, m)
            },
        ),
    )
}

// The large primes of `LARGE_PRIMES`, interleaved with the primes that fit in a `u64`.
fn exhaustive_prime_naturals() -> It<Natural> {
    Box::new(
        LARGE_PRIMES
            .iter()
            .map(|p| Natural::from_str(p).unwrap())
            .interleave(exhaustive_unsigned_gen_var_28::<u64>().map(Natural::from)),
    )
}

// Matrices with their elements less than a prime m, and m.
pub fn exhaustive_natural_matrix_natural_pair_gen_var_5() -> It<(NaturalMatrix, Natural)> {
    fn ys(((height, width), m): ((u64, u64), Natural)) -> It<NaturalMatrix> {
        Box::new(exhaustive_natural_matrices_with_dimensions_from_iterator(
            height,
            width,
            exhaustive_natural_range(Natural::ZERO, m),
        ))
    }
    Box::new(
        exhaustive_dependent_pairs_from_fn_balanced(
            Box::new(exhaustive_pairs(
                exhaustive_pairs_from_single(exhaustive_unsigneds::<u64>()),
                exhaustive_prime_naturals(),
            )),
            ys,
        )
        .map(|((_, m), a)| (a, m)),
    )
}

// Square matrices with their elements less than a prime m, and m.
pub fn exhaustive_natural_matrix_natural_pair_gen_var_6() -> It<(NaturalMatrix, Natural)> {
    fn ys((n, m): (u64, Natural)) -> It<NaturalMatrix> {
        Box::new(exhaustive_natural_matrices_with_dimensions_from_iterator(
            n,
            n,
            exhaustive_natural_range(Natural::ZERO, m),
        ))
    }
    Box::new(
        exhaustive_dependent_pairs_from_fn_balanced(
            Box::new(exhaustive_pairs(
                exhaustive_unsigneds::<u64>(),
                exhaustive_prime_naturals(),
            )),
            ys,
        )
        .map(|((_, m), a)| (a, m)),
    )
}

// Pairs of matrices of the same height, with their elements less than a prime m, and m.
pub fn exhaustive_natural_matrix_natural_matrix_natural_triple_gen_var_5()
-> It<(NaturalMatrix, NaturalMatrix, Natural)> {
    fn ys(((h, w, k), m): ((u64, u64, u64), Natural)) -> It<(NaturalMatrix, NaturalMatrix)> {
        Box::new(exhaustive_pairs(
            exhaustive_natural_matrices_with_dimensions_from_iterator(
                h,
                w,
                exhaustive_natural_range(Natural::ZERO, m.clone()),
            ),
            exhaustive_natural_matrices_with_dimensions_from_iterator(
                h,
                k,
                exhaustive_natural_range(Natural::ZERO, m),
            ),
        ))
    }
    Box::new(
        exhaustive_dependent_pairs_from_fn_balanced(
            Box::new(exhaustive_pairs(
                exhaustive_triples_from_single(exhaustive_unsigneds::<u64>()),
                exhaustive_prime_naturals(),
            )),
            ys,
        )
        .map(|((_, m), (a, b))| (a, b, m)),
    )
}

// Pairs of matrices of the same height, with their elements less than a prime m, such that the
// system with the first as its matrix and the second as its right-hand side has a solution modulo
// m, and m.
pub fn exhaustive_natural_matrix_natural_matrix_natural_triple_gen_var_6()
-> It<(NaturalMatrix, NaturalMatrix, Natural)> {
    Box::new(
        exhaustive_natural_matrix_natural_matrix_natural_triple_gen_var_5()
            .filter(|(a, b, m)| natural_matrix_mod_solve_naive(a, b, m).is_some()),
    )
}

// Square matrices, matrices of the same height, and a modulus that every element is less than and
// that the diagonal elements of the square matrix are coprime to.
pub fn exhaustive_natural_matrix_natural_matrix_natural_triple_gen_var_4()
-> It<(NaturalMatrix, NaturalMatrix, Natural)> {
    fn ys((n, k): (u64, u64)) -> It<(NaturalMatrix, NaturalMatrix)> {
        Box::new(exhaustive_pairs(
            exhaustive_natural_matrices_with_dimensions(n, n),
            exhaustive_natural_matrices_with_dimensions(n, k),
        ))
    }
    Box::new(
        exhaustive_pairs(
            exhaustive_dependent_pairs_from_fn_balanced(
                Box::new(exhaustive_pairs_from_single(exhaustive_unsigneds::<u64>())),
                ys,
            ),
            exhaustive_naturals(),
        )
        .filter_map(|((_, (a, b)), k)| {
            let max = a.elements.iter().chain(&b.elements).max().cloned();
            let m = max.unwrap_or_default() + k + Natural::ONE;
            let n = usize::exact_from(a.height());
            if a.elements.iter().step_by(n + 1).all(|x| x.coprime_with(&m)) {
                Some((a, b, m))
            } else {
                None
            }
        }),
    )
}

// Triples of matrices of the same shape and a modulus that every element is less than.
pub fn exhaustive_natural_matrix_natural_matrix_natural_matrix_natural_quadruple_gen_var_1()
-> It<(NaturalMatrix, NaturalMatrix, NaturalMatrix, Natural)> {
    fn ys(
        (height, width): (u64, u64),
    ) -> It<(NaturalMatrix, NaturalMatrix, NaturalMatrix, Natural)> {
        Box::new(
            exhaustive_pairs(
                exhaustive_triples_from_single(exhaustive_natural_matrices_with_dimensions(
                    height, width,
                )),
                exhaustive_naturals(),
            )
            .map(|((a, b, c), k)| {
                let max = a
                    .elements
                    .iter()
                    .chain(&b.elements)
                    .chain(&c.elements)
                    .max()
                    .cloned();
                let m = max.unwrap_or_default() + k + Natural::ONE;
                (a, b, c, m)
            }),
        )
    }
    Box::new(
        exhaustive_dependent_pairs_from_fn(
            Box::new(exhaustive_pairs_from_single(exhaustive_unsigneds::<u64>())),
            ys,
        )
        .map(|(_, t)| t),
    )
}

pub fn exhaustive_integer_matrix_natural_pair_gen_var_1() -> It<(IntegerMatrix, Natural)> {
    Box::new(exhaustive_pairs(
        exhaustive_integer_matrices(),
        exhaustive_positive_naturals(),
    ))
}

pub fn exhaustive_integer_matrix_integer_pair_gen_var_1() -> It<(IntegerMatrix, Integer)> {
    Box::new(exhaustive_pairs(
        exhaustive_integer_matrices(),
        exhaustive_nonzero_integers(),
    ))
}

pub fn exhaustive_integer_matrix_integer_pair_gen_var_2() -> It<(IntegerMatrix, Integer)> {
    Box::new(exhaustive_integer_matrix_integer_pair_gen_var_1().map(|(a, c)| (a * &c, c)))
}

pub fn exhaustive_natural_matrix_unsigned_matrix_pair_gen<T: PrimitiveUnsigned>()
-> It<(NaturalMatrix, UnsignedMatrix<T>)> {
    Box::new(exhaustive_pairs(
        exhaustive_natural_matrices(),
        exhaustive_unsigned_matrices(),
    ))
}

pub fn exhaustive_integer_matrix_unsigned_matrix_pair_gen<T: PrimitiveUnsigned>()
-> It<(IntegerMatrix, UnsignedMatrix<T>)> {
    Box::new(exhaustive_pairs(
        exhaustive_integer_matrices(),
        exhaustive_unsigned_matrices(),
    ))
}

pub fn exhaustive_natural_matrix_gen_var_1() -> It<NaturalMatrix> {
    Box::new(exhaustive_natural_square_matrices())
}

pub fn exhaustive_natural_matrix_unsigned_unsigned_triple_gen_var_6()
-> It<(NaturalMatrix, u64, u64)> {
    Box::new(exhaustive_natural_matrix_gen_var_1().flat_map(square_matrix_positions))
}

pub fn exhaustive_natural_matrix_gen_var_2() -> It<NaturalMatrix> {
    Box::new(exhaustive_natural_matrix_gen_var_1().filter(|a| a.height() <= 8))
}

pub fn exhaustive_natural_matrix_pair_gen() -> It<(NaturalMatrix, NaturalMatrix)> {
    Box::new(exhaustive_pairs_from_single(exhaustive_natural_matrix_gen()))
}

pub fn exhaustive_natural_matrix_natural_pair_gen() -> It<(NaturalMatrix, Natural)> {
    Box::new(exhaustive_pairs(
        exhaustive_natural_matrices(),
        exhaustive_naturals(),
    ))
}

pub fn exhaustive_natural_matrix_triple_gen() -> It<(NaturalMatrix, NaturalMatrix, NaturalMatrix)> {
    Box::new(exhaustive_triples_from_single(
        exhaustive_natural_matrix_gen(),
    ))
}

// Pairs of matrices of the same shape: every shape, and for each shape every pair of matrices of
// that shape.
pub fn exhaustive_natural_matrix_pair_gen_var_1() -> It<(NaturalMatrix, NaturalMatrix)> {
    fn ys((height, width): (u64, u64)) -> It<(NaturalMatrix, NaturalMatrix)> {
        Box::new(exhaustive_pairs_from_single(
            exhaustive_natural_matrices_with_dimensions(height, width),
        ))
    }
    Box::new(
        exhaustive_dependent_pairs_from_fn(
            Box::new(exhaustive_pairs_from_single(exhaustive_unsigneds::<u64>())),
            ys,
        )
        .map(|(_, p)| p),
    )
}

pub fn exhaustive_natural_matrix_natural_matrix_natural_triple_gen_var_7()
-> It<(NaturalMatrix, NaturalMatrix, Natural)> {
    Box::new(
        exhaustive_pairs(
            exhaustive_natural_matrix_pair_gen_var_1(),
            exhaustive_naturals(),
        )
        .map(|((a, b), c)| (a, b, c)),
    )
}

// The modulus is the largest input plus 1 plus a free `Natural`, so that no quadruple is generated
// twice.
pub fn exhaustive_natural_matrix_natural_matrix_natural_natural_quadruple_gen_var_1()
-> It<(NaturalMatrix, NaturalMatrix, Natural, Natural)> {
    Box::new(
        exhaustive_pairs(
            exhaustive_natural_matrix_natural_matrix_natural_triple_gen_var_7(),
            exhaustive_naturals(),
        )
        .map(|((v, w, c), k)| {
            let m = v
                .elements
                .iter()
                .chain(&w.elements)
                .chain(core::iter::once(&c))
                .max()
                .unwrap()
                + k
                + Natural::ONE;
            (v, w, c, m)
        }),
    )
}

pub fn exhaustive_natural_matrix_natural_matrix_natural_unsigned_quadruple_gen_var_1()
-> It<(NaturalMatrix, NaturalMatrix, Natural, u64)> {
    Box::new(
        exhaustive_pairs(
            exhaustive_natural_matrix_natural_matrix_natural_triple_gen_var_7(),
            exhaustive_unsigneds::<u64>(),
        )
        .map(|((v, w, c), pow)| {
            let bits = v
                .elements
                .iter()
                .chain(&w.elements)
                .map(SignificantBits::significant_bits)
                .max()
                .unwrap_or(0)
                .max(c.significant_bits());
            (v, w, c, pow + bits)
        }),
    )
}

// Pairs of matrices of the same width: every triple of two heights and a width, and for each triple
// every pair of matrices of those shapes.
pub fn exhaustive_natural_matrix_pair_gen_var_2() -> It<(NaturalMatrix, NaturalMatrix)> {
    fn ys((h1, h2, width): (u64, u64, u64)) -> It<(NaturalMatrix, NaturalMatrix)> {
        Box::new(exhaustive_pairs(
            exhaustive_natural_matrices_with_dimensions(h1, width),
            exhaustive_natural_matrices_with_dimensions(h2, width),
        ))
    }
    Box::new(
        exhaustive_dependent_pairs_from_fn(
            Box::new(exhaustive_triples_from_single(exhaustive_unsigneds::<u64>())),
            ys,
        )
        .map(|(_, p)| p),
    )
}

// Pairs of matrices that can be multiplied: the width of the first is the height of the second.
pub fn exhaustive_natural_matrix_pair_gen_var_4() -> It<(NaturalMatrix, NaturalMatrix)> {
    fn ys((height, inner, width): (u64, u64, u64)) -> It<(NaturalMatrix, NaturalMatrix)> {
        Box::new(exhaustive_pairs(
            exhaustive_natural_matrices_with_dimensions(height, inner),
            exhaustive_natural_matrices_with_dimensions(inner, width),
        ))
    }
    Box::new(
        exhaustive_dependent_pairs_from_fn(
            Box::new(exhaustive_triples_from_single(exhaustive_unsigneds::<u64>())),
            ys,
        )
        .map(|(_, p)| p),
    )
}

// Pairs of matrices that can be multiplied, where every element fits in a small `fmpz`: it has at
// most `Limb::WIDTH - 2` significant bits.
pub fn exhaustive_natural_matrix_pair_gen_var_5() -> It<(NaturalMatrix, NaturalMatrix)> {
    fn ys((height, inner, width): (u64, u64, u64)) -> It<(NaturalMatrix, NaturalMatrix)> {
        Box::new(exhaustive_pairs(
            exhaustive_natural_matrices_with_dimensions(height, inner),
            exhaustive_natural_matrices_with_dimensions(inner, width),
        ))
    }
    Box::new(
        exhaustive_dependent_pairs_from_fn(
            Box::new(exhaustive_triples_from_single(exhaustive_unsigneds::<u64>())),
            ys,
        )
        .map(|(_, p)| p)
        .filter(|(a, b)| {
            a.elements
                .iter()
                .chain(&b.elements)
                .all(|x| x.significant_bits() <= Limb::WIDTH - 2)
        }),
    )
}

// Pairs of matrices that can be multiplied, where every element fits in a double limb.
pub fn exhaustive_natural_matrix_pair_gen_var_6() -> It<(NaturalMatrix, NaturalMatrix)> {
    fn ys((height, inner, width): (u64, u64, u64)) -> It<(NaturalMatrix, NaturalMatrix)> {
        Box::new(exhaustive_pairs(
            exhaustive_natural_matrices_with_dimensions(height, inner),
            exhaustive_natural_matrices_with_dimensions(inner, width),
        ))
    }
    Box::new(
        exhaustive_dependent_pairs_from_fn(
            Box::new(exhaustive_triples_from_single(exhaustive_unsigneds::<u64>())),
            ys,
        )
        .map(|(_, p)| p)
        .filter(|(a, b)| {
            a.elements
                .iter()
                .chain(&b.elements)
                .all(|x| x.significant_bits() <= Limb::WIDTH << 1)
        }),
    )
}

// Pairs of matrices of the same height: every triple of a height and two widths, and for each
// triple every pair of matrices of those shapes.
pub fn exhaustive_natural_matrix_pair_gen_var_3() -> It<(NaturalMatrix, NaturalMatrix)> {
    fn ys((height, w1, w2): (u64, u64, u64)) -> It<(NaturalMatrix, NaturalMatrix)> {
        Box::new(exhaustive_pairs(
            exhaustive_natural_matrices_with_dimensions(height, w1),
            exhaustive_natural_matrices_with_dimensions(height, w2),
        ))
    }
    Box::new(
        exhaustive_dependent_pairs_from_fn(
            Box::new(exhaustive_triples_from_single(exhaustive_unsigneds::<u64>())),
            ys,
        )
        .map(|(_, p)| p),
    )
}

// A matrix and a vector whose dimension is the height of the matrix.
pub fn exhaustive_natural_matrix_natural_vector_pair_gen_var_2()
-> It<(NaturalMatrix, NaturalVector)> {
    fn ys((height, width): (u64, u64)) -> It<(NaturalMatrix, NaturalVector)> {
        Box::new(exhaustive_pairs(
            exhaustive_natural_matrices_with_dimensions(height, width),
            exhaustive_natural_vectors_with_dimension(height),
        ))
    }
    Box::new(
        exhaustive_dependent_pairs_from_fn(
            Box::new(exhaustive_pairs_from_single(exhaustive_unsigneds::<u64>())),
            ys,
        )
        .map(|(_, p)| p),
    )
}

// A matrix, a vector whose dimension is the height of the matrix, and a modulus that every element
// is less than.
pub fn exhaustive_natural_matrix_natural_vector_natural_triple_gen_var_2()
-> It<(NaturalMatrix, NaturalVector, Natural)> {
    Box::new(
        exhaustive_pairs(
            exhaustive_natural_matrix_natural_vector_pair_gen_var_2(),
            exhaustive_naturals(),
        )
        .map(|((a, v), k)| {
            let max = a.elements.iter().chain(&v.elements).max().cloned();
            let m = max.unwrap_or_default() + k + Natural::ONE;
            (a, v, m)
        }),
    )
}

// A matrix, a vector whose dimension is the height of the matrix, and a power of 2 that every
// element is less than.
pub fn exhaustive_natural_matrix_natural_vector_unsigned_triple_gen_var_2()
-> It<(NaturalMatrix, NaturalVector, u64)> {
    Box::new(
        exhaustive_pairs_big_tiny(
            exhaustive_natural_matrix_natural_vector_pair_gen_var_2(),
            exhaustive_unsigneds::<u64>(),
        )
        .map(|((a, v), pow)| {
            let bits = a
                .elements
                .iter()
                .chain(&v.elements)
                .map(SignificantBits::significant_bits)
                .max()
                .unwrap_or(0);
            (a, v, pow + bits)
        }),
    )
}

// A matrix and a vector whose dimension is the width of the matrix.
pub fn exhaustive_natural_matrix_natural_vector_pair_gen_var_1()
-> It<(NaturalMatrix, NaturalVector)> {
    fn ys((height, width): (u64, u64)) -> It<(NaturalMatrix, NaturalVector)> {
        Box::new(exhaustive_pairs(
            exhaustive_natural_matrices_with_dimensions(height, width),
            exhaustive_natural_vectors_with_dimension(width),
        ))
    }
    Box::new(
        exhaustive_dependent_pairs_from_fn(
            Box::new(exhaustive_pairs_from_single(exhaustive_unsigneds::<u64>())),
            ys,
        )
        .map(|(_, p)| p),
    )
}

// A matrix, a vector whose dimension is the width of the matrix, and a modulus that every element
// is less than.
pub fn exhaustive_natural_matrix_natural_vector_natural_triple_gen_var_1()
-> It<(NaturalMatrix, NaturalVector, Natural)> {
    Box::new(
        exhaustive_pairs(
            exhaustive_natural_matrix_natural_vector_pair_gen_var_1(),
            exhaustive_naturals(),
        )
        .map(|((a, v), k)| {
            let max = a.elements.iter().chain(&v.elements).max().cloned();
            let m = max.unwrap_or_default() + k + Natural::ONE;
            (a, v, m)
        }),
    )
}

// A matrix, a vector whose dimension is the width of the matrix, and a power of 2 that every
// element is less than.
pub fn exhaustive_natural_matrix_natural_vector_unsigned_triple_gen_var_1()
-> It<(NaturalMatrix, NaturalVector, u64)> {
    Box::new(
        exhaustive_pairs_big_tiny(
            exhaustive_natural_matrix_natural_vector_pair_gen_var_1(),
            exhaustive_unsigneds::<u64>(),
        )
        .map(|((a, v), pow)| {
            let bits = a
                .elements
                .iter()
                .chain(&v.elements)
                .map(SignificantBits::significant_bits)
                .max()
                .unwrap_or(0);
            (a, v, pow + bits)
        }),
    )
}

pub fn exhaustive_natural_matrix_natural_matrix_unsigned_triple_gen_var_2()
-> It<(NaturalMatrix, NaturalMatrix, u64)> {
    Box::new(
        exhaustive_pairs_big_tiny(
            exhaustive_natural_matrix_pair_gen_var_4(),
            exhaustive_unsigneds::<u64>(),
        )
        .map(|((a, b), pow)| {
            let bits = a
                .elements
                .iter()
                .chain(&b.elements)
                .map(SignificantBits::significant_bits)
                .max()
                .unwrap_or(0);
            (a, b, pow + bits)
        }),
    )
}

pub fn exhaustive_natural_matrix_natural_matrix_unsigned_triple_gen_var_3()
-> It<(NaturalMatrix, NaturalMatrix, u64)> {
    Box::new(
        exhaustive_pairs_big_tiny(
            exhaustive_natural_matrix_pair_gen(),
            exhaustive_unsigneds::<u64>(),
        )
        .map(|((a, b), pow)| {
            let bits = a
                .elements
                .iter()
                .chain(&b.elements)
                .map(SignificantBits::significant_bits)
                .max()
                .unwrap_or(0);
            (a, b, pow + bits)
        }),
    )
}

// Triples of matrices of the same shape.
pub fn exhaustive_natural_matrix_triple_gen_var_1()
-> It<(NaturalMatrix, NaturalMatrix, NaturalMatrix)> {
    fn ys((height, width): (u64, u64)) -> It<(NaturalMatrix, NaturalMatrix, NaturalMatrix)> {
        Box::new(exhaustive_triples_from_single(
            exhaustive_natural_matrices_with_dimensions(height, width),
        ))
    }
    Box::new(
        exhaustive_dependent_pairs_from_fn(
            Box::new(exhaustive_pairs_from_single(exhaustive_unsigneds::<u64>())),
            ys,
        )
        .map(|(_, t)| t),
    )
}

pub fn exhaustive_natural_matrix_unsigned_unsigned_triple_gen() -> It<(NaturalMatrix, u64, u64)> {
    Box::new(
        exhaustive_pairs(
            exhaustive_natural_matrix_gen(),
            exhaustive_pairs_from_single(exhaustive_unsigneds::<u64>()),
        )
        .map(|(m, (i, j))| (m, i, j)),
    )
}

// Each matrix paired with each of its positions. A matrix has finitely many, so this reaches every
// triple, and no index is reduced from an arbitrary integer.
pub fn exhaustive_natural_matrix_unsigned_unsigned_triple_gen_var_1()
-> It<(NaturalMatrix, usize, usize)> {
    Box::new(exhaustive_natural_matrix_gen().flat_map(natural_matrix_positions))
}

pub fn exhaustive_natural_matrix_unsigned_unsigned_triple_gen_var_2<T: PrimitiveUnsigned>()
-> It<(NaturalMatrix, T, u64)> {
    Box::new(
        exhaustive_triples_custom_output(
            exhaustive_natural_matrices(),
            exhaustive_unsigneds::<T>(),
            exhaustive_unsigneds::<u64>(),
            BitDistributorOutputType::normal(1),
            BitDistributorOutputType::tiny(),
            BitDistributorOutputType::tiny(),
        )
        .map(|(a, bits, mut pow)| {
            pow += a
                .elements
                .iter()
                .map(SignificantBits::significant_bits)
                .max()
                .unwrap_or(0);
            (a, bits, pow)
        }),
    )
}

pub fn exhaustive_natural_matrix_unsigned_natural_triple_gen_var_1<T: PrimitiveUnsigned>()
-> It<(NaturalMatrix, T, Natural)> {
    Box::new(
        exhaustive_triples_custom_output(
            exhaustive_natural_matrices(),
            exhaustive_unsigneds::<T>(),
            exhaustive_naturals(),
            BitDistributorOutputType::normal(1),
            BitDistributorOutputType::tiny(),
            BitDistributorOutputType::normal(1),
        )
        .map(|(a, bits, k)| {
            let m = a.elements.iter().max().cloned().unwrap_or_default() + k + Natural::ONE;
            (a, bits, m)
        }),
    )
}

// Each matrix paired with each of its row indices. A matrix has finitely many, so this reaches
// every pair, and no index is reduced from an arbitrary integer.
pub fn exhaustive_natural_matrix_unsigned_pair_gen_var_2() -> It<(NaturalMatrix, u64)> {
    Box::new(
        exhaustive_natural_matrix_gen().flat_map(|m| (0..m.height()).map(move |i| (m.clone(), i))),
    )
}

// Each matrix paired with each of its column indices. A matrix has finitely many, so this reaches
// every pair, and no index is reduced from an arbitrary integer.
pub fn exhaustive_natural_matrix_unsigned_pair_gen_var_3() -> It<(NaturalMatrix, u64)> {
    Box::new(
        exhaustive_natural_matrix_gen().flat_map(|m| (0..m.width()).map(move |i| (m.clone(), i))),
    )
}

pub fn exhaustive_natural_matrix_unsigned_pair_gen_var_4() -> It<(NaturalMatrix, u64)> {
    Box::new(
        exhaustive_pairs_big_tiny(exhaustive_natural_matrices(), exhaustive_unsigneds::<u64>())
            .map(|(m, pow)| {
                let bits = m
                    .elements
                    .iter()
                    .map(SignificantBits::significant_bits)
                    .max()
                    .unwrap_or(0);
                (m, pow + bits)
            }),
    )
}

pub fn exhaustive_natural_matrix_unsigned_pair_gen_var_9() -> It<(NaturalMatrix, u64)> {
    Box::new(
        exhaustive_natural_matrix_unsigned_pair_gen_var_4()
            .filter(|(a, _)| a.width() == a.height() + 1),
    )
}

pub fn exhaustive_natural_matrix_unsigned_pair_gen_var_6() -> It<(NaturalMatrix, u64)> {
    Box::new(
        exhaustive_pairs_big_tiny(
            exhaustive_natural_square_matrices(),
            exhaustive_unsigneds::<u64>(),
        )
        .map(|(m, pow)| {
            let bits = m
                .elements
                .iter()
                .map(SignificantBits::significant_bits)
                .max()
                .unwrap_or(0);
            (m, pow + bits)
        }),
    )
}

pub fn exhaustive_natural_matrix_unsigned_pair_gen_var_8() -> It<(NaturalMatrix, u64)> {
    Box::new(exhaustive_natural_matrix_unsigned_pair_gen_var_6().filter(|(a, _)| a.height() <= 8))
}

pub fn exhaustive_natural_matrix_unsigned_unsigned_unsigned_quadruple_gen_var_1()
-> It<(NaturalMatrix, u64, u64, u64)> {
    Box::new(
        exhaustive_natural_matrix_unsigned_pair_gen_var_6()
            .flat_map(|(a, x)| square_matrix_positions_with(a, x)),
    )
}

// A square matrix with its elements less than 2 to the power of a `u64`, an exponent, and the
// `u64`.
pub fn exhaustive_natural_matrix_unsigned_unsigned_triple_gen_var_5()
-> It<(NaturalMatrix, u64, u64)> {
    Box::new(
        exhaustive_pairs(
            exhaustive_natural_matrix_unsigned_pair_gen_var_6(),
            exhaustive_unsigneds::<u64>(),
        )
        .map(|((a, pow), exp)| (a, exp, pow)),
    )
}

// A square matrix with its elements less than a `Natural`, an exponent, and the `Natural`.
pub fn exhaustive_natural_matrix_unsigned_natural_triple_gen_var_2()
-> It<(NaturalMatrix, u64, Natural)> {
    Box::new(
        exhaustive_pairs(
            exhaustive_natural_matrix_natural_pair_gen_var_3(),
            exhaustive_unsigneds::<u64>(),
        )
        .map(|((a, m), exp)| (a, exp, m)),
    )
}

pub fn exhaustive_natural_matrix_unsigned_natural_vector_triple_gen_var_1()
-> It<(NaturalMatrix, u64, NaturalVector)> {
    Box::new(
        exhaustive_dependent_pairs_from_fn(
            exhaustive_natural_matrix_unsigned_pair_gen_var_2(),
            |(m, _)| {
                Box::new(exhaustive_natural_vectors_with_dimension(u64::exact_from(
                    m.width(),
                )))
            },
        )
        .map(|((m, i), v)| (m, i, v)),
    )
}

pub fn exhaustive_natural_matrix_unsigned_natural_vector_triple_gen_var_2()
-> It<(NaturalMatrix, u64, NaturalVector)> {
    Box::new(
        exhaustive_dependent_pairs_from_fn(
            exhaustive_natural_matrix_unsigned_pair_gen_var_3(),
            |(m, _)| {
                Box::new(exhaustive_natural_vectors_with_dimension(u64::exact_from(
                    m.height(),
                )))
            },
        )
        .map(|((m, i), v)| (m, i, v)),
    )
}

// -- NaturalVector --

pub fn exhaustive_natural_vector_gen() -> It<NaturalVector> {
    Box::new(exhaustive_natural_vectors())
}

pub fn exhaustive_natural_vector_pair_gen() -> It<(NaturalVector, NaturalVector)> {
    Box::new(exhaustive_pairs_from_single(exhaustive_natural_vectors()))
}

// Each vector paired with each of its indices. A vector has finitely many, so this reaches every
// pair, and no index is reduced from an arbitrary integer.
pub fn exhaustive_natural_vector_unsigned_pair_gen_var_1() -> It<(NaturalVector, usize)> {
    Box::new(
        exhaustive_natural_vectors()
            .flat_map(|v| (0..v.elements.len()).map(move |i| (v.clone(), i))),
    )
}

pub fn exhaustive_natural_vector_unsigned_pair_gen_var_2() -> It<(NaturalVector, u64)> {
    Box::new(exhaustive_pairs_big_tiny(
        exhaustive_natural_vectors(),
        primitive_int_increasing_inclusive_range(0, 19),
    ))
}

pub fn exhaustive_integer_vector_unsigned_pair_gen_var_2() -> It<(IntegerVector, u64)> {
    Box::new(exhaustive_pairs_big_tiny(
        exhaustive_integer_vectors(),
        primitive_int_increasing_inclusive_range(0, 19),
    ))
}

pub fn exhaustive_integer_vector_unsigned_pair_gen_var_3<T: PrimitiveUnsigned>()
-> It<(IntegerVector, T)> {
    Box::new(exhaustive_pairs_big_tiny(
        exhaustive_integer_vectors(),
        exhaustive_unsigneds(),
    ))
}

pub fn exhaustive_integer_vector_signed_pair_gen_var_1<T: PrimitiveSigned>()
-> It<(IntegerVector, T)> {
    Box::new(exhaustive_pairs_big_tiny(
        exhaustive_integer_vectors(),
        exhaustive_signeds(),
    ))
}

pub fn exhaustive_integer_vector_unsigned_rounding_mode_triple_gen_var_1<T: PrimitiveUnsigned>()
-> It<(IntegerVector, T, RoundingMode)>
where
    IntegerVector: Shl<T, Output = IntegerVector>,
{
    Box::new(
        lex_pairs(
            exhaustive_pairs_big_tiny(exhaustive_integer_vectors(), exhaustive_unsigneds::<T>()),
            exhaustive_rounding_modes(),
        )
        .map(|((v, i), rm)| (if rm == Exact { v << i } else { v }, i, rm)),
    )
}

pub fn exhaustive_integer_vector_signed_rounding_mode_triple_gen_var_1<T: PrimitiveSigned>()
-> It<(IntegerVector, T, RoundingMode)>
where
    IntegerVector: Shr<T, Output = IntegerVector>,
{
    Box::new(
        lex_pairs(
            exhaustive_pairs_big_tiny(exhaustive_integer_vectors(), exhaustive_signeds::<T>()),
            exhaustive_rounding_modes(),
        )
        .map(|((v, i), rm)| {
            (
                if i < T::ZERO && rm == Exact {
                    v >> i
                } else {
                    v
                },
                i,
                rm,
            )
        }),
    )
}

pub fn exhaustive_integer_vector_signed_rounding_mode_triple_gen_var_2<T: PrimitiveSigned>()
-> It<(IntegerVector, T, RoundingMode)>
where
    IntegerVector: Shl<T, Output = IntegerVector>,
{
    Box::new(
        lex_pairs(
            exhaustive_pairs_big_tiny(exhaustive_integer_vectors(), exhaustive_signeds::<T>()),
            exhaustive_rounding_modes(),
        )
        .map(|((v, i), rm)| {
            (
                if i > T::ZERO && rm == Exact {
                    v << i
                } else {
                    v
                },
                i,
                rm,
            )
        }),
    )
}

pub fn exhaustive_natural_vector_natural_pair_gen_var_1() -> It<(NaturalVector, Natural)> {
    Box::new(exhaustive_pairs(
        exhaustive_natural_vectors(),
        exhaustive_positive_naturals(),
    ))
}

// When the rounding mode is `Exact`, every element of the vector is multiplied by the scalar.
pub fn exhaustive_natural_vector_natural_rounding_mode_triple_gen_var_1()
-> It<(NaturalVector, Natural, RoundingMode)> {
    reshape_2_1_to_3(Box::new(
        lex_pairs(
            exhaustive_natural_vector_natural_pair_gen_var_1(),
            exhaustive_rounding_modes(),
        )
        .map(|((v, c), rm)| ((if rm == Exact { v * &c } else { v }, c), rm)),
    ))
}

// Every element of the vector is multiplied by the scalar.
pub fn exhaustive_natural_vector_natural_pair_gen_var_3() -> It<(NaturalVector, Natural)> {
    Box::new(exhaustive_natural_vector_natural_pair_gen_var_1().map(|(v, c)| (v * &c, c)))
}

pub fn exhaustive_natural_vector_natural_pair_gen() -> It<(NaturalVector, Natural)> {
    Box::new(exhaustive_pairs(
        exhaustive_natural_vectors(),
        exhaustive_naturals(),
    ))
}

pub fn exhaustive_integer_vector_natural_pair_gen_var_1() -> It<(IntegerVector, Natural)> {
    Box::new(exhaustive_pairs(
        exhaustive_integer_vectors(),
        exhaustive_positive_naturals(),
    ))
}

pub fn exhaustive_integer_vector_integer_pair_gen_var_1() -> It<(IntegerVector, Integer)> {
    Box::new(exhaustive_pairs(
        exhaustive_integer_vectors(),
        exhaustive_nonzero_integers(),
    ))
}

// When the rounding mode is `Exact`, every element of the vector is multiplied by the scalar.
pub fn exhaustive_integer_vector_integer_rounding_mode_triple_gen_var_1()
-> It<(IntegerVector, Integer, RoundingMode)> {
    reshape_2_1_to_3(Box::new(
        lex_pairs(
            exhaustive_integer_vector_integer_pair_gen_var_1(),
            exhaustive_rounding_modes(),
        )
        .map(|((v, c), rm)| ((if rm == Exact { v * &c } else { v }, c), rm)),
    ))
}

// Every element of the vector is multiplied by the scalar.
pub fn exhaustive_integer_vector_integer_pair_gen_var_2() -> It<(IntegerVector, Integer)> {
    Box::new(exhaustive_integer_vector_integer_pair_gen_var_1().map(|(v, c)| (v * &c, c)))
}

pub fn exhaustive_integer_vector_integer_pair_gen() -> It<(IntegerVector, Integer)> {
    Box::new(exhaustive_pairs(
        exhaustive_integer_vectors(),
        exhaustive_integers(),
    ))
}

pub fn exhaustive_integer_vector_unsigned_pair_gen<T: PrimitiveUnsigned>() -> It<(IntegerVector, T)>
{
    Box::new(exhaustive_pairs(
        exhaustive_integer_vectors(),
        exhaustive_unsigneds(),
    ))
}

pub fn exhaustive_natural_vector_unsigned_pair_gen<T: PrimitiveUnsigned>() -> It<(NaturalVector, T)>
{
    Box::new(exhaustive_pairs(
        exhaustive_natural_vectors(),
        exhaustive_unsigneds(),
    ))
}

pub fn exhaustive_natural_vector_unsigned_pair_gen_var_3() -> It<(NaturalVector, u64)> {
    Box::new(
        exhaustive_pairs_big_tiny(exhaustive_natural_vectors(), exhaustive_unsigneds::<u64>()).map(
            |(v, pow)| {
                let bits = v
                    .elements
                    .iter()
                    .map(SignificantBits::significant_bits)
                    .max()
                    .unwrap_or(0);
                (v, pow + bits)
            },
        ),
    )
}

pub fn exhaustive_natural_vector_unsigned_pair_gen_var_5() -> It<(NaturalVector, u64)> {
    Box::new(
        exhaustive_pairs(
            exhaustive_natural_vectors_with_dimension(3),
            exhaustive_unsigneds::<u64>(),
        )
        .map(|(v, pow)| {
            let bits = v
                .elements
                .iter()
                .map(SignificantBits::significant_bits)
                .max()
                .unwrap_or(0);
            (v, pow + bits)
        }),
    )
}

pub fn exhaustive_natural_vector_unsigned_pair_gen_var_4<T: PrimitiveUnsigned>()
-> It<(NaturalVector, T)> {
    Box::new(exhaustive_pairs_big_tiny(
        exhaustive_natural_vectors(),
        exhaustive_unsigneds(),
    ))
}

pub fn exhaustive_natural_vector_signed_pair_gen_var_1<T: PrimitiveSigned>()
-> It<(NaturalVector, T)> {
    Box::new(exhaustive_pairs_big_tiny(
        exhaustive_natural_vectors(),
        exhaustive_signeds(),
    ))
}

pub fn exhaustive_natural_vector_unsigned_rounding_mode_triple_gen_var_1<T: PrimitiveUnsigned>()
-> It<(NaturalVector, T, RoundingMode)>
where
    NaturalVector: Shl<T, Output = NaturalVector>,
{
    Box::new(
        lex_pairs(
            exhaustive_pairs_big_tiny(exhaustive_natural_vectors(), exhaustive_unsigneds::<T>()),
            exhaustive_rounding_modes(),
        )
        .map(|((v, i), rm)| (if rm == Exact { v << i } else { v }, i, rm)),
    )
}

pub fn exhaustive_natural_vector_signed_rounding_mode_triple_gen_var_1<T: PrimitiveSigned>()
-> It<(NaturalVector, T, RoundingMode)>
where
    NaturalVector: Shr<T, Output = NaturalVector>,
{
    Box::new(
        lex_pairs(
            exhaustive_pairs_big_tiny(exhaustive_natural_vectors(), exhaustive_signeds::<T>()),
            exhaustive_rounding_modes(),
        )
        .map(|((v, i), rm)| {
            (
                if i < T::ZERO && rm == Exact {
                    v >> i
                } else {
                    v
                },
                i,
                rm,
            )
        }),
    )
}

pub fn exhaustive_natural_vector_signed_rounding_mode_triple_gen_var_2<T: PrimitiveSigned>()
-> It<(NaturalVector, T, RoundingMode)>
where
    NaturalVector: Shl<T, Output = NaturalVector>,
{
    Box::new(
        lex_pairs(
            exhaustive_pairs_big_tiny(exhaustive_natural_vectors(), exhaustive_signeds::<T>()),
            exhaustive_rounding_modes(),
        )
        .map(|((v, i), rm)| {
            (
                if i > T::ZERO && rm == Exact {
                    v << i
                } else {
                    v
                },
                i,
                rm,
            )
        }),
    )
}

pub fn exhaustive_natural_vector_natural_pair_gen_var_2() -> It<(NaturalVector, Natural)> {
    Box::new(
        exhaustive_pairs(exhaustive_natural_vectors(), exhaustive_naturals()).map(|(v, m)| {
            let m = v.elements.iter().max().cloned().unwrap_or_default() + m + Natural::ONE;
            (v, m)
        }),
    )
}

pub fn exhaustive_natural_vector_unsigned_vector_pair_gen<T: PrimitiveUnsigned>()
-> It<(NaturalVector, UnsignedVector<T>)> {
    Box::new(exhaustive_pairs(
        exhaustive_natural_vectors(),
        exhaustive_unsigned_vectors(),
    ))
}

pub fn exhaustive_natural_vector_triple_gen() -> It<(NaturalVector, NaturalVector, NaturalVector)> {
    Box::new(exhaustive_triples_from_single(exhaustive_natural_vectors()))
}

pub fn exhaustive_natural_vector_pair_gen_var_1() -> It<(NaturalVector, NaturalVector)> {
    exhaustive_tuples_by_dimension(|dimension| {
        Box::new(exhaustive_pairs_from_single(
            exhaustive_natural_vectors_with_dimension(dimension),
        ))
    })
}

pub fn exhaustive_natural_vector_triple_gen_var_1()
-> It<(NaturalVector, NaturalVector, NaturalVector)> {
    exhaustive_tuples_by_dimension(|dimension| {
        Box::new(exhaustive_triples_from_single(
            exhaustive_natural_vectors_with_dimension(dimension),
        ))
    })
}

pub fn exhaustive_natural_vector_natural_vector_unsigned_triple_gen_var_1()
-> It<(NaturalVector, NaturalVector, u64)> {
    exhaustive_tuples_by_dimension(|dimension| {
        Box::new(
            exhaustive_pairs(
                exhaustive_pairs_from_single(exhaustive_natural_vectors_with_dimension(dimension)),
                exhaustive_unsigneds::<u64>(),
            )
            .map(|((v, w), pow)| {
                let bits = v
                    .elements
                    .iter()
                    .chain(&w.elements)
                    .map(SignificantBits::significant_bits)
                    .max()
                    .unwrap_or(0);
                (v, w, pow + bits)
            }),
        )
    })
}

pub fn exhaustive_natural_vector_natural_vector_unsigned_triple_gen_var_2()
-> It<(NaturalVector, NaturalVector, u64)> {
    Box::new(
        exhaustive_pairs(
            exhaustive_pairs_from_single(exhaustive_natural_vectors_with_dimension(3)),
            exhaustive_unsigneds::<u64>(),
        )
        .map(|((v, w), pow)| {
            let bits = v
                .elements
                .iter()
                .chain(&w.elements)
                .map(SignificantBits::significant_bits)
                .max()
                .unwrap_or(0);
            (v, w, pow + bits)
        }),
    )
}

pub fn exhaustive_natural_vector_natural_vector_natural_unsigned_quadruple_gen_var_1()
-> It<(NaturalVector, NaturalVector, Natural, u64)> {
    exhaustive_tuples_by_dimension(|dimension| {
        Box::new(
            exhaustive_pairs(
                exhaustive_pairs(
                    exhaustive_pairs_from_single(exhaustive_natural_vectors_with_dimension(
                        dimension,
                    )),
                    exhaustive_naturals(),
                )
                .map(|((v, w), c)| (v, w, c)),
                exhaustive_unsigneds::<u64>(),
            )
            .map(|((v, w, c), pow)| {
                let bits = v
                    .elements
                    .iter()
                    .chain(&w.elements)
                    .map(SignificantBits::significant_bits)
                    .max()
                    .unwrap_or(0)
                    .max(c.significant_bits());
                (v, w, c, pow + bits)
            }),
        )
    })
}

pub fn exhaustive_natural_vector_natural_vector_natural_unsigned_unsigned_quintuple_gen_var_1()
-> It<(NaturalVector, NaturalVector, Natural, u64, u64)> {
    Box::new(
        exhaustive_pairs_big_tiny(
            exhaustive_natural_vector_natural_vector_natural_unsigned_quadruple_gen_var_1(),
            exhaustive_unsigneds::<u64>(),
        )
        .map(|((v, w, c, pow), bits)| (v, w, c, bits, pow)),
    )
}

pub fn exhaustive_natural_vector_natural_vector_natural_unsigned_quadruple_gen_var_2()
-> It<(NaturalVector, NaturalVector, Natural, u64)> {
    Box::new(
        exhaustive_pairs_big_tiny(
            exhaustive_natural_vector_natural_vector_natural_triple_gen_var_2(),
            exhaustive_unsigneds::<u64>(),
        )
        .map(|((v, w, c), bits)| (v, w, c, bits)),
    )
}

pub fn exhaustive_natural_vector_natural_unsigned_triple_gen_var_1()
-> It<(NaturalVector, Natural, u64)> {
    Box::new(
        exhaustive_pairs(
            exhaustive_pairs(exhaustive_natural_vectors(), exhaustive_naturals()),
            exhaustive_unsigneds::<u64>(),
        )
        .map(|((v, c), pow)| {
            let bits = v
                .elements
                .iter()
                .map(SignificantBits::significant_bits)
                .max()
                .unwrap_or(0)
                .max(c.significant_bits());
            (v, c, pow + bits)
        }),
    )
}

// The modulus is the largest input plus 1 plus a free `Natural`, so that no triple is generated
// twice.
pub fn exhaustive_natural_vector_natural_natural_triple_gen_var_1()
-> It<(NaturalVector, Natural, Natural)> {
    Box::new(
        exhaustive_pairs(
            exhaustive_natural_vector_natural_pair_gen(),
            exhaustive_naturals(),
        )
        .map(|((v, c), k)| {
            let max = v.elements.iter().max().unwrap_or(&c).max(&c).clone();
            (v, c, max + k + Natural::ONE)
        }),
    )
}

pub fn exhaustive_natural_vector_unsigned_unsigned_triple_gen_var_1<T: PrimitiveUnsigned>()
-> It<(NaturalVector, T, u64)> {
    Box::new(
        exhaustive_triples_custom_output(
            exhaustive_natural_vectors(),
            exhaustive_unsigneds::<T>(),
            exhaustive_unsigneds::<u64>(),
            BitDistributorOutputType::normal(1),
            BitDistributorOutputType::tiny(),
            BitDistributorOutputType::tiny(),
        )
        .map(|(v, bits, mut pow)| {
            pow += v
                .elements
                .iter()
                .map(SignificantBits::significant_bits)
                .max()
                .unwrap_or(0);
            (v, bits, pow)
        }),
    )
}

// The modulus is the largest element plus 1 plus a free `Natural`, so that no triple is generated
// twice.
pub fn exhaustive_natural_vector_unsigned_natural_triple_gen_var_1<T: PrimitiveUnsigned>()
-> It<(NaturalVector, T, Natural)> {
    Box::new(
        exhaustive_triples_custom_output(
            exhaustive_natural_vectors(),
            exhaustive_unsigneds::<T>(),
            exhaustive_naturals(),
            BitDistributorOutputType::normal(1),
            BitDistributorOutputType::tiny(),
            BitDistributorOutputType::normal(1),
        )
        .map(|(v, bits, k)| {
            let m = v.elements.iter().max().cloned().unwrap_or_default() + k + Natural::ONE;
            (v, bits, m)
        }),
    )
}

pub fn exhaustive_natural_vector_natural_vector_natural_vector_unsigned_quadruple_gen_var_1()
-> It<(NaturalVector, NaturalVector, NaturalVector, u64)> {
    exhaustive_tuples_by_dimension(|dimension| {
        Box::new(
            exhaustive_pairs(
                exhaustive_triples_from_single(exhaustive_natural_vectors_with_dimension(
                    dimension,
                )),
                exhaustive_unsigneds::<u64>(),
            )
            .map(|((v, v2, w), pow)| {
                let bits = v
                    .elements
                    .iter()
                    .chain(&v2.elements)
                    .chain(&w.elements)
                    .map(SignificantBits::significant_bits)
                    .max()
                    .unwrap_or(0);
                (v, v2, w, pow + bits)
            }),
        )
    })
}

pub fn exhaustive_natural_vector_natural_vector_natural_triple_gen_var_1()
-> It<(NaturalVector, NaturalVector, Natural)> {
    exhaustive_tuples_by_dimension(|dimension| {
        Box::new(
            exhaustive_pairs(
                exhaustive_pairs_from_single(exhaustive_natural_vectors_with_dimension(dimension)),
                exhaustive_naturals(),
            )
            .map(|((v, w), m)| {
                let m = v
                    .elements
                    .iter()
                    .chain(&w.elements)
                    .max()
                    .cloned()
                    .unwrap_or_default()
                    + m
                    + Natural::ONE;
                (v, w, m)
            }),
        )
    })
}

pub fn exhaustive_natural_vector_natural_vector_natural_triple_gen_var_3()
-> It<(NaturalVector, NaturalVector, Natural)> {
    Box::new(
        exhaustive_pairs(
            exhaustive_pairs_from_single(exhaustive_natural_vectors_with_dimension(3)),
            exhaustive_naturals(),
        )
        .map(|((v, w), m)| {
            let m = v
                .elements
                .iter()
                .chain(&w.elements)
                .max()
                .cloned()
                .unwrap_or_default()
                + m
                + Natural::ONE;
            (v, w, m)
        }),
    )
}

pub fn exhaustive_natural_vector_natural_pair_gen_var_4() -> It<(NaturalVector, Natural)> {
    Box::new(
        exhaustive_pairs(
            exhaustive_natural_vectors_with_dimension(3),
            exhaustive_naturals(),
        )
        .map(|(v, m)| {
            let m = v.elements.iter().max().cloned().unwrap_or_default() + m + Natural::ONE;
            (v, m)
        }),
    )
}

// The modulus is the largest input plus 1 plus a free `Natural`, so that no quadruple is generated
// twice.
pub fn exhaustive_natural_vector_natural_vector_natural_natural_quadruple_gen_var_1()
-> It<(NaturalVector, NaturalVector, Natural, Natural)> {
    exhaustive_tuples_by_dimension(|dimension| {
        Box::new(
            exhaustive_pairs(
                exhaustive_pairs(
                    exhaustive_pairs_from_single(exhaustive_natural_vectors_with_dimension(
                        dimension,
                    )),
                    exhaustive_naturals(),
                )
                .map(|((v, w), c)| (v, w, c)),
                exhaustive_naturals(),
            )
            .map(|((v, w, c), k)| {
                let m = v
                    .elements
                    .iter()
                    .chain(&w.elements)
                    .chain(core::iter::once(&c))
                    .max()
                    .unwrap()
                    + k
                    + Natural::ONE;
                (v, w, c, m)
            }),
        )
    })
}

pub fn exhaustive_natural_vector_natural_vector_natural_unsigned_natural_quintuple_gen_var_1()
-> It<(NaturalVector, NaturalVector, Natural, u64, Natural)> {
    Box::new(
        exhaustive_pairs_big_tiny(
            exhaustive_natural_vector_natural_vector_natural_natural_quadruple_gen_var_1(),
            exhaustive_unsigneds::<u64>(),
        )
        .map(|((v, w, c, m), bits)| (v, w, c, bits, m)),
    )
}

pub fn exhaustive_natural_vector_natural_vector_natural_triple_gen_var_2()
-> It<(NaturalVector, NaturalVector, Natural)> {
    exhaustive_tuples_by_dimension(|dimension| {
        Box::new(
            exhaustive_pairs(
                exhaustive_pairs_from_single(exhaustive_natural_vectors_with_dimension(dimension)),
                exhaustive_naturals(),
            )
            .map(|((v, w), c)| (v, w, c)),
        )
    })
}

pub fn exhaustive_natural_vector_natural_vector_natural_vector_natural_quadruple_gen_var_1()
-> It<(NaturalVector, NaturalVector, NaturalVector, Natural)> {
    exhaustive_tuples_by_dimension(|dimension| {
        Box::new(
            exhaustive_pairs(
                exhaustive_triples_from_single(exhaustive_natural_vectors_with_dimension(
                    dimension,
                )),
                exhaustive_naturals(),
            )
            .map(|((u, v, w), m)| {
                let m = u
                    .elements
                    .iter()
                    .chain(&v.elements)
                    .chain(&w.elements)
                    .max()
                    .cloned()
                    .unwrap_or_default()
                    + m
                    + Natural::ONE;
                (u, v, w, m)
            }),
        )
    })
}

// -- Vec<Natural> --

pub fn exhaustive_natural_vec_gen() -> It<Vec<Natural>> {
    Box::new(exhaustive_vecs(exhaustive_naturals()))
}

// -- (Vec<Natural>, Integer)

pub fn exhaustive_natural_vec_integer_pair_gen_var_1() -> It<(Vec<Natural>, Integer)> {
    Box::new(exhaustive_pairs(
        exhaustive_vecs(exhaustive_positive_naturals()),
        exhaustive_integers(),
    ))
}

// -- (Vec<Natural>, Natural)

struct ValidDigitsGenerator;

impl ExhaustiveDependentPairsYsGenerator<Natural, Vec<Natural>, It<Vec<Natural>>>
    for ValidDigitsGenerator
{
    #[inline]
    fn get_ys(&self, base: &Natural) -> It<Vec<Natural>> {
        Box::new(exhaustive_vecs(exhaustive_natural_range(
            Natural::ZERO,
            base.clone(),
        )))
    }
}

pub fn exhaustive_natural_vec_natural_pair_gen_var_1() -> It<(Vec<Natural>, Natural)> {
    permute_2_1(Box::new(exhaustive_dependent_pairs(
        bit_distributor_sequence(
            BitDistributorOutputType::normal(1),
            BitDistributorOutputType::normal(1),
        ),
        exhaustive_natural_range_to_infinity(Natural::power_of_2(Limb::WIDTH)),
        ValidDigitsGenerator,
    )))
}

pub fn exhaustive_natural_vec_natural_pair_gen_var_2() -> It<(Vec<Natural>, Natural)> {
    permute_2_1(Box::new(exhaustive_dependent_pairs(
        bit_distributor_sequence(
            BitDistributorOutputType::normal(1),
            BitDistributorOutputType::normal(1),
        ),
        exhaustive_natural_range_to_infinity(Natural::TWO),
        ValidDigitsGenerator,
    )))
}

pub fn exhaustive_natural_vec_natural_pair_gen_var_3() -> It<(Vec<Natural>, Natural)> {
    Box::new(exhaustive_pairs_big_tiny(
        exhaustive_vecs(exhaustive_naturals()),
        exhaustive_natural_range_to_infinity(Natural::power_of_2(Limb::WIDTH)),
    ))
}

pub fn exhaustive_natural_vec_natural_pair_gen_var_4() -> It<(Vec<Natural>, Natural)> {
    Box::new(exhaustive_pairs_big_tiny(
        exhaustive_vecs(exhaustive_naturals()),
        exhaustive_natural_range_to_infinity(Natural::TWO),
    ))
}

// -- (Vec<Natural>, Vec<Natural>) --

pub fn exhaustive_natural_vec_pair_gen_var_1() -> It<(Vec<Natural>, Vec<Natural>)> {
    Box::new(
        exhaustive_vecs_min_length(1, exhaustive_pairs_from_single(exhaustive_naturals()))
            .filter_map(|ps: Vec<(Natural, Natural)>| {
                let mut moduli = Vec::new();
                let mut values = Vec::new();
                for (a, b) in ps {
                    let m = a + Natural::TWO;
                    if moduli.iter().all(|prev| (&m).coprime_with(prev)) {
                        values.push(b % &m);
                        moduli.push(m);
                    }
                }
                if moduli.is_empty() {
                    None
                } else {
                    Some((moduli, values))
                }
            }),
    )
}

// -- (Vec<Natural>, PrimitiveInt) --

pub fn exhaustive_natural_vec_primitive_int_pair_gen_var_1<T: PrimitiveInt>()
-> It<(Vec<Natural>, T)> {
    Box::new(exhaustive_pairs_big_tiny(
        exhaustive_vecs(exhaustive_naturals()),
        exhaustive_positive_primitive_ints(),
    ))
}

// -- (Vec<Natural>, u64) --

struct PowerOf2DigitsGenerator;

impl
    ExhaustiveDependentPairsYsGenerator<
        u64,
        Vec<Natural>,
        ExhaustiveVecs<Natural, PrimitiveIntIncreasingRange<u64>, ExhaustiveNaturalRange>,
    > for PowerOf2DigitsGenerator
{
    #[inline]
    fn get_ys(
        &self,
        &log_base: &u64,
    ) -> ExhaustiveVecs<Natural, PrimitiveIntIncreasingRange<u64>, ExhaustiveNaturalRange> {
        exhaustive_vecs(exhaustive_natural_range(
            Natural::ZERO,
            Natural::power_of_2(log_base),
        ))
    }
}

pub fn exhaustive_natural_vec_unsigned_pair_gen_var_1() -> It<(Vec<Natural>, u64)> {
    permute_2_1(Box::new(exhaustive_dependent_pairs(
        bit_distributor_sequence(
            BitDistributorOutputType::normal(1),
            BitDistributorOutputType::normal(1),
        ),
        primitive_int_increasing_inclusive_range(1, u64::MAX),
        PowerOf2DigitsGenerator,
    )))
}

// -- Vec<PrimitiveUnsigned>

// vars 1 through 4 are in malachite-base.

pub fn exhaustive_unsigned_vec_gen_var_5() -> It<Vec<Limb>> {
    Box::new(
        exhaustive_vecs_min_length(1, exhaustive_unsigneds()).map(|mut xs| {
            limbs_vec_mul_limb_in_place(&mut xs, 3);
            xs
        }),
    )
}

// var 6 is in malachite-base

// -- (Vec<PrimitiveUnsigned>, Natural) --

pub fn exhaustive_unsigned_vec_natural_pair_gen_var_1() -> It<(Vec<Limb>, Natural)> {
    Box::new(
        exhaustive_pairs(
            exhaustive_vecs_min_length(1, exhaustive_unsigneds::<Limb>()),
            exhaustive_naturals(),
        )
        .filter_map(|(ms, x): (Vec<Limb>, Natural)| {
            let mut moduli = Vec::new();
            for a in ms {
                let m = a.max(2);
                if moduli.iter().all(|&prev| m.coprime_with(prev)) {
                    moduli.push(m);
                }
            }
            if moduli.is_empty() {
                None
            } else {
                Some((moduli, x))
            }
        }),
    )
}

// The moduli lists are filtered rather than repaired, so that no pair is generated twice.
pub fn exhaustive_unsigned_vec_natural_vector_pair_gen_var_1() -> It<(Vec<Limb>, NaturalVector)> {
    Box::new(exhaustive_pairs(
        exhaustive_vecs_min_length(1, exhaustive_unsigneds::<Limb>()).filter(|ms| {
            ms.iter()
                .enumerate()
                .all(|(i, &m)| m >= 2 && ms[..i].iter().all(|&prev| m.coprime_with(prev)))
        }),
        exhaustive_natural_vectors(),
    ))
}

// The moduli lists are filtered rather than repaired, so that no pair is generated twice.
pub fn exhaustive_unsigned_vec_integer_vector_pair_gen_var_1() -> It<(Vec<Limb>, IntegerVector)> {
    Box::new(exhaustive_pairs(
        exhaustive_vecs_min_length(1, exhaustive_unsigneds::<Limb>()).filter(|ms| {
            ms.iter()
                .enumerate()
                .all(|(i, &m)| m >= 2 && ms[..i].iter().all(|&prev| m.coprime_with(prev)))
        }),
        exhaustive_integer_vectors(),
    ))
}

// The moduli lists are filtered rather than repaired, so that no pair is generated twice.
pub fn exhaustive_unsigned_vec_natural_matrix_pair_gen_var_1() -> It<(Vec<Limb>, NaturalMatrix)> {
    Box::new(exhaustive_pairs(
        exhaustive_vecs_min_length(1, exhaustive_unsigneds::<Limb>()).filter(|ms| {
            ms.iter()
                .enumerate()
                .all(|(i, &m)| m >= 2 && ms[..i].iter().all(|&prev| m.coprime_with(prev)))
        }),
        exhaustive_natural_matrices(),
    ))
}

// The moduli lists are filtered rather than repaired, so that no pair is generated twice.
pub fn exhaustive_unsigned_vec_integer_matrix_pair_gen_var_1() -> It<(Vec<Limb>, IntegerMatrix)> {
    Box::new(exhaustive_pairs(
        exhaustive_vecs_min_length(1, exhaustive_unsigneds::<Limb>()).filter(|ms| {
            ms.iter()
                .enumerate()
                .all(|(i, &m)| m >= 2 && ms[..i].iter().all(|&prev| m.coprime_with(prev)))
        }),
        exhaustive_integer_matrices(),
    ))
}

// Every shape and pair of positive moduli, and for each every pair of matrices of that shape with
// elements in the moduli's ranges.
pub fn exhaustive_natural_matrix_natural_unsigned_matrix_unsigned_quadruple_gen_var_1()
-> It<(NaturalMatrix, Natural, UnsignedMatrix<Limb>, Limb)> {
    fn ys(
        (height, width, m1, m2): (u64, u64, Natural, Limb),
    ) -> It<(NaturalMatrix, Natural, UnsignedMatrix<Limb>, Limb)> {
        Box::new(
            exhaustive_pairs(
                exhaustive_natural_matrices_with_dimensions_from_iterator(
                    height,
                    width,
                    exhaustive_natural_range(Natural::ZERO, m1.clone()),
                ),
                exhaustive_unsigned_matrices_with_dimensions_from_iterator(
                    height,
                    width,
                    primitive_int_increasing_range(0, m2),
                ),
            )
            .map(move |(a, b)| (a, m1.clone(), b, m2)),
        )
    }
    Box::new(
        exhaustive_dependent_pairs_from_fn(
            Box::new(exhaustive_quadruples(
                exhaustive_unsigneds::<u64>(),
                exhaustive_unsigneds::<u64>(),
                exhaustive_positive_naturals(),
                exhaustive_positive_primitive_ints::<Limb>(),
            )),
            ys,
        )
        .map(|(_, q)| q),
    )
}

// Every shape and pair of positive moduli, and for each every pair of matrices of that shape with
// elements in the moduli's ranges.
pub fn exhaustive_integer_matrix_natural_unsigned_matrix_unsigned_quadruple_gen_var_1()
-> It<(IntegerMatrix, Natural, UnsignedMatrix<Limb>, Limb)> {
    fn ys(
        (height, width, m1, m2): (u64, u64, Natural, Limb),
    ) -> It<(IntegerMatrix, Natural, UnsignedMatrix<Limb>, Limb)> {
        Box::new(
            exhaustive_pairs(
                exhaustive_integer_matrices_with_dimensions_from_iterator(
                    height,
                    width,
                    exhaustive_integer_range(-Integer::from(&m1), Integer::from(&m1)),
                ),
                exhaustive_unsigned_matrices_with_dimensions_from_iterator(
                    height,
                    width,
                    primitive_int_increasing_range(0, m2),
                ),
            )
            .map(move |(a, b)| (a, m1.clone(), b, m2)),
        )
    }
    Box::new(
        exhaustive_dependent_pairs_from_fn(
            Box::new(exhaustive_quadruples(
                exhaustive_unsigneds::<u64>(),
                exhaustive_unsigneds::<u64>(),
                exhaustive_positive_naturals(),
                exhaustive_positive_primitive_ints::<Limb>(),
            )),
            ys,
        )
        .map(|(_, q)| q),
    )
}

// -- (Vec<PrimitiveUnsigned>, PrimitiveUnsigned)

// vars 1 through 3 are in malachite-base

pub fn exhaustive_unsigned_vec_unsigned_pair_gen_var_4<
    T: PrimitiveUnsigned + SaturatingFrom<U>,
    U: PrimitiveInt,
>() -> It<(Vec<T>, T)> {
    Box::new(exhaustive_pairs_big_tiny(
        exhaustive_vecs_min_length(2, exhaustive_unsigneds()),
        primitive_int_increasing_inclusive_range(T::TWO, T::saturating_from(U::MAX)),
    ))
}

// vars 5 through 17 are in malachite-base

pub fn exhaustive_unsigned_vec_unsigned_pair_gen_var_18() -> It<(Vec<Limb>, u64)> {
    Box::new(
        exhaustive_unsigned_vec_unsigned_pair_gen_var_17().filter(|(xs, index)| {
            let mut mut_xs = xs.clone();
            limbs_vec_clear_bit_neg(&mut mut_xs, *index);
            mut_xs.len() == xs.len()
        }),
    )
}

pub fn exhaustive_unsigned_vec_unsigned_pair_gen_var_19() -> It<(Vec<Limb>, Limb)> {
    Box::new(
        exhaustive_pairs(
            exhaustive_vecs_min_length(1, exhaustive_unsigneds()),
            exhaustive_positive_primitive_ints(),
        )
        .map(|(mut xs, y)| {
            limbs_vec_mul_limb_in_place(&mut xs, y);
            (xs, y)
        }),
    )
}

pub fn exhaustive_unsigned_vec_unsigned_pair_gen_var_20() -> It<(Vec<Limb>, u64)> {
    Box::new(
        exhaustive_pairs_big_tiny(
            exhaustive_vecs_min_length(1, exhaustive_unsigneds::<Limb>()),
            exhaustive_unsigneds(),
        )
        .filter_map(|(mut xs, mut pow)| {
            let xs_last = xs.last_mut().unwrap();
            *xs_last = xs_last.checked_add(1)?;
            pow += limbs_significant_bits_helper(&xs);
            Some((xs, pow))
        }),
    )
}

// vars 21 through 34 are in malachite-base.

pub fn exhaustive_unsigned_vec_unsigned_pair_gen_var_35() -> It<(Vec<Limb>, Limb)> {
    Box::new(
        exhaustive_pairs(
            exhaustive_vecs_min_length(1, exhaustive_unsigneds::<Limb>()),
            exhaustive_unsigneds::<Limb>(),
        )
        .filter(|(xs, k)| xs[0].odd() && k.odd() && *k != 1 && *k != Limb::MAX),
    )
}

// -- (Vec<PrimitiveUnsigned>, PrimitiveUnsigned, PrimitiveUnsigned)

// vars 1 through 5 are in malachite-base

pub fn exhaustive_unsigned_vec_unsigned_unsigned_triple_gen_var_6() -> It<(Vec<Limb>, Limb, Limb)> {
    Box::new(
        exhaustive_triples_xyy(
            exhaustive_vecs_min_length(2, exhaustive_unsigneds())
                .filter(|xs| *xs.last().unwrap() != 0),
            exhaustive_positive_primitive_ints(),
        )
        .filter(|(m, x, y)| {
            !Integer::from(Natural::from(*x)).eq_mod(-Natural::from(*y), Natural::from_limbs_asc(m))
        }),
    )
}

// vars 7 through 8 are in malachite-base.

pub fn exhaustive_unsigned_vec_unsigned_unsigned_triple_gen_var_9() -> It<(Vec<Limb>, Limb, Limb)> {
    Box::new(exhaustive_triples(
        exhaustive_vecs(exhaustive_unsigneds()),
        factors_of_limb_max().into_iter(),
        exhaustive_unsigneds(),
    ))
}

// var 10 is in malachite-base.

pub(crate) fn map_helper_3(t: (Vec<Limb>, Limb, Limb)) -> (Vec<Limb>, Limb, Limb) {
    let (mut xs, y, m) = t;
    let carry = limbs_slice_mul_limb_in_place(&mut xs, m);
    if carry != 0 {
        xs.push(carry);
    } else if *xs.last().unwrap() == 0 {
        xs.pop();
    }
    limbs_vec_add_limb_in_place(&mut xs, y);
    (xs, y, m)
}

pub fn exhaustive_unsigned_vec_unsigned_unsigned_triple_gen_var_11() -> It<(Vec<Limb>, Limb, Limb)>
{
    Box::new(
        exhaustive_triples(
            exhaustive_vecs_min_length(2, exhaustive_unsigneds())
                .filter(|xs| *xs.last().unwrap() != 0),
            exhaustive_unsigneds(),
            exhaustive_positive_primitive_ints(),
        )
        .map(map_helper_3),
    )
}

pub(crate) fn filter_helper_6(t: &(Vec<Limb>, Limb, Limb)) -> bool {
    let (xs, y, m) = t;
    !limbs_eq_limb_mod_limb(xs, *y, *m)
}

pub fn exhaustive_unsigned_vec_unsigned_unsigned_triple_gen_var_12() -> It<(Vec<Limb>, Limb, Limb)>
{
    Box::new(
        exhaustive_triples(
            exhaustive_vecs_min_length(2, exhaustive_unsigneds())
                .filter(|xs| *xs.last().unwrap() != 0),
            exhaustive_unsigneds(),
            exhaustive_positive_primitive_ints(),
        )
        .filter(filter_helper_6),
    )
}

// var 13 is in malachite-base.

pub(crate) fn limbs_significant_bits_helper(xs: &[Limb]) -> u64 {
    let trailing_zeros = usize::exact_from(slice_trailing_zeros(xs));
    if trailing_zeros == xs.len() {
        0
    } else {
        limbs_significant_bits(&xs[..xs.len() - trailing_zeros])
    }
}

pub fn exhaustive_unsigned_vec_unsigned_unsigned_triple_gen_var_14<T: PrimitiveUnsigned>()
-> It<(Vec<Limb>, T, u64)> {
    Box::new(
        exhaustive_triples_custom_output(
            exhaustive_vecs(exhaustive_unsigneds::<Limb>()),
            exhaustive_unsigneds::<T>(),
            exhaustive_unsigneds(),
            BitDistributorOutputType::normal(1),
            BitDistributorOutputType::normal(1),
            BitDistributorOutputType::tiny(),
        )
        .map(|(xs, y, mut pow)| {
            pow += max(limbs_significant_bits_helper(&xs), y.significant_bits());
            (xs, y, pow)
        }),
    )
}

pub fn exhaustive_unsigned_vec_unsigned_unsigned_triple_gen_var_15<T: PrimitiveUnsigned>()
-> It<(Vec<Limb>, T, u64)> {
    Box::new(
        exhaustive_triples_custom_output(
            exhaustive_vecs_min_length(1, exhaustive_unsigneds::<Limb>()),
            exhaustive_unsigneds::<T>(),
            exhaustive_unsigneds(),
            BitDistributorOutputType::normal(1),
            BitDistributorOutputType::normal(1),
            BitDistributorOutputType::tiny(),
        )
        .map(|(xs, y, mut pow)| {
            pow += max(limbs_significant_bits_helper(&xs), y.significant_bits());
            (xs, y, pow)
        }),
    )
}

pub fn exhaustive_unsigned_vec_unsigned_unsigned_triple_gen_var_16<T: PrimitiveUnsigned>()
-> It<(Vec<Limb>, T, u64)> {
    Box::new(
        exhaustive_triples_custom_output(
            exhaustive_vecs(exhaustive_unsigneds::<Limb>()),
            exhaustive_unsigneds::<T>(),
            exhaustive_unsigneds(),
            BitDistributorOutputType::normal(1),
            BitDistributorOutputType::normal(1),
            BitDistributorOutputType::tiny(),
        )
        .map(|(xs, y, mut pow)| {
            pow += max(limbs_significant_bits_helper(&xs), y.significant_bits());
            if pow == 0 {
                pow = 1;
            }
            (xs, y, pow)
        }),
    )
}

// -- (Vec<PrimitiveUnsigned>, PrimitiveUnsigned, Vec<PrimitiveUnsigned>)

struct ValidLengthsGenerator;

impl<T: PrimitiveUnsigned> ExhaustiveDependentPairsYsGenerator<(Vec<Limb>, u64), Vec<T>, It<Vec<T>>>
    for ValidLengthsGenerator
{
    #[inline]
    fn get_ys(&self, p: &(Vec<Limb>, u64)) -> It<Vec<T>> {
        Box::new(exhaustive_vecs_min_length(
            limbs_digit_count(&p.0, p.1),
            exhaustive_unsigneds(),
        ))
    }
}

pub fn exhaustive_unsigned_vec_unsigned_unsigned_vec_triple_gen_var_1<T: PrimitiveUnsigned>()
-> It<(Vec<T>, u64, Vec<Limb>)> {
    Box::new(
        exhaustive_dependent_pairs(
            bit_distributor_sequence(
                BitDistributorOutputType::normal(1),
                BitDistributorOutputType::normal(1),
            ),
            exhaustive_pairs_big_tiny(
                exhaustive_vecs(exhaustive_unsigneds()),
                (3u64..256).filter(|&b| !b.is_power_of_two()),
            ),
            ValidLengthsGenerator,
        )
        .map(|((xs, base), out)| (out, base, xs)),
    )
}

pub(crate) fn filter_map_helper_1(
    t: (Vec<Limb>, Limb, Vec<Limb>),
) -> Option<(Vec<Limb>, Limb, Vec<Limb>)> {
    let (xs, y, m) = t;
    let mut product_limbs = if xs.is_empty() {
        Vec::new()
    } else {
        limbs_mul(&xs, &m)
    };
    if product_limbs.last() == Some(&0) {
        product_limbs.pop();
    }
    if limbs_sub_limb_in_place(&mut product_limbs, y) || *product_limbs.last().unwrap() == 0 {
        None
    } else {
        Some((product_limbs, y, m))
    }
}

pub fn exhaustive_unsigned_vec_unsigned_unsigned_vec_triple_gen_var_2()
-> It<(Vec<Limb>, Limb, Vec<Limb>)> {
    Box::new(
        permute_1_3_2(Box::new(exhaustive_triples_xxy(
            exhaustive_vecs_min_length(2, exhaustive_unsigneds())
                .filter(|xs| *xs.last().unwrap() != 0),
            exhaustive_positive_primitive_ints(),
        )))
        .filter_map(filter_map_helper_1),
    )
}

pub(crate) fn filter_helper_1(t: &(Vec<Limb>, Limb, Vec<Limb>)) -> bool {
    let (xs, y, m) = t;
    !Integer::from(Natural::from_limbs_asc(xs))
        .eq_mod(-Natural::from(*y), Natural::from_limbs_asc(m))
}

pub fn exhaustive_unsigned_vec_unsigned_unsigned_vec_triple_gen_var_3()
-> It<(Vec<Limb>, Limb, Vec<Limb>)> {
    Box::new(
        permute_1_3_2(Box::new(exhaustive_triples_xxy(
            exhaustive_vecs_min_length(2, exhaustive_unsigneds())
                .filter(|xs| *xs.last().unwrap() != 0),
            exhaustive_positive_primitive_ints(),
        )))
        .filter(filter_helper_1),
    )
}

pub(crate) fn map_helper_1(t: (Vec<Limb>, Limb, Vec<Limb>)) -> (Vec<Limb>, Limb, Vec<Limb>) {
    let (xs, y, m) = t;
    let mut product_limbs = if xs.is_empty() {
        Vec::new()
    } else {
        limbs_mul(&xs, &m)
    };
    if product_limbs.last() == Some(&0) {
        product_limbs.pop();
    }
    limbs_vec_add_limb_in_place(&mut product_limbs, y);
    (product_limbs, y, m)
}

pub fn exhaustive_unsigned_vec_unsigned_unsigned_vec_triple_gen_var_4()
-> It<(Vec<Limb>, Limb, Vec<Limb>)> {
    Box::new(
        permute_1_3_2(Box::new(exhaustive_triples_xxy(
            exhaustive_vecs_min_length(2, exhaustive_unsigneds())
                .filter(|xs| *xs.last().unwrap() != 0),
            exhaustive_positive_primitive_ints(),
        )))
        .map(map_helper_1),
    )
}

pub(crate) fn filter_helper_4(t: &(Vec<Limb>, Limb, Vec<Limb>)) -> bool {
    let (xs, y, m) = t;
    !limbs_eq_limb_mod_ref_ref(xs, *y, m)
}

pub fn exhaustive_unsigned_vec_unsigned_unsigned_vec_triple_gen_var_5()
-> It<(Vec<Limb>, Limb, Vec<Limb>)> {
    Box::new(
        permute_1_3_2(Box::new(exhaustive_triples_xxy(
            exhaustive_vecs_min_length(2, exhaustive_unsigneds())
                .filter(|xs| *xs.last().unwrap() != 0),
            exhaustive_positive_primitive_ints(),
        )))
        .filter(filter_helper_4),
    )
}

// -- (Vec<PrimitiveUnsigned>, PrimitiveUnsigned, Vec<PrimitiveUnsigned>, PrimitiveUnsigned) --

struct ValidLengthsBasecaseGenerator {
    min_out_len: usize,
}

impl<T: PrimitiveUnsigned> ExhaustiveDependentPairsYsGenerator<usize, Vec<T>, It<Vec<T>>>
    for ValidLengthsBasecaseGenerator
{
    #[inline]
    fn get_ys(&self, &len: &usize) -> It<Vec<T>> {
        Box::new(exhaustive_vecs_min_length(
            u64::exact_from(if len == 0 { self.min_out_len } else { len }),
            exhaustive_unsigneds(),
        ))
    }
}

struct BasecaseDigitsInputGenerator;

impl<T: PrimitiveUnsigned>
    ExhaustiveDependentPairsYsGenerator<(Vec<Limb>, u64), (Vec<T>, usize), It<(Vec<T>, usize)>>
    for BasecaseDigitsInputGenerator
{
    #[inline]
    fn get_ys(&self, p: &(Vec<Limb>, u64)) -> It<(Vec<T>, usize)> {
        let min_out_len = usize::exact_from(limbs_digit_count(&p.0, p.1));
        permute_2_1(Box::new(exhaustive_dependent_pairs(
            ruler_sequence(),
            once(0).chain(primitive_int_increasing_inclusive_range(
                min_out_len,
                usize::MAX,
            )),
            ValidLengthsBasecaseGenerator { min_out_len },
        )))
    }
}

pub fn exhaustive_unsigned_vec_unsigned_unsigned_vec_unsigned_quadruple_gen_var_1<
    T: PrimitiveUnsigned,
>() -> It<(Vec<T>, usize, Vec<Limb>, u64)> {
    Box::new(
        exhaustive_dependent_pairs(
            bit_distributor_sequence(
                BitDistributorOutputType::normal(1),
                BitDistributorOutputType::normal(1),
            ),
            exhaustive_pairs_big_tiny(
                exhaustive_vecs_length_range(
                    0,
                    u64::wrapping_from(GET_STR_PRECOMPUTE_THRESHOLD),
                    exhaustive_unsigneds(),
                ),
                (3u64..256).filter(|&b| !b.is_power_of_two()),
            ),
            BasecaseDigitsInputGenerator,
        )
        .map(|((xs, base), (out, len))| (out, len, xs, base)),
    )
}

// -- (Vec<PrimitiveUnsigned>, Vec<PrimitiveUnsigned>) --

// vars 1 through 10 are in malachite-base.

pub(crate) fn gcd_input_filter(xs: &[Limb], ys: &[Limb]) -> bool {
    *xs.last().unwrap() != 0
        && *ys.last().unwrap() != 0
        && limbs_cmp(xs, ys) != Less
        && (xs[0].odd() || ys[0].odd())
}

pub fn exhaustive_unsigned_vec_pair_gen_var_11() -> It<(Vec<Limb>, Vec<Limb>)> {
    Box::new(
        exhaustive_dependent_pairs(
            bit_distributor_sequence(
                BitDistributorOutputType::tiny(),
                BitDistributorOutputType::normal(1),
            ),
            // TODO
            exhaustive_pairs_from_single(primitive_int_increasing_inclusive_range(2, u64::MAX))
                .filter(|(x, y)| x >= y),
            UnsignedVecPairLenGenerator2,
        )
        .map(|p| p.1)
        .filter(|(xs, ys)| gcd_input_filter(xs, ys)),
    )
}

// vars 12 through 13 are in malachite-base.

pub fn exhaustive_unsigned_vec_pair_gen_var_14() -> It<(Vec<Limb>, Vec<Limb>)> {
    Box::new(
        exhaustive_dependent_pairs(
            bit_distributor_sequence(
                BitDistributorOutputType::tiny(),
                BitDistributorOutputType::normal(1),
            ),
            // TODO
            exhaustive_pairs_from_single(exhaustive_positive_primitive_ints())
                .filter(|(x, y)| x >= y),
            UnsignedVecPairLenGenerator1,
        )
        .filter_map(|(_, (out, mut xs))| {
            limbs_vec_mul_limb_in_place(&mut xs, 3);
            if out.len() >= xs.len() {
                Some((out, xs))
            } else {
                None
            }
        }),
    )
}

pub fn exhaustive_unsigned_vec_pair_gen_var_15() -> It<(Vec<Limb>, Vec<Limb>)> {
    Box::new(
        exhaustive_pairs_from_single(exhaustive_vecs_min_length(2, exhaustive_unsigneds()))
            .filter_map(|(ns, ds)| {
                if *ds.last().unwrap() == 0 {
                    return None;
                }
                let mut new_ns = limbs_mul(&ns, &ds);
                if *new_ns.last().unwrap() == 0 {
                    new_ns.pop();
                }
                Some((new_ns, ds))
            }),
    )
}

// vars 16 through 17 are in malachite-nz.

pub fn exhaustive_unsigned_vec_pair_gen_var_18() -> It<(Vec<Limb>, Vec<Limb>)> {
    Box::new(
        exhaustive_pairs_from_single(
            exhaustive_vecs_min_length(2, exhaustive_unsigneds()).filter_map(|mut xs| {
                let x_last = xs.last_mut().unwrap();
                if *x_last == Limb::MAX {
                    None
                } else {
                    *x_last += 1;
                    Some(xs)
                }
            }),
        )
        .filter_map(|(ns, ds)| {
            let mut ns = limbs_mul(&ns, &ds);
            if *ns.last().unwrap() == 0 {
                ns.pop();
            }
            if *ns.last().unwrap() == 0 {
                None
            } else {
                Some((ns, ds))
            }
        }),
    )
}

// vars 19 through 21 are in malachite-nz.

pub fn exhaustive_unsigned_vec_pair_gen_var_22<T: PrimitiveUnsigned>() -> It<(Vec<T>, Vec<T>)> {
    Box::new(
        exhaustive_dependent_pairs(
            bit_distributor_sequence(
                BitDistributorOutputType::tiny(),
                BitDistributorOutputType::normal(1),
            ),
            // TODO
            exhaustive_pairs(
                primitive_int_increasing_inclusive_range(1, u64::MAX),
                primitive_int_increasing_inclusive_range(
                    1,
                    u64::exact_from(SQRLO_DC_THRESHOLD_LIMIT),
                ),
            )
            .filter(|(x, y)| x >= y),
            UnsignedVecPairLenGenerator1,
        )
        .map(|p| p.1),
    )
}

fn exhaustive_square_helper<T: PrimitiveUnsigned, F: Fn(usize) -> bool>(
    valid: &'static F,
    min_x: u64,
) -> It<(Vec<T>, Vec<T>)> {
    Box::new(
        exhaustive_dependent_pairs(
            bit_distributor_sequence(
                BitDistributorOutputType::tiny(),
                BitDistributorOutputType::normal(1),
            ),
            exhaustive_pairs_from_single(exhaustive_unsigneds::<u64>()).filter_map(
                move |(o, x)| {
                    let x = x.checked_add(min_x)?;
                    let ux = usize::exact_from(x);
                    if valid(ux) {
                        let o = x.arithmetic_checked_shl(1u64)?.checked_add(o)?;
                        Some((o, x))
                    } else {
                        None
                    }
                },
            ),
            UnsignedVecPairLenGenerator1,
        )
        .map(|p| p.1),
    )
}

pub fn exhaustive_unsigned_vec_pair_gen_var_23<T: PrimitiveUnsigned>() -> It<(Vec<T>, Vec<T>)> {
    exhaustive_square_helper(&|x| x <= SQR_TOOM2_THRESHOLD, 1)
}

pub fn exhaustive_unsigned_vec_pair_gen_var_24<T: PrimitiveUnsigned>() -> It<(Vec<T>, Vec<T>)> {
    exhaustive_square_helper(&|_| true, 2)
}

pub fn exhaustive_unsigned_vec_pair_gen_var_25<T: PrimitiveUnsigned>() -> It<(Vec<T>, Vec<T>)> {
    exhaustive_square_helper(&limbs_square_to_out_toom_3_input_size_valid, 3)
}

pub fn exhaustive_unsigned_vec_pair_gen_var_26<T: PrimitiveUnsigned>() -> It<(Vec<T>, Vec<T>)> {
    exhaustive_square_helper(&limbs_square_to_out_toom_4_input_size_valid, 4)
}

pub fn exhaustive_unsigned_vec_pair_gen_var_27<T: PrimitiveUnsigned>() -> It<(Vec<T>, Vec<T>)> {
    exhaustive_square_helper(&|x| x == 7 || x == 8 || x > 9, 7)
}

pub fn exhaustive_unsigned_vec_pair_gen_var_28<T: PrimitiveUnsigned>() -> It<(Vec<T>, Vec<T>)> {
    exhaustive_square_helper(&limbs_square_to_out_toom_6_input_size_valid, 18)
}

pub fn exhaustive_unsigned_vec_pair_gen_var_29<T: PrimitiveUnsigned>() -> It<(Vec<T>, Vec<T>)> {
    exhaustive_square_helper(&limbs_square_to_out_toom_8_input_size_valid, 40)
}

// vars 32 to 33 are in malachite-base.

// -- (Vec<PrimitiveUnsigned>, Vec<PrimitiveUnsigned>, PrimitiveUnsigned) --

struct ValidDigitsGenerator1<T: PrimitiveUnsigned, U: PrimitiveUnsigned> {
    phantom: PhantomData<(T, U)>,
}

impl<T: PrimitiveUnsigned, U: PrimitiveUnsigned>
    ExhaustiveDependentPairsYsGenerator<(u64, usize), (Vec<T>, Vec<U>), It<(Vec<T>, Vec<U>)>>
    for ValidDigitsGenerator1<T, U>
{
    #[inline]
    fn get_ys(&self, p: &(u64, usize)) -> It<(Vec<T>, Vec<U>)> {
        Box::new(exhaustive_pairs(
            exhaustive_vecs_fixed_length_from_single(
                u64::wrapping_from(p.1),
                primitive_int_increasing_range(T::ZERO, T::wrapping_from(p.0)),
            ),
            exhaustive_vecs_min_length(limbs_per_digit_in_base(p.1, p.0), exhaustive_unsigneds()),
        ))
    }
}

// var 1 is in malachite-base

pub fn exhaustive_unsigned_vec_unsigned_vec_unsigned_triple_gen_var_2<
    T: PrimitiveUnsigned,
    U: PrimitiveUnsigned,
>() -> It<(Vec<U>, Vec<T>, u64)> {
    Box::new(
        exhaustive_dependent_pairs(
            bit_distributor_sequence(
                BitDistributorOutputType::normal(1),
                BitDistributorOutputType::normal(1),
            ),
            exhaustive_pairs_big_tiny(
                (3u64..256).filter(|&b| !b.is_power_of_two()),
                exhaustive_positive_primitive_ints(),
            ),
            ValidDigitsGenerator1 {
                phantom: PhantomData,
            },
        )
        .map(|((base, _), (xs, out))| (out, xs, base)),
    )
}

struct ValidDigitsGenerator2<T: PrimitiveUnsigned, U: PrimitiveUnsigned> {
    phantom: PhantomData<(T, U)>,
}

impl<T: PrimitiveUnsigned, U: PrimitiveUnsigned>
    ExhaustiveDependentPairsYsGenerator<(u64, usize), (Vec<T>, Vec<U>), It<(Vec<T>, Vec<U>)>>
    for ValidDigitsGenerator2<T, U>
{
    #[inline]
    fn get_ys(&self, p: &(u64, usize)) -> It<(Vec<T>, Vec<U>)> {
        Box::new(exhaustive_pairs(
            exhaustive_vecs_fixed_length_from_single(
                u64::wrapping_from(p.1),
                exhaustive_unsigneds(),
            ),
            exhaustive_vecs_min_length(limbs_per_digit_in_base(p.1, p.0), exhaustive_unsigneds()),
        ))
    }
}

pub fn exhaustive_unsigned_vec_unsigned_vec_unsigned_triple_gen_var_3<
    T: PrimitiveUnsigned,
    U: PrimitiveUnsigned,
>() -> It<(Vec<U>, Vec<T>, u64)> {
    Box::new(
        exhaustive_dependent_pairs(
            bit_distributor_sequence(
                BitDistributorOutputType::normal(1),
                BitDistributorOutputType::normal(1),
            ),
            exhaustive_pairs_big_tiny(
                (3u64..256).filter(|&b| !b.is_power_of_two()),
                exhaustive_positive_primitive_ints(),
            ),
            ValidDigitsGenerator2 {
                phantom: PhantomData,
            },
        )
        .map(|((base, _), (xs, out))| (out, xs, base)),
    )
}

// vars 4 through 6 are in malachite-base.

pub(crate) fn filter_map_helper_2(
    t: (Vec<Limb>, Vec<Limb>, Limb),
) -> Option<(Vec<Limb>, Vec<Limb>, Limb)> {
    let (xs, ys, m) = t;
    let mut product_limbs = xs;
    if !product_limbs.is_empty() {
        limbs_vec_mul_limb_in_place(&mut product_limbs, m);
    };
    if product_limbs.last() == Some(&0) {
        product_limbs.pop();
    }
    if product_limbs.len() < ys.len()
        || limbs_sub_greater_in_place_left(&mut product_limbs, &ys)
        || *product_limbs.last().unwrap() == 0
    {
        None
    } else {
        Some((product_limbs, ys, m))
    }
}

pub fn exhaustive_unsigned_vec_unsigned_vec_unsigned_triple_gen_var_7()
-> It<(Vec<Limb>, Vec<Limb>, Limb)> {
    Box::new(
        exhaustive_triples_xxy(
            exhaustive_vecs_min_length(2, exhaustive_unsigneds())
                .filter(|xs| *xs.last().unwrap() != 0),
            exhaustive_positive_primitive_ints(),
        )
        .filter_map(filter_map_helper_2),
    )
}

pub(crate) fn filter_helper_2(t: &(Vec<Limb>, Vec<Limb>, Limb)) -> bool {
    let (xs, ys, m) = t;
    !Integer::from(Natural::from_limbs_asc(xs))
        .eq_mod(-Natural::from_limbs_asc(ys), Natural::from(*m))
}

pub fn exhaustive_unsigned_vec_unsigned_vec_unsigned_triple_gen_var_8()
-> It<(Vec<Limb>, Vec<Limb>, Limb)> {
    Box::new(
        exhaustive_triples_xxy(
            exhaustive_vecs_min_length(2, exhaustive_unsigneds())
                .filter(|xs| *xs.last().unwrap() != 0),
            exhaustive_positive_primitive_ints(),
        )
        .filter(filter_helper_2),
    )
}

// vars 9 through 13 are in malachite-base.

pub fn exhaustive_unsigned_vec_unsigned_vec_unsigned_triple_gen_var_14()
-> It<(Vec<Limb>, Vec<Limb>, Limb)> {
    Box::new(
        exhaustive_pairs(
            exhaustive_dependent_pairs(
                bit_distributor_sequence(
                    BitDistributorOutputType::tiny(),
                    BitDistributorOutputType::normal(1),
                ),
                // TODO
                exhaustive_pairs_from_single(primitive_int_increasing_inclusive_range(1, u64::MAX))
                    .filter(|(x, y)| x >= y),
                UnsignedVecPairLenGenerator1,
            ),
            exhaustive_positive_primitive_ints(),
        )
        .filter_map(|((_, (out, mut xs)), y)| {
            limbs_vec_mul_limb_in_place(&mut xs, y);
            if out.len() >= xs.len() {
                Some((out, xs, y))
            } else {
                None
            }
        }),
    )
}

pub(crate) fn map_helper_2(t: (Vec<Limb>, Vec<Limb>, Limb)) -> (Vec<Limb>, Vec<Limb>, Limb) {
    let (mut xs, ys, m) = t;
    limbs_vec_mul_limb_in_place(&mut xs, m);
    if xs.last() == Some(&0) {
        xs.pop();
    }
    limbs_vec_add_in_place_left(&mut xs, &ys);
    (xs, ys, m)
}

pub fn exhaustive_unsigned_vec_unsigned_vec_unsigned_triple_gen_var_15()
-> It<(Vec<Limb>, Vec<Limb>, Limb)> {
    Box::new(
        exhaustive_triples_xxy(
            exhaustive_vecs_min_length(2, exhaustive_unsigneds())
                .filter(|xs| *xs.last().unwrap() != 0),
            exhaustive_positive_primitive_ints(),
        )
        .map(map_helper_2),
    )
}

pub(crate) fn filter_helper_5(t: &(Vec<Limb>, Vec<Limb>, Limb)) -> bool {
    let (xs, ys, m) = t;
    !limbs_eq_mod_limb_ref_ref(xs, ys, *m)
}

pub fn exhaustive_unsigned_vec_unsigned_vec_unsigned_triple_gen_var_16()
-> It<(Vec<Limb>, Vec<Limb>, Limb)> {
    Box::new(
        exhaustive_triples_xxy(
            exhaustive_vecs_min_length(2, exhaustive_unsigneds())
                .filter(|xs| *xs.last().unwrap() != 0),
            exhaustive_positive_primitive_ints(),
        )
        .filter(filter_helper_5),
    )
}

pub fn exhaustive_unsigned_vec_unsigned_vec_unsigned_triple_gen_var_17()
-> It<(Vec<Limb>, Vec<Limb>, Limb)> {
    Box::new(
        exhaustive_pairs(
            exhaustive_dependent_pairs(
                bit_distributor_sequence(
                    BitDistributorOutputType::tiny(),
                    BitDistributorOutputType::normal(1),
                ),
                exhaustive_pairs_from_single(exhaustive_unsigneds::<u64>()).filter_map(
                    |(mut n_len, mut d_init_len)| {
                        n_len = n_len.checked_add(3)?;
                        d_init_len = d_init_len.checked_add(2)?;
                        if n_len > d_init_len {
                            Some((n_len, d_init_len))
                        } else {
                            None
                        }
                    },
                ),
                UnsignedVecPairLenGenerator1,
            ),
            primitive_int_increasing_inclusive_range(Limb::power_of_2(Limb::WIDTH - 1), Limb::MAX),
        )
        .map(|((_, (n, mut d_init)), d_last)| {
            d_init.push(d_last);
            let inverse =
                limbs_two_limb_inverse_helper(d_init[d_init.len() - 1], d_init[d_init.len() - 2]);
            (n, d_init, inverse)
        }),
    )
}

pub fn exhaustive_unsigned_vec_unsigned_vec_unsigned_triple_gen_var_18()
-> It<(Vec<Limb>, Vec<Limb>, u64)> {
    Box::new(
        exhaustive_triples_xxy_custom_output(
            exhaustive_vecs(exhaustive_unsigneds::<Limb>()),
            exhaustive_unsigneds(),
            BitDistributorOutputType::normal(1),
            BitDistributorOutputType::normal(1),
            BitDistributorOutputType::tiny(),
        )
        .map(|(xs, ys, mut pow)| {
            pow += max(
                limbs_significant_bits_helper(&xs),
                limbs_significant_bits_helper(&ys),
            );
            (xs, ys, pow)
        }),
    )
}

pub fn exhaustive_unsigned_vec_unsigned_vec_unsigned_triple_gen_var_19()
-> It<(Vec<Limb>, Vec<Limb>, u64)> {
    Box::new(
        exhaustive_pairs_big_tiny(
            exhaustive_dependent_pairs(
                bit_distributor_sequence(
                    BitDistributorOutputType::tiny(),
                    BitDistributorOutputType::normal(1),
                ),
                // TODO
                exhaustive_pairs_from_single(exhaustive_unsigneds()).filter(|(x, y)| x >= y),
                UnsignedVecPairLenGenerator1,
            ),
            exhaustive_unsigneds(),
        )
        .map(|((_, (xs, ys)), mut pow)| {
            pow += max(
                limbs_significant_bits_helper(&xs),
                limbs_significant_bits_helper(&ys),
            );
            (xs, ys, pow)
        }),
    )
}

pub fn exhaustive_unsigned_vec_unsigned_vec_unsigned_triple_gen_var_20()
-> It<(Vec<Limb>, Vec<Limb>, u64)> {
    Box::new(
        exhaustive_triples_xxy_custom_output(
            exhaustive_vecs_min_length(1, exhaustive_unsigneds::<Limb>()).filter_map(|mut xs| {
                let last_x = xs.last_mut().unwrap();
                *last_x = last_x.checked_add(1)?;
                Some(xs)
            }),
            exhaustive_unsigneds(),
            BitDistributorOutputType::normal(1),
            BitDistributorOutputType::normal(1),
            BitDistributorOutputType::tiny(),
        )
        .map(|(xs, ys, mut pow)| {
            pow += max(
                limbs_significant_bits_helper(&xs),
                limbs_significant_bits_helper(&ys),
            );
            (xs, ys, pow)
        }),
    )
}

pub fn exhaustive_unsigned_vec_unsigned_vec_unsigned_triple_gen_var_21()
-> It<(Vec<Limb>, Vec<Limb>, u64)> {
    Box::new(
        exhaustive_triples_xxy_custom_output(
            exhaustive_vecs_min_length(1, exhaustive_unsigneds::<Limb>()),
            exhaustive_unsigneds(),
            BitDistributorOutputType::normal(1),
            BitDistributorOutputType::normal(1),
            BitDistributorOutputType::tiny(),
        )
        .filter_map(|(mut xs, mut es, pow)| {
            let last_e = es.last_mut().unwrap();
            *last_e = last_e.checked_add(1)?;
            if es == [1] {
                return None;
            }
            limbs_slice_mod_power_of_2_in_place(&mut xs, pow);
            if *xs.last().unwrap() == 0 {
                None
            } else {
                Some((xs, es, pow))
            }
        })
        .unique(),
    )
}

// -- (Vec<PrimitiveUnsigned>, Vec<PrimitiveUnsigned>, Vec<PrimitiveUnsigned>) --

// vars 1 through 3 are in malachite-base

fn exhaustive_mul_helper<T: PrimitiveUnsigned, F: Fn(usize, usize) -> bool>(
    valid: &'static F,
    min_x: u64,
    min_y: u64,
) -> It<(Vec<T>, Vec<T>, Vec<T>)> {
    Box::new(
        exhaustive_dependent_pairs(
            bit_distributor_sequence(
                BitDistributorOutputType::tiny(),
                BitDistributorOutputType::normal(1),
            ),
            exhaustive_triples_from_single(exhaustive_unsigneds::<u64>()).filter_map(
                move |(o, x, y)| {
                    let x = x.checked_add(min_x)?;
                    let y = y.checked_add(min_y)?;
                    if valid(usize::exact_from(x), usize::exact_from(y)) {
                        let o = x.checked_add(y)?.checked_add(o)?;
                        Some((o, x, y))
                    } else {
                        None
                    }
                },
            ),
            UnsignedVecTripleLenGenerator1,
        )
        .map(|p| p.1),
    )
}

pub fn exhaustive_unsigned_vec_triple_gen_var_4<T: PrimitiveUnsigned>()
-> It<(Vec<T>, Vec<T>, Vec<T>)> {
    exhaustive_mul_helper(&limbs_mul_greater_to_out_toom_22_input_sizes_valid, 2, 2)
}

pub fn exhaustive_unsigned_vec_triple_gen_var_5<T: PrimitiveUnsigned>()
-> It<(Vec<T>, Vec<T>, Vec<T>)> {
    exhaustive_mul_helper(&limbs_mul_greater_to_out_toom_32_input_sizes_valid, 6, 4)
}

pub fn exhaustive_unsigned_vec_triple_gen_var_6<T: PrimitiveUnsigned>()
-> It<(Vec<T>, Vec<T>, Vec<T>)> {
    exhaustive_mul_helper(&limbs_mul_greater_to_out_toom_33_input_sizes_valid, 3, 3)
}

pub fn exhaustive_unsigned_vec_triple_gen_var_7<T: PrimitiveUnsigned>()
-> It<(Vec<T>, Vec<T>, Vec<T>)> {
    exhaustive_mul_helper(&limbs_mul_greater_to_out_toom_42_input_sizes_valid, 4, 2)
}

pub fn exhaustive_unsigned_vec_triple_gen_var_8<T: PrimitiveUnsigned>()
-> It<(Vec<T>, Vec<T>, Vec<T>)> {
    exhaustive_mul_helper(&limbs_mul_greater_to_out_toom_43_input_sizes_valid, 11, 8)
}

pub fn exhaustive_unsigned_vec_triple_gen_var_9<T: PrimitiveUnsigned>()
-> It<(Vec<T>, Vec<T>, Vec<T>)> {
    exhaustive_mul_helper(&limbs_mul_greater_to_out_toom_44_input_sizes_valid, 4, 4)
}

pub fn exhaustive_unsigned_vec_triple_gen_var_10<T: PrimitiveUnsigned>()
-> It<(Vec<T>, Vec<T>, Vec<T>)> {
    exhaustive_mul_helper(&limbs_mul_greater_to_out_toom_52_input_sizes_valid, 14, 5)
}

pub fn exhaustive_unsigned_vec_triple_gen_var_11<T: PrimitiveUnsigned>()
-> It<(Vec<T>, Vec<T>, Vec<T>)> {
    exhaustive_mul_helper(&limbs_mul_greater_to_out_toom_53_input_sizes_valid, 5, 3)
}

pub fn exhaustive_unsigned_vec_triple_gen_var_12<T: PrimitiveUnsigned>()
-> It<(Vec<T>, Vec<T>, Vec<T>)> {
    exhaustive_mul_helper(&limbs_mul_greater_to_out_toom_54_input_sizes_valid, 14, 11)
}

pub fn exhaustive_unsigned_vec_triple_gen_var_13<T: PrimitiveUnsigned>()
-> It<(Vec<T>, Vec<T>, Vec<T>)> {
    exhaustive_mul_helper(&limbs_mul_greater_to_out_toom_62_input_sizes_valid, 6, 2)
}

pub fn exhaustive_unsigned_vec_triple_gen_var_14<T: PrimitiveUnsigned>()
-> It<(Vec<T>, Vec<T>, Vec<T>)> {
    exhaustive_mul_helper(&limbs_mul_greater_to_out_toom_63_input_sizes_valid, 17, 9)
}

pub fn exhaustive_unsigned_vec_triple_gen_var_15<T: PrimitiveUnsigned>()
-> It<(Vec<T>, Vec<T>, Vec<T>)> {
    exhaustive_mul_helper(&limbs_mul_greater_to_out_toom_6h_input_sizes_valid, 42, 42)
}

pub fn exhaustive_unsigned_vec_triple_gen_var_16<T: PrimitiveUnsigned>()
-> It<(Vec<T>, Vec<T>, Vec<T>)> {
    exhaustive_mul_helper(&limbs_mul_greater_to_out_toom_8h_input_sizes_valid, 86, 86)
}

fn exhaustive_mul_same_length_helper<T: PrimitiveUnsigned, F: Fn(usize, usize) -> bool>(
    valid: &'static F,
    min_x: u64,
) -> It<(Vec<T>, Vec<T>, Vec<T>)> {
    Box::new(
        exhaustive_dependent_pairs(
            bit_distributor_sequence(
                BitDistributorOutputType::tiny(),
                BitDistributorOutputType::normal(1),
            ),
            exhaustive_pairs_from_single(exhaustive_unsigneds::<u64>()).filter_map(
                move |(o, x)| {
                    let x = x.checked_add(min_x)?;
                    let ux = usize::exact_from(x);
                    if valid(ux, ux) {
                        let o = x.arithmetic_checked_shl(1u64)?.checked_add(o)?;
                        Some((o, x))
                    } else {
                        None
                    }
                },
            ),
            UnsignedVecTripleXYYLenGenerator,
        )
        .map(|p| p.1),
    )
}

pub fn exhaustive_unsigned_vec_triple_gen_var_18<T: PrimitiveUnsigned>()
-> It<(Vec<T>, Vec<T>, Vec<T>)> {
    exhaustive_mul_same_length_helper(&limbs_mul_greater_to_out_toom_33_input_sizes_valid, 5)
}

pub fn exhaustive_unsigned_vec_triple_gen_var_19<T: PrimitiveUnsigned>()
-> It<(Vec<T>, Vec<T>, Vec<T>)> {
    exhaustive_mul_same_length_helper(&limbs_mul_greater_to_out_toom_6h_input_sizes_valid, 42)
}

pub fn exhaustive_unsigned_vec_triple_gen_var_20<T: PrimitiveUnsigned>()
-> It<(Vec<T>, Vec<T>, Vec<T>)> {
    exhaustive_mul_same_length_helper(&limbs_mul_greater_to_out_toom_8h_input_sizes_valid, 86)
}

pub fn exhaustive_unsigned_vec_triple_gen_var_22<T: PrimitiveUnsigned>()
-> It<(Vec<T>, Vec<T>, Vec<T>)> {
    exhaustive_mul_helper(
        &|xs_len, ys_len| {
            limbs_mul_greater_to_out_toom_32_input_sizes_valid(xs_len, ys_len)
                && limbs_mul_greater_to_out_toom_43_input_sizes_valid(xs_len, ys_len)
        },
        11,
        8,
    )
}

pub fn exhaustive_unsigned_vec_triple_gen_var_23<T: PrimitiveUnsigned>()
-> It<(Vec<T>, Vec<T>, Vec<T>)> {
    exhaustive_mul_helper(
        &|xs_len, ys_len| {
            limbs_mul_greater_to_out_toom_42_input_sizes_valid(xs_len, ys_len)
                && limbs_mul_greater_to_out_toom_53_input_sizes_valid(xs_len, ys_len)
        },
        5,
        3,
    )
}

// vars 24 through 36 are in malachite-base

pub(crate) fn filter_map_helper_3(
    t: (Vec<Limb>, Vec<Limb>, Vec<Limb>),
) -> Option<(Vec<Limb>, Vec<Limb>, Vec<Limb>)> {
    let (xs, ys, m) = t;
    let mut product_limbs = if xs.is_empty() {
        Vec::new()
    } else {
        limbs_mul(&xs, &m)
    };
    if product_limbs.last() == Some(&0) {
        product_limbs.pop();
    }
    if product_limbs.len() < ys.len()
        || limbs_sub_greater_in_place_left(&mut product_limbs, &ys)
        || *product_limbs.last().unwrap() == 0
    {
        None
    } else {
        Some((product_limbs, ys, m))
    }
}

pub fn exhaustive_unsigned_vec_triple_gen_var_37() -> It<(Vec<Limb>, Vec<Limb>, Vec<Limb>)> {
    Box::new(
        exhaustive_triples_from_single(
            exhaustive_vecs_min_length(2, exhaustive_unsigneds())
                .filter(|xs| *xs.last().unwrap() != 0),
        )
        .filter_map(filter_map_helper_3),
    )
}

pub(crate) fn filter_helper_3(t: &(Vec<Limb>, Vec<Limb>, Vec<Limb>)) -> bool {
    let (xs, ys, m) = t;
    !Integer::from(Natural::from_limbs_asc(xs))
        .eq_mod(-Natural::from_limbs_asc(ys), Natural::from_limbs_asc(m))
}

pub fn exhaustive_unsigned_vec_triple_gen_var_38() -> It<(Vec<Limb>, Vec<Limb>, Vec<Limb>)> {
    Box::new(
        exhaustive_triples_from_single(
            exhaustive_vecs_min_length(2, exhaustive_unsigneds())
                .filter(|xs| *xs.last().unwrap() != 0),
        )
        .filter(filter_helper_3),
    )
}

// vars 39 through 41 are in malachite-base.

pub fn exhaustive_unsigned_vec_triple_gen_var_42() -> It<(Vec<Limb>, Vec<Limb>, Vec<Limb>)> {
    Box::new(
        exhaustive_pairs(
            exhaustive_dependent_pairs(
                bit_distributor_sequence(
                    BitDistributorOutputType::tiny(),
                    BitDistributorOutputType::normal(1),
                ),
                exhaustive_triples_from_single(exhaustive_unsigneds::<u64>()).filter_map(
                    |(q_len, mut n_len, mut d_init_len)| {
                        n_len = n_len.checked_add(2)?;
                        d_init_len = d_init_len.checked_add(1)?;
                        let d_len = d_init_len + 1;
                        if n_len >= d_len && q_len >= n_len - d_len {
                            Some((q_len, n_len, d_init_len))
                        } else {
                            None
                        }
                    },
                ),
                UnsignedVecTripleLenGenerator1,
            )
            .map(|p| p.1),
            primitive_int_increasing_inclusive_range(Limb::power_of_2(Limb::WIDTH - 1), Limb::MAX),
        )
        .map(|((q, n, mut d_init), d_last)| {
            d_init.push(d_last);
            (q, n, d_init)
        }),
    )
}

pub fn exhaustive_unsigned_vec_triple_gen_var_43() -> It<(Vec<Limb>, Vec<Limb>, Vec<Limb>)> {
    Box::new(
        exhaustive_pairs(
            exhaustive_dependent_pairs(
                bit_distributor_sequence(
                    BitDistributorOutputType::tiny(),
                    BitDistributorOutputType::normal(1),
                ),
                exhaustive_triples_from_single(exhaustive_unsigneds::<u64>()).filter_map(
                    |(q_len, mut n_len, mut d_init_len)| {
                        n_len = n_len.checked_add(3)?;
                        d_init_len = d_init_len.checked_add(1)?;
                        let d_len = d_init_len + 1;
                        if n_len > d_len && q_len >= n_len - d_len {
                            Some((q_len, n_len, d_init_len))
                        } else {
                            None
                        }
                    },
                ),
                UnsignedVecTripleLenGenerator1,
            )
            .map(|p| p.1),
            primitive_int_increasing_inclusive_range(Limb::power_of_2(Limb::WIDTH - 1), Limb::MAX),
        )
        .map(|((q, n, mut d_init), d_last)| {
            d_init.push(d_last);
            (q, n, d_init)
        }),
    )
}

pub fn exhaustive_unsigned_vec_triple_gen_var_44() -> It<(Vec<Limb>, Vec<Limb>, Vec<Limb>)> {
    Box::new(
        exhaustive_dependent_pairs(
            bit_distributor_sequence(
                BitDistributorOutputType::tiny(),
                BitDistributorOutputType::normal(1),
            ),
            exhaustive_triples_from_single(exhaustive_unsigneds::<u64>()).filter_map(
                |(mut q_len, mut n_len, mut d_len)| {
                    q_len = q_len.checked_add(1)?;
                    n_len = n_len.checked_add(2)?;
                    d_len = d_len.checked_add(2)?;
                    if n_len >= d_len && q_len > n_len - d_len {
                        Some((q_len, n_len, d_len))
                    } else {
                        None
                    }
                },
            ),
            UnsignedVecTripleLenGenerator1,
        )
        .filter_map(|(_, (q, n, d))| {
            if *d.last().unwrap() != 0 {
                Some((q, n, d))
            } else {
                None
            }
        }),
    )
}

pub fn exhaustive_unsigned_vec_triple_gen_var_45() -> It<(Vec<Limb>, Vec<Limb>, Vec<Limb>)> {
    Box::new(
        exhaustive_dependent_pairs(
            bit_distributor_sequence(
                BitDistributorOutputType::tiny(),
                BitDistributorOutputType::normal(1),
            ),
            exhaustive_triples_from_single(exhaustive_unsigneds::<u64>()).filter_map(
                |(mut q_len, mut n_len, mut d_len)| {
                    q_len = q_len.checked_add(1)?;
                    n_len = n_len.checked_add(2)?;
                    d_len = d_len.checked_add(2)?;
                    if n_len >= d_len && q_len > n_len - d_len && n_len < (d_len - 1) << 1 {
                        Some((q_len, n_len, d_len))
                    } else {
                        None
                    }
                },
            ),
            UnsignedVecTripleLenGenerator1,
        )
        .filter_map(|(_, (q, n, d))| {
            if *d.last().unwrap() != 0 {
                Some((q, n, d))
            } else {
                None
            }
        }),
    )
}

pub fn exhaustive_unsigned_vec_triple_gen_var_46() -> It<(Vec<Limb>, Vec<Limb>, Vec<Limb>)> {
    Box::new(
        exhaustive_dependent_pairs(
            bit_distributor_sequence(
                BitDistributorOutputType::tiny(),
                BitDistributorOutputType::normal(1),
            ),
            exhaustive_triples_from_single(primitive_int_increasing_inclusive_range(2, u64::MAX))
                .filter_map(|(q_len, n_len, d_len)| {
                    if q_len >= n_len && n_len >= d_len {
                        Some((q_len, n_len, d_len))
                    } else {
                        None
                    }
                }),
            UnsignedVecTripleLenGenerator1,
        )
        .filter_map(
            |(_, (q, n, d)): (_, (Vec<Limb>, Vec<Limb>, Vec<Limb>))| {
                if d[0].odd() { Some((q, n, d)) } else { None }
            },
        ),
    )
}

pub fn exhaustive_unsigned_vec_triple_gen_var_47() -> It<(Vec<Limb>, Vec<Limb>, Vec<Limb>)> {
    Box::new(
        exhaustive_dependent_pairs(
            bit_distributor_sequence(
                BitDistributorOutputType::tiny(),
                BitDistributorOutputType::normal(1),
            ),
            exhaustive_triples_from_single(primitive_int_increasing_inclusive_range(1, u64::MAX))
                .filter_map(|(q_len, n_len, d_len)| {
                    if q_len >= n_len && n_len >= d_len {
                        Some((q_len, n_len, d_len))
                    } else {
                        None
                    }
                }),
            UnsignedVecTripleLenGenerator1,
        )
        .filter_map(
            |(_, (q, n, d)): (_, (Vec<Limb>, Vec<Limb>, Vec<Limb>))| {
                if d[0].odd() { Some((q, n, d)) } else { None }
            },
        ),
    )
}

pub fn exhaustive_unsigned_vec_triple_gen_var_48() -> It<(Vec<Limb>, Vec<Limb>, Vec<Limb>)> {
    Box::new(
        exhaustive_dependent_pairs(
            bit_distributor_sequence(
                BitDistributorOutputType::tiny(),
                BitDistributorOutputType::normal(1),
            ),
            exhaustive_triples_from_single(primitive_int_increasing_inclusive_range(1, u64::MAX))
                .filter_map(|(q_len, n_len, d_len)| {
                    if q_len + 1 >= n_len {
                        Some((q_len, n_len, d_len))
                    } else {
                        None
                    }
                }),
            UnsignedVecTripleLenGenerator1,
        )
        .filter_map(|(_, (q, n, d)): (_, (Vec<Limb>, Vec<Limb>, Vec<Limb>))| {
            if *d.last().unwrap() == 0 {
                return None;
            }
            let mut new_n = limbs_mul(&n, &d);
            if *new_n.last().unwrap() == 0 {
                new_n.pop();
            }
            if q.len() + d.len() > new_n.len() {
                Some((q, new_n, d))
            } else {
                None
            }
        }),
    )
}

pub fn exhaustive_unsigned_vec_triple_gen_var_49() -> It<(Vec<Limb>, Vec<Limb>, Vec<Limb>)> {
    Box::new(
        exhaustive_dependent_pairs(
            bit_distributor_sequence(
                BitDistributorOutputType::tiny(),
                BitDistributorOutputType::normal(1),
            ),
            exhaustive_triples_from_single(primitive_int_increasing_inclusive_range(1, u64::MAX))
                .filter_map(|(q_len, n_len, mut d_len)| {
                    d_len = d_len.checked_add(1)?;
                    if q_len + 1 >= n_len {
                        Some((q_len, n_len, d_len))
                    } else {
                        None
                    }
                }),
            UnsignedVecTripleLenGenerator1,
        )
        .filter_map(|(_, (q, n, d)): (_, (Vec<Limb>, Vec<Limb>, Vec<Limb>))| {
            if *d.last().unwrap() == 0 {
                return None;
            }
            let mut new_n = limbs_mul(&n, &d);
            if *new_n.last().unwrap() == 0 {
                new_n.pop();
            }
            if q.len() > new_n.len() - d.len() {
                Some((q, n, d))
            } else {
                None
            }
        }),
    )
}

// vars 50 through 53 are in malachite-base.

pub(crate) fn limbs_eq_mod_map(
    xs: &[Limb],
    ys: Vec<Limb>,
    m: Vec<Limb>,
) -> (Vec<Limb>, Vec<Limb>, Vec<Limb>) {
    let mut product_limbs = if xs.is_empty() {
        Vec::new()
    } else {
        limbs_mul(xs, &m)
    };
    if product_limbs.last() == Some(&0) {
        product_limbs.pop();
    }
    limbs_vec_add_in_place_left(&mut product_limbs, &ys);
    (product_limbs, ys, m)
}

pub fn exhaustive_unsigned_vec_triple_gen_var_54() -> It<(Vec<Limb>, Vec<Limb>, Vec<Limb>)> {
    Box::new(
        exhaustive_triples_from_single(
            exhaustive_vecs_min_length(2, exhaustive_unsigneds())
                .filter(|xs| *xs.last().unwrap() != 0),
        )
        .map(|(xs, ys, m)| limbs_eq_mod_map(&xs, ys, m)),
    )
}

pub fn exhaustive_unsigned_vec_triple_gen_var_55() -> It<(Vec<Limb>, Vec<Limb>, Vec<Limb>)> {
    Box::new(
        exhaustive_triples_from_single(
            exhaustive_vecs_min_length(2, exhaustive_unsigneds())
                .filter(|xs| *xs.last().unwrap() != 0),
        )
        .filter(|(xs, ys, m)| !limbs_eq_mod_ref_ref_ref(xs, ys, m)),
    )
}

pub fn exhaustive_unsigned_vec_triple_gen_var_56() -> It<(Vec<Limb>, Vec<Limb>, Vec<Limb>)> {
    Box::new(
        exhaustive_pairs(
            exhaustive_dependent_pairs(
                bit_distributor_sequence(
                    BitDistributorOutputType::tiny(),
                    BitDistributorOutputType::normal(1),
                ),
                exhaustive_pairs_from_single(exhaustive_unsigneds()).filter_map(
                    |(q_len, n_len): (u64, u64)| {
                        Some((q_len.checked_add(n_len)?, n_len.checked_add(2)?))
                    },
                ),
                UnsignedVecPairLenGenerator1,
            ),
            exhaustive_pairs(
                primitive_int_increasing_inclusive_range(
                    Limb::power_of_2(Limb::WIDTH - 1),
                    Limb::MAX,
                ),
                exhaustive_unsigneds(),
            ),
        )
        .map(|((_, (q, n)), (d_1, d_0))| (q, n, vec![d_0, d_1])),
    )
}

// var 57 is in malachite-base.

pub fn exhaustive_unsigned_vec_triple_gen_var_58<T: PrimitiveUnsigned>()
-> It<(Vec<T>, Vec<T>, Vec<T>)> {
    exhaustive_mul_helper(
        &|x, y| {
            limbs_mul_greater_to_out_toom_44_input_sizes_valid(x, y)
                && limbs_mul_greater_to_out_toom_44_input_sizes_valid(x, y)
        },
        7,
        7,
    )
}

// var 59 is in malachite-base.

// -- (Vec<PrimitiveUnsigned> * 4) --

#[allow(clippy::type_complexity)]
pub fn exhaustive_unsigned_vec_quadruple_gen_var_1()
-> It<(Vec<Limb>, Vec<Limb>, Vec<Limb>, Vec<Limb>)> {
    Box::new(
        exhaustive_dependent_pairs(
            bit_distributor_sequence(
                BitDistributorOutputType::tiny(),
                BitDistributorOutputType::normal(1),
            ),
            exhaustive_quadruples_from_single(exhaustive_unsigneds::<u64>()).filter_map(
                |(mut q_len, mut r_len, mut n_len, mut d_len)| {
                    q_len = q_len.checked_add(1)?;
                    r_len = r_len.checked_add(2)?;
                    n_len = n_len.checked_add(2)?;
                    d_len = d_len.checked_add(2)?;
                    if r_len >= d_len && n_len >= d_len && q_len > n_len - d_len {
                        Some((q_len, r_len, n_len, d_len))
                    } else {
                        None
                    }
                },
            ),
            UnsignedVecQuadrupleLenGenerator1,
        )
        .filter_map(|(_, (q, r, n, d))| {
            if *d.last().unwrap() != 0 {
                Some((q, r, n, d))
            } else {
                None
            }
        }),
    )
}

#[allow(clippy::type_complexity)]
pub fn exhaustive_unsigned_vec_quadruple_gen_var_2()
-> It<(Vec<Limb>, Vec<Limb>, Vec<Limb>, Vec<Limb>)> {
    Box::new(
        exhaustive_dependent_pairs(
            bit_distributor_sequence(
                BitDistributorOutputType::tiny(),
                BitDistributorOutputType::normal(1),
            ),
            exhaustive_quadruples_from_single(exhaustive_unsigneds::<u64>()).filter_map(
                |(mut q_len, mut r_len, mut n_len, mut d_len)| {
                    q_len = q_len.checked_add(2)?;
                    r_len = r_len.checked_add(2)?;
                    n_len = n_len.checked_add(4)?;
                    d_len = d_len.checked_add(2)?;
                    if n_len >= d_len + 2 && q_len >= n_len - d_len && r_len >= d_len {
                        Some((q_len, r_len, n_len, d_len))
                    } else {
                        None
                    }
                },
            ),
            UnsignedVecQuadrupleLenGenerator1,
        )
        .filter_map(
            |(_, (q, r, n, d)): (_, (Vec<Limb>, Vec<Limb>, Vec<Limb>, Vec<Limb>))| {
                if d[0].odd() { Some((q, r, n, d)) } else { None }
            },
        ),
    )
}

#[allow(clippy::type_complexity)]
pub fn exhaustive_unsigned_vec_quadruple_gen_var_3()
-> It<(Vec<Limb>, Vec<Limb>, Vec<Limb>, Vec<Limb>)> {
    Box::new(
        exhaustive_dependent_pairs(
            bit_distributor_sequence(
                BitDistributorOutputType::tiny(),
                BitDistributorOutputType::normal(1),
            ),
            exhaustive_quadruples_from_single(exhaustive_unsigneds::<u64>()).filter_map(
                |(mut q_len, mut r_len, mut n_len, mut d_len)| {
                    q_len = q_len.checked_add(4)?;
                    r_len = r_len.checked_add(2)?;
                    n_len = n_len.checked_add(4)?;
                    d_len = d_len.checked_add(2)?;
                    if n_len >= d_len + 2 && q_len >= n_len - d_len && r_len >= d_len {
                        Some((q_len, r_len, n_len, d_len))
                    } else {
                        None
                    }
                },
            ),
            UnsignedVecQuadrupleLenGenerator1,
        )
        .filter_map(
            #[allow(clippy::type_complexity)]
            |(_, (q, r, n, d)): (_, (Vec<Limb>, Vec<Limb>, Vec<Limb>, Vec<Limb>))| {
                if d[0].odd() { Some((q, r, n, d)) } else { None }
            },
        ),
    )
}

#[allow(clippy::type_complexity)]
pub fn exhaustive_unsigned_vec_quadruple_gen_var_4()
-> It<(Vec<Limb>, Vec<Limb>, Vec<Limb>, Vec<Limb>)> {
    Box::new(
        exhaustive_dependent_pairs(
            bit_distributor_sequence(
                BitDistributorOutputType::tiny(),
                BitDistributorOutputType::normal(1),
            ),
            exhaustive_quadruples_from_single(exhaustive_unsigneds::<u64>()).filter_map(
                |(mut q_len, mut r_len, mut n_len, mut d_len)| {
                    q_len = q_len.checked_add(1)?;
                    r_len = r_len.checked_add(2)?;
                    n_len = n_len.checked_add(2)?;
                    d_len = d_len.checked_add(2)?;
                    if r_len >= d_len
                        && n_len >= d_len
                        && q_len > n_len - d_len
                        && (d_len << 1) > n_len + 1
                    {
                        Some((q_len, r_len, n_len, d_len))
                    } else {
                        None
                    }
                },
            ),
            UnsignedVecQuadrupleLenGenerator1,
        )
        .filter_map(|(_, (q, r, n, d))| {
            if *d.last().unwrap() != 0 {
                Some((q, r, n, d))
            } else {
                None
            }
        }),
    )
}

#[allow(clippy::type_complexity)]
pub fn exhaustive_unsigned_vec_quadruple_gen_var_5()
-> It<(Vec<Limb>, Vec<Limb>, Vec<Limb>, Vec<Limb>)> {
    Box::new(
        exhaustive_dependent_pairs(
            bit_distributor_sequence(
                BitDistributorOutputType::tiny(),
                BitDistributorOutputType::normal(1),
            ),
            exhaustive_quadruples_from_single(exhaustive_unsigneds::<u64>()).filter_map(
                |(mut q_len, mut r_len, mut n_len, mut d_len)| {
                    q_len = q_len.checked_add(1)?;
                    r_len = r_len.checked_add(2)?;
                    n_len = n_len.checked_add(3)?;
                    d_len = d_len.checked_add(2)?;
                    if r_len >= d_len && n_len > d_len && q_len + d_len >= n_len {
                        Some((q_len, r_len, n_len, d_len))
                    } else {
                        None
                    }
                },
            ),
            UnsignedVecQuadrupleLenGenerator1,
        )
        .filter_map(
            #[allow(clippy::type_complexity)]
            |(_, (q, r, n, mut d)): (_, (Vec<Limb>, Vec<Limb>, Vec<Limb>, Vec<Limb>))| {
                let d_last = d.last_mut().unwrap();
                if d_last.get_highest_bit() {
                    None
                } else {
                    d_last.set_bit(Limb::WIDTH - 1);
                    Some((q, r, n, d))
                }
            },
        ),
    )
}

#[allow(clippy::type_complexity)]
pub fn exhaustive_unsigned_vec_quadruple_gen_var_6()
-> It<(Vec<Limb>, Vec<Limb>, Vec<Limb>, Vec<Limb>)> {
    Box::new(
        exhaustive_dependent_pairs(
            bit_distributor_sequence(
                BitDistributorOutputType::tiny(),
                BitDistributorOutputType::normal(1),
            ),
            exhaustive_quadruples_from_single(exhaustive_unsigneds::<u64>()).filter_map(
                |(out_len, mut b_len, e_len, mut m_len)| {
                    b_len = b_len.checked_add(1)?;
                    m_len = m_len.checked_add(1)?;
                    if out_len >= m_len {
                        Some((out_len, b_len, e_len, m_len))
                    } else {
                        None
                    }
                },
            ),
            UnsignedVecQuadrupleLenGenerator1,
        )
        .filter_map(
            #[allow(clippy::type_complexity)]
            |(_, (out, bs, es, ms)): (_, (Vec<Limb>, Vec<Limb>, Vec<Limb>, Vec<Limb>))| {
                if (es.len() > 1 || es.len() == 1 && es[0] > 1)
                    && *bs.last().unwrap() != 0
                    && *es.last().unwrap() != 0
                    && *ms.last().unwrap() != 0
                {
                    Some((out, bs, es, ms))
                } else {
                    None
                }
            },
        ),
    )
}

#[allow(clippy::type_complexity)]
pub fn exhaustive_unsigned_vec_quadruple_gen_var_7()
-> It<(Vec<Limb>, Vec<Limb>, Vec<Limb>, Vec<Limb>)> {
    Box::new(
        exhaustive_unsigned_vec_quadruple_gen_var_6().filter_map(|(out, bs, es, mut ms)| {
            let m = &mut ms[0];
            *m = m.arithmetic_checked_shl(1)?;
            *m |= 1;
            Some((out, bs, es, ms))
        }),
    )
}

// -- large types --

// vars 1 through 4 are in malachite-base

fn exhaustive_half_gcd_matrices_with_size(s: usize, n: usize) -> It<OwnedHalfGcdMatrix> {
    assert_ne!(n, 0);
    assert!(n <= s);
    Box::new(
        exhaustive_quadruples_from_single(exhaustive_vecs_fixed_length_from_single(
            u64::exact_from(n),
            exhaustive_unsigneds(),
        ))
        .map(move |(mut m00, m01, m10, m11)| {
            m00.resize(s << 2, 0);
            m00[s..s + n].copy_from_slice(&m01);
            m00[s << 1..(s << 1) + n].copy_from_slice(&m10);
            m00[s * 3..s * 3 + n].copy_from_slice(&m11);
            half_gcd_matrix_create(s, n, m00)
        }),
    )
}

struct HalfGcdMatrixGenerator;

impl ExhaustiveDependentPairsYsGenerator<(usize, usize), OwnedHalfGcdMatrix, It<OwnedHalfGcdMatrix>>
    for HalfGcdMatrixGenerator
{
    #[inline]
    fn get_ys(&self, t: &(usize, usize)) -> It<OwnedHalfGcdMatrix> {
        let &(n, s) = t;
        exhaustive_half_gcd_matrices_with_size(s, n)
    }
}

fn exhaustive_half_gcd_matrices() -> It<OwnedHalfGcdMatrix> {
    Box::new(
        exhaustive_dependent_pairs(
            bit_distributor_sequence(
                BitDistributorOutputType::normal(1),
                BitDistributorOutputType::normal(1),
            ),
            exhaustive_ordered_unique_pairs(exhaustive_positive_primitive_ints()),
            HalfGcdMatrixGenerator,
        )
        .map(|p| p.1),
    )
}

struct HalfGcdMatrixAndVecGenerator;

impl
    ExhaustiveDependentPairsYsGenerator<
        (usize, usize, usize),
        (OwnedHalfGcdMatrix, Vec<Limb>, u8),
        It<(OwnedHalfGcdMatrix, Vec<Limb>, u8)>,
    > for HalfGcdMatrixAndVecGenerator
{
    #[inline]
    fn get_ys(&self, t: &(usize, usize, usize)) -> It<(OwnedHalfGcdMatrix, Vec<Limb>, u8)> {
        let &(qs_len, m_n, m_s) = t;
        reshape_2_1_to_3(Box::new(lex_pairs(
            exhaustive_pairs(
                exhaustive_half_gcd_matrices_with_size(m_s, m_n),
                exhaustive_vecs_fixed_length_from_single(
                    u64::exact_from(qs_len),
                    exhaustive_unsigneds(),
                ),
            ),
            0..=1,
        )))
    }
}

pub fn exhaustive_large_type_gen_var_5() -> It<(OwnedHalfGcdMatrix, Vec<Limb>, u8)> {
    Box::new(
        exhaustive_dependent_pairs(
            bit_distributor_sequence(
                BitDistributorOutputType::normal(1),
                BitDistributorOutputType::normal(1),
            ),
            exhaustive_triples_from_single(exhaustive_unsigneds::<usize>()).filter_map(
                |(x, y, z)| {
                    let qs_len = x.checked_add(1)?;
                    let m_n = qs_len.checked_add(y)?;
                    let m_s_1 = m_n.checked_add(qs_len)?.checked_add(z)?;
                    let m_s_2 = m_n.checked_add(2)?.checked_add(z)?;
                    Some((qs_len, m_n, max(m_s_1, m_s_2)))
                },
            ),
            HalfGcdMatrixAndVecGenerator,
        )
        .map(|p| p.1),
    )
}

fn exhaustive_half_gcd_matrices_1() -> It<HalfGcdMatrix1> {
    Box::new(
        exhaustive_quadruples_from_single(exhaustive_unsigneds()).map(|(m00, m01, m10, m11)| {
            HalfGcdMatrix1 {
                data: [[m00, m01], [m10, m11]],
            }
        }),
    )
}

#[allow(clippy::type_complexity)]
pub fn exhaustive_large_type_gen_var_6() -> It<(HalfGcdMatrix1, Vec<Limb>, Vec<Limb>, Vec<Limb>)> {
    reshape_1_3_to_4(Box::new(exhaustive_pairs(
        exhaustive_half_gcd_matrices_1(),
        exhaustive_dependent_pairs(
            bit_distributor_sequence(
                BitDistributorOutputType::normal(1),
                BitDistributorOutputType::normal(1),
            ),
            exhaustive_triples_from_single(exhaustive_unsigneds::<u64>()).filter_map(
                |(x, y, z)| {
                    let xs_len = x;
                    let ys_len = x.checked_add(1)?.checked_add(y)?;
                    let out_len = x.checked_add(1)?.checked_add(z)?;
                    Some((out_len, xs_len, ys_len))
                },
            ),
            UnsignedVecTripleLenGenerator1,
        )
        .map(|p| p.1),
    )))
}

pub fn exhaustive_large_type_gen_var_7() -> It<(OwnedHalfGcdMatrix, HalfGcdMatrix1)> {
    Box::new(exhaustive_pairs(
        exhaustive_half_gcd_matrices(),
        exhaustive_quadruples_from_single(primitive_int_increasing_range(
            0,
            Limb::power_of_2(Limb::WIDTH - 1),
        ))
        .map(|(m00, m01, m10, m11)| HalfGcdMatrix1 {
            data: [[m00, m01], [m10, m11]],
        }),
    ))
}

struct MatrixMul22Generator;
pub(crate) type T8 = (
    Vec<Limb>,
    Vec<Limb>,
    Vec<Limb>,
    Vec<Limb>,
    usize,
    Vec<Limb>,
    Vec<Limb>,
    Vec<Limb>,
    Vec<Limb>,
);

impl ExhaustiveDependentPairsYsGenerator<(u64, u64), T8, It<T8>> for MatrixMul22Generator {
    #[inline]
    fn get_ys(&self, p: &(u64, u64)) -> It<T8> {
        let &(ys_len, xs_len) = p;
        Box::new(
            exhaustive_pairs(
                exhaustive_quadruples_from_single(exhaustive_vecs_fixed_length_from_single(
                    ys_len + xs_len + 1,
                    exhaustive_unsigneds(),
                )),
                exhaustive_quadruples_from_single(exhaustive_vecs_fixed_length_from_single(
                    ys_len,
                    exhaustive_unsigneds(),
                )),
            )
            .map(
                move |((xs00, xs01, xs10, xs11), (ys00, ys01, ys10, ys11))| {
                    (
                        xs00,
                        xs01,
                        xs10,
                        xs11,
                        usize::exact_from(xs_len),
                        ys00,
                        ys01,
                        ys10,
                        ys11,
                    )
                },
            ),
        )
    }
}

pub fn exhaustive_large_type_gen_var_8() -> It<T8> {
    Box::new(
        exhaustive_dependent_pairs(
            bit_distributor_sequence(
                BitDistributorOutputType::normal(1),
                BitDistributorOutputType::normal(1),
            ),
            exhaustive_pairs_from_single(exhaustive_positive_primitive_ints()),
            MatrixMul22Generator,
        )
        .map(|p| p.1),
    )
}

// var 9 is in malachite-base.

pub fn exhaustive_large_type_gen_var_10() -> It<(Vec<Limb>, Vec<Limb>, Limb, Limb)> {
    reshape_2_2_to_4(Box::new(exhaustive_pairs(
        exhaustive_dependent_pairs(
            bit_distributor_sequence(
                BitDistributorOutputType::tiny(),
                BitDistributorOutputType::normal(1),
            ),
            // TODO
            exhaustive_pairs_from_single(exhaustive_positive_primitive_ints())
                .filter(|(x, y)| x >= y),
            UnsignedVecPairLenGenerator1,
        )
        .map(|p| p.1),
        exhaustive_pairs(factors_of_limb_max().into_iter(), exhaustive_unsigneds()),
    )))
}

#[allow(clippy::type_complexity)]
pub fn exhaustive_large_type_gen_var_11() -> It<(Vec<Limb>, Vec<Limb>, Vec<Limb>, Limb)> {
    Box::new(
        exhaustive_pairs(
            exhaustive_dependent_pairs(
                bit_distributor_sequence(
                    BitDistributorOutputType::tiny(),
                    BitDistributorOutputType::normal(1),
                ),
                exhaustive_triples_from_single(exhaustive_unsigneds::<u64>()).filter_map(
                    |(q_len, mut n_len, mut d_init_len)| {
                        n_len = n_len.checked_add(3)?;
                        d_init_len = d_init_len.checked_add(2)?;
                        let d_len = d_init_len + 1;
                        if n_len >= d_len && q_len >= n_len - d_len {
                            Some((q_len, n_len, d_init_len))
                        } else {
                            None
                        }
                    },
                ),
                UnsignedVecTripleLenGenerator1,
            )
            .map(|p| p.1),
            primitive_int_increasing_inclusive_range(Limb::power_of_2(Limb::WIDTH - 1), Limb::MAX),
        )
        .map(|((q, n, mut d_init), d_last)| {
            d_init.push(d_last);
            let inverse =
                limbs_two_limb_inverse_helper(d_init[d_init.len() - 1], d_init[d_init.len() - 2]);
            (q, n, d_init, inverse)
        }),
    )
}

#[allow(clippy::type_complexity)]
pub fn exhaustive_large_type_gen_var_12() -> It<(Vec<Limb>, Vec<Limb>, Vec<Limb>, Limb)> {
    Box::new(
        exhaustive_pairs(
            exhaustive_dependent_pairs(
                bit_distributor_sequence(
                    BitDistributorOutputType::tiny(),
                    BitDistributorOutputType::normal(1),
                ),
                exhaustive_triples_from_single(exhaustive_unsigneds::<u64>()).filter_map(
                    |(mut q_len, mut n_len, mut d_init_len)| {
                        q_len = q_len.checked_add(3)?;
                        n_len = n_len.checked_add(9)?;
                        d_init_len = d_init_len.checked_add(5)?;
                        let d_len = d_init_len + 1;
                        if n_len >= d_len + 3 && q_len >= n_len - d_len {
                            Some((q_len, n_len, d_init_len))
                        } else {
                            None
                        }
                    },
                ),
                UnsignedVecTripleLenGenerator1,
            )
            .map(|p| p.1),
            primitive_int_increasing_inclusive_range(Limb::power_of_2(Limb::WIDTH - 1), Limb::MAX),
        )
        .map(|((q, n, mut d_init), d_last)| {
            d_init.push(d_last);
            let inverse =
                limbs_two_limb_inverse_helper(d_init[d_init.len() - 1], d_init[d_init.len() - 2]);
            (q, n, d_init, inverse)
        }),
    )
}

#[allow(clippy::type_complexity)]
pub fn exhaustive_large_type_gen_var_13() -> It<(Vec<Limb>, Vec<Limb>, Vec<Limb>, Limb)> {
    Box::new(
        exhaustive_dependent_pairs(
            bit_distributor_sequence(
                BitDistributorOutputType::tiny(),
                BitDistributorOutputType::normal(1),
            ),
            // TODO
            exhaustive_triples_from_single(exhaustive_positive_primitive_ints())
                .filter(|&(q_len, n_len, d_len)| q_len >= n_len && n_len >= d_len),
            UnsignedVecTripleLenGenerator1,
        )
        .filter_map(|(_, (q, n, d)): (_, (Vec<Limb>, Vec<Limb>, Vec<Limb>))| {
            if d[0].even() {
                None
            } else {
                let inverse = limbs_modular_invert_limb(d[0]).wrapping_neg();
                Some((q, n, d, inverse))
            }
        }),
    )
}

#[allow(clippy::type_complexity)]
pub fn exhaustive_large_type_gen_var_14() -> It<(Vec<Limb>, Vec<Limb>, Vec<Limb>, Limb)> {
    Box::new(
        exhaustive_dependent_pairs(
            bit_distributor_sequence(
                BitDistributorOutputType::tiny(),
                BitDistributorOutputType::normal(1),
            ),
            exhaustive_triples_from_single(exhaustive_positive_primitive_ints::<u64>()).filter_map(
                |(mut q_len, mut n_len, d_len)| {
                    q_len = q_len.checked_add(1)?;
                    n_len = n_len.checked_add(1)?;
                    if q_len >= n_len && n_len > d_len {
                        Some((q_len, n_len, d_len))
                    } else {
                        None
                    }
                },
            ),
            UnsignedVecTripleLenGenerator1,
        )
        .filter_map(|(_, (q, n, d)): (_, (Vec<Limb>, Vec<Limb>, Vec<Limb>))| {
            if d[0].even() {
                None
            } else {
                let inverse = limbs_modular_invert_limb(d[0]).wrapping_neg();
                Some((q, n, d, inverse))
            }
        }),
    )
}

#[allow(clippy::type_complexity)]
pub fn exhaustive_large_type_gen_var_15() -> It<(Vec<Limb>, Vec<Limb>, Vec<Limb>, Limb)> {
    Box::new(
        exhaustive_dependent_pairs(
            bit_distributor_sequence(
                BitDistributorOutputType::tiny(),
                BitDistributorOutputType::normal(1),
            ),
            exhaustive_triples_from_single(primitive_int_increasing_inclusive_range(2, u64::MAX))
                .filter_map(|(mut q_len, mut n_len, d_len)| {
                    q_len = q_len.checked_add(1)?;
                    n_len = n_len.checked_add(1)?;
                    if q_len >= n_len && n_len > d_len {
                        Some((q_len, n_len, d_len))
                    } else {
                        None
                    }
                }),
            UnsignedVecTripleLenGenerator1,
        )
        .filter_map(|(_, (q, n, d)): (_, (Vec<Limb>, Vec<Limb>, Vec<Limb>))| {
            if d[0].even() {
                None
            } else {
                let inverse = limbs_modular_invert_limb(d[0]).wrapping_neg();
                Some((q, n, d, inverse))
            }
        }),
    )
}

#[allow(clippy::type_complexity)]
pub fn exhaustive_large_type_gen_var_16() -> It<(Vec<Limb>, Vec<Limb>, Vec<Limb>, Limb)> {
    Box::new(
        exhaustive_dependent_pairs(
            bit_distributor_sequence(
                BitDistributorOutputType::tiny(),
                BitDistributorOutputType::normal(1),
            ),
            // TODO
            exhaustive_triples_from_single(primitive_int_increasing_inclusive_range(2, u64::MAX))
                .filter(|&(q_len, n_len, d_len)| q_len >= n_len && n_len >= d_len),
            UnsignedVecTripleLenGenerator1,
        )
        .filter_map(|(_, (q, n, d)): (_, (Vec<Limb>, Vec<Limb>, Vec<Limb>))| {
            if d[0].even() {
                None
            } else {
                let inverse = limbs_modular_invert_limb(d[0]).wrapping_neg();
                Some((q, n, d, inverse))
            }
        }),
    )
}

#[allow(clippy::type_complexity)]
pub fn exhaustive_large_type_gen_var_17() -> It<(Vec<Limb>, Vec<Limb>, Vec<Limb>, Limb)> {
    Box::new(
        exhaustive_vecs_min_length(1, exhaustive_unsigneds::<Limb>()).filter_map(|d| {
            if d[0].even() {
                None
            } else {
                let inverse = limbs_modular_invert_limb(d[0]).wrapping_neg();
                let is = vec![0; d.len()];
                let scratch = vec![0; limbs_modular_invert_scratch_len(d.len())];
                Some((is, scratch, d, inverse))
            }
        }),
    )
}

pub fn exhaustive_large_type_gen_var_18() -> It<(Vec<Limb>, usize, Limb, Limb, u64)> {
    Box::new(
        exhaustive_triples(
            exhaustive_vecs(exhaustive_unsigneds()),
            exhaustive_unsigneds(),
            exhaustive_positive_primitive_ints(),
        )
        .filter_map(|(ns, fraction_len, d)| {
            if ns.len() <= fraction_len {
                None
            } else {
                let shift = LeadingZeros::leading_zeros(d);
                let d_inv = limbs_invert_limb::<DoubleLimb, Limb>(d << shift);
                Some((ns, fraction_len, d, d_inv, shift))
            }
        }),
    )
}

#[allow(clippy::type_complexity)]
pub fn exhaustive_large_type_gen_var_19() -> It<(Vec<Limb>, usize, Vec<Limb>, Limb, Limb, u64)> {
    Box::new(
        exhaustive_quadruples_xyxz(
            exhaustive_vecs(exhaustive_unsigneds()),
            exhaustive_unsigneds(),
            exhaustive_positive_primitive_ints(),
        )
        .filter_map(|(out, fraction_len, ns, d)| {
            if ns.is_empty() || out.len() < ns.len() + fraction_len {
                None
            } else {
                let shift = LeadingZeros::leading_zeros(d);
                let d_inv = limbs_invert_limb::<DoubleLimb, Limb>(d << shift);
                Some((out, fraction_len, ns, d, d_inv, shift))
            }
        }),
    )
}

#[allow(clippy::type_complexity)]
pub fn exhaustive_large_type_gen_var_20()
-> It<(Vec<Limb>, Vec<Limb>, Vec<Limb>, Vec<Limb>, usize, usize)> {
    Box::new(
        exhaustive_quintuples_xyyyz(
            exhaustive_vecs_min_length(2, exhaustive_unsigneds()),
            exhaustive_vecs(exhaustive_unsigneds()),
            primitive_int_increasing_inclusive_range(3, u32::MAX),
        )
        .filter_map(|(ds, mut scratch, mut qs, mut rs_hi, n_len)| {
            let n_len = usize::wrapping_from(n_len);
            let d_len = ds.len();
            if n_len < d_len {
                return None;
            }
            let i_len = limbs_div_mod_barrett_is_len(n_len - d_len, d_len);
            if i_len == 0 || qs.len() < i_len {
                return None;
            }
            qs.truncate(i_len);
            if rs_hi.len() < i_len {
                return None;
            }
            rs_hi.truncate(i_len);
            let scratch_len = limbs_mul_mod_base_pow_n_minus_1_next_size(d_len + 1);
            let x = limbs_div_mod_barrett_scratch_len(n_len, d_len);
            if x < i_len {
                return None;
            }
            let actual_scratch_len = x - i_len;
            if actual_scratch_len < d_len + i_len || scratch.len() < actual_scratch_len {
                return None;
            }
            scratch.truncate(actual_scratch_len);
            Some((scratch, ds, qs, rs_hi, scratch_len, i_len))
        }),
    )
}

#[allow(clippy::type_complexity)]
pub(crate) fn large_type_filter_map_1(
    s: (Limb, Limb, Limb, Limb, Limb, Limb),
) -> Option<(Limb, Limb, Limb, Limb, Limb, Limb, Limb, Limb, Limb)> {
    let (x_1, x_0, y_1, y_0, m_1, m_0) = s;
    if m_1 == 0
        || m_1 == 1 && m_0 == 0
        || x_1 > m_1
        || y_1 > m_1
        || x_1 == m_1 && x_0 > m_0
        || y_1 == m_1 && y_0 > m_0
    {
        None
    } else {
        let (inv_2, inv_1, inv_0) = limbs_precompute_mod_mul_two_limbs(m_1, m_0);
        Some((x_1, x_0, y_1, y_0, m_1, m_0, inv_2, inv_1, inv_0))
    }
}

#[allow(clippy::type_complexity)]
pub fn exhaustive_large_type_gen_var_21()
-> It<(Limb, Limb, Limb, Limb, Limb, Limb, Limb, Limb, Limb)> {
    Box::new(
        exhaustive_sextuples_from_single(exhaustive_unsigneds())
            .filter_map(large_type_filter_map_1),
    )
}

// var 22 is in malachite-base.

struct RationalFromPowerOf2DigitsGenerator;

impl
    ExhaustiveDependentPairsYsGenerator<
        u64,
        (Vec<Natural>, FoerSequence<Natural>),
        It<(Vec<Natural>, FoerSequence<Natural>)>,
    > for RationalFromPowerOf2DigitsGenerator
{
    #[inline]
    fn get_ys(&self, log_base: &u64) -> It<(Vec<Natural>, FoerSequence<Natural>)> {
        Box::new(exhaustive_pairs(
            exhaustive_vecs(exhaustive_natural_range(
                Natural::ZERO,
                Natural::power_of_2(*log_base),
            )),
            exhaustive_foer_sequences(exhaustive_natural_range(
                Natural::ZERO,
                Natural::power_of_2(*log_base),
            )),
        ))
    }
}

pub fn exhaustive_large_type_gen_var_23() -> It<(u64, Vec<Natural>, FoerSequence<Natural>)> {
    reshape_1_2_to_3(Box::new(exhaustive_dependent_pairs(
        ruler_sequence(),
        exhaustive_positive_primitive_ints(),
        RationalFromPowerOf2DigitsGenerator,
    )))
}

pub fn exhaustive_large_type_gen_var_24() -> It<(Vec<Natural>, FoerSequence<Natural>)> {
    RationalFromPowerOf2DigitsGenerator.get_ys(&1)
}

struct RationalFromDigitsGenerator;

impl
    ExhaustiveDependentPairsYsGenerator<
        Natural,
        (Vec<Natural>, FoerSequence<Natural>),
        It<(Vec<Natural>, FoerSequence<Natural>)>,
    > for RationalFromDigitsGenerator
{
    #[inline]
    fn get_ys(&self, base: &Natural) -> It<(Vec<Natural>, FoerSequence<Natural>)> {
        Box::new(exhaustive_pairs(
            exhaustive_vecs(exhaustive_natural_range(Natural::ZERO, base.clone())),
            exhaustive_foer_sequences(exhaustive_natural_range(Natural::ZERO, base.clone())),
        ))
    }
}

pub fn exhaustive_large_type_gen_var_25() -> It<(Natural, Vec<Natural>, FoerSequence<Natural>)> {
    reshape_1_2_to_3(Box::new(exhaustive_dependent_pairs(
        ruler_sequence(),
        exhaustive_natural_range_to_infinity(Natural::TWO),
        RationalFromDigitsGenerator,
    )))
}

pub fn exhaustive_large_type_gen_var_26() -> It<(Vec<Natural>, FoerSequence<Natural>)> {
    RationalFromDigitsGenerator.get_ys(&Natural::from(10u32))
}

// All `(Vec<Limb>, u64, u64)`s `(out, b, e)` with `out` nonempty, `b` in [2, 62], and `e` positive.
// This is the input for `limbs_float_exp`.
pub fn exhaustive_unsigned_vec_unsigned_unsigned_triple_gen_var_17() -> It<(Vec<Limb>, u64, u64)> {
    Box::new(exhaustive_triples(
        exhaustive_vecs_min_length(1, exhaustive_unsigneds::<Limb>()),
        primitive_int_increasing_inclusive_range::<u64>(2, 62),
        exhaustive_positive_primitive_ints::<u64>(),
    ))
}

// All valid `(r, f, e, b0, m, rnd)` inputs for `limbs_get_str_aux`. See `get_str_aux_inputs`.
#[allow(clippy::type_complexity)]
pub fn exhaustive_large_type_gen_var_28() -> It<(Vec<Limb>, u64, i64, i64, usize, RoundingMode)> {
    Box::new(
        exhaustive_quintuples_xyyyz(
            exhaustive_vecs_min_length(1, exhaustive_unsigneds::<Limb>()),
            exhaustive_unsigneds::<u64>(),
            exhaustive_rounding_modes(),
        )
        .map(crate::test_util::generators::common::get_str_aux_inputs),
    )
}

// -- (Natural, Natural, PrimitiveUnsigned, RoundingMode) --

// All `(Natural, Natural, u64, RoundingMode)` that are valid inputs to `Natural::mul_shr_round`:
// when the `RoundingMode` is `Exact`, the shift is exact, decided by the trailing-zeros identity.
pub fn exhaustive_natural_natural_unsigned_rounding_mode_quadruple_gen_var_1()
-> It<(Natural, Natural, u64, RoundingMode)> {
    Box::new(
        lex_pairs(
            exhaustive_pairs_big_small(
                exhaustive_pairs_from_single(exhaustive_naturals()),
                exhaustive_unsigneds(),
            ),
            exhaustive_rounding_modes(),
        )
        .filter(|&(((ref x, ref y), bits), rm)| mul_shr_round_valid(x, y, bits, rm))
        .map(|(((x, y), bits), rm)| (x, y, bits, rm)),
    )
}

pub(crate) fn mul_shr_round_valid(x: &Natural, y: &Natural, bits: u64, rm: RoundingMode) -> bool {
    rm != RoundingMode::Exact
        || *x == 0u32
        || *y == 0u32
        || x.trailing_zeros().unwrap() + y.trailing_zeros().unwrap() >= bits
}

// -- (Integer, Integer, PrimitiveUnsigned, RoundingMode) --

// All `(Integer, Integer, u64, RoundingMode)` that are valid inputs to `Integer::mul_shr_round`.
pub fn exhaustive_integer_integer_unsigned_rounding_mode_quadruple_gen_var_1()
-> It<(Integer, Integer, u64, RoundingMode)> {
    Box::new(
        lex_pairs(
            exhaustive_pairs_big_small(
                exhaustive_pairs_from_single(exhaustive_integers()),
                exhaustive_unsigneds(),
            ),
            exhaustive_rounding_modes(),
        )
        .filter(|&(((ref x, ref y), bits), rm)| {
            mul_shr_round_valid(x.unsigned_abs_ref(), y.unsigned_abs_ref(), bits, rm)
        })
        .map(|(((x, y), bits), rm)| (x, y, bits, rm)),
    )
}

// The short-product-dense variant: `bits` is derived from the operands' sizes so that most of the
// product is discarded.
pub fn exhaustive_natural_natural_unsigned_rounding_mode_quadruple_gen_var_2()
-> It<(Natural, Natural, u64, RoundingMode)> {
    Box::new(
        lex_pairs(
            exhaustive_pairs_big_small(
                exhaustive_pairs_from_single(exhaustive_naturals()),
                exhaustive_unsigneds::<u64>(),
            ),
            exhaustive_rounding_modes(),
        )
        .map(|(((x, y), offset), rm)| {
            let bits = (x.significant_bits() + y.significant_bits()).saturating_sub(offset);
            (x, y, bits, rm)
        })
        .filter(|(x, y, bits, rm)| mul_shr_round_valid(x, y, *bits, *rm)),
    )
}

// -- Schönhage–Strassen (the parts are in `common.rs`) --

#[allow(clippy::type_complexity)]
pub fn exhaustive_large_type_gen_var_29() -> It<(Vec<Limb>, usize)> {
    exhaustive_ss(ss_spec_var_29())
}

#[allow(clippy::type_complexity)]
pub fn exhaustive_large_type_gen_var_30() -> It<(Vec<Limb>, usize)> {
    exhaustive_ss(ss_spec_var_30())
}

#[allow(clippy::type_complexity)]
pub fn exhaustive_large_type_gen_var_31() -> It<(Vec<Limb>, usize, u64)> {
    exhaustive_ss(ss_spec_var_31())
}

#[allow(clippy::type_complexity)]
pub fn exhaustive_large_type_gen_var_32() -> It<(Vec<Limb>, usize, Limb)> {
    exhaustive_ss(ss_spec_var_32())
}

#[allow(clippy::type_complexity)]
pub fn exhaustive_large_type_gen_var_33() -> It<(Vec<Limb>, Vec<Limb>)> {
    exhaustive_ss(ss_spec_var_33())
}

#[allow(clippy::type_complexity)]
pub fn exhaustive_large_type_gen_var_34() -> It<(Vec<Limb>, usize, usize, u64)> {
    exhaustive_ss(ss_spec_var_34())
}

#[allow(clippy::type_complexity)]
pub fn exhaustive_large_type_gen_var_35() -> It<(Vec<Limb>, usize, usize, u64)> {
    exhaustive_ss(ss_spec_var_35())
}

#[allow(clippy::type_complexity)]
pub fn exhaustive_large_type_gen_var_36() -> It<(Vec<Limb>, Vec<Limb>, usize, usize, usize)> {
    exhaustive_ss(ss_spec_var_36())
}

#[allow(clippy::type_complexity)]
pub fn exhaustive_large_type_gen_var_37() -> It<(Vec<Limb>, Vec<Limb>, usize, usize, u64)> {
    exhaustive_ss(ss_spec_var_37())
}

#[allow(clippy::type_complexity)]
pub fn exhaustive_large_type_gen_var_38() -> It<(Vec<Limb>, Vec<Limb>, usize, usize, u64)> {
    exhaustive_ss(ss_spec_var_38())
}

#[allow(clippy::type_complexity)]
pub fn exhaustive_large_type_gen_var_39() -> It<(Vec<Limb>, Vec<Limb>, usize, u64, u64)> {
    exhaustive_ss(ss_spec_var_39())
}

#[allow(clippy::type_complexity)]
pub fn exhaustive_large_type_gen_var_40() -> It<(Vec<Vec<Limb>>, usize, u64)> {
    exhaustive_ss(ss_spec_var_40())
}

#[allow(clippy::type_complexity)]
pub fn exhaustive_large_type_gen_var_41() -> It<(Vec<Vec<Limb>>, usize, u64, usize)> {
    exhaustive_ss(ss_spec_var_41())
}

#[allow(clippy::type_complexity)]
pub fn exhaustive_large_type_gen_var_42() -> It<(Vec<Vec<Limb>>, usize, u64, usize)> {
    exhaustive_ss(ss_spec_var_42())
}

#[allow(clippy::type_complexity)]
pub fn exhaustive_large_type_gen_var_43() -> It<(Vec<Vec<Limb>>, usize, u64)> {
    exhaustive_ss(ss_spec_var_43())
}

#[allow(clippy::type_complexity)]
pub fn exhaustive_large_type_gen_var_44() -> It<(Vec<Vec<Limb>>, usize, usize, u64, usize)> {
    exhaustive_ss(ss_spec_var_44())
}

#[allow(clippy::type_complexity)]
pub fn exhaustive_large_type_gen_var_45() -> It<(Vec<Vec<Limb>>, usize, usize, u64, usize, usize)> {
    exhaustive_ss(ss_spec_var_45())
}

#[allow(clippy::type_complexity)]
pub fn exhaustive_large_type_gen_var_46() -> It<(Vec<Vec<Limb>>, usize, u64, usize, usize)> {
    exhaustive_ss(ss_spec_var_46())
}

#[allow(clippy::type_complexity)]
pub fn exhaustive_large_type_gen_var_47() -> It<(
    Vec<Vec<Limb>>,
    Option<Vec<Vec<Limb>>>,
    usize,
    u64,
    usize,
    usize,
)> {
    exhaustive_ss(ss_spec_var_47())
}

#[allow(clippy::type_complexity)]
pub fn exhaustive_large_type_gen_var_48() -> It<(Vec<Limb>, Option<Vec<Limb>>, Limb, u64)> {
    exhaustive_ss_var_48()
}

#[allow(clippy::type_complexity)]
pub fn exhaustive_large_type_gen_var_49() -> It<(Vec<Limb>, Option<Vec<Limb>>, usize, u64)> {
    exhaustive_ss(ss_spec_var_49())
}

#[allow(clippy::type_complexity)]
pub fn exhaustive_large_type_gen_var_50() -> It<(Vec<Limb>, Option<Vec<Limb>>, usize, u64, u64)> {
    exhaustive_ss(ss_spec_var_50())
}

#[allow(clippy::type_complexity)]
pub fn exhaustive_large_type_gen_var_51() -> It<(Vec<Limb>, usize, usize)> {
    exhaustive_ss(ss_spec_var_51())
}

#[allow(clippy::type_complexity)]
pub fn exhaustive_large_type_gen_var_52() -> It<(Vec<Limb>, u64, usize)> {
    exhaustive_ss(ss_spec_var_52())
}

#[allow(clippy::type_complexity)]
pub fn exhaustive_large_type_gen_var_53() -> It<(Vec<Limb>, Vec<Vec<Limb>>, u64, usize)> {
    exhaustive_ss(ss_spec_var_53())
}

#[allow(clippy::type_complexity)]
pub fn exhaustive_large_type_gen_var_54() -> It<(Vec<Limb>, Vec<Vec<Limb>>, u64, usize)> {
    exhaustive_ss(ss_spec_var_54())
}

#[allow(clippy::type_complexity)]
pub fn exhaustive_large_type_gen_var_55()
-> It<(Vec<Vec<Limb>>, Option<Vec<Vec<Limb>>>, u64, usize, usize)> {
    exhaustive_ss(ss_spec_var_55())
}

#[allow(clippy::type_complexity)]
pub fn exhaustive_large_type_gen_var_56()
-> It<(Vec<Vec<Limb>>, Option<Vec<Vec<Limb>>>, u64, usize, usize)> {
    exhaustive_ss(ss_spec_var_56())
}

#[allow(clippy::type_complexity)]
pub fn exhaustive_large_type_gen_var_57() -> It<(Vec<Integer>, usize)> {
    exhaustive_ss_var_57()
}

#[allow(clippy::type_complexity)]
pub fn exhaustive_large_type_gen_var_58() -> It<(Vec<Vec<Limb>>, usize, bool)> {
    exhaustive_ss(ss_spec_var_58())
}

#[allow(clippy::type_complexity)]
pub fn exhaustive_large_type_gen_var_59() -> It<usize> {
    exhaustive_ss_var_59()
}

pub fn exhaustive_natural_vector_unsigned_vec_pair_gen_var_1() -> It<(NaturalVector, Vec<u64>)> {
    exhaustive_tuples_by_dimension(|dimension| {
        Box::new(exhaustive_pairs(
            exhaustive_natural_vectors_with_dimension(dimension),
            exhaustive_index_vecs(dimension),
        ))
    })
}

pub fn exhaustive_integer_vector_unsigned_vec_pair_gen_var_1() -> It<(IntegerVector, Vec<u64>)> {
    exhaustive_tuples_by_dimension(|dimension| {
        Box::new(exhaustive_pairs(
            exhaustive_integer_vectors_with_dimension(dimension),
            exhaustive_index_vecs(dimension),
        ))
    })
}

// Triples `(p, q, len)` where `q` has constant coefficient 0 and `len` is at most 19.
pub fn exhaustive_natural_polynomial_natural_polynomial_unsigned_triple_gen_var_3()
-> It<(NaturalPolynomial, NaturalPolynomial, u64)> {
    Box::new(
        exhaustive_triples_xxy(
            exhaustive_natural_polynomials(),
            primitive_int_increasing_inclusive_range(0, 19),
        )
        .map(|(p, q, len)| (p, q.mul_power_of_x(1), len)),
    )
}

// Triples `(p, q, len)` where `q` has constant coefficient 0 and `len` is at most 1000.
pub fn exhaustive_natural_polynomial_natural_polynomial_unsigned_triple_gen_var_4()
-> It<(NaturalPolynomial, NaturalPolynomial, u64)> {
    Box::new(
        exhaustive_triples_xxy(
            exhaustive_natural_polynomials(),
            primitive_int_increasing_inclusive_range(0, 1000),
        )
        .map(|(p, q, len)| (p, q.mul_power_of_x(1), len)),
    )
}

pub fn exhaustive_natural_polynomial_natural_polynomial_unsigned_triple_gen_var_5()
-> It<(NaturalPolynomial, NaturalPolynomial, u64)> {
    Box::new(
        exhaustive_natural_polynomial_natural_polynomial_unsigned_triple_gen_var_1()
            .filter(|(_, q, _)| q.coefficients_asc().last().is_some_and(Parity::odd)),
    )
}

pub fn exhaustive_natural_polynomial_natural_polynomial_unsigned_triple_gen_var_6()
-> It<(NaturalPolynomial, NaturalPolynomial, u64)> {
    Box::new(
        exhaustive_natural_polynomial_natural_polynomial_unsigned_triple_gen_var_5()
            .map(|(p, q, pow)| ((&q).mod_power_of_2_mul(&p, pow), q, pow)),
    )
}

pub fn exhaustive_natural_polynomial_natural_polynomial_unsigned_triple_gen_var_7()
-> It<(NaturalPolynomial, NaturalPolynomial, u64)> {
    Box::new(
        exhaustive_natural_polynomial_natural_polynomial_unsigned_triple_gen_var_6()
            .filter(|(_, q, _)| q.coefficients_asc().len() > 1),
    )
}

pub fn exhaustive_natural_polynomial_triple_natural_quadruple_gen_var_1() -> It<(
    NaturalPolynomial,
    NaturalPolynomial,
    NaturalPolynomial,
    Natural,
)> {
    Box::new(
        exhaustive_quadruples_xxxy(exhaustive_natural_polynomials(), exhaustive_naturals())
            .map(|(a, b, f, m)| {
                let m = max(max(a.height_ref(), b.height_ref()), f.height_ref()) + m + Natural::ONE;
                (a, b, f, m)
            })
            .filter(|(a, b, f, m)| {
                f.coefficients_asc()
                    .last()
                    .is_some_and(|y| y.coprime_with(m))
                    && a.len() < f.len()
                    && b.len() < f.len()
            }),
    )
}

pub fn exhaustive_natural_polynomial_triple_natural_quadruple_gen_var_2() -> It<(
    NaturalPolynomial,
    NaturalPolynomial,
    NaturalPolynomial,
    Natural,
)> {
    Box::new(
        exhaustive_quadruples_xxxy(exhaustive_natural_polynomials(), exhaustive_naturals())
            .map(|(a, b, f, m)| {
                let m = max(max(a.height_ref(), b.height_ref()), f.height_ref()) + m + Natural::ONE;
                (a, b, f, m)
            })
            .filter(|(_, b, f, m)| {
                f.coefficients_asc()
                    .last()
                    .is_some_and(|y| y.coprime_with(m))
                    && b.len() < f.len()
            }),
    )
}

pub fn exhaustive_natural_polynomial_triple_unsigned_quadruple_gen_var_1()
-> It<(NaturalPolynomial, NaturalPolynomial, NaturalPolynomial, u64)> {
    Box::new(
        exhaustive_quadruples_xxxy(
            exhaustive_natural_polynomials(),
            exhaustive_unsigneds::<u64>(),
        )
        .map(|(a, b, f, mut pow)| {
            pow += max(
                max(a.height_significant_bits(), b.height_significant_bits()),
                f.height_significant_bits(),
            );
            (a, b, f, pow)
        })
        .filter(|(a, b, f, _)| {
            f.coefficients_asc().last().is_some_and(Parity::odd)
                && a.len() < f.len()
                && b.len() < f.len()
        }),
    )
}

pub fn exhaustive_natural_polynomial_triple_unsigned_quadruple_gen_var_2()
-> It<(NaturalPolynomial, NaturalPolynomial, NaturalPolynomial, u64)> {
    Box::new(
        exhaustive_quadruples_xxxy(
            exhaustive_natural_polynomials(),
            exhaustive_unsigneds::<u64>(),
        )
        .map(|(a, b, f, mut pow)| {
            pow += max(
                max(a.height_significant_bits(), b.height_significant_bits()),
                f.height_significant_bits(),
            );
            (a, b, f, pow)
        })
        .filter(|(_, b, f, _)| {
            f.coefficients_asc().last().is_some_and(Parity::odd) && b.len() < f.len()
        }),
    )
}

pub fn exhaustive_natural_polynomial_unsigned_natural_polynomial_natural_quadruple_gen_var_1()
-> It<(NaturalPolynomial, u64, NaturalPolynomial, Natural)> {
    Box::new(
        exhaustive_quadruples(
            exhaustive_natural_polynomials(),
            exhaustive_unsigneds::<u64>(),
            exhaustive_natural_polynomials(),
            exhaustive_naturals(),
        )
        .map(|(a, e, f, m)| {
            let m = max(a.height_ref(), f.height_ref()) + m + Natural::ONE;
            (a, e, f, m)
        })
        .filter(|(a, _, f, m)| {
            f.coefficients_asc()
                .last()
                .is_some_and(|y| y.coprime_with(m))
                && a.len() < f.len()
        }),
    )
}

pub fn exhaustive_natural_polynomial_unsigned_natural_polynomial_unsigned_quadruple_gen_var_1()
-> It<(NaturalPolynomial, u64, NaturalPolynomial, u64)> {
    Box::new(
        exhaustive_quadruples(
            exhaustive_natural_polynomials(),
            exhaustive_unsigneds::<u64>(),
            exhaustive_natural_polynomials(),
            exhaustive_unsigneds::<u64>(),
        )
        .map(|(a, e, f, mut pow)| {
            pow += max(a.height_significant_bits(), f.height_significant_bits());
            (a, e, f, pow)
        })
        .filter(|(a, _, f, _)| {
            f.coefficients_asc().last().is_some_and(Parity::odd) && a.len() < f.len()
        }),
    )
}

pub fn exhaustive_natural_polynomial_unsigned_natural_triple_gen_var_5()
-> It<(NaturalPolynomial, u64, Natural)> {
    Box::new(
        exhaustive_natural_polynomial_unsigned_natural_triple_gen_var_3()
            .filter(|(q, _, m)| {
                q.coefficients_asc()
                    .first()
                    .is_some_and(|c| c.coprime_with(m))
            })
            .map(|(q, len, m)| (q.mul_power_of_x(1), len, m)),
    )
}

pub fn exhaustive_natural_polynomial_unsigned_unsigned_triple_gen_var_7()
-> It<(NaturalPolynomial, u64, u64)> {
    Box::new(
        exhaustive_natural_polynomial_unsigned_unsigned_triple_gen_var_4()
            .filter(|(q, _, _)| q.coefficients_asc().first().is_some_and(Parity::odd))
            .map(|(q, len, pow)| (q.mul_power_of_x(1), len, pow)),
    )
}

pub fn exhaustive_integer_polynomial_unsigned_pair_gen_var_8() -> It<(IntegerPolynomial, u64)> {
    Box::new(
        exhaustive_integer_polynomial_unsigned_pair_gen_var_7()
            .map(|(q, len)| (q.mul_power_of_x(1), len)),
    )
}

// -- (NaturalPolynomial, NaturalMatrix, Natural) --

pub fn exhaustive_natural_polynomial_natural_matrix_natural_triple_gen_var_1()
-> It<(NaturalPolynomial, NaturalMatrix, Natural)> {
    Box::new(
        exhaustive_triples(
            exhaustive_natural_polynomials(),
            exhaustive_natural_square_matrices(),
            exhaustive_naturals(),
        )
        .map(|(p, a, k)| {
            let m = p
                .coefficients_asc()
                .iter()
                .chain(a.elements.iter())
                .max()
                .cloned()
                .unwrap_or_default()
                + k
                + Natural::ONE;
            (p, a, m)
        }),
    )
}

// -- (NaturalPolynomial, NaturalMatrix, u64) --

pub fn exhaustive_natural_polynomial_natural_matrix_unsigned_triple_gen_var_1()
-> It<(NaturalPolynomial, NaturalMatrix, u64)> {
    Box::new(
        exhaustive_triples(
            exhaustive_natural_polynomials(),
            exhaustive_natural_square_matrices(),
            exhaustive_unsigneds::<u64>(),
        )
        .map(|(p, a, k)| {
            let bits = p
                .coefficients_asc()
                .iter()
                .chain(a.elements.iter())
                .map(SignificantBits::significant_bits)
                .max()
                .unwrap_or(0);
            (p, a, k + bits)
        }),
    )
}

// -- (IntegerPolynomial, IntegerMatrix) --

pub fn exhaustive_integer_polynomial_integer_matrix_pair_gen_var_1()
-> It<(IntegerPolynomial, IntegerMatrix)> {
    Box::new(exhaustive_pairs(
        exhaustive_integer_polynomials(),
        exhaustive_integer_square_matrices(),
    ))
}

// -- (Vec<NaturalPolynomial>, NaturalPolynomial, NaturalPolynomial, Natural) --

pub fn exhaustive_natural_polynomial_vec_natural_polynomial_pair_natural_quadruple_gen_var_1()
-> It<(
    Vec<NaturalPolynomial>,
    NaturalPolynomial,
    NaturalPolynomial,
    Natural,
)> {
    Box::new(
        exhaustive_quadruples_xyyz(
            exhaustive_vecs(exhaustive_natural_polynomials()),
            exhaustive_natural_polynomials(),
            exhaustive_naturals(),
        )
        .map(|(fs, g, h, m)| {
            let height = fs
                .iter()
                .map(NaturalPolynomial::height_ref)
                .chain([g.height_ref(), h.height_ref()])
                .max()
                .unwrap()
                .clone();
            (fs, g, h, height + m + Natural::ONE)
        })
        .filter(|(_, g, h, m)| {
            h.coefficients_asc()
                .last()
                .is_some_and(|y| y.coprime_with(m))
                && g.len() < h.len()
        }),
    )
}

// -- (Vec<NaturalPolynomial>, NaturalPolynomial, NaturalPolynomial, u64) --

pub fn exhaustive_natural_polynomial_vec_natural_polynomial_pair_unsigned_quadruple_gen_var_1()
-> It<(
    Vec<NaturalPolynomial>,
    NaturalPolynomial,
    NaturalPolynomial,
    u64,
)> {
    Box::new(
        exhaustive_quadruples_xyyz(
            exhaustive_vecs(exhaustive_natural_polynomials()),
            exhaustive_natural_polynomials(),
            exhaustive_unsigneds::<u64>(),
        )
        .map(|(fs, g, h, pow)| {
            let bits = fs
                .iter()
                .map(NaturalPolynomial::height_significant_bits)
                .chain([g.height_significant_bits(), h.height_significant_bits()])
                .max()
                .unwrap();
            (fs, g, h, pow + bits)
        })
        .filter(|(_, g, h, _)| {
            h.coefficients_asc().last().is_some_and(Parity::odd) && g.len() < h.len()
        }),
    )
}

// -- (EcppCertificate, Natural) --

pub fn exhaustive_ecpp_certificate_natural_pair_gen() -> It<(
    crate::natural::factorization::ecpp::EcppCertificate,
    Natural,
)> {
    Box::new(crate::test_util::natural::factorization::ecpp::exhaustive_ecpp_certificate_pairs())
}

// -- ecpp cornacchia --

pub fn exhaustive_ecpp_cornacchia_gen()
-> It<(crate::natural::Natural, i64, crate::natural::Natural)> {
    Box::new(crate::test_util::natural::factorization::ecpp::exhaustive_cornacchia_inputs())
}

// -- ecpp disc_table --

pub fn exhaustive_ecpp_disc_table_gen() -> It<(usize, i64, i64, i64, f64)> {
    Box::new(crate::test_util::natural::factorization::ecpp::exhaustive_disc_table_inputs())
}

// -- ecpp disc_cost --

pub fn exhaustive_ecpp_disc_cost_gen() -> It<(
    crate::natural::factorization::ecpp::disc::EcppDisc,
    bool,
    Option<[u64; 4]>,
    i64,
)> {
    Box::new(crate::test_util::natural::factorization::ecpp::exhaustive_disc_cost_inputs())
}

// -- ecpp_cm_point --

pub fn exhaustive_ecpp_cm_point_gen() -> It<(i64, i64, i64, u64)> {
    Box::new(crate::test_util::natural::factorization::ecpp::exhaustive_cm_point_inputs())
}

// -- ecpp_weber_value --

pub fn exhaustive_ecpp_weber_value_gen() -> It<(i64, i64, i64, u64)> {
    Box::new(crate::test_util::natural::factorization::ecpp::exhaustive_weber_value_inputs())
}

// -- ecpp_complex_exp --

pub fn exhaustive_ecpp_complex_exp_gen() -> It<(crate::gaussian_integer::GaussianInteger, u64)> {
    Box::new(crate::test_util::natural::factorization::ecpp::exhaustive_complex_exp_inputs())
}

// -- ecpp_fixed_pi --

pub fn exhaustive_ecpp_fixed_pi_gen() -> It<u64> {
    Box::new(crate::test_util::natural::factorization::ecpp::exhaustive_fixed_pi_inputs())
}

// -- ecpp_hilbert_class_poly --

pub fn exhaustive_ecpp_hilbert_class_poly_gen() -> It<i64> {
    Box::new(crate::test_util::natural::factorization::ecpp::exhaustive_hilbert_class_poly_inputs())
}

// -- ecpp_class_poly_genus --

pub fn exhaustive_ecpp_class_poly_genus_gen() -> It<(
    i64,
    alloc::vec::Vec<i64>,
    alloc::vec::Vec<crate::natural::Natural>,
    crate::natural::Natural,
)> {
    Box::new(crate::test_util::natural::factorization::ecpp::exhaustive_genus_inputs())
}

// -- ecpp_form_discriminant --

pub fn exhaustive_ecpp_form_discriminant_gen() -> It<i64> {
    Box::new(crate::test_util::natural::factorization::ecpp::exhaustive_form_discriminants())
}

// -- ecpp_form_compose --

pub fn exhaustive_ecpp_form_compose_gen() -> It<(i64, (i64, i64, i64), (i64, i64, i64))> {
    Box::new(crate::test_util::natural::factorization::ecpp::exhaustive_form_compose_inputs())
}

// -- ecpp_form_pow --

pub fn exhaustive_ecpp_form_pow_gen() -> It<(i64, (i64, i64, i64), u64)> {
    Box::new(crate::test_util::natural::factorization::ecpp::exhaustive_form_pow_inputs())
}

// -- ecpp_tower_numerics --

pub fn exhaustive_ecpp_tower_numerics_gen() -> It<(i64, bool, bool)> {
    Box::new(crate::test_util::natural::factorization::ecpp::exhaustive_tower_numerics_inputs())
}

// -- ecpp_cbrt_mod --

pub fn exhaustive_ecpp_cbrt_mod_gen() -> It<(crate::natural::Natural, crate::natural::Natural, u64)>
{
    Box::new(crate::test_util::natural::factorization::ecpp::exhaustive_cbrt_mod_inputs())
}

// -- ecpp_root_radicals --

pub fn exhaustive_ecpp_root_radicals_gen() -> It<(
    crate::natural_polynomial::NaturalPolynomial,
    crate::natural::Natural,
    u64,
)> {
    Box::new(crate::test_util::natural::factorization::ecpp::exhaustive_root_radicals_inputs())
}

// -- ecpp_poly_root --

pub fn exhaustive_ecpp_poly_root_gen() -> It<(
    crate::natural_polynomial::NaturalPolynomial,
    crate::natural::Natural,
    u64,
)> {
    Box::new(crate::test_util::natural::factorization::ecpp::exhaustive_poly_root_inputs())
}

// -- ecpp_root_mod_p --

pub fn exhaustive_ecpp_root_mod_p_gen()
-> It<(crate::natural::Natural, u64, crate::natural::Natural, u64)> {
    Box::new(crate::test_util::natural::factorization::ecpp::exhaustive_root_mod_p_inputs())
}

// -- ecpp_weber_to_j --

pub fn exhaustive_ecpp_weber_to_j_gen()
-> It<(crate::natural::Natural, i64, crate::natural::Natural)> {
    Box::new(crate::test_util::natural::factorization::ecpp::exhaustive_weber_to_j_inputs())
}

// -- ecpp_class_poly_tower --

pub fn exhaustive_ecpp_class_poly_tower_gen() -> It<(i64, crate::natural::Natural, bool, bool, u64)>
{
    Box::new(crate::test_util::natural::factorization::ecpp::exhaustive_class_poly_tower_inputs())
}

// -- ecpp_curve_from_j --

pub fn exhaustive_ecpp_curve_from_j_gen() -> It<(crate::natural::Natural, crate::natural::Natural)>
{
    Box::new(crate::test_util::natural::factorization::ecpp::exhaustive_curve_from_j_inputs())
}

// -- ecpp_random_point --

pub fn exhaustive_ecpp_random_point_gen() -> It<(
    crate::natural::Natural,
    crate::natural::Natural,
    crate::natural::Natural,
    u64,
)> {
    Box::new(crate::test_util::natural::factorization::ecpp::exhaustive_random_point_inputs())
}

// -- ecpp_find_point --

pub fn exhaustive_ecpp_find_point_gen() -> It<(
    crate::natural::Natural,
    crate::natural::Natural,
    crate::natural::Natural,
    crate::natural::Natural,
    crate::natural::Natural,
    u64,
)> {
    Box::new(crate::test_util::natural::factorization::ecpp::exhaustive_find_point_inputs())
}

// -- ecpp_class_poly_root --

pub fn exhaustive_ecpp_class_poly_root_gen() -> It<(
    crate::natural::factorization::ecpp::candidate::EcppCandidate,
    crate::natural::Natural,
    u64,
)> {
    Box::new(crate::test_util::natural::factorization::ecpp::exhaustive_class_poly_root_inputs())
}

// -- ecpp_realise --

pub fn exhaustive_ecpp_realise_gen() -> It<(
    crate::natural::factorization::ecpp::candidate::EcppCandidate,
    crate::natural::Natural,
    u64,
)> {
    Box::new(crate::test_util::natural::factorization::ecpp::exhaustive_realise_inputs())
}

// -- ecpp_tune --

pub fn exhaustive_ecpp_tune_gen() -> It<i64> {
    Box::new(crate::test_util::natural::factorization::ecpp::exhaustive_tune_inputs())
}

// -- ecpp_sqrt_mod_shared --

pub fn exhaustive_ecpp_sqrt_mod_shared_gen()
-> It<(crate::natural::Natural, crate::natural::Natural)> {
    Box::new(crate::test_util::natural::factorization::ecpp::exhaustive_sqrt_mod_shared_inputs())
}

// -- ecpp_remainder_tree --

pub fn exhaustive_ecpp_remainder_tree_gen() -> It<(
    crate::natural::Natural,
    alloc::vec::Vec<crate::natural::Natural>,
)> {
    Box::new(crate::test_util::natural::factorization::ecpp::exhaustive_remainder_tree_inputs())
}

// -- ecpp_scan --

pub fn exhaustive_ecpp_scan_gen() -> It<(crate::natural::Natural, usize)> {
    Box::new(crate::test_util::natural::factorization::ecpp::exhaustive_scan_inputs())
}

// -- ecpp_prove --

pub fn exhaustive_ecpp_prove_gen() -> It<crate::natural::Natural> {
    Box::new(crate::test_util::natural::factorization::ecpp::exhaustive_prove_inputs())
}

// -- EcppStep --

pub fn exhaustive_ecpp_step_gen() -> It<crate::natural::factorization::ecpp::EcppStep> {
    Box::new(crate::test_util::natural::factorization::ecpp::exhaustive_ecpp_steps())
}

// -- String --

pub fn exhaustive_ecpp_string_gen() -> It<alloc::string::String> {
    Box::new(crate::test_util::natural::factorization::ecpp::exhaustive_ecpp_strings())
}
