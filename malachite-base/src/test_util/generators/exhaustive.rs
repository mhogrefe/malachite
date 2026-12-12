// Copyright © 2026 Mikhail Hogrefe
//
// This file is part of Malachite.
//
// Malachite is free software: you can redistribute it and/or modify it under the terms of the GNU
// Lesser General Public License (LGPL) as published by the Free Software Foundation; either version
// 3 of the License, or (at your option) any later version. See <https://www.gnu.org/licenses/>.

use crate::bools::exhaustive::{ExhaustiveBools, exhaustive_bools};
use crate::chars::constants::NUMBER_OF_CHARS;
use crate::chars::exhaustive::{exhaustive_ascii_chars, exhaustive_chars};
use crate::foer_sequences::FoerSequence;
use crate::foer_sequences::exhaustive::exhaustive_foer_sequences;
use crate::iterators::bit_distributor::BitDistributorOutputType;
use crate::iterators::iter_windows;
use crate::maps::exhaustive::{exhaustive_b_tree_maps, exhaustive_hash_maps};
use crate::matrix::Matrix;
use crate::max;
use crate::num::arithmetic::traits::{
    ArithmeticCheckedShl, CheckedNeg, DivRound, Parity, PowerOf2, ShrRound, UnsignedAbs,
};
use crate::num::basic::floats::PrimitiveFloat;
use crate::num::basic::integers::PrimitiveInt;
use crate::num::basic::signeds::PrimitiveSigned;
use crate::num::basic::unsigneds::PrimitiveUnsigned;
use crate::num::conversion::string::options::exhaustive::{
    exhaustive_from_sci_string_options, exhaustive_sci_size_options, exhaustive_to_sci_options,
};
use crate::num::conversion::string::options::{FromSciStringOptions, SciSizeOptions, ToSciOptions};
use crate::num::conversion::traits::{
    ConvertibleFrom, Digits, ExactFrom, HasHalf, JoinHalves, RoundingFrom, SaturatingFrom,
    SplitInHalf, WrappingFrom,
};
use crate::num::exhaustive::{
    ExhaustiveSigneds, PrimitiveIntIncreasingRange, exhaustive_finite_primitive_floats,
    exhaustive_natural_signeds, exhaustive_negative_signeds,
    exhaustive_nonzero_finite_primitive_floats, exhaustive_nonzero_signeds,
    exhaustive_positive_finite_primitive_floats, exhaustive_positive_primitive_ints,
    exhaustive_primitive_float_range, exhaustive_primitive_floats,
    exhaustive_signed_inclusive_range, exhaustive_signed_range, exhaustive_signeds,
    exhaustive_unsigneds, primitive_int_increasing_inclusive_range, primitive_int_increasing_range,
};
use crate::num::factorization::traits::{IsPrime, IsProbablePrime};
use crate::num::float::NiceFloat;
use crate::num::iterators::{bit_distributor_sequence, ruler_sequence};
use crate::num::logic::traits::{BitBlockAccess, LeadingZeros, LowMask};
use crate::num::modular::traits::{ModIsReduced, ModMul, ModPowerOf2IsReduced, ModPowerOf2Mul};
use crate::num::number_theory::traits::CoprimeWith;
use crate::options::exhaustive::exhaustive_options;
use crate::orderings::exhaustive::exhaustive_orderings;
use crate::polynomial::Polynomial;
use crate::polynomial::arithmetic::traits::{ComposePowerOfX, MulPowerOfX};
use crate::rounding_modes::RoundingMode::{self, *};
use crate::rounding_modes::exhaustive::exhaustive_rounding_modes;
use crate::sets::exhaustive::{exhaustive_b_tree_sets, exhaustive_hash_sets};
use crate::slices::slice_test_zero;
use crate::strings::exhaustive::{exhaustive_strings, exhaustive_strings_using_chars};
use crate::strings::{StringsFromCharVecs, strings_from_char_vecs};
use crate::test_util::extra_variadic::{
    ExhaustiveTriples1Input, ExhaustiveTriplesXXY, Union3, exhaustive_duodecuples_from_single,
    exhaustive_octuples_from_single, exhaustive_quadruples_from_single, exhaustive_quadruples_xxxy,
    exhaustive_quadruples_xxxy_custom_output, exhaustive_quadruples_xxyx,
    exhaustive_quadruples_xxyz, exhaustive_quadruples_xyyx, exhaustive_quadruples_xyyz,
    exhaustive_quadruples_xyyz_custom_output, exhaustive_quadruples_xyzz,
    exhaustive_sextuples_from_single, exhaustive_triples_from_single, exhaustive_triples_xxy,
    exhaustive_triples_xxy_custom_output, exhaustive_triples_xyx,
    exhaustive_triples_xyx_custom_output, lex_triples_from_single, lex_triples_xyy, lex_union3s,
};
use crate::test_util::generators::common::{
    GMP_SPEC_C_TYPE_COUNT, GMP_SPEC_CONV_CHARS, GMP_SPEC_INTEGER_CONV_COUNT, GMP_SPEC_TYPE_STRS,
    It, gmp_spec_string_from_parts, permute_1_3_2, permute_2_1, permute_3_1_4_2, reshape_1_2_to_3,
    reshape_2_1_1_to_4, reshape_2_1_to_3, reshape_2_2_to_4, reshape_3_1_to_4,
};
use crate::test_util::generators::{
    digits_valid, discrete_log_triple, discrete_log_triple_prime, exhaustive_pairs_big_small,
    exhaustive_pairs_big_tiny, large_exponent, signed_assign_bits_valid, smallest_invalid_value,
    square_matrix_positions_with, unsigned_assign_bits_valid, unsigned_matrix_positions,
};
use crate::test_util::num::conversion::string::from_sci_string::DECIMAL_SCI_STRING_CHARS;
use crate::test_util::num::float::PRIMITIVE_FLOAT_CHARS;
use crate::test_util::num::modular::mod_mul::limbs_invert_limb_naive;
use crate::test_util::rounding_modes::ROUNDING_MODE_CHARS;
use crate::test_util::unsigned_matrix::linear_algebra::mod_solve::unsigned_matrix_mod_solve_naive;
use crate::tuples::exhaustive::{
    ExhaustiveDependentPairsYsGenerator, ExhaustivePairs, ExhaustivePairs1Input,
    ExhaustiveQuadruples, ExhaustiveTriples, ExhaustiveTriplesXYY, exhaustive_dependent_pairs,
    exhaustive_ordered_unique_pairs, exhaustive_pairs, exhaustive_pairs_custom_output,
    exhaustive_pairs_from_single, exhaustive_quadruples, exhaustive_triples,
    exhaustive_triples_custom_output, exhaustive_triples_xyy, exhaustive_triples_xyy_custom_output,
    lex_pairs, lex_pairs_from_single,
};
use crate::unsigned_matrix::UnsignedMatrix;
use crate::unsigned_matrix::exhaustive::{
    exhaustive_unsigned_matrices, exhaustive_unsigned_matrices_from_iterator,
    exhaustive_unsigned_matrices_with_dimensions,
    exhaustive_unsigned_matrices_with_dimensions_from_iterator,
    exhaustive_unsigned_square_matrices,
};
use crate::unsigned_polynomial::UnsignedPolynomial;
use crate::unsigned_polynomial::exhaustive::{
    exhaustive_unsigned_polynomials, exhaustive_unsigned_polynomials_from_iterators,
    exhaustive_unsigned_polynomials_min_degree,
};
use crate::unsigned_vector::UnsignedVector;
use crate::unsigned_vector::exhaustive::*;
use crate::vecs::exhaustive::{
    ExhaustiveFixedLengthVecs1Input, ExhaustiveVecs, LexFixedLengthVecsFromSingle, ShortlexVecs,
    exhaustive_vecs, exhaustive_vecs_fixed_length_from_single,
    exhaustive_vecs_length_inclusive_range, exhaustive_vecs_min_length,
    lex_vecs_fixed_length_from_single, shortlex_vecs, shortlex_vecs_length_inclusive_range,
    shortlex_vecs_min_length,
};
use alloc::collections::{BTreeMap, BTreeSet};
use core::cmp::Ordering;

#[cfg(not(feature = "std"))]
use hashbrown::{HashMap, HashSet};
use itertools::{Itertools, repeat_n};
use std::cmp::{max, min};
#[cfg(feature = "std")]
use std::collections::{HashMap, HashSet};
use std::iter::once;
use std::marker::PhantomData;
use std::vec::IntoIter;

// general

fn add_mul_inputs_valid<T: PrimitiveInt>(x: T, y: T, z: T) -> bool {
    x.checked_add_mul(y, z).is_some()
}

fn sub_mul_inputs_valid<T: PrimitiveInt>(x: T, y: T, z: T) -> bool {
    x.checked_sub_mul(y, z).is_some()
}

// -- bool --

pub fn exhaustive_bool_gen() -> It<bool> {
    Box::new(exhaustive_bools())
}

// -- char --

pub fn exhaustive_char_gen() -> It<char> {
    Box::new(exhaustive_chars())
}

#[allow(unstable_name_collisions)]
pub fn exhaustive_char_gen_var_1() -> It<char> {
    Box::new(char::MIN..char::MAX)
}

#[allow(unstable_name_collisions)]
pub fn exhaustive_char_gen_var_2() -> It<char> {
    Box::new('\u{1}'..=char::MAX)
}

// -- (char, char) --

pub fn exhaustive_char_pair_gen() -> It<(char, char)> {
    Box::new(exhaustive_pairs_from_single(exhaustive_chars()))
}

// -- FromSciStringOptions --

pub fn exhaustive_from_sci_string_options_gen() -> It<FromSciStringOptions> {
    Box::new(exhaustive_from_sci_string_options())
}

// -- (FromSciStringOptions, PrimitiveUnsigned) --

pub fn exhaustive_from_sci_string_options_unsigned_pair_gen_var_1<T: PrimitiveUnsigned>()
-> It<(FromSciStringOptions, T)> {
    Box::new(exhaustive_pairs(
        exhaustive_from_sci_string_options(),
        primitive_int_increasing_inclusive_range(T::TWO, T::from(36u8)),
    ))
}

// -- (FromSciStringOptions, RoundingMode) --

pub fn exhaustive_from_sci_string_options_rounding_mode_pair_gen()
-> It<(FromSciStringOptions, RoundingMode)> {
    Box::new(exhaustive_pairs(
        exhaustive_from_sci_string_options(),
        exhaustive_rounding_modes(),
    ))
}

// -- Option<PrimitiveUnsigned> --

pub fn exhaustive_option_unsigned_gen<T: PrimitiveUnsigned>() -> It<Option<T>> {
    Box::new(exhaustive_options(exhaustive_unsigneds()))
}

// -- PrimitiveFloat --

pub fn exhaustive_primitive_float_gen<T: PrimitiveFloat>() -> It<T> {
    Box::new(exhaustive_primitive_floats())
}

pub fn exhaustive_primitive_float_gen_var_1<T: PrimitiveFloat>() -> It<T> {
    Box::new(exhaustive_primitive_float_range(
        T::NEGATIVE_ONE / T::TWO,
        T::INFINITY,
    ))
}

struct ExhaustivePositiveNaturalFloats<T: PrimitiveFloat> {
    phantom: PhantomData<*const T>,
    done: bool,
    exponent: i64,
    limit: u64,
    mantissa: u64,
}

impl<T: PrimitiveFloat> Iterator for ExhaustivePositiveNaturalFloats<T> {
    type Item = T;

    fn next(&mut self) -> Option<T> {
        if self.done {
            None
        } else {
            let f = T::from_integer_mantissa_and_exponent(self.mantissa, self.exponent).unwrap();
            if f == T::MAX_FINITE {
                self.done = true;
            } else {
                self.mantissa += 1;
                if self.mantissa == self.limit {
                    self.mantissa >>= 1;
                    self.exponent += 1;
                    self.limit = u64::power_of_2(T::MANTISSA_WIDTH + 1);
                }
            }
            Some(f)
        }
    }
}

fn exhaustive_positive_natural_floats<T: PrimitiveFloat>() -> ExhaustivePositiveNaturalFloats<T> {
    ExhaustivePositiveNaturalFloats {
        phantom: PhantomData,
        done: false,
        exponent: 0,
        limit: u64::power_of_2(T::MANTISSA_WIDTH + 1),
        mantissa: 1,
    }
}

pub fn exhaustive_primitive_float_gen_var_2<T: PrimitiveFloat>() -> It<T> {
    Box::new(once(T::ZERO).chain(exhaustive_positive_natural_floats()))
}

pub fn exhaustive_primitive_float_gen_var_3<T: PrimitiveFloat>() -> It<T> {
    Box::new(exhaustive_positive_finite_primitive_floats::<T>().filter(|f| !f.is_integer()))
}

pub fn exhaustive_primitive_float_gen_var_4<T: PrimitiveFloat>() -> It<T> {
    let limit =
        T::from_integer_mantissa_and_exponent(1, i64::wrapping_from(T::MANTISSA_WIDTH)).unwrap();
    Box::new(
        exhaustive_positive_natural_floats::<T>()
            .take_while(move |&f| f <= limit)
            .map(|f| f - T::ONE / T::TWO),
    )
}

pub fn exhaustive_primitive_float_gen_var_5<T: PrimitiveFloat>() -> It<T> {
    Box::new(
        lex_pairs(
            exhaustive_primitive_float_gen_var_2::<T>(),
            exhaustive_bools(),
        )
        .map(|(f, b)| if b { f } else { -f }),
    )
}

pub fn exhaustive_primitive_float_gen_var_6<T: PrimitiveFloat>() -> It<T> {
    Box::new(
        lex_pairs(
            exhaustive_primitive_float_gen_var_3::<T>(),
            exhaustive_bools(),
        )
        .map(|(f, b)| if b { f } else { -f }),
    )
}

pub fn exhaustive_primitive_float_gen_var_7<T: PrimitiveFloat>() -> It<T> {
    Box::new(
        lex_pairs(
            exhaustive_primitive_float_gen_var_4::<T>(),
            exhaustive_bools(),
        )
        .map(|(f, b)| if b { f } else { -f }),
    )
}

pub fn exhaustive_primitive_float_gen_var_8<T: PrimitiveFloat>() -> It<T> {
    Box::new(exhaustive_finite_primitive_floats())
}

pub fn exhaustive_primitive_float_gen_var_9<T: PrimitiveFloat>() -> It<T> {
    Box::new(exhaustive_primitive_floats::<T>().filter(|&f| !f.is_nan() && f != T::INFINITY))
}

pub fn exhaustive_primitive_float_gen_var_10<T: PrimitiveFloat>() -> It<T> {
    Box::new(
        exhaustive_primitive_floats::<T>().filter(|&f| !f.is_nan() && f != T::NEGATIVE_INFINITY),
    )
}

pub fn exhaustive_primitive_float_gen_var_11<T: PrimitiveFloat>() -> It<T> {
    Box::new(exhaustive_primitive_floats::<T>().filter(|&f| !f.is_nan()))
}

pub fn exhaustive_primitive_float_gen_var_12<T: PrimitiveFloat>() -> It<T> {
    Box::new(exhaustive_nonzero_finite_primitive_floats())
}

pub fn exhaustive_primitive_float_gen_var_13<T: PrimitiveFloat, U: PrimitiveUnsigned>() -> It<T>
where
    NiceFloat<T>: TryFrom<U>,
{
    Box::new(
        exhaustive_unsigneds::<U>().filter_map(|x| NiceFloat::<T>::try_from(x).ok().map(|x| x.0)),
    )
}

pub fn exhaustive_primitive_float_gen_var_14<T: PrimitiveFloat, U: PrimitiveSigned>() -> It<T>
where
    NiceFloat<T>: TryFrom<U>,
{
    Box::new(
        exhaustive_signeds::<U>().filter_map(|x| NiceFloat::<T>::try_from(x).ok().map(|x| x.0)),
    )
}

pub fn exhaustive_primitive_float_gen_var_15<
    T: PrimitiveFloat,
    U: ConvertibleFrom<T> + PrimitiveInt,
>() -> It<T> {
    Box::new(exhaustive_primitive_floats::<T>().filter(|&f| !U::convertible_from(f)))
}

pub fn exhaustive_primitive_float_gen_var_16<
    T: PrimitiveFloat + RoundingFrom<U>,
    U: PrimitiveUnsigned,
>() -> It<T> {
    let limit = min(
        NiceFloat(T::rounding_from(U::MAX, Down).0),
        NiceFloat(
            T::from_integer_mantissa_and_exponent(1, i64::wrapping_from(T::MANTISSA_WIDTH))
                .unwrap(),
        ),
    )
    .0;
    Box::new(
        exhaustive_positive_natural_floats::<T>()
            .take_while(move |&f| f <= limit)
            .map(|f| f - T::ONE / T::TWO),
    )
}

pub fn exhaustive_primitive_float_gen_var_17<
    T: PrimitiveFloat + RoundingFrom<U>,
    U: PrimitiveSigned,
>() -> It<T> {
    let min_limit = min(
        NiceFloat(-T::rounding_from(U::MIN, Down).0),
        NiceFloat(
            T::from_integer_mantissa_and_exponent(1, i64::wrapping_from(T::MANTISSA_WIDTH))
                .unwrap(),
        ),
    )
    .0;
    let max_limit = min(
        NiceFloat(T::rounding_from(U::MAX, Down).0),
        NiceFloat(
            T::from_integer_mantissa_and_exponent(1, i64::wrapping_from(T::MANTISSA_WIDTH))
                .unwrap(),
        ),
    )
    .0;
    Box::new(
        exhaustive_positive_natural_floats::<T>()
            .take_while(move |&f| f <= max_limit)
            .map(|f| f - T::ONE / T::TWO)
            .interleave(
                exhaustive_positive_natural_floats::<T>()
                    .take_while(move |&f| f <= min_limit)
                    .map(|f| T::ONE / T::TWO - f),
            ),
    )
}

pub fn exhaustive_primitive_float_gen_var_18<T: PrimitiveFloat>() -> It<T> {
    Box::new(exhaustive_positive_finite_primitive_floats::<T>())
}

pub fn exhaustive_primitive_float_gen_var_19<T: PrimitiveFloat>() -> It<T> {
    Box::new(exhaustive_primitive_float_range(
        T::ZERO,
        T::power_of_2(T::MAX_EXPONENT),
    ))
}

// -- (PrimitiveFloat, PrimitiveFloat) --

pub fn exhaustive_primitive_float_pair_gen<T: PrimitiveFloat>() -> It<(T, T)> {
    Box::new(exhaustive_pairs_from_single(exhaustive_primitive_floats()))
}

pub fn exhaustive_primitive_float_pair_gen_var_1<T: PrimitiveFloat>() -> It<(T, T)> {
    Box::new(exhaustive_pairs_from_single(
        exhaustive_primitive_floats::<T>().filter(|&f| !f.is_nan()),
    ))
}

// -- (PrimitiveFloat, PrimitiveFloat, PrimitiveFloat) --

pub fn exhaustive_primitive_float_triple_gen<T: PrimitiveFloat>() -> It<(T, T, T)> {
    Box::new(exhaustive_triples_from_single(exhaustive_primitive_floats()))
}

// -- (PrimitiveFloat, PrimitiveInt) --

pub fn exhaustive_primitive_float_primitive_int_pair_gen_var_1<
    T: PrimitiveFloat,
    U: PrimitiveInt,
>() -> It<(T, U)> {
    Box::new(exhaustive_pairs_big_tiny(
        exhaustive_positive_finite_primitive_floats(),
        exhaustive_positive_primitive_ints(),
    ))
}

// -- (PrimitiveFloat, PrimitiveSigned) --

pub fn exhaustive_primitive_float_signed_pair_gen<T: PrimitiveFloat, U: PrimitiveSigned>()
-> It<(T, U)> {
    Box::new(exhaustive_pairs_big_tiny(
        exhaustive_primitive_floats(),
        exhaustive_signeds(),
    ))
}

pub fn exhaustive_primitive_float_signed_pair_gen_var_1<T: PrimitiveFloat, U: PrimitiveSigned>()
-> It<(T, U)> {
    Box::new(exhaustive_pairs_big_tiny(
        exhaustive_positive_finite_primitive_floats(),
        exhaustive_signeds(),
    ))
}

pub fn exhaustive_primitive_float_signed_pair_gen_var_2<T: PrimitiveFloat>() -> It<(T, i64)> {
    Box::new(
        exhaustive_pairs_big_tiny(
            exhaustive_primitive_float_range(T::ONE, T::TWO),
            exhaustive_signed_inclusive_range(T::MIN_EXPONENT, T::MAX_EXPONENT),
        )
        .filter(|&(m, e)| m.precision() <= T::max_precision_for_sci_exponent(e)),
    )
}

pub fn exhaustive_primitive_float_signed_pair_gen_var_3<T: PrimitiveFloat>() -> It<(T, i64)> {
    Box::new(exhaustive_pairs_big_tiny(
        exhaustive_primitive_float_range(T::ONE, T::TWO),
        exhaustive_signeds(),
    ))
}

pub fn exhaustive_primitive_float_signed_pair_gen_var_4<T: PrimitiveFloat, U: PrimitiveSigned>()
-> It<(T, U)> {
    Box::new(exhaustive_pairs_big_tiny(
        exhaustive_primitive_floats(),
        exhaustive_signeds(),
    ))
}

// -- (PrimitiveFloat, PrimitiveSigned, PrimitiveUnsigned) --

pub fn exhaustive_primitive_float_signed_unsigned_triple_gen_var_1<
    T: PrimitiveFloat,
    U: PrimitiveSigned,
    V: PrimitiveUnsigned,
>() -> It<(T, U, V)> {
    reshape_1_2_to_3(Box::new(exhaustive_pairs_big_small(
        exhaustive_primitive_floats(),
        exhaustive_pairs(exhaustive_signeds(), exhaustive_positive_primitive_ints()),
    )))
}

// -- (PrimitiveFloat, PrimitiveUnsigned) --

pub fn exhaustive_primitive_float_unsigned_pair_gen_var_1<
    T: PrimitiveFloat,
    U: PrimitiveUnsigned,
>() -> It<(T, U)> {
    Box::new(exhaustive_pairs_big_tiny(
        exhaustive_positive_finite_primitive_floats(),
        exhaustive_unsigneds(),
    ))
}

pub fn exhaustive_primitive_float_unsigned_pair_gen_var_2<T: PrimitiveFloat>() -> It<(T, u64)> {
    Box::new(exhaustive_pairs_big_tiny(
        exhaustive_primitive_float_range(T::ONE, T::TWO),
        exhaustive_unsigneds(),
    ))
}

pub fn exhaustive_primitive_float_unsigned_pair_gen_var_3<
    T: PrimitiveFloat,
    U: PrimitiveUnsigned,
>() -> It<(T, U)> {
    Box::new(exhaustive_pairs_big_tiny(
        exhaustive_primitive_floats(),
        exhaustive_positive_primitive_ints(),
    ))
}

// -- (PrimitiveFloat, PrimitiveUnsigned, RoundingMode) --

pub fn exhaustive_primitive_float_unsigned_rounding_mode_triple_gen_var_1<
    T: PrimitiveFloat,
    U: PrimitiveUnsigned,
>() -> It<(T, U, RoundingMode)> {
    reshape_2_1_to_3(Box::new(lex_pairs(
        exhaustive_pairs_big_tiny(
            exhaustive_positive_finite_primitive_floats(),
            exhaustive_unsigneds(),
        ),
        exhaustive_rounding_modes(),
    )))
}

pub fn exhaustive_primitive_float_unsigned_rounding_mode_triple_gen_var_2<T: PrimitiveFloat>()
-> It<(T, u64, RoundingMode)> {
    reshape_2_1_to_3(Box::new(lex_pairs(
        exhaustive_pairs_big_tiny(
            exhaustive_primitive_float_range(T::ONE, T::TWO),
            exhaustive_unsigneds(),
        ),
        exhaustive_rounding_modes(),
    )))
}

// var 3 is in malachite-float.

// -- (PrimitiveFloat, RoundingMode) --

pub(crate) fn float_rounding_mode_filter_var_1<T: PrimitiveFloat>(p: &(T, RoundingMode)) -> bool {
    let &(f, rm) = p;
    match rm {
        Floor | Up => f >= T::ZERO,
        Ceiling | Down => f > T::NEGATIVE_ONE,
        Nearest => f >= T::NEGATIVE_ONE / T::TWO,
        Exact => f >= T::ZERO && f.is_integer(),
    }
}

pub fn exhaustive_primitive_float_rounding_mode_pair_gen_var_1<T: PrimitiveFloat>()
-> It<(T, RoundingMode)> {
    Box::new(
        lex_pairs(
            exhaustive_finite_primitive_floats(),
            exhaustive_rounding_modes(),
        )
        .filter(float_rounding_mode_filter_var_1),
    )
}

pub fn exhaustive_primitive_float_rounding_mode_pair_gen_var_2<T: PrimitiveFloat>()
-> It<(T, RoundingMode)> {
    Box::new(
        lex_pairs(
            exhaustive_finite_primitive_floats::<T>(),
            exhaustive_rounding_modes(),
        )
        .filter(|&(f, rm)| rm != Exact || f.is_integer()),
    )
}

pub fn exhaustive_primitive_float_rounding_mode_pair_gen_var_3<
    T: PrimitiveFloat + RoundingFrom<U>,
    U: ConvertibleFrom<T> + PrimitiveInt,
>() -> It<(T, RoundingMode)> {
    let f_min = T::rounding_from(U::MIN, Down).0;
    let f_max = T::rounding_from(U::MAX, Down).0;
    Box::new(
        lex_pairs(
            exhaustive_primitive_floats::<T>().filter(|f| !f.is_nan()),
            exhaustive_rounding_modes(),
        )
        .filter(move |&(f, rm)| match rm {
            Up => f >= f_min && f <= f_max,
            Ceiling => f <= f_max,
            Floor => f >= f_min,
            Down | Nearest => true,
            Exact => U::convertible_from(f),
        }),
    )
}

// -- PrimitiveInt --

pub fn exhaustive_primitive_int_gen_var_1<T: PrimitiveInt>() -> It<T> {
    Box::new(exhaustive_positive_primitive_ints())
}

pub fn exhaustive_primitive_int_gen_var_2<T: PrimitiveInt>() -> It<T> {
    Box::new(primitive_int_increasing_inclusive_range(T::TWO, T::MAX))
}

pub fn exhaustive_primitive_int_gen_var_3<T: PrimitiveInt>() -> It<T> {
    Box::new(primitive_int_increasing_range(T::ZERO, T::exact_from(36)))
}

pub fn exhaustive_primitive_int_gen_var_4<T: PrimitiveInt>() -> It<T> {
    Box::new(primitive_int_increasing_inclusive_range(
        T::TWO,
        T::exact_from(36),
    ))
}

pub fn exhaustive_primitive_int_gen_var_5<T: PrimitiveInt>() -> It<T> {
    Box::new(primitive_int_increasing_inclusive_range(
        T::power_of_2(T::WIDTH - 2),
        T::MAX,
    ))
}

pub fn exhaustive_primitive_int_gen_var_6<T: PrimitiveInt>() -> It<T> {
    Box::new(primitive_int_increasing_inclusive_range(
        T::wrapping_from(5u8),
        T::MAX,
    ))
}

// -- (PrimitiveInt, PrimitiveInt) --

pub fn exhaustive_primitive_int_pair_gen_var_1<T: PrimitiveInt, U: ExactFrom<u8> + PrimitiveInt>()
-> It<(T, U)> {
    Box::new(lex_pairs(
        exhaustive_positive_primitive_ints(),
        primitive_int_increasing_inclusive_range(U::TWO, U::exact_from(36u8)),
    ))
}

pub fn exhaustive_primitive_int_pair_gen_var_2<T: PrimitiveInt, U: PrimitiveInt>() -> It<(T, U)> {
    Box::new(exhaustive_pairs_big_tiny(
        exhaustive_positive_primitive_ints(),
        exhaustive_positive_primitive_ints(),
    ))
}

pub fn exhaustive_primitive_int_pair_gen_var_3<T: PrimitiveInt, U: PrimitiveInt>() -> T1<T, U> {
    Box::new(exhaustive_pairs_big_small(
        exhaustive_positive_primitive_ints(),
        primitive_int_increasing_inclusive_range(U::TWO, U::MAX),
    ))
}

pub fn exhaustive_primitive_int_pair_gen_var_4<T: PrimitiveInt>() -> It<(T, T)> {
    Box::new(exhaustive_ordered_unique_pairs(
        exhaustive_positive_primitive_ints(),
    ))
}

// -- (PrimitiveInt, PrimitiveUnsigned) --

pub fn exhaustive_primitive_int_unsigned_pair_gen_var_1<T: PrimitiveInt, U: PrimitiveUnsigned>()
-> It<(T, U)> {
    Box::new(exhaustive_pairs_big_tiny(
        exhaustive_positive_primitive_ints(),
        exhaustive_unsigneds(),
    ))
}

pub fn exhaustive_primitive_int_unsigned_pair_gen_var_2<T: PrimitiveInt, U: PrimitiveUnsigned>()
-> It<(T, U)> {
    Box::new(exhaustive_pairs(
        primitive_int_increasing_inclusive_range(T::power_of_2(T::WIDTH - 2), T::MAX),
        exhaustive_unsigneds(),
    ))
}

pub fn exhaustive_primitive_int_unsigned_pair_gen_var_3<T: PrimitiveInt>() -> It<(T, T)> {
    Box::new(exhaustive_pairs_from_single(
        primitive_int_increasing_inclusive_range(T::TWO, T::MAX),
    ))
}

// -- (PrimitiveInt, PrimitiveUnsigned, PrimitiveUnsigned) --

pub fn exhaustive_primitive_int_unsigned_unsigned_triple_gen_var_1<
    T: PrimitiveInt,
    U: PrimitiveUnsigned,
>() -> It<(T, U, U)> {
    Box::new(
        exhaustive_triples_xyy_custom_output(
            exhaustive_positive_primitive_ints(),
            exhaustive_unsigneds(),
            BitDistributorOutputType::normal(1),
            BitDistributorOutputType::tiny(),
            BitDistributorOutputType::tiny(),
        )
        .filter_map(|(x, y, z): (T, U, U)| y.checked_add(z).map(|new_z| (x, y, new_z))),
    )
}

// -- (PrimitiveInt, RoundingMode) --

pub fn exhaustive_primitive_int_rounding_mode_pair_gen_var_1<T: PrimitiveInt>()
-> It<(T, RoundingMode)> {
    Box::new(lex_pairs(
        exhaustive_positive_primitive_ints(),
        exhaustive_rounding_modes(),
    ))
}

pub fn exhaustive_primitive_int_rounding_mode_pair_gen_var_2<T: PrimitiveInt>()
-> It<(T, RoundingMode)> {
    Box::new(lex_pairs(
        exhaustive_positive_primitive_ints(),
        exhaustive_rounding_modes().filter(|&rm| rm != Exact),
    ))
}

// -- PrimitiveSigned --

pub fn exhaustive_signed_gen<T: PrimitiveSigned>() -> It<T> {
    Box::new(exhaustive_signeds())
}

pub fn exhaustive_signed_gen_var_1<T: PrimitiveSigned>() -> It<T> {
    Box::new(exhaustive_signed_inclusive_range(T::MIN + T::ONE, T::MAX))
}

pub fn exhaustive_signed_gen_var_2<T: PrimitiveSigned>() -> It<T> {
    Box::new(exhaustive_natural_signeds())
}

pub fn exhaustive_signed_gen_var_3<T: PrimitiveSigned>() -> It<T> {
    Box::new(exhaustive_signeds().filter(|&x| x != T::ZERO && x != T::NEGATIVE_ONE))
}

pub fn exhaustive_signed_gen_var_4<T: PrimitiveSigned>() -> It<T> {
    Box::new(exhaustive_negative_signeds())
}

pub fn exhaustive_signed_gen_var_5<T: PrimitiveSigned>() -> It<T> {
    Box::new(exhaustive_nonzero_signeds())
}

pub fn exhaustive_signed_gen_var_6<T: PrimitiveSigned, U: ConvertibleFrom<T> + PrimitiveFloat>()
-> It<T> {
    Box::new(exhaustive_signeds().filter(|&x| U::convertible_from(x)))
}

pub fn exhaustive_signed_gen_var_7<T: PrimitiveSigned, U: ConvertibleFrom<T> + PrimitiveFloat>()
-> It<T> {
    Box::new(
        primitive_int_increasing_inclusive_range(
            T::saturating_from(U::SMALLEST_UNREPRESENTABLE_UINT),
            T::MAX,
        )
        .interleave(
            primitive_int_increasing_inclusive_range(
                T::MIN,
                T::saturating_from(U::SMALLEST_UNREPRESENTABLE_UINT).saturating_neg(),
            )
            .rev(),
        )
        .filter(|&x| !U::convertible_from(x)),
    )
}

pub fn exhaustive_signed_gen_var_8<T: PrimitiveSigned, U: ConvertibleFrom<T> + PrimitiveFloat>()
-> It<T> {
    Box::new(
        iter_windows(
            2,
            primitive_int_increasing_inclusive_range(
                T::exact_from(U::SMALLEST_UNREPRESENTABLE_UINT),
                T::MAX,
            )
            .filter(|&x| U::convertible_from(x)),
        )
        .filter_map(|xs| {
            let mut xs = xs.into_iter();
            let a = xs.next().unwrap();
            let diff = xs.next().unwrap() - a;
            if diff.even() {
                // This happens almost always
                Some(a + (diff >> 1))
            } else {
                None
            }
        })
        .interleave(
            iter_windows(
                2,
                primitive_int_increasing_inclusive_range(
                    T::MIN,
                    T::exact_from(U::SMALLEST_UNREPRESENTABLE_UINT)
                        .checked_neg()
                        .unwrap(),
                )
                .rev()
                .filter(|&x| U::convertible_from(x)),
            )
            .filter_map(|xs| {
                let mut xs = xs.into_iter();
                let a = xs.next().unwrap();
                let diff = a - xs.next().unwrap();
                if diff.even() {
                    // This happens almost always
                    Some(a - (diff >> 1))
                } else {
                    None
                }
            }),
        ),
    )
}

pub fn exhaustive_signed_gen_var_9<
    U: PrimitiveUnsigned + WrappingFrom<S>,
    S: PrimitiveSigned + WrappingFrom<U>,
>() -> It<S> {
    let limit = S::wrapping_from(U::wrapping_from(S::MAX).floor_sqrt());
    Box::new(exhaustive_signed_inclusive_range(-limit, limit))
}

pub fn exhaustive_signed_gen_var_10<T: PrimitiveFloat>() -> It<i64> {
    Box::new(exhaustive_signed_inclusive_range(
        T::MIN_EXPONENT,
        T::MAX_EXPONENT,
    ))
}

pub fn exhaustive_signed_gen_var_11<T: PrimitiveSigned>() -> It<T> {
    Box::new(exhaustive_signeds().filter(|&x| x != T::ZERO && x != T::MIN))
}

pub fn exhaustive_signed_gen_var_12<T: PrimitiveSigned>() -> It<T> {
    Box::new(
        primitive_int_increasing_inclusive_range(T::ZERO, T::low_mask(T::WIDTH - 2))
            .map(|u| (u << 1) | T::ONE),
    )
}

// -- (PrimitiveSigned, PrimitiveSigned) --

pub fn exhaustive_signed_pair_gen<T: PrimitiveSigned>() -> It<(T, T)> {
    Box::new(exhaustive_pairs_from_single(exhaustive_signeds()))
}

pub fn exhaustive_signed_pair_gen_var_1<T: PrimitiveSigned>() -> It<(T, T)> {
    Box::new(
        exhaustive_pairs_from_single(exhaustive_natural_signeds())
            .interleave(exhaustive_pairs_from_single(exhaustive_negative_signeds())),
    )
}

pub fn exhaustive_signed_pair_gen_var_3<T: PrimitiveSigned, U: PrimitiveSigned>() -> It<(T, U)> {
    Box::new(exhaustive_pairs_big_tiny(
        exhaustive_signeds(),
        exhaustive_signeds(),
    ))
}

struct TakeWhileExtra<I: Iterator, P: Fn(&I::Item) -> bool> {
    xs: I,
    p: P,
    false_seen: bool,
}

impl<I: Iterator, P: Fn(&I::Item) -> bool> Iterator for TakeWhileExtra<I, P> {
    type Item = I::Item;

    fn next(&mut self) -> Option<I::Item> {
        loop {
            let x = self.xs.next()?;
            if (self.p)(&x) {
                return Some(x);
            } else if self.false_seen {
                return None;
            }
            self.false_seen = true;
        }
    }
}

#[inline]
const fn take_while_extra<I: Iterator, P: Fn(&I::Item) -> bool>(
    xs: I,
    p: P,
) -> TakeWhileExtra<I, P> {
    TakeWhileExtra {
        xs,
        p,
        false_seen: false,
    }
}

struct SignedDivisiblePairsGenerator<T: PrimitiveSigned> {
    phantom: PhantomData<*const T>,
}

impl<T: PrimitiveSigned> ExhaustiveDependentPairsYsGenerator<T, T, It<T>>
    for SignedDivisiblePairsGenerator<T>
{
    #[inline]
    fn get_ys(&self, y: &T) -> It<T> {
        // A simple take_while doesn't work. For example, if T is i8 and y is 64, trying to
        // checked-multiply y by the exhaustive signeds gives [Some(0), Some(64), Some(-64), None,
        // Some(-128), None, None, ...], where the first None corresponds to 128, which is not
        // representable as an i8. Doing a take_while would lose the Some(-128). Instead, we use
        // take_while_extra, which is like a take_while, but it waits until it sees a second None to
        // stop iterating.
        let y = *y;
        Box::new(
            take_while_extra(
                exhaustive_signeds().map(move |k| y.checked_mul(k)),
                Option::is_some,
            )
            .map(Option::unwrap),
        )
    }
}

pub fn exhaustive_signed_pair_gen_var_4<T: PrimitiveSigned>() -> It<(T, T)> {
    permute_2_1(Box::new(exhaustive_dependent_pairs(
        bit_distributor_sequence(
            BitDistributorOutputType::normal(1),
            BitDistributorOutputType::normal(1),
        ),
        exhaustive_nonzero_signeds(),
        SignedDivisiblePairsGenerator {
            phantom: PhantomData,
        },
    )))
}

pub fn exhaustive_signed_pair_gen_var_5<T: PrimitiveSigned>() -> It<(T, T)> {
    Box::new(
        exhaustive_pairs(exhaustive_signeds(), exhaustive_nonzero_signeds())
            .filter(|&(x, y)| x != T::MIN || y != T::NEGATIVE_ONE),
    )
}

pub fn exhaustive_signed_pair_gen_var_6<T: PrimitiveSigned>() -> It<(T, T)> {
    Box::new(
        exhaustive_pairs(exhaustive_signeds::<T>(), exhaustive_nonzero_signeds::<T>())
            .filter(|&(x, y)| !x.divisible_by(y)),
    )
}

pub fn exhaustive_signed_pair_gen_var_7<T: PrimitiveSigned>() -> It<(T, T)> {
    Box::new(exhaustive_pairs(
        exhaustive_signeds(),
        exhaustive_nonzero_signeds(),
    ))
}

pub fn exhaustive_signed_pair_gen_var_8<T: PrimitiveSigned>() -> It<(T, T)> {
    Box::new(exhaustive_pairs_from_single(exhaustive_natural_signeds()))
}

pub fn exhaustive_signed_pair_gen_var_9<T: PrimitiveSigned>() -> It<(T, T)> {
    Box::new(exhaustive_pairs(
        exhaustive_signeds(),
        primitive_int_increasing_inclusive_range(T::ZERO, T::low_mask(T::WIDTH - 2))
            .map(|u| (u << 1) | T::ONE),
    ))
}

pub fn exhaustive_signed_pair_gen_var_10<T: PrimitiveSigned>() -> It<(T, T)>
where
    <T as UnsignedAbs>::Output: PrimitiveUnsigned,
{
    Box::new(
        exhaustive_pairs_from_single(
            primitive_int_increasing_inclusive_range(T::ZERO, T::low_mask(T::WIDTH - 2))
                .map(|u| (u << 1) | T::ONE),
        )
        .filter(|&(a, b): &(T, T)| a.unsigned_abs().coprime_with(b.unsigned_abs())),
    )
}

pub fn exhaustive_signed_pair_gen_var_11<
    U: PrimitiveUnsigned,
    S: PrimitiveSigned + UnsignedAbs<Output = U>,
>() -> It<(S, S)> {
    Box::new(
        exhaustive_pairs_from_single(exhaustive_signeds())
            .filter(|&(x, y): &(S, S)| x.unsigned_abs().coprime_with(y.unsigned_abs())),
    )
}

pub fn exhaustive_signed_pair_gen_var_12<T: PrimitiveSigned, U: PrimitiveSigned>() -> It<(T, U)> {
    Box::new(exhaustive_pairs(exhaustive_signeds(), exhaustive_signeds()))
}

pub fn exhaustive_signed_pair_gen_var_13<T: PrimitiveSigned>() -> It<(T, T)> {
    Box::new(
        exhaustive_pairs_from_single(exhaustive_signeds())
            .filter(|&(n, k)| T::checked_binomial_coefficient(n, k).is_some()),
    )
}

pub fn exhaustive_signed_pair_gen_var_14<T: PrimitiveSigned>() -> It<(T, T)> {
    Box::new(
        exhaustive_pairs_from_single(exhaustive_signeds::<T>())
            .filter(|&(_, y): &(T, T)| y > T::ONE || y < T::NEGATIVE_ONE),
    )
}

// -- (PrimitiveSigned, PrimitiveSigned, PrimitiveSigned) --

pub fn exhaustive_signed_triple_gen<T: PrimitiveSigned>() -> It<(T, T, T)> {
    Box::new(exhaustive_triples_from_single(exhaustive_signeds()))
}

pub fn exhaustive_signed_triple_gen_var_1<T: PrimitiveSigned>() -> It<(T, T, T)> {
    Box::new(
        exhaustive_triples_from_single(exhaustive_signeds())
            .filter(|&(x, y, z)| add_mul_inputs_valid(x, y, z)),
    )
}

pub fn exhaustive_signed_triple_gen_var_2<T: PrimitiveSigned>() -> It<(T, T, T)> {
    Box::new(
        exhaustive_triples_from_single(exhaustive_signeds())
            .filter(|&(x, y, z)| sub_mul_inputs_valid(x, y, z)),
    )
}

pub fn exhaustive_signed_triple_gen_var_3<T: PrimitiveSigned>() -> It<(T, T, T)> {
    Box::new(
        exhaustive_triples_from_single(exhaustive_natural_signeds())
            .interleave(exhaustive_triples_from_single(exhaustive_negative_signeds())),
    )
}

struct SignedModEqTriplesInnerGenerator<U: PrimitiveUnsigned, S: PrimitiveSigned> {
    phantom: PhantomData<(U, S)>,
}

impl<U: PrimitiveUnsigned, S: PrimitiveSigned + WrappingFrom<U>>
    ExhaustiveDependentPairsYsGenerator<(U, U), (S, S), It<(S, S)>>
    for SignedModEqTriplesInnerGenerator<U, S>
{
    #[inline]
    fn get_ys(&self, p: &(U, U)) -> It<(S, S)> {
        let &(m, k) = p;
        if k == U::ZERO {
            Box::new(exhaustive_signeds().map(|x| (x, x)))
        } else {
            let d = m.checked_mul(k).unwrap();
            let d_s = S::wrapping_from(d);
            Box::new(
                exhaustive_signed_inclusive_range(S::MIN, S::MAX.wrapping_sub(d_s))
                    .map(move |n| (n, n.wrapping_add(d_s)))
                    .interleave(
                        exhaustive_signed_inclusive_range(S::MIN, S::MAX.wrapping_sub(d_s))
                            .map(move |n| (n.wrapping_add(d_s), n)),
                    ),
            )
        }
    }
}

struct SignedModEqTriplesGenerator<U: PrimitiveUnsigned, S: PrimitiveSigned> {
    phantom: PhantomData<(U, S)>,
}

impl<U: PrimitiveUnsigned, S: PrimitiveSigned + UnsignedAbs<Output = U> + WrappingFrom<U>>
    ExhaustiveDependentPairsYsGenerator<S, (S, S), It<(S, S)>>
    for SignedModEqTriplesGenerator<U, S>
{
    #[inline]
    fn get_ys(&self, m: &S) -> It<(S, S)> {
        let m = *m;
        let m_abs = m.unsigned_abs();
        if m == S::ZERO {
            Box::new(exhaustive_signeds().map(|x| (x, x)))
        } else {
            Box::new(
                exhaustive_dependent_pairs(
                    bit_distributor_sequence(
                        BitDistributorOutputType::normal(1),
                        BitDistributorOutputType::normal(1),
                    ),
                    primitive_int_increasing_inclusive_range(U::ZERO, U::MAX / m_abs)
                        .map(move |k| (m_abs, k)),
                    SignedModEqTriplesInnerGenerator {
                        phantom: PhantomData,
                    },
                )
                .map(|p| p.1),
            )
        }
    }
}

pub fn exhaustive_signed_triple_gen_var_4<
    U: PrimitiveUnsigned,
    S: PrimitiveSigned + UnsignedAbs<Output = U> + WrappingFrom<U>,
>() -> It<(S, S, S)> {
    reshape_2_1_to_3(permute_2_1(Box::new(exhaustive_dependent_pairs(
        bit_distributor_sequence(
            BitDistributorOutputType::normal(1),
            BitDistributorOutputType::normal(1),
        ),
        exhaustive_signeds(),
        SignedModEqTriplesGenerator {
            phantom: PhantomData,
        },
    ))))
}

pub fn exhaustive_signed_triple_gen_var_5<T: PrimitiveSigned>() -> It<(T, T, T)> {
    Box::new(
        exhaustive_triples_from_single(exhaustive_signeds::<T>())
            .filter(|&(x, y, m)| !x.eq_mod(y, m)),
    )
}

pub fn exhaustive_signed_triple_gen_var_6<T: PrimitiveSigned>() -> It<(T, T, T)> {
    Box::new(exhaustive_triples_xxy(
        exhaustive_signeds(),
        primitive_int_increasing_inclusive_range(T::ZERO, T::low_mask(T::WIDTH - 2))
            .map(|u| (u << 1) | T::ONE),
    ))
}

pub fn exhaustive_signed_triple_gen_var_7<T: PrimitiveSigned>() -> It<(T, T, T)> {
    Box::new(exhaustive_triples_xyy(
        exhaustive_signeds(),
        primitive_int_increasing_inclusive_range(T::ZERO, T::low_mask(T::WIDTH - 2))
            .map(|u| (u << 1) | T::ONE),
    ))
}

// -- (PrimitiveFloat, PrimitiveFloat, PrimitiveFloat, PrimitiveFloat) --

pub fn exhaustive_primitive_float_quadruple_gen<T: PrimitiveFloat>() -> It<(T, T, T, T)> {
    Box::new(exhaustive_quadruples_from_single(
        exhaustive_primitive_floats(),
    ))
}

// -- (PrimitiveUnsigned, PrimitiveUnsigned, PrimitiveUnsigned, PrimitiveUnsigned) --

pub fn exhaustive_unsigned_quadruple_gen<T: PrimitiveUnsigned>() -> It<(T, T, T, T)> {
    Box::new(exhaustive_quadruples_from_single(exhaustive_unsigneds()))
}

// -- (PrimitiveSigned, PrimitiveSigned, PrimitiveSigned, PrimitiveSigned) --

pub fn exhaustive_signed_quadruple_gen<T: PrimitiveSigned>() -> It<(T, T, T, T)> {
    Box::new(exhaustive_quadruples_from_single(exhaustive_signeds()))
}

// -- (PrimitiveSigned, PrimitiveSigned, PrimitiveSigned, PrimitiveUnsigned) --

pub fn exhaustive_signed_signed_signed_unsigned_quadruple_gen_var_1<
    T: PrimitiveSigned,
    U: PrimitiveUnsigned,
>() -> It<(T, T, T, U)> {
    Box::new(exhaustive_quadruples_xxxy_custom_output(
        exhaustive_signeds(),
        exhaustive_unsigneds(),
        BitDistributorOutputType::normal(1),
        BitDistributorOutputType::normal(1),
        BitDistributorOutputType::normal(1),
        BitDistributorOutputType::tiny(),
    ))
}

// -- (PrimitiveSigned, PrimitiveSigned, PrimitiveUnsigned) --

struct SignedModPow2EqTriplesInnerGenerator<U: PrimitiveUnsigned, S: PrimitiveSigned> {
    phantom: PhantomData<(U, S)>,
}

impl<U: PrimitiveUnsigned, S: PrimitiveSigned + WrappingFrom<U>>
    ExhaustiveDependentPairsYsGenerator<(u64, U), (S, S), It<(S, S)>>
    for SignedModPow2EqTriplesInnerGenerator<U, S>
{
    #[inline]
    fn get_ys(&self, p: &(u64, U)) -> It<(S, S)> {
        let &(pow, k) = p;
        if k == U::ZERO {
            Box::new(exhaustive_signeds().map(|x| (x, x)))
        } else {
            let d = k << pow;
            let d_s = S::wrapping_from(d);
            Box::new(
                exhaustive_signed_inclusive_range(S::MIN, S::MAX.wrapping_sub(d_s))
                    .map(move |n| (n, n.wrapping_add(d_s)))
                    .interleave(
                        exhaustive_signed_inclusive_range(S::MIN, S::MAX.wrapping_sub(d_s))
                            .map(move |n| (n.wrapping_add(d_s), n)),
                    ),
            )
        }
    }
}

struct SignedModPow2EqTriplesGenerator<U: PrimitiveUnsigned, S: PrimitiveSigned> {
    phantom: PhantomData<(U, S)>,
}

impl<U: PrimitiveUnsigned, S: PrimitiveSigned + WrappingFrom<U>>
    ExhaustiveDependentPairsYsGenerator<u64, (S, S), It<(S, S)>>
    for SignedModPow2EqTriplesGenerator<U, S>
{
    #[inline]
    fn get_ys(&self, pow: &u64) -> It<(S, S)> {
        let pow = *pow;
        if pow >= S::WIDTH {
            Box::new(exhaustive_signeds().map(|x| (x, x)))
        } else {
            Box::new(
                exhaustive_dependent_pairs(
                    bit_distributor_sequence(
                        BitDistributorOutputType::normal(1),
                        BitDistributorOutputType::normal(1),
                    ),
                    primitive_int_increasing_inclusive_range(U::ZERO, U::MAX >> pow)
                        .map(move |k| (pow, k)),
                    SignedModPow2EqTriplesInnerGenerator {
                        phantom: PhantomData,
                    },
                )
                .map(|p| p.1),
            )
        }
    }
}

pub fn exhaustive_signed_signed_unsigned_triple_gen_var_1<
    U: PrimitiveUnsigned,
    S: PrimitiveSigned + WrappingFrom<U>,
>() -> It<(S, S, u64)> {
    reshape_2_1_to_3(permute_2_1(Box::new(exhaustive_dependent_pairs(
        ruler_sequence(),
        exhaustive_unsigneds(),
        SignedModPow2EqTriplesGenerator::<U, S> {
            phantom: PhantomData,
        },
    ))))
}

pub fn exhaustive_signed_signed_unsigned_triple_gen_var_2<T: PrimitiveSigned>() -> It<(T, T, u64)> {
    Box::new(
        exhaustive_triples_xxy_custom_output(
            exhaustive_signeds::<T>(),
            exhaustive_unsigneds(),
            BitDistributorOutputType::normal(1),
            BitDistributorOutputType::normal(1),
            BitDistributorOutputType::tiny(),
        )
        .filter(|&(x, y, pow)| !x.eq_mod_power_of_2(y, pow)),
    )
}

pub fn exhaustive_signed_signed_unsigned_triple_gen_var_3<
    T: PrimitiveSigned,
    U: PrimitiveSigned,
    V: PrimitiveUnsigned,
>() -> It<(T, U, V)> {
    reshape_1_2_to_3(Box::new(exhaustive_pairs_big_small(
        exhaustive_signeds(),
        exhaustive_pairs(exhaustive_signeds(), exhaustive_positive_primitive_ints()),
    )))
}

// -- (PrimitiveSigned, PrimitiveSigned, RoundingMode) --

pub fn exhaustive_signed_signed_rounding_mode_triple_gen_var_1<T: PrimitiveSigned>()
-> It<(T, T, RoundingMode)> {
    reshape_2_1_to_3(Box::new(
        lex_pairs(
            exhaustive_pairs(exhaustive_signeds::<T>(), exhaustive_nonzero_signeds::<T>()),
            exhaustive_rounding_modes(),
        )
        .filter(|&((x, y), rm)| {
            (x != T::MIN || y != T::NEGATIVE_ONE) && (rm != Exact || x.divisible_by(y))
        }),
    ))
}

fn round_to_multiple_unsigned_helper<T: PrimitiveUnsigned>(x: T, y: T, rm: RoundingMode) -> bool {
    if x == y {
        true
    } else if y == T::ZERO {
        rm == Down || rm == Floor || rm == Nearest
    } else {
        x.div_round(y, rm).0.checked_mul(y).is_some()
    }
}

fn round_to_multiple_signed_helper<
    U: PrimitiveUnsigned,
    S: TryFrom<U> + ConvertibleFrom<U> + PrimitiveSigned + UnsignedAbs<Output = U>,
>(
    x: S,
    y: S,
    rm: RoundingMode,
) -> bool {
    let x_abs = x.unsigned_abs();
    let y_abs = y.unsigned_abs();
    if x >= S::ZERO {
        round_to_multiple_unsigned_helper(x_abs, y_abs, rm)
            && S::convertible_from(x_abs.round_to_multiple(y_abs, rm).0)
    } else if !round_to_multiple_unsigned_helper(x_abs, y_abs, -rm) {
        false
    } else {
        let abs_result = x_abs.round_to_multiple(y_abs, -rm).0;
        abs_result == S::MIN.unsigned_abs()
            || S::try_from(abs_result)
                .ok()
                .and_then(CheckedNeg::checked_neg)
                .is_some()
    }
}

pub(crate) fn round_to_multiple_signed_filter_map<
    U: PrimitiveUnsigned,
    S: TryFrom<U> + ConvertibleFrom<U> + PrimitiveSigned + UnsignedAbs<Output = U>,
>(
    x: S,
    y: S,
    rm: RoundingMode,
) -> Option<(S, S, RoundingMode)> {
    if rm == Exact {
        x.checked_mul(y).map(|product| (product, y, rm))
    } else if round_to_multiple_signed_helper(x, y, rm) {
        Some((x, y, rm))
    } else {
        None
    }
}

pub fn exhaustive_signed_signed_rounding_mode_triple_gen_var_2<
    U: PrimitiveUnsigned,
    S: TryFrom<U> + ConvertibleFrom<U> + PrimitiveSigned + UnsignedAbs<Output = U>,
>() -> It<(S, S, RoundingMode)> {
    Box::new(
        lex_pairs(
            exhaustive_pairs(exhaustive_signeds(), exhaustive_nonzero_signeds()),
            exhaustive_rounding_modes(),
        )
        .filter_map(|((x, y), rm)| round_to_multiple_signed_filter_map::<U, S>(x, y, rm)),
    )
}

pub fn exhaustive_signed_signed_rounding_mode_triple_gen_var_3<
    T: PrimitiveSigned,
    U: PrimitiveSigned,
>() -> It<(T, U, RoundingMode)> {
    reshape_2_1_to_3(Box::new(
        lex_pairs(
            exhaustive_pairs_big_small(exhaustive_signeds::<T>(), exhaustive_signeds::<U>()),
            exhaustive_rounding_modes(),
        )
        .filter(|&((x, pow), rm)| {
            rm != Exact || pow <= U::ZERO || x.divisible_by_power_of_2(pow.exact_into())
        }),
    ))
}

pub fn exhaustive_signed_signed_rounding_mode_triple_gen_var_4<
    T: PrimitiveSigned,
    U: PrimitiveSigned,
>() -> It<(T, U, RoundingMode)> {
    reshape_2_1_to_3(Box::new(
        lex_pairs(
            exhaustive_pairs_big_small(exhaustive_signeds::<T>(), exhaustive_signeds::<U>()),
            exhaustive_rounding_modes(),
        )
        .filter(|&((x, pow), rm)| {
            let pow: i64 = pow.exact_into();
            rm != Exact || pow >= 0 || x.divisible_by_power_of_2(pow.unsigned_abs())
        }),
    ))
}

pub fn exhaustive_signed_signed_rounding_mode_triple_gen_var_5<T: PrimitiveSigned>()
-> It<(T, T, RoundingMode)> {
    reshape_2_1_to_3(Box::new(
        lex_pairs(
            exhaustive_pairs_from_single(exhaustive_signeds::<T>()),
            exhaustive_rounding_modes(),
        )
        .filter(|&((x, y), rm)| rm != Exact || (x ^ y).even()),
    ))
}

// -- (PrimitiveSigned, PrimitiveUnsigned) --

pub fn exhaustive_signed_unsigned_pair_gen<T: PrimitiveSigned, U: PrimitiveUnsigned>() -> It<(T, U)>
{
    Box::new(exhaustive_pairs(
        exhaustive_signeds(),
        exhaustive_unsigneds(),
    ))
}

pub fn exhaustive_signed_unsigned_pair_gen_var_2<T: PrimitiveSigned, U: PrimitiveUnsigned>()
-> It<(T, U)> {
    Box::new(exhaustive_pairs_big_tiny(
        exhaustive_signeds(),
        exhaustive_unsigneds(),
    ))
}

pub fn exhaustive_signed_unsigned_pair_gen_var_3<T: PrimitiveSigned>() -> It<(T, u64)> {
    Box::new(
        lex_pairs(
            exhaustive_natural_signeds(),
            primitive_int_increasing_range(0, T::WIDTH),
        )
        .interleave(exhaustive_pairs(
            exhaustive_negative_signeds(),
            exhaustive_unsigneds(),
        )),
    )
}

pub fn exhaustive_signed_unsigned_pair_gen_var_4<T: PrimitiveSigned>() -> It<(T, u64)> {
    Box::new(lex_pairs(
        exhaustive_signeds(),
        primitive_int_increasing_range(0, T::WIDTH),
    ))
}

pub fn exhaustive_signed_unsigned_pair_gen_var_5<T: PrimitiveSigned>() -> It<(T, u64)> {
    Box::new(
        lex_pairs(
            exhaustive_negative_signeds(),
            primitive_int_increasing_range(0, T::WIDTH),
        )
        .interleave(exhaustive_pairs(
            exhaustive_natural_signeds(),
            exhaustive_unsigneds(),
        )),
    )
}

pub fn exhaustive_signed_unsigned_pair_gen_var_6<
    T: PrimitiveSigned,
    U: ExactFrom<u8> + PrimitiveUnsigned,
>() -> It<(T, U)> {
    Box::new(lex_pairs(
        exhaustive_signeds(),
        primitive_int_increasing_inclusive_range(U::TWO, U::exact_from(36u8)),
    ))
}

pub fn exhaustive_signed_unsigned_pair_gen_var_7<T: PrimitiveSigned, U: PrimitiveUnsigned>()
-> It<(T, U)> {
    Box::new(exhaustive_pairs_big_tiny(
        exhaustive_natural_signeds(),
        exhaustive_unsigneds(),
    ))
}

pub fn exhaustive_signed_unsigned_pair_gen_var_8<
    T: PrimitiveSigned,
    U: ExactFrom<u8> + PrimitiveUnsigned,
>() -> It<(T, U)> {
    Box::new(lex_pairs(
        exhaustive_natural_signeds(),
        primitive_int_increasing_inclusive_range(U::TWO, U::exact_from(36u8)),
    ))
}

pub fn exhaustive_signed_unsigned_pair_gen_var_9<T: PrimitiveSigned, U: PrimitiveUnsigned>()
-> It<(T, U)> {
    Box::new(
        exhaustive_pairs_big_tiny(exhaustive_signeds::<T>(), exhaustive_unsigneds::<U>())
            .filter(|&(x, y)| !x.divisible_by_power_of_2(y.exact_into())),
    )
}

struct SignedDivisibleByP2PairsGenerator<T: PrimitiveSigned> {
    phantom: PhantomData<*const T>,
}

impl<T: PrimitiveSigned> ExhaustiveDependentPairsYsGenerator<u64, T, It<T>>
    for SignedDivisibleByP2PairsGenerator<T>
{
    #[inline]
    fn get_ys(&self, pow: &u64) -> It<T> {
        let pow = *pow;
        if pow >= T::WIDTH {
            Box::new(once(T::ZERO))
        } else if pow == 0 {
            Box::new(exhaustive_signeds())
        } else {
            Box::new(
                exhaustive_signed_inclusive_range(
                    -T::low_mask(T::WIDTH - pow),
                    T::low_mask(T::WIDTH - pow),
                )
                .map(move |k| k << pow),
            )
        }
    }
}

pub fn exhaustive_signed_unsigned_pair_gen_var_10<T: PrimitiveSigned>() -> It<(T, u64)> {
    permute_2_1(Box::new(exhaustive_dependent_pairs(
        ruler_sequence(),
        exhaustive_unsigneds(),
        SignedDivisibleByP2PairsGenerator {
            phantom: PhantomData,
        },
    )))
}

pub fn exhaustive_signed_unsigned_pair_gen_var_11<T: PrimitiveSigned>() -> It<(T, u64)> {
    Box::new(
        exhaustive_pairs_big_tiny(exhaustive_natural_signeds(), exhaustive_unsigneds()).interleave(
            exhaustive_pairs_big_tiny(
                exhaustive_signeds(),
                primitive_int_increasing_inclusive_range(0, T::WIDTH),
            ),
        ),
    )
}

pub fn exhaustive_signed_unsigned_pair_gen_var_12<T: PrimitiveSigned>() -> It<(T, u64)> {
    Box::new(
        exhaustive_pairs_big_tiny(
            exhaustive_signed_range(T::MIN + T::ONE, T::ONE),
            exhaustive_unsigneds(),
        )
        .interleave(exhaustive_pairs_big_tiny(
            exhaustive_signeds(),
            primitive_int_increasing_range(0, T::WIDTH),
        )),
    )
}

pub fn exhaustive_signed_unsigned_pair_gen_var_13<T: PrimitiveSigned, U: PrimitiveInt>()
-> It<(T, u64)> {
    Box::new(lex_pairs(
        exhaustive_signeds(),
        primitive_int_increasing_inclusive_range(0, U::WIDTH),
    ))
}

pub fn exhaustive_signed_unsigned_pair_gen_var_14<T: PrimitiveSigned, U: PrimitiveUnsigned>()
-> It<(T, U)> {
    Box::new(exhaustive_pairs(
        exhaustive_signed_inclusive_range(
            if T::WIDTH <= u64::WIDTH {
                T::MIN
            } else {
                -T::exact_from(u64::MAX)
            },
            T::saturating_from(u64::MAX),
        ),
        exhaustive_positive_primitive_ints(),
    ))
}

pub fn exhaustive_signed_unsigned_pair_gen_var_15<T: PrimitiveSigned>() -> It<(T, u64)> {
    Box::new(
        exhaustive_pairs(exhaustive_signeds::<T>(), exhaustive_unsigneds())
            .filter(|&(x, y)| x.checked_pow(y).is_some()),
    )
}

pub fn exhaustive_signed_unsigned_pair_gen_var_16<T: PrimitiveSigned, U: PrimitiveUnsigned>()
-> It<(T, U)> {
    Box::new(exhaustive_pairs_big_tiny(
        exhaustive_signed_range(T::MIN + T::ONE, T::ZERO),
        exhaustive_unsigneds(),
    ))
}

pub fn exhaustive_signed_unsigned_pair_gen_var_17<T: PrimitiveSigned, U: PrimitiveUnsigned>()
-> It<(T, U)> {
    Box::new(
        exhaustive_pairs_big_tiny(
            exhaustive_natural_signeds(),
            exhaustive_positive_primitive_ints(),
        )
        .interleave(exhaustive_pairs_big_tiny(
            exhaustive_negative_signeds(),
            exhaustive_unsigneds::<U>()
                .filter_map(|i| i.arithmetic_checked_shl(1).map(|j| j | U::ONE)),
        )),
    )
}

pub fn exhaustive_signed_unsigned_pair_gen_var_18<T: PrimitiveSigned, U: PrimitiveUnsigned>()
-> It<(T, U)> {
    Box::new(exhaustive_pairs(
        exhaustive_signeds(),
        exhaustive_positive_primitive_ints(),
    ))
}

pub fn exhaustive_signed_unsigned_pair_gen_var_19<T: PrimitiveSigned, U: PrimitiveUnsigned>()
-> It<(T, U)> {
    Box::new(exhaustive_pairs_big_tiny(
        exhaustive_signeds(),
        exhaustive_positive_primitive_ints(),
    ))
}

// -- (PrimitiveSigned, PrimitiveUnsigned, bool) --

pub fn exhaustive_signed_unsigned_bool_triple_gen_var_1<T: PrimitiveSigned>() -> It<(T, u64, bool)>
{
    Box::new(
        exhaustive_pairs_big_tiny(exhaustive_signeds(), exhaustive_unsigneds())
            .map(|(x, y)| (x, y, x < T::ZERO))
            .interleave(
                lex_pairs(
                    exhaustive_signeds(),
                    primitive_int_increasing_range(0, T::WIDTH),
                )
                .map(|(x, y)| (x, y, x >= T::ZERO)),
            ),
    )
}

// -- (PrimitiveSigned, PrimitiveUnsigned, PrimitiveUnsigned) --

pub fn exhaustive_signed_unsigned_unsigned_triple_gen_var_1<
    T: PrimitiveSigned,
    U: PrimitiveUnsigned,
    V: PrimitiveUnsigned,
>() -> It<(T, U, V)> {
    Box::new(exhaustive_triples_custom_output(
        exhaustive_signeds(),
        exhaustive_unsigneds(),
        exhaustive_unsigneds(),
        BitDistributorOutputType::normal(1),
        BitDistributorOutputType::normal(1),
        BitDistributorOutputType::tiny(),
    ))
}

pub fn exhaustive_signed_unsigned_unsigned_triple_gen_var_2<
    T: PrimitiveSigned,
    U: PrimitiveUnsigned,
>() -> It<(T, U, U)> {
    Box::new(
        exhaustive_triples_xyy_custom_output(
            exhaustive_positive_primitive_ints(),
            exhaustive_unsigneds(),
            BitDistributorOutputType::normal(1),
            BitDistributorOutputType::tiny(),
            BitDistributorOutputType::tiny(),
        )
        .interleave(exhaustive_triples_custom_output(
            exhaustive_signed_inclusive_range(T::MIN, T::ZERO),
            exhaustive_unsigneds(),
            primitive_int_increasing_inclusive_range(U::ZERO, U::exact_from(T::WIDTH)),
            BitDistributorOutputType::normal(1),
            BitDistributorOutputType::tiny(),
            BitDistributorOutputType::tiny(),
        ))
        .filter_map(|(x, y, z)| y.checked_add(z).map(|new_z| (x, y, new_z))),
    )
}

pub fn exhaustive_signed_unsigned_unsigned_triple_gen_var_3<
    T: PrimitiveSigned,
    U: ExactFrom<u8> + PrimitiveUnsigned,
    V: PrimitiveUnsigned,
>() -> It<(T, U, V)> {
    permute_1_3_2(reshape_2_1_to_3(Box::new(lex_pairs(
        exhaustive_pairs_big_tiny(exhaustive_signeds(), exhaustive_unsigneds()),
        primitive_int_increasing_inclusive_range(U::TWO, U::exact_from(36u8)),
    ))))
}

pub fn exhaustive_signed_unsigned_unsigned_triple_gen_var_4<
    T: PrimitiveSigned,
    U: PrimitiveUnsigned,
>() -> It<(T, T, U)> {
    Box::new(exhaustive_triples_xxy_custom_output(
        exhaustive_signeds(),
        exhaustive_unsigneds(),
        BitDistributorOutputType::normal(1),
        BitDistributorOutputType::normal(1),
        BitDistributorOutputType::tiny(),
    ))
}

// -- (PrimitiveSigned, PrimitiveUnsigned, PrimitiveUnsigned, PrimitiveUnsigned) --

pub fn exhaustive_signed_unsigned_unsigned_unsigned_quadruple_gen_var_1<
    T: PrimitiveSigned + UnsignedAbs<Output = U>,
    U: BitBlockAccess<Bits = U> + PrimitiveUnsigned,
>() -> It<(T, u64, u64, U)> {
    Box::new(
        exhaustive_quadruples_xyyz_custom_output(
            exhaustive_signeds(),
            exhaustive_unsigneds(),
            exhaustive_unsigneds(),
            BitDistributorOutputType::normal(1),
            BitDistributorOutputType::tiny(),
            BitDistributorOutputType::tiny(),
            BitDistributorOutputType::normal(1),
        )
        .filter_map(|(x, y, z, w): (T, u64, u64, U)| {
            y.checked_add(z).and_then(|new_z| {
                if signed_assign_bits_valid(x, y, new_z, w) {
                    Some((x, y, new_z, w))
                } else {
                    None
                }
            })
        }),
    )
}

// -- (PrimitiveSigned, PrimitiveUnsigned, RoundingMode) --

pub fn exhaustive_signed_unsigned_rounding_mode_triple_gen_var_1<T: PrimitiveSigned>()
-> It<(T, u64, RoundingMode)> {
    Box::new(
        lex_pairs(
            exhaustive_pairs_big_small(exhaustive_signeds::<T>(), exhaustive_unsigneds::<u64>()),
            exhaustive_rounding_modes(),
        )
        .filter_map(|((x, pow), rm)| round_to_multiple_of_power_of_2_filter_map(x, pow, rm)),
    )
}

pub fn exhaustive_signed_unsigned_rounding_mode_triple_gen_var_2<
    T: PrimitiveSigned,
    U: PrimitiveUnsigned,
>() -> It<(T, U, RoundingMode)> {
    reshape_2_1_to_3(Box::new(
        lex_pairs(
            exhaustive_pairs_big_small(exhaustive_signeds::<T>(), exhaustive_unsigneds::<U>()),
            exhaustive_rounding_modes(),
        )
        .filter(|&((x, y), rm)| rm != Exact || x.divisible_by_power_of_2(y.exact_into())),
    ))
}

// var 3 through 5 are in malachite-float.

pub fn exhaustive_signed_unsigned_rounding_mode_triple_gen_var_6<
    T: PrimitiveSigned,
    U: PrimitiveUnsigned,
>() -> It<(T, U, RoundingMode)> {
    reshape_2_1_to_3(Box::new(lex_pairs(
        exhaustive_pairs(
            exhaustive_signeds::<T>(),
            exhaustive_positive_primitive_ints::<U>(),
        ),
        exhaustive_rounding_modes(),
    )))
}

// -- (PrimitiveSigned, RoundingMode) --

pub fn exhaustive_signed_rounding_mode_pair_gen<T: PrimitiveSigned>() -> It<(T, RoundingMode)> {
    Box::new(lex_pairs(exhaustive_signeds(), exhaustive_rounding_modes()))
}

pub fn exhaustive_signed_rounding_mode_pair_gen_var_1<T: PrimitiveSigned>() -> It<(T, RoundingMode)>
{
    Box::new(lex_pairs(
        exhaustive_nonzero_signeds(),
        exhaustive_rounding_modes(),
    ))
}

pub fn exhaustive_signed_rounding_mode_pair_gen_var_2<T: PrimitiveSigned>() -> It<(T, RoundingMode)>
{
    Box::new(lex_pairs(
        exhaustive_signed_inclusive_range(T::MIN + T::ONE, T::MAX),
        exhaustive_rounding_modes(),
    ))
}

pub fn exhaustive_signed_rounding_mode_pair_gen_var_3<T: PrimitiveSigned>() -> It<(T, RoundingMode)>
{
    Box::new(lex_pairs(
        exhaustive_nonzero_signeds().filter(|&x| x != T::MIN),
        exhaustive_rounding_modes(),
    ))
}

pub fn exhaustive_signed_rounding_mode_pair_gen_var_4<
    T: PrimitiveSigned,
    U: ConvertibleFrom<T> + PrimitiveFloat,
>() -> It<(T, RoundingMode)> {
    Box::new(
        lex_pairs(exhaustive_signeds(), exhaustive_rounding_modes())
            .filter(|&(i, rm)| rm != Exact || U::convertible_from(i)),
    )
}

// -- (PrimitiveSigned, ToSciOptions) --

pub fn exhaustive_signed_to_sci_options_pair_gen<T: PrimitiveSigned>() -> It<(T, ToSciOptions)> {
    Box::new(exhaustive_pairs(
        exhaustive_signeds(),
        exhaustive_to_sci_options(),
    ))
}

type TSO = ToSciOptions;
pub fn exhaustive_signed_to_sci_options_pair_gen_var_1<T: PrimitiveSigned>() -> It<(T, TSO)> {
    Box::new(
        exhaustive_pairs(exhaustive_signeds::<T>(), exhaustive_to_sci_options())
            .filter(|(x, options)| x.fmt_sci_valid(*options)),
    )
}

// -- (PrimitiveSigned, Vec<bool>) --

struct SignedBoolVecPairGeneratorVar1;

impl<T: PrimitiveSigned>
    ExhaustiveDependentPairsYsGenerator<T, Vec<bool>, LexFixedLengthVecsFromSingle<ExhaustiveBools>>
    for SignedBoolVecPairGeneratorVar1
{
    #[inline]
    fn get_ys(&self, &x: &T) -> LexFixedLengthVecsFromSingle<ExhaustiveBools> {
        lex_vecs_fixed_length_from_single(
            u64::exact_from(x.to_bits_asc().len()),
            exhaustive_bools(),
        )
    }
}

pub fn exhaustive_signed_bool_vec_pair_gen_var_1<T: PrimitiveSigned>() -> It<(T, Vec<bool>)> {
    Box::new(exhaustive_dependent_pairs(
        bit_distributor_sequence(
            BitDistributorOutputType::normal(1),
            BitDistributorOutputType::normal(1),
        ),
        exhaustive_signeds(),
        SignedBoolVecPairGeneratorVar1,
    ))
}

// -- PrimitiveUnsigned --

pub fn exhaustive_unsigned_gen<T: PrimitiveUnsigned>() -> It<T> {
    Box::new(exhaustive_unsigneds())
}

pub fn exhaustive_unsigned_gen_var_1() -> It<u32> {
    Box::new(primitive_int_increasing_range(0, NUMBER_OF_CHARS))
}

pub fn exhaustive_unsigned_gen_var_2<T: PrimitiveInt>() -> It<u64> {
    Box::new(primitive_int_increasing_inclusive_range(1, T::WIDTH))
}

pub fn exhaustive_unsigned_gen_var_4<
    T: PrimitiveUnsigned,
    U: PrimitiveUnsigned + SaturatingFrom<T>,
>() -> It<U> {
    Box::new(primitive_int_increasing_inclusive_range(
        U::TWO,
        U::saturating_from(T::MAX),
    ))
}

pub fn exhaustive_unsigned_gen_var_5<T: PrimitiveInt>() -> It<u64> {
    Box::new(primitive_int_increasing_inclusive_range(0, T::WIDTH))
}

pub fn exhaustive_unsigned_gen_var_6() -> It<u8> {
    Box::new(
        lex_union3s(
            primitive_int_increasing_inclusive_range(b'0', b'9'),
            primitive_int_increasing_inclusive_range(b'a', b'z'),
            primitive_int_increasing_inclusive_range(b'A', b'Z'),
        )
        .map(Union3::unwrap),
    )
}

pub fn exhaustive_unsigned_gen_var_7<T: PrimitiveUnsigned>() -> It<T> {
    Box::new(primitive_int_increasing_inclusive_range(
        T::power_of_2(T::WIDTH - 1),
        T::MAX,
    ))
}

pub fn exhaustive_unsigned_gen_var_8<T: PrimitiveFloat>() -> It<u64> {
    Box::new(primitive_int_increasing_inclusive_range(
        0,
        T::LARGEST_ORDERED_REPRESENTATION,
    ))
}

pub fn exhaustive_unsigned_gen_var_9<T: PrimitiveUnsigned>() -> It<T> {
    Box::new(primitive_int_increasing_inclusive_range(
        T::ZERO,
        T::power_of_2(T::WIDTH - 1),
    ))
}

pub fn exhaustive_unsigned_gen_var_10<T: PrimitiveInt>() -> It<u64> {
    Box::new(primitive_int_increasing_range(0, T::WIDTH))
}

pub fn exhaustive_unsigned_gen_var_11<T: PrimitiveInt>() -> It<u64> {
    Box::new(primitive_int_increasing_inclusive_range(0, T::WIDTH - 2))
}

pub fn exhaustive_unsigned_gen_var_12<
    T: PrimitiveUnsigned,
    U: ConvertibleFrom<T> + PrimitiveFloat,
>() -> It<T> {
    Box::new(exhaustive_unsigneds().filter(|&x| U::convertible_from(x)))
}

pub fn exhaustive_unsigned_gen_var_13<
    T: PrimitiveUnsigned,
    U: ConvertibleFrom<T> + PrimitiveFloat,
>() -> It<T> {
    Box::new(
        primitive_int_increasing_inclusive_range(
            T::saturating_from(U::SMALLEST_UNREPRESENTABLE_UINT),
            T::MAX,
        )
        .filter(|&x| !U::convertible_from(x)),
    )
}

pub fn exhaustive_unsigned_gen_var_14<
    T: PrimitiveUnsigned,
    U: ConvertibleFrom<T> + PrimitiveFloat,
>() -> It<T> {
    Box::new(
        iter_windows(
            2,
            primitive_int_increasing_inclusive_range(
                T::exact_from(U::SMALLEST_UNREPRESENTABLE_UINT),
                T::MAX,
            )
            .filter(|&x| U::convertible_from(x)),
        )
        .filter_map(|xs| {
            let mut xs = xs.into_iter();
            let a = xs.next().unwrap();
            let diff = xs.next().unwrap() - a;
            if diff.even() {
                // This happens almost always
                Some(a + (diff >> 1))
            } else {
                None
            }
        }),
    )
}

pub fn exhaustive_unsigned_gen_var_15<T: PrimitiveUnsigned>() -> It<T> {
    Box::new(primitive_int_increasing_inclusive_range(
        T::ZERO,
        T::MAX.floor_sqrt(),
    ))
}

pub fn exhaustive_unsigned_gen_var_22<T: PrimitiveUnsigned>() -> It<T> {
    Box::new(
        primitive_int_increasing_inclusive_range(T::ZERO, T::low_mask(T::WIDTH - 1))
            .map(|u| (u << 1) | T::ONE),
    )
}

pub fn exhaustive_unsigned_gen_var_23<T: PrimitiveUnsigned>() -> It<u64> {
    let limit = smallest_invalid_value(T::checked_factorial);
    Box::new(primitive_int_increasing_range(0, limit))
}

pub fn exhaustive_unsigned_gen_var_24<T: PrimitiveUnsigned>() -> It<u64> {
    let limit = smallest_invalid_value(T::checked_double_factorial);
    Box::new(primitive_int_increasing_range(0, limit))
}

pub fn exhaustive_unsigned_gen_var_25<T: PrimitiveUnsigned>() -> It<u64> {
    let limit = smallest_invalid_value(T::checked_subfactorial);
    Box::new(primitive_int_increasing_range(0, limit))
}

pub fn exhaustive_unsigned_gen_var_26<T: PrimitiveUnsigned>() -> It<u64> {
    let limit = smallest_invalid_value(T::checked_primorial);
    Box::new(primitive_int_increasing_range(0, limit))
}

pub fn exhaustive_unsigned_gen_var_27<T: PrimitiveUnsigned>() -> It<u64> {
    let limit = smallest_invalid_value(T::checked_product_of_first_n_primes);
    Box::new(primitive_int_increasing_range(0, limit))
}

pub fn exhaustive_unsigned_gen_var_28<T: PrimitiveUnsigned>() -> It<T> {
    Box::new(T::primes())
}

pub fn exhaustive_unsigned_gen_var_29<T: PrimitiveFloat>() -> It<u64> {
    Box::new(primitive_int_increasing_inclusive_range(
        0,
        u64::exact_from(T::MAX_EXPONENT),
    ))
}

pub fn exhaustive_unsigned_gen_var_30<T: PrimitiveUnsigned>() -> It<u64> {
    let limit = smallest_invalid_value(T::checked_fibonacci);
    Box::new(primitive_int_increasing_range(0, limit))
}

pub fn exhaustive_unsigned_gen_var_31<T: PrimitiveUnsigned>() -> It<u64> {
    let limit = smallest_invalid_value(T::checked_lucas_number);
    Box::new(primitive_int_increasing_range(0, limit))
}

pub fn exhaustive_unsigned_gen_var_32<T: PrimitiveUnsigned>() -> It<u64> {
    let limit = smallest_invalid_value(T::checked_lucas_number);
    Box::new(primitive_int_increasing_range(1, limit))
}

// All `u64`s whose Bell number is representable as a `T`.
pub fn exhaustive_unsigned_gen_var_33<T: PrimitiveUnsigned>() -> It<u64> {
    let limit = smallest_invalid_value(T::checked_bell_number);
    Box::new(primitive_int_increasing_range(0, limit))
}

// -- (PrimitiveUnsigned, PrimitiveInt) --

pub fn exhaustive_unsigned_primitive_int_gen_var_1<T: PrimitiveUnsigned, U: PrimitiveInt>()
-> It<(T, U)> {
    Box::new(exhaustive_pairs(
        exhaustive_unsigneds(),
        exhaustive_positive_primitive_ints(),
    ))
}

pub fn exhaustive_unsigned_primitive_int_pair_gen_var_2<
    T: PrimitiveUnsigned,
    U: ExactFrom<u8> + PrimitiveInt,
>() -> It<(T, U)> {
    Box::new(lex_pairs(
        exhaustive_unsigneds(),
        primitive_int_increasing_inclusive_range(U::TWO, U::exact_from(36u8)),
    ))
}

pub fn exhaustive_unsigned_primitive_int_gen_var_3<T: PrimitiveUnsigned, U: PrimitiveInt>()
-> It<(T, U)> {
    Box::new(exhaustive_pairs_big_tiny(
        exhaustive_unsigneds(),
        exhaustive_positive_primitive_ints(),
    ))
}

// -- (PrimitiveUnsigned, PrimitiveInt, PrimitiveUnsigned) --

pub fn exhaustive_unsigned_primitive_int_unsigned_triple_gen_var_3<
    T: PrimitiveUnsigned,
    U: PrimitiveInt,
    V: PrimitiveUnsigned,
>() -> It<(T, u64, V)> {
    Box::new(exhaustive_triples(
        exhaustive_unsigneds(),
        primitive_int_increasing_inclusive_range(1, U::WIDTH),
        exhaustive_unsigneds(),
    ))
}

pub fn exhaustive_unsigned_gen_var_36() -> It<u128> {
    Box::new(
        primitive_int_increasing_inclusive_range(u128::power_of_2(64), u128::MAX)
            .filter(|x: &u128| x.odd()),
    )
}

pub fn exhaustive_unsigned_gen_var_35() -> It<u128> {
    Box::new(
        primitive_int_increasing_inclusive_range(1 << 64, u128::MAX)
            .filter(u128::is_probable_prime),
    )
}

// -- (PrimitiveUnsigned, PrimitiveSigned) --

pub fn exhaustive_unsigned_signed_pair_gen<T: PrimitiveUnsigned, U: PrimitiveSigned>() -> It<(T, U)>
{
    Box::new(exhaustive_pairs(
        exhaustive_unsigneds(),
        exhaustive_signeds(),
    ))
}

pub fn exhaustive_unsigned_signed_pair_gen_var_1<T: PrimitiveUnsigned, U: PrimitiveSigned>()
-> It<(T, U)> {
    Box::new(exhaustive_pairs_big_tiny(
        exhaustive_unsigneds(),
        exhaustive_signeds(),
    ))
}

struct IntegerMantissaAndExponentGenerator<T: PrimitiveFloat> {
    phantom: PhantomData<*const T>,
}

impl<T: PrimitiveFloat> ExhaustiveDependentPairsYsGenerator<(u64, i64), (u64, i64), It<(u64, i64)>>
    for IntegerMantissaAndExponentGenerator<T>
{
    #[inline]
    fn get_ys(&self, p: &(u64, i64)) -> It<(u64, i64)> {
        let &(mantissa, exponent) = p;
        Box::new(exhaustive_natural_signeds().filter_map(move |i| {
            Some((
                mantissa.arithmetic_checked_shl(i)?,
                exponent.checked_sub(i)?,
            ))
        }))
    }
}

pub fn exhaustive_unsigned_signed_pair_gen_var_2<T: PrimitiveFloat>() -> It<(u64, i64)> {
    Box::new(
        exhaustive_dependent_pairs(
            bit_distributor_sequence(
                BitDistributorOutputType::normal(1),
                BitDistributorOutputType::tiny(),
            ),
            exhaustive_positive_finite_primitive_floats().map(T::integer_mantissa_and_exponent),
            IntegerMantissaAndExponentGenerator::<T> {
                phantom: PhantomData,
            },
        )
        .map(|p| p.1),
    )
}

// -- (PrimitiveUnsigned, PrimitiveSigned, PrimitiveUnsigned) --

struct ModPowerOf2PairWithExtraSignedGenerator<T: PrimitiveUnsigned, U: PrimitiveSigned> {
    phantom: PhantomData<(T, U)>,
}

type LongType<T, U> = ExhaustivePairs<T, PrimitiveIntIncreasingRange<T>, U, ExhaustiveSigneds<U>>;

impl<T: PrimitiveUnsigned, U: PrimitiveSigned>
    ExhaustiveDependentPairsYsGenerator<
        u64,
        (T, U),
        ExhaustivePairs<T, PrimitiveIntIncreasingRange<T>, U, ExhaustiveSigneds<U>>,
    > for ModPowerOf2PairWithExtraSignedGenerator<T, U>
{
    #[inline]
    fn get_ys(&self, &pow: &u64) -> LongType<T, U> {
        exhaustive_pairs(
            primitive_int_increasing_inclusive_range(T::ZERO, T::low_mask(pow)),
            exhaustive_signeds(),
        )
    }
}

pub fn exhaustive_unsigned_signed_unsigned_triple_gen_var_1<
    T: PrimitiveUnsigned,
    U: PrimitiveSigned,
>() -> It<(T, U, u64)> {
    reshape_2_1_to_3(permute_2_1(Box::new(exhaustive_dependent_pairs(
        ruler_sequence(),
        primitive_int_increasing_inclusive_range(0, T::WIDTH),
        ModPowerOf2PairWithExtraSignedGenerator::<T, U> {
            phantom: PhantomData,
        },
    ))))
}

pub fn exhaustive_unsigned_signed_unsigned_triple_gen_var_2<
    T: PrimitiveUnsigned,
    U: PrimitiveSigned,
>() -> It<(T, U, T)> {
    Box::new(
        exhaustive_triples_xyx(
            exhaustive_unsigneds(),
            exhaustive_signed_inclusive_range(
                if U::WIDTH <= u64::WIDTH {
                    U::MIN
                } else {
                    -U::exact_from(u64::MAX)
                },
                U::saturating_from(u64::MAX),
            ),
        )
        .filter_map(|(x, y, z): (T, U, T)| Some((x, y, x.checked_add(z)?.checked_add(T::ONE)?))),
    )
}

pub fn exhaustive_unsigned_signed_unsigned_triple_gen_var_3<
    T: PrimitiveUnsigned,
    U: PrimitiveSigned,
>() -> It<(T, U, T)> {
    Box::new(
        exhaustive_triples_xyx(exhaustive_unsigneds(), exhaustive_signeds()).filter_map(
            |(x, y, z): (T, U, T)| Some((x, y, x.checked_add(z)?.checked_add(T::ONE)?)),
        ),
    )
}

pub fn exhaustive_unsigned_signed_unsigned_triple_gen_var_4<
    T: PrimitiveUnsigned,
    U: PrimitiveSigned,
    V: PrimitiveUnsigned,
>() -> It<(T, U, V)> {
    reshape_1_2_to_3(Box::new(exhaustive_pairs_big_small(
        exhaustive_unsigneds(),
        exhaustive_pairs(exhaustive_signeds(), exhaustive_positive_primitive_ints()),
    )))
}

// -- (PrimitiveUnsigned, PrimitiveSigned, RoundingMode) --

pub fn exhaustive_unsigned_signed_rounding_mode_triple_gen_var_1<
    T: PrimitiveUnsigned,
    U: PrimitiveSigned,
>() -> It<(T, U, RoundingMode)> {
    reshape_2_1_to_3(Box::new(
        lex_pairs(
            exhaustive_pairs_big_small(exhaustive_unsigneds::<T>(), exhaustive_signeds::<U>()),
            exhaustive_rounding_modes(),
        )
        .filter(|&((x, pow), rm)| {
            rm != Exact || pow <= U::ZERO || x.divisible_by_power_of_2(pow.exact_into())
        }),
    ))
}

pub fn exhaustive_unsigned_signed_rounding_mode_triple_gen_var_2<
    T: PrimitiveUnsigned,
    U: PrimitiveSigned,
>() -> It<(T, U, RoundingMode)> {
    reshape_2_1_to_3(Box::new(
        lex_pairs(
            exhaustive_pairs_big_small(exhaustive_unsigneds::<T>(), exhaustive_signeds::<U>()),
            exhaustive_rounding_modes(),
        )
        .filter(|&((x, pow), rm)| {
            let pow: i64 = pow.exact_into();
            rm != Exact || pow >= 0 || x.divisible_by_power_of_2(pow.unsigned_abs())
        }),
    ))
}

// -- (PrimitiveUnsigned, PrimitiveUnsigned) --

pub fn exhaustive_unsigned_pair_gen<T: PrimitiveUnsigned, U: PrimitiveUnsigned>() -> It<(T, U)> {
    Box::new(exhaustive_pairs(
        exhaustive_unsigneds(),
        exhaustive_unsigneds(),
    ))
}

pub fn exhaustive_unsigned_pair_gen_var_1() -> It<(u32, u32)> {
    Box::new(exhaustive_pairs_from_single(
        primitive_int_increasing_range(0, NUMBER_OF_CHARS),
    ))
}

type T1<T, U> = It<(T, U)>;

pub fn exhaustive_unsigned_pair_gen_var_2<T: PrimitiveUnsigned, U: PrimitiveUnsigned>() -> T1<T, U>
{
    Box::new(exhaustive_pairs_big_tiny(
        exhaustive_unsigneds(),
        exhaustive_unsigneds(),
    ))
}

pub fn exhaustive_unsigned_pair_gen_var_3<T: PrimitiveUnsigned>() -> It<(T, u64)> {
    Box::new(lex_pairs(
        exhaustive_unsigneds(),
        primitive_int_increasing_range(0, T::WIDTH),
    ))
}

pub fn exhaustive_unsigned_pair_gen_var_4<T: PrimitiveUnsigned, U: PrimitiveInt>() -> It<(T, u64)> {
    Box::new(lex_pairs(
        exhaustive_unsigneds(),
        primitive_int_increasing_inclusive_range(1, U::WIDTH),
    ))
}

pub fn exhaustive_unsigned_pair_gen_var_5<
    T: PrimitiveUnsigned,
    U: PrimitiveUnsigned + SaturatingFrom<T>,
>() -> It<(T, U)> {
    Box::new(exhaustive_pairs_big_small(
        exhaustive_unsigneds(),
        primitive_int_increasing_inclusive_range(U::TWO, U::saturating_from(T::MAX)),
    ))
}

// TODO make better
pub fn exhaustive_unsigned_pair_gen_var_6<T: PrimitiveUnsigned>() -> It<(T, T)> {
    Box::new(exhaustive_pairs_from_single(exhaustive_unsigneds()).filter(|(x, y)| x <= y))
}

pub fn exhaustive_unsigned_pair_gen_var_7<
    T: PrimitiveInt + SaturatingFrom<U>,
    U: PrimitiveUnsigned,
    V: PrimitiveUnsigned,
>() -> It<(T, V)> {
    Box::new(exhaustive_pairs_big_tiny(
        primitive_int_increasing_inclusive_range(T::TWO, T::saturating_from(U::MAX)),
        exhaustive_unsigneds(),
    ))
}

struct UnsignedDivisiblePairsGenerator<T: PrimitiveUnsigned> {
    phantom: PhantomData<*const T>,
}

impl<T: PrimitiveUnsigned> ExhaustiveDependentPairsYsGenerator<T, T, It<T>>
    for UnsignedDivisiblePairsGenerator<T>
{
    #[inline]
    fn get_ys(&self, y: &T) -> It<T> {
        let y = *y;
        Box::new(
            exhaustive_unsigneds()
                .map(move |k| y.checked_mul(k))
                .take_while(Option::is_some)
                .map(Option::unwrap),
        )
    }
}

pub fn exhaustive_unsigned_pair_gen_var_8<T: PrimitiveUnsigned>() -> It<(T, T)> {
    permute_2_1(Box::new(exhaustive_dependent_pairs(
        bit_distributor_sequence(
            BitDistributorOutputType::normal(1),
            BitDistributorOutputType::normal(1),
        ),
        exhaustive_positive_primitive_ints(),
        UnsignedDivisiblePairsGenerator {
            phantom: PhantomData,
        },
    )))
}

pub fn exhaustive_unsigned_pair_gen_var_9<T: PrimitiveUnsigned, U: PrimitiveUnsigned>() -> T1<T, U>
{
    Box::new(exhaustive_pairs(
        exhaustive_unsigneds(),
        exhaustive_positive_primitive_ints(),
    ))
}

pub fn exhaustive_unsigned_pair_gen_var_10<T: PrimitiveUnsigned>() -> It<(T, T)> {
    Box::new(
        exhaustive_pairs(
            exhaustive_unsigneds::<T>(),
            exhaustive_positive_primitive_ints::<T>(),
        )
        .filter(|&(x, y)| !x.divisible_by(y)),
    )
}

pub fn exhaustive_unsigned_pair_gen_var_11<T: PrimitiveUnsigned, U: PrimitiveUnsigned>() -> T1<T, U>
{
    Box::new(
        exhaustive_pairs_big_tiny(exhaustive_unsigneds::<T>(), exhaustive_unsigneds::<U>())
            .filter(|&(x, y)| !x.divisible_by_power_of_2(y.exact_into())),
    )
}

struct UnsignedDivisibleByP2PairsGenerator<T: PrimitiveUnsigned> {
    phantom: PhantomData<*const T>,
}

impl<T: PrimitiveUnsigned> ExhaustiveDependentPairsYsGenerator<u64, T, It<T>>
    for UnsignedDivisibleByP2PairsGenerator<T>
{
    #[inline]
    fn get_ys(&self, pow: &u64) -> It<T> {
        let pow = *pow;
        if pow >= T::WIDTH {
            Box::new(once(T::ZERO))
        } else {
            Box::new(
                primitive_int_increasing_inclusive_range(T::ZERO, T::low_mask(T::WIDTH - pow))
                    .map(move |k| k << pow),
            )
        }
    }
}

pub fn exhaustive_unsigned_pair_gen_var_12<T: PrimitiveUnsigned>() -> It<(T, u64)> {
    permute_2_1(Box::new(exhaustive_dependent_pairs(
        ruler_sequence(),
        exhaustive_unsigneds(),
        UnsignedDivisibleByP2PairsGenerator {
            phantom: PhantomData,
        },
    )))
}

pub fn exhaustive_unsigned_pair_gen_var_13<T: PrimitiveUnsigned>() -> It<(T, T)> {
    Box::new(exhaustive_ordered_unique_pairs(exhaustive_unsigneds()))
}

struct ModPowerOf2SingleGenerator<T: PrimitiveUnsigned> {
    phantom: PhantomData<*const T>,
}

impl<T: PrimitiveUnsigned>
    ExhaustiveDependentPairsYsGenerator<u64, T, PrimitiveIntIncreasingRange<T>>
    for ModPowerOf2SingleGenerator<T>
{
    #[inline]
    fn get_ys(&self, &pow: &u64) -> PrimitiveIntIncreasingRange<T> {
        primitive_int_increasing_inclusive_range(T::ZERO, T::low_mask(pow))
    }
}

struct ModPowerOf2SingleGenerator2<T: PrimitiveUnsigned> {
    phantom: PhantomData<*const T>,
}

impl<T: PrimitiveUnsigned>
    ExhaustiveDependentPairsYsGenerator<u64, T, PrimitiveIntIncreasingRange<T>>
    for ModPowerOf2SingleGenerator2<T>
{
    #[inline]
    fn get_ys(&self, &pow: &u64) -> PrimitiveIntIncreasingRange<T> {
        primitive_int_increasing_inclusive_range(T::ONE, T::low_mask(pow))
    }
}

pub fn exhaustive_unsigned_pair_gen_var_14<T: PrimitiveUnsigned>() -> It<(T, u64)> {
    permute_2_1(Box::new(exhaustive_dependent_pairs(
        ruler_sequence(),
        primitive_int_increasing_inclusive_range(0, T::WIDTH),
        ModPowerOf2SingleGenerator {
            phantom: PhantomData,
        },
    )))
}

pub fn exhaustive_unsigned_pair_gen_var_15<T: PrimitiveUnsigned>() -> It<(T, u64)> {
    Box::new(
        exhaustive_unsigneds()
            .map(|x| (T::ZERO, x))
            .interleave(exhaustive_pairs_big_tiny(
                exhaustive_positive_primitive_ints(),
                primitive_int_increasing_range(0, T::WIDTH),
            )),
    )
}

pub fn exhaustive_unsigned_pair_gen_var_16<T: PrimitiveFloat>() -> It<(u64, u64)> {
    Box::new(exhaustive_pairs_from_single(
        primitive_int_increasing_inclusive_range(0, T::LARGEST_ORDERED_REPRESENTATION),
    ))
}

pub fn exhaustive_unsigned_pair_gen_var_17<T: PrimitiveUnsigned, U: PrimitiveInt>() -> It<(T, u64)>
{
    Box::new(lex_pairs(
        exhaustive_unsigneds(),
        primitive_int_increasing_inclusive_range(0, U::WIDTH),
    ))
}

pub fn exhaustive_unsigned_pair_gen_var_18<T: PrimitiveUnsigned, U: PrimitiveUnsigned>()
-> It<(T, U)> {
    Box::new(exhaustive_pairs(
        primitive_int_increasing_inclusive_range(T::ZERO, T::saturating_from(u64::MAX)),
        exhaustive_positive_primitive_ints(),
    ))
}

pub fn exhaustive_unsigned_pair_gen_var_19<T: PrimitiveFloat>() -> It<(u64, u64)> {
    Box::new(exhaustive_pairs(
        primitive_int_increasing_range(0, u64::power_of_2(T::MANTISSA_WIDTH)),
        primitive_int_increasing_range(0, u64::power_of_2(T::EXPONENT_WIDTH)),
    ))
}

pub fn exhaustive_unsigned_pair_gen_var_20<T: PrimitiveUnsigned>() -> It<(T, T)> {
    Box::new(exhaustive_pairs_from_single(exhaustive_unsigneds()))
}

pub fn exhaustive_unsigned_pair_gen_var_21<T: PrimitiveUnsigned>() -> It<(T, u64)> {
    Box::new(
        exhaustive_pairs(exhaustive_unsigneds::<T>(), exhaustive_unsigneds())
            .filter(|&(x, y)| x.checked_pow(y).is_some()),
    )
}

pub fn exhaustive_unsigned_pair_gen_var_22<T: PrimitiveUnsigned>() -> It<(T, u64)> {
    Box::new(exhaustive_unsigned_pair_gen_var_14().map(|(x, p)| (x, T::WIDTH - p)))
}

pub fn exhaustive_unsigned_pair_gen_var_23<T: PrimitiveUnsigned>() -> It<(T, T)> {
    Box::new(
        exhaustive_pairs_from_single(exhaustive_unsigneds::<T>())
            .filter(|&(x, y)| x.checked_lcm(y).is_some()),
    )
}

pub fn exhaustive_unsigned_pair_gen_var_24<T: PrimitiveUnsigned>() -> It<(T, T)> {
    Box::new(exhaustive_pairs(
        primitive_int_increasing_inclusive_range(T::power_of_2(T::WIDTH - 1), T::MAX),
        exhaustive_unsigneds(),
    ))
}

pub fn exhaustive_unsigned_pair_gen_var_25<T: PrimitiveUnsigned>() -> It<(T, T)> {
    Box::new(
        exhaustive_pairs(exhaustive_positive_primitive_ints(), exhaustive_unsigneds())
            .filter(|&(x, y)| x != T::ONE || y != T::ZERO),
    )
}

pub fn exhaustive_unsigned_pair_gen_var_26<T: PrimitiveUnsigned>() -> It<(T, u64)> {
    permute_2_1(Box::new(exhaustive_dependent_pairs(
        ruler_sequence(),
        primitive_int_increasing_inclusive_range(1, T::WIDTH),
        ModPowerOf2SingleGenerator2 {
            phantom: PhantomData,
        },
    )))
}

pub fn exhaustive_unsigned_pair_gen_var_27<T: PrimitiveUnsigned>() -> It<(T, T)> {
    Box::new(exhaustive_pairs(
        exhaustive_unsigneds(),
        primitive_int_increasing_inclusive_range(T::ZERO, T::low_mask(T::WIDTH - 1))
            .map(|u| (u << 1) | T::ONE),
    ))
}

pub fn exhaustive_unsigned_pair_gen_var_28<T: PrimitiveUnsigned>() -> It<(T, T)> {
    Box::new(
        exhaustive_pairs_from_single(
            primitive_int_increasing_inclusive_range(T::ZERO, T::low_mask(T::WIDTH - 1))
                .map(|u| (u << 1) | T::ONE),
        )
        .filter(|&(a, b): &(T, T)| a.coprime_with(b)),
    )
}

pub fn exhaustive_unsigned_pair_gen_var_29<T: PrimitiveUnsigned>() -> It<(T, T)> {
    Box::new(
        exhaustive_pairs_from_single(exhaustive_unsigneds())
            .filter(|&(x, y): &(T, T)| x.coprime_with(y)),
    )
}

struct MultifactorialNGenerator<T: PrimitiveUnsigned> {
    phantom: PhantomData<*const T>,
}

impl<T: PrimitiveUnsigned>
    ExhaustiveDependentPairsYsGenerator<u64, u64, PrimitiveIntIncreasingRange<u64>>
    for MultifactorialNGenerator<T>
{
    #[inline]
    fn get_ys(&self, &m: &u64) -> PrimitiveIntIncreasingRange<u64> {
        let limit = smallest_invalid_value(|n| T::checked_multifactorial(n, m));
        primitive_int_increasing_range(0, limit)
    }
}

pub fn exhaustive_unsigned_pair_gen_var_30<T: PrimitiveUnsigned>() -> It<(u64, u64)> {
    permute_2_1(Box::new(exhaustive_dependent_pairs(
        bit_distributor_sequence(
            BitDistributorOutputType::normal(1),
            BitDistributorOutputType::normal(1),
        ),
        exhaustive_positive_primitive_ints(),
        MultifactorialNGenerator {
            phantom: PhantomData::<*const T>,
        },
    )))
}

pub fn exhaustive_unsigned_pair_gen_var_31<T: PrimitiveUnsigned>() -> It<(T, T)> {
    Box::new(
        exhaustive_pairs_from_single(exhaustive_unsigneds())
            .filter(|&(n, k)| T::checked_binomial_coefficient(n, k).is_some()),
    )
}

pub fn exhaustive_unsigned_pair_gen_var_32<T: PrimitiveUnsigned>() -> It<(T, T)> {
    Box::new(exhaustive_pairs(
        exhaustive_unsigneds(),
        primitive_int_increasing_inclusive_range(T::TWO, T::MAX),
    ))
}

// vars 32 through 36 are in malachite-nz.

// -- (PrimitiveUnsigned, PrimitiveUnsigned, bool) --

pub fn exhaustive_unsigned_unsigned_bool_triple_gen_var_1<T: PrimitiveUnsigned>()
-> It<(T, u64, bool)> {
    Box::new(
        exhaustive_pairs_big_tiny(exhaustive_unsigneds(), exhaustive_unsigneds())
            .map(|(x, y)| (x, y, false))
            .interleave(
                lex_pairs(
                    exhaustive_unsigneds(),
                    primitive_int_increasing_range(0, T::WIDTH),
                )
                .map(|(x, y)| (x, y, true)),
            ),
    )
}

pub fn exhaustive_unsigned_unsigned_bool_triple_gen_var_2<
    T: PrimitiveUnsigned,
    U: PrimitiveUnsigned,
>() -> It<(T, U, bool)> {
    reshape_2_1_to_3(Box::new(lex_pairs(
        exhaustive_pairs(exhaustive_unsigneds(), exhaustive_positive_primitive_ints()),
        exhaustive_bools(),
    )))
}

// -- (PrimitiveUnsigned, PrimitiveUnsigned, PrimitiveUnsigned) --

pub fn exhaustive_unsigned_triple_gen_var_1<T: PrimitiveUnsigned>() -> It<(T, T, T)> {
    Box::new(
        exhaustive_triples_from_single(exhaustive_unsigneds())
            .filter(|&(x, y, z)| add_mul_inputs_valid(x, y, z)),
    )
}

pub fn exhaustive_unsigned_triple_gen_var_2<T: PrimitiveUnsigned>() -> It<(T, T, T)> {
    Box::new(
        exhaustive_triples_from_single(exhaustive_unsigneds())
            .filter(|&(x, y, z)| sub_mul_inputs_valid(x, y, z)),
    )
}

pub fn exhaustive_unsigned_triple_gen_var_3<T: PrimitiveUnsigned, U: PrimitiveUnsigned>()
-> It<(T, T, U)> {
    Box::new(exhaustive_triples_xxy_custom_output(
        exhaustive_unsigneds(),
        exhaustive_unsigneds(),
        BitDistributorOutputType::normal(1),
        BitDistributorOutputType::normal(1),
        BitDistributorOutputType::tiny(),
    ))
}

pub fn exhaustive_unsigned_triple_gen_var_4<T: PrimitiveUnsigned, U: PrimitiveUnsigned>()
-> It<(T, U, U)> {
    Box::new(
        exhaustive_triples_xyy_custom_output(
            exhaustive_unsigneds(),
            exhaustive_unsigneds(),
            BitDistributorOutputType::normal(1),
            BitDistributorOutputType::tiny(),
            BitDistributorOutputType::tiny(),
        )
        .filter_map(|(x, y, z): (T, U, U)| y.checked_add(z).map(|new_z| (x, y, new_z))),
    )
}

pub fn exhaustive_unsigned_triple_gen_var_5<
    T: PrimitiveUnsigned,
    U: ExactFrom<u8> + PrimitiveUnsigned,
    V: PrimitiveUnsigned,
>() -> It<(T, U, V)> {
    permute_1_3_2(reshape_2_1_to_3(Box::new(lex_pairs(
        exhaustive_pairs_big_tiny(exhaustive_unsigneds(), exhaustive_unsigneds()),
        primitive_int_increasing_inclusive_range(U::TWO, U::exact_from(36u8)),
    ))))
}

struct UnsignedModEqTriplesInnerGenerator<T: PrimitiveUnsigned> {
    phantom: PhantomData<*const T>,
}

impl<T: PrimitiveUnsigned> ExhaustiveDependentPairsYsGenerator<(T, T), (T, T), It<(T, T)>>
    for UnsignedModEqTriplesInnerGenerator<T>
{
    #[inline]
    fn get_ys(&self, p: &(T, T)) -> It<(T, T)> {
        let &(m, k) = p;
        if k == T::ZERO {
            Box::new(exhaustive_unsigneds().map(|x| (x, x)))
        } else {
            let d = m.checked_mul(k).unwrap();
            Box::new(
                primitive_int_increasing_inclusive_range(T::ZERO, T::MAX - d)
                    .map(move |n| (n, n + d))
                    .interleave(
                        primitive_int_increasing_inclusive_range(T::ZERO, T::MAX - d)
                            .map(move |n| (n + d, n)),
                    ),
            )
        }
    }
}

struct UnsignedModEqTriplesGenerator<T: PrimitiveUnsigned> {
    phantom: PhantomData<*const T>,
}

impl<T: PrimitiveUnsigned> ExhaustiveDependentPairsYsGenerator<T, (T, T), It<(T, T)>>
    for UnsignedModEqTriplesGenerator<T>
{
    #[inline]
    fn get_ys(&self, m: &T) -> It<(T, T)> {
        let m = *m;
        if m == T::ZERO {
            Box::new(exhaustive_unsigneds().map(|x| (x, x)))
        } else {
            Box::new(
                exhaustive_dependent_pairs(
                    bit_distributor_sequence(
                        BitDistributorOutputType::normal(1),
                        BitDistributorOutputType::normal(1),
                    ),
                    primitive_int_increasing_inclusive_range(T::ZERO, T::MAX / m)
                        .map(move |k| (m, k)),
                    UnsignedModEqTriplesInnerGenerator {
                        phantom: PhantomData,
                    },
                )
                .map(|p| p.1),
            )
        }
    }
}

pub fn exhaustive_unsigned_triple_gen_var_6<T: PrimitiveUnsigned>() -> It<(T, T, T)> {
    reshape_2_1_to_3(permute_2_1(Box::new(exhaustive_dependent_pairs(
        bit_distributor_sequence(
            BitDistributorOutputType::normal(1),
            BitDistributorOutputType::normal(1),
        ),
        exhaustive_unsigneds(),
        UnsignedModEqTriplesGenerator {
            phantom: PhantomData,
        },
    ))))
}

pub fn exhaustive_unsigned_triple_gen_var_7<T: PrimitiveUnsigned>() -> It<(T, T, T)> {
    Box::new(
        exhaustive_triples_from_single(exhaustive_unsigneds::<T>())
            .filter(|&(x, y, m)| !x.eq_mod(y, m)),
    )
}

struct UnsignedModPow2EqTriplesInnerGenerator<T: PrimitiveUnsigned> {
    phantom: PhantomData<*const T>,
}

impl<T: PrimitiveUnsigned> ExhaustiveDependentPairsYsGenerator<(u64, T), (T, T), It<(T, T)>>
    for UnsignedModPow2EqTriplesInnerGenerator<T>
{
    #[inline]
    fn get_ys(&self, p: &(u64, T)) -> It<(T, T)> {
        let &(pow, k) = p;
        if k == T::ZERO {
            Box::new(exhaustive_unsigneds().map(|x| (x, x)))
        } else {
            let d = k << pow;
            Box::new(
                primitive_int_increasing_inclusive_range(T::ZERO, T::MAX - d)
                    .map(move |n| (n, n + d))
                    .interleave(
                        primitive_int_increasing_inclusive_range(T::ZERO, T::MAX - d)
                            .map(move |n| (n + d, n)),
                    ),
            )
        }
    }
}

struct UnsignedModPow2EqTriplesGenerator<T: PrimitiveUnsigned> {
    phantom: PhantomData<*const T>,
}

impl<T: PrimitiveUnsigned> ExhaustiveDependentPairsYsGenerator<u64, (T, T), It<(T, T)>>
    for UnsignedModPow2EqTriplesGenerator<T>
{
    #[inline]
    fn get_ys(&self, pow: &u64) -> It<(T, T)> {
        let pow = *pow;
        if pow >= T::WIDTH {
            Box::new(exhaustive_unsigneds().map(|x| (x, x)))
        } else {
            Box::new(
                exhaustive_dependent_pairs(
                    bit_distributor_sequence(
                        BitDistributorOutputType::normal(1),
                        BitDistributorOutputType::normal(1),
                    ),
                    primitive_int_increasing_inclusive_range(T::ZERO, T::MAX >> pow)
                        .map(move |k| (pow, k)),
                    UnsignedModPow2EqTriplesInnerGenerator {
                        phantom: PhantomData,
                    },
                )
                .map(|p| p.1),
            )
        }
    }
}

pub fn exhaustive_unsigned_triple_gen_var_8<T: PrimitiveUnsigned>() -> It<(T, T, u64)> {
    reshape_2_1_to_3(permute_2_1(Box::new(exhaustive_dependent_pairs(
        ruler_sequence(),
        exhaustive_unsigneds(),
        UnsignedModPow2EqTriplesGenerator {
            phantom: PhantomData,
        },
    ))))
}

pub fn exhaustive_unsigned_triple_gen_var_9<T: PrimitiveUnsigned>() -> It<(T, T, u64)> {
    Box::new(
        exhaustive_triples_xxy_custom_output(
            exhaustive_unsigneds::<T>(),
            exhaustive_unsigneds(),
            BitDistributorOutputType::normal(1),
            BitDistributorOutputType::normal(1),
            BitDistributorOutputType::tiny(),
        )
        .filter(|&(x, y, pow)| !x.eq_mod_power_of_2(y, pow)),
    )
}

struct ModPowerOf2PairGenerator<T: PrimitiveUnsigned> {
    phantom: PhantomData<*const T>,
}

impl<T: PrimitiveUnsigned>
    ExhaustiveDependentPairsYsGenerator<
        u64,
        (T, T),
        ExhaustivePairs1Input<PrimitiveIntIncreasingRange<T>>,
    > for ModPowerOf2PairGenerator<T>
{
    #[inline]
    fn get_ys(&self, &pow: &u64) -> ExhaustivePairs1Input<PrimitiveIntIncreasingRange<T>> {
        exhaustive_pairs_from_single(primitive_int_increasing_inclusive_range(
            T::ZERO,
            T::low_mask(pow),
        ))
    }
}

pub fn exhaustive_unsigned_triple_gen_var_10<T: PrimitiveUnsigned>() -> It<(T, T, u64)> {
    reshape_2_1_to_3(permute_2_1(Box::new(exhaustive_dependent_pairs(
        ruler_sequence(),
        primitive_int_increasing_inclusive_range(0, T::WIDTH),
        ModPowerOf2PairGenerator {
            phantom: PhantomData,
        },
    ))))
}

pub fn exhaustive_unsigned_triple_gen_var_11<T: PrimitiveUnsigned>() -> It<(T, T, T)> {
    Box::new(
        exhaustive_triples_from_single(exhaustive_unsigneds::<T>())
            .filter_map(|(x, y, z)| Some((x, y, max(x, y).checked_add(z)?.checked_add(T::ONE)?))),
    )
}

pub fn exhaustive_unsigned_triple_gen_var_22<T: PrimitiveUnsigned>() -> It<(T, T, T)> {
    Box::new(exhaustive_unsigned_triple_gen_var_11().filter_map(discrete_log_triple))
}

pub fn exhaustive_unsigned_triple_gen_var_23<T: PrimitiveUnsigned>() -> It<(T, T, T)> {
    Box::new(exhaustive_unsigned_triple_gen_var_11().filter_map(discrete_log_triple_prime))
}

pub fn exhaustive_unsigned_triple_gen_var_12<T: PrimitiveUnsigned, U: PrimitiveUnsigned>()
-> It<(T, U, U)> {
    Box::new(exhaustive_triples_xyy_custom_output(
        exhaustive_unsigneds(),
        exhaustive_unsigneds(),
        BitDistributorOutputType::normal(1),
        BitDistributorOutputType::tiny(),
        BitDistributorOutputType::tiny(),
    ))
}

pub fn exhaustive_unsigned_triple_gen_var_13<T: PrimitiveUnsigned, U: PrimitiveUnsigned>()
-> It<(T, U, T)> {
    Box::new(
        exhaustive_triples_xyx_custom_output(
            exhaustive_unsigneds(),
            exhaustive_unsigneds(),
            BitDistributorOutputType::normal(1),
            BitDistributorOutputType::tiny(),
            BitDistributorOutputType::normal(1),
        )
        .filter_map(|(x, y, z): (T, U, T)| Some((x, y, x.checked_add(z)?.checked_add(T::ONE)?))),
    )
}

pub fn exhaustive_unsigned_triple_gen_var_14<T: PrimitiveUnsigned, U: PrimitiveUnsigned>()
-> It<(T, U, T)> {
    Box::new(
        exhaustive_triples_xyx(exhaustive_unsigneds(), exhaustive_unsigneds()).filter_map(
            |(x, y, z): (T, U, T)| Some((x, y, x.checked_add(z)?.checked_add(T::ONE)?)),
        ),
    )
}

struct ModPowerOf2PairWithExtraUnsignedGenerator<T: PrimitiveUnsigned, U: PrimitiveUnsigned> {
    phantom: PhantomData<(T, U)>,
}

impl<T: PrimitiveUnsigned, U: PrimitiveUnsigned>
    ExhaustiveDependentPairsYsGenerator<
        u64,
        (T, U),
        ExhaustivePairs<T, PrimitiveIntIncreasingRange<T>, U, PrimitiveIntIncreasingRange<U>>,
    > for ModPowerOf2PairWithExtraUnsignedGenerator<T, U>
{
    #[inline]
    fn get_ys(
        &self,
        &pow: &u64,
    ) -> ExhaustivePairs<T, PrimitiveIntIncreasingRange<T>, U, PrimitiveIntIncreasingRange<U>> {
        exhaustive_pairs(
            primitive_int_increasing_inclusive_range(T::ZERO, T::low_mask(pow)),
            exhaustive_unsigneds(),
        )
    }
}

pub fn exhaustive_unsigned_triple_gen_var_15<T: PrimitiveUnsigned, U: PrimitiveUnsigned>()
-> It<(T, U, u64)> {
    reshape_2_1_to_3(permute_2_1(Box::new(exhaustive_dependent_pairs(
        ruler_sequence(),
        primitive_int_increasing_inclusive_range(0, T::WIDTH),
        ModPowerOf2PairWithExtraUnsignedGenerator::<T, U> {
            phantom: PhantomData,
        },
    ))))
}

pub fn exhaustive_unsigned_triple_gen_var_16<T: PrimitiveUnsigned, U: PrimitiveUnsigned>()
-> It<(T, U, T)> {
    Box::new(
        exhaustive_triples_xyx(
            exhaustive_unsigneds(),
            primitive_int_increasing_inclusive_range(U::ZERO, U::saturating_from(u64::MAX)),
        )
        .filter_map(|(x, y, z): (T, U, T)| Some((x, y, x.checked_add(z)?.checked_add(T::ONE)?))),
    )
}

pub fn exhaustive_unsigned_triple_gen_var_17<T: PrimitiveUnsigned>() -> It<(T, T, T)> {
    Box::new(exhaustive_triples_from_single(exhaustive_unsigneds()))
}

pub fn exhaustive_unsigned_triple_gen_var_18<T: PrimitiveUnsigned>() -> It<(T, T, T)> {
    Box::new(exhaustive_triples_xyx(
        exhaustive_unsigneds(),
        primitive_int_increasing_inclusive_range(T::ZERO, T::low_mask(T::WIDTH - 1))
            .map(|u| (u << 1) | T::ONE),
    ))
}

pub fn exhaustive_unsigned_triple_gen_var_19<T: PrimitiveUnsigned>() -> It<(T, T, T)> {
    Box::new(exhaustive_triples_xxy(
        exhaustive_unsigneds(),
        primitive_int_increasing_inclusive_range(T::ZERO, T::low_mask(T::WIDTH - 1))
            .map(|u| (u << 1) | T::ONE),
    ))
}

pub fn exhaustive_unsigned_triple_gen_var_20<T: PrimitiveUnsigned>() -> It<(T, T, T)> {
    Box::new(exhaustive_triples_xyy(
        exhaustive_unsigneds(),
        primitive_int_increasing_inclusive_range(T::ZERO, T::low_mask(T::WIDTH - 1))
            .map(|u| (u << 1) | T::ONE),
    ))
}

pub fn exhaustive_unsigned_triple_gen_var_21<T: PrimitiveUnsigned, U: PrimitiveUnsigned>()
-> It<(T, T, U)> {
    Box::new(exhaustive_triples_xxy(
        exhaustive_unsigneds(),
        exhaustive_unsigneds(),
    ))
}

// -- (PrimitiveUnsigned, PrimitiveUnsigned, PrimitiveUnsigned, PrimitiveUnsigned) --

pub fn exhaustive_unsigned_quadruple_gen_var_1<T: PrimitiveUnsigned, U: PrimitiveUnsigned>()
-> It<(T, u64, u64, U)> {
    Box::new(
        exhaustive_quadruples_xyyz_custom_output(
            exhaustive_unsigneds(),
            exhaustive_unsigneds(),
            exhaustive_unsigneds(),
            BitDistributorOutputType::normal(1),
            BitDistributorOutputType::tiny(),
            BitDistributorOutputType::tiny(),
            BitDistributorOutputType::normal(1),
        )
        .filter_map(|(x, y, z, w): (T, u64, u64, U)| {
            y.checked_add(z).and_then(|new_z| {
                if unsigned_assign_bits_valid(y, new_z, w) {
                    Some((x, y, new_z, w))
                } else {
                    None
                }
            })
        }),
    )
}

pub fn exhaustive_unsigned_quadruple_gen_var_2<T: PrimitiveUnsigned, U: PrimitiveUnsigned>()
-> It<(T, T, T, U)> {
    Box::new(exhaustive_quadruples_xxxy_custom_output(
        exhaustive_unsigneds(),
        exhaustive_unsigneds(),
        BitDistributorOutputType::normal(1),
        BitDistributorOutputType::normal(1),
        BitDistributorOutputType::normal(1),
        BitDistributorOutputType::tiny(),
    ))
}

struct ModPowerOf2TripleGenerator<T: PrimitiveUnsigned> {
    phantom: PhantomData<*const T>,
}

impl<T: PrimitiveUnsigned>
    ExhaustiveDependentPairsYsGenerator<
        u64,
        (T, T, T),
        ExhaustiveTriples1Input<PrimitiveIntIncreasingRange<T>>,
    > for ModPowerOf2TripleGenerator<T>
{
    #[inline]
    fn get_ys(&self, &pow: &u64) -> ExhaustiveTriples1Input<PrimitiveIntIncreasingRange<T>> {
        exhaustive_triples_from_single(primitive_int_increasing_inclusive_range(
            T::ZERO,
            T::low_mask(pow),
        ))
    }
}

pub fn exhaustive_unsigned_quadruple_gen_var_3<T: PrimitiveUnsigned>() -> It<(T, T, T, u64)> {
    reshape_3_1_to_4(permute_2_1(Box::new(exhaustive_dependent_pairs(
        ruler_sequence(),
        primitive_int_increasing_inclusive_range(0, T::WIDTH),
        ModPowerOf2TripleGenerator {
            phantom: PhantomData,
        },
    ))))
}

pub fn exhaustive_unsigned_quintuple_gen_var_1<T: PrimitiveUnsigned>() -> It<(T, T, T, u64, u64)> {
    Box::new(
        exhaustive_pairs_big_tiny(
            exhaustive_unsigned_quadruple_gen_var_3::<T>(),
            primitive_int_increasing_inclusive_range(0, T::WIDTH + 1),
        )
        .map(|((x, y, z, pow), bits)| (x, y, z, bits, pow)),
    )
}

pub fn exhaustive_unsigned_quadruple_gen_var_4<T: PrimitiveUnsigned>() -> It<(T, T, T, T)> {
    Box::new(
        exhaustive_quadruples_from_single(exhaustive_unsigneds::<T>()).filter_map(
            |(x, y, z, w)| Some((x, y, z, max!(x, y, z).checked_add(w)?.checked_add(T::ONE)?)),
        ),
    )
}

pub fn exhaustive_unsigned_quintuple_gen_var_2<T: PrimitiveUnsigned>() -> It<(T, T, T, u64, T)> {
    Box::new(
        exhaustive_pairs_big_tiny(
            exhaustive_unsigned_quadruple_gen_var_4::<T>(),
            exhaustive_unsigneds::<u64>(),
        )
        .map(|((x, y, z, m), bits)| (x, y, z, bits, m)),
    )
}

pub fn exhaustive_unsigned_quadruple_gen_var_5<
    T: TryFrom<DT> + PrimitiveUnsigned,
    DT: From<T> + HasHalf<Half = T> + JoinHalves + PrimitiveUnsigned + SplitInHalf,
>() -> It<(T, T, T, T)> {
    Box::new(
        exhaustive_triples_xxy(exhaustive_unsigneds(), exhaustive_positive_primitive_ints()).map(
            |(x_1, x_0, d)| {
                let inv = limbs_invert_limb_naive::<T, DT>(d << LeadingZeros::leading_zeros(d));
                (x_1, x_0, d, inv)
            },
        ),
    )
}

pub fn exhaustive_unsigned_quadruple_gen_var_6<T: PrimitiveUnsigned, U: PrimitiveUnsigned>()
-> It<(T, T, U, T)> {
    Box::new(
        exhaustive_quadruples_xxyx(exhaustive_unsigneds::<T>(), exhaustive_unsigneds::<U>())
            .filter_map(|(x, y, z, w)| {
                Some((x, y, z, max(x, y).checked_add(w)?.checked_add(T::ONE)?))
            }),
    )
}

pub fn exhaustive_unsigned_quadruple_gen_var_7<T: PrimitiveUnsigned, U: PrimitiveUnsigned>()
-> It<(T, U, U, T)> {
    Box::new(
        exhaustive_quadruples_xyyx(exhaustive_unsigneds::<T>(), exhaustive_unsigneds::<U>())
            .filter_map(|(x, y, z, w)| Some((x, y, z, x.checked_add(w)?.checked_add(T::ONE)?))),
    )
}

struct ModPowerOf2TripleWithExtraUnsignedGenerator<T: PrimitiveUnsigned, U: PrimitiveUnsigned> {
    phantom: PhantomData<(T, U)>,
}

impl<T: PrimitiveUnsigned, U: PrimitiveUnsigned>
    ExhaustiveDependentPairsYsGenerator<
        u64,
        (T, T, U),
        ExhaustiveTriplesXXY<T, PrimitiveIntIncreasingRange<T>, U, PrimitiveIntIncreasingRange<U>>,
    > for ModPowerOf2TripleWithExtraUnsignedGenerator<T, U>
{
    #[inline]
    fn get_ys(
        &self,
        &pow: &u64,
    ) -> ExhaustiveTriplesXXY<T, PrimitiveIntIncreasingRange<T>, U, PrimitiveIntIncreasingRange<U>>
    {
        exhaustive_triples_xxy(
            primitive_int_increasing_inclusive_range(T::ZERO, T::low_mask(pow)),
            exhaustive_unsigneds(),
        )
    }
}

pub fn exhaustive_unsigned_quadruple_gen_var_8<T: PrimitiveUnsigned, U: PrimitiveUnsigned>()
-> It<(T, T, U, u64)> {
    reshape_3_1_to_4(permute_2_1(Box::new(exhaustive_dependent_pairs(
        ruler_sequence(),
        primitive_int_increasing_inclusive_range(0, T::WIDTH),
        ModPowerOf2TripleWithExtraUnsignedGenerator::<T, U> {
            phantom: PhantomData,
        },
    ))))
}

struct ModPowerOf2QuadrupleWithTwoExtraUnsignedsGenerator<
    T: PrimitiveUnsigned,
    U: PrimitiveUnsigned,
> {
    phantom: PhantomData<(T, U)>,
}

impl<T: PrimitiveUnsigned, U: PrimitiveUnsigned>
    ExhaustiveDependentPairsYsGenerator<
        u64,
        (T, U, U),
        ExhaustiveTriplesXYY<T, PrimitiveIntIncreasingRange<T>, U, PrimitiveIntIncreasingRange<U>>,
    > for ModPowerOf2QuadrupleWithTwoExtraUnsignedsGenerator<T, U>
{
    #[inline]
    fn get_ys(
        &self,
        &pow: &u64,
    ) -> ExhaustiveTriplesXYY<T, PrimitiveIntIncreasingRange<T>, U, PrimitiveIntIncreasingRange<U>>
    {
        exhaustive_triples_xyy(
            primitive_int_increasing_inclusive_range(T::ZERO, T::low_mask(pow)),
            exhaustive_unsigneds(),
        )
    }
}

pub fn exhaustive_unsigned_quadruple_gen_var_9<T: PrimitiveUnsigned, U: PrimitiveUnsigned>()
-> It<(T, U, U, u64)> {
    reshape_3_1_to_4(permute_2_1(Box::new(exhaustive_dependent_pairs(
        ruler_sequence(),
        primitive_int_increasing_inclusive_range(0, T::WIDTH),
        ModPowerOf2QuadrupleWithTwoExtraUnsignedsGenerator::<T, U> {
            phantom: PhantomData,
        },
    ))))
}

pub fn exhaustive_unsigned_quadruple_gen_var_10<T: PrimitiveUnsigned>() -> It<(T, T, T, T)> {
    Box::new(exhaustive_quadruples_from_single(exhaustive_unsigneds()))
}

pub fn exhaustive_unsigned_quadruple_gen_var_11<T: PrimitiveUnsigned>() -> It<(T, T, T, T)> {
    Box::new(
        exhaustive_quadruples_from_single(exhaustive_unsigneds()).filter(|&(n1, n0, d1, d0)| {
            // conditions: D >= 2^W, N >= D, and N / D < 2^W
            d1 != T::ZERO && (n1, n0) >= (d1, d0)
        }),
    )
}

pub fn exhaustive_unsigned_quadruple_gen_var_12<T: PrimitiveUnsigned>() -> It<(T, T, T, T)> {
    Box::new(exhaustive_quadruples_xxxy(
        exhaustive_unsigneds(),
        primitive_int_increasing_inclusive_range(T::ZERO, T::low_mask(T::WIDTH - 1))
            .map(|u| (u << 1) | T::ONE),
    ))
}

pub fn exhaustive_unsigned_quadruple_gen_var_13<T: PrimitiveUnsigned>() -> It<(T, T, T, T)> {
    Box::new(
        exhaustive_quadruples_from_single(exhaustive_unsigneds()).filter_map(
            |(r1, e1, r2, e2): (T, T, T, T)| {
                let m1 = r1.checked_add(e1)?.checked_add(T::ONE)?;
                let m2 = r2.checked_add(e2)?.checked_add(T::ONE)?;
                m1.checked_mul(m2)?;
                Some((r1, m1, r2, m2))
            },
        ),
    )
}

// -- (PrimitiveUnsigned * 6) --

pub fn exhaustive_unsigned_sextuple_gen_var_1<T: PrimitiveUnsigned>() -> It<(T, T, T, T, T, T)> {
    Box::new(exhaustive_sextuples_from_single(exhaustive_unsigneds()))
}

// var 2 is in malachite-nz.

// -- (PrimitiveUnsigned * 8) --

#[allow(clippy::type_complexity)]
pub fn exhaustive_unsigned_octuple_gen_var_1<T: PrimitiveUnsigned>() -> It<(T, T, T, T, T, T, T, T)>
{
    Box::new(exhaustive_octuples_from_single(exhaustive_unsigneds()))
}

// -- (PrimitiveUnsigned * 9) --

#[allow(clippy::type_complexity)]
pub fn exhaustive_unsigned_nonuple_gen_var_1<T: PrimitiveUnsigned>()
-> It<(T, T, T, T, T, T, T, T, T)> {
    Box::new(
        exhaustive_triples_from_single(exhaustive_triples_from_single(exhaustive_unsigneds()))
            .map(|((a, b, c), (d, e, f), (g, h, i))| (a, b, c, d, e, f, g, h, i)),
    )
}

// -- (PrimitiveUnsigned * 12) --

#[allow(clippy::type_complexity)]
pub fn exhaustive_unsigned_duodecuple_gen_var_1<T: PrimitiveUnsigned>()
-> It<(T, T, T, T, T, T, T, T, T, T, T, T)> {
    Box::new(exhaustive_duodecuples_from_single(exhaustive_unsigneds()))
}

// -- (PrimitiveUnsigned, PrimitiveUnsigned, RoundingMode) --

pub fn exhaustive_unsigned_unsigned_rounding_mode_triple_gen_var_1<T: PrimitiveUnsigned>()
-> It<(T, T, RoundingMode)> {
    reshape_2_1_to_3(Box::new(
        lex_pairs(
            exhaustive_pairs(
                exhaustive_unsigneds::<T>(),
                exhaustive_positive_primitive_ints::<T>(),
            ),
            exhaustive_rounding_modes(),
        )
        .filter(|&((x, y), rm)| rm != Exact || x.divisible_by(y)),
    ))
}

pub(crate) fn round_to_multiple_unsigned_filter_map<T: PrimitiveUnsigned>(
    x: T,
    y: T,
    rm: RoundingMode,
) -> Option<(T, T, RoundingMode)> {
    if x == y {
        Some((x, y, rm))
    } else if y == T::ZERO {
        if rm == Floor || rm == Down || rm == Nearest {
            Some((x, y, rm))
        } else {
            None
        }
    } else if rm != Exact {
        x.div_round(y, rm).0.checked_mul(y).map(|_| (x, y, rm))
    } else {
        x.checked_mul(y).map(|product| (product, y, rm))
    }
}

// The rounded magnitude of `mul_shr_round(x, y, bits, rm)` over unsigned `T`, or `None` if the
// result does not fit or `rm` is `Exact` and the shift is inexact. Used to pre-validate generator
// output; mirrors the logic of the implementation.
pub(crate) fn mul_shr_round_rounded_mag<T: PrimitiveUnsigned>(
    x: T,
    y: T,
    bits: u64,
    rm: RoundingMode,
) -> Option<T> {
    if x == T::ZERO || y == T::ZERO {
        return Some(T::ZERO);
    }
    let w = T::WIDTH;
    let (hi, lo) = T::x_mul_y_to_zz(x, y);
    let k = if bits == 0 {
        return if hi == T::ZERO { Some(lo) } else { None };
    } else if bits < w {
        if hi >> bits != T::ZERO {
            return None;
        }
        hi << (w - bits) | lo >> bits
    } else if bits < w << 1 {
        hi >> (bits - w)
    } else {
        T::ZERO
    };
    let i = bits - 1;
    let top = if i < w {
        lo.get_bit(i)
    } else if i < w << 1 {
        hi.get_bit(i - w)
    } else {
        false
    };
    let rest = if i == 0 {
        false
    } else if i < w {
        lo << (w - i) != T::ZERO
    } else if i == w {
        lo != T::ZERO
    } else if i < w << 1 {
        lo != T::ZERO || hi << ((w << 1) - i) != T::ZERO
    } else {
        lo != T::ZERO || hi != T::ZERO
    };
    let round_up = match rm {
        _ if !top && !rest => false,
        Down | Floor => false,
        Up | Ceiling => true,
        Exact => return None,
        Nearest => top && (rest || k.odd()),
    };
    if round_up {
        k.checked_add(T::ONE)
    } else {
        Some(k)
    }
}

// Whether `mul_shr_round(x, y, bits, rm)` over signed `T` neither panics nor requires an inexact
// `Exact` shift.
pub(crate) fn mul_shr_round_valid_signed<
    U: PrimitiveUnsigned,
    T: PrimitiveSigned + UnsignedAbs<Output = U>,
>(
    x: T,
    y: T,
    bits: u64,
    rm: RoundingMode,
) -> bool {
    if x == T::ZERO || y == T::ZERO {
        return true;
    }
    let negative = (x < T::ZERO) != (y < T::ZERO);
    let mrm = if negative { -rm } else { rm };
    if let Some(mag) = mul_shr_round_rounded_mag(x.unsigned_abs(), y.unsigned_abs(), bits, mrm) {
        let lim = U::power_of_2(U::WIDTH - 1);
        mag < lim || (negative && mag == lim)
    } else {
        false
    }
}

pub(crate) fn round_to_multiple_of_power_of_2_filter_map<T: PrimitiveInt>(
    n: T,
    u: u64,
    rm: RoundingMode,
) -> Option<(T, u64, RoundingMode)> {
    if n == T::ZERO || rm != Exact {
        n.shr_round(u, rm)
            .0
            .arithmetic_checked_shl(u)
            .map(|_| (n, u, rm))
    } else {
        n.arithmetic_checked_shl(u).map(|shifted| (shifted, u, rm))
    }
}

pub fn exhaustive_unsigned_unsigned_rounding_mode_triple_gen_var_3<T: PrimitiveUnsigned>()
-> It<(T, T, RoundingMode)> {
    Box::new(
        lex_pairs(
            exhaustive_pairs(
                exhaustive_unsigneds::<T>(),
                exhaustive_positive_primitive_ints::<T>(),
            ),
            exhaustive_rounding_modes(),
        )
        .filter_map(|((x, y), rm)| round_to_multiple_unsigned_filter_map(x, y, rm)),
    )
}

pub fn exhaustive_unsigned_unsigned_rounding_mode_triple_gen_var_4<T: PrimitiveUnsigned>()
-> It<(T, u64, RoundingMode)> {
    Box::new(
        lex_pairs(
            exhaustive_pairs_big_small(exhaustive_unsigneds::<T>(), exhaustive_unsigneds::<u64>()),
            exhaustive_rounding_modes(),
        )
        .filter_map(|((x, pow), rm)| round_to_multiple_of_power_of_2_filter_map(x, pow, rm)),
    )
}

pub fn exhaustive_unsigned_unsigned_rounding_mode_triple_gen_var_5<
    T: PrimitiveUnsigned,
    U: PrimitiveUnsigned,
>() -> It<(T, U, RoundingMode)> {
    reshape_2_1_to_3(Box::new(
        lex_pairs(
            exhaustive_pairs_big_small(exhaustive_unsigneds::<T>(), exhaustive_unsigneds::<U>()),
            exhaustive_rounding_modes(),
        )
        .filter(|&((x, y), rm)| rm != Exact || x.divisible_by_power_of_2(y.exact_into())),
    ))
}

// vars 6 through 7 are in malachite-float.

pub fn exhaustive_unsigned_unsigned_rounding_mode_triple_gen_var_8<
    T: PrimitiveUnsigned,
    U: PrimitiveUnsigned,
>() -> It<(T, U, RoundingMode)> {
    reshape_2_1_to_3(Box::new(lex_pairs(
        exhaustive_pairs(
            exhaustive_unsigneds::<T>(),
            exhaustive_positive_primitive_ints::<U>(),
        ),
        exhaustive_rounding_modes(),
    )))
}

pub fn exhaustive_unsigned_unsigned_rounding_mode_triple_gen_var_9<T: PrimitiveUnsigned>()
-> It<(T, T, RoundingMode)> {
    reshape_2_1_to_3(Box::new(
        lex_pairs(
            exhaustive_pairs_from_single(exhaustive_unsigneds::<T>()),
            exhaustive_rounding_modes(),
        )
        .filter(|&((x, y), rm)| rm != Exact || (x ^ y).even()),
    ))
}

// -- (PrimitiveUnsigned, PrimitiveUnsigned, Vec<bool>) --

struct UnsignedUnsignedBoolVecTripleGeneratorVar1;

impl<T: PrimitiveUnsigned>
    ExhaustiveDependentPairsYsGenerator<
        (T, u64),
        Vec<bool>,
        LexFixedLengthVecsFromSingle<ExhaustiveBools>,
    > for UnsignedUnsignedBoolVecTripleGeneratorVar1
{
    #[inline]
    fn get_ys(&self, &(x, log_base): &(T, u64)) -> LexFixedLengthVecsFromSingle<ExhaustiveBools> {
        lex_vecs_fixed_length_from_single(
            x.significant_bits().div_round(log_base, Ceiling).0,
            exhaustive_bools(),
        )
    }
}

pub fn exhaustive_unsigned_unsigned_bool_vec_triple_gen_var_1<
    T: PrimitiveUnsigned,
    U: PrimitiveInt,
>() -> It<(T, u64, Vec<bool>)> {
    reshape_2_1_to_3(Box::new(exhaustive_dependent_pairs(
        bit_distributor_sequence(
            BitDistributorOutputType::normal(1),
            BitDistributorOutputType::normal(1),
        ),
        lex_pairs(
            exhaustive_unsigneds(),
            primitive_int_increasing_inclusive_range(1, U::WIDTH),
        ),
        UnsignedUnsignedBoolVecTripleGeneratorVar1,
    )))
}

// -- (PrimitiveUnsigned, RoundingMode) --

pub fn exhaustive_unsigned_rounding_mode_pair_gen<T: PrimitiveUnsigned>() -> It<(T, RoundingMode)> {
    Box::new(lex_pairs(
        exhaustive_unsigneds(),
        exhaustive_rounding_modes(),
    ))
}

pub fn exhaustive_unsigned_rounding_mode_pair_gen_var_1<
    T: PrimitiveUnsigned,
    U: ConvertibleFrom<T> + PrimitiveFloat,
>() -> It<(T, RoundingMode)> {
    Box::new(
        lex_pairs(exhaustive_unsigneds(), exhaustive_rounding_modes())
            .filter(move |&(u, rm)| rm != Exact || U::convertible_from(u)),
    )
}

// -- (PrimitiveUnsigned, String) --

pub fn valid_digit_chars(base: u8) -> Vec<char> {
    let mut chars = Vec::new();
    if base <= 10 {
        chars.extend('0'..char::from(base + b'0'));
    } else {
        chars.extend('0'..='9');
        chars.extend('a'..char::from(base - 10 + b'a'));
        chars.extend('A'..char::from(base - 10 + b'A'));
    }
    chars
}

struct DigitStringGenerator;

impl
    ExhaustiveDependentPairsYsGenerator<
        u8,
        String,
        StringsFromCharVecs<ExhaustiveVecs<char, PrimitiveIntIncreasingRange<u64>, IntoIter<char>>>,
    > for DigitStringGenerator
{
    #[inline]
    fn get_ys(
        &self,
        &base: &u8,
    ) -> StringsFromCharVecs<ExhaustiveVecs<char, PrimitiveIntIncreasingRange<u64>, IntoIter<char>>>
    {
        assert!((2..=36).contains(&base));
        strings_from_char_vecs(exhaustive_vecs_min_length(
            1,
            valid_digit_chars(base).into_iter(),
        ))
    }
}

pub fn exhaustive_unsigned_string_pair_gen_var_1() -> It<(u8, String)> {
    Box::new(exhaustive_dependent_pairs(
        bit_distributor_sequence(
            BitDistributorOutputType::normal(1),
            BitDistributorOutputType::normal(1),
        ),
        primitive_int_increasing_inclusive_range(2, 36),
        DigitStringGenerator,
    ))
}

pub fn exhaustive_unsigned_string_pair_gen_var_2() -> It<(u8, String)> {
    Box::new(exhaustive_pairs(
        primitive_int_increasing_inclusive_range(2, 36),
        exhaustive_strings(),
    ))
}

struct TargetedIntegerFromStringBaseInputs {
    neg: bool,
    u: u8,
    s: String,
    uss: It<(u8, String)>,
}

impl Iterator for TargetedIntegerFromStringBaseInputs {
    type Item = (u8, String);

    fn next(&mut self) -> Option<(u8, String)> {
        Some(if self.neg {
            self.neg = false;
            let next = self.uss.next().unwrap();
            self.u = next.0;
            self.s = next.1;
            (self.u, self.s.clone())
        } else {
            self.neg = true;
            let mut s = '-'.to_string();
            s.push_str(&self.s);
            (self.u, s)
        })
    }
}

pub fn exhaustive_unsigned_string_pair_gen_var_3() -> It<(u8, String)> {
    Box::new(TargetedIntegerFromStringBaseInputs {
        neg: true,
        u: 0,
        s: String::new(),
        uss: exhaustive_unsigned_string_pair_gen_var_1(),
    })
}

// -- (PrimitiveUnsigned, ToSciOptions) --

pub fn exhaustive_unsigned_to_sci_options_pair_gen<T: PrimitiveUnsigned>() -> It<(T, ToSciOptions)>
{
    Box::new(exhaustive_pairs(
        exhaustive_unsigneds(),
        exhaustive_to_sci_options(),
    ))
}

pub fn exhaustive_unsigned_to_sci_options_pair_gen_var_1<T: PrimitiveUnsigned>()
-> It<(T, ToSciOptions)> {
    Box::new(
        exhaustive_pairs(exhaustive_unsigneds::<T>(), exhaustive_to_sci_options())
            .filter(|(x, options)| x.fmt_sci_valid(*options)),
    )
}

// -- (PrimitiveUnsigned, Vec<bool>) --

struct UnsignedBoolVecPairGeneratorVar1;

impl<T: PrimitiveUnsigned>
    ExhaustiveDependentPairsYsGenerator<T, Vec<bool>, LexFixedLengthVecsFromSingle<ExhaustiveBools>>
    for UnsignedBoolVecPairGeneratorVar1
{
    #[inline]
    fn get_ys(&self, &x: &T) -> LexFixedLengthVecsFromSingle<ExhaustiveBools> {
        lex_vecs_fixed_length_from_single(x.significant_bits(), exhaustive_bools())
    }
}

pub fn exhaustive_unsigned_bool_vec_pair_gen_var_1<T: PrimitiveUnsigned>() -> It<(T, Vec<bool>)> {
    Box::new(exhaustive_dependent_pairs(
        bit_distributor_sequence(
            BitDistributorOutputType::normal(1),
            BitDistributorOutputType::normal(1),
        ),
        exhaustive_unsigneds(),
        UnsignedBoolVecPairGeneratorVar1,
    ))
}

// -- FoerSequence<PrimitiveUnsigned> --

pub fn exhaustive_unsigned_foer_sequence_gen<T: PrimitiveUnsigned>() -> It<FoerSequence<T>> {
    Box::new(exhaustive_foer_sequences(exhaustive_unsigneds()))
}

// -- (FoerSequence<PrimitiveUnsigned>, PrimitiveUnsigned) --

pub fn exhaustive_unsigned_foer_sequence_unsigned_pair_gen_var_1<
    T: PrimitiveUnsigned,
    U: PrimitiveUnsigned,
>() -> It<(FoerSequence<T>, U)> {
    Box::new(exhaustive_pairs_big_tiny(
        exhaustive_foer_sequences(exhaustive_unsigneds()),
        exhaustive_unsigneds(),
    ))
}

pub fn exhaustive_unsigned_foer_sequence_unsigned_pair_gen_var_2<T: PrimitiveUnsigned>()
-> It<(FoerSequence<T>, usize)> {
    Box::new(
        exhaustive_pairs_big_tiny(
            exhaustive_foer_sequences(exhaustive_unsigneds()),
            exhaustive_unsigneds(),
        )
        .filter(|&(ref xs, i)| {
            if let Some(len) = xs.len() {
                i < len
            } else {
                true
            }
        }),
    )
}

// -- (FoerSequence<PrimitiveUnsigned>, FoerSequence<PrimitiveUnsigned>) --

pub fn exhaustive_unsigned_foer_sequence_pair_gen<T: PrimitiveUnsigned>()
-> It<(FoerSequence<T>, FoerSequence<T>)> {
    Box::new(exhaustive_pairs_from_single(exhaustive_foer_sequences(
        exhaustive_unsigneds(),
    )))
}

// -- FoerSequence<PrimitiveUnsigned> * 3 --

pub fn exhaustive_unsigned_foer_sequence_triple_gen<T: PrimitiveUnsigned>()
-> It<(FoerSequence<T>, FoerSequence<T>, FoerSequence<T>)> {
    Box::new(exhaustive_triples_from_single(exhaustive_foer_sequences(
        exhaustive_unsigneds(),
    )))
}

// -- RoundingMode --

pub fn exhaustive_ordering_gen() -> It<Ordering> {
    Box::new(exhaustive_orderings())
}

pub fn exhaustive_rounding_mode_gen() -> It<RoundingMode> {
    Box::new(exhaustive_rounding_modes())
}

// -- (RoundingMode, RoundingMode) --

pub fn exhaustive_rounding_mode_pair_gen() -> It<(RoundingMode, RoundingMode)> {
    Box::new(lex_pairs_from_single(exhaustive_rounding_modes()))
}

// -- (RoundingMode, RoundingMode, RoundingMode) --

pub fn exhaustive_rounding_mode_triple_gen() -> It<(RoundingMode, RoundingMode, RoundingMode)> {
    Box::new(lex_triples_from_single(exhaustive_rounding_modes()))
}

// -- SciSizeOptions --

pub fn exhaustive_sci_size_options_gen() -> It<SciSizeOptions> {
    Box::new(exhaustive_sci_size_options())
}

// -- String --

pub fn exhaustive_string_gen() -> It<String> {
    Box::new(exhaustive_strings())
}

pub fn exhaustive_string_gen_var_1() -> It<String> {
    Box::new(exhaustive_strings_using_chars(exhaustive_ascii_chars()))
}

pub fn exhaustive_string_gen_var_2() -> It<String> {
    Box::new(exhaustive_strings_using_chars(ROUNDING_MODE_CHARS.chars()))
}

pub fn exhaustive_string_gen_var_3() -> It<String> {
    Box::new(strings_from_char_vecs(exhaustive_vecs_min_length(
        1,
        '0'..='9',
    )))
}

struct TargetedIntegerFromStrStringsVar1 {
    neg: bool,
    s: String,
    ss: It<String>,
}

impl Iterator for TargetedIntegerFromStrStringsVar1 {
    type Item = String;

    fn next(&mut self) -> Option<String> {
        Some(if self.neg {
            self.neg = false;
            self.s = self.ss.next().unwrap();
            self.s.clone()
        } else {
            self.neg = true;
            format!("-{}", self.s)
        })
    }
}

pub fn exhaustive_string_gen_var_4() -> It<String> {
    Box::new(TargetedIntegerFromStrStringsVar1 {
        neg: true,
        s: String::new(),
        ss: exhaustive_string_gen_var_3(),
    })
}

pub fn exhaustive_string_gen_var_5() -> It<String> {
    Box::new(strings_from_char_vecs(exhaustive_vecs_min_length(
        1,
        '0'..='1',
    )))
}

pub fn exhaustive_string_gen_var_6() -> It<String> {
    Box::new(strings_from_char_vecs(exhaustive_vecs_min_length(
        1,
        '0'..='7',
    )))
}

pub fn exhaustive_string_gen_var_7() -> It<String> {
    Box::new(strings_from_char_vecs(exhaustive_vecs_min_length(
        1,
        lex_union3s('0'..='9', 'a'..='f', 'A'..='F').map(Union3::unwrap),
    )))
}

pub fn exhaustive_string_gen_var_8() -> It<String> {
    Box::new(
        strings_from_char_vecs(exhaustive_vecs_min_length(
            1,
            lex_union3s('0'..='9', 'a'..='f', 'A'..='F').map(Union3::unwrap),
        ))
        .map(|s| format!("\"0x{s}\"")),
    )
}

struct TargetedIntegerFromStrStringsVar2 {
    neg: bool,
    s: String,
    ss: It<String>,
}

impl Iterator for TargetedIntegerFromStrStringsVar2 {
    type Item = String;

    fn next(&mut self) -> Option<String> {
        Some(if self.neg {
            self.neg = false;
            self.s = self.ss.next().unwrap();
            format!("\"0x{}\"", self.s)
        } else {
            self.neg = true;
            format!("\"-0x{}\"", self.s)
        })
    }
}

pub fn exhaustive_string_gen_var_9() -> It<String> {
    Box::new(TargetedIntegerFromStrStringsVar2 {
        neg: true,
        s: String::new(),
        ss: exhaustive_string_gen_var_7(),
    })
}

pub fn exhaustive_string_gen_var_10() -> It<String> {
    Box::new(exhaustive_strings_using_chars(
        PRIMITIVE_FLOAT_CHARS.chars(),
    ))
}

// vars 11 through 12 are in malachite-q.

pub fn exhaustive_string_gen_var_13() -> It<String> {
    Box::new(exhaustive_strings_using_chars(
        DECIMAL_SCI_STRING_CHARS.chars(),
    ))
}

pub fn exhaustive_string_gen_var_14() -> It<String> {
    Box::new(exhaustive_strings().filter(|s| !large_exponent(s)))
}

pub fn exhaustive_string_gen_var_15() -> It<String> {
    Box::new(
        exhaustive_strings_using_chars(DECIMAL_SCI_STRING_CHARS.chars())
            .filter(|s| !large_exponent(s)),
    )
}

// All GMP/MPFR-style conversion specification strings, exhaustively covering every flag subset,
// type character (including the `R`-with-rounding-character forms), conversion character, and a
// range of field widths and precisions (including the bare `.`). Every output parses under
// `parse_gmp_conversion_spec`.
pub fn exhaustive_string_gen_var_16() -> It<String> {
    Box::new(
        exhaustive_pairs(
            exhaustive_triples(
                primitive_int_increasing_inclusive_range(0u8, 63),
                primitive_int_increasing_inclusive_range(0usize, GMP_SPEC_TYPE_STRS.len() - 1),
                primitive_int_increasing_inclusive_range(0usize, GMP_SPEC_CONV_CHARS.len() - 1),
            ),
            exhaustive_pairs(
                exhaustive_options(primitive_int_increasing_inclusive_range(0u64, 12)),
                exhaustive_options(primitive_int_increasing_inclusive_range(-1i64, 12)),
            ),
        )
        .map(|((flags, t, c), (width, prec))| gmp_spec_string_from_parts(flags, t, c, width, prec)),
    )
}

// All `(T, String)` where the `String` is a plain C integer conversion specification, covering
// every flag subset, C length modifier, integer conversion character, and a range of field widths
// and precisions.
pub fn exhaustive_unsigned_string_pair_gen_var_4<T: PrimitiveUnsigned>() -> It<(T, String)> {
    Box::new(exhaustive_pairs(
        exhaustive_unsigneds::<T>(),
        exhaustive_pairs(
            exhaustive_triples(
                primitive_int_increasing_inclusive_range(0u8, 63),
                primitive_int_increasing_inclusive_range(0usize, GMP_SPEC_C_TYPE_COUNT - 1),
                primitive_int_increasing_inclusive_range(0usize, GMP_SPEC_INTEGER_CONV_COUNT - 1),
            ),
            exhaustive_pairs(
                exhaustive_options(primitive_int_increasing_inclusive_range(0u64, 12)),
                exhaustive_options(primitive_int_increasing_inclusive_range(-1i64, 12)),
            ),
        )
        .map(|((flags, t, c), (width, prec))| gmp_spec_string_from_parts(flags, t, c, width, prec)),
    ))
}

// The same as `exhaustive_unsigned_string_pair_gen_var_4`, but over signed values.
pub fn exhaustive_signed_string_pair_gen_var_1<T: PrimitiveSigned>() -> It<(T, String)> {
    Box::new(exhaustive_pairs(
        exhaustive_signeds::<T>(),
        exhaustive_pairs(
            exhaustive_triples(
                primitive_int_increasing_inclusive_range(0u8, 63),
                primitive_int_increasing_inclusive_range(0usize, GMP_SPEC_C_TYPE_COUNT - 1),
                primitive_int_increasing_inclusive_range(0usize, GMP_SPEC_INTEGER_CONV_COUNT - 1),
            ),
            exhaustive_pairs(
                exhaustive_options(primitive_int_increasing_inclusive_range(0u64, 12)),
                exhaustive_options(primitive_int_increasing_inclusive_range(-1i64, 12)),
            ),
        )
        .map(|((flags, t, c), (width, prec))| gmp_spec_string_from_parts(flags, t, c, width, prec)),
    ))
}

// -- (String, FromSciStringOptions) --

pub fn exhaustive_string_from_sci_string_options_pair_gen() -> It<(String, FromSciStringOptions)> {
    Box::new(exhaustive_pairs(
        exhaustive_strings(),
        exhaustive_from_sci_string_options(),
    ))
}

struct SciDigitStringGenerator;

impl
    ExhaustiveDependentPairsYsGenerator<
        FromSciStringOptions,
        String,
        StringsFromCharVecs<ExhaustiveVecs<char, PrimitiveIntIncreasingRange<u64>, IntoIter<char>>>,
    > for SciDigitStringGenerator
{
    #[inline]
    fn get_ys(
        &self,
        &options: &FromSciStringOptions,
    ) -> StringsFromCharVecs<ExhaustiveVecs<char, PrimitiveIntIncreasingRange<u64>, IntoIter<char>>>
    {
        let base = options.get_base();
        let mut cs = vec!['+', '-', '.'];
        if base < 15 {
            cs.push('e');
            cs.push('E');
        }
        cs.extend(valid_digit_chars(base));
        assert!((2..=36).contains(&base));
        strings_from_char_vecs(exhaustive_vecs_min_length(1, cs.into_iter()))
    }
}

struct SciDigitStringGenerator2;

impl
    ExhaustiveDependentPairsYsGenerator<
        u8,
        String,
        StringsFromCharVecs<ExhaustiveVecs<char, PrimitiveIntIncreasingRange<u64>, IntoIter<char>>>,
    > for SciDigitStringGenerator2
{
    #[inline]
    fn get_ys(
        &self,
        &base: &u8,
    ) -> StringsFromCharVecs<ExhaustiveVecs<char, PrimitiveIntIncreasingRange<u64>, IntoIter<char>>>
    {
        let mut cs = vec!['+', '-', '.'];
        if base < 15 {
            cs.push('e');
            cs.push('E');
        }
        cs.extend(valid_digit_chars(base));
        assert!((2..=36).contains(&base));
        strings_from_char_vecs(exhaustive_vecs_min_length(1, cs.into_iter()))
    }
}

pub fn exhaustive_string_from_sci_string_options_pair_gen_var_1()
-> It<(String, FromSciStringOptions)> {
    permute_2_1(Box::new(exhaustive_dependent_pairs(
        bit_distributor_sequence(
            BitDistributorOutputType::normal(1),
            BitDistributorOutputType::normal(1),
        ),
        exhaustive_from_sci_string_options(),
        SciDigitStringGenerator,
    )))
}

pub fn exhaustive_string_from_sci_string_options_pair_gen_var_2()
-> It<(String, FromSciStringOptions)> {
    Box::new(exhaustive_pairs(
        exhaustive_strings().filter(|s| !large_exponent(s)),
        exhaustive_from_sci_string_options(),
    ))
}

pub fn exhaustive_string_from_sci_string_options_pair_gen_var_3()
-> It<(String, FromSciStringOptions)> {
    permute_2_1(Box::new(
        exhaustive_dependent_pairs(
            bit_distributor_sequence(
                BitDistributorOutputType::normal(1),
                BitDistributorOutputType::normal(1),
            ),
            exhaustive_from_sci_string_options(),
            SciDigitStringGenerator,
        )
        .filter(|(_, s)| !large_exponent(s)),
    ))
}

// -- (String, PrimitiveUnsigned) --

pub fn exhaustive_string_unsigned_pair_gen_var_1() -> It<(String, u8)> {
    Box::new(exhaustive_pairs(
        exhaustive_strings().filter(|s| !large_exponent(s)),
        primitive_int_increasing_inclusive_range(2, 36),
    ))
}

pub fn exhaustive_string_unsigned_pair_gen_var_2() -> It<(String, u8)> {
    permute_2_1(Box::new(
        exhaustive_dependent_pairs(
            bit_distributor_sequence(
                BitDistributorOutputType::normal(1),
                BitDistributorOutputType::normal(1),
            ),
            primitive_int_increasing_inclusive_range(2, 36),
            SciDigitStringGenerator2,
        )
        .filter(|(_, s)| !large_exponent(s)),
    ))
}

// -- (String, String) --

pub fn exhaustive_string_pair_gen() -> It<(String, String)> {
    Box::new(exhaustive_pairs_from_single(exhaustive_strings()))
}

pub fn exhaustive_string_pair_gen_var_1() -> It<(String, String)> {
    Box::new(exhaustive_pairs_from_single(
        exhaustive_strings_using_chars(exhaustive_ascii_chars()),
    ))
}

// -- ToSciOptions --

pub fn exhaustive_to_sci_options_gen() -> It<ToSciOptions> {
    Box::new(exhaustive_to_sci_options())
}

// -- (ToSciOptions, bool) --

pub fn exhaustive_to_sci_options_bool_pair_gen() -> It<(ToSciOptions, bool)> {
    Box::new(lex_pairs(exhaustive_to_sci_options(), exhaustive_bools()))
}

// -- (ToSciOptions, PrimitiveInt) --

pub fn exhaustive_to_sci_options_primitive_int_pair_gen_var_1<T: PrimitiveInt>()
-> It<(ToSciOptions, T)> {
    Box::new(exhaustive_pairs_big_tiny(
        exhaustive_to_sci_options(),
        exhaustive_positive_primitive_ints(),
    ))
}

// -- (ToSciOptions, PrimitiveSigned) --

pub fn exhaustive_to_sci_options_signed_pair_gen_var_1<T: PrimitiveSigned>() -> It<(TSO, T)> {
    Box::new(exhaustive_pairs_big_tiny(
        exhaustive_to_sci_options(),
        exhaustive_negative_signeds(),
    ))
}

// -- (ToSciOptions, PrimitiveUnsigned) --

pub fn exhaustive_to_sci_options_unsigned_pair_gen_var_1<T: PrimitiveUnsigned>()
-> It<(ToSciOptions, T)> {
    Box::new(exhaustive_pairs(
        exhaustive_to_sci_options(),
        primitive_int_increasing_inclusive_range(T::TWO, T::from(36u8)),
    ))
}

pub fn exhaustive_to_sci_options_unsigned_pair_gen_var_2<T: PrimitiveUnsigned>()
-> It<(ToSciOptions, T)> {
    Box::new(exhaustive_pairs_big_tiny(
        exhaustive_to_sci_options(),
        exhaustive_unsigneds(),
    ))
}

// -- (ToSciOptions, RoundingMode) --

pub fn exhaustive_to_sci_options_rounding_mode_pair_gen() -> It<(ToSciOptions, RoundingMode)> {
    Box::new(exhaustive_pairs(
        exhaustive_to_sci_options(),
        exhaustive_rounding_modes(),
    ))
}

// -- Vec<bool> --

pub fn exhaustive_bool_vec_gen() -> It<Vec<bool>> {
    Box::new(shortlex_vecs(exhaustive_bools()))
}

pub fn exhaustive_bool_vec_gen_var_1<T: PrimitiveUnsigned>() -> It<Vec<bool>> {
    Box::new(
        shortlex_vecs_length_inclusive_range(0, T::WIDTH, exhaustive_bools()).interleave(
            exhaustive_pairs_big_tiny(
                lex_vecs_fixed_length_from_single(T::WIDTH, exhaustive_bools()),
                exhaustive_positive_primitive_ints(),
            )
            .map(|(bs, n)| bs.into_iter().chain(repeat_n(false, n)).collect()),
        ),
    )
}

pub fn exhaustive_bool_vec_gen_var_2<T: PrimitiveSigned>() -> It<Vec<bool>> {
    Box::new(
        shortlex_vecs_length_inclusive_range(0, T::WIDTH - 1, exhaustive_bools()).interleave(
            exhaustive_pairs_big_tiny(
                lex_vecs_fixed_length_from_single(T::WIDTH - 1, exhaustive_bools()),
                exhaustive_nonzero_signeds::<isize>(),
            )
            .map(|(bs, n)| {
                bs.into_iter()
                    .chain(repeat_n(n < 0, n.unsigned_abs()))
                    .collect()
            }),
        ),
    )
}

pub fn exhaustive_bool_vec_gen_var_3<T: PrimitiveUnsigned>() -> It<Vec<bool>> {
    Box::new(
        shortlex_vecs_length_inclusive_range(0, T::WIDTH, exhaustive_bools()).interleave(
            exhaustive_pairs_big_tiny(
                lex_vecs_fixed_length_from_single(T::WIDTH, exhaustive_bools()),
                exhaustive_positive_primitive_ints(),
            )
            .map(|(bs, n)| repeat_n(false, n).chain(bs).collect()),
        ),
    )
}

pub fn exhaustive_bool_vec_gen_var_4<T: PrimitiveSigned>() -> It<Vec<bool>> {
    Box::new(
        shortlex_vecs_length_inclusive_range(0, T::WIDTH - 1, exhaustive_bools()).interleave(
            exhaustive_pairs_big_tiny(
                lex_vecs_fixed_length_from_single(T::WIDTH - 1, exhaustive_bools()),
                exhaustive_nonzero_signeds::<isize>(),
            )
            .map(|(bs, n)| repeat_n(n < 0, n.unsigned_abs()).chain(bs).collect()),
        ),
    )
}

pub fn exhaustive_bool_vec_gen_var_5() -> It<Vec<bool>> {
    Box::new(shortlex_vecs_min_length(1, exhaustive_bools()).filter(|bs| bs.iter().any(|&b| b)))
}

// -- Vec<PrimitiveUnsigned> --

pub fn exhaustive_unsigned_hash_set_gen<T: PrimitiveUnsigned>() -> It<HashSet<T>> {
    Box::new(exhaustive_hash_sets(exhaustive_unsigneds::<T>()))
}

pub fn exhaustive_unsigned_b_tree_set_gen<T: PrimitiveUnsigned>() -> It<BTreeSet<T>> {
    Box::new(exhaustive_b_tree_sets(exhaustive_unsigneds::<T>()))
}

pub fn exhaustive_unsigned_hash_map_gen<T: PrimitiveUnsigned>() -> It<HashMap<T, T>> {
    Box::new(exhaustive_hash_maps(
        exhaustive_unsigneds::<T>(),
        exhaustive_unsigneds::<T>(),
    ))
}

pub fn exhaustive_unsigned_b_tree_map_gen<T: PrimitiveUnsigned>() -> It<BTreeMap<T, T>> {
    Box::new(exhaustive_b_tree_maps(
        exhaustive_unsigneds::<T>(),
        exhaustive_unsigneds::<T>(),
    ))
}

pub fn exhaustive_unsigned_vec_gen<T: PrimitiveUnsigned>() -> It<Vec<T>> {
    Box::new(exhaustive_vecs(exhaustive_unsigneds()))
}

pub fn exhaustive_unsigned_vec_gen_var_1<T: PrimitiveUnsigned>() -> It<Vec<T>> {
    Box::new(
        exhaustive_vecs_min_length(1, exhaustive_unsigneds())
            .filter(|xs| *xs.last().unwrap() != T::ZERO),
    )
}

pub fn exhaustive_unsigned_vec_gen_var_2<T: PrimitiveUnsigned>() -> It<Vec<T>> {
    Box::new(
        exhaustive_vecs_min_length(1, exhaustive_unsigneds()).filter(|xs| !slice_test_zero(xs)),
    )
}

pub fn exhaustive_unsigned_vec_gen_var_3<T: PrimitiveUnsigned>() -> It<Vec<T>> {
    Box::new(exhaustive_vecs(exhaustive_unsigneds()).filter(|xs| xs.last() != Some(&T::ZERO)))
}

pub fn exhaustive_unsigned_vec_gen_var_4<T: PrimitiveUnsigned>() -> It<Vec<T>> {
    Box::new(exhaustive_vecs_min_length(1, exhaustive_unsigneds()))
}

// var 5 is in malachite-nz.

pub fn exhaustive_unsigned_vec_gen_var_6<T: PrimitiveUnsigned>() -> It<Vec<T>> {
    Box::new(exhaustive_vecs_min_length(2, exhaustive_unsigneds()))
}

// --(Vec<PrimitiveUnsigned>, PrimitiveInt) --

pub fn exhaustive_unsigned_vec_primitive_int_pair_gen_var_1<
    T: PrimitiveUnsigned,
    U: PrimitiveInt,
>() -> It<(Vec<T>, U)> {
    Box::new(exhaustive_pairs_big_small(
        exhaustive_vecs_min_length(1, exhaustive_unsigneds())
            .filter(|xs| *xs.last().unwrap() != T::ZERO),
        exhaustive_positive_primitive_ints(),
    ))
}

pub fn exhaustive_unsigned_vec_primitive_int_pair_gen_var_2<
    T: PrimitiveUnsigned,
    U: PrimitiveInt,
>() -> It<(Vec<T>, U)> {
    Box::new(exhaustive_pairs_big_small(
        exhaustive_vecs_min_length(1, exhaustive_unsigneds())
            .filter(|xs| *xs.last().unwrap() != T::ZERO),
        primitive_int_increasing_inclusive_range(U::exact_from(3), U::MAX),
    ))
}

pub fn exhaustive_unsigned_vec_primitive_int_pair_gen_var_3<
    T: PrimitiveUnsigned,
    U: PrimitiveInt,
>() -> It<(Vec<T>, U)> {
    Box::new(exhaustive_pairs(
        exhaustive_vecs_min_length(1, exhaustive_unsigneds()).filter(|xs| !slice_test_zero(xs)),
        exhaustive_positive_primitive_ints(),
    ))
}

pub fn exhaustive_unsigned_vec_primitive_int_pair_gen_var_4<
    T: PrimitiveUnsigned,
    U: PrimitiveInt,
>() -> It<(Vec<T>, U)> {
    Box::new(exhaustive_pairs(
        exhaustive_vecs_min_length(2, exhaustive_unsigneds()),
        exhaustive_positive_primitive_ints(),
    ))
}

pub fn exhaustive_unsigned_vec_primitive_int_pair_gen_var_5<
    T: PrimitiveUnsigned,
    U: PrimitiveInt,
>() -> It<(Vec<T>, U)> {
    Box::new(exhaustive_pairs(
        exhaustive_vecs_min_length(2, exhaustive_unsigneds()).filter(|xs| !slice_test_zero(xs)),
        exhaustive_positive_primitive_ints(),
    ))
}

pub fn exhaustive_unsigned_vec_primitive_int_pair_gen_var_6<
    T: PrimitiveUnsigned,
    U: PrimitiveInt,
>() -> It<(Vec<T>, U)> {
    Box::new(exhaustive_pairs(
        exhaustive_vecs_min_length(2, exhaustive_unsigneds()),
        primitive_int_increasing_inclusive_range(U::power_of_2(U::WIDTH - 1), U::MAX),
    ))
}

pub fn exhaustive_unsigned_vec_primitive_int_pair_gen_var_7<
    T: PrimitiveUnsigned,
    U: PrimitiveInt,
>() -> It<(Vec<T>, U)> {
    Box::new(exhaustive_pairs(
        exhaustive_vecs_min_length(2, exhaustive_unsigneds()),
        primitive_int_increasing_range(U::ONE, U::power_of_2(U::WIDTH - 1)),
    ))
}

pub fn exhaustive_unsigned_vec_primitive_int_pair_gen_var_8<
    T: PrimitiveUnsigned,
    U: PrimitiveInt,
>() -> It<(Vec<T>, U)> {
    Box::new(exhaustive_pairs(
        exhaustive_vecs_min_length(1, exhaustive_unsigneds()),
        primitive_int_increasing_inclusive_range(U::power_of_2(U::WIDTH - 1), U::MAX),
    ))
}

pub fn exhaustive_unsigned_vec_primitive_int_pair_gen_var_9<
    T: PrimitiveUnsigned,
    U: PrimitiveInt,
>() -> It<(Vec<T>, U)> {
    Box::new(exhaustive_pairs(
        exhaustive_vecs_min_length(1, exhaustive_unsigneds()),
        primitive_int_increasing_range(U::ONE, U::power_of_2(U::WIDTH - 1)),
    ))
}

pub fn exhaustive_unsigned_vec_primitive_int_pair_gen_var_10<
    T: PrimitiveUnsigned,
    U: PrimitiveInt,
>() -> It<(Vec<T>, U)> {
    Box::new(exhaustive_pairs(
        exhaustive_vecs_min_length(1, exhaustive_unsigneds()),
        primitive_int_increasing_range(U::ONE, U::power_of_2(U::WIDTH - 2)),
    ))
}

pub fn exhaustive_unsigned_vec_primitive_int_pair_gen_var_11<
    T: PrimitiveUnsigned,
    U: PrimitiveInt,
>() -> It<(Vec<T>, U)> {
    Box::new(exhaustive_pairs_big_small(
        exhaustive_vecs_min_length(1, exhaustive_unsigneds())
            .filter(|xs| *xs.last().unwrap() != T::ZERO),
        primitive_int_increasing_inclusive_range(U::TWO, U::MAX),
    ))
}

// --(Vec<PrimitiveUnsigned>, PrimitiveUnsigned) --

pub fn exhaustive_unsigned_vec_unsigned_pair_gen<T: PrimitiveUnsigned, U: PrimitiveUnsigned>()
-> It<(Vec<T>, U)> {
    Box::new(exhaustive_pairs(
        exhaustive_vecs(exhaustive_unsigneds()),
        exhaustive_unsigneds(),
    ))
}

struct UnsignedVecUnsignedPairGeneratorVar1;

impl<T: PrimitiveUnsigned>
    ExhaustiveDependentPairsYsGenerator<
        (usize, usize),
        Vec<T>,
        ExhaustiveFixedLengthVecs1Input<PrimitiveIntIncreasingRange<T>>,
    > for UnsignedVecUnsignedPairGeneratorVar1
{
    #[inline]
    fn get_ys(
        &self,
        &p: &(usize, usize),
    ) -> ExhaustiveFixedLengthVecs1Input<PrimitiveIntIncreasingRange<T>> {
        exhaustive_vecs_fixed_length_from_single(u64::exact_from(p.1), exhaustive_unsigneds())
    }
}

// TODO generate (usize, usize) pairs better
pub fn exhaustive_unsigned_vec_unsigned_pair_gen_var_1<T: PrimitiveUnsigned>() -> T1<Vec<T>, usize>
{
    Box::new(
        exhaustive_dependent_pairs(
            bit_distributor_sequence(
                BitDistributorOutputType::normal(1),
                BitDistributorOutputType::normal(1),
            ),
            exhaustive_pairs_from_single(exhaustive_unsigneds()).filter(|(x, y)| x <= y),
            UnsignedVecUnsignedPairGeneratorVar1,
        )
        .map(|((x, _), zs)| (zs, x)),
    )
}

struct UnsignedVecUnsignedPairGeneratorVar2<T: PrimitiveUnsigned, U: PrimitiveUnsigned> {
    phantom: PhantomData<(T, U)>,
}

impl<T: PrimitiveUnsigned, U: PrimitiveUnsigned>
    ExhaustiveDependentPairsYsGenerator<u64, Vec<U>, It<Vec<U>>>
    for UnsignedVecUnsignedPairGeneratorVar2<T, U>
{
    #[inline]
    fn get_ys(&self, &log_base: &u64) -> It<Vec<U>> {
        Box::new(
            exhaustive_vecs_length_inclusive_range(
                0,
                T::WIDTH.div_round(log_base, Ceiling).0,
                primitive_int_increasing_inclusive_range(
                    U::ZERO,
                    U::low_mask(min(T::WIDTH, log_base)),
                ),
            )
            .filter(move |xs| digits_valid::<T, U>(log_base, xs)),
        )
    }
}

pub fn exhaustive_unsigned_vec_unsigned_pair_gen_var_2<
    T: PrimitiveUnsigned,
    U: PrimitiveUnsigned,
>() -> It<(Vec<U>, u64)> {
    permute_2_1(Box::new(exhaustive_dependent_pairs(
        ruler_sequence(),
        primitive_int_increasing_inclusive_range(1, U::WIDTH),
        UnsignedVecUnsignedPairGeneratorVar2::<T, U> {
            phantom: PhantomData,
        },
    )))
}

pub fn exhaustive_unsigned_vec_unsigned_pair_gen_var_3<
    T: PrimitiveUnsigned,
    U: PrimitiveUnsigned,
>() -> It<(Vec<U>, u64)> {
    Box::new(
        exhaustive_unsigned_vec_unsigned_pair_gen_var_2::<T, U>()
            .map(|(xs, y)| (xs.into_iter().rev().collect(), y)),
    )
}

// var 4 is in malachite-nz

struct ValidDigitsGenerator<T: PrimitiveUnsigned, U: PrimitiveUnsigned> {
    phantom: PhantomData<(T, U)>,
}

impl<T: PrimitiveUnsigned + WrappingFrom<U>, U: PrimitiveUnsigned>
    ExhaustiveDependentPairsYsGenerator<U, Vec<T>, It<Vec<T>>> for ValidDigitsGenerator<T, U>
{
    #[inline]
    fn get_ys(&self, base: &U) -> It<Vec<T>> {
        Box::new(exhaustive_vecs(primitive_int_increasing_range(
            T::ZERO,
            T::wrapping_from(*base),
        )))
    }
}

pub fn exhaustive_unsigned_vec_unsigned_pair_gen_var_5<
    T: PrimitiveUnsigned + WrappingFrom<U>,
    U: PrimitiveUnsigned + SaturatingFrom<T>,
>() -> It<(Vec<T>, U)> {
    permute_2_1(Box::new(exhaustive_dependent_pairs(
        bit_distributor_sequence(
            BitDistributorOutputType::normal(1),
            BitDistributorOutputType::normal(1),
        ),
        primitive_int_increasing_inclusive_range(U::TWO, U::saturating_from(T::MAX)),
        ValidDigitsGenerator {
            phantom: PhantomData,
        },
    )))
}

pub fn exhaustive_unsigned_vec_unsigned_pair_gen_var_6<T: PrimitiveUnsigned>() -> It<(Vec<T>, u64)>
{
    Box::new(exhaustive_pairs(
        exhaustive_vecs(exhaustive_unsigneds()),
        primitive_int_increasing_inclusive_range(1, T::WIDTH),
    ))
}

struct DigitsDesc<T: PrimitiveUnsigned> {
    max_digits: Vec<T>,
    ds: ShortlexVecs<T, PrimitiveIntIncreasingRange<u64>, PrimitiveIntIncreasingRange<T>>,
}

impl<T: PrimitiveUnsigned> Iterator for DigitsDesc<T> {
    type Item = Vec<T>;

    fn next(&mut self) -> Option<Vec<T>> {
        loop {
            let digits = self.ds.next()?;
            if digits.len() < self.max_digits.len() || digits <= self.max_digits {
                return Some(digits);
            }
        }
    }
}

struct DigitsDescGenerator<T: PrimitiveUnsigned, U: Digits<T> + PrimitiveUnsigned> {
    phantom: PhantomData<(T, U)>,
}

impl<T: PrimitiveUnsigned, U: Digits<T> + PrimitiveUnsigned>
    ExhaustiveDependentPairsYsGenerator<T, Vec<T>, DigitsDesc<T>> for DigitsDescGenerator<T, U>
{
    #[inline]
    fn get_ys(&self, base: &T) -> DigitsDesc<T> {
        let max_digits = U::MAX.to_digits_desc(base);
        DigitsDesc {
            ds: shortlex_vecs_length_inclusive_range(
                0,
                u64::exact_from(max_digits.len()),
                primitive_int_increasing_range(T::ZERO, *base),
            ),
            max_digits,
        }
    }
}

pub fn exhaustive_unsigned_vec_unsigned_pair_gen_var_7<
    T: PrimitiveUnsigned + SaturatingFrom<U>,
    U: Digits<T> + PrimitiveUnsigned,
>() -> It<(Vec<T>, T)> {
    permute_2_1(Box::new(exhaustive_dependent_pairs(
        ruler_sequence(),
        primitive_int_increasing_inclusive_range(T::TWO, T::saturating_from(U::MAX)),
        DigitsDescGenerator::<T, U> {
            phantom: PhantomData,
        },
    )))
}

pub fn exhaustive_unsigned_vec_unsigned_pair_gen_var_8<
    T: PrimitiveUnsigned + SaturatingFrom<U>,
    U: Digits<T> + PrimitiveUnsigned,
>() -> It<(Vec<T>, T)> {
    Box::new(
        exhaustive_unsigned_vec_unsigned_pair_gen_var_7::<T, U>().map(|(mut xs, base)| {
            xs.reverse();
            (xs, base)
        }),
    )
}

pub fn exhaustive_unsigned_vec_unsigned_pair_gen_var_9<T: PrimitiveUnsigned>() -> It<(Vec<T>, T)> {
    Box::new(exhaustive_pairs(
        exhaustive_vecs(exhaustive_unsigneds()),
        primitive_int_increasing_inclusive_range(T::TWO, T::MAX),
    ))
}

struct PowerOf2DigitsGenerator;

impl<T: PrimitiveUnsigned>
    ExhaustiveDependentPairsYsGenerator<
        u64,
        Vec<T>,
        ExhaustiveVecs<T, PrimitiveIntIncreasingRange<u64>, PrimitiveIntIncreasingRange<T>>,
    > for PowerOf2DigitsGenerator
{
    #[inline]
    fn get_ys(
        &self,
        &log_base: &u64,
    ) -> ExhaustiveVecs<T, PrimitiveIntIncreasingRange<u64>, PrimitiveIntIncreasingRange<T>> {
        exhaustive_vecs(primitive_int_increasing_inclusive_range(
            T::ZERO,
            T::low_mask(log_base),
        ))
    }
}

pub fn exhaustive_unsigned_vec_unsigned_pair_gen_var_10<T: PrimitiveUnsigned>() -> It<(Vec<T>, u64)>
{
    permute_2_1(Box::new(exhaustive_dependent_pairs(
        bit_distributor_sequence(
            BitDistributorOutputType::normal(1),
            BitDistributorOutputType::normal(1),
        ),
        primitive_int_increasing_inclusive_range(1, T::WIDTH),
        PowerOf2DigitsGenerator,
    )))
}

pub fn exhaustive_unsigned_vec_unsigned_pair_gen_var_11<T: PrimitiveUnsigned>() -> It<(Vec<T>, u64)>
{
    Box::new(exhaustive_pairs(
        exhaustive_vecs(exhaustive_unsigneds()),
        primitive_int_increasing_inclusive_range(1, T::WIDTH),
    ))
}

pub fn exhaustive_unsigned_vec_unsigned_pair_gen_var_12<
    T: PrimitiveUnsigned,
    U: PrimitiveUnsigned + SaturatingFrom<T>,
>() -> It<(Vec<T>, U)> {
    Box::new(exhaustive_pairs(
        exhaustive_vecs(exhaustive_unsigneds()),
        primitive_int_increasing_inclusive_range(U::TWO, U::saturating_from(T::MAX)),
    ))
}

pub fn exhaustive_unsigned_vec_unsigned_pair_gen_var_13<
    T: PrimitiveUnsigned,
    U: PrimitiveUnsigned,
>() -> It<(Vec<T>, U)> {
    Box::new(exhaustive_pairs(
        exhaustive_vecs_min_length(1, exhaustive_unsigneds()),
        exhaustive_unsigneds(),
    ))
}

pub fn exhaustive_unsigned_vec_unsigned_pair_gen_var_14<
    T: PrimitiveUnsigned,
    U: PrimitiveUnsigned,
>() -> It<(Vec<T>, U)> {
    Box::new(exhaustive_pairs_big_tiny(
        exhaustive_vecs(exhaustive_unsigneds()),
        exhaustive_unsigneds(),
    ))
}

pub fn exhaustive_unsigned_vec_unsigned_pair_gen_var_15<
    T: PrimitiveUnsigned,
    U: PrimitiveUnsigned,
>() -> It<(Vec<T>, U)> {
    Box::new(
        exhaustive_pairs_big_tiny(
            exhaustive_vecs(exhaustive_unsigneds()),
            exhaustive_unsigneds(),
        )
        .filter(|(xs, y)| *y < U::exact_from(xs.len() << T::LOG_WIDTH)),
    )
}

pub fn exhaustive_unsigned_vec_unsigned_pair_gen_var_16<
    T: PrimitiveUnsigned,
    U: PrimitiveUnsigned,
>() -> It<(Vec<T>, U)> {
    Box::new(exhaustive_pairs(
        exhaustive_vecs_min_length(1, exhaustive_unsigneds()).filter(|xs| !slice_test_zero(xs)),
        exhaustive_unsigneds(),
    ))
}

pub fn exhaustive_unsigned_vec_unsigned_pair_gen_var_17<
    T: PrimitiveUnsigned,
    U: PrimitiveUnsigned,
>() -> It<(Vec<T>, U)> {
    Box::new(exhaustive_pairs_big_tiny(
        exhaustive_vecs_min_length(1, exhaustive_unsigneds()).filter(|xs| !slice_test_zero(xs)),
        exhaustive_unsigneds(),
    ))
}

// vars 18 through 20 are in malachite-nz.

pub fn exhaustive_unsigned_vec_unsigned_pair_gen_var_21<T: PrimitiveUnsigned, U: PrimitiveInt>()
-> It<(Vec<T>, u64)> {
    Box::new(exhaustive_pairs(
        exhaustive_vecs(exhaustive_unsigneds()),
        primitive_int_increasing_range(1, U::WIDTH),
    ))
}

pub fn exhaustive_unsigned_vec_unsigned_pair_gen_var_22<T: PrimitiveUnsigned, U: PrimitiveInt>()
-> It<(Vec<T>, u64)> {
    Box::new(exhaustive_pairs(
        exhaustive_vecs_min_length(1, exhaustive_unsigneds()),
        primitive_int_increasing_range(1, U::WIDTH),
    ))
}

pub fn exhaustive_unsigned_vec_unsigned_pair_gen_var_34<T: PrimitiveUnsigned>() -> It<(Vec<T>, T)> {
    Box::new(
        exhaustive_pairs(
            exhaustive_vecs(exhaustive_unsigneds::<T>()),
            exhaustive_positive_primitive_ints::<T>(),
        )
        .filter(|(xs, m)| xs.iter().all(|x| x < m)),
    )
}

// var 35 is in malachite-nz.

// -- (Vec<PrimitiveUnsigned>, PrimitiveUnsigned, PrimitiveUnsigned) --

pub fn exhaustive_unsigned_vec_unsigned_unsigned_triple_gen<T: PrimitiveUnsigned>()
-> It<(Vec<T>, T, T)> {
    Box::new(exhaustive_triples_xyy(
        exhaustive_vecs(exhaustive_unsigneds()),
        exhaustive_unsigneds(),
    ))
}

pub fn exhaustive_unsigned_vec_unsigned_unsigned_triple_gen_var_1<
    T: PrimitiveUnsigned,
    U: PrimitiveUnsigned,
    V: PrimitiveUnsigned,
>() -> It<(Vec<T>, U, V)> {
    Box::new(exhaustive_triples_custom_output(
        exhaustive_vecs(exhaustive_unsigneds()),
        exhaustive_unsigneds(),
        exhaustive_unsigneds(),
        BitDistributorOutputType::normal(1),
        BitDistributorOutputType::tiny(),
        BitDistributorOutputType::normal(1),
    ))
}

struct UnsignedVecUnsignedUnsignedTripleGeneratorVar2;

impl<T: PrimitiveUnsigned>
    ExhaustiveDependentPairsYsGenerator<
        (usize, usize),
        Vec<T>,
        ExhaustiveVecs<T, PrimitiveIntIncreasingRange<u64>, PrimitiveIntIncreasingRange<T>>,
    > for UnsignedVecUnsignedUnsignedTripleGeneratorVar2
{
    #[inline]
    fn get_ys(
        &self,
        &(i, j): &(usize, usize),
    ) -> ExhaustiveVecs<T, PrimitiveIntIncreasingRange<u64>, PrimitiveIntIncreasingRange<T>> {
        exhaustive_vecs_min_length(u64::exact_from(i * j), exhaustive_unsigneds())
    }
}

pub fn exhaustive_unsigned_vec_unsigned_unsigned_triple_gen_var_2<T: PrimitiveUnsigned>()
-> It<(Vec<T>, usize, usize)> {
    reshape_1_2_to_3(permute_2_1(Box::new(exhaustive_dependent_pairs(
        bit_distributor_sequence(
            BitDistributorOutputType::tiny(),
            BitDistributorOutputType::normal(1),
        ),
        exhaustive_pairs_from_single(exhaustive_unsigneds()),
        UnsignedVecUnsignedUnsignedTripleGeneratorVar2,
    ))))
}

pub fn exhaustive_unsigned_vec_unsigned_unsigned_triple_gen_var_3<
    T: PrimitiveUnsigned,
    U: PrimitiveUnsigned,
>() -> It<(Vec<T>, U, U)> {
    Box::new(
        exhaustive_triples_xyy_custom_output(
            exhaustive_vecs(exhaustive_unsigneds()),
            exhaustive_unsigneds(),
            BitDistributorOutputType::normal(1),
            BitDistributorOutputType::tiny(),
            BitDistributorOutputType::tiny(),
        )
        .filter_map(|(xs, y, z): (Vec<T>, U, U)| y.checked_add(z).map(|new_z| (xs, y, new_z))),
    )
}

pub fn exhaustive_unsigned_vec_unsigned_unsigned_triple_gen_var_4<
    T: PrimitiveUnsigned,
    U: PrimitiveUnsigned,
>() -> It<(Vec<T>, U, U)> {
    Box::new(
        exhaustive_triples_xyy_custom_output(
            exhaustive_vecs_min_length(1, exhaustive_unsigneds()).filter(|xs| !slice_test_zero(xs)),
            exhaustive_unsigneds(),
            BitDistributorOutputType::normal(1),
            BitDistributorOutputType::tiny(),
            BitDistributorOutputType::tiny(),
        )
        .filter_map(|(xs, y, z): (Vec<T>, U, U)| y.checked_add(z).map(|new_z| (xs, y, new_z))),
    )
}

pub fn exhaustive_unsigned_vec_unsigned_unsigned_triple_gen_var_5<T: PrimitiveUnsigned>()
-> It<(Vec<T>, T, T)> {
    Box::new(exhaustive_triples_xyy(
        exhaustive_vecs_min_length(2, exhaustive_unsigneds())
            .filter(|xs| *xs.last().unwrap() != T::ZERO),
        exhaustive_positive_primitive_ints(),
    ))
}

// var 6 is in malachite-nz.

pub fn exhaustive_unsigned_vec_unsigned_unsigned_triple_gen_var_7<T: PrimitiveUnsigned>()
-> It<(Vec<T>, T, T)> {
    Box::new(exhaustive_triples(
        exhaustive_vecs_min_length(2, exhaustive_unsigneds())
            .filter(|xs| *xs.last().unwrap() != T::ZERO),
        exhaustive_unsigneds(),
        exhaustive_positive_primitive_ints(),
    ))
}

pub fn exhaustive_unsigned_vec_unsigned_unsigned_triple_gen_var_8<
    T: PrimitiveUnsigned,
    U: PrimitiveUnsigned,
>() -> It<(Vec<T>, T, U)> {
    Box::new(exhaustive_triples_custom_output(
        exhaustive_vecs_min_length(2, exhaustive_unsigneds())
            .filter(|xs| *xs.last().unwrap() != T::ZERO),
        exhaustive_unsigneds(),
        exhaustive_unsigneds(),
        BitDistributorOutputType::normal(1),
        BitDistributorOutputType::normal(1),
        BitDistributorOutputType::tiny(),
    ))
}

// var 9 is in malachite-nz.

pub fn exhaustive_unsigned_vec_unsigned_unsigned_triple_gen_var_10<T: PrimitiveUnsigned>()
-> It<(Vec<T>, T, T)> {
    Box::new(exhaustive_triples(
        exhaustive_vecs_min_length(1, exhaustive_unsigneds()),
        primitive_int_increasing_inclusive_range(T::ZERO, T::low_mask(T::WIDTH - 1))
            .map(|u| (u << 1) | T::ONE),
        exhaustive_unsigneds(),
    ))
}

// vars 11 through 12 are in malachite-nz.

pub fn exhaustive_unsigned_vec_unsigned_unsigned_triple_gen_var_13<
    T: PrimitiveUnsigned,
    U: PrimitiveUnsigned,
>() -> It<(Vec<T>, T, U)> {
    Box::new(exhaustive_triples_custom_output(
        exhaustive_vecs_min_length(1, exhaustive_unsigneds())
            .filter(|xs| *xs.last().unwrap() != T::ZERO),
        exhaustive_unsigneds(),
        exhaustive_unsigneds(),
        BitDistributorOutputType::normal(1),
        BitDistributorOutputType::normal(1),
        BitDistributorOutputType::tiny(),
    ))
}

// var 14 is in malachite-nz.

// -- (Vec<PrimitiveUnsigned>, PrimitiveUnsigned, RoundingMode) --

pub fn exhaustive_unsigned_vec_unsigned_rounding_mode_triple_gen_var_1<
    T: PrimitiveUnsigned,
    U: PrimitiveUnsigned,
>() -> It<(Vec<T>, U, RoundingMode)> {
    Box::new(exhaustive_triples(
        exhaustive_vecs_min_length(2, exhaustive_unsigneds())
            .filter(|xs| *xs.last().unwrap() != T::ZERO),
        exhaustive_unsigneds(),
        exhaustive_rounding_modes(),
    ))
}

pub fn exhaustive_unsigned_vec_unsigned_rounding_mode_triple_gen_var_2<
    T: PrimitiveUnsigned,
    U: PrimitiveUnsigned,
>() -> It<(Vec<T>, U, RoundingMode)> {
    Box::new(exhaustive_triples_custom_output(
        exhaustive_vecs_min_length(1, exhaustive_unsigneds()).filter(|xs| !slice_test_zero(xs)),
        exhaustive_unsigneds(),
        exhaustive_rounding_modes(),
        BitDistributorOutputType::normal(1),
        BitDistributorOutputType::tiny(),
        BitDistributorOutputType::normal(1),
    ))
}

// -- (Vec<PrimitiveUnsigned>, Vec<PrimitiveUnsigned>) --

pub fn exhaustive_unsigned_vec_pair_gen<T: PrimitiveUnsigned>() -> It<(Vec<T>, Vec<T>)> {
    Box::new(exhaustive_pairs_from_single(exhaustive_vecs(
        exhaustive_unsigneds(),
    )))
}

pub struct UnsignedVecPairLenGenerator1;

impl<T: PrimitiveUnsigned>
    ExhaustiveDependentPairsYsGenerator<
        (u64, u64),
        (Vec<T>, Vec<T>),
        ExhaustivePairs<
            Vec<T>,
            ExhaustiveFixedLengthVecs1Input<PrimitiveIntIncreasingRange<T>>,
            Vec<T>,
            ExhaustiveFixedLengthVecs1Input<PrimitiveIntIncreasingRange<T>>,
        >,
    > for UnsignedVecPairLenGenerator1
{
    #[allow(clippy::type_complexity)]
    #[inline]
    fn get_ys(
        &self,
        &(i, j): &(u64, u64),
    ) -> ExhaustivePairs<
        Vec<T>,
        ExhaustiveFixedLengthVecs1Input<PrimitiveIntIncreasingRange<T>>,
        Vec<T>,
        ExhaustiveFixedLengthVecs1Input<PrimitiveIntIncreasingRange<T>>,
    > {
        exhaustive_pairs(
            exhaustive_vecs_fixed_length_from_single(i, exhaustive_unsigneds()),
            exhaustive_vecs_fixed_length_from_single(j, exhaustive_unsigneds()),
        )
    }
}

pub fn exhaustive_unsigned_vec_pair_gen_var_1<T: PrimitiveUnsigned>() -> It<(Vec<T>, Vec<T>)> {
    Box::new(
        exhaustive_dependent_pairs(
            bit_distributor_sequence(
                BitDistributorOutputType::tiny(),
                BitDistributorOutputType::normal(1),
            ),
            // TODO
            exhaustive_pairs_from_single(exhaustive_unsigneds()).filter(|(x, y)| x >= y),
            UnsignedVecPairLenGenerator1,
        )
        .map(|p| p.1),
    )
}

pub fn exhaustive_unsigned_vec_pair_gen_var_2<T: PrimitiveUnsigned>() -> It<(Vec<T>, Vec<T>)> {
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
        .map(|p| p.1),
    )
}

pub fn exhaustive_unsigned_vec_pair_gen_var_3<T: PrimitiveUnsigned>() -> It<(Vec<T>, Vec<T>)> {
    Box::new(exhaustive_pairs_from_single(exhaustive_vecs_min_length(
        1,
        exhaustive_unsigneds(),
    )))
}

pub fn exhaustive_unsigned_vec_pair_gen_var_4<T: PrimitiveUnsigned>() -> It<(Vec<T>, Vec<T>)> {
    Box::new(
        exhaustive_pairs_from_single(exhaustive_vecs_min_length(1, exhaustive_unsigneds())).filter(
            |(xs, es)| {
                !xs.is_empty()
                    && (es.len() > 1 || es.len() == 1 && es[0] > T::ONE)
                    && *es.last().unwrap() != T::ZERO
            },
        ),
    )
}

struct UnsignedVecSqrtRemGenerator;

impl<T: PrimitiveUnsigned>
    ExhaustiveDependentPairsYsGenerator<(u64, u64), (Vec<T>, Vec<T>), It<(Vec<T>, Vec<T>)>>
    for UnsignedVecSqrtRemGenerator
{
    #[allow(clippy::type_complexity)]
    #[inline]
    fn get_ys(&self, &(out_len, len): &(u64, u64)) -> It<(Vec<T>, Vec<T>)> {
        Box::new(
            exhaustive_triples(
                exhaustive_vecs_fixed_length_from_single(out_len, exhaustive_unsigneds()),
                exhaustive_vecs_fixed_length_from_single(len - 1, exhaustive_unsigneds()),
                primitive_int_increasing_inclusive_range(T::power_of_2(T::WIDTH - 2), T::MAX),
            )
            .map(move |(out, mut ns, n_hi)| {
                ns.insert((usize::exact_from(out_len) << 1) - 1, n_hi);
                (out, ns)
            }),
        )
    }
}

pub fn exhaustive_unsigned_vec_pair_gen_var_5<T: PrimitiveUnsigned>() -> It<(Vec<T>, Vec<T>)> {
    Box::new(
        exhaustive_dependent_pairs(
            bit_distributor_sequence(
                BitDistributorOutputType::tiny(),
                BitDistributorOutputType::normal(1),
            ),
            exhaustive_pairs_from_single(exhaustive_unsigneds::<u64>()).filter_map(|(x, y)| {
                let n = x.checked_add(2)?;
                let len: u64 = n.arithmetic_checked_shl(1)?;
                let len = len.checked_add(y)?;
                Some((n, len))
            }),
            UnsignedVecSqrtRemGenerator,
        )
        .map(|p| p.1),
    )
}

struct UnsignedVecSqrtGenerator;

impl<T: PrimitiveUnsigned>
    ExhaustiveDependentPairsYsGenerator<(u64, u64), (Vec<T>, Vec<T>), It<(Vec<T>, Vec<T>)>>
    for UnsignedVecSqrtGenerator
{
    #[allow(clippy::type_complexity)]
    #[inline]
    fn get_ys(&self, &(out_len, len): &(u64, u64)) -> It<(Vec<T>, Vec<T>)> {
        Box::new(
            exhaustive_triples(
                exhaustive_vecs_fixed_length_from_single(out_len, exhaustive_unsigneds()),
                exhaustive_vecs_fixed_length_from_single(len - 1, exhaustive_unsigneds()),
                exhaustive_positive_primitive_ints(),
            )
            .map(move |(out, mut ns, n_hi)| {
                ns.push(n_hi);
                (out, ns)
            }),
        )
    }
}

pub fn exhaustive_unsigned_vec_pair_gen_var_6<T: PrimitiveUnsigned>() -> It<(Vec<T>, Vec<T>)> {
    Box::new(
        exhaustive_dependent_pairs(
            bit_distributor_sequence(
                BitDistributorOutputType::tiny(),
                BitDistributorOutputType::normal(1),
            ),
            exhaustive_pairs_from_single(exhaustive_unsigneds::<u64>()).filter_map(|(x, y)| {
                let in_len = x.checked_add(1)?;
                let mut out_len: u64 = in_len.shr_round(1, Ceiling).0;
                out_len = out_len.checked_add(y)?;
                Some((out_len, in_len))
            }),
            UnsignedVecSqrtGenerator,
        )
        .map(|p| p.1),
    )
}

struct UnsignedVecPairSameLenGenerator;

impl<T: PrimitiveUnsigned>
    ExhaustiveDependentPairsYsGenerator<
        u64,
        (Vec<T>, Vec<T>),
        ExhaustivePairs1Input<ExhaustiveFixedLengthVecs1Input<PrimitiveIntIncreasingRange<T>>>,
    > for UnsignedVecPairSameLenGenerator
{
    #[allow(clippy::type_complexity)]
    #[inline]
    fn get_ys(
        &self,
        &len: &u64,
    ) -> ExhaustivePairs1Input<ExhaustiveFixedLengthVecs1Input<PrimitiveIntIncreasingRange<T>>>
    {
        exhaustive_pairs_from_single(exhaustive_vecs_fixed_length_from_single(
            len,
            exhaustive_unsigneds(),
        ))
    }
}

pub fn exhaustive_unsigned_vec_pair_gen_var_7<T: PrimitiveUnsigned>() -> It<(Vec<T>, Vec<T>)> {
    Box::new(
        exhaustive_dependent_pairs(
            bit_distributor_sequence(
                BitDistributorOutputType::tiny(),
                BitDistributorOutputType::normal(1),
            ),
            exhaustive_unsigneds(),
            UnsignedVecPairSameLenGenerator,
        )
        .map(|p| p.1),
    )
}

pub fn exhaustive_unsigned_vec_pair_gen_var_8<T: PrimitiveUnsigned>() -> It<(Vec<T>, Vec<T>)> {
    Box::new(exhaustive_pairs_from_single(
        exhaustive_vecs(exhaustive_unsigneds()).filter(|xs| xs.last() != Some(&T::ZERO)),
    ))
}

pub fn exhaustive_unsigned_vec_pair_gen_var_9<T: PrimitiveUnsigned>() -> It<(Vec<T>, Vec<T>)> {
    Box::new(exhaustive_pairs_from_single(
        exhaustive_vecs_min_length(1, exhaustive_unsigneds()).filter(|xs| !slice_test_zero(xs)),
    ))
}

pub struct UnsignedVecPairLenGenerator2;

impl<T: PrimitiveUnsigned>
    ExhaustiveDependentPairsYsGenerator<
        (u64, u64),
        (Vec<T>, Vec<T>),
        ExhaustivePairs<Vec<T>, It<Vec<T>>, Vec<T>, It<Vec<T>>>,
    > for UnsignedVecPairLenGenerator2
{
    #[allow(clippy::type_complexity)]
    #[inline]
    fn get_ys(
        &self,
        &(i, j): &(u64, u64),
    ) -> ExhaustivePairs<Vec<T>, It<Vec<T>>, Vec<T>, It<Vec<T>>> {
        exhaustive_pairs(
            Box::new(
                exhaustive_vecs_fixed_length_from_single(i, exhaustive_unsigneds())
                    .filter(|xs| !slice_test_zero(xs)),
            ),
            Box::new(
                exhaustive_vecs_fixed_length_from_single(j, exhaustive_unsigneds())
                    .filter(|xs| !slice_test_zero(xs)),
            ),
        )
    }
}

pub fn exhaustive_unsigned_vec_pair_gen_var_10<T: PrimitiveUnsigned>() -> It<(Vec<T>, Vec<T>)> {
    Box::new(
        exhaustive_dependent_pairs(
            bit_distributor_sequence(
                BitDistributorOutputType::tiny(),
                BitDistributorOutputType::normal(1),
            ),
            // TODO
            exhaustive_pairs_from_single(exhaustive_positive_primitive_ints())
                .filter(|(x, y)| x >= y),
            UnsignedVecPairLenGenerator2,
        )
        .map(|p| p.1),
    )
}

// var 11 is in malachite-nz.

pub fn exhaustive_unsigned_vec_pair_gen_var_12<T: PrimitiveUnsigned>() -> It<(Vec<T>, Vec<T>)> {
    Box::new(
        exhaustive_dependent_pairs(
            ruler_sequence(),
            // TODO
            exhaustive_pairs_from_single(primitive_int_increasing_inclusive_range(2, u64::MAX))
                .filter(|(x, y)| x >= y),
            UnsignedVecPairLenGenerator1,
        )
        .filter_map(|(_, (ns, ds))| {
            if *ds.last().unwrap() == T::ZERO {
                None
            } else {
                Some((ns, ds))
            }
        }),
    )
}

pub fn exhaustive_unsigned_vec_pair_gen_var_13<T: PrimitiveUnsigned>() -> It<(Vec<T>, Vec<T>)> {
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
        .filter_map(
            |(_, (xs, ys)): (_, (Vec<T>, Vec<T>))| if ys[0].odd() { Some((xs, ys)) } else { None },
        ),
    )
}

// vars 14 through 15 are in malachite-nz

pub fn exhaustive_unsigned_vec_pair_gen_var_16<T: PrimitiveUnsigned>() -> It<(Vec<T>, Vec<T>)> {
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
        .filter_map(|(_, (mut xs, mut ys))| {
            let last_x = xs.last_mut().unwrap();
            let last_y = ys.last_mut().unwrap();
            if *last_x == T::MAX || *last_y == T::MAX {
                None
            } else {
                *last_x += T::ONE;
                *last_y += T::ONE;
                Some((xs, ys))
            }
        }),
    )
}

pub fn exhaustive_unsigned_vec_pair_gen_var_17<T: PrimitiveUnsigned>() -> It<(Vec<T>, Vec<T>)> {
    Box::new(
        exhaustive_dependent_pairs(
            bit_distributor_sequence(
                BitDistributorOutputType::tiny(),
                BitDistributorOutputType::normal(1),
            ),
            // TODO
            exhaustive_pairs_from_single(primitive_int_increasing_inclusive_range(2, u64::MAX))
                .filter(|(x, y)| x >= y),
            UnsignedVecPairLenGenerator1,
        )
        .filter_map(|(_, (mut xs, mut ys))| {
            let last_x = xs.last_mut().unwrap();
            let last_y = ys.last_mut().unwrap();
            if *last_x == T::MAX || *last_y == T::MAX {
                None
            } else {
                *last_x += T::ONE;
                *last_y += T::ONE;
                Some((xs, ys))
            }
        }),
    )
}

// var 18 is in malachite-nz.

pub fn exhaustive_unsigned_vec_pair_gen_var_19<T: PrimitiveUnsigned>() -> It<(Vec<T>, Vec<T>)> {
    Box::new(
        exhaustive_triples(
            exhaustive_vecs_min_length(2, exhaustive_unsigneds()),
            primitive_int_increasing_inclusive_range(T::power_of_2(T::WIDTH - 1), T::MAX),
            exhaustive_unsigneds(),
        )
        .map(|(n, d_1, d_0)| (n, vec![d_0, d_1])),
    )
}

pub fn exhaustive_unsigned_vec_pair_gen_var_20<T: PrimitiveUnsigned>() -> It<(Vec<T>, Vec<T>)> {
    Box::new(exhaustive_pairs_from_single(
        exhaustive_vecs_min_length(1, exhaustive_unsigneds::<T>()).filter_map(|mut xs| {
            let last = xs.last_mut().unwrap();
            *last = last.checked_add(T::ONE)?;
            Some(xs)
        }),
    ))
}

pub fn exhaustive_unsigned_vec_pair_gen_var_21<T: PrimitiveUnsigned>() -> It<(Vec<T>, Vec<T>)> {
    Box::new(
        exhaustive_dependent_pairs(
            bit_distributor_sequence(
                BitDistributorOutputType::tiny(),
                BitDistributorOutputType::normal(1),
            ),
            // TODO
            exhaustive_pairs_from_single(primitive_int_increasing_inclusive_range(2, u64::MAX))
                .filter(|(x, y)| x >= y),
            UnsignedVecPairLenGenerator1,
        )
        .map(|p| p.1),
    )
}

// vars 22 through 31 are in malachite-nz.

pub fn exhaustive_unsigned_vec_pair_gen_var_32<T: PrimitiveUnsigned>() -> It<(Vec<T>, Vec<T>)> {
    Box::new(
        exhaustive_dependent_pairs(
            bit_distributor_sequence(
                BitDistributorOutputType::tiny(),
                BitDistributorOutputType::normal(1),
            ),
            // TODO
            exhaustive_pairs_from_single(exhaustive_unsigneds()).filter(|(x, y)| x >= y),
            UnsignedVecPairLenGenerator1,
        )
        .map(|p| p.1),
    )
}

pub fn exhaustive_unsigned_vec_pair_gen_var_33<T: PrimitiveUnsigned>() -> It<(Vec<T>, Vec<T>)> {
    Box::new(
        exhaustive_dependent_pairs(
            bit_distributor_sequence(
                BitDistributorOutputType::tiny(),
                BitDistributorOutputType::normal(1),
            ),
            exhaustive_positive_primitive_ints(),
            UnsignedVecPairSameLenGenerator,
        )
        .filter_map(|(_, (xs, ys)): (_, (Vec<T>, Vec<T>))| {
            if (*xs.last().unwrap() != T::ZERO || *ys.last().unwrap() != T::ZERO) && ys[0].odd() {
                Some((xs, ys))
            } else {
                None
            }
        }),
    )
}

// var 34 is in malachite-nz.

// --(Vec<PrimitiveUnsigned>, Vec<PrimitiveUnsigned>, bool) --

pub fn exhaustive_unsigned_vec_unsigned_vec_bool_triple_gen_var_1<T: PrimitiveUnsigned>()
-> It<(Vec<T>, Vec<T>, bool)> {
    reshape_2_1_to_3(Box::new(lex_pairs(
        exhaustive_unsigned_vec_pair_gen_var_7(),
        exhaustive_bools(),
    )))
}

// --(Vec<PrimitiveUnsigned>, Vec<PrimitiveUnsigned>, PrimitiveUnsigned) --

pub fn exhaustive_unsigned_vec_unsigned_vec_unsigned_triple_gen_var_1<T: PrimitiveUnsigned>()
-> It<(Vec<T>, Vec<T>, T)> {
    reshape_2_1_to_3(Box::new(exhaustive_pairs(
        exhaustive_dependent_pairs(
            bit_distributor_sequence(
                BitDistributorOutputType::tiny(),
                BitDistributorOutputType::normal(1),
            ),
            // TODO
            exhaustive_pairs_from_single(exhaustive_unsigneds()).filter(|(x, y)| x >= y),
            UnsignedVecPairLenGenerator1,
        )
        .map(|p| p.1),
        exhaustive_unsigneds(),
    )))
}

// var 2 and 3 are in malachite-nz

pub fn exhaustive_unsigned_vec_unsigned_vec_unsigned_triple_gen_var_4<T: PrimitiveUnsigned>()
-> It<(Vec<T>, Vec<T>, T)> {
    reshape_2_1_to_3(Box::new(exhaustive_pairs(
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
        exhaustive_unsigneds(),
    )))
}

struct UnsignedVecPairLenGenerator3;

impl<T: PrimitiveUnsigned>
    ExhaustiveDependentPairsYsGenerator<
        (u64, u64),
        (Vec<T>, Vec<T>),
        ExhaustivePairs<
            Vec<T>,
            ExhaustiveFixedLengthVecs1Input<PrimitiveIntIncreasingRange<T>>,
            Vec<T>,
            It<Vec<T>>,
        >,
    > for UnsignedVecPairLenGenerator3
{
    #[allow(clippy::type_complexity)]
    #[inline]
    fn get_ys(
        &self,
        &(i, j): &(u64, u64),
    ) -> ExhaustivePairs<
        Vec<T>,
        ExhaustiveFixedLengthVecs1Input<PrimitiveIntIncreasingRange<T>>,
        Vec<T>,
        It<Vec<T>>,
    > {
        exhaustive_pairs(
            exhaustive_vecs_fixed_length_from_single(i, exhaustive_unsigneds()),
            Box::new(
                exhaustive_vecs_fixed_length_from_single(j, exhaustive_unsigneds())
                    .filter(|xs| !slice_test_zero(xs)),
            ),
        )
    }
}

pub fn exhaustive_unsigned_vec_unsigned_vec_unsigned_triple_gen_var_5<T: PrimitiveUnsigned>()
-> It<(Vec<T>, Vec<T>, T)> {
    reshape_2_1_to_3(Box::new(exhaustive_pairs(
        exhaustive_dependent_pairs(
            bit_distributor_sequence(
                BitDistributorOutputType::tiny(),
                BitDistributorOutputType::normal(1),
            ),
            // TODO
            exhaustive_pairs_from_single(exhaustive_positive_primitive_ints())
                .filter(|(x, y)| x >= y),
            UnsignedVecPairLenGenerator3,
        )
        .map(|p| p.1),
        exhaustive_unsigneds(),
    )))
}

pub fn exhaustive_unsigned_vec_unsigned_vec_unsigned_triple_gen_var_6<
    T: PrimitiveUnsigned,
    U: PrimitiveUnsigned,
>() -> It<(Vec<T>, Vec<T>, U)> {
    Box::new(exhaustive_triples_xxy(
        exhaustive_vecs_min_length(2, exhaustive_unsigneds())
            .filter(|xs| *xs.last().unwrap() != T::ZERO),
        exhaustive_positive_primitive_ints(),
    ))
}

// vars 7 through 8 are in malachite-nz.

pub fn exhaustive_unsigned_vec_unsigned_vec_unsigned_triple_gen_var_9<
    T: PrimitiveUnsigned,
    U: PrimitiveUnsigned,
>() -> It<(Vec<T>, Vec<T>, U)> {
    Box::new(exhaustive_triples_xxy_custom_output(
        exhaustive_vecs_min_length(1, exhaustive_unsigneds())
            .filter(|xs| *xs.last().unwrap() != T::ZERO),
        exhaustive_unsigneds(),
        BitDistributorOutputType::normal(1),
        BitDistributorOutputType::normal(1),
        BitDistributorOutputType::tiny(),
    ))
}

pub fn exhaustive_unsigned_vec_unsigned_vec_unsigned_triple_gen_var_10<
    T: PrimitiveUnsigned,
    U: PrimitiveUnsigned,
>() -> It<(Vec<T>, Vec<T>, U)> {
    Box::new(exhaustive_triples_xxy(
        exhaustive_vecs_min_length(1, exhaustive_unsigneds())
            .filter(|xs| *xs.last().unwrap() != T::ZERO),
        exhaustive_positive_primitive_ints(),
    ))
}

struct UnsignedVecPairLenAndIndexGenerator;

impl<T: PrimitiveUnsigned>
    ExhaustiveDependentPairsYsGenerator<
        (u64, u64, u64),
        (Vec<T>, Vec<T>, usize),
        It<(Vec<T>, Vec<T>, usize)>,
    > for UnsignedVecPairLenAndIndexGenerator
{
    #[inline]
    fn get_ys(&self, &(x, y, i): &(u64, u64, u64)) -> It<(Vec<T>, Vec<T>, usize)> {
        Box::new(
            exhaustive_pairs(
                exhaustive_vecs_fixed_length_from_single(x, exhaustive_unsigneds()),
                exhaustive_vecs_fixed_length_from_single(y, exhaustive_unsigneds()),
            )
            .map(move |(x, y)| (x, y, usize::exact_from(i))),
        )
    }
}

pub fn exhaustive_unsigned_vec_unsigned_vec_unsigned_triple_gen_var_11<T: PrimitiveUnsigned>()
-> It<(Vec<T>, Vec<T>, usize)> {
    Box::new(
        exhaustive_dependent_pairs(
            bit_distributor_sequence(
                BitDistributorOutputType::tiny(),
                BitDistributorOutputType::normal(1),
            ),
            // TODO
            exhaustive_triples_from_single(exhaustive_unsigneds::<u64>()).filter_map(
                |(x, y, i)| {
                    let y = y.checked_add(i)?;
                    let x = x.checked_add(y)?;
                    Some((x, y, i))
                },
            ),
            UnsignedVecPairLenAndIndexGenerator,
        )
        .map(|p| p.1),
    )
}

pub fn exhaustive_unsigned_vec_unsigned_vec_unsigned_triple_gen_var_12<T: PrimitiveUnsigned>()
-> It<(Vec<T>, Vec<T>, T)> {
    reshape_2_1_to_3(Box::new(exhaustive_pairs(
        exhaustive_unsigned_vec_pair_gen_var_7(),
        exhaustive_unsigneds(),
    )))
}

pub fn exhaustive_unsigned_vec_unsigned_vec_unsigned_triple_gen_var_13<T: PrimitiveUnsigned>()
-> It<(Vec<T>, Vec<T>, T)> {
    reshape_2_1_to_3(Box::new(exhaustive_pairs(
        exhaustive_dependent_pairs(
            bit_distributor_sequence(
                BitDistributorOutputType::tiny(),
                BitDistributorOutputType::normal(1),
            ),
            // TODO
            exhaustive_pairs_from_single(primitive_int_increasing_inclusive_range(2, u64::MAX))
                .filter(|(x, y)| x >= y),
            UnsignedVecPairLenGenerator1,
        )
        .map(|p| p.1),
        exhaustive_positive_primitive_ints(),
    )))
}

pub fn exhaustive_unsigned_vec_unsigned_vec_unsigned_triple_gen_var_22<
    T: PrimitiveUnsigned,
    U: PrimitiveInt,
>() -> It<(Vec<T>, Vec<T>, u64)> {
    reshape_2_1_to_3(Box::new(exhaustive_pairs(
        exhaustive_dependent_pairs(
            bit_distributor_sequence(
                BitDistributorOutputType::tiny(),
                BitDistributorOutputType::normal(1),
            ),
            // TODO
            exhaustive_pairs_from_single(exhaustive_unsigneds()).filter(|(x, y)| x >= y),
            UnsignedVecPairLenGenerator1,
        )
        .map(|p| p.1),
        primitive_int_increasing_range(1, U::WIDTH),
    )))
}

pub fn exhaustive_unsigned_vec_unsigned_vec_unsigned_triple_gen_var_23<
    T: PrimitiveUnsigned,
    U: PrimitiveInt,
>() -> It<(Vec<T>, Vec<T>, u64)> {
    reshape_2_1_to_3(Box::new(exhaustive_pairs(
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
        primitive_int_increasing_range(1, U::WIDTH),
    )))
}

pub fn exhaustive_unsigned_vec_unsigned_vec_unsigned_triple_gen_var_24<T: PrimitiveUnsigned>()
-> It<(Vec<T>, Vec<T>, usize)> {
    Box::new(
        exhaustive_dependent_pairs(
            bit_distributor_sequence(
                BitDistributorOutputType::tiny(),
                BitDistributorOutputType::normal(1),
            ),
            // TODO
            exhaustive_pairs_from_single(exhaustive_unsigneds::<u64>()).filter_map(|(x, i)| {
                let x = x.checked_add(i)?;
                Some((x, x, i))
            }),
            UnsignedVecPairLenAndIndexGenerator,
        )
        .map(|p| p.1),
    )
}

// --(Vec<PrimitiveUnsigned>, Vec<PrimitiveUnsigned>, Vec<PrimitiveUnsigned>) --

pub struct UnsignedVecTripleXYYLenGenerator;

impl<T: PrimitiveUnsigned>
    ExhaustiveDependentPairsYsGenerator<
        (u64, u64),
        (Vec<T>, Vec<T>, Vec<T>),
        ExhaustiveTriplesXYY<
            Vec<T>,
            ExhaustiveFixedLengthVecs1Input<PrimitiveIntIncreasingRange<T>>,
            Vec<T>,
            ExhaustiveFixedLengthVecs1Input<PrimitiveIntIncreasingRange<T>>,
        >,
    > for UnsignedVecTripleXYYLenGenerator
{
    #[allow(clippy::type_complexity)]
    #[inline]
    fn get_ys(
        &self,
        &(i, j): &(u64, u64),
    ) -> ExhaustiveTriplesXYY<
        Vec<T>,
        ExhaustiveFixedLengthVecs1Input<PrimitiveIntIncreasingRange<T>>,
        Vec<T>,
        ExhaustiveFixedLengthVecs1Input<PrimitiveIntIncreasingRange<T>>,
    > {
        exhaustive_triples_xyy(
            exhaustive_vecs_fixed_length_from_single(i, exhaustive_unsigneds()),
            exhaustive_vecs_fixed_length_from_single(j, exhaustive_unsigneds()),
        )
    }
}

pub fn exhaustive_unsigned_vec_triple_gen<T: PrimitiveUnsigned>() -> It<(Vec<T>, Vec<T>, Vec<T>)> {
    Box::new(exhaustive_triples_from_single(exhaustive_vecs(
        exhaustive_unsigneds(),
    )))
}

pub fn exhaustive_unsigned_vec_triple_gen_var_1<T: PrimitiveUnsigned>()
-> It<(Vec<T>, Vec<T>, Vec<T>)> {
    Box::new(
        exhaustive_dependent_pairs(
            bit_distributor_sequence(
                BitDistributorOutputType::tiny(),
                BitDistributorOutputType::normal(1),
            ),
            exhaustive_pairs_from_single(exhaustive_unsigneds::<u64>()).filter_map(|(x, y)| {
                let y = y.checked_add(1)?;
                let x = x.checked_add(y.arithmetic_checked_shl(1)?)?;
                Some((x, y))
            }),
            UnsignedVecTripleXYYLenGenerator,
        )
        .map(|p| p.1),
    )
}

pub struct UnsignedVecTripleLenGenerator1;

impl<T: PrimitiveUnsigned>
    ExhaustiveDependentPairsYsGenerator<
        (u64, u64, u64),
        (Vec<T>, Vec<T>, Vec<T>),
        ExhaustiveTriples<
            Vec<T>,
            ExhaustiveFixedLengthVecs1Input<PrimitiveIntIncreasingRange<T>>,
            Vec<T>,
            ExhaustiveFixedLengthVecs1Input<PrimitiveIntIncreasingRange<T>>,
            Vec<T>,
            ExhaustiveFixedLengthVecs1Input<PrimitiveIntIncreasingRange<T>>,
        >,
    > for UnsignedVecTripleLenGenerator1
{
    #[allow(clippy::type_complexity)]
    #[inline]
    fn get_ys(
        &self,
        &(i, j, k): &(u64, u64, u64),
    ) -> ExhaustiveTriples<
        Vec<T>,
        ExhaustiveFixedLengthVecs1Input<PrimitiveIntIncreasingRange<T>>,
        Vec<T>,
        ExhaustiveFixedLengthVecs1Input<PrimitiveIntIncreasingRange<T>>,
        Vec<T>,
        ExhaustiveFixedLengthVecs1Input<PrimitiveIntIncreasingRange<T>>,
    > {
        exhaustive_triples(
            exhaustive_vecs_fixed_length_from_single(i, exhaustive_unsigneds()),
            exhaustive_vecs_fixed_length_from_single(j, exhaustive_unsigneds()),
            exhaustive_vecs_fixed_length_from_single(k, exhaustive_unsigneds()),
        )
    }
}

pub struct UnsignedVecQuadrupleLenGenerator1;

impl<T: PrimitiveUnsigned>
    ExhaustiveDependentPairsYsGenerator<
        (u64, u64, u64, u64),
        (Vec<T>, Vec<T>, Vec<T>, Vec<T>),
        ExhaustiveQuadruples<
            Vec<T>,
            ExhaustiveFixedLengthVecs1Input<PrimitiveIntIncreasingRange<T>>,
            Vec<T>,
            ExhaustiveFixedLengthVecs1Input<PrimitiveIntIncreasingRange<T>>,
            Vec<T>,
            ExhaustiveFixedLengthVecs1Input<PrimitiveIntIncreasingRange<T>>,
            Vec<T>,
            ExhaustiveFixedLengthVecs1Input<PrimitiveIntIncreasingRange<T>>,
        >,
    > for UnsignedVecQuadrupleLenGenerator1
{
    #[allow(clippy::type_complexity)]
    #[inline]
    fn get_ys(
        &self,
        &(i, j, k, l): &(u64, u64, u64, u64),
    ) -> ExhaustiveQuadruples<
        Vec<T>,
        ExhaustiveFixedLengthVecs1Input<PrimitiveIntIncreasingRange<T>>,
        Vec<T>,
        ExhaustiveFixedLengthVecs1Input<PrimitiveIntIncreasingRange<T>>,
        Vec<T>,
        ExhaustiveFixedLengthVecs1Input<PrimitiveIntIncreasingRange<T>>,
        Vec<T>,
        ExhaustiveFixedLengthVecs1Input<PrimitiveIntIncreasingRange<T>>,
    > {
        exhaustive_quadruples(
            exhaustive_vecs_fixed_length_from_single(i, exhaustive_unsigneds()),
            exhaustive_vecs_fixed_length_from_single(j, exhaustive_unsigneds()),
            exhaustive_vecs_fixed_length_from_single(k, exhaustive_unsigneds()),
            exhaustive_vecs_fixed_length_from_single(l, exhaustive_unsigneds()),
        )
    }
}

pub fn exhaustive_unsigned_vec_triple_gen_var_2<T: PrimitiveUnsigned>()
-> It<(Vec<T>, Vec<T>, Vec<T>)> {
    Box::new(
        exhaustive_dependent_pairs(
            bit_distributor_sequence(
                BitDistributorOutputType::tiny(),
                BitDistributorOutputType::normal(1),
            ),
            exhaustive_triples_from_single(exhaustive_unsigneds::<u64>()).filter_map(
                |(o, x, y)| {
                    let y = y.checked_add(1)?;
                    let x = x.checked_add(y)?;
                    let o = x.checked_add(y)?.checked_add(o)?;
                    Some((o, x, y))
                },
            ),
            UnsignedVecTripleLenGenerator1,
        )
        .map(|p| p.1),
    )
}

pub fn exhaustive_unsigned_vec_triple_gen_var_3<T: PrimitiveUnsigned>()
-> It<(Vec<T>, Vec<T>, Vec<T>)> {
    Box::new(
        exhaustive_dependent_pairs(
            bit_distributor_sequence(
                BitDistributorOutputType::tiny(),
                BitDistributorOutputType::normal(1),
            ),
            exhaustive_triples_from_single(exhaustive_unsigneds::<u64>()).filter_map(
                |(o, x, y)| {
                    let y = y.checked_add(1)?;
                    let x = x.checked_add(1)?;
                    let o = x.checked_add(y)?.checked_add(o)?;
                    Some((o, x, y))
                },
            ),
            UnsignedVecTripleLenGenerator1,
        )
        .map(|p| p.1),
    )
}

// vars 4 through 23 are in malachite-nz

pub fn exhaustive_unsigned_vec_triple_gen_var_24<T: PrimitiveUnsigned>()
-> It<(Vec<T>, Vec<T>, Vec<T>)> {
    Box::new(
        exhaustive_dependent_pairs(
            bit_distributor_sequence(
                BitDistributorOutputType::tiny(),
                BitDistributorOutputType::normal(1),
            ),
            exhaustive_pairs_from_single(exhaustive_unsigneds::<u64>()).filter_map(|(x, y)| {
                let y = y.checked_add(1)?;
                let x = x.checked_add(y)?;
                Some((x, y))
            }),
            UnsignedVecTripleXYYLenGenerator,
        )
        .map(|p| p.1),
    )
}

pub fn exhaustive_unsigned_vec_triple_gen_var_25<T: PrimitiveUnsigned>()
-> It<(Vec<T>, Vec<T>, Vec<T>)> {
    Box::new(
        exhaustive_dependent_pairs(
            bit_distributor_sequence(
                BitDistributorOutputType::tiny(),
                BitDistributorOutputType::normal(1),
            ),
            exhaustive_pairs_from_single(exhaustive_unsigneds::<u64>()).filter_map(|(x, y)| {
                let y = y.checked_add(2)?;
                let x = x.checked_add(y.arithmetic_checked_shl(1)?)?;
                Some((x, y))
            }),
            UnsignedVecTripleXYYLenGenerator,
        )
        .map(|p| p.1),
    )
}

pub fn exhaustive_unsigned_vec_triple_gen_var_26<T: PrimitiveUnsigned>()
-> It<(Vec<T>, Vec<T>, Vec<T>)> {
    Box::new(
        exhaustive_dependent_pairs(
            bit_distributor_sequence(
                BitDistributorOutputType::tiny(),
                BitDistributorOutputType::normal(1),
            ),
            exhaustive_pairs_from_single(exhaustive_unsigneds::<u64>()).filter_map(|(x, y)| {
                let y = y.checked_add(2)?;
                let x = x.checked_add(y)?;
                Some((x, y))
            }),
            UnsignedVecTripleXYYLenGenerator,
        )
        .map(|p| p.1),
    )
}

struct UnsignedVecTripleXXXLenGenerator;

impl<T: PrimitiveUnsigned>
    ExhaustiveDependentPairsYsGenerator<
        u64,
        (Vec<T>, Vec<T>, Vec<T>),
        ExhaustiveTriples1Input<ExhaustiveFixedLengthVecs1Input<PrimitiveIntIncreasingRange<T>>>,
    > for UnsignedVecTripleXXXLenGenerator
{
    #[inline]
    fn get_ys(
        &self,
        &i: &u64,
    ) -> ExhaustiveTriples1Input<ExhaustiveFixedLengthVecs1Input<PrimitiveIntIncreasingRange<T>>>
    {
        exhaustive_triples_from_single(exhaustive_vecs_fixed_length_from_single(
            i,
            exhaustive_unsigneds(),
        ))
    }
}

pub fn exhaustive_unsigned_vec_triple_gen_var_27<T: PrimitiveUnsigned>()
-> It<(Vec<T>, Vec<T>, Vec<T>)> {
    Box::new(
        exhaustive_dependent_pairs(
            bit_distributor_sequence(
                BitDistributorOutputType::tiny(),
                BitDistributorOutputType::normal(1),
            ),
            primitive_int_increasing_inclusive_range::<u64>(2, u64::MAX),
            UnsignedVecTripleXXXLenGenerator,
        )
        .map(|p| p.1),
    )
}

struct UnsignedVecSqrtRemGenerator3;

impl<T: PrimitiveUnsigned>
    ExhaustiveDependentPairsYsGenerator<
        (u64, u64, u64),
        (Vec<T>, Vec<T>, Vec<T>),
        It<(Vec<T>, Vec<T>, Vec<T>)>,
    > for UnsignedVecSqrtRemGenerator3
{
    #[allow(clippy::type_complexity)]
    #[inline]
    fn get_ys(&self, &(out_len, rem_len, len): &(u64, u64, u64)) -> It<(Vec<T>, Vec<T>, Vec<T>)> {
        Box::new(
            exhaustive_quadruples(
                exhaustive_vecs_fixed_length_from_single(out_len, exhaustive_unsigneds()),
                exhaustive_vecs_fixed_length_from_single(rem_len, exhaustive_unsigneds()),
                exhaustive_vecs_fixed_length_from_single(len - 1, exhaustive_unsigneds()),
                exhaustive_positive_primitive_ints(),
            )
            .map(move |(out, rs, mut ns, n_hi)| {
                ns.push(n_hi);
                (out, rs, ns)
            }),
        )
    }
}

pub fn exhaustive_unsigned_vec_triple_gen_var_28<T: PrimitiveUnsigned>()
-> It<(Vec<T>, Vec<T>, Vec<T>)> {
    Box::new(
        exhaustive_dependent_pairs(
            bit_distributor_sequence(
                BitDistributorOutputType::tiny(),
                BitDistributorOutputType::normal(1),
            ),
            exhaustive_triples_from_single(exhaustive_unsigneds::<u64>()).filter_map(
                |(x, y, z)| {
                    let in_len = x.checked_add(1)?;
                    let mut out_len: u64 = in_len.shr_round(1, Ceiling).0;
                    out_len = out_len.checked_add(y)?;
                    let rem_len = in_len.checked_add(z)?;
                    Some((out_len, rem_len, in_len))
                },
            ),
            UnsignedVecSqrtRemGenerator3,
        )
        .map(|p| p.1),
    )
}

pub fn exhaustive_unsigned_vec_triple_gen_var_29<T: PrimitiveUnsigned>()
-> It<(Vec<T>, Vec<T>, Vec<T>)> {
    Box::new(
        exhaustive_dependent_pairs(
            bit_distributor_sequence(
                BitDistributorOutputType::tiny(),
                BitDistributorOutputType::normal(1),
            ),
            exhaustive_unsigneds(),
            UnsignedVecTripleXXXLenGenerator,
        )
        .map(|p| p.1),
    )
}

pub fn exhaustive_unsigned_vec_triple_gen_var_30<T: PrimitiveUnsigned>()
-> It<(Vec<T>, Vec<T>, Vec<T>)> {
    Box::new(exhaustive_triples_from_single(
        exhaustive_vecs(exhaustive_unsigneds()).filter(|xs| xs.last() != Some(&T::ZERO)),
    ))
}

pub fn exhaustive_unsigned_vec_triple_gen_var_31<T: PrimitiveUnsigned>()
-> It<(Vec<T>, Vec<T>, Vec<T>)> {
    Box::new(
        exhaustive_dependent_pairs(
            bit_distributor_sequence(
                BitDistributorOutputType::tiny(),
                BitDistributorOutputType::normal(1),
            ),
            exhaustive_pairs_from_single(exhaustive_unsigneds::<u64>()).filter_map(|(x, y)| {
                let x = x.checked_add(y)?;
                Some((x, y))
            }),
            UnsignedVecTripleXYYLenGenerator,
        )
        .map(|p| p.1),
    )
}

pub fn exhaustive_unsigned_vec_triple_gen_var_32<T: PrimitiveUnsigned>()
-> It<(Vec<T>, Vec<T>, Vec<T>)> {
    Box::new(
        exhaustive_dependent_pairs(
            bit_distributor_sequence(
                BitDistributorOutputType::tiny(),
                BitDistributorOutputType::normal(1),
            ),
            exhaustive_triples_from_single(exhaustive_unsigneds::<u64>()).filter_map(
                |(o, x, y)| {
                    let o = max(x, y).checked_add(o)?;
                    Some((o, x, y))
                },
            ),
            UnsignedVecTripleLenGenerator1,
        )
        .map(|p| p.1),
    )
}

struct UnsignedVecTripleLenGenerator2;

impl<T: PrimitiveUnsigned>
    ExhaustiveDependentPairsYsGenerator<
        (u64, u64, u64),
        (Vec<T>, Vec<T>, Vec<T>),
        ExhaustiveTriples<
            Vec<T>,
            ExhaustiveFixedLengthVecs1Input<PrimitiveIntIncreasingRange<T>>,
            Vec<T>,
            It<Vec<T>>,
            Vec<T>,
            It<Vec<T>>,
        >,
    > for UnsignedVecTripleLenGenerator2
{
    #[allow(clippy::type_complexity)]
    #[inline]
    fn get_ys(
        &self,
        &(i, j, k): &(u64, u64, u64),
    ) -> ExhaustiveTriples<
        Vec<T>,
        ExhaustiveFixedLengthVecs1Input<PrimitiveIntIncreasingRange<T>>,
        Vec<T>,
        It<Vec<T>>,
        Vec<T>,
        It<Vec<T>>,
    > {
        exhaustive_triples(
            exhaustive_vecs_fixed_length_from_single(i, exhaustive_unsigneds()),
            Box::new(
                exhaustive_vecs_fixed_length_from_single(j, exhaustive_unsigneds())
                    .filter(|xs| !slice_test_zero(xs)),
            ),
            Box::new(
                exhaustive_vecs_fixed_length_from_single(k, exhaustive_unsigneds())
                    .filter(|xs| !slice_test_zero(xs)),
            ),
        )
    }
}

pub fn exhaustive_unsigned_vec_triple_gen_var_33<T: PrimitiveUnsigned>()
-> It<(Vec<T>, Vec<T>, Vec<T>)> {
    Box::new(
        exhaustive_dependent_pairs(
            bit_distributor_sequence(
                BitDistributorOutputType::tiny(),
                BitDistributorOutputType::normal(1),
            ),
            exhaustive_triples_from_single(exhaustive_unsigneds::<u64>()).filter_map(
                |(o, x, y)| {
                    let x = x.checked_add(1)?;
                    let y = y.checked_add(1)?;
                    let o = o.checked_add(x)?;
                    Some((o, x, y))
                },
            ),
            UnsignedVecTripleLenGenerator2,
        )
        .map(|p| p.1),
    )
}

pub fn exhaustive_unsigned_vec_triple_gen_var_34<T: PrimitiveUnsigned>()
-> It<(Vec<T>, Vec<T>, Vec<T>)> {
    Box::new(
        exhaustive_dependent_pairs(
            bit_distributor_sequence(
                BitDistributorOutputType::tiny(),
                BitDistributorOutputType::normal(1),
            ),
            exhaustive_triples_from_single(exhaustive_unsigneds::<u64>()).filter_map(
                |(o, x, y)| {
                    let x = x.checked_add(1)?;
                    let y = y.checked_add(1)?;
                    let o = o.checked_add(max(x, y))?;
                    Some((o, x, y))
                },
            ),
            UnsignedVecTripleLenGenerator2,
        )
        .map(|p| p.1),
    )
}

pub fn exhaustive_unsigned_vec_triple_gen_var_35<T: PrimitiveUnsigned>()
-> It<(Vec<T>, Vec<T>, Vec<T>)> {
    Box::new(
        exhaustive_dependent_pairs(
            bit_distributor_sequence(
                BitDistributorOutputType::tiny(),
                BitDistributorOutputType::normal(1),
            ),
            exhaustive_triples_from_single(exhaustive_unsigneds::<u64>()).filter_map(
                |(o, x, y)| {
                    let x = x.checked_add(1)?;
                    let y = y.checked_add(1)?;
                    let o = o.checked_add(min(x, y))?;
                    Some((o, x, y))
                },
            ),
            UnsignedVecTripleLenGenerator2,
        )
        .map(|p| p.1),
    )
}

pub fn exhaustive_unsigned_vec_triple_gen_var_36<T: PrimitiveUnsigned>()
-> It<(Vec<T>, Vec<T>, Vec<T>)> {
    Box::new(exhaustive_triples_from_single(
        exhaustive_vecs_min_length(2, exhaustive_unsigneds())
            .filter(|xs| *xs.last().unwrap() != T::ZERO),
    ))
}

// vars 37 through 38 are in malachite-nz.

pub fn exhaustive_unsigned_vec_triple_gen_var_39<T: PrimitiveUnsigned>()
-> It<(Vec<T>, Vec<T>, Vec<T>)> {
    Box::new(exhaustive_triples_from_single(
        exhaustive_vecs_min_length(1, exhaustive_unsigneds())
            .filter(|xs| *xs.last().unwrap() != T::ZERO),
    ))
}

pub fn exhaustive_unsigned_vec_triple_gen_var_40<T: PrimitiveUnsigned>()
-> It<(Vec<T>, Vec<T>, Vec<T>)> {
    Box::new(
        exhaustive_dependent_pairs(
            bit_distributor_sequence(
                BitDistributorOutputType::tiny(),
                BitDistributorOutputType::normal(1),
            ),
            exhaustive_triples_from_single(exhaustive_unsigneds::<u64>()).filter_map(
                |(o, x, y)| {
                    let x = x.checked_add(y)?;
                    let o = o.checked_add(x)?;
                    Some((o, x, y))
                },
            ),
            UnsignedVecTripleLenGenerator1,
        )
        .map(|p| p.1),
    )
}

pub fn exhaustive_unsigned_vec_triple_gen_var_41<T: PrimitiveUnsigned>()
-> It<(Vec<T>, Vec<T>, Vec<T>)> {
    Box::new(exhaustive_triples_xxy(
        exhaustive_vecs_min_length(1, exhaustive_unsigneds())
            .filter(|xs| *xs.last().unwrap() != T::ZERO),
        exhaustive_vecs_min_length(2, exhaustive_unsigneds())
            .filter(|xs| *xs.last().unwrap() != T::ZERO),
    ))
}

// vars 42 through 49 are in malachite-nz.

pub fn exhaustive_unsigned_vec_triple_gen_var_50<T: PrimitiveUnsigned>()
-> It<(Vec<T>, Vec<T>, Vec<T>)> {
    Box::new(
        exhaustive_dependent_pairs(
            bit_distributor_sequence(
                BitDistributorOutputType::tiny(),
                BitDistributorOutputType::normal(1),
            ),
            exhaustive_triples_from_single(exhaustive_unsigneds::<u64>()).filter_map(
                |(x, y, z)| {
                    let y = y.checked_add(1)?;
                    let x = x.checked_add(y)?;
                    let z = z.checked_add(y.arithmetic_checked_shl(1)?)?;
                    Some((x, y, z))
                },
            ),
            UnsignedVecTripleLenGenerator1,
        )
        .filter_map(|(_, (x, mut y, z)): (_, (Vec<T>, Vec<T>, Vec<T>))| {
            let last_y = y.last_mut().unwrap();
            if last_y.get_highest_bit() {
                return None;
            }
            last_y.set_bit(T::WIDTH - 1);
            Some((x, y, z))
        }),
    )
}

pub fn exhaustive_unsigned_vec_triple_gen_var_51<T: PrimitiveUnsigned>()
-> It<(Vec<T>, Vec<T>, Vec<T>)> {
    Box::new(
        exhaustive_dependent_pairs(
            bit_distributor_sequence(
                BitDistributorOutputType::tiny(),
                BitDistributorOutputType::normal(1),
            ),
            exhaustive_triples_from_single(exhaustive_unsigneds::<u64>()).filter_map(
                |(x, y, z)| {
                    let y = y.checked_add(5)?;
                    let x = x.checked_add(y)?;
                    let z = z.checked_add(y.arithmetic_checked_shl(1)?)?;
                    Some((x, y, z))
                },
            ),
            UnsignedVecTripleLenGenerator1,
        )
        .filter_map(|(_, (x, mut y, z)): (_, (Vec<T>, Vec<T>, Vec<T>))| {
            let last_y = y.last_mut().unwrap();
            if last_y.get_highest_bit() {
                return None;
            }
            last_y.set_bit(T::WIDTH - 1);
            Some((x, y, z))
        }),
    )
}

pub fn exhaustive_unsigned_vec_triple_gen_var_52<T: PrimitiveUnsigned>()
-> It<(Vec<T>, Vec<T>, Vec<T>)> {
    Box::new(
        exhaustive_dependent_pairs(
            bit_distributor_sequence(
                BitDistributorOutputType::tiny(),
                BitDistributorOutputType::normal(1),
            ),
            exhaustive_triples_from_single(exhaustive_unsigneds::<u64>()).filter_map(
                |(x, y, z)| {
                    let q = x.checked_add(3)?;
                    let n = y.checked_add(9)?;
                    let d = z.checked_add(6)?;
                    if n < d {
                        return None;
                    }
                    let q_alt = n - d + 1;
                    if (q_alt << 1) > n || q_alt > d {
                        return None;
                    }
                    let n_alt = q_alt << 1;
                    let d_alt = q_alt;
                    if q >= q_alt && d_alt >= 6 && n_alt >= d_alt + 3 && d_alt >= q_alt {
                        Some((q, n, d))
                    } else {
                        None
                    }
                },
            ),
            UnsignedVecTripleLenGenerator1,
        )
        .filter_map(|(_, (x, y, mut z)): (_, (Vec<T>, Vec<T>, Vec<T>))| {
            let last_z = z.last_mut().unwrap();
            if last_z.get_highest_bit() {
                return None;
            }
            last_z.set_bit(T::WIDTH - 1);
            Some((x, y, z))
        }),
    )
}

pub fn exhaustive_unsigned_vec_triple_gen_var_53<T: PrimitiveUnsigned>()
-> It<(Vec<T>, Vec<T>, Vec<T>)> {
    Box::new(
        exhaustive_pairs(
            exhaustive_dependent_pairs(
                bit_distributor_sequence(
                    BitDistributorOutputType::tiny(),
                    BitDistributorOutputType::normal(1),
                ),
                exhaustive_pairs(
                    exhaustive_unsigneds(),
                    primitive_int_increasing_inclusive_range(2, u64::MAX),
                )
                .filter(|&(x, y)| x >= y - 2),
                UnsignedVecPairLenGenerator1,
            ),
            exhaustive_unsigned_pair_gen_var_24(),
        )
        .map(|((_, (q, n)), (d_1, d_0))| (q, n, vec![d_0, d_1])),
    )
}

// vars 54 through 56 are in malachite-nz.

pub fn exhaustive_unsigned_vec_triple_gen_var_57<T: PrimitiveUnsigned>()
-> It<(Vec<T>, Vec<T>, Vec<T>)> {
    Box::new(
        exhaustive_dependent_pairs(
            bit_distributor_sequence(
                BitDistributorOutputType::tiny(),
                BitDistributorOutputType::normal(1),
            ),
            exhaustive_triples_from_single(exhaustive_unsigneds::<u64>()).filter_map(
                |(r_len, n_len, d_len)| {
                    let d_len = d_len.checked_add(2)?;
                    let r_len = r_len.checked_add(d_len)?;
                    let n_len = n_len.checked_add(d_len)?;
                    Some((r_len, n_len, d_len))
                },
            ),
            UnsignedVecTripleLenGenerator1,
        )
        .filter_map(|(_, (r, n, mut d)): (_, (Vec<T>, Vec<T>, Vec<T>))| {
            let last_d = d.last_mut().unwrap();
            *last_d = last_d.checked_add(T::ONE)?;
            Some((r, n, d))
        }),
    )
}

// var 58 is in malachite-nz.

pub fn exhaustive_unsigned_vec_triple_gen_var_59<T: PrimitiveUnsigned>()
-> It<(Vec<T>, Vec<T>, Vec<T>)> {
    Box::new(
        exhaustive_dependent_pairs(
            bit_distributor_sequence(
                BitDistributorOutputType::tiny(),
                BitDistributorOutputType::normal(1),
            ),
            exhaustive_triples_from_single(exhaustive_unsigneds::<u64>()).filter_map(
                |(xs_len, ys_len, zs_len)| {
                    let ys_len = ys_len.checked_add(2)?;
                    let zs_len = zs_len.checked_add(2)?;
                    let xs_len = xs_len.checked_add(ys_len + zs_len - 1)?;
                    Some((xs_len, ys_len, zs_len))
                },
            ),
            UnsignedVecTripleLenGenerator1,
        )
        .filter_map(
            |(_, (mut xs, mut ys, mut zs)): (_, (Vec<T>, Vec<T>, Vec<T>))| {
                let last_x = xs.last_mut().unwrap();
                *last_x = last_x.checked_add(T::ONE)?;
                let last_y = ys.last_mut().unwrap();
                *last_y = last_y.checked_add(T::ONE)?;
                let last_z = zs.last_mut().unwrap();
                *last_z = last_z.checked_add(T::ONE)?;
                Some((xs, ys, zs))
            },
        ),
    )
}

// var 60 is in malachite-nz.

// -- large types --

pub fn exhaustive_large_type_gen_var_1<T: PrimitiveUnsigned>() -> It<(Vec<T>, Vec<T>, T, T)> {
    reshape_2_2_to_4(Box::new(exhaustive_pairs(
        exhaustive_dependent_pairs(
            bit_distributor_sequence(
                BitDistributorOutputType::tiny(),
                BitDistributorOutputType::normal(1),
            ),
            // TODO
            exhaustive_pairs_from_single(exhaustive_unsigneds()).filter(|(x, y)| x >= y),
            UnsignedVecPairLenGenerator1,
        )
        .map(|p| p.1),
        exhaustive_pairs_from_single(exhaustive_unsigneds()),
    )))
}

struct UnsignedVecSqrtRemGenerator2;

impl<T: PrimitiveUnsigned>
    ExhaustiveDependentPairsYsGenerator<
        (u64, u64),
        (Vec<T>, Vec<T>, u64, bool),
        It<(Vec<T>, Vec<T>, u64, bool)>,
    > for UnsignedVecSqrtRemGenerator2
{
    #[allow(clippy::type_complexity)]
    #[inline]
    fn get_ys(&self, &(n, len): &(u64, u64)) -> It<(Vec<T>, Vec<T>, u64, bool)> {
        Box::new(
            exhaustive_pairs(
                exhaustive_vecs_fixed_length_from_single(n, exhaustive_unsigneds()),
                exhaustive_vecs_fixed_length_from_single(len, exhaustive_unsigneds::<T>())
                    .filter(|xs| *xs.last().unwrap() != T::ZERO),
            )
            .map(move |(out, ns)| {
                let shift = ns.last().unwrap().leading_zeros() >> 1;
                (out, ns, shift, len.odd())
            }),
        )
    }
}

pub fn exhaustive_large_type_gen_var_2<T: PrimitiveUnsigned>() -> It<(Vec<T>, Vec<T>, u64, bool)> {
    Box::new(
        exhaustive_dependent_pairs(
            bit_distributor_sequence(
                BitDistributorOutputType::tiny(),
                BitDistributorOutputType::normal(1),
            ),
            Box::new(exhaustive_unsigneds::<u64>().filter_map(|x| {
                let len = x.checked_add(9)?;
                let n = len.shr_round(1, Ceiling).0;
                Some((n, len))
            })),
            UnsignedVecSqrtRemGenerator2,
        )
        .map(|p| p.1),
    )
}

pub fn exhaustive_large_type_gen_var_3<T: PrimitiveUnsigned, U: PrimitiveUnsigned>()
-> It<(Vec<T>, U, U, Vec<T>)> {
    Box::new(
        exhaustive_quadruples_xyyx::<Vec<T>, _, U, _>(
            exhaustive_vecs(exhaustive_unsigneds()),
            exhaustive_unsigneds(),
        )
        .filter_map(|(x, y, z, w)| Some((x, y, y.checked_add(U::ONE)?.checked_add(z)?, w))),
    )
}

pub fn exhaustive_large_type_gen_var_4<T: PrimitiveUnsigned, U: PrimitiveUnsigned>()
-> It<(Vec<T>, U, U, Vec<T>)> {
    Box::new(
        exhaustive_quadruples_xyyz(
            exhaustive_vecs_min_length(1, exhaustive_unsigneds::<T>())
                .filter(|xs| !slice_test_zero(xs)),
            exhaustive_unsigneds::<U>(),
            exhaustive_vecs(exhaustive_unsigneds::<T>()),
        )
        .filter_map(|(x, y, z, w)| Some((x, y, y.checked_add(U::ONE)?.checked_add(z)?, w))),
    )
}

// vars 5 through 8 are in malachite-nz

#[allow(clippy::type_complexity)]
pub fn exhaustive_large_type_gen_var_9<T: PrimitiveUnsigned>() -> It<(Vec<T>, Vec<T>, Vec<T>, bool)>
{
    reshape_3_1_to_4(Box::new(lex_pairs(
        exhaustive_dependent_pairs(
            bit_distributor_sequence(
                BitDistributorOutputType::tiny(),
                BitDistributorOutputType::normal(1),
            ),
            exhaustive_pairs_from_single(exhaustive_unsigneds::<u64>()).filter_map(|(x, y)| {
                let x = x.checked_add(y)?;
                Some((x, y))
            }),
            UnsignedVecTripleXYYLenGenerator,
        )
        .map(|p| p.1),
        exhaustive_bools(),
    )))
}

// vars 10 through 21 are in malachite-nz.

pub fn exhaustive_large_type_gen_var_22<T>() -> It<(FoerSequence<T>, usize, T, T)>
where
    T: PrimitiveUnsigned,
{
    Box::new(
        exhaustive_quadruples_xyzz(
            exhaustive_foer_sequences(exhaustive_unsigneds()),
            exhaustive_unsigneds(),
            exhaustive_unsigneds(),
        )
        .filter(|&(ref xs, index, _, _)| {
            if let Some(len) = xs.len() {
                index < len
            } else {
                true
            }
        }),
    )
}

// vars 23 through 26 are in malachite-nz.

pub fn exhaustive_large_type_gen_var_27<T: PrimitiveUnsigned>() -> It<(bool, Vec<T>, bool, Vec<T>)>
{
    permute_3_1_4_2(reshape_2_1_1_to_4(Box::new(lex_triples_xyy(
        exhaustive_pairs_from_single(
            exhaustive_vecs(exhaustive_unsigneds()).filter(|xs| xs.last() != Some(&T::ZERO)),
        ),
        exhaustive_bools(),
    ))))
}

// -- (PrimitiveUnsigned, PrimitiveUnsigned, PrimitiveUnsigned, RoundingMode) --

// All `(T, T, U, RoundingMode)` where `T::mul_shr_round(T, U, RoundingMode)` neither panics nor
// requires an inexact `Exact` shift.
pub fn exhaustive_unsigned_unsigned_unsigned_rounding_mode_quadruple_gen_var_1<
    T: PrimitiveUnsigned,
    U: PrimitiveUnsigned,
>() -> It<(T, T, U, RoundingMode)>
where
    u64: SaturatingFrom<U>,
{
    Box::new(
        lex_pairs(
            exhaustive_pairs_big_small(
                exhaustive_pairs_from_single(exhaustive_unsigneds::<T>()),
                exhaustive_unsigneds::<U>(),
            ),
            exhaustive_rounding_modes(),
        )
        .filter_map(|(((x, y), bits), rm)| {
            mul_shr_round_rounded_mag(x, y, u64::saturating_from(bits), rm)
                .map(|_| (x, y, bits, rm))
        }),
    )
}

// -- (PrimitiveSigned, PrimitiveSigned, PrimitiveUnsigned, RoundingMode) --

// All `(T, T, U, RoundingMode)` where `T::mul_shr_round(T, U, RoundingMode)` neither panics nor
// requires an inexact `Exact` shift.
pub fn exhaustive_signed_signed_unsigned_rounding_mode_quadruple_gen_var_1<
    T: PrimitiveSigned + UnsignedAbs<Output = U>,
    U: PrimitiveUnsigned,
    B: PrimitiveUnsigned,
>() -> It<(T, T, B, RoundingMode)>
where
    u64: SaturatingFrom<B>,
{
    Box::new(
        lex_pairs(
            exhaustive_pairs_big_small(
                exhaustive_pairs_from_single(exhaustive_signeds::<T>()),
                exhaustive_unsigneds::<B>(),
            ),
            exhaustive_rounding_modes(),
        )
        .filter_map(|(((x, y), bits), rm)| {
            if mul_shr_round_valid_signed(x, y, u64::saturating_from(bits), rm) {
                Some((x, y, bits, rm))
            } else {
                None
            }
        }),
    )
}

pub fn exhaustive_unsigned_polynomial_gen() -> It<UnsignedPolynomial<u64>> {
    Box::new(exhaustive_unsigned_polynomials())
}

pub fn exhaustive_unsigned_polynomial_pair_gen()
-> It<(UnsignedPolynomial<u64>, UnsignedPolynomial<u64>)> {
    Box::new(exhaustive_pairs_from_single(
        exhaustive_unsigned_polynomials(),
    ))
}

pub fn exhaustive_unsigned_polynomial_triple_gen() -> It<(
    UnsignedPolynomial<u64>,
    UnsignedPolynomial<u64>,
    UnsignedPolynomial<u64>,
)> {
    Box::new(exhaustive_triples_from_single(
        exhaustive_unsigned_polynomials(),
    ))
}

pub fn exhaustive_unsigned_polynomial_unsigned_pair_gen() -> It<(UnsignedPolynomial<u64>, u64)> {
    Box::new(exhaustive_pairs(
        exhaustive_unsigned_polynomials(),
        exhaustive_unsigneds(),
    ))
}

pub fn exhaustive_unsigned_polynomial_unsigned_pair_gen_var_1() -> It<(UnsignedPolynomial<u64>, u64)>
{
    Box::new(exhaustive_pairs_big_tiny(
        exhaustive_unsigned_polynomials(),
        primitive_int_increasing_inclusive_range(0, 19),
    ))
}

pub fn exhaustive_unsigned_polynomial_unsigned_unsigned_triple_gen_var_9()
-> It<(UnsignedPolynomial<u64>, u64, u64)> {
    Box::new(
        exhaustive_triples_xyy(
            exhaustive_unsigned_polynomials(),
            primitive_int_increasing_inclusive_range(0, 19),
        )
        .map(|(p, start, len)| (p, start, start + len)),
    )
}

pub fn exhaustive_unsigned_polynomial_unsigned_pair_gen_var_2() -> It<(UnsignedPolynomial<u64>, u64)>
{
    Box::new(
        exhaustive_unsigned_polynomial_unsigned_pair_gen_var_1().filter(|(p, k)| {
            *k != 0
                || p.coefficients_asc()
                    .iter()
                    .try_fold(0u64, |s, &c| s.checked_add(c))
                    .is_some()
        }),
    )
}

pub fn exhaustive_unsigned_polynomial_unsigned_pair_gen_var_3() -> It<(UnsignedPolynomial<u64>, u64)>
{
    Box::new(
        exhaustive_unsigned_polynomial_unsigned_pair_gen_var_1()
            .filter(|&(_, k)| k != 0)
            .map(|(p, k)| (p.compose_power_of_x(k), k)),
    )
}

pub fn exhaustive_unsigned_polynomial_unsigned_pair_gen_var_4<T: PrimitiveUnsigned + IsPrime>()
-> It<(UnsignedPolynomial<T>, T)> {
    Box::new(
        exhaustive_pairs(
            exhaustive_unsigned_polynomials::<T>(),
            exhaustive_unsigned_gen_var_28::<T>(),
        )
        .filter(|(p, m)| p.mod_is_reduced(m)),
    )
}

pub fn exhaustive_unsigned_polynomial_unsigned_unsigned_triple_gen_var_1<T: PrimitiveUnsigned>()
-> It<(UnsignedPolynomial<T>, T, u64)> {
    Box::new(
        exhaustive_triples(
            exhaustive_unsigned_polynomials::<T>(),
            exhaustive_unsigneds::<T>(),
            primitive_int_increasing_inclusive_range(0, T::WIDTH),
        )
        .filter(|(p, x, pow)| p.mod_power_of_2_is_reduced(*pow) && x.significant_bits() <= *pow),
    )
}

pub fn exhaustive_unsigned_polynomial_unsigned_unsigned_triple_gen_var_10<T: PrimitiveUnsigned>()
-> It<(UnsignedPolynomial<T>, T, u64)> {
    Box::new(
        exhaustive_triples(
            exhaustive_unsigned_polynomials_min_degree::<T>(50),
            exhaustive_unsigneds::<T>(),
            primitive_int_increasing_inclusive_range(0, T::WIDTH),
        )
        .filter(|(p, x, pow)| p.mod_power_of_2_is_reduced(*pow) && x.significant_bits() <= *pow),
    )
}

pub fn exhaustive_unsigned_polynomial_unsigned_unsigned_triple_gen_var_11<T: PrimitiveUnsigned>()
-> It<(UnsignedPolynomial<T>, T, u64)> {
    Box::new(
        exhaustive_triples(
            exhaustive_unsigned_polynomials::<T>(),
            primitive_int_increasing_inclusive_range(T::ZERO, T::exact_from(3u8)),
            primitive_int_increasing_inclusive_range(0, T::WIDTH),
        )
        .filter(|(p, x, pow)| p.mod_power_of_2_is_reduced(*pow) && x.significant_bits() <= *pow),
    )
}

pub fn exhaustive_unsigned_polynomial_unsigned_unsigned_unsigned_quadruple_gen_var_4<
    T: PrimitiveUnsigned,
>() -> It<(UnsignedPolynomial<T>, T, T, u64)> {
    Box::new(
        exhaustive_quadruples_xyyz(
            exhaustive_unsigned_polynomials::<T>(),
            exhaustive_unsigneds::<T>(),
            primitive_int_increasing_inclusive_range(0, T::WIDTH),
        )
        .filter(|(p, x, y, pow)| {
            p.mod_power_of_2_is_reduced(*pow)
                && x.significant_bits() <= *pow
                && y.significant_bits() <= *pow
        }),
    )
}

pub fn exhaustive_unsigned_polynomial_unsigned_unsigned_triple_gen_var_7<T: PrimitiveUnsigned>()
-> It<(UnsignedPolynomial<T>, u64, u64)> {
    Box::new(
        exhaustive_triples(
            exhaustive_unsigned_polynomials::<T>(),
            exhaustive_unsigneds::<u64>(),
            primitive_int_increasing_inclusive_range(0, T::WIDTH),
        )
        .filter(|(p, _, pow)| p.mod_power_of_2_is_reduced(*pow)),
    )
}

pub fn exhaustive_unsigned_polynomial_unsigned_unsigned_triple_gen_var_8<T: PrimitiveUnsigned>()
-> It<(UnsignedPolynomial<T>, u64, T)> {
    Box::new(
        exhaustive_triples(
            exhaustive_unsigned_polynomials::<T>(),
            exhaustive_unsigneds::<u64>(),
            exhaustive_positive_primitive_ints::<T>(),
        )
        .filter(|(p, _, m)| p.mod_is_reduced(m)),
    )
}

pub fn exhaustive_unsigned_polynomial_unsigned_unsigned_triple_gen_var_14<T: PrimitiveUnsigned>()
-> It<(UnsignedPolynomial<T>, u64, T)> {
    Box::new(
        exhaustive_triples(
            exhaustive_unsigned_polynomials::<T>(),
            primitive_int_increasing_inclusive_range(0, 1000),
            exhaustive_positive_primitive_ints::<T>(),
        )
        .filter(|(p, _, m)| p.mod_is_reduced(m)),
    )
}

pub fn exhaustive_unsigned_polynomial_unsigned_unsigned_triple_gen_var_15<T: PrimitiveUnsigned>()
-> It<(UnsignedPolynomial<T>, u64, u64)> {
    Box::new(
        exhaustive_triples(
            exhaustive_unsigned_polynomials::<T>(),
            primitive_int_increasing_inclusive_range(0, 1000),
            primitive_int_increasing_inclusive_range(0, T::WIDTH),
        )
        .filter(|(p, _, pow)| p.mod_power_of_2_is_reduced(*pow)),
    )
}

pub fn exhaustive_unsigned_polynomial_unsigned_unsigned_unsigned_quadruple_gen_var_3<
    T: PrimitiveUnsigned,
>() -> It<(UnsignedPolynomial<T>, u64, u64, T)> {
    Box::new(
        exhaustive_quadruples_xyyz(
            exhaustive_unsigned_polynomials::<T>(),
            exhaustive_unsigneds::<u64>(),
            exhaustive_positive_primitive_ints::<T>(),
        )
        .filter(|(p, _, _, m)| p.mod_is_reduced(m)),
    )
}

pub fn exhaustive_unsigned_polynomial_unsigned_unsigned_unsigned_quadruple_gen_var_2<
    T: PrimitiveUnsigned,
>() -> It<(UnsignedPolynomial<T>, u64, u64, u64)> {
    Box::new(
        exhaustive_quadruples_xyyz(
            exhaustive_unsigned_polynomials::<T>(),
            exhaustive_unsigneds::<u64>(),
            primitive_int_increasing_inclusive_range(0, T::WIDTH),
        )
        .filter(|(p, _, _, pow)| p.mod_power_of_2_is_reduced(*pow)),
    )
}

pub fn exhaustive_unsigned_polynomial_unsigned_unsigned_triple_gen_var_3<
    T: PrimitiveUnsigned,
    U: PrimitiveUnsigned,
>() -> It<(UnsignedPolynomial<T>, U, u64)> {
    Box::new(
        exhaustive_triples(
            exhaustive_unsigned_polynomials::<T>(),
            primitive_int_increasing_inclusive_range(U::ZERO, U::exact_from(T::WIDTH + 1)),
            primitive_int_increasing_inclusive_range(0, T::WIDTH),
        )
        .filter(|(p, _, pow)| p.mod_power_of_2_is_reduced(*pow)),
    )
}

pub fn exhaustive_unsigned_polynomial_unsigned_polynomial_unsigned_triple_gen_var_1<
    T: PrimitiveUnsigned,
>() -> It<(UnsignedPolynomial<T>, UnsignedPolynomial<T>, u64)> {
    Box::new(
        exhaustive_triples_xxy(
            exhaustive_unsigned_polynomials::<T>(),
            primitive_int_increasing_inclusive_range(0, T::WIDTH),
        )
        .filter(|(p, q, pow)| {
            p.mod_power_of_2_is_reduced(*pow) && q.mod_power_of_2_is_reduced(*pow)
        }),
    )
}

pub fn exhaustive_unsigned_polynomial_unsigned_polynomial_unsigned_triple_gen_var_2<
    T: PrimitiveUnsigned,
>() -> It<(UnsignedPolynomial<T>, UnsignedPolynomial<T>, T)> {
    Box::new(
        exhaustive_triples_xxy(
            exhaustive_unsigned_polynomials::<T>(),
            exhaustive_positive_primitive_ints::<T>(),
        )
        .filter(|(p, q, m)| p.mod_is_reduced(m) && q.mod_is_reduced(m)),
    )
}

pub fn exhaustive_unsigned_polynomial_unsigned_polynomial_unsigned_triple_gen_var_3()
-> It<(UnsignedPolynomial<u64>, UnsignedPolynomial<u64>, u64)> {
    Box::new(exhaustive_triples_xxy(
        exhaustive_unsigned_polynomials(),
        primitive_int_increasing_inclusive_range(0, 19),
    ))
}

pub fn exhaustive_unsigned_polynomial_unsigned_polynomial_unsigned_triple_gen_var_4<
    T: PrimitiveUnsigned,
>() -> It<(UnsignedPolynomial<T>, UnsignedPolynomial<T>, T)> {
    Box::new(
        exhaustive_unsigned_polynomial_unsigned_polynomial_unsigned_triple_gen_var_2::<T>().filter(
            |(_, q, m)| {
                q.coefficients_asc()
                    .last()
                    .is_some_and(|y| y.coprime_with(*m))
            },
        ),
    )
}

pub fn exhaustive_unsigned_polynomial_unsigned_polynomial_unsigned_triple_gen_var_5<
    T: PrimitiveUnsigned,
>() -> It<(UnsignedPolynomial<T>, UnsignedPolynomial<T>, u64)> {
    Box::new(
        exhaustive_unsigned_polynomial_unsigned_polynomial_unsigned_triple_gen_var_1::<T>()
            .filter(|(_, q, _)| q.coefficients_asc().last().is_some_and(|y| y.odd())),
    )
}

pub fn exhaustive_unsigned_polynomial_unsigned_polynomial_unsigned_triple_gen_var_6<
    T: PrimitiveUnsigned,
>() -> It<(UnsignedPolynomial<T>, UnsignedPolynomial<T>, T)> {
    Box::new(
        exhaustive_unsigned_polynomial_unsigned_polynomial_unsigned_triple_gen_var_4::<T>()
            .map(|(p, q, m)| ((&q).mod_mul(&p, m), q, m)),
    )
}

pub fn exhaustive_unsigned_polynomial_unsigned_polynomial_unsigned_triple_gen_var_7<
    T: PrimitiveUnsigned,
>() -> It<(UnsignedPolynomial<T>, UnsignedPolynomial<T>, u64)> {
    Box::new(
        exhaustive_unsigned_polynomial_unsigned_polynomial_unsigned_triple_gen_var_5::<T>()
            .map(|(p, q, pow)| ((&q).mod_power_of_2_mul(&p, pow), q, pow)),
    )
}

pub fn exhaustive_unsigned_polynomial_unsigned_polynomial_unsigned_triple_gen_var_8<
    T: PrimitiveUnsigned,
>() -> It<(UnsignedPolynomial<T>, UnsignedPolynomial<T>, T)> {
    Box::new(
        exhaustive_unsigned_polynomial_unsigned_polynomial_unsigned_triple_gen_var_6::<T>()
            .filter(|(_, q, _)| q.coefficients_asc().len() > 1),
    )
}

pub fn exhaustive_unsigned_polynomial_unsigned_polynomial_unsigned_triple_gen_var_9<
    T: PrimitiveUnsigned,
>() -> It<(UnsignedPolynomial<T>, UnsignedPolynomial<T>, u64)> {
    Box::new(
        exhaustive_unsigned_polynomial_unsigned_polynomial_unsigned_triple_gen_var_7::<T>()
            .filter(|(_, q, _)| q.coefficients_asc().len() > 1),
    )
}

pub fn exhaustive_unsigned_polynomial_unsigned_polynomial_unsigned_triple_gen_var_10<
    T: PrimitiveUnsigned + IsPrime,
>() -> It<(UnsignedPolynomial<T>, UnsignedPolynomial<T>, T)> {
    Box::new(
        exhaustive_triples_xxy(
            exhaustive_unsigned_polynomials::<T>(),
            exhaustive_unsigned_gen_var_28::<T>(),
        )
        .filter(|(p, q, m)| p.mod_is_reduced(m) && q.mod_is_reduced(m)),
    )
}

pub fn exhaustive_unsigned_polynomial_pair_unsigned_unsigned_quadruple_gen_var_1<
    T: PrimitiveUnsigned,
>() -> It<(UnsignedPolynomial<T>, UnsignedPolynomial<T>, u64, u64)> {
    Box::new(
        exhaustive_quadruples_xxyz(
            exhaustive_unsigned_polynomials::<T>(),
            primitive_int_increasing_inclusive_range(0, 19),
            primitive_int_increasing_inclusive_range(0, T::WIDTH),
        )
        .filter(|(p, q, _, pow)| {
            p.mod_power_of_2_is_reduced(*pow) && q.mod_power_of_2_is_reduced(*pow)
        }),
    )
}

pub fn exhaustive_unsigned_polynomial_pair_unsigned_unsigned_quadruple_gen_var_3<
    T: PrimitiveUnsigned,
>() -> It<(UnsignedPolynomial<T>, UnsignedPolynomial<T>, u64, u64)> {
    Box::new(
        exhaustive_quadruples_xxyz(
            exhaustive_unsigned_polynomials::<T>(),
            primitive_int_increasing_inclusive_range(0, 19),
            primitive_int_increasing_inclusive_range(0, T::WIDTH),
        )
        .map(|(p, q, len, pow)| (p, q.mul_power_of_x(1), len, pow))
        .filter(|(p, q, _, pow)| {
            p.mod_power_of_2_is_reduced(*pow) && q.mod_power_of_2_is_reduced(*pow)
        }),
    )
}

pub fn exhaustive_unsigned_polynomial_pair_unsigned_unsigned_quadruple_gen_var_4<
    T: PrimitiveUnsigned,
>() -> It<(UnsignedPolynomial<T>, UnsignedPolynomial<T>, u64, u64)> {
    Box::new(
        exhaustive_quadruples_xxyz(
            exhaustive_unsigned_polynomials::<T>(),
            primitive_int_increasing_inclusive_range(0, 1000),
            primitive_int_increasing_inclusive_range(0, T::WIDTH),
        )
        .map(|(p, q, len, pow)| (p, q.mul_power_of_x(1), len, pow))
        .filter(|(p, q, _, pow)| {
            p.mod_power_of_2_is_reduced(*pow) && q.mod_power_of_2_is_reduced(*pow)
        }),
    )
}

pub fn exhaustive_unsigned_polynomial_pair_unsigned_unsigned_quadruple_gen_var_2<
    T: PrimitiveUnsigned,
>() -> It<(UnsignedPolynomial<T>, UnsignedPolynomial<T>, u64, T)> {
    Box::new(
        exhaustive_quadruples_xxyz(
            exhaustive_unsigned_polynomials::<T>(),
            primitive_int_increasing_inclusive_range(0, 19),
            exhaustive_positive_primitive_ints::<T>(),
        )
        .filter(|(p, q, _, m)| p.mod_is_reduced(m) && q.mod_is_reduced(m)),
    )
}

pub fn exhaustive_unsigned_polynomial_pair_unsigned_unsigned_quadruple_gen_var_5<
    T: PrimitiveUnsigned,
>() -> It<(UnsignedPolynomial<T>, UnsignedPolynomial<T>, u64, T)> {
    Box::new(
        exhaustive_quadruples_xxyz(
            exhaustive_unsigned_polynomials::<T>(),
            primitive_int_increasing_inclusive_range(0, 19),
            exhaustive_positive_primitive_ints::<T>(),
        )
        .map(|(p, q, len, m)| (p, q.mul_power_of_x(1), len, m))
        .filter(|(p, q, _, m)| p.mod_is_reduced(m) && q.mod_is_reduced(m)),
    )
}

pub fn exhaustive_unsigned_polynomial_pair_unsigned_unsigned_quadruple_gen_var_6<
    T: PrimitiveUnsigned,
>() -> It<(UnsignedPolynomial<T>, UnsignedPolynomial<T>, u64, T)> {
    Box::new(
        exhaustive_quadruples_xxyz(
            exhaustive_unsigned_polynomials::<T>(),
            primitive_int_increasing_inclusive_range(0, 1000),
            exhaustive_positive_primitive_ints::<T>(),
        )
        .map(|(p, q, len, m)| (p, q.mul_power_of_x(1), len, m))
        .filter(|(p, q, _, m)| p.mod_is_reduced(m) && q.mod_is_reduced(m)),
    )
}

pub fn exhaustive_unsigned_polynomial_pair_unsigned_unsigned_quadruple_gen_var_7<
    T: PrimitiveUnsigned,
>() -> It<(UnsignedPolynomial<T>, UnsignedPolynomial<T>, u64, T)> {
    Box::new(
        exhaustive_quadruples_xxyz(
            exhaustive_unsigned_polynomials::<T>(),
            primitive_int_increasing_inclusive_range(0, 19),
            exhaustive_positive_primitive_ints::<T>(),
        )
        .filter(|(p, q, _, m)| {
            p.mod_is_reduced(m) && q.mod_is_reduced(m) && q.coefficient(0).coprime_with(*m)
        }),
    )
}

pub fn exhaustive_unsigned_polynomial_pair_unsigned_unsigned_quadruple_gen_var_8<
    T: PrimitiveUnsigned,
>() -> It<(UnsignedPolynomial<T>, UnsignedPolynomial<T>, u64, u64)> {
    Box::new(
        exhaustive_quadruples_xxyz(
            exhaustive_unsigned_polynomials::<T>(),
            primitive_int_increasing_inclusive_range(0, 19),
            primitive_int_increasing_inclusive_range(0, T::WIDTH),
        )
        .filter(|(p, q, _, pow)| {
            p.mod_power_of_2_is_reduced(*pow)
                && q.mod_power_of_2_is_reduced(*pow)
                && (*pow == 0 || q.coefficient(0).odd())
        }),
    )
}

pub fn exhaustive_unsigned_polynomial_pair_unsigned_unsigned_quadruple_gen_var_9<
    T: PrimitiveUnsigned,
>() -> It<(UnsignedPolynomial<T>, UnsignedPolynomial<T>, u64, T)> {
    Box::new(
        exhaustive_quadruples_xxyz(
            exhaustive_unsigned_polynomials::<T>(),
            primitive_int_increasing_inclusive_range(0, 1000),
            exhaustive_positive_primitive_ints::<T>(),
        )
        .filter(|(p, q, _, m)| {
            p.mod_is_reduced(m) && q.mod_is_reduced(m) && q.coefficient(0).coprime_with(*m)
        }),
    )
}

pub fn exhaustive_unsigned_polynomial_pair_unsigned_unsigned_quadruple_gen_var_10<
    T: PrimitiveUnsigned,
>() -> It<(UnsignedPolynomial<T>, UnsignedPolynomial<T>, u64, u64)> {
    Box::new(
        exhaustive_quadruples_xxyz(
            exhaustive_unsigned_polynomials::<T>(),
            primitive_int_increasing_inclusive_range(0, 1000),
            primitive_int_increasing_inclusive_range(0, T::WIDTH),
        )
        .filter(|(p, q, _, pow)| {
            p.mod_power_of_2_is_reduced(*pow)
                && q.mod_power_of_2_is_reduced(*pow)
                && (*pow == 0 || q.coefficient(0).odd())
        }),
    )
}

pub fn exhaustive_unsigned_polynomial_unsigned_unsigned_triple_gen_var_2<T: PrimitiveUnsigned>()
-> It<(UnsignedPolynomial<T>, T, T)> {
    Box::new(
        exhaustive_triples(
            exhaustive_unsigned_polynomials::<T>(),
            exhaustive_unsigneds::<T>(),
            exhaustive_positive_primitive_ints::<T>(),
        )
        .filter(|(p, x, m)| p.mod_is_reduced(m) && x < m),
    )
}

pub fn exhaustive_unsigned_polynomial_unsigned_unsigned_triple_gen_var_12<T: PrimitiveUnsigned>()
-> It<(UnsignedPolynomial<T>, T, T)> {
    Box::new(
        exhaustive_triples(
            exhaustive_unsigned_polynomials_min_degree::<T>(50),
            exhaustive_unsigneds::<T>(),
            exhaustive_positive_primitive_ints::<T>(),
        )
        .filter(|(p, x, m)| p.mod_is_reduced(m) && x < m),
    )
}

pub fn exhaustive_unsigned_polynomial_unsigned_unsigned_triple_gen_var_13<T: PrimitiveUnsigned>()
-> It<(UnsignedPolynomial<T>, T, T)> {
    Box::new(
        exhaustive_triples(
            exhaustive_unsigned_polynomials::<T>(),
            primitive_int_increasing_inclusive_range(T::ZERO, T::exact_from(3u8)),
            exhaustive_positive_primitive_ints::<T>(),
        )
        .filter(|(p, x, m)| p.mod_is_reduced(m) && x < m),
    )
}

pub fn exhaustive_unsigned_polynomial_unsigned_unsigned_unsigned_quadruple_gen_var_5<
    T: PrimitiveUnsigned,
>() -> It<(UnsignedPolynomial<T>, T, T, T)> {
    Box::new(
        exhaustive_quadruples_xyyz(
            exhaustive_unsigned_polynomials::<T>(),
            exhaustive_unsigneds::<T>(),
            exhaustive_positive_primitive_ints::<T>(),
        )
        .filter(|(p, x, y, m)| p.mod_is_reduced(m) && x < m && y < m),
    )
}

pub fn exhaustive_unsigned_polynomial_unsigned_unsigned_triple_gen_var_4<
    T: PrimitiveUnsigned,
    U: PrimitiveUnsigned,
>() -> It<(UnsignedPolynomial<T>, U, T)> {
    Box::new(
        exhaustive_triples(
            exhaustive_unsigned_polynomials::<T>(),
            primitive_int_increasing_inclusive_range(U::ZERO, U::saturating_from(u64::MAX)),
            exhaustive_positive_primitive_ints::<T>(),
        )
        .filter(|(p, _, m)| p.mod_is_reduced(m)),
    )
}

pub fn exhaustive_unsigned_polynomial_unsigned_unsigned_triple_gen_var_5<T: PrimitiveUnsigned>()
-> It<(UnsignedPolynomial<T>, u64, T)> {
    Box::new(
        exhaustive_triples(
            exhaustive_unsigned_polynomials::<T>(),
            primitive_int_increasing_inclusive_range(0, 7),
            exhaustive_positive_primitive_ints::<T>(),
        )
        .filter(|(p, _, m)| p.mod_is_reduced(m)),
    )
}

pub fn exhaustive_unsigned_polynomial_unsigned_unsigned_triple_gen_var_6<T: PrimitiveUnsigned>()
-> It<(UnsignedPolynomial<T>, u64, u64)> {
    Box::new(
        exhaustive_triples(
            exhaustive_unsigned_polynomials::<T>(),
            primitive_int_increasing_inclusive_range(0, 7),
            primitive_int_increasing_inclusive_range(0, T::WIDTH),
        )
        .filter(|(p, _, pow)| p.mod_power_of_2_is_reduced(*pow)),
    )
}

pub fn exhaustive_unsigned_polynomial_unsigned_vec_unsigned_triple_gen_var_1<
    T: PrimitiveUnsigned,
>() -> It<(UnsignedPolynomial<T>, Vec<T>, T)> {
    Box::new(
        exhaustive_triples(
            exhaustive_unsigned_polynomials::<T>(),
            exhaustive_vecs(exhaustive_unsigneds::<T>()),
            exhaustive_positive_primitive_ints::<T>(),
        )
        .filter(|(p, xs, m)| p.mod_is_reduced(m) && xs.iter().all(|x| x < m)),
    )
}

pub fn exhaustive_unsigned_polynomial_unsigned_vec_unsigned_triple_gen_var_2<
    T: PrimitiveUnsigned,
>() -> It<(UnsignedPolynomial<T>, Vec<T>, u64)> {
    Box::new(
        exhaustive_triples(
            exhaustive_unsigned_polynomials::<T>(),
            exhaustive_vecs(exhaustive_unsigneds::<T>()),
            primitive_int_increasing_inclusive_range(0, T::WIDTH),
        )
        .filter(|(p, xs, pow)| {
            p.mod_power_of_2_is_reduced(*pow) && xs.iter().all(|x| x.significant_bits() <= *pow)
        }),
    )
}

pub fn exhaustive_unsigned_polynomial_unsigned_unsigned_unsigned_quadruple_gen_var_1<
    T: PrimitiveUnsigned,
>() -> It<(UnsignedPolynomial<T>, T, u64, T)> {
    Box::new(
        exhaustive_quadruples(
            exhaustive_unsigned_polynomials::<T>(),
            exhaustive_unsigneds::<T>(),
            exhaustive_unsigneds::<u64>(),
            exhaustive_positive_primitive_ints::<T>(),
        )
        .filter(|(p, q, _, m)| p.mod_is_reduced(m) && q < m),
    )
}

// -- UnsignedVector<u64> --

pub fn exhaustive_unsigned_matrix_gen() -> It<UnsignedMatrix<u64>> {
    Box::new(exhaustive_unsigned_matrices())
}

// Each matrix paired with each pair of its column indices. A matrix has finitely many, so this
// reaches every triple exactly once.
pub fn exhaustive_unsigned_matrix_unsigned_unsigned_triple_gen_var_7()
-> It<(UnsignedMatrix<u64>, u64, u64)> {
    Box::new(exhaustive_unsigned_matrix_gen().flat_map(|m| {
        let n = m.width();
        let pairs: Vec<(u64, u64)> = (0..n).flat_map(|i| (0..n).map(move |j| (i, j))).collect();
        pairs.into_iter().map(move |(i, j)| (m.clone(), i, j))
    }))
}

// Each matrix paired with each pair of its row indices. A matrix has finitely many, so this reaches
// every triple exactly once.
pub fn exhaustive_unsigned_matrix_unsigned_unsigned_triple_gen_var_6()
-> It<(UnsignedMatrix<u64>, u64, u64)> {
    Box::new(exhaustive_unsigned_matrix_gen().flat_map(|m| {
        let n = m.height();
        let pairs: Vec<(u64, u64)> = (0..n).flat_map(|i| (0..n).map(move |j| (i, j))).collect();
        pairs.into_iter().map(move |(i, j)| (m.clone(), i, j))
    }))
}

// Each matrix paired with each of its windows. A matrix has finitely many, so this reaches every
// tuple exactly once.
pub fn exhaustive_unsigned_matrix_unsigned_unsigned_unsigned_unsigned_quintuple_gen_var_1()
-> It<(UnsignedMatrix<u64>, u64, u64, u64, u64)> {
    Box::new(exhaustive_unsigned_matrix_gen().flat_map(|m| {
        exhaustive_window_bounds(m.height(), m.width())
            .map(move |(r1, r2, c1, c2)| (m.clone(), r1, r2, c1, c2))
    }))
}

// Each pair of matrices with each position at which the second fits in the first. A pair has
// finitely many, so this reaches every tuple exactly once.
pub fn exhaustive_unsigned_matrix_unsigned_matrix_unsigned_unsigned_quadruple_gen_var_1()
-> It<(UnsignedMatrix<u64>, UnsignedMatrix<u64>, u64, u64)> {
    Box::new(exhaustive_unsigned_matrix_pair_gen().flat_map(|(m, w)| {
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

// Every window of a matrix with the given height and width, as `(r1, r2, c1, c2)` with `r1 <= r2 <=
// height` and `c1 <= c2 <= width`, each exactly once.
pub fn exhaustive_window_bounds(height: u64, width: u64) -> It<(u64, u64, u64, u64)> {
    let mut bounds = Vec::new();
    for r1 in 0..=height {
        for r2 in r1..=height {
            for c1 in 0..=width {
                for c2 in c1..=width {
                    bounds.push((r1, r2, c1, c2));
                }
            }
        }
    }
    Box::new(bounds.into_iter())
}

pub fn exhaustive_unsigned_matrix_unsigned_pair_gen() -> It<(UnsignedMatrix<u64>, u64)> {
    Box::new(exhaustive_pairs_big_tiny(
        exhaustive_unsigned_matrices(),
        primitive_int_increasing_inclusive_range(0, 19),
    ))
}

pub fn exhaustive_unsigned_matrix_unsigned_pair_gen_var_1() -> It<(UnsignedMatrix<u64>, u64)> {
    Box::new(exhaustive_pairs(
        exhaustive_unsigned_matrices(),
        exhaustive_positive_primitive_ints(),
    ))
}

pub fn exhaustive_unsigned_matrix_unsigned_pair_gen_var_6() -> It<(UnsignedMatrix<u64>, u64)> {
    Box::new(exhaustive_pairs(
        exhaustive_unsigned_matrices(),
        exhaustive_unsigneds(),
    ))
}

pub fn exhaustive_unsigned_matrix_gen_var_1() -> It<UnsignedMatrix<u64>> {
    Box::new(exhaustive_unsigned_square_matrices())
}

pub fn exhaustive_unsigned_matrix_pair_gen() -> It<(UnsignedMatrix<u64>, UnsignedMatrix<u64>)> {
    Box::new(exhaustive_pairs_from_single(
        exhaustive_unsigned_matrix_gen(),
    ))
}

// Pairs of matrices of the same width: every triple of two heights and a width, and for each triple
// every pair of matrices of those shapes.
pub fn exhaustive_unsigned_matrix_pair_gen_var_1() -> It<(UnsignedMatrix<u64>, UnsignedMatrix<u64>)>
{
    fn ys((h1, h2, width): (u64, u64, u64)) -> It<(UnsignedMatrix<u64>, UnsignedMatrix<u64>)> {
        Box::new(exhaustive_pairs(
            exhaustive_unsigned_matrices_with_dimensions::<u64>(h1, width),
            exhaustive_unsigned_matrices_with_dimensions::<u64>(h2, width),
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

// Pairs of matrices of the same height: every triple of a height and two widths, and for each
// triple every pair of matrices of those shapes.
pub fn exhaustive_unsigned_matrix_pair_gen_var_2() -> It<(UnsignedMatrix<u64>, UnsignedMatrix<u64>)>
{
    fn ys((height, w1, w2): (u64, u64, u64)) -> It<(UnsignedMatrix<u64>, UnsignedMatrix<u64>)> {
        Box::new(exhaustive_pairs(
            exhaustive_unsigned_matrices_with_dimensions::<u64>(height, w1),
            exhaustive_unsigned_matrices_with_dimensions::<u64>(height, w2),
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

pub fn exhaustive_unsigned_matrix_triple_gen() -> It<(
    UnsignedMatrix<u64>,
    UnsignedMatrix<u64>,
    UnsignedMatrix<u64>,
)> {
    Box::new(exhaustive_triples_from_single(
        exhaustive_unsigned_matrix_gen(),
    ))
}

pub fn exhaustive_unsigned_matrix_unsigned_unsigned_triple_gen()
-> It<(UnsignedMatrix<u64>, u64, u64)> {
    Box::new(
        exhaustive_pairs(
            exhaustive_unsigned_matrix_gen(),
            exhaustive_pairs_from_single(exhaustive_unsigneds::<u64>()),
        )
        .map(|(m, (i, j))| (m, i, j)),
    )
}

// Each matrix paired with each of its positions. A matrix has finitely many, so this reaches every
// triple, and no index is reduced from an arbitrary integer.
pub fn exhaustive_unsigned_matrix_unsigned_unsigned_triple_gen_var_1()
-> It<(UnsignedMatrix<u64>, usize, usize)> {
    Box::new(exhaustive_unsigned_matrix_gen().flat_map(unsigned_matrix_positions))
}

// Each matrix paired with each of its row indices. A matrix has finitely many, so this reaches
// every pair, and no index is reduced from an arbitrary integer.
pub fn exhaustive_unsigned_matrix_unsigned_pair_gen_var_2() -> It<(UnsignedMatrix<u64>, u64)> {
    Box::new(
        exhaustive_unsigned_matrix_gen().flat_map(|m| (0..m.height()).map(move |i| (m.clone(), i))),
    )
}

// Each matrix paired with each of its column indices. A matrix has finitely many, so this reaches
// every pair, and no index is reduced from an arbitrary integer.
pub fn exhaustive_unsigned_matrix_unsigned_pair_gen_var_3() -> It<(UnsignedMatrix<u64>, u64)> {
    Box::new(
        exhaustive_unsigned_matrix_gen().flat_map(|m| (0..m.width()).map(move |i| (m.clone(), i))),
    )
}

pub fn exhaustive_unsigned_matrix_unsigned_pair_gen_var_4() -> It<(UnsignedMatrix<u64>, u64)> {
    fn ys(((height, width), pow): ((u64, u64), u64)) -> It<UnsignedMatrix<u64>> {
        Box::new(exhaustive_unsigned_matrices_with_dimensions_from_iterator(
            height,
            width,
            residues_mod_power_of_2::<u64>(pow),
        ))
    }
    Box::new(
        exhaustive_dependent_pairs_from_fn(
            Box::new(exhaustive_pairs(
                exhaustive_pairs_from_single(exhaustive_unsigneds::<u64>()),
                primitive_int_increasing_inclusive_range(0, u64::WIDTH),
            )),
            ys,
        )
        .map(|((_, pow), m)| (m, pow)),
    )
}

pub fn exhaustive_unsigned_matrix_unsigned_pair_gen_var_18() -> It<(UnsignedMatrix<u64>, u64)> {
    Box::new(
        exhaustive_unsigned_matrix_unsigned_pair_gen_var_4()
            .filter(|(a, _)| a.width() == a.height() + 1),
    )
}

pub fn exhaustive_unsigned_matrix_unsigned_pair_gen_var_7() -> It<(UnsignedMatrix<u64>, u64)> {
    fn ys((size, pow): (u64, u64)) -> It<UnsignedMatrix<u64>> {
        Box::new(exhaustive_unsigned_matrices_with_dimensions_from_iterator(
            size,
            size,
            residues_mod_power_of_2::<u64>(pow),
        ))
    }
    Box::new(
        exhaustive_dependent_pairs_from_fn(
            Box::new(exhaustive_pairs(
                exhaustive_unsigneds::<u64>(),
                primitive_int_increasing_inclusive_range(0, u64::WIDTH),
            )),
            ys,
        )
        .map(|((_, pow), m)| (m, pow)),
    )
}

pub fn exhaustive_unsigned_matrix_unsigned_pair_gen_var_16() -> It<(UnsignedMatrix<u64>, u64)> {
    Box::new(exhaustive_unsigned_matrix_unsigned_pair_gen_var_7().filter(|(a, _)| a.height() <= 8))
}

pub fn exhaustive_unsigned_matrix_unsigned_unsigned_unsigned_quadruple_gen_var_4()
-> It<(UnsignedMatrix<u64>, u64, u64, u64)> {
    Box::new(
        exhaustive_unsigned_matrix_unsigned_pair_gen_var_7()
            .flat_map(|(a, x)| square_matrix_positions_with(a, x)),
    )
}

// A square matrix with its elements less than 2 to the power of a `u64` no greater than 64, an
// exponent, and the `u64`.
pub fn exhaustive_unsigned_matrix_unsigned_unsigned_triple_gen_var_8()
-> It<(UnsignedMatrix<u64>, u64, u64)> {
    Box::new(
        exhaustive_pairs(
            exhaustive_unsigned_matrix_unsigned_pair_gen_var_7(),
            exhaustive_unsigneds::<u64>(),
        )
        .map(|((a, pow), exp)| (a, exp, pow)),
    )
}

// A square matrix with its elements less than a positive `u64`, an exponent, and the `u64`.
pub fn exhaustive_unsigned_matrix_unsigned_unsigned_triple_gen_var_9()
-> It<(UnsignedMatrix<u64>, u64, u64)> {
    Box::new(
        exhaustive_pairs(
            exhaustive_unsigned_matrix_unsigned_pair_gen_var_8(),
            exhaustive_unsigneds::<u64>(),
        )
        .map(|((a, m), exp)| (a, exp, m)),
    )
}

pub fn exhaustive_unsigned_matrix_unsigned_pair_gen_var_5() -> It<(UnsignedMatrix<u64>, u64)> {
    fn ys(((height, width), m): ((u64, u64), u64)) -> It<UnsignedMatrix<u64>> {
        Box::new(exhaustive_unsigned_matrices_with_dimensions_from_iterator(
            height,
            width,
            residues_mod(m),
        ))
    }
    Box::new(
        exhaustive_dependent_pairs_from_fn(
            Box::new(exhaustive_pairs(
                exhaustive_pairs_from_single(exhaustive_unsigneds::<u64>()),
                exhaustive_positive_primitive_ints::<u64>(),
            )),
            ys,
        )
        .map(|((_, m), a)| (a, m)),
    )
}

pub fn exhaustive_unsigned_matrix_unsigned_pair_gen_var_17() -> It<(UnsignedMatrix<u64>, u64)> {
    Box::new(
        exhaustive_unsigned_matrix_unsigned_pair_gen_var_5()
            .filter(|(a, _)| a.width() == a.height() + 1),
    )
}

pub fn exhaustive_unsigned_matrix_unsigned_pair_gen_var_8() -> It<(UnsignedMatrix<u64>, u64)> {
    fn ys((size, m): (u64, u64)) -> It<UnsignedMatrix<u64>> {
        Box::new(exhaustive_unsigned_matrices_with_dimensions_from_iterator(
            size,
            size,
            residues_mod(m),
        ))
    }
    Box::new(
        exhaustive_dependent_pairs_from_fn(
            Box::new(exhaustive_pairs(
                exhaustive_unsigneds::<u64>(),
                exhaustive_positive_primitive_ints::<u64>(),
            )),
            ys,
        )
        .map(|((_, m), a)| (a, m)),
    )
}

pub fn exhaustive_unsigned_matrix_unsigned_pair_gen_var_15() -> It<(UnsignedMatrix<u64>, u64)> {
    Box::new(exhaustive_unsigned_matrix_unsigned_pair_gen_var_8().filter(|(a, _)| a.height() <= 8))
}

pub fn exhaustive_unsigned_matrix_unsigned_unsigned_unsigned_quadruple_gen_var_3()
-> It<(UnsignedMatrix<u64>, u64, u64, u64)> {
    Box::new(
        exhaustive_unsigned_matrix_unsigned_pair_gen_var_8()
            .flat_map(|(a, x)| square_matrix_positions_with(a, x)),
    )
}

// A matrix, a vector whose dimension is the height of the matrix, both reduced modulo 2^pow, and
// pow.
pub fn exhaustive_unsigned_matrix_unsigned_vector_unsigned_triple_gen_var_2()
-> It<(UnsignedMatrix<u64>, UnsignedVector<u64>, u64)> {
    fn ys(
        ((height, width), pow): ((u64, u64), u64),
    ) -> It<(UnsignedMatrix<u64>, UnsignedVector<u64>)> {
        Box::new(exhaustive_pairs(
            exhaustive_unsigned_matrices_with_dimensions_from_iterator(
                height,
                width,
                residues_mod_power_of_2::<u64>(pow),
            ),
            exhaustive_unsigned_vectors_with_dimension_from_iterator(
                height,
                residues_mod_power_of_2::<u64>(pow),
            ),
        ))
    }
    Box::new(
        exhaustive_dependent_pairs_from_fn(
            Box::new(exhaustive_pairs(
                exhaustive_pairs_from_single(exhaustive_unsigneds::<u64>()),
                primitive_int_increasing_inclusive_range(0, u64::WIDTH),
            )),
            ys,
        )
        .map(|((_, pow), (a, v))| (a, v, pow)),
    )
}

// A matrix, a vector whose dimension is the height of the matrix, both reduced modulo m, and a
// positive m.
pub fn exhaustive_unsigned_matrix_unsigned_vector_unsigned_triple_gen_var_4()
-> It<(UnsignedMatrix<u64>, UnsignedVector<u64>, u64)> {
    fn ys(
        ((height, width), m): ((u64, u64), u64),
    ) -> It<(UnsignedMatrix<u64>, UnsignedVector<u64>)> {
        Box::new(exhaustive_pairs(
            exhaustive_unsigned_matrices_with_dimensions_from_iterator(
                height,
                width,
                residues_mod(m),
            ),
            exhaustive_unsigned_vectors_with_dimension_from_iterator(height, residues_mod(m)),
        ))
    }
    Box::new(
        exhaustive_dependent_pairs_from_fn(
            Box::new(exhaustive_pairs(
                exhaustive_pairs_from_single(exhaustive_unsigneds::<u64>()),
                exhaustive_positive_primitive_ints::<u64>(),
            )),
            ys,
        )
        .map(|((_, m), (a, v))| (a, v, m)),
    )
}

// A matrix, a vector whose dimension is the width of the matrix, both reduced modulo 2^pow, and
// pow.
pub fn exhaustive_unsigned_matrix_unsigned_vector_unsigned_triple_gen_var_1()
-> It<(UnsignedMatrix<u64>, UnsignedVector<u64>, u64)> {
    fn ys(
        ((height, width), pow): ((u64, u64), u64),
    ) -> It<(UnsignedMatrix<u64>, UnsignedVector<u64>)> {
        Box::new(exhaustive_pairs(
            exhaustive_unsigned_matrices_with_dimensions_from_iterator(
                height,
                width,
                residues_mod_power_of_2::<u64>(pow),
            ),
            exhaustive_unsigned_vectors_with_dimension_from_iterator(
                width,
                residues_mod_power_of_2::<u64>(pow),
            ),
        ))
    }
    Box::new(
        exhaustive_dependent_pairs_from_fn(
            Box::new(exhaustive_pairs(
                exhaustive_pairs_from_single(exhaustive_unsigneds::<u64>()),
                primitive_int_increasing_inclusive_range(0, u64::WIDTH),
            )),
            ys,
        )
        .map(|((_, pow), (a, v))| (a, v, pow)),
    )
}

// A matrix, a vector whose dimension is the width of the matrix, both reduced modulo m, and a
// positive m.
pub fn exhaustive_unsigned_matrix_unsigned_vector_unsigned_triple_gen_var_3()
-> It<(UnsignedMatrix<u64>, UnsignedVector<u64>, u64)> {
    fn ys(
        ((height, width), m): ((u64, u64), u64),
    ) -> It<(UnsignedMatrix<u64>, UnsignedVector<u64>)> {
        Box::new(exhaustive_pairs(
            exhaustive_unsigned_matrices_with_dimensions_from_iterator(
                height,
                width,
                residues_mod(m),
            ),
            exhaustive_unsigned_vectors_with_dimension_from_iterator(width, residues_mod(m)),
        ))
    }
    Box::new(
        exhaustive_dependent_pairs_from_fn(
            Box::new(exhaustive_pairs(
                exhaustive_pairs_from_single(exhaustive_unsigneds::<u64>()),
                exhaustive_positive_primitive_ints::<u64>(),
            )),
            ys,
        )
        .map(|((_, m), (a, v))| (a, v, m)),
    )
}

// A matrix and a scalar, both reduced modulo 2^pow, and pow.
pub fn exhaustive_unsigned_matrix_unsigned_unsigned_triple_gen_var_2()
-> It<(UnsignedMatrix<u64>, u64, u64)> {
    fn ys(((height, width), pow): ((u64, u64), u64)) -> It<(UnsignedMatrix<u64>, u64)> {
        Box::new(exhaustive_pairs(
            exhaustive_unsigned_matrices_with_dimensions_from_iterator(
                height,
                width,
                residues_mod_power_of_2::<u64>(pow),
            ),
            residues_mod_power_of_2::<u64>(pow),
        ))
    }
    Box::new(
        exhaustive_dependent_pairs_from_fn(
            Box::new(exhaustive_pairs(
                exhaustive_pairs_from_single(exhaustive_unsigneds::<u64>()),
                primitive_int_increasing_inclusive_range(0, u64::WIDTH),
            )),
            ys,
        )
        .map(|((_, pow), (a, c))| (a, c, pow)),
    )
}

// A matrix and a scalar, both reduced modulo a positive m, and m.
pub fn exhaustive_unsigned_matrix_unsigned_unsigned_triple_gen_var_3()
-> It<(UnsignedMatrix<u64>, u64, u64)> {
    fn ys(((height, width), m): ((u64, u64), u64)) -> It<(UnsignedMatrix<u64>, u64)> {
        Box::new(exhaustive_pairs(
            exhaustive_unsigned_matrices_with_dimensions_from_iterator(
                height,
                width,
                residues_mod(m),
            ),
            residues_mod(m),
        ))
    }
    Box::new(
        exhaustive_dependent_pairs_from_fn(
            Box::new(exhaustive_pairs(
                exhaustive_pairs_from_single(exhaustive_unsigneds::<u64>()),
                exhaustive_positive_primitive_ints::<u64>(),
            )),
            ys,
        )
        .map(|((_, m), (a, c))| (a, c, m)),
    )
}

pub fn exhaustive_unsigned_matrix_unsigned_unsigned_triple_gen_var_4<
    T: PrimitiveUnsigned,
    U: PrimitiveUnsigned,
>() -> It<(UnsignedMatrix<T>, U, u64)> {
    fn ys<T: PrimitiveUnsigned, U: PrimitiveUnsigned>(
        ((height, width), pow): ((u64, u64), u64),
    ) -> It<(UnsignedMatrix<T>, U)> {
        Box::new(exhaustive_pairs(
            exhaustive_unsigned_matrices_with_dimensions_from_iterator(
                height,
                width,
                residues_mod_power_of_2::<T>(pow),
            ),
            primitive_int_increasing_inclusive_range(U::ZERO, U::exact_from(T::WIDTH + 1)),
        ))
    }
    Box::new(
        exhaustive_dependent_pairs_from_fn(
            Box::new(exhaustive_pairs(
                exhaustive_pairs_from_single(exhaustive_unsigneds::<u64>()),
                primitive_int_increasing_inclusive_range(0, T::WIDTH),
            )),
            ys::<T, U>,
        )
        .map(|((_, pow), (a, u))| (a, u, pow)),
    )
}

pub fn exhaustive_unsigned_matrix_unsigned_unsigned_triple_gen_var_5<
    T: PrimitiveUnsigned,
    U: PrimitiveUnsigned,
>() -> It<(UnsignedMatrix<T>, U, T)> {
    fn ys<T: PrimitiveUnsigned, U: PrimitiveUnsigned>(
        ((height, width), m): ((u64, u64), T),
    ) -> It<(UnsignedMatrix<T>, U)> {
        Box::new(exhaustive_pairs_custom_output(
            exhaustive_unsigned_matrices_with_dimensions_from_iterator(
                height,
                width,
                residues_mod(m),
            ),
            exhaustive_unsigneds::<U>(),
            BitDistributorOutputType::normal(1),
            BitDistributorOutputType::tiny(),
        ))
    }
    Box::new(
        exhaustive_dependent_pairs_from_fn(
            Box::new(exhaustive_pairs(
                exhaustive_pairs_from_single(exhaustive_unsigneds::<u64>()),
                exhaustive_positive_primitive_ints::<T>(),
            )),
            ys::<T, U>,
        )
        .map(|((_, m), (a, u))| (a, u, m)),
    )
}

// Pairs of matrices of the same shape, with their elements reduced modulo 2^pow, and pow.
pub fn exhaustive_unsigned_matrix_unsigned_matrix_unsigned_triple_gen_var_1()
-> It<(UnsignedMatrix<u64>, UnsignedMatrix<u64>, u64)> {
    fn ys(
        ((height, width), pow): ((u64, u64), u64),
    ) -> It<(UnsignedMatrix<u64>, UnsignedMatrix<u64>)> {
        Box::new(exhaustive_pairs_from_single(
            exhaustive_unsigned_matrices_with_dimensions_from_iterator(
                height,
                width,
                residues_mod_power_of_2::<u64>(pow),
            ),
        ))
    }
    Box::new(
        exhaustive_dependent_pairs_from_fn(
            Box::new(exhaustive_pairs(
                exhaustive_pairs_from_single(exhaustive_unsigneds::<u64>()),
                primitive_int_increasing_inclusive_range(0, u64::WIDTH),
            )),
            ys,
        )
        .map(|((_, pow), (a, b))| (a, b, pow)),
    )
}

// Triples of matrices of the same shape, with their elements reduced modulo 2^pow, and pow.
pub fn exhaustive_unsigned_matrix_unsigned_matrix_unsigned_matrix_unsigned_quadruple_gen_var_1()
-> It<(
    UnsignedMatrix<u64>,
    UnsignedMatrix<u64>,
    UnsignedMatrix<u64>,
    u64,
)> {
    fn ys(
        ((height, width), pow): ((u64, u64), u64),
    ) -> It<(
        UnsignedMatrix<u64>,
        UnsignedMatrix<u64>,
        UnsignedMatrix<u64>,
    )> {
        Box::new(exhaustive_triples_from_single(
            exhaustive_unsigned_matrices_with_dimensions_from_iterator(
                height,
                width,
                residues_mod_power_of_2::<u64>(pow),
            ),
        ))
    }
    Box::new(
        exhaustive_dependent_pairs_from_fn(
            Box::new(exhaustive_pairs(
                exhaustive_pairs_from_single(exhaustive_unsigneds::<u64>()),
                primitive_int_increasing_inclusive_range(0, u64::WIDTH),
            )),
            ys,
        )
        .map(|((_, pow), (a, b, c))| (a, b, c, pow)),
    )
}

// Pairs of matrices of the same shape, with their elements less than m, and m.
pub fn exhaustive_unsigned_matrix_unsigned_matrix_unsigned_triple_gen_var_2()
-> It<(UnsignedMatrix<u64>, UnsignedMatrix<u64>, u64)> {
    fn ys(
        ((height, width), m): ((u64, u64), u64),
    ) -> It<(UnsignedMatrix<u64>, UnsignedMatrix<u64>)> {
        Box::new(exhaustive_pairs_from_single(
            exhaustive_unsigned_matrices_with_dimensions_from_iterator(
                height,
                width,
                residues_mod(m),
            ),
        ))
    }
    Box::new(
        exhaustive_dependent_pairs_from_fn(
            Box::new(exhaustive_pairs(
                exhaustive_pairs_from_single(exhaustive_unsigneds::<u64>()),
                exhaustive_positive_primitive_ints::<u64>(),
            )),
            ys,
        )
        .map(|((_, m), (a, b))| (a, b, m)),
    )
}

// Every shape of a product and every positive modulus, and for each every pair of matrices of those
// shapes with reduced elements.
pub fn exhaustive_unsigned_matrix_unsigned_matrix_unsigned_triple_gen_var_3()
-> It<(UnsignedMatrix<u64>, UnsignedMatrix<u64>, u64)> {
    fn ys(
        ((height, inner, width), m): ((u64, u64, u64), u64),
    ) -> It<(UnsignedMatrix<u64>, UnsignedMatrix<u64>)> {
        Box::new(exhaustive_pairs(
            exhaustive_unsigned_matrices_with_dimensions_from_iterator(
                height,
                inner,
                residues_mod(m),
            ),
            exhaustive_unsigned_matrices_with_dimensions_from_iterator(
                inner,
                width,
                residues_mod(m),
            ),
        ))
    }
    Box::new(
        exhaustive_dependent_pairs_from_fn(
            Box::new(exhaustive_pairs(
                exhaustive_triples_from_single(exhaustive_unsigneds::<u64>()),
                exhaustive_positive_primitive_ints::<u64>(),
            )),
            ys,
        )
        .map(|((_, m), (a, b))| (a, b, m)),
    )
}

// Pairs of matrices that can be multiplied, with their elements less than 2 to the power of a `u64`
// no greater than 64, and the `u64`.
pub fn exhaustive_unsigned_matrix_unsigned_matrix_unsigned_triple_gen_var_4()
-> It<(UnsignedMatrix<u64>, UnsignedMatrix<u64>, u64)> {
    fn ys(
        ((height, inner, width), pow): ((u64, u64, u64), u64),
    ) -> It<(UnsignedMatrix<u64>, UnsignedMatrix<u64>)> {
        Box::new(exhaustive_pairs(
            exhaustive_unsigned_matrices_with_dimensions_from_iterator(
                height,
                inner,
                residues_mod_power_of_2::<u64>(pow),
            ),
            exhaustive_unsigned_matrices_with_dimensions_from_iterator(
                inner,
                width,
                residues_mod_power_of_2::<u64>(pow),
            ),
        ))
    }
    Box::new(
        exhaustive_dependent_pairs_from_fn(
            Box::new(exhaustive_pairs(
                exhaustive_triples_from_single(exhaustive_unsigneds::<u64>()),
                primitive_int_increasing_inclusive_range(0, u64::WIDTH),
            )),
            ys,
        )
        .map(|((_, pow), (a, b))| (a, b, pow)),
    )
}

// Two matrices of any shapes, with elements less than 2 to the power of a `u64` no greater than 64,
// and the `u64`.
pub fn exhaustive_unsigned_matrix_unsigned_matrix_unsigned_triple_gen_var_5()
-> It<(UnsignedMatrix<u64>, UnsignedMatrix<u64>, u64)> {
    fn ys(
        (((h1, w1), (h2, w2)), pow): (((u64, u64), (u64, u64)), u64),
    ) -> It<(UnsignedMatrix<u64>, UnsignedMatrix<u64>)> {
        Box::new(exhaustive_pairs(
            exhaustive_unsigned_matrices_with_dimensions_from_iterator(
                h1,
                w1,
                residues_mod_power_of_2::<u64>(pow),
            ),
            exhaustive_unsigned_matrices_with_dimensions_from_iterator(
                h2,
                w2,
                residues_mod_power_of_2::<u64>(pow),
            ),
        ))
    }
    Box::new(
        exhaustive_dependent_pairs_from_fn(
            Box::new(exhaustive_pairs(
                exhaustive_pairs_from_single(exhaustive_pairs_from_single(exhaustive_unsigneds::<
                    u64,
                >())),
                primitive_int_increasing_inclusive_range(0, u64::WIDTH),
            )),
            ys,
        )
        .map(|((_, pow), (a, b))| (a, b, pow)),
    )
}

// Two matrices of any shapes, with elements less than a positive `u64`, and the `u64`.
pub fn exhaustive_unsigned_matrix_unsigned_matrix_unsigned_triple_gen_var_6()
-> It<(UnsignedMatrix<u64>, UnsignedMatrix<u64>, u64)> {
    fn ys(
        (((h1, w1), (h2, w2)), m): (((u64, u64), (u64, u64)), u64),
    ) -> It<(UnsignedMatrix<u64>, UnsignedMatrix<u64>)> {
        Box::new(exhaustive_pairs(
            exhaustive_unsigned_matrices_with_dimensions_from_iterator(h1, w1, residues_mod(m)),
            exhaustive_unsigned_matrices_with_dimensions_from_iterator(h2, w2, residues_mod(m)),
        ))
    }
    Box::new(
        exhaustive_dependent_pairs_from_fn(
            Box::new(exhaustive_pairs(
                exhaustive_pairs_from_single(exhaustive_pairs_from_single(exhaustive_unsigneds::<
                    u64,
                >())),
                exhaustive_positive_primitive_ints::<u64>(),
            )),
            ys,
        )
        .map(|((_, m), (a, b))| (a, b, m)),
    )
}

// Matrices with their elements less than a prime m, and m.
pub fn exhaustive_unsigned_matrix_unsigned_pair_gen_var_10() -> It<(UnsignedMatrix<u64>, u64)> {
    fn ys(((height, width), m): ((u64, u64), u64)) -> It<UnsignedMatrix<u64>> {
        Box::new(exhaustive_unsigned_matrices_with_dimensions_from_iterator(
            height,
            width,
            residues_mod(m),
        ))
    }
    Box::new(
        exhaustive_dependent_pairs_from_fn_balanced(
            Box::new(exhaustive_pairs(
                exhaustive_pairs_from_single(exhaustive_unsigneds::<u64>()),
                exhaustive_unsigned_gen_var_28::<u64>(),
            )),
            ys,
        )
        .map(|((_, m), a)| (a, m)),
    )
}

// Square matrices with their elements less than a positive m, and m.
pub fn exhaustive_unsigned_matrix_unsigned_pair_gen_var_11() -> It<(UnsignedMatrix<u64>, u64)> {
    fn ys((n, m): (u64, u64)) -> It<UnsignedMatrix<u64>> {
        Box::new(exhaustive_unsigned_matrices_with_dimensions_from_iterator(
            n,
            n,
            residues_mod(m),
        ))
    }
    Box::new(
        exhaustive_dependent_pairs_from_fn_balanced(
            Box::new(exhaustive_pairs(
                exhaustive_unsigneds::<u64>(),
                exhaustive_positive_primitive_ints::<u64>(),
            )),
            ys,
        )
        .map(|((_, m), a)| (a, m)),
    )
}

// Square matrices with their elements less than a prime m, and m.
pub fn exhaustive_unsigned_matrix_unsigned_pair_gen_var_12() -> It<(UnsignedMatrix<u64>, u64)> {
    fn ys((n, m): (u64, u64)) -> It<UnsignedMatrix<u64>> {
        Box::new(exhaustive_unsigned_matrices_with_dimensions_from_iterator(
            n,
            n,
            residues_mod(m),
        ))
    }
    Box::new(
        exhaustive_dependent_pairs_from_fn_balanced(
            Box::new(exhaustive_pairs(
                exhaustive_unsigneds::<u64>(),
                exhaustive_unsigned_gen_var_28::<u64>(),
            )),
            ys,
        )
        .map(|((_, m), a)| (a, m)),
    )
}

// The matrices whose elements are the multiples of a positive c that fit in a u64, and c.
pub fn exhaustive_unsigned_matrix_unsigned_pair_gen_var_13() -> It<(UnsignedMatrix<u64>, u64)> {
    fn ys(c: u64) -> It<UnsignedMatrix<u64>> {
        Box::new(exhaustive_unsigned_matrices_from_iterator(
            primitive_int_increasing_inclusive_range(0, u64::MAX / c).map(move |k| k * c),
        ))
    }
    Box::new(
        exhaustive_dependent_pairs_from_fn_balanced(
            Box::new(exhaustive_positive_primitive_ints()),
            ys,
        )
        .map(|(c, a)| (a, c)),
    )
}

pub fn exhaustive_unsigned_matrix_unsigned_pair_gen_var_14<
    T: PrimitiveUnsigned,
    U: PrimitiveUnsigned,
>() -> It<(UnsignedMatrix<T>, U)> {
    Box::new(exhaustive_pairs(
        exhaustive_unsigned_matrices::<T>(),
        primitive_int_increasing_inclusive_range(U::ZERO, U::exact_from(T::WIDTH + 1)),
    ))
}

pub fn exhaustive_unsigned_matrix_unsigned_rounding_mode_triple_gen_var_1<
    T: PrimitiveUnsigned,
    U: PrimitiveUnsigned,
>() -> It<(UnsignedMatrix<T>, U, RoundingMode)> {
    reshape_2_1_to_3(Box::new(
        lex_pairs(
            exhaustive_pairs(
                exhaustive_unsigned_matrices::<T>(),
                primitive_int_increasing_inclusive_range(U::ZERO, U::exact_from(T::WIDTH + 1)),
            ),
            exhaustive_rounding_modes(),
        )
        .filter(|((v, bits), rm)| {
            *rm != Exact
                || v.elements
                    .iter()
                    .all(|x| x.divisible_by_power_of_2((*bits).exact_into()))
        }),
    ))
}

pub fn exhaustive_unsigned_matrix_unsigned_matrix_unsigned_triple_gen_var_10<
    T: PrimitiveUnsigned,
>() -> It<(UnsignedMatrix<T>, UnsignedMatrix<T>, u64)> {
    fn ys<T: PrimitiveUnsigned>(
        ((height, width), pow): ((u64, u64), u64),
    ) -> It<(UnsignedMatrix<T>, UnsignedMatrix<T>)> {
        Box::new(exhaustive_pairs_from_single(
            exhaustive_unsigned_matrices_with_dimensions_from_iterator(
                height,
                width,
                residues_mod_power_of_2::<T>(pow),
            ),
        ))
    }
    Box::new(
        exhaustive_dependent_pairs_from_fn(
            Box::new(exhaustive_pairs(
                exhaustive_pairs_from_single(exhaustive_unsigneds::<u64>()),
                primitive_int_increasing_inclusive_range(0, T::WIDTH),
            )),
            ys::<T>,
        )
        .map(|((_, pow), (v, w))| (v, w, pow)),
    )
}

pub fn exhaustive_unsigned_matrix_unsigned_matrix_unsigned_triple_gen_var_11<
    T: PrimitiveUnsigned,
>() -> It<(UnsignedMatrix<T>, UnsignedMatrix<T>, T)> {
    fn ys<T: PrimitiveUnsigned>(
        ((height, width), m): ((u64, u64), T),
    ) -> It<(UnsignedMatrix<T>, UnsignedMatrix<T>)> {
        Box::new(exhaustive_pairs_from_single(
            exhaustive_unsigned_matrices_with_dimensions_from_iterator(
                height,
                width,
                residues_mod(m),
            ),
        ))
    }
    Box::new(
        exhaustive_dependent_pairs_from_fn(
            Box::new(exhaustive_pairs(
                exhaustive_pairs_from_single(exhaustive_unsigneds::<u64>()),
                exhaustive_positive_primitive_ints::<T>(),
            )),
            ys::<T>,
        )
        .map(|((_, m), (v, w))| (v, w, m)),
    )
}

pub fn exhaustive_unsigned_matrix_unsigned_unsigned_triple_gen_var_10<T: PrimitiveUnsigned>()
-> It<(UnsignedMatrix<T>, T, u64)> {
    fn ys<T: PrimitiveUnsigned>(
        ((height, width), pow): ((u64, u64), u64),
    ) -> It<(UnsignedMatrix<T>, T)> {
        Box::new(exhaustive_pairs(
            exhaustive_unsigned_matrices_with_dimensions_from_iterator(
                height,
                width,
                residues_mod_power_of_2::<T>(pow),
            ),
            residues_mod_power_of_2::<T>(pow),
        ))
    }
    Box::new(
        exhaustive_dependent_pairs_from_fn(
            Box::new(exhaustive_pairs(
                exhaustive_pairs_from_single(exhaustive_unsigneds::<u64>()),
                primitive_int_increasing_inclusive_range(0, T::WIDTH),
            )),
            ys::<T>,
        )
        .map(|((_, pow), (v, c))| (v, c, pow)),
    )
}

pub fn exhaustive_unsigned_matrix_unsigned_unsigned_unsigned_quadruple_gen_var_2<
    T: PrimitiveUnsigned,
>() -> It<(UnsignedMatrix<T>, u64, T, u64)> {
    Box::new(
        exhaustive_unsigned_matrix_unsigned_unsigned_triple_gen_var_10::<T>()
            .filter(|(a, _, _)| a.height() == a.width())
            .flat_map(|(a, d, m)| (0..a.height()).map(move |r| (a.clone(), r, d, m))),
    )
}

pub fn exhaustive_unsigned_matrix_unsigned_unsigned_triple_gen_var_11<T: PrimitiveUnsigned>()
-> It<(UnsignedMatrix<T>, T, T)> {
    fn ys<T: PrimitiveUnsigned>(
        ((height, width), m): ((u64, u64), T),
    ) -> It<(UnsignedMatrix<T>, T)> {
        Box::new(exhaustive_pairs(
            exhaustive_unsigned_matrices_with_dimensions_from_iterator(
                height,
                width,
                residues_mod(m),
            ),
            residues_mod(m),
        ))
    }
    Box::new(
        exhaustive_dependent_pairs_from_fn(
            Box::new(exhaustive_pairs(
                exhaustive_pairs_from_single(exhaustive_unsigneds::<u64>()),
                exhaustive_positive_primitive_ints::<T>(),
            )),
            ys::<T>,
        )
        .map(|((_, m), (v, c))| (v, c, m)),
    )
}

pub fn exhaustive_unsigned_matrix_unsigned_unsigned_unsigned_quadruple_gen_var_1<
    T: PrimitiveUnsigned,
>() -> It<(UnsignedMatrix<T>, u64, T, T)> {
    Box::new(
        exhaustive_unsigned_matrix_unsigned_unsigned_triple_gen_var_11::<T>()
            .filter(|(a, _, _)| a.height() == a.width())
            .flat_map(|(a, d, m)| (0..a.height()).map(move |r| (a.clone(), r, d, m))),
    )
}

pub fn exhaustive_unsigned_matrix_unsigned_matrix_unsigned_unsigned_quadruple_gen_var_2<
    T: PrimitiveUnsigned,
>() -> It<(UnsignedMatrix<T>, UnsignedMatrix<T>, T, u64)> {
    fn ys<T: PrimitiveUnsigned>(
        ((height, width), pow): ((u64, u64), u64),
    ) -> It<((UnsignedMatrix<T>, UnsignedMatrix<T>), T)> {
        Box::new(exhaustive_pairs(
            exhaustive_pairs_from_single(
                exhaustive_unsigned_matrices_with_dimensions_from_iterator(
                    height,
                    width,
                    residues_mod_power_of_2::<T>(pow),
                ),
            ),
            residues_mod_power_of_2::<T>(pow),
        ))
    }
    Box::new(
        exhaustive_dependent_pairs_from_fn(
            Box::new(exhaustive_pairs(
                exhaustive_pairs_from_single(exhaustive_unsigneds::<u64>()),
                primitive_int_increasing_inclusive_range(0, T::WIDTH),
            )),
            ys::<T>,
        )
        .map(|((_, pow), ((v, w), c))| (v, w, c, pow)),
    )
}

pub fn exhaustive_unsigned_matrix_unsigned_matrix_unsigned_unsigned_quadruple_gen_var_3<
    T: PrimitiveUnsigned,
>() -> It<(UnsignedMatrix<T>, UnsignedMatrix<T>, T, T)> {
    fn ys<T: PrimitiveUnsigned>(
        ((height, width), m): ((u64, u64), T),
    ) -> It<((UnsignedMatrix<T>, UnsignedMatrix<T>), T)> {
        Box::new(exhaustive_pairs(
            exhaustive_pairs_from_single(
                exhaustive_unsigned_matrices_with_dimensions_from_iterator(
                    height,
                    width,
                    residues_mod(m),
                ),
            ),
            residues_mod(m),
        ))
    }
    Box::new(
        exhaustive_dependent_pairs_from_fn(
            Box::new(exhaustive_pairs(
                exhaustive_pairs_from_single(exhaustive_unsigneds::<u64>()),
                exhaustive_positive_primitive_ints::<T>(),
            )),
            ys::<T>,
        )
        .map(|((_, m), ((v, w), c))| (v, w, c, m)),
    )
}

// Square matrices with nonzero diagonal elements, matrices with the same height, all with their
// elements less than a prime m, and m.
pub fn exhaustive_unsigned_matrix_unsigned_matrix_unsigned_triple_gen_var_7()
-> It<(UnsignedMatrix<u64>, UnsignedMatrix<u64>, u64)> {
    fn ys(((n, k), m): ((u64, u64), u64)) -> It<(UnsignedMatrix<u64>, UnsignedMatrix<u64>)> {
        let step = usize::exact_from(n) + 1;
        Box::new(exhaustive_pairs(
            exhaustive_unsigned_matrices_with_dimensions_from_iterator(n, n, residues_mod(m))
                .filter(move |a| a.elements.iter().step_by(step).all(|&x| x != 0)),
            exhaustive_unsigned_matrices_with_dimensions_from_iterator(n, k, residues_mod(m)),
        ))
    }
    Box::new(
        exhaustive_dependent_pairs_from_fn_balanced(
            Box::new(exhaustive_pairs(
                exhaustive_pairs_from_single(exhaustive_unsigneds::<u64>()),
                exhaustive_unsigned_gen_var_28::<u64>(),
            )),
            ys,
        )
        .map(|((_, m), (a, b))| (a, b, m)),
    )
}

// Pairs of matrices of the same height, with their elements less than a prime m, and m.
pub fn exhaustive_unsigned_matrix_unsigned_matrix_unsigned_triple_gen_var_8()
-> It<(UnsignedMatrix<u64>, UnsignedMatrix<u64>, u64)> {
    fn ys(
        ((h, w, k), m): ((u64, u64, u64), u64),
    ) -> It<(UnsignedMatrix<u64>, UnsignedMatrix<u64>)> {
        Box::new(exhaustive_pairs(
            exhaustive_unsigned_matrices_with_dimensions_from_iterator(h, w, residues_mod(m)),
            exhaustive_unsigned_matrices_with_dimensions_from_iterator(h, k, residues_mod(m)),
        ))
    }
    Box::new(
        exhaustive_dependent_pairs_from_fn_balanced(
            Box::new(exhaustive_pairs(
                exhaustive_triples_from_single(exhaustive_unsigneds::<u64>()),
                exhaustive_unsigned_gen_var_28::<u64>(),
            )),
            ys,
        )
        .map(|((_, m), (a, b))| (a, b, m)),
    )
}

// Pairs of matrices of the same height, with their elements less than a prime m, such that the
// system with the first as its matrix and the second as its right-hand side has a solution modulo
// m, and m.
pub fn exhaustive_unsigned_matrix_unsigned_matrix_unsigned_triple_gen_var_9()
-> It<(UnsignedMatrix<u64>, UnsignedMatrix<u64>, u64)> {
    Box::new(
        exhaustive_unsigned_matrix_unsigned_matrix_unsigned_triple_gen_var_8()
            .filter(|(a, b, m)| unsigned_matrix_mod_solve_naive(a, b, *m).is_some()),
    )
}

// Triples of matrices of the same shape, with their elements less than m, and m.
pub fn exhaustive_unsigned_matrix_unsigned_matrix_unsigned_matrix_unsigned_quadruple_gen_var_2()
-> It<(
    UnsignedMatrix<u64>,
    UnsignedMatrix<u64>,
    UnsignedMatrix<u64>,
    u64,
)> {
    fn ys(
        ((height, width), m): ((u64, u64), u64),
    ) -> It<(
        UnsignedMatrix<u64>,
        UnsignedMatrix<u64>,
        UnsignedMatrix<u64>,
    )> {
        Box::new(exhaustive_triples_from_single(
            exhaustive_unsigned_matrices_with_dimensions_from_iterator(
                height,
                width,
                residues_mod(m),
            ),
        ))
    }
    Box::new(
        exhaustive_dependent_pairs_from_fn(
            Box::new(exhaustive_pairs(
                exhaustive_pairs_from_single(exhaustive_unsigneds::<u64>()),
                exhaustive_positive_primitive_ints::<u64>(),
            )),
            ys,
        )
        .map(|((_, m), (a, b, c))| (a, b, c, m)),
    )
}

pub fn exhaustive_unsigned_matrix_unsigned_unsigned_vector_triple_gen_var_1()
-> It<(UnsignedMatrix<u64>, u64, UnsignedVector<u64>)> {
    Box::new(
        exhaustive_dependent_pairs_from_fn(
            exhaustive_unsigned_matrix_unsigned_pair_gen_var_2(),
            |(m, _)| Box::new(exhaustive_unsigned_vectors_with_dimension::<u64>(m.width())),
        )
        .map(|((m, i), v)| (m, i, v)),
    )
}

pub fn exhaustive_unsigned_matrix_unsigned_unsigned_vector_triple_gen_var_2()
-> It<(UnsignedMatrix<u64>, u64, UnsignedVector<u64>)> {
    Box::new(
        exhaustive_dependent_pairs_from_fn(
            exhaustive_unsigned_matrix_unsigned_pair_gen_var_3(),
            |(m, _)| {
                Box::new(exhaustive_unsigned_vectors_with_dimension::<u64>(
                    m.height(),
                ))
            },
        )
        .map(|((m, i), v)| (m, i, v)),
    )
}

pub fn exhaustive_unsigned_vector_gen() -> It<UnsignedVector<u64>> {
    Box::new(exhaustive_unsigned_vectors::<u64>())
}

pub fn exhaustive_unsigned_vector_pair_gen() -> It<(UnsignedVector<u64>, UnsignedVector<u64>)> {
    Box::new(exhaustive_pairs_from_single(exhaustive_unsigned_vectors::<
        u64,
    >()))
}

pub fn exhaustive_unsigned_vector_triple_gen() -> It<(
    UnsignedVector<u64>,
    UnsignedVector<u64>,
    UnsignedVector<u64>,
)> {
    Box::new(exhaustive_triples_from_single(
        exhaustive_unsigned_vectors::<u64>(),
    ))
}

// Each vector paired with each of its indices. A vector has finitely many, so this reaches every
// pair, and no index is reduced from an arbitrary integer.
pub fn exhaustive_unsigned_vector_unsigned_pair_gen_var_1() -> It<(UnsignedVector<u64>, usize)> {
    Box::new(
        exhaustive_unsigned_vectors::<u64>()
            .flat_map(|v| (0..v.elements.len()).map(move |i| (v.clone(), i))),
    )
}

pub fn exhaustive_unsigned_vector_unsigned_pair_gen_var_2() -> It<(UnsignedVector<u64>, u64)> {
    Box::new(exhaustive_pairs_big_tiny(
        exhaustive_unsigned_vectors(),
        primitive_int_increasing_inclusive_range(0, 19),
    ))
}

pub fn exhaustive_unsigned_vector_unsigned_pair_gen_var_3() -> It<(UnsignedVector<u64>, u64)> {
    Box::new(exhaustive_pairs(
        exhaustive_unsigned_vectors(),
        exhaustive_positive_primitive_ints(),
    ))
}

pub fn exhaustive_unsigned_vector_unsigned_pair_gen_var_4<T: PrimitiveUnsigned>()
-> It<(UnsignedVector<T>, u64)> {
    fn ys<T: PrimitiveUnsigned>((dimension, pow): (u64, u64)) -> It<UnsignedVector<T>> {
        Box::new(exhaustive_unsigned_vectors_with_dimension_from_iterator(
            dimension,
            residues_mod_power_of_2::<T>(pow),
        ))
    }
    Box::new(
        exhaustive_dependent_pairs_from_fn(
            Box::new(exhaustive_pairs(
                exhaustive_unsigneds::<u64>(),
                primitive_int_increasing_inclusive_range(0, T::WIDTH),
            )),
            ys::<T>,
        )
        .map(|((_, pow), v)| (v, pow)),
    )
}

pub fn exhaustive_unsigned_vector_unsigned_pair_gen_var_9<T: PrimitiveUnsigned>()
-> It<(UnsignedVector<T>, u64)> {
    fn ys<T: PrimitiveUnsigned>(pow: u64) -> It<UnsignedVector<T>> {
        Box::new(exhaustive_unsigned_vectors_with_dimension_from_iterator(
            3,
            residues_mod_power_of_2::<T>(pow),
        ))
    }
    Box::new(
        exhaustive_dependent_pairs_from_fn(
            Box::new(primitive_int_increasing_inclusive_range(0, T::WIDTH)),
            ys::<T>,
        )
        .map(|(pow, v)| (v, pow)),
    )
}

pub fn exhaustive_unsigned_vector_unsigned_pair_gen_var_5<T: PrimitiveUnsigned>()
-> It<(UnsignedVector<T>, T)> {
    fn ys<T: PrimitiveUnsigned>((dimension, m): (u64, T)) -> It<UnsignedVector<T>> {
        Box::new(exhaustive_unsigned_vectors_with_dimension_from_iterator(
            dimension,
            residues_mod(m),
        ))
    }
    Box::new(
        exhaustive_dependent_pairs_from_fn(
            Box::new(exhaustive_pairs(
                exhaustive_unsigneds::<u64>(),
                exhaustive_positive_primitive_ints::<T>(),
            )),
            ys::<T>,
        )
        .map(|((_, m), v)| (v, m)),
    )
}

pub fn exhaustive_unsigned_vector_unsigned_pair_gen_var_6<
    T: PrimitiveUnsigned,
    U: PrimitiveUnsigned,
>() -> It<(UnsignedVector<T>, U)> {
    Box::new(exhaustive_pairs(
        exhaustive_unsigned_vectors::<T>(),
        primitive_int_increasing_inclusive_range(U::ZERO, U::exact_from(T::WIDTH + 1)),
    ))
}

pub fn exhaustive_unsigned_vector_unsigned_rounding_mode_triple_gen_var_1<
    T: PrimitiveUnsigned,
    U: PrimitiveUnsigned,
>() -> It<(UnsignedVector<T>, U, RoundingMode)> {
    reshape_2_1_to_3(Box::new(
        lex_pairs(
            exhaustive_pairs(
                exhaustive_unsigned_vectors::<T>(),
                primitive_int_increasing_inclusive_range(U::ZERO, U::exact_from(T::WIDTH + 1)),
            ),
            exhaustive_rounding_modes(),
        )
        .filter(|((v, bits), rm)| {
            *rm != Exact
                || v.elements
                    .iter()
                    .all(|x| x.divisible_by_power_of_2((*bits).exact_into()))
        }),
    ))
}

pub fn exhaustive_unsigned_vector_unsigned_rounding_mode_triple_gen_var_2<T: PrimitiveUnsigned>()
-> It<(UnsignedVector<T>, T, RoundingMode)> {
    reshape_2_1_to_3(Box::new(
        lex_pairs(
            exhaustive_pairs(
                exhaustive_unsigned_vectors::<T>(),
                exhaustive_positive_primitive_ints(),
            ),
            exhaustive_rounding_modes(),
        )
        .filter(|((v, c), rm)| *rm != Exact || v.elements.iter().all(|x| x.divisible_by(*c))),
    ))
}

struct UnsignedVectorDivisiblePairsGenerator<T: PrimitiveUnsigned> {
    phantom: PhantomData<*const T>,
}

impl<T: PrimitiveUnsigned>
    ExhaustiveDependentPairsYsGenerator<T, UnsignedVector<T>, It<UnsignedVector<T>>>
    for UnsignedVectorDivisiblePairsGenerator<T>
{
    // The vectors whose elements are the multiples of `c` that fit in a `T`.
    #[inline]
    fn get_ys(&self, c: &T) -> It<UnsignedVector<T>> {
        let c = *c;
        Box::new(
            exhaustive_vecs(
                primitive_int_increasing_inclusive_range(T::ZERO, T::MAX / c).map(move |k| k * c),
            )
            .map(|elements| UnsignedVector { elements }),
        )
    }
}

pub fn exhaustive_unsigned_vector_unsigned_pair_gen_var_7<T: PrimitiveUnsigned>()
-> It<(UnsignedVector<T>, T)> {
    permute_2_1(Box::new(exhaustive_dependent_pairs(
        bit_distributor_sequence(
            BitDistributorOutputType::normal(1),
            BitDistributorOutputType::normal(1),
        ),
        exhaustive_positive_primitive_ints(),
        UnsignedVectorDivisiblePairsGenerator {
            phantom: PhantomData,
        },
    )))
}

pub fn exhaustive_unsigned_vector_unsigned_pair_gen_var_8<T: PrimitiveUnsigned>()
-> It<(UnsignedVector<T>, T)> {
    Box::new(exhaustive_pairs(
        exhaustive_unsigned_vectors::<T>(),
        exhaustive_positive_primitive_ints(),
    ))
}

// -- tuples of vectors of a common dimension --

struct TuplesByDimensionGenerator<T> {
    tuples_with_dimension: fn(u64) -> It<T>,
}

impl<T> ExhaustiveDependentPairsYsGenerator<u64, T, It<T>> for TuplesByDimensionGenerator<T> {
    #[inline]
    fn get_ys(&self, &dimension: &u64) -> It<T> {
        (self.tuples_with_dimension)(dimension)
    }
}

struct DependentYsGenerator<X, Y> {
    ys: fn(X) -> It<Y>,
}

impl<X: Clone, Y> ExhaustiveDependentPairsYsGenerator<X, Y, It<Y>> for DependentYsGenerator<X, Y> {
    #[inline]
    fn get_ys(&self, x: &X) -> It<Y> {
        (self.ys)(x.clone())
    }
}

// Generates `(x, y)` for every `x` from `xs` and every `y` from `ys(x)`. Each pair is generated
// once if `xs` and each `ys(x)` generate each value once, so this enumerates values constrained by
// a parameter, such as vectors reduced modulo a modulus, without generating and filtering out the
// ones that violate the constraint.
pub fn exhaustive_dependent_pairs_from_fn<X: Clone + 'static, Y: 'static>(
    xs: It<X>,
    ys: fn(X) -> It<Y>,
) -> It<(X, Y)> {
    Box::new(exhaustive_dependent_pairs(
        ruler_sequence(),
        xs,
        DependentYsGenerator { ys },
    ))
}

// `exhaustive_dependent_pairs_from_fn` with a bit-distributor sequence rather than the ruler
// sequence choosing the `x` of each pair. With the ruler sequence, each successive `x` gets half as
// many pairs as the one before, so that when the `x`s are, say, dimensions and moduli, the larger
// matrices practically never appear; with the bit-distributor sequence, the numbers of pairs
// decrease only polynomially.
pub fn exhaustive_dependent_pairs_from_fn_balanced<X: Clone + 'static, Y: 'static>(
    xs: It<X>,
    ys: fn(X) -> It<Y>,
) -> It<(X, Y)> {
    Box::new(exhaustive_dependent_pairs(
        bit_distributor_sequence(
            BitDistributorOutputType::normal(1),
            BitDistributorOutputType::normal(1),
        ),
        xs,
        DependentYsGenerator { ys },
    ))
}

// The residues modulo $2^p$, where $p$ is `pow`, in increasing order.
fn residues_mod_power_of_2<T: PrimitiveUnsigned>(pow: u64) -> PrimitiveIntIncreasingRange<T> {
    primitive_int_increasing_inclusive_range(T::ZERO, T::low_mask(pow))
}

// The residues modulo `m`, in increasing order.
fn residues_mod<T: PrimitiveUnsigned>(m: T) -> PrimitiveIntIncreasingRange<T> {
    primitive_int_increasing_range(T::ZERO, m)
}

// Every tuple that `tuples_with_dimension` gives for some dimension, each exactly once. The
// dimensions are selected the way the exhaustive vector generators select them, by the ruler
// sequence.
pub fn exhaustive_tuples_by_dimension<T: 'static>(
    tuples_with_dimension: fn(u64) -> It<T>,
) -> It<T> {
    Box::new(
        exhaustive_dependent_pairs(
            ruler_sequence(),
            exhaustive_unsigneds::<u64>(),
            TuplesByDimensionGenerator {
                tuples_with_dimension,
            },
        )
        .map(|(_, t)| t),
    )
}

pub fn exhaustive_unsigned_vector_unsigned_vector_unsigned_triple_gen_var_1<
    T: PrimitiveUnsigned,
>() -> It<(UnsignedVector<T>, UnsignedVector<T>, u64)> {
    fn ys<T: PrimitiveUnsigned>(
        (dimension, pow): (u64, u64),
    ) -> It<(UnsignedVector<T>, UnsignedVector<T>)> {
        Box::new(exhaustive_pairs_from_single(
            exhaustive_unsigned_vectors_with_dimension_from_iterator(
                dimension,
                residues_mod_power_of_2::<T>(pow),
            ),
        ))
    }
    Box::new(
        exhaustive_dependent_pairs_from_fn(
            Box::new(exhaustive_pairs(
                exhaustive_unsigneds::<u64>(),
                primitive_int_increasing_inclusive_range(0, T::WIDTH),
            )),
            ys::<T>,
        )
        .map(|((_, pow), (v, w))| (v, w, pow)),
    )
}

pub fn exhaustive_unsigned_vector_unsigned_vector_unsigned_triple_gen_var_3<
    T: PrimitiveUnsigned,
>() -> It<(UnsignedVector<T>, UnsignedVector<T>, u64)> {
    fn ys<T: PrimitiveUnsigned>(pow: u64) -> It<(UnsignedVector<T>, UnsignedVector<T>)> {
        Box::new(exhaustive_pairs_from_single(
            exhaustive_unsigned_vectors_with_dimension_from_iterator(
                3,
                residues_mod_power_of_2::<T>(pow),
            ),
        ))
    }
    Box::new(
        exhaustive_dependent_pairs_from_fn(
            Box::new(primitive_int_increasing_inclusive_range(0, T::WIDTH)),
            ys::<T>,
        )
        .map(|(pow, (v, w))| (v, w, pow)),
    )
}

pub fn exhaustive_unsigned_vector_unsigned_vector_unsigned_unsigned_quadruple_gen_var_1<
    T: PrimitiveUnsigned,
>() -> It<(UnsignedVector<T>, UnsignedVector<T>, T, u64)> {
    fn ys<T: PrimitiveUnsigned>(
        (dimension, pow): (u64, u64),
    ) -> It<((UnsignedVector<T>, UnsignedVector<T>), T)> {
        Box::new(exhaustive_pairs(
            exhaustive_pairs_from_single(exhaustive_unsigned_vectors_with_dimension_from_iterator(
                dimension,
                residues_mod_power_of_2::<T>(pow),
            )),
            residues_mod_power_of_2::<T>(pow),
        ))
    }
    Box::new(
        exhaustive_dependent_pairs_from_fn(
            Box::new(exhaustive_pairs(
                exhaustive_unsigneds::<u64>(),
                primitive_int_increasing_inclusive_range(0, T::WIDTH),
            )),
            ys::<T>,
        )
        .map(|((_, pow), ((v, w), c))| (v, w, c, pow)),
    )
}

pub fn exhaustive_unsigned_vector_unsigned_vector_unsigned_unsigned_unsigned_quintuple_gen_var_1<
    T: PrimitiveUnsigned,
>() -> It<(UnsignedVector<T>, UnsignedVector<T>, T, u64, u64)> {
    Box::new(
        exhaustive_pairs_big_tiny(
            exhaustive_unsigned_vector_unsigned_vector_unsigned_unsigned_quadruple_gen_var_1::<T>(),
            primitive_int_increasing_inclusive_range(0, T::WIDTH + 1),
        )
        .map(|((v, w, c, pow), bits)| (v, w, c, bits, pow)),
    )
}

pub fn exhaustive_unsigned_vector_unsigned_unsigned_triple_gen_var_1<T: PrimitiveUnsigned>()
-> It<(UnsignedVector<T>, T, u64)> {
    fn ys<T: PrimitiveUnsigned>((dimension, pow): (u64, u64)) -> It<(UnsignedVector<T>, T)> {
        Box::new(exhaustive_pairs(
            exhaustive_unsigned_vectors_with_dimension_from_iterator(
                dimension,
                residues_mod_power_of_2::<T>(pow),
            ),
            residues_mod_power_of_2::<T>(pow),
        ))
    }
    Box::new(
        exhaustive_dependent_pairs_from_fn(
            Box::new(exhaustive_pairs(
                exhaustive_unsigneds::<u64>(),
                primitive_int_increasing_inclusive_range(0, T::WIDTH),
            )),
            ys::<T>,
        )
        .map(|((_, pow), (v, c))| (v, c, pow)),
    )
}

pub fn exhaustive_unsigned_vector_unsigned_unsigned_triple_gen_var_2<T: PrimitiveUnsigned>()
-> It<(UnsignedVector<T>, T, T)> {
    fn ys<T: PrimitiveUnsigned>((dimension, m): (u64, T)) -> It<(UnsignedVector<T>, T)> {
        Box::new(exhaustive_pairs(
            exhaustive_unsigned_vectors_with_dimension_from_iterator(dimension, residues_mod(m)),
            residues_mod(m),
        ))
    }
    Box::new(
        exhaustive_dependent_pairs_from_fn(
            Box::new(exhaustive_pairs(
                exhaustive_unsigneds::<u64>(),
                exhaustive_positive_primitive_ints::<T>(),
            )),
            ys::<T>,
        )
        .map(|((_, m), (v, c))| (v, c, m)),
    )
}

pub fn exhaustive_unsigned_vector_unsigned_unsigned_triple_gen_var_3<
    T: PrimitiveUnsigned,
    U: PrimitiveUnsigned,
>() -> It<(UnsignedVector<T>, U, u64)> {
    fn ys<T: PrimitiveUnsigned, U: PrimitiveUnsigned>(
        (dimension, pow): (u64, u64),
    ) -> It<(UnsignedVector<T>, U)> {
        Box::new(exhaustive_pairs(
            exhaustive_unsigned_vectors_with_dimension_from_iterator(
                dimension,
                residues_mod_power_of_2::<T>(pow),
            ),
            primitive_int_increasing_inclusive_range(U::ZERO, U::exact_from(T::WIDTH + 1)),
        ))
    }
    Box::new(
        exhaustive_dependent_pairs_from_fn(
            Box::new(exhaustive_pairs(
                exhaustive_unsigneds::<u64>(),
                primitive_int_increasing_inclusive_range(0, T::WIDTH),
            )),
            ys::<T, U>,
        )
        .map(|((_, pow), (v, u))| (v, u, pow)),
    )
}

pub fn exhaustive_unsigned_vector_unsigned_unsigned_triple_gen_var_4<
    T: PrimitiveUnsigned,
    U: PrimitiveUnsigned,
>() -> It<(UnsignedVector<T>, U, T)> {
    fn ys<T: PrimitiveUnsigned, U: PrimitiveUnsigned>(
        (dimension, m): (u64, T),
    ) -> It<(UnsignedVector<T>, U)> {
        Box::new(exhaustive_pairs_custom_output(
            exhaustive_unsigned_vectors_with_dimension_from_iterator(dimension, residues_mod(m)),
            exhaustive_unsigneds::<U>(),
            BitDistributorOutputType::normal(1),
            BitDistributorOutputType::tiny(),
        ))
    }
    Box::new(
        exhaustive_dependent_pairs_from_fn(
            Box::new(exhaustive_pairs(
                exhaustive_unsigneds::<u64>(),
                exhaustive_positive_primitive_ints::<T>(),
            )),
            ys::<T, U>,
        )
        .map(|((_, m), (v, u))| (v, u, m)),
    )
}

pub fn exhaustive_unsigned_vector_pair_gen_var_1<T: PrimitiveUnsigned>()
-> It<(UnsignedVector<T>, UnsignedVector<T>)> {
    exhaustive_tuples_by_dimension(|dimension| {
        Box::new(exhaustive_pairs_from_single(
            exhaustive_unsigned_vectors_with_dimension::<T>(dimension),
        ))
    })
}

pub fn exhaustive_unsigned_vector_triple_gen_var_1<T: PrimitiveUnsigned>()
-> It<(UnsignedVector<T>, UnsignedVector<T>, UnsignedVector<T>)> {
    exhaustive_tuples_by_dimension(|dimension| {
        Box::new(exhaustive_triples_from_single(
            exhaustive_unsigned_vectors_with_dimension::<T>(dimension),
        ))
    })
}

pub fn exhaustive_unsigned_vector_unsigned_vector_unsigned_vector_unsigned_quadruple_gen_var_1<
    T: PrimitiveUnsigned,
>() -> It<(UnsignedVector<T>, UnsignedVector<T>, UnsignedVector<T>, u64)> {
    fn ys<T: PrimitiveUnsigned>(
        (dimension, pow): (u64, u64),
    ) -> It<(UnsignedVector<T>, UnsignedVector<T>, UnsignedVector<T>)> {
        Box::new(exhaustive_triples_from_single(
            exhaustive_unsigned_vectors_with_dimension_from_iterator(
                dimension,
                residues_mod_power_of_2::<T>(pow),
            ),
        ))
    }
    Box::new(
        exhaustive_dependent_pairs_from_fn(
            Box::new(exhaustive_pairs(
                exhaustive_unsigneds::<u64>(),
                primitive_int_increasing_inclusive_range(0, T::WIDTH),
            )),
            ys::<T>,
        )
        .map(|((_, pow), (u, v, w))| (u, v, w, pow)),
    )
}

pub fn exhaustive_unsigned_vector_unsigned_vector_unsigned_triple_gen_var_2<
    T: PrimitiveUnsigned,
>() -> It<(UnsignedVector<T>, UnsignedVector<T>, T)> {
    fn ys<T: PrimitiveUnsigned>(
        (dimension, m): (u64, T),
    ) -> It<(UnsignedVector<T>, UnsignedVector<T>)> {
        Box::new(exhaustive_pairs_from_single(
            exhaustive_unsigned_vectors_with_dimension_from_iterator(dimension, residues_mod(m)),
        ))
    }
    Box::new(
        exhaustive_dependent_pairs_from_fn(
            Box::new(exhaustive_pairs(
                exhaustive_unsigneds::<u64>(),
                exhaustive_positive_primitive_ints::<T>(),
            )),
            ys::<T>,
        )
        .map(|((_, m), (v, w))| (v, w, m)),
    )
}

pub fn exhaustive_unsigned_vector_unsigned_vector_unsigned_triple_gen_var_4<
    T: PrimitiveUnsigned,
>() -> It<(UnsignedVector<T>, UnsignedVector<T>, T)> {
    fn ys<T: PrimitiveUnsigned>(m: T) -> It<(UnsignedVector<T>, UnsignedVector<T>)> {
        Box::new(exhaustive_pairs_from_single(
            exhaustive_unsigned_vectors_with_dimension_from_iterator(3, residues_mod(m)),
        ))
    }
    Box::new(
        exhaustive_dependent_pairs_from_fn(
            Box::new(exhaustive_positive_primitive_ints::<T>()),
            ys::<T>,
        )
        .map(|(m, (v, w))| (v, w, m)),
    )
}

pub fn exhaustive_unsigned_vector_unsigned_pair_gen_var_10<T: PrimitiveUnsigned>()
-> It<(UnsignedVector<T>, T)> {
    fn ys<T: PrimitiveUnsigned>(m: T) -> It<UnsignedVector<T>> {
        Box::new(exhaustive_unsigned_vectors_with_dimension_from_iterator(
            3,
            residues_mod(m),
        ))
    }
    Box::new(
        exhaustive_dependent_pairs_from_fn(
            Box::new(exhaustive_positive_primitive_ints::<T>()),
            ys::<T>,
        )
        .map(|(m, v)| (v, m)),
    )
}

pub fn exhaustive_unsigned_vector_unsigned_vector_unsigned_unsigned_quadruple_gen_var_2<
    T: PrimitiveUnsigned,
>() -> It<(UnsignedVector<T>, UnsignedVector<T>, T, T)> {
    fn ys<T: PrimitiveUnsigned>(
        (dimension, m): (u64, T),
    ) -> It<((UnsignedVector<T>, UnsignedVector<T>), T)> {
        Box::new(exhaustive_pairs(
            exhaustive_pairs_from_single(exhaustive_unsigned_vectors_with_dimension_from_iterator(
                dimension,
                residues_mod(m),
            )),
            residues_mod(m),
        ))
    }
    Box::new(
        exhaustive_dependent_pairs_from_fn(
            Box::new(exhaustive_pairs(
                exhaustive_unsigneds::<u64>(),
                exhaustive_positive_primitive_ints::<T>(),
            )),
            ys::<T>,
        )
        .map(|((_, m), ((v, w), c))| (v, w, c, m)),
    )
}

pub fn exhaustive_unsigned_vector_unsigned_vector_unsigned_unsigned_unsigned_quintuple_gen_var_2<
    T: PrimitiveUnsigned,
>() -> It<(UnsignedVector<T>, UnsignedVector<T>, T, u64, T)> {
    Box::new(
        exhaustive_pairs_big_tiny(
            exhaustive_unsigned_vector_unsigned_vector_unsigned_unsigned_quadruple_gen_var_2::<T>(),
            exhaustive_unsigneds::<u64>(),
        )
        .map(|((v, w, c, m), bits)| (v, w, c, bits, m)),
    )
}

pub fn exhaustive_unsigned_vector_unsigned_vector_unsigned_vector_unsigned_quadruple_gen_var_2<
    T: PrimitiveUnsigned,
>() -> It<(UnsignedVector<T>, UnsignedVector<T>, UnsignedVector<T>, T)> {
    fn ys<T: PrimitiveUnsigned>(
        (dimension, m): (u64, T),
    ) -> It<(UnsignedVector<T>, UnsignedVector<T>, UnsignedVector<T>)> {
        Box::new(exhaustive_triples_from_single(
            exhaustive_unsigned_vectors_with_dimension_from_iterator(dimension, residues_mod(m)),
        ))
    }
    Box::new(
        exhaustive_dependent_pairs_from_fn(
            Box::new(exhaustive_pairs(
                exhaustive_unsigneds::<u64>(),
                exhaustive_positive_primitive_ints::<T>(),
            )),
            ys::<T>,
        )
        .map(|((_, m), (u, v, w))| (u, v, w, m)),
    )
}

pub fn exhaustive_unsigned_pair_gen_var_33() -> It<(u64, u64)> {
    Box::new(exhaustive_unsigned_primitive_int_gen_var_1::<u64, u64>().map(|(i, k)| (i, i + k)))
}

// Every `u64` no greater than 64: sizes of square matrices small enough that every element can be
// visited for each one.
pub fn exhaustive_unsigned_gen_var_34() -> It<u64> {
    Box::new(primitive_int_increasing_inclusive_range(0, 64))
}

// All `(u64, u64)`, as the heights and widths of matrices.
pub fn exhaustive_unsigned_pair_gen_var_34() -> It<(u64, u64)> {
    Box::new(exhaustive_pairs_from_single(exhaustive_unsigneds()))
}

// All `(u64, u64, u64, u64)` where the third is less than the first and the fourth is less than the
// second: a matrix's height and width, and a position in it. Each shape has finitely many
// positions, so this reaches every quadruple.
pub fn exhaustive_unsigned_quadruple_gen_var_14() -> It<(u64, u64, u64, u64)> {
    Box::new(
        exhaustive_unsigned_pair_gen_var_34()
            .flat_map(|(h, w)| (0..h).flat_map(move |i| (0..w).map(move |j| (h, w, i, j)))),
    )
}

// Every list of indices less than `dimension`: every way of selecting coordinates of a vector of
// that dimension. The only one for dimension 0 is the empty list.
pub fn exhaustive_index_vecs(dimension: u64) -> It<Vec<u64>> {
    Box::new(exhaustive_vecs(primitive_int_increasing_range(
        0, dimension,
    )))
}

pub fn exhaustive_unsigned_vector_unsigned_vec_pair_gen_var_1()
-> It<(UnsignedVector<u64>, Vec<u64>)> {
    exhaustive_tuples_by_dimension(|dimension| {
        Box::new(exhaustive_pairs(
            exhaustive_unsigned_vectors_with_dimension::<u64>(dimension),
            exhaustive_index_vecs(dimension),
        ))
    })
}

pub fn exhaustive_unsigned_polynomial_triple_unsigned_quadruple_gen_var_1<T: PrimitiveUnsigned>()
-> It<(
    UnsignedPolynomial<T>,
    UnsignedPolynomial<T>,
    UnsignedPolynomial<T>,
    T,
)> {
    Box::new(
        exhaustive_quadruples_xxxy(
            exhaustive_unsigned_polynomials::<T>(),
            exhaustive_positive_primitive_ints::<T>(),
        )
        .filter(|(a, b, f, m)| {
            a.mod_is_reduced(m)
                && b.mod_is_reduced(m)
                && f.mod_is_reduced(m)
                && f.coefficients_asc()
                    .last()
                    .is_some_and(|y| y.coprime_with(*m))
                && a.len() < f.len()
                && b.len() < f.len()
        }),
    )
}

pub fn exhaustive_unsigned_polynomial_triple_unsigned_quadruple_gen_var_2<T: PrimitiveUnsigned>()
-> It<(
    UnsignedPolynomial<T>,
    UnsignedPolynomial<T>,
    UnsignedPolynomial<T>,
    u64,
)> {
    Box::new(
        exhaustive_quadruples_xxxy(
            exhaustive_unsigned_polynomials::<T>(),
            primitive_int_increasing_inclusive_range(0, T::WIDTH),
        )
        .filter(|(a, b, f, pow)| {
            a.mod_power_of_2_is_reduced(*pow)
                && b.mod_power_of_2_is_reduced(*pow)
                && f.mod_power_of_2_is_reduced(*pow)
                && f.coefficients_asc().last().is_some_and(|y| y.odd())
                && a.len() < f.len()
                && b.len() < f.len()
        }),
    )
}

pub fn exhaustive_unsigned_polynomial_triple_unsigned_quadruple_gen_var_3<T: PrimitiveUnsigned>()
-> It<(
    UnsignedPolynomial<T>,
    UnsignedPolynomial<T>,
    UnsignedPolynomial<T>,
    T,
)> {
    Box::new(
        exhaustive_quadruples_xxxy(
            exhaustive_unsigned_polynomials::<T>(),
            exhaustive_positive_primitive_ints::<T>(),
        )
        .filter(|(a, b, f, m)| {
            a.mod_is_reduced(m)
                && b.mod_is_reduced(m)
                && f.mod_is_reduced(m)
                && f.coefficients_asc()
                    .last()
                    .is_some_and(|y| y.coprime_with(*m))
                && b.len() < f.len()
        }),
    )
}

pub fn exhaustive_unsigned_polynomial_triple_unsigned_quadruple_gen_var_4<T: PrimitiveUnsigned>()
-> It<(
    UnsignedPolynomial<T>,
    UnsignedPolynomial<T>,
    UnsignedPolynomial<T>,
    u64,
)> {
    Box::new(
        exhaustive_quadruples_xxxy(
            exhaustive_unsigned_polynomials::<T>(),
            primitive_int_increasing_inclusive_range(0, T::WIDTH),
        )
        .filter(|(a, b, f, pow)| {
            a.mod_power_of_2_is_reduced(*pow)
                && b.mod_power_of_2_is_reduced(*pow)
                && f.mod_power_of_2_is_reduced(*pow)
                && f.coefficients_asc().last().is_some_and(|y| y.odd())
                && b.len() < f.len()
        }),
    )
}

pub fn exhaustive_unsigned_polynomial_unsigned_unsigned_polynomial_unsigned_quadruple_gen_var_1<
    T: PrimitiveUnsigned,
>() -> It<(UnsignedPolynomial<T>, u64, UnsignedPolynomial<T>, T)> {
    Box::new(
        exhaustive_quadruples(
            exhaustive_unsigned_polynomials::<T>(),
            exhaustive_unsigneds::<u64>(),
            exhaustive_unsigned_polynomials::<T>(),
            exhaustive_positive_primitive_ints::<T>(),
        )
        .filter(|(a, _, f, m)| {
            a.mod_is_reduced(m)
                && f.mod_is_reduced(m)
                && f.coefficients_asc()
                    .last()
                    .is_some_and(|y| y.coprime_with(*m))
                && a.len() < f.len()
        }),
    )
}

pub fn exhaustive_unsigned_polynomial_unsigned_unsigned_polynomial_unsigned_quadruple_gen_var_2<
    T: PrimitiveUnsigned,
>() -> It<(UnsignedPolynomial<T>, u64, UnsignedPolynomial<T>, u64)> {
    Box::new(
        exhaustive_quadruples(
            exhaustive_unsigned_polynomials::<T>(),
            exhaustive_unsigneds::<u64>(),
            exhaustive_unsigned_polynomials::<T>(),
            primitive_int_increasing_inclusive_range(0, T::WIDTH),
        )
        .filter(|(a, _, f, pow)| {
            a.mod_power_of_2_is_reduced(*pow)
                && f.mod_power_of_2_is_reduced(*pow)
                && f.coefficients_asc().last().is_some_and(|y| y.odd())
                && a.len() < f.len()
        }),
    )
}

pub fn exhaustive_unsigned_polynomial_unsigned_unsigned_triple_gen_var_16<T: PrimitiveUnsigned>()
-> It<(UnsignedPolynomial<T>, u64, T)> {
    Box::new(
        exhaustive_unsigned_polynomial_unsigned_unsigned_triple_gen_var_8::<T>()
            .filter(|(q, _, m)| {
                q.coefficients_asc()
                    .first()
                    .is_some_and(|c| c.coprime_with(*m))
            })
            .map(|(q, len, m)| (q.mul_power_of_x(1), len, m)),
    )
}

pub fn exhaustive_unsigned_polynomial_unsigned_unsigned_triple_gen_var_17<T: PrimitiveUnsigned>()
-> It<(UnsignedPolynomial<T>, u64, u64)> {
    Box::new(
        exhaustive_unsigned_polynomial_unsigned_unsigned_triple_gen_var_7::<T>()
            .filter(|(q, _, _)| q.coefficients_asc().first().is_some_and(|c| c.odd()))
            .map(|(q, len, pow)| (q.mul_power_of_x(1), len, pow)),
    )
}

// -- (UnsignedPolynomial<u64>, UnsignedMatrix<u64>, u64) --

pub fn exhaustive_unsigned_polynomial_unsigned_matrix_unsigned_triple_gen_var_1()
-> It<(UnsignedPolynomial<u64>, UnsignedMatrix<u64>, u64)> {
    fn ps((_, m): (UnsignedMatrix<u64>, u64)) -> It<UnsignedPolynomial<u64>> {
        Box::new(exhaustive_unsigned_polynomials_from_iterators(
            residues_mod(m),
            primitive_int_increasing_range(1, m),
        ))
    }
    Box::new(
        exhaustive_dependent_pairs_from_fn_balanced(
            exhaustive_unsigned_matrix_unsigned_pair_gen_var_11(),
            ps,
        )
        .map(|((a, m), p)| (p, a, m)),
    )
}

pub fn exhaustive_unsigned_polynomial_unsigned_matrix_unsigned_triple_gen_var_2()
-> It<(UnsignedPolynomial<u64>, UnsignedMatrix<u64>, u64)> {
    fn ps((_, pow): (UnsignedMatrix<u64>, u64)) -> It<UnsignedPolynomial<u64>> {
        // The positive residues; there are none modulo 2^0.
        let leading = if pow == 0 {
            primitive_int_increasing_range(1, 1)
        } else {
            primitive_int_increasing_inclusive_range(1, <u64 as LowMask>::low_mask(pow))
        };
        Box::new(exhaustive_unsigned_polynomials_from_iterators(
            residues_mod_power_of_2(pow),
            leading,
        ))
    }
    Box::new(
        exhaustive_dependent_pairs_from_fn_balanced(
            exhaustive_unsigned_matrix_unsigned_pair_gen_var_7(),
            ps,
        )
        .map(|((a, pow), p)| (p, a, pow)),
    )
}

// -- (Vec<UnsignedPolynomial<PrimitiveUnsigned>>, UnsignedPolynomial<PrimitiveUnsigned>,
// UnsignedPolynomial<PrimitiveUnsigned>, PrimitiveUnsigned) --

pub fn exhaustive_unsigned_polynomial_vec_unsigned_polynomial_pair_unsigned_quadruple_gen_var_1<
    T: PrimitiveUnsigned,
>() -> It<(
    Vec<UnsignedPolynomial<T>>,
    UnsignedPolynomial<T>,
    UnsignedPolynomial<T>,
    T,
)> {
    Box::new(
        exhaustive_quadruples_xyyz(
            exhaustive_vecs(exhaustive_unsigned_polynomials::<T>()),
            exhaustive_unsigned_polynomials::<T>(),
            exhaustive_positive_primitive_ints::<T>(),
        )
        .filter(|(fs, g, h, m)| {
            fs.iter().all(|f| f.mod_is_reduced(m))
                && g.mod_is_reduced(m)
                && h.mod_is_reduced(m)
                && h.coefficients_asc()
                    .last()
                    .is_some_and(|y| y.coprime_with(*m))
                && g.len() < h.len()
        }),
    )
}

// -- (Vec<UnsignedPolynomial<PrimitiveUnsigned>>, UnsignedPolynomial<PrimitiveUnsigned>,
// UnsignedPolynomial<PrimitiveUnsigned>, u64) --

pub fn exhaustive_unsigned_polynomial_vec_unsigned_polynomial_pair_unsigned_quadruple_gen_var_2<
    T: PrimitiveUnsigned,
>() -> It<(
    Vec<UnsignedPolynomial<T>>,
    UnsignedPolynomial<T>,
    UnsignedPolynomial<T>,
    u64,
)> {
    Box::new(
        exhaustive_quadruples_xyyz(
            exhaustive_vecs(exhaustive_unsigned_polynomials::<T>()),
            exhaustive_unsigned_polynomials::<T>(),
            primitive_int_increasing_inclusive_range(0, T::WIDTH),
        )
        .filter(|(fs, g, h, pow)| {
            fs.iter().all(|f| f.mod_power_of_2_is_reduced(*pow))
                && g.mod_power_of_2_is_reduced(*pow)
                && h.mod_power_of_2_is_reduced(*pow)
                && h.coefficients_asc().last().is_some_and(|y| y.odd())
                && g.len() < h.len()
        }),
    )
}

pub fn exhaustive_unsigned_pair_gen_var_54<T: PrimitiveUnsigned>() -> It<(u64, u64)> {
    Box::new(
        exhaustive_unsigned_pair_gen::<u64, u64>()
            .filter(|&(n, k)| T::checked_stirling_number_of_the_second_kind(n, k).is_some()),
    )
}

pub fn exhaustive_unsigned_pair_gen_var_55<T: PrimitiveUnsigned>() -> It<(u64, u64)> {
    Box::new(
        exhaustive_unsigned_pair_gen::<u64, u64>().filter(|&(n, k)| {
            T::checked_unsigned_stirling_number_of_the_first_kind(n, k).is_some()
        }),
    )
}

pub fn exhaustive_unsigned_pair_gen_var_56<T: PrimitiveSigned>() -> It<(u64, u64)> {
    Box::new(
        exhaustive_unsigned_pair_gen::<u64, u64>()
            .filter(|&(n, k)| T::checked_stirling_number_of_the_first_kind(n, k).is_some()),
    )
}
