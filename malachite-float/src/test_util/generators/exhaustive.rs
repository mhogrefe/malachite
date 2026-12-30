// Copyright © 2026 Mikhail Hogrefe
//
// This file is part of Malachite.
//
// Malachite is free software: you can redistribute it and/or modify it under the terms of the GNU
// Lesser General Public License (LGPL) as published by the Free Software Foundation; either version
// 3 of the License, or (at your option) any later version. See <https://www.gnu.org/licenses/>.

use crate::big_exponent_float::BigExponentFloat;
use crate::big_exponent_float::arithmetic::add::add_prec_round_generic;
use crate::big_exponent_float::arithmetic::add_mul::{
    add_mul_prec_round_generic, add_mul_rational_prec_round_generic,
};
use crate::big_exponent_float::arithmetic::add_rational::add_rational_prec_round_generic;
use crate::big_exponent_float::arithmetic::div::div_prec_round_generic;
use crate::big_exponent_float::arithmetic::div_rational::div_rational_prec_round_generic;
use crate::big_exponent_float::arithmetic::hypot::hypot_prec_round_generic;
use crate::big_exponent_float::arithmetic::mul::mul_prec_round_generic;
use crate::big_exponent_float::arithmetic::mul_add_mul::mul_add_mul_prec_round_generic;
use crate::big_exponent_float::arithmetic::mul_rational::mul_rational_prec_round_generic;
use crate::big_exponent_float::arithmetic::pow::{
    pow_prec_round_float_kernels, pow_prec_round_generic, pow_rational_prec_round_generic,
    rational_pow_prec_round_generic,
};
use crate::big_exponent_float::arithmetic::rational_div_big_exponent_float::rational_div_big_exponent_float_prec_round_generic;
use crate::big_exponent_float::arithmetic::reciprocal::reciprocal_prec_round_generic;
use crate::big_exponent_float::arithmetic::reciprocal_sqrt::reciprocal_sqrt_prec_round_generic;
use crate::big_exponent_float::arithmetic::root::root_prec_round_generic;
use crate::big_exponent_float::arithmetic::sqrt::sqrt_prec_round_generic;
use crate::big_exponent_float::arithmetic::square::square_prec_round_generic;
use crate::big_exponent_float::arithmetic::sub_rational::sub_rational_prec_round_generic;
use crate::big_exponent_float::conversion::string::to_sci::to_sci_valid as big_exponent_float_to_sci_valid;
use crate::big_exponent_float::exhaustive::exhaustive_big_exponent_floats;
use crate::complex_big_exponent_float::exhaustive::exhaustive_complex_big_exponent_floats;
use crate::complex_float::exhaustive::exhaustive_complex_floats;
use crate::float::conversion::string::to_sci::to_sci_valid;
use crate::float::exhaustive::{
    ExhaustivePositiveFiniteFloatsGenerator, ExhaustivePositiveFloatsWithSciExponent,
    exhaustive_finite_floats, exhaustive_floats, exhaustive_non_negative_finite_floats,
    exhaustive_nonzero_finite_floats, exhaustive_positive_finite_floats,
    exhaustive_positive_floats_with_precision, exhaustive_positive_floats_with_sci_exponent,
};
use crate::float::exponential::log_base::{rational_log_base, rational_log_base_of_rational};
use crate::float::exponential::log_base_1_plus_x::log_base_1_plus_x_rational;
use crate::float::exponential::log_base_10::float_is_power_of_10;
use crate::float::exponential::log_base_float_base::log_base_float_base_rational;
use crate::float::exponential::log_base_float_base_1_plus_x::log_base_float_base_1_plus_x_rational;
use crate::float::exponential::log_base_rational_base::rational_log_base_rational_base;
use crate::float::exponential::log_base_rational_base_1_plus_x::*;
use crate::float::exponential::log_base_rational_float_base::log_base_rational_float_base_rational;
use crate::float::exponential::log_base_rational_rational_base::*;
use crate::test_util::big_exponent_float::{
    big_exponent_float_exponent_is_small, big_exponent_float_to_float,
};
use crate::test_util::extra_variadic::{
    exhaustive_quadruples_from_single, exhaustive_quadruples_xxxy,
    exhaustive_quadruples_xxxy_custom_output, exhaustive_quadruples_xxyz_custom_output,
    exhaustive_quintuples_xxxxy_custom_output, exhaustive_quintuples_xxxyz_custom_output,
    exhaustive_triples_from_single, exhaustive_triples_xxy, exhaustive_triples_xxy_custom_output,
};
use crate::test_util::generators::common::{
    FLOAT_FORMAT_COMBO_COUNT, SCI_STRING_COMBO_COUNT, STRTOFR_STRING_CHARS,
    format_string_from_parts, format_string_output_is_bounded, sci_string_from_parts,
    strtofr_string_from_parts, valid_float_from_sci_string_triple, valid_float_get_str_quadruple,
    valid_strtofr_quadruple,
};
use crate::{ComplexBigExponentFloat, ComplexFloat, Float, significand_bits};
use alloc::vec::IntoIter;
use core::cmp::Ordering::*;
use core::iter::once;
use malachite_base::iterators::bit_distributor::BitDistributorOutputType;
use malachite_base::max;
use malachite_base::num::arithmetic::traits::{IsPowerOf2, Pow, Reciprocal, Square};
use malachite_base::num::basic::floats::PrimitiveFloat;
use malachite_base::num::basic::integers::PrimitiveInt;
use malachite_base::num::basic::signeds::PrimitiveSigned;
use malachite_base::num::basic::traits::{
    Infinity, NaN, NegativeInfinity, NegativeZero, One, Zero,
};
use malachite_base::num::basic::unsigneds::PrimitiveUnsigned;
use malachite_base::num::comparison::traits::PartialOrdAbs;
use malachite_base::num::conversion::string::options::exhaustive::exhaustive_to_sci_options;
use malachite_base::num::conversion::string::options::{
    FromSciStringOptions, SciSizeOptions, ToSciOptions,
};
use malachite_base::num::conversion::traits::{
    ConvertibleFrom, ExactFrom, ImaginaryFrom, SaturatingFrom,
};
use malachite_base::num::exhaustive::{
    exhaustive_nonzero_signeds, exhaustive_positive_primitive_ints, exhaustive_primitive_floats,
    exhaustive_signeds, exhaustive_unsigneds, primitive_int_increasing_inclusive_range,
};
use malachite_base::num::exponential::traits::{CheckedLogBase, CheckedLogBase2};
use malachite_base::num::iterators::{BitDistributorSequence, bit_distributor_sequence};
use malachite_base::num::logic::traits::{NotAssign, SignificantBits};
use malachite_base::options::exhaustive::exhaustive_options;
use malachite_base::orderings::exhaustive::exhaustive_orderings;
use malachite_base::rounding_modes::RoundingMode::{self, *};
use malachite_base::rounding_modes::exhaustive::exhaustive_rounding_modes;
use malachite_base::strings::exhaustive::exhaustive_strings_using_chars;
use malachite_base::test_util::generators::common::{
    It, reshape_2_1_to_3, reshape_3_1_to_4, reshape_4_1_to_5, reshape_5_1_to_6,
};
use malachite_base::test_util::generators::{exhaustive as base_gen, exhaustive_pairs_big_tiny};
use malachite_base::tuples::exhaustive::{
    ExhaustiveDependentPairs, ExhaustiveDependentPairsYsGenerator, exhaustive_dependent_pairs,
    exhaustive_pairs, exhaustive_pairs_from_single, exhaustive_triples,
    exhaustive_triples_custom_output, exhaustive_triples_xyy, lex_pairs,
};
use malachite_base::vecs::exhaustive::{exhaustive_vecs, exhaustive_vecs_min_length};
use malachite_nz::gaussian_integer::GaussianInteger;
use malachite_nz::gaussian_integer::exhaustive::exhaustive_gaussian_integers;
use malachite_nz::integer::Integer;
use malachite_nz::integer::exhaustive::exhaustive_integers;
use malachite_nz::natural::Natural;
use malachite_nz::natural::exhaustive::exhaustive_naturals;
use malachite_nz::platform::Limb;
use malachite_q::Rational;
use malachite_q::gaussian_rational::GaussianRational;
use malachite_q::gaussian_rational::exhaustive::exhaustive_gaussian_rationals;
use malachite_q::rational::exhaustive::{
    exhaustive_non_negative_rationals, exhaustive_positive_rationals, exhaustive_rationals,
};
use std::cmp::{Ordering, max};
use std::iter::Chain;
use std::mem::swap;

// -- BigExponentFloat --

pub fn exhaustive_big_exponent_float_gen() -> It<BigExponentFloat> {
    Box::new(exhaustive_big_exponent_floats())
}

// The exponent is in `Float`'s range, so the value has a `Float` counterpart.
pub fn exhaustive_big_exponent_float_gen_var_1() -> It<BigExponentFloat> {
    Box::new(exhaustive_big_exponent_floats().filter(|x| big_exponent_float_to_float(x).is_some()))
}

// The exponent is less than 2^16 in absolute value, so exact integer and rational conversions are
// cheap.
pub fn exhaustive_big_exponent_float_gen_var_2() -> It<BigExponentFloat> {
    Box::new(exhaustive_big_exponent_floats().filter(big_exponent_float_exponent_is_small))
}

// The value is not NaN.
pub fn exhaustive_big_exponent_float_gen_var_3() -> It<BigExponentFloat> {
    Box::new(exhaustive_big_exponent_floats().filter(|x| !x.is_nan()))
}

// -- (BigExponentFloat, RoundingMode) --

// The exponent is less than 2^16 in absolute value.
pub fn exhaustive_big_exponent_float_rounding_mode_pair_gen_var_1()
-> It<(BigExponentFloat, RoundingMode)> {
    Box::new(
        lex_pairs(
            exhaustive_big_exponent_floats(),
            exhaustive_rounding_modes(),
        )
        .filter(|(x, _)| big_exponent_float_exponent_is_small(x)),
    )
}

// -- (BigExponentFloat, BigExponentFloat) --

pub fn exhaustive_big_exponent_float_pair_gen() -> It<(BigExponentFloat, BigExponentFloat)> {
    Box::new(exhaustive_pairs_from_single(
        exhaustive_big_exponent_floats(),
    ))
}

// Both exponents are small (less than 2^16 in absolute value), so that exact sums and differences
// stay small.
pub fn exhaustive_big_exponent_float_pair_gen_var_2() -> It<(BigExponentFloat, BigExponentFloat)> {
    Box::new(exhaustive_big_exponent_float_pair_gen().filter(|(x, y)| {
        big_exponent_float_exponent_is_small(x) && big_exponent_float_exponent_is_small(y)
    }))
}

// -- (BigExponentFloat, BigExponentFloat, BigExponentFloat) --

pub fn exhaustive_big_exponent_float_triple_gen()
-> It<(BigExponentFloat, BigExponentFloat, BigExponentFloat)> {
    Box::new(exhaustive_triples_from_single(
        exhaustive_big_exponent_floats(),
    ))
}

// -- (BigExponentFloat, Natural) --

pub fn exhaustive_big_exponent_float_natural_pair_gen() -> It<(BigExponentFloat, Natural)> {
    Box::new(exhaustive_pairs(
        exhaustive_big_exponent_floats(),
        exhaustive_naturals(),
    ))
}

// -- (BigExponentFloat, Integer) --

pub fn exhaustive_big_exponent_float_integer_pair_gen() -> It<(BigExponentFloat, Integer)> {
    Box::new(exhaustive_pairs(
        exhaustive_big_exponent_floats(),
        exhaustive_integers(),
    ))
}

// -- (BigExponentFloat, Rational) --

pub fn exhaustive_big_exponent_float_rational_pair_gen() -> It<(BigExponentFloat, Rational)> {
    Box::new(exhaustive_pairs(
        exhaustive_big_exponent_floats(),
        exhaustive_rationals(),
    ))
}

// -- (BigExponentFloat, T) for other numeric types T --

pub fn exhaustive_big_exponent_float_unsigned_pair_gen<T: PrimitiveUnsigned>()
-> It<(BigExponentFloat, T)> {
    Box::new(exhaustive_pairs(
        exhaustive_big_exponent_floats(),
        exhaustive_unsigneds(),
    ))
}

pub fn exhaustive_big_exponent_float_signed_pair_gen<T: PrimitiveSigned>()
-> It<(BigExponentFloat, T)> {
    Box::new(exhaustive_pairs(
        exhaustive_big_exponent_floats(),
        exhaustive_signeds(),
    ))
}

pub fn exhaustive_big_exponent_float_primitive_float_pair_gen<T: PrimitiveFloat>()
-> It<(BigExponentFloat, T)> {
    Box::new(exhaustive_pairs(
        exhaustive_big_exponent_floats(),
        exhaustive_primitive_floats(),
    ))
}

pub fn exhaustive_big_exponent_float_gaussian_integer_pair_gen()
-> It<(BigExponentFloat, GaussianInteger)> {
    Box::new(exhaustive_pairs(
        exhaustive_big_exponent_floats(),
        exhaustive_gaussian_integers(),
    ))
}

pub fn exhaustive_big_exponent_float_gaussian_rational_pair_gen()
-> It<(BigExponentFloat, GaussianRational)> {
    Box::new(exhaustive_pairs(
        exhaustive_big_exponent_floats(),
        exhaustive_gaussian_rationals(),
    ))
}

pub fn exhaustive_big_exponent_float_float_pair_gen() -> It<(BigExponentFloat, Float)> {
    Box::new(exhaustive_pairs(
        exhaustive_big_exponent_floats(),
        exhaustive_floats(),
    ))
}

// -- (BigExponentFloat, PrimitiveUnsigned) --

// The unsigned is positive.
pub fn exhaustive_big_exponent_float_unsigned_pair_gen_var_1() -> It<(BigExponentFloat, u64)> {
    Box::new(exhaustive_pairs_big_tiny(
        exhaustive_big_exponent_floats(),
        exhaustive_positive_primitive_ints(),
    ))
}

// The unsigned is positive, and the exponent is at most 2^16.
pub fn exhaustive_big_exponent_float_unsigned_pair_gen_var_3() -> It<(BigExponentFloat, u64)> {
    Box::new(
        exhaustive_pairs_big_tiny(
            exhaustive_big_exponent_floats(),
            exhaustive_positive_primitive_ints(),
        )
        .filter(|(x, _)| big_exponent_float_trig_argument_is_small(x)),
    )
}

// The unsigned is small.
pub fn exhaustive_big_exponent_float_unsigned_pair_gen_var_2() -> It<(BigExponentFloat, u64)> {
    Box::new(exhaustive_pairs_big_tiny(
        exhaustive_big_exponent_floats(),
        exhaustive_unsigneds(),
    ))
}

// -- (BigExponentFloat, PrimitiveUnsigned, RoundingMode) --

pub fn round_to_prec_round_valid(x: &BigExponentFloat, p: u64, rm: RoundingMode) -> bool {
    rm != Exact || x.get_prec().is_none_or(|q| q <= p)
}

// The unsigned is positive, and the rounding mode is `Exact` only if rounding is exact.
pub fn exhaustive_big_exponent_float_unsigned_rounding_mode_triple_gen_var_1()
-> It<(BigExponentFloat, u64, RoundingMode)> {
    reshape_2_1_to_3(Box::new(
        lex_pairs(
            exhaustive_pairs_big_tiny(
                exhaustive_big_exponent_floats(),
                exhaustive_positive_primitive_ints(),
            ),
            exhaustive_rounding_modes(),
        )
        .filter(|&((ref x, p), rm)| round_to_prec_round_valid(x, p, rm)),
    ))
}

// The unsigned is positive, and the rounding mode is `Exact` only if the square is representable
// with that many bits.
pub fn exhaustive_big_exponent_float_unsigned_rounding_mode_triple_gen_var_2()
-> It<(BigExponentFloat, u64, RoundingMode)> {
    reshape_2_1_to_3(Box::new(
        lex_pairs(
            exhaustive_pairs_big_tiny(
                exhaustive_big_exponent_floats(),
                exhaustive_positive_primitive_ints(),
            ),
            exhaustive_rounding_modes(),
        )
        .filter(|&((ref x, p), rm)| big_exponent_float_square_prec_round_valid(x, p, rm)),
    ))
}

// The unsigned is positive, and the rounding mode is `Exact` only if the reciprocal is
// representable with that many bits.
pub fn exhaustive_big_exponent_float_unsigned_rounding_mode_triple_gen_var_3()
-> It<(BigExponentFloat, u64, RoundingMode)> {
    reshape_2_1_to_3(Box::new(
        lex_pairs(
            exhaustive_pairs_big_tiny(
                exhaustive_big_exponent_floats(),
                exhaustive_positive_primitive_ints(),
            ),
            exhaustive_rounding_modes(),
        )
        .filter(|&((ref x, p), rm)| big_exponent_float_reciprocal_prec_round_valid(x, p, rm)),
    ))
}

// The unsigned is positive, and the rounding mode is `Exact` only if the square root is
// representable with that many bits.
pub fn exhaustive_big_exponent_float_unsigned_rounding_mode_triple_gen_var_4()
-> It<(BigExponentFloat, u64, RoundingMode)> {
    reshape_2_1_to_3(Box::new(
        lex_pairs(
            exhaustive_pairs_big_tiny(
                exhaustive_big_exponent_floats(),
                exhaustive_positive_primitive_ints(),
            ),
            exhaustive_rounding_modes(),
        )
        .filter(|&((ref x, p), rm)| big_exponent_float_sqrt_prec_round_valid(x, p, rm)),
    ))
}

// The unsigned is positive, and the rounding mode is not `Exact`.
pub fn exhaustive_big_exponent_float_unsigned_rounding_mode_triple_gen_var_7()
-> It<(BigExponentFloat, u64, RoundingMode)> {
    reshape_2_1_to_3(Box::new(
        lex_pairs(
            exhaustive_pairs_big_tiny(
                exhaustive_big_exponent_floats(),
                exhaustive_positive_primitive_ints(),
            ),
            exhaustive_rounding_modes(),
        )
        .filter(|&((ref x, p), rm)| big_exponent_float_round_to_integer_prec_round_valid(x, p, rm)),
    ))
}

// The unsigned is positive, and the rounding mode is `Exact` only if the fractional part is
// representable with that many bits.
pub fn exhaustive_big_exponent_float_unsigned_rounding_mode_triple_gen_var_8()
-> It<(BigExponentFloat, u64, RoundingMode)> {
    reshape_2_1_to_3(Box::new(
        lex_pairs(
            exhaustive_pairs_big_tiny(
                exhaustive_big_exponent_floats(),
                exhaustive_positive_primitive_ints(),
            ),
            exhaustive_rounding_modes(),
        )
        .filter(|&((ref x, p), rm)| big_exponent_float_fractional_part_prec_round_valid(x, p, rm)),
    ))
}

// The unsigned is positive, the rounding mode is `Exact` only if $e^x$ is representable with that
// many bits, and the exponent is at most 2^10.
pub fn exhaustive_big_exponent_float_unsigned_rounding_mode_triple_gen_var_9()
-> It<(BigExponentFloat, u64, RoundingMode)> {
    reshape_2_1_to_3(Box::new(
        lex_pairs(
            exhaustive_pairs_big_tiny(
                exhaustive_big_exponent_floats(),
                exhaustive_positive_primitive_ints(),
            ),
            exhaustive_rounding_modes(),
        )
        .filter(|&((ref x, p), rm)| big_exponent_float_exp_prec_round_valid(x, p, rm)),
    ))
}

// The rounding mode is `Exact` only if the argument is zero or not finite.
pub fn exhaustive_big_exponent_float_unsigned_rounding_mode_triple_gen_var_22()
-> It<(BigExponentFloat, u64, RoundingMode)> {
    reshape_2_1_to_3(Box::new(
        lex_pairs(
            exhaustive_pairs_big_tiny(
                exhaustive_big_exponent_floats(),
                exhaustive_positive_primitive_ints(),
            ),
            exhaustive_rounding_modes(),
        )
        .filter(|&((ref x, p), rm)| {
            big_exponent_float_trig_with_period_prec_round_valid(x, 2, p, rm)
        }),
    ))
}

// The rounding mode is `Exact` only if the argument is zero or not finite, and the exponent is at
// most 2^16.
pub fn exhaustive_big_exponent_float_unsigned_rounding_mode_triple_gen_var_21()
-> It<(BigExponentFloat, u64, RoundingMode)> {
    reshape_2_1_to_3(Box::new(
        lex_pairs(
            exhaustive_pairs_big_tiny(
                exhaustive_big_exponent_floats(),
                exhaustive_positive_primitive_ints(),
            ),
            exhaustive_rounding_modes(),
        )
        .filter(|&((ref x, p), rm)| big_exponent_float_trig_prec_round_valid(x, p, rm)),
    ))
}

// The unsigned is positive, the rounding mode is `Exact` only if $e^x-1$ is representable with that
// many bits, and the exponent is at most 2^10.
pub fn exhaustive_big_exponent_float_unsigned_rounding_mode_triple_gen_var_10()
-> It<(BigExponentFloat, u64, RoundingMode)> {
    reshape_2_1_to_3(Box::new(
        lex_pairs(
            exhaustive_pairs_big_tiny(
                exhaustive_big_exponent_floats(),
                exhaustive_positive_primitive_ints(),
            ),
            exhaustive_rounding_modes(),
        )
        .filter(|&((ref x, p), rm)| big_exponent_float_exp_x_minus_1_prec_round_valid(x, p, rm)),
    ))
}

// The unsigned is positive, the rounding mode is `Exact` only if $2^x$ is representable with that
// many bits, and the exponent is at most 2^10.
pub fn exhaustive_big_exponent_float_unsigned_rounding_mode_triple_gen_var_11()
-> It<(BigExponentFloat, u64, RoundingMode)> {
    reshape_2_1_to_3(Box::new(
        lex_pairs(
            exhaustive_pairs_big_tiny(
                exhaustive_big_exponent_floats(),
                exhaustive_positive_primitive_ints(),
            ),
            exhaustive_rounding_modes(),
        )
        .filter(|&((ref x, p), rm)| big_exponent_float_power_of_2_prec_round_valid(x, p, rm)),
    ))
}

// The unsigned is positive, the rounding mode is `Exact` only if $2^x-1$ is representable with that
// many bits, and the exponent is at most 2^10.
pub fn exhaustive_big_exponent_float_unsigned_rounding_mode_triple_gen_var_12()
-> It<(BigExponentFloat, u64, RoundingMode)> {
    reshape_2_1_to_3(Box::new(
        lex_pairs(
            exhaustive_pairs_big_tiny(
                exhaustive_big_exponent_floats(),
                exhaustive_positive_primitive_ints(),
            ),
            exhaustive_rounding_modes(),
        )
        .filter(|&((ref x, p), rm)| {
            big_exponent_float_power_of_2_x_minus_1_prec_round_valid(x, p, rm)
        }),
    ))
}

// The unsigned is positive, the rounding mode is `Exact` only if $10^x$ is representable with that
// many bits, and the exponent is at most 2^10.
pub fn exhaustive_big_exponent_float_unsigned_rounding_mode_triple_gen_var_13()
-> It<(BigExponentFloat, u64, RoundingMode)> {
    reshape_2_1_to_3(Box::new(
        lex_pairs(
            exhaustive_pairs_big_tiny(
                exhaustive_big_exponent_floats(),
                exhaustive_positive_primitive_ints(),
            ),
            exhaustive_rounding_modes(),
        )
        .filter(|&((ref x, p), rm)| big_exponent_float_power_of_10_prec_round_valid(x, p, rm)),
    ))
}

// The unsigned is positive, the rounding mode is `Exact` only if $10^x-1$ is representable with
// that many bits, and the exponent is at most 2^10.
pub fn exhaustive_big_exponent_float_unsigned_rounding_mode_triple_gen_var_14()
-> It<(BigExponentFloat, u64, RoundingMode)> {
    reshape_2_1_to_3(Box::new(
        lex_pairs(
            exhaustive_pairs_big_tiny(
                exhaustive_big_exponent_floats(),
                exhaustive_positive_primitive_ints(),
            ),
            exhaustive_rounding_modes(),
        )
        .filter(|&((ref x, p), rm)| {
            big_exponent_float_power_of_10_x_minus_1_prec_round_valid(x, p, rm)
        }),
    ))
}

// The unsigned is positive, and the rounding mode is `Exact` only if $\ln x$ is representable with
// that many bits.
pub fn exhaustive_big_exponent_float_unsigned_rounding_mode_triple_gen_var_15()
-> It<(BigExponentFloat, u64, RoundingMode)> {
    reshape_2_1_to_3(Box::new(
        lex_pairs(
            exhaustive_pairs_big_tiny(
                exhaustive_big_exponent_floats(),
                exhaustive_positive_primitive_ints(),
            ),
            exhaustive_rounding_modes(),
        )
        .filter(|&((ref x, p), rm)| big_exponent_float_ln_prec_round_valid(x, p, rm)),
    ))
}

// The unsigned is positive, and the rounding mode is `Exact` only if the `BigExponentFloat` is zero
// or not finite, so that the Lambert W functions' results are exact.
pub fn exhaustive_big_exponent_float_unsigned_rounding_mode_triple_gen_var_24()
-> It<(BigExponentFloat, u64, RoundingMode)> {
    reshape_2_1_to_3(Box::new(
        lex_pairs(
            exhaustive_pairs_big_tiny(
                exhaustive_big_exponent_floats(),
                exhaustive_positive_primitive_ints(),
            ),
            exhaustive_rounding_modes(),
        )
        .filter(|&((ref x, p), rm)| big_exponent_float_lambert_w_prec_round_valid(x, p, rm)),
    ))
}

// The unsigned is positive, and the rounding mode is `Exact` only if $\ln(1+x)$ is representable
// with that many bits.
pub fn exhaustive_big_exponent_float_unsigned_rounding_mode_triple_gen_var_16()
-> It<(BigExponentFloat, u64, RoundingMode)> {
    reshape_2_1_to_3(Box::new(
        lex_pairs(
            exhaustive_pairs_big_tiny(
                exhaustive_big_exponent_floats(),
                exhaustive_positive_primitive_ints(),
            ),
            exhaustive_rounding_modes(),
        )
        .filter(|&((ref x, p), rm)| big_exponent_float_ln_1_plus_x_prec_round_valid(x, p, rm)),
    ))
}

// The unsigned is positive, and the rounding mode is `Exact` only if $\log_2 x$ is representable
// with that many bits.
pub fn exhaustive_big_exponent_float_unsigned_rounding_mode_triple_gen_var_17()
-> It<(BigExponentFloat, u64, RoundingMode)> {
    reshape_2_1_to_3(Box::new(
        lex_pairs(
            exhaustive_pairs_big_tiny(
                exhaustive_big_exponent_floats(),
                exhaustive_positive_primitive_ints(),
            ),
            exhaustive_rounding_modes(),
        )
        .filter(|&((ref x, p), rm)| big_exponent_float_log_base_2_prec_round_valid(x, p, rm)),
    ))
}

// The unsigned is positive, and the rounding mode is `Exact` only if $\log_2(1+x)$ is representable
// with that many bits.
pub fn exhaustive_big_exponent_float_unsigned_rounding_mode_triple_gen_var_18()
-> It<(BigExponentFloat, u64, RoundingMode)> {
    reshape_2_1_to_3(Box::new(
        lex_pairs(
            exhaustive_pairs_big_tiny(
                exhaustive_big_exponent_floats(),
                exhaustive_positive_primitive_ints(),
            ),
            exhaustive_rounding_modes(),
        )
        .filter(|&((ref x, p), rm)| {
            big_exponent_float_log_base_2_1_plus_x_prec_round_valid(x, p, rm)
        }),
    ))
}

// The unsigned is positive, and the rounding mode is `Exact` only if $\log_{10} x$ is representable
// with that many bits.
pub fn exhaustive_big_exponent_float_unsigned_rounding_mode_triple_gen_var_19()
-> It<(BigExponentFloat, u64, RoundingMode)> {
    reshape_2_1_to_3(Box::new(
        lex_pairs(
            exhaustive_pairs_big_tiny(
                exhaustive_big_exponent_floats(),
                exhaustive_positive_primitive_ints(),
            ),
            exhaustive_rounding_modes(),
        )
        .filter(|&((ref x, p), rm)| big_exponent_float_log_base_10_prec_round_valid(x, p, rm)),
    ))
}

// The unsigned is positive, and the rounding mode is `Exact` only if $\log_{10}(1+x)$ is
// representable with that many bits.
pub fn exhaustive_big_exponent_float_unsigned_rounding_mode_triple_gen_var_20()
-> It<(BigExponentFloat, u64, RoundingMode)> {
    reshape_2_1_to_3(Box::new(
        lex_pairs(
            exhaustive_pairs_big_tiny(
                exhaustive_big_exponent_floats(),
                exhaustive_positive_primitive_ints(),
            ),
            exhaustive_rounding_modes(),
        )
        .filter(|&((ref x, p), rm)| {
            big_exponent_float_log_base_10_1_plus_x_prec_round_valid(x, p, rm)
        }),
    ))
}

// The unsigned is positive, and the rounding mode is `Exact` only if the reciprocal square root is
// representable with that many bits.
pub fn exhaustive_big_exponent_float_unsigned_rounding_mode_triple_gen_var_5()
-> It<(BigExponentFloat, u64, RoundingMode)> {
    reshape_2_1_to_3(Box::new(
        lex_pairs(
            exhaustive_pairs_big_tiny(
                exhaustive_big_exponent_floats(),
                exhaustive_positive_primitive_ints(),
            ),
            exhaustive_rounding_modes(),
        )
        .filter(|&((ref x, p), rm)| big_exponent_float_reciprocal_sqrt_prec_round_valid(x, p, rm)),
    ))
}

// The unsigned is positive, and the rounding mode is `Exact` only if the cube root is representable
// with that many bits.
pub fn exhaustive_big_exponent_float_unsigned_rounding_mode_triple_gen_var_6()
-> It<(BigExponentFloat, u64, RoundingMode)> {
    reshape_2_1_to_3(Box::new(
        lex_pairs(
            exhaustive_pairs_big_tiny(
                exhaustive_big_exponent_floats(),
                exhaustive_positive_primitive_ints(),
            ),
            exhaustive_rounding_modes(),
        )
        .filter(|&((ref x, p), rm)| big_exponent_float_cbrt_prec_round_valid(x, p, rm)),
    ))
}

// -- (BigExponentFloat, PrimitiveUnsigned, PrimitiveUnsigned) --

// The second unsigned is positive.
pub fn exhaustive_big_exponent_float_unsigned_unsigned_triple_gen_var_1()
-> It<(BigExponentFloat, u64, u64)> {
    Box::new(exhaustive_triples(
        exhaustive_big_exponent_floats(),
        exhaustive_unsigneds(),
        exhaustive_positive_primitive_ints(),
    ))
}

// -- (BigExponentFloat, PrimitiveUnsigned, PrimitiveUnsigned, RoundingMode) --

// The second unsigned is positive, and the rounding mode is `Exact` only if the root is
// representable with that many bits.
pub fn exhaustive_big_exponent_float_unsigned_unsigned_rounding_mode_quadruple_gen_var_1()
-> It<(BigExponentFloat, u64, u64, RoundingMode)> {
    Box::new(
        lex_pairs(
            exhaustive_triples(
                exhaustive_big_exponent_floats(),
                exhaustive_unsigneds(),
                exhaustive_positive_primitive_ints(),
            ),
            exhaustive_rounding_modes(),
        )
        .map(|((x, k, p), rm)| (x, k, p, rm))
        .filter(|(x, k, p, rm)| {
            big_exponent_float_root_prec_round_valid(x, i128::from(*k), *p, *rm)
        }),
    )
}

// The second unsigned is positive, and the rounding mode is `Exact` only if the power is
// representable with that many bits.
pub fn exhaustive_big_exponent_float_unsigned_unsigned_rounding_mode_quadruple_gen_var_2()
-> It<(BigExponentFloat, u64, u64, RoundingMode)> {
    Box::new(
        lex_pairs(
            exhaustive_triples(
                exhaustive_big_exponent_floats(),
                exhaustive_unsigneds(),
                exhaustive_positive_primitive_ints(),
            ),
            exhaustive_rounding_modes(),
        )
        .map(|((x, k, p), rm)| (x, k, p, rm))
        .filter(|(x, k, p, rm)| {
            big_exponent_float_pow_prec_round_valid(x, &Integer::from(*k), *p, *rm)
        }),
    )
}

// The second unsigned is positive, and the rounding mode is `Exact` only if the remainder is
// representable with that many bits.
pub fn exhaustive_big_exponent_float_unsigned_unsigned_rounding_mode_quadruple_gen_var_3()
-> It<(BigExponentFloat, u64, u64, RoundingMode)> {
    Box::new(
        lex_pairs(
            exhaustive_triples(
                exhaustive_big_exponent_floats(),
                exhaustive_unsigneds(),
                exhaustive_positive_primitive_ints(),
            ),
            exhaustive_rounding_modes(),
        )
        .map(|((x, k, p), rm)| (x, k, p, rm))
        .filter(|(x, k, p, rm)| big_exponent_float_rem_unsigned_prec_round_valid(x, *k, *p, *rm)),
    )
}

// The rounding mode is `Exact` only if the result of `BigExponentFloat::log_base_prec_round` is
// exact.
pub fn exhaustive_big_exponent_float_unsigned_unsigned_rounding_mode_quadruple_gen_var_4()
-> It<(BigExponentFloat, u64, u64, RoundingMode)> {
    Box::new(
        lex_pairs(
            exhaustive_triples(
                exhaustive_big_exponent_floats(),
                exhaustive_unsigneds(),
                exhaustive_positive_primitive_ints(),
            ),
            exhaustive_rounding_modes(),
        )
        .map(|((x, k, p), rm)| (x, k, p, rm))
        .filter(|(x, k, p, rm)| big_exponent_float_log_base_prec_round_valid(x, *k, *p, *rm)),
    )
}

// The rounding mode is `Exact` only if the argument is zero or not finite, or the unsigned u is 0.
pub fn exhaustive_big_exponent_float_unsigned_unsigned_rounding_mode_quadruple_gen_var_8()
-> It<(BigExponentFloat, u64, u64, RoundingMode)> {
    Box::new(
        lex_pairs(
            exhaustive_triples(
                exhaustive_big_exponent_floats(),
                exhaustive_unsigneds(),
                exhaustive_positive_primitive_ints(),
            ),
            exhaustive_rounding_modes(),
        )
        .map(|((x, k, p), rm)| (x, k, p, rm))
        .filter(|(x, u, p, rm)| {
            big_exponent_float_trig_with_period_prec_round_valid(x, *u, *p, *rm)
        }),
    )
}

// The rounding mode is `Exact` only if the result of
// `BigExponentFloat::log_base_1_plus_x_prec_round` is exact.
pub fn exhaustive_big_exponent_float_unsigned_unsigned_rounding_mode_quadruple_gen_var_5()
-> It<(BigExponentFloat, u64, u64, RoundingMode)> {
    Box::new(
        lex_pairs(
            exhaustive_triples(
                exhaustive_big_exponent_floats(),
                exhaustive_unsigneds(),
                exhaustive_positive_primitive_ints(),
            ),
            exhaustive_rounding_modes(),
        )
        .map(|((x, k, p), rm)| (x, k, p, rm))
        .filter(|(x, k, p, rm)| {
            big_exponent_float_log_base_1_plus_x_prec_round_valid(x, *k, *p, *rm)
        }),
    )
}

// -- (BigExponentFloat, PrimitiveSigned, PrimitiveUnsigned) --

// The unsigned is positive.
pub fn exhaustive_big_exponent_float_signed_unsigned_triple_gen_var_1()
-> It<(BigExponentFloat, i64, u64)> {
    Box::new(exhaustive_triples(
        exhaustive_big_exponent_floats(),
        exhaustive_signeds(),
        exhaustive_positive_primitive_ints(),
    ))
}

// -- (BigExponentFloat, PrimitiveSigned, PrimitiveUnsigned, RoundingMode) --

// The unsigned is positive, and the rounding mode is `Exact` only if the root is representable with
// that many bits.
pub fn exhaustive_big_exponent_float_signed_unsigned_rounding_mode_quadruple_gen_var_1()
-> It<(BigExponentFloat, i64, u64, RoundingMode)> {
    Box::new(
        lex_pairs(
            exhaustive_triples(
                exhaustive_big_exponent_floats(),
                exhaustive_signeds(),
                exhaustive_positive_primitive_ints(),
            ),
            exhaustive_rounding_modes(),
        )
        .map(|((x, k, p), rm)| (x, k, p, rm))
        .filter(|(x, k, p, rm)| {
            big_exponent_float_root_prec_round_valid(x, i128::from(*k), *p, *rm)
        }),
    )
}

// The unsigned is positive, and the rounding mode is `Exact` only if the power is representable
// with that many bits.
pub fn exhaustive_big_exponent_float_signed_unsigned_rounding_mode_quadruple_gen_var_2()
-> It<(BigExponentFloat, i64, u64, RoundingMode)> {
    Box::new(
        lex_pairs(
            exhaustive_triples(
                exhaustive_big_exponent_floats(),
                exhaustive_signeds(),
                exhaustive_positive_primitive_ints(),
            ),
            exhaustive_rounding_modes(),
        )
        .map(|((x, k, p), rm)| (x, k, p, rm))
        .filter(|(x, k, p, rm)| {
            big_exponent_float_pow_prec_round_valid(x, &Integer::from(*k), *p, *rm)
        }),
    )
}

// The signed is nonzero, the unsigned is positive, and the rounding mode is `Exact` only if
// $\log_{2^k} x$ is representable with that many bits.
pub fn exhaustive_big_exponent_float_signed_unsigned_rounding_mode_quadruple_gen_var_3()
-> It<(BigExponentFloat, i64, u64, RoundingMode)> {
    Box::new(
        lex_pairs(
            exhaustive_triples(
                exhaustive_big_exponent_floats(),
                exhaustive_signeds(),
                exhaustive_positive_primitive_ints(),
            ),
            exhaustive_rounding_modes(),
        )
        .map(|((x, k, p), rm)| (x, k, p, rm))
        .filter(|(x, k, p, rm)| {
            big_exponent_float_log_base_power_of_2_prec_round_valid(x, *k, *p, *rm)
        }),
    )
}

// The signed is nonzero, the unsigned is positive, and the rounding mode is `Exact` only if
// $\log_{2^k}(1+x)$ is representable with that many bits.
pub fn exhaustive_big_exponent_float_signed_unsigned_rounding_mode_quadruple_gen_var_4()
-> It<(BigExponentFloat, i64, u64, RoundingMode)> {
    Box::new(
        lex_pairs(
            exhaustive_triples(
                exhaustive_big_exponent_floats(),
                exhaustive_signeds(),
                exhaustive_positive_primitive_ints(),
            ),
            exhaustive_rounding_modes(),
        )
        .map(|((x, k, p), rm)| (x, k, p, rm))
        .filter(|(x, k, p, rm)| {
            big_exponent_float_log_base_power_of_2_1_plus_x_prec_round_valid(x, *k, *p, *rm)
        }),
    )
}

// The rounding mode is `Exact` only if the result of `BigExponentFloat::compound_prec_round` is
// exact.
pub fn exhaustive_big_exponent_float_signed_unsigned_rounding_mode_quadruple_gen_var_5()
-> It<(BigExponentFloat, i64, u64, RoundingMode)> {
    Box::new(
        lex_pairs(
            exhaustive_triples(
                exhaustive_big_exponent_floats(),
                exhaustive_signeds(),
                exhaustive_positive_primitive_ints(),
            ),
            exhaustive_rounding_modes(),
        )
        .map(|((x, k, p), rm)| (x, k, p, rm))
        .filter(|(x, k, p, rm)| big_exponent_float_compound_prec_round_valid(x, *k, *p, *rm)),
    )
}

// -- (BigExponentFloat, Integer, PrimitiveUnsigned) --

// The unsigned is positive.
pub fn exhaustive_big_exponent_float_integer_unsigned_triple_gen_var_1()
-> It<(BigExponentFloat, Integer, u64)> {
    Box::new(exhaustive_triples(
        exhaustive_big_exponent_floats(),
        exhaustive_integers(),
        exhaustive_positive_primitive_ints(),
    ))
}

// -- (BigExponentFloat, Integer, PrimitiveUnsigned, RoundingMode) --

// The unsigned is positive, and the rounding mode is `Exact` only if the power is representable
// with that many bits.
pub fn exhaustive_big_exponent_float_integer_unsigned_rounding_mode_quadruple_gen_var_1()
-> It<(BigExponentFloat, Integer, u64, RoundingMode)> {
    Box::new(
        lex_pairs(
            exhaustive_triples(
                exhaustive_big_exponent_floats(),
                exhaustive_integers(),
                exhaustive_positive_primitive_ints(),
            ),
            exhaustive_rounding_modes(),
        )
        .map(|((x, k, p), rm)| (x, k, p, rm))
        .filter(|(x, k, p, rm)| big_exponent_float_pow_prec_round_valid(x, k, *p, *rm)),
    )
}

// -- (BigExponentFloat, BigExponentFloat, PrimitiveUnsigned) --

// The unsigned is positive.
pub fn exhaustive_big_exponent_float_big_exponent_float_unsigned_triple_gen_var_1()
-> It<(BigExponentFloat, BigExponentFloat, u64)> {
    Box::new(
        exhaustive_pairs_big_tiny(
            exhaustive_pairs_from_single(exhaustive_big_exponent_floats()),
            exhaustive_positive_primitive_ints(),
        )
        .map(|((x, y), p)| (x, y, p)),
    )
}

// -- (BigExponentFloat, BigExponentFloat, PrimitiveUnsigned, RoundingMode) --

// Whether rounding the sum of two `BigExponentFloat`s to `p` bits with `rm` is valid: `Exact` is
// allowed only when the sum is representable with `p` bits. Decided by the kernel-free
// implementation, so that the kernels are not used to choose their own test inputs.
pub fn big_exponent_float_add_prec_round_valid(
    x: &BigExponentFloat,
    y: &BigExponentFloat,
    p: u64,
    rm: RoundingMode,
) -> bool {
    rm != Exact || add_prec_round_generic(x, y, false, p, Floor).1 == Equal
}

// Like `add_prec_round_valid`, for the difference.
pub fn big_exponent_float_sub_prec_round_valid(
    x: &BigExponentFloat,
    y: &BigExponentFloat,
    p: u64,
    rm: RoundingMode,
) -> bool {
    rm != Exact || add_prec_round_generic(x, y, true, p, Floor).1 == Equal
}

// Like `add_prec_round_valid`, for the product.
pub fn big_exponent_float_mul_prec_round_valid(
    x: &BigExponentFloat,
    y: &BigExponentFloat,
    p: u64,
    rm: RoundingMode,
) -> bool {
    rm != Exact || mul_prec_round_generic(x, y, p, Floor).1 == Equal
}

// Like `add_prec_round_valid`, for the quotient.
pub fn big_exponent_float_div_prec_round_valid(
    x: &BigExponentFloat,
    y: &BigExponentFloat,
    p: u64,
    rm: RoundingMode,
) -> bool {
    rm != Exact || div_prec_round_generic(x, y, p, Floor).1 == Equal
}

// Like `add_prec_round_valid`, for the square of one `BigExponentFloat`.
pub fn big_exponent_float_square_prec_round_valid(
    x: &BigExponentFloat,
    p: u64,
    rm: RoundingMode,
) -> bool {
    rm != Exact || square_prec_round_generic(x, p, Floor).1 == Equal
}

// Like `add_prec_round_valid`, for the reciprocal of a `BigExponentFloat`.
pub fn big_exponent_float_reciprocal_prec_round_valid(
    x: &BigExponentFloat,
    p: u64,
    rm: RoundingMode,
) -> bool {
    rm != Exact || reciprocal_prec_round_generic(x, p, Floor).1 == Equal
}

// Like `add_prec_round_valid`, for the square root of a `BigExponentFloat`.
pub fn big_exponent_float_sqrt_prec_round_valid(
    x: &BigExponentFloat,
    p: u64,
    rm: RoundingMode,
) -> bool {
    rm != Exact || sqrt_prec_round_generic(x, p, Floor).1 == Equal
}

// Like `add_prec_round_valid`, for the average of two `BigExponentFloat`s.
pub fn big_exponent_float_average_prec_round_valid(
    x: &BigExponentFloat,
    y: &BigExponentFloat,
    p: u64,
    rm: RoundingMode,
) -> bool {
    rm != Exact || x.average_prec_round_ref_ref(y, p, Floor).1 == Equal
}

// Like `add_prec_round_valid`, for the positive difference of two `BigExponentFloat`s.
pub fn big_exponent_float_positive_difference_prec_round_valid(
    x: &BigExponentFloat,
    y: &BigExponentFloat,
    p: u64,
    rm: RoundingMode,
) -> bool {
    rm != Exact || x.positive_difference_prec_round_ref_ref(y, p, Floor).1 == Equal
}

// Like `add_prec_round_valid`, for the remainder of two `BigExponentFloat`s.
pub fn big_exponent_float_rem_prec_round_valid(
    x: &BigExponentFloat,
    y: &BigExponentFloat,
    p: u64,
    rm: RoundingMode,
) -> bool {
    rm != Exact || x.rem_prec_round_ref_ref(y, p, Floor).1 == Equal
}

// Like `add_prec_round_valid`, for the IEEE remainder of two `BigExponentFloat`s.
pub fn big_exponent_float_ieee_remainder_prec_round_valid(
    x: &BigExponentFloat,
    y: &BigExponentFloat,
    p: u64,
    rm: RoundingMode,
) -> bool {
    rm != Exact || x.ieee_remainder_prec_round_ref_ref(y, p, Floor).1 == Equal
}

// Whether `BigExponentFloat::round_to_integer_prec_round(x, p, rm)` is valid: `rm` is not `Exact`.
pub fn big_exponent_float_round_to_integer_prec_round_valid(
    _x: &BigExponentFloat,
    _p: u64,
    rm: RoundingMode,
) -> bool {
    rm != Exact
}

// Like `add_prec_round_valid`, for the fractional part of a `BigExponentFloat`.
pub fn big_exponent_float_fractional_part_prec_round_valid(
    x: &BigExponentFloat,
    p: u64,
    rm: RoundingMode,
) -> bool {
    rm != Exact || x.fractional_part_prec_round_ref(p, Floor).1 == Equal
}

// Like `add_prec_round_valid`, for the reciprocal square root of a `BigExponentFloat`.
pub fn big_exponent_float_reciprocal_sqrt_prec_round_valid(
    x: &BigExponentFloat,
    p: u64,
    rm: RoundingMode,
) -> bool {
    rm != Exact || reciprocal_sqrt_prec_round_generic(x, p, Floor).1 == Equal
}

// Like `add_prec_round_valid`, for the cube root of a `BigExponentFloat`.
pub fn big_exponent_float_cbrt_prec_round_valid(
    x: &BigExponentFloat,
    p: u64,
    rm: RoundingMode,
) -> bool {
    rm != Exact || root_prec_round_generic(x, 3, p, Floor).1 == Equal
}

// Like `add_prec_round_valid`, for the `k`th root of a `BigExponentFloat`.
pub fn big_exponent_float_root_prec_round_valid(
    x: &BigExponentFloat,
    k: i128,
    p: u64,
    rm: RoundingMode,
) -> bool {
    rm != Exact || root_prec_round_generic(x, k, p, Floor).1 == Equal
}

// Like `add_prec_round_valid`, for the `n`th power of a `BigExponentFloat`.
pub fn big_exponent_float_pow_prec_round_valid(
    x: &BigExponentFloat,
    n: &Integer,
    p: u64,
    rm: RoundingMode,
) -> bool {
    rm != Exact || pow_prec_round_float_kernels(x, n, p, Floor).1 == Equal
}

// Like `add_prec_round_valid`, for the hypotenuse of two `BigExponentFloat`s.
pub fn big_exponent_float_hypot_prec_round_valid(
    x: &BigExponentFloat,
    y: &BigExponentFloat,
    p: u64,
    rm: RoundingMode,
) -> bool {
    rm != Exact || hypot_prec_round_generic(x, y, p, Floor).1 == Equal
}

// Whether rounding either of two `BigExponentFloat`s to `p` bits with `rm` is valid: `Exact` is
// allowed only when both are representable with `p` bits.
pub fn round_pair_to_prec_round_valid(
    x: &BigExponentFloat,
    y: &BigExponentFloat,
    p: u64,
    rm: RoundingMode,
) -> bool {
    round_to_prec_round_valid(x, p, rm) && round_to_prec_round_valid(y, p, rm)
}

// The unsigned is positive, and the rounding mode is `Exact` only if rounding either
// `BigExponentFloat` is exact.
pub fn exhaustive_big_exponent_float_big_exponent_float_unsigned_rounding_mode_quadruple_gen_var_1()
-> It<(BigExponentFloat, BigExponentFloat, u64, RoundingMode)> {
    Box::new(
        lex_pairs(
            exhaustive_pairs_big_tiny(
                exhaustive_pairs_from_single(exhaustive_big_exponent_floats()),
                exhaustive_positive_primitive_ints(),
            ),
            exhaustive_rounding_modes(),
        )
        .map(|(((x, y), p), rm)| (x, y, p, rm))
        .filter(|(x, y, p, rm)| round_pair_to_prec_round_valid(x, y, *p, *rm)),
    )
}

// The unsigned is positive, and the rounding mode is `Exact` only if the sum is representable with
// that many bits.
pub fn exhaustive_big_exponent_float_big_exponent_float_unsigned_rounding_mode_quadruple_gen_var_2()
-> It<(BigExponentFloat, BigExponentFloat, u64, RoundingMode)> {
    Box::new(
        lex_pairs(
            exhaustive_pairs_big_tiny(
                exhaustive_pairs_from_single(exhaustive_big_exponent_floats()),
                exhaustive_positive_primitive_ints(),
            ),
            exhaustive_rounding_modes(),
        )
        .map(|(((x, y), p), rm)| (x, y, p, rm))
        .filter(|(x, y, p, rm)| big_exponent_float_add_prec_round_valid(x, y, *p, *rm)),
    )
}

// The unsigned is positive, and the rounding mode is `Exact` only if the difference is
// representable with that many bits.
pub fn exhaustive_big_exponent_float_big_exponent_float_unsigned_rounding_mode_quadruple_gen_var_3()
-> It<(BigExponentFloat, BigExponentFloat, u64, RoundingMode)> {
    Box::new(
        lex_pairs(
            exhaustive_pairs_big_tiny(
                exhaustive_pairs_from_single(exhaustive_big_exponent_floats()),
                exhaustive_positive_primitive_ints(),
            ),
            exhaustive_rounding_modes(),
        )
        .map(|(((x, y), p), rm)| (x, y, p, rm))
        .filter(|(x, y, p, rm)| big_exponent_float_sub_prec_round_valid(x, y, *p, *rm)),
    )
}

// The unsigned is positive, and the rounding mode is `Exact` only if the product is representable
// with that many bits.
pub fn exhaustive_big_exponent_float_big_exponent_float_unsigned_rounding_mode_quadruple_gen_var_4()
-> It<(BigExponentFloat, BigExponentFloat, u64, RoundingMode)> {
    Box::new(
        lex_pairs(
            exhaustive_pairs_big_tiny(
                exhaustive_pairs_from_single(exhaustive_big_exponent_floats()),
                exhaustive_positive_primitive_ints(),
            ),
            exhaustive_rounding_modes(),
        )
        .map(|(((x, y), p), rm)| (x, y, p, rm))
        .filter(|(x, y, p, rm)| big_exponent_float_mul_prec_round_valid(x, y, *p, *rm)),
    )
}

// The unsigned is positive, and the rounding mode is `Exact` only if the quotient is representable
// with that many bits.
pub fn exhaustive_big_exponent_float_big_exponent_float_unsigned_rounding_mode_quadruple_gen_var_5()
-> It<(BigExponentFloat, BigExponentFloat, u64, RoundingMode)> {
    Box::new(
        lex_pairs(
            exhaustive_pairs_big_tiny(
                exhaustive_pairs_from_single(exhaustive_big_exponent_floats()),
                exhaustive_positive_primitive_ints(),
            ),
            exhaustive_rounding_modes(),
        )
        .map(|(((x, y), p), rm)| (x, y, p, rm))
        .filter(|(x, y, p, rm)| big_exponent_float_div_prec_round_valid(x, y, *p, *rm)),
    )
}

// The unsigned is positive, and the rounding mode is `Exact` only if the average is representable
// with that many bits.
pub fn exhaustive_big_exponent_float_big_exponent_float_unsigned_rounding_mode_quadruple_gen_var_7()
-> It<(BigExponentFloat, BigExponentFloat, u64, RoundingMode)> {
    Box::new(
        lex_pairs(
            exhaustive_pairs_big_tiny(
                exhaustive_pairs_from_single(exhaustive_big_exponent_floats()),
                exhaustive_positive_primitive_ints(),
            ),
            exhaustive_rounding_modes(),
        )
        .map(|(((x, y), p), rm)| (x, y, p, rm))
        .filter(|(x, y, p, rm)| big_exponent_float_average_prec_round_valid(x, y, *p, *rm)),
    )
}

// The unsigned is positive, and the rounding mode is `Exact` only if the positive difference is
// representable with that many bits.
pub fn exhaustive_big_exponent_float_big_exponent_float_unsigned_rounding_mode_quadruple_gen_var_8()
-> It<(BigExponentFloat, BigExponentFloat, u64, RoundingMode)> {
    Box::new(
        lex_pairs(
            exhaustive_pairs_big_tiny(
                exhaustive_pairs_from_single(exhaustive_big_exponent_floats()),
                exhaustive_positive_primitive_ints(),
            ),
            exhaustive_rounding_modes(),
        )
        .map(|(((x, y), p), rm)| (x, y, p, rm))
        .filter(|(x, y, p, rm)| {
            big_exponent_float_positive_difference_prec_round_valid(x, y, *p, *rm)
        }),
    )
}

// The unsigned is positive, and the rounding mode is `Exact` only if the remainder is representable
// with that many bits.
pub fn exhaustive_big_exponent_float_big_exponent_float_unsigned_rounding_mode_quadruple_gen_var_9()
-> It<(BigExponentFloat, BigExponentFloat, u64, RoundingMode)> {
    Box::new(
        lex_pairs(
            exhaustive_pairs_big_tiny(
                exhaustive_pairs_from_single(exhaustive_big_exponent_floats()),
                exhaustive_positive_primitive_ints(),
            ),
            exhaustive_rounding_modes(),
        )
        .map(|(((x, y), p), rm)| (x, y, p, rm))
        .filter(|(x, y, p, rm)| big_exponent_float_rem_prec_round_valid(x, y, *p, *rm)),
    )
}

// The unsigned is positive, and the rounding mode is `Exact` only if the IEEE remainder is
// representable with that many bits.
pub fn exhaustive_big_exponent_float_big_exponent_float_unsigned_rounding_mode_quadruple_gen_var_10()
-> It<(BigExponentFloat, BigExponentFloat, u64, RoundingMode)> {
    Box::new(
        lex_pairs(
            exhaustive_pairs_big_tiny(
                exhaustive_pairs_from_single(exhaustive_big_exponent_floats()),
                exhaustive_positive_primitive_ints(),
            ),
            exhaustive_rounding_modes(),
        )
        .map(|(((x, y), p), rm)| (x, y, p, rm))
        .filter(|(x, y, p, rm)| big_exponent_float_ieee_remainder_prec_round_valid(x, y, *p, *rm)),
    )
}

// The rounding mode is `Exact` only if the result of
// `BigExponentFloat::log_base_big_exponent_float_base_prec_round` is exact.
pub fn exhaustive_big_exponent_float_big_exponent_float_unsigned_rounding_mode_quadruple_gen_var_11()
-> It<(BigExponentFloat, BigExponentFloat, u64, RoundingMode)> {
    Box::new(
        lex_pairs(
            exhaustive_pairs_big_tiny(
                exhaustive_pairs_from_single(exhaustive_big_exponent_floats()),
                exhaustive_positive_primitive_ints(),
            ),
            exhaustive_rounding_modes(),
        )
        .map(|(((x, y), p), rm)| (x, y, p, rm))
        .filter(|(x, y, p, rm)| {
            big_exponent_float_log_base_big_exponent_float_base_prec_round_valid(x, y, *p, *rm)
        }),
    )
}

// The rounding mode is `Exact` only if the result of
// `BigExponentFloat::log_base_big_exponent_float_base_1_plus_x_prec_round` is exact.
pub fn exhaustive_big_exponent_float_big_exponent_float_unsigned_rounding_mode_quadruple_gen_var_12()
-> It<(BigExponentFloat, BigExponentFloat, u64, RoundingMode)> {
    Box::new(
        lex_pairs(
            exhaustive_pairs_big_tiny(
                exhaustive_pairs_from_single(exhaustive_big_exponent_floats()),
                exhaustive_positive_primitive_ints(),
            ),
            exhaustive_rounding_modes(),
        )
        .map(|(((x, y), p), rm)| (x, y, p, rm))
        .filter(|(x, y, p, rm)| {
            big_exponent_float_log_base_big_exponent_float_base_1_plus_x_prec_round_valid(
                x, y, *p, *rm,
            )
        }),
    )
}

// The rounding mode is `Exact` only if the result of `BigExponentFloat::agm_prec_round` is exact.
pub fn exhaustive_big_exponent_float_big_exponent_float_unsigned_rounding_mode_quadruple_gen_var_15()
-> It<(BigExponentFloat, BigExponentFloat, u64, RoundingMode)> {
    Box::new(
        lex_pairs(
            exhaustive_pairs_big_tiny(
                exhaustive_pairs_from_single(exhaustive_big_exponent_floats()),
                exhaustive_positive_primitive_ints(),
            ),
            exhaustive_rounding_modes(),
        )
        .map(|(((x, y), p), rm)| (x, y, p, rm))
        .filter(|(x, y, p, rm)| big_exponent_float_agm_prec_round_valid(x, y, *p, *rm)),
    )
}

// The unsigned is positive, and the rounding mode is `Exact` only if the hypotenuse is
// representable with that many bits.
pub fn exhaustive_big_exponent_float_big_exponent_float_unsigned_rounding_mode_quadruple_gen_var_6()
-> It<(BigExponentFloat, BigExponentFloat, u64, RoundingMode)> {
    Box::new(
        lex_pairs(
            exhaustive_pairs_big_tiny(
                exhaustive_pairs_from_single(exhaustive_big_exponent_floats()),
                exhaustive_positive_primitive_ints(),
            ),
            exhaustive_rounding_modes(),
        )
        .map(|(((x, y), p), rm)| (x, y, p, rm))
        .filter(|(x, y, p, rm)| big_exponent_float_hypot_prec_round_valid(x, y, *p, *rm)),
    )
}

// -- (BigExponentFloat, Rational, PrimitiveUnsigned) --

// The unsigned is positive.
pub fn exhaustive_big_exponent_float_rational_unsigned_triple_gen_var_1()
-> It<(BigExponentFloat, Rational, u64)> {
    Box::new(
        exhaustive_pairs_big_tiny(
            exhaustive_pairs(exhaustive_big_exponent_floats(), exhaustive_rationals()),
            exhaustive_positive_primitive_ints(),
        )
        .map(|((x, y), p)| (x, y, p)),
    )
}

// -- (BigExponentFloat, Rational, PrimitiveUnsigned, RoundingMode) --

// Whether rounding a `BigExponentFloat` or a `Rational` to `p` bits with `rm` is valid: `Exact` is
// allowed only when both are representable with `p` bits.
pub fn round_big_exponent_float_and_rational_to_prec_round_valid(
    x: &BigExponentFloat,
    y: &Rational,
    p: u64,
    rm: RoundingMode,
) -> bool {
    round_to_prec_round_valid(x, p, rm)
        && (rm != Exact
            || BigExponentFloat::try_from(y).is_ok_and(|y| y.get_prec().is_none_or(|q| q <= p)))
}

// Whether `BigExponentFloat::add_rational_prec_round(x, y, p, rm)` is valid: `Exact` is allowed
// only when the sum is representable with `p` bits.
pub fn big_exponent_float_add_rational_prec_round_valid(
    x: &BigExponentFloat,
    y: &Rational,
    p: u64,
    rm: RoundingMode,
) -> bool {
    rm != Exact || add_rational_prec_round_generic(x, y, p, Floor).1 == Equal
}

// Whether `BigExponentFloat::sub_rational_prec_round(x, y, p, rm)` is valid: `Exact` is allowed
// only when the difference is representable with `p` bits.
pub fn big_exponent_float_sub_rational_prec_round_valid(
    x: &BigExponentFloat,
    y: &Rational,
    p: u64,
    rm: RoundingMode,
) -> bool {
    rm != Exact || sub_rational_prec_round_generic(x, y, p, Floor).1 == Equal
}

// Whether `BigExponentFloat::mul_rational_prec_round(x, y, p, rm)` is valid: `Exact` is allowed
// only when the product is representable with `p` bits.
pub fn big_exponent_float_mul_rational_prec_round_valid(
    x: &BigExponentFloat,
    y: &Rational,
    p: u64,
    rm: RoundingMode,
) -> bool {
    rm != Exact || mul_rational_prec_round_generic(x, y, p, Floor).1 == Equal
}

// Whether `BigExponentFloat::div_rational_prec_round(x, y, p, rm)` is valid: `Exact` is allowed
// only when the quotient is representable with `p` bits.
pub fn big_exponent_float_div_rational_prec_round_valid(
    x: &BigExponentFloat,
    y: &Rational,
    p: u64,
    rm: RoundingMode,
) -> bool {
    rm != Exact || div_rational_prec_round_generic(x, y, p, Floor).1 == Equal
}

// Whether `BigExponentFloat::rational_div_big_exponent_float_prec_round(y, x, p, rm)` is valid:
// `Exact` is allowed only when the quotient is representable with `p` bits.
pub fn big_exponent_float_rational_div_prec_round_valid(
    x: &BigExponentFloat,
    y: &Rational,
    p: u64,
    rm: RoundingMode,
) -> bool {
    rm != Exact || rational_div_big_exponent_float_prec_round_generic(y, x, p, Floor).1 == Equal
}

// Like `add_prec_round_valid`, for `BigExponentFloat::positive_difference_rational_prec_round`.
pub fn big_exponent_float_positive_difference_rational_prec_round_valid(
    x: &BigExponentFloat,
    y: &Rational,
    p: u64,
    rm: RoundingMode,
) -> bool {
    rm != Exact
        || x.positive_difference_rational_prec_round_ref_ref(y, p, Floor)
            .1
            == Equal
}

// Like `add_prec_round_valid`, for
// `BigExponentFloat::rational_positive_difference_big_exponent_float_prec_round(y, x, p, rm)`.
pub fn big_exponent_float_rational_positive_difference_prec_round_valid(
    x: &BigExponentFloat,
    y: &Rational,
    p: u64,
    rm: RoundingMode,
) -> bool {
    rm != Exact
        || BigExponentFloat::rational_positive_difference_big_exponent_float_prec_round_ref_ref(
            y, x, p, Floor,
        )
        .1 == Equal
}

// Like `add_prec_round_valid`, for `BigExponentFloat::rem_rational_prec_round`.
pub fn big_exponent_float_rem_rational_prec_round_valid(
    x: &BigExponentFloat,
    y: &Rational,
    p: u64,
    rm: RoundingMode,
) -> bool {
    rm != Exact || x.rem_rational_prec_round_ref_ref(y, p, Floor).1 == Equal
}

// Like `add_prec_round_valid`, for `BigExponentFloat::ieee_remainder_rational_prec_round`.
pub fn big_exponent_float_ieee_remainder_rational_prec_round_valid(
    x: &BigExponentFloat,
    y: &Rational,
    p: u64,
    rm: RoundingMode,
) -> bool {
    rm != Exact || x.ieee_remainder_rational_prec_round_ref_ref(y, p, Floor).1 == Equal
}

// Like `add_prec_round_valid`, for `BigExponentFloat::rational_rem_big_exponent_float_prec_round(y,
// x, p, rm)`.
pub fn big_exponent_float_rational_rem_prec_round_valid(
    x: &BigExponentFloat,
    y: &Rational,
    p: u64,
    rm: RoundingMode,
) -> bool {
    rm != Exact
        || BigExponentFloat::rational_rem_big_exponent_float_prec_round_ref_ref(y, x, p, Floor).1
            == Equal
}

// Like `add_prec_round_valid`, for
// `BigExponentFloat::rational_ieee_remainder_big_exponent_float_prec_round(y, x, p, rm)`.
pub fn big_exponent_float_rational_ieee_remainder_prec_round_valid(
    x: &BigExponentFloat,
    y: &Rational,
    p: u64,
    rm: RoundingMode,
) -> bool {
    rm != Exact
        || BigExponentFloat::rational_ieee_remainder_big_exponent_float_prec_round_ref_ref(
            y, x, p, Floor,
        )
        .1 == Equal
}

// Like `add_prec_round_valid`, for the remainder of a `BigExponentFloat` by a `u64`.
pub fn big_exponent_float_rem_unsigned_prec_round_valid(
    x: &BigExponentFloat,
    n: u64,
    p: u64,
    rm: RoundingMode,
) -> bool {
    rm != Exact || x.rem_unsigned_prec_round_ref(n, p, Floor).1 == Equal
}

// Whether a `BigExponentFloat` is a cheap argument for the trigonometric functions: zero, not
// finite, or with an exponent of at most 2^16 (reducing an argument with exponent e takes about e
// bits of π).
pub fn big_exponent_float_trig_argument_is_small(x: &BigExponentFloat) -> bool {
    x.get_exponent().is_none_or(|e| *e <= 65536u32)
}

// Whether `BigExponentFloat::sin_prec_round` (and the other forward trigonometric functions) may be
// called with these arguments, in a test: the argument must satisfy
// `big_exponent_float_trig_argument_is_small`, and `Exact` is allowed only when it is zero or not
// finite.
pub fn big_exponent_float_trig_prec_round_valid(
    x: &BigExponentFloat,
    _p: u64,
    rm: RoundingMode,
) -> bool {
    big_exponent_float_trig_argument_is_small(x) && (rm != Exact || !x.is_finite() || x.is_zero())
}

// Whether `BigExponentFloat::sin_with_period_prec_round` (and the other forward trigonometric
// functions with a period) may be called with these arguments, in a test: `Exact` is allowed only
// when the argument is zero or not finite, or u is 0. (The exact cases at multiples of 1/24 of a
// turn differ from function to function, and are tested separately.)
pub fn big_exponent_float_trig_with_period_prec_round_valid(
    x: &BigExponentFloat,
    u: u64,
    _p: u64,
    rm: RoundingMode,
) -> bool {
    rm != Exact || !x.is_finite() || x.is_zero() || u == 0
}

// Whether the exponent of `x`, if it has one, is at most 2^10. The exponential functions take time
// that grows with the size of x's integer part, so generators for them exclude larger exponents.
pub fn big_exponent_float_exponential_argument_is_small(x: &BigExponentFloat) -> bool {
    x.get_exponent().is_none_or(|e| *e <= 1024u32)
}

// Whether e^n - 1, for an integer n, is exactly representable with `p` bits, where e is 2 or 10;
// plain e^n if not `minus_1`.
fn integer_exponential_is_exact(base: u32, n: &Integer, p: u64, minus_1: bool) -> bool {
    if *n == 0u32 {
        return true;
    }
    if base == 2 {
        return !minus_1 || *n.unsigned_abs_ref() <= p;
    }
    // 10^n is 5^n * 2^n; 10^n - 1 is odd. Neither is representable for negative n.
    let Ok(n) = u64::try_from(n) else {
        return false;
    };
    if n > p {
        return false;
    }
    let x = if minus_1 {
        Natural::from(10u32).pow(n) - Natural::ONE
    } else {
        Natural::from(5u32).pow(n)
    };
    x.significant_bits() <= p
}

// Like `add_prec_round_valid`, for e^x, where x is a `BigExponentFloat`; also requires
// `big_exponent_float_exponential_argument_is_small`.
pub fn big_exponent_float_exp_prec_round_valid(
    x: &BigExponentFloat,
    _p: u64,
    rm: RoundingMode,
) -> bool {
    big_exponent_float_exponential_argument_is_small(x)
        && (rm != Exact || !x.is_finite() || x.is_zero())
}

// Like `add_prec_round_valid`, for e^x - 1, where x is a `BigExponentFloat`; also requires
// `big_exponent_float_exponential_argument_is_small`.
pub fn big_exponent_float_exp_x_minus_1_prec_round_valid(
    x: &BigExponentFloat,
    p: u64,
    rm: RoundingMode,
) -> bool {
    big_exponent_float_exp_prec_round_valid(x, p, rm)
}

// Like `add_prec_round_valid`, for b^x or b^x - 1, where b is 2 or 10 and x is a
// `BigExponentFloat`; also requires `big_exponent_float_exponential_argument_is_small`.
fn big_exponent_float_integer_exponential_prec_round_valid(
    base: u32,
    x: &BigExponentFloat,
    p: u64,
    rm: RoundingMode,
    minus_1: bool,
) -> bool {
    big_exponent_float_exponential_argument_is_small(x)
        && (rm != Exact
            || !x.is_finite()
            || Integer::try_from(x)
                .is_ok_and(|n| integer_exponential_is_exact(base, &n, p, minus_1)))
}

// Like `add_prec_round_valid`, for 2^x, where x is a `BigExponentFloat`; also requires
// `big_exponent_float_exponential_argument_is_small`.
pub fn big_exponent_float_power_of_2_prec_round_valid(
    x: &BigExponentFloat,
    p: u64,
    rm: RoundingMode,
) -> bool {
    big_exponent_float_integer_exponential_prec_round_valid(2, x, p, rm, false)
}

// Like `add_prec_round_valid`, for 2^x - 1, where x is a `BigExponentFloat`; also requires
// `big_exponent_float_exponential_argument_is_small`.
pub fn big_exponent_float_power_of_2_x_minus_1_prec_round_valid(
    x: &BigExponentFloat,
    p: u64,
    rm: RoundingMode,
) -> bool {
    big_exponent_float_integer_exponential_prec_round_valid(2, x, p, rm, true)
}

// Like `add_prec_round_valid`, for 10^x, where x is a `BigExponentFloat`; also requires
// `big_exponent_float_exponential_argument_is_small`.
pub fn big_exponent_float_power_of_10_prec_round_valid(
    x: &BigExponentFloat,
    p: u64,
    rm: RoundingMode,
) -> bool {
    big_exponent_float_integer_exponential_prec_round_valid(10, x, p, rm, false)
}

// Like `add_prec_round_valid`, for 10^x - 1, where x is a `BigExponentFloat`; also requires
// `big_exponent_float_exponential_argument_is_small`.
pub fn big_exponent_float_power_of_10_x_minus_1_prec_round_valid(
    x: &BigExponentFloat,
    p: u64,
    rm: RoundingMode,
) -> bool {
    big_exponent_float_integer_exponential_prec_round_valid(10, x, p, rm, true)
}

// Like `add_prec_round_valid`, for e^x or e^x - 1 with a `Rational` x, returning a
// `BigExponentFloat`.
pub fn big_exponent_float_exp_rational_prec_round_valid(
    x: &Rational,
    _p: u64,
    rm: RoundingMode,
) -> bool {
    rm != Exact || *x == 0u32
}

// Like `add_prec_round_valid`, for e^x - 1 with a `Rational` x, returning a `BigExponentFloat`.
pub fn big_exponent_float_exp_x_minus_1_rational_prec_round_valid(
    x: &Rational,
    p: u64,
    rm: RoundingMode,
) -> bool {
    big_exponent_float_exp_rational_prec_round_valid(x, p, rm)
}

// Like `add_prec_round_valid`, for 2^x with a `Rational` x, returning a `BigExponentFloat`.
pub fn big_exponent_float_power_of_2_rational_prec_round_valid(
    x: &Rational,
    p: u64,
    rm: RoundingMode,
) -> bool {
    rm != Exact || Integer::try_from(x).is_ok_and(|n| integer_exponential_is_exact(2, &n, p, false))
}

// Like `add_prec_round_valid`, for 2^x - 1 with a `Rational` x, returning a `BigExponentFloat`.
pub fn big_exponent_float_power_of_2_x_minus_1_rational_prec_round_valid(
    x: &Rational,
    p: u64,
    rm: RoundingMode,
) -> bool {
    rm != Exact || Integer::try_from(x).is_ok_and(|n| integer_exponential_is_exact(2, &n, p, true))
}

// Like `add_prec_round_valid`, for 10^x with a `Rational` x, returning a `BigExponentFloat`.
pub fn big_exponent_float_power_of_10_rational_prec_round_valid(
    x: &Rational,
    p: u64,
    rm: RoundingMode,
) -> bool {
    rm != Exact
        || Integer::try_from(x).is_ok_and(|n| integer_exponential_is_exact(10, &n, p, false))
}

// Like `add_prec_round_valid`, for 10^x - 1 with a `Rational` x, returning a `BigExponentFloat`.
pub fn big_exponent_float_power_of_10_x_minus_1_rational_prec_round_valid(
    x: &Rational,
    p: u64,
    rm: RoundingMode,
) -> bool {
    rm != Exact || Integer::try_from(x).is_ok_and(|n| integer_exponential_is_exact(10, &n, p, true))
}

// Like `add_prec_round_valid`, for the Lambert W functions of a `BigExponentFloat`, whose results
// are exact only for arguments that are zero or not finite (results outside the domain are NaN).
pub fn big_exponent_float_lambert_w_prec_round_valid(
    x: &BigExponentFloat,
    _p: u64,
    rm: RoundingMode,
) -> bool {
    rm != Exact || !x.is_finite() || x.is_zero()
}

// Like `add_prec_round_valid`, for $\ln x$, where x is a `BigExponentFloat`.
pub fn big_exponent_float_ln_prec_round_valid(
    x: &BigExponentFloat,
    p: u64,
    rm: RoundingMode,
) -> bool {
    rm != Exact || x.ln_prec_round_ref(p, Floor).1 == Equal
}

// Like `add_prec_round_valid`, for $\ln(1+x)$, where x is a `BigExponentFloat`.
pub fn big_exponent_float_ln_1_plus_x_prec_round_valid(
    x: &BigExponentFloat,
    p: u64,
    rm: RoundingMode,
) -> bool {
    rm != Exact || x.ln_1_plus_x_prec_round_ref(p, Floor).1 == Equal
}

// Like `add_prec_round_valid`, for $\log_2 x$, where x is a `BigExponentFloat`.
pub fn big_exponent_float_log_base_2_prec_round_valid(
    x: &BigExponentFloat,
    p: u64,
    rm: RoundingMode,
) -> bool {
    rm != Exact || x.log_base_2_prec_round_ref(p, Floor).1 == Equal
}

// Like `add_prec_round_valid`, for $\log_2(1+x)$, where x is a `BigExponentFloat`.
pub fn big_exponent_float_log_base_2_1_plus_x_prec_round_valid(
    x: &BigExponentFloat,
    p: u64,
    rm: RoundingMode,
) -> bool {
    rm != Exact || x.log_base_2_1_plus_x_prec_round_ref(p, Floor).1 == Equal
}

// Like `add_prec_round_valid`, for $\log_{10} x$, where x is a `BigExponentFloat`.
pub fn big_exponent_float_log_base_10_prec_round_valid(
    x: &BigExponentFloat,
    p: u64,
    rm: RoundingMode,
) -> bool {
    rm != Exact || x.log_base_10_prec_round_ref(p, Floor).1 == Equal
}

// Like `add_prec_round_valid`, for $\log_{10}(1+x)$, where x is a `BigExponentFloat`.
pub fn big_exponent_float_log_base_10_1_plus_x_prec_round_valid(
    x: &BigExponentFloat,
    p: u64,
    rm: RoundingMode,
) -> bool {
    rm != Exact || x.log_base_10_1_plus_x_prec_round_ref(p, Floor).1 == Equal
}

// Like `add_prec_round_valid`, for $\log_{2^k} x$, where x is a `BigExponentFloat` and 2^k is the
// base; also requires k to be nonzero.
pub fn big_exponent_float_log_base_power_of_2_prec_round_valid(
    x: &BigExponentFloat,
    k: i64,
    p: u64,
    rm: RoundingMode,
) -> bool {
    k != 0 && (rm != Exact || x.log_base_power_of_2_prec_round_ref(k, p, Floor).1 == Equal)
}

// Like `add_prec_round_valid`, for $\log_{2^k}(1+x)$, where x is a `BigExponentFloat` and 2^k is
// the base; also requires k to be nonzero.
pub fn big_exponent_float_log_base_power_of_2_1_plus_x_prec_round_valid(
    x: &BigExponentFloat,
    k: i64,
    p: u64,
    rm: RoundingMode,
) -> bool {
    k != 0 && (rm != Exact || x.log_base_power_of_2_1_plus_x_prec_round_ref(k, p, Floor).1 == Equal)
}

// Like `add_prec_round_valid`, for the base-b logarithm of a `BigExponentFloat` with a `u64` base;
// also requires b > 1.
pub fn big_exponent_float_log_base_prec_round_valid(
    x: &BigExponentFloat,
    b: u64,
    p: u64,
    rm: RoundingMode,
) -> bool {
    b > 1 && (rm != Exact || x.log_base_prec_round_ref(b, p, Floor).1 == Equal)
}

// Like `add_prec_round_valid`, for log_b(1 + x) with a `u64` base; also requires b > 1.
pub fn big_exponent_float_log_base_1_plus_x_prec_round_valid(
    x: &BigExponentFloat,
    b: u64,
    p: u64,
    rm: RoundingMode,
) -> bool {
    b > 1 && (rm != Exact || x.log_base_1_plus_x_prec_round_ref(b, p, Floor).1 == Equal)
}

// Like `add_prec_round_valid`, for log_b(x) with a `BigExponentFloat` base.
pub fn big_exponent_float_log_base_big_exponent_float_base_prec_round_valid(
    x: &BigExponentFloat,
    b: &BigExponentFloat,
    p: u64,
    rm: RoundingMode,
) -> bool {
    rm != Exact
        || x.log_base_big_exponent_float_base_prec_round_ref(b, p, Floor)
            .1
            == Equal
}

// Whether `BigExponentFloat::agm_prec_round` may be called with these arguments: `Exact` is allowed
// only when the result is exact, which, for finite positive arguments, happens only when they are
// equal and representable with `p` bits.
pub fn big_exponent_float_agm_prec_round_valid(
    x: &BigExponentFloat,
    y: &BigExponentFloat,
    p: u64,
    rm: RoundingMode,
) -> bool {
    rm != Exact
        || !(x.is_finite() && *x > 0u32 && y.is_finite() && *y > 0u32)
        || x == y && x.round_to_prec_round_ref(p, Floor).1 == Equal
}

// Whether `BigExponentFloat::agm_big_exponent_float_rational_prec_round` may be called with these
// arguments: `Exact` is allowed only when the result is exact, which, for a finite positive
// `BigExponentFloat` and a positive `Rational`, happens only when they are equal and representable
// with `p` bits.
pub fn big_exponent_float_agm_big_exponent_float_rational_prec_round_valid(
    x: &BigExponentFloat,
    y: &Rational,
    p: u64,
    rm: RoundingMode,
) -> bool {
    rm != Exact
        || !(x.is_finite() && *x > 0u32 && *y > 0u32)
        || *x == *y && x.round_to_prec_round_ref(p, Floor).1 == Equal
}

// Like `add_prec_round_valid`, for log_b(1 + x) with a `BigExponentFloat` base.
pub fn big_exponent_float_log_base_big_exponent_float_base_1_plus_x_prec_round_valid(
    x: &BigExponentFloat,
    b: &BigExponentFloat,
    p: u64,
    rm: RoundingMode,
) -> bool {
    rm != Exact
        || x.log_base_big_exponent_float_base_1_plus_x_prec_round_ref(b, p, Floor)
            .1
            == Equal
}

// Like `add_prec_round_valid`, for log_b(x) with a `Rational` base; also requires b > 1.
pub fn big_exponent_float_log_base_rational_base_prec_round_valid(
    x: &BigExponentFloat,
    b: &Rational,
    p: u64,
    rm: RoundingMode,
) -> bool {
    *b > 1u32 && (rm != Exact || x.log_base_rational_base_prec_round_ref(b, p, Floor).1 == Equal)
}

// Like `add_prec_round_valid`, for log_b(1 + x) with a `Rational` base; also requires b > 1.
pub fn big_exponent_float_log_base_rational_base_1_plus_x_prec_round_valid(
    x: &BigExponentFloat,
    b: &Rational,
    p: u64,
    rm: RoundingMode,
) -> bool {
    *b > 1u32
        && (rm != Exact
            || x.log_base_rational_base_1_plus_x_prec_round_ref(b, p, Floor)
                .1
                == Equal)
}

// Like `add_prec_round_valid`, for log_b(x) with a `Rational` x and a `BigExponentFloat` base.
pub fn big_exponent_float_log_base_rational_big_exponent_float_base_prec_round_valid(
    x: &Rational,
    b: &BigExponentFloat,
    p: u64,
    rm: RoundingMode,
) -> bool {
    rm != Exact
        || BigExponentFloat::log_base_rational_big_exponent_float_base_prec_round_ref(
            x, b, p, Floor,
        )
        .1 == Equal
}

// Like `add_prec_round_valid`, for (1 + x)^n with a `BigExponentFloat` x.
pub fn big_exponent_float_compound_prec_round_valid(
    x: &BigExponentFloat,
    n: i64,
    p: u64,
    rm: RoundingMode,
) -> bool {
    rm != Exact || x.compound_prec_round_ref(n, p, Floor).1 == Equal
}

// The unsigned is positive, and the rounding mode is `Exact` only if rounding either the
// `BigExponentFloat` or the `Rational` is exact.
pub fn exhaustive_big_exponent_float_rational_unsigned_rounding_mode_quadruple_gen_var_1()
-> It<(BigExponentFloat, Rational, u64, RoundingMode)> {
    Box::new(
        lex_pairs(
            exhaustive_pairs_big_tiny(
                exhaustive_pairs(exhaustive_big_exponent_floats(), exhaustive_rationals()),
                exhaustive_positive_primitive_ints(),
            ),
            exhaustive_rounding_modes(),
        )
        .map(|(((x, y), p), rm)| (x, y, p, rm))
        .filter(|(x, y, p, rm)| {
            round_big_exponent_float_and_rational_to_prec_round_valid(x, y, *p, *rm)
        }),
    )
}

// The unsigned is positive, and the rounding mode is `Exact` only if the sum is representable.
pub fn exhaustive_big_exponent_float_rational_unsigned_rounding_mode_quadruple_gen_var_2()
-> It<(BigExponentFloat, Rational, u64, RoundingMode)> {
    Box::new(
        lex_pairs(
            exhaustive_pairs_big_tiny(
                exhaustive_pairs(exhaustive_big_exponent_floats(), exhaustive_rationals()),
                exhaustive_positive_primitive_ints(),
            ),
            exhaustive_rounding_modes(),
        )
        .map(|(((x, y), p), rm)| (x, y, p, rm))
        .filter(|(x, y, p, rm)| big_exponent_float_add_rational_prec_round_valid(x, y, *p, *rm)),
    )
}

// The unsigned is positive, and the rounding mode is `Exact` only if the difference is
// representable.
pub fn exhaustive_big_exponent_float_rational_unsigned_rounding_mode_quadruple_gen_var_3()
-> It<(BigExponentFloat, Rational, u64, RoundingMode)> {
    Box::new(
        lex_pairs(
            exhaustive_pairs_big_tiny(
                exhaustive_pairs(exhaustive_big_exponent_floats(), exhaustive_rationals()),
                exhaustive_positive_primitive_ints(),
            ),
            exhaustive_rounding_modes(),
        )
        .map(|(((x, y), p), rm)| (x, y, p, rm))
        .filter(|(x, y, p, rm)| big_exponent_float_sub_rational_prec_round_valid(x, y, *p, *rm)),
    )
}

// The unsigned is positive, and the rounding mode is `Exact` only if the product is representable.
pub fn exhaustive_big_exponent_float_rational_unsigned_rounding_mode_quadruple_gen_var_4()
-> It<(BigExponentFloat, Rational, u64, RoundingMode)> {
    Box::new(
        lex_pairs(
            exhaustive_pairs_big_tiny(
                exhaustive_pairs(exhaustive_big_exponent_floats(), exhaustive_rationals()),
                exhaustive_positive_primitive_ints(),
            ),
            exhaustive_rounding_modes(),
        )
        .map(|(((x, y), p), rm)| (x, y, p, rm))
        .filter(|(x, y, p, rm)| big_exponent_float_mul_rational_prec_round_valid(x, y, *p, *rm)),
    )
}

// The unsigned is positive, and the rounding mode is `Exact` only if the quotient is representable.
pub fn exhaustive_big_exponent_float_rational_unsigned_rounding_mode_quadruple_gen_var_5()
-> It<(BigExponentFloat, Rational, u64, RoundingMode)> {
    Box::new(
        lex_pairs(
            exhaustive_pairs_big_tiny(
                exhaustive_pairs(exhaustive_big_exponent_floats(), exhaustive_rationals()),
                exhaustive_positive_primitive_ints(),
            ),
            exhaustive_rounding_modes(),
        )
        .map(|(((x, y), p), rm)| (x, y, p, rm))
        .filter(|(x, y, p, rm)| big_exponent_float_div_rational_prec_round_valid(x, y, *p, *rm)),
    )
}

// The unsigned is positive, and the rounding mode is `Exact` only if the quotient of the `Rational`
// by the `BigExponentFloat` is representable.
pub fn exhaustive_big_exponent_float_rational_unsigned_rounding_mode_quadruple_gen_var_6()
-> It<(BigExponentFloat, Rational, u64, RoundingMode)> {
    Box::new(
        lex_pairs(
            exhaustive_pairs_big_tiny(
                exhaustive_pairs(exhaustive_big_exponent_floats(), exhaustive_rationals()),
                exhaustive_positive_primitive_ints(),
            ),
            exhaustive_rounding_modes(),
        )
        .map(|(((x, y), p), rm)| (x, y, p, rm))
        .filter(|(x, y, p, rm)| big_exponent_float_rational_div_prec_round_valid(x, y, *p, *rm)),
    )
}

// The unsigned is positive, and the rounding mode is `Exact` only if the positive difference of the
// `BigExponentFloat` and the `Rational` is representable.
pub fn exhaustive_big_exponent_float_rational_unsigned_rounding_mode_quadruple_gen_var_7()
-> It<(BigExponentFloat, Rational, u64, RoundingMode)> {
    Box::new(
        lex_pairs(
            exhaustive_pairs_big_tiny(
                exhaustive_pairs(exhaustive_big_exponent_floats(), exhaustive_rationals()),
                exhaustive_positive_primitive_ints(),
            ),
            exhaustive_rounding_modes(),
        )
        .map(|(((x, y), p), rm)| (x, y, p, rm))
        .filter(|(x, y, p, rm)| {
            big_exponent_float_positive_difference_rational_prec_round_valid(x, y, *p, *rm)
        }),
    )
}

// The unsigned is positive, and the rounding mode is `Exact` only if the positive difference of the
// `Rational` and the `BigExponentFloat` is representable.
pub fn exhaustive_big_exponent_float_rational_unsigned_rounding_mode_quadruple_gen_var_8()
-> It<(BigExponentFloat, Rational, u64, RoundingMode)> {
    Box::new(
        lex_pairs(
            exhaustive_pairs_big_tiny(
                exhaustive_pairs(exhaustive_big_exponent_floats(), exhaustive_rationals()),
                exhaustive_positive_primitive_ints(),
            ),
            exhaustive_rounding_modes(),
        )
        .map(|(((x, y), p), rm)| (x, y, p, rm))
        .filter(|(x, y, p, rm)| {
            big_exponent_float_rational_positive_difference_prec_round_valid(x, y, *p, *rm)
        }),
    )
}

// The unsigned is positive, and the rounding mode is `Exact` only if the remainder of the
// `BigExponentFloat` by the `Rational` is representable.
pub fn exhaustive_big_exponent_float_rational_unsigned_rounding_mode_quadruple_gen_var_9()
-> It<(BigExponentFloat, Rational, u64, RoundingMode)> {
    Box::new(
        lex_pairs(
            exhaustive_pairs_big_tiny(
                exhaustive_pairs(exhaustive_big_exponent_floats(), exhaustive_rationals()),
                exhaustive_positive_primitive_ints(),
            ),
            exhaustive_rounding_modes(),
        )
        .map(|(((x, y), p), rm)| (x, y, p, rm))
        .filter(|(x, y, p, rm)| big_exponent_float_rem_rational_prec_round_valid(x, y, *p, *rm)),
    )
}

// The unsigned is positive, and the rounding mode is `Exact` only if the IEEE remainder of the
// `BigExponentFloat` by the `Rational` is representable.
pub fn exhaustive_big_exponent_float_rational_unsigned_rounding_mode_quadruple_gen_var_10()
-> It<(BigExponentFloat, Rational, u64, RoundingMode)> {
    Box::new(
        lex_pairs(
            exhaustive_pairs_big_tiny(
                exhaustive_pairs(exhaustive_big_exponent_floats(), exhaustive_rationals()),
                exhaustive_positive_primitive_ints(),
            ),
            exhaustive_rounding_modes(),
        )
        .map(|(((x, y), p), rm)| (x, y, p, rm))
        .filter(|(x, y, p, rm)| {
            big_exponent_float_ieee_remainder_rational_prec_round_valid(x, y, *p, *rm)
        }),
    )
}

// The unsigned is positive, and the rounding mode is `Exact` only if the remainder of the
// `Rational` by the `BigExponentFloat` is representable.
pub fn exhaustive_big_exponent_float_rational_unsigned_rounding_mode_quadruple_gen_var_11()
-> It<(BigExponentFloat, Rational, u64, RoundingMode)> {
    Box::new(
        lex_pairs(
            exhaustive_pairs_big_tiny(
                exhaustive_pairs(exhaustive_big_exponent_floats(), exhaustive_rationals()),
                exhaustive_positive_primitive_ints(),
            ),
            exhaustive_rounding_modes(),
        )
        .map(|(((x, y), p), rm)| (x, y, p, rm))
        .filter(|(x, y, p, rm)| big_exponent_float_rational_rem_prec_round_valid(x, y, *p, *rm)),
    )
}

// The unsigned is positive, and the rounding mode is `Exact` only if the IEEE remainder of the
// `Rational` by the `BigExponentFloat` is representable.
pub fn exhaustive_big_exponent_float_rational_unsigned_rounding_mode_quadruple_gen_var_12()
-> It<(BigExponentFloat, Rational, u64, RoundingMode)> {
    Box::new(
        lex_pairs(
            exhaustive_pairs_big_tiny(
                exhaustive_pairs(exhaustive_big_exponent_floats(), exhaustive_rationals()),
                exhaustive_positive_primitive_ints(),
            ),
            exhaustive_rounding_modes(),
        )
        .map(|(((x, y), p), rm)| (x, y, p, rm))
        .filter(|(x, y, p, rm)| {
            big_exponent_float_rational_ieee_remainder_prec_round_valid(x, y, *p, *rm)
        }),
    )
}

// The rounding mode is `Exact` only if the result of
// `BigExponentFloat::log_base_rational_base_prec_round` is exact.
pub fn exhaustive_big_exponent_float_rational_unsigned_rounding_mode_quadruple_gen_var_13()
-> It<(BigExponentFloat, Rational, u64, RoundingMode)> {
    Box::new(
        lex_pairs(
            exhaustive_pairs_big_tiny(
                exhaustive_pairs(exhaustive_big_exponent_floats(), exhaustive_rationals()),
                exhaustive_positive_primitive_ints(),
            ),
            exhaustive_rounding_modes(),
        )
        .map(|(((x, y), p), rm)| (x, y, p, rm))
        .filter(|(x, y, p, rm)| {
            big_exponent_float_log_base_rational_base_prec_round_valid(x, y, *p, *rm)
        }),
    )
}

// The rounding mode is `Exact` only if the result of
// `BigExponentFloat::log_base_rational_base_1_plus_x_prec_round` is exact.
pub fn exhaustive_big_exponent_float_rational_unsigned_rounding_mode_quadruple_gen_var_14()
-> It<(BigExponentFloat, Rational, u64, RoundingMode)> {
    Box::new(
        lex_pairs(
            exhaustive_pairs_big_tiny(
                exhaustive_pairs(exhaustive_big_exponent_floats(), exhaustive_rationals()),
                exhaustive_positive_primitive_ints(),
            ),
            exhaustive_rounding_modes(),
        )
        .map(|(((x, y), p), rm)| (x, y, p, rm))
        .filter(|(x, y, p, rm)| {
            big_exponent_float_log_base_rational_base_1_plus_x_prec_round_valid(x, y, *p, *rm)
        }),
    )
}

// The rounding mode is `Exact` only if the result of
// `BigExponentFloat::log_base_rational_big_exponent_float_base_prec_round` (with the `Rational` as
// x and the `BigExponentFloat` as the base) is exact.
pub fn exhaustive_big_exponent_float_rational_unsigned_rounding_mode_quadruple_gen_var_15()
-> It<(BigExponentFloat, Rational, u64, RoundingMode)> {
    Box::new(
        lex_pairs(
            exhaustive_pairs_big_tiny(
                exhaustive_pairs(exhaustive_big_exponent_floats(), exhaustive_rationals()),
                exhaustive_positive_primitive_ints(),
            ),
            exhaustive_rounding_modes(),
        )
        .map(|(((x, y), p), rm)| (x, y, p, rm))
        .filter(|(x, y, p, rm)| {
            big_exponent_float_log_base_rational_big_exponent_float_base_prec_round_valid(
                y, x, *p, *rm,
            )
        }),
    )
}

// The rounding mode is `Exact` only if the result of
// `BigExponentFloat::agm_big_exponent_float_rational_prec_round` is exact.
pub fn exhaustive_big_exponent_float_rational_unsigned_rounding_mode_quadruple_gen_var_19()
-> It<(BigExponentFloat, Rational, u64, RoundingMode)> {
    Box::new(
        lex_pairs(
            exhaustive_pairs_big_tiny(
                exhaustive_pairs(exhaustive_big_exponent_floats(), exhaustive_rationals()),
                exhaustive_positive_primitive_ints(),
            ),
            exhaustive_rounding_modes(),
        )
        .map(|(((x, y), p), rm)| (x, y, p, rm))
        .filter(|(x, y, p, rm)| {
            big_exponent_float_agm_big_exponent_float_rational_prec_round_valid(x, y, *p, *rm)
        }),
    )
}

pub fn exhaustive_big_exponent_float_rational_unsigned_rounding_mode_quadruple_gen_var_23()
-> It<(BigExponentFloat, Rational, u64, RoundingMode)> {
    Box::new(
        lex_pairs(
            exhaustive_pairs_big_tiny(
                exhaustive_pairs(exhaustive_big_exponent_floats(), exhaustive_rationals()),
                exhaustive_positive_primitive_ints(),
            ),
            exhaustive_rounding_modes(),
        )
        .map(|(((x, y), p), rm)| (x, y, p, rm))
        .filter(|(x, y, p, rm)| {
            big_exponent_float_hypot_big_exponent_float_rational_prec_round_valid(x, y, *p, *rm)
        }),
    )
}

// -- Float --

pub fn exhaustive_float_gen() -> It<Float> {
    Box::new(exhaustive_floats())
}

pub fn exhaustive_float_gen_var_1() -> It<Float> {
    Box::new(exhaustive_positive_finite_floats())
}

pub fn exhaustive_float_gen_var_2() -> It<Float> {
    Box::new(exhaustive_floats().filter(|f| !f.is_nan()))
}

pub fn exhaustive_float_gen_var_3() -> It<Float> {
    Box::new(exhaustive_nonzero_finite_floats())
}

pub fn exhaustive_float_gen_var_4() -> It<Float> {
    Box::new(exhaustive_finite_floats())
}

pub fn exhaustive_float_gen_var_5() -> It<Float> {
    Box::new(exhaustive_non_negative_finite_floats())
}

pub fn exhaustive_float_gen_var_6() -> It<Float> {
    Box::new(exhaustive_floats_with_precision_inclusive_range(
        1,
        Limb::WIDTH - 1,
    ))
}

pub fn exhaustive_float_gen_var_7() -> It<Float> {
    Box::new(exhaustive_positive_floats_with_precision(Limb::WIDTH))
}

pub fn exhaustive_float_gen_var_8() -> It<Float> {
    Box::new(exhaustive_floats_with_precision_inclusive_range(
        Limb::WIDTH + 1,
        (Limb::WIDTH << 1) - 1,
    ))
}

pub fn exhaustive_float_gen_var_9() -> It<Float> {
    Box::new(exhaustive_positive_floats_with_precision(Limb::WIDTH << 1))
}

pub fn exhaustive_float_gen_var_10() -> It<Float> {
    Box::new(exhaustive_floats_with_precision_inclusive_range(
        (Limb::WIDTH << 1) + 1,
        Limb::WIDTH * 3 - 1,
    ))
}

pub fn exhaustive_float_gen_var_11() -> It<Float> {
    Box::new(exhaustive_floats_with_precision_inclusive_range(
        (Limb::WIDTH << 1) + 1,
        u64::MAX,
    ))
}

pub fn exhaustive_float_gen_var_12() -> It<Float> {
    Box::new(exhaustive_extreme_floats())
}

pub fn exhaustive_float_gen_var_13() -> It<Float> {
    Box::new(exhaustive_extreme_nonzero_finite_floats())
}

pub fn exhaustive_float_gen_var_14() -> It<Float> {
    Box::new(exhaustive_extreme_floats().filter(|f| !f.is_nan()))
}

pub fn exhaustive_float_gen_var_15() -> It<Float> {
    Box::new(exhaustive_floats().filter(|x| *x > 0u32))
}

#[derive(Clone, Debug)]
pub struct ExhaustiveExtremeExponents {
    counter: bool,
    i: i32,
    end_counter: u8,
}

impl Iterator for ExhaustiveExtremeExponents {
    type Item = i32;

    fn next(&mut self) -> Option<i32> {
        if self.i == 2 {
            return match self.end_counter {
                0 => {
                    self.end_counter = 1;
                    Some(-2)
                }
                1 => {
                    self.end_counter = 2;
                    Some(-1)
                }
                2 => {
                    self.end_counter = 3;
                    Some(0)
                }
                _ => None,
            };
        }
        Some(if self.counter {
            self.counter = false;
            self.i - 2
        } else {
            self.counter = true;
            self.i -= 1;
            -self.i - 1
        })
    }
}

pub const fn exhaustive_extreme_exponents() -> ExhaustiveExtremeExponents {
    ExhaustiveExtremeExponents {
        counter: true,
        i: Float::MAX_EXPONENT + 1,
        end_counter: 0,
    }
}

#[derive(Clone, Debug)]
struct ExhaustiveMixedExtremeExponents {
    first: bool,
    counter: u8,
    low: i32,
    high: i32,
    end_counter: u8,
}

impl Iterator for ExhaustiveMixedExtremeExponents {
    type Item = i32;

    fn next(&mut self) -> Option<i32> {
        if self.low == self.high {
            return match self.end_counter {
                0 => {
                    self.end_counter = 1;
                    Some(-self.high)
                }
                1 => {
                    self.end_counter = 2;
                    Some(-self.high - 1)
                }
                _ => None,
            };
        }
        Some(if self.first {
            self.first = false;
            0
        } else {
            match self.counter {
                0 => {
                    self.counter = 1;
                    self.low
                }
                1 => {
                    self.counter = 2;
                    self.low += 1;
                    -self.low + 1
                }
                2 => {
                    self.counter = 3;
                    self.high - 1
                }
                3 => {
                    self.counter = 0;
                    self.high -= 1;
                    -self.high - 2
                }
                _ => unreachable!(),
            }
        })
    }
}

const fn exhaustive_mixed_extreme_exponents() -> ExhaustiveMixedExtremeExponents {
    ExhaustiveMixedExtremeExponents {
        first: true,
        counter: 0,
        low: 1,
        high: Float::MAX_EXPONENT,
        end_counter: 0,
    }
}

#[inline]
fn exhaustive_extreme_positive_finite_floats_helper() -> ExhaustiveDependentPairs<
    i32,
    Float,
    BitDistributorSequence,
    ExhaustivePositiveFiniteFloatsGenerator,
    ExhaustiveExtremeExponents,
    ExhaustivePositiveFloatsWithSciExponent,
> {
    exhaustive_dependent_pairs(
        bit_distributor_sequence(
            BitDistributorOutputType::normal(1),
            BitDistributorOutputType::normal(1),
        ),
        exhaustive_extreme_exponents(),
        ExhaustivePositiveFiniteFloatsGenerator,
    )
}

#[derive(Clone, Debug)]
struct ExhaustiveExtremePositiveFiniteFloats(
    ExhaustiveDependentPairs<
        i32,
        Float,
        BitDistributorSequence,
        ExhaustivePositiveFiniteFloatsGenerator,
        ExhaustiveExtremeExponents,
        ExhaustivePositiveFloatsWithSciExponent,
    >,
);

impl Iterator for ExhaustiveExtremePositiveFiniteFloats {
    type Item = Float;

    #[inline]
    fn next(&mut self) -> Option<Float> {
        self.0.next().map(|p| p.1)
    }
}

#[inline]
fn exhaustive_extreme_positive_finite_floats() -> ExhaustiveExtremePositiveFiniteFloats {
    ExhaustiveExtremePositiveFiniteFloats(exhaustive_extreme_positive_finite_floats_helper())
}

#[derive(Clone, Debug)]
struct ExhaustiveExtremeNonzeroFiniteFloats {
    toggle: bool,
    xs: ExhaustiveExtremePositiveFiniteFloats,
    x: Float,
}

impl Iterator for ExhaustiveExtremeNonzeroFiniteFloats {
    type Item = Float;

    #[inline]
    fn next(&mut self) -> Option<Float> {
        self.toggle.not_assign();
        Some(if self.toggle {
            self.x = self.xs.next().unwrap();
            self.x.clone()
        } else {
            let mut out = Float::NAN;
            swap(&mut out, &mut self.x);
            -out
        })
    }
}

#[inline]
fn exhaustive_extreme_nonzero_finite_floats() -> ExhaustiveExtremeNonzeroFiniteFloats {
    ExhaustiveExtremeNonzeroFiniteFloats {
        toggle: false,
        xs: exhaustive_extreme_positive_finite_floats(),
        x: Float::NAN,
    }
}

type ExhaustiveExtremeFloats = Chain<IntoIter<Float>, ExhaustiveExtremeNonzeroFiniteFloats>;

#[inline]
fn exhaustive_extreme_floats() -> ExhaustiveExtremeFloats {
    alloc::vec![
        Float::NAN,
        Float::INFINITY,
        Float::NEGATIVE_INFINITY,
        Float::ZERO,
        Float::NEGATIVE_ZERO
    ]
    .into_iter()
    .chain(exhaustive_extreme_nonzero_finite_floats())
}

#[inline]
fn exhaustive_mixed_extreme_positive_finite_floats_helper() -> ExhaustiveDependentPairs<
    i32,
    Float,
    BitDistributorSequence,
    ExhaustivePositiveFiniteFloatsGenerator,
    ExhaustiveMixedExtremeExponents,
    ExhaustivePositiveFloatsWithSciExponent,
> {
    exhaustive_dependent_pairs(
        bit_distributor_sequence(
            BitDistributorOutputType::normal(1),
            BitDistributorOutputType::normal(1),
        ),
        exhaustive_mixed_extreme_exponents(),
        ExhaustivePositiveFiniteFloatsGenerator,
    )
}

#[derive(Clone, Debug)]
struct ExhaustiveMixedExtremePositiveFiniteFloats(
    ExhaustiveDependentPairs<
        i32,
        Float,
        BitDistributorSequence,
        ExhaustivePositiveFiniteFloatsGenerator,
        ExhaustiveMixedExtremeExponents,
        ExhaustivePositiveFloatsWithSciExponent,
    >,
);

impl Iterator for ExhaustiveMixedExtremePositiveFiniteFloats {
    type Item = Float;

    #[inline]
    fn next(&mut self) -> Option<Float> {
        self.0.next().map(|p| p.1)
    }
}

#[inline]
fn exhaustive_mixed_extreme_positive_finite_floats() -> ExhaustiveMixedExtremePositiveFiniteFloats {
    ExhaustiveMixedExtremePositiveFiniteFloats(
        exhaustive_mixed_extreme_positive_finite_floats_helper(),
    )
}

#[derive(Clone, Debug)]
struct ExhaustiveMixedExtremeNonzeroFiniteFloats {
    toggle: bool,
    xs: ExhaustiveMixedExtremePositiveFiniteFloats,
    x: Float,
}

impl Iterator for ExhaustiveMixedExtremeNonzeroFiniteFloats {
    type Item = Float;

    #[inline]
    fn next(&mut self) -> Option<Float> {
        self.toggle.not_assign();
        Some(if self.toggle {
            self.x = self.xs.next().unwrap();
            self.x.clone()
        } else {
            let mut out = Float::NAN;
            swap(&mut out, &mut self.x);
            -out
        })
    }
}

#[inline]
fn exhaustive_mixed_extreme_nonzero_finite_floats() -> ExhaustiveMixedExtremeNonzeroFiniteFloats {
    ExhaustiveMixedExtremeNonzeroFiniteFloats {
        toggle: false,
        xs: exhaustive_mixed_extreme_positive_finite_floats(),
        x: Float::NAN,
    }
}

type ExhaustiveMixedExtremeFloats =
    Chain<IntoIter<Float>, ExhaustiveMixedExtremeNonzeroFiniteFloats>;

#[inline]
fn exhaustive_mixed_extreme_floats() -> ExhaustiveMixedExtremeFloats {
    alloc::vec![
        Float::NAN,
        Float::INFINITY,
        Float::NEGATIVE_INFINITY,
        Float::ZERO,
        Float::NEGATIVE_ZERO
    ]
    .into_iter()
    .chain(exhaustive_mixed_extreme_nonzero_finite_floats())
}

struct FloatWithPrecisionRangeGenerator;

impl ExhaustiveDependentPairsYsGenerator<u64, Float, Box<dyn Iterator<Item = Float>>>
    for FloatWithPrecisionRangeGenerator
{
    #[inline]
    fn get_ys(&self, &prec: &u64) -> Box<dyn Iterator<Item = Float>> {
        Box::new(exhaustive_positive_floats_with_precision(prec))
    }
}

fn exhaustive_floats_with_precision_inclusive_range(prec_lo: u64, prec_hi: u64) -> It<Float> {
    Box::new(
        exhaustive_dependent_pairs(
            bit_distributor_sequence(
                BitDistributorOutputType::normal(1),
                BitDistributorOutputType::normal(1),
            ),
            primitive_int_increasing_inclusive_range(prec_lo, prec_hi),
            FloatWithPrecisionRangeGenerator,
        )
        .map(|p| p.1),
    )
}

struct FloatPairWithPrecisionRangeGenerator;

impl
    ExhaustiveDependentPairsYsGenerator<
        u64,
        (Float, Float),
        Box<dyn Iterator<Item = (Float, Float)>>,
    > for FloatPairWithPrecisionRangeGenerator
{
    #[inline]
    fn get_ys(&self, &prec: &u64) -> Box<dyn Iterator<Item = (Float, Float)>> {
        Box::new(exhaustive_pairs_from_single(
            exhaustive_positive_floats_with_precision(prec),
        ))
    }
}

fn exhaustive_float_pairs_with_precision_inclusive_range(
    prec_lo: u64,
    prec_hi: u64,
) -> It<(Float, Float)> {
    Box::new(
        exhaustive_dependent_pairs(
            bit_distributor_sequence(
                BitDistributorOutputType::normal(1),
                BitDistributorOutputType::normal(1),
            ),
            primitive_int_increasing_inclusive_range(prec_lo, prec_hi),
            FloatPairWithPrecisionRangeGenerator,
        )
        .map(|p| p.1),
    )
}

struct FloatPairWithPrecisionRangesGenerator;

impl
    ExhaustiveDependentPairsYsGenerator<
        (u64, u64),
        (Float, Float),
        Box<dyn Iterator<Item = (Float, Float)>>,
    > for FloatPairWithPrecisionRangesGenerator
{
    #[inline]
    fn get_ys(&self, &precs: &(u64, u64)) -> Box<dyn Iterator<Item = (Float, Float)>> {
        Box::new(exhaustive_pairs(
            exhaustive_positive_floats_with_precision(precs.0),
            exhaustive_positive_floats_with_precision(precs.1),
        ))
    }
}

fn exhaustive_float_pairs_with_precisions(precisions: It<(u64, u64)>) -> It<(Float, Float)> {
    Box::new(
        exhaustive_dependent_pairs(
            bit_distributor_sequence(
                BitDistributorOutputType::normal(1),
                BitDistributorOutputType::normal(1),
            ),
            precisions,
            FloatPairWithPrecisionRangesGenerator,
        )
        .map(|p| p.1),
    )
}

// -- (Float, Float) --

pub fn exhaustive_float_pair_gen() -> It<(Float, Float)> {
    Box::new(exhaustive_pairs_from_single(exhaustive_floats()))
}

pub fn exhaustive_float_pair_gen_var_1() -> It<(Float, Float)> {
    Box::new(exhaustive_pairs_from_single(exhaustive_finite_floats()))
}

pub fn exhaustive_float_pair_gen_var_2() -> It<(Float, Float)> {
    exhaustive_float_pairs_with_precision_inclusive_range(1, Limb::WIDTH - 1)
}

pub fn exhaustive_float_pair_gen_var_3() -> It<(Float, Float)> {
    Box::new(exhaustive_pairs_from_single(
        exhaustive_positive_floats_with_precision(Limb::WIDTH),
    ))
}

pub fn exhaustive_float_pair_gen_var_4() -> It<(Float, Float)> {
    exhaustive_float_pairs_with_precision_inclusive_range(Limb::WIDTH + 1, (Limb::WIDTH << 1) - 1)
}

pub fn exhaustive_float_pair_gen_var_5() -> It<(Float, Float)> {
    Box::new(exhaustive_pairs_from_single(
        exhaustive_positive_floats_with_precision(Limb::WIDTH << 1),
    ))
}

pub fn exhaustive_float_pair_gen_var_6() -> It<(Float, Float)> {
    exhaustive_float_pairs_with_precision_inclusive_range(
        (Limb::WIDTH << 1) + 1,
        (Limb::WIDTH * 3) - 1,
    )
}

pub fn exhaustive_float_pair_gen_var_7() -> It<(Float, Float)> {
    exhaustive_float_pairs_with_precision_inclusive_range(Limb::WIDTH * 3, u64::MAX)
}

pub fn exhaustive_float_pair_gen_var_8() -> It<(Float, Float)> {
    exhaustive_float_pairs_with_precisions(Box::new(
        exhaustive_pairs(
            exhaustive_positive_primitive_ints(),
            primitive_int_increasing_inclusive_range(1, Limb::WIDTH),
        )
        .filter(|&(x, y)| x != y),
    ))
}

pub fn exhaustive_float_pair_gen_var_9() -> It<(Float, Float)> {
    exhaustive_float_pairs_with_precisions(Box::new(
        exhaustive_pairs(
            exhaustive_positive_primitive_ints(),
            primitive_int_increasing_inclusive_range(Limb::WIDTH + 1, u64::MAX),
        )
        .filter(|&(x, y)| x != y),
    ))
}

pub fn exhaustive_float_pair_gen_var_10() -> It<(Float, Float)> {
    Box::new(exhaustive_pairs_from_single(
        exhaustive_mixed_extreme_floats(),
    ))
}

// -- (Float, Float, Float) --

pub fn exhaustive_float_triple_gen() -> It<(Float, Float, Float)> {
    Box::new(exhaustive_triples_from_single(exhaustive_floats()))
}

// -- (Float, Float, Integer) --

pub fn exhaustive_float_float_integer_triple_gen() -> It<(Float, Float, Integer)> {
    Box::new(exhaustive_triples_xxy(
        exhaustive_floats(),
        exhaustive_integers(),
    ))
}

// -- (Float, Float, Natural) --

pub fn exhaustive_float_float_natural_triple_gen() -> It<(Float, Float, Natural)> {
    Box::new(exhaustive_triples_xxy(
        exhaustive_floats(),
        exhaustive_naturals(),
    ))
}

// -- (Float, Float, PrimitiveFloat) --

pub fn exhaustive_float_float_primitive_float_triple_gen<T: PrimitiveFloat>()
-> It<(Float, Float, T)> {
    Box::new(exhaustive_triples_xxy(
        exhaustive_floats(),
        exhaustive_primitive_floats(),
    ))
}

// -- (Float, Float, PrimitiveSigned) --

pub fn exhaustive_float_float_signed_triple_gen<T: PrimitiveSigned>() -> It<(Float, Float, T)> {
    Box::new(exhaustive_triples_xxy(
        exhaustive_floats(),
        exhaustive_signeds(),
    ))
}

// -- (Float, Float, PrimitiveUnsigned) --

pub fn exhaustive_float_float_unsigned_triple_gen<T: PrimitiveUnsigned>() -> It<(Float, Float, T)> {
    Box::new(exhaustive_triples_xxy(
        exhaustive_floats(),
        exhaustive_unsigneds(),
    ))
}

pub fn exhaustive_float_float_unsigned_triple_gen_var_1<T: PrimitiveUnsigned>()
-> It<(Float, Float, T)> {
    Box::new(exhaustive_triples_xxy_custom_output(
        exhaustive_floats(),
        exhaustive_positive_primitive_ints::<T>(),
        BitDistributorOutputType::normal(1),
        BitDistributorOutputType::normal(1),
        BitDistributorOutputType::tiny(),
    ))
}

pub fn exhaustive_float_float_unsigned_triple_gen_var_2<T: PrimitiveUnsigned>()
-> It<(Float, Float, T)> {
    Box::new(exhaustive_triples_xxy_custom_output(
        exhaustive_mixed_extreme_floats(),
        exhaustive_positive_primitive_ints::<T>(),
        BitDistributorOutputType::normal(1),
        BitDistributorOutputType::normal(1),
        BitDistributorOutputType::tiny(),
    ))
}

// -- (Float, Float, PrimitiveUnsigned, RoundingMode) --

pub(crate) fn average_prec_round_valid(x: &Float, y: &Float, prec: u64, rm: RoundingMode) -> bool {
    // Rounding toward negative infinity reports whether the average is exactly representable, and
    // unlike a rational recomputation it stays cheap for extreme exponents.
    rm != Exact || x.average_prec_round_ref_ref(y, prec, Floor).1 == Equal
}

pub(crate) fn add_prec_round_valid(
    x: &Float,
    y: &Float,
    prec: u64,
    rm: RoundingMode,
    extreme: bool,
) -> bool {
    if rm != Exact {
        true
    } else if extreme {
        x.add_prec_round_ref_ref(y, prec, Floor).1 == Equal
    } else if let (Ok(rx), Ok(ry)) = (Rational::try_from(x), Rational::try_from(y)) {
        let sum = Float::exact_from(rx + ry);
        if let Some(min_prec) = sum.get_min_prec() {
            prec >= min_prec
        } else {
            true
        }
    } else {
        true
    }
}

pub fn exhaustive_float_float_unsigned_rounding_mode_quadruple_gen_var_1()
-> It<(Float, Float, u64, RoundingMode)> {
    Box::new(
        reshape_3_1_to_4(Box::new(lex_pairs(
            exhaustive_triples_xxy_custom_output(
                exhaustive_floats(),
                exhaustive_positive_primitive_ints::<u64>(),
                BitDistributorOutputType::normal(1),
                BitDistributorOutputType::normal(1),
                BitDistributorOutputType::tiny(),
            ),
            exhaustive_rounding_modes(),
        )))
        .filter(|(x, y, prec, rm)| add_prec_round_valid(x, y, *prec, *rm, false)),
    )
}

pub fn exhaustive_float_float_unsigned_rounding_mode_quadruple_gen_var_15()
-> It<(Float, Float, u64, RoundingMode)> {
    Box::new(
        reshape_3_1_to_4(Box::new(lex_pairs(
            exhaustive_triples_xxy_custom_output(
                exhaustive_floats(),
                exhaustive_positive_primitive_ints::<u64>(),
                BitDistributorOutputType::normal(1),
                BitDistributorOutputType::normal(1),
                BitDistributorOutputType::tiny(),
            ),
            exhaustive_rounding_modes(),
        )))
        .filter(|(x, y, prec, rm)| average_prec_round_valid(x, y, *prec, *rm)),
    )
}

pub(crate) fn min_prec_round_valid(x: &Float, y: &Float, prec: u64, rm: RoundingMode) -> bool {
    // Rounding toward negative infinity reports whether the operand that the minimum selects is
    // exactly representable at the target precision.
    rm != Exact || x.min_prec_round_ref_ref(y, prec, Floor).1 == Equal
}

pub(crate) fn max_prec_round_valid(x: &Float, y: &Float, prec: u64, rm: RoundingMode) -> bool {
    // Rounding toward negative infinity reports whether the operand that the maximum selects is
    // exactly representable at the target precision.
    rm != Exact || x.max_prec_round_ref_ref(y, prec, Floor).1 == Equal
}

pub fn exhaustive_float_float_unsigned_rounding_mode_quadruple_gen_var_16()
-> It<(Float, Float, u64, RoundingMode)> {
    Box::new(
        reshape_3_1_to_4(Box::new(lex_pairs(
            exhaustive_triples_xxy_custom_output(
                exhaustive_floats(),
                exhaustive_positive_primitive_ints::<u64>(),
                BitDistributorOutputType::normal(1),
                BitDistributorOutputType::normal(1),
                BitDistributorOutputType::tiny(),
            ),
            exhaustive_rounding_modes(),
        )))
        .filter(|(x, y, prec, rm)| min_prec_round_valid(x, y, *prec, *rm)),
    )
}

pub fn exhaustive_float_float_unsigned_rounding_mode_quadruple_gen_var_17()
-> It<(Float, Float, u64, RoundingMode)> {
    Box::new(
        reshape_3_1_to_4(Box::new(lex_pairs(
            exhaustive_triples_xxy_custom_output(
                exhaustive_floats(),
                exhaustive_positive_primitive_ints::<u64>(),
                BitDistributorOutputType::normal(1),
                BitDistributorOutputType::normal(1),
                BitDistributorOutputType::tiny(),
            ),
            exhaustive_rounding_modes(),
        )))
        .filter(|(x, y, prec, rm)| max_prec_round_valid(x, y, *prec, *rm)),
    )
}

pub(crate) fn sub_prec_round_valid(
    x: &Float,
    y: &Float,
    prec: u64,
    rm: RoundingMode,
    extreme: bool,
) -> bool {
    if rm != Exact {
        return true;
    }
    if extreme {
        x.sub_prec_round_ref_ref(y, prec, Floor).1 == Equal
    } else if let (Ok(rx), Ok(ry)) = (Rational::try_from(x), Rational::try_from(y)) {
        let diff = Float::exact_from(rx - ry);
        if let Some(min_prec) = diff.get_min_prec() {
            prec >= min_prec
        } else {
            true
        }
    } else {
        true
    }
}

pub fn exhaustive_float_float_unsigned_rounding_mode_quadruple_gen_var_2()
-> It<(Float, Float, u64, RoundingMode)> {
    Box::new(
        reshape_3_1_to_4(Box::new(lex_pairs(
            exhaustive_triples_xxy_custom_output(
                exhaustive_floats(),
                exhaustive_positive_primitive_ints::<u64>(),
                BitDistributorOutputType::normal(1),
                BitDistributorOutputType::normal(1),
                BitDistributorOutputType::tiny(),
            ),
            exhaustive_rounding_modes(),
        )))
        .filter(|(x, y, prec, rm)| sub_prec_round_valid(x, y, *prec, *rm, false)),
    )
}

pub(crate) fn mul_prec_round_valid(
    x: &Float,
    y: &Float,
    prec: u64,
    rm: RoundingMode,
    extreme: bool,
) -> bool {
    if rm != Exact {
        true
    } else if extreme {
        x.mul_prec_round_ref_ref(y, prec, Floor).1 == Equal
    } else if let (Ok(rx), Ok(ry)) = (Rational::try_from(x), Rational::try_from(y)) {
        let product = Float::exact_from(rx * ry);
        if let Some(min_prec) = product.get_min_prec() {
            prec >= min_prec
        } else {
            true
        }
    } else {
        true
    }
}

pub fn exhaustive_float_float_unsigned_rounding_mode_quadruple_gen_var_3()
-> It<(Float, Float, u64, RoundingMode)> {
    Box::new(
        reshape_3_1_to_4(Box::new(lex_pairs(
            exhaustive_triples_xxy_custom_output(
                exhaustive_floats(),
                exhaustive_positive_primitive_ints::<u64>(),
                BitDistributorOutputType::normal(1),
                BitDistributorOutputType::normal(1),
                BitDistributorOutputType::tiny(),
            ),
            exhaustive_rounding_modes(),
        )))
        .filter(|(x, y, prec, rm)| mul_prec_round_valid(x, y, *prec, *rm, false)),
    )
}

pub(crate) fn div_prec_round_valid(
    x: &Float,
    y: &Float,
    prec: u64,
    rm: RoundingMode,
    extreme: bool,
) -> bool {
    if rm != Exact || *y == 0u32 {
        true
    } else if extreme {
        x.div_prec_round_ref_ref(y, prec, Floor).1 == Equal
    } else if let (Ok(rx), Ok(ry)) = (Rational::try_from(x), Rational::try_from(y)) {
        if let Ok(quotient) = Float::try_from(rx / ry) {
            if let Some(min_prec) = quotient.get_min_prec() {
                prec >= min_prec
            } else {
                true
            }
        } else {
            false
        }
    } else {
        true
    }
}

// Whether `rm` is a valid rounding mode for computing the remainder of `x` and `y` (with the
// quotient rounded toward zero, or to nearest-even if `nearest_quotient` is set) to precision
// `prec`: `Exact` is only valid when the rounded remainder is exact, which a cheap `Floor` probe
// determines (the remainder is computed with exact integer arithmetic, so the probe never
// balloons).
pub(crate) fn rem_prec_round_valid(
    x: &Float,
    y: &Float,
    prec: u64,
    rm: RoundingMode,
    nearest_quotient: bool,
) -> bool {
    rm != Exact
        || if nearest_quotient {
            x.ieee_remainder_prec_round_ref_ref(y, prec, Floor)
        } else {
            x.rem_prec_round_ref_ref(y, prec, Floor)
        }
        .1 == Equal
}

pub(crate) fn rem_round_valid(
    x: &Float,
    y: &Float,
    rm: RoundingMode,
    nearest_quotient: bool,
) -> bool {
    rem_prec_round_valid(
        x,
        y,
        max(x.significant_bits(), y.significant_bits()),
        rm,
        nearest_quotient,
    )
}

// Whether `rm` is a valid rounding mode for computing the positive difference of `x` and `y` at
// precision `prec`: `Exact` is only valid when the rounded result is exact, decided by a cheap
// `Floor` probe.
pub(crate) fn positive_difference_prec_round_valid(
    x: &Float,
    y: &Float,
    prec: u64,
    rm: RoundingMode,
) -> bool {
    rm != Exact || x.positive_difference_prec_round_ref_ref(y, prec, Floor).1 == Equal
}

// Whether `rm` is a valid rounding mode for computing `x` plus or minus (per `sub`) the product of
// `y` and `z` at precision `prec`: `Exact` is only valid when the rounded result is exact, decided
// by a cheap `Floor` probe.
pub(crate) fn add_mul_prec_round_valid(
    x: &Float,
    y: &Float,
    z: &Float,
    prec: u64,
    rm: RoundingMode,
    sub: bool,
) -> bool {
    rm != Exact
        || if sub {
            x.sub_mul_prec_round_ref_ref_ref(y, z, prec, Floor)
        } else {
            x.add_mul_prec_round_ref_ref_ref(y, z, prec, Floor)
        }
        .1 == Equal
}

pub(crate) fn positive_difference_round_valid(x: &Float, y: &Float, rm: RoundingMode) -> bool {
    positive_difference_prec_round_valid(x, y, max(x.significant_bits(), y.significant_bits()), rm)
}

// Whether `rm` is a valid rounding mode for computing the positive difference of the `Float` `x`
// and the `Rational` `y` at precision `prec`, in either argument order per `reversed`: `Exact` is
// only valid when the rounded result is exact, decided by a cheap `Floor` probe.
pub(crate) fn positive_difference_rational_prec_round_valid(
    x: &Float,
    y: &Rational,
    prec: u64,
    rm: RoundingMode,
    reversed: bool,
) -> bool {
    rm != Exact
        || if reversed {
            Float::rational_positive_difference_float_prec_round_ref_ref(y, x, prec, Floor)
        } else {
            x.positive_difference_rational_prec_round_ref_ref(y, prec, Floor)
        }
        .1 == Equal
}

pub(crate) fn positive_difference_rational_round_valid(
    x: &Float,
    y: &Rational,
    rm: RoundingMode,
    reversed: bool,
) -> bool {
    positive_difference_rational_prec_round_valid(x, y, x.significant_bits(), rm, reversed)
}

pub fn exhaustive_float_float_unsigned_rounding_mode_quadruple_gen_var_4()
-> It<(Float, Float, u64, RoundingMode)> {
    Box::new(
        reshape_3_1_to_4(Box::new(lex_pairs(
            exhaustive_triples_xxy_custom_output(
                exhaustive_floats(),
                exhaustive_positive_primitive_ints::<u64>(),
                BitDistributorOutputType::normal(1),
                BitDistributorOutputType::normal(1),
                BitDistributorOutputType::tiny(),
            ),
            exhaustive_rounding_modes(),
        )))
        .filter(|(x, y, prec, rm)| div_prec_round_valid(x, y, *prec, *rm, false)),
    )
}

pub fn exhaustive_float_float_unsigned_rounding_mode_quadruple_gen_var_5()
-> It<(Float, Float, u64, RoundingMode)> {
    Box::new(
        reshape_3_1_to_4(Box::new(lex_pairs(
            exhaustive_triples_xxy_custom_output(
                exhaustive_mixed_extreme_floats(),
                exhaustive_positive_primitive_ints::<u64>(),
                BitDistributorOutputType::normal(1),
                BitDistributorOutputType::normal(1),
                BitDistributorOutputType::tiny(),
            ),
            exhaustive_rounding_modes(),
        )))
        .filter(|(x, y, prec, rm)| add_prec_round_valid(x, y, *prec, *rm, true)),
    )
}

pub fn exhaustive_float_float_unsigned_rounding_mode_quadruple_gen_var_6()
-> It<(Float, Float, u64, RoundingMode)> {
    Box::new(
        reshape_3_1_to_4(Box::new(lex_pairs(
            exhaustive_triples_xxy_custom_output(
                exhaustive_mixed_extreme_floats(),
                exhaustive_positive_primitive_ints::<u64>(),
                BitDistributorOutputType::normal(1),
                BitDistributorOutputType::normal(1),
                BitDistributorOutputType::tiny(),
            ),
            exhaustive_rounding_modes(),
        )))
        .filter(|(x, y, prec, rm)| sub_prec_round_valid(x, y, *prec, *rm, true)),
    )
}

pub fn exhaustive_float_float_unsigned_rounding_mode_quadruple_gen_var_7()
-> It<(Float, Float, u64, RoundingMode)> {
    Box::new(
        reshape_3_1_to_4(Box::new(lex_pairs(
            exhaustive_triples_xxy_custom_output(
                exhaustive_mixed_extreme_floats(),
                exhaustive_positive_primitive_ints::<u64>(),
                BitDistributorOutputType::normal(1),
                BitDistributorOutputType::normal(1),
                BitDistributorOutputType::tiny(),
            ),
            exhaustive_rounding_modes(),
        )))
        .filter(|(x, y, prec, rm)| mul_prec_round_valid(x, y, *prec, *rm, true)),
    )
}

pub fn exhaustive_float_float_unsigned_rounding_mode_quadruple_gen_var_8()
-> It<(Float, Float, u64, RoundingMode)> {
    Box::new(
        reshape_3_1_to_4(Box::new(lex_pairs(
            exhaustive_triples_xxy_custom_output(
                exhaustive_mixed_extreme_floats(),
                exhaustive_positive_primitive_ints::<u64>(),
                BitDistributorOutputType::normal(1),
                BitDistributorOutputType::normal(1),
                BitDistributorOutputType::tiny(),
            ),
            exhaustive_rounding_modes(),
        )))
        .filter(|(x, y, prec, rm)| div_prec_round_valid(x, y, *prec, *rm, true)),
    )
}

pub fn agm_prec_round_valid(x: &Float, y: &Float, prec: u64, rm: RoundingMode) -> bool {
    rm != Exact
        || !x.is_normal()
        || !y.is_normal()
        || *x < 0u32
        || *y < 0u32
        || x == y && Float::from_float_prec_round_ref(x, prec, Floor).1 == Equal
}

pub fn exhaustive_float_float_unsigned_rounding_mode_quadruple_gen_var_9()
-> It<(Float, Float, u64, RoundingMode)> {
    Box::new(
        reshape_3_1_to_4(Box::new(lex_pairs(
            exhaustive_triples_xxy_custom_output(
                exhaustive_floats(),
                exhaustive_positive_primitive_ints::<u64>(),
                BitDistributorOutputType::normal(1),
                BitDistributorOutputType::normal(1),
                BitDistributorOutputType::tiny(),
            ),
            exhaustive_rounding_modes(),
        )))
        .filter(|(x, y, prec, rm)| agm_prec_round_valid(x, y, *prec, *rm)),
    )
}

pub fn exhaustive_float_float_unsigned_rounding_mode_quadruple_gen_var_10()
-> It<(Float, Float, u64, RoundingMode)> {
    Box::new(
        reshape_3_1_to_4(Box::new(lex_pairs(
            exhaustive_triples_xxy_custom_output(
                exhaustive_mixed_extreme_floats(),
                exhaustive_positive_primitive_ints::<u64>(),
                BitDistributorOutputType::normal(1),
                BitDistributorOutputType::normal(1),
                BitDistributorOutputType::tiny(),
            ),
            exhaustive_rounding_modes(),
        )))
        .filter(|(x, y, prec, rm)| agm_prec_round_valid(x, y, *prec, *rm)),
    )
}

pub fn sum_prec_round_valid(xs: &[Float], prec: u64, rm: RoundingMode) -> bool {
    rm != Exact || Float::sum_prec_round(xs, prec, Floor).1 == Equal
}

pub(crate) fn sum_round_valid(xs: &[Float], rm: RoundingMode) -> bool {
    rm != Exact || {
        let prec = xs
            .iter()
            .map(SignificantBits::significant_bits)
            .max()
            .unwrap_or(1);
        Float::sum_prec_round(xs, prec, Floor).1 == Equal
    }
}

pub fn exhaustive_float_vec_gen() -> It<Vec<Float>> {
    Box::new(exhaustive_vecs(exhaustive_floats()))
}

pub fn exhaustive_float_vec_gen_var_1() -> It<Vec<Float>> {
    Box::new(exhaustive_vecs(exhaustive_mixed_extreme_floats()))
}

pub fn exhaustive_float_vec_unsigned_pair_gen_var_1() -> It<(Vec<Float>, u64)> {
    Box::new(exhaustive_pairs(
        exhaustive_vecs(exhaustive_floats()),
        exhaustive_positive_primitive_ints::<u64>(),
    ))
}

pub fn exhaustive_float_vec_unsigned_rounding_mode_triple_gen_var_1()
-> It<(Vec<Float>, u64, RoundingMode)> {
    Box::new(
        reshape_2_1_to_3(Box::new(lex_pairs(
            exhaustive_pairs(
                exhaustive_vecs(exhaustive_floats()),
                exhaustive_positive_primitive_ints::<u64>(),
            ),
            exhaustive_rounding_modes(),
        )))
        .filter(|(xs, prec, rm)| sum_prec_round_valid(xs, *prec, *rm)),
    )
}

pub fn exhaustive_float_vec_unsigned_rounding_mode_triple_gen_var_2()
-> It<(Vec<Float>, u64, RoundingMode)> {
    Box::new(
        reshape_2_1_to_3(Box::new(lex_pairs(
            exhaustive_pairs(
                exhaustive_vecs(exhaustive_mixed_extreme_floats()),
                exhaustive_positive_primitive_ints::<u64>(),
            ),
            exhaustive_rounding_modes(),
        )))
        .filter(|(xs, prec, rm)| sum_prec_round_valid(xs, *prec, *rm)),
    )
}

pub fn exhaustive_float_vec_rounding_mode_pair_gen_var_1() -> It<(Vec<Float>, RoundingMode)> {
    Box::new(
        lex_pairs(
            exhaustive_vecs(exhaustive_floats()),
            exhaustive_rounding_modes(),
        )
        .filter(|(xs, rm)| sum_round_valid(xs, *rm)),
    )
}

pub fn exhaustive_float_vec_rounding_mode_pair_gen_var_2() -> It<(Vec<Float>, RoundingMode)> {
    Box::new(
        lex_pairs(
            exhaustive_vecs(exhaustive_mixed_extreme_floats()),
            exhaustive_rounding_modes(),
        )
        .filter(|(xs, rm)| sum_round_valid(xs, *rm)),
    )
}

pub fn exhaustive_primitive_float_vec_gen_var_1<T: PrimitiveFloat>() -> It<Vec<T>> {
    Box::new(exhaustive_vecs(exhaustive_primitive_floats()))
}

pub fn exhaustive_primitive_float_vec_pair_gen_var_1<T: PrimitiveFloat>() -> It<(Vec<T>, Vec<T>)> {
    Box::new(
        exhaustive_vecs(exhaustive_pairs_from_single(
            exhaustive_primitive_floats::<T>(),
        ))
        .map(|ps| ps.into_iter().unzip::<_, _, Vec<_>, Vec<_>>()),
    )
}

pub fn dot_prec_round_valid(xs: &[Float], ys: &[Float], prec: u64, rm: RoundingMode) -> bool {
    rm != Exact || Float::dot_prec_round(xs, ys, prec, Floor).1 == Equal
}

pub(crate) fn dot_round_valid(xs: &[Float], ys: &[Float], rm: RoundingMode) -> bool {
    rm != Exact || {
        let prec = xs
            .iter()
            .chain(ys.iter())
            .map(SignificantBits::significant_bits)
            .max()
            .unwrap_or(1);
        Float::dot_prec_round(xs, ys, prec, Floor).1 == Equal
    }
}

fn unzip_float_vec_pairs(ps: It<Vec<(Float, Float)>>) -> It<(Vec<Float>, Vec<Float>)> {
    Box::new(ps.map(|ps| ps.into_iter().unzip::<_, _, Vec<_>, Vec<_>>()))
}

pub fn exhaustive_float_vec_pair_gen_var_1() -> It<(Vec<Float>, Vec<Float>)> {
    unzip_float_vec_pairs(Box::new(exhaustive_vecs(exhaustive_pairs_from_single(
        exhaustive_floats(),
    ))))
}

pub fn exhaustive_float_vec_pair_gen_var_2() -> It<(Vec<Float>, Vec<Float>)> {
    unzip_float_vec_pairs(Box::new(exhaustive_vecs(exhaustive_pairs_from_single(
        exhaustive_mixed_extreme_floats(),
    ))))
}

pub fn exhaustive_float_vec_pair_unsigned_triple_gen_var_1() -> It<(Vec<Float>, Vec<Float>, u64)> {
    Box::new(
        exhaustive_pairs(
            exhaustive_float_vec_pair_gen_var_1(),
            exhaustive_positive_primitive_ints::<u64>(),
        )
        .map(|((xs, ys), prec)| (xs, ys, prec)),
    )
}

pub fn exhaustive_float_vec_pair_unsigned_rounding_mode_quadruple_gen_var_1()
-> It<(Vec<Float>, Vec<Float>, u64, RoundingMode)> {
    Box::new(
        lex_pairs(
            exhaustive_pairs(
                exhaustive_float_vec_pair_gen_var_1(),
                exhaustive_positive_primitive_ints::<u64>(),
            ),
            exhaustive_rounding_modes(),
        )
        .map(|(((xs, ys), prec), rm)| (xs, ys, prec, rm))
        .filter(|(xs, ys, prec, rm)| dot_prec_round_valid(xs, ys, *prec, *rm)),
    )
}

pub fn exhaustive_float_vec_pair_unsigned_rounding_mode_quadruple_gen_var_2()
-> It<(Vec<Float>, Vec<Float>, u64, RoundingMode)> {
    Box::new(
        lex_pairs(
            exhaustive_pairs(
                exhaustive_float_vec_pair_gen_var_2(),
                exhaustive_positive_primitive_ints::<u64>(),
            ),
            exhaustive_rounding_modes(),
        )
        .map(|(((xs, ys), prec), rm)| (xs, ys, prec, rm))
        .filter(|(xs, ys, prec, rm)| dot_prec_round_valid(xs, ys, *prec, *rm)),
    )
}

pub fn exhaustive_float_vec_pair_rounding_mode_triple_gen_var_1()
-> It<(Vec<Float>, Vec<Float>, RoundingMode)> {
    Box::new(
        lex_pairs(
            exhaustive_float_vec_pair_gen_var_1(),
            exhaustive_rounding_modes(),
        )
        .map(|((xs, ys), rm)| (xs, ys, rm))
        .filter(|(xs, ys, rm)| dot_round_valid(xs, ys, *rm)),
    )
}

pub fn exhaustive_float_vec_pair_rounding_mode_triple_gen_var_2()
-> It<(Vec<Float>, Vec<Float>, RoundingMode)> {
    Box::new(
        lex_pairs(
            exhaustive_float_vec_pair_gen_var_2(),
            exhaustive_rounding_modes(),
        )
        .map(|((xs, ys), rm)| (xs, ys, rm))
        .filter(|(xs, ys, rm)| dot_round_valid(xs, ys, *rm)),
    )
}

pub fn product_prec_round_valid(xs: &[Float], prec: u64, rm: RoundingMode) -> bool {
    rm != Exact || Float::product_prec_round(xs, prec, Floor).1 == Equal
}

pub(crate) fn product_round_valid(xs: &[Float], rm: RoundingMode) -> bool {
    rm != Exact || {
        let prec = xs
            .iter()
            .map(SignificantBits::significant_bits)
            .max()
            .unwrap_or(1);
        Float::product_prec_round(xs, prec, Floor).1 == Equal
    }
}

pub fn exhaustive_float_vec_unsigned_rounding_mode_triple_gen_var_3()
-> It<(Vec<Float>, u64, RoundingMode)> {
    Box::new(
        reshape_2_1_to_3(Box::new(lex_pairs(
            exhaustive_pairs(
                exhaustive_vecs(exhaustive_floats()),
                exhaustive_positive_primitive_ints::<u64>(),
            ),
            exhaustive_rounding_modes(),
        )))
        .filter(|(xs, prec, rm)| product_prec_round_valid(xs, *prec, *rm)),
    )
}

pub fn exhaustive_float_vec_unsigned_rounding_mode_triple_gen_var_4()
-> It<(Vec<Float>, u64, RoundingMode)> {
    Box::new(
        reshape_2_1_to_3(Box::new(lex_pairs(
            exhaustive_pairs(
                exhaustive_vecs(exhaustive_mixed_extreme_floats()),
                exhaustive_positive_primitive_ints::<u64>(),
            ),
            exhaustive_rounding_modes(),
        )))
        .filter(|(xs, prec, rm)| product_prec_round_valid(xs, *prec, *rm)),
    )
}

pub fn exhaustive_float_vec_rounding_mode_pair_gen_var_3() -> It<(Vec<Float>, RoundingMode)> {
    Box::new(
        lex_pairs(
            exhaustive_vecs(exhaustive_floats()),
            exhaustive_rounding_modes(),
        )
        .filter(|(xs, rm)| product_round_valid(xs, *rm)),
    )
}

pub fn exhaustive_float_vec_rounding_mode_pair_gen_var_4() -> It<(Vec<Float>, RoundingMode)> {
    Box::new(
        lex_pairs(
            exhaustive_vecs(exhaustive_mixed_extreme_floats()),
            exhaustive_rounding_modes(),
        )
        .filter(|(xs, rm)| product_round_valid(xs, *rm)),
    )
}

pub fn hypot_prec_round_valid(x: &Float, y: &Float, prec: u64, rm: RoundingMode) -> bool {
    rm != Exact || x.hypot_prec_round_ref_ref(y, prec, Floor).1 == Equal
}

pub fn exhaustive_float_float_unsigned_rounding_mode_quadruple_gen_var_24()
-> It<(Float, Float, u64, RoundingMode)> {
    Box::new(
        reshape_3_1_to_4(Box::new(lex_pairs(
            exhaustive_triples_xxy_custom_output(
                exhaustive_floats(),
                exhaustive_positive_primitive_ints::<u64>(),
                BitDistributorOutputType::normal(1),
                BitDistributorOutputType::normal(1),
                BitDistributorOutputType::tiny(),
            ),
            exhaustive_rounding_modes(),
        )))
        .filter(|(x, y, prec, rm)| hypot_prec_round_valid(x, y, *prec, *rm)),
    )
}

pub fn exhaustive_float_float_unsigned_rounding_mode_quadruple_gen_var_25()
-> It<(Float, Float, u64, RoundingMode)> {
    Box::new(
        reshape_3_1_to_4(Box::new(lex_pairs(
            exhaustive_triples_xxy_custom_output(
                exhaustive_mixed_extreme_floats(),
                exhaustive_positive_primitive_ints::<u64>(),
                BitDistributorOutputType::normal(1),
                BitDistributorOutputType::normal(1),
                BitDistributorOutputType::tiny(),
            ),
            exhaustive_rounding_modes(),
        )))
        .filter(|(x, y, prec, rm)| hypot_prec_round_valid(x, y, *prec, *rm)),
    )
}

pub fn log_base_float_base_prec_round_valid(
    x: &Float,
    base: &Float,
    prec: u64,
    rm: RoundingMode,
) -> bool {
    // Special and degenerate inputs (x or base not finite-positive, or x = 1, or base = 1) yield
    // exact results (0, +-infinity, or NaN) and never panic with Exact.
    if rm != Exact
        || !x.is_finite()
        || *x <= 0u32
        || *x == 1u32
        || !base.is_finite()
        || *base <= 0u32
        || *base == 1u32
    {
        return true;
    }
    // x, base finite positive and not 1: Exact only when log_base(x) is rational and representable.
    log_base_float_base_rational(x, base)
        .is_some_and(|q| Float::from_rational_prec(q, prec).1 == Equal)
}

pub(crate) fn log_base_float_base_round_valid(x: &Float, base: &Float, rm: RoundingMode) -> bool {
    if rm != Exact
        || !x.is_finite()
        || *x <= 0u32
        || *x == 1u32
        || !base.is_finite()
        || *base <= 0u32
        || *base == 1u32
    {
        return true;
    }
    log_base_float_base_rational(x, base)
        .is_some_and(|q| Float::from_rational_prec(q, x.significant_bits()).1 == Equal)
}

// All `(Float, Float, u64, RoundingMode)` that are valid inputs to
// `Float.log_base_float_base_prec_round`.
pub fn exhaustive_float_float_unsigned_rounding_mode_quadruple_gen_var_11()
-> It<(Float, Float, u64, RoundingMode)> {
    Box::new(
        reshape_3_1_to_4(Box::new(lex_pairs(
            exhaustive_triples_xxy_custom_output(
                exhaustive_floats(),
                exhaustive_positive_primitive_ints::<u64>(),
                BitDistributorOutputType::normal(1),
                BitDistributorOutputType::normal(1),
                BitDistributorOutputType::tiny(),
            ),
            exhaustive_rounding_modes(),
        )))
        .filter(|(x, y, prec, rm)| log_base_float_base_prec_round_valid(x, y, *prec, *rm)),
    )
}

pub fn exhaustive_float_float_unsigned_rounding_mode_quadruple_gen_var_12()
-> It<(Float, Float, u64, RoundingMode)> {
    Box::new(
        reshape_3_1_to_4(Box::new(lex_pairs(
            exhaustive_triples_xxy_custom_output(
                exhaustive_mixed_extreme_floats(),
                exhaustive_positive_primitive_ints::<u64>(),
                BitDistributorOutputType::normal(1),
                BitDistributorOutputType::normal(1),
                BitDistributorOutputType::tiny(),
            ),
            exhaustive_rounding_modes(),
        )))
        .filter(|(x, y, prec, rm)| log_base_float_base_prec_round_valid(x, y, *prec, *rm)),
    )
}

pub fn log_base_float_base_1_plus_x_prec_round_valid(
    x: &Float,
    base: &Float,
    prec: u64,
    rm: RoundingMode,
) -> bool {
    // Special and degenerate inputs (x not finite, x <= -1, x = +-0, or base not finite-positive,
    // or base = 1) yield exact results (0, +-infinity, or NaN) and never panic with Exact.
    if rm != Exact
        || !x.is_finite()
        || *x <= -1i32
        || *x == 0u32
        || !base.is_finite()
        || *base <= 0u32
        || *base == 1u32
    {
        return true;
    }
    log_base_float_base_1_plus_x_rational(x, base)
        .is_some_and(|q| Float::from_rational_prec(q, prec).1 == Equal)
}

pub(crate) fn log_base_float_base_1_plus_x_round_valid(
    x: &Float,
    base: &Float,
    rm: RoundingMode,
) -> bool {
    if rm != Exact
        || !x.is_finite()
        || *x <= -1i32
        || *x == 0u32
        || !base.is_finite()
        || *base <= 0u32
        || *base == 1u32
    {
        return true;
    }
    log_base_float_base_1_plus_x_rational(x, base)
        .is_some_and(|q| Float::from_rational_prec(q, x.significant_bits()).1 == Equal)
}

// All `(Float, Float, u64, RoundingMode)` that are valid inputs to
// `Float.log_base_float_base_1_plus_x_prec_round`.
pub fn exhaustive_float_float_unsigned_rounding_mode_quadruple_gen_var_13()
-> It<(Float, Float, u64, RoundingMode)> {
    Box::new(
        reshape_3_1_to_4(Box::new(lex_pairs(
            exhaustive_triples_xxy_custom_output(
                exhaustive_floats(),
                exhaustive_positive_primitive_ints::<u64>(),
                BitDistributorOutputType::normal(1),
                BitDistributorOutputType::normal(1),
                BitDistributorOutputType::tiny(),
            ),
            exhaustive_rounding_modes(),
        )))
        .filter(|(x, y, prec, rm)| log_base_float_base_1_plus_x_prec_round_valid(x, y, *prec, *rm)),
    )
}

pub fn exhaustive_float_float_unsigned_rounding_mode_quadruple_gen_var_14()
-> It<(Float, Float, u64, RoundingMode)> {
    Box::new(
        reshape_3_1_to_4(Box::new(lex_pairs(
            exhaustive_triples_xxy_custom_output(
                exhaustive_mixed_extreme_floats(),
                exhaustive_positive_primitive_ints::<u64>(),
                BitDistributorOutputType::normal(1),
                BitDistributorOutputType::normal(1),
                BitDistributorOutputType::tiny(),
            ),
            exhaustive_rounding_modes(),
        )))
        .filter(|(x, y, prec, rm)| log_base_float_base_1_plus_x_prec_round_valid(x, y, *prec, *rm)),
    )
}

pub fn exhaustive_float_float_unsigned_rounding_mode_quadruple_gen_var_18()
-> It<(Float, Float, u64, RoundingMode)> {
    Box::new(
        reshape_3_1_to_4(Box::new(lex_pairs(
            exhaustive_triples_xxy_custom_output(
                exhaustive_floats(),
                exhaustive_positive_primitive_ints::<u64>(),
                BitDistributorOutputType::normal(1),
                BitDistributorOutputType::normal(1),
                BitDistributorOutputType::tiny(),
            ),
            exhaustive_rounding_modes(),
        )))
        .filter(|(x, y, prec, rm)| rem_prec_round_valid(x, y, *prec, *rm, false)),
    )
}

pub fn exhaustive_float_float_unsigned_rounding_mode_quadruple_gen_var_19()
-> It<(Float, Float, u64, RoundingMode)> {
    Box::new(
        reshape_3_1_to_4(Box::new(lex_pairs(
            exhaustive_triples_xxy_custom_output(
                exhaustive_mixed_extreme_floats(),
                exhaustive_positive_primitive_ints::<u64>(),
                BitDistributorOutputType::normal(1),
                BitDistributorOutputType::normal(1),
                BitDistributorOutputType::tiny(),
            ),
            exhaustive_rounding_modes(),
        )))
        .filter(|(x, y, prec, rm)| rem_prec_round_valid(x, y, *prec, *rm, false)),
    )
}

pub fn exhaustive_float_float_unsigned_rounding_mode_quadruple_gen_var_20()
-> It<(Float, Float, u64, RoundingMode)> {
    Box::new(
        reshape_3_1_to_4(Box::new(lex_pairs(
            exhaustive_triples_xxy_custom_output(
                exhaustive_floats(),
                exhaustive_positive_primitive_ints::<u64>(),
                BitDistributorOutputType::normal(1),
                BitDistributorOutputType::normal(1),
                BitDistributorOutputType::tiny(),
            ),
            exhaustive_rounding_modes(),
        )))
        .filter(|(x, y, prec, rm)| rem_prec_round_valid(x, y, *prec, *rm, true)),
    )
}

pub fn exhaustive_float_float_unsigned_rounding_mode_quadruple_gen_var_21()
-> It<(Float, Float, u64, RoundingMode)> {
    Box::new(
        reshape_3_1_to_4(Box::new(lex_pairs(
            exhaustive_triples_xxy_custom_output(
                exhaustive_mixed_extreme_floats(),
                exhaustive_positive_primitive_ints::<u64>(),
                BitDistributorOutputType::normal(1),
                BitDistributorOutputType::normal(1),
                BitDistributorOutputType::tiny(),
            ),
            exhaustive_rounding_modes(),
        )))
        .filter(|(x, y, prec, rm)| rem_prec_round_valid(x, y, *prec, *rm, true)),
    )
}

pub fn exhaustive_float_float_unsigned_rounding_mode_quadruple_gen_var_22()
-> It<(Float, Float, u64, RoundingMode)> {
    Box::new(
        reshape_3_1_to_4(Box::new(lex_pairs(
            exhaustive_triples_xxy_custom_output(
                exhaustive_floats(),
                exhaustive_positive_primitive_ints::<u64>(),
                BitDistributorOutputType::normal(1),
                BitDistributorOutputType::normal(1),
                BitDistributorOutputType::tiny(),
            ),
            exhaustive_rounding_modes(),
        )))
        .filter(|(x, y, prec, rm)| positive_difference_prec_round_valid(x, y, *prec, *rm)),
    )
}

pub fn exhaustive_float_float_unsigned_rounding_mode_quadruple_gen_var_23()
-> It<(Float, Float, u64, RoundingMode)> {
    Box::new(
        reshape_3_1_to_4(Box::new(lex_pairs(
            exhaustive_triples_xxy_custom_output(
                exhaustive_mixed_extreme_floats(),
                exhaustive_positive_primitive_ints::<u64>(),
                BitDistributorOutputType::normal(1),
                BitDistributorOutputType::normal(1),
                BitDistributorOutputType::tiny(),
            ),
            exhaustive_rounding_modes(),
        )))
        .filter(|(x, y, prec, rm)| positive_difference_prec_round_valid(x, y, *prec, *rm)),
    )
}

// -- (Float, Float, Float, PrimitiveUnsigned, RoundingMode) --

// Whether `rm` is a valid rounding mode for computing `x` plus or minus (per `sub`) the product of
// the `Float` `y` and the `Rational` `z` at precision `prec`: `Exact` is only valid when the
// rounded result is exact, decided by a cheap `Floor` probe. Whether `rm` is a valid rounding mode
// for computing a * b plus or minus (per `sub`) c * d at precision `prec`: `Exact` is only valid
// when the rounded result is exact, decided by a cheap `Floor` probe. Whether `rm` is a valid
// rounding mode for computing x * y plus or minus (per `sub`) z * w, with a `Rational` w, at
// precision `prec`: `Exact` is only valid when the rounded result is exact, decided by a cheap
// `Floor` probe.
pub(crate) fn mul_add_mul_rational_prec_round_valid(
    x: &Float,
    y: &Float,
    z: &Float,
    w: &Rational,
    prec: u64,
    rm: RoundingMode,
    sub: bool,
) -> bool {
    rm != Exact
        || if sub {
            x.mul_sub_mul_rational_prec_round_ref_ref_ref_ref(y, z, w, prec, Floor)
        } else {
            x.mul_add_mul_rational_prec_round_ref_ref_ref_ref(y, z, w, prec, Floor)
        }
        .1 == Equal
}

pub(crate) fn mul_add_mul_rational_round_valid(
    x: &Float,
    y: &Float,
    z: &Float,
    w: &Rational,
    rm: RoundingMode,
    sub: bool,
) -> bool {
    mul_add_mul_rational_prec_round_valid(
        x,
        y,
        z,
        w,
        max!(
            x.significant_bits(),
            y.significant_bits(),
            z.significant_bits()
        ),
        rm,
        sub,
    )
}

pub(crate) fn mul_add_mul_prec_round_valid(
    a: &Float,
    b: &Float,
    c: &Float,
    d: &Float,
    prec: u64,
    rm: RoundingMode,
    sub: bool,
) -> bool {
    rm != Exact
        || if sub {
            a.mul_sub_mul_prec_round_ref_ref_ref_ref(b, c, d, prec, Floor)
        } else {
            a.mul_add_mul_prec_round_ref_ref_ref_ref(b, c, d, prec, Floor)
        }
        .1 == Equal
}

pub(crate) fn mul_add_mul_round_valid(
    a: &Float,
    b: &Float,
    c: &Float,
    d: &Float,
    rm: RoundingMode,
    sub: bool,
) -> bool {
    mul_add_mul_prec_round_valid(
        a,
        b,
        c,
        d,
        max!(
            a.significant_bits(),
            b.significant_bits(),
            c.significant_bits(),
            d.significant_bits()
        ),
        rm,
        sub,
    )
}

pub(crate) fn add_mul_rational_prec_round_valid(
    x: &Float,
    y: &Float,
    z: &Rational,
    prec: u64,
    rm: RoundingMode,
    sub: bool,
) -> bool {
    rm != Exact
        || if sub {
            x.sub_mul_rational_prec_round_ref_ref_ref(y, z, prec, Floor)
        } else {
            x.add_mul_rational_prec_round_ref_ref_ref(y, z, prec, Floor)
        }
        .1 == Equal
}

pub(crate) fn add_mul_rational_round_valid(
    x: &Float,
    y: &Float,
    z: &Rational,
    rm: RoundingMode,
    sub: bool,
) -> bool {
    add_mul_rational_prec_round_valid(
        x,
        y,
        z,
        max(x.significant_bits(), y.significant_bits()),
        rm,
        sub,
    )
}

pub(crate) fn add_mul_round_valid(
    x: &Float,
    y: &Float,
    z: &Float,
    rm: RoundingMode,
    sub: bool,
) -> bool {
    add_mul_prec_round_valid(
        x,
        y,
        z,
        max!(
            x.significant_bits(),
            y.significant_bits(),
            z.significant_bits()
        ),
        rm,
        sub,
    )
}

pub fn exhaustive_float_float_float_unsigned_quadruple_gen_var_1() -> It<(Float, Float, Float, u64)>
{
    Box::new(exhaustive_quadruples_xxxy_custom_output(
        exhaustive_floats(),
        exhaustive_positive_primitive_ints::<u64>(),
        BitDistributorOutputType::normal(1),
        BitDistributorOutputType::normal(1),
        BitDistributorOutputType::normal(1),
        BitDistributorOutputType::tiny(),
    ))
}

pub fn exhaustive_float_float_float_rounding_mode_quadruple_gen_var_1()
-> It<(Float, Float, Float, RoundingMode)> {
    Box::new(
        reshape_3_1_to_4(Box::new(lex_pairs(
            exhaustive_triples_from_single(exhaustive_floats()),
            exhaustive_rounding_modes(),
        )))
        .filter(|(x, y, z, rm)| add_mul_round_valid(x, y, z, *rm, false)),
    )
}

pub fn exhaustive_float_float_float_rounding_mode_quadruple_gen_var_2()
-> It<(Float, Float, Float, RoundingMode)> {
    Box::new(
        reshape_3_1_to_4(Box::new(lex_pairs(
            exhaustive_triples_from_single(exhaustive_floats()),
            exhaustive_rounding_modes(),
        )))
        .filter(|(x, y, z, rm)| add_mul_round_valid(x, y, z, *rm, true)),
    )
}

pub fn exhaustive_float_float_float_unsigned_rounding_mode_quintuple_gen_var_1()
-> It<(Float, Float, Float, u64, RoundingMode)> {
    Box::new(
        reshape_4_1_to_5(Box::new(lex_pairs(
            exhaustive_quadruples_xxxy_custom_output(
                exhaustive_floats(),
                exhaustive_positive_primitive_ints::<u64>(),
                BitDistributorOutputType::normal(1),
                BitDistributorOutputType::normal(1),
                BitDistributorOutputType::normal(1),
                BitDistributorOutputType::tiny(),
            ),
            exhaustive_rounding_modes(),
        )))
        .filter(|(x, y, z, prec, rm)| add_mul_prec_round_valid(x, y, z, *prec, *rm, false)),
    )
}

pub fn exhaustive_float_float_float_unsigned_rounding_mode_quintuple_gen_var_2()
-> It<(Float, Float, Float, u64, RoundingMode)> {
    Box::new(
        reshape_4_1_to_5(Box::new(lex_pairs(
            exhaustive_quadruples_xxxy_custom_output(
                exhaustive_mixed_extreme_floats(),
                exhaustive_positive_primitive_ints::<u64>(),
                BitDistributorOutputType::normal(1),
                BitDistributorOutputType::normal(1),
                BitDistributorOutputType::normal(1),
                BitDistributorOutputType::tiny(),
            ),
            exhaustive_rounding_modes(),
        )))
        .filter(|(x, y, z, prec, rm)| add_mul_prec_round_valid(x, y, z, *prec, *rm, false)),
    )
}

pub fn exhaustive_float_float_float_unsigned_rounding_mode_quintuple_gen_var_3()
-> It<(Float, Float, Float, u64, RoundingMode)> {
    Box::new(
        reshape_4_1_to_5(Box::new(lex_pairs(
            exhaustive_quadruples_xxxy_custom_output(
                exhaustive_floats(),
                exhaustive_positive_primitive_ints::<u64>(),
                BitDistributorOutputType::normal(1),
                BitDistributorOutputType::normal(1),
                BitDistributorOutputType::normal(1),
                BitDistributorOutputType::tiny(),
            ),
            exhaustive_rounding_modes(),
        )))
        .filter(|(x, y, z, prec, rm)| add_mul_prec_round_valid(x, y, z, *prec, *rm, true)),
    )
}

pub fn exhaustive_float_float_float_unsigned_rounding_mode_quintuple_gen_var_4()
-> It<(Float, Float, Float, u64, RoundingMode)> {
    Box::new(
        reshape_4_1_to_5(Box::new(lex_pairs(
            exhaustive_quadruples_xxxy_custom_output(
                exhaustive_mixed_extreme_floats(),
                exhaustive_positive_primitive_ints::<u64>(),
                BitDistributorOutputType::normal(1),
                BitDistributorOutputType::normal(1),
                BitDistributorOutputType::normal(1),
                BitDistributorOutputType::tiny(),
            ),
            exhaustive_rounding_modes(),
        )))
        .filter(|(x, y, z, prec, rm)| add_mul_prec_round_valid(x, y, z, *prec, *rm, true)),
    )
}

// -- (Float, Float, Float, Float) --

pub fn exhaustive_float_quadruple_gen() -> It<(Float, Float, Float, Float)> {
    Box::new(exhaustive_quadruples_from_single(exhaustive_floats()))
}

// -- (Float, Float, Float, Float, PrimitiveUnsigned) --

pub fn exhaustive_float_float_float_float_unsigned_quintuple_gen_var_1()
-> It<(Float, Float, Float, Float, u64)> {
    Box::new(exhaustive_quintuples_xxxxy_custom_output(
        exhaustive_floats(),
        exhaustive_positive_primitive_ints::<u64>(),
        BitDistributorOutputType::normal(1),
        BitDistributorOutputType::normal(1),
        BitDistributorOutputType::normal(1),
        BitDistributorOutputType::normal(1),
        BitDistributorOutputType::tiny(),
    ))
}

// -- (Float, Float, Float, Float, PrimitiveUnsigned, RoundingMode) --

pub fn exhaustive_float_float_float_float_unsigned_rounding_mode_sextuple_gen_var_1()
-> It<(Float, Float, Float, Float, u64, RoundingMode)> {
    Box::new(
        reshape_5_1_to_6(Box::new(lex_pairs(
            exhaustive_quintuples_xxxxy_custom_output(
                exhaustive_floats(),
                exhaustive_positive_primitive_ints::<u64>(),
                BitDistributorOutputType::normal(1),
                BitDistributorOutputType::normal(1),
                BitDistributorOutputType::normal(1),
                BitDistributorOutputType::normal(1),
                BitDistributorOutputType::tiny(),
            ),
            exhaustive_rounding_modes(),
        )))
        .filter(|(a, b, c, d, prec, rm)| {
            mul_add_mul_prec_round_valid(a, b, c, d, *prec, *rm, false)
        }),
    )
}

pub fn exhaustive_float_float_float_float_unsigned_rounding_mode_sextuple_gen_var_2()
-> It<(Float, Float, Float, Float, u64, RoundingMode)> {
    Box::new(
        reshape_5_1_to_6(Box::new(lex_pairs(
            exhaustive_quintuples_xxxxy_custom_output(
                exhaustive_mixed_extreme_floats(),
                exhaustive_positive_primitive_ints::<u64>(),
                BitDistributorOutputType::normal(1),
                BitDistributorOutputType::normal(1),
                BitDistributorOutputType::normal(1),
                BitDistributorOutputType::normal(1),
                BitDistributorOutputType::tiny(),
            ),
            exhaustive_rounding_modes(),
        )))
        .filter(|(a, b, c, d, prec, rm)| {
            mul_add_mul_prec_round_valid(a, b, c, d, *prec, *rm, false)
        }),
    )
}

pub fn exhaustive_float_float_float_float_unsigned_rounding_mode_sextuple_gen_var_3()
-> It<(Float, Float, Float, Float, u64, RoundingMode)> {
    Box::new(
        reshape_5_1_to_6(Box::new(lex_pairs(
            exhaustive_quintuples_xxxxy_custom_output(
                exhaustive_floats(),
                exhaustive_positive_primitive_ints::<u64>(),
                BitDistributorOutputType::normal(1),
                BitDistributorOutputType::normal(1),
                BitDistributorOutputType::normal(1),
                BitDistributorOutputType::normal(1),
                BitDistributorOutputType::tiny(),
            ),
            exhaustive_rounding_modes(),
        )))
        .filter(|(a, b, c, d, prec, rm)| {
            mul_add_mul_prec_round_valid(a, b, c, d, *prec, *rm, true)
        }),
    )
}

pub fn exhaustive_float_float_float_float_unsigned_rounding_mode_sextuple_gen_var_4()
-> It<(Float, Float, Float, Float, u64, RoundingMode)> {
    Box::new(
        reshape_5_1_to_6(Box::new(lex_pairs(
            exhaustive_quintuples_xxxxy_custom_output(
                exhaustive_mixed_extreme_floats(),
                exhaustive_positive_primitive_ints::<u64>(),
                BitDistributorOutputType::normal(1),
                BitDistributorOutputType::normal(1),
                BitDistributorOutputType::normal(1),
                BitDistributorOutputType::normal(1),
                BitDistributorOutputType::tiny(),
            ),
            exhaustive_rounding_modes(),
        )))
        .filter(|(a, b, c, d, prec, rm)| {
            mul_add_mul_prec_round_valid(a, b, c, d, *prec, *rm, true)
        }),
    )
}

// -- (Float, Float, Float, Float, RoundingMode) --

pub fn exhaustive_float_float_float_float_rounding_mode_quintuple_gen_var_1()
-> It<(Float, Float, Float, Float, RoundingMode)> {
    Box::new(
        reshape_4_1_to_5(Box::new(lex_pairs(
            exhaustive_quadruples_from_single(exhaustive_floats()),
            exhaustive_rounding_modes(),
        )))
        .filter(|(a, b, c, d, rm)| mul_add_mul_round_valid(a, b, c, d, *rm, false)),
    )
}

pub fn exhaustive_float_float_float_float_rounding_mode_quintuple_gen_var_2()
-> It<(Float, Float, Float, Float, RoundingMode)> {
    Box::new(
        reshape_4_1_to_5(Box::new(lex_pairs(
            exhaustive_quadruples_from_single(exhaustive_floats()),
            exhaustive_rounding_modes(),
        )))
        .filter(|(a, b, c, d, rm)| mul_add_mul_round_valid(a, b, c, d, *rm, true)),
    )
}

// -- (Float, Float, Float, Rational) --

pub fn exhaustive_float_float_float_rational_quadruple_gen() -> It<(Float, Float, Float, Rational)>
{
    Box::new(exhaustive_quadruples_xxxy_custom_output(
        exhaustive_floats(),
        exhaustive_rationals(),
        BitDistributorOutputType::normal(1),
        BitDistributorOutputType::normal(1),
        BitDistributorOutputType::normal(1),
        BitDistributorOutputType::normal(1),
    ))
}

// -- (Float, Float, Float, Rational, PrimitiveUnsigned) --

pub fn exhaustive_float_float_float_rational_unsigned_quintuple_gen_var_1()
-> It<(Float, Float, Float, Rational, u64)> {
    Box::new(exhaustive_quintuples_xxxyz_custom_output(
        exhaustive_floats(),
        exhaustive_rationals(),
        exhaustive_positive_primitive_ints::<u64>(),
        BitDistributorOutputType::normal(1),
        BitDistributorOutputType::normal(1),
        BitDistributorOutputType::normal(1),
        BitDistributorOutputType::normal(1),
        BitDistributorOutputType::tiny(),
    ))
}

// -- (Float, Float, Float, Rational, PrimitiveUnsigned, RoundingMode) --

pub fn exhaustive_float_float_float_rational_unsigned_rounding_mode_sextuple_gen_var_1()
-> It<(Float, Float, Float, Rational, u64, RoundingMode)> {
    Box::new(
        reshape_5_1_to_6(Box::new(lex_pairs(
            exhaustive_quintuples_xxxyz_custom_output(
                exhaustive_floats(),
                exhaustive_rationals(),
                exhaustive_positive_primitive_ints::<u64>(),
                BitDistributorOutputType::normal(1),
                BitDistributorOutputType::normal(1),
                BitDistributorOutputType::normal(1),
                BitDistributorOutputType::normal(1),
                BitDistributorOutputType::tiny(),
            ),
            exhaustive_rounding_modes(),
        )))
        .filter(|(x, y, z, w, prec, rm)| {
            mul_add_mul_rational_prec_round_valid(x, y, z, w, *prec, *rm, false)
        }),
    )
}

pub fn exhaustive_float_float_float_rational_unsigned_rounding_mode_sextuple_gen_var_2()
-> It<(Float, Float, Float, Rational, u64, RoundingMode)> {
    Box::new(
        reshape_5_1_to_6(Box::new(lex_pairs(
            exhaustive_quintuples_xxxyz_custom_output(
                exhaustive_mixed_extreme_floats(),
                exhaustive_rationals(),
                exhaustive_positive_primitive_ints::<u64>(),
                BitDistributorOutputType::normal(1),
                BitDistributorOutputType::normal(1),
                BitDistributorOutputType::normal(1),
                BitDistributorOutputType::normal(1),
                BitDistributorOutputType::tiny(),
            ),
            exhaustive_rounding_modes(),
        )))
        .filter(|(x, y, z, w, prec, rm)| {
            mul_add_mul_rational_prec_round_valid(x, y, z, w, *prec, *rm, false)
        }),
    )
}

pub fn exhaustive_float_float_float_rational_unsigned_rounding_mode_sextuple_gen_var_3()
-> It<(Float, Float, Float, Rational, u64, RoundingMode)> {
    Box::new(
        reshape_5_1_to_6(Box::new(lex_pairs(
            exhaustive_quintuples_xxxyz_custom_output(
                exhaustive_floats(),
                exhaustive_rationals(),
                exhaustive_positive_primitive_ints::<u64>(),
                BitDistributorOutputType::normal(1),
                BitDistributorOutputType::normal(1),
                BitDistributorOutputType::normal(1),
                BitDistributorOutputType::normal(1),
                BitDistributorOutputType::tiny(),
            ),
            exhaustive_rounding_modes(),
        )))
        .filter(|(x, y, z, w, prec, rm)| {
            mul_add_mul_rational_prec_round_valid(x, y, z, w, *prec, *rm, true)
        }),
    )
}

pub fn exhaustive_float_float_float_rational_unsigned_rounding_mode_sextuple_gen_var_4()
-> It<(Float, Float, Float, Rational, u64, RoundingMode)> {
    Box::new(
        reshape_5_1_to_6(Box::new(lex_pairs(
            exhaustive_quintuples_xxxyz_custom_output(
                exhaustive_mixed_extreme_floats(),
                exhaustive_rationals(),
                exhaustive_positive_primitive_ints::<u64>(),
                BitDistributorOutputType::normal(1),
                BitDistributorOutputType::normal(1),
                BitDistributorOutputType::normal(1),
                BitDistributorOutputType::normal(1),
                BitDistributorOutputType::tiny(),
            ),
            exhaustive_rounding_modes(),
        )))
        .filter(|(x, y, z, w, prec, rm)| {
            mul_add_mul_rational_prec_round_valid(x, y, z, w, *prec, *rm, true)
        }),
    )
}

// -- (Float, Float, Float, Rational, RoundingMode) --

pub fn exhaustive_float_float_float_rational_rounding_mode_quintuple_gen_var_1()
-> It<(Float, Float, Float, Rational, RoundingMode)> {
    Box::new(
        reshape_4_1_to_5(Box::new(lex_pairs(
            exhaustive_quadruples_xxxy_custom_output(
                exhaustive_floats(),
                exhaustive_rationals(),
                BitDistributorOutputType::normal(1),
                BitDistributorOutputType::normal(1),
                BitDistributorOutputType::normal(1),
                BitDistributorOutputType::normal(1),
            ),
            exhaustive_rounding_modes(),
        )))
        .filter(|(x, y, z, w, rm)| mul_add_mul_rational_round_valid(x, y, z, w, *rm, false)),
    )
}

pub fn exhaustive_float_float_float_rational_rounding_mode_quintuple_gen_var_2()
-> It<(Float, Float, Float, Rational, RoundingMode)> {
    Box::new(
        reshape_4_1_to_5(Box::new(lex_pairs(
            exhaustive_quadruples_xxxy_custom_output(
                exhaustive_floats(),
                exhaustive_rationals(),
                BitDistributorOutputType::normal(1),
                BitDistributorOutputType::normal(1),
                BitDistributorOutputType::normal(1),
                BitDistributorOutputType::normal(1),
            ),
            exhaustive_rounding_modes(),
        )))
        .filter(|(x, y, z, w, rm)| mul_add_mul_rational_round_valid(x, y, z, w, *rm, true)),
    )
}

// -- (Float, Float, Rational) --

pub fn exhaustive_float_float_rational_triple_gen() -> It<(Float, Float, Rational)> {
    Box::new(exhaustive_triples_xxy(
        exhaustive_floats(),
        exhaustive_rationals(),
    ))
}

// -- (Float, Float, RoundingMode) --

pub(crate) fn add_round_valid(x: &Float, y: &Float, rm: RoundingMode, extreme: bool) -> bool {
    if rm != Exact {
        true
    } else if extreme {
        x.add_round_ref_ref(y, Floor).1 == Equal
    } else if let (Some(x_prec), Some(y_prec)) = (x.get_prec(), y.get_prec()) {
        let sum = Float::exact_from(Rational::exact_from(x) + Rational::exact_from(y));
        if let Some(min_prec) = sum.get_min_prec() {
            max(x_prec, y_prec) >= min_prec
        } else {
            true
        }
    } else {
        true
    }
}

pub fn exhaustive_float_float_rounding_mode_triple_gen_var_1() -> It<(Float, Float, RoundingMode)> {
    Box::new(
        reshape_2_1_to_3(Box::new(lex_pairs(
            exhaustive_pairs_from_single(exhaustive_floats()),
            exhaustive_rounding_modes(),
        )))
        .filter(|(x, y, rm)| add_round_valid(x, y, *rm, false)),
    )
}

pub(crate) fn sub_round_valid(x: &Float, y: &Float, rm: RoundingMode, extreme: bool) -> bool {
    if rm != Exact {
        true
    } else if extreme {
        x.sub_round_ref_ref(y, Floor).1 == Equal
    } else if let (Some(x_prec), Some(y_prec)) = (x.get_prec(), y.get_prec()) {
        let diff = Float::exact_from(Rational::exact_from(x) - Rational::exact_from(y));
        if let Some(min_prec) = diff.get_min_prec() {
            max(x_prec, y_prec) >= min_prec
        } else {
            true
        }
    } else {
        true
    }
}

pub fn exhaustive_float_float_rounding_mode_triple_gen_var_2() -> It<(Float, Float, RoundingMode)> {
    Box::new(
        reshape_2_1_to_3(Box::new(lex_pairs(
            exhaustive_pairs_from_single(exhaustive_floats()),
            exhaustive_rounding_modes(),
        )))
        .filter(|(x, y, rm)| sub_round_valid(x, y, *rm, false)),
    )
}

pub fn exhaustive_float_float_rounding_mode_triple_gen_var_3() -> It<(Float, Float, RoundingMode)> {
    Box::new(exhaustive_triples_xxy(
        exhaustive_floats(),
        exhaustive_rounding_modes().filter(|&rm| rm != Exact),
    ))
}

pub fn exhaustive_float_float_rounding_mode_triple_gen_var_4() -> It<(Float, Float, RoundingMode)> {
    Box::new(
        reshape_2_1_to_3(Box::new(lex_pairs(
            exhaustive_float_pair_gen_var_2(),
            exhaustive_rounding_modes(),
        )))
        .filter(|(x, y, rm)| add_round_valid(x, y, *rm, false)),
    )
}

pub fn exhaustive_float_float_rounding_mode_triple_gen_var_5() -> It<(Float, Float, RoundingMode)> {
    Box::new(
        reshape_2_1_to_3(Box::new(lex_pairs(
            exhaustive_float_pair_gen_var_3(),
            exhaustive_rounding_modes(),
        )))
        .filter(|(x, y, rm)| add_round_valid(x, y, *rm, false)),
    )
}

pub fn exhaustive_float_float_rounding_mode_triple_gen_var_6() -> It<(Float, Float, RoundingMode)> {
    Box::new(
        reshape_2_1_to_3(Box::new(lex_pairs(
            exhaustive_float_pair_gen_var_4(),
            exhaustive_rounding_modes(),
        )))
        .filter(|(x, y, rm)| add_round_valid(x, y, *rm, false)),
    )
}

pub fn exhaustive_float_float_rounding_mode_triple_gen_var_7() -> It<(Float, Float, RoundingMode)> {
    Box::new(
        reshape_2_1_to_3(Box::new(lex_pairs(
            exhaustive_float_pair_gen_var_5(),
            exhaustive_rounding_modes(),
        )))
        .filter(|(x, y, rm)| add_round_valid(x, y, *rm, false)),
    )
}

pub fn exhaustive_float_float_rounding_mode_triple_gen_var_8() -> It<(Float, Float, RoundingMode)> {
    Box::new(
        reshape_2_1_to_3(Box::new(lex_pairs(
            exhaustive_float_pair_gen_var_6(),
            exhaustive_rounding_modes(),
        )))
        .filter(|(x, y, rm)| add_round_valid(x, y, *rm, false)),
    )
}

pub fn exhaustive_float_float_rounding_mode_triple_gen_var_9() -> It<(Float, Float, RoundingMode)> {
    Box::new(
        reshape_2_1_to_3(Box::new(lex_pairs(
            exhaustive_float_pair_gen_var_7(),
            exhaustive_rounding_modes(),
        )))
        .filter(|(x, y, rm)| add_round_valid(x, y, *rm, false)),
    )
}

pub fn exhaustive_float_float_rounding_mode_triple_gen_var_10() -> It<(Float, Float, RoundingMode)>
{
    Box::new(
        reshape_2_1_to_3(Box::new(lex_pairs(
            exhaustive_float_pair_gen_var_2(),
            exhaustive_rounding_modes(),
        )))
        .filter(|(x, y, rm)| sub_round_valid(x, y, *rm, false)),
    )
}

pub fn exhaustive_float_float_rounding_mode_triple_gen_var_11() -> It<(Float, Float, RoundingMode)>
{
    Box::new(
        reshape_2_1_to_3(Box::new(lex_pairs(
            exhaustive_float_pair_gen_var_3(),
            exhaustive_rounding_modes(),
        )))
        .filter(|(x, y, rm)| sub_round_valid(x, y, *rm, false)),
    )
}

pub fn exhaustive_float_float_rounding_mode_triple_gen_var_12() -> It<(Float, Float, RoundingMode)>
{
    Box::new(
        reshape_2_1_to_3(Box::new(lex_pairs(
            exhaustive_float_pair_gen_var_4(),
            exhaustive_rounding_modes(),
        )))
        .filter(|(x, y, rm)| sub_round_valid(x, y, *rm, false)),
    )
}

pub fn exhaustive_float_float_rounding_mode_triple_gen_var_13() -> It<(Float, Float, RoundingMode)>
{
    Box::new(
        reshape_2_1_to_3(Box::new(lex_pairs(
            exhaustive_float_pair_gen_var_5(),
            exhaustive_rounding_modes(),
        )))
        .filter(|(x, y, rm)| sub_round_valid(x, y, *rm, false)),
    )
}

pub fn exhaustive_float_float_rounding_mode_triple_gen_var_14() -> It<(Float, Float, RoundingMode)>
{
    Box::new(
        reshape_2_1_to_3(Box::new(lex_pairs(
            exhaustive_float_pair_gen_var_6(),
            exhaustive_rounding_modes(),
        )))
        .filter(|(x, y, rm)| sub_round_valid(x, y, *rm, false)),
    )
}

pub fn exhaustive_float_float_rounding_mode_triple_gen_var_15() -> It<(Float, Float, RoundingMode)>
{
    Box::new(
        reshape_2_1_to_3(Box::new(lex_pairs(
            exhaustive_float_pair_gen_var_7(),
            exhaustive_rounding_modes(),
        )))
        .filter(|(x, y, rm)| sub_round_valid(x, y, *rm, false)),
    )
}

pub(crate) fn mul_round_valid(x: &Float, y: &Float, rm: RoundingMode, extreme: bool) -> bool {
    if rm != Exact {
        true
    } else if extreme {
        x.mul_round_ref_ref(y, Floor).1 == Equal
    } else if let (Some(x_prec), Some(y_prec)) = (x.get_prec(), y.get_prec()) {
        let product = Float::exact_from(Rational::exact_from(x) * Rational::exact_from(y));
        if let Some(min_prec) = product.get_min_prec() {
            max(x_prec, y_prec) >= min_prec
        } else {
            true
        }
    } else {
        true
    }
}

pub fn exhaustive_float_float_rounding_mode_triple_gen_var_16() -> It<(Float, Float, RoundingMode)>
{
    Box::new(
        reshape_2_1_to_3(Box::new(lex_pairs(
            exhaustive_float_pair_gen_var_2(),
            exhaustive_rounding_modes(),
        )))
        .filter(|(x, y, rm)| mul_round_valid(x, y, *rm, false)),
    )
}

pub fn exhaustive_float_float_rounding_mode_triple_gen_var_17() -> It<(Float, Float, RoundingMode)>
{
    Box::new(
        reshape_2_1_to_3(Box::new(lex_pairs(
            exhaustive_float_pair_gen_var_2(),
            exhaustive_rounding_modes(),
        )))
        .filter(|(x, y, rm)| mul_round_valid(x, y, *rm, false)),
    )
}

pub fn exhaustive_float_float_rounding_mode_triple_gen_var_18() -> It<(Float, Float, RoundingMode)>
{
    Box::new(
        reshape_2_1_to_3(Box::new(lex_pairs(
            exhaustive_float_pair_gen_var_3(),
            exhaustive_rounding_modes(),
        )))
        .filter(|(x, y, rm)| mul_round_valid(x, y, *rm, false)),
    )
}

pub fn exhaustive_float_float_rounding_mode_triple_gen_var_19() -> It<(Float, Float, RoundingMode)>
{
    Box::new(
        reshape_2_1_to_3(Box::new(lex_pairs(
            exhaustive_float_pair_gen_var_4(),
            exhaustive_rounding_modes(),
        )))
        .filter(|(x, y, rm)| mul_round_valid(x, y, *rm, false)),
    )
}

pub fn exhaustive_float_float_rounding_mode_triple_gen_var_20() -> It<(Float, Float, RoundingMode)>
{
    Box::new(
        reshape_2_1_to_3(Box::new(lex_pairs(
            exhaustive_float_pair_gen_var_5(),
            exhaustive_rounding_modes(),
        )))
        .filter(|(x, y, rm)| mul_round_valid(x, y, *rm, false)),
    )
}

pub fn exhaustive_float_float_rounding_mode_triple_gen_var_21() -> It<(Float, Float, RoundingMode)>
{
    Box::new(
        reshape_2_1_to_3(Box::new(lex_pairs(
            exhaustive_float_pair_gen_var_6(),
            exhaustive_rounding_modes(),
        )))
        .filter(|(x, y, rm)| mul_round_valid(x, y, *rm, false)),
    )
}

pub fn exhaustive_float_float_rounding_mode_triple_gen_var_22() -> It<(Float, Float, RoundingMode)>
{
    Box::new(
        reshape_2_1_to_3(Box::new(lex_pairs(
            exhaustive_float_pair_gen_var_7(),
            exhaustive_rounding_modes(),
        )))
        .filter(|(x, y, rm)| mul_round_valid(x, y, *rm, false)),
    )
}

pub(crate) fn div_round_valid(x: &Float, y: &Float, rm: RoundingMode, extreme: bool) -> bool {
    if rm != Exact || *y == 0u32 {
        true
    } else if extreme {
        x.div_round_ref_ref(y, Floor).1 == Equal
    } else if let (Some(x_prec), Some(y_prec)) = (x.get_prec(), y.get_prec()) {
        if let Ok(quotient) = Float::try_from(Rational::exact_from(x) / Rational::exact_from(y)) {
            if let Some(min_prec) = quotient.get_min_prec() {
                max(x_prec, y_prec) >= min_prec
            } else {
                true
            }
        } else {
            false
        }
    } else {
        true
    }
}

pub fn exhaustive_float_float_rounding_mode_triple_gen_var_23() -> It<(Float, Float, RoundingMode)>
{
    Box::new(
        reshape_2_1_to_3(Box::new(lex_pairs(
            exhaustive_float_pair_gen_var_2(),
            exhaustive_rounding_modes(),
        )))
        .filter(|(x, y, rm)| div_round_valid(x, y, *rm, false)),
    )
}

pub fn exhaustive_float_float_rounding_mode_triple_gen_var_24() -> It<(Float, Float, RoundingMode)>
{
    Box::new(
        reshape_2_1_to_3(Box::new(lex_pairs(
            exhaustive_float_pair_gen_var_2(),
            exhaustive_rounding_modes(),
        )))
        .filter(|(x, y, rm)| div_round_valid(x, y, *rm, false)),
    )
}

pub fn exhaustive_float_float_rounding_mode_triple_gen_var_25() -> It<(Float, Float, RoundingMode)>
{
    Box::new(
        reshape_2_1_to_3(Box::new(lex_pairs(
            exhaustive_float_pair_gen_var_3(),
            exhaustive_rounding_modes(),
        )))
        .filter(|(x, y, rm)| div_round_valid(x, y, *rm, false)),
    )
}

pub fn exhaustive_float_float_rounding_mode_triple_gen_var_26() -> It<(Float, Float, RoundingMode)>
{
    Box::new(
        reshape_2_1_to_3(Box::new(lex_pairs(
            exhaustive_float_pair_gen_var_4(),
            exhaustive_rounding_modes(),
        )))
        .filter(|(x, y, rm)| div_round_valid(x, y, *rm, false)),
    )
}

pub fn exhaustive_float_float_rounding_mode_triple_gen_var_27() -> It<(Float, Float, RoundingMode)>
{
    Box::new(
        reshape_2_1_to_3(Box::new(lex_pairs(
            exhaustive_float_pair_gen_var_8(),
            exhaustive_rounding_modes(),
        )))
        .filter(|(x, y, rm)| div_round_valid(x, y, *rm, false)),
    )
}

pub fn exhaustive_float_float_rounding_mode_triple_gen_var_28() -> It<(Float, Float, RoundingMode)>
{
    Box::new(
        reshape_2_1_to_3(Box::new(lex_pairs(
            exhaustive_float_pair_gen_var_9(),
            exhaustive_rounding_modes(),
        )))
        .filter(|(x, y, rm)| div_round_valid(x, y, *rm, false)),
    )
}

pub fn exhaustive_float_float_rounding_mode_triple_gen_var_29() -> It<(Float, Float, RoundingMode)>
{
    Box::new(
        reshape_2_1_to_3(Box::new(lex_pairs(
            exhaustive_pairs_from_single(exhaustive_mixed_extreme_floats()),
            exhaustive_rounding_modes(),
        )))
        .filter(|(x, y, rm)| add_round_valid(x, y, *rm, true)),
    )
}

pub fn exhaustive_float_float_rounding_mode_triple_gen_var_30() -> It<(Float, Float, RoundingMode)>
{
    Box::new(
        reshape_2_1_to_3(Box::new(lex_pairs(
            exhaustive_pairs_from_single(exhaustive_mixed_extreme_floats()),
            exhaustive_rounding_modes(),
        )))
        .filter(|(x, y, rm)| sub_round_valid(x, y, *rm, true)),
    )
}

pub fn exhaustive_float_float_rounding_mode_triple_gen_var_31() -> It<(Float, Float, RoundingMode)>
{
    Box::new(
        reshape_2_1_to_3(Box::new(lex_pairs(
            exhaustive_pairs_from_single(exhaustive_mixed_extreme_floats()),
            exhaustive_rounding_modes(),
        )))
        .filter(|(x, y, rm)| mul_round_valid(x, y, *rm, true)),
    )
}

pub fn exhaustive_float_float_rounding_mode_triple_gen_var_32() -> It<(Float, Float, RoundingMode)>
{
    Box::new(
        reshape_2_1_to_3(Box::new(lex_pairs(
            exhaustive_pairs_from_single(exhaustive_mixed_extreme_floats()),
            exhaustive_rounding_modes(),
        )))
        .filter(|(x, y, rm)| div_round_valid(x, y, *rm, true)),
    )
}

pub(crate) fn agm_round_valid(x: &Float, y: &Float, rm: RoundingMode) -> bool {
    rm != Exact || !x.is_normal() || !y.is_normal() || *x < 0u32 || *y < 0u32 || x == y
}

pub fn exhaustive_float_float_rounding_mode_triple_gen_var_33() -> It<(Float, Float, RoundingMode)>
{
    Box::new(
        reshape_2_1_to_3(Box::new(lex_pairs(
            exhaustive_pairs_from_single(exhaustive_floats()),
            exhaustive_rounding_modes(),
        )))
        .filter(|(x, y, rm)| agm_round_valid(x, y, *rm)),
    )
}

pub fn exhaustive_float_float_rounding_mode_triple_gen_var_34() -> It<(Float, Float, RoundingMode)>
{
    Box::new(
        reshape_2_1_to_3(Box::new(lex_pairs(
            exhaustive_pairs_from_single(exhaustive_mixed_extreme_floats()),
            exhaustive_rounding_modes(),
        )))
        .filter(|(x, y, rm)| agm_round_valid(x, y, *rm)),
    )
}

pub(crate) fn hypot_round_valid(x: &Float, y: &Float, rm: RoundingMode) -> bool {
    rm != Exact || {
        let prec = max(x.significant_bits(), y.significant_bits());
        x.hypot_prec_round_ref_ref(y, prec, Floor).1 == Equal
    }
}

pub fn exhaustive_float_float_rounding_mode_triple_gen_var_43() -> It<(Float, Float, RoundingMode)>
{
    Box::new(
        reshape_2_1_to_3(Box::new(lex_pairs(
            exhaustive_pairs_from_single(exhaustive_floats()),
            exhaustive_rounding_modes(),
        )))
        .filter(|(x, y, rm)| hypot_round_valid(x, y, *rm)),
    )
}

pub fn exhaustive_float_float_rounding_mode_triple_gen_var_44() -> It<(Float, Float, RoundingMode)>
{
    Box::new(
        reshape_2_1_to_3(Box::new(lex_pairs(
            exhaustive_pairs_from_single(exhaustive_mixed_extreme_floats()),
            exhaustive_rounding_modes(),
        )))
        .filter(|(x, y, rm)| hypot_round_valid(x, y, *rm)),
    )
}

// All `(Float, Float, RoundingMode)` that are valid inputs to `Float.log_base_float_base_round`.
pub fn exhaustive_float_float_rounding_mode_triple_gen_var_35() -> It<(Float, Float, RoundingMode)>
{
    Box::new(
        reshape_2_1_to_3(Box::new(lex_pairs(
            exhaustive_pairs_from_single(exhaustive_floats()),
            exhaustive_rounding_modes(),
        )))
        .filter(|(x, y, rm)| log_base_float_base_round_valid(x, y, *rm)),
    )
}

pub fn exhaustive_float_float_rounding_mode_triple_gen_var_36() -> It<(Float, Float, RoundingMode)>
{
    Box::new(
        reshape_2_1_to_3(Box::new(lex_pairs(
            exhaustive_pairs_from_single(exhaustive_mixed_extreme_floats()),
            exhaustive_rounding_modes(),
        )))
        .filter(|(x, y, rm)| log_base_float_base_round_valid(x, y, *rm)),
    )
}

// All `(Float, Float, RoundingMode)` that are valid inputs to
// `Float.log_base_float_base_1_plus_x_round`.
pub fn exhaustive_float_float_rounding_mode_triple_gen_var_37() -> It<(Float, Float, RoundingMode)>
{
    Box::new(
        reshape_2_1_to_3(Box::new(lex_pairs(
            exhaustive_pairs_from_single(exhaustive_floats()),
            exhaustive_rounding_modes(),
        )))
        .filter(|(x, y, rm)| log_base_float_base_1_plus_x_round_valid(x, y, *rm)),
    )
}

pub fn exhaustive_float_float_rounding_mode_triple_gen_var_38() -> It<(Float, Float, RoundingMode)>
{
    Box::new(
        reshape_2_1_to_3(Box::new(lex_pairs(
            exhaustive_pairs_from_single(exhaustive_mixed_extreme_floats()),
            exhaustive_rounding_modes(),
        )))
        .filter(|(x, y, rm)| log_base_float_base_1_plus_x_round_valid(x, y, *rm)),
    )
}

pub fn exhaustive_float_float_rounding_mode_triple_gen_var_39() -> It<(Float, Float, RoundingMode)>
{
    Box::new(reshape_2_1_to_3(Box::new(lex_pairs(
        exhaustive_pairs_from_single(exhaustive_floats()),
        exhaustive_rounding_modes(),
    ))))
}

pub fn exhaustive_float_float_rounding_mode_triple_gen_var_40() -> It<(Float, Float, RoundingMode)>
{
    Box::new(
        reshape_2_1_to_3(Box::new(lex_pairs(
            exhaustive_float_pair_gen_var_2(),
            exhaustive_rounding_modes(),
        )))
        .filter(|(x, y, rm)| rem_round_valid(x, y, *rm, false)),
    )
}

pub fn exhaustive_float_float_rounding_mode_triple_gen_var_41() -> It<(Float, Float, RoundingMode)>
{
    Box::new(
        reshape_2_1_to_3(Box::new(lex_pairs(
            exhaustive_float_pair_gen_var_2(),
            exhaustive_rounding_modes(),
        )))
        .filter(|(x, y, rm)| rem_round_valid(x, y, *rm, true)),
    )
}

pub fn exhaustive_float_float_rounding_mode_triple_gen_var_42() -> It<(Float, Float, RoundingMode)>
{
    Box::new(
        reshape_2_1_to_3(Box::new(lex_pairs(
            exhaustive_float_pair_gen_var_2(),
            exhaustive_rounding_modes(),
        )))
        .filter(|(x, y, rm)| positive_difference_round_valid(x, y, *rm)),
    )
}

// -- (Float, Float, Rational, PrimitiveUnsigned) --

pub fn exhaustive_float_float_rational_unsigned_quadruple_gen_var_1()
-> It<(Float, Float, Rational, u64)> {
    Box::new(exhaustive_quadruples_xxyz_custom_output(
        exhaustive_floats(),
        exhaustive_rationals(),
        exhaustive_positive_primitive_ints::<u64>(),
        BitDistributorOutputType::normal(1),
        BitDistributorOutputType::normal(1),
        BitDistributorOutputType::normal(1),
        BitDistributorOutputType::tiny(),
    ))
}

// -- (Float, Float, Rational, PrimitiveUnsigned, RoundingMode) --

pub fn exhaustive_float_float_rational_unsigned_rounding_mode_quintuple_gen_var_1()
-> It<(Float, Float, Rational, u64, RoundingMode)> {
    Box::new(
        reshape_4_1_to_5(Box::new(lex_pairs(
            exhaustive_quadruples_xxyz_custom_output(
                exhaustive_floats(),
                exhaustive_rationals(),
                exhaustive_positive_primitive_ints::<u64>(),
                BitDistributorOutputType::normal(1),
                BitDistributorOutputType::normal(1),
                BitDistributorOutputType::normal(1),
                BitDistributorOutputType::tiny(),
            ),
            exhaustive_rounding_modes(),
        )))
        .filter(|(x, y, z, prec, rm)| {
            add_mul_rational_prec_round_valid(x, y, z, *prec, *rm, false)
        }),
    )
}

pub fn exhaustive_float_float_rational_unsigned_rounding_mode_quintuple_gen_var_2()
-> It<(Float, Float, Rational, u64, RoundingMode)> {
    Box::new(
        reshape_4_1_to_5(Box::new(lex_pairs(
            exhaustive_quadruples_xxyz_custom_output(
                exhaustive_mixed_extreme_floats(),
                exhaustive_rationals(),
                exhaustive_positive_primitive_ints::<u64>(),
                BitDistributorOutputType::normal(1),
                BitDistributorOutputType::normal(1),
                BitDistributorOutputType::normal(1),
                BitDistributorOutputType::tiny(),
            ),
            exhaustive_rounding_modes(),
        )))
        .filter(|(x, y, z, prec, rm)| {
            add_mul_rational_prec_round_valid(x, y, z, *prec, *rm, false)
        }),
    )
}

pub fn exhaustive_float_float_rational_unsigned_rounding_mode_quintuple_gen_var_3()
-> It<(Float, Float, Rational, u64, RoundingMode)> {
    Box::new(
        reshape_4_1_to_5(Box::new(lex_pairs(
            exhaustive_quadruples_xxyz_custom_output(
                exhaustive_floats(),
                exhaustive_rationals(),
                exhaustive_positive_primitive_ints::<u64>(),
                BitDistributorOutputType::normal(1),
                BitDistributorOutputType::normal(1),
                BitDistributorOutputType::normal(1),
                BitDistributorOutputType::tiny(),
            ),
            exhaustive_rounding_modes(),
        )))
        .filter(|(x, y, z, prec, rm)| add_mul_rational_prec_round_valid(x, y, z, *prec, *rm, true)),
    )
}

pub fn exhaustive_float_float_rational_unsigned_rounding_mode_quintuple_gen_var_4()
-> It<(Float, Float, Rational, u64, RoundingMode)> {
    Box::new(
        reshape_4_1_to_5(Box::new(lex_pairs(
            exhaustive_quadruples_xxyz_custom_output(
                exhaustive_mixed_extreme_floats(),
                exhaustive_rationals(),
                exhaustive_positive_primitive_ints::<u64>(),
                BitDistributorOutputType::normal(1),
                BitDistributorOutputType::normal(1),
                BitDistributorOutputType::normal(1),
                BitDistributorOutputType::tiny(),
            ),
            exhaustive_rounding_modes(),
        )))
        .filter(|(x, y, z, prec, rm)| add_mul_rational_prec_round_valid(x, y, z, *prec, *rm, true)),
    )
}

// -- (Float, Float, Rational, RoundingMode) --

pub fn exhaustive_float_float_rational_rounding_mode_quadruple_gen_var_1()
-> It<(Float, Float, Rational, RoundingMode)> {
    Box::new(
        reshape_3_1_to_4(Box::new(lex_pairs(
            exhaustive_triples_xxy(exhaustive_floats(), exhaustive_rationals()),
            exhaustive_rounding_modes(),
        )))
        .filter(|(x, y, z, rm)| add_mul_rational_round_valid(x, y, z, *rm, false)),
    )
}

pub fn exhaustive_float_float_rational_rounding_mode_quadruple_gen_var_2()
-> It<(Float, Float, Rational, RoundingMode)> {
    Box::new(
        reshape_3_1_to_4(Box::new(lex_pairs(
            exhaustive_triples_xxy(exhaustive_floats(), exhaustive_rationals()),
            exhaustive_rounding_modes(),
        )))
        .filter(|(x, y, z, rm)| add_mul_rational_round_valid(x, y, z, *rm, true)),
    )
}

// -- (Float, GaussianInteger) --

pub fn exhaustive_float_gaussian_integer_pair_gen() -> It<(Float, GaussianInteger)> {
    Box::new(exhaustive_pairs(
        exhaustive_floats(),
        exhaustive_gaussian_integers(),
    ))
}

// -- (Float, GaussianRational) --

pub fn exhaustive_float_gaussian_rational_pair_gen() -> It<(Float, GaussianRational)> {
    Box::new(exhaustive_pairs(
        exhaustive_floats(),
        exhaustive_gaussian_rationals(),
    ))
}

// -- (Float, Integer) --

pub fn exhaustive_float_integer_pair_gen() -> It<(Float, Integer)> {
    Box::new(exhaustive_pairs(exhaustive_floats(), exhaustive_integers()))
}

// All `(Float, String)` where the `String` is a valid single-conversion `%R` printf format string.
// The format strings are assembled from their parts (see `format_string_from_parts`), so every
// output is valid by construction; the field width and precision are capped so the strings and
// their outputs stay small.
pub fn exhaustive_float_string_pair_gen_var_1() -> It<(Float, String)> {
    Box::new(exhaustive_pairs(
        exhaustive_floats(),
        exhaustive_triples(
            primitive_int_increasing_inclusive_range(0, FLOAT_FORMAT_COMBO_COUNT - 1),
            exhaustive_options(primitive_int_increasing_inclusive_range(0u64, 30)),
            exhaustive_options(primitive_int_increasing_inclusive_range(0u64, 20)),
        )
        .map(|(combo, width, prec)| format_string_from_parts(combo, width, prec)),
    ))
}

// The same as var 1, but over extreme `Float`s, and restricted to the format strings whose output
// stays short for them (see `format_string_output_is_bounded`).
pub fn exhaustive_float_string_pair_gen_var_2() -> It<(Float, String)> {
    Box::new(exhaustive_pairs(
        exhaustive_extreme_floats(),
        exhaustive_triples(
            primitive_int_increasing_inclusive_range(0, FLOAT_FORMAT_COMBO_COUNT - 1),
            exhaustive_options(primitive_int_increasing_inclusive_range(0u64, 30)),
            exhaustive_options(primitive_int_increasing_inclusive_range(0u64, 20)),
        )
        .map(|(combo, width, prec)| format_string_from_parts(combo, width, prec))
        .filter(|fmt: &String| format_string_output_is_bounded(fmt)),
    ))
}

pub fn exhaustive_float_integer_pair_gen_var_1() -> It<(Float, Integer)> {
    Box::new(exhaustive_pairs(
        exhaustive_finite_floats(),
        exhaustive_integers(),
    ))
}

pub fn exhaustive_float_integer_pair_gen_var_2() -> It<(Float, Integer)> {
    Box::new(exhaustive_pairs(
        exhaustive_extreme_floats(),
        exhaustive_integers(),
    ))
}

// -- (Float, Integer, PrimitiveUnsigned) --

pub fn exhaustive_float_integer_unsigned_triple_gen_var_1<T: PrimitiveUnsigned>()
-> It<(Float, Integer, T)> {
    Box::new(exhaustive_triples_custom_output(
        exhaustive_floats(),
        exhaustive_integers(),
        exhaustive_positive_primitive_ints::<T>(),
        BitDistributorOutputType::normal(1),
        BitDistributorOutputType::normal(1),
        BitDistributorOutputType::tiny(),
    ))
}

// All `(Float, Integer, T)` where the `Float` is extreme and the `T` is unsigned, small, and
// positive.
pub fn exhaustive_float_integer_unsigned_triple_gen_var_2<T: PrimitiveUnsigned>()
-> It<(Float, Integer, T)> {
    Box::new(exhaustive_triples_custom_output(
        exhaustive_extreme_floats(),
        exhaustive_integers(),
        exhaustive_positive_primitive_ints::<T>(),
        BitDistributorOutputType::normal(1),
        BitDistributorOutputType::normal(1),
        BitDistributorOutputType::tiny(),
    ))
}

// -- (Float, Integer, PrimitiveUnsigned, RoundingMode) --

// Whether `(x, z, prec, rm)` is a valid input to `Float::pow_integer_prec_round`: `Exact` is only
// allowed when the power really is exact at the given precision.
pub fn pow_integer_prec_round_valid(x: &Float, z: &Integer, prec: u64, rm: RoundingMode) -> bool {
    rm != Exact || x.pow_integer_prec_round_ref_ref(z, prec, Floor).1 == Equal
}

pub fn exhaustive_float_integer_unsigned_rounding_mode_quadruple_gen_var_1()
-> It<(Float, Integer, u64, RoundingMode)> {
    Box::new(
        reshape_3_1_to_4(Box::new(lex_pairs(
            exhaustive_triples_custom_output(
                exhaustive_floats(),
                exhaustive_integers(),
                exhaustive_positive_primitive_ints::<u64>(),
                BitDistributorOutputType::normal(1),
                BitDistributorOutputType::normal(1),
                BitDistributorOutputType::tiny(),
            ),
            exhaustive_rounding_modes(),
        )))
        .filter(|(x, z, prec, rm)| pow_integer_prec_round_valid(x, z, *prec, *rm)),
    )
}

// All `(Float, Integer, u64, RoundingMode)` valid for `Float::pow_integer_prec_round`, where the
// `Float` is extreme.
pub fn exhaustive_float_integer_unsigned_rounding_mode_quadruple_gen_var_2()
-> It<(Float, Integer, u64, RoundingMode)> {
    Box::new(
        reshape_3_1_to_4(Box::new(lex_pairs(
            exhaustive_triples_custom_output(
                exhaustive_extreme_floats(),
                exhaustive_integers(),
                exhaustive_positive_primitive_ints::<u64>(),
                BitDistributorOutputType::normal(1),
                BitDistributorOutputType::normal(1),
                BitDistributorOutputType::tiny(),
            ),
            exhaustive_rounding_modes(),
        )))
        .filter(|(x, z, prec, rm)| pow_integer_prec_round_valid(x, z, *prec, *rm)),
    )
}

// -- (Float, Integer, Integer) --

pub fn exhaustive_float_integer_integer_triple_gen() -> It<(Float, Integer, Integer)> {
    Box::new(exhaustive_triples_xyy(
        exhaustive_floats(),
        exhaustive_integers(),
    ))
}

// -- (Float, Natural) --

pub fn exhaustive_float_natural_pair_gen() -> It<(Float, Natural)> {
    Box::new(exhaustive_pairs(exhaustive_floats(), exhaustive_naturals()))
}

pub fn exhaustive_float_natural_pair_gen_var_1() -> It<(Float, Natural)> {
    Box::new(exhaustive_pairs(
        exhaustive_finite_floats(),
        exhaustive_naturals(),
    ))
}

pub fn exhaustive_float_natural_pair_gen_var_2() -> It<(Float, Natural)> {
    Box::new(exhaustive_pairs(
        exhaustive_extreme_floats(),
        exhaustive_naturals(),
    ))
}

// -- (Float, Natural, Natural) --

pub fn exhaustive_float_natural_natural_triple_gen() -> It<(Float, Natural, Natural)> {
    Box::new(exhaustive_triples_xyy(
        exhaustive_floats(),
        exhaustive_naturals(),
    ))
}

// -- (Float, Ordering) --

pub fn exhaustive_float_ordering_pair_gen() -> It<(Float, Ordering)> {
    Box::new(exhaustive_pairs(
        exhaustive_floats(),
        exhaustive_orderings(),
    ))
}

pub fn exhaustive_float_ordering_pair_gen_var_1() -> It<(Float, Ordering)> {
    Box::new(exhaustive_pairs(
        exhaustive_extreme_floats(),
        exhaustive_orderings(),
    ))
}

// -- (Float, PrimitiveFloat) --

pub fn exhaustive_float_primitive_float_pair_gen<T: PrimitiveFloat>() -> It<(Float, T)> {
    Box::new(exhaustive_pairs(
        exhaustive_floats(),
        exhaustive_primitive_floats(),
    ))
}

pub fn exhaustive_float_primitive_float_pair_gen_var_1<T: PrimitiveFloat>() -> It<(Float, T)> {
    Box::new(exhaustive_pairs(
        exhaustive_extreme_floats(),
        exhaustive_primitive_floats(),
    ))
}

// -- (Float, PrimitiveFloat, PrimitiveFloat) --

pub fn exhaustive_float_primitive_float_primitive_float_triple_gen<T: PrimitiveFloat>()
-> It<(Float, T, T)> {
    Box::new(exhaustive_triples_xyy(
        exhaustive_floats(),
        exhaustive_primitive_floats(),
    ))
}

// -- (Float, PrimitiveSigned) --

pub fn exhaustive_float_signed_pair_gen<T: PrimitiveSigned>() -> It<(Float, T)> {
    Box::new(exhaustive_pairs(exhaustive_floats(), exhaustive_signeds()))
}

pub fn exhaustive_float_signed_pair_gen_var_1<T: PrimitiveSigned>() -> It<(Float, T)> {
    Box::new(exhaustive_pairs_big_tiny(
        exhaustive_positive_floats_with_sci_exponent(0),
        exhaustive_signeds(),
    ))
}

pub fn exhaustive_float_signed_pair_gen_var_2<T: PrimitiveSigned>() -> It<(Float, T)> {
    Box::new(exhaustive_pairs_big_tiny(
        exhaustive_floats(),
        exhaustive_signeds(),
    ))
}

pub fn exhaustive_float_signed_pair_gen_var_3<T: PrimitiveSigned>() -> It<(Float, T)> {
    Box::new(exhaustive_pairs_big_tiny(
        exhaustive_extreme_floats(),
        exhaustive_signeds(),
    ))
}

pub fn exhaustive_float_signed_pair_gen_var_4<T: PrimitiveSigned>() -> It<(Float, T)> {
    Box::new(exhaustive_pairs(
        exhaustive_extreme_floats(),
        exhaustive_signeds(),
    ))
}

// -- (Float, PrimitiveSigned, PrimitiveSigned) --

pub fn exhaustive_float_signed_signed_triple_gen<T: PrimitiveSigned>() -> It<(Float, T, T)> {
    Box::new(exhaustive_triples_xyy(
        exhaustive_floats(),
        exhaustive_signeds(),
    ))
}

// -- (Float, PrimitiveSigned, PrimitiveUnsigned) --

pub fn exhaustive_float_signed_unsigned_triple_gen_var_1<
    T: PrimitiveSigned,
    U: PrimitiveUnsigned,
>() -> It<(Float, T, U)> {
    Box::new(exhaustive_triples(
        exhaustive_floats(),
        exhaustive_signeds(),
        exhaustive_positive_primitive_ints(),
    ))
}

pub fn exhaustive_float_signed_unsigned_triple_gen_var_2<
    T: PrimitiveSigned,
    U: PrimitiveUnsigned,
>() -> It<(Float, T, U)> {
    Box::new(exhaustive_triples(
        exhaustive_extreme_floats(),
        exhaustive_signeds(),
        exhaustive_positive_primitive_ints(),
    ))
}

// -- (Float, PrimitiveSigned, PrimitiveUnsigned, RoundingMode) --

pub fn exhaustive_float_signed_unsigned_rounding_mode_quadruple_gen_var_1<T: PrimitiveSigned>()
-> It<(Float, T, u64, RoundingMode)> {
    reshape_3_1_to_4(Box::new(
        lex_pairs(
            exhaustive_triples(
                exhaustive_floats(),
                exhaustive_signeds(),
                exhaustive_positive_primitive_ints(),
            ),
            exhaustive_rounding_modes(),
        )
        .filter(|&((ref x, bits, prec), rm)| shl_prec_round_valid(x, bits, prec, rm)),
    ))
}

pub fn exhaustive_float_signed_unsigned_rounding_mode_quadruple_gen_var_2<T: PrimitiveSigned>()
-> It<(Float, T, u64, RoundingMode)> {
    reshape_3_1_to_4(Box::new(
        lex_pairs(
            exhaustive_triples(
                exhaustive_extreme_floats(),
                exhaustive_signeds(),
                exhaustive_positive_primitive_ints(),
            ),
            exhaustive_rounding_modes(),
        )
        .filter(|&((ref x, bits, prec), rm)| shl_prec_round_valid(x, bits, prec, rm)),
    ))
}

pub fn exhaustive_float_signed_unsigned_rounding_mode_quadruple_gen_var_3<T: PrimitiveSigned>()
-> It<(Float, T, u64, RoundingMode)> {
    reshape_3_1_to_4(Box::new(
        lex_pairs(
            exhaustive_triples(
                exhaustive_floats(),
                exhaustive_signeds(),
                exhaustive_positive_primitive_ints(),
            ),
            exhaustive_rounding_modes(),
        )
        .filter(|&((ref x, bits, prec), rm)| shr_prec_round_valid(x, bits, prec, rm)),
    ))
}

pub fn exhaustive_float_signed_unsigned_rounding_mode_quadruple_gen_var_4<T: PrimitiveSigned>()
-> It<(Float, T, u64, RoundingMode)> {
    reshape_3_1_to_4(Box::new(
        lex_pairs(
            exhaustive_triples(
                exhaustive_extreme_floats(),
                exhaustive_signeds(),
                exhaustive_positive_primitive_ints(),
            ),
            exhaustive_rounding_modes(),
        )
        .filter(|&((ref x, bits, prec), rm)| shr_prec_round_valid(x, bits, prec, rm)),
    ))
}

// Whether `(x, n, prec, rm)` is a valid input to `Float::pow_s_prec_round`: `Exact` is only allowed
// when the power really is exact at the given precision.
pub fn pow_s_prec_round_valid(x: &Float, n: i64, prec: u64, rm: RoundingMode) -> bool {
    rm != Exact || x.pow_s_prec_round_ref(n, prec, Floor).1 == Equal
}

pub fn exhaustive_float_signed_unsigned_rounding_mode_quadruple_gen_var_11()
-> It<(Float, i64, u64, RoundingMode)> {
    reshape_3_1_to_4(Box::new(
        lex_pairs(
            exhaustive_triples(
                exhaustive_floats(),
                exhaustive_signeds(),
                exhaustive_positive_primitive_ints(),
            ),
            exhaustive_rounding_modes(),
        )
        .filter(|&((ref x, n, prec), rm)| pow_s_prec_round_valid(x, n, prec, rm)),
    ))
}

// As `..._var_11`, but the `Float` may have an extreme exponent.
pub fn exhaustive_float_signed_unsigned_rounding_mode_quadruple_gen_var_12()
-> It<(Float, i64, u64, RoundingMode)> {
    reshape_3_1_to_4(Box::new(
        lex_pairs(
            exhaustive_triples(
                exhaustive_extreme_floats(),
                exhaustive_signeds(),
                exhaustive_positive_primitive_ints(),
            ),
            exhaustive_rounding_modes(),
        )
        .filter(|&((ref x, n, prec), rm)| pow_s_prec_round_valid(x, n, prec, rm)),
    ))
}

// -- (Float, PrimitiveSigned, RoundingMode) --

pub fn exhaustive_float_signed_rounding_mode_triple_gen_var_1<T: PrimitiveSigned>()
-> It<(Float, T, RoundingMode)> {
    reshape_2_1_to_3(Box::new(
        lex_pairs(
            exhaustive_pairs_big_tiny(exhaustive_floats(), exhaustive_signeds()),
            exhaustive_rounding_modes(),
        )
        .filter(|&((ref x, bits), rm)| shl_round_valid(x, bits, rm)),
    ))
}

pub fn exhaustive_float_signed_rounding_mode_triple_gen_var_2<T: PrimitiveSigned>()
-> It<(Float, T, RoundingMode)> {
    reshape_2_1_to_3(Box::new(
        lex_pairs(
            exhaustive_pairs_big_tiny(exhaustive_extreme_floats(), exhaustive_signeds()),
            exhaustive_rounding_modes(),
        )
        .filter(|&((ref x, bits), rm)| shl_round_valid(x, bits, rm)),
    ))
}

pub fn exhaustive_float_signed_rounding_mode_triple_gen_var_3<T: PrimitiveSigned>()
-> It<(Float, T, RoundingMode)> {
    reshape_2_1_to_3(Box::new(
        lex_pairs(
            exhaustive_pairs_big_tiny(exhaustive_floats(), exhaustive_signeds()),
            exhaustive_rounding_modes().filter(|&rm| rm != Exact),
        )
        .filter(|&((ref x, bits), rm)| shl_round_valid(x, bits, rm)),
    ))
}

pub fn exhaustive_float_signed_rounding_mode_triple_gen_var_4<T: PrimitiveSigned>()
-> It<(Float, T, RoundingMode)> {
    reshape_2_1_to_3(Box::new(
        lex_pairs(
            exhaustive_pairs_big_tiny(exhaustive_floats(), exhaustive_signeds()),
            exhaustive_rounding_modes(),
        )
        .filter(|&((ref x, bits), rm)| shr_round_valid(x, bits, rm)),
    ))
}

pub fn exhaustive_float_signed_rounding_mode_triple_gen_var_5<T: PrimitiveSigned>()
-> It<(Float, T, RoundingMode)> {
    reshape_2_1_to_3(Box::new(
        lex_pairs(
            exhaustive_pairs_big_tiny(exhaustive_extreme_floats(), exhaustive_signeds()),
            exhaustive_rounding_modes(),
        )
        .filter(|&((ref x, bits), rm)| shr_round_valid(x, bits, rm)),
    ))
}

pub fn exhaustive_float_signed_rounding_mode_triple_gen_var_6<T: PrimitiveSigned>()
-> It<(Float, T, RoundingMode)> {
    reshape_2_1_to_3(Box::new(
        lex_pairs(
            exhaustive_pairs_big_tiny(exhaustive_floats(), exhaustive_signeds()),
            exhaustive_rounding_modes().filter(|&rm| rm != Exact),
        )
        .filter(|&((ref x, bits), rm)| shr_round_valid(x, bits, rm)),
    ))
}

// -- (Float, PrimitiveUnsigned) --

pub fn exhaustive_float_unsigned_pair_gen<T: PrimitiveUnsigned>() -> It<(Float, T)> {
    Box::new(exhaustive_pairs(
        exhaustive_floats(),
        exhaustive_unsigneds(),
    ))
}

pub fn exhaustive_float_unsigned_pair_gen_var_1<T: PrimitiveUnsigned>() -> It<(Float, T)> {
    Box::new(exhaustive_pairs_big_tiny(
        exhaustive_floats(),
        exhaustive_positive_primitive_ints(),
    ))
}

pub fn exhaustive_float_unsigned_pair_gen_var_2<T: PrimitiveUnsigned>() -> It<(Float, T)> {
    Box::new(exhaustive_pairs_big_tiny(
        exhaustive_floats(),
        exhaustive_unsigneds(),
    ))
}

pub fn exhaustive_float_unsigned_pair_gen_var_3<T: PrimitiveUnsigned>() -> It<(Float, T)> {
    Box::new(exhaustive_pairs_big_tiny(
        exhaustive_extreme_floats(),
        exhaustive_unsigneds(),
    ))
}

pub fn exhaustive_float_unsigned_pair_gen_var_4<T: PrimitiveUnsigned>() -> It<(Float, T)> {
    Box::new(exhaustive_pairs_big_tiny(
        exhaustive_extreme_floats(),
        exhaustive_positive_primitive_ints(),
    ))
}

pub fn exhaustive_float_unsigned_pair_gen_var_5<T: PrimitiveUnsigned>() -> It<(Float, T)> {
    Box::new(exhaustive_pairs(
        exhaustive_extreme_floats(),
        exhaustive_unsigneds(),
    ))
}

pub fn exhaustive_float_unsigned_pair_gen_var_6<T: PrimitiveUnsigned>() -> It<(Float, T)> {
    Box::new(exhaustive_pairs_big_tiny(
        exhaustive_floats().filter(|x| *x > 0u32),
        exhaustive_positive_primitive_ints(),
    ))
}

pub fn exhaustive_float_unsigned_pair_gen_var_7<T: PrimitiveUnsigned>() -> It<(Float, T)> {
    Box::new(exhaustive_pairs_big_tiny(
        exhaustive_finite_floats(),
        exhaustive_positive_primitive_ints(),
    ))
}

pub fn exhaustive_float_unsigned_pair_gen_var_8() -> It<(Float, u8)> {
    Box::new(exhaustive_pairs_big_tiny(
        exhaustive_floats(),
        primitive_int_increasing_inclusive_range(2, 36),
    ))
}

// -- (Float, PrimitiveUnsigned, PrimitiveUnsigned) --

pub fn exhaustive_float_unsigned_unsigned_triple_gen<T: PrimitiveUnsigned>() -> It<(Float, T, T)> {
    Box::new(exhaustive_triples_xyy(
        exhaustive_floats(),
        exhaustive_unsigneds(),
    ))
}

pub fn exhaustive_float_unsigned_unsigned_triple_gen_var_1<
    T: PrimitiveUnsigned,
    U: PrimitiveUnsigned,
>() -> It<(Float, T, U)> {
    Box::new(exhaustive_triples(
        exhaustive_floats(),
        exhaustive_unsigneds(),
        exhaustive_positive_primitive_ints(),
    ))
}

pub fn exhaustive_float_unsigned_unsigned_triple_gen_var_2<
    T: PrimitiveUnsigned,
    U: PrimitiveUnsigned,
>() -> It<(Float, T, U)> {
    Box::new(exhaustive_triples(
        exhaustive_extreme_floats(),
        exhaustive_unsigneds(),
        exhaustive_positive_primitive_ints(),
    ))
}

// -- (Float, PrimitiveUnsigned, PrimitiveUnsigned, RoundingMode) --

pub fn exhaustive_float_unsigned_unsigned_rounding_mode_quadruple_gen_var_1<
    T: PrimitiveUnsigned,
>() -> It<(Float, T, u64, RoundingMode)> {
    reshape_3_1_to_4(Box::new(
        lex_pairs(
            exhaustive_triples(
                exhaustive_floats(),
                exhaustive_unsigneds(),
                exhaustive_positive_primitive_ints(),
            ),
            exhaustive_rounding_modes(),
        )
        .filter(|&((ref x, bits, prec), rm)| shl_prec_round_valid(x, bits, prec, rm)),
    ))
}

pub fn exhaustive_float_unsigned_unsigned_rounding_mode_quadruple_gen_var_2<
    T: PrimitiveUnsigned,
>() -> It<(Float, T, u64, RoundingMode)> {
    reshape_3_1_to_4(Box::new(
        lex_pairs(
            exhaustive_triples(
                exhaustive_extreme_floats(),
                exhaustive_unsigneds(),
                exhaustive_positive_primitive_ints(),
            ),
            exhaustive_rounding_modes(),
        )
        .filter(|&((ref x, bits, prec), rm)| shl_prec_round_valid(x, bits, prec, rm)),
    ))
}

pub fn exhaustive_float_unsigned_unsigned_rounding_mode_quadruple_gen_var_3<
    T: PrimitiveUnsigned,
>() -> It<(Float, T, u64, RoundingMode)> {
    reshape_3_1_to_4(Box::new(
        lex_pairs(
            exhaustive_triples(
                exhaustive_floats(),
                exhaustive_unsigneds(),
                exhaustive_positive_primitive_ints(),
            ),
            exhaustive_rounding_modes(),
        )
        .filter(|&((ref x, bits, prec), rm)| shr_prec_round_valid(x, bits, prec, rm)),
    ))
}

pub fn exhaustive_float_unsigned_unsigned_rounding_mode_quadruple_gen_var_4<
    T: PrimitiveUnsigned,
>() -> It<(Float, T, u64, RoundingMode)> {
    reshape_3_1_to_4(Box::new(
        lex_pairs(
            exhaustive_triples(
                exhaustive_extreme_floats(),
                exhaustive_unsigneds(),
                exhaustive_positive_primitive_ints(),
            ),
            exhaustive_rounding_modes(),
        )
        .filter(|&((ref x, bits, prec), rm)| shr_prec_round_valid(x, bits, prec, rm)),
    ))
}

// -- (Float, PrimitiveUnsigned, RoundingMode) --

pub fn set_prec_round_valid(x: &Float, p: u64, rm: RoundingMode) -> bool {
    rm != Exact || !x.is_finite() || x.is_zero() || x.get_prec().unwrap() <= p || {
        let significand = x.significand_ref().unwrap();
        significand_bits(significand) - significand.trailing_zeros().unwrap() <= p
    }
}

pub fn exhaustive_float_unsigned_rounding_mode_triple_gen_var_1() -> It<(Float, u64, RoundingMode)>
{
    reshape_2_1_to_3(Box::new(
        lex_pairs(
            exhaustive_pairs_big_tiny(exhaustive_floats(), exhaustive_positive_primitive_ints()),
            exhaustive_rounding_modes(),
        )
        .filter(|&((ref x, p), rm)| set_prec_round_valid(x, p, rm)),
    ))
}

pub fn square_prec_round_valid(x: &Float, prec: u64, rm: RoundingMode, extreme: bool) -> bool {
    if rm != Exact {
        true
    } else if extreme {
        x.square_prec_round_ref(prec, Floor).1 == Equal
    } else if let Ok(rx) = Rational::try_from(x) {
        let square = Float::exact_from(rx.square());
        if let Some(min_prec) = square.get_min_prec() {
            prec >= min_prec
        } else {
            true
        }
    } else {
        true
    }
}

pub fn exhaustive_float_unsigned_rounding_mode_triple_gen_var_2() -> It<(Float, u64, RoundingMode)>
{
    reshape_2_1_to_3(Box::new(
        lex_pairs(
            exhaustive_pairs_big_tiny(exhaustive_floats(), exhaustive_positive_primitive_ints()),
            exhaustive_rounding_modes(),
        )
        .filter(|&((ref x, p), rm)| square_prec_round_valid(x, p, rm, false)),
    ))
}

pub fn reciprocal_prec_round_valid(x: &Float, prec: u64, rm: RoundingMode, extreme: bool) -> bool {
    if rm != Exact || *x == 0u32 {
        true
    } else if extreme {
        x.reciprocal_prec_round_ref(prec, Floor).1 == Equal
    } else if let Ok(rx) = Rational::try_from(x) {
        if let Ok(reciprocal) = Float::try_from(rx.reciprocal()) {
            if let Some(min_prec) = reciprocal.get_min_prec() {
                prec >= min_prec
            } else {
                true
            }
        } else {
            false
        }
    } else {
        true
    }
}

pub fn exhaustive_float_unsigned_rounding_mode_triple_gen_var_3() -> It<(Float, u64, RoundingMode)>
{
    reshape_2_1_to_3(Box::new(
        lex_pairs(
            exhaustive_pairs_big_tiny(exhaustive_floats(), exhaustive_positive_primitive_ints()),
            exhaustive_rounding_modes(),
        )
        .filter(|&((ref x, p), rm)| reciprocal_prec_round_valid(x, p, rm, false)),
    ))
}

pub fn exhaustive_float_unsigned_rounding_mode_triple_gen_var_4() -> It<(Float, u64, RoundingMode)>
{
    reshape_2_1_to_3(Box::new(
        lex_pairs(
            exhaustive_pairs_big_tiny(
                exhaustive_extreme_floats(),
                exhaustive_positive_primitive_ints(),
            ),
            exhaustive_rounding_modes(),
        )
        .filter(|&((ref x, p), rm)| set_prec_round_valid(x, p, rm)),
    ))
}

pub fn shl_round_valid<T: PrimitiveInt>(x: &Float, bits: T, rm: RoundingMode) -> bool {
    rm != Exact || !x.is_finite() || x.is_zero() || {
        let exponent = x.get_exponent().unwrap();
        if let Ok(bits) = bits.try_into()
            && let Some(new_exponent) = exponent.checked_add(bits)
        {
            return (Float::MIN_EXPONENT..=Float::MAX_EXPONENT).contains(&new_exponent);
        }
        false
    }
}

pub fn shl_prec_round_valid<T: PrimitiveInt>(
    x: &Float,
    bits: T,
    prec: u64,
    rm: RoundingMode,
) -> bool {
    rm != Exact || !x.is_normal() || x.shl_prec_round_ref(bits, prec, Floor).1 == Equal
}

pub fn exhaustive_float_unsigned_rounding_mode_triple_gen_var_5<T: PrimitiveUnsigned>()
-> It<(Float, T, RoundingMode)> {
    reshape_2_1_to_3(Box::new(
        lex_pairs(
            exhaustive_pairs_big_tiny(exhaustive_floats(), exhaustive_unsigneds()),
            exhaustive_rounding_modes(),
        )
        .filter(|&((ref x, bits), rm)| shl_round_valid(x, bits, rm)),
    ))
}

pub fn exhaustive_float_unsigned_rounding_mode_triple_gen_var_6<T: PrimitiveUnsigned>()
-> It<(Float, T, RoundingMode)> {
    reshape_2_1_to_3(Box::new(
        lex_pairs(
            exhaustive_pairs_big_tiny(exhaustive_extreme_floats(), exhaustive_unsigneds()),
            exhaustive_rounding_modes(),
        )
        .filter(|&((ref x, bits), rm)| shl_round_valid(x, bits, rm)),
    ))
}

pub fn exhaustive_float_unsigned_rounding_mode_triple_gen_var_7<T: PrimitiveUnsigned>()
-> It<(Float, T, RoundingMode)> {
    reshape_2_1_to_3(Box::new(
        lex_pairs(
            exhaustive_pairs_big_tiny(exhaustive_floats(), exhaustive_unsigneds()),
            exhaustive_rounding_modes().filter(|&rm| rm != Exact),
        )
        .filter(|&((ref x, bits), rm)| shl_round_valid(x, bits, rm)),
    ))
}

pub fn shr_round_valid<T: PrimitiveInt>(x: &Float, bits: T, rm: RoundingMode) -> bool {
    rm != Exact || !x.is_finite() || x.is_zero() || {
        let exponent = x.get_exponent().unwrap();
        if let Ok(bits) = bits.try_into()
            && let Some(new_exponent) = exponent.checked_sub(bits)
        {
            return (Float::MIN_EXPONENT..=Float::MAX_EXPONENT).contains(&new_exponent);
        }
        false
    }
}

pub fn shr_prec_round_valid<T: PrimitiveInt>(
    x: &Float,
    bits: T,
    prec: u64,
    rm: RoundingMode,
) -> bool {
    rm != Exact || !x.is_normal() || x.shr_prec_round_ref(bits, prec, Floor).1 == Equal
}

pub fn exhaustive_float_unsigned_rounding_mode_triple_gen_var_8<T: PrimitiveUnsigned>()
-> It<(Float, T, RoundingMode)> {
    reshape_2_1_to_3(Box::new(
        lex_pairs(
            exhaustive_pairs_big_tiny(exhaustive_floats(), exhaustive_unsigneds()),
            exhaustive_rounding_modes(),
        )
        .filter(|&((ref x, bits), rm)| shr_round_valid(x, bits, rm)),
    ))
}

pub fn exhaustive_float_unsigned_rounding_mode_triple_gen_var_9<T: PrimitiveUnsigned>()
-> It<(Float, T, RoundingMode)> {
    reshape_2_1_to_3(Box::new(
        lex_pairs(
            exhaustive_pairs_big_tiny(exhaustive_extreme_floats(), exhaustive_unsigneds()),
            exhaustive_rounding_modes(),
        )
        .filter(|&((ref x, bits), rm)| shr_round_valid(x, bits, rm)),
    ))
}

pub fn exhaustive_float_unsigned_rounding_mode_triple_gen_var_10<T: PrimitiveUnsigned>()
-> It<(Float, T, RoundingMode)> {
    reshape_2_1_to_3(Box::new(
        lex_pairs(
            exhaustive_pairs_big_tiny(exhaustive_floats(), exhaustive_unsigneds()),
            exhaustive_rounding_modes().filter(|&rm| rm != Exact),
        )
        .filter(|&((ref x, bits), rm)| shr_round_valid(x, bits, rm)),
    ))
}

pub fn exhaustive_float_unsigned_rounding_mode_triple_gen_var_11() -> It<(Float, u64, RoundingMode)>
{
    reshape_2_1_to_3(Box::new(
        lex_pairs(
            exhaustive_pairs_big_tiny(
                exhaustive_extreme_floats(),
                exhaustive_positive_primitive_ints(),
            ),
            exhaustive_rounding_modes(),
        )
        .filter(|&((ref x, p), rm)| square_prec_round_valid(x, p, rm, true)),
    ))
}

pub fn exhaustive_float_unsigned_rounding_mode_triple_gen_var_12() -> It<(Float, u64, RoundingMode)>
{
    reshape_2_1_to_3(Box::new(
        lex_pairs(
            exhaustive_pairs_big_tiny(
                exhaustive_extreme_floats(),
                exhaustive_positive_primitive_ints(),
            ),
            exhaustive_rounding_modes(),
        )
        .filter(|&((ref x, p), rm)| reciprocal_prec_round_valid(x, p, rm, true)),
    ))
}

pub fn exhaustive_float_unsigned_rounding_mode_triple_gen_var_43() -> It<(Float, u64, RoundingMode)>
{
    reshape_2_1_to_3(Box::new(
        lex_pairs(
            exhaustive_pairs_big_tiny(
                exhaustive_extreme_floats(),
                exhaustive_positive_primitive_ints(),
            ),
            exhaustive_rounding_modes(),
        )
        .filter(|&((ref x, p), rm)| acos_prec_round_valid(x, p, rm)),
    ))
}

pub fn exhaustive_float_unsigned_rounding_mode_triple_gen_var_46() -> It<(Float, u64, RoundingMode)>
{
    reshape_2_1_to_3(Box::new(
        lex_pairs(
            exhaustive_pairs_big_tiny(
                exhaustive_extreme_floats(),
                exhaustive_positive_primitive_ints(),
            ),
            exhaustive_rounding_modes(),
        )
        .filter(|&((ref x, p), rm)| asec_prec_round_valid(x, p, rm)),
    ))
}

pub fn sqrt_prec_round_valid(x: &Float, prec: u64, rm: RoundingMode) -> bool {
    rm != Exact || x.sqrt_prec_round_ref(prec, Floor).1 == Equal
}

pub fn reciprocal_sqrt_prec_round_valid(x: &Float, prec: u64, rm: RoundingMode) -> bool {
    rm != Exact || x.reciprocal_sqrt_prec_round_ref(prec, Floor).1 == Equal
}

pub fn exhaustive_float_unsigned_rounding_mode_triple_gen_var_13() -> It<(Float, u64, RoundingMode)>
{
    reshape_2_1_to_3(Box::new(
        lex_pairs(
            exhaustive_pairs_big_tiny(exhaustive_floats(), exhaustive_positive_primitive_ints()),
            exhaustive_rounding_modes(),
        )
        .filter(|&((ref x, p), rm)| sqrt_prec_round_valid(x, p, rm)),
    ))
}

pub fn exhaustive_float_unsigned_rounding_mode_triple_gen_var_14() -> It<(Float, u64, RoundingMode)>
{
    reshape_2_1_to_3(Box::new(
        lex_pairs(
            exhaustive_pairs_big_tiny(
                exhaustive_extreme_floats(),
                exhaustive_positive_primitive_ints(),
            ),
            exhaustive_rounding_modes(),
        )
        .filter(|&((ref x, p), rm)| sqrt_prec_round_valid(x, p, rm)),
    ))
}

pub fn exhaustive_float_unsigned_rounding_mode_triple_gen_var_15() -> It<(Float, u64, RoundingMode)>
{
    reshape_2_1_to_3(Box::new(
        lex_pairs(
            exhaustive_pairs_big_tiny(exhaustive_floats(), exhaustive_positive_primitive_ints()),
            exhaustive_rounding_modes(),
        )
        .filter(|&((ref x, p), rm)| reciprocal_sqrt_prec_round_valid(x, p, rm)),
    ))
}

pub fn exhaustive_float_unsigned_rounding_mode_triple_gen_var_16() -> It<(Float, u64, RoundingMode)>
{
    reshape_2_1_to_3(Box::new(
        lex_pairs(
            exhaustive_pairs_big_tiny(
                exhaustive_extreme_floats(),
                exhaustive_positive_primitive_ints(),
            ),
            exhaustive_rounding_modes(),
        )
        .filter(|&((ref x, p), rm)| reciprocal_sqrt_prec_round_valid(x, p, rm)),
    ))
}

pub fn exhaustive_float_unsigned_rounding_mode_triple_gen_var_17() -> It<(Float, u64, RoundingMode)>
{
    reshape_2_1_to_3(Box::new(lex_pairs(
        exhaustive_pairs_big_tiny(
            exhaustive_floats().filter(|x| *x > 0u32),
            exhaustive_positive_primitive_ints(),
        ),
        exhaustive_rounding_modes(),
    )))
}

pub fn exhaustive_float_unsigned_rounding_mode_triple_gen_var_18() -> It<(Float, u64, RoundingMode)>
{
    reshape_2_1_to_3(Box::new(lex_pairs(
        exhaustive_pairs_big_tiny(
            exhaustive_finite_floats(),
            exhaustive_positive_primitive_ints(),
        ),
        exhaustive_rounding_modes(),
    )))
}

pub fn ln_prec_round_valid(x: &Float, _prec: u64, rm: RoundingMode) -> bool {
    rm != Exact || *x <= 0u32 || *x == 1u32
}

pub fn exhaustive_float_unsigned_rounding_mode_triple_gen_var_19() -> It<(Float, u64, RoundingMode)>
{
    reshape_2_1_to_3(Box::new(
        lex_pairs(
            exhaustive_pairs_big_tiny(exhaustive_floats(), exhaustive_positive_primitive_ints()),
            exhaustive_rounding_modes(),
        )
        .filter(|&((ref x, p), rm)| ln_prec_round_valid(x, p, rm)),
    ))
}

pub fn exhaustive_float_unsigned_rounding_mode_triple_gen_var_20() -> It<(Float, u64, RoundingMode)>
{
    reshape_2_1_to_3(Box::new(
        lex_pairs(
            exhaustive_pairs_big_tiny(
                exhaustive_extreme_floats(),
                exhaustive_positive_primitive_ints(),
            ),
            exhaustive_rounding_modes(),
        )
        .filter(|&((ref x, p), rm)| ln_prec_round_valid(x, p, rm)),
    ))
}

pub fn ln_1_plus_x_prec_round_valid(x: &Float, _prec: u64, rm: RoundingMode) -> bool {
    rm != Exact || *x == 0u32 || *x <= -1i32
}

pub fn exhaustive_float_unsigned_rounding_mode_triple_gen_var_21() -> It<(Float, u64, RoundingMode)>
{
    reshape_2_1_to_3(Box::new(
        lex_pairs(
            exhaustive_pairs_big_tiny(exhaustive_floats(), exhaustive_positive_primitive_ints()),
            exhaustive_rounding_modes(),
        )
        .filter(|&((ref x, p), rm)| ln_1_plus_x_prec_round_valid(x, p, rm)),
    ))
}

pub fn exhaustive_float_unsigned_rounding_mode_triple_gen_var_22() -> It<(Float, u64, RoundingMode)>
{
    reshape_2_1_to_3(Box::new(
        lex_pairs(
            exhaustive_pairs_big_tiny(
                exhaustive_extreme_floats(),
                exhaustive_positive_primitive_ints(),
            ),
            exhaustive_rounding_modes(),
        )
        .filter(|&((ref x, p), rm)| ln_1_plus_x_prec_round_valid(x, p, rm)),
    ))
}

pub fn log_base_2_prec_round_valid(x: &Float, prec: u64, rm: RoundingMode) -> bool {
    rm != Exact
        || *x <= 0u32
        || x.is_power_of_2()
            && Float::from_signed_prec(i64::from(x.get_exponent().unwrap()) - 1, prec).1 == Equal
}

pub fn exhaustive_float_unsigned_rounding_mode_triple_gen_var_23() -> It<(Float, u64, RoundingMode)>
{
    reshape_2_1_to_3(Box::new(
        lex_pairs(
            exhaustive_pairs_big_tiny(exhaustive_floats(), exhaustive_positive_primitive_ints()),
            exhaustive_rounding_modes(),
        )
        .filter(|&((ref x, p), rm)| log_base_2_prec_round_valid(x, p, rm)),
    ))
}

pub fn exhaustive_float_unsigned_rounding_mode_triple_gen_var_24() -> It<(Float, u64, RoundingMode)>
{
    reshape_2_1_to_3(Box::new(
        lex_pairs(
            exhaustive_pairs_big_tiny(
                exhaustive_extreme_floats(),
                exhaustive_positive_primitive_ints(),
            ),
            exhaustive_rounding_modes(),
        )
        .filter(|&((ref x, p), rm)| log_base_2_prec_round_valid(x, p, rm)),
    ))
}

pub fn log_base_power_of_2_prec_round_valid(
    x: &Float,
    pow: i64,
    prec: u64,
    rm: RoundingMode,
) -> bool {
    if pow == 0 {
        return false;
    }
    rm != Exact
        || !x.is_finite()
        || *x <= 0u32
        || *x == 1u32
        || x.is_power_of_2()
            && Float::from(i64::from(x.get_exponent().unwrap()) - 1)
                .div_prec(Float::from(pow), prec)
                .1
                == Equal
}

pub fn log_base_prec_round_valid(x: &Float, base: u64, prec: u64, rm: RoundingMode) -> bool {
    if base < 2 {
        return false;
    }
    if rm != Exact || !x.is_finite() || *x <= 0u32 || *x == 1u32 {
        return true;
    }
    // rm == Exact and x is finite, positive, and not 1: exact only when log_base(x) is a rational
    // that is representable at the target precision.
    if base.is_power_of_2() {
        return log_base_power_of_2_prec_round_valid(x, i64::from(base.trailing_zeros()), prec, rm);
    }
    match rational_log_base(x, base) {
        Some(q) => Float::from_rational_prec(q, prec).1 == Equal,
        None => false,
    }
}

pub fn exhaustive_float_unsigned_unsigned_rounding_mode_quadruple_gen_var_5()
-> It<(Float, u64, u64, RoundingMode)> {
    reshape_3_1_to_4(Box::new(
        lex_pairs(
            exhaustive_triples(
                exhaustive_floats(),
                primitive_int_increasing_inclusive_range(2, u64::MAX),
                exhaustive_positive_primitive_ints(),
            ),
            exhaustive_rounding_modes(),
        )
        .filter(|&((ref x, base, prec), rm)| log_base_prec_round_valid(x, base, prec, rm)),
    ))
}

pub fn exhaustive_float_unsigned_unsigned_rounding_mode_quadruple_gen_var_6()
-> It<(Float, u64, u64, RoundingMode)> {
    reshape_3_1_to_4(Box::new(
        lex_pairs(
            exhaustive_triples(
                exhaustive_extreme_floats(),
                primitive_int_increasing_inclusive_range(2, u64::MAX),
                exhaustive_positive_primitive_ints(),
            ),
            exhaustive_rounding_modes(),
        )
        .filter(|&((ref x, base, prec), rm)| log_base_prec_round_valid(x, base, prec, rm)),
    ))
}

pub fn log_base_1_plus_x_prec_round_valid(
    x: &Float,
    base: u64,
    prec: u64,
    rm: RoundingMode,
) -> bool {
    if base < 2 {
        return false;
    }
    if rm != Exact || !x.is_finite() || *x == 0u32 || *x <= -1i32 {
        return true;
    }
    if base.is_power_of_2() {
        return log_base_power_of_2_1_plus_x_prec_round_valid(
            x,
            i64::from(base.trailing_zeros()),
            prec,
            rm,
        );
    }
    // rm == Exact and x is finite, nonzero, and > -1: exact only when 1 + x = g^m and m / e_base is
    // representable at the target precision.
    log_base_1_plus_x_rational(x, base)
        .is_some_and(|q| Float::from_rational_prec(q, prec).1 == Equal)
}

pub fn exhaustive_float_unsigned_unsigned_rounding_mode_quadruple_gen_var_7()
-> It<(Float, u64, u64, RoundingMode)> {
    reshape_3_1_to_4(Box::new(
        lex_pairs(
            exhaustive_triples(
                exhaustive_floats(),
                primitive_int_increasing_inclusive_range(2, u64::MAX),
                exhaustive_positive_primitive_ints(),
            ),
            exhaustive_rounding_modes(),
        )
        .filter(|&((ref x, base, prec), rm)| log_base_1_plus_x_prec_round_valid(x, base, prec, rm)),
    ))
}

pub fn exhaustive_float_unsigned_unsigned_rounding_mode_quadruple_gen_var_8()
-> It<(Float, u64, u64, RoundingMode)> {
    reshape_3_1_to_4(Box::new(
        lex_pairs(
            exhaustive_triples(
                exhaustive_extreme_floats(),
                primitive_int_increasing_inclusive_range(2, u64::MAX),
                exhaustive_positive_primitive_ints(),
            ),
            exhaustive_rounding_modes(),
        )
        .filter(|&((ref x, base, prec), rm)| log_base_1_plus_x_prec_round_valid(x, base, prec, rm)),
    ))
}

pub fn exhaustive_float_signed_unsigned_rounding_mode_quadruple_gen_var_5()
-> It<(Float, i64, u64, RoundingMode)> {
    reshape_3_1_to_4(Box::new(
        lex_pairs(
            exhaustive_triples(
                exhaustive_floats(),
                exhaustive_nonzero_signeds(),
                exhaustive_positive_primitive_ints(),
            ),
            exhaustive_rounding_modes(),
        )
        .filter(|&((ref x, pow, prec), rm)| log_base_power_of_2_prec_round_valid(x, pow, prec, rm)),
    ))
}

pub fn exhaustive_float_signed_unsigned_rounding_mode_quadruple_gen_var_6()
-> It<(Float, i64, u64, RoundingMode)> {
    reshape_3_1_to_4(Box::new(
        lex_pairs(
            exhaustive_triples(
                exhaustive_extreme_floats(),
                exhaustive_nonzero_signeds(),
                exhaustive_positive_primitive_ints(),
            ),
            exhaustive_rounding_modes(),
        )
        .filter(|&((ref x, pow, prec), rm)| log_base_power_of_2_prec_round_valid(x, pow, prec, rm)),
    ))
}

pub fn log_base_2_1_plus_x_prec_round_valid(x: &Float, _prec: u64, rm: RoundingMode) -> bool {
    rm != Exact || *x == 0u32 || *x <= -1i32
}

pub fn log_base_power_of_2_1_plus_x_prec_round_valid(
    x: &Float,
    pow: i64,
    prec: u64,
    rm: RoundingMode,
) -> bool {
    if pow == 0 {
        return false;
    }
    // For `Exact` the result must be representable: this happens when `x` is special (NaN,
    // infinite, zero, or at most -1, all of which give NaN, an infinity, or a signed zero), or when
    // `1 + x = 2^m` and `m / pow` rounds exactly at `prec`.
    rm != Exact
        || !x.is_finite()
        || *x == 0u32
        || *x <= -1i32
        || crate::float::exponential::log_base_2_1_plus_x::log_base_2_1_plus_x_exact(x)
            .is_some_and(|m| Float::from(m).div_prec(Float::from(pow), prec).1 == Equal)
}

pub fn exhaustive_float_signed_unsigned_rounding_mode_quadruple_gen_var_7()
-> It<(Float, i64, u64, RoundingMode)> {
    reshape_3_1_to_4(Box::new(
        lex_pairs(
            exhaustive_triples(
                exhaustive_floats(),
                exhaustive_nonzero_signeds(),
                exhaustive_positive_primitive_ints(),
            ),
            exhaustive_rounding_modes(),
        )
        .filter(|&((ref x, pow, prec), rm)| {
            log_base_power_of_2_1_plus_x_prec_round_valid(x, pow, prec, rm)
        }),
    ))
}

pub fn exhaustive_float_signed_unsigned_rounding_mode_quadruple_gen_var_8()
-> It<(Float, i64, u64, RoundingMode)> {
    reshape_3_1_to_4(Box::new(
        lex_pairs(
            exhaustive_triples(
                exhaustive_extreme_floats(),
                exhaustive_nonzero_signeds(),
                exhaustive_positive_primitive_ints(),
            ),
            exhaustive_rounding_modes(),
        )
        .filter(|&((ref x, pow, prec), rm)| {
            log_base_power_of_2_1_plus_x_prec_round_valid(x, pow, prec, rm)
        }),
    ))
}

pub fn exhaustive_float_unsigned_rounding_mode_triple_gen_var_25() -> It<(Float, u64, RoundingMode)>
{
    reshape_2_1_to_3(Box::new(
        lex_pairs(
            exhaustive_pairs_big_tiny(exhaustive_floats(), exhaustive_positive_primitive_ints()),
            exhaustive_rounding_modes(),
        )
        .filter(|&((ref x, p), rm)| log_base_2_1_plus_x_prec_round_valid(x, p, rm)),
    ))
}

pub fn exhaustive_float_unsigned_rounding_mode_triple_gen_var_26() -> It<(Float, u64, RoundingMode)>
{
    reshape_2_1_to_3(Box::new(
        lex_pairs(
            exhaustive_pairs_big_tiny(
                exhaustive_extreme_floats(),
                exhaustive_positive_primitive_ints(),
            ),
            exhaustive_rounding_modes(),
        )
        .filter(|&((ref x, p), rm)| log_base_2_1_plus_x_prec_round_valid(x, p, rm)),
    ))
}

// Whether `(x, n, prec, rm)` is a valid input to `Float::pow_u_prec_round`: `Exact` is only allowed
// when the power really is exact at the given precision.
pub fn pow_u_prec_round_valid(x: &Float, n: u64, prec: u64, rm: RoundingMode) -> bool {
    rm != Exact || x.pow_u_prec_round_ref(n, prec, Floor).1 == Equal
}

pub fn exhaustive_float_unsigned_unsigned_rounding_mode_quadruple_gen_var_9()
-> It<(Float, u64, u64, RoundingMode)> {
    reshape_3_1_to_4(Box::new(
        lex_pairs(
            exhaustive_triples(
                exhaustive_floats(),
                exhaustive_unsigneds(),
                exhaustive_positive_primitive_ints(),
            ),
            exhaustive_rounding_modes(),
        )
        .filter(|&((ref x, n, prec), rm)| pow_u_prec_round_valid(x, n, prec, rm)),
    ))
}

// As `..._var_9`, but the `Float` may have an extreme exponent.
pub fn exhaustive_float_unsigned_unsigned_rounding_mode_quadruple_gen_var_10()
-> It<(Float, u64, u64, RoundingMode)> {
    reshape_3_1_to_4(Box::new(
        lex_pairs(
            exhaustive_triples(
                exhaustive_extreme_floats(),
                exhaustive_unsigneds(),
                exhaustive_positive_primitive_ints(),
            ),
            exhaustive_rounding_modes(),
        )
        .filter(|&((ref x, n, prec), rm)| pow_u_prec_round_valid(x, n, prec, rm)),
    ))
}

// Whether `(exp, base, prec, rm)` is a valid input to `Float::unsigned_pow_prec_round`: `Exact` is
// only allowed when base^exp is exactly representable at the given precision.
pub fn unsigned_pow_prec_round_valid(exp: &Float, base: u64, prec: u64, rm: RoundingMode) -> bool {
    rm != Exact || Float::unsigned_pow_prec_round_ref(base, exp, prec, Floor).1 == Equal
}

pub fn exhaustive_float_unsigned_unsigned_rounding_mode_quadruple_gen_var_11()
-> It<(Float, u64, u64, RoundingMode)> {
    reshape_3_1_to_4(Box::new(
        lex_pairs(
            exhaustive_triples(
                exhaustive_floats(),
                exhaustive_unsigneds(),
                exhaustive_positive_primitive_ints(),
            ),
            exhaustive_rounding_modes(),
        )
        .filter(|&((ref x, n, prec), rm)| unsigned_pow_prec_round_valid(x, n, prec, rm)),
    ))
}

// As `..._var_11`, but the `Float` may have an extreme exponent.
pub fn exhaustive_float_unsigned_unsigned_rounding_mode_quadruple_gen_var_12()
-> It<(Float, u64, u64, RoundingMode)> {
    reshape_3_1_to_4(Box::new(
        lex_pairs(
            exhaustive_triples(
                exhaustive_extreme_floats(),
                exhaustive_unsigneds(),
                exhaustive_positive_primitive_ints(),
            ),
            exhaustive_rounding_modes(),
        )
        .filter(|&((ref x, n, prec), rm)| unsigned_pow_prec_round_valid(x, n, prec, rm)),
    ))
}

// Whether `(x, base, prec, rm)` is a valid input to `Float::unsigned_pow_x_minus_1_prec_round`:
// `Exact` is only allowed when base^x - 1 is exactly representable at the given precision.
pub fn unsigned_pow_x_minus_1_prec_round_valid(
    x: &Float,
    base: u64,
    prec: u64,
    rm: RoundingMode,
) -> bool {
    rm != Exact || Float::unsigned_pow_x_minus_1_prec_round_ref(base, x, prec, Floor).1 == Equal
}

pub fn exhaustive_float_unsigned_unsigned_rounding_mode_quadruple_gen_var_34()
-> It<(Float, u64, u64, RoundingMode)> {
    reshape_3_1_to_4(Box::new(
        lex_pairs(
            exhaustive_triples(
                exhaustive_floats(),
                exhaustive_unsigneds(),
                exhaustive_positive_primitive_ints(),
            ),
            exhaustive_rounding_modes(),
        )
        .filter(|&((ref x, n, prec), rm)| unsigned_pow_x_minus_1_prec_round_valid(x, n, prec, rm)),
    ))
}

// As `..._var_34`, but the `Float` may have an extreme exponent.
pub fn exhaustive_float_unsigned_unsigned_rounding_mode_quadruple_gen_var_35()
-> It<(Float, u64, u64, RoundingMode)> {
    reshape_3_1_to_4(Box::new(
        lex_pairs(
            exhaustive_triples(
                exhaustive_extreme_floats(),
                exhaustive_unsigneds(),
                exhaustive_positive_primitive_ints(),
            ),
            exhaustive_rounding_modes(),
        )
        .filter(|&((ref x, n, prec), rm)| unsigned_pow_x_minus_1_prec_round_valid(x, n, prec, rm)),
    ))
}

// -- (PrimitiveUnsigned, PrimitiveUnsigned, PrimitiveUnsigned, RoundingMode) --

// Whether `(x, y, prec, rm)` is a valid input to `Float::unsigned_pow_unsigned_prec_round`: `Exact`
// is only allowed when x^y is exactly representable at the given precision.
pub fn unsigned_pow_unsigned_prec_round_valid(x: u64, y: u64, prec: u64, rm: RoundingMode) -> bool {
    rm != Exact || Float::unsigned_pow_unsigned_prec_round(x, y, prec, Floor).1 == Equal
}

pub fn exhaustive_unsigned_unsigned_unsigned_rounding_mode_quadruple_gen_var_1()
-> It<(u64, u64, u64, RoundingMode)> {
    reshape_3_1_to_4(Box::new(
        lex_pairs(
            exhaustive_triples_custom_output(
                exhaustive_unsigneds(),
                exhaustive_unsigneds(),
                exhaustive_positive_primitive_ints(),
                BitDistributorOutputType::normal(1),
                BitDistributorOutputType::normal(1),
                BitDistributorOutputType::tiny(),
            ),
            exhaustive_rounding_modes(),
        )
        .filter(|&((x, y, prec), rm)| unsigned_pow_unsigned_prec_round_valid(x, y, prec, rm)),
    ))
}

// -- (Float, Rational) --

pub fn exhaustive_float_rational_pair_gen() -> It<(Float, Rational)> {
    Box::new(exhaustive_pairs(
        exhaustive_floats(),
        exhaustive_rationals(),
    ))
}

pub fn exhaustive_float_rational_pair_gen_var_1() -> It<(Float, Rational)> {
    Box::new(exhaustive_pairs(
        exhaustive_finite_floats(),
        exhaustive_rationals(),
    ))
}

pub fn exhaustive_float_rational_pair_gen_var_2() -> It<(Float, Rational)> {
    Box::new(exhaustive_pairs(
        exhaustive_extreme_floats(),
        exhaustive_rationals(),
    ))
}

// -- (Float, Rational, PrimitiveUnsigned) --

pub fn exhaustive_float_rational_unsigned_triple_gen_var_1<T: PrimitiveUnsigned>()
-> It<(Float, Rational, T)> {
    Box::new(exhaustive_triples_custom_output(
        exhaustive_floats(),
        exhaustive_rationals(),
        exhaustive_positive_primitive_ints::<T>(),
        BitDistributorOutputType::normal(1),
        BitDistributorOutputType::normal(1),
        BitDistributorOutputType::tiny(),
    ))
}

pub fn exhaustive_float_rational_unsigned_triple_gen_var_2<T: PrimitiveUnsigned>()
-> It<(Float, Rational, T)> {
    Box::new(exhaustive_triples_custom_output(
        exhaustive_extreme_floats(),
        exhaustive_rationals(),
        exhaustive_positive_primitive_ints::<T>(),
        BitDistributorOutputType::normal(1),
        BitDistributorOutputType::normal(1),
        BitDistributorOutputType::tiny(),
    ))
}

// -- (Float, Rational, PrimitiveUnsigned, RoundingMode) --

pub(crate) fn add_rational_prec_round_valid(
    x: &Float,
    y: &Rational,
    prec: u64,
    rm: RoundingMode,
) -> bool {
    if rm != Exact {
        return true;
    }
    if let Ok(rx) = Rational::try_from(x) {
        if let Ok(sum) = Float::try_from(rx + y) {
            if let Some(min_prec) = sum.get_min_prec() {
                prec >= min_prec
            } else {
                true
            }
        } else {
            false
        }
    } else {
        true
    }
}

pub fn exhaustive_float_rational_unsigned_rounding_mode_quadruple_gen_var_1()
-> It<(Float, Rational, u64, RoundingMode)> {
    Box::new(
        reshape_3_1_to_4(Box::new(lex_pairs(
            exhaustive_triples_custom_output(
                exhaustive_floats(),
                exhaustive_rationals(),
                exhaustive_positive_primitive_ints(),
                BitDistributorOutputType::normal(1),
                BitDistributorOutputType::normal(1),
                BitDistributorOutputType::tiny(),
            ),
            exhaustive_rounding_modes(),
        )))
        .filter(|(x, y, prec, rm)| add_rational_prec_round_valid(x, y, *prec, *rm)),
    )
}

pub(crate) fn sub_rational_prec_round_valid(
    x: &Float,
    y: &Rational,
    prec: u64,
    rm: RoundingMode,
) -> bool {
    if rm != Exact {
        return true;
    }
    if let Ok(rx) = Rational::try_from(x) {
        if let Ok(diff) = Float::try_from(rx - y) {
            if let Some(min_prec) = diff.get_min_prec() {
                prec >= min_prec
            } else {
                true
            }
        } else {
            false
        }
    } else {
        true
    }
}

pub fn exhaustive_float_rational_unsigned_rounding_mode_quadruple_gen_var_2()
-> It<(Float, Rational, u64, RoundingMode)> {
    Box::new(
        reshape_3_1_to_4(Box::new(lex_pairs(
            exhaustive_triples_custom_output(
                exhaustive_floats(),
                exhaustive_rationals(),
                exhaustive_positive_primitive_ints(),
                BitDistributorOutputType::normal(1),
                BitDistributorOutputType::normal(1),
                BitDistributorOutputType::tiny(),
            ),
            exhaustive_rounding_modes(),
        )))
        .filter(|(x, y, prec, rm)| sub_rational_prec_round_valid(x, y, *prec, *rm)),
    )
}

pub(crate) fn mul_rational_prec_round_valid(
    x: &Float,
    y: &Rational,
    prec: u64,
    rm: RoundingMode,
) -> bool {
    if rm != Exact {
        return true;
    }
    if let Ok(rx) = Rational::try_from(x) {
        if let Ok(product) = Float::try_from(rx * y) {
            if let Some(min_prec) = product.get_min_prec() {
                prec >= min_prec
            } else {
                true
            }
        } else {
            false
        }
    } else {
        true
    }
}

pub fn exhaustive_float_rational_unsigned_rounding_mode_quadruple_gen_var_3()
-> It<(Float, Rational, u64, RoundingMode)> {
    Box::new(
        reshape_3_1_to_4(Box::new(lex_pairs(
            exhaustive_triples_custom_output(
                exhaustive_floats(),
                exhaustive_rationals(),
                exhaustive_positive_primitive_ints(),
                BitDistributorOutputType::normal(1),
                BitDistributorOutputType::normal(1),
                BitDistributorOutputType::tiny(),
            ),
            exhaustive_rounding_modes(),
        )))
        .filter(|(x, y, prec, rm)| mul_rational_prec_round_valid(x, y, *prec, *rm)),
    )
}

pub(crate) fn div_rational_prec_round_valid(
    x: &Float,
    y: &Rational,
    prec: u64,
    rm: RoundingMode,
) -> bool {
    if rm != Exact || *y == 0u32 {
        return true;
    }
    if let Ok(rx) = Rational::try_from(x) {
        if let Ok(quotient) = Float::try_from(rx / y) {
            if let Some(min_prec) = quotient.get_min_prec() {
                prec >= min_prec
            } else {
                true
            }
        } else {
            false
        }
    } else {
        true
    }
}

pub fn exhaustive_float_rational_unsigned_rounding_mode_quadruple_gen_var_4()
-> It<(Float, Rational, u64, RoundingMode)> {
    Box::new(
        reshape_3_1_to_4(Box::new(lex_pairs(
            exhaustive_triples_custom_output(
                exhaustive_floats(),
                exhaustive_rationals(),
                exhaustive_positive_primitive_ints(),
                BitDistributorOutputType::normal(1),
                BitDistributorOutputType::normal(1),
                BitDistributorOutputType::tiny(),
            ),
            exhaustive_rounding_modes(),
        )))
        .filter(|(x, y, prec, rm)| div_rational_prec_round_valid(x, y, *prec, *rm)),
    )
}

pub(crate) fn rational_div_float_prec_round_valid(
    x: &Float,
    y: &Rational,
    prec: u64,
    rm: RoundingMode,
) -> bool {
    if rm != Exact || *x == 0u32 {
        return true;
    }
    if let Ok(rx) = Rational::try_from(x) {
        if let Ok(quotient) = Float::try_from(y / rx) {
            if let Some(min_prec) = quotient.get_min_prec() {
                prec >= min_prec
            } else {
                true
            }
        } else {
            false
        }
    } else {
        true
    }
}

pub fn exhaustive_float_rational_unsigned_rounding_mode_quadruple_gen_var_5()
-> It<(Float, Rational, u64, RoundingMode)> {
    Box::new(
        reshape_3_1_to_4(Box::new(lex_pairs(
            exhaustive_triples_custom_output(
                exhaustive_floats(),
                exhaustive_rationals(),
                exhaustive_positive_primitive_ints(),
                BitDistributorOutputType::normal(1),
                BitDistributorOutputType::normal(1),
                BitDistributorOutputType::tiny(),
            ),
            exhaustive_rounding_modes(),
        )))
        .filter(|(x, y, prec, rm)| rational_div_float_prec_round_valid(x, y, *prec, *rm)),
    )
}

pub fn exhaustive_float_rational_unsigned_rounding_mode_quadruple_gen_var_6()
-> It<(Float, Rational, u64, RoundingMode)> {
    Box::new(
        reshape_3_1_to_4(Box::new(lex_pairs(
            exhaustive_triples_custom_output(
                exhaustive_extreme_floats(),
                exhaustive_rationals(),
                exhaustive_positive_primitive_ints(),
                BitDistributorOutputType::normal(1),
                BitDistributorOutputType::normal(1),
                BitDistributorOutputType::tiny(),
            ),
            exhaustive_rounding_modes(),
        )))
        .filter(|(x, y, prec, rm)| add_rational_prec_round_valid(x, y, *prec, *rm)),
    )
}

pub fn exhaustive_float_rational_unsigned_rounding_mode_quadruple_gen_var_7()
-> It<(Float, Rational, u64, RoundingMode)> {
    Box::new(
        reshape_3_1_to_4(Box::new(lex_pairs(
            exhaustive_triples_custom_output(
                exhaustive_extreme_floats(),
                exhaustive_rationals(),
                exhaustive_positive_primitive_ints(),
                BitDistributorOutputType::normal(1),
                BitDistributorOutputType::normal(1),
                BitDistributorOutputType::tiny(),
            ),
            exhaustive_rounding_modes(),
        )))
        .filter(|(x, y, prec, rm)| sub_rational_prec_round_valid(x, y, *prec, *rm)),
    )
}

pub fn exhaustive_float_rational_unsigned_rounding_mode_quadruple_gen_var_8()
-> It<(Float, Rational, u64, RoundingMode)> {
    Box::new(
        reshape_3_1_to_4(Box::new(lex_pairs(
            exhaustive_triples_custom_output(
                exhaustive_extreme_floats(),
                exhaustive_rationals(),
                exhaustive_positive_primitive_ints(),
                BitDistributorOutputType::normal(1),
                BitDistributorOutputType::normal(1),
                BitDistributorOutputType::tiny(),
            ),
            exhaustive_rounding_modes(),
        )))
        .filter(|(x, y, prec, rm)| mul_rational_prec_round_valid(x, y, *prec, *rm)),
    )
}

pub fn exhaustive_float_rational_unsigned_rounding_mode_quadruple_gen_var_9()
-> It<(Float, Rational, u64, RoundingMode)> {
    Box::new(
        reshape_3_1_to_4(Box::new(lex_pairs(
            exhaustive_triples_custom_output(
                exhaustive_extreme_floats(),
                exhaustive_rationals(),
                exhaustive_positive_primitive_ints(),
                BitDistributorOutputType::normal(1),
                BitDistributorOutputType::normal(1),
                BitDistributorOutputType::tiny(),
            ),
            exhaustive_rounding_modes(),
        )))
        .filter(|(x, y, prec, rm)| div_rational_prec_round_valid(x, y, *prec, *rm)),
    )
}

pub fn exhaustive_float_rational_unsigned_rounding_mode_quadruple_gen_var_10()
-> It<(Float, Rational, u64, RoundingMode)> {
    Box::new(
        reshape_3_1_to_4(Box::new(lex_pairs(
            exhaustive_triples_custom_output(
                exhaustive_extreme_floats(),
                exhaustive_rationals(),
                exhaustive_positive_primitive_ints(),
                BitDistributorOutputType::normal(1),
                BitDistributorOutputType::normal(1),
                BitDistributorOutputType::tiny(),
            ),
            exhaustive_rounding_modes(),
        )))
        .filter(|(x, y, prec, rm)| rational_div_float_prec_round_valid(x, y, *prec, *rm)),
    )
}

pub fn log_base_rational_base_prec_round_valid(
    x: &Float,
    base: &Rational,
    prec: u64,
    rm: RoundingMode,
) -> bool {
    if *base <= 1u32 {
        // The base must be greater than 1.
        return false;
    }
    if rm != Exact || !x.is_finite() || *x <= 0u32 || *x == 1u32 {
        return true;
    }
    // rm == Exact and x is finite, positive, and not 1: exact only when log_base(x) is rational and
    // representable at the target precision.
    rational_log_base_rational_base(x, base)
        .is_some_and(|q| Float::from_rational_prec(q, prec).1 == Equal)
}

pub fn exhaustive_float_rational_unsigned_rounding_mode_quadruple_gen_var_11()
-> It<(Float, Rational, u64, RoundingMode)> {
    Box::new(
        reshape_3_1_to_4(Box::new(lex_pairs(
            exhaustive_triples_custom_output(
                exhaustive_floats(),
                exhaustive_rationals(),
                exhaustive_positive_primitive_ints(),
                BitDistributorOutputType::normal(1),
                BitDistributorOutputType::normal(1),
                BitDistributorOutputType::tiny(),
            ),
            exhaustive_rounding_modes(),
        )))
        .filter(|(x, y, prec, rm)| log_base_rational_base_prec_round_valid(x, y, *prec, *rm)),
    )
}

pub fn exhaustive_float_rational_unsigned_rounding_mode_quadruple_gen_var_12()
-> It<(Float, Rational, u64, RoundingMode)> {
    Box::new(
        reshape_3_1_to_4(Box::new(lex_pairs(
            exhaustive_triples_custom_output(
                exhaustive_extreme_floats(),
                exhaustive_rationals(),
                exhaustive_positive_primitive_ints(),
                BitDistributorOutputType::normal(1),
                BitDistributorOutputType::normal(1),
                BitDistributorOutputType::tiny(),
            ),
            exhaustive_rounding_modes(),
        )))
        .filter(|(x, y, prec, rm)| log_base_rational_base_prec_round_valid(x, y, *prec, *rm)),
    )
}

pub fn pow_rational_prec_round_valid(x: &Float, y: &Rational, prec: u64, rm: RoundingMode) -> bool {
    // For `Exact`, the power is representable exactly iff computing it toward negative infinity is
    // already exact.
    rm != Exact || Float::pow_rational_prec_round_ref_ref(x, y, prec, Floor).1 == Equal
}

pub fn exhaustive_float_rational_unsigned_rounding_mode_quadruple_gen_var_15()
-> It<(Float, Rational, u64, RoundingMode)> {
    Box::new(
        reshape_3_1_to_4(Box::new(lex_pairs(
            exhaustive_triples_custom_output(
                exhaustive_floats(),
                exhaustive_rationals(),
                exhaustive_positive_primitive_ints(),
                BitDistributorOutputType::normal(1),
                BitDistributorOutputType::normal(1),
                BitDistributorOutputType::tiny(),
            ),
            exhaustive_rounding_modes(),
        )))
        .filter(|(x, y, prec, rm)| pow_rational_prec_round_valid(x, y, *prec, *rm)),
    )
}

pub fn exhaustive_float_rational_unsigned_rounding_mode_quadruple_gen_var_16()
-> It<(Float, Rational, u64, RoundingMode)> {
    Box::new(
        reshape_3_1_to_4(Box::new(lex_pairs(
            exhaustive_triples_custom_output(
                exhaustive_extreme_floats(),
                exhaustive_rationals(),
                exhaustive_positive_primitive_ints(),
                BitDistributorOutputType::normal(1),
                BitDistributorOutputType::normal(1),
                BitDistributorOutputType::tiny(),
            ),
            exhaustive_rounding_modes(),
        )))
        .filter(|(x, y, prec, rm)| pow_rational_prec_round_valid(x, y, *prec, *rm)),
    )
}

pub fn exhaustive_float_rational_unsigned_rounding_mode_quadruple_gen_var_17()
-> It<(Float, Rational, u64, RoundingMode)> {
    Box::new(
        reshape_3_1_to_4(Box::new(lex_pairs(
            exhaustive_triples_custom_output(
                exhaustive_floats(),
                exhaustive_rationals(),
                exhaustive_positive_primitive_ints(),
                BitDistributorOutputType::normal(1),
                BitDistributorOutputType::normal(1),
                BitDistributorOutputType::tiny(),
            ),
            exhaustive_rounding_modes(),
        )))
        .filter(|(x, y, prec, rm)| rem_rational_prec_round_valid(x, y, *prec, *rm, false)),
    )
}

pub fn exhaustive_float_rational_unsigned_rounding_mode_quadruple_gen_var_18()
-> It<(Float, Rational, u64, RoundingMode)> {
    Box::new(
        reshape_3_1_to_4(Box::new(lex_pairs(
            exhaustive_triples_custom_output(
                exhaustive_floats(),
                exhaustive_rationals(),
                exhaustive_positive_primitive_ints(),
                BitDistributorOutputType::normal(1),
                BitDistributorOutputType::normal(1),
                BitDistributorOutputType::tiny(),
            ),
            exhaustive_rounding_modes(),
        )))
        .filter(|(x, y, prec, rm)| rem_rational_prec_round_valid(x, y, *prec, *rm, true)),
    )
}

pub fn exhaustive_float_rational_unsigned_rounding_mode_quadruple_gen_var_19()
-> It<(Float, Rational, u64, RoundingMode)> {
    Box::new(
        reshape_3_1_to_4(Box::new(lex_pairs(
            exhaustive_triples_custom_output(
                exhaustive_floats(),
                exhaustive_rationals(),
                exhaustive_positive_primitive_ints(),
                BitDistributorOutputType::normal(1),
                BitDistributorOutputType::normal(1),
                BitDistributorOutputType::tiny(),
            ),
            exhaustive_rounding_modes(),
        )))
        .filter(|(x, y, prec, rm)| rational_rem_float_prec_round_valid(y, x, *prec, *rm, false)),
    )
}

pub fn exhaustive_float_rational_unsigned_rounding_mode_quadruple_gen_var_20()
-> It<(Float, Rational, u64, RoundingMode)> {
    Box::new(
        reshape_3_1_to_4(Box::new(lex_pairs(
            exhaustive_triples_custom_output(
                exhaustive_floats(),
                exhaustive_rationals(),
                exhaustive_positive_primitive_ints(),
                BitDistributorOutputType::normal(1),
                BitDistributorOutputType::normal(1),
                BitDistributorOutputType::tiny(),
            ),
            exhaustive_rounding_modes(),
        )))
        .filter(|(x, y, prec, rm)| rational_rem_float_prec_round_valid(y, x, *prec, *rm, true)),
    )
}

pub fn exhaustive_float_rational_unsigned_rounding_mode_quadruple_gen_var_21()
-> It<(Float, Rational, u64, RoundingMode)> {
    Box::new(
        reshape_3_1_to_4(Box::new(lex_pairs(
            exhaustive_triples_custom_output(
                exhaustive_floats(),
                exhaustive_rationals(),
                exhaustive_positive_primitive_ints(),
                BitDistributorOutputType::normal(1),
                BitDistributorOutputType::normal(1),
                BitDistributorOutputType::tiny(),
            ),
            exhaustive_rounding_modes(),
        )))
        .filter(|(x, y, prec, rm)| min_max_rational_prec_round_valid(x, y, *prec, *rm, false)),
    )
}

pub fn exhaustive_float_rational_unsigned_rounding_mode_quadruple_gen_var_22()
-> It<(Float, Rational, u64, RoundingMode)> {
    Box::new(
        reshape_3_1_to_4(Box::new(lex_pairs(
            exhaustive_triples_custom_output(
                exhaustive_floats(),
                exhaustive_rationals(),
                exhaustive_positive_primitive_ints(),
                BitDistributorOutputType::normal(1),
                BitDistributorOutputType::normal(1),
                BitDistributorOutputType::tiny(),
            ),
            exhaustive_rounding_modes(),
        )))
        .filter(|(x, y, prec, rm)| min_max_rational_prec_round_valid(x, y, *prec, *rm, true)),
    )
}

pub fn exhaustive_float_rational_unsigned_rounding_mode_quadruple_gen_var_23()
-> It<(Float, Rational, u64, RoundingMode)> {
    Box::new(
        reshape_3_1_to_4(Box::new(lex_pairs(
            exhaustive_triples_custom_output(
                exhaustive_floats(),
                exhaustive_rationals(),
                exhaustive_positive_primitive_ints(),
                BitDistributorOutputType::normal(1),
                BitDistributorOutputType::normal(1),
                BitDistributorOutputType::tiny(),
            ),
            exhaustive_rounding_modes(),
        )))
        .filter(|(x, y, prec, rm)| {
            positive_difference_rational_prec_round_valid(x, y, *prec, *rm, false)
        }),
    )
}

pub fn exhaustive_float_rational_unsigned_rounding_mode_quadruple_gen_var_24()
-> It<(Float, Rational, u64, RoundingMode)> {
    Box::new(
        reshape_3_1_to_4(Box::new(lex_pairs(
            exhaustive_triples_custom_output(
                exhaustive_floats(),
                exhaustive_rationals(),
                exhaustive_positive_primitive_ints(),
                BitDistributorOutputType::normal(1),
                BitDistributorOutputType::normal(1),
                BitDistributorOutputType::tiny(),
            ),
            exhaustive_rounding_modes(),
        )))
        .filter(|(x, y, prec, rm)| {
            positive_difference_rational_prec_round_valid(x, y, *prec, *rm, true)
        }),
    )
}

pub fn log_base_rational_base_1_plus_x_prec_round_valid(
    x: &Float,
    base: &Rational,
    prec: u64,
    rm: RoundingMode,
) -> bool {
    if *base <= 1u32 {
        // The base must be greater than 1.
        return false;
    }
    if rm != Exact || !x.is_finite() || *x == 0u32 || *x <= -1i32 {
        return true;
    }
    // rm == Exact and x is finite, nonzero, and > -1: exact only when 1 + x = g^m and m / e_base is
    // representable at the target precision.
    rational_log_base_rational_base_1_plus_x(x, base)
        .is_some_and(|q| Float::from_rational_prec(q, prec).1 == Equal)
}

pub(crate) fn log_base_rational_base_1_plus_x_round_valid(
    x: &Float,
    base: &Rational,
    rm: RoundingMode,
) -> bool {
    if *base <= 1u32 {
        return false;
    }
    if rm != Exact || !x.is_finite() || *x == 0u32 || *x <= -1i32 {
        return true;
    }
    rational_log_base_rational_base_1_plus_x(x, base)
        .is_some_and(|q| Float::from_rational_prec(q, x.significant_bits()).1 == Equal)
}

// All `(Float, Rational, u64, RoundingMode)` that are valid inputs to
// `Float.log_base_rational_base_1_plus_x_prec_round`.
pub fn exhaustive_float_rational_unsigned_rounding_mode_quadruple_gen_var_13()
-> It<(Float, Rational, u64, RoundingMode)> {
    Box::new(
        reshape_3_1_to_4(Box::new(lex_pairs(
            exhaustive_triples_custom_output(
                exhaustive_floats(),
                exhaustive_rationals(),
                exhaustive_positive_primitive_ints(),
                BitDistributorOutputType::normal(1),
                BitDistributorOutputType::normal(1),
                BitDistributorOutputType::tiny(),
            ),
            exhaustive_rounding_modes(),
        )))
        .filter(|(x, y, prec, rm)| {
            log_base_rational_base_1_plus_x_prec_round_valid(x, y, *prec, *rm)
        }),
    )
}

pub fn exhaustive_float_rational_unsigned_rounding_mode_quadruple_gen_var_14()
-> It<(Float, Rational, u64, RoundingMode)> {
    Box::new(
        reshape_3_1_to_4(Box::new(lex_pairs(
            exhaustive_triples_custom_output(
                exhaustive_extreme_floats(),
                exhaustive_rationals(),
                exhaustive_positive_primitive_ints(),
                BitDistributorOutputType::normal(1),
                BitDistributorOutputType::normal(1),
                BitDistributorOutputType::tiny(),
            ),
            exhaustive_rounding_modes(),
        )))
        .filter(|(x, y, prec, rm)| {
            log_base_rational_base_1_plus_x_prec_round_valid(x, y, *prec, *rm)
        }),
    )
}

// -- (Float, Rational, Rational) --

pub fn exhaustive_float_rational_rational_triple_gen() -> It<(Float, Rational, Rational)> {
    Box::new(exhaustive_triples_xyy(
        exhaustive_floats(),
        exhaustive_rationals(),
    ))
}

// -- (Float, Rational, RoundingMode) --

pub(crate) fn add_rational_round_valid(x: &Float, y: &Rational, rm: RoundingMode) -> bool {
    if rm != Exact {
        true
    } else if let Some(x_prec) = x.get_prec() {
        if let Ok(sum) = Float::try_from(Rational::exact_from(x) + y) {
            if let Some(min_prec) = sum.get_min_prec() {
                x_prec >= min_prec
            } else {
                true
            }
        } else {
            false
        }
    } else {
        // y must be representable by precision-1 float
        y.is_power_of_2()
    }
}

pub fn exhaustive_float_rational_rounding_mode_triple_gen_var_1()
-> It<(Float, Rational, RoundingMode)> {
    Box::new(
        reshape_2_1_to_3(Box::new(lex_pairs(
            exhaustive_pairs(exhaustive_floats(), exhaustive_rationals()),
            exhaustive_rounding_modes(),
        )))
        .filter(|(x, y, rm)| add_rational_round_valid(x, y, *rm)),
    )
}

pub(crate) fn sub_rational_round_valid(x: &Float, y: &Rational, rm: RoundingMode) -> bool {
    if rm != Exact {
        true
    } else if let Some(x_prec) = x.get_prec() {
        if let Ok(diff) = Float::try_from(Rational::exact_from(x) - y) {
            if let Some(min_prec) = diff.get_min_prec() {
                x_prec >= min_prec
            } else {
                true
            }
        } else {
            false
        }
    } else {
        // y must be representable by precision-1 float
        y.is_power_of_2()
    }
}

pub fn exhaustive_float_rational_rounding_mode_triple_gen_var_2()
-> It<(Float, Rational, RoundingMode)> {
    Box::new(
        reshape_2_1_to_3(Box::new(lex_pairs(
            exhaustive_pairs(exhaustive_floats(), exhaustive_rationals()),
            exhaustive_rounding_modes(),
        )))
        .filter(|(x, y, rm)| sub_rational_round_valid(x, y, *rm)),
    )
}

pub fn exhaustive_float_rational_rounding_mode_triple_gen_var_3()
-> It<(Float, Rational, RoundingMode)> {
    Box::new(exhaustive_triples(
        exhaustive_floats(),
        exhaustive_rationals(),
        exhaustive_rounding_modes().filter(|&rm| rm != Exact),
    ))
}

pub(crate) fn mul_rational_round_valid(x: &Float, y: &Rational, rm: RoundingMode) -> bool {
    if rm != Exact {
        true
    } else if let Some(x_prec) = x.get_prec() {
        if let Ok(product) = Float::try_from(Rational::exact_from(x) * y) {
            if let Some(min_prec) = product.get_min_prec() {
                x_prec >= min_prec
            } else {
                true
            }
        } else {
            false
        }
    } else {
        // y must be representable by precision-1 float
        y.is_power_of_2()
    }
}

pub fn exhaustive_float_rational_rounding_mode_triple_gen_var_4()
-> It<(Float, Rational, RoundingMode)> {
    Box::new(
        reshape_2_1_to_3(Box::new(lex_pairs(
            exhaustive_pairs(exhaustive_floats(), exhaustive_rationals()),
            exhaustive_rounding_modes(),
        )))
        .filter(|(x, y, rm)| mul_rational_round_valid(x, y, *rm)),
    )
}

pub(crate) fn div_rational_round_valid(x: &Float, y: &Rational, rm: RoundingMode) -> bool {
    if rm != Exact || *y == 0u32 {
        true
    } else if let Some(x_prec) = x.get_prec() {
        if let Ok(quotient) = Float::try_from(Rational::exact_from(x) / y) {
            if let Some(min_prec) = quotient.get_min_prec() {
                x_prec >= min_prec
            } else {
                true
            }
        } else {
            false
        }
    } else {
        // y must be representable by precision-1 float
        y.is_power_of_2()
    }
}

pub fn exhaustive_float_rational_rounding_mode_triple_gen_var_5()
-> It<(Float, Rational, RoundingMode)> {
    Box::new(
        reshape_2_1_to_3(Box::new(lex_pairs(
            exhaustive_pairs(exhaustive_floats(), exhaustive_rationals()),
            exhaustive_rounding_modes(),
        )))
        .filter(|(x, y, rm)| div_rational_round_valid(x, y, *rm)),
    )
}

pub(crate) fn rational_div_float_round_valid(x: &Float, y: &Rational, rm: RoundingMode) -> bool {
    if rm != Exact || *x == 0u32 {
        true
    } else if let Some(prec) = x.get_prec() {
        if let Ok(quotient) = Float::try_from(y / Rational::exact_from(x)) {
            if let Some(min_prec) = quotient.get_min_prec() {
                prec >= min_prec
            } else {
                true
            }
        } else {
            false
        }
    } else {
        true
    }
}

// Whether `rm` is a valid rounding mode for computing the remainder of the `Float` `x` by the
// `Rational` `y` (quotient toward zero, or nearest-even if `nearest_quotient`) at precision `prec`:
// `Exact` is only valid when the rounded remainder is exact, decided by a cheap `Floor` probe.
pub(crate) fn rem_rational_prec_round_valid(
    x: &Float,
    y: &Rational,
    prec: u64,
    rm: RoundingMode,
    nearest_quotient: bool,
) -> bool {
    rm != Exact
        || if nearest_quotient {
            x.ieee_remainder_rational_prec_round_ref_ref(y, prec, Floor)
        } else {
            x.rem_rational_prec_round_ref_ref(y, prec, Floor)
        }
        .1 == Equal
}

pub(crate) fn rem_rational_round_valid(
    x: &Float,
    y: &Rational,
    rm: RoundingMode,
    nearest_quotient: bool,
) -> bool {
    rem_rational_prec_round_valid(x, y, x.significant_bits(), rm, nearest_quotient)
}

// The reversed direction: the remainder of the `Rational` `x` by the `Float` `y`.
pub(crate) fn rational_rem_float_prec_round_valid(
    x: &Rational,
    y: &Float,
    prec: u64,
    rm: RoundingMode,
    nearest_quotient: bool,
) -> bool {
    rm != Exact
        || if nearest_quotient {
            Float::rational_ieee_remainder_float_prec_round_ref_ref(x, y, prec, Floor)
        } else {
            Float::rational_rem_float_prec_round_ref_ref(x, y, prec, Floor)
        }
        .1 == Equal
}

pub(crate) fn rational_rem_float_round_valid(
    x: &Rational,
    y: &Float,
    rm: RoundingMode,
    nearest_quotient: bool,
) -> bool {
    rational_rem_float_prec_round_valid(x, y, y.significant_bits(), rm, nearest_quotient)
}

// Whether `rm` is valid for the mixed min or max: `Exact` is only valid when rounding the winner is
// exact.
pub(crate) fn min_max_rational_prec_round_valid(
    x: &Float,
    y: &Rational,
    prec: u64,
    rm: RoundingMode,
    is_max: bool,
) -> bool {
    rm != Exact
        || if is_max {
            x.max_rational_prec_round_ref_ref(y, prec, Floor)
        } else {
            x.min_rational_prec_round_ref_ref(y, prec, Floor)
        }
        .1 == Equal
}

pub(crate) fn min_max_rational_round_valid(
    x: &Float,
    y: &Rational,
    rm: RoundingMode,
    is_max: bool,
) -> bool {
    min_max_rational_prec_round_valid(x, y, x.significant_bits(), rm, is_max)
}

pub fn exhaustive_float_rational_rounding_mode_triple_gen_var_6()
-> It<(Float, Rational, RoundingMode)> {
    Box::new(
        reshape_2_1_to_3(Box::new(lex_pairs(
            exhaustive_pairs(exhaustive_floats(), exhaustive_rationals()),
            exhaustive_rounding_modes(),
        )))
        .filter(|(x, y, rm)| rational_div_float_round_valid(x, y, *rm)),
    )
}

pub fn exhaustive_float_rational_rounding_mode_triple_gen_var_7()
-> It<(Float, Rational, RoundingMode)> {
    Box::new(
        reshape_2_1_to_3(Box::new(lex_pairs(
            exhaustive_pairs(exhaustive_extreme_floats(), exhaustive_rationals()),
            exhaustive_rounding_modes(),
        )))
        .filter(|(x, y, rm)| add_rational_round_valid(x, y, *rm)),
    )
}

pub fn exhaustive_float_rational_rounding_mode_triple_gen_var_8()
-> It<(Float, Rational, RoundingMode)> {
    Box::new(
        reshape_2_1_to_3(Box::new(lex_pairs(
            exhaustive_pairs(exhaustive_extreme_floats(), exhaustive_rationals()),
            exhaustive_rounding_modes(),
        )))
        .filter(|(x, y, rm)| sub_rational_round_valid(x, y, *rm)),
    )
}

pub fn exhaustive_float_rational_rounding_mode_triple_gen_var_9()
-> It<(Float, Rational, RoundingMode)> {
    Box::new(
        reshape_2_1_to_3(Box::new(lex_pairs(
            exhaustive_pairs(exhaustive_extreme_floats(), exhaustive_rationals()),
            exhaustive_rounding_modes(),
        )))
        .filter(|(x, y, rm)| mul_rational_round_valid(x, y, *rm)),
    )
}

pub fn exhaustive_float_rational_rounding_mode_triple_gen_var_10()
-> It<(Float, Rational, RoundingMode)> {
    Box::new(
        reshape_2_1_to_3(Box::new(lex_pairs(
            exhaustive_pairs(exhaustive_extreme_floats(), exhaustive_rationals()),
            exhaustive_rounding_modes(),
        )))
        .filter(|(x, y, rm)| div_rational_round_valid(x, y, *rm)),
    )
}

pub fn exhaustive_float_rational_rounding_mode_triple_gen_var_11()
-> It<(Float, Rational, RoundingMode)> {
    Box::new(
        reshape_2_1_to_3(Box::new(lex_pairs(
            exhaustive_pairs(exhaustive_extreme_floats(), exhaustive_rationals()),
            exhaustive_rounding_modes(),
        )))
        .filter(|(x, y, rm)| rational_div_float_round_valid(x, y, *rm)),
    )
}

pub(crate) fn log_base_rational_base_round_valid(
    x: &Float,
    base: &Rational,
    rm: RoundingMode,
) -> bool {
    if *base <= 1u32 {
        return false;
    }
    if rm != Exact || !x.is_finite() || *x <= 0u32 || *x == 1u32 {
        return true;
    }
    rational_log_base_rational_base(x, base)
        .is_some_and(|q| Float::from_rational_prec(q, x.significant_bits()).1 == Equal)
}

pub fn exhaustive_float_rational_rounding_mode_triple_gen_var_12()
-> It<(Float, Rational, RoundingMode)> {
    Box::new(
        reshape_2_1_to_3(Box::new(lex_pairs(
            exhaustive_pairs(exhaustive_floats(), exhaustive_rationals()),
            exhaustive_rounding_modes(),
        )))
        .filter(|(x, y, rm)| log_base_rational_base_round_valid(x, y, *rm)),
    )
}

pub fn exhaustive_float_rational_rounding_mode_triple_gen_var_13()
-> It<(Float, Rational, RoundingMode)> {
    Box::new(
        reshape_2_1_to_3(Box::new(lex_pairs(
            exhaustive_pairs(exhaustive_extreme_floats(), exhaustive_rationals()),
            exhaustive_rounding_modes(),
        )))
        .filter(|(x, y, rm)| log_base_rational_base_round_valid(x, y, *rm)),
    )
}

// All `(Float, Rational, RoundingMode)` that are valid inputs to
// `Float.log_base_rational_base_1_plus_x_round`.
pub fn exhaustive_float_rational_rounding_mode_triple_gen_var_14()
-> It<(Float, Rational, RoundingMode)> {
    Box::new(
        reshape_2_1_to_3(Box::new(lex_pairs(
            exhaustive_pairs(exhaustive_floats(), exhaustive_rationals()),
            exhaustive_rounding_modes(),
        )))
        .filter(|(x, y, rm)| log_base_rational_base_1_plus_x_round_valid(x, y, *rm)),
    )
}

pub fn exhaustive_float_rational_rounding_mode_triple_gen_var_15()
-> It<(Float, Rational, RoundingMode)> {
    Box::new(
        reshape_2_1_to_3(Box::new(lex_pairs(
            exhaustive_pairs(exhaustive_extreme_floats(), exhaustive_rationals()),
            exhaustive_rounding_modes(),
        )))
        .filter(|(x, y, rm)| log_base_rational_base_1_plus_x_round_valid(x, y, *rm)),
    )
}

pub fn exhaustive_float_rational_rounding_mode_triple_gen_var_16()
-> It<(Float, Rational, RoundingMode)> {
    Box::new(
        reshape_2_1_to_3(Box::new(lex_pairs(
            exhaustive_pairs(exhaustive_floats(), exhaustive_rationals()),
            exhaustive_rounding_modes(),
        )))
        .filter(|(x, y, rm)| rem_rational_round_valid(x, y, *rm, false)),
    )
}

pub fn exhaustive_float_rational_rounding_mode_triple_gen_var_17()
-> It<(Float, Rational, RoundingMode)> {
    Box::new(
        reshape_2_1_to_3(Box::new(lex_pairs(
            exhaustive_pairs(exhaustive_floats(), exhaustive_rationals()),
            exhaustive_rounding_modes(),
        )))
        .filter(|(x, y, rm)| rem_rational_round_valid(x, y, *rm, true)),
    )
}

pub fn exhaustive_float_rational_rounding_mode_triple_gen_var_18()
-> It<(Float, Rational, RoundingMode)> {
    Box::new(
        reshape_2_1_to_3(Box::new(lex_pairs(
            exhaustive_pairs(exhaustive_floats(), exhaustive_rationals()),
            exhaustive_rounding_modes(),
        )))
        .filter(|(x, y, rm)| rational_rem_float_round_valid(y, x, *rm, false)),
    )
}

pub fn exhaustive_float_rational_rounding_mode_triple_gen_var_19()
-> It<(Float, Rational, RoundingMode)> {
    Box::new(
        reshape_2_1_to_3(Box::new(lex_pairs(
            exhaustive_pairs(exhaustive_floats(), exhaustive_rationals()),
            exhaustive_rounding_modes(),
        )))
        .filter(|(x, y, rm)| rational_rem_float_round_valid(y, x, *rm, true)),
    )
}

pub fn exhaustive_float_rational_rounding_mode_triple_gen_var_20()
-> It<(Float, Rational, RoundingMode)> {
    Box::new(
        reshape_2_1_to_3(Box::new(lex_pairs(
            exhaustive_pairs(exhaustive_floats(), exhaustive_rationals()),
            exhaustive_rounding_modes(),
        )))
        .filter(|(x, y, rm)| min_max_rational_round_valid(x, y, *rm, false)),
    )
}

pub fn exhaustive_float_rational_rounding_mode_triple_gen_var_21()
-> It<(Float, Rational, RoundingMode)> {
    Box::new(
        reshape_2_1_to_3(Box::new(lex_pairs(
            exhaustive_pairs(exhaustive_floats(), exhaustive_rationals()),
            exhaustive_rounding_modes(),
        )))
        .filter(|(x, y, rm)| min_max_rational_round_valid(x, y, *rm, true)),
    )
}

pub fn exhaustive_float_rational_rounding_mode_triple_gen_var_22()
-> It<(Float, Rational, RoundingMode)> {
    Box::new(
        reshape_2_1_to_3(Box::new(lex_pairs(
            exhaustive_pairs(exhaustive_floats(), exhaustive_rationals()),
            exhaustive_rounding_modes(),
        )))
        .filter(|(x, y, rm)| positive_difference_rational_round_valid(x, y, *rm, false)),
    )
}

pub fn exhaustive_float_rational_rounding_mode_triple_gen_var_23()
-> It<(Float, Rational, RoundingMode)> {
    Box::new(
        reshape_2_1_to_3(Box::new(lex_pairs(
            exhaustive_pairs(exhaustive_floats(), exhaustive_rationals()),
            exhaustive_rounding_modes(),
        )))
        .filter(|(x, y, rm)| positive_difference_rational_round_valid(x, y, *rm, true)),
    )
}

// -- (Float, RoundingMode) --

pub fn exhaustive_float_rounding_mode_pair_gen() -> It<(Float, RoundingMode)> {
    Box::new(lex_pairs(exhaustive_floats(), exhaustive_rounding_modes()))
}

pub(crate) fn natural_rounding_from_float_valid(f: &Float, rm: RoundingMode) -> bool {
    match rm {
        Down | Ceiling | Nearest => f.is_finite() || *f == Float::NEGATIVE_INFINITY,
        Up | Floor => f.is_finite() && (f.is_sign_positive() || f.is_negative_zero()),
        Exact => Natural::convertible_from(f),
    }
}

pub fn exhaustive_float_rounding_mode_pair_gen_var_1() -> It<(Float, RoundingMode)> {
    Box::new(
        lex_pairs(exhaustive_floats(), exhaustive_rounding_modes())
            .filter(|(f, rm)| natural_rounding_from_float_valid(f, *rm)),
    )
}

pub(crate) fn integer_rounding_from_float_valid(f: &Float, rm: RoundingMode) -> bool {
    if rm == Exact {
        Integer::convertible_from(f)
    } else {
        f.is_finite()
    }
}

pub fn exhaustive_float_rounding_mode_pair_gen_var_2() -> It<(Float, RoundingMode)> {
    Box::new(
        lex_pairs(exhaustive_floats(), exhaustive_rounding_modes())
            .filter(|(f, rm)| integer_rounding_from_float_valid(f, *rm)),
    )
}

pub fn exhaustive_float_rounding_mode_pair_gen_var_3() -> It<(Float, RoundingMode)> {
    Box::new(lex_pairs(
        exhaustive_nonzero_finite_floats(),
        exhaustive_rounding_modes(),
    ))
}

#[allow(clippy::type_repetition_in_bounds)]
pub(crate) fn unsigned_rounding_from_float_valid<T: PrimitiveUnsigned>(
    f: &Float,
    rm: RoundingMode,
) -> bool
where
    Float: PartialOrd<T>,
    for<'a> T: ConvertibleFrom<&'a Float>,
{
    match rm {
        Floor => f.is_sign_positive() || f.is_negative_zero(),
        Ceiling => *f <= T::MAX,
        Down | Nearest => !f.is_nan(),
        Up => (f.is_sign_positive() || f.is_negative_zero()) && *f <= T::MAX,
        Exact => T::convertible_from(f),
    }
}

#[allow(clippy::type_repetition_in_bounds)]
pub fn exhaustive_float_rounding_mode_pair_gen_var_4<T: PrimitiveUnsigned>()
-> It<(Float, RoundingMode)>
where
    Float: PartialOrd<T>,
    for<'a> T: ConvertibleFrom<&'a Float>,
{
    Box::new(
        lex_pairs(exhaustive_floats(), exhaustive_rounding_modes())
            .filter(|(f, rm)| unsigned_rounding_from_float_valid::<T>(f, *rm)),
    )
}

#[allow(clippy::type_repetition_in_bounds)]
pub(crate) fn signed_rounding_from_float_valid<T: PrimitiveSigned>(
    f: &Float,
    rm: RoundingMode,
) -> bool
where
    Float: PartialOrd<T>,
    for<'a> T: ConvertibleFrom<&'a Float>,
{
    match rm {
        Floor => *f >= T::MIN,
        Ceiling => *f <= T::MAX,
        Down | Nearest => !f.is_nan(),
        Up => *f >= T::MIN && *f <= T::MAX,
        Exact => T::convertible_from(f),
    }
}

#[allow(clippy::type_repetition_in_bounds)]
pub fn exhaustive_float_rounding_mode_pair_gen_var_5<T: PrimitiveSigned>()
-> It<(Float, RoundingMode)>
where
    Float: PartialOrd<T>,
    for<'a> T: ConvertibleFrom<&'a Float>,
{
    Box::new(
        lex_pairs(exhaustive_floats(), exhaustive_rounding_modes())
            .filter(|(f, rm)| signed_rounding_from_float_valid::<T>(f, *rm)),
    )
}

#[allow(clippy::type_repetition_in_bounds)]
pub fn exhaustive_float_rounding_mode_pair_gen_var_6<T: PrimitiveFloat>()
-> It<(Float, RoundingMode)>
where
    for<'a> T: ConvertibleFrom<&'a Float>,
{
    Box::new(
        lex_pairs(exhaustive_floats(), exhaustive_rounding_modes())
            .filter(|(f, rm)| *rm != Exact || T::convertible_from(f)),
    )
}

pub(crate) fn square_round_valid(x: &Float, rm: RoundingMode, extreme: bool) -> bool {
    if rm != Exact {
        true
    } else if extreme {
        x.square_round_ref(Floor).1 == Equal
    } else if let Some(x_prec) = x.get_prec() {
        let square = Float::exact_from(Rational::exact_from(x).square());
        if let Some(min_prec) = square.get_min_prec() {
            x_prec >= min_prec
        } else {
            true
        }
    } else {
        true
    }
}

pub fn exhaustive_float_rounding_mode_pair_gen_var_7() -> It<(Float, RoundingMode)> {
    Box::new(
        lex_pairs(exhaustive_floats(), exhaustive_rounding_modes())
            .filter(|(f, rm)| square_round_valid(f, *rm, false)),
    )
}

pub fn exhaustive_float_rounding_mode_pair_gen_var_8() -> It<(Float, RoundingMode)> {
    Box::new(
        lex_pairs(
            exhaustive_floats_with_precision_inclusive_range(1, Limb::WIDTH - 1),
            exhaustive_rounding_modes(),
        )
        .filter(|(f, rm)| square_round_valid(f, *rm, false)),
    )
}

pub fn exhaustive_float_rounding_mode_pair_gen_var_9() -> It<(Float, RoundingMode)> {
    Box::new(
        lex_pairs(
            exhaustive_positive_floats_with_precision(Limb::WIDTH),
            exhaustive_rounding_modes(),
        )
        .filter(|(f, rm)| square_round_valid(f, *rm, false)),
    )
}

pub fn exhaustive_float_rounding_mode_pair_gen_var_10() -> It<(Float, RoundingMode)> {
    Box::new(
        lex_pairs(
            exhaustive_floats_with_precision_inclusive_range(
                Limb::WIDTH + 1,
                (Limb::WIDTH << 1) - 1,
            ),
            exhaustive_rounding_modes(),
        )
        .filter(|(f, rm)| square_round_valid(f, *rm, false)),
    )
}

pub fn exhaustive_float_rounding_mode_pair_gen_var_11() -> It<(Float, RoundingMode)> {
    Box::new(
        lex_pairs(
            exhaustive_positive_floats_with_precision(Limb::WIDTH << 1),
            exhaustive_rounding_modes(),
        )
        .filter(|(f, rm)| square_round_valid(f, *rm, false)),
    )
}

pub fn exhaustive_float_rounding_mode_pair_gen_var_12() -> It<(Float, RoundingMode)> {
    Box::new(
        lex_pairs(
            exhaustive_floats_with_precision_inclusive_range(
                (Limb::WIDTH << 1) + 1,
                Limb::WIDTH * 3 - 1,
            ),
            exhaustive_rounding_modes(),
        )
        .filter(|(f, rm)| square_round_valid(f, *rm, false)),
    )
}

pub(crate) fn reciprocal_round_valid(x: &Float, rm: RoundingMode, extreme: bool) -> bool {
    if rm != Exact || *x == 0u32 {
        true
    } else if extreme {
        x.reciprocal_round_ref(Floor).1 == Equal
    } else if let Some(x_prec) = x.get_prec() {
        if let Ok(reciprocal) = Float::try_from(Rational::exact_from(x).reciprocal()) {
            if let Some(min_prec) = reciprocal.get_min_prec() {
                x_prec >= min_prec
            } else {
                true
            }
        } else {
            false
        }
    } else {
        true
    }
}

pub fn exhaustive_float_rounding_mode_pair_gen_var_13() -> It<(Float, RoundingMode)> {
    Box::new(
        lex_pairs(exhaustive_floats(), exhaustive_rounding_modes())
            .filter(|(f, rm)| reciprocal_round_valid(f, *rm, false)),
    )
}

pub fn exhaustive_float_rounding_mode_pair_gen_var_14() -> It<(Float, RoundingMode)> {
    Box::new(
        lex_pairs(
            exhaustive_floats_with_precision_inclusive_range(1, Limb::WIDTH - 1),
            exhaustive_rounding_modes(),
        )
        .filter(|(f, rm)| reciprocal_round_valid(f, *rm, false)),
    )
}

pub fn exhaustive_float_rounding_mode_pair_gen_var_15() -> It<(Float, RoundingMode)> {
    Box::new(
        lex_pairs(
            exhaustive_positive_floats_with_precision(Limb::WIDTH),
            exhaustive_rounding_modes(),
        )
        .filter(|(f, rm)| reciprocal_round_valid(f, *rm, false)),
    )
}

pub fn exhaustive_float_rounding_mode_pair_gen_var_16() -> It<(Float, RoundingMode)> {
    Box::new(
        lex_pairs(
            exhaustive_floats_with_precision_inclusive_range(
                Limb::WIDTH + 1,
                (Limb::WIDTH << 1) - 1,
            ),
            exhaustive_rounding_modes(),
        )
        .filter(|(f, rm)| reciprocal_round_valid(f, *rm, false)),
    )
}

pub fn exhaustive_float_rounding_mode_pair_gen_var_17() -> It<(Float, RoundingMode)> {
    Box::new(
        lex_pairs(
            exhaustive_floats_with_precision_inclusive_range(Limb::WIDTH + 1, u64::MAX),
            exhaustive_rounding_modes(),
        )
        .filter(|(f, rm)| reciprocal_round_valid(f, *rm, false)),
    )
}

#[allow(clippy::type_repetition_in_bounds)]
pub fn exhaustive_float_rounding_mode_pair_gen_var_18<T: PrimitiveUnsigned>()
-> It<(Float, RoundingMode)>
where
    Float: PartialOrd<T>,
    for<'a> T: ConvertibleFrom<&'a Float>,
{
    Box::new(
        lex_pairs(exhaustive_extreme_floats(), exhaustive_rounding_modes())
            .filter(|(f, rm)| unsigned_rounding_from_float_valid::<T>(f, *rm)),
    )
}

#[allow(clippy::type_repetition_in_bounds)]
pub fn exhaustive_float_rounding_mode_pair_gen_var_19<T: PrimitiveSigned>()
-> It<(Float, RoundingMode)>
where
    Float: PartialOrd<T>,
    for<'a> T: ConvertibleFrom<&'a Float>,
{
    Box::new(
        lex_pairs(exhaustive_extreme_floats(), exhaustive_rounding_modes())
            .filter(|(f, rm)| signed_rounding_from_float_valid::<T>(f, *rm)),
    )
}

#[allow(clippy::type_repetition_in_bounds)]
pub fn exhaustive_float_rounding_mode_pair_gen_var_20<T: PrimitiveFloat>()
-> It<(Float, RoundingMode)>
where
    for<'a> T: ConvertibleFrom<&'a Float>,
{
    Box::new(
        lex_pairs(exhaustive_extreme_floats(), exhaustive_rounding_modes())
            .filter(|(f, rm)| *rm != Exact || T::convertible_from(f)),
    )
}

pub fn exhaustive_float_rounding_mode_pair_gen_var_21() -> It<(Float, RoundingMode)> {
    Box::new(lex_pairs(
        exhaustive_extreme_floats(),
        exhaustive_rounding_modes(),
    ))
}

pub fn exhaustive_float_rounding_mode_pair_gen_var_22() -> It<(Float, RoundingMode)> {
    Box::new(
        lex_pairs(exhaustive_extreme_floats(), exhaustive_rounding_modes())
            .filter(|(f, rm)| square_round_valid(f, *rm, true)),
    )
}

pub fn exhaustive_float_rounding_mode_pair_gen_var_23() -> It<(Float, RoundingMode)> {
    Box::new(
        lex_pairs(exhaustive_extreme_floats(), exhaustive_rounding_modes())
            .filter(|(f, rm)| reciprocal_round_valid(f, *rm, true)),
    )
}

pub(crate) fn sqrt_round_valid(x: &Float, rm: RoundingMode) -> bool {
    rm != Exact || x.sqrt_round_ref(Floor).1 == Equal
}

pub fn exhaustive_float_rounding_mode_pair_gen_var_24() -> It<(Float, RoundingMode)> {
    Box::new(
        lex_pairs(exhaustive_floats(), exhaustive_rounding_modes())
            .filter(|(f, rm)| sqrt_round_valid(f, *rm)),
    )
}

pub fn exhaustive_float_rounding_mode_pair_gen_var_25() -> It<(Float, RoundingMode)> {
    Box::new(
        lex_pairs(
            exhaustive_floats_with_precision_inclusive_range(1, Limb::WIDTH - 1),
            exhaustive_rounding_modes(),
        )
        .filter(|(f, rm)| sqrt_round_valid(f, *rm)),
    )
}

pub fn exhaustive_float_rounding_mode_pair_gen_var_26() -> It<(Float, RoundingMode)> {
    Box::new(
        lex_pairs(
            exhaustive_positive_floats_with_precision(Limb::WIDTH),
            exhaustive_rounding_modes(),
        )
        .filter(|(f, rm)| sqrt_round_valid(f, *rm)),
    )
}

pub fn exhaustive_float_rounding_mode_pair_gen_var_27() -> It<(Float, RoundingMode)> {
    Box::new(
        lex_pairs(
            exhaustive_floats_with_precision_inclusive_range(
                Limb::WIDTH + 1,
                (Limb::WIDTH << 1) - 1,
            ),
            exhaustive_rounding_modes(),
        )
        .filter(|(f, rm)| sqrt_round_valid(f, *rm)),
    )
}

pub fn exhaustive_float_rounding_mode_pair_gen_var_28() -> It<(Float, RoundingMode)> {
    Box::new(
        lex_pairs(
            exhaustive_floats_with_precision_inclusive_range((Limb::WIDTH << 1) + 1, u64::MAX),
            exhaustive_rounding_modes(),
        )
        .filter(|(f, rm)| sqrt_round_valid(f, *rm)),
    )
}

pub fn exhaustive_float_rounding_mode_pair_gen_var_29() -> It<(Float, RoundingMode)> {
    Box::new(
        lex_pairs(exhaustive_extreme_floats(), exhaustive_rounding_modes())
            .filter(|(f, rm)| sqrt_round_valid(f, *rm)),
    )
}

pub(crate) fn reciprocal_sqrt_round_valid(x: &Float, rm: RoundingMode) -> bool {
    rm != Exact || x.reciprocal_sqrt_round_ref(Floor).1 == Equal
}

pub fn exhaustive_float_rounding_mode_pair_gen_var_30() -> It<(Float, RoundingMode)> {
    Box::new(
        lex_pairs(exhaustive_floats(), exhaustive_rounding_modes())
            .filter(|(f, rm)| reciprocal_sqrt_round_valid(f, *rm)),
    )
}

pub fn exhaustive_float_rounding_mode_pair_gen_var_31() -> It<(Float, RoundingMode)> {
    Box::new(
        lex_pairs(exhaustive_extreme_floats(), exhaustive_rounding_modes())
            .filter(|(f, rm)| reciprocal_sqrt_round_valid(f, *rm)),
    )
}

pub fn exhaustive_float_rounding_mode_pair_gen_var_32() -> It<(Float, RoundingMode)> {
    Box::new(lex_pairs(
        exhaustive_floats().filter(|x| *x > 0u32),
        exhaustive_rounding_modes(),
    ))
}

pub fn exhaustive_float_rounding_mode_pair_gen_var_33() -> It<(Float, RoundingMode)> {
    Box::new(lex_pairs(
        exhaustive_finite_floats(),
        exhaustive_rounding_modes(),
    ))
}

pub(crate) fn ln_round_valid(x: &Float, rm: RoundingMode) -> bool {
    rm != Exact || *x <= 0u32 || *x == 1u32
}

pub fn exhaustive_float_rounding_mode_pair_gen_var_34() -> It<(Float, RoundingMode)> {
    Box::new(
        lex_pairs(exhaustive_floats(), exhaustive_rounding_modes())
            .filter(|(f, rm)| ln_round_valid(f, *rm)),
    )
}

pub fn exhaustive_float_rounding_mode_pair_gen_var_35() -> It<(Float, RoundingMode)> {
    Box::new(
        lex_pairs(exhaustive_extreme_floats(), exhaustive_rounding_modes())
            .filter(|(f, rm)| ln_round_valid(f, *rm)),
    )
}

pub(crate) fn ln_1_plus_x_round_valid(x: &Float, rm: RoundingMode) -> bool {
    rm != Exact || *x == 0u32 || *x <= -1i32
}

pub fn exhaustive_float_rounding_mode_pair_gen_var_36() -> It<(Float, RoundingMode)> {
    Box::new(
        lex_pairs(exhaustive_floats(), exhaustive_rounding_modes())
            .filter(|(f, rm)| ln_1_plus_x_round_valid(f, *rm)),
    )
}

pub fn exhaustive_float_rounding_mode_pair_gen_var_37() -> It<(Float, RoundingMode)> {
    Box::new(
        lex_pairs(exhaustive_extreme_floats(), exhaustive_rounding_modes())
            .filter(|(f, rm)| ln_1_plus_x_round_valid(f, *rm)),
    )
}

pub(crate) fn log_base_2_round_valid(x: &Float, rm: RoundingMode) -> bool {
    rm != Exact
        || *x <= 0u32
        || x.is_power_of_2()
            && Float::from_signed_prec(
                i64::from(x.get_exponent().unwrap()) - 1,
                x.get_prec().unwrap(),
            )
            .1 == Equal
}

pub fn exhaustive_float_rounding_mode_pair_gen_var_38() -> It<(Float, RoundingMode)> {
    Box::new(
        lex_pairs(exhaustive_floats(), exhaustive_rounding_modes())
            .filter(|(f, rm)| log_base_2_round_valid(f, *rm)),
    )
}

pub fn exhaustive_float_rounding_mode_pair_gen_var_39() -> It<(Float, RoundingMode)> {
    Box::new(
        lex_pairs(exhaustive_extreme_floats(), exhaustive_rounding_modes())
            .filter(|(f, rm)| log_base_2_round_valid(f, *rm)),
    )
}

pub(crate) fn log_base_power_of_2_round_valid(x: &Float, pow: i64, rm: RoundingMode) -> bool {
    if pow == 0 {
        return false;
    }
    rm != Exact
        || !x.is_finite()
        || *x <= 0u32
        || *x == 1u32
        || x.is_power_of_2()
            && Float::from(i64::from(x.get_exponent().unwrap()) - 1)
                .div_prec(Float::from(pow), x.significant_bits())
                .1
                == Equal
}

pub fn exhaustive_float_signed_rounding_mode_triple_gen_var_7() -> It<(Float, i64, RoundingMode)> {
    reshape_2_1_to_3(Box::new(
        lex_pairs(
            exhaustive_pairs_big_tiny(exhaustive_floats(), exhaustive_nonzero_signeds()),
            exhaustive_rounding_modes(),
        )
        .filter(|&((ref x, pow), rm)| log_base_power_of_2_round_valid(x, pow, rm)),
    ))
}

pub fn exhaustive_float_signed_rounding_mode_triple_gen_var_8() -> It<(Float, i64, RoundingMode)> {
    reshape_2_1_to_3(Box::new(
        lex_pairs(
            exhaustive_pairs_big_tiny(exhaustive_extreme_floats(), exhaustive_nonzero_signeds()),
            exhaustive_rounding_modes(),
        )
        .filter(|&((ref x, pow), rm)| log_base_power_of_2_round_valid(x, pow, rm)),
    ))
}

pub(crate) fn log_base_round_valid(x: &Float, base: u64, rm: RoundingMode) -> bool {
    if base < 2 {
        return false;
    }
    if rm != Exact || !x.is_finite() || *x <= 0u32 || *x == 1u32 {
        return true;
    }
    if base.is_power_of_2() {
        return log_base_power_of_2_round_valid(x, i64::from(base.trailing_zeros()), rm);
    }
    match rational_log_base(x, base) {
        Some(q) => Float::from_rational_prec(q, x.significant_bits()).1 == Equal,
        None => false,
    }
}

pub fn exhaustive_float_unsigned_rounding_mode_triple_gen_var_27() -> It<(Float, u64, RoundingMode)>
{
    reshape_2_1_to_3(Box::new(
        lex_pairs(
            exhaustive_pairs_big_tiny(
                exhaustive_floats(),
                primitive_int_increasing_inclusive_range(2, u64::MAX),
            ),
            exhaustive_rounding_modes(),
        )
        .filter(|&((ref x, base), rm)| log_base_round_valid(x, base, rm)),
    ))
}

pub fn exhaustive_float_unsigned_rounding_mode_triple_gen_var_28() -> It<(Float, u64, RoundingMode)>
{
    reshape_2_1_to_3(Box::new(
        lex_pairs(
            exhaustive_pairs_big_tiny(
                exhaustive_extreme_floats(),
                primitive_int_increasing_inclusive_range(2, u64::MAX),
            ),
            exhaustive_rounding_modes(),
        )
        .filter(|&((ref x, base), rm)| log_base_round_valid(x, base, rm)),
    ))
}

pub(crate) fn log_base_1_plus_x_round_valid(x: &Float, base: u64, rm: RoundingMode) -> bool {
    if base < 2 {
        return false;
    }
    if rm != Exact || !x.is_finite() || *x == 0u32 || *x <= -1i32 {
        return true;
    }
    if base.is_power_of_2() {
        return log_base_power_of_2_1_plus_x_round_valid(x, i64::from(base.trailing_zeros()), rm);
    }
    log_base_1_plus_x_rational(x, base)
        .is_some_and(|q| Float::from_rational_prec(q, x.significant_bits()).1 == Equal)
}

pub fn exhaustive_float_unsigned_rounding_mode_triple_gen_var_32() -> It<(Float, u64, RoundingMode)>
{
    reshape_2_1_to_3(Box::new(
        lex_pairs(
            exhaustive_pairs_big_tiny(
                exhaustive_floats(),
                primitive_int_increasing_inclusive_range(2, u64::MAX),
            ),
            exhaustive_rounding_modes(),
        )
        .filter(|&((ref x, base), rm)| log_base_1_plus_x_round_valid(x, base, rm)),
    ))
}

pub fn exhaustive_float_unsigned_rounding_mode_triple_gen_var_33() -> It<(Float, u64, RoundingMode)>
{
    reshape_2_1_to_3(Box::new(
        lex_pairs(
            exhaustive_pairs_big_tiny(
                exhaustive_extreme_floats(),
                primitive_int_increasing_inclusive_range(2, u64::MAX),
            ),
            exhaustive_rounding_modes(),
        )
        .filter(|&((ref x, base), rm)| log_base_1_plus_x_round_valid(x, base, rm)),
    ))
}

pub fn log_base_10_prec_round_valid(x: &Float, prec: u64, rm: RoundingMode) -> bool {
    if rm != Exact || !x.is_finite() || *x <= 0u32 || *x == 1u32 {
        return true;
    }
    // rm == Exact and x is finite, positive, and not 1: exact only when x = 10^n and the integer n
    // is representable at the target precision.
    match float_is_power_of_10(x) {
        Some(n) => Float::from_unsigned_prec(n, prec).1 == Equal,
        None => false,
    }
}

pub fn exhaustive_float_unsigned_rounding_mode_triple_gen_var_29() -> It<(Float, u64, RoundingMode)>
{
    reshape_2_1_to_3(Box::new(
        lex_pairs(
            exhaustive_pairs_big_tiny(exhaustive_floats(), exhaustive_positive_primitive_ints()),
            exhaustive_rounding_modes(),
        )
        .filter(|&((ref x, p), rm)| log_base_10_prec_round_valid(x, p, rm)),
    ))
}

pub fn exhaustive_float_unsigned_rounding_mode_triple_gen_var_30() -> It<(Float, u64, RoundingMode)>
{
    reshape_2_1_to_3(Box::new(
        lex_pairs(
            exhaustive_pairs_big_tiny(
                exhaustive_extreme_floats(),
                exhaustive_positive_primitive_ints(),
            ),
            exhaustive_rounding_modes(),
        )
        .filter(|&((ref x, p), rm)| log_base_10_prec_round_valid(x, p, rm)),
    ))
}

// Valid inputs to `Float::log_base_10_prec_round`, excluding those with `Exact` (a non-`Exact`
// rounding mode is valid for any `Float`).
pub fn exhaustive_float_unsigned_rounding_mode_triple_gen_var_31() -> It<(Float, u64, RoundingMode)>
{
    reshape_2_1_to_3(Box::new(lex_pairs(
        exhaustive_pairs_big_tiny(exhaustive_floats(), exhaustive_positive_primitive_ints()),
        exhaustive_rounding_modes().filter(|rm| *rm != Exact),
    )))
}

pub(crate) fn log_base_2_1_plus_x_round_valid(x: &Float, rm: RoundingMode) -> bool {
    rm != Exact || *x == 0u32 || *x <= -1i32
}

pub fn log_base_power_of_2_1_plus_x_round_valid(x: &Float, pow: i64, rm: RoundingMode) -> bool {
    if pow == 0 {
        return false;
    }
    rm != Exact
        || !x.is_finite()
        || *x == 0u32
        || *x <= -1i32
        || crate::float::exponential::log_base_2_1_plus_x::log_base_2_1_plus_x_exact(x).is_some_and(
            |m| {
                Float::from(m)
                    .div_prec(Float::from(pow), x.significant_bits())
                    .1
                    == Equal
            },
        )
}

pub fn exhaustive_float_signed_rounding_mode_triple_gen_var_9() -> It<(Float, i64, RoundingMode)> {
    reshape_2_1_to_3(Box::new(
        lex_pairs(
            exhaustive_pairs_big_tiny(exhaustive_floats(), exhaustive_nonzero_signeds()),
            exhaustive_rounding_modes(),
        )
        .filter(|&((ref x, pow), rm)| log_base_power_of_2_1_plus_x_round_valid(x, pow, rm)),
    ))
}

pub fn exhaustive_float_signed_rounding_mode_triple_gen_var_10() -> It<(Float, i64, RoundingMode)> {
    reshape_2_1_to_3(Box::new(
        lex_pairs(
            exhaustive_pairs_big_tiny(exhaustive_extreme_floats(), exhaustive_nonzero_signeds()),
            exhaustive_rounding_modes(),
        )
        .filter(|&((ref x, pow), rm)| log_base_power_of_2_1_plus_x_round_valid(x, pow, rm)),
    ))
}

pub fn exhaustive_float_rounding_mode_pair_gen_var_40() -> It<(Float, RoundingMode)> {
    Box::new(
        lex_pairs(exhaustive_floats(), exhaustive_rounding_modes())
            .filter(|(f, rm)| log_base_2_1_plus_x_round_valid(f, *rm)),
    )
}

pub fn exhaustive_float_rounding_mode_pair_gen_var_41() -> It<(Float, RoundingMode)> {
    Box::new(
        lex_pairs(exhaustive_extreme_floats(), exhaustive_rounding_modes())
            .filter(|(f, rm)| log_base_2_1_plus_x_round_valid(f, *rm)),
    )
}

pub(crate) fn log_base_10_round_valid(x: &Float, rm: RoundingMode) -> bool {
    if rm != Exact || !x.is_finite() || *x <= 0u32 || *x == 1u32 {
        return true;
    }
    match float_is_power_of_10(x) {
        Some(n) => Float::from_unsigned_prec(n, x.significant_bits()).1 == Equal,
        None => false,
    }
}

pub fn exhaustive_float_rounding_mode_pair_gen_var_42() -> It<(Float, RoundingMode)> {
    Box::new(
        lex_pairs(exhaustive_floats(), exhaustive_rounding_modes())
            .filter(|(f, rm)| log_base_10_round_valid(f, *rm)),
    )
}

pub fn exhaustive_float_rounding_mode_pair_gen_var_43() -> It<(Float, RoundingMode)> {
    Box::new(
        lex_pairs(exhaustive_extreme_floats(), exhaustive_rounding_modes())
            .filter(|(f, rm)| log_base_10_round_valid(f, *rm)),
    )
}

// Valid inputs to `Float::log_base_10_round`, excluding those with `Exact` (a non-`Exact` rounding
// mode is valid for any `Float`).
pub fn exhaustive_float_rounding_mode_pair_gen_var_44() -> It<(Float, RoundingMode)> {
    Box::new(lex_pairs(
        exhaustive_floats(),
        exhaustive_rounding_modes().filter(|rm| *rm != Exact),
    ))
}

pub fn log_base_10_1_plus_x_prec_round_valid(x: &Float, prec: u64, rm: RoundingMode) -> bool {
    if rm != Exact || !x.is_finite() || *x == 0u32 || *x <= -1i32 {
        return true;
    }
    // rm == Exact and x is finite, nonzero, and greater than -1: exact only when 1 + x = 10^m and
    // the result m is representable at the target precision.
    log_base_1_plus_x_rational(x, 10).is_some_and(|q| Float::from_rational_prec(q, prec).1 == Equal)
}

pub fn exhaustive_float_unsigned_rounding_mode_triple_gen_var_34() -> It<(Float, u64, RoundingMode)>
{
    reshape_2_1_to_3(Box::new(
        lex_pairs(
            exhaustive_pairs_big_tiny(exhaustive_floats(), exhaustive_positive_primitive_ints()),
            exhaustive_rounding_modes(),
        )
        .filter(|&((ref x, p), rm)| log_base_10_1_plus_x_prec_round_valid(x, p, rm)),
    ))
}

pub fn exhaustive_float_unsigned_rounding_mode_triple_gen_var_35() -> It<(Float, u64, RoundingMode)>
{
    reshape_2_1_to_3(Box::new(
        lex_pairs(
            exhaustive_pairs_big_tiny(
                exhaustive_extreme_floats(),
                exhaustive_positive_primitive_ints(),
            ),
            exhaustive_rounding_modes(),
        )
        .filter(|&((ref x, p), rm)| log_base_10_1_plus_x_prec_round_valid(x, p, rm)),
    ))
}

pub(crate) fn log_base_10_1_plus_x_round_valid(x: &Float, rm: RoundingMode) -> bool {
    if rm != Exact || !x.is_finite() || *x == 0u32 || *x <= -1i32 {
        return true;
    }
    log_base_1_plus_x_rational(x, 10)
        .is_some_and(|q| Float::from_rational_prec(q, x.significant_bits()).1 == Equal)
}

pub fn exhaustive_float_rounding_mode_pair_gen_var_45() -> It<(Float, RoundingMode)> {
    Box::new(
        lex_pairs(exhaustive_floats(), exhaustive_rounding_modes())
            .filter(|(f, rm)| log_base_10_1_plus_x_round_valid(f, *rm)),
    )
}

pub fn exhaustive_float_rounding_mode_pair_gen_var_46() -> It<(Float, RoundingMode)> {
    Box::new(
        lex_pairs(exhaustive_extreme_floats(), exhaustive_rounding_modes())
            .filter(|(f, rm)| log_base_10_1_plus_x_round_valid(f, *rm)),
    )
}

// -- (Float, ToSciOptions) --

// Whether `to_sci_string` accepts `(x, options)` and produces a string of manageable length: the
// pair must be valid per `to_sci_valid`, and combinations that would make the digit count huge (a
// large precision or scale, or a `Complete` or `Scale` conversion of a `Float` with a large
// exponent) are excluded.
pub(crate) fn float_to_sci_options_valid(x: &Float, options: ToSciOptions) -> bool {
    const MAX_DIGITS: u64 = 10_000;
    if !to_sci_valid(x, options) {
        return false;
    }
    let exponent_small = match x.get_exponent() {
        Some(exponent) => u64::from(exponent.unsigned_abs()) <= MAX_DIGITS,
        None => true,
    };
    match options.get_size_options() {
        SciSizeOptions::Precision(precision) => precision <= MAX_DIGITS,
        SciSizeOptions::Scale(scale) => scale <= MAX_DIGITS && exponent_small,
        SciSizeOptions::Complete => exponent_small,
    }
}

pub fn exhaustive_float_to_sci_options_pair_gen() -> It<(Float, ToSciOptions)> {
    Box::new(exhaustive_pairs(
        exhaustive_floats(),
        exhaustive_to_sci_options(),
    ))
}

pub fn exhaustive_float_to_sci_options_pair_gen_var_1() -> It<(Float, ToSciOptions)> {
    Box::new(
        exhaustive_pairs(exhaustive_floats(), exhaustive_to_sci_options())
            .filter(|(x, options)| float_to_sci_options_valid(x, *options)),
    )
}

// The same as var 1, but over extreme `Float`s. `float_to_sci_options_valid` rejects an extreme
// exponent paired with `Scale` or `Complete` sizing, since writing every digit of such a value
// would take hundreds of millions of them, so what survives is the digit-count-bounded `Precision`
// sizing.
pub fn exhaustive_float_to_sci_options_pair_gen_var_2() -> It<(Float, ToSciOptions)> {
    Box::new(
        exhaustive_pairs(exhaustive_extreme_floats(), exhaustive_to_sci_options())
            .filter(|(x, options)| float_to_sci_options_valid(x, *options)),
    )
}

// -- (Integer, PrimitiveUnsigned, RoundingMode) --

// vars 1 through 2 are in malachite-nz.

pub fn exhaustive_integer_unsigned_rounding_mode_triple_gen_var_3()
-> It<(Integer, u64, RoundingMode)> {
    reshape_2_1_to_3(Box::new(
        lex_pairs(
            exhaustive_pairs_big_tiny(exhaustive_integers(), exhaustive_positive_primitive_ints()),
            exhaustive_rounding_modes(),
        )
        .filter(|&((ref n, prec), rm)| {
            rm != Exact || *n == 0u32 || n.significant_bits() - n.trailing_zeros().unwrap() <= prec
        }),
    ))
}

pub fn exhaustive_integer_unsigned_rounding_mode_triple_gen_var_4()
-> It<(Integer, u64, RoundingMode)> {
    reshape_2_1_to_3(Box::new(lex_pairs(
        exhaustive_pairs_big_tiny(exhaustive_integers(), exhaustive_positive_primitive_ints()),
        exhaustive_rounding_modes().filter(|rm| *rm != Exact),
    )))
}

// -- (Natural, PrimitiveUnsigned, RoundingMode) --

// var 1 is in malachite-nz.

pub fn exhaustive_natural_unsigned_rounding_mode_triple_gen_var_2()
-> It<(Natural, u64, RoundingMode)> {
    reshape_2_1_to_3(Box::new(
        lex_pairs(
            exhaustive_pairs_big_tiny(exhaustive_naturals(), exhaustive_positive_primitive_ints()),
            exhaustive_rounding_modes(),
        )
        .filter(|&((ref n, prec), rm)| {
            rm != Exact || *n == 0u32 || n.significant_bits() - n.trailing_zeros().unwrap() <= prec
        }),
    ))
}

pub fn exhaustive_natural_unsigned_rounding_mode_triple_gen_var_3()
-> It<(Natural, u64, RoundingMode)> {
    reshape_2_1_to_3(Box::new(lex_pairs(
        exhaustive_pairs_big_tiny(exhaustive_naturals(), exhaustive_positive_primitive_ints()),
        exhaustive_rounding_modes().filter(|&rm| rm != Exact),
    )))
}

// -- (PrimitiveFloat, PrimitiveUnsigned, RoundingMode) --

// vars 1 through 2 are in malachite-base.

pub fn from_primitive_float_prec_round_valid<T: PrimitiveFloat>(
    x: T,
    p: u64,
    rm: RoundingMode,
) -> bool
where
    Float: From<T>,
{
    set_prec_round_valid(&Float::from(x), p, rm)
}

pub fn exhaustive_primitive_float_unsigned_rounding_mode_triple_gen_var_3<T: PrimitiveFloat>()
-> It<(T, u64, RoundingMode)>
where
    Float: From<T>,
{
    reshape_2_1_to_3(Box::new(
        lex_pairs(
            exhaustive_pairs_big_tiny(
                exhaustive_primitive_floats(),
                exhaustive_positive_primitive_ints(),
            ),
            exhaustive_rounding_modes(),
        )
        .filter(|&((x, p), rm)| from_primitive_float_prec_round_valid(x, p, rm)),
    ))
}

pub fn exhaustive_primitive_float_unsigned_rounding_mode_triple_gen_var_4<T: PrimitiveFloat>()
-> It<(T, u64, RoundingMode)>
where
    Float: From<T>,
{
    reshape_2_1_to_3(Box::new(lex_pairs(
        exhaustive_pairs_big_tiny(
            exhaustive_primitive_floats(),
            exhaustive_positive_primitive_ints(),
        ),
        exhaustive_rounding_modes().filter(|rm| *rm != Exact),
    )))
}

// -- (PrimitiveSigned, PrimitiveUnsigned, RoundingMode) --

// vars 1 through 2 are in malachite-base.

pub fn exhaustive_signed_unsigned_rounding_mode_triple_gen_var_3<T: PrimitiveSigned>()
-> It<(T, u64, RoundingMode)> {
    reshape_2_1_to_3(Box::new(
        lex_pairs(
            exhaustive_pairs_big_tiny(
                exhaustive_signeds::<T>(),
                exhaustive_positive_primitive_ints(),
            ),
            exhaustive_rounding_modes(),
        )
        .filter(|&((ref n, prec), rm)| {
            rm != Exact || *n == T::ZERO || n.significant_bits() - n.trailing_zeros() <= prec
        }),
    ))
}

pub fn exhaustive_signed_unsigned_rounding_mode_triple_gen_var_4<T: PrimitiveSigned>()
-> It<(T, u64, RoundingMode)> {
    reshape_2_1_to_3(Box::new(lex_pairs(
        exhaustive_pairs_big_tiny(
            exhaustive_signeds::<T>(),
            exhaustive_positive_primitive_ints(),
        ),
        exhaustive_rounding_modes().filter(|rm| *rm != Exact),
    )))
}

pub fn exhaustive_signed_unsigned_rounding_mode_triple_gen_var_5() -> It<(i64, u64, RoundingMode)> {
    reshape_2_1_to_3(Box::new(
        lex_pairs(
            exhaustive_pairs_big_tiny(exhaustive_signeds(), exhaustive_positive_primitive_ints()),
            exhaustive_rounding_modes(),
        )
        .filter(|&((pow, _), rm)| {
            rm != Exact
                || (Float::MIN_EXPONENT..=Float::MAX_EXPONENT)
                    .contains(&i32::saturating_from(pow).saturating_add(1))
        }),
    ))
}

// -- (PrimitiveUnsigned, PrimitiveUnsigned) --

// All `(base, prec)` pairs with `base` in `[2, 62]` and `prec` positive: the inputs of
// `get_str_digit_count`.
pub fn exhaustive_unsigned_pair_gen_var_51() -> It<(u64, u64)> {
    Box::new(exhaustive_pairs(
        primitive_int_increasing_inclusive_range::<u64>(2, 62),
        exhaustive_positive_primitive_ints::<u64>(),
    ))
}

// The name and the return type are both fixed by convention, and rustfmt cannot break the signature
// anywhere that brings it under the limit.
#[cfg_attr(dylint_lib = "malachite_lints", expect(long_lines))]
pub fn exhaustive_unsigned_unsigned_rounding_mode_triple_gen_var_10() -> It<(u64, u64, RoundingMode)>
{
    reshape_2_1_to_3(Box::new(lex_pairs(
        exhaustive_pairs(
            primitive_int_increasing_inclusive_range::<u64>(2, 62),
            exhaustive_positive_primitive_ints::<u64>(),
        ),
        exhaustive_rounding_modes().filter(|rm| *rm != Exact),
    )))
}

pub fn exhaustive_unsigned_pair_gen_var_57() -> It<(u64, u64)> {
    Box::new(exhaustive_pairs(
        exhaustive_unsigneds::<u64>(),
        exhaustive_positive_primitive_ints::<u64>(),
    ))
}

// The name and the return type are both fixed by convention, and rustfmt cannot break the signature
// anywhere that brings it under the limit.
#[cfg_attr(dylint_lib = "malachite_lints", expect(long_lines))]
pub fn exhaustive_unsigned_unsigned_rounding_mode_triple_gen_var_12() -> It<(u64, u64, RoundingMode)>
{
    reshape_2_1_to_3(Box::new(lex_pairs(
        exhaustive_pairs(
            exhaustive_unsigneds::<u64>(),
            exhaustive_positive_primitive_ints::<u64>(),
        ),
        exhaustive_rounding_modes().filter(|rm| *rm != Exact),
    )))
}

// -- (PrimitiveUnsigned, PrimitiveUnsigned, RoundingMode) --

// vars 1 through 5 are in malachite-base.

pub fn exhaustive_unsigned_unsigned_rounding_mode_triple_gen_var_6<T: PrimitiveUnsigned>()
-> It<(T, u64, RoundingMode)> {
    reshape_2_1_to_3(Box::new(
        lex_pairs(
            exhaustive_pairs_big_tiny(
                exhaustive_unsigneds::<T>(),
                exhaustive_positive_primitive_ints(),
            ),
            exhaustive_rounding_modes(),
        )
        .filter(|&((ref n, prec), rm)| {
            rm != Exact || *n == T::ZERO || n.significant_bits() - n.trailing_zeros() <= prec
        }),
    ))
}

// All `(n, prec, RoundingMode)` where `Exact` is only used when n is 0 or 1. Valid for both
// `Float::ln_unsigned_prec_round` (log(n) is exact iff n is 0 or 1) and
// `Float::sqrt_unsigned_prec_round` (n = 0 and n = 1 are perfect squares, so sqrt(n) is exact).
pub fn exhaustive_unsigned_unsigned_rounding_mode_triple_gen_var_8<T: PrimitiveUnsigned>()
-> It<(T, u64, RoundingMode)> {
    reshape_2_1_to_3(Box::new(
        lex_pairs(
            exhaustive_pairs_big_tiny(
                exhaustive_unsigneds::<T>(),
                exhaustive_positive_primitive_ints(),
            ),
            exhaustive_rounding_modes(),
        )
        .filter(|&((ref n, _prec), rm)| rm != Exact || n.significant_bits() <= 1),
    ))
}

pub fn exhaustive_unsigned_unsigned_rounding_mode_triple_gen_var_7<T: PrimitiveUnsigned>()
-> It<(T, u64, RoundingMode)> {
    reshape_2_1_to_3(Box::new(lex_pairs(
        exhaustive_pairs_big_tiny(
            exhaustive_unsigneds::<T>(),
            exhaustive_positive_primitive_ints(),
        ),
        exhaustive_rounding_modes().filter(|rm| *rm != Exact),
    )))
}

// All `(u64, u64, RoundingMode)` that are valid inputs to `Float::factorial_prec_round`, with the
// first element small.
type UURM = It<(u64, u64, RoundingMode)>;

pub fn exhaustive_unsigned_unsigned_rounding_mode_triple_gen_var_11() -> UURM {
    reshape_2_1_to_3(Box::new(
        lex_pairs(
            exhaustive_pairs_big_tiny(
                primitive_int_increasing_inclusive_range(0u64, 600),
                exhaustive_positive_primitive_ints(),
            ),
            exhaustive_rounding_modes(),
        )
        .filter(|&((n, prec), rm)| {
            rm != Exact || Float::factorial_prec_round(n, prec, Floor).1 == Equal
        }),
    ))
}

// -- (Rational, PrimitiveUnsigned, RoundingMode) --

pub fn exhaustive_rational_unsigned_rounding_mode_triple_gen_var_1()
-> It<(Rational, u64, RoundingMode)> {
    reshape_2_1_to_3(Box::new(
        lex_pairs(
            exhaustive_pairs_big_tiny(exhaustive_rationals(), exhaustive_positive_primitive_ints()),
            exhaustive_rounding_modes(),
        )
        .filter(|&((ref n, prec), rm)| {
            rm != Exact
                || n.denominator_ref().is_power_of_2()
                    && n.numerator_ref().significant_bits() <= prec
        }),
    ))
}

pub fn exhaustive_rational_unsigned_rounding_mode_triple_gen_var_2()
-> It<(Rational, u64, RoundingMode)> {
    reshape_2_1_to_3(Box::new(lex_pairs(
        exhaustive_pairs_big_tiny(exhaustive_rationals(), exhaustive_positive_primitive_ints()),
        exhaustive_rounding_modes().filter(|rm| *rm != Exact),
    )))
}

pub fn sqrt_rational_prec_round_valid(x: &Rational, prec: u64, rm: RoundingMode) -> bool {
    rm != Exact || Float::sqrt_rational_prec_round_ref(x, prec, Floor).1 == Equal
}

pub fn exhaustive_rational_unsigned_rounding_mode_triple_gen_var_3()
-> It<(Rational, u64, RoundingMode)> {
    reshape_2_1_to_3(Box::new(
        lex_pairs(
            exhaustive_pairs_big_tiny(exhaustive_rationals(), exhaustive_positive_primitive_ints()),
            exhaustive_rounding_modes(),
        )
        .filter(|&((ref n, prec), rm)| sqrt_rational_prec_round_valid(n, prec, rm)),
    ))
}

pub fn reciprocal_sqrt_rational_prec_round_valid(
    x: &Rational,
    prec: u64,
    rm: RoundingMode,
) -> bool {
    rm != Exact || Float::reciprocal_sqrt_rational_prec_round_ref(x, prec, Floor).1 == Equal
}

pub fn exhaustive_rational_unsigned_rounding_mode_triple_gen_var_4()
-> It<(Rational, u64, RoundingMode)> {
    reshape_2_1_to_3(Box::new(
        lex_pairs(
            exhaustive_pairs_big_tiny(exhaustive_rationals(), exhaustive_positive_primitive_ints()),
            exhaustive_rounding_modes(),
        )
        .filter(|&((ref n, prec), rm)| reciprocal_sqrt_rational_prec_round_valid(n, prec, rm)),
    ))
}

pub fn agm_rational_prec_round_valid(
    x: &Rational,
    y: &Rational,
    prec: u64,
    rm: RoundingMode,
) -> bool {
    rm != Exact
        || *x < 0u32
        || *y < 0u32
        || x == y && Float::from_rational_prec_round_ref(x, prec, Floor).1 == Equal
}

pub fn exhaustive_rational_unsigned_rounding_mode_triple_gen_var_5()
-> It<(Rational, u64, RoundingMode)> {
    reshape_2_1_to_3(Box::new(
        lex_pairs(
            exhaustive_pairs_big_tiny(
                exhaustive_non_negative_rationals(),
                exhaustive_positive_primitive_ints(),
            ),
            exhaustive_rounding_modes(),
        )
        .filter(|&((ref n, prec), rm)| {
            rm != Exact
                || n.denominator_ref().is_power_of_2()
                    && n.numerator_ref().significant_bits() <= prec
        }),
    ))
}

pub fn ln_rational_prec_round_valid(x: &Rational, _prec: u64, rm: RoundingMode) -> bool {
    rm != Exact || *x <= 0u32 || *x == 1u32
}

pub fn exhaustive_rational_unsigned_rounding_mode_triple_gen_var_6()
-> It<(Rational, u64, RoundingMode)> {
    reshape_2_1_to_3(Box::new(
        lex_pairs(
            exhaustive_pairs_big_tiny(exhaustive_rationals(), exhaustive_positive_primitive_ints()),
            exhaustive_rounding_modes(),
        )
        .filter(|&((ref n, prec), rm)| ln_rational_prec_round_valid(n, prec, rm)),
    ))
}

pub fn log_base_2_rational_prec_round_valid(x: &Rational, prec: u64, rm: RoundingMode) -> bool {
    // `checked_log_base_2` panics for nonpositive arguments, so the order of these tests matters.
    rm != Exact
        || *x <= 0u32
        || x.checked_log_base_2()
            .is_some_and(|k| Float::from_signed_prec(k, prec).1 == Equal)
}

pub fn exhaustive_rational_unsigned_rounding_mode_triple_gen_var_7()
-> It<(Rational, u64, RoundingMode)> {
    reshape_2_1_to_3(Box::new(
        lex_pairs(
            exhaustive_pairs_big_tiny(exhaustive_rationals(), exhaustive_positive_primitive_ints()),
            exhaustive_rounding_modes(),
        )
        .filter(|&((ref n, prec), rm)| log_base_2_rational_prec_round_valid(n, prec, rm)),
    ))
}

pub fn log_base_10_rational_prec_round_valid(x: &Rational, prec: u64, rm: RoundingMode) -> bool {
    // `checked_log_base` panics for nonpositive arguments, so the order of these tests matters.
    rm != Exact
        || *x <= 0u32
        || x.checked_log_base(10)
            .is_some_and(|m| Float::from_signed_prec(m, prec).1 == Equal)
}

pub fn exhaustive_rational_unsigned_rounding_mode_triple_gen_var_9()
-> It<(Rational, u64, RoundingMode)> {
    reshape_2_1_to_3(Box::new(
        lex_pairs(
            exhaustive_pairs_big_tiny(exhaustive_rationals(), exhaustive_positive_primitive_ints()),
            exhaustive_rounding_modes(),
        )
        .filter(|&((ref n, prec), rm)| log_base_10_rational_prec_round_valid(n, prec, rm)),
    ))
}

pub fn exp_rational_prec_round_valid(x: &Rational, _prec: u64, rm: RoundingMode) -> bool {
    // exp of a nonzero rational is transcendental, so `Exact` is valid only for x = 0 (exp(0) = 1).
    rm != Exact || *x == 0u32
}

// Whether `(x, prec, rm)` is a valid input to `Float::acos_rational_prec_round`.
pub fn acos_rational_prec_round_valid(x: &Rational, _prec: u64, rm: RoundingMode) -> bool {
    // the arccosine of a rational is transcendental except at x = 1, where it is zero, and is NaN
    // outside [-1, 1]; unlike the arcsine, x = 0 is not an exact case, since acos(0) is pi/2
    rm != Exact || *x == 1u32 || *x > 1u32 || *x < -1i32
}

// Whether `(x, prec, rm)` is a valid input to `Float::asec_rational_prec_round`.
pub fn asec_rational_prec_round_valid(x: &Rational, _prec: u64, rm: RoundingMode) -> bool {
    // the arcsecant of a rational is transcendental except at x = 1, where it is zero, and is NaN
    // inside (-1, 1)
    rm != Exact || *x == 1u32 || (*x < 1u32 && *x > -1i32)
}

// Whether `(x, prec, rm)` is a valid input to `Float::acot_rational_prec_round`.
pub fn acot_rational_prec_round_valid(_x: &Rational, _prec: u64, rm: RoundingMode) -> bool {
    // the arccotangent of a rational is transcendental everywhere, pi/2 at zero and pi/4 at +-1
    // included
    rm != Exact
}

// Whether `(x, prec, rm)` is a valid input to `Float::atanh_rational_prec_round`.
pub fn atanh_rational_prec_round_valid(x: &Rational, _prec: u64, rm: RoundingMode) -> bool {
    // the inverse hyperbolic tangent of a rational is transcendental except at x = 0, where it is
    // zero, and at x = +/-1, where it is infinite; it is NaN beyond
    rm != Exact || *x == 0u32 || x.ge_abs(&1u32)
}

// Whether `(x, prec, rm)` is a valid input to `Float::acosh_rational_prec_round`.
pub fn acosh_rational_prec_round_valid(x: &Rational, _prec: u64, rm: RoundingMode) -> bool {
    // the inverse hyperbolic cosine of a rational is transcendental except at x = 1, where it is
    // zero, and is NaN below 1
    rm != Exact || *x <= 1u32
}

// Whether `(x, prec, rm)` is a valid input to `Float::asech_rational_prec_round`.
pub fn asech_rational_prec_round_valid(x: &Rational, _prec: u64, rm: RoundingMode) -> bool {
    // the inverse hyperbolic secant of a rational is transcendental except at x = 1, where it is
    // zero; it is infinite at 0 and NaN outside [0, 1]
    rm != Exact || *x <= 0u32 || *x >= 1u32
}

// Whether `(x, prec, rm)` is a valid input to `Float::asech_prec_round` with x in (0, 1]: the
// inverse hyperbolic secant of such an x is transcendental except at x = 1, where it is zero.
pub fn asech_prec_round_valid(x: &Float, _prec: u64, rm: RoundingMode) -> bool {
    *x > 0u32 && *x <= 1u32 && (rm != Exact || *x == 1u32)
}

// Whether `(x, prec, rm)` is a valid input to `Float::acoth_prec_round` with x finite and |x| >= 1:
// the inverse hyperbolic cotangent of such an x is transcendental except at x = ±1, where it is
// infinite.
pub fn acoth_prec_round_valid(x: &Float, _prec: u64, rm: RoundingMode) -> bool {
    x.is_finite() && x.ge_abs(&1u32) && (rm != Exact || *x == 1u32 || *x == -1i32)
}

// Whether `(x, prec, rm)` is a valid input to `Float::acoth_rational_prec_round`.
pub fn acoth_rational_prec_round_valid(x: &Rational, _prec: u64, rm: RoundingMode) -> bool {
    // the inverse hyperbolic cotangent of a rational is transcendental for |x| > 1, infinite at x =
    // ±1, and NaN for |x| < 1
    rm != Exact || x.le_abs(&1u32)
}

// Whether `(x, prec, rm)` is a valid input to `Float::acsc_rational_prec_round`.
pub fn acsc_rational_prec_round_valid(x: &Rational, _prec: u64, rm: RoundingMode) -> bool {
    // the arccosecant of a rational is transcendental for |x| >= 1 -- pi/2 included, unlike the
    // arcsecant's zero at x = 1 -- and is NaN inside (-1, 1)
    rm != Exact || (*x < 1u32 && *x > -1i32)
}

pub fn exhaustive_rational_unsigned_rounding_mode_triple_gen_var_10()
-> It<(Rational, u64, RoundingMode)> {
    reshape_2_1_to_3(Box::new(
        lex_pairs(
            exhaustive_pairs_big_tiny(exhaustive_rationals(), exhaustive_positive_primitive_ints()),
            exhaustive_rounding_modes(),
        )
        .filter(|&((ref n, prec), rm)| exp_rational_prec_round_valid(n, prec, rm)),
    ))
}

pub fn exhaustive_rational_unsigned_rounding_mode_triple_gen_var_11()
-> It<(Rational, u64, RoundingMode)> {
    reshape_2_1_to_3(Box::new(
        lex_pairs(
            exhaustive_pairs_big_tiny(exhaustive_rationals(), exhaustive_positive_primitive_ints()),
            exhaustive_rounding_modes(),
        )
        .filter(|&((ref n, prec), rm)| acos_rational_prec_round_valid(n, prec, rm)),
    ))
}

pub fn exhaustive_rational_unsigned_rounding_mode_triple_gen_var_12()
-> It<(Rational, u64, RoundingMode)> {
    reshape_2_1_to_3(Box::new(
        lex_pairs(
            exhaustive_pairs_big_tiny(exhaustive_rationals(), exhaustive_positive_primitive_ints()),
            exhaustive_rounding_modes(),
        )
        .filter(|&((ref n, prec), rm)| asec_rational_prec_round_valid(n, prec, rm)),
    ))
}

// -- (Rational, PrimitiveSigned, PrimitiveUnsigned, RoundingMode) --

pub fn log_base_power_of_2_rational_prec_round_valid(
    x: &Rational,
    pow: i64,
    prec: u64,
    rm: RoundingMode,
) -> bool {
    if pow == 0 {
        return false;
    }
    // `checked_log_base_2` panics for nonpositive arguments, so the order of these tests matters.
    rm != Exact
        || *x <= 0u32
        || x.checked_log_base_2()
            .is_some_and(|k| Float::from(k).div_prec(Float::from(pow), prec).1 == Equal)
}

pub fn exhaustive_rational_signed_unsigned_rounding_mode_quadruple_gen_var_1()
-> It<(Rational, i64, u64, RoundingMode)> {
    reshape_3_1_to_4(Box::new(
        lex_pairs(
            exhaustive_triples_custom_output(
                exhaustive_rationals(),
                exhaustive_nonzero_signeds(),
                exhaustive_positive_primitive_ints(),
                BitDistributorOutputType::normal(1),
                BitDistributorOutputType::tiny(),
                BitDistributorOutputType::tiny(),
            ),
            exhaustive_rounding_modes(),
        )
        .filter(|&((ref n, pow, prec), rm)| {
            log_base_power_of_2_rational_prec_round_valid(n, pow, prec, rm)
        }),
    ))
}

// -- (Rational, PrimitiveUnsigned, PrimitiveUnsigned, RoundingMode) --

pub fn log_base_rational_prec_round_valid(
    x: &Rational,
    base: u64,
    prec: u64,
    rm: RoundingMode,
) -> bool {
    if base < 2 {
        return false;
    }
    // `checked_log_base` panics for nonpositive arguments, so the order of these tests matters.
    if rm != Exact || *x <= 0u32 {
        return true;
    }
    if base.is_power_of_2() {
        return log_base_power_of_2_rational_prec_round_valid(
            x,
            i64::from(base.trailing_zeros()),
            prec,
            rm,
        );
    }
    // rm == Exact and x > 0: exact only when log_base(x) is a rational representable at `prec`.
    rational_log_base_of_rational(x, base)
        .is_some_and(|q| Float::from_rational_prec(q, prec).1 == Equal)
}

pub fn exhaustive_rational_unsigned_unsigned_rounding_mode_quadruple_gen_var_1()
-> It<(Rational, u64, u64, RoundingMode)> {
    reshape_3_1_to_4(Box::new(
        lex_pairs(
            exhaustive_triples_custom_output(
                exhaustive_rationals(),
                primitive_int_increasing_inclusive_range(2, u64::MAX),
                exhaustive_positive_primitive_ints(),
                BitDistributorOutputType::normal(1),
                BitDistributorOutputType::tiny(),
                BitDistributorOutputType::tiny(),
            ),
            exhaustive_rounding_modes(),
        )
        .filter(|&((ref n, base, prec), rm)| log_base_rational_prec_round_valid(n, base, prec, rm)),
    ))
}

// Whether `(exp, base, prec, rm)` is a valid input to `Float::unsigned_pow_rational_prec_round`:
// `Exact` is only allowed when base^exp is exactly representable at the given precision.
pub fn unsigned_pow_rational_prec_round_valid(
    exp: &Rational,
    base: u64,
    prec: u64,
    rm: RoundingMode,
) -> bool {
    rm != Exact || Float::unsigned_pow_rational_prec_round_ref(base, exp, prec, Floor).1 == Equal
}

pub fn exhaustive_rational_unsigned_unsigned_rounding_mode_quadruple_gen_var_2()
-> It<(Rational, u64, u64, RoundingMode)> {
    reshape_3_1_to_4(Box::new(
        lex_pairs(
            exhaustive_triples_custom_output(
                exhaustive_rationals(),
                exhaustive_unsigneds(),
                exhaustive_positive_primitive_ints(),
                BitDistributorOutputType::normal(1),
                BitDistributorOutputType::normal(1),
                BitDistributorOutputType::tiny(),
            ),
            exhaustive_rounding_modes(),
        )
        .filter(|&((ref q, k, prec), rm)| unsigned_pow_rational_prec_round_valid(q, k, prec, rm)),
    ))
}

// Whether `(x, base, prec, rm)` is a valid input to
// `Float::unsigned_pow_x_minus_1_rational_prec_round`: `Exact` is only allowed when base^x - 1 is
// exactly representable at the given precision.
pub fn unsigned_pow_x_minus_1_rational_prec_round_valid(
    x: &Rational,
    base: u64,
    prec: u64,
    rm: RoundingMode,
) -> bool {
    rm != Exact
        || Float::unsigned_pow_x_minus_1_rational_prec_round_ref(base, x, prec, Floor).1 == Equal
}

pub fn exhaustive_rational_unsigned_unsigned_rounding_mode_quadruple_gen_var_17()
-> It<(Rational, u64, u64, RoundingMode)> {
    reshape_3_1_to_4(Box::new(
        lex_pairs(
            exhaustive_triples_custom_output(
                exhaustive_rationals(),
                exhaustive_unsigneds(),
                exhaustive_positive_primitive_ints(),
                BitDistributorOutputType::normal(1),
                BitDistributorOutputType::normal(1),
                BitDistributorOutputType::tiny(),
            ),
            exhaustive_rounding_modes(),
        )
        .filter(|&((ref q, k, prec), rm)| {
            unsigned_pow_x_minus_1_rational_prec_round_valid(q, k, prec, rm)
        }),
    ))
}

// -- (Rational, Rational, PrimitiveUnsigned, RoundingMode) --

pub fn exhaustive_rational_rational_unsigned_rounding_mode_quadruple_gen_var_1()
-> It<(Rational, Rational, u64, RoundingMode)> {
    Box::new(
        reshape_3_1_to_4(Box::new(lex_pairs(
            exhaustive_triples_xxy_custom_output(
                exhaustive_rationals(),
                exhaustive_positive_primitive_ints::<u64>(),
                BitDistributorOutputType::normal(1),
                BitDistributorOutputType::normal(1),
                BitDistributorOutputType::tiny(),
            ),
            exhaustive_rounding_modes(),
        )))
        .filter(|(x, y, prec, rm)| agm_rational_prec_round_valid(x, y, *prec, *rm)),
    )
}

pub fn exhaustive_rational_rational_unsigned_rounding_mode_quadruple_gen_var_6()
-> It<(Rational, Rational, u64, RoundingMode)> {
    Box::new(
        reshape_3_1_to_4(Box::new(lex_pairs(
            exhaustive_triples_xxy_custom_output(
                exhaustive_rationals(),
                exhaustive_positive_primitive_ints::<u64>(),
                BitDistributorOutputType::normal(1),
                BitDistributorOutputType::normal(1),
                BitDistributorOutputType::tiny(),
            ),
            exhaustive_rounding_modes(),
        )))
        .filter(|(x, y, prec, rm)| hypot_rational_prec_round_valid(x, y, *prec, *rm)),
    )
}

// The result is exact only when it is zero, which needs y = 0 and a nonnegative x.
pub fn atan2_rational_prec_round_valid(
    y: &Rational,
    x: &Rational,
    _prec: u64,
    rm: RoundingMode,
) -> bool {
    rm != Exact || (*y == 0u32 && *x >= 0u32)
}

pub fn exhaustive_rational_rational_unsigned_rounding_mode_quadruple_gen_var_4()
-> It<(Rational, Rational, u64, RoundingMode)> {
    Box::new(
        reshape_3_1_to_4(Box::new(lex_pairs(
            exhaustive_triples_xxy_custom_output(
                exhaustive_rationals(),
                exhaustive_positive_primitive_ints::<u64>(),
                BitDistributorOutputType::normal(1),
                BitDistributorOutputType::normal(1),
                BitDistributorOutputType::tiny(),
            ),
            exhaustive_rounding_modes(),
        )))
        .filter(|(y, x, prec, rm)| atan2_rational_prec_round_valid(y, x, *prec, *rm)),
    )
}

pub fn log_base_rational_rational_base_prec_round_valid(
    x: &Rational,
    base: &Rational,
    prec: u64,
    rm: RoundingMode,
) -> bool {
    if *base <= 1u32 {
        // The base must be greater than 1.
        return false;
    }
    if rm != Exact || *x <= 0u32 || *x == 1u32 {
        return true;
    }
    // rm == Exact and x is positive and not 1: exact only when log_base(x) is rational and
    // representable at the target precision.
    rational_log_base_rational_rational_base(x, base)
        .is_some_and(|q| Float::from_rational_prec(q, prec).1 == Equal)
}

// All `(Rational, Rational, u64, RoundingMode)` that are valid inputs to
// `Float::log_base_rational_rational_base_prec_round`.
pub fn exhaustive_rational_rational_unsigned_rounding_mode_quadruple_gen_var_2()
-> It<(Rational, Rational, u64, RoundingMode)> {
    Box::new(
        reshape_3_1_to_4(Box::new(lex_pairs(
            exhaustive_triples_xxy_custom_output(
                exhaustive_rationals(),
                exhaustive_positive_primitive_ints::<u64>(),
                BitDistributorOutputType::normal(1),
                BitDistributorOutputType::normal(1),
                BitDistributorOutputType::tiny(),
            ),
            exhaustive_rounding_modes(),
        )))
        .filter(|(x, y, prec, rm)| {
            log_base_rational_rational_base_prec_round_valid(x, y, *prec, *rm)
        }),
    )
}

pub fn rational_pow_rational_prec_round_valid(
    x: &Rational,
    y: &Rational,
    prec: u64,
    rm: RoundingMode,
) -> bool {
    // For `Exact`, the power is representable exactly iff computing it toward negative infinity is
    // already exact.
    rm != Exact || Float::rational_pow_rational_prec_round_ref(x, y, prec, Floor).1 == Equal
}

pub fn exhaustive_rational_rational_unsigned_rounding_mode_quadruple_gen_var_3()
-> It<(Rational, Rational, u64, RoundingMode)> {
    Box::new(
        reshape_3_1_to_4(Box::new(lex_pairs(
            exhaustive_triples_xxy_custom_output(
                exhaustive_rationals(),
                exhaustive_positive_primitive_ints::<u64>(),
                BitDistributorOutputType::normal(1),
                BitDistributorOutputType::normal(1),
                BitDistributorOutputType::tiny(),
            ),
            exhaustive_rounding_modes(),
        )))
        .filter(|(x, y, prec, rm)| rational_pow_rational_prec_round_valid(x, y, *prec, *rm)),
    )
}

// -- (Rational, Float, PrimitiveUnsigned, RoundingMode) --

pub fn log_base_rational_float_base_prec_round_valid(
    x: &Rational,
    base: &Float,
    prec: u64,
    rm: RoundingMode,
) -> bool {
    // Special and degenerate inputs (x not positive, x = 1, or base not finite-positive, or base =
    // 1) yield exact results (0, +-infinity, or NaN) and never panic with Exact.
    if rm != Exact
        || *x <= 0u32
        || *x == 1u32
        || !base.is_finite()
        || *base <= 0u32
        || *base == 1u32
    {
        return true;
    }
    log_base_rational_float_base_rational(x, base)
        .is_some_and(|q| Float::from_rational_prec(q, prec).1 == Equal)
}

// All `(Rational, Float, u64, RoundingMode)` that are valid inputs to
// `Float::log_base_rational_float_base_prec_round`.
pub fn exhaustive_rational_float_unsigned_rounding_mode_quadruple_gen_var_1()
-> It<(Rational, Float, u64, RoundingMode)> {
    Box::new(
        reshape_3_1_to_4(Box::new(lex_pairs(
            exhaustive_triples_custom_output(
                exhaustive_rationals(),
                exhaustive_floats(),
                exhaustive_positive_primitive_ints(),
                BitDistributorOutputType::normal(1),
                BitDistributorOutputType::normal(1),
                BitDistributorOutputType::tiny(),
            ),
            exhaustive_rounding_modes(),
        )))
        .filter(|(x, y, prec, rm)| log_base_rational_float_base_prec_round_valid(x, y, *prec, *rm)),
    )
}

pub fn exhaustive_rational_float_unsigned_rounding_mode_quadruple_gen_var_2()
-> It<(Rational, Float, u64, RoundingMode)> {
    Box::new(
        reshape_3_1_to_4(Box::new(lex_pairs(
            exhaustive_triples_custom_output(
                exhaustive_rationals(),
                exhaustive_extreme_floats(),
                exhaustive_positive_primitive_ints(),
                BitDistributorOutputType::normal(1),
                BitDistributorOutputType::normal(1),
                BitDistributorOutputType::tiny(),
            ),
            exhaustive_rounding_modes(),
        )))
        .filter(|(x, y, prec, rm)| log_base_rational_float_base_prec_round_valid(x, y, *prec, *rm)),
    )
}

// -- (Rational, RoundingMode) --

// vars 1 through 5 are in malachite-q.

pub fn exhaustive_rational_rounding_mode_pair_gen_var_6() -> It<(Rational, RoundingMode)> {
    Box::new(
        lex_pairs(exhaustive_rationals(), exhaustive_rounding_modes()).filter(|&(ref n, rm)| {
            rm != Exact
                || n.denominator_ref().is_power_of_2() && n.numerator_ref().significant_bits() <= 1
        }),
    )
}

// For each `(Float, base, m)` triple (base in 2..=62, m in 0..=20), all six rounding modes are
// generated consecutively.
pub fn exhaustive_float_signed_unsigned_rounding_mode_quadruple_gen_var_9()
-> It<(Float, i64, usize, RoundingMode)> {
    Box::new(
        reshape_3_1_to_4(Box::new(lex_pairs(
            exhaustive_triples(
                exhaustive_floats(),
                primitive_int_increasing_inclusive_range::<i64>(-36, 62)
                    .filter(|&b| (2..=62).contains(&b) || (-36..=-2).contains(&b)),
                primitive_int_increasing_inclusive_range::<usize>(0, 20),
            ),
            exhaustive_rounding_modes(),
        )))
        .filter(|(x, b0, m, rnd)| valid_float_get_str_quadruple(x, *b0, *m, *rnd)),
    )
}

// The same as var 9, but over extreme `Float`s: `get_str` has to scale by a power of the base as
// large as the exponent, which is where that scaling works hardest.
pub fn exhaustive_float_signed_unsigned_rounding_mode_quadruple_gen_var_15()
-> It<(Float, i64, usize, RoundingMode)> {
    Box::new(
        reshape_3_1_to_4(Box::new(lex_pairs(
            exhaustive_triples(
                exhaustive_extreme_floats(),
                primitive_int_increasing_inclusive_range::<i64>(-36, 62)
                    .filter(|&b| (2..=62).contains(&b) || (-36..=-2).contains(&b)),
                primitive_int_increasing_inclusive_range::<usize>(0, 20),
            ),
            exhaustive_rounding_modes(),
        )))
        .filter(|(x, b0, m, rnd)| valid_float_get_str_quadruple(x, *b0, *m, *rnd)),
    )
}

// All `(Float, base, m, RoundingMode)` inputs for `get_str` that rug's `to_sign_string_exp_round`
// also accepts: base restricted to 2..=36 (rug supports neither negative bases nor bases above 36)
// and rounding mode not `Exact` (rug has no exact rounding mode).
pub fn exhaustive_float_signed_unsigned_rounding_mode_quadruple_gen_var_10()
-> It<(Float, i64, usize, RoundingMode)> {
    reshape_3_1_to_4(Box::new(lex_pairs(
        exhaustive_triples(
            exhaustive_floats(),
            primitive_int_increasing_inclusive_range::<i64>(2, 36),
            primitive_int_increasing_inclusive_range::<usize>(0, 20),
        ),
        exhaustive_rounding_modes().filter(|&rm| rm != Exact),
    )))
}

// The same as var 10, but over extreme `Float`s, so that the rug cross-check applies to them too.
// rug's exponent range is `Float`'s, so it is a faithful oracle there.
pub fn exhaustive_float_signed_unsigned_rounding_mode_quadruple_gen_var_16()
-> It<(Float, i64, usize, RoundingMode)> {
    reshape_3_1_to_4(Box::new(lex_pairs(
        exhaustive_triples(
            exhaustive_extreme_floats(),
            primitive_int_increasing_inclusive_range::<i64>(2, 36),
            primitive_int_increasing_inclusive_range::<usize>(0, 20),
        ),
        exhaustive_rounding_modes().filter(|&rm| rm != Exact),
    )))
}

pub fn exp_prec_round_valid(x: &Float, _prec: u64, rm: RoundingMode) -> bool {
    rm != Exact || !x.is_normal()
}

// Whether `(x, prec, rm)` is a valid input to `Float.acos_prec_round`.
pub fn acos_prec_round_valid(x: &Float, prec: u64, rm: RoundingMode) -> bool {
    rm != Exact || x.acos_prec_round_ref(prec, Floor).1 == Equal
}

// Whether `(x, rm)` is a valid input to `Float.acos_round`.
pub fn acos_round_valid(x: &Float, rm: RoundingMode) -> bool {
    rm != Exact || x.acos_round_ref(Floor).1 == Equal
}

// Whether `(x, prec, rm)` is a valid input to `Float.asec_prec_round`.
pub fn asec_prec_round_valid(x: &Float, prec: u64, rm: RoundingMode) -> bool {
    rm != Exact || x.asec_prec_round_ref(prec, Floor).1 == Equal
}

// Whether `(x, rm)` is a valid input to `Float.asec_round`.
pub fn asec_round_valid(x: &Float, rm: RoundingMode) -> bool {
    rm != Exact || x.asec_round_ref(Floor).1 == Equal
}

// Whether `(x, prec, rm)` is a valid input to `Float.acsc_prec_round`.
pub fn acsc_prec_round_valid(x: &Float, prec: u64, rm: RoundingMode) -> bool {
    rm != Exact || x.acsc_prec_round_ref(prec, Floor).1 == Equal
}

// Whether `(x, rm)` is a valid input to `Float.acsc_round`.
pub fn acsc_round_valid(x: &Float, rm: RoundingMode) -> bool {
    rm != Exact || x.acsc_round_ref(Floor).1 == Equal
}

// Whether `(x, prec, rm)` is a valid input to `Float.acot_prec_round`.
pub fn acot_prec_round_valid(x: &Float, prec: u64, rm: RoundingMode) -> bool {
    rm != Exact || x.acot_prec_round_ref(prec, Floor).1 == Equal
}

// Whether `(x, rm)` is a valid input to `Float.acot_round`.
pub fn acot_round_valid(x: &Float, rm: RoundingMode) -> bool {
    rm != Exact || x.acot_round_ref(Floor).1 == Equal
}

// Whether `(x, u, prec, rm)` is a valid input to `Float.acot_with_period_prec_round`.
pub fn acot_with_period_prec_round_valid(x: &Float, u: u64, prec: u64, rm: RoundingMode) -> bool {
    rm != Exact || x.acot_with_period_prec_round_ref(u, prec, Floor).1 == Equal
}

// Whether `(x, u, rm)` is a valid input to `Float.acot_with_period_round`.
pub fn acot_with_period_round_valid(x: &Float, u: u64, rm: RoundingMode) -> bool {
    rm != Exact || x.acot_with_period_round_ref(u, Floor).1 == Equal
}

// Whether `(x, u, prec, rm)` is a valid input to `Float.acsc_with_period_prec_round`.
pub fn acsc_with_period_prec_round_valid(x: &Float, u: u64, prec: u64, rm: RoundingMode) -> bool {
    rm != Exact || x.acsc_with_period_prec_round_ref(u, prec, Floor).1 == Equal
}

// Whether `(x, u, rm)` is a valid input to `Float.acsc_with_period_round`.
pub fn acsc_with_period_round_valid(x: &Float, u: u64, rm: RoundingMode) -> bool {
    rm != Exact || x.acsc_with_period_round_ref(u, Floor).1 == Equal
}

pub(crate) fn exp_round_valid(x: &Float, rm: RoundingMode) -> bool {
    rm != Exact || !x.is_normal()
}

// All `(Float, u64, RoundingMode)` that are valid inputs to `Float.exp_prec_round`.
pub fn exhaustive_float_unsigned_rounding_mode_triple_gen_var_36() -> It<(Float, u64, RoundingMode)>
{
    reshape_2_1_to_3(Box::new(
        lex_pairs(
            exhaustive_pairs_big_tiny(exhaustive_floats(), exhaustive_positive_primitive_ints()),
            exhaustive_rounding_modes(),
        )
        .filter(|&((ref x, p), rm)| exp_prec_round_valid(x, p, rm)),
    ))
}

// All `(Float, u64, RoundingMode)` that are valid inputs to `Float.exp_prec_round`.
pub fn exhaustive_float_unsigned_rounding_mode_triple_gen_var_54() -> It<(Float, u64, RoundingMode)>
{
    reshape_2_1_to_3(Box::new(
        lex_pairs(
            exhaustive_pairs_big_tiny(exhaustive_floats(), exhaustive_positive_primitive_ints()),
            exhaustive_rounding_modes(),
        )
        .filter(|&((ref x, p), rm)| asech_prec_round_valid(x, p, rm)),
    ))
}

// All `(Float, u64, RoundingMode)` that are valid inputs to `Float.exp_prec_round`.
pub fn exhaustive_float_unsigned_rounding_mode_triple_gen_var_55() -> It<(Float, u64, RoundingMode)>
{
    reshape_2_1_to_3(Box::new(
        lex_pairs(
            exhaustive_pairs_big_tiny(exhaustive_floats(), exhaustive_positive_primitive_ints()),
            exhaustive_rounding_modes(),
        )
        .filter(|&((ref x, p), rm)| acoth_prec_round_valid(x, p, rm)),
    ))
}

pub fn exhaustive_float_unsigned_rounding_mode_triple_gen_var_42() -> It<(Float, u64, RoundingMode)>
{
    reshape_2_1_to_3(Box::new(
        lex_pairs(
            exhaustive_pairs_big_tiny(exhaustive_floats(), exhaustive_positive_primitive_ints()),
            exhaustive_rounding_modes(),
        )
        .filter(|&((ref x, p), rm)| acos_prec_round_valid(x, p, rm)),
    ))
}

pub fn exhaustive_float_unsigned_rounding_mode_triple_gen_var_45() -> It<(Float, u64, RoundingMode)>
{
    reshape_2_1_to_3(Box::new(
        lex_pairs(
            exhaustive_pairs_big_tiny(exhaustive_floats(), exhaustive_positive_primitive_ints()),
            exhaustive_rounding_modes(),
        )
        .filter(|&((ref x, p), rm)| asec_prec_round_valid(x, p, rm)),
    ))
}

// All `(Float, RoundingMode)` that are valid inputs to `Float.exp_round`.
pub fn exhaustive_float_rounding_mode_pair_gen_var_47() -> It<(Float, RoundingMode)> {
    Box::new(
        lex_pairs(exhaustive_floats(), exhaustive_rounding_modes())
            .filter(|(f, rm)| exp_round_valid(f, *rm)),
    )
}

pub fn exhaustive_float_rounding_mode_pair_gen_var_49() -> It<(Float, RoundingMode)> {
    Box::new(
        lex_pairs(exhaustive_floats(), exhaustive_rounding_modes())
            .filter(|(f, rm)| acos_round_valid(f, *rm)),
    )
}

pub fn exhaustive_float_rounding_mode_pair_gen_var_50() -> It<(Float, RoundingMode)> {
    Box::new(
        lex_pairs(exhaustive_floats(), exhaustive_rounding_modes())
            .filter(|(f, rm)| asec_round_valid(f, *rm)),
    )
}

// Whether `(x, prec, rm)` is a valid input to `Float::cbrt_prec_round`: `Exact` is only allowed
// when the cube root really is exact at the given precision.
pub fn cbrt_prec_round_valid(x: &Float, prec: u64, rm: RoundingMode) -> bool {
    rm != Exact || x.cbrt_prec_round_ref(prec, Floor).1 == Equal
}

// Whether `(x, rm)` is a valid input to `Float::cbrt_round`.
pub fn cbrt_round_valid(x: &Float, rm: RoundingMode) -> bool {
    rm != Exact || x.cbrt_round_ref(Floor).1 == Equal
}

// All `(Float, u64, RoundingMode)` that are valid inputs to `Float.cbrt_prec_round`.
pub fn exhaustive_float_unsigned_rounding_mode_triple_gen_var_37() -> It<(Float, u64, RoundingMode)>
{
    reshape_2_1_to_3(Box::new(
        lex_pairs(
            exhaustive_pairs_big_tiny(exhaustive_floats(), exhaustive_positive_primitive_ints()),
            exhaustive_rounding_modes(),
        )
        .filter(|&((ref x, p), rm)| cbrt_prec_round_valid(x, p, rm)),
    ))
}

// All `(Float, RoundingMode)` that are valid inputs to `Float.cbrt_round`.
pub fn exhaustive_float_rounding_mode_pair_gen_var_48() -> It<(Float, RoundingMode)> {
    Box::new(
        lex_pairs(exhaustive_floats(), exhaustive_rounding_modes())
            .filter(|(f, rm)| cbrt_round_valid(f, *rm)),
    )
}

// Whether `(x, k, prec, rm)` is a valid input to `Float::root_u_prec_round`: `Exact` is only
// allowed when the root really is exact at the given precision.
pub fn root_u_prec_round_valid(x: &Float, k: u64, prec: u64, rm: RoundingMode) -> bool {
    rm != Exact || x.root_u_prec_round_ref(k, prec, Floor).1 == Equal
}

// Whether `(x, k, prec, rm)` is a valid input to `Float::root_s_prec_round`: `Exact` is only
// allowed when the root really is exact at the given precision.
pub fn root_s_prec_round_valid(x: &Float, k: i64, prec: u64, rm: RoundingMode) -> bool {
    rm != Exact || x.root_s_prec_round_ref(k, prec, Floor).1 == Equal
}

// Whether `(x, k, prec, rm)` is a valid input to `Float::root_u_rational_prec_round`: `Exact` is
// only allowed when the root really is exact at the given precision. Whether `(x, u, prec, rm)` is
// a valid input to `Float::cos_with_period_rational_prec_round`: `Exact` is only allowed when the
// result really is exact.
pub fn cos_with_period_rational_prec_round_valid(
    x: &Rational,
    u: u64,
    prec: u64,
    rm: RoundingMode,
) -> bool {
    rm != Exact || Float::cos_with_period_rational_prec_round_ref(x, u, prec, Floor).1 == Equal
}

pub fn sin_with_period_rational_prec_round_valid(
    x: &Rational,
    u: u64,
    prec: u64,
    rm: RoundingMode,
) -> bool {
    rm != Exact || Float::sin_with_period_rational_prec_round_ref(x, u, prec, Floor).1 == Equal
}

// Whether `(x, u, prec, rm)` is a valid input to `Float::sin_cos_with_period_rational_prec_round`:
// `Exact` is only allowed when both the sine and the cosine are exact.
pub fn sin_cos_with_period_rational_prec_round_valid(
    x: &Rational,
    u: u64,
    prec: u64,
    rm: RoundingMode,
) -> bool {
    rm != Exact || {
        let (_, _, o_s, o_c) =
            Float::sin_cos_with_period_rational_prec_round_ref(x, u, prec, Floor);
        o_s == Equal && o_c == Equal
    }
}

// Whether `(x, u, prec, rm)` is a valid input to `Float::atan_with_period_rational_prec_round`.
pub fn atan_with_period_rational_prec_round_valid(
    x: &Rational,
    u: u64,
    prec: u64,
    rm: RoundingMode,
) -> bool {
    rm != Exact || Float::atan_with_period_rational_prec_round_ref(x, u, prec, Floor).1 == Equal
}

// Whether `(x, u, prec, rm)` is a valid input to `Float::asin_with_period_rational_prec_round`.
pub fn asin_with_period_rational_prec_round_valid(
    x: &Rational,
    u: u64,
    prec: u64,
    rm: RoundingMode,
) -> bool {
    rm != Exact || Float::asin_with_period_rational_prec_round_ref(x, u, prec, Floor).1 == Equal
}

// Whether `(x, u, prec, rm)` is a valid input to `Float::acos_with_period_rational_prec_round`.
pub fn acos_with_period_rational_prec_round_valid(
    x: &Rational,
    u: u64,
    prec: u64,
    rm: RoundingMode,
) -> bool {
    rm != Exact || Float::acos_with_period_rational_prec_round_ref(x, u, prec, Floor).1 == Equal
}

// Whether `(x, u, prec, rm)` is a valid input to `Float::asec_with_period_rational_prec_round`.
pub fn asec_with_period_rational_prec_round_valid(
    x: &Rational,
    u: u64,
    prec: u64,
    rm: RoundingMode,
) -> bool {
    rm != Exact || Float::asec_with_period_rational_prec_round_ref(x, u, prec, Floor).1 == Equal
}

// Whether `(x, u, prec, rm)` is a valid input to `Float::acot_with_period_rational_prec_round`.
pub fn acot_with_period_rational_prec_round_valid(
    x: &Rational,
    u: u64,
    prec: u64,
    rm: RoundingMode,
) -> bool {
    rm != Exact || Float::acot_with_period_rational_prec_round_ref(x, u, prec, Floor).1 == Equal
}

// Whether `(x, u, prec, rm)` is a valid input to `Float::acsc_with_period_rational_prec_round`.
pub fn acsc_with_period_rational_prec_round_valid(
    x: &Rational,
    u: u64,
    prec: u64,
    rm: RoundingMode,
) -> bool {
    rm != Exact || Float::acsc_with_period_rational_prec_round_ref(x, u, prec, Floor).1 == Equal
}

pub fn root_u_rational_prec_round_valid(x: &Rational, k: u64, prec: u64, rm: RoundingMode) -> bool {
    rm != Exact || Float::root_u_rational_prec_round_ref(x, k, prec, Floor).1 == Equal
}

// Whether `(x, k, prec, rm)` is a valid input to `Float::root_s_rational_prec_round`: `Exact` is
// only allowed when the root really is exact at the given precision.
pub fn root_s_rational_prec_round_valid(x: &Rational, k: i64, prec: u64, rm: RoundingMode) -> bool {
    rm != Exact || Float::root_s_rational_prec_round_ref(x, k, prec, Floor).1 == Equal
}

pub fn exhaustive_float_unsigned_unsigned_rounding_mode_quadruple_gen_var_13()
-> It<(Float, u64, u64, RoundingMode)> {
    reshape_3_1_to_4(Box::new(
        lex_pairs(
            exhaustive_triples(
                exhaustive_floats(),
                exhaustive_unsigneds(),
                exhaustive_positive_primitive_ints(),
            ),
            exhaustive_rounding_modes(),
        )
        .filter(|&((ref x, n, prec), rm)| root_u_prec_round_valid(x, n, prec, rm)),
    ))
}

// As `..._var_13`, but the `Float` may have an extreme exponent.
pub fn exhaustive_float_unsigned_unsigned_rounding_mode_quadruple_gen_var_14()
-> It<(Float, u64, u64, RoundingMode)> {
    reshape_3_1_to_4(Box::new(
        lex_pairs(
            exhaustive_triples(
                exhaustive_extreme_floats(),
                exhaustive_unsigneds(),
                exhaustive_positive_primitive_ints(),
            ),
            exhaustive_rounding_modes(),
        )
        .filter(|&((ref x, n, prec), rm)| root_u_prec_round_valid(x, n, prec, rm)),
    ))
}

// Whether `(x, u, prec, rm)` is a valid input to `Float::cos_with_period_prec_round`: `Exact` is
// only allowed when the result really is exact (x zero or non-finite, u zero, or x/u a multiple of
// 1/4 or, when 3 divides u, of 1/6).
pub fn cos_with_period_prec_round_valid(x: &Float, u: u64, prec: u64, rm: RoundingMode) -> bool {
    rm != Exact || x.cos_with_period_prec_round_ref(u, prec, Floor).1 == Equal
}

pub fn sin_with_period_prec_round_valid(x: &Float, u: u64, prec: u64, rm: RoundingMode) -> bool {
    rm != Exact || x.sin_with_period_prec_round_ref(u, prec, Floor).1 == Equal
}

// Whether `(x, u, rm)` is a valid input to `Float::sin_with_period_round`.
pub fn sin_with_period_round_valid(x: &Float, u: u64, rm: RoundingMode) -> bool {
    rm != Exact || x.sin_with_period_round_ref(u, Floor).1 == Equal
}

// Whether `(x, u, prec, rm)` is a valid input to `Float::sin_cos_with_period_prec_round`: `Exact`
// is only allowed when both the sine and the cosine are exact.
pub fn sin_cos_with_period_prec_round_valid(
    x: &Float,
    u: u64,
    prec: u64,
    rm: RoundingMode,
) -> bool {
    rm != Exact || {
        let (_, _, o_s, o_c) = x.sin_cos_with_period_prec_round_ref(u, prec, Floor);
        o_s == Equal && o_c == Equal
    }
}

// Whether `(x, u, prec, rm)` is a valid input to `Float::tan_with_period_prec_round`.
pub fn tan_with_period_prec_round_valid(x: &Float, u: u64, prec: u64, rm: RoundingMode) -> bool {
    rm != Exact || x.tan_with_period_prec_round_ref(u, prec, Floor).1 == Equal
}

// Whether `(x, u, rm)` is a valid input to `Float::tan_with_period_round`.
pub fn tan_with_period_round_valid(x: &Float, u: u64, rm: RoundingMode) -> bool {
    rm != Exact || x.tan_with_period_round_ref(u, Floor).1 == Equal
}

// Whether `(x, u, prec, rm)` is a valid input to `Float::tan_with_period_rational_prec_round`.
pub fn tan_with_period_rational_prec_round_valid(
    x: &Rational,
    u: u64,
    prec: u64,
    rm: RoundingMode,
) -> bool {
    rm != Exact || Float::tan_with_period_rational_prec_round_ref(x, u, prec, Floor).1 == Equal
}

// Whether `(x, u, prec, rm)` is a valid input to `Float::sec_with_period_prec_round`.
pub fn sec_with_period_prec_round_valid(x: &Float, u: u64, prec: u64, rm: RoundingMode) -> bool {
    rm != Exact || x.sec_with_period_prec_round_ref(u, prec, Floor).1 == Equal
}

// Whether `(x, u, rm)` is a valid input to `Float::sec_with_period_round`.
pub fn sec_with_period_round_valid(x: &Float, u: u64, rm: RoundingMode) -> bool {
    rm != Exact || x.sec_with_period_round_ref(u, Floor).1 == Equal
}

// Whether `(x, u, prec, rm)` is a valid input to `Float::sec_with_period_rational_prec_round`.
pub fn sec_with_period_rational_prec_round_valid(
    x: &Rational,
    u: u64,
    prec: u64,
    rm: RoundingMode,
) -> bool {
    rm != Exact || Float::sec_with_period_rational_prec_round_ref(x, u, prec, Floor).1 == Equal
}

// Whether `(x, u, rm)` is a valid input to `Float::sin_cos_with_period_round`: `Exact` is only
// allowed when both the sine and the cosine are exact.
pub fn sin_cos_with_period_round_valid(x: &Float, u: u64, rm: RoundingMode) -> bool {
    rm != Exact || {
        let (_, _, o_s, o_c) = x.sin_cos_with_period_round_ref(u, Floor);
        o_s == Equal && o_c == Equal
    }
}

// Whether `(x, u, prec, rm)` is a valid input to `Float::atan_with_period_prec_round`.
pub fn atan_with_period_prec_round_valid(x: &Float, u: u64, prec: u64, rm: RoundingMode) -> bool {
    rm != Exact || x.atan_with_period_prec_round_ref(u, prec, Floor).1 == Equal
}

// Whether `(x, u, rm)` is a valid input to `Float::atan_with_period_round`.
pub fn atan_with_period_round_valid(x: &Float, u: u64, rm: RoundingMode) -> bool {
    rm != Exact || x.atan_with_period_round_ref(u, Floor).1 == Equal
}

// Whether `(x, u, prec, rm)` is a valid input to `Float::asin_with_period_prec_round`.
pub fn asin_with_period_prec_round_valid(x: &Float, u: u64, prec: u64, rm: RoundingMode) -> bool {
    rm != Exact || x.asin_with_period_prec_round_ref(u, prec, Floor).1 == Equal
}

// Whether `(x, u, rm)` is a valid input to `Float::asin_with_period_round`.
pub fn asin_with_period_round_valid(x: &Float, u: u64, rm: RoundingMode) -> bool {
    rm != Exact || x.asin_with_period_round_ref(u, Floor).1 == Equal
}

// Whether `(x, u, prec, rm)` is a valid input to `Float.acos_with_period_prec_round`.
pub fn acos_with_period_prec_round_valid(x: &Float, u: u64, prec: u64, rm: RoundingMode) -> bool {
    rm != Exact || x.acos_with_period_prec_round_ref(u, prec, Floor).1 == Equal
}

// Whether `(x, u, rm)` is a valid input to `Float.acos_with_period_round`.
pub fn acos_with_period_round_valid(x: &Float, u: u64, rm: RoundingMode) -> bool {
    rm != Exact || x.acos_with_period_round_ref(u, Floor).1 == Equal
}

// Whether `(x, u, prec, rm)` is a valid input to `Float.asec_with_period_prec_round`.
pub fn asec_with_period_prec_round_valid(x: &Float, u: u64, prec: u64, rm: RoundingMode) -> bool {
    rm != Exact || x.asec_with_period_prec_round_ref(u, prec, Floor).1 == Equal
}

// Whether `(x, u, rm)` is a valid input to `Float.asec_with_period_round`.
pub fn asec_with_period_round_valid(x: &Float, u: u64, rm: RoundingMode) -> bool {
    rm != Exact || x.asec_with_period_round_ref(u, Floor).1 == Equal
}

// Whether `(x, u, rm)` is a valid input to `Float::cos_with_period_round`.
pub fn cos_with_period_round_valid(x: &Float, u: u64, rm: RoundingMode) -> bool {
    rm != Exact || x.cos_with_period_round_ref(u, Floor).1 == Equal
}

pub fn exhaustive_float_unsigned_unsigned_rounding_mode_quadruple_gen_var_15()
-> It<(Float, u64, u64, RoundingMode)> {
    reshape_3_1_to_4(Box::new(
        lex_pairs(
            exhaustive_triples(
                exhaustive_floats(),
                exhaustive_unsigneds(),
                exhaustive_positive_primitive_ints(),
            ),
            exhaustive_rounding_modes(),
        )
        .filter(|&((ref x, u, prec), rm)| cos_with_period_prec_round_valid(x, u, prec, rm)),
    ))
}

pub fn exhaustive_float_unsigned_unsigned_rounding_mode_quadruple_gen_var_17()
-> It<(Float, u64, u64, RoundingMode)> {
    reshape_3_1_to_4(Box::new(
        lex_pairs(
            exhaustive_triples(
                exhaustive_floats(),
                exhaustive_unsigneds(),
                exhaustive_positive_primitive_ints(),
            ),
            exhaustive_rounding_modes(),
        )
        .filter(|&((ref x, u, prec), rm)| sin_with_period_prec_round_valid(x, u, prec, rm)),
    ))
}

pub fn exhaustive_float_unsigned_unsigned_rounding_mode_quadruple_gen_var_19()
-> It<(Float, u64, u64, RoundingMode)> {
    reshape_3_1_to_4(Box::new(
        lex_pairs(
            exhaustive_triples(
                exhaustive_floats(),
                exhaustive_unsigneds(),
                exhaustive_positive_primitive_ints(),
            ),
            exhaustive_rounding_modes(),
        )
        .filter(|&((ref x, u, prec), rm)| atan_with_period_prec_round_valid(x, u, prec, rm)),
    ))
}

pub fn exhaustive_float_unsigned_unsigned_rounding_mode_quadruple_gen_var_21()
-> It<(Float, u64, u64, RoundingMode)> {
    reshape_3_1_to_4(Box::new(
        lex_pairs(
            exhaustive_triples(
                exhaustive_floats(),
                exhaustive_unsigneds(),
                exhaustive_positive_primitive_ints(),
            ),
            exhaustive_rounding_modes(),
        )
        .filter(|&((ref x, u, prec), rm)| asin_with_period_prec_round_valid(x, u, prec, rm)),
    ))
}

pub fn exhaustive_float_unsigned_unsigned_rounding_mode_quadruple_gen_var_23()
-> It<(Float, u64, u64, RoundingMode)> {
    reshape_3_1_to_4(Box::new(
        lex_pairs(
            exhaustive_triples(
                exhaustive_floats(),
                exhaustive_unsigneds(),
                exhaustive_positive_primitive_ints(),
            ),
            exhaustive_rounding_modes(),
        )
        .filter(|&((ref x, u, prec), rm)| acos_with_period_prec_round_valid(x, u, prec, rm)),
    ))
}

pub fn exhaustive_float_unsigned_unsigned_rounding_mode_quadruple_gen_var_25()
-> It<(Float, u64, u64, RoundingMode)> {
    reshape_3_1_to_4(Box::new(
        lex_pairs(
            exhaustive_triples(
                exhaustive_floats(),
                exhaustive_unsigneds(),
                exhaustive_positive_primitive_ints(),
            ),
            exhaustive_rounding_modes(),
        )
        .filter(|&((ref x, u, prec), rm)| asec_with_period_prec_round_valid(x, u, prec, rm)),
    ))
}

pub fn exhaustive_float_unsigned_unsigned_rounding_mode_quadruple_gen_var_16()
-> It<(Float, u64, u64, RoundingMode)> {
    reshape_3_1_to_4(Box::new(
        lex_pairs(
            exhaustive_triples(
                exhaustive_extreme_floats(),
                exhaustive_unsigneds(),
                exhaustive_positive_primitive_ints(),
            ),
            exhaustive_rounding_modes(),
        )
        .filter(|&((ref x, u, prec), rm)| cos_with_period_prec_round_valid(x, u, prec, rm)),
    ))
}

pub fn exhaustive_float_unsigned_unsigned_rounding_mode_quadruple_gen_var_18()
-> It<(Float, u64, u64, RoundingMode)> {
    reshape_3_1_to_4(Box::new(
        lex_pairs(
            exhaustive_triples(
                exhaustive_extreme_floats(),
                exhaustive_unsigneds(),
                exhaustive_positive_primitive_ints(),
            ),
            exhaustive_rounding_modes(),
        )
        .filter(|&((ref x, u, prec), rm)| sin_with_period_prec_round_valid(x, u, prec, rm)),
    ))
}

pub fn exhaustive_float_unsigned_unsigned_rounding_mode_quadruple_gen_var_20()
-> It<(Float, u64, u64, RoundingMode)> {
    reshape_3_1_to_4(Box::new(
        lex_pairs(
            exhaustive_triples(
                exhaustive_extreme_floats(),
                exhaustive_unsigneds(),
                exhaustive_positive_primitive_ints(),
            ),
            exhaustive_rounding_modes(),
        )
        .filter(|&((ref x, u, prec), rm)| atan_with_period_prec_round_valid(x, u, prec, rm)),
    ))
}

pub fn exhaustive_float_unsigned_unsigned_rounding_mode_quadruple_gen_var_22()
-> It<(Float, u64, u64, RoundingMode)> {
    reshape_3_1_to_4(Box::new(
        lex_pairs(
            exhaustive_triples(
                exhaustive_extreme_floats(),
                exhaustive_unsigneds(),
                exhaustive_positive_primitive_ints(),
            ),
            exhaustive_rounding_modes(),
        )
        .filter(|&((ref x, u, prec), rm)| asin_with_period_prec_round_valid(x, u, prec, rm)),
    ))
}

pub fn exhaustive_float_unsigned_unsigned_rounding_mode_quadruple_gen_var_24()
-> It<(Float, u64, u64, RoundingMode)> {
    reshape_3_1_to_4(Box::new(
        lex_pairs(
            exhaustive_triples(
                exhaustive_extreme_floats(),
                exhaustive_unsigneds(),
                exhaustive_positive_primitive_ints(),
            ),
            exhaustive_rounding_modes(),
        )
        .filter(|&((ref x, u, prec), rm)| acos_with_period_prec_round_valid(x, u, prec, rm)),
    ))
}

pub fn exhaustive_float_unsigned_unsigned_rounding_mode_quadruple_gen_var_26()
-> It<(Float, u64, u64, RoundingMode)> {
    reshape_3_1_to_4(Box::new(
        lex_pairs(
            exhaustive_triples(
                exhaustive_extreme_floats(),
                exhaustive_unsigneds(),
                exhaustive_positive_primitive_ints(),
            ),
            exhaustive_rounding_modes(),
        )
        .filter(|&((ref x, u, prec), rm)| asec_with_period_prec_round_valid(x, u, prec, rm)),
    ))
}

pub fn exhaustive_float_unsigned_rounding_mode_triple_gen_var_38() -> It<(Float, u64, RoundingMode)>
{
    reshape_2_1_to_3(Box::new(
        lex_pairs(
            exhaustive_pairs_big_tiny(exhaustive_floats(), exhaustive_unsigneds()),
            exhaustive_rounding_modes(),
        )
        .filter(|&((ref x, u), rm)| cos_with_period_round_valid(x, u, rm)),
    ))
}

pub fn exhaustive_float_unsigned_rounding_mode_triple_gen_var_39() -> It<(Float, u64, RoundingMode)>
{
    reshape_2_1_to_3(Box::new(
        lex_pairs(
            exhaustive_pairs_big_tiny(exhaustive_floats(), exhaustive_unsigneds()),
            exhaustive_rounding_modes(),
        )
        .filter(|&((ref x, u), rm)| sin_with_period_round_valid(x, u, rm)),
    ))
}

pub fn exhaustive_float_unsigned_rounding_mode_triple_gen_var_40() -> It<(Float, u64, RoundingMode)>
{
    reshape_2_1_to_3(Box::new(
        lex_pairs(
            exhaustive_pairs_big_tiny(exhaustive_floats(), exhaustive_unsigneds()),
            exhaustive_rounding_modes(),
        )
        .filter(|&((ref x, u), rm)| atan_with_period_round_valid(x, u, rm)),
    ))
}

pub fn exhaustive_float_unsigned_rounding_mode_triple_gen_var_41() -> It<(Float, u64, RoundingMode)>
{
    reshape_2_1_to_3(Box::new(
        lex_pairs(
            exhaustive_pairs_big_tiny(exhaustive_floats(), exhaustive_unsigneds()),
            exhaustive_rounding_modes(),
        )
        .filter(|&((ref x, u), rm)| asin_with_period_round_valid(x, u, rm)),
    ))
}

pub fn exhaustive_float_unsigned_rounding_mode_triple_gen_var_44() -> It<(Float, u64, RoundingMode)>
{
    reshape_2_1_to_3(Box::new(
        lex_pairs(
            exhaustive_pairs_big_tiny(exhaustive_floats(), exhaustive_unsigneds()),
            exhaustive_rounding_modes(),
        )
        .filter(|&((ref x, u), rm)| acos_with_period_round_valid(x, u, rm)),
    ))
}

pub fn exhaustive_float_unsigned_rounding_mode_triple_gen_var_47() -> It<(Float, u64, RoundingMode)>
{
    reshape_2_1_to_3(Box::new(
        lex_pairs(
            exhaustive_pairs_big_tiny(exhaustive_floats(), exhaustive_unsigneds()),
            exhaustive_rounding_modes(),
        )
        .filter(|&((ref x, u), rm)| asec_with_period_round_valid(x, u, rm)),
    ))
}

pub fn exhaustive_float_signed_unsigned_rounding_mode_quadruple_gen_var_13()
-> It<(Float, i64, u64, RoundingMode)> {
    reshape_3_1_to_4(Box::new(
        lex_pairs(
            exhaustive_triples(
                exhaustive_floats(),
                exhaustive_signeds(),
                exhaustive_positive_primitive_ints(),
            ),
            exhaustive_rounding_modes(),
        )
        .filter(|&((ref x, n, prec), rm)| root_s_prec_round_valid(x, n, prec, rm)),
    ))
}

// As `..._var_13`, but the `Float` may have an extreme exponent.
pub fn exhaustive_float_signed_unsigned_rounding_mode_quadruple_gen_var_14()
-> It<(Float, i64, u64, RoundingMode)> {
    reshape_3_1_to_4(Box::new(
        lex_pairs(
            exhaustive_triples(
                exhaustive_extreme_floats(),
                exhaustive_signeds(),
                exhaustive_positive_primitive_ints(),
            ),
            exhaustive_rounding_modes(),
        )
        .filter(|&((ref x, n, prec), rm)| root_s_prec_round_valid(x, n, prec, rm)),
    ))
}

// Whether `(x, n, prec, rm)` is a valid input to `Float::compound_prec_round`: `Exact` is only
// allowed when the compound really is exact at the given precision.
pub fn compound_prec_round_valid(x: &Float, n: i64, prec: u64, rm: RoundingMode) -> bool {
    rm != Exact || x.compound_prec_round_ref(n, prec, Floor).1 == Equal
}

// All `(Float, i64, u64, RoundingMode)` that are valid inputs to `Float::compound_prec_round`.
pub fn exhaustive_float_signed_unsigned_rounding_mode_quadruple_gen_var_17()
-> It<(Float, i64, u64, RoundingMode)> {
    reshape_3_1_to_4(Box::new(
        lex_pairs(
            exhaustive_triples(
                exhaustive_floats(),
                exhaustive_signeds(),
                exhaustive_positive_primitive_ints(),
            ),
            exhaustive_rounding_modes(),
        )
        .filter(|&((ref x, n, prec), rm)| compound_prec_round_valid(x, n, prec, rm)),
    ))
}

// As `..._var_17`, but the `Float` may have an extreme exponent.
pub fn exhaustive_float_signed_unsigned_rounding_mode_quadruple_gen_var_18()
-> It<(Float, i64, u64, RoundingMode)> {
    reshape_3_1_to_4(Box::new(
        lex_pairs(
            exhaustive_triples(
                exhaustive_extreme_floats(),
                exhaustive_signeds(),
                exhaustive_positive_primitive_ints(),
            ),
            exhaustive_rounding_modes(),
        )
        .filter(|&((ref x, n, prec), rm)| compound_prec_round_valid(x, n, prec, rm)),
    ))
}

// All `(Rational, u64, u64, RoundingMode)` that are valid inputs to
// `Float::root_u_rational_prec_round`.
pub fn exhaustive_rational_unsigned_unsigned_rounding_mode_quadruple_gen_var_3()
-> It<(Rational, u64, u64, RoundingMode)> {
    reshape_3_1_to_4(Box::new(
        lex_pairs(
            exhaustive_triples_custom_output(
                exhaustive_rationals(),
                exhaustive_unsigneds(),
                exhaustive_positive_primitive_ints(),
                BitDistributorOutputType::normal(1),
                BitDistributorOutputType::tiny(),
                BitDistributorOutputType::tiny(),
            ),
            exhaustive_rounding_modes(),
        )
        .filter(|&((ref n, k, prec), rm)| root_u_rational_prec_round_valid(n, k, prec, rm)),
    ))
}

pub fn exhaustive_rational_unsigned_unsigned_rounding_mode_quadruple_gen_var_4()
-> It<(Rational, u64, u64, RoundingMode)> {
    reshape_3_1_to_4(Box::new(
        lex_pairs(
            exhaustive_triples_custom_output(
                exhaustive_rationals(),
                exhaustive_unsigneds(),
                exhaustive_positive_primitive_ints(),
                BitDistributorOutputType::normal(1),
                BitDistributorOutputType::tiny(),
                BitDistributorOutputType::tiny(),
            ),
            exhaustive_rounding_modes(),
        )
        .filter(|&((ref n, k, prec), rm)| {
            cos_with_period_rational_prec_round_valid(n, k, prec, rm)
        }),
    ))
}

pub fn exhaustive_rational_unsigned_unsigned_rounding_mode_quadruple_gen_var_5()
-> It<(Rational, u64, u64, RoundingMode)> {
    reshape_3_1_to_4(Box::new(
        lex_pairs(
            exhaustive_triples_custom_output(
                exhaustive_rationals(),
                exhaustive_unsigneds(),
                exhaustive_positive_primitive_ints(),
                BitDistributorOutputType::normal(1),
                BitDistributorOutputType::tiny(),
                BitDistributorOutputType::tiny(),
            ),
            exhaustive_rounding_modes(),
        )
        .filter(|&((ref n, k, prec), rm)| {
            sin_with_period_rational_prec_round_valid(n, k, prec, rm)
        }),
    ))
}

pub fn exhaustive_rational_unsigned_unsigned_rounding_mode_quadruple_gen_var_6()
-> It<(Rational, u64, u64, RoundingMode)> {
    reshape_3_1_to_4(Box::new(
        lex_pairs(
            exhaustive_triples_custom_output(
                exhaustive_rationals(),
                exhaustive_unsigneds(),
                exhaustive_positive_primitive_ints(),
                BitDistributorOutputType::normal(1),
                BitDistributorOutputType::tiny(),
                BitDistributorOutputType::tiny(),
            ),
            exhaustive_rounding_modes(),
        )
        .filter(|&((ref n, k, prec), rm)| {
            atan_with_period_rational_prec_round_valid(n, k, prec, rm)
        }),
    ))
}

pub fn exhaustive_rational_unsigned_unsigned_rounding_mode_quadruple_gen_var_7()
-> It<(Rational, u64, u64, RoundingMode)> {
    reshape_3_1_to_4(Box::new(
        lex_pairs(
            exhaustive_triples_custom_output(
                exhaustive_rationals(),
                exhaustive_unsigneds(),
                exhaustive_positive_primitive_ints(),
                BitDistributorOutputType::normal(1),
                BitDistributorOutputType::tiny(),
                BitDistributorOutputType::tiny(),
            ),
            exhaustive_rounding_modes(),
        )
        .filter(|&((ref n, k, prec), rm)| {
            asin_with_period_rational_prec_round_valid(n, k, prec, rm)
        }),
    ))
}

pub fn exhaustive_rational_unsigned_unsigned_rounding_mode_quadruple_gen_var_8()
-> It<(Rational, u64, u64, RoundingMode)> {
    reshape_3_1_to_4(Box::new(
        lex_pairs(
            exhaustive_triples_custom_output(
                exhaustive_rationals(),
                exhaustive_unsigneds(),
                exhaustive_positive_primitive_ints(),
                BitDistributorOutputType::normal(1),
                BitDistributorOutputType::tiny(),
                BitDistributorOutputType::tiny(),
            ),
            exhaustive_rounding_modes(),
        )
        .filter(|&((ref n, k, prec), rm)| {
            acos_with_period_rational_prec_round_valid(n, k, prec, rm)
        }),
    ))
}

pub fn exhaustive_rational_unsigned_unsigned_rounding_mode_quadruple_gen_var_9()
-> It<(Rational, u64, u64, RoundingMode)> {
    reshape_3_1_to_4(Box::new(
        lex_pairs(
            exhaustive_triples_custom_output(
                exhaustive_rationals(),
                exhaustive_unsigneds(),
                exhaustive_positive_primitive_ints(),
                BitDistributorOutputType::normal(1),
                BitDistributorOutputType::tiny(),
                BitDistributorOutputType::tiny(),
            ),
            exhaustive_rounding_modes(),
        )
        .filter(|&((ref n, k, prec), rm)| {
            asec_with_period_rational_prec_round_valid(n, k, prec, rm)
        }),
    ))
}

// All `(Rational, i64, u64, RoundingMode)` that are valid inputs to
// `Float::root_s_rational_prec_round`.
pub fn exhaustive_rational_signed_unsigned_rounding_mode_quadruple_gen_var_2()
-> It<(Rational, i64, u64, RoundingMode)> {
    reshape_3_1_to_4(Box::new(
        lex_pairs(
            exhaustive_triples_custom_output(
                exhaustive_rationals(),
                exhaustive_signeds(),
                exhaustive_positive_primitive_ints(),
                BitDistributorOutputType::normal(1),
                BitDistributorOutputType::tiny(),
                BitDistributorOutputType::tiny(),
            ),
            exhaustive_rounding_modes(),
        )
        .filter(|&((ref n, k, prec), rm)| root_s_rational_prec_round_valid(n, k, prec, rm)),
    ))
}

// -- (String, PrimitiveUnsigned, PrimitiveUnsigned, RoundingMode) --

// All valid `(String, base, prec, RoundingMode)` inputs for `strtofr`: base 0 or in 2..=62, a
// string the whole of which parses, a positive precision, and (since `strtofr` panics on `Exact`
// for values it cannot represent exactly) `Exact` only paired with exactly-representable values.
//
// The string parts are a flat tuple rather than nested pairs so that each gets an equal share of
// the bit distributor's output; nesting them starves the combo, which is what chooses the syntactic
// shape.
fn exhaustive_strtofr_quadruples(rug_compatible: bool) -> It<(String, u8, u64, RoundingMode)> {
    // A property test runs 10000 values, far too few to cross every base with every syntactic
    // shape, every digit string, and every exponent. So the base and the shape are enumerated
    // exhaustively over the values that behave differently, and put in the lex cycle so that a
    // single run covers all of them; the digits, exponent, and precision then vary underneath. The
    // random modes supply the breadth these curated lists leave out.
    //
    // The bases are the ones on either side of every boundary the parser tests: prefix detection
    // (0), the `p` marker (2 and 16), the `e` marker (10 and 11), the bare special spellings (16
    // and 17), and the switch to case-sensitive digits (36 and 62).
    const BASES: [u8; 7] = [0, 2, 10, 11, 16, 36, 62];
    const RUG_BASES: [u8; 5] = [2, 10, 11, 16, 36];
    let bases: &[u8] = if rug_compatible { &RUG_BASES } else { &BASES };
    // Every combination of kind (NaN, infinity, a number), exponent marker, prefix or spelling
    // variant, and sign. The point position and the leading whitespace are left at their first
    // choice, being the two fields that cannot change which branch the parser takes.
    let combos = (0..3u32).flat_map(|kind| {
        (0..6).flat_map(move |marker| {
            (0..4).flat_map(move |variant| {
                (0..3).map(move |sign| kind + (marker << 3) + 48 * variant + 960 * sign)
            })
        })
    });
    let base_combo_rms: Vec<(u8, u32, RoundingMode)> = bases
        .iter()
        .flat_map(|&base| {
            combos
                .clone()
                .flat_map(move |combo| exhaustive_rounding_modes().map(move |rm| (base, combo, rm)))
        })
        .collect();
    Box::new(
        lex_pairs(
            exhaustive_pairs_big_tiny(
                exhaustive_pairs(
                    exhaustive_vecs_min_length(
                        1,
                        primitive_int_increasing_inclusive_range::<u8>(0, 61),
                    ),
                    exhaustive_signeds::<i64>(),
                ),
                exhaustive_positive_primitive_ints::<u64>(),
            ),
            base_combo_rms.into_iter(),
        )
        .map(move |(((digits, exp), prec), (base, combo, rm))| {
            (
                strtofr_string_from_parts(base, combo, &digits, exp, rug_compatible),
                base,
                prec,
                rm,
            )
        }),
    )
}

pub fn exhaustive_string_unsigned_unsigned_rounding_mode_quadruple_gen_var_1()
-> It<(String, u8, u64, RoundingMode)> {
    Box::new(
        exhaustive_strtofr_quadruples(false)
            .filter(|(s, base, prec, rm)| valid_strtofr_quadruple(s, *base, *prec, *rm)),
    )
}

// All `(String, base, prec, RoundingMode)` inputs for `strtofr` that rug's `parse_radix` also
// accepts: base in 2..=36 (rug supports no others), no syntax rug rejects, and rounding mode not
// `Exact` (rug has no exact rounding mode).
pub fn exhaustive_string_unsigned_unsigned_rounding_mode_quadruple_gen_var_2()
-> It<(String, u8, u64, RoundingMode)> {
    Box::new(exhaustive_strtofr_quadruples(true).filter(|(_, _, _, rm)| *rm != Exact))
}

// All `(String, base, prec, RoundingMode)` where the string is an arbitrary sequence of the
// characters that appear in `strtofr` input, so that most of them are invalid. The base and
// rounding-mode restrictions are those of
// `exhaustive_string_unsigned_unsigned_rounding_mode_quadruple_gen_var_1`.
pub fn exhaustive_string_unsigned_unsigned_rounding_mode_quadruple_gen_var_3()
-> It<(String, u8, u64, RoundingMode)> {
    Box::new(
        lex_pairs(
            exhaustive_pairs_big_tiny(
                exhaustive_pairs(
                    exhaustive_strings_using_chars(STRTOFR_STRING_CHARS.chars()),
                    once(0).chain(primitive_int_increasing_inclusive_range(2, 62)),
                ),
                exhaustive_positive_primitive_ints::<u64>(),
            ),
            exhaustive_rounding_modes(),
        )
        .map(|(((s, base), prec), rm)| (s, base, prec, rm))
        .filter(|(s, base, prec, rm)| valid_strtofr_quadruple(s, *base, *prec, *rm)),
    )
}

// -- (String, FromSciStringOptions, PrimitiveUnsigned) --

// All valid `(String, FromSciStringOptions, prec)` inputs for
// `Float::from_sci_string_with_options_prec`: a string the whole of which parses, a positive
// precision, and (since `Exact` panics on a value it cannot represent) `Exact` only paired with
// exactly-representable values.
//
// As for `strtofr`, the base and the syntactic shape are enumerated over the values that behave
// differently and put in the lex cycle, so that a single property run covers all of them; the
// digits, exponent, and precision vary underneath.
pub fn exhaustive_string_from_sci_string_options_unsigned_triple_gen_var_1()
-> It<(String, FromSciStringOptions, u64)> {
    // A property test runs 10000 values, far too few to cross every base and rounding mode with
    // every syntactic shape, digit string, exponent, and precision. Under a bit distributor the
    // digits never leave their first value and every number comes out zero, so the dimensions are
    // curated and enumerated in lex order instead, which spends the budget predictably: the
    // innermost components are covered in full and the outermost get what is left. The random modes
    // supply the breadth these lists leave out.
    //
    // The bases sit on either side of the one boundary this grammar has: above base 14 the exponent
    // marker needs an explicit sign, to tell it from the digit `e`. That pair comes first because
    // the budget runs out partway through the list; the rest are here for their digit alphabets.
    const BASES: [u8; 5] = [14, 15, 2, 10, 36];
    // Every combination of kind (a NaN, an infinity, or a number), exponent marker, and sign, with
    // the point in the first two of its positions.
    let combos: Vec<u32> = (0..SCI_STRING_COMBO_COUNT)
        .filter(|combo| (combo / 27) % 5 < 2)
        .collect();
    // Digit strings that exercise the value: a single zero and a single one, a run, a string whose
    // leading and trailing digits are zero, and the largest digits of the base.
    let digit_sets: Vec<Vec<u8>> =
        vec![vec![0], vec![1], vec![1, 0], vec![0, 1, 0], vec![1, 2, 3, 4], vec![35, 35, 35]];
    let exps: [i64; 9] = [0, 1, -1, 5, -5, 1000, -1000, i64::MAX, i64::MIN];
    // Digits innermost, then the shape, then the base, then the exponent.
    let mut shapes: Vec<(i64, u8, u32, Vec<u8>)> = Vec::new();
    for exp in exps {
        for base in BASES {
            for &combo in &combos {
                for digits in &digit_sets {
                    shapes.push((exp, base, combo, digits.clone()));
                }
            }
        }
    }
    // The lex cycle repeats for every shape, so it holds only the two small dimensions.
    let rm_precs: Vec<(RoundingMode, u64)> = exhaustive_rounding_modes()
        .flat_map(|rm| [1u64, 10, 53].into_iter().map(move |prec| (rm, prec)))
        .collect();
    Box::new(
        lex_pairs(shapes.into_iter(), rm_precs.into_iter())
            .map(|((exp, base, combo, digits), (rm, prec))| {
                let mut options = FromSciStringOptions::default();
                options.set_base(base);
                options.set_rounding_mode(rm);
                (
                    sci_string_from_parts(base, combo, &digits, exp),
                    options,
                    prec,
                )
            })
            .filter(|(s, options, prec)| valid_float_from_sci_string_triple(s, *options, *prec)),
    )
}

// All `(String, FromSciStringOptions, prec)` where the string is an arbitrary sequence of the
// characters that appear in scientific notation, so that most of them are invalid; for exercising
// the parser's rejection paths.
pub fn exhaustive_string_from_sci_string_options_unsigned_triple_gen_var_2()
-> It<(String, FromSciStringOptions, u64)> {
    Box::new(
        exhaustive_pairs_big_tiny(
            base_gen::exhaustive_string_from_sci_string_options_pair_gen_var_1(),
            exhaustive_positive_primitive_ints::<u64>(),
        )
        .map(|((s, options), prec)| (s, options, prec))
        .filter(|(s, options, prec)| valid_float_from_sci_string_triple(s, *options, *prec)),
    )
}

pub fn exhaustive_float_unsigned_rounding_mode_triple_gen_var_48() -> It<(Float, u64, RoundingMode)>
{
    reshape_2_1_to_3(Box::new(
        lex_pairs(
            exhaustive_pairs_big_tiny(exhaustive_floats(), exhaustive_positive_primitive_ints()),
            exhaustive_rounding_modes(),
        )
        .filter(|&((ref x, p), rm)| acsc_prec_round_valid(x, p, rm)),
    ))
}

pub fn exhaustive_float_unsigned_rounding_mode_triple_gen_var_49() -> It<(Float, u64, RoundingMode)>
{
    reshape_2_1_to_3(Box::new(
        lex_pairs(
            exhaustive_pairs_big_tiny(
                exhaustive_extreme_floats(),
                exhaustive_positive_primitive_ints(),
            ),
            exhaustive_rounding_modes(),
        )
        .filter(|&((ref x, p), rm)| acsc_prec_round_valid(x, p, rm)),
    ))
}

pub fn exhaustive_float_rounding_mode_pair_gen_var_51() -> It<(Float, RoundingMode)> {
    Box::new(
        lex_pairs(exhaustive_floats(), exhaustive_rounding_modes())
            .filter(|(f, rm)| acsc_round_valid(f, *rm)),
    )
}

pub fn exhaustive_rational_unsigned_rounding_mode_triple_gen_var_13()
-> It<(Rational, u64, RoundingMode)> {
    reshape_2_1_to_3(Box::new(
        lex_pairs(
            exhaustive_pairs_big_tiny(exhaustive_rationals(), exhaustive_positive_primitive_ints()),
            exhaustive_rounding_modes(),
        )
        .filter(|&((ref n, prec), rm)| acsc_rational_prec_round_valid(n, prec, rm)),
    ))
}

pub fn exhaustive_float_unsigned_unsigned_rounding_mode_quadruple_gen_var_27()
-> It<(Float, u64, u64, RoundingMode)> {
    reshape_3_1_to_4(Box::new(
        lex_pairs(
            exhaustive_triples(
                exhaustive_floats(),
                exhaustive_unsigneds(),
                exhaustive_positive_primitive_ints(),
            ),
            exhaustive_rounding_modes(),
        )
        .filter(|&((ref x, u, prec), rm)| acsc_with_period_prec_round_valid(x, u, prec, rm)),
    ))
}

pub fn exhaustive_float_unsigned_unsigned_rounding_mode_quadruple_gen_var_28()
-> It<(Float, u64, u64, RoundingMode)> {
    reshape_3_1_to_4(Box::new(
        lex_pairs(
            exhaustive_triples(
                exhaustive_extreme_floats(),
                exhaustive_unsigneds(),
                exhaustive_positive_primitive_ints(),
            ),
            exhaustive_rounding_modes(),
        )
        .filter(|&((ref x, u, prec), rm)| acsc_with_period_prec_round_valid(x, u, prec, rm)),
    ))
}

pub fn exhaustive_float_unsigned_rounding_mode_triple_gen_var_50() -> It<(Float, u64, RoundingMode)>
{
    reshape_2_1_to_3(Box::new(
        lex_pairs(
            exhaustive_pairs_big_tiny(exhaustive_floats(), exhaustive_unsigneds()),
            exhaustive_rounding_modes(),
        )
        .filter(|&((ref x, u), rm)| acsc_with_period_round_valid(x, u, rm)),
    ))
}

pub fn exhaustive_rational_unsigned_unsigned_rounding_mode_quadruple_gen_var_10()
-> It<(Rational, u64, u64, RoundingMode)> {
    reshape_3_1_to_4(Box::new(
        lex_pairs(
            exhaustive_triples_custom_output(
                exhaustive_rationals(),
                exhaustive_unsigneds(),
                exhaustive_positive_primitive_ints(),
                BitDistributorOutputType::normal(1),
                BitDistributorOutputType::tiny(),
                BitDistributorOutputType::tiny(),
            ),
            exhaustive_rounding_modes(),
        )
        .filter(|&((ref n, k, prec), rm)| {
            acsc_with_period_rational_prec_round_valid(n, k, prec, rm)
        }),
    ))
}

pub fn exhaustive_float_unsigned_rounding_mode_triple_gen_var_51() -> It<(Float, u64, RoundingMode)>
{
    reshape_2_1_to_3(Box::new(
        lex_pairs(
            exhaustive_pairs_big_tiny(exhaustive_floats(), exhaustive_positive_primitive_ints()),
            exhaustive_rounding_modes(),
        )
        .filter(|&((ref x, p), rm)| acot_prec_round_valid(x, p, rm)),
    ))
}

pub fn exhaustive_float_unsigned_rounding_mode_triple_gen_var_52() -> It<(Float, u64, RoundingMode)>
{
    reshape_2_1_to_3(Box::new(
        lex_pairs(
            exhaustive_pairs_big_tiny(
                exhaustive_extreme_floats(),
                exhaustive_positive_primitive_ints(),
            ),
            exhaustive_rounding_modes(),
        )
        .filter(|&((ref x, p), rm)| acot_prec_round_valid(x, p, rm)),
    ))
}

pub fn exhaustive_float_rounding_mode_pair_gen_var_52() -> It<(Float, RoundingMode)> {
    Box::new(
        lex_pairs(exhaustive_floats(), exhaustive_rounding_modes())
            .filter(|(f, rm)| acot_round_valid(f, *rm)),
    )
}

pub fn exhaustive_rational_unsigned_rounding_mode_triple_gen_var_14()
-> It<(Rational, u64, RoundingMode)> {
    reshape_2_1_to_3(Box::new(
        lex_pairs(
            exhaustive_pairs_big_tiny(exhaustive_rationals(), exhaustive_positive_primitive_ints()),
            exhaustive_rounding_modes(),
        )
        .filter(|&((ref n, prec), rm)| acot_rational_prec_round_valid(n, prec, rm)),
    ))
}

pub fn exhaustive_rational_unsigned_rounding_mode_triple_gen_var_16()
-> It<(Rational, u64, RoundingMode)> {
    reshape_2_1_to_3(Box::new(
        lex_pairs(
            exhaustive_pairs_big_tiny(exhaustive_rationals(), exhaustive_positive_primitive_ints()),
            exhaustive_rounding_modes(),
        )
        .filter(|&((ref n, prec), rm)| atanh_rational_prec_round_valid(n, prec, rm)),
    ))
}

pub fn exhaustive_rational_unsigned_rounding_mode_triple_gen_var_15()
-> It<(Rational, u64, RoundingMode)> {
    reshape_2_1_to_3(Box::new(
        lex_pairs(
            exhaustive_pairs_big_tiny(
                exhaustive_non_negative_rationals().map(|r| r + Rational::ONE),
                exhaustive_positive_primitive_ints(),
            ),
            exhaustive_rounding_modes(),
        )
        .filter(|&((ref n, prec), rm)| acosh_rational_prec_round_valid(n, prec, rm)),
    ))
}

pub fn exhaustive_rational_unsigned_rounding_mode_triple_gen_var_18()
-> It<(Rational, u64, RoundingMode)> {
    reshape_2_1_to_3(Box::new(
        lex_pairs(
            exhaustive_pairs_big_tiny(
                exhaustive_rationals().map(|r| {
                    if r >= 0u32 {
                        r + Rational::ONE
                    } else {
                        r - Rational::ONE
                    }
                }),
                exhaustive_positive_primitive_ints(),
            ),
            exhaustive_rounding_modes(),
        )
        .filter(|&((ref n, prec), rm)| acoth_rational_prec_round_valid(n, prec, rm)),
    ))
}

// All `(Rational, u64, RoundingMode)` that are valid inputs to
// `BigExponentFloat::exp_rational_prec_round`.
pub fn exhaustive_rational_unsigned_rounding_mode_triple_gen_var_19()
-> It<(Rational, u64, RoundingMode)> {
    reshape_2_1_to_3(Box::new(
        lex_pairs(
            exhaustive_pairs_big_tiny(exhaustive_rationals(), exhaustive_positive_primitive_ints()),
            exhaustive_rounding_modes(),
        )
        .filter(|&((ref n, prec), rm)| {
            big_exponent_float_exp_rational_prec_round_valid(n, prec, rm)
        }),
    ))
}

// All `(Rational, u64, RoundingMode)` that are valid inputs to
// `BigExponentFloat::exp_x_minus_1_rational_prec_round`.
pub fn exhaustive_rational_unsigned_rounding_mode_triple_gen_var_20()
-> It<(Rational, u64, RoundingMode)> {
    reshape_2_1_to_3(Box::new(
        lex_pairs(
            exhaustive_pairs_big_tiny(exhaustive_rationals(), exhaustive_positive_primitive_ints()),
            exhaustive_rounding_modes(),
        )
        .filter(|&((ref n, prec), rm)| {
            big_exponent_float_exp_x_minus_1_rational_prec_round_valid(n, prec, rm)
        }),
    ))
}

// All `(Rational, u64, RoundingMode)` that are valid inputs to
// `BigExponentFloat::power_of_2_rational_prec_round`.
pub fn exhaustive_rational_unsigned_rounding_mode_triple_gen_var_21()
-> It<(Rational, u64, RoundingMode)> {
    reshape_2_1_to_3(Box::new(
        lex_pairs(
            exhaustive_pairs_big_tiny(exhaustive_rationals(), exhaustive_positive_primitive_ints()),
            exhaustive_rounding_modes(),
        )
        .filter(|&((ref n, prec), rm)| {
            big_exponent_float_power_of_2_rational_prec_round_valid(n, prec, rm)
        }),
    ))
}

// All `(Rational, u64, RoundingMode)` that are valid inputs to
// `BigExponentFloat::power_of_2_x_minus_1_rational_prec_round`.
pub fn exhaustive_rational_unsigned_rounding_mode_triple_gen_var_22()
-> It<(Rational, u64, RoundingMode)> {
    reshape_2_1_to_3(Box::new(
        lex_pairs(
            exhaustive_pairs_big_tiny(exhaustive_rationals(), exhaustive_positive_primitive_ints()),
            exhaustive_rounding_modes(),
        )
        .filter(|&((ref n, prec), rm)| {
            big_exponent_float_power_of_2_x_minus_1_rational_prec_round_valid(n, prec, rm)
        }),
    ))
}

// All `(Rational, u64, RoundingMode)` that are valid inputs to
// `BigExponentFloat::power_of_10_rational_prec_round`.
pub fn exhaustive_rational_unsigned_rounding_mode_triple_gen_var_23()
-> It<(Rational, u64, RoundingMode)> {
    reshape_2_1_to_3(Box::new(
        lex_pairs(
            exhaustive_pairs_big_tiny(exhaustive_rationals(), exhaustive_positive_primitive_ints()),
            exhaustive_rounding_modes(),
        )
        .filter(|&((ref n, prec), rm)| {
            big_exponent_float_power_of_10_rational_prec_round_valid(n, prec, rm)
        }),
    ))
}

// All `(Rational, u64, RoundingMode)` that are valid inputs to
// `BigExponentFloat::power_of_10_x_minus_1_rational_prec_round`.
pub fn exhaustive_rational_unsigned_rounding_mode_triple_gen_var_24()
-> It<(Rational, u64, RoundingMode)> {
    reshape_2_1_to_3(Box::new(
        lex_pairs(
            exhaustive_pairs_big_tiny(exhaustive_rationals(), exhaustive_positive_primitive_ints()),
            exhaustive_rounding_modes(),
        )
        .filter(|&((ref n, prec), rm)| {
            big_exponent_float_power_of_10_x_minus_1_rational_prec_round_valid(n, prec, rm)
        }),
    ))
}

pub fn exhaustive_rational_unsigned_rounding_mode_triple_gen_var_17()
-> It<(Rational, u64, RoundingMode)> {
    reshape_2_1_to_3(Box::new(
        lex_pairs(
            exhaustive_pairs_big_tiny(
                exhaustive_non_negative_rationals().map(|r| (r + Rational::ONE).reciprocal()),
                exhaustive_positive_primitive_ints(),
            ),
            exhaustive_rounding_modes(),
        )
        .filter(|&((ref n, prec), rm)| asech_rational_prec_round_valid(n, prec, rm)),
    ))
}

pub fn exhaustive_float_unsigned_unsigned_rounding_mode_quadruple_gen_var_29()
-> It<(Float, u64, u64, RoundingMode)> {
    reshape_3_1_to_4(Box::new(
        lex_pairs(
            exhaustive_triples(
                exhaustive_floats(),
                exhaustive_unsigneds(),
                exhaustive_positive_primitive_ints(),
            ),
            exhaustive_rounding_modes(),
        )
        .filter(|&((ref x, u, prec), rm)| acot_with_period_prec_round_valid(x, u, prec, rm)),
    ))
}

pub fn exhaustive_float_unsigned_unsigned_rounding_mode_quadruple_gen_var_30()
-> It<(Float, u64, u64, RoundingMode)> {
    reshape_3_1_to_4(Box::new(
        lex_pairs(
            exhaustive_triples(
                exhaustive_extreme_floats(),
                exhaustive_unsigneds(),
                exhaustive_positive_primitive_ints(),
            ),
            exhaustive_rounding_modes(),
        )
        .filter(|&((ref x, u, prec), rm)| acot_with_period_prec_round_valid(x, u, prec, rm)),
    ))
}

pub fn exhaustive_float_unsigned_rounding_mode_triple_gen_var_53() -> It<(Float, u64, RoundingMode)>
{
    reshape_2_1_to_3(Box::new(
        lex_pairs(
            exhaustive_pairs_big_tiny(exhaustive_floats(), exhaustive_unsigneds()),
            exhaustive_rounding_modes(),
        )
        .filter(|&((ref x, u), rm)| acot_with_period_round_valid(x, u, rm)),
    ))
}

pub fn exhaustive_rational_unsigned_unsigned_rounding_mode_quadruple_gen_var_11()
-> It<(Rational, u64, u64, RoundingMode)> {
    reshape_3_1_to_4(Box::new(
        lex_pairs(
            exhaustive_triples_custom_output(
                exhaustive_rationals(),
                exhaustive_unsigneds(),
                exhaustive_positive_primitive_ints(),
                BitDistributorOutputType::normal(1),
                BitDistributorOutputType::tiny(),
                BitDistributorOutputType::tiny(),
            ),
            exhaustive_rounding_modes(),
        )
        .filter(|&((ref n, k, prec), rm)| {
            acot_with_period_rational_prec_round_valid(n, k, prec, rm)
        }),
    ))
}

// -- (Float, RoundingMode, u64, RoundingMode) and the round_to_integer inputs --

pub(crate) fn round_to_integer_then_prec_round_valid(
    x: &Float,
    irm: RoundingMode,
    prec: u64,
    rm: RoundingMode,
) -> bool {
    irm != Exact
        && (rm != Exact || x.round_to_integer_then_prec_round_ref(irm, prec, Floor).1 == Equal)
}

pub fn exhaustive_float_unsigned_rounding_mode_triple_gen_var_56() -> It<(Float, u64, RoundingMode)>
{
    Box::new(
        exhaustive_float_unsigned_rounding_mode_triple_gen_var_1()
            .filter(|(_, _, rm)| *rm != Exact),
    )
}

pub fn exhaustive_float_rounding_mode_pair_gen_var_53() -> It<(Float, RoundingMode)> {
    Box::new(exhaustive_float_rounding_mode_pair_gen().filter(|(_, rm)| *rm != Exact))
}

pub fn exhaustive_float_rounding_mode_unsigned_rounding_mode_quadruple_gen_var_1()
-> It<(Float, RoundingMode, u64, RoundingMode)> {
    Box::new(
        lex_pairs(
            exhaustive_float_unsigned_rounding_mode_triple_gen_var_1(),
            exhaustive_rounding_modes(),
        )
        .filter(|((x, p, rm), irm)| round_to_integer_then_prec_round_valid(x, *irm, *p, *rm))
        .map(|((x, p, rm), irm)| (x, irm, p, rm)),
    )
}

// -- (Float, Rational, u64, RoundingMode) and (Float, Rational, RoundingMode) for agm --

pub fn agm_float_rational_prec_round_valid(
    x: &Float,
    y: &Rational,
    prec: u64,
    rm: RoundingMode,
) -> bool {
    rm != Exact
        || !x.is_normal()
        || *x < 0u32
        || *y <= 0u32
        || x == y && Float::from_float_prec_round_ref(x, prec, Floor).1 == Equal
}

pub fn exhaustive_float_rational_unsigned_rounding_mode_quadruple_gen_var_25()
-> It<(Float, Rational, u64, RoundingMode)> {
    Box::new(
        reshape_3_1_to_4(Box::new(lex_pairs(
            exhaustive_triples_custom_output(
                exhaustive_floats(),
                exhaustive_rationals(),
                exhaustive_positive_primitive_ints(),
                BitDistributorOutputType::normal(1),
                BitDistributorOutputType::normal(1),
                BitDistributorOutputType::tiny(),
            ),
            exhaustive_rounding_modes(),
        )))
        .filter(|(x, y, prec, rm)| agm_float_rational_prec_round_valid(x, y, *prec, *rm)),
    )
}

pub fn hypot_float_rational_prec_round_valid(
    x: &Float,
    y: &Rational,
    prec: u64,
    rm: RoundingMode,
) -> bool {
    rm != Exact || x.hypot_float_rational_prec_round_ref_ref(y, prec, Floor).1 == Equal
}

pub fn hypot_rational_prec_round_valid(
    x: &Rational,
    y: &Rational,
    prec: u64,
    rm: RoundingMode,
) -> bool {
    rm != Exact || Float::hypot_rational_prec_round_ref_ref(x, y, prec, Floor).1 == Equal
}

pub fn big_exponent_float_hypot_big_exponent_float_rational_prec_round_valid(
    x: &BigExponentFloat,
    y: &Rational,
    prec: u64,
    rm: RoundingMode,
) -> bool {
    rm != Exact
        || x.hypot_big_exponent_float_rational_prec_round_ref_ref(y, prec, Floor)
            .1
            == Equal
}

pub fn exhaustive_float_rational_unsigned_rounding_mode_quadruple_gen_var_27()
-> It<(Float, Rational, u64, RoundingMode)> {
    Box::new(
        reshape_3_1_to_4(Box::new(lex_pairs(
            exhaustive_triples_custom_output(
                exhaustive_floats(),
                exhaustive_rationals(),
                exhaustive_positive_primitive_ints(),
                BitDistributorOutputType::normal(1),
                BitDistributorOutputType::normal(1),
                BitDistributorOutputType::tiny(),
            ),
            exhaustive_rounding_modes(),
        )))
        .filter(|(x, y, prec, rm)| hypot_float_rational_prec_round_valid(x, y, *prec, *rm)),
    )
}

pub fn exhaustive_float_rational_unsigned_rounding_mode_quadruple_gen_var_26()
-> It<(Float, Rational, u64, RoundingMode)> {
    Box::new(
        reshape_3_1_to_4(Box::new(lex_pairs(
            exhaustive_triples_custom_output(
                exhaustive_extreme_floats(),
                exhaustive_rationals(),
                exhaustive_positive_primitive_ints(),
                BitDistributorOutputType::normal(1),
                BitDistributorOutputType::normal(1),
                BitDistributorOutputType::tiny(),
            ),
            exhaustive_rounding_modes(),
        )))
        .filter(|(x, y, prec, rm)| agm_float_rational_prec_round_valid(x, y, *prec, *rm)),
    )
}

pub fn exhaustive_float_rational_unsigned_rounding_mode_quadruple_gen_var_28()
-> It<(Float, Rational, u64, RoundingMode)> {
    Box::new(
        reshape_3_1_to_4(Box::new(lex_pairs(
            exhaustive_triples_custom_output(
                exhaustive_extreme_floats(),
                exhaustive_rationals(),
                exhaustive_positive_primitive_ints(),
                BitDistributorOutputType::normal(1),
                BitDistributorOutputType::normal(1),
                BitDistributorOutputType::tiny(),
            ),
            exhaustive_rounding_modes(),
        )))
        .filter(|(x, y, prec, rm)| hypot_float_rational_prec_round_valid(x, y, *prec, *rm)),
    )
}

pub fn exhaustive_float_rational_rounding_mode_triple_gen_var_24()
-> It<(Float, Rational, RoundingMode)> {
    Box::new(
        reshape_2_1_to_3(Box::new(lex_pairs(
            exhaustive_pairs(exhaustive_floats(), exhaustive_rationals()),
            exhaustive_rounding_modes(),
        )))
        .filter(|(x, y, rm)| agm_float_rational_prec_round_valid(x, y, x.significant_bits(), *rm)),
    )
}

pub fn exhaustive_float_rational_rounding_mode_triple_gen_var_25()
-> It<(Float, Rational, RoundingMode)> {
    Box::new(
        reshape_2_1_to_3(Box::new(lex_pairs(
            exhaustive_pairs(exhaustive_floats(), exhaustive_rationals()),
            exhaustive_rounding_modes(),
        )))
        .filter(|(x, y, rm)| {
            hypot_float_rational_prec_round_valid(x, y, x.significant_bits(), *rm)
        }),
    )
}

// -- BigExponentFloat fused operations, sums, products, and dot products --

// Pairs of equal-length vectors of `BigExponentFloat`s.
pub fn exhaustive_big_exponent_float_vec_pairs()
-> It<(Vec<BigExponentFloat>, Vec<BigExponentFloat>)> {
    Box::new(
        exhaustive_vecs(exhaustive_pairs_from_single(
            exhaustive_big_exponent_floats(),
        ))
        .map(|ps| ps.into_iter().unzip::<_, _, Vec<_>, Vec<_>>()),
    )
}

// Like `add_prec_round_valid`, for x + yz.
pub fn big_exponent_float_add_mul_prec_round_valid(
    x: &BigExponentFloat,
    y: &BigExponentFloat,
    z: &BigExponentFloat,
    p: u64,
    rm: RoundingMode,
) -> bool {
    rm != Exact || add_mul_prec_round_generic(x, y, z, false, p, Floor).1 == Equal
}

// Like `add_prec_round_valid`, for x - yz.
pub fn big_exponent_float_sub_mul_prec_round_valid(
    x: &BigExponentFloat,
    y: &BigExponentFloat,
    z: &BigExponentFloat,
    p: u64,
    rm: RoundingMode,
) -> bool {
    rm != Exact || add_mul_prec_round_generic(x, y, z, true, p, Floor).1 == Equal
}

// Like `add_prec_round_valid`, for xy + zw.
pub fn big_exponent_float_mul_add_mul_prec_round_valid(
    x: &BigExponentFloat,
    y: &BigExponentFloat,
    z: &BigExponentFloat,
    w: &BigExponentFloat,
    p: u64,
    rm: RoundingMode,
) -> bool {
    rm != Exact || mul_add_mul_prec_round_generic(x, y, z, w, false, p, Floor).1 == Equal
}

// Like `add_prec_round_valid`, for xy - zw.
pub fn big_exponent_float_mul_sub_mul_prec_round_valid(
    x: &BigExponentFloat,
    y: &BigExponentFloat,
    z: &BigExponentFloat,
    w: &BigExponentFloat,
    p: u64,
    rm: RoundingMode,
) -> bool {
    rm != Exact || mul_add_mul_prec_round_generic(x, y, z, w, true, p, Floor).1 == Equal
}

// Like `add_prec_round_valid`, for the sum of a slice.
pub fn big_exponent_float_sum_prec_round_valid(
    xs: &[BigExponentFloat],
    p: u64,
    rm: RoundingMode,
) -> bool {
    rm != Exact || BigExponentFloat::sum_prec_round(xs, p, Floor).1 == Equal
}

// Like `add_prec_round_valid`, for the product of a slice.
pub fn big_exponent_float_product_prec_round_valid(
    xs: &[BigExponentFloat],
    p: u64,
    rm: RoundingMode,
) -> bool {
    rm != Exact || BigExponentFloat::product_prec_round(xs, p, Floor).1 == Equal
}

// Like `add_prec_round_valid`, for the dot product of two slices.
pub fn big_exponent_float_dot_prec_round_valid(
    xs: &[BigExponentFloat],
    ys: &[BigExponentFloat],
    p: u64,
    rm: RoundingMode,
) -> bool {
    rm != Exact || BigExponentFloat::dot_prec_round(xs, ys, p, Floor).1 == Equal
}

// The unsigned is positive, and the rounding mode is `Exact` only if the result of `add_mul` is
// representable.
#[cfg_attr(dylint_lib = "malachite_lints", expect(long_lines))]
pub fn exhaustive_big_exponent_float_big_exponent_float_big_exponent_float_unsigned_rounding_mode_quintuple_gen_var_1()
-> It<(
    BigExponentFloat,
    BigExponentFloat,
    BigExponentFloat,
    u64,
    RoundingMode,
)> {
    Box::new(
        reshape_4_1_to_5(Box::new(lex_pairs(
            exhaustive_quadruples_xxxy_custom_output(
                exhaustive_big_exponent_floats(),
                exhaustive_positive_primitive_ints::<u64>(),
                BitDistributorOutputType::normal(1),
                BitDistributorOutputType::normal(1),
                BitDistributorOutputType::normal(1),
                BitDistributorOutputType::tiny(),
            ),
            exhaustive_rounding_modes(),
        )))
        .filter(|(x, y, z, p, rm)| big_exponent_float_add_mul_prec_round_valid(x, y, z, *p, *rm)),
    )
}

// The unsigned is positive, and the rounding mode is `Exact` only if the result of `sub_mul` is
// representable.
#[cfg_attr(dylint_lib = "malachite_lints", expect(long_lines))]
pub fn exhaustive_big_exponent_float_big_exponent_float_big_exponent_float_unsigned_rounding_mode_quintuple_gen_var_2()
-> It<(
    BigExponentFloat,
    BigExponentFloat,
    BigExponentFloat,
    u64,
    RoundingMode,
)> {
    Box::new(
        reshape_4_1_to_5(Box::new(lex_pairs(
            exhaustive_quadruples_xxxy_custom_output(
                exhaustive_big_exponent_floats(),
                exhaustive_positive_primitive_ints::<u64>(),
                BitDistributorOutputType::normal(1),
                BitDistributorOutputType::normal(1),
                BitDistributorOutputType::normal(1),
                BitDistributorOutputType::tiny(),
            ),
            exhaustive_rounding_modes(),
        )))
        .filter(|(x, y, z, p, rm)| big_exponent_float_sub_mul_prec_round_valid(x, y, z, *p, *rm)),
    )
}

// The unsigned is positive.
#[cfg_attr(dylint_lib = "malachite_lints", expect(long_lines))]
pub fn exhaustive_big_exponent_float_big_exponent_float_big_exponent_float_unsigned_quadruple_gen_var_1()
-> It<(BigExponentFloat, BigExponentFloat, BigExponentFloat, u64)> {
    Box::new(exhaustive_quadruples_xxxy_custom_output(
        exhaustive_big_exponent_floats(),
        exhaustive_positive_primitive_ints::<u64>(),
        BitDistributorOutputType::normal(1),
        BitDistributorOutputType::normal(1),
        BitDistributorOutputType::normal(1),
        BitDistributorOutputType::tiny(),
    ))
}

// The unsigned is positive, and the rounding mode is `Exact` only if the result of `mul_add_mul` is
// representable.
#[cfg_attr(dylint_lib = "malachite_lints", expect(long_lines))]
pub fn exhaustive_big_exponent_float_big_exponent_float_big_exponent_float_big_exponent_float_unsigned_rounding_mode_sextuple_gen_var_1()
-> It<(
    BigExponentFloat,
    BigExponentFloat,
    BigExponentFloat,
    BigExponentFloat,
    u64,
    RoundingMode,
)> {
    Box::new(
        reshape_5_1_to_6(Box::new(lex_pairs(
            exhaustive_quintuples_xxxxy_custom_output(
                exhaustive_big_exponent_floats(),
                exhaustive_positive_primitive_ints::<u64>(),
                BitDistributorOutputType::normal(1),
                BitDistributorOutputType::normal(1),
                BitDistributorOutputType::normal(1),
                BitDistributorOutputType::normal(1),
                BitDistributorOutputType::tiny(),
            ),
            exhaustive_rounding_modes(),
        )))
        .filter(|(x, y, z, w, p, rm)| {
            big_exponent_float_mul_add_mul_prec_round_valid(x, y, z, w, *p, *rm)
        }),
    )
}

// The unsigned is positive, and the rounding mode is `Exact` only if the result of `mul_sub_mul` is
// representable.
#[cfg_attr(dylint_lib = "malachite_lints", expect(long_lines))]
pub fn exhaustive_big_exponent_float_big_exponent_float_big_exponent_float_big_exponent_float_unsigned_rounding_mode_sextuple_gen_var_2()
-> It<(
    BigExponentFloat,
    BigExponentFloat,
    BigExponentFloat,
    BigExponentFloat,
    u64,
    RoundingMode,
)> {
    Box::new(
        reshape_5_1_to_6(Box::new(lex_pairs(
            exhaustive_quintuples_xxxxy_custom_output(
                exhaustive_big_exponent_floats(),
                exhaustive_positive_primitive_ints::<u64>(),
                BitDistributorOutputType::normal(1),
                BitDistributorOutputType::normal(1),
                BitDistributorOutputType::normal(1),
                BitDistributorOutputType::normal(1),
                BitDistributorOutputType::tiny(),
            ),
            exhaustive_rounding_modes(),
        )))
        .filter(|(x, y, z, w, p, rm)| {
            big_exponent_float_mul_sub_mul_prec_round_valid(x, y, z, w, *p, *rm)
        }),
    )
}

// The unsigned is positive.
#[cfg_attr(dylint_lib = "malachite_lints", expect(long_lines))]
pub fn exhaustive_big_exponent_float_big_exponent_float_big_exponent_float_big_exponent_float_unsigned_quintuple_gen_var_1()
-> It<(
    BigExponentFloat,
    BigExponentFloat,
    BigExponentFloat,
    BigExponentFloat,
    u64,
)> {
    Box::new(exhaustive_quintuples_xxxxy_custom_output(
        exhaustive_big_exponent_floats(),
        exhaustive_positive_primitive_ints::<u64>(),
        BitDistributorOutputType::normal(1),
        BitDistributorOutputType::normal(1),
        BitDistributorOutputType::normal(1),
        BitDistributorOutputType::normal(1),
        BitDistributorOutputType::tiny(),
    ))
}

// The vector may be empty, the unsigned is positive, and the rounding mode is `Exact` only if the
// sum is representable.
pub fn exhaustive_big_exponent_float_vec_unsigned_rounding_mode_triple_gen_var_1()
-> It<(Vec<BigExponentFloat>, u64, RoundingMode)> {
    Box::new(
        reshape_2_1_to_3(Box::new(lex_pairs(
            exhaustive_pairs(
                exhaustive_vecs(exhaustive_big_exponent_floats()),
                exhaustive_positive_primitive_ints::<u64>(),
            ),
            exhaustive_rounding_modes(),
        )))
        .filter(|(xs, p, rm)| big_exponent_float_sum_prec_round_valid(xs, *p, *rm)),
    )
}

// The vector may be empty, the unsigned is positive, and the rounding mode is `Exact` only if the
// product is representable.
pub fn exhaustive_big_exponent_float_vec_unsigned_rounding_mode_triple_gen_var_2()
-> It<(Vec<BigExponentFloat>, u64, RoundingMode)> {
    Box::new(
        reshape_2_1_to_3(Box::new(lex_pairs(
            exhaustive_pairs(
                exhaustive_vecs(exhaustive_big_exponent_floats()),
                exhaustive_positive_primitive_ints::<u64>(),
            ),
            exhaustive_rounding_modes(),
        )))
        .filter(|(xs, p, rm)| big_exponent_float_product_prec_round_valid(xs, *p, *rm)),
    )
}

// The unsigned is positive.
pub fn exhaustive_big_exponent_float_vec_unsigned_pair_gen_var_1()
-> It<(Vec<BigExponentFloat>, u64)> {
    Box::new(exhaustive_pairs(
        exhaustive_vecs(exhaustive_big_exponent_floats()),
        exhaustive_positive_primitive_ints::<u64>(),
    ))
}

// The vectors have equal lengths, the unsigned is positive, and the rounding mode is `Exact` only
// if the dot product is representable.
pub fn exhaustive_big_exponent_float_vec_pair_unsigned_rounding_mode_quadruple_gen_var_1() -> It<(
    Vec<BigExponentFloat>,
    Vec<BigExponentFloat>,
    u64,
    RoundingMode,
)> {
    Box::new(
        lex_pairs(
            exhaustive_pairs(
                exhaustive_big_exponent_float_vec_pairs(),
                exhaustive_positive_primitive_ints::<u64>(),
            ),
            exhaustive_rounding_modes(),
        )
        .map(|(((xs, ys), p), rm)| (xs, ys, p, rm))
        .filter(|(xs, ys, p, rm)| big_exponent_float_dot_prec_round_valid(xs, ys, *p, *rm)),
    )
}

// The vectors have equal lengths, and the unsigned is positive.
pub fn exhaustive_big_exponent_float_vec_pair_unsigned_triple_gen_var_1()
-> It<(Vec<BigExponentFloat>, Vec<BigExponentFloat>, u64)> {
    Box::new(
        exhaustive_pairs(
            exhaustive_big_exponent_float_vec_pairs(),
            exhaustive_positive_primitive_ints::<u64>(),
        )
        .map(|((xs, ys), p)| (xs, ys, p)),
    )
}

// All exponents are small, so exact sums of the values are small.
pub fn exhaustive_big_exponent_float_triple_gen_var_1()
-> It<(BigExponentFloat, BigExponentFloat, BigExponentFloat)> {
    Box::new(
        exhaustive_triples_from_single(exhaustive_big_exponent_floats()).filter(|(x, y, z)| {
            [x, y, z]
                .iter()
                .all(|v| big_exponent_float_exponent_is_small(v))
        }),
    )
}

// All exponents are small, so exact sums of the values are small.
pub fn exhaustive_big_exponent_float_quadruple_gen_var_1() -> It<(
    BigExponentFloat,
    BigExponentFloat,
    BigExponentFloat,
    BigExponentFloat,
)> {
    Box::new(
        exhaustive_quadruples_from_single(exhaustive_big_exponent_floats()).filter(
            |(x, y, z, w)| {
                [x, y, z, w]
                    .iter()
                    .all(|v| big_exponent_float_exponent_is_small(v))
            },
        ),
    )
}

// All exponents are small, so exact sums of the values are small.
pub fn exhaustive_big_exponent_float_vec_gen_var_1() -> It<Vec<BigExponentFloat>> {
    Box::new(
        exhaustive_vecs(exhaustive_big_exponent_floats())
            .filter(|xs| xs.iter().all(big_exponent_float_exponent_is_small)),
    )
}

// The vectors have equal lengths, and all exponents are small, so exact sums of products of the
// values are small.
pub fn exhaustive_big_exponent_float_vec_pair_gen_var_1()
-> It<(Vec<BigExponentFloat>, Vec<BigExponentFloat>)> {
    Box::new(
        exhaustive_big_exponent_float_vec_pairs().filter(|(xs, ys)| {
            xs.iter()
                .chain(ys)
                .all(big_exponent_float_exponent_is_small)
        }),
    )
}

// -- (BigExponentFloat, ToSciOptions) --

// Whether `x` can be formatted using `options` with a string of manageable length: at most 10000
// digits, and, for `Scale` or `Complete` sizing, which write every digit down to the point or to
// the end of the expansion, an exponent of at most 10000 in absolute value.
pub(crate) fn big_exponent_float_to_sci_options_valid(
    x: &BigExponentFloat,
    options: ToSciOptions,
) -> bool {
    const MAX_DIGITS: u64 = 10_000;
    if !big_exponent_float_to_sci_valid(x, options) {
        return false;
    }
    let exponent_small = match x.get_exponent() {
        Some(exponent) => *exponent.unsigned_abs_ref() <= MAX_DIGITS,
        None => true,
    };
    match options.get_size_options() {
        SciSizeOptions::Precision(precision) => precision <= MAX_DIGITS,
        SciSizeOptions::Scale(scale) => scale <= MAX_DIGITS && exponent_small,
        SciSizeOptions::Complete => exponent_small,
    }
}

pub fn exhaustive_big_exponent_float_to_sci_options_pair_gen()
-> It<(BigExponentFloat, ToSciOptions)> {
    Box::new(exhaustive_pairs(
        exhaustive_big_exponent_floats(),
        exhaustive_to_sci_options(),
    ))
}

pub fn exhaustive_big_exponent_float_to_sci_options_pair_gen_var_1()
-> It<(BigExponentFloat, ToSciOptions)> {
    Box::new(
        exhaustive_pairs(
            exhaustive_big_exponent_floats(),
            exhaustive_to_sci_options(),
        )
        .filter(|(x, options)| big_exponent_float_to_sci_options_valid(x, *options)),
    )
}

// -- (BigExponentFloat, BigExponentFloat, Rational, u64, RoundingMode) and (BigExponentFloat,
// BigExponentFloat, BigExponentFloat, Rational, u64, RoundingMode) --

// Whether `rm` may be used to round x + yz (or x - yz, if `negate`) to `p` bits: it is not `Exact`,
// or the result is representable.
pub fn big_exponent_float_add_mul_rational_prec_round_valid(
    x: &BigExponentFloat,
    y: &BigExponentFloat,
    z: &Rational,
    p: u64,
    rm: RoundingMode,
    negate: bool,
) -> bool {
    rm != Exact || add_mul_rational_prec_round_generic(x, y, z, negate, p, Floor).1 == Equal
}

// Whether `rm` may be used to round xy + zw (or xy - zw, if `negate`) to `p` bits: it is not
// `Exact`, or the result is representable.
pub fn big_exponent_float_mul_add_mul_rational_prec_round_valid(
    x: &BigExponentFloat,
    y: &BigExponentFloat,
    z: &BigExponentFloat,
    w: &Rational,
    p: u64,
    rm: RoundingMode,
    negate: bool,
) -> bool {
    rm != Exact || add_mul_rational_prec_round_generic(&(x * y), z, w, negate, p, Floor).1 == Equal
}

// The unsigned is positive, and the rounding mode is `Exact` only if the result of
// `add_mul_rational` is representable.
#[cfg_attr(dylint_lib = "malachite_lints", expect(long_lines))]
pub fn exhaustive_big_exponent_float_big_exponent_float_rational_unsigned_rounding_mode_quintuple_gen_var_1()
-> It<(
    BigExponentFloat,
    BigExponentFloat,
    Rational,
    u64,
    RoundingMode,
)> {
    Box::new(
        reshape_4_1_to_5(Box::new(lex_pairs(
            exhaustive_quadruples_xxyz_custom_output(
                exhaustive_big_exponent_floats(),
                exhaustive_rationals(),
                exhaustive_positive_primitive_ints::<u64>(),
                BitDistributorOutputType::normal(1),
                BitDistributorOutputType::normal(1),
                BitDistributorOutputType::normal(1),
                BitDistributorOutputType::tiny(),
            ),
            exhaustive_rounding_modes(),
        )))
        .filter(|(x, y, z, p, rm)| {
            big_exponent_float_add_mul_rational_prec_round_valid(x, y, z, *p, *rm, false)
        }),
    )
}

// The unsigned is positive, and the rounding mode is `Exact` only if the result of
// `sub_mul_rational` is representable.
#[cfg_attr(dylint_lib = "malachite_lints", expect(long_lines))]
pub fn exhaustive_big_exponent_float_big_exponent_float_rational_unsigned_rounding_mode_quintuple_gen_var_2()
-> It<(
    BigExponentFloat,
    BigExponentFloat,
    Rational,
    u64,
    RoundingMode,
)> {
    Box::new(
        reshape_4_1_to_5(Box::new(lex_pairs(
            exhaustive_quadruples_xxyz_custom_output(
                exhaustive_big_exponent_floats(),
                exhaustive_rationals(),
                exhaustive_positive_primitive_ints::<u64>(),
                BitDistributorOutputType::normal(1),
                BitDistributorOutputType::normal(1),
                BitDistributorOutputType::normal(1),
                BitDistributorOutputType::tiny(),
            ),
            exhaustive_rounding_modes(),
        )))
        .filter(|(x, y, z, p, rm)| {
            big_exponent_float_add_mul_rational_prec_round_valid(x, y, z, *p, *rm, true)
        }),
    )
}

// The unsigned is positive, and the rounding mode is `Exact` only if the result of
// `mul_add_mul_rational` is representable.
#[cfg_attr(dylint_lib = "malachite_lints", expect(long_lines))]
pub fn exhaustive_big_exponent_float_big_exponent_float_big_exponent_float_rational_unsigned_rounding_mode_sextuple_gen_var_1()
-> It<(
    BigExponentFloat,
    BigExponentFloat,
    BigExponentFloat,
    Rational,
    u64,
    RoundingMode,
)> {
    Box::new(
        reshape_5_1_to_6(Box::new(lex_pairs(
            exhaustive_quintuples_xxxyz_custom_output(
                exhaustive_big_exponent_floats(),
                exhaustive_rationals(),
                exhaustive_positive_primitive_ints::<u64>(),
                BitDistributorOutputType::normal(1),
                BitDistributorOutputType::normal(1),
                BitDistributorOutputType::normal(1),
                BitDistributorOutputType::normal(1),
                BitDistributorOutputType::tiny(),
            ),
            exhaustive_rounding_modes(),
        )))
        .filter(|(x, y, z, w, p, rm)| {
            big_exponent_float_mul_add_mul_rational_prec_round_valid(x, y, z, w, *p, *rm, false)
        }),
    )
}

// The unsigned is positive, and the rounding mode is `Exact` only if the result of
// `mul_sub_mul_rational` is representable.
#[cfg_attr(dylint_lib = "malachite_lints", expect(long_lines))]
pub fn exhaustive_big_exponent_float_big_exponent_float_big_exponent_float_rational_unsigned_rounding_mode_sextuple_gen_var_2()
-> It<(
    BigExponentFloat,
    BigExponentFloat,
    BigExponentFloat,
    Rational,
    u64,
    RoundingMode,
)> {
    Box::new(
        reshape_5_1_to_6(Box::new(lex_pairs(
            exhaustive_quintuples_xxxyz_custom_output(
                exhaustive_big_exponent_floats(),
                exhaustive_rationals(),
                exhaustive_positive_primitive_ints::<u64>(),
                BitDistributorOutputType::normal(1),
                BitDistributorOutputType::normal(1),
                BitDistributorOutputType::normal(1),
                BitDistributorOutputType::normal(1),
                BitDistributorOutputType::tiny(),
            ),
            exhaustive_rounding_modes(),
        )))
        .filter(|(x, y, z, w, p, rm)| {
            big_exponent_float_mul_add_mul_rational_prec_round_valid(x, y, z, w, *p, *rm, true)
        }),
    )
}

// -- general powers --

// Whether a power's exponent has an exponent of at most 2^12 in absolute value: an exponent y with
// a large exponent e makes x^y cost about e bits of working precision (unless |x| is 1 or a power
// of 2), so the power generators leave such exponents out.
pub fn big_exponent_float_pow_exponent_is_moderate(y: &BigExponentFloat) -> bool {
    y.get_exponent()
        .is_none_or(|e| e.unsigned_abs_ref() <= &Natural::from(1u32 << 12))
}

// Whether x^y (or `powr(x, y)`, if `powr`) may be rounded to `p` bits with `rm`: y is moderate, and
// `rm` is not `Exact` or the power is representable.
pub fn big_exponent_float_general_pow_prec_round_valid(
    x: &BigExponentFloat,
    y: &BigExponentFloat,
    p: u64,
    rm: RoundingMode,
    powr: bool,
) -> bool {
    big_exponent_float_pow_exponent_is_moderate(y)
        && (rm != Exact || pow_prec_round_generic(x, y, powr, p, Floor).1 == Equal)
}

// Whether x^y, for a `Rational` y, may be rounded to `p` bits with `rm`.
pub fn big_exponent_float_pow_rational_prec_round_valid(
    x: &BigExponentFloat,
    y: &Rational,
    p: u64,
    rm: RoundingMode,
) -> bool {
    rm != Exact || pow_rational_prec_round_generic(x, y, p, Floor).1 == Equal
}

// Whether x^y, for a `Rational` x, may be rounded to `p` bits with `rm`: y is moderate, and `rm` is
// not `Exact` or the power is representable.
pub fn big_exponent_float_rational_pow_prec_round_valid(
    x: &Rational,
    y: &BigExponentFloat,
    p: u64,
    rm: RoundingMode,
) -> bool {
    big_exponent_float_pow_exponent_is_moderate(y)
        && (rm != Exact || rational_pow_prec_round_generic(x, y, p, Floor).1 == Equal)
}

// The unsigned is positive, the `BigExponentFloat` exponent is moderate (see
// `big_exponent_float_pow_exponent_is_moderate`), and the rounding mode is `Exact` only if x^y is
// representable.
pub fn exhaustive_big_exponent_float_big_exponent_float_unsigned_rounding_mode_quadruple_gen_var_18()
-> It<(BigExponentFloat, BigExponentFloat, u64, RoundingMode)> {
    Box::new(
        lex_pairs(
            exhaustive_pairs_big_tiny(
                exhaustive_pairs_from_single(exhaustive_big_exponent_floats()),
                exhaustive_positive_primitive_ints(),
            ),
            exhaustive_rounding_modes(),
        )
        .map(|(((x, y), p), rm)| (x, y, p, rm))
        .filter(|(x, y, p, rm)| {
            big_exponent_float_general_pow_prec_round_valid(x, y, *p, *rm, false)
        }),
    )
}

// The unsigned is positive, the `BigExponentFloat` exponent is moderate (see
// `big_exponent_float_pow_exponent_is_moderate`), and the rounding mode is `Exact` only if `powr(x,
// y)` is representable.
pub fn exhaustive_big_exponent_float_big_exponent_float_unsigned_rounding_mode_quadruple_gen_var_19()
-> It<(BigExponentFloat, BigExponentFloat, u64, RoundingMode)> {
    Box::new(
        lex_pairs(
            exhaustive_pairs_big_tiny(
                exhaustive_pairs_from_single(exhaustive_big_exponent_floats()),
                exhaustive_positive_primitive_ints(),
            ),
            exhaustive_rounding_modes(),
        )
        .map(|(((x, y), p), rm)| (x, y, p, rm))
        .filter(|(x, y, p, rm)| {
            big_exponent_float_general_pow_prec_round_valid(x, y, *p, *rm, true)
        }),
    )
}

// The unsigned is positive, the `BigExponentFloat` exponent is moderate (see
// `big_exponent_float_pow_exponent_is_moderate`), and the rounding mode is `Exact` only if x^y is
// representable.
pub fn exhaustive_big_exponent_float_rational_unsigned_rounding_mode_quadruple_gen_var_21()
-> It<(BigExponentFloat, Rational, u64, RoundingMode)> {
    Box::new(
        lex_pairs(
            exhaustive_pairs_big_tiny(
                exhaustive_pairs(exhaustive_big_exponent_floats(), exhaustive_rationals()),
                exhaustive_positive_primitive_ints(),
            ),
            exhaustive_rounding_modes(),
        )
        .map(|(((x, y), p), rm)| (x, y, p, rm))
        .filter(|(x, y, p, rm)| big_exponent_float_pow_rational_prec_round_valid(x, y, *p, *rm)),
    )
}

// The unsigned is positive, the `BigExponentFloat` exponent is moderate (see
// `big_exponent_float_pow_exponent_is_moderate`), and the rounding mode is `Exact` only if y^x
// (with the `Rational` as the base) is representable.
pub fn exhaustive_big_exponent_float_rational_unsigned_rounding_mode_quadruple_gen_var_22()
-> It<(BigExponentFloat, Rational, u64, RoundingMode)> {
    Box::new(
        lex_pairs(
            exhaustive_pairs_big_tiny(
                exhaustive_pairs(exhaustive_big_exponent_floats(), exhaustive_rationals()),
                exhaustive_positive_primitive_ints(),
            ),
            exhaustive_rounding_modes(),
        )
        .map(|(((x, y), p), rm)| (x, y, p, rm))
        .filter(|(x, y, p, rm)| big_exponent_float_rational_pow_prec_round_valid(y, x, *p, *rm)),
    )
}

pub fn compound_rational_prec_round_valid(
    x: &Rational,
    n: i64,
    prec: u64,
    rm: RoundingMode,
) -> bool {
    rm != Exact || Float::compound_rational_prec_round_ref(x, n, prec, Floor).1 == Equal
}

pub fn big_exponent_float_compound_rational_prec_round_valid(
    x: &Rational,
    n: i64,
    prec: u64,
    rm: RoundingMode,
) -> bool {
    rm != Exact || BigExponentFloat::compound_rational_prec_round_ref(x, n, prec, Floor).1 == Equal
}

pub fn exhaustive_rational_signed_unsigned_rounding_mode_quadruple_gen_var_3()
-> It<(Rational, i64, u64, RoundingMode)> {
    reshape_3_1_to_4(Box::new(
        lex_pairs(
            exhaustive_triples(
                exhaustive_rationals(),
                exhaustive_signeds(),
                exhaustive_positive_primitive_ints(),
            ),
            exhaustive_rounding_modes(),
        )
        .filter(|&((ref x, n, prec), rm)| compound_rational_prec_round_valid(x, n, prec, rm)),
    ))
}

pub fn exhaustive_rational_signed_unsigned_rounding_mode_quadruple_gen_var_4()
-> It<(Rational, i64, u64, RoundingMode)> {
    reshape_3_1_to_4(Box::new(
        lex_pairs(
            exhaustive_triples(
                exhaustive_rationals(),
                exhaustive_signeds(),
                exhaustive_positive_primitive_ints(),
            ),
            exhaustive_rounding_modes(),
        )
        .filter(|&((ref x, n, prec), rm)| {
            big_exponent_float_compound_rational_prec_round_valid(x, n, prec, rm)
        }),
    ))
}

// -- ComplexFloat and ComplexBigExponentFloat --

pub fn exhaustive_complex_float_gen() -> It<ComplexFloat> {
    Box::new(exhaustive_complex_floats())
}

pub fn exhaustive_complex_float_gen_var_1() -> It<ComplexFloat> {
    Box::new(exhaustive_floats().map(ComplexFloat::from))
}

pub fn exhaustive_complex_float_gen_var_2() -> It<ComplexFloat> {
    Box::new(exhaustive_floats().map(ComplexFloat::imaginary_from))
}

pub fn exhaustive_complex_float_gen_var_3() -> It<ComplexFloat> {
    Box::new(exhaustive_complex_floats().filter(|z| z.real.is_finite() && z.imaginary.is_finite()))
}

pub fn exhaustive_complex_float_pair_gen() -> It<(ComplexFloat, ComplexFloat)> {
    Box::new(exhaustive_pairs_from_single(exhaustive_complex_floats()))
}

pub fn exhaustive_complex_float_triple_gen() -> It<(ComplexFloat, ComplexFloat, ComplexFloat)> {
    Box::new(exhaustive_triples_from_single(exhaustive_complex_floats()))
}

pub fn exhaustive_complex_float_unsigned_pair_gen_var_1() -> It<(ComplexFloat, u8)> {
    Box::new(exhaustive_pairs(
        exhaustive_complex_floats(),
        primitive_int_increasing_inclusive_range(2, 36),
    ))
}

pub fn exhaustive_complex_float_natural_pair_gen() -> It<(ComplexFloat, Natural)> {
    Box::new(exhaustive_pairs(
        exhaustive_complex_floats(),
        exhaustive_naturals(),
    ))
}

pub fn exhaustive_complex_float_integer_pair_gen() -> It<(ComplexFloat, Integer)> {
    Box::new(exhaustive_pairs(
        exhaustive_complex_floats(),
        exhaustive_integers(),
    ))
}

pub fn exhaustive_complex_float_rational_pair_gen() -> It<(ComplexFloat, Rational)> {
    Box::new(exhaustive_pairs(
        exhaustive_complex_floats(),
        exhaustive_rationals(),
    ))
}

pub fn exhaustive_complex_float_gaussian_integer_pair_gen() -> It<(ComplexFloat, GaussianInteger)> {
    Box::new(exhaustive_pairs(
        exhaustive_complex_floats(),
        exhaustive_gaussian_integers(),
    ))
}

pub fn exhaustive_complex_float_gaussian_rational_pair_gen() -> It<(ComplexFloat, GaussianRational)>
{
    Box::new(exhaustive_pairs(
        exhaustive_complex_floats(),
        exhaustive_gaussian_rationals(),
    ))
}

pub fn exhaustive_complex_float_unsigned_pair_gen<T: PrimitiveUnsigned>() -> It<(ComplexFloat, T)> {
    Box::new(exhaustive_pairs(
        exhaustive_complex_floats(),
        exhaustive_unsigneds(),
    ))
}

pub fn exhaustive_complex_float_unsigned_pair_gen_var_2<T: PrimitiveUnsigned>()
-> It<(ComplexFloat, T)> {
    Box::new(exhaustive_pairs_big_tiny(
        exhaustive_complex_floats(),
        exhaustive_unsigneds(),
    ))
}

pub fn exhaustive_complex_float_signed_pair_gen<T: PrimitiveSigned>() -> It<(ComplexFloat, T)> {
    Box::new(exhaustive_pairs(
        exhaustive_complex_floats(),
        exhaustive_signeds(),
    ))
}

pub fn exhaustive_complex_float_signed_pair_gen_var_1<T: PrimitiveSigned>() -> It<(ComplexFloat, T)>
{
    Box::new(exhaustive_pairs_big_tiny(
        exhaustive_complex_floats(),
        exhaustive_signeds(),
    ))
}

pub fn exhaustive_complex_float_primitive_float_pair_gen<T: PrimitiveFloat>()
-> It<(ComplexFloat, T)> {
    Box::new(exhaustive_pairs(
        exhaustive_complex_floats(),
        exhaustive_primitive_floats(),
    ))
}

pub fn exhaustive_complex_float_float_pair_gen() -> It<(ComplexFloat, Float)> {
    Box::new(exhaustive_pairs(
        exhaustive_complex_floats(),
        exhaustive_floats(),
    ))
}

#[cfg_attr(dylint_lib = "malachite_lints", expect(long_lines))]
pub fn exhaustive_complex_float_big_exponent_float_pair_gen() -> It<(ComplexFloat, BigExponentFloat)>
{
    Box::new(exhaustive_pairs(
        exhaustive_complex_floats(),
        exhaustive_big_exponent_floats(),
    ))
}

pub fn exhaustive_complex_big_exponent_float_gen() -> It<ComplexBigExponentFloat> {
    Box::new(exhaustive_complex_big_exponent_floats())
}

pub fn exhaustive_complex_big_exponent_float_gen_var_1() -> It<ComplexBigExponentFloat> {
    Box::new(exhaustive_big_exponent_floats().map(ComplexBigExponentFloat::from))
}

pub fn exhaustive_complex_big_exponent_float_gen_var_2() -> It<ComplexBigExponentFloat> {
    Box::new(exhaustive_big_exponent_floats().map(ComplexBigExponentFloat::imaginary_from))
}

pub fn exhaustive_complex_big_exponent_float_gen_var_3() -> It<ComplexBigExponentFloat> {
    Box::new(
        exhaustive_complex_big_exponent_floats()
            .filter(|z| z.real.is_finite() && z.imaginary.is_finite()),
    )
}

pub fn exhaustive_complex_big_exponent_float_gen_var_4() -> It<ComplexBigExponentFloat> {
    Box::new(exhaustive_complex_big_exponent_floats().filter(|z| {
        big_exponent_float_exponent_is_small(&z.real)
            && big_exponent_float_exponent_is_small(&z.imaginary)
    }))
}

pub fn exhaustive_complex_big_exponent_float_gen_var_5() -> It<ComplexBigExponentFloat> {
    Box::new(
        exhaustive_big_exponent_floats()
            .filter(big_exponent_float_exponent_is_small)
            .map(ComplexBigExponentFloat::from),
    )
}

pub fn exhaustive_complex_big_exponent_float_pair_gen()
-> It<(ComplexBigExponentFloat, ComplexBigExponentFloat)> {
    Box::new(exhaustive_pairs_from_single(
        exhaustive_complex_big_exponent_floats(),
    ))
}

pub fn exhaustive_complex_big_exponent_float_triple_gen() -> It<(
    ComplexBigExponentFloat,
    ComplexBigExponentFloat,
    ComplexBigExponentFloat,
)> {
    Box::new(exhaustive_triples_from_single(
        exhaustive_complex_big_exponent_floats(),
    ))
}

pub fn exhaustive_complex_big_exponent_float_unsigned_pair_gen_var_1()
-> It<(ComplexBigExponentFloat, u8)> {
    Box::new(exhaustive_pairs(
        exhaustive_complex_big_exponent_floats(),
        primitive_int_increasing_inclusive_range(2, 36),
    ))
}

pub fn exhaustive_complex_big_exponent_float_natural_pair_gen()
-> It<(ComplexBigExponentFloat, Natural)> {
    Box::new(exhaustive_pairs(
        exhaustive_complex_big_exponent_floats(),
        exhaustive_naturals(),
    ))
}

pub fn exhaustive_complex_big_exponent_float_integer_pair_gen()
-> It<(ComplexBigExponentFloat, Integer)> {
    Box::new(exhaustive_pairs(
        exhaustive_complex_big_exponent_floats(),
        exhaustive_integers(),
    ))
}

pub fn exhaustive_complex_big_exponent_float_rational_pair_gen()
-> It<(ComplexBigExponentFloat, Rational)> {
    Box::new(exhaustive_pairs(
        exhaustive_complex_big_exponent_floats(),
        exhaustive_rationals(),
    ))
}

pub fn exhaustive_complex_big_exponent_float_gaussian_integer_pair_gen()
-> It<(ComplexBigExponentFloat, GaussianInteger)> {
    Box::new(exhaustive_pairs(
        exhaustive_complex_big_exponent_floats(),
        exhaustive_gaussian_integers(),
    ))
}

pub fn exhaustive_complex_big_exponent_float_gaussian_rational_pair_gen()
-> It<(ComplexBigExponentFloat, GaussianRational)> {
    Box::new(exhaustive_pairs(
        exhaustive_complex_big_exponent_floats(),
        exhaustive_gaussian_rationals(),
    ))
}

pub fn exhaustive_complex_big_exponent_float_unsigned_pair_gen<T: PrimitiveUnsigned>()
-> It<(ComplexBigExponentFloat, T)> {
    Box::new(exhaustive_pairs(
        exhaustive_complex_big_exponent_floats(),
        exhaustive_unsigneds(),
    ))
}

pub fn exhaustive_complex_big_exponent_float_unsigned_pair_gen_var_2<T: PrimitiveUnsigned>()
-> It<(ComplexBigExponentFloat, T)> {
    Box::new(exhaustive_pairs_big_tiny(
        exhaustive_complex_big_exponent_floats(),
        exhaustive_unsigneds(),
    ))
}

pub fn exhaustive_complex_big_exponent_float_signed_pair_gen<T: PrimitiveSigned>()
-> It<(ComplexBigExponentFloat, T)> {
    Box::new(exhaustive_pairs(
        exhaustive_complex_big_exponent_floats(),
        exhaustive_signeds(),
    ))
}

pub fn exhaustive_complex_big_exponent_float_signed_pair_gen_var_1<T: PrimitiveSigned>()
-> It<(ComplexBigExponentFloat, T)> {
    Box::new(exhaustive_pairs_big_tiny(
        exhaustive_complex_big_exponent_floats(),
        exhaustive_signeds(),
    ))
}

pub fn exhaustive_complex_big_exponent_float_primitive_float_pair_gen<T: PrimitiveFloat>()
-> It<(ComplexBigExponentFloat, T)> {
    Box::new(exhaustive_pairs(
        exhaustive_complex_big_exponent_floats(),
        exhaustive_primitive_floats(),
    ))
}

#[cfg_attr(dylint_lib = "malachite_lints", expect(long_lines))]
pub fn exhaustive_complex_big_exponent_float_float_pair_gen() -> It<(ComplexBigExponentFloat, Float)>
{
    Box::new(exhaustive_pairs(
        exhaustive_complex_big_exponent_floats(),
        exhaustive_floats(),
    ))
}

pub fn exhaustive_complex_big_exponent_float_big_exponent_float_pair_gen()
-> It<(ComplexBigExponentFloat, BigExponentFloat)> {
    Box::new(exhaustive_pairs(
        exhaustive_complex_big_exponent_floats(),
        exhaustive_big_exponent_floats(),
    ))
}

pub fn exhaustive_complex_big_exponent_float_complex_float_pair_gen()
-> It<(ComplexBigExponentFloat, ComplexFloat)> {
    Box::new(exhaustive_pairs(
        exhaustive_complex_big_exponent_floats(),
        exhaustive_complex_floats(),
    ))
}

pub fn exhaustive_gaussian_integer_part_precs_gen() -> It<(GaussianInteger, u64, u64)> {
    Box::new(
        exhaustive_pairs(
            exhaustive_gaussian_integers(),
            exhaustive_pairs_from_single(exhaustive_positive_primitive_ints()),
        )
        .map(|(x, (prec_re, prec_im))| (x, prec_re, prec_im)),
    )
}

pub(crate) fn gaussian_integer_prec_round_valid(
    (x, prec_re, prec_im, rm_re, rm_im): &(GaussianInteger, u64, u64, RoundingMode, RoundingMode),
) -> bool {
    (*rm_re != Exact || Float::from_integer_prec_ref(&x.real, *prec_re).1 == Equal)
        && (*rm_im != Exact || Float::from_integer_prec_ref(&x.imaginary, *prec_im).1 == Equal)
}

pub fn exhaustive_gaussian_integer_part_precs_and_rms_gen()
-> It<(GaussianInteger, u64, u64, RoundingMode, RoundingMode)> {
    Box::new(
        exhaustive_pairs(
            exhaustive_pairs(
                exhaustive_gaussian_integers(),
                exhaustive_pairs_from_single(exhaustive_positive_primitive_ints()),
            ),
            exhaustive_pairs_from_single(exhaustive_rounding_modes()),
        )
        .map(|((x, (prec_re, prec_im)), (rm_re, rm_im))| (x, prec_re, prec_im, rm_re, rm_im))
        .filter(gaussian_integer_prec_round_valid),
    )
}

pub fn exhaustive_gaussian_rational_part_precs_gen() -> It<(GaussianRational, u64, u64)> {
    Box::new(
        exhaustive_pairs(
            exhaustive_gaussian_rationals(),
            exhaustive_pairs_from_single(exhaustive_positive_primitive_ints()),
        )
        .map(|(x, (prec_re, prec_im))| (x, prec_re, prec_im)),
    )
}

pub(crate) fn gaussian_rational_prec_round_valid(
    (x, prec_re, prec_im, rm_re, rm_im): &(GaussianRational, u64, u64, RoundingMode, RoundingMode),
) -> bool {
    (*rm_re != Exact || Float::from_rational_prec(x.real(), *prec_re).1 == Equal)
        && (*rm_im != Exact || Float::from_rational_prec(x.imaginary(), *prec_im).1 == Equal)
}

pub fn exhaustive_gaussian_rational_part_precs_and_rms_gen()
-> It<(GaussianRational, u64, u64, RoundingMode, RoundingMode)> {
    Box::new(
        exhaustive_pairs(
            exhaustive_pairs(
                exhaustive_gaussian_rationals(),
                exhaustive_pairs_from_single(exhaustive_positive_primitive_ints()),
            ),
            exhaustive_pairs_from_single(exhaustive_rounding_modes()),
        )
        .map(|((x, (prec_re, prec_im)), (rm_re, rm_im))| (x, prec_re, prec_im, rm_re, rm_im))
        .filter(gaussian_rational_prec_round_valid),
    )
}

pub fn exhaustive_complex_big_exponent_float_part_precs_gen()
-> It<(ComplexBigExponentFloat, u64, u64)> {
    Box::new(
        exhaustive_pairs(
            exhaustive_complex_big_exponent_floats(),
            exhaustive_pairs_from_single(exhaustive_positive_primitive_ints()),
        )
        .map(|(x, (prec_re, prec_im))| (x, prec_re, prec_im)),
    )
}

pub(crate) fn complex_big_exponent_float_prec_round_valid(
    (x, prec_re, prec_im, rm_re, rm_im): &(
        ComplexBigExponentFloat,
        u64,
        u64,
        RoundingMode,
        RoundingMode,
    ),
) -> bool {
    (*rm_re != Exact || Float::from_big_exponent_float_prec_ref(&x.real, *prec_re).1 == Equal)
        && (*rm_im != Exact
            || Float::from_big_exponent_float_prec_ref(&x.imaginary, *prec_im).1 == Equal)
}

pub fn exhaustive_complex_big_exponent_float_part_precs_and_rms_gen() -> It<(
    ComplexBigExponentFloat,
    u64,
    u64,
    RoundingMode,
    RoundingMode,
)> {
    Box::new(
        exhaustive_pairs(
            exhaustive_pairs(
                exhaustive_complex_big_exponent_floats(),
                exhaustive_pairs_from_single(exhaustive_positive_primitive_ints()),
            ),
            exhaustive_pairs_from_single(exhaustive_rounding_modes()),
        )
        .map(|((x, (prec_re, prec_im)), (rm_re, rm_im))| (x, prec_re, prec_im, rm_re, rm_im))
        .filter(complex_big_exponent_float_prec_round_valid),
    )
}

pub fn exhaustive_complex_float_pair_part_precs_gen() -> It<(ComplexFloat, ComplexFloat, u64, u64)>
{
    Box::new(
        exhaustive_pairs(
            exhaustive_pairs_from_single(exhaustive_complex_floats()),
            exhaustive_pairs_from_single(exhaustive_positive_primitive_ints()),
        )
        .map(|((x, y), (prec_re, prec_im))| (x, y, prec_re, prec_im)),
    )
}

pub(crate) fn complex_float_add_prec_round_valid(
    (x, y, prec_re, prec_im, rm_re, rm_im): &(
        ComplexFloat,
        ComplexFloat,
        u64,
        u64,
        RoundingMode,
        RoundingMode,
    ),
) -> bool {
    (*rm_re != Exact || x.real.add_prec_ref_ref(&y.real, *prec_re).1 == Equal)
        && (*rm_im != Exact || x.imaginary.add_prec_ref_ref(&y.imaginary, *prec_im).1 == Equal)
}

pub fn exhaustive_complex_float_pair_part_precs_and_rms_gen_var_1() -> It<(
    ComplexFloat,
    ComplexFloat,
    u64,
    u64,
    RoundingMode,
    RoundingMode,
)> {
    Box::new(
        exhaustive_pairs(
            exhaustive_pairs_from_single(exhaustive_complex_floats()),
            exhaustive_pairs(
                exhaustive_pairs_from_single(exhaustive_positive_primitive_ints()),
                exhaustive_pairs_from_single(exhaustive_rounding_modes()),
            ),
        )
        .map(|((x, y), ((prec_re, prec_im), (rm_re, rm_im)))| {
            (x, y, prec_re, prec_im, rm_re, rm_im)
        })
        .filter(complex_float_add_prec_round_valid),
    )
}

pub(crate) fn complex_float_add_round_valid(
    (x, y, rm_re, rm_im): &(ComplexFloat, ComplexFloat, RoundingMode, RoundingMode),
) -> bool {
    (*rm_re != Exact || x.real.add_round_ref_ref(&y.real, Nearest).1 == Equal)
        && (*rm_im != Exact || x.imaginary.add_round_ref_ref(&y.imaginary, Nearest).1 == Equal)
}

pub fn exhaustive_complex_float_pair_rms_gen_var_1()
-> It<(ComplexFloat, ComplexFloat, RoundingMode, RoundingMode)> {
    Box::new(
        exhaustive_pairs(
            exhaustive_pairs_from_single(exhaustive_complex_floats()),
            exhaustive_pairs_from_single(exhaustive_rounding_modes()),
        )
        .map(|((x, y), (rm_re, rm_im))| (x, y, rm_re, rm_im))
        .filter(complex_float_add_round_valid),
    )
}

pub(crate) fn complex_float_sub_prec_round_valid(
    (x, y, prec_re, prec_im, rm_re, rm_im): &(
        ComplexFloat,
        ComplexFloat,
        u64,
        u64,
        RoundingMode,
        RoundingMode,
    ),
) -> bool {
    (*rm_re != Exact || x.real.sub_prec_ref_ref(&y.real, *prec_re).1 == Equal)
        && (*rm_im != Exact || x.imaginary.sub_prec_ref_ref(&y.imaginary, *prec_im).1 == Equal)
}

pub fn exhaustive_complex_float_pair_part_precs_and_rms_gen_var_2() -> It<(
    ComplexFloat,
    ComplexFloat,
    u64,
    u64,
    RoundingMode,
    RoundingMode,
)> {
    Box::new(
        exhaustive_pairs(
            exhaustive_pairs_from_single(exhaustive_complex_floats()),
            exhaustive_pairs(
                exhaustive_pairs_from_single(exhaustive_positive_primitive_ints()),
                exhaustive_pairs_from_single(exhaustive_rounding_modes()),
            ),
        )
        .map(|((x, y), ((prec_re, prec_im), (rm_re, rm_im)))| {
            (x, y, prec_re, prec_im, rm_re, rm_im)
        })
        .filter(complex_float_sub_prec_round_valid),
    )
}

pub(crate) fn complex_float_sub_round_valid(
    (x, y, rm_re, rm_im): &(ComplexFloat, ComplexFloat, RoundingMode, RoundingMode),
) -> bool {
    (*rm_re != Exact || x.real.sub_round_ref_ref(&y.real, Nearest).1 == Equal)
        && (*rm_im != Exact || x.imaginary.sub_round_ref_ref(&y.imaginary, Nearest).1 == Equal)
}

pub fn exhaustive_complex_float_pair_rms_gen_var_2()
-> It<(ComplexFloat, ComplexFloat, RoundingMode, RoundingMode)> {
    Box::new(
        exhaustive_pairs(
            exhaustive_pairs_from_single(exhaustive_complex_floats()),
            exhaustive_pairs_from_single(exhaustive_rounding_modes()),
        )
        .map(|((x, y), (rm_re, rm_im))| (x, y, rm_re, rm_im))
        .filter(complex_float_sub_round_valid),
    )
}

pub fn exhaustive_complex_big_exponent_float_pair_part_precs_gen()
-> It<(ComplexBigExponentFloat, ComplexBigExponentFloat, u64, u64)> {
    Box::new(
        exhaustive_pairs(
            exhaustive_pairs_from_single(exhaustive_complex_big_exponent_floats()),
            exhaustive_pairs_from_single(exhaustive_positive_primitive_ints()),
        )
        .map(|((x, y), (prec_re, prec_im))| (x, y, prec_re, prec_im)),
    )
}

pub(crate) fn complex_big_exponent_float_add_prec_round_valid(
    (x, y, prec_re, prec_im, rm_re, rm_im): &(
        ComplexBigExponentFloat,
        ComplexBigExponentFloat,
        u64,
        u64,
        RoundingMode,
        RoundingMode,
    ),
) -> bool {
    (*rm_re != Exact || x.real.add_prec_ref_ref(&y.real, *prec_re).1 == Equal)
        && (*rm_im != Exact || x.imaginary.add_prec_ref_ref(&y.imaginary, *prec_im).1 == Equal)
}

pub fn exhaustive_complex_big_exponent_float_pair_part_precs_and_rms_gen_var_1() -> It<(
    ComplexBigExponentFloat,
    ComplexBigExponentFloat,
    u64,
    u64,
    RoundingMode,
    RoundingMode,
)> {
    Box::new(
        exhaustive_pairs(
            exhaustive_pairs_from_single(exhaustive_complex_big_exponent_floats()),
            exhaustive_pairs(
                exhaustive_pairs_from_single(exhaustive_positive_primitive_ints()),
                exhaustive_pairs_from_single(exhaustive_rounding_modes()),
            ),
        )
        .map(|((x, y), ((prec_re, prec_im), (rm_re, rm_im)))| {
            (x, y, prec_re, prec_im, rm_re, rm_im)
        })
        .filter(complex_big_exponent_float_add_prec_round_valid),
    )
}

pub(crate) fn complex_big_exponent_float_sub_prec_round_valid(
    (x, y, prec_re, prec_im, rm_re, rm_im): &(
        ComplexBigExponentFloat,
        ComplexBigExponentFloat,
        u64,
        u64,
        RoundingMode,
        RoundingMode,
    ),
) -> bool {
    (*rm_re != Exact || x.real.sub_prec_ref_ref(&y.real, *prec_re).1 == Equal)
        && (*rm_im != Exact || x.imaginary.sub_prec_ref_ref(&y.imaginary, *prec_im).1 == Equal)
}

pub fn exhaustive_complex_big_exponent_float_pair_part_precs_and_rms_gen_var_2() -> It<(
    ComplexBigExponentFloat,
    ComplexBigExponentFloat,
    u64,
    u64,
    RoundingMode,
    RoundingMode,
)> {
    Box::new(
        exhaustive_pairs(
            exhaustive_pairs_from_single(exhaustive_complex_big_exponent_floats()),
            exhaustive_pairs(
                exhaustive_pairs_from_single(exhaustive_positive_primitive_ints()),
                exhaustive_pairs_from_single(exhaustive_rounding_modes()),
            ),
        )
        .map(|((x, y), ((prec_re, prec_im), (rm_re, rm_im)))| {
            (x, y, prec_re, prec_im, rm_re, rm_im)
        })
        .filter(complex_big_exponent_float_sub_prec_round_valid),
    )
}

pub fn exhaustive_complex_big_exponent_float_pair_gen_var_1()
-> It<(ComplexBigExponentFloat, ComplexBigExponentFloat)> {
    Box::new(
        exhaustive_pairs_from_single(exhaustive_complex_big_exponent_floats()).filter(|(x, y)| {
            [x, y].iter().all(|z| {
                big_exponent_float_exponent_is_small(&z.real)
                    && big_exponent_float_exponent_is_small(&z.imaginary)
            })
        }),
    )
}

pub fn exhaustive_complex_float_unsigned_part_precs_gen<T: PrimitiveUnsigned>()
-> It<(ComplexFloat, T, u64, u64)> {
    Box::new(
        exhaustive_pairs(
            exhaustive_pairs_big_tiny(exhaustive_complex_floats(), exhaustive_unsigneds()),
            exhaustive_pairs_from_single(exhaustive_positive_primitive_ints()),
        )
        .map(|((x, i), (prec_re, prec_im))| (x, i, prec_re, prec_im)),
    )
}

pub(crate) fn complex_float_shl_prec_round_valid<T: PrimitiveInt>(
    (x, i, prec_re, prec_im, rm_re, rm_im): &(
        ComplexFloat,
        T,
        u64,
        u64,
        RoundingMode,
        RoundingMode,
    ),
) -> bool {
    (*rm_re != Exact || x.real.shl_prec_ref(*i, *prec_re).1 == Equal)
        && (*rm_im != Exact || x.imaginary.shl_prec_ref(*i, *prec_im).1 == Equal)
}

pub(crate) fn complex_float_shl_round_valid<T: PrimitiveInt>(
    (x, i, rm_re, rm_im): &(ComplexFloat, T, RoundingMode, RoundingMode),
) -> bool {
    let exact = |x: &Float| x.shl_prec_ref(*i, x.significant_bits()).1 == Equal;
    (*rm_re != Exact || exact(&x.real)) && (*rm_im != Exact || exact(&x.imaginary))
}

pub fn exhaustive_complex_float_unsigned_part_precs_and_rms_gen_var_1<T: PrimitiveUnsigned>()
-> It<(ComplexFloat, T, u64, u64, RoundingMode, RoundingMode)> {
    Box::new(
        exhaustive_pairs(
            exhaustive_pairs_big_tiny(exhaustive_complex_floats(), exhaustive_unsigneds()),
            exhaustive_pairs(
                exhaustive_pairs_from_single(exhaustive_positive_primitive_ints()),
                exhaustive_pairs_from_single(exhaustive_rounding_modes()),
            ),
        )
        .map(|((x, i), ((prec_re, prec_im), (rm_re, rm_im)))| {
            (x, i, prec_re, prec_im, rm_re, rm_im)
        })
        .filter(complex_float_shl_prec_round_valid),
    )
}

pub fn exhaustive_complex_float_unsigned_rms_gen_var_1<T: PrimitiveUnsigned>()
-> It<(ComplexFloat, T, RoundingMode, RoundingMode)> {
    Box::new(
        exhaustive_pairs(
            exhaustive_pairs_big_tiny(exhaustive_complex_floats(), exhaustive_unsigneds()),
            exhaustive_pairs_from_single(exhaustive_rounding_modes()),
        )
        .map(|((x, i), (rm_re, rm_im))| (x, i, rm_re, rm_im))
        .filter(complex_float_shl_round_valid),
    )
}

pub(crate) fn complex_float_shr_prec_round_valid<T: PrimitiveInt>(
    (x, i, prec_re, prec_im, rm_re, rm_im): &(
        ComplexFloat,
        T,
        u64,
        u64,
        RoundingMode,
        RoundingMode,
    ),
) -> bool {
    (*rm_re != Exact || x.real.shr_prec_ref(*i, *prec_re).1 == Equal)
        && (*rm_im != Exact || x.imaginary.shr_prec_ref(*i, *prec_im).1 == Equal)
}

pub(crate) fn complex_float_shr_round_valid<T: PrimitiveInt>(
    (x, i, rm_re, rm_im): &(ComplexFloat, T, RoundingMode, RoundingMode),
) -> bool {
    let exact = |x: &Float| x.shr_prec_ref(*i, x.significant_bits()).1 == Equal;
    (*rm_re != Exact || exact(&x.real)) && (*rm_im != Exact || exact(&x.imaginary))
}

pub fn exhaustive_complex_float_unsigned_part_precs_and_rms_gen_var_2<T: PrimitiveUnsigned>()
-> It<(ComplexFloat, T, u64, u64, RoundingMode, RoundingMode)> {
    Box::new(
        exhaustive_pairs(
            exhaustive_pairs_big_tiny(exhaustive_complex_floats(), exhaustive_unsigneds()),
            exhaustive_pairs(
                exhaustive_pairs_from_single(exhaustive_positive_primitive_ints()),
                exhaustive_pairs_from_single(exhaustive_rounding_modes()),
            ),
        )
        .map(|((x, i), ((prec_re, prec_im), (rm_re, rm_im)))| {
            (x, i, prec_re, prec_im, rm_re, rm_im)
        })
        .filter(complex_float_shr_prec_round_valid),
    )
}

pub fn exhaustive_complex_float_unsigned_rms_gen_var_2<T: PrimitiveUnsigned>()
-> It<(ComplexFloat, T, RoundingMode, RoundingMode)> {
    Box::new(
        exhaustive_pairs(
            exhaustive_pairs_big_tiny(exhaustive_complex_floats(), exhaustive_unsigneds()),
            exhaustive_pairs_from_single(exhaustive_rounding_modes()),
        )
        .map(|((x, i), (rm_re, rm_im))| (x, i, rm_re, rm_im))
        .filter(complex_float_shr_round_valid),
    )
}

pub fn exhaustive_complex_float_signed_part_precs_gen<T: PrimitiveSigned>()
-> It<(ComplexFloat, T, u64, u64)> {
    Box::new(
        exhaustive_pairs(
            exhaustive_pairs_big_tiny(exhaustive_complex_floats(), exhaustive_signeds()),
            exhaustive_pairs_from_single(exhaustive_positive_primitive_ints()),
        )
        .map(|((x, i), (prec_re, prec_im))| (x, i, prec_re, prec_im)),
    )
}

pub fn exhaustive_complex_float_signed_part_precs_and_rms_gen_var_1<T: PrimitiveSigned>()
-> It<(ComplexFloat, T, u64, u64, RoundingMode, RoundingMode)> {
    Box::new(
        exhaustive_pairs(
            exhaustive_pairs_big_tiny(exhaustive_complex_floats(), exhaustive_signeds()),
            exhaustive_pairs(
                exhaustive_pairs_from_single(exhaustive_positive_primitive_ints()),
                exhaustive_pairs_from_single(exhaustive_rounding_modes()),
            ),
        )
        .map(|((x, i), ((prec_re, prec_im), (rm_re, rm_im)))| {
            (x, i, prec_re, prec_im, rm_re, rm_im)
        })
        .filter(complex_float_shl_prec_round_valid),
    )
}

pub fn exhaustive_complex_float_signed_rms_gen_var_1<T: PrimitiveSigned>()
-> It<(ComplexFloat, T, RoundingMode, RoundingMode)> {
    Box::new(
        exhaustive_pairs(
            exhaustive_pairs_big_tiny(exhaustive_complex_floats(), exhaustive_signeds()),
            exhaustive_pairs_from_single(exhaustive_rounding_modes()),
        )
        .map(|((x, i), (rm_re, rm_im))| (x, i, rm_re, rm_im))
        .filter(complex_float_shl_round_valid),
    )
}

pub fn exhaustive_complex_float_signed_part_precs_and_rms_gen_var_2<T: PrimitiveSigned>()
-> It<(ComplexFloat, T, u64, u64, RoundingMode, RoundingMode)> {
    Box::new(
        exhaustive_pairs(
            exhaustive_pairs_big_tiny(exhaustive_complex_floats(), exhaustive_signeds()),
            exhaustive_pairs(
                exhaustive_pairs_from_single(exhaustive_positive_primitive_ints()),
                exhaustive_pairs_from_single(exhaustive_rounding_modes()),
            ),
        )
        .map(|((x, i), ((prec_re, prec_im), (rm_re, rm_im)))| {
            (x, i, prec_re, prec_im, rm_re, rm_im)
        })
        .filter(complex_float_shr_prec_round_valid),
    )
}

pub fn exhaustive_complex_float_signed_rms_gen_var_2<T: PrimitiveSigned>()
-> It<(ComplexFloat, T, RoundingMode, RoundingMode)> {
    Box::new(
        exhaustive_pairs(
            exhaustive_pairs_big_tiny(exhaustive_complex_floats(), exhaustive_signeds()),
            exhaustive_pairs_from_single(exhaustive_rounding_modes()),
        )
        .map(|((x, i), (rm_re, rm_im))| (x, i, rm_re, rm_im))
        .filter(complex_float_shr_round_valid),
    )
}

pub fn exhaustive_complex_float_gaussian_rational_part_precs_gen()
-> It<(ComplexFloat, GaussianRational, u64, u64)> {
    Box::new(
        exhaustive_pairs(
            exhaustive_pairs(exhaustive_complex_floats(), exhaustive_gaussian_rationals()),
            exhaustive_pairs_from_single(exhaustive_positive_primitive_ints()),
        )
        .map(|((x, y), (prec_re, prec_im))| (x, y, prec_re, prec_im)),
    )
}

pub(crate) fn complex_float_gaussian_rational_add_prec_round_valid(
    (x, y, prec_re, prec_im, rm_re, rm_im): &(
        ComplexFloat,
        GaussianRational,
        u64,
        u64,
        RoundingMode,
        RoundingMode,
    ),
) -> bool {
    (*rm_re != Exact || x.real.add_rational_prec_ref_val(y.real(), *prec_re).1 == Equal)
        && (*rm_im != Exact
            || x.imaginary
                .add_rational_prec_ref_val(y.imaginary(), *prec_im)
                .1
                == Equal)
}

pub fn exhaustive_complex_float_gaussian_rational_part_precs_and_rms_gen_var_1() -> It<(
    ComplexFloat,
    GaussianRational,
    u64,
    u64,
    RoundingMode,
    RoundingMode,
)> {
    Box::new(
        exhaustive_pairs(
            exhaustive_pairs(exhaustive_complex_floats(), exhaustive_gaussian_rationals()),
            exhaustive_pairs(
                exhaustive_pairs_from_single(exhaustive_positive_primitive_ints()),
                exhaustive_pairs_from_single(exhaustive_rounding_modes()),
            ),
        )
        .map(|((x, y), ((prec_re, prec_im), (rm_re, rm_im)))| {
            (x, y, prec_re, prec_im, rm_re, rm_im)
        })
        .filter(complex_float_gaussian_rational_add_prec_round_valid),
    )
}

pub(crate) fn complex_float_gaussian_rational_add_round_valid(
    (x, y, rm_re, rm_im): &(ComplexFloat, GaussianRational, RoundingMode, RoundingMode),
) -> bool {
    let (_, o_re, o_im) = x.add_gaussian_rational_round_ref_ref(y, Nearest, Nearest);
    (*rm_re != Exact || o_re == Equal) && (*rm_im != Exact || o_im == Equal)
}

pub fn exhaustive_complex_float_gaussian_rational_rms_gen_var_1()
-> It<(ComplexFloat, GaussianRational, RoundingMode, RoundingMode)> {
    Box::new(
        exhaustive_pairs(
            exhaustive_pairs(exhaustive_complex_floats(), exhaustive_gaussian_rationals()),
            exhaustive_pairs_from_single(exhaustive_rounding_modes()),
        )
        .map(|((x, y), (rm_re, rm_im))| (x, y, rm_re, rm_im))
        .filter(complex_float_gaussian_rational_add_round_valid),
    )
}

pub(crate) fn complex_float_gaussian_rational_sub_prec_round_valid(
    (x, y, prec_re, prec_im, rm_re, rm_im): &(
        ComplexFloat,
        GaussianRational,
        u64,
        u64,
        RoundingMode,
        RoundingMode,
    ),
) -> bool {
    (*rm_re != Exact || x.real.sub_rational_prec_ref_val(y.real(), *prec_re).1 == Equal)
        && (*rm_im != Exact
            || x.imaginary
                .sub_rational_prec_ref_val(y.imaginary(), *prec_im)
                .1
                == Equal)
}

pub fn exhaustive_complex_float_gaussian_rational_part_precs_and_rms_gen_var_2() -> It<(
    ComplexFloat,
    GaussianRational,
    u64,
    u64,
    RoundingMode,
    RoundingMode,
)> {
    Box::new(
        exhaustive_pairs(
            exhaustive_pairs(exhaustive_complex_floats(), exhaustive_gaussian_rationals()),
            exhaustive_pairs(
                exhaustive_pairs_from_single(exhaustive_positive_primitive_ints()),
                exhaustive_pairs_from_single(exhaustive_rounding_modes()),
            ),
        )
        .map(|((x, y), ((prec_re, prec_im), (rm_re, rm_im)))| {
            (x, y, prec_re, prec_im, rm_re, rm_im)
        })
        .filter(complex_float_gaussian_rational_sub_prec_round_valid),
    )
}

pub(crate) fn complex_float_gaussian_rational_sub_round_valid(
    (x, y, rm_re, rm_im): &(ComplexFloat, GaussianRational, RoundingMode, RoundingMode),
) -> bool {
    let (_, o_re, o_im) = x.sub_gaussian_rational_round_ref_ref(y, Nearest, Nearest);
    (*rm_re != Exact || o_re == Equal) && (*rm_im != Exact || o_im == Equal)
}

pub fn exhaustive_complex_float_gaussian_rational_rms_gen_var_2()
-> It<(ComplexFloat, GaussianRational, RoundingMode, RoundingMode)> {
    Box::new(
        exhaustive_pairs(
            exhaustive_pairs(exhaustive_complex_floats(), exhaustive_gaussian_rationals()),
            exhaustive_pairs_from_single(exhaustive_rounding_modes()),
        )
        .map(|((x, y), (rm_re, rm_im))| (x, y, rm_re, rm_im))
        .filter(complex_float_gaussian_rational_sub_round_valid),
    )
}

pub fn exhaustive_complex_big_exponent_float_gaussian_rational_part_precs_gen()
-> It<(ComplexBigExponentFloat, GaussianRational, u64, u64)> {
    Box::new(
        exhaustive_pairs(
            exhaustive_pairs(
                exhaustive_complex_big_exponent_floats(),
                exhaustive_gaussian_rationals(),
            ),
            exhaustive_pairs_from_single(exhaustive_positive_primitive_ints()),
        )
        .map(|((x, y), (prec_re, prec_im))| (x, y, prec_re, prec_im)),
    )
}

pub(crate) fn complex_big_exponent_float_gaussian_rational_add_prec_round_valid(
    (x, y, prec_re, prec_im, rm_re, rm_im): &(
        ComplexBigExponentFloat,
        GaussianRational,
        u64,
        u64,
        RoundingMode,
        RoundingMode,
    ),
) -> bool {
    (*rm_re != Exact || x.real.add_rational_prec_ref_val(y.real(), *prec_re).1 == Equal)
        && (*rm_im != Exact
            || x.imaginary
                .add_rational_prec_ref_val(y.imaginary(), *prec_im)
                .1
                == Equal)
}

pub fn exhaustive_complex_big_exponent_float_gaussian_rational_part_precs_and_rms_gen_var_1() -> It<
    (
        ComplexBigExponentFloat,
        GaussianRational,
        u64,
        u64,
        RoundingMode,
        RoundingMode,
    ),
> {
    Box::new(
        exhaustive_pairs(
            exhaustive_pairs(
                exhaustive_complex_big_exponent_floats(),
                exhaustive_gaussian_rationals(),
            ),
            exhaustive_pairs(
                exhaustive_pairs_from_single(exhaustive_positive_primitive_ints()),
                exhaustive_pairs_from_single(exhaustive_rounding_modes()),
            ),
        )
        .map(|((x, y), ((prec_re, prec_im), (rm_re, rm_im)))| {
            (x, y, prec_re, prec_im, rm_re, rm_im)
        })
        .filter(complex_big_exponent_float_gaussian_rational_add_prec_round_valid),
    )
}

pub(crate) fn complex_big_exponent_float_gaussian_rational_sub_prec_round_valid(
    (x, y, prec_re, prec_im, rm_re, rm_im): &(
        ComplexBigExponentFloat,
        GaussianRational,
        u64,
        u64,
        RoundingMode,
        RoundingMode,
    ),
) -> bool {
    (*rm_re != Exact || x.real.sub_rational_prec_ref_val(y.real(), *prec_re).1 == Equal)
        && (*rm_im != Exact
            || x.imaginary
                .sub_rational_prec_ref_val(y.imaginary(), *prec_im)
                .1
                == Equal)
}

pub fn exhaustive_complex_big_exponent_float_gaussian_rational_part_precs_and_rms_gen_var_2() -> It<
    (
        ComplexBigExponentFloat,
        GaussianRational,
        u64,
        u64,
        RoundingMode,
        RoundingMode,
    ),
> {
    Box::new(
        exhaustive_pairs(
            exhaustive_pairs(
                exhaustive_complex_big_exponent_floats(),
                exhaustive_gaussian_rationals(),
            ),
            exhaustive_pairs(
                exhaustive_pairs_from_single(exhaustive_positive_primitive_ints()),
                exhaustive_pairs_from_single(exhaustive_rounding_modes()),
            ),
        )
        .map(|((x, y), ((prec_re, prec_im), (rm_re, rm_im)))| {
            (x, y, prec_re, prec_im, rm_re, rm_im)
        })
        .filter(complex_big_exponent_float_gaussian_rational_sub_prec_round_valid),
    )
}

pub fn exhaustive_complex_float_part_precs_gen() -> It<(ComplexFloat, u64, u64)> {
    Box::new(
        exhaustive_pairs(
            exhaustive_complex_floats(),
            exhaustive_pairs_from_single(exhaustive_positive_primitive_ints()),
        )
        .map(|(x, (prec_re, prec_im))| (x, prec_re, prec_im)),
    )
}

pub(crate) fn complex_float_square_prec_round_valid(
    (x, prec_re, prec_im, rm_re, rm_im): &(ComplexFloat, u64, u64, RoundingMode, RoundingMode),
) -> bool {
    let (_, o_re, o_im) = x.square_prec_ref(*prec_re, *prec_im);
    (*rm_re != Exact || o_re == Equal) && (*rm_im != Exact || o_im == Equal)
}

pub fn exhaustive_complex_float_part_precs_and_rms_gen_var_1()
-> It<(ComplexFloat, u64, u64, RoundingMode, RoundingMode)> {
    Box::new(
        exhaustive_pairs(
            exhaustive_complex_floats(),
            exhaustive_pairs(
                exhaustive_pairs_from_single(exhaustive_positive_primitive_ints()),
                exhaustive_pairs_from_single(exhaustive_rounding_modes()),
            ),
        )
        .map(|(x, ((prec_re, prec_im), (rm_re, rm_im)))| (x, prec_re, prec_im, rm_re, rm_im))
        .filter(complex_float_square_prec_round_valid),
    )
}

pub(crate) fn complex_float_square_round_valid(
    (x, rm_re, rm_im): &(ComplexFloat, RoundingMode, RoundingMode),
) -> bool {
    let (_, o_re, o_im) = x.square_round_ref(Nearest, Nearest);
    (*rm_re != Exact || o_re == Equal) && (*rm_im != Exact || o_im == Equal)
}

pub fn exhaustive_complex_float_rms_gen_var_1() -> It<(ComplexFloat, RoundingMode, RoundingMode)> {
    Box::new(
        exhaustive_pairs(
            exhaustive_complex_floats(),
            exhaustive_pairs_from_single(exhaustive_rounding_modes()),
        )
        .map(|(x, (rm_re, rm_im))| (x, rm_re, rm_im))
        .filter(complex_float_square_round_valid),
    )
}

pub(crate) fn complex_float_mul_prec_round_valid(
    (x, y, prec_re, prec_im, rm_re, rm_im): &(
        ComplexFloat,
        ComplexFloat,
        u64,
        u64,
        RoundingMode,
        RoundingMode,
    ),
) -> bool {
    let (_, o_re, o_im) = x.mul_prec_ref_ref(y, *prec_re, *prec_im);
    (*rm_re != Exact || o_re == Equal) && (*rm_im != Exact || o_im == Equal)
}

pub fn exhaustive_complex_float_pair_part_precs_and_rms_gen_var_3() -> It<(
    ComplexFloat,
    ComplexFloat,
    u64,
    u64,
    RoundingMode,
    RoundingMode,
)> {
    Box::new(
        exhaustive_pairs(
            exhaustive_pairs_from_single(exhaustive_complex_floats()),
            exhaustive_pairs(
                exhaustive_pairs_from_single(exhaustive_positive_primitive_ints()),
                exhaustive_pairs_from_single(exhaustive_rounding_modes()),
            ),
        )
        .map(|((x, y), ((prec_re, prec_im), (rm_re, rm_im)))| {
            (x, y, prec_re, prec_im, rm_re, rm_im)
        })
        .filter(complex_float_mul_prec_round_valid),
    )
}

pub(crate) fn complex_float_mul_round_valid(
    (x, y, rm_re, rm_im): &(ComplexFloat, ComplexFloat, RoundingMode, RoundingMode),
) -> bool {
    let (_, o_re, o_im) = x.mul_round_ref_ref(y, Nearest, Nearest);
    (*rm_re != Exact || o_re == Equal) && (*rm_im != Exact || o_im == Equal)
}

pub fn exhaustive_complex_float_pair_rms_gen_var_3()
-> It<(ComplexFloat, ComplexFloat, RoundingMode, RoundingMode)> {
    Box::new(
        exhaustive_pairs(
            exhaustive_pairs_from_single(exhaustive_complex_floats()),
            exhaustive_pairs_from_single(exhaustive_rounding_modes()),
        )
        .map(|((x, y), (rm_re, rm_im))| (x, y, rm_re, rm_im))
        .filter(complex_float_mul_round_valid),
    )
}

pub(crate) fn complex_float_mul_gaussian_rational_prec_round_valid(
    (x, y, prec_re, prec_im, rm_re, rm_im): &(
        ComplexFloat,
        GaussianRational,
        u64,
        u64,
        RoundingMode,
        RoundingMode,
    ),
) -> bool {
    let (_, o_re, o_im) = x.mul_gaussian_rational_prec_ref_ref(y, *prec_re, *prec_im);
    (*rm_re != Exact || o_re == Equal) && (*rm_im != Exact || o_im == Equal)
}

pub fn exhaustive_complex_float_gaussian_rational_part_precs_and_rms_gen_var_3() -> It<(
    ComplexFloat,
    GaussianRational,
    u64,
    u64,
    RoundingMode,
    RoundingMode,
)> {
    Box::new(
        exhaustive_pairs(
            exhaustive_pairs(exhaustive_complex_floats(), exhaustive_gaussian_rationals()),
            exhaustive_pairs(
                exhaustive_pairs_from_single(exhaustive_positive_primitive_ints()),
                exhaustive_pairs_from_single(exhaustive_rounding_modes()),
            ),
        )
        .map(|((x, y), ((prec_re, prec_im), (rm_re, rm_im)))| {
            (x, y, prec_re, prec_im, rm_re, rm_im)
        })
        .filter(complex_float_mul_gaussian_rational_prec_round_valid),
    )
}

pub(crate) fn complex_float_mul_gaussian_rational_round_valid(
    (x, y, rm_re, rm_im): &(ComplexFloat, GaussianRational, RoundingMode, RoundingMode),
) -> bool {
    let (_, o_re, o_im) = x.mul_gaussian_rational_round_ref_ref(y, Nearest, Nearest);
    (*rm_re != Exact || o_re == Equal) && (*rm_im != Exact || o_im == Equal)
}

pub fn exhaustive_complex_float_gaussian_rational_rms_gen_var_3()
-> It<(ComplexFloat, GaussianRational, RoundingMode, RoundingMode)> {
    Box::new(
        exhaustive_pairs(
            exhaustive_pairs(exhaustive_complex_floats(), exhaustive_gaussian_rationals()),
            exhaustive_pairs_from_single(exhaustive_rounding_modes()),
        )
        .map(|((x, y), (rm_re, rm_im))| (x, y, rm_re, rm_im))
        .filter(complex_float_mul_gaussian_rational_round_valid),
    )
}

pub(crate) fn complex_big_exponent_float_square_prec_round_valid(
    (x, prec_re, prec_im, rm_re, rm_im): &(
        ComplexBigExponentFloat,
        u64,
        u64,
        RoundingMode,
        RoundingMode,
    ),
) -> bool {
    let (_, o_re, o_im) = x.square_prec_ref(*prec_re, *prec_im);
    (*rm_re != Exact || o_re == Equal) && (*rm_im != Exact || o_im == Equal)
}

pub fn exhaustive_complex_big_exponent_float_part_precs_and_rms_gen_var_1() -> It<(
    ComplexBigExponentFloat,
    u64,
    u64,
    RoundingMode,
    RoundingMode,
)> {
    Box::new(
        exhaustive_pairs(
            exhaustive_complex_big_exponent_floats(),
            exhaustive_pairs(
                exhaustive_pairs_from_single(exhaustive_positive_primitive_ints()),
                exhaustive_pairs_from_single(exhaustive_rounding_modes()),
            ),
        )
        .map(|(x, ((prec_re, prec_im), (rm_re, rm_im)))| (x, prec_re, prec_im, rm_re, rm_im))
        .filter(complex_big_exponent_float_square_prec_round_valid),
    )
}

pub(crate) fn complex_big_exponent_float_mul_prec_round_valid(
    (x, y, prec_re, prec_im, rm_re, rm_im): &(
        ComplexBigExponentFloat,
        ComplexBigExponentFloat,
        u64,
        u64,
        RoundingMode,
        RoundingMode,
    ),
) -> bool {
    let (_, o_re, o_im) = x.mul_prec_ref_ref(y, *prec_re, *prec_im);
    (*rm_re != Exact || o_re == Equal) && (*rm_im != Exact || o_im == Equal)
}

pub fn exhaustive_complex_big_exponent_float_pair_part_precs_and_rms_gen_var_3() -> It<(
    ComplexBigExponentFloat,
    ComplexBigExponentFloat,
    u64,
    u64,
    RoundingMode,
    RoundingMode,
)> {
    Box::new(
        exhaustive_pairs(
            exhaustive_pairs_from_single(exhaustive_complex_big_exponent_floats()),
            exhaustive_pairs(
                exhaustive_pairs_from_single(exhaustive_positive_primitive_ints()),
                exhaustive_pairs_from_single(exhaustive_rounding_modes()),
            ),
        )
        .map(|((x, y), ((prec_re, prec_im), (rm_re, rm_im)))| {
            (x, y, prec_re, prec_im, rm_re, rm_im)
        })
        .filter(complex_big_exponent_float_mul_prec_round_valid),
    )
}

pub(crate) fn complex_big_exponent_float_mul_gaussian_rational_prec_round_valid(
    (x, y, prec_re, prec_im, rm_re, rm_im): &(
        ComplexBigExponentFloat,
        GaussianRational,
        u64,
        u64,
        RoundingMode,
        RoundingMode,
    ),
) -> bool {
    let (_, o_re, o_im) = x.mul_gaussian_rational_prec_ref_ref(y, *prec_re, *prec_im);
    (*rm_re != Exact || o_re == Equal) && (*rm_im != Exact || o_im == Equal)
}

pub fn exhaustive_complex_big_exponent_float_gaussian_rational_part_precs_and_rms_gen_var_3() -> It<
    (
        ComplexBigExponentFloat,
        GaussianRational,
        u64,
        u64,
        RoundingMode,
        RoundingMode,
    ),
> {
    Box::new(
        exhaustive_pairs(
            exhaustive_pairs(
                exhaustive_complex_big_exponent_floats(),
                exhaustive_gaussian_rationals(),
            ),
            exhaustive_pairs(
                exhaustive_pairs_from_single(exhaustive_positive_primitive_ints()),
                exhaustive_pairs_from_single(exhaustive_rounding_modes()),
            ),
        )
        .map(|((x, y), ((prec_re, prec_im), (rm_re, rm_im)))| {
            (x, y, prec_re, prec_im, rm_re, rm_im)
        })
        .filter(complex_big_exponent_float_mul_gaussian_rational_prec_round_valid),
    )
}

pub fn exhaustive_complex_float_unsigned_pair_gen_var_3() -> It<(ComplexFloat, u64)> {
    Box::new(exhaustive_pairs_big_tiny(
        exhaustive_complex_floats(),
        exhaustive_positive_primitive_ints(),
    ))
}

pub(crate) fn complex_float_abs_prec_round_valid(
    (x, prec, rm): &(ComplexFloat, u64, RoundingMode),
) -> bool {
    *rm != Exact || x.abs_prec_ref(*prec).1 == Equal
}

pub fn exhaustive_complex_float_unsigned_rounding_mode_triple_gen_var_1()
-> It<(ComplexFloat, u64, RoundingMode)> {
    Box::new(
        exhaustive_pairs(
            exhaustive_complex_floats(),
            exhaustive_pairs(
                exhaustive_positive_primitive_ints(),
                exhaustive_rounding_modes(),
            ),
        )
        .map(|(x, (prec, rm))| (x, prec, rm))
        .filter(complex_float_abs_prec_round_valid),
    )
}

pub(crate) fn complex_float_abs_round_valid((x, rm): &(ComplexFloat, RoundingMode)) -> bool {
    *rm != Exact || x.abs_round_ref(Nearest).1 == Equal
}

pub fn exhaustive_complex_float_rounding_mode_pair_gen_var_1() -> It<(ComplexFloat, RoundingMode)> {
    Box::new(
        exhaustive_pairs(exhaustive_complex_floats(), exhaustive_rounding_modes())
            .filter(complex_float_abs_round_valid),
    )
}

pub(crate) fn complex_float_abs_squared_prec_round_valid(
    (x, prec, rm): &(ComplexFloat, u64, RoundingMode),
) -> bool {
    *rm != Exact || x.abs_squared_prec_ref(*prec).1 == Equal
}

pub fn exhaustive_complex_float_unsigned_rounding_mode_triple_gen_var_2()
-> It<(ComplexFloat, u64, RoundingMode)> {
    Box::new(
        exhaustive_pairs(
            exhaustive_complex_floats(),
            exhaustive_pairs(
                exhaustive_positive_primitive_ints(),
                exhaustive_rounding_modes(),
            ),
        )
        .map(|(x, (prec, rm))| (x, prec, rm))
        .filter(complex_float_abs_squared_prec_round_valid),
    )
}

pub(crate) fn complex_float_abs_squared_round_valid(
    (x, rm): &(ComplexFloat, RoundingMode),
) -> bool {
    *rm != Exact || x.abs_squared_round_ref(Nearest).1 == Equal
}

pub fn exhaustive_complex_float_rounding_mode_pair_gen_var_2() -> It<(ComplexFloat, RoundingMode)> {
    Box::new(
        exhaustive_pairs(exhaustive_complex_floats(), exhaustive_rounding_modes())
            .filter(complex_float_abs_squared_round_valid),
    )
}

pub fn exhaustive_complex_big_exponent_float_unsigned_pair_gen_var_3()
-> It<(ComplexBigExponentFloat, u64)> {
    Box::new(exhaustive_pairs_big_tiny(
        exhaustive_complex_big_exponent_floats(),
        exhaustive_positive_primitive_ints(),
    ))
}

pub(crate) fn complex_big_exponent_float_abs_prec_round_valid(
    (x, prec, rm): &(ComplexBigExponentFloat, u64, RoundingMode),
) -> bool {
    *rm != Exact || x.abs_prec_ref(*prec).1 == Equal
}

pub fn exhaustive_complex_big_exponent_float_unsigned_rounding_mode_triple_gen_var_1()
-> It<(ComplexBigExponentFloat, u64, RoundingMode)> {
    Box::new(
        exhaustive_pairs(
            exhaustive_complex_big_exponent_floats(),
            exhaustive_pairs(
                exhaustive_positive_primitive_ints(),
                exhaustive_rounding_modes(),
            ),
        )
        .map(|(x, (prec, rm))| (x, prec, rm))
        .filter(complex_big_exponent_float_abs_prec_round_valid),
    )
}

pub(crate) fn complex_big_exponent_float_abs_squared_prec_round_valid(
    (x, prec, rm): &(ComplexBigExponentFloat, u64, RoundingMode),
) -> bool {
    *rm != Exact || x.abs_squared_prec_ref(*prec).1 == Equal
}

pub fn exhaustive_complex_big_exponent_float_unsigned_rounding_mode_triple_gen_var_2()
-> It<(ComplexBigExponentFloat, u64, RoundingMode)> {
    Box::new(
        exhaustive_pairs(
            exhaustive_complex_big_exponent_floats(),
            exhaustive_pairs(
                exhaustive_positive_primitive_ints(),
                exhaustive_rounding_modes(),
            ),
        )
        .map(|(x, (prec, rm))| (x, prec, rm))
        .filter(complex_big_exponent_float_abs_squared_prec_round_valid),
    )
}

pub(crate) fn complex_float_reciprocal_prec_round_valid(
    (x, prec_re, prec_im, rm_re, rm_im): &(ComplexFloat, u64, u64, RoundingMode, RoundingMode),
) -> bool {
    let (_, o_re, o_im) = x.reciprocal_prec_ref(*prec_re, *prec_im);
    (*rm_re != Exact || o_re == Equal) && (*rm_im != Exact || o_im == Equal)
}

pub fn exhaustive_complex_float_part_precs_and_rms_gen_var_2()
-> It<(ComplexFloat, u64, u64, RoundingMode, RoundingMode)> {
    Box::new(
        exhaustive_pairs(
            exhaustive_complex_floats(),
            exhaustive_pairs(
                exhaustive_pairs_from_single(exhaustive_positive_primitive_ints()),
                exhaustive_pairs_from_single(exhaustive_rounding_modes()),
            ),
        )
        .map(|(x, ((prec_re, prec_im), (rm_re, rm_im)))| (x, prec_re, prec_im, rm_re, rm_im))
        .filter(complex_float_reciprocal_prec_round_valid),
    )
}

pub(crate) fn complex_float_reciprocal_round_valid(
    (x, rm_re, rm_im): &(ComplexFloat, RoundingMode, RoundingMode),
) -> bool {
    let (_, o_re, o_im) = x.reciprocal_round_ref(Nearest, Nearest);
    (*rm_re != Exact || o_re == Equal) && (*rm_im != Exact || o_im == Equal)
}

pub fn exhaustive_complex_float_rms_gen_var_2() -> It<(ComplexFloat, RoundingMode, RoundingMode)> {
    Box::new(
        exhaustive_pairs(
            exhaustive_complex_floats(),
            exhaustive_pairs_from_single(exhaustive_rounding_modes()),
        )
        .map(|(x, (rm_re, rm_im))| (x, rm_re, rm_im))
        .filter(complex_float_reciprocal_round_valid),
    )
}

pub(crate) fn complex_float_div_prec_round_valid(
    (x, y, prec_re, prec_im, rm_re, rm_im): &(
        ComplexFloat,
        ComplexFloat,
        u64,
        u64,
        RoundingMode,
        RoundingMode,
    ),
) -> bool {
    let (_, o_re, o_im) = x.div_prec_ref_ref(y, *prec_re, *prec_im);
    (*rm_re != Exact || o_re == Equal) && (*rm_im != Exact || o_im == Equal)
}

pub fn exhaustive_complex_float_pair_part_precs_and_rms_gen_var_4() -> It<(
    ComplexFloat,
    ComplexFloat,
    u64,
    u64,
    RoundingMode,
    RoundingMode,
)> {
    Box::new(
        exhaustive_pairs(
            exhaustive_pairs_from_single(exhaustive_complex_floats()),
            exhaustive_pairs(
                exhaustive_pairs_from_single(exhaustive_positive_primitive_ints()),
                exhaustive_pairs_from_single(exhaustive_rounding_modes()),
            ),
        )
        .map(|((x, y), ((prec_re, prec_im), (rm_re, rm_im)))| {
            (x, y, prec_re, prec_im, rm_re, rm_im)
        })
        .filter(complex_float_div_prec_round_valid),
    )
}

pub(crate) fn complex_float_div_round_valid(
    (x, y, rm_re, rm_im): &(ComplexFloat, ComplexFloat, RoundingMode, RoundingMode),
) -> bool {
    let (_, o_re, o_im) = x.div_round_ref_ref(y, Nearest, Nearest);
    (*rm_re != Exact || o_re == Equal) && (*rm_im != Exact || o_im == Equal)
}

pub fn exhaustive_complex_float_pair_rms_gen_var_4()
-> It<(ComplexFloat, ComplexFloat, RoundingMode, RoundingMode)> {
    Box::new(
        exhaustive_pairs(
            exhaustive_pairs_from_single(exhaustive_complex_floats()),
            exhaustive_pairs_from_single(exhaustive_rounding_modes()),
        )
        .map(|((x, y), (rm_re, rm_im))| (x, y, rm_re, rm_im))
        .filter(complex_float_div_round_valid),
    )
}

pub(crate) fn complex_float_div_gaussian_rational_prec_round_valid(
    (x, y, prec_re, prec_im, rm_re, rm_im): &(
        ComplexFloat,
        GaussianRational,
        u64,
        u64,
        RoundingMode,
        RoundingMode,
    ),
) -> bool {
    let (_, o_re, o_im) = x.div_gaussian_rational_prec_ref_ref(y, *prec_re, *prec_im);
    (*rm_re != Exact || o_re == Equal) && (*rm_im != Exact || o_im == Equal)
}

pub fn exhaustive_complex_float_gaussian_rational_part_precs_and_rms_gen_var_4() -> It<(
    ComplexFloat,
    GaussianRational,
    u64,
    u64,
    RoundingMode,
    RoundingMode,
)> {
    Box::new(
        exhaustive_pairs(
            exhaustive_pairs(exhaustive_complex_floats(), exhaustive_gaussian_rationals()),
            exhaustive_pairs(
                exhaustive_pairs_from_single(exhaustive_positive_primitive_ints()),
                exhaustive_pairs_from_single(exhaustive_rounding_modes()),
            ),
        )
        .map(|((x, y), ((prec_re, prec_im), (rm_re, rm_im)))| {
            (x, y, prec_re, prec_im, rm_re, rm_im)
        })
        .filter(complex_float_div_gaussian_rational_prec_round_valid),
    )
}

pub(crate) fn complex_float_div_gaussian_rational_round_valid(
    (x, y, rm_re, rm_im): &(ComplexFloat, GaussianRational, RoundingMode, RoundingMode),
) -> bool {
    let (_, o_re, o_im) = x.div_gaussian_rational_round_ref_ref(y, Nearest, Nearest);
    (*rm_re != Exact || o_re == Equal) && (*rm_im != Exact || o_im == Equal)
}

pub fn exhaustive_complex_float_gaussian_rational_rms_gen_var_4()
-> It<(ComplexFloat, GaussianRational, RoundingMode, RoundingMode)> {
    Box::new(
        exhaustive_pairs(
            exhaustive_pairs(exhaustive_complex_floats(), exhaustive_gaussian_rationals()),
            exhaustive_pairs_from_single(exhaustive_rounding_modes()),
        )
        .map(|((x, y), (rm_re, rm_im))| (x, y, rm_re, rm_im))
        .filter(complex_float_div_gaussian_rational_round_valid),
    )
}

pub(crate) fn complex_float_gaussian_rational_div_prec_round_valid(
    (x, y, prec_re, prec_im, rm_re, rm_im): &(
        ComplexFloat,
        GaussianRational,
        u64,
        u64,
        RoundingMode,
        RoundingMode,
    ),
) -> bool {
    let (_, o_re, o_im) =
        ComplexFloat::gaussian_rational_div_prec_ref_ref(y, x, *prec_re, *prec_im);
    (*rm_re != Exact || o_re == Equal) && (*rm_im != Exact || o_im == Equal)
}

pub fn exhaustive_complex_float_gaussian_rational_part_precs_and_rms_gen_var_5() -> It<(
    ComplexFloat,
    GaussianRational,
    u64,
    u64,
    RoundingMode,
    RoundingMode,
)> {
    Box::new(
        exhaustive_pairs(
            exhaustive_pairs(exhaustive_complex_floats(), exhaustive_gaussian_rationals()),
            exhaustive_pairs(
                exhaustive_pairs_from_single(exhaustive_positive_primitive_ints()),
                exhaustive_pairs_from_single(exhaustive_rounding_modes()),
            ),
        )
        .map(|((x, y), ((prec_re, prec_im), (rm_re, rm_im)))| {
            (x, y, prec_re, prec_im, rm_re, rm_im)
        })
        .filter(complex_float_gaussian_rational_div_prec_round_valid),
    )
}

pub(crate) fn complex_float_gaussian_rational_div_round_valid(
    (x, y, rm_re, rm_im): &(ComplexFloat, GaussianRational, RoundingMode, RoundingMode),
) -> bool {
    let (_, o_re, o_im) = ComplexFloat::gaussian_rational_div_round_ref_ref(y, x, Nearest, Nearest);
    (*rm_re != Exact || o_re == Equal) && (*rm_im != Exact || o_im == Equal)
}

pub fn exhaustive_complex_float_gaussian_rational_rms_gen_var_5()
-> It<(ComplexFloat, GaussianRational, RoundingMode, RoundingMode)> {
    Box::new(
        exhaustive_pairs(
            exhaustive_pairs(exhaustive_complex_floats(), exhaustive_gaussian_rationals()),
            exhaustive_pairs_from_single(exhaustive_rounding_modes()),
        )
        .map(|((x, y), (rm_re, rm_im))| (x, y, rm_re, rm_im))
        .filter(complex_float_gaussian_rational_div_round_valid),
    )
}

pub(crate) fn complex_big_exponent_float_reciprocal_prec_round_valid(
    (x, prec_re, prec_im, rm_re, rm_im): &(
        ComplexBigExponentFloat,
        u64,
        u64,
        RoundingMode,
        RoundingMode,
    ),
) -> bool {
    let (_, o_re, o_im) = x.reciprocal_prec_ref(*prec_re, *prec_im);
    (*rm_re != Exact || o_re == Equal) && (*rm_im != Exact || o_im == Equal)
}

pub fn exhaustive_complex_big_exponent_float_part_precs_and_rms_gen_var_2() -> It<(
    ComplexBigExponentFloat,
    u64,
    u64,
    RoundingMode,
    RoundingMode,
)> {
    Box::new(
        exhaustive_pairs(
            exhaustive_complex_big_exponent_floats(),
            exhaustive_pairs(
                exhaustive_pairs_from_single(exhaustive_positive_primitive_ints()),
                exhaustive_pairs_from_single(exhaustive_rounding_modes()),
            ),
        )
        .map(|(x, ((prec_re, prec_im), (rm_re, rm_im)))| (x, prec_re, prec_im, rm_re, rm_im))
        .filter(complex_big_exponent_float_reciprocal_prec_round_valid),
    )
}

pub(crate) fn complex_big_exponent_float_div_prec_round_valid(
    (x, y, prec_re, prec_im, rm_re, rm_im): &(
        ComplexBigExponentFloat,
        ComplexBigExponentFloat,
        u64,
        u64,
        RoundingMode,
        RoundingMode,
    ),
) -> bool {
    let (_, o_re, o_im) = x.div_prec_ref_ref(y, *prec_re, *prec_im);
    (*rm_re != Exact || o_re == Equal) && (*rm_im != Exact || o_im == Equal)
}

pub fn exhaustive_complex_big_exponent_float_pair_part_precs_and_rms_gen_var_4() -> It<(
    ComplexBigExponentFloat,
    ComplexBigExponentFloat,
    u64,
    u64,
    RoundingMode,
    RoundingMode,
)> {
    Box::new(
        exhaustive_pairs(
            exhaustive_pairs_from_single(exhaustive_complex_big_exponent_floats()),
            exhaustive_pairs(
                exhaustive_pairs_from_single(exhaustive_positive_primitive_ints()),
                exhaustive_pairs_from_single(exhaustive_rounding_modes()),
            ),
        )
        .map(|((x, y), ((prec_re, prec_im), (rm_re, rm_im)))| {
            (x, y, prec_re, prec_im, rm_re, rm_im)
        })
        .filter(complex_big_exponent_float_div_prec_round_valid),
    )
}

pub(crate) fn complex_big_exponent_float_div_gaussian_rational_prec_round_valid(
    (x, y, prec_re, prec_im, rm_re, rm_im): &(
        ComplexBigExponentFloat,
        GaussianRational,
        u64,
        u64,
        RoundingMode,
        RoundingMode,
    ),
) -> bool {
    let (_, o_re, o_im) = x.div_gaussian_rational_prec_ref_ref(y, *prec_re, *prec_im);
    (*rm_re != Exact || o_re == Equal) && (*rm_im != Exact || o_im == Equal)
}

pub fn exhaustive_complex_big_exponent_float_gaussian_rational_part_precs_and_rms_gen_var_4() -> It<
    (
        ComplexBigExponentFloat,
        GaussianRational,
        u64,
        u64,
        RoundingMode,
        RoundingMode,
    ),
> {
    Box::new(
        exhaustive_pairs(
            exhaustive_pairs(
                exhaustive_complex_big_exponent_floats(),
                exhaustive_gaussian_rationals(),
            ),
            exhaustive_pairs(
                exhaustive_pairs_from_single(exhaustive_positive_primitive_ints()),
                exhaustive_pairs_from_single(exhaustive_rounding_modes()),
            ),
        )
        .map(|((x, y), ((prec_re, prec_im), (rm_re, rm_im)))| {
            (x, y, prec_re, prec_im, rm_re, rm_im)
        })
        .filter(complex_big_exponent_float_div_gaussian_rational_prec_round_valid),
    )
}

pub(crate) fn complex_big_exponent_float_gaussian_rational_div_prec_round_valid(
    (x, y, prec_re, prec_im, rm_re, rm_im): &(
        ComplexBigExponentFloat,
        GaussianRational,
        u64,
        u64,
        RoundingMode,
        RoundingMode,
    ),
) -> bool {
    let (_, o_re, o_im) =
        ComplexBigExponentFloat::gaussian_rational_div_prec_ref_ref(y, x, *prec_re, *prec_im);
    (*rm_re != Exact || o_re == Equal) && (*rm_im != Exact || o_im == Equal)
}

pub fn exhaustive_complex_big_exponent_float_gaussian_rational_part_precs_and_rms_gen_var_5() -> It<
    (
        ComplexBigExponentFloat,
        GaussianRational,
        u64,
        u64,
        RoundingMode,
        RoundingMode,
    ),
> {
    Box::new(
        exhaustive_pairs(
            exhaustive_pairs(
                exhaustive_complex_big_exponent_floats(),
                exhaustive_gaussian_rationals(),
            ),
            exhaustive_pairs(
                exhaustive_pairs_from_single(exhaustive_positive_primitive_ints()),
                exhaustive_pairs_from_single(exhaustive_rounding_modes()),
            ),
        )
        .map(|((x, y), ((prec_re, prec_im), (rm_re, rm_im)))| {
            (x, y, prec_re, prec_im, rm_re, rm_im)
        })
        .filter(complex_big_exponent_float_gaussian_rational_div_prec_round_valid),
    )
}

pub fn exhaustive_complex_float_unsigned_unsigned_triple_gen_var_1() -> It<(ComplexFloat, u64, u64)>
{
    Box::new(
        exhaustive_pairs(
            exhaustive_complex_floats(),
            exhaustive_pairs(exhaustive_unsigneds(), exhaustive_positive_primitive_ints()),
        )
        .map(|(x, (u, prec))| (x, u, prec)),
    )
}

pub(crate) fn complex_float_arg_with_period_prec_round_valid(
    (x, u, prec, rm): &(ComplexFloat, u64, u64, RoundingMode),
) -> bool {
    *rm != Exact || x.arg_with_period_prec_ref(*u, *prec).1 == Equal
}

pub fn exhaustive_complex_float_unsigned_unsigned_rounding_mode_quadruple_gen_var_1()
-> It<(ComplexFloat, u64, u64, RoundingMode)> {
    Box::new(
        exhaustive_pairs(
            exhaustive_complex_floats(),
            exhaustive_pairs(
                exhaustive_pairs(exhaustive_unsigneds(), exhaustive_positive_primitive_ints()),
                exhaustive_rounding_modes(),
            ),
        )
        .map(|(x, ((u, prec), rm))| (x, u, prec, rm))
        .filter(complex_float_arg_with_period_prec_round_valid),
    )
}

pub(crate) fn complex_float_arg_prec_round_valid(
    (x, prec, rm): &(ComplexFloat, u64, RoundingMode),
) -> bool {
    *rm != Exact || x.arg_prec_ref(*prec).1 == Equal
}

pub fn exhaustive_complex_float_unsigned_rounding_mode_triple_gen_var_3()
-> It<(ComplexFloat, u64, RoundingMode)> {
    Box::new(
        exhaustive_pairs(
            exhaustive_complex_floats(),
            exhaustive_pairs(
                exhaustive_positive_primitive_ints(),
                exhaustive_rounding_modes(),
            ),
        )
        .map(|(x, (prec, rm))| (x, prec, rm))
        .filter(complex_float_arg_prec_round_valid),
    )
}

pub(crate) fn complex_float_arg_round_valid((x, rm): &(ComplexFloat, RoundingMode)) -> bool {
    *rm != Exact || x.arg_round_ref(Nearest).1 == Equal
}

pub fn exhaustive_complex_float_rounding_mode_pair_gen_var_3() -> It<(ComplexFloat, RoundingMode)> {
    Box::new(
        exhaustive_pairs(exhaustive_complex_floats(), exhaustive_rounding_modes())
            .filter(complex_float_arg_round_valid),
    )
}

pub(crate) fn complex_float_arg_pi_prec_round_valid(
    (x, prec, rm): &(ComplexFloat, u64, RoundingMode),
) -> bool {
    *rm != Exact || x.arg_pi_prec_ref(*prec).1 == Equal
}

pub fn exhaustive_complex_float_unsigned_rounding_mode_triple_gen_var_4()
-> It<(ComplexFloat, u64, RoundingMode)> {
    Box::new(
        exhaustive_pairs(
            exhaustive_complex_floats(),
            exhaustive_pairs(
                exhaustive_positive_primitive_ints(),
                exhaustive_rounding_modes(),
            ),
        )
        .map(|(x, (prec, rm))| (x, prec, rm))
        .filter(complex_float_arg_pi_prec_round_valid),
    )
}

pub(crate) fn complex_float_arg_pi_round_valid((x, rm): &(ComplexFloat, RoundingMode)) -> bool {
    *rm != Exact || x.arg_pi_round_ref(Nearest).1 == Equal
}

pub fn exhaustive_complex_float_rounding_mode_pair_gen_var_4() -> It<(ComplexFloat, RoundingMode)> {
    Box::new(
        exhaustive_pairs(exhaustive_complex_floats(), exhaustive_rounding_modes())
            .filter(complex_float_arg_pi_round_valid),
    )
}

pub(crate) fn complex_float_arg_with_period_round_valid(
    (x, u, rm): &(ComplexFloat, u64, RoundingMode),
) -> bool {
    *rm != Exact || x.arg_with_period_round_ref(*u, Nearest).1 == Equal
}

pub fn exhaustive_complex_float_unsigned_rounding_mode_triple_gen_var_5()
-> It<(ComplexFloat, u64, RoundingMode)> {
    Box::new(
        exhaustive_pairs(
            exhaustive_complex_floats(),
            exhaustive_pairs(exhaustive_unsigneds(), exhaustive_rounding_modes()),
        )
        .map(|(x, (u, rm))| (x, u, rm))
        .filter(complex_float_arg_with_period_round_valid),
    )
}

pub fn exhaustive_complex_big_exponent_float_unsigned_unsigned_triple_gen_var_1()
-> It<(ComplexBigExponentFloat, u64, u64)> {
    Box::new(
        exhaustive_pairs(
            exhaustive_complex_big_exponent_floats(),
            exhaustive_pairs(exhaustive_unsigneds(), exhaustive_positive_primitive_ints()),
        )
        .map(|(x, (u, prec))| (x, u, prec)),
    )
}

pub(crate) fn complex_big_exponent_float_arg_with_period_prec_round_valid(
    (x, u, prec, rm): &(ComplexBigExponentFloat, u64, u64, RoundingMode),
) -> bool {
    *rm != Exact || x.arg_with_period_prec_ref(*u, *prec).1 == Equal
}

pub fn exhaustive_complex_big_exponent_float_unsigned_unsigned_rounding_mode_quadruple_gen_var_1()
-> It<(ComplexBigExponentFloat, u64, u64, RoundingMode)> {
    Box::new(
        exhaustive_pairs(
            exhaustive_complex_big_exponent_floats(),
            exhaustive_pairs(
                exhaustive_pairs(exhaustive_unsigneds(), exhaustive_positive_primitive_ints()),
                exhaustive_rounding_modes(),
            ),
        )
        .map(|(x, ((u, prec), rm))| (x, u, prec, rm))
        .filter(complex_big_exponent_float_arg_with_period_prec_round_valid),
    )
}

pub(crate) fn complex_big_exponent_float_arg_prec_round_valid(
    (x, prec, rm): &(ComplexBigExponentFloat, u64, RoundingMode),
) -> bool {
    *rm != Exact || x.arg_prec_ref(*prec).1 == Equal
}

pub fn exhaustive_complex_big_exponent_float_unsigned_rounding_mode_triple_gen_var_3()
-> It<(ComplexBigExponentFloat, u64, RoundingMode)> {
    Box::new(
        exhaustive_pairs(
            exhaustive_complex_big_exponent_floats(),
            exhaustive_pairs(
                exhaustive_positive_primitive_ints(),
                exhaustive_rounding_modes(),
            ),
        )
        .map(|(x, (prec, rm))| (x, prec, rm))
        .filter(complex_big_exponent_float_arg_prec_round_valid),
    )
}

pub(crate) fn complex_big_exponent_float_arg_pi_prec_round_valid(
    (x, prec, rm): &(ComplexBigExponentFloat, u64, RoundingMode),
) -> bool {
    *rm != Exact || x.arg_pi_prec_ref(*prec).1 == Equal
}

pub fn exhaustive_complex_big_exponent_float_unsigned_rounding_mode_triple_gen_var_4()
-> It<(ComplexBigExponentFloat, u64, RoundingMode)> {
    Box::new(
        exhaustive_pairs(
            exhaustive_complex_big_exponent_floats(),
            exhaustive_pairs(
                exhaustive_positive_primitive_ints(),
                exhaustive_rounding_modes(),
            ),
        )
        .map(|(x, (prec, rm))| (x, prec, rm))
        .filter(complex_big_exponent_float_arg_pi_prec_round_valid),
    )
}

pub fn exhaustive_complex_float_period_part_precs_gen() -> It<(ComplexFloat, u64, u64, u64)> {
    Box::new(
        exhaustive_pairs(
            exhaustive_pairs(exhaustive_complex_floats(), exhaustive_unsigneds()),
            exhaustive_pairs_from_single(exhaustive_positive_primitive_ints()),
        )
        .map(|((x, u), (prec_abs, prec_arg))| (x, u, prec_abs, prec_arg)),
    )
}

pub(crate) fn complex_float_polar_form_prec_round_valid(
    (x, prec_abs, prec_arg, rm_abs, rm_arg): &(ComplexFloat, u64, u64, RoundingMode, RoundingMode),
) -> bool {
    (*rm_abs != Exact || x.abs_prec_ref(*prec_abs).1 == Equal)
        && (*rm_arg != Exact || x.arg_prec_ref(*prec_arg).1 == Equal)
}

pub fn exhaustive_complex_float_part_precs_and_rms_gen_var_3()
-> It<(ComplexFloat, u64, u64, RoundingMode, RoundingMode)> {
    Box::new(
        exhaustive_pairs(
            exhaustive_complex_floats(),
            exhaustive_pairs(
                exhaustive_pairs_from_single(exhaustive_positive_primitive_ints()),
                exhaustive_pairs_from_single(exhaustive_rounding_modes()),
            ),
        )
        .map(|(x, ((prec_abs, prec_arg), (rm_abs, rm_arg)))| {
            (x, prec_abs, prec_arg, rm_abs, rm_arg)
        })
        .filter(complex_float_polar_form_prec_round_valid),
    )
}

pub(crate) fn complex_float_polar_form_pi_prec_round_valid(
    (x, prec_abs, prec_arg, rm_abs, rm_arg): &(ComplexFloat, u64, u64, RoundingMode, RoundingMode),
) -> bool {
    (*rm_abs != Exact || x.abs_prec_ref(*prec_abs).1 == Equal)
        && (*rm_arg != Exact || x.arg_pi_prec_ref(*prec_arg).1 == Equal)
}

pub fn exhaustive_complex_float_part_precs_and_rms_gen_var_4()
-> It<(ComplexFloat, u64, u64, RoundingMode, RoundingMode)> {
    Box::new(
        exhaustive_pairs(
            exhaustive_complex_floats(),
            exhaustive_pairs(
                exhaustive_pairs_from_single(exhaustive_positive_primitive_ints()),
                exhaustive_pairs_from_single(exhaustive_rounding_modes()),
            ),
        )
        .map(|(x, ((prec_abs, prec_arg), (rm_abs, rm_arg)))| {
            (x, prec_abs, prec_arg, rm_abs, rm_arg)
        })
        .filter(complex_float_polar_form_pi_prec_round_valid),
    )
}

pub(crate) fn complex_float_polar_form_with_period_prec_round_valid(
    (x, u, prec_abs, prec_arg, rm_abs, rm_arg): &(
        ComplexFloat,
        u64,
        u64,
        u64,
        RoundingMode,
        RoundingMode,
    ),
) -> bool {
    (*rm_abs != Exact || x.abs_prec_ref(*prec_abs).1 == Equal)
        && (*rm_arg != Exact || x.arg_with_period_prec_ref(*u, *prec_arg).1 == Equal)
}

pub fn exhaustive_complex_float_period_part_precs_and_rms_gen()
-> It<(ComplexFloat, u64, u64, u64, RoundingMode, RoundingMode)> {
    Box::new(
        exhaustive_pairs(
            exhaustive_pairs(exhaustive_complex_floats(), exhaustive_unsigneds()),
            exhaustive_pairs(
                exhaustive_pairs_from_single(exhaustive_positive_primitive_ints()),
                exhaustive_pairs_from_single(exhaustive_rounding_modes()),
            ),
        )
        .map(|((x, u), ((prec_abs, prec_arg), (rm_abs, rm_arg)))| {
            (x, u, prec_abs, prec_arg, rm_abs, rm_arg)
        })
        .filter(complex_float_polar_form_with_period_prec_round_valid),
    )
}

pub(crate) fn complex_float_polar_form_round_valid(
    (x, rm_abs, rm_arg): &(ComplexFloat, RoundingMode, RoundingMode),
) -> bool {
    (*rm_abs != Exact || x.abs_round_ref(Nearest).1 == Equal)
        && (*rm_arg != Exact || x.arg_round_ref(Nearest).1 == Equal)
}

pub fn exhaustive_complex_float_rms_gen_var_3() -> It<(ComplexFloat, RoundingMode, RoundingMode)> {
    Box::new(
        exhaustive_pairs(
            exhaustive_complex_floats(),
            exhaustive_pairs_from_single(exhaustive_rounding_modes()),
        )
        .map(|(x, (rm_abs, rm_arg))| (x, rm_abs, rm_arg))
        .filter(complex_float_polar_form_round_valid),
    )
}

pub(crate) fn complex_float_polar_form_pi_round_valid(
    (x, rm_abs, rm_arg): &(ComplexFloat, RoundingMode, RoundingMode),
) -> bool {
    (*rm_abs != Exact || x.abs_round_ref(Nearest).1 == Equal)
        && (*rm_arg != Exact || x.arg_pi_round_ref(Nearest).1 == Equal)
}

pub fn exhaustive_complex_float_rms_gen_var_4() -> It<(ComplexFloat, RoundingMode, RoundingMode)> {
    Box::new(
        exhaustive_pairs(
            exhaustive_complex_floats(),
            exhaustive_pairs_from_single(exhaustive_rounding_modes()),
        )
        .map(|(x, (rm_abs, rm_arg))| (x, rm_abs, rm_arg))
        .filter(complex_float_polar_form_pi_round_valid),
    )
}

pub(crate) fn complex_float_polar_form_with_period_round_valid(
    (x, u, rm_abs, rm_arg): &(ComplexFloat, u64, RoundingMode, RoundingMode),
) -> bool {
    (*rm_abs != Exact || x.abs_round_ref(Nearest).1 == Equal)
        && (*rm_arg != Exact || x.arg_with_period_round_ref(*u, Nearest).1 == Equal)
}

pub fn exhaustive_complex_float_period_rms_gen()
-> It<(ComplexFloat, u64, RoundingMode, RoundingMode)> {
    Box::new(
        exhaustive_pairs(
            exhaustive_pairs(exhaustive_complex_floats(), exhaustive_unsigneds()),
            exhaustive_pairs_from_single(exhaustive_rounding_modes()),
        )
        .map(|((x, u), (rm_abs, rm_arg))| (x, u, rm_abs, rm_arg))
        .filter(complex_float_polar_form_with_period_round_valid),
    )
}

pub fn exhaustive_complex_big_exponent_float_period_part_precs_gen()
-> It<(ComplexBigExponentFloat, u64, u64, u64)> {
    Box::new(
        exhaustive_pairs(
            exhaustive_pairs(
                exhaustive_complex_big_exponent_floats(),
                exhaustive_unsigneds(),
            ),
            exhaustive_pairs_from_single(exhaustive_positive_primitive_ints()),
        )
        .map(|((x, u), (prec_abs, prec_arg))| (x, u, prec_abs, prec_arg)),
    )
}

pub(crate) fn complex_big_exponent_float_polar_form_prec_round_valid(
    (x, prec_abs, prec_arg, rm_abs, rm_arg): &(
        ComplexBigExponentFloat,
        u64,
        u64,
        RoundingMode,
        RoundingMode,
    ),
) -> bool {
    (*rm_abs != Exact || x.abs_prec_ref(*prec_abs).1 == Equal)
        && (*rm_arg != Exact || x.arg_prec_ref(*prec_arg).1 == Equal)
}

pub fn exhaustive_complex_big_exponent_float_part_precs_and_rms_gen_var_3() -> It<(
    ComplexBigExponentFloat,
    u64,
    u64,
    RoundingMode,
    RoundingMode,
)> {
    Box::new(
        exhaustive_pairs(
            exhaustive_complex_big_exponent_floats(),
            exhaustive_pairs(
                exhaustive_pairs_from_single(exhaustive_positive_primitive_ints()),
                exhaustive_pairs_from_single(exhaustive_rounding_modes()),
            ),
        )
        .map(|(x, ((prec_abs, prec_arg), (rm_abs, rm_arg)))| {
            (x, prec_abs, prec_arg, rm_abs, rm_arg)
        })
        .filter(complex_big_exponent_float_polar_form_prec_round_valid),
    )
}

pub(crate) fn complex_big_exponent_float_polar_form_pi_prec_round_valid(
    (x, prec_abs, prec_arg, rm_abs, rm_arg): &(
        ComplexBigExponentFloat,
        u64,
        u64,
        RoundingMode,
        RoundingMode,
    ),
) -> bool {
    (*rm_abs != Exact || x.abs_prec_ref(*prec_abs).1 == Equal)
        && (*rm_arg != Exact || x.arg_pi_prec_ref(*prec_arg).1 == Equal)
}

pub fn exhaustive_complex_big_exponent_float_part_precs_and_rms_gen_var_4() -> It<(
    ComplexBigExponentFloat,
    u64,
    u64,
    RoundingMode,
    RoundingMode,
)> {
    Box::new(
        exhaustive_pairs(
            exhaustive_complex_big_exponent_floats(),
            exhaustive_pairs(
                exhaustive_pairs_from_single(exhaustive_positive_primitive_ints()),
                exhaustive_pairs_from_single(exhaustive_rounding_modes()),
            ),
        )
        .map(|(x, ((prec_abs, prec_arg), (rm_abs, rm_arg)))| {
            (x, prec_abs, prec_arg, rm_abs, rm_arg)
        })
        .filter(complex_big_exponent_float_polar_form_pi_prec_round_valid),
    )
}

pub(crate) fn complex_big_exponent_float_polar_form_with_period_prec_round_valid(
    (x, u, prec_abs, prec_arg, rm_abs, rm_arg): &(
        ComplexBigExponentFloat,
        u64,
        u64,
        u64,
        RoundingMode,
        RoundingMode,
    ),
) -> bool {
    (*rm_abs != Exact || x.abs_prec_ref(*prec_abs).1 == Equal)
        && (*rm_arg != Exact || x.arg_with_period_prec_ref(*u, *prec_arg).1 == Equal)
}

pub fn exhaustive_complex_big_exponent_float_period_part_precs_and_rms_gen() -> It<(
    ComplexBigExponentFloat,
    u64,
    u64,
    u64,
    RoundingMode,
    RoundingMode,
)> {
    Box::new(
        exhaustive_pairs(
            exhaustive_pairs(
                exhaustive_complex_big_exponent_floats(),
                exhaustive_unsigneds(),
            ),
            exhaustive_pairs(
                exhaustive_pairs_from_single(exhaustive_positive_primitive_ints()),
                exhaustive_pairs_from_single(exhaustive_rounding_modes()),
            ),
        )
        .map(|((x, u), ((prec_abs, prec_arg), (rm_abs, rm_arg)))| {
            (x, u, prec_abs, prec_arg, rm_abs, rm_arg)
        })
        .filter(complex_big_exponent_float_polar_form_with_period_prec_round_valid),
    )
}

pub fn exhaustive_float_pair_part_precs_gen() -> It<(Float, Float, u64, u64)> {
    Box::new(
        exhaustive_pairs(
            exhaustive_pairs_from_single(exhaustive_floats()),
            exhaustive_pairs_from_single(exhaustive_positive_primitive_ints()),
        )
        .map(|((r, theta), (prec_re, prec_im))| (r, theta, prec_re, prec_im)),
    )
}

pub fn exhaustive_float_pair_period_part_precs_gen() -> It<(Float, Float, u64, u64, u64)> {
    Box::new(
        exhaustive_pairs(
            exhaustive_pairs(
                exhaustive_pairs_from_single(exhaustive_floats()),
                exhaustive_unsigneds(),
            ),
            exhaustive_pairs_from_single(exhaustive_positive_primitive_ints()),
        )
        .map(|(((r, theta), u), (prec_re, prec_im))| (r, theta, u, prec_re, prec_im)),
    )
}

pub(crate) fn float_from_polar_form_prec_round_valid(
    (r, theta, prec_re, prec_im, rm_re, rm_im): &(
        Float,
        Float,
        u64,
        u64,
        RoundingMode,
        RoundingMode,
    ),
) -> bool {
    if *rm_re != Exact && *rm_im != Exact {
        return true;
    }
    let (_, o_re, o_im) = ComplexFloat::from_polar_form_prec_ref(r, theta, *prec_re, *prec_im);
    (*rm_re != Exact || o_re == Equal) && (*rm_im != Exact || o_im == Equal)
}

pub fn exhaustive_float_pair_part_precs_and_rms_gen_var_1()
-> It<(Float, Float, u64, u64, RoundingMode, RoundingMode)> {
    Box::new(
        exhaustive_pairs(
            exhaustive_pairs_from_single(exhaustive_floats()),
            exhaustive_pairs(
                exhaustive_pairs_from_single(exhaustive_positive_primitive_ints()),
                exhaustive_pairs_from_single(exhaustive_rounding_modes()),
            ),
        )
        .map(|((r, theta), ((prec_re, prec_im), (rm_re, rm_im)))| {
            (r, theta, prec_re, prec_im, rm_re, rm_im)
        })
        .filter(float_from_polar_form_prec_round_valid),
    )
}

pub(crate) fn float_from_polar_form_pi_prec_round_valid(
    (r, theta, prec_re, prec_im, rm_re, rm_im): &(
        Float,
        Float,
        u64,
        u64,
        RoundingMode,
        RoundingMode,
    ),
) -> bool {
    if *rm_re != Exact && *rm_im != Exact {
        return true;
    }
    let (_, o_re, o_im) = ComplexFloat::from_polar_form_pi_prec_ref(r, theta, *prec_re, *prec_im);
    (*rm_re != Exact || o_re == Equal) && (*rm_im != Exact || o_im == Equal)
}

pub fn exhaustive_float_pair_part_precs_and_rms_gen_var_2()
-> It<(Float, Float, u64, u64, RoundingMode, RoundingMode)> {
    Box::new(
        exhaustive_pairs(
            exhaustive_pairs_from_single(exhaustive_floats()),
            exhaustive_pairs(
                exhaustive_pairs_from_single(exhaustive_positive_primitive_ints()),
                exhaustive_pairs_from_single(exhaustive_rounding_modes()),
            ),
        )
        .map(|((r, theta), ((prec_re, prec_im), (rm_re, rm_im)))| {
            (r, theta, prec_re, prec_im, rm_re, rm_im)
        })
        .filter(float_from_polar_form_pi_prec_round_valid),
    )
}

pub(crate) fn float_from_polar_form_with_period_prec_round_valid(
    (r, theta, u, prec_re, prec_im, rm_re, rm_im): &(
        Float,
        Float,
        u64,
        u64,
        u64,
        RoundingMode,
        RoundingMode,
    ),
) -> bool {
    if *rm_re != Exact && *rm_im != Exact {
        return true;
    }
    let (_, o_re, o_im) =
        ComplexFloat::from_polar_form_with_period_prec_ref(r, theta, *u, *prec_re, *prec_im);
    (*rm_re != Exact || o_re == Equal) && (*rm_im != Exact || o_im == Equal)
}

pub fn exhaustive_float_pair_period_part_precs_and_rms_gen()
-> It<(Float, Float, u64, u64, u64, RoundingMode, RoundingMode)> {
    Box::new(
        exhaustive_pairs(
            exhaustive_pairs(
                exhaustive_pairs_from_single(exhaustive_floats()),
                exhaustive_unsigneds(),
            ),
            exhaustive_pairs(
                exhaustive_pairs_from_single(exhaustive_positive_primitive_ints()),
                exhaustive_pairs_from_single(exhaustive_rounding_modes()),
            ),
        )
        .map(|(((r, theta), u), ((prec_re, prec_im), (rm_re, rm_im)))| {
            (r, theta, u, prec_re, prec_im, rm_re, rm_im)
        })
        .filter(float_from_polar_form_with_period_prec_round_valid),
    )
}

pub(crate) fn float_from_polar_form_round_valid(
    (r, theta, rm_re, rm_im): &(Float, Float, RoundingMode, RoundingMode),
) -> bool {
    if *rm_re != Exact && *rm_im != Exact {
        return true;
    }
    let (_, o_re, o_im) = ComplexFloat::from_polar_form_round_ref(r, theta, Nearest, Nearest);
    (*rm_re != Exact || o_re == Equal) && (*rm_im != Exact || o_im == Equal)
}

pub fn exhaustive_float_pair_rms_gen_var_1() -> It<(Float, Float, RoundingMode, RoundingMode)> {
    Box::new(
        exhaustive_pairs(
            exhaustive_pairs_from_single(exhaustive_floats()),
            exhaustive_pairs_from_single(exhaustive_rounding_modes()),
        )
        .map(|((r, theta), (rm_re, rm_im))| (r, theta, rm_re, rm_im))
        .filter(float_from_polar_form_round_valid),
    )
}

pub(crate) fn float_from_polar_form_pi_round_valid(
    (r, theta, rm_re, rm_im): &(Float, Float, RoundingMode, RoundingMode),
) -> bool {
    if *rm_re != Exact && *rm_im != Exact {
        return true;
    }
    let (_, o_re, o_im) = ComplexFloat::from_polar_form_pi_round_ref(r, theta, Nearest, Nearest);
    (*rm_re != Exact || o_re == Equal) && (*rm_im != Exact || o_im == Equal)
}

pub fn exhaustive_float_pair_rms_gen_var_2() -> It<(Float, Float, RoundingMode, RoundingMode)> {
    Box::new(
        exhaustive_pairs(
            exhaustive_pairs_from_single(exhaustive_floats()),
            exhaustive_pairs_from_single(exhaustive_rounding_modes()),
        )
        .map(|((r, theta), (rm_re, rm_im))| (r, theta, rm_re, rm_im))
        .filter(float_from_polar_form_pi_round_valid),
    )
}

pub(crate) fn float_from_polar_form_with_period_round_valid(
    (r, theta, u, rm_re, rm_im): &(Float, Float, u64, RoundingMode, RoundingMode),
) -> bool {
    if *rm_re != Exact && *rm_im != Exact {
        return true;
    }
    let (_, o_re, o_im) =
        ComplexFloat::from_polar_form_with_period_round_ref(r, theta, *u, Nearest, Nearest);
    (*rm_re != Exact || o_re == Equal) && (*rm_im != Exact || o_im == Equal)
}

pub fn exhaustive_float_pair_period_rms_gen() -> It<(Float, Float, u64, RoundingMode, RoundingMode)>
{
    Box::new(
        exhaustive_pairs(
            exhaustive_pairs(
                exhaustive_pairs_from_single(exhaustive_floats()),
                exhaustive_unsigneds(),
            ),
            exhaustive_pairs_from_single(exhaustive_rounding_modes()),
        )
        .map(|(((r, theta), u), (rm_re, rm_im))| (r, theta, u, rm_re, rm_im))
        .filter(float_from_polar_form_with_period_round_valid),
    )
}

pub fn exhaustive_big_exponent_float_pair_part_precs_gen()
-> It<(BigExponentFloat, BigExponentFloat, u64, u64)> {
    Box::new(
        exhaustive_pairs(
            exhaustive_pairs_from_single(exhaustive_big_exponent_floats()),
            exhaustive_pairs_from_single(exhaustive_positive_primitive_ints()),
        )
        .map(|((r, theta), (prec_re, prec_im))| (r, theta, prec_re, prec_im)),
    )
}

pub fn exhaustive_big_exponent_float_pair_part_precs_gen_var_1()
-> It<(BigExponentFloat, BigExponentFloat, u64, u64)> {
    Box::new(
        exhaustive_pairs(
            exhaustive_pairs_from_single(exhaustive_big_exponent_floats()),
            exhaustive_pairs_from_single(exhaustive_positive_primitive_ints()),
        )
        .map(|((r, theta), (prec_re, prec_im))| (r, theta, prec_re, prec_im))
        .filter(|(_, theta, _, _)| big_exponent_float_trig_argument_is_small(theta)),
    )
}

pub fn exhaustive_big_exponent_float_pair_period_part_precs_gen()
-> It<(BigExponentFloat, BigExponentFloat, u64, u64, u64)> {
    Box::new(
        exhaustive_pairs(
            exhaustive_pairs(
                exhaustive_pairs_from_single(exhaustive_big_exponent_floats()),
                exhaustive_unsigneds(),
            ),
            exhaustive_pairs_from_single(exhaustive_positive_primitive_ints()),
        )
        .map(|(((r, theta), u), (prec_re, prec_im))| (r, theta, u, prec_re, prec_im)),
    )
}

pub(crate) fn big_exponent_float_from_polar_form_prec_round_valid(
    (r, theta, prec_re, prec_im, rm_re, rm_im): &(
        BigExponentFloat,
        BigExponentFloat,
        u64,
        u64,
        RoundingMode,
        RoundingMode,
    ),
) -> bool {
    if !big_exponent_float_trig_argument_is_small(theta) {
        return false;
    }
    if *rm_re != Exact && *rm_im != Exact {
        return true;
    }
    let (_, o_re, o_im) =
        ComplexBigExponentFloat::from_polar_form_prec_ref(r, theta, *prec_re, *prec_im);
    (*rm_re != Exact || o_re == Equal) && (*rm_im != Exact || o_im == Equal)
}

pub fn exhaustive_big_exponent_float_pair_part_precs_and_rms_gen_var_1() -> It<(
    BigExponentFloat,
    BigExponentFloat,
    u64,
    u64,
    RoundingMode,
    RoundingMode,
)> {
    Box::new(
        exhaustive_pairs(
            exhaustive_pairs_from_single(exhaustive_big_exponent_floats()),
            exhaustive_pairs(
                exhaustive_pairs_from_single(exhaustive_positive_primitive_ints()),
                exhaustive_pairs_from_single(exhaustive_rounding_modes()),
            ),
        )
        .map(|((r, theta), ((prec_re, prec_im), (rm_re, rm_im)))| {
            (r, theta, prec_re, prec_im, rm_re, rm_im)
        })
        .filter(big_exponent_float_from_polar_form_prec_round_valid),
    )
}

pub(crate) fn big_exponent_float_from_polar_form_pi_prec_round_valid(
    (r, theta, prec_re, prec_im, rm_re, rm_im): &(
        BigExponentFloat,
        BigExponentFloat,
        u64,
        u64,
        RoundingMode,
        RoundingMode,
    ),
) -> bool {
    if *rm_re != Exact && *rm_im != Exact {
        return true;
    }
    let (_, o_re, o_im) =
        ComplexBigExponentFloat::from_polar_form_pi_prec_ref(r, theta, *prec_re, *prec_im);
    (*rm_re != Exact || o_re == Equal) && (*rm_im != Exact || o_im == Equal)
}

pub fn exhaustive_big_exponent_float_pair_part_precs_and_rms_gen_var_2() -> It<(
    BigExponentFloat,
    BigExponentFloat,
    u64,
    u64,
    RoundingMode,
    RoundingMode,
)> {
    Box::new(
        exhaustive_pairs(
            exhaustive_pairs_from_single(exhaustive_big_exponent_floats()),
            exhaustive_pairs(
                exhaustive_pairs_from_single(exhaustive_positive_primitive_ints()),
                exhaustive_pairs_from_single(exhaustive_rounding_modes()),
            ),
        )
        .map(|((r, theta), ((prec_re, prec_im), (rm_re, rm_im)))| {
            (r, theta, prec_re, prec_im, rm_re, rm_im)
        })
        .filter(big_exponent_float_from_polar_form_pi_prec_round_valid),
    )
}

pub(crate) fn big_exponent_float_from_polar_form_with_period_prec_round_valid(
    (r, theta, u, prec_re, prec_im, rm_re, rm_im): &(
        BigExponentFloat,
        BigExponentFloat,
        u64,
        u64,
        u64,
        RoundingMode,
        RoundingMode,
    ),
) -> bool {
    if *rm_re != Exact && *rm_im != Exact {
        return true;
    }
    let (_, o_re, o_im) = ComplexBigExponentFloat::from_polar_form_with_period_prec_ref(
        r, theta, *u, *prec_re, *prec_im,
    );
    (*rm_re != Exact || o_re == Equal) && (*rm_im != Exact || o_im == Equal)
}

pub fn exhaustive_big_exponent_float_pair_period_part_precs_and_rms_gen() -> It<(
    BigExponentFloat,
    BigExponentFloat,
    u64,
    u64,
    u64,
    RoundingMode,
    RoundingMode,
)> {
    Box::new(
        exhaustive_pairs(
            exhaustive_pairs(
                exhaustive_pairs_from_single(exhaustive_big_exponent_floats()),
                exhaustive_unsigneds(),
            ),
            exhaustive_pairs(
                exhaustive_pairs_from_single(exhaustive_positive_primitive_ints()),
                exhaustive_pairs_from_single(exhaustive_rounding_modes()),
            ),
        )
        .map(|(((r, theta), u), ((prec_re, prec_im), (rm_re, rm_im)))| {
            (r, theta, u, prec_re, prec_im, rm_re, rm_im)
        })
        .filter(big_exponent_float_from_polar_form_with_period_prec_round_valid),
    )
}

pub(crate) fn complex_float_set_prec_round_valid(
    (x, prec_re, prec_im, rm_re, rm_im): &(ComplexFloat, u64, u64, RoundingMode, RoundingMode),
) -> bool {
    let (_, o_re, o_im) = ComplexFloat::from_complex_float_prec_ref(x, *prec_re, *prec_im);
    (*rm_re != Exact || o_re == Equal) && (*rm_im != Exact || o_im == Equal)
}

pub fn exhaustive_complex_float_part_precs_and_rms_gen_var_5()
-> It<(ComplexFloat, u64, u64, RoundingMode, RoundingMode)> {
    Box::new(
        exhaustive_pairs(
            exhaustive_complex_floats(),
            exhaustive_pairs(
                exhaustive_pairs_from_single(exhaustive_positive_primitive_ints()),
                exhaustive_pairs_from_single(exhaustive_rounding_modes()),
            ),
        )
        .map(|(x, ((prec_re, prec_im), (rm_re, rm_im)))| (x, prec_re, prec_im, rm_re, rm_im))
        .filter(complex_float_set_prec_round_valid),
    )
}

pub fn exhaustive_complex_float_vec_gen() -> It<Vec<ComplexFloat>> {
    Box::new(exhaustive_vecs(exhaustive_complex_floats()))
}

pub fn exhaustive_complex_float_vec_part_precs_gen() -> It<(Vec<ComplexFloat>, u64, u64)> {
    Box::new(
        exhaustive_pairs(
            exhaustive_vecs(exhaustive_complex_floats()),
            exhaustive_pairs_from_single(exhaustive_positive_primitive_ints()),
        )
        .map(|(xs, (prec_re, prec_im))| (xs, prec_re, prec_im)),
    )
}

pub(crate) fn complex_float_sum_prec_round_valid(
    (xs, prec_re, prec_im, rm_re, rm_im): &(
        Vec<ComplexFloat>,
        u64,
        u64,
        RoundingMode,
        RoundingMode,
    ),
) -> bool {
    if *rm_re != Exact && *rm_im != Exact {
        return true;
    }
    let (_, o_re, o_im) = ComplexFloat::sum_prec(xs, *prec_re, *prec_im);
    (*rm_re != Exact || o_re == Equal) && (*rm_im != Exact || o_im == Equal)
}

pub fn exhaustive_complex_float_vec_part_precs_and_rms_gen_var_1()
-> It<(Vec<ComplexFloat>, u64, u64, RoundingMode, RoundingMode)> {
    Box::new(
        exhaustive_pairs(
            exhaustive_vecs(exhaustive_complex_floats()),
            exhaustive_pairs(
                exhaustive_pairs_from_single(exhaustive_positive_primitive_ints()),
                exhaustive_pairs_from_single(exhaustive_rounding_modes()),
            ),
        )
        .map(|(xs, ((prec_re, prec_im), (rm_re, rm_im)))| (xs, prec_re, prec_im, rm_re, rm_im))
        .filter(complex_float_sum_prec_round_valid),
    )
}

pub(crate) fn complex_float_sum_round_valid(
    (xs, rm_re, rm_im): &(Vec<ComplexFloat>, RoundingMode, RoundingMode),
) -> bool {
    if *rm_re != Exact && *rm_im != Exact {
        return true;
    }
    let (_, o_re, o_im) = ComplexFloat::sum_round(xs, Nearest, Nearest);
    (*rm_re != Exact || o_re == Equal) && (*rm_im != Exact || o_im == Equal)
}

pub fn exhaustive_complex_float_vec_rms_gen_var_1()
-> It<(Vec<ComplexFloat>, RoundingMode, RoundingMode)> {
    Box::new(
        exhaustive_pairs(
            exhaustive_vecs(exhaustive_complex_floats()),
            exhaustive_pairs_from_single(exhaustive_rounding_modes()),
        )
        .map(|(xs, (rm_re, rm_im))| (xs, rm_re, rm_im))
        .filter(complex_float_sum_round_valid),
    )
}

pub fn exhaustive_complex_float_vec_pair_gen() -> It<(Vec<ComplexFloat>, Vec<ComplexFloat>)> {
    Box::new(
        exhaustive_vecs(exhaustive_pairs_from_single(exhaustive_complex_floats()))
            .map(|v| v.into_iter().unzip()),
    )
}

pub fn exhaustive_complex_float_vec_pair_part_precs_gen()
-> It<(Vec<ComplexFloat>, Vec<ComplexFloat>, u64, u64)> {
    Box::new(
        exhaustive_pairs(
            exhaustive_vecs(exhaustive_pairs_from_single(exhaustive_complex_floats()))
                .map(|v| v.into_iter().unzip()),
            exhaustive_pairs_from_single(exhaustive_positive_primitive_ints()),
        )
        .map(|((xs, ys), (prec_re, prec_im))| (xs, ys, prec_re, prec_im)),
    )
}

pub(crate) fn complex_float_dot_prec_round_valid(
    (xs, ys, prec_re, prec_im, rm_re, rm_im): &(
        Vec<ComplexFloat>,
        Vec<ComplexFloat>,
        u64,
        u64,
        RoundingMode,
        RoundingMode,
    ),
) -> bool {
    if *rm_re != Exact && *rm_im != Exact {
        return true;
    }
    let (_, o_re, o_im) = ComplexFloat::dot_prec(xs, ys, *prec_re, *prec_im);
    (*rm_re != Exact || o_re == Equal) && (*rm_im != Exact || o_im == Equal)
}

pub fn exhaustive_complex_float_vec_pair_part_precs_and_rms_gen_var_1() -> It<(
    Vec<ComplexFloat>,
    Vec<ComplexFloat>,
    u64,
    u64,
    RoundingMode,
    RoundingMode,
)> {
    Box::new(
        exhaustive_pairs(
            exhaustive_vecs(exhaustive_pairs_from_single(exhaustive_complex_floats()))
                .map(|v| v.into_iter().unzip()),
            exhaustive_pairs(
                exhaustive_pairs_from_single(exhaustive_positive_primitive_ints()),
                exhaustive_pairs_from_single(exhaustive_rounding_modes()),
            ),
        )
        .map(|((xs, ys), ((prec_re, prec_im), (rm_re, rm_im)))| {
            (xs, ys, prec_re, prec_im, rm_re, rm_im)
        })
        .filter(complex_float_dot_prec_round_valid),
    )
}

pub(crate) fn complex_float_dot_round_valid(
    (xs, ys, rm_re, rm_im): &(
        Vec<ComplexFloat>,
        Vec<ComplexFloat>,
        RoundingMode,
        RoundingMode,
    ),
) -> bool {
    if *rm_re != Exact && *rm_im != Exact {
        return true;
    }
    let (_, o_re, o_im) = ComplexFloat::dot_round(xs, ys, Nearest, Nearest);
    (*rm_re != Exact || o_re == Equal) && (*rm_im != Exact || o_im == Equal)
}

pub fn exhaustive_complex_float_vec_pair_rms_gen_var_1() -> It<(
    Vec<ComplexFloat>,
    Vec<ComplexFloat>,
    RoundingMode,
    RoundingMode,
)> {
    Box::new(
        exhaustive_pairs(
            exhaustive_vecs(exhaustive_pairs_from_single(exhaustive_complex_floats()))
                .map(|v| v.into_iter().unzip()),
            exhaustive_pairs_from_single(exhaustive_rounding_modes()),
        )
        .map(|((xs, ys), (rm_re, rm_im))| (xs, ys, rm_re, rm_im))
        .filter(complex_float_dot_round_valid),
    )
}

pub fn exhaustive_complex_float_triple_part_precs_gen()
-> It<(ComplexFloat, ComplexFloat, ComplexFloat, u64, u64)> {
    Box::new(
        exhaustive_pairs(
            exhaustive_triples_from_single(exhaustive_complex_floats()),
            exhaustive_pairs_from_single(exhaustive_positive_primitive_ints()),
        )
        .map(|((x, y, z), (prec_re, prec_im))| (x, y, z, prec_re, prec_im)),
    )
}

pub(crate) fn complex_float_add_mul_prec_round_valid(
    (x, y, z, prec_re, prec_im, rm_re, rm_im): &(
        ComplexFloat,
        ComplexFloat,
        ComplexFloat,
        u64,
        u64,
        RoundingMode,
        RoundingMode,
    ),
) -> bool {
    if *rm_re != Exact && *rm_im != Exact {
        return true;
    }
    let (_, o_re, o_im) = x.add_mul_prec_ref_ref_ref(y, z, *prec_re, *prec_im);
    (*rm_re != Exact || o_re == Equal) && (*rm_im != Exact || o_im == Equal)
}

pub fn exhaustive_complex_float_triple_part_precs_and_rms_gen_var_1() -> It<(
    ComplexFloat,
    ComplexFloat,
    ComplexFloat,
    u64,
    u64,
    RoundingMode,
    RoundingMode,
)> {
    Box::new(
        exhaustive_pairs(
            exhaustive_triples_from_single(exhaustive_complex_floats()),
            exhaustive_pairs(
                exhaustive_pairs_from_single(exhaustive_positive_primitive_ints()),
                exhaustive_pairs_from_single(exhaustive_rounding_modes()),
            ),
        )
        .map(|((x, y, z), ((prec_re, prec_im), (rm_re, rm_im)))| {
            (x, y, z, prec_re, prec_im, rm_re, rm_im)
        })
        .filter(complex_float_add_mul_prec_round_valid),
    )
}

pub(crate) fn complex_float_add_mul_round_valid(
    (x, y, z, rm_re, rm_im): &(
        ComplexFloat,
        ComplexFloat,
        ComplexFloat,
        RoundingMode,
        RoundingMode,
    ),
) -> bool {
    if *rm_re != Exact && *rm_im != Exact {
        return true;
    }
    let (_, o_re, o_im) = x.add_mul_round_ref_ref_ref(y, z, Nearest, Nearest);
    (*rm_re != Exact || o_re == Equal) && (*rm_im != Exact || o_im == Equal)
}

pub fn exhaustive_complex_float_triple_rms_gen_var_1() -> It<(
    ComplexFloat,
    ComplexFloat,
    ComplexFloat,
    RoundingMode,
    RoundingMode,
)> {
    Box::new(
        exhaustive_pairs(
            exhaustive_triples_from_single(exhaustive_complex_floats()),
            exhaustive_pairs_from_single(exhaustive_rounding_modes()),
        )
        .map(|((x, y, z), (rm_re, rm_im))| (x, y, z, rm_re, rm_im))
        .filter(complex_float_add_mul_round_valid),
    )
}

pub(crate) fn complex_big_exponent_float_set_prec_round_valid(
    (x, prec_re, prec_im, rm_re, rm_im): &(
        ComplexBigExponentFloat,
        u64,
        u64,
        RoundingMode,
        RoundingMode,
    ),
) -> bool {
    let (_, o_re, o_im) = x.round_to_prec_ref(*prec_re, *prec_im);
    (*rm_re != Exact || o_re == Equal) && (*rm_im != Exact || o_im == Equal)
}

pub fn exhaustive_complex_big_exponent_float_part_precs_and_rms_gen_var_5() -> It<(
    ComplexBigExponentFloat,
    u64,
    u64,
    RoundingMode,
    RoundingMode,
)> {
    Box::new(
        exhaustive_pairs(
            exhaustive_complex_big_exponent_floats(),
            exhaustive_pairs(
                exhaustive_pairs_from_single(exhaustive_positive_primitive_ints()),
                exhaustive_pairs_from_single(exhaustive_rounding_modes()),
            ),
        )
        .map(|(x, ((prec_re, prec_im), (rm_re, rm_im)))| (x, prec_re, prec_im, rm_re, rm_im))
        .filter(complex_big_exponent_float_set_prec_round_valid),
    )
}

pub fn exhaustive_complex_big_exponent_float_vec_gen() -> It<Vec<ComplexBigExponentFloat>> {
    Box::new(exhaustive_vecs(exhaustive_complex_big_exponent_floats()))
}

pub fn exhaustive_complex_big_exponent_float_vec_gen_var_1() -> It<Vec<ComplexBigExponentFloat>> {
    Box::new(
        exhaustive_vecs(exhaustive_complex_big_exponent_floats()).filter(|xs| {
            xs.iter().all(|z| {
                big_exponent_float_exponent_is_small(&z.real)
                    && big_exponent_float_exponent_is_small(&z.imaginary)
            })
        }),
    )
}

pub fn exhaustive_complex_big_exponent_float_vec_part_precs_gen()
-> It<(Vec<ComplexBigExponentFloat>, u64, u64)> {
    Box::new(
        exhaustive_pairs(
            exhaustive_vecs(exhaustive_complex_big_exponent_floats()),
            exhaustive_pairs_from_single(exhaustive_positive_primitive_ints()),
        )
        .map(|(xs, (prec_re, prec_im))| (xs, prec_re, prec_im)),
    )
}

pub(crate) fn complex_big_exponent_float_sum_prec_round_valid(
    (xs, prec_re, prec_im, rm_re, rm_im): &(
        Vec<ComplexBigExponentFloat>,
        u64,
        u64,
        RoundingMode,
        RoundingMode,
    ),
) -> bool {
    if *rm_re != Exact && *rm_im != Exact {
        return true;
    }
    let (_, o_re, o_im) = ComplexBigExponentFloat::sum_prec(xs, *prec_re, *prec_im);
    (*rm_re != Exact || o_re == Equal) && (*rm_im != Exact || o_im == Equal)
}

pub fn exhaustive_complex_big_exponent_float_vec_part_precs_and_rms_gen_var_1() -> It<(
    Vec<ComplexBigExponentFloat>,
    u64,
    u64,
    RoundingMode,
    RoundingMode,
)> {
    Box::new(
        exhaustive_pairs(
            exhaustive_vecs(exhaustive_complex_big_exponent_floats()),
            exhaustive_pairs(
                exhaustive_pairs_from_single(exhaustive_positive_primitive_ints()),
                exhaustive_pairs_from_single(exhaustive_rounding_modes()),
            ),
        )
        .map(|(xs, ((prec_re, prec_im), (rm_re, rm_im)))| (xs, prec_re, prec_im, rm_re, rm_im))
        .filter(complex_big_exponent_float_sum_prec_round_valid),
    )
}

pub fn exhaustive_complex_big_exponent_float_vec_pair_gen()
-> It<(Vec<ComplexBigExponentFloat>, Vec<ComplexBigExponentFloat>)> {
    Box::new(
        exhaustive_vecs(exhaustive_pairs_from_single(
            exhaustive_complex_big_exponent_floats(),
        ))
        .map(|v| v.into_iter().unzip()),
    )
}

pub fn exhaustive_complex_big_exponent_float_vec_pair_gen_var_1()
-> It<(Vec<ComplexBigExponentFloat>, Vec<ComplexBigExponentFloat>)> {
    Box::new(
        exhaustive_vecs(exhaustive_pairs_from_single(
            exhaustive_complex_big_exponent_floats(),
        ))
        .map(|v| v.into_iter().unzip())
        .filter(
            |(xs, ys): &(Vec<ComplexBigExponentFloat>, Vec<ComplexBigExponentFloat>)| {
                xs.iter().chain(ys).all(|z| {
                    big_exponent_float_exponent_is_small(&z.real)
                        && big_exponent_float_exponent_is_small(&z.imaginary)
                })
            },
        ),
    )
}

pub fn exhaustive_complex_big_exponent_float_vec_pair_part_precs_gen() -> It<(
    Vec<ComplexBigExponentFloat>,
    Vec<ComplexBigExponentFloat>,
    u64,
    u64,
)> {
    Box::new(
        exhaustive_pairs(
            exhaustive_vecs(exhaustive_pairs_from_single(
                exhaustive_complex_big_exponent_floats(),
            ))
            .map(|v| v.into_iter().unzip()),
            exhaustive_pairs_from_single(exhaustive_positive_primitive_ints()),
        )
        .map(|((xs, ys), (prec_re, prec_im))| (xs, ys, prec_re, prec_im)),
    )
}

pub(crate) fn complex_big_exponent_float_dot_prec_round_valid(
    (xs, ys, prec_re, prec_im, rm_re, rm_im): &(
        Vec<ComplexBigExponentFloat>,
        Vec<ComplexBigExponentFloat>,
        u64,
        u64,
        RoundingMode,
        RoundingMode,
    ),
) -> bool {
    if *rm_re != Exact && *rm_im != Exact {
        return true;
    }
    let (_, o_re, o_im) = ComplexBigExponentFloat::dot_prec(xs, ys, *prec_re, *prec_im);
    (*rm_re != Exact || o_re == Equal) && (*rm_im != Exact || o_im == Equal)
}

pub fn exhaustive_complex_big_exponent_float_vec_pair_part_precs_and_rms_gen_var_1() -> It<(
    Vec<ComplexBigExponentFloat>,
    Vec<ComplexBigExponentFloat>,
    u64,
    u64,
    RoundingMode,
    RoundingMode,
)> {
    Box::new(
        exhaustive_pairs(
            exhaustive_vecs(exhaustive_pairs_from_single(
                exhaustive_complex_big_exponent_floats(),
            ))
            .map(|v| v.into_iter().unzip()),
            exhaustive_pairs(
                exhaustive_pairs_from_single(exhaustive_positive_primitive_ints()),
                exhaustive_pairs_from_single(exhaustive_rounding_modes()),
            ),
        )
        .map(|((xs, ys), ((prec_re, prec_im), (rm_re, rm_im)))| {
            (xs, ys, prec_re, prec_im, rm_re, rm_im)
        })
        .filter(complex_big_exponent_float_dot_prec_round_valid),
    )
}

pub fn exhaustive_complex_big_exponent_float_triple_gen_var_1() -> It<(
    ComplexBigExponentFloat,
    ComplexBigExponentFloat,
    ComplexBigExponentFloat,
)> {
    Box::new(
        exhaustive_triples_from_single(exhaustive_complex_big_exponent_floats()).filter(
            |(x, y, z)| {
                [x, y, z].into_iter().all(|z| {
                    big_exponent_float_exponent_is_small(&z.real)
                        && big_exponent_float_exponent_is_small(&z.imaginary)
                })
            },
        ),
    )
}

pub fn exhaustive_complex_big_exponent_float_triple_part_precs_gen() -> It<(
    ComplexBigExponentFloat,
    ComplexBigExponentFloat,
    ComplexBigExponentFloat,
    u64,
    u64,
)> {
    Box::new(
        exhaustive_pairs(
            exhaustive_triples_from_single(exhaustive_complex_big_exponent_floats()),
            exhaustive_pairs_from_single(exhaustive_positive_primitive_ints()),
        )
        .map(|((x, y, z), (prec_re, prec_im))| (x, y, z, prec_re, prec_im)),
    )
}

pub(crate) fn complex_big_exponent_float_add_mul_prec_round_valid(
    (x, y, z, prec_re, prec_im, rm_re, rm_im): &(
        ComplexBigExponentFloat,
        ComplexBigExponentFloat,
        ComplexBigExponentFloat,
        u64,
        u64,
        RoundingMode,
        RoundingMode,
    ),
) -> bool {
    if *rm_re != Exact && *rm_im != Exact {
        return true;
    }
    let (_, o_re, o_im) = x.add_mul_prec_ref_ref_ref(y, z, *prec_re, *prec_im);
    (*rm_re != Exact || o_re == Equal) && (*rm_im != Exact || o_im == Equal)
}

pub fn exhaustive_complex_big_exponent_float_triple_part_precs_and_rms_gen_var_1() -> It<(
    ComplexBigExponentFloat,
    ComplexBigExponentFloat,
    ComplexBigExponentFloat,
    u64,
    u64,
    RoundingMode,
    RoundingMode,
)> {
    Box::new(
        exhaustive_pairs(
            exhaustive_triples_from_single(exhaustive_complex_big_exponent_floats()),
            exhaustive_pairs(
                exhaustive_pairs_from_single(exhaustive_positive_primitive_ints()),
                exhaustive_pairs_from_single(exhaustive_rounding_modes()),
            ),
        )
        .map(|((x, y, z), ((prec_re, prec_im), (rm_re, rm_im)))| {
            (x, y, z, prec_re, prec_im, rm_re, rm_im)
        })
        .filter(complex_big_exponent_float_add_mul_prec_round_valid),
    )
}

pub(crate) fn complex_float_sqrt_prec_round_valid(
    (x, prec_re, prec_im, rm_re, rm_im): &(ComplexFloat, u64, u64, RoundingMode, RoundingMode),
) -> bool {
    if *rm_re != Exact && *rm_im != Exact {
        return true;
    }
    let (_, o_re, o_im) = x.sqrt_prec_ref(*prec_re, *prec_im);
    (*rm_re != Exact || o_re == Equal) && (*rm_im != Exact || o_im == Equal)
}

pub fn exhaustive_complex_float_part_precs_and_rms_gen_var_6()
-> It<(ComplexFloat, u64, u64, RoundingMode, RoundingMode)> {
    Box::new(
        exhaustive_pairs(
            exhaustive_complex_floats(),
            exhaustive_pairs(
                exhaustive_pairs_from_single(exhaustive_positive_primitive_ints()),
                exhaustive_pairs_from_single(exhaustive_rounding_modes()),
            ),
        )
        .map(|(x, ((prec_re, prec_im), (rm_re, rm_im)))| (x, prec_re, prec_im, rm_re, rm_im))
        .filter(complex_float_sqrt_prec_round_valid),
    )
}

pub(crate) fn complex_float_sqrt_round_valid(
    (x, rm_re, rm_im): &(ComplexFloat, RoundingMode, RoundingMode),
) -> bool {
    if *rm_re != Exact && *rm_im != Exact {
        return true;
    }
    let (_, o_re, o_im) = x.sqrt_round_ref(Nearest, Nearest);
    (*rm_re != Exact || o_re == Equal) && (*rm_im != Exact || o_im == Equal)
}

pub fn exhaustive_complex_float_rms_gen_var_5() -> It<(ComplexFloat, RoundingMode, RoundingMode)> {
    Box::new(
        exhaustive_pairs(
            exhaustive_complex_floats(),
            exhaustive_pairs_from_single(exhaustive_rounding_modes()),
        )
        .map(|(x, (rm_re, rm_im))| (x, rm_re, rm_im))
        .filter(complex_float_sqrt_round_valid),
    )
}

pub(crate) fn complex_big_exponent_float_sqrt_prec_round_valid(
    (x, prec_re, prec_im, rm_re, rm_im): &(
        ComplexBigExponentFloat,
        u64,
        u64,
        RoundingMode,
        RoundingMode,
    ),
) -> bool {
    if *rm_re != Exact && *rm_im != Exact {
        return true;
    }
    let (_, o_re, o_im) = x.sqrt_prec_ref(*prec_re, *prec_im);
    (*rm_re != Exact || o_re == Equal) && (*rm_im != Exact || o_im == Equal)
}

pub fn exhaustive_complex_big_exponent_float_part_precs_and_rms_gen_var_6() -> It<(
    ComplexBigExponentFloat,
    u64,
    u64,
    RoundingMode,
    RoundingMode,
)> {
    Box::new(
        exhaustive_pairs(
            exhaustive_complex_big_exponent_floats(),
            exhaustive_pairs(
                exhaustive_pairs_from_single(exhaustive_positive_primitive_ints()),
                exhaustive_pairs_from_single(exhaustive_rounding_modes()),
            ),
        )
        .map(|(x, ((prec_re, prec_im), (rm_re, rm_im)))| (x, prec_re, prec_im, rm_re, rm_im))
        .filter(complex_big_exponent_float_sqrt_prec_round_valid),
    )
}

pub(crate) fn complex_float_exp_prec_round_valid(
    (x, prec_re, prec_im, rm_re, rm_im): &(ComplexFloat, u64, u64, RoundingMode, RoundingMode),
) -> bool {
    if *rm_re != Exact && *rm_im != Exact {
        return true;
    }
    let (_, o_re, o_im) = x.exp_prec_ref(*prec_re, *prec_im);
    (*rm_re != Exact || o_re == Equal) && (*rm_im != Exact || o_im == Equal)
}

pub fn exhaustive_complex_float_part_precs_and_rms_gen_var_7()
-> It<(ComplexFloat, u64, u64, RoundingMode, RoundingMode)> {
    Box::new(
        exhaustive_pairs(
            exhaustive_complex_floats(),
            exhaustive_pairs(
                exhaustive_pairs_from_single(exhaustive_positive_primitive_ints()),
                exhaustive_pairs_from_single(exhaustive_rounding_modes()),
            ),
        )
        .map(|(x, ((prec_re, prec_im), (rm_re, rm_im)))| (x, prec_re, prec_im, rm_re, rm_im))
        .filter(complex_float_exp_prec_round_valid),
    )
}

pub(crate) fn complex_float_exp_round_valid(
    (x, rm_re, rm_im): &(ComplexFloat, RoundingMode, RoundingMode),
) -> bool {
    if *rm_re != Exact && *rm_im != Exact {
        return true;
    }
    let (_, o_re, o_im) = x.exp_round_ref(Nearest, Nearest);
    (*rm_re != Exact || o_re == Equal) && (*rm_im != Exact || o_im == Equal)
}

pub fn exhaustive_complex_float_rms_gen_var_6() -> It<(ComplexFloat, RoundingMode, RoundingMode)> {
    Box::new(
        exhaustive_pairs(
            exhaustive_complex_floats(),
            exhaustive_pairs_from_single(exhaustive_rounding_modes()),
        )
        .map(|(x, (rm_re, rm_im))| (x, rm_re, rm_im))
        .filter(complex_float_exp_round_valid),
    )
}

pub(crate) fn complex_big_exponent_float_exp_prec_round_valid(
    (x, prec_re, prec_im, rm_re, rm_im): &(
        ComplexBigExponentFloat,
        u64,
        u64,
        RoundingMode,
        RoundingMode,
    ),
) -> bool {
    if !big_exponent_float_exponential_argument_is_small(&x.real)
        || !big_exponent_float_trig_argument_is_small(&x.imaginary)
    {
        return false;
    }
    if *rm_re != Exact && *rm_im != Exact {
        return true;
    }
    let (_, o_re, o_im) = x.exp_prec_ref(*prec_re, *prec_im);
    (*rm_re != Exact || o_re == Equal) && (*rm_im != Exact || o_im == Equal)
}

pub fn exhaustive_complex_big_exponent_float_part_precs_and_rms_gen_var_7() -> It<(
    ComplexBigExponentFloat,
    u64,
    u64,
    RoundingMode,
    RoundingMode,
)> {
    Box::new(
        exhaustive_pairs(
            exhaustive_complex_big_exponent_floats(),
            exhaustive_pairs(
                exhaustive_pairs_from_single(exhaustive_positive_primitive_ints()),
                exhaustive_pairs_from_single(exhaustive_rounding_modes()),
            ),
        )
        .map(|(x, ((prec_re, prec_im), (rm_re, rm_im)))| (x, prec_re, prec_im, rm_re, rm_im))
        .filter(complex_big_exponent_float_exp_prec_round_valid),
    )
}

pub fn exhaustive_complex_big_exponent_float_part_precs_gen_var_1()
-> It<(ComplexBigExponentFloat, u64, u64)> {
    Box::new(
        exhaustive_pairs(
            exhaustive_complex_big_exponent_floats(),
            exhaustive_pairs_from_single(exhaustive_positive_primitive_ints()),
        )
        .map(|(x, (prec_re, prec_im))| (x, prec_re, prec_im))
        .filter(|(x, _, _)| {
            big_exponent_float_exponential_argument_is_small(&x.real)
                && big_exponent_float_trig_argument_is_small(&x.imaginary)
        }),
    )
}

pub fn exhaustive_gaussian_rational_unsigned_pair_gen_var_1() -> It<(GaussianRational, u64)> {
    Box::new(exhaustive_pairs(
        exhaustive_gaussian_rationals(),
        exhaustive_positive_primitive_ints(),
    ))
}

pub fn exhaustive_gaussian_rational_unsigned_unsigned_triple_gen_var_1()
-> It<(GaussianRational, u64, u64)> {
    Box::new(
        exhaustive_pairs(
            exhaustive_pairs(exhaustive_gaussian_rationals(), exhaustive_unsigneds()),
            exhaustive_positive_primitive_ints(),
        )
        .map(|((x, u), prec)| (x, u, prec)),
    )
}

pub fn exhaustive_gaussian_rational_period_part_precs_gen() -> It<(GaussianRational, u64, u64, u64)>
{
    Box::new(
        exhaustive_pairs(
            exhaustive_pairs(exhaustive_gaussian_rationals(), exhaustive_unsigneds()),
            exhaustive_pairs_from_single(exhaustive_positive_primitive_ints()),
        )
        .map(|((x, u), (p, q))| (x, u, p, q)),
    )
}

pub fn exhaustive_rational_pair_part_precs_gen() -> It<(Rational, Rational, u64, u64)> {
    Box::new(
        exhaustive_pairs(
            exhaustive_pairs_from_single(exhaustive_rationals()),
            exhaustive_pairs_from_single(exhaustive_positive_primitive_ints()),
        )
        .map(|((r, theta), (p, q))| (r, theta, p, q)),
    )
}

pub fn exhaustive_rational_pair_period_part_precs_gen() -> It<(Rational, Rational, u64, u64, u64)> {
    Box::new(
        exhaustive_pairs(
            exhaustive_pairs(
                exhaustive_pairs_from_single(exhaustive_rationals()),
                exhaustive_unsigneds(),
            ),
            exhaustive_pairs_from_single(exhaustive_positive_primitive_ints()),
        )
        .map(|(((r, theta), u), (p, q))| (r, theta, u, p, q)),
    )
}

pub(crate) fn abs_gaussian_rational_prec_round_valid(
    (x, prec, rm): &(GaussianRational, u64, RoundingMode),
) -> bool {
    *rm != Exact || ComplexBigExponentFloat::abs_gaussian_rational_prec_ref(x, *prec).1 == Equal
}

pub fn exhaustive_gaussian_rational_unsigned_rounding_mode_triple_gen_var_1()
-> It<(GaussianRational, u64, RoundingMode)> {
    Box::new(
        exhaustive_pairs(
            exhaustive_gaussian_rationals(),
            exhaustive_pairs(
                exhaustive_positive_primitive_ints(),
                exhaustive_rounding_modes(),
            ),
        )
        .map(|(x, (prec, rm))| (x, prec, rm))
        .filter(abs_gaussian_rational_prec_round_valid),
    )
}

pub(crate) fn arg_gaussian_rational_prec_round_valid(
    (x, prec, rm): &(GaussianRational, u64, RoundingMode),
) -> bool {
    *rm != Exact || ComplexBigExponentFloat::arg_gaussian_rational_prec_ref(x, *prec).1 == Equal
}

pub fn exhaustive_gaussian_rational_unsigned_rounding_mode_triple_gen_var_2()
-> It<(GaussianRational, u64, RoundingMode)> {
    Box::new(
        exhaustive_pairs(
            exhaustive_gaussian_rationals(),
            exhaustive_pairs(
                exhaustive_positive_primitive_ints(),
                exhaustive_rounding_modes(),
            ),
        )
        .map(|(x, (prec, rm))| (x, prec, rm))
        .filter(arg_gaussian_rational_prec_round_valid),
    )
}

pub(crate) fn arg_pi_gaussian_rational_prec_round_valid(
    (x, prec, rm): &(GaussianRational, u64, RoundingMode),
) -> bool {
    *rm != Exact || ComplexBigExponentFloat::arg_pi_gaussian_rational_prec_ref(x, *prec).1 == Equal
}

pub fn exhaustive_gaussian_rational_unsigned_rounding_mode_triple_gen_var_3()
-> It<(GaussianRational, u64, RoundingMode)> {
    Box::new(
        exhaustive_pairs(
            exhaustive_gaussian_rationals(),
            exhaustive_pairs(
                exhaustive_positive_primitive_ints(),
                exhaustive_rounding_modes(),
            ),
        )
        .map(|(x, (prec, rm))| (x, prec, rm))
        .filter(arg_pi_gaussian_rational_prec_round_valid),
    )
}

pub(crate) fn arg_with_period_gaussian_rational_prec_round_valid(
    (x, u, prec, rm): &(GaussianRational, u64, u64, RoundingMode),
) -> bool {
    *rm != Exact
        || ComplexBigExponentFloat::arg_with_period_gaussian_rational_prec_ref(x, *u, *prec).1
            == Equal
}

pub fn exhaustive_gaussian_rational_unsigned_unsigned_rounding_mode_quadruple_gen_var_1()
-> It<(GaussianRational, u64, u64, RoundingMode)> {
    Box::new(
        exhaustive_pairs(
            exhaustive_pairs(exhaustive_gaussian_rationals(), exhaustive_unsigneds()),
            exhaustive_pairs(
                exhaustive_positive_primitive_ints(),
                exhaustive_rounding_modes(),
            ),
        )
        .map(|((x, u), (prec, rm))| (x, u, prec, rm))
        .filter(arg_with_period_gaussian_rational_prec_round_valid),
    )
}

pub(crate) fn polar_form_gaussian_rational_prec_round_valid(
    (x, p, q, rm_1, rm_2): &(GaussianRational, u64, u64, RoundingMode, RoundingMode),
) -> bool {
    if *rm_1 != Exact && *rm_2 != Exact {
        return true;
    }
    let (.., o_1, o_2) = ComplexBigExponentFloat::polar_form_gaussian_rational_prec_ref(x, *p, *q);
    (*rm_1 != Exact || o_1 == Equal) && (*rm_2 != Exact || o_2 == Equal)
}

pub fn exhaustive_gaussian_rational_part_precs_and_rms_gen_var_1()
-> It<(GaussianRational, u64, u64, RoundingMode, RoundingMode)> {
    Box::new(
        exhaustive_pairs(
            exhaustive_gaussian_rationals(),
            exhaustive_pairs(
                exhaustive_pairs_from_single(exhaustive_positive_primitive_ints()),
                exhaustive_pairs_from_single(exhaustive_rounding_modes()),
            ),
        )
        .map(|(x, ((p, q), (rm_1, rm_2)))| (x, p, q, rm_1, rm_2))
        .filter(polar_form_gaussian_rational_prec_round_valid),
    )
}

pub(crate) fn polar_form_pi_gaussian_rational_prec_round_valid(
    (x, p, q, rm_1, rm_2): &(GaussianRational, u64, u64, RoundingMode, RoundingMode),
) -> bool {
    if *rm_1 != Exact && *rm_2 != Exact {
        return true;
    }
    let (.., o_1, o_2) =
        ComplexBigExponentFloat::polar_form_pi_gaussian_rational_prec_ref(x, *p, *q);
    (*rm_1 != Exact || o_1 == Equal) && (*rm_2 != Exact || o_2 == Equal)
}

pub fn exhaustive_gaussian_rational_part_precs_and_rms_gen_var_2()
-> It<(GaussianRational, u64, u64, RoundingMode, RoundingMode)> {
    Box::new(
        exhaustive_pairs(
            exhaustive_gaussian_rationals(),
            exhaustive_pairs(
                exhaustive_pairs_from_single(exhaustive_positive_primitive_ints()),
                exhaustive_pairs_from_single(exhaustive_rounding_modes()),
            ),
        )
        .map(|(x, ((p, q), (rm_1, rm_2)))| (x, p, q, rm_1, rm_2))
        .filter(polar_form_pi_gaussian_rational_prec_round_valid),
    )
}

pub(crate) fn polar_form_with_period_gaussian_rational_prec_round_valid(
    (x, u, p, q, rm_1, rm_2): &(GaussianRational, u64, u64, u64, RoundingMode, RoundingMode),
) -> bool {
    if *rm_1 != Exact && *rm_2 != Exact {
        return true;
    }
    let (.., o_1, o_2) =
        ComplexBigExponentFloat::polar_form_with_period_gaussian_rational_prec_ref(x, *u, *p, *q);
    (*rm_1 != Exact || o_1 == Equal) && (*rm_2 != Exact || o_2 == Equal)
}

pub fn exhaustive_gaussian_rational_period_part_precs_and_rms_gen()
-> It<(GaussianRational, u64, u64, u64, RoundingMode, RoundingMode)> {
    Box::new(
        exhaustive_pairs(
            exhaustive_pairs(exhaustive_gaussian_rationals(), exhaustive_unsigneds()),
            exhaustive_pairs(
                exhaustive_pairs_from_single(exhaustive_positive_primitive_ints()),
                exhaustive_pairs_from_single(exhaustive_rounding_modes()),
            ),
        )
        .map(|((x, u), ((p, q), (rm_1, rm_2)))| (x, u, p, q, rm_1, rm_2))
        .filter(polar_form_with_period_gaussian_rational_prec_round_valid),
    )
}

pub(crate) fn sqrt_gaussian_rational_prec_round_valid(
    (x, p, q, rm_1, rm_2): &(GaussianRational, u64, u64, RoundingMode, RoundingMode),
) -> bool {
    if *rm_1 != Exact && *rm_2 != Exact {
        return true;
    }
    let (.., o_1, o_2) = ComplexBigExponentFloat::sqrt_gaussian_rational_prec_ref(x, *p, *q);
    (*rm_1 != Exact || o_1 == Equal) && (*rm_2 != Exact || o_2 == Equal)
}

pub fn exhaustive_gaussian_rational_part_precs_and_rms_gen_var_3()
-> It<(GaussianRational, u64, u64, RoundingMode, RoundingMode)> {
    Box::new(
        exhaustive_pairs(
            exhaustive_gaussian_rationals(),
            exhaustive_pairs(
                exhaustive_pairs_from_single(exhaustive_positive_primitive_ints()),
                exhaustive_pairs_from_single(exhaustive_rounding_modes()),
            ),
        )
        .map(|(x, ((p, q), (rm_1, rm_2)))| (x, p, q, rm_1, rm_2))
        .filter(sqrt_gaussian_rational_prec_round_valid),
    )
}

pub(crate) fn exp_gaussian_rational_prec_round_valid(
    (x, p, q, rm_1, rm_2): &(GaussianRational, u64, u64, RoundingMode, RoundingMode),
) -> bool {
    if *rm_1 != Exact && *rm_2 != Exact {
        return true;
    }
    let (.., o_1, o_2) = ComplexBigExponentFloat::exp_gaussian_rational_prec_ref(x, *p, *q);
    (*rm_1 != Exact || o_1 == Equal) && (*rm_2 != Exact || o_2 == Equal)
}

pub fn exhaustive_gaussian_rational_part_precs_and_rms_gen_var_4()
-> It<(GaussianRational, u64, u64, RoundingMode, RoundingMode)> {
    Box::new(
        exhaustive_pairs(
            exhaustive_gaussian_rationals(),
            exhaustive_pairs(
                exhaustive_pairs_from_single(exhaustive_positive_primitive_ints()),
                exhaustive_pairs_from_single(exhaustive_rounding_modes()),
            ),
        )
        .map(|(x, ((p, q), (rm_1, rm_2)))| (x, p, q, rm_1, rm_2))
        .filter(exp_gaussian_rational_prec_round_valid),
    )
}

pub(crate) fn from_polar_form_rational_prec_round_valid(
    (r, theta, p, q, rm_1, rm_2): &(Rational, Rational, u64, u64, RoundingMode, RoundingMode),
) -> bool {
    if *rm_1 != Exact && *rm_2 != Exact {
        return true;
    }
    let (.., o_1, o_2) =
        ComplexBigExponentFloat::from_polar_form_rational_prec_ref(r, theta, *p, *q);
    (*rm_1 != Exact || o_1 == Equal) && (*rm_2 != Exact || o_2 == Equal)
}

pub fn exhaustive_rational_pair_part_precs_and_rms_gen_var_1()
-> It<(Rational, Rational, u64, u64, RoundingMode, RoundingMode)> {
    Box::new(
        exhaustive_pairs(
            exhaustive_pairs_from_single(exhaustive_rationals()),
            exhaustive_pairs(
                exhaustive_pairs_from_single(exhaustive_positive_primitive_ints()),
                exhaustive_pairs_from_single(exhaustive_rounding_modes()),
            ),
        )
        .map(|((r, theta), ((p, q), (rm_1, rm_2)))| (r, theta, p, q, rm_1, rm_2))
        .filter(from_polar_form_rational_prec_round_valid),
    )
}

pub(crate) fn from_polar_form_pi_rational_prec_round_valid(
    (r, theta, p, q, rm_1, rm_2): &(Rational, Rational, u64, u64, RoundingMode, RoundingMode),
) -> bool {
    if *rm_1 != Exact && *rm_2 != Exact {
        return true;
    }
    let (.., o_1, o_2) =
        ComplexBigExponentFloat::from_polar_form_pi_rational_prec_ref(r, theta, *p, *q);
    (*rm_1 != Exact || o_1 == Equal) && (*rm_2 != Exact || o_2 == Equal)
}

pub fn exhaustive_rational_pair_part_precs_and_rms_gen_var_2()
-> It<(Rational, Rational, u64, u64, RoundingMode, RoundingMode)> {
    Box::new(
        exhaustive_pairs(
            exhaustive_pairs_from_single(exhaustive_rationals()),
            exhaustive_pairs(
                exhaustive_pairs_from_single(exhaustive_positive_primitive_ints()),
                exhaustive_pairs_from_single(exhaustive_rounding_modes()),
            ),
        )
        .map(|((r, theta), ((p, q), (rm_1, rm_2)))| (r, theta, p, q, rm_1, rm_2))
        .filter(from_polar_form_pi_rational_prec_round_valid),
    )
}

pub(crate) fn from_polar_form_with_period_rational_prec_round_valid(
    (r, theta, u, p, q, rm_1, rm_2): &(
        Rational,
        Rational,
        u64,
        u64,
        u64,
        RoundingMode,
        RoundingMode,
    ),
) -> bool {
    if *rm_1 != Exact && *rm_2 != Exact {
        return true;
    }
    let (.., o_1, o_2) = ComplexBigExponentFloat::from_polar_form_with_period_rational_prec_ref(
        r, theta, *u, *p, *q,
    );
    (*rm_1 != Exact || o_1 == Equal) && (*rm_2 != Exact || o_2 == Equal)
}

pub fn exhaustive_rational_pair_period_part_precs_and_rms_gen() -> It<(
    Rational,
    Rational,
    u64,
    u64,
    u64,
    RoundingMode,
    RoundingMode,
)> {
    Box::new(
        exhaustive_pairs(
            exhaustive_pairs(
                exhaustive_pairs_from_single(exhaustive_rationals()),
                exhaustive_unsigneds(),
            ),
            exhaustive_pairs(
                exhaustive_pairs_from_single(exhaustive_positive_primitive_ints()),
                exhaustive_pairs_from_single(exhaustive_rounding_modes()),
            ),
        )
        .map(|(((r, theta), u), ((p, q), (rm_1, rm_2)))| (r, theta, u, p, q, rm_1, rm_2))
        .filter(from_polar_form_with_period_rational_prec_round_valid),
    )
}

pub(crate) fn complex_float_sub_mul_prec_round_valid(
    (x, y, z, prec_re, prec_im, rm_re, rm_im): &(
        ComplexFloat,
        ComplexFloat,
        ComplexFloat,
        u64,
        u64,
        RoundingMode,
        RoundingMode,
    ),
) -> bool {
    if *rm_re != Exact && *rm_im != Exact {
        return true;
    }
    let (_, o_re, o_im) = x.sub_mul_prec_ref_ref_ref(y, z, *prec_re, *prec_im);
    (*rm_re != Exact || o_re == Equal) && (*rm_im != Exact || o_im == Equal)
}

pub fn exhaustive_complex_float_triple_part_precs_and_rms_gen_var_2() -> It<(
    ComplexFloat,
    ComplexFloat,
    ComplexFloat,
    u64,
    u64,
    RoundingMode,
    RoundingMode,
)> {
    Box::new(
        exhaustive_pairs(
            exhaustive_triples_from_single(exhaustive_complex_floats()),
            exhaustive_pairs(
                exhaustive_pairs_from_single(exhaustive_positive_primitive_ints()),
                exhaustive_pairs_from_single(exhaustive_rounding_modes()),
            ),
        )
        .map(|((x, y, z), ((prec_re, prec_im), (rm_re, rm_im)))| {
            (x, y, z, prec_re, prec_im, rm_re, rm_im)
        })
        .filter(complex_float_sub_mul_prec_round_valid),
    )
}

pub(crate) fn complex_float_sub_mul_round_valid(
    (x, y, z, rm_re, rm_im): &(
        ComplexFloat,
        ComplexFloat,
        ComplexFloat,
        RoundingMode,
        RoundingMode,
    ),
) -> bool {
    if *rm_re != Exact && *rm_im != Exact {
        return true;
    }
    let (_, o_re, o_im) = x.sub_mul_round_ref_ref_ref(y, z, Nearest, Nearest);
    (*rm_re != Exact || o_re == Equal) && (*rm_im != Exact || o_im == Equal)
}

pub fn exhaustive_complex_float_triple_rms_gen_var_2() -> It<(
    ComplexFloat,
    ComplexFloat,
    ComplexFloat,
    RoundingMode,
    RoundingMode,
)> {
    Box::new(
        exhaustive_pairs(
            exhaustive_triples_from_single(exhaustive_complex_floats()),
            exhaustive_pairs_from_single(exhaustive_rounding_modes()),
        )
        .map(|((x, y, z), (rm_re, rm_im))| (x, y, z, rm_re, rm_im))
        .filter(complex_float_sub_mul_round_valid),
    )
}

pub fn exhaustive_complex_float_quadruple_gen()
-> It<(ComplexFloat, ComplexFloat, ComplexFloat, ComplexFloat)> {
    Box::new(exhaustive_quadruples_from_single(
        exhaustive_complex_floats(),
    ))
}

pub fn exhaustive_complex_float_quadruple_part_precs_gen() -> It<(
    ComplexFloat,
    ComplexFloat,
    ComplexFloat,
    ComplexFloat,
    u64,
    u64,
)> {
    Box::new(
        exhaustive_pairs(
            exhaustive_quadruples_from_single(exhaustive_complex_floats()),
            exhaustive_pairs_from_single(exhaustive_positive_primitive_ints()),
        )
        .map(|((x, y, z, w), (prec_re, prec_im))| (x, y, z, w, prec_re, prec_im)),
    )
}

pub(crate) fn complex_float_mul_add_mul_prec_round_valid(
    (x, y, z, w, prec_re, prec_im, rm_re, rm_im): &(
        ComplexFloat,
        ComplexFloat,
        ComplexFloat,
        ComplexFloat,
        u64,
        u64,
        RoundingMode,
        RoundingMode,
    ),
) -> bool {
    if *rm_re != Exact && *rm_im != Exact {
        return true;
    }
    let (_, o_re, o_im) = x.mul_add_mul_prec_ref_ref_ref_ref(y, z, w, *prec_re, *prec_im);
    (*rm_re != Exact || o_re == Equal) && (*rm_im != Exact || o_im == Equal)
}

pub fn exhaustive_complex_float_quadruple_part_precs_and_rms_gen_var_1() -> It<(
    ComplexFloat,
    ComplexFloat,
    ComplexFloat,
    ComplexFloat,
    u64,
    u64,
    RoundingMode,
    RoundingMode,
)> {
    Box::new(
        exhaustive_pairs(
            exhaustive_quadruples_from_single(exhaustive_complex_floats()),
            exhaustive_pairs(
                exhaustive_pairs_from_single(exhaustive_positive_primitive_ints()),
                exhaustive_pairs_from_single(exhaustive_rounding_modes()),
            ),
        )
        .map(|((x, y, z, w), ((prec_re, prec_im), (rm_re, rm_im)))| {
            (x, y, z, w, prec_re, prec_im, rm_re, rm_im)
        })
        .filter(complex_float_mul_add_mul_prec_round_valid),
    )
}

pub(crate) fn complex_float_mul_add_mul_round_valid(
    (x, y, z, w, rm_re, rm_im): &(
        ComplexFloat,
        ComplexFloat,
        ComplexFloat,
        ComplexFloat,
        RoundingMode,
        RoundingMode,
    ),
) -> bool {
    if *rm_re != Exact && *rm_im != Exact {
        return true;
    }
    let (_, o_re, o_im) = x.mul_add_mul_round_ref_ref_ref_ref(y, z, w, Nearest, Nearest);
    (*rm_re != Exact || o_re == Equal) && (*rm_im != Exact || o_im == Equal)
}

pub fn exhaustive_complex_float_quadruple_rms_gen_var_1() -> It<(
    ComplexFloat,
    ComplexFloat,
    ComplexFloat,
    ComplexFloat,
    RoundingMode,
    RoundingMode,
)> {
    Box::new(
        exhaustive_pairs(
            exhaustive_quadruples_from_single(exhaustive_complex_floats()),
            exhaustive_pairs_from_single(exhaustive_rounding_modes()),
        )
        .map(|((x, y, z, w), (rm_re, rm_im))| (x, y, z, w, rm_re, rm_im))
        .filter(complex_float_mul_add_mul_round_valid),
    )
}

pub(crate) fn complex_float_mul_sub_mul_prec_round_valid(
    (x, y, z, w, prec_re, prec_im, rm_re, rm_im): &(
        ComplexFloat,
        ComplexFloat,
        ComplexFloat,
        ComplexFloat,
        u64,
        u64,
        RoundingMode,
        RoundingMode,
    ),
) -> bool {
    if *rm_re != Exact && *rm_im != Exact {
        return true;
    }
    let (_, o_re, o_im) = x.mul_sub_mul_prec_ref_ref_ref_ref(y, z, w, *prec_re, *prec_im);
    (*rm_re != Exact || o_re == Equal) && (*rm_im != Exact || o_im == Equal)
}

pub fn exhaustive_complex_float_quadruple_part_precs_and_rms_gen_var_2() -> It<(
    ComplexFloat,
    ComplexFloat,
    ComplexFloat,
    ComplexFloat,
    u64,
    u64,
    RoundingMode,
    RoundingMode,
)> {
    Box::new(
        exhaustive_pairs(
            exhaustive_quadruples_from_single(exhaustive_complex_floats()),
            exhaustive_pairs(
                exhaustive_pairs_from_single(exhaustive_positive_primitive_ints()),
                exhaustive_pairs_from_single(exhaustive_rounding_modes()),
            ),
        )
        .map(|((x, y, z, w), ((prec_re, prec_im), (rm_re, rm_im)))| {
            (x, y, z, w, prec_re, prec_im, rm_re, rm_im)
        })
        .filter(complex_float_mul_sub_mul_prec_round_valid),
    )
}

pub(crate) fn complex_float_mul_sub_mul_round_valid(
    (x, y, z, w, rm_re, rm_im): &(
        ComplexFloat,
        ComplexFloat,
        ComplexFloat,
        ComplexFloat,
        RoundingMode,
        RoundingMode,
    ),
) -> bool {
    if *rm_re != Exact && *rm_im != Exact {
        return true;
    }
    let (_, o_re, o_im) = x.mul_sub_mul_round_ref_ref_ref_ref(y, z, w, Nearest, Nearest);
    (*rm_re != Exact || o_re == Equal) && (*rm_im != Exact || o_im == Equal)
}

pub fn exhaustive_complex_float_quadruple_rms_gen_var_2() -> It<(
    ComplexFloat,
    ComplexFloat,
    ComplexFloat,
    ComplexFloat,
    RoundingMode,
    RoundingMode,
)> {
    Box::new(
        exhaustive_pairs(
            exhaustive_quadruples_from_single(exhaustive_complex_floats()),
            exhaustive_pairs_from_single(exhaustive_rounding_modes()),
        )
        .map(|((x, y, z, w), (rm_re, rm_im))| (x, y, z, w, rm_re, rm_im))
        .filter(complex_float_mul_sub_mul_round_valid),
    )
}

pub(crate) fn complex_big_exponent_float_sub_mul_prec_round_valid(
    (x, y, z, prec_re, prec_im, rm_re, rm_im): &(
        ComplexBigExponentFloat,
        ComplexBigExponentFloat,
        ComplexBigExponentFloat,
        u64,
        u64,
        RoundingMode,
        RoundingMode,
    ),
) -> bool {
    if *rm_re != Exact && *rm_im != Exact {
        return true;
    }
    let (_, o_re, o_im) = x.sub_mul_prec_ref_ref_ref(y, z, *prec_re, *prec_im);
    (*rm_re != Exact || o_re == Equal) && (*rm_im != Exact || o_im == Equal)
}

pub fn exhaustive_complex_big_exponent_float_triple_part_precs_and_rms_gen_var_2() -> It<(
    ComplexBigExponentFloat,
    ComplexBigExponentFloat,
    ComplexBigExponentFloat,
    u64,
    u64,
    RoundingMode,
    RoundingMode,
)> {
    Box::new(
        exhaustive_pairs(
            exhaustive_triples_from_single(exhaustive_complex_big_exponent_floats()),
            exhaustive_pairs(
                exhaustive_pairs_from_single(exhaustive_positive_primitive_ints()),
                exhaustive_pairs_from_single(exhaustive_rounding_modes()),
            ),
        )
        .map(|((x, y, z), ((prec_re, prec_im), (rm_re, rm_im)))| {
            (x, y, z, prec_re, prec_im, rm_re, rm_im)
        })
        .filter(complex_big_exponent_float_sub_mul_prec_round_valid),
    )
}

pub fn exhaustive_complex_big_exponent_float_quadruple_gen() -> It<(
    ComplexBigExponentFloat,
    ComplexBigExponentFloat,
    ComplexBigExponentFloat,
    ComplexBigExponentFloat,
)> {
    Box::new(exhaustive_quadruples_from_single(
        exhaustive_complex_big_exponent_floats(),
    ))
}

pub fn exhaustive_complex_big_exponent_float_quadruple_gen_var_1() -> It<(
    ComplexBigExponentFloat,
    ComplexBigExponentFloat,
    ComplexBigExponentFloat,
    ComplexBigExponentFloat,
)> {
    Box::new(
        exhaustive_quadruples_from_single(exhaustive_complex_big_exponent_floats()).filter(
            |(x, y, z, w)| {
                [x, y, z, w].into_iter().all(|z| {
                    big_exponent_float_exponent_is_small(&z.real)
                        && big_exponent_float_exponent_is_small(&z.imaginary)
                })
            },
        ),
    )
}

pub fn exhaustive_complex_big_exponent_float_quadruple_part_precs_gen() -> It<(
    ComplexBigExponentFloat,
    ComplexBigExponentFloat,
    ComplexBigExponentFloat,
    ComplexBigExponentFloat,
    u64,
    u64,
)> {
    Box::new(
        exhaustive_pairs(
            exhaustive_quadruples_from_single(exhaustive_complex_big_exponent_floats()),
            exhaustive_pairs_from_single(exhaustive_positive_primitive_ints()),
        )
        .map(|((x, y, z, w), (prec_re, prec_im))| (x, y, z, w, prec_re, prec_im)),
    )
}

pub(crate) fn complex_big_exponent_float_mul_add_mul_prec_round_valid(
    (x, y, z, w, prec_re, prec_im, rm_re, rm_im): &(
        ComplexBigExponentFloat,
        ComplexBigExponentFloat,
        ComplexBigExponentFloat,
        ComplexBigExponentFloat,
        u64,
        u64,
        RoundingMode,
        RoundingMode,
    ),
) -> bool {
    if *rm_re != Exact && *rm_im != Exact {
        return true;
    }
    let (_, o_re, o_im) = x.mul_add_mul_prec_ref_ref_ref_ref(y, z, w, *prec_re, *prec_im);
    (*rm_re != Exact || o_re == Equal) && (*rm_im != Exact || o_im == Equal)
}

pub fn exhaustive_complex_big_exponent_float_quadruple_part_precs_and_rms_gen_var_1() -> It<(
    ComplexBigExponentFloat,
    ComplexBigExponentFloat,
    ComplexBigExponentFloat,
    ComplexBigExponentFloat,
    u64,
    u64,
    RoundingMode,
    RoundingMode,
)> {
    Box::new(
        exhaustive_pairs(
            exhaustive_quadruples_from_single(exhaustive_complex_big_exponent_floats()),
            exhaustive_pairs(
                exhaustive_pairs_from_single(exhaustive_positive_primitive_ints()),
                exhaustive_pairs_from_single(exhaustive_rounding_modes()),
            ),
        )
        .map(|((x, y, z, w), ((prec_re, prec_im), (rm_re, rm_im)))| {
            (x, y, z, w, prec_re, prec_im, rm_re, rm_im)
        })
        .filter(complex_big_exponent_float_mul_add_mul_prec_round_valid),
    )
}

pub(crate) fn complex_big_exponent_float_mul_sub_mul_prec_round_valid(
    (x, y, z, w, prec_re, prec_im, rm_re, rm_im): &(
        ComplexBigExponentFloat,
        ComplexBigExponentFloat,
        ComplexBigExponentFloat,
        ComplexBigExponentFloat,
        u64,
        u64,
        RoundingMode,
        RoundingMode,
    ),
) -> bool {
    if *rm_re != Exact && *rm_im != Exact {
        return true;
    }
    let (_, o_re, o_im) = x.mul_sub_mul_prec_ref_ref_ref_ref(y, z, w, *prec_re, *prec_im);
    (*rm_re != Exact || o_re == Equal) && (*rm_im != Exact || o_im == Equal)
}

pub fn exhaustive_complex_big_exponent_float_quadruple_part_precs_and_rms_gen_var_2() -> It<(
    ComplexBigExponentFloat,
    ComplexBigExponentFloat,
    ComplexBigExponentFloat,
    ComplexBigExponentFloat,
    u64,
    u64,
    RoundingMode,
    RoundingMode,
)> {
    Box::new(
        exhaustive_pairs(
            exhaustive_quadruples_from_single(exhaustive_complex_big_exponent_floats()),
            exhaustive_pairs(
                exhaustive_pairs_from_single(exhaustive_positive_primitive_ints()),
                exhaustive_pairs_from_single(exhaustive_rounding_modes()),
            ),
        )
        .map(|((x, y, z, w), ((prec_re, prec_im), (rm_re, rm_im)))| {
            (x, y, z, w, prec_re, prec_im, rm_re, rm_im)
        })
        .filter(complex_big_exponent_float_mul_sub_mul_prec_round_valid),
    )
}

pub fn exhaustive_complex_float_pair_gaussian_rational_triple_gen()
-> It<(ComplexFloat, ComplexFloat, GaussianRational)> {
    Box::new(exhaustive_triples_xxy(
        exhaustive_complex_floats(),
        exhaustive_gaussian_rationals(),
    ))
}

pub fn exhaustive_complex_float_pair_gaussian_rational_part_precs_gen()
-> It<(ComplexFloat, ComplexFloat, GaussianRational, u64, u64)> {
    Box::new(
        exhaustive_pairs(
            exhaustive_triples_xxy(exhaustive_complex_floats(), exhaustive_gaussian_rationals()),
            exhaustive_pairs_from_single(exhaustive_positive_primitive_ints()),
        )
        .map(|((x, y, z), (prec_re, prec_im))| (x, y, z, prec_re, prec_im)),
    )
}

pub(crate) fn complex_float_pair_gaussian_rational_add_mul_prec_round_valid(
    (x, y, z, prec_re, prec_im, rm_re, rm_im): &(
        ComplexFloat,
        ComplexFloat,
        GaussianRational,
        u64,
        u64,
        RoundingMode,
        RoundingMode,
    ),
) -> bool {
    if *rm_re != Exact && *rm_im != Exact {
        return true;
    }
    let (_, o_re, o_im) = x.add_mul_gaussian_rational_prec_ref_ref_ref(y, z, *prec_re, *prec_im);
    (*rm_re != Exact || o_re == Equal) && (*rm_im != Exact || o_im == Equal)
}

pub fn exhaustive_complex_float_pair_gaussian_rational_part_precs_and_rms_gen_var_1() -> It<(
    ComplexFloat,
    ComplexFloat,
    GaussianRational,
    u64,
    u64,
    RoundingMode,
    RoundingMode,
)> {
    Box::new(
        exhaustive_pairs(
            exhaustive_triples_xxy(exhaustive_complex_floats(), exhaustive_gaussian_rationals()),
            exhaustive_pairs(
                exhaustive_pairs_from_single(exhaustive_positive_primitive_ints()),
                exhaustive_pairs_from_single(exhaustive_rounding_modes()),
            ),
        )
        .map(|((x, y, z), ((prec_re, prec_im), (rm_re, rm_im)))| {
            (x, y, z, prec_re, prec_im, rm_re, rm_im)
        })
        .filter(complex_float_pair_gaussian_rational_add_mul_prec_round_valid),
    )
}

pub(crate) fn complex_float_pair_gaussian_rational_add_mul_round_valid(
    (x, y, z, rm_re, rm_im): &(
        ComplexFloat,
        ComplexFloat,
        GaussianRational,
        RoundingMode,
        RoundingMode,
    ),
) -> bool {
    if *rm_re != Exact && *rm_im != Exact {
        return true;
    }
    let (_, o_re, o_im) = x.add_mul_gaussian_rational_round_ref_ref_ref(y, z, Nearest, Nearest);
    (*rm_re != Exact || o_re == Equal) && (*rm_im != Exact || o_im == Equal)
}

pub fn exhaustive_complex_float_pair_gaussian_rational_rms_gen_var_1() -> It<(
    ComplexFloat,
    ComplexFloat,
    GaussianRational,
    RoundingMode,
    RoundingMode,
)> {
    Box::new(
        exhaustive_pairs(
            exhaustive_triples_xxy(exhaustive_complex_floats(), exhaustive_gaussian_rationals()),
            exhaustive_pairs_from_single(exhaustive_rounding_modes()),
        )
        .map(|((x, y, z), (rm_re, rm_im))| (x, y, z, rm_re, rm_im))
        .filter(complex_float_pair_gaussian_rational_add_mul_round_valid),
    )
}

pub(crate) fn complex_float_pair_gaussian_rational_sub_mul_prec_round_valid(
    (x, y, z, prec_re, prec_im, rm_re, rm_im): &(
        ComplexFloat,
        ComplexFloat,
        GaussianRational,
        u64,
        u64,
        RoundingMode,
        RoundingMode,
    ),
) -> bool {
    if *rm_re != Exact && *rm_im != Exact {
        return true;
    }
    let (_, o_re, o_im) = x.sub_mul_gaussian_rational_prec_ref_ref_ref(y, z, *prec_re, *prec_im);
    (*rm_re != Exact || o_re == Equal) && (*rm_im != Exact || o_im == Equal)
}

pub fn exhaustive_complex_float_pair_gaussian_rational_part_precs_and_rms_gen_var_2() -> It<(
    ComplexFloat,
    ComplexFloat,
    GaussianRational,
    u64,
    u64,
    RoundingMode,
    RoundingMode,
)> {
    Box::new(
        exhaustive_pairs(
            exhaustive_triples_xxy(exhaustive_complex_floats(), exhaustive_gaussian_rationals()),
            exhaustive_pairs(
                exhaustive_pairs_from_single(exhaustive_positive_primitive_ints()),
                exhaustive_pairs_from_single(exhaustive_rounding_modes()),
            ),
        )
        .map(|((x, y, z), ((prec_re, prec_im), (rm_re, rm_im)))| {
            (x, y, z, prec_re, prec_im, rm_re, rm_im)
        })
        .filter(complex_float_pair_gaussian_rational_sub_mul_prec_round_valid),
    )
}

pub(crate) fn complex_float_pair_gaussian_rational_sub_mul_round_valid(
    (x, y, z, rm_re, rm_im): &(
        ComplexFloat,
        ComplexFloat,
        GaussianRational,
        RoundingMode,
        RoundingMode,
    ),
) -> bool {
    if *rm_re != Exact && *rm_im != Exact {
        return true;
    }
    let (_, o_re, o_im) = x.sub_mul_gaussian_rational_round_ref_ref_ref(y, z, Nearest, Nearest);
    (*rm_re != Exact || o_re == Equal) && (*rm_im != Exact || o_im == Equal)
}

pub fn exhaustive_complex_float_pair_gaussian_rational_rms_gen_var_2() -> It<(
    ComplexFloat,
    ComplexFloat,
    GaussianRational,
    RoundingMode,
    RoundingMode,
)> {
    Box::new(
        exhaustive_pairs(
            exhaustive_triples_xxy(exhaustive_complex_floats(), exhaustive_gaussian_rationals()),
            exhaustive_pairs_from_single(exhaustive_rounding_modes()),
        )
        .map(|((x, y, z), (rm_re, rm_im))| (x, y, z, rm_re, rm_im))
        .filter(complex_float_pair_gaussian_rational_sub_mul_round_valid),
    )
}

pub fn exhaustive_complex_big_exponent_float_pair_gaussian_rational_part_precs_gen() -> It<(
    ComplexBigExponentFloat,
    ComplexBigExponentFloat,
    GaussianRational,
    u64,
    u64,
)> {
    Box::new(
        exhaustive_pairs(
            exhaustive_triples_xxy(
                exhaustive_complex_big_exponent_floats(),
                exhaustive_gaussian_rationals(),
            ),
            exhaustive_pairs_from_single(exhaustive_positive_primitive_ints()),
        )
        .map(|((x, y, z), (prec_re, prec_im))| (x, y, z, prec_re, prec_im)),
    )
}

pub(crate) fn complex_big_exponent_float_pair_gaussian_rational_add_mul_prec_round_valid(
    (x, y, z, prec_re, prec_im, rm_re, rm_im): &(
        ComplexBigExponentFloat,
        ComplexBigExponentFloat,
        GaussianRational,
        u64,
        u64,
        RoundingMode,
        RoundingMode,
    ),
) -> bool {
    if *rm_re != Exact && *rm_im != Exact {
        return true;
    }
    let (_, o_re, o_im) = x.add_mul_gaussian_rational_prec_ref_ref_ref(y, z, *prec_re, *prec_im);
    (*rm_re != Exact || o_re == Equal) && (*rm_im != Exact || o_im == Equal)
}

pub fn exhaustive_complex_big_exponent_float_pair_gaussian_rational_part_precs_and_rms_gen_var_1()
-> It<(
    ComplexBigExponentFloat,
    ComplexBigExponentFloat,
    GaussianRational,
    u64,
    u64,
    RoundingMode,
    RoundingMode,
)> {
    Box::new(
        exhaustive_pairs(
            exhaustive_triples_xxy(
                exhaustive_complex_big_exponent_floats(),
                exhaustive_gaussian_rationals(),
            ),
            exhaustive_pairs(
                exhaustive_pairs_from_single(exhaustive_positive_primitive_ints()),
                exhaustive_pairs_from_single(exhaustive_rounding_modes()),
            ),
        )
        .map(|((x, y, z), ((prec_re, prec_im), (rm_re, rm_im)))| {
            (x, y, z, prec_re, prec_im, rm_re, rm_im)
        })
        .filter(complex_big_exponent_float_pair_gaussian_rational_add_mul_prec_round_valid),
    )
}

pub(crate) fn complex_big_exponent_float_pair_gaussian_rational_sub_mul_prec_round_valid(
    (x, y, z, prec_re, prec_im, rm_re, rm_im): &(
        ComplexBigExponentFloat,
        ComplexBigExponentFloat,
        GaussianRational,
        u64,
        u64,
        RoundingMode,
        RoundingMode,
    ),
) -> bool {
    if *rm_re != Exact && *rm_im != Exact {
        return true;
    }
    let (_, o_re, o_im) = x.sub_mul_gaussian_rational_prec_ref_ref_ref(y, z, *prec_re, *prec_im);
    (*rm_re != Exact || o_re == Equal) && (*rm_im != Exact || o_im == Equal)
}

pub fn exhaustive_complex_big_exponent_float_pair_gaussian_rational_part_precs_and_rms_gen_var_2()
-> It<(
    ComplexBigExponentFloat,
    ComplexBigExponentFloat,
    GaussianRational,
    u64,
    u64,
    RoundingMode,
    RoundingMode,
)> {
    Box::new(
        exhaustive_pairs(
            exhaustive_triples_xxy(
                exhaustive_complex_big_exponent_floats(),
                exhaustive_gaussian_rationals(),
            ),
            exhaustive_pairs(
                exhaustive_pairs_from_single(exhaustive_positive_primitive_ints()),
                exhaustive_pairs_from_single(exhaustive_rounding_modes()),
            ),
        )
        .map(|((x, y, z), ((prec_re, prec_im), (rm_re, rm_im)))| {
            (x, y, z, prec_re, prec_im, rm_re, rm_im)
        })
        .filter(complex_big_exponent_float_pair_gaussian_rational_sub_mul_prec_round_valid),
    )
}

pub fn exhaustive_complex_float_triple_gaussian_rational_quadruple_gen()
-> It<(ComplexFloat, ComplexFloat, ComplexFloat, GaussianRational)> {
    Box::new(exhaustive_quadruples_xxxy(
        exhaustive_complex_floats(),
        exhaustive_gaussian_rationals(),
    ))
}

pub fn exhaustive_complex_float_triple_gaussian_rational_part_precs_gen() -> It<(
    ComplexFloat,
    ComplexFloat,
    ComplexFloat,
    GaussianRational,
    u64,
    u64,
)> {
    Box::new(
        exhaustive_pairs(
            exhaustive_quadruples_xxxy(
                exhaustive_complex_floats(),
                exhaustive_gaussian_rationals(),
            ),
            exhaustive_pairs_from_single(exhaustive_positive_primitive_ints()),
        )
        .map(|((x, y, z, w), (prec_re, prec_im))| (x, y, z, w, prec_re, prec_im)),
    )
}

pub(crate) fn complex_float_triple_gaussian_rational_mul_add_mul_prec_round_valid(
    (x, y, z, w, prec_re, prec_im, rm_re, rm_im): &(
        ComplexFloat,
        ComplexFloat,
        ComplexFloat,
        GaussianRational,
        u64,
        u64,
        RoundingMode,
        RoundingMode,
    ),
) -> bool {
    if *rm_re != Exact && *rm_im != Exact {
        return true;
    }
    let (_, o_re, o_im) =
        x.mul_add_mul_gaussian_rational_prec_ref_ref_ref_ref(y, z, w, *prec_re, *prec_im);
    (*rm_re != Exact || o_re == Equal) && (*rm_im != Exact || o_im == Equal)
}

pub fn exhaustive_complex_float_triple_gaussian_rational_part_precs_and_rms_gen_var_1() -> It<(
    ComplexFloat,
    ComplexFloat,
    ComplexFloat,
    GaussianRational,
    u64,
    u64,
    RoundingMode,
    RoundingMode,
)> {
    Box::new(
        exhaustive_pairs(
            exhaustive_quadruples_xxxy(
                exhaustive_complex_floats(),
                exhaustive_gaussian_rationals(),
            ),
            exhaustive_pairs(
                exhaustive_pairs_from_single(exhaustive_positive_primitive_ints()),
                exhaustive_pairs_from_single(exhaustive_rounding_modes()),
            ),
        )
        .map(|((x, y, z, w), ((prec_re, prec_im), (rm_re, rm_im)))| {
            (x, y, z, w, prec_re, prec_im, rm_re, rm_im)
        })
        .filter(complex_float_triple_gaussian_rational_mul_add_mul_prec_round_valid),
    )
}

pub(crate) fn complex_float_triple_gaussian_rational_mul_add_mul_round_valid(
    (x, y, z, w, rm_re, rm_im): &(
        ComplexFloat,
        ComplexFloat,
        ComplexFloat,
        GaussianRational,
        RoundingMode,
        RoundingMode,
    ),
) -> bool {
    if *rm_re != Exact && *rm_im != Exact {
        return true;
    }
    let (_, o_re, o_im) =
        x.mul_add_mul_gaussian_rational_round_ref_ref_ref_ref(y, z, w, Nearest, Nearest);
    (*rm_re != Exact || o_re == Equal) && (*rm_im != Exact || o_im == Equal)
}

pub fn exhaustive_complex_float_triple_gaussian_rational_rms_gen_var_1() -> It<(
    ComplexFloat,
    ComplexFloat,
    ComplexFloat,
    GaussianRational,
    RoundingMode,
    RoundingMode,
)> {
    Box::new(
        exhaustive_pairs(
            exhaustive_quadruples_xxxy(
                exhaustive_complex_floats(),
                exhaustive_gaussian_rationals(),
            ),
            exhaustive_pairs_from_single(exhaustive_rounding_modes()),
        )
        .map(|((x, y, z, w), (rm_re, rm_im))| (x, y, z, w, rm_re, rm_im))
        .filter(complex_float_triple_gaussian_rational_mul_add_mul_round_valid),
    )
}

pub(crate) fn complex_float_triple_gaussian_rational_mul_sub_mul_prec_round_valid(
    (x, y, z, w, prec_re, prec_im, rm_re, rm_im): &(
        ComplexFloat,
        ComplexFloat,
        ComplexFloat,
        GaussianRational,
        u64,
        u64,
        RoundingMode,
        RoundingMode,
    ),
) -> bool {
    if *rm_re != Exact && *rm_im != Exact {
        return true;
    }
    let (_, o_re, o_im) =
        x.mul_sub_mul_gaussian_rational_prec_ref_ref_ref_ref(y, z, w, *prec_re, *prec_im);
    (*rm_re != Exact || o_re == Equal) && (*rm_im != Exact || o_im == Equal)
}

pub fn exhaustive_complex_float_triple_gaussian_rational_part_precs_and_rms_gen_var_2() -> It<(
    ComplexFloat,
    ComplexFloat,
    ComplexFloat,
    GaussianRational,
    u64,
    u64,
    RoundingMode,
    RoundingMode,
)> {
    Box::new(
        exhaustive_pairs(
            exhaustive_quadruples_xxxy(
                exhaustive_complex_floats(),
                exhaustive_gaussian_rationals(),
            ),
            exhaustive_pairs(
                exhaustive_pairs_from_single(exhaustive_positive_primitive_ints()),
                exhaustive_pairs_from_single(exhaustive_rounding_modes()),
            ),
        )
        .map(|((x, y, z, w), ((prec_re, prec_im), (rm_re, rm_im)))| {
            (x, y, z, w, prec_re, prec_im, rm_re, rm_im)
        })
        .filter(complex_float_triple_gaussian_rational_mul_sub_mul_prec_round_valid),
    )
}

pub(crate) fn complex_float_triple_gaussian_rational_mul_sub_mul_round_valid(
    (x, y, z, w, rm_re, rm_im): &(
        ComplexFloat,
        ComplexFloat,
        ComplexFloat,
        GaussianRational,
        RoundingMode,
        RoundingMode,
    ),
) -> bool {
    if *rm_re != Exact && *rm_im != Exact {
        return true;
    }
    let (_, o_re, o_im) =
        x.mul_sub_mul_gaussian_rational_round_ref_ref_ref_ref(y, z, w, Nearest, Nearest);
    (*rm_re != Exact || o_re == Equal) && (*rm_im != Exact || o_im == Equal)
}

pub fn exhaustive_complex_float_triple_gaussian_rational_rms_gen_var_2() -> It<(
    ComplexFloat,
    ComplexFloat,
    ComplexFloat,
    GaussianRational,
    RoundingMode,
    RoundingMode,
)> {
    Box::new(
        exhaustive_pairs(
            exhaustive_quadruples_xxxy(
                exhaustive_complex_floats(),
                exhaustive_gaussian_rationals(),
            ),
            exhaustive_pairs_from_single(exhaustive_rounding_modes()),
        )
        .map(|((x, y, z, w), (rm_re, rm_im))| (x, y, z, w, rm_re, rm_im))
        .filter(complex_float_triple_gaussian_rational_mul_sub_mul_round_valid),
    )
}

pub fn exhaustive_complex_big_exponent_float_triple_gaussian_rational_part_precs_gen() -> It<(
    ComplexBigExponentFloat,
    ComplexBigExponentFloat,
    ComplexBigExponentFloat,
    GaussianRational,
    u64,
    u64,
)> {
    Box::new(
        exhaustive_pairs(
            exhaustive_quadruples_xxxy(
                exhaustive_complex_big_exponent_floats(),
                exhaustive_gaussian_rationals(),
            ),
            exhaustive_pairs_from_single(exhaustive_positive_primitive_ints()),
        )
        .map(|((x, y, z, w), (prec_re, prec_im))| (x, y, z, w, prec_re, prec_im)),
    )
}

pub(crate) fn complex_big_exponent_float_triple_gaussian_rational_mul_add_mul_prec_round_valid(
    (x, y, z, w, prec_re, prec_im, rm_re, rm_im): &(
        ComplexBigExponentFloat,
        ComplexBigExponentFloat,
        ComplexBigExponentFloat,
        GaussianRational,
        u64,
        u64,
        RoundingMode,
        RoundingMode,
    ),
) -> bool {
    if *rm_re != Exact && *rm_im != Exact {
        return true;
    }
    let (_, o_re, o_im) =
        x.mul_add_mul_gaussian_rational_prec_ref_ref_ref_ref(y, z, w, *prec_re, *prec_im);
    (*rm_re != Exact || o_re == Equal) && (*rm_im != Exact || o_im == Equal)
}

pub fn exhaustive_complex_big_exponent_float_triple_gaussian_rational_part_precs_and_rms_gen_var_1()
-> It<(
    ComplexBigExponentFloat,
    ComplexBigExponentFloat,
    ComplexBigExponentFloat,
    GaussianRational,
    u64,
    u64,
    RoundingMode,
    RoundingMode,
)> {
    Box::new(
        exhaustive_pairs(
            exhaustive_quadruples_xxxy(
                exhaustive_complex_big_exponent_floats(),
                exhaustive_gaussian_rationals(),
            ),
            exhaustive_pairs(
                exhaustive_pairs_from_single(exhaustive_positive_primitive_ints()),
                exhaustive_pairs_from_single(exhaustive_rounding_modes()),
            ),
        )
        .map(|((x, y, z, w), ((prec_re, prec_im), (rm_re, rm_im)))| {
            (x, y, z, w, prec_re, prec_im, rm_re, rm_im)
        })
        .filter(complex_big_exponent_float_triple_gaussian_rational_mul_add_mul_prec_round_valid),
    )
}

pub(crate) fn complex_big_exponent_float_triple_gaussian_rational_mul_sub_mul_prec_round_valid(
    (x, y, z, w, prec_re, prec_im, rm_re, rm_im): &(
        ComplexBigExponentFloat,
        ComplexBigExponentFloat,
        ComplexBigExponentFloat,
        GaussianRational,
        u64,
        u64,
        RoundingMode,
        RoundingMode,
    ),
) -> bool {
    if *rm_re != Exact && *rm_im != Exact {
        return true;
    }
    let (_, o_re, o_im) =
        x.mul_sub_mul_gaussian_rational_prec_ref_ref_ref_ref(y, z, w, *prec_re, *prec_im);
    (*rm_re != Exact || o_re == Equal) && (*rm_im != Exact || o_im == Equal)
}

pub fn exhaustive_complex_big_exponent_float_triple_gaussian_rational_part_precs_and_rms_gen_var_2()
-> It<(
    ComplexBigExponentFloat,
    ComplexBigExponentFloat,
    ComplexBigExponentFloat,
    GaussianRational,
    u64,
    u64,
    RoundingMode,
    RoundingMode,
)> {
    Box::new(
        exhaustive_pairs(
            exhaustive_quadruples_xxxy(
                exhaustive_complex_big_exponent_floats(),
                exhaustive_gaussian_rationals(),
            ),
            exhaustive_pairs(
                exhaustive_pairs_from_single(exhaustive_positive_primitive_ints()),
                exhaustive_pairs_from_single(exhaustive_rounding_modes()),
            ),
        )
        .map(|((x, y, z, w), ((prec_re, prec_im), (rm_re, rm_im)))| {
            (x, y, z, w, prec_re, prec_im, rm_re, rm_im)
        })
        .filter(complex_big_exponent_float_triple_gaussian_rational_mul_sub_mul_prec_round_valid),
    )
}

pub fn exhaustive_complex_float_part_precs_and_rms_gen_var_8()
-> It<(ComplexFloat, u64, u64, RoundingMode, RoundingMode)> {
    Box::new(
        exhaustive_pairs(
            exhaustive_complex_floats(),
            exhaustive_pairs(
                exhaustive_pairs_from_single(exhaustive_positive_primitive_ints()),
                exhaustive_pairs_from_single(exhaustive_rounding_modes()),
            ),
        )
        .map(|(x, ((prec_re, prec_im), (rm_re, rm_im)))| (x, prec_re, prec_im, rm_re, rm_im))
        .filter(|&(_, _, _, rm_re, rm_im)| rm_re != Exact && rm_im != Exact),
    )
}

pub(crate) fn complex_float_fractional_part_prec_round_valid(
    (x, prec_re, prec_im, rm_re, rm_im): &(ComplexFloat, u64, u64, RoundingMode, RoundingMode),
) -> bool {
    if *rm_re != Exact && *rm_im != Exact {
        return true;
    }
    let (_, o_re, o_im) = x.fractional_part_prec_ref(*prec_re, *prec_im);
    (*rm_re != Exact || o_re == Equal) && (*rm_im != Exact || o_im == Equal)
}

pub fn exhaustive_complex_float_part_precs_and_rms_gen_var_9()
-> It<(ComplexFloat, u64, u64, RoundingMode, RoundingMode)> {
    Box::new(
        exhaustive_pairs(
            exhaustive_complex_floats(),
            exhaustive_pairs(
                exhaustive_pairs_from_single(exhaustive_positive_primitive_ints()),
                exhaustive_pairs_from_single(exhaustive_rounding_modes()),
            ),
        )
        .map(|(x, ((prec_re, prec_im), (rm_re, rm_im)))| (x, prec_re, prec_im, rm_re, rm_im))
        .filter(complex_float_fractional_part_prec_round_valid),
    )
}

pub fn exhaustive_complex_float_rms_gen_var_7() -> It<(ComplexFloat, RoundingMode, RoundingMode)> {
    Box::new(
        exhaustive_pairs(
            exhaustive_complex_floats(),
            exhaustive_pairs_from_single(exhaustive_rounding_modes()),
        )
        .map(|(x, (rm_re, rm_im))| (x, rm_re, rm_im))
        .filter(|&(_, rm_re, rm_im)| rm_re != Exact && rm_im != Exact),
    )
}

pub fn exhaustive_complex_float_rms_gen_var_8() -> It<(ComplexFloat, RoundingMode, RoundingMode)> {
    Box::new(
        exhaustive_pairs(
            exhaustive_complex_floats(),
            exhaustive_pairs_from_single(exhaustive_rounding_modes()),
        )
        .map(|(x, (rm_re, rm_im))| (x, rm_re, rm_im)),
    )
}

pub fn exhaustive_complex_float_part_precs_pair_gen() -> It<(ComplexFloat, u64, u64, u64, u64)> {
    Box::new(
        exhaustive_pairs(
            exhaustive_complex_floats(),
            exhaustive_quadruples_from_single(exhaustive_positive_primitive_ints()),
        )
        .map(|(x, (iprec_re, iprec_im, fprec_re, fprec_im))| {
            (x, iprec_re, iprec_im, fprec_re, fprec_im)
        }),
    )
}

pub(crate) fn complex_float_integer_and_fractional_parts_prec_round_valid(
    (x, iprec_re, iprec_im, fprec_re, fprec_im, rm_re, rm_im): &(
        ComplexFloat,
        u64,
        u64,
        u64,
        u64,
        RoundingMode,
        RoundingMode,
    ),
) -> bool {
    if *rm_re != Exact && *rm_im != Exact {
        return true;
    }
    let ((_, io_re, io_im), (_, fo_re, fo_im)) =
        x.integer_and_fractional_parts_prec_ref(*iprec_re, *iprec_im, *fprec_re, *fprec_im);
    (*rm_re != Exact || io_re == Equal && fo_re == Equal)
        && (*rm_im != Exact || io_im == Equal && fo_im == Equal)
}

pub fn exhaustive_complex_float_part_precs_pair_and_rms_gen_var_1()
-> It<(ComplexFloat, u64, u64, u64, u64, RoundingMode, RoundingMode)> {
    Box::new(
        exhaustive_pairs(
            exhaustive_complex_floats(),
            exhaustive_pairs(
                exhaustive_quadruples_from_single(exhaustive_positive_primitive_ints()),
                exhaustive_pairs_from_single(exhaustive_rounding_modes()),
            ),
        )
        .map(
            |(x, ((iprec_re, iprec_im, fprec_re, fprec_im), (rm_re, rm_im)))| {
                (x, iprec_re, iprec_im, fprec_re, fprec_im, rm_re, rm_im)
            },
        )
        .filter(complex_float_integer_and_fractional_parts_prec_round_valid),
    )
}

pub fn exhaustive_complex_big_exponent_float_part_precs_and_rms_gen_var_8() -> It<(
    ComplexBigExponentFloat,
    u64,
    u64,
    RoundingMode,
    RoundingMode,
)> {
    Box::new(
        exhaustive_pairs(
            exhaustive_complex_big_exponent_floats(),
            exhaustive_pairs(
                exhaustive_pairs_from_single(exhaustive_positive_primitive_ints()),
                exhaustive_pairs_from_single(exhaustive_rounding_modes()),
            ),
        )
        .map(|(x, ((prec_re, prec_im), (rm_re, rm_im)))| (x, prec_re, prec_im, rm_re, rm_im))
        .filter(|&(_, _, _, rm_re, rm_im)| rm_re != Exact && rm_im != Exact),
    )
}

pub(crate) fn complex_big_exponent_float_fractional_part_prec_round_valid(
    (x, prec_re, prec_im, rm_re, rm_im): &(
        ComplexBigExponentFloat,
        u64,
        u64,
        RoundingMode,
        RoundingMode,
    ),
) -> bool {
    if *rm_re != Exact && *rm_im != Exact {
        return true;
    }
    let (_, o_re, o_im) = x.fractional_part_prec_ref(*prec_re, *prec_im);
    (*rm_re != Exact || o_re == Equal) && (*rm_im != Exact || o_im == Equal)
}

pub fn exhaustive_complex_big_exponent_float_part_precs_and_rms_gen_var_9() -> It<(
    ComplexBigExponentFloat,
    u64,
    u64,
    RoundingMode,
    RoundingMode,
)> {
    Box::new(
        exhaustive_pairs(
            exhaustive_complex_big_exponent_floats(),
            exhaustive_pairs(
                exhaustive_pairs_from_single(exhaustive_positive_primitive_ints()),
                exhaustive_pairs_from_single(exhaustive_rounding_modes()),
            ),
        )
        .map(|(x, ((prec_re, prec_im), (rm_re, rm_im)))| (x, prec_re, prec_im, rm_re, rm_im))
        .filter(complex_big_exponent_float_fractional_part_prec_round_valid),
    )
}

pub fn exhaustive_complex_big_exponent_float_rms_gen_var_1()
-> It<(ComplexBigExponentFloat, RoundingMode, RoundingMode)> {
    Box::new(
        exhaustive_pairs(
            exhaustive_complex_big_exponent_floats(),
            exhaustive_pairs_from_single(exhaustive_rounding_modes()),
        )
        .map(|(x, (rm_re, rm_im))| (x, rm_re, rm_im))
        .filter(|&(_, rm_re, rm_im)| rm_re != Exact && rm_im != Exact),
    )
}

pub fn exhaustive_complex_big_exponent_float_part_precs_pair_gen()
-> It<(ComplexBigExponentFloat, u64, u64, u64, u64)> {
    Box::new(
        exhaustive_pairs(
            exhaustive_complex_big_exponent_floats(),
            exhaustive_quadruples_from_single(exhaustive_positive_primitive_ints()),
        )
        .map(|(x, (iprec_re, iprec_im, fprec_re, fprec_im))| {
            (x, iprec_re, iprec_im, fprec_re, fprec_im)
        }),
    )
}

pub(crate) fn complex_big_exponent_float_integer_and_fractional_parts_prec_round_valid(
    (x, iprec_re, iprec_im, fprec_re, fprec_im, rm_re, rm_im): &(
        ComplexBigExponentFloat,
        u64,
        u64,
        u64,
        u64,
        RoundingMode,
        RoundingMode,
    ),
) -> bool {
    if *rm_re != Exact && *rm_im != Exact {
        return true;
    }
    let ((_, io_re, io_im), (_, fo_re, fo_im)) =
        x.integer_and_fractional_parts_prec_ref(*iprec_re, *iprec_im, *fprec_re, *fprec_im);
    (*rm_re != Exact || io_re == Equal && fo_re == Equal)
        && (*rm_im != Exact || io_im == Equal && fo_im == Equal)
}

pub fn exhaustive_complex_big_exponent_float_part_precs_pair_and_rms_gen_var_1() -> It<(
    ComplexBigExponentFloat,
    u64,
    u64,
    u64,
    u64,
    RoundingMode,
    RoundingMode,
)> {
    Box::new(
        exhaustive_pairs(
            exhaustive_complex_big_exponent_floats(),
            exhaustive_pairs(
                exhaustive_quadruples_from_single(exhaustive_positive_primitive_ints()),
                exhaustive_pairs_from_single(exhaustive_rounding_modes()),
            ),
        )
        .map(
            |(x, ((iprec_re, iprec_im, fprec_re, fprec_im), (rm_re, rm_im)))| {
                (x, iprec_re, iprec_im, fprec_re, fprec_im, rm_re, rm_im)
            },
        )
        .filter(complex_big_exponent_float_integer_and_fractional_parts_prec_round_valid),
    )
}

pub(crate) fn complex_float_ln_prec_round_valid(
    (x, prec_re, prec_im, rm_re, rm_im): &(ComplexFloat, u64, u64, RoundingMode, RoundingMode),
) -> bool {
    if *rm_re != Exact && *rm_im != Exact {
        return true;
    }
    let (_, o_re, o_im) = x.ln_prec_ref(*prec_re, *prec_im);
    (*rm_re != Exact || o_re == Equal) && (*rm_im != Exact || o_im == Equal)
}

pub fn exhaustive_complex_float_part_precs_and_rms_gen_var_10()
-> It<(ComplexFloat, u64, u64, RoundingMode, RoundingMode)> {
    Box::new(
        exhaustive_pairs(
            exhaustive_complex_floats(),
            exhaustive_pairs(
                exhaustive_pairs_from_single(exhaustive_positive_primitive_ints()),
                exhaustive_pairs_from_single(exhaustive_rounding_modes()),
            ),
        )
        .map(|(x, ((prec_re, prec_im), (rm_re, rm_im)))| (x, prec_re, prec_im, rm_re, rm_im))
        .filter(complex_float_ln_prec_round_valid),
    )
}

pub(crate) fn complex_float_ln_round_valid(
    (x, rm_re, rm_im): &(ComplexFloat, RoundingMode, RoundingMode),
) -> bool {
    if *rm_re != Exact && *rm_im != Exact {
        return true;
    }
    let (_, o_re, o_im) = x.ln_round_ref(Nearest, Nearest);
    (*rm_re != Exact || o_re == Equal) && (*rm_im != Exact || o_im == Equal)
}

pub fn exhaustive_complex_float_rms_gen_var_9() -> It<(ComplexFloat, RoundingMode, RoundingMode)> {
    Box::new(
        exhaustive_pairs(
            exhaustive_complex_floats(),
            exhaustive_pairs_from_single(exhaustive_rounding_modes()),
        )
        .map(|(x, (rm_re, rm_im))| (x, rm_re, rm_im))
        .filter(complex_float_ln_round_valid),
    )
}

pub(crate) fn complex_big_exponent_float_ln_prec_round_valid(
    (x, prec_re, prec_im, rm_re, rm_im): &(
        ComplexBigExponentFloat,
        u64,
        u64,
        RoundingMode,
        RoundingMode,
    ),
) -> bool {
    if *rm_re != Exact && *rm_im != Exact {
        return true;
    }
    let (_, o_re, o_im) = x.ln_prec_ref(*prec_re, *prec_im);
    (*rm_re != Exact || o_re == Equal) && (*rm_im != Exact || o_im == Equal)
}

pub fn exhaustive_complex_big_exponent_float_part_precs_and_rms_gen_var_10() -> It<(
    ComplexBigExponentFloat,
    u64,
    u64,
    RoundingMode,
    RoundingMode,
)> {
    Box::new(
        exhaustive_pairs(
            exhaustive_complex_big_exponent_floats(),
            exhaustive_pairs(
                exhaustive_pairs_from_single(exhaustive_positive_primitive_ints()),
                exhaustive_pairs_from_single(exhaustive_rounding_modes()),
            ),
        )
        .map(|(x, ((prec_re, prec_im), (rm_re, rm_im)))| (x, prec_re, prec_im, rm_re, rm_im))
        .filter(complex_big_exponent_float_ln_prec_round_valid),
    )
}

pub(crate) fn ln_gaussian_rational_prec_round_valid(
    (x, prec_re, prec_im, rm_re, rm_im): &(GaussianRational, u64, u64, RoundingMode, RoundingMode),
) -> bool {
    if *rm_re != Exact && *rm_im != Exact {
        return true;
    }
    let (_, o_re, o_im) =
        ComplexBigExponentFloat::ln_gaussian_rational_prec_ref(x, *prec_re, *prec_im);
    (*rm_re != Exact || o_re == Equal) && (*rm_im != Exact || o_im == Equal)
}

pub fn exhaustive_gaussian_rational_part_precs_and_rms_gen_var_5()
-> It<(GaussianRational, u64, u64, RoundingMode, RoundingMode)> {
    Box::new(
        exhaustive_pairs(
            exhaustive_gaussian_rationals(),
            exhaustive_pairs(
                exhaustive_pairs_from_single(exhaustive_positive_primitive_ints()),
                exhaustive_pairs_from_single(exhaustive_rounding_modes()),
            ),
        )
        .map(|(x, ((prec_re, prec_im), (rm_re, rm_im)))| (x, prec_re, prec_im, rm_re, rm_im))
        .filter(ln_gaussian_rational_prec_round_valid),
    )
}

pub(crate) fn complex_float_ln_1_plus_x_prec_round_valid(
    (x, prec_re, prec_im, rm_re, rm_im): &(ComplexFloat, u64, u64, RoundingMode, RoundingMode),
) -> bool {
    if *rm_re != Exact && *rm_im != Exact {
        return true;
    }
    let (_, o_re, o_im) = x.ln_1_plus_x_prec_ref(*prec_re, *prec_im);
    (*rm_re != Exact || o_re == Equal) && (*rm_im != Exact || o_im == Equal)
}

pub fn exhaustive_complex_float_part_precs_and_rms_gen_var_11()
-> It<(ComplexFloat, u64, u64, RoundingMode, RoundingMode)> {
    Box::new(
        exhaustive_pairs(
            exhaustive_complex_floats(),
            exhaustive_pairs(
                exhaustive_pairs_from_single(exhaustive_positive_primitive_ints()),
                exhaustive_pairs_from_single(exhaustive_rounding_modes()),
            ),
        )
        .map(|(x, ((prec_re, prec_im), (rm_re, rm_im)))| (x, prec_re, prec_im, rm_re, rm_im))
        .filter(complex_float_ln_1_plus_x_prec_round_valid),
    )
}

pub(crate) fn complex_float_ln_1_plus_x_round_valid(
    (x, rm_re, rm_im): &(ComplexFloat, RoundingMode, RoundingMode),
) -> bool {
    if *rm_re != Exact && *rm_im != Exact {
        return true;
    }
    let (_, o_re, o_im) = x.ln_1_plus_x_round_ref(Nearest, Nearest);
    (*rm_re != Exact || o_re == Equal) && (*rm_im != Exact || o_im == Equal)
}

pub fn exhaustive_complex_float_rms_gen_var_10() -> It<(ComplexFloat, RoundingMode, RoundingMode)> {
    Box::new(
        exhaustive_pairs(
            exhaustive_complex_floats(),
            exhaustive_pairs_from_single(exhaustive_rounding_modes()),
        )
        .map(|(x, (rm_re, rm_im))| (x, rm_re, rm_im))
        .filter(complex_float_ln_1_plus_x_round_valid),
    )
}

pub(crate) fn complex_big_exponent_float_ln_1_plus_x_prec_round_valid(
    (x, prec_re, prec_im, rm_re, rm_im): &(
        ComplexBigExponentFloat,
        u64,
        u64,
        RoundingMode,
        RoundingMode,
    ),
) -> bool {
    if *rm_re != Exact && *rm_im != Exact {
        return true;
    }
    let (_, o_re, o_im) = x.ln_1_plus_x_prec_ref(*prec_re, *prec_im);
    (*rm_re != Exact || o_re == Equal) && (*rm_im != Exact || o_im == Equal)
}

pub fn exhaustive_complex_big_exponent_float_part_precs_and_rms_gen_var_11() -> It<(
    ComplexBigExponentFloat,
    u64,
    u64,
    RoundingMode,
    RoundingMode,
)> {
    Box::new(
        exhaustive_pairs(
            exhaustive_complex_big_exponent_floats(),
            exhaustive_pairs(
                exhaustive_pairs_from_single(exhaustive_positive_primitive_ints()),
                exhaustive_pairs_from_single(exhaustive_rounding_modes()),
            ),
        )
        .map(|(x, ((prec_re, prec_im), (rm_re, rm_im)))| (x, prec_re, prec_im, rm_re, rm_im))
        .filter(complex_big_exponent_float_ln_1_plus_x_prec_round_valid),
    )
}

pub(crate) fn ln_1_plus_x_gaussian_rational_prec_round_valid(
    (x, prec_re, prec_im, rm_re, rm_im): &(GaussianRational, u64, u64, RoundingMode, RoundingMode),
) -> bool {
    if *rm_re != Exact && *rm_im != Exact {
        return true;
    }
    let (_, o_re, o_im) =
        ComplexBigExponentFloat::ln_1_plus_x_gaussian_rational_prec_ref(x, *prec_re, *prec_im);
    (*rm_re != Exact || o_re == Equal) && (*rm_im != Exact || o_im == Equal)
}

pub fn exhaustive_gaussian_rational_part_precs_and_rms_gen_var_6()
-> It<(GaussianRational, u64, u64, RoundingMode, RoundingMode)> {
    Box::new(
        exhaustive_pairs(
            exhaustive_gaussian_rationals(),
            exhaustive_pairs(
                exhaustive_pairs_from_single(exhaustive_positive_primitive_ints()),
                exhaustive_pairs_from_single(exhaustive_rounding_modes()),
            ),
        )
        .map(|(x, ((prec_re, prec_im), (rm_re, rm_im)))| (x, prec_re, prec_im, rm_re, rm_im))
        .filter(ln_1_plus_x_gaussian_rational_prec_round_valid),
    )
}

pub fn exhaustive_complex_float_base_pair_gen() -> It<(ComplexFloat, u64)> {
    Box::new(exhaustive_pairs_big_tiny(
        exhaustive_complex_floats(),
        primitive_int_increasing_inclusive_range(2, u64::MAX),
    ))
}

pub fn exhaustive_complex_float_base_part_precs_gen() -> It<(ComplexFloat, u64, u64, u64)> {
    Box::new(
        exhaustive_pairs(
            exhaustive_pairs_big_tiny(
                exhaustive_complex_floats(),
                primitive_int_increasing_inclusive_range(2, u64::MAX),
            ),
            exhaustive_pairs_from_single(exhaustive_positive_primitive_ints()),
        )
        .map(|((x, base), (prec_re, prec_im))| (x, base, prec_re, prec_im)),
    )
}

pub(crate) fn complex_float_log_base_prec_round_valid(
    (x, base, prec_re, prec_im, rm_re, rm_im): &(
        ComplexFloat,
        u64,
        u64,
        u64,
        RoundingMode,
        RoundingMode,
    ),
) -> bool {
    if *rm_re != Exact && *rm_im != Exact {
        return true;
    }
    let (_, o_re, o_im) = x.log_base_prec_ref(*base, *prec_re, *prec_im);
    (*rm_re != Exact || o_re == Equal) && (*rm_im != Exact || o_im == Equal)
}

pub fn exhaustive_complex_float_base_part_precs_and_rms_gen_var_1()
-> It<(ComplexFloat, u64, u64, u64, RoundingMode, RoundingMode)> {
    Box::new(
        exhaustive_pairs(
            exhaustive_pairs_big_tiny(
                exhaustive_complex_floats(),
                primitive_int_increasing_inclusive_range(2, u64::MAX),
            ),
            exhaustive_pairs(
                exhaustive_pairs_from_single(exhaustive_positive_primitive_ints()),
                exhaustive_pairs_from_single(exhaustive_rounding_modes()),
            ),
        )
        .map(|((x, base), ((prec_re, prec_im), (rm_re, rm_im)))| {
            (x, base, prec_re, prec_im, rm_re, rm_im)
        })
        .filter(complex_float_log_base_prec_round_valid),
    )
}

pub(crate) fn complex_float_log_base_round_valid(
    (x, base, rm_re, rm_im): &(ComplexFloat, u64, RoundingMode, RoundingMode),
) -> bool {
    if *rm_re != Exact && *rm_im != Exact {
        return true;
    }
    let (_, o_re, o_im) = x.log_base_round_ref(*base, Nearest, Nearest);
    (*rm_re != Exact || o_re == Equal) && (*rm_im != Exact || o_im == Equal)
}

pub fn exhaustive_complex_float_base_rms_gen_var_1()
-> It<(ComplexFloat, u64, RoundingMode, RoundingMode)> {
    Box::new(
        exhaustive_pairs(
            exhaustive_pairs_big_tiny(
                exhaustive_complex_floats(),
                primitive_int_increasing_inclusive_range(2, u64::MAX),
            ),
            exhaustive_pairs_from_single(exhaustive_rounding_modes()),
        )
        .map(|((x, base), (rm_re, rm_im))| (x, base, rm_re, rm_im))
        .filter(complex_float_log_base_round_valid),
    )
}

pub(crate) fn complex_float_log_base_1_plus_x_prec_round_valid(
    (x, base, prec_re, prec_im, rm_re, rm_im): &(
        ComplexFloat,
        u64,
        u64,
        u64,
        RoundingMode,
        RoundingMode,
    ),
) -> bool {
    if *rm_re != Exact && *rm_im != Exact {
        return true;
    }
    let (_, o_re, o_im) = x.log_base_1_plus_x_prec_ref(*base, *prec_re, *prec_im);
    (*rm_re != Exact || o_re == Equal) && (*rm_im != Exact || o_im == Equal)
}

pub fn exhaustive_complex_float_base_part_precs_and_rms_gen_var_2()
-> It<(ComplexFloat, u64, u64, u64, RoundingMode, RoundingMode)> {
    Box::new(
        exhaustive_pairs(
            exhaustive_pairs_big_tiny(
                exhaustive_complex_floats(),
                primitive_int_increasing_inclusive_range(2, u64::MAX),
            ),
            exhaustive_pairs(
                exhaustive_pairs_from_single(exhaustive_positive_primitive_ints()),
                exhaustive_pairs_from_single(exhaustive_rounding_modes()),
            ),
        )
        .map(|((x, base), ((prec_re, prec_im), (rm_re, rm_im)))| {
            (x, base, prec_re, prec_im, rm_re, rm_im)
        })
        .filter(complex_float_log_base_1_plus_x_prec_round_valid),
    )
}

pub(crate) fn complex_float_log_base_1_plus_x_round_valid(
    (x, base, rm_re, rm_im): &(ComplexFloat, u64, RoundingMode, RoundingMode),
) -> bool {
    if *rm_re != Exact && *rm_im != Exact {
        return true;
    }
    let (_, o_re, o_im) = x.log_base_1_plus_x_round_ref(*base, Nearest, Nearest);
    (*rm_re != Exact || o_re == Equal) && (*rm_im != Exact || o_im == Equal)
}

pub fn exhaustive_complex_float_base_rms_gen_var_2()
-> It<(ComplexFloat, u64, RoundingMode, RoundingMode)> {
    Box::new(
        exhaustive_pairs(
            exhaustive_pairs_big_tiny(
                exhaustive_complex_floats(),
                primitive_int_increasing_inclusive_range(2, u64::MAX),
            ),
            exhaustive_pairs_from_single(exhaustive_rounding_modes()),
        )
        .map(|((x, base), (rm_re, rm_im))| (x, base, rm_re, rm_im))
        .filter(complex_float_log_base_1_plus_x_round_valid),
    )
}

pub fn exhaustive_complex_big_exponent_float_base_part_precs_gen()
-> It<(ComplexBigExponentFloat, u64, u64, u64)> {
    Box::new(
        exhaustive_pairs(
            exhaustive_pairs_big_tiny(
                exhaustive_complex_big_exponent_floats(),
                primitive_int_increasing_inclusive_range(2, u64::MAX),
            ),
            exhaustive_pairs_from_single(exhaustive_positive_primitive_ints()),
        )
        .map(|((x, base), (prec_re, prec_im))| (x, base, prec_re, prec_im)),
    )
}

pub(crate) fn complex_big_exponent_float_log_base_prec_round_valid(
    (x, base, prec_re, prec_im, rm_re, rm_im): &(
        ComplexBigExponentFloat,
        u64,
        u64,
        u64,
        RoundingMode,
        RoundingMode,
    ),
) -> bool {
    if *rm_re != Exact && *rm_im != Exact {
        return true;
    }
    let (_, o_re, o_im) = x.log_base_prec_ref(*base, *prec_re, *prec_im);
    (*rm_re != Exact || o_re == Equal) && (*rm_im != Exact || o_im == Equal)
}

pub fn exhaustive_complex_big_exponent_float_base_part_precs_and_rms_gen_var_1() -> It<(
    ComplexBigExponentFloat,
    u64,
    u64,
    u64,
    RoundingMode,
    RoundingMode,
)> {
    Box::new(
        exhaustive_pairs(
            exhaustive_pairs_big_tiny(
                exhaustive_complex_big_exponent_floats(),
                primitive_int_increasing_inclusive_range(2, u64::MAX),
            ),
            exhaustive_pairs(
                exhaustive_pairs_from_single(exhaustive_positive_primitive_ints()),
                exhaustive_pairs_from_single(exhaustive_rounding_modes()),
            ),
        )
        .map(|((x, base), ((prec_re, prec_im), (rm_re, rm_im)))| {
            (x, base, prec_re, prec_im, rm_re, rm_im)
        })
        .filter(complex_big_exponent_float_log_base_prec_round_valid),
    )
}

pub(crate) fn complex_big_exponent_float_log_base_1_plus_x_prec_round_valid(
    (x, base, prec_re, prec_im, rm_re, rm_im): &(
        ComplexBigExponentFloat,
        u64,
        u64,
        u64,
        RoundingMode,
        RoundingMode,
    ),
) -> bool {
    if *rm_re != Exact && *rm_im != Exact {
        return true;
    }
    let (_, o_re, o_im) = x.log_base_1_plus_x_prec_ref(*base, *prec_re, *prec_im);
    (*rm_re != Exact || o_re == Equal) && (*rm_im != Exact || o_im == Equal)
}

pub fn exhaustive_complex_big_exponent_float_base_part_precs_and_rms_gen_var_2() -> It<(
    ComplexBigExponentFloat,
    u64,
    u64,
    u64,
    RoundingMode,
    RoundingMode,
)> {
    Box::new(
        exhaustive_pairs(
            exhaustive_pairs_big_tiny(
                exhaustive_complex_big_exponent_floats(),
                primitive_int_increasing_inclusive_range(2, u64::MAX),
            ),
            exhaustive_pairs(
                exhaustive_pairs_from_single(exhaustive_positive_primitive_ints()),
                exhaustive_pairs_from_single(exhaustive_rounding_modes()),
            ),
        )
        .map(|((x, base), ((prec_re, prec_im), (rm_re, rm_im)))| {
            (x, base, prec_re, prec_im, rm_re, rm_im)
        })
        .filter(complex_big_exponent_float_log_base_1_plus_x_prec_round_valid),
    )
}

pub fn exhaustive_gaussian_rational_base_part_precs_gen() -> It<(GaussianRational, u64, u64, u64)> {
    Box::new(
        exhaustive_pairs(
            exhaustive_pairs_big_tiny(
                exhaustive_gaussian_rationals(),
                primitive_int_increasing_inclusive_range(2, u64::MAX),
            ),
            exhaustive_pairs_from_single(exhaustive_positive_primitive_ints()),
        )
        .map(|((x, base), (prec_re, prec_im))| (x, base, prec_re, prec_im)),
    )
}

pub(crate) fn log_base_gaussian_rational_prec_round_valid(
    (x, base, prec_re, prec_im, rm_re, rm_im): &(
        GaussianRational,
        u64,
        u64,
        u64,
        RoundingMode,
        RoundingMode,
    ),
) -> bool {
    if *rm_re != Exact && *rm_im != Exact {
        return true;
    }
    let (_, o_re, o_im) =
        ComplexBigExponentFloat::log_base_gaussian_rational_prec_ref(x, *base, *prec_re, *prec_im);
    (*rm_re != Exact || o_re == Equal) && (*rm_im != Exact || o_im == Equal)
}

pub fn exhaustive_gaussian_rational_base_part_precs_and_rms_gen_var_1()
-> It<(GaussianRational, u64, u64, u64, RoundingMode, RoundingMode)> {
    Box::new(
        exhaustive_pairs(
            exhaustive_pairs_big_tiny(
                exhaustive_gaussian_rationals(),
                primitive_int_increasing_inclusive_range(2, u64::MAX),
            ),
            exhaustive_pairs(
                exhaustive_pairs_from_single(exhaustive_positive_primitive_ints()),
                exhaustive_pairs_from_single(exhaustive_rounding_modes()),
            ),
        )
        .map(|((x, base), ((prec_re, prec_im), (rm_re, rm_im)))| {
            (x, base, prec_re, prec_im, rm_re, rm_im)
        })
        .filter(log_base_gaussian_rational_prec_round_valid),
    )
}

pub(crate) fn log_base_1_plus_x_gaussian_rational_prec_round_valid(
    (x, base, prec_re, prec_im, rm_re, rm_im): &(
        GaussianRational,
        u64,
        u64,
        u64,
        RoundingMode,
        RoundingMode,
    ),
) -> bool {
    if *rm_re != Exact && *rm_im != Exact {
        return true;
    }
    let (_, o_re, o_im) = ComplexBigExponentFloat::log_base_1_plus_x_gaussian_rational_prec_ref(
        x, *base, *prec_re, *prec_im,
    );
    (*rm_re != Exact || o_re == Equal) && (*rm_im != Exact || o_im == Equal)
}

pub fn exhaustive_gaussian_rational_base_part_precs_and_rms_gen_var_2()
-> It<(GaussianRational, u64, u64, u64, RoundingMode, RoundingMode)> {
    Box::new(
        exhaustive_pairs(
            exhaustive_pairs_big_tiny(
                exhaustive_gaussian_rationals(),
                primitive_int_increasing_inclusive_range(2, u64::MAX),
            ),
            exhaustive_pairs(
                exhaustive_pairs_from_single(exhaustive_positive_primitive_ints()),
                exhaustive_pairs_from_single(exhaustive_rounding_modes()),
            ),
        )
        .map(|((x, base), ((prec_re, prec_im), (rm_re, rm_im)))| {
            (x, base, prec_re, prec_im, rm_re, rm_im)
        })
        .filter(log_base_1_plus_x_gaussian_rational_prec_round_valid),
    )
}

pub fn exhaustive_complex_float_pow_pair_gen() -> It<(ComplexFloat, i64)> {
    Box::new(exhaustive_pairs_big_tiny(
        exhaustive_complex_floats(),
        exhaustive_nonzero_signeds(),
    ))
}

pub fn exhaustive_complex_float_pow_part_precs_gen() -> It<(ComplexFloat, i64, u64, u64)> {
    Box::new(
        exhaustive_pairs(
            exhaustive_pairs_big_tiny(exhaustive_complex_floats(), exhaustive_nonzero_signeds()),
            exhaustive_pairs_from_single(exhaustive_positive_primitive_ints()),
        )
        .map(|((x, pow), (prec_re, prec_im))| (x, pow, prec_re, prec_im)),
    )
}

pub(crate) fn complex_float_log_base_power_of_2_prec_round_valid(
    (x, pow, prec_re, prec_im, rm_re, rm_im): &(
        ComplexFloat,
        i64,
        u64,
        u64,
        RoundingMode,
        RoundingMode,
    ),
) -> bool {
    if *rm_re != Exact && *rm_im != Exact {
        return true;
    }
    let (_, o_re, o_im) = x.log_base_power_of_2_prec_ref(*pow, *prec_re, *prec_im);
    (*rm_re != Exact || o_re == Equal) && (*rm_im != Exact || o_im == Equal)
}

pub fn exhaustive_complex_float_pow_part_precs_and_rms_gen_var_1()
-> It<(ComplexFloat, i64, u64, u64, RoundingMode, RoundingMode)> {
    Box::new(
        exhaustive_pairs(
            exhaustive_pairs_big_tiny(exhaustive_complex_floats(), exhaustive_nonzero_signeds()),
            exhaustive_pairs(
                exhaustive_pairs_from_single(exhaustive_positive_primitive_ints()),
                exhaustive_pairs_from_single(exhaustive_rounding_modes()),
            ),
        )
        .map(|((x, pow), ((prec_re, prec_im), (rm_re, rm_im)))| {
            (x, pow, prec_re, prec_im, rm_re, rm_im)
        })
        .filter(complex_float_log_base_power_of_2_prec_round_valid),
    )
}

pub(crate) fn complex_float_log_base_power_of_2_round_valid(
    (x, pow, rm_re, rm_im): &(ComplexFloat, i64, RoundingMode, RoundingMode),
) -> bool {
    if *rm_re != Exact && *rm_im != Exact {
        return true;
    }
    let (_, o_re, o_im) = x.log_base_power_of_2_round_ref(*pow, Nearest, Nearest);
    (*rm_re != Exact || o_re == Equal) && (*rm_im != Exact || o_im == Equal)
}

pub fn exhaustive_complex_float_pow_rms_gen_var_1()
-> It<(ComplexFloat, i64, RoundingMode, RoundingMode)> {
    Box::new(
        exhaustive_pairs(
            exhaustive_pairs_big_tiny(exhaustive_complex_floats(), exhaustive_nonzero_signeds()),
            exhaustive_pairs_from_single(exhaustive_rounding_modes()),
        )
        .map(|((x, pow), (rm_re, rm_im))| (x, pow, rm_re, rm_im))
        .filter(complex_float_log_base_power_of_2_round_valid),
    )
}

pub(crate) fn complex_float_log_base_power_of_2_1_plus_x_prec_round_valid(
    (x, pow, prec_re, prec_im, rm_re, rm_im): &(
        ComplexFloat,
        i64,
        u64,
        u64,
        RoundingMode,
        RoundingMode,
    ),
) -> bool {
    if *rm_re != Exact && *rm_im != Exact {
        return true;
    }
    let (_, o_re, o_im) = x.log_base_power_of_2_1_plus_x_prec_ref(*pow, *prec_re, *prec_im);
    (*rm_re != Exact || o_re == Equal) && (*rm_im != Exact || o_im == Equal)
}

pub fn exhaustive_complex_float_pow_part_precs_and_rms_gen_var_2()
-> It<(ComplexFloat, i64, u64, u64, RoundingMode, RoundingMode)> {
    Box::new(
        exhaustive_pairs(
            exhaustive_pairs_big_tiny(exhaustive_complex_floats(), exhaustive_nonzero_signeds()),
            exhaustive_pairs(
                exhaustive_pairs_from_single(exhaustive_positive_primitive_ints()),
                exhaustive_pairs_from_single(exhaustive_rounding_modes()),
            ),
        )
        .map(|((x, pow), ((prec_re, prec_im), (rm_re, rm_im)))| {
            (x, pow, prec_re, prec_im, rm_re, rm_im)
        })
        .filter(complex_float_log_base_power_of_2_1_plus_x_prec_round_valid),
    )
}

pub(crate) fn complex_float_log_base_power_of_2_1_plus_x_round_valid(
    (x, pow, rm_re, rm_im): &(ComplexFloat, i64, RoundingMode, RoundingMode),
) -> bool {
    if *rm_re != Exact && *rm_im != Exact {
        return true;
    }
    let (_, o_re, o_im) = x.log_base_power_of_2_1_plus_x_round_ref(*pow, Nearest, Nearest);
    (*rm_re != Exact || o_re == Equal) && (*rm_im != Exact || o_im == Equal)
}

pub fn exhaustive_complex_float_pow_rms_gen_var_2()
-> It<(ComplexFloat, i64, RoundingMode, RoundingMode)> {
    Box::new(
        exhaustive_pairs(
            exhaustive_pairs_big_tiny(exhaustive_complex_floats(), exhaustive_nonzero_signeds()),
            exhaustive_pairs_from_single(exhaustive_rounding_modes()),
        )
        .map(|((x, pow), (rm_re, rm_im))| (x, pow, rm_re, rm_im))
        .filter(complex_float_log_base_power_of_2_1_plus_x_round_valid),
    )
}

pub fn exhaustive_complex_big_exponent_float_pow_part_precs_gen()
-> It<(ComplexBigExponentFloat, i64, u64, u64)> {
    Box::new(
        exhaustive_pairs(
            exhaustive_pairs_big_tiny(
                exhaustive_complex_big_exponent_floats(),
                exhaustive_nonzero_signeds(),
            ),
            exhaustive_pairs_from_single(exhaustive_positive_primitive_ints()),
        )
        .map(|((x, pow), (prec_re, prec_im))| (x, pow, prec_re, prec_im)),
    )
}

pub(crate) fn complex_big_exponent_float_log_base_power_of_2_prec_round_valid(
    (x, pow, prec_re, prec_im, rm_re, rm_im): &(
        ComplexBigExponentFloat,
        i64,
        u64,
        u64,
        RoundingMode,
        RoundingMode,
    ),
) -> bool {
    if *rm_re != Exact && *rm_im != Exact {
        return true;
    }
    let (_, o_re, o_im) = x.log_base_power_of_2_prec_ref(*pow, *prec_re, *prec_im);
    (*rm_re != Exact || o_re == Equal) && (*rm_im != Exact || o_im == Equal)
}

pub fn exhaustive_complex_big_exponent_float_pow_part_precs_and_rms_gen_var_1() -> It<(
    ComplexBigExponentFloat,
    i64,
    u64,
    u64,
    RoundingMode,
    RoundingMode,
)> {
    Box::new(
        exhaustive_pairs(
            exhaustive_pairs_big_tiny(
                exhaustive_complex_big_exponent_floats(),
                exhaustive_nonzero_signeds(),
            ),
            exhaustive_pairs(
                exhaustive_pairs_from_single(exhaustive_positive_primitive_ints()),
                exhaustive_pairs_from_single(exhaustive_rounding_modes()),
            ),
        )
        .map(|((x, pow), ((prec_re, prec_im), (rm_re, rm_im)))| {
            (x, pow, prec_re, prec_im, rm_re, rm_im)
        })
        .filter(complex_big_exponent_float_log_base_power_of_2_prec_round_valid),
    )
}

pub(crate) fn complex_big_exponent_float_log_base_power_of_2_1_plus_x_prec_round_valid(
    (x, pow, prec_re, prec_im, rm_re, rm_im): &(
        ComplexBigExponentFloat,
        i64,
        u64,
        u64,
        RoundingMode,
        RoundingMode,
    ),
) -> bool {
    if *rm_re != Exact && *rm_im != Exact {
        return true;
    }
    let (_, o_re, o_im) = x.log_base_power_of_2_1_plus_x_prec_ref(*pow, *prec_re, *prec_im);
    (*rm_re != Exact || o_re == Equal) && (*rm_im != Exact || o_im == Equal)
}

pub fn exhaustive_complex_big_exponent_float_pow_part_precs_and_rms_gen_var_2() -> It<(
    ComplexBigExponentFloat,
    i64,
    u64,
    u64,
    RoundingMode,
    RoundingMode,
)> {
    Box::new(
        exhaustive_pairs(
            exhaustive_pairs_big_tiny(
                exhaustive_complex_big_exponent_floats(),
                exhaustive_nonzero_signeds(),
            ),
            exhaustive_pairs(
                exhaustive_pairs_from_single(exhaustive_positive_primitive_ints()),
                exhaustive_pairs_from_single(exhaustive_rounding_modes()),
            ),
        )
        .map(|((x, pow), ((prec_re, prec_im), (rm_re, rm_im)))| {
            (x, pow, prec_re, prec_im, rm_re, rm_im)
        })
        .filter(complex_big_exponent_float_log_base_power_of_2_1_plus_x_prec_round_valid),
    )
}

pub fn exhaustive_gaussian_rational_pow_part_precs_gen() -> It<(GaussianRational, i64, u64, u64)> {
    Box::new(
        exhaustive_pairs(
            exhaustive_pairs_big_tiny(
                exhaustive_gaussian_rationals(),
                exhaustive_nonzero_signeds(),
            ),
            exhaustive_pairs_from_single(exhaustive_positive_primitive_ints()),
        )
        .map(|((x, pow), (prec_re, prec_im))| (x, pow, prec_re, prec_im)),
    )
}

pub(crate) fn log_base_power_of_2_gaussian_rational_prec_round_valid(
    (x, pow, prec_re, prec_im, rm_re, rm_im): &(
        GaussianRational,
        i64,
        u64,
        u64,
        RoundingMode,
        RoundingMode,
    ),
) -> bool {
    if *rm_re != Exact && *rm_im != Exact {
        return true;
    }
    let (_, o_re, o_im) = ComplexBigExponentFloat::log_base_power_of_2_gaussian_rational_prec_ref(
        x, *pow, *prec_re, *prec_im,
    );
    (*rm_re != Exact || o_re == Equal) && (*rm_im != Exact || o_im == Equal)
}

pub fn exhaustive_gaussian_rational_pow_part_precs_and_rms_gen_var_1()
-> It<(GaussianRational, i64, u64, u64, RoundingMode, RoundingMode)> {
    Box::new(
        exhaustive_pairs(
            exhaustive_pairs_big_tiny(
                exhaustive_gaussian_rationals(),
                exhaustive_nonzero_signeds(),
            ),
            exhaustive_pairs(
                exhaustive_pairs_from_single(exhaustive_positive_primitive_ints()),
                exhaustive_pairs_from_single(exhaustive_rounding_modes()),
            ),
        )
        .map(|((x, pow), ((prec_re, prec_im), (rm_re, rm_im)))| {
            (x, pow, prec_re, prec_im, rm_re, rm_im)
        })
        .filter(log_base_power_of_2_gaussian_rational_prec_round_valid),
    )
}

pub(crate) fn log_base_power_of_2_1_plus_x_gaussian_rational_prec_round_valid(
    (x, pow, prec_re, prec_im, rm_re, rm_im): &(
        GaussianRational,
        i64,
        u64,
        u64,
        RoundingMode,
        RoundingMode,
    ),
) -> bool {
    if *rm_re != Exact && *rm_im != Exact {
        return true;
    }
    let (_, o_re, o_im) =
        ComplexBigExponentFloat::log_base_power_of_2_1_plus_x_gaussian_rational_prec_ref(
            x, *pow, *prec_re, *prec_im,
        );
    (*rm_re != Exact || o_re == Equal) && (*rm_im != Exact || o_im == Equal)
}

pub fn exhaustive_gaussian_rational_pow_part_precs_and_rms_gen_var_2()
-> It<(GaussianRational, i64, u64, u64, RoundingMode, RoundingMode)> {
    Box::new(
        exhaustive_pairs(
            exhaustive_pairs_big_tiny(
                exhaustive_gaussian_rationals(),
                exhaustive_nonzero_signeds(),
            ),
            exhaustive_pairs(
                exhaustive_pairs_from_single(exhaustive_positive_primitive_ints()),
                exhaustive_pairs_from_single(exhaustive_rounding_modes()),
            ),
        )
        .map(|((x, pow), ((prec_re, prec_im), (rm_re, rm_im)))| {
            (x, pow, prec_re, prec_im, rm_re, rm_im)
        })
        .filter(log_base_power_of_2_1_plus_x_gaussian_rational_prec_round_valid),
    )
}

pub(crate) fn complex_float_reciprocal_sqrt_prec_round_valid(
    (x, prec_re, prec_im, rm_re, rm_im): &(ComplexFloat, u64, u64, RoundingMode, RoundingMode),
) -> bool {
    if *rm_re != Exact && *rm_im != Exact {
        return true;
    }
    let (_, o_re, o_im) = x.reciprocal_sqrt_prec_ref(*prec_re, *prec_im);
    (*rm_re != Exact || o_re == Equal) && (*rm_im != Exact || o_im == Equal)
}

pub fn exhaustive_complex_float_part_precs_and_rms_gen_var_12()
-> It<(ComplexFloat, u64, u64, RoundingMode, RoundingMode)> {
    Box::new(
        exhaustive_pairs(
            exhaustive_complex_floats(),
            exhaustive_pairs(
                exhaustive_pairs_from_single(exhaustive_positive_primitive_ints()),
                exhaustive_pairs_from_single(exhaustive_rounding_modes()),
            ),
        )
        .map(|(x, ((prec_re, prec_im), (rm_re, rm_im)))| (x, prec_re, prec_im, rm_re, rm_im))
        .filter(complex_float_reciprocal_sqrt_prec_round_valid),
    )
}

pub(crate) fn complex_float_reciprocal_sqrt_round_valid(
    (x, rm_re, rm_im): &(ComplexFloat, RoundingMode, RoundingMode),
) -> bool {
    if *rm_re != Exact && *rm_im != Exact {
        return true;
    }
    let (_, o_re, o_im) = x.reciprocal_sqrt_round_ref(Nearest, Nearest);
    (*rm_re != Exact || o_re == Equal) && (*rm_im != Exact || o_im == Equal)
}

pub fn exhaustive_complex_float_rms_gen_var_11() -> It<(ComplexFloat, RoundingMode, RoundingMode)> {
    Box::new(
        exhaustive_pairs(
            exhaustive_complex_floats(),
            exhaustive_pairs_from_single(exhaustive_rounding_modes()),
        )
        .map(|(x, (rm_re, rm_im))| (x, rm_re, rm_im))
        .filter(complex_float_reciprocal_sqrt_round_valid),
    )
}

pub(crate) fn complex_big_exponent_float_reciprocal_sqrt_prec_round_valid(
    (x, prec_re, prec_im, rm_re, rm_im): &(
        ComplexBigExponentFloat,
        u64,
        u64,
        RoundingMode,
        RoundingMode,
    ),
) -> bool {
    if *rm_re != Exact && *rm_im != Exact {
        return true;
    }
    let (_, o_re, o_im) = x.reciprocal_sqrt_prec_ref(*prec_re, *prec_im);
    (*rm_re != Exact || o_re == Equal) && (*rm_im != Exact || o_im == Equal)
}

pub fn exhaustive_complex_big_exponent_float_part_precs_and_rms_gen_var_12() -> It<(
    ComplexBigExponentFloat,
    u64,
    u64,
    RoundingMode,
    RoundingMode,
)> {
    Box::new(
        exhaustive_pairs(
            exhaustive_complex_big_exponent_floats(),
            exhaustive_pairs(
                exhaustive_pairs_from_single(exhaustive_positive_primitive_ints()),
                exhaustive_pairs_from_single(exhaustive_rounding_modes()),
            ),
        )
        .map(|(x, ((prec_re, prec_im), (rm_re, rm_im)))| (x, prec_re, prec_im, rm_re, rm_im))
        .filter(complex_big_exponent_float_reciprocal_sqrt_prec_round_valid),
    )
}

pub(crate) fn reciprocal_sqrt_gaussian_rational_prec_round_valid(
    (x, prec_re, prec_im, rm_re, rm_im): &(GaussianRational, u64, u64, RoundingMode, RoundingMode),
) -> bool {
    if *rm_re != Exact && *rm_im != Exact {
        return true;
    }
    let (_, o_re, o_im) =
        ComplexBigExponentFloat::reciprocal_sqrt_gaussian_rational_prec_ref(x, *prec_re, *prec_im);
    (*rm_re != Exact || o_re == Equal) && (*rm_im != Exact || o_im == Equal)
}

pub fn exhaustive_gaussian_rational_part_precs_and_rms_gen_var_7()
-> It<(GaussianRational, u64, u64, RoundingMode, RoundingMode)> {
    Box::new(
        exhaustive_pairs(
            exhaustive_gaussian_rationals(),
            exhaustive_pairs(
                exhaustive_pairs_from_single(exhaustive_positive_primitive_ints()),
                exhaustive_pairs_from_single(exhaustive_rounding_modes()),
            ),
        )
        .map(|(x, ((prec_re, prec_im), (rm_re, rm_im)))| (x, prec_re, prec_im, rm_re, rm_im))
        .filter(reciprocal_sqrt_gaussian_rational_prec_round_valid),
    )
}

pub(crate) fn complex_float_product_prec_round_valid(
    (xs, prec_re, prec_im, rm_re, rm_im): &(
        Vec<ComplexFloat>,
        u64,
        u64,
        RoundingMode,
        RoundingMode,
    ),
) -> bool {
    if *rm_re != Exact && *rm_im != Exact {
        return true;
    }
    let (_, o_re, o_im) = ComplexFloat::product_prec(xs, *prec_re, *prec_im);
    (*rm_re != Exact || o_re == Equal) && (*rm_im != Exact || o_im == Equal)
}

pub fn exhaustive_complex_float_vec_part_precs_and_rms_gen_var_2()
-> It<(Vec<ComplexFloat>, u64, u64, RoundingMode, RoundingMode)> {
    Box::new(
        exhaustive_pairs(
            exhaustive_vecs(exhaustive_complex_floats()),
            exhaustive_pairs(
                exhaustive_pairs_from_single(exhaustive_positive_primitive_ints()),
                exhaustive_pairs_from_single(exhaustive_rounding_modes()),
            ),
        )
        .map(|(xs, ((prec_re, prec_im), (rm_re, rm_im)))| (xs, prec_re, prec_im, rm_re, rm_im))
        .filter(complex_float_product_prec_round_valid),
    )
}

pub(crate) fn complex_float_product_round_valid(
    (xs, rm_re, rm_im): &(Vec<ComplexFloat>, RoundingMode, RoundingMode),
) -> bool {
    if *rm_re != Exact && *rm_im != Exact {
        return true;
    }
    let (_, o_re, o_im) = ComplexFloat::product_round(xs, Nearest, Nearest);
    (*rm_re != Exact || o_re == Equal) && (*rm_im != Exact || o_im == Equal)
}

pub fn exhaustive_complex_float_vec_rms_gen_var_2()
-> It<(Vec<ComplexFloat>, RoundingMode, RoundingMode)> {
    Box::new(
        exhaustive_pairs(
            exhaustive_vecs(exhaustive_complex_floats()),
            exhaustive_pairs_from_single(exhaustive_rounding_modes()),
        )
        .map(|(xs, (rm_re, rm_im))| (xs, rm_re, rm_im))
        .filter(complex_float_product_round_valid),
    )
}

pub(crate) fn complex_big_exponent_float_product_prec_round_valid(
    (xs, prec_re, prec_im, rm_re, rm_im): &(
        Vec<ComplexBigExponentFloat>,
        u64,
        u64,
        RoundingMode,
        RoundingMode,
    ),
) -> bool {
    if *rm_re != Exact && *rm_im != Exact {
        return true;
    }
    let (_, o_re, o_im) = ComplexBigExponentFloat::product_prec(xs, *prec_re, *prec_im);
    (*rm_re != Exact || o_re == Equal) && (*rm_im != Exact || o_im == Equal)
}

pub fn exhaustive_complex_big_exponent_float_vec_part_precs_and_rms_gen_var_2() -> It<(
    Vec<ComplexBigExponentFloat>,
    u64,
    u64,
    RoundingMode,
    RoundingMode,
)> {
    Box::new(
        exhaustive_pairs(
            exhaustive_vecs(exhaustive_complex_big_exponent_floats()),
            exhaustive_pairs(
                exhaustive_pairs_from_single(exhaustive_positive_primitive_ints()),
                exhaustive_pairs_from_single(exhaustive_rounding_modes()),
            ),
        )
        .map(|(xs, ((prec_re, prec_im), (rm_re, rm_im)))| (xs, prec_re, prec_im, rm_re, rm_im))
        .filter(complex_big_exponent_float_product_prec_round_valid),
    )
}

pub fn exhaustive_complex_float_pow_u_pair_gen() -> It<(ComplexFloat, u64)> {
    Box::new(exhaustive_pairs(
        exhaustive_complex_floats(),
        exhaustive_unsigneds(),
    ))
}

pub fn exhaustive_complex_float_pow_u_part_precs_gen() -> It<(ComplexFloat, u64, u64, u64)> {
    Box::new(
        exhaustive_pairs(
            exhaustive_pairs(exhaustive_complex_floats(), exhaustive_unsigneds()),
            exhaustive_pairs_from_single(exhaustive_positive_primitive_ints()),
        )
        .map(|((x, n), (prec_re, prec_im))| (x, n, prec_re, prec_im)),
    )
}

pub(crate) fn complex_float_pow_u_prec_round_valid(
    (x, n, prec_re, prec_im, rm_re, rm_im): &(
        ComplexFloat,
        u64,
        u64,
        u64,
        RoundingMode,
        RoundingMode,
    ),
) -> bool {
    if *rm_re != Exact && *rm_im != Exact {
        return true;
    }
    let (_, o_re, o_im) = x.pow_u_prec_ref(*n, *prec_re, *prec_im);
    (*rm_re != Exact || o_re == Equal) && (*rm_im != Exact || o_im == Equal)
}

pub fn exhaustive_complex_float_pow_u_part_precs_and_rms_gen()
-> It<(ComplexFloat, u64, u64, u64, RoundingMode, RoundingMode)> {
    Box::new(
        exhaustive_pairs(
            exhaustive_pairs(exhaustive_complex_floats(), exhaustive_unsigneds()),
            exhaustive_pairs(
                exhaustive_pairs_from_single(exhaustive_positive_primitive_ints()),
                exhaustive_pairs_from_single(exhaustive_rounding_modes()),
            ),
        )
        .map(|((x, n), ((prec_re, prec_im), (rm_re, rm_im)))| {
            (x, n, prec_re, prec_im, rm_re, rm_im)
        })
        .filter(complex_float_pow_u_prec_round_valid),
    )
}

pub(crate) fn complex_float_pow_u_round_valid(
    (x, n, rm_re, rm_im): &(ComplexFloat, u64, RoundingMode, RoundingMode),
) -> bool {
    if *rm_re != Exact && *rm_im != Exact {
        return true;
    }
    let (_, o_re, o_im) = x.pow_u_round_ref(*n, Nearest, Nearest);
    (*rm_re != Exact || o_re == Equal) && (*rm_im != Exact || o_im == Equal)
}

pub fn exhaustive_complex_float_pow_u_rms_gen()
-> It<(ComplexFloat, u64, RoundingMode, RoundingMode)> {
    Box::new(
        exhaustive_pairs(
            exhaustive_pairs(exhaustive_complex_floats(), exhaustive_unsigneds()),
            exhaustive_pairs_from_single(exhaustive_rounding_modes()),
        )
        .map(|((x, n), (rm_re, rm_im))| (x, n, rm_re, rm_im))
        .filter(complex_float_pow_u_round_valid),
    )
}

pub fn exhaustive_complex_big_exponent_float_pow_u_pair_gen() -> It<(ComplexBigExponentFloat, u64)>
{
    Box::new(
        exhaustive_pairs(
            exhaustive_complex_big_exponent_floats(),
            exhaustive_unsigneds(),
        )
        .filter(|(z, _)| {
            big_exponent_float_exponent_is_small(&z.real)
                && big_exponent_float_exponent_is_small(&z.imaginary)
        }),
    )
}

pub fn exhaustive_complex_big_exponent_float_pow_u_part_precs_gen()
-> It<(ComplexBigExponentFloat, u64, u64, u64)> {
    Box::new(
        exhaustive_pairs(
            exhaustive_pairs(
                exhaustive_complex_big_exponent_floats(),
                exhaustive_unsigneds(),
            ),
            exhaustive_pairs_from_single(exhaustive_positive_primitive_ints()),
        )
        .map(|((x, n), (prec_re, prec_im))| (x, n, prec_re, prec_im)),
    )
}

pub(crate) fn complex_big_exponent_float_pow_u_prec_round_valid(
    (x, n, prec_re, prec_im, rm_re, rm_im): &(
        ComplexBigExponentFloat,
        u64,
        u64,
        u64,
        RoundingMode,
        RoundingMode,
    ),
) -> bool {
    if *rm_re != Exact && *rm_im != Exact {
        return true;
    }
    let (_, o_re, o_im) = x.pow_u_prec_ref(*n, *prec_re, *prec_im);
    (*rm_re != Exact || o_re == Equal) && (*rm_im != Exact || o_im == Equal)
}

pub fn exhaustive_complex_big_exponent_float_pow_u_part_precs_and_rms_gen() -> It<(
    ComplexBigExponentFloat,
    u64,
    u64,
    u64,
    RoundingMode,
    RoundingMode,
)> {
    Box::new(
        exhaustive_pairs(
            exhaustive_pairs(
                exhaustive_complex_big_exponent_floats(),
                exhaustive_unsigneds(),
            ),
            exhaustive_pairs(
                exhaustive_pairs_from_single(exhaustive_positive_primitive_ints()),
                exhaustive_pairs_from_single(exhaustive_rounding_modes()),
            ),
        )
        .map(|((x, n), ((prec_re, prec_im), (rm_re, rm_im)))| {
            (x, n, prec_re, prec_im, rm_re, rm_im)
        })
        .filter(complex_big_exponent_float_pow_u_prec_round_valid),
    )
}

pub fn exhaustive_complex_float_pow_s_pair_gen() -> It<(ComplexFloat, i64)> {
    Box::new(exhaustive_pairs(
        exhaustive_complex_floats(),
        exhaustive_signeds(),
    ))
}

pub fn exhaustive_complex_float_pow_s_part_precs_gen() -> It<(ComplexFloat, i64, u64, u64)> {
    Box::new(
        exhaustive_pairs(
            exhaustive_pairs(exhaustive_complex_floats(), exhaustive_signeds()),
            exhaustive_pairs_from_single(exhaustive_positive_primitive_ints()),
        )
        .map(|((x, n), (prec_re, prec_im))| (x, n, prec_re, prec_im)),
    )
}

pub(crate) fn complex_float_pow_s_prec_round_valid(
    (x, n, prec_re, prec_im, rm_re, rm_im): &(
        ComplexFloat,
        i64,
        u64,
        u64,
        RoundingMode,
        RoundingMode,
    ),
) -> bool {
    if *rm_re != Exact && *rm_im != Exact {
        return true;
    }
    let (_, o_re, o_im) = x.pow_s_prec_ref(*n, *prec_re, *prec_im);
    (*rm_re != Exact || o_re == Equal) && (*rm_im != Exact || o_im == Equal)
}

pub fn exhaustive_complex_float_pow_s_part_precs_and_rms_gen()
-> It<(ComplexFloat, i64, u64, u64, RoundingMode, RoundingMode)> {
    Box::new(
        exhaustive_pairs(
            exhaustive_pairs(exhaustive_complex_floats(), exhaustive_signeds()),
            exhaustive_pairs(
                exhaustive_pairs_from_single(exhaustive_positive_primitive_ints()),
                exhaustive_pairs_from_single(exhaustive_rounding_modes()),
            ),
        )
        .map(|((x, n), ((prec_re, prec_im), (rm_re, rm_im)))| {
            (x, n, prec_re, prec_im, rm_re, rm_im)
        })
        .filter(complex_float_pow_s_prec_round_valid),
    )
}

pub(crate) fn complex_float_pow_s_round_valid(
    (x, n, rm_re, rm_im): &(ComplexFloat, i64, RoundingMode, RoundingMode),
) -> bool {
    if *rm_re != Exact && *rm_im != Exact {
        return true;
    }
    let (_, o_re, o_im) = x.pow_s_round_ref(*n, Nearest, Nearest);
    (*rm_re != Exact || o_re == Equal) && (*rm_im != Exact || o_im == Equal)
}

pub fn exhaustive_complex_float_pow_s_rms_gen()
-> It<(ComplexFloat, i64, RoundingMode, RoundingMode)> {
    Box::new(
        exhaustive_pairs(
            exhaustive_pairs(exhaustive_complex_floats(), exhaustive_signeds()),
            exhaustive_pairs_from_single(exhaustive_rounding_modes()),
        )
        .map(|((x, n), (rm_re, rm_im))| (x, n, rm_re, rm_im))
        .filter(complex_float_pow_s_round_valid),
    )
}

pub fn exhaustive_complex_big_exponent_float_pow_s_part_precs_gen()
-> It<(ComplexBigExponentFloat, i64, u64, u64)> {
    Box::new(
        exhaustive_pairs(
            exhaustive_pairs(
                exhaustive_complex_big_exponent_floats(),
                exhaustive_signeds(),
            ),
            exhaustive_pairs_from_single(exhaustive_positive_primitive_ints()),
        )
        .map(|((x, n), (prec_re, prec_im))| (x, n, prec_re, prec_im)),
    )
}

pub(crate) fn complex_big_exponent_float_pow_s_prec_round_valid(
    (x, n, prec_re, prec_im, rm_re, rm_im): &(
        ComplexBigExponentFloat,
        i64,
        u64,
        u64,
        RoundingMode,
        RoundingMode,
    ),
) -> bool {
    if *rm_re != Exact && *rm_im != Exact {
        return true;
    }
    let (_, o_re, o_im) = x.pow_s_prec_ref(*n, *prec_re, *prec_im);
    (*rm_re != Exact || o_re == Equal) && (*rm_im != Exact || o_im == Equal)
}

pub fn exhaustive_complex_big_exponent_float_pow_s_part_precs_and_rms_gen() -> It<(
    ComplexBigExponentFloat,
    i64,
    u64,
    u64,
    RoundingMode,
    RoundingMode,
)> {
    Box::new(
        exhaustive_pairs(
            exhaustive_pairs(
                exhaustive_complex_big_exponent_floats(),
                exhaustive_signeds(),
            ),
            exhaustive_pairs(
                exhaustive_pairs_from_single(exhaustive_positive_primitive_ints()),
                exhaustive_pairs_from_single(exhaustive_rounding_modes()),
            ),
        )
        .map(|((x, n), ((prec_re, prec_im), (rm_re, rm_im)))| {
            (x, n, prec_re, prec_im, rm_re, rm_im)
        })
        .filter(complex_big_exponent_float_pow_s_prec_round_valid),
    )
}

pub fn exhaustive_complex_float_pow_integer_pair_gen() -> It<(ComplexFloat, Integer)> {
    Box::new(exhaustive_pairs(
        exhaustive_complex_floats(),
        exhaustive_integers(),
    ))
}

pub fn exhaustive_complex_float_pow_integer_part_precs_gen() -> It<(ComplexFloat, Integer, u64, u64)>
{
    Box::new(
        exhaustive_pairs(
            exhaustive_pairs(exhaustive_complex_floats(), exhaustive_integers()),
            exhaustive_pairs_from_single(exhaustive_positive_primitive_ints()),
        )
        .map(|((x, n), (prec_re, prec_im))| (x, n, prec_re, prec_im)),
    )
}

pub(crate) fn complex_float_pow_integer_prec_round_valid(
    (x, n, prec_re, prec_im, rm_re, rm_im): &(
        ComplexFloat,
        Integer,
        u64,
        u64,
        RoundingMode,
        RoundingMode,
    ),
) -> bool {
    if *rm_re != Exact && *rm_im != Exact {
        return true;
    }
    let (_, o_re, o_im) = x.pow_integer_prec_ref_ref(n, *prec_re, *prec_im);
    (*rm_re != Exact || o_re == Equal) && (*rm_im != Exact || o_im == Equal)
}

pub fn exhaustive_complex_float_pow_integer_part_precs_and_rms_gen()
-> It<(ComplexFloat, Integer, u64, u64, RoundingMode, RoundingMode)> {
    Box::new(
        exhaustive_pairs(
            exhaustive_pairs(exhaustive_complex_floats(), exhaustive_integers()),
            exhaustive_pairs(
                exhaustive_pairs_from_single(exhaustive_positive_primitive_ints()),
                exhaustive_pairs_from_single(exhaustive_rounding_modes()),
            ),
        )
        .map(|((x, n), ((prec_re, prec_im), (rm_re, rm_im)))| {
            (x, n, prec_re, prec_im, rm_re, rm_im)
        })
        .filter(complex_float_pow_integer_prec_round_valid),
    )
}

pub(crate) fn complex_float_pow_integer_round_valid(
    (x, n, rm_re, rm_im): &(ComplexFloat, Integer, RoundingMode, RoundingMode),
) -> bool {
    if *rm_re != Exact && *rm_im != Exact {
        return true;
    }
    let (_, o_re, o_im) = x.pow_integer_round_ref_ref(n, Nearest, Nearest);
    (*rm_re != Exact || o_re == Equal) && (*rm_im != Exact || o_im == Equal)
}

pub fn exhaustive_complex_float_pow_integer_rms_gen()
-> It<(ComplexFloat, Integer, RoundingMode, RoundingMode)> {
    Box::new(
        exhaustive_pairs(
            exhaustive_pairs(exhaustive_complex_floats(), exhaustive_integers()),
            exhaustive_pairs_from_single(exhaustive_rounding_modes()),
        )
        .map(|((x, n), (rm_re, rm_im))| (x, n, rm_re, rm_im))
        .filter(complex_float_pow_integer_round_valid),
    )
}

pub fn exhaustive_complex_big_exponent_float_pow_integer_part_precs_gen()
-> It<(ComplexBigExponentFloat, Integer, u64, u64)> {
    Box::new(
        exhaustive_pairs(
            exhaustive_pairs(
                exhaustive_complex_big_exponent_floats(),
                exhaustive_integers(),
            ),
            exhaustive_pairs_from_single(exhaustive_positive_primitive_ints()),
        )
        .map(|((x, n), (prec_re, prec_im))| (x, n, prec_re, prec_im)),
    )
}

pub(crate) fn complex_big_exponent_float_pow_integer_prec_round_valid(
    (x, n, prec_re, prec_im, rm_re, rm_im): &(
        ComplexBigExponentFloat,
        Integer,
        u64,
        u64,
        RoundingMode,
        RoundingMode,
    ),
) -> bool {
    if *rm_re != Exact && *rm_im != Exact {
        return true;
    }
    let (_, o_re, o_im) = x.pow_integer_prec_ref_ref(n, *prec_re, *prec_im);
    (*rm_re != Exact || o_re == Equal) && (*rm_im != Exact || o_im == Equal)
}

pub fn exhaustive_complex_big_exponent_float_pow_integer_part_precs_and_rms_gen() -> It<(
    ComplexBigExponentFloat,
    Integer,
    u64,
    u64,
    RoundingMode,
    RoundingMode,
)> {
    Box::new(
        exhaustive_pairs(
            exhaustive_pairs(
                exhaustive_complex_big_exponent_floats(),
                exhaustive_integers(),
            ),
            exhaustive_pairs(
                exhaustive_pairs_from_single(exhaustive_positive_primitive_ints()),
                exhaustive_pairs_from_single(exhaustive_rounding_modes()),
            ),
        )
        .map(|((x, n), ((prec_re, prec_im), (rm_re, rm_im)))| {
            (x, n, prec_re, prec_im, rm_re, rm_im)
        })
        .filter(complex_big_exponent_float_pow_integer_prec_round_valid),
    )
}

// Whether the exponents are such that a power can be computed quickly: no part of y ln(x) is huge.
pub(crate) fn complex_float_power_is_fast((_, y): &(ComplexFloat, ComplexFloat)) -> bool {
    [&y.real, &y.imaginary]
        .into_iter()
        .all(|x| x.get_exponent().is_none_or(|e| e < 100))
}

pub fn exhaustive_complex_float_power_pair_gen() -> It<(ComplexFloat, ComplexFloat)> {
    Box::new(
        exhaustive_pairs_from_single(exhaustive_complex_floats())
            .filter(complex_float_power_is_fast),
    )
}

pub fn exhaustive_complex_float_power_part_precs_gen() -> It<(ComplexFloat, ComplexFloat, u64, u64)>
{
    Box::new(
        exhaustive_pairs(
            exhaustive_pairs_from_single(exhaustive_complex_floats())
                .filter(complex_float_power_is_fast),
            exhaustive_pairs_from_single(exhaustive_positive_primitive_ints()),
        )
        .map(|((x, y), (prec_re, prec_im))| (x, y, prec_re, prec_im)),
    )
}

pub(crate) fn complex_float_power_prec_round_valid(
    (x, y, prec_re, prec_im, rm_re, rm_im): &(
        ComplexFloat,
        ComplexFloat,
        u64,
        u64,
        RoundingMode,
        RoundingMode,
    ),
) -> bool {
    if *rm_re != Exact && *rm_im != Exact {
        return true;
    }
    let (_, o_re, o_im) = x.pow_prec_ref_ref(y, *prec_re, *prec_im);
    (*rm_re != Exact || o_re == Equal) && (*rm_im != Exact || o_im == Equal)
}

pub fn exhaustive_complex_float_power_part_precs_and_rms_gen() -> It<(
    ComplexFloat,
    ComplexFloat,
    u64,
    u64,
    RoundingMode,
    RoundingMode,
)> {
    Box::new(
        exhaustive_pairs(
            exhaustive_pairs_from_single(exhaustive_complex_floats())
                .filter(complex_float_power_is_fast),
            exhaustive_pairs(
                exhaustive_pairs_from_single(exhaustive_positive_primitive_ints()),
                exhaustive_pairs_from_single(exhaustive_rounding_modes()),
            ),
        )
        .map(|((x, y), ((prec_re, prec_im), (rm_re, rm_im)))| {
            (x, y, prec_re, prec_im, rm_re, rm_im)
        })
        .filter(complex_float_power_prec_round_valid),
    )
}

pub(crate) fn complex_float_power_round_valid(
    (x, y, rm_re, rm_im): &(ComplexFloat, ComplexFloat, RoundingMode, RoundingMode),
) -> bool {
    if *rm_re != Exact && *rm_im != Exact {
        return true;
    }
    let (_, o_re, o_im) = x.pow_round_ref_ref(y, Nearest, Nearest);
    (*rm_re != Exact || o_re == Equal) && (*rm_im != Exact || o_im == Equal)
}

pub fn exhaustive_complex_float_power_rms_gen()
-> It<(ComplexFloat, ComplexFloat, RoundingMode, RoundingMode)> {
    Box::new(
        exhaustive_pairs(
            exhaustive_pairs_from_single(exhaustive_complex_floats())
                .filter(complex_float_power_is_fast),
            exhaustive_pairs_from_single(exhaustive_rounding_modes()),
        )
        .map(|((x, y), (rm_re, rm_im))| (x, y, rm_re, rm_im))
        .filter(complex_float_power_round_valid),
    )
}

// Whether the exponents are such that a power can be computed quickly: no part of y ln(x) is huge.
pub(crate) fn complex_big_exponent_float_power_is_fast(
    (_, y): &(ComplexBigExponentFloat, ComplexBigExponentFloat),
) -> bool {
    [&y.real, &y.imaginary]
        .into_iter()
        .all(|x| x.get_exponent().is_none_or(|e| *e < 100u32))
}

pub fn exhaustive_complex_big_exponent_float_power_part_precs_gen()
-> It<(ComplexBigExponentFloat, ComplexBigExponentFloat, u64, u64)> {
    Box::new(
        exhaustive_pairs(
            exhaustive_pairs_from_single(exhaustive_complex_big_exponent_floats())
                .filter(complex_big_exponent_float_power_is_fast),
            exhaustive_pairs_from_single(exhaustive_positive_primitive_ints()),
        )
        .map(|((x, y), (prec_re, prec_im))| (x, y, prec_re, prec_im)),
    )
}

pub(crate) fn complex_big_exponent_float_power_prec_round_valid(
    (x, y, prec_re, prec_im, rm_re, rm_im): &(
        ComplexBigExponentFloat,
        ComplexBigExponentFloat,
        u64,
        u64,
        RoundingMode,
        RoundingMode,
    ),
) -> bool {
    if *rm_re != Exact && *rm_im != Exact {
        return true;
    }
    let (_, o_re, o_im) = x.pow_prec_ref_ref(y, *prec_re, *prec_im);
    (*rm_re != Exact || o_re == Equal) && (*rm_im != Exact || o_im == Equal)
}

pub fn exhaustive_complex_big_exponent_float_power_part_precs_and_rms_gen() -> It<(
    ComplexBigExponentFloat,
    ComplexBigExponentFloat,
    u64,
    u64,
    RoundingMode,
    RoundingMode,
)> {
    Box::new(
        exhaustive_pairs(
            exhaustive_pairs_from_single(exhaustive_complex_big_exponent_floats())
                .filter(complex_big_exponent_float_power_is_fast),
            exhaustive_pairs(
                exhaustive_pairs_from_single(exhaustive_positive_primitive_ints()),
                exhaustive_pairs_from_single(exhaustive_rounding_modes()),
            ),
        )
        .map(|((x, y), ((prec_re, prec_im), (rm_re, rm_im)))| {
            (x, y, prec_re, prec_im, rm_re, rm_im)
        })
        .filter(complex_big_exponent_float_power_prec_round_valid),
    )
}

// Whether the hyperbolic and trigonometric functions of a number can be computed quickly.
pub(crate) fn complex_big_exponent_float_hyperbolic_argument_is_small(
    x: &ComplexBigExponentFloat,
) -> bool {
    [&x.real, &x.imaginary].into_iter().all(|x| {
        big_exponent_float_exponential_argument_is_small(x)
            && big_exponent_float_trig_argument_is_small(x)
    })
}

pub(crate) fn complex_float_sinh_prec_round_valid(
    (x, prec_re, prec_im, rm_re, rm_im): &(ComplexFloat, u64, u64, RoundingMode, RoundingMode),
) -> bool {
    if *rm_re != Exact && *rm_im != Exact {
        return true;
    }
    let (_, o_re, o_im) = x.sinh_prec_ref(*prec_re, *prec_im);
    (*rm_re != Exact || o_re == Equal) && (*rm_im != Exact || o_im == Equal)
}

pub fn exhaustive_complex_float_sinh_part_precs_and_rms_gen()
-> It<(ComplexFloat, u64, u64, RoundingMode, RoundingMode)> {
    Box::new(
        exhaustive_pairs(
            exhaustive_complex_floats(),
            exhaustive_pairs(
                exhaustive_pairs_from_single(exhaustive_positive_primitive_ints()),
                exhaustive_pairs_from_single(exhaustive_rounding_modes()),
            ),
        )
        .map(|(x, ((prec_re, prec_im), (rm_re, rm_im)))| (x, prec_re, prec_im, rm_re, rm_im))
        .filter(complex_float_sinh_prec_round_valid),
    )
}

pub(crate) fn complex_float_sinh_round_valid(
    (x, rm_re, rm_im): &(ComplexFloat, RoundingMode, RoundingMode),
) -> bool {
    if *rm_re != Exact && *rm_im != Exact {
        return true;
    }
    let (_, o_re, o_im) = x.sinh_round_ref(Nearest, Nearest);
    (*rm_re != Exact || o_re == Equal) && (*rm_im != Exact || o_im == Equal)
}

pub fn exhaustive_complex_float_sinh_rms_gen() -> It<(ComplexFloat, RoundingMode, RoundingMode)> {
    Box::new(
        exhaustive_pairs(
            exhaustive_complex_floats(),
            exhaustive_pairs_from_single(exhaustive_rounding_modes()),
        )
        .map(|(x, (rm_re, rm_im))| (x, rm_re, rm_im))
        .filter(complex_float_sinh_round_valid),
    )
}

pub(crate) fn complex_float_cosh_prec_round_valid(
    (x, prec_re, prec_im, rm_re, rm_im): &(ComplexFloat, u64, u64, RoundingMode, RoundingMode),
) -> bool {
    if *rm_re != Exact && *rm_im != Exact {
        return true;
    }
    let (_, o_re, o_im) = x.cosh_prec_ref(*prec_re, *prec_im);
    (*rm_re != Exact || o_re == Equal) && (*rm_im != Exact || o_im == Equal)
}

pub fn exhaustive_complex_float_cosh_part_precs_and_rms_gen()
-> It<(ComplexFloat, u64, u64, RoundingMode, RoundingMode)> {
    Box::new(
        exhaustive_pairs(
            exhaustive_complex_floats(),
            exhaustive_pairs(
                exhaustive_pairs_from_single(exhaustive_positive_primitive_ints()),
                exhaustive_pairs_from_single(exhaustive_rounding_modes()),
            ),
        )
        .map(|(x, ((prec_re, prec_im), (rm_re, rm_im)))| (x, prec_re, prec_im, rm_re, rm_im))
        .filter(complex_float_cosh_prec_round_valid),
    )
}

pub(crate) fn complex_float_cosh_round_valid(
    (x, rm_re, rm_im): &(ComplexFloat, RoundingMode, RoundingMode),
) -> bool {
    if *rm_re != Exact && *rm_im != Exact {
        return true;
    }
    let (_, o_re, o_im) = x.cosh_round_ref(Nearest, Nearest);
    (*rm_re != Exact || o_re == Equal) && (*rm_im != Exact || o_im == Equal)
}

pub fn exhaustive_complex_float_cosh_rms_gen() -> It<(ComplexFloat, RoundingMode, RoundingMode)> {
    Box::new(
        exhaustive_pairs(
            exhaustive_complex_floats(),
            exhaustive_pairs_from_single(exhaustive_rounding_modes()),
        )
        .map(|(x, (rm_re, rm_im))| (x, rm_re, rm_im))
        .filter(complex_float_cosh_round_valid),
    )
}

pub(crate) fn complex_float_sinh_cosh_prec_round_valid(
    (x, prec_re, prec_im, rm_re, rm_im): &(ComplexFloat, u64, u64, RoundingMode, RoundingMode),
) -> bool {
    if *rm_re != Exact && *rm_im != Exact {
        return true;
    }
    let (_, _, (o_sinh_re, o_sinh_im), (o_cosh_re, o_cosh_im)) =
        x.sinh_cosh_prec_ref(*prec_re, *prec_im);
    (*rm_re != Exact || o_sinh_re == Equal && o_cosh_re == Equal)
        && (*rm_im != Exact || o_sinh_im == Equal && o_cosh_im == Equal)
}

pub fn exhaustive_complex_float_sinh_with_cosh_part_precs_and_rms_gen()
-> It<(ComplexFloat, u64, u64, RoundingMode, RoundingMode)> {
    Box::new(
        exhaustive_pairs(
            exhaustive_complex_floats(),
            exhaustive_pairs(
                exhaustive_pairs_from_single(exhaustive_positive_primitive_ints()),
                exhaustive_pairs_from_single(exhaustive_rounding_modes()),
            ),
        )
        .map(|(x, ((prec_re, prec_im), (rm_re, rm_im)))| (x, prec_re, prec_im, rm_re, rm_im))
        .filter(complex_float_sinh_cosh_prec_round_valid),
    )
}

pub(crate) fn complex_float_sinh_cosh_round_valid(
    (x, rm_re, rm_im): &(ComplexFloat, RoundingMode, RoundingMode),
) -> bool {
    if *rm_re != Exact && *rm_im != Exact {
        return true;
    }
    let (_, _, (o_sinh_re, o_sinh_im), (o_cosh_re, o_cosh_im)) =
        x.sinh_cosh_round_ref(Nearest, Nearest);
    (*rm_re != Exact || o_sinh_re == Equal && o_cosh_re == Equal)
        && (*rm_im != Exact || o_sinh_im == Equal && o_cosh_im == Equal)
}

pub fn exhaustive_complex_float_sinh_with_cosh_rms_gen()
-> It<(ComplexFloat, RoundingMode, RoundingMode)> {
    Box::new(
        exhaustive_pairs(
            exhaustive_complex_floats(),
            exhaustive_pairs_from_single(exhaustive_rounding_modes()),
        )
        .map(|(x, (rm_re, rm_im))| (x, rm_re, rm_im))
        .filter(complex_float_sinh_cosh_round_valid),
    )
}

pub fn exhaustive_complex_big_exponent_float_part_precs_gen_var_2()
-> It<(ComplexBigExponentFloat, u64, u64)> {
    Box::new(
        exhaustive_pairs(
            exhaustive_complex_big_exponent_floats(),
            exhaustive_pairs_from_single(exhaustive_positive_primitive_ints()),
        )
        .map(|(x, (prec_re, prec_im))| (x, prec_re, prec_im))
        .filter(|(x, _, _)| complex_big_exponent_float_hyperbolic_argument_is_small(x)),
    )
}

pub(crate) fn complex_big_exponent_float_sinh_prec_round_valid(
    (x, prec_re, prec_im, rm_re, rm_im): &(
        ComplexBigExponentFloat,
        u64,
        u64,
        RoundingMode,
        RoundingMode,
    ),
) -> bool {
    if !complex_big_exponent_float_hyperbolic_argument_is_small(x) {
        return false;
    }
    if *rm_re != Exact && *rm_im != Exact {
        return true;
    }
    let (_, o_re, o_im) = x.sinh_prec_ref(*prec_re, *prec_im);
    (*rm_re != Exact || o_re == Equal) && (*rm_im != Exact || o_im == Equal)
}

pub fn exhaustive_complex_big_exponent_float_sinh_part_precs_and_rms_gen() -> It<(
    ComplexBigExponentFloat,
    u64,
    u64,
    RoundingMode,
    RoundingMode,
)> {
    Box::new(
        exhaustive_pairs(
            exhaustive_complex_big_exponent_floats(),
            exhaustive_pairs(
                exhaustive_pairs_from_single(exhaustive_positive_primitive_ints()),
                exhaustive_pairs_from_single(exhaustive_rounding_modes()),
            ),
        )
        .map(|(x, ((prec_re, prec_im), (rm_re, rm_im)))| (x, prec_re, prec_im, rm_re, rm_im))
        .filter(complex_big_exponent_float_sinh_prec_round_valid),
    )
}

pub(crate) fn complex_big_exponent_float_cosh_prec_round_valid(
    (x, prec_re, prec_im, rm_re, rm_im): &(
        ComplexBigExponentFloat,
        u64,
        u64,
        RoundingMode,
        RoundingMode,
    ),
) -> bool {
    if !complex_big_exponent_float_hyperbolic_argument_is_small(x) {
        return false;
    }
    if *rm_re != Exact && *rm_im != Exact {
        return true;
    }
    let (_, o_re, o_im) = x.cosh_prec_ref(*prec_re, *prec_im);
    (*rm_re != Exact || o_re == Equal) && (*rm_im != Exact || o_im == Equal)
}

pub fn exhaustive_complex_big_exponent_float_cosh_part_precs_and_rms_gen() -> It<(
    ComplexBigExponentFloat,
    u64,
    u64,
    RoundingMode,
    RoundingMode,
)> {
    Box::new(
        exhaustive_pairs(
            exhaustive_complex_big_exponent_floats(),
            exhaustive_pairs(
                exhaustive_pairs_from_single(exhaustive_positive_primitive_ints()),
                exhaustive_pairs_from_single(exhaustive_rounding_modes()),
            ),
        )
        .map(|(x, ((prec_re, prec_im), (rm_re, rm_im)))| (x, prec_re, prec_im, rm_re, rm_im))
        .filter(complex_big_exponent_float_cosh_prec_round_valid),
    )
}

pub(crate) fn complex_big_exponent_float_sinh_cosh_prec_round_valid(
    (x, prec_re, prec_im, rm_re, rm_im): &(
        ComplexBigExponentFloat,
        u64,
        u64,
        RoundingMode,
        RoundingMode,
    ),
) -> bool {
    if !complex_big_exponent_float_hyperbolic_argument_is_small(x) {
        return false;
    }
    if *rm_re != Exact && *rm_im != Exact {
        return true;
    }
    let (_, _, (o_sinh_re, o_sinh_im), (o_cosh_re, o_cosh_im)) =
        x.sinh_cosh_prec_ref(*prec_re, *prec_im);
    (*rm_re != Exact || o_sinh_re == Equal && o_cosh_re == Equal)
        && (*rm_im != Exact || o_sinh_im == Equal && o_cosh_im == Equal)
}

pub fn exhaustive_complex_big_exponent_float_sinh_with_cosh_part_precs_and_rms_gen() -> It<(
    ComplexBigExponentFloat,
    u64,
    u64,
    RoundingMode,
    RoundingMode,
)> {
    Box::new(
        exhaustive_pairs(
            exhaustive_complex_big_exponent_floats(),
            exhaustive_pairs(
                exhaustive_pairs_from_single(exhaustive_positive_primitive_ints()),
                exhaustive_pairs_from_single(exhaustive_rounding_modes()),
            ),
        )
        .map(|(x, ((prec_re, prec_im), (rm_re, rm_im)))| (x, prec_re, prec_im, rm_re, rm_im))
        .filter(complex_big_exponent_float_sinh_cosh_prec_round_valid),
    )
}

pub(crate) fn gaussian_rational_sinh_prec_round_valid(
    (x, prec_re, prec_im, rm_re, rm_im): &(GaussianRational, u64, u64, RoundingMode, RoundingMode),
) -> bool {
    if *rm_re != Exact && *rm_im != Exact {
        return true;
    }
    let (_, o_re, o_im) =
        ComplexBigExponentFloat::sinh_gaussian_rational_prec_ref(x, *prec_re, *prec_im);
    (*rm_re != Exact || o_re == Equal) && (*rm_im != Exact || o_im == Equal)
}

pub fn exhaustive_gaussian_rational_sinh_part_precs_and_rms_gen()
-> It<(GaussianRational, u64, u64, RoundingMode, RoundingMode)> {
    Box::new(
        exhaustive_pairs(
            exhaustive_gaussian_rationals(),
            exhaustive_pairs(
                exhaustive_pairs_from_single(exhaustive_positive_primitive_ints()),
                exhaustive_pairs_from_single(exhaustive_rounding_modes()),
            ),
        )
        .map(|(x, ((prec_re, prec_im), (rm_re, rm_im)))| (x, prec_re, prec_im, rm_re, rm_im))
        .filter(gaussian_rational_sinh_prec_round_valid),
    )
}

pub(crate) fn gaussian_rational_cosh_prec_round_valid(
    (x, prec_re, prec_im, rm_re, rm_im): &(GaussianRational, u64, u64, RoundingMode, RoundingMode),
) -> bool {
    if *rm_re != Exact && *rm_im != Exact {
        return true;
    }
    let (_, o_re, o_im) =
        ComplexBigExponentFloat::cosh_gaussian_rational_prec_ref(x, *prec_re, *prec_im);
    (*rm_re != Exact || o_re == Equal) && (*rm_im != Exact || o_im == Equal)
}

pub fn exhaustive_gaussian_rational_cosh_part_precs_and_rms_gen()
-> It<(GaussianRational, u64, u64, RoundingMode, RoundingMode)> {
    Box::new(
        exhaustive_pairs(
            exhaustive_gaussian_rationals(),
            exhaustive_pairs(
                exhaustive_pairs_from_single(exhaustive_positive_primitive_ints()),
                exhaustive_pairs_from_single(exhaustive_rounding_modes()),
            ),
        )
        .map(|(x, ((prec_re, prec_im), (rm_re, rm_im)))| (x, prec_re, prec_im, rm_re, rm_im))
        .filter(gaussian_rational_cosh_prec_round_valid),
    )
}

pub(crate) fn gaussian_rational_sinh_cosh_prec_round_valid(
    (x, prec_re, prec_im, rm_re, rm_im): &(GaussianRational, u64, u64, RoundingMode, RoundingMode),
) -> bool {
    if *rm_re != Exact && *rm_im != Exact {
        return true;
    }
    let (_, _, (o_sinh_re, o_sinh_im), (o_cosh_re, o_cosh_im)) =
        ComplexBigExponentFloat::sinh_cosh_gaussian_rational_prec_ref(x, *prec_re, *prec_im);
    (*rm_re != Exact || o_sinh_re == Equal && o_cosh_re == Equal)
        && (*rm_im != Exact || o_sinh_im == Equal && o_cosh_im == Equal)
}

pub fn exhaustive_gaussian_rational_sinh_with_cosh_part_precs_and_rms_gen()
-> It<(GaussianRational, u64, u64, RoundingMode, RoundingMode)> {
    Box::new(
        exhaustive_pairs(
            exhaustive_gaussian_rationals(),
            exhaustive_pairs(
                exhaustive_pairs_from_single(exhaustive_positive_primitive_ints()),
                exhaustive_pairs_from_single(exhaustive_rounding_modes()),
            ),
        )
        .map(|(x, ((prec_re, prec_im), (rm_re, rm_im)))| (x, prec_re, prec_im, rm_re, rm_im))
        .filter(gaussian_rational_sinh_cosh_prec_round_valid),
    )
}

pub(crate) fn complex_float_gaussian_rational_power_part_precs_and_rms_valid(
    (x, y, prec_re, prec_im, rm_re, rm_im): &(
        ComplexFloat,
        GaussianRational,
        u64,
        u64,
        RoundingMode,
        RoundingMode,
    ),
) -> bool {
    if *rm_re != Exact && *rm_im != Exact {
        return true;
    }
    let (_, o_re, o_im) = x.pow_gaussian_rational_prec_ref_ref(y, *prec_re, *prec_im);
    (*rm_re != Exact || o_re == Equal) && (*rm_im != Exact || o_im == Equal)
}

pub fn exhaustive_complex_float_gaussian_rational_power_part_precs_and_rms_gen() -> It<(
    ComplexFloat,
    GaussianRational,
    u64,
    u64,
    RoundingMode,
    RoundingMode,
)> {
    Box::new(
        exhaustive_pairs(
            exhaustive_pairs(exhaustive_complex_floats(), exhaustive_gaussian_rationals()),
            exhaustive_pairs(
                exhaustive_pairs_from_single(exhaustive_positive_primitive_ints()),
                exhaustive_pairs_from_single(exhaustive_rounding_modes()),
            ),
        )
        .map(|((x, y), ((prec_re, prec_im), (rm_re, rm_im)))| {
            (x, y, prec_re, prec_im, rm_re, rm_im)
        })
        .filter(complex_float_gaussian_rational_power_part_precs_and_rms_valid),
    )
}

// Whether powers with this exponent can be computed quickly.
pub(crate) fn complex_float_part_exponents_are_moderate(y: &ComplexFloat) -> bool {
    [&y.real, &y.imaginary]
        .into_iter()
        .all(|x| x.get_exponent().is_none_or(|e| e < 100))
}

pub fn exhaustive_gaussian_rational_complex_float_power_part_precs_gen()
-> It<(GaussianRational, ComplexFloat, u64, u64)> {
    Box::new(
        exhaustive_pairs(
            exhaustive_pairs(exhaustive_gaussian_rationals(), exhaustive_complex_floats())
                .filter(|(_, y)| complex_float_part_exponents_are_moderate(y)),
            exhaustive_pairs_from_single(exhaustive_positive_primitive_ints()),
        )
        .map(|((x, y), (prec_re, prec_im))| (x, y, prec_re, prec_im)),
    )
}

pub(crate) fn gaussian_rational_complex_float_power_part_precs_and_rms_valid(
    (x, y, prec_re, prec_im, rm_re, rm_im): &(
        GaussianRational,
        ComplexFloat,
        u64,
        u64,
        RoundingMode,
        RoundingMode,
    ),
) -> bool {
    if *rm_re != Exact && *rm_im != Exact {
        return true;
    }
    let (_, o_re, o_im) =
        ComplexFloat::gaussian_rational_pow_prec_ref_ref(x, y, *prec_re, *prec_im);
    (*rm_re != Exact || o_re == Equal) && (*rm_im != Exact || o_im == Equal)
}

pub fn exhaustive_gaussian_rational_complex_float_power_part_precs_and_rms_gen() -> It<(
    GaussianRational,
    ComplexFloat,
    u64,
    u64,
    RoundingMode,
    RoundingMode,
)> {
    Box::new(
        exhaustive_pairs(
            exhaustive_pairs(exhaustive_gaussian_rationals(), exhaustive_complex_floats())
                .filter(|(_, y)| complex_float_part_exponents_are_moderate(y)),
            exhaustive_pairs(
                exhaustive_pairs_from_single(exhaustive_positive_primitive_ints()),
                exhaustive_pairs_from_single(exhaustive_rounding_modes()),
            ),
        )
        .map(|((x, y), ((prec_re, prec_im), (rm_re, rm_im)))| {
            (x, y, prec_re, prec_im, rm_re, rm_im)
        })
        .filter(gaussian_rational_complex_float_power_part_precs_and_rms_valid),
    )
}

pub(crate) fn complex_float_gaussian_rational_power_round_valid(
    (x, y, rm_re, rm_im): &(ComplexFloat, GaussianRational, RoundingMode, RoundingMode),
) -> bool {
    if *rm_re != Exact && *rm_im != Exact {
        return true;
    }
    let (_, o_re, o_im) = x.pow_gaussian_rational_round_ref_ref(y, Nearest, Nearest);
    (*rm_re != Exact || o_re == Equal) && (*rm_im != Exact || o_im == Equal)
}

pub fn exhaustive_complex_float_gaussian_rational_power_rms_gen()
-> It<(ComplexFloat, GaussianRational, RoundingMode, RoundingMode)> {
    Box::new(
        exhaustive_pairs(
            exhaustive_pairs(exhaustive_complex_floats(), exhaustive_gaussian_rationals()),
            exhaustive_pairs_from_single(exhaustive_rounding_modes()),
        )
        .map(|((x, y), (rm_re, rm_im))| (x, y, rm_re, rm_im))
        .filter(complex_float_gaussian_rational_power_round_valid),
    )
}

pub(crate) fn complex_big_exponent_float_gaussian_rational_power_part_precs_and_rms_valid(
    (x, y, prec_re, prec_im, rm_re, rm_im): &(
        ComplexBigExponentFloat,
        GaussianRational,
        u64,
        u64,
        RoundingMode,
        RoundingMode,
    ),
) -> bool {
    if *rm_re != Exact && *rm_im != Exact {
        return true;
    }
    let (_, o_re, o_im) = x.pow_gaussian_rational_prec_ref_ref(y, *prec_re, *prec_im);
    (*rm_re != Exact || o_re == Equal) && (*rm_im != Exact || o_im == Equal)
}

pub fn exhaustive_complex_big_exponent_float_gaussian_rational_power_part_precs_and_rms_gen() -> It<
    (
        ComplexBigExponentFloat,
        GaussianRational,
        u64,
        u64,
        RoundingMode,
        RoundingMode,
    ),
> {
    Box::new(
        exhaustive_pairs(
            exhaustive_pairs(
                exhaustive_complex_big_exponent_floats(),
                exhaustive_gaussian_rationals(),
            ),
            exhaustive_pairs(
                exhaustive_pairs_from_single(exhaustive_positive_primitive_ints()),
                exhaustive_pairs_from_single(exhaustive_rounding_modes()),
            ),
        )
        .map(|((x, y), ((prec_re, prec_im), (rm_re, rm_im)))| {
            (x, y, prec_re, prec_im, rm_re, rm_im)
        })
        .filter(complex_big_exponent_float_gaussian_rational_power_part_precs_and_rms_valid),
    )
}

// Whether powers with this exponent can be computed quickly.
pub(crate) fn complex_big_exponent_float_part_exponents_are_moderate(
    y: &ComplexBigExponentFloat,
) -> bool {
    [&y.real, &y.imaginary]
        .into_iter()
        .all(|x| x.get_exponent().is_none_or(|e| *e < 100u32))
}

pub fn exhaustive_gaussian_rational_complex_big_exponent_float_power_part_precs_gen()
-> It<(GaussianRational, ComplexBigExponentFloat, u64, u64)> {
    Box::new(
        exhaustive_pairs(
            exhaustive_pairs(
                exhaustive_gaussian_rationals(),
                exhaustive_complex_big_exponent_floats(),
            )
            .filter(|(_, y)| complex_big_exponent_float_part_exponents_are_moderate(y)),
            exhaustive_pairs_from_single(exhaustive_positive_primitive_ints()),
        )
        .map(|((x, y), (prec_re, prec_im))| (x, y, prec_re, prec_im)),
    )
}

pub(crate) fn gaussian_rational_complex_big_exponent_float_power_part_precs_and_rms_valid(
    (x, y, prec_re, prec_im, rm_re, rm_im): &(
        GaussianRational,
        ComplexBigExponentFloat,
        u64,
        u64,
        RoundingMode,
        RoundingMode,
    ),
) -> bool {
    if *rm_re != Exact && *rm_im != Exact {
        return true;
    }
    let (_, o_re, o_im) =
        ComplexBigExponentFloat::gaussian_rational_pow_prec_ref_ref(x, y, *prec_re, *prec_im);
    (*rm_re != Exact || o_re == Equal) && (*rm_im != Exact || o_im == Equal)
}

pub fn exhaustive_gaussian_rational_complex_big_exponent_float_power_part_precs_and_rms_gen() -> It<
    (
        GaussianRational,
        ComplexBigExponentFloat,
        u64,
        u64,
        RoundingMode,
        RoundingMode,
    ),
> {
    Box::new(
        exhaustive_pairs(
            exhaustive_pairs(
                exhaustive_gaussian_rationals(),
                exhaustive_complex_big_exponent_floats(),
            )
            .filter(|(_, y)| complex_big_exponent_float_part_exponents_are_moderate(y)),
            exhaustive_pairs(
                exhaustive_pairs_from_single(exhaustive_positive_primitive_ints()),
                exhaustive_pairs_from_single(exhaustive_rounding_modes()),
            ),
        )
        .map(|((x, y), ((prec_re, prec_im), (rm_re, rm_im)))| {
            (x, y, prec_re, prec_im, rm_re, rm_im)
        })
        .filter(gaussian_rational_complex_big_exponent_float_power_part_precs_and_rms_valid),
    )
}

pub fn exhaustive_gaussian_rational_pair_power_part_precs_gen()
-> It<(GaussianRational, GaussianRational, u64, u64)> {
    Box::new(
        exhaustive_pairs(
            exhaustive_pairs_from_single(exhaustive_gaussian_rationals()),
            exhaustive_pairs_from_single(exhaustive_positive_primitive_ints()),
        )
        .map(|((x, y), (prec_re, prec_im))| (x, y, prec_re, prec_im)),
    )
}

pub(crate) fn gaussian_rational_pair_power_part_precs_and_rms_valid(
    (x, y, prec_re, prec_im, rm_re, rm_im): &(
        GaussianRational,
        GaussianRational,
        u64,
        u64,
        RoundingMode,
        RoundingMode,
    ),
) -> bool {
    if *rm_re != Exact && *rm_im != Exact {
        return true;
    }
    let (_, o_re, o_im) = ComplexBigExponentFloat::gaussian_rational_pow_gaussian_rational_prec_ref(
        x, y, *prec_re, *prec_im,
    );
    (*rm_re != Exact || o_re == Equal) && (*rm_im != Exact || o_im == Equal)
}

pub fn exhaustive_gaussian_rational_pair_power_part_precs_and_rms_gen() -> It<(
    GaussianRational,
    GaussianRational,
    u64,
    u64,
    RoundingMode,
    RoundingMode,
)> {
    Box::new(
        exhaustive_pairs(
            exhaustive_pairs_from_single(exhaustive_gaussian_rationals()),
            exhaustive_pairs(
                exhaustive_pairs_from_single(exhaustive_positive_primitive_ints()),
                exhaustive_pairs_from_single(exhaustive_rounding_modes()),
            ),
        )
        .map(|((x, y), ((prec_re, prec_im), (rm_re, rm_im)))| {
            (x, y, prec_re, prec_im, rm_re, rm_im)
        })
        .filter(gaussian_rational_pair_power_part_precs_and_rms_valid),
    )
}

pub(crate) fn complex_float_tanh_prec_round_valid(
    (x, prec_re, prec_im, rm_re, rm_im): &(ComplexFloat, u64, u64, RoundingMode, RoundingMode),
) -> bool {
    if *rm_re != Exact && *rm_im != Exact {
        return true;
    }
    let (_, o_re, o_im) = x.tanh_prec_ref(*prec_re, *prec_im);
    (*rm_re != Exact || o_re == Equal) && (*rm_im != Exact || o_im == Equal)
}

pub fn exhaustive_complex_float_tanh_part_precs_and_rms_gen()
-> It<(ComplexFloat, u64, u64, RoundingMode, RoundingMode)> {
    Box::new(
        exhaustive_pairs(
            exhaustive_complex_floats(),
            exhaustive_pairs(
                exhaustive_pairs_from_single(exhaustive_positive_primitive_ints()),
                exhaustive_pairs_from_single(exhaustive_rounding_modes()),
            ),
        )
        .map(|(x, ((prec_re, prec_im), (rm_re, rm_im)))| (x, prec_re, prec_im, rm_re, rm_im))
        .filter(complex_float_tanh_prec_round_valid),
    )
}

pub(crate) fn complex_float_tanh_round_valid(
    (x, rm_re, rm_im): &(ComplexFloat, RoundingMode, RoundingMode),
) -> bool {
    if *rm_re != Exact && *rm_im != Exact {
        return true;
    }
    let (_, o_re, o_im) = x.tanh_round_ref(Nearest, Nearest);
    (*rm_re != Exact || o_re == Equal) && (*rm_im != Exact || o_im == Equal)
}

pub fn exhaustive_complex_float_tanh_rms_gen() -> It<(ComplexFloat, RoundingMode, RoundingMode)> {
    Box::new(
        exhaustive_pairs(
            exhaustive_complex_floats(),
            exhaustive_pairs_from_single(exhaustive_rounding_modes()),
        )
        .map(|(x, (rm_re, rm_im))| (x, rm_re, rm_im))
        .filter(complex_float_tanh_round_valid),
    )
}

pub(crate) fn complex_big_exponent_float_tanh_prec_round_valid(
    (x, prec_re, prec_im, rm_re, rm_im): &(
        ComplexBigExponentFloat,
        u64,
        u64,
        RoundingMode,
        RoundingMode,
    ),
) -> bool {
    if !complex_big_exponent_float_hyperbolic_argument_is_small(x) {
        return false;
    }
    if *rm_re != Exact && *rm_im != Exact {
        return true;
    }
    let (_, o_re, o_im) = x.tanh_prec_ref(*prec_re, *prec_im);
    (*rm_re != Exact || o_re == Equal) && (*rm_im != Exact || o_im == Equal)
}

pub fn exhaustive_complex_big_exponent_float_tanh_part_precs_and_rms_gen() -> It<(
    ComplexBigExponentFloat,
    u64,
    u64,
    RoundingMode,
    RoundingMode,
)> {
    Box::new(
        exhaustive_pairs(
            exhaustive_complex_big_exponent_floats(),
            exhaustive_pairs(
                exhaustive_pairs_from_single(exhaustive_positive_primitive_ints()),
                exhaustive_pairs_from_single(exhaustive_rounding_modes()),
            ),
        )
        .map(|(x, ((prec_re, prec_im), (rm_re, rm_im)))| (x, prec_re, prec_im, rm_re, rm_im))
        .filter(complex_big_exponent_float_tanh_prec_round_valid),
    )
}

pub(crate) fn gaussian_rational_tanh_prec_round_valid(
    (x, prec_re, prec_im, rm_re, rm_im): &(GaussianRational, u64, u64, RoundingMode, RoundingMode),
) -> bool {
    if *rm_re != Exact && *rm_im != Exact {
        return true;
    }
    let (_, o_re, o_im) =
        ComplexBigExponentFloat::tanh_gaussian_rational_prec_ref(x, *prec_re, *prec_im);
    (*rm_re != Exact || o_re == Equal) && (*rm_im != Exact || o_im == Equal)
}

pub fn exhaustive_gaussian_rational_tanh_part_precs_and_rms_gen()
-> It<(GaussianRational, u64, u64, RoundingMode, RoundingMode)> {
    Box::new(
        exhaustive_pairs(
            exhaustive_gaussian_rationals(),
            exhaustive_pairs(
                exhaustive_pairs_from_single(exhaustive_positive_primitive_ints()),
                exhaustive_pairs_from_single(exhaustive_rounding_modes()),
            ),
        )
        .map(|(x, ((prec_re, prec_im), (rm_re, rm_im)))| (x, prec_re, prec_im, rm_re, rm_im))
        .filter(gaussian_rational_tanh_prec_round_valid),
    )
}

pub fn exhaustive_gaussian_rational_unsigned_part_precs_gen()
-> It<(GaussianRational, u64, u64, u64)> {
    Box::new(
        exhaustive_pairs(
            exhaustive_pairs(exhaustive_gaussian_rationals(), exhaustive_unsigneds()),
            exhaustive_pairs_from_single(exhaustive_positive_primitive_ints()),
        )
        .map(|((x, n), (prec_re, prec_im))| (x, n, prec_re, prec_im)),
    )
}

pub fn exhaustive_gaussian_rational_signed_part_precs_gen() -> It<(GaussianRational, i64, u64, u64)>
{
    Box::new(
        exhaustive_pairs(
            exhaustive_pairs(exhaustive_gaussian_rationals(), exhaustive_signeds()),
            exhaustive_pairs_from_single(exhaustive_positive_primitive_ints()),
        )
        .map(|((x, n), (prec_re, prec_im))| (x, n, prec_re, prec_im)),
    )
}

pub(crate) fn complex_float_cbrt_prec_round_valid(
    (x, prec_re, prec_im, rm_re, rm_im): &(ComplexFloat, u64, u64, RoundingMode, RoundingMode),
) -> bool {
    if *rm_re != Exact && *rm_im != Exact {
        return true;
    }
    let (_, o_re, o_im) = x.cbrt_prec_ref(*prec_re, *prec_im);
    (*rm_re != Exact || o_re == Equal) && (*rm_im != Exact || o_im == Equal)
}

pub fn exhaustive_complex_float_cbrt_part_precs_and_rms_gen()
-> It<(ComplexFloat, u64, u64, RoundingMode, RoundingMode)> {
    Box::new(
        exhaustive_pairs(
            exhaustive_complex_floats(),
            exhaustive_pairs(
                exhaustive_pairs_from_single(exhaustive_positive_primitive_ints()),
                exhaustive_pairs_from_single(exhaustive_rounding_modes()),
            ),
        )
        .map(|(x, ((prec_re, prec_im), (rm_re, rm_im)))| (x, prec_re, prec_im, rm_re, rm_im))
        .filter(complex_float_cbrt_prec_round_valid),
    )
}

pub(crate) fn complex_float_cbrt_round_valid(
    (x, rm_re, rm_im): &(ComplexFloat, RoundingMode, RoundingMode),
) -> bool {
    if *rm_re != Exact && *rm_im != Exact {
        return true;
    }
    let (_, o_re, o_im) = x.cbrt_round_ref(Nearest, Nearest);
    (*rm_re != Exact || o_re == Equal) && (*rm_im != Exact || o_im == Equal)
}

pub fn exhaustive_complex_float_cbrt_rms_gen() -> It<(ComplexFloat, RoundingMode, RoundingMode)> {
    Box::new(
        exhaustive_pairs(
            exhaustive_complex_floats(),
            exhaustive_pairs_from_single(exhaustive_rounding_modes()),
        )
        .map(|(x, (rm_re, rm_im))| (x, rm_re, rm_im))
        .filter(complex_float_cbrt_round_valid),
    )
}

pub(crate) fn complex_big_exponent_float_cbrt_prec_round_valid(
    (x, prec_re, prec_im, rm_re, rm_im): &(
        ComplexBigExponentFloat,
        u64,
        u64,
        RoundingMode,
        RoundingMode,
    ),
) -> bool {
    if *rm_re != Exact && *rm_im != Exact {
        return true;
    }
    let (_, o_re, o_im) = x.cbrt_prec_ref(*prec_re, *prec_im);
    (*rm_re != Exact || o_re == Equal) && (*rm_im != Exact || o_im == Equal)
}

pub fn exhaustive_complex_big_exponent_float_cbrt_part_precs_and_rms_gen() -> It<(
    ComplexBigExponentFloat,
    u64,
    u64,
    RoundingMode,
    RoundingMode,
)> {
    Box::new(
        exhaustive_pairs(
            exhaustive_complex_big_exponent_floats(),
            exhaustive_pairs(
                exhaustive_pairs_from_single(exhaustive_positive_primitive_ints()),
                exhaustive_pairs_from_single(exhaustive_rounding_modes()),
            ),
        )
        .map(|(x, ((prec_re, prec_im), (rm_re, rm_im)))| (x, prec_re, prec_im, rm_re, rm_im))
        .filter(complex_big_exponent_float_cbrt_prec_round_valid),
    )
}

pub(crate) fn gaussian_rational_cbrt_prec_round_valid(
    (x, prec_re, prec_im, rm_re, rm_im): &(GaussianRational, u64, u64, RoundingMode, RoundingMode),
) -> bool {
    if *rm_re != Exact && *rm_im != Exact {
        return true;
    }
    let (_, o_re, o_im) =
        ComplexBigExponentFloat::cbrt_gaussian_rational_prec_ref(x, *prec_re, *prec_im);
    (*rm_re != Exact || o_re == Equal) && (*rm_im != Exact || o_im == Equal)
}

pub fn exhaustive_gaussian_rational_cbrt_part_precs_and_rms_gen()
-> It<(GaussianRational, u64, u64, RoundingMode, RoundingMode)> {
    Box::new(
        exhaustive_pairs(
            exhaustive_gaussian_rationals(),
            exhaustive_pairs(
                exhaustive_pairs_from_single(exhaustive_positive_primitive_ints()),
                exhaustive_pairs_from_single(exhaustive_rounding_modes()),
            ),
        )
        .map(|(x, ((prec_re, prec_im), (rm_re, rm_im)))| (x, prec_re, prec_im, rm_re, rm_im))
        .filter(gaussian_rational_cbrt_prec_round_valid),
    )
}

pub(crate) fn complex_float_root_u_prec_round_valid(
    (x, n, prec_re, prec_im, rm_re, rm_im): &(
        ComplexFloat,
        u64,
        u64,
        u64,
        RoundingMode,
        RoundingMode,
    ),
) -> bool {
    if *rm_re != Exact && *rm_im != Exact {
        return true;
    }
    let (_, o_re, o_im) = x.root_u_prec_ref(*n, *prec_re, *prec_im);
    (*rm_re != Exact || o_re == Equal) && (*rm_im != Exact || o_im == Equal)
}

pub fn exhaustive_complex_float_root_u_part_precs_and_rms_gen()
-> It<(ComplexFloat, u64, u64, u64, RoundingMode, RoundingMode)> {
    Box::new(
        exhaustive_pairs(
            exhaustive_pairs(exhaustive_complex_floats(), exhaustive_unsigneds()),
            exhaustive_pairs(
                exhaustive_pairs_from_single(exhaustive_positive_primitive_ints()),
                exhaustive_pairs_from_single(exhaustive_rounding_modes()),
            ),
        )
        .map(|((x, n), ((prec_re, prec_im), (rm_re, rm_im)))| {
            (x, n, prec_re, prec_im, rm_re, rm_im)
        })
        .filter(complex_float_root_u_prec_round_valid),
    )
}

pub(crate) fn complex_float_root_u_round_valid(
    (x, n, rm_re, rm_im): &(ComplexFloat, u64, RoundingMode, RoundingMode),
) -> bool {
    if *rm_re != Exact && *rm_im != Exact {
        return true;
    }
    let (_, o_re, o_im) = x.root_u_round_ref(*n, Nearest, Nearest);
    (*rm_re != Exact || o_re == Equal) && (*rm_im != Exact || o_im == Equal)
}

pub fn exhaustive_complex_float_root_u_rms_gen()
-> It<(ComplexFloat, u64, RoundingMode, RoundingMode)> {
    Box::new(
        exhaustive_pairs(
            exhaustive_pairs(exhaustive_complex_floats(), exhaustive_unsigneds()),
            exhaustive_pairs_from_single(exhaustive_rounding_modes()),
        )
        .map(|((x, n), (rm_re, rm_im))| (x, n, rm_re, rm_im))
        .filter(complex_float_root_u_round_valid),
    )
}

pub(crate) fn complex_big_exponent_float_root_u_prec_round_valid(
    (x, n, prec_re, prec_im, rm_re, rm_im): &(
        ComplexBigExponentFloat,
        u64,
        u64,
        u64,
        RoundingMode,
        RoundingMode,
    ),
) -> bool {
    if *rm_re != Exact && *rm_im != Exact {
        return true;
    }
    let (_, o_re, o_im) = x.root_u_prec_ref(*n, *prec_re, *prec_im);
    (*rm_re != Exact || o_re == Equal) && (*rm_im != Exact || o_im == Equal)
}

pub fn exhaustive_complex_big_exponent_float_root_u_part_precs_and_rms_gen() -> It<(
    ComplexBigExponentFloat,
    u64,
    u64,
    u64,
    RoundingMode,
    RoundingMode,
)> {
    Box::new(
        exhaustive_pairs(
            exhaustive_pairs(
                exhaustive_complex_big_exponent_floats(),
                exhaustive_unsigneds(),
            ),
            exhaustive_pairs(
                exhaustive_pairs_from_single(exhaustive_positive_primitive_ints()),
                exhaustive_pairs_from_single(exhaustive_rounding_modes()),
            ),
        )
        .map(|((x, n), ((prec_re, prec_im), (rm_re, rm_im)))| {
            (x, n, prec_re, prec_im, rm_re, rm_im)
        })
        .filter(complex_big_exponent_float_root_u_prec_round_valid),
    )
}

pub(crate) fn gaussian_rational_root_u_prec_round_valid(
    (x, n, prec_re, prec_im, rm_re, rm_im): &(
        GaussianRational,
        u64,
        u64,
        u64,
        RoundingMode,
        RoundingMode,
    ),
) -> bool {
    if *rm_re != Exact && *rm_im != Exact {
        return true;
    }
    let (_, o_re, o_im) =
        ComplexBigExponentFloat::root_u_gaussian_rational_prec_ref(x, *n, *prec_re, *prec_im);
    (*rm_re != Exact || o_re == Equal) && (*rm_im != Exact || o_im == Equal)
}

pub fn exhaustive_gaussian_rational_root_u_part_precs_and_rms_gen()
-> It<(GaussianRational, u64, u64, u64, RoundingMode, RoundingMode)> {
    Box::new(
        exhaustive_pairs(
            exhaustive_pairs(exhaustive_gaussian_rationals(), exhaustive_unsigneds()),
            exhaustive_pairs(
                exhaustive_pairs_from_single(exhaustive_positive_primitive_ints()),
                exhaustive_pairs_from_single(exhaustive_rounding_modes()),
            ),
        )
        .map(|((x, n), ((prec_re, prec_im), (rm_re, rm_im)))| {
            (x, n, prec_re, prec_im, rm_re, rm_im)
        })
        .filter(gaussian_rational_root_u_prec_round_valid),
    )
}

pub(crate) fn complex_float_root_s_prec_round_valid(
    (x, n, prec_re, prec_im, rm_re, rm_im): &(
        ComplexFloat,
        i64,
        u64,
        u64,
        RoundingMode,
        RoundingMode,
    ),
) -> bool {
    if *rm_re != Exact && *rm_im != Exact {
        return true;
    }
    let (_, o_re, o_im) = x.root_s_prec_ref(*n, *prec_re, *prec_im);
    (*rm_re != Exact || o_re == Equal) && (*rm_im != Exact || o_im == Equal)
}

pub fn exhaustive_complex_float_root_s_part_precs_and_rms_gen()
-> It<(ComplexFloat, i64, u64, u64, RoundingMode, RoundingMode)> {
    Box::new(
        exhaustive_pairs(
            exhaustive_pairs(exhaustive_complex_floats(), exhaustive_signeds()),
            exhaustive_pairs(
                exhaustive_pairs_from_single(exhaustive_positive_primitive_ints()),
                exhaustive_pairs_from_single(exhaustive_rounding_modes()),
            ),
        )
        .map(|((x, n), ((prec_re, prec_im), (rm_re, rm_im)))| {
            (x, n, prec_re, prec_im, rm_re, rm_im)
        })
        .filter(complex_float_root_s_prec_round_valid),
    )
}

pub(crate) fn complex_float_root_s_round_valid(
    (x, n, rm_re, rm_im): &(ComplexFloat, i64, RoundingMode, RoundingMode),
) -> bool {
    if *rm_re != Exact && *rm_im != Exact {
        return true;
    }
    let (_, o_re, o_im) = x.root_s_round_ref(*n, Nearest, Nearest);
    (*rm_re != Exact || o_re == Equal) && (*rm_im != Exact || o_im == Equal)
}

pub fn exhaustive_complex_float_root_s_rms_gen()
-> It<(ComplexFloat, i64, RoundingMode, RoundingMode)> {
    Box::new(
        exhaustive_pairs(
            exhaustive_pairs(exhaustive_complex_floats(), exhaustive_signeds()),
            exhaustive_pairs_from_single(exhaustive_rounding_modes()),
        )
        .map(|((x, n), (rm_re, rm_im))| (x, n, rm_re, rm_im))
        .filter(complex_float_root_s_round_valid),
    )
}

pub(crate) fn complex_big_exponent_float_root_s_prec_round_valid(
    (x, n, prec_re, prec_im, rm_re, rm_im): &(
        ComplexBigExponentFloat,
        i64,
        u64,
        u64,
        RoundingMode,
        RoundingMode,
    ),
) -> bool {
    if *rm_re != Exact && *rm_im != Exact {
        return true;
    }
    let (_, o_re, o_im) = x.root_s_prec_ref(*n, *prec_re, *prec_im);
    (*rm_re != Exact || o_re == Equal) && (*rm_im != Exact || o_im == Equal)
}

pub fn exhaustive_complex_big_exponent_float_root_s_part_precs_and_rms_gen() -> It<(
    ComplexBigExponentFloat,
    i64,
    u64,
    u64,
    RoundingMode,
    RoundingMode,
)> {
    Box::new(
        exhaustive_pairs(
            exhaustive_pairs(
                exhaustive_complex_big_exponent_floats(),
                exhaustive_signeds(),
            ),
            exhaustive_pairs(
                exhaustive_pairs_from_single(exhaustive_positive_primitive_ints()),
                exhaustive_pairs_from_single(exhaustive_rounding_modes()),
            ),
        )
        .map(|((x, n), ((prec_re, prec_im), (rm_re, rm_im)))| {
            (x, n, prec_re, prec_im, rm_re, rm_im)
        })
        .filter(complex_big_exponent_float_root_s_prec_round_valid),
    )
}

pub(crate) fn gaussian_rational_root_s_prec_round_valid(
    (x, n, prec_re, prec_im, rm_re, rm_im): &(
        GaussianRational,
        i64,
        u64,
        u64,
        RoundingMode,
        RoundingMode,
    ),
) -> bool {
    if *rm_re != Exact && *rm_im != Exact {
        return true;
    }
    let (_, o_re, o_im) =
        ComplexBigExponentFloat::root_s_gaussian_rational_prec_ref(x, *n, *prec_re, *prec_im);
    (*rm_re != Exact || o_re == Equal) && (*rm_im != Exact || o_im == Equal)
}

pub fn exhaustive_gaussian_rational_root_s_part_precs_and_rms_gen()
-> It<(GaussianRational, i64, u64, u64, RoundingMode, RoundingMode)> {
    Box::new(
        exhaustive_pairs(
            exhaustive_pairs(exhaustive_gaussian_rationals(), exhaustive_signeds()),
            exhaustive_pairs(
                exhaustive_pairs_from_single(exhaustive_positive_primitive_ints()),
                exhaustive_pairs_from_single(exhaustive_rounding_modes()),
            ),
        )
        .map(|((x, n), ((prec_re, prec_im), (rm_re, rm_im)))| {
            (x, n, prec_re, prec_im, rm_re, rm_im)
        })
        .filter(gaussian_rational_root_s_prec_round_valid),
    )
}

pub(crate) fn complex_float_compound_prec_round_valid(
    (x, n, prec_re, prec_im, rm_re, rm_im): &(
        ComplexFloat,
        i64,
        u64,
        u64,
        RoundingMode,
        RoundingMode,
    ),
) -> bool {
    if *rm_re != Exact && *rm_im != Exact {
        return true;
    }
    let (_, o_re, o_im) = x.compound_prec_ref(*n, *prec_re, *prec_im);
    (*rm_re != Exact || o_re == Equal) && (*rm_im != Exact || o_im == Equal)
}

pub fn exhaustive_complex_float_compound_part_precs_and_rms_gen()
-> It<(ComplexFloat, i64, u64, u64, RoundingMode, RoundingMode)> {
    Box::new(
        exhaustive_pairs(
            exhaustive_pairs(exhaustive_complex_floats(), exhaustive_signeds()),
            exhaustive_pairs(
                exhaustive_pairs_from_single(exhaustive_positive_primitive_ints()),
                exhaustive_pairs_from_single(exhaustive_rounding_modes()),
            ),
        )
        .map(|((x, n), ((prec_re, prec_im), (rm_re, rm_im)))| {
            (x, n, prec_re, prec_im, rm_re, rm_im)
        })
        .filter(complex_float_compound_prec_round_valid),
    )
}

pub(crate) fn complex_float_compound_round_valid(
    (x, n, rm_re, rm_im): &(ComplexFloat, i64, RoundingMode, RoundingMode),
) -> bool {
    if *rm_re != Exact && *rm_im != Exact {
        return true;
    }
    let (_, o_re, o_im) = x.compound_round_ref(*n, Nearest, Nearest);
    (*rm_re != Exact || o_re == Equal) && (*rm_im != Exact || o_im == Equal)
}

pub fn exhaustive_complex_float_compound_rms_gen()
-> It<(ComplexFloat, i64, RoundingMode, RoundingMode)> {
    Box::new(
        exhaustive_pairs(
            exhaustive_pairs(exhaustive_complex_floats(), exhaustive_signeds()),
            exhaustive_pairs_from_single(exhaustive_rounding_modes()),
        )
        .map(|((x, n), (rm_re, rm_im))| (x, n, rm_re, rm_im))
        .filter(complex_float_compound_round_valid),
    )
}

pub(crate) fn complex_big_exponent_float_compound_prec_round_valid(
    (x, n, prec_re, prec_im, rm_re, rm_im): &(
        ComplexBigExponentFloat,
        i64,
        u64,
        u64,
        RoundingMode,
        RoundingMode,
    ),
) -> bool {
    if *rm_re != Exact && *rm_im != Exact {
        return true;
    }
    let (_, o_re, o_im) = x.compound_prec_ref(*n, *prec_re, *prec_im);
    (*rm_re != Exact || o_re == Equal) && (*rm_im != Exact || o_im == Equal)
}

pub fn exhaustive_complex_big_exponent_float_compound_part_precs_and_rms_gen() -> It<(
    ComplexBigExponentFloat,
    i64,
    u64,
    u64,
    RoundingMode,
    RoundingMode,
)> {
    Box::new(
        exhaustive_pairs(
            exhaustive_pairs(
                exhaustive_complex_big_exponent_floats(),
                exhaustive_signeds(),
            ),
            exhaustive_pairs(
                exhaustive_pairs_from_single(exhaustive_positive_primitive_ints()),
                exhaustive_pairs_from_single(exhaustive_rounding_modes()),
            ),
        )
        .map(|((x, n), ((prec_re, prec_im), (rm_re, rm_im)))| {
            (x, n, prec_re, prec_im, rm_re, rm_im)
        })
        .filter(complex_big_exponent_float_compound_prec_round_valid),
    )
}

pub(crate) fn gaussian_rational_compound_prec_round_valid(
    (x, n, prec_re, prec_im, rm_re, rm_im): &(
        GaussianRational,
        i64,
        u64,
        u64,
        RoundingMode,
        RoundingMode,
    ),
) -> bool {
    if *rm_re != Exact && *rm_im != Exact {
        return true;
    }
    let (_, o_re, o_im) =
        ComplexBigExponentFloat::compound_gaussian_rational_prec_ref(x, *n, *prec_re, *prec_im);
    (*rm_re != Exact || o_re == Equal) && (*rm_im != Exact || o_im == Equal)
}

pub fn exhaustive_gaussian_rational_compound_part_precs_and_rms_gen()
-> It<(GaussianRational, i64, u64, u64, RoundingMode, RoundingMode)> {
    Box::new(
        exhaustive_pairs(
            exhaustive_pairs(exhaustive_gaussian_rationals(), exhaustive_signeds()),
            exhaustive_pairs(
                exhaustive_pairs_from_single(exhaustive_positive_primitive_ints()),
                exhaustive_pairs_from_single(exhaustive_rounding_modes()),
            ),
        )
        .map(|((x, n), ((prec_re, prec_im), (rm_re, rm_im)))| {
            (x, n, prec_re, prec_im, rm_re, rm_im)
        })
        .filter(gaussian_rational_compound_prec_round_valid),
    )
}

pub(crate) fn complex_float_asin_prec_round_valid(
    (x, prec_re, prec_im, rm_re, rm_im): &(ComplexFloat, u64, u64, RoundingMode, RoundingMode),
) -> bool {
    if *rm_re != Exact && *rm_im != Exact {
        return true;
    }
    let (_, o_re, o_im) = x.asin_prec_ref(*prec_re, *prec_im);
    (*rm_re != Exact || o_re == Equal) && (*rm_im != Exact || o_im == Equal)
}

pub fn exhaustive_complex_float_asin_part_precs_and_rms_gen()
-> It<(ComplexFloat, u64, u64, RoundingMode, RoundingMode)> {
    Box::new(
        exhaustive_pairs(
            exhaustive_complex_floats(),
            exhaustive_pairs(
                exhaustive_pairs_from_single(exhaustive_positive_primitive_ints()),
                exhaustive_pairs_from_single(exhaustive_rounding_modes()),
            ),
        )
        .map(|(x, ((prec_re, prec_im), (rm_re, rm_im)))| (x, prec_re, prec_im, rm_re, rm_im))
        .filter(complex_float_asin_prec_round_valid),
    )
}

pub(crate) fn complex_float_asin_round_valid(
    (x, rm_re, rm_im): &(ComplexFloat, RoundingMode, RoundingMode),
) -> bool {
    if *rm_re != Exact && *rm_im != Exact {
        return true;
    }
    let (_, o_re, o_im) = x.asin_round_ref(Nearest, Nearest);
    (*rm_re != Exact || o_re == Equal) && (*rm_im != Exact || o_im == Equal)
}

pub fn exhaustive_complex_float_asin_rms_gen() -> It<(ComplexFloat, RoundingMode, RoundingMode)> {
    Box::new(
        exhaustive_pairs(
            exhaustive_complex_floats(),
            exhaustive_pairs_from_single(exhaustive_rounding_modes()),
        )
        .map(|(x, (rm_re, rm_im))| (x, rm_re, rm_im))
        .filter(complex_float_asin_round_valid),
    )
}

pub(crate) fn complex_big_exponent_float_asin_prec_round_valid(
    (x, prec_re, prec_im, rm_re, rm_im): &(
        ComplexBigExponentFloat,
        u64,
        u64,
        RoundingMode,
        RoundingMode,
    ),
) -> bool {
    if *rm_re != Exact && *rm_im != Exact {
        return true;
    }
    let (_, o_re, o_im) = x.asin_prec_ref(*prec_re, *prec_im);
    (*rm_re != Exact || o_re == Equal) && (*rm_im != Exact || o_im == Equal)
}

pub fn exhaustive_complex_big_exponent_float_asin_part_precs_and_rms_gen() -> It<(
    ComplexBigExponentFloat,
    u64,
    u64,
    RoundingMode,
    RoundingMode,
)> {
    Box::new(
        exhaustive_pairs(
            exhaustive_complex_big_exponent_floats(),
            exhaustive_pairs(
                exhaustive_pairs_from_single(exhaustive_positive_primitive_ints()),
                exhaustive_pairs_from_single(exhaustive_rounding_modes()),
            ),
        )
        .map(|(x, ((prec_re, prec_im), (rm_re, rm_im)))| (x, prec_re, prec_im, rm_re, rm_im))
        .filter(complex_big_exponent_float_asin_prec_round_valid),
    )
}

pub(crate) fn gaussian_rational_asin_prec_round_valid(
    (x, prec_re, prec_im, rm_re, rm_im): &(GaussianRational, u64, u64, RoundingMode, RoundingMode),
) -> bool {
    if *rm_re != Exact && *rm_im != Exact {
        return true;
    }
    let (_, o_re, o_im) =
        ComplexBigExponentFloat::asin_gaussian_rational_prec_ref(x, *prec_re, *prec_im);
    (*rm_re != Exact || o_re == Equal) && (*rm_im != Exact || o_im == Equal)
}

pub fn exhaustive_gaussian_rational_asin_part_precs_and_rms_gen()
-> It<(GaussianRational, u64, u64, RoundingMode, RoundingMode)> {
    Box::new(
        exhaustive_pairs(
            exhaustive_gaussian_rationals(),
            exhaustive_pairs(
                exhaustive_pairs_from_single(exhaustive_positive_primitive_ints()),
                exhaustive_pairs_from_single(exhaustive_rounding_modes()),
            ),
        )
        .map(|(x, ((prec_re, prec_im), (rm_re, rm_im)))| (x, prec_re, prec_im, rm_re, rm_im))
        .filter(gaussian_rational_asin_prec_round_valid),
    )
}

pub(crate) fn complex_float_acos_prec_round_valid(
    (x, prec_re, prec_im, rm_re, rm_im): &(ComplexFloat, u64, u64, RoundingMode, RoundingMode),
) -> bool {
    if *rm_re != Exact && *rm_im != Exact {
        return true;
    }
    let (_, o_re, o_im) = x.acos_prec_ref(*prec_re, *prec_im);
    (*rm_re != Exact || o_re == Equal) && (*rm_im != Exact || o_im == Equal)
}

pub fn exhaustive_complex_float_acos_part_precs_and_rms_gen()
-> It<(ComplexFloat, u64, u64, RoundingMode, RoundingMode)> {
    Box::new(
        exhaustive_pairs(
            exhaustive_complex_floats(),
            exhaustive_pairs(
                exhaustive_pairs_from_single(exhaustive_positive_primitive_ints()),
                exhaustive_pairs_from_single(exhaustive_rounding_modes()),
            ),
        )
        .map(|(x, ((prec_re, prec_im), (rm_re, rm_im)))| (x, prec_re, prec_im, rm_re, rm_im))
        .filter(complex_float_acos_prec_round_valid),
    )
}

pub(crate) fn complex_float_acos_round_valid(
    (x, rm_re, rm_im): &(ComplexFloat, RoundingMode, RoundingMode),
) -> bool {
    if *rm_re != Exact && *rm_im != Exact {
        return true;
    }
    let (_, o_re, o_im) = x.acos_round_ref(Nearest, Nearest);
    (*rm_re != Exact || o_re == Equal) && (*rm_im != Exact || o_im == Equal)
}

pub fn exhaustive_complex_float_acos_rms_gen() -> It<(ComplexFloat, RoundingMode, RoundingMode)> {
    Box::new(
        exhaustive_pairs(
            exhaustive_complex_floats(),
            exhaustive_pairs_from_single(exhaustive_rounding_modes()),
        )
        .map(|(x, (rm_re, rm_im))| (x, rm_re, rm_im))
        .filter(complex_float_acos_round_valid),
    )
}

pub(crate) fn complex_big_exponent_float_acos_prec_round_valid(
    (x, prec_re, prec_im, rm_re, rm_im): &(
        ComplexBigExponentFloat,
        u64,
        u64,
        RoundingMode,
        RoundingMode,
    ),
) -> bool {
    if *rm_re != Exact && *rm_im != Exact {
        return true;
    }
    let (_, o_re, o_im) = x.acos_prec_ref(*prec_re, *prec_im);
    (*rm_re != Exact || o_re == Equal) && (*rm_im != Exact || o_im == Equal)
}

pub fn exhaustive_complex_big_exponent_float_acos_part_precs_and_rms_gen() -> It<(
    ComplexBigExponentFloat,
    u64,
    u64,
    RoundingMode,
    RoundingMode,
)> {
    Box::new(
        exhaustive_pairs(
            exhaustive_complex_big_exponent_floats(),
            exhaustive_pairs(
                exhaustive_pairs_from_single(exhaustive_positive_primitive_ints()),
                exhaustive_pairs_from_single(exhaustive_rounding_modes()),
            ),
        )
        .map(|(x, ((prec_re, prec_im), (rm_re, rm_im)))| (x, prec_re, prec_im, rm_re, rm_im))
        .filter(complex_big_exponent_float_acos_prec_round_valid),
    )
}

pub(crate) fn gaussian_rational_acos_prec_round_valid(
    (x, prec_re, prec_im, rm_re, rm_im): &(GaussianRational, u64, u64, RoundingMode, RoundingMode),
) -> bool {
    if *rm_re != Exact && *rm_im != Exact {
        return true;
    }
    let (_, o_re, o_im) =
        ComplexBigExponentFloat::acos_gaussian_rational_prec_ref(x, *prec_re, *prec_im);
    (*rm_re != Exact || o_re == Equal) && (*rm_im != Exact || o_im == Equal)
}

pub fn exhaustive_gaussian_rational_acos_part_precs_and_rms_gen()
-> It<(GaussianRational, u64, u64, RoundingMode, RoundingMode)> {
    Box::new(
        exhaustive_pairs(
            exhaustive_gaussian_rationals(),
            exhaustive_pairs(
                exhaustive_pairs_from_single(exhaustive_positive_primitive_ints()),
                exhaustive_pairs_from_single(exhaustive_rounding_modes()),
            ),
        )
        .map(|(x, ((prec_re, prec_im), (rm_re, rm_im)))| (x, prec_re, prec_im, rm_re, rm_im))
        .filter(gaussian_rational_acos_prec_round_valid),
    )
}

pub(crate) fn complex_float_atan_prec_round_valid(
    (x, prec_re, prec_im, rm_re, rm_im): &(ComplexFloat, u64, u64, RoundingMode, RoundingMode),
) -> bool {
    if *rm_re != Exact && *rm_im != Exact {
        return true;
    }
    let (_, o_re, o_im) = x.atan_prec_ref(*prec_re, *prec_im);
    (*rm_re != Exact || o_re == Equal) && (*rm_im != Exact || o_im == Equal)
}

pub fn exhaustive_complex_float_atan_part_precs_and_rms_gen()
-> It<(ComplexFloat, u64, u64, RoundingMode, RoundingMode)> {
    Box::new(
        exhaustive_pairs(
            exhaustive_complex_floats(),
            exhaustive_pairs(
                exhaustive_pairs_from_single(exhaustive_positive_primitive_ints()),
                exhaustive_pairs_from_single(exhaustive_rounding_modes()),
            ),
        )
        .map(|(x, ((prec_re, prec_im), (rm_re, rm_im)))| (x, prec_re, prec_im, rm_re, rm_im))
        .filter(complex_float_atan_prec_round_valid),
    )
}

pub(crate) fn complex_float_atan_round_valid(
    (x, rm_re, rm_im): &(ComplexFloat, RoundingMode, RoundingMode),
) -> bool {
    if *rm_re != Exact && *rm_im != Exact {
        return true;
    }
    let (_, o_re, o_im) = x.atan_round_ref(Nearest, Nearest);
    (*rm_re != Exact || o_re == Equal) && (*rm_im != Exact || o_im == Equal)
}

pub fn exhaustive_complex_float_atan_rms_gen() -> It<(ComplexFloat, RoundingMode, RoundingMode)> {
    Box::new(
        exhaustive_pairs(
            exhaustive_complex_floats(),
            exhaustive_pairs_from_single(exhaustive_rounding_modes()),
        )
        .map(|(x, (rm_re, rm_im))| (x, rm_re, rm_im))
        .filter(complex_float_atan_round_valid),
    )
}

pub(crate) fn complex_big_exponent_float_atan_prec_round_valid(
    (x, prec_re, prec_im, rm_re, rm_im): &(
        ComplexBigExponentFloat,
        u64,
        u64,
        RoundingMode,
        RoundingMode,
    ),
) -> bool {
    if *rm_re != Exact && *rm_im != Exact {
        return true;
    }
    let (_, o_re, o_im) = x.atan_prec_ref(*prec_re, *prec_im);
    (*rm_re != Exact || o_re == Equal) && (*rm_im != Exact || o_im == Equal)
}

pub fn exhaustive_complex_big_exponent_float_atan_part_precs_and_rms_gen() -> It<(
    ComplexBigExponentFloat,
    u64,
    u64,
    RoundingMode,
    RoundingMode,
)> {
    Box::new(
        exhaustive_pairs(
            exhaustive_complex_big_exponent_floats(),
            exhaustive_pairs(
                exhaustive_pairs_from_single(exhaustive_positive_primitive_ints()),
                exhaustive_pairs_from_single(exhaustive_rounding_modes()),
            ),
        )
        .map(|(x, ((prec_re, prec_im), (rm_re, rm_im)))| (x, prec_re, prec_im, rm_re, rm_im))
        .filter(complex_big_exponent_float_atan_prec_round_valid),
    )
}

pub(crate) fn gaussian_rational_atan_prec_round_valid(
    (x, prec_re, prec_im, rm_re, rm_im): &(GaussianRational, u64, u64, RoundingMode, RoundingMode),
) -> bool {
    if *rm_re != Exact && *rm_im != Exact {
        return true;
    }
    let (_, o_re, o_im) =
        ComplexBigExponentFloat::atan_gaussian_rational_prec_ref(x, *prec_re, *prec_im);
    (*rm_re != Exact || o_re == Equal) && (*rm_im != Exact || o_im == Equal)
}

pub fn exhaustive_gaussian_rational_atan_part_precs_and_rms_gen()
-> It<(GaussianRational, u64, u64, RoundingMode, RoundingMode)> {
    Box::new(
        exhaustive_pairs(
            exhaustive_gaussian_rationals(),
            exhaustive_pairs(
                exhaustive_pairs_from_single(exhaustive_positive_primitive_ints()),
                exhaustive_pairs_from_single(exhaustive_rounding_modes()),
            ),
        )
        .map(|(x, ((prec_re, prec_im), (rm_re, rm_im)))| (x, prec_re, prec_im, rm_re, rm_im))
        .filter(gaussian_rational_atan_prec_round_valid),
    )
}

pub(crate) fn complex_float_asinh_prec_round_valid(
    (x, prec_re, prec_im, rm_re, rm_im): &(ComplexFloat, u64, u64, RoundingMode, RoundingMode),
) -> bool {
    if *rm_re != Exact && *rm_im != Exact {
        return true;
    }
    let (_, o_re, o_im) = x.asinh_prec_ref(*prec_re, *prec_im);
    (*rm_re != Exact || o_re == Equal) && (*rm_im != Exact || o_im == Equal)
}

pub fn exhaustive_complex_float_asinh_part_precs_and_rms_gen()
-> It<(ComplexFloat, u64, u64, RoundingMode, RoundingMode)> {
    Box::new(
        exhaustive_pairs(
            exhaustive_complex_floats(),
            exhaustive_pairs(
                exhaustive_pairs_from_single(exhaustive_positive_primitive_ints()),
                exhaustive_pairs_from_single(exhaustive_rounding_modes()),
            ),
        )
        .map(|(x, ((prec_re, prec_im), (rm_re, rm_im)))| (x, prec_re, prec_im, rm_re, rm_im))
        .filter(complex_float_asinh_prec_round_valid),
    )
}

pub(crate) fn complex_float_asinh_round_valid(
    (x, rm_re, rm_im): &(ComplexFloat, RoundingMode, RoundingMode),
) -> bool {
    if *rm_re != Exact && *rm_im != Exact {
        return true;
    }
    let (_, o_re, o_im) = x.asinh_round_ref(Nearest, Nearest);
    (*rm_re != Exact || o_re == Equal) && (*rm_im != Exact || o_im == Equal)
}

pub fn exhaustive_complex_float_asinh_rms_gen() -> It<(ComplexFloat, RoundingMode, RoundingMode)> {
    Box::new(
        exhaustive_pairs(
            exhaustive_complex_floats(),
            exhaustive_pairs_from_single(exhaustive_rounding_modes()),
        )
        .map(|(x, (rm_re, rm_im))| (x, rm_re, rm_im))
        .filter(complex_float_asinh_round_valid),
    )
}

pub(crate) fn complex_big_exponent_float_asinh_prec_round_valid(
    (x, prec_re, prec_im, rm_re, rm_im): &(
        ComplexBigExponentFloat,
        u64,
        u64,
        RoundingMode,
        RoundingMode,
    ),
) -> bool {
    if *rm_re != Exact && *rm_im != Exact {
        return true;
    }
    let (_, o_re, o_im) = x.asinh_prec_ref(*prec_re, *prec_im);
    (*rm_re != Exact || o_re == Equal) && (*rm_im != Exact || o_im == Equal)
}

pub fn exhaustive_complex_big_exponent_float_asinh_part_precs_and_rms_gen() -> It<(
    ComplexBigExponentFloat,
    u64,
    u64,
    RoundingMode,
    RoundingMode,
)> {
    Box::new(
        exhaustive_pairs(
            exhaustive_complex_big_exponent_floats(),
            exhaustive_pairs(
                exhaustive_pairs_from_single(exhaustive_positive_primitive_ints()),
                exhaustive_pairs_from_single(exhaustive_rounding_modes()),
            ),
        )
        .map(|(x, ((prec_re, prec_im), (rm_re, rm_im)))| (x, prec_re, prec_im, rm_re, rm_im))
        .filter(complex_big_exponent_float_asinh_prec_round_valid),
    )
}

pub(crate) fn gaussian_rational_asinh_prec_round_valid(
    (x, prec_re, prec_im, rm_re, rm_im): &(GaussianRational, u64, u64, RoundingMode, RoundingMode),
) -> bool {
    if *rm_re != Exact && *rm_im != Exact {
        return true;
    }
    let (_, o_re, o_im) =
        ComplexBigExponentFloat::asinh_gaussian_rational_prec_ref(x, *prec_re, *prec_im);
    (*rm_re != Exact || o_re == Equal) && (*rm_im != Exact || o_im == Equal)
}

pub fn exhaustive_gaussian_rational_asinh_part_precs_and_rms_gen()
-> It<(GaussianRational, u64, u64, RoundingMode, RoundingMode)> {
    Box::new(
        exhaustive_pairs(
            exhaustive_gaussian_rationals(),
            exhaustive_pairs(
                exhaustive_pairs_from_single(exhaustive_positive_primitive_ints()),
                exhaustive_pairs_from_single(exhaustive_rounding_modes()),
            ),
        )
        .map(|(x, ((prec_re, prec_im), (rm_re, rm_im)))| (x, prec_re, prec_im, rm_re, rm_im))
        .filter(gaussian_rational_asinh_prec_round_valid),
    )
}

pub(crate) fn complex_float_acosh_prec_round_valid(
    (x, prec_re, prec_im, rm_re, rm_im): &(ComplexFloat, u64, u64, RoundingMode, RoundingMode),
) -> bool {
    if *rm_re != Exact && *rm_im != Exact {
        return true;
    }
    let (_, o_re, o_im) = x.acosh_prec_ref(*prec_re, *prec_im);
    (*rm_re != Exact || o_re == Equal) && (*rm_im != Exact || o_im == Equal)
}

pub fn exhaustive_complex_float_acosh_part_precs_and_rms_gen()
-> It<(ComplexFloat, u64, u64, RoundingMode, RoundingMode)> {
    Box::new(
        exhaustive_pairs(
            exhaustive_complex_floats(),
            exhaustive_pairs(
                exhaustive_pairs_from_single(exhaustive_positive_primitive_ints()),
                exhaustive_pairs_from_single(exhaustive_rounding_modes()),
            ),
        )
        .map(|(x, ((prec_re, prec_im), (rm_re, rm_im)))| (x, prec_re, prec_im, rm_re, rm_im))
        .filter(complex_float_acosh_prec_round_valid),
    )
}

pub(crate) fn complex_float_acosh_round_valid(
    (x, rm_re, rm_im): &(ComplexFloat, RoundingMode, RoundingMode),
) -> bool {
    if *rm_re != Exact && *rm_im != Exact {
        return true;
    }
    let (_, o_re, o_im) = x.acosh_round_ref(Nearest, Nearest);
    (*rm_re != Exact || o_re == Equal) && (*rm_im != Exact || o_im == Equal)
}

pub fn exhaustive_complex_float_acosh_rms_gen() -> It<(ComplexFloat, RoundingMode, RoundingMode)> {
    Box::new(
        exhaustive_pairs(
            exhaustive_complex_floats(),
            exhaustive_pairs_from_single(exhaustive_rounding_modes()),
        )
        .map(|(x, (rm_re, rm_im))| (x, rm_re, rm_im))
        .filter(complex_float_acosh_round_valid),
    )
}

pub(crate) fn complex_big_exponent_float_acosh_prec_round_valid(
    (x, prec_re, prec_im, rm_re, rm_im): &(
        ComplexBigExponentFloat,
        u64,
        u64,
        RoundingMode,
        RoundingMode,
    ),
) -> bool {
    if *rm_re != Exact && *rm_im != Exact {
        return true;
    }
    let (_, o_re, o_im) = x.acosh_prec_ref(*prec_re, *prec_im);
    (*rm_re != Exact || o_re == Equal) && (*rm_im != Exact || o_im == Equal)
}

pub fn exhaustive_complex_big_exponent_float_acosh_part_precs_and_rms_gen() -> It<(
    ComplexBigExponentFloat,
    u64,
    u64,
    RoundingMode,
    RoundingMode,
)> {
    Box::new(
        exhaustive_pairs(
            exhaustive_complex_big_exponent_floats(),
            exhaustive_pairs(
                exhaustive_pairs_from_single(exhaustive_positive_primitive_ints()),
                exhaustive_pairs_from_single(exhaustive_rounding_modes()),
            ),
        )
        .map(|(x, ((prec_re, prec_im), (rm_re, rm_im)))| (x, prec_re, prec_im, rm_re, rm_im))
        .filter(complex_big_exponent_float_acosh_prec_round_valid),
    )
}

pub(crate) fn gaussian_rational_acosh_prec_round_valid(
    (x, prec_re, prec_im, rm_re, rm_im): &(GaussianRational, u64, u64, RoundingMode, RoundingMode),
) -> bool {
    if *rm_re != Exact && *rm_im != Exact {
        return true;
    }
    let (_, o_re, o_im) =
        ComplexBigExponentFloat::acosh_gaussian_rational_prec_ref(x, *prec_re, *prec_im);
    (*rm_re != Exact || o_re == Equal) && (*rm_im != Exact || o_im == Equal)
}

pub fn exhaustive_gaussian_rational_acosh_part_precs_and_rms_gen()
-> It<(GaussianRational, u64, u64, RoundingMode, RoundingMode)> {
    Box::new(
        exhaustive_pairs(
            exhaustive_gaussian_rationals(),
            exhaustive_pairs(
                exhaustive_pairs_from_single(exhaustive_positive_primitive_ints()),
                exhaustive_pairs_from_single(exhaustive_rounding_modes()),
            ),
        )
        .map(|(x, ((prec_re, prec_im), (rm_re, rm_im)))| (x, prec_re, prec_im, rm_re, rm_im))
        .filter(gaussian_rational_acosh_prec_round_valid),
    )
}

pub(crate) fn complex_float_atanh_prec_round_valid(
    (x, prec_re, prec_im, rm_re, rm_im): &(ComplexFloat, u64, u64, RoundingMode, RoundingMode),
) -> bool {
    if *rm_re != Exact && *rm_im != Exact {
        return true;
    }
    let (_, o_re, o_im) = x.atanh_prec_ref(*prec_re, *prec_im);
    (*rm_re != Exact || o_re == Equal) && (*rm_im != Exact || o_im == Equal)
}

pub fn exhaustive_complex_float_atanh_part_precs_and_rms_gen()
-> It<(ComplexFloat, u64, u64, RoundingMode, RoundingMode)> {
    Box::new(
        exhaustive_pairs(
            exhaustive_complex_floats(),
            exhaustive_pairs(
                exhaustive_pairs_from_single(exhaustive_positive_primitive_ints()),
                exhaustive_pairs_from_single(exhaustive_rounding_modes()),
            ),
        )
        .map(|(x, ((prec_re, prec_im), (rm_re, rm_im)))| (x, prec_re, prec_im, rm_re, rm_im))
        .filter(complex_float_atanh_prec_round_valid),
    )
}

pub(crate) fn complex_float_atanh_round_valid(
    (x, rm_re, rm_im): &(ComplexFloat, RoundingMode, RoundingMode),
) -> bool {
    if *rm_re != Exact && *rm_im != Exact {
        return true;
    }
    let (_, o_re, o_im) = x.atanh_round_ref(Nearest, Nearest);
    (*rm_re != Exact || o_re == Equal) && (*rm_im != Exact || o_im == Equal)
}

pub fn exhaustive_complex_float_atanh_rms_gen() -> It<(ComplexFloat, RoundingMode, RoundingMode)> {
    Box::new(
        exhaustive_pairs(
            exhaustive_complex_floats(),
            exhaustive_pairs_from_single(exhaustive_rounding_modes()),
        )
        .map(|(x, (rm_re, rm_im))| (x, rm_re, rm_im))
        .filter(complex_float_atanh_round_valid),
    )
}

pub(crate) fn complex_big_exponent_float_atanh_prec_round_valid(
    (x, prec_re, prec_im, rm_re, rm_im): &(
        ComplexBigExponentFloat,
        u64,
        u64,
        RoundingMode,
        RoundingMode,
    ),
) -> bool {
    if *rm_re != Exact && *rm_im != Exact {
        return true;
    }
    let (_, o_re, o_im) = x.atanh_prec_ref(*prec_re, *prec_im);
    (*rm_re != Exact || o_re == Equal) && (*rm_im != Exact || o_im == Equal)
}

pub fn exhaustive_complex_big_exponent_float_atanh_part_precs_and_rms_gen() -> It<(
    ComplexBigExponentFloat,
    u64,
    u64,
    RoundingMode,
    RoundingMode,
)> {
    Box::new(
        exhaustive_pairs(
            exhaustive_complex_big_exponent_floats(),
            exhaustive_pairs(
                exhaustive_pairs_from_single(exhaustive_positive_primitive_ints()),
                exhaustive_pairs_from_single(exhaustive_rounding_modes()),
            ),
        )
        .map(|(x, ((prec_re, prec_im), (rm_re, rm_im)))| (x, prec_re, prec_im, rm_re, rm_im))
        .filter(complex_big_exponent_float_atanh_prec_round_valid),
    )
}

pub(crate) fn gaussian_rational_atanh_prec_round_valid(
    (x, prec_re, prec_im, rm_re, rm_im): &(GaussianRational, u64, u64, RoundingMode, RoundingMode),
) -> bool {
    if *rm_re != Exact && *rm_im != Exact {
        return true;
    }
    let (_, o_re, o_im) =
        ComplexBigExponentFloat::atanh_gaussian_rational_prec_ref(x, *prec_re, *prec_im);
    (*rm_re != Exact || o_re == Equal) && (*rm_im != Exact || o_im == Equal)
}

pub fn exhaustive_gaussian_rational_atanh_part_precs_and_rms_gen()
-> It<(GaussianRational, u64, u64, RoundingMode, RoundingMode)> {
    Box::new(
        exhaustive_pairs(
            exhaustive_gaussian_rationals(),
            exhaustive_pairs(
                exhaustive_pairs_from_single(exhaustive_positive_primitive_ints()),
                exhaustive_pairs_from_single(exhaustive_rounding_modes()),
            ),
        )
        .map(|(x, ((prec_re, prec_im), (rm_re, rm_im)))| (x, prec_re, prec_im, rm_re, rm_im))
        .filter(gaussian_rational_atanh_prec_round_valid),
    )
}

pub fn exhaustive_float_part_precs_gen() -> It<(Float, u64, u64)> {
    Box::new(
        exhaustive_pairs(
            exhaustive_floats(),
            exhaustive_pairs_from_single(exhaustive_positive_primitive_ints()),
        )
        .map(|(x, (prec_re, prec_im))| (x, prec_re, prec_im)),
    )
}

pub(crate) fn float_cis_prec_round_valid(
    (x, prec_re, prec_im, rm_re, rm_im): &(Float, u64, u64, RoundingMode, RoundingMode),
) -> bool {
    if *rm_re != Exact && *rm_im != Exact {
        return true;
    }
    let (_, o_re, o_im) = ComplexFloat::cis_prec_ref(x, *prec_re, *prec_im);
    (*rm_re != Exact || o_re == Equal) && (*rm_im != Exact || o_im == Equal)
}

pub fn exhaustive_float_cis_part_precs_and_rms_gen()
-> It<(Float, u64, u64, RoundingMode, RoundingMode)> {
    Box::new(
        exhaustive_pairs(
            exhaustive_floats(),
            exhaustive_pairs(
                exhaustive_pairs_from_single(exhaustive_positive_primitive_ints()),
                exhaustive_pairs_from_single(exhaustive_rounding_modes()),
            ),
        )
        .map(|(x, ((prec_re, prec_im), (rm_re, rm_im)))| (x, prec_re, prec_im, rm_re, rm_im))
        .filter(float_cis_prec_round_valid),
    )
}

pub(crate) fn float_cis_round_valid(
    (x, rm_re, rm_im): &(Float, RoundingMode, RoundingMode),
) -> bool {
    if *rm_re != Exact && *rm_im != Exact {
        return true;
    }
    let (_, o_re, o_im) = ComplexFloat::cis_round_ref(x, Nearest, Nearest);
    (*rm_re != Exact || o_re == Equal) && (*rm_im != Exact || o_im == Equal)
}

pub fn exhaustive_float_cis_rms_gen() -> It<(Float, RoundingMode, RoundingMode)> {
    Box::new(
        exhaustive_pairs(
            exhaustive_floats(),
            exhaustive_pairs_from_single(exhaustive_rounding_modes()),
        )
        .map(|(x, (rm_re, rm_im))| (x, rm_re, rm_im))
        .filter(float_cis_round_valid),
    )
}

pub(crate) fn float_cis_pi_prec_round_valid(
    (x, prec_re, prec_im, rm_re, rm_im): &(Float, u64, u64, RoundingMode, RoundingMode),
) -> bool {
    if *rm_re != Exact && *rm_im != Exact {
        return true;
    }
    let (_, o_re, o_im) = ComplexFloat::cis_pi_prec_ref(x, *prec_re, *prec_im);
    (*rm_re != Exact || o_re == Equal) && (*rm_im != Exact || o_im == Equal)
}

pub fn exhaustive_float_cis_pi_part_precs_and_rms_gen()
-> It<(Float, u64, u64, RoundingMode, RoundingMode)> {
    Box::new(
        exhaustive_pairs(
            exhaustive_floats(),
            exhaustive_pairs(
                exhaustive_pairs_from_single(exhaustive_positive_primitive_ints()),
                exhaustive_pairs_from_single(exhaustive_rounding_modes()),
            ),
        )
        .map(|(x, ((prec_re, prec_im), (rm_re, rm_im)))| (x, prec_re, prec_im, rm_re, rm_im))
        .filter(float_cis_pi_prec_round_valid),
    )
}

pub(crate) fn float_cis_pi_round_valid(
    (x, rm_re, rm_im): &(Float, RoundingMode, RoundingMode),
) -> bool {
    if *rm_re != Exact && *rm_im != Exact {
        return true;
    }
    let (_, o_re, o_im) = ComplexFloat::cis_pi_round_ref(x, Nearest, Nearest);
    (*rm_re != Exact || o_re == Equal) && (*rm_im != Exact || o_im == Equal)
}

pub fn exhaustive_float_cis_pi_rms_gen() -> It<(Float, RoundingMode, RoundingMode)> {
    Box::new(
        exhaustive_pairs(
            exhaustive_floats(),
            exhaustive_pairs_from_single(exhaustive_rounding_modes()),
        )
        .map(|(x, (rm_re, rm_im))| (x, rm_re, rm_im))
        .filter(float_cis_pi_round_valid),
    )
}

pub fn exhaustive_float_period_part_precs_gen() -> It<(Float, u64, u64, u64)> {
    Box::new(
        exhaustive_pairs(
            exhaustive_pairs(exhaustive_floats(), exhaustive_unsigneds()),
            exhaustive_pairs_from_single(exhaustive_positive_primitive_ints()),
        )
        .map(|((x, u), (prec_re, prec_im))| (x, u, prec_re, prec_im)),
    )
}

pub(crate) fn float_cis_with_period_prec_round_valid(
    (x, u, prec_re, prec_im, rm_re, rm_im): &(Float, u64, u64, u64, RoundingMode, RoundingMode),
) -> bool {
    if *rm_re != Exact && *rm_im != Exact {
        return true;
    }
    let (_, o_re, o_im) = ComplexFloat::cis_with_period_prec_ref(x, *u, *prec_re, *prec_im);
    (*rm_re != Exact || o_re == Equal) && (*rm_im != Exact || o_im == Equal)
}

pub fn exhaustive_float_cis_with_period_part_precs_and_rms_gen()
-> It<(Float, u64, u64, u64, RoundingMode, RoundingMode)> {
    Box::new(
        exhaustive_pairs(
            exhaustive_pairs(exhaustive_floats(), exhaustive_unsigneds()),
            exhaustive_pairs(
                exhaustive_pairs_from_single(exhaustive_positive_primitive_ints()),
                exhaustive_pairs_from_single(exhaustive_rounding_modes()),
            ),
        )
        .map(|((x, u), ((prec_re, prec_im), (rm_re, rm_im)))| {
            (x, u, prec_re, prec_im, rm_re, rm_im)
        })
        .filter(float_cis_with_period_prec_round_valid),
    )
}

pub(crate) fn float_cis_with_period_round_valid(
    (x, u, rm_re, rm_im): &(Float, u64, RoundingMode, RoundingMode),
) -> bool {
    if *rm_re != Exact && *rm_im != Exact {
        return true;
    }
    let (_, o_re, o_im) = ComplexFloat::cis_with_period_round_ref(x, *u, Nearest, Nearest);
    (*rm_re != Exact || o_re == Equal) && (*rm_im != Exact || o_im == Equal)
}

pub fn exhaustive_float_cis_with_period_rms_gen() -> It<(Float, u64, RoundingMode, RoundingMode)> {
    Box::new(
        exhaustive_pairs(
            exhaustive_pairs(exhaustive_floats(), exhaustive_unsigneds()),
            exhaustive_pairs_from_single(exhaustive_rounding_modes()),
        )
        .map(|((x, u), (rm_re, rm_im))| (x, u, rm_re, rm_im))
        .filter(float_cis_with_period_round_valid),
    )
}

pub fn exhaustive_big_exponent_float_cis_part_precs_gen() -> It<(BigExponentFloat, u64, u64)> {
    Box::new(
        exhaustive_pairs(
            exhaustive_big_exponent_floats(),
            exhaustive_pairs_from_single(exhaustive_positive_primitive_ints()),
        )
        .map(|(x, (prec_re, prec_im))| (x, prec_re, prec_im))
        .filter(|(x, ..)| big_exponent_float_trig_argument_is_small(x)),
    )
}

pub(crate) fn big_exponent_float_cis_prec_round_valid(
    (x, prec_re, prec_im, rm_re, rm_im): &(BigExponentFloat, u64, u64, RoundingMode, RoundingMode),
) -> bool {
    if *rm_re != Exact && *rm_im != Exact {
        return true;
    }
    let (_, o_re, o_im) = ComplexBigExponentFloat::cis_prec_ref(x, *prec_re, *prec_im);
    (*rm_re != Exact || o_re == Equal) && (*rm_im != Exact || o_im == Equal)
}

pub fn exhaustive_big_exponent_float_cis_part_precs_and_rms_gen()
-> It<(BigExponentFloat, u64, u64, RoundingMode, RoundingMode)> {
    Box::new(
        exhaustive_pairs(
            exhaustive_big_exponent_floats(),
            exhaustive_pairs(
                exhaustive_pairs_from_single(exhaustive_positive_primitive_ints()),
                exhaustive_pairs_from_single(exhaustive_rounding_modes()),
            ),
        )
        .map(|(x, ((prec_re, prec_im), (rm_re, rm_im)))| (x, prec_re, prec_im, rm_re, rm_im))
        .filter(|(x, ..)| big_exponent_float_trig_argument_is_small(x))
        .filter(big_exponent_float_cis_prec_round_valid),
    )
}

pub(crate) fn big_exponent_float_cis_pi_prec_round_valid(
    (x, prec_re, prec_im, rm_re, rm_im): &(BigExponentFloat, u64, u64, RoundingMode, RoundingMode),
) -> bool {
    if *rm_re != Exact && *rm_im != Exact {
        return true;
    }
    let (_, o_re, o_im) = ComplexBigExponentFloat::cis_pi_prec_ref(x, *prec_re, *prec_im);
    (*rm_re != Exact || o_re == Equal) && (*rm_im != Exact || o_im == Equal)
}

pub fn exhaustive_big_exponent_float_cis_pi_part_precs_and_rms_gen()
-> It<(BigExponentFloat, u64, u64, RoundingMode, RoundingMode)> {
    Box::new(
        exhaustive_pairs(
            exhaustive_big_exponent_floats(),
            exhaustive_pairs(
                exhaustive_pairs_from_single(exhaustive_positive_primitive_ints()),
                exhaustive_pairs_from_single(exhaustive_rounding_modes()),
            ),
        )
        .map(|(x, ((prec_re, prec_im), (rm_re, rm_im)))| (x, prec_re, prec_im, rm_re, rm_im))
        .filter(big_exponent_float_cis_pi_prec_round_valid),
    )
}

pub fn exhaustive_big_exponent_float_period_part_precs_gen() -> It<(BigExponentFloat, u64, u64, u64)>
{
    Box::new(
        exhaustive_pairs(
            exhaustive_pairs(exhaustive_big_exponent_floats(), exhaustive_unsigneds()),
            exhaustive_pairs_from_single(exhaustive_positive_primitive_ints()),
        )
        .map(|((x, u), (prec_re, prec_im))| (x, u, prec_re, prec_im)),
    )
}

pub(crate) fn big_exponent_float_cis_with_period_prec_round_valid(
    (x, u, prec_re, prec_im, rm_re, rm_im): &(
        BigExponentFloat,
        u64,
        u64,
        u64,
        RoundingMode,
        RoundingMode,
    ),
) -> bool {
    if *rm_re != Exact && *rm_im != Exact {
        return true;
    }
    let (_, o_re, o_im) =
        ComplexBigExponentFloat::cis_with_period_prec_ref(x, *u, *prec_re, *prec_im);
    (*rm_re != Exact || o_re == Equal) && (*rm_im != Exact || o_im == Equal)
}

pub fn exhaustive_big_exponent_float_cis_with_period_part_precs_and_rms_gen()
-> It<(BigExponentFloat, u64, u64, u64, RoundingMode, RoundingMode)> {
    Box::new(
        exhaustive_pairs(
            exhaustive_pairs(exhaustive_big_exponent_floats(), exhaustive_unsigneds()),
            exhaustive_pairs(
                exhaustive_pairs_from_single(exhaustive_positive_primitive_ints()),
                exhaustive_pairs_from_single(exhaustive_rounding_modes()),
            ),
        )
        .map(|((x, u), ((prec_re, prec_im), (rm_re, rm_im)))| {
            (x, u, prec_re, prec_im, rm_re, rm_im)
        })
        .filter(big_exponent_float_cis_with_period_prec_round_valid),
    )
}

pub fn exhaustive_rational_part_precs_gen() -> It<(Rational, u64, u64)> {
    Box::new(
        exhaustive_pairs(
            exhaustive_rationals(),
            exhaustive_pairs_from_single(exhaustive_positive_primitive_ints()),
        )
        .map(|(x, (prec_re, prec_im))| (x, prec_re, prec_im)),
    )
}

pub(crate) fn rational_cis_prec_round_valid(
    (x, prec_re, prec_im, rm_re, rm_im): &(Rational, u64, u64, RoundingMode, RoundingMode),
) -> bool {
    if *rm_re != Exact && *rm_im != Exact {
        return true;
    }
    let (_, o_re, o_im) = ComplexBigExponentFloat::cis_rational_prec_ref(x, *prec_re, *prec_im);
    (*rm_re != Exact || o_re == Equal) && (*rm_im != Exact || o_im == Equal)
}

pub fn exhaustive_rational_cis_part_precs_and_rms_gen()
-> It<(Rational, u64, u64, RoundingMode, RoundingMode)> {
    Box::new(
        exhaustive_pairs(
            exhaustive_rationals(),
            exhaustive_pairs(
                exhaustive_pairs_from_single(exhaustive_positive_primitive_ints()),
                exhaustive_pairs_from_single(exhaustive_rounding_modes()),
            ),
        )
        .map(|(x, ((prec_re, prec_im), (rm_re, rm_im)))| (x, prec_re, prec_im, rm_re, rm_im))
        .filter(rational_cis_prec_round_valid),
    )
}

pub(crate) fn rational_cis_pi_prec_round_valid(
    (x, prec_re, prec_im, rm_re, rm_im): &(Rational, u64, u64, RoundingMode, RoundingMode),
) -> bool {
    if *rm_re != Exact && *rm_im != Exact {
        return true;
    }
    let (_, o_re, o_im) = ComplexBigExponentFloat::cis_pi_rational_prec_ref(x, *prec_re, *prec_im);
    (*rm_re != Exact || o_re == Equal) && (*rm_im != Exact || o_im == Equal)
}

pub fn exhaustive_rational_cis_pi_part_precs_and_rms_gen()
-> It<(Rational, u64, u64, RoundingMode, RoundingMode)> {
    Box::new(
        exhaustive_pairs(
            exhaustive_rationals(),
            exhaustive_pairs(
                exhaustive_pairs_from_single(exhaustive_positive_primitive_ints()),
                exhaustive_pairs_from_single(exhaustive_rounding_modes()),
            ),
        )
        .map(|(x, ((prec_re, prec_im), (rm_re, rm_im)))| (x, prec_re, prec_im, rm_re, rm_im))
        .filter(rational_cis_pi_prec_round_valid),
    )
}

pub fn exhaustive_rational_period_part_precs_gen() -> It<(Rational, u64, u64, u64)> {
    Box::new(
        exhaustive_pairs(
            exhaustive_pairs(exhaustive_rationals(), exhaustive_unsigneds()),
            exhaustive_pairs_from_single(exhaustive_positive_primitive_ints()),
        )
        .map(|((x, u), (prec_re, prec_im))| (x, u, prec_re, prec_im)),
    )
}

pub(crate) fn rational_cis_with_period_prec_round_valid(
    (x, u, prec_re, prec_im, rm_re, rm_im): &(Rational, u64, u64, u64, RoundingMode, RoundingMode),
) -> bool {
    if *rm_re != Exact && *rm_im != Exact {
        return true;
    }
    let (_, o_re, o_im) =
        ComplexBigExponentFloat::cis_with_period_rational_prec_ref(x, *u, *prec_re, *prec_im);
    (*rm_re != Exact || o_re == Equal) && (*rm_im != Exact || o_im == Equal)
}

pub fn exhaustive_rational_cis_with_period_part_precs_and_rms_gen()
-> It<(Rational, u64, u64, u64, RoundingMode, RoundingMode)> {
    Box::new(
        exhaustive_pairs(
            exhaustive_pairs(exhaustive_rationals(), exhaustive_unsigneds()),
            exhaustive_pairs(
                exhaustive_pairs_from_single(exhaustive_positive_primitive_ints()),
                exhaustive_pairs_from_single(exhaustive_rounding_modes()),
            ),
        )
        .map(|((x, u), ((prec_re, prec_im), (rm_re, rm_im)))| {
            (x, u, prec_re, prec_im, rm_re, rm_im)
        })
        .filter(rational_cis_with_period_prec_round_valid),
    )
}

pub(crate) fn complex_float_acsc_prec_round_valid(
    (x, prec_re, prec_im, rm_re, rm_im): &(ComplexFloat, u64, u64, RoundingMode, RoundingMode),
) -> bool {
    if *rm_re != Exact && *rm_im != Exact {
        return true;
    }
    let (_, o_re, o_im) = x.acsc_prec_ref(*prec_re, *prec_im);
    (*rm_re != Exact || o_re == Equal) && (*rm_im != Exact || o_im == Equal)
}

pub fn exhaustive_complex_float_acsc_part_precs_and_rms_gen()
-> It<(ComplexFloat, u64, u64, RoundingMode, RoundingMode)> {
    Box::new(
        exhaustive_pairs(
            exhaustive_complex_floats(),
            exhaustive_pairs(
                exhaustive_pairs_from_single(exhaustive_positive_primitive_ints()),
                exhaustive_pairs_from_single(exhaustive_rounding_modes()),
            ),
        )
        .map(|(x, ((prec_re, prec_im), (rm_re, rm_im)))| (x, prec_re, prec_im, rm_re, rm_im))
        .filter(complex_float_acsc_prec_round_valid),
    )
}

pub(crate) fn complex_float_acsc_round_valid(
    (x, rm_re, rm_im): &(ComplexFloat, RoundingMode, RoundingMode),
) -> bool {
    if *rm_re != Exact && *rm_im != Exact {
        return true;
    }
    let (_, o_re, o_im) = x.acsc_round_ref(Nearest, Nearest);
    (*rm_re != Exact || o_re == Equal) && (*rm_im != Exact || o_im == Equal)
}

pub fn exhaustive_complex_float_acsc_rms_gen() -> It<(ComplexFloat, RoundingMode, RoundingMode)> {
    Box::new(
        exhaustive_pairs(
            exhaustive_complex_floats(),
            exhaustive_pairs_from_single(exhaustive_rounding_modes()),
        )
        .map(|(x, (rm_re, rm_im))| (x, rm_re, rm_im))
        .filter(complex_float_acsc_round_valid),
    )
}

pub(crate) fn complex_big_exponent_float_acsc_prec_round_valid(
    (x, prec_re, prec_im, rm_re, rm_im): &(
        ComplexBigExponentFloat,
        u64,
        u64,
        RoundingMode,
        RoundingMode,
    ),
) -> bool {
    if *rm_re != Exact && *rm_im != Exact {
        return true;
    }
    let (_, o_re, o_im) = x.acsc_prec_ref(*prec_re, *prec_im);
    (*rm_re != Exact || o_re == Equal) && (*rm_im != Exact || o_im == Equal)
}

pub fn exhaustive_complex_big_exponent_float_acsc_part_precs_and_rms_gen() -> It<(
    ComplexBigExponentFloat,
    u64,
    u64,
    RoundingMode,
    RoundingMode,
)> {
    Box::new(
        exhaustive_pairs(
            exhaustive_complex_big_exponent_floats(),
            exhaustive_pairs(
                exhaustive_pairs_from_single(exhaustive_positive_primitive_ints()),
                exhaustive_pairs_from_single(exhaustive_rounding_modes()),
            ),
        )
        .map(|(x, ((prec_re, prec_im), (rm_re, rm_im)))| (x, prec_re, prec_im, rm_re, rm_im))
        .filter(complex_big_exponent_float_acsc_prec_round_valid),
    )
}

pub(crate) fn gaussian_rational_acsc_prec_round_valid(
    (x, prec_re, prec_im, rm_re, rm_im): &(GaussianRational, u64, u64, RoundingMode, RoundingMode),
) -> bool {
    if *rm_re != Exact && *rm_im != Exact {
        return true;
    }
    let (_, o_re, o_im) =
        ComplexBigExponentFloat::acsc_gaussian_rational_prec_ref(x, *prec_re, *prec_im);
    (*rm_re != Exact || o_re == Equal) && (*rm_im != Exact || o_im == Equal)
}

pub fn exhaustive_gaussian_rational_acsc_part_precs_and_rms_gen()
-> It<(GaussianRational, u64, u64, RoundingMode, RoundingMode)> {
    Box::new(
        exhaustive_pairs(
            exhaustive_gaussian_rationals(),
            exhaustive_pairs(
                exhaustive_pairs_from_single(exhaustive_positive_primitive_ints()),
                exhaustive_pairs_from_single(exhaustive_rounding_modes()),
            ),
        )
        .map(|(x, ((prec_re, prec_im), (rm_re, rm_im)))| (x, prec_re, prec_im, rm_re, rm_im))
        .filter(gaussian_rational_acsc_prec_round_valid),
    )
}

pub(crate) fn complex_float_asec_prec_round_valid(
    (x, prec_re, prec_im, rm_re, rm_im): &(ComplexFloat, u64, u64, RoundingMode, RoundingMode),
) -> bool {
    if *rm_re != Exact && *rm_im != Exact {
        return true;
    }
    let (_, o_re, o_im) = x.asec_prec_ref(*prec_re, *prec_im);
    (*rm_re != Exact || o_re == Equal) && (*rm_im != Exact || o_im == Equal)
}

pub fn exhaustive_complex_float_asec_part_precs_and_rms_gen()
-> It<(ComplexFloat, u64, u64, RoundingMode, RoundingMode)> {
    Box::new(
        exhaustive_pairs(
            exhaustive_complex_floats(),
            exhaustive_pairs(
                exhaustive_pairs_from_single(exhaustive_positive_primitive_ints()),
                exhaustive_pairs_from_single(exhaustive_rounding_modes()),
            ),
        )
        .map(|(x, ((prec_re, prec_im), (rm_re, rm_im)))| (x, prec_re, prec_im, rm_re, rm_im))
        .filter(complex_float_asec_prec_round_valid),
    )
}

pub(crate) fn complex_float_asec_round_valid(
    (x, rm_re, rm_im): &(ComplexFloat, RoundingMode, RoundingMode),
) -> bool {
    if *rm_re != Exact && *rm_im != Exact {
        return true;
    }
    let (_, o_re, o_im) = x.asec_round_ref(Nearest, Nearest);
    (*rm_re != Exact || o_re == Equal) && (*rm_im != Exact || o_im == Equal)
}

pub fn exhaustive_complex_float_asec_rms_gen() -> It<(ComplexFloat, RoundingMode, RoundingMode)> {
    Box::new(
        exhaustive_pairs(
            exhaustive_complex_floats(),
            exhaustive_pairs_from_single(exhaustive_rounding_modes()),
        )
        .map(|(x, (rm_re, rm_im))| (x, rm_re, rm_im))
        .filter(complex_float_asec_round_valid),
    )
}

pub(crate) fn complex_big_exponent_float_asec_prec_round_valid(
    (x, prec_re, prec_im, rm_re, rm_im): &(
        ComplexBigExponentFloat,
        u64,
        u64,
        RoundingMode,
        RoundingMode,
    ),
) -> bool {
    if *rm_re != Exact && *rm_im != Exact {
        return true;
    }
    let (_, o_re, o_im) = x.asec_prec_ref(*prec_re, *prec_im);
    (*rm_re != Exact || o_re == Equal) && (*rm_im != Exact || o_im == Equal)
}

pub fn exhaustive_complex_big_exponent_float_asec_part_precs_and_rms_gen() -> It<(
    ComplexBigExponentFloat,
    u64,
    u64,
    RoundingMode,
    RoundingMode,
)> {
    Box::new(
        exhaustive_pairs(
            exhaustive_complex_big_exponent_floats(),
            exhaustive_pairs(
                exhaustive_pairs_from_single(exhaustive_positive_primitive_ints()),
                exhaustive_pairs_from_single(exhaustive_rounding_modes()),
            ),
        )
        .map(|(x, ((prec_re, prec_im), (rm_re, rm_im)))| (x, prec_re, prec_im, rm_re, rm_im))
        .filter(complex_big_exponent_float_asec_prec_round_valid),
    )
}

pub(crate) fn gaussian_rational_asec_prec_round_valid(
    (x, prec_re, prec_im, rm_re, rm_im): &(GaussianRational, u64, u64, RoundingMode, RoundingMode),
) -> bool {
    if *rm_re != Exact && *rm_im != Exact {
        return true;
    }
    let (_, o_re, o_im) =
        ComplexBigExponentFloat::asec_gaussian_rational_prec_ref(x, *prec_re, *prec_im);
    (*rm_re != Exact || o_re == Equal) && (*rm_im != Exact || o_im == Equal)
}

pub fn exhaustive_gaussian_rational_asec_part_precs_and_rms_gen()
-> It<(GaussianRational, u64, u64, RoundingMode, RoundingMode)> {
    Box::new(
        exhaustive_pairs(
            exhaustive_gaussian_rationals(),
            exhaustive_pairs(
                exhaustive_pairs_from_single(exhaustive_positive_primitive_ints()),
                exhaustive_pairs_from_single(exhaustive_rounding_modes()),
            ),
        )
        .map(|(x, ((prec_re, prec_im), (rm_re, rm_im)))| (x, prec_re, prec_im, rm_re, rm_im))
        .filter(gaussian_rational_asec_prec_round_valid),
    )
}

pub(crate) fn complex_float_acot_prec_round_valid(
    (x, prec_re, prec_im, rm_re, rm_im): &(ComplexFloat, u64, u64, RoundingMode, RoundingMode),
) -> bool {
    if *rm_re != Exact && *rm_im != Exact {
        return true;
    }
    let (_, o_re, o_im) = x.acot_prec_ref(*prec_re, *prec_im);
    (*rm_re != Exact || o_re == Equal) && (*rm_im != Exact || o_im == Equal)
}

pub fn exhaustive_complex_float_acot_part_precs_and_rms_gen()
-> It<(ComplexFloat, u64, u64, RoundingMode, RoundingMode)> {
    Box::new(
        exhaustive_pairs(
            exhaustive_complex_floats(),
            exhaustive_pairs(
                exhaustive_pairs_from_single(exhaustive_positive_primitive_ints()),
                exhaustive_pairs_from_single(exhaustive_rounding_modes()),
            ),
        )
        .map(|(x, ((prec_re, prec_im), (rm_re, rm_im)))| (x, prec_re, prec_im, rm_re, rm_im))
        .filter(complex_float_acot_prec_round_valid),
    )
}

pub(crate) fn complex_float_acot_round_valid(
    (x, rm_re, rm_im): &(ComplexFloat, RoundingMode, RoundingMode),
) -> bool {
    if *rm_re != Exact && *rm_im != Exact {
        return true;
    }
    let (_, o_re, o_im) = x.acot_round_ref(Nearest, Nearest);
    (*rm_re != Exact || o_re == Equal) && (*rm_im != Exact || o_im == Equal)
}

pub fn exhaustive_complex_float_acot_rms_gen() -> It<(ComplexFloat, RoundingMode, RoundingMode)> {
    Box::new(
        exhaustive_pairs(
            exhaustive_complex_floats(),
            exhaustive_pairs_from_single(exhaustive_rounding_modes()),
        )
        .map(|(x, (rm_re, rm_im))| (x, rm_re, rm_im))
        .filter(complex_float_acot_round_valid),
    )
}

pub(crate) fn complex_big_exponent_float_acot_prec_round_valid(
    (x, prec_re, prec_im, rm_re, rm_im): &(
        ComplexBigExponentFloat,
        u64,
        u64,
        RoundingMode,
        RoundingMode,
    ),
) -> bool {
    if *rm_re != Exact && *rm_im != Exact {
        return true;
    }
    let (_, o_re, o_im) = x.acot_prec_ref(*prec_re, *prec_im);
    (*rm_re != Exact || o_re == Equal) && (*rm_im != Exact || o_im == Equal)
}

pub fn exhaustive_complex_big_exponent_float_acot_part_precs_and_rms_gen() -> It<(
    ComplexBigExponentFloat,
    u64,
    u64,
    RoundingMode,
    RoundingMode,
)> {
    Box::new(
        exhaustive_pairs(
            exhaustive_complex_big_exponent_floats(),
            exhaustive_pairs(
                exhaustive_pairs_from_single(exhaustive_positive_primitive_ints()),
                exhaustive_pairs_from_single(exhaustive_rounding_modes()),
            ),
        )
        .map(|(x, ((prec_re, prec_im), (rm_re, rm_im)))| (x, prec_re, prec_im, rm_re, rm_im))
        .filter(complex_big_exponent_float_acot_prec_round_valid),
    )
}

pub(crate) fn gaussian_rational_acot_prec_round_valid(
    (x, prec_re, prec_im, rm_re, rm_im): &(GaussianRational, u64, u64, RoundingMode, RoundingMode),
) -> bool {
    if *rm_re != Exact && *rm_im != Exact {
        return true;
    }
    let (_, o_re, o_im) =
        ComplexBigExponentFloat::acot_gaussian_rational_prec_ref(x, *prec_re, *prec_im);
    (*rm_re != Exact || o_re == Equal) && (*rm_im != Exact || o_im == Equal)
}

pub fn exhaustive_gaussian_rational_acot_part_precs_and_rms_gen()
-> It<(GaussianRational, u64, u64, RoundingMode, RoundingMode)> {
    Box::new(
        exhaustive_pairs(
            exhaustive_gaussian_rationals(),
            exhaustive_pairs(
                exhaustive_pairs_from_single(exhaustive_positive_primitive_ints()),
                exhaustive_pairs_from_single(exhaustive_rounding_modes()),
            ),
        )
        .map(|(x, ((prec_re, prec_im), (rm_re, rm_im)))| (x, prec_re, prec_im, rm_re, rm_im))
        .filter(gaussian_rational_acot_prec_round_valid),
    )
}

pub(crate) fn complex_float_acsch_prec_round_valid(
    (x, prec_re, prec_im, rm_re, rm_im): &(ComplexFloat, u64, u64, RoundingMode, RoundingMode),
) -> bool {
    if *rm_re != Exact && *rm_im != Exact {
        return true;
    }
    let (_, o_re, o_im) = x.acsch_prec_ref(*prec_re, *prec_im);
    (*rm_re != Exact || o_re == Equal) && (*rm_im != Exact || o_im == Equal)
}

pub fn exhaustive_complex_float_acsch_part_precs_and_rms_gen()
-> It<(ComplexFloat, u64, u64, RoundingMode, RoundingMode)> {
    Box::new(
        exhaustive_pairs(
            exhaustive_complex_floats(),
            exhaustive_pairs(
                exhaustive_pairs_from_single(exhaustive_positive_primitive_ints()),
                exhaustive_pairs_from_single(exhaustive_rounding_modes()),
            ),
        )
        .map(|(x, ((prec_re, prec_im), (rm_re, rm_im)))| (x, prec_re, prec_im, rm_re, rm_im))
        .filter(complex_float_acsch_prec_round_valid),
    )
}

pub(crate) fn complex_float_acsch_round_valid(
    (x, rm_re, rm_im): &(ComplexFloat, RoundingMode, RoundingMode),
) -> bool {
    if *rm_re != Exact && *rm_im != Exact {
        return true;
    }
    let (_, o_re, o_im) = x.acsch_round_ref(Nearest, Nearest);
    (*rm_re != Exact || o_re == Equal) && (*rm_im != Exact || o_im == Equal)
}

pub fn exhaustive_complex_float_acsch_rms_gen() -> It<(ComplexFloat, RoundingMode, RoundingMode)> {
    Box::new(
        exhaustive_pairs(
            exhaustive_complex_floats(),
            exhaustive_pairs_from_single(exhaustive_rounding_modes()),
        )
        .map(|(x, (rm_re, rm_im))| (x, rm_re, rm_im))
        .filter(complex_float_acsch_round_valid),
    )
}

pub(crate) fn complex_big_exponent_float_acsch_prec_round_valid(
    (x, prec_re, prec_im, rm_re, rm_im): &(
        ComplexBigExponentFloat,
        u64,
        u64,
        RoundingMode,
        RoundingMode,
    ),
) -> bool {
    if *rm_re != Exact && *rm_im != Exact {
        return true;
    }
    let (_, o_re, o_im) = x.acsch_prec_ref(*prec_re, *prec_im);
    (*rm_re != Exact || o_re == Equal) && (*rm_im != Exact || o_im == Equal)
}

pub fn exhaustive_complex_big_exponent_float_acsch_part_precs_and_rms_gen() -> It<(
    ComplexBigExponentFloat,
    u64,
    u64,
    RoundingMode,
    RoundingMode,
)> {
    Box::new(
        exhaustive_pairs(
            exhaustive_complex_big_exponent_floats(),
            exhaustive_pairs(
                exhaustive_pairs_from_single(exhaustive_positive_primitive_ints()),
                exhaustive_pairs_from_single(exhaustive_rounding_modes()),
            ),
        )
        .map(|(x, ((prec_re, prec_im), (rm_re, rm_im)))| (x, prec_re, prec_im, rm_re, rm_im))
        .filter(complex_big_exponent_float_acsch_prec_round_valid),
    )
}

pub(crate) fn gaussian_rational_acsch_prec_round_valid(
    (x, prec_re, prec_im, rm_re, rm_im): &(GaussianRational, u64, u64, RoundingMode, RoundingMode),
) -> bool {
    if *rm_re != Exact && *rm_im != Exact {
        return true;
    }
    let (_, o_re, o_im) =
        ComplexBigExponentFloat::acsch_gaussian_rational_prec_ref(x, *prec_re, *prec_im);
    (*rm_re != Exact || o_re == Equal) && (*rm_im != Exact || o_im == Equal)
}

pub fn exhaustive_gaussian_rational_acsch_part_precs_and_rms_gen()
-> It<(GaussianRational, u64, u64, RoundingMode, RoundingMode)> {
    Box::new(
        exhaustive_pairs(
            exhaustive_gaussian_rationals(),
            exhaustive_pairs(
                exhaustive_pairs_from_single(exhaustive_positive_primitive_ints()),
                exhaustive_pairs_from_single(exhaustive_rounding_modes()),
            ),
        )
        .map(|(x, ((prec_re, prec_im), (rm_re, rm_im)))| (x, prec_re, prec_im, rm_re, rm_im))
        .filter(gaussian_rational_acsch_prec_round_valid),
    )
}

pub(crate) fn complex_float_asech_prec_round_valid(
    (x, prec_re, prec_im, rm_re, rm_im): &(ComplexFloat, u64, u64, RoundingMode, RoundingMode),
) -> bool {
    if *rm_re != Exact && *rm_im != Exact {
        return true;
    }
    let (_, o_re, o_im) = x.asech_prec_ref(*prec_re, *prec_im);
    (*rm_re != Exact || o_re == Equal) && (*rm_im != Exact || o_im == Equal)
}

pub fn exhaustive_complex_float_asech_part_precs_and_rms_gen()
-> It<(ComplexFloat, u64, u64, RoundingMode, RoundingMode)> {
    Box::new(
        exhaustive_pairs(
            exhaustive_complex_floats(),
            exhaustive_pairs(
                exhaustive_pairs_from_single(exhaustive_positive_primitive_ints()),
                exhaustive_pairs_from_single(exhaustive_rounding_modes()),
            ),
        )
        .map(|(x, ((prec_re, prec_im), (rm_re, rm_im)))| (x, prec_re, prec_im, rm_re, rm_im))
        .filter(complex_float_asech_prec_round_valid),
    )
}

pub(crate) fn complex_float_asech_round_valid(
    (x, rm_re, rm_im): &(ComplexFloat, RoundingMode, RoundingMode),
) -> bool {
    if *rm_re != Exact && *rm_im != Exact {
        return true;
    }
    let (_, o_re, o_im) = x.asech_round_ref(Nearest, Nearest);
    (*rm_re != Exact || o_re == Equal) && (*rm_im != Exact || o_im == Equal)
}

pub fn exhaustive_complex_float_asech_rms_gen() -> It<(ComplexFloat, RoundingMode, RoundingMode)> {
    Box::new(
        exhaustive_pairs(
            exhaustive_complex_floats(),
            exhaustive_pairs_from_single(exhaustive_rounding_modes()),
        )
        .map(|(x, (rm_re, rm_im))| (x, rm_re, rm_im))
        .filter(complex_float_asech_round_valid),
    )
}

pub(crate) fn complex_big_exponent_float_asech_prec_round_valid(
    (x, prec_re, prec_im, rm_re, rm_im): &(
        ComplexBigExponentFloat,
        u64,
        u64,
        RoundingMode,
        RoundingMode,
    ),
) -> bool {
    if *rm_re != Exact && *rm_im != Exact {
        return true;
    }
    let (_, o_re, o_im) = x.asech_prec_ref(*prec_re, *prec_im);
    (*rm_re != Exact || o_re == Equal) && (*rm_im != Exact || o_im == Equal)
}

pub fn exhaustive_complex_big_exponent_float_asech_part_precs_and_rms_gen() -> It<(
    ComplexBigExponentFloat,
    u64,
    u64,
    RoundingMode,
    RoundingMode,
)> {
    Box::new(
        exhaustive_pairs(
            exhaustive_complex_big_exponent_floats(),
            exhaustive_pairs(
                exhaustive_pairs_from_single(exhaustive_positive_primitive_ints()),
                exhaustive_pairs_from_single(exhaustive_rounding_modes()),
            ),
        )
        .map(|(x, ((prec_re, prec_im), (rm_re, rm_im)))| (x, prec_re, prec_im, rm_re, rm_im))
        .filter(complex_big_exponent_float_asech_prec_round_valid),
    )
}

pub(crate) fn gaussian_rational_asech_prec_round_valid(
    (x, prec_re, prec_im, rm_re, rm_im): &(GaussianRational, u64, u64, RoundingMode, RoundingMode),
) -> bool {
    if *rm_re != Exact && *rm_im != Exact {
        return true;
    }
    let (_, o_re, o_im) =
        ComplexBigExponentFloat::asech_gaussian_rational_prec_ref(x, *prec_re, *prec_im);
    (*rm_re != Exact || o_re == Equal) && (*rm_im != Exact || o_im == Equal)
}

pub fn exhaustive_gaussian_rational_asech_part_precs_and_rms_gen()
-> It<(GaussianRational, u64, u64, RoundingMode, RoundingMode)> {
    Box::new(
        exhaustive_pairs(
            exhaustive_gaussian_rationals(),
            exhaustive_pairs(
                exhaustive_pairs_from_single(exhaustive_positive_primitive_ints()),
                exhaustive_pairs_from_single(exhaustive_rounding_modes()),
            ),
        )
        .map(|(x, ((prec_re, prec_im), (rm_re, rm_im)))| (x, prec_re, prec_im, rm_re, rm_im))
        .filter(gaussian_rational_asech_prec_round_valid),
    )
}

pub(crate) fn complex_float_acoth_prec_round_valid(
    (x, prec_re, prec_im, rm_re, rm_im): &(ComplexFloat, u64, u64, RoundingMode, RoundingMode),
) -> bool {
    if *rm_re != Exact && *rm_im != Exact {
        return true;
    }
    let (_, o_re, o_im) = x.acoth_prec_ref(*prec_re, *prec_im);
    (*rm_re != Exact || o_re == Equal) && (*rm_im != Exact || o_im == Equal)
}

pub fn exhaustive_complex_float_acoth_part_precs_and_rms_gen()
-> It<(ComplexFloat, u64, u64, RoundingMode, RoundingMode)> {
    Box::new(
        exhaustive_pairs(
            exhaustive_complex_floats(),
            exhaustive_pairs(
                exhaustive_pairs_from_single(exhaustive_positive_primitive_ints()),
                exhaustive_pairs_from_single(exhaustive_rounding_modes()),
            ),
        )
        .map(|(x, ((prec_re, prec_im), (rm_re, rm_im)))| (x, prec_re, prec_im, rm_re, rm_im))
        .filter(complex_float_acoth_prec_round_valid),
    )
}

pub(crate) fn complex_float_acoth_round_valid(
    (x, rm_re, rm_im): &(ComplexFloat, RoundingMode, RoundingMode),
) -> bool {
    if *rm_re != Exact && *rm_im != Exact {
        return true;
    }
    let (_, o_re, o_im) = x.acoth_round_ref(Nearest, Nearest);
    (*rm_re != Exact || o_re == Equal) && (*rm_im != Exact || o_im == Equal)
}

pub fn exhaustive_complex_float_acoth_rms_gen() -> It<(ComplexFloat, RoundingMode, RoundingMode)> {
    Box::new(
        exhaustive_pairs(
            exhaustive_complex_floats(),
            exhaustive_pairs_from_single(exhaustive_rounding_modes()),
        )
        .map(|(x, (rm_re, rm_im))| (x, rm_re, rm_im))
        .filter(complex_float_acoth_round_valid),
    )
}

pub(crate) fn complex_big_exponent_float_acoth_prec_round_valid(
    (x, prec_re, prec_im, rm_re, rm_im): &(
        ComplexBigExponentFloat,
        u64,
        u64,
        RoundingMode,
        RoundingMode,
    ),
) -> bool {
    if *rm_re != Exact && *rm_im != Exact {
        return true;
    }
    let (_, o_re, o_im) = x.acoth_prec_ref(*prec_re, *prec_im);
    (*rm_re != Exact || o_re == Equal) && (*rm_im != Exact || o_im == Equal)
}

pub fn exhaustive_complex_big_exponent_float_acoth_part_precs_and_rms_gen() -> It<(
    ComplexBigExponentFloat,
    u64,
    u64,
    RoundingMode,
    RoundingMode,
)> {
    Box::new(
        exhaustive_pairs(
            exhaustive_complex_big_exponent_floats(),
            exhaustive_pairs(
                exhaustive_pairs_from_single(exhaustive_positive_primitive_ints()),
                exhaustive_pairs_from_single(exhaustive_rounding_modes()),
            ),
        )
        .map(|(x, ((prec_re, prec_im), (rm_re, rm_im)))| (x, prec_re, prec_im, rm_re, rm_im))
        .filter(complex_big_exponent_float_acoth_prec_round_valid),
    )
}

pub(crate) fn gaussian_rational_acoth_prec_round_valid(
    (x, prec_re, prec_im, rm_re, rm_im): &(GaussianRational, u64, u64, RoundingMode, RoundingMode),
) -> bool {
    if *rm_re != Exact && *rm_im != Exact {
        return true;
    }
    let (_, o_re, o_im) =
        ComplexBigExponentFloat::acoth_gaussian_rational_prec_ref(x, *prec_re, *prec_im);
    (*rm_re != Exact || o_re == Equal) && (*rm_im != Exact || o_im == Equal)
}

pub fn exhaustive_gaussian_rational_acoth_part_precs_and_rms_gen()
-> It<(GaussianRational, u64, u64, RoundingMode, RoundingMode)> {
    Box::new(
        exhaustive_pairs(
            exhaustive_gaussian_rationals(),
            exhaustive_pairs(
                exhaustive_pairs_from_single(exhaustive_positive_primitive_ints()),
                exhaustive_pairs_from_single(exhaustive_rounding_modes()),
            ),
        )
        .map(|(x, ((prec_re, prec_im), (rm_re, rm_im)))| (x, prec_re, prec_im, rm_re, rm_im))
        .filter(gaussian_rational_acoth_prec_round_valid),
    )
}

pub fn exhaustive_big_exponent_float_part_precs_gen() -> It<(BigExponentFloat, u64, u64)> {
    Box::new(
        exhaustive_pairs(
            exhaustive_big_exponent_floats(),
            exhaustive_pairs_from_single(exhaustive_positive_primitive_ints()),
        )
        .map(|(x, (prec_re, prec_im))| (x, prec_re, prec_im)),
    )
}

pub(crate) fn complex_float_lambert_w_prec_round_valid(
    (x, k, prec_re, prec_im, rm_re, rm_im): &(
        ComplexFloat,
        Integer,
        u64,
        u64,
        RoundingMode,
        RoundingMode,
    ),
) -> bool {
    if *rm_re != Exact && *rm_im != Exact {
        return true;
    }
    let (_, o_re, o_im) = x.lambert_w_prec_ref(k, *prec_re, *prec_im);
    (*rm_re != Exact || o_re == Equal) && (*rm_im != Exact || o_im == Equal)
}

pub fn exhaustive_complex_float_lambert_w_part_precs_and_rms_gen()
-> It<(ComplexFloat, Integer, u64, u64, RoundingMode, RoundingMode)> {
    Box::new(
        exhaustive_pairs(
            exhaustive_pairs(exhaustive_complex_floats(), exhaustive_integers()),
            exhaustive_pairs(
                exhaustive_pairs_from_single(exhaustive_positive_primitive_ints()),
                exhaustive_pairs_from_single(exhaustive_rounding_modes()),
            ),
        )
        .map(|((x, k), ((prec_re, prec_im), (rm_re, rm_im)))| {
            (x, k, prec_re, prec_im, rm_re, rm_im)
        })
        .filter(complex_float_lambert_w_prec_round_valid),
    )
}

pub(crate) fn complex_float_lambert_w_round_valid(
    (x, k, rm_re, rm_im): &(ComplexFloat, Integer, RoundingMode, RoundingMode),
) -> bool {
    if *rm_re != Exact && *rm_im != Exact {
        return true;
    }
    let (_, o_re, o_im) = x.lambert_w_round_ref(k, Nearest, Nearest);
    (*rm_re != Exact || o_re == Equal) && (*rm_im != Exact || o_im == Equal)
}

pub fn exhaustive_complex_float_lambert_w_rms_gen()
-> It<(ComplexFloat, Integer, RoundingMode, RoundingMode)> {
    Box::new(
        exhaustive_pairs(
            exhaustive_pairs(exhaustive_complex_floats(), exhaustive_integers()),
            exhaustive_pairs_from_single(exhaustive_rounding_modes()),
        )
        .map(|((x, k), (rm_re, rm_im))| (x, k, rm_re, rm_im))
        .filter(complex_float_lambert_w_round_valid),
    )
}

pub(crate) fn complex_big_exponent_float_lambert_w_prec_round_valid(
    (x, k, prec_re, prec_im, rm_re, rm_im): &(
        ComplexBigExponentFloat,
        Integer,
        u64,
        u64,
        RoundingMode,
        RoundingMode,
    ),
) -> bool {
    if *rm_re != Exact && *rm_im != Exact {
        return true;
    }
    let (_, o_re, o_im) = x.lambert_w_prec_ref(k, *prec_re, *prec_im);
    (*rm_re != Exact || o_re == Equal) && (*rm_im != Exact || o_im == Equal)
}

pub fn exhaustive_complex_big_exponent_float_lambert_w_part_precs_and_rms_gen() -> It<(
    ComplexBigExponentFloat,
    Integer,
    u64,
    u64,
    RoundingMode,
    RoundingMode,
)> {
    Box::new(
        exhaustive_pairs(
            exhaustive_pairs(
                exhaustive_complex_big_exponent_floats(),
                exhaustive_integers(),
            ),
            exhaustive_pairs(
                exhaustive_pairs_from_single(exhaustive_positive_primitive_ints()),
                exhaustive_pairs_from_single(exhaustive_rounding_modes()),
            ),
        )
        .map(|((x, k), ((prec_re, prec_im), (rm_re, rm_im)))| {
            (x, k, prec_re, prec_im, rm_re, rm_im)
        })
        .filter(complex_big_exponent_float_lambert_w_prec_round_valid),
    )
}

pub(crate) fn gaussian_rational_lambert_w_prec_round_valid(
    (x, k, prec_re, prec_im, rm_re, rm_im): &(
        GaussianRational,
        Integer,
        u64,
        u64,
        RoundingMode,
        RoundingMode,
    ),
) -> bool {
    if *rm_re != Exact && *rm_im != Exact {
        return true;
    }
    let (_, o_re, o_im) =
        ComplexBigExponentFloat::lambert_w_gaussian_rational_prec_ref(x, k, *prec_re, *prec_im);
    (*rm_re != Exact || o_re == Equal) && (*rm_im != Exact || o_im == Equal)
}

pub fn exhaustive_gaussian_rational_lambert_w_part_precs_and_rms_gen() -> It<(
    GaussianRational,
    Integer,
    u64,
    u64,
    RoundingMode,
    RoundingMode,
)> {
    Box::new(
        exhaustive_pairs(
            exhaustive_pairs(exhaustive_gaussian_rationals(), exhaustive_integers()),
            exhaustive_pairs(
                exhaustive_pairs_from_single(exhaustive_positive_primitive_ints()),
                exhaustive_pairs_from_single(exhaustive_rounding_modes()),
            ),
        )
        .map(|((x, k), ((prec_re, prec_im), (rm_re, rm_im)))| {
            (x, k, prec_re, prec_im, rm_re, rm_im)
        })
        .filter(gaussian_rational_lambert_w_prec_round_valid),
    )
}

pub(crate) fn complex_float_tree_t_prec_round_valid(
    (x, k, prec_re, prec_im, rm_re, rm_im): &(
        ComplexFloat,
        Integer,
        u64,
        u64,
        RoundingMode,
        RoundingMode,
    ),
) -> bool {
    if *rm_re != Exact && *rm_im != Exact {
        return true;
    }
    let (_, o_re, o_im) = x.tree_t_prec_ref(k, *prec_re, *prec_im);
    (*rm_re != Exact || o_re == Equal) && (*rm_im != Exact || o_im == Equal)
}

pub fn exhaustive_complex_float_tree_t_part_precs_and_rms_gen()
-> It<(ComplexFloat, Integer, u64, u64, RoundingMode, RoundingMode)> {
    Box::new(
        exhaustive_pairs(
            exhaustive_pairs(exhaustive_complex_floats(), exhaustive_integers()),
            exhaustive_pairs(
                exhaustive_pairs_from_single(exhaustive_positive_primitive_ints()),
                exhaustive_pairs_from_single(exhaustive_rounding_modes()),
            ),
        )
        .map(|((x, k), ((prec_re, prec_im), (rm_re, rm_im)))| {
            (x, k, prec_re, prec_im, rm_re, rm_im)
        })
        .filter(complex_float_tree_t_prec_round_valid),
    )
}

pub(crate) fn complex_float_tree_t_round_valid(
    (x, k, rm_re, rm_im): &(ComplexFloat, Integer, RoundingMode, RoundingMode),
) -> bool {
    if *rm_re != Exact && *rm_im != Exact {
        return true;
    }
    let (_, o_re, o_im) = x.tree_t_round_ref(k, Nearest, Nearest);
    (*rm_re != Exact || o_re == Equal) && (*rm_im != Exact || o_im == Equal)
}

pub fn exhaustive_complex_float_tree_t_rms_gen()
-> It<(ComplexFloat, Integer, RoundingMode, RoundingMode)> {
    Box::new(
        exhaustive_pairs(
            exhaustive_pairs(exhaustive_complex_floats(), exhaustive_integers()),
            exhaustive_pairs_from_single(exhaustive_rounding_modes()),
        )
        .map(|((x, k), (rm_re, rm_im))| (x, k, rm_re, rm_im))
        .filter(complex_float_tree_t_round_valid),
    )
}

pub(crate) fn complex_big_exponent_float_tree_t_prec_round_valid(
    (x, k, prec_re, prec_im, rm_re, rm_im): &(
        ComplexBigExponentFloat,
        Integer,
        u64,
        u64,
        RoundingMode,
        RoundingMode,
    ),
) -> bool {
    if *rm_re != Exact && *rm_im != Exact {
        return true;
    }
    let (_, o_re, o_im) = x.tree_t_prec_ref(k, *prec_re, *prec_im);
    (*rm_re != Exact || o_re == Equal) && (*rm_im != Exact || o_im == Equal)
}

pub fn exhaustive_complex_big_exponent_float_tree_t_part_precs_and_rms_gen() -> It<(
    ComplexBigExponentFloat,
    Integer,
    u64,
    u64,
    RoundingMode,
    RoundingMode,
)> {
    Box::new(
        exhaustive_pairs(
            exhaustive_pairs(
                exhaustive_complex_big_exponent_floats(),
                exhaustive_integers(),
            ),
            exhaustive_pairs(
                exhaustive_pairs_from_single(exhaustive_positive_primitive_ints()),
                exhaustive_pairs_from_single(exhaustive_rounding_modes()),
            ),
        )
        .map(|((x, k), ((prec_re, prec_im), (rm_re, rm_im)))| {
            (x, k, prec_re, prec_im, rm_re, rm_im)
        })
        .filter(complex_big_exponent_float_tree_t_prec_round_valid),
    )
}

pub(crate) fn gaussian_rational_tree_t_prec_round_valid(
    (x, k, prec_re, prec_im, rm_re, rm_im): &(
        GaussianRational,
        Integer,
        u64,
        u64,
        RoundingMode,
        RoundingMode,
    ),
) -> bool {
    if *rm_re != Exact && *rm_im != Exact {
        return true;
    }
    let (_, o_re, o_im) =
        ComplexBigExponentFloat::tree_t_gaussian_rational_prec_ref(x, k, *prec_re, *prec_im);
    (*rm_re != Exact || o_re == Equal) && (*rm_im != Exact || o_im == Equal)
}

pub fn exhaustive_gaussian_rational_tree_t_part_precs_and_rms_gen() -> It<(
    GaussianRational,
    Integer,
    u64,
    u64,
    RoundingMode,
    RoundingMode,
)> {
    Box::new(
        exhaustive_pairs(
            exhaustive_pairs(exhaustive_gaussian_rationals(), exhaustive_integers()),
            exhaustive_pairs(
                exhaustive_pairs_from_single(exhaustive_positive_primitive_ints()),
                exhaustive_pairs_from_single(exhaustive_rounding_modes()),
            ),
        )
        .map(|((x, k), ((prec_re, prec_im), (rm_re, rm_im)))| {
            (x, k, prec_re, prec_im, rm_re, rm_im)
        })
        .filter(gaussian_rational_tree_t_prec_round_valid),
    )
}

pub fn exhaustive_gaussian_rational_pow_integer_part_precs_gen()
-> It<(GaussianRational, Integer, u64, u64)> {
    Box::new(
        exhaustive_pairs(
            exhaustive_pairs(exhaustive_gaussian_rationals(), exhaustive_integers()),
            exhaustive_pairs_from_single(exhaustive_positive_primitive_ints()),
        )
        .map(|((x, n), (prec_re, prec_im))| (x, n, prec_re, prec_im)),
    )
}

pub(crate) fn complex_float_agm_prec_round_valid(
    (x, y, prec_re, prec_im, rm_re, rm_im): &(
        ComplexFloat,
        ComplexFloat,
        u64,
        u64,
        RoundingMode,
        RoundingMode,
    ),
) -> bool {
    if *rm_re != Exact && *rm_im != Exact {
        return true;
    }
    let (_, o_re, o_im) = x.agm_prec_ref_ref(y, *prec_re, *prec_im);
    (*rm_re != Exact || o_re == Equal) && (*rm_im != Exact || o_im == Equal)
}

pub fn exhaustive_complex_float_agm_part_precs_and_rms_gen() -> It<(
    ComplexFloat,
    ComplexFloat,
    u64,
    u64,
    RoundingMode,
    RoundingMode,
)> {
    Box::new(
        exhaustive_pairs(
            exhaustive_pairs_from_single(exhaustive_complex_floats()),
            exhaustive_pairs(
                exhaustive_pairs_from_single(exhaustive_positive_primitive_ints()),
                exhaustive_pairs_from_single(exhaustive_rounding_modes()),
            ),
        )
        .map(|((x, y), ((prec_re, prec_im), (rm_re, rm_im)))| {
            (x, y, prec_re, prec_im, rm_re, rm_im)
        })
        .filter(complex_float_agm_prec_round_valid),
    )
}

pub(crate) fn complex_float_agm_round_valid(
    (x, y, rm_re, rm_im): &(ComplexFloat, ComplexFloat, RoundingMode, RoundingMode),
) -> bool {
    if *rm_re != Exact && *rm_im != Exact {
        return true;
    }
    let (_, o_re, o_im) = x.agm_round_ref_ref(y, Nearest, Nearest);
    (*rm_re != Exact || o_re == Equal) && (*rm_im != Exact || o_im == Equal)
}

pub fn exhaustive_complex_float_agm_rms_gen()
-> It<(ComplexFloat, ComplexFloat, RoundingMode, RoundingMode)> {
    Box::new(
        exhaustive_pairs(
            exhaustive_pairs_from_single(exhaustive_complex_floats()),
            exhaustive_pairs_from_single(exhaustive_rounding_modes()),
        )
        .map(|((x, y), (rm_re, rm_im))| (x, y, rm_re, rm_im))
        .filter(complex_float_agm_round_valid),
    )
}

pub(crate) fn complex_big_exponent_float_agm_prec_round_valid(
    (x, y, prec_re, prec_im, rm_re, rm_im): &(
        ComplexBigExponentFloat,
        ComplexBigExponentFloat,
        u64,
        u64,
        RoundingMode,
        RoundingMode,
    ),
) -> bool {
    if *rm_re != Exact && *rm_im != Exact {
        return true;
    }
    let (_, o_re, o_im) = x.agm_prec_ref_ref(y, *prec_re, *prec_im);
    (*rm_re != Exact || o_re == Equal) && (*rm_im != Exact || o_im == Equal)
}

pub fn exhaustive_complex_big_exponent_float_agm_part_precs_and_rms_gen() -> It<(
    ComplexBigExponentFloat,
    ComplexBigExponentFloat,
    u64,
    u64,
    RoundingMode,
    RoundingMode,
)> {
    Box::new(
        exhaustive_pairs(
            exhaustive_pairs_from_single(exhaustive_complex_big_exponent_floats()),
            exhaustive_pairs(
                exhaustive_pairs_from_single(exhaustive_positive_primitive_ints()),
                exhaustive_pairs_from_single(exhaustive_rounding_modes()),
            ),
        )
        .map(|((x, y), ((prec_re, prec_im), (rm_re, rm_im)))| {
            (x, y, prec_re, prec_im, rm_re, rm_im)
        })
        .filter(complex_big_exponent_float_agm_prec_round_valid),
    )
}

pub(crate) fn gaussian_rational_pair_agm_prec_round_valid(
    (x, y, prec_re, prec_im, rm_re, rm_im): &(
        GaussianRational,
        GaussianRational,
        u64,
        u64,
        RoundingMode,
        RoundingMode,
    ),
) -> bool {
    if *rm_re != Exact && *rm_im != Exact {
        return true;
    }
    let (_, o_re, o_im) =
        ComplexBigExponentFloat::agm_gaussian_rational_prec_ref(x, y, *prec_re, *prec_im);
    (*rm_re != Exact || o_re == Equal) && (*rm_im != Exact || o_im == Equal)
}

pub fn exhaustive_gaussian_rational_pair_agm_part_precs_and_rms_gen() -> It<(
    GaussianRational,
    GaussianRational,
    u64,
    u64,
    RoundingMode,
    RoundingMode,
)> {
    Box::new(
        exhaustive_pairs(
            exhaustive_pairs_from_single(exhaustive_gaussian_rationals()),
            exhaustive_pairs(
                exhaustive_pairs_from_single(exhaustive_positive_primitive_ints()),
                exhaustive_pairs_from_single(exhaustive_rounding_modes()),
            ),
        )
        .map(|((x, y), ((prec_re, prec_im), (rm_re, rm_im)))| {
            (x, y, prec_re, prec_im, rm_re, rm_im)
        })
        .filter(gaussian_rational_pair_agm_prec_round_valid),
    )
}

pub(crate) fn complex_float_wright_omega_prec_round_valid(
    (x, prec_re, prec_im, rm_re, rm_im): &(ComplexFloat, u64, u64, RoundingMode, RoundingMode),
) -> bool {
    if *rm_re != Exact && *rm_im != Exact {
        return true;
    }
    let (_, o_re, o_im) = x.wright_omega_prec_ref(*prec_re, *prec_im);
    (*rm_re != Exact || o_re == Equal) && (*rm_im != Exact || o_im == Equal)
}

pub fn exhaustive_complex_float_wright_omega_part_precs_and_rms_gen()
-> It<(ComplexFloat, u64, u64, RoundingMode, RoundingMode)> {
    Box::new(
        exhaustive_pairs(
            exhaustive_complex_floats(),
            exhaustive_pairs(
                exhaustive_pairs_from_single(exhaustive_positive_primitive_ints()),
                exhaustive_pairs_from_single(exhaustive_rounding_modes()),
            ),
        )
        .map(|(x, ((prec_re, prec_im), (rm_re, rm_im)))| (x, prec_re, prec_im, rm_re, rm_im))
        .filter(complex_float_wright_omega_prec_round_valid),
    )
}

pub(crate) fn complex_float_wright_omega_round_valid(
    (x, rm_re, rm_im): &(ComplexFloat, RoundingMode, RoundingMode),
) -> bool {
    if *rm_re != Exact && *rm_im != Exact {
        return true;
    }
    let (_, o_re, o_im) = x.wright_omega_round_ref(Nearest, Nearest);
    (*rm_re != Exact || o_re == Equal) && (*rm_im != Exact || o_im == Equal)
}

pub fn exhaustive_complex_float_wright_omega_rms_gen()
-> It<(ComplexFloat, RoundingMode, RoundingMode)> {
    Box::new(
        exhaustive_pairs(
            exhaustive_complex_floats(),
            exhaustive_pairs_from_single(exhaustive_rounding_modes()),
        )
        .map(|(x, (rm_re, rm_im))| (x, rm_re, rm_im))
        .filter(complex_float_wright_omega_round_valid),
    )
}

// Whether the exponents of the parts of the Wright omega function of x are small. If the absolute
// value of the imaginary part of x is less than pi, and the real part is negative, the result is
// close to e^x.
pub(crate) fn complex_big_exponent_float_wright_omega_argument_is_small(
    x: &ComplexBigExponentFloat,
) -> bool {
    x.real > 0u32
        || x.imaginary.ge_abs(&4u32)
        || big_exponent_float_exponential_argument_is_small(&x.real)
}

pub(crate) fn complex_big_exponent_float_wright_omega_prec_round_valid(
    (x, prec_re, prec_im, rm_re, rm_im): &(
        ComplexBigExponentFloat,
        u64,
        u64,
        RoundingMode,
        RoundingMode,
    ),
) -> bool {
    if !complex_big_exponent_float_wright_omega_argument_is_small(x) {
        return false;
    }
    if *rm_re != Exact && *rm_im != Exact {
        return true;
    }
    let (_, o_re, o_im) = x.wright_omega_prec_ref(*prec_re, *prec_im);
    (*rm_re != Exact || o_re == Equal) && (*rm_im != Exact || o_im == Equal)
}

pub fn exhaustive_complex_big_exponent_float_wright_omega_part_precs_and_rms_gen() -> It<(
    ComplexBigExponentFloat,
    u64,
    u64,
    RoundingMode,
    RoundingMode,
)> {
    Box::new(
        exhaustive_pairs(
            exhaustive_complex_big_exponent_floats(),
            exhaustive_pairs(
                exhaustive_pairs_from_single(exhaustive_positive_primitive_ints()),
                exhaustive_pairs_from_single(exhaustive_rounding_modes()),
            ),
        )
        .map(|(x, ((prec_re, prec_im), (rm_re, rm_im)))| (x, prec_re, prec_im, rm_re, rm_im))
        .filter(complex_big_exponent_float_wright_omega_prec_round_valid),
    )
}

pub fn exhaustive_complex_big_exponent_float_part_precs_gen_var_3()
-> It<(ComplexBigExponentFloat, u64, u64)> {
    Box::new(
        exhaustive_pairs(
            exhaustive_complex_big_exponent_floats(),
            exhaustive_pairs_from_single(exhaustive_positive_primitive_ints()),
        )
        .map(|(x, (prec_re, prec_im))| (x, prec_re, prec_im))
        .filter(|(x, _, _)| complex_big_exponent_float_wright_omega_argument_is_small(x)),
    )
}

pub(crate) fn gaussian_rational_wright_omega_prec_round_valid(
    (x, prec_re, prec_im, rm_re, rm_im): &(GaussianRational, u64, u64, RoundingMode, RoundingMode),
) -> bool {
    if *rm_re != Exact && *rm_im != Exact {
        return true;
    }
    let (_, o_re, o_im) =
        ComplexBigExponentFloat::wright_omega_gaussian_rational_prec_ref(x, *prec_re, *prec_im);
    (*rm_re != Exact || o_re == Equal) && (*rm_im != Exact || o_im == Equal)
}

pub fn exhaustive_gaussian_rational_wright_omega_part_precs_and_rms_gen()
-> It<(GaussianRational, u64, u64, RoundingMode, RoundingMode)> {
    Box::new(
        exhaustive_pairs(
            exhaustive_gaussian_rationals(),
            exhaustive_pairs(
                exhaustive_pairs_from_single(exhaustive_positive_primitive_ints()),
                exhaustive_pairs_from_single(exhaustive_rounding_modes()),
            ),
        )
        .map(|(x, ((prec_re, prec_im), (rm_re, rm_im)))| (x, prec_re, prec_im, rm_re, rm_im))
        .filter(gaussian_rational_wright_omega_prec_round_valid),
    )
}

pub(crate) fn complex_float_gudermannian_prec_round_valid(
    (x, prec_re, prec_im, rm_re, rm_im): &(ComplexFloat, u64, u64, RoundingMode, RoundingMode),
) -> bool {
    if *rm_re != Exact && *rm_im != Exact {
        return true;
    }
    let (_, o_re, o_im) = x.gudermannian_prec_ref(*prec_re, *prec_im);
    (*rm_re != Exact || o_re == Equal) && (*rm_im != Exact || o_im == Equal)
}

pub fn exhaustive_complex_float_gudermannian_part_precs_and_rms_gen()
-> It<(ComplexFloat, u64, u64, RoundingMode, RoundingMode)> {
    Box::new(
        exhaustive_pairs(
            exhaustive_complex_floats(),
            exhaustive_pairs(
                exhaustive_pairs_from_single(exhaustive_positive_primitive_ints()),
                exhaustive_pairs_from_single(exhaustive_rounding_modes()),
            ),
        )
        .map(|(x, ((prec_re, prec_im), (rm_re, rm_im)))| (x, prec_re, prec_im, rm_re, rm_im))
        .filter(complex_float_gudermannian_prec_round_valid),
    )
}

pub(crate) fn complex_float_gudermannian_round_valid(
    (x, rm_re, rm_im): &(ComplexFloat, RoundingMode, RoundingMode),
) -> bool {
    if *rm_re != Exact && *rm_im != Exact {
        return true;
    }
    let (_, o_re, o_im) = x.gudermannian_round_ref(Nearest, Nearest);
    (*rm_re != Exact || o_re == Equal) && (*rm_im != Exact || o_im == Equal)
}

pub fn exhaustive_complex_float_gudermannian_rms_gen()
-> It<(ComplexFloat, RoundingMode, RoundingMode)> {
    Box::new(
        exhaustive_pairs(
            exhaustive_complex_floats(),
            exhaustive_pairs_from_single(exhaustive_rounding_modes()),
        )
        .map(|(x, (rm_re, rm_im))| (x, rm_re, rm_im))
        .filter(complex_float_gudermannian_round_valid),
    )
}

pub(crate) fn complex_big_exponent_float_gudermannian_prec_round_valid(
    (x, prec_re, prec_im, rm_re, rm_im): &(
        ComplexBigExponentFloat,
        u64,
        u64,
        RoundingMode,
        RoundingMode,
    ),
) -> bool {
    if !complex_big_exponent_float_hyperbolic_argument_is_small(x) {
        return false;
    }
    if *rm_re != Exact && *rm_im != Exact {
        return true;
    }
    let (_, o_re, o_im) = x.gudermannian_prec_ref(*prec_re, *prec_im);
    (*rm_re != Exact || o_re == Equal) && (*rm_im != Exact || o_im == Equal)
}

pub fn exhaustive_complex_big_exponent_float_gudermannian_part_precs_and_rms_gen() -> It<(
    ComplexBigExponentFloat,
    u64,
    u64,
    RoundingMode,
    RoundingMode,
)> {
    Box::new(
        exhaustive_pairs(
            exhaustive_complex_big_exponent_floats(),
            exhaustive_pairs(
                exhaustive_pairs_from_single(exhaustive_positive_primitive_ints()),
                exhaustive_pairs_from_single(exhaustive_rounding_modes()),
            ),
        )
        .map(|(x, ((prec_re, prec_im), (rm_re, rm_im)))| (x, prec_re, prec_im, rm_re, rm_im))
        .filter(complex_big_exponent_float_gudermannian_prec_round_valid),
    )
}

pub(crate) fn gaussian_rational_gudermannian_prec_round_valid(
    (x, prec_re, prec_im, rm_re, rm_im): &(GaussianRational, u64, u64, RoundingMode, RoundingMode),
) -> bool {
    if *rm_re != Exact && *rm_im != Exact {
        return true;
    }
    let (_, o_re, o_im) =
        ComplexBigExponentFloat::gudermannian_gaussian_rational_prec_ref(x, *prec_re, *prec_im);
    (*rm_re != Exact || o_re == Equal) && (*rm_im != Exact || o_im == Equal)
}

pub fn exhaustive_gaussian_rational_gudermannian_part_precs_and_rms_gen()
-> It<(GaussianRational, u64, u64, RoundingMode, RoundingMode)> {
    Box::new(
        exhaustive_pairs(
            exhaustive_gaussian_rationals(),
            exhaustive_pairs(
                exhaustive_pairs_from_single(exhaustive_positive_primitive_ints()),
                exhaustive_pairs_from_single(exhaustive_rounding_modes()),
            ),
        )
        .map(|(x, ((prec_re, prec_im), (rm_re, rm_im)))| (x, prec_re, prec_im, rm_re, rm_im))
        .filter(gaussian_rational_gudermannian_prec_round_valid),
    )
}

pub(crate) fn complex_float_inverse_gudermannian_prec_round_valid(
    (x, prec_re, prec_im, rm_re, rm_im): &(ComplexFloat, u64, u64, RoundingMode, RoundingMode),
) -> bool {
    if *rm_re != Exact && *rm_im != Exact {
        return true;
    }
    let (_, o_re, o_im) = x.inverse_gudermannian_prec_ref(*prec_re, *prec_im);
    (*rm_re != Exact || o_re == Equal) && (*rm_im != Exact || o_im == Equal)
}

pub fn exhaustive_complex_float_inverse_gudermannian_part_precs_and_rms_gen()
-> It<(ComplexFloat, u64, u64, RoundingMode, RoundingMode)> {
    Box::new(
        exhaustive_pairs(
            exhaustive_complex_floats(),
            exhaustive_pairs(
                exhaustive_pairs_from_single(exhaustive_positive_primitive_ints()),
                exhaustive_pairs_from_single(exhaustive_rounding_modes()),
            ),
        )
        .map(|(x, ((prec_re, prec_im), (rm_re, rm_im)))| (x, prec_re, prec_im, rm_re, rm_im))
        .filter(complex_float_inverse_gudermannian_prec_round_valid),
    )
}

pub(crate) fn complex_float_inverse_gudermannian_round_valid(
    (x, rm_re, rm_im): &(ComplexFloat, RoundingMode, RoundingMode),
) -> bool {
    if *rm_re != Exact && *rm_im != Exact {
        return true;
    }
    let (_, o_re, o_im) = x.inverse_gudermannian_round_ref(Nearest, Nearest);
    (*rm_re != Exact || o_re == Equal) && (*rm_im != Exact || o_im == Equal)
}

pub fn exhaustive_complex_float_inverse_gudermannian_rms_gen()
-> It<(ComplexFloat, RoundingMode, RoundingMode)> {
    Box::new(
        exhaustive_pairs(
            exhaustive_complex_floats(),
            exhaustive_pairs_from_single(exhaustive_rounding_modes()),
        )
        .map(|(x, (rm_re, rm_im))| (x, rm_re, rm_im))
        .filter(complex_float_inverse_gudermannian_round_valid),
    )
}

pub(crate) fn complex_big_exponent_float_inverse_gudermannian_prec_round_valid(
    (x, prec_re, prec_im, rm_re, rm_im): &(
        ComplexBigExponentFloat,
        u64,
        u64,
        RoundingMode,
        RoundingMode,
    ),
) -> bool {
    if !complex_big_exponent_float_hyperbolic_argument_is_small(x) {
        return false;
    }
    if *rm_re != Exact && *rm_im != Exact {
        return true;
    }
    let (_, o_re, o_im) = x.inverse_gudermannian_prec_ref(*prec_re, *prec_im);
    (*rm_re != Exact || o_re == Equal) && (*rm_im != Exact || o_im == Equal)
}

pub fn exhaustive_complex_big_exponent_float_inverse_gudermannian_part_precs_and_rms_gen() -> It<(
    ComplexBigExponentFloat,
    u64,
    u64,
    RoundingMode,
    RoundingMode,
)> {
    Box::new(
        exhaustive_pairs(
            exhaustive_complex_big_exponent_floats(),
            exhaustive_pairs(
                exhaustive_pairs_from_single(exhaustive_positive_primitive_ints()),
                exhaustive_pairs_from_single(exhaustive_rounding_modes()),
            ),
        )
        .map(|(x, ((prec_re, prec_im), (rm_re, rm_im)))| (x, prec_re, prec_im, rm_re, rm_im))
        .filter(complex_big_exponent_float_inverse_gudermannian_prec_round_valid),
    )
}

pub(crate) fn gaussian_rational_inverse_gudermannian_prec_round_valid(
    (x, prec_re, prec_im, rm_re, rm_im): &(GaussianRational, u64, u64, RoundingMode, RoundingMode),
) -> bool {
    if *rm_re != Exact && *rm_im != Exact {
        return true;
    }
    let (_, o_re, o_im) = ComplexBigExponentFloat::inverse_gudermannian_gaussian_rational_prec_ref(
        x, *prec_re, *prec_im,
    );
    (*rm_re != Exact || o_re == Equal) && (*rm_im != Exact || o_im == Equal)
}

pub fn exhaustive_gaussian_rational_inverse_gudermannian_part_precs_and_rms_gen()
-> It<(GaussianRational, u64, u64, RoundingMode, RoundingMode)> {
    Box::new(
        exhaustive_pairs(
            exhaustive_gaussian_rationals(),
            exhaustive_pairs(
                exhaustive_pairs_from_single(exhaustive_positive_primitive_ints()),
                exhaustive_pairs_from_single(exhaustive_rounding_modes()),
            ),
        )
        .map(|(x, ((prec_re, prec_im), (rm_re, rm_im)))| (x, prec_re, prec_im, rm_re, rm_im))
        .filter(gaussian_rational_inverse_gudermannian_prec_round_valid),
    )
}

pub fn exhaustive_complex_float_float_base_pair_gen() -> It<(ComplexFloat, Float)> {
    Box::new(exhaustive_pairs(
        exhaustive_complex_floats(),
        exhaustive_floats(),
    ))
}

pub fn exhaustive_complex_float_float_base_part_precs_gen() -> It<(ComplexFloat, Float, u64, u64)> {
    Box::new(
        exhaustive_pairs(
            exhaustive_pairs(exhaustive_complex_floats(), exhaustive_floats()),
            exhaustive_pairs_from_single(exhaustive_positive_primitive_ints()),
        )
        .map(|((x, base), (prec_re, prec_im))| (x, base, prec_re, prec_im)),
    )
}

pub(crate) fn complex_float_log_base_float_base_prec_round_valid(
    (x, base, prec_re, prec_im, rm_re, rm_im): &(
        ComplexFloat,
        Float,
        u64,
        u64,
        RoundingMode,
        RoundingMode,
    ),
) -> bool {
    if *rm_re != Exact && *rm_im != Exact {
        return true;
    }
    let (_, o_re, o_im) = x.log_base_float_base_prec_ref(base, *prec_re, *prec_im);
    (*rm_re != Exact || o_re == Equal) && (*rm_im != Exact || o_im == Equal)
}

pub fn exhaustive_complex_float_log_base_float_base_part_precs_and_rms_gen()
-> It<(ComplexFloat, Float, u64, u64, RoundingMode, RoundingMode)> {
    Box::new(
        exhaustive_pairs(
            exhaustive_pairs(exhaustive_complex_floats(), exhaustive_floats()),
            exhaustive_pairs(
                exhaustive_pairs_from_single(exhaustive_positive_primitive_ints()),
                exhaustive_pairs_from_single(exhaustive_rounding_modes()),
            ),
        )
        .map(|((x, base), ((prec_re, prec_im), (rm_re, rm_im)))| {
            (x, base, prec_re, prec_im, rm_re, rm_im)
        })
        .filter(complex_float_log_base_float_base_prec_round_valid),
    )
}

pub(crate) fn complex_float_log_base_float_base_round_valid(
    (x, base, rm_re, rm_im): &(ComplexFloat, Float, RoundingMode, RoundingMode),
) -> bool {
    if *rm_re != Exact && *rm_im != Exact {
        return true;
    }
    let (_, o_re, o_im) = x.log_base_float_base_round_ref(base, Nearest, Nearest);
    (*rm_re != Exact || o_re == Equal) && (*rm_im != Exact || o_im == Equal)
}

pub fn exhaustive_complex_float_log_base_float_base_rms_gen()
-> It<(ComplexFloat, Float, RoundingMode, RoundingMode)> {
    Box::new(
        exhaustive_pairs(
            exhaustive_pairs(exhaustive_complex_floats(), exhaustive_floats()),
            exhaustive_pairs_from_single(exhaustive_rounding_modes()),
        )
        .map(|((x, base), (rm_re, rm_im))| (x, base, rm_re, rm_im))
        .filter(complex_float_log_base_float_base_round_valid),
    )
}

pub(crate) fn complex_float_log_base_float_base_1_plus_x_prec_round_valid(
    (x, base, prec_re, prec_im, rm_re, rm_im): &(
        ComplexFloat,
        Float,
        u64,
        u64,
        RoundingMode,
        RoundingMode,
    ),
) -> bool {
    if *rm_re != Exact && *rm_im != Exact {
        return true;
    }
    let (_, o_re, o_im) = x.log_base_float_base_1_plus_x_prec_ref(base, *prec_re, *prec_im);
    (*rm_re != Exact || o_re == Equal) && (*rm_im != Exact || o_im == Equal)
}

pub fn exhaustive_complex_float_log_base_float_base_1_plus_x_part_precs_and_rms_gen()
-> It<(ComplexFloat, Float, u64, u64, RoundingMode, RoundingMode)> {
    Box::new(
        exhaustive_pairs(
            exhaustive_pairs(exhaustive_complex_floats(), exhaustive_floats()),
            exhaustive_pairs(
                exhaustive_pairs_from_single(exhaustive_positive_primitive_ints()),
                exhaustive_pairs_from_single(exhaustive_rounding_modes()),
            ),
        )
        .map(|((x, base), ((prec_re, prec_im), (rm_re, rm_im)))| {
            (x, base, prec_re, prec_im, rm_re, rm_im)
        })
        .filter(complex_float_log_base_float_base_1_plus_x_prec_round_valid),
    )
}

pub(crate) fn complex_float_log_base_float_base_1_plus_x_round_valid(
    (x, base, rm_re, rm_im): &(ComplexFloat, Float, RoundingMode, RoundingMode),
) -> bool {
    if *rm_re != Exact && *rm_im != Exact {
        return true;
    }
    let (_, o_re, o_im) = x.log_base_float_base_1_plus_x_round_ref(base, Nearest, Nearest);
    (*rm_re != Exact || o_re == Equal) && (*rm_im != Exact || o_im == Equal)
}

pub fn exhaustive_complex_float_log_base_float_base_1_plus_x_rms_gen()
-> It<(ComplexFloat, Float, RoundingMode, RoundingMode)> {
    Box::new(
        exhaustive_pairs(
            exhaustive_pairs(exhaustive_complex_floats(), exhaustive_floats()),
            exhaustive_pairs_from_single(exhaustive_rounding_modes()),
        )
        .map(|((x, base), (rm_re, rm_im))| (x, base, rm_re, rm_im))
        .filter(complex_float_log_base_float_base_1_plus_x_round_valid),
    )
}

pub fn exhaustive_complex_float_rational_base_pair_gen() -> It<(ComplexFloat, Rational)> {
    Box::new(exhaustive_pairs(
        exhaustive_complex_floats(),
        exhaustive_positive_rationals().map(|q| q + Rational::ONE),
    ))
}

pub fn exhaustive_complex_float_rational_base_part_precs_gen()
-> It<(ComplexFloat, Rational, u64, u64)> {
    Box::new(
        exhaustive_pairs(
            exhaustive_pairs(
                exhaustive_complex_floats(),
                exhaustive_positive_rationals().map(|q| q + Rational::ONE),
            ),
            exhaustive_pairs_from_single(exhaustive_positive_primitive_ints()),
        )
        .map(|((x, base), (prec_re, prec_im))| (x, base, prec_re, prec_im)),
    )
}

pub(crate) fn complex_float_log_base_rational_base_prec_round_valid(
    (x, base, prec_re, prec_im, rm_re, rm_im): &(
        ComplexFloat,
        Rational,
        u64,
        u64,
        RoundingMode,
        RoundingMode,
    ),
) -> bool {
    if *rm_re != Exact && *rm_im != Exact {
        return true;
    }
    let (_, o_re, o_im) = x.log_base_rational_base_prec_ref(base, *prec_re, *prec_im);
    (*rm_re != Exact || o_re == Equal) && (*rm_im != Exact || o_im == Equal)
}

pub fn exhaustive_complex_float_log_base_rational_base_part_precs_and_rms_gen()
-> It<(ComplexFloat, Rational, u64, u64, RoundingMode, RoundingMode)> {
    Box::new(
        exhaustive_pairs(
            exhaustive_pairs(
                exhaustive_complex_floats(),
                exhaustive_positive_rationals().map(|q| q + Rational::ONE),
            ),
            exhaustive_pairs(
                exhaustive_pairs_from_single(exhaustive_positive_primitive_ints()),
                exhaustive_pairs_from_single(exhaustive_rounding_modes()),
            ),
        )
        .map(|((x, base), ((prec_re, prec_im), (rm_re, rm_im)))| {
            (x, base, prec_re, prec_im, rm_re, rm_im)
        })
        .filter(complex_float_log_base_rational_base_prec_round_valid),
    )
}

pub(crate) fn complex_float_log_base_rational_base_round_valid(
    (x, base, rm_re, rm_im): &(ComplexFloat, Rational, RoundingMode, RoundingMode),
) -> bool {
    if *rm_re != Exact && *rm_im != Exact {
        return true;
    }
    let (_, o_re, o_im) = x.log_base_rational_base_round_ref(base, Nearest, Nearest);
    (*rm_re != Exact || o_re == Equal) && (*rm_im != Exact || o_im == Equal)
}

pub fn exhaustive_complex_float_log_base_rational_base_rms_gen()
-> It<(ComplexFloat, Rational, RoundingMode, RoundingMode)> {
    Box::new(
        exhaustive_pairs(
            exhaustive_pairs(
                exhaustive_complex_floats(),
                exhaustive_positive_rationals().map(|q| q + Rational::ONE),
            ),
            exhaustive_pairs_from_single(exhaustive_rounding_modes()),
        )
        .map(|((x, base), (rm_re, rm_im))| (x, base, rm_re, rm_im))
        .filter(complex_float_log_base_rational_base_round_valid),
    )
}

pub(crate) fn complex_float_log_base_rational_base_1_plus_x_prec_round_valid(
    (x, base, prec_re, prec_im, rm_re, rm_im): &(
        ComplexFloat,
        Rational,
        u64,
        u64,
        RoundingMode,
        RoundingMode,
    ),
) -> bool {
    if *rm_re != Exact && *rm_im != Exact {
        return true;
    }
    let (_, o_re, o_im) = x.log_base_rational_base_1_plus_x_prec_ref(base, *prec_re, *prec_im);
    (*rm_re != Exact || o_re == Equal) && (*rm_im != Exact || o_im == Equal)
}

pub fn exhaustive_complex_float_log_base_rational_base_1_plus_x_part_precs_and_rms_gen()
-> It<(ComplexFloat, Rational, u64, u64, RoundingMode, RoundingMode)> {
    Box::new(
        exhaustive_pairs(
            exhaustive_pairs(
                exhaustive_complex_floats(),
                exhaustive_positive_rationals().map(|q| q + Rational::ONE),
            ),
            exhaustive_pairs(
                exhaustive_pairs_from_single(exhaustive_positive_primitive_ints()),
                exhaustive_pairs_from_single(exhaustive_rounding_modes()),
            ),
        )
        .map(|((x, base), ((prec_re, prec_im), (rm_re, rm_im)))| {
            (x, base, prec_re, prec_im, rm_re, rm_im)
        })
        .filter(complex_float_log_base_rational_base_1_plus_x_prec_round_valid),
    )
}

pub(crate) fn complex_float_log_base_rational_base_1_plus_x_round_valid(
    (x, base, rm_re, rm_im): &(ComplexFloat, Rational, RoundingMode, RoundingMode),
) -> bool {
    if *rm_re != Exact && *rm_im != Exact {
        return true;
    }
    let (_, o_re, o_im) = x.log_base_rational_base_1_plus_x_round_ref(base, Nearest, Nearest);
    (*rm_re != Exact || o_re == Equal) && (*rm_im != Exact || o_im == Equal)
}

pub fn exhaustive_complex_float_log_base_rational_base_1_plus_x_rms_gen()
-> It<(ComplexFloat, Rational, RoundingMode, RoundingMode)> {
    Box::new(
        exhaustive_pairs(
            exhaustive_pairs(
                exhaustive_complex_floats(),
                exhaustive_positive_rationals().map(|q| q + Rational::ONE),
            ),
            exhaustive_pairs_from_single(exhaustive_rounding_modes()),
        )
        .map(|((x, base), (rm_re, rm_im))| (x, base, rm_re, rm_im))
        .filter(complex_float_log_base_rational_base_1_plus_x_round_valid),
    )
}

pub fn exhaustive_complex_big_exponent_float_big_exponent_float_base_part_precs_gen()
-> It<(ComplexBigExponentFloat, BigExponentFloat, u64, u64)> {
    Box::new(
        exhaustive_pairs(
            exhaustive_pairs(
                exhaustive_complex_big_exponent_floats(),
                exhaustive_big_exponent_floats(),
            ),
            exhaustive_pairs_from_single(exhaustive_positive_primitive_ints()),
        )
        .map(|((x, base), (prec_re, prec_im))| (x, base, prec_re, prec_im)),
    )
}

pub(crate) fn complex_big_exponent_float_log_base_big_exponent_float_base_prec_round_valid(
    (x, base, prec_re, prec_im, rm_re, rm_im): &(
        ComplexBigExponentFloat,
        BigExponentFloat,
        u64,
        u64,
        RoundingMode,
        RoundingMode,
    ),
) -> bool {
    if *rm_re != Exact && *rm_im != Exact {
        return true;
    }
    let (_, o_re, o_im) = x.log_base_big_exponent_float_base_prec_ref(base, *prec_re, *prec_im);
    (*rm_re != Exact || o_re == Equal) && (*rm_im != Exact || o_im == Equal)
}

pub fn exhaustive_complex_big_exponent_float_log_base_big_exponent_float_base_part_precs_and_rms_gen()
-> It<(
    ComplexBigExponentFloat,
    BigExponentFloat,
    u64,
    u64,
    RoundingMode,
    RoundingMode,
)> {
    Box::new(
        exhaustive_pairs(
            exhaustive_pairs(
                exhaustive_complex_big_exponent_floats(),
                exhaustive_big_exponent_floats(),
            ),
            exhaustive_pairs(
                exhaustive_pairs_from_single(exhaustive_positive_primitive_ints()),
                exhaustive_pairs_from_single(exhaustive_rounding_modes()),
            ),
        )
        .map(|((x, base), ((prec_re, prec_im), (rm_re, rm_im)))| {
            (x, base, prec_re, prec_im, rm_re, rm_im)
        })
        .filter(complex_big_exponent_float_log_base_big_exponent_float_base_prec_round_valid),
    )
}

pub(crate) fn complex_big_exponent_float_log_base_big_exponent_float_base_1_plus_x_prec_round_valid(
    (x, base, prec_re, prec_im, rm_re, rm_im): &(
        ComplexBigExponentFloat,
        BigExponentFloat,
        u64,
        u64,
        RoundingMode,
        RoundingMode,
    ),
) -> bool {
    if *rm_re != Exact && *rm_im != Exact {
        return true;
    }
    let (_, o_re, o_im) =
        x.log_base_big_exponent_float_base_1_plus_x_prec_ref(base, *prec_re, *prec_im);
    (*rm_re != Exact || o_re == Equal) && (*rm_im != Exact || o_im == Equal)
}

pub fn exhaustive_complex_big_exponent_float_log_base_big_exponent_float_base_1_plus_x_part_precs_and_rms_gen()
-> It<(
    ComplexBigExponentFloat,
    BigExponentFloat,
    u64,
    u64,
    RoundingMode,
    RoundingMode,
)> {
    Box::new(
        exhaustive_pairs(
            exhaustive_pairs(
                exhaustive_complex_big_exponent_floats(),
                exhaustive_big_exponent_floats(),
            ),
            exhaustive_pairs(
                exhaustive_pairs_from_single(exhaustive_positive_primitive_ints()),
                exhaustive_pairs_from_single(exhaustive_rounding_modes()),
            ),
        )
        .map(|((x, base), ((prec_re, prec_im), (rm_re, rm_im)))| {
            (x, base, prec_re, prec_im, rm_re, rm_im)
        })
        .filter(
            complex_big_exponent_float_log_base_big_exponent_float_base_1_plus_x_prec_round_valid,
        ),
    )
}

pub fn exhaustive_complex_big_exponent_float_rational_base_part_precs_gen()
-> It<(ComplexBigExponentFloat, Rational, u64, u64)> {
    Box::new(
        exhaustive_pairs(
            exhaustive_pairs(
                exhaustive_complex_big_exponent_floats(),
                exhaustive_positive_rationals().map(|q| q + Rational::ONE),
            ),
            exhaustive_pairs_from_single(exhaustive_positive_primitive_ints()),
        )
        .map(|((x, base), (prec_re, prec_im))| (x, base, prec_re, prec_im)),
    )
}

pub(crate) fn complex_big_exponent_float_log_base_rational_base_prec_round_valid(
    (x, base, prec_re, prec_im, rm_re, rm_im): &(
        ComplexBigExponentFloat,
        Rational,
        u64,
        u64,
        RoundingMode,
        RoundingMode,
    ),
) -> bool {
    if *rm_re != Exact && *rm_im != Exact {
        return true;
    }
    let (_, o_re, o_im) = x.log_base_rational_base_prec_ref(base, *prec_re, *prec_im);
    (*rm_re != Exact || o_re == Equal) && (*rm_im != Exact || o_im == Equal)
}

pub fn exhaustive_complex_big_exponent_float_log_base_rational_base_part_precs_and_rms_gen() -> It<
    (
        ComplexBigExponentFloat,
        Rational,
        u64,
        u64,
        RoundingMode,
        RoundingMode,
    ),
> {
    Box::new(
        exhaustive_pairs(
            exhaustive_pairs(
                exhaustive_complex_big_exponent_floats(),
                exhaustive_positive_rationals().map(|q| q + Rational::ONE),
            ),
            exhaustive_pairs(
                exhaustive_pairs_from_single(exhaustive_positive_primitive_ints()),
                exhaustive_pairs_from_single(exhaustive_rounding_modes()),
            ),
        )
        .map(|((x, base), ((prec_re, prec_im), (rm_re, rm_im)))| {
            (x, base, prec_re, prec_im, rm_re, rm_im)
        })
        .filter(complex_big_exponent_float_log_base_rational_base_prec_round_valid),
    )
}

pub(crate) fn complex_big_exponent_float_log_base_rational_base_1_plus_x_prec_round_valid(
    (x, base, prec_re, prec_im, rm_re, rm_im): &(
        ComplexBigExponentFloat,
        Rational,
        u64,
        u64,
        RoundingMode,
        RoundingMode,
    ),
) -> bool {
    if *rm_re != Exact && *rm_im != Exact {
        return true;
    }
    let (_, o_re, o_im) = x.log_base_rational_base_1_plus_x_prec_ref(base, *prec_re, *prec_im);
    (*rm_re != Exact || o_re == Equal) && (*rm_im != Exact || o_im == Equal)
}

pub fn exhaustive_complex_big_exponent_float_log_base_rational_base_1_plus_x_part_precs_and_rms_gen()
-> It<(
    ComplexBigExponentFloat,
    Rational,
    u64,
    u64,
    RoundingMode,
    RoundingMode,
)> {
    Box::new(
        exhaustive_pairs(
            exhaustive_pairs(
                exhaustive_complex_big_exponent_floats(),
                exhaustive_positive_rationals().map(|q| q + Rational::ONE),
            ),
            exhaustive_pairs(
                exhaustive_pairs_from_single(exhaustive_positive_primitive_ints()),
                exhaustive_pairs_from_single(exhaustive_rounding_modes()),
            ),
        )
        .map(|((x, base), ((prec_re, prec_im), (rm_re, rm_im)))| {
            (x, base, prec_re, prec_im, rm_re, rm_im)
        })
        .filter(complex_big_exponent_float_log_base_rational_base_1_plus_x_prec_round_valid),
    )
}

pub fn exhaustive_gaussian_rational_float_base_part_precs_gen()
-> It<(GaussianRational, Float, u64, u64)> {
    Box::new(
        exhaustive_pairs(
            exhaustive_pairs(exhaustive_gaussian_rationals(), exhaustive_floats()),
            exhaustive_pairs_from_single(exhaustive_positive_primitive_ints()),
        )
        .map(|((x, base), (prec_re, prec_im))| (x, base, prec_re, prec_im)),
    )
}

pub(crate) fn gaussian_rational_log_base_float_base_prec_round_valid(
    (x, base, prec_re, prec_im, rm_re, rm_im): &(
        GaussianRational,
        Float,
        u64,
        u64,
        RoundingMode,
        RoundingMode,
    ),
) -> bool {
    if *rm_re != Exact && *rm_im != Exact {
        return true;
    }
    let (_, o_re, o_im) =
        ComplexFloat::log_base_gaussian_rational_float_base_prec_ref(x, base, *prec_re, *prec_im);
    (*rm_re != Exact || o_re == Equal) && (*rm_im != Exact || o_im == Equal)
}

pub fn exhaustive_gaussian_rational_log_base_float_base_part_precs_and_rms_gen() -> It<(
    GaussianRational,
    Float,
    u64,
    u64,
    RoundingMode,
    RoundingMode,
)> {
    Box::new(
        exhaustive_pairs(
            exhaustive_pairs(exhaustive_gaussian_rationals(), exhaustive_floats()),
            exhaustive_pairs(
                exhaustive_pairs_from_single(exhaustive_positive_primitive_ints()),
                exhaustive_pairs_from_single(exhaustive_rounding_modes()),
            ),
        )
        .map(|((x, base), ((prec_re, prec_im), (rm_re, rm_im)))| {
            (x, base, prec_re, prec_im, rm_re, rm_im)
        })
        .filter(gaussian_rational_log_base_float_base_prec_round_valid),
    )
}

pub(crate) fn gaussian_rational_log_base_float_base_1_plus_x_prec_round_valid(
    (x, base, prec_re, prec_im, rm_re, rm_im): &(
        GaussianRational,
        Float,
        u64,
        u64,
        RoundingMode,
        RoundingMode,
    ),
) -> bool {
    if *rm_re != Exact && *rm_im != Exact {
        return true;
    }
    let (_, o_re, o_im) = ComplexFloat::log_base_float_base_1_plus_x_gaussian_rational_prec_ref(
        x, base, *prec_re, *prec_im,
    );
    (*rm_re != Exact || o_re == Equal) && (*rm_im != Exact || o_im == Equal)
}

pub fn exhaustive_gaussian_rational_log_base_float_base_1_plus_x_part_precs_and_rms_gen() -> It<(
    GaussianRational,
    Float,
    u64,
    u64,
    RoundingMode,
    RoundingMode,
)> {
    Box::new(
        exhaustive_pairs(
            exhaustive_pairs(exhaustive_gaussian_rationals(), exhaustive_floats()),
            exhaustive_pairs(
                exhaustive_pairs_from_single(exhaustive_positive_primitive_ints()),
                exhaustive_pairs_from_single(exhaustive_rounding_modes()),
            ),
        )
        .map(|((x, base), ((prec_re, prec_im), (rm_re, rm_im)))| {
            (x, base, prec_re, prec_im, rm_re, rm_im)
        })
        .filter(gaussian_rational_log_base_float_base_1_plus_x_prec_round_valid),
    )
}

pub fn exhaustive_gaussian_rational_big_exponent_float_base_part_precs_gen()
-> It<(GaussianRational, BigExponentFloat, u64, u64)> {
    Box::new(
        exhaustive_pairs(
            exhaustive_pairs(
                exhaustive_gaussian_rationals(),
                exhaustive_big_exponent_floats(),
            ),
            exhaustive_pairs_from_single(exhaustive_positive_primitive_ints()),
        )
        .map(|((x, base), (prec_re, prec_im))| (x, base, prec_re, prec_im)),
    )
}

pub(crate) fn gaussian_rational_log_base_big_exponent_float_base_prec_round_valid(
    (x, base, prec_re, prec_im, rm_re, rm_im): &(
        GaussianRational,
        BigExponentFloat,
        u64,
        u64,
        RoundingMode,
        RoundingMode,
    ),
) -> bool {
    if *rm_re != Exact && *rm_im != Exact {
        return true;
    }
    let (_, o_re, o_im) =
        ComplexBigExponentFloat::log_base_gaussian_rational_big_exponent_float_base_prec_ref(
            x, base, *prec_re, *prec_im,
        );
    (*rm_re != Exact || o_re == Equal) && (*rm_im != Exact || o_im == Equal)
}

pub fn exhaustive_gaussian_rational_log_base_big_exponent_float_base_part_precs_and_rms_gen() -> It<
    (
        GaussianRational,
        BigExponentFloat,
        u64,
        u64,
        RoundingMode,
        RoundingMode,
    ),
> {
    Box::new(
        exhaustive_pairs(
            exhaustive_pairs(
                exhaustive_gaussian_rationals(),
                exhaustive_big_exponent_floats(),
            ),
            exhaustive_pairs(
                exhaustive_pairs_from_single(exhaustive_positive_primitive_ints()),
                exhaustive_pairs_from_single(exhaustive_rounding_modes()),
            ),
        )
        .map(|((x, base), ((prec_re, prec_im), (rm_re, rm_im)))| {
            (x, base, prec_re, prec_im, rm_re, rm_im)
        })
        .filter(gaussian_rational_log_base_big_exponent_float_base_prec_round_valid),
    )
}

pub(crate) fn gaussian_rational_log_base_big_exponent_float_base_1_plus_x_prec_round_valid(
    (x, base, prec_re, prec_im, rm_re, rm_im): &(
        GaussianRational,
        BigExponentFloat,
        u64,
        u64,
        RoundingMode,
        RoundingMode,
    ),
) -> bool {
    if *rm_re != Exact && *rm_im != Exact {
        return true;
    }
    let (_, o_re, o_im) = ComplexBigExponentFloat::log_base_big_exponent_float_base_1_plus_x_gaussian_rational_prec_ref(x, base, *prec_re, *prec_im);
    (*rm_re != Exact || o_re == Equal) && (*rm_im != Exact || o_im == Equal)
}

pub fn exhaustive_gaussian_rational_log_base_big_exponent_float_base_1_plus_x_part_precs_and_rms_gen()
-> It<(
    GaussianRational,
    BigExponentFloat,
    u64,
    u64,
    RoundingMode,
    RoundingMode,
)> {
    Box::new(
        exhaustive_pairs(
            exhaustive_pairs(
                exhaustive_gaussian_rationals(),
                exhaustive_big_exponent_floats(),
            ),
            exhaustive_pairs(
                exhaustive_pairs_from_single(exhaustive_positive_primitive_ints()),
                exhaustive_pairs_from_single(exhaustive_rounding_modes()),
            ),
        )
        .map(|((x, base), ((prec_re, prec_im), (rm_re, rm_im)))| {
            (x, base, prec_re, prec_im, rm_re, rm_im)
        })
        .filter(gaussian_rational_log_base_big_exponent_float_base_1_plus_x_prec_round_valid),
    )
}

pub fn exhaustive_gaussian_rational_rational_base_part_precs_gen()
-> It<(GaussianRational, Rational, u64, u64)> {
    Box::new(
        exhaustive_pairs(
            exhaustive_pairs(
                exhaustive_gaussian_rationals(),
                exhaustive_positive_rationals().map(|q| q + Rational::ONE),
            ),
            exhaustive_pairs_from_single(exhaustive_positive_primitive_ints()),
        )
        .map(|((x, base), (prec_re, prec_im))| (x, base, prec_re, prec_im)),
    )
}

pub(crate) fn gaussian_rational_log_base_rational_base_prec_round_valid(
    (x, base, prec_re, prec_im, rm_re, rm_im): &(
        GaussianRational,
        Rational,
        u64,
        u64,
        RoundingMode,
        RoundingMode,
    ),
) -> bool {
    if *rm_re != Exact && *rm_im != Exact {
        return true;
    }
    let (_, o_re, o_im) =
        ComplexBigExponentFloat::log_base_gaussian_rational_rational_base_prec_ref(
            x, base, *prec_re, *prec_im,
        );
    (*rm_re != Exact || o_re == Equal) && (*rm_im != Exact || o_im == Equal)
}

pub fn exhaustive_gaussian_rational_log_base_rational_base_part_precs_and_rms_gen() -> It<(
    GaussianRational,
    Rational,
    u64,
    u64,
    RoundingMode,
    RoundingMode,
)> {
    Box::new(
        exhaustive_pairs(
            exhaustive_pairs(
                exhaustive_gaussian_rationals(),
                exhaustive_positive_rationals().map(|q| q + Rational::ONE),
            ),
            exhaustive_pairs(
                exhaustive_pairs_from_single(exhaustive_positive_primitive_ints()),
                exhaustive_pairs_from_single(exhaustive_rounding_modes()),
            ),
        )
        .map(|((x, base), ((prec_re, prec_im), (rm_re, rm_im)))| {
            (x, base, prec_re, prec_im, rm_re, rm_im)
        })
        .filter(gaussian_rational_log_base_rational_base_prec_round_valid),
    )
}

pub(crate) fn gaussian_rational_log_base_rational_base_1_plus_x_prec_round_valid(
    (x, base, prec_re, prec_im, rm_re, rm_im): &(
        GaussianRational,
        Rational,
        u64,
        u64,
        RoundingMode,
        RoundingMode,
    ),
) -> bool {
    if *rm_re != Exact && *rm_im != Exact {
        return true;
    }
    let (_, o_re, o_im) =
        ComplexBigExponentFloat::log_base_rational_base_1_plus_x_gaussian_rational_prec_ref(
            x, base, *prec_re, *prec_im,
        );
    (*rm_re != Exact || o_re == Equal) && (*rm_im != Exact || o_im == Equal)
}

pub fn exhaustive_gaussian_rational_log_base_rational_base_1_plus_x_part_precs_and_rms_gen() -> It<
    (
        GaussianRational,
        Rational,
        u64,
        u64,
        RoundingMode,
        RoundingMode,
    ),
> {
    Box::new(
        exhaustive_pairs(
            exhaustive_pairs(
                exhaustive_gaussian_rationals(),
                exhaustive_positive_rationals().map(|q| q + Rational::ONE),
            ),
            exhaustive_pairs(
                exhaustive_pairs_from_single(exhaustive_positive_primitive_ints()),
                exhaustive_pairs_from_single(exhaustive_rounding_modes()),
            ),
        )
        .map(|((x, base), ((prec_re, prec_im), (rm_re, rm_im)))| {
            (x, base, prec_re, prec_im, rm_re, rm_im)
        })
        .filter(gaussian_rational_log_base_rational_base_1_plus_x_prec_round_valid),
    )
}

pub fn exhaustive_complex_float_unsigned_base_part_precs_gen() -> It<(ComplexFloat, u64, u64, u64)>
{
    Box::new(
        exhaustive_pairs(
            exhaustive_pairs(exhaustive_complex_floats(), exhaustive_unsigneds()),
            exhaustive_pairs_from_single(exhaustive_positive_primitive_ints()),
        )
        .map(|((x, base), (prec_re, prec_im))| (x, base, prec_re, prec_im)),
    )
}

pub(crate) fn complex_float_unsigned_pow_prec_round_valid(
    (x, base, prec_re, prec_im, rm_re, rm_im): &(
        ComplexFloat,
        u64,
        u64,
        u64,
        RoundingMode,
        RoundingMode,
    ),
) -> bool {
    if *rm_re != Exact && *rm_im != Exact {
        return true;
    }
    let (_, o_re, o_im) = ComplexFloat::unsigned_pow_prec_ref(*base, x, *prec_re, *prec_im);
    (*rm_re != Exact || o_re == Equal) && (*rm_im != Exact || o_im == Equal)
}

pub fn exhaustive_complex_float_unsigned_pow_part_precs_and_rms_gen()
-> It<(ComplexFloat, u64, u64, u64, RoundingMode, RoundingMode)> {
    Box::new(
        exhaustive_pairs(
            exhaustive_pairs(exhaustive_complex_floats(), exhaustive_unsigneds()),
            exhaustive_pairs(
                exhaustive_pairs_from_single(exhaustive_positive_primitive_ints()),
                exhaustive_pairs_from_single(exhaustive_rounding_modes()),
            ),
        )
        .map(|((x, base), ((prec_re, prec_im), (rm_re, rm_im)))| {
            (x, base, prec_re, prec_im, rm_re, rm_im)
        })
        .filter(complex_float_unsigned_pow_prec_round_valid),
    )
}

pub(crate) fn complex_float_unsigned_pow_x_minus_1_prec_round_valid(
    (x, base, prec_re, prec_im, rm_re, rm_im): &(
        ComplexFloat,
        u64,
        u64,
        u64,
        RoundingMode,
        RoundingMode,
    ),
) -> bool {
    if *rm_re != Exact && *rm_im != Exact {
        return true;
    }
    let (_, o_re, o_im) =
        ComplexFloat::unsigned_pow_x_minus_1_prec_ref(*base, x, *prec_re, *prec_im);
    (*rm_re != Exact || o_re == Equal) && (*rm_im != Exact || o_im == Equal)
}

pub fn exhaustive_complex_float_unsigned_pow_x_minus_1_part_precs_and_rms_gen()
-> It<(ComplexFloat, u64, u64, u64, RoundingMode, RoundingMode)> {
    Box::new(
        exhaustive_pairs(
            exhaustive_pairs(exhaustive_complex_floats(), exhaustive_unsigneds()),
            exhaustive_pairs(
                exhaustive_pairs_from_single(exhaustive_positive_primitive_ints()),
                exhaustive_pairs_from_single(exhaustive_rounding_modes()),
            ),
        )
        .map(|((x, base), ((prec_re, prec_im), (rm_re, rm_im)))| {
            (x, base, prec_re, prec_im, rm_re, rm_im)
        })
        .filter(complex_float_unsigned_pow_x_minus_1_prec_round_valid),
    )
}

pub fn exhaustive_complex_big_exponent_float_unsigned_base_part_precs_gen()
-> It<(ComplexBigExponentFloat, u64, u64, u64)> {
    Box::new(
        exhaustive_pairs(
            exhaustive_pairs(
                exhaustive_complex_big_exponent_floats(),
                exhaustive_unsigneds(),
            ),
            exhaustive_pairs_from_single(exhaustive_positive_primitive_ints()),
        )
        .map(|((x, base), (prec_re, prec_im))| (x, base, prec_re, prec_im))
        .filter(|(x, _, _, _)| {
            big_exponent_float_exponential_argument_is_small(&x.real)
                && big_exponent_float_trig_argument_is_small(&x.imaginary)
        }),
    )
}

pub(crate) fn complex_big_exponent_float_unsigned_pow_prec_round_valid(
    (x, base, prec_re, prec_im, rm_re, rm_im): &(
        ComplexBigExponentFloat,
        u64,
        u64,
        u64,
        RoundingMode,
        RoundingMode,
    ),
) -> bool {
    if !(big_exponent_float_exponential_argument_is_small(&x.real)
        && big_exponent_float_trig_argument_is_small(&x.imaginary))
    {
        return false;
    }
    if *rm_re != Exact && *rm_im != Exact {
        return true;
    }
    let (_, o_re, o_im) =
        ComplexBigExponentFloat::unsigned_pow_prec_ref(*base, x, *prec_re, *prec_im);
    (*rm_re != Exact || o_re == Equal) && (*rm_im != Exact || o_im == Equal)
}

pub fn exhaustive_complex_big_exponent_float_unsigned_pow_part_precs_and_rms_gen() -> It<(
    ComplexBigExponentFloat,
    u64,
    u64,
    u64,
    RoundingMode,
    RoundingMode,
)> {
    Box::new(
        exhaustive_pairs(
            exhaustive_pairs(
                exhaustive_complex_big_exponent_floats(),
                exhaustive_unsigneds(),
            ),
            exhaustive_pairs(
                exhaustive_pairs_from_single(exhaustive_positive_primitive_ints()),
                exhaustive_pairs_from_single(exhaustive_rounding_modes()),
            ),
        )
        .map(|((x, base), ((prec_re, prec_im), (rm_re, rm_im)))| {
            (x, base, prec_re, prec_im, rm_re, rm_im)
        })
        .filter(complex_big_exponent_float_unsigned_pow_prec_round_valid),
    )
}

pub(crate) fn complex_big_exponent_float_unsigned_pow_x_minus_1_prec_round_valid(
    (x, base, prec_re, prec_im, rm_re, rm_im): &(
        ComplexBigExponentFloat,
        u64,
        u64,
        u64,
        RoundingMode,
        RoundingMode,
    ),
) -> bool {
    if !(big_exponent_float_exponential_argument_is_small(&x.real)
        && big_exponent_float_trig_argument_is_small(&x.imaginary))
    {
        return false;
    }
    if *rm_re != Exact && *rm_im != Exact {
        return true;
    }
    let (_, o_re, o_im) =
        ComplexBigExponentFloat::unsigned_pow_x_minus_1_prec_ref(*base, x, *prec_re, *prec_im);
    (*rm_re != Exact || o_re == Equal) && (*rm_im != Exact || o_im == Equal)
}

pub fn exhaustive_complex_big_exponent_float_unsigned_pow_x_minus_1_part_precs_and_rms_gen() -> It<
    (
        ComplexBigExponentFloat,
        u64,
        u64,
        u64,
        RoundingMode,
        RoundingMode,
    ),
> {
    Box::new(
        exhaustive_pairs(
            exhaustive_pairs(
                exhaustive_complex_big_exponent_floats(),
                exhaustive_unsigneds(),
            ),
            exhaustive_pairs(
                exhaustive_pairs_from_single(exhaustive_positive_primitive_ints()),
                exhaustive_pairs_from_single(exhaustive_rounding_modes()),
            ),
        )
        .map(|((x, base), ((prec_re, prec_im), (rm_re, rm_im)))| {
            (x, base, prec_re, prec_im, rm_re, rm_im)
        })
        .filter(complex_big_exponent_float_unsigned_pow_x_minus_1_prec_round_valid),
    )
}

pub fn exhaustive_gaussian_rational_unsigned_base_part_precs_gen()
-> It<(GaussianRational, u64, u64, u64)> {
    Box::new(
        exhaustive_pairs(
            exhaustive_pairs(exhaustive_gaussian_rationals(), exhaustive_unsigneds()),
            exhaustive_pairs_from_single(exhaustive_positive_primitive_ints()),
        )
        .map(|((x, base), (prec_re, prec_im))| (x, base, prec_re, prec_im)),
    )
}

pub(crate) fn gaussian_rational_unsigned_pow_prec_round_valid(
    (x, base, prec_re, prec_im, rm_re, rm_im): &(
        GaussianRational,
        u64,
        u64,
        u64,
        RoundingMode,
        RoundingMode,
    ),
) -> bool {
    if *rm_re != Exact && *rm_im != Exact {
        return true;
    }
    let (_, o_re, o_im) =
        ComplexFloat::unsigned_pow_gaussian_rational_prec_ref(*base, x, *prec_re, *prec_im);
    (*rm_re != Exact || o_re == Equal) && (*rm_im != Exact || o_im == Equal)
}

pub fn exhaustive_gaussian_rational_unsigned_pow_part_precs_and_rms_gen()
-> It<(GaussianRational, u64, u64, u64, RoundingMode, RoundingMode)> {
    Box::new(
        exhaustive_pairs(
            exhaustive_pairs(exhaustive_gaussian_rationals(), exhaustive_unsigneds()),
            exhaustive_pairs(
                exhaustive_pairs_from_single(exhaustive_positive_primitive_ints()),
                exhaustive_pairs_from_single(exhaustive_rounding_modes()),
            ),
        )
        .map(|((x, base), ((prec_re, prec_im), (rm_re, rm_im)))| {
            (x, base, prec_re, prec_im, rm_re, rm_im)
        })
        .filter(gaussian_rational_unsigned_pow_prec_round_valid),
    )
}

pub(crate) fn gaussian_rational_unsigned_pow_x_minus_1_prec_round_valid(
    (x, base, prec_re, prec_im, rm_re, rm_im): &(
        GaussianRational,
        u64,
        u64,
        u64,
        RoundingMode,
        RoundingMode,
    ),
) -> bool {
    if *rm_re != Exact && *rm_im != Exact {
        return true;
    }
    let (_, o_re, o_im) = ComplexFloat::unsigned_pow_x_minus_1_gaussian_rational_prec_ref(
        *base, x, *prec_re, *prec_im,
    );
    (*rm_re != Exact || o_re == Equal) && (*rm_im != Exact || o_im == Equal)
}

pub fn exhaustive_gaussian_rational_unsigned_pow_x_minus_1_part_precs_and_rms_gen()
-> It<(GaussianRational, u64, u64, u64, RoundingMode, RoundingMode)> {
    Box::new(
        exhaustive_pairs(
            exhaustive_pairs(exhaustive_gaussian_rationals(), exhaustive_unsigneds()),
            exhaustive_pairs(
                exhaustive_pairs_from_single(exhaustive_positive_primitive_ints()),
                exhaustive_pairs_from_single(exhaustive_rounding_modes()),
            ),
        )
        .map(|((x, base), ((prec_re, prec_im), (rm_re, rm_im)))| {
            (x, base, prec_re, prec_im, rm_re, rm_im)
        })
        .filter(gaussian_rational_unsigned_pow_x_minus_1_prec_round_valid),
    )
}

pub(crate) fn complex_float_gamma_prec_round_valid(
    (x, prec_re, prec_im, rm_re, rm_im): &(ComplexFloat, u64, u64, RoundingMode, RoundingMode),
) -> bool {
    if *rm_re != Exact && *rm_im != Exact {
        return true;
    }
    let (_, o_re, o_im) = x.gamma_prec_ref(*prec_re, *prec_im);
    (*rm_re != Exact || o_re == Equal) && (*rm_im != Exact || o_im == Equal)
}

pub fn exhaustive_complex_float_gamma_part_precs_and_rms_gen()
-> It<(ComplexFloat, u64, u64, RoundingMode, RoundingMode)> {
    Box::new(
        exhaustive_pairs(
            exhaustive_complex_floats(),
            exhaustive_pairs(
                exhaustive_pairs_from_single(exhaustive_positive_primitive_ints()),
                exhaustive_pairs_from_single(exhaustive_rounding_modes()),
            ),
        )
        .map(|(x, ((prec_re, prec_im), (rm_re, rm_im)))| (x, prec_re, prec_im, rm_re, rm_im))
        .filter(complex_float_gamma_prec_round_valid),
    )
}

pub(crate) fn complex_float_gamma_round_valid(
    (x, rm_re, rm_im): &(ComplexFloat, RoundingMode, RoundingMode),
) -> bool {
    if *rm_re != Exact && *rm_im != Exact {
        return true;
    }
    let (_, o_re, o_im) = x.gamma_round_ref(Nearest, Nearest);
    (*rm_re != Exact || o_re == Equal) && (*rm_im != Exact || o_im == Equal)
}

pub fn exhaustive_complex_float_gamma_rms_gen() -> It<(ComplexFloat, RoundingMode, RoundingMode)> {
    Box::new(
        exhaustive_pairs(
            exhaustive_complex_floats(),
            exhaustive_pairs_from_single(exhaustive_rounding_modes()),
        )
        .map(|(x, (rm_re, rm_im))| (x, rm_re, rm_im))
        .filter(complex_float_gamma_round_valid),
    )
}

pub(crate) fn complex_big_exponent_float_gamma_prec_round_valid(
    (x, prec_re, prec_im, rm_re, rm_im): &(
        ComplexBigExponentFloat,
        u64,
        u64,
        RoundingMode,
        RoundingMode,
    ),
) -> bool {
    if !complex_big_exponent_float_hyperbolic_argument_is_small(x) {
        return false;
    }
    if *rm_re != Exact && *rm_im != Exact {
        return true;
    }
    let (_, o_re, o_im) = x.gamma_prec_ref(*prec_re, *prec_im);
    (*rm_re != Exact || o_re == Equal) && (*rm_im != Exact || o_im == Equal)
}

pub fn exhaustive_complex_big_exponent_float_gamma_part_precs_and_rms_gen() -> It<(
    ComplexBigExponentFloat,
    u64,
    u64,
    RoundingMode,
    RoundingMode,
)> {
    Box::new(
        exhaustive_pairs(
            exhaustive_complex_big_exponent_floats(),
            exhaustive_pairs(
                exhaustive_pairs_from_single(exhaustive_positive_primitive_ints()),
                exhaustive_pairs_from_single(exhaustive_rounding_modes()),
            ),
        )
        .map(|(x, ((prec_re, prec_im), (rm_re, rm_im)))| (x, prec_re, prec_im, rm_re, rm_im))
        .filter(complex_big_exponent_float_gamma_prec_round_valid),
    )
}

pub(crate) fn gaussian_rational_gamma_prec_round_valid(
    (x, prec_re, prec_im, rm_re, rm_im): &(GaussianRational, u64, u64, RoundingMode, RoundingMode),
) -> bool {
    if *rm_re != Exact && *rm_im != Exact {
        return true;
    }
    let (_, o_re, o_im) =
        ComplexBigExponentFloat::gamma_gaussian_rational_prec_ref(x, *prec_re, *prec_im);
    (*rm_re != Exact || o_re == Equal) && (*rm_im != Exact || o_im == Equal)
}

pub fn exhaustive_gaussian_rational_gamma_part_precs_and_rms_gen()
-> It<(GaussianRational, u64, u64, RoundingMode, RoundingMode)> {
    Box::new(
        exhaustive_pairs(
            exhaustive_gaussian_rationals(),
            exhaustive_pairs(
                exhaustive_pairs_from_single(exhaustive_positive_primitive_ints()),
                exhaustive_pairs_from_single(exhaustive_rounding_modes()),
            ),
        )
        .map(|(x, ((prec_re, prec_im), (rm_re, rm_im)))| (x, prec_re, prec_im, rm_re, rm_im))
        .filter(gaussian_rational_gamma_prec_round_valid),
    )
}

pub(crate) fn complex_float_digamma_prec_round_valid(
    (x, prec_re, prec_im, rm_re, rm_im): &(ComplexFloat, u64, u64, RoundingMode, RoundingMode),
) -> bool {
    if *rm_re != Exact && *rm_im != Exact {
        return true;
    }
    let (_, o_re, o_im) = x.digamma_prec_ref(*prec_re, *prec_im);
    (*rm_re != Exact || o_re == Equal) && (*rm_im != Exact || o_im == Equal)
}

pub fn exhaustive_complex_float_digamma_part_precs_and_rms_gen()
-> It<(ComplexFloat, u64, u64, RoundingMode, RoundingMode)> {
    Box::new(
        exhaustive_pairs(
            exhaustive_complex_floats(),
            exhaustive_pairs(
                exhaustive_pairs_from_single(exhaustive_positive_primitive_ints()),
                exhaustive_pairs_from_single(exhaustive_rounding_modes()),
            ),
        )
        .map(|(x, ((prec_re, prec_im), (rm_re, rm_im)))| (x, prec_re, prec_im, rm_re, rm_im))
        .filter(complex_float_digamma_prec_round_valid),
    )
}

pub(crate) fn complex_float_digamma_round_valid(
    (x, rm_re, rm_im): &(ComplexFloat, RoundingMode, RoundingMode),
) -> bool {
    if *rm_re != Exact && *rm_im != Exact {
        return true;
    }
    let (_, o_re, o_im) = x.digamma_round_ref(Nearest, Nearest);
    (*rm_re != Exact || o_re == Equal) && (*rm_im != Exact || o_im == Equal)
}

pub fn exhaustive_complex_float_digamma_rms_gen() -> It<(ComplexFloat, RoundingMode, RoundingMode)>
{
    Box::new(
        exhaustive_pairs(
            exhaustive_complex_floats(),
            exhaustive_pairs_from_single(exhaustive_rounding_modes()),
        )
        .map(|(x, (rm_re, rm_im))| (x, rm_re, rm_im))
        .filter(complex_float_digamma_round_valid),
    )
}

pub(crate) fn complex_big_exponent_float_digamma_prec_round_valid_2(
    (x, prec_re, prec_im, rm_re, rm_im): &(
        ComplexBigExponentFloat,
        u64,
        u64,
        RoundingMode,
        RoundingMode,
    ),
) -> bool {
    if *rm_re != Exact && *rm_im != Exact {
        return true;
    }
    let (_, o_re, o_im) = x.digamma_prec_ref(*prec_re, *prec_im);
    (*rm_re != Exact || o_re == Equal) && (*rm_im != Exact || o_im == Equal)
}

pub(crate) fn complex_big_exponent_float_digamma_prec_round_valid(
    (x, prec_re, prec_im, rm_re, rm_im): &(
        ComplexBigExponentFloat,
        u64,
        u64,
        RoundingMode,
        RoundingMode,
    ),
) -> bool {
    complex_big_exponent_float_hyperbolic_argument_is_small(x)
        && complex_big_exponent_float_digamma_prec_round_valid_2(&(
            x.clone(),
            *prec_re,
            *prec_im,
            *rm_re,
            *rm_im,
        ))
}

pub fn exhaustive_complex_big_exponent_float_digamma_part_precs_and_rms_gen() -> It<(
    ComplexBigExponentFloat,
    u64,
    u64,
    RoundingMode,
    RoundingMode,
)> {
    Box::new(
        exhaustive_pairs(
            exhaustive_complex_big_exponent_floats(),
            exhaustive_pairs(
                exhaustive_pairs_from_single(exhaustive_positive_primitive_ints()),
                exhaustive_pairs_from_single(exhaustive_rounding_modes()),
            ),
        )
        .map(|(x, ((prec_re, prec_im), (rm_re, rm_im)))| (x, prec_re, prec_im, rm_re, rm_im))
        .filter(complex_big_exponent_float_digamma_prec_round_valid),
    )
}

pub fn exhaustive_complex_big_exponent_float_digamma_part_precs_and_rms_gen_var_1() -> It<(
    ComplexBigExponentFloat,
    u64,
    u64,
    RoundingMode,
    RoundingMode,
)> {
    Box::new(
        exhaustive_pairs(
            exhaustive_complex_big_exponent_floats(),
            exhaustive_pairs(
                exhaustive_pairs_from_single(exhaustive_positive_primitive_ints()),
                exhaustive_pairs_from_single(exhaustive_rounding_modes()),
            ),
        )
        .map(|(x, ((prec_re, prec_im), (rm_re, rm_im)))| (x, prec_re, prec_im, rm_re, rm_im))
        .filter(complex_big_exponent_float_digamma_prec_round_valid_2),
    )
}

pub(crate) fn gaussian_rational_digamma_prec_round_valid(
    (x, prec_re, prec_im, rm_re, rm_im): &(GaussianRational, u64, u64, RoundingMode, RoundingMode),
) -> bool {
    if *rm_re != Exact && *rm_im != Exact {
        return true;
    }
    let (_, o_re, o_im) =
        ComplexBigExponentFloat::digamma_gaussian_rational_prec_ref(x, *prec_re, *prec_im);
    (*rm_re != Exact || o_re == Equal) && (*rm_im != Exact || o_im == Equal)
}

pub fn exhaustive_gaussian_rational_digamma_part_precs_and_rms_gen()
-> It<(GaussianRational, u64, u64, RoundingMode, RoundingMode)> {
    Box::new(
        exhaustive_pairs(
            exhaustive_gaussian_rationals(),
            exhaustive_pairs(
                exhaustive_pairs_from_single(exhaustive_positive_primitive_ints()),
                exhaustive_pairs_from_single(exhaustive_rounding_modes()),
            ),
        )
        .map(|(x, ((prec_re, prec_im), (rm_re, rm_im)))| (x, prec_re, prec_im, rm_re, rm_im))
        .filter(gaussian_rational_digamma_prec_round_valid),
    )
}

pub(crate) fn complex_float_ln_gamma_prec_round_valid(
    (x, prec_re, prec_im, rm_re, rm_im): &(ComplexFloat, u64, u64, RoundingMode, RoundingMode),
) -> bool {
    if *rm_re != Exact && *rm_im != Exact {
        return true;
    }
    let (_, o_re, o_im) = x.ln_gamma_prec_ref(*prec_re, *prec_im);
    (*rm_re != Exact || o_re == Equal) && (*rm_im != Exact || o_im == Equal)
}

pub fn exhaustive_complex_float_ln_gamma_part_precs_and_rms_gen()
-> It<(ComplexFloat, u64, u64, RoundingMode, RoundingMode)> {
    Box::new(
        exhaustive_pairs(
            exhaustive_complex_floats(),
            exhaustive_pairs(
                exhaustive_pairs_from_single(exhaustive_positive_primitive_ints()),
                exhaustive_pairs_from_single(exhaustive_rounding_modes()),
            ),
        )
        .map(|(x, ((prec_re, prec_im), (rm_re, rm_im)))| (x, prec_re, prec_im, rm_re, rm_im))
        .filter(complex_float_ln_gamma_prec_round_valid),
    )
}

pub(crate) fn complex_float_ln_gamma_round_valid(
    (x, rm_re, rm_im): &(ComplexFloat, RoundingMode, RoundingMode),
) -> bool {
    if *rm_re != Exact && *rm_im != Exact {
        return true;
    }
    let (_, o_re, o_im) = x.ln_gamma_round_ref(Nearest, Nearest);
    (*rm_re != Exact || o_re == Equal) && (*rm_im != Exact || o_im == Equal)
}

pub fn exhaustive_complex_float_ln_gamma_rms_gen() -> It<(ComplexFloat, RoundingMode, RoundingMode)>
{
    Box::new(
        exhaustive_pairs(
            exhaustive_complex_floats(),
            exhaustive_pairs_from_single(exhaustive_rounding_modes()),
        )
        .map(|(x, (rm_re, rm_im))| (x, rm_re, rm_im))
        .filter(complex_float_ln_gamma_round_valid),
    )
}

pub(crate) fn complex_big_exponent_float_ln_gamma_prec_round_valid_2(
    (x, prec_re, prec_im, rm_re, rm_im): &(
        ComplexBigExponentFloat,
        u64,
        u64,
        RoundingMode,
        RoundingMode,
    ),
) -> bool {
    if *rm_re != Exact && *rm_im != Exact {
        return true;
    }
    let (_, o_re, o_im) = x.ln_gamma_prec_ref(*prec_re, *prec_im);
    (*rm_re != Exact || o_re == Equal) && (*rm_im != Exact || o_im == Equal)
}

pub(crate) fn complex_big_exponent_float_ln_gamma_prec_round_valid(
    (x, prec_re, prec_im, rm_re, rm_im): &(
        ComplexBigExponentFloat,
        u64,
        u64,
        RoundingMode,
        RoundingMode,
    ),
) -> bool {
    complex_big_exponent_float_hyperbolic_argument_is_small(x)
        && complex_big_exponent_float_ln_gamma_prec_round_valid_2(&(
            x.clone(),
            *prec_re,
            *prec_im,
            *rm_re,
            *rm_im,
        ))
}

pub fn exhaustive_complex_big_exponent_float_ln_gamma_part_precs_and_rms_gen() -> It<(
    ComplexBigExponentFloat,
    u64,
    u64,
    RoundingMode,
    RoundingMode,
)> {
    Box::new(
        exhaustive_pairs(
            exhaustive_complex_big_exponent_floats(),
            exhaustive_pairs(
                exhaustive_pairs_from_single(exhaustive_positive_primitive_ints()),
                exhaustive_pairs_from_single(exhaustive_rounding_modes()),
            ),
        )
        .map(|(x, ((prec_re, prec_im), (rm_re, rm_im)))| (x, prec_re, prec_im, rm_re, rm_im))
        .filter(complex_big_exponent_float_ln_gamma_prec_round_valid),
    )
}

pub fn exhaustive_complex_big_exponent_float_ln_gamma_part_precs_and_rms_gen_var_1() -> It<(
    ComplexBigExponentFloat,
    u64,
    u64,
    RoundingMode,
    RoundingMode,
)> {
    Box::new(
        exhaustive_pairs(
            exhaustive_complex_big_exponent_floats(),
            exhaustive_pairs(
                exhaustive_pairs_from_single(exhaustive_positive_primitive_ints()),
                exhaustive_pairs_from_single(exhaustive_rounding_modes()),
            ),
        )
        .map(|(x, ((prec_re, prec_im), (rm_re, rm_im)))| (x, prec_re, prec_im, rm_re, rm_im))
        .filter(complex_big_exponent_float_ln_gamma_prec_round_valid_2),
    )
}

pub(crate) fn gaussian_rational_ln_gamma_prec_round_valid(
    (x, prec_re, prec_im, rm_re, rm_im): &(GaussianRational, u64, u64, RoundingMode, RoundingMode),
) -> bool {
    if *rm_re != Exact && *rm_im != Exact {
        return true;
    }
    let (_, o_re, o_im) =
        ComplexBigExponentFloat::ln_gamma_gaussian_rational_prec_ref(x, *prec_re, *prec_im);
    (*rm_re != Exact || o_re == Equal) && (*rm_im != Exact || o_im == Equal)
}

pub fn exhaustive_gaussian_rational_ln_gamma_part_precs_and_rms_gen()
-> It<(GaussianRational, u64, u64, RoundingMode, RoundingMode)> {
    Box::new(
        exhaustive_pairs(
            exhaustive_gaussian_rationals(),
            exhaustive_pairs(
                exhaustive_pairs_from_single(exhaustive_positive_primitive_ints()),
                exhaustive_pairs_from_single(exhaustive_rounding_modes()),
            ),
        )
        .map(|(x, ((prec_re, prec_im), (rm_re, rm_im)))| (x, prec_re, prec_im, rm_re, rm_im))
        .filter(gaussian_rational_ln_gamma_prec_round_valid),
    )
}

pub(crate) fn complex_float_reciprocal_gamma_prec_round_valid(
    (x, prec_re, prec_im, rm_re, rm_im): &(ComplexFloat, u64, u64, RoundingMode, RoundingMode),
) -> bool {
    if *rm_re != Exact && *rm_im != Exact {
        return true;
    }
    let (_, o_re, o_im) = x.reciprocal_gamma_prec_ref(*prec_re, *prec_im);
    (*rm_re != Exact || o_re == Equal) && (*rm_im != Exact || o_im == Equal)
}

pub fn exhaustive_complex_float_reciprocal_gamma_part_precs_and_rms_gen()
-> It<(ComplexFloat, u64, u64, RoundingMode, RoundingMode)> {
    Box::new(
        exhaustive_pairs(
            exhaustive_complex_floats(),
            exhaustive_pairs(
                exhaustive_pairs_from_single(exhaustive_positive_primitive_ints()),
                exhaustive_pairs_from_single(exhaustive_rounding_modes()),
            ),
        )
        .map(|(x, ((prec_re, prec_im), (rm_re, rm_im)))| (x, prec_re, prec_im, rm_re, rm_im))
        .filter(complex_float_reciprocal_gamma_prec_round_valid),
    )
}

pub(crate) fn complex_float_reciprocal_gamma_round_valid(
    (x, rm_re, rm_im): &(ComplexFloat, RoundingMode, RoundingMode),
) -> bool {
    if *rm_re != Exact && *rm_im != Exact {
        return true;
    }
    let (_, o_re, o_im) = x.reciprocal_gamma_round_ref(Nearest, Nearest);
    (*rm_re != Exact || o_re == Equal) && (*rm_im != Exact || o_im == Equal)
}

pub fn exhaustive_complex_float_reciprocal_gamma_rms_gen()
-> It<(ComplexFloat, RoundingMode, RoundingMode)> {
    Box::new(
        exhaustive_pairs(
            exhaustive_complex_floats(),
            exhaustive_pairs_from_single(exhaustive_rounding_modes()),
        )
        .map(|(x, (rm_re, rm_im))| (x, rm_re, rm_im))
        .filter(complex_float_reciprocal_gamma_round_valid),
    )
}

pub(crate) fn complex_big_exponent_float_reciprocal_gamma_prec_round_valid(
    (x, prec_re, prec_im, rm_re, rm_im): &(
        ComplexBigExponentFloat,
        u64,
        u64,
        RoundingMode,
        RoundingMode,
    ),
) -> bool {
    if !complex_big_exponent_float_hyperbolic_argument_is_small(x) {
        return false;
    }
    if *rm_re != Exact && *rm_im != Exact {
        return true;
    }
    let (_, o_re, o_im) = x.reciprocal_gamma_prec_ref(*prec_re, *prec_im);
    (*rm_re != Exact || o_re == Equal) && (*rm_im != Exact || o_im == Equal)
}

pub fn exhaustive_complex_big_exponent_float_reciprocal_gamma_part_precs_and_rms_gen() -> It<(
    ComplexBigExponentFloat,
    u64,
    u64,
    RoundingMode,
    RoundingMode,
)> {
    Box::new(
        exhaustive_pairs(
            exhaustive_complex_big_exponent_floats(),
            exhaustive_pairs(
                exhaustive_pairs_from_single(exhaustive_positive_primitive_ints()),
                exhaustive_pairs_from_single(exhaustive_rounding_modes()),
            ),
        )
        .map(|(x, ((prec_re, prec_im), (rm_re, rm_im)))| (x, prec_re, prec_im, rm_re, rm_im))
        .filter(complex_big_exponent_float_reciprocal_gamma_prec_round_valid),
    )
}

pub(crate) fn gaussian_rational_reciprocal_gamma_prec_round_valid(
    (x, prec_re, prec_im, rm_re, rm_im): &(GaussianRational, u64, u64, RoundingMode, RoundingMode),
) -> bool {
    if *rm_re != Exact && *rm_im != Exact {
        return true;
    }
    let (_, o_re, o_im) =
        ComplexBigExponentFloat::reciprocal_gamma_gaussian_rational_prec_ref(x, *prec_re, *prec_im);
    (*rm_re != Exact || o_re == Equal) && (*rm_im != Exact || o_im == Equal)
}

pub fn exhaustive_gaussian_rational_reciprocal_gamma_part_precs_and_rms_gen()
-> It<(GaussianRational, u64, u64, RoundingMode, RoundingMode)> {
    Box::new(
        exhaustive_pairs(
            exhaustive_gaussian_rationals(),
            exhaustive_pairs(
                exhaustive_pairs_from_single(exhaustive_positive_primitive_ints()),
                exhaustive_pairs_from_single(exhaustive_rounding_modes()),
            ),
        )
        .map(|(x, ((prec_re, prec_im), (rm_re, rm_im)))| (x, prec_re, prec_im, rm_re, rm_im))
        .filter(gaussian_rational_reciprocal_gamma_prec_round_valid),
    )
}

pub(crate) fn complex_float_ln_abs_gamma_prec_round_valid(
    (x, prec, rm): &(ComplexFloat, u64, RoundingMode),
) -> bool {
    *rm != Exact || x.ln_abs_gamma_prec_ref(*prec).1 == Equal
}

pub fn exhaustive_complex_float_ln_abs_gamma_prec_and_rm_gen()
-> It<(ComplexFloat, u64, RoundingMode)> {
    Box::new(
        exhaustive_pairs(
            exhaustive_complex_floats(),
            exhaustive_pairs(
                exhaustive_positive_primitive_ints(),
                exhaustive_rounding_modes(),
            ),
        )
        .map(|(x, (prec, rm))| (x, prec, rm))
        .filter(complex_float_ln_abs_gamma_prec_round_valid),
    )
}

pub(crate) fn complex_float_ln_abs_gamma_round_valid(
    (x, rm): &(ComplexFloat, RoundingMode),
) -> bool {
    *rm != Exact || x.ln_abs_gamma_round_ref(Nearest).1 == Equal
}

pub fn exhaustive_complex_float_ln_abs_gamma_rm_gen() -> It<(ComplexFloat, RoundingMode)> {
    Box::new(
        exhaustive_pairs(exhaustive_complex_floats(), exhaustive_rounding_modes())
            .filter(complex_float_ln_abs_gamma_round_valid),
    )
}

pub(crate) fn complex_big_exponent_float_ln_abs_gamma_prec_round_valid(
    (x, prec, rm): &(ComplexBigExponentFloat, u64, RoundingMode),
) -> bool {
    complex_big_exponent_float_hyperbolic_argument_is_small(x)
        && (*rm != Exact || x.ln_abs_gamma_prec_ref(*prec).1 == Equal)
}

pub fn exhaustive_complex_big_exponent_float_ln_abs_gamma_prec_and_rm_gen()
-> It<(ComplexBigExponentFloat, u64, RoundingMode)> {
    Box::new(
        exhaustive_pairs(
            exhaustive_complex_big_exponent_floats(),
            exhaustive_pairs(
                exhaustive_positive_primitive_ints(),
                exhaustive_rounding_modes(),
            ),
        )
        .map(|(x, (prec, rm))| (x, prec, rm))
        .filter(complex_big_exponent_float_ln_abs_gamma_prec_round_valid),
    )
}

pub(crate) fn ln_abs_gamma_gaussian_rational_prec_round_valid(
    (x, prec, rm): &(GaussianRational, u64, RoundingMode),
) -> bool {
    *rm != Exact
        || ComplexBigExponentFloat::ln_abs_gamma_gaussian_rational_prec_ref(x, *prec).1 == Equal
}

pub fn exhaustive_gaussian_rational_ln_abs_gamma_prec_and_rm_gen()
-> It<(GaussianRational, u64, RoundingMode)> {
    Box::new(
        exhaustive_pairs(
            exhaustive_gaussian_rationals(),
            exhaustive_pairs(
                exhaustive_positive_primitive_ints(),
                exhaustive_rounding_modes(),
            ),
        )
        .map(|(x, (prec, rm))| (x, prec, rm))
        .filter(ln_abs_gamma_gaussian_rational_prec_round_valid),
    )
}

pub fn exhaustive_complex_big_exponent_float_unsigned_pair_gen_var_4()
-> It<(ComplexBigExponentFloat, u64)> {
    Box::new(
        exhaustive_pairs_big_tiny(
            exhaustive_complex_big_exponent_floats(),
            exhaustive_positive_primitive_ints(),
        )
        .filter(|(x, _)| complex_big_exponent_float_hyperbolic_argument_is_small(x)),
    )
}
