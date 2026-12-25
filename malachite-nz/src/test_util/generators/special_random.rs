// Copyright © 2026 Mikhail Hogrefe
//
// This file is part of Malachite.
//
// Malachite is free software: you can redistribute it and/or modify it under the terms of the GNU
// Lesser General Public License (LGPL) as published by the Free Software Foundation; either version
// 3 of the License, or (at your option) any later version. See <https://www.gnu.org/licenses/>.

use crate::gaussian_integer::GaussianInteger;
use crate::gaussian_integer::random::{
    striped_random_gaussian_integers, striped_random_imaginary_gaussian_integers,
    striped_random_real_gaussian_integers,
};
use crate::integer::Integer;
use crate::integer::logic::bit_access::limbs_vec_clear_bit_neg;
use crate::integer::random::{
    StripedRandomIntegers, striped_random_integers, striped_random_natural_integers,
    striped_random_negative_integers, striped_random_nonzero_integers,
    uniform_random_integer_inclusive_range,
};
use crate::integer_matrix::IntegerMatrix;
use crate::integer_matrix::random::{
    striped_random_integer_matrices, striped_random_integer_square_matrices,
};
use crate::integer_polynomial::IntegerPolynomial;
use crate::integer_polynomial::random::{
    striped_random_integer_polynomials, striped_random_integer_polynomials_min_degree,
};
use crate::integer_vector::IntegerVector;
use crate::integer_vector::arithmetic::scalar_mul::integers_mul_scalar;
use crate::integer_vector::random::{
    striped_random_integer_vectors, striped_random_integer_vectors_with_dimension,
};
use crate::mag::Mag;
use crate::mag::random::striped_random_mags;
use crate::natural::arithmetic::div_exact::{
    limbs_modular_invert_limb, limbs_modular_invert_scratch_len,
};
use crate::natural::arithmetic::div_mod::{
    limbs_div_mod_barrett_is_len, limbs_div_mod_barrett_scratch_len, limbs_invert_limb,
    limbs_two_limb_inverse_helper,
};
use crate::natural::arithmetic::mul::limb::limbs_vec_mul_limb_in_place;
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
use crate::natural::conversion::digits::general_digits::{
    GET_STR_PRECOMPUTE_THRESHOLD, limbs_digit_count, limbs_per_digit_in_base,
};
use crate::natural::modular::eq_mod::limbs_eq_mod_ref_ref_ref;
use crate::natural::modular::mod_power_of_2::limbs_slice_mod_power_of_2_in_place;
use crate::natural::modular::mod_power_of_2_square::SQRLO_DC_THRESHOLD_LIMIT;
use crate::natural::number_theory::gcd::half_gcd::HalfGcdMatrix1;
use crate::natural::random::{
    StripedRandomNaturalInclusiveRange, StripedRandomNaturalRangeToInfinity, StripedRandomNaturals,
    get_striped_random_natural_with_bits, get_striped_random_natural_with_up_to_bits,
    striped_random_natural_range, striped_random_natural_range_to_infinity,
    striped_random_naturals, striped_random_positive_naturals,
    uniform_random_natural_inclusive_range,
};
use crate::natural::{Natural, limb_to_bit_count};
use crate::natural_matrix::NaturalMatrix;
use crate::natural_matrix::random::{
    striped_random_natural_matrices, striped_random_natural_square_matrices,
};
use crate::natural_polynomial::NaturalPolynomial;
use crate::natural_polynomial::random::{
    striped_random_natural_polynomials, striped_random_natural_polynomials_min_degree,
};
use crate::natural_vector::NaturalVector;
use crate::natural_vector::random::{
    striped_random_natural_vectors, striped_random_natural_vectors_with_dimension,
};
use crate::platform::{DoubleLimb, Limb, SQR_TOOM2_THRESHOLD};
use crate::test_util::extra_variadic::{
    random_quadruples, random_quadruples_from_single, random_quadruples_xxxy,
    random_quadruples_xxyz, random_quadruples_xyxz, random_quadruples_xyyx, random_quadruples_xyyz,
    random_quintuples_xyyyz, random_sextuples_from_single, random_triples,
    random_triples_from_single, random_triples_xxy, random_triples_xyx, random_triples_xyy,
};
use crate::test_util::generators::common::{
    has_full_column_rank, has_full_row_rank, integer_relation_matrix, random_adjust_limbs,
    random_basecase, random_get_fft, random_ss, ss_spec_var_29, ss_spec_var_30, ss_spec_var_31,
    ss_spec_var_32, ss_spec_var_33, ss_spec_var_34, ss_spec_var_35, ss_spec_var_36, ss_spec_var_37,
    ss_spec_var_38, ss_spec_var_39, ss_spec_var_40, ss_spec_var_41, ss_spec_var_42, ss_spec_var_43,
    ss_spec_var_44, ss_spec_var_45, ss_spec_var_46, ss_spec_var_47, ss_spec_var_49, ss_spec_var_50,
    ss_spec_var_51, ss_spec_var_52, ss_spec_var_53, ss_spec_var_54, ss_spec_var_55, ss_spec_var_56,
    ss_spec_var_58,
};
use crate::test_util::generators::exhaustive::{
    filter_helper_1, filter_helper_2, filter_helper_3, filter_helper_4, filter_helper_5,
    filter_helper_6, filter_map_helper_1, filter_map_helper_2, filter_map_helper_3,
    gcd_input_filter, large_type_filter_map_1, limbs_eq_mod_map, limbs_significant_bits_helper,
    map_helper_1, map_helper_2, map_helper_3, mul_shr_round_valid,
    round_to_multiple_integer_filter_map, round_to_multiple_natural_filter_map,
    shr_round_with_ordering_natural_valid,
};
use crate::test_util::generators::random::{
    integer_vec_pair_len, integer_vec_square_len, random_gmp_format_strings,
    random_integer_vec_mul_pairs, random_integer_vec_mul_singles, random_with_bounded_unsigned,
    random_with_bounded_unsigned_pair,
};
use crate::test_util::generators::{
    LARGE_PRIMES, T8, factors_of_limb_max, integer_vecs_mul_is_tiny_1, integer_vecs_mul_is_tiny_2,
    matrix_positions, natural_discrete_log_triple, natural_matrix_positions,
};
use crate::test_util::natural::number_theory::gcd::{OwnedHalfGcdMatrix, half_gcd_matrix_create};
use core::iter::repeat_with;
use core::str::FromStr;
use malachite_base::bools::random::{RandomBools, random_bools};
use malachite_base::foer_sequences::FoerSequence;
use malachite_base::iterators::with_special_value;
use malachite_base::matrix::Matrix;
use malachite_base::num::arithmetic::traits::{
    AddMul, ArithmeticCheckedShl, DivRound, Height, HeightRef, Parity, Pow, PowerOf2,
    RoundToMultipleOfPowerOf2Assign, Square,
};
use malachite_base::num::basic::floats::PrimitiveFloat;
use malachite_base::num::basic::integers::PrimitiveInt;
use malachite_base::num::basic::signeds::PrimitiveSigned;
use malachite_base::num::basic::traits::{NegativeOne, One, Two, Zero};
use malachite_base::num::basic::unsigneds::PrimitiveUnsigned;
use malachite_base::num::comparison::traits::OrdProducts;
use malachite_base::num::conversion::string::options::ToSciOptions;
use malachite_base::num::conversion::string::options::random::random_to_sci_options;
use malachite_base::num::conversion::traits::{
    ConvertibleFrom, ExactFrom, SaturatingFrom, ToSci, WrappingFrom,
};
use malachite_base::num::exponential::traits::CeilingLogBase2;
use malachite_base::num::factorization::traits::{IsPrime, IsProbablePrime};
use malachite_base::num::logic::traits::{
    BitAccess, BitConvertible, LeadingZeros, SignificantBits,
};
use malachite_base::num::modular::traits::{
    DivisibleBy, DivisibleByPowerOf2, EqMod, EqModPowerOf2, Mod, ModMul, ModPowerOf2,
    ModPowerOf2Mul,
};
use malachite_base::num::number_theory::traits::CoprimeWith;
use malachite_base::num::random::VariableRangeGenerator;
use malachite_base::num::random::geometric::{
    GeometricRandomNaturalValues, GeometricRandomSignedRange, GeometricRandomSigneds,
    geometric_random_positive_unsigneds, geometric_random_signed_range, geometric_random_signeds,
    geometric_random_unsigned_inclusive_range, geometric_random_unsigneds,
};
use malachite_base::num::random::striped::{
    StripedBitSource, StripedRandomUnsignedBitChunks, StripedRandomUnsignedVecs,
    get_striped_bool_vec, get_striped_unsigned_vec, striped_random_natural_signeds,
    striped_random_positive_unsigneds, striped_random_signeds, striped_random_unsigned_bit_chunks,
    striped_random_unsigned_inclusive_range, striped_random_unsigned_vecs,
    striped_random_unsigned_vecs_length_range, striped_random_unsigned_vecs_min_length,
    striped_random_unsigneds,
};
use malachite_base::num::random::{
    RandomUnsignedRange, RandomUnsignedsLessThan, random_primitive_floats, random_primitive_ints,
    random_unsigned_inclusive_range, random_unsigned_range, random_unsigneds_less_than,
};
use malachite_base::options::random::{RandomOptions, random_options};
use malachite_base::orderings::random::random_orderings;
use malachite_base::polynomial::Polynomial;
use malachite_base::polynomial::arithmetic::traits::{ComposePowerOfX, MulPowerOfX};
use malachite_base::random::{EXAMPLE_SEED, Seed};
use malachite_base::rounding_modes::RoundingMode::{self, *};
use malachite_base::rounding_modes::random::random_rounding_modes;
use malachite_base::test_util::generators::common::{
    GenConfig, It, permute_1_3_2, reshape_1_3_to_4, reshape_2_1_to_3, reshape_2_2_to_4,
};
use malachite_base::test_util::generators::random::{get_two_highest, random_window_bounds};
use malachite_base::test_util::generators::special_random::{
    UnsignedVecPairLenGenerator1, UnsignedVecPairLenGenerator2, UnsignedVecQuadrupleLenGenerator1,
    UnsignedVecTripleLenGenerator1, UnsignedVecTripleXYYLenGenerator,
    special_random_unsigned_vec_unsigned_pair_gen_var_17,
};
use malachite_base::test_util::generators::{
    square_matrix_positions, square_matrix_positions_with,
};
use malachite_base::tuples::random::{
    random_ordered_unique_pairs, random_pairs, random_pairs_from_single,
};
use malachite_base::unions::Union2;
use malachite_base::unions::random::random_union2s;
use malachite_base::unsigned_matrix::UnsignedMatrix;
use malachite_base::unsigned_matrix::random::striped_random_unsigned_matrices;
use malachite_base::unsigned_polynomial::UnsignedPolynomial;
use malachite_base::unsigned_polynomial::random::striped_random_unsigned_polynomials;
use malachite_base::unsigned_vector::UnsignedVector;
use malachite_base::unsigned_vector::random::striped_random_unsigned_vectors;
use malachite_base::vecs::random::{random_vecs, random_vecs_min_length};
use malachite_base::vecs::{RandomValuesFromVec, random_values_from_vec};
use malachite_base::vector::Vector;
use num::{BigInt, BigUint};
use std::cmp::{
    Ordering::{self, *},
    max,
};
use std::collections::HashMap;
use std::marker::PhantomData;
use std::ops::{Shl, Shr};

// -- GaussianInteger --

pub fn special_random_natural_polynomial_unsigned_pair_gen_var_1(
    config: &GenConfig,
) -> It<(NaturalPolynomial, u64)> {
    Box::new(random_pairs(
        EXAMPLE_SEED,
        &|seed| {
            striped_random_natural_polynomials(
                seed,
                config.get_or("mean_stripe_n", 32),
                config.get_or("mean_stripe_d", 1),
                config.get_or("mean_bits_n", 64),
                config.get_or("mean_bits_d", 1),
                config.get_or("mean_length_n", 4),
                config.get_or("mean_length_d", 1),
            )
        },
        &|seed| random_unsigned_inclusive_range(seed, 0, 19),
    ))
}

pub fn special_random_natural_polynomial_unsigned_unsigned_triple_gen_var_5(
    config: &GenConfig,
) -> It<(NaturalPolynomial, u64, u64)> {
    Box::new(
        random_triples_xyy(
            EXAMPLE_SEED,
            &|seed| {
                striped_random_natural_polynomials(
                    seed,
                    config.get_or("mean_stripe_n", 32),
                    config.get_or("mean_stripe_d", 1),
                    config.get_or("mean_bits_n", 64),
                    config.get_or("mean_bits_d", 1),
                    config.get_or("mean_length_n", 4),
                    config.get_or("mean_length_d", 1),
                )
            },
            &|seed| random_unsigned_inclusive_range(seed, 0, 19),
        )
        .map(|(p, start, len)| (p, start, start + len)),
    )
}

pub fn special_random_natural_polynomial_unsigned_pair_gen_var_2(
    config: &GenConfig,
) -> It<(NaturalPolynomial, u64)> {
    Box::new(
        special_random_natural_polynomial_unsigned_pair_gen_var_1(config)
            .filter(|&(_, k)| k != 0)
            .map(|(p, k)| (p.compose_power_of_x(k), k)),
    )
}

pub fn special_random_natural_polynomial_unsigned_pair_gen_var_3<T: PrimitiveUnsigned>(
    config: &GenConfig,
) -> It<(NaturalPolynomial, T)> {
    Box::new(random_pairs(
        EXAMPLE_SEED,
        &|seed| {
            striped_random_natural_polynomials(
                seed,
                config.get_or("mean_stripe_n", 32),
                config.get_or("mean_stripe_d", 1),
                config.get_or("mean_bits_n", 64),
                config.get_or("mean_bits_d", 1),
                config.get_or("mean_length_n", 4),
                config.get_or("mean_length_d", 1),
            )
        },
        &|seed| {
            geometric_random_unsigneds(
                seed,
                config.get_or("mean_small_n", 64),
                config.get_or("mean_small_d", 1),
            )
        },
    ))
}

pub fn special_random_natural_polynomial_unsigned_pair_gen_var_4(
    config: &GenConfig,
) -> It<(NaturalPolynomial, u64)> {
    Box::new(
        random_pairs(
            EXAMPLE_SEED,
            &|seed| {
                striped_random_natural_polynomials(
                    seed,
                    config.get_or("mean_stripe_n", 32),
                    config.get_or("mean_stripe_d", 1),
                    config.get_or("mean_bits_n", 64),
                    config.get_or("mean_bits_d", 1),
                    config.get_or("mean_length_n", 4),
                    config.get_or("mean_length_d", 1),
                )
            },
            &|seed| {
                geometric_random_unsigneds::<u64>(
                    seed,
                    config.get_or("mean_small_n", 4),
                    config.get_or("mean_small_d", 1),
                )
            },
        )
        .map(|(p, k)| {
            let bits = max(p.height_significant_bits(), 1) + k;
            (p, bits)
        }),
    )
}

pub fn special_random_natural_polynomial_unsigned_pair_gen_var_5(
    config: &GenConfig,
) -> It<(NaturalPolynomial, u64)> {
    Box::new(random_pairs(
        EXAMPLE_SEED,
        &|seed| {
            striped_random_natural_polynomials(
                seed,
                config.get_or("mean_stripe_n", 32),
                config.get_or("mean_stripe_d", 1),
                config.get_or("mean_bits_n", 64),
                config.get_or("mean_bits_d", 1),
                config.get_or("mean_length_n", 4),
                config.get_or("mean_length_d", 1),
            )
        },
        &|seed| {
            geometric_random_unsigned_inclusive_range(
                seed,
                0,
                148,
                config.get_or("mean_small_n", 8),
                config.get_or("mean_small_d", 1),
            )
        },
    ))
}

pub fn special_random_natural_polynomial_unsigned_pair_gen_var_6(
    config: &GenConfig,
) -> It<(NaturalPolynomial, u64)> {
    Box::new(
        special_random_natural_polynomial_unsigned_pair_gen_var_5(config)
            .filter(|(p, _)| p.len() == 2),
    )
}

pub fn special_random_natural_polynomial_unsigned_unsigned_triple_gen_var_3(
    config: &GenConfig,
) -> It<(NaturalPolynomial, u64, u64)> {
    Box::new(random_triples_xyy(
        EXAMPLE_SEED,
        &|seed| {
            striped_random_natural_polynomials(
                seed,
                config.get_or("mean_stripe_n", 32),
                config.get_or("mean_stripe_d", 1),
                config.get_or("mean_bits_n", 64),
                config.get_or("mean_bits_d", 1),
                config.get_or("mean_length_n", 4),
                config.get_or("mean_length_d", 1),
            )
        },
        &|seed| {
            geometric_random_unsigneds(
                seed,
                config.get_or("mean_small_n", 8),
                config.get_or("mean_small_d", 1),
            )
        },
    ))
}

pub fn special_random_integer_polynomial_unsigned_pair_gen_var_1(
    config: &GenConfig,
) -> It<(IntegerPolynomial, u64)> {
    Box::new(random_pairs(
        EXAMPLE_SEED,
        &|seed| {
            striped_random_integer_polynomials(
                seed,
                config.get_or("mean_stripe_n", 32),
                config.get_or("mean_stripe_d", 1),
                config.get_or("mean_bits_n", 64),
                config.get_or("mean_bits_d", 1),
                config.get_or("mean_length_n", 4),
                config.get_or("mean_length_d", 1),
            )
        },
        &|seed| random_unsigned_inclusive_range(seed, 0, 19),
    ))
}

pub fn special_random_integer_polynomial_unsigned_unsigned_triple_gen_var_3(
    config: &GenConfig,
) -> It<(IntegerPolynomial, u64, u64)> {
    Box::new(
        random_triples_xyy(
            EXAMPLE_SEED,
            &|seed| {
                striped_random_integer_polynomials(
                    seed,
                    config.get_or("mean_stripe_n", 32),
                    config.get_or("mean_stripe_d", 1),
                    config.get_or("mean_bits_n", 64),
                    config.get_or("mean_bits_d", 1),
                    config.get_or("mean_length_n", 4),
                    config.get_or("mean_length_d", 1),
                )
            },
            &|seed| random_unsigned_inclusive_range(seed, 0, 19),
        )
        .map(|(p, start, len)| (p, start, start + len)),
    )
}

pub fn special_random_integer_polynomial_unsigned_pair_gen_var_2(
    config: &GenConfig,
) -> It<(IntegerPolynomial, u64)> {
    Box::new(
        special_random_integer_polynomial_unsigned_pair_gen_var_1(config)
            .filter(|&(_, k)| k != 0)
            .map(|(p, k)| (p.compose_power_of_x(k), k)),
    )
}

pub fn special_random_integer_polynomial_unsigned_pair_gen_var_3<T: PrimitiveUnsigned>(
    config: &GenConfig,
) -> It<(IntegerPolynomial, T)> {
    Box::new(random_pairs(
        EXAMPLE_SEED,
        &|seed| {
            striped_random_integer_polynomials(
                seed,
                config.get_or("mean_stripe_n", 32),
                config.get_or("mean_stripe_d", 1),
                config.get_or("mean_bits_n", 64),
                config.get_or("mean_bits_d", 1),
                config.get_or("mean_length_n", 4),
                config.get_or("mean_length_d", 1),
            )
        },
        &|seed| {
            geometric_random_unsigneds(
                seed,
                config.get_or("mean_small_n", 64),
                config.get_or("mean_small_d", 1),
            )
        },
    ))
}

pub fn special_random_integer_polynomial_unsigned_pair_gen_var_4(
    config: &GenConfig,
) -> It<(IntegerPolynomial, u64)> {
    Box::new(
        random_pairs(
            EXAMPLE_SEED,
            &|seed| {
                striped_random_integer_polynomials(
                    seed,
                    config.get_or("mean_stripe_n", 32),
                    config.get_or("mean_stripe_d", 1),
                    config.get_or("mean_bits_n", 64),
                    config.get_or("mean_bits_d", 1),
                    config.get_or("mean_length_n", 4),
                    config.get_or("mean_length_d", 1),
                )
            },
            &|seed| {
                geometric_random_unsigneds::<u64>(
                    seed,
                    config.get_or("mean_small_n", 4),
                    config.get_or("mean_small_d", 1),
                )
            },
        )
        .map(|(p, k)| {
            let bits = p.height_significant_bits() + 1 + k;
            (p, bits)
        }),
    )
}

pub fn special_random_integer_polynomial_unsigned_pair_gen_var_5(
    config: &GenConfig,
) -> It<(IntegerPolynomial, u64)> {
    Box::new(random_pairs(
        EXAMPLE_SEED,
        &|seed| {
            striped_random_integer_polynomials(
                seed,
                config.get_or("mean_stripe_n", 32),
                config.get_or("mean_stripe_d", 1),
                config.get_or("mean_bits_n", 64),
                config.get_or("mean_bits_d", 1),
                config.get_or("mean_length_n", 4),
                config.get_or("mean_length_d", 1),
            )
        },
        &|seed| {
            geometric_random_unsigned_inclusive_range(
                seed,
                0,
                148,
                config.get_or("mean_small_n", 8),
                config.get_or("mean_small_d", 1),
            )
        },
    ))
}

pub fn special_random_integer_polynomial_unsigned_pair_gen_var_6(
    config: &GenConfig,
) -> It<(IntegerPolynomial, u64)> {
    Box::new(
        special_random_integer_polynomial_unsigned_pair_gen_var_5(config)
            .filter(|(p, _)| p.len() == 2),
    )
}

// The polynomial `1 + x * q` or `-1 + x * q`.
fn unit_constant_polynomial(q: IntegerPolynomial, positive: bool) -> IntegerPolynomial {
    let one = IntegerPolynomial::one();
    q.mul_power_of_x(1) + if positive { one } else { -one }
}

// Pairs `(p, len)` where the constant coefficient of `p` is 1 or -1 and `len` is at most 19.
pub fn special_random_integer_polynomial_unsigned_pair_gen_var_7(
    config: &GenConfig,
) -> It<(IntegerPolynomial, u64)> {
    Box::new(
        random_triples(
            EXAMPLE_SEED,
            &|seed| {
                striped_random_integer_polynomials(
                    seed,
                    config.get_or("mean_stripe_n", 32),
                    config.get_or("mean_stripe_d", 1),
                    config.get_or("mean_bits_n", 64),
                    config.get_or("mean_bits_d", 1),
                    config.get_or("mean_length_n", 4),
                    config.get_or("mean_length_d", 1),
                )
            },
            &random_bools,
            &|seed| random_unsigned_inclusive_range(seed, 0, 19),
        )
        .map(|(q, positive, len)| (unit_constant_polynomial(q, positive), len)),
    )
}

pub fn special_random_integer_polynomial_unsigned_unsigned_triple_gen_var_1(
    config: &GenConfig,
) -> It<(IntegerPolynomial, u64, u64)> {
    Box::new(
        random_triples(
            EXAMPLE_SEED,
            &|seed| {
                striped_random_integer_polynomials(
                    seed,
                    config.get_or("mean_stripe_n", 32),
                    config.get_or("mean_stripe_d", 1),
                    config.get_or("mean_bits_n", 64),
                    config.get_or("mean_bits_d", 1),
                    config.get_or("mean_length_n", 4),
                    config.get_or("mean_length_d", 1),
                )
            },
            &|seed| {
                striped_random_unsigneds::<u64>(
                    seed,
                    config.get_or("mean_stripe_n", 32),
                    config.get_or("mean_stripe_d", 1),
                )
            },
            &|seed| {
                striped_random_positive_unsigneds::<u64>(
                    seed,
                    config.get_or("mean_stripe_n", 32),
                    config.get_or("mean_stripe_d", 1),
                )
            },
        )
        .map(|(p, x, m)| (p, x % m, m)),
    )
}

pub fn special_random_integer_polynomial_unsigned_unsigned_triple_gen_var_2(
    config: &GenConfig,
) -> It<(IntegerPolynomial, u64, u64)> {
    Box::new(random_triples_xyy(
        EXAMPLE_SEED,
        &|seed| {
            striped_random_integer_polynomials(
                seed,
                config.get_or("mean_stripe_n", 32),
                config.get_or("mean_stripe_d", 1),
                config.get_or("mean_bits_n", 64),
                config.get_or("mean_bits_d", 1),
                config.get_or("mean_length_n", 4),
                config.get_or("mean_length_d", 1),
            )
        },
        &|seed| {
            geometric_random_unsigneds(
                seed,
                config.get_or("mean_small_n", 8),
                config.get_or("mean_small_d", 1),
            )
        },
    ))
}

pub fn special_random_natural_polynomial_gen(config: &GenConfig) -> It<NaturalPolynomial> {
    Box::new(striped_random_natural_polynomials(
        EXAMPLE_SEED,
        config.get_or("mean_stripe_n", 32),
        config.get_or("mean_stripe_d", 1),
        config.get_or("mean_bits_n", 64),
        config.get_or("mean_bits_d", 1),
        config.get_or("mean_length_n", 4),
        config.get_or("mean_length_d", 1),
    ))
}
pub fn special_random_natural_polynomial_pair_gen(
    config: &GenConfig,
) -> It<(NaturalPolynomial, NaturalPolynomial)> {
    Box::new(random_pairs_from_single(
        striped_random_natural_polynomials(
            EXAMPLE_SEED,
            config.get_or("mean_stripe_n", 32),
            config.get_or("mean_stripe_d", 1),
            config.get_or("mean_bits_n", 64),
            config.get_or("mean_bits_d", 1),
            config.get_or("mean_length_n", 4),
            config.get_or("mean_length_d", 1),
        ),
    ))
}

pub fn special_random_natural_polynomial_pair_gen_var_1(
    config: &GenConfig,
) -> It<(NaturalPolynomial, NaturalPolynomial)> {
    Box::new(random_pairs(
        EXAMPLE_SEED,
        &|seed| {
            striped_random_natural_polynomials_min_degree(
                seed,
                4,
                config.get_or("mean_stripe_n", 32),
                config.get_or("mean_stripe_d", 1),
                config.get_or("mean_bits_n", 64),
                config.get_or("mean_bits_d", 1),
                config.get_or("mean_length_n", 8),
                config.get_or("mean_length_d", 1),
            )
        },
        &|seed| {
            striped_random_natural_polynomials_min_degree(
                seed,
                2,
                config.get_or("mean_stripe_n", 32),
                config.get_or("mean_stripe_d", 1),
                config.get_or("mean_bits_n", 64),
                config.get_or("mean_bits_d", 1),
                config.get_or("mean_length_n", 4),
                config.get_or("mean_length_d", 1),
            )
        },
    ))
}

pub fn special_random_natural_polynomial_pair_gen_var_2(
    config: &GenConfig,
) -> It<(NaturalPolynomial, NaturalPolynomial)> {
    Box::new(
        random_triples(
            EXAMPLE_SEED,
            &|seed| {
                striped_random_natural_polynomials_min_degree(
                    seed,
                    4,
                    config.get_or("mean_stripe_n", 32),
                    config.get_or("mean_stripe_d", 1),
                    config.get_or("mean_bits_n", 64),
                    config.get_or("mean_bits_d", 1),
                    config.get_or("mean_length_n", 8),
                    config.get_or("mean_length_d", 1),
                )
            },
            &|seed| {
                striped_random_naturals(
                    seed,
                    config.get_or("mean_stripe_n", 32),
                    config.get_or("mean_stripe_d", 1),
                    config.get_or("mean_bits_n", 64),
                    config.get_or("mean_bits_d", 1),
                )
            },
            &|seed| {
                striped_random_positive_naturals(
                    seed,
                    config.get_or("mean_stripe_n", 32),
                    config.get_or("mean_stripe_d", 1),
                    config.get_or("mean_bits_n", 64),
                    config.get_or("mean_bits_d", 1),
                )
            },
        )
        .map(|(p, a, b)| (p, NaturalPolynomial::from_coefficients_asc(vec![a, b]))),
    )
}

pub fn special_random_natural_polynomial_triple_gen(
    config: &GenConfig,
) -> It<(NaturalPolynomial, NaturalPolynomial, NaturalPolynomial)> {
    Box::new(random_triples_from_single(
        striped_random_natural_polynomials(
            EXAMPLE_SEED,
            config.get_or("mean_stripe_n", 32),
            config.get_or("mean_stripe_d", 1),
            config.get_or("mean_bits_n", 64),
            config.get_or("mean_bits_d", 1),
            config.get_or("mean_length_n", 4),
            config.get_or("mean_length_d", 1),
        ),
    ))
}

pub fn special_random_natural_polynomial_unsigned_pair_gen<T: PrimitiveUnsigned>(
    config: &GenConfig,
) -> It<(NaturalPolynomial, T)> {
    Box::new(random_pairs(
        EXAMPLE_SEED,
        &|seed| {
            striped_random_natural_polynomials(
                seed,
                config.get_or("mean_stripe_n", 32),
                config.get_or("mean_stripe_d", 1),
                config.get_or("mean_bits_n", 64),
                config.get_or("mean_bits_d", 1),
                config.get_or("mean_length_n", 4),
                config.get_or("mean_length_d", 1),
            )
        },
        &|seed| {
            striped_random_unsigneds(
                seed,
                config.get_or("mean_unsigned_stripe_n", T::WIDTH >> 1),
                config.get_or("mean_unsigned_stripe_d", 1),
            )
        },
    ))
}

pub fn special_random_natural_polynomial_unsigned_polynomial_pair_gen<T: PrimitiveUnsigned>(
    config: &GenConfig,
) -> It<(NaturalPolynomial, UnsignedPolynomial<T>)> {
    Box::new(random_pairs(
        EXAMPLE_SEED,
        &|seed| {
            striped_random_natural_polynomials(
                seed,
                config.get_or("mean_stripe_n", 32),
                config.get_or("mean_stripe_d", 1),
                config.get_or("mean_bits_n", 64),
                config.get_or("mean_bits_d", 1),
                config.get_or("mean_length_n", 4),
                config.get_or("mean_length_d", 1),
            )
        },
        &|seed| {
            striped_random_unsigned_polynomials(
                seed,
                config.get_or("mean_unsigned_stripe_n", T::WIDTH >> 1),
                config.get_or("mean_unsigned_stripe_d", 1),
                config.get_or("mean_length_n", 4),
                config.get_or("mean_length_d", 1),
            )
        },
    ))
}

pub fn special_random_natural_polynomial_unsigned_polynomial_unsigned_triple_gen_var_1<
    T: PrimitiveUnsigned,
>(
    config: &GenConfig,
) -> It<(NaturalPolynomial, UnsignedPolynomial<T>, u64)> {
    Box::new(random_triples(
        EXAMPLE_SEED,
        &|seed| {
            striped_random_natural_polynomials(
                seed,
                config.get_or("mean_stripe_n", 32),
                config.get_or("mean_stripe_d", 1),
                config.get_or("mean_bits_n", 64),
                config.get_or("mean_bits_d", 1),
                config.get_or("mean_length_n", 4),
                config.get_or("mean_length_d", 1),
            )
        },
        &|seed| {
            striped_random_unsigned_polynomials(
                seed,
                config.get_or("mean_unsigned_stripe_n", T::WIDTH >> 1),
                config.get_or("mean_unsigned_stripe_d", 1),
                config.get_or("mean_length_n", 4),
                config.get_or("mean_length_d", 1),
            )
        },
        &|seed| random_unsigned_inclusive_range(seed, 0, 19),
    ))
}

pub fn special_random_natural_polynomial_natural_pair_gen(
    config: &GenConfig,
) -> It<(NaturalPolynomial, Natural)> {
    Box::new(random_pairs(
        EXAMPLE_SEED,
        &|seed| {
            striped_random_natural_polynomials(
                seed,
                config.get_or("mean_stripe_n", 32),
                config.get_or("mean_stripe_d", 1),
                config.get_or("mean_bits_n", 64),
                config.get_or("mean_bits_d", 1),
                config.get_or("mean_length_n", 4),
                config.get_or("mean_length_d", 1),
            )
        },
        &|seed| {
            striped_random_naturals(
                seed,
                config.get_or("mean_stripe_n", 32),
                config.get_or("mean_stripe_d", 1),
                config.get_or("mean_bits_n", 64),
                config.get_or("mean_bits_d", 1),
            )
        },
    ))
}

pub fn special_random_natural_polynomial_natural_natural_triple_gen(
    config: &GenConfig,
) -> It<(NaturalPolynomial, Natural, Natural)> {
    Box::new(random_triples_xyy(
        EXAMPLE_SEED,
        &|seed| {
            striped_random_natural_polynomials(
                seed,
                config.get_or("mean_stripe_n", 32),
                config.get_or("mean_stripe_d", 1),
                config.get_or("mean_bits_n", 64),
                config.get_or("mean_bits_d", 1),
                config.get_or("mean_length_n", 4),
                config.get_or("mean_length_d", 1),
            )
        },
        &|seed| {
            striped_random_naturals(
                seed,
                config.get_or("mean_stripe_n", 32),
                config.get_or("mean_stripe_d", 1),
                config.get_or("mean_bits_n", 64),
                config.get_or("mean_bits_d", 1),
            )
        },
    ))
}

pub fn special_random_natural_polynomial_natural_pair_gen_var_1(
    config: &GenConfig,
) -> It<(NaturalPolynomial, Natural)> {
    Box::new(random_pairs(
        EXAMPLE_SEED,
        &|seed| {
            striped_random_natural_polynomials(
                seed,
                config.get_or("mean_stripe_n", 32),
                config.get_or("mean_stripe_d", 1),
                config.get_or("mean_bits_n", 64),
                config.get_or("mean_bits_d", 1),
                config.get_or("mean_length_n", 4),
                config.get_or("mean_length_d", 1),
            )
        },
        &|seed| {
            striped_random_positive_naturals(
                seed,
                config.get_or("mean_stripe_n", 32),
                config.get_or("mean_stripe_d", 1),
                config.get_or("mean_bits_n", 64),
                config.get_or("mean_bits_d", 1),
            )
        },
    ))
}

pub fn special_random_natural_polynomial_natural_pair_gen_var_2(
    config: &GenConfig,
) -> It<(NaturalPolynomial, Natural)> {
    Box::new(random_pairs(
        EXAMPLE_SEED,
        &|seed| {
            striped_random_natural_polynomials_min_degree(
                seed,
                50,
                config.get_or("mean_stripe_n", 32),
                config.get_or("mean_stripe_d", 1),
                config.get_or("mean_bits_n", 64),
                config.get_or("mean_bits_d", 1),
                config.get_or("mean_length_n", 64),
                config.get_or("mean_length_d", 1),
            )
        },
        &|seed| {
            striped_random_naturals(
                seed,
                config.get_or("mean_stripe_n", 32),
                config.get_or("mean_stripe_d", 1),
                config.get_or("mean_bits_n", 64),
                config.get_or("mean_bits_d", 1),
            )
        },
    ))
}

pub fn special_random_natural_polynomial_natural_pair_gen_var_3(
    config: &GenConfig,
) -> It<(NaturalPolynomial, Natural)> {
    Box::new(random_pairs(
        EXAMPLE_SEED,
        &|seed| {
            striped_random_natural_polynomials(
                seed,
                config.get_or("mean_stripe_n", 32),
                config.get_or("mean_stripe_d", 1),
                config.get_or("mean_bits_n", 64),
                config.get_or("mean_bits_d", 1),
                config.get_or("mean_length_n", 32),
                config.get_or("mean_length_d", 1),
            )
        },
        &|seed| uniform_random_natural_inclusive_range(seed, Natural::ZERO, Natural::from(3u32)),
    ))
}

pub fn special_random_natural_polynomial_natural_pair_gen_var_4(
    config: &GenConfig,
) -> It<(NaturalPolynomial, Natural)> {
    Box::new(
        special_random_natural_polynomial_natural_polynomial_natural_triple_gen_var_5(config)
            .map(|(p, _, m)| (p, m)),
    )
}

pub fn special_random_natural_polynomial_natural_unsigned_triple_gen_var_1(
    config: &GenConfig,
) -> It<(NaturalPolynomial, Natural, u64)> {
    Box::new(
        random_triples(
            EXAMPLE_SEED,
            &|seed| {
                striped_random_natural_polynomials(
                    seed,
                    config.get_or("mean_stripe_n", 32),
                    config.get_or("mean_stripe_d", 1),
                    config.get_or("mean_bits_n", 64),
                    config.get_or("mean_bits_d", 1),
                    config.get_or("mean_length_n", 4),
                    config.get_or("mean_length_d", 1),
                )
            },
            &|seed| {
                striped_random_naturals(
                    seed,
                    config.get_or("mean_stripe_n", 32),
                    config.get_or("mean_stripe_d", 1),
                    config.get_or("mean_bits_n", 64),
                    config.get_or("mean_bits_d", 1),
                )
            },
            &|seed| {
                geometric_random_unsigneds(
                    seed,
                    config.get_or("mean_small_n", 64),
                    config.get_or("mean_small_d", 1),
                )
            },
        )
        .map(|(p, x, mut pow)| {
            pow += max(p.height_significant_bits(), x.significant_bits());
            (p, x, pow)
        }),
    )
}

pub fn special_random_natural_polynomial_natural_unsigned_triple_gen_var_2(
    config: &GenConfig,
) -> It<(NaturalPolynomial, Natural, u64)> {
    Box::new(
        random_triples(
            EXAMPLE_SEED,
            &|seed| {
                striped_random_natural_polynomials_min_degree(
                    seed,
                    50,
                    config.get_or("mean_stripe_n", 32),
                    config.get_or("mean_stripe_d", 1),
                    config.get_or("mean_bits_n", 64),
                    config.get_or("mean_bits_d", 1),
                    config.get_or("mean_length_n", 64),
                    config.get_or("mean_length_d", 1),
                )
            },
            &|seed| {
                striped_random_naturals(
                    seed,
                    config.get_or("mean_stripe_n", 32),
                    config.get_or("mean_stripe_d", 1),
                    config.get_or("mean_bits_n", 64),
                    config.get_or("mean_bits_d", 1),
                )
            },
            &|seed| {
                geometric_random_unsigneds(
                    seed,
                    config.get_or("mean_small_n", 64),
                    config.get_or("mean_small_d", 1),
                )
            },
        )
        .map(|(p, x, mut pow)| {
            pow += max(p.height_significant_bits(), x.significant_bits());
            (p, x, pow)
        }),
    )
}

pub fn special_random_natural_polynomial_natural_unsigned_triple_gen_var_3(
    config: &GenConfig,
) -> It<(NaturalPolynomial, Natural, u64)> {
    Box::new(
        random_triples(
            EXAMPLE_SEED,
            &|seed| {
                striped_random_natural_polynomials(
                    seed,
                    config.get_or("mean_stripe_n", 32),
                    config.get_or("mean_stripe_d", 1),
                    config.get_or("mean_bits_n", 64),
                    config.get_or("mean_bits_d", 1),
                    config.get_or("mean_length_n", 32),
                    config.get_or("mean_length_d", 1),
                )
            },
            &|seed| {
                uniform_random_natural_inclusive_range(seed, Natural::ZERO, Natural::from(3u32))
            },
            &|seed| {
                geometric_random_unsigneds(
                    seed,
                    config.get_or("mean_small_n", 64),
                    config.get_or("mean_small_d", 1),
                )
            },
        )
        .map(|(p, x, mut pow)| {
            pow += max(p.height_significant_bits(), x.significant_bits());
            (p, x, pow)
        }),
    )
}

pub fn special_random_natural_polynomial_natural_natural_unsigned_quadruple_gen_var_1(
    config: &GenConfig,
) -> It<(NaturalPolynomial, Natural, Natural, u64)> {
    Box::new(
        random_quadruples_xyyz(
            EXAMPLE_SEED,
            &|seed| {
                striped_random_natural_polynomials(
                    seed,
                    config.get_or("mean_stripe_n", 32),
                    config.get_or("mean_stripe_d", 1),
                    config.get_or("mean_bits_n", 64),
                    config.get_or("mean_bits_d", 1),
                    config.get_or("mean_length_n", 4),
                    config.get_or("mean_length_d", 1),
                )
            },
            &|seed| {
                striped_random_naturals(
                    seed,
                    config.get_or("mean_stripe_n", 32),
                    config.get_or("mean_stripe_d", 1),
                    config.get_or("mean_bits_n", 64),
                    config.get_or("mean_bits_d", 1),
                )
            },
            &|seed| {
                geometric_random_unsigneds(
                    seed,
                    config.get_or("mean_small_n", 64),
                    config.get_or("mean_small_d", 1),
                )
            },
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

pub fn special_random_natural_polynomial_unsigned_unsigned_triple_gen_var_1<
    T: PrimitiveUnsigned,
>(
    config: &GenConfig,
) -> It<(NaturalPolynomial, T, u64)> {
    Box::new(
        random_triples(
            EXAMPLE_SEED,
            &|seed| {
                striped_random_natural_polynomials(
                    seed,
                    config.get_or("mean_stripe_n", 32),
                    config.get_or("mean_stripe_d", 1),
                    config.get_or("mean_bits_n", 64),
                    config.get_or("mean_bits_d", 1),
                    config.get_or("mean_length_n", 4),
                    config.get_or("mean_length_d", 1),
                )
            },
            &|seed| {
                geometric_random_unsigneds(
                    seed,
                    config.get_or("mean_small_n", 64),
                    config.get_or("mean_small_d", 1),
                )
            },
            &|seed| {
                geometric_random_unsigneds(
                    seed,
                    config.get_or("mean_small_n", 64),
                    config.get_or("mean_small_d", 1),
                )
            },
        )
        .map(|(p, bits, mut pow)| {
            pow += p.height_significant_bits();
            (p, bits, pow)
        }),
    )
}

pub fn special_random_natural_polynomial_unsigned_unsigned_triple_gen_var_4(
    config: &GenConfig,
) -> It<(NaturalPolynomial, u64, u64)> {
    Box::new(
        random_triples_xyy(
            EXAMPLE_SEED,
            &|seed| {
                striped_random_natural_polynomials(
                    seed,
                    config.get_or("mean_stripe_n", 32),
                    config.get_or("mean_stripe_d", 1),
                    config.get_or("mean_bits_n", 64),
                    config.get_or("mean_bits_d", 1),
                    config.get_or("mean_length_n", 4),
                    config.get_or("mean_length_d", 1),
                )
            },
            &|seed| {
                geometric_random_unsigneds(
                    seed,
                    config.get_or("mean_small_n", 8),
                    config.get_or("mean_small_d", 1),
                )
            },
        )
        .map(|(p, e, mut pow)| {
            pow += p.height_significant_bits();
            (p, e, pow)
        }),
    )
}

pub fn special_random_natural_polynomial_unsigned_unsigned_unsigned_quadruple_gen_var_1(
    config: &GenConfig,
) -> It<(NaturalPolynomial, u64, u64, u64)> {
    Box::new(
        random_quadruples_xyyz(
            EXAMPLE_SEED,
            &|seed| {
                striped_random_natural_polynomials(
                    seed,
                    config.get_or("mean_stripe_n", 32),
                    config.get_or("mean_stripe_d", 1),
                    config.get_or("mean_bits_n", 64),
                    config.get_or("mean_bits_d", 1),
                    config.get_or("mean_length_n", 4),
                    config.get_or("mean_length_d", 1),
                )
            },
            &|seed| {
                geometric_random_unsigneds(
                    seed,
                    config.get_or("mean_small_n", 8),
                    config.get_or("mean_small_d", 1),
                )
            },
            &|seed| {
                geometric_random_unsigneds(
                    seed,
                    config.get_or("mean_small_n", 8),
                    config.get_or("mean_small_d", 1),
                )
            },
        )
        .map(|(p, e, len, mut pow)| {
            pow += p.height_significant_bits();
            (p, e, len, pow)
        }),
    )
}

pub fn special_random_natural_polynomial_natural_polynomial_unsigned_triple_gen_var_1(
    config: &GenConfig,
) -> It<(NaturalPolynomial, NaturalPolynomial, u64)> {
    Box::new(
        random_triples_xxy(
            EXAMPLE_SEED,
            &|seed| {
                striped_random_natural_polynomials(
                    seed,
                    config.get_or("mean_stripe_n", 32),
                    config.get_or("mean_stripe_d", 1),
                    config.get_or("mean_bits_n", 64),
                    config.get_or("mean_bits_d", 1),
                    config.get_or("mean_length_n", 4),
                    config.get_or("mean_length_d", 1),
                )
            },
            &|seed| {
                geometric_random_unsigneds(
                    seed,
                    config.get_or("mean_small_n", 64),
                    config.get_or("mean_small_d", 1),
                )
            },
        )
        .map(|(p, q, pow)| (p.mod_power_of_2(pow), q.mod_power_of_2(pow), pow)),
    )
}

pub fn special_random_natural_polynomial_natural_polynomial_unsigned_triple_gen_var_2(
    config: &GenConfig,
) -> It<(NaturalPolynomial, NaturalPolynomial, u64)> {
    Box::new(random_triples_xxy(
        EXAMPLE_SEED,
        &|seed| {
            striped_random_natural_polynomials(
                seed,
                config.get_or("mean_stripe_n", 32),
                config.get_or("mean_stripe_d", 1),
                config.get_or("mean_bits_n", 64),
                config.get_or("mean_bits_d", 1),
                config.get_or("mean_length_n", 4),
                config.get_or("mean_length_d", 1),
            )
        },
        &|seed| random_unsigned_inclusive_range(seed, 0, 19),
    ))
}

// Quadruples `(p, q, low, high)` where `low <= high <= 19`.
pub fn special_random_natural_polynomial_natural_polynomial_unsigned_unsigned_quadruple_gen_var_1(
    config: &GenConfig,
) -> It<(NaturalPolynomial, NaturalPolynomial, u64, u64)> {
    Box::new(
        random_triples_xxy(
            EXAMPLE_SEED,
            &|seed| {
                striped_random_natural_polynomials(
                    seed,
                    config.get_or("mean_stripe_n", 32),
                    config.get_or("mean_stripe_d", 1),
                    config.get_or("mean_bits_n", 64),
                    config.get_or("mean_bits_d", 1),
                    config.get_or("mean_length_n", 4),
                    config.get_or("mean_length_d", 1),
                )
            },
            &|seed| {
                random_pairs_from_single(random_unsigned_inclusive_range(seed, 0, 19))
                    .filter(|&(low, high)| low <= high)
            },
        )
        .map(|(p, q, (low, high))| (p, q, low, high)),
    )
}

pub fn special_random_natural_polynomial_pair_unsigned_unsigned_quadruple_gen_var_1(
    config: &GenConfig,
) -> It<(NaturalPolynomial, NaturalPolynomial, u64, u64)> {
    Box::new(
        random_quadruples_xxyz(
            EXAMPLE_SEED,
            &|seed| {
                striped_random_natural_polynomials(
                    seed,
                    config.get_or("mean_stripe_n", 32),
                    config.get_or("mean_stripe_d", 1),
                    config.get_or("mean_bits_n", 64),
                    config.get_or("mean_bits_d", 1),
                    config.get_or("mean_length_n", 4),
                    config.get_or("mean_length_d", 1),
                )
            },
            &|seed| random_unsigned_inclusive_range(seed, 0, 19),
            &|seed| {
                geometric_random_unsigneds(
                    seed,
                    config.get_or("mean_small_n", 64),
                    config.get_or("mean_small_d", 1),
                )
            },
        )
        .map(|(p, q, len, pow)| (p.mod_power_of_2(pow), q.mod_power_of_2(pow), len, pow)),
    )
}

pub fn special_random_natural_polynomial_pair_unsigned_unsigned_quadruple_gen_var_2(
    config: &GenConfig,
) -> It<(NaturalPolynomial, NaturalPolynomial, u64, u64)> {
    Box::new(
        random_quadruples_xxyz(
            EXAMPLE_SEED,
            &|seed| {
                striped_random_natural_polynomials(
                    seed,
                    config.get_or("mean_stripe_n", 32),
                    config.get_or("mean_stripe_d", 1),
                    config.get_or("mean_bits_n", 64),
                    config.get_or("mean_bits_d", 1),
                    config.get_or("mean_length_n", 4),
                    config.get_or("mean_length_d", 1),
                )
            },
            &|seed| random_unsigned_inclusive_range(seed, 0, 19),
            &|seed| {
                geometric_random_unsigneds(
                    seed,
                    config.get_or("mean_small_n", 64),
                    config.get_or("mean_small_d", 1),
                )
            },
        )
        .map(|(p, q, len, pow)| {
            (
                p.mod_power_of_2(pow),
                q.mod_power_of_2(pow).mul_power_of_x(1),
                len,
                pow,
            )
        }),
    )
}

pub fn special_random_natural_polynomial_pair_unsigned_unsigned_quadruple_gen_var_3(
    config: &GenConfig,
) -> It<(NaturalPolynomial, NaturalPolynomial, u64, u64)> {
    Box::new(
        random_quadruples_xxyz(
            EXAMPLE_SEED,
            &|seed| {
                striped_random_natural_polynomials(
                    seed,
                    config.get_or("mean_stripe_n", 32),
                    config.get_or("mean_stripe_d", 1),
                    config.get_or("mean_bits_n", 64),
                    config.get_or("mean_bits_d", 1),
                    config.get_or("mean_length_n", 4),
                    config.get_or("mean_length_d", 1),
                )
            },
            &|seed| random_unsigned_inclusive_range(seed, 0, 1000),
            &|seed| {
                geometric_random_unsigneds(
                    seed,
                    config.get_or("mean_small_n", 64),
                    config.get_or("mean_small_d", 1),
                )
            },
        )
        .map(|(p, q, len, pow)| {
            (
                p.mod_power_of_2(pow),
                q.mod_power_of_2(pow).mul_power_of_x(1),
                len,
                pow,
            )
        }),
    )
}

pub fn special_random_natural_polynomial_pair_unsigned_natural_quadruple_gen_var_1(
    config: &GenConfig,
) -> It<(NaturalPolynomial, NaturalPolynomial, u64, Natural)> {
    Box::new(
        random_quadruples_xxyz(
            EXAMPLE_SEED,
            &|seed| {
                striped_random_natural_polynomials(
                    seed,
                    config.get_or("mean_stripe_n", 32),
                    config.get_or("mean_stripe_d", 1),
                    config.get_or("mean_bits_n", 64),
                    config.get_or("mean_bits_d", 1),
                    config.get_or("mean_length_n", 4),
                    config.get_or("mean_length_d", 1),
                )
            },
            &|seed| random_unsigned_inclusive_range(seed, 0, 19),
            &|seed| {
                striped_random_positive_naturals(
                    seed,
                    config.get_or("mean_stripe_n", 32),
                    config.get_or("mean_stripe_d", 1),
                    config.get_or("mean_bits_n", 64),
                    config.get_or("mean_bits_d", 1),
                )
            },
        )
        .map(|(p, q, len, m)| (p.mod_op(&m), q.mod_op(&m), len, m)),
    )
}

pub fn special_random_natural_polynomial_pair_unsigned_natural_quadruple_gen_var_4(
    config: &GenConfig,
) -> It<(NaturalPolynomial, NaturalPolynomial, u64, Natural)> {
    Box::new(
        random_quadruples_xxyz(
            EXAMPLE_SEED,
            &|seed| {
                striped_random_natural_polynomials(
                    seed,
                    config.get_or("mean_stripe_n", 32),
                    config.get_or("mean_stripe_d", 1),
                    config.get_or("mean_bits_n", 64),
                    config.get_or("mean_bits_d", 1),
                    config.get_or("mean_length_n", 4),
                    config.get_or("mean_length_d", 1),
                )
            },
            &|seed| random_unsigned_inclusive_range(seed, 0, 19),
            &|seed| {
                striped_random_positive_naturals(
                    seed,
                    config.get_or("mean_stripe_n", 32),
                    config.get_or("mean_stripe_d", 1),
                    config.get_or("mean_bits_n", 64),
                    config.get_or("mean_bits_d", 1),
                )
            },
        )
        .map(|(p, q, len, m)| (p.mod_op(&m), q.mod_op(&m), len, m))
        .filter(|(_, q, _, m)| q.coefficient(0).coprime_with(m)),
    )
}

pub fn special_random_natural_polynomial_pair_unsigned_natural_quadruple_gen_var_5(
    config: &GenConfig,
) -> It<(NaturalPolynomial, NaturalPolynomial, u64, Natural)> {
    Box::new(
        random_quadruples_xxyz(
            EXAMPLE_SEED,
            &|seed| {
                striped_random_natural_polynomials(
                    seed,
                    config.get_or("mean_stripe_n", 32),
                    config.get_or("mean_stripe_d", 1),
                    config.get_or("mean_bits_n", 64),
                    config.get_or("mean_bits_d", 1),
                    config.get_or("mean_length_n", 4),
                    config.get_or("mean_length_d", 1),
                )
            },
            &|seed| random_unsigned_inclusive_range(seed, 0, 1000),
            &|seed| {
                striped_random_positive_naturals(
                    seed,
                    config.get_or("mean_stripe_n", 32),
                    config.get_or("mean_stripe_d", 1),
                    config.get_or("mean_bits_n", 64),
                    config.get_or("mean_bits_d", 1),
                )
            },
        )
        .map(|(p, q, len, m)| (p.mod_op(&m), q.mod_op(&m), len, m))
        .filter(|(_, q, _, m)| q.coefficient(0).coprime_with(m)),
    )
}

pub fn special_random_natural_polynomial_pair_unsigned_unsigned_quadruple_gen_var_4(
    config: &GenConfig,
) -> It<(NaturalPolynomial, NaturalPolynomial, u64, u64)> {
    Box::new(
        random_quadruples_xxyz(
            EXAMPLE_SEED,
            &|seed| {
                striped_random_natural_polynomials(
                    seed,
                    config.get_or("mean_stripe_n", 32),
                    config.get_or("mean_stripe_d", 1),
                    config.get_or("mean_bits_n", 64),
                    config.get_or("mean_bits_d", 1),
                    config.get_or("mean_length_n", 4),
                    config.get_or("mean_length_d", 1),
                )
            },
            &|seed| random_unsigned_inclusive_range(seed, 0, 19),
            &|seed| {
                geometric_random_unsigneds(
                    seed,
                    config.get_or("mean_small_n", 64),
                    config.get_or("mean_small_d", 1),
                )
            },
        )
        .map(|(p, q, len, pow)| (p.mod_power_of_2(pow), q.mod_power_of_2(pow), len, pow))
        .filter(|(_, q, _, pow)| *pow == 0 || q.coefficient(0).odd()),
    )
}

pub fn special_random_natural_polynomial_pair_unsigned_unsigned_quadruple_gen_var_5(
    config: &GenConfig,
) -> It<(NaturalPolynomial, NaturalPolynomial, u64, u64)> {
    Box::new(
        random_quadruples_xxyz(
            EXAMPLE_SEED,
            &|seed| {
                striped_random_natural_polynomials(
                    seed,
                    config.get_or("mean_stripe_n", 32),
                    config.get_or("mean_stripe_d", 1),
                    config.get_or("mean_bits_n", 64),
                    config.get_or("mean_bits_d", 1),
                    config.get_or("mean_length_n", 4),
                    config.get_or("mean_length_d", 1),
                )
            },
            &|seed| random_unsigned_inclusive_range(seed, 0, 1000),
            &|seed| {
                geometric_random_unsigneds(
                    seed,
                    config.get_or("mean_small_n", 64),
                    config.get_or("mean_small_d", 1),
                )
            },
        )
        .map(|(p, q, len, pow)| (p.mod_power_of_2(pow), q.mod_power_of_2(pow), len, pow))
        .filter(|(_, q, _, pow)| *pow == 0 || q.coefficient(0).odd()),
    )
}

pub fn special_random_natural_polynomial_pair_unsigned_natural_quadruple_gen_var_2(
    config: &GenConfig,
) -> It<(NaturalPolynomial, NaturalPolynomial, u64, Natural)> {
    Box::new(
        random_quadruples_xxyz(
            EXAMPLE_SEED,
            &|seed| {
                striped_random_natural_polynomials(
                    seed,
                    config.get_or("mean_stripe_n", 32),
                    config.get_or("mean_stripe_d", 1),
                    config.get_or("mean_bits_n", 64),
                    config.get_or("mean_bits_d", 1),
                    config.get_or("mean_length_n", 4),
                    config.get_or("mean_length_d", 1),
                )
            },
            &|seed| random_unsigned_inclusive_range(seed, 0, 19),
            &|seed| {
                striped_random_positive_naturals(
                    seed,
                    config.get_or("mean_stripe_n", 32),
                    config.get_or("mean_stripe_d", 1),
                    config.get_or("mean_bits_n", 64),
                    config.get_or("mean_bits_d", 1),
                )
            },
        )
        .map(|(p, q, len, m)| (p.mod_op(&m), q.mod_op(&m).mul_power_of_x(1), len, m)),
    )
}

pub fn special_random_natural_polynomial_pair_unsigned_natural_quadruple_gen_var_3(
    config: &GenConfig,
) -> It<(NaturalPolynomial, NaturalPolynomial, u64, Natural)> {
    Box::new(
        random_quadruples_xxyz(
            EXAMPLE_SEED,
            &|seed| {
                striped_random_natural_polynomials(
                    seed,
                    config.get_or("mean_stripe_n", 32),
                    config.get_or("mean_stripe_d", 1),
                    config.get_or("mean_bits_n", 64),
                    config.get_or("mean_bits_d", 1),
                    config.get_or("mean_length_n", 4),
                    config.get_or("mean_length_d", 1),
                )
            },
            &|seed| random_unsigned_inclusive_range(seed, 0, 1000),
            &|seed| {
                striped_random_positive_naturals(
                    seed,
                    config.get_or("mean_stripe_n", 32),
                    config.get_or("mean_stripe_d", 1),
                    config.get_or("mean_bits_n", 64),
                    config.get_or("mean_bits_d", 1),
                )
            },
        )
        .map(|(p, q, len, m)| (p.mod_op(&m), q.mod_op(&m).mul_power_of_x(1), len, m)),
    )
}

pub fn special_random_natural_polynomial_natural_polynomial_natural_triple_gen_var_1(
    config: &GenConfig,
) -> It<(NaturalPolynomial, NaturalPolynomial, Natural)> {
    Box::new(
        random_triples_xxy(
            EXAMPLE_SEED,
            &|seed| {
                striped_random_natural_polynomials(
                    seed,
                    config.get_or("mean_stripe_n", 32),
                    config.get_or("mean_stripe_d", 1),
                    config.get_or("mean_bits_n", 64),
                    config.get_or("mean_bits_d", 1),
                    config.get_or("mean_length_n", 4),
                    config.get_or("mean_length_d", 1),
                )
            },
            &|seed| {
                striped_random_positive_naturals(
                    seed,
                    config.get_or("mean_stripe_n", 32),
                    config.get_or("mean_stripe_d", 1),
                    config.get_or("mean_bits_n", 64),
                    config.get_or("mean_bits_d", 1),
                )
            },
        )
        .map(|(p, q, m)| (p.mod_op(&m), q.mod_op(&m), m)),
    )
}

pub fn special_random_natural_polynomial_natural_polynomial_natural_triple_gen_var_2(
    config: &GenConfig,
) -> It<(NaturalPolynomial, NaturalPolynomial, Natural)> {
    Box::new(
        special_random_natural_polynomial_natural_polynomial_natural_triple_gen_var_1(config)
            .filter(|(_, q, m)| {
                q.coefficients_asc()
                    .last()
                    .is_some_and(|y| y.coprime_with(m))
            }),
    )
}

pub fn special_random_natural_polynomial_natural_polynomial_natural_triple_gen_var_3(
    config: &GenConfig,
) -> It<(NaturalPolynomial, NaturalPolynomial, Natural)> {
    Box::new(
        special_random_natural_polynomial_natural_polynomial_natural_triple_gen_var_2(config)
            .map(|(p, q, m)| ((&q).mod_mul(&p, &m), q, m)),
    )
}

pub fn special_random_natural_polynomial_natural_polynomial_natural_triple_gen_var_4(
    config: &GenConfig,
) -> It<(NaturalPolynomial, NaturalPolynomial, Natural)> {
    Box::new(
        special_random_natural_polynomial_natural_polynomial_natural_triple_gen_var_3(config)
            .filter(|(_, q, _)| q.coefficients_asc().len() > 1),
    )
}

pub fn special_random_natural_polynomial_natural_polynomial_natural_triple_gen_var_5(
    config: &GenConfig,
) -> It<(NaturalPolynomial, NaturalPolynomial, Natural)> {
    let large_primes: Vec<Natural> = LARGE_PRIMES
        .iter()
        .map(|p| Natural::from_str(p).unwrap())
        .collect();
    let mut use_large = random_bools(EXAMPLE_SEED.fork("use_large"));
    let mut indices =
        random_unsigned_range::<usize>(EXAMPLE_SEED.fork("indices"), 0, LARGE_PRIMES.len());
    let mut bit_lengths =
        random_unsigned_inclusive_range::<u64>(EXAMPLE_SEED.fork("bits"), 2, u64::WIDTH);
    let mut candidates = striped_random_unsigneds::<u64>(
        EXAMPLE_SEED.fork("candidates"),
        config.get_or("mean_stripe_n", 32),
        config.get_or("mean_stripe_d", 1),
    );
    let mut polynomials = striped_random_natural_polynomials(
        EXAMPLE_SEED.fork("polynomials"),
        config.get_or("mean_stripe_n", 32),
        config.get_or("mean_stripe_d", 1),
        config.get_or("mean_bits_n", 512),
        config.get_or("mean_bits_d", 1),
        config.get_or("mean_length_n", 4),
        config.get_or("mean_length_d", 1),
    );
    let mut factors = striped_random_natural_polynomials(
        EXAMPLE_SEED.fork("factors"),
        config.get_or("mean_stripe_n", 32),
        config.get_or("mean_stripe_d", 1),
        config.get_or("mean_bits_n", 512),
        config.get_or("mean_bits_d", 1),
        config.get_or("mean_factor_length_n", 2),
        config.get_or("mean_factor_length_d", 1),
    );
    Box::new(repeat_with(move || {
        // A large prime from the list half the time, and otherwise a prime that fits in a `u64`,
        // with a random number of bits.
        let m = if use_large.next().unwrap() {
            large_primes[indices.next().unwrap()].clone()
        } else {
            let bits = bit_lengths.next().unwrap();
            Natural::from(loop {
                let x =
                    (candidates.next().unwrap() >> (u64::WIDTH - bits)) | u64::power_of_2(bits - 1);
                if x.is_prime() {
                    break x;
                }
            })
        };
        let p = polynomials.next().unwrap().mod_op(&m);
        let q = polynomials.next().unwrap().mod_op(&m);
        let c = factors.next().unwrap().mod_op(&m);
        if c == NaturalPolynomial::ZERO {
            (p, q, m)
        } else {
            (p.mod_mul(&c, &m), q.mod_mul(c, &m), m)
        }
    }))
}

pub fn special_random_natural_polynomial_natural_natural_triple_gen_var_1(
    config: &GenConfig,
) -> It<(NaturalPolynomial, Natural, Natural)> {
    Box::new(
        random_triples_xyy(
            EXAMPLE_SEED,
            &|seed| {
                striped_random_natural_polynomials(
                    seed,
                    config.get_or("mean_stripe_n", 32),
                    config.get_or("mean_stripe_d", 1),
                    config.get_or("mean_bits_n", 64),
                    config.get_or("mean_bits_d", 1),
                    config.get_or("mean_length_n", 4),
                    config.get_or("mean_length_d", 1),
                )
            },
            &|seed| {
                striped_random_naturals(
                    seed,
                    config.get_or("mean_stripe_n", 32),
                    config.get_or("mean_stripe_d", 1),
                    config.get_or("mean_bits_n", 64),
                    config.get_or("mean_bits_d", 1),
                )
            },
        )
        .map(|(p, x, m)| {
            let m = max(p.height_ref(), &x) + m + Natural::ONE;
            (p, x, m)
        }),
    )
}

pub fn special_random_natural_polynomial_natural_natural_triple_gen_var_2(
    config: &GenConfig,
) -> It<(NaturalPolynomial, Natural, Natural)> {
    Box::new(
        random_triples_xyy(
            EXAMPLE_SEED,
            &|seed| {
                striped_random_natural_polynomials_min_degree(
                    seed,
                    50,
                    config.get_or("mean_stripe_n", 32),
                    config.get_or("mean_stripe_d", 1),
                    config.get_or("mean_bits_n", 64),
                    config.get_or("mean_bits_d", 1),
                    config.get_or("mean_length_n", 64),
                    config.get_or("mean_length_d", 1),
                )
            },
            &|seed| {
                striped_random_naturals(
                    seed,
                    config.get_or("mean_stripe_n", 32),
                    config.get_or("mean_stripe_d", 1),
                    config.get_or("mean_bits_n", 64),
                    config.get_or("mean_bits_d", 1),
                )
            },
        )
        .map(|(p, x, m)| {
            let m = max(p.height_ref(), &x) + m + Natural::ONE;
            (p, x, m)
        }),
    )
}

pub fn special_random_natural_polynomial_natural_natural_triple_gen_var_3(
    config: &GenConfig,
) -> It<(NaturalPolynomial, Natural, Natural)> {
    Box::new(
        random_triples(
            EXAMPLE_SEED,
            &|seed| {
                striped_random_natural_polynomials(
                    seed,
                    config.get_or("mean_stripe_n", 32),
                    config.get_or("mean_stripe_d", 1),
                    config.get_or("mean_bits_n", 64),
                    config.get_or("mean_bits_d", 1),
                    config.get_or("mean_length_n", 32),
                    config.get_or("mean_length_d", 1),
                )
            },
            &|seed| {
                uniform_random_natural_inclusive_range(seed, Natural::ZERO, Natural::from(3u32))
            },
            &|seed| {
                striped_random_naturals(
                    seed,
                    config.get_or("mean_stripe_n", 32),
                    config.get_or("mean_stripe_d", 1),
                    config.get_or("mean_bits_n", 64),
                    config.get_or("mean_bits_d", 1),
                )
            },
        )
        .map(|(p, x, m)| {
            let m = max(p.height_ref(), &x) + m + Natural::ONE;
            (p, x, m)
        }),
    )
}

pub fn special_random_natural_polynomial_natural_natural_natural_quadruple_gen_var_1(
    config: &GenConfig,
) -> It<(NaturalPolynomial, Natural, Natural, Natural)> {
    Box::new(
        random_quadruples_xyyz(
            EXAMPLE_SEED,
            &|seed| {
                striped_random_natural_polynomials(
                    seed,
                    config.get_or("mean_stripe_n", 32),
                    config.get_or("mean_stripe_d", 1),
                    config.get_or("mean_bits_n", 64),
                    config.get_or("mean_bits_d", 1),
                    config.get_or("mean_length_n", 4),
                    config.get_or("mean_length_d", 1),
                )
            },
            &|seed| {
                striped_random_naturals(
                    seed,
                    config.get_or("mean_stripe_n", 32),
                    config.get_or("mean_stripe_d", 1),
                    config.get_or("mean_bits_n", 64),
                    config.get_or("mean_bits_d", 1),
                )
            },
            &|seed| {
                striped_random_naturals(
                    seed,
                    config.get_or("mean_stripe_n", 32),
                    config.get_or("mean_stripe_d", 1),
                    config.get_or("mean_bits_n", 64),
                    config.get_or("mean_bits_d", 1),
                )
            },
        )
        .map(|(p, x, y, m)| {
            let m = max(p.height_ref(), max(&x, &y)) + m + Natural::ONE;
            (p, x, y, m)
        }),
    )
}

pub fn special_random_natural_polynomial_unsigned_natural_triple_gen_var_1<T: PrimitiveUnsigned>(
    config: &GenConfig,
) -> It<(NaturalPolynomial, T, Natural)> {
    Box::new(
        random_triples(
            EXAMPLE_SEED,
            &|seed| {
                striped_random_natural_polynomials(
                    seed,
                    config.get_or("mean_stripe_n", 32),
                    config.get_or("mean_stripe_d", 1),
                    config.get_or("mean_bits_n", 64),
                    config.get_or("mean_bits_d", 1),
                    config.get_or("mean_length_n", 4),
                    config.get_or("mean_length_d", 1),
                )
            },
            &|seed| {
                geometric_random_unsigneds(
                    seed,
                    config.get_or("mean_small_n", 64),
                    config.get_or("mean_small_d", 1),
                )
            },
            &|seed| {
                striped_random_naturals(
                    seed,
                    config.get_or("mean_stripe_n", 32),
                    config.get_or("mean_stripe_d", 1),
                    config.get_or("mean_bits_n", 64),
                    config.get_or("mean_bits_d", 1),
                )
            },
        )
        .map(|(p, bits, m)| {
            let m = p.height_ref() + m + Natural::ONE;
            (p, bits, m)
        }),
    )
}

pub fn special_random_natural_polynomial_unsigned_natural_triple_gen_var_3(
    config: &GenConfig,
) -> It<(NaturalPolynomial, u64, Natural)> {
    Box::new(
        random_triples(
            EXAMPLE_SEED,
            &|seed| {
                striped_random_natural_polynomials(
                    seed,
                    config.get_or("mean_stripe_n", 32),
                    config.get_or("mean_stripe_d", 1),
                    config.get_or("mean_bits_n", 64),
                    config.get_or("mean_bits_d", 1),
                    config.get_or("mean_length_n", 4),
                    config.get_or("mean_length_d", 1),
                )
            },
            &|seed| {
                geometric_random_unsigneds(
                    seed,
                    config.get_or("mean_small_n", 8),
                    config.get_or("mean_small_d", 1),
                )
            },
            &|seed| {
                striped_random_naturals(
                    seed,
                    config.get_or("mean_stripe_n", 32),
                    config.get_or("mean_stripe_d", 1),
                    config.get_or("mean_bits_n", 64),
                    config.get_or("mean_bits_d", 1),
                )
            },
        )
        .map(|(p, e, m)| {
            let m = p.height_ref() + m + Natural::ONE;
            (p, e, m)
        }),
    )
}

pub fn special_random_natural_polynomial_unsigned_natural_triple_gen_var_4(
    config: &GenConfig,
) -> It<(NaturalPolynomial, u64, Natural)> {
    Box::new(
        random_triples(
            EXAMPLE_SEED,
            &|seed| {
                striped_random_natural_polynomials(
                    seed,
                    config.get_or("mean_stripe_n", 32),
                    config.get_or("mean_stripe_d", 1),
                    config.get_or("mean_bits_n", 64),
                    config.get_or("mean_bits_d", 1),
                    config.get_or("mean_length_n", 4),
                    config.get_or("mean_length_d", 1),
                )
            },
            &|seed| random_unsigned_inclusive_range(seed, 0, 1000),
            &|seed| {
                striped_random_naturals(
                    seed,
                    config.get_or("mean_stripe_n", 32),
                    config.get_or("mean_stripe_d", 1),
                    config.get_or("mean_bits_n", 64),
                    config.get_or("mean_bits_d", 1),
                )
            },
        )
        .map(|(p, e, m)| {
            let m = p.height_ref() + m + Natural::ONE;
            (p, e, m)
        }),
    )
}

pub fn special_random_natural_polynomial_unsigned_unsigned_triple_gen_var_6(
    config: &GenConfig,
) -> It<(NaturalPolynomial, u64, u64)> {
    Box::new(
        random_triples(
            EXAMPLE_SEED,
            &|seed| {
                striped_random_natural_polynomials(
                    seed,
                    config.get_or("mean_stripe_n", 32),
                    config.get_or("mean_stripe_d", 1),
                    config.get_or("mean_bits_n", 64),
                    config.get_or("mean_bits_d", 1),
                    config.get_or("mean_length_n", 4),
                    config.get_or("mean_length_d", 1),
                )
            },
            &|seed| random_unsigned_inclusive_range(seed, 0, 1000),
            &|seed| {
                geometric_random_unsigneds(
                    seed,
                    config.get_or("mean_small_n", 8),
                    config.get_or("mean_small_d", 1),
                )
            },
        )
        .map(|(p, len, mut pow)| {
            pow += p.height_significant_bits();
            (p, len, pow)
        }),
    )
}

pub fn special_random_natural_polynomial_unsigned_unsigned_natural_quadruple_gen_var_1(
    config: &GenConfig,
) -> It<(NaturalPolynomial, u64, u64, Natural)> {
    Box::new(
        random_quadruples_xyyz(
            EXAMPLE_SEED,
            &|seed| {
                striped_random_natural_polynomials(
                    seed,
                    config.get_or("mean_stripe_n", 32),
                    config.get_or("mean_stripe_d", 1),
                    config.get_or("mean_bits_n", 64),
                    config.get_or("mean_bits_d", 1),
                    config.get_or("mean_length_n", 4),
                    config.get_or("mean_length_d", 1),
                )
            },
            &|seed| {
                geometric_random_unsigneds(
                    seed,
                    config.get_or("mean_small_n", 8),
                    config.get_or("mean_small_d", 1),
                )
            },
            &|seed| {
                striped_random_naturals(
                    seed,
                    config.get_or("mean_stripe_n", 32),
                    config.get_or("mean_stripe_d", 1),
                    config.get_or("mean_bits_n", 64),
                    config.get_or("mean_bits_d", 1),
                )
            },
        )
        .map(|(p, e, len, m)| {
            let m = p.height_ref() + m + Natural::ONE;
            (p, e, len, m)
        }),
    )
}

pub fn special_random_natural_polynomial_unsigned_natural_triple_gen_var_2(
    config: &GenConfig,
) -> It<(NaturalPolynomial, u64, Natural)> {
    Box::new(
        random_triples(
            EXAMPLE_SEED,
            &|seed| {
                striped_random_natural_polynomials(
                    seed,
                    config.get_or("mean_stripe_n", 32),
                    config.get_or("mean_stripe_d", 1),
                    config.get_or("mean_bits_n", 64),
                    config.get_or("mean_bits_d", 1),
                    config.get_or("mean_length_n", 4),
                    config.get_or("mean_length_d", 1),
                )
            },
            &|seed| random_unsigned_inclusive_range(seed, 0, 7),
            &|seed| {
                striped_random_naturals(
                    seed,
                    config.get_or("mean_stripe_n", 32),
                    config.get_or("mean_stripe_d", 1),
                    config.get_or("mean_bits_n", 64),
                    config.get_or("mean_bits_d", 1),
                )
            },
        )
        .map(|(p, n, m)| {
            let m = p.height_ref() + m + Natural::ONE;
            (p, n, m)
        }),
    )
}

pub fn special_random_natural_polynomial_unsigned_unsigned_triple_gen_var_2(
    config: &GenConfig,
) -> It<(NaturalPolynomial, u64, u64)> {
    Box::new(
        random_triples(
            EXAMPLE_SEED,
            &|seed| {
                striped_random_natural_polynomials(
                    seed,
                    config.get_or("mean_stripe_n", 32),
                    config.get_or("mean_stripe_d", 1),
                    config.get_or("mean_bits_n", 64),
                    config.get_or("mean_bits_d", 1),
                    config.get_or("mean_length_n", 4),
                    config.get_or("mean_length_d", 1),
                )
            },
            &|seed| random_unsigned_inclusive_range(seed, 0, 7),
            &|seed| {
                geometric_random_unsigneds(
                    seed,
                    config.get_or("mean_small_n", 64),
                    config.get_or("mean_small_d", 1),
                )
            },
        )
        .map(|(p, n, mut pow)| {
            pow += p.height_significant_bits();
            (p, n, pow)
        }),
    )
}

pub fn special_random_natural_polynomial_natural_vec_pair_gen(
    config: &GenConfig,
) -> It<(NaturalPolynomial, Vec<Natural>)> {
    Box::new(random_pairs(
        EXAMPLE_SEED,
        &|seed| {
            striped_random_natural_polynomials(
                seed,
                config.get_or("mean_stripe_n", 32),
                config.get_or("mean_stripe_d", 1),
                config.get_or("mean_bits_n", 64),
                config.get_or("mean_bits_d", 1),
                config.get_or("mean_length_n", 4),
                config.get_or("mean_length_d", 1),
            )
        },
        &|seed| {
            random_vecs(
                seed,
                &|seed_2| {
                    striped_random_naturals(
                        seed_2,
                        config.get_or("mean_stripe_n", 32),
                        config.get_or("mean_stripe_d", 1),
                        config.get_or("mean_bits_n", 64),
                        config.get_or("mean_bits_d", 1),
                    )
                },
                config.get_or("mean_points_n", 8),
                config.get_or("mean_points_d", 1),
            )
        },
    ))
}

pub fn special_random_natural_polynomial_natural_vec_natural_triple_gen_var_1(
    config: &GenConfig,
) -> It<(NaturalPolynomial, Vec<Natural>, Natural)> {
    Box::new(
        random_triples(
            EXAMPLE_SEED,
            &|seed| {
                striped_random_natural_polynomials(
                    seed,
                    config.get_or("mean_stripe_n", 32),
                    config.get_or("mean_stripe_d", 1),
                    config.get_or("mean_bits_n", 64),
                    config.get_or("mean_bits_d", 1),
                    config.get_or("mean_length_n", 4),
                    config.get_or("mean_length_d", 1),
                )
            },
            &|seed| {
                random_vecs(
                    seed,
                    &|seed_2| {
                        striped_random_naturals(
                            seed_2,
                            config.get_or("mean_stripe_n", 32),
                            config.get_or("mean_stripe_d", 1),
                            config.get_or("mean_bits_n", 64),
                            config.get_or("mean_bits_d", 1),
                        )
                    },
                    config.get_or("mean_points_n", 8),
                    config.get_or("mean_points_d", 1),
                )
            },
            &|seed| {
                striped_random_naturals(
                    seed,
                    config.get_or("mean_stripe_n", 32),
                    config.get_or("mean_stripe_d", 1),
                    config.get_or("mean_bits_n", 64),
                    config.get_or("mean_bits_d", 1),
                )
            },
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

pub fn special_random_natural_polynomial_natural_vec_unsigned_triple_gen_var_1(
    config: &GenConfig,
) -> It<(NaturalPolynomial, Vec<Natural>, u64)> {
    Box::new(
        random_triples(
            EXAMPLE_SEED,
            &|seed| {
                striped_random_natural_polynomials(
                    seed,
                    config.get_or("mean_stripe_n", 32),
                    config.get_or("mean_stripe_d", 1),
                    config.get_or("mean_bits_n", 64),
                    config.get_or("mean_bits_d", 1),
                    config.get_or("mean_length_n", 4),
                    config.get_or("mean_length_d", 1),
                )
            },
            &|seed| {
                random_vecs(
                    seed,
                    &|seed_2| {
                        striped_random_naturals(
                            seed_2,
                            config.get_or("mean_stripe_n", 32),
                            config.get_or("mean_stripe_d", 1),
                            config.get_or("mean_bits_n", 64),
                            config.get_or("mean_bits_d", 1),
                        )
                    },
                    config.get_or("mean_points_n", 8),
                    config.get_or("mean_points_d", 1),
                )
            },
            &|seed| {
                geometric_random_unsigneds(
                    seed,
                    config.get_or("mean_small_n", 64),
                    config.get_or("mean_small_d", 1),
                )
            },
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

pub fn special_random_natural_polynomial_gaussian_integer_pair_gen(
    config: &GenConfig,
) -> It<(NaturalPolynomial, GaussianInteger)> {
    Box::new(random_pairs(
        EXAMPLE_SEED,
        &|seed| {
            striped_random_natural_polynomials(
                seed,
                config.get_or("mean_stripe_n", 32),
                config.get_or("mean_stripe_d", 1),
                config.get_or("mean_bits_n", 64),
                config.get_or("mean_bits_d", 1),
                config.get_or("mean_length_n", 4),
                config.get_or("mean_length_d", 1),
            )
        },
        &|seed| {
            striped_random_gaussian_integers(
                seed,
                config.get_or("mean_stripe_n", 32),
                config.get_or("mean_stripe_d", 1),
                config.get_or("mean_bits_n", 64),
                config.get_or("mean_bits_d", 1),
            )
        },
    ))
}

pub fn special_random_natural_polynomial_integer_pair_gen(
    config: &GenConfig,
) -> It<(NaturalPolynomial, Integer)> {
    Box::new(random_pairs(
        EXAMPLE_SEED,
        &|seed| {
            striped_random_natural_polynomials(
                seed,
                config.get_or("mean_stripe_n", 32),
                config.get_or("mean_stripe_d", 1),
                config.get_or("mean_bits_n", 64),
                config.get_or("mean_bits_d", 1),
                config.get_or("mean_length_n", 4),
                config.get_or("mean_length_d", 1),
            )
        },
        &|seed| {
            striped_random_integers(
                seed,
                config.get_or("mean_stripe_n", 32),
                config.get_or("mean_stripe_d", 1),
                config.get_or("mean_bits_n", 64),
                config.get_or("mean_bits_d", 1),
            )
        },
    ))
}

pub fn special_random_integer_polynomial_gen(config: &GenConfig) -> It<IntegerPolynomial> {
    Box::new(striped_random_integer_polynomials(
        EXAMPLE_SEED,
        config.get_or("mean_stripe_n", 32),
        config.get_or("mean_stripe_d", 1),
        config.get_or("mean_bits_n", 64),
        config.get_or("mean_bits_d", 1),
        config.get_or("mean_length_n", 4),
        config.get_or("mean_length_d", 1),
    ))
}
pub fn special_random_integer_polynomial_pair_gen(
    config: &GenConfig,
) -> It<(IntegerPolynomial, IntegerPolynomial)> {
    Box::new(random_pairs_from_single(
        striped_random_integer_polynomials(
            EXAMPLE_SEED,
            config.get_or("mean_stripe_n", 32),
            config.get_or("mean_stripe_d", 1),
            config.get_or("mean_bits_n", 64),
            config.get_or("mean_bits_d", 1),
            config.get_or("mean_length_n", 4),
            config.get_or("mean_length_d", 1),
        ),
    ))
}

pub fn special_random_integer_polynomial_pair_gen_var_7(
    config: &GenConfig,
) -> It<(IntegerPolynomial, IntegerPolynomial)> {
    let mut polynomials = striped_random_integer_polynomials(
        EXAMPLE_SEED.fork("polynomials"),
        config.get_or("mean_stripe_n", 32),
        config.get_or("mean_stripe_d", 1),
        config.get_or("mean_bits_n", 64),
        config.get_or("mean_bits_d", 1),
        config.get_or("mean_length_n", 4),
        config.get_or("mean_length_d", 1),
    );
    let mut factors = striped_random_integer_polynomials(
        EXAMPLE_SEED.fork("factors"),
        config.get_or("mean_stripe_n", 32),
        config.get_or("mean_stripe_d", 1),
        config.get_or("mean_bits_n", 64),
        config.get_or("mean_bits_d", 1),
        config.get_or("mean_factor_length_n", 2),
        config.get_or("mean_factor_length_d", 1),
    );
    Box::new(repeat_with(move || {
        let p = polynomials.next().unwrap();
        let q = polynomials.next().unwrap();
        let c = factors.next().unwrap();
        if c == IntegerPolynomial::ZERO {
            (p, q)
        } else {
            (p * &c, q * c)
        }
    }))
}

pub fn special_random_integer_polynomial_pair_gen_var_1(
    config: &GenConfig,
) -> It<(IntegerPolynomial, IntegerPolynomial)> {
    Box::new(random_pairs(
        EXAMPLE_SEED,
        &|seed| {
            striped_random_integer_polynomials_min_degree(
                seed,
                4,
                config.get_or("mean_stripe_n", 32),
                config.get_or("mean_stripe_d", 1),
                config.get_or("mean_bits_n", 64),
                config.get_or("mean_bits_d", 1),
                config.get_or("mean_length_n", 8),
                config.get_or("mean_length_d", 1),
            )
        },
        &|seed| {
            striped_random_integer_polynomials_min_degree(
                seed,
                2,
                config.get_or("mean_stripe_n", 32),
                config.get_or("mean_stripe_d", 1),
                config.get_or("mean_bits_n", 64),
                config.get_or("mean_bits_d", 1),
                config.get_or("mean_length_n", 4),
                config.get_or("mean_length_d", 1),
            )
        },
    ))
}

pub fn special_random_integer_polynomial_pair_gen_var_2(
    config: &GenConfig,
) -> It<(IntegerPolynomial, IntegerPolynomial)> {
    Box::new(
        random_triples(
            EXAMPLE_SEED,
            &|seed| {
                striped_random_integer_polynomials_min_degree(
                    seed,
                    4,
                    config.get_or("mean_stripe_n", 32),
                    config.get_or("mean_stripe_d", 1),
                    config.get_or("mean_bits_n", 64),
                    config.get_or("mean_bits_d", 1),
                    config.get_or("mean_length_n", 8),
                    config.get_or("mean_length_d", 1),
                )
            },
            &|seed| {
                striped_random_integers(
                    seed,
                    config.get_or("mean_stripe_n", 32),
                    config.get_or("mean_stripe_d", 1),
                    config.get_or("mean_bits_n", 64),
                    config.get_or("mean_bits_d", 1),
                )
            },
            &|seed| {
                striped_random_nonzero_integers(
                    seed,
                    config.get_or("mean_stripe_n", 32),
                    config.get_or("mean_stripe_d", 1),
                    config.get_or("mean_bits_n", 64),
                    config.get_or("mean_bits_d", 1),
                )
            },
        )
        .map(|(p, a, b)| (p, IntegerPolynomial::from_coefficients_asc(vec![a, b]))),
    )
}

pub fn special_random_integer_polynomial_pair_gen_var_3(
    config: &GenConfig,
) -> It<(IntegerPolynomial, IntegerPolynomial)> {
    Box::new(
        special_random_integer_polynomial_pair_gen(config)
            .filter(|(_, q)| *q != IntegerPolynomial::ZERO),
    )
}

pub fn special_random_integer_polynomial_pair_gen_var_4(
    config: &GenConfig,
) -> It<(IntegerPolynomial, IntegerPolynomial)> {
    Box::new(special_random_integer_polynomial_pair_gen_var_3(config).map(|(p, q)| (&p * &q, q)))
}

pub fn special_random_integer_polynomial_pair_gen_var_5(
    config: &GenConfig,
) -> It<(IntegerPolynomial, IntegerPolynomial)> {
    Box::new(
        special_random_integer_polynomial_pair_gen_var_4(config).filter(|(_, q)| {
            q.coefficients_asc().len() > 1 || q.coefficients_asc()[0].unsigned_abs_ref() != &1u32
        }),
    )
}

pub fn special_random_integer_polynomial_pair_gen_var_6(
    config: &GenConfig,
) -> It<(IntegerPolynomial, IntegerPolynomial)> {
    Box::new(
        random_triples_xxy(
            EXAMPLE_SEED,
            &|seed| {
                striped_random_integer_polynomials(
                    seed,
                    config.get_or("mean_stripe_n", 32),
                    config.get_or("mean_stripe_d", 1),
                    config.get_or("mean_bits_n", 64),
                    config.get_or("mean_bits_d", 1),
                    config.get_or("mean_length_n", 4),
                    config.get_or("mean_length_d", 1),
                )
            },
            &random_bools,
        )
        .map(|(p, q, positive)| {
            let mut ys = q.into_coefficients_asc();
            ys.push(if positive {
                Integer::ONE
            } else {
                Integer::NEGATIVE_ONE
            });
            (p, IntegerPolynomial::from_coefficients_asc(ys))
        }),
    )
}

pub fn special_random_integer_polynomial_integer_polynomial_unsigned_triple_gen_var_1(
    config: &GenConfig,
) -> It<(IntegerPolynomial, IntegerPolynomial, u64)> {
    Box::new(random_triples_xxy(
        EXAMPLE_SEED,
        &|seed| {
            striped_random_integer_polynomials(
                seed,
                config.get_or("mean_stripe_n", 32),
                config.get_or("mean_stripe_d", 1),
                config.get_or("mean_bits_n", 64),
                config.get_or("mean_bits_d", 1),
                config.get_or("mean_length_n", 4),
                config.get_or("mean_length_d", 1),
            )
        },
        &|seed| random_unsigned_inclusive_range(seed, 0, 19),
    ))
}

// Triples `(p, q, len)` where `q` has constant coefficient 0 and `len` is at most 19.
pub fn special_random_integer_polynomial_integer_polynomial_unsigned_triple_gen_var_2(
    config: &GenConfig,
) -> It<(IntegerPolynomial, IntegerPolynomial, u64)> {
    Box::new(
        random_triples_xxy(
            EXAMPLE_SEED,
            &|seed| {
                striped_random_integer_polynomials(
                    seed,
                    config.get_or("mean_stripe_n", 32),
                    config.get_or("mean_stripe_d", 1),
                    config.get_or("mean_bits_n", 64),
                    config.get_or("mean_bits_d", 1),
                    config.get_or("mean_length_n", 4),
                    config.get_or("mean_length_d", 1),
                )
            },
            &|seed| random_unsigned_inclusive_range(seed, 0, 19),
        )
        .map(|(p, q, len)| (p, q.mul_power_of_x(1), len)),
    )
}

// Triples `(p, q, len)` where `q` has constant coefficient 0 and `len` is at most 1000.
pub fn special_random_integer_polynomial_integer_polynomial_unsigned_triple_gen_var_3(
    config: &GenConfig,
) -> It<(IntegerPolynomial, IntegerPolynomial, u64)> {
    Box::new(
        random_triples_xxy(
            EXAMPLE_SEED,
            &|seed| {
                striped_random_integer_polynomials(
                    seed,
                    config.get_or("mean_stripe_n", 32),
                    config.get_or("mean_stripe_d", 1),
                    config.get_or("mean_bits_n", 64),
                    config.get_or("mean_bits_d", 1),
                    config.get_or("mean_length_n", 4),
                    config.get_or("mean_length_d", 1),
                )
            },
            &|seed| random_unsigned_inclusive_range(seed, 0, 1000),
        )
        .map(|(p, q, len)| (p, q.mul_power_of_x(1), len)),
    )
}

// Triples `(r * q, q, len)` where the constant coefficient of `q` is nonzero and `len` is at most
// 19.
pub fn special_random_integer_polynomial_integer_polynomial_unsigned_triple_gen_var_4(
    config: &GenConfig,
) -> It<(IntegerPolynomial, IntegerPolynomial, u64)> {
    Box::new(
        random_triples_xxy(
            EXAMPLE_SEED,
            &|seed| {
                striped_random_integer_polynomials(
                    seed,
                    config.get_or("mean_stripe_n", 32),
                    config.get_or("mean_stripe_d", 1),
                    config.get_or("mean_bits_n", 64),
                    config.get_or("mean_bits_d", 1),
                    config.get_or("mean_length_n", 4),
                    config.get_or("mean_length_d", 1),
                )
            },
            &|seed| random_unsigned_inclusive_range(seed, 0, 19),
        )
        .filter(|(_, q, _)| q.coefficients_asc().first().is_some_and(|c| *c != 0u32))
        .map(|(r, q, len)| (r * &q, q, len)),
    )
}

// Triples `(p, q, len)` where the constant coefficient of `q` is 1 or -1 and `len` is at most 19.
pub fn special_random_integer_polynomial_integer_polynomial_unsigned_triple_gen_var_5(
    config: &GenConfig,
) -> It<(IntegerPolynomial, IntegerPolynomial, u64)> {
    Box::new(
        random_quadruples_xxyz(
            EXAMPLE_SEED,
            &|seed| {
                striped_random_integer_polynomials(
                    seed,
                    config.get_or("mean_stripe_n", 32),
                    config.get_or("mean_stripe_d", 1),
                    config.get_or("mean_bits_n", 64),
                    config.get_or("mean_bits_d", 1),
                    config.get_or("mean_length_n", 4),
                    config.get_or("mean_length_d", 1),
                )
            },
            &random_bools,
            &|seed| random_unsigned_inclusive_range(seed, 0, 19),
        )
        .map(|(p, q, positive, len)| (p, unit_constant_polynomial(q, positive), len)),
    )
}

// Quadruples `(p, q, low, high)` where `low <= high <= 19`.
pub fn special_random_integer_polynomial_integer_polynomial_unsigned_unsigned_quadruple_gen_var_1(
    config: &GenConfig,
) -> It<(IntegerPolynomial, IntegerPolynomial, u64, u64)> {
    Box::new(
        random_triples_xxy(
            EXAMPLE_SEED,
            &|seed| {
                striped_random_integer_polynomials(
                    seed,
                    config.get_or("mean_stripe_n", 32),
                    config.get_or("mean_stripe_d", 1),
                    config.get_or("mean_bits_n", 64),
                    config.get_or("mean_bits_d", 1),
                    config.get_or("mean_length_n", 4),
                    config.get_or("mean_length_d", 1),
                )
            },
            &|seed| {
                random_pairs_from_single(random_unsigned_inclusive_range(seed, 0, 19))
                    .filter(|&(low, high)| low <= high)
            },
        )
        .map(|(p, q, (low, high))| (p, q, low, high)),
    )
}

pub fn special_random_integer_polynomial_triple_gen(
    config: &GenConfig,
) -> It<(IntegerPolynomial, IntegerPolynomial, IntegerPolynomial)> {
    Box::new(random_triples_from_single(
        striped_random_integer_polynomials(
            EXAMPLE_SEED,
            config.get_or("mean_stripe_n", 32),
            config.get_or("mean_stripe_d", 1),
            config.get_or("mean_bits_n", 64),
            config.get_or("mean_bits_d", 1),
            config.get_or("mean_length_n", 4),
            config.get_or("mean_length_d", 1),
        ),
    ))
}

pub fn special_random_integer_polynomial_unsigned_pair_gen<T: PrimitiveUnsigned>(
    config: &GenConfig,
) -> It<(IntegerPolynomial, T)> {
    Box::new(random_pairs(
        EXAMPLE_SEED,
        &|seed| {
            striped_random_integer_polynomials(
                seed,
                config.get_or("mean_stripe_n", 32),
                config.get_or("mean_stripe_d", 1),
                config.get_or("mean_bits_n", 64),
                config.get_or("mean_bits_d", 1),
                config.get_or("mean_length_n", 4),
                config.get_or("mean_length_d", 1),
            )
        },
        &|seed| {
            striped_random_unsigneds(
                seed,
                config.get_or("mean_unsigned_stripe_n", T::WIDTH >> 1),
                config.get_or("mean_unsigned_stripe_d", 1),
            )
        },
    ))
}

pub fn special_random_integer_polynomial_signed_pair_gen<T: PrimitiveSigned>(
    config: &GenConfig,
) -> It<(IntegerPolynomial, T)> {
    Box::new(random_pairs(
        EXAMPLE_SEED,
        &|seed| {
            striped_random_integer_polynomials(
                seed,
                config.get_or("mean_stripe_n", 32),
                config.get_or("mean_stripe_d", 1),
                config.get_or("mean_bits_n", 64),
                config.get_or("mean_bits_d", 1),
                config.get_or("mean_length_n", 4),
                config.get_or("mean_length_d", 1),
            )
        },
        &|seed| {
            striped_random_signeds(
                seed,
                config.get_or("mean_signed_stripe_n", T::WIDTH >> 1),
                config.get_or("mean_signed_stripe_d", 1),
            )
        },
    ))
}

pub fn special_random_integer_polynomial_gaussian_integer_pair_gen(
    config: &GenConfig,
) -> It<(IntegerPolynomial, GaussianInteger)> {
    Box::new(random_pairs(
        EXAMPLE_SEED,
        &|seed| {
            striped_random_integer_polynomials(
                seed,
                config.get_or("mean_stripe_n", 32),
                config.get_or("mean_stripe_d", 1),
                config.get_or("mean_bits_n", 64),
                config.get_or("mean_bits_d", 1),
                config.get_or("mean_length_n", 4),
                config.get_or("mean_length_d", 1),
            )
        },
        &|seed| {
            striped_random_gaussian_integers(
                seed,
                config.get_or("mean_stripe_n", 32),
                config.get_or("mean_stripe_d", 1),
                config.get_or("mean_bits_n", 64),
                config.get_or("mean_bits_d", 1),
            )
        },
    ))
}

pub fn special_random_integer_polynomial_integer_pair_gen(
    config: &GenConfig,
) -> It<(IntegerPolynomial, Integer)> {
    Box::new(random_pairs(
        EXAMPLE_SEED,
        &|seed| {
            striped_random_integer_polynomials(
                seed,
                config.get_or("mean_stripe_n", 32),
                config.get_or("mean_stripe_d", 1),
                config.get_or("mean_bits_n", 64),
                config.get_or("mean_bits_d", 1),
                config.get_or("mean_length_n", 4),
                config.get_or("mean_length_d", 1),
            )
        },
        &|seed| {
            striped_random_integers(
                seed,
                config.get_or("mean_stripe_n", 32),
                config.get_or("mean_stripe_d", 1),
                config.get_or("mean_bits_n", 64),
                config.get_or("mean_bits_d", 1),
            )
        },
    ))
}

pub fn special_random_integer_polynomial_integer_integer_triple_gen(
    config: &GenConfig,
) -> It<(IntegerPolynomial, Integer, Integer)> {
    Box::new(random_triples_xyy(
        EXAMPLE_SEED,
        &|seed| {
            striped_random_integer_polynomials(
                seed,
                config.get_or("mean_stripe_n", 32),
                config.get_or("mean_stripe_d", 1),
                config.get_or("mean_bits_n", 64),
                config.get_or("mean_bits_d", 1),
                config.get_or("mean_length_n", 4),
                config.get_or("mean_length_d", 1),
            )
        },
        &|seed| {
            striped_random_integers(
                seed,
                config.get_or("mean_stripe_n", 32),
                config.get_or("mean_stripe_d", 1),
                config.get_or("mean_bits_n", 64),
                config.get_or("mean_bits_d", 1),
            )
        },
    ))
}

pub fn special_random_integer_polynomial_integer_vec_pair_gen(
    config: &GenConfig,
) -> It<(IntegerPolynomial, Vec<Integer>)> {
    Box::new(random_pairs(
        EXAMPLE_SEED,
        &|seed| {
            striped_random_integer_polynomials(
                seed,
                config.get_or("mean_stripe_n", 32),
                config.get_or("mean_stripe_d", 1),
                config.get_or("mean_bits_n", 64),
                config.get_or("mean_bits_d", 1),
                config.get_or("mean_length_n", 4),
                config.get_or("mean_length_d", 1),
            )
        },
        &|seed| {
            random_vecs(
                seed,
                &|seed_2| {
                    striped_random_integers(
                        seed_2,
                        config.get_or("mean_stripe_n", 32),
                        config.get_or("mean_stripe_d", 1),
                        config.get_or("mean_bits_n", 64),
                        config.get_or("mean_bits_d", 1),
                    )
                },
                config.get_or("mean_points_n", 8),
                config.get_or("mean_points_d", 1),
            )
        },
    ))
}

pub fn special_random_integer_polynomial_integer_pair_gen_var_1(
    config: &GenConfig,
) -> It<(IntegerPolynomial, Integer)> {
    Box::new(random_pairs(
        EXAMPLE_SEED,
        &|seed| {
            striped_random_integer_polynomials(
                seed,
                config.get_or("mean_stripe_n", 32),
                config.get_or("mean_stripe_d", 1),
                config.get_or("mean_bits_n", 64),
                config.get_or("mean_bits_d", 1),
                config.get_or("mean_length_n", 4),
                config.get_or("mean_length_d", 1),
            )
        },
        &|seed| {
            striped_random_nonzero_integers(
                seed,
                config.get_or("mean_stripe_n", 32),
                config.get_or("mean_stripe_d", 1),
                config.get_or("mean_bits_n", 64),
                config.get_or("mean_bits_d", 1),
            )
        },
    ))
}

pub fn special_random_integer_polynomial_integer_pair_gen_var_2(
    config: &GenConfig,
) -> It<(IntegerPolynomial, Integer)> {
    Box::new(random_pairs(
        EXAMPLE_SEED,
        &|seed| {
            striped_random_integer_polynomials_min_degree(
                seed,
                50,
                config.get_or("mean_stripe_n", 32),
                config.get_or("mean_stripe_d", 1),
                config.get_or("mean_bits_n", 64),
                config.get_or("mean_bits_d", 1),
                config.get_or("mean_length_n", 64),
                config.get_or("mean_length_d", 1),
            )
        },
        &|seed| {
            striped_random_integers(
                seed,
                config.get_or("mean_stripe_n", 32),
                config.get_or("mean_stripe_d", 1),
                config.get_or("mean_bits_n", 64),
                config.get_or("mean_bits_d", 1),
            )
        },
    ))
}

pub fn special_random_integer_polynomial_integer_pair_gen_var_3(
    config: &GenConfig,
) -> It<(IntegerPolynomial, Integer)> {
    Box::new(
        special_random_integer_polynomial_integer_pair_gen_var_1(config).map(|(p, c)| {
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

pub fn special_random_integer_polynomial_integer_pair_gen_var_4(
    config: &GenConfig,
) -> It<(IntegerPolynomial, Integer)> {
    Box::new(random_pairs(
        EXAMPLE_SEED,
        &|seed| {
            striped_random_integer_polynomials(
                seed,
                config.get_or("mean_stripe_n", 32),
                config.get_or("mean_stripe_d", 1),
                config.get_or("mean_bits_n", 64),
                config.get_or("mean_bits_d", 1),
                config.get_or("mean_length_n", 32),
                config.get_or("mean_length_d", 1),
            )
        },
        &|seed| uniform_random_integer_inclusive_range(seed, Integer::from(-3), Integer::from(3)),
    ))
}

pub fn special_random_integer_polynomial_natural_pair_gen(
    config: &GenConfig,
) -> It<(IntegerPolynomial, Natural)> {
    Box::new(random_pairs(
        EXAMPLE_SEED,
        &|seed| {
            striped_random_integer_polynomials(
                seed,
                config.get_or("mean_stripe_n", 32),
                config.get_or("mean_stripe_d", 1),
                config.get_or("mean_bits_n", 64),
                config.get_or("mean_bits_d", 1),
                config.get_or("mean_length_n", 4),
                config.get_or("mean_length_d", 1),
            )
        },
        &|seed| {
            striped_random_naturals(
                seed,
                config.get_or("mean_stripe_n", 32),
                config.get_or("mean_stripe_d", 1),
                config.get_or("mean_bits_n", 64),
                config.get_or("mean_bits_d", 1),
            )
        },
    ))
}

pub fn special_random_integer_polynomial_natural_pair_gen_var_1(
    config: &GenConfig,
) -> It<(IntegerPolynomial, Natural)> {
    Box::new(random_pairs(
        EXAMPLE_SEED,
        &|seed| {
            striped_random_integer_polynomials(
                seed,
                config.get_or("mean_stripe_n", 32),
                config.get_or("mean_stripe_d", 1),
                config.get_or("mean_bits_n", 64),
                config.get_or("mean_bits_d", 1),
                config.get_or("mean_length_n", 4),
                config.get_or("mean_length_d", 1),
            )
        },
        &|seed| {
            striped_random_positive_naturals(
                seed,
                config.get_or("mean_stripe_n", 32),
                config.get_or("mean_stripe_d", 1),
                config.get_or("mean_bits_n", 64),
                config.get_or("mean_bits_d", 1),
            )
        },
    ))
}

pub fn special_random_integer_polynomial_natural_polynomial_pair_gen(
    config: &GenConfig,
) -> It<(IntegerPolynomial, NaturalPolynomial)> {
    Box::new(random_pairs(
        EXAMPLE_SEED,
        &|seed| {
            striped_random_integer_polynomials(
                seed,
                config.get_or("mean_stripe_n", 32),
                config.get_or("mean_stripe_d", 1),
                config.get_or("mean_bits_n", 64),
                config.get_or("mean_bits_d", 1),
                config.get_or("mean_length_n", 4),
                config.get_or("mean_length_d", 1),
            )
        },
        &|seed| {
            striped_random_natural_polynomials(
                seed,
                config.get_or("mean_stripe_n", 32),
                config.get_or("mean_stripe_d", 1),
                config.get_or("mean_bits_n", 64),
                config.get_or("mean_bits_d", 1),
                config.get_or("mean_length_n", 4),
                config.get_or("mean_length_d", 1),
            )
        },
    ))
}

pub fn special_random_integer_polynomial_natural_polynomial_unsigned_triple_gen_var_1(
    config: &GenConfig,
) -> It<(IntegerPolynomial, NaturalPolynomial, u64)> {
    Box::new(random_triples(
        EXAMPLE_SEED,
        &|seed| {
            striped_random_integer_polynomials(
                seed,
                config.get_or("mean_stripe_n", 32),
                config.get_or("mean_stripe_d", 1),
                config.get_or("mean_bits_n", 64),
                config.get_or("mean_bits_d", 1),
                config.get_or("mean_length_n", 4),
                config.get_or("mean_length_d", 1),
            )
        },
        &|seed| {
            striped_random_natural_polynomials(
                seed,
                config.get_or("mean_stripe_n", 32),
                config.get_or("mean_stripe_d", 1),
                config.get_or("mean_bits_n", 64),
                config.get_or("mean_bits_d", 1),
                config.get_or("mean_length_n", 4),
                config.get_or("mean_length_d", 1),
            )
        },
        &|seed| random_unsigned_inclusive_range(seed, 0, 19),
    ))
}

pub fn special_random_integer_polynomial_unsigned_polynomial_pair_gen<T: PrimitiveUnsigned>(
    config: &GenConfig,
) -> It<(IntegerPolynomial, UnsignedPolynomial<T>)> {
    Box::new(random_pairs(
        EXAMPLE_SEED,
        &|seed| {
            striped_random_integer_polynomials(
                seed,
                config.get_or("mean_stripe_n", 32),
                config.get_or("mean_stripe_d", 1),
                config.get_or("mean_bits_n", 64),
                config.get_or("mean_bits_d", 1),
                config.get_or("mean_length_n", 4),
                config.get_or("mean_length_d", 1),
            )
        },
        &|seed| {
            striped_random_unsigned_polynomials(
                seed,
                config.get_or("mean_unsigned_stripe_n", T::WIDTH >> 1),
                config.get_or("mean_unsigned_stripe_d", 1),
                config.get_or("mean_length_n", 4),
                config.get_or("mean_length_d", 1),
            )
        },
    ))
}

pub fn special_random_integer_polynomial_unsigned_polynomial_unsigned_triple_gen_var_1<
    T: PrimitiveUnsigned,
>(
    config: &GenConfig,
) -> It<(IntegerPolynomial, UnsignedPolynomial<T>, u64)> {
    Box::new(random_triples(
        EXAMPLE_SEED,
        &|seed| {
            striped_random_integer_polynomials(
                seed,
                config.get_or("mean_stripe_n", 32),
                config.get_or("mean_stripe_d", 1),
                config.get_or("mean_bits_n", 64),
                config.get_or("mean_bits_d", 1),
                config.get_or("mean_length_n", 4),
                config.get_or("mean_length_d", 1),
            )
        },
        &|seed| {
            striped_random_unsigned_polynomials(
                seed,
                config.get_or("mean_unsigned_stripe_n", T::WIDTH >> 1),
                config.get_or("mean_unsigned_stripe_d", 1),
                config.get_or("mean_length_n", 4),
                config.get_or("mean_length_d", 1),
            )
        },
        &|seed| random_unsigned_inclusive_range(seed, 0, 19),
    ))
}

pub fn special_random_gaussian_integer_gen(config: &GenConfig) -> It<GaussianInteger> {
    Box::new(striped_random_gaussian_integers(
        EXAMPLE_SEED,
        config.get_or("mean_stripe_n", 32),
        config.get_or("mean_stripe_d", 1),
        config.get_or("mean_bits_n", 64),
        config.get_or("mean_bits_d", 1),
    ))
}

pub fn special_random_gaussian_integer_pair_gen(
    config: &GenConfig,
) -> It<(GaussianInteger, GaussianInteger)> {
    Box::new(random_pairs_from_single(striped_random_gaussian_integers(
        EXAMPLE_SEED,
        config.get_or("mean_stripe_n", 32),
        config.get_or("mean_stripe_d", 1),
        config.get_or("mean_bits_n", 64),
        config.get_or("mean_bits_d", 1),
    )))
}

pub fn special_random_gaussian_integer_pair_gen_var_1(
    config: &GenConfig,
) -> It<(GaussianInteger, GaussianInteger)> {
    Box::new(
        random_pairs(
            EXAMPLE_SEED,
            &|seed| {
                striped_random_gaussian_integers(
                    seed,
                    config.get_or("mean_stripe_n", 32),
                    config.get_or("mean_stripe_d", 1),
                    config.get_or("mean_bits_n", 64),
                    config.get_or("mean_bits_d", 1),
                )
            },
            &|seed| {
                striped_random_gaussian_integers(
                    seed,
                    config.get_or("mean_stripe_n", 32),
                    config.get_or("mean_stripe_d", 1),
                    config.get_or("mean_bits_n", 64),
                    config.get_or("mean_bits_d", 1),
                )
                .filter(|x| x.real != 0u32 || x.imaginary != 0u32)
            },
        )
        .map(|(x, y)| (x * &y, y)),
    )
}

// The quotient is small (`mean_small_n` bits) and the divisor is large (`mean_bits_n` bits).
pub fn special_random_gaussian_integer_pair_gen_var_2(
    config: &GenConfig,
) -> It<(GaussianInteger, GaussianInteger)> {
    Box::new(
        random_pairs(
            EXAMPLE_SEED,
            &|seed| {
                striped_random_gaussian_integers(
                    seed,
                    config.get_or("mean_stripe_n", 32),
                    config.get_or("mean_stripe_d", 1),
                    config.get_or("mean_small_n", 8),
                    config.get_or("mean_small_d", 1),
                )
            },
            &|seed| {
                striped_random_gaussian_integers(
                    seed,
                    config.get_or("mean_stripe_n", 32),
                    config.get_or("mean_stripe_d", 1),
                    config.get_or("mean_bits_n", 64),
                    config.get_or("mean_bits_d", 1),
                )
                .filter(|x| x.real != 0u32 || x.imaginary != 0u32)
            },
        )
        .map(|(x, y)| (x * &y, y)),
    )
}

pub fn special_random_gaussian_integer_pair_gen_var_3(
    config: &GenConfig,
) -> It<(GaussianInteger, GaussianInteger)> {
    Box::new(random_pairs(
        EXAMPLE_SEED,
        &|seed| {
            striped_random_gaussian_integers(
                seed,
                config.get_or("mean_stripe_n", 32),
                config.get_or("mean_stripe_d", 1),
                config.get_or("mean_bits_n", 64),
                config.get_or("mean_bits_d", 1),
            )
        },
        &|seed| {
            striped_random_gaussian_integers(
                seed,
                config.get_or("mean_stripe_n", 32),
                config.get_or("mean_stripe_d", 1),
                config.get_or("mean_bits_n", 64),
                config.get_or("mean_bits_d", 1),
            )
            .filter(|x| x.real != 0u32 || x.imaginary != 0u32)
        },
    ))
}

pub fn special_random_gaussian_integer_triple_gen(
    config: &GenConfig,
) -> It<(GaussianInteger, GaussianInteger, GaussianInteger)> {
    Box::new(random_triples_from_single(
        striped_random_gaussian_integers(
            EXAMPLE_SEED,
            config.get_or("mean_stripe_n", 32),
            config.get_or("mean_stripe_d", 1),
            config.get_or("mean_bits_n", 64),
            config.get_or("mean_bits_d", 1),
        ),
    ))
}

pub fn special_random_gaussian_integer_quadruple_gen(
    config: &GenConfig,
) -> It<(
    GaussianInteger,
    GaussianInteger,
    GaussianInteger,
    GaussianInteger,
)> {
    Box::new(random_quadruples_from_single(
        striped_random_gaussian_integers(
            EXAMPLE_SEED,
            config.get_or("mean_stripe_n", 32),
            config.get_or("mean_stripe_d", 1),
            config.get_or("mean_bits_n", 64),
            config.get_or("mean_bits_d", 1),
        ),
    ))
}

// Purely real `GaussianInteger`s.
pub fn special_random_gaussian_integer_gen_var_1(config: &GenConfig) -> It<GaussianInteger> {
    Box::new(striped_random_real_gaussian_integers(
        EXAMPLE_SEED,
        config.get_or("mean_stripe_n", 32),
        config.get_or("mean_stripe_d", 1),
        config.get_or("mean_bits_n", 64),
        config.get_or("mean_bits_d", 1),
    ))
}

// Purely imaginary `GaussianInteger`s.
pub fn special_random_gaussian_integer_gen_var_2(config: &GenConfig) -> It<GaussianInteger> {
    Box::new(striped_random_imaginary_gaussian_integers(
        EXAMPLE_SEED,
        config.get_or("mean_stripe_n", 32),
        config.get_or("mean_stripe_d", 1),
        config.get_or("mean_bits_n", 64),
        config.get_or("mean_bits_d", 1),
    ))
}

pub fn special_random_gaussian_integer_gen_var_3(config: &GenConfig) -> It<GaussianInteger> {
    Box::new(
        striped_random_gaussian_integers(
            EXAMPLE_SEED,
            config.get_or("mean_stripe_n", 32),
            config.get_or("mean_stripe_d", 1),
            config.get_or("mean_bits_n", 64),
            config.get_or("mean_bits_d", 1),
        )
        .filter(|x| x.real != 0u32 || x.imaginary != 0u32),
    )
}

pub fn special_random_gaussian_integer_gen_var_4(config: &GenConfig) -> It<GaussianInteger> {
    Box::new(
        striped_random_gaussian_integers(
            EXAMPLE_SEED,
            config.get_or("mean_stripe_n", 32),
            config.get_or("mean_stripe_d", 1),
            config.get_or("mean_bits_n", 64),
            config.get_or("mean_bits_d", 1),
        )
        .map(Square::square),
    )
}

// -- (GaussianInteger, Integer) --

pub fn special_random_gaussian_integer_integer_pair_gen(
    config: &GenConfig,
) -> It<(GaussianInteger, Integer)> {
    Box::new(random_pairs(
        EXAMPLE_SEED,
        &|seed| {
            striped_random_gaussian_integers(
                seed,
                config.get_or("mean_stripe_n", 32),
                config.get_or("mean_stripe_d", 1),
                config.get_or("mean_bits_n", 64),
                config.get_or("mean_bits_d", 1),
            )
        },
        &|seed| {
            striped_random_integers(
                seed,
                config.get_or("mean_stripe_n", 32),
                config.get_or("mean_stripe_d", 1),
                config.get_or("mean_bits_n", 64),
                config.get_or("mean_bits_d", 1),
            )
        },
    ))
}

// -- (GaussianInteger, Natural) --

pub fn special_random_gaussian_integer_natural_pair_gen(
    config: &GenConfig,
) -> It<(GaussianInteger, Natural)> {
    Box::new(random_pairs(
        EXAMPLE_SEED,
        &|seed| {
            striped_random_gaussian_integers(
                seed,
                config.get_or("mean_stripe_n", 32),
                config.get_or("mean_stripe_d", 1),
                config.get_or("mean_bits_n", 64),
                config.get_or("mean_bits_d", 1),
            )
        },
        &|seed| {
            striped_random_naturals(
                seed,
                config.get_or("mean_stripe_n", 32),
                config.get_or("mean_stripe_d", 1),
                config.get_or("mean_bits_n", 64),
                config.get_or("mean_bits_d", 1),
            )
        },
    ))
}

pub fn special_random_gaussian_integer_natural_pair_gen_var_1(
    config: &GenConfig,
) -> It<(GaussianInteger, Natural)> {
    Box::new(random_pairs(
        EXAMPLE_SEED,
        &|seed| {
            striped_random_gaussian_integers(
                seed,
                config.get_or("mean_stripe_n", 32),
                config.get_or("mean_stripe_d", 1),
                config.get_or("mean_bits_n", 64),
                config.get_or("mean_bits_d", 1),
            )
        },
        &|seed| {
            striped_random_positive_naturals(
                seed,
                config.get_or("mean_stripe_n", 32),
                config.get_or("mean_stripe_d", 1),
                config.get_or("mean_bits_n", 64),
                config.get_or("mean_bits_d", 1),
            )
        },
    ))
}

// -- (GaussianInteger, PrimitiveFloat) --

pub fn special_random_gaussian_integer_primitive_float_pair_gen<T: PrimitiveFloat>(
    config: &GenConfig,
) -> It<(GaussianInteger, T)> {
    Box::new(random_pairs(
        EXAMPLE_SEED,
        &|seed| {
            striped_random_gaussian_integers(
                seed,
                config.get_or("mean_stripe_n", 32),
                config.get_or("mean_stripe_d", 1),
                config.get_or("mean_bits_n", 64),
                config.get_or("mean_bits_d", 1),
            )
        },
        &random_primitive_floats,
    ))
}

// -- (GaussianInteger, PrimitiveUnsigned) (small shift amounts) --

pub fn special_random_gaussian_integer_unsigned_pair_gen_var_1<T: PrimitiveUnsigned>(
    config: &GenConfig,
) -> It<(GaussianInteger, T)> {
    Box::new(random_pairs(
        EXAMPLE_SEED,
        &|seed| {
            striped_random_gaussian_integers(
                seed,
                config.get_or("mean_stripe_n", 32),
                config.get_or("mean_stripe_d", 1),
                config.get_or("mean_bits_n", 64),
                config.get_or("mean_bits_d", 1),
            )
        },
        &|seed| {
            geometric_random_unsigneds(
                seed,
                config.get_or("mean_small_n", 64),
                config.get_or("mean_small_d", 1),
            )
        },
    ))
}

pub fn special_random_gaussian_integer_unsigned_pair_gen_var_2<T: PrimitiveUnsigned>(
    config: &GenConfig,
) -> It<(GaussianInteger, T)> {
    Box::new(random_pairs(
        EXAMPLE_SEED,
        &|seed| {
            striped_random_gaussian_integers(
                seed,
                config.get_or("mean_stripe_n", 32),
                config.get_or("mean_stripe_d", 1),
                config.get_or("mean_bits_n", 64),
                config.get_or("mean_bits_d", 1),
            )
        },
        &|seed| {
            geometric_random_positive_unsigneds(
                seed,
                config.get_or("mean_small_n", 64),
                config.get_or("mean_small_d", 1),
            )
        },
    ))
}

// -- (GaussianInteger, PrimitiveSigned) --

pub fn special_random_gaussian_integer_signed_pair_gen<T: PrimitiveSigned>(
    config: &GenConfig,
) -> It<(GaussianInteger, T)> {
    Box::new(random_pairs(
        EXAMPLE_SEED,
        &|seed| {
            striped_random_gaussian_integers(
                seed,
                config.get_or("mean_stripe_n", 32),
                config.get_or("mean_stripe_d", 1),
                config.get_or("mean_bits_n", 64),
                config.get_or("mean_bits_d", 1),
            )
        },
        &|seed| {
            striped_random_signeds(
                seed,
                config.get_or("mean_stripe_n", 32),
                config.get_or("mean_stripe_d", 1),
            )
        },
    ))
}

// -- (GaussianInteger, PrimitiveUnsigned) --

pub fn special_random_gaussian_integer_unsigned_pair_gen<T: PrimitiveUnsigned>(
    config: &GenConfig,
) -> It<(GaussianInteger, T)> {
    Box::new(random_pairs(
        EXAMPLE_SEED,
        &|seed| {
            striped_random_gaussian_integers(
                seed,
                config.get_or("mean_stripe_n", 32),
                config.get_or("mean_stripe_d", 1),
                config.get_or("mean_bits_n", 64),
                config.get_or("mean_bits_d", 1),
            )
        },
        &|seed| {
            striped_random_unsigneds(
                seed,
                config.get_or("mean_stripe_n", 32),
                config.get_or("mean_stripe_d", 1),
            )
        },
    ))
}

// -- Integer --

pub fn special_random_integer_gen(config: &GenConfig) -> It<Integer> {
    Box::new(striped_random_integers(
        EXAMPLE_SEED,
        config.get_or("mean_stripe_n", 32),
        config.get_or("mean_stripe_d", 1),
        config.get_or("mean_bits_n", 64),
        config.get_or("mean_bits_d", 1),
    ))
}

pub fn special_random_integer_gen_var_1<T: PrimitiveFloat>(config: &GenConfig) -> It<Integer> {
    Box::new(with_special_value(
        EXAMPLE_SEED,
        Integer::ZERO,
        1,
        100,
        &|seed| {
            random_pairs(
                seed,
                &|seed_2| {
                    special_random_positive_float_naturals::<T>(
                        seed_2,
                        0,
                        config.get_or("exponent_mean_n", 8),
                        config.get_or("exponent_mean_d", 1),
                        config.get_or("mean_stripe_n", 16),
                        config.get_or("mean_stripe_d", 1),
                    )
                },
                &random_bools,
            )
            .map(|(n, b)| Integer::from_sign_and_abs(b, n))
        },
    ))
}

pub fn special_random_integer_gen_var_2<T: for<'a> ExactFrom<&'a Natural> + PrimitiveFloat>(
    config: &GenConfig,
) -> It<Integer>
where
    Natural: ExactFrom<T>,
{
    Box::new(
        random_pairs(
            EXAMPLE_SEED,
            &|seed| {
                special_random_positive_float_naturals::<T>(
                    seed,
                    1,
                    config.get_or("exponent_mean_n", 8),
                    config.get_or("exponent_mean_d", 1),
                    config.get_or("mean_stripe_n", 16),
                    config.get_or("mean_stripe_d", 1),
                )
                .filter_map(|a| {
                    let b = Natural::exact_from(T::exact_from(&a).next_higher());
                    let diff = b - &a;
                    if diff.even() {
                        // This happens almost always
                        Some(a + (diff >> 1u32))
                    } else {
                        None
                    }
                })
            },
            &random_bools,
        )
        .map(|(n, b)| Integer::from_sign_and_abs(b, n)),
    )
}

pub fn special_random_integer_gen_var_3(config: &GenConfig) -> It<Integer> {
    Box::new(striped_random_natural_integers(
        EXAMPLE_SEED,
        config.get_or("mean_stripe_n", 32),
        config.get_or("mean_stripe_d", 1),
        config.get_or("mean_bits_n", 64),
        config.get_or("mean_bits_d", 1),
    ))
}

pub fn special_random_integer_gen_var_4<T: PrimitiveUnsigned>(config: &GenConfig) -> It<Integer>
where
    Integer: From<T>,
{
    Box::new(
        striped_random_unsigneds(
            EXAMPLE_SEED,
            config.get_or("mean_stripe_n", T::WIDTH >> 1),
            config.get_or("mean_stripe_d", 1),
        )
        .map(Integer::from),
    )
}

pub fn special_random_integer_gen_var_5<T: PrimitiveSigned>(config: &GenConfig) -> It<Integer>
where
    Integer: From<T>,
{
    Box::new(
        striped_random_signeds(
            EXAMPLE_SEED,
            config.get_or("mean_stripe_n", T::WIDTH >> 1),
            config.get_or("mean_stripe_d", 1),
        )
        .map(Integer::from),
    )
}

pub fn special_random_integer_gen_var_6(config: &GenConfig) -> It<Integer> {
    Box::new(striped_random_negative_integers(
        EXAMPLE_SEED,
        config.get_or("mean_stripe_n", 32),
        config.get_or("mean_stripe_d", 1),
        config.get_or("mean_bits_n", 64),
        config.get_or("mean_bits_d", 1),
    ))
}

pub fn special_random_integer_gen_var_7(config: &GenConfig) -> It<Integer> {
    Box::new(striped_random_nonzero_integers(
        EXAMPLE_SEED,
        config.get_or("mean_stripe_n", 32),
        config.get_or("mean_stripe_d", 1),
        config.get_or("mean_bits_n", 64),
        config.get_or("mean_bits_d", 1),
    ))
}

#[allow(clippy::type_repetition_in_bounds)]
pub fn special_random_integer_gen_var_8<T: PrimitiveFloat>(config: &GenConfig) -> It<Integer>
where
    for<'a> T: ConvertibleFrom<&'a Natural>,
{
    Box::new(
        random_pairs(
            EXAMPLE_SEED,
            &|seed| {
                striped_random_natural_range_to_infinity(
                    seed,
                    Natural::power_of_2(T::MANTISSA_WIDTH + 1) | Natural::ONE,
                    config.get_or("mean_stripe_n", 32),
                    config.get_or("mean_stripe_d", 1),
                    config.get_or("mean_bits_n", Limb::WIDTH << 1),
                    config.get_or("mean_bits_d", 1),
                )
                .filter(|n| !T::convertible_from(n))
            },
            &random_bools,
        )
        .map(|(n, b)| Integer::from_sign_and_abs(b, n)),
    )
}

pub fn special_random_integer_gen_var_9(config: &GenConfig) -> It<Integer> {
    Box::new(
        striped_random_natural_integers(
            EXAMPLE_SEED,
            config.get_or("mean_stripe_n", 32),
            config.get_or("mean_stripe_d", 1),
            config.get_or("mean_bits_n", 64),
            config.get_or("mean_bits_d", 1),
        )
        .map(|n| (n << 1u32) | Integer::ONE),
    )
}

// -- (Integer, Integer) --

pub fn special_random_integer_pair_gen(config: &GenConfig) -> It<(Integer, Integer)> {
    Box::new(random_pairs_from_single(striped_random_integers(
        EXAMPLE_SEED,
        config.get_or("mean_stripe_n", 32),
        config.get_or("mean_stripe_d", 1),
        config.get_or("mean_bits_n", 64),
        config.get_or("mean_bits_d", 1),
    )))
}

pub fn special_random_integer_pair_gen_var_1(config: &GenConfig) -> It<(Integer, Integer)> {
    Box::new(random_pairs(
        EXAMPLE_SEED,
        &|seed| {
            striped_random_integers(
                seed,
                config.get_or("mean_stripe_n", 32),
                config.get_or("mean_stripe_d", 1),
                config.get_or("mean_bits_n", 64),
                config.get_or("mean_bits_d", 1),
            )
        },
        &|seed| {
            striped_random_nonzero_integers(
                seed,
                config.get_or("mean_stripe_n", 32),
                config.get_or("mean_stripe_d", 1),
                config.get_or("mean_bits_n", 64),
                config.get_or("mean_bits_d", 1),
            )
        },
    ))
}

pub fn special_random_integer_pair_gen_var_2(config: &GenConfig) -> It<(Integer, Integer)> {
    Box::new(
        random_pairs(
            EXAMPLE_SEED,
            &|seed| {
                striped_random_integers(
                    seed,
                    config.get_or("mean_stripe_n", 32),
                    config.get_or("mean_stripe_d", 1),
                    config.get_or("mean_bits_n", 64),
                    config.get_or("mean_bits_d", 1),
                )
            },
            &|seed| {
                striped_random_nonzero_integers(
                    seed,
                    config.get_or("mean_stripe_n", 32),
                    config.get_or("mean_stripe_d", 1),
                    config.get_or("mean_bits_n", 64),
                    config.get_or("mean_bits_d", 1),
                )
            },
        )
        .map(|(x, y)| (x * &y, y)),
    )
}

pub fn special_random_integer_pair_gen_var_3(config: &GenConfig) -> It<(Integer, Integer)> {
    Box::new(
        random_pairs(
            EXAMPLE_SEED,
            &|seed| {
                striped_random_integers(
                    seed,
                    config.get_or("mean_stripe_n", 32),
                    config.get_or("mean_stripe_d", 1),
                    config.get_or("mean_bits_n", 64),
                    config.get_or("mean_bits_d", 1),
                )
            },
            &|seed| {
                striped_random_nonzero_integers(
                    seed,
                    config.get_or("mean_stripe_n", 32),
                    config.get_or("mean_stripe_d", 1),
                    config.get_or("mean_bits_n", 64),
                    config.get_or("mean_bits_d", 1),
                )
            },
        )
        .filter(|(x, y)| !x.divisible_by(y)),
    )
}

pub fn special_random_integer_pair_gen_var_4(config: &GenConfig) -> It<(Integer, Integer)> {
    Box::new(
        random_pairs(
            EXAMPLE_SEED,
            &|seed| {
                striped_random_integers(
                    seed,
                    config.get_or("mean_stripe_n", 32),
                    config.get_or("mean_stripe_d", 1),
                    config.get_or("mean_bits_n", 64),
                    config.get_or("mean_bits_d", 1),
                )
            },
            &|seed| {
                striped_random_natural_integers(
                    seed,
                    config.get_or("mean_stripe_n", 32),
                    config.get_or("mean_stripe_d", 1),
                    config.get_or("mean_bits_n", 64),
                    config.get_or("mean_bits_d", 1),
                )
            },
        )
        .map(|(a, n)| (a, (n << 1u32) | Integer::ONE)),
    )
}

pub fn special_random_integer_pair_gen_var_5(config: &GenConfig) -> It<(Integer, Integer)> {
    Box::new(
        random_pairs_from_single(striped_random_integers(
            EXAMPLE_SEED,
            config.get_or("mean_stripe_n", 32),
            config.get_or("mean_stripe_d", 1),
            config.get_or("mean_bits_n", 64),
            config.get_or("mean_bits_d", 1),
        ))
        .filter(|(x, y)| x.unsigned_abs_ref().coprime_with(y.unsigned_abs_ref())),
    )
}

pub fn special_random_integer_pair_gen_var_6(config: &GenConfig) -> It<(Integer, Integer)> {
    Box::new(
        random_pairs_from_single(
            striped_random_natural_integers(
                EXAMPLE_SEED,
                config.get_or("mean_stripe_n", 32),
                config.get_or("mean_stripe_d", 1),
                config.get_or("mean_bits_n", 64),
                config.get_or("mean_bits_d", 1),
            )
            .map(|n| (n << 1u32) | Integer::ONE),
        )
        .filter(|(x, y)| x.unsigned_abs_ref().coprime_with(y.unsigned_abs_ref())),
    )
}

pub fn special_random_integer_pair_gen_var_7(config: &GenConfig) -> It<(Integer, Integer)> {
    Box::new(random_pairs(
        EXAMPLE_SEED,
        &|seed| {
            striped_random_integers(
                seed,
                config.get_or("mean_stripe_n", 32),
                config.get_or("mean_stripe_d", 1),
                config.get_or("mean_bits_n", 64),
                config.get_or("mean_bits_d", 1),
            )
        },
        &|seed| {
            geometric_random_unsigneds::<Limb>(
                seed,
                config.get_or("mean_small_n", 64),
                config.get_or("mean_small_d", 1),
            )
            .map(Integer::from)
        },
    ))
}

pub fn special_random_integer_pair_gen_var_9(config: &GenConfig) -> It<(Integer, Integer)> {
    Box::new(
        random_pairs_from_single(striped_random_integers(
            EXAMPLE_SEED,
            config.get_or("mean_stripe_n", 32),
            config.get_or("mean_stripe_d", 1),
            config.get_or("mean_bits_n", 64),
            config.get_or("mean_bits_d", 1),
        ))
        .filter(|(_, y): &(Integer, Integer)| *y > 1u32 || *y < -1i32),
    )
}

// -- (Integer, Integer, Integer) --

pub fn special_random_integer_triple_gen(config: &GenConfig) -> It<(Integer, Integer, Integer)> {
    Box::new(random_triples_from_single(striped_random_integers(
        EXAMPLE_SEED,
        config.get_or("mean_stripe_n", 32),
        config.get_or("mean_stripe_d", 1),
        config.get_or("mean_bits_n", 64),
        config.get_or("mean_bits_d", 1),
    )))
}

pub fn special_random_integer_quadruple_gen(
    config: &GenConfig,
) -> It<(Integer, Integer, Integer, Integer)> {
    Box::new(random_quadruples_from_single(striped_random_integers(
        EXAMPLE_SEED,
        config.get_or("mean_stripe_n", 32),
        config.get_or("mean_stripe_d", 1),
        config.get_or("mean_bits_n", 64),
        config.get_or("mean_bits_d", 1),
    )))
}

pub fn special_random_integer_triple_gen_var_1(
    config: &GenConfig,
) -> It<(Integer, Integer, Integer)> {
    Box::new(random_triples_from_single(striped_random_natural_integers(
        EXAMPLE_SEED,
        config.get_or("mean_stripe_n", 32),
        config.get_or("mean_stripe_d", 1),
        config.get_or("mean_bits_n", 64),
        config.get_or("mean_bits_d", 1),
    )))
}

pub fn special_random_integer_triple_gen_var_2(
    config: &GenConfig,
) -> It<(Integer, Integer, Integer)> {
    Box::new(
        random_triples_xxy(
            EXAMPLE_SEED,
            &|seed| {
                striped_random_integers(
                    seed,
                    config.get_or("mean_stripe_n", 32),
                    config.get_or("mean_stripe_d", 1),
                    config.get_or("mean_bits_n", 64),
                    config.get_or("mean_bits_d", 1),
                )
            },
            &|seed| {
                striped_random_natural_integers(
                    seed,
                    config.get_or("mean_stripe_n", 32),
                    config.get_or("mean_stripe_d", 1),
                    config.get_or("mean_bits_n", 64),
                    config.get_or("mean_bits_d", 1),
                )
            },
        )
        .map(|(a, b, n)| (a, b, (n << 1u32) | Integer::ONE)),
    )
}

pub fn special_random_integer_triple_gen_var_3(
    config: &GenConfig,
) -> It<(Integer, Integer, Integer)> {
    Box::new(
        random_triples_xyy(
            EXAMPLE_SEED,
            &|seed| {
                striped_random_integers(
                    seed,
                    config.get_or("mean_stripe_n", 32),
                    config.get_or("mean_stripe_d", 1),
                    config.get_or("mean_bits_n", 64),
                    config.get_or("mean_bits_d", 1),
                )
            },
            &|seed| {
                striped_random_natural_integers(
                    seed,
                    config.get_or("mean_stripe_n", 32),
                    config.get_or("mean_stripe_d", 1),
                    config.get_or("mean_bits_n", 64),
                    config.get_or("mean_bits_d", 1),
                )
            },
        )
        .map(|(a, m, n)| (a, (m << 1u32) | Integer::ONE, (n << 1u32) | Integer::ONE)),
    )
}

// -- (Integer, Integer, Integer, PrimitiveUnsigned) --

pub fn special_random_integer_integer_integer_unsigned_quadruple_gen_var_1<T: PrimitiveUnsigned>(
    config: &GenConfig,
) -> It<(Integer, Integer, Integer, T)> {
    Box::new(random_quadruples_xxxy(
        EXAMPLE_SEED,
        &|seed| {
            striped_random_integers(
                seed,
                config.get_or("mean_stripe_n", 32),
                config.get_or("mean_stripe_d", 1),
                config.get_or("mean_bits_n", 64),
                config.get_or("mean_bits_d", 1),
            )
        },
        &|seed| {
            geometric_random_unsigneds(
                seed,
                config.get_or("mean_small_n", 64),
                config.get_or("mean_small_d", 1),
            )
        },
    ))
}

// -- (Integer, Integer, Natural) --

pub fn special_random_integer_integer_natural_triple_gen(
    config: &GenConfig,
) -> It<(Integer, Integer, Natural)> {
    Box::new(random_triples_xxy(
        EXAMPLE_SEED,
        &|seed| {
            striped_random_integers(
                seed,
                config.get_or("mean_stripe_n", 32),
                config.get_or("mean_stripe_d", 1),
                config.get_or("mean_bits_n", 64),
                config.get_or("mean_bits_d", 1),
            )
        },
        &|seed| {
            striped_random_naturals(
                seed,
                config.get_or("mean_stripe_n", 32),
                config.get_or("mean_stripe_d", 1),
                config.get_or("mean_bits_n", 64),
                config.get_or("mean_bits_d", 1),
            )
        },
    ))
}

pub fn special_random_integer_integer_natural_triple_gen_var_1(
    config: &GenConfig,
) -> It<(Integer, Integer, Natural)> {
    Box::new(
        random_triples_xxy(
            EXAMPLE_SEED,
            &|seed| {
                striped_random_integers(
                    seed,
                    config.get_or("mean_stripe_n", 32),
                    config.get_or("mean_stripe_d", 1),
                    config.get_or("mean_bits_n", 64),
                    config.get_or("mean_bits_d", 1),
                )
            },
            &|seed| {
                striped_random_naturals(
                    seed,
                    config.get_or("mean_stripe_n", 32),
                    config.get_or("mean_stripe_d", 1),
                    config.get_or("mean_bits_n", 64),
                    config.get_or("mean_bits_d", 1),
                )
            },
        )
        .map(|(x, y, m)| ((&y).add_mul(&x, &Integer::from(&m)), y, m)),
    )
}

pub fn special_random_integer_integer_natural_triple_gen_var_2(
    config: &GenConfig,
) -> It<(Integer, Integer, Natural)> {
    Box::new(
        random_triples_xxy(
            EXAMPLE_SEED,
            &|seed| {
                striped_random_integers(
                    seed,
                    config.get_or("mean_stripe_n", 32),
                    config.get_or("mean_stripe_d", 1),
                    config.get_or("mean_bits_n", 64),
                    config.get_or("mean_bits_d", 1),
                )
            },
            &|seed| {
                striped_random_naturals(
                    seed,
                    config.get_or("mean_stripe_n", 32),
                    config.get_or("mean_stripe_d", 1),
                    config.get_or("mean_bits_n", 64),
                    config.get_or("mean_bits_d", 1),
                )
            },
        )
        .filter(|(x, y, m)| !x.eq_mod(y, m)),
    )
}

// -- (Integer, Integer, PrimitiveFloat) --

pub fn special_random_integer_integer_primitive_float_triple_gen<T: PrimitiveFloat>(
    config: &GenConfig,
) -> It<(Integer, Integer, T)> {
    Box::new(random_triples_xxy(
        EXAMPLE_SEED,
        &|seed| {
            striped_random_integers(
                seed,
                config.get_or("mean_stripe_n", 32),
                config.get_or("mean_stripe_d", 1),
                config.get_or("mean_bits_n", 64),
                config.get_or("mean_bits_d", 1),
            )
        },
        &random_primitive_floats,
    ))
}

// -- (Integer, Integer, PrimitiveSigned) --

pub fn special_random_integer_integer_signed_triple_gen<T: PrimitiveSigned>(
    config: &GenConfig,
) -> It<(Integer, Integer, T)> {
    Box::new(random_triples_xxy(
        EXAMPLE_SEED,
        &|seed| {
            striped_random_integers(
                seed,
                config.get_or("mean_stripe_n", 32),
                config.get_or("mean_stripe_d", 1),
                config.get_or("mean_bits_n", 64),
                config.get_or("mean_bits_d", 1),
            )
        },
        &|seed| {
            striped_random_signeds(
                seed,
                config.get_or("mean_stripe_n", 32),
                config.get_or("mean_stripe_d", 1),
            )
        },
    ))
}

// -- (Integer, Integer, PrimitiveUnsigned) --

pub fn special_random_integer_integer_unsigned_triple_gen<T: PrimitiveUnsigned>(
    config: &GenConfig,
) -> It<(Integer, Integer, T)> {
    Box::new(random_triples_xxy(
        EXAMPLE_SEED,
        &|seed| {
            striped_random_integers(
                seed,
                config.get_or("mean_stripe_n", 32),
                config.get_or("mean_stripe_d", 1),
                config.get_or("mean_bits_n", 64),
                config.get_or("mean_bits_d", 1),
            )
        },
        &|seed| {
            striped_random_unsigneds(
                seed,
                config.get_or("mean_stripe_n", 32),
                config.get_or("mean_stripe_d", 1),
            )
        },
    ))
}

pub fn special_random_integer_integer_unsigned_triple_gen_var_1<T: PrimitiveUnsigned>(
    config: &GenConfig,
) -> It<(Integer, Integer, T)> {
    Box::new(random_triples_xxy(
        EXAMPLE_SEED,
        &|seed| {
            striped_random_integers(
                seed,
                config.get_or("mean_stripe_n", 32),
                config.get_or("mean_stripe_d", 1),
                config.get_or("mean_bits_n", 64),
                config.get_or("mean_bits_d", 1),
            )
        },
        &|seed| {
            geometric_random_unsigneds(
                seed,
                config.get_or("mean_small_n", 64),
                config.get_or("mean_small_d", 1),
            )
        },
    ))
}

pub fn special_random_integer_integer_unsigned_triple_gen_var_2<T: PrimitiveUnsigned>(
    config: &GenConfig,
) -> It<(Integer, Integer, T)>
where
    Integer: Shl<T, Output = Integer>,
{
    Box::new(
        random_triples_xxy(
            EXAMPLE_SEED,
            &|seed| {
                striped_random_integers(
                    seed,
                    config.get_or("mean_stripe_n", 32),
                    config.get_or("mean_stripe_d", 1),
                    config.get_or("mean_bits_n", 64),
                    config.get_or("mean_bits_d", 1),
                )
            },
            &|seed| {
                geometric_random_unsigneds(
                    seed,
                    config.get_or("mean_small_n", 64),
                    config.get_or("mean_small_d", 1),
                )
            },
        )
        .map(|(x, y, pow)| ((x << pow) + &y, y, pow)),
    )
}

pub fn special_random_integer_integer_unsigned_triple_gen_var_3<T: PrimitiveUnsigned>(
    config: &GenConfig,
) -> It<(Integer, Integer, T)> {
    Box::new(
        random_triples_xxy(
            EXAMPLE_SEED,
            &|seed| {
                striped_random_integers(
                    seed,
                    config.get_or("mean_stripe_n", 32),
                    config.get_or("mean_stripe_d", 1),
                    config.get_or("mean_bits_n", 64),
                    config.get_or("mean_bits_d", 1),
                )
            },
            &|seed| {
                geometric_random_unsigneds::<T>(
                    seed,
                    config.get_or("mean_small_n", 64),
                    config.get_or("mean_small_d", 1),
                )
            },
        )
        .filter(|&(ref x, ref y, pow)| !x.eq_mod_power_of_2(y, pow.exact_into())),
    )
}

// -- (Integer, Integer, RoundingMode) --

pub fn special_random_integer_integer_rounding_mode_triple_gen_var_1(
    config: &GenConfig,
) -> It<(Integer, Integer, RoundingMode)> {
    Box::new(
        random_triples(
            EXAMPLE_SEED,
            &|seed| {
                striped_random_integers(
                    seed,
                    config.get_or("mean_stripe_n", 32),
                    config.get_or("mean_stripe_d", 1),
                    config.get_or("mean_bits_n", 64),
                    config.get_or("mean_bits_d", 1),
                )
            },
            &|seed| {
                striped_random_nonzero_integers(
                    seed,
                    config.get_or("mean_stripe_n", 32),
                    config.get_or("mean_stripe_d", 1),
                    config.get_or("mean_bits_n", 64),
                    config.get_or("mean_bits_d", 1),
                )
            },
            &random_rounding_modes,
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

pub fn special_random_integer_integer_rounding_mode_triple_gen_var_2(
    config: &GenConfig,
) -> It<(Integer, Integer, RoundingMode)> {
    Box::new(
        random_triples(
            EXAMPLE_SEED,
            &|seed| {
                striped_random_integers(
                    seed,
                    config.get_or("mean_stripe_n", 32),
                    config.get_or("mean_stripe_d", 1),
                    config.get_or("mean_bits_n", 64),
                    config.get_or("mean_bits_d", 1),
                )
            },
            &|seed| {
                striped_random_nonzero_integers(
                    seed,
                    config.get_or("mean_stripe_n", 32),
                    config.get_or("mean_stripe_d", 1),
                    config.get_or("mean_bits_n", 64),
                    config.get_or("mean_bits_d", 1),
                )
            },
            &random_rounding_modes,
        )
        .filter_map(|(x, y, rm)| round_to_multiple_integer_filter_map(x, y, rm)),
    )
}

pub fn special_random_integer_integer_rounding_mode_triple_gen_var_3(
    config: &GenConfig,
) -> It<(Integer, Integer, RoundingMode)> {
    Box::new(
        random_triples_xxy(
            EXAMPLE_SEED,
            &|seed| {
                striped_random_integers(
                    seed,
                    config.get_or("mean_stripe_n", 32),
                    config.get_or("mean_stripe_d", 1),
                    config.get_or("mean_bits_n", 64),
                    config.get_or("mean_bits_d", 1),
                )
            },
            &random_rounding_modes,
        )
        .filter(|(x, y, rm)| *rm != Exact || x.even() == y.even()),
    )
}

// -- (Integer, Natural) --

pub fn special_random_integer_natural_pair_gen(config: &GenConfig) -> It<(Integer, Natural)> {
    Box::new(random_pairs(
        EXAMPLE_SEED,
        &|seed| {
            striped_random_integers(
                seed,
                config.get_or("mean_stripe_n", 32),
                config.get_or("mean_stripe_d", 1),
                config.get_or("mean_bits_n", 64),
                config.get_or("mean_bits_d", 1),
            )
        },
        &|seed| {
            striped_random_naturals(
                seed,
                config.get_or("mean_stripe_n", 32),
                config.get_or("mean_stripe_d", 1),
                config.get_or("mean_bits_n", 64),
                config.get_or("mean_bits_d", 1),
            )
        },
    ))
}

// -- (Integer, Natural, Natural) --

pub fn special_random_integer_natural_natural_triple_gen(
    config: &GenConfig,
) -> It<(Integer, Natural, Natural)> {
    Box::new(random_triples_xyy(
        EXAMPLE_SEED,
        &|seed| {
            striped_random_integers(
                seed,
                config.get_or("mean_stripe_n", 32),
                config.get_or("mean_stripe_d", 1),
                config.get_or("mean_bits_n", 64),
                config.get_or("mean_bits_d", 1),
            )
        },
        &|seed| {
            striped_random_naturals(
                seed,
                config.get_or("mean_stripe_n", 32),
                config.get_or("mean_stripe_d", 1),
                config.get_or("mean_bits_n", 64),
                config.get_or("mean_bits_d", 1),
            )
        },
    ))
}

// -- (Integer, Natural, Natural, Natural) --

pub fn special_random_integer_natural_natural_natural_quadruple_gen_var_1(
    config: &GenConfig,
) -> It<(Integer, Natural, Natural, Natural)> {
    Box::new(
        random_pairs(
            EXAMPLE_SEED,
            &|seed| {
                random_quadruples_from_single(striped_random_naturals(
                    seed,
                    config.get_or("mean_stripe_n", 32),
                    config.get_or("mean_stripe_d", 1),
                    config.get_or("mean_bits_n", 64),
                    config.get_or("mean_bits_d", 1),
                ))
            },
            &random_bools,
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

pub fn special_random_integer_primitive_float_pair_gen<T: PrimitiveFloat>(
    config: &GenConfig,
) -> It<(Integer, T)> {
    Box::new(random_pairs(
        EXAMPLE_SEED,
        &|seed| {
            striped_random_integers(
                seed,
                config.get_or("mean_stripe_n", 32),
                config.get_or("mean_stripe_d", 1),
                config.get_or("mean_bits_n", 64),
                config.get_or("mean_bits_d", 1),
            )
        },
        &random_primitive_floats,
    ))
}

// -- (Integer, PrimitiveFloat, PrimitiveFloat) --

pub fn special_random_integer_primitive_float_primitive_float_triple_gen<T: PrimitiveFloat>(
    config: &GenConfig,
) -> It<(Integer, T, T)> {
    Box::new(random_triples_xyy(
        EXAMPLE_SEED,
        &|seed| {
            striped_random_integers(
                seed,
                config.get_or("mean_stripe_n", 32),
                config.get_or("mean_stripe_d", 1),
                config.get_or("mean_bits_n", 64),
                config.get_or("mean_bits_d", 1),
            )
        },
        &random_primitive_floats,
    ))
}

// -- (Integer, PrimitiveSigned) --

pub fn special_random_integer_signed_pair_gen<T: PrimitiveSigned>(
    config: &GenConfig,
) -> It<(Integer, T)> {
    Box::new(random_pairs(
        EXAMPLE_SEED,
        &|seed| {
            striped_random_integers(
                seed,
                config.get_or("mean_stripe_n", 32),
                config.get_or("mean_stripe_d", 1),
                config.get_or("mean_bits_n", 64),
                config.get_or("mean_bits_d", 1),
            )
        },
        &|seed| {
            striped_random_signeds(
                seed,
                config.get_or("mean_stripe_n", 32),
                config.get_or("mean_stripe_d", 1),
            )
        },
    ))
}

pub fn special_random_integer_signed_pair_gen_var_1<T: PrimitiveSigned>(
    config: &GenConfig,
) -> It<(Integer, T)> {
    Box::new(random_pairs(
        EXAMPLE_SEED,
        &|seed| {
            striped_random_integers(
                seed,
                config.get_or("mean_stripe_n", 32),
                config.get_or("mean_stripe_d", 1),
                config.get_or("mean_bits_n", 64),
                config.get_or("mean_bits_d", 1),
            )
        },
        &|seed| {
            geometric_random_signeds(
                seed,
                config.get_or("mean_small_n", 64),
                config.get_or("mean_small_d", 1),
            )
        },
    ))
}

// -- (Integer, PrimitiveSigned, PrimitiveSigned) ---

pub fn special_random_integer_signed_signed_triple_gen<T: PrimitiveSigned>(
    config: &GenConfig,
) -> It<(Integer, T, T)> {
    Box::new(random_triples_xyy(
        EXAMPLE_SEED,
        &|seed| {
            striped_random_integers(
                seed,
                config.get_or("mean_stripe_n", 32),
                config.get_or("mean_stripe_d", 1),
                config.get_or("mean_bits_n", 64),
                config.get_or("mean_bits_d", 1),
            )
        },
        &|seed| {
            striped_random_signeds(
                seed,
                config.get_or("mean_stripe_n", 32),
                config.get_or("mean_stripe_d", 1),
            )
        },
    ))
}

// -- (Integer, PrimitiveSigned, PrimitiveUnsigned) --

pub fn special_random_integer_signed_unsigned_triple_gen_var_1<
    T: PrimitiveSigned,
    U: PrimitiveUnsigned,
>(
    config: &GenConfig,
) -> It<(Integer, T, U)> {
    Box::new(random_triples(
        EXAMPLE_SEED,
        &|seed| {
            striped_random_integers(
                seed,
                config.get_or("mean_stripe_n", 32),
                config.get_or("mean_stripe_d", 1),
                config.get_or("mean_bits_n", 64),
                config.get_or("mean_bits_d", 1),
            )
        },
        &|seed| {
            geometric_random_signeds(
                seed,
                config.get_or("mean_small_n", 64),
                config.get_or("mean_small_d", 1),
            )
        },
        &|seed| {
            geometric_random_positive_unsigneds(
                seed,
                config.get_or("mean_small_n", 64),
                config.get_or("mean_small_d", 1),
            )
        },
    ))
}

// -- (Integer, PrimitiveSigned, RoundingMode) --

pub fn special_random_integer_signed_rounding_mode_triple_gen_var_1<T: PrimitiveSigned>(
    config: &GenConfig,
) -> It<(Integer, T, RoundingMode)>
where
    Integer: Shr<T, Output = Integer>,
{
    Box::new(
        random_triples(
            EXAMPLE_SEED,
            &|seed| {
                striped_random_integers(
                    seed,
                    config.get_or("mean_stripe_n", 32),
                    config.get_or("mean_stripe_d", 1),
                    config.get_or("mean_bits_n", 64),
                    config.get_or("mean_bits_d", 1),
                )
            },
            &|seed| {
                geometric_random_signeds(
                    seed,
                    config.get_or("mean_small_n", 64),
                    config.get_or("mean_small_d", 1),
                )
            },
            &random_rounding_modes,
        )
        .map(|(n, i, rm)| {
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

pub fn special_random_integer_signed_rounding_mode_triple_gen_var_2<T: PrimitiveSigned>(
    config: &GenConfig,
) -> It<(Integer, T, RoundingMode)>
where
    Integer: Shl<T, Output = Integer>,
{
    Box::new(
        random_triples(
            EXAMPLE_SEED,
            &|seed| {
                striped_random_integers(
                    seed,
                    config.get_or("mean_stripe_n", 32),
                    config.get_or("mean_stripe_d", 1),
                    config.get_or("mean_bits_n", 64),
                    config.get_or("mean_bits_d", 1),
                )
            },
            &|seed| {
                geometric_random_signeds(
                    seed,
                    config.get_or("mean_small_n", 64),
                    config.get_or("mean_small_d", 1),
                )
            },
            &random_rounding_modes,
        )
        .map(|(n, i, rm)| {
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

pub fn special_random_integer_unsigned_pair_gen<T: PrimitiveUnsigned>(
    config: &GenConfig,
) -> It<(Integer, T)> {
    Box::new(random_pairs(
        EXAMPLE_SEED,
        &|seed| {
            striped_random_integers(
                seed,
                config.get_or("mean_stripe_n", 32),
                config.get_or("mean_stripe_d", 1),
                config.get_or("mean_bits_n", 64),
                config.get_or("mean_bits_d", 1),
            )
        },
        &|seed| {
            striped_random_unsigneds(
                seed,
                config.get_or("mean_stripe_n", 32),
                config.get_or("mean_stripe_d", 1),
            )
        },
    ))
}

pub fn special_random_integer_unsigned_pair_gen_var_1<T: PrimitiveUnsigned>(
    config: &GenConfig,
) -> It<(Integer, T)> {
    Box::new(random_pairs(
        EXAMPLE_SEED,
        &|seed| {
            striped_random_integers(
                seed,
                config.get_or("mean_stripe_n", 32),
                config.get_or("mean_stripe_d", 1),
                config.get_or("mean_bits_n", 64),
                config.get_or("mean_bits_d", 1),
            )
        },
        &|seed| {
            striped_random_unsigned_inclusive_range(
                seed,
                T::TWO,
                T::from(36u8),
                config.get_or("mean_bits_n", T::WIDTH >> 1),
                config.get_or("mean_bits_d", 1),
            )
        },
    ))
}

pub fn special_random_integer_unsigned_pair_gen_var_2<T: PrimitiveUnsigned>(
    config: &GenConfig,
) -> It<(Integer, T)> {
    Box::new(random_pairs(
        EXAMPLE_SEED,
        &|seed| {
            striped_random_integers(
                seed,
                config.get_or("mean_stripe_n", 32),
                config.get_or("mean_stripe_d", 1),
                config.get_or("mean_bits_n", 64),
                config.get_or("mean_bits_d", 1),
            )
        },
        &|seed| {
            geometric_random_unsigneds(
                seed,
                config.get_or("mean_small_n", 64),
                config.get_or("mean_small_d", 1),
            )
        },
    ))
}

pub fn special_random_integer_unsigned_pair_gen_var_3<T: PrimitiveUnsigned>(
    config: &GenConfig,
) -> It<(Integer, T)> {
    Box::new(
        random_union2s(
            EXAMPLE_SEED,
            &|seed| {
                random_pairs(
                    seed,
                    &|seed_2| {
                        striped_random_natural_integers(
                            seed_2,
                            config.get_or("mean_stripe_n", 32),
                            config.get_or("mean_stripe_d", 1),
                            config.get_or("mean_bits_n", 64),
                            config.get_or("mean_bits_d", 1),
                        )
                    },
                    &|seed_2| {
                        geometric_random_positive_unsigneds(
                            seed_2,
                            config.get_or("small_unsigned_mean_n", 32),
                            config.get_or("small_unsigned_mean_d", 1),
                        )
                    },
                )
            },
            &|seed| {
                random_pairs(
                    seed,
                    &|seed_2| {
                        striped_random_negative_integers(
                            seed_2,
                            config.get_or("mean_stripe_n", 32),
                            config.get_or("mean_stripe_d", 1),
                            config.get_or("mean_bits_n", 64),
                            config.get_or("mean_bits_d", 1),
                        )
                    },
                    &|seed_2| {
                        geometric_random_unsigneds::<T>(
                            seed_2,
                            config.get_or("small_unsigned_mean_n", 32),
                            config.get_or("small_unsigned_mean_d", 1),
                        )
                        .filter_map(|i| i.arithmetic_checked_shl(1).map(|j| j | T::ONE))
                    },
                )
            },
        )
        .map(Union2::unwrap),
    )
}

pub fn special_random_integer_unsigned_pair_gen_var_4<T: PrimitiveUnsigned>(
    config: &GenConfig,
) -> It<(Integer, T)> {
    Box::new(
        random_pairs(
            EXAMPLE_SEED,
            &|seed_2| {
                striped_random_integers(
                    seed_2,
                    config.get_or("mean_stripe_n", 32),
                    config.get_or("mean_stripe_d", 1),
                    config.get_or("mean_bits_n", 64),
                    config.get_or("mean_bits_d", 1),
                )
            },
            &|seed| {
                geometric_random_unsigneds::<T>(
                    seed,
                    config.get_or("mean_small_n", 32),
                    config.get_or("mean_small_d", 1),
                )
            },
        )
        .map(|(mut x, y)| {
            x.round_to_multiple_of_power_of_2_assign(y.exact_into(), Down);
            (x, y)
        }),
    )
}

pub fn special_random_integer_unsigned_pair_gen_var_5<T: PrimitiveUnsigned>(
    config: &GenConfig,
) -> It<(Integer, T)> {
    Box::new(
        random_pairs(
            EXAMPLE_SEED,
            &|seed| {
                striped_random_integers(
                    seed,
                    config.get_or("mean_stripe_n", 32),
                    config.get_or("mean_stripe_d", 1),
                    config.get_or("mean_bits_n", 64),
                    config.get_or("mean_bits_d", 1),
                )
            },
            &|seed| {
                geometric_random_unsigneds::<T>(
                    seed,
                    config.get_or("mean_small_n", 32),
                    config.get_or("mean_small_d", 1),
                )
            },
        )
        .filter(|(x, y)| !x.divisible_by_power_of_2(y.exact_into())),
    )
}

pub fn special_random_integer_unsigned_pair_gen_var_6<T: PrimitiveUnsigned>(
    config: &GenConfig,
) -> It<(Integer, T)> {
    Box::new(random_pairs(
        EXAMPLE_SEED,
        &|seed| {
            striped_random_integers(
                seed,
                config.get_or("mean_stripe_n", 32),
                config.get_or("mean_stripe_d", 1),
                config.get_or("mean_bits_n", 64),
                config.get_or("mean_bits_d", 1),
            )
        },
        &|seed| {
            geometric_random_positive_unsigneds(
                seed,
                config.get_or("mean_small_n", 64),
                config.get_or("mean_small_d", 1),
            )
        },
    ))
}

// -- (Integer, PrimitiveUnsigned, bool) --

pub fn special_random_integer_unsigned_bool_triple_gen_var_1<T: PrimitiveUnsigned>(
    config: &GenConfig,
) -> It<(Integer, T, bool)> {
    Box::new(random_triples(
        EXAMPLE_SEED,
        &|seed| {
            striped_random_integers(
                seed,
                config.get_or("mean_stripe_n", 32),
                config.get_or("mean_stripe_d", 1),
                config.get_or("mean_bits_n", 64),
                config.get_or("mean_bits_d", 1),
            )
        },
        &|seed| {
            geometric_random_unsigneds(
                seed,
                config.get_or("mean_small_n", 64),
                config.get_or("mean_small_d", 1),
            )
        },
        &random_bools,
    ))
}

// -- (Integer, PrimitiveUnsigned, Natural) --

pub fn special_random_integer_unsigned_natural_triple_gen<T: PrimitiveUnsigned>(
    config: &GenConfig,
) -> It<(Integer, T, Natural)> {
    Box::new(random_triples(
        EXAMPLE_SEED,
        &|seed| {
            striped_random_integers(
                seed,
                config.get_or("mean_stripe_n", 32),
                config.get_or("mean_stripe_d", 1),
                config.get_or("mean_bits_n", 64),
                config.get_or("mean_bits_d", 1),
            )
        },
        &|seed| {
            striped_random_unsigneds(
                seed,
                config.get_or("mean_stripe_n", 32),
                config.get_or("mean_stripe_d", 1),
            )
        },
        &|seed| {
            striped_random_naturals(
                seed,
                config.get_or("mean_stripe_n", 32),
                config.get_or("mean_stripe_d", 1),
                config.get_or("mean_bits_n", 64),
                config.get_or("mean_bits_d", 1),
            )
        },
    ))
}

// -- (Integer, PrimitiveUnsigned, PrimitiveUnsigned) --

pub fn special_random_integer_unsigned_unsigned_triple_gen<T: PrimitiveUnsigned>(
    config: &GenConfig,
) -> It<(Integer, T, T)> {
    Box::new(random_triples_xyy(
        EXAMPLE_SEED,
        &|seed| {
            striped_random_integers(
                seed,
                config.get_or("mean_stripe_n", 32),
                config.get_or("mean_stripe_d", 1),
                config.get_or("mean_bits_n", 64),
                config.get_or("mean_bits_d", 1),
            )
        },
        &|seed| {
            striped_random_unsigneds(
                seed,
                config.get_or("mean_stripe_n", 32),
                config.get_or("mean_stripe_d", 1),
            )
        },
    ))
}

pub fn special_random_integer_unsigned_unsigned_triple_gen_var_1<
    T: PrimitiveUnsigned,
    U: PrimitiveUnsigned,
>(
    config: &GenConfig,
) -> It<(Integer, T, U)> {
    Box::new(random_triples(
        EXAMPLE_SEED,
        &|seed| {
            striped_random_integers(
                seed,
                config.get_or("mean_stripe_n", 32),
                config.get_or("mean_stripe_d", 1),
                config.get_or("mean_bits_n", 64),
                config.get_or("mean_bits_d", 1),
            )
        },
        &|seed| {
            striped_random_unsigned_inclusive_range(
                seed,
                T::TWO,
                T::from(36u8),
                config.get_or("mean_bits_n", T::WIDTH >> 1),
                config.get_or("mean_bits_d", 1),
            )
        },
        &|seed| {
            geometric_random_unsigneds(
                seed,
                config.get_or("small_unsigned_mean_n", 4),
                config.get_or("small_unsigned_mean_d", 1),
            )
        },
    ))
}

pub fn special_random_integer_unsigned_unsigned_triple_gen_var_2<T: PrimitiveUnsigned>(
    config: &GenConfig,
) -> It<(Integer, T, T)> {
    Box::new(
        random_triples_xyy(
            EXAMPLE_SEED,
            &|seed| {
                striped_random_integers(
                    seed,
                    config.get_or("mean_stripe_n", 32),
                    config.get_or("mean_stripe_d", 1),
                    config.get_or("mean_bits_n", 64),
                    config.get_or("mean_bits_d", 1),
                )
            },
            &|seed| {
                geometric_random_unsigneds(
                    seed,
                    config.get_or("small_unsigned_mean_n", 32),
                    config.get_or("small_unsigned_mean_d", 1),
                )
            },
        )
        .map(|(xs, y, z)| if y <= z { (xs, y, z) } else { (xs, z, y) }),
    )
}

pub fn special_random_integer_unsigned_unsigned_triple_gen_var_3<T: PrimitiveUnsigned>(
    config: &GenConfig,
) -> It<(Integer, T, T)> {
    Box::new(random_triples_xyy(
        EXAMPLE_SEED,
        &|seed| {
            striped_random_integers(
                seed,
                config.get_or("mean_stripe_n", 32),
                config.get_or("mean_stripe_d", 1),
                config.get_or("mean_bits_n", 64),
                config.get_or("mean_bits_d", 1),
            )
        },
        &|seed| {
            geometric_random_unsigneds(
                seed,
                config.get_or("mean_small_n", 64),
                config.get_or("mean_small_d", 1),
            )
        },
    ))
}

// -- (Integer, PrimitiveUnsigned, PrimitiveUnsigned, Natural) --

pub fn special_random_integer_unsigned_unsigned_natural_quadruple_gen_var_1<
    T: PrimitiveUnsigned,
>(
    config: &GenConfig,
) -> It<(Integer, T, T, Natural)> {
    Box::new(
        random_quadruples_xyyz(
            EXAMPLE_SEED,
            &|seed| {
                striped_random_integers(
                    seed,
                    config.get_or("mean_stripe_n", 32),
                    config.get_or("mean_stripe_d", 1),
                    config.get_or("mean_bits_n", 64),
                    config.get_or("mean_bits_d", 1),
                )
            },
            &|seed| {
                geometric_random_unsigneds::<T>(
                    seed,
                    config.get_or("mean_small_n", 64),
                    config.get_or("mean_small_d", 1),
                )
            },
            &|seed| {
                striped_random_naturals(
                    seed,
                    config.get_or("mean_stripe_n", 32),
                    config.get_or("mean_stripe_d", 1),
                    config.get_or("mean_bits_n", 64),
                    config.get_or("mean_bits_d", 1),
                )
            },
        )
        .filter_map(|(x, y, z, w)| match y.cmp(&z) {
            Less => Some((x, y, z, w)),
            Greater => Some((x, z, y, w)),
            Equal => None,
        }),
    )
}

// -- (Integer, PrimitiveUnsigned, RoundingMode) --

pub fn special_random_integer_unsigned_rounding_mode_triple_gen_var_1(
    config: &GenConfig,
) -> It<(Integer, u64, RoundingMode)> {
    Box::new(
        random_triples(
            EXAMPLE_SEED,
            &|seed| {
                striped_random_integers(
                    seed.fork("xs"),
                    config.get_or("mean_stripe_n", 32),
                    config.get_or("mean_stripe_d", 1),
                    config.get_or("mean_bits_n", 64),
                    config.get_or("mean_bits_d", 1),
                )
            },
            &|seed| {
                geometric_random_unsigneds::<u64>(
                    seed,
                    config.get_or("mean_small_n", 64),
                    config.get_or("mean_small_d", 1),
                )
            },
            &random_rounding_modes,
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

pub fn special_random_integer_unsigned_rounding_mode_triple_gen_var_2<T: PrimitiveUnsigned>(
    config: &GenConfig,
) -> It<(Integer, T, RoundingMode)>
where
    Integer: Shl<T, Output = Integer>,
{
    Box::new(
        random_triples(
            EXAMPLE_SEED,
            &|seed| {
                striped_random_integers(
                    seed,
                    config.get_or("mean_stripe_n", 32),
                    config.get_or("mean_stripe_d", 1),
                    config.get_or("mean_bits_n", 64),
                    config.get_or("mean_bits_d", 1),
                )
            },
            &|seed| {
                geometric_random_unsigneds(
                    seed,
                    config.get_or("mean_small_n", 64),
                    config.get_or("mean_small_d", 1),
                )
            },
            &random_rounding_modes,
        )
        .map(|(n, u, rm)| (if rm == Exact { n << u } else { n }, u, rm)),
    )
}

// vars 4 and 5 are in malachite-float.

pub fn special_random_integer_unsigned_rounding_mode_triple_gen_var_5<T: PrimitiveUnsigned>(
    config: &GenConfig,
) -> It<(Integer, T, RoundingMode)> {
    Box::new(random_triples(
        EXAMPLE_SEED,
        &|seed| {
            striped_random_integers(
                seed.fork("xs"),
                config.get_or("mean_stripe_n", 32),
                config.get_or("mean_stripe_d", 1),
                config.get_or("mean_bits_n", 64),
                config.get_or("mean_bits_d", 1),
            )
        },
        &|seed| {
            geometric_random_unsigneds::<T>(
                seed,
                config.get_or("mean_small_n", 64),
                config.get_or("mean_small_d", 1),
            )
        },
        &random_rounding_modes,
    ))
}

// -- (Integer, u64, RoundingMode, Ordering) --

pub fn special_random_integer_unsigned_rounding_mode_ordering_quadruple_gen_var_1(
    config: &GenConfig,
) -> It<(Integer, u64, RoundingMode, Ordering)> {
    Box::new(
        special_random_integer_unsigned_rounding_mode_triple_gen_var_2::<u64>(config)
            .zip(random_orderings(EXAMPLE_SEED.fork("orderings")))
            .filter(|((_, _, rm), o)| *o == Equal || *rm != Exact)
            .map(|((n, bits, rm), o)| (n, bits, rm, o)),
    )
}

// -- (Integer, RoundingMode) --

pub fn special_random_integer_rounding_mode_pair_gen(
    config: &GenConfig,
) -> It<(Integer, RoundingMode)> {
    Box::new(random_pairs(
        EXAMPLE_SEED,
        &|seed| {
            striped_random_integers(
                seed.fork("xs"),
                config.get_or("mean_stripe_n", 32),
                config.get_or("mean_stripe_d", 1),
                config.get_or("mean_bits_n", 64),
                config.get_or("mean_bits_d", 1),
            )
        },
        &random_rounding_modes,
    ))
}

pub fn special_random_integer_rounding_mode_pair_gen_var_1<
    T: for<'a> ConvertibleFrom<&'a Integer> + PrimitiveFloat,
>(
    config: &GenConfig,
) -> It<(Integer, RoundingMode)> {
    Box::new(
        random_pairs(
            EXAMPLE_SEED,
            &|seed| {
                striped_random_integers(
                    seed.fork("xs"),
                    config.get_or("mean_stripe_n", 32),
                    config.get_or("mean_stripe_d", 1),
                    config.get_or("mean_bits_n", 64),
                    config.get_or("mean_bits_d", 1),
                )
            },
            &random_rounding_modes,
        )
        .filter(|&(ref n, rm)| rm != Exact || T::convertible_from(n)),
    )
}

pub fn special_random_integer_rounding_mode_pair_gen_var_2(
    config: &GenConfig,
) -> It<(Integer, RoundingMode)> {
    Box::new(random_pairs(
        EXAMPLE_SEED,
        &|seed| {
            striped_random_nonzero_integers(
                seed.fork("xs"),
                config.get_or("mean_stripe_n", 32),
                config.get_or("mean_stripe_d", 1),
                config.get_or("mean_bits_n", 64),
                config.get_or("mean_bits_d", 1),
            )
        },
        &random_rounding_modes,
    ))
}

// -- (Integer, String) --

// All `(Integer, String)` where the `String` is a valid single-conversion `%Z` printf format
// string.
pub fn special_random_integer_string_pair_gen_var_1(config: &GenConfig) -> It<(Integer, String)> {
    Box::new(random_pairs(
        EXAMPLE_SEED,
        &|seed| {
            striped_random_integers(
                seed,
                config.get_or("mean_stripe_n", 32),
                config.get_or("mean_stripe_d", 1),
                config.get_or("mean_bits_n", 64),
                config.get_or("mean_bits_d", 1),
            )
        },
        &|seed| random_gmp_format_strings(seed, config),
    ))
}

// -- (Integer, ToSciOptions) --

pub fn special_random_integer_to_sci_options_pair_gen(
    config: &GenConfig,
) -> It<(Integer, ToSciOptions)> {
    Box::new(random_pairs(
        EXAMPLE_SEED,
        &|seed| {
            striped_random_integers(
                seed.fork("xs"),
                config.get_or("mean_stripe_n", 32),
                config.get_or("mean_stripe_d", 1),
                config.get_or("mean_bits_n", 64),
                config.get_or("mean_bits_d", 1),
            )
        },
        &|seed| {
            random_to_sci_options(
                seed,
                config.get_or("small_mean_n", 4),
                config.get_or("small_mean_d", 1),
            )
        },
    ))
}

pub fn special_random_integer_to_sci_options_pair_gen_var_1(
    config: &GenConfig,
) -> It<(Integer, ToSciOptions)> {
    Box::new(
        random_pairs(
            EXAMPLE_SEED,
            &|seed| {
                striped_random_integers(
                    seed.fork("xs"),
                    config.get_or("mean_stripe_n", 32),
                    config.get_or("mean_stripe_d", 1),
                    config.get_or("mean_bits_n", 64),
                    config.get_or("mean_bits_d", 1),
                )
            },
            &|seed| {
                random_to_sci_options(
                    seed,
                    config.get_or("small_mean_n", 4),
                    config.get_or("small_mean_d", 1),
                )
            },
        )
        .filter(|(x, options)| x.fmt_sci_valid(*options)),
    )
}

// --(Integer, Vec<bool>) --

struct IntegerBoolVecPairGenerator1 {
    xs: StripedRandomIntegers<GeometricRandomSigneds<i64>>,
    striped_bit_source: StripedBitSource,
}

impl Iterator for IntegerBoolVecPairGenerator1 {
    type Item = (Integer, Vec<bool>);

    fn next(&mut self) -> Option<(Integer, Vec<bool>)> {
        let x = self.xs.next().unwrap();
        let bs = get_striped_bool_vec(
            &mut self.striped_bit_source,
            u64::exact_from(x.to_twos_complement_limbs_asc().len()),
        );
        Some((x, bs))
    }
}

pub fn special_random_integer_bool_vec_pair_gen_var_1(
    config: &GenConfig,
) -> It<(Integer, Vec<bool>)> {
    Box::new(IntegerBoolVecPairGenerator1 {
        xs: striped_random_integers(
            EXAMPLE_SEED.fork("xs"),
            config.get_or("mean_stripe_n", 32),
            config.get_or("mean_stripe_d", 1),
            config.get_or("mean_bits_n", 64),
            config.get_or("mean_bits_d", 1),
        ),
        striped_bit_source: StripedBitSource::new(
            EXAMPLE_SEED.fork("striped_bit_source"),
            config.get_or("mean_stripe_n", 4),
            config.get_or("mean_stripe_d", 1),
        ),
    })
}

struct IntegerBoolVecPairGenerator2 {
    xs: StripedRandomIntegers<GeometricRandomSigneds<i64>>,
    striped_bit_source: StripedBitSource,
}

impl Iterator for IntegerBoolVecPairGenerator2 {
    type Item = (Integer, Vec<bool>);

    fn next(&mut self) -> Option<(Integer, Vec<bool>)> {
        let x = self.xs.next().unwrap();
        let bs = get_striped_bool_vec(
            &mut self.striped_bit_source,
            u64::exact_from(x.to_bits_asc().len()),
        );
        Some((x, bs))
    }
}

pub fn special_random_integer_bool_vec_pair_gen_var_2(
    config: &GenConfig,
) -> It<(Integer, Vec<bool>)> {
    Box::new(IntegerBoolVecPairGenerator2 {
        xs: striped_random_integers(
            EXAMPLE_SEED.fork("xs"),
            config.get_or("mean_stripe_n", 32),
            config.get_or("mean_stripe_d", 1),
            config.get_or("mean_bits_n", 64),
            config.get_or("mean_bits_d", 1),
        ),
        striped_bit_source: StripedBitSource::new(
            EXAMPLE_SEED.fork("striped_bit_source"),
            config.get_or("mean_stripe_n", 4),
            config.get_or("mean_stripe_d", 1),
        ),
    })
}

// -- Mag --

pub fn special_random_mag_gen(config: &GenConfig) -> It<Mag> {
    Box::new(striped_random_mags(
        EXAMPLE_SEED,
        config.get_or("mean_exponent_n", 64),
        config.get_or("mean_exponent_d", 1),
        config.get_or("mean_stripe_n", 16),
        config.get_or("mean_stripe_d", 1),
        config.get_or("mean_zero_p_n", 1),
        config.get_or("mean_zero_p_d", 64),
    ))
}

// Zero or at least 1.
pub fn special_random_mag_gen_var_1(config: &GenConfig) -> It<Mag> {
    Box::new(
        striped_random_mags(
            EXAMPLE_SEED,
            config.get_or("mean_exponent_n", 64),
            config.get_or("mean_exponent_d", 1),
            config.get_or("mean_stripe_n", 16),
            config.get_or("mean_stripe_d", 1),
            config.get_or("mean_zero_p_n", 1),
            config.get_or("mean_zero_p_d", 64),
        )
        .filter(|x| x.is_zero() || x.mantissa_and_exponent().1 > 0),
    )
}

// -- (Mag, Mag) --

pub fn special_random_mag_pair_gen(config: &GenConfig) -> It<(Mag, Mag)> {
    Box::new(random_pairs_from_single(striped_random_mags(
        EXAMPLE_SEED,
        config.get_or("mean_exponent_n", 64),
        config.get_or("mean_exponent_d", 1),
        config.get_or("mean_stripe_n", 16),
        config.get_or("mean_stripe_d", 1),
        config.get_or("mean_zero_p_n", 1),
        config.get_or("mean_zero_p_d", 64),
    )))
}

// -- (Mag, Mag, Mag) --

pub fn special_random_mag_triple_gen(config: &GenConfig) -> It<(Mag, Mag, Mag)> {
    Box::new(random_triples_from_single(striped_random_mags(
        EXAMPLE_SEED,
        config.get_or("mean_exponent_n", 64),
        config.get_or("mean_exponent_d", 1),
        config.get_or("mean_stripe_n", 16),
        config.get_or("mean_stripe_d", 1),
        config.get_or("mean_zero_p_n", 1),
        config.get_or("mean_zero_p_d", 64),
    )))
}

// -- (Mag, PrimitiveUnsigned) --

pub fn special_random_mag_unsigned_pair_gen(config: &GenConfig) -> It<(Mag, u64)> {
    Box::new(random_pairs(
        EXAMPLE_SEED,
        &|seed| {
            striped_random_mags(
                seed,
                config.get_or("mean_exponent_n", 64),
                config.get_or("mean_exponent_d", 1),
                config.get_or("mean_stripe_n", 16),
                config.get_or("mean_stripe_d", 1),
                config.get_or("mean_zero_p_n", 1),
                config.get_or("mean_zero_p_d", 64),
            )
        },
        &|seed| {
            striped_random_unsigneds(
                seed,
                config.get_or("mean_stripe_n", 32),
                config.get_or("mean_stripe_d", 1),
            )
        },
    ))
}

// The unsigned is positive.
pub fn special_random_mag_unsigned_pair_gen_var_1(config: &GenConfig) -> It<(Mag, u64)> {
    Box::new(random_pairs(
        EXAMPLE_SEED,
        &|seed| {
            striped_random_mags(
                seed,
                config.get_or("mean_exponent_n", 64),
                config.get_or("mean_exponent_d", 1),
                config.get_or("mean_stripe_n", 16),
                config.get_or("mean_stripe_d", 1),
                config.get_or("mean_zero_p_n", 1),
                config.get_or("mean_zero_p_d", 64),
            )
        },
        &|seed| {
            striped_random_positive_unsigneds(
                seed,
                config.get_or("mean_stripe_n", 32),
                config.get_or("mean_stripe_d", 1),
            )
        },
    ))
}

// -- Natural --

pub fn special_random_natural_gen(config: &GenConfig) -> It<Natural> {
    Box::new(striped_random_naturals(
        EXAMPLE_SEED,
        config.get_or("mean_stripe_n", 32),
        config.get_or("mean_stripe_d", 1),
        config.get_or("mean_bits_n", 64),
        config.get_or("mean_bits_d", 1),
    ))
}

pub fn special_random_natural_gen_var_1(config: &GenConfig) -> It<Natural> {
    Box::new(striped_random_positive_naturals(
        EXAMPLE_SEED,
        config.get_or("mean_stripe_n", 32),
        config.get_or("mean_stripe_d", 1),
        config.get_or("mean_bits_n", 64),
        config.get_or("mean_bits_d", 1),
    ))
}

struct SpecialRandomPositiveFloatNaturals<T: PrimitiveFloat> {
    exponents: GeometricRandomSignedRange<i64>,
    mantissas: StripedRandomUnsignedBitChunks<u64>,
    phantom: PhantomData<T>,
}

impl<T: PrimitiveFloat> Iterator for SpecialRandomPositiveFloatNaturals<T> {
    type Item = Natural;

    fn next(&mut self) -> Option<Natural> {
        let exponent = self.exponents.next().unwrap();
        let mut mantissa = self.mantissas.next().unwrap();
        if exponent != 0 {
            mantissa.set_bit(T::MANTISSA_WIDTH);
        } else if mantissa == 0 {
            mantissa = 1;
        }
        Some(Natural::from(mantissa) << exponent)
    }
}

fn special_random_positive_float_naturals<T: PrimitiveFloat>(
    seed: Seed,
    start_exponent: i64,
    mean_exponent_numerator: u64,
    mean_exponent_denominator: u64,
    mean_stripe_numerator: u64,
    mean_stripe_denominator: u64,
) -> SpecialRandomPositiveFloatNaturals<T> {
    SpecialRandomPositiveFloatNaturals {
        exponents: geometric_random_signed_range(
            seed.fork("exponents"),
            start_exponent,
            i64::power_of_2(T::EXPONENT_WIDTH - 1) - i64::wrapping_from(T::MANTISSA_WIDTH) - 1,
            mean_exponent_numerator,
            mean_exponent_denominator,
        ),
        mantissas: striped_random_unsigned_bit_chunks(
            seed.fork("mantissas"),
            T::MANTISSA_WIDTH + 1,
            mean_stripe_numerator,
            mean_stripe_denominator,
        ),
        phantom: PhantomData,
    }
}

pub fn special_random_natural_gen_var_2<T: PrimitiveFloat>(config: &GenConfig) -> It<Natural> {
    Box::new(with_special_value(
        EXAMPLE_SEED,
        Natural::ZERO,
        1,
        100,
        &|seed| {
            special_random_positive_float_naturals::<T>(
                seed,
                0,
                config.get_or("exponent_mean_n", 8),
                config.get_or("exponent_mean_d", 1),
                config.get_or("mean_stripe_n", 16),
                config.get_or("mean_stripe_d", 1),
            )
        },
    ))
}

pub fn special_random_natural_gen_var_3<T: for<'a> ExactFrom<&'a Natural> + PrimitiveFloat>(
    config: &GenConfig,
) -> It<Natural>
where
    Natural: ExactFrom<T>,
{
    Box::new(
        special_random_positive_float_naturals::<T>(
            EXAMPLE_SEED,
            1,
            config.get_or("exponent_mean_n", 8),
            config.get_or("exponent_mean_d", 1),
            config.get_or("mean_stripe_n", 16),
            config.get_or("mean_stripe_d", 1),
        )
        .filter_map(|a| {
            let b = Natural::exact_from(T::exact_from(&a).next_higher());
            let diff = b - &a;
            if diff.even() {
                // This happens almost always
                Some(a + (diff >> 1u32))
            } else {
                None
            }
        }),
    )
}

pub fn special_random_natural_gen_var_4<T: PrimitiveUnsigned>(config: &GenConfig) -> It<Natural>
where
    Natural: From<T>,
{
    Box::new(
        striped_random_unsigneds(
            EXAMPLE_SEED,
            config.get_or("mean_stripe_n", T::WIDTH >> 1),
            config.get_or("mean_stripe_d", 1),
        )
        .map(Natural::from),
    )
}

pub fn special_random_natural_gen_var_5<T: PrimitiveSigned>(config: &GenConfig) -> It<Natural>
where
    Natural: ExactFrom<T>,
{
    Box::new(
        striped_random_natural_signeds(
            EXAMPLE_SEED,
            config.get_or("mean_stripe_n", T::WIDTH >> 1),
            config.get_or("mean_stripe_d", 1),
        )
        .map(Natural::exact_from),
    )
}

pub fn special_random_natural_gen_var_6(config: &GenConfig) -> It<Natural> {
    Box::new(striped_random_natural_range_to_infinity(
        EXAMPLE_SEED,
        Natural::TWO,
        config.get_or("mean_stripe_n", 32),
        config.get_or("mean_stripe_d", 1),
        config.get_or("mean_bits_n", 64),
        config.get_or("mean_bits_d", 1),
    ))
}

#[allow(clippy::type_repetition_in_bounds)]
pub fn special_random_natural_gen_var_7<T: PrimitiveFloat>(config: &GenConfig) -> It<Natural>
where
    for<'a> T: ConvertibleFrom<&'a Natural>,
{
    Box::new(
        striped_random_natural_range_to_infinity(
            EXAMPLE_SEED,
            Natural::power_of_2(T::MANTISSA_WIDTH + 1) | Natural::ONE,
            config.get_or("mean_stripe_n", 32),
            config.get_or("mean_stripe_d", 1),
            config.get_or("mean_bits_n", Limb::WIDTH << 1),
            config.get_or("mean_bits_d", 1),
        )
        .filter(|n| !T::convertible_from(n)),
    )
}

pub fn special_random_natural_gen_var_8(config: &GenConfig) -> It<Natural> {
    Box::new(
        striped_random_naturals(
            EXAMPLE_SEED,
            config.get_or("mean_stripe_n", 32),
            config.get_or("mean_stripe_d", 1),
            config.get_or("mean_bits_n", 64),
            config.get_or("mean_bits_d", 1),
        )
        .map(|n| (n << 1u32) | Natural::ONE),
    )
}

pub fn special_random_natural_gen_var_10(config: &GenConfig) -> It<Natural> {
    Box::new(
        striped_random_naturals(
            EXAMPLE_SEED,
            config.get_or("mean_stripe_n", 32),
            config.get_or("mean_stripe_d", 1),
            config.get_or("mean_bits_n", 192),
            config.get_or("mean_bits_d", 1),
        )
        .map(|n| n | Natural::power_of_2(128) | Natural::ONE),
    )
}

pub fn special_random_natural_gen_var_11(config: &GenConfig) -> It<Natural> {
    Box::new(special_random_natural_gen_var_10(config).filter(Natural::is_probable_prime))
}

pub fn special_random_natural_gen_var_9(config: &GenConfig) -> It<Natural> {
    Box::new(
        striped_random_naturals(
            EXAMPLE_SEED,
            config.get_or("mean_stripe_n", 32),
            config.get_or("mean_stripe_d", 1),
            config.get_or("mean_bits_n", 64),
            config.get_or("mean_bits_d", 1),
        )
        .filter(Natural::is_probable_prime),
    )
}

// -- (Natural, bool) --

pub fn special_random_natural_bool_pair_gen(config: &GenConfig) -> It<(Natural, bool)> {
    Box::new(random_pairs(
        EXAMPLE_SEED,
        &|seed| {
            striped_random_naturals(
                seed,
                config.get_or("mean_stripe_n", 32),
                config.get_or("mean_stripe_d", 1),
                config.get_or("mean_bits_n", 64),
                config.get_or("mean_bits_d", 1),
            )
        },
        &random_bools,
    ))
}

// -- (Natural, Integer, Natural) --

pub fn special_random_natural_integer_natural_triple_gen(
    config: &GenConfig,
) -> It<(Natural, Integer, Natural)> {
    Box::new(random_triples_xyx(
        EXAMPLE_SEED,
        &|seed| {
            striped_random_naturals(
                seed,
                config.get_or("mean_stripe_n", 32),
                config.get_or("mean_stripe_d", 1),
                config.get_or("mean_bits_n", 64),
                config.get_or("mean_bits_d", 1),
            )
        },
        &|seed| {
            striped_random_integers(
                seed,
                config.get_or("mean_stripe_n", 32),
                config.get_or("mean_stripe_d", 1),
                config.get_or("mean_bits_n", 64),
                config.get_or("mean_bits_d", 1),
            )
        },
    ))
}

// -- (Natural, Natural) --

pub fn special_random_natural_pair_gen(config: &GenConfig) -> It<(Natural, Natural)> {
    Box::new(random_pairs_from_single(striped_random_naturals(
        EXAMPLE_SEED,
        config.get_or("mean_stripe_n", 32),
        config.get_or("mean_stripe_d", 1),
        config.get_or("mean_bits_n", 64),
        config.get_or("mean_bits_d", 1),
    )))
}

pub fn special_random_natural_pair_gen_var_1(config: &GenConfig) -> It<(Natural, Natural)> {
    Box::new(random_pairs(
        EXAMPLE_SEED,
        &|seed| {
            striped_random_naturals(
                seed,
                config.get_or("mean_stripe_n", 32),
                config.get_or("mean_stripe_d", 1),
                config.get_or("mean_bits_n", 64),
                config.get_or("mean_bits_d", 1),
            )
        },
        &|seed| {
            striped_random_natural_range_to_infinity(
                seed,
                Natural::TWO,
                config.get_or("mean_stripe_n", 32),
                config.get_or("mean_stripe_d", 1),
                config.get_or("mean_bits_n", 64),
                config.get_or("mean_bits_d", 1),
            )
        },
    ))
}

pub fn special_random_natural_pair_gen_var_2(config: &GenConfig) -> It<(Natural, Natural)> {
    Box::new(random_pairs(
        EXAMPLE_SEED,
        &|seed| {
            striped_random_positive_naturals(
                seed,
                config.get_or("mean_stripe_n", 32),
                config.get_or("mean_stripe_d", 1),
                config.get_or("mean_bits_n", 64),
                config.get_or("mean_bits_d", 1),
            )
        },
        &|seed| {
            striped_random_natural_range_to_infinity(
                seed,
                Natural::TWO,
                config.get_or("mean_stripe_n", 32),
                config.get_or("mean_stripe_d", 1),
                config.get_or("mean_bits_n", 64),
                config.get_or("mean_bits_d", 1),
            )
        },
    ))
}

pub fn special_random_natural_pair_gen_var_3(config: &GenConfig) -> It<(Natural, Natural)> {
    Box::new(
        random_triples_from_single(striped_random_naturals(
            EXAMPLE_SEED,
            config.get_or("mean_stripe_n", 32),
            config.get_or("mean_stripe_d", 1),
            config.get_or("mean_bits_n", 64),
            config.get_or("mean_bits_d", 1),
        ))
        .map(|(x, y, z)| (x * &y, y * z)),
    )
}

pub fn special_random_natural_pair_gen_var_4(config: &GenConfig) -> It<(Natural, Natural)> {
    Box::new(random_pairs(
        EXAMPLE_SEED,
        &|seed| {
            striped_random_naturals(
                seed,
                config.get_or("mean_stripe_n", 32),
                config.get_or("mean_stripe_d", 1),
                config.get_or("mean_bits_n", 64),
                config.get_or("mean_bits_d", 1),
            )
        },
        &|seed| {
            striped_random_positive_naturals(
                seed,
                config.get_or("mean_stripe_n", 32),
                config.get_or("mean_stripe_d", 1),
                config.get_or("mean_bits_n", 64),
                config.get_or("mean_bits_d", 1),
            )
        },
    ))
}

pub fn special_random_natural_pair_gen_var_5(config: &GenConfig) -> It<(Natural, Natural)> {
    Box::new(
        random_pairs(
            EXAMPLE_SEED,
            &|seed| {
                striped_random_naturals(
                    seed,
                    config.get_or("mean_stripe_n", 32),
                    config.get_or("mean_stripe_d", 1),
                    config.get_or("mean_bits_n", 64),
                    config.get_or("mean_bits_d", 1),
                )
            },
            &|seed| {
                striped_random_positive_naturals(
                    seed,
                    config.get_or("mean_stripe_n", 32),
                    config.get_or("mean_stripe_d", 1),
                    config.get_or("mean_bits_n", 64),
                    config.get_or("mean_bits_d", 1),
                )
            },
        )
        .map(|(x, y)| (x * &y, y)),
    )
}

pub fn special_random_natural_pair_gen_var_6(config: &GenConfig) -> It<(Natural, Natural)> {
    Box::new(
        random_pairs(
            EXAMPLE_SEED,
            &|seed| {
                striped_random_naturals(
                    seed,
                    config.get_or("mean_stripe_n", 32),
                    config.get_or("mean_stripe_d", 1),
                    config.get_or("mean_bits_n", 64),
                    config.get_or("mean_bits_d", 1),
                )
            },
            &|seed| {
                striped_random_positive_naturals(
                    seed,
                    config.get_or("mean_stripe_n", 32),
                    config.get_or("mean_stripe_d", 1),
                    config.get_or("mean_bits_n", 64),
                    config.get_or("mean_bits_d", 1),
                )
            },
        )
        .filter(|(x, y)| !x.divisible_by(y)),
    )
}

pub fn special_random_natural_pair_gen_var_7(config: &GenConfig) -> It<(Natural, Natural)> {
    Box::new(random_ordered_unique_pairs(striped_random_naturals(
        EXAMPLE_SEED,
        config.get_or("mean_stripe_n", 32),
        config.get_or("mean_stripe_d", 1),
        config.get_or("mean_bits_n", 64),
        config.get_or("mean_bits_d", 1),
    )))
}

pub fn special_random_natural_pair_gen_var_8(config: &GenConfig) -> It<(Natural, Natural)> {
    Box::new(random_pairs_from_single(striped_random_positive_naturals(
        EXAMPLE_SEED,
        config.get_or("mean_stripe_n", 32),
        config.get_or("mean_stripe_d", 1),
        config.get_or("mean_bits_n", 64),
        config.get_or("mean_bits_d", 1),
    )))
}

pub fn special_random_natural_pair_gen_var_9(config: &GenConfig) -> It<(Natural, Natural)> {
    // TODO
    Box::new(
        random_pairs_from_single(striped_random_naturals(
            EXAMPLE_SEED,
            config.get_or("mean_stripe_n", 32),
            config.get_or("mean_stripe_d", 1),
            config.get_or("mean_bits_n", 64),
            config.get_or("mean_bits_d", 1),
        ))
        .filter(|(x, y)| x >= y),
    )
}

pub fn special_random_natural_pair_gen_var_10(config: &GenConfig) -> It<(Natural, Natural)> {
    Box::new(random_pairs(
        EXAMPLE_SEED,
        &|seed| {
            striped_random_natural_range_to_infinity(
                seed,
                Natural::power_of_2(Limb::WIDTH),
                config.get_or("mean_stripe_n", 32),
                config.get_or("mean_stripe_d", 1),
                config.get_or("mean_bits_n", 64 + Limb::WIDTH),
                config.get_or("mean_bits_d", 1),
            )
        },
        &|seed| {
            striped_random_natural_range_to_infinity(
                seed,
                Natural::TWO,
                config.get_or("mean_stripe_n", 32),
                config.get_or("mean_stripe_d", 1),
                config.get_or("mean_bits_n", 64),
                config.get_or("mean_bits_d", 1),
            )
        },
    ))
}

pub fn special_random_natural_pair_gen_var_11(config: &GenConfig) -> It<(Natural, Natural)> {
    Box::new(random_ordered_unique_pairs(
        striped_random_positive_naturals(
            EXAMPLE_SEED,
            config.get_or("mean_stripe_n", 32),
            config.get_or("mean_stripe_d", 1),
            config.get_or("mean_bits_n", 64),
            config.get_or("mean_bits_d", 1),
        ),
    ))
}

pub fn special_random_natural_pair_gen_var_12(config: &GenConfig) -> It<(Natural, Natural)> {
    Box::new(
        random_pairs_from_single(striped_random_naturals(
            EXAMPLE_SEED,
            config.get_or("mean_stripe_n", 32),
            config.get_or("mean_stripe_d", 1),
            config.get_or("mean_bits_n", 64),
            config.get_or("mean_bits_d", 1),
        ))
        .map(|(a, n)| (a, (n << 1u32) | Natural::ONE)),
    )
}

pub fn special_random_natural_pair_gen_var_13(config: &GenConfig) -> It<(Natural, Natural)> {
    Box::new(
        random_pairs_from_single(
            striped_random_naturals(
                EXAMPLE_SEED,
                config.get_or("mean_stripe_n", 32),
                config.get_or("mean_stripe_d", 1),
                config.get_or("mean_bits_n", 64),
                config.get_or("mean_bits_d", 1),
            )
            .map(|n| (n << 1u32) | Natural::ONE),
        )
        .filter(|(x, y)| x.coprime_with(y)),
    )
}

pub fn special_random_natural_pair_gen_var_14(config: &GenConfig) -> It<(Natural, Natural)> {
    Box::new(
        random_pairs_from_single(striped_random_naturals(
            EXAMPLE_SEED,
            config.get_or("mean_stripe_n", 32),
            config.get_or("mean_stripe_d", 1),
            config.get_or("mean_bits_n", 64),
            config.get_or("mean_bits_d", 1),
        ))
        .filter(|(x, y)| x.coprime_with(y)),
    )
}

pub fn special_random_natural_pair_gen_var_15(config: &GenConfig) -> It<(Natural, Natural)> {
    Box::new(random_pairs(
        EXAMPLE_SEED,
        &|seed| {
            striped_random_naturals(
                seed,
                config.get_or("mean_stripe_n", 32),
                config.get_or("mean_stripe_d", 1),
                config.get_or("mean_bits_n", 64),
                config.get_or("mean_bits_d", 1),
            )
        },
        &|seed| {
            geometric_random_unsigneds::<Limb>(
                seed,
                config.get_or("mean_small_n", 64),
                config.get_or("mean_small_d", 1),
            )
            .map(Natural::from)
        },
    ))
}

pub fn special_random_natural_pair_gen_var_16(config: &GenConfig) -> It<(Natural, Natural)> {
    Box::new(
        random_pairs_from_single(striped_random_naturals(
            EXAMPLE_SEED,
            config.get_or("mean_stripe_n", 32),
            config.get_or("mean_stripe_d", 1),
            config.get_or("mean_bits_n", 64),
            config.get_or("mean_bits_d", 1),
        ))
        .filter(|(_, y): &(Natural, Natural)| *y > 1u32),
    )
}

// -- (Natural, Natural, bool) --

pub fn special_random_natural_natural_bool_triple_gen_var_1(
    config: &GenConfig,
) -> It<(Natural, Natural, bool)> {
    Box::new(random_triples(
        EXAMPLE_SEED,
        &|seed| {
            striped_random_naturals(
                seed,
                config.get_or("mean_stripe_n", 32),
                config.get_or("mean_stripe_d", 1),
                config.get_or("mean_bits_n", 64),
                config.get_or("mean_bits_d", 1),
            )
        },
        &|seed| {
            striped_random_positive_naturals(
                seed,
                config.get_or("mean_stripe_n", 32),
                config.get_or("mean_stripe_d", 1),
                config.get_or("mean_bits_n", 64),
                config.get_or("mean_bits_d", 1),
            )
        },
        &random_bools,
    ))
}

// -- (Natural, Natural, Natural) --

pub fn special_random_natural_triple_gen(config: &GenConfig) -> It<(Natural, Natural, Natural)> {
    Box::new(random_triples_from_single(striped_random_naturals(
        EXAMPLE_SEED,
        config.get_or("mean_stripe_n", 32),
        config.get_or("mean_stripe_d", 1),
        config.get_or("mean_bits_n", 64),
        config.get_or("mean_bits_d", 1),
    )))
}

pub fn special_random_natural_quadruple_gen(
    config: &GenConfig,
) -> It<(Natural, Natural, Natural, Natural)> {
    Box::new(random_quadruples_from_single(striped_random_naturals(
        EXAMPLE_SEED,
        config.get_or("mean_stripe_n", 32),
        config.get_or("mean_stripe_d", 1),
        config.get_or("mean_bits_n", 64),
        config.get_or("mean_bits_d", 1),
    )))
}

pub fn special_random_natural_triple_gen_var_1(
    config: &GenConfig,
) -> It<(Natural, Natural, Natural)> {
    Box::new(
        random_triples_from_single(striped_random_naturals(
            EXAMPLE_SEED,
            config.get_or("mean_stripe_n", 32),
            config.get_or("mean_stripe_d", 1),
            config.get_or("mean_bits_n", 64),
            config.get_or("mean_bits_d", 1),
        ))
        .map(|(x, y, m)| ((&y).add_mul(&x, &m), y, m)),
    )
}

pub fn special_random_natural_triple_gen_var_2(
    config: &GenConfig,
) -> It<(Natural, Natural, Natural)> {
    Box::new(
        random_triples_from_single(striped_random_naturals(
            EXAMPLE_SEED,
            config.get_or("mean_stripe_n", 32),
            config.get_or("mean_stripe_d", 1),
            config.get_or("mean_bits_n", 64),
            config.get_or("mean_bits_d", 1),
        ))
        .filter(|(x, y, m)| !x.eq_mod(y, m)),
    )
}

pub fn special_random_natural_triple_gen_var_3(
    config: &GenConfig,
) -> It<(Natural, Natural, Natural)> {
    Box::new(
        random_triples_from_single(striped_random_naturals(
            EXAMPLE_SEED,
            config.get_or("mean_stripe_n", 32),
            config.get_or("mean_stripe_d", 1),
            config.get_or("mean_bits_n", 64),
            config.get_or("mean_bits_d", 1),
        ))
        .map(|(x, y, z)| {
            let z = max(&x, &y) + z + Natural::ONE;
            (x, y, z)
        }),
    )
}

pub fn special_random_natural_triple_gen_var_11(
    config: &GenConfig,
) -> It<(Natural, Natural, Natural)> {
    Box::new(
        special_random_natural_triple_gen_var_3(config).filter_map(natural_discrete_log_triple),
    )
}

pub fn special_random_natural_triple_gen_var_10(
    config: &GenConfig,
) -> It<(Natural, Natural, Natural)> {
    Box::new(
        random_triples_from_single(striped_random_naturals(
            EXAMPLE_SEED,
            config.get_or("mean_stripe_n", 32),
            config.get_or("mean_stripe_d", 1),
            config.get_or("mean_bits_n", 64),
            config.get_or("mean_bits_d", 1),
        ))
        .map(|(a, e, l): (Natural, Natural, Natural)| {
            let r2 = &a + e;
            (a, r2, l)
        }),
    )
}

pub fn special_random_natural_triple_gen_var_4(
    config: &GenConfig,
) -> It<(Natural, Natural, Natural)> {
    Box::new(random_triples_xxy(
        EXAMPLE_SEED,
        &|seed| {
            striped_random_naturals(
                seed,
                config.get_or("mean_stripe_n", 32),
                config.get_or("mean_stripe_d", 1),
                config.get_or("mean_bits_n", 64),
                config.get_or("mean_bits_d", 1),
            )
        },
        &|seed| {
            striped_random_positive_naturals(
                seed,
                config.get_or("mean_stripe_n", 32),
                config.get_or("mean_stripe_d", 1),
                config.get_or("mean_bits_n", 64),
                config.get_or("mean_bits_d", 1),
            )
        },
    ))
}

pub fn special_random_natural_triple_gen_var_5(
    config: &GenConfig,
) -> It<(Natural, Natural, Natural)> {
    Box::new(
        random_triples_from_single(striped_random_naturals(
            EXAMPLE_SEED,
            config.get_or("mean_stripe_n", 32),
            config.get_or("mean_stripe_d", 1),
            config.get_or("mean_bits_n", 64),
            config.get_or("mean_bits_d", 1),
        ))
        .map(|(x, y, mut z)| {
            z += &x;
            z += Natural::ONE;
            (x, y, z)
        }),
    )
}

pub fn special_random_natural_triple_gen_var_6(
    config: &GenConfig,
) -> It<(Natural, Natural, Natural)> {
    Box::new(random_triples_from_single(
        striped_random_positive_naturals(
            EXAMPLE_SEED,
            config.get_or("mean_stripe_n", 32),
            config.get_or("mean_stripe_d", 1),
            config.get_or("mean_bits_n", 64),
            config.get_or("mean_bits_d", 1),
        ),
    ))
}

pub fn special_random_natural_triple_gen_var_7(
    config: &GenConfig,
) -> It<(Natural, Natural, Natural)> {
    Box::new(
        random_triples_from_single(striped_random_naturals(
            EXAMPLE_SEED,
            config.get_or("mean_stripe_n", 32),
            config.get_or("mean_stripe_d", 1),
            config.get_or("mean_bits_n", 64),
            config.get_or("mean_bits_d", 1),
        ))
        .map(|(x, y, z)| (x.add_mul(&y, &z), y, z)),
    )
}

pub fn special_random_natural_triple_gen_var_8(
    config: &GenConfig,
) -> It<(Natural, Natural, Natural)> {
    Box::new(
        random_triples_from_single(striped_random_naturals(
            EXAMPLE_SEED,
            config.get_or("mean_stripe_n", 32),
            config.get_or("mean_stripe_d", 1),
            config.get_or("mean_bits_n", 64),
            config.get_or("mean_bits_d", 1),
        ))
        .map(|(a, b, n)| (a, b, (n << 1u32) | Natural::ONE)),
    )
}

pub fn special_random_natural_triple_gen_var_9(
    config: &GenConfig,
) -> It<(Natural, Natural, Natural)> {
    Box::new(
        random_triples_from_single(striped_random_naturals(
            EXAMPLE_SEED,
            config.get_or("mean_stripe_n", 32),
            config.get_or("mean_stripe_d", 1),
            config.get_or("mean_bits_n", 64),
            config.get_or("mean_bits_d", 1),
        ))
        .map(|(a, m, n)| (a, (m << 1u32) | Natural::ONE, (n << 1u32) | Natural::ONE)),
    )
}

// -- (Natural, Natural, Natural, Natural) --

pub fn special_random_natural_quadruple_gen_var_1(
    config: &GenConfig,
) -> It<(Natural, Natural, Natural, Natural)> {
    Box::new(
        random_quadruples_from_single(striped_random_naturals(
            EXAMPLE_SEED,
            config.get_or("mean_stripe_n", 32),
            config.get_or("mean_stripe_d", 1),
            config.get_or("mean_bits_n", 64),
            config.get_or("mean_bits_d", 1),
        ))
        .filter_map(|(x, y, z, w)| {
            let ranking = [(&x, 0), (&y, 1), (&z, 2), (&w, 3)];
            let (hi, next_hi) = get_two_highest(&ranking);
            if hi.0 == next_hi.0 {
                None
            } else {
                Some(match hi.1 {
                    0 => (y, z, w, x),
                    1 => (x, z, w, y),
                    2 => (x, y, w, z),
                    _ => (x, y, z, w),
                })
            }
        }),
    )
}

pub fn special_random_natural_natural_natural_unsigned_natural_quintuple_gen_var_1(
    config: &GenConfig,
) -> It<(Natural, Natural, Natural, u64, Natural)> {
    Box::new(
        special_random_natural_quadruple_gen_var_1(config)
            .zip(geometric_random_unsigneds::<u64>(
                EXAMPLE_SEED.fork("bits"),
                config.get_or("mean_small_n", 64),
                config.get_or("mean_small_d", 1),
            ))
            .map(|((x, y, z, m), bits)| (x, y, z, bits, m)),
    )
}

pub fn special_random_natural_quadruple_gen_var_2(
    config: &GenConfig,
) -> It<(Natural, Natural, Natural, Natural)> {
    Box::new(
        random_quadruples_from_single(striped_random_naturals(
            EXAMPLE_SEED,
            config.get_or("mean_stripe_n", 32),
            config.get_or("mean_stripe_d", 1),
            config.get_or("mean_bits_n", 64),
            config.get_or("mean_bits_d", 1),
        ))
        .map(|(x, y, z, mut w)| {
            w += max!(&x, &y);
            w += Natural::ONE;
            (x, y, z, w)
        }),
    )
}

pub fn special_random_natural_quadruple_gen_var_3(
    config: &GenConfig,
) -> It<(Natural, Natural, Natural, Natural)> {
    Box::new(
        random_quadruples_from_single(striped_random_naturals(
            EXAMPLE_SEED,
            config.get_or("mean_stripe_n", 32),
            config.get_or("mean_stripe_d", 1),
            config.get_or("mean_bits_n", 64),
            config.get_or("mean_bits_d", 1),
        ))
        .map(|(x, y, z, mut w)| {
            w += &x;
            w += Natural::ONE;
            (x, y, z, w)
        }),
    )
}

pub fn special_random_natural_quadruple_gen_var_4(
    config: &GenConfig,
) -> It<(Natural, Natural, Natural, Natural)> {
    Box::new(
        special_random_natural_quadruple_gen(config)
            .filter(|(x, y, z, w)| Natural::cmp_products(x, y, z, w) != Less),
    )
}

pub fn special_random_natural_quadruple_gen_var_5(
    config: &GenConfig,
) -> It<(Natural, Natural, Natural, Natural)> {
    Box::new(
        random_quadruples_from_single(striped_random_naturals(
            EXAMPLE_SEED,
            config.get_or("mean_stripe_n", 32),
            config.get_or("mean_stripe_d", 1),
            config.get_or("mean_bits_n", 64),
            config.get_or("mean_bits_d", 1),
        ))
        .map(|(a, e1, b, e2)| {
            let m1 = &a + e1 + Natural::ONE;
            let m2 = &b + e2 + Natural::ONE;
            (a, m1, b, m2)
        }),
    )
}

// -- (Natural, Natural, Natural, PrimitiveUnsigned) --

pub fn special_random_natural_natural_natural_unsigned_quadruple_gen_var_1<T: PrimitiveUnsigned>(
    config: &GenConfig,
) -> It<(Natural, Natural, Natural, T)> {
    Box::new(random_quadruples_xxxy(
        EXAMPLE_SEED,
        &|seed| {
            striped_random_naturals(
                seed,
                config.get_or("mean_stripe_n", 32),
                config.get_or("mean_stripe_d", 1),
                config.get_or("mean_bits_n", 64),
                config.get_or("mean_bits_d", 1),
            )
        },
        &|seed| {
            geometric_random_unsigneds(
                seed,
                config.get_or("mean_small_n", 64),
                config.get_or("mean_small_d", 1),
            )
        },
    ))
}

pub fn special_random_natural_natural_natural_unsigned_quadruple_gen_var_2(
    config: &GenConfig,
) -> It<(Natural, Natural, Natural, u64)> {
    Box::new(
        random_quadruples_xxxy(
            EXAMPLE_SEED,
            &|seed| {
                striped_random_naturals(
                    seed,
                    config.get_or("mean_stripe_n", 32),
                    config.get_or("mean_stripe_d", 1),
                    config.get_or("mean_bits_n", 64),
                    config.get_or("mean_bits_d", 1),
                )
            },
            &|seed| {
                geometric_random_unsigneds(
                    seed,
                    config.get_or("mean_small_n", 64),
                    config.get_or("mean_small_d", 1),
                )
            },
        )
        .map(|(x, y, z, mut m)| {
            m += max!(
                x.significant_bits(),
                y.significant_bits(),
                z.significant_bits()
            );
            (x, y, z, m)
        }),
    )
}

pub fn special_random_natural_natural_natural_unsigned_unsigned_quintuple_gen_var_1(
    config: &GenConfig,
) -> It<(Natural, Natural, Natural, u64, u64)> {
    Box::new(
        special_random_natural_natural_natural_unsigned_quadruple_gen_var_2(config)
            .zip(geometric_random_unsigneds::<u64>(
                EXAMPLE_SEED.fork("bits"),
                config.get_or("mean_small_n", 64),
                config.get_or("mean_small_d", 1),
            ))
            .map(|((x, y, z, pow), bits)| (x, y, z, bits, pow)),
    )
}

pub fn special_random_natural_natural_natural_unsigned_quadruple_gen_var_3(
    config: &GenConfig,
) -> It<(Natural, Natural, Natural, u64)> {
    Box::new(
        random_quadruples_xxxy(
            EXAMPLE_SEED,
            &|seed| {
                striped_random_naturals(
                    seed,
                    config.get_or("mean_stripe_n", 32),
                    config.get_or("mean_stripe_d", 1),
                    config.get_or("mean_bits_n", 64),
                    config.get_or("mean_bits_d", 1),
                )
            },
            &|seed| {
                geometric_random_unsigneds(
                    seed,
                    config.get_or("mean_small_n", 64),
                    config.get_or("mean_small_d", 1),
                )
            },
        )
        .map(|(x, y, z, mut m)| {
            m += max(x.significant_bits(), y.significant_bits());
            (x, y, z, m)
        }),
    )
}

pub fn special_random_natural_natural_natural_unsigned_quadruple_gen_var_4(
    config: &GenConfig,
) -> It<(Natural, Natural, Natural, u64)> {
    Box::new(
        random_quadruples_xxxy(
            EXAMPLE_SEED,
            &|seed| {
                striped_random_naturals(
                    seed,
                    config.get_or("mean_stripe_n", 32),
                    config.get_or("mean_stripe_d", 1),
                    config.get_or("mean_bits_n", 64),
                    config.get_or("mean_bits_d", 1),
                )
            },
            &|seed| {
                geometric_random_unsigneds(
                    seed,
                    config.get_or("mean_small_n", 64),
                    config.get_or("mean_small_d", 1),
                )
            },
        )
        .map(|(x, y, z, mut m)| {
            m += x.significant_bits();
            (x, y, z, m)
        }),
    )
}

// -- (Natural, Natural, PrimitiveFloat) --

pub fn special_random_natural_natural_primitive_float_triple_gen<T: PrimitiveFloat>(
    config: &GenConfig,
) -> It<(Natural, Natural, T)> {
    Box::new(random_triples_xxy(
        EXAMPLE_SEED,
        &|seed| {
            striped_random_naturals(
                seed,
                config.get_or("mean_stripe_n", 32),
                config.get_or("mean_stripe_d", 1),
                config.get_or("mean_bits_n", 64),
                config.get_or("mean_bits_d", 1),
            )
        },
        &random_primitive_floats,
    ))
}

// -- (Natural, Natural, PrimitiveUnsigned) --

pub fn special_random_natural_natural_unsigned_triple_gen<T: PrimitiveUnsigned>(
    config: &GenConfig,
) -> It<(Natural, Natural, T)> {
    Box::new(random_triples_xxy(
        EXAMPLE_SEED,
        &|seed| {
            striped_random_naturals(
                seed,
                config.get_or("mean_stripe_n", 32),
                config.get_or("mean_stripe_d", 1),
                config.get_or("mean_bits_n", 64),
                config.get_or("mean_bits_d", 1),
            )
        },
        &|seed| {
            striped_random_unsigneds(
                seed,
                config.get_or("mean_stripe_n", 32),
                config.get_or("mean_stripe_d", 1),
            )
        },
    ))
}

// -- (Natural, Natural, PrimitiveSigned) --

pub fn special_random_natural_natural_signed_triple_gen<T: PrimitiveSigned>(
    config: &GenConfig,
) -> It<(Natural, Natural, T)> {
    Box::new(random_triples_xxy(
        EXAMPLE_SEED,
        &|seed| {
            striped_random_naturals(
                seed,
                config.get_or("mean_stripe_n", 32),
                config.get_or("mean_stripe_d", 1),
                config.get_or("mean_bits_n", 64),
                config.get_or("mean_bits_d", 1),
            )
        },
        &|seed| {
            striped_random_signeds(
                seed,
                config.get_or("mean_stripe_n", 32),
                config.get_or("mean_stripe_d", 1),
            )
        },
    ))
}

pub fn special_random_natural_natural_signed_triple_gen_var_1<T: PrimitiveSigned>(
    config: &GenConfig,
) -> It<(Natural, Natural, T)> {
    reshape_2_1_to_3(Box::new(random_pairs(
        EXAMPLE_SEED,
        &|seed| {
            random_ordered_unique_pairs(striped_random_naturals(
                seed,
                config.get_or("mean_stripe_n", 32),
                config.get_or("mean_stripe_d", 1),
                config.get_or("mean_bits_n", 64),
                config.get_or("mean_bits_d", 1),
            ))
        },
        &|seed| {
            geometric_random_signeds(
                seed,
                config.get_or("mean_small_n", 64),
                config.get_or("mean_small_d", 1),
            )
        },
    )))
}

// -- (Natural, Natural, PrimitiveUnsigned) --

pub fn special_random_natural_natural_unsigned_triple_gen_var_1<T: PrimitiveUnsigned>(
    config: &GenConfig,
) -> It<(Natural, Natural, T)> {
    Box::new(random_triples_xxy(
        EXAMPLE_SEED,
        &|seed| {
            striped_random_naturals(
                seed,
                config.get_or("mean_stripe_n", 32),
                config.get_or("mean_stripe_d", 1),
                config.get_or("mean_bits_n", 64),
                config.get_or("mean_bits_d", 1),
            )
        },
        &|seed| {
            geometric_random_unsigneds(
                seed,
                config.get_or("mean_small_n", 64),
                config.get_or("mean_small_d", 1),
            )
        },
    ))
}

pub fn special_random_natural_natural_unsigned_triple_gen_var_2<T: PrimitiveUnsigned>(
    config: &GenConfig,
) -> It<(Natural, Natural, T)>
where
    Natural: Shl<T, Output = Natural>,
{
    Box::new(
        random_triples_xxy(
            EXAMPLE_SEED,
            &|seed| {
                striped_random_naturals(
                    seed,
                    config.get_or("mean_stripe_n", 32),
                    config.get_or("mean_stripe_d", 1),
                    config.get_or("mean_bits_n", 64),
                    config.get_or("mean_bits_d", 1),
                )
            },
            &|seed| {
                geometric_random_unsigneds(
                    seed,
                    config.get_or("mean_small_n", 64),
                    config.get_or("mean_small_d", 1),
                )
            },
        )
        .map(|(x, y, pow)| ((x << pow) + &y, y, pow)),
    )
}

pub fn special_random_natural_natural_unsigned_triple_gen_var_3<T: PrimitiveUnsigned>(
    config: &GenConfig,
) -> It<(Natural, Natural, T)> {
    Box::new(
        random_triples_xxy(
            EXAMPLE_SEED,
            &|seed| {
                striped_random_naturals(
                    seed,
                    config.get_or("mean_stripe_n", 32),
                    config.get_or("mean_stripe_d", 1),
                    config.get_or("mean_bits_n", 64),
                    config.get_or("mean_bits_d", 1),
                )
            },
            &|seed| {
                geometric_random_unsigneds::<T>(
                    seed,
                    config.get_or("mean_small_n", 64),
                    config.get_or("mean_small_d", 1),
                )
            },
        )
        .filter(|&(ref x, ref y, pow)| !x.eq_mod_power_of_2(y, pow.exact_into())),
    )
}

pub fn special_random_natural_natural_unsigned_triple_gen_var_4(
    config: &GenConfig,
) -> It<(Natural, Natural, u64)> {
    Box::new(
        random_triples_xxy(
            EXAMPLE_SEED,
            &|seed| {
                striped_random_naturals(
                    seed,
                    config.get_or("mean_stripe_n", 32),
                    config.get_or("mean_stripe_d", 1),
                    config.get_or("mean_bits_n", 64),
                    config.get_or("mean_bits_d", 1),
                )
            },
            &|seed| {
                geometric_random_unsigneds(
                    seed,
                    config.get_or("mean_small_n", 64),
                    config.get_or("mean_small_d", 1),
                )
            },
        )
        .map(|(x, y, mut m)| {
            m += max(x.significant_bits(), y.significant_bits());
            (x, y, m)
        }),
    )
}

pub fn special_random_natural_natural_unsigned_triple_gen_var_5(
    config: &GenConfig,
) -> It<(Natural, Natural, u64)> {
    Box::new(
        random_triples_xxy(
            EXAMPLE_SEED,
            &|seed| {
                striped_random_naturals(
                    seed,
                    config.get_or("mean_stripe_n", 32),
                    config.get_or("mean_stripe_d", 1),
                    config.get_or("mean_bits_n", 64),
                    config.get_or("mean_bits_d", 1),
                )
            },
            &|seed| {
                geometric_random_unsigneds(
                    seed,
                    config.get_or("mean_small_n", 64),
                    config.get_or("mean_small_d", 1),
                )
            },
        )
        .map(|(x, y, mut m)| {
            m += x.significant_bits();
            (x, y, m)
        }),
    )
}

pub fn special_random_natural_natural_unsigned_triple_gen_var_6<T: PrimitiveUnsigned>(
    config: &GenConfig,
) -> It<(Natural, Natural, T)> {
    reshape_2_1_to_3(Box::new(random_pairs(
        EXAMPLE_SEED,
        &|seed| {
            random_ordered_unique_pairs(striped_random_naturals(
                seed,
                config.get_or("mean_stripe_n", 32),
                config.get_or("mean_stripe_d", 1),
                config.get_or("mean_bits_n", 64),
                config.get_or("mean_bits_d", 1),
            ))
        },
        &|seed| {
            geometric_random_unsigneds(
                seed,
                config.get_or("mean_small_n", 64),
                config.get_or("mean_small_d", 1),
            )
        },
    )))
}

// -- (Natural, Natural, RoundingMode) --

pub fn special_random_natural_natural_rounding_mode_triple_gen_var_1(
    config: &GenConfig,
) -> It<(Natural, Natural, RoundingMode)> {
    Box::new(
        random_triples(
            EXAMPLE_SEED,
            &|seed| {
                striped_random_naturals(
                    seed,
                    config.get_or("mean_stripe_n", 32),
                    config.get_or("mean_stripe_d", 1),
                    config.get_or("mean_bits_n", 64),
                    config.get_or("mean_bits_d", 1),
                )
            },
            &|seed| {
                striped_random_positive_naturals(
                    seed,
                    config.get_or("mean_stripe_n", 32),
                    config.get_or("mean_stripe_d", 1),
                    config.get_or("mean_bits_n", 64),
                    config.get_or("mean_bits_d", 1),
                )
            },
            &random_rounding_modes,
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

pub fn special_random_natural_natural_rounding_mode_triple_gen_var_2(
    config: &GenConfig,
) -> It<(Natural, Natural, RoundingMode)> {
    Box::new(
        random_triples(
            EXAMPLE_SEED,
            &|seed| {
                striped_random_naturals(
                    seed,
                    config.get_or("mean_stripe_n", 32),
                    config.get_or("mean_stripe_d", 1),
                    config.get_or("mean_bits_n", 64),
                    config.get_or("mean_bits_d", 1),
                )
            },
            &|seed| {
                striped_random_positive_naturals(
                    seed,
                    config.get_or("mean_stripe_n", 32),
                    config.get_or("mean_stripe_d", 1),
                    config.get_or("mean_bits_n", 64),
                    config.get_or("mean_bits_d", 1),
                )
            },
            &random_rounding_modes,
        )
        .filter_map(|(x, y, rm)| round_to_multiple_natural_filter_map(x, y, rm)),
    )
}

pub fn special_random_natural_natural_rounding_mode_triple_gen_var_3(
    config: &GenConfig,
) -> It<(Natural, Natural, RoundingMode)> {
    Box::new(
        random_triples_xxy(
            EXAMPLE_SEED,
            &|seed| {
                striped_random_naturals(
                    seed,
                    config.get_or("mean_stripe_n", 32),
                    config.get_or("mean_stripe_d", 1),
                    config.get_or("mean_bits_n", 64),
                    config.get_or("mean_bits_d", 1),
                )
            },
            &random_rounding_modes,
        )
        .filter(|(x, y, rm)| *rm != Exact || x.even() == y.even()),
    )
}

// -- (Natural, PrimitiveFloat) --

pub fn special_random_natural_primitive_float_pair_gen<T: PrimitiveFloat>(
    config: &GenConfig,
) -> It<(Natural, T)> {
    Box::new(random_pairs(
        EXAMPLE_SEED,
        &|seed| {
            striped_random_naturals(
                seed,
                config.get_or("mean_stripe_n", 32),
                config.get_or("mean_stripe_d", 1),
                config.get_or("mean_bits_n", 64),
                config.get_or("mean_bits_d", 1),
            )
        },
        &random_primitive_floats,
    ))
}

// -- (Natural, PrimitiveFloat, PrimitiveFloat) --

pub fn special_random_natural_primitive_float_primitive_float_triple_gen<T: PrimitiveFloat>(
    config: &GenConfig,
) -> It<(Natural, T, T)> {
    Box::new(random_triples_xyy(
        EXAMPLE_SEED,
        &|seed| {
            striped_random_naturals(
                seed,
                config.get_or("mean_stripe_n", 32),
                config.get_or("mean_stripe_d", 1),
                config.get_or("mean_bits_n", 64),
                config.get_or("mean_bits_d", 1),
            )
        },
        &random_primitive_floats,
    ))
}

// -- (Natural, PrimitiveSigned) --

pub fn special_random_natural_signed_pair_gen<T: PrimitiveSigned>(
    config: &GenConfig,
) -> It<(Natural, T)> {
    Box::new(random_pairs(
        EXAMPLE_SEED,
        &|seed| {
            striped_random_naturals(
                seed,
                config.get_or("mean_stripe_n", 32),
                config.get_or("mean_stripe_d", 1),
                config.get_or("mean_bits_n", 64),
                config.get_or("mean_bits_d", 1),
            )
        },
        &|seed| {
            striped_random_signeds(
                seed,
                config.get_or("mean_stripe_n", 32),
                config.get_or("mean_stripe_d", 1),
            )
        },
    ))
}

pub fn special_random_natural_signed_pair_gen_var_1<T: PrimitiveSigned>(
    config: &GenConfig,
) -> It<(Natural, T)> {
    Box::new(random_pairs(
        EXAMPLE_SEED,
        &|seed| {
            striped_random_naturals(
                seed,
                config.get_or("mean_stripe_n", 32),
                config.get_or("mean_stripe_d", 1),
                config.get_or("mean_bits_n", 64),
                config.get_or("mean_bits_d", 1),
            )
        },
        &|seed| {
            striped_random_natural_signeds(
                seed,
                config.get_or("mean_stripe_n", 32),
                config.get_or("mean_stripe_d", 1),
            )
        },
    ))
}

pub fn special_random_natural_signed_pair_gen_var_2<T: PrimitiveSigned>(
    config: &GenConfig,
) -> It<(Natural, T)> {
    Box::new(random_pairs(
        EXAMPLE_SEED,
        &|seed| {
            striped_random_naturals(
                seed,
                config.get_or("mean_stripe_n", 32),
                config.get_or("mean_stripe_d", 1),
                config.get_or("mean_bits_n", 64),
                config.get_or("mean_bits_d", 1),
            )
        },
        &|seed| {
            geometric_random_signeds(
                seed,
                config.get_or("mean_small_n", 64),
                config.get_or("mean_small_d", 1),
            )
        },
    ))
}

pub fn special_random_natural_signed_pair_gen_var_3<T: PrimitiveSigned>(
    config: &GenConfig,
) -> It<(Natural, T)> {
    Box::new(random_pairs(
        EXAMPLE_SEED,
        &|seed| {
            striped_random_positive_naturals(
                seed,
                config.get_or("mean_stripe_n", 32),
                config.get_or("mean_stripe_d", 1),
                config.get_or("mean_bits_n", 64),
                config.get_or("mean_bits_d", 1),
            )
        },
        &|seed| {
            striped_random_signeds(
                seed,
                config.get_or("mean_stripe_n", 32),
                config.get_or("mean_stripe_d", 1),
            )
        },
    ))
}

struct NaturalBitsMultipleOfLimbBitsGenerator {
    bit_source: StripedBitSource,
    limb_counts: GeometricRandomNaturalValues<u64>,
}

impl Iterator for NaturalBitsMultipleOfLimbBitsGenerator {
    type Item = Natural;

    fn next(&mut self) -> Option<Natural> {
        Some(get_striped_random_natural_with_bits(
            &mut self.bit_source,
            self.limb_counts.next().unwrap() << Limb::LOG_WIDTH,
        ))
    }
}

pub fn special_random_natural_signed_pair_gen_var_4<T: PrimitiveSigned>(
    config: &GenConfig,
) -> It<(Natural, T)> {
    Box::new(random_pairs(
        EXAMPLE_SEED,
        &|seed| NaturalBitsMultipleOfLimbBitsGenerator {
            bit_source: StripedBitSource::new(
                seed.fork("bit_source"),
                config.get_or("mean_stripe_n", 32),
                config.get_or("mean_stripe_d", 1),
            ),
            limb_counts: geometric_random_positive_unsigneds(
                seed.fork("limb_counts"),
                config.get_or("mean_small_n", 2),
                config.get_or("mean_small_d", 1),
            ),
        },
        &|seed| {
            geometric_random_signeds(
                seed,
                config.get_or("mean_small_n", 64),
                config.get_or("mean_small_d", 1),
            )
        },
    ))
}

// -- (Natural, PrimitiveSigned, PrimitiveSigned) ---

pub fn special_random_natural_signed_signed_triple_gen<T: PrimitiveSigned>(
    config: &GenConfig,
) -> It<(Natural, T, T)> {
    Box::new(random_triples_xyy(
        EXAMPLE_SEED,
        &|seed| {
            striped_random_naturals(
                seed,
                config.get_or("mean_stripe_n", 32),
                config.get_or("mean_stripe_d", 1),
                config.get_or("mean_bits_n", 64),
                config.get_or("mean_bits_d", 1),
            )
        },
        &|seed| {
            striped_random_signeds(
                seed,
                config.get_or("mean_stripe_n", 32),
                config.get_or("mean_stripe_d", 1),
            )
        },
    ))
}

// -- (Natural, PrimitiveSigned, PrimitiveUnsigned) --

pub fn special_random_natural_signed_unsigned_triple_gen_var_1<T: PrimitiveSigned>(
    config: &GenConfig,
) -> It<(Natural, T, u64)> {
    Box::new(
        random_triples(
            EXAMPLE_SEED,
            &|seed| {
                striped_random_naturals(
                    seed,
                    config.get_or("mean_stripe_n", 32),
                    config.get_or("mean_stripe_d", 1),
                    config.get_or("mean_bits_n", 64),
                    config.get_or("mean_bits_d", 1),
                )
            },
            &|seed| {
                geometric_random_signeds(
                    seed,
                    config.get_or("mean_small_n", 64),
                    config.get_or("mean_small_d", 1),
                )
            },
            &|seed| {
                geometric_random_unsigneds(
                    seed,
                    config.get_or("mean_small_n", 64),
                    config.get_or("mean_small_d", 1),
                )
            },
        )
        .map(|(x, y, mut m)| {
            m += x.significant_bits();
            (x, y, m)
        }),
    )
}

pub fn special_random_natural_signed_unsigned_triple_gen_var_2<
    T: PrimitiveSigned,
    U: PrimitiveUnsigned,
>(
    config: &GenConfig,
) -> It<(Natural, T, U)> {
    Box::new(random_triples(
        EXAMPLE_SEED,
        &|seed| {
            striped_random_naturals(
                seed,
                config.get_or("mean_stripe_n", 32),
                config.get_or("mean_stripe_d", 1),
                config.get_or("mean_bits_n", 64),
                config.get_or("mean_bits_d", 1),
            )
        },
        &|seed| {
            geometric_random_signeds(
                seed,
                config.get_or("mean_small_n", 64),
                config.get_or("mean_small_d", 1),
            )
        },
        &|seed| {
            geometric_random_positive_unsigneds(
                seed,
                config.get_or("mean_small_n", 64),
                config.get_or("mean_small_d", 1),
            )
        },
    ))
}

// -- (Natural, PrimitiveSigned, RoundingMode) --

pub fn special_random_natural_signed_rounding_mode_triple_gen_var_1<T: PrimitiveSigned>(
    config: &GenConfig,
) -> It<(Natural, T, RoundingMode)>
where
    Natural: Shr<T, Output = Natural>,
{
    Box::new(
        random_triples(
            EXAMPLE_SEED,
            &|seed| {
                striped_random_naturals(
                    seed,
                    config.get_or("mean_stripe_n", 32),
                    config.get_or("mean_stripe_d", 1),
                    config.get_or("mean_bits_n", 64),
                    config.get_or("mean_bits_d", 1),
                )
            },
            &|seed| {
                geometric_random_signeds(
                    seed,
                    config.get_or("mean_small_n", 64),
                    config.get_or("mean_small_d", 1),
                )
            },
            &random_rounding_modes,
        )
        .map(|(n, i, rm)| {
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

pub fn special_random_natural_signed_rounding_mode_triple_gen_var_2<T: PrimitiveSigned>(
    config: &GenConfig,
) -> It<(Natural, T, RoundingMode)>
where
    Natural: Shl<T, Output = Natural>,
{
    Box::new(
        random_triples(
            EXAMPLE_SEED,
            &|seed| {
                striped_random_naturals(
                    seed,
                    config.get_or("mean_stripe_n", 32),
                    config.get_or("mean_stripe_d", 1),
                    config.get_or("mean_bits_n", 64),
                    config.get_or("mean_bits_d", 1),
                )
            },
            &|seed| {
                geometric_random_signeds(
                    seed,
                    config.get_or("mean_small_n", 64),
                    config.get_or("mean_small_d", 1),
                )
            },
            &random_rounding_modes,
        )
        .map(|(n, i, rm)| {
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

pub fn special_random_natural_unsigned_pair_gen<T: PrimitiveUnsigned>(
    config: &GenConfig,
) -> It<(Natural, T)> {
    Box::new(random_pairs(
        EXAMPLE_SEED,
        &|seed| {
            striped_random_naturals(
                seed,
                config.get_or("mean_stripe_n", 32),
                config.get_or("mean_stripe_d", 1),
                config.get_or("mean_bits_n", 64),
                config.get_or("mean_bits_d", 1),
            )
        },
        &|seed| {
            striped_random_unsigneds(
                seed,
                config.get_or("mean_stripe_n", 32),
                config.get_or("mean_stripe_d", 1),
            )
        },
    ))
}

pub fn special_random_natural_unsigned_pair_gen_var_1<
    T: PrimitiveUnsigned + SaturatingFrom<U>,
    U: PrimitiveInt,
>(
    config: &GenConfig,
) -> It<(Natural, T)> {
    Box::new(random_pairs(
        EXAMPLE_SEED,
        &|seed| {
            striped_random_naturals(
                seed,
                config.get_or("mean_stripe_n", 32),
                config.get_or("mean_stripe_d", 1),
                config.get_or("mean_bits_n", 64),
                config.get_or("mean_bits_d", 1),
            )
        },
        &|seed| {
            striped_random_unsigned_inclusive_range(
                seed,
                T::TWO,
                T::saturating_from(U::MAX),
                config.get_or("mean_stripe_n", T::WIDTH >> 1),
                config.get_or("mean_stripe_d", 1),
            )
        },
    ))
}

pub fn special_random_natural_unsigned_pair_gen_var_2<T: PrimitiveUnsigned>(
    config: &GenConfig,
) -> It<(Natural, T)> {
    Box::new(random_pairs(
        EXAMPLE_SEED,
        &|seed| {
            striped_random_naturals(
                seed,
                config.get_or("mean_stripe_n", 32),
                config.get_or("mean_stripe_d", 1),
                config.get_or("mean_bits_n", 64),
                config.get_or("mean_bits_d", 1),
            )
        },
        &|seed| {
            striped_random_unsigned_inclusive_range(
                seed,
                T::TWO,
                T::MAX,
                config.get_or("mean_stripe_n", T::WIDTH),
                config.get_or("mean_stripe_d", 1),
            )
        },
    ))
}

pub fn special_random_natural_unsigned_pair_gen_var_3<T: PrimitiveUnsigned>(
    config: &GenConfig,
) -> It<(Natural, T)> {
    Box::new(random_pairs(
        EXAMPLE_SEED,
        &|seed| {
            striped_random_naturals(
                seed,
                config.get_or("mean_stripe_n", 32),
                config.get_or("mean_stripe_d", 1),
                config.get_or("mean_bits_n", 64),
                config.get_or("mean_bits_d", 1),
            )
        },
        &|seed| {
            striped_random_unsigned_inclusive_range(
                seed,
                T::TWO,
                T::from(36u8),
                config.get_or("mean_stripe_n", T::WIDTH),
                config.get_or("mean_stripe_d", 1),
            )
        },
    ))
}

pub fn special_random_natural_unsigned_pair_gen_var_4<T: PrimitiveUnsigned>(
    config: &GenConfig,
) -> It<(Natural, T)> {
    Box::new(random_pairs(
        EXAMPLE_SEED,
        &|seed| {
            striped_random_naturals(
                seed,
                config.get_or("mean_stripe_n", 32),
                config.get_or("mean_stripe_d", 1),
                config.get_or("mean_bits_n", 64),
                config.get_or("mean_bits_d", 1),
            )
        },
        &|seed| {
            geometric_random_unsigneds(
                seed,
                config.get_or("mean_small_n", 64),
                config.get_or("mean_small_d", 1),
            )
        },
    ))
}

pub fn special_random_natural_unsigned_pair_gen_var_5<T: PrimitiveInt>(
    config: &GenConfig,
) -> It<(Natural, u64)> {
    Box::new(random_pairs(
        EXAMPLE_SEED,
        &|seed| {
            striped_random_naturals(
                seed,
                config.get_or("mean_stripe_n", 32),
                config.get_or("mean_stripe_d", 1),
                config.get_or("mean_bits_n", 64),
                config.get_or("mean_bits_d", 1),
            )
        },
        &|seed| {
            striped_random_unsigned_inclusive_range(
                seed,
                1,
                T::WIDTH,
                config.get_or("mean_stripe_n", 32),
                config.get_or("mean_stripe_d", 1),
            )
        },
    ))
}

pub fn special_random_natural_unsigned_pair_gen_var_6<T: PrimitiveUnsigned>(
    config: &GenConfig,
) -> It<(Natural, T)> {
    Box::new(random_pairs(
        EXAMPLE_SEED,
        &|seed| {
            striped_random_naturals(
                seed,
                config.get_or("mean_stripe_n", 32),
                config.get_or("mean_stripe_d", 1),
                config.get_or("mean_bits_n", 64),
                config.get_or("mean_bits_d", 1),
            )
        },
        &|seed| {
            geometric_random_positive_unsigneds(
                seed,
                config.get_or("mean_small_n", 64),
                config.get_or("mean_small_d", 1),
            )
        },
    ))
}

pub fn special_random_natural_unsigned_pair_gen_var_7<T: PrimitiveUnsigned>(
    config: &GenConfig,
) -> It<(Natural, T)> {
    Box::new(random_pairs(
        EXAMPLE_SEED,
        &|seed| {
            striped_random_positive_naturals(
                seed,
                config.get_or("mean_stripe_n", 32),
                config.get_or("mean_stripe_d", 1),
                config.get_or("mean_bits_n", 64),
                config.get_or("mean_bits_d", 1),
            )
        },
        &|seed| {
            geometric_random_positive_unsigneds(
                seed,
                config.get_or("mean_small_n", 64),
                config.get_or("mean_small_d", 1),
            )
        },
    ))
}

pub fn special_random_natural_unsigned_pair_gen_var_8<T: PrimitiveUnsigned>(
    config: &GenConfig,
) -> It<(Natural, T)> {
    Box::new(
        random_pairs(
            EXAMPLE_SEED,
            &|seed_2| {
                striped_random_naturals(
                    seed_2,
                    config.get_or("mean_stripe_n", 32),
                    config.get_or("mean_stripe_d", 1),
                    config.get_or("mean_bits_n", 64),
                    config.get_or("mean_bits_d", 1),
                )
            },
            &|seed| {
                geometric_random_unsigneds::<T>(
                    seed,
                    config.get_or("mean_small_n", 32),
                    config.get_or("mean_small_d", 1),
                )
            },
        )
        .map(|(mut x, y)| {
            x.round_to_multiple_of_power_of_2_assign(y.exact_into(), Down);
            (x, y)
        }),
    )
}

pub fn special_random_natural_unsigned_pair_gen_var_9<T: PrimitiveUnsigned>(
    config: &GenConfig,
) -> It<(Natural, T)> {
    Box::new(
        random_pairs(
            EXAMPLE_SEED,
            &|seed| {
                striped_random_naturals(
                    seed,
                    config.get_or("mean_stripe_n", 32),
                    config.get_or("mean_stripe_d", 1),
                    config.get_or("mean_bits_n", 64),
                    config.get_or("mean_bits_d", 1),
                )
            },
            &|seed| {
                geometric_random_unsigneds::<T>(
                    seed,
                    config.get_or("mean_small_n", 32),
                    config.get_or("mean_small_d", 1),
                )
            },
        )
        .filter(|(x, y)| !x.divisible_by_power_of_2(y.exact_into())),
    )
}

pub fn special_random_natural_unsigned_pair_gen_var_10(config: &GenConfig) -> It<(Natural, u64)> {
    Box::new(
        random_pairs(
            EXAMPLE_SEED,
            &|seed| {
                striped_random_naturals(
                    seed,
                    config.get_or("mean_stripe_n", 32),
                    config.get_or("mean_stripe_d", 1),
                    config.get_or("mean_bits_n", 64),
                    config.get_or("mean_bits_d", 1),
                )
            },
            &|seed| {
                geometric_random_unsigneds(
                    seed,
                    config.get_or("mean_small_n", 64),
                    config.get_or("mean_small_d", 1),
                )
            },
        )
        .map(|(x, mut m)| {
            m += x.significant_bits();
            (x, m)
        }),
    )
}

// The `Natural` is reduced from an arbitrary one.
pub fn special_random_natural_unsigned_pair_gen_var_15(config: &GenConfig) -> It<(Natural, u64)> {
    Box::new(
        random_pairs(
            EXAMPLE_SEED,
            &|seed| {
                striped_random_naturals(
                    seed,
                    config.get_or("mean_stripe_n", 32),
                    config.get_or("mean_stripe_d", 1),
                    config.get_or("mean_bits_n", 64),
                    config.get_or("mean_bits_d", 1),
                )
            },
            &|seed| random_unsigned_inclusive_range(seed, 0, 12),
        )
        .map(|(x, pow)| (x.mod_power_of_2(pow), pow)),
    )
}

pub fn special_random_natural_unsigned_pair_gen_var_11<T: PrimitiveUnsigned>(
    config: &GenConfig,
) -> It<(Natural, T)> {
    Box::new(random_pairs(
        EXAMPLE_SEED,
        &|seed| {
            striped_random_positive_naturals(
                seed,
                config.get_or("mean_stripe_n", 32),
                config.get_or("mean_stripe_d", 1),
                config.get_or("mean_bits_n", 64),
                config.get_or("mean_bits_d", 1),
            )
        },
        &|seed| {
            striped_random_unsigneds(
                seed,
                config.get_or("mean_stripe_n", 32),
                config.get_or("mean_stripe_d", 1),
            )
        },
    ))
}

pub fn special_random_natural_unsigned_pair_gen_var_12<T: PrimitiveUnsigned>(
    config: &GenConfig,
) -> It<(Natural, T)> {
    Box::new(random_pairs(
        EXAMPLE_SEED,
        &|seed| {
            striped_random_natural_range_to_infinity(
                seed,
                Natural::TWO,
                config.get_or("mean_stripe_n", 32),
                config.get_or("mean_stripe_d", 1),
                config.get_or("mean_bits_n", 64),
                config.get_or("mean_bits_d", 1),
            )
        },
        &|seed| {
            geometric_random_unsigneds(
                seed,
                config.get_or("mean_small_n", 64),
                config.get_or("mean_small_d", 1),
            )
        },
    ))
}

pub fn special_random_natural_unsigned_pair_gen_var_13<T: PrimitiveUnsigned>(
    config: &GenConfig,
) -> It<(Natural, T)> {
    Box::new(random_pairs(
        EXAMPLE_SEED,
        &|seed| {
            striped_random_positive_naturals(
                seed,
                config.get_or("mean_stripe_n", 32),
                config.get_or("mean_stripe_d", 1),
                config.get_or("mean_bits_n", 64),
                config.get_or("mean_bits_d", 1),
            )
        },
        &|seed| {
            geometric_random_unsigneds(
                seed,
                config.get_or("mean_small_n", 64),
                config.get_or("mean_small_d", 1),
            )
        },
    ))
}

pub fn special_random_natural_unsigned_pair_gen_var_14(config: &GenConfig) -> It<(Natural, u64)> {
    Box::new(
        random_pairs(
            EXAMPLE_SEED,
            &|seed| {
                striped_random_positive_naturals(
                    seed,
                    config.get_or("mean_stripe_n", 32),
                    config.get_or("mean_stripe_d", 1),
                    config.get_or("mean_bits_n", 64),
                    config.get_or("mean_bits_d", 1),
                )
            },
            &|seed| {
                geometric_random_unsigneds(
                    seed,
                    config.get_or("mean_small_n", 64),
                    config.get_or("mean_small_d", 1),
                )
            },
        )
        .map(|(x, mut m)| {
            m += x.significant_bits();
            (x, m)
        }),
    )
}

// -- (Natural, PrimitiveUnsigned, bool) --

pub fn special_random_natural_unsigned_bool_triple_gen_var_1<T: PrimitiveUnsigned>(
    config: &GenConfig,
) -> It<(Natural, T, bool)> {
    Box::new(random_triples(
        EXAMPLE_SEED,
        &|seed| {
            striped_random_naturals(
                seed,
                config.get_or("mean_stripe_n", 32),
                config.get_or("mean_stripe_d", 1),
                config.get_or("mean_bits_n", 64),
                config.get_or("mean_bits_d", 1),
            )
        },
        &|seed| {
            geometric_random_unsigneds(
                seed,
                config.get_or("mean_small_n", 64),
                config.get_or("mean_small_d", 1),
            )
        },
        &random_bools,
    ))
}

// -- (Natural, PrimitiveUnsigned, PrimitiveUnsigned) ---

pub fn special_random_natural_unsigned_unsigned_triple_gen<T: PrimitiveUnsigned>(
    config: &GenConfig,
) -> It<(Natural, T, T)> {
    Box::new(random_triples_xyy(
        EXAMPLE_SEED,
        &|seed| {
            striped_random_naturals(
                seed,
                config.get_or("mean_stripe_n", 32),
                config.get_or("mean_stripe_d", 1),
                config.get_or("mean_bits_n", 64),
                config.get_or("mean_bits_d", 1),
            )
        },
        &|seed| {
            striped_random_unsigneds(
                seed,
                config.get_or("mean_stripe_n", 32),
                config.get_or("mean_stripe_d", 1),
            )
        },
    ))
}

pub fn special_random_natural_unsigned_unsigned_triple_gen_var_1<
    T: PrimitiveUnsigned,
    U: PrimitiveUnsigned,
>(
    config: &GenConfig,
) -> It<(Natural, T, U)> {
    Box::new(random_triples(
        EXAMPLE_SEED,
        &|seed| {
            striped_random_naturals(
                seed,
                config.get_or("mean_stripe_n", 32),
                config.get_or("mean_stripe_d", 1),
                config.get_or("mean_bits_n", 64),
                config.get_or("mean_bits_d", 1),
            )
        },
        &|seed| {
            striped_random_unsigned_inclusive_range(
                seed,
                T::TWO,
                T::from(36u8),
                config.get_or("mean_stripe_n", T::WIDTH),
                config.get_or("mean_stripe_d", 1),
            )
        },
        &|seed| {
            geometric_random_unsigneds(
                seed,
                config.get_or("small_unsigned_mean_n", 4),
                config.get_or("small_unsigned_mean_d", 1),
            )
        },
    ))
}

pub fn special_random_natural_unsigned_unsigned_triple_gen_var_2<
    T: PrimitiveUnsigned,
    U: PrimitiveInt,
>(
    config: &GenConfig,
) -> It<(Natural, u64, T)> {
    Box::new(random_triples(
        EXAMPLE_SEED,
        &|seed| {
            striped_random_naturals(
                seed,
                config.get_or("mean_stripe_n", 32),
                config.get_or("mean_stripe_d", 1),
                config.get_or("mean_bits_n", 64),
                config.get_or("mean_bits_d", 1),
            )
        },
        &|seed| {
            striped_random_unsigned_inclusive_range(
                seed,
                1,
                U::WIDTH,
                config.get_or("mean_stripe_n", 32),
                config.get_or("mean_stripe_d", 1),
            )
        },
        &|seed| {
            geometric_random_unsigneds(
                seed,
                config.get_or("small_unsigned_mean_n", 4),
                config.get_or("small_unsigned_mean_d", 1),
            )
        },
    ))
}

pub fn special_random_natural_unsigned_unsigned_triple_gen_var_3<
    T: PrimitiveUnsigned,
    U: PrimitiveUnsigned,
>(
    config: &GenConfig,
) -> It<(Natural, T, U)> {
    Box::new(random_triples(
        EXAMPLE_SEED,
        &|seed| {
            striped_random_naturals(
                seed,
                config.get_or("mean_stripe_n", 32),
                config.get_or("mean_stripe_d", 1),
                config.get_or("mean_bits_n", 64),
                config.get_or("mean_bits_d", 1),
            )
        },
        &|seed| {
            geometric_random_positive_unsigneds(
                seed,
                config.get_or("small_unsigned_mean_n", 4),
                config.get_or("small_unsigned_mean_d", 1),
            )
        },
        &|seed| {
            geometric_random_unsigneds(
                seed,
                config.get_or("small_unsigned_mean_n", 4),
                config.get_or("small_unsigned_mean_d", 1),
            )
        },
    ))
}

pub fn special_random_natural_unsigned_unsigned_triple_gen_var_4<T: PrimitiveUnsigned>(
    config: &GenConfig,
) -> It<(Natural, T, T)> {
    Box::new(
        random_triples_xyy(
            EXAMPLE_SEED,
            &|seed| {
                striped_random_naturals(
                    seed,
                    config.get_or("mean_stripe_n", 32),
                    config.get_or("mean_stripe_d", 1),
                    config.get_or("mean_bits_n", 64),
                    config.get_or("mean_bits_d", 1),
                )
            },
            &|seed| {
                geometric_random_unsigneds(
                    seed,
                    config.get_or("small_unsigned_mean_n", 32),
                    config.get_or("small_unsigned_mean_d", 1),
                )
            },
        )
        .map(|(xs, y, z)| if y <= z { (xs, y, z) } else { (xs, z, y) }),
    )
}

pub fn special_random_natural_unsigned_unsigned_triple_gen_var_5<T: PrimitiveUnsigned>(
    config: &GenConfig,
) -> It<(Natural, T, T)> {
    Box::new(random_triples_xyy(
        EXAMPLE_SEED,
        &|seed| {
            striped_random_naturals(
                seed,
                config.get_or("mean_stripe_n", 32),
                config.get_or("mean_stripe_d", 1),
                config.get_or("mean_bits_n", 64),
                config.get_or("mean_bits_d", 1),
            )
        },
        &|seed| {
            geometric_random_unsigneds(
                seed,
                config.get_or("small_unsigned_mean_n", 32),
                config.get_or("small_unsigned_mean_d", 1),
            )
        },
    ))
}

pub fn special_random_natural_unsigned_unsigned_triple_gen_var_6<T: PrimitiveUnsigned>(
    config: &GenConfig,
) -> It<(Natural, T, u64)> {
    Box::new(
        random_triples(
            EXAMPLE_SEED,
            &|seed| {
                striped_random_naturals(
                    seed,
                    config.get_or("mean_stripe_n", 32),
                    config.get_or("mean_stripe_d", 1),
                    config.get_or("mean_bits_n", 64),
                    config.get_or("mean_bits_d", 1),
                )
            },
            &|seed| {
                geometric_random_unsigneds(
                    seed,
                    config.get_or("mean_small_n", 64),
                    config.get_or("mean_small_d", 1),
                )
            },
            &|seed| {
                geometric_random_unsigneds(
                    seed,
                    config.get_or("mean_small_n", 64),
                    config.get_or("mean_small_d", 1),
                )
            },
        )
        .map(|(x, y, mut m)| {
            m += x.significant_bits();
            (x, y, m)
        }),
    )
}

// -- (Natural, PrimitiveUnsigned, PrimitiveUnsigned, Natural) --

pub fn special_random_natural_unsigned_unsigned_natural_quadruple_gen_var_1<
    T: PrimitiveUnsigned,
>(
    config: &GenConfig,
) -> It<(Natural, T, T, Natural)> {
    Box::new(
        random_quadruples_xyyx::<_, _, T, _>(
            EXAMPLE_SEED,
            &|seed| {
                striped_random_naturals(
                    seed,
                    config.get_or("mean_stripe_n", 32),
                    config.get_or("mean_stripe_d", 1),
                    config.get_or("mean_bits_n", 64),
                    config.get_or("mean_bits_d", 1),
                )
            },
            &|seed| {
                geometric_random_unsigneds(
                    seed,
                    config.get_or("mean_small_n", 64),
                    config.get_or("mean_small_d", 1),
                )
            },
        )
        .filter_map(|(x, y, z, w)| match y.cmp(&z) {
            Less => Some((x, y, z, w)),
            Greater => Some((x, z, y, w)),
            Equal => None,
        }),
    )
}

// -- (Natural, PrimitiveUnsigned, RoundingMode) --

pub fn special_random_natural_unsigned_rounding_mode_triple_gen_var_1<T: PrimitiveUnsigned>(
    config: &GenConfig,
) -> It<(Natural, T, RoundingMode)>
where
    Natural: Shl<T, Output = Natural>,
{
    Box::new(
        random_triples(
            EXAMPLE_SEED,
            &|seed| {
                striped_random_naturals(
                    seed,
                    config.get_or("mean_stripe_n", 32),
                    config.get_or("mean_stripe_d", 1),
                    config.get_or("mean_bits_n", 64),
                    config.get_or("mean_bits_d", 1),
                )
            },
            &|seed| {
                geometric_random_unsigneds(
                    seed,
                    config.get_or("mean_excess_len_n", 4),
                    config.get_or("mean_excess_len_d", 1),
                )
            },
            &random_rounding_modes,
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

// var 2 is in malachite-float

// --(Natural, PrimitiveUnsigned, Vec<bool>) --

struct NaturalUnsignedBoolVecTripleGenerator {
    xs: StripedRandomNaturals<GeometricRandomNaturalValues<u64>>,
    log_bases: It<u64>,
    striped_bit_source: StripedBitSource,
}

impl Iterator for NaturalUnsignedBoolVecTripleGenerator {
    type Item = (Natural, u64, Vec<bool>);

    fn next(&mut self) -> Option<(Natural, u64, Vec<bool>)> {
        let x = self.xs.next().unwrap();
        let log_base = self.log_bases.next().unwrap();
        let bs = get_striped_bool_vec(
            &mut self.striped_bit_source,
            x.significant_bits().div_round(log_base, Ceiling).0,
        );
        Some((x, log_base, bs))
    }
}

pub fn special_random_natural_unsigned_bool_vec_triple_gen_var_1(
    config: &GenConfig,
) -> It<(Natural, u64, Vec<bool>)> {
    Box::new(NaturalUnsignedBoolVecTripleGenerator {
        xs: striped_random_naturals(
            EXAMPLE_SEED.fork("xs"),
            config.get_or("mean_stripe_n", 32),
            config.get_or("mean_stripe_d", 1),
            config.get_or("mean_bits_n", 64),
            config.get_or("mean_bits_d", 1),
        ),
        log_bases: Box::new(geometric_random_positive_unsigneds(
            EXAMPLE_SEED.fork("log_bases"),
            config.get_or("mean_log_base_n", 4),
            config.get_or("mean_log_base_d", 1),
        )),
        striped_bit_source: StripedBitSource::new(
            EXAMPLE_SEED.fork("striped_bit_source"),
            config.get_or("mean_stripe_n", 4),
            config.get_or("mean_stripe_d", 1),
        ),
    })
}

pub fn special_random_natural_unsigned_bool_vec_triple_gen_var_2<T: PrimitiveInt>(
    config: &GenConfig,
) -> It<(Natural, u64, Vec<bool>)> {
    Box::new(NaturalUnsignedBoolVecTripleGenerator {
        xs: striped_random_naturals(
            EXAMPLE_SEED.fork("xs"),
            config.get_or("mean_stripe_n", 32),
            config.get_or("mean_stripe_d", 1),
            config.get_or("mean_bits_n", 64),
            config.get_or("mean_bits_d", 1),
        ),
        log_bases: Box::new(striped_random_unsigned_inclusive_range(
            EXAMPLE_SEED.fork("log_bases"),
            1,
            T::WIDTH,
            config.get_or("mean_stripe_n", 32),
            config.get_or("mean_stripe_d", 1),
        )),
        striped_bit_source: StripedBitSource::new(
            EXAMPLE_SEED.fork("striped_bit_source"),
            config.get_or("mean_stripe_n", 4),
            config.get_or("mean_stripe_d", 1),
        ),
    })
}

// -- (Natural, u64, RoundingMode, Ordering) --

pub fn special_random_natural_unsigned_rounding_mode_ordering_quadruple_gen_var_1(
    config: &GenConfig,
) -> It<(Natural, u64, RoundingMode, Ordering)> {
    Box::new(
        special_random_natural_unsigned_rounding_mode_triple_gen_var_1::<u64>(config)
            .zip(random_orderings(EXAMPLE_SEED.fork("orderings")))
            .filter(|((n, _, rm), o)| shr_round_with_ordering_natural_valid(n, *rm, *o))
            .map(|((n, bits, rm), o)| (n, bits, rm, o)),
    )
}

// -- (Natural, RoundingMode) --

pub fn special_random_natural_rounding_mode_pair_gen(
    config: &GenConfig,
) -> It<(Natural, RoundingMode)> {
    Box::new(random_pairs(
        EXAMPLE_SEED,
        &|seed| {
            striped_random_naturals(
                seed.fork("xs"),
                config.get_or("mean_stripe_n", 32),
                config.get_or("mean_stripe_d", 1),
                config.get_or("mean_bits_n", 64),
                config.get_or("mean_bits_d", 1),
            )
        },
        &random_rounding_modes,
    ))
}

pub fn special_random_natural_rounding_mode_pair_gen_var_1<
    T: for<'a> ConvertibleFrom<&'a Natural> + PrimitiveFloat,
>(
    config: &GenConfig,
) -> It<(Natural, RoundingMode)> {
    Box::new(
        random_pairs(
            EXAMPLE_SEED,
            &|seed| {
                striped_random_naturals(
                    seed.fork("xs"),
                    config.get_or("mean_stripe_n", 32),
                    config.get_or("mean_stripe_d", 1),
                    config.get_or("mean_bits_n", 64),
                    config.get_or("mean_bits_d", 1),
                )
            },
            &random_rounding_modes,
        )
        .filter(|&(ref n, rm)| rm != Exact || T::convertible_from(n)),
    )
}

pub fn special_random_natural_rounding_mode_pair_gen_var_2(
    config: &GenConfig,
) -> It<(Natural, RoundingMode)> {
    Box::new(random_pairs(
        EXAMPLE_SEED,
        &|seed| {
            striped_random_positive_naturals(
                seed.fork("xs"),
                config.get_or("mean_stripe_n", 32),
                config.get_or("mean_stripe_d", 1),
                config.get_or("mean_bits_n", 64),
                config.get_or("mean_bits_d", 1),
            )
        },
        &random_rounding_modes,
    ))
}

// -- (Natural, String) --

// All `(Natural, String)` where the `String` is a valid single-conversion `%Z` printf format
// string.
pub fn special_random_natural_string_pair_gen_var_1(config: &GenConfig) -> It<(Natural, String)> {
    Box::new(random_pairs(
        EXAMPLE_SEED,
        &|seed| {
            striped_random_naturals(
                seed,
                config.get_or("mean_stripe_n", 32),
                config.get_or("mean_stripe_d", 1),
                config.get_or("mean_bits_n", 64),
                config.get_or("mean_bits_d", 1),
            )
        },
        &|seed| random_gmp_format_strings(seed, config),
    ))
}

// -- (Natural, ToSciOptions) --

pub fn special_random_natural_to_sci_options_pair_gen(
    config: &GenConfig,
) -> It<(Natural, ToSciOptions)> {
    Box::new(random_pairs(
        EXAMPLE_SEED,
        &|seed| {
            striped_random_naturals(
                seed.fork("xs"),
                config.get_or("mean_stripe_n", 32),
                config.get_or("mean_stripe_d", 1),
                config.get_or("mean_bits_n", 64),
                config.get_or("mean_bits_d", 1),
            )
        },
        &|seed| {
            random_to_sci_options(
                seed,
                config.get_or("small_mean_n", 4),
                config.get_or("small_mean_d", 1),
            )
        },
    ))
}

pub fn special_random_natural_to_sci_options_pair_gen_var_1(
    config: &GenConfig,
) -> It<(Natural, ToSciOptions)> {
    Box::new(
        random_pairs(
            EXAMPLE_SEED,
            &|seed| {
                striped_random_naturals(
                    seed.fork("xs"),
                    config.get_or("mean_stripe_n", 32),
                    config.get_or("mean_stripe_d", 1),
                    config.get_or("mean_bits_n", 64),
                    config.get_or("mean_bits_d", 1),
                )
            },
            &|seed| {
                random_to_sci_options(
                    seed,
                    config.get_or("small_mean_n", 4),
                    config.get_or("small_mean_d", 1),
                )
            },
        )
        .filter(|(x, options)| x.fmt_sci_valid(*options)),
    )
}

// -- (Natural, Vec<bool>) --

struct NaturalBoolVecPairGenerator1 {
    xs: StripedRandomNaturals<GeometricRandomNaturalValues<u64>>,
    striped_bit_source: StripedBitSource,
}

impl Iterator for NaturalBoolVecPairGenerator1 {
    type Item = (Natural, Vec<bool>);

    fn next(&mut self) -> Option<(Natural, Vec<bool>)> {
        let x = self.xs.next().unwrap();
        let bs = get_striped_bool_vec(&mut self.striped_bit_source, x.limb_count());
        Some((x, bs))
    }
}

pub fn special_random_natural_bool_vec_pair_gen_var_1(
    config: &GenConfig,
) -> It<(Natural, Vec<bool>)> {
    Box::new(NaturalBoolVecPairGenerator1 {
        xs: striped_random_naturals(
            EXAMPLE_SEED.fork("xs"),
            config.get_or("mean_stripe_n", 32),
            config.get_or("mean_stripe_d", 1),
            config.get_or("mean_bits_n", 64),
            config.get_or("mean_bits_d", 1),
        ),
        striped_bit_source: StripedBitSource::new(
            EXAMPLE_SEED.fork("striped_bit_source"),
            config.get_or("mean_stripe_n", 4),
            config.get_or("mean_stripe_d", 1),
        ),
    })
}

struct NaturalBoolVecPairGenerator2 {
    xs: StripedRandomNaturals<GeometricRandomNaturalValues<u64>>,
    striped_bit_source: StripedBitSource,
}

impl Iterator for NaturalBoolVecPairGenerator2 {
    type Item = (Natural, Vec<bool>);

    fn next(&mut self) -> Option<(Natural, Vec<bool>)> {
        let x = self.xs.next().unwrap();
        let bs = get_striped_bool_vec(&mut self.striped_bit_source, x.significant_bits());
        Some((x, bs))
    }
}

pub fn special_random_natural_bool_vec_pair_gen_var_2(
    config: &GenConfig,
) -> It<(Natural, Vec<bool>)> {
    Box::new(NaturalBoolVecPairGenerator2 {
        xs: striped_random_naturals(
            EXAMPLE_SEED.fork("xs"),
            config.get_or("mean_stripe_n", 32),
            config.get_or("mean_stripe_d", 1),
            config.get_or("mean_bits_n", 64),
            config.get_or("mean_bits_d", 1),
        ),
        striped_bit_source: StripedBitSource::new(
            EXAMPLE_SEED.fork("striped_bit_source"),
            config.get_or("mean_stripe_n", 4),
            config.get_or("mean_stripe_d", 1),
        ),
    })
}

// -- (PrimitiveUnsigned * 6) --

// var 1 is in malachite-base.

pub fn special_random_unsigned_sextuple_gen_var_2(
    config: &GenConfig,
) -> It<(Limb, Limb, Limb, Limb, Limb, Limb)> {
    Box::new(
        random_pairs(
            EXAMPLE_SEED,
            &|seed| {
                random_pairs(
                    seed,
                    &|seed_2| {
                        random_pairs_from_single(striped_random_unsigneds(
                            seed_2,
                            config.get_or("mean_stripe_n", Limb::WIDTH >> 1),
                            config.get_or("mean_stripe_d", 1),
                        ))
                    },
                    &|seed_2| {
                        random_pairs(
                            seed_2,
                            &|seed_3| {
                                striped_random_unsigned_inclusive_range(
                                    seed_3,
                                    Limb::power_of_2(Limb::WIDTH - 1),
                                    Limb::MAX,
                                    config.get_or("mean_stripe_n", 32),
                                    config.get_or("mean_stripe_d", 1),
                                )
                            },
                            &|seed_3| {
                                striped_random_unsigneds(
                                    seed_3,
                                    config.get_or("mean_unsigned_stripe_n", Limb::WIDTH >> 1),
                                    config.get_or("mean_unsigned_stripe_d", 1),
                                )
                            },
                        )
                    },
                )
                .filter(|&(n, d)| n < d)
            },
            &|seed| {
                striped_random_unsigneds(
                    seed,
                    config.get_or("mean_stripe_n", 32),
                    config.get_or("mean_stripe_d", 1),
                )
            },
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

pub fn special_random_string_triple_gen_var_1(config: &GenConfig) -> It<(String, String, String)> {
    Box::new(
        striped_random_naturals(
            EXAMPLE_SEED.fork("xs"),
            config.get_or("mean_stripe_n", 32),
            config.get_or("mean_stripe_d", 1),
            config.get_or("mean_bits_n", 64),
            config.get_or("mean_bits_d", 1),
        )
        .map(|x| {
            (
                serde_json::to_string(&BigUint::from(&x)).unwrap(),
                serde_json::to_string(&rug::Integer::from(&x)).unwrap(),
                serde_json::to_string(&x).unwrap(),
            )
        }),
    )
}

pub fn special_random_string_triple_gen_var_2(config: &GenConfig) -> It<(String, String, String)> {
    Box::new(
        striped_random_integers(
            EXAMPLE_SEED.fork("xs"),
            config.get_or("mean_stripe_n", 32),
            config.get_or("mean_stripe_d", 1),
            config.get_or("mean_bits_n", 64),
            config.get_or("mean_bits_d", 1),
        )
        .map(|x| {
            (
                serde_json::to_string(&BigInt::from(&x)).unwrap(),
                serde_json::to_string(&rug::Integer::from(&x)).unwrap(),
                serde_json::to_string(&x).unwrap(),
            )
        }),
    )
}

// -- Vec<GaussianInteger> --

pub fn special_random_gaussian_integer_vec_gen(config: &GenConfig) -> It<Vec<GaussianInteger>> {
    Box::new(random_vecs(
        EXAMPLE_SEED,
        &|seed| {
            striped_random_gaussian_integers(
                seed,
                config.get_or("mean_stripe_n", 32),
                config.get_or("mean_stripe_d", 1),
                config.get_or("mean_bits_n", 64),
                config.get_or("mean_bits_d", 1),
            )
        },
        config.get_or("mean_len_n", 4),
        config.get_or("mean_len_d", 1),
    ))
}

// -- Vec<Integer> --

pub fn special_random_integer_vec_gen(config: &GenConfig) -> It<Vec<Integer>> {
    Box::new(random_vecs(
        EXAMPLE_SEED,
        &|seed| {
            striped_random_integers(
                seed,
                config.get_or("mean_stripe_n", 32),
                config.get_or("mean_stripe_d", 1),
                config.get_or("mean_bits_n", 64),
                config.get_or("mean_bits_d", 1),
            )
        },
        config.get_or("mean_len_n", 4),
        config.get_or("mean_len_d", 1),
    ))
}

// -- (Vec<Integer>, Integer) --

pub fn special_random_integer_vec_integer_pair_gen(
    config: &GenConfig,
) -> It<(Vec<Integer>, Integer)> {
    Box::new(random_pairs(
        EXAMPLE_SEED,
        &|seed| {
            random_vecs(
                seed,
                &|seed_2| {
                    striped_random_integers(
                        seed_2,
                        config.get_or("mean_stripe_n", 32),
                        config.get_or("mean_stripe_d", 1),
                        config.get_or("mean_bits_n", 64),
                        config.get_or("mean_bits_d", 1),
                    )
                },
                config.get_or("mean_len_n", 4),
                config.get_or("mean_len_d", 1),
            )
        },
        &|seed| {
            striped_random_integers(
                seed,
                config.get_or("mean_stripe_n", 32),
                config.get_or("mean_stripe_d", 1),
                config.get_or("mean_bits_n", 64),
                config.get_or("mean_bits_d", 1),
            )
        },
    ))
}

// -- (Vec<Integer>, Natural) --

pub fn special_random_integer_vec_natural_pair_gen(
    config: &GenConfig,
) -> It<(Vec<Integer>, Natural)> {
    Box::new(random_pairs(
        EXAMPLE_SEED,
        &|seed| {
            random_vecs(
                seed,
                &|seed_2| {
                    striped_random_integers(
                        seed_2,
                        config.get_or("mean_stripe_n", 32),
                        config.get_or("mean_stripe_d", 1),
                        config.get_or("mean_bits_n", 64),
                        config.get_or("mean_bits_d", 1),
                    )
                },
                config.get_or("mean_len_n", 4),
                config.get_or("mean_len_d", 1),
            )
        },
        &|seed| {
            striped_random_naturals(
                seed,
                config.get_or("mean_stripe_n", 32),
                config.get_or("mean_stripe_d", 1),
                config.get_or("mean_bits_n", 64),
                config.get_or("mean_bits_d", 1),
            )
        },
    ))
}

// -- (Vec<Integer>, Vec<Integer>, Integer) --

pub fn special_random_integer_vec_integer_vec_integer_triple_gen(
    config: &GenConfig,
) -> It<(Vec<Integer>, Vec<Integer>, Integer)> {
    Box::new(random_triples_xxy(
        EXAMPLE_SEED,
        &|seed| {
            random_vecs(
                seed,
                &|seed_2| {
                    striped_random_integers(
                        seed_2,
                        config.get_or("mean_stripe_n", 32),
                        config.get_or("mean_stripe_d", 1),
                        config.get_or("mean_bits_n", 64),
                        config.get_or("mean_bits_d", 1),
                    )
                },
                config.get_or("mean_len_n", 4),
                config.get_or("mean_len_d", 1),
            )
        },
        &|seed| {
            striped_random_integers(
                seed,
                config.get_or("mean_stripe_n", 32),
                config.get_or("mean_stripe_d", 1),
                config.get_or("mean_bits_n", 64),
                config.get_or("mean_bits_d", 1),
            )
        },
    ))
}

pub fn special_random_integer_vec_integer_vec_integer_triple_gen_var_1(
    config: &GenConfig,
) -> It<(Vec<Integer>, Vec<Integer>, Integer)> {
    Box::new(
        random_pairs(
            EXAMPLE_SEED,
            &|seed| {
                random_vecs(
                    seed,
                    &|seed_2| {
                        random_pairs_from_single(striped_random_integers(
                            seed_2,
                            config.get_or("mean_stripe_n", 32),
                            config.get_or("mean_stripe_d", 1),
                            config.get_or("mean_bits_n", 64),
                            config.get_or("mean_bits_d", 1),
                        ))
                    },
                    config.get_or("mean_len_n", 4),
                    config.get_or("mean_len_d", 1),
                )
            },
            &|seed| {
                striped_random_integers(
                    seed,
                    config.get_or("mean_stripe_n", 32),
                    config.get_or("mean_stripe_d", 1),
                    config.get_or("mean_bits_n", 64),
                    config.get_or("mean_bits_d", 1),
                )
            },
        )
        .map(|(pairs, x)| {
            let (xs, ys) = pairs.into_iter().unzip();
            (xs, ys, x)
        }),
    )
}

// -- Vec<Integer> (polynomial multiplication) --

fn special_random_nonempty_integer_vecs(
    seed: Seed,
    config: &GenConfig,
    mean_bits: u64,
) -> It<Vec<Integer>> {
    let mean_stripe_n = config.get_or("mean_stripe_n", 32);
    let mean_stripe_d = config.get_or("mean_stripe_d", 1);
    let mean_bits_n = config.get_or("mean_bits_n", mean_bits);
    let mean_bits_d = config.get_or("mean_bits_d", 1);
    Box::new(random_vecs_min_length(
        seed,
        1,
        &|seed_2| {
            striped_random_integers(
                seed_2,
                mean_stripe_n,
                mean_stripe_d,
                mean_bits_n,
                mean_bits_d,
            )
        },
        config.get_or("mean_len_n", 4),
        config.get_or("mean_len_d", 1),
    ))
}

pub fn special_random_integer_vec_gen_var_1(config: &GenConfig) -> It<Vec<Integer>> {
    random_integer_vec_mul_singles(
        &|seed| special_random_nonempty_integer_vecs(seed, config, 64),
        |_, _| true,
    )
}

pub fn special_random_integer_vec_gen_var_2(config: &GenConfig) -> It<Vec<Integer>> {
    random_integer_vec_mul_singles(
        &|seed| special_random_nonempty_integer_vecs(seed, config, 8),
        integer_vecs_mul_is_tiny_1,
    )
}

pub fn special_random_integer_vec_gen_var_3(config: &GenConfig) -> It<Vec<Integer>> {
    random_integer_vec_mul_singles(
        &|seed| special_random_nonempty_integer_vecs(seed, config, 24),
        integer_vecs_mul_is_tiny_2,
    )
}

pub fn special_random_integer_vec_pair_gen_var_1(
    config: &GenConfig,
) -> It<(Vec<Integer>, Vec<Integer>)> {
    random_integer_vec_mul_pairs(
        &|seed| special_random_nonempty_integer_vecs(seed, config, 64),
        |_, _| true,
    )
}

pub fn special_random_integer_vec_pair_gen_var_2(
    config: &GenConfig,
) -> It<(Vec<Integer>, Vec<Integer>)> {
    random_integer_vec_mul_pairs(
        &|seed| special_random_nonempty_integer_vecs(seed, config, 8),
        integer_vecs_mul_is_tiny_1,
    )
}

pub fn special_random_integer_vec_pair_gen_var_3(
    config: &GenConfig,
) -> It<(Vec<Integer>, Vec<Integer>)> {
    random_integer_vec_mul_pairs(
        &|seed| special_random_nonempty_integer_vecs(seed, config, 24),
        integer_vecs_mul_is_tiny_2,
    )
}

pub fn special_random_integer_vec_unsigned_pair_gen_var_1(
    config: &GenConfig,
) -> It<(Vec<Integer>, u64)> {
    random_with_bounded_unsigned(
        special_random_integer_vec_gen_var_1(config),
        |xs| integer_vec_square_len(xs),
        1,
    )
}

pub fn special_random_integer_vec_unsigned_pair_gen_var_2(
    config: &GenConfig,
) -> It<(Vec<Integer>, u64)> {
    random_with_bounded_unsigned(
        special_random_integer_vec_gen_var_2(config),
        |xs| integer_vec_square_len(xs),
        1,
    )
}

pub fn special_random_integer_vec_unsigned_pair_gen_var_3(
    config: &GenConfig,
) -> It<(Vec<Integer>, u64)> {
    random_with_bounded_unsigned(
        special_random_integer_vec_gen_var_3(config),
        |xs| integer_vec_square_len(xs),
        1,
    )
}

pub fn special_random_integer_vec_unsigned_unsigned_triple_gen_var_1(
    config: &GenConfig,
) -> It<(Vec<Integer>, u64, u64)> {
    Box::new(
        random_with_bounded_unsigned_pair(special_random_integer_vec_gen_var_1(config), |xs| {
            integer_vec_square_len(xs)
        })
        .map(|(xs, (lo, hi))| (xs, lo, hi)),
    )
}

pub fn special_random_integer_vec_unsigned_unsigned_triple_gen_var_2(
    config: &GenConfig,
) -> It<(Vec<Integer>, u64, u64)> {
    Box::new(
        random_with_bounded_unsigned_pair(special_random_integer_vec_gen_var_2(config), |xs| {
            integer_vec_square_len(xs)
        })
        .map(|(xs, (lo, hi))| (xs, lo, hi)),
    )
}

pub fn special_random_integer_vec_unsigned_unsigned_triple_gen_var_3(
    config: &GenConfig,
) -> It<(Vec<Integer>, u64, u64)> {
    Box::new(
        random_with_bounded_unsigned_pair(special_random_integer_vec_gen_var_3(config), |xs| {
            integer_vec_square_len(xs)
        })
        .map(|(xs, (lo, hi))| (xs, lo, hi)),
    )
}

pub fn special_random_integer_vec_integer_vec_unsigned_triple_gen_var_1(
    config: &GenConfig,
) -> It<(Vec<Integer>, Vec<Integer>, u64)> {
    Box::new(
        random_with_bounded_unsigned(
            special_random_integer_vec_pair_gen_var_1(config),
            integer_vec_pair_len,
            1,
        )
        .map(|((xs, ys), n)| (xs, ys, n)),
    )
}

pub fn special_random_integer_vec_integer_vec_unsigned_triple_gen_var_2(
    config: &GenConfig,
) -> It<(Vec<Integer>, Vec<Integer>, u64)> {
    Box::new(
        random_with_bounded_unsigned(
            special_random_integer_vec_pair_gen_var_2(config),
            integer_vec_pair_len,
            1,
        )
        .map(|((xs, ys), n)| (xs, ys, n)),
    )
}

pub fn special_random_integer_vec_integer_vec_unsigned_triple_gen_var_3(
    config: &GenConfig,
) -> It<(Vec<Integer>, Vec<Integer>, u64)> {
    Box::new(
        random_with_bounded_unsigned(
            special_random_integer_vec_pair_gen_var_3(config),
            integer_vec_pair_len,
            1,
        )
        .map(|((xs, ys), n)| (xs, ys, n)),
    )
}

pub fn special_random_integer_vec_integer_vec_unsigned_triple_gen_var_4(
    config: &GenConfig,
) -> It<(Vec<Integer>, Vec<Integer>, u64)> {
    Box::new(
        random_with_bounded_unsigned(
            special_random_integer_vec_pair_gen_var_1(config),
            integer_vec_pair_len,
            0,
        )
        .map(|((xs, ys), n)| (xs, ys, n)),
    )
}

pub fn special_random_integer_vec_integer_vec_unsigned_unsigned_quadruple_gen_var_1(
    config: &GenConfig,
) -> It<(Vec<Integer>, Vec<Integer>, u64, u64)> {
    Box::new(
        random_with_bounded_unsigned_pair(
            special_random_integer_vec_pair_gen_var_1(config),
            integer_vec_pair_len,
        )
        .map(|((xs, ys), (lo, hi))| (xs, ys, lo, hi)),
    )
}

pub fn special_random_integer_vec_integer_vec_unsigned_unsigned_quadruple_gen_var_2(
    config: &GenConfig,
) -> It<(Vec<Integer>, Vec<Integer>, u64, u64)> {
    Box::new(
        random_with_bounded_unsigned_pair(
            special_random_integer_vec_pair_gen_var_2(config),
            integer_vec_pair_len,
        )
        .map(|((xs, ys), (lo, hi))| (xs, ys, lo, hi)),
    )
}

pub fn special_random_integer_vec_integer_vec_unsigned_unsigned_quadruple_gen_var_3(
    config: &GenConfig,
) -> It<(Vec<Integer>, Vec<Integer>, u64, u64)> {
    Box::new(
        random_with_bounded_unsigned_pair(
            special_random_integer_vec_pair_gen_var_3(config),
            integer_vec_pair_len,
        )
        .map(|((xs, ys), (lo, hi))| (xs, ys, lo, hi)),
    )
}

pub fn special_random_integer_vec_pair_gen_var_4(
    config: &GenConfig,
) -> It<(Vec<Integer>, Vec<Integer>)> {
    Box::new(
        random_integer_vec_mul_pairs(
            &|seed| special_random_nonempty_integer_vecs(seed, config, 64),
            |_, _| true,
        )
        .map(|(mut xs, mut ys)| {
            let len = xs.len().min(ys.len());
            xs.truncate(len);
            ys.truncate(len);
            (xs, ys)
        }),
    )
}

pub fn special_random_integer_vec_unsigned_pair_gen_var_4(
    config: &GenConfig,
) -> It<(Vec<Integer>, u64)> {
    random_with_bounded_unsigned(
        special_random_integer_vec_gen_var_1(config),
        |xs| u64::exact_from(xs.len()) + 1,
        1,
    )
}

pub fn special_random_integer_vec_integer_vec_unsigned_triple_gen_var_5(
    config: &GenConfig,
) -> It<(Vec<Integer>, Vec<Integer>, u64)> {
    Box::new(
        random_with_bounded_unsigned(
            special_random_integer_vec_pair_gen_var_1(config),
            |(xs, ys)| u64::exact_from(xs.len().min(ys.len())) + 1,
            1,
        )
        .map(|((xs, ys), n)| (xs, ys, n)),
    )
}

// -- IntegerMatrix --

pub fn special_random_integer_matrix_gen(config: &GenConfig) -> It<IntegerMatrix> {
    Box::new(striped_random_integer_matrices(
        EXAMPLE_SEED,
        config.get_or("mean_stripe_n", 32),
        config.get_or("mean_stripe_d", 1),
        config.get_or("mean_bits_n", 64),
        config.get_or("mean_bits_d", 1),
        config.get_or("mean_dimension_n", 4),
        config.get_or("mean_dimension_d", 1),
    ))
}

pub fn special_random_integer_matrix_gen_var_5(config: &GenConfig) -> It<IntegerMatrix> {
    Box::new(special_random_integer_matrix_gen(config).filter(|a| a.width() == a.height() + 1))
}

// A random matrix with at least one column, and two of its column indices drawn uniformly.
pub fn special_random_integer_matrix_unsigned_unsigned_triple_gen_var_3(
    config: &GenConfig,
) -> It<(IntegerMatrix, u64, u64)> {
    let mut ranges = VariableRangeGenerator::new(EXAMPLE_SEED.fork("indices"));
    Box::new(
        special_random_integer_matrix_gen(config)
            .filter(|m| m.width() != 0)
            .map(move |m| {
                let n = m.width();
                let i = ranges.next_less_than(n);
                let j = ranges.next_less_than(n);
                (m, i, j)
            }),
    )
}

// A random matrix with at least one row, and two of its row indices drawn uniformly.
pub fn special_random_integer_matrix_unsigned_unsigned_triple_gen_var_2(
    config: &GenConfig,
) -> It<(IntegerMatrix, u64, u64)> {
    let mut ranges = VariableRangeGenerator::new(EXAMPLE_SEED.fork("indices"));
    Box::new(
        special_random_integer_matrix_gen(config)
            .filter(|m| m.height() != 0)
            .map(move |m| {
                let n = m.height();
                let i = ranges.next_less_than(n);
                let j = ranges.next_less_than(n);
                (m, i, j)
            }),
    )
}

pub fn special_random_integer_matrix_natural_pair_gen(
    config: &GenConfig,
) -> It<(IntegerMatrix, Natural)> {
    Box::new(random_pairs(
        EXAMPLE_SEED,
        &|seed| {
            striped_random_integer_matrices(
                seed,
                config.get_or("mean_stripe_n", 32),
                config.get_or("mean_stripe_d", 1),
                config.get_or("mean_bits_n", 64),
                config.get_or("mean_bits_d", 1),
                config.get_or("mean_dimension_n", 4),
                config.get_or("mean_dimension_d", 1),
            )
        },
        &|seed| {
            striped_random_naturals(
                seed,
                config.get_or("mean_stripe_n", 32),
                config.get_or("mean_stripe_d", 1),
                config.get_or("mean_bits_n", 64),
                config.get_or("mean_bits_d", 1),
            )
        },
    ))
}

pub fn special_random_integer_matrix_unsigned_unsigned_unsigned_unsigned_quintuple_gen_var_1(
    config: &GenConfig,
) -> It<(IntegerMatrix, u64, u64, u64, u64)> {
    let mut ranges = VariableRangeGenerator::new(EXAMPLE_SEED.fork("windows"));
    Box::new(special_random_integer_matrix_gen(config).map(move |m| {
        let (r1, r2, c1, c2) = random_window_bounds(&mut ranges, m.height(), m.width());
        (m, r1, r2, c1, c2)
    }))
}

// A random matrix, a random shape that fits in it, a random position for that shape, and a matrix
// of that shape whose elements come from a separate stream.
pub fn special_random_integer_matrix_integer_matrix_unsigned_unsigned_quadruple_gen_var_1(
    config: &GenConfig,
) -> It<(IntegerMatrix, IntegerMatrix, u64, u64)> {
    let mut ranges = VariableRangeGenerator::new(EXAMPLE_SEED.fork("windows"));
    let mut xs = striped_random_integers(
        EXAMPLE_SEED.fork("elements"),
        config.get_or("mean_stripe_n", 32),
        config.get_or("mean_stripe_d", 1),
        config.get_or("mean_bits_n", 64),
        config.get_or("mean_bits_d", 1),
    );
    Box::new(special_random_integer_matrix_gen(config).map(move |m| {
        let (height, width) = (m.height(), m.width());
        let window_height = ranges.next_in_inclusive_range(0, height);
        let window_width = ranges.next_in_inclusive_range(0, width);
        let i = ranges.next_in_inclusive_range(0, height - window_height);
        let j = ranges.next_in_inclusive_range(0, width - window_width);
        let n = usize::exact_from(window_height * window_width);
        let w = IntegerMatrix::from_owned_elements(
            window_height,
            window_width,
            (&mut xs).take(n).collect(),
        );
        (m, w, i, j)
    }))
}

pub fn special_random_integer_matrix_natural_matrix_pair_gen(
    config: &GenConfig,
) -> It<(IntegerMatrix, NaturalMatrix)> {
    Box::new(random_pairs(
        EXAMPLE_SEED,
        &|seed| {
            striped_random_integer_matrices(
                seed,
                config.get_or("mean_stripe_n", 32),
                config.get_or("mean_stripe_d", 1),
                config.get_or("mean_bits_n", 64),
                config.get_or("mean_bits_d", 1),
                config.get_or("mean_dimension_n", 4),
                config.get_or("mean_dimension_d", 1),
            )
        },
        &|seed| {
            striped_random_natural_matrices(
                seed,
                config.get_or("mean_stripe_n", 32),
                config.get_or("mean_stripe_d", 1),
                config.get_or("mean_bits_n", 64),
                config.get_or("mean_bits_d", 1),
                config.get_or("mean_dimension_n", 4),
                config.get_or("mean_dimension_d", 1),
            )
        },
    ))
}

pub fn special_random_integer_matrix_gen_var_1(config: &GenConfig) -> It<IntegerMatrix> {
    Box::new(striped_random_integer_square_matrices(
        EXAMPLE_SEED,
        config.get_or("mean_stripe_n", 32),
        config.get_or("mean_stripe_d", 1),
        config.get_or("mean_bits_n", 64),
        config.get_or("mean_bits_d", 1),
        config.get_or("mean_size_n", 4),
        config.get_or("mean_size_d", 1),
    ))
}

pub fn special_random_integer_matrix_unsigned_unsigned_triple_gen_var_4(
    config: &GenConfig,
) -> It<(IntegerMatrix, u64, u64)> {
    Box::new(special_random_integer_matrix_gen_var_1(config).flat_map(square_matrix_positions))
}

pub fn special_random_integer_matrix_gen_var_4(config: &GenConfig) -> It<IntegerMatrix> {
    Box::new(special_random_integer_matrix_gen_var_1(config).filter(|a| a.height() <= 8))
}

pub fn special_random_integer_matrix_gen_var_2(config: &GenConfig) -> It<IntegerMatrix> {
    Box::new(special_random_integer_matrix_gen_var_1(config).filter(|a| a.height() <= 4))
}

pub fn special_random_integer_matrix_gen_var_3(config: &GenConfig) -> It<IntegerMatrix> {
    Box::new(special_random_integer_matrix_gen(config).filter(has_full_column_rank))
}

pub fn special_random_integer_matrix_gen_var_6(config: &GenConfig) -> It<IntegerMatrix> {
    Box::new(special_random_integer_matrix_gen(config).filter(has_full_row_rank))
}

pub fn special_random_integer_matrix_gen_var_7(config: &GenConfig) -> It<IntegerMatrix> {
    Box::new(
        random_vecs_min_length(
            EXAMPLE_SEED,
            1,
            &|seed| {
                striped_random_integers(
                    seed,
                    config.get_or("mean_stripe_n", 32),
                    config.get_or("mean_stripe_d", 1),
                    config.get_or("mean_bits_n", 64),
                    config.get_or("mean_bits_d", 1),
                )
            },
            config.get_or("mean_dimension_n", 8),
            config.get_or("mean_dimension_d", 1),
        )
        .map(integer_relation_matrix),
    )
}

pub fn special_random_integer_matrix_pair_gen(
    config: &GenConfig,
) -> It<(IntegerMatrix, IntegerMatrix)> {
    Box::new(random_pairs_from_single(special_random_integer_matrix_gen(
        config,
    )))
}

pub fn special_random_integer_matrix_integer_pair_gen(
    config: &GenConfig,
) -> It<(IntegerMatrix, Integer)> {
    Box::new(random_pairs(
        EXAMPLE_SEED,
        &|seed| {
            striped_random_integer_matrices(
                seed,
                config.get_or("mean_stripe_n", 32),
                config.get_or("mean_stripe_d", 1),
                config.get_or("mean_bits_n", 64),
                config.get_or("mean_bits_d", 1),
                config.get_or("mean_dimension_n", 4),
                config.get_or("mean_dimension_d", 1),
            )
        },
        &|seed| {
            striped_random_integers(
                seed,
                config.get_or("mean_stripe_n", 32),
                config.get_or("mean_stripe_d", 1),
                config.get_or("mean_bits_n", 64),
                config.get_or("mean_bits_d", 1),
            )
        },
    ))
}

pub fn special_random_integer_matrix_triple_gen(
    config: &GenConfig,
) -> It<(IntegerMatrix, IntegerMatrix, IntegerMatrix)> {
    Box::new(random_triples_from_single(
        special_random_integer_matrix_gen(config),
    ))
}

// Pairs of matrices of the same random shape.
pub fn special_random_integer_matrix_pair_gen_var_1(
    config: &GenConfig,
) -> It<(IntegerMatrix, IntegerMatrix)> {
    let mut xs = striped_random_integers(
        EXAMPLE_SEED.fork("elements"),
        config.get_or("mean_stripe_n", 32),
        config.get_or("mean_stripe_d", 1),
        config.get_or("mean_bits_n", 64),
        config.get_or("mean_bits_d", 1),
    );
    Box::new(
        random_pairs_from_single(geometric_random_unsigneds::<u64>(
            EXAMPLE_SEED.fork("dimensions"),
            config.get_or("mean_dimension_n", 4),
            config.get_or("mean_dimension_d", 1),
        ))
        .map(move |(height, width)| {
            let n = usize::exact_from(height * width);
            let a = IntegerMatrix::from_owned_elements(height, width, (&mut xs).take(n).collect());
            let b = IntegerMatrix::from_owned_elements(height, width, (&mut xs).take(n).collect());
            (a, b)
        }),
    )
}

pub fn special_random_integer_matrix_integer_matrix_integer_triple_gen_var_1(
    config: &GenConfig,
) -> It<(IntegerMatrix, IntegerMatrix, Integer)> {
    Box::new(
        special_random_integer_matrix_pair_gen_var_1(config)
            .zip(striped_random_integers(
                EXAMPLE_SEED.fork("c"),
                config.get_or("mean_stripe_n", 32),
                config.get_or("mean_stripe_d", 1),
                config.get_or("mean_bits_n", 64),
                config.get_or("mean_bits_d", 1),
            ))
            .map(|((a, b), c)| (a, b, c)),
    )
}

// Pairs of matrices of the same random width, with random heights.
pub fn special_random_integer_matrix_pair_gen_var_2(
    config: &GenConfig,
) -> It<(IntegerMatrix, IntegerMatrix)> {
    let mut xs = striped_random_integers(
        EXAMPLE_SEED.fork("elements"),
        config.get_or("mean_stripe_n", 32),
        config.get_or("mean_stripe_d", 1),
        config.get_or("mean_bits_n", 64),
        config.get_or("mean_bits_d", 1),
    );
    Box::new(
        random_triples_from_single(geometric_random_unsigneds::<u64>(
            EXAMPLE_SEED.fork("dimensions"),
            config.get_or("mean_dimension_n", 4),
            config.get_or("mean_dimension_d", 1),
        ))
        .map(move |(h1, h2, width)| {
            let n = usize::exact_from(h1 * width);
            let a = IntegerMatrix::from_owned_elements(h1, width, (&mut xs).take(n).collect());
            let n = usize::exact_from(h2 * width);
            let b = IntegerMatrix::from_owned_elements(h2, width, (&mut xs).take(n).collect());
            (a, b)
        }),
    )
}

// Pairs of matrices that can be multiplied: the width of the first is the height of the second.
pub fn special_random_integer_matrix_pair_gen_var_4(
    config: &GenConfig,
) -> It<(IntegerMatrix, IntegerMatrix)> {
    let mut xs = striped_random_integers(
        EXAMPLE_SEED.fork("elements"),
        config.get_or("mean_stripe_n", 32),
        config.get_or("mean_stripe_d", 1),
        config.get_or("mean_bits_n", 64),
        config.get_or("mean_bits_d", 1),
    );
    Box::new(
        random_triples_from_single(geometric_random_unsigneds::<u64>(
            EXAMPLE_SEED.fork("dimensions"),
            config.get_or("mean_dimension_n", 4),
            config.get_or("mean_dimension_d", 1),
        ))
        .map(move |(height, inner, width)| {
            let n = usize::exact_from(height * inner);
            let a = IntegerMatrix::from_owned_elements(height, inner, (&mut xs).take(n).collect());
            let n = usize::exact_from(inner * width);
            let b = IntegerMatrix::from_owned_elements(inner, width, (&mut xs).take(n).collect());
            (a, b)
        }),
    )
}

// Pairs of matrices that can be multiplied, where every element fits in a small `fmpz`: it has at
// most `Limb::WIDTH - 2` significant bits.
pub fn special_random_integer_matrix_pair_gen_var_5(
    config: &GenConfig,
) -> It<(IntegerMatrix, IntegerMatrix)> {
    let mut xs = striped_random_integers(
        EXAMPLE_SEED.fork("elements"),
        config.get_or("mean_stripe_n", 32),
        config.get_or("mean_stripe_d", 1),
        config.get_or("mean_bits_n", 16),
        config.get_or("mean_bits_d", 1),
    )
    .filter(|x| x.significant_bits() <= Limb::WIDTH - 2);
    Box::new(
        random_triples_from_single(geometric_random_unsigneds::<u64>(
            EXAMPLE_SEED.fork("dimensions"),
            config.get_or("mean_dimension_n", 4),
            config.get_or("mean_dimension_d", 1),
        ))
        .map(move |(height, inner, width)| {
            let n = usize::exact_from(height * inner);
            let a = IntegerMatrix::from_owned_elements(height, inner, (&mut xs).take(n).collect());
            let n = usize::exact_from(inner * width);
            let b = IntegerMatrix::from_owned_elements(inner, width, (&mut xs).take(n).collect());
            (a, b)
        }),
    )
}

// Pairs of matrices that can be multiplied, where every element fits in a signed double limb.
pub fn special_random_integer_matrix_pair_gen_var_6(
    config: &GenConfig,
) -> It<(IntegerMatrix, IntegerMatrix)> {
    let mut xs = striped_random_integers(
        EXAMPLE_SEED.fork("elements"),
        config.get_or("mean_stripe_n", 32),
        config.get_or("mean_stripe_d", 1),
        config.get_or("mean_bits_n", 80),
        config.get_or("mean_bits_d", 1),
    )
    .filter(|x| x.significant_bits() < Limb::WIDTH << 1);
    Box::new(
        random_triples_from_single(geometric_random_unsigneds::<u64>(
            EXAMPLE_SEED.fork("dimensions"),
            config.get_or("mean_dimension_n", 4),
            config.get_or("mean_dimension_d", 1),
        ))
        .map(move |(height, inner, width)| {
            let n = usize::exact_from(height * inner);
            let a = IntegerMatrix::from_owned_elements(height, inner, (&mut xs).take(n).collect());
            let n = usize::exact_from(inner * width);
            let b = IntegerMatrix::from_owned_elements(inner, width, (&mut xs).take(n).collect());
            (a, b)
        }),
    )
}

pub fn special_random_integer_matrix_pair_gen_var_7(
    config: &GenConfig,
) -> It<(IntegerMatrix, IntegerMatrix)> {
    let mut xs = striped_random_integers(
        EXAMPLE_SEED.fork("elements"),
        config.get_or("mean_stripe_n", 32),
        config.get_or("mean_stripe_d", 1),
        config.get_or("mean_bits_n", 64),
        config.get_or("mean_bits_d", 1),
    );
    Box::new(
        random_pairs_from_single(geometric_random_unsigneds::<u64>(
            EXAMPLE_SEED.fork("dimensions"),
            config.get_or("mean_dimension_n", 4),
            config.get_or("mean_dimension_d", 1),
        ))
        .map(move |(n, width)| {
            let len = usize::exact_from(n * n);
            let a = IntegerMatrix::from_owned_elements(n, n, (&mut xs).take(len).collect());
            let len = usize::exact_from(n * width);
            let b = IntegerMatrix::from_owned_elements(n, width, (&mut xs).take(len).collect());
            (a, b)
        }),
    )
}

pub fn special_random_integer_matrix_pair_gen_var_8(
    config: &GenConfig,
) -> It<(IntegerMatrix, IntegerMatrix)> {
    Box::new(special_random_integer_matrix_pair_gen_var_7(config).filter(|(a, _)| a.height() <= 3))
}

// Pairs of matrices of the same random height, with random widths.
pub fn special_random_integer_matrix_pair_gen_var_3(
    config: &GenConfig,
) -> It<(IntegerMatrix, IntegerMatrix)> {
    let mut xs = striped_random_integers(
        EXAMPLE_SEED.fork("elements"),
        config.get_or("mean_stripe_n", 32),
        config.get_or("mean_stripe_d", 1),
        config.get_or("mean_bits_n", 64),
        config.get_or("mean_bits_d", 1),
    );
    Box::new(
        random_triples_from_single(geometric_random_unsigneds::<u64>(
            EXAMPLE_SEED.fork("dimensions"),
            config.get_or("mean_dimension_n", 4),
            config.get_or("mean_dimension_d", 1),
        ))
        .map(move |(height, w1, w2)| {
            let n = usize::exact_from(height * w1);
            let a = IntegerMatrix::from_owned_elements(height, w1, (&mut xs).take(n).collect());
            let n = usize::exact_from(height * w2);
            let b = IntegerMatrix::from_owned_elements(height, w2, (&mut xs).take(n).collect());
            (a, b)
        }),
    )
}

// A matrix of random shape and a vector whose dimension is the height of the matrix.
pub fn special_random_integer_matrix_integer_vector_pair_gen_var_2(
    config: &GenConfig,
) -> It<(IntegerMatrix, IntegerVector)> {
    let mut xs = striped_random_integers(
        EXAMPLE_SEED.fork("elements"),
        config.get_or("mean_stripe_n", 32),
        config.get_or("mean_stripe_d", 1),
        config.get_or("mean_bits_n", 64),
        config.get_or("mean_bits_d", 1),
    );
    Box::new(
        random_pairs_from_single(geometric_random_unsigneds::<u64>(
            EXAMPLE_SEED.fork("dimensions"),
            config.get_or("mean_dimension_n", 4),
            config.get_or("mean_dimension_d", 1),
        ))
        .map(move |(height, width)| {
            let n = usize::exact_from(height * width);
            let a = IntegerMatrix::from_owned_elements(height, width, (&mut xs).take(n).collect());
            let v = IntegerVector::from_owned_elements(
                (&mut xs).take(usize::exact_from(height)).collect(),
            );
            (a, v)
        }),
    )
}

// A matrix of random shape and a vector whose dimension is the width of the matrix.
pub fn special_random_integer_matrix_integer_vector_pair_gen_var_1(
    config: &GenConfig,
) -> It<(IntegerMatrix, IntegerVector)> {
    let mut xs = striped_random_integers(
        EXAMPLE_SEED.fork("elements"),
        config.get_or("mean_stripe_n", 32),
        config.get_or("mean_stripe_d", 1),
        config.get_or("mean_bits_n", 64),
        config.get_or("mean_bits_d", 1),
    );
    Box::new(
        random_pairs_from_single(geometric_random_unsigneds::<u64>(
            EXAMPLE_SEED.fork("dimensions"),
            config.get_or("mean_dimension_n", 4),
            config.get_or("mean_dimension_d", 1),
        ))
        .map(move |(height, width)| {
            let n = usize::exact_from(height * width);
            let a = IntegerMatrix::from_owned_elements(height, width, (&mut xs).take(n).collect());
            let v = IntegerVector::from_owned_elements(
                (&mut xs).take(usize::exact_from(width)).collect(),
            );
            (a, v)
        }),
    )
}

// Triples of matrices of the same random shape.
pub fn special_random_integer_matrix_triple_gen_var_1(
    config: &GenConfig,
) -> It<(IntegerMatrix, IntegerMatrix, IntegerMatrix)> {
    let mut xs = striped_random_integers(
        EXAMPLE_SEED.fork("elements"),
        config.get_or("mean_stripe_n", 32),
        config.get_or("mean_stripe_d", 1),
        config.get_or("mean_bits_n", 64),
        config.get_or("mean_bits_d", 1),
    );
    Box::new(
        random_pairs_from_single(geometric_random_unsigneds::<u64>(
            EXAMPLE_SEED.fork("dimensions"),
            config.get_or("mean_dimension_n", 4),
            config.get_or("mean_dimension_d", 1),
        ))
        .map(move |(height, width)| {
            let n = usize::exact_from(height * width);
            let a = IntegerMatrix::from_owned_elements(height, width, (&mut xs).take(n).collect());
            let b = IntegerMatrix::from_owned_elements(height, width, (&mut xs).take(n).collect());
            let c = IntegerMatrix::from_owned_elements(height, width, (&mut xs).take(n).collect());
            (a, b, c)
        }),
    )
}

pub fn special_random_integer_matrix_unsigned_unsigned_triple_gen(
    config: &GenConfig,
) -> It<(IntegerMatrix, u64, u64)> {
    Box::new(
        special_random_integer_matrix_gen(config)
            .zip(random_pairs_from_single(geometric_random_unsigneds::<u64>(
                EXAMPLE_SEED.fork("indices"),
                config.get_or("mean_dimension_n", 4),
                config.get_or("mean_dimension_d", 1),
            )))
            .map(|(m, (i, j))| (m, i, j)),
    )
}

pub fn special_random_integer_matrix_unsigned_unsigned_triple_gen_var_1(
    config: &GenConfig,
) -> It<(IntegerMatrix, usize, usize)> {
    Box::new(special_random_integer_matrix_gen(config).flat_map(matrix_positions))
}

pub fn special_random_integer_matrix_unsigned_pair_gen_var_2(
    config: &GenConfig,
) -> It<(IntegerMatrix, u64)> {
    Box::new(
        special_random_integer_matrix_gen(config)
            .flat_map(|m| (0..m.height()).map(move |i| (m.clone(), i))),
    )
}

pub fn special_random_integer_matrix_unsigned_integer_triple_gen_var_1(
    config: &GenConfig,
) -> It<(IntegerMatrix, u64, Integer)> {
    let ds = striped_random_integers(
        EXAMPLE_SEED.fork("scalar"),
        config.get_or("mean_stripe_n", 32),
        config.get_or("mean_stripe_d", 1),
        config.get_or("mean_bits_n", 64),
        config.get_or("mean_bits_d", 1),
    );
    Box::new(
        special_random_integer_matrix_gen_var_1(config)
            .flat_map(|m| (0..m.height()).map(move |r| (m.clone(), r)))
            .zip(ds)
            .map(|((m, r), d)| (m, r, d)),
    )
}

pub fn special_random_integer_matrix_unsigned_pair_gen_var_3(
    config: &GenConfig,
) -> It<(IntegerMatrix, u64)> {
    Box::new(
        special_random_integer_matrix_gen(config)
            .flat_map(|m| (0..m.width()).map(move |i| (m.clone(), i))),
    )
}

pub fn special_random_integer_matrix_unsigned_integer_vector_triple_gen_var_1(
    config: &GenConfig,
) -> It<(IntegerMatrix, u64, IntegerVector)> {
    let mut xs = striped_random_integers(
        EXAMPLE_SEED.fork("vector"),
        config.get_or("mean_stripe_n", 32),
        config.get_or("mean_stripe_d", 1),
        config.get_or("mean_bits_n", 64),
        config.get_or("mean_bits_d", 1),
    );
    Box::new(
        special_random_integer_matrix_unsigned_pair_gen_var_2(config).map(move |(m, i)| {
            let v = (&mut xs).take(usize::exact_from(m.width())).collect();
            (m, i, v)
        }),
    )
}

pub fn special_random_integer_matrix_unsigned_integer_vector_triple_gen_var_2(
    config: &GenConfig,
) -> It<(IntegerMatrix, u64, IntegerVector)> {
    let mut xs = striped_random_integers(
        EXAMPLE_SEED.fork("vector"),
        config.get_or("mean_stripe_n", 32),
        config.get_or("mean_stripe_d", 1),
        config.get_or("mean_bits_n", 64),
        config.get_or("mean_bits_d", 1),
    );
    Box::new(
        special_random_integer_matrix_unsigned_pair_gen_var_3(config).map(move |(m, i)| {
            let v = (&mut xs).take(usize::exact_from(m.height())).collect();
            (m, i, v)
        }),
    )
}

// -- IntegerVector --

pub fn special_random_integer_vector_gen(config: &GenConfig) -> It<IntegerVector> {
    Box::new(striped_random_integer_vectors(
        EXAMPLE_SEED,
        config.get_or("mean_stripe_n", 32),
        config.get_or("mean_stripe_d", 1),
        config.get_or("mean_bits_n", 64),
        config.get_or("mean_bits_d", 1),
        config.get_or("mean_length_n", 4),
        config.get_or("mean_length_d", 1),
    ))
}

pub fn special_random_integer_vector_gen_var_1(config: &GenConfig) -> It<IntegerVector> {
    Box::new(striped_random_integer_vectors_with_dimension(
        EXAMPLE_SEED,
        3,
        config.get_or("mean_stripe_n", 32),
        config.get_or("mean_stripe_d", 1),
        config.get_or("mean_bits_n", 64),
        config.get_or("mean_bits_d", 1),
    ))
}

pub fn special_random_integer_vector_pair_gen(
    config: &GenConfig,
) -> It<(IntegerVector, IntegerVector)> {
    Box::new(random_pairs_from_single(striped_random_integer_vectors(
        EXAMPLE_SEED,
        config.get_or("mean_stripe_n", 32),
        config.get_or("mean_stripe_d", 1),
        config.get_or("mean_bits_n", 64),
        config.get_or("mean_bits_d", 1),
        config.get_or("mean_length_n", 4),
        config.get_or("mean_length_d", 1),
    )))
}

pub fn special_random_integer_vector_unsigned_pair_gen_var_1(
    config: &GenConfig,
) -> It<(IntegerVector, usize)> {
    Box::new(
        special_random_integer_vector_gen(config)
            .flat_map(|v| (0..v.elements.len()).map(move |i| (v.clone(), i))),
    )
}

pub fn special_random_integer_vector_natural_vector_pair_gen(
    config: &GenConfig,
) -> It<(IntegerVector, NaturalVector)> {
    Box::new(random_pairs(
        EXAMPLE_SEED,
        &|seed| {
            striped_random_integer_vectors(
                seed,
                config.get_or("mean_stripe_n", 32),
                config.get_or("mean_stripe_d", 1),
                config.get_or("mean_bits_n", 64),
                config.get_or("mean_bits_d", 1),
                config.get_or("mean_length_n", 4),
                config.get_or("mean_length_d", 1),
            )
        },
        &|seed| {
            striped_random_natural_vectors(
                seed,
                config.get_or("mean_stripe_n", 32),
                config.get_or("mean_stripe_d", 1),
                config.get_or("mean_bits_n", 64),
                config.get_or("mean_bits_d", 1),
                config.get_or("mean_length_n", 4),
                config.get_or("mean_length_d", 1),
            )
        },
    ))
}

pub fn special_random_integer_vector_unsigned_vector_pair_gen<T: PrimitiveUnsigned>(
    config: &GenConfig,
) -> It<(IntegerVector, UnsignedVector<T>)> {
    Box::new(random_pairs(
        EXAMPLE_SEED,
        &|seed| {
            striped_random_integer_vectors(
                seed,
                config.get_or("mean_stripe_n", 32),
                config.get_or("mean_stripe_d", 1),
                config.get_or("mean_bits_n", 64),
                config.get_or("mean_bits_d", 1),
                config.get_or("mean_length_n", 4),
                config.get_or("mean_length_d", 1),
            )
        },
        &|seed| {
            striped_random_unsigned_vectors(
                seed,
                config.get_or("mean_unsigned_stripe_n", T::WIDTH >> 1),
                config.get_or("mean_unsigned_stripe_d", 1),
                config.get_or("mean_length_n", 4),
                config.get_or("mean_length_d", 1),
            )
        },
    ))
}

pub fn special_random_integer_vector_triple_gen(
    config: &GenConfig,
) -> It<(IntegerVector, IntegerVector, IntegerVector)> {
    Box::new(random_triples_from_single(striped_random_integer_vectors(
        EXAMPLE_SEED,
        config.get_or("mean_stripe_n", 32),
        config.get_or("mean_stripe_d", 1),
        config.get_or("mean_bits_n", 64),
        config.get_or("mean_bits_d", 1),
        config.get_or("mean_length_n", 4),
        config.get_or("mean_length_d", 1),
    )))
}

pub fn special_random_integer_vector_pair_gen_var_1(
    config: &GenConfig,
) -> It<(IntegerVector, IntegerVector)> {
    Box::new(
        random_vecs(
            EXAMPLE_SEED,
            &|seed| {
                random_pairs_from_single(striped_random_integers(
                    seed,
                    config.get_or("mean_stripe_n", 32),
                    config.get_or("mean_stripe_d", 1),
                    config.get_or("mean_bits_n", 64),
                    config.get_or("mean_bits_d", 1),
                ))
            },
            config.get_or("mean_length_n", 4),
            config.get_or("mean_length_d", 1),
        )
        .map(|ps| {
            let (xs, ys) = ps.into_iter().unzip();
            (
                IntegerVector { elements: xs },
                IntegerVector { elements: ys },
            )
        }),
    )
}

pub fn special_random_integer_vector_integer_vector_integer_triple_gen_var_1(
    config: &GenConfig,
) -> It<(IntegerVector, IntegerVector, Integer)> {
    Box::new(
        special_random_integer_vector_pair_gen_var_1(config)
            .zip(striped_random_integers(
                EXAMPLE_SEED.fork("c"),
                config.get_or("mean_stripe_n", 32),
                config.get_or("mean_stripe_d", 1),
                config.get_or("mean_bits_n", 64),
                config.get_or("mean_bits_d", 1),
            ))
            .map(|((v, w), c)| (v, w, c)),
    )
}

pub fn special_random_integer_vector_integer_vector_integer_unsigned_quadruple_gen_var_1(
    config: &GenConfig,
) -> It<(IntegerVector, IntegerVector, Integer, u64)> {
    Box::new(
        special_random_integer_vector_integer_vector_integer_triple_gen_var_1(config)
            .zip(geometric_random_unsigneds::<u64>(
                EXAMPLE_SEED.fork("bits"),
                config.get_or("mean_small_n", 64),
                config.get_or("mean_small_d", 1),
            ))
            .map(|((v, w, c), bits)| (v, w, c, bits)),
    )
}

pub fn special_random_integer_vector_triple_gen_var_1(
    config: &GenConfig,
) -> It<(IntegerVector, IntegerVector, IntegerVector)> {
    Box::new(
        random_vecs(
            EXAMPLE_SEED,
            &|seed| {
                random_triples_from_single(striped_random_integers(
                    seed,
                    config.get_or("mean_stripe_n", 32),
                    config.get_or("mean_stripe_d", 1),
                    config.get_or("mean_bits_n", 64),
                    config.get_or("mean_bits_d", 1),
                ))
            },
            config.get_or("mean_length_n", 4),
            config.get_or("mean_length_d", 1),
        )
        .map(|ts| {
            let mut xs = Vec::with_capacity(ts.len());
            let mut ys = Vec::with_capacity(ts.len());
            let mut zs = Vec::with_capacity(ts.len());
            for (x, y, z) in ts {
                xs.push(x);
                ys.push(y);
                zs.push(z);
            }
            (
                IntegerVector { elements: xs },
                IntegerVector { elements: ys },
                IntegerVector { elements: zs },
            )
        }),
    )
}

pub fn special_random_integer_vector_pair_gen_var_2(
    config: &GenConfig,
) -> It<(IntegerVector, IntegerVector)> {
    Box::new(random_pairs_from_single(
        striped_random_integer_vectors_with_dimension(
            EXAMPLE_SEED,
            3,
            config.get_or("mean_stripe_n", 32),
            config.get_or("mean_stripe_d", 1),
            config.get_or("mean_bits_n", 64),
            config.get_or("mean_bits_d", 1),
        ),
    ))
}

pub fn special_random_integer_vector_triple_gen_var_2(
    config: &GenConfig,
) -> It<(IntegerVector, IntegerVector, IntegerVector)> {
    Box::new(random_triples_from_single(
        striped_random_integer_vectors_with_dimension(
            EXAMPLE_SEED,
            3,
            config.get_or("mean_stripe_n", 32),
            config.get_or("mean_stripe_d", 1),
            config.get_or("mean_bits_n", 64),
            config.get_or("mean_bits_d", 1),
        ),
    ))
}

// -- NaturalMatrix --

pub fn special_random_natural_matrix_gen(config: &GenConfig) -> It<NaturalMatrix> {
    Box::new(striped_random_natural_matrices(
        EXAMPLE_SEED,
        config.get_or("mean_stripe_n", 32),
        config.get_or("mean_stripe_d", 1),
        config.get_or("mean_bits_n", 64),
        config.get_or("mean_bits_d", 1),
        config.get_or("mean_dimension_n", 4),
        config.get_or("mean_dimension_d", 1),
    ))
}

// A random matrix with at least one column, and two of its column indices drawn uniformly.
pub fn special_random_natural_matrix_unsigned_unsigned_triple_gen_var_4(
    config: &GenConfig,
) -> It<(NaturalMatrix, u64, u64)> {
    let mut ranges = VariableRangeGenerator::new(EXAMPLE_SEED.fork("indices"));
    Box::new(
        special_random_natural_matrix_gen(config)
            .filter(|m| m.width() != 0)
            .map(move |m| {
                let n = m.width();
                let i = ranges.next_less_than(n);
                let j = ranges.next_less_than(n);
                (m, i, j)
            }),
    )
}

// A random matrix with at least one row, and two of its row indices drawn uniformly.
pub fn special_random_natural_matrix_unsigned_unsigned_triple_gen_var_3(
    config: &GenConfig,
) -> It<(NaturalMatrix, u64, u64)> {
    let mut ranges = VariableRangeGenerator::new(EXAMPLE_SEED.fork("indices"));
    Box::new(
        special_random_natural_matrix_gen(config)
            .filter(|m| m.height() != 0)
            .map(move |m| {
                let n = m.height();
                let i = ranges.next_less_than(n);
                let j = ranges.next_less_than(n);
                (m, i, j)
            }),
    )
}

pub fn special_random_natural_matrix_unsigned_unsigned_unsigned_unsigned_quintuple_gen_var_1(
    config: &GenConfig,
) -> It<(NaturalMatrix, u64, u64, u64, u64)> {
    let mut ranges = VariableRangeGenerator::new(EXAMPLE_SEED.fork("windows"));
    Box::new(special_random_natural_matrix_gen(config).map(move |m| {
        let (r1, r2, c1, c2) = random_window_bounds(&mut ranges, m.height(), m.width());
        (m, r1, r2, c1, c2)
    }))
}

// A random matrix, a random shape that fits in it, a random position for that shape, and a matrix
// of that shape whose elements come from a separate stream.
pub fn special_random_natural_matrix_natural_matrix_unsigned_unsigned_quadruple_gen_var_1(
    config: &GenConfig,
) -> It<(NaturalMatrix, NaturalMatrix, u64, u64)> {
    let mut ranges = VariableRangeGenerator::new(EXAMPLE_SEED.fork("windows"));
    let mut xs = striped_random_naturals(
        EXAMPLE_SEED.fork("elements"),
        config.get_or("mean_stripe_n", 32),
        config.get_or("mean_stripe_d", 1),
        config.get_or("mean_bits_n", 64),
        config.get_or("mean_bits_d", 1),
    );
    Box::new(special_random_natural_matrix_gen(config).map(move |m| {
        let (height, width) = (m.height(), m.width());
        let window_height = ranges.next_in_inclusive_range(0, height);
        let window_width = ranges.next_in_inclusive_range(0, width);
        let i = ranges.next_in_inclusive_range(0, height - window_height);
        let j = ranges.next_in_inclusive_range(0, width - window_width);
        let n = usize::exact_from(window_height * window_width);
        let w = NaturalMatrix::from_owned_elements(
            window_height,
            window_width,
            (&mut xs).take(n).collect(),
        );
        (m, w, i, j)
    }))
}

pub fn special_random_natural_matrix_unsigned_pair_gen(
    config: &GenConfig,
) -> It<(NaturalMatrix, u64)> {
    Box::new(random_pairs(
        EXAMPLE_SEED,
        &|seed| {
            striped_random_natural_matrices(
                seed,
                config.get_or("mean_stripe_n", 32),
                config.get_or("mean_stripe_d", 1),
                config.get_or("mean_bits_n", 64),
                config.get_or("mean_bits_d", 1),
                config.get_or("mean_dimension_n", 4),
                config.get_or("mean_dimension_d", 1),
            )
        },
        &|seed| random_unsigned_inclusive_range(seed, 0, 19),
    ))
}

pub fn special_random_natural_matrix_unsigned_pair_gen_var_7(
    config: &GenConfig,
) -> It<(NaturalMatrix, u64)> {
    Box::new(random_pairs(
        EXAMPLE_SEED,
        &|seed| {
            striped_random_natural_square_matrices(
                seed,
                config.get_or("mean_stripe_n", 32),
                config.get_or("mean_stripe_d", 1),
                config.get_or("mean_bits_n", 32),
                config.get_or("mean_bits_d", 1),
                config.get_or("mean_size_n", 3),
                config.get_or("mean_size_d", 1),
            )
        },
        &|seed| random_unsigned_inclusive_range(seed, 0, 19),
    ))
}

pub fn special_random_integer_matrix_unsigned_pair_gen(
    config: &GenConfig,
) -> It<(IntegerMatrix, u64)> {
    Box::new(random_pairs(
        EXAMPLE_SEED,
        &|seed| {
            striped_random_integer_matrices(
                seed,
                config.get_or("mean_stripe_n", 32),
                config.get_or("mean_stripe_d", 1),
                config.get_or("mean_bits_n", 64),
                config.get_or("mean_bits_d", 1),
                config.get_or("mean_dimension_n", 4),
                config.get_or("mean_dimension_d", 1),
            )
        },
        &|seed| random_unsigned_inclusive_range(seed, 0, 19),
    ))
}

pub fn special_random_integer_matrix_unsigned_pair_gen_var_5(
    config: &GenConfig,
) -> It<(IntegerMatrix, u64)> {
    Box::new(random_pairs(
        EXAMPLE_SEED,
        &|seed| {
            striped_random_integer_square_matrices(
                seed,
                config.get_or("mean_stripe_n", 32),
                config.get_or("mean_stripe_d", 1),
                config.get_or("mean_bits_n", 32),
                config.get_or("mean_bits_d", 1),
                config.get_or("mean_size_n", 3),
                config.get_or("mean_size_d", 1),
            )
        },
        &|seed| random_unsigned_inclusive_range(seed, 0, 19),
    ))
}

pub fn special_random_natural_matrix_unsigned_pair_gen_var_1<T: PrimitiveUnsigned>(
    config: &GenConfig,
) -> It<(NaturalMatrix, T)> {
    Box::new(random_pairs(
        EXAMPLE_SEED,
        &|seed| {
            striped_random_natural_matrices(
                seed,
                config.get_or("mean_stripe_n", 32),
                config.get_or("mean_stripe_d", 1),
                config.get_or("mean_bits_n", 64),
                config.get_or("mean_bits_d", 1),
                config.get_or("mean_dimension_n", 4),
                config.get_or("mean_dimension_d", 1),
            )
        },
        &|seed| {
            striped_random_unsigneds(
                seed,
                config.get_or("mean_unsigned_stripe_n", T::WIDTH >> 1),
                config.get_or("mean_unsigned_stripe_d", 1),
            )
        },
    ))
}

pub fn special_random_natural_matrix_unsigned_pair_gen_var_5<T: PrimitiveUnsigned>(
    config: &GenConfig,
) -> It<(NaturalMatrix, T)> {
    Box::new(random_pairs(
        EXAMPLE_SEED,
        &|seed| {
            striped_random_natural_matrices(
                seed,
                config.get_or("mean_stripe_n", 32),
                config.get_or("mean_stripe_d", 1),
                config.get_or("mean_bits_n", 64),
                config.get_or("mean_bits_d", 1),
                config.get_or("mean_dimension_n", 4),
                config.get_or("mean_dimension_d", 1),
            )
        },
        &|seed| {
            geometric_random_unsigneds(
                seed,
                config.get_or("mean_small_n", 64),
                config.get_or("mean_small_d", 1),
            )
        },
    ))
}

pub fn special_random_natural_matrix_signed_pair_gen_var_1<T: PrimitiveSigned>(
    config: &GenConfig,
) -> It<(NaturalMatrix, T)> {
    Box::new(random_pairs(
        EXAMPLE_SEED,
        &|seed| {
            striped_random_natural_matrices(
                seed,
                config.get_or("mean_stripe_n", 32),
                config.get_or("mean_stripe_d", 1),
                config.get_or("mean_bits_n", 64),
                config.get_or("mean_bits_d", 1),
                config.get_or("mean_dimension_n", 4),
                config.get_or("mean_dimension_d", 1),
            )
        },
        &|seed| {
            geometric_random_signeds(
                seed,
                config.get_or("mean_small_n", 64),
                config.get_or("mean_small_d", 1),
            )
        },
    ))
}

pub fn special_random_natural_matrix_unsigned_rounding_mode_triple_gen_var_1<T: PrimitiveUnsigned>(
    config: &GenConfig,
) -> It<(NaturalMatrix, T, RoundingMode)>
where
    NaturalMatrix: Shl<T, Output = NaturalMatrix>,
{
    Box::new(
        random_triples(
            EXAMPLE_SEED,
            &|seed| {
                striped_random_natural_matrices(
                    seed,
                    config.get_or("mean_stripe_n", 32),
                    config.get_or("mean_stripe_d", 1),
                    config.get_or("mean_bits_n", 64),
                    config.get_or("mean_bits_d", 1),
                    config.get_or("mean_dimension_n", 4),
                    config.get_or("mean_dimension_d", 1),
                )
            },
            &|seed| {
                geometric_random_unsigneds(
                    seed,
                    config.get_or("mean_small_n", 64),
                    config.get_or("mean_small_d", 1),
                )
            },
            &random_rounding_modes,
        )
        .map(|(v, i, rm)| (if rm == Exact { v << i } else { v }, i, rm)),
    )
}

pub fn special_random_natural_matrix_signed_rounding_mode_triple_gen_var_1<T: PrimitiveSigned>(
    config: &GenConfig,
) -> It<(NaturalMatrix, T, RoundingMode)>
where
    NaturalMatrix: Shr<T, Output = NaturalMatrix>,
{
    Box::new(
        random_triples(
            EXAMPLE_SEED,
            &|seed| {
                striped_random_natural_matrices(
                    seed,
                    config.get_or("mean_stripe_n", 32),
                    config.get_or("mean_stripe_d", 1),
                    config.get_or("mean_bits_n", 64),
                    config.get_or("mean_bits_d", 1),
                    config.get_or("mean_dimension_n", 4),
                    config.get_or("mean_dimension_d", 1),
                )
            },
            &|seed| {
                geometric_random_signeds(
                    seed,
                    config.get_or("mean_small_n", 64),
                    config.get_or("mean_small_d", 1),
                )
            },
            &random_rounding_modes,
        )
        .map(|(v, i, rm)| {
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

pub fn special_random_natural_matrix_signed_rounding_mode_triple_gen_var_2<T: PrimitiveSigned>(
    config: &GenConfig,
) -> It<(NaturalMatrix, T, RoundingMode)>
where
    NaturalMatrix: Shl<T, Output = NaturalMatrix>,
{
    Box::new(
        random_triples(
            EXAMPLE_SEED,
            &|seed| {
                striped_random_natural_matrices(
                    seed,
                    config.get_or("mean_stripe_n", 32),
                    config.get_or("mean_stripe_d", 1),
                    config.get_or("mean_bits_n", 64),
                    config.get_or("mean_bits_d", 1),
                    config.get_or("mean_dimension_n", 4),
                    config.get_or("mean_dimension_d", 1),
                )
            },
            &|seed| {
                geometric_random_signeds(
                    seed,
                    config.get_or("mean_small_n", 64),
                    config.get_or("mean_small_d", 1),
                )
            },
            &random_rounding_modes,
        )
        .map(|(v, i, rm)| {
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

pub fn special_random_integer_matrix_unsigned_pair_gen_var_1<T: PrimitiveUnsigned>(
    config: &GenConfig,
) -> It<(IntegerMatrix, T)> {
    Box::new(random_pairs(
        EXAMPLE_SEED,
        &|seed| {
            striped_random_integer_matrices(
                seed,
                config.get_or("mean_stripe_n", 32),
                config.get_or("mean_stripe_d", 1),
                config.get_or("mean_bits_n", 64),
                config.get_or("mean_bits_d", 1),
                config.get_or("mean_dimension_n", 4),
                config.get_or("mean_dimension_d", 1),
            )
        },
        &|seed| {
            striped_random_unsigneds(
                seed,
                config.get_or("mean_unsigned_stripe_n", T::WIDTH >> 1),
                config.get_or("mean_unsigned_stripe_d", 1),
            )
        },
    ))
}

pub fn special_random_integer_matrix_unsigned_pair_gen_var_4<T: PrimitiveUnsigned>(
    config: &GenConfig,
) -> It<(IntegerMatrix, T)> {
    Box::new(random_pairs(
        EXAMPLE_SEED,
        &|seed| {
            striped_random_integer_matrices(
                seed,
                config.get_or("mean_stripe_n", 32),
                config.get_or("mean_stripe_d", 1),
                config.get_or("mean_bits_n", 64),
                config.get_or("mean_bits_d", 1),
                config.get_or("mean_dimension_n", 4),
                config.get_or("mean_dimension_d", 1),
            )
        },
        &|seed| {
            geometric_random_unsigneds(
                seed,
                config.get_or("mean_small_n", 64),
                config.get_or("mean_small_d", 1),
            )
        },
    ))
}

pub fn special_random_integer_matrix_signed_pair_gen_var_1<T: PrimitiveSigned>(
    config: &GenConfig,
) -> It<(IntegerMatrix, T)> {
    Box::new(random_pairs(
        EXAMPLE_SEED,
        &|seed| {
            striped_random_integer_matrices(
                seed,
                config.get_or("mean_stripe_n", 32),
                config.get_or("mean_stripe_d", 1),
                config.get_or("mean_bits_n", 64),
                config.get_or("mean_bits_d", 1),
                config.get_or("mean_dimension_n", 4),
                config.get_or("mean_dimension_d", 1),
            )
        },
        &|seed| {
            geometric_random_signeds(
                seed,
                config.get_or("mean_small_n", 64),
                config.get_or("mean_small_d", 1),
            )
        },
    ))
}

pub fn special_random_integer_matrix_unsigned_rounding_mode_triple_gen_var_1<T: PrimitiveUnsigned>(
    config: &GenConfig,
) -> It<(IntegerMatrix, T, RoundingMode)>
where
    IntegerMatrix: Shl<T, Output = IntegerMatrix>,
{
    Box::new(
        random_triples(
            EXAMPLE_SEED,
            &|seed| {
                striped_random_integer_matrices(
                    seed,
                    config.get_or("mean_stripe_n", 32),
                    config.get_or("mean_stripe_d", 1),
                    config.get_or("mean_bits_n", 64),
                    config.get_or("mean_bits_d", 1),
                    config.get_or("mean_dimension_n", 4),
                    config.get_or("mean_dimension_d", 1),
                )
            },
            &|seed| {
                geometric_random_unsigneds(
                    seed,
                    config.get_or("mean_small_n", 64),
                    config.get_or("mean_small_d", 1),
                )
            },
            &random_rounding_modes,
        )
        .map(|(v, i, rm)| (if rm == Exact { v << i } else { v }, i, rm)),
    )
}

pub fn special_random_integer_matrix_signed_rounding_mode_triple_gen_var_1<T: PrimitiveSigned>(
    config: &GenConfig,
) -> It<(IntegerMatrix, T, RoundingMode)>
where
    IntegerMatrix: Shr<T, Output = IntegerMatrix>,
{
    Box::new(
        random_triples(
            EXAMPLE_SEED,
            &|seed| {
                striped_random_integer_matrices(
                    seed,
                    config.get_or("mean_stripe_n", 32),
                    config.get_or("mean_stripe_d", 1),
                    config.get_or("mean_bits_n", 64),
                    config.get_or("mean_bits_d", 1),
                    config.get_or("mean_dimension_n", 4),
                    config.get_or("mean_dimension_d", 1),
                )
            },
            &|seed| {
                geometric_random_signeds(
                    seed,
                    config.get_or("mean_small_n", 64),
                    config.get_or("mean_small_d", 1),
                )
            },
            &random_rounding_modes,
        )
        .map(|(v, i, rm)| {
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

pub fn special_random_integer_matrix_signed_rounding_mode_triple_gen_var_2<T: PrimitiveSigned>(
    config: &GenConfig,
) -> It<(IntegerMatrix, T, RoundingMode)>
where
    IntegerMatrix: Shl<T, Output = IntegerMatrix>,
{
    Box::new(
        random_triples(
            EXAMPLE_SEED,
            &|seed| {
                striped_random_integer_matrices(
                    seed,
                    config.get_or("mean_stripe_n", 32),
                    config.get_or("mean_stripe_d", 1),
                    config.get_or("mean_bits_n", 64),
                    config.get_or("mean_bits_d", 1),
                    config.get_or("mean_dimension_n", 4),
                    config.get_or("mean_dimension_d", 1),
                )
            },
            &|seed| {
                geometric_random_signeds(
                    seed,
                    config.get_or("mean_small_n", 64),
                    config.get_or("mean_small_d", 1),
                )
            },
            &random_rounding_modes,
        )
        .map(|(v, i, rm)| {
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

pub fn special_random_natural_matrix_natural_pair_gen_var_1(
    config: &GenConfig,
) -> It<(NaturalMatrix, Natural)> {
    Box::new(random_pairs(
        EXAMPLE_SEED,
        &|seed| {
            striped_random_natural_matrices(
                seed,
                config.get_or("mean_stripe_n", 32),
                config.get_or("mean_stripe_d", 1),
                config.get_or("mean_bits_n", 64),
                config.get_or("mean_bits_d", 1),
                config.get_or("mean_dimension_n", 4),
                config.get_or("mean_dimension_d", 1),
            )
        },
        &|seed| {
            striped_random_positive_naturals(
                seed,
                config.get_or("mean_stripe_n", 32),
                config.get_or("mean_stripe_d", 1),
                config.get_or("mean_bits_n", 64),
                config.get_or("mean_bits_d", 1),
            )
        },
    ))
}

pub fn special_random_natural_matrix_natural_pair_gen_var_7(
    config: &GenConfig,
) -> It<(NaturalMatrix, Natural)> {
    Box::new(special_random_natural_matrix_natural_pair_gen_var_1(config).map(|(a, c)| (a * &c, c)))
}

pub fn special_random_natural_matrix_natural_pair_gen_var_2(
    config: &GenConfig,
) -> It<(NaturalMatrix, Natural)> {
    Box::new(
        random_pairs(
            EXAMPLE_SEED,
            &|seed| {
                striped_random_natural_matrices(
                    seed,
                    config.get_or("mean_stripe_n", 32),
                    config.get_or("mean_stripe_d", 1),
                    config.get_or("mean_bits_n", 64),
                    config.get_or("mean_bits_d", 1),
                    config.get_or("mean_dimension_n", 4),
                    config.get_or("mean_dimension_d", 1),
                )
            },
            &|seed| {
                striped_random_naturals(
                    seed,
                    config.get_or("mean_stripe_n", 32),
                    config.get_or("mean_stripe_d", 1),
                    config.get_or("mean_bits_n", 64),
                    config.get_or("mean_bits_d", 1),
                )
            },
        )
        .map(|(a, m)| {
            let m = a.elements.iter().max().cloned().unwrap_or_default() + m + Natural::ONE;
            (a, m)
        }),
    )
}

pub fn special_random_natural_matrix_natural_pair_gen_var_8(
    config: &GenConfig,
) -> It<(NaturalMatrix, Natural)> {
    Box::new(
        special_random_natural_matrix_natural_pair_gen_var_2(config).filter(|(_, m)| *m > 2u32),
    )
}

pub fn special_random_natural_matrix_natural_pair_gen_var_3(
    config: &GenConfig,
) -> It<(NaturalMatrix, Natural)> {
    Box::new(
        random_pairs(
            EXAMPLE_SEED,
            &|seed| {
                striped_random_natural_square_matrices(
                    seed,
                    config.get_or("mean_stripe_n", 32),
                    config.get_or("mean_stripe_d", 1),
                    config.get_or("mean_bits_n", 64),
                    config.get_or("mean_bits_d", 1),
                    config.get_or("mean_dimension_n", 4),
                    config.get_or("mean_dimension_d", 1),
                )
            },
            &|seed| {
                striped_random_naturals(
                    seed,
                    config.get_or("mean_stripe_n", 32),
                    config.get_or("mean_stripe_d", 1),
                    config.get_or("mean_bits_n", 64),
                    config.get_or("mean_bits_d", 1),
                )
            },
        )
        .map(|(a, m)| {
            let m = a.elements.iter().max().cloned().unwrap_or_default() + m + Natural::ONE;
            (a, m)
        }),
    )
}

pub fn special_random_natural_matrix_natural_pair_gen_var_9(
    config: &GenConfig,
) -> It<(NaturalMatrix, Natural)> {
    Box::new(
        special_random_natural_matrix_natural_pair_gen_var_3(config)
            .filter(|(a, _)| a.height() <= 8),
    )
}

pub fn special_random_natural_matrix_unsigned_unsigned_natural_quadruple_gen_var_1(
    config: &GenConfig,
) -> It<(NaturalMatrix, u64, u64, Natural)> {
    Box::new(
        special_random_natural_matrix_natural_pair_gen_var_3(config)
            .flat_map(|(a, x)| square_matrix_positions_with(a, x)),
    )
}

pub fn special_random_natural_matrix_natural_matrix_unsigned_triple_gen_var_1(
    config: &GenConfig,
) -> It<(NaturalMatrix, NaturalMatrix, u64)> {
    Box::new(
        special_random_natural_matrix_pair_gen_var_1(config)
            .zip(geometric_random_unsigneds::<u64>(
                EXAMPLE_SEED.fork("pow"),
                config.get_or("mean_small_n", 64),
                config.get_or("mean_small_d", 1),
            ))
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

pub fn special_random_natural_matrix_natural_matrix_natural_matrix_unsigned_quadruple_gen_var_1(
    config: &GenConfig,
) -> It<(NaturalMatrix, NaturalMatrix, NaturalMatrix, u64)> {
    Box::new(
        special_random_natural_matrix_triple_gen_var_1(config)
            .zip(geometric_random_unsigneds::<u64>(
                EXAMPLE_SEED.fork("pow"),
                config.get_or("mean_small_n", 64),
                config.get_or("mean_small_d", 1),
            ))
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

pub fn special_random_natural_matrix_natural_matrix_natural_triple_gen_var_1(
    config: &GenConfig,
) -> It<(NaturalMatrix, NaturalMatrix, Natural)> {
    Box::new(
        special_random_natural_matrix_pair_gen_var_1(config)
            .zip(striped_random_naturals(
                EXAMPLE_SEED.fork("m"),
                config.get_or("mean_stripe_n", 32),
                config.get_or("mean_stripe_d", 1),
                config.get_or("mean_bits_n", 64),
                config.get_or("mean_bits_d", 1),
            ))
            .map(|((a, b), k)| {
                let max = a.elements.iter().chain(&b.elements).max().cloned();
                let m = max.unwrap_or_default() + k + Natural::ONE;
                (a, b, m)
            }),
    )
}

pub fn special_random_natural_matrix_natural_matrix_natural_triple_gen_var_2(
    config: &GenConfig,
) -> It<(NaturalMatrix, NaturalMatrix, Natural)> {
    Box::new(
        special_random_natural_matrix_pair_gen_var_4(config)
            .zip(striped_random_naturals(
                EXAMPLE_SEED.fork("m"),
                config.get_or("mean_stripe_n", 32),
                config.get_or("mean_stripe_d", 1),
                config.get_or("mean_bits_n", 64),
                config.get_or("mean_bits_d", 1),
            ))
            .map(|((a, b), k)| {
                let max = a.elements.iter().chain(&b.elements).max().cloned();
                let m = max.unwrap_or_default() + k + Natural::ONE;
                (a, b, m)
            }),
    )
}

pub fn special_random_natural_matrix_natural_matrix_natural_triple_gen_var_3(
    config: &GenConfig,
) -> It<(NaturalMatrix, NaturalMatrix, Natural)> {
    Box::new(
        special_random_natural_matrix_pair_gen(config)
            .zip(striped_random_naturals(
                EXAMPLE_SEED.fork("m"),
                config.get_or("mean_stripe_n", 32),
                config.get_or("mean_stripe_d", 1),
                config.get_or("mean_bits_n", 64),
                config.get_or("mean_bits_d", 1),
            ))
            .map(|((a, b), k)| {
                let max = a.elements.iter().chain(&b.elements).max().cloned();
                let m = max.unwrap_or_default() + k + Natural::ONE;
                (a, b, m)
            }),
    )
}

pub fn special_random_natural_matrix_natural_matrix_natural_triple_gen_var_4(
    config: &GenConfig,
) -> It<(NaturalMatrix, NaturalMatrix, Natural)> {
    let mut xs = striped_random_naturals(
        EXAMPLE_SEED.fork("elements"),
        config.get_or("mean_stripe_n", 32),
        config.get_or("mean_stripe_d", 1),
        config.get_or("mean_bits_n", 64),
        config.get_or("mean_bits_d", 1),
    );
    let mut ks = striped_random_naturals(
        EXAMPLE_SEED.fork("m"),
        config.get_or("mean_stripe_n", 32),
        config.get_or("mean_stripe_d", 1),
        config.get_or("mean_bits_n", 64),
        config.get_or("mean_bits_d", 1),
    );
    Box::new(
        random_pairs_from_single(geometric_random_unsigneds::<u64>(
            EXAMPLE_SEED.fork("dimensions"),
            config.get_or("mean_dimension_n", 4),
            config.get_or("mean_dimension_d", 1),
        ))
        .map(move |(n, k)| {
            let len = usize::exact_from(n * n);
            let mut a = NaturalMatrix::from_owned_elements(n, n, (&mut xs).take(len).collect());
            let len = usize::exact_from(n * k);
            let b = NaturalMatrix::from_owned_elements(n, k, (&mut xs).take(len).collect());
            let max = a.elements.iter().chain(&b.elements).max().cloned();
            let m = max.unwrap_or_default() + ks.next().unwrap() + Natural::ONE;
            // A diagonal element that is not coprime to m is replaced by 1, which is, since m is
            // then greater than 1.
            for x in a.elements.iter_mut().step_by(usize::exact_from(n) + 1) {
                if !(&*x).coprime_with(&m) {
                    *x = Natural::ONE;
                }
            }
            (a, b, m)
        }),
    )
}

pub fn special_random_natural_matrix_natural_matrix_natural_triple_gen_var_5(
    config: &GenConfig,
) -> It<(NaturalMatrix, NaturalMatrix, Natural)> {
    let large_primes: Vec<Natural> = LARGE_PRIMES
        .iter()
        .map(|p| Natural::from_str(p).unwrap())
        .collect();
    let mut use_large = random_bools(EXAMPLE_SEED.fork("use_large"));
    let mut indices =
        random_unsigned_range::<usize>(EXAMPLE_SEED.fork("indices"), 0, LARGE_PRIMES.len());
    let mut bit_lengths =
        random_unsigned_inclusive_range::<u64>(EXAMPLE_SEED.fork("bits"), 2, u64::WIDTH);
    let mut candidates = striped_random_unsigneds::<u64>(
        EXAMPLE_SEED.fork("candidates"),
        config.get_or("mean_stripe_n", 32),
        config.get_or("mean_stripe_d", 1),
    );
    let mut xs = striped_random_naturals(
        EXAMPLE_SEED.fork("elements"),
        config.get_or("mean_stripe_n", 32),
        config.get_or("mean_stripe_d", 1),
        config.get_or("mean_bits_n", 512),
        config.get_or("mean_bits_d", 1),
    );
    Box::new(
        random_triples_from_single(geometric_random_unsigneds::<u64>(
            EXAMPLE_SEED.fork("dimensions"),
            config.get_or("mean_dimension_n", 4),
            config.get_or("mean_dimension_d", 1),
        ))
        .map(move |(h, w, k)| {
            // A large prime from the list half the time, and otherwise a prime that fits in a
            // `u64`, with a random number of bits.
            let m = if use_large.next().unwrap() {
                large_primes[indices.next().unwrap()].clone()
            } else {
                let bits = bit_lengths.next().unwrap();
                Natural::from(loop {
                    let x = (candidates.next().unwrap() >> (u64::WIDTH - bits))
                        | u64::power_of_2(bits - 1);
                    if x.is_prime() {
                        break x;
                    }
                })
            };
            let len = usize::exact_from(h * w);
            let a = NaturalMatrix::from_owned_elements(
                h,
                w,
                (&mut xs).take(len).map(|x| x % &m).collect(),
            );
            let len = usize::exact_from(h * k);
            let b = NaturalMatrix::from_owned_elements(
                h,
                k,
                (&mut xs).take(len).map(|x| x % &m).collect(),
            );
            (a, b, m)
        }),
    )
}

pub fn special_random_natural_matrix_natural_matrix_natural_triple_gen_var_6(
    config: &GenConfig,
) -> It<(NaturalMatrix, NaturalMatrix, Natural)> {
    let large_primes: Vec<Natural> = LARGE_PRIMES
        .iter()
        .map(|p| Natural::from_str(p).unwrap())
        .collect();
    let mut use_large = random_bools(EXAMPLE_SEED.fork("use_large"));
    let mut indices =
        random_unsigned_range::<usize>(EXAMPLE_SEED.fork("indices"), 0, LARGE_PRIMES.len());
    let mut bit_lengths =
        random_unsigned_inclusive_range::<u64>(EXAMPLE_SEED.fork("bits"), 2, u64::WIDTH);
    let mut candidates = striped_random_unsigneds::<u64>(
        EXAMPLE_SEED.fork("candidates"),
        config.get_or("mean_stripe_n", 32),
        config.get_or("mean_stripe_d", 1),
    );
    let mut xs = striped_random_naturals(
        EXAMPLE_SEED.fork("elements"),
        config.get_or("mean_stripe_n", 32),
        config.get_or("mean_stripe_d", 1),
        config.get_or("mean_bits_n", 512),
        config.get_or("mean_bits_d", 1),
    );
    Box::new(
        random_triples_from_single(geometric_random_unsigneds::<u64>(
            EXAMPLE_SEED.fork("dimensions"),
            config.get_or("mean_dimension_n", 4),
            config.get_or("mean_dimension_d", 1),
        ))
        .map(move |(h, w, k)| {
            // A large prime from the list half the time, and otherwise a prime that fits in a
            // `u64`, with a random number of bits.
            let m = if use_large.next().unwrap() {
                large_primes[indices.next().unwrap()].clone()
            } else {
                let bits = bit_lengths.next().unwrap();
                Natural::from(loop {
                    let x = (candidates.next().unwrap() >> (u64::WIDTH - bits))
                        | u64::power_of_2(bits - 1);
                    if x.is_prime() {
                        break x;
                    }
                })
            };
            let len = usize::exact_from(h * w);
            let a = NaturalMatrix::from_owned_elements(
                h,
                w,
                (&mut xs).take(len).map(|x| x % &m).collect(),
            );
            let len = usize::exact_from(w * k);
            let x = NaturalMatrix::from_owned_elements(
                w,
                k,
                (&mut xs).take(len).map(|x| x % &m).collect(),
            );
            let b = (&a).mod_mul(x, &m);
            (a, b, m)
        }),
    )
}

pub fn special_random_natural_matrix_natural_matrix_natural_matrix_natural_quadruple_gen_var_1(
    config: &GenConfig,
) -> It<(NaturalMatrix, NaturalMatrix, NaturalMatrix, Natural)> {
    Box::new(
        special_random_natural_matrix_triple_gen_var_1(config)
            .zip(striped_random_naturals(
                EXAMPLE_SEED.fork("m"),
                config.get_or("mean_stripe_n", 32),
                config.get_or("mean_stripe_d", 1),
                config.get_or("mean_bits_n", 64),
                config.get_or("mean_bits_d", 1),
            ))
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

pub fn special_random_integer_matrix_natural_pair_gen_var_1(
    config: &GenConfig,
) -> It<(IntegerMatrix, Natural)> {
    Box::new(random_pairs(
        EXAMPLE_SEED,
        &|seed| {
            striped_random_integer_matrices(
                seed,
                config.get_or("mean_stripe_n", 32),
                config.get_or("mean_stripe_d", 1),
                config.get_or("mean_bits_n", 64),
                config.get_or("mean_bits_d", 1),
                config.get_or("mean_dimension_n", 4),
                config.get_or("mean_dimension_d", 1),
            )
        },
        &|seed| {
            striped_random_positive_naturals(
                seed,
                config.get_or("mean_stripe_n", 32),
                config.get_or("mean_stripe_d", 1),
                config.get_or("mean_bits_n", 64),
                config.get_or("mean_bits_d", 1),
            )
        },
    ))
}

pub fn special_random_integer_matrix_integer_pair_gen_var_1(
    config: &GenConfig,
) -> It<(IntegerMatrix, Integer)> {
    Box::new(random_pairs(
        EXAMPLE_SEED,
        &|seed| {
            striped_random_integer_matrices(
                seed,
                config.get_or("mean_stripe_n", 32),
                config.get_or("mean_stripe_d", 1),
                config.get_or("mean_bits_n", 64),
                config.get_or("mean_bits_d", 1),
                config.get_or("mean_dimension_n", 4),
                config.get_or("mean_dimension_d", 1),
            )
        },
        &|seed| {
            striped_random_nonzero_integers(
                seed,
                config.get_or("mean_stripe_n", 32),
                config.get_or("mean_stripe_d", 1),
                config.get_or("mean_bits_n", 64),
                config.get_or("mean_bits_d", 1),
            )
        },
    ))
}

pub fn special_random_integer_matrix_integer_pair_gen_var_2(
    config: &GenConfig,
) -> It<(IntegerMatrix, Integer)> {
    Box::new(special_random_integer_matrix_integer_pair_gen_var_1(config).map(|(a, c)| (a * &c, c)))
}

pub fn special_random_natural_matrix_unsigned_matrix_pair_gen<T: PrimitiveUnsigned>(
    config: &GenConfig,
) -> It<(NaturalMatrix, UnsignedMatrix<T>)> {
    Box::new(random_pairs(
        EXAMPLE_SEED,
        &|seed| {
            striped_random_natural_matrices(
                seed,
                config.get_or("mean_stripe_n", 32),
                config.get_or("mean_stripe_d", 1),
                config.get_or("mean_bits_n", 64),
                config.get_or("mean_bits_d", 1),
                config.get_or("mean_dimension_n", 4),
                config.get_or("mean_dimension_d", 1),
            )
        },
        &|seed| {
            striped_random_unsigned_matrices(
                seed,
                config.get_or("mean_unsigned_stripe_n", T::WIDTH >> 1),
                config.get_or("mean_unsigned_stripe_d", 1),
                config.get_or("mean_dimension_n", 4),
                config.get_or("mean_dimension_d", 1),
            )
        },
    ))
}

pub fn special_random_integer_matrix_unsigned_matrix_pair_gen<T: PrimitiveUnsigned>(
    config: &GenConfig,
) -> It<(IntegerMatrix, UnsignedMatrix<T>)> {
    Box::new(random_pairs(
        EXAMPLE_SEED,
        &|seed| {
            striped_random_integer_matrices(
                seed,
                config.get_or("mean_stripe_n", 32),
                config.get_or("mean_stripe_d", 1),
                config.get_or("mean_bits_n", 64),
                config.get_or("mean_bits_d", 1),
                config.get_or("mean_dimension_n", 4),
                config.get_or("mean_dimension_d", 1),
            )
        },
        &|seed| {
            striped_random_unsigned_matrices(
                seed,
                config.get_or("mean_unsigned_stripe_n", T::WIDTH >> 1),
                config.get_or("mean_unsigned_stripe_d", 1),
                config.get_or("mean_dimension_n", 4),
                config.get_or("mean_dimension_d", 1),
            )
        },
    ))
}

pub fn special_random_natural_matrix_gen_var_1(config: &GenConfig) -> It<NaturalMatrix> {
    Box::new(striped_random_natural_square_matrices(
        EXAMPLE_SEED,
        config.get_or("mean_stripe_n", 32),
        config.get_or("mean_stripe_d", 1),
        config.get_or("mean_bits_n", 64),
        config.get_or("mean_bits_d", 1),
        config.get_or("mean_size_n", 4),
        config.get_or("mean_size_d", 1),
    ))
}

pub fn special_random_natural_matrix_unsigned_unsigned_triple_gen_var_6(
    config: &GenConfig,
) -> It<(NaturalMatrix, u64, u64)> {
    Box::new(special_random_natural_matrix_gen_var_1(config).flat_map(square_matrix_positions))
}

pub fn special_random_natural_matrix_gen_var_2(config: &GenConfig) -> It<NaturalMatrix> {
    Box::new(special_random_natural_matrix_gen_var_1(config).filter(|a| a.height() <= 8))
}

pub fn special_random_natural_matrix_pair_gen(
    config: &GenConfig,
) -> It<(NaturalMatrix, NaturalMatrix)> {
    Box::new(random_pairs_from_single(special_random_natural_matrix_gen(
        config,
    )))
}

pub fn special_random_natural_matrix_natural_pair_gen(
    config: &GenConfig,
) -> It<(NaturalMatrix, Natural)> {
    Box::new(random_pairs(
        EXAMPLE_SEED,
        &|seed| {
            striped_random_natural_matrices(
                seed,
                config.get_or("mean_stripe_n", 32),
                config.get_or("mean_stripe_d", 1),
                config.get_or("mean_bits_n", 64),
                config.get_or("mean_bits_d", 1),
                config.get_or("mean_dimension_n", 4),
                config.get_or("mean_dimension_d", 1),
            )
        },
        &|seed| {
            striped_random_naturals(
                seed,
                config.get_or("mean_stripe_n", 32),
                config.get_or("mean_stripe_d", 1),
                config.get_or("mean_bits_n", 64),
                config.get_or("mean_bits_d", 1),
            )
        },
    ))
}

// A matrix of random shape with elements less than a random smooth `Natural`, and the `Natural`.
pub fn special_random_natural_matrix_natural_pair_gen_var_4(
    config: &GenConfig,
) -> It<(NaturalMatrix, Natural)> {
    let mut exponents = geometric_random_unsigneds::<u64>(
        EXAMPLE_SEED.fork("exponents"),
        config.get_or("mean_exponent_n", 24),
        config.get_or("mean_exponent_d", 1),
    );
    let mut cofactors = geometric_random_positive_unsigneds::<u64>(
        EXAMPLE_SEED.fork("cofactors"),
        config.get_or("mean_cofactor_n", 4),
        config.get_or("mean_cofactor_d", 1),
    );
    let mut xs = striped_random_naturals(
        EXAMPLE_SEED.fork("elements"),
        config.get_or("mean_stripe_n", 32),
        config.get_or("mean_stripe_d", 1),
        config.get_or("mean_bits_n", 128),
        config.get_or("mean_bits_d", 1),
    );
    Box::new(
        random_pairs_from_single(geometric_random_unsigneds::<u64>(
            EXAMPLE_SEED.fork("dimensions"),
            config.get_or("mean_dimension_n", 4),
            config.get_or("mean_dimension_d", 1),
        ))
        .map(move |(height, width)| {
            let mut m = Natural::from(cofactors.next().unwrap());
            for p in [2u32, 3, 5] {
                m *= Natural::from(p).pow(exponents.next().unwrap());
            }
            let n = usize::exact_from(height * width);
            let a = NaturalMatrix::from_owned_elements(
                height,
                width,
                (&mut xs).take(n).map(|x| x % &m).collect(),
            );
            (a, m)
        }),
    )
}

pub fn special_random_natural_matrix_natural_pair_gen_var_10(
    config: &GenConfig,
) -> It<(NaturalMatrix, Natural)> {
    Box::new(
        special_random_natural_matrix_natural_pair_gen_var_4(config)
            .filter(|(a, _)| a.width() == a.height() + 1),
    )
}

pub fn special_random_natural_matrix_natural_pair_gen_var_5(
    config: &GenConfig,
) -> It<(NaturalMatrix, Natural)> {
    let large_primes: Vec<Natural> = LARGE_PRIMES
        .iter()
        .map(|p| Natural::from_str(p).unwrap())
        .collect();
    let mut use_large = random_bools(EXAMPLE_SEED.fork("use_large"));
    let mut indices =
        random_unsigned_range::<usize>(EXAMPLE_SEED.fork("indices"), 0, LARGE_PRIMES.len());
    let mut bit_lengths =
        random_unsigned_inclusive_range::<u64>(EXAMPLE_SEED.fork("bits"), 2, u64::WIDTH);
    let mut candidates = striped_random_unsigneds::<u64>(
        EXAMPLE_SEED.fork("candidates"),
        config.get_or("mean_stripe_n", 32),
        config.get_or("mean_stripe_d", 1),
    );
    let mut xs = striped_random_naturals(
        EXAMPLE_SEED.fork("elements"),
        config.get_or("mean_stripe_n", 32),
        config.get_or("mean_stripe_d", 1),
        config.get_or("mean_bits_n", 512),
        config.get_or("mean_bits_d", 1),
    );
    Box::new(
        random_pairs_from_single(geometric_random_unsigneds::<u64>(
            EXAMPLE_SEED.fork("dimensions"),
            config.get_or("mean_dimension_n", 4),
            config.get_or("mean_dimension_d", 1),
        ))
        .map(move |(height, width)| {
            // A large prime from the list half the time, and otherwise a prime that fits in a
            // `u64`, with a random number of bits.
            let m = if use_large.next().unwrap() {
                large_primes[indices.next().unwrap()].clone()
            } else {
                let bits = bit_lengths.next().unwrap();
                Natural::from(loop {
                    let x = (candidates.next().unwrap() >> (u64::WIDTH - bits))
                        | u64::power_of_2(bits - 1);
                    if x.is_prime() {
                        break x;
                    }
                })
            };
            let len = usize::exact_from(height * width);
            let a = NaturalMatrix::from_owned_elements(
                height,
                width,
                (&mut xs).take(len).map(|x| x % &m).collect(),
            );
            (a, m)
        }),
    )
}

pub fn special_random_natural_matrix_natural_pair_gen_var_6(
    config: &GenConfig,
) -> It<(NaturalMatrix, Natural)> {
    let large_primes: Vec<Natural> = LARGE_PRIMES
        .iter()
        .map(|p| Natural::from_str(p).unwrap())
        .collect();
    let mut use_large = random_bools(EXAMPLE_SEED.fork("use_large"));
    let mut indices =
        random_unsigned_range::<usize>(EXAMPLE_SEED.fork("indices"), 0, LARGE_PRIMES.len());
    let mut bit_lengths =
        random_unsigned_inclusive_range::<u64>(EXAMPLE_SEED.fork("bits"), 2, u64::WIDTH);
    let mut candidates = striped_random_unsigneds::<u64>(
        EXAMPLE_SEED.fork("candidates"),
        config.get_or("mean_stripe_n", 32),
        config.get_or("mean_stripe_d", 1),
    );
    let mut xs = striped_random_naturals(
        EXAMPLE_SEED.fork("elements"),
        config.get_or("mean_stripe_n", 32),
        config.get_or("mean_stripe_d", 1),
        config.get_or("mean_bits_n", 512),
        config.get_or("mean_bits_d", 1),
    );
    Box::new(
        geometric_random_unsigneds::<u64>(
            EXAMPLE_SEED.fork("dimensions"),
            config.get_or("mean_dimension_n", 4),
            config.get_or("mean_dimension_d", 1),
        )
        .map(move |n| {
            let (height, width) = (n, n);
            // A large prime from the list half the time, and otherwise a prime that fits in a
            // `u64`, with a random number of bits.
            let m = if use_large.next().unwrap() {
                large_primes[indices.next().unwrap()].clone()
            } else {
                let bits = bit_lengths.next().unwrap();
                Natural::from(loop {
                    let x = (candidates.next().unwrap() >> (u64::WIDTH - bits))
                        | u64::power_of_2(bits - 1);
                    if x.is_prime() {
                        break x;
                    }
                })
            };
            let len = usize::exact_from(height * width);
            let a = NaturalMatrix::from_owned_elements(
                height,
                width,
                (&mut xs).take(len).map(|x| x % &m).collect(),
            );
            (a, m)
        }),
    )
}

pub fn special_random_natural_matrix_natural_unsigned_triple_gen_var_1(
    config: &GenConfig,
) -> It<(NaturalMatrix, Natural, u64)> {
    Box::new(
        special_random_natural_matrix_natural_pair_gen(config)
            .zip(geometric_random_unsigneds::<u64>(
                EXAMPLE_SEED.fork("pow"),
                config.get_or("mean_small_n", 64),
                config.get_or("mean_small_d", 1),
            ))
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

pub fn special_random_natural_matrix_unsigned_natural_unsigned_quadruple_gen_var_1(
    config: &GenConfig,
) -> It<(NaturalMatrix, u64, Natural, u64)> {
    Box::new(
        special_random_natural_matrix_natural_unsigned_triple_gen_var_1(config)
            .filter(|(a, _, _)| a.height() == a.width())
            .flat_map(|(a, d, m)| (0..a.height()).map(move |r| (a.clone(), r, d.clone(), m))),
    )
}

pub fn special_random_natural_matrix_natural_natural_triple_gen_var_1(
    config: &GenConfig,
) -> It<(NaturalMatrix, Natural, Natural)> {
    Box::new(
        special_random_natural_matrix_natural_pair_gen(config)
            .zip(striped_random_naturals(
                EXAMPLE_SEED.fork("m"),
                config.get_or("mean_stripe_n", 32),
                config.get_or("mean_stripe_d", 1),
                config.get_or("mean_bits_n", 64),
                config.get_or("mean_bits_d", 1),
            ))
            .map(|((a, c), k)| {
                let max = a.elements.iter().chain(core::iter::once(&c)).max().cloned();
                let m = max.unwrap_or_default() + k + Natural::ONE;
                (a, c, m)
            }),
    )
}

pub fn special_random_natural_matrix_unsigned_natural_natural_quadruple_gen_var_1(
    config: &GenConfig,
) -> It<(NaturalMatrix, u64, Natural, Natural)> {
    Box::new(
        special_random_natural_matrix_natural_natural_triple_gen_var_1(config)
            .filter(|(a, _, _)| a.height() == a.width())
            .flat_map(|(a, d, m)| {
                (0..a.height()).map(move |r| (a.clone(), r, d.clone(), m.clone()))
            }),
    )
}

pub fn special_random_natural_matrix_triple_gen(
    config: &GenConfig,
) -> It<(NaturalMatrix, NaturalMatrix, NaturalMatrix)> {
    Box::new(random_triples_from_single(
        special_random_natural_matrix_gen(config),
    ))
}

// Pairs of matrices of the same random shape.
pub fn special_random_natural_matrix_pair_gen_var_1(
    config: &GenConfig,
) -> It<(NaturalMatrix, NaturalMatrix)> {
    let mut xs = striped_random_naturals(
        EXAMPLE_SEED.fork("elements"),
        config.get_or("mean_stripe_n", 32),
        config.get_or("mean_stripe_d", 1),
        config.get_or("mean_bits_n", 64),
        config.get_or("mean_bits_d", 1),
    );
    Box::new(
        random_pairs_from_single(geometric_random_unsigneds::<u64>(
            EXAMPLE_SEED.fork("dimensions"),
            config.get_or("mean_dimension_n", 4),
            config.get_or("mean_dimension_d", 1),
        ))
        .map(move |(height, width)| {
            let n = usize::exact_from(height * width);
            let a = NaturalMatrix::from_owned_elements(height, width, (&mut xs).take(n).collect());
            let b = NaturalMatrix::from_owned_elements(height, width, (&mut xs).take(n).collect());
            (a, b)
        }),
    )
}

pub fn special_random_natural_matrix_natural_matrix_natural_triple_gen_var_7(
    config: &GenConfig,
) -> It<(NaturalMatrix, NaturalMatrix, Natural)> {
    Box::new(
        special_random_natural_matrix_pair_gen_var_1(config)
            .zip(striped_random_naturals(
                EXAMPLE_SEED.fork("c"),
                config.get_or("mean_stripe_n", 32),
                config.get_or("mean_stripe_d", 1),
                config.get_or("mean_bits_n", 64),
                config.get_or("mean_bits_d", 1),
            ))
            .map(|((a, b), c)| (a, b, c)),
    )
}

pub fn special_random_natural_matrix_natural_matrix_natural_natural_quadruple_gen_var_1(
    config: &GenConfig,
) -> It<(NaturalMatrix, NaturalMatrix, Natural, Natural)> {
    Box::new(
        special_random_natural_matrix_natural_matrix_natural_triple_gen_var_7(config)
            .zip(striped_random_naturals(
                EXAMPLE_SEED.fork("k"),
                config.get_or("mean_stripe_n", 32),
                config.get_or("mean_stripe_d", 1),
                config.get_or("mean_bits_n", 64),
                config.get_or("mean_bits_d", 1),
            ))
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

pub fn special_random_natural_matrix_natural_matrix_natural_unsigned_quadruple_gen_var_1(
    config: &GenConfig,
) -> It<(NaturalMatrix, NaturalMatrix, Natural, u64)> {
    Box::new(
        special_random_natural_matrix_natural_matrix_natural_triple_gen_var_7(config)
            .zip(geometric_random_unsigneds::<u64>(
                EXAMPLE_SEED.fork("pow"),
                config.get_or("mean_small_n", 64),
                config.get_or("mean_small_d", 1),
            ))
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

// Pairs of matrices of the same random width, with random heights.
pub fn special_random_natural_matrix_pair_gen_var_2(
    config: &GenConfig,
) -> It<(NaturalMatrix, NaturalMatrix)> {
    let mut xs = striped_random_naturals(
        EXAMPLE_SEED.fork("elements"),
        config.get_or("mean_stripe_n", 32),
        config.get_or("mean_stripe_d", 1),
        config.get_or("mean_bits_n", 64),
        config.get_or("mean_bits_d", 1),
    );
    Box::new(
        random_triples_from_single(geometric_random_unsigneds::<u64>(
            EXAMPLE_SEED.fork("dimensions"),
            config.get_or("mean_dimension_n", 4),
            config.get_or("mean_dimension_d", 1),
        ))
        .map(move |(h1, h2, width)| {
            let n = usize::exact_from(h1 * width);
            let a = NaturalMatrix::from_owned_elements(h1, width, (&mut xs).take(n).collect());
            let n = usize::exact_from(h2 * width);
            let b = NaturalMatrix::from_owned_elements(h2, width, (&mut xs).take(n).collect());
            (a, b)
        }),
    )
}

// Pairs of matrices that can be multiplied: the width of the first is the height of the second.
pub fn special_random_natural_matrix_pair_gen_var_4(
    config: &GenConfig,
) -> It<(NaturalMatrix, NaturalMatrix)> {
    let mut xs = striped_random_naturals(
        EXAMPLE_SEED.fork("elements"),
        config.get_or("mean_stripe_n", 32),
        config.get_or("mean_stripe_d", 1),
        config.get_or("mean_bits_n", 64),
        config.get_or("mean_bits_d", 1),
    );
    Box::new(
        random_triples_from_single(geometric_random_unsigneds::<u64>(
            EXAMPLE_SEED.fork("dimensions"),
            config.get_or("mean_dimension_n", 4),
            config.get_or("mean_dimension_d", 1),
        ))
        .map(move |(height, inner, width)| {
            let n = usize::exact_from(height * inner);
            let a = NaturalMatrix::from_owned_elements(height, inner, (&mut xs).take(n).collect());
            let n = usize::exact_from(inner * width);
            let b = NaturalMatrix::from_owned_elements(inner, width, (&mut xs).take(n).collect());
            (a, b)
        }),
    )
}

// Pairs of matrices that can be multiplied, where every element fits in a small `fmpz`: it has at
// most `Limb::WIDTH - 2` significant bits.
pub fn special_random_natural_matrix_pair_gen_var_5(
    config: &GenConfig,
) -> It<(NaturalMatrix, NaturalMatrix)> {
    let mut xs = striped_random_naturals(
        EXAMPLE_SEED.fork("elements"),
        config.get_or("mean_stripe_n", 32),
        config.get_or("mean_stripe_d", 1),
        config.get_or("mean_bits_n", 16),
        config.get_or("mean_bits_d", 1),
    )
    .filter(|x| x.significant_bits() <= Limb::WIDTH - 2);
    Box::new(
        random_triples_from_single(geometric_random_unsigneds::<u64>(
            EXAMPLE_SEED.fork("dimensions"),
            config.get_or("mean_dimension_n", 4),
            config.get_or("mean_dimension_d", 1),
        ))
        .map(move |(height, inner, width)| {
            let n = usize::exact_from(height * inner);
            let a = NaturalMatrix::from_owned_elements(height, inner, (&mut xs).take(n).collect());
            let n = usize::exact_from(inner * width);
            let b = NaturalMatrix::from_owned_elements(inner, width, (&mut xs).take(n).collect());
            (a, b)
        }),
    )
}

// Pairs of matrices that can be multiplied, where every element fits in a double limb.
pub fn special_random_natural_matrix_pair_gen_var_6(
    config: &GenConfig,
) -> It<(NaturalMatrix, NaturalMatrix)> {
    let mut xs = striped_random_naturals(
        EXAMPLE_SEED.fork("elements"),
        config.get_or("mean_stripe_n", 32),
        config.get_or("mean_stripe_d", 1),
        config.get_or("mean_bits_n", 80),
        config.get_or("mean_bits_d", 1),
    )
    .filter(|x| x.significant_bits() <= Limb::WIDTH << 1);
    Box::new(
        random_triples_from_single(geometric_random_unsigneds::<u64>(
            EXAMPLE_SEED.fork("dimensions"),
            config.get_or("mean_dimension_n", 4),
            config.get_or("mean_dimension_d", 1),
        ))
        .map(move |(height, inner, width)| {
            let n = usize::exact_from(height * inner);
            let a = NaturalMatrix::from_owned_elements(height, inner, (&mut xs).take(n).collect());
            let n = usize::exact_from(inner * width);
            let b = NaturalMatrix::from_owned_elements(inner, width, (&mut xs).take(n).collect());
            (a, b)
        }),
    )
}

// Pairs of matrices of the same random height, with random widths.
pub fn special_random_natural_matrix_pair_gen_var_3(
    config: &GenConfig,
) -> It<(NaturalMatrix, NaturalMatrix)> {
    let mut xs = striped_random_naturals(
        EXAMPLE_SEED.fork("elements"),
        config.get_or("mean_stripe_n", 32),
        config.get_or("mean_stripe_d", 1),
        config.get_or("mean_bits_n", 64),
        config.get_or("mean_bits_d", 1),
    );
    Box::new(
        random_triples_from_single(geometric_random_unsigneds::<u64>(
            EXAMPLE_SEED.fork("dimensions"),
            config.get_or("mean_dimension_n", 4),
            config.get_or("mean_dimension_d", 1),
        ))
        .map(move |(height, w1, w2)| {
            let n = usize::exact_from(height * w1);
            let a = NaturalMatrix::from_owned_elements(height, w1, (&mut xs).take(n).collect());
            let n = usize::exact_from(height * w2);
            let b = NaturalMatrix::from_owned_elements(height, w2, (&mut xs).take(n).collect());
            (a, b)
        }),
    )
}

// A matrix of random shape and a vector whose dimension is the height of the matrix.
pub fn special_random_natural_matrix_natural_vector_pair_gen_var_2(
    config: &GenConfig,
) -> It<(NaturalMatrix, NaturalVector)> {
    let mut xs = striped_random_naturals(
        EXAMPLE_SEED.fork("elements"),
        config.get_or("mean_stripe_n", 32),
        config.get_or("mean_stripe_d", 1),
        config.get_or("mean_bits_n", 64),
        config.get_or("mean_bits_d", 1),
    );
    Box::new(
        random_pairs_from_single(geometric_random_unsigneds::<u64>(
            EXAMPLE_SEED.fork("dimensions"),
            config.get_or("mean_dimension_n", 4),
            config.get_or("mean_dimension_d", 1),
        ))
        .map(move |(height, width)| {
            let n = usize::exact_from(height * width);
            let a = NaturalMatrix::from_owned_elements(height, width, (&mut xs).take(n).collect());
            let v = NaturalVector::from_owned_elements(
                (&mut xs).take(usize::exact_from(height)).collect(),
            );
            (a, v)
        }),
    )
}

pub fn special_random_natural_matrix_natural_vector_natural_triple_gen_var_2(
    config: &GenConfig,
) -> It<(NaturalMatrix, NaturalVector, Natural)> {
    Box::new(
        special_random_natural_matrix_natural_vector_pair_gen_var_2(config)
            .zip(striped_random_naturals(
                EXAMPLE_SEED.fork("m"),
                config.get_or("mean_stripe_n", 32),
                config.get_or("mean_stripe_d", 1),
                config.get_or("mean_bits_n", 64),
                config.get_or("mean_bits_d", 1),
            ))
            .map(|((a, v), k)| {
                let max = a.elements.iter().chain(&v.elements).max().cloned();
                let m = max.unwrap_or_default() + k + Natural::ONE;
                (a, v, m)
            }),
    )
}

pub fn special_random_natural_matrix_natural_vector_unsigned_triple_gen_var_2(
    config: &GenConfig,
) -> It<(NaturalMatrix, NaturalVector, u64)> {
    Box::new(
        special_random_natural_matrix_natural_vector_pair_gen_var_2(config)
            .zip(geometric_random_unsigneds::<u64>(
                EXAMPLE_SEED.fork("pow"),
                config.get_or("mean_small_n", 64),
                config.get_or("mean_small_d", 1),
            ))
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

// A matrix of random shape and a vector whose dimension is the width of the matrix.
pub fn special_random_natural_matrix_natural_vector_pair_gen_var_1(
    config: &GenConfig,
) -> It<(NaturalMatrix, NaturalVector)> {
    let mut xs = striped_random_naturals(
        EXAMPLE_SEED.fork("elements"),
        config.get_or("mean_stripe_n", 32),
        config.get_or("mean_stripe_d", 1),
        config.get_or("mean_bits_n", 64),
        config.get_or("mean_bits_d", 1),
    );
    Box::new(
        random_pairs_from_single(geometric_random_unsigneds::<u64>(
            EXAMPLE_SEED.fork("dimensions"),
            config.get_or("mean_dimension_n", 4),
            config.get_or("mean_dimension_d", 1),
        ))
        .map(move |(height, width)| {
            let n = usize::exact_from(height * width);
            let a = NaturalMatrix::from_owned_elements(height, width, (&mut xs).take(n).collect());
            let v = NaturalVector::from_owned_elements(
                (&mut xs).take(usize::exact_from(width)).collect(),
            );
            (a, v)
        }),
    )
}

pub fn special_random_natural_matrix_natural_vector_natural_triple_gen_var_1(
    config: &GenConfig,
) -> It<(NaturalMatrix, NaturalVector, Natural)> {
    Box::new(
        special_random_natural_matrix_natural_vector_pair_gen_var_1(config)
            .zip(striped_random_naturals(
                EXAMPLE_SEED.fork("m"),
                config.get_or("mean_stripe_n", 32),
                config.get_or("mean_stripe_d", 1),
                config.get_or("mean_bits_n", 64),
                config.get_or("mean_bits_d", 1),
            ))
            .map(|((a, v), k)| {
                let max = a.elements.iter().chain(&v.elements).max().cloned();
                let m = max.unwrap_or_default() + k + Natural::ONE;
                (a, v, m)
            }),
    )
}

pub fn special_random_natural_matrix_natural_vector_unsigned_triple_gen_var_1(
    config: &GenConfig,
) -> It<(NaturalMatrix, NaturalVector, u64)> {
    Box::new(
        special_random_natural_matrix_natural_vector_pair_gen_var_1(config)
            .zip(geometric_random_unsigneds::<u64>(
                EXAMPLE_SEED.fork("pow"),
                config.get_or("mean_small_n", 64),
                config.get_or("mean_small_d", 1),
            ))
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

pub fn special_random_natural_matrix_natural_matrix_unsigned_triple_gen_var_2(
    config: &GenConfig,
) -> It<(NaturalMatrix, NaturalMatrix, u64)> {
    Box::new(
        special_random_natural_matrix_pair_gen_var_4(config)
            .zip(geometric_random_unsigneds::<u64>(
                EXAMPLE_SEED.fork("pow"),
                config.get_or("mean_small_n", 64),
                config.get_or("mean_small_d", 1),
            ))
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

pub fn special_random_natural_matrix_natural_matrix_unsigned_triple_gen_var_3(
    config: &GenConfig,
) -> It<(NaturalMatrix, NaturalMatrix, u64)> {
    Box::new(
        special_random_natural_matrix_pair_gen(config)
            .zip(geometric_random_unsigneds::<u64>(
                EXAMPLE_SEED.fork("pow"),
                config.get_or("mean_small_n", 64),
                config.get_or("mean_small_d", 1),
            ))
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

// Triples of matrices of the same random shape.
pub fn special_random_natural_matrix_triple_gen_var_1(
    config: &GenConfig,
) -> It<(NaturalMatrix, NaturalMatrix, NaturalMatrix)> {
    let mut xs = striped_random_naturals(
        EXAMPLE_SEED.fork("elements"),
        config.get_or("mean_stripe_n", 32),
        config.get_or("mean_stripe_d", 1),
        config.get_or("mean_bits_n", 64),
        config.get_or("mean_bits_d", 1),
    );
    Box::new(
        random_pairs_from_single(geometric_random_unsigneds::<u64>(
            EXAMPLE_SEED.fork("dimensions"),
            config.get_or("mean_dimension_n", 4),
            config.get_or("mean_dimension_d", 1),
        ))
        .map(move |(height, width)| {
            let n = usize::exact_from(height * width);
            let a = NaturalMatrix::from_owned_elements(height, width, (&mut xs).take(n).collect());
            let b = NaturalMatrix::from_owned_elements(height, width, (&mut xs).take(n).collect());
            let c = NaturalMatrix::from_owned_elements(height, width, (&mut xs).take(n).collect());
            (a, b, c)
        }),
    )
}

pub fn special_random_natural_matrix_unsigned_unsigned_triple_gen(
    config: &GenConfig,
) -> It<(NaturalMatrix, u64, u64)> {
    Box::new(
        special_random_natural_matrix_gen(config)
            .zip(random_pairs_from_single(geometric_random_unsigneds::<u64>(
                EXAMPLE_SEED.fork("indices"),
                config.get_or("mean_dimension_n", 4),
                config.get_or("mean_dimension_d", 1),
            )))
            .map(|(m, (i, j))| (m, i, j)),
    )
}

pub fn special_random_natural_matrix_unsigned_unsigned_triple_gen_var_1(
    config: &GenConfig,
) -> It<(NaturalMatrix, usize, usize)> {
    Box::new(special_random_natural_matrix_gen(config).flat_map(natural_matrix_positions))
}

pub fn special_random_natural_matrix_unsigned_unsigned_triple_gen_var_2<T: PrimitiveUnsigned>(
    config: &GenConfig,
) -> It<(NaturalMatrix, T, u64)> {
    Box::new(
        random_triples(
            EXAMPLE_SEED,
            &|seed| {
                striped_random_natural_matrices(
                    seed,
                    config.get_or("mean_stripe_n", 32),
                    config.get_or("mean_stripe_d", 1),
                    config.get_or("mean_bits_n", 64),
                    config.get_or("mean_bits_d", 1),
                    config.get_or("mean_dimension_n", 4),
                    config.get_or("mean_dimension_d", 1),
                )
            },
            &|seed| {
                geometric_random_unsigneds(
                    seed,
                    config.get_or("mean_small_n", 64),
                    config.get_or("mean_small_d", 1),
                )
            },
            &|seed| {
                geometric_random_unsigneds(
                    seed,
                    config.get_or("mean_small_n", 64),
                    config.get_or("mean_small_d", 1),
                )
            },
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

pub fn special_random_natural_matrix_unsigned_natural_triple_gen_var_1<T: PrimitiveUnsigned>(
    config: &GenConfig,
) -> It<(NaturalMatrix, T, Natural)> {
    Box::new(
        random_triples(
            EXAMPLE_SEED,
            &|seed| {
                striped_random_natural_matrices(
                    seed,
                    config.get_or("mean_stripe_n", 32),
                    config.get_or("mean_stripe_d", 1),
                    config.get_or("mean_bits_n", 64),
                    config.get_or("mean_bits_d", 1),
                    config.get_or("mean_dimension_n", 4),
                    config.get_or("mean_dimension_d", 1),
                )
            },
            &|seed| {
                geometric_random_unsigneds(
                    seed,
                    config.get_or("mean_small_n", 64),
                    config.get_or("mean_small_d", 1),
                )
            },
            &|seed| {
                striped_random_naturals(
                    seed,
                    config.get_or("mean_stripe_n", 32),
                    config.get_or("mean_stripe_d", 1),
                    config.get_or("mean_bits_n", 64),
                    config.get_or("mean_bits_d", 1),
                )
            },
        )
        .map(|(a, bits, k)| {
            let m = a.elements.iter().max().cloned().unwrap_or_default() + k + Natural::ONE;
            (a, bits, m)
        }),
    )
}

pub fn special_random_natural_matrix_unsigned_pair_gen_var_2(
    config: &GenConfig,
) -> It<(NaturalMatrix, u64)> {
    Box::new(
        special_random_natural_matrix_gen(config)
            .flat_map(|m| (0..m.height()).map(move |i| (m.clone(), i))),
    )
}

pub fn special_random_natural_matrix_unsigned_pair_gen_var_3(
    config: &GenConfig,
) -> It<(NaturalMatrix, u64)> {
    Box::new(
        special_random_natural_matrix_gen(config)
            .flat_map(|m| (0..m.width()).map(move |i| (m.clone(), i))),
    )
}

pub fn special_random_natural_matrix_unsigned_pair_gen_var_4(
    config: &GenConfig,
) -> It<(NaturalMatrix, u64)> {
    Box::new(
        random_pairs(
            EXAMPLE_SEED,
            &|seed| {
                striped_random_natural_matrices(
                    seed,
                    config.get_or("mean_stripe_n", 32),
                    config.get_or("mean_stripe_d", 1),
                    config.get_or("mean_bits_n", 64),
                    config.get_or("mean_bits_d", 1),
                    config.get_or("mean_dimension_n", 4),
                    config.get_or("mean_dimension_d", 1),
                )
            },
            &|seed| {
                geometric_random_unsigneds::<u64>(
                    seed,
                    config.get_or("mean_small_n", 64),
                    config.get_or("mean_small_d", 1),
                )
            },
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

pub fn special_random_natural_matrix_unsigned_pair_gen_var_9(
    config: &GenConfig,
) -> It<(NaturalMatrix, u64)> {
    Box::new(
        special_random_natural_matrix_unsigned_pair_gen_var_4(config)
            .filter(|(a, _)| a.width() == a.height() + 1),
    )
}

pub fn special_random_natural_matrix_unsigned_pair_gen_var_6(
    config: &GenConfig,
) -> It<(NaturalMatrix, u64)> {
    Box::new(
        random_pairs(
            EXAMPLE_SEED,
            &|seed| {
                striped_random_natural_square_matrices(
                    seed,
                    config.get_or("mean_stripe_n", 32),
                    config.get_or("mean_stripe_d", 1),
                    config.get_or("mean_bits_n", 64),
                    config.get_or("mean_bits_d", 1),
                    config.get_or("mean_dimension_n", 4),
                    config.get_or("mean_dimension_d", 1),
                )
            },
            &|seed| {
                geometric_random_unsigneds::<u64>(
                    seed,
                    config.get_or("mean_small_n", 64),
                    config.get_or("mean_small_d", 1),
                )
            },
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

pub fn special_random_natural_matrix_unsigned_pair_gen_var_8(
    config: &GenConfig,
) -> It<(NaturalMatrix, u64)> {
    Box::new(
        special_random_natural_matrix_unsigned_pair_gen_var_6(config)
            .filter(|(a, _)| a.height() <= 8),
    )
}

pub fn special_random_natural_matrix_unsigned_unsigned_unsigned_quadruple_gen_var_1(
    config: &GenConfig,
) -> It<(NaturalMatrix, u64, u64, u64)> {
    Box::new(
        special_random_natural_matrix_unsigned_pair_gen_var_6(config)
            .flat_map(|(a, x)| square_matrix_positions_with(a, x)),
    )
}

pub fn special_random_natural_matrix_unsigned_unsigned_triple_gen_var_5(
    config: &GenConfig,
) -> It<(NaturalMatrix, u64, u64)> {
    Box::new(
        special_random_natural_matrix_unsigned_pair_gen_var_6(config)
            .zip(geometric_random_unsigneds::<u64>(
                EXAMPLE_SEED.fork("exp"),
                config.get_or("mean_small_n", 16),
                config.get_or("mean_small_d", 1),
            ))
            .map(|((a, pow), exp)| (a, exp, pow)),
    )
}

pub fn special_random_natural_matrix_unsigned_natural_triple_gen_var_2(
    config: &GenConfig,
) -> It<(NaturalMatrix, u64, Natural)> {
    Box::new(
        special_random_natural_matrix_natural_pair_gen_var_3(config)
            .zip(geometric_random_unsigneds::<u64>(
                EXAMPLE_SEED.fork("exp"),
                config.get_or("mean_small_n", 16),
                config.get_or("mean_small_d", 1),
            ))
            .map(|((a, m), exp)| (a, exp, m)),
    )
}

pub fn special_random_natural_matrix_unsigned_natural_vector_triple_gen_var_1(
    config: &GenConfig,
) -> It<(NaturalMatrix, u64, NaturalVector)> {
    let mut xs = striped_random_naturals(
        EXAMPLE_SEED.fork("vector"),
        config.get_or("mean_stripe_n", 32),
        config.get_or("mean_stripe_d", 1),
        config.get_or("mean_bits_n", 64),
        config.get_or("mean_bits_d", 1),
    );
    Box::new(
        special_random_natural_matrix_unsigned_pair_gen_var_2(config).map(move |(m, i)| {
            let v = (&mut xs).take(usize::exact_from(m.width())).collect();
            (m, i, v)
        }),
    )
}

pub fn special_random_natural_matrix_unsigned_natural_vector_triple_gen_var_2(
    config: &GenConfig,
) -> It<(NaturalMatrix, u64, NaturalVector)> {
    let mut xs = striped_random_naturals(
        EXAMPLE_SEED.fork("vector"),
        config.get_or("mean_stripe_n", 32),
        config.get_or("mean_stripe_d", 1),
        config.get_or("mean_bits_n", 64),
        config.get_or("mean_bits_d", 1),
    );
    Box::new(
        special_random_natural_matrix_unsigned_pair_gen_var_3(config).map(move |(m, i)| {
            let v = (&mut xs).take(usize::exact_from(m.height())).collect();
            (m, i, v)
        }),
    )
}

// -- NaturalVector --

pub fn special_random_natural_vector_gen(config: &GenConfig) -> It<NaturalVector> {
    Box::new(striped_random_natural_vectors(
        EXAMPLE_SEED,
        config.get_or("mean_stripe_n", 32),
        config.get_or("mean_stripe_d", 1),
        config.get_or("mean_bits_n", 64),
        config.get_or("mean_bits_d", 1),
        config.get_or("mean_length_n", 4),
        config.get_or("mean_length_d", 1),
    ))
}

pub fn special_random_natural_vector_pair_gen(
    config: &GenConfig,
) -> It<(NaturalVector, NaturalVector)> {
    Box::new(random_pairs_from_single(striped_random_natural_vectors(
        EXAMPLE_SEED,
        config.get_or("mean_stripe_n", 32),
        config.get_or("mean_stripe_d", 1),
        config.get_or("mean_bits_n", 64),
        config.get_or("mean_bits_d", 1),
        config.get_or("mean_length_n", 4),
        config.get_or("mean_length_d", 1),
    )))
}

pub fn special_random_natural_vector_unsigned_pair_gen_var_1(
    config: &GenConfig,
) -> It<(NaturalVector, usize)> {
    Box::new(
        special_random_natural_vector_gen(config)
            .flat_map(|v| (0..v.elements.len()).map(move |i| (v.clone(), i))),
    )
}

pub fn special_random_natural_vector_unsigned_pair_gen_var_2(
    config: &GenConfig,
) -> It<(NaturalVector, u64)> {
    Box::new(random_pairs(
        EXAMPLE_SEED,
        &|seed| {
            striped_random_natural_vectors(
                seed,
                config.get_or("mean_stripe_n", 32),
                config.get_or("mean_stripe_d", 1),
                config.get_or("mean_bits_n", 64),
                config.get_or("mean_bits_d", 1),
                config.get_or("mean_length_n", 4),
                config.get_or("mean_length_d", 1),
            )
        },
        &|seed| random_unsigned_inclusive_range(seed, 0, 19),
    ))
}

pub fn special_random_natural_vector_unsigned_pair_gen_var_4<T: PrimitiveUnsigned>(
    config: &GenConfig,
) -> It<(NaturalVector, T)> {
    Box::new(random_pairs(
        EXAMPLE_SEED,
        &|seed| {
            striped_random_natural_vectors(
                seed,
                config.get_or("mean_stripe_n", 32),
                config.get_or("mean_stripe_d", 1),
                config.get_or("mean_bits_n", 64),
                config.get_or("mean_bits_d", 1),
                config.get_or("mean_length_n", 4),
                config.get_or("mean_length_d", 1),
            )
        },
        &|seed| {
            geometric_random_unsigneds(
                seed,
                config.get_or("mean_small_n", 64),
                config.get_or("mean_small_d", 1),
            )
        },
    ))
}

pub fn special_random_natural_vector_signed_pair_gen_var_1<T: PrimitiveSigned>(
    config: &GenConfig,
) -> It<(NaturalVector, T)> {
    Box::new(random_pairs(
        EXAMPLE_SEED,
        &|seed| {
            striped_random_natural_vectors(
                seed,
                config.get_or("mean_stripe_n", 32),
                config.get_or("mean_stripe_d", 1),
                config.get_or("mean_bits_n", 64),
                config.get_or("mean_bits_d", 1),
                config.get_or("mean_length_n", 4),
                config.get_or("mean_length_d", 1),
            )
        },
        &|seed| {
            geometric_random_signeds(
                seed,
                config.get_or("mean_small_n", 64),
                config.get_or("mean_small_d", 1),
            )
        },
    ))
}

pub fn special_random_natural_vector_unsigned_rounding_mode_triple_gen_var_1<T: PrimitiveUnsigned>(
    config: &GenConfig,
) -> It<(NaturalVector, T, RoundingMode)>
where
    NaturalVector: Shl<T, Output = NaturalVector>,
{
    Box::new(
        random_triples(
            EXAMPLE_SEED,
            &|seed| {
                striped_random_natural_vectors(
                    seed,
                    config.get_or("mean_stripe_n", 32),
                    config.get_or("mean_stripe_d", 1),
                    config.get_or("mean_bits_n", 64),
                    config.get_or("mean_bits_d", 1),
                    config.get_or("mean_length_n", 4),
                    config.get_or("mean_length_d", 1),
                )
            },
            &|seed| {
                geometric_random_unsigneds(
                    seed,
                    config.get_or("mean_small_n", 64),
                    config.get_or("mean_small_d", 1),
                )
            },
            &random_rounding_modes,
        )
        .map(|(v, i, rm)| (if rm == Exact { v << i } else { v }, i, rm)),
    )
}

pub fn special_random_natural_vector_signed_rounding_mode_triple_gen_var_1<T: PrimitiveSigned>(
    config: &GenConfig,
) -> It<(NaturalVector, T, RoundingMode)>
where
    NaturalVector: Shr<T, Output = NaturalVector>,
{
    Box::new(
        random_triples(
            EXAMPLE_SEED,
            &|seed| {
                striped_random_natural_vectors(
                    seed,
                    config.get_or("mean_stripe_n", 32),
                    config.get_or("mean_stripe_d", 1),
                    config.get_or("mean_bits_n", 64),
                    config.get_or("mean_bits_d", 1),
                    config.get_or("mean_length_n", 4),
                    config.get_or("mean_length_d", 1),
                )
            },
            &|seed| {
                geometric_random_signeds(
                    seed,
                    config.get_or("mean_small_n", 64),
                    config.get_or("mean_small_d", 1),
                )
            },
            &random_rounding_modes,
        )
        .map(|(v, i, rm)| {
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

pub fn special_random_natural_vector_signed_rounding_mode_triple_gen_var_2<T: PrimitiveSigned>(
    config: &GenConfig,
) -> It<(NaturalVector, T, RoundingMode)>
where
    NaturalVector: Shl<T, Output = NaturalVector>,
{
    Box::new(
        random_triples(
            EXAMPLE_SEED,
            &|seed| {
                striped_random_natural_vectors(
                    seed,
                    config.get_or("mean_stripe_n", 32),
                    config.get_or("mean_stripe_d", 1),
                    config.get_or("mean_bits_n", 64),
                    config.get_or("mean_bits_d", 1),
                    config.get_or("mean_length_n", 4),
                    config.get_or("mean_length_d", 1),
                )
            },
            &|seed| {
                geometric_random_signeds(
                    seed,
                    config.get_or("mean_small_n", 64),
                    config.get_or("mean_small_d", 1),
                )
            },
            &random_rounding_modes,
        )
        .map(|(v, i, rm)| {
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

pub fn special_random_integer_vector_unsigned_pair_gen_var_2(
    config: &GenConfig,
) -> It<(IntegerVector, u64)> {
    Box::new(random_pairs(
        EXAMPLE_SEED,
        &|seed| {
            striped_random_integer_vectors(
                seed,
                config.get_or("mean_stripe_n", 32),
                config.get_or("mean_stripe_d", 1),
                config.get_or("mean_bits_n", 64),
                config.get_or("mean_bits_d", 1),
                config.get_or("mean_length_n", 4),
                config.get_or("mean_length_d", 1),
            )
        },
        &|seed| random_unsigned_inclusive_range(seed, 0, 19),
    ))
}

pub fn special_random_integer_vector_unsigned_pair_gen_var_3<T: PrimitiveUnsigned>(
    config: &GenConfig,
) -> It<(IntegerVector, T)> {
    Box::new(random_pairs(
        EXAMPLE_SEED,
        &|seed| {
            striped_random_integer_vectors(
                seed,
                config.get_or("mean_stripe_n", 32),
                config.get_or("mean_stripe_d", 1),
                config.get_or("mean_bits_n", 64),
                config.get_or("mean_bits_d", 1),
                config.get_or("mean_length_n", 4),
                config.get_or("mean_length_d", 1),
            )
        },
        &|seed| {
            geometric_random_unsigneds(
                seed,
                config.get_or("mean_small_n", 64),
                config.get_or("mean_small_d", 1),
            )
        },
    ))
}

pub fn special_random_integer_vector_signed_pair_gen_var_1<T: PrimitiveSigned>(
    config: &GenConfig,
) -> It<(IntegerVector, T)> {
    Box::new(random_pairs(
        EXAMPLE_SEED,
        &|seed| {
            striped_random_integer_vectors(
                seed,
                config.get_or("mean_stripe_n", 32),
                config.get_or("mean_stripe_d", 1),
                config.get_or("mean_bits_n", 64),
                config.get_or("mean_bits_d", 1),
                config.get_or("mean_length_n", 4),
                config.get_or("mean_length_d", 1),
            )
        },
        &|seed| {
            geometric_random_signeds(
                seed,
                config.get_or("mean_small_n", 64),
                config.get_or("mean_small_d", 1),
            )
        },
    ))
}

pub fn special_random_integer_vector_unsigned_rounding_mode_triple_gen_var_1<T: PrimitiveUnsigned>(
    config: &GenConfig,
) -> It<(IntegerVector, T, RoundingMode)>
where
    IntegerVector: Shl<T, Output = IntegerVector>,
{
    Box::new(
        random_triples(
            EXAMPLE_SEED,
            &|seed| {
                striped_random_integer_vectors(
                    seed,
                    config.get_or("mean_stripe_n", 32),
                    config.get_or("mean_stripe_d", 1),
                    config.get_or("mean_bits_n", 64),
                    config.get_or("mean_bits_d", 1),
                    config.get_or("mean_length_n", 4),
                    config.get_or("mean_length_d", 1),
                )
            },
            &|seed| {
                geometric_random_unsigneds(
                    seed,
                    config.get_or("mean_small_n", 64),
                    config.get_or("mean_small_d", 1),
                )
            },
            &random_rounding_modes,
        )
        .map(|(v, i, rm)| (if rm == Exact { v << i } else { v }, i, rm)),
    )
}

pub fn special_random_integer_vector_signed_rounding_mode_triple_gen_var_1<T: PrimitiveSigned>(
    config: &GenConfig,
) -> It<(IntegerVector, T, RoundingMode)>
where
    IntegerVector: Shr<T, Output = IntegerVector>,
{
    Box::new(
        random_triples(
            EXAMPLE_SEED,
            &|seed| {
                striped_random_integer_vectors(
                    seed,
                    config.get_or("mean_stripe_n", 32),
                    config.get_or("mean_stripe_d", 1),
                    config.get_or("mean_bits_n", 64),
                    config.get_or("mean_bits_d", 1),
                    config.get_or("mean_length_n", 4),
                    config.get_or("mean_length_d", 1),
                )
            },
            &|seed| {
                geometric_random_signeds(
                    seed,
                    config.get_or("mean_small_n", 64),
                    config.get_or("mean_small_d", 1),
                )
            },
            &random_rounding_modes,
        )
        .map(|(v, i, rm)| {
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

pub fn special_random_integer_vector_signed_rounding_mode_triple_gen_var_2<T: PrimitiveSigned>(
    config: &GenConfig,
) -> It<(IntegerVector, T, RoundingMode)>
where
    IntegerVector: Shl<T, Output = IntegerVector>,
{
    Box::new(
        random_triples(
            EXAMPLE_SEED,
            &|seed| {
                striped_random_integer_vectors(
                    seed,
                    config.get_or("mean_stripe_n", 32),
                    config.get_or("mean_stripe_d", 1),
                    config.get_or("mean_bits_n", 64),
                    config.get_or("mean_bits_d", 1),
                    config.get_or("mean_length_n", 4),
                    config.get_or("mean_length_d", 1),
                )
            },
            &|seed| {
                geometric_random_signeds(
                    seed,
                    config.get_or("mean_small_n", 64),
                    config.get_or("mean_small_d", 1),
                )
            },
            &random_rounding_modes,
        )
        .map(|(v, i, rm)| {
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

pub fn special_random_natural_vector_natural_pair_gen_var_1(
    config: &GenConfig,
) -> It<(NaturalVector, Natural)> {
    Box::new(random_pairs(
        EXAMPLE_SEED,
        &|seed| {
            striped_random_natural_vectors(
                seed,
                config.get_or("mean_stripe_n", 32),
                config.get_or("mean_stripe_d", 1),
                config.get_or("mean_bits_n", 64),
                config.get_or("mean_bits_d", 1),
                config.get_or("mean_length_n", 4),
                config.get_or("mean_length_d", 1),
            )
        },
        &|seed| {
            striped_random_positive_naturals(
                seed,
                config.get_or("mean_stripe_n", 32),
                config.get_or("mean_stripe_d", 1),
                config.get_or("mean_bits_n", 64),
                config.get_or("mean_bits_d", 1),
            )
        },
    ))
}

// When the rounding mode is `Exact`, every element of the vector is multiplied by the scalar.
pub fn special_random_natural_vector_natural_rounding_mode_triple_gen_var_1(
    config: &GenConfig,
) -> It<(NaturalVector, Natural, RoundingMode)> {
    Box::new(
        special_random_natural_vector_natural_pair_gen_var_1(config)
            .zip(random_rounding_modes(EXAMPLE_SEED.fork("rm")))
            .map(|((v, c), rm)| (if rm == Exact { v * &c } else { v }, c, rm)),
    )
}

// Every element of the vector is multiplied by the scalar.
pub fn special_random_natural_vector_natural_pair_gen_var_3(
    config: &GenConfig,
) -> It<(NaturalVector, Natural)> {
    Box::new(special_random_natural_vector_natural_pair_gen_var_1(config).map(|(v, c)| (v * &c, c)))
}

pub fn special_random_natural_vector_natural_pair_gen(
    config: &GenConfig,
) -> It<(NaturalVector, Natural)> {
    Box::new(random_pairs(
        EXAMPLE_SEED,
        &|seed| {
            striped_random_natural_vectors(
                seed,
                config.get_or("mean_stripe_n", 32),
                config.get_or("mean_stripe_d", 1),
                config.get_or("mean_bits_n", 64),
                config.get_or("mean_bits_d", 1),
                config.get_or("mean_length_n", 4),
                config.get_or("mean_length_d", 1),
            )
        },
        &|seed| {
            striped_random_naturals(
                seed,
                config.get_or("mean_stripe_n", 32),
                config.get_or("mean_stripe_d", 1),
                config.get_or("mean_bits_n", 64),
                config.get_or("mean_bits_d", 1),
            )
        },
    ))
}

pub fn special_random_integer_vector_natural_pair_gen_var_1(
    config: &GenConfig,
) -> It<(IntegerVector, Natural)> {
    Box::new(random_pairs(
        EXAMPLE_SEED,
        &|seed| {
            striped_random_integer_vectors(
                seed,
                config.get_or("mean_stripe_n", 32),
                config.get_or("mean_stripe_d", 1),
                config.get_or("mean_bits_n", 64),
                config.get_or("mean_bits_d", 1),
                config.get_or("mean_length_n", 4),
                config.get_or("mean_length_d", 1),
            )
        },
        &|seed| {
            striped_random_positive_naturals(
                seed,
                config.get_or("mean_stripe_n", 32),
                config.get_or("mean_stripe_d", 1),
                config.get_or("mean_bits_n", 64),
                config.get_or("mean_bits_d", 1),
            )
        },
    ))
}

pub fn special_random_integer_vector_integer_pair_gen_var_1(
    config: &GenConfig,
) -> It<(IntegerVector, Integer)> {
    Box::new(random_pairs(
        EXAMPLE_SEED,
        &|seed| {
            striped_random_integer_vectors(
                seed,
                config.get_or("mean_stripe_n", 32),
                config.get_or("mean_stripe_d", 1),
                config.get_or("mean_bits_n", 64),
                config.get_or("mean_bits_d", 1),
                config.get_or("mean_length_n", 4),
                config.get_or("mean_length_d", 1),
            )
        },
        &|seed| {
            striped_random_nonzero_integers(
                seed,
                config.get_or("mean_stripe_n", 32),
                config.get_or("mean_stripe_d", 1),
                config.get_or("mean_bits_n", 64),
                config.get_or("mean_bits_d", 1),
            )
        },
    ))
}

// When the rounding mode is `Exact`, every element of the vector is multiplied by the scalar.
pub fn special_random_integer_vector_integer_rounding_mode_triple_gen_var_1(
    config: &GenConfig,
) -> It<(IntegerVector, Integer, RoundingMode)> {
    Box::new(
        special_random_integer_vector_integer_pair_gen_var_1(config)
            .zip(random_rounding_modes(EXAMPLE_SEED.fork("rm")))
            .map(|((v, c), rm)| (if rm == Exact { v * &c } else { v }, c, rm)),
    )
}

// Every element of the vector is multiplied by the scalar.
pub fn special_random_integer_vector_integer_pair_gen_var_2(
    config: &GenConfig,
) -> It<(IntegerVector, Integer)> {
    Box::new(special_random_integer_vector_integer_pair_gen_var_1(config).map(|(v, c)| (v * &c, c)))
}

pub fn special_random_integer_vector_integer_pair_gen(
    config: &GenConfig,
) -> It<(IntegerVector, Integer)> {
    Box::new(random_pairs(
        EXAMPLE_SEED,
        &|seed| {
            striped_random_integer_vectors(
                seed,
                config.get_or("mean_stripe_n", 32),
                config.get_or("mean_stripe_d", 1),
                config.get_or("mean_bits_n", 64),
                config.get_or("mean_bits_d", 1),
                config.get_or("mean_length_n", 4),
                config.get_or("mean_length_d", 1),
            )
        },
        &|seed| {
            striped_random_integers(
                seed,
                config.get_or("mean_stripe_n", 32),
                config.get_or("mean_stripe_d", 1),
                config.get_or("mean_bits_n", 64),
                config.get_or("mean_bits_d", 1),
            )
        },
    ))
}

pub fn special_random_integer_vector_unsigned_pair_gen<T: PrimitiveUnsigned>(
    config: &GenConfig,
) -> It<(IntegerVector, T)> {
    Box::new(random_pairs(
        EXAMPLE_SEED,
        &|seed| {
            striped_random_integer_vectors(
                seed,
                config.get_or("mean_stripe_n", 32),
                config.get_or("mean_stripe_d", 1),
                config.get_or("mean_bits_n", 64),
                config.get_or("mean_bits_d", 1),
                config.get_or("mean_length_n", 4),
                config.get_or("mean_length_d", 1),
            )
        },
        &|seed| {
            striped_random_unsigneds(
                seed,
                config.get_or("mean_unsigned_stripe_n", T::WIDTH >> 1),
                config.get_or("mean_unsigned_stripe_d", 1),
            )
        },
    ))
}

pub fn special_random_natural_vector_unsigned_pair_gen<T: PrimitiveUnsigned>(
    config: &GenConfig,
) -> It<(NaturalVector, T)> {
    Box::new(random_pairs(
        EXAMPLE_SEED,
        &|seed| {
            striped_random_natural_vectors(
                seed,
                config.get_or("mean_stripe_n", 32),
                config.get_or("mean_stripe_d", 1),
                config.get_or("mean_bits_n", 64),
                config.get_or("mean_bits_d", 1),
                config.get_or("mean_length_n", 4),
                config.get_or("mean_length_d", 1),
            )
        },
        &|seed| {
            striped_random_unsigneds(
                seed,
                config.get_or("mean_unsigned_stripe_n", T::WIDTH >> 1),
                config.get_or("mean_unsigned_stripe_d", 1),
            )
        },
    ))
}

pub fn special_random_natural_vector_unsigned_pair_gen_var_3(
    config: &GenConfig,
) -> It<(NaturalVector, u64)> {
    Box::new(
        random_pairs(
            EXAMPLE_SEED,
            &|seed| {
                striped_random_natural_vectors(
                    seed,
                    config.get_or("mean_stripe_n", 32),
                    config.get_or("mean_stripe_d", 1),
                    config.get_or("mean_bits_n", 64),
                    config.get_or("mean_bits_d", 1),
                    config.get_or("mean_length_n", 4),
                    config.get_or("mean_length_d", 1),
                )
            },
            &|seed| {
                geometric_random_unsigneds::<u64>(
                    seed,
                    config.get_or("mean_small_n", 64),
                    config.get_or("mean_small_d", 1),
                )
            },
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

pub fn special_random_natural_vector_unsigned_pair_gen_var_5(
    config: &GenConfig,
) -> It<(NaturalVector, u64)> {
    Box::new(
        striped_random_natural_vectors_with_dimension(
            EXAMPLE_SEED,
            3,
            config.get_or("mean_stripe_n", 32),
            config.get_or("mean_stripe_d", 1),
            config.get_or("mean_bits_n", 64),
            config.get_or("mean_bits_d", 1),
        )
        .zip(geometric_random_unsigneds::<u64>(
            EXAMPLE_SEED.fork("pow"),
            config.get_or("mean_small_n", 64),
            config.get_or("mean_small_d", 1),
        ))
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

pub fn special_random_natural_vector_natural_pair_gen_var_2(
    config: &GenConfig,
) -> It<(NaturalVector, Natural)> {
    Box::new(
        random_pairs(
            EXAMPLE_SEED,
            &|seed| {
                striped_random_natural_vectors(
                    seed,
                    config.get_or("mean_stripe_n", 32),
                    config.get_or("mean_stripe_d", 1),
                    config.get_or("mean_bits_n", 64),
                    config.get_or("mean_bits_d", 1),
                    config.get_or("mean_length_n", 4),
                    config.get_or("mean_length_d", 1),
                )
            },
            &|seed| {
                striped_random_naturals(
                    seed,
                    config.get_or("mean_stripe_n", 32),
                    config.get_or("mean_stripe_d", 1),
                    config.get_or("mean_bits_n", 64),
                    config.get_or("mean_bits_d", 1),
                )
            },
        )
        .map(|(v, m)| {
            let m = v.elements.iter().max().cloned().unwrap_or_default() + m + Natural::ONE;
            (v, m)
        }),
    )
}

pub fn special_random_natural_vector_unsigned_vector_pair_gen<T: PrimitiveUnsigned>(
    config: &GenConfig,
) -> It<(NaturalVector, UnsignedVector<T>)> {
    Box::new(random_pairs(
        EXAMPLE_SEED,
        &|seed| {
            striped_random_natural_vectors(
                seed,
                config.get_or("mean_stripe_n", 32),
                config.get_or("mean_stripe_d", 1),
                config.get_or("mean_bits_n", 64),
                config.get_or("mean_bits_d", 1),
                config.get_or("mean_length_n", 4),
                config.get_or("mean_length_d", 1),
            )
        },
        &|seed| {
            striped_random_unsigned_vectors(
                seed,
                config.get_or("mean_unsigned_stripe_n", T::WIDTH >> 1),
                config.get_or("mean_unsigned_stripe_d", 1),
                config.get_or("mean_length_n", 4),
                config.get_or("mean_length_d", 1),
            )
        },
    ))
}

pub fn special_random_natural_vector_triple_gen(
    config: &GenConfig,
) -> It<(NaturalVector, NaturalVector, NaturalVector)> {
    Box::new(random_triples_from_single(striped_random_natural_vectors(
        EXAMPLE_SEED,
        config.get_or("mean_stripe_n", 32),
        config.get_or("mean_stripe_d", 1),
        config.get_or("mean_bits_n", 64),
        config.get_or("mean_bits_d", 1),
        config.get_or("mean_length_n", 4),
        config.get_or("mean_length_d", 1),
    )))
}

pub fn special_random_natural_vector_pair_gen_var_1(
    config: &GenConfig,
) -> It<(NaturalVector, NaturalVector)> {
    Box::new(
        random_vecs(
            EXAMPLE_SEED,
            &|seed| {
                random_pairs_from_single(striped_random_naturals(
                    seed,
                    config.get_or("mean_stripe_n", 32),
                    config.get_or("mean_stripe_d", 1),
                    config.get_or("mean_bits_n", 64),
                    config.get_or("mean_bits_d", 1),
                ))
            },
            config.get_or("mean_length_n", 4),
            config.get_or("mean_length_d", 1),
        )
        .map(|ps| {
            let (xs, ys) = ps.into_iter().unzip();
            (
                NaturalVector { elements: xs },
                NaturalVector { elements: ys },
            )
        }),
    )
}

pub fn special_random_natural_vector_triple_gen_var_1(
    config: &GenConfig,
) -> It<(NaturalVector, NaturalVector, NaturalVector)> {
    Box::new(
        random_vecs(
            EXAMPLE_SEED,
            &|seed| {
                random_triples_from_single(striped_random_naturals(
                    seed,
                    config.get_or("mean_stripe_n", 32),
                    config.get_or("mean_stripe_d", 1),
                    config.get_or("mean_bits_n", 64),
                    config.get_or("mean_bits_d", 1),
                ))
            },
            config.get_or("mean_length_n", 4),
            config.get_or("mean_length_d", 1),
        )
        .map(|ts| {
            let mut xs = Vec::with_capacity(ts.len());
            let mut ys = Vec::with_capacity(ts.len());
            let mut zs = Vec::with_capacity(ts.len());
            for (x, y, z) in ts {
                xs.push(x);
                ys.push(y);
                zs.push(z);
            }
            (
                NaturalVector { elements: xs },
                NaturalVector { elements: ys },
                NaturalVector { elements: zs },
            )
        }),
    )
}

pub fn special_random_natural_vector_natural_vector_unsigned_triple_gen_var_1(
    config: &GenConfig,
) -> It<(NaturalVector, NaturalVector, u64)> {
    Box::new(
        special_random_natural_vector_pair_gen_var_1(config)
            .zip(geometric_random_unsigneds::<u64>(
                EXAMPLE_SEED.fork("pow"),
                config.get_or("mean_small_n", 64),
                config.get_or("mean_small_d", 1),
            ))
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

pub fn special_random_natural_vector_natural_vector_unsigned_triple_gen_var_2(
    config: &GenConfig,
) -> It<(NaturalVector, NaturalVector, u64)> {
    Box::new(
        random_pairs_from_single(striped_random_natural_vectors_with_dimension(
            EXAMPLE_SEED,
            3,
            config.get_or("mean_stripe_n", 32),
            config.get_or("mean_stripe_d", 1),
            config.get_or("mean_bits_n", 64),
            config.get_or("mean_bits_d", 1),
        ))
        .zip(geometric_random_unsigneds::<u64>(
            EXAMPLE_SEED.fork("pow"),
            config.get_or("mean_small_n", 64),
            config.get_or("mean_small_d", 1),
        ))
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

pub fn special_random_natural_vector_natural_vector_natural_unsigned_quadruple_gen_var_1(
    config: &GenConfig,
) -> It<(NaturalVector, NaturalVector, Natural, u64)> {
    Box::new(
        special_random_natural_vector_natural_vector_natural_triple_gen_var_2(config)
            .zip(geometric_random_unsigneds::<u64>(
                EXAMPLE_SEED.fork("pow"),
                config.get_or("mean_small_n", 64),
                config.get_or("mean_small_d", 1),
            ))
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

pub fn special_random_natural_vector_natural_vector_natural_unsigned_unsigned_quintuple_gen_var_1(
    config: &GenConfig,
) -> It<(NaturalVector, NaturalVector, Natural, u64, u64)> {
    Box::new(
        special_random_natural_vector_natural_vector_natural_unsigned_quadruple_gen_var_1(config)
            .zip(geometric_random_unsigneds::<u64>(
                EXAMPLE_SEED.fork("bits"),
                config.get_or("mean_small_n", 64),
                config.get_or("mean_small_d", 1),
            ))
            .map(|((v, w, c, pow), bits)| (v, w, c, bits, pow)),
    )
}

pub fn special_random_natural_vector_natural_vector_natural_unsigned_quadruple_gen_var_2(
    config: &GenConfig,
) -> It<(NaturalVector, NaturalVector, Natural, u64)> {
    Box::new(
        special_random_natural_vector_natural_vector_natural_triple_gen_var_2(config)
            .zip(geometric_random_unsigneds::<u64>(
                EXAMPLE_SEED.fork("bits"),
                config.get_or("mean_small_n", 64),
                config.get_or("mean_small_d", 1),
            ))
            .map(|((v, w, c), bits)| (v, w, c, bits)),
    )
}

pub fn special_random_natural_vector_natural_unsigned_triple_gen_var_1(
    config: &GenConfig,
) -> It<(NaturalVector, Natural, u64)> {
    Box::new(
        special_random_natural_vector_natural_pair_gen(config)
            .zip(geometric_random_unsigneds::<u64>(
                EXAMPLE_SEED.fork("pow"),
                config.get_or("mean_small_n", 64),
                config.get_or("mean_small_d", 1),
            ))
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

pub fn special_random_natural_vector_natural_natural_triple_gen_var_1(
    config: &GenConfig,
) -> It<(NaturalVector, Natural, Natural)> {
    Box::new(
        special_random_natural_vector_natural_pair_gen(config)
            .zip(striped_random_naturals(
                EXAMPLE_SEED.fork("m"),
                config.get_or("mean_stripe_n", 32),
                config.get_or("mean_stripe_d", 1),
                config.get_or("mean_bits_n", 64),
                config.get_or("mean_bits_d", 1),
            ))
            .map(|((v, c), k)| {
                let max = v.elements.iter().max().unwrap_or(&c).max(&c).clone();
                (v, c, max + k + Natural::ONE)
            }),
    )
}

pub fn special_random_natural_vector_unsigned_unsigned_triple_gen_var_1<T: PrimitiveUnsigned>(
    config: &GenConfig,
) -> It<(NaturalVector, T, u64)> {
    Box::new(
        random_triples(
            EXAMPLE_SEED,
            &|seed| {
                striped_random_natural_vectors(
                    seed,
                    config.get_or("mean_stripe_n", 32),
                    config.get_or("mean_stripe_d", 1),
                    config.get_or("mean_bits_n", 64),
                    config.get_or("mean_bits_d", 1),
                    config.get_or("mean_length_n", 4),
                    config.get_or("mean_length_d", 1),
                )
            },
            &|seed| {
                geometric_random_unsigneds(
                    seed,
                    config.get_or("mean_small_n", 64),
                    config.get_or("mean_small_d", 1),
                )
            },
            &|seed| {
                geometric_random_unsigneds(
                    seed,
                    config.get_or("mean_small_n", 64),
                    config.get_or("mean_small_d", 1),
                )
            },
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

pub fn special_random_natural_vector_unsigned_natural_triple_gen_var_1<T: PrimitiveUnsigned>(
    config: &GenConfig,
) -> It<(NaturalVector, T, Natural)> {
    Box::new(
        random_triples(
            EXAMPLE_SEED,
            &|seed| {
                striped_random_natural_vectors(
                    seed,
                    config.get_or("mean_stripe_n", 32),
                    config.get_or("mean_stripe_d", 1),
                    config.get_or("mean_bits_n", 64),
                    config.get_or("mean_bits_d", 1),
                    config.get_or("mean_length_n", 4),
                    config.get_or("mean_length_d", 1),
                )
            },
            &|seed| {
                geometric_random_unsigneds(
                    seed,
                    config.get_or("mean_small_n", 64),
                    config.get_or("mean_small_d", 1),
                )
            },
            &|seed| {
                striped_random_naturals(
                    seed,
                    config.get_or("mean_stripe_n", 32),
                    config.get_or("mean_stripe_d", 1),
                    config.get_or("mean_bits_n", 64),
                    config.get_or("mean_bits_d", 1),
                )
            },
        )
        .map(|(v, bits, k)| {
            let m = v.elements.iter().max().cloned().unwrap_or_default() + k + Natural::ONE;
            (v, bits, m)
        }),
    )
}

pub fn special_random_natural_vector_natural_vector_natural_vector_unsigned_quadruple_gen_var_1(
    config: &GenConfig,
) -> It<(NaturalVector, NaturalVector, NaturalVector, u64)> {
    Box::new(
        special_random_natural_vector_triple_gen_var_1(config)
            .zip(geometric_random_unsigneds::<u64>(
                EXAMPLE_SEED.fork("pow"),
                config.get_or("mean_small_n", 64),
                config.get_or("mean_small_d", 1),
            ))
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
}

pub fn special_random_natural_vector_natural_vector_natural_triple_gen_var_1(
    config: &GenConfig,
) -> It<(NaturalVector, NaturalVector, Natural)> {
    Box::new(
        special_random_natural_vector_pair_gen_var_1(config)
            .zip(striped_random_naturals(
                EXAMPLE_SEED.fork("m"),
                config.get_or("mean_stripe_n", 32),
                config.get_or("mean_stripe_d", 1),
                config.get_or("mean_bits_n", 64),
                config.get_or("mean_bits_d", 1),
            ))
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

pub fn special_random_natural_vector_natural_vector_natural_triple_gen_var_3(
    config: &GenConfig,
) -> It<(NaturalVector, NaturalVector, Natural)> {
    Box::new(
        random_pairs_from_single(striped_random_natural_vectors_with_dimension(
            EXAMPLE_SEED,
            3,
            config.get_or("mean_stripe_n", 32),
            config.get_or("mean_stripe_d", 1),
            config.get_or("mean_bits_n", 64),
            config.get_or("mean_bits_d", 1),
        ))
        .zip(striped_random_naturals(
            EXAMPLE_SEED.fork("m"),
            config.get_or("mean_stripe_n", 32),
            config.get_or("mean_stripe_d", 1),
            config.get_or("mean_bits_n", 64),
            config.get_or("mean_bits_d", 1),
        ))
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

pub fn special_random_natural_vector_natural_pair_gen_var_4(
    config: &GenConfig,
) -> It<(NaturalVector, Natural)> {
    Box::new(
        striped_random_natural_vectors_with_dimension(
            EXAMPLE_SEED,
            3,
            config.get_or("mean_stripe_n", 32),
            config.get_or("mean_stripe_d", 1),
            config.get_or("mean_bits_n", 64),
            config.get_or("mean_bits_d", 1),
        )
        .zip(striped_random_naturals(
            EXAMPLE_SEED.fork("m"),
            config.get_or("mean_stripe_n", 32),
            config.get_or("mean_stripe_d", 1),
            config.get_or("mean_bits_n", 64),
            config.get_or("mean_bits_d", 1),
        ))
        .map(|(v, m)| {
            let m = v.elements.iter().max().cloned().unwrap_or_default() + m + Natural::ONE;
            (v, m)
        }),
    )
}

pub fn special_random_natural_vector_natural_vector_natural_natural_quadruple_gen_var_1(
    config: &GenConfig,
) -> It<(NaturalVector, NaturalVector, Natural, Natural)> {
    Box::new(
        special_random_natural_vector_natural_vector_natural_triple_gen_var_2(config)
            .zip(striped_random_naturals(
                EXAMPLE_SEED.fork("k"),
                config.get_or("mean_stripe_n", 32),
                config.get_or("mean_stripe_d", 1),
                config.get_or("mean_bits_n", 64),
                config.get_or("mean_bits_d", 1),
            ))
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

pub fn special_random_natural_vector_natural_vector_natural_unsigned_natural_quintuple_gen_var_1(
    config: &GenConfig,
) -> It<(NaturalVector, NaturalVector, Natural, u64, Natural)> {
    Box::new(
        special_random_natural_vector_natural_vector_natural_natural_quadruple_gen_var_1(config)
            .zip(geometric_random_unsigneds::<u64>(
                EXAMPLE_SEED.fork("bits"),
                config.get_or("mean_small_n", 64),
                config.get_or("mean_small_d", 1),
            ))
            .map(|((v, w, c, m), bits)| (v, w, c, bits, m)),
    )
}

pub fn special_random_natural_vector_natural_vector_natural_triple_gen_var_2(
    config: &GenConfig,
) -> It<(NaturalVector, NaturalVector, Natural)> {
    Box::new(
        special_random_natural_vector_pair_gen_var_1(config)
            .zip(striped_random_naturals(
                EXAMPLE_SEED.fork("c"),
                config.get_or("mean_stripe_n", 32),
                config.get_or("mean_stripe_d", 1),
                config.get_or("mean_bits_n", 64),
                config.get_or("mean_bits_d", 1),
            ))
            .map(|((v, w), c)| (v, w, c)),
    )
}

pub fn special_random_natural_vector_natural_vector_natural_vector_natural_quadruple_gen_var_1(
    config: &GenConfig,
) -> It<(NaturalVector, NaturalVector, NaturalVector, Natural)> {
    Box::new(
        special_random_natural_vector_triple_gen_var_1(config)
            .zip(striped_random_naturals(
                EXAMPLE_SEED.fork("m"),
                config.get_or("mean_stripe_n", 32),
                config.get_or("mean_stripe_d", 1),
                config.get_or("mean_bits_n", 64),
                config.get_or("mean_bits_d", 1),
            ))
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
}

// -- Vec<Natural> --

pub fn special_random_natural_vec_gen(config: &GenConfig) -> It<Vec<Natural>> {
    Box::new(random_vecs(
        EXAMPLE_SEED,
        &|seed| {
            striped_random_naturals(
                seed,
                config.get_or("mean_stripe_n", 32),
                config.get_or("mean_stripe_d", 1),
                config.get_or("mean_bits_n", 64),
                config.get_or("mean_bits_d", 1),
            )
        },
        config.get_or("mean_len_n", 4),
        config.get_or("mean_len_d", 1),
    ))
}

// -- (Vec<Natural>, Integer) --

pub fn special_random_natural_vec_integer_pair_gen_var_1(
    config: &GenConfig,
) -> It<(Vec<Natural>, Integer)> {
    Box::new(random_pairs(
        EXAMPLE_SEED,
        &|seed| {
            random_vecs(
                seed,
                &|seed_2| {
                    striped_random_positive_naturals(
                        seed_2,
                        config.get_or("mean_stripe_n", 32),
                        config.get_or("mean_stripe_d", 1),
                        config.get_or("mean_bits_n", 64),
                        config.get_or("mean_bits_d", 1),
                    )
                },
                config.get_or("mean_len_n", 4),
                config.get_or("mean_len_d", 1),
            )
        },
        &|seed| {
            striped_random_integers(
                seed.fork("xs"),
                config.get_or("mean_stripe_n", 32),
                config.get_or("mean_stripe_d", 1),
                config.get_or("mean_bits_n", 64),
                config.get_or("mean_bits_d", 1),
            )
        },
    ))
}

// -- (Vec<Natural>, Natural) --

pub fn special_random_natural_vec_natural_pair_gen_var_1(
    config: &GenConfig,
) -> It<(Vec<Natural>, Natural)> {
    Box::new(random_pairs(
        EXAMPLE_SEED,
        &|seed| {
            random_vecs(
                seed,
                &|seed_2| {
                    striped_random_naturals(
                        seed_2,
                        config.get_or("mean_stripe_n", 32),
                        config.get_or("mean_stripe_d", 1),
                        config.get_or("mean_bits_n", 64),
                        config.get_or("mean_bits_d", 1),
                    )
                },
                config.get_or("mean_digit_count_n", 4),
                config.get_or("mean_digit_count_d", 1),
            )
        },
        &|seed| {
            striped_random_natural_range_to_infinity(
                seed,
                Natural::power_of_2(Limb::WIDTH),
                config.get_or("mean_stripe_n", 32),
                config.get_or("mean_stripe_d", 1),
                Limb::WIDTH + 4,
                1,
            )
        },
    ))
}

pub fn special_random_natural_vec_natural_pair_gen_var_2(
    config: &GenConfig,
) -> It<(Vec<Natural>, Natural)> {
    Box::new(random_pairs(
        EXAMPLE_SEED,
        &|seed| {
            random_vecs(
                seed,
                &|seed_2| {
                    striped_random_naturals(
                        seed_2,
                        config.get_or("mean_stripe_n", 32),
                        config.get_or("mean_stripe_d", 1),
                        config.get_or("mean_bits_n", 64),
                        config.get_or("mean_bits_d", 1),
                    )
                },
                config.get_or("mean_digit_count_n", 4),
                config.get_or("mean_digit_count_d", 1),
            )
        },
        &|seed| {
            striped_random_natural_range_to_infinity(
                seed,
                Natural::TWO,
                config.get_or("mean_stripe_n", 32),
                config.get_or("mean_stripe_d", 1),
                config.get_or("mean_bits_n", 64),
                config.get_or("mean_bits_d", 1),
            )
        },
    ))
}

struct LargeDigitsRandomGenerator {
    bases: StripedRandomNaturalRangeToInfinity,
    digit_counts: GeometricRandomNaturalValues<usize>,
    bit_source: StripedBitSource,
}

impl Iterator for LargeDigitsRandomGenerator {
    type Item = (Vec<Natural>, Natural);

    fn next(&mut self) -> Option<(Vec<Natural>, Natural)> {
        let base = self.bases.next().unwrap();
        let bits = base.ceiling_log_base_2();
        let digit_count = self.digit_counts.next().unwrap();
        let mut digits = Vec::with_capacity(digit_count);
        for _ in 0..digit_count {
            loop {
                let x = get_striped_random_natural_with_up_to_bits(&mut self.bit_source, bits);
                if x < base {
                    digits.push(x);
                    break;
                }
            }
        }
        Some((digits, base))
    }
}

pub fn special_random_natural_vec_natural_pair_gen_var_3(
    config: &GenConfig,
) -> It<(Vec<Natural>, Natural)> {
    Box::new(LargeDigitsRandomGenerator {
        bases: striped_random_natural_range_to_infinity(
            EXAMPLE_SEED.fork("bases"),
            Natural::power_of_2(Limb::WIDTH),
            config.get_or("mean_stripe_n", 32),
            config.get_or("mean_stripe_d", 1),
            Limb::WIDTH + 4,
            1,
        ),
        digit_counts: geometric_random_unsigneds(
            EXAMPLE_SEED.fork("digit_counts"),
            config.get_or("mean_digit_count_n", 4),
            config.get_or("mean_digit_count_d", 1),
        ),
        bit_source: StripedBitSource::new(
            EXAMPLE_SEED.fork("bit_source"),
            config.get_or("mean_stripe_n", 32),
            config.get_or("mean_stripe_d", 1),
        ),
    })
}

pub fn striped_random_natural_vec_natural_pair_gen_var_4(
    config: &GenConfig,
) -> It<(Vec<Natural>, Natural)> {
    Box::new(LargeDigitsRandomGenerator {
        bases: striped_random_natural_range_to_infinity(
            EXAMPLE_SEED.fork("bases"),
            Natural::TWO,
            config.get_or("mean_stripe_n", 32),
            config.get_or("mean_stripe_d", 1),
            config.get_or("mean_bits_n", 64),
            config.get_or("mean_bits_d", 1),
        ),
        digit_counts: geometric_random_unsigneds(
            EXAMPLE_SEED.fork("digit_counts"),
            config.get_or("mean_digit_count_n", 4),
            config.get_or("mean_digit_count_d", 1),
        ),
        bit_source: StripedBitSource::new(
            EXAMPLE_SEED.fork("bit_source"),
            config.get_or("mean_stripe_n", 32),
            config.get_or("mean_stripe_d", 1),
        ),
    })
}

// -- (Vec<Natural>, Vec<Natural>) --

pub fn special_random_natural_vec_pair_gen_var_1(
    config: &GenConfig,
) -> It<(Vec<Natural>, Vec<Natural>)> {
    Box::new(
        random_vecs_min_length(
            EXAMPLE_SEED,
            1,
            &|seed| {
                random_pairs_from_single(striped_random_naturals(
                    seed,
                    config.get_or("mean_stripe_n", 32),
                    config.get_or("mean_stripe_d", 1),
                    config.get_or("mean_bits_n", 64),
                    config.get_or("mean_bits_d", 1),
                ))
            },
            config.get_or("mean_length_n", 4),
            config.get_or("mean_length_d", 1),
        )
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

// -- (Vec<Natural>, PrimitiveUnsigned) --

struct PowerOf2DigitsGenerator {
    log_bases: GeometricRandomNaturalValues<u64>,
    digit_counts: GeometricRandomNaturalValues<usize>,
    bit_source: StripedBitSource,
}

impl Iterator for PowerOf2DigitsGenerator {
    type Item = (Vec<Natural>, u64);

    fn next(&mut self) -> Option<(Vec<Natural>, u64)> {
        let log_base = self.log_bases.next().unwrap();
        let digit_count = self.digit_counts.next().unwrap();
        let mut digits = Vec::with_capacity(digit_count);
        for _ in 0..digit_count {
            digits.push(get_striped_random_natural_with_up_to_bits(
                &mut self.bit_source,
                log_base,
            ));
        }
        Some((digits, log_base))
    }
}

pub fn special_random_natural_vec_unsigned_pair_gen_var_1(
    config: &GenConfig,
) -> It<(Vec<Natural>, u64)> {
    Box::new(PowerOf2DigitsGenerator {
        log_bases: geometric_random_positive_unsigneds(
            EXAMPLE_SEED.fork("log_bases"),
            config.get_or("mean_log_base_n", 4),
            config.get_or("mean_log_base_d", 1),
        ),
        digit_counts: geometric_random_unsigneds(
            EXAMPLE_SEED.fork("digit_count"),
            config.get_or("mean_digit_count_n", 4),
            config.get_or("mean_digit_count_d", 1),
        ),
        bit_source: StripedBitSource::new(
            EXAMPLE_SEED.fork("bit_source"),
            config.get_or("mean_stripe_n", 32),
            config.get_or("mean_stripe_d", 1),
        ),
    })
}

pub fn special_random_natural_vec_unsigned_pair_gen_var_2<T: PrimitiveUnsigned>(
    config: &GenConfig,
) -> It<(Vec<Natural>, T)> {
    Box::new(random_pairs(
        EXAMPLE_SEED,
        &|seed| {
            random_vecs(
                seed,
                &|seed_2| {
                    striped_random_naturals(
                        seed_2,
                        config.get_or("mean_stripe_n", 32),
                        config.get_or("mean_stripe_d", 1),
                        config.get_or("mean_bits_n", 64),
                        config.get_or("mean_bits_d", 1),
                    )
                },
                config.get_or("mean_length_n", 4),
                config.get_or("mean_length_d", 1),
            )
        },
        &|seed| {
            geometric_random_positive_unsigneds(
                seed,
                config.get_or("mean_small_n", 64),
                config.get_or("mean_small_d", 1),
            )
        },
    ))
}

// -- Vec<PrimitiveUnsigned> --

// vars 1 through 4 are in malachite-base.

pub fn special_random_unsigned_vec_gen_var_5(config: &GenConfig) -> It<Vec<Limb>> {
    Box::new(
        striped_random_unsigned_vecs_min_length(
            EXAMPLE_SEED,
            1,
            config.get_or("mean_stripe_n", Limb::WIDTH << 1),
            config.get_or("mean_stripe_d", 1),
            config.get_or("mean_length_n", 4),
            config.get_or("mean_length_d", 1),
        )
        .map(|mut xs| {
            limbs_vec_mul_limb_in_place(&mut xs, 3);
            xs
        }),
    )
}

// var 6 is in malachite-base.

// -- (Vec<PrimitiveUnsigned>, Natural) --

pub fn special_random_unsigned_vec_natural_pair_gen_var_1(
    config: &GenConfig,
) -> It<(Vec<Limb>, Natural)> {
    Box::new(
        random_pairs(
            EXAMPLE_SEED,
            &|seed| {
                random_vecs_min_length(
                    seed,
                    1,
                    &|seed_2| {
                        striped_random_unsigneds::<Limb>(
                            seed_2,
                            config.get_or("mean_stripe_n", 32),
                            config.get_or("mean_stripe_d", 1),
                        )
                    },
                    config.get_or("mean_length_n", 6),
                    config.get_or("mean_length_d", 1),
                )
            },
            &|seed| {
                striped_random_naturals(
                    seed,
                    config.get_or("mean_stripe_n", 32),
                    config.get_or("mean_stripe_d", 1),
                    config.get_or("mean_bits_n", 256),
                    config.get_or("mean_bits_d", 1),
                )
            },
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

pub fn special_random_unsigned_vec_natural_vector_pair_gen_var_1(
    config: &GenConfig,
) -> It<(Vec<Limb>, NaturalVector)> {
    Box::new(
        random_pairs(
            EXAMPLE_SEED,
            &|seed| {
                random_vecs_min_length(
                    seed,
                    1,
                    &|seed_2| {
                        striped_random_unsigneds::<Limb>(
                            seed_2,
                            config.get_or("mean_stripe_n", 32),
                            config.get_or("mean_stripe_d", 1),
                        )
                    },
                    config.get_or("mean_length_n", 6),
                    config.get_or("mean_length_d", 1),
                )
            },
            &|seed| {
                striped_random_natural_vectors(
                    seed,
                    config.get_or("mean_stripe_n", 32),
                    config.get_or("mean_stripe_d", 1),
                    config.get_or("mean_bits_n", 256),
                    config.get_or("mean_bits_d", 1),
                    config.get_or("mean_length_n", 4),
                    config.get_or("mean_length_d", 1),
                )
            },
        )
        .map(|(ms, v): (Vec<Limb>, NaturalVector)| {
            let mut moduli = Vec::new();
            for a in ms {
                let m = a.max(2);
                if moduli.iter().all(|&prev: &Limb| m.coprime_with(prev)) {
                    moduli.push(m);
                }
            }
            (moduli, v)
        }),
    )
}

pub fn special_random_unsigned_vec_integer_vector_pair_gen_var_1(
    config: &GenConfig,
) -> It<(Vec<Limb>, IntegerVector)> {
    Box::new(
        random_pairs(
            EXAMPLE_SEED,
            &|seed| {
                random_vecs_min_length(
                    seed,
                    1,
                    &|seed_2| {
                        striped_random_unsigneds::<Limb>(
                            seed_2,
                            config.get_or("mean_stripe_n", 32),
                            config.get_or("mean_stripe_d", 1),
                        )
                    },
                    config.get_or("mean_length_n", 6),
                    config.get_or("mean_length_d", 1),
                )
            },
            &|seed| {
                striped_random_integer_vectors(
                    seed,
                    config.get_or("mean_stripe_n", 32),
                    config.get_or("mean_stripe_d", 1),
                    config.get_or("mean_bits_n", 256),
                    config.get_or("mean_bits_d", 1),
                    config.get_or("mean_length_n", 4),
                    config.get_or("mean_length_d", 1),
                )
            },
        )
        .map(|(ms, v): (Vec<Limb>, IntegerVector)| {
            let mut moduli = Vec::new();
            for a in ms {
                let m = a.max(2);
                if moduli.iter().all(|&prev: &Limb| m.coprime_with(prev)) {
                    moduli.push(m);
                }
            }
            (moduli, v)
        }),
    )
}

pub fn special_random_unsigned_vec_natural_matrix_pair_gen_var_1(
    config: &GenConfig,
) -> It<(Vec<Limb>, NaturalMatrix)> {
    Box::new(
        random_pairs(
            EXAMPLE_SEED,
            &|seed| {
                random_vecs_min_length(
                    seed,
                    1,
                    &|seed_2| {
                        striped_random_unsigneds::<Limb>(
                            seed_2,
                            config.get_or("mean_stripe_n", 32),
                            config.get_or("mean_stripe_d", 1),
                        )
                    },
                    config.get_or("mean_length_n", 6),
                    config.get_or("mean_length_d", 1),
                )
            },
            &|seed| {
                striped_random_natural_matrices(
                    seed,
                    config.get_or("mean_stripe_n", 32),
                    config.get_or("mean_stripe_d", 1),
                    config.get_or("mean_bits_n", 256),
                    config.get_or("mean_bits_d", 1),
                    config.get_or("mean_dimension_n", 4),
                    config.get_or("mean_dimension_d", 1),
                )
            },
        )
        .map(|(ms, v): (Vec<Limb>, NaturalMatrix)| {
            let mut moduli = Vec::new();
            for a in ms {
                let m = a.max(2);
                if moduli.iter().all(|&prev: &Limb| m.coprime_with(prev)) {
                    moduli.push(m);
                }
            }
            (moduli, v)
        }),
    )
}

pub fn special_random_unsigned_vec_integer_matrix_pair_gen_var_1(
    config: &GenConfig,
) -> It<(Vec<Limb>, IntegerMatrix)> {
    Box::new(
        random_pairs(
            EXAMPLE_SEED,
            &|seed| {
                random_vecs_min_length(
                    seed,
                    1,
                    &|seed_2| {
                        striped_random_unsigneds::<Limb>(
                            seed_2,
                            config.get_or("mean_stripe_n", 32),
                            config.get_or("mean_stripe_d", 1),
                        )
                    },
                    config.get_or("mean_length_n", 6),
                    config.get_or("mean_length_d", 1),
                )
            },
            &|seed| {
                striped_random_integer_matrices(
                    seed,
                    config.get_or("mean_stripe_n", 32),
                    config.get_or("mean_stripe_d", 1),
                    config.get_or("mean_bits_n", 256),
                    config.get_or("mean_bits_d", 1),
                    config.get_or("mean_dimension_n", 4),
                    config.get_or("mean_dimension_d", 1),
                )
            },
        )
        .map(|(ms, v): (Vec<Limb>, IntegerMatrix)| {
            let mut moduli = Vec::new();
            for a in ms {
                let m = a.max(2);
                if moduli.iter().all(|&prev: &Limb| m.coprime_with(prev)) {
                    moduli.push(m);
                }
            }
            (moduli, v)
        }),
    )
}

// A random shape and random positive moduli, with matrices of that shape whose elements are random
// values reduced into the moduli's ranges.
pub fn special_random_natural_matrix_natural_unsigned_matrix_unsigned_quadruple_gen_var_1(
    config: &GenConfig,
) -> It<(NaturalMatrix, Natural, UnsignedMatrix<Limb>, Limb)> {
    let mut m1s = striped_random_positive_naturals(
        EXAMPLE_SEED.fork("m1"),
        config.get_or("mean_stripe_n", 32),
        config.get_or("mean_stripe_d", 1),
        config.get_or("mean_bits_n", 64),
        config.get_or("mean_bits_d", 1),
    );
    let mut m2s = striped_random_positive_unsigneds::<Limb>(
        EXAMPLE_SEED.fork("m2"),
        config.get_or("mean_stripe_n", 32),
        config.get_or("mean_stripe_d", 1),
    );
    let mut xs = striped_random_naturals(
        EXAMPLE_SEED.fork("elements"),
        config.get_or("mean_stripe_n", 32),
        config.get_or("mean_stripe_d", 1),
        config.get_or("mean_bits_n", 64),
        config.get_or("mean_bits_d", 1),
    );
    let mut ys = striped_random_unsigneds::<Limb>(
        EXAMPLE_SEED.fork("residues"),
        config.get_or("mean_stripe_n", 32),
        config.get_or("mean_stripe_d", 1),
    );
    Box::new(
        random_pairs_from_single(geometric_random_unsigneds::<u64>(
            EXAMPLE_SEED.fork("dimensions"),
            config.get_or("mean_dimension_n", 4),
            config.get_or("mean_dimension_d", 1),
        ))
        .map(move |(height, width)| {
            let m1 = m1s.next().unwrap();
            let m2 = m2s.next().unwrap();
            let n = usize::exact_from(height * width);
            let a = NaturalMatrix::from_owned_elements(
                height,
                width,
                (&mut xs).take(n).map(|x| x % &m1).collect(),
            );
            let b = UnsignedMatrix::from_owned_elements(
                height,
                width,
                (&mut ys).take(n).map(|y| y % m2).collect(),
            );
            (a, m1, b, m2)
        }),
    )
}

// A random shape and random positive moduli, with matrices of that shape whose elements are random
// values reduced into the moduli's ranges.
pub fn special_random_integer_matrix_natural_unsigned_matrix_unsigned_quadruple_gen_var_1(
    config: &GenConfig,
) -> It<(IntegerMatrix, Natural, UnsignedMatrix<Limb>, Limb)> {
    let mut m1s = striped_random_positive_naturals(
        EXAMPLE_SEED.fork("m1"),
        config.get_or("mean_stripe_n", 32),
        config.get_or("mean_stripe_d", 1),
        config.get_or("mean_bits_n", 64),
        config.get_or("mean_bits_d", 1),
    );
    let mut m2s = striped_random_positive_unsigneds::<Limb>(
        EXAMPLE_SEED.fork("m2"),
        config.get_or("mean_stripe_n", 32),
        config.get_or("mean_stripe_d", 1),
    );
    let mut xs = striped_random_naturals(
        EXAMPLE_SEED.fork("elements"),
        config.get_or("mean_stripe_n", 32),
        config.get_or("mean_stripe_d", 1),
        config.get_or("mean_bits_n", 64),
        config.get_or("mean_bits_d", 1),
    );
    let mut ys = striped_random_unsigneds::<Limb>(
        EXAMPLE_SEED.fork("residues"),
        config.get_or("mean_stripe_n", 32),
        config.get_or("mean_stripe_d", 1),
    );
    Box::new(
        random_pairs_from_single(geometric_random_unsigneds::<u64>(
            EXAMPLE_SEED.fork("dimensions"),
            config.get_or("mean_dimension_n", 4),
            config.get_or("mean_dimension_d", 1),
        ))
        .map(move |(height, width)| {
            let m1 = m1s.next().unwrap();
            let m2 = m2s.next().unwrap();
            let two_m1 = &m1 << 1u32;
            let n = usize::exact_from(height * width);
            let a = IntegerMatrix::from_owned_elements(
                height,
                width,
                (&mut xs)
                    .take(n)
                    .map(|x| Integer::from(x % &two_m1) - Integer::from(&m1))
                    .collect(),
            );
            let b = UnsignedMatrix::from_owned_elements(
                height,
                width,
                (&mut ys).take(n).map(|y| y % m2).collect(),
            );
            (a, m1, b, m2)
        }),
    )
}

// -- (Vec<PrimitiveUnsigned>, PrimitiveUnsigned) --

// vars 1 through 3 are in malachite-base

pub fn special_random_unsigned_vec_unsigned_pair_gen_var_4<
    T: PrimitiveUnsigned + SaturatingFrom<U>,
    U: PrimitiveUnsigned,
>(
    config: &GenConfig,
) -> It<(Vec<T>, T)> {
    Box::new(random_pairs(
        EXAMPLE_SEED,
        &|seed| {
            striped_random_unsigned_vecs_min_length(
                seed,
                2,
                config.get_or("mean_stripe_n", 32),
                config.get_or("mean_stripe_d", 1),
                config.get_or("mean_length_n", 6),
                config.get_or("mean_length_d", 1),
            )
        },
        &|seed| {
            striped_random_unsigned_inclusive_range(
                seed,
                T::TWO,
                T::saturating_from(U::MAX),
                config.get_or("mean_stripe_n", T::WIDTH >> 1),
                config.get_or("mean_stripe_d", 1),
            )
        },
    ))
}

// vars 5 through 17 are in malachite-base.

pub fn special_random_unsigned_vec_unsigned_pair_gen_var_18(
    config: &GenConfig,
) -> It<(Vec<Limb>, u64)> {
    Box::new(
        special_random_unsigned_vec_unsigned_pair_gen_var_17(config).filter(|(xs, index)| {
            let mut mut_xs = xs.clone();
            limbs_vec_clear_bit_neg(&mut mut_xs, *index);
            mut_xs.len() == xs.len()
        }),
    )
}

// vars 19 through 25 are in malachite-base.

pub fn special_random_unsigned_vec_unsigned_pair_gen_var_26(
    config: &GenConfig,
) -> It<(Vec<Limb>, Limb)> {
    Box::new(
        random_pairs(
            EXAMPLE_SEED,
            &|seed| {
                striped_random_unsigned_vecs_min_length(
                    seed,
                    1,
                    config.get_or("mean_stripe_n", Limb::WIDTH << 1),
                    config.get_or("mean_stripe_d", 1),
                    config.get_or("mean_length_n", 4),
                    config.get_or("mean_length_d", 1),
                )
            },
            &|seed| {
                striped_random_positive_unsigneds(
                    seed,
                    config.get_or("mean_stripe_n", Limb::WIDTH >> 1),
                    config.get_or("mean_stripe_d", 1),
                )
            },
        )
        .map(|(mut xs, y)| {
            limbs_vec_mul_limb_in_place(&mut xs, y);
            (xs, y)
        }),
    )
}

pub fn special_random_unsigned_vec_unsigned_pair_gen_var_27(
    config: &GenConfig,
) -> It<(Vec<Limb>, u64)> {
    Box::new(
        random_pairs(
            EXAMPLE_SEED,
            &|seed| {
                striped_random_unsigned_vecs_min_length::<Limb>(
                    seed,
                    1,
                    config.get_or("mean_stripe_n", Limb::WIDTH << 1),
                    config.get_or("mean_stripe_d", 1),
                    config.get_or("mean_length_n", 4),
                    config.get_or("mean_length_d", 1),
                )
            },
            &|seed| {
                geometric_random_unsigneds(
                    seed,
                    config.get_or("mean_small_unsigned_n", 4),
                    config.get_or("mean_small_unsigned_d", 1),
                )
            },
        )
        .filter_map(|(mut xs, mut pow)| {
            let xs_last = xs.last_mut().unwrap();
            *xs_last = xs_last.checked_add(1)?;
            pow += limbs_significant_bits_helper(&xs);
            Some((xs, pow))
        }),
    )
}

// vars 28 through 34 are in malachite-base.

pub fn special_random_unsigned_vec_unsigned_pair_gen_var_35(
    config: &GenConfig,
) -> It<(Vec<Limb>, Limb)> {
    Box::new(
        random_pairs(
            EXAMPLE_SEED,
            &|seed| {
                striped_random_unsigned_vecs_min_length::<Limb>(
                    seed,
                    1,
                    config.get_or("mean_stripe_n", Limb::WIDTH << 1),
                    config.get_or("mean_stripe_d", 1),
                    config.get_or("mean_length_n", 4),
                    config.get_or("mean_length_d", 1),
                )
                .map(|mut xs| {
                    xs[0] |= 1;
                    xs
                })
            },
            &|seed| {
                striped_random_unsigneds::<Limb>(
                    seed,
                    config.get_or("mean_stripe_n", Limb::WIDTH >> 1),
                    config.get_or("mean_stripe_d", 1),
                )
                .map(|k| k | 1)
            },
        )
        .filter(|(_, k)| *k != 1 && *k != Limb::MAX),
    )
}

// -- (Vec<PrimitiveUnsigned>, PrimitiveUnsigned, PrimitiveUnsigned) --

// vars 1 through 5 are in malachite-base

pub fn special_random_unsigned_vec_unsigned_unsigned_triple_gen_var_6(
    config: &GenConfig,
) -> It<(Vec<Limb>, Limb, Limb)> {
    Box::new(
        random_triples_xyy(
            EXAMPLE_SEED,
            &|seed| {
                striped_random_unsigned_vecs_min_length(
                    seed,
                    2,
                    config.get_or("mean_stripe_n", Limb::WIDTH << 1),
                    config.get_or("mean_stripe_d", 1),
                    config.get_or("mean_length_n", 4),
                    config.get_or("mean_length_d", 1),
                )
                .filter(|xs| *xs.last().unwrap() != 0)
            },
            &|seed| {
                striped_random_positive_unsigneds(
                    seed,
                    config.get_or("mean_stripe_n", Limb::WIDTH >> 1),
                    config.get_or("mean_stripe_d", 1),
                )
            },
        )
        .filter(|(m, x, y)| {
            !Integer::from(Natural::from(*x)).eq_mod(-Natural::from(*y), Natural::from_limbs_asc(m))
        }),
    )
}

// vars 7 through 8 are in malachite-base.

pub fn special_random_unsigned_vec_unsigned_unsigned_triple_gen_var_9(
    config: &GenConfig,
) -> It<(Vec<Limb>, Limb, Limb)> {
    Box::new(random_triples(
        EXAMPLE_SEED,
        &|seed| {
            striped_random_unsigned_vecs(
                seed,
                config.get_or("mean_stripe_n", Limb::WIDTH << 1),
                config.get_or("mean_stripe_d", 1),
                config.get_or("mean_length_n", 4),
                config.get_or("mean_length_d", 1),
            )
        },
        &|seed| random_values_from_vec(seed, factors_of_limb_max()),
        &|seed| {
            striped_random_unsigneds(
                seed,
                config.get_or("mean_stripe_n", Limb::WIDTH >> 1),
                config.get_or("mean_stripe_d", 1),
            )
        },
    ))
}

// var 10 is in malachite-base.

pub fn special_random_unsigned_vec_unsigned_unsigned_triple_gen_var_11(
    config: &GenConfig,
) -> It<(Vec<Limb>, Limb, Limb)> {
    Box::new(
        random_triples(
            EXAMPLE_SEED,
            &|seed| {
                striped_random_unsigned_vecs_min_length(
                    seed,
                    2,
                    config.get_or("mean_stripe_n", Limb::WIDTH << 1),
                    config.get_or("mean_stripe_d", 1),
                    config.get_or("mean_length_n", 4),
                    config.get_or("mean_length_d", 1),
                )
                .filter(|xs| *xs.last().unwrap() != 0)
            },
            &|seed| {
                striped_random_unsigneds(
                    seed,
                    config.get_or("mean_stripe_n", Limb::WIDTH >> 1),
                    config.get_or("mean_stripe_d", 1),
                )
            },
            &|seed| {
                striped_random_positive_unsigneds(
                    seed,
                    config.get_or("mean_stripe_n", Limb::WIDTH >> 1),
                    config.get_or("mean_stripe_d", 1),
                )
            },
        )
        .map(map_helper_3),
    )
}

pub fn special_random_unsigned_vec_unsigned_unsigned_triple_gen_var_12(
    config: &GenConfig,
) -> It<(Vec<Limb>, Limb, Limb)> {
    Box::new(
        random_triples(
            EXAMPLE_SEED,
            &|seed| {
                striped_random_unsigned_vecs_min_length(
                    seed,
                    2,
                    config.get_or("mean_stripe_n", Limb::WIDTH << 1),
                    config.get_or("mean_stripe_d", 1),
                    config.get_or("mean_length_n", 4),
                    config.get_or("mean_length_d", 1),
                )
                .filter(|xs| *xs.last().unwrap() != 0)
            },
            &|seed| {
                striped_random_positive_unsigneds(
                    seed,
                    config.get_or("mean_stripe_n", Limb::WIDTH >> 1),
                    config.get_or("mean_stripe_d", 1),
                )
            },
            &|seed| {
                striped_random_positive_unsigneds(
                    seed,
                    config.get_or("mean_stripe_n", Limb::WIDTH >> 1),
                    config.get_or("mean_stripe_d", 1),
                )
            },
        )
        .filter(filter_helper_6),
    )
}

// var 13 is in malachite-base.

pub fn special_random_unsigned_vec_unsigned_unsigned_triple_gen_var_14<T: PrimitiveUnsigned>(
    config: &GenConfig,
) -> It<(Vec<Limb>, T, u64)> {
    Box::new(
        random_triples(
            EXAMPLE_SEED,
            &|seed| {
                striped_random_unsigned_vecs_min_length::<Limb>(
                    seed,
                    1,
                    config.get_or("mean_stripe_n", T::WIDTH << 1),
                    config.get_or("mean_stripe_d", 1),
                    config.get_or("mean_length_n", 4),
                    config.get_or("mean_length_d", 1),
                )
            },
            &|seed| {
                striped_random_unsigneds::<T>(
                    seed,
                    config.get_or("mean_stripe_n", T::WIDTH >> 1),
                    config.get_or("mean_stripe_d", 1),
                )
            },
            &|seed| {
                geometric_random_unsigneds(
                    seed,
                    config.get_or("small_unsigned_mean_n", 4),
                    config.get_or("small_unsigned_mean_d", 1),
                )
            },
        )
        .map(|(xs, y, mut pow)| {
            pow += max(limbs_significant_bits_helper(&xs), y.significant_bits());
            (xs, y, pow)
        }),
    )
}

pub fn special_random_unsigned_vec_unsigned_unsigned_triple_gen_var_15<T: PrimitiveUnsigned>(
    config: &GenConfig,
) -> It<(Vec<Limb>, T, u64)> {
    Box::new(
        random_triples(
            EXAMPLE_SEED,
            &|seed| {
                striped_random_unsigned_vecs_min_length::<Limb>(
                    seed,
                    1,
                    config.get_or("mean_stripe_n", T::WIDTH << 1),
                    config.get_or("mean_stripe_d", 1),
                    config.get_or("mean_length_n", 4),
                    config.get_or("mean_length_d", 1),
                )
            },
            &|seed| {
                striped_random_unsigneds::<T>(
                    seed,
                    config.get_or("mean_stripe_n", T::WIDTH >> 1),
                    config.get_or("mean_stripe_d", 1),
                )
            },
            &|seed| {
                geometric_random_unsigneds(
                    seed,
                    config.get_or("small_unsigned_mean_n", 4),
                    config.get_or("small_unsigned_mean_d", 1),
                )
            },
        )
        .map(|(xs, y, mut pow)| {
            pow += max(limbs_significant_bits_helper(&xs), y.significant_bits());
            (xs, y, pow)
        }),
    )
}

pub fn special_random_unsigned_vec_unsigned_unsigned_triple_gen_var_16<T: PrimitiveUnsigned>(
    config: &GenConfig,
) -> It<(Vec<Limb>, T, u64)> {
    Box::new(
        random_triples(
            EXAMPLE_SEED,
            &|seed| {
                striped_random_unsigned_vecs_min_length::<Limb>(
                    seed,
                    1,
                    config.get_or("mean_stripe_n", T::WIDTH << 1),
                    config.get_or("mean_stripe_d", 1),
                    config.get_or("mean_length_n", 4),
                    config.get_or("mean_length_d", 1),
                )
            },
            &|seed| {
                striped_random_unsigneds::<T>(
                    seed,
                    config.get_or("mean_stripe_n", T::WIDTH >> 1),
                    config.get_or("mean_stripe_d", 1),
                )
            },
            &|seed| {
                geometric_random_unsigneds(
                    seed,
                    config.get_or("small_unsigned_mean_n", 4),
                    config.get_or("small_unsigned_mean_d", 1),
                )
            },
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

// -- (Vec<PrimitiveUnsigned>, PrimitiveUnsigned, Vec<PrimitiveUnsigned>) --

struct DigitsSpecialRandomGenerator<T: PrimitiveUnsigned> {
    bases: RandomValuesFromVec<u64>,
    xss: StripedRandomUnsignedVecs<Limb, GeometricRandomNaturalValues<u64>>,
    bit_source: StripedBitSource,
    phantom: PhantomData<*const T>,
}

impl<T: PrimitiveUnsigned> Iterator for DigitsSpecialRandomGenerator<T> {
    type Item = (Vec<T>, u64, Vec<Limb>);

    fn next(&mut self) -> Option<(Vec<T>, u64, Vec<Limb>)> {
        let base = self.bases.next().unwrap();
        let xs = self.xss.next().unwrap();
        let out_len = usize::exact_from(limbs_digit_count(&xs, base));
        let out = get_striped_unsigned_vec(
            &mut self.bit_source,
            u64::exact_from(out_len) << T::LOG_WIDTH,
        );
        Some((out, base, xs))
    }
}

pub fn special_random_unsigned_vec_unsigned_unsigned_vec_triple_gen_var_1<T: PrimitiveUnsigned>(
    config: &GenConfig,
) -> It<(Vec<T>, u64, Vec<Limb>)> {
    Box::new(DigitsSpecialRandomGenerator {
        bases: random_values_from_vec(
            EXAMPLE_SEED.fork("bases"),
            (3u64..256).filter(|&b| !b.is_power_of_two()).collect(),
        ),
        xss: striped_random_unsigned_vecs(
            EXAMPLE_SEED.fork("xss"),
            config.get_or("mean_stripe_n", 32),
            config.get_or("mean_stripe_d", 1),
            config.get_or("mean_length_n", 4),
            config.get_or("mean_length_d", 1),
        ),
        bit_source: StripedBitSource::new(
            EXAMPLE_SEED.fork("bit_source"),
            config.get_or("mean_stripe_n", 32),
            config.get_or("mean_stripe_d", 1),
        ),
        phantom: PhantomData,
    })
}

pub fn special_random_unsigned_vec_unsigned_unsigned_vec_triple_gen_var_2(
    config: &GenConfig,
) -> It<(Vec<Limb>, Limb, Vec<Limb>)> {
    Box::new(
        permute_1_3_2(Box::new(random_triples_xxy(
            EXAMPLE_SEED,
            &|seed| {
                striped_random_unsigned_vecs_min_length(
                    seed,
                    2,
                    config.get_or("mean_stripe_n", Limb::WIDTH << 1),
                    config.get_or("mean_stripe_d", 1),
                    config.get_or("mean_length_n", 4),
                    config.get_or("mean_length_d", 1),
                )
                .filter(|xs| *xs.last().unwrap() != 0)
            },
            &|seed| {
                striped_random_positive_unsigneds(
                    seed,
                    config.get_or("mean_stripe_n", Limb::WIDTH >> 1),
                    config.get_or("mean_stripe_d", 1),
                )
            },
        )))
        .filter_map(filter_map_helper_1),
    )
}

pub fn special_random_unsigned_vec_unsigned_unsigned_vec_triple_gen_var_3(
    config: &GenConfig,
) -> It<(Vec<Limb>, Limb, Vec<Limb>)> {
    Box::new(
        permute_1_3_2(Box::new(random_triples_xxy(
            EXAMPLE_SEED,
            &|seed| {
                striped_random_unsigned_vecs_min_length(
                    seed,
                    2,
                    config.get_or("mean_stripe_n", Limb::WIDTH << 1),
                    config.get_or("mean_stripe_d", 1),
                    config.get_or("mean_length_n", 4),
                    config.get_or("mean_length_d", 1),
                )
                .filter(|xs| *xs.last().unwrap() != 0)
            },
            &|seed| {
                striped_random_positive_unsigneds(
                    seed,
                    config.get_or("mean_stripe_n", Limb::WIDTH >> 1),
                    config.get_or("mean_stripe_d", 1),
                )
            },
        )))
        .filter(filter_helper_1),
    )
}

pub fn special_random_unsigned_vec_unsigned_unsigned_vec_triple_gen_var_4(
    config: &GenConfig,
) -> It<(Vec<Limb>, Limb, Vec<Limb>)> {
    Box::new(
        permute_1_3_2(Box::new(random_triples_xxy(
            EXAMPLE_SEED,
            &|seed| {
                striped_random_unsigned_vecs_min_length(
                    seed,
                    2,
                    config.get_or("mean_stripe_n", Limb::WIDTH << 1),
                    config.get_or("mean_stripe_d", 1),
                    config.get_or("mean_length_n", 4),
                    config.get_or("mean_length_d", 1),
                )
                .filter(|xs| *xs.last().unwrap() != 0)
            },
            &|seed| {
                striped_random_positive_unsigneds(
                    seed,
                    config.get_or("mean_stripe_n", Limb::WIDTH >> 1),
                    config.get_or("mean_stripe_d", 1),
                )
            },
        )))
        .map(map_helper_1),
    )
}

pub fn special_random_unsigned_vec_unsigned_unsigned_vec_triple_gen_var_5(
    config: &GenConfig,
) -> It<(Vec<Limb>, Limb, Vec<Limb>)> {
    Box::new(
        permute_1_3_2(Box::new(random_triples_xxy(
            EXAMPLE_SEED,
            &|seed| {
                striped_random_unsigned_vecs_min_length(
                    seed,
                    2,
                    config.get_or("mean_stripe_n", Limb::WIDTH << 1),
                    config.get_or("mean_stripe_d", 1),
                    config.get_or("mean_length_n", 4),
                    config.get_or("mean_length_d", 1),
                )
                .filter(|xs| *xs.last().unwrap() != 0)
            },
            &|seed| {
                striped_random_positive_unsigneds(
                    seed,
                    config.get_or("mean_stripe_n", Limb::WIDTH >> 1),
                    config.get_or("mean_stripe_d", 1),
                )
            },
        )))
        .filter(filter_helper_4),
    )
}

// -- (Vec<PrimitiveUnsigned>, PrimitiveUnsigned, Vec<PrimitiveUnsigned>, PrimitiveUnsigned) --

struct BasecaseDigitsSpecialRandomGenerator<T: PrimitiveUnsigned> {
    bases: RandomValuesFromVec<u64>,
    xss: StripedRandomUnsignedVecs<Limb, RandomUnsignedRange<u64>>,
    excess_lens: RandomOptions<GeometricRandomNaturalValues<usize>>,
    excess_out_lens: GeometricRandomNaturalValues<usize>,
    bit_source: StripedBitSource,
    phantom: PhantomData<*const T>,
}

impl<T: PrimitiveUnsigned> Iterator for BasecaseDigitsSpecialRandomGenerator<T> {
    type Item = (Vec<T>, usize, Vec<Limb>, u64);

    fn next(&mut self) -> Option<(Vec<T>, usize, Vec<Limb>, u64)> {
        let base = self.bases.next().unwrap();
        let xs = self.xss.next().unwrap();
        let min_out_len = usize::exact_from(limbs_digit_count(&xs, base));
        let excess_out_len = self.excess_out_lens.next().unwrap();
        let (len, out_len) = if let Some(excess) = self.excess_lens.next().unwrap() {
            (min_out_len + excess, min_out_len + excess + excess_out_len)
        } else {
            (0, min_out_len + excess_out_len)
        };
        let out = get_striped_unsigned_vec(
            &mut self.bit_source,
            u64::exact_from(out_len) << T::LOG_WIDTH,
        );
        Some((out, len, xs, base))
    }
}

pub fn special_random_unsigned_vec_unsigned_unsigned_vec_unsigned_quadruple_gen_var_1<
    T: PrimitiveUnsigned,
>(
    config: &GenConfig,
) -> It<(Vec<T>, usize, Vec<Limb>, u64)> {
    Box::new(BasecaseDigitsSpecialRandomGenerator {
        bases: random_values_from_vec(
            EXAMPLE_SEED.fork("bases"),
            (3u64..256).filter(|&b| !b.is_power_of_two()).collect(),
        ),
        xss: striped_random_unsigned_vecs_length_range(
            EXAMPLE_SEED.fork("xss"),
            0,
            u64::exact_from(GET_STR_PRECOMPUTE_THRESHOLD),
            config.get_or("mean_stripe_n", 32),
            config.get_or("mean_stripe_d", 1),
        ),
        excess_lens: random_options(
            EXAMPLE_SEED.fork("excess_lens"),
            config.get_or("zero_len_prob_n", 1),
            config.get_or("zero_len_prob_d", 5),
            &|seed| {
                geometric_random_unsigneds(
                    seed,
                    config.get_or("mean_excess_len_n", 4),
                    config.get_or("mean_excess_len_d", 1),
                )
            },
        ),
        excess_out_lens: geometric_random_unsigneds(
            EXAMPLE_SEED.fork("excess_out_lens"),
            config.get_or("mean_excess_len_n", 4),
            config.get_or("mean_excess_len_d", 1),
        ),
        bit_source: StripedBitSource::new(
            EXAMPLE_SEED.fork("bit_source"),
            config.get_or("mean_stripe_n", 32),
            config.get_or("mean_stripe_d", 1),
        ),
        phantom: PhantomData,
    })
}

// -- (Vec<PrimitiveUnsigned>, Vec<PrimitiveUnsigned>) --

// vars 1 through 10 are in malachite-base.

pub fn special_random_unsigned_vec_pair_gen_var_11(
    config: &GenConfig,
) -> It<(Vec<Limb>, Vec<Limb>)> {
    Box::new(
        UnsignedVecPairLenGenerator2 {
            phantom: PhantomData,
            lengths: random_pairs_from_single(geometric_random_unsigned_inclusive_range(
                EXAMPLE_SEED.fork("lengths"),
                2,
                u64::MAX,
                config.get_or("mean_length_n", 4),
                config.get_or("mean_length_d", 1),
            ))
            .map(|(x, y)| if x >= y { (x, y) } else { (y, x) }),
            striped_bit_source: StripedBitSource::new(
                EXAMPLE_SEED.fork("striped_bit_source"),
                config.get_or("mean_stripe_n", Limb::WIDTH >> 1),
                config.get_or("mean_stripe_d", 1),
            ),
        }
        .filter(|(xs, ys)| gcd_input_filter(xs, ys)),
    )
}

// vars 12 through 13 are in malachite-base.

pub fn special_random_unsigned_vec_pair_gen_var_14(
    config: &GenConfig,
) -> It<(Vec<Limb>, Vec<Limb>)> {
    Box::new(
        UnsignedVecPairLenGenerator1 {
            phantom: PhantomData,
            lengths: random_pairs_from_single(geometric_random_positive_unsigneds(
                EXAMPLE_SEED.fork("lengths"),
                config.get_or("mean_length_n", 4),
                config.get_or("mean_length_d", 1),
            ))
            .map(|(x, y)| if x >= y { (x, y) } else { (y, x) }),
            striped_bit_source: StripedBitSource::new(
                EXAMPLE_SEED.fork("striped_bit_source"),
                config.get_or("mean_stripe_n", Limb::WIDTH >> 1),
                config.get_or("mean_stripe_d", 1),
            ),
        }
        .filter_map(|(out, mut xs)| {
            limbs_vec_mul_limb_in_place(&mut xs, 3);
            if out.len() >= xs.len() {
                Some((out, xs))
            } else {
                None
            }
        }),
    )
}

pub fn special_random_unsigned_vec_pair_gen_var_15(
    config: &GenConfig,
) -> It<(Vec<Limb>, Vec<Limb>)> {
    Box::new(
        random_pairs_from_single(striped_random_unsigned_vecs_min_length(
            EXAMPLE_SEED,
            2,
            config.get_or("mean_stripe_n", Limb::WIDTH << 1),
            config.get_or("mean_stripe_d", 1),
            config.get_or("mean_length_n", 4),
            config.get_or("mean_length_d", 1),
        ))
        .map(|(ns, mut ds)| {
            let d_last = ds.last_mut().unwrap();
            if *d_last == 0 {
                *d_last = 1;
            }
            let mut new_ns = limbs_mul(&ns, &ds);
            if *new_ns.last().unwrap() == 0 {
                new_ns.pop();
            }
            (new_ns, ds)
        }),
    )
}

// vars 16 through 17 are in malachite-base.

pub fn special_random_unsigned_vec_pair_gen_var_18(
    config: &GenConfig,
) -> It<(Vec<Limb>, Vec<Limb>)> {
    Box::new(
        random_pairs_from_single(
            striped_random_unsigned_vecs_min_length(
                EXAMPLE_SEED,
                1,
                config.get_or("mean_stripe_n", Limb::WIDTH << 1),
                config.get_or("mean_stripe_d", 1),
                config.get_or("mean_length_n", 4),
                config.get_or("mean_length_d", 1),
            )
            .filter_map(|mut xs| {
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

// vars 19 through 21 are in malachite-base.

pub fn special_random_unsigned_vec_pair_gen_var_22<T: PrimitiveUnsigned>(
    config: &GenConfig,
) -> It<(Vec<T>, Vec<T>)> {
    Box::new(UnsignedVecPairLenGenerator1 {
        phantom: PhantomData,
        lengths: random_pairs(
            EXAMPLE_SEED.fork("lengths"),
            &|seed| {
                geometric_random_unsigned_inclusive_range(
                    seed,
                    1,
                    u64::MAX,
                    config.get_or("mean_length_n", 4),
                    config.get_or("mean_length_d", 1),
                )
            },
            &|seed| {
                geometric_random_unsigned_inclusive_range(
                    seed,
                    1,
                    u64::exact_from(SQRLO_DC_THRESHOLD_LIMIT),
                    config.get_or("mean_length_n", 4),
                    config.get_or("mean_length_d", 1),
                )
            },
        )
        .filter(|(x, y)| x >= y),
        striped_bit_source: StripedBitSource::new(
            EXAMPLE_SEED.fork("striped_bit_source"),
            config.get_or("mean_stripe_n", T::WIDTH >> 1),
            config.get_or("mean_stripe_d", 1),
        ),
    })
}

fn special_random_square_helper<T: PrimitiveUnsigned, F: Fn(usize) -> bool>(
    config: &GenConfig,
    valid: &'static F,
    min_x: u64,
) -> It<(Vec<T>, Vec<T>)> {
    Box::new(UnsignedVecPairLenGenerator1 {
        phantom: PhantomData,
        lengths: random_pairs_from_single(geometric_random_unsigneds::<u64>(
            EXAMPLE_SEED.fork("lengths"),
            config.get_or("mean_length_n", 4),
            config.get_or("mean_length_d", 1),
        ))
        .filter_map(move |(o, x)| {
            let x = x.checked_add(min_x)?;
            let ux = usize::exact_from(x);
            if valid(ux) {
                let o = x.arithmetic_checked_shl(1u64)?.checked_add(o)?;
                Some((o, x))
            } else {
                None
            }
        }),
        striped_bit_source: StripedBitSource::new(
            EXAMPLE_SEED.fork("striped_bit_source"),
            config.get_or("mean_stripe_n", T::WIDTH >> 1),
            config.get_or("mean_stripe_d", 1),
        ),
    })
}

pub fn special_random_unsigned_vec_pair_gen_var_23<T: PrimitiveUnsigned>(
    config: &GenConfig,
) -> It<(Vec<T>, Vec<T>)> {
    special_random_square_helper(config, &|x| x <= SQR_TOOM2_THRESHOLD, 1)
}

pub fn special_random_unsigned_vec_pair_gen_var_24<T: PrimitiveUnsigned>(
    config: &GenConfig,
) -> It<(Vec<T>, Vec<T>)> {
    special_random_square_helper(config, &|_| true, 2)
}

pub fn special_random_unsigned_vec_pair_gen_var_25<T: PrimitiveUnsigned>(
    config: &GenConfig,
) -> It<(Vec<T>, Vec<T>)> {
    special_random_square_helper(config, &limbs_square_to_out_toom_3_input_size_valid, 3)
}

pub fn special_random_unsigned_vec_pair_gen_var_26<T: PrimitiveUnsigned>(
    config: &GenConfig,
) -> It<(Vec<T>, Vec<T>)> {
    special_random_square_helper(config, &limbs_square_to_out_toom_4_input_size_valid, 4)
}

pub fn special_random_unsigned_vec_pair_gen_var_27<T: PrimitiveUnsigned>(
    config: &GenConfig,
) -> It<(Vec<T>, Vec<T>)> {
    special_random_square_helper(config, &|x| x == 7 || x == 8 || x > 9, 7)
}

pub fn special_random_unsigned_vec_pair_gen_var_28<T: PrimitiveUnsigned>(
    config: &GenConfig,
) -> It<(Vec<T>, Vec<T>)> {
    special_random_square_helper(config, &limbs_square_to_out_toom_6_input_size_valid, 18)
}

pub fn special_random_unsigned_vec_pair_gen_var_29<T: PrimitiveUnsigned>(
    config: &GenConfig,
) -> It<(Vec<T>, Vec<T>)> {
    special_random_square_helper(config, &limbs_square_to_out_toom_8_input_size_valid, 40)
}

// vars 32 to 33 are in malachite-base.

// -- (Vec<PrimitiveUnsigned>, Vec<PrimitiveUnsigned>, PrimitiveUnsigned) --

// var 1 is in malachite-base

struct BasecaseDigitsSpecialRandomGenerator1<T: PrimitiveUnsigned, U: PrimitiveUnsigned> {
    bases: RandomValuesFromVec<u64>,
    digit_counts: GeometricRandomNaturalValues<usize>,
    base_to_digits: HashMap<u64, RandomUnsignedsLessThan<T>>,
    excess_limb_counts: GeometricRandomNaturalValues<u64>,
    bit_source: StripedBitSource,
    phantom: PhantomData<*const U>,
}

impl<T: PrimitiveUnsigned, U: PrimitiveUnsigned> Iterator
    for BasecaseDigitsSpecialRandomGenerator1<T, U>
{
    type Item = (Vec<U>, Vec<T>, u64);

    fn next(&mut self) -> Option<(Vec<U>, Vec<T>, u64)> {
        let base = self.bases.next().unwrap();
        let digit_count = self.digit_counts.next().unwrap();
        let ds = self.base_to_digits.entry(base).or_insert_with(move || {
            random_unsigneds_less_than(EXAMPLE_SEED.fork(&base.to_string()), T::wrapping_from(base))
        });
        let digits = ds.take(digit_count).collect();
        let min_limb_count = limbs_per_digit_in_base(digit_count, base);
        let out = get_striped_unsigned_vec(
            &mut self.bit_source,
            (min_limb_count + self.excess_limb_counts.next().unwrap()) << U::LOG_WIDTH,
        );
        Some((out, digits, base))
    }
}

pub fn special_random_unsigned_vec_unsigned_vec_unsigned_triple_gen_var_2<
    T: PrimitiveUnsigned,
    U: PrimitiveUnsigned,
>(
    config: &GenConfig,
) -> It<(Vec<U>, Vec<T>, u64)> {
    Box::new(BasecaseDigitsSpecialRandomGenerator1 {
        bases: random_values_from_vec(
            EXAMPLE_SEED.fork("bases"),
            (3u64..256).filter(|&b| !b.is_power_of_two()).collect(),
        ),
        digit_counts: geometric_random_positive_unsigneds(
            EXAMPLE_SEED.fork("digit_counts"),
            config.get_or("mean_digit_count_n", 4),
            config.get_or("mean_digit_count_d", 1),
        ),
        excess_limb_counts: geometric_random_unsigneds(
            EXAMPLE_SEED.fork("excess_limb_count"),
            config.get_or("mean_excess_limb_count_n", 4),
            config.get_or("mean_excess_limb_count_d", 1),
        ),
        bit_source: StripedBitSource::new(
            EXAMPLE_SEED.fork("bit_source"),
            config.get_or("mean_stripe_n", 32),
            config.get_or("mean_stripe_d", 1),
        ),
        base_to_digits: HashMap::new(),
        phantom: PhantomData,
    })
}

struct BasecaseDigitsSpecialRandomGenerator2<T: PrimitiveUnsigned, U: PrimitiveUnsigned> {
    bases: RandomValuesFromVec<u64>,
    digit_counts: GeometricRandomNaturalValues<usize>,
    base_to_digits: HashMap<u64, StripedRandomUnsignedBitChunks<T>>,
    excess_limb_counts: GeometricRandomNaturalValues<u64>,
    bit_source: StripedBitSource,
    mean_stripe_n: u64,
    mean_stripe_d: u64,
    phantom: PhantomData<*const U>,
}

impl<T: PrimitiveUnsigned, U: PrimitiveUnsigned> Iterator
    for BasecaseDigitsSpecialRandomGenerator2<T, U>
{
    type Item = (Vec<U>, Vec<T>, u64);

    fn next(&mut self) -> Option<(Vec<U>, Vec<T>, u64)> {
        let base = self.bases.next().unwrap();
        let digit_count = self.digit_counts.next().unwrap();
        let mean_stripe_n = self.mean_stripe_n;
        let mean_stripe_d = self.mean_stripe_d;
        let ds = self.base_to_digits.entry(base).or_insert_with(move || {
            striped_random_unsigneds(
                EXAMPLE_SEED.fork(&base.to_string()),
                mean_stripe_n,
                mean_stripe_d,
            )
        });
        let digits = ds.take(digit_count).collect();
        let min_limb_count = limbs_per_digit_in_base(digit_count, base);
        let out = get_striped_unsigned_vec(
            &mut self.bit_source,
            (min_limb_count + self.excess_limb_counts.next().unwrap()) << U::LOG_WIDTH,
        );
        Some((out, digits, base))
    }
}

pub fn special_random_unsigned_vec_unsigned_vec_unsigned_triple_gen_var_3<
    T: PrimitiveUnsigned,
    U: PrimitiveUnsigned,
>(
    config: &GenConfig,
) -> It<(Vec<U>, Vec<T>, u64)> {
    Box::new(BasecaseDigitsSpecialRandomGenerator2 {
        bases: random_values_from_vec(
            EXAMPLE_SEED.fork("bases"),
            (3u64..256).filter(|&b| !b.is_power_of_two()).collect(),
        ),
        digit_counts: geometric_random_positive_unsigneds(
            EXAMPLE_SEED.fork("digit_counts"),
            config.get_or("mean_digit_count_n", 4),
            config.get_or("mean_digit_count_d", 1),
        ),
        excess_limb_counts: geometric_random_unsigneds(
            EXAMPLE_SEED.fork("excess_limb_count"),
            config.get_or("mean_excess_limb_count_n", 4),
            config.get_or("mean_excess_limb_count_d", 1),
        ),
        bit_source: StripedBitSource::new(
            EXAMPLE_SEED.fork("bit_source"),
            config.get_or("mean_stripe_n", 32),
            config.get_or("mean_stripe_d", 1),
        ),
        base_to_digits: HashMap::new(),
        mean_stripe_n: config.get_or("mean_stripe_n", 32),
        mean_stripe_d: config.get_or("mean_stripe_d", 1),
        phantom: PhantomData,
    })
}

// vars 4 through 6 are in malachite-base.

pub fn special_random_unsigned_vec_unsigned_vec_unsigned_triple_gen_var_7(
    config: &GenConfig,
) -> It<(Vec<Limb>, Vec<Limb>, Limb)> {
    Box::new(
        random_triples_xxy(
            EXAMPLE_SEED,
            &|seed| {
                striped_random_unsigned_vecs_min_length(
                    seed,
                    2,
                    config.get_or("mean_stripe_n", Limb::WIDTH << 1),
                    config.get_or("mean_stripe_d", 1),
                    config.get_or("mean_length_n", 4),
                    config.get_or("mean_length_d", 1),
                )
                .filter(|xs| *xs.last().unwrap() != 0)
            },
            &|seed| {
                striped_random_positive_unsigneds(
                    seed,
                    config.get_or("mean_stripe_n", Limb::WIDTH >> 1),
                    config.get_or("mean_stripe_d", 1),
                )
            },
        )
        .filter_map(filter_map_helper_2),
    )
}

pub fn special_random_unsigned_vec_unsigned_vec_unsigned_triple_gen_var_8(
    config: &GenConfig,
) -> It<(Vec<Limb>, Vec<Limb>, Limb)> {
    Box::new(
        random_triples_xxy(
            EXAMPLE_SEED,
            &|seed| {
                striped_random_unsigned_vecs_min_length(
                    seed,
                    2,
                    config.get_or("mean_stripe_n", Limb::WIDTH << 1),
                    config.get_or("mean_stripe_d", 1),
                    config.get_or("mean_length_n", 4),
                    config.get_or("mean_length_d", 1),
                )
                .filter(|xs| *xs.last().unwrap() != 0)
            },
            &|seed| {
                striped_random_positive_unsigneds(
                    seed,
                    config.get_or("mean_stripe_n", Limb::WIDTH >> 1),
                    config.get_or("mean_stripe_d", 1),
                )
            },
        )
        .filter(filter_helper_2),
    )
}

// vars 9 through 13 are in malachite-base.

pub fn special_random_unsigned_vec_unsigned_vec_unsigned_triple_gen_var_14(
    config: &GenConfig,
) -> It<(Vec<Limb>, Vec<Limb>, Limb)> {
    Box::new(
        random_pairs(
            EXAMPLE_SEED,
            &|seed| UnsignedVecPairLenGenerator1 {
                phantom: PhantomData,
                lengths: random_pairs_from_single(geometric_random_unsigned_inclusive_range(
                    seed.fork("lengths"),
                    2,
                    u64::MAX,
                    config.get_or("mean_length_n", 4),
                    config.get_or("mean_length_d", 1),
                ))
                .map(|(x, y)| if x >= y { (x, y) } else { (y, x) }),
                striped_bit_source: StripedBitSource::new(
                    seed.fork("striped_bit_source"),
                    config.get_or("mean_stripe_n", Limb::WIDTH >> 1),
                    config.get_or("mean_stripe_d", 1),
                ),
            },
            &|seed| {
                striped_random_positive_unsigneds(
                    seed,
                    config.get_or("mean_stripe_n", Limb::WIDTH >> 1),
                    config.get_or("mean_stripe_d", 1),
                )
            },
        )
        .filter_map(|((out, mut xs), y)| {
            limbs_vec_mul_limb_in_place(&mut xs, y);
            if out.len() >= xs.len() {
                Some((out, xs, y))
            } else {
                None
            }
        }),
    )
}

pub fn special_random_unsigned_vec_unsigned_unsigned_vec_triple_gen_var_15(
    config: &GenConfig,
) -> It<(Vec<Limb>, Vec<Limb>, Limb)> {
    Box::new(
        random_triples_xxy(
            EXAMPLE_SEED,
            &|seed| {
                striped_random_unsigned_vecs_min_length(
                    seed,
                    2,
                    config.get_or("mean_stripe_n", Limb::WIDTH << 1),
                    config.get_or("mean_stripe_d", 1),
                    config.get_or("mean_length_n", 4),
                    config.get_or("mean_length_d", 1),
                )
                .filter(|xs| *xs.last().unwrap() != 0)
            },
            &|seed| {
                striped_random_positive_unsigneds(
                    seed,
                    config.get_or("mean_stripe_n", Limb::WIDTH >> 1),
                    config.get_or("mean_stripe_d", 1),
                )
            },
        )
        .map(map_helper_2),
    )
}

pub fn special_random_unsigned_vec_unsigned_unsigned_vec_triple_gen_var_16(
    config: &GenConfig,
) -> It<(Vec<Limb>, Vec<Limb>, Limb)> {
    Box::new(
        random_triples_xxy(
            EXAMPLE_SEED,
            &|seed| {
                striped_random_unsigned_vecs_min_length(
                    seed,
                    2,
                    config.get_or("mean_stripe_n", Limb::WIDTH << 1),
                    config.get_or("mean_stripe_d", 1),
                    config.get_or("mean_length_n", 4),
                    config.get_or("mean_length_d", 1),
                )
                .filter(|xs| *xs.last().unwrap() != 0)
            },
            &|seed| {
                striped_random_positive_unsigneds(
                    seed,
                    config.get_or("mean_stripe_n", Limb::WIDTH >> 1),
                    config.get_or("mean_stripe_d", 1),
                )
            },
        )
        .filter(filter_helper_5),
    )
}

pub fn special_random_unsigned_vec_unsigned_unsigned_vec_triple_gen_var_17(
    config: &GenConfig,
) -> It<(Vec<Limb>, Vec<Limb>, Limb)> {
    Box::new(
        random_pairs(
            EXAMPLE_SEED,
            &|seed| UnsignedVecPairLenGenerator1 {
                phantom: PhantomData,
                lengths: random_pairs_from_single(geometric_random_unsigneds::<u64>(
                    seed.fork("lengths"),
                    config.get_or("mean_length_n", 4),
                    config.get_or("mean_length_d", 1),
                ))
                .filter_map(|(mut n_len, mut d_init_len)| {
                    n_len = n_len.checked_add(3)?;
                    d_init_len = d_init_len.checked_add(2)?;
                    if n_len > d_init_len {
                        Some((n_len, d_init_len))
                    } else {
                        None
                    }
                }),
                striped_bit_source: StripedBitSource::new(
                    seed.fork("striped_bit_source"),
                    config.get_or("mean_stripe_n", Limb::WIDTH >> 1),
                    config.get_or("mean_stripe_d", 1),
                ),
            },
            &|seed| {
                striped_random_unsigned_inclusive_range(
                    seed,
                    Limb::power_of_2(Limb::WIDTH - 1),
                    Limb::MAX,
                    config.get_or("mean_stripe_n", 32),
                    config.get_or("mean_stripe_d", 1),
                )
            },
        )
        .map(|((n, mut d_init), d_last)| {
            d_init.push(d_last);
            let inverse =
                limbs_two_limb_inverse_helper(d_init[d_init.len() - 1], d_init[d_init.len() - 2]);
            (n, d_init, inverse)
        }),
    )
}

pub fn special_random_unsigned_vec_unsigned_unsigned_triple_gen_var_18(
    config: &GenConfig,
) -> It<(Vec<Limb>, Vec<Limb>, u64)> {
    Box::new(
        random_triples_xxy(
            EXAMPLE_SEED,
            &|seed| {
                striped_random_unsigned_vecs::<Limb>(
                    seed,
                    config.get_or("mean_stripe_n", Limb::WIDTH << 1),
                    config.get_or("mean_stripe_d", 1),
                    config.get_or("mean_length_n", 4),
                    config.get_or("mean_length_d", 1),
                )
            },
            &|seed| {
                geometric_random_unsigneds(
                    seed,
                    config.get_or("small_unsigned_mean_n", 4),
                    config.get_or("small_unsigned_mean_d", 1),
                )
            },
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

pub fn special_random_unsigned_vec_unsigned_unsigned_triple_gen_var_19(
    config: &GenConfig,
) -> It<(Vec<Limb>, Vec<Limb>, u64)> {
    Box::new(
        random_pairs(
            EXAMPLE_SEED,
            &|seed| UnsignedVecPairLenGenerator1 {
                phantom: PhantomData,
                lengths: random_pairs_from_single(geometric_random_unsigneds(
                    seed.fork("lengths"),
                    config.get_or("mean_length_n", 4),
                    config.get_or("mean_length_d", 1),
                ))
                .map(|(x, y)| if x >= y { (x, y) } else { (y, x) }),
                striped_bit_source: StripedBitSource::new(
                    seed.fork("striped_bit_source"),
                    config.get_or("mean_stripe_n", Limb::WIDTH >> 1),
                    config.get_or("mean_stripe_d", 1),
                ),
            },
            &|seed| {
                geometric_random_unsigneds(
                    seed,
                    config.get_or("small_unsigned_mean_n", 4),
                    config.get_or("small_unsigned_mean_d", 1),
                )
            },
        )
        .map(|((xs, ys), mut pow)| {
            pow += max(
                limbs_significant_bits_helper(&xs),
                limbs_significant_bits_helper(&ys),
            );
            (xs, ys, pow)
        }),
    )
}

pub fn special_random_unsigned_vec_unsigned_unsigned_triple_gen_var_20(
    config: &GenConfig,
) -> It<(Vec<Limb>, Vec<Limb>, u64)> {
    Box::new(
        random_triples_xxy(
            EXAMPLE_SEED,
            &|seed| {
                striped_random_unsigned_vecs_min_length::<Limb>(
                    seed,
                    1,
                    config.get_or("mean_stripe_n", Limb::WIDTH << 1),
                    config.get_or("mean_stripe_d", 1),
                    config.get_or("mean_length_n", 4),
                    config.get_or("mean_length_d", 1),
                )
                .filter_map(|mut xs| {
                    let last_x = xs.last_mut().unwrap();
                    *last_x = last_x.checked_add(1)?;
                    Some(xs)
                })
            },
            &|seed| {
                geometric_random_unsigneds(
                    seed,
                    config.get_or("small_unsigned_mean_n", 4),
                    config.get_or("small_unsigned_mean_d", 1),
                )
            },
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

pub fn special_random_unsigned_vec_unsigned_unsigned_triple_gen_var_21(
    config: &GenConfig,
) -> It<(Vec<Limb>, Vec<Limb>, u64)> {
    Box::new(
        random_triples_xxy(
            EXAMPLE_SEED,
            &|seed| {
                striped_random_unsigned_vecs_min_length::<Limb>(
                    seed,
                    1,
                    config.get_or("mean_stripe_n", Limb::WIDTH << 1),
                    config.get_or("mean_stripe_d", 1),
                    config.get_or("mean_length_n", 4),
                    config.get_or("mean_length_d", 1),
                )
            },
            &|seed| {
                geometric_random_unsigneds(
                    seed,
                    config.get_or("small_unsigned_mean_n", 4),
                    config.get_or("small_unsigned_mean_d", 1),
                )
            },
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
        }),
    )
}

// var 22 is in malachite-base.

// -- (Vec<PrimitiveUnsigned>, Vec<PrimitiveUnsigned>, Vec<PrimitiveUnsigned>) --

// vars 1 through 3 are in malachite-base

fn special_random_mul_helper<T: PrimitiveUnsigned, F: Fn(usize, usize) -> bool>(
    config: &GenConfig,
    valid: &'static F,
    min_x: u64,
    min_y: u64,
) -> It<(Vec<T>, Vec<T>, Vec<T>)> {
    Box::new(UnsignedVecTripleLenGenerator1 {
        phantom: PhantomData,
        lengths: random_triples_from_single(geometric_random_unsigneds::<u64>(
            EXAMPLE_SEED.fork("lengths"),
            config.get_or("mean_length_n", 4),
            config.get_or("mean_length_d", 1),
        ))
        .filter_map(move |(o, x, y)| {
            let x = x.checked_add(min_x)?;
            let y = y.checked_add(min_y)?;
            if valid(usize::exact_from(x), usize::exact_from(y)) {
                let o = x.checked_add(y)?.checked_add(o)?;
                Some((o, x, y))
            } else {
                None
            }
        }),
        striped_bit_source: StripedBitSource::new(
            EXAMPLE_SEED.fork("striped_bit_source"),
            config.get_or("mean_stripe_n", T::WIDTH >> 1),
            config.get_or("mean_stripe_d", 1),
        ),
    })
}

pub fn special_random_unsigned_vec_triple_gen_var_4<T: PrimitiveUnsigned>(
    config: &GenConfig,
) -> It<(Vec<T>, Vec<T>, Vec<T>)> {
    special_random_mul_helper(
        config,
        &limbs_mul_greater_to_out_toom_22_input_sizes_valid,
        2,
        2,
    )
}

pub fn special_random_unsigned_vec_triple_gen_var_5<T: PrimitiveUnsigned>(
    config: &GenConfig,
) -> It<(Vec<T>, Vec<T>, Vec<T>)> {
    special_random_mul_helper(
        config,
        &limbs_mul_greater_to_out_toom_32_input_sizes_valid,
        6,
        4,
    )
}

pub fn special_random_unsigned_vec_triple_gen_var_6<T: PrimitiveUnsigned>(
    config: &GenConfig,
) -> It<(Vec<T>, Vec<T>, Vec<T>)> {
    special_random_mul_helper(
        config,
        &limbs_mul_greater_to_out_toom_33_input_sizes_valid,
        3,
        3,
    )
}

pub fn special_random_unsigned_vec_triple_gen_var_7<T: PrimitiveUnsigned>(
    config: &GenConfig,
) -> It<(Vec<T>, Vec<T>, Vec<T>)> {
    special_random_mul_helper(
        config,
        &limbs_mul_greater_to_out_toom_42_input_sizes_valid,
        4,
        2,
    )
}

pub fn special_random_unsigned_vec_triple_gen_var_8<T: PrimitiveUnsigned>(
    config: &GenConfig,
) -> It<(Vec<T>, Vec<T>, Vec<T>)> {
    special_random_mul_helper(
        config,
        &limbs_mul_greater_to_out_toom_43_input_sizes_valid,
        11,
        8,
    )
}

pub fn special_random_unsigned_vec_triple_gen_var_9<T: PrimitiveUnsigned>(
    config: &GenConfig,
) -> It<(Vec<T>, Vec<T>, Vec<T>)> {
    special_random_mul_helper(
        config,
        &limbs_mul_greater_to_out_toom_44_input_sizes_valid,
        4,
        4,
    )
}

pub fn special_random_unsigned_vec_triple_gen_var_10<T: PrimitiveUnsigned>(
    config: &GenConfig,
) -> It<(Vec<T>, Vec<T>, Vec<T>)> {
    special_random_mul_helper(
        config,
        &limbs_mul_greater_to_out_toom_52_input_sizes_valid,
        14,
        5,
    )
}

pub fn special_random_unsigned_vec_triple_gen_var_11<T: PrimitiveUnsigned>(
    config: &GenConfig,
) -> It<(Vec<T>, Vec<T>, Vec<T>)> {
    special_random_mul_helper(
        config,
        &limbs_mul_greater_to_out_toom_53_input_sizes_valid,
        5,
        3,
    )
}

pub fn special_random_unsigned_vec_triple_gen_var_12<T: PrimitiveUnsigned>(
    config: &GenConfig,
) -> It<(Vec<T>, Vec<T>, Vec<T>)> {
    special_random_mul_helper(
        config,
        &limbs_mul_greater_to_out_toom_54_input_sizes_valid,
        14,
        11,
    )
}

pub fn special_random_unsigned_vec_triple_gen_var_13<T: PrimitiveUnsigned>(
    config: &GenConfig,
) -> It<(Vec<T>, Vec<T>, Vec<T>)> {
    special_random_mul_helper(
        config,
        &limbs_mul_greater_to_out_toom_62_input_sizes_valid,
        6,
        2,
    )
}

pub fn special_random_unsigned_vec_triple_gen_var_14<T: PrimitiveUnsigned>(
    config: &GenConfig,
) -> It<(Vec<T>, Vec<T>, Vec<T>)> {
    special_random_mul_helper(
        config,
        &limbs_mul_greater_to_out_toom_63_input_sizes_valid,
        17,
        9,
    )
}

pub fn special_random_unsigned_vec_triple_gen_var_15<T: PrimitiveUnsigned>(
    config: &GenConfig,
) -> It<(Vec<T>, Vec<T>, Vec<T>)> {
    special_random_mul_helper(
        config,
        &limbs_mul_greater_to_out_toom_6h_input_sizes_valid,
        42,
        42,
    )
}

pub fn special_random_unsigned_vec_triple_gen_var_16<T: PrimitiveUnsigned>(
    config: &GenConfig,
) -> It<(Vec<T>, Vec<T>, Vec<T>)> {
    special_random_mul_helper(
        config,
        &limbs_mul_greater_to_out_toom_8h_input_sizes_valid,
        86,
        86,
    )
}

fn special_random_mul_same_length_helper<T: PrimitiveUnsigned, F: Fn(usize, usize) -> bool>(
    config: &GenConfig,
    valid: &'static F,
    min_x: u64,
) -> It<(Vec<T>, Vec<T>, Vec<T>)> {
    Box::new(UnsignedVecTripleXYYLenGenerator {
        phantom: PhantomData,
        lengths: random_pairs_from_single(geometric_random_unsigneds::<u64>(
            EXAMPLE_SEED.fork("lengths"),
            config.get_or("mean_length_n", 4),
            config.get_or("mean_length_d", 1),
        ))
        .filter_map(move |(o, x)| {
            let x = x.checked_add(min_x)?;
            let ux = usize::exact_from(x);
            if valid(ux, ux) {
                let o = x.arithmetic_checked_shl(1u64)?.checked_add(o)?;
                Some((o, x))
            } else {
                None
            }
        }),
        striped_bit_source: StripedBitSource::new(
            EXAMPLE_SEED.fork("striped_bit_source"),
            config.get_or("mean_stripe_n", T::WIDTH >> 1),
            config.get_or("mean_stripe_d", 1),
        ),
    })
}

pub fn special_random_unsigned_vec_triple_gen_var_18<T: PrimitiveUnsigned>(
    config: &GenConfig,
) -> It<(Vec<T>, Vec<T>, Vec<T>)> {
    special_random_mul_same_length_helper(
        config,
        &limbs_mul_greater_to_out_toom_33_input_sizes_valid,
        5,
    )
}

pub fn special_random_unsigned_vec_triple_gen_var_19<T: PrimitiveUnsigned>(
    config: &GenConfig,
) -> It<(Vec<T>, Vec<T>, Vec<T>)> {
    special_random_mul_same_length_helper(
        config,
        &limbs_mul_greater_to_out_toom_6h_input_sizes_valid,
        42,
    )
}

pub fn special_random_unsigned_vec_triple_gen_var_20<T: PrimitiveUnsigned>(
    config: &GenConfig,
) -> It<(Vec<T>, Vec<T>, Vec<T>)> {
    special_random_mul_same_length_helper(
        config,
        &limbs_mul_greater_to_out_toom_8h_input_sizes_valid,
        86,
    )
}

pub fn special_random_unsigned_vec_triple_gen_var_22<T: PrimitiveUnsigned>(
    config: &GenConfig,
) -> It<(Vec<T>, Vec<T>, Vec<T>)> {
    special_random_mul_helper(
        config,
        &|xs_len, ys_len| {
            limbs_mul_greater_to_out_toom_32_input_sizes_valid(xs_len, ys_len)
                && limbs_mul_greater_to_out_toom_43_input_sizes_valid(xs_len, ys_len)
        },
        11,
        8,
    )
}

pub fn special_random_unsigned_vec_triple_gen_var_23<T: PrimitiveUnsigned>(
    config: &GenConfig,
) -> It<(Vec<T>, Vec<T>, Vec<T>)> {
    special_random_mul_helper(
        config,
        &|xs_len, ys_len| {
            limbs_mul_greater_to_out_toom_42_input_sizes_valid(xs_len, ys_len)
                && limbs_mul_greater_to_out_toom_53_input_sizes_valid(xs_len, ys_len)
        },
        5,
        3,
    )
}

// vars 24 through 36 are in malachite-base

pub fn special_random_unsigned_vec_triple_gen_var_37(
    config: &GenConfig,
) -> It<(Vec<Limb>, Vec<Limb>, Vec<Limb>)> {
    Box::new(
        random_triples_from_single(
            striped_random_unsigned_vecs_min_length(
                EXAMPLE_SEED,
                2,
                config.get_or("mean_stripe_n", Limb::WIDTH << 1),
                config.get_or("mean_stripe_d", 1),
                config.get_or("mean_length_n", 4),
                config.get_or("mean_length_d", 1),
            )
            .filter(|xs| *xs.last().unwrap() != 0),
        )
        .filter_map(filter_map_helper_3),
    )
}

pub fn special_random_unsigned_vec_triple_gen_var_38(
    config: &GenConfig,
) -> It<(Vec<Limb>, Vec<Limb>, Vec<Limb>)> {
    Box::new(
        random_triples_from_single(
            striped_random_unsigned_vecs_min_length(
                EXAMPLE_SEED,
                2,
                config.get_or("mean_stripe_n", Limb::WIDTH << 1),
                config.get_or("mean_stripe_d", 1),
                config.get_or("mean_length_n", 4),
                config.get_or("mean_length_d", 1),
            )
            .filter(|xs| *xs.last().unwrap() != 0),
        )
        .filter(filter_helper_3),
    )
}

// vars 39 through 41 is in malachite-base.

pub fn special_random_unsigned_vec_triple_gen_var_42(
    config: &GenConfig,
) -> It<(Vec<Limb>, Vec<Limb>, Vec<Limb>)> {
    Box::new(
        random_pairs(
            EXAMPLE_SEED,
            &|seed| UnsignedVecTripleLenGenerator1 {
                phantom: PhantomData,
                lengths: random_triples_from_single(geometric_random_unsigneds::<u64>(
                    seed.fork("lengths"),
                    config.get_or("mean_length_n", 4),
                    config.get_or("mean_length_d", 1),
                ))
                .filter_map(|(q_len, mut n_len, mut d_init_len)| {
                    n_len = n_len.checked_add(2)?;
                    d_init_len = d_init_len.checked_add(1)?;
                    let d_len = d_init_len + 1;
                    if n_len >= d_len && q_len >= n_len - d_len {
                        Some((q_len, n_len, d_init_len))
                    } else {
                        None
                    }
                }),
                striped_bit_source: StripedBitSource::new(
                    seed.fork("striped_bit_source"),
                    config.get_or("mean_stripe_n", Limb::WIDTH >> 1),
                    config.get_or("mean_stripe_d", 1),
                ),
            },
            &|seed| {
                striped_random_unsigned_inclusive_range(
                    seed,
                    Limb::power_of_2(Limb::WIDTH - 1),
                    Limb::MAX,
                    config.get_or("mean_stripe_n", 32),
                    config.get_or("mean_stripe_d", 1),
                )
            },
        )
        .map(|((q, n, mut d_init), d_last)| {
            d_init.push(d_last);
            (q, n, d_init)
        }),
    )
}

pub fn special_random_unsigned_vec_triple_gen_var_43(
    config: &GenConfig,
) -> It<(Vec<Limb>, Vec<Limb>, Vec<Limb>)> {
    Box::new(
        random_pairs(
            EXAMPLE_SEED,
            &|seed| UnsignedVecTripleLenGenerator1 {
                phantom: PhantomData,
                lengths: random_triples_from_single(geometric_random_unsigneds::<u64>(
                    seed.fork("lengths"),
                    config.get_or("mean_length_n", 4),
                    config.get_or("mean_length_d", 1),
                ))
                .filter_map(|(q_len, mut n_len, mut d_init_len)| {
                    n_len = n_len.checked_add(3)?;
                    d_init_len = d_init_len.checked_add(1)?;
                    let d_len = d_init_len + 1;
                    if n_len > d_len && q_len >= n_len - d_len {
                        Some((q_len, n_len, d_init_len))
                    } else {
                        None
                    }
                }),
                striped_bit_source: StripedBitSource::new(
                    seed.fork("striped_bit_source"),
                    config.get_or("mean_stripe_n", Limb::WIDTH >> 1),
                    config.get_or("mean_stripe_d", 1),
                ),
            },
            &|seed| {
                striped_random_unsigned_inclusive_range(
                    seed,
                    Limb::power_of_2(Limb::WIDTH - 1),
                    Limb::MAX,
                    config.get_or("mean_stripe_n", 32),
                    config.get_or("mean_stripe_d", 1),
                )
            },
        )
        .map(|((q, n, mut d_init), d_last)| {
            d_init.push(d_last);
            (q, n, d_init)
        }),
    )
}

pub fn special_random_unsigned_vec_triple_gen_var_44(
    config: &GenConfig,
) -> It<(Vec<Limb>, Vec<Limb>, Vec<Limb>)> {
    Box::new(
        UnsignedVecTripleLenGenerator1 {
            phantom: PhantomData,
            lengths: random_triples_from_single(geometric_random_unsigneds::<u64>(
                EXAMPLE_SEED.fork("lengths"),
                config.get_or("mean_length_n", 4),
                config.get_or("mean_length_d", 1),
            ))
            .filter_map(|(mut q_len, mut n_len, mut d_len)| {
                q_len = q_len.checked_add(1)?;
                n_len = n_len.checked_add(2)?;
                d_len = d_len.checked_add(2)?;
                if n_len >= d_len && q_len > n_len - d_len {
                    Some((q_len, n_len, d_len))
                } else {
                    None
                }
            }),
            striped_bit_source: StripedBitSource::new(
                EXAMPLE_SEED.fork("striped_bit_source"),
                config.get_or("mean_stripe_n", Limb::WIDTH >> 1),
                config.get_or("mean_stripe_d", 1),
            ),
        }
        .filter(|(_, _, d)| *d.last().unwrap() != 0),
    )
}

pub fn special_random_unsigned_vec_triple_gen_var_45(
    config: &GenConfig,
) -> It<(Vec<Limb>, Vec<Limb>, Vec<Limb>)> {
    Box::new(
        UnsignedVecTripleLenGenerator1 {
            phantom: PhantomData,
            lengths: random_triples_from_single(geometric_random_unsigneds::<u64>(
                EXAMPLE_SEED.fork("lengths"),
                config.get_or("mean_length_n", 4),
                config.get_or("mean_length_d", 1),
            ))
            .filter_map(|(mut q_len, mut n_len, mut d_len)| {
                q_len = q_len.checked_add(1)?;
                n_len = n_len.checked_add(2)?;
                d_len = d_len.checked_add(2)?;
                if n_len >= d_len && q_len > n_len - d_len && n_len < (d_len - 1) << 1 {
                    Some((q_len, n_len, d_len))
                } else {
                    None
                }
            }),
            striped_bit_source: StripedBitSource::new(
                EXAMPLE_SEED.fork("striped_bit_source"),
                config.get_or("mean_stripe_n", Limb::WIDTH >> 1),
                config.get_or("mean_stripe_d", 1),
            ),
        }
        .filter(|(_, _, d)| *d.last().unwrap() != 0),
    )
}

pub fn special_random_unsigned_vec_triple_gen_var_46(
    config: &GenConfig,
) -> It<(Vec<Limb>, Vec<Limb>, Vec<Limb>)> {
    Box::new(
        UnsignedVecTripleLenGenerator1 {
            phantom: PhantomData,
            lengths: random_triples_from_single(geometric_random_unsigned_inclusive_range::<u64>(
                EXAMPLE_SEED.fork("lengths"),
                2,
                u64::MAX,
                config.get_or("mean_length_n", 4),
                config.get_or("mean_length_d", 1),
            ))
            .filter_map(|(q_len, n_len, d_len)| {
                if q_len >= n_len && n_len >= d_len {
                    Some((q_len, n_len, d_len))
                } else {
                    None
                }
            }),
            striped_bit_source: StripedBitSource::new(
                EXAMPLE_SEED.fork("striped_bit_source"),
                config.get_or("mean_stripe_n", Limb::WIDTH >> 1),
                config.get_or("mean_stripe_d", 1),
            ),
        }
        .map(|(q, n, mut d)| {
            d[0] |= 1;
            (q, n, d)
        }),
    )
}

pub fn special_random_unsigned_vec_triple_gen_var_47(
    config: &GenConfig,
) -> It<(Vec<Limb>, Vec<Limb>, Vec<Limb>)> {
    Box::new(
        UnsignedVecTripleLenGenerator1 {
            phantom: PhantomData,
            lengths: random_triples_from_single(geometric_random_unsigned_inclusive_range::<u64>(
                EXAMPLE_SEED.fork("lengths"),
                1,
                u64::MAX,
                config.get_or("mean_length_n", 4),
                config.get_or("mean_length_d", 1),
            ))
            .filter_map(|(q_len, n_len, d_len)| {
                if q_len >= n_len && n_len >= d_len {
                    Some((q_len, n_len, d_len))
                } else {
                    None
                }
            }),
            striped_bit_source: StripedBitSource::new(
                EXAMPLE_SEED.fork("striped_bit_source"),
                config.get_or("mean_stripe_n", Limb::WIDTH >> 1),
                config.get_or("mean_stripe_d", 1),
            ),
        }
        .map(|(q, n, mut d)| {
            d[0] |= 1;
            (q, n, d)
        }),
    )
}

pub fn special_random_unsigned_vec_triple_gen_var_48(
    config: &GenConfig,
) -> It<(Vec<Limb>, Vec<Limb>, Vec<Limb>)> {
    Box::new(
        UnsignedVecTripleLenGenerator1 {
            phantom: PhantomData,
            lengths: random_triples_from_single(geometric_random_unsigned_inclusive_range::<u64>(
                EXAMPLE_SEED.fork("lengths"),
                1,
                u64::MAX,
                config.get_or("mean_length_n", 4),
                config.get_or("mean_length_d", 1),
            ))
            .filter_map(|(q_len, n_len, d_len)| {
                if q_len + 1 >= n_len {
                    Some((q_len, n_len, d_len))
                } else {
                    None
                }
            }),
            striped_bit_source: StripedBitSource::new(
                EXAMPLE_SEED.fork("striped_bit_source"),
                config.get_or("mean_stripe_n", Limb::WIDTH >> 1),
                config.get_or("mean_stripe_d", 1),
            ),
        }
        .filter_map(|(q, n, mut d)| {
            let d_last = d.last_mut().unwrap();
            if *d_last == 0 {
                *d_last = 1;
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

pub fn special_random_unsigned_vec_triple_gen_var_49(
    config: &GenConfig,
) -> It<(Vec<Limb>, Vec<Limb>, Vec<Limb>)> {
    Box::new(
        UnsignedVecTripleLenGenerator1 {
            phantom: PhantomData,
            lengths: random_triples_from_single(geometric_random_unsigned_inclusive_range::<u64>(
                EXAMPLE_SEED.fork("lengths"),
                1,
                u64::MAX,
                config.get_or("mean_length_n", 4),
                config.get_or("mean_length_d", 1),
            ))
            .filter_map(|(q_len, n_len, mut d_len)| {
                d_len = d_len.checked_add(1)?;
                if q_len + 1 >= n_len {
                    Some((q_len, n_len, d_len))
                } else {
                    None
                }
            }),
            striped_bit_source: StripedBitSource::new(
                EXAMPLE_SEED.fork("striped_bit_source"),
                config.get_or("mean_stripe_n", Limb::WIDTH >> 1),
                config.get_or("mean_stripe_d", 1),
            ),
        }
        .filter_map(|(q, n, mut d)| {
            let d_last = d.last_mut().unwrap();
            if *d_last == 0 {
                *d_last = 1;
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

pub fn special_random_unsigned_vec_triple_gen_var_54(
    config: &GenConfig,
) -> It<(Vec<Limb>, Vec<Limb>, Vec<Limb>)> {
    Box::new(
        random_triples_from_single(
            striped_random_unsigned_vecs_min_length(
                EXAMPLE_SEED,
                2,
                config.get_or("mean_stripe_n", Limb::WIDTH << 1),
                config.get_or("mean_stripe_d", 1),
                config.get_or("mean_length_n", 4),
                config.get_or("mean_length_d", 1),
            )
            .filter(|xs| *xs.last().unwrap() != 0),
        )
        .map(|(xs, ys, m)| limbs_eq_mod_map(&xs, ys, m)),
    )
}

pub fn special_random_unsigned_vec_triple_gen_var_55(
    config: &GenConfig,
) -> It<(Vec<Limb>, Vec<Limb>, Vec<Limb>)> {
    Box::new(
        random_triples_from_single(
            striped_random_unsigned_vecs_min_length(
                EXAMPLE_SEED,
                2,
                config.get_or("mean_stripe_n", Limb::WIDTH << 1),
                config.get_or("mean_stripe_d", 1),
                config.get_or("mean_length_n", 4),
                config.get_or("mean_length_d", 1),
            )
            .filter(|xs| *xs.last().unwrap() != 0),
        )
        .filter(|(xs, ys, m)| !limbs_eq_mod_ref_ref_ref(xs, ys, m)),
    )
}

pub fn special_random_unsigned_vec_triple_gen_var_56(
    config: &GenConfig,
) -> It<(Vec<Limb>, Vec<Limb>, Vec<Limb>)> {
    Box::new(
        random_pairs(
            EXAMPLE_SEED,
            &|seed| UnsignedVecPairLenGenerator1 {
                phantom: PhantomData,
                lengths: random_pairs_from_single(geometric_random_unsigneds::<u64>(
                    seed.fork("lengths"),
                    config.get_or("mean_length_n", 4),
                    config.get_or("mean_length_d", 1),
                ))
                .filter_map(|(q_len, n_len): (u64, u64)| {
                    Some((q_len.checked_add(n_len)?, n_len.checked_add(2)?))
                }),
                striped_bit_source: StripedBitSource::new(
                    seed.fork("striped_bit_source"),
                    config.get_or("mean_stripe_n", Limb::WIDTH >> 1),
                    config.get_or("mean_stripe_d", 1),
                ),
            },
            &|seed| {
                random_pairs(
                    seed,
                    &|seed_2| {
                        striped_random_unsigned_inclusive_range(
                            seed_2,
                            Limb::power_of_2(Limb::WIDTH - 1),
                            Limb::MAX,
                            config.get_or("mean_stripe_n", 32),
                            config.get_or("mean_stripe_d", 1),
                        )
                    },
                    &|seed_2| {
                        striped_random_positive_unsigneds(
                            seed_2,
                            config.get_or("mean_stripe_n", Limb::WIDTH >> 1),
                            config.get_or("mean_stripe_d", 1),
                        )
                    },
                )
            },
        )
        .map(|((q, n), (d_1, d_0))| (q, n, vec![d_0, d_1])),
    )
}

// var 57 is in malachite-base.

pub fn special_random_unsigned_vec_triple_gen_var_58<T: PrimitiveUnsigned>(
    config: &GenConfig,
) -> It<(Vec<T>, Vec<T>, Vec<T>)> {
    special_random_mul_helper(
        config,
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
pub fn special_random_unsigned_vec_quadruple_gen_var_1(
    config: &GenConfig,
) -> It<(Vec<Limb>, Vec<Limb>, Vec<Limb>, Vec<Limb>)> {
    Box::new(
        UnsignedVecQuadrupleLenGenerator1 {
            phantom: PhantomData,
            lengths: random_quadruples_from_single(geometric_random_unsigneds::<u64>(
                EXAMPLE_SEED.fork("lengths"),
                config.get_or("mean_length_n", 4),
                config.get_or("mean_length_d", 1),
            ))
            .filter_map(|(mut q_len, mut r_len, mut n_len, mut d_len)| {
                q_len = q_len.checked_add(1)?;
                r_len = r_len.checked_add(2)?;
                n_len = n_len.checked_add(2)?;
                d_len = d_len.checked_add(2)?;
                if r_len >= d_len && n_len >= d_len && q_len > n_len - d_len {
                    Some((q_len, r_len, n_len, d_len))
                } else {
                    None
                }
            }),
            striped_bit_source: StripedBitSource::new(
                EXAMPLE_SEED.fork("striped_bit_source"),
                config.get_or("mean_stripe_n", Limb::WIDTH >> 1),
                config.get_or("mean_stripe_d", 1),
            ),
        }
        .map(|(q, n, r, mut d)| {
            let last_d = d.last_mut().unwrap();
            if *last_d == 0 {
                *last_d = 1;
            }
            (q, n, r, d)
        }),
    )
}

#[allow(clippy::type_complexity)]
pub fn special_random_unsigned_vec_quadruple_gen_var_2(
    config: &GenConfig,
) -> It<(Vec<Limb>, Vec<Limb>, Vec<Limb>, Vec<Limb>)> {
    Box::new(
        UnsignedVecQuadrupleLenGenerator1 {
            phantom: PhantomData,
            lengths: random_quadruples_from_single(geometric_random_unsigneds::<u64>(
                EXAMPLE_SEED.fork("lengths"),
                config.get_or("mean_length_n", 4),
                config.get_or("mean_length_d", 1),
            ))
            .filter_map(|(mut q_len, mut r_len, mut n_len, mut d_len)| {
                q_len = q_len.checked_add(2)?;
                r_len = r_len.checked_add(2)?;
                n_len = n_len.checked_add(4)?;
                d_len = d_len.checked_add(2)?;
                if n_len >= d_len + 2 && q_len >= n_len - d_len && r_len >= d_len {
                    Some((q_len, r_len, n_len, d_len))
                } else {
                    None
                }
            }),
            striped_bit_source: StripedBitSource::new(
                EXAMPLE_SEED.fork("striped_bit_source"),
                config.get_or("mean_stripe_n", Limb::WIDTH >> 1),
                config.get_or("mean_stripe_d", 1),
            ),
        }
        .map(|(q, n, r, mut d)| {
            d[0] |= 1;
            (q, n, r, d)
        }),
    )
}

#[allow(clippy::type_complexity)]
pub fn special_random_unsigned_vec_quadruple_gen_var_3(
    config: &GenConfig,
) -> It<(Vec<Limb>, Vec<Limb>, Vec<Limb>, Vec<Limb>)> {
    Box::new(
        UnsignedVecQuadrupleLenGenerator1 {
            phantom: PhantomData,
            lengths: random_quadruples_from_single(geometric_random_unsigneds::<u64>(
                EXAMPLE_SEED.fork("lengths"),
                config.get_or("mean_length_n", 4),
                config.get_or("mean_length_d", 1),
            ))
            .filter_map(|(mut q_len, mut r_len, mut n_len, mut d_len)| {
                q_len = q_len.checked_add(4)?;
                r_len = r_len.checked_add(2)?;
                n_len = n_len.checked_add(4)?;
                d_len = d_len.checked_add(2)?;
                if n_len >= d_len + 2 && q_len >= n_len - d_len && r_len >= d_len {
                    Some((q_len, r_len, n_len, d_len))
                } else {
                    None
                }
            }),
            striped_bit_source: StripedBitSource::new(
                EXAMPLE_SEED.fork("striped_bit_source"),
                config.get_or("mean_stripe_n", Limb::WIDTH >> 1),
                config.get_or("mean_stripe_d", 1),
            ),
        }
        .map(|(q, n, r, mut d)| {
            d[0] |= 1;
            (q, n, r, d)
        }),
    )
}

#[allow(clippy::type_complexity)]
pub fn special_random_unsigned_vec_quadruple_gen_var_4(
    config: &GenConfig,
) -> It<(Vec<Limb>, Vec<Limb>, Vec<Limb>, Vec<Limb>)> {
    Box::new(
        UnsignedVecQuadrupleLenGenerator1 {
            phantom: PhantomData,
            lengths: random_quadruples_from_single(geometric_random_unsigneds::<u64>(
                EXAMPLE_SEED.fork("lengths"),
                config.get_or("mean_length_n", 4),
                config.get_or("mean_length_d", 1),
            ))
            .filter_map(|(mut q_len, mut r_len, mut n_len, mut d_len)| {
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
            }),
            striped_bit_source: StripedBitSource::new(
                EXAMPLE_SEED.fork("striped_bit_source"),
                config.get_or("mean_stripe_n", Limb::WIDTH >> 1),
                config.get_or("mean_stripe_d", 1),
            ),
        }
        .map(|(q, n, r, mut d)| {
            let last_d = d.last_mut().unwrap();
            if *last_d == 0 {
                *last_d = 1;
            }
            (q, n, r, d)
        }),
    )
}

#[allow(clippy::type_complexity)]
pub fn special_random_unsigned_vec_quadruple_gen_var_5(
    config: &GenConfig,
) -> It<(Vec<Limb>, Vec<Limb>, Vec<Limb>, Vec<Limb>)> {
    Box::new(
        UnsignedVecQuadrupleLenGenerator1 {
            phantom: PhantomData,
            lengths: random_quadruples_from_single(geometric_random_unsigneds::<u64>(
                EXAMPLE_SEED.fork("lengths"),
                config.get_or("mean_length_n", 4),
                config.get_or("mean_length_d", 1),
            ))
            .filter_map(|(mut q_len, mut r_len, mut n_len, mut d_len)| {
                q_len = q_len.checked_add(1)?;
                r_len = r_len.checked_add(2)?;
                n_len = n_len.checked_add(3)?;
                d_len = d_len.checked_add(2)?;
                if r_len >= d_len && n_len > d_len && q_len + d_len >= n_len {
                    Some((q_len, r_len, n_len, d_len))
                } else {
                    None
                }
            }),
            striped_bit_source: StripedBitSource::new(
                EXAMPLE_SEED.fork("striped_bit_source"),
                config.get_or("mean_stripe_n", Limb::WIDTH >> 1),
                config.get_or("mean_stripe_d", 1),
            ),
        }
        .map(
            |(q, n, r, mut d): (Vec<Limb>, Vec<Limb>, Vec<Limb>, Vec<Limb>)| {
                d.last_mut().unwrap().set_bit(Limb::WIDTH - 1);
                (q, n, r, d)
            },
        ),
    )
}

#[allow(clippy::type_complexity)]
pub fn special_random_unsigned_vec_quadruple_gen_var_6(
    config: &GenConfig,
) -> It<(Vec<Limb>, Vec<Limb>, Vec<Limb>, Vec<Limb>)> {
    Box::new(
        UnsignedVecQuadrupleLenGenerator1 {
            phantom: PhantomData,
            lengths: random_quadruples_from_single(geometric_random_unsigneds::<u64>(
                EXAMPLE_SEED.fork("lengths"),
                config.get_or("mean_length_n", 4),
                config.get_or("mean_length_d", 1),
            ))
            .filter_map(|(out_len, mut b_len, e_len, mut m_len)| {
                b_len = b_len.checked_add(1)?;
                m_len = m_len.checked_add(1)?;
                if out_len >= m_len {
                    Some((out_len, b_len, e_len, m_len))
                } else {
                    None
                }
            }),
            striped_bit_source: StripedBitSource::new(
                EXAMPLE_SEED.fork("striped_bit_source"),
                config.get_or("mean_stripe_n", Limb::WIDTH >> 1),
                config.get_or("mean_stripe_d", 1),
            ),
        }
        .filter(|(_, bs, es, ms)| {
            (es.len() > 1 || es.len() == 1 && es[0] > 1)
                && *bs.last().unwrap() != 0
                && *es.last().unwrap() != 0
                && *ms.last().unwrap() != 0
        }),
    )
}

#[allow(clippy::type_complexity)]
pub fn special_random_unsigned_vec_quadruple_gen_var_7(
    config: &GenConfig,
) -> It<(Vec<Limb>, Vec<Limb>, Vec<Limb>, Vec<Limb>)> {
    Box::new(special_random_unsigned_vec_quadruple_gen_var_6(config).map(
        |(out, bs, es, mut ms)| {
            ms[0] |= 1;
            (out, bs, es, ms)
        },
    ))
}

// -- large types --

// vars 1 through 4 are in malachite-base

fn special_random_half_gcd_matrix(
    s: usize,
    n: usize,
    bit_source: &mut StripedBitSource,
) -> OwnedHalfGcdMatrix {
    assert!(n <= s);
    let bits = limb_to_bit_count(n);
    let mut m00 = get_striped_unsigned_vec(bit_source, bits);
    let m01 = get_striped_unsigned_vec(bit_source, bits);
    let m10 = get_striped_unsigned_vec(bit_source, bits);
    let m11 = get_striped_unsigned_vec(bit_source, bits);
    m00.resize(s << 2, 0);
    m00[s..s + n].copy_from_slice(&m01);
    m00[s << 1..(s << 1) + n].copy_from_slice(&m10);
    m00[s * 3..s * 3 + n].copy_from_slice(&m11);
    half_gcd_matrix_create(s, n, m00)
}

struct HalfGcdMatrixAndVecGenerator {
    sizes: GeometricRandomNaturalValues<usize>,
    striped_bit_source: StripedBitSource,
    bs: RandomBools,
}

impl Iterator for HalfGcdMatrixAndVecGenerator {
    type Item = (OwnedHalfGcdMatrix, Vec<Limb>, u8);

    fn next(&mut self) -> Option<Self::Item> {
        loop {
            let x = self.sizes.next().unwrap();
            let qs_len = x.checked_add(1);
            let qs_len = if let Some(qs_len) = qs_len {
                qs_len
            } else {
                continue;
            };
            let y = self.sizes.next().unwrap();
            let m_n = qs_len.checked_add(y);
            let m_n = if let Some(m_n) = m_n { m_n } else { continue };
            let z = self.sizes.next().unwrap();
            let m_s = m_n.checked_add(z);
            let m_s = if let Some(m_s) = m_s { m_s } else { continue };
            let m_s_1 = m_s.checked_add(2);
            let m_s_1 = if let Some(m_s_1) = m_s_1 {
                m_s_1
            } else {
                continue;
            };
            let m_s_2 = m_s.checked_add(qs_len);
            let m_s_2 = if let Some(m_s_2) = m_s_2 {
                m_s_2
            } else {
                continue;
            };
            let m_s = max(m_s_1, m_s_2);
            let m = special_random_half_gcd_matrix(m_s, m_n, &mut self.striped_bit_source);
            let qs =
                get_striped_unsigned_vec(&mut self.striped_bit_source, limb_to_bit_count(qs_len));
            let column = u8::from(self.bs.next().unwrap());
            return Some((m, qs, column));
        }
    }
}

pub fn special_random_large_type_gen_var_5(
    config: &GenConfig,
) -> It<(OwnedHalfGcdMatrix, Vec<Limb>, u8)> {
    Box::new(HalfGcdMatrixAndVecGenerator {
        sizes: geometric_random_unsigneds(
            EXAMPLE_SEED.fork("sizes"),
            config.get_or("mean_length_n", 4),
            config.get_or("mean_length_d", 1),
        ),
        striped_bit_source: StripedBitSource::new(
            EXAMPLE_SEED.fork("striped_bit_source"),
            config.get_or("mean_stripe_n", 4),
            config.get_or("mean_stripe_d", 1),
        ),
        bs: random_bools(EXAMPLE_SEED.fork("bs")),
    })
}

#[allow(clippy::type_complexity)]
pub fn special_random_large_type_gen_var_6(
    config: &GenConfig,
) -> It<(HalfGcdMatrix1, Vec<Limb>, Vec<Limb>, Vec<Limb>)> {
    reshape_1_3_to_4(Box::new(
        random_quadruples_from_single(striped_random_unsigneds(
            EXAMPLE_SEED.fork("m"),
            config.get_or("mean_stripe_n", Limb::WIDTH >> 1),
            config.get_or("mean_stripe_d", 1),
        ))
        .map(|(m00, m01, m10, m11)| HalfGcdMatrix1 {
            data: [[m00, m01], [m10, m11]],
        })
        .zip(UnsignedVecTripleLenGenerator1 {
            phantom: PhantomData,
            lengths: random_triples_from_single(geometric_random_unsigneds::<u64>(
                EXAMPLE_SEED.fork("lengths"),
                config.get_or("mean_length_n", 4),
                config.get_or("mean_length_d", 1),
            ))
            .filter_map(|(x, y, z)| {
                let xs_len = x;
                let ys_len = x.checked_add(1)?.checked_add(y)?;
                let out_len = x.checked_add(1)?.checked_add(z)?;
                Some((out_len, xs_len, ys_len))
            }),
            striped_bit_source: StripedBitSource::new(
                EXAMPLE_SEED.fork("striped_bit_source"),
                config.get_or("mean_stripe_n", Limb::WIDTH >> 1),
                config.get_or("mean_stripe_d", 1),
            ),
        }),
    ))
}

struct HalfGcdMatrixAndHalfGcdMatrix1Generator {
    sizes: GeometricRandomNaturalValues<usize>,
    striped_bit_source: StripedBitSource,
    bit_chunks: StripedRandomUnsignedBitChunks<Limb>,
}

impl Iterator for HalfGcdMatrixAndHalfGcdMatrix1Generator {
    type Item = (OwnedHalfGcdMatrix, HalfGcdMatrix1);

    fn next(&mut self) -> Option<Self::Item> {
        loop {
            let x = self.sizes.next().unwrap();
            let n = x.checked_add(1);
            let n = if let Some(n) = n { n } else { continue };
            let y = self.sizes.next().unwrap();
            let s = n.checked_add(y);
            let s = if let Some(s) = s { s } else { continue };
            let s = s.checked_add(1);
            let s = if let Some(s) = s { s } else { continue };
            let m = special_random_half_gcd_matrix(s, n, &mut self.striped_bit_source);
            let m_1 = HalfGcdMatrix1 {
                data: [
                    [self.bit_chunks.next().unwrap(), self.bit_chunks.next().unwrap()],
                    [self.bit_chunks.next().unwrap(), self.bit_chunks.next().unwrap()],
                ],
            };
            return Some((m, m_1));
        }
    }
}

pub fn special_random_large_type_gen_var_7(
    config: &GenConfig,
) -> It<(OwnedHalfGcdMatrix, HalfGcdMatrix1)> {
    Box::new(HalfGcdMatrixAndHalfGcdMatrix1Generator {
        sizes: geometric_random_unsigneds(
            EXAMPLE_SEED.fork("sizes"),
            config.get_or("mean_length_n", 4),
            config.get_or("mean_length_d", 1),
        ),
        striped_bit_source: StripedBitSource::new(
            EXAMPLE_SEED.fork("striped_bit_source"),
            config.get_or("mean_stripe_n", Limb::WIDTH >> 1),
            config.get_or("mean_stripe_d", 1),
        ),
        bit_chunks: striped_random_unsigned_bit_chunks(
            EXAMPLE_SEED.fork("bit_chunks"),
            Limb::WIDTH - 1,
            config.get_or("mean_stripe_n", Limb::WIDTH >> 1),
            config.get_or("mean_stripe_d", 1),
        ),
    })
}

struct MatrixMul22Generator {
    sizes: GeometricRandomNaturalValues<u64>,
    striped_bit_source: StripedBitSource,
}

impl Iterator for MatrixMul22Generator {
    type Item = T8;

    fn next(&mut self) -> Option<Self::Item> {
        let ys_len = self.sizes.next().unwrap();
        let xs_len = self.sizes.next().unwrap();
        let sum_bits = (ys_len + xs_len + 1) << Limb::LOG_WIDTH;
        let ys_bits = ys_len << Limb::LOG_WIDTH;
        Some((
            get_striped_unsigned_vec(&mut self.striped_bit_source, sum_bits),
            get_striped_unsigned_vec(&mut self.striped_bit_source, sum_bits),
            get_striped_unsigned_vec(&mut self.striped_bit_source, sum_bits),
            get_striped_unsigned_vec(&mut self.striped_bit_source, sum_bits),
            usize::exact_from(xs_len),
            get_striped_unsigned_vec(&mut self.striped_bit_source, ys_bits),
            get_striped_unsigned_vec(&mut self.striped_bit_source, ys_bits),
            get_striped_unsigned_vec(&mut self.striped_bit_source, ys_bits),
            get_striped_unsigned_vec(&mut self.striped_bit_source, ys_bits),
        ))
    }
}

pub fn special_random_large_type_gen_var_8(config: &GenConfig) -> It<T8> {
    Box::new(MatrixMul22Generator {
        sizes: geometric_random_positive_unsigneds(
            EXAMPLE_SEED.fork("sizes"),
            config.get_or("mean_length_n", 4),
            config.get_or("mean_length_d", 1),
        ),
        striped_bit_source: StripedBitSource::new(
            EXAMPLE_SEED.fork("striped_bit_source"),
            config.get_or("mean_stripe_n", Limb::WIDTH >> 1),
            config.get_or("mean_stripe_d", 1),
        ),
    })
}

// var 9 is in malachite-base.

pub fn special_random_large_type_gen_var_10(
    config: &GenConfig,
) -> It<(Vec<Limb>, Vec<Limb>, Limb, Limb)> {
    reshape_2_2_to_4(Box::new(random_pairs(
        EXAMPLE_SEED,
        &|seed| UnsignedVecPairLenGenerator1 {
            phantom: PhantomData,
            lengths: random_pairs_from_single(geometric_random_positive_unsigneds(
                seed.fork("lengths"),
                config.get_or("mean_length_n", 4),
                config.get_or("mean_length_d", 1),
            ))
            .map(|(x, y)| if x >= y { (x, y) } else { (y, x) }),
            striped_bit_source: StripedBitSource::new(
                seed.fork("striped_bit_source"),
                config.get_or("mean_stripe_n", Limb::WIDTH >> 1),
                config.get_or("mean_stripe_d", 1),
            ),
        },
        &|seed| {
            random_pairs(
                seed,
                &|seed_2| random_values_from_vec(seed_2, factors_of_limb_max()),
                &|seed_2| {
                    striped_random_unsigneds(
                        seed_2,
                        config.get_or("mean_stripe_n", Limb::WIDTH >> 1),
                        config.get_or("mean_stripe_d", 1),
                    )
                },
            )
        },
    )))
}

#[allow(clippy::type_complexity)]
pub fn special_random_large_type_gen_var_11(
    config: &GenConfig,
) -> It<(Vec<Limb>, Vec<Limb>, Vec<Limb>, Limb)> {
    Box::new(
        random_pairs(
            EXAMPLE_SEED,
            &|seed| UnsignedVecTripleLenGenerator1 {
                phantom: PhantomData,
                lengths: random_triples_from_single(geometric_random_unsigneds::<u64>(
                    seed.fork("lengths"),
                    config.get_or("mean_length_n", 4),
                    config.get_or("mean_length_d", 1),
                ))
                .filter_map(|(q_len, mut n_len, mut d_init_len)| {
                    n_len = n_len.checked_add(3)?;
                    d_init_len = d_init_len.checked_add(2)?;
                    let d_len = d_init_len + 1;
                    if n_len >= d_len && q_len >= n_len - d_len {
                        Some((q_len, n_len, d_init_len))
                    } else {
                        None
                    }
                }),
                striped_bit_source: StripedBitSource::new(
                    seed.fork("striped_bit_source"),
                    config.get_or("mean_stripe_n", Limb::WIDTH >> 1),
                    config.get_or("mean_stripe_d", 1),
                ),
            },
            &|seed| {
                striped_random_unsigned_inclusive_range(
                    seed,
                    Limb::power_of_2(Limb::WIDTH - 1),
                    Limb::MAX,
                    config.get_or("mean_stripe_n", 32),
                    config.get_or("mean_stripe_d", 1),
                )
            },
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
pub fn special_random_large_type_gen_var_12(
    config: &GenConfig,
) -> It<(Vec<Limb>, Vec<Limb>, Vec<Limb>, Limb)> {
    Box::new(
        random_pairs(
            EXAMPLE_SEED,
            &|seed| UnsignedVecTripleLenGenerator1 {
                phantom: PhantomData,
                lengths: random_triples_from_single(geometric_random_unsigneds::<u64>(
                    seed.fork("lengths"),
                    config.get_or("mean_length_n", 4),
                    config.get_or("mean_length_d", 1),
                ))
                .filter_map(|(mut q_len, mut n_len, mut d_init_len)| {
                    q_len = q_len.checked_add(3)?;
                    n_len = n_len.checked_add(9)?;
                    d_init_len = d_init_len.checked_add(5)?;
                    let d_len = d_init_len + 1;
                    if n_len >= d_len + 3 && q_len >= n_len - d_len {
                        Some((q_len, n_len, d_init_len))
                    } else {
                        None
                    }
                }),
                striped_bit_source: StripedBitSource::new(
                    seed.fork("striped_bit_source"),
                    config.get_or("mean_stripe_n", Limb::WIDTH >> 1),
                    config.get_or("mean_stripe_d", 1),
                ),
            },
            &|seed| {
                striped_random_unsigned_inclusive_range(
                    seed,
                    Limb::power_of_2(Limb::WIDTH - 1),
                    Limb::MAX,
                    config.get_or("mean_stripe_n", 32),
                    config.get_or("mean_stripe_d", 1),
                )
            },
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
pub fn special_random_large_type_gen_var_13(
    config: &GenConfig,
) -> It<(Vec<Limb>, Vec<Limb>, Vec<Limb>, Limb)> {
    Box::new(
        UnsignedVecTripleLenGenerator1 {
            phantom: PhantomData,
            lengths: random_triples_from_single(geometric_random_positive_unsigneds::<u64>(
                EXAMPLE_SEED.fork("lengths"),
                config.get_or("mean_length_n", 4),
                config.get_or("mean_length_d", 1),
            ))
            .filter(|&(q_len, n_len, d_len)| q_len >= n_len && n_len >= d_len),
            striped_bit_source: StripedBitSource::new(
                EXAMPLE_SEED.fork("striped_bit_source"),
                config.get_or("mean_stripe_n", Limb::WIDTH >> 1),
                config.get_or("mean_stripe_d", 1),
            ),
        }
        .map(|(q, n, mut d)| {
            d[0] |= 1;
            let inverse = limbs_modular_invert_limb::<Limb>(d[0]).wrapping_neg();
            (q, n, d, inverse)
        }),
    )
}

#[allow(clippy::type_complexity)]
pub fn special_random_large_type_gen_var_14(
    config: &GenConfig,
) -> It<(Vec<Limb>, Vec<Limb>, Vec<Limb>, Limb)> {
    Box::new(
        UnsignedVecTripleLenGenerator1 {
            phantom: PhantomData,
            lengths: random_triples_from_single(geometric_random_positive_unsigneds::<u64>(
                EXAMPLE_SEED.fork("lengths"),
                config.get_or("mean_length_n", 4),
                config.get_or("mean_length_d", 1),
            ))
            .filter_map(|(mut q_len, mut n_len, d_len)| {
                q_len = q_len.checked_add(1)?;
                n_len = n_len.checked_add(1)?;
                if q_len >= n_len && n_len > d_len {
                    Some((q_len, n_len, d_len))
                } else {
                    None
                }
            }),
            striped_bit_source: StripedBitSource::new(
                EXAMPLE_SEED.fork("striped_bit_source"),
                config.get_or("mean_stripe_n", Limb::WIDTH >> 1),
                config.get_or("mean_stripe_d", 1),
            ),
        }
        .map(|(q, n, mut d)| {
            d[0] |= 1;
            let inverse = limbs_modular_invert_limb::<Limb>(d[0]).wrapping_neg();
            (q, n, d, inverse)
        }),
    )
}

#[allow(clippy::type_complexity)]
pub fn special_random_large_type_gen_var_15(
    config: &GenConfig,
) -> It<(Vec<Limb>, Vec<Limb>, Vec<Limb>, Limb)> {
    Box::new(
        UnsignedVecTripleLenGenerator1 {
            phantom: PhantomData,
            lengths: random_triples_from_single(geometric_random_unsigned_inclusive_range(
                EXAMPLE_SEED.fork("lengths"),
                2,
                u64::MAX,
                config.get_or("mean_length_n", 4),
                config.get_or("mean_length_d", 1),
            ))
            .filter_map(|(mut q_len, mut n_len, d_len)| {
                q_len = q_len.checked_add(1)?;
                n_len = n_len.checked_add(1)?;
                if q_len >= n_len && n_len > d_len {
                    Some((q_len, n_len, d_len))
                } else {
                    None
                }
            }),
            striped_bit_source: StripedBitSource::new(
                EXAMPLE_SEED.fork("striped_bit_source"),
                config.get_or("mean_stripe_n", Limb::WIDTH >> 1),
                config.get_or("mean_stripe_d", 1),
            ),
        }
        .map(|(q, n, mut d)| {
            d[0] |= 1;
            let inverse = limbs_modular_invert_limb::<Limb>(d[0]).wrapping_neg();
            (q, n, d, inverse)
        }),
    )
}

#[allow(clippy::type_complexity)]
pub fn special_random_large_type_gen_var_16(
    config: &GenConfig,
) -> It<(Vec<Limb>, Vec<Limb>, Vec<Limb>, Limb)> {
    Box::new(
        UnsignedVecTripleLenGenerator1 {
            phantom: PhantomData,
            lengths: random_triples_from_single(geometric_random_unsigned_inclusive_range(
                EXAMPLE_SEED.fork("lengths"),
                2,
                u64::MAX,
                config.get_or("mean_length_n", 4),
                config.get_or("mean_length_d", 1),
            ))
            .filter(|&(q_len, n_len, d_len)| q_len >= n_len && n_len >= d_len),
            striped_bit_source: StripedBitSource::new(
                EXAMPLE_SEED.fork("striped_bit_source"),
                config.get_or("mean_stripe_n", Limb::WIDTH >> 1),
                config.get_or("mean_stripe_d", 1),
            ),
        }
        .map(|(q, n, mut d)| {
            d[0] |= 1;
            let inverse = limbs_modular_invert_limb::<Limb>(d[0]).wrapping_neg();
            (q, n, d, inverse)
        }),
    )
}

#[allow(clippy::type_complexity)]
pub fn special_random_large_type_gen_var_17(
    config: &GenConfig,
) -> It<(Vec<Limb>, Vec<Limb>, Vec<Limb>, Limb)> {
    Box::new(
        striped_random_unsigned_vecs_min_length(
            EXAMPLE_SEED,
            1,
            config.get_or("mean_stripe_n", Limb::WIDTH << 1),
            config.get_or("mean_stripe_d", 1),
            config.get_or("mean_length_n", 4),
            config.get_or("mean_length_d", 1),
        )
        .map(|mut d| {
            d[0] |= 1;
            let inverse = limbs_modular_invert_limb::<Limb>(d[0]).wrapping_neg();
            let is = vec![0; d.len()];
            let scratch = vec![0; limbs_modular_invert_scratch_len(d.len())];
            (is, scratch, d, inverse)
        }),
    )
}

pub fn special_random_large_type_gen_var_18(
    config: &GenConfig,
) -> It<(Vec<Limb>, usize, Limb, Limb, u64)> {
    Box::new(
        random_triples(
            EXAMPLE_SEED,
            &|seed| {
                striped_random_unsigned_vecs(
                    seed,
                    config.get_or("mean_stripe_n", Limb::WIDTH << 1),
                    config.get_or("mean_stripe_d", 1),
                    config.get_or("mean_length_n", 4),
                    config.get_or("mean_length_d", 1),
                )
            },
            &|seed| {
                geometric_random_unsigneds(
                    seed,
                    config.get_or("mean_small_n", 64),
                    config.get_or("mean_small_d", 1),
                )
            },
            &|seed| {
                striped_random_positive_unsigneds(
                    seed,
                    config.get_or("mean_stripe_n", Limb::WIDTH >> 1),
                    config.get_or("mean_stripe_d", 1),
                )
            },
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
pub fn special_random_large_type_gen_var_19(
    config: &GenConfig,
) -> It<(Vec<Limb>, usize, Vec<Limb>, Limb, Limb, u64)> {
    Box::new(
        random_quadruples_xyxz(
            EXAMPLE_SEED,
            &|seed| {
                striped_random_unsigned_vecs(
                    seed,
                    config.get_or("mean_stripe_n", Limb::WIDTH << 1),
                    config.get_or("mean_stripe_d", 1),
                    config.get_or("mean_length_n", 4),
                    config.get_or("mean_length_d", 1),
                )
            },
            &|seed| {
                geometric_random_unsigneds(
                    seed,
                    config.get_or("mean_small_n", 64),
                    config.get_or("mean_small_d", 1),
                )
            },
            &|seed| {
                striped_random_positive_unsigneds(
                    seed,
                    config.get_or("mean_stripe_n", Limb::WIDTH >> 1),
                    config.get_or("mean_stripe_d", 1),
                )
            },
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
pub fn special_random_large_type_gen_var_20(
    config: &GenConfig,
) -> It<(Vec<Limb>, Vec<Limb>, Vec<Limb>, Vec<Limb>, usize, usize)> {
    Box::new(
        random_quintuples_xyyyz(
            EXAMPLE_SEED,
            &|seed| {
                striped_random_unsigned_vecs_min_length(
                    seed,
                    2,
                    config.get_or("mean_stripe_n", Limb::WIDTH << 1),
                    config.get_or("mean_stripe_d", 1),
                    config.get_or("mean_length_n", 4),
                    config.get_or("mean_length_d", 1),
                )
            },
            &|seed| {
                striped_random_unsigned_vecs(
                    seed,
                    config.get_or("mean_stripe_n", Limb::WIDTH << 1),
                    config.get_or("mean_stripe_d", 1),
                    config.get_or("mean_length_n", 4),
                    config.get_or("mean_length_d", 1),
                )
            },
            &|seed| {
                geometric_random_unsigned_inclusive_range(
                    seed,
                    3,
                    u32::MAX,
                    config.get_or("mean_small_n", 64),
                    config.get_or("mean_small_d", 1),
                )
            },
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
pub fn special_random_large_type_gen_var_21(
    config: &GenConfig,
) -> It<(Limb, Limb, Limb, Limb, Limb, Limb, Limb, Limb, Limb)> {
    Box::new(
        random_sextuples_from_single(striped_random_positive_unsigneds(
            EXAMPLE_SEED,
            config.get_or("mean_stripe_n", Limb::WIDTH >> 1),
            config.get_or("mean_stripe_d", 1),
        ))
        .filter_map(large_type_filter_map_1),
    )
}

// var 22 is in malachite-base.

struct RationalFromPowerOf2DigitsGenerator {
    mean_stripe_n: u64,
    mean_stripe_d: u64,
    log_bases: GeometricRandomNaturalValues<u64>,
    sizes: GeometricRandomNaturalValues<usize>,
    xs_map: HashMap<u64, StripedRandomNaturalInclusiveRange>,
}

impl Iterator for RationalFromPowerOf2DigitsGenerator {
    type Item = (u64, Vec<Natural>, FoerSequence<Natural>);

    fn next(&mut self) -> Option<(u64, Vec<Natural>, FoerSequence<Natural>)> {
        let log_base = self.log_bases.next().unwrap();
        let mean_stripe_n = self.mean_stripe_n;
        let mean_stripe_d = self.mean_stripe_d;
        let xs = self.xs_map.entry(log_base).or_insert_with(|| {
            let seed = EXAMPLE_SEED.fork(&log_base.to_string());
            striped_random_natural_range(
                seed,
                Natural::ZERO,
                Natural::power_of_2(log_base),
                mean_stripe_n,
                mean_stripe_d,
            )
        });
        let before_point = xs.take(self.sizes.next().unwrap()).collect();
        let non_repeating = xs.take(self.sizes.next().unwrap()).collect();
        let repeating = xs.take(self.sizes.next().unwrap()).collect();
        Some((
            log_base,
            before_point,
            FoerSequence::from_vecs(non_repeating, repeating),
        ))
    }
}

pub fn special_random_large_type_gen_var_23(
    config: &GenConfig,
) -> It<(u64, Vec<Natural>, FoerSequence<Natural>)> {
    Box::new(RationalFromPowerOf2DigitsGenerator {
        mean_stripe_n: config.get_or("mean_stripe_n", 32),
        mean_stripe_d: config.get_or("mean_stripe_d", 1),
        log_bases: geometric_random_positive_unsigneds(
            EXAMPLE_SEED.fork("log_bases"),
            config.get_or("mean_log_base_n", 4),
            config.get_or("mean_log_base_d", 1),
        ),
        sizes: geometric_random_unsigneds(
            EXAMPLE_SEED.fork("sizes"),
            config.get_or("mean_length_n", 4),
            config.get_or("mean_length_d", 1),
        ),
        xs_map: HashMap::new(),
    })
}

struct RationalFromDigitsGenerator {
    mean_stripe_n: u64,
    mean_stripe_d: u64,
    bases: StripedRandomNaturalRangeToInfinity,
    sizes: GeometricRandomNaturalValues<usize>,
    xs_map: HashMap<Natural, StripedRandomNaturalInclusiveRange>,
}

impl Iterator for RationalFromDigitsGenerator {
    type Item = (Natural, Vec<Natural>, FoerSequence<Natural>);

    fn next(&mut self) -> Option<(Natural, Vec<Natural>, FoerSequence<Natural>)> {
        let base = self.bases.next().unwrap();
        let mean_stripe_n = self.mean_stripe_n;
        let mean_stripe_d = self.mean_stripe_d;
        let xs = self.xs_map.entry(base.clone()).or_insert_with(|| {
            let seed = EXAMPLE_SEED.fork(&base.to_string());
            striped_random_natural_range(
                seed,
                Natural::ZERO,
                base.clone(),
                mean_stripe_n,
                mean_stripe_d,
            )
        });
        let before_point = xs.take(self.sizes.next().unwrap()).collect();
        let non_repeating = xs.take(self.sizes.next().unwrap()).collect();
        let repeating = xs.take(self.sizes.next().unwrap()).collect();
        Some((
            base,
            before_point,
            FoerSequence::from_vecs(non_repeating, repeating),
        ))
    }
}

pub fn special_random_large_type_gen_var_24(
    config: &GenConfig,
) -> It<(Natural, Vec<Natural>, FoerSequence<Natural>)> {
    Box::new(RationalFromDigitsGenerator {
        mean_stripe_n: config.get_or("mean_stripe_n", 32),
        mean_stripe_d: config.get_or("mean_stripe_d", 1),
        bases: striped_random_natural_range_to_infinity(
            EXAMPLE_SEED,
            Natural::TWO,
            config.get_or("mean_stripe_n", 32),
            config.get_or("mean_stripe_d", 1),
            config.get_or("mean_bits_n", 64),
            config.get_or("mean_bits_d", 1),
        ),
        sizes: geometric_random_unsigneds(
            EXAMPLE_SEED.fork("sizes"),
            config.get_or("mean_length_n", 4),
            config.get_or("mean_length_d", 1),
        ),
        xs_map: HashMap::new(),
    })
}

// All `(Vec<Limb>, u64, u64)`s `(out, b, e)` with `out` nonempty, `b` in [2, 62], and `e` positive,
// where the length of `out` is set to bracket the number of limbs needed to hold `b ^ e`. This is
// the input for `limbs_float_exp`.
pub fn special_random_unsigned_vec_unsigned_unsigned_triple_gen_var_22(
    config: &GenConfig,
) -> It<(Vec<Limb>, u64, u64)> {
    Box::new(
        random_triples(
            EXAMPLE_SEED,
            &|seed| {
                striped_random_unsigned_vecs_min_length(
                    seed,
                    1,
                    config.get_or("mean_stripe_n", Limb::WIDTH << 1),
                    config.get_or("mean_stripe_d", 1),
                    config.get_or("mean_length_n", 4),
                    config.get_or("mean_length_d", 1),
                )
            },
            &|seed| random_unsigned_inclusive_range::<u64>(seed, 2, 62),
            &|seed| {
                geometric_random_positive_unsigneds::<u64>(
                    seed,
                    config.get_or("mean_small_n", 4),
                    config.get_or("mean_small_d", 1),
                )
            },
        )
        .map(|(out, b, e): (Vec<Limb>, u64, u64)| {
            let approx_bits = e.saturating_mul(b.significant_bits());
            let n_min = usize::exact_from(approx_bits.div_ceil(Limb::WIDTH)).max(1);
            let n = (n_min + out.len()).saturating_sub(4).max(1);
            (vec![0; n], b, e)
        }),
    )
}

// All valid `(r, f, e, b0, m, rnd)` inputs for `limbs_get_str_aux`, with `r` striped. See
// `get_str_aux_inputs`.
#[allow(clippy::type_complexity)]
pub fn special_random_large_type_gen_var_28(
    config: &GenConfig,
) -> It<(Vec<Limb>, u64, i64, i64, usize, RoundingMode)> {
    Box::new(
        random_quintuples_xyyyz(
            EXAMPLE_SEED,
            &|seed| {
                striped_random_unsigned_vecs_min_length(
                    seed,
                    1,
                    config.get_or("mean_stripe_n", Limb::WIDTH << 1),
                    config.get_or("mean_stripe_d", 1),
                    config.get_or("mean_length_n", 4),
                    config.get_or("mean_length_d", 1),
                )
            },
            &random_primitive_ints::<u64>,
            &random_rounding_modes,
        )
        .map(crate::test_util::generators::common::get_str_aux_inputs),
    )
}

// -- (Natural, Natural, PrimitiveUnsigned, RoundingMode) --

pub fn special_random_natural_natural_unsigned_rounding_mode_quadruple_gen_var_1(
    config: &GenConfig,
) -> It<(Natural, Natural, u64, RoundingMode)> {
    Box::new(
        random_triples(
            EXAMPLE_SEED,
            &|seed| {
                random_pairs_from_single(striped_random_naturals(
                    seed,
                    config.get_or("mean_stripe_n", 32),
                    config.get_or("mean_stripe_d", 1),
                    config.get_or("mean_bits_n", 64),
                    config.get_or("mean_bits_d", 1),
                ))
            },
            &|seed| {
                geometric_random_unsigneds(
                    seed,
                    config.get_or("mean_shift_n", 128),
                    config.get_or("mean_shift_d", 1),
                )
            },
            &random_rounding_modes,
        )
        .map(|((x, y), bits, rm)| (x, y, bits, rm))
        .filter(|(x, y, bits, rm)| mul_shr_round_valid(x, y, *bits, *rm)),
    )
}

// The short-product-dense variant: `bits` is close to the width of the product. Striped operands
// exercise the determinacy check, since long runs of ones just below the cut are exactly what makes
// the window indecisive.
pub fn special_random_natural_natural_unsigned_rounding_mode_quadruple_gen_var_2(
    config: &GenConfig,
) -> It<(Natural, Natural, u64, RoundingMode)> {
    Box::new(
        random_triples(
            EXAMPLE_SEED,
            &|seed| {
                random_pairs_from_single(striped_random_naturals(
                    seed,
                    config.get_or("mean_stripe_n", 128),
                    config.get_or("mean_stripe_d", 1),
                    config.get_or("mean_bits_n", 1024),
                    config.get_or("mean_bits_d", 1),
                ))
            },
            &|seed| {
                geometric_random_unsigneds::<u64>(
                    seed,
                    config.get_or("mean_offset_n", 256),
                    config.get_or("mean_offset_d", 1),
                )
            },
            &random_rounding_modes,
        )
        .map(|((x, y), offset, rm)| {
            let total = x.significant_bits() + y.significant_bits();
            let bits = total.saturating_sub(offset);
            (x, y, bits, rm)
        })
        .filter(|(x, y, bits, rm)| mul_shr_round_valid(x, y, *bits, *rm)),
    )
}

// -- (Integer, Integer, PrimitiveUnsigned, RoundingMode) --

pub fn special_random_integer_integer_unsigned_rounding_mode_quadruple_gen_var_1(
    config: &GenConfig,
) -> It<(Integer, Integer, u64, RoundingMode)> {
    Box::new(
        random_triples(
            EXAMPLE_SEED,
            &|seed| {
                random_pairs_from_single(striped_random_integers(
                    seed,
                    config.get_or("mean_stripe_n", 32),
                    config.get_or("mean_stripe_d", 1),
                    config.get_or("mean_bits_n", 64),
                    config.get_or("mean_bits_d", 1),
                ))
            },
            &|seed| {
                geometric_random_unsigneds(
                    seed,
                    config.get_or("mean_shift_n", 128),
                    config.get_or("mean_shift_d", 1),
                )
            },
            &random_rounding_modes,
        )
        .map(|((x, y), bits, rm)| (x, y, bits, rm))
        .filter(|(x, y, bits, rm)| {
            mul_shr_round_valid(x.unsigned_abs_ref(), y.unsigned_abs_ref(), *bits, *rm)
        }),
    )
}

// -- Schönhage–Strassen (the parts are in `common.rs`) --

#[allow(clippy::type_complexity)]
pub fn special_random_large_type_gen_var_29(config: &GenConfig) -> It<(Vec<Limb>, usize)> {
    random_ss(config, true, ss_spec_var_29())
}

#[allow(clippy::type_complexity)]
pub fn special_random_large_type_gen_var_30(config: &GenConfig) -> It<(Vec<Limb>, usize)> {
    random_ss(config, true, ss_spec_var_30())
}

#[allow(clippy::type_complexity)]
pub fn special_random_large_type_gen_var_31(config: &GenConfig) -> It<(Vec<Limb>, usize, u64)> {
    random_ss(config, true, ss_spec_var_31())
}

#[allow(clippy::type_complexity)]
pub fn special_random_large_type_gen_var_32(config: &GenConfig) -> It<(Vec<Limb>, usize, Limb)> {
    random_ss(config, true, ss_spec_var_32())
}

#[allow(clippy::type_complexity)]
pub fn special_random_large_type_gen_var_33(config: &GenConfig) -> It<(Vec<Limb>, Vec<Limb>)> {
    random_ss(config, true, ss_spec_var_33())
}

#[allow(clippy::type_complexity)]
pub fn special_random_large_type_gen_var_34(
    config: &GenConfig,
) -> It<(Vec<Limb>, usize, usize, u64)> {
    random_ss(config, true, ss_spec_var_34())
}

#[allow(clippy::type_complexity)]
pub fn special_random_large_type_gen_var_35(
    config: &GenConfig,
) -> It<(Vec<Limb>, usize, usize, u64)> {
    random_ss(config, true, ss_spec_var_35())
}

#[allow(clippy::type_complexity)]
pub fn special_random_large_type_gen_var_36(
    config: &GenConfig,
) -> It<(Vec<Limb>, Vec<Limb>, usize, usize, usize)> {
    random_ss(config, true, ss_spec_var_36())
}

#[allow(clippy::type_complexity)]
pub fn special_random_large_type_gen_var_37(
    config: &GenConfig,
) -> It<(Vec<Limb>, Vec<Limb>, usize, usize, u64)> {
    random_ss(config, true, ss_spec_var_37())
}

#[allow(clippy::type_complexity)]
pub fn special_random_large_type_gen_var_38(
    config: &GenConfig,
) -> It<(Vec<Limb>, Vec<Limb>, usize, usize, u64)> {
    random_ss(config, true, ss_spec_var_38())
}

#[allow(clippy::type_complexity)]
pub fn special_random_large_type_gen_var_39(
    config: &GenConfig,
) -> It<(Vec<Limb>, Vec<Limb>, usize, u64, u64)> {
    random_ss(config, true, ss_spec_var_39())
}

#[allow(clippy::type_complexity)]
pub fn special_random_large_type_gen_var_40(
    config: &GenConfig,
) -> It<(Vec<Vec<Limb>>, usize, u64)> {
    random_ss(config, true, ss_spec_var_40())
}

#[allow(clippy::type_complexity)]
pub fn special_random_large_type_gen_var_41(
    config: &GenConfig,
) -> It<(Vec<Vec<Limb>>, usize, u64, usize)> {
    random_ss(config, true, ss_spec_var_41())
}

#[allow(clippy::type_complexity)]
pub fn special_random_large_type_gen_var_42(
    config: &GenConfig,
) -> It<(Vec<Vec<Limb>>, usize, u64, usize)> {
    random_ss(config, true, ss_spec_var_42())
}

#[allow(clippy::type_complexity)]
pub fn special_random_large_type_gen_var_43(
    config: &GenConfig,
) -> It<(Vec<Vec<Limb>>, usize, u64)> {
    random_ss(config, true, ss_spec_var_43())
}

#[allow(clippy::type_complexity)]
pub fn special_random_large_type_gen_var_44(
    config: &GenConfig,
) -> It<(Vec<Vec<Limb>>, usize, usize, u64, usize)> {
    random_ss(config, true, ss_spec_var_44())
}

#[allow(clippy::type_complexity)]
pub fn special_random_large_type_gen_var_45(
    config: &GenConfig,
) -> It<(Vec<Vec<Limb>>, usize, usize, u64, usize, usize)> {
    random_ss(config, true, ss_spec_var_45())
}

#[allow(clippy::type_complexity)]
pub fn special_random_large_type_gen_var_46(
    config: &GenConfig,
) -> It<(Vec<Vec<Limb>>, usize, u64, usize, usize)> {
    random_ss(config, true, ss_spec_var_46())
}

#[allow(clippy::type_complexity)]
pub fn special_random_large_type_gen_var_47(
    config: &GenConfig,
) -> It<(
    Vec<Vec<Limb>>,
    Option<Vec<Vec<Limb>>>,
    usize,
    u64,
    usize,
    usize,
)> {
    random_ss(config, true, ss_spec_var_47())
}

#[allow(clippy::type_complexity)]
pub fn special_random_large_type_gen_var_48(
    config: &GenConfig,
) -> It<(Vec<Limb>, Option<Vec<Limb>>, Limb, u64)> {
    random_basecase(config, true)
}

#[allow(clippy::type_complexity)]
pub fn special_random_large_type_gen_var_49(
    config: &GenConfig,
) -> It<(Vec<Limb>, Option<Vec<Limb>>, usize, u64)> {
    random_ss(config, true, ss_spec_var_49())
}

#[allow(clippy::type_complexity)]
pub fn special_random_large_type_gen_var_50(
    config: &GenConfig,
) -> It<(Vec<Limb>, Option<Vec<Limb>>, usize, u64, u64)> {
    random_ss(config, true, ss_spec_var_50())
}

#[allow(clippy::type_complexity)]
pub fn special_random_large_type_gen_var_51(config: &GenConfig) -> It<(Vec<Limb>, usize, usize)> {
    random_ss(config, true, ss_spec_var_51())
}

#[allow(clippy::type_complexity)]
pub fn special_random_large_type_gen_var_52(config: &GenConfig) -> It<(Vec<Limb>, u64, usize)> {
    random_ss(config, true, ss_spec_var_52())
}

#[allow(clippy::type_complexity)]
pub fn special_random_large_type_gen_var_53(
    config: &GenConfig,
) -> It<(Vec<Limb>, Vec<Vec<Limb>>, u64, usize)> {
    random_ss(config, true, ss_spec_var_53())
}

#[allow(clippy::type_complexity)]
pub fn special_random_large_type_gen_var_54(
    config: &GenConfig,
) -> It<(Vec<Limb>, Vec<Vec<Limb>>, u64, usize)> {
    random_ss(config, true, ss_spec_var_54())
}

#[allow(clippy::type_complexity)]
pub fn special_random_large_type_gen_var_55(
    config: &GenConfig,
) -> It<(Vec<Vec<Limb>>, Option<Vec<Vec<Limb>>>, u64, usize, usize)> {
    random_ss(config, true, ss_spec_var_55())
}

#[allow(clippy::type_complexity)]
pub fn special_random_large_type_gen_var_56(
    config: &GenConfig,
) -> It<(Vec<Vec<Limb>>, Option<Vec<Vec<Limb>>>, u64, usize, usize)> {
    random_ss(config, true, ss_spec_var_56())
}

#[allow(clippy::type_complexity)]
pub fn special_random_large_type_gen_var_57(config: &GenConfig) -> It<(Vec<Integer>, usize)> {
    random_get_fft(config, true)
}

#[allow(clippy::type_complexity)]
pub fn special_random_large_type_gen_var_58(
    config: &GenConfig,
) -> It<(Vec<Vec<Limb>>, usize, bool)> {
    random_ss(config, true, ss_spec_var_58())
}

#[allow(clippy::type_complexity)]
pub fn special_random_large_type_gen_var_59(config: &GenConfig) -> It<usize> {
    random_adjust_limbs(config)
}

// Triples `(p, q, len)` where `q` has constant coefficient 0 and `len` is at most 19.
pub fn special_random_natural_polynomial_natural_polynomial_unsigned_triple_gen_var_3(
    config: &GenConfig,
) -> It<(NaturalPolynomial, NaturalPolynomial, u64)> {
    Box::new(
        random_triples_xxy(
            EXAMPLE_SEED,
            &|seed| {
                striped_random_natural_polynomials(
                    seed,
                    config.get_or("mean_stripe_n", 32),
                    config.get_or("mean_stripe_d", 1),
                    config.get_or("mean_bits_n", 64),
                    config.get_or("mean_bits_d", 1),
                    config.get_or("mean_length_n", 4),
                    config.get_or("mean_length_d", 1),
                )
            },
            &|seed| random_unsigned_inclusive_range(seed, 0, 19),
        )
        .map(|(p, q, len)| (p, q.mul_power_of_x(1), len)),
    )
}

// Triples `(p, q, len)` where `q` has constant coefficient 0 and `len` is at most 1000.
pub fn special_random_natural_polynomial_natural_polynomial_unsigned_triple_gen_var_4(
    config: &GenConfig,
) -> It<(NaturalPolynomial, NaturalPolynomial, u64)> {
    Box::new(
        random_triples_xxy(
            EXAMPLE_SEED,
            &|seed| {
                striped_random_natural_polynomials(
                    seed,
                    config.get_or("mean_stripe_n", 32),
                    config.get_or("mean_stripe_d", 1),
                    config.get_or("mean_bits_n", 64),
                    config.get_or("mean_bits_d", 1),
                    config.get_or("mean_length_n", 4),
                    config.get_or("mean_length_d", 1),
                )
            },
            &|seed| random_unsigned_inclusive_range(seed, 0, 1000),
        )
        .map(|(p, q, len)| (p, q.mul_power_of_x(1), len)),
    )
}

pub fn special_random_natural_polynomial_natural_polynomial_unsigned_triple_gen_var_5(
    config: &GenConfig,
) -> It<(NaturalPolynomial, NaturalPolynomial, u64)> {
    Box::new(
        special_random_natural_polynomial_natural_polynomial_unsigned_triple_gen_var_1(config)
            .filter(|(_, q, _)| q.coefficients_asc().last().is_some_and(Parity::odd)),
    )
}

pub fn special_random_natural_polynomial_natural_polynomial_unsigned_triple_gen_var_6(
    config: &GenConfig,
) -> It<(NaturalPolynomial, NaturalPolynomial, u64)> {
    Box::new(
        special_random_natural_polynomial_natural_polynomial_unsigned_triple_gen_var_5(config)
            .map(|(p, q, pow)| ((&q).mod_power_of_2_mul(&p, pow), q, pow)),
    )
}

pub fn special_random_natural_polynomial_natural_polynomial_unsigned_triple_gen_var_7(
    config: &GenConfig,
) -> It<(NaturalPolynomial, NaturalPolynomial, u64)> {
    Box::new(
        special_random_natural_polynomial_natural_polynomial_unsigned_triple_gen_var_6(config)
            .filter(|(_, q, _)| q.coefficients_asc().len() > 1),
    )
}

pub fn special_random_natural_polynomial_triple_natural_quadruple_gen_var_1(
    config: &GenConfig,
) -> It<(
    NaturalPolynomial,
    NaturalPolynomial,
    NaturalPolynomial,
    Natural,
)> {
    Box::new(
        random_quadruples_xxxy(
            EXAMPLE_SEED,
            &|seed| {
                striped_random_natural_polynomials(
                    seed,
                    config.get_or("mean_stripe_n", 32),
                    config.get_or("mean_stripe_d", 1),
                    config.get_or("mean_bits_n", 64),
                    config.get_or("mean_bits_d", 1),
                    config.get_or("mean_length_n", 4),
                    config.get_or("mean_length_d", 1),
                )
            },
            &|seed| {
                striped_random_positive_naturals(
                    seed,
                    config.get_or("mean_stripe_n", 32),
                    config.get_or("mean_stripe_d", 1),
                    config.get_or("mean_bits_n", 64),
                    config.get_or("mean_bits_d", 1),
                )
            },
        )
        .map(|(a, b, f, m)| (a.mod_op(&m), b.mod_op(&m), f.mod_op(&m), m))
        .filter(|(a, b, f, m)| {
            f.coefficients_asc()
                .last()
                .is_some_and(|y| y.coprime_with(m))
                && a.len() < f.len()
                && b.len() < f.len()
        }),
    )
}

pub fn special_random_natural_polynomial_triple_natural_quadruple_gen_var_2(
    config: &GenConfig,
) -> It<(
    NaturalPolynomial,
    NaturalPolynomial,
    NaturalPolynomial,
    Natural,
)> {
    Box::new(
        random_quadruples_xxxy(
            EXAMPLE_SEED,
            &|seed| {
                striped_random_natural_polynomials(
                    seed,
                    config.get_or("mean_stripe_n", 32),
                    config.get_or("mean_stripe_d", 1),
                    config.get_or("mean_bits_n", 64),
                    config.get_or("mean_bits_d", 1),
                    config.get_or("mean_length_n", 4),
                    config.get_or("mean_length_d", 1),
                )
            },
            &|seed| {
                striped_random_positive_naturals(
                    seed,
                    config.get_or("mean_stripe_n", 32),
                    config.get_or("mean_stripe_d", 1),
                    config.get_or("mean_bits_n", 64),
                    config.get_or("mean_bits_d", 1),
                )
            },
        )
        .map(|(a, b, f, m)| (a.mod_op(&m), b.mod_op(&m), f.mod_op(&m), m))
        .filter(|(_, b, f, m)| {
            f.coefficients_asc()
                .last()
                .is_some_and(|y| y.coprime_with(m))
                && b.len() < f.len()
        }),
    )
}

pub fn special_random_natural_polynomial_triple_unsigned_quadruple_gen_var_1(
    config: &GenConfig,
) -> It<(NaturalPolynomial, NaturalPolynomial, NaturalPolynomial, u64)> {
    Box::new(
        random_quadruples_xxxy(
            EXAMPLE_SEED,
            &|seed| {
                striped_random_natural_polynomials(
                    seed,
                    config.get_or("mean_stripe_n", 32),
                    config.get_or("mean_stripe_d", 1),
                    config.get_or("mean_bits_n", 64),
                    config.get_or("mean_bits_d", 1),
                    config.get_or("mean_length_n", 4),
                    config.get_or("mean_length_d", 1),
                )
            },
            &|seed| {
                geometric_random_unsigneds(
                    seed,
                    config.get_or("mean_small_n", 64),
                    config.get_or("mean_small_d", 1),
                )
            },
        )
        .map(|(a, b, f, pow)| {
            (
                a.mod_power_of_2(pow),
                b.mod_power_of_2(pow),
                f.mod_power_of_2(pow),
                pow,
            )
        })
        .filter(|(a, b, f, _)| {
            f.coefficients_asc().last().is_some_and(Parity::odd)
                && a.len() < f.len()
                && b.len() < f.len()
        }),
    )
}

pub fn special_random_natural_polynomial_triple_unsigned_quadruple_gen_var_2(
    config: &GenConfig,
) -> It<(NaturalPolynomial, NaturalPolynomial, NaturalPolynomial, u64)> {
    Box::new(
        random_quadruples_xxxy(
            EXAMPLE_SEED,
            &|seed| {
                striped_random_natural_polynomials(
                    seed,
                    config.get_or("mean_stripe_n", 32),
                    config.get_or("mean_stripe_d", 1),
                    config.get_or("mean_bits_n", 64),
                    config.get_or("mean_bits_d", 1),
                    config.get_or("mean_length_n", 4),
                    config.get_or("mean_length_d", 1),
                )
            },
            &|seed| {
                geometric_random_unsigneds(
                    seed,
                    config.get_or("mean_small_n", 64),
                    config.get_or("mean_small_d", 1),
                )
            },
        )
        .map(|(a, b, f, pow)| {
            (
                a.mod_power_of_2(pow),
                b.mod_power_of_2(pow),
                f.mod_power_of_2(pow),
                pow,
            )
        })
        .filter(|(_, b, f, _)| {
            f.coefficients_asc().last().is_some_and(Parity::odd) && b.len() < f.len()
        }),
    )
}

pub fn special_random_natural_polynomial_unsigned_natural_polynomial_natural_quadruple_gen_var_1(
    config: &GenConfig,
) -> It<(NaturalPolynomial, u64, NaturalPolynomial, Natural)> {
    Box::new(
        random_quadruples(
            EXAMPLE_SEED,
            &|seed| {
                striped_random_natural_polynomials(
                    seed,
                    config.get_or("mean_stripe_n", 32),
                    config.get_or("mean_stripe_d", 1),
                    config.get_or("mean_bits_n", 64),
                    config.get_or("mean_bits_d", 1),
                    config.get_or("mean_length_n", 4),
                    config.get_or("mean_length_d", 1),
                )
            },
            &|seed| {
                geometric_random_unsigneds(
                    seed,
                    config.get_or("mean_exponent_n", 32),
                    config.get_or("mean_exponent_d", 1),
                )
            },
            &|seed| {
                striped_random_natural_polynomials(
                    seed,
                    config.get_or("mean_stripe_n", 32),
                    config.get_or("mean_stripe_d", 1),
                    config.get_or("mean_bits_n", 64),
                    config.get_or("mean_bits_d", 1),
                    config.get_or("mean_length_n", 4),
                    config.get_or("mean_length_d", 1),
                )
            },
            &|seed| {
                striped_random_positive_naturals(
                    seed,
                    config.get_or("mean_stripe_n", 32),
                    config.get_or("mean_stripe_d", 1),
                    config.get_or("mean_bits_n", 64),
                    config.get_or("mean_bits_d", 1),
                )
            },
        )
        .map(|(a, e, f, m)| (a.mod_op(&m), e, f.mod_op(&m), m))
        .filter(|(a, _, f, m)| {
            f.coefficients_asc()
                .last()
                .is_some_and(|y| y.coprime_with(m))
                && a.len() < f.len()
        }),
    )
}

pub fn special_random_natural_polynomial_unsigned_natural_polynomial_unsigned_quadruple_gen_var_1(
    config: &GenConfig,
) -> It<(NaturalPolynomial, u64, NaturalPolynomial, u64)> {
    Box::new(
        random_quadruples(
            EXAMPLE_SEED,
            &|seed| {
                striped_random_natural_polynomials(
                    seed,
                    config.get_or("mean_stripe_n", 32),
                    config.get_or("mean_stripe_d", 1),
                    config.get_or("mean_bits_n", 64),
                    config.get_or("mean_bits_d", 1),
                    config.get_or("mean_length_n", 4),
                    config.get_or("mean_length_d", 1),
                )
            },
            &|seed| {
                geometric_random_unsigneds(
                    seed,
                    config.get_or("mean_exponent_n", 32),
                    config.get_or("mean_exponent_d", 1),
                )
            },
            &|seed| {
                striped_random_natural_polynomials(
                    seed,
                    config.get_or("mean_stripe_n", 32),
                    config.get_or("mean_stripe_d", 1),
                    config.get_or("mean_bits_n", 64),
                    config.get_or("mean_bits_d", 1),
                    config.get_or("mean_length_n", 4),
                    config.get_or("mean_length_d", 1),
                )
            },
            &|seed| {
                geometric_random_unsigneds(
                    seed,
                    config.get_or("mean_small_n", 64),
                    config.get_or("mean_small_d", 1),
                )
            },
        )
        .map(|(a, e, f, pow)| (a.mod_power_of_2(pow), e, f.mod_power_of_2(pow), pow))
        .filter(|(a, _, f, _)| {
            f.coefficients_asc().last().is_some_and(Parity::odd) && a.len() < f.len()
        }),
    )
}

pub fn special_random_natural_polynomial_unsigned_natural_triple_gen_var_5(
    config: &GenConfig,
) -> It<(NaturalPolynomial, u64, Natural)> {
    Box::new(
        special_random_natural_polynomial_unsigned_natural_triple_gen_var_3(config)
            .filter(|(q, _, m)| {
                q.coefficients_asc()
                    .first()
                    .is_some_and(|c| c.coprime_with(m))
            })
            .map(|(q, len, m)| (q.mul_power_of_x(1), len, m)),
    )
}

pub fn special_random_natural_polynomial_unsigned_unsigned_triple_gen_var_7(
    config: &GenConfig,
) -> It<(NaturalPolynomial, u64, u64)> {
    Box::new(
        special_random_natural_polynomial_unsigned_unsigned_triple_gen_var_4(config)
            .filter(|(q, _, _)| q.coefficients_asc().first().is_some_and(Parity::odd))
            .map(|(q, len, pow)| (q.mul_power_of_x(1), len, pow)),
    )
}

pub fn special_random_integer_polynomial_unsigned_pair_gen_var_8(
    config: &GenConfig,
) -> It<(IntegerPolynomial, u64)> {
    Box::new(
        special_random_integer_polynomial_unsigned_pair_gen_var_7(config)
            .map(|(q, len)| (q.mul_power_of_x(1), len)),
    )
}

// -- (NaturalPolynomial, NaturalMatrix, Natural) --

pub fn special_random_natural_polynomial_natural_matrix_natural_triple_gen_var_1(
    config: &GenConfig,
) -> It<(NaturalPolynomial, NaturalMatrix, Natural)> {
    Box::new(
        random_triples(
            EXAMPLE_SEED,
            &|seed| {
                striped_random_natural_polynomials(
                    seed,
                    config.get_or("mean_stripe_n", 32),
                    config.get_or("mean_stripe_d", 1),
                    config.get_or("mean_bits_n", 64),
                    config.get_or("mean_bits_d", 1),
                    config.get_or("mean_length_n", 4),
                    config.get_or("mean_length_d", 1),
                )
            },
            &|seed| {
                striped_random_natural_square_matrices(
                    seed,
                    config.get_or("mean_stripe_n", 32),
                    config.get_or("mean_stripe_d", 1),
                    config.get_or("mean_bits_n", 64),
                    config.get_or("mean_bits_d", 1),
                    config.get_or("mean_dimension_n", 4),
                    config.get_or("mean_dimension_d", 1),
                )
            },
            &|seed| {
                striped_random_naturals(
                    seed,
                    config.get_or("mean_stripe_n", 32),
                    config.get_or("mean_stripe_d", 1),
                    config.get_or("mean_bits_n", 64),
                    config.get_or("mean_bits_d", 1),
                )
            },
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

pub fn special_random_natural_polynomial_natural_matrix_unsigned_triple_gen_var_1(
    config: &GenConfig,
) -> It<(NaturalPolynomial, NaturalMatrix, u64)> {
    Box::new(
        random_triples(
            EXAMPLE_SEED,
            &|seed| {
                striped_random_natural_polynomials(
                    seed,
                    config.get_or("mean_stripe_n", 32),
                    config.get_or("mean_stripe_d", 1),
                    config.get_or("mean_bits_n", 64),
                    config.get_or("mean_bits_d", 1),
                    config.get_or("mean_length_n", 4),
                    config.get_or("mean_length_d", 1),
                )
            },
            &|seed| {
                striped_random_natural_square_matrices(
                    seed,
                    config.get_or("mean_stripe_n", 32),
                    config.get_or("mean_stripe_d", 1),
                    config.get_or("mean_bits_n", 64),
                    config.get_or("mean_bits_d", 1),
                    config.get_or("mean_dimension_n", 4),
                    config.get_or("mean_dimension_d", 1),
                )
            },
            &|seed| {
                geometric_random_unsigneds::<u64>(
                    seed,
                    config.get_or("mean_small_n", 64),
                    config.get_or("mean_small_d", 1),
                )
            },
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

pub fn special_random_integer_polynomial_integer_matrix_pair_gen_var_1(
    config: &GenConfig,
) -> It<(IntegerPolynomial, IntegerMatrix)> {
    Box::new(random_pairs(
        EXAMPLE_SEED,
        &|seed| {
            striped_random_integer_polynomials(
                seed,
                config.get_or("mean_stripe_n", 4),
                config.get_or("mean_stripe_d", 1),
                config.get_or("mean_bits_n", 8),
                config.get_or("mean_bits_d", 1),
                config.get_or("mean_length_n", 4),
                config.get_or("mean_length_d", 1),
            )
        },
        &|seed| {
            striped_random_integer_square_matrices(
                seed,
                config.get_or("mean_stripe_n", 4),
                config.get_or("mean_stripe_d", 1),
                config.get_or("mean_bits_n", 8),
                config.get_or("mean_bits_d", 1),
                config.get_or("mean_size_n", 4),
                config.get_or("mean_size_d", 1),
            )
        },
    ))
}

// -- (Vec<NaturalPolynomial>, NaturalPolynomial, NaturalPolynomial, Natural) --

pub fn special_random_natural_polynomial_vec_natural_polynomial_pair_natural_quadruple_gen_var_1(
    config: &GenConfig,
) -> It<(
    Vec<NaturalPolynomial>,
    NaturalPolynomial,
    NaturalPolynomial,
    Natural,
)> {
    Box::new(
        random_quadruples_xyyz(
            EXAMPLE_SEED,
            &|seed| {
                random_vecs(
                    seed,
                    &|seed| {
                        striped_random_natural_polynomials(
                            seed,
                            config.get_or("mean_stripe_n", 32),
                            config.get_or("mean_stripe_d", 1),
                            config.get_or("mean_bits_n", 64),
                            config.get_or("mean_bits_d", 1),
                            config.get_or("mean_length_n", 4),
                            config.get_or("mean_length_d", 1),
                        )
                    },
                    config.get_or("mean_count_n", 4),
                    config.get_or("mean_count_d", 1),
                )
            },
            &|seed| {
                striped_random_natural_polynomials(
                    seed,
                    config.get_or("mean_stripe_n", 32),
                    config.get_or("mean_stripe_d", 1),
                    config.get_or("mean_bits_n", 64),
                    config.get_or("mean_bits_d", 1),
                    config.get_or("mean_length_n", 4),
                    config.get_or("mean_length_d", 1),
                )
            },
            &|seed| {
                striped_random_positive_naturals(
                    seed,
                    config.get_or("mean_stripe_n", 32),
                    config.get_or("mean_stripe_d", 1),
                    config.get_or("mean_bits_n", 64),
                    config.get_or("mean_bits_d", 1),
                )
            },
        )
        .map(|(fs, g, h, m)| {
            (
                fs.into_iter().map(|f| f.mod_op(&m)).collect(),
                g.mod_op(&m),
                h.mod_op(&m),
                m,
            )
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

pub fn special_random_natural_polynomial_vec_natural_polynomial_pair_unsigned_quadruple_gen_var_1(
    config: &GenConfig,
) -> It<(
    Vec<NaturalPolynomial>,
    NaturalPolynomial,
    NaturalPolynomial,
    u64,
)> {
    Box::new(
        random_quadruples_xyyz(
            EXAMPLE_SEED,
            &|seed| {
                random_vecs(
                    seed,
                    &|seed| {
                        striped_random_natural_polynomials(
                            seed,
                            config.get_or("mean_stripe_n", 32),
                            config.get_or("mean_stripe_d", 1),
                            config.get_or("mean_bits_n", 64),
                            config.get_or("mean_bits_d", 1),
                            config.get_or("mean_length_n", 4),
                            config.get_or("mean_length_d", 1),
                        )
                    },
                    config.get_or("mean_count_n", 4),
                    config.get_or("mean_count_d", 1),
                )
            },
            &|seed| {
                striped_random_natural_polynomials(
                    seed,
                    config.get_or("mean_stripe_n", 32),
                    config.get_or("mean_stripe_d", 1),
                    config.get_or("mean_bits_n", 64),
                    config.get_or("mean_bits_d", 1),
                    config.get_or("mean_length_n", 4),
                    config.get_or("mean_length_d", 1),
                )
            },
            &|seed| {
                geometric_random_unsigneds(
                    seed,
                    config.get_or("mean_small_n", 64),
                    config.get_or("mean_small_d", 1),
                )
            },
        )
        .map(|(fs, g, h, pow)| {
            (
                fs.into_iter().map(|f| f.mod_power_of_2(pow)).collect(),
                g.mod_power_of_2(pow),
                h.mod_power_of_2(pow),
                pow,
            )
        })
        .filter(|(_, g, h, _)| {
            h.coefficients_asc().last().is_some_and(Parity::odd) && g.len() < h.len()
        }),
    )
}

// -- (EcppCertificate, Natural) --

pub fn special_random_ecpp_certificate_natural_pair_gen(
    _config: &GenConfig,
) -> It<(
    crate::natural::factorization::ecpp::EcppCertificate,
    Natural,
)> {
    Box::new(
        crate::test_util::natural::factorization::ecpp::random_ecpp_certificate_pairs(
            EXAMPLE_SEED,
            true,
        ),
    )
}

// -- ecpp_cbrt_mod --

pub fn special_random_ecpp_cbrt_mod_gen(
    _config: &GenConfig,
) -> It<(crate::natural::Natural, crate::natural::Natural, u64)> {
    Box::new(
        crate::test_util::natural::factorization::ecpp::random_cbrt_mod_inputs(EXAMPLE_SEED, true),
    )
}

// -- ecpp_root_radicals --

pub fn special_random_ecpp_root_radicals_gen(
    _config: &GenConfig,
) -> It<(
    crate::natural_polynomial::NaturalPolynomial,
    crate::natural::Natural,
    u64,
)> {
    Box::new(
        crate::test_util::natural::factorization::ecpp::random_root_radicals_inputs(
            EXAMPLE_SEED,
            true,
        ),
    )
}

// -- ecpp_poly_root --

pub fn special_random_ecpp_poly_root_gen(
    _config: &GenConfig,
) -> It<(
    crate::natural_polynomial::NaturalPolynomial,
    crate::natural::Natural,
    u64,
)> {
    Box::new(
        crate::test_util::natural::factorization::ecpp::random_poly_root_inputs(EXAMPLE_SEED, true),
    )
}

// -- ecpp_root_mod_p --

pub fn special_random_ecpp_root_mod_p_gen(
    _config: &GenConfig,
) -> It<(crate::natural::Natural, u64, crate::natural::Natural, u64)> {
    Box::new(
        crate::test_util::natural::factorization::ecpp::random_root_mod_p_inputs(
            EXAMPLE_SEED,
            true,
        ),
    )
}

// -- ecpp_weber_to_j --

pub fn special_random_ecpp_weber_to_j_gen(
    _config: &GenConfig,
) -> It<(crate::natural::Natural, i64, crate::natural::Natural)> {
    Box::new(
        crate::test_util::natural::factorization::ecpp::random_weber_to_j_inputs(
            EXAMPLE_SEED,
            true,
        ),
    )
}

// -- ecpp_class_poly_tower --

pub fn special_random_ecpp_class_poly_tower_gen(
    _config: &GenConfig,
) -> It<(i64, crate::natural::Natural, bool, bool, u64)> {
    Box::new(
        crate::test_util::natural::factorization::ecpp::random_class_poly_tower_inputs(
            EXAMPLE_SEED,
            true,
        ),
    )
}

// -- ecpp_curve_from_j --

pub fn special_random_ecpp_curve_from_j_gen(
    _config: &GenConfig,
) -> It<(crate::natural::Natural, crate::natural::Natural)> {
    Box::new(
        crate::test_util::natural::factorization::ecpp::random_curve_from_j_inputs(
            EXAMPLE_SEED,
            true,
        ),
    )
}

// -- ecpp_random_point --

pub fn special_random_ecpp_random_point_gen(
    _config: &GenConfig,
) -> It<(
    crate::natural::Natural,
    crate::natural::Natural,
    crate::natural::Natural,
    u64,
)> {
    Box::new(
        crate::test_util::natural::factorization::ecpp::random_random_point_inputs(
            EXAMPLE_SEED,
            true,
        ),
    )
}

// -- ecpp_find_point --

pub fn special_random_ecpp_find_point_gen(
    _config: &GenConfig,
) -> It<(
    crate::natural::Natural,
    crate::natural::Natural,
    crate::natural::Natural,
    crate::natural::Natural,
    crate::natural::Natural,
    u64,
)> {
    Box::new(
        crate::test_util::natural::factorization::ecpp::random_find_point_inputs(
            EXAMPLE_SEED,
            true,
        ),
    )
}

// -- ecpp_class_poly_root --

pub fn special_random_ecpp_class_poly_root_gen(
    _config: &GenConfig,
) -> It<(
    crate::natural::factorization::ecpp::candidate::EcppCandidate,
    crate::natural::Natural,
    u64,
)> {
    Box::new(
        crate::test_util::natural::factorization::ecpp::random_class_poly_root_inputs(
            EXAMPLE_SEED,
            true,
        ),
    )
}

// -- ecpp_realise --

pub fn special_random_ecpp_realise_gen(
    _config: &GenConfig,
) -> It<(
    crate::natural::factorization::ecpp::candidate::EcppCandidate,
    crate::natural::Natural,
    u64,
)> {
    Box::new(
        crate::test_util::natural::factorization::ecpp::random_realise_inputs(EXAMPLE_SEED, true),
    )
}

// -- ecpp_tune --

pub fn special_random_ecpp_tune_gen(_config: &GenConfig) -> It<i64> {
    Box::new(crate::test_util::natural::factorization::ecpp::random_tune_inputs(EXAMPLE_SEED, true))
}

// -- ecpp_sqrt_mod_shared --

pub fn special_random_ecpp_sqrt_mod_shared_gen(
    _config: &GenConfig,
) -> It<(crate::natural::Natural, crate::natural::Natural)> {
    Box::new(
        crate::test_util::natural::factorization::ecpp::random_sqrt_mod_shared_inputs(
            EXAMPLE_SEED,
            true,
        ),
    )
}

// -- ecpp_remainder_tree --

pub fn special_random_ecpp_remainder_tree_gen(
    _config: &GenConfig,
) -> It<(
    crate::natural::Natural,
    alloc::vec::Vec<crate::natural::Natural>,
)> {
    Box::new(
        crate::test_util::natural::factorization::ecpp::random_remainder_tree_inputs(
            EXAMPLE_SEED,
            true,
        ),
    )
}

// -- ecpp_prove --

pub fn special_random_ecpp_prove_gen(_config: &GenConfig) -> It<crate::natural::Natural> {
    Box::new(
        crate::test_util::natural::factorization::ecpp::random_prove_inputs(EXAMPLE_SEED, true),
    )
}

// -- ecpp_scan --

pub fn special_random_ecpp_scan_gen(_config: &GenConfig) -> It<(crate::natural::Natural, usize)> {
    Box::new(crate::test_util::natural::factorization::ecpp::random_scan_inputs(EXAMPLE_SEED, true))
}

// -- EcppStep --

pub fn special_random_ecpp_cornacchia_gen(
    _config: &GenConfig,
) -> It<(crate::natural::Natural, i64, crate::natural::Natural)> {
    Box::new(
        crate::test_util::natural::factorization::ecpp::random_cornacchia_inputs(
            EXAMPLE_SEED,
            true,
        ),
    )
}

pub fn special_random_ecpp_disc_table_gen(_config: &GenConfig) -> It<(usize, i64, i64, i64, f64)> {
    Box::new(
        crate::test_util::natural::factorization::ecpp::random_disc_table_inputs(
            EXAMPLE_SEED,
            true,
        ),
    )
}

pub fn special_random_ecpp_disc_cost_gen(
    _config: &GenConfig,
) -> It<(
    crate::natural::factorization::ecpp::disc::EcppDisc,
    bool,
    Option<[u64; 4]>,
    i64,
)> {
    Box::new(
        crate::test_util::natural::factorization::ecpp::random_disc_cost_inputs(EXAMPLE_SEED, true),
    )
}

pub fn special_random_ecpp_cm_point_gen(_config: &GenConfig) -> It<(i64, i64, i64, u64)> {
    Box::new(
        crate::test_util::natural::factorization::ecpp::random_cm_point_inputs(EXAMPLE_SEED, true),
    )
}

pub fn special_random_ecpp_weber_value_gen(_config: &GenConfig) -> It<(i64, i64, i64, u64)> {
    Box::new(
        crate::test_util::natural::factorization::ecpp::random_weber_value_inputs(
            EXAMPLE_SEED,
            true,
        ),
    )
}

pub fn special_random_ecpp_complex_exp_gen(
    _config: &GenConfig,
) -> It<(crate::gaussian_integer::GaussianInteger, u64)> {
    Box::new(
        crate::test_util::natural::factorization::ecpp::random_complex_exp_inputs(
            EXAMPLE_SEED,
            true,
        ),
    )
}

pub fn special_random_ecpp_fixed_pi_gen(_config: &GenConfig) -> It<u64> {
    Box::new(
        crate::test_util::natural::factorization::ecpp::random_fixed_pi_inputs(EXAMPLE_SEED, true),
    )
}

pub fn special_random_ecpp_hilbert_class_poly_gen(_config: &GenConfig) -> It<i64> {
    Box::new(
        crate::test_util::natural::factorization::ecpp::random_hilbert_class_poly_inputs(
            EXAMPLE_SEED,
            true,
        ),
    )
}

pub fn special_random_ecpp_class_poly_genus_gen(
    _config: &GenConfig,
) -> It<(
    i64,
    alloc::vec::Vec<i64>,
    alloc::vec::Vec<crate::natural::Natural>,
    crate::natural::Natural,
)> {
    Box::new(
        crate::test_util::natural::factorization::ecpp::random_genus_inputs(EXAMPLE_SEED, true),
    )
}

pub fn special_random_ecpp_form_discriminant_gen(_config: &GenConfig) -> It<i64> {
    Box::new(
        crate::test_util::natural::factorization::ecpp::random_form_discriminants(
            EXAMPLE_SEED,
            true,
        ),
    )
}

pub fn special_random_ecpp_form_compose_gen(
    _config: &GenConfig,
) -> It<(i64, (i64, i64, i64), (i64, i64, i64))> {
    Box::new(
        crate::test_util::natural::factorization::ecpp::random_form_compose_inputs(
            EXAMPLE_SEED,
            true,
        ),
    )
}

pub fn special_random_ecpp_form_pow_gen(_config: &GenConfig) -> It<(i64, (i64, i64, i64), u64)> {
    Box::new(
        crate::test_util::natural::factorization::ecpp::random_form_pow_inputs(EXAMPLE_SEED, true),
    )
}

// -- ecpp_tower_numerics --

pub fn special_random_ecpp_tower_numerics_gen(_config: &GenConfig) -> It<(i64, bool, bool)> {
    Box::new(
        crate::test_util::natural::factorization::ecpp::random_tower_numerics_inputs(
            EXAMPLE_SEED,
            true,
        ),
    )
}

pub fn special_random_ecpp_step_gen(
    _config: &GenConfig,
) -> It<crate::natural::factorization::ecpp::EcppStep> {
    Box::new(crate::test_util::natural::factorization::ecpp::random_ecpp_steps(EXAMPLE_SEED, true))
}
