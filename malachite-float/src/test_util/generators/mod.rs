// Copyright © 2027 Mikhail Hogrefe
//
// This file is part of Malachite.
//
// Malachite is free software: you can redistribute it and/or modify it under the terms of the GNU
// Lesser General Public License (LGPL) as published by the Free Software Foundation; either version
// 3 of the License, or (at your option) any later version. See <https://www.gnu.org/licenses/>.

use crate::big_exponent_float::BigExponentFloat;
use crate::test_util::generators::common::{
    big_exponent_float_big_exponent_float_big_exponent_float_big_exponent_float_unsigned_rounding_mode_sextuple_float,
    big_exponent_float_big_exponent_float_big_exponent_float_rational_unsigned_rounding_mode_sextuple_float,
    big_exponent_float_big_exponent_float_big_exponent_float_unsigned_rounding_mode_quintuple_float,
    big_exponent_float_big_exponent_float_rational_unsigned_rounding_mode_quintuple_float,
    big_exponent_float_big_exponent_float_unsigned_rounding_mode_quadruple_float,
    big_exponent_float_float, big_exponent_float_pair_float,
    big_exponent_float_rational_unsigned_rounding_mode_quadruple_float,
    big_exponent_float_unsigned_rounding_mode_triple_float,
    big_exponent_float_unsigned_rounding_mode_triple_float_no_exact,
    big_exponent_float_value_unsigned_rounding_mode_quadruple_float,
    big_exponent_float_vec_pair_unsigned_rounding_mode_quadruple_float,
    big_exponent_float_vec_unsigned_rounding_mode_triple_float,
    float_float_anything_rounding_mode_quadruple_rm, float_float_anything_triple_rm,
    float_float_float_anything_quadruple_rm, float_float_float_anything_rounding_mode_quintuple_rm,
    float_float_float_float_anything_quintuple_rm,
    float_float_float_float_anything_rounding_mode_sextuple_rm,
    float_float_float_float_quadruple_rm, float_float_float_float_rounding_mode_quintuple_rm,
    float_float_float_rounding_mode_quadruple_rm, float_float_float_triple_rm,
    float_float_rounding_mode_triple_rm, float_integer_pair_rm, float_natural_pair_rm,
    float_pair_rm, float_primitive_float_pair_rm, float_primitive_int_pair_rm,
    float_rational_anything_rounding_mode_quadruple_rm, float_rational_anything_triple_rm,
    float_rational_pair_rm, float_rational_rounding_mode_triple_rm, float_rm,
    float_rounding_mode_pair_rm, float_t_rounding_mode_triple_rm,
    float_t_u_rounding_mode_quadruple_rm, float_t_u_triple_rm,
    float_vec_anything_rounding_mode_triple_rm, float_vec_pair_rm, float_vec_rm,
    string_u_u_rounding_mode_quadruple_rm,
};
use crate::test_util::generators::exhaustive::*;
use crate::test_util::generators::random::*;
use crate::test_util::generators::special_random::*;
use crate::{ComplexBigExponentFloat, ComplexFloat, Float};
use core::cmp::Ordering::Equal;
use malachite_base::num::basic::floats::PrimitiveFloat;
use malachite_base::num::basic::signeds::PrimitiveSigned;
use malachite_base::num::basic::unsigneds::PrimitiveUnsigned;
use malachite_base::num::conversion::string::options::{FromSciStringOptions, ToSciOptions};
use malachite_base::num::conversion::traits::ConvertibleFrom;
use malachite_base::num::exhaustive::primitive_int_increasing_inclusive_range;
use malachite_base::num::random::geometric::{
    geometric_random_positive_unsigneds, geometric_random_unsigneds,
};
use malachite_base::random::EXAMPLE_SEED;
use malachite_base::rounding_modes::RoundingMode::{self, *};
use malachite_base::rounding_modes::exhaustive::exhaustive_rounding_modes;
use malachite_base::rounding_modes::random::random_rounding_modes;
use malachite_base::test_util::generators::common::{GenConfig, GenMode, Generator, It};
use malachite_base::test_util::generators::exhaustive::exhaustive_primitive_float_gen;
use malachite_base::test_util::generators::random::random_primitive_float_gen;
use malachite_base::test_util::generators::special_random::special_random_primitive_float_gen;
use malachite_base::tuples::exhaustive::{
    exhaustive_pairs, exhaustive_pairs_from_single, lex_pairs,
};
use malachite_base::tuples::random::random_pairs_from_single;
use malachite_nz::gaussian_integer::GaussianInteger;
use malachite_nz::integer::Integer;
use malachite_nz::natural::Natural;
use malachite_nz::natural::exhaustive::exhaustive_naturals;
use malachite_nz::natural::random::striped_random_naturals;
use malachite_q::Rational;
use malachite_q::gaussian_rational::GaussianRational;
use malachite_q::test_util::generators::exhaustive::{
    exhaustive_rational_gen, exhaustive_rational_rational_primitive_int_triple_gen_var_1,
};
use malachite_q::test_util::generators::random::{
    random_rational_gen, random_rational_rational_unsigned_triple_gen_var_2,
};
use malachite_q::test_util::generators::special_random::{
    special_random_rational_gen, special_random_rational_rational_unsigned_triple_gen_var_2,
};
use std::cmp::Ordering;

// -- BigExponentFloat --

pub fn big_exponent_float_gen() -> Generator<BigExponentFloat> {
    Generator::new(
        &exhaustive_big_exponent_float_gen,
        &random_big_exponent_float_gen,
        &special_random_big_exponent_float_gen,
    )
}

// The exponent is in `Float`'s range, so the value has a `Float` counterpart.
pub fn big_exponent_float_gen_var_1() -> Generator<BigExponentFloat> {
    Generator::new(
        &exhaustive_big_exponent_float_gen_var_1,
        &random_big_exponent_float_gen_var_1,
        &special_random_big_exponent_float_gen_var_1,
    )
}

// The exponent is in `Float`'s range; each value is paired with the `Float` of the same value.
pub fn big_exponent_float_gen_var_1_float() -> Generator<(Float, BigExponentFloat)> {
    Generator::new(
        &|| big_exponent_float_float(exhaustive_big_exponent_float_gen()),
        &|config| big_exponent_float_float(random_big_exponent_float_gen(config)),
        &|config| big_exponent_float_float(special_random_big_exponent_float_gen(config)),
    )
}

// The exponent is less than 2^16 in absolute value, so exact integer and rational conversions are
// cheap.
pub fn big_exponent_float_gen_var_2() -> Generator<BigExponentFloat> {
    Generator::new(
        &exhaustive_big_exponent_float_gen_var_2,
        &random_big_exponent_float_gen_var_2,
        &special_random_big_exponent_float_gen_var_2,
    )
}

pub fn big_exponent_float_gen_var_3() -> Generator<BigExponentFloat> {
    Generator::new(
        &exhaustive_big_exponent_float_gen_var_3,
        &random_big_exponent_float_gen_var_3,
        &special_random_big_exponent_float_gen_var_3,
    )
}

// -- (BigExponentFloat, RoundingMode) --

// The exponent is less than 2^16 in absolute value.
pub fn big_exponent_float_rounding_mode_pair_gen_var_1()
-> Generator<(BigExponentFloat, RoundingMode)> {
    Generator::new(
        &exhaustive_big_exponent_float_rounding_mode_pair_gen_var_1,
        &random_big_exponent_float_rounding_mode_pair_gen_var_1,
        &special_random_big_exponent_float_rounding_mode_pair_gen_var_1,
    )
}

// -- (BigExponentFloat, PrimitiveUnsigned) --

pub fn big_exponent_float_unsigned_pair_gen<T: PrimitiveUnsigned>()
-> Generator<(BigExponentFloat, T)> {
    Generator::new(
        &exhaustive_big_exponent_float_unsigned_pair_gen::<T>,
        &random_big_exponent_float_unsigned_pair_gen::<T>,
        &special_random_big_exponent_float_unsigned_pair_gen::<T>,
    )
}

pub fn big_exponent_float_signed_pair_gen<T: PrimitiveSigned>() -> Generator<(BigExponentFloat, T)>
{
    Generator::new(
        &exhaustive_big_exponent_float_signed_pair_gen::<T>,
        &random_big_exponent_float_signed_pair_gen::<T>,
        &special_random_big_exponent_float_signed_pair_gen::<T>,
    )
}

pub fn big_exponent_float_primitive_float_pair_gen<T: PrimitiveFloat>()
-> Generator<(BigExponentFloat, T)> {
    Generator::new(
        &exhaustive_big_exponent_float_primitive_float_pair_gen::<T>,
        &random_big_exponent_float_primitive_float_pair_gen::<T>,
        &special_random_big_exponent_float_primitive_float_pair_gen::<T>,
    )
}

pub fn big_exponent_float_gaussian_integer_pair_gen()
-> Generator<(BigExponentFloat, GaussianInteger)> {
    Generator::new(
        &exhaustive_big_exponent_float_gaussian_integer_pair_gen,
        &random_big_exponent_float_gaussian_integer_pair_gen,
        &special_random_big_exponent_float_gaussian_integer_pair_gen,
    )
}

pub fn big_exponent_float_gaussian_rational_pair_gen()
-> Generator<(BigExponentFloat, GaussianRational)> {
    Generator::new(
        &exhaustive_big_exponent_float_gaussian_rational_pair_gen,
        &random_big_exponent_float_gaussian_rational_pair_gen,
        &special_random_big_exponent_float_gaussian_rational_pair_gen,
    )
}

pub fn big_exponent_float_float_pair_gen() -> Generator<(BigExponentFloat, Float)> {
    Generator::new(
        &exhaustive_big_exponent_float_float_pair_gen,
        &random_big_exponent_float_float_pair_gen,
        &special_random_big_exponent_float_float_pair_gen,
    )
}

pub fn big_exponent_float_big_exponent_float_unsigned_triple_gen_var_1()
-> Generator<(BigExponentFloat, BigExponentFloat, u64)> {
    Generator::new(
        &exhaustive_big_exponent_float_big_exponent_float_unsigned_triple_gen_var_1,
        &random_big_exponent_float_big_exponent_float_unsigned_triple_gen_var_1,
        &special_random_big_exponent_float_big_exponent_float_unsigned_triple_gen_var_1,
    )
}

pub fn big_exponent_float_big_exponent_float_unsigned_rounding_mode_quadruple_gen_var_1()
-> Generator<(BigExponentFloat, BigExponentFloat, u64, RoundingMode)> {
    Generator::new(
        &exhaustive_big_exponent_float_big_exponent_float_unsigned_rounding_mode_quadruple_gen_var_1,
        &random_big_exponent_float_big_exponent_float_unsigned_rounding_mode_quadruple_gen_var_1,
        &special_random_big_exponent_float_big_exponent_float_unsigned_rounding_mode_quadruple_gen_var_1,
    )
}

pub fn big_exponent_float_big_exponent_float_unsigned_rounding_mode_quadruple_gen_var_2()
-> Generator<(BigExponentFloat, BigExponentFloat, u64, RoundingMode)> {
    Generator::new(
        &exhaustive_big_exponent_float_big_exponent_float_unsigned_rounding_mode_quadruple_gen_var_2,
        &random_big_exponent_float_big_exponent_float_unsigned_rounding_mode_quadruple_gen_var_2,
        &special_random_big_exponent_float_big_exponent_float_unsigned_rounding_mode_quadruple_gen_var_2,
    )
}

pub fn big_exponent_float_big_exponent_float_unsigned_rounding_mode_quadruple_gen_var_2_float()
-> Generator<(
    (Float, Float, u64, RoundingMode),
    (BigExponentFloat, BigExponentFloat, u64, RoundingMode),
)> {
    Generator::new(
        &|| {
            big_exponent_float_big_exponent_float_unsigned_rounding_mode_quadruple_float(
                exhaustive_big_exponent_float_big_exponent_float_unsigned_rounding_mode_quadruple_gen_var_2(),
            )
        },
        &|config| {
            big_exponent_float_big_exponent_float_unsigned_rounding_mode_quadruple_float(
                random_big_exponent_float_big_exponent_float_unsigned_rounding_mode_quadruple_gen_var_2(config),
            )
        },
        &|config| {
            big_exponent_float_big_exponent_float_unsigned_rounding_mode_quadruple_float(
                special_random_big_exponent_float_big_exponent_float_unsigned_rounding_mode_quadruple_gen_var_2(config),
            )
        },
    )
}

pub fn big_exponent_float_big_exponent_float_unsigned_rounding_mode_quadruple_gen_var_3()
-> Generator<(BigExponentFloat, BigExponentFloat, u64, RoundingMode)> {
    Generator::new(
        &exhaustive_big_exponent_float_big_exponent_float_unsigned_rounding_mode_quadruple_gen_var_3,
        &random_big_exponent_float_big_exponent_float_unsigned_rounding_mode_quadruple_gen_var_3,
        &special_random_big_exponent_float_big_exponent_float_unsigned_rounding_mode_quadruple_gen_var_3,
    )
}

pub fn big_exponent_float_big_exponent_float_unsigned_rounding_mode_quadruple_gen_var_3_float()
-> Generator<(
    (Float, Float, u64, RoundingMode),
    (BigExponentFloat, BigExponentFloat, u64, RoundingMode),
)> {
    Generator::new(
        &|| {
            big_exponent_float_big_exponent_float_unsigned_rounding_mode_quadruple_float(
                exhaustive_big_exponent_float_big_exponent_float_unsigned_rounding_mode_quadruple_gen_var_3(),
            )
        },
        &|config| {
            big_exponent_float_big_exponent_float_unsigned_rounding_mode_quadruple_float(
                random_big_exponent_float_big_exponent_float_unsigned_rounding_mode_quadruple_gen_var_3(config),
            )
        },
        &|config| {
            big_exponent_float_big_exponent_float_unsigned_rounding_mode_quadruple_float(
                special_random_big_exponent_float_big_exponent_float_unsigned_rounding_mode_quadruple_gen_var_3(config),
            )
        },
    )
}

pub fn big_exponent_float_big_exponent_float_unsigned_rounding_mode_quadruple_gen_var_4()
-> Generator<(BigExponentFloat, BigExponentFloat, u64, RoundingMode)> {
    Generator::new(
        &exhaustive_big_exponent_float_big_exponent_float_unsigned_rounding_mode_quadruple_gen_var_4,
        &random_big_exponent_float_big_exponent_float_unsigned_rounding_mode_quadruple_gen_var_4,
        &special_random_big_exponent_float_big_exponent_float_unsigned_rounding_mode_quadruple_gen_var_4,
    )
}

pub fn big_exponent_float_big_exponent_float_unsigned_rounding_mode_quadruple_gen_var_5()
-> Generator<(BigExponentFloat, BigExponentFloat, u64, RoundingMode)> {
    Generator::new(
        &exhaustive_big_exponent_float_big_exponent_float_unsigned_rounding_mode_quadruple_gen_var_5,
        &random_big_exponent_float_big_exponent_float_unsigned_rounding_mode_quadruple_gen_var_5,
        &special_random_big_exponent_float_big_exponent_float_unsigned_rounding_mode_quadruple_gen_var_5,
    )
}

pub fn big_exponent_float_big_exponent_float_unsigned_rounding_mode_quadruple_gen_var_4_float()
-> Generator<(
    (Float, Float, u64, RoundingMode),
    (BigExponentFloat, BigExponentFloat, u64, RoundingMode),
)> {
    Generator::new(
        &|| {
            big_exponent_float_big_exponent_float_unsigned_rounding_mode_quadruple_float(
                exhaustive_big_exponent_float_big_exponent_float_unsigned_rounding_mode_quadruple_gen_var_4(),
            )
        },
        &|config| {
            big_exponent_float_big_exponent_float_unsigned_rounding_mode_quadruple_float(
                random_big_exponent_float_big_exponent_float_unsigned_rounding_mode_quadruple_gen_var_4(config),
            )
        },
        &|config| {
            big_exponent_float_big_exponent_float_unsigned_rounding_mode_quadruple_float(
                special_random_big_exponent_float_big_exponent_float_unsigned_rounding_mode_quadruple_gen_var_4(config),
            )
        },
    )
}

pub fn big_exponent_float_big_exponent_float_unsigned_rounding_mode_quadruple_gen_var_5_float()
-> Generator<(
    (Float, Float, u64, RoundingMode),
    (BigExponentFloat, BigExponentFloat, u64, RoundingMode),
)> {
    Generator::new(
        &|| {
            big_exponent_float_big_exponent_float_unsigned_rounding_mode_quadruple_float(
                exhaustive_big_exponent_float_big_exponent_float_unsigned_rounding_mode_quadruple_gen_var_5(),
            )
        },
        &|config| {
            big_exponent_float_big_exponent_float_unsigned_rounding_mode_quadruple_float(
                random_big_exponent_float_big_exponent_float_unsigned_rounding_mode_quadruple_gen_var_5(config),
            )
        },
        &|config| {
            big_exponent_float_big_exponent_float_unsigned_rounding_mode_quadruple_float(
                special_random_big_exponent_float_big_exponent_float_unsigned_rounding_mode_quadruple_gen_var_5(config),
            )
        },
    )
}

pub fn big_exponent_float_rational_unsigned_triple_gen_var_1()
-> Generator<(BigExponentFloat, Rational, u64)> {
    Generator::new(
        &exhaustive_big_exponent_float_rational_unsigned_triple_gen_var_1,
        &random_big_exponent_float_rational_unsigned_triple_gen_var_1,
        &special_random_big_exponent_float_rational_unsigned_triple_gen_var_1,
    )
}

pub fn big_exponent_float_rational_unsigned_rounding_mode_quadruple_gen_var_1()
-> Generator<(BigExponentFloat, Rational, u64, RoundingMode)> {
    Generator::new(
        &exhaustive_big_exponent_float_rational_unsigned_rounding_mode_quadruple_gen_var_1,
        &random_big_exponent_float_rational_unsigned_rounding_mode_quadruple_gen_var_1,
        &special_random_big_exponent_float_rational_unsigned_rounding_mode_quadruple_gen_var_1,
    )
}

pub fn big_exponent_float_rational_unsigned_rounding_mode_quadruple_gen_var_2()
-> Generator<(BigExponentFloat, Rational, u64, RoundingMode)> {
    Generator::new(
        &exhaustive_big_exponent_float_rational_unsigned_rounding_mode_quadruple_gen_var_2,
        &random_big_exponent_float_rational_unsigned_rounding_mode_quadruple_gen_var_2,
        &special_random_big_exponent_float_rational_unsigned_rounding_mode_quadruple_gen_var_2,
    )
}

pub fn big_exponent_float_rational_unsigned_rounding_mode_quadruple_gen_var_2_float() -> Generator<
    (
        (Float, Rational, u64, RoundingMode),
        (BigExponentFloat, Rational, u64, RoundingMode),
    ),
> {
    Generator::new(
        &|| {
            big_exponent_float_rational_unsigned_rounding_mode_quadruple_float(
                exhaustive_big_exponent_float_rational_unsigned_rounding_mode_quadruple_gen_var_2(),
            )
        },
        &|config| {
            big_exponent_float_rational_unsigned_rounding_mode_quadruple_float(
                random_big_exponent_float_rational_unsigned_rounding_mode_quadruple_gen_var_2(
                    config,
                ),
            )
        },
        &|config| {
            big_exponent_float_rational_unsigned_rounding_mode_quadruple_float(
                special_random_big_exponent_float_rational_unsigned_rounding_mode_quadruple_gen_var_2(config),
            )
        },
    )
}

pub fn big_exponent_float_rational_unsigned_rounding_mode_quadruple_gen_var_3()
-> Generator<(BigExponentFloat, Rational, u64, RoundingMode)> {
    Generator::new(
        &exhaustive_big_exponent_float_rational_unsigned_rounding_mode_quadruple_gen_var_3,
        &random_big_exponent_float_rational_unsigned_rounding_mode_quadruple_gen_var_3,
        &special_random_big_exponent_float_rational_unsigned_rounding_mode_quadruple_gen_var_3,
    )
}

pub fn big_exponent_float_rational_unsigned_rounding_mode_quadruple_gen_var_3_float() -> Generator<
    (
        (Float, Rational, u64, RoundingMode),
        (BigExponentFloat, Rational, u64, RoundingMode),
    ),
> {
    Generator::new(
        &|| {
            big_exponent_float_rational_unsigned_rounding_mode_quadruple_float(
                exhaustive_big_exponent_float_rational_unsigned_rounding_mode_quadruple_gen_var_3(),
            )
        },
        &|config| {
            big_exponent_float_rational_unsigned_rounding_mode_quadruple_float(
                random_big_exponent_float_rational_unsigned_rounding_mode_quadruple_gen_var_3(
                    config,
                ),
            )
        },
        &|config| {
            big_exponent_float_rational_unsigned_rounding_mode_quadruple_float(
                special_random_big_exponent_float_rational_unsigned_rounding_mode_quadruple_gen_var_3(config),
            )
        },
    )
}

pub fn big_exponent_float_rational_unsigned_rounding_mode_quadruple_gen_var_4()
-> Generator<(BigExponentFloat, Rational, u64, RoundingMode)> {
    Generator::new(
        &exhaustive_big_exponent_float_rational_unsigned_rounding_mode_quadruple_gen_var_4,
        &random_big_exponent_float_rational_unsigned_rounding_mode_quadruple_gen_var_4,
        &special_random_big_exponent_float_rational_unsigned_rounding_mode_quadruple_gen_var_4,
    )
}

pub fn big_exponent_float_rational_unsigned_rounding_mode_quadruple_gen_var_4_float() -> Generator<
    (
        (Float, Rational, u64, RoundingMode),
        (BigExponentFloat, Rational, u64, RoundingMode),
    ),
> {
    Generator::new(
        &|| {
            big_exponent_float_rational_unsigned_rounding_mode_quadruple_float(
                exhaustive_big_exponent_float_rational_unsigned_rounding_mode_quadruple_gen_var_4(),
            )
        },
        &|config| {
            big_exponent_float_rational_unsigned_rounding_mode_quadruple_float(
                random_big_exponent_float_rational_unsigned_rounding_mode_quadruple_gen_var_4(
                    config,
                ),
            )
        },
        &|config| {
            big_exponent_float_rational_unsigned_rounding_mode_quadruple_float(
                special_random_big_exponent_float_rational_unsigned_rounding_mode_quadruple_gen_var_4(config),
            )
        },
    )
}

pub fn big_exponent_float_rational_unsigned_rounding_mode_quadruple_gen_var_5()
-> Generator<(BigExponentFloat, Rational, u64, RoundingMode)> {
    Generator::new(
        &exhaustive_big_exponent_float_rational_unsigned_rounding_mode_quadruple_gen_var_5,
        &random_big_exponent_float_rational_unsigned_rounding_mode_quadruple_gen_var_5,
        &special_random_big_exponent_float_rational_unsigned_rounding_mode_quadruple_gen_var_5,
    )
}

pub fn big_exponent_float_rational_unsigned_rounding_mode_quadruple_gen_var_5_float() -> Generator<
    (
        (Float, Rational, u64, RoundingMode),
        (BigExponentFloat, Rational, u64, RoundingMode),
    ),
> {
    Generator::new(
        &|| {
            big_exponent_float_rational_unsigned_rounding_mode_quadruple_float(
                exhaustive_big_exponent_float_rational_unsigned_rounding_mode_quadruple_gen_var_5(),
            )
        },
        &|config| {
            big_exponent_float_rational_unsigned_rounding_mode_quadruple_float(
                random_big_exponent_float_rational_unsigned_rounding_mode_quadruple_gen_var_5(
                    config,
                ),
            )
        },
        &|config| {
            big_exponent_float_rational_unsigned_rounding_mode_quadruple_float(
                special_random_big_exponent_float_rational_unsigned_rounding_mode_quadruple_gen_var_5(config),
            )
        },
    )
}

pub fn big_exponent_float_rational_unsigned_rounding_mode_quadruple_gen_var_6()
-> Generator<(BigExponentFloat, Rational, u64, RoundingMode)> {
    Generator::new(
        &exhaustive_big_exponent_float_rational_unsigned_rounding_mode_quadruple_gen_var_6,
        &random_big_exponent_float_rational_unsigned_rounding_mode_quadruple_gen_var_6,
        &special_random_big_exponent_float_rational_unsigned_rounding_mode_quadruple_gen_var_6,
    )
}

pub fn big_exponent_float_rational_unsigned_rounding_mode_quadruple_gen_var_6_float() -> Generator<
    (
        (Float, Rational, u64, RoundingMode),
        (BigExponentFloat, Rational, u64, RoundingMode),
    ),
> {
    Generator::new(
        &|| {
            big_exponent_float_rational_unsigned_rounding_mode_quadruple_float(
                exhaustive_big_exponent_float_rational_unsigned_rounding_mode_quadruple_gen_var_6(),
            )
        },
        &|config| {
            big_exponent_float_rational_unsigned_rounding_mode_quadruple_float(
                random_big_exponent_float_rational_unsigned_rounding_mode_quadruple_gen_var_6(
                    config,
                ),
            )
        },
        &|config| {
            big_exponent_float_rational_unsigned_rounding_mode_quadruple_float(
                special_random_big_exponent_float_rational_unsigned_rounding_mode_quadruple_gen_var_6(config),
            )
        },
    )
}

pub fn big_exponent_float_rational_unsigned_rounding_mode_quadruple_gen_var_7()
-> Generator<(BigExponentFloat, Rational, u64, RoundingMode)> {
    Generator::new(
        &exhaustive_big_exponent_float_rational_unsigned_rounding_mode_quadruple_gen_var_7,
        &random_big_exponent_float_rational_unsigned_rounding_mode_quadruple_gen_var_7,
        &special_random_big_exponent_float_rational_unsigned_rounding_mode_quadruple_gen_var_7,
    )
}

pub fn big_exponent_float_rational_unsigned_rounding_mode_quadruple_gen_var_7_float() -> Generator<
    (
        (Float, Rational, u64, RoundingMode),
        (BigExponentFloat, Rational, u64, RoundingMode),
    ),
> {
    Generator::new(
        &|| {
            big_exponent_float_rational_unsigned_rounding_mode_quadruple_float(
                exhaustive_big_exponent_float_rational_unsigned_rounding_mode_quadruple_gen_var_7(),
            )
        },
        &|config| {
            big_exponent_float_rational_unsigned_rounding_mode_quadruple_float(
                random_big_exponent_float_rational_unsigned_rounding_mode_quadruple_gen_var_7(
                    config,
                ),
            )
        },
        &|config| {
            big_exponent_float_rational_unsigned_rounding_mode_quadruple_float(special_random_big_exponent_float_rational_unsigned_rounding_mode_quadruple_gen_var_7(config))
        },
    )
}

pub fn big_exponent_float_rational_unsigned_rounding_mode_quadruple_gen_var_8()
-> Generator<(BigExponentFloat, Rational, u64, RoundingMode)> {
    Generator::new(
        &exhaustive_big_exponent_float_rational_unsigned_rounding_mode_quadruple_gen_var_8,
        &random_big_exponent_float_rational_unsigned_rounding_mode_quadruple_gen_var_8,
        &special_random_big_exponent_float_rational_unsigned_rounding_mode_quadruple_gen_var_8,
    )
}

pub fn big_exponent_float_rational_unsigned_rounding_mode_quadruple_gen_var_8_float() -> Generator<
    (
        (Float, Rational, u64, RoundingMode),
        (BigExponentFloat, Rational, u64, RoundingMode),
    ),
> {
    Generator::new(
        &|| {
            big_exponent_float_rational_unsigned_rounding_mode_quadruple_float(
                exhaustive_big_exponent_float_rational_unsigned_rounding_mode_quadruple_gen_var_8(),
            )
        },
        &|config| {
            big_exponent_float_rational_unsigned_rounding_mode_quadruple_float(
                random_big_exponent_float_rational_unsigned_rounding_mode_quadruple_gen_var_8(
                    config,
                ),
            )
        },
        &|config| {
            big_exponent_float_rational_unsigned_rounding_mode_quadruple_float(special_random_big_exponent_float_rational_unsigned_rounding_mode_quadruple_gen_var_8(config))
        },
    )
}

pub fn big_exponent_float_rational_unsigned_rounding_mode_quadruple_gen_var_9()
-> Generator<(BigExponentFloat, Rational, u64, RoundingMode)> {
    Generator::new(
        &exhaustive_big_exponent_float_rational_unsigned_rounding_mode_quadruple_gen_var_9,
        &random_big_exponent_float_rational_unsigned_rounding_mode_quadruple_gen_var_9,
        &special_random_big_exponent_float_rational_unsigned_rounding_mode_quadruple_gen_var_9,
    )
}

pub fn big_exponent_float_rational_unsigned_rounding_mode_quadruple_gen_var_9_float() -> Generator<
    (
        (Float, Rational, u64, RoundingMode),
        (BigExponentFloat, Rational, u64, RoundingMode),
    ),
> {
    Generator::new(
        &|| {
            big_exponent_float_rational_unsigned_rounding_mode_quadruple_float(
                exhaustive_big_exponent_float_rational_unsigned_rounding_mode_quadruple_gen_var_9(),
            )
        },
        &|config| {
            big_exponent_float_rational_unsigned_rounding_mode_quadruple_float(
                random_big_exponent_float_rational_unsigned_rounding_mode_quadruple_gen_var_9(
                    config,
                ),
            )
        },
        &|config| {
            big_exponent_float_rational_unsigned_rounding_mode_quadruple_float(special_random_big_exponent_float_rational_unsigned_rounding_mode_quadruple_gen_var_9(config))
        },
    )
}

pub fn big_exponent_float_rational_unsigned_rounding_mode_quadruple_gen_var_10()
-> Generator<(BigExponentFloat, Rational, u64, RoundingMode)> {
    Generator::new(
        &exhaustive_big_exponent_float_rational_unsigned_rounding_mode_quadruple_gen_var_10,
        &random_big_exponent_float_rational_unsigned_rounding_mode_quadruple_gen_var_10,
        &special_random_big_exponent_float_rational_unsigned_rounding_mode_quadruple_gen_var_10,
    )
}

pub fn big_exponent_float_rational_unsigned_rounding_mode_quadruple_gen_var_10_float() -> Generator<
    (
        (Float, Rational, u64, RoundingMode),
        (BigExponentFloat, Rational, u64, RoundingMode),
    ),
> {
    Generator::new(
        &|| {
            big_exponent_float_rational_unsigned_rounding_mode_quadruple_float(
                exhaustive_big_exponent_float_rational_unsigned_rounding_mode_quadruple_gen_var_10(
                ),
            )
        },
        &|config| {
            big_exponent_float_rational_unsigned_rounding_mode_quadruple_float(
                random_big_exponent_float_rational_unsigned_rounding_mode_quadruple_gen_var_10(
                    config,
                ),
            )
        },
        &|config| {
            big_exponent_float_rational_unsigned_rounding_mode_quadruple_float(special_random_big_exponent_float_rational_unsigned_rounding_mode_quadruple_gen_var_10(config))
        },
    )
}

pub fn big_exponent_float_rational_unsigned_rounding_mode_quadruple_gen_var_11()
-> Generator<(BigExponentFloat, Rational, u64, RoundingMode)> {
    Generator::new(
        &exhaustive_big_exponent_float_rational_unsigned_rounding_mode_quadruple_gen_var_11,
        &random_big_exponent_float_rational_unsigned_rounding_mode_quadruple_gen_var_11,
        &special_random_big_exponent_float_rational_unsigned_rounding_mode_quadruple_gen_var_11,
    )
}

pub fn big_exponent_float_rational_unsigned_rounding_mode_quadruple_gen_var_11_float() -> Generator<
    (
        (Float, Rational, u64, RoundingMode),
        (BigExponentFloat, Rational, u64, RoundingMode),
    ),
> {
    Generator::new(
        &|| {
            big_exponent_float_rational_unsigned_rounding_mode_quadruple_float(
                exhaustive_big_exponent_float_rational_unsigned_rounding_mode_quadruple_gen_var_11(
                ),
            )
        },
        &|config| {
            big_exponent_float_rational_unsigned_rounding_mode_quadruple_float(
                random_big_exponent_float_rational_unsigned_rounding_mode_quadruple_gen_var_11(
                    config,
                ),
            )
        },
        &|config| {
            big_exponent_float_rational_unsigned_rounding_mode_quadruple_float(special_random_big_exponent_float_rational_unsigned_rounding_mode_quadruple_gen_var_11(config))
        },
    )
}

pub fn big_exponent_float_rational_unsigned_rounding_mode_quadruple_gen_var_12()
-> Generator<(BigExponentFloat, Rational, u64, RoundingMode)> {
    Generator::new(
        &exhaustive_big_exponent_float_rational_unsigned_rounding_mode_quadruple_gen_var_12,
        &random_big_exponent_float_rational_unsigned_rounding_mode_quadruple_gen_var_12,
        &special_random_big_exponent_float_rational_unsigned_rounding_mode_quadruple_gen_var_12,
    )
}

// All valid inputs to `BigExponentFloat::log_base_rational_base_prec_round`.
pub fn big_exponent_float_rational_unsigned_rounding_mode_quadruple_gen_var_13()
-> Generator<(BigExponentFloat, Rational, u64, RoundingMode)> {
    Generator::new(
        &exhaustive_big_exponent_float_rational_unsigned_rounding_mode_quadruple_gen_var_13,
        &random_big_exponent_float_rational_unsigned_rounding_mode_quadruple_gen_var_13,
        &special_random_big_exponent_float_rational_unsigned_rounding_mode_quadruple_gen_var_13,
    )
}

// Like `big_exponent_float_rational_unsigned_rounding_mode_quadruple_gen_var_13`, paired with the
// equal `Float`s, excluding `Exact`.
pub fn big_exponent_float_rational_unsigned_rounding_mode_quadruple_gen_var_13_float() -> Generator<
    (
        (Float, Rational, u64, RoundingMode),
        (BigExponentFloat, Rational, u64, RoundingMode),
    ),
> {
    Generator::new(
        &|| {
            big_exponent_float_value_unsigned_rounding_mode_quadruple_float(
                exhaustive_big_exponent_float_rational_unsigned_rounding_mode_quadruple_gen_var_13(
                ),
            )
        },
        &|config| {
            big_exponent_float_value_unsigned_rounding_mode_quadruple_float(
                random_big_exponent_float_rational_unsigned_rounding_mode_quadruple_gen_var_13(
                    config,
                ),
            )
        },
        &|config| {
            big_exponent_float_value_unsigned_rounding_mode_quadruple_float(special_random_big_exponent_float_rational_unsigned_rounding_mode_quadruple_gen_var_13(config))
        },
    )
}

// Like `big_exponent_float_rational_unsigned_rounding_mode_quadruple_gen_var_13`, but with x > 0,
// so that the logarithm is a real number.
pub fn big_exponent_float_rational_unsigned_rounding_mode_quadruple_gen_var_16()
-> Generator<(BigExponentFloat, Rational, u64, RoundingMode)> {
    Generator::new(
        &|| {
            let xs =
                exhaustive_big_exponent_float_rational_unsigned_rounding_mode_quadruple_gen_var_13(
                );
            Box::new(xs.filter(|(x, _, _, _)| *x > 0u32))
        },
        &|config| {
            let xs = random_big_exponent_float_rational_unsigned_rounding_mode_quadruple_gen_var_13(
                config,
            );
            Box::new(xs.filter(|(x, _, _, _)| *x > 0u32))
        },
        &|config| {
            let xs = special_random_big_exponent_float_rational_unsigned_rounding_mode_quadruple_gen_var_13(config);
            Box::new(xs.filter(|(x, _, _, _)| *x > 0u32))
        },
    )
}

// All valid inputs to `BigExponentFloat::log_base_rational_base_1_plus_x_prec_round`.
pub fn big_exponent_float_rational_unsigned_rounding_mode_quadruple_gen_var_14()
-> Generator<(BigExponentFloat, Rational, u64, RoundingMode)> {
    Generator::new(
        &exhaustive_big_exponent_float_rational_unsigned_rounding_mode_quadruple_gen_var_14,
        &random_big_exponent_float_rational_unsigned_rounding_mode_quadruple_gen_var_14,
        &special_random_big_exponent_float_rational_unsigned_rounding_mode_quadruple_gen_var_14,
    )
}

// Like `big_exponent_float_rational_unsigned_rounding_mode_quadruple_gen_var_14`, paired with the
// equal `Float`s, excluding `Exact`.
pub fn big_exponent_float_rational_unsigned_rounding_mode_quadruple_gen_var_14_float() -> Generator<
    (
        (Float, Rational, u64, RoundingMode),
        (BigExponentFloat, Rational, u64, RoundingMode),
    ),
> {
    Generator::new(
        &|| {
            big_exponent_float_value_unsigned_rounding_mode_quadruple_float(
                exhaustive_big_exponent_float_rational_unsigned_rounding_mode_quadruple_gen_var_14(
                ),
            )
        },
        &|config| {
            big_exponent_float_value_unsigned_rounding_mode_quadruple_float(
                random_big_exponent_float_rational_unsigned_rounding_mode_quadruple_gen_var_14(
                    config,
                ),
            )
        },
        &|config| {
            big_exponent_float_value_unsigned_rounding_mode_quadruple_float(special_random_big_exponent_float_rational_unsigned_rounding_mode_quadruple_gen_var_14(config))
        },
    )
}

// Like `big_exponent_float_rational_unsigned_rounding_mode_quadruple_gen_var_14`, but with x > -1,
// so that the logarithm is a real number.
pub fn big_exponent_float_rational_unsigned_rounding_mode_quadruple_gen_var_17()
-> Generator<(BigExponentFloat, Rational, u64, RoundingMode)> {
    Generator::new(
        &|| {
            let xs =
                exhaustive_big_exponent_float_rational_unsigned_rounding_mode_quadruple_gen_var_14(
                );
            Box::new(xs.filter(|(x, _, _, _)| *x > -1i32))
        },
        &|config| {
            let xs = random_big_exponent_float_rational_unsigned_rounding_mode_quadruple_gen_var_14(
                config,
            );
            Box::new(xs.filter(|(x, _, _, _)| *x > -1i32))
        },
        &|config| {
            let xs = special_random_big_exponent_float_rational_unsigned_rounding_mode_quadruple_gen_var_14(config);
            Box::new(xs.filter(|(x, _, _, _)| *x > -1i32))
        },
    )
}

// All valid inputs to `BigExponentFloat::log_base_rational_big_exponent_float_base_prec_round`
// (with the `Rational` as x and the `BigExponentFloat` as the base).
pub fn big_exponent_float_rational_unsigned_rounding_mode_quadruple_gen_var_15()
-> Generator<(BigExponentFloat, Rational, u64, RoundingMode)> {
    Generator::new(
        &exhaustive_big_exponent_float_rational_unsigned_rounding_mode_quadruple_gen_var_15,
        &random_big_exponent_float_rational_unsigned_rounding_mode_quadruple_gen_var_15,
        &special_random_big_exponent_float_rational_unsigned_rounding_mode_quadruple_gen_var_15,
    )
}

// Like `big_exponent_float_rational_unsigned_rounding_mode_quadruple_gen_var_15`, but with x > 0
// (the `Rational`) and a finite positive base other than 1, so that the logarithm is a real number.
pub fn big_exponent_float_rational_unsigned_rounding_mode_quadruple_gen_var_18()
-> Generator<(BigExponentFloat, Rational, u64, RoundingMode)> {
    Generator::new(
        &|| {
            let xs =
                exhaustive_big_exponent_float_rational_unsigned_rounding_mode_quadruple_gen_var_15(
                );
            Box::new(
                xs.filter(|(b, x, _, _)| *x > 0u32 && b.is_finite() && *b > 0u32 && *b != 1u32),
            )
        },
        &|config| {
            let xs = random_big_exponent_float_rational_unsigned_rounding_mode_quadruple_gen_var_15(
                config,
            );
            Box::new(
                xs.filter(|(b, x, _, _)| *x > 0u32 && b.is_finite() && *b > 0u32 && *b != 1u32),
            )
        },
        &|config| {
            let xs = special_random_big_exponent_float_rational_unsigned_rounding_mode_quadruple_gen_var_15(config);
            Box::new(
                xs.filter(|(b, x, _, _)| *x > 0u32 && b.is_finite() && *b > 0u32 && *b != 1u32),
            )
        },
    )
}

pub fn big_exponent_float_rational_unsigned_rounding_mode_quadruple_gen_var_12_float() -> Generator<
    (
        (Float, Rational, u64, RoundingMode),
        (BigExponentFloat, Rational, u64, RoundingMode),
    ),
> {
    Generator::new(
        &|| {
            big_exponent_float_rational_unsigned_rounding_mode_quadruple_float(
                exhaustive_big_exponent_float_rational_unsigned_rounding_mode_quadruple_gen_var_12(
                ),
            )
        },
        &|config| {
            big_exponent_float_rational_unsigned_rounding_mode_quadruple_float(
                random_big_exponent_float_rational_unsigned_rounding_mode_quadruple_gen_var_12(
                    config,
                ),
            )
        },
        &|config| {
            big_exponent_float_rational_unsigned_rounding_mode_quadruple_float(special_random_big_exponent_float_rational_unsigned_rounding_mode_quadruple_gen_var_12(config))
        },
    )
}

// Like `big_exponent_float_pair_gen`, keeping only pairs whose values have `Float` counterparts.
pub fn big_exponent_float_pair_gen_var_1_float()
-> Generator<((Float, Float), (BigExponentFloat, BigExponentFloat))> {
    Generator::new(
        &|| big_exponent_float_pair_float(exhaustive_big_exponent_float_pair_gen()),
        &|config| big_exponent_float_pair_float(random_big_exponent_float_pair_gen(config)),
        &|config| big_exponent_float_pair_float(special_random_big_exponent_float_pair_gen(config)),
    )
}

pub fn big_exponent_float_pair_gen() -> Generator<(BigExponentFloat, BigExponentFloat)> {
    Generator::new(
        &exhaustive_big_exponent_float_pair_gen,
        &random_big_exponent_float_pair_gen,
        &special_random_big_exponent_float_pair_gen,
    )
}

pub fn big_exponent_float_pair_gen_var_2() -> Generator<(BigExponentFloat, BigExponentFloat)> {
    Generator::new(
        &exhaustive_big_exponent_float_pair_gen_var_2,
        &random_big_exponent_float_pair_gen_var_2,
        &special_random_big_exponent_float_pair_gen_var_2,
    )
}

pub fn big_exponent_float_triple_gen()
-> Generator<(BigExponentFloat, BigExponentFloat, BigExponentFloat)> {
    Generator::new(
        &exhaustive_big_exponent_float_triple_gen,
        &random_big_exponent_float_triple_gen,
        &special_random_big_exponent_float_triple_gen,
    )
}

pub fn big_exponent_float_natural_pair_gen() -> Generator<(BigExponentFloat, Natural)> {
    Generator::new(
        &exhaustive_big_exponent_float_natural_pair_gen,
        &random_big_exponent_float_natural_pair_gen,
        &special_random_big_exponent_float_natural_pair_gen,
    )
}

pub fn big_exponent_float_integer_pair_gen() -> Generator<(BigExponentFloat, Integer)> {
    Generator::new(
        &exhaustive_big_exponent_float_integer_pair_gen,
        &random_big_exponent_float_integer_pair_gen,
        &special_random_big_exponent_float_integer_pair_gen,
    )
}

pub fn big_exponent_float_rational_pair_gen() -> Generator<(BigExponentFloat, Rational)> {
    Generator::new(
        &exhaustive_big_exponent_float_rational_pair_gen,
        &random_big_exponent_float_rational_pair_gen,
        &special_random_big_exponent_float_rational_pair_gen,
    )
}

// The unsigned is positive.
pub fn big_exponent_float_unsigned_pair_gen_var_1() -> Generator<(BigExponentFloat, u64)> {
    Generator::new(
        &exhaustive_big_exponent_float_unsigned_pair_gen_var_1,
        &random_big_exponent_float_unsigned_pair_gen_var_1,
        &special_random_big_exponent_float_unsigned_pair_gen_var_1,
    )
}

// -- (BigExponentFloat, PrimitiveUnsigned, RoundingMode) --

// The unsigned is positive, and the rounding mode is `Exact` only if rounding is exact.
pub fn big_exponent_float_unsigned_rounding_mode_triple_gen_var_1()
-> Generator<(BigExponentFloat, u64, RoundingMode)> {
    Generator::new(
        &exhaustive_big_exponent_float_unsigned_rounding_mode_triple_gen_var_1,
        &random_big_exponent_float_unsigned_rounding_mode_triple_gen_var_1,
        &special_random_big_exponent_float_unsigned_rounding_mode_triple_gen_var_1,
    )
}

pub fn big_exponent_float_unsigned_rounding_mode_triple_gen_var_2()
-> Generator<(BigExponentFloat, u64, RoundingMode)> {
    Generator::new(
        &exhaustive_big_exponent_float_unsigned_rounding_mode_triple_gen_var_2,
        &random_big_exponent_float_unsigned_rounding_mode_triple_gen_var_2,
        &special_random_big_exponent_float_unsigned_rounding_mode_triple_gen_var_2,
    )
}

pub fn big_exponent_float_unsigned_rounding_mode_triple_gen_var_3()
-> Generator<(BigExponentFloat, u64, RoundingMode)> {
    Generator::new(
        &exhaustive_big_exponent_float_unsigned_rounding_mode_triple_gen_var_3,
        &random_big_exponent_float_unsigned_rounding_mode_triple_gen_var_3,
        &special_random_big_exponent_float_unsigned_rounding_mode_triple_gen_var_3,
    )
}

pub fn big_exponent_float_unsigned_rounding_mode_triple_gen_var_4()
-> Generator<(BigExponentFloat, u64, RoundingMode)> {
    Generator::new(
        &exhaustive_big_exponent_float_unsigned_rounding_mode_triple_gen_var_4,
        &random_big_exponent_float_unsigned_rounding_mode_triple_gen_var_4,
        &special_random_big_exponent_float_unsigned_rounding_mode_triple_gen_var_4,
    )
}

pub fn big_exponent_float_big_exponent_float_unsigned_rounding_mode_quadruple_gen_var_7()
-> Generator<(BigExponentFloat, BigExponentFloat, u64, RoundingMode)> {
    Generator::new(
        &exhaustive_big_exponent_float_big_exponent_float_unsigned_rounding_mode_quadruple_gen_var_7,
        &random_big_exponent_float_big_exponent_float_unsigned_rounding_mode_quadruple_gen_var_7,
        &special_random_big_exponent_float_big_exponent_float_unsigned_rounding_mode_quadruple_gen_var_7,
    )
}

pub fn big_exponent_float_big_exponent_float_unsigned_rounding_mode_quadruple_gen_var_7_float()
-> Generator<(
    (Float, Float, u64, RoundingMode),
    (BigExponentFloat, BigExponentFloat, u64, RoundingMode),
)> {
    Generator::new(
        &|| {
            big_exponent_float_big_exponent_float_unsigned_rounding_mode_quadruple_float(exhaustive_big_exponent_float_big_exponent_float_unsigned_rounding_mode_quadruple_gen_var_7())
        },
        &|config| {
            big_exponent_float_big_exponent_float_unsigned_rounding_mode_quadruple_float(random_big_exponent_float_big_exponent_float_unsigned_rounding_mode_quadruple_gen_var_7(config))
        },
        &|config| {
            big_exponent_float_big_exponent_float_unsigned_rounding_mode_quadruple_float(special_random_big_exponent_float_big_exponent_float_unsigned_rounding_mode_quadruple_gen_var_7(config))
        },
    )
}

pub fn big_exponent_float_big_exponent_float_unsigned_rounding_mode_quadruple_gen_var_8()
-> Generator<(BigExponentFloat, BigExponentFloat, u64, RoundingMode)> {
    Generator::new(
        &exhaustive_big_exponent_float_big_exponent_float_unsigned_rounding_mode_quadruple_gen_var_8,
        &random_big_exponent_float_big_exponent_float_unsigned_rounding_mode_quadruple_gen_var_8,
        &special_random_big_exponent_float_big_exponent_float_unsigned_rounding_mode_quadruple_gen_var_8,
    )
}

pub fn big_exponent_float_big_exponent_float_unsigned_rounding_mode_quadruple_gen_var_8_float()
-> Generator<(
    (Float, Float, u64, RoundingMode),
    (BigExponentFloat, BigExponentFloat, u64, RoundingMode),
)> {
    Generator::new(
        &|| {
            big_exponent_float_big_exponent_float_unsigned_rounding_mode_quadruple_float(exhaustive_big_exponent_float_big_exponent_float_unsigned_rounding_mode_quadruple_gen_var_8())
        },
        &|config| {
            big_exponent_float_big_exponent_float_unsigned_rounding_mode_quadruple_float(random_big_exponent_float_big_exponent_float_unsigned_rounding_mode_quadruple_gen_var_8(config))
        },
        &|config| {
            big_exponent_float_big_exponent_float_unsigned_rounding_mode_quadruple_float(special_random_big_exponent_float_big_exponent_float_unsigned_rounding_mode_quadruple_gen_var_8(config))
        },
    )
}

pub fn big_exponent_float_big_exponent_float_unsigned_rounding_mode_quadruple_gen_var_9()
-> Generator<(BigExponentFloat, BigExponentFloat, u64, RoundingMode)> {
    Generator::new(
        &exhaustive_big_exponent_float_big_exponent_float_unsigned_rounding_mode_quadruple_gen_var_9,
        &random_big_exponent_float_big_exponent_float_unsigned_rounding_mode_quadruple_gen_var_9,
        &special_random_big_exponent_float_big_exponent_float_unsigned_rounding_mode_quadruple_gen_var_9,
    )
}

pub fn big_exponent_float_big_exponent_float_unsigned_rounding_mode_quadruple_gen_var_9_float()
-> Generator<(
    (Float, Float, u64, RoundingMode),
    (BigExponentFloat, BigExponentFloat, u64, RoundingMode),
)> {
    Generator::new(
        &|| {
            big_exponent_float_big_exponent_float_unsigned_rounding_mode_quadruple_float(exhaustive_big_exponent_float_big_exponent_float_unsigned_rounding_mode_quadruple_gen_var_9())
        },
        &|config| {
            big_exponent_float_big_exponent_float_unsigned_rounding_mode_quadruple_float(random_big_exponent_float_big_exponent_float_unsigned_rounding_mode_quadruple_gen_var_9(config))
        },
        &|config| {
            big_exponent_float_big_exponent_float_unsigned_rounding_mode_quadruple_float(special_random_big_exponent_float_big_exponent_float_unsigned_rounding_mode_quadruple_gen_var_9(config))
        },
    )
}

pub fn big_exponent_float_big_exponent_float_unsigned_rounding_mode_quadruple_gen_var_10()
-> Generator<(BigExponentFloat, BigExponentFloat, u64, RoundingMode)> {
    Generator::new(
        &exhaustive_big_exponent_float_big_exponent_float_unsigned_rounding_mode_quadruple_gen_var_10,
        &random_big_exponent_float_big_exponent_float_unsigned_rounding_mode_quadruple_gen_var_10,
        &special_random_big_exponent_float_big_exponent_float_unsigned_rounding_mode_quadruple_gen_var_10,
    )
}

// All valid inputs to `BigExponentFloat::log_base_big_exponent_float_base_prec_round`.
pub fn big_exponent_float_big_exponent_float_unsigned_rounding_mode_quadruple_gen_var_11()
-> Generator<(BigExponentFloat, BigExponentFloat, u64, RoundingMode)> {
    Generator::new(
        &exhaustive_big_exponent_float_big_exponent_float_unsigned_rounding_mode_quadruple_gen_var_11,
        &random_big_exponent_float_big_exponent_float_unsigned_rounding_mode_quadruple_gen_var_11,
        &special_random_big_exponent_float_big_exponent_float_unsigned_rounding_mode_quadruple_gen_var_11,
    )
}

// Like `big_exponent_float_big_exponent_float_unsigned_rounding_mode_quadruple_gen_var_11`, paired
// with the equal `Float`s, excluding `Exact`.
pub fn big_exponent_float_big_exponent_float_unsigned_rounding_mode_quadruple_gen_var_11_float()
-> Generator<(
    (Float, Float, u64, RoundingMode),
    (BigExponentFloat, BigExponentFloat, u64, RoundingMode),
)> {
    Generator::new(
        &|| {
            big_exponent_float_big_exponent_float_unsigned_rounding_mode_quadruple_float(exhaustive_big_exponent_float_big_exponent_float_unsigned_rounding_mode_quadruple_gen_var_11())
        },
        &|config| {
            big_exponent_float_big_exponent_float_unsigned_rounding_mode_quadruple_float(random_big_exponent_float_big_exponent_float_unsigned_rounding_mode_quadruple_gen_var_11(config))
        },
        &|config| {
            big_exponent_float_big_exponent_float_unsigned_rounding_mode_quadruple_float(special_random_big_exponent_float_big_exponent_float_unsigned_rounding_mode_quadruple_gen_var_11(config))
        },
    )
}

// Like `big_exponent_float_big_exponent_float_unsigned_rounding_mode_quadruple_gen_var_11`, but
// with x > 0 and a finite positive base other than 1, so that the logarithm is a real number.
pub fn big_exponent_float_big_exponent_float_unsigned_rounding_mode_quadruple_gen_var_13()
-> Generator<(BigExponentFloat, BigExponentFloat, u64, RoundingMode)> {
    Generator::new(
        &|| {
            let xs = exhaustive_big_exponent_float_big_exponent_float_unsigned_rounding_mode_quadruple_gen_var_11();
            Box::new(
                xs.filter(|(x, b, _, _)| *x > 0u32 && b.is_finite() && *b > 0u32 && *b != 1u32),
            )
        },
        &|config| {
            let xs = random_big_exponent_float_big_exponent_float_unsigned_rounding_mode_quadruple_gen_var_11(config);
            Box::new(
                xs.filter(|(x, b, _, _)| *x > 0u32 && b.is_finite() && *b > 0u32 && *b != 1u32),
            )
        },
        &|config| {
            let xs = special_random_big_exponent_float_big_exponent_float_unsigned_rounding_mode_quadruple_gen_var_11(config);
            Box::new(
                xs.filter(|(x, b, _, _)| *x > 0u32 && b.is_finite() && *b > 0u32 && *b != 1u32),
            )
        },
    )
}

// All valid inputs to `BigExponentFloat::agm_prec_round`.
pub fn big_exponent_float_big_exponent_float_unsigned_rounding_mode_quadruple_gen_var_15()
-> Generator<(BigExponentFloat, BigExponentFloat, u64, RoundingMode)> {
    Generator::new(
        &exhaustive_big_exponent_float_big_exponent_float_unsigned_rounding_mode_quadruple_gen_var_15,
        &random_big_exponent_float_big_exponent_float_unsigned_rounding_mode_quadruple_gen_var_15,
        &special_random_big_exponent_float_big_exponent_float_unsigned_rounding_mode_quadruple_gen_var_15,
    )
}

// Like `big_exponent_float_big_exponent_float_unsigned_rounding_mode_quadruple_gen_var_15`, paired
// with the equal `Float`s, excluding `Exact`.
pub fn big_exponent_float_big_exponent_float_unsigned_rounding_mode_quadruple_gen_var_15_float()
-> Generator<(
    (Float, Float, u64, RoundingMode),
    (BigExponentFloat, BigExponentFloat, u64, RoundingMode),
)> {
    Generator::new(
        &|| {
            big_exponent_float_big_exponent_float_unsigned_rounding_mode_quadruple_float(exhaustive_big_exponent_float_big_exponent_float_unsigned_rounding_mode_quadruple_gen_var_15())
        },
        &|config| {
            big_exponent_float_big_exponent_float_unsigned_rounding_mode_quadruple_float(random_big_exponent_float_big_exponent_float_unsigned_rounding_mode_quadruple_gen_var_15(config))
        },
        &|config| {
            big_exponent_float_big_exponent_float_unsigned_rounding_mode_quadruple_float(special_random_big_exponent_float_big_exponent_float_unsigned_rounding_mode_quadruple_gen_var_15(config))
        },
    )
}

// Like `big_exponent_float_big_exponent_float_unsigned_rounding_mode_quadruple_gen_var_15`, but
// with both arguments finite and positive, so that the AGM is a positive real number.
pub fn big_exponent_float_big_exponent_float_unsigned_rounding_mode_quadruple_gen_var_16()
-> Generator<(BigExponentFloat, BigExponentFloat, u64, RoundingMode)> {
    Generator::new(
        &|| {
            let xs = exhaustive_big_exponent_float_big_exponent_float_unsigned_rounding_mode_quadruple_gen_var_15();
            Box::new(
                xs.filter(|(x, y, _, _)| x.is_finite() && *x > 0u32 && y.is_finite() && *y > 0u32),
            )
        },
        &|config| {
            let xs = random_big_exponent_float_big_exponent_float_unsigned_rounding_mode_quadruple_gen_var_15(config);
            Box::new(
                xs.filter(|(x, y, _, _)| x.is_finite() && *x > 0u32 && y.is_finite() && *y > 0u32),
            )
        },
        &|config| {
            let xs = special_random_big_exponent_float_big_exponent_float_unsigned_rounding_mode_quadruple_gen_var_15(config);
            Box::new(
                xs.filter(|(x, y, _, _)| x.is_finite() && *x > 0u32 && y.is_finite() && *y > 0u32),
            )
        },
    )
}

// All valid inputs to `BigExponentFloat::agm_big_exponent_float_rational_prec_round`.
pub fn big_exponent_float_rational_unsigned_rounding_mode_quadruple_gen_var_19()
-> Generator<(BigExponentFloat, Rational, u64, RoundingMode)> {
    Generator::new(
        &exhaustive_big_exponent_float_rational_unsigned_rounding_mode_quadruple_gen_var_19,
        &random_big_exponent_float_rational_unsigned_rounding_mode_quadruple_gen_var_19,
        &special_random_big_exponent_float_rational_unsigned_rounding_mode_quadruple_gen_var_19,
    )
}

// All valid inputs to `BigExponentFloat::hypot_big_exponent_float_rational_prec_round`.
pub fn big_exponent_float_rational_unsigned_rounding_mode_quadruple_gen_var_23()
-> Generator<(BigExponentFloat, Rational, u64, RoundingMode)> {
    Generator::new(
        &exhaustive_big_exponent_float_rational_unsigned_rounding_mode_quadruple_gen_var_23,
        &random_big_exponent_float_rational_unsigned_rounding_mode_quadruple_gen_var_23,
        &special_random_big_exponent_float_rational_unsigned_rounding_mode_quadruple_gen_var_23,
    )
}

// Like `big_exponent_float_rational_unsigned_rounding_mode_quadruple_gen_var_19`, paired with the
// equal `Float`s, excluding `Exact`.
pub fn big_exponent_float_rational_unsigned_rounding_mode_quadruple_gen_var_19_float() -> Generator<
    (
        (Float, Rational, u64, RoundingMode),
        (BigExponentFloat, Rational, u64, RoundingMode),
    ),
> {
    Generator::new(
        &|| {
            big_exponent_float_rational_unsigned_rounding_mode_quadruple_float(
                exhaustive_big_exponent_float_rational_unsigned_rounding_mode_quadruple_gen_var_19(
                ),
            )
        },
        &|config| {
            big_exponent_float_rational_unsigned_rounding_mode_quadruple_float(
                random_big_exponent_float_rational_unsigned_rounding_mode_quadruple_gen_var_19(
                    config,
                ),
            )
        },
        &|config| {
            big_exponent_float_rational_unsigned_rounding_mode_quadruple_float(special_random_big_exponent_float_rational_unsigned_rounding_mode_quadruple_gen_var_19(config))
        },
    )
}

// Like `big_exponent_float_rational_unsigned_rounding_mode_quadruple_gen_var_19`, but with both
// arguments finite and positive, so that the AGM is a positive real number.
pub fn big_exponent_float_rational_unsigned_rounding_mode_quadruple_gen_var_20()
-> Generator<(BigExponentFloat, Rational, u64, RoundingMode)> {
    Generator::new(
        &|| {
            let xs =
                exhaustive_big_exponent_float_rational_unsigned_rounding_mode_quadruple_gen_var_19(
                );
            Box::new(xs.filter(|(x, y, _, _)| x.is_finite() && *x > 0u32 && *y > 0u32))
        },
        &|config| {
            let xs = random_big_exponent_float_rational_unsigned_rounding_mode_quadruple_gen_var_19(
                config,
            );
            Box::new(xs.filter(|(x, y, _, _)| x.is_finite() && *x > 0u32 && *y > 0u32))
        },
        &|config| {
            let xs = special_random_big_exponent_float_rational_unsigned_rounding_mode_quadruple_gen_var_19(config);
            Box::new(xs.filter(|(x, y, _, _)| x.is_finite() && *x > 0u32 && *y > 0u32))
        },
    )
}

// All valid inputs to `BigExponentFloat::log_base_big_exponent_float_base_1_plus_x_prec_round`.
pub fn big_exponent_float_big_exponent_float_unsigned_rounding_mode_quadruple_gen_var_12()
-> Generator<(BigExponentFloat, BigExponentFloat, u64, RoundingMode)> {
    Generator::new(
        &exhaustive_big_exponent_float_big_exponent_float_unsigned_rounding_mode_quadruple_gen_var_12,
        &random_big_exponent_float_big_exponent_float_unsigned_rounding_mode_quadruple_gen_var_12,
        &special_random_big_exponent_float_big_exponent_float_unsigned_rounding_mode_quadruple_gen_var_12,
    )
}

// Like `big_exponent_float_big_exponent_float_unsigned_rounding_mode_quadruple_gen_var_12`, paired
// with the equal `Float`s, excluding `Exact`.
pub fn big_exponent_float_big_exponent_float_unsigned_rounding_mode_quadruple_gen_var_12_float()
-> Generator<(
    (Float, Float, u64, RoundingMode),
    (BigExponentFloat, BigExponentFloat, u64, RoundingMode),
)> {
    Generator::new(
        &|| {
            big_exponent_float_big_exponent_float_unsigned_rounding_mode_quadruple_float(exhaustive_big_exponent_float_big_exponent_float_unsigned_rounding_mode_quadruple_gen_var_12())
        },
        &|config| {
            big_exponent_float_big_exponent_float_unsigned_rounding_mode_quadruple_float(random_big_exponent_float_big_exponent_float_unsigned_rounding_mode_quadruple_gen_var_12(config))
        },
        &|config| {
            big_exponent_float_big_exponent_float_unsigned_rounding_mode_quadruple_float(special_random_big_exponent_float_big_exponent_float_unsigned_rounding_mode_quadruple_gen_var_12(config))
        },
    )
}

// Like `big_exponent_float_big_exponent_float_unsigned_rounding_mode_quadruple_gen_var_12`, but
// with x > -1 and a finite positive base other than 1, so that the logarithm is a real number.
pub fn big_exponent_float_big_exponent_float_unsigned_rounding_mode_quadruple_gen_var_14()
-> Generator<(BigExponentFloat, BigExponentFloat, u64, RoundingMode)> {
    Generator::new(
        &|| {
            let xs = exhaustive_big_exponent_float_big_exponent_float_unsigned_rounding_mode_quadruple_gen_var_12();
            Box::new(
                xs.filter(|(x, b, _, _)| *x > -1i32 && b.is_finite() && *b > 0u32 && *b != 1u32),
            )
        },
        &|config| {
            let xs = random_big_exponent_float_big_exponent_float_unsigned_rounding_mode_quadruple_gen_var_12(config);
            Box::new(
                xs.filter(|(x, b, _, _)| *x > -1i32 && b.is_finite() && *b > 0u32 && *b != 1u32),
            )
        },
        &|config| {
            let xs = special_random_big_exponent_float_big_exponent_float_unsigned_rounding_mode_quadruple_gen_var_12(config);
            Box::new(
                xs.filter(|(x, b, _, _)| *x > -1i32 && b.is_finite() && *b > 0u32 && *b != 1u32),
            )
        },
    )
}

pub fn big_exponent_float_big_exponent_float_unsigned_rounding_mode_quadruple_gen_var_10_float()
-> Generator<(
    (Float, Float, u64, RoundingMode),
    (BigExponentFloat, BigExponentFloat, u64, RoundingMode),
)> {
    Generator::new(
        &|| {
            big_exponent_float_big_exponent_float_unsigned_rounding_mode_quadruple_float(exhaustive_big_exponent_float_big_exponent_float_unsigned_rounding_mode_quadruple_gen_var_10())
        },
        &|config| {
            big_exponent_float_big_exponent_float_unsigned_rounding_mode_quadruple_float(random_big_exponent_float_big_exponent_float_unsigned_rounding_mode_quadruple_gen_var_10(config))
        },
        &|config| {
            big_exponent_float_big_exponent_float_unsigned_rounding_mode_quadruple_float(special_random_big_exponent_float_big_exponent_float_unsigned_rounding_mode_quadruple_gen_var_10(config))
        },
    )
}

pub fn big_exponent_float_unsigned_rounding_mode_triple_gen_var_7()
-> Generator<(BigExponentFloat, u64, RoundingMode)> {
    Generator::new(
        &exhaustive_big_exponent_float_unsigned_rounding_mode_triple_gen_var_7,
        &random_big_exponent_float_unsigned_rounding_mode_triple_gen_var_7,
        &special_random_big_exponent_float_unsigned_rounding_mode_triple_gen_var_7,
    )
}

pub fn big_exponent_float_unsigned_rounding_mode_triple_gen_var_7_float() -> Generator<(
    (Float, u64, RoundingMode),
    (BigExponentFloat, u64, RoundingMode),
)> {
    Generator::new(
        &|| {
            big_exponent_float_unsigned_rounding_mode_triple_float_no_exact(
                exhaustive_big_exponent_float_unsigned_rounding_mode_triple_gen_var_7(),
            )
        },
        &|config| {
            big_exponent_float_unsigned_rounding_mode_triple_float_no_exact(
                random_big_exponent_float_unsigned_rounding_mode_triple_gen_var_7(config),
            )
        },
        &|config| {
            big_exponent_float_unsigned_rounding_mode_triple_float_no_exact(
                special_random_big_exponent_float_unsigned_rounding_mode_triple_gen_var_7(config),
            )
        },
    )
}

pub fn big_exponent_float_unsigned_rounding_mode_triple_gen_var_8()
-> Generator<(BigExponentFloat, u64, RoundingMode)> {
    Generator::new(
        &exhaustive_big_exponent_float_unsigned_rounding_mode_triple_gen_var_8,
        &random_big_exponent_float_unsigned_rounding_mode_triple_gen_var_8,
        &special_random_big_exponent_float_unsigned_rounding_mode_triple_gen_var_8,
    )
}

// All `(BigExponentFloat, u64, RoundingMode)` that are valid inputs to
// `BigExponentFloat::sin_prec_round` in a test; see `big_exponent_float_trig_prec_round_valid`.
pub fn big_exponent_float_unsigned_rounding_mode_triple_gen_var_21()
-> Generator<(BigExponentFloat, u64, RoundingMode)> {
    Generator::new(
        &exhaustive_big_exponent_float_unsigned_rounding_mode_triple_gen_var_21,
        &random_big_exponent_float_unsigned_rounding_mode_triple_gen_var_21,
        &special_random_big_exponent_float_unsigned_rounding_mode_triple_gen_var_21,
    )
}

// Like `big_exponent_float_unsigned_rounding_mode_triple_gen_var_21`, paired with the equal
// `Float`s, excluding `Exact`.
pub fn big_exponent_float_unsigned_rounding_mode_triple_gen_var_21_float() -> Generator<(
    (Float, u64, RoundingMode),
    (BigExponentFloat, u64, RoundingMode),
)> {
    Generator::new(
        &|| {
            big_exponent_float_unsigned_rounding_mode_triple_float_no_exact(
                exhaustive_big_exponent_float_unsigned_rounding_mode_triple_gen_var_21(),
            )
        },
        &|config| {
            big_exponent_float_unsigned_rounding_mode_triple_float_no_exact(
                random_big_exponent_float_unsigned_rounding_mode_triple_gen_var_21(config),
            )
        },
        &|config| {
            big_exponent_float_unsigned_rounding_mode_triple_float_no_exact(
                special_random_big_exponent_float_unsigned_rounding_mode_triple_gen_var_21(config),
            )
        },
    )
}

// All `(BigExponentFloat, u64, RoundingMode)` that are valid inputs to
// `BigExponentFloat::sin_pi_prec_round` in a test; see
// `big_exponent_float_trig_with_period_prec_round_valid`.
pub fn big_exponent_float_unsigned_rounding_mode_triple_gen_var_22()
-> Generator<(BigExponentFloat, u64, RoundingMode)> {
    Generator::new(
        &exhaustive_big_exponent_float_unsigned_rounding_mode_triple_gen_var_22,
        &random_big_exponent_float_unsigned_rounding_mode_triple_gen_var_22,
        &special_random_big_exponent_float_unsigned_rounding_mode_triple_gen_var_22,
    )
}

// All `(BigExponentFloat, u64)` that are valid inputs to `BigExponentFloat::sin_prec` in a test;
// see `big_exponent_float_trig_argument_is_small`.
pub fn big_exponent_float_unsigned_pair_gen_var_3() -> Generator<(BigExponentFloat, u64)> {
    Generator::new(
        &exhaustive_big_exponent_float_unsigned_pair_gen_var_3,
        &random_big_exponent_float_unsigned_pair_gen_var_3,
        &special_random_big_exponent_float_unsigned_pair_gen_var_3,
    )
}

// All `(BigExponentFloat, u64, u64, RoundingMode)` that are valid inputs to
// `BigExponentFloat::sin_with_period_prec_round` in a test; see
// `big_exponent_float_trig_with_period_prec_round_valid`.
pub fn big_exponent_float_unsigned_unsigned_rounding_mode_quadruple_gen_var_8()
-> Generator<(BigExponentFloat, u64, u64, RoundingMode)> {
    Generator::new(
        &exhaustive_big_exponent_float_unsigned_unsigned_rounding_mode_quadruple_gen_var_8,
        &random_big_exponent_float_unsigned_unsigned_rounding_mode_quadruple_gen_var_8,
        &special_random_big_exponent_float_unsigned_unsigned_rounding_mode_quadruple_gen_var_8,
    )
}

// Like `rational_unsigned_unsigned_rounding_mode_quadruple_gen_var_5`, but with `Exact` only when
// the argument or u is zero, so that it is valid for every forward trigonometric function with a
// period.
pub fn rational_unsigned_unsigned_rounding_mode_quadruple_gen_var_13()
-> Generator<(Rational, u64, u64, RoundingMode)> {
    Generator::new(
        &|| {
            Box::new(
                exhaustive_rational_unsigned_unsigned_rounding_mode_quadruple_gen_var_5()
                    .filter(|(x, u, _, rm)| *rm != RoundingMode::Exact || *x == 0u32 || *u == 0),
            )
        },
        &|config| {
            Box::new(
                random_rational_unsigned_unsigned_rounding_mode_quadruple_gen_var_5(config)
                    .filter(|(x, u, _, rm)| *rm != RoundingMode::Exact || *x == 0u32 || *u == 0),
            )
        },
        &|config| {
            Box::new(
                special_random_rational_unsigned_unsigned_rounding_mode_quadruple_gen_var_5(config)
                    .filter(|(x, u, _, rm)| *rm != RoundingMode::Exact || *x == 0u32 || *u == 0),
            )
        },
    )
}

// Like `big_exponent_float_unsigned_rounding_mode_triple_gen_var_22`, but with `Exact` only for a
// `NaN` argument, so that it is valid for every inverse trigonometric function.
pub fn big_exponent_float_unsigned_rounding_mode_triple_gen_var_23()
-> Generator<(BigExponentFloat, u64, RoundingMode)> {
    Generator::new(
        &|| {
            Box::new(
                exhaustive_big_exponent_float_unsigned_rounding_mode_triple_gen_var_22()
                    .filter(|(x, _, rm)| *rm != RoundingMode::Exact || x.is_nan()),
            )
        },
        &|config| {
            Box::new(
                random_big_exponent_float_unsigned_rounding_mode_triple_gen_var_22(config)
                    .filter(|(x, _, rm)| *rm != RoundingMode::Exact || x.is_nan()),
            )
        },
        &|config| {
            Box::new(
                special_random_big_exponent_float_unsigned_rounding_mode_triple_gen_var_22(config)
                    .filter(|(x, _, rm)| *rm != RoundingMode::Exact || x.is_nan()),
            )
        },
    )
}

// Like `big_exponent_float_unsigned_rounding_mode_triple_gen_var_23`, paired with the equal
// `Float`s, excluding `Exact`.
pub fn big_exponent_float_unsigned_rounding_mode_triple_gen_var_23_float() -> Generator<(
    (Float, u64, RoundingMode),
    (BigExponentFloat, u64, RoundingMode),
)> {
    Generator::new(
        &|| {
            big_exponent_float_unsigned_rounding_mode_triple_float_no_exact(Box::new(
                exhaustive_big_exponent_float_unsigned_rounding_mode_triple_gen_var_22()
                    .filter(|(_, _, rm)| *rm != RoundingMode::Exact),
            ))
        },
        &|config| {
            big_exponent_float_unsigned_rounding_mode_triple_float_no_exact(Box::new(
                random_big_exponent_float_unsigned_rounding_mode_triple_gen_var_22(config)
                    .filter(|(_, _, rm)| *rm != RoundingMode::Exact),
            ))
        },
        &|config| {
            big_exponent_float_unsigned_rounding_mode_triple_float_no_exact(Box::new(
                special_random_big_exponent_float_unsigned_rounding_mode_triple_gen_var_22(config)
                    .filter(|(_, _, rm)| *rm != RoundingMode::Exact),
            ))
        },
    )
}

// Like `big_exponent_float_unsigned_unsigned_rounding_mode_quadruple_gen_var_8`, but with `Exact`
// only for a `NaN` argument, so that it is valid for every inverse trigonometric function with a
// period.
pub fn big_exponent_float_unsigned_unsigned_rounding_mode_quadruple_gen_var_9()
-> Generator<(BigExponentFloat, u64, u64, RoundingMode)> {
    Generator::new(
        &|| {
            Box::new(
                exhaustive_big_exponent_float_unsigned_unsigned_rounding_mode_quadruple_gen_var_8()
                    .filter(|(x, _, _, rm)| *rm != RoundingMode::Exact || x.is_nan()),
            )
        },
        &|config| {
            Box::new(
                random_big_exponent_float_unsigned_unsigned_rounding_mode_quadruple_gen_var_8(
                    config,
                )
                .filter(|(x, _, _, rm)| *rm != RoundingMode::Exact || x.is_nan()),
            )
        },
        &|config| {
            Box::new(special_random_big_exponent_float_unsigned_unsigned_rounding_mode_quadruple_gen_var_8(config).filter(|(x, _, _, rm)| *rm != RoundingMode::Exact || x.is_nan()))
        },
    )
}

// Like `big_exponent_float_big_exponent_float_unsigned_rounding_mode_quadruple_gen_var_15`, but
// with `Exact` only when an argument is `NaN`, so that it is valid for `BigExponentFloat::atan2`.
pub fn big_exponent_float_big_exponent_float_unsigned_rounding_mode_quadruple_gen_var_17()
-> Generator<(BigExponentFloat, BigExponentFloat, u64, RoundingMode)> {
    Generator::new(
        &|| {
            Box::new(exhaustive_big_exponent_float_big_exponent_float_unsigned_rounding_mode_quadruple_gen_var_15().filter(|(y, x, _, rm)| *rm != RoundingMode::Exact || y.is_nan() || x.is_nan()))
        },
        &|config| {
            Box::new(random_big_exponent_float_big_exponent_float_unsigned_rounding_mode_quadruple_gen_var_15(config).filter(|(y, x, _, rm)| *rm != RoundingMode::Exact || y.is_nan() || x.is_nan()))
        },
        &|config| {
            Box::new(special_random_big_exponent_float_big_exponent_float_unsigned_rounding_mode_quadruple_gen_var_15(config).filter(|(y, x, _, rm)| *rm != RoundingMode::Exact || y.is_nan() || x.is_nan()))
        },
    )
}

// All `(BigExponentFloat, u64, RoundingMode)` that are valid inputs to
// `BigExponentFloat::exp_prec_round`, with exponents at most 2^10.
pub fn big_exponent_float_unsigned_rounding_mode_triple_gen_var_9()
-> Generator<(BigExponentFloat, u64, RoundingMode)> {
    Generator::new(
        &exhaustive_big_exponent_float_unsigned_rounding_mode_triple_gen_var_9,
        &random_big_exponent_float_unsigned_rounding_mode_triple_gen_var_9,
        &special_random_big_exponent_float_unsigned_rounding_mode_triple_gen_var_9,
    )
}

// All `(BigExponentFloat, u64, RoundingMode)` that are valid inputs to
// `BigExponentFloat::exp_x_minus_1_prec_round`, with exponents at most 2^10.
pub fn big_exponent_float_unsigned_rounding_mode_triple_gen_var_10()
-> Generator<(BigExponentFloat, u64, RoundingMode)> {
    Generator::new(
        &exhaustive_big_exponent_float_unsigned_rounding_mode_triple_gen_var_10,
        &random_big_exponent_float_unsigned_rounding_mode_triple_gen_var_10,
        &special_random_big_exponent_float_unsigned_rounding_mode_triple_gen_var_10,
    )
}

// All `(BigExponentFloat, u64, RoundingMode)` that are valid inputs to
// `BigExponentFloat::power_of_2_of_big_exponent_float_prec_round`, with exponents at most 2^10.
pub fn big_exponent_float_unsigned_rounding_mode_triple_gen_var_11()
-> Generator<(BigExponentFloat, u64, RoundingMode)> {
    Generator::new(
        &exhaustive_big_exponent_float_unsigned_rounding_mode_triple_gen_var_11,
        &random_big_exponent_float_unsigned_rounding_mode_triple_gen_var_11,
        &special_random_big_exponent_float_unsigned_rounding_mode_triple_gen_var_11,
    )
}

// All `(BigExponentFloat, u64, RoundingMode)` that are valid inputs to
// `BigExponentFloat::power_of_2_x_minus_1_prec_round`, with exponents at most 2^10.
pub fn big_exponent_float_unsigned_rounding_mode_triple_gen_var_12()
-> Generator<(BigExponentFloat, u64, RoundingMode)> {
    Generator::new(
        &exhaustive_big_exponent_float_unsigned_rounding_mode_triple_gen_var_12,
        &random_big_exponent_float_unsigned_rounding_mode_triple_gen_var_12,
        &special_random_big_exponent_float_unsigned_rounding_mode_triple_gen_var_12,
    )
}

// All `(BigExponentFloat, u64, RoundingMode)` that are valid inputs to
// `BigExponentFloat::power_of_10_of_big_exponent_float_prec_round`, with exponents at most 2^10.
pub fn big_exponent_float_unsigned_rounding_mode_triple_gen_var_13()
-> Generator<(BigExponentFloat, u64, RoundingMode)> {
    Generator::new(
        &exhaustive_big_exponent_float_unsigned_rounding_mode_triple_gen_var_13,
        &random_big_exponent_float_unsigned_rounding_mode_triple_gen_var_13,
        &special_random_big_exponent_float_unsigned_rounding_mode_triple_gen_var_13,
    )
}

// All `(BigExponentFloat, u64, RoundingMode)` that are valid inputs to
// `BigExponentFloat::power_of_10_x_minus_1_prec_round`, with exponents at most 2^10.
pub fn big_exponent_float_unsigned_rounding_mode_triple_gen_var_14()
-> Generator<(BigExponentFloat, u64, RoundingMode)> {
    Generator::new(
        &exhaustive_big_exponent_float_unsigned_rounding_mode_triple_gen_var_14,
        &random_big_exponent_float_unsigned_rounding_mode_triple_gen_var_14,
        &special_random_big_exponent_float_unsigned_rounding_mode_triple_gen_var_14,
    )
}

// All `(BigExponentFloat, u64, RoundingMode)` that are valid inputs to
// `BigExponentFloat::ln_prec_round`.
pub fn big_exponent_float_unsigned_rounding_mode_triple_gen_var_15()
-> Generator<(BigExponentFloat, u64, RoundingMode)> {
    Generator::new(
        &exhaustive_big_exponent_float_unsigned_rounding_mode_triple_gen_var_15,
        &random_big_exponent_float_unsigned_rounding_mode_triple_gen_var_15,
        &special_random_big_exponent_float_unsigned_rounding_mode_triple_gen_var_15,
    )
}

// All `(BigExponentFloat, u64, RoundingMode)` that are valid inputs to
// `BigExponentFloat::ln_1_plus_x_prec_round`.
pub fn big_exponent_float_unsigned_rounding_mode_triple_gen_var_16()
-> Generator<(BigExponentFloat, u64, RoundingMode)> {
    Generator::new(
        &exhaustive_big_exponent_float_unsigned_rounding_mode_triple_gen_var_16,
        &random_big_exponent_float_unsigned_rounding_mode_triple_gen_var_16,
        &special_random_big_exponent_float_unsigned_rounding_mode_triple_gen_var_16,
    )
}

// All `(BigExponentFloat, u64, RoundingMode)` that are valid inputs to
// `BigExponentFloat::log_base_2_prec_round`.
pub fn big_exponent_float_unsigned_rounding_mode_triple_gen_var_17()
-> Generator<(BigExponentFloat, u64, RoundingMode)> {
    Generator::new(
        &exhaustive_big_exponent_float_unsigned_rounding_mode_triple_gen_var_17,
        &random_big_exponent_float_unsigned_rounding_mode_triple_gen_var_17,
        &special_random_big_exponent_float_unsigned_rounding_mode_triple_gen_var_17,
    )
}

// All `(BigExponentFloat, u64, RoundingMode)` that are valid inputs to
// `BigExponentFloat::log_base_2_1_plus_x_prec_round`.
pub fn big_exponent_float_unsigned_rounding_mode_triple_gen_var_18()
-> Generator<(BigExponentFloat, u64, RoundingMode)> {
    Generator::new(
        &exhaustive_big_exponent_float_unsigned_rounding_mode_triple_gen_var_18,
        &random_big_exponent_float_unsigned_rounding_mode_triple_gen_var_18,
        &special_random_big_exponent_float_unsigned_rounding_mode_triple_gen_var_18,
    )
}

// All `(BigExponentFloat, u64, RoundingMode)` that are valid inputs to
// `BigExponentFloat::log_base_10_prec_round`.
pub fn big_exponent_float_unsigned_rounding_mode_triple_gen_var_19()
-> Generator<(BigExponentFloat, u64, RoundingMode)> {
    Generator::new(
        &exhaustive_big_exponent_float_unsigned_rounding_mode_triple_gen_var_19,
        &random_big_exponent_float_unsigned_rounding_mode_triple_gen_var_19,
        &special_random_big_exponent_float_unsigned_rounding_mode_triple_gen_var_19,
    )
}

// All `(BigExponentFloat, u64, RoundingMode)` that are valid inputs to
// `BigExponentFloat::log_base_10_1_plus_x_prec_round`.
pub fn big_exponent_float_unsigned_rounding_mode_triple_gen_var_20()
-> Generator<(BigExponentFloat, u64, RoundingMode)> {
    Generator::new(
        &exhaustive_big_exponent_float_unsigned_rounding_mode_triple_gen_var_20,
        &random_big_exponent_float_unsigned_rounding_mode_triple_gen_var_20,
        &special_random_big_exponent_float_unsigned_rounding_mode_triple_gen_var_20,
    )
}

// Like `big_exponent_float_unsigned_rounding_mode_triple_gen_var_15`, paired with the equal
// `Float`s, excluding `Exact`.
pub fn big_exponent_float_unsigned_rounding_mode_triple_gen_var_15_float() -> Generator<(
    (Float, u64, RoundingMode),
    (BigExponentFloat, u64, RoundingMode),
)> {
    Generator::new(
        &|| {
            big_exponent_float_unsigned_rounding_mode_triple_float_no_exact(
                exhaustive_big_exponent_float_unsigned_rounding_mode_triple_gen_var_15(),
            )
        },
        &|config| {
            big_exponent_float_unsigned_rounding_mode_triple_float_no_exact(
                random_big_exponent_float_unsigned_rounding_mode_triple_gen_var_15(config),
            )
        },
        &|config| {
            big_exponent_float_unsigned_rounding_mode_triple_float_no_exact(
                special_random_big_exponent_float_unsigned_rounding_mode_triple_gen_var_15(config),
            )
        },
    )
}

// All `(BigExponentFloat, u64, RoundingMode)` that are valid inputs to
// `BigExponentFloat::lambert_w0_prec_round` and `BigExponentFloat::lambert_w_minus_1_prec_round`.
pub fn big_exponent_float_unsigned_rounding_mode_triple_gen_var_24()
-> Generator<(BigExponentFloat, u64, RoundingMode)> {
    Generator::new(
        &exhaustive_big_exponent_float_unsigned_rounding_mode_triple_gen_var_24,
        &random_big_exponent_float_unsigned_rounding_mode_triple_gen_var_24,
        &special_random_big_exponent_float_unsigned_rounding_mode_triple_gen_var_24,
    )
}

// Like `big_exponent_float_unsigned_rounding_mode_triple_gen_var_24`, paired with the equal
// `Float`s, excluding `Exact`.
pub fn big_exponent_float_unsigned_rounding_mode_triple_gen_var_24_float() -> Generator<(
    (Float, u64, RoundingMode),
    (BigExponentFloat, u64, RoundingMode),
)> {
    Generator::new(
        &|| {
            big_exponent_float_unsigned_rounding_mode_triple_float_no_exact(
                exhaustive_big_exponent_float_unsigned_rounding_mode_triple_gen_var_24(),
            )
        },
        &|config| {
            big_exponent_float_unsigned_rounding_mode_triple_float_no_exact(
                random_big_exponent_float_unsigned_rounding_mode_triple_gen_var_24(config),
            )
        },
        &|config| {
            big_exponent_float_unsigned_rounding_mode_triple_float_no_exact(
                special_random_big_exponent_float_unsigned_rounding_mode_triple_gen_var_24(config),
            )
        },
    )
}

// Like `big_exponent_float_unsigned_rounding_mode_triple_gen_var_16`, paired with the equal
// `Float`s, excluding `Exact`.
pub fn big_exponent_float_unsigned_rounding_mode_triple_gen_var_16_float() -> Generator<(
    (Float, u64, RoundingMode),
    (BigExponentFloat, u64, RoundingMode),
)> {
    Generator::new(
        &|| {
            big_exponent_float_unsigned_rounding_mode_triple_float_no_exact(
                exhaustive_big_exponent_float_unsigned_rounding_mode_triple_gen_var_16(),
            )
        },
        &|config| {
            big_exponent_float_unsigned_rounding_mode_triple_float_no_exact(
                random_big_exponent_float_unsigned_rounding_mode_triple_gen_var_16(config),
            )
        },
        &|config| {
            big_exponent_float_unsigned_rounding_mode_triple_float_no_exact(
                special_random_big_exponent_float_unsigned_rounding_mode_triple_gen_var_16(config),
            )
        },
    )
}

// Like `big_exponent_float_unsigned_rounding_mode_triple_gen_var_17`, paired with the equal
// `Float`s, excluding `Exact`.
pub fn big_exponent_float_unsigned_rounding_mode_triple_gen_var_17_float() -> Generator<(
    (Float, u64, RoundingMode),
    (BigExponentFloat, u64, RoundingMode),
)> {
    Generator::new(
        &|| {
            big_exponent_float_unsigned_rounding_mode_triple_float_no_exact(
                exhaustive_big_exponent_float_unsigned_rounding_mode_triple_gen_var_17(),
            )
        },
        &|config| {
            big_exponent_float_unsigned_rounding_mode_triple_float_no_exact(
                random_big_exponent_float_unsigned_rounding_mode_triple_gen_var_17(config),
            )
        },
        &|config| {
            big_exponent_float_unsigned_rounding_mode_triple_float_no_exact(
                special_random_big_exponent_float_unsigned_rounding_mode_triple_gen_var_17(config),
            )
        },
    )
}

// Like `big_exponent_float_unsigned_rounding_mode_triple_gen_var_18`, paired with the equal
// `Float`s, excluding `Exact`.
pub fn big_exponent_float_unsigned_rounding_mode_triple_gen_var_18_float() -> Generator<(
    (Float, u64, RoundingMode),
    (BigExponentFloat, u64, RoundingMode),
)> {
    Generator::new(
        &|| {
            big_exponent_float_unsigned_rounding_mode_triple_float_no_exact(
                exhaustive_big_exponent_float_unsigned_rounding_mode_triple_gen_var_18(),
            )
        },
        &|config| {
            big_exponent_float_unsigned_rounding_mode_triple_float_no_exact(
                random_big_exponent_float_unsigned_rounding_mode_triple_gen_var_18(config),
            )
        },
        &|config| {
            big_exponent_float_unsigned_rounding_mode_triple_float_no_exact(
                special_random_big_exponent_float_unsigned_rounding_mode_triple_gen_var_18(config),
            )
        },
    )
}

// Like `big_exponent_float_unsigned_rounding_mode_triple_gen_var_19`, paired with the equal
// `Float`s, excluding `Exact`.
pub fn big_exponent_float_unsigned_rounding_mode_triple_gen_var_19_float() -> Generator<(
    (Float, u64, RoundingMode),
    (BigExponentFloat, u64, RoundingMode),
)> {
    Generator::new(
        &|| {
            big_exponent_float_unsigned_rounding_mode_triple_float_no_exact(
                exhaustive_big_exponent_float_unsigned_rounding_mode_triple_gen_var_19(),
            )
        },
        &|config| {
            big_exponent_float_unsigned_rounding_mode_triple_float_no_exact(
                random_big_exponent_float_unsigned_rounding_mode_triple_gen_var_19(config),
            )
        },
        &|config| {
            big_exponent_float_unsigned_rounding_mode_triple_float_no_exact(
                special_random_big_exponent_float_unsigned_rounding_mode_triple_gen_var_19(config),
            )
        },
    )
}

// Like `big_exponent_float_unsigned_rounding_mode_triple_gen_var_20`, paired with the equal
// `Float`s, excluding `Exact`.
pub fn big_exponent_float_unsigned_rounding_mode_triple_gen_var_20_float() -> Generator<(
    (Float, u64, RoundingMode),
    (BigExponentFloat, u64, RoundingMode),
)> {
    Generator::new(
        &|| {
            big_exponent_float_unsigned_rounding_mode_triple_float_no_exact(
                exhaustive_big_exponent_float_unsigned_rounding_mode_triple_gen_var_20(),
            )
        },
        &|config| {
            big_exponent_float_unsigned_rounding_mode_triple_float_no_exact(
                random_big_exponent_float_unsigned_rounding_mode_triple_gen_var_20(config),
            )
        },
        &|config| {
            big_exponent_float_unsigned_rounding_mode_triple_float_no_exact(
                special_random_big_exponent_float_unsigned_rounding_mode_triple_gen_var_20(config),
            )
        },
    )
}

// Like `big_exponent_float_unsigned_rounding_mode_triple_gen_var_9`, paired with the equal
// `Float`s, excluding `Exact` and the exponents above 29, where `Float`'s results may overflow.
pub fn big_exponent_float_unsigned_rounding_mode_triple_gen_var_9_float() -> Generator<(
    (Float, u64, RoundingMode),
    (BigExponentFloat, u64, RoundingMode),
)> {
    Generator::new(
        &|| {
            big_exponent_float_unsigned_rounding_mode_triple_float_no_exact(exponent_at_most(
                29,
                exhaustive_big_exponent_float_unsigned_rounding_mode_triple_gen_var_9(),
            ))
        },
        &|config| {
            big_exponent_float_unsigned_rounding_mode_triple_float_no_exact(exponent_at_most(
                29,
                random_big_exponent_float_unsigned_rounding_mode_triple_gen_var_9(config),
            ))
        },
        &|config| {
            big_exponent_float_unsigned_rounding_mode_triple_float_no_exact(exponent_at_most(
                29,
                special_random_big_exponent_float_unsigned_rounding_mode_triple_gen_var_9(config),
            ))
        },
    )
}

// Like `big_exponent_float_unsigned_rounding_mode_triple_gen_var_10`, paired with the equal
// `Float`s, excluding `Exact` and the exponents above 29, where `Float`'s results may overflow.
pub fn big_exponent_float_unsigned_rounding_mode_triple_gen_var_10_float() -> Generator<(
    (Float, u64, RoundingMode),
    (BigExponentFloat, u64, RoundingMode),
)> {
    Generator::new(
        &|| {
            big_exponent_float_unsigned_rounding_mode_triple_float_no_exact(exponent_at_most(
                29,
                exhaustive_big_exponent_float_unsigned_rounding_mode_triple_gen_var_10(),
            ))
        },
        &|config| {
            big_exponent_float_unsigned_rounding_mode_triple_float_no_exact(exponent_at_most(
                29,
                random_big_exponent_float_unsigned_rounding_mode_triple_gen_var_10(config),
            ))
        },
        &|config| {
            big_exponent_float_unsigned_rounding_mode_triple_float_no_exact(exponent_at_most(
                29,
                special_random_big_exponent_float_unsigned_rounding_mode_triple_gen_var_10(config),
            ))
        },
    )
}

// Like `big_exponent_float_unsigned_rounding_mode_triple_gen_var_11`, paired with the equal
// `Float`s, excluding `Exact` and the exponents above 29, where `Float`'s results may overflow.
pub fn big_exponent_float_unsigned_rounding_mode_triple_gen_var_11_float() -> Generator<(
    (Float, u64, RoundingMode),
    (BigExponentFloat, u64, RoundingMode),
)> {
    Generator::new(
        &|| {
            big_exponent_float_unsigned_rounding_mode_triple_float_no_exact(exponent_at_most(
                29,
                exhaustive_big_exponent_float_unsigned_rounding_mode_triple_gen_var_11(),
            ))
        },
        &|config| {
            big_exponent_float_unsigned_rounding_mode_triple_float_no_exact(exponent_at_most(
                29,
                random_big_exponent_float_unsigned_rounding_mode_triple_gen_var_11(config),
            ))
        },
        &|config| {
            big_exponent_float_unsigned_rounding_mode_triple_float_no_exact(exponent_at_most(
                29,
                special_random_big_exponent_float_unsigned_rounding_mode_triple_gen_var_11(config),
            ))
        },
    )
}

// Like `big_exponent_float_unsigned_rounding_mode_triple_gen_var_12`, paired with the equal
// `Float`s, excluding `Exact` and the exponents above 29, where `Float`'s results may overflow.
pub fn big_exponent_float_unsigned_rounding_mode_triple_gen_var_12_float() -> Generator<(
    (Float, u64, RoundingMode),
    (BigExponentFloat, u64, RoundingMode),
)> {
    Generator::new(
        &|| {
            big_exponent_float_unsigned_rounding_mode_triple_float_no_exact(exponent_at_most(
                29,
                exhaustive_big_exponent_float_unsigned_rounding_mode_triple_gen_var_12(),
            ))
        },
        &|config| {
            big_exponent_float_unsigned_rounding_mode_triple_float_no_exact(exponent_at_most(
                29,
                random_big_exponent_float_unsigned_rounding_mode_triple_gen_var_12(config),
            ))
        },
        &|config| {
            big_exponent_float_unsigned_rounding_mode_triple_float_no_exact(exponent_at_most(
                29,
                special_random_big_exponent_float_unsigned_rounding_mode_triple_gen_var_12(config),
            ))
        },
    )
}

// Like `big_exponent_float_unsigned_rounding_mode_triple_gen_var_13`, paired with the equal
// `Float`s, excluding `Exact` and the exponents above 28, where `Float`'s results may overflow.
pub fn big_exponent_float_unsigned_rounding_mode_triple_gen_var_13_float() -> Generator<(
    (Float, u64, RoundingMode),
    (BigExponentFloat, u64, RoundingMode),
)> {
    Generator::new(
        &|| {
            big_exponent_float_unsigned_rounding_mode_triple_float_no_exact(exponent_at_most(
                28,
                exhaustive_big_exponent_float_unsigned_rounding_mode_triple_gen_var_13(),
            ))
        },
        &|config| {
            big_exponent_float_unsigned_rounding_mode_triple_float_no_exact(exponent_at_most(
                28,
                random_big_exponent_float_unsigned_rounding_mode_triple_gen_var_13(config),
            ))
        },
        &|config| {
            big_exponent_float_unsigned_rounding_mode_triple_float_no_exact(exponent_at_most(
                28,
                special_random_big_exponent_float_unsigned_rounding_mode_triple_gen_var_13(config),
            ))
        },
    )
}

// Like `big_exponent_float_unsigned_rounding_mode_triple_gen_var_14`, paired with the equal
// `Float`s, excluding `Exact` and the exponents above 28, where `Float`'s results may overflow.
pub fn big_exponent_float_unsigned_rounding_mode_triple_gen_var_14_float() -> Generator<(
    (Float, u64, RoundingMode),
    (BigExponentFloat, u64, RoundingMode),
)> {
    Generator::new(
        &|| {
            big_exponent_float_unsigned_rounding_mode_triple_float_no_exact(exponent_at_most(
                28,
                exhaustive_big_exponent_float_unsigned_rounding_mode_triple_gen_var_14(),
            ))
        },
        &|config| {
            big_exponent_float_unsigned_rounding_mode_triple_float_no_exact(exponent_at_most(
                28,
                random_big_exponent_float_unsigned_rounding_mode_triple_gen_var_14(config),
            ))
        },
        &|config| {
            big_exponent_float_unsigned_rounding_mode_triple_float_no_exact(exponent_at_most(
                28,
                special_random_big_exponent_float_unsigned_rounding_mode_triple_gen_var_14(config),
            ))
        },
    )
}

// The triples whose `BigExponentFloat`'s exponent, if it has one, is at most `limit`.
fn exponent_at_most(
    limit: u32,
    xs: It<(BigExponentFloat, u64, RoundingMode)>,
) -> It<(BigExponentFloat, u64, RoundingMode)> {
    Box::new(xs.filter(move |(x, _, _)| x.get_exponent().is_none_or(|e| *e <= limit)))
}

pub fn big_exponent_float_unsigned_rounding_mode_triple_gen_var_8_float() -> Generator<(
    (Float, u64, RoundingMode),
    (BigExponentFloat, u64, RoundingMode),
)> {
    Generator::new(
        &|| {
            big_exponent_float_unsigned_rounding_mode_triple_float_no_exact(
                exhaustive_big_exponent_float_unsigned_rounding_mode_triple_gen_var_8(),
            )
        },
        &|config| {
            big_exponent_float_unsigned_rounding_mode_triple_float_no_exact(
                random_big_exponent_float_unsigned_rounding_mode_triple_gen_var_8(config),
            )
        },
        &|config| {
            big_exponent_float_unsigned_rounding_mode_triple_float_no_exact(
                special_random_big_exponent_float_unsigned_rounding_mode_triple_gen_var_8(config),
            )
        },
    )
}

pub fn big_exponent_float_unsigned_rounding_mode_triple_gen_var_5()
-> Generator<(BigExponentFloat, u64, RoundingMode)> {
    Generator::new(
        &exhaustive_big_exponent_float_unsigned_rounding_mode_triple_gen_var_5,
        &random_big_exponent_float_unsigned_rounding_mode_triple_gen_var_5,
        &special_random_big_exponent_float_unsigned_rounding_mode_triple_gen_var_5,
    )
}

pub fn big_exponent_float_unsigned_rounding_mode_triple_gen_var_5_float() -> Generator<(
    (Float, u64, RoundingMode),
    (BigExponentFloat, u64, RoundingMode),
)> {
    Generator::new(
        &|| {
            big_exponent_float_unsigned_rounding_mode_triple_float_no_exact(
                exhaustive_big_exponent_float_unsigned_rounding_mode_triple_gen_var_5(),
            )
        },
        &|config| {
            big_exponent_float_unsigned_rounding_mode_triple_float_no_exact(
                random_big_exponent_float_unsigned_rounding_mode_triple_gen_var_5(config),
            )
        },
        &|config| {
            big_exponent_float_unsigned_rounding_mode_triple_float_no_exact(
                special_random_big_exponent_float_unsigned_rounding_mode_triple_gen_var_5(config),
            )
        },
    )
}

pub fn big_exponent_float_unsigned_rounding_mode_triple_gen_var_6()
-> Generator<(BigExponentFloat, u64, RoundingMode)> {
    Generator::new(
        &exhaustive_big_exponent_float_unsigned_rounding_mode_triple_gen_var_6,
        &random_big_exponent_float_unsigned_rounding_mode_triple_gen_var_6,
        &special_random_big_exponent_float_unsigned_rounding_mode_triple_gen_var_6,
    )
}

pub fn big_exponent_float_unsigned_rounding_mode_triple_gen_var_6_float() -> Generator<(
    (Float, u64, RoundingMode),
    (BigExponentFloat, u64, RoundingMode),
)> {
    Generator::new(
        &|| {
            big_exponent_float_unsigned_rounding_mode_triple_float_no_exact(
                exhaustive_big_exponent_float_unsigned_rounding_mode_triple_gen_var_6(),
            )
        },
        &|config| {
            big_exponent_float_unsigned_rounding_mode_triple_float_no_exact(
                random_big_exponent_float_unsigned_rounding_mode_triple_gen_var_6(config),
            )
        },
        &|config| {
            big_exponent_float_unsigned_rounding_mode_triple_float_no_exact(
                special_random_big_exponent_float_unsigned_rounding_mode_triple_gen_var_6(config),
            )
        },
    )
}

pub fn big_exponent_float_big_exponent_float_unsigned_rounding_mode_quadruple_gen_var_6()
-> Generator<(BigExponentFloat, BigExponentFloat, u64, RoundingMode)> {
    Generator::new(
        &exhaustive_big_exponent_float_big_exponent_float_unsigned_rounding_mode_quadruple_gen_var_6,
        &random_big_exponent_float_big_exponent_float_unsigned_rounding_mode_quadruple_gen_var_6,
        &special_random_big_exponent_float_big_exponent_float_unsigned_rounding_mode_quadruple_gen_var_6,
    )
}

pub fn big_exponent_float_big_exponent_float_unsigned_rounding_mode_quadruple_gen_var_6_float()
-> Generator<(
    (Float, Float, u64, RoundingMode),
    (BigExponentFloat, BigExponentFloat, u64, RoundingMode),
)> {
    Generator::new(
        &|| {
            big_exponent_float_big_exponent_float_unsigned_rounding_mode_quadruple_float(exhaustive_big_exponent_float_big_exponent_float_unsigned_rounding_mode_quadruple_gen_var_6())
        },
        &|config| {
            big_exponent_float_big_exponent_float_unsigned_rounding_mode_quadruple_float(random_big_exponent_float_big_exponent_float_unsigned_rounding_mode_quadruple_gen_var_6(config))
        },
        &|config| {
            big_exponent_float_big_exponent_float_unsigned_rounding_mode_quadruple_float(special_random_big_exponent_float_big_exponent_float_unsigned_rounding_mode_quadruple_gen_var_6(config))
        },
    )
}

pub fn big_exponent_float_unsigned_pair_gen_var_2() -> Generator<(BigExponentFloat, u64)> {
    Generator::new(
        &exhaustive_big_exponent_float_unsigned_pair_gen_var_2,
        &random_big_exponent_float_unsigned_pair_gen_var_2,
        &special_random_big_exponent_float_unsigned_pair_gen_var_2,
    )
}

pub fn big_exponent_float_unsigned_unsigned_triple_gen_var_1()
-> Generator<(BigExponentFloat, u64, u64)> {
    Generator::new(
        &exhaustive_big_exponent_float_unsigned_unsigned_triple_gen_var_1,
        &random_big_exponent_float_unsigned_unsigned_triple_gen_var_1,
        &special_random_big_exponent_float_unsigned_unsigned_triple_gen_var_1,
    )
}

pub fn big_exponent_float_unsigned_unsigned_rounding_mode_quadruple_gen_var_1()
-> Generator<(BigExponentFloat, u64, u64, RoundingMode)> {
    Generator::new(
        &exhaustive_big_exponent_float_unsigned_unsigned_rounding_mode_quadruple_gen_var_1,
        &random_big_exponent_float_unsigned_unsigned_rounding_mode_quadruple_gen_var_1,
        &special_random_big_exponent_float_unsigned_unsigned_rounding_mode_quadruple_gen_var_1,
    )
}

pub fn big_exponent_float_unsigned_unsigned_rounding_mode_quadruple_gen_var_1_float() -> Generator<
    (
        (Float, u64, u64, RoundingMode),
        (BigExponentFloat, u64, u64, RoundingMode),
    ),
> {
    Generator::new(
        &|| {
            big_exponent_float_value_unsigned_rounding_mode_quadruple_float(
                exhaustive_big_exponent_float_unsigned_unsigned_rounding_mode_quadruple_gen_var_1(),
            )
        },
        &|config| {
            big_exponent_float_value_unsigned_rounding_mode_quadruple_float(
                random_big_exponent_float_unsigned_unsigned_rounding_mode_quadruple_gen_var_1(
                    config,
                ),
            )
        },
        &|config| {
            big_exponent_float_value_unsigned_rounding_mode_quadruple_float(special_random_big_exponent_float_unsigned_unsigned_rounding_mode_quadruple_gen_var_1(config))
        },
    )
}

pub fn big_exponent_float_unsigned_unsigned_rounding_mode_quadruple_gen_var_2()
-> Generator<(BigExponentFloat, u64, u64, RoundingMode)> {
    Generator::new(
        &exhaustive_big_exponent_float_unsigned_unsigned_rounding_mode_quadruple_gen_var_2,
        &random_big_exponent_float_unsigned_unsigned_rounding_mode_quadruple_gen_var_2,
        &special_random_big_exponent_float_unsigned_unsigned_rounding_mode_quadruple_gen_var_2,
    )
}

pub fn big_exponent_float_unsigned_unsigned_rounding_mode_quadruple_gen_var_2_float() -> Generator<
    (
        (Float, u64, u64, RoundingMode),
        (BigExponentFloat, u64, u64, RoundingMode),
    ),
> {
    Generator::new(
        &|| {
            big_exponent_float_value_unsigned_rounding_mode_quadruple_float(
                exhaustive_big_exponent_float_unsigned_unsigned_rounding_mode_quadruple_gen_var_2(),
            )
        },
        &|config| {
            big_exponent_float_value_unsigned_rounding_mode_quadruple_float(
                random_big_exponent_float_unsigned_unsigned_rounding_mode_quadruple_gen_var_2(
                    config,
                ),
            )
        },
        &|config| {
            big_exponent_float_value_unsigned_rounding_mode_quadruple_float(special_random_big_exponent_float_unsigned_unsigned_rounding_mode_quadruple_gen_var_2(config))
        },
    )
}

pub fn big_exponent_float_unsigned_unsigned_rounding_mode_quadruple_gen_var_3()
-> Generator<(BigExponentFloat, u64, u64, RoundingMode)> {
    Generator::new(
        &exhaustive_big_exponent_float_unsigned_unsigned_rounding_mode_quadruple_gen_var_3,
        &random_big_exponent_float_unsigned_unsigned_rounding_mode_quadruple_gen_var_3,
        &special_random_big_exponent_float_unsigned_unsigned_rounding_mode_quadruple_gen_var_3,
    )
}

// All valid inputs to `BigExponentFloat::log_base_prec_round`.
pub fn big_exponent_float_unsigned_unsigned_rounding_mode_quadruple_gen_var_4()
-> Generator<(BigExponentFloat, u64, u64, RoundingMode)> {
    Generator::new(
        &exhaustive_big_exponent_float_unsigned_unsigned_rounding_mode_quadruple_gen_var_4,
        &random_big_exponent_float_unsigned_unsigned_rounding_mode_quadruple_gen_var_4,
        &special_random_big_exponent_float_unsigned_unsigned_rounding_mode_quadruple_gen_var_4,
    )
}

// Like `big_exponent_float_unsigned_unsigned_rounding_mode_quadruple_gen_var_4`, paired with the
// equal `Float`s, excluding `Exact`.
pub fn big_exponent_float_unsigned_unsigned_rounding_mode_quadruple_gen_var_4_float() -> Generator<
    (
        (Float, u64, u64, RoundingMode),
        (BigExponentFloat, u64, u64, RoundingMode),
    ),
> {
    Generator::new(
        &|| {
            big_exponent_float_value_unsigned_rounding_mode_quadruple_float(
                exhaustive_big_exponent_float_unsigned_unsigned_rounding_mode_quadruple_gen_var_4(),
            )
        },
        &|config| {
            big_exponent_float_value_unsigned_rounding_mode_quadruple_float(
                random_big_exponent_float_unsigned_unsigned_rounding_mode_quadruple_gen_var_4(
                    config,
                ),
            )
        },
        &|config| {
            big_exponent_float_value_unsigned_rounding_mode_quadruple_float(special_random_big_exponent_float_unsigned_unsigned_rounding_mode_quadruple_gen_var_4(config))
        },
    )
}

// Like `big_exponent_float_unsigned_unsigned_rounding_mode_quadruple_gen_var_4`, but with x > 0, so
// that the logarithm is a real number.
pub fn big_exponent_float_unsigned_unsigned_rounding_mode_quadruple_gen_var_6()
-> Generator<(BigExponentFloat, u64, u64, RoundingMode)> {
    Generator::new(
        &|| {
            let xs =
                exhaustive_big_exponent_float_unsigned_unsigned_rounding_mode_quadruple_gen_var_4();
            Box::new(xs.filter(|(x, _, _, _)| *x > 0u32))
        },
        &|config| {
            let xs = random_big_exponent_float_unsigned_unsigned_rounding_mode_quadruple_gen_var_4(
                config,
            );
            Box::new(xs.filter(|(x, _, _, _)| *x > 0u32))
        },
        &|config| {
            let xs = special_random_big_exponent_float_unsigned_unsigned_rounding_mode_quadruple_gen_var_4(config);
            Box::new(xs.filter(|(x, _, _, _)| *x > 0u32))
        },
    )
}

// All valid inputs to `BigExponentFloat::log_base_1_plus_x_prec_round`.
pub fn big_exponent_float_unsigned_unsigned_rounding_mode_quadruple_gen_var_5()
-> Generator<(BigExponentFloat, u64, u64, RoundingMode)> {
    Generator::new(
        &exhaustive_big_exponent_float_unsigned_unsigned_rounding_mode_quadruple_gen_var_5,
        &random_big_exponent_float_unsigned_unsigned_rounding_mode_quadruple_gen_var_5,
        &special_random_big_exponent_float_unsigned_unsigned_rounding_mode_quadruple_gen_var_5,
    )
}

// Like `big_exponent_float_unsigned_unsigned_rounding_mode_quadruple_gen_var_5`, paired with the
// equal `Float`s, excluding `Exact`.
pub fn big_exponent_float_unsigned_unsigned_rounding_mode_quadruple_gen_var_5_float() -> Generator<
    (
        (Float, u64, u64, RoundingMode),
        (BigExponentFloat, u64, u64, RoundingMode),
    ),
> {
    Generator::new(
        &|| {
            big_exponent_float_value_unsigned_rounding_mode_quadruple_float(
                exhaustive_big_exponent_float_unsigned_unsigned_rounding_mode_quadruple_gen_var_5(),
            )
        },
        &|config| {
            big_exponent_float_value_unsigned_rounding_mode_quadruple_float(
                random_big_exponent_float_unsigned_unsigned_rounding_mode_quadruple_gen_var_5(
                    config,
                ),
            )
        },
        &|config| {
            big_exponent_float_value_unsigned_rounding_mode_quadruple_float(special_random_big_exponent_float_unsigned_unsigned_rounding_mode_quadruple_gen_var_5(config))
        },
    )
}

// Like `big_exponent_float_unsigned_unsigned_rounding_mode_quadruple_gen_var_5`, but with x > -1,
// so that the logarithm is a real number.
pub fn big_exponent_float_unsigned_unsigned_rounding_mode_quadruple_gen_var_7()
-> Generator<(BigExponentFloat, u64, u64, RoundingMode)> {
    Generator::new(
        &|| {
            let xs =
                exhaustive_big_exponent_float_unsigned_unsigned_rounding_mode_quadruple_gen_var_5();
            Box::new(xs.filter(|(x, _, _, _)| *x > -1i32))
        },
        &|config| {
            let xs = random_big_exponent_float_unsigned_unsigned_rounding_mode_quadruple_gen_var_5(
                config,
            );
            Box::new(xs.filter(|(x, _, _, _)| *x > -1i32))
        },
        &|config| {
            let xs = special_random_big_exponent_float_unsigned_unsigned_rounding_mode_quadruple_gen_var_5(config);
            Box::new(xs.filter(|(x, _, _, _)| *x > -1i32))
        },
    )
}

pub fn big_exponent_float_unsigned_unsigned_rounding_mode_quadruple_gen_var_3_float() -> Generator<
    (
        (Float, u64, u64, RoundingMode),
        (BigExponentFloat, u64, u64, RoundingMode),
    ),
> {
    Generator::new(
        &|| {
            big_exponent_float_value_unsigned_rounding_mode_quadruple_float(
                exhaustive_big_exponent_float_unsigned_unsigned_rounding_mode_quadruple_gen_var_3(),
            )
        },
        &|config| {
            big_exponent_float_value_unsigned_rounding_mode_quadruple_float(
                random_big_exponent_float_unsigned_unsigned_rounding_mode_quadruple_gen_var_3(
                    config,
                ),
            )
        },
        &|config| {
            big_exponent_float_value_unsigned_rounding_mode_quadruple_float(special_random_big_exponent_float_unsigned_unsigned_rounding_mode_quadruple_gen_var_3(config))
        },
    )
}

pub fn big_exponent_float_signed_unsigned_triple_gen_var_1()
-> Generator<(BigExponentFloat, i64, u64)> {
    Generator::new(
        &exhaustive_big_exponent_float_signed_unsigned_triple_gen_var_1,
        &random_big_exponent_float_signed_unsigned_triple_gen_var_1,
        &special_random_big_exponent_float_signed_unsigned_triple_gen_var_1,
    )
}

pub fn big_exponent_float_signed_unsigned_rounding_mode_quadruple_gen_var_1()
-> Generator<(BigExponentFloat, i64, u64, RoundingMode)> {
    Generator::new(
        &exhaustive_big_exponent_float_signed_unsigned_rounding_mode_quadruple_gen_var_1,
        &random_big_exponent_float_signed_unsigned_rounding_mode_quadruple_gen_var_1,
        &special_random_big_exponent_float_signed_unsigned_rounding_mode_quadruple_gen_var_1,
    )
}

pub fn big_exponent_float_signed_unsigned_rounding_mode_quadruple_gen_var_1_float() -> Generator<(
    (Float, i64, u64, RoundingMode),
    (BigExponentFloat, i64, u64, RoundingMode),
)> {
    Generator::new(
        &|| {
            big_exponent_float_value_unsigned_rounding_mode_quadruple_float(
                exhaustive_big_exponent_float_signed_unsigned_rounding_mode_quadruple_gen_var_1(),
            )
        },
        &|config| {
            big_exponent_float_value_unsigned_rounding_mode_quadruple_float(
                random_big_exponent_float_signed_unsigned_rounding_mode_quadruple_gen_var_1(config),
            )
        },
        &|config| {
            big_exponent_float_value_unsigned_rounding_mode_quadruple_float(
                special_random_big_exponent_float_signed_unsigned_rounding_mode_quadruple_gen_var_1(
                    config,
                ),
            )
        },
    )
}

pub fn big_exponent_float_signed_unsigned_rounding_mode_quadruple_gen_var_2()
-> Generator<(BigExponentFloat, i64, u64, RoundingMode)> {
    Generator::new(
        &exhaustive_big_exponent_float_signed_unsigned_rounding_mode_quadruple_gen_var_2,
        &random_big_exponent_float_signed_unsigned_rounding_mode_quadruple_gen_var_2,
        &special_random_big_exponent_float_signed_unsigned_rounding_mode_quadruple_gen_var_2,
    )
}

// All `(BigExponentFloat, i64, u64, RoundingMode)` that are valid inputs to
// `BigExponentFloat::log_base_power_of_2_prec_round`.
pub fn big_exponent_float_signed_unsigned_rounding_mode_quadruple_gen_var_3()
-> Generator<(BigExponentFloat, i64, u64, RoundingMode)> {
    Generator::new(
        &exhaustive_big_exponent_float_signed_unsigned_rounding_mode_quadruple_gen_var_3,
        &random_big_exponent_float_signed_unsigned_rounding_mode_quadruple_gen_var_3,
        &special_random_big_exponent_float_signed_unsigned_rounding_mode_quadruple_gen_var_3,
    )
}

// All `(BigExponentFloat, i64, u64, RoundingMode)` that are valid inputs to
// `BigExponentFloat::log_base_power_of_2_1_plus_x_prec_round`.
pub fn big_exponent_float_signed_unsigned_rounding_mode_quadruple_gen_var_4()
-> Generator<(BigExponentFloat, i64, u64, RoundingMode)> {
    Generator::new(
        &exhaustive_big_exponent_float_signed_unsigned_rounding_mode_quadruple_gen_var_4,
        &random_big_exponent_float_signed_unsigned_rounding_mode_quadruple_gen_var_4,
        &special_random_big_exponent_float_signed_unsigned_rounding_mode_quadruple_gen_var_4,
    )
}

// All valid inputs to `BigExponentFloat::compound_prec_round`.
pub fn big_exponent_float_signed_unsigned_rounding_mode_quadruple_gen_var_5()
-> Generator<(BigExponentFloat, i64, u64, RoundingMode)> {
    Generator::new(
        &exhaustive_big_exponent_float_signed_unsigned_rounding_mode_quadruple_gen_var_5,
        &random_big_exponent_float_signed_unsigned_rounding_mode_quadruple_gen_var_5,
        &special_random_big_exponent_float_signed_unsigned_rounding_mode_quadruple_gen_var_5,
    )
}

// Like `big_exponent_float_signed_unsigned_rounding_mode_quadruple_gen_var_5`, paired with the
// equal `Float`s, excluding `Exact`.
pub fn big_exponent_float_signed_unsigned_rounding_mode_quadruple_gen_var_5_float() -> Generator<(
    (Float, i64, u64, RoundingMode),
    (BigExponentFloat, i64, u64, RoundingMode),
)> {
    Generator::new(
        &|| {
            big_exponent_float_value_unsigned_rounding_mode_quadruple_float(
                exhaustive_big_exponent_float_signed_unsigned_rounding_mode_quadruple_gen_var_5(),
            )
        },
        &|config| {
            big_exponent_float_value_unsigned_rounding_mode_quadruple_float(
                random_big_exponent_float_signed_unsigned_rounding_mode_quadruple_gen_var_5(config),
            )
        },
        &|config| {
            big_exponent_float_value_unsigned_rounding_mode_quadruple_float(
                special_random_big_exponent_float_signed_unsigned_rounding_mode_quadruple_gen_var_5(
                    config,
                ),
            )
        },
    )
}

// Like `big_exponent_float_signed_unsigned_rounding_mode_quadruple_gen_var_3`, paired with the
// equal `Float`s, excluding `Exact`.
pub fn big_exponent_float_signed_unsigned_rounding_mode_quadruple_gen_var_3_float() -> Generator<(
    (Float, i64, u64, RoundingMode),
    (BigExponentFloat, i64, u64, RoundingMode),
)> {
    Generator::new(
        &|| {
            big_exponent_float_value_unsigned_rounding_mode_quadruple_float(
                exhaustive_big_exponent_float_signed_unsigned_rounding_mode_quadruple_gen_var_3(),
            )
        },
        &|config| {
            big_exponent_float_value_unsigned_rounding_mode_quadruple_float(
                random_big_exponent_float_signed_unsigned_rounding_mode_quadruple_gen_var_3(config),
            )
        },
        &|config| {
            big_exponent_float_value_unsigned_rounding_mode_quadruple_float(
                special_random_big_exponent_float_signed_unsigned_rounding_mode_quadruple_gen_var_3(
                    config,
                ),
            )
        },
    )
}

// Like `big_exponent_float_signed_unsigned_rounding_mode_quadruple_gen_var_4`, paired with the
// equal `Float`s, excluding `Exact`.
pub fn big_exponent_float_signed_unsigned_rounding_mode_quadruple_gen_var_4_float() -> Generator<(
    (Float, i64, u64, RoundingMode),
    (BigExponentFloat, i64, u64, RoundingMode),
)> {
    Generator::new(
        &|| {
            big_exponent_float_value_unsigned_rounding_mode_quadruple_float(
                exhaustive_big_exponent_float_signed_unsigned_rounding_mode_quadruple_gen_var_4(),
            )
        },
        &|config| {
            big_exponent_float_value_unsigned_rounding_mode_quadruple_float(
                random_big_exponent_float_signed_unsigned_rounding_mode_quadruple_gen_var_4(config),
            )
        },
        &|config| {
            big_exponent_float_value_unsigned_rounding_mode_quadruple_float(
                special_random_big_exponent_float_signed_unsigned_rounding_mode_quadruple_gen_var_4(
                    config,
                ),
            )
        },
    )
}

pub fn big_exponent_float_signed_unsigned_rounding_mode_quadruple_gen_var_2_float() -> Generator<(
    (Float, i64, u64, RoundingMode),
    (BigExponentFloat, i64, u64, RoundingMode),
)> {
    Generator::new(
        &|| {
            big_exponent_float_value_unsigned_rounding_mode_quadruple_float(
                exhaustive_big_exponent_float_signed_unsigned_rounding_mode_quadruple_gen_var_2(),
            )
        },
        &|config| {
            big_exponent_float_value_unsigned_rounding_mode_quadruple_float(
                random_big_exponent_float_signed_unsigned_rounding_mode_quadruple_gen_var_2(config),
            )
        },
        &|config| {
            big_exponent_float_value_unsigned_rounding_mode_quadruple_float(
                special_random_big_exponent_float_signed_unsigned_rounding_mode_quadruple_gen_var_2(
                    config,
                ),
            )
        },
    )
}

pub fn big_exponent_float_integer_unsigned_triple_gen_var_1()
-> Generator<(BigExponentFloat, Integer, u64)> {
    Generator::new(
        &exhaustive_big_exponent_float_integer_unsigned_triple_gen_var_1,
        &random_big_exponent_float_integer_unsigned_triple_gen_var_1,
        &special_random_big_exponent_float_integer_unsigned_triple_gen_var_1,
    )
}

pub fn big_exponent_float_integer_unsigned_rounding_mode_quadruple_gen_var_1()
-> Generator<(BigExponentFloat, Integer, u64, RoundingMode)> {
    Generator::new(
        &exhaustive_big_exponent_float_integer_unsigned_rounding_mode_quadruple_gen_var_1,
        &random_big_exponent_float_integer_unsigned_rounding_mode_quadruple_gen_var_1,
        &special_random_big_exponent_float_integer_unsigned_rounding_mode_quadruple_gen_var_1,
    )
}

pub fn big_exponent_float_integer_unsigned_rounding_mode_quadruple_gen_var_1_float() -> Generator<(
    (Float, Integer, u64, RoundingMode),
    (BigExponentFloat, Integer, u64, RoundingMode),
)> {
    Generator::new(
        &|| {
            big_exponent_float_value_unsigned_rounding_mode_quadruple_float(
                exhaustive_big_exponent_float_integer_unsigned_rounding_mode_quadruple_gen_var_1(),
            )
        },
        &|config| {
            big_exponent_float_value_unsigned_rounding_mode_quadruple_float(
                random_big_exponent_float_integer_unsigned_rounding_mode_quadruple_gen_var_1(
                    config,
                ),
            )
        },
        &|config| {
            big_exponent_float_value_unsigned_rounding_mode_quadruple_float(special_random_big_exponent_float_integer_unsigned_rounding_mode_quadruple_gen_var_1(config))
        },
    )
}

pub fn big_exponent_float_unsigned_rounding_mode_triple_gen_var_2_float() -> Generator<(
    (Float, u64, RoundingMode),
    (BigExponentFloat, u64, RoundingMode),
)> {
    Generator::new(
        &|| {
            big_exponent_float_unsigned_rounding_mode_triple_float_no_exact(
                exhaustive_big_exponent_float_unsigned_rounding_mode_triple_gen_var_2(),
            )
        },
        &|config| {
            big_exponent_float_unsigned_rounding_mode_triple_float_no_exact(
                random_big_exponent_float_unsigned_rounding_mode_triple_gen_var_2(config),
            )
        },
        &|config| {
            big_exponent_float_unsigned_rounding_mode_triple_float_no_exact(
                special_random_big_exponent_float_unsigned_rounding_mode_triple_gen_var_2(config),
            )
        },
    )
}

pub fn big_exponent_float_unsigned_rounding_mode_triple_gen_var_3_float() -> Generator<(
    (Float, u64, RoundingMode),
    (BigExponentFloat, u64, RoundingMode),
)> {
    Generator::new(
        &|| {
            big_exponent_float_unsigned_rounding_mode_triple_float_no_exact(
                exhaustive_big_exponent_float_unsigned_rounding_mode_triple_gen_var_3(),
            )
        },
        &|config| {
            big_exponent_float_unsigned_rounding_mode_triple_float_no_exact(
                random_big_exponent_float_unsigned_rounding_mode_triple_gen_var_3(config),
            )
        },
        &|config| {
            big_exponent_float_unsigned_rounding_mode_triple_float_no_exact(
                special_random_big_exponent_float_unsigned_rounding_mode_triple_gen_var_3(config),
            )
        },
    )
}

pub fn big_exponent_float_unsigned_rounding_mode_triple_gen_var_4_float() -> Generator<(
    (Float, u64, RoundingMode),
    (BigExponentFloat, u64, RoundingMode),
)> {
    Generator::new(
        &|| {
            big_exponent_float_unsigned_rounding_mode_triple_float_no_exact(
                exhaustive_big_exponent_float_unsigned_rounding_mode_triple_gen_var_4(),
            )
        },
        &|config| {
            big_exponent_float_unsigned_rounding_mode_triple_float_no_exact(
                random_big_exponent_float_unsigned_rounding_mode_triple_gen_var_4(config),
            )
        },
        &|config| {
            big_exponent_float_unsigned_rounding_mode_triple_float_no_exact(
                special_random_big_exponent_float_unsigned_rounding_mode_triple_gen_var_4(config),
            )
        },
    )
}

// Like `big_exponent_float_unsigned_rounding_mode_triple_gen_var_1`, keeping only exponents in
// `Float`'s range, and pairing each triple with the `Float` triple of the same values.
pub fn big_exponent_float_unsigned_rounding_mode_triple_gen_var_1_float() -> Generator<(
    (Float, u64, RoundingMode),
    (BigExponentFloat, u64, RoundingMode),
)> {
    Generator::new(
        &|| {
            big_exponent_float_unsigned_rounding_mode_triple_float(
                exhaustive_big_exponent_float_unsigned_rounding_mode_triple_gen_var_1(),
            )
        },
        &|config| {
            big_exponent_float_unsigned_rounding_mode_triple_float(
                random_big_exponent_float_unsigned_rounding_mode_triple_gen_var_1(config),
            )
        },
        &|config| {
            big_exponent_float_unsigned_rounding_mode_triple_float(
                special_random_big_exponent_float_unsigned_rounding_mode_triple_gen_var_1(config),
            )
        },
    )
}

// -- Float --

pub fn float_gen() -> Generator<Float> {
    Generator::new(
        &exhaustive_float_gen,
        &random_float_gen,
        &special_random_float_gen,
    )
}

pub fn float_gen_rm() -> Generator<(rug::Float, Float)> {
    Generator::new(
        &|| float_rm(exhaustive_float_gen()),
        &|config| float_rm(random_float_gen(config)),
        &|config| float_rm(special_random_float_gen(config)),
    )
}

// All positive finite floats (not including positive zero).
pub fn float_gen_var_1() -> Generator<Float> {
    Generator::new(
        &exhaustive_float_gen_var_1,
        &random_float_gen_var_1,
        &special_random_float_gen_var_1,
    )
}

// All floats except NaN.
pub fn float_gen_var_2() -> Generator<Float> {
    Generator::new(
        &exhaustive_float_gen_var_2,
        &random_float_gen_var_2,
        &special_random_float_gen_var_2,
    )
}

pub fn float_gen_var_2_rm() -> Generator<(rug::Float, Float)> {
    Generator::new(
        &|| float_rm(exhaustive_float_gen_var_2()),
        &|config| float_rm(random_float_gen_var_2(config)),
        &|config| float_rm(special_random_float_gen_var_2(config)),
    )
}

// All nonzero finite floats.
pub fn float_gen_var_3() -> Generator<Float> {
    Generator::new(
        &exhaustive_float_gen_var_3,
        &random_float_gen_var_3,
        &special_random_float_gen_var_3,
    )
}

// All finite floats.
pub fn float_gen_var_4() -> Generator<Float> {
    Generator::new(
        &exhaustive_float_gen_var_4,
        &random_float_gen_var_4,
        &special_random_float_gen_var_4,
    )
}

// All non-negative finite floats.
pub fn float_gen_var_5() -> Generator<Float> {
    Generator::new(
        &exhaustive_float_gen_var_5,
        &random_float_gen_var_5,
        &special_random_float_gen_var_5,
    )
}

// All floats with a precision less than `Limb::WIDTH`.
pub fn float_gen_var_6() -> Generator<Float> {
    Generator::new(
        &exhaustive_float_gen_var_6,
        &random_float_gen_var_6,
        &special_random_float_gen_var_6,
    )
}

// All floats with precision `Limb::WIDTH`.
pub fn float_gen_var_7() -> Generator<Float> {
    Generator::new(
        &exhaustive_float_gen_var_7,
        &random_float_gen_var_7,
        &special_random_float_gen_var_7,
    )
}

// All floats with a precision greater than `Limb::WIDTH` and less than `Limb::WIDTH` * 2.
pub fn float_gen_var_8() -> Generator<Float> {
    Generator::new(
        &exhaustive_float_gen_var_8,
        &random_float_gen_var_8,
        &special_random_float_gen_var_8,
    )
}

// All floats with precision `Limb::WIDTH` * 2.
pub fn float_gen_var_9() -> Generator<Float> {
    Generator::new(
        &exhaustive_float_gen_var_9,
        &random_float_gen_var_9,
        &special_random_float_gen_var_9,
    )
}

// All floats with a precision greater than `Limb::WIDTH` * 2 and less than `Limb::WIDTH` * 3.
pub fn float_gen_var_10() -> Generator<Float> {
    Generator::new(
        &exhaustive_float_gen_var_10,
        &random_float_gen_var_10,
        &special_random_float_gen_var_10,
    )
}

// All floats with a precision greater than `Limb::WIDTH` * 2.
pub fn float_gen_var_11() -> Generator<Float> {
    Generator::new(
        &exhaustive_float_gen_var_11,
        &random_float_gen_var_11,
        &special_random_float_gen_var_11,
    )
}

// Extreme floats.
pub fn float_gen_var_12() -> Generator<Float> {
    Generator::new(
        &exhaustive_float_gen_var_12,
        &random_float_gen_var_12,
        &special_random_float_gen_var_12,
    )
}

// Extreme nonzero finite floats.
pub fn float_gen_var_13() -> Generator<Float> {
    Generator::new(
        &exhaustive_float_gen_var_13,
        &random_float_gen_var_13,
        &special_random_float_gen_var_13,
    )
}

// All extreme floats except NaN.
pub fn float_gen_var_14() -> Generator<Float> {
    Generator::new(
        &exhaustive_float_gen_var_14,
        &random_float_gen_var_14,
        &special_random_float_gen_var_14,
    )
}

// All positive `Float`s.
pub fn float_gen_var_15() -> Generator<Float> {
    Generator::new(
        &exhaustive_float_gen_var_15,
        &random_float_gen_var_15,
        &special_random_float_gen_var_15,
    )
}

// -- (Float, Float) --

pub fn float_pair_gen() -> Generator<(Float, Float)> {
    Generator::new(
        &exhaustive_float_pair_gen,
        &random_float_pair_gen,
        &special_random_float_pair_gen,
    )
}

pub fn float_pair_gen_rm() -> Generator<((rug::Float, rug::Float), (Float, Float))> {
    Generator::new(
        &|| float_pair_rm(exhaustive_float_pair_gen()),
        &|config| float_pair_rm(random_float_pair_gen(config)),
        &|config| float_pair_rm(special_random_float_pair_gen(config)),
    )
}

// All pairs of finite floats.
pub fn float_pair_gen_var_1() -> Generator<(Float, Float)> {
    Generator::new(
        &exhaustive_float_pair_gen_var_1,
        &random_float_pair_gen_var_1,
        &special_random_float_pair_gen_var_1,
    )
}

// All pairs of positive floats with the same precision, which is greater than zero and less than
// `Limb::WIDTH`.
pub fn float_pair_gen_var_2() -> Generator<(Float, Float)> {
    Generator::new(
        &exhaustive_float_pair_gen_var_2,
        &random_float_pair_gen_var_2,
        &special_random_float_pair_gen_var_2,
    )
}

// All pairs of positive floats with the same precision, which is `Limb::WIDTH`.
pub fn float_pair_gen_var_3() -> Generator<(Float, Float)> {
    Generator::new(
        &exhaustive_float_pair_gen_var_3,
        &random_float_pair_gen_var_3,
        &special_random_float_pair_gen_var_3,
    )
}

// All pairs of positive floats with the same precision, which is greater than `Limb::WIDTH` and
// less than twice `Limb::WIDTH`.
pub fn float_pair_gen_var_4() -> Generator<(Float, Float)> {
    Generator::new(
        &exhaustive_float_pair_gen_var_4,
        &random_float_pair_gen_var_4,
        &special_random_float_pair_gen_var_4,
    )
}

// All pairs of positive floats with the same precision, which is twice `Limb::WIDTH`.
pub fn float_pair_gen_var_5() -> Generator<(Float, Float)> {
    Generator::new(
        &exhaustive_float_pair_gen_var_5,
        &random_float_pair_gen_var_5,
        &special_random_float_pair_gen_var_5,
    )
}

// All pairs of positive floats with the same precision, which is greater than twice `Limb::WIDTH`
// and less than three times `Limb::WIDTH`.
pub fn float_pair_gen_var_6() -> Generator<(Float, Float)> {
    Generator::new(
        &exhaustive_float_pair_gen_var_6,
        &random_float_pair_gen_var_6,
        &special_random_float_pair_gen_var_6,
    )
}

// All pairs of positive floats with the same precision, which is greater than or equal to three
// times `Limb::WIDTH`.
pub fn float_pair_gen_var_7() -> Generator<(Float, Float)> {
    Generator::new(
        &exhaustive_float_pair_gen_var_7,
        &random_float_pair_gen_var_7,
        &special_random_float_pair_gen_var_7,
    )
}

// All pairs of positive floats with different precisions, such that the precision of the second
// float is less than or equal to `Limb::WIDTH`.
pub fn float_pair_gen_var_8() -> Generator<(Float, Float)> {
    Generator::new(
        &exhaustive_float_pair_gen_var_8,
        &random_float_pair_gen_var_8,
        &special_random_float_pair_gen_var_8,
    )
}

// All pairs of positive floats with different precisions, such that the precision of the second
// float is greater than `Limb::WIDTH`.
pub fn float_pair_gen_var_9() -> Generator<(Float, Float)> {
    Generator::new(
        &exhaustive_float_pair_gen_var_9,
        &random_float_pair_gen_var_9,
        &special_random_float_pair_gen_var_9,
    )
}

// All pairs of floats, some of which are extreme.
pub fn float_pair_gen_var_10() -> Generator<(Float, Float)> {
    Generator::new(
        &exhaustive_float_pair_gen_var_10,
        &random_float_pair_gen_var_10,
        &special_random_float_pair_gen,
    )
}

// -- (Float, Float, Float) --

pub fn float_triple_gen() -> Generator<(Float, Float, Float)> {
    Generator::new(
        &exhaustive_float_triple_gen,
        &random_float_triple_gen,
        &special_random_float_triple_gen,
    )
}

// -- (Float, Float, Integer) --

pub fn float_float_integer_triple_gen() -> Generator<(Float, Float, Integer)> {
    Generator::new(
        &exhaustive_float_float_integer_triple_gen,
        &random_float_float_integer_triple_gen,
        &special_random_float_float_integer_triple_gen,
    )
}

// -- (Float, Float, Natural) --

pub fn float_float_natural_triple_gen() -> Generator<(Float, Float, Natural)> {
    Generator::new(
        &exhaustive_float_float_natural_triple_gen,
        &random_float_float_natural_triple_gen,
        &special_random_float_float_natural_triple_gen,
    )
}

// -- (Float, Float, PrimitiveFloat) --

pub fn float_float_primitive_float_triple_gen<T: PrimitiveFloat>() -> Generator<(Float, Float, T)> {
    Generator::new(
        &exhaustive_float_float_primitive_float_triple_gen,
        &random_float_float_primitive_float_triple_gen,
        &special_random_float_float_primitive_float_triple_gen,
    )
}

// -- (Float, Float, PrimitiveSigned) --

pub fn float_float_signed_triple_gen<T: PrimitiveSigned>() -> Generator<(Float, Float, T)> {
    Generator::new(
        &exhaustive_float_float_signed_triple_gen,
        &random_float_float_primitive_int_triple_gen,
        &special_random_float_float_signed_triple_gen,
    )
}

// -- (Float, Float, PrimitiveUnsigned) --

pub fn float_float_unsigned_triple_gen<T: PrimitiveUnsigned>() -> Generator<(Float, Float, T)> {
    Generator::new(
        &exhaustive_float_float_unsigned_triple_gen,
        &random_float_float_primitive_int_triple_gen,
        &special_random_float_float_unsigned_triple_gen,
    )
}

// All triples of `(Float, Float, T)`, where `T` is unsigned, small, and positive.
pub fn float_float_unsigned_triple_gen_var_1<T: PrimitiveUnsigned>() -> Generator<(Float, Float, T)>
{
    Generator::new(
        &exhaustive_float_float_unsigned_triple_gen_var_1,
        &random_float_float_unsigned_triple_gen_var_1,
        &special_random_float_float_unsigned_triple_gen_var_1,
    )
}

pub fn float_float_unsigned_triple_gen_var_1_rm<T: PrimitiveUnsigned>()
-> Generator<((rug::Float, rug::Float, T), (Float, Float, T))> {
    Generator::new(
        &|| float_float_anything_triple_rm(exhaustive_float_float_unsigned_triple_gen_var_1()),
        &|config| {
            float_float_anything_triple_rm(random_float_float_unsigned_triple_gen_var_1(config))
        },
        &|config| {
            float_float_anything_triple_rm(special_random_float_float_unsigned_triple_gen_var_1(
                config,
            ))
        },
    )
}

// All triples of `(Float, Float, T)`, where the `Float`s may be extreme and the `T` is unsigned,
// small, and positive.
pub fn float_float_unsigned_triple_gen_var_2<T: PrimitiveUnsigned>() -> Generator<(Float, Float, T)>
{
    Generator::new(
        &exhaustive_float_float_unsigned_triple_gen_var_2,
        &random_float_float_unsigned_triple_gen_var_2,
        &special_random_float_float_unsigned_triple_gen_var_2,
    )
}

// -- (Float, Float, PrimitiveUnsigned, RoundingMode) --

// All `(Float, Float, u64, RoundingMode)` that are valid inputs to `Float::add_prec_round`.
pub fn float_float_unsigned_rounding_mode_quadruple_gen_var_1()
-> Generator<(Float, Float, u64, RoundingMode)> {
    Generator::new(
        &exhaustive_float_float_unsigned_rounding_mode_quadruple_gen_var_1,
        &random_float_float_unsigned_rounding_mode_quadruple_gen_var_1,
        &special_random_float_float_unsigned_rounding_mode_quadruple_gen_var_1,
    )
}

// All `(Float, Float, u64, RoundingMode)` that are valid inputs to `Float::average_prec_round`.
pub fn float_float_unsigned_rounding_mode_quadruple_gen_var_15()
-> Generator<(Float, Float, u64, RoundingMode)> {
    Generator::new(
        &exhaustive_float_float_unsigned_rounding_mode_quadruple_gen_var_15,
        &random_float_float_unsigned_rounding_mode_quadruple_gen_var_15,
        &special_random_float_float_unsigned_rounding_mode_quadruple_gen_var_15,
    )
}

// All `(Float, Float, u64, RoundingMode)` that are valid inputs to `Float::min_prec_round`.
pub fn float_float_unsigned_rounding_mode_quadruple_gen_var_16()
-> Generator<(Float, Float, u64, RoundingMode)> {
    Generator::new(
        &exhaustive_float_float_unsigned_rounding_mode_quadruple_gen_var_16,
        &random_float_float_unsigned_rounding_mode_quadruple_gen_var_16,
        &special_random_float_float_unsigned_rounding_mode_quadruple_gen_var_16,
    )
}

pub fn float_float_unsigned_rounding_mode_quadruple_gen_var_16_rm() -> Generator<(
    (rug::Float, rug::Float, u64, rug::float::Round),
    (Float, Float, u64, RoundingMode),
)> {
    Generator::new(
        &|| {
            float_float_anything_rounding_mode_quadruple_rm(
                exhaustive_float_float_unsigned_rounding_mode_quadruple_gen_var_16(),
            )
        },
        &|config| {
            float_float_anything_rounding_mode_quadruple_rm(
                random_float_float_unsigned_rounding_mode_quadruple_gen_var_16(config),
            )
        },
        &|config| {
            float_float_anything_rounding_mode_quadruple_rm(
                special_random_float_float_unsigned_rounding_mode_quadruple_gen_var_16(config),
            )
        },
    )
}

// All `(Float, Float, u64, RoundingMode)` that are valid inputs to `Float::max_prec_round`.
pub fn float_float_unsigned_rounding_mode_quadruple_gen_var_17()
-> Generator<(Float, Float, u64, RoundingMode)> {
    Generator::new(
        &exhaustive_float_float_unsigned_rounding_mode_quadruple_gen_var_17,
        &random_float_float_unsigned_rounding_mode_quadruple_gen_var_17,
        &special_random_float_float_unsigned_rounding_mode_quadruple_gen_var_17,
    )
}

pub fn float_float_unsigned_rounding_mode_quadruple_gen_var_17_rm() -> Generator<(
    (rug::Float, rug::Float, u64, rug::float::Round),
    (Float, Float, u64, RoundingMode),
)> {
    Generator::new(
        &|| {
            float_float_anything_rounding_mode_quadruple_rm(
                exhaustive_float_float_unsigned_rounding_mode_quadruple_gen_var_17(),
            )
        },
        &|config| {
            float_float_anything_rounding_mode_quadruple_rm(
                random_float_float_unsigned_rounding_mode_quadruple_gen_var_17(config),
            )
        },
        &|config| {
            float_float_anything_rounding_mode_quadruple_rm(
                special_random_float_float_unsigned_rounding_mode_quadruple_gen_var_17(config),
            )
        },
    )
}

// All `(Float, Float, u64, RoundingMode)` that are valid inputs to `Float::rem_prec_round`.
pub fn float_float_unsigned_rounding_mode_quadruple_gen_var_18()
-> Generator<(Float, Float, u64, RoundingMode)> {
    Generator::new(
        &exhaustive_float_float_unsigned_rounding_mode_quadruple_gen_var_18,
        &random_float_float_unsigned_rounding_mode_quadruple_gen_var_18,
        &special_random_float_float_unsigned_rounding_mode_quadruple_gen_var_18,
    )
}

// All `(Float, Float, u64, RoundingMode)` that are valid inputs to `Float::rem_prec_round`, with
// extreme Floats.
pub fn float_float_unsigned_rounding_mode_quadruple_gen_var_19()
-> Generator<(Float, Float, u64, RoundingMode)> {
    Generator::new(
        &exhaustive_float_float_unsigned_rounding_mode_quadruple_gen_var_19,
        &random_float_float_unsigned_rounding_mode_quadruple_gen_var_19,
        &special_random_float_float_unsigned_rounding_mode_quadruple_gen_var_19,
    )
}

// All `(Float, Float, u64, RoundingMode)` that are valid inputs to
// `Float::ieee_remainder_prec_round`.
pub fn float_float_unsigned_rounding_mode_quadruple_gen_var_20()
-> Generator<(Float, Float, u64, RoundingMode)> {
    Generator::new(
        &exhaustive_float_float_unsigned_rounding_mode_quadruple_gen_var_20,
        &random_float_float_unsigned_rounding_mode_quadruple_gen_var_20,
        &special_random_float_float_unsigned_rounding_mode_quadruple_gen_var_20,
    )
}

// All `(Float, Float, u64, RoundingMode)` that are valid inputs to
// `Float::ieee_remainder_prec_round`, with extreme Floats.
pub fn float_float_unsigned_rounding_mode_quadruple_gen_var_21()
-> Generator<(Float, Float, u64, RoundingMode)> {
    Generator::new(
        &exhaustive_float_float_unsigned_rounding_mode_quadruple_gen_var_21,
        &random_float_float_unsigned_rounding_mode_quadruple_gen_var_21,
        &special_random_float_float_unsigned_rounding_mode_quadruple_gen_var_21,
    )
}

// All `(Float, Float, u64, RoundingMode)` that are valid inputs to
// `Float::positive_difference_prec_round`.
pub fn float_float_unsigned_rounding_mode_quadruple_gen_var_22()
-> Generator<(Float, Float, u64, RoundingMode)> {
    Generator::new(
        &exhaustive_float_float_unsigned_rounding_mode_quadruple_gen_var_22,
        &random_float_float_unsigned_rounding_mode_quadruple_gen_var_22,
        &special_random_float_float_unsigned_rounding_mode_quadruple_gen_var_22,
    )
}

// All `(Float, Float, u64, RoundingMode)` that are valid inputs to
// `Float::positive_difference_prec_round`, with extreme Floats.
pub fn float_float_unsigned_rounding_mode_quadruple_gen_var_23()
-> Generator<(Float, Float, u64, RoundingMode)> {
    Generator::new(
        &exhaustive_float_float_unsigned_rounding_mode_quadruple_gen_var_23,
        &random_float_float_unsigned_rounding_mode_quadruple_gen_var_23,
        &special_random_float_float_unsigned_rounding_mode_quadruple_gen_var_23,
    )
}

// All `(Float, Float, RoundingMode)` that are valid inputs to `Float::positive_difference_round`.
pub fn float_float_rounding_mode_triple_gen_var_42() -> Generator<(Float, Float, RoundingMode)> {
    Generator::new(
        &exhaustive_float_float_rounding_mode_triple_gen_var_42,
        &random_float_float_rounding_mode_triple_gen_var_42,
        &special_random_float_float_rounding_mode_triple_gen_var_42,
    )
}

pub fn float_float_unsigned_rounding_mode_quadruple_gen_var_1_rm() -> Generator<(
    (rug::Float, rug::Float, u64, rug::float::Round),
    (Float, Float, u64, RoundingMode),
)> {
    Generator::new(
        &|| {
            float_float_anything_rounding_mode_quadruple_rm(
                exhaustive_float_float_unsigned_rounding_mode_quadruple_gen_var_1(),
            )
        },
        &|config| {
            float_float_anything_rounding_mode_quadruple_rm(
                random_float_float_unsigned_rounding_mode_quadruple_gen_var_1(config),
            )
        },
        &|config| {
            float_float_anything_rounding_mode_quadruple_rm(
                special_random_float_float_unsigned_rounding_mode_quadruple_gen_var_1(config),
            )
        },
    )
}

// All `(Float, Float, u64, RoundingMode)` that are valid inputs to `Float::sub_prec_round`.
pub fn float_float_unsigned_rounding_mode_quadruple_gen_var_2()
-> Generator<(Float, Float, u64, RoundingMode)> {
    Generator::new(
        &exhaustive_float_float_unsigned_rounding_mode_quadruple_gen_var_2,
        &random_float_float_unsigned_rounding_mode_quadruple_gen_var_2,
        &special_random_float_float_unsigned_rounding_mode_quadruple_gen_var_2,
    )
}

pub fn float_float_unsigned_rounding_mode_quadruple_gen_var_2_rm() -> Generator<(
    (rug::Float, rug::Float, u64, rug::float::Round),
    (Float, Float, u64, RoundingMode),
)> {
    Generator::new(
        &|| {
            float_float_anything_rounding_mode_quadruple_rm(
                exhaustive_float_float_unsigned_rounding_mode_quadruple_gen_var_2(),
            )
        },
        &|config| {
            float_float_anything_rounding_mode_quadruple_rm(
                random_float_float_unsigned_rounding_mode_quadruple_gen_var_2(config),
            )
        },
        &|config| {
            float_float_anything_rounding_mode_quadruple_rm(
                special_random_float_float_unsigned_rounding_mode_quadruple_gen_var_2(config),
            )
        },
    )
}

// All `(Float, Float, u64, RoundingMode)` that are valid inputs to `Float::mul_prec_round`.
pub fn float_float_unsigned_rounding_mode_quadruple_gen_var_3()
-> Generator<(Float, Float, u64, RoundingMode)> {
    Generator::new(
        &exhaustive_float_float_unsigned_rounding_mode_quadruple_gen_var_3,
        &random_float_float_unsigned_rounding_mode_quadruple_gen_var_3,
        &special_random_float_float_unsigned_rounding_mode_quadruple_gen_var_3,
    )
}

pub fn float_float_unsigned_rounding_mode_quadruple_gen_var_3_rm() -> Generator<(
    (rug::Float, rug::Float, u64, rug::float::Round),
    (Float, Float, u64, RoundingMode),
)> {
    Generator::new(
        &|| {
            float_float_anything_rounding_mode_quadruple_rm(
                exhaustive_float_float_unsigned_rounding_mode_quadruple_gen_var_3(),
            )
        },
        &|config| {
            float_float_anything_rounding_mode_quadruple_rm(
                random_float_float_unsigned_rounding_mode_quadruple_gen_var_3(config),
            )
        },
        &|config| {
            float_float_anything_rounding_mode_quadruple_rm(
                special_random_float_float_unsigned_rounding_mode_quadruple_gen_var_3(config),
            )
        },
    )
}

// All `(Float, Float, u64, RoundingMode)` that are valid inputs to `Float::div_prec_round`.
pub fn float_float_unsigned_rounding_mode_quadruple_gen_var_4()
-> Generator<(Float, Float, u64, RoundingMode)> {
    Generator::new(
        &exhaustive_float_float_unsigned_rounding_mode_quadruple_gen_var_4,
        &random_float_float_unsigned_rounding_mode_quadruple_gen_var_4,
        &special_random_float_float_unsigned_rounding_mode_quadruple_gen_var_4,
    )
}

pub fn float_float_unsigned_rounding_mode_quadruple_gen_var_4_rm() -> Generator<(
    (rug::Float, rug::Float, u64, rug::float::Round),
    (Float, Float, u64, RoundingMode),
)> {
    Generator::new(
        &|| {
            float_float_anything_rounding_mode_quadruple_rm(
                exhaustive_float_float_unsigned_rounding_mode_quadruple_gen_var_4(),
            )
        },
        &|config| {
            float_float_anything_rounding_mode_quadruple_rm(
                random_float_float_unsigned_rounding_mode_quadruple_gen_var_4(config),
            )
        },
        &|config| {
            float_float_anything_rounding_mode_quadruple_rm(
                special_random_float_float_unsigned_rounding_mode_quadruple_gen_var_4(config),
            )
        },
    )
}

// All `(Float, Float, u64, RoundingMode)` that are valid inputs to `Float::add_prec_round`, where
// the `Float`s may be extreme.
pub fn float_float_unsigned_rounding_mode_quadruple_gen_var_5()
-> Generator<(Float, Float, u64, RoundingMode)> {
    Generator::new(
        &exhaustive_float_float_unsigned_rounding_mode_quadruple_gen_var_5,
        &random_float_float_unsigned_rounding_mode_quadruple_gen_var_5,
        &special_random_float_float_unsigned_rounding_mode_quadruple_gen_var_5,
    )
}

// All `(Float, Float, u64, RoundingMode)` that are valid inputs to `Float::sub_prec_round`, where
// the `Float`s may be extreme.
pub fn float_float_unsigned_rounding_mode_quadruple_gen_var_6()
-> Generator<(Float, Float, u64, RoundingMode)> {
    Generator::new(
        &exhaustive_float_float_unsigned_rounding_mode_quadruple_gen_var_6,
        &random_float_float_unsigned_rounding_mode_quadruple_gen_var_6,
        &special_random_float_float_unsigned_rounding_mode_quadruple_gen_var_6,
    )
}

// All `(Float, Float, u64, RoundingMode)` that are valid inputs to `Float::mul_prec_round`, where
// the `Float`s may be extreme.
pub fn float_float_unsigned_rounding_mode_quadruple_gen_var_7()
-> Generator<(Float, Float, u64, RoundingMode)> {
    Generator::new(
        &exhaustive_float_float_unsigned_rounding_mode_quadruple_gen_var_7,
        &random_float_float_unsigned_rounding_mode_quadruple_gen_var_7,
        &special_random_float_float_unsigned_rounding_mode_quadruple_gen_var_7,
    )
}

// All `(Float, Float, u64, RoundingMode)` that are valid inputs to `Float::div_prec_round`, where
// the `Float`s may be extreme.
pub fn float_float_unsigned_rounding_mode_quadruple_gen_var_8()
-> Generator<(Float, Float, u64, RoundingMode)> {
    Generator::new(
        &exhaustive_float_float_unsigned_rounding_mode_quadruple_gen_var_8,
        &random_float_float_unsigned_rounding_mode_quadruple_gen_var_8,
        &special_random_float_float_unsigned_rounding_mode_quadruple_gen_var_8,
    )
}

// -- Vec<Float> --

pub fn float_vec_gen() -> Generator<Vec<Float>> {
    Generator::new(
        &exhaustive_float_vec_gen,
        &random_float_vec_gen,
        &special_random_float_vec_gen,
    )
}

pub fn float_vec_gen_rm() -> Generator<(Vec<rug::Float>, Vec<Float>)> {
    Generator::new(
        &|| float_vec_rm(exhaustive_float_vec_gen()),
        &|config| float_vec_rm(random_float_vec_gen(config)),
        &|config| float_vec_rm(special_random_float_vec_gen(config)),
    )
}

// All `Vec<Float>` where the `Float`s may be extreme.
pub fn float_vec_gen_var_1() -> Generator<Vec<Float>> {
    Generator::new(
        &exhaustive_float_vec_gen_var_1,
        &random_float_vec_gen_var_1,
        &special_random_float_vec_gen_var_1,
    )
}

// -- (Vec<Float>, PrimitiveUnsigned) --

// All `(Vec<Float>, u64)` where the `u64` is positive.
pub fn float_vec_unsigned_pair_gen_var_1() -> Generator<(Vec<Float>, u64)> {
    Generator::new(
        &exhaustive_float_vec_unsigned_pair_gen_var_1,
        &random_float_vec_unsigned_pair_gen_var_1,
        &special_random_float_vec_unsigned_pair_gen_var_1,
    )
}

// -- (Vec<Float>, PrimitiveUnsigned, RoundingMode) --

// All `(Vec<Float>, u64, RoundingMode)` that are valid inputs to `Float::sum_prec_round`.
pub fn float_vec_unsigned_rounding_mode_triple_gen_var_1()
-> Generator<(Vec<Float>, u64, RoundingMode)> {
    Generator::new(
        &exhaustive_float_vec_unsigned_rounding_mode_triple_gen_var_1,
        &random_float_vec_unsigned_rounding_mode_triple_gen_var_1,
        &special_random_float_vec_unsigned_rounding_mode_triple_gen_var_1,
    )
}

pub fn float_vec_unsigned_rounding_mode_triple_gen_var_1_rm() -> Generator<(
    (Vec<rug::Float>, u64, rug::float::Round),
    (Vec<Float>, u64, RoundingMode),
)> {
    Generator::new(
        &|| {
            float_vec_anything_rounding_mode_triple_rm(
                exhaustive_float_vec_unsigned_rounding_mode_triple_gen_var_1(),
            )
        },
        &|config| {
            float_vec_anything_rounding_mode_triple_rm(
                random_float_vec_unsigned_rounding_mode_triple_gen_var_1(config),
            )
        },
        &|config| {
            float_vec_anything_rounding_mode_triple_rm(
                special_random_float_vec_unsigned_rounding_mode_triple_gen_var_1(config),
            )
        },
    )
}

// All `(Vec<Float>, u64, RoundingMode)` that are valid inputs to `Float::sum_prec_round`, where the
// `Float`s may be extreme.
pub fn float_vec_unsigned_rounding_mode_triple_gen_var_2()
-> Generator<(Vec<Float>, u64, RoundingMode)> {
    Generator::new(
        &exhaustive_float_vec_unsigned_rounding_mode_triple_gen_var_2,
        &random_float_vec_unsigned_rounding_mode_triple_gen_var_2,
        &special_random_float_vec_unsigned_rounding_mode_triple_gen_var_2,
    )
}

// All `(Vec<Float>, u64, RoundingMode)` that are valid inputs to `Float::product_prec_round`.
pub fn float_vec_unsigned_rounding_mode_triple_gen_var_3()
-> Generator<(Vec<Float>, u64, RoundingMode)> {
    Generator::new(
        &exhaustive_float_vec_unsigned_rounding_mode_triple_gen_var_3,
        &random_float_vec_unsigned_rounding_mode_triple_gen_var_3,
        &special_random_float_vec_unsigned_rounding_mode_triple_gen_var_3,
    )
}

// All `(Vec<Float>, u64, RoundingMode)` that are valid inputs to `Float::product_prec_round`, where
// the `Float`s may be extreme.
pub fn float_vec_unsigned_rounding_mode_triple_gen_var_4()
-> Generator<(Vec<Float>, u64, RoundingMode)> {
    Generator::new(
        &exhaustive_float_vec_unsigned_rounding_mode_triple_gen_var_4,
        &random_float_vec_unsigned_rounding_mode_triple_gen_var_4,
        &special_random_float_vec_unsigned_rounding_mode_triple_gen_var_4,
    )
}

// -- Vec<PrimitiveFloat> --

// All `Vec<T>`s where `T` is a primitive float.
pub fn primitive_float_vec_gen_var_1<T: PrimitiveFloat>() -> Generator<Vec<T>> {
    Generator::new(
        &exhaustive_primitive_float_vec_gen_var_1,
        &random_primitive_float_vec_gen_var_1,
        &special_random_primitive_float_vec_gen_var_1,
    )
}

// -- (Vec<PrimitiveFloat>, Vec<PrimitiveFloat>) --

// All pairs of `Vec<T>`s with equal lengths, where `T` is a primitive float.
pub fn primitive_float_vec_pair_gen_var_1<T: PrimitiveFloat>() -> Generator<(Vec<T>, Vec<T>)> {
    Generator::new(
        &exhaustive_primitive_float_vec_pair_gen_var_1,
        &random_primitive_float_vec_pair_gen_var_1,
        &special_random_primitive_float_vec_pair_gen_var_1,
    )
}

// -- (Vec<Float>, Vec<Float>) --

// All pairs of `Vec<Float>`s with equal lengths.
pub fn float_vec_pair_gen_var_1() -> Generator<(Vec<Float>, Vec<Float>)> {
    Generator::new(
        &exhaustive_float_vec_pair_gen_var_1,
        &random_float_vec_pair_gen_var_1,
        &special_random_float_vec_pair_gen_var_1,
    )
}

pub fn float_vec_pair_gen_var_1_rm()
-> Generator<((Vec<rug::Float>, Vec<rug::Float>), (Vec<Float>, Vec<Float>))> {
    Generator::new(
        &|| float_vec_pair_rm(exhaustive_float_vec_pair_gen_var_1()),
        &|config| float_vec_pair_rm(random_float_vec_pair_gen_var_1(config)),
        &|config| float_vec_pair_rm(special_random_float_vec_pair_gen_var_1(config)),
    )
}

// All pairs of `Vec<Float>`s with equal lengths, where the `Float`s may be extreme.
pub fn float_vec_pair_gen_var_2() -> Generator<(Vec<Float>, Vec<Float>)> {
    Generator::new(
        &exhaustive_float_vec_pair_gen_var_2,
        &random_float_vec_pair_gen_var_2,
        &special_random_float_vec_pair_gen_var_2,
    )
}

// -- (Vec<Float>, Vec<Float>, u64) --

// All `(Vec<Float>, Vec<Float>, u64)` where the `Vec`s have equal lengths and the `u64` is
// positive.
pub fn float_vec_pair_unsigned_triple_gen_var_1() -> Generator<(Vec<Float>, Vec<Float>, u64)> {
    Generator::new(
        &exhaustive_float_vec_pair_unsigned_triple_gen_var_1,
        &random_float_vec_pair_unsigned_triple_gen_var_1,
        &special_random_float_vec_pair_unsigned_triple_gen_var_1,
    )
}

// -- (Vec<Float>, Vec<Float>, u64, RoundingMode) --

// All `(Vec<Float>, Vec<Float>, u64, RoundingMode)` that are valid inputs to
// `Float::dot_prec_round`.
pub fn float_vec_pair_unsigned_rounding_mode_quadruple_gen_var_1()
-> Generator<(Vec<Float>, Vec<Float>, u64, RoundingMode)> {
    Generator::new(
        &exhaustive_float_vec_pair_unsigned_rounding_mode_quadruple_gen_var_1,
        &random_float_vec_pair_unsigned_rounding_mode_quadruple_gen_var_1,
        &special_random_float_vec_pair_unsigned_rounding_mode_quadruple_gen_var_1,
    )
}

// All `(Vec<Float>, Vec<Float>, u64, RoundingMode)` that are valid inputs to
// `Float::dot_prec_round`, where the `Float`s may be extreme.
pub fn float_vec_pair_unsigned_rounding_mode_quadruple_gen_var_2()
-> Generator<(Vec<Float>, Vec<Float>, u64, RoundingMode)> {
    Generator::new(
        &exhaustive_float_vec_pair_unsigned_rounding_mode_quadruple_gen_var_2,
        &random_float_vec_pair_unsigned_rounding_mode_quadruple_gen_var_2,
        &special_random_float_vec_pair_unsigned_rounding_mode_quadruple_gen_var_2,
    )
}

// -- (Vec<Float>, Vec<Float>, RoundingMode) --

// All `(Vec<Float>, Vec<Float>, RoundingMode)` that are valid inputs to `Float::dot_round`.
pub fn float_vec_pair_rounding_mode_triple_gen_var_1()
-> Generator<(Vec<Float>, Vec<Float>, RoundingMode)> {
    Generator::new(
        &exhaustive_float_vec_pair_rounding_mode_triple_gen_var_1,
        &random_float_vec_pair_rounding_mode_triple_gen_var_1,
        &special_random_float_vec_pair_rounding_mode_triple_gen_var_1,
    )
}

// All `(Vec<Float>, Vec<Float>, RoundingMode)` that are valid inputs to `Float::dot_round`, where
// the `Float`s may be extreme.
pub fn float_vec_pair_rounding_mode_triple_gen_var_2()
-> Generator<(Vec<Float>, Vec<Float>, RoundingMode)> {
    Generator::new(
        &exhaustive_float_vec_pair_rounding_mode_triple_gen_var_2,
        &random_float_vec_pair_rounding_mode_triple_gen_var_2,
        &special_random_float_vec_pair_rounding_mode_triple_gen_var_2,
    )
}

// -- (Vec<Float>, RoundingMode) --

// All `(Vec<Float>, RoundingMode)` that are valid inputs to `Float::sum_round`.
pub fn float_vec_rounding_mode_pair_gen_var_1() -> Generator<(Vec<Float>, RoundingMode)> {
    Generator::new(
        &exhaustive_float_vec_rounding_mode_pair_gen_var_1,
        &random_float_vec_rounding_mode_pair_gen_var_1,
        &special_random_float_vec_rounding_mode_pair_gen_var_1,
    )
}

// All `(Vec<Float>, RoundingMode)` that are valid inputs to `Float::sum_round`, where the `Float`s
// may be extreme.
pub fn float_vec_rounding_mode_pair_gen_var_2() -> Generator<(Vec<Float>, RoundingMode)> {
    Generator::new(
        &exhaustive_float_vec_rounding_mode_pair_gen_var_2,
        &random_float_vec_rounding_mode_pair_gen_var_2,
        &special_random_float_vec_rounding_mode_pair_gen_var_2,
    )
}

// All `(Vec<Float>, RoundingMode)` that are valid inputs to `Float::product_round`.
pub fn float_vec_rounding_mode_pair_gen_var_3() -> Generator<(Vec<Float>, RoundingMode)> {
    Generator::new(
        &exhaustive_float_vec_rounding_mode_pair_gen_var_3,
        &random_float_vec_rounding_mode_pair_gen_var_3,
        &special_random_float_vec_rounding_mode_pair_gen_var_3,
    )
}

// All `(Vec<Float>, RoundingMode)` that are valid inputs to `Float::product_round`, where the
// `Float`s may be extreme.
pub fn float_vec_rounding_mode_pair_gen_var_4() -> Generator<(Vec<Float>, RoundingMode)> {
    Generator::new(
        &exhaustive_float_vec_rounding_mode_pair_gen_var_4,
        &random_float_vec_rounding_mode_pair_gen_var_4,
        &special_random_float_vec_rounding_mode_pair_gen_var_4,
    )
}

// All `(Float, Float, u64, RoundingMode)` that are valid inputs to `Float::agm_prec_round`.
pub fn float_float_unsigned_rounding_mode_quadruple_gen_var_9()
-> Generator<(Float, Float, u64, RoundingMode)> {
    Generator::new(
        &exhaustive_float_float_unsigned_rounding_mode_quadruple_gen_var_9,
        &random_float_float_unsigned_rounding_mode_quadruple_gen_var_9,
        &special_random_float_float_unsigned_rounding_mode_quadruple_gen_var_9,
    )
}

pub fn float_float_unsigned_rounding_mode_quadruple_gen_var_9_rm() -> Generator<(
    (rug::Float, rug::Float, u64, rug::float::Round),
    (Float, Float, u64, RoundingMode),
)> {
    Generator::new(
        &|| {
            float_float_anything_rounding_mode_quadruple_rm(
                exhaustive_float_float_unsigned_rounding_mode_quadruple_gen_var_9(),
            )
        },
        &|config| {
            float_float_anything_rounding_mode_quadruple_rm(
                random_float_float_unsigned_rounding_mode_quadruple_gen_var_9(config),
            )
        },
        &|config| {
            float_float_anything_rounding_mode_quadruple_rm(
                special_random_float_float_unsigned_rounding_mode_quadruple_gen_var_9(config),
            )
        },
    )
}

// All `(Float, Float, u64, RoundingMode)` that are valid inputs to `Float::agm_prec_round`, where
// the `Float`s may be extreme.
pub fn float_float_unsigned_rounding_mode_quadruple_gen_var_10()
-> Generator<(Float, Float, u64, RoundingMode)> {
    Generator::new(
        &exhaustive_float_float_unsigned_rounding_mode_quadruple_gen_var_10,
        &random_float_float_unsigned_rounding_mode_quadruple_gen_var_10,
        &special_random_float_float_unsigned_rounding_mode_quadruple_gen_var_10,
    )
}

// All `(Float, Float, u64, RoundingMode)` that are valid inputs to `Float::hypot_prec_round`.
pub fn float_float_unsigned_rounding_mode_quadruple_gen_var_24()
-> Generator<(Float, Float, u64, RoundingMode)> {
    Generator::new(
        &exhaustive_float_float_unsigned_rounding_mode_quadruple_gen_var_24,
        &random_float_float_unsigned_rounding_mode_quadruple_gen_var_24,
        &special_random_float_float_unsigned_rounding_mode_quadruple_gen_var_24,
    )
}

pub fn float_float_unsigned_rounding_mode_quadruple_gen_var_24_rm() -> Generator<(
    (rug::Float, rug::Float, u64, rug::float::Round),
    (Float, Float, u64, RoundingMode),
)> {
    Generator::new(
        &|| {
            float_float_anything_rounding_mode_quadruple_rm(
                exhaustive_float_float_unsigned_rounding_mode_quadruple_gen_var_24(),
            )
        },
        &|config| {
            float_float_anything_rounding_mode_quadruple_rm(
                random_float_float_unsigned_rounding_mode_quadruple_gen_var_24(config),
            )
        },
        &|config| {
            float_float_anything_rounding_mode_quadruple_rm(
                special_random_float_float_unsigned_rounding_mode_quadruple_gen_var_24(config),
            )
        },
    )
}

// All `(Float, Float, u64, RoundingMode)` that are valid inputs to `Float::hypot_prec_round`, where
// the `Float`s may be extreme.
pub fn float_float_unsigned_rounding_mode_quadruple_gen_var_25()
-> Generator<(Float, Float, u64, RoundingMode)> {
    Generator::new(
        &exhaustive_float_float_unsigned_rounding_mode_quadruple_gen_var_25,
        &random_float_float_unsigned_rounding_mode_quadruple_gen_var_25,
        &special_random_float_float_unsigned_rounding_mode_quadruple_gen_var_25,
    )
}

// All `(Float, Float, u64, RoundingMode)` that are valid inputs to
// `Float.log_base_float_base_prec_round`.
pub fn float_float_unsigned_rounding_mode_quadruple_gen_var_11()
-> Generator<(Float, Float, u64, RoundingMode)> {
    Generator::new(
        &exhaustive_float_float_unsigned_rounding_mode_quadruple_gen_var_11,
        &random_float_float_unsigned_rounding_mode_quadruple_gen_var_11,
        &special_random_float_float_unsigned_rounding_mode_quadruple_gen_var_11,
    )
}

pub fn float_float_unsigned_rounding_mode_quadruple_gen_var_12()
-> Generator<(Float, Float, u64, RoundingMode)> {
    Generator::new(
        &exhaustive_float_float_unsigned_rounding_mode_quadruple_gen_var_12,
        &random_float_float_unsigned_rounding_mode_quadruple_gen_var_12,
        &special_random_float_float_unsigned_rounding_mode_quadruple_gen_var_12,
    )
}

// All `(Float, Float, u64, RoundingMode)` that are valid inputs to
// `Float.log_base_float_base_1_plus_x_prec_round` (var_14 over extreme `Float`s).
pub fn float_float_unsigned_rounding_mode_quadruple_gen_var_13()
-> Generator<(Float, Float, u64, RoundingMode)> {
    Generator::new(
        &exhaustive_float_float_unsigned_rounding_mode_quadruple_gen_var_13,
        &random_float_float_unsigned_rounding_mode_quadruple_gen_var_13,
        &special_random_float_float_unsigned_rounding_mode_quadruple_gen_var_13,
    )
}

pub fn float_float_unsigned_rounding_mode_quadruple_gen_var_14()
-> Generator<(Float, Float, u64, RoundingMode)> {
    Generator::new(
        &exhaustive_float_float_unsigned_rounding_mode_quadruple_gen_var_14,
        &random_float_float_unsigned_rounding_mode_quadruple_gen_var_14,
        &special_random_float_float_unsigned_rounding_mode_quadruple_gen_var_14,
    )
}

// -- (Float, Float, Float, Float) --

pub fn float_quadruple_gen() -> Generator<(Float, Float, Float, Float)> {
    Generator::new(
        &exhaustive_float_quadruple_gen,
        &random_float_quadruple_gen,
        &special_random_float_quadruple_gen,
    )
}

pub fn float_quadruple_gen_rm() -> Generator<(
    (rug::Float, rug::Float, rug::Float, rug::Float),
    (Float, Float, Float, Float),
)> {
    Generator::new(
        &|| float_float_float_float_quadruple_rm(exhaustive_float_quadruple_gen()),
        &|config| float_float_float_float_quadruple_rm(random_float_quadruple_gen(config)),
        &|config| float_float_float_float_quadruple_rm(special_random_float_quadruple_gen(config)),
    )
}

// -- (Float, Float, Float, Float, PrimitiveUnsigned) --

// All `(Float, Float, Float, Float, u64)` where the `u64` is small and positive.
pub fn float_float_float_float_unsigned_quintuple_gen_var_1() -> FFFFU {
    Generator::new(
        &exhaustive_float_float_float_float_unsigned_quintuple_gen_var_1,
        &random_float_float_float_float_unsigned_quintuple_gen_var_1,
        &special_random_float_float_float_float_unsigned_quintuple_gen_var_1,
    )
}

pub fn float_float_float_float_unsigned_quintuple_gen_var_1_rm() -> Generator<(
    (rug::Float, rug::Float, rug::Float, rug::Float, u64),
    (Float, Float, Float, Float, u64),
)> {
    Generator::new(
        &|| {
            float_float_float_float_anything_quintuple_rm(
                exhaustive_float_float_float_float_unsigned_quintuple_gen_var_1(),
            )
        },
        &|config| {
            float_float_float_float_anything_quintuple_rm(
                random_float_float_float_float_unsigned_quintuple_gen_var_1(config),
            )
        },
        &|config| {
            float_float_float_float_anything_quintuple_rm(
                special_random_float_float_float_float_unsigned_quintuple_gen_var_1(config),
            )
        },
    )
}

// -- (Float, Float, Float, Float, PrimitiveUnsigned, RoundingMode) --

// All `(Float, Float, Float, Float, u64, RoundingMode)` that are valid inputs to
// `Float::mul_add_mul_prec_round`.
pub fn float_float_float_float_unsigned_rounding_mode_sextuple_gen_var_1() -> FFFFURM {
    Generator::new(
        &exhaustive_float_float_float_float_unsigned_rounding_mode_sextuple_gen_var_1,
        &random_float_float_float_float_unsigned_rounding_mode_sextuple_gen_var_1,
        &special_random_float_float_float_float_unsigned_rounding_mode_sextuple_gen_var_1,
    )
}

// All `(Float, Float, Float, Float, u64, RoundingMode)` that are valid inputs to
// `Float::mul_add_mul_prec_round`, with extreme Floats.
pub fn float_float_float_float_unsigned_rounding_mode_sextuple_gen_var_2() -> FFFFURM {
    Generator::new(
        &exhaustive_float_float_float_float_unsigned_rounding_mode_sextuple_gen_var_2,
        &random_float_float_float_float_unsigned_rounding_mode_sextuple_gen_var_2,
        &special_random_float_float_float_float_unsigned_rounding_mode_sextuple_gen_var_2,
    )
}

// All `(Float, Float, Float, Float, u64, RoundingMode)` that are valid inputs to
// `Float::mul_sub_mul_prec_round`.
pub fn float_float_float_float_unsigned_rounding_mode_sextuple_gen_var_3() -> FFFFURM {
    Generator::new(
        &exhaustive_float_float_float_float_unsigned_rounding_mode_sextuple_gen_var_3,
        &random_float_float_float_float_unsigned_rounding_mode_sextuple_gen_var_3,
        &special_random_float_float_float_float_unsigned_rounding_mode_sextuple_gen_var_3,
    )
}

// All `(Float, Float, Float, Float, u64, RoundingMode)` that are valid inputs to
// `Float::mul_sub_mul_prec_round`, with extreme Floats.
pub fn float_float_float_float_unsigned_rounding_mode_sextuple_gen_var_4() -> FFFFURM {
    Generator::new(
        &exhaustive_float_float_float_float_unsigned_rounding_mode_sextuple_gen_var_4,
        &random_float_float_float_float_unsigned_rounding_mode_sextuple_gen_var_4,
        &special_random_float_float_float_float_unsigned_rounding_mode_sextuple_gen_var_4,
    )
}

pub fn float_float_float_float_unsigned_rounding_mode_sextuple_gen_var_1_rm() -> Generator<(
    (
        rug::Float,
        rug::Float,
        rug::Float,
        rug::Float,
        u64,
        rug::float::Round,
    ),
    (Float, Float, Float, Float, u64, RoundingMode),
)> {
    Generator::new(
        &|| {
            float_float_float_float_anything_rounding_mode_sextuple_rm(
                exhaustive_float_float_float_float_unsigned_rounding_mode_sextuple_gen_var_1(),
            )
        },
        &|config| {
            float_float_float_float_anything_rounding_mode_sextuple_rm(
                random_float_float_float_float_unsigned_rounding_mode_sextuple_gen_var_1(config),
            )
        },
        &|config| {
            float_float_float_float_anything_rounding_mode_sextuple_rm(
                special_random_float_float_float_float_unsigned_rounding_mode_sextuple_gen_var_1(
                    config,
                ),
            )
        },
    )
}

pub fn float_float_float_float_unsigned_rounding_mode_sextuple_gen_var_3_rm() -> Generator<(
    (
        rug::Float,
        rug::Float,
        rug::Float,
        rug::Float,
        u64,
        rug::float::Round,
    ),
    (Float, Float, Float, Float, u64, RoundingMode),
)> {
    Generator::new(
        &|| {
            float_float_float_float_anything_rounding_mode_sextuple_rm(
                exhaustive_float_float_float_float_unsigned_rounding_mode_sextuple_gen_var_3(),
            )
        },
        &|config| {
            float_float_float_float_anything_rounding_mode_sextuple_rm(
                random_float_float_float_float_unsigned_rounding_mode_sextuple_gen_var_3(config),
            )
        },
        &|config| {
            float_float_float_float_anything_rounding_mode_sextuple_rm(
                special_random_float_float_float_float_unsigned_rounding_mode_sextuple_gen_var_3(
                    config,
                ),
            )
        },
    )
}

// -- (Float, Float, Float, Float, RoundingMode) --

// All `(Float, Float, Float, Float, RoundingMode)` that are valid inputs to
// `Float::mul_add_mul_round`.
pub fn float_float_float_float_rounding_mode_quintuple_gen_var_1() -> FFFFRM {
    Generator::new(
        &exhaustive_float_float_float_float_rounding_mode_quintuple_gen_var_1,
        &random_float_float_float_float_rounding_mode_quintuple_gen_var_1,
        &special_random_float_float_float_float_rounding_mode_quintuple_gen_var_1,
    )
}

// All `(Float, Float, Float, Float, RoundingMode)` that are valid inputs to
// `Float::mul_sub_mul_round`.
pub fn float_float_float_float_rounding_mode_quintuple_gen_var_2() -> FFFFRM {
    Generator::new(
        &exhaustive_float_float_float_float_rounding_mode_quintuple_gen_var_2,
        &random_float_float_float_float_rounding_mode_quintuple_gen_var_2,
        &special_random_float_float_float_float_rounding_mode_quintuple_gen_var_2,
    )
}

pub fn float_float_float_float_rounding_mode_quintuple_gen_var_1_rm() -> Generator<(
    (
        rug::Float,
        rug::Float,
        rug::Float,
        rug::Float,
        rug::float::Round,
    ),
    (Float, Float, Float, Float, RoundingMode),
)> {
    Generator::new(
        &|| {
            float_float_float_float_rounding_mode_quintuple_rm(
                exhaustive_float_float_float_float_rounding_mode_quintuple_gen_var_1(),
            )
        },
        &|config| {
            float_float_float_float_rounding_mode_quintuple_rm(
                random_float_float_float_float_rounding_mode_quintuple_gen_var_1(config),
            )
        },
        &|config| {
            float_float_float_float_rounding_mode_quintuple_rm(
                special_random_float_float_float_float_rounding_mode_quintuple_gen_var_1(config),
            )
        },
    )
}

pub fn float_float_float_float_rounding_mode_quintuple_gen_var_2_rm() -> Generator<(
    (
        rug::Float,
        rug::Float,
        rug::Float,
        rug::Float,
        rug::float::Round,
    ),
    (Float, Float, Float, Float, RoundingMode),
)> {
    Generator::new(
        &|| {
            float_float_float_float_rounding_mode_quintuple_rm(
                exhaustive_float_float_float_float_rounding_mode_quintuple_gen_var_2(),
            )
        },
        &|config| {
            float_float_float_float_rounding_mode_quintuple_rm(
                random_float_float_float_float_rounding_mode_quintuple_gen_var_2(config),
            )
        },
        &|config| {
            float_float_float_float_rounding_mode_quintuple_rm(
                special_random_float_float_float_float_rounding_mode_quintuple_gen_var_2(config),
            )
        },
    )
}

// -- (Float, Float, Float, PrimitiveUnsigned) --

// All `(Float, Float, Float, u64)` where the `u64` is small and positive.
pub fn float_float_float_unsigned_quadruple_gen_var_1() -> Generator<(Float, Float, Float, u64)> {
    Generator::new(
        &exhaustive_float_float_float_unsigned_quadruple_gen_var_1,
        &random_float_float_float_unsigned_quadruple_gen_var_1,
        &special_random_float_float_float_unsigned_quadruple_gen_var_1,
    )
}

pub fn float_float_float_unsigned_quadruple_gen_var_1_rm() -> Generator<(
    (rug::Float, rug::Float, rug::Float, u64),
    (Float, Float, Float, u64),
)> {
    Generator::new(
        &|| {
            float_float_float_anything_quadruple_rm(
                exhaustive_float_float_float_unsigned_quadruple_gen_var_1(),
            )
        },
        &|config| {
            float_float_float_anything_quadruple_rm(
                random_float_float_float_unsigned_quadruple_gen_var_1(config),
            )
        },
        &|config| {
            float_float_float_anything_quadruple_rm(
                special_random_float_float_float_unsigned_quadruple_gen_var_1(config),
            )
        },
    )
}

// -- (Float, Float, Float, RoundingMode) --

// All `(Float, Float, Float, RoundingMode)` that are valid inputs to `Float::add_mul_round`.
pub fn float_float_float_rounding_mode_quadruple_gen_var_1() -> FFFRM {
    Generator::new(
        &exhaustive_float_float_float_rounding_mode_quadruple_gen_var_1,
        &random_float_float_float_rounding_mode_quadruple_gen_var_1,
        &special_random_float_float_float_rounding_mode_quadruple_gen_var_1,
    )
}

// All `(Float, Float, Float, RoundingMode)` that are valid inputs to `Float::sub_mul_round`.
pub fn float_float_float_rounding_mode_quadruple_gen_var_2() -> FFFRM {
    Generator::new(
        &exhaustive_float_float_float_rounding_mode_quadruple_gen_var_2,
        &random_float_float_float_rounding_mode_quadruple_gen_var_2,
        &special_random_float_float_float_rounding_mode_quadruple_gen_var_2,
    )
}

pub fn float_float_float_rounding_mode_quadruple_gen_var_1_rm() -> Generator<(
    (rug::Float, rug::Float, rug::Float, rug::float::Round),
    (Float, Float, Float, RoundingMode),
)> {
    Generator::new(
        &|| {
            float_float_float_rounding_mode_quadruple_rm(
                exhaustive_float_float_float_rounding_mode_quadruple_gen_var_1(),
            )
        },
        &|config| {
            float_float_float_rounding_mode_quadruple_rm(
                random_float_float_float_rounding_mode_quadruple_gen_var_1(config),
            )
        },
        &|config| {
            float_float_float_rounding_mode_quadruple_rm(
                special_random_float_float_float_rounding_mode_quadruple_gen_var_1(config),
            )
        },
    )
}

pub fn float_float_float_rounding_mode_quadruple_gen_var_2_rm() -> Generator<(
    (rug::Float, rug::Float, rug::Float, rug::float::Round),
    (Float, Float, Float, RoundingMode),
)> {
    Generator::new(
        &|| {
            float_float_float_rounding_mode_quadruple_rm(
                exhaustive_float_float_float_rounding_mode_quadruple_gen_var_2(),
            )
        },
        &|config| {
            float_float_float_rounding_mode_quadruple_rm(
                random_float_float_float_rounding_mode_quadruple_gen_var_2(config),
            )
        },
        &|config| {
            float_float_float_rounding_mode_quadruple_rm(
                special_random_float_float_float_rounding_mode_quadruple_gen_var_2(config),
            )
        },
    )
}

pub fn float_triple_gen_rm()
-> Generator<((rug::Float, rug::Float, rug::Float), (Float, Float, Float))> {
    Generator::new(
        &|| float_float_float_triple_rm(exhaustive_float_triple_gen()),
        &|config| float_float_float_triple_rm(random_float_triple_gen(config)),
        &|config| float_float_float_triple_rm(special_random_float_triple_gen(config)),
    )
}

// -- (Float, Float, Float, PrimitiveUnsigned, RoundingMode) --

// All `(Float, Float, Float, u64, RoundingMode)` that are valid inputs to
// `Float::add_mul_prec_round`.
pub fn float_float_float_unsigned_rounding_mode_quintuple_gen_var_1() -> FFFURM {
    Generator::new(
        &exhaustive_float_float_float_unsigned_rounding_mode_quintuple_gen_var_1,
        &random_float_float_float_unsigned_rounding_mode_quintuple_gen_var_1,
        &special_random_float_float_float_unsigned_rounding_mode_quintuple_gen_var_1,
    )
}

// All `(Float, Float, Float, u64, RoundingMode)` that are valid inputs to
// `Float::add_mul_prec_round`, with extreme Floats.
pub fn float_float_float_unsigned_rounding_mode_quintuple_gen_var_2() -> FFFURM {
    Generator::new(
        &exhaustive_float_float_float_unsigned_rounding_mode_quintuple_gen_var_2,
        &random_float_float_float_unsigned_rounding_mode_quintuple_gen_var_2,
        &special_random_float_float_float_unsigned_rounding_mode_quintuple_gen_var_2,
    )
}

// All `(Float, Float, Float, u64, RoundingMode)` that are valid inputs to
// `Float::sub_mul_prec_round`.
pub fn float_float_float_unsigned_rounding_mode_quintuple_gen_var_3() -> FFFURM {
    Generator::new(
        &exhaustive_float_float_float_unsigned_rounding_mode_quintuple_gen_var_3,
        &random_float_float_float_unsigned_rounding_mode_quintuple_gen_var_3,
        &special_random_float_float_float_unsigned_rounding_mode_quintuple_gen_var_3,
    )
}

// All `(Float, Float, Float, u64, RoundingMode)` that are valid inputs to
// `Float::sub_mul_prec_round`, with extreme Floats.
pub fn float_float_float_unsigned_rounding_mode_quintuple_gen_var_4() -> FFFURM {
    Generator::new(
        &exhaustive_float_float_float_unsigned_rounding_mode_quintuple_gen_var_4,
        &random_float_float_float_unsigned_rounding_mode_quintuple_gen_var_4,
        &special_random_float_float_float_unsigned_rounding_mode_quintuple_gen_var_4,
    )
}

pub fn float_float_float_unsigned_rounding_mode_quintuple_gen_var_1_rm() -> Generator<(
    (rug::Float, rug::Float, rug::Float, u64, rug::float::Round),
    (Float, Float, Float, u64, RoundingMode),
)> {
    Generator::new(
        &|| {
            float_float_float_anything_rounding_mode_quintuple_rm(
                exhaustive_float_float_float_unsigned_rounding_mode_quintuple_gen_var_1(),
            )
        },
        &|config| {
            float_float_float_anything_rounding_mode_quintuple_rm(
                random_float_float_float_unsigned_rounding_mode_quintuple_gen_var_1(config),
            )
        },
        &|config| {
            float_float_float_anything_rounding_mode_quintuple_rm(
                special_random_float_float_float_unsigned_rounding_mode_quintuple_gen_var_1(config),
            )
        },
    )
}

pub fn float_float_float_unsigned_rounding_mode_quintuple_gen_var_3_rm() -> Generator<(
    (rug::Float, rug::Float, rug::Float, u64, rug::float::Round),
    (Float, Float, Float, u64, RoundingMode),
)> {
    Generator::new(
        &|| {
            float_float_float_anything_rounding_mode_quintuple_rm(
                exhaustive_float_float_float_unsigned_rounding_mode_quintuple_gen_var_3(),
            )
        },
        &|config| {
            float_float_float_anything_rounding_mode_quintuple_rm(
                random_float_float_float_unsigned_rounding_mode_quintuple_gen_var_3(config),
            )
        },
        &|config| {
            float_float_float_anything_rounding_mode_quintuple_rm(
                special_random_float_float_float_unsigned_rounding_mode_quintuple_gen_var_3(config),
            )
        },
    )
}

// -- (Float, Float, Rational, PrimitiveUnsigned) --

// All `(Float, Float, Rational, u64)` where the `u64` is small and positive.
pub fn float_float_rational_unsigned_quadruple_gen_var_1()
-> Generator<(Float, Float, Rational, u64)> {
    Generator::new(
        &exhaustive_float_float_rational_unsigned_quadruple_gen_var_1,
        &random_float_float_rational_unsigned_quadruple_gen_var_1,
        &special_random_float_float_rational_unsigned_quadruple_gen_var_1,
    )
}

// -- (Float, Float, Rational, PrimitiveUnsigned, RoundingMode) --

// All `(Float, Float, Rational, u64, RoundingMode)` that are valid inputs to
// `Float::add_mul_rational_prec_round`.
pub fn float_float_rational_unsigned_rounding_mode_quintuple_gen_var_1() -> FFQURM {
    Generator::new(
        &exhaustive_float_float_rational_unsigned_rounding_mode_quintuple_gen_var_1,
        &random_float_float_rational_unsigned_rounding_mode_quintuple_gen_var_1,
        &special_random_float_float_rational_unsigned_rounding_mode_quintuple_gen_var_1,
    )
}

// All `(Float, Float, Rational, u64, RoundingMode)` that are valid inputs to
// `Float::add_mul_rational_prec_round`, with extreme Floats.
pub fn float_float_rational_unsigned_rounding_mode_quintuple_gen_var_2() -> FFQURM {
    Generator::new(
        &exhaustive_float_float_rational_unsigned_rounding_mode_quintuple_gen_var_2,
        &random_float_float_rational_unsigned_rounding_mode_quintuple_gen_var_2,
        &special_random_float_float_rational_unsigned_rounding_mode_quintuple_gen_var_2,
    )
}

// All `(Float, Float, Rational, u64, RoundingMode)` that are valid inputs to
// `Float::sub_mul_rational_prec_round`.
pub fn float_float_rational_unsigned_rounding_mode_quintuple_gen_var_3() -> FFQURM {
    Generator::new(
        &exhaustive_float_float_rational_unsigned_rounding_mode_quintuple_gen_var_3,
        &random_float_float_rational_unsigned_rounding_mode_quintuple_gen_var_3,
        &special_random_float_float_rational_unsigned_rounding_mode_quintuple_gen_var_3,
    )
}

// All `(Float, Float, Rational, u64, RoundingMode)` that are valid inputs to
// `Float::sub_mul_rational_prec_round`, with extreme Floats.
pub fn float_float_rational_unsigned_rounding_mode_quintuple_gen_var_4() -> FFQURM {
    Generator::new(
        &exhaustive_float_float_rational_unsigned_rounding_mode_quintuple_gen_var_4,
        &random_float_float_rational_unsigned_rounding_mode_quintuple_gen_var_4,
        &special_random_float_float_rational_unsigned_rounding_mode_quintuple_gen_var_4,
    )
}

// -- (Float, Float, Rational, RoundingMode) --

// All `(Float, Float, Rational, RoundingMode)` that are valid inputs to
// `Float::add_mul_rational_round`.
pub fn float_float_rational_rounding_mode_quadruple_gen_var_1() -> FFQRM {
    Generator::new(
        &exhaustive_float_float_rational_rounding_mode_quadruple_gen_var_1,
        &random_float_float_rational_rounding_mode_quadruple_gen_var_1,
        &special_random_float_float_rational_rounding_mode_quadruple_gen_var_1,
    )
}

// All `(Float, Float, Rational, RoundingMode)` that are valid inputs to
// `Float::sub_mul_rational_round`.
pub fn float_float_rational_rounding_mode_quadruple_gen_var_2() -> FFQRM {
    Generator::new(
        &exhaustive_float_float_rational_rounding_mode_quadruple_gen_var_2,
        &random_float_float_rational_rounding_mode_quadruple_gen_var_2,
        &special_random_float_float_rational_rounding_mode_quadruple_gen_var_2,
    )
}

// -- (Float, Float, Float, Rational) --

pub fn float_float_float_rational_quadruple_gen() -> Generator<(Float, Float, Float, Rational)> {
    Generator::new(
        &exhaustive_float_float_float_rational_quadruple_gen,
        &random_float_float_float_rational_quadruple_gen,
        &special_random_float_float_float_rational_quadruple_gen,
    )
}

// -- (Float, Float, Float, Rational, PrimitiveUnsigned) --

// All `(Float, Float, Float, Rational, u64)` where the `u64` is small and positive.
pub fn float_float_float_rational_unsigned_quintuple_gen_var_1() -> FFFQU {
    Generator::new(
        &exhaustive_float_float_float_rational_unsigned_quintuple_gen_var_1,
        &random_float_float_float_rational_unsigned_quintuple_gen_var_1,
        &special_random_float_float_float_rational_unsigned_quintuple_gen_var_1,
    )
}

// -- (Float, Float, Float, Rational, PrimitiveUnsigned, RoundingMode) --

// All `(Float, Float, Float, Rational, u64, RoundingMode)` that are valid inputs to
// `Float::mul_add_mul_rational_prec_round`.
pub fn float_float_float_rational_unsigned_rounding_mode_sextuple_gen_var_1() -> FFFQURM {
    Generator::new(
        &exhaustive_float_float_float_rational_unsigned_rounding_mode_sextuple_gen_var_1,
        &random_float_float_float_rational_unsigned_rounding_mode_sextuple_gen_var_1,
        &special_random_float_float_float_rational_unsigned_rounding_mode_sextuple_gen_var_1,
    )
}

// All `(Float, Float, Float, Rational, u64, RoundingMode)` that are valid inputs to
// `Float::mul_add_mul_rational_prec_round`, with extreme Floats.
pub fn float_float_float_rational_unsigned_rounding_mode_sextuple_gen_var_2() -> FFFQURM {
    Generator::new(
        &exhaustive_float_float_float_rational_unsigned_rounding_mode_sextuple_gen_var_2,
        &random_float_float_float_rational_unsigned_rounding_mode_sextuple_gen_var_2,
        &special_random_float_float_float_rational_unsigned_rounding_mode_sextuple_gen_var_2,
    )
}

// All `(Float, Float, Float, Rational, u64, RoundingMode)` that are valid inputs to
// `Float::mul_sub_mul_rational_prec_round`.
pub fn float_float_float_rational_unsigned_rounding_mode_sextuple_gen_var_3() -> FFFQURM {
    Generator::new(
        &exhaustive_float_float_float_rational_unsigned_rounding_mode_sextuple_gen_var_3,
        &random_float_float_float_rational_unsigned_rounding_mode_sextuple_gen_var_3,
        &special_random_float_float_float_rational_unsigned_rounding_mode_sextuple_gen_var_3,
    )
}

// All `(Float, Float, Float, Rational, u64, RoundingMode)` that are valid inputs to
// `Float::mul_sub_mul_rational_prec_round`, with extreme Floats.
pub fn float_float_float_rational_unsigned_rounding_mode_sextuple_gen_var_4() -> FFFQURM {
    Generator::new(
        &exhaustive_float_float_float_rational_unsigned_rounding_mode_sextuple_gen_var_4,
        &random_float_float_float_rational_unsigned_rounding_mode_sextuple_gen_var_4,
        &special_random_float_float_float_rational_unsigned_rounding_mode_sextuple_gen_var_4,
    )
}

// -- (Float, Float, Float, Rational, RoundingMode) --

// All `(Float, Float, Float, Rational, RoundingMode)` that are valid inputs to
// `Float::mul_add_mul_rational_round`.
pub fn float_float_float_rational_rounding_mode_quintuple_gen_var_1() -> FFFQRM {
    Generator::new(
        &exhaustive_float_float_float_rational_rounding_mode_quintuple_gen_var_1,
        &random_float_float_float_rational_rounding_mode_quintuple_gen_var_1,
        &special_random_float_float_float_rational_rounding_mode_quintuple_gen_var_1,
    )
}

// All `(Float, Float, Float, Rational, RoundingMode)` that are valid inputs to
// `Float::mul_sub_mul_rational_round`.
pub fn float_float_float_rational_rounding_mode_quintuple_gen_var_2() -> FFFQRM {
    Generator::new(
        &exhaustive_float_float_float_rational_rounding_mode_quintuple_gen_var_2,
        &random_float_float_float_rational_rounding_mode_quintuple_gen_var_2,
        &special_random_float_float_float_rational_rounding_mode_quintuple_gen_var_2,
    )
}

// -- (Float, Float, Rational) --

pub fn float_float_rational_triple_gen() -> Generator<(Float, Float, Rational)> {
    Generator::new(
        &exhaustive_float_float_rational_triple_gen,
        &random_float_float_rational_triple_gen,
        &special_random_float_float_rational_triple_gen,
    )
}

// -- (Float, Float, RoundingMode) --

// All `(Float, Float, RoundingMode)` that are valid inputs to `Float::add_round`.
pub fn float_float_rounding_mode_triple_gen_var_1() -> Generator<(Float, Float, RoundingMode)> {
    Generator::new(
        &exhaustive_float_float_rounding_mode_triple_gen_var_1,
        &random_float_float_rounding_mode_triple_gen_var_1,
        &special_random_float_float_rounding_mode_triple_gen_var_1,
    )
}

pub fn float_float_rounding_mode_triple_gen_var_1_rm() -> Generator<(
    (rug::Float, rug::Float, rug::float::Round),
    (Float, Float, RoundingMode),
)> {
    Generator::new(
        &|| {
            float_float_rounding_mode_triple_rm(
                exhaustive_float_float_rounding_mode_triple_gen_var_3(),
            )
        },
        &|config| {
            float_float_rounding_mode_triple_rm(random_float_float_rounding_mode_triple_gen_var_3(
                config,
            ))
        },
        &|config| {
            float_float_rounding_mode_triple_rm(
                special_random_float_float_rounding_mode_triple_gen_var_3(config),
            )
        },
    )
}

// All `(Float, Float, RoundingMode)` that are valid inputs to `Float::sub_round`.
pub fn float_float_rounding_mode_triple_gen_var_2() -> Generator<(Float, Float, RoundingMode)> {
    Generator::new(
        &exhaustive_float_float_rounding_mode_triple_gen_var_2,
        &random_float_float_rounding_mode_triple_gen_var_2,
        &special_random_float_float_rounding_mode_triple_gen_var_2,
    )
}

// All `(Float, Float, RoundingMode)` that are valid inputs to `Float::add_round` or
// `Float::sub_round`, excluding those with Exact.
pub fn float_float_rounding_mode_triple_gen_var_3_rm() -> Generator<(
    (rug::Float, rug::Float, rug::float::Round),
    (Float, Float, RoundingMode),
)> {
    Generator::new(
        &|| {
            float_float_rounding_mode_triple_rm(
                exhaustive_float_float_rounding_mode_triple_gen_var_3(),
            )
        },
        &|config| {
            float_float_rounding_mode_triple_rm(random_float_float_rounding_mode_triple_gen_var_3(
                config,
            ))
        },
        &|config| {
            float_float_rounding_mode_triple_rm(
                special_random_float_float_rounding_mode_triple_gen_var_3(config),
            )
        },
    )
}

// All `(Float, Float, RoundingMode)` that are valid inputs to `Float::add_round`, where the
// `Float`s have the same precision, which is greater than zero and less than `Limb::WIDTH`.
pub fn float_float_rounding_mode_triple_gen_var_4() -> Generator<(Float, Float, RoundingMode)> {
    Generator::new(
        &exhaustive_float_float_rounding_mode_triple_gen_var_4,
        &random_float_float_rounding_mode_triple_gen_var_4,
        &special_random_float_float_rounding_mode_triple_gen_var_4,
    )
}

// All `(Float, Float, RoundingMode)` that are valid inputs to `Float::add_round`, where the
// `Float`s have the same precision, which is `Limb::WIDTH`.
pub fn float_float_rounding_mode_triple_gen_var_5() -> Generator<(Float, Float, RoundingMode)> {
    Generator::new(
        &exhaustive_float_float_rounding_mode_triple_gen_var_5,
        &random_float_float_rounding_mode_triple_gen_var_5,
        &special_random_float_float_rounding_mode_triple_gen_var_5,
    )
}

// All `(Float, Float, RoundingMode)` that are valid inputs to `Float::add_round`, where the
// `Float`s have the same precision, which is greater than `Limb::WIDTH` and less than twice
// `Limb::WIDTH`.
pub fn float_float_rounding_mode_triple_gen_var_6() -> Generator<(Float, Float, RoundingMode)> {
    Generator::new(
        &exhaustive_float_float_rounding_mode_triple_gen_var_6,
        &random_float_float_rounding_mode_triple_gen_var_6,
        &special_random_float_float_rounding_mode_triple_gen_var_6,
    )
}

// All `(Float, Float, RoundingMode)` that are valid inputs to `Float::add_round`, where the
// `Float`s have the same precision, which is twice `Limb::WIDTH`.
pub fn float_float_rounding_mode_triple_gen_var_7() -> Generator<(Float, Float, RoundingMode)> {
    Generator::new(
        &exhaustive_float_float_rounding_mode_triple_gen_var_7,
        &random_float_float_rounding_mode_triple_gen_var_7,
        &special_random_float_float_rounding_mode_triple_gen_var_7,
    )
}

// All `(Float, Float, RoundingMode)` that are valid inputs to `Float::add_round`, where the
// `Float`s have the same precision, which is greater than twice `Limb::WIDTH` and less than three
// times `Limb::WIDTH`.
pub fn float_float_rounding_mode_triple_gen_var_8() -> Generator<(Float, Float, RoundingMode)> {
    Generator::new(
        &exhaustive_float_float_rounding_mode_triple_gen_var_8,
        &random_float_float_rounding_mode_triple_gen_var_8,
        &special_random_float_float_rounding_mode_triple_gen_var_8,
    )
}

// All `(Float, Float, RoundingMode)` that are valid inputs to `Float::add_round`, where the
// `Float`s have the same precision, which is greater than or equal to three times `Limb::WIDTH`.
pub fn float_float_rounding_mode_triple_gen_var_9() -> Generator<(Float, Float, RoundingMode)> {
    Generator::new(
        &exhaustive_float_float_rounding_mode_triple_gen_var_9,
        &random_float_float_rounding_mode_triple_gen_var_9,
        &special_random_float_float_rounding_mode_triple_gen_var_9,
    )
}

// All `(Float, Float, RoundingMode)` that are valid inputs to `Float::sub_round`, where the
// `Float`s have the same precision, which is greater than zero and less than `Limb::WIDTH`.
pub fn float_float_rounding_mode_triple_gen_var_10() -> Generator<(Float, Float, RoundingMode)> {
    Generator::new(
        &exhaustive_float_float_rounding_mode_triple_gen_var_10,
        &random_float_float_rounding_mode_triple_gen_var_10,
        &special_random_float_float_rounding_mode_triple_gen_var_10,
    )
}

// All `(Float, Float, RoundingMode)` that are valid inputs to `Float::sub_round`, where the
// `Float`s have the same precision, which is `Limb::WIDTH`.
pub fn float_float_rounding_mode_triple_gen_var_11() -> Generator<(Float, Float, RoundingMode)> {
    Generator::new(
        &exhaustive_float_float_rounding_mode_triple_gen_var_11,
        &random_float_float_rounding_mode_triple_gen_var_11,
        &special_random_float_float_rounding_mode_triple_gen_var_11,
    )
}

// All `(Float, Float, RoundingMode)` that are valid inputs to `Float::sub_round`, where the
// `Float`s have the same precision, which is greater than `Limb::WIDTH` and less than twice
// `Limb::WIDTH`.
pub fn float_float_rounding_mode_triple_gen_var_12() -> Generator<(Float, Float, RoundingMode)> {
    Generator::new(
        &exhaustive_float_float_rounding_mode_triple_gen_var_12,
        &random_float_float_rounding_mode_triple_gen_var_12,
        &special_random_float_float_rounding_mode_triple_gen_var_12,
    )
}

// All `(Float, Float, RoundingMode)` that are valid inputs to `Float::sub_round`, where the
// `Float`s have the same precision, which is twice `Limb::WIDTH`.
pub fn float_float_rounding_mode_triple_gen_var_13() -> Generator<(Float, Float, RoundingMode)> {
    Generator::new(
        &exhaustive_float_float_rounding_mode_triple_gen_var_13,
        &random_float_float_rounding_mode_triple_gen_var_13,
        &special_random_float_float_rounding_mode_triple_gen_var_13,
    )
}

// All `(Float, Float, RoundingMode)` that are valid inputs to `Float::sub_round`, where the
// `Float`s have the same precision, which is greater than twice `Limb::WIDTH` and less than three
// times `Limb::WIDTH`.
pub fn float_float_rounding_mode_triple_gen_var_14() -> Generator<(Float, Float, RoundingMode)> {
    Generator::new(
        &exhaustive_float_float_rounding_mode_triple_gen_var_14,
        &random_float_float_rounding_mode_triple_gen_var_14,
        &special_random_float_float_rounding_mode_triple_gen_var_14,
    )
}

// All `(Float, Float, RoundingMode)` that are valid inputs to `Float::sub_round`, where the
// `Float`s have the same precision, which is greater than or equal to three times `Limb::WIDTH`.
pub fn float_float_rounding_mode_triple_gen_var_15() -> Generator<(Float, Float, RoundingMode)> {
    Generator::new(
        &exhaustive_float_float_rounding_mode_triple_gen_var_15,
        &random_float_float_rounding_mode_triple_gen_var_15,
        &special_random_float_float_rounding_mode_triple_gen_var_15,
    )
}

// All `(Float, Float, RoundingMode)` that are valid inputs to `Float::mul_round`.
pub fn float_float_rounding_mode_triple_gen_var_16() -> Generator<(Float, Float, RoundingMode)> {
    Generator::new(
        &exhaustive_float_float_rounding_mode_triple_gen_var_16,
        &random_float_float_rounding_mode_triple_gen_var_16,
        &special_random_float_float_rounding_mode_triple_gen_var_16,
    )
}

pub fn float_float_rounding_mode_triple_gen_var_16_rm() -> Generator<(
    (rug::Float, rug::Float, rug::float::Round),
    (Float, Float, RoundingMode),
)> {
    Generator::new(
        &|| {
            float_float_rounding_mode_triple_rm(
                exhaustive_float_float_rounding_mode_triple_gen_var_16(),
            )
        },
        &|config| {
            float_float_rounding_mode_triple_rm(random_float_float_rounding_mode_triple_gen_var_16(
                config,
            ))
        },
        &|config| {
            float_float_rounding_mode_triple_rm(
                special_random_float_float_rounding_mode_triple_gen_var_16(config),
            )
        },
    )
}

// All `(Float, Float, RoundingMode)` that are valid inputs to `Float::mul_round`, where the
// `Float`s have the same precision, which is greater than zero and less than `Limb::WIDTH`.
pub fn float_float_rounding_mode_triple_gen_var_17() -> Generator<(Float, Float, RoundingMode)> {
    Generator::new(
        &exhaustive_float_float_rounding_mode_triple_gen_var_17,
        &random_float_float_rounding_mode_triple_gen_var_17,
        &special_random_float_float_rounding_mode_triple_gen_var_17,
    )
}

// All `(Float, Float, RoundingMode)` that are valid inputs to `Float::mul_round`, where the
// `Float`s have the same precision, which is `Limb::WIDTH`.
pub fn float_float_rounding_mode_triple_gen_var_18() -> Generator<(Float, Float, RoundingMode)> {
    Generator::new(
        &exhaustive_float_float_rounding_mode_triple_gen_var_18,
        &random_float_float_rounding_mode_triple_gen_var_18,
        &special_random_float_float_rounding_mode_triple_gen_var_18,
    )
}

// All `(Float, Float, RoundingMode)` that are valid inputs to `Float::mul_round`, where the
// `Float`s have the same precision, which is greater than `Limb::WIDTH` and less than twice
// `Limb::WIDTH`.
pub fn float_float_rounding_mode_triple_gen_var_19() -> Generator<(Float, Float, RoundingMode)> {
    Generator::new(
        &exhaustive_float_float_rounding_mode_triple_gen_var_19,
        &random_float_float_rounding_mode_triple_gen_var_19,
        &special_random_float_float_rounding_mode_triple_gen_var_19,
    )
}

// All `(Float, Float, RoundingMode)` that are valid inputs to `Float::mul_round`, where the
// `Float`s have the same precision, which is twice `Limb::WIDTH`.
pub fn float_float_rounding_mode_triple_gen_var_20() -> Generator<(Float, Float, RoundingMode)> {
    Generator::new(
        &exhaustive_float_float_rounding_mode_triple_gen_var_20,
        &random_float_float_rounding_mode_triple_gen_var_20,
        &special_random_float_float_rounding_mode_triple_gen_var_20,
    )
}

// All `(Float, Float, RoundingMode)` that are valid inputs to `Float::mul_round`, where the
// `Float`s have the same precision, which is greater than twice `Limb::WIDTH` and less than three
// times `Limb::WIDTH`.
pub fn float_float_rounding_mode_triple_gen_var_21() -> Generator<(Float, Float, RoundingMode)> {
    Generator::new(
        &exhaustive_float_float_rounding_mode_triple_gen_var_21,
        &random_float_float_rounding_mode_triple_gen_var_21,
        &special_random_float_float_rounding_mode_triple_gen_var_21,
    )
}

// All `(Float, Float, RoundingMode)` that are valid inputs to `Float::mul_round`, where the
// `Float`s have the same precision, which is greater than or equal to three times `Limb::WIDTH`.
pub fn float_float_rounding_mode_triple_gen_var_22() -> Generator<(Float, Float, RoundingMode)> {
    Generator::new(
        &exhaustive_float_float_rounding_mode_triple_gen_var_22,
        &random_float_float_rounding_mode_triple_gen_var_22,
        &special_random_float_float_rounding_mode_triple_gen_var_22,
    )
}

// All `(Float, Float, RoundingMode)` that are valid inputs to `Float::div_round`.
pub fn float_float_rounding_mode_triple_gen_var_23() -> Generator<(Float, Float, RoundingMode)> {
    Generator::new(
        &exhaustive_float_float_rounding_mode_triple_gen_var_23,
        &random_float_float_rounding_mode_triple_gen_var_23,
        &special_random_float_float_rounding_mode_triple_gen_var_23,
    )
}

pub fn float_float_rounding_mode_triple_gen_var_23_rm() -> Generator<(
    (rug::Float, rug::Float, rug::float::Round),
    (Float, Float, RoundingMode),
)> {
    Generator::new(
        &|| {
            float_float_rounding_mode_triple_rm(
                exhaustive_float_float_rounding_mode_triple_gen_var_23(),
            )
        },
        &|config| {
            float_float_rounding_mode_triple_rm(random_float_float_rounding_mode_triple_gen_var_23(
                config,
            ))
        },
        &|config| {
            float_float_rounding_mode_triple_rm(
                special_random_float_float_rounding_mode_triple_gen_var_23(config),
            )
        },
    )
}

// All `(Float, Float, RoundingMode)` that are valid inputs to `Float::div_round`, where the
// `Float`s have the same precision, which is greater than zero and less than `Limb::WIDTH`.
pub fn float_float_rounding_mode_triple_gen_var_24() -> Generator<(Float, Float, RoundingMode)> {
    Generator::new(
        &exhaustive_float_float_rounding_mode_triple_gen_var_24,
        &random_float_float_rounding_mode_triple_gen_var_24,
        &special_random_float_float_rounding_mode_triple_gen_var_24,
    )
}

// All `(Float, Float, RoundingMode)` that are valid inputs to `Float::div_round`, where the
// `Float`s have the same precision, which is `Limb::WIDTH`.
pub fn float_float_rounding_mode_triple_gen_var_25() -> Generator<(Float, Float, RoundingMode)> {
    Generator::new(
        &exhaustive_float_float_rounding_mode_triple_gen_var_25,
        &random_float_float_rounding_mode_triple_gen_var_25,
        &special_random_float_float_rounding_mode_triple_gen_var_25,
    )
}

// All `(Float, Float, RoundingMode)` that are valid inputs to `Float::div_round`, where the
// `Float`s have the same precision, which is greater than `Limb::WIDTH` and less than twice
// `Limb::WIDTH`.
pub fn float_float_rounding_mode_triple_gen_var_26() -> Generator<(Float, Float, RoundingMode)> {
    Generator::new(
        &exhaustive_float_float_rounding_mode_triple_gen_var_26,
        &random_float_float_rounding_mode_triple_gen_var_26,
        &special_random_float_float_rounding_mode_triple_gen_var_26,
    )
}

// All `(Float, Float, RoundingMode)` that are valid inputs to `Float::div_round`, where the
// `Float`s have different precisions and that the precision of the second float is less than or
// equal to `Limb::WIDTH`.
pub fn float_float_rounding_mode_triple_gen_var_27() -> Generator<(Float, Float, RoundingMode)> {
    Generator::new(
        &exhaustive_float_float_rounding_mode_triple_gen_var_27,
        &random_float_float_rounding_mode_triple_gen_var_27,
        &special_random_float_float_rounding_mode_triple_gen_var_27,
    )
}

// All `(Float, Float, RoundingMode)` that are valid inputs to `Float::div_round`, where the
// `Float`s have different precisions and that the precision of the second float is greater than
// `Limb::WIDTH`.
pub fn float_float_rounding_mode_triple_gen_var_28() -> Generator<(Float, Float, RoundingMode)> {
    Generator::new(
        &exhaustive_float_float_rounding_mode_triple_gen_var_28,
        &random_float_float_rounding_mode_triple_gen_var_28,
        &special_random_float_float_rounding_mode_triple_gen_var_28,
    )
}

// All `(Float, Float, RoundingMode)` that are valid inputs to `Float::add_round`, and the `Float`s
// may be extreme.
pub fn float_float_rounding_mode_triple_gen_var_29() -> Generator<(Float, Float, RoundingMode)> {
    Generator::new(
        &exhaustive_float_float_rounding_mode_triple_gen_var_29,
        &random_float_float_rounding_mode_triple_gen_var_29,
        &special_random_float_float_rounding_mode_triple_gen_var_29,
    )
}

// All `(Float, Float, RoundingMode)` that are valid inputs to `Float::sub_round`, and the `Float`s
// may be extreme.
pub fn float_float_rounding_mode_triple_gen_var_30() -> Generator<(Float, Float, RoundingMode)> {
    Generator::new(
        &exhaustive_float_float_rounding_mode_triple_gen_var_30,
        &random_float_float_rounding_mode_triple_gen_var_30,
        &special_random_float_float_rounding_mode_triple_gen_var_30,
    )
}

// All `(Float, Float, RoundingMode)` that are valid inputs to `Float::mul_round`, and the `Float`s
// may be extreme.
pub fn float_float_rounding_mode_triple_gen_var_31() -> Generator<(Float, Float, RoundingMode)> {
    Generator::new(
        &exhaustive_float_float_rounding_mode_triple_gen_var_31,
        &random_float_float_rounding_mode_triple_gen_var_31,
        &special_random_float_float_rounding_mode_triple_gen_var_31,
    )
}

// All `(Float, Float, RoundingMode)` that are valid inputs to `Float::div_round`, where the
// `Float`s may be extreme.
pub fn float_float_rounding_mode_triple_gen_var_32() -> Generator<(Float, Float, RoundingMode)> {
    Generator::new(
        &exhaustive_float_float_rounding_mode_triple_gen_var_32,
        &random_float_float_rounding_mode_triple_gen_var_32,
        &special_random_float_float_rounding_mode_triple_gen_var_32,
    )
}

// All `(Float, Float, RoundingMode)` that are valid inputs to `Float::agm_round`.
pub fn float_float_rounding_mode_triple_gen_var_33() -> Generator<(Float, Float, RoundingMode)> {
    Generator::new(
        &exhaustive_float_float_rounding_mode_triple_gen_var_33,
        &random_float_float_rounding_mode_triple_gen_var_33,
        &special_random_float_float_rounding_mode_triple_gen_var_33,
    )
}

pub fn float_float_rounding_mode_triple_gen_var_33_rm() -> Generator<(
    (rug::Float, rug::Float, rug::float::Round),
    (Float, Float, RoundingMode),
)> {
    Generator::new(
        &|| {
            float_float_rounding_mode_triple_rm(
                exhaustive_float_float_rounding_mode_triple_gen_var_33(),
            )
        },
        &|config| {
            float_float_rounding_mode_triple_rm(random_float_float_rounding_mode_triple_gen_var_33(
                config,
            ))
        },
        &|config| {
            float_float_rounding_mode_triple_rm(
                special_random_float_float_rounding_mode_triple_gen_var_33(config),
            )
        },
    )
}

// All `(Float, Float, RoundingMode)` that are valid inputs to `Float::agm_round`, where the
// `Float`s may be extreme.
pub fn float_float_rounding_mode_triple_gen_var_34() -> Generator<(Float, Float, RoundingMode)> {
    Generator::new(
        &exhaustive_float_float_rounding_mode_triple_gen_var_34,
        &random_float_float_rounding_mode_triple_gen_var_34,
        &special_random_float_float_rounding_mode_triple_gen_var_34,
    )
}

// All `(Float, Float, RoundingMode)` that are valid inputs to `Float::hypot_round`.
pub fn float_float_rounding_mode_triple_gen_var_43() -> Generator<(Float, Float, RoundingMode)> {
    Generator::new(
        &exhaustive_float_float_rounding_mode_triple_gen_var_43,
        &random_float_float_rounding_mode_triple_gen_var_43,
        &special_random_float_float_rounding_mode_triple_gen_var_43,
    )
}

pub fn float_float_rounding_mode_triple_gen_var_43_rm() -> Generator<(
    (rug::Float, rug::Float, rug::float::Round),
    (Float, Float, RoundingMode),
)> {
    Generator::new(
        &|| {
            float_float_rounding_mode_triple_rm(
                exhaustive_float_float_rounding_mode_triple_gen_var_43(),
            )
        },
        &|config| {
            float_float_rounding_mode_triple_rm(random_float_float_rounding_mode_triple_gen_var_43(
                config,
            ))
        },
        &|config| {
            float_float_rounding_mode_triple_rm(
                special_random_float_float_rounding_mode_triple_gen_var_43(config),
            )
        },
    )
}

// All `(Float, Float, RoundingMode)` that are valid inputs to `Float::hypot_round`, where the
// `Float`s may be extreme.
pub fn float_float_rounding_mode_triple_gen_var_44() -> Generator<(Float, Float, RoundingMode)> {
    Generator::new(
        &exhaustive_float_float_rounding_mode_triple_gen_var_44,
        &random_float_float_rounding_mode_triple_gen_var_44,
        &special_random_float_float_rounding_mode_triple_gen_var_44,
    )
}

// All `(Float, Float, RoundingMode)` that are valid inputs to `Float.log_base_float_base_round`
// (var_36 over extreme `Float`s).
pub fn float_float_rounding_mode_triple_gen_var_35() -> Generator<(Float, Float, RoundingMode)> {
    Generator::new(
        &exhaustive_float_float_rounding_mode_triple_gen_var_35,
        &random_float_float_rounding_mode_triple_gen_var_35,
        &special_random_float_float_rounding_mode_triple_gen_var_35,
    )
}

pub fn float_float_rounding_mode_triple_gen_var_36() -> Generator<(Float, Float, RoundingMode)> {
    Generator::new(
        &exhaustive_float_float_rounding_mode_triple_gen_var_36,
        &random_float_float_rounding_mode_triple_gen_var_36,
        &special_random_float_float_rounding_mode_triple_gen_var_36,
    )
}

// All `(Float, Float, RoundingMode)` that are valid inputs to
// `Float.log_base_float_base_1_plus_x_round` (var_38 over extreme `Float`s).
pub fn float_float_rounding_mode_triple_gen_var_37() -> Generator<(Float, Float, RoundingMode)> {
    Generator::new(
        &exhaustive_float_float_rounding_mode_triple_gen_var_37,
        &random_float_float_rounding_mode_triple_gen_var_37,
        &special_random_float_float_rounding_mode_triple_gen_var_37,
    )
}

pub fn float_float_rounding_mode_triple_gen_var_38() -> Generator<(Float, Float, RoundingMode)> {
    Generator::new(
        &exhaustive_float_float_rounding_mode_triple_gen_var_38,
        &random_float_float_rounding_mode_triple_gen_var_38,
        &special_random_float_float_rounding_mode_triple_gen_var_38,
    )
}

// All `(Float, Float, RoundingMode)`. All rounding modes, including `Exact`, are valid inputs to
// `Float::min_round` and `Float::max_round`, since the result is one of the operands rounded to a
// precision at least as high as its own.
pub fn float_float_rounding_mode_triple_gen_var_39() -> Generator<(Float, Float, RoundingMode)> {
    Generator::new(
        &exhaustive_float_float_rounding_mode_triple_gen_var_39,
        &random_float_float_rounding_mode_triple_gen_var_39,
        &special_random_float_float_rounding_mode_triple_gen_var_39,
    )
}

pub fn float_float_rounding_mode_triple_gen_var_39_rm() -> Generator<(
    (rug::Float, rug::Float, rug::float::Round),
    (Float, Float, RoundingMode),
)> {
    Generator::new(
        &|| {
            float_float_rounding_mode_triple_rm(
                exhaustive_float_float_rounding_mode_triple_gen_var_39(),
            )
        },
        &|config| {
            float_float_rounding_mode_triple_rm(random_float_float_rounding_mode_triple_gen_var_39(
                config,
            ))
        },
        &|config| {
            float_float_rounding_mode_triple_rm(
                special_random_float_float_rounding_mode_triple_gen_var_39(config),
            )
        },
    )
}

// All `(Float, Float, RoundingMode)` that are valid inputs to `Float::rem_round`.
pub fn float_float_rounding_mode_triple_gen_var_40() -> Generator<(Float, Float, RoundingMode)> {
    Generator::new(
        &exhaustive_float_float_rounding_mode_triple_gen_var_40,
        &random_float_float_rounding_mode_triple_gen_var_40,
        &special_random_float_float_rounding_mode_triple_gen_var_40,
    )
}

// All `(Float, Float, RoundingMode)` that are valid inputs to `Float::ieee_remainder_round`.
pub fn float_float_rounding_mode_triple_gen_var_41() -> Generator<(Float, Float, RoundingMode)> {
    Generator::new(
        &exhaustive_float_float_rounding_mode_triple_gen_var_41,
        &random_float_float_rounding_mode_triple_gen_var_41,
        &special_random_float_float_rounding_mode_triple_gen_var_41,
    )
}

// -- (Float, GaussianInteger) --

pub fn float_gaussian_integer_pair_gen() -> Generator<(Float, GaussianInteger)> {
    Generator::new(
        &exhaustive_float_gaussian_integer_pair_gen,
        &random_float_gaussian_integer_pair_gen,
        &special_random_float_gaussian_integer_pair_gen,
    )
}

// -- (Float, GaussianRational) --

pub fn float_gaussian_rational_pair_gen() -> Generator<(Float, GaussianRational)> {
    Generator::new(
        &exhaustive_float_gaussian_rational_pair_gen,
        &random_float_gaussian_rational_pair_gen,
        &special_random_float_gaussian_rational_pair_gen,
    )
}

// -- (Float, Integer) --

pub fn float_integer_pair_gen() -> Generator<(Float, Integer)> {
    Generator::new(
        &exhaustive_float_integer_pair_gen,
        &random_float_integer_pair_gen,
        &special_random_float_integer_pair_gen,
    )
}

// All `(Float, String)` where the `String` is a valid single-conversion `%R` printf format string
// (as accepted by `gmp_format` with a `Float`).
pub fn float_string_pair_gen_var_1() -> Generator<(Float, String)> {
    Generator::new(
        &exhaustive_float_string_pair_gen_var_1,
        &random_float_string_pair_gen_var_1,
        &special_random_float_string_pair_gen_var_1,
    )
}

// The same as var 1, but over extreme `Float`s, and restricted to the format strings whose output
// stays short for them (see `format_string_output_is_bounded`).
pub fn float_string_pair_gen_var_2() -> Generator<(Float, String)> {
    Generator::new(
        &exhaustive_float_string_pair_gen_var_2,
        &random_float_string_pair_gen_var_2,
        &special_random_float_string_pair_gen_var_2,
    )
}

pub fn float_integer_pair_gen_rm() -> Generator<((rug::Float, rug::Integer), (Float, Integer))> {
    Generator::new(
        &|| float_integer_pair_rm(exhaustive_float_integer_pair_gen()),
        &|config| float_integer_pair_rm(random_float_integer_pair_gen(config)),
        &|config| float_integer_pair_rm(special_random_float_integer_pair_gen(config)),
    )
}

// All pairs of finite Floats and Integers.
pub fn float_integer_pair_gen_var_1() -> Generator<(Float, Integer)> {
    Generator::new(
        &exhaustive_float_integer_pair_gen_var_1,
        &random_float_integer_pair_gen_var_1,
        &special_random_float_integer_pair_gen_var_1,
    )
}

// All pairs of Floats and Integers, where the Float is extreme.
pub fn float_integer_pair_gen_var_2() -> Generator<(Float, Integer)> {
    Generator::new(
        &exhaustive_float_integer_pair_gen_var_2,
        &random_float_integer_pair_gen_var_2,
        &special_random_float_integer_pair_gen_var_2,
    )
}

// -- (Float, Integer, PrimitiveUnsigned) --

pub fn float_integer_unsigned_triple_gen_var_1<T: PrimitiveUnsigned>()
-> Generator<(Float, Integer, T)> {
    Generator::new(
        &exhaustive_float_integer_unsigned_triple_gen_var_1,
        &random_float_integer_unsigned_triple_gen_var_1,
        &special_random_float_integer_unsigned_triple_gen_var_1,
    )
}

// All `(Float, Integer, T)` where the `Float` is extreme and the `T` is unsigned, small, and
// positive.
pub fn float_integer_unsigned_triple_gen_var_2<T: PrimitiveUnsigned>()
-> Generator<(Float, Integer, T)> {
    Generator::new(
        &exhaustive_float_integer_unsigned_triple_gen_var_2,
        &random_float_integer_unsigned_triple_gen_var_1,
        &special_random_float_integer_unsigned_triple_gen_var_1,
    )
}

// -- (Float, Integer, PrimitiveUnsigned, RoundingMode) --

// All `(Float, Integer, u64, RoundingMode)` that are valid inputs to
// `Float::pow_integer_prec_round`.
pub fn float_integer_unsigned_rounding_mode_quadruple_gen_var_1()
-> Generator<(Float, Integer, u64, RoundingMode)> {
    Generator::new(
        &exhaustive_float_integer_unsigned_rounding_mode_quadruple_gen_var_1,
        &random_float_integer_unsigned_rounding_mode_quadruple_gen_var_1,
        &special_random_float_integer_unsigned_rounding_mode_quadruple_gen_var_1,
    )
}

// All `(Float, Integer, u64, RoundingMode)` valid for `Float::pow_integer_prec_round`, where the
// `Float` is extreme.
pub fn float_integer_unsigned_rounding_mode_quadruple_gen_var_2()
-> Generator<(Float, Integer, u64, RoundingMode)> {
    Generator::new(
        &exhaustive_float_integer_unsigned_rounding_mode_quadruple_gen_var_2,
        &random_float_integer_unsigned_rounding_mode_quadruple_gen_var_2,
        &special_random_float_integer_unsigned_rounding_mode_quadruple_gen_var_2,
    )
}

// -- (Float, Integer, Integer) --

pub fn float_integer_integer_triple_gen() -> Generator<(Float, Integer, Integer)> {
    Generator::new(
        &exhaustive_float_integer_integer_triple_gen,
        &random_float_integer_integer_triple_gen,
        &special_random_float_integer_integer_triple_gen,
    )
}

// -- (Float, Natural) --

pub fn float_natural_pair_gen() -> Generator<(Float, Natural)> {
    Generator::new(
        &exhaustive_float_natural_pair_gen,
        &random_float_natural_pair_gen,
        &special_random_float_natural_pair_gen,
    )
}

pub fn float_natural_pair_gen_rm() -> Generator<((rug::Float, rug::Integer), (Float, Natural))> {
    Generator::new(
        &|| float_natural_pair_rm(exhaustive_float_natural_pair_gen()),
        &|config| float_natural_pair_rm(random_float_natural_pair_gen(config)),
        &|config| float_natural_pair_rm(special_random_float_natural_pair_gen(config)),
    )
}

// All pairs of finite Floats and Naturals.
pub fn float_natural_pair_gen_var_1() -> Generator<(Float, Natural)> {
    Generator::new(
        &exhaustive_float_natural_pair_gen_var_1,
        &random_float_natural_pair_gen_var_1,
        &special_random_float_natural_pair_gen_var_1,
    )
}

// All pairs of Floats and Naturals, where the Float is extreme.
pub fn float_natural_pair_gen_var_2() -> Generator<(Float, Natural)> {
    Generator::new(
        &exhaustive_float_natural_pair_gen_var_2,
        &random_float_natural_pair_gen_var_2,
        &special_random_float_natural_pair_gen_var_2,
    )
}

// -- (Float, Natural, Natural) --

pub fn float_natural_natural_triple_gen() -> Generator<(Float, Natural, Natural)> {
    Generator::new(
        &exhaustive_float_natural_natural_triple_gen,
        &random_float_natural_natural_triple_gen,
        &special_random_float_natural_natural_triple_gen,
    )
}

// -- (Float, Ordering) --

pub fn float_ordering_pair_gen() -> Generator<(Float, Ordering)> {
    Generator::new(
        &exhaustive_float_ordering_pair_gen,
        &random_float_ordering_pair_gen,
        &special_random_float_ordering_pair_gen,
    )
}

// All `(Float, Ordering)` where the `Float` is extreme.
pub fn float_ordering_pair_gen_var_1() -> Generator<(Float, Ordering)> {
    Generator::new(
        &exhaustive_float_ordering_pair_gen_var_1,
        &random_float_ordering_pair_gen_var_1,
        &special_random_float_ordering_pair_gen_var_1,
    )
}

// -- (Float, PrimitiveFloat) --

pub fn float_primitive_float_pair_gen<T: PrimitiveFloat>() -> Generator<(Float, T)> {
    Generator::new(
        &exhaustive_float_primitive_float_pair_gen,
        &random_float_primitive_float_pair_gen,
        &special_random_float_primitive_float_pair_gen,
    )
}

pub fn float_primitive_float_pair_gen_rm<T: PrimitiveFloat>()
-> Generator<((rug::Float, T), (Float, T))> {
    Generator::new(
        &|| float_primitive_float_pair_rm(exhaustive_float_primitive_float_pair_gen()),
        &|config| float_primitive_float_pair_rm(random_float_primitive_float_pair_gen(config)),
        &|config| {
            float_primitive_float_pair_rm(special_random_float_primitive_float_pair_gen(config))
        },
    )
}

// All `(Float, T)` where the Float is extreme and `T` is a primitive float.
pub fn float_primitive_float_pair_gen_var_1<T: PrimitiveFloat>() -> Generator<(Float, T)> {
    Generator::new(
        &exhaustive_float_primitive_float_pair_gen_var_1,
        &random_float_primitive_float_pair_gen_var_1,
        &special_random_float_primitive_float_pair_gen_var_1,
    )
}

// -- (Float, PrimitiveFloat, PrimitiveFloat) --

pub fn float_primitive_float_primitive_float_triple_gen<T: PrimitiveFloat>()
-> Generator<(Float, T, T)> {
    Generator::new(
        &exhaustive_float_primitive_float_primitive_float_triple_gen,
        &random_float_primitive_float_primitive_float_triple_gen,
        &special_random_float_primitive_float_primitive_float_triple_gen,
    )
}

// -- (Float, PrimitiveSigned) --

pub fn float_signed_pair_gen<T: PrimitiveSigned>() -> Generator<(Float, T)> {
    Generator::new(
        &exhaustive_float_signed_pair_gen,
        &random_float_signed_pair_gen,
        &special_random_float_signed_pair_gen,
    )
}

pub fn float_signed_pair_gen_rm<T: PrimitiveSigned>() -> Generator<((rug::Float, T), (Float, T))> {
    Generator::new(
        &|| float_primitive_int_pair_rm(exhaustive_float_signed_pair_gen()),
        &|config| float_primitive_int_pair_rm(random_float_signed_pair_gen(config)),
        &|config| float_primitive_int_pair_rm(special_random_float_signed_pair_gen(config)),
    )
}

// All `(Float, T)` where `T` is signed and small and the `Float` is in the range [1.0, 2.0).
pub fn float_signed_pair_gen_var_1<T: PrimitiveSigned>() -> Generator<(Float, T)> {
    Generator::new(
        &exhaustive_float_signed_pair_gen_var_1,
        &random_float_signed_pair_gen_var_1,
        &special_random_float_signed_pair_gen_var_1,
    )
}

// All `(Float, T)` where `T` is small and signed.
pub fn float_signed_pair_gen_var_2<T: PrimitiveSigned>() -> Generator<(Float, T)> {
    Generator::new(
        &exhaustive_float_signed_pair_gen_var_2,
        &random_float_signed_pair_gen_var_2,
        &special_random_float_signed_pair_gen_var_2,
    )
}

pub fn float_signed_pair_gen_var_2_rm<T: PrimitiveSigned>()
-> Generator<((rug::Float, T), (Float, T))> {
    Generator::new(
        &|| float_primitive_int_pair_rm(exhaustive_float_signed_pair_gen_var_2()),
        &|config| float_primitive_int_pair_rm(random_float_signed_pair_gen_var_2(config)),
        &|config| float_primitive_int_pair_rm(special_random_float_signed_pair_gen_var_2(config)),
    )
}

// All `(Float, T)` where the Float is extreme and `T` is small and signed.
pub fn float_signed_pair_gen_var_3<T: PrimitiveSigned>() -> Generator<(Float, T)> {
    Generator::new(
        &exhaustive_float_signed_pair_gen_var_3,
        &random_float_signed_pair_gen_var_3,
        &special_random_float_signed_pair_gen_var_3,
    )
}

// All `(Float, T)` where the Float is extreme and `T` is signed.
pub fn float_signed_pair_gen_var_4<T: PrimitiveSigned>() -> Generator<(Float, T)> {
    Generator::new(
        &exhaustive_float_signed_pair_gen_var_4,
        &random_float_signed_pair_gen_var_4,
        &special_random_float_signed_pair_gen_var_4,
    )
}

// -- (Float, PrimitiveSigned, PrimitiveSigned) --

pub fn float_signed_signed_triple_gen<T: PrimitiveSigned>() -> Generator<(Float, T, T)> {
    Generator::new(
        &exhaustive_float_signed_signed_triple_gen,
        &random_float_primitive_int_primitive_int_triple_gen,
        &special_random_float_signed_signed_triple_gen,
    )
}

// -- (Float, PrimitiveSigned, PrimitiveUnsigned) --

// All `(Float, T, U)` where `T` is signed, `U` is unsigned, and the `U` is positive.
pub fn float_signed_unsigned_triple_gen_var_1<T: PrimitiveSigned, U: PrimitiveUnsigned>()
-> Generator<(Float, T, U)> {
    Generator::new(
        &exhaustive_float_signed_unsigned_triple_gen_var_1,
        &random_float_signed_unsigned_triple_gen_var_1,
        &special_random_float_signed_unsigned_triple_gen_var_1,
    )
}

pub fn float_signed_unsigned_triple_gen_var_1_rm<T: PrimitiveSigned, U: PrimitiveUnsigned>()
-> Generator<((rug::Float, T, U), (Float, T, U))> {
    Generator::new(
        &|| float_t_u_triple_rm(exhaustive_float_signed_unsigned_triple_gen_var_1()),
        &|config| float_t_u_triple_rm(random_float_signed_unsigned_triple_gen_var_1(config)),
        &|config| {
            float_t_u_triple_rm(special_random_float_signed_unsigned_triple_gen_var_1(
                config,
            ))
        },
    )
}

// All `(Float, T, U)` where the `Float` is extreme, `T` is signed, `U` is unsigned, and the `U` is
// positive.
pub fn float_signed_unsigned_triple_gen_var_2<T: PrimitiveSigned, U: PrimitiveUnsigned>()
-> Generator<(Float, T, U)> {
    Generator::new(
        &exhaustive_float_signed_unsigned_triple_gen_var_2,
        &random_float_signed_unsigned_triple_gen_var_2,
        &special_random_float_signed_unsigned_triple_gen_var_2,
    )
}

// -- (Float, PrimitiveSigned, PrimitiveUnsigned, RoundingMode) --

// All `(Float, T, u64, RoundingMode)` where `T` is signed and the quadruple is a valid input to
// `Float::shl_prec_round`.
pub fn float_signed_unsigned_rounding_mode_quadruple_gen_var_1<T: PrimitiveSigned>()
-> Generator<(Float, T, u64, RoundingMode)> {
    Generator::new(
        &exhaustive_float_signed_unsigned_rounding_mode_quadruple_gen_var_1,
        &random_float_signed_unsigned_rounding_mode_quadruple_gen_var_1,
        &special_random_float_signed_unsigned_rounding_mode_quadruple_gen_var_1,
    )
}

pub fn float_signed_unsigned_rounding_mode_quadruple_gen_var_1_rm<T: PrimitiveSigned>()
-> Generator<(
    (rug::Float, T, u64, rug::float::Round),
    (Float, T, u64, RoundingMode),
)> {
    Generator::new(
        &|| {
            float_t_u_rounding_mode_quadruple_rm(
                exhaustive_float_signed_unsigned_rounding_mode_quadruple_gen_var_1(),
            )
        },
        &|config| {
            float_t_u_rounding_mode_quadruple_rm(
                random_float_signed_unsigned_rounding_mode_quadruple_gen_var_1(config),
            )
        },
        &|config| {
            float_t_u_rounding_mode_quadruple_rm(
                special_random_float_signed_unsigned_rounding_mode_quadruple_gen_var_1(config),
            )
        },
    )
}

// All `(Float, T, u64, RoundingMode)` where `T` is signed, the `Float` is extreme, and the
// quadruple is a valid input to `Float::shl_prec_round`.
pub fn float_signed_unsigned_rounding_mode_quadruple_gen_var_2<T: PrimitiveSigned>()
-> Generator<(Float, T, u64, RoundingMode)> {
    Generator::new(
        &exhaustive_float_signed_unsigned_rounding_mode_quadruple_gen_var_2,
        &random_float_signed_unsigned_rounding_mode_quadruple_gen_var_2,
        &special_random_float_signed_unsigned_rounding_mode_quadruple_gen_var_2,
    )
}

// All `(Float, T, u64, RoundingMode)` where `T` is signed and the quadruple is a valid input to
// `Float::shr_prec_round`.
pub fn float_signed_unsigned_rounding_mode_quadruple_gen_var_3<T: PrimitiveSigned>()
-> Generator<(Float, T, u64, RoundingMode)> {
    Generator::new(
        &exhaustive_float_signed_unsigned_rounding_mode_quadruple_gen_var_3,
        &random_float_signed_unsigned_rounding_mode_quadruple_gen_var_3,
        &special_random_float_signed_unsigned_rounding_mode_quadruple_gen_var_3,
    )
}

pub fn float_signed_unsigned_rounding_mode_quadruple_gen_var_3_rm<T: PrimitiveSigned>()
-> Generator<(
    (rug::Float, T, u64, rug::float::Round),
    (Float, T, u64, RoundingMode),
)> {
    Generator::new(
        &|| {
            float_t_u_rounding_mode_quadruple_rm(
                exhaustive_float_signed_unsigned_rounding_mode_quadruple_gen_var_3(),
            )
        },
        &|config| {
            float_t_u_rounding_mode_quadruple_rm(
                random_float_signed_unsigned_rounding_mode_quadruple_gen_var_3(config),
            )
        },
        &|config| {
            float_t_u_rounding_mode_quadruple_rm(
                special_random_float_signed_unsigned_rounding_mode_quadruple_gen_var_3(config),
            )
        },
    )
}

// All `(Float, T, u64, RoundingMode)` where `T` is signed, the `Float` is extreme, and the
// quadruple is a valid input to `Float::shr_prec_round`.
pub fn float_signed_unsigned_rounding_mode_quadruple_gen_var_4<T: PrimitiveSigned>()
-> Generator<(Float, T, u64, RoundingMode)> {
    Generator::new(
        &exhaustive_float_signed_unsigned_rounding_mode_quadruple_gen_var_4,
        &random_float_signed_unsigned_rounding_mode_quadruple_gen_var_4,
        &special_random_float_signed_unsigned_rounding_mode_quadruple_gen_var_4,
    )
}

// All `(Float, i64, u64, RoundingMode)` that are valid inputs to
// `Float::log_base_power_of_2_prec_round`, with the `i64` (the power) nonzero.
pub fn float_signed_unsigned_rounding_mode_quadruple_gen_var_5()
-> Generator<(Float, i64, u64, RoundingMode)> {
    Generator::new(
        &exhaustive_float_signed_unsigned_rounding_mode_quadruple_gen_var_5,
        &random_float_signed_unsigned_rounding_mode_quadruple_gen_var_5,
        &special_random_float_signed_unsigned_rounding_mode_quadruple_gen_var_5,
    )
}

// All `(Float, i64, u64, RoundingMode)` that are valid inputs to
// `Float::log_base_power_of_2_prec_round`, with the `i64` (the power) nonzero, where the `Float`
// may have an extreme exponent.
pub fn float_signed_unsigned_rounding_mode_quadruple_gen_var_6()
-> Generator<(Float, i64, u64, RoundingMode)> {
    Generator::new(
        &exhaustive_float_signed_unsigned_rounding_mode_quadruple_gen_var_6,
        &random_float_signed_unsigned_rounding_mode_quadruple_gen_var_6,
        &special_random_float_signed_unsigned_rounding_mode_quadruple_gen_var_6,
    )
}

pub fn float_signed_unsigned_rounding_mode_quadruple_gen_var_5_rm() -> Generator<(
    (rug::Float, i64, u64, rug::float::Round),
    (Float, i64, u64, RoundingMode),
)> {
    Generator::new(
        &|| {
            float_t_u_rounding_mode_quadruple_rm(
                exhaustive_float_signed_unsigned_rounding_mode_quadruple_gen_var_5(),
            )
        },
        &|config| {
            float_t_u_rounding_mode_quadruple_rm(
                random_float_signed_unsigned_rounding_mode_quadruple_gen_var_5(config),
            )
        },
        &|config| {
            float_t_u_rounding_mode_quadruple_rm(
                special_random_float_signed_unsigned_rounding_mode_quadruple_gen_var_5(config),
            )
        },
    )
}

// All `(Float, i64, u64, RoundingMode)` that are valid inputs to
// `Float::log_base_power_of_2_1_plus_x_prec_round`, with the `i64` (the power) nonzero.
pub fn float_signed_unsigned_rounding_mode_quadruple_gen_var_7()
-> Generator<(Float, i64, u64, RoundingMode)> {
    Generator::new(
        &exhaustive_float_signed_unsigned_rounding_mode_quadruple_gen_var_7,
        &random_float_signed_unsigned_rounding_mode_quadruple_gen_var_7,
        &special_random_float_signed_unsigned_rounding_mode_quadruple_gen_var_7,
    )
}

// All `(Float, i64, u64, RoundingMode)` that are valid inputs to
// `Float::log_base_power_of_2_1_plus_x_prec_round`, with the `i64` (the power) nonzero, where the
// `Float` may have an extreme exponent.
pub fn float_signed_unsigned_rounding_mode_quadruple_gen_var_8()
-> Generator<(Float, i64, u64, RoundingMode)> {
    Generator::new(
        &exhaustive_float_signed_unsigned_rounding_mode_quadruple_gen_var_8,
        &random_float_signed_unsigned_rounding_mode_quadruple_gen_var_8,
        &special_random_float_signed_unsigned_rounding_mode_quadruple_gen_var_8,
    )
}

pub fn float_signed_unsigned_rounding_mode_quadruple_gen_var_7_rm() -> Generator<(
    (rug::Float, i64, u64, rug::float::Round),
    (Float, i64, u64, RoundingMode),
)> {
    Generator::new(
        &|| {
            float_t_u_rounding_mode_quadruple_rm(
                exhaustive_float_signed_unsigned_rounding_mode_quadruple_gen_var_7(),
            )
        },
        &|config| {
            float_t_u_rounding_mode_quadruple_rm(
                random_float_signed_unsigned_rounding_mode_quadruple_gen_var_7(config),
            )
        },
        &|config| {
            float_t_u_rounding_mode_quadruple_rm(
                special_random_float_signed_unsigned_rounding_mode_quadruple_gen_var_7(config),
            )
        },
    )
}

// -- (Float, PrimitiveSigned, RoundingMode) --

// All `(Float, T, RoundingMode)` where `T` is signed and the triple is a valid input to
// `Float::shl_round`.
pub fn float_signed_rounding_mode_triple_gen_var_1<T: PrimitiveSigned>()
-> Generator<(Float, T, RoundingMode)> {
    Generator::new(
        &exhaustive_float_signed_rounding_mode_triple_gen_var_1,
        &random_float_signed_rounding_mode_triple_gen_var_1,
        &special_random_float_signed_rounding_mode_triple_gen_var_1,
    )
}

// All `(Float, T, RoundingMode)` where `T` is signed, the `Float` is extreme, and the triple is a
// valid input to `Float::shl_round`.
pub fn float_signed_rounding_mode_triple_gen_var_2<T: PrimitiveSigned>()
-> Generator<(Float, T, RoundingMode)> {
    Generator::new(
        &exhaustive_float_signed_rounding_mode_triple_gen_var_2,
        &random_float_signed_rounding_mode_triple_gen_var_2,
        &special_random_float_signed_rounding_mode_triple_gen_var_2,
    )
}

// All `(Float, T, RoundingMode)` where `T` is signed, the triple is a valid input to
// `Float::shl_round`, and the `RoundingMode` is not `Exact`.
pub fn float_signed_rounding_mode_triple_gen_var_3<T: PrimitiveSigned>()
-> Generator<(Float, T, RoundingMode)> {
    Generator::new(
        &exhaustive_float_signed_rounding_mode_triple_gen_var_3,
        &random_float_signed_rounding_mode_triple_gen_var_3,
        &special_random_float_signed_rounding_mode_triple_gen_var_3,
    )
}

pub fn float_signed_rounding_mode_triple_gen_var_3_rm() -> Generator<(
    (rug::Float, i32, rug::float::Round),
    (Float, i32, RoundingMode),
)> {
    Generator::new(
        &|| {
            let ts = exhaustive_float_signed_rounding_mode_triple_gen_var_3();
            float_t_rounding_mode_triple_rm(ts)
        },
        &|config| {
            float_t_rounding_mode_triple_rm(random_float_signed_rounding_mode_triple_gen_var_3(
                config,
            ))
        },
        &|config| {
            float_t_rounding_mode_triple_rm(
                special_random_float_signed_rounding_mode_triple_gen_var_3(config),
            )
        },
    )
}

// All `(Float, T, RoundingMode)` where `T` is signed and the triple is a valid input to
// `Float::shr_round`.
pub fn float_signed_rounding_mode_triple_gen_var_4<T: PrimitiveSigned>()
-> Generator<(Float, T, RoundingMode)> {
    Generator::new(
        &exhaustive_float_signed_rounding_mode_triple_gen_var_4,
        &random_float_signed_rounding_mode_triple_gen_var_4,
        &special_random_float_signed_rounding_mode_triple_gen_var_4,
    )
}

// All `(Float, T, RoundingMode)` where `T` is signed, the `Float` is extreme, and the triple is a
// valid input to `Float::shr_round`.
pub fn float_signed_rounding_mode_triple_gen_var_5<T: PrimitiveSigned>()
-> Generator<(Float, T, RoundingMode)> {
    Generator::new(
        &exhaustive_float_signed_rounding_mode_triple_gen_var_5,
        &random_float_signed_rounding_mode_triple_gen_var_5,
        &special_random_float_signed_rounding_mode_triple_gen_var_5,
    )
}

// All `(Float, T, RoundingMode)` where `T` is signed, the triple is a valid input to
// `Float::shr_round`, and the `RoundingMode` is not `Exact`.
pub fn float_signed_rounding_mode_triple_gen_var_6<T: PrimitiveSigned>()
-> Generator<(Float, T, RoundingMode)> {
    Generator::new(
        &exhaustive_float_signed_rounding_mode_triple_gen_var_6,
        &random_float_signed_rounding_mode_triple_gen_var_6,
        &special_random_float_signed_rounding_mode_triple_gen_var_6,
    )
}

pub fn float_signed_rounding_mode_triple_gen_var_6_rm() -> Generator<(
    (rug::Float, i32, rug::float::Round),
    (Float, i32, RoundingMode),
)> {
    Generator::new(
        &|| {
            let ts = exhaustive_float_signed_rounding_mode_triple_gen_var_6();
            float_t_rounding_mode_triple_rm(ts)
        },
        &|config| {
            float_t_rounding_mode_triple_rm(random_float_signed_rounding_mode_triple_gen_var_6(
                config,
            ))
        },
        &|config| {
            float_t_rounding_mode_triple_rm(
                special_random_float_signed_rounding_mode_triple_gen_var_6(config),
            )
        },
    )
}

// All `(Float, i64, RoundingMode)` that are valid inputs to `Float::log_base_power_of_2_round`,
// with the `i64` (the power) nonzero.
pub fn float_signed_rounding_mode_triple_gen_var_7() -> Generator<(Float, i64, RoundingMode)> {
    Generator::new(
        &exhaustive_float_signed_rounding_mode_triple_gen_var_7,
        &random_float_signed_rounding_mode_triple_gen_var_7,
        &special_random_float_signed_rounding_mode_triple_gen_var_7,
    )
}

// All `(Float, i64, RoundingMode)` that are valid inputs to `Float::log_base_power_of_2_round`,
// with the `i64` (the power) nonzero, where the `Float` may have an extreme exponent.
pub fn float_signed_rounding_mode_triple_gen_var_8() -> Generator<(Float, i64, RoundingMode)> {
    Generator::new(
        &exhaustive_float_signed_rounding_mode_triple_gen_var_8,
        &random_float_signed_rounding_mode_triple_gen_var_8,
        &special_random_float_signed_rounding_mode_triple_gen_var_8,
    )
}

pub fn float_signed_rounding_mode_triple_gen_var_7_rm() -> Generator<(
    (rug::Float, i64, rug::float::Round),
    (Float, i64, RoundingMode),
)> {
    Generator::new(
        &|| {
            let ts = exhaustive_float_signed_rounding_mode_triple_gen_var_7();
            float_t_rounding_mode_triple_rm(ts)
        },
        &|config| {
            float_t_rounding_mode_triple_rm(random_float_signed_rounding_mode_triple_gen_var_7(
                config,
            ))
        },
        &|config| {
            float_t_rounding_mode_triple_rm(
                special_random_float_signed_rounding_mode_triple_gen_var_7(config),
            )
        },
    )
}

// All `(Float, i64, RoundingMode)` that are valid inputs to
// `Float::log_base_power_of_2_1_plus_x_round`, with the `i64` (the power) nonzero.
pub fn float_signed_rounding_mode_triple_gen_var_9() -> Generator<(Float, i64, RoundingMode)> {
    Generator::new(
        &exhaustive_float_signed_rounding_mode_triple_gen_var_9,
        &random_float_signed_rounding_mode_triple_gen_var_9,
        &special_random_float_signed_rounding_mode_triple_gen_var_9,
    )
}

// All `(Float, i64, RoundingMode)` that are valid inputs to
// `Float::log_base_power_of_2_1_plus_x_round`, with the `i64` (the power) nonzero, where the
// `Float` may have an extreme exponent.
pub fn float_signed_rounding_mode_triple_gen_var_10() -> Generator<(Float, i64, RoundingMode)> {
    Generator::new(
        &exhaustive_float_signed_rounding_mode_triple_gen_var_10,
        &random_float_signed_rounding_mode_triple_gen_var_10,
        &special_random_float_signed_rounding_mode_triple_gen_var_10,
    )
}

pub fn float_signed_rounding_mode_triple_gen_var_9_rm() -> Generator<(
    (rug::Float, i64, rug::float::Round),
    (Float, i64, RoundingMode),
)> {
    Generator::new(
        &|| {
            let ts = exhaustive_float_signed_rounding_mode_triple_gen_var_9();
            float_t_rounding_mode_triple_rm(ts)
        },
        &|config| {
            float_t_rounding_mode_triple_rm(random_float_signed_rounding_mode_triple_gen_var_9(
                config,
            ))
        },
        &|config| {
            float_t_rounding_mode_triple_rm(
                special_random_float_signed_rounding_mode_triple_gen_var_9(config),
            )
        },
    )
}

// -- (Float, PrimitiveUnsigned) --

pub fn float_unsigned_pair_gen<T: PrimitiveUnsigned>() -> Generator<(Float, T)> {
    Generator::new(
        &exhaustive_float_unsigned_pair_gen,
        &random_float_unsigned_pair_gen,
        &special_random_float_unsigned_pair_gen,
    )
}

type GT<T> = Generator<((rug::Float, T), (Float, T))>;
pub fn float_unsigned_pair_gen_rm<T: PrimitiveUnsigned>() -> GT<T> {
    Generator::new(
        &|| float_primitive_int_pair_rm(exhaustive_float_unsigned_pair_gen()),
        &|config| float_primitive_int_pair_rm(random_float_unsigned_pair_gen(config)),
        &|config| float_primitive_int_pair_rm(special_random_float_unsigned_pair_gen(config)),
    )
}

// All `(Float, T)` where `T` is unsigned, small, and positive.
pub fn float_unsigned_pair_gen_var_1<T: PrimitiveUnsigned>() -> Generator<(Float, T)> {
    Generator::new(
        &exhaustive_float_unsigned_pair_gen_var_1,
        &random_float_unsigned_pair_gen_var_1,
        &special_random_float_unsigned_pair_gen_var_1,
    )
}

pub fn float_unsigned_pair_gen_var_1_rm<T: PrimitiveUnsigned>()
-> Generator<((rug::Float, T), (Float, T))> {
    Generator::new(
        &|| float_primitive_int_pair_rm(exhaustive_float_unsigned_pair_gen_var_1()),
        &|config| float_primitive_int_pair_rm(random_float_unsigned_pair_gen_var_1(config)),
        &|config| float_primitive_int_pair_rm(special_random_float_unsigned_pair_gen_var_1(config)),
    )
}

// All `(Float, T)` where `T` is small and unsigned.
pub fn float_unsigned_pair_gen_var_2<T: PrimitiveUnsigned>() -> Generator<(Float, T)> {
    Generator::new(
        &exhaustive_float_unsigned_pair_gen_var_2,
        &random_float_unsigned_pair_gen_var_2,
        &special_random_float_unsigned_pair_gen_var_2,
    )
}

pub fn float_unsigned_pair_gen_var_2_rm<T: PrimitiveUnsigned>()
-> Generator<((rug::Float, T), (Float, T))> {
    Generator::new(
        &|| float_primitive_int_pair_rm(exhaustive_float_unsigned_pair_gen_var_2()),
        &|config| float_primitive_int_pair_rm(random_float_unsigned_pair_gen_var_2(config)),
        &|config| float_primitive_int_pair_rm(special_random_float_unsigned_pair_gen_var_2(config)),
    )
}

// All `(Float, T)` where the Float is extreme and `T` is small and unsigned.
pub fn float_unsigned_pair_gen_var_3<T: PrimitiveUnsigned>() -> Generator<(Float, T)> {
    Generator::new(
        &exhaustive_float_unsigned_pair_gen_var_3,
        &random_float_unsigned_pair_gen_var_3,
        &special_random_float_unsigned_pair_gen_var_3,
    )
}

// All `(Float, T)` where the `Float` is extreme and the `T` is unsigned, small, and positive.
pub fn float_unsigned_pair_gen_var_4<T: PrimitiveUnsigned>() -> Generator<(Float, T)> {
    Generator::new(
        &exhaustive_float_unsigned_pair_gen_var_4,
        &random_float_unsigned_pair_gen_var_4,
        &special_random_float_unsigned_pair_gen_var_4,
    )
}

// All `(Float, T)` where the Float is extreme and `T` is unsigned.
pub fn float_unsigned_pair_gen_var_5<T: PrimitiveUnsigned>() -> Generator<(Float, T)> {
    Generator::new(
        &exhaustive_float_unsigned_pair_gen_var_5,
        &random_float_unsigned_pair_gen_var_5,
        &special_random_float_unsigned_pair_gen_var_5,
    )
}

// All `(Float, T)` where the `Float` is positive and the `T` is unsigned, small, and positive.
pub fn float_unsigned_pair_gen_var_6<T: PrimitiveUnsigned>() -> Generator<(Float, T)> {
    Generator::new(
        &exhaustive_float_unsigned_pair_gen_var_6,
        &random_float_unsigned_pair_gen_var_6,
        &special_random_float_unsigned_pair_gen_var_6,
    )
}

// All `(Float, T)` where the `Float` is finite and the `T` is unsigned, small, and positive.
pub fn float_unsigned_pair_gen_var_7<T: PrimitiveUnsigned>() -> Generator<(Float, T)> {
    Generator::new(
        &exhaustive_float_unsigned_pair_gen_var_7,
        &random_float_unsigned_pair_gen_var_7,
        &special_random_float_unsigned_pair_gen_var_7,
    )
}

// All `(Float, u8)`s where the `u8` is between 2 and 36, inclusive: a valid base for
// `Float::to_string_base`.
pub fn float_unsigned_pair_gen_var_8() -> Generator<(Float, u8)> {
    Generator::new(
        &exhaustive_float_unsigned_pair_gen_var_8,
        &random_float_unsigned_pair_gen_var_8,
        &special_random_float_unsigned_pair_gen_var_8,
    )
}

// -- (Float, PrimitiveUnsigned, PrimitiveUnsigned) --

pub fn float_unsigned_unsigned_triple_gen<T: PrimitiveUnsigned>() -> Generator<(Float, T, T)> {
    Generator::new(
        &exhaustive_float_unsigned_unsigned_triple_gen,
        &random_float_primitive_int_primitive_int_triple_gen,
        &special_random_float_unsigned_unsigned_triple_gen,
    )
}

// All `(Float, T, U)` where `T` and `U` are unsigned and the `U` is positive and small.
pub fn float_unsigned_unsigned_triple_gen_var_1<T: PrimitiveUnsigned, U: PrimitiveUnsigned>()
-> Generator<(Float, T, U)> {
    Generator::new(
        &exhaustive_float_unsigned_unsigned_triple_gen_var_1,
        &random_float_unsigned_unsigned_triple_gen_var_1,
        &special_random_float_unsigned_unsigned_triple_gen_var_1,
    )
}

pub fn float_unsigned_unsigned_triple_gen_var_1_rm<T: PrimitiveUnsigned>()
-> Generator<((rug::Float, T, u64), (Float, T, u64))> {
    Generator::new(
        &|| float_t_u_triple_rm(exhaustive_float_unsigned_unsigned_triple_gen_var_1()),
        &|config| float_t_u_triple_rm(random_float_unsigned_unsigned_triple_gen_var_1(config)),
        &|config| {
            float_t_u_triple_rm(special_random_float_unsigned_unsigned_triple_gen_var_1(
                config,
            ))
        },
    )
}

// All `(Float, T, U)` where the `Float` is extreme, the `T` and `U` are unsigned, and the `U` is
// positive and small.
pub fn float_unsigned_unsigned_triple_gen_var_2<T: PrimitiveUnsigned, U: PrimitiveUnsigned>()
-> Generator<(Float, T, U)> {
    Generator::new(
        &exhaustive_float_unsigned_unsigned_triple_gen_var_2,
        &random_float_unsigned_unsigned_triple_gen_var_2,
        &special_random_float_unsigned_unsigned_triple_gen_var_2,
    )
}

// -- (Float, PrimitiveUnsigned, PrimitiveUnsigned, RoundingMode) --

// All `(Float, T, u64, RoundingMode)` where `T` is unsigned and the quadruple is a valid input to
// `Float::shl_prec_round`.
pub fn float_unsigned_unsigned_rounding_mode_quadruple_gen_var_1<T: PrimitiveUnsigned>()
-> Generator<(Float, T, u64, RoundingMode)> {
    Generator::new(
        &exhaustive_float_unsigned_unsigned_rounding_mode_quadruple_gen_var_1,
        &random_float_unsigned_unsigned_rounding_mode_quadruple_gen_var_1,
        &special_random_float_unsigned_unsigned_rounding_mode_quadruple_gen_var_1,
    )
}

pub fn float_unsigned_unsigned_rounding_mode_quadruple_gen_var_1_rm<T: PrimitiveUnsigned>()
-> Generator<(
    (rug::Float, T, u64, rug::float::Round),
    (Float, T, u64, RoundingMode),
)> {
    Generator::new(
        &|| {
            float_t_u_rounding_mode_quadruple_rm(
                exhaustive_float_unsigned_unsigned_rounding_mode_quadruple_gen_var_1(),
            )
        },
        &|config| {
            float_t_u_rounding_mode_quadruple_rm(
                random_float_unsigned_unsigned_rounding_mode_quadruple_gen_var_1(config),
            )
        },
        &|config| {
            float_t_u_rounding_mode_quadruple_rm(
                special_random_float_unsigned_unsigned_rounding_mode_quadruple_gen_var_1(config),
            )
        },
    )
}

// All `(Float, T, u64, RoundingMode)` where `T` is unsigned, the `Float` is extreme, and the
// quadruple is a valid input to `Float::shl_prec_round`.
pub fn float_unsigned_unsigned_rounding_mode_quadruple_gen_var_2<T: PrimitiveUnsigned>()
-> Generator<(Float, T, u64, RoundingMode)> {
    Generator::new(
        &exhaustive_float_unsigned_unsigned_rounding_mode_quadruple_gen_var_2,
        &random_float_unsigned_unsigned_rounding_mode_quadruple_gen_var_2,
        &special_random_float_unsigned_unsigned_rounding_mode_quadruple_gen_var_2,
    )
}

// All `(Float, T, u64, RoundingMode)` where `T` is unsigned and the quadruple is a valid input to
// `Float::shr_prec_round`.
pub fn float_unsigned_unsigned_rounding_mode_quadruple_gen_var_3<T: PrimitiveUnsigned>()
-> Generator<(Float, T, u64, RoundingMode)> {
    Generator::new(
        &exhaustive_float_unsigned_unsigned_rounding_mode_quadruple_gen_var_3,
        &random_float_unsigned_unsigned_rounding_mode_quadruple_gen_var_3,
        &special_random_float_unsigned_unsigned_rounding_mode_quadruple_gen_var_3,
    )
}

pub fn float_unsigned_unsigned_rounding_mode_quadruple_gen_var_3_rm<T: PrimitiveUnsigned>()
-> Generator<(
    (rug::Float, T, u64, rug::float::Round),
    (Float, T, u64, RoundingMode),
)> {
    Generator::new(
        &|| {
            float_t_u_rounding_mode_quadruple_rm(
                exhaustive_float_unsigned_unsigned_rounding_mode_quadruple_gen_var_3(),
            )
        },
        &|config| {
            float_t_u_rounding_mode_quadruple_rm(
                random_float_unsigned_unsigned_rounding_mode_quadruple_gen_var_3(config),
            )
        },
        &|config| {
            float_t_u_rounding_mode_quadruple_rm(
                special_random_float_unsigned_unsigned_rounding_mode_quadruple_gen_var_3(config),
            )
        },
    )
}

// All `(Float, T, u64, RoundingMode)` where `T` is unsigned, the `Float` is extreme, and the
// quadruple is a valid input to `Float::shr_prec_round`.
pub fn float_unsigned_unsigned_rounding_mode_quadruple_gen_var_4<T: PrimitiveUnsigned>()
-> Generator<(Float, T, u64, RoundingMode)> {
    Generator::new(
        &exhaustive_float_unsigned_unsigned_rounding_mode_quadruple_gen_var_4,
        &random_float_unsigned_unsigned_rounding_mode_quadruple_gen_var_4,
        &special_random_float_unsigned_unsigned_rounding_mode_quadruple_gen_var_4,
    )
}

// All `(Float, u64, u64, RoundingMode)` that are valid inputs to `Float::log_base_prec_round`, with
// the first `u64` (the base) greater than 1.
pub fn float_unsigned_unsigned_rounding_mode_quadruple_gen_var_5()
-> Generator<(Float, u64, u64, RoundingMode)> {
    Generator::new(
        &exhaustive_float_unsigned_unsigned_rounding_mode_quadruple_gen_var_5,
        &random_float_unsigned_unsigned_rounding_mode_quadruple_gen_var_5,
        &special_random_float_unsigned_unsigned_rounding_mode_quadruple_gen_var_5,
    )
}

// All `(Float, u64, u64, RoundingMode)` that are valid inputs to `Float::log_base_prec_round`, with
// the first `u64` (the base) greater than 1, where the `Float` may have an extreme exponent.
pub fn float_unsigned_unsigned_rounding_mode_quadruple_gen_var_6()
-> Generator<(Float, u64, u64, RoundingMode)> {
    Generator::new(
        &exhaustive_float_unsigned_unsigned_rounding_mode_quadruple_gen_var_6,
        &random_float_unsigned_unsigned_rounding_mode_quadruple_gen_var_6,
        &special_random_float_unsigned_unsigned_rounding_mode_quadruple_gen_var_6,
    )
}

// All `(Float, u64, u64, RoundingMode)` that are valid inputs to
// `Float.log_base_1_plus_x_prec_round`.
pub fn float_unsigned_unsigned_rounding_mode_quadruple_gen_var_7()
-> Generator<(Float, u64, u64, RoundingMode)> {
    Generator::new(
        &exhaustive_float_unsigned_unsigned_rounding_mode_quadruple_gen_var_7,
        &random_float_unsigned_unsigned_rounding_mode_quadruple_gen_var_7,
        &special_random_float_unsigned_unsigned_rounding_mode_quadruple_gen_var_7,
    )
}

// All `(Float, u64, u64, RoundingMode)` that are valid inputs to
// `Float.log_base_1_plus_x_prec_round`, where the `Float` may have an extreme exponent.
pub fn float_unsigned_unsigned_rounding_mode_quadruple_gen_var_8()
-> Generator<(Float, u64, u64, RoundingMode)> {
    Generator::new(
        &exhaustive_float_unsigned_unsigned_rounding_mode_quadruple_gen_var_8,
        &random_float_unsigned_unsigned_rounding_mode_quadruple_gen_var_8,
        &special_random_float_unsigned_unsigned_rounding_mode_quadruple_gen_var_8,
    )
}

// All `(Float, u64, u64, RoundingMode)` that are valid inputs to `Float::pow_u_prec_round`.
pub fn float_unsigned_unsigned_rounding_mode_quadruple_gen_var_9()
-> Generator<(Float, u64, u64, RoundingMode)> {
    Generator::new(
        &exhaustive_float_unsigned_unsigned_rounding_mode_quadruple_gen_var_9,
        &random_float_unsigned_unsigned_rounding_mode_quadruple_gen_var_9,
        &special_random_float_unsigned_unsigned_rounding_mode_quadruple_gen_var_9,
    )
}

// As `..._var_9`, but the `Float` may have an extreme exponent.
pub fn float_unsigned_unsigned_rounding_mode_quadruple_gen_var_10()
-> Generator<(Float, u64, u64, RoundingMode)> {
    Generator::new(
        &exhaustive_float_unsigned_unsigned_rounding_mode_quadruple_gen_var_10,
        &random_float_unsigned_unsigned_rounding_mode_quadruple_gen_var_10,
        &special_random_float_unsigned_unsigned_rounding_mode_quadruple_gen_var_10,
    )
}

// -- (Float, PrimitiveUnsigned, RoundingMode) --

// All `(Float, u64, RoundingMode)` that are valid inputs to `Float.set_prec_round`.
pub fn float_unsigned_rounding_mode_triple_gen_var_1() -> Generator<(Float, u64, RoundingMode)> {
    Generator::new(
        &exhaustive_float_unsigned_rounding_mode_triple_gen_var_1,
        &random_float_unsigned_rounding_mode_triple_gen_var_1,
        &special_random_float_unsigned_rounding_mode_triple_gen_var_1,
    )
}

pub fn float_unsigned_rounding_mode_triple_gen_var_1_rm() -> Generator<(
    (rug::Float, u64, rug::float::Round),
    (Float, u64, RoundingMode),
)> {
    Generator::new(
        &|| {
            float_t_rounding_mode_triple_rm(
                exhaustive_float_unsigned_rounding_mode_triple_gen_var_1(),
            )
        },
        &|config| {
            float_t_rounding_mode_triple_rm(random_float_unsigned_rounding_mode_triple_gen_var_1(
                config,
            ))
        },
        &|config| {
            float_t_rounding_mode_triple_rm(
                special_random_float_unsigned_rounding_mode_triple_gen_var_1(config),
            )
        },
    )
}

// All `(Float, u64, RoundingMode)` that are valid inputs to `Float.square_prec_round`.
pub fn float_unsigned_rounding_mode_triple_gen_var_2() -> Generator<(Float, u64, RoundingMode)> {
    Generator::new(
        &exhaustive_float_unsigned_rounding_mode_triple_gen_var_2,
        &random_float_unsigned_rounding_mode_triple_gen_var_2,
        &special_random_float_unsigned_rounding_mode_triple_gen_var_2,
    )
}

pub fn float_unsigned_rounding_mode_triple_gen_var_2_rm() -> Generator<(
    (rug::Float, u64, rug::float::Round),
    (Float, u64, RoundingMode),
)> {
    Generator::new(
        &|| {
            float_t_rounding_mode_triple_rm(
                exhaustive_float_unsigned_rounding_mode_triple_gen_var_2(),
            )
        },
        &|config| {
            float_t_rounding_mode_triple_rm(random_float_unsigned_rounding_mode_triple_gen_var_2(
                config,
            ))
        },
        &|config| {
            float_t_rounding_mode_triple_rm(
                special_random_float_unsigned_rounding_mode_triple_gen_var_2(config),
            )
        },
    )
}

// All `(Float, u64, RoundingMode)` that are valid inputs to `Float.reciprocal_prec_round`.
pub fn float_unsigned_rounding_mode_triple_gen_var_3() -> Generator<(Float, u64, RoundingMode)> {
    Generator::new(
        &exhaustive_float_unsigned_rounding_mode_triple_gen_var_3,
        &random_float_unsigned_rounding_mode_triple_gen_var_3,
        &special_random_float_unsigned_rounding_mode_triple_gen_var_3,
    )
}

pub fn float_unsigned_rounding_mode_triple_gen_var_3_rm() -> Generator<(
    (rug::Float, u64, rug::float::Round),
    (Float, u64, RoundingMode),
)> {
    Generator::new(
        &|| {
            float_t_rounding_mode_triple_rm(
                exhaustive_float_unsigned_rounding_mode_triple_gen_var_3(),
            )
        },
        &|config| {
            float_t_rounding_mode_triple_rm(random_float_unsigned_rounding_mode_triple_gen_var_3(
                config,
            ))
        },
        &|config| {
            float_t_rounding_mode_triple_rm(
                special_random_float_unsigned_rounding_mode_triple_gen_var_3(config),
            )
        },
    )
}

// All `(Float, u64, RoundingMode)` that are valid inputs to `Float.set_prec_round`, and the
// `Float`s are extreme.
pub fn float_unsigned_rounding_mode_triple_gen_var_4() -> Generator<(Float, u64, RoundingMode)> {
    Generator::new(
        &exhaustive_float_unsigned_rounding_mode_triple_gen_var_4,
        &random_float_unsigned_rounding_mode_triple_gen_var_4,
        &special_random_float_unsigned_rounding_mode_triple_gen_var_4,
    )
}

// All `(Float, T, RoundingMode)` where `T` is unsigned and the triple is a valid input to
// `Float::shl_round`.
pub fn float_unsigned_rounding_mode_triple_gen_var_5<T: PrimitiveUnsigned>()
-> Generator<(Float, T, RoundingMode)> {
    Generator::new(
        &exhaustive_float_unsigned_rounding_mode_triple_gen_var_5,
        &random_float_unsigned_rounding_mode_triple_gen_var_5,
        &special_random_float_unsigned_rounding_mode_triple_gen_var_5,
    )
}

// All `(Float, T, RoundingMode)` where `T` is unsigned, the `Float` is extreme, and the triple is a
// valid input to `Float::shl_round`.
pub fn float_unsigned_rounding_mode_triple_gen_var_6<T: PrimitiveUnsigned>()
-> Generator<(Float, T, RoundingMode)> {
    Generator::new(
        &exhaustive_float_unsigned_rounding_mode_triple_gen_var_6,
        &random_float_unsigned_rounding_mode_triple_gen_var_6,
        &special_random_float_unsigned_rounding_mode_triple_gen_var_6,
    )
}

// All `(Float, T, RoundingMode)` where `T` is unsigned, the triple is a valid input to
// `Float::shl_round`, and the `RoundingMode` is not `Exact`.
pub fn float_unsigned_rounding_mode_triple_gen_var_7<T: PrimitiveUnsigned>()
-> Generator<(Float, T, RoundingMode)> {
    Generator::new(
        &exhaustive_float_unsigned_rounding_mode_triple_gen_var_7,
        &random_float_unsigned_rounding_mode_triple_gen_var_7,
        &special_random_float_unsigned_rounding_mode_triple_gen_var_7,
    )
}

pub fn float_unsigned_rounding_mode_triple_gen_var_7_rm() -> Generator<(
    (rug::Float, u32, rug::float::Round),
    (Float, u32, RoundingMode),
)> {
    Generator::new(
        &|| {
            float_t_rounding_mode_triple_rm(
                exhaustive_float_unsigned_rounding_mode_triple_gen_var_7(),
            )
        },
        &|config| {
            float_t_rounding_mode_triple_rm(random_float_unsigned_rounding_mode_triple_gen_var_7(
                config,
            ))
        },
        &|config| {
            float_t_rounding_mode_triple_rm(
                special_random_float_unsigned_rounding_mode_triple_gen_var_7(config),
            )
        },
    )
}

// All `(Float, T, RoundingMode)` where `T` is unsigned and the triple is a valid input to
// `Float::shr_round`.
pub fn float_unsigned_rounding_mode_triple_gen_var_8<T: PrimitiveUnsigned>()
-> Generator<(Float, T, RoundingMode)> {
    Generator::new(
        &exhaustive_float_unsigned_rounding_mode_triple_gen_var_8,
        &random_float_unsigned_rounding_mode_triple_gen_var_8,
        &special_random_float_unsigned_rounding_mode_triple_gen_var_8,
    )
}

// All `(Float, T, RoundingMode)` where `T` is unsigned, the `Float` is extreme, and the triple is a
// valid input to `Float::shr_round`.
pub fn float_unsigned_rounding_mode_triple_gen_var_9<T: PrimitiveUnsigned>()
-> Generator<(Float, T, RoundingMode)> {
    Generator::new(
        &exhaustive_float_unsigned_rounding_mode_triple_gen_var_9,
        &random_float_unsigned_rounding_mode_triple_gen_var_9,
        &special_random_float_unsigned_rounding_mode_triple_gen_var_9,
    )
}

// All `(Float, T, RoundingMode)` where `T` is unsigned, the triple is a valid input to
// `Float::shr_round`, and the `RoundingMode` is not `Exact`.
pub fn float_unsigned_rounding_mode_triple_gen_var_10<T: PrimitiveUnsigned>()
-> Generator<(Float, T, RoundingMode)> {
    Generator::new(
        &exhaustive_float_unsigned_rounding_mode_triple_gen_var_10,
        &random_float_unsigned_rounding_mode_triple_gen_var_10,
        &special_random_float_unsigned_rounding_mode_triple_gen_var_10,
    )
}

pub fn float_unsigned_rounding_mode_triple_gen_var_10_rm() -> Generator<(
    (rug::Float, u32, rug::float::Round),
    (Float, u32, RoundingMode),
)> {
    Generator::new(
        &|| {
            float_t_rounding_mode_triple_rm(
                exhaustive_float_unsigned_rounding_mode_triple_gen_var_10(),
            )
        },
        &|config| {
            float_t_rounding_mode_triple_rm(random_float_unsigned_rounding_mode_triple_gen_var_10(
                config,
            ))
        },
        &|config| {
            float_t_rounding_mode_triple_rm(
                special_random_float_unsigned_rounding_mode_triple_gen_var_10(config),
            )
        },
    )
}

// All `(Float, u64, RoundingMode)` that are valid inputs to `Float.square_prec_round`, where the
// `Float` is extreme.
pub fn float_unsigned_rounding_mode_triple_gen_var_11() -> Generator<(Float, u64, RoundingMode)> {
    Generator::new(
        &exhaustive_float_unsigned_rounding_mode_triple_gen_var_11,
        &random_float_unsigned_rounding_mode_triple_gen_var_11,
        &special_random_float_unsigned_rounding_mode_triple_gen_var_11,
    )
}

// All `(Float, u64, RoundingMode)` that are valid inputs to `Float.reciprocal_prec_round`, where
// the `Float` is extreme.
pub fn float_unsigned_rounding_mode_triple_gen_var_12() -> Generator<(Float, u64, RoundingMode)> {
    Generator::new(
        &exhaustive_float_unsigned_rounding_mode_triple_gen_var_12,
        &random_float_unsigned_rounding_mode_triple_gen_var_12,
        &special_random_float_unsigned_rounding_mode_triple_gen_var_12,
    )
}

// All `(Float, u64, RoundingMode)` that are valid inputs to `Float.sqrt_prec_round`.
pub fn float_unsigned_rounding_mode_triple_gen_var_13() -> Generator<(Float, u64, RoundingMode)> {
    Generator::new(
        &exhaustive_float_unsigned_rounding_mode_triple_gen_var_13,
        &random_float_unsigned_rounding_mode_triple_gen_var_13,
        &special_random_float_unsigned_rounding_mode_triple_gen_var_13,
    )
}

pub fn float_unsigned_rounding_mode_triple_gen_var_13_rm() -> Generator<(
    (rug::Float, u64, rug::float::Round),
    (Float, u64, RoundingMode),
)> {
    Generator::new(
        &|| {
            float_t_rounding_mode_triple_rm(
                exhaustive_float_unsigned_rounding_mode_triple_gen_var_13(),
            )
        },
        &|config| {
            float_t_rounding_mode_triple_rm(random_float_unsigned_rounding_mode_triple_gen_var_13(
                config,
            ))
        },
        &|config| {
            float_t_rounding_mode_triple_rm(
                special_random_float_unsigned_rounding_mode_triple_gen_var_13(config),
            )
        },
    )
}

// All `(Float, u64, RoundingMode)` that are valid inputs to `Float.sqrt_prec_round`, where the
// `Float` is extreme.
pub fn float_unsigned_rounding_mode_triple_gen_var_14() -> Generator<(Float, u64, RoundingMode)> {
    Generator::new(
        &exhaustive_float_unsigned_rounding_mode_triple_gen_var_14,
        &random_float_unsigned_rounding_mode_triple_gen_var_14,
        &special_random_float_unsigned_rounding_mode_triple_gen_var_14,
    )
}

// All `(Float, u64, RoundingMode)` that are valid inputs to `Float.reciprocal_sqrt_prec_round`.
pub fn float_unsigned_rounding_mode_triple_gen_var_15() -> Generator<(Float, u64, RoundingMode)> {
    Generator::new(
        &exhaustive_float_unsigned_rounding_mode_triple_gen_var_15,
        &random_float_unsigned_rounding_mode_triple_gen_var_15,
        &special_random_float_unsigned_rounding_mode_triple_gen_var_15,
    )
}

pub fn float_unsigned_rounding_mode_triple_gen_var_15_rm() -> Generator<(
    (rug::Float, u64, rug::float::Round),
    (Float, u64, RoundingMode),
)> {
    Generator::new(
        &|| {
            float_t_rounding_mode_triple_rm(
                exhaustive_float_unsigned_rounding_mode_triple_gen_var_15(),
            )
        },
        &|config| {
            float_t_rounding_mode_triple_rm(random_float_unsigned_rounding_mode_triple_gen_var_15(
                config,
            ))
        },
        &|config| {
            float_t_rounding_mode_triple_rm(
                special_random_float_unsigned_rounding_mode_triple_gen_var_15(config),
            )
        },
    )
}

// All `(Float, u64, RoundingMode)` that are valid inputs to `Float.reciprocal_sqrt_prec_round`,
// where the `Float` is extreme.
pub fn float_unsigned_rounding_mode_triple_gen_var_16() -> Generator<(Float, u64, RoundingMode)> {
    Generator::new(
        &exhaustive_float_unsigned_rounding_mode_triple_gen_var_16,
        &random_float_unsigned_rounding_mode_triple_gen_var_16,
        &special_random_float_unsigned_rounding_mode_triple_gen_var_16,
    )
}

// All `(Float, u64, RoundingMode)` where the `u64` is positive and the `Float` is positive.
pub fn float_unsigned_rounding_mode_triple_gen_var_17() -> Generator<(Float, u64, RoundingMode)> {
    Generator::new(
        &exhaustive_float_unsigned_rounding_mode_triple_gen_var_17,
        &random_float_unsigned_rounding_mode_triple_gen_var_17,
        &special_random_float_unsigned_rounding_mode_triple_gen_var_17,
    )
}

// All `(Float, u64, RoundingMode)` where the `u64` is positive and the `Float` is finite.
pub fn float_unsigned_rounding_mode_triple_gen_var_18() -> Generator<(Float, u64, RoundingMode)> {
    Generator::new(
        &exhaustive_float_unsigned_rounding_mode_triple_gen_var_18,
        &random_float_unsigned_rounding_mode_triple_gen_var_18,
        &special_random_float_unsigned_rounding_mode_triple_gen_var_18,
    )
}

// All `(Float, u64, RoundingMode)` that are valid inputs to `Float.ln_prec_round`.
pub fn float_unsigned_rounding_mode_triple_gen_var_19() -> Generator<(Float, u64, RoundingMode)> {
    Generator::new(
        &exhaustive_float_unsigned_rounding_mode_triple_gen_var_19,
        &random_float_unsigned_rounding_mode_triple_gen_var_19,
        &special_random_float_unsigned_rounding_mode_triple_gen_var_19,
    )
}

pub fn float_unsigned_rounding_mode_triple_gen_var_19_rm() -> Generator<(
    (rug::Float, u64, rug::float::Round),
    (Float, u64, RoundingMode),
)> {
    Generator::new(
        &|| {
            float_t_rounding_mode_triple_rm(
                exhaustive_float_unsigned_rounding_mode_triple_gen_var_19(),
            )
        },
        &|config| {
            float_t_rounding_mode_triple_rm(random_float_unsigned_rounding_mode_triple_gen_var_19(
                config,
            ))
        },
        &|config| {
            float_t_rounding_mode_triple_rm(
                special_random_float_unsigned_rounding_mode_triple_gen_var_19(config),
            )
        },
    )
}

// All `(Float, u64, RoundingMode)` that are valid inputs to `Float.ln_prec_round`, where the
// `Float` is extreme.
pub fn float_unsigned_rounding_mode_triple_gen_var_20() -> Generator<(Float, u64, RoundingMode)> {
    Generator::new(
        &exhaustive_float_unsigned_rounding_mode_triple_gen_var_20,
        &random_float_unsigned_rounding_mode_triple_gen_var_20,
        &special_random_float_unsigned_rounding_mode_triple_gen_var_20,
    )
}

// All `(Float, u64, RoundingMode)` that are valid inputs to `Float.ln_1_plus_x_prec_round`.
pub fn float_unsigned_rounding_mode_triple_gen_var_21() -> Generator<(Float, u64, RoundingMode)> {
    Generator::new(
        &exhaustive_float_unsigned_rounding_mode_triple_gen_var_21,
        &random_float_unsigned_rounding_mode_triple_gen_var_21,
        &special_random_float_unsigned_rounding_mode_triple_gen_var_21,
    )
}

// All `(Float, u64, RoundingMode)` that are valid inputs to `Float.ln_1_plus_x_prec_round`, where
// the `Float` may have an extreme exponent.
pub fn float_unsigned_rounding_mode_triple_gen_var_22() -> Generator<(Float, u64, RoundingMode)> {
    Generator::new(
        &exhaustive_float_unsigned_rounding_mode_triple_gen_var_22,
        &random_float_unsigned_rounding_mode_triple_gen_var_22,
        &special_random_float_unsigned_rounding_mode_triple_gen_var_22,
    )
}

pub fn float_unsigned_rounding_mode_triple_gen_var_21_rm() -> Generator<(
    (rug::Float, u64, rug::float::Round),
    (Float, u64, RoundingMode),
)> {
    Generator::new(
        &|| {
            float_t_rounding_mode_triple_rm(
                exhaustive_float_unsigned_rounding_mode_triple_gen_var_21(),
            )
        },
        &|config| {
            float_t_rounding_mode_triple_rm(random_float_unsigned_rounding_mode_triple_gen_var_21(
                config,
            ))
        },
        &|config| {
            float_t_rounding_mode_triple_rm(
                special_random_float_unsigned_rounding_mode_triple_gen_var_21(config),
            )
        },
    )
}

// All `(Float, u64, RoundingMode)` that are valid inputs to `Float.log_base_2_prec_round`.
pub fn float_unsigned_rounding_mode_triple_gen_var_23() -> Generator<(Float, u64, RoundingMode)> {
    Generator::new(
        &exhaustive_float_unsigned_rounding_mode_triple_gen_var_23,
        &random_float_unsigned_rounding_mode_triple_gen_var_23,
        &special_random_float_unsigned_rounding_mode_triple_gen_var_23,
    )
}

// All `(Float, u64, RoundingMode)` that are valid inputs to `Float.log_base_2_prec_round`, where
// the `Float` may have an extreme exponent.
pub fn float_unsigned_rounding_mode_triple_gen_var_24() -> Generator<(Float, u64, RoundingMode)> {
    Generator::new(
        &exhaustive_float_unsigned_rounding_mode_triple_gen_var_24,
        &random_float_unsigned_rounding_mode_triple_gen_var_24,
        &special_random_float_unsigned_rounding_mode_triple_gen_var_24,
    )
}

pub fn float_unsigned_rounding_mode_triple_gen_var_23_rm() -> Generator<(
    (rug::Float, u64, rug::float::Round),
    (Float, u64, RoundingMode),
)> {
    Generator::new(
        &|| {
            float_t_rounding_mode_triple_rm(
                exhaustive_float_unsigned_rounding_mode_triple_gen_var_23(),
            )
        },
        &|config| {
            float_t_rounding_mode_triple_rm(random_float_unsigned_rounding_mode_triple_gen_var_23(
                config,
            ))
        },
        &|config| {
            float_t_rounding_mode_triple_rm(
                special_random_float_unsigned_rounding_mode_triple_gen_var_23(config),
            )
        },
    )
}

// All `(Float, u64, RoundingMode)` that are valid inputs to `Float.log_base_10_prec_round`.
pub fn float_unsigned_rounding_mode_triple_gen_var_29() -> Generator<(Float, u64, RoundingMode)> {
    Generator::new(
        &exhaustive_float_unsigned_rounding_mode_triple_gen_var_29,
        &random_float_unsigned_rounding_mode_triple_gen_var_29,
        &special_random_float_unsigned_rounding_mode_triple_gen_var_29,
    )
}

// All `(Float, u64, RoundingMode)` that are valid inputs to `Float.log_base_10_prec_round`, where
// the `Float` may have an extreme exponent.
pub fn float_unsigned_rounding_mode_triple_gen_var_30() -> Generator<(Float, u64, RoundingMode)> {
    Generator::new(
        &exhaustive_float_unsigned_rounding_mode_triple_gen_var_30,
        &random_float_unsigned_rounding_mode_triple_gen_var_30,
        &special_random_float_unsigned_rounding_mode_triple_gen_var_30,
    )
}

pub fn float_unsigned_rounding_mode_triple_gen_var_29_rm() -> Generator<(
    (rug::Float, u64, rug::float::Round),
    (Float, u64, RoundingMode),
)> {
    Generator::new(
        &|| {
            float_t_rounding_mode_triple_rm(
                exhaustive_float_unsigned_rounding_mode_triple_gen_var_29(),
            )
        },
        &|config| {
            float_t_rounding_mode_triple_rm(random_float_unsigned_rounding_mode_triple_gen_var_29(
                config,
            ))
        },
        &|config| {
            float_t_rounding_mode_triple_rm(
                special_random_float_unsigned_rounding_mode_triple_gen_var_29(config),
            )
        },
    )
}

// All `(Float, u64, RoundingMode)` that are valid inputs to `Float.log_base_10_prec_round`,
// excluding those with `Exact`.
pub fn float_unsigned_rounding_mode_triple_gen_var_31() -> Generator<(Float, u64, RoundingMode)> {
    Generator::new(
        &exhaustive_float_unsigned_rounding_mode_triple_gen_var_31,
        &random_float_unsigned_rounding_mode_triple_gen_var_31,
        &special_random_float_unsigned_rounding_mode_triple_gen_var_31,
    )
}

pub fn float_unsigned_rounding_mode_triple_gen_var_31_rm() -> Generator<(
    (rug::Float, u64, rug::float::Round),
    (Float, u64, RoundingMode),
)> {
    Generator::new(
        &|| {
            float_t_rounding_mode_triple_rm(
                exhaustive_float_unsigned_rounding_mode_triple_gen_var_31(),
            )
        },
        &|config| {
            float_t_rounding_mode_triple_rm(random_float_unsigned_rounding_mode_triple_gen_var_31(
                config,
            ))
        },
        &|config| {
            float_t_rounding_mode_triple_rm(
                special_random_float_unsigned_rounding_mode_triple_gen_var_31(config),
            )
        },
    )
}

// All `(Float, u64, RoundingMode)` that are valid inputs to `Float.log_base_2_1_plus_x_prec_round`.
pub fn float_unsigned_rounding_mode_triple_gen_var_25() -> Generator<(Float, u64, RoundingMode)> {
    Generator::new(
        &exhaustive_float_unsigned_rounding_mode_triple_gen_var_25,
        &random_float_unsigned_rounding_mode_triple_gen_var_25,
        &special_random_float_unsigned_rounding_mode_triple_gen_var_25,
    )
}

// All `(Float, u64, RoundingMode)` that are valid inputs to `Float.log_base_2_1_plus_x_prec_round`,
// where the `Float` may have an extreme exponent.
pub fn float_unsigned_rounding_mode_triple_gen_var_26() -> Generator<(Float, u64, RoundingMode)> {
    Generator::new(
        &exhaustive_float_unsigned_rounding_mode_triple_gen_var_26,
        &random_float_unsigned_rounding_mode_triple_gen_var_26,
        &special_random_float_unsigned_rounding_mode_triple_gen_var_26,
    )
}

// All `(Float, u64, RoundingMode)` that are valid inputs to `Float::log_base_round`, with the `u64`
// (the base) greater than 1.
pub fn float_unsigned_rounding_mode_triple_gen_var_27() -> Generator<(Float, u64, RoundingMode)> {
    Generator::new(
        &exhaustive_float_unsigned_rounding_mode_triple_gen_var_27,
        &random_float_unsigned_rounding_mode_triple_gen_var_27,
        &special_random_float_unsigned_rounding_mode_triple_gen_var_27,
    )
}

// All `(Float, u64, RoundingMode)` that are valid inputs to `Float::log_base_round`, with the `u64`
// (the base) greater than 1, where the `Float` may have an extreme exponent.
pub fn float_unsigned_rounding_mode_triple_gen_var_28() -> Generator<(Float, u64, RoundingMode)> {
    Generator::new(
        &exhaustive_float_unsigned_rounding_mode_triple_gen_var_28,
        &random_float_unsigned_rounding_mode_triple_gen_var_28,
        &special_random_float_unsigned_rounding_mode_triple_gen_var_28,
    )
}

// All `(Float, u64, RoundingMode)` that are valid inputs to `Float.log_base_1_plus_x_round`.
pub fn float_unsigned_rounding_mode_triple_gen_var_32() -> Generator<(Float, u64, RoundingMode)> {
    Generator::new(
        &exhaustive_float_unsigned_rounding_mode_triple_gen_var_32,
        &random_float_unsigned_rounding_mode_triple_gen_var_32,
        &special_random_float_unsigned_rounding_mode_triple_gen_var_32,
    )
}

// All `(Float, u64, RoundingMode)` that are valid inputs to `Float.log_base_1_plus_x_round`, where
// the `Float` may have an extreme exponent.
pub fn float_unsigned_rounding_mode_triple_gen_var_33() -> Generator<(Float, u64, RoundingMode)> {
    Generator::new(
        &exhaustive_float_unsigned_rounding_mode_triple_gen_var_33,
        &random_float_unsigned_rounding_mode_triple_gen_var_33,
        &special_random_float_unsigned_rounding_mode_triple_gen_var_33,
    )
}

pub fn float_unsigned_rounding_mode_triple_gen_var_34() -> Generator<(Float, u64, RoundingMode)> {
    Generator::new(
        &exhaustive_float_unsigned_rounding_mode_triple_gen_var_34,
        &random_float_unsigned_rounding_mode_triple_gen_var_34,
        &special_random_float_unsigned_rounding_mode_triple_gen_var_34,
    )
}

pub fn float_unsigned_rounding_mode_triple_gen_var_35() -> Generator<(Float, u64, RoundingMode)> {
    Generator::new(
        &exhaustive_float_unsigned_rounding_mode_triple_gen_var_35,
        &random_float_unsigned_rounding_mode_triple_gen_var_35,
        &special_random_float_unsigned_rounding_mode_triple_gen_var_35,
    )
}

pub fn float_unsigned_rounding_mode_triple_gen_var_25_rm() -> Generator<(
    (rug::Float, u64, rug::float::Round),
    (Float, u64, RoundingMode),
)> {
    Generator::new(
        &|| {
            float_t_rounding_mode_triple_rm(
                exhaustive_float_unsigned_rounding_mode_triple_gen_var_25(),
            )
        },
        &|config| {
            float_t_rounding_mode_triple_rm(random_float_unsigned_rounding_mode_triple_gen_var_25(
                config,
            ))
        },
        &|config| {
            float_t_rounding_mode_triple_rm(
                special_random_float_unsigned_rounding_mode_triple_gen_var_25(config),
            )
        },
    )
}

// All `(Float, u64, u64, RoundingMode)` (exponent, base, prec, rm) valid for
// `Float::unsigned_pow_prec_round`.
pub fn float_unsigned_unsigned_rounding_mode_quadruple_gen_var_11()
-> Generator<(Float, u64, u64, RoundingMode)> {
    Generator::new(
        &exhaustive_float_unsigned_unsigned_rounding_mode_quadruple_gen_var_11,
        &random_float_unsigned_unsigned_rounding_mode_quadruple_gen_var_11,
        &special_random_float_unsigned_unsigned_rounding_mode_quadruple_gen_var_11,
    )
}

// As `..._var_11`, but the `Float` may have an extreme exponent.
pub fn float_unsigned_unsigned_rounding_mode_quadruple_gen_var_12()
-> Generator<(Float, u64, u64, RoundingMode)> {
    Generator::new(
        &exhaustive_float_unsigned_unsigned_rounding_mode_quadruple_gen_var_12,
        &random_float_unsigned_unsigned_rounding_mode_quadruple_gen_var_12,
        &special_random_float_unsigned_unsigned_rounding_mode_quadruple_gen_var_12,
    )
}

// All `(Float, u64, u64, RoundingMode)` (exponent, base, prec, rm) valid for
// `Float::unsigned_pow_x_minus_1_prec_round`.
pub fn float_unsigned_unsigned_rounding_mode_quadruple_gen_var_34()
-> Generator<(Float, u64, u64, RoundingMode)> {
    Generator::new(
        &exhaustive_float_unsigned_unsigned_rounding_mode_quadruple_gen_var_34,
        &random_float_unsigned_unsigned_rounding_mode_quadruple_gen_var_34,
        &special_random_float_unsigned_unsigned_rounding_mode_quadruple_gen_var_34,
    )
}

// As `..._var_34`, but the `Float` may have an extreme exponent.
pub fn float_unsigned_unsigned_rounding_mode_quadruple_gen_var_35()
-> Generator<(Float, u64, u64, RoundingMode)> {
    Generator::new(
        &exhaustive_float_unsigned_unsigned_rounding_mode_quadruple_gen_var_35,
        &random_float_unsigned_unsigned_rounding_mode_quadruple_gen_var_35,
        &special_random_float_unsigned_unsigned_rounding_mode_quadruple_gen_var_35,
    )
}

// -- (PrimitiveUnsigned, PrimitiveUnsigned, PrimitiveUnsigned, RoundingMode) --

// All `(u64, u64, u64, RoundingMode)` that are valid inputs to
// `Float::unsigned_pow_unsigned_prec_round`.
pub fn unsigned_unsigned_unsigned_rounding_mode_quadruple_gen_var_1()
-> Generator<(u64, u64, u64, RoundingMode)> {
    Generator::new(
        &exhaustive_unsigned_unsigned_unsigned_rounding_mode_quadruple_gen_var_1,
        &random_unsigned_unsigned_unsigned_rounding_mode_quadruple_gen_var_1,
        &special_random_unsigned_unsigned_unsigned_rounding_mode_quadruple_gen_var_1,
    )
}

// -- (Float, Rational) --

pub fn float_rational_pair_gen() -> Generator<(Float, Rational)> {
    Generator::new(
        &exhaustive_float_rational_pair_gen,
        &random_float_rational_pair_gen,
        &special_random_float_rational_pair_gen,
    )
}

pub fn float_rational_pair_gen_rm() -> Generator<((rug::Float, rug::Rational), (Float, Rational))> {
    Generator::new(
        &|| float_rational_pair_rm(exhaustive_float_rational_pair_gen()),
        &|config| float_rational_pair_rm(random_float_rational_pair_gen(config)),
        &|config| float_rational_pair_rm(special_random_float_rational_pair_gen(config)),
    )
}

// All pairs of finite Floats and Rationals.
pub fn float_rational_pair_gen_var_1() -> Generator<(Float, Rational)> {
    Generator::new(
        &exhaustive_float_rational_pair_gen_var_1,
        &random_float_rational_pair_gen_var_1,
        &special_random_float_rational_pair_gen_var_1,
    )
}

// All pairs of Floats and Rationals where the Float is extreme.
pub fn float_rational_pair_gen_var_2() -> Generator<(Float, Rational)> {
    Generator::new(
        &exhaustive_float_rational_pair_gen_var_2,
        &random_float_rational_pair_gen_var_2,
        &special_random_float_rational_pair_gen_var_2,
    )
}

// -- (Float, Rational, PrimitiveUnsigned) --

// All `(Float, Rational, T)` where `T` is unsigned, small, and positive.
pub fn float_rational_unsigned_triple_gen_var_1<T: PrimitiveUnsigned>()
-> Generator<(Float, Rational, T)> {
    Generator::new(
        &exhaustive_float_rational_unsigned_triple_gen_var_1,
        &random_float_rational_unsigned_triple_gen_var_1,
        &special_random_float_rational_unsigned_triple_gen_var_1,
    )
}

pub fn float_rational_unsigned_triple_gen_var_1_rm<T: PrimitiveUnsigned>()
-> Generator<((rug::Float, rug::Rational, T), (Float, Rational, T))> {
    Generator::new(
        &|| {
            let ef = exhaustive_float_rational_unsigned_triple_gen_var_1();
            float_rational_anything_triple_rm(ef)
        },
        &|config| {
            float_rational_anything_triple_rm(random_float_rational_unsigned_triple_gen_var_1(
                config,
            ))
        },
        &|config| {
            float_rational_anything_triple_rm(
                special_random_float_rational_unsigned_triple_gen_var_1(config),
            )
        },
    )
}

// All `(Float, Rational, T)` where the `Float` is extreme and the `T` is unsigned, small, and
// positive.
pub fn float_rational_unsigned_triple_gen_var_2<T: PrimitiveUnsigned>()
-> Generator<(Float, Rational, T)> {
    Generator::new(
        &exhaustive_float_rational_unsigned_triple_gen_var_2,
        &random_float_rational_unsigned_triple_gen_var_2,
        &special_random_float_rational_unsigned_triple_gen_var_2,
    )
}

// -- (Float, Rational, PrimitiveUnsigned, RoundingMode) --

// All `(Float, Rational, u64, RoundingMode)` that are valid inputs to
// `Float::add_rational_prec_round`.
pub fn float_rational_unsigned_rounding_mode_quadruple_gen_var_1()
-> Generator<(Float, Rational, u64, RoundingMode)> {
    Generator::new(
        &exhaustive_float_rational_unsigned_rounding_mode_quadruple_gen_var_1,
        &random_float_rational_unsigned_rounding_mode_quadruple_gen_var_1,
        &special_random_float_rational_unsigned_rounding_mode_quadruple_gen_var_1,
    )
}

pub fn float_rational_unsigned_rounding_mode_quadruple_gen_var_1_rm() -> Generator<(
    (rug::Float, rug::Rational, u64, rug::float::Round),
    (Float, Rational, u64, RoundingMode),
)> {
    Generator::new(
        &|| {
            float_rational_anything_rounding_mode_quadruple_rm(
                exhaustive_float_rational_unsigned_rounding_mode_quadruple_gen_var_1(),
            )
        },
        &|config| {
            float_rational_anything_rounding_mode_quadruple_rm(
                random_float_rational_unsigned_rounding_mode_quadruple_gen_var_1(config),
            )
        },
        &|config| {
            float_rational_anything_rounding_mode_quadruple_rm(
                special_random_float_rational_unsigned_rounding_mode_quadruple_gen_var_1(config),
            )
        },
    )
}

// All `(Float, Rational, u64, RoundingMode)` that are valid inputs to
// `Float::sub_rational_prec_round`.
pub fn float_rational_unsigned_rounding_mode_quadruple_gen_var_2()
-> Generator<(Float, Rational, u64, RoundingMode)> {
    Generator::new(
        &exhaustive_float_rational_unsigned_rounding_mode_quadruple_gen_var_2,
        &random_float_rational_unsigned_rounding_mode_quadruple_gen_var_2,
        &special_random_float_rational_unsigned_rounding_mode_quadruple_gen_var_2,
    )
}

pub fn float_rational_unsigned_rounding_mode_quadruple_gen_var_2_rm() -> Generator<(
    (rug::Float, rug::Rational, u64, rug::float::Round),
    (Float, Rational, u64, RoundingMode),
)> {
    Generator::new(
        &|| {
            float_rational_anything_rounding_mode_quadruple_rm(
                exhaustive_float_rational_unsigned_rounding_mode_quadruple_gen_var_2(),
            )
        },
        &|config| {
            float_rational_anything_rounding_mode_quadruple_rm(
                random_float_rational_unsigned_rounding_mode_quadruple_gen_var_2(config),
            )
        },
        &|config| {
            float_rational_anything_rounding_mode_quadruple_rm(
                special_random_float_rational_unsigned_rounding_mode_quadruple_gen_var_2(config),
            )
        },
    )
}

// All `(Float, Rational, u64, RoundingMode)` that are valid inputs to
// `Float::mul_rational_prec_round`.
pub fn float_rational_unsigned_rounding_mode_quadruple_gen_var_3()
-> Generator<(Float, Rational, u64, RoundingMode)> {
    Generator::new(
        &exhaustive_float_rational_unsigned_rounding_mode_quadruple_gen_var_3,
        &random_float_rational_unsigned_rounding_mode_quadruple_gen_var_3,
        &special_random_float_rational_unsigned_rounding_mode_quadruple_gen_var_3,
    )
}

pub fn float_rational_unsigned_rounding_mode_quadruple_gen_var_3_rm() -> Generator<(
    (rug::Float, rug::Rational, u64, rug::float::Round),
    (Float, Rational, u64, RoundingMode),
)> {
    Generator::new(
        &|| {
            float_rational_anything_rounding_mode_quadruple_rm(
                exhaustive_float_rational_unsigned_rounding_mode_quadruple_gen_var_3(),
            )
        },
        &|config| {
            float_rational_anything_rounding_mode_quadruple_rm(
                random_float_rational_unsigned_rounding_mode_quadruple_gen_var_3(config),
            )
        },
        &|config| {
            float_rational_anything_rounding_mode_quadruple_rm(
                special_random_float_rational_unsigned_rounding_mode_quadruple_gen_var_3(config),
            )
        },
    )
}

// All `(Float, Rational, u64, RoundingMode)` that are valid inputs to
// `Float::div_prec_round_rational`.
pub fn float_rational_unsigned_rounding_mode_quadruple_gen_var_4()
-> Generator<(Float, Rational, u64, RoundingMode)> {
    Generator::new(
        &exhaustive_float_rational_unsigned_rounding_mode_quadruple_gen_var_4,
        &random_float_rational_unsigned_rounding_mode_quadruple_gen_var_4,
        &special_random_float_rational_unsigned_rounding_mode_quadruple_gen_var_4,
    )
}

pub fn float_rational_unsigned_rounding_mode_quadruple_gen_var_4_rm() -> Generator<(
    (rug::Float, rug::Rational, u64, rug::float::Round),
    (Float, Rational, u64, RoundingMode),
)> {
    Generator::new(
        &|| {
            float_rational_anything_rounding_mode_quadruple_rm(
                exhaustive_float_rational_unsigned_rounding_mode_quadruple_gen_var_4(),
            )
        },
        &|config| {
            float_rational_anything_rounding_mode_quadruple_rm(
                random_float_rational_unsigned_rounding_mode_quadruple_gen_var_4(config),
            )
        },
        &|config| {
            float_rational_anything_rounding_mode_quadruple_rm(
                special_random_float_rational_unsigned_rounding_mode_quadruple_gen_var_4(config),
            )
        },
    )
}

// All `(Float, Rational, u64, RoundingMode)` that are valid inputs to
// `Float::rational_div_float_prec_round` (with the first two arguments reversed).
pub fn float_rational_unsigned_rounding_mode_quadruple_gen_var_5()
-> Generator<(Float, Rational, u64, RoundingMode)> {
    Generator::new(
        &exhaustive_float_rational_unsigned_rounding_mode_quadruple_gen_var_5,
        &random_float_rational_unsigned_rounding_mode_quadruple_gen_var_5,
        &special_random_float_rational_unsigned_rounding_mode_quadruple_gen_var_5,
    )
}

pub fn float_rational_unsigned_rounding_mode_quadruple_gen_var_5_rm() -> Generator<(
    (rug::Float, rug::Rational, u64, rug::float::Round),
    (Float, Rational, u64, RoundingMode),
)> {
    Generator::new(
        &|| {
            float_rational_anything_rounding_mode_quadruple_rm(
                exhaustive_float_rational_unsigned_rounding_mode_quadruple_gen_var_5(),
            )
        },
        &|config| {
            float_rational_anything_rounding_mode_quadruple_rm(
                random_float_rational_unsigned_rounding_mode_quadruple_gen_var_5(config),
            )
        },
        &|config| {
            float_rational_anything_rounding_mode_quadruple_rm(
                special_random_float_rational_unsigned_rounding_mode_quadruple_gen_var_5(config),
            )
        },
    )
}

// All `(Float, Rational, u64, RoundingMode)` that are valid inputs to
// `Float::add_rational_prec_round`, where the `Float` is extreme.
pub fn float_rational_unsigned_rounding_mode_quadruple_gen_var_6()
-> Generator<(Float, Rational, u64, RoundingMode)> {
    Generator::new(
        &exhaustive_float_rational_unsigned_rounding_mode_quadruple_gen_var_6,
        &random_float_rational_unsigned_rounding_mode_quadruple_gen_var_6,
        &special_random_float_rational_unsigned_rounding_mode_quadruple_gen_var_6,
    )
}

// All `(Float, Rational, u64, RoundingMode)` that are valid inputs to
// `Float::sub_rational_prec_round`, where the `Float` is extreme.
pub fn float_rational_unsigned_rounding_mode_quadruple_gen_var_7()
-> Generator<(Float, Rational, u64, RoundingMode)> {
    Generator::new(
        &exhaustive_float_rational_unsigned_rounding_mode_quadruple_gen_var_7,
        &random_float_rational_unsigned_rounding_mode_quadruple_gen_var_7,
        &special_random_float_rational_unsigned_rounding_mode_quadruple_gen_var_7,
    )
}

// All `(Float, Rational, u64, RoundingMode)` that are valid inputs to
// `Float::mul_rational_prec_round`, where the `Float` is extreme.
pub fn float_rational_unsigned_rounding_mode_quadruple_gen_var_8()
-> Generator<(Float, Rational, u64, RoundingMode)> {
    Generator::new(
        &exhaustive_float_rational_unsigned_rounding_mode_quadruple_gen_var_8,
        &random_float_rational_unsigned_rounding_mode_quadruple_gen_var_8,
        &special_random_float_rational_unsigned_rounding_mode_quadruple_gen_var_8,
    )
}

// All `(Float, Rational, u64, RoundingMode)` that are valid inputs to
// `Float::div_rational_prec_round`, where the `Float` is extreme.
pub fn float_rational_unsigned_rounding_mode_quadruple_gen_var_9()
-> Generator<(Float, Rational, u64, RoundingMode)> {
    Generator::new(
        &exhaustive_float_rational_unsigned_rounding_mode_quadruple_gen_var_9,
        &random_float_rational_unsigned_rounding_mode_quadruple_gen_var_9,
        &special_random_float_rational_unsigned_rounding_mode_quadruple_gen_var_9,
    )
}

// All `(Float, Rational, u64, RoundingMode)` that are valid inputs to
// `Float::rational_div_float_prec_round`, where the `Float` is extreme (with the first two
// arguments reversed).
pub fn float_rational_unsigned_rounding_mode_quadruple_gen_var_10()
-> Generator<(Float, Rational, u64, RoundingMode)> {
    Generator::new(
        &exhaustive_float_rational_unsigned_rounding_mode_quadruple_gen_var_10,
        &random_float_rational_unsigned_rounding_mode_quadruple_gen_var_10,
        &special_random_float_rational_unsigned_rounding_mode_quadruple_gen_var_10,
    )
}

// All `(Float, Rational, u64, RoundingMode)` that are valid inputs to
// `Float.log_base_rational_base_prec_round`.
pub fn float_rational_unsigned_rounding_mode_quadruple_gen_var_11()
-> Generator<(Float, Rational, u64, RoundingMode)> {
    Generator::new(
        &exhaustive_float_rational_unsigned_rounding_mode_quadruple_gen_var_11,
        &random_float_rational_unsigned_rounding_mode_quadruple_gen_var_11,
        &special_random_float_rational_unsigned_rounding_mode_quadruple_gen_var_11,
    )
}

pub fn float_rational_unsigned_rounding_mode_quadruple_gen_var_12()
-> Generator<(Float, Rational, u64, RoundingMode)> {
    Generator::new(
        &exhaustive_float_rational_unsigned_rounding_mode_quadruple_gen_var_12,
        &random_float_rational_unsigned_rounding_mode_quadruple_gen_var_12,
        &special_random_float_rational_unsigned_rounding_mode_quadruple_gen_var_12,
    )
}

pub fn float_rational_unsigned_rounding_mode_quadruple_gen_var_15()
-> Generator<(Float, Rational, u64, RoundingMode)> {
    Generator::new(
        &exhaustive_float_rational_unsigned_rounding_mode_quadruple_gen_var_15,
        &random_float_rational_unsigned_rounding_mode_quadruple_gen_var_15,
        &special_random_float_rational_unsigned_rounding_mode_quadruple_gen_var_15,
    )
}

pub fn float_rational_unsigned_rounding_mode_quadruple_gen_var_16()
-> Generator<(Float, Rational, u64, RoundingMode)> {
    Generator::new(
        &exhaustive_float_rational_unsigned_rounding_mode_quadruple_gen_var_16,
        &random_float_rational_unsigned_rounding_mode_quadruple_gen_var_16,
        &special_random_float_rational_unsigned_rounding_mode_quadruple_gen_var_16,
    )
}

// All `(Float, Rational, u64, RoundingMode)` that are valid inputs to
// `Float::rem_rational_prec_round`.
pub fn float_rational_unsigned_rounding_mode_quadruple_gen_var_17()
-> Generator<(Float, Rational, u64, RoundingMode)> {
    Generator::new(
        &exhaustive_float_rational_unsigned_rounding_mode_quadruple_gen_var_17,
        &random_float_rational_unsigned_rounding_mode_quadruple_gen_var_17,
        &special_random_float_rational_unsigned_rounding_mode_quadruple_gen_var_17,
    )
}

// All `(Float, Rational, u64, RoundingMode)` that are valid inputs to
// `Float::ieee_remainder_rational_prec_round`.
pub fn float_rational_unsigned_rounding_mode_quadruple_gen_var_18()
-> Generator<(Float, Rational, u64, RoundingMode)> {
    Generator::new(
        &exhaustive_float_rational_unsigned_rounding_mode_quadruple_gen_var_18,
        &random_float_rational_unsigned_rounding_mode_quadruple_gen_var_18,
        &special_random_float_rational_unsigned_rounding_mode_quadruple_gen_var_18,
    )
}

// All `(Float, Rational, u64, RoundingMode)` where the reversed tuple is a valid input to
// `Float::rational_rem_float_prec_round`.
pub fn float_rational_unsigned_rounding_mode_quadruple_gen_var_19()
-> Generator<(Float, Rational, u64, RoundingMode)> {
    Generator::new(
        &exhaustive_float_rational_unsigned_rounding_mode_quadruple_gen_var_19,
        &random_float_rational_unsigned_rounding_mode_quadruple_gen_var_19,
        &special_random_float_rational_unsigned_rounding_mode_quadruple_gen_var_19,
    )
}

// All `(Float, Rational, u64, RoundingMode)` where the reversed tuple is a valid input to
// `Float::rational_ieee_remainder_float_prec_round`.
pub fn float_rational_unsigned_rounding_mode_quadruple_gen_var_20()
-> Generator<(Float, Rational, u64, RoundingMode)> {
    Generator::new(
        &exhaustive_float_rational_unsigned_rounding_mode_quadruple_gen_var_20,
        &random_float_rational_unsigned_rounding_mode_quadruple_gen_var_20,
        &special_random_float_rational_unsigned_rounding_mode_quadruple_gen_var_20,
    )
}

// All `(Float, Rational, u64, RoundingMode)` that are valid inputs to
// `Float::min_rational_prec_round`.
pub fn float_rational_unsigned_rounding_mode_quadruple_gen_var_21()
-> Generator<(Float, Rational, u64, RoundingMode)> {
    Generator::new(
        &exhaustive_float_rational_unsigned_rounding_mode_quadruple_gen_var_21,
        &random_float_rational_unsigned_rounding_mode_quadruple_gen_var_21,
        &special_random_float_rational_unsigned_rounding_mode_quadruple_gen_var_21,
    )
}

// All `(Float, Rational, u64, RoundingMode)` that are valid inputs to
// `Float::max_rational_prec_round`.
pub fn float_rational_unsigned_rounding_mode_quadruple_gen_var_22()
-> Generator<(Float, Rational, u64, RoundingMode)> {
    Generator::new(
        &exhaustive_float_rational_unsigned_rounding_mode_quadruple_gen_var_22,
        &random_float_rational_unsigned_rounding_mode_quadruple_gen_var_22,
        &special_random_float_rational_unsigned_rounding_mode_quadruple_gen_var_22,
    )
}

// All `(Float, Rational, u64, RoundingMode)` that are valid inputs to
// `Float::positive_difference_rational_prec_round`.
pub fn float_rational_unsigned_rounding_mode_quadruple_gen_var_23()
-> Generator<(Float, Rational, u64, RoundingMode)> {
    Generator::new(
        &exhaustive_float_rational_unsigned_rounding_mode_quadruple_gen_var_23,
        &random_float_rational_unsigned_rounding_mode_quadruple_gen_var_23,
        &special_random_float_rational_unsigned_rounding_mode_quadruple_gen_var_23,
    )
}

// All `(Float, Rational, u64, RoundingMode)` where the reversed tuple is a valid input to
// `Float::rational_positive_difference_float_prec_round`.
pub fn float_rational_unsigned_rounding_mode_quadruple_gen_var_24()
-> Generator<(Float, Rational, u64, RoundingMode)> {
    Generator::new(
        &exhaustive_float_rational_unsigned_rounding_mode_quadruple_gen_var_24,
        &random_float_rational_unsigned_rounding_mode_quadruple_gen_var_24,
        &special_random_float_rational_unsigned_rounding_mode_quadruple_gen_var_24,
    )
}

// All `(Float, Rational, RoundingMode)` that are valid inputs to
// `Float::positive_difference_rational_round`.
pub fn float_rational_rounding_mode_triple_gen_var_22() -> FRR {
    Generator::new(
        &exhaustive_float_rational_rounding_mode_triple_gen_var_22,
        &random_float_rational_rounding_mode_triple_gen_var_22,
        &special_random_float_rational_rounding_mode_triple_gen_var_22,
    )
}

// All `(Float, Rational, RoundingMode)` where the reversed tuple is a valid input to
// `Float::rational_positive_difference_float_round`.
pub fn float_rational_rounding_mode_triple_gen_var_23() -> FRR {
    Generator::new(
        &exhaustive_float_rational_rounding_mode_triple_gen_var_23,
        &random_float_rational_rounding_mode_triple_gen_var_23,
        &special_random_float_rational_rounding_mode_triple_gen_var_23,
    )
}

// All `(Float, Rational, RoundingMode)` that are valid inputs to `Float::rem_rational_round`.
pub fn float_rational_rounding_mode_triple_gen_var_16() -> FRR {
    Generator::new(
        &exhaustive_float_rational_rounding_mode_triple_gen_var_16,
        &random_float_rational_rounding_mode_triple_gen_var_16,
        &special_random_float_rational_rounding_mode_triple_gen_var_16,
    )
}

// All `(Float, Rational, RoundingMode)` that are valid inputs to
// `Float::ieee_remainder_rational_round`.
pub fn float_rational_rounding_mode_triple_gen_var_17() -> FRR {
    Generator::new(
        &exhaustive_float_rational_rounding_mode_triple_gen_var_17,
        &random_float_rational_rounding_mode_triple_gen_var_17,
        &special_random_float_rational_rounding_mode_triple_gen_var_17,
    )
}

// All `(Float, Rational, RoundingMode)` where the reversed tuple is a valid input to
// `Float::rational_rem_float_round`.
pub fn float_rational_rounding_mode_triple_gen_var_18() -> FRR {
    Generator::new(
        &exhaustive_float_rational_rounding_mode_triple_gen_var_18,
        &random_float_rational_rounding_mode_triple_gen_var_18,
        &special_random_float_rational_rounding_mode_triple_gen_var_18,
    )
}

// All `(Float, Rational, RoundingMode)` where the reversed tuple is a valid input to
// `Float::rational_ieee_remainder_float_round`.
pub fn float_rational_rounding_mode_triple_gen_var_19() -> FRR {
    Generator::new(
        &exhaustive_float_rational_rounding_mode_triple_gen_var_19,
        &random_float_rational_rounding_mode_triple_gen_var_19,
        &special_random_float_rational_rounding_mode_triple_gen_var_19,
    )
}

// All `(Float, Rational, RoundingMode)` that are valid inputs to `Float::min_rational_round`.
pub fn float_rational_rounding_mode_triple_gen_var_20() -> FRR {
    Generator::new(
        &exhaustive_float_rational_rounding_mode_triple_gen_var_20,
        &random_float_rational_rounding_mode_triple_gen_var_20,
        &special_random_float_rational_rounding_mode_triple_gen_var_20,
    )
}

// All `(Float, Rational, RoundingMode)` that are valid inputs to `Float::max_rational_round`.
pub fn float_rational_rounding_mode_triple_gen_var_21() -> FRR {
    Generator::new(
        &exhaustive_float_rational_rounding_mode_triple_gen_var_21,
        &random_float_rational_rounding_mode_triple_gen_var_21,
        &special_random_float_rational_rounding_mode_triple_gen_var_21,
    )
}

// All `(Float, Rational, u64, RoundingMode)` that are valid inputs to
// `Float.log_base_rational_base_1_plus_x_prec_round`.
pub fn float_rational_unsigned_rounding_mode_quadruple_gen_var_13()
-> Generator<(Float, Rational, u64, RoundingMode)> {
    Generator::new(
        &exhaustive_float_rational_unsigned_rounding_mode_quadruple_gen_var_13,
        &random_float_rational_unsigned_rounding_mode_quadruple_gen_var_13,
        &special_random_float_rational_unsigned_rounding_mode_quadruple_gen_var_13,
    )
}

pub fn float_rational_unsigned_rounding_mode_quadruple_gen_var_14()
-> Generator<(Float, Rational, u64, RoundingMode)> {
    Generator::new(
        &exhaustive_float_rational_unsigned_rounding_mode_quadruple_gen_var_14,
        &random_float_rational_unsigned_rounding_mode_quadruple_gen_var_14,
        &special_random_float_rational_unsigned_rounding_mode_quadruple_gen_var_14,
    )
}

// -- (Float, Rational, Rational) --

pub fn float_rational_rational_triple_gen() -> Generator<(Float, Rational, Rational)> {
    Generator::new(
        &exhaustive_float_rational_rational_triple_gen,
        &random_float_rational_rational_triple_gen,
        &special_random_float_rational_rational_triple_gen,
    )
}

// -- (Float, Rational, RoundingMode) --

// All `(Float, Rational, RoundingMode)` that are valid inputs to `Float::add_round_rational`.
pub fn float_rational_rounding_mode_triple_gen_var_1() -> Generator<(Float, Rational, RoundingMode)>
{
    Generator::new(
        &exhaustive_float_rational_rounding_mode_triple_gen_var_1,
        &random_float_rational_rounding_mode_triple_gen_var_1,
        &special_random_float_rational_rounding_mode_triple_gen_var_1,
    )
}

// All `(Float, Rational, RoundingMode)` that are valid inputs to `Float::sub_round_rational`.
pub fn float_rational_rounding_mode_triple_gen_var_2() -> Generator<(Float, Rational, RoundingMode)>
{
    Generator::new(
        &exhaustive_float_rational_rounding_mode_triple_gen_var_2,
        &random_float_rational_rounding_mode_triple_gen_var_2,
        &special_random_float_rational_rounding_mode_triple_gen_var_2,
    )
}

// All `(Float, Rational, RoundingMode)`, excluding those with `Exact`.
pub fn float_rational_rounding_mode_triple_gen_var_3_rm() -> Generator<(
    (rug::Float, rug::Rational, rug::float::Round),
    (Float, Rational, RoundingMode),
)> {
    Generator::new(
        &|| {
            float_rational_rounding_mode_triple_rm(
                exhaustive_float_rational_rounding_mode_triple_gen_var_3(),
            )
        },
        &|config| {
            float_rational_rounding_mode_triple_rm(
                random_float_rational_rounding_mode_triple_gen_var_3(config),
            )
        },
        &|config| {
            float_rational_rounding_mode_triple_rm(
                special_random_float_rational_rounding_mode_triple_gen_var_3(config),
            )
        },
    )
}

// All `(Float, Rational, RoundingMode)` that are valid inputs to `Float::mul_round_rational`.
pub fn float_rational_rounding_mode_triple_gen_var_4() -> Generator<(Float, Rational, RoundingMode)>
{
    Generator::new(
        &exhaustive_float_rational_rounding_mode_triple_gen_var_4,
        &random_float_rational_rounding_mode_triple_gen_var_4,
        &special_random_float_rational_rounding_mode_triple_gen_var_4,
    )
}

// All `(Float, Rational, RoundingMode)` that are valid inputs to `Float::div_round_rational`.
pub fn float_rational_rounding_mode_triple_gen_var_5() -> Generator<(Float, Rational, RoundingMode)>
{
    Generator::new(
        &exhaustive_float_rational_rounding_mode_triple_gen_var_5,
        &random_float_rational_rounding_mode_triple_gen_var_5,
        &special_random_float_rational_rounding_mode_triple_gen_var_5,
    )
}

// All `(Float, Rational, RoundingMode)` that are valid inputs to `Float::rational_div_float_round`
// (with the first two arguments reversed).
pub fn float_rational_rounding_mode_triple_gen_var_6() -> Generator<(Float, Rational, RoundingMode)>
{
    Generator::new(
        &exhaustive_float_rational_rounding_mode_triple_gen_var_6,
        &random_float_rational_rounding_mode_triple_gen_var_6,
        &special_random_float_rational_rounding_mode_triple_gen_var_6,
    )
}

pub fn float_rational_rounding_mode_triple_gen_var_6_rm() -> Generator<(
    (rug::Float, rug::Rational, rug::float::Round),
    (Float, Rational, RoundingMode),
)> {
    Generator::new(
        &|| {
            float_rational_rounding_mode_triple_rm(
                exhaustive_float_rational_rounding_mode_triple_gen_var_6(),
            )
        },
        &|config| {
            float_rational_rounding_mode_triple_rm(
                random_float_rational_rounding_mode_triple_gen_var_6(config),
            )
        },
        &|config| {
            float_rational_rounding_mode_triple_rm(
                special_random_float_rational_rounding_mode_triple_gen_var_6(config),
            )
        },
    )
}

// All `(Float, Rational, RoundingMode)` that are valid inputs to `Float::add_round_rational`, where
// the `Float` is extreme.
pub fn float_rational_rounding_mode_triple_gen_var_7() -> Generator<(Float, Rational, RoundingMode)>
{
    Generator::new(
        &exhaustive_float_rational_rounding_mode_triple_gen_var_7,
        &random_float_rational_rounding_mode_triple_gen_var_7,
        &special_random_float_rational_rounding_mode_triple_gen_var_7,
    )
}

// All `(Float, Rational, RoundingMode)` that are valid inputs to `Float::sub_round_rational`, where
// the `Float` is extreme.
pub fn float_rational_rounding_mode_triple_gen_var_8() -> Generator<(Float, Rational, RoundingMode)>
{
    Generator::new(
        &exhaustive_float_rational_rounding_mode_triple_gen_var_8,
        &random_float_rational_rounding_mode_triple_gen_var_8,
        &special_random_float_rational_rounding_mode_triple_gen_var_8,
    )
}

// All `(Float, Rational, RoundingMode)` that are valid inputs to `Float::mul_round_rational`, where
// the `Float` is extreme.
pub fn float_rational_rounding_mode_triple_gen_var_9() -> Generator<(Float, Rational, RoundingMode)>
{
    Generator::new(
        &exhaustive_float_rational_rounding_mode_triple_gen_var_9,
        &random_float_rational_rounding_mode_triple_gen_var_9,
        &special_random_float_rational_rounding_mode_triple_gen_var_9,
    )
}

type FFQRM = Generator<(Float, Float, Rational, RoundingMode)>;
type FFQURM = Generator<(Float, Float, Rational, u64, RoundingMode)>;
type FFFQU = Generator<(Float, Float, Float, Rational, u64)>;
type FFFQRM = Generator<(Float, Float, Float, Rational, RoundingMode)>;
type FFFQURM = Generator<(Float, Float, Float, Rational, u64, RoundingMode)>;
type FFFFU = Generator<(Float, Float, Float, Float, u64)>;
type FFFFRM = Generator<(Float, Float, Float, Float, RoundingMode)>;
type FFFFURM = Generator<(Float, Float, Float, Float, u64, RoundingMode)>;
type FFFRM = Generator<(Float, Float, Float, RoundingMode)>;
type FFFURM = Generator<(Float, Float, Float, u64, RoundingMode)>;
type FRR = Generator<(Float, Rational, RoundingMode)>;

// All `(Float, Rational, RoundingMode)` that are valid inputs to `Float::div_round_rational`, where
// the `Float` is extreme.
pub fn float_rational_rounding_mode_triple_gen_var_10() -> FRR {
    Generator::new(
        &exhaustive_float_rational_rounding_mode_triple_gen_var_10,
        &random_float_rational_rounding_mode_triple_gen_var_10,
        &special_random_float_rational_rounding_mode_triple_gen_var_10,
    )
}

// All `(Float, Rational, RoundingMode)` that are valid inputs to `Float::rational_div_float_round`,
// where the `Float` is extreme (with the first two arguments reversed).
pub fn float_rational_rounding_mode_triple_gen_var_11() -> FRR {
    Generator::new(
        &exhaustive_float_rational_rounding_mode_triple_gen_var_11,
        &random_float_rational_rounding_mode_triple_gen_var_11,
        &special_random_float_rational_rounding_mode_triple_gen_var_11,
    )
}

// All `(Float, Rational, RoundingMode)` that are valid inputs to
// `Float.log_base_rational_base_round`.
pub fn float_rational_rounding_mode_triple_gen_var_12() -> FRR {
    Generator::new(
        &exhaustive_float_rational_rounding_mode_triple_gen_var_12,
        &random_float_rational_rounding_mode_triple_gen_var_12,
        &special_random_float_rational_rounding_mode_triple_gen_var_12,
    )
}

pub fn float_rational_rounding_mode_triple_gen_var_13() -> FRR {
    Generator::new(
        &exhaustive_float_rational_rounding_mode_triple_gen_var_13,
        &random_float_rational_rounding_mode_triple_gen_var_13,
        &special_random_float_rational_rounding_mode_triple_gen_var_13,
    )
}

// All `(Float, Rational, RoundingMode)` that are valid inputs to
// `Float.log_base_rational_base_1_plus_x_round`.
pub fn float_rational_rounding_mode_triple_gen_var_14() -> FRR {
    Generator::new(
        &exhaustive_float_rational_rounding_mode_triple_gen_var_14,
        &random_float_rational_rounding_mode_triple_gen_var_14,
        &special_random_float_rational_rounding_mode_triple_gen_var_14,
    )
}

pub fn float_rational_rounding_mode_triple_gen_var_15() -> FRR {
    Generator::new(
        &exhaustive_float_rational_rounding_mode_triple_gen_var_15,
        &random_float_rational_rounding_mode_triple_gen_var_15,
        &special_random_float_rational_rounding_mode_triple_gen_var_15,
    )
}

// -- (Float, RoundingMode) --

pub fn float_rounding_mode_pair_gen() -> Generator<(Float, RoundingMode)> {
    Generator::new(
        &exhaustive_float_rounding_mode_pair_gen,
        &random_float_rounding_mode_pair_gen,
        &special_random_float_rounding_mode_pair_gen,
    )
}

// All `(Float, RoundingMode)` that are valid inputs to `Natural::rounding_from`.
pub fn float_rounding_mode_pair_gen_var_1() -> Generator<(Float, RoundingMode)> {
    Generator::new(
        &exhaustive_float_rounding_mode_pair_gen_var_1,
        &random_float_rounding_mode_pair_gen_var_1,
        &special_random_float_rounding_mode_pair_gen_var_1,
    )
}

// All `(Float, RoundingMode)` that are valid inputs to `Integer::rounding_from`.
pub fn float_rounding_mode_pair_gen_var_2() -> Generator<(Float, RoundingMode)> {
    Generator::new(
        &exhaustive_float_rounding_mode_pair_gen_var_2,
        &random_float_rounding_mode_pair_gen_var_2,
        &special_random_float_rounding_mode_pair_gen_var_2,
    )
}

// All `(Float, RoundingMode)` where the float is finite and nonzero.
pub fn float_rounding_mode_pair_gen_var_3() -> Generator<(Float, RoundingMode)> {
    Generator::new(
        &exhaustive_float_rounding_mode_pair_gen_var_3,
        &random_float_rounding_mode_pair_gen_var_3,
        &special_random_float_rounding_mode_pair_gen_var_3,
    )
}

// All `(Float, RoundingMode)` that are valid inputs to `T::rounding_from`, where `T` is unsigned.
type GT2 = Generator<(Float, RoundingMode)>;
#[allow(clippy::type_repetition_in_bounds)]
pub fn float_rounding_mode_pair_gen_var_4<T: PrimitiveUnsigned>() -> GT2
where
    Float: PartialOrd<T>,
    for<'a> T: ConvertibleFrom<&'a Float>,
{
    Generator::new(
        &exhaustive_float_rounding_mode_pair_gen_var_4::<T>,
        &random_float_rounding_mode_pair_gen_var_4::<T>,
        &special_random_float_rounding_mode_pair_gen_var_4::<T>,
    )
}

// All `(Float, RoundingMode)` that are valid inputs to `T::rounding_from`, where `T` is signed.
#[allow(clippy::type_repetition_in_bounds)]
pub fn float_rounding_mode_pair_gen_var_5<T: PrimitiveSigned>() -> Generator<(Float, RoundingMode)>
where
    Float: PartialOrd<T>,
    for<'a> T: ConvertibleFrom<&'a Float>,
{
    Generator::new(
        &exhaustive_float_rounding_mode_pair_gen_var_5::<T>,
        &random_float_rounding_mode_pair_gen_var_5::<T>,
        &special_random_float_rounding_mode_pair_gen_var_5::<T>,
    )
}

// All `(T, RoundingMode)` that are valid inputs to `T::rounding_from`, where `T` is a primitive
// float.
#[allow(clippy::type_repetition_in_bounds)]
pub fn float_rounding_mode_pair_gen_var_6<T: PrimitiveFloat>() -> Generator<(Float, RoundingMode)>
where
    for<'a> T: ConvertibleFrom<&'a Float>,
{
    Generator::new(
        &exhaustive_float_rounding_mode_pair_gen_var_6::<T>,
        &random_float_rounding_mode_pair_gen_var_6::<T>,
        &special_random_float_rounding_mode_pair_gen_var_6::<T>,
    )
}

// All `(Float, RoundingMode)` that are valid inputs to `square_round`.
pub fn float_rounding_mode_pair_gen_var_7() -> Generator<(Float, RoundingMode)> {
    Generator::new(
        &exhaustive_float_rounding_mode_pair_gen_var_7,
        &random_float_rounding_mode_pair_gen_var_7,
        &special_random_float_rounding_mode_pair_gen_var_7,
    )
}

pub fn float_rounding_mode_pair_gen_var_7_rm()
-> Generator<((rug::Float, rug::float::Round), (Float, RoundingMode))> {
    Generator::new(
        &|| float_rounding_mode_pair_rm(exhaustive_float_rounding_mode_pair_gen_var_7()),
        &|config| float_rounding_mode_pair_rm(random_float_rounding_mode_pair_gen_var_7(config)),
        &|config| {
            float_rounding_mode_pair_rm(special_random_float_rounding_mode_pair_gen_var_7(config))
        },
    )
}

// All `(Float, RoundingMode)` that are valid inputs to `square_round`, where the `Float` has a
// precision less than `Limb::WIDTH`.
pub fn float_rounding_mode_pair_gen_var_8() -> Generator<(Float, RoundingMode)> {
    Generator::new(
        &exhaustive_float_rounding_mode_pair_gen_var_8,
        &random_float_rounding_mode_pair_gen_var_8,
        &special_random_float_rounding_mode_pair_gen_var_8,
    )
}

// All `(Float, RoundingMode)` that are valid inputs to `square_round`, where the `Float` has
// precision `Limb::WIDTH`.
pub fn float_rounding_mode_pair_gen_var_9() -> Generator<(Float, RoundingMode)> {
    Generator::new(
        &exhaustive_float_rounding_mode_pair_gen_var_9,
        &random_float_rounding_mode_pair_gen_var_9,
        &special_random_float_rounding_mode_pair_gen_var_9,
    )
}

// All `(Float, RoundingMode)` that are valid inputs to `square_round`, where the `Float` has a
// precision greater than `Limb::WIDTH` and less than `Limb::WIDTH` * 2.
pub fn float_rounding_mode_pair_gen_var_10() -> Generator<(Float, RoundingMode)> {
    Generator::new(
        &exhaustive_float_rounding_mode_pair_gen_var_10,
        &random_float_rounding_mode_pair_gen_var_10,
        &special_random_float_rounding_mode_pair_gen_var_10,
    )
}

// All `(Float, RoundingMode)` that are valid inputs to `square_round`, where the `Float` has
// precision `Limb::WIDTH` * 2.
pub fn float_rounding_mode_pair_gen_var_11() -> Generator<(Float, RoundingMode)> {
    Generator::new(
        &exhaustive_float_rounding_mode_pair_gen_var_11,
        &random_float_rounding_mode_pair_gen_var_11,
        &special_random_float_rounding_mode_pair_gen_var_11,
    )
}

// All `(Float, RoundingMode)` that are valid inputs to `square_round`, where the `Float` has a
// precision greater than `Limb::WIDTH` * 2 and less than `Limb::WIDTH` * 3.
pub fn float_rounding_mode_pair_gen_var_12() -> Generator<(Float, RoundingMode)> {
    Generator::new(
        &exhaustive_float_rounding_mode_pair_gen_var_12,
        &random_float_rounding_mode_pair_gen_var_12,
        &special_random_float_rounding_mode_pair_gen_var_12,
    )
}

// All `(Float, RoundingMode)` that are valid inputs to `reciprocal_round`.
pub fn float_rounding_mode_pair_gen_var_13() -> Generator<(Float, RoundingMode)> {
    Generator::new(
        &exhaustive_float_rounding_mode_pair_gen_var_13,
        &random_float_rounding_mode_pair_gen_var_13,
        &special_random_float_rounding_mode_pair_gen_var_13,
    )
}

pub fn float_rounding_mode_pair_gen_var_13_rm()
-> Generator<((rug::Float, rug::float::Round), (Float, RoundingMode))> {
    Generator::new(
        &|| float_rounding_mode_pair_rm(exhaustive_float_rounding_mode_pair_gen_var_13()),
        &|config| float_rounding_mode_pair_rm(random_float_rounding_mode_pair_gen_var_13(config)),
        &|config| {
            float_rounding_mode_pair_rm(special_random_float_rounding_mode_pair_gen_var_13(config))
        },
    )
}

// All `(Float, RoundingMode)` that are valid inputs to `reciprocal_round`, where the `Float` has a
// precision less than `Limb::WIDTH`.
pub fn float_rounding_mode_pair_gen_var_14() -> Generator<(Float, RoundingMode)> {
    Generator::new(
        &exhaustive_float_rounding_mode_pair_gen_var_14,
        &random_float_rounding_mode_pair_gen_var_14,
        &special_random_float_rounding_mode_pair_gen_var_14,
    )
}

// All `(Float, RoundingMode)` that are valid inputs to `reciprocal_round`, where the `Float` has
// precision `Limb::WIDTH`.
pub fn float_rounding_mode_pair_gen_var_15() -> Generator<(Float, RoundingMode)> {
    Generator::new(
        &exhaustive_float_rounding_mode_pair_gen_var_15,
        &random_float_rounding_mode_pair_gen_var_15,
        &special_random_float_rounding_mode_pair_gen_var_15,
    )
}

// All `(Float, RoundingMode)` that are valid inputs to `reciprocal_round`, where the `Float` has a
// precision greater than `Limb::WIDTH` and less than `Limb::WIDTH` * 2.
pub fn float_rounding_mode_pair_gen_var_16() -> Generator<(Float, RoundingMode)> {
    Generator::new(
        &exhaustive_float_rounding_mode_pair_gen_var_16,
        &random_float_rounding_mode_pair_gen_var_16,
        &special_random_float_rounding_mode_pair_gen_var_16,
    )
}

// All `(Float, RoundingMode)` that are valid inputs to `reciprocal_round`, where the `Float` has a
// precision greater than `Limb::WIDTH` * 2.
pub fn float_rounding_mode_pair_gen_var_17() -> Generator<(Float, RoundingMode)> {
    Generator::new(
        &exhaustive_float_rounding_mode_pair_gen_var_17,
        &random_float_rounding_mode_pair_gen_var_17,
        &special_random_float_rounding_mode_pair_gen_var_17,
    )
}

// All `(Float, RoundingMode)` that are valid inputs to `T::rounding_from`, where `T` is unsigned
// and the `Float` is extreme.
#[allow(clippy::type_repetition_in_bounds)]
pub fn float_rounding_mode_pair_gen_var_18<T: PrimitiveUnsigned>() -> GT2
where
    Float: PartialOrd<T>,
    for<'a> T: ConvertibleFrom<&'a Float>,
{
    Generator::new(
        &exhaustive_float_rounding_mode_pair_gen_var_18::<T>,
        &random_float_rounding_mode_pair_gen_var_18::<T>,
        &special_random_float_rounding_mode_pair_gen_var_18::<T>,
    )
}

// All `(Float, RoundingMode)` that are valid inputs to `T::rounding_from`, where `T` is signed and
// the `Float` is extreme.
#[allow(clippy::type_repetition_in_bounds)]
pub fn float_rounding_mode_pair_gen_var_19<T: PrimitiveSigned>() -> Generator<(Float, RoundingMode)>
where
    Float: PartialOrd<T>,
    for<'a> T: ConvertibleFrom<&'a Float>,
{
    Generator::new(
        &exhaustive_float_rounding_mode_pair_gen_var_19::<T>,
        &random_float_rounding_mode_pair_gen_var_19::<T>,
        &special_random_float_rounding_mode_pair_gen_var_19::<T>,
    )
}

// All `(T, RoundingMode)` that are valid inputs to `T::rounding_from`, where `T` is a primitive
// float and the `Float` is extreme.
#[allow(clippy::type_repetition_in_bounds)]
pub fn float_rounding_mode_pair_gen_var_20<T: PrimitiveFloat>() -> Generator<(Float, RoundingMode)>
where
    for<'a> T: ConvertibleFrom<&'a Float>,
{
    Generator::new(
        &exhaustive_float_rounding_mode_pair_gen_var_20::<T>,
        &random_float_rounding_mode_pair_gen_var_20::<T>,
        &special_random_float_rounding_mode_pair_gen_var_20::<T>,
    )
}

// All `(T, RoundingMode)` where the `Float` is extreme.
pub fn float_rounding_mode_pair_gen_var_21() -> Generator<(Float, RoundingMode)> {
    Generator::new(
        &exhaustive_float_rounding_mode_pair_gen_var_21,
        &random_float_rounding_mode_pair_gen_var_21,
        &special_random_float_rounding_mode_pair_gen_var_21,
    )
}

// All `(Float, RoundingMode)` that are valid inputs to `square_round`, where the `Float` is
// extreme.
pub fn float_rounding_mode_pair_gen_var_22() -> Generator<(Float, RoundingMode)> {
    Generator::new(
        &exhaustive_float_rounding_mode_pair_gen_var_22,
        &random_float_rounding_mode_pair_gen_var_22,
        &special_random_float_rounding_mode_pair_gen_var_22,
    )
}

// All `(Float, RoundingMode)` that are valid inputs to `reciprocal_round`, where the `Float` is
// extreme.
pub fn float_rounding_mode_pair_gen_var_23() -> Generator<(Float, RoundingMode)> {
    Generator::new(
        &exhaustive_float_rounding_mode_pair_gen_var_23,
        &random_float_rounding_mode_pair_gen_var_23,
        &special_random_float_rounding_mode_pair_gen_var_23,
    )
}

// All `(Float, RoundingMode)` that are valid inputs to `sqrt_round`.
pub fn float_rounding_mode_pair_gen_var_24() -> Generator<(Float, RoundingMode)> {
    Generator::new(
        &exhaustive_float_rounding_mode_pair_gen_var_24,
        &random_float_rounding_mode_pair_gen_var_24,
        &special_random_float_rounding_mode_pair_gen_var_24,
    )
}

pub fn float_rounding_mode_pair_gen_var_24_rm()
-> Generator<((rug::Float, rug::float::Round), (Float, RoundingMode))> {
    Generator::new(
        &|| float_rounding_mode_pair_rm(exhaustive_float_rounding_mode_pair_gen_var_24()),
        &|config| float_rounding_mode_pair_rm(random_float_rounding_mode_pair_gen_var_24(config)),
        &|config| {
            float_rounding_mode_pair_rm(special_random_float_rounding_mode_pair_gen_var_24(config))
        },
    )
}

// All `(Float, RoundingMode)` that are valid inputs to `sqrt_round`, where the `Float` has a
// precision less than `Limb::WIDTH`.
pub fn float_rounding_mode_pair_gen_var_25() -> Generator<(Float, RoundingMode)> {
    Generator::new(
        &exhaustive_float_rounding_mode_pair_gen_var_25,
        &random_float_rounding_mode_pair_gen_var_25,
        &special_random_float_rounding_mode_pair_gen_var_25,
    )
}

// All `(Float, RoundingMode)` that are valid inputs to `sqrt_round`, where the `Float` has
// precision `Limb::WIDTH`.
pub fn float_rounding_mode_pair_gen_var_26() -> Generator<(Float, RoundingMode)> {
    Generator::new(
        &exhaustive_float_rounding_mode_pair_gen_var_26,
        &random_float_rounding_mode_pair_gen_var_26,
        &special_random_float_rounding_mode_pair_gen_var_26,
    )
}

// All `(Float, RoundingMode)` that are valid inputs to `sqrt_round`, where the `Float` has a
// precision greater than `Limb::WIDTH` and less than `Limb::WIDTH` * 2.
pub fn float_rounding_mode_pair_gen_var_27() -> Generator<(Float, RoundingMode)> {
    Generator::new(
        &exhaustive_float_rounding_mode_pair_gen_var_27,
        &random_float_rounding_mode_pair_gen_var_27,
        &special_random_float_rounding_mode_pair_gen_var_27,
    )
}

// All `(Float, RoundingMode)` that are valid inputs to `sqrt_round`, where the `Float` has a
// precision greater than `Limb::WIDTH` * 2.
pub fn float_rounding_mode_pair_gen_var_28() -> Generator<(Float, RoundingMode)> {
    Generator::new(
        &exhaustive_float_rounding_mode_pair_gen_var_28,
        &random_float_rounding_mode_pair_gen_var_28,
        &special_random_float_rounding_mode_pair_gen_var_28,
    )
}

// All `(Float, RoundingMode)` that are valid inputs to `sqrt_round`, where the `Float` is extreme.
pub fn float_rounding_mode_pair_gen_var_29() -> Generator<(Float, RoundingMode)> {
    Generator::new(
        &exhaustive_float_rounding_mode_pair_gen_var_29,
        &random_float_rounding_mode_pair_gen_var_29,
        &special_random_float_rounding_mode_pair_gen_var_29,
    )
}

// All `(Float, RoundingMode)` that are valid inputs to `reciprocal_sqrt_round`.
pub fn float_rounding_mode_pair_gen_var_30() -> Generator<(Float, RoundingMode)> {
    Generator::new(
        &exhaustive_float_rounding_mode_pair_gen_var_30,
        &random_float_rounding_mode_pair_gen_var_30,
        &special_random_float_rounding_mode_pair_gen_var_30,
    )
}

pub fn float_rounding_mode_pair_gen_var_30_rm()
-> Generator<((rug::Float, rug::float::Round), (Float, RoundingMode))> {
    Generator::new(
        &|| float_rounding_mode_pair_rm(exhaustive_float_rounding_mode_pair_gen_var_30()),
        &|config| float_rounding_mode_pair_rm(random_float_rounding_mode_pair_gen_var_30(config)),
        &|config| {
            float_rounding_mode_pair_rm(special_random_float_rounding_mode_pair_gen_var_30(config))
        },
    )
}

// All `(Float, RoundingMode)` that are valid inputs to `reciprocal_sqrt_round`, where the `Float`
// is extreme.
pub fn float_rounding_mode_pair_gen_var_31() -> Generator<(Float, RoundingMode)> {
    Generator::new(
        &exhaustive_float_rounding_mode_pair_gen_var_31,
        &random_float_rounding_mode_pair_gen_var_31,
        &special_random_float_rounding_mode_pair_gen_var_31,
    )
}

// All `(Float, RoundingMode)` where the `Float` is positive.
pub fn float_rounding_mode_pair_gen_var_32() -> Generator<(Float, RoundingMode)> {
    Generator::new(
        &exhaustive_float_rounding_mode_pair_gen_var_32,
        &random_float_rounding_mode_pair_gen_var_32,
        &special_random_float_rounding_mode_pair_gen_var_32,
    )
}

// All `(Float, RoundingMode)` where the `Float` is finite.
pub fn float_rounding_mode_pair_gen_var_33() -> Generator<(Float, RoundingMode)> {
    Generator::new(
        &exhaustive_float_rounding_mode_pair_gen_var_33,
        &random_float_rounding_mode_pair_gen_var_33,
        &special_random_float_rounding_mode_pair_gen_var_33,
    )
}

// All `(Float, RoundingMode)` that are valid inputs to `ln_round`.
pub fn float_rounding_mode_pair_gen_var_34() -> Generator<(Float, RoundingMode)> {
    Generator::new(
        &exhaustive_float_rounding_mode_pair_gen_var_34,
        &random_float_rounding_mode_pair_gen_var_34,
        &special_random_float_rounding_mode_pair_gen_var_34,
    )
}

pub fn float_rounding_mode_pair_gen_var_34_rm()
-> Generator<((rug::Float, rug::float::Round), (Float, RoundingMode))> {
    Generator::new(
        &|| float_rounding_mode_pair_rm(exhaustive_float_rounding_mode_pair_gen_var_34()),
        &|config| float_rounding_mode_pair_rm(random_float_rounding_mode_pair_gen_var_34(config)),
        &|config| {
            float_rounding_mode_pair_rm(special_random_float_rounding_mode_pair_gen_var_34(config))
        },
    )
}

// All `(Float, RoundingMode)` that are valid inputs to `ln_round`, where the `Float` is extreme.
pub fn float_rounding_mode_pair_gen_var_35() -> Generator<(Float, RoundingMode)> {
    Generator::new(
        &exhaustive_float_rounding_mode_pair_gen_var_35,
        &random_float_rounding_mode_pair_gen_var_35,
        &special_random_float_rounding_mode_pair_gen_var_35,
    )
}

// All `(Float, RoundingMode)` that are valid inputs to `ln_1_plus_x_round`.
pub fn float_rounding_mode_pair_gen_var_36() -> Generator<(Float, RoundingMode)> {
    Generator::new(
        &exhaustive_float_rounding_mode_pair_gen_var_36,
        &random_float_rounding_mode_pair_gen_var_36,
        &special_random_float_rounding_mode_pair_gen_var_36,
    )
}

// All `(Float, RoundingMode)` that are valid inputs to `ln_1_plus_x_round`, where the `Float` may
// have an extreme exponent.
pub fn float_rounding_mode_pair_gen_var_37() -> Generator<(Float, RoundingMode)> {
    Generator::new(
        &exhaustive_float_rounding_mode_pair_gen_var_37,
        &random_float_rounding_mode_pair_gen_var_37,
        &special_random_float_rounding_mode_pair_gen_var_37,
    )
}

pub fn float_rounding_mode_pair_gen_var_36_rm()
-> Generator<((rug::Float, rug::float::Round), (Float, RoundingMode))> {
    Generator::new(
        &|| float_rounding_mode_pair_rm(exhaustive_float_rounding_mode_pair_gen_var_36()),
        &|config| float_rounding_mode_pair_rm(random_float_rounding_mode_pair_gen_var_36(config)),
        &|config| {
            float_rounding_mode_pair_rm(special_random_float_rounding_mode_pair_gen_var_36(config))
        },
    )
}

// All `(Float, RoundingMode)` that are valid inputs to `log_base_2_round`.
pub fn float_rounding_mode_pair_gen_var_38() -> Generator<(Float, RoundingMode)> {
    Generator::new(
        &exhaustive_float_rounding_mode_pair_gen_var_38,
        &random_float_rounding_mode_pair_gen_var_38,
        &special_random_float_rounding_mode_pair_gen_var_38,
    )
}

// All `(Float, RoundingMode)` that are valid inputs to `log_base_2_round`, where the `Float` may
// have an extreme exponent.
pub fn float_rounding_mode_pair_gen_var_39() -> Generator<(Float, RoundingMode)> {
    Generator::new(
        &exhaustive_float_rounding_mode_pair_gen_var_39,
        &random_float_rounding_mode_pair_gen_var_39,
        &special_random_float_rounding_mode_pair_gen_var_39,
    )
}

pub fn float_rounding_mode_pair_gen_var_38_rm()
-> Generator<((rug::Float, rug::float::Round), (Float, RoundingMode))> {
    Generator::new(
        &|| float_rounding_mode_pair_rm(exhaustive_float_rounding_mode_pair_gen_var_38()),
        &|config| float_rounding_mode_pair_rm(random_float_rounding_mode_pair_gen_var_38(config)),
        &|config| {
            float_rounding_mode_pair_rm(special_random_float_rounding_mode_pair_gen_var_38(config))
        },
    )
}

// All `(Float, RoundingMode)` that are valid inputs to `log_base_2_1_plus_x_round`.
pub fn float_rounding_mode_pair_gen_var_40() -> Generator<(Float, RoundingMode)> {
    Generator::new(
        &exhaustive_float_rounding_mode_pair_gen_var_40,
        &random_float_rounding_mode_pair_gen_var_40,
        &special_random_float_rounding_mode_pair_gen_var_40,
    )
}

// All `(Float, RoundingMode)` that are valid inputs to `log_base_2_1_plus_x_round`, where the
// `Float` may have an extreme exponent.
pub fn float_rounding_mode_pair_gen_var_41() -> Generator<(Float, RoundingMode)> {
    Generator::new(
        &exhaustive_float_rounding_mode_pair_gen_var_41,
        &random_float_rounding_mode_pair_gen_var_41,
        &special_random_float_rounding_mode_pair_gen_var_41,
    )
}

// All `(Float, RoundingMode)` that are valid inputs to `Float.log_base_10_round`.
pub fn float_rounding_mode_pair_gen_var_42() -> Generator<(Float, RoundingMode)> {
    Generator::new(
        &exhaustive_float_rounding_mode_pair_gen_var_42,
        &random_float_rounding_mode_pair_gen_var_42,
        &special_random_float_rounding_mode_pair_gen_var_42,
    )
}

// All `(Float, RoundingMode)` that are valid inputs to `Float.log_base_10_round`, where the `Float`
// may have an extreme exponent.
pub fn float_rounding_mode_pair_gen_var_43() -> Generator<(Float, RoundingMode)> {
    Generator::new(
        &exhaustive_float_rounding_mode_pair_gen_var_43,
        &random_float_rounding_mode_pair_gen_var_43,
        &special_random_float_rounding_mode_pair_gen_var_43,
    )
}

// All `(Float, RoundingMode)` that are valid inputs to `Float.log_base_10_round`, excluding those
// with `Exact`.
pub fn float_rounding_mode_pair_gen_var_44() -> Generator<(Float, RoundingMode)> {
    Generator::new(
        &exhaustive_float_rounding_mode_pair_gen_var_44,
        &random_float_rounding_mode_pair_gen_var_44,
        &special_random_float_rounding_mode_pair_gen_var_44,
    )
}

// All `(Float, RoundingMode)` that are valid inputs to `Float.log_base_10_1_plus_x_round`.
pub fn float_rounding_mode_pair_gen_var_45() -> Generator<(Float, RoundingMode)> {
    Generator::new(
        &exhaustive_float_rounding_mode_pair_gen_var_45,
        &random_float_rounding_mode_pair_gen_var_45,
        &special_random_float_rounding_mode_pair_gen_var_45,
    )
}

pub fn float_rounding_mode_pair_gen_var_46() -> Generator<(Float, RoundingMode)> {
    Generator::new(
        &exhaustive_float_rounding_mode_pair_gen_var_46,
        &random_float_rounding_mode_pair_gen_var_46,
        &special_random_float_rounding_mode_pair_gen_var_46,
    )
}

pub fn float_rounding_mode_pair_gen_var_42_rm()
-> Generator<((rug::Float, rug::float::Round), (Float, RoundingMode))> {
    Generator::new(
        &|| float_rounding_mode_pair_rm(exhaustive_float_rounding_mode_pair_gen_var_42()),
        &|config| float_rounding_mode_pair_rm(random_float_rounding_mode_pair_gen_var_42(config)),
        &|config| {
            float_rounding_mode_pair_rm(special_random_float_rounding_mode_pair_gen_var_42(config))
        },
    )
}

pub fn float_rounding_mode_pair_gen_var_44_rm()
-> Generator<((rug::Float, rug::float::Round), (Float, RoundingMode))> {
    Generator::new(
        &|| float_rounding_mode_pair_rm(exhaustive_float_rounding_mode_pair_gen_var_44()),
        &|config| float_rounding_mode_pair_rm(random_float_rounding_mode_pair_gen_var_44(config)),
        &|config| {
            float_rounding_mode_pair_rm(special_random_float_rounding_mode_pair_gen_var_44(config))
        },
    )
}

pub fn float_rounding_mode_pair_gen_var_40_rm()
-> Generator<((rug::Float, rug::float::Round), (Float, RoundingMode))> {
    Generator::new(
        &|| float_rounding_mode_pair_rm(exhaustive_float_rounding_mode_pair_gen_var_40()),
        &|config| float_rounding_mode_pair_rm(random_float_rounding_mode_pair_gen_var_40(config)),
        &|config| {
            float_rounding_mode_pair_rm(special_random_float_rounding_mode_pair_gen_var_40(config))
        },
    )
}

// -- (Float, ToSciOptions) --

pub fn float_to_sci_options_pair_gen() -> Generator<(Float, ToSciOptions)> {
    Generator::new(
        &exhaustive_float_to_sci_options_pair_gen,
        &random_float_to_sci_options_pair_gen,
        &special_random_float_to_sci_options_pair_gen,
    )
}

// All `(Float, ToSciOptions)` pairs where the `Float` can be formatted using the options and the
// resulting string has a manageable length.
pub fn float_to_sci_options_pair_gen_var_1() -> Generator<(Float, ToSciOptions)> {
    Generator::new(
        &exhaustive_float_to_sci_options_pair_gen_var_1,
        &random_float_to_sci_options_pair_gen_var_1,
        &special_random_float_to_sci_options_pair_gen_var_1,
    )
}

// The same as var 1, but over extreme `Float`s. `float_to_sci_options_valid` rejects an extreme
// exponent paired with `Scale` or `Complete` sizing, since writing every digit of such a value
// would take hundreds of millions of them, so what survives is `Precision` sizing.
pub fn float_to_sci_options_pair_gen_var_2() -> Generator<(Float, ToSciOptions)> {
    Generator::new(
        &exhaustive_float_to_sci_options_pair_gen_var_2,
        &random_float_to_sci_options_pair_gen_var_2,
        &special_random_float_to_sci_options_pair_gen_var_2,
    )
}

// -- (Integer, PrimitiveUnsigned, RoundingMode) --

// vars 1 and 2 are in malachite-nz.

// All `(Integer, u64, RoundingMode)` that are valid inputs to `Float::from_integer_prec_round`.
pub fn integer_unsigned_rounding_mode_triple_gen_var_3() -> Generator<(Integer, u64, RoundingMode)>
{
    Generator::new(
        &exhaustive_integer_unsigned_rounding_mode_triple_gen_var_3,
        &random_integer_unsigned_rounding_mode_triple_gen_var_3,
        &special_random_integer_unsigned_rounding_mode_triple_gen_var_3,
    )
}

// All `(Integer, u64, RoundingMode)` that are valid inputs to `Float::from_integer_prec_round`,
// excluding those with `Exact`.
pub fn integer_unsigned_rounding_mode_triple_gen_var_4() -> Generator<(Integer, u64, RoundingMode)>
{
    Generator::new(
        &exhaustive_integer_unsigned_rounding_mode_triple_gen_var_4,
        &random_integer_unsigned_rounding_mode_triple_gen_var_4,
        &special_random_integer_unsigned_rounding_mode_triple_gen_var_4,
    )
}

// var 5 is in malachite-nz.

// -- (PrimitiveFloat, PrimitiveUnsigned, RoundingMode) --

// vars 1 through 2 are in malachite-base.

// All `(T, u64, RoundingMode)` that are valid inputs to `from_primitive_float_prec_round`.
pub fn primitive_float_unsigned_rounding_mode_triple_gen_var_3<T: PrimitiveFloat>()
-> Generator<(T, u64, RoundingMode)>
where
    Float: From<T>,
{
    Generator::new(
        &exhaustive_primitive_float_unsigned_rounding_mode_triple_gen_var_3,
        &random_primitive_float_unsigned_rounding_mode_triple_gen_var_3,
        &special_random_primitive_float_unsigned_rounding_mode_triple_gen_var_3,
    )
}

// All `(T, u64, RoundingMode)` that are valid inputs to `from_primitive_float_prec_round`, except
// for those including `Exact`.
pub fn primitive_float_unsigned_rounding_mode_triple_gen_var_4<T: PrimitiveFloat>()
-> Generator<(T, u64, RoundingMode)>
where
    Float: From<T>,
{
    Generator::new(
        &exhaustive_primitive_float_unsigned_rounding_mode_triple_gen_var_4,
        &random_primitive_float_unsigned_rounding_mode_triple_gen_var_4,
        &special_random_primitive_float_unsigned_rounding_mode_triple_gen_var_4,
    )
}

// -- (Natural, PrimitiveUnsigned, RoundingMode) --

// var 1 is in malachite-nz

// All `(Natural, u64, RoundingMode)` that are valid inputs to `Float::from_natural_prec_round`.
pub fn natural_unsigned_rounding_mode_triple_gen_var_2() -> Generator<(Natural, u64, RoundingMode)>
{
    Generator::new(
        &exhaustive_natural_unsigned_rounding_mode_triple_gen_var_2,
        &random_natural_unsigned_rounding_mode_triple_gen_var_2,
        &special_random_natural_unsigned_rounding_mode_triple_gen_var_2,
    )
}

// All `(Natural, u64, RoundingMode)` that are valid inputs to `Float::from_natural_prec_round`,
// excluding those with `Exact`.
pub fn natural_unsigned_rounding_mode_triple_gen_var_3() -> Generator<(Natural, u64, RoundingMode)>
{
    Generator::new(
        &exhaustive_natural_unsigned_rounding_mode_triple_gen_var_3,
        &random_natural_unsigned_rounding_mode_triple_gen_var_3,
        &special_random_natural_unsigned_rounding_mode_triple_gen_var_3,
    )
}

// -- (PrimitiveSigned, PrimitiveUnsigned, RoundingMode) --

// vars 1 through 2 are in malachite-base.

// All `(T, u64, RoundingMode)` that are valid inputs to `Float::from_signed_prec_round`.
pub fn signed_unsigned_rounding_mode_triple_gen_var_3<T: PrimitiveSigned>()
-> Generator<(T, u64, RoundingMode)> {
    Generator::new(
        &exhaustive_signed_unsigned_rounding_mode_triple_gen_var_3,
        &random_signed_unsigned_rounding_mode_triple_gen_var_1,
        &special_random_signed_unsigned_rounding_mode_triple_gen_var_3,
    )
}

// All `(T, u64, RoundingMode)` that are valid inputs to `Float::from_signed_prec_round`, excluding
// those with `Exact`.
pub fn signed_unsigned_rounding_mode_triple_gen_var_4<T: PrimitiveSigned>()
-> Generator<(T, u64, RoundingMode)> {
    Generator::new(
        &exhaustive_signed_unsigned_rounding_mode_triple_gen_var_4,
        &random_signed_unsigned_rounding_mode_triple_gen_var_2,
        &special_random_signed_unsigned_rounding_mode_triple_gen_var_4,
    )
}

// All `(i64, u64, RoundingMode)` that are valid inputs to `Float::power_of_2_prec_round`, where the
// `u64` is small.
pub fn signed_unsigned_rounding_mode_triple_gen_var_5() -> Generator<(i64, u64, RoundingMode)> {
    Generator::new_no_special(
        &exhaustive_signed_unsigned_rounding_mode_triple_gen_var_5,
        &random_signed_unsigned_rounding_mode_triple_gen_var_3,
    )
}

// All `(i64, u64, RoundingMode)` that are valid inputs to `Float::power_of_2_prec_round`.
pub fn signed_unsigned_rounding_mode_triple_gen_var_6() -> Generator<(i64, u64, RoundingMode)> {
    Generator::new(
        &exhaustive_signed_unsigned_rounding_mode_triple_gen_var_5,
        &random_signed_unsigned_rounding_mode_triple_gen_var_4,
        &special_random_signed_unsigned_rounding_mode_triple_gen_var_5,
    )
}

// -- (PrimitiveUnsigned, PrimitiveUnsigned) --

// vars 1 through 50 are in malachite-base and malachite-nz.

// All `(base, prec)` pairs with `base` in `[2, 62]` and `prec` positive: the inputs of
// `get_str_digit_count`.
pub fn unsigned_pair_gen_var_51() -> Generator<(u64, u64)> {
    Generator::new(
        &exhaustive_unsigned_pair_gen_var_51,
        &random_unsigned_pair_gen_var_51,
        &special_random_unsigned_pair_gen_var_51,
    )
}

// All `(base, prec, RoundingMode)` triples with `base` in `[2, 62]`, `prec` positive, and the
// rounding mode not `Exact`: the inputs of the digit-sequence constants.
pub fn unsigned_unsigned_rounding_mode_triple_gen_var_10() -> Generator<(u64, u64, RoundingMode)> {
    Generator::new(
        &exhaustive_unsigned_unsigned_rounding_mode_triple_gen_var_10,
        &random_unsigned_unsigned_rounding_mode_triple_gen_var_10,
        &special_random_unsigned_unsigned_rounding_mode_triple_gen_var_10,
    )
}

// -- (PrimitiveUnsigned, PrimitiveUnsigned, RoundingMode) --

// vars 1 through 4 are in malachite-base.

// All `(T, u64, RoundingMode)` that are valid inputs to `Float::from_unsigned_prec_round`
pub fn unsigned_unsigned_rounding_mode_triple_gen_var_5<T: PrimitiveUnsigned>()
-> Generator<(T, u64, RoundingMode)> {
    Generator::new(
        &exhaustive_unsigned_unsigned_rounding_mode_triple_gen_var_6,
        &random_unsigned_unsigned_rounding_mode_triple_gen_var_3,
        &special_random_unsigned_unsigned_rounding_mode_triple_gen_var_5,
    )
}

// All `(n, prec, RoundingMode)` where `Exact` is only used when n is 0 or 1; valid for both
// `Float::ln_unsigned_prec_round` and `Float::sqrt_unsigned_prec_round`.
pub fn unsigned_unsigned_rounding_mode_triple_gen_var_8<T: PrimitiveUnsigned>()
-> Generator<(T, u64, RoundingMode)> {
    Generator::new(
        &exhaustive_unsigned_unsigned_rounding_mode_triple_gen_var_8,
        &random_unsigned_unsigned_rounding_mode_triple_gen_var_5,
        &special_random_unsigned_unsigned_rounding_mode_triple_gen_var_7,
    )
}

// All `(T, u64, RoundingMode)` that are valid inputs to `Float::from_unsigned_prec_round`,
// excluding those with `Exact`.
pub fn unsigned_unsigned_rounding_mode_triple_gen_var_6<T: PrimitiveUnsigned>()
-> Generator<(T, u64, RoundingMode)> {
    Generator::new(
        &exhaustive_unsigned_unsigned_rounding_mode_triple_gen_var_7,
        &random_unsigned_unsigned_rounding_mode_triple_gen_var_4,
        &special_random_unsigned_unsigned_rounding_mode_triple_gen_var_6,
    )
}

// -- (Rational, PrimitiveUnsigned, RoundingMode) --

// All `(Rational, u64, RoundingMode)` that are valid inputs to `Float::from_rational_prec_round`.
type GT3 = Generator<(Rational, u64, RoundingMode)>;
pub fn rational_unsigned_rounding_mode_triple_gen_var_1() -> GT3 {
    Generator::new(
        &exhaustive_rational_unsigned_rounding_mode_triple_gen_var_1,
        &random_rational_unsigned_rounding_mode_triple_gen_var_1,
        &special_random_rational_unsigned_rounding_mode_triple_gen_var_2,
    )
}

// All `(Rational, u64, RoundingMode)` that are valid inputs to `Float::from_rational_prec_round`,
// excluding those with `Exact`.
pub fn rational_unsigned_rounding_mode_triple_gen_var_2() -> GT3 {
    Generator::new(
        &exhaustive_rational_unsigned_rounding_mode_triple_gen_var_2,
        &random_rational_unsigned_rounding_mode_triple_gen_var_2,
        &special_random_rational_unsigned_rounding_mode_triple_gen_var_3,
    )
}

// All `(Rational, u64, RoundingMode)` that are valid inputs to `Float::sqrt_rational_prec_round`.
pub fn rational_unsigned_rounding_mode_triple_gen_var_3() -> GT3 {
    Generator::new(
        &exhaustive_rational_unsigned_rounding_mode_triple_gen_var_3,
        &random_rational_unsigned_rounding_mode_triple_gen_var_3,
        &special_random_rational_unsigned_rounding_mode_triple_gen_var_4,
    )
}

// All `(Rational, u64, RoundingMode)` that are valid inputs to
// `Float::reciprocal_sqrt_rational_prec_round`.
pub fn rational_unsigned_rounding_mode_triple_gen_var_4() -> GT3 {
    Generator::new(
        &exhaustive_rational_unsigned_rounding_mode_triple_gen_var_4,
        &random_rational_unsigned_rounding_mode_triple_gen_var_4,
        &special_random_rational_unsigned_rounding_mode_triple_gen_var_5,
    )
}

// All `(Rational, u64, RoundingMode)` that are valid inputs to `Float::from_rational_prec_round`,
// and the `Rational` is non-negative.
pub fn rational_unsigned_rounding_mode_triple_gen_var_5() -> GT3 {
    Generator::new(
        &exhaustive_rational_unsigned_rounding_mode_triple_gen_var_5,
        &random_rational_unsigned_rounding_mode_triple_gen_var_5,
        &special_random_rational_unsigned_rounding_mode_triple_gen_var_6,
    )
}

// All `(Rational, u64, RoundingMode)` that are valid inputs to `Float::ln_rational_prec_round`.
pub fn rational_unsigned_rounding_mode_triple_gen_var_6() -> GT3 {
    Generator::new(
        &exhaustive_rational_unsigned_rounding_mode_triple_gen_var_6,
        &random_rational_unsigned_rounding_mode_triple_gen_var_6,
        &special_random_rational_unsigned_rounding_mode_triple_gen_var_7,
    )
}

// All `(Rational, u64, RoundingMode)` that are valid inputs to
// `Float::log_base_2_rational_prec_round`.
pub fn rational_unsigned_rounding_mode_triple_gen_var_7() -> GT3 {
    Generator::new(
        &exhaustive_rational_unsigned_rounding_mode_triple_gen_var_7,
        &random_rational_unsigned_rounding_mode_triple_gen_var_7,
        &special_random_rational_unsigned_rounding_mode_triple_gen_var_8,
    )
}

// All `(Rational, u64, RoundingMode)` that are valid inputs to
// `Float::log_base_10_rational_prec_round`.
pub fn rational_unsigned_rounding_mode_triple_gen_var_9() -> GT3 {
    Generator::new(
        &exhaustive_rational_unsigned_rounding_mode_triple_gen_var_9,
        &random_rational_unsigned_rounding_mode_triple_gen_var_9,
        &special_random_rational_unsigned_rounding_mode_triple_gen_var_9,
    )
}

// All `(Rational, u64, RoundingMode)` that are valid inputs to `Float::exp_rational_prec_round`,
// `Float::cos_rational_prec_round`, `Float::cosh_rational_prec_round`,
// `Float::sinh_rational_prec_round`, `Float::sinh_cosh_rational_prec_round`,
// `Float::tanh_rational_prec_round`, `Float::sech_rational_prec_round`,
// `Float::csch_rational_prec_round`, and `Float::coth_rational_prec_round`.
pub fn rational_unsigned_rounding_mode_triple_gen_var_10() -> GT3 {
    Generator::new(
        &exhaustive_rational_unsigned_rounding_mode_triple_gen_var_10,
        &random_rational_unsigned_rounding_mode_triple_gen_var_10,
        &special_random_rational_unsigned_rounding_mode_triple_gen_var_10,
    )
}

// All `(Rational, u64, RoundingMode)` that are valid inputs to `Float::acos_rational_prec_round`.
pub fn rational_unsigned_rounding_mode_triple_gen_var_11() -> GT3 {
    Generator::new(
        &exhaustive_rational_unsigned_rounding_mode_triple_gen_var_11,
        &random_rational_unsigned_rounding_mode_triple_gen_var_11,
        &special_random_rational_unsigned_rounding_mode_triple_gen_var_11,
    )
}

// All `(Rational, u64, RoundingMode)` that are valid inputs to `Float::asec_rational_prec_round`.
pub fn rational_unsigned_rounding_mode_triple_gen_var_12() -> GT3 {
    Generator::new(
        &exhaustive_rational_unsigned_rounding_mode_triple_gen_var_12,
        &random_rational_unsigned_rounding_mode_triple_gen_var_12,
        &special_random_rational_unsigned_rounding_mode_triple_gen_var_12,
    )
}

// -- (Rational, PrimitiveSigned, PrimitiveUnsigned, RoundingMode) --

// All `(Rational, i64, u64, RoundingMode)` that are valid inputs to
// `Float::log_base_power_of_2_rational_prec_round`.
pub fn rational_signed_unsigned_rounding_mode_quadruple_gen_var_1()
-> Generator<(Rational, i64, u64, RoundingMode)> {
    Generator::new(
        &exhaustive_rational_signed_unsigned_rounding_mode_quadruple_gen_var_1,
        &random_rational_signed_unsigned_rounding_mode_quadruple_gen_var_1,
        &special_random_rational_signed_unsigned_rounding_mode_quadruple_gen_var_1,
    )
}

// -- (Rational, PrimitiveUnsigned, PrimitiveUnsigned, RoundingMode) --

// All `(Rational, u64, u64, RoundingMode)` that are valid inputs to
// `Float::log_base_rational_prec_round`.
pub fn rational_unsigned_unsigned_rounding_mode_quadruple_gen_var_1()
-> Generator<(Rational, u64, u64, RoundingMode)> {
    Generator::new(
        &exhaustive_rational_unsigned_unsigned_rounding_mode_quadruple_gen_var_1,
        &random_rational_unsigned_unsigned_rounding_mode_quadruple_gen_var_1,
        &special_random_rational_unsigned_unsigned_rounding_mode_quadruple_gen_var_1,
    )
}

// Like `rational_unsigned_unsigned_rounding_mode_quadruple_gen_var_1`, but with x > 0, so that the
// logarithm is a real number.
pub fn rational_unsigned_unsigned_rounding_mode_quadruple_gen_var_12()
-> Generator<(Rational, u64, u64, RoundingMode)> {
    Generator::new(
        &|| {
            let xs = exhaustive_rational_unsigned_unsigned_rounding_mode_quadruple_gen_var_1();
            Box::new(xs.filter(|(x, _, _, _)| *x > 0u32))
        },
        &|config| {
            let xs = random_rational_unsigned_unsigned_rounding_mode_quadruple_gen_var_1(config);
            Box::new(xs.filter(|(x, _, _, _)| *x > 0u32))
        },
        &|config| {
            let xs =
                special_random_rational_unsigned_unsigned_rounding_mode_quadruple_gen_var_1(config);
            Box::new(xs.filter(|(x, _, _, _)| *x > 0u32))
        },
    )
}

// All `(Rational, u64, u64, RoundingMode)` (exponent, base, prec, rm) valid for
// `Float::unsigned_pow_rational_prec_round`.
pub fn rational_unsigned_unsigned_rounding_mode_quadruple_gen_var_2()
-> Generator<(Rational, u64, u64, RoundingMode)> {
    Generator::new(
        &exhaustive_rational_unsigned_unsigned_rounding_mode_quadruple_gen_var_2,
        &random_rational_unsigned_unsigned_rounding_mode_quadruple_gen_var_2,
        &special_random_rational_unsigned_unsigned_rounding_mode_quadruple_gen_var_2,
    )
}

// All `(Rational, u64, u64, RoundingMode)` (exponent, base, prec, rm) valid for
// `Float::unsigned_pow_x_minus_1_rational_prec_round`.
pub fn rational_unsigned_unsigned_rounding_mode_quadruple_gen_var_17()
-> Generator<(Rational, u64, u64, RoundingMode)> {
    Generator::new(
        &exhaustive_rational_unsigned_unsigned_rounding_mode_quadruple_gen_var_17,
        &random_rational_unsigned_unsigned_rounding_mode_quadruple_gen_var_17,
        &special_random_rational_unsigned_unsigned_rounding_mode_quadruple_gen_var_17,
    )
}

// -- (Rational, Rational, PrimitiveUnsigned, RoundingMode) --

// All `(Rational, Rational, u64, RoundingMode)` that are valid inputs to
// `Float::agm_rational_prec_round`.
pub fn rational_rational_unsigned_rounding_mode_quadruple_gen_var_1()
-> Generator<(Rational, Rational, u64, RoundingMode)> {
    Generator::new(
        &exhaustive_rational_rational_unsigned_rounding_mode_quadruple_gen_var_1,
        &random_rational_rational_unsigned_rounding_mode_quadruple_gen_var_1,
        &special_random_rational_rational_unsigned_rounding_mode_quadruple_gen_var_1,
    )
}

// All `(Rational, Rational, u64, RoundingMode)` that are valid inputs to
// `Float::hypot_rational_prec_round`.
pub fn rational_rational_unsigned_rounding_mode_quadruple_gen_var_6()
-> Generator<(Rational, Rational, u64, RoundingMode)> {
    Generator::new(
        &exhaustive_rational_rational_unsigned_rounding_mode_quadruple_gen_var_6,
        &random_rational_rational_unsigned_rounding_mode_quadruple_gen_var_6,
        &special_random_rational_rational_unsigned_rounding_mode_quadruple_gen_var_6,
    )
}

// All `(Rational, Rational, u64, RoundingMode)` that are valid inputs to
// `Float::log_base_rational_rational_base_prec_round`.
pub fn rational_rational_unsigned_rounding_mode_quadruple_gen_var_2()
-> Generator<(Rational, Rational, u64, RoundingMode)> {
    Generator::new(
        &exhaustive_rational_rational_unsigned_rounding_mode_quadruple_gen_var_2,
        &random_rational_rational_unsigned_rounding_mode_quadruple_gen_var_2,
        &special_random_rational_rational_unsigned_rounding_mode_quadruple_gen_var_2,
    )
}

// Like `rational_rational_unsigned_rounding_mode_quadruple_gen_var_2`, but with x > 0, so that the
// logarithm is a real number.
pub fn rational_rational_unsigned_rounding_mode_quadruple_gen_var_5()
-> Generator<(Rational, Rational, u64, RoundingMode)> {
    Generator::new(
        &|| {
            let xs = exhaustive_rational_rational_unsigned_rounding_mode_quadruple_gen_var_2();
            Box::new(xs.filter(|(x, _, _, _)| *x > 0u32))
        },
        &|config| {
            let xs = random_rational_rational_unsigned_rounding_mode_quadruple_gen_var_2(config);
            Box::new(xs.filter(|(x, _, _, _)| *x > 0u32))
        },
        &|config| {
            let xs =
                special_random_rational_rational_unsigned_rounding_mode_quadruple_gen_var_2(config);
            Box::new(xs.filter(|(x, _, _, _)| *x > 0u32))
        },
    )
}

pub fn rational_rational_unsigned_rounding_mode_quadruple_gen_var_3()
-> Generator<(Rational, Rational, u64, RoundingMode)> {
    Generator::new(
        &exhaustive_rational_rational_unsigned_rounding_mode_quadruple_gen_var_3,
        &random_rational_rational_unsigned_rounding_mode_quadruple_gen_var_3,
        &special_random_rational_rational_unsigned_rounding_mode_quadruple_gen_var_3,
    )
}

// All `(Rational, Rational, u64, RoundingMode)` that are valid inputs to
// `Float::atan2_rational_prec_round`.
pub fn rational_rational_unsigned_rounding_mode_quadruple_gen_var_4()
-> Generator<(Rational, Rational, u64, RoundingMode)> {
    Generator::new(
        &exhaustive_rational_rational_unsigned_rounding_mode_quadruple_gen_var_4,
        &random_rational_rational_unsigned_rounding_mode_quadruple_gen_var_4,
        &special_random_rational_rational_unsigned_rounding_mode_quadruple_gen_var_4,
    )
}

// -- (Rational, Float, PrimitiveUnsigned, RoundingMode) --

// All `(Rational, Float, u64, RoundingMode)` that are valid inputs to
// `Float::log_base_rational_float_base_prec_round` (var_2 over extreme `Float` bases).
pub fn rational_float_unsigned_rounding_mode_quadruple_gen_var_1()
-> Generator<(Rational, Float, u64, RoundingMode)> {
    Generator::new(
        &exhaustive_rational_float_unsigned_rounding_mode_quadruple_gen_var_1,
        &random_rational_float_unsigned_rounding_mode_quadruple_gen_var_1,
        &special_random_rational_float_unsigned_rounding_mode_quadruple_gen_var_1,
    )
}

pub fn rational_float_unsigned_rounding_mode_quadruple_gen_var_2()
-> Generator<(Rational, Float, u64, RoundingMode)> {
    Generator::new(
        &exhaustive_rational_float_unsigned_rounding_mode_quadruple_gen_var_2,
        &random_rational_float_unsigned_rounding_mode_quadruple_gen_var_2,
        &special_random_rational_float_unsigned_rounding_mode_quadruple_gen_var_2,
    )
}

// -- (Rational, RoundingMode) --

// vars 1 through 5 are in malachite-q.

// All `(Rational, u64, RoundingMode)` that are valid inputs to `Float::from_rational_prec_round`,
// with precision fixed at 1.
pub fn rational_rounding_mode_pair_gen_var_6() -> Generator<(Rational, RoundingMode)> {
    Generator::new(
        &exhaustive_rational_rounding_mode_pair_gen_var_6,
        &random_rational_rounding_mode_pair_gen_var_6,
        &special_random_rational_rounding_mode_pair_gen_var_6,
    )
}

// All valid `(Float, base, m, RoundingMode)` inputs for `get_str`: base in -36..=-2 or 2..=62, m in
// 0..=20, and (since `get_str` panics on `Exact` for values it cannot represent exactly) `Exact`
// only paired with exactly-representable values.
pub fn float_signed_unsigned_rounding_mode_quadruple_gen_var_9()
-> Generator<(Float, i64, usize, RoundingMode)> {
    Generator::new(
        &exhaustive_float_signed_unsigned_rounding_mode_quadruple_gen_var_9,
        &random_float_signed_unsigned_rounding_mode_quadruple_gen_var_9,
        &special_random_float_signed_unsigned_rounding_mode_quadruple_gen_var_9,
    )
}

// The same as var 9, but over extreme `Float`s: `get_str` has to scale by a power of the base as
// large as the exponent, which is where that scaling works hardest.
pub fn float_signed_unsigned_rounding_mode_quadruple_gen_var_15()
-> Generator<(Float, i64, usize, RoundingMode)> {
    Generator::new(
        &exhaustive_float_signed_unsigned_rounding_mode_quadruple_gen_var_15,
        &random_float_signed_unsigned_rounding_mode_quadruple_gen_var_15,
        &special_random_float_signed_unsigned_rounding_mode_quadruple_gen_var_15,
    )
}

// All `(Float, base, m, RoundingMode)` inputs for `get_str` that rug's `to_sign_string_exp_round`
// also accepts: base in 2..=36 (rug supports neither negative bases nor bases above 36) and
// rounding mode not `Exact`.
pub fn float_signed_unsigned_rounding_mode_quadruple_gen_var_10()
-> Generator<(Float, i64, usize, RoundingMode)> {
    Generator::new(
        &exhaustive_float_signed_unsigned_rounding_mode_quadruple_gen_var_10,
        &random_float_signed_unsigned_rounding_mode_quadruple_gen_var_10,
        &special_random_float_signed_unsigned_rounding_mode_quadruple_gen_var_10,
    )
}

// The same as var 10, but over extreme `Float`s, so that the rug cross-check applies to them too.
// rug's exponent range is `Float`'s, so it is a faithful oracle there.
pub fn float_signed_unsigned_rounding_mode_quadruple_gen_var_16()
-> Generator<(Float, i64, usize, RoundingMode)> {
    Generator::new(
        &exhaustive_float_signed_unsigned_rounding_mode_quadruple_gen_var_16,
        &random_float_signed_unsigned_rounding_mode_quadruple_gen_var_16,
        &special_random_float_signed_unsigned_rounding_mode_quadruple_gen_var_16,
    )
}

pub fn float_signed_unsigned_rounding_mode_quadruple_gen_var_10_rm() -> Generator<(
    (rug::Float, i64, usize, rug::float::Round),
    (Float, i64, usize, RoundingMode),
)> {
    Generator::new(
        &|| {
            float_t_u_rounding_mode_quadruple_rm(
                exhaustive_float_signed_unsigned_rounding_mode_quadruple_gen_var_10(),
            )
        },
        &|config| {
            float_t_u_rounding_mode_quadruple_rm(
                random_float_signed_unsigned_rounding_mode_quadruple_gen_var_10(config),
            )
        },
        &|config| {
            float_t_u_rounding_mode_quadruple_rm(
                special_random_float_signed_unsigned_rounding_mode_quadruple_gen_var_10(config),
            )
        },
    )
}

pub mod common;
pub mod exhaustive;
pub mod random;
pub mod special_random;

// All `(Float, u64, RoundingMode)` that are valid inputs to `Float.exp_prec_round`.
pub fn float_unsigned_rounding_mode_triple_gen_var_36() -> Generator<(Float, u64, RoundingMode)> {
    Generator::new(
        &exhaustive_float_unsigned_rounding_mode_triple_gen_var_36,
        &random_float_unsigned_rounding_mode_triple_gen_var_36,
        &special_random_float_unsigned_rounding_mode_triple_gen_var_36,
    )
}

// All `(Float, u64, RoundingMode)` where the `Float` is in (0, 1], that are valid inputs to
// `Float.asech_prec_round`.
pub fn float_unsigned_rounding_mode_triple_gen_var_54() -> Generator<(Float, u64, RoundingMode)> {
    Generator::new(
        &exhaustive_float_unsigned_rounding_mode_triple_gen_var_54,
        &random_float_unsigned_rounding_mode_triple_gen_var_54,
        &special_random_float_unsigned_rounding_mode_triple_gen_var_54,
    )
}

// All `(Float, u64, RoundingMode)` where the `Float` is finite with absolute value at least 1, that
// are valid inputs to `Float.acoth_prec_round`.
pub fn float_unsigned_rounding_mode_triple_gen_var_55() -> Generator<(Float, u64, RoundingMode)> {
    Generator::new(
        &exhaustive_float_unsigned_rounding_mode_triple_gen_var_55,
        &random_float_unsigned_rounding_mode_triple_gen_var_55,
        &special_random_float_unsigned_rounding_mode_triple_gen_var_55,
    )
}

// All `(Float, u64, RoundingMode)` that are valid inputs to `Float.acos_prec_round`.
pub fn float_unsigned_rounding_mode_triple_gen_var_42() -> Generator<(Float, u64, RoundingMode)> {
    Generator::new(
        &exhaustive_float_unsigned_rounding_mode_triple_gen_var_42,
        &random_float_unsigned_rounding_mode_triple_gen_var_42,
        &special_random_float_unsigned_rounding_mode_triple_gen_var_42,
    )
}

// All `(Float, u64, RoundingMode)` that are valid inputs to `Float.asec_prec_round`.
pub fn float_unsigned_rounding_mode_triple_gen_var_45() -> Generator<(Float, u64, RoundingMode)> {
    Generator::new(
        &exhaustive_float_unsigned_rounding_mode_triple_gen_var_45,
        &random_float_unsigned_rounding_mode_triple_gen_var_45,
        &special_random_float_unsigned_rounding_mode_triple_gen_var_45,
    )
}

// As `..._var_45`, but the `Float` may have an extreme exponent.
pub fn float_unsigned_rounding_mode_triple_gen_var_46() -> Generator<(Float, u64, RoundingMode)> {
    Generator::new(
        &exhaustive_float_unsigned_rounding_mode_triple_gen_var_46,
        &random_float_unsigned_rounding_mode_triple_gen_var_46,
        &special_random_float_unsigned_rounding_mode_triple_gen_var_46,
    )
}

// As `..._var_42`, but the `Float` may have an extreme exponent.
pub fn float_unsigned_rounding_mode_triple_gen_var_43() -> Generator<(Float, u64, RoundingMode)> {
    Generator::new(
        &exhaustive_float_unsigned_rounding_mode_triple_gen_var_43,
        &random_float_unsigned_rounding_mode_triple_gen_var_43,
        &special_random_float_unsigned_rounding_mode_triple_gen_var_43,
    )
}

// All `(Float, i64, u64, RoundingMode)` that are valid inputs to `Float::pow_s_prec_round`.
pub fn float_signed_unsigned_rounding_mode_quadruple_gen_var_11()
-> Generator<(Float, i64, u64, RoundingMode)> {
    Generator::new(
        &exhaustive_float_signed_unsigned_rounding_mode_quadruple_gen_var_11,
        &random_float_signed_unsigned_rounding_mode_quadruple_gen_var_11,
        &special_random_float_signed_unsigned_rounding_mode_quadruple_gen_var_11,
    )
}

// As `..._var_11`, but the `Float` may have an extreme exponent.
pub fn float_signed_unsigned_rounding_mode_quadruple_gen_var_12()
-> Generator<(Float, i64, u64, RoundingMode)> {
    Generator::new(
        &exhaustive_float_signed_unsigned_rounding_mode_quadruple_gen_var_12,
        &random_float_signed_unsigned_rounding_mode_quadruple_gen_var_12,
        &special_random_float_signed_unsigned_rounding_mode_quadruple_gen_var_12,
    )
}

pub fn float_unsigned_rounding_mode_triple_gen_var_36_rm() -> Generator<(
    (rug::Float, u64, rug::float::Round),
    (Float, u64, RoundingMode),
)> {
    Generator::new(
        &|| {
            float_t_rounding_mode_triple_rm(
                exhaustive_float_unsigned_rounding_mode_triple_gen_var_36(),
            )
        },
        &|config| {
            float_t_rounding_mode_triple_rm(random_float_unsigned_rounding_mode_triple_gen_var_36(
                config,
            ))
        },
        &|config| {
            float_t_rounding_mode_triple_rm(
                special_random_float_unsigned_rounding_mode_triple_gen_var_36(config),
            )
        },
    )
}

// All `(Float, RoundingMode)` that are valid inputs to `Float.exp_round`.
pub fn float_rounding_mode_pair_gen_var_47() -> Generator<(Float, RoundingMode)> {
    Generator::new(
        &exhaustive_float_rounding_mode_pair_gen_var_47,
        &random_float_rounding_mode_pair_gen_var_47,
        &special_random_float_rounding_mode_pair_gen_var_47,
    )
}

// All `(Float, RoundingMode)` that are valid inputs to `Float.acos_round`.
pub fn float_rounding_mode_pair_gen_var_49() -> Generator<(Float, RoundingMode)> {
    Generator::new(
        &exhaustive_float_rounding_mode_pair_gen_var_49,
        &random_float_rounding_mode_pair_gen_var_49,
        &special_random_float_rounding_mode_pair_gen_var_49,
    )
}

// All `(Float, RoundingMode)` that are valid inputs to `Float.asec_round`.
pub fn float_rounding_mode_pair_gen_var_50() -> Generator<(Float, RoundingMode)> {
    Generator::new(
        &exhaustive_float_rounding_mode_pair_gen_var_50,
        &random_float_rounding_mode_pair_gen_var_50,
        &special_random_float_rounding_mode_pair_gen_var_50,
    )
}

// All `(Float, u64, RoundingMode)` that are valid inputs to `Float.cbrt_prec_round`.
pub fn float_unsigned_rounding_mode_triple_gen_var_37() -> Generator<(Float, u64, RoundingMode)> {
    Generator::new(
        &exhaustive_float_unsigned_rounding_mode_triple_gen_var_37,
        &random_float_unsigned_rounding_mode_triple_gen_var_37,
        &special_random_float_unsigned_rounding_mode_triple_gen_var_37,
    )
}

// All `(Float, u64, RoundingMode)` that are valid inputs to `Float::cos_with_period_round`.
pub fn float_unsigned_rounding_mode_triple_gen_var_38() -> Generator<(Float, u64, RoundingMode)> {
    Generator::new(
        &exhaustive_float_unsigned_rounding_mode_triple_gen_var_38,
        &random_float_unsigned_rounding_mode_triple_gen_var_38,
        &special_random_float_unsigned_rounding_mode_triple_gen_var_38,
    )
}

// All `(Float, u64, RoundingMode)` that are valid inputs to `Float::sin_with_period_round`.
pub fn float_unsigned_rounding_mode_triple_gen_var_39() -> Generator<(Float, u64, RoundingMode)> {
    Generator::new(
        &exhaustive_float_unsigned_rounding_mode_triple_gen_var_39,
        &random_float_unsigned_rounding_mode_triple_gen_var_39,
        &special_random_float_unsigned_rounding_mode_triple_gen_var_39,
    )
}

// All `(Float, u64, RoundingMode)` that are valid inputs to `Float::atan_with_period_round`.
pub fn float_unsigned_rounding_mode_triple_gen_var_40() -> Generator<(Float, u64, RoundingMode)> {
    Generator::new(
        &exhaustive_float_unsigned_rounding_mode_triple_gen_var_40,
        &random_float_unsigned_rounding_mode_triple_gen_var_40,
        &special_random_float_unsigned_rounding_mode_triple_gen_var_40,
    )
}

// All `(Float, u64, RoundingMode)` that are valid inputs to `Float::asin_with_period_round`.
pub fn float_unsigned_rounding_mode_triple_gen_var_41() -> Generator<(Float, u64, RoundingMode)> {
    Generator::new(
        &exhaustive_float_unsigned_rounding_mode_triple_gen_var_41,
        &random_float_unsigned_rounding_mode_triple_gen_var_41,
        &special_random_float_unsigned_rounding_mode_triple_gen_var_41,
    )
}

// All `(Float, u64, RoundingMode)` that are valid inputs to `Float::acos_with_period_round`.
pub fn float_unsigned_rounding_mode_triple_gen_var_44() -> Generator<(Float, u64, RoundingMode)> {
    Generator::new(
        &exhaustive_float_unsigned_rounding_mode_triple_gen_var_44,
        &random_float_unsigned_rounding_mode_triple_gen_var_44,
        &special_random_float_unsigned_rounding_mode_triple_gen_var_44,
    )
}

// All `(Float, u64, RoundingMode)` that are valid inputs to `Float::asec_with_period_round`.
pub fn float_unsigned_rounding_mode_triple_gen_var_47() -> Generator<(Float, u64, RoundingMode)> {
    Generator::new(
        &exhaustive_float_unsigned_rounding_mode_triple_gen_var_47,
        &random_float_unsigned_rounding_mode_triple_gen_var_47,
        &special_random_float_unsigned_rounding_mode_triple_gen_var_47,
    )
}

// All `(Float, RoundingMode)` that are valid inputs to `Float.cbrt_round`.
pub fn float_rounding_mode_pair_gen_var_48() -> Generator<(Float, RoundingMode)> {
    Generator::new(
        &exhaustive_float_rounding_mode_pair_gen_var_48,
        &random_float_rounding_mode_pair_gen_var_48,
        &special_random_float_rounding_mode_pair_gen_var_48,
    )
}

pub fn float_rounding_mode_pair_gen_var_47_rm()
-> Generator<((rug::Float, rug::float::Round), (Float, RoundingMode))> {
    Generator::new(
        &|| float_rounding_mode_pair_rm(exhaustive_float_rounding_mode_pair_gen_var_47()),
        &|config| float_rounding_mode_pair_rm(random_float_rounding_mode_pair_gen_var_47(config)),
        &|config| {
            float_rounding_mode_pair_rm(special_random_float_rounding_mode_pair_gen_var_47(config))
        },
    )
}

// All `(Float, u64, u64, RoundingMode)` that are valid inputs to `Float::root_u_prec_round`.
pub fn float_unsigned_unsigned_rounding_mode_quadruple_gen_var_13()
-> Generator<(Float, u64, u64, RoundingMode)> {
    Generator::new(
        &exhaustive_float_unsigned_unsigned_rounding_mode_quadruple_gen_var_13,
        &random_float_unsigned_unsigned_rounding_mode_quadruple_gen_var_13,
        &special_random_float_unsigned_unsigned_rounding_mode_quadruple_gen_var_13,
    )
}

// As `..._var_13`, but the `Float` may have an extreme exponent.
pub fn float_unsigned_unsigned_rounding_mode_quadruple_gen_var_14()
-> Generator<(Float, u64, u64, RoundingMode)> {
    Generator::new(
        &exhaustive_float_unsigned_unsigned_rounding_mode_quadruple_gen_var_14,
        &random_float_unsigned_unsigned_rounding_mode_quadruple_gen_var_14,
        &special_random_float_unsigned_unsigned_rounding_mode_quadruple_gen_var_14,
    )
}

// All `(Float, u64, u64, RoundingMode)` that are valid inputs to
// `Float::cos_with_period_prec_round`.
pub fn float_unsigned_unsigned_rounding_mode_quadruple_gen_var_15()
-> Generator<(Float, u64, u64, RoundingMode)> {
    Generator::new(
        &exhaustive_float_unsigned_unsigned_rounding_mode_quadruple_gen_var_15,
        &random_float_unsigned_unsigned_rounding_mode_quadruple_gen_var_15,
        &special_random_float_unsigned_unsigned_rounding_mode_quadruple_gen_var_15,
    )
}

// All `(Float, u64, u64, RoundingMode)` that are valid inputs to
// `Float::sin_with_period_prec_round`.
pub fn float_unsigned_unsigned_rounding_mode_quadruple_gen_var_17()
-> Generator<(Float, u64, u64, RoundingMode)> {
    Generator::new(
        &exhaustive_float_unsigned_unsigned_rounding_mode_quadruple_gen_var_17,
        &random_float_unsigned_unsigned_rounding_mode_quadruple_gen_var_17,
        &special_random_float_unsigned_unsigned_rounding_mode_quadruple_gen_var_17,
    )
}

// As `..._var_15`, but the `Float` may have an extreme exponent.
pub fn float_unsigned_unsigned_rounding_mode_quadruple_gen_var_16()
-> Generator<(Float, u64, u64, RoundingMode)> {
    Generator::new(
        &exhaustive_float_unsigned_unsigned_rounding_mode_quadruple_gen_var_16,
        &random_float_unsigned_unsigned_rounding_mode_quadruple_gen_var_16,
        &special_random_float_unsigned_unsigned_rounding_mode_quadruple_gen_var_16,
    )
}

// As `..._var_17`, but the `Float` may have an extreme exponent.
pub fn float_unsigned_unsigned_rounding_mode_quadruple_gen_var_18()
-> Generator<(Float, u64, u64, RoundingMode)> {
    Generator::new(
        &exhaustive_float_unsigned_unsigned_rounding_mode_quadruple_gen_var_18,
        &random_float_unsigned_unsigned_rounding_mode_quadruple_gen_var_18,
        &special_random_float_unsigned_unsigned_rounding_mode_quadruple_gen_var_18,
    )
}

// All `(Float, u64, u64, RoundingMode)` that are valid inputs to
// `Float::atan_with_period_prec_round`.
pub fn float_unsigned_unsigned_rounding_mode_quadruple_gen_var_19()
-> Generator<(Float, u64, u64, RoundingMode)> {
    Generator::new(
        &exhaustive_float_unsigned_unsigned_rounding_mode_quadruple_gen_var_19,
        &random_float_unsigned_unsigned_rounding_mode_quadruple_gen_var_19,
        &special_random_float_unsigned_unsigned_rounding_mode_quadruple_gen_var_19,
    )
}

// As `..._var_19`, but the `Float` may have an extreme exponent.
pub fn float_unsigned_unsigned_rounding_mode_quadruple_gen_var_20()
-> Generator<(Float, u64, u64, RoundingMode)> {
    Generator::new(
        &exhaustive_float_unsigned_unsigned_rounding_mode_quadruple_gen_var_20,
        &random_float_unsigned_unsigned_rounding_mode_quadruple_gen_var_20,
        &special_random_float_unsigned_unsigned_rounding_mode_quadruple_gen_var_20,
    )
}

// All `(Float, u64, u64, RoundingMode)` that are valid inputs to
// `Float::asin_with_period_prec_round`.
pub fn float_unsigned_unsigned_rounding_mode_quadruple_gen_var_21()
-> Generator<(Float, u64, u64, RoundingMode)> {
    Generator::new(
        &exhaustive_float_unsigned_unsigned_rounding_mode_quadruple_gen_var_21,
        &random_float_unsigned_unsigned_rounding_mode_quadruple_gen_var_21,
        &special_random_float_unsigned_unsigned_rounding_mode_quadruple_gen_var_21,
    )
}

// All `(Float, u64, u64, RoundingMode)` that are valid inputs to
// `Float::acos_with_period_prec_round`.
pub fn float_unsigned_unsigned_rounding_mode_quadruple_gen_var_23()
-> Generator<(Float, u64, u64, RoundingMode)> {
    Generator::new(
        &exhaustive_float_unsigned_unsigned_rounding_mode_quadruple_gen_var_23,
        &random_float_unsigned_unsigned_rounding_mode_quadruple_gen_var_23,
        &special_random_float_unsigned_unsigned_rounding_mode_quadruple_gen_var_23,
    )
}

// All `(Float, u64, u64, RoundingMode)` that are valid inputs to
// `Float::asec_with_period_prec_round`.
pub fn float_unsigned_unsigned_rounding_mode_quadruple_gen_var_25()
-> Generator<(Float, u64, u64, RoundingMode)> {
    Generator::new(
        &exhaustive_float_unsigned_unsigned_rounding_mode_quadruple_gen_var_25,
        &random_float_unsigned_unsigned_rounding_mode_quadruple_gen_var_25,
        &special_random_float_unsigned_unsigned_rounding_mode_quadruple_gen_var_25,
    )
}

// As `..._var_25`, but the `Float` may have an extreme exponent.
pub fn float_unsigned_unsigned_rounding_mode_quadruple_gen_var_26()
-> Generator<(Float, u64, u64, RoundingMode)> {
    Generator::new(
        &exhaustive_float_unsigned_unsigned_rounding_mode_quadruple_gen_var_26,
        &random_float_unsigned_unsigned_rounding_mode_quadruple_gen_var_26,
        &special_random_float_unsigned_unsigned_rounding_mode_quadruple_gen_var_26,
    )
}

// As `..._var_23`, but the `Float` may have an extreme exponent.
pub fn float_unsigned_unsigned_rounding_mode_quadruple_gen_var_24()
-> Generator<(Float, u64, u64, RoundingMode)> {
    Generator::new(
        &exhaustive_float_unsigned_unsigned_rounding_mode_quadruple_gen_var_24,
        &random_float_unsigned_unsigned_rounding_mode_quadruple_gen_var_24,
        &special_random_float_unsigned_unsigned_rounding_mode_quadruple_gen_var_24,
    )
}

// As `..._var_21`, but the `Float` may have an extreme exponent.
pub fn float_unsigned_unsigned_rounding_mode_quadruple_gen_var_22()
-> Generator<(Float, u64, u64, RoundingMode)> {
    Generator::new(
        &exhaustive_float_unsigned_unsigned_rounding_mode_quadruple_gen_var_22,
        &random_float_unsigned_unsigned_rounding_mode_quadruple_gen_var_22,
        &special_random_float_unsigned_unsigned_rounding_mode_quadruple_gen_var_22,
    )
}

// All `(Float, i64, u64, RoundingMode)` that are valid inputs to `Float::root_s_prec_round`.
pub fn float_signed_unsigned_rounding_mode_quadruple_gen_var_13()
-> Generator<(Float, i64, u64, RoundingMode)> {
    Generator::new(
        &exhaustive_float_signed_unsigned_rounding_mode_quadruple_gen_var_13,
        &random_float_signed_unsigned_rounding_mode_quadruple_gen_var_13,
        &special_random_float_signed_unsigned_rounding_mode_quadruple_gen_var_13,
    )
}

// As `..._var_13`, but the `Float` may have an extreme exponent.
pub fn float_signed_unsigned_rounding_mode_quadruple_gen_var_14()
-> Generator<(Float, i64, u64, RoundingMode)> {
    Generator::new(
        &exhaustive_float_signed_unsigned_rounding_mode_quadruple_gen_var_14,
        &random_float_signed_unsigned_rounding_mode_quadruple_gen_var_14,
        &special_random_float_signed_unsigned_rounding_mode_quadruple_gen_var_14,
    )
}

// All `(Float, i64, u64, RoundingMode)` that are valid inputs to `Float::compound_prec_round`.
pub fn float_signed_unsigned_rounding_mode_quadruple_gen_var_17()
-> Generator<(Float, i64, u64, RoundingMode)> {
    Generator::new(
        &exhaustive_float_signed_unsigned_rounding_mode_quadruple_gen_var_17,
        &random_float_signed_unsigned_rounding_mode_quadruple_gen_var_17,
        &special_random_float_signed_unsigned_rounding_mode_quadruple_gen_var_17,
    )
}

// As `..._var_17`, but the tuples are paired with their rug equivalents, `Exact` is excluded, and
// the `i64` is restricted to values that fit in an `i32` (the type rug's `compound_i` takes).
pub fn float_signed_unsigned_rounding_mode_quadruple_gen_var_17_rm() -> Generator<(
    (rug::Float, i64, u64, rug::float::Round),
    (Float, i64, u64, RoundingMode),
)> {
    Generator::new(
        &|| {
            float_t_u_rounding_mode_quadruple_rm(Box::new(
                exhaustive_float_signed_unsigned_rounding_mode_quadruple_gen_var_17()
                    .filter(|&(_, n, _, _)| i32::convertible_from(n)),
            ))
        },
        &|config| {
            float_t_u_rounding_mode_quadruple_rm(Box::new(
                random_float_signed_unsigned_rounding_mode_quadruple_gen_var_17(config)
                    .filter(|&(_, n, _, _)| i32::convertible_from(n)),
            ))
        },
        &|config| {
            float_t_u_rounding_mode_quadruple_rm(Box::new(
                special_random_float_signed_unsigned_rounding_mode_quadruple_gen_var_17(config)
                    .filter(|&(_, n, _, _)| i32::convertible_from(n)),
            ))
        },
    )
}

// As `..._var_17`, but the `Float` may have an extreme exponent.
pub fn float_signed_unsigned_rounding_mode_quadruple_gen_var_18()
-> Generator<(Float, i64, u64, RoundingMode)> {
    Generator::new(
        &exhaustive_float_signed_unsigned_rounding_mode_quadruple_gen_var_18,
        &random_float_signed_unsigned_rounding_mode_quadruple_gen_var_18,
        &special_random_float_signed_unsigned_rounding_mode_quadruple_gen_var_18,
    )
}

// All `(Rational, u64, u64, RoundingMode)` that are valid inputs to
// `Float::root_u_rational_prec_round`.
pub fn rational_unsigned_unsigned_rounding_mode_quadruple_gen_var_3()
-> Generator<(Rational, u64, u64, RoundingMode)> {
    Generator::new(
        &exhaustive_rational_unsigned_unsigned_rounding_mode_quadruple_gen_var_3,
        &random_rational_unsigned_unsigned_rounding_mode_quadruple_gen_var_3,
        &special_random_rational_unsigned_unsigned_rounding_mode_quadruple_gen_var_3,
    )
}

// All `(Rational, u64, u64, RoundingMode)` that are valid inputs to
// `Float::cos_with_period_rational_prec_round`.
pub fn rational_unsigned_unsigned_rounding_mode_quadruple_gen_var_4()
-> Generator<(Rational, u64, u64, RoundingMode)> {
    Generator::new(
        &exhaustive_rational_unsigned_unsigned_rounding_mode_quadruple_gen_var_4,
        &random_rational_unsigned_unsigned_rounding_mode_quadruple_gen_var_4,
        &special_random_rational_unsigned_unsigned_rounding_mode_quadruple_gen_var_4,
    )
}

// All `(Rational, u64, u64, RoundingMode)` that are valid inputs to
// `Float::sin_with_period_rational_prec_round`.
pub fn rational_unsigned_unsigned_rounding_mode_quadruple_gen_var_5()
-> Generator<(Rational, u64, u64, RoundingMode)> {
    Generator::new(
        &exhaustive_rational_unsigned_unsigned_rounding_mode_quadruple_gen_var_5,
        &random_rational_unsigned_unsigned_rounding_mode_quadruple_gen_var_5,
        &special_random_rational_unsigned_unsigned_rounding_mode_quadruple_gen_var_5,
    )
}

// All `(Rational, u64, u64, RoundingMode)` that are valid inputs to
// `Float::atan_with_period_rational_prec_round`.
pub fn rational_unsigned_unsigned_rounding_mode_quadruple_gen_var_6()
-> Generator<(Rational, u64, u64, RoundingMode)> {
    Generator::new(
        &exhaustive_rational_unsigned_unsigned_rounding_mode_quadruple_gen_var_6,
        &random_rational_unsigned_unsigned_rounding_mode_quadruple_gen_var_6,
        &special_random_rational_unsigned_unsigned_rounding_mode_quadruple_gen_var_6,
    )
}

// All `(Rational, u64, u64, RoundingMode)` that are valid inputs to
// `Float::asin_with_period_rational_prec_round`.
pub fn rational_unsigned_unsigned_rounding_mode_quadruple_gen_var_7()
-> Generator<(Rational, u64, u64, RoundingMode)> {
    Generator::new(
        &exhaustive_rational_unsigned_unsigned_rounding_mode_quadruple_gen_var_7,
        &random_rational_unsigned_unsigned_rounding_mode_quadruple_gen_var_7,
        &special_random_rational_unsigned_unsigned_rounding_mode_quadruple_gen_var_7,
    )
}

// All `(Rational, u64, u64, RoundingMode)` that are valid inputs to
// `Float::acos_with_period_rational_prec_round`.
pub fn rational_unsigned_unsigned_rounding_mode_quadruple_gen_var_8()
-> Generator<(Rational, u64, u64, RoundingMode)> {
    Generator::new(
        &exhaustive_rational_unsigned_unsigned_rounding_mode_quadruple_gen_var_8,
        &random_rational_unsigned_unsigned_rounding_mode_quadruple_gen_var_8,
        &special_random_rational_unsigned_unsigned_rounding_mode_quadruple_gen_var_8,
    )
}

// All `(Rational, u64, u64, RoundingMode)` that are valid inputs to
// `Float::asec_with_period_rational_prec_round`.
pub fn rational_unsigned_unsigned_rounding_mode_quadruple_gen_var_9()
-> Generator<(Rational, u64, u64, RoundingMode)> {
    Generator::new(
        &exhaustive_rational_unsigned_unsigned_rounding_mode_quadruple_gen_var_9,
        &random_rational_unsigned_unsigned_rounding_mode_quadruple_gen_var_9,
        &special_random_rational_unsigned_unsigned_rounding_mode_quadruple_gen_var_9,
    )
}

// All `(Rational, i64, u64, RoundingMode)` that are valid inputs to
// `Float::root_s_rational_prec_round`.
pub fn rational_signed_unsigned_rounding_mode_quadruple_gen_var_2()
-> Generator<(Rational, i64, u64, RoundingMode)> {
    Generator::new(
        &exhaustive_rational_signed_unsigned_rounding_mode_quadruple_gen_var_2,
        &random_rational_signed_unsigned_rounding_mode_quadruple_gen_var_2,
        &special_random_rational_signed_unsigned_rounding_mode_quadruple_gen_var_2,
    )
}

// -- (String, PrimitiveUnsigned, PrimitiveUnsigned, RoundingMode) --

// All valid `(String, base, prec, RoundingMode)` inputs for `strtofr`: base 0 (detect it from the
// prefix) or in 2..=62, a string the whole of which parses, a positive precision, and (since
// `strtofr` panics on `Exact` for values it cannot represent exactly) `Exact` only paired with
// exactly-representable values.
pub fn string_unsigned_unsigned_rounding_mode_quadruple_gen_var_1()
-> Generator<(String, u8, u64, RoundingMode)> {
    Generator::new(
        &exhaustive_string_unsigned_unsigned_rounding_mode_quadruple_gen_var_1,
        &random_string_unsigned_unsigned_rounding_mode_quadruple_gen_var_1,
        &special_random_string_unsigned_unsigned_rounding_mode_quadruple_gen_var_1,
    )
}

// All `(String, base, prec, RoundingMode)` inputs for `strtofr` that rug's `parse_radix` also
// accepts: base in 2..=36 (rug supports no others), none of the syntax rug rejects (the `0x` and
// `0b` prefixes, `p` binary exponents, and the bare `nan` and `inf` spellings above base 10), and
// rounding mode not `Exact` (rug has no exact rounding mode).
pub fn string_unsigned_unsigned_rounding_mode_quadruple_gen_var_2()
-> Generator<(String, u8, u64, RoundingMode)> {
    Generator::new(
        &exhaustive_string_unsigned_unsigned_rounding_mode_quadruple_gen_var_2,
        &random_string_unsigned_unsigned_rounding_mode_quadruple_gen_var_2,
        &special_random_string_unsigned_unsigned_rounding_mode_quadruple_gen_var_2,
    )
}

// All `(String, base, prec, RoundingMode)` where the string is an arbitrary sequence of the
// characters that appear in `strtofr` input, so that most of them are invalid; for exercising the
// parser's rejection paths. The base, precision, and rounding-mode restrictions are those of
// `string_unsigned_unsigned_rounding_mode_quadruple_gen_var_1`.
pub fn string_unsigned_unsigned_rounding_mode_quadruple_gen_var_3()
-> Generator<(String, u8, u64, RoundingMode)> {
    Generator::new_no_special(
        &exhaustive_string_unsigned_unsigned_rounding_mode_quadruple_gen_var_3,
        &random_string_unsigned_unsigned_rounding_mode_quadruple_gen_var_3,
    )
}

// All `(String, base, prec, RoundingMode)` inputs for `strtofr` that rug also accepts, paired with
// the same input in the form rug's `parse_radix` and `complete_round` take.
pub fn string_unsigned_unsigned_rounding_mode_quadruple_gen_var_2_rm() -> Generator<(
    (String, i32, u32, rug::float::Round),
    (String, u8, u64, RoundingMode),
)> {
    Generator::new(
        &|| {
            string_u_u_rounding_mode_quadruple_rm(
                exhaustive_string_unsigned_unsigned_rounding_mode_quadruple_gen_var_2(),
            )
        },
        &|config| {
            string_u_u_rounding_mode_quadruple_rm(
                random_string_unsigned_unsigned_rounding_mode_quadruple_gen_var_2(config),
            )
        },
        &|config| {
            string_u_u_rounding_mode_quadruple_rm(
                special_random_string_unsigned_unsigned_rounding_mode_quadruple_gen_var_2(config),
            )
        },
    )
}

// -- (String, FromSciStringOptions, PrimitiveUnsigned) --

// All valid `(String, FromSciStringOptions, prec)` inputs for
// `Float::from_sci_string_with_options_prec`: a string the whole of which parses, a positive
// precision, and (since `Exact` panics on a value it cannot represent exactly) `Exact` only paired
// with exactly-representable values.
pub fn string_from_sci_string_options_unsigned_triple_gen_var_1()
-> Generator<(String, FromSciStringOptions, u64)> {
    Generator::new(
        &exhaustive_string_from_sci_string_options_unsigned_triple_gen_var_1,
        &random_string_from_sci_string_options_unsigned_triple_gen_var_1,
        &special_random_string_from_sci_string_options_unsigned_triple_gen_var_1,
    )
}

// All `(String, FromSciStringOptions, prec)` where the string is an arbitrary sequence of the
// characters that appear in scientific notation, so that most of them are invalid; for exercising
// the parser's rejection paths. The precision and rounding-mode restrictions are those of
// `string_from_sci_string_options_unsigned_triple_gen_var_1`.
pub fn string_from_sci_string_options_unsigned_triple_gen_var_2()
-> Generator<(String, FromSciStringOptions, u64)> {
    Generator::new_no_special(
        &exhaustive_string_from_sci_string_options_unsigned_triple_gen_var_2,
        &random_string_from_sci_string_options_unsigned_triple_gen_var_2,
    )
}

// All `(Float, u64, RoundingMode)` that are valid inputs to `Float.acsc_prec_round`.
pub fn float_unsigned_rounding_mode_triple_gen_var_48() -> Generator<(Float, u64, RoundingMode)> {
    Generator::new(
        &exhaustive_float_unsigned_rounding_mode_triple_gen_var_48,
        &random_float_unsigned_rounding_mode_triple_gen_var_48,
        &special_random_float_unsigned_rounding_mode_triple_gen_var_48,
    )
}

// As `..._var_48`, but the `Float` may have an extreme exponent.
pub fn float_unsigned_rounding_mode_triple_gen_var_49() -> Generator<(Float, u64, RoundingMode)> {
    Generator::new(
        &exhaustive_float_unsigned_rounding_mode_triple_gen_var_49,
        &random_float_unsigned_rounding_mode_triple_gen_var_49,
        &special_random_float_unsigned_rounding_mode_triple_gen_var_49,
    )
}

// All `(Float, RoundingMode)` that are valid inputs to `Float.acsc_round`.
pub fn float_rounding_mode_pair_gen_var_51() -> Generator<(Float, RoundingMode)> {
    Generator::new(
        &exhaustive_float_rounding_mode_pair_gen_var_51,
        &random_float_rounding_mode_pair_gen_var_51,
        &special_random_float_rounding_mode_pair_gen_var_51,
    )
}

// All `(Rational, u64, RoundingMode)` that are valid inputs to `Float::acsc_rational_prec_round`.
pub fn rational_unsigned_rounding_mode_triple_gen_var_13() -> GT3 {
    Generator::new(
        &exhaustive_rational_unsigned_rounding_mode_triple_gen_var_13,
        &random_rational_unsigned_rounding_mode_triple_gen_var_13,
        &special_random_rational_unsigned_rounding_mode_triple_gen_var_13,
    )
}

// All `(Float, u64, u64, RoundingMode)` that are valid inputs to
// `Float::acsc_with_period_prec_round`.
pub fn float_unsigned_unsigned_rounding_mode_quadruple_gen_var_27()
-> Generator<(Float, u64, u64, RoundingMode)> {
    Generator::new(
        &exhaustive_float_unsigned_unsigned_rounding_mode_quadruple_gen_var_27,
        &random_float_unsigned_unsigned_rounding_mode_quadruple_gen_var_27,
        &special_random_float_unsigned_unsigned_rounding_mode_quadruple_gen_var_27,
    )
}

// As `..._var_27`, but the `Float` may have an extreme exponent.
pub fn float_unsigned_unsigned_rounding_mode_quadruple_gen_var_28()
-> Generator<(Float, u64, u64, RoundingMode)> {
    Generator::new(
        &exhaustive_float_unsigned_unsigned_rounding_mode_quadruple_gen_var_28,
        &random_float_unsigned_unsigned_rounding_mode_quadruple_gen_var_28,
        &special_random_float_unsigned_unsigned_rounding_mode_quadruple_gen_var_28,
    )
}

// All `(Float, u64, RoundingMode)` that are valid inputs to `Float::acsc_with_period_round`.
pub fn float_unsigned_rounding_mode_triple_gen_var_50() -> Generator<(Float, u64, RoundingMode)> {
    Generator::new(
        &exhaustive_float_unsigned_rounding_mode_triple_gen_var_50,
        &random_float_unsigned_rounding_mode_triple_gen_var_50,
        &special_random_float_unsigned_rounding_mode_triple_gen_var_50,
    )
}

// All `(Rational, u64, u64, RoundingMode)` that are valid inputs to
// `Float::acsc_with_period_rational_prec_round`.
pub fn rational_unsigned_unsigned_rounding_mode_quadruple_gen_var_10()
-> Generator<(Rational, u64, u64, RoundingMode)> {
    Generator::new(
        &exhaustive_rational_unsigned_unsigned_rounding_mode_quadruple_gen_var_10,
        &random_rational_unsigned_unsigned_rounding_mode_quadruple_gen_var_10,
        &special_random_rational_unsigned_unsigned_rounding_mode_quadruple_gen_var_10,
    )
}

// All `(Float, u64, RoundingMode)` that are valid inputs to `Float.acot_prec_round`.
pub fn float_unsigned_rounding_mode_triple_gen_var_51() -> Generator<(Float, u64, RoundingMode)> {
    Generator::new(
        &exhaustive_float_unsigned_rounding_mode_triple_gen_var_51,
        &random_float_unsigned_rounding_mode_triple_gen_var_51,
        &special_random_float_unsigned_rounding_mode_triple_gen_var_51,
    )
}

// As `..._var_51`, but the `Float` may have an extreme exponent.
pub fn float_unsigned_rounding_mode_triple_gen_var_52() -> Generator<(Float, u64, RoundingMode)> {
    Generator::new(
        &exhaustive_float_unsigned_rounding_mode_triple_gen_var_52,
        &random_float_unsigned_rounding_mode_triple_gen_var_52,
        &special_random_float_unsigned_rounding_mode_triple_gen_var_52,
    )
}

// All `(Float, RoundingMode)` that are valid inputs to `Float.acot_round`.
pub fn float_rounding_mode_pair_gen_var_52() -> Generator<(Float, RoundingMode)> {
    Generator::new(
        &exhaustive_float_rounding_mode_pair_gen_var_52,
        &random_float_rounding_mode_pair_gen_var_52,
        &special_random_float_rounding_mode_pair_gen_var_52,
    )
}

// All `(Rational, u64, RoundingMode)` that are valid inputs to `Float::acot_rational_prec_round`.
pub fn rational_unsigned_rounding_mode_triple_gen_var_14() -> GT3 {
    Generator::new(
        &exhaustive_rational_unsigned_rounding_mode_triple_gen_var_14,
        &random_rational_unsigned_rounding_mode_triple_gen_var_14,
        &special_random_rational_unsigned_rounding_mode_triple_gen_var_14,
    )
}

// All `(Rational, u64, RoundingMode)` that are valid inputs to `Float::atanh_rational_prec_round`.
pub fn rational_unsigned_rounding_mode_triple_gen_var_16() -> GT3 {
    Generator::new(
        &exhaustive_rational_unsigned_rounding_mode_triple_gen_var_16,
        &random_rational_unsigned_rounding_mode_triple_gen_var_16,
        &special_random_rational_unsigned_rounding_mode_triple_gen_var_16,
    )
}

// All `(Rational, u64, RoundingMode)` that are valid inputs to `Float::acosh_rational_prec_round`,
// where the `Rational` is at least 1.
pub fn rational_unsigned_rounding_mode_triple_gen_var_15() -> GT3 {
    Generator::new(
        &exhaustive_rational_unsigned_rounding_mode_triple_gen_var_15,
        &random_rational_unsigned_rounding_mode_triple_gen_var_15,
        &special_random_rational_unsigned_rounding_mode_triple_gen_var_15,
    )
}

// All `(Rational, u64, RoundingMode)` that are valid inputs to `Float::acoth_rational_prec_round`,
// where the `Rational` has absolute value at least 1.
pub fn rational_unsigned_rounding_mode_triple_gen_var_18() -> GT3 {
    Generator::new(
        &exhaustive_rational_unsigned_rounding_mode_triple_gen_var_18,
        &random_rational_unsigned_rounding_mode_triple_gen_var_18,
        &special_random_rational_unsigned_rounding_mode_triple_gen_var_18,
    )
}

// All `(Rational, u64, RoundingMode)` that are valid inputs to
// `BigExponentFloat::exp_rational_prec_round`.
pub fn rational_unsigned_rounding_mode_triple_gen_var_19() -> GT3 {
    Generator::new(
        &exhaustive_rational_unsigned_rounding_mode_triple_gen_var_19,
        &random_rational_unsigned_rounding_mode_triple_gen_var_19,
        &special_random_rational_unsigned_rounding_mode_triple_gen_var_19,
    )
}

// All `(Rational, u64, RoundingMode)` that are valid inputs to
// `BigExponentFloat::exp_x_minus_1_rational_prec_round`.
pub fn rational_unsigned_rounding_mode_triple_gen_var_20() -> GT3 {
    Generator::new(
        &exhaustive_rational_unsigned_rounding_mode_triple_gen_var_20,
        &random_rational_unsigned_rounding_mode_triple_gen_var_20,
        &special_random_rational_unsigned_rounding_mode_triple_gen_var_20,
    )
}

// All `(Rational, u64, RoundingMode)` that are valid inputs to
// `BigExponentFloat::power_of_2_rational_prec_round`.
pub fn rational_unsigned_rounding_mode_triple_gen_var_21() -> GT3 {
    Generator::new(
        &exhaustive_rational_unsigned_rounding_mode_triple_gen_var_21,
        &random_rational_unsigned_rounding_mode_triple_gen_var_21,
        &special_random_rational_unsigned_rounding_mode_triple_gen_var_21,
    )
}

// All `(Rational, u64, RoundingMode)` that are valid inputs to
// `BigExponentFloat::power_of_2_x_minus_1_rational_prec_round`.
pub fn rational_unsigned_rounding_mode_triple_gen_var_22() -> GT3 {
    Generator::new(
        &exhaustive_rational_unsigned_rounding_mode_triple_gen_var_22,
        &random_rational_unsigned_rounding_mode_triple_gen_var_22,
        &special_random_rational_unsigned_rounding_mode_triple_gen_var_22,
    )
}

// All `(Rational, u64, RoundingMode)` that are valid inputs to
// `BigExponentFloat::power_of_10_rational_prec_round`.
pub fn rational_unsigned_rounding_mode_triple_gen_var_23() -> GT3 {
    Generator::new(
        &exhaustive_rational_unsigned_rounding_mode_triple_gen_var_23,
        &random_rational_unsigned_rounding_mode_triple_gen_var_23,
        &special_random_rational_unsigned_rounding_mode_triple_gen_var_23,
    )
}

// All `(Rational, u64, RoundingMode)` that are valid inputs to
// `BigExponentFloat::power_of_10_x_minus_1_rational_prec_round`.
pub fn rational_unsigned_rounding_mode_triple_gen_var_24() -> GT3 {
    Generator::new(
        &exhaustive_rational_unsigned_rounding_mode_triple_gen_var_24,
        &random_rational_unsigned_rounding_mode_triple_gen_var_24,
        &special_random_rational_unsigned_rounding_mode_triple_gen_var_24,
    )
}

// All `(Rational, u64, RoundingMode)` that are valid inputs to `Float::asech_rational_prec_round`,
// where the `Rational` is in (0, 1].
pub fn rational_unsigned_rounding_mode_triple_gen_var_17() -> GT3 {
    Generator::new(
        &exhaustive_rational_unsigned_rounding_mode_triple_gen_var_17,
        &random_rational_unsigned_rounding_mode_triple_gen_var_17,
        &special_random_rational_unsigned_rounding_mode_triple_gen_var_17,
    )
}

// All `(Float, u64, u64, RoundingMode)` that are valid inputs to
// `Float::acot_with_period_prec_round`.
pub fn float_unsigned_unsigned_rounding_mode_quadruple_gen_var_29()
-> Generator<(Float, u64, u64, RoundingMode)> {
    Generator::new(
        &exhaustive_float_unsigned_unsigned_rounding_mode_quadruple_gen_var_29,
        &random_float_unsigned_unsigned_rounding_mode_quadruple_gen_var_29,
        &special_random_float_unsigned_unsigned_rounding_mode_quadruple_gen_var_29,
    )
}

// As `..._var_29`, but the `Float` may have an extreme exponent.
pub fn float_unsigned_unsigned_rounding_mode_quadruple_gen_var_30()
-> Generator<(Float, u64, u64, RoundingMode)> {
    Generator::new(
        &exhaustive_float_unsigned_unsigned_rounding_mode_quadruple_gen_var_30,
        &random_float_unsigned_unsigned_rounding_mode_quadruple_gen_var_30,
        &special_random_float_unsigned_unsigned_rounding_mode_quadruple_gen_var_30,
    )
}

// All `(Float, u64, RoundingMode)` that are valid inputs to `Float::acot_with_period_round`.
pub fn float_unsigned_rounding_mode_triple_gen_var_53() -> Generator<(Float, u64, RoundingMode)> {
    Generator::new(
        &exhaustive_float_unsigned_rounding_mode_triple_gen_var_53,
        &random_float_unsigned_rounding_mode_triple_gen_var_53,
        &special_random_float_unsigned_rounding_mode_triple_gen_var_53,
    )
}

// All `(Rational, u64, u64, RoundingMode)` that are valid inputs to
// `Float::acot_with_period_rational_prec_round`.
pub fn rational_unsigned_unsigned_rounding_mode_quadruple_gen_var_11()
-> Generator<(Rational, u64, u64, RoundingMode)> {
    Generator::new(
        &exhaustive_rational_unsigned_unsigned_rounding_mode_quadruple_gen_var_11,
        &random_rational_unsigned_unsigned_rounding_mode_quadruple_gen_var_11,
        &special_random_rational_unsigned_unsigned_rounding_mode_quadruple_gen_var_11,
    )
}

// -- (Float, RoundingMode, u64, RoundingMode) and the round_to_integer inputs --

// All `(Float, u64, RoundingMode)` that are valid inputs to `Float.round_to_integer_prec_round`:
// the precision is positive and the `RoundingMode` is not `Exact`.
pub fn float_unsigned_rounding_mode_triple_gen_var_56() -> Generator<(Float, u64, RoundingMode)> {
    Generator::new(
        &exhaustive_float_unsigned_rounding_mode_triple_gen_var_56,
        &random_float_unsigned_rounding_mode_triple_gen_var_56,
        &special_random_float_unsigned_rounding_mode_triple_gen_var_56,
    )
}

// All `(Float, RoundingMode)` where the `RoundingMode` is not `Exact`: valid inputs to
// `Float.round_to_integer_round`.
pub fn float_rounding_mode_pair_gen_var_53() -> Generator<(Float, RoundingMode)> {
    Generator::new(
        &exhaustive_float_rounding_mode_pair_gen_var_53,
        &random_float_rounding_mode_pair_gen_var_53,
        &special_random_float_rounding_mode_pair_gen_var_53,
    )
}

// All `(Float, RoundingMode, u64, RoundingMode)` that are valid inputs to
// `Float.round_to_integer_then_prec_round`.
pub fn float_rounding_mode_unsigned_rounding_mode_quadruple_gen_var_1()
-> Generator<(Float, RoundingMode, u64, RoundingMode)> {
    Generator::new(
        &exhaustive_float_rounding_mode_unsigned_rounding_mode_quadruple_gen_var_1,
        &random_float_rounding_mode_unsigned_rounding_mode_quadruple_gen_var_1,
        &special_random_float_rounding_mode_unsigned_rounding_mode_quadruple_gen_var_1,
    )
}

// -- (Float, Rational, u64, RoundingMode) and (Float, Rational, RoundingMode) for agm --

// All `(Float, Rational, u64, RoundingMode)` that are valid inputs to
// `Float::agm_float_rational_prec_round`.
pub fn float_rational_unsigned_rounding_mode_quadruple_gen_var_25()
-> Generator<(Float, Rational, u64, RoundingMode)> {
    Generator::new(
        &exhaustive_float_rational_unsigned_rounding_mode_quadruple_gen_var_25,
        &random_float_rational_unsigned_rounding_mode_quadruple_gen_var_25,
        &special_random_float_rational_unsigned_rounding_mode_quadruple_gen_var_25,
    )
}

// All `(Float, Rational, u64, RoundingMode)` that are valid inputs to
// `Float::hypot_float_rational_prec_round`.
pub fn float_rational_unsigned_rounding_mode_quadruple_gen_var_27()
-> Generator<(Float, Rational, u64, RoundingMode)> {
    Generator::new(
        &exhaustive_float_rational_unsigned_rounding_mode_quadruple_gen_var_27,
        &random_float_rational_unsigned_rounding_mode_quadruple_gen_var_27,
        &special_random_float_rational_unsigned_rounding_mode_quadruple_gen_var_27,
    )
}

// All `(Float, Rational, u64, RoundingMode)` that are valid inputs to
// `Float::agm_float_rational_prec_round`, where the `Float` is extreme.
pub fn float_rational_unsigned_rounding_mode_quadruple_gen_var_26()
-> Generator<(Float, Rational, u64, RoundingMode)> {
    Generator::new(
        &exhaustive_float_rational_unsigned_rounding_mode_quadruple_gen_var_26,
        &random_float_rational_unsigned_rounding_mode_quadruple_gen_var_26,
        &special_random_float_rational_unsigned_rounding_mode_quadruple_gen_var_26,
    )
}

// All `(Float, Rational, u64, RoundingMode)` that are valid inputs to
// `Float::hypot_float_rational_prec_round`, where the `Float` is extreme.
pub fn float_rational_unsigned_rounding_mode_quadruple_gen_var_28()
-> Generator<(Float, Rational, u64, RoundingMode)> {
    Generator::new(
        &exhaustive_float_rational_unsigned_rounding_mode_quadruple_gen_var_28,
        &random_float_rational_unsigned_rounding_mode_quadruple_gen_var_28,
        &special_random_float_rational_unsigned_rounding_mode_quadruple_gen_var_28,
    )
}

// All `(Float, Rational, RoundingMode)` that are valid inputs to `Float::agm_float_rational_round`.
pub fn float_rational_rounding_mode_triple_gen_var_24() -> FRR {
    Generator::new(
        &exhaustive_float_rational_rounding_mode_triple_gen_var_24,
        &random_float_rational_rounding_mode_triple_gen_var_24,
        &special_random_float_rational_rounding_mode_triple_gen_var_24,
    )
}

// All `(Float, Rational, RoundingMode)` that are valid inputs to
// `Float::hypot_float_rational_round`.
pub fn float_rational_rounding_mode_triple_gen_var_25() -> FRR {
    Generator::new(
        &exhaustive_float_rational_rounding_mode_triple_gen_var_25,
        &random_float_rational_rounding_mode_triple_gen_var_25,
        &special_random_float_rational_rounding_mode_triple_gen_var_25,
    )
}

// -- BigExponentFloat fused operations, sums, products, and dot products --

pub fn big_exponent_float_big_exponent_float_big_exponent_float_unsigned_rounding_mode_quintuple_gen_var_1()
-> Generator<(
    BigExponentFloat,
    BigExponentFloat,
    BigExponentFloat,
    u64,
    RoundingMode,
)> {
    Generator::new(
        &exhaustive_big_exponent_float_big_exponent_float_big_exponent_float_unsigned_rounding_mode_quintuple_gen_var_1,
        &random_big_exponent_float_big_exponent_float_big_exponent_float_unsigned_rounding_mode_quintuple_gen_var_1,
        &special_random_big_exponent_float_big_exponent_float_big_exponent_float_unsigned_rounding_mode_quintuple_gen_var_1,
    )
}

pub fn big_exponent_float_big_exponent_float_big_exponent_float_unsigned_rounding_mode_quintuple_gen_var_2()
-> Generator<(
    BigExponentFloat,
    BigExponentFloat,
    BigExponentFloat,
    u64,
    RoundingMode,
)> {
    Generator::new(
        &exhaustive_big_exponent_float_big_exponent_float_big_exponent_float_unsigned_rounding_mode_quintuple_gen_var_2,
        &random_big_exponent_float_big_exponent_float_big_exponent_float_unsigned_rounding_mode_quintuple_gen_var_2,
        &special_random_big_exponent_float_big_exponent_float_big_exponent_float_unsigned_rounding_mode_quintuple_gen_var_2,
    )
}

pub fn big_exponent_float_big_exponent_float_big_exponent_float_unsigned_quadruple_gen_var_1()
-> Generator<(BigExponentFloat, BigExponentFloat, BigExponentFloat, u64)> {
    Generator::new(
        &exhaustive_big_exponent_float_big_exponent_float_big_exponent_float_unsigned_quadruple_gen_var_1,
        &random_big_exponent_float_big_exponent_float_big_exponent_float_unsigned_quadruple_gen_var_1,
        &special_random_big_exponent_float_big_exponent_float_big_exponent_float_unsigned_quadruple_gen_var_1,
    )
}

pub fn big_exponent_float_big_exponent_float_big_exponent_float_big_exponent_float_unsigned_rounding_mode_sextuple_gen_var_1()
-> Generator<(
    BigExponentFloat,
    BigExponentFloat,
    BigExponentFloat,
    BigExponentFloat,
    u64,
    RoundingMode,
)> {
    Generator::new(
        &exhaustive_big_exponent_float_big_exponent_float_big_exponent_float_big_exponent_float_unsigned_rounding_mode_sextuple_gen_var_1,
        &random_big_exponent_float_big_exponent_float_big_exponent_float_big_exponent_float_unsigned_rounding_mode_sextuple_gen_var_1,
        &special_random_big_exponent_float_big_exponent_float_big_exponent_float_big_exponent_float_unsigned_rounding_mode_sextuple_gen_var_1,
    )
}

pub fn big_exponent_float_big_exponent_float_big_exponent_float_big_exponent_float_unsigned_rounding_mode_sextuple_gen_var_2()
-> Generator<(
    BigExponentFloat,
    BigExponentFloat,
    BigExponentFloat,
    BigExponentFloat,
    u64,
    RoundingMode,
)> {
    Generator::new(
        &exhaustive_big_exponent_float_big_exponent_float_big_exponent_float_big_exponent_float_unsigned_rounding_mode_sextuple_gen_var_2,
        &random_big_exponent_float_big_exponent_float_big_exponent_float_big_exponent_float_unsigned_rounding_mode_sextuple_gen_var_2,
        &special_random_big_exponent_float_big_exponent_float_big_exponent_float_big_exponent_float_unsigned_rounding_mode_sextuple_gen_var_2,
    )
}

pub fn big_exponent_float_big_exponent_float_big_exponent_float_big_exponent_float_unsigned_quintuple_gen_var_1()
-> Generator<(
    BigExponentFloat,
    BigExponentFloat,
    BigExponentFloat,
    BigExponentFloat,
    u64,
)> {
    Generator::new(
        &exhaustive_big_exponent_float_big_exponent_float_big_exponent_float_big_exponent_float_unsigned_quintuple_gen_var_1,
        &random_big_exponent_float_big_exponent_float_big_exponent_float_big_exponent_float_unsigned_quintuple_gen_var_1,
        &special_random_big_exponent_float_big_exponent_float_big_exponent_float_big_exponent_float_unsigned_quintuple_gen_var_1,
    )
}

pub fn big_exponent_float_vec_unsigned_rounding_mode_triple_gen_var_1()
-> Generator<(Vec<BigExponentFloat>, u64, RoundingMode)> {
    Generator::new(
        &exhaustive_big_exponent_float_vec_unsigned_rounding_mode_triple_gen_var_1,
        &random_big_exponent_float_vec_unsigned_rounding_mode_triple_gen_var_1,
        &special_random_big_exponent_float_vec_unsigned_rounding_mode_triple_gen_var_1,
    )
}

pub fn big_exponent_float_vec_unsigned_rounding_mode_triple_gen_var_2()
-> Generator<(Vec<BigExponentFloat>, u64, RoundingMode)> {
    Generator::new(
        &exhaustive_big_exponent_float_vec_unsigned_rounding_mode_triple_gen_var_2,
        &random_big_exponent_float_vec_unsigned_rounding_mode_triple_gen_var_2,
        &special_random_big_exponent_float_vec_unsigned_rounding_mode_triple_gen_var_2,
    )
}

pub fn big_exponent_float_vec_unsigned_pair_gen_var_1() -> Generator<(Vec<BigExponentFloat>, u64)> {
    Generator::new(
        &exhaustive_big_exponent_float_vec_unsigned_pair_gen_var_1,
        &random_big_exponent_float_vec_unsigned_pair_gen_var_1,
        &special_random_big_exponent_float_vec_unsigned_pair_gen_var_1,
    )
}

pub fn big_exponent_float_vec_pair_unsigned_rounding_mode_quadruple_gen_var_1() -> Generator<(
    Vec<BigExponentFloat>,
    Vec<BigExponentFloat>,
    u64,
    RoundingMode,
)> {
    Generator::new(
        &exhaustive_big_exponent_float_vec_pair_unsigned_rounding_mode_quadruple_gen_var_1,
        &random_big_exponent_float_vec_pair_unsigned_rounding_mode_quadruple_gen_var_1,
        &special_random_big_exponent_float_vec_pair_unsigned_rounding_mode_quadruple_gen_var_1,
    )
}

pub fn big_exponent_float_vec_pair_unsigned_triple_gen_var_1()
-> Generator<(Vec<BigExponentFloat>, Vec<BigExponentFloat>, u64)> {
    Generator::new(
        &exhaustive_big_exponent_float_vec_pair_unsigned_triple_gen_var_1,
        &random_big_exponent_float_vec_pair_unsigned_triple_gen_var_1,
        &special_random_big_exponent_float_vec_pair_unsigned_triple_gen_var_1,
    )
}

pub fn big_exponent_float_triple_gen_var_1()
-> Generator<(BigExponentFloat, BigExponentFloat, BigExponentFloat)> {
    Generator::new(
        &exhaustive_big_exponent_float_triple_gen_var_1,
        &random_big_exponent_float_triple_gen_var_1,
        &special_random_big_exponent_float_triple_gen_var_1,
    )
}

pub fn big_exponent_float_quadruple_gen_var_1() -> Generator<(
    BigExponentFloat,
    BigExponentFloat,
    BigExponentFloat,
    BigExponentFloat,
)> {
    Generator::new(
        &exhaustive_big_exponent_float_quadruple_gen_var_1,
        &random_big_exponent_float_quadruple_gen_var_1,
        &special_random_big_exponent_float_quadruple_gen_var_1,
    )
}

pub fn big_exponent_float_vec_gen_var_1() -> Generator<Vec<BigExponentFloat>> {
    Generator::new(
        &exhaustive_big_exponent_float_vec_gen_var_1,
        &random_big_exponent_float_vec_gen_var_1,
        &special_random_big_exponent_float_vec_gen_var_1,
    )
}

pub fn big_exponent_float_vec_pair_gen_var_1()
-> Generator<(Vec<BigExponentFloat>, Vec<BigExponentFloat>)> {
    Generator::new(
        &exhaustive_big_exponent_float_vec_pair_gen_var_1,
        &random_big_exponent_float_vec_pair_gen_var_1,
        &special_random_big_exponent_float_vec_pair_gen_var_1,
    )
}

pub fn big_exponent_float_big_exponent_float_big_exponent_float_unsigned_rounding_mode_quintuple_gen_var_1_float()
-> Generator<(
    (Float, Float, Float, u64, RoundingMode),
    (
        BigExponentFloat,
        BigExponentFloat,
        BigExponentFloat,
        u64,
        RoundingMode,
    ),
)> {
    Generator::new(
        &|| {
            big_exponent_float_big_exponent_float_big_exponent_float_unsigned_rounding_mode_quintuple_float(exhaustive_big_exponent_float_big_exponent_float_big_exponent_float_unsigned_rounding_mode_quintuple_gen_var_1())
        },
        &|config| {
            big_exponent_float_big_exponent_float_big_exponent_float_unsigned_rounding_mode_quintuple_float(random_big_exponent_float_big_exponent_float_big_exponent_float_unsigned_rounding_mode_quintuple_gen_var_1(config))
        },
        &|config| {
            big_exponent_float_big_exponent_float_big_exponent_float_unsigned_rounding_mode_quintuple_float(special_random_big_exponent_float_big_exponent_float_big_exponent_float_unsigned_rounding_mode_quintuple_gen_var_1(config))
        },
    )
}

pub fn big_exponent_float_big_exponent_float_big_exponent_float_big_exponent_float_unsigned_rounding_mode_sextuple_gen_var_1_float()
-> Generator<(
    (Float, Float, Float, Float, u64, RoundingMode),
    (
        BigExponentFloat,
        BigExponentFloat,
        BigExponentFloat,
        BigExponentFloat,
        u64,
        RoundingMode,
    ),
)> {
    Generator::new(
        &|| {
            big_exponent_float_big_exponent_float_big_exponent_float_big_exponent_float_unsigned_rounding_mode_sextuple_float(exhaustive_big_exponent_float_big_exponent_float_big_exponent_float_big_exponent_float_unsigned_rounding_mode_sextuple_gen_var_1())
        },
        &|config| {
            big_exponent_float_big_exponent_float_big_exponent_float_big_exponent_float_unsigned_rounding_mode_sextuple_float(random_big_exponent_float_big_exponent_float_big_exponent_float_big_exponent_float_unsigned_rounding_mode_sextuple_gen_var_1(config))
        },
        &|config| {
            big_exponent_float_big_exponent_float_big_exponent_float_big_exponent_float_unsigned_rounding_mode_sextuple_float(special_random_big_exponent_float_big_exponent_float_big_exponent_float_big_exponent_float_unsigned_rounding_mode_sextuple_gen_var_1(config))
        },
    )
}

pub fn big_exponent_float_vec_unsigned_rounding_mode_triple_gen_var_1_float() -> Generator<(
    (Vec<Float>, u64, RoundingMode),
    (Vec<BigExponentFloat>, u64, RoundingMode),
)> {
    Generator::new(
        &|| {
            big_exponent_float_vec_unsigned_rounding_mode_triple_float(
                exhaustive_big_exponent_float_vec_unsigned_rounding_mode_triple_gen_var_1(),
            )
        },
        &|config| {
            big_exponent_float_vec_unsigned_rounding_mode_triple_float(
                random_big_exponent_float_vec_unsigned_rounding_mode_triple_gen_var_1(config),
            )
        },
        &|config| {
            big_exponent_float_vec_unsigned_rounding_mode_triple_float(
                special_random_big_exponent_float_vec_unsigned_rounding_mode_triple_gen_var_1(
                    config,
                ),
            )
        },
    )
}

pub fn big_exponent_float_vec_unsigned_rounding_mode_triple_gen_var_2_float() -> Generator<(
    (Vec<Float>, u64, RoundingMode),
    (Vec<BigExponentFloat>, u64, RoundingMode),
)> {
    Generator::new(
        &|| {
            big_exponent_float_vec_unsigned_rounding_mode_triple_float(
                exhaustive_big_exponent_float_vec_unsigned_rounding_mode_triple_gen_var_2(),
            )
        },
        &|config| {
            big_exponent_float_vec_unsigned_rounding_mode_triple_float(
                random_big_exponent_float_vec_unsigned_rounding_mode_triple_gen_var_2(config),
            )
        },
        &|config| {
            big_exponent_float_vec_unsigned_rounding_mode_triple_float(
                special_random_big_exponent_float_vec_unsigned_rounding_mode_triple_gen_var_2(
                    config,
                ),
            )
        },
    )
}

pub fn big_exponent_float_vec_pair_unsigned_rounding_mode_quadruple_gen_var_1_float() -> Generator<
    (
        (Vec<Float>, Vec<Float>, u64, RoundingMode),
        (
            Vec<BigExponentFloat>,
            Vec<BigExponentFloat>,
            u64,
            RoundingMode,
        ),
    ),
> {
    Generator::new(
        &|| {
            big_exponent_float_vec_pair_unsigned_rounding_mode_quadruple_float(
                exhaustive_big_exponent_float_vec_pair_unsigned_rounding_mode_quadruple_gen_var_1(),
            )
        },
        &|config| {
            big_exponent_float_vec_pair_unsigned_rounding_mode_quadruple_float(
                random_big_exponent_float_vec_pair_unsigned_rounding_mode_quadruple_gen_var_1(
                    config,
                ),
            )
        },
        &|config| {
            big_exponent_float_vec_pair_unsigned_rounding_mode_quadruple_float(special_random_big_exponent_float_vec_pair_unsigned_rounding_mode_quadruple_gen_var_1(config))
        },
    )
}

// -- (BigExponentFloat, ToSciOptions) --

pub fn big_exponent_float_to_sci_options_pair_gen() -> Generator<(BigExponentFloat, ToSciOptions)> {
    Generator::new(
        &exhaustive_big_exponent_float_to_sci_options_pair_gen,
        &random_big_exponent_float_to_sci_options_pair_gen,
        &special_random_big_exponent_float_to_sci_options_pair_gen,
    )
}

// All `(BigExponentFloat, ToSciOptions)` pairs where the `BigExponentFloat` can be formatted using
// the options and the resulting string has a manageable length.
pub fn big_exponent_float_to_sci_options_pair_gen_var_1()
-> Generator<(BigExponentFloat, ToSciOptions)> {
    Generator::new(
        &exhaustive_big_exponent_float_to_sci_options_pair_gen_var_1,
        &random_big_exponent_float_to_sci_options_pair_gen_var_1,
        &special_random_big_exponent_float_to_sci_options_pair_gen_var_1,
    )
}

// All `(BigExponentFloat, BigExponentFloat, Rational, u64, RoundingMode)` that are valid inputs to
// `BigExponentFloat::add_mul_rational_prec_round`.
pub fn big_exponent_float_big_exponent_float_rational_unsigned_rounding_mode_quintuple_gen_var_1()
-> Generator<(
    BigExponentFloat,
    BigExponentFloat,
    Rational,
    u64,
    RoundingMode,
)> {
    Generator::new(
        &exhaustive_big_exponent_float_big_exponent_float_rational_unsigned_rounding_mode_quintuple_gen_var_1,
        &random_big_exponent_float_big_exponent_float_rational_unsigned_rounding_mode_quintuple_gen_var_1,
        &special_random_big_exponent_float_big_exponent_float_rational_unsigned_rounding_mode_quintuple_gen_var_1,
    )
}

// Like `big_exponent_float_big_exponent_float_rational_unsigned_rounding_mode_quintuple_gen_var_1`,
// paired with the equal `Float`s, excluding `Exact`.
#[cfg_attr(dylint_lib = "malachite_lints", expect(long_lines))]
pub fn big_exponent_float_big_exponent_float_rational_unsigned_rounding_mode_quintuple_gen_var_1_float()
-> Generator<(
    (Float, Float, Rational, u64, RoundingMode),
    (
        BigExponentFloat,
        BigExponentFloat,
        Rational,
        u64,
        RoundingMode,
    ),
)> {
    Generator::new(
        &|| {
            big_exponent_float_big_exponent_float_rational_unsigned_rounding_mode_quintuple_float(exhaustive_big_exponent_float_big_exponent_float_rational_unsigned_rounding_mode_quintuple_gen_var_1())
        },
        &|config| {
            big_exponent_float_big_exponent_float_rational_unsigned_rounding_mode_quintuple_float(random_big_exponent_float_big_exponent_float_rational_unsigned_rounding_mode_quintuple_gen_var_1(config))
        },
        &|config| {
            big_exponent_float_big_exponent_float_rational_unsigned_rounding_mode_quintuple_float(special_random_big_exponent_float_big_exponent_float_rational_unsigned_rounding_mode_quintuple_gen_var_1(config))
        },
    )
}

// All `(BigExponentFloat, BigExponentFloat, Rational, u64, RoundingMode)` that are valid inputs to
// `BigExponentFloat::sub_mul_rational_prec_round`.
pub fn big_exponent_float_big_exponent_float_rational_unsigned_rounding_mode_quintuple_gen_var_2()
-> Generator<(
    BigExponentFloat,
    BigExponentFloat,
    Rational,
    u64,
    RoundingMode,
)> {
    Generator::new(
        &exhaustive_big_exponent_float_big_exponent_float_rational_unsigned_rounding_mode_quintuple_gen_var_2,
        &random_big_exponent_float_big_exponent_float_rational_unsigned_rounding_mode_quintuple_gen_var_2,
        &special_random_big_exponent_float_big_exponent_float_rational_unsigned_rounding_mode_quintuple_gen_var_2,
    )
}

// Like `big_exponent_float_big_exponent_float_rational_unsigned_rounding_mode_quintuple_gen_var_2`,
// paired with the equal `Float`s, excluding `Exact`.
#[cfg_attr(dylint_lib = "malachite_lints", expect(long_lines))]
pub fn big_exponent_float_big_exponent_float_rational_unsigned_rounding_mode_quintuple_gen_var_2_float()
-> Generator<(
    (Float, Float, Rational, u64, RoundingMode),
    (
        BigExponentFloat,
        BigExponentFloat,
        Rational,
        u64,
        RoundingMode,
    ),
)> {
    Generator::new(
        &|| {
            big_exponent_float_big_exponent_float_rational_unsigned_rounding_mode_quintuple_float(exhaustive_big_exponent_float_big_exponent_float_rational_unsigned_rounding_mode_quintuple_gen_var_2())
        },
        &|config| {
            big_exponent_float_big_exponent_float_rational_unsigned_rounding_mode_quintuple_float(random_big_exponent_float_big_exponent_float_rational_unsigned_rounding_mode_quintuple_gen_var_2(config))
        },
        &|config| {
            big_exponent_float_big_exponent_float_rational_unsigned_rounding_mode_quintuple_float(special_random_big_exponent_float_big_exponent_float_rational_unsigned_rounding_mode_quintuple_gen_var_2(config))
        },
    )
}

// All `(BigExponentFloat, BigExponentFloat, BigExponentFloat, Rational, u64, RoundingMode)` that
// are valid inputs to `BigExponentFloat::mul_add_mul_rational_prec_round`.
#[cfg_attr(dylint_lib = "malachite_lints", expect(long_lines))]
pub fn big_exponent_float_big_exponent_float_big_exponent_float_rational_unsigned_rounding_mode_sextuple_gen_var_1()
-> Generator<(
    BigExponentFloat,
    BigExponentFloat,
    BigExponentFloat,
    Rational,
    u64,
    RoundingMode,
)> {
    Generator::new(
        &exhaustive_big_exponent_float_big_exponent_float_big_exponent_float_rational_unsigned_rounding_mode_sextuple_gen_var_1,
        &random_big_exponent_float_big_exponent_float_big_exponent_float_rational_unsigned_rounding_mode_sextuple_gen_var_1,
        &special_random_big_exponent_float_big_exponent_float_big_exponent_float_rational_unsigned_rounding_mode_sextuple_gen_var_1,
    )
}

// Like
// `big_exponent_float_big_exponent_float_big_exponent_float_rational_unsigned_rounding_mode_sextuple_gen_var_1`,
// paired with the equal `Float`s, excluding `Exact`.
#[cfg_attr(dylint_lib = "malachite_lints", expect(long_lines))]
pub fn big_exponent_float_big_exponent_float_big_exponent_float_rational_unsigned_rounding_mode_sextuple_gen_var_1_float()
-> Generator<(
    (Float, Float, Float, Rational, u64, RoundingMode),
    (
        BigExponentFloat,
        BigExponentFloat,
        BigExponentFloat,
        Rational,
        u64,
        RoundingMode,
    ),
)> {
    Generator::new(
        &|| {
            big_exponent_float_big_exponent_float_big_exponent_float_rational_unsigned_rounding_mode_sextuple_float(exhaustive_big_exponent_float_big_exponent_float_big_exponent_float_rational_unsigned_rounding_mode_sextuple_gen_var_1())
        },
        &|config| {
            big_exponent_float_big_exponent_float_big_exponent_float_rational_unsigned_rounding_mode_sextuple_float(random_big_exponent_float_big_exponent_float_big_exponent_float_rational_unsigned_rounding_mode_sextuple_gen_var_1(config))
        },
        &|config| {
            big_exponent_float_big_exponent_float_big_exponent_float_rational_unsigned_rounding_mode_sextuple_float(special_random_big_exponent_float_big_exponent_float_big_exponent_float_rational_unsigned_rounding_mode_sextuple_gen_var_1(config))
        },
    )
}

// All `(BigExponentFloat, BigExponentFloat, BigExponentFloat, Rational, u64, RoundingMode)` that
// are valid inputs to `BigExponentFloat::mul_sub_mul_rational_prec_round`.
#[cfg_attr(dylint_lib = "malachite_lints", expect(long_lines))]
pub fn big_exponent_float_big_exponent_float_big_exponent_float_rational_unsigned_rounding_mode_sextuple_gen_var_2()
-> Generator<(
    BigExponentFloat,
    BigExponentFloat,
    BigExponentFloat,
    Rational,
    u64,
    RoundingMode,
)> {
    Generator::new(
        &exhaustive_big_exponent_float_big_exponent_float_big_exponent_float_rational_unsigned_rounding_mode_sextuple_gen_var_2,
        &random_big_exponent_float_big_exponent_float_big_exponent_float_rational_unsigned_rounding_mode_sextuple_gen_var_2,
        &special_random_big_exponent_float_big_exponent_float_big_exponent_float_rational_unsigned_rounding_mode_sextuple_gen_var_2,
    )
}

// Like
// `big_exponent_float_big_exponent_float_big_exponent_float_rational_unsigned_rounding_mode_sextuple_gen_var_2`,
// paired with the equal `Float`s, excluding `Exact`.
#[cfg_attr(dylint_lib = "malachite_lints", expect(long_lines))]
pub fn big_exponent_float_big_exponent_float_big_exponent_float_rational_unsigned_rounding_mode_sextuple_gen_var_2_float()
-> Generator<(
    (Float, Float, Float, Rational, u64, RoundingMode),
    (
        BigExponentFloat,
        BigExponentFloat,
        BigExponentFloat,
        Rational,
        u64,
        RoundingMode,
    ),
)> {
    Generator::new(
        &|| {
            big_exponent_float_big_exponent_float_big_exponent_float_rational_unsigned_rounding_mode_sextuple_float(exhaustive_big_exponent_float_big_exponent_float_big_exponent_float_rational_unsigned_rounding_mode_sextuple_gen_var_2())
        },
        &|config| {
            big_exponent_float_big_exponent_float_big_exponent_float_rational_unsigned_rounding_mode_sextuple_float(random_big_exponent_float_big_exponent_float_big_exponent_float_rational_unsigned_rounding_mode_sextuple_gen_var_2(config))
        },
        &|config| {
            big_exponent_float_big_exponent_float_big_exponent_float_rational_unsigned_rounding_mode_sextuple_float(special_random_big_exponent_float_big_exponent_float_big_exponent_float_rational_unsigned_rounding_mode_sextuple_gen_var_2(config))
        },
    )
}

// All `(BigExponentFloat, BigExponentFloat, u64, RoundingMode)` with a moderate exponent that are
// valid inputs for x^y.
pub fn big_exponent_float_big_exponent_float_unsigned_rounding_mode_quadruple_gen_var_18()
-> Generator<(BigExponentFloat, BigExponentFloat, u64, RoundingMode)> {
    Generator::new(
        &exhaustive_big_exponent_float_big_exponent_float_unsigned_rounding_mode_quadruple_gen_var_18,
        &random_big_exponent_float_big_exponent_float_unsigned_rounding_mode_quadruple_gen_var_18,
        &special_random_big_exponent_float_big_exponent_float_unsigned_rounding_mode_quadruple_gen_var_18,
    )
}

// Like `big_exponent_float_big_exponent_float_unsigned_rounding_mode_quadruple_gen_var_18`, paired
// with the equal `Float`s, excluding `Exact`.
pub fn big_exponent_float_big_exponent_float_unsigned_rounding_mode_quadruple_gen_var_18_float()
-> Generator<(
    (Float, Float, u64, RoundingMode),
    (BigExponentFloat, BigExponentFloat, u64, RoundingMode),
)> {
    Generator::new(
        &|| {
            big_exponent_float_big_exponent_float_unsigned_rounding_mode_quadruple_float(exhaustive_big_exponent_float_big_exponent_float_unsigned_rounding_mode_quadruple_gen_var_18())
        },
        &|config| {
            big_exponent_float_big_exponent_float_unsigned_rounding_mode_quadruple_float(random_big_exponent_float_big_exponent_float_unsigned_rounding_mode_quadruple_gen_var_18(config))
        },
        &|config| {
            big_exponent_float_big_exponent_float_unsigned_rounding_mode_quadruple_float(special_random_big_exponent_float_big_exponent_float_unsigned_rounding_mode_quadruple_gen_var_18(config))
        },
    )
}

// All `(BigExponentFloat, BigExponentFloat, u64, RoundingMode)` with a moderate exponent that are
// valid inputs for `powr(x, y)`.
pub fn big_exponent_float_big_exponent_float_unsigned_rounding_mode_quadruple_gen_var_19()
-> Generator<(BigExponentFloat, BigExponentFloat, u64, RoundingMode)> {
    Generator::new(
        &exhaustive_big_exponent_float_big_exponent_float_unsigned_rounding_mode_quadruple_gen_var_19,
        &random_big_exponent_float_big_exponent_float_unsigned_rounding_mode_quadruple_gen_var_19,
        &special_random_big_exponent_float_big_exponent_float_unsigned_rounding_mode_quadruple_gen_var_19,
    )
}

// Like `big_exponent_float_big_exponent_float_unsigned_rounding_mode_quadruple_gen_var_19`, paired
// with the equal `Float`s, excluding `Exact`.
pub fn big_exponent_float_big_exponent_float_unsigned_rounding_mode_quadruple_gen_var_19_float()
-> Generator<(
    (Float, Float, u64, RoundingMode),
    (BigExponentFloat, BigExponentFloat, u64, RoundingMode),
)> {
    Generator::new(
        &|| {
            big_exponent_float_big_exponent_float_unsigned_rounding_mode_quadruple_float(exhaustive_big_exponent_float_big_exponent_float_unsigned_rounding_mode_quadruple_gen_var_19())
        },
        &|config| {
            big_exponent_float_big_exponent_float_unsigned_rounding_mode_quadruple_float(random_big_exponent_float_big_exponent_float_unsigned_rounding_mode_quadruple_gen_var_19(config))
        },
        &|config| {
            big_exponent_float_big_exponent_float_unsigned_rounding_mode_quadruple_float(special_random_big_exponent_float_big_exponent_float_unsigned_rounding_mode_quadruple_gen_var_19(config))
        },
    )
}

// All `(BigExponentFloat, Rational, u64, RoundingMode)` with a moderate exponent that are valid
// inputs for x^y.
pub fn big_exponent_float_rational_unsigned_rounding_mode_quadruple_gen_var_21()
-> Generator<(BigExponentFloat, Rational, u64, RoundingMode)> {
    Generator::new(
        &exhaustive_big_exponent_float_rational_unsigned_rounding_mode_quadruple_gen_var_21,
        &random_big_exponent_float_rational_unsigned_rounding_mode_quadruple_gen_var_21,
        &special_random_big_exponent_float_rational_unsigned_rounding_mode_quadruple_gen_var_21,
    )
}

// Like `big_exponent_float_rational_unsigned_rounding_mode_quadruple_gen_var_21`, paired with the
// equal `Float`s, excluding `Exact`.
pub fn big_exponent_float_rational_unsigned_rounding_mode_quadruple_gen_var_21_float() -> Generator<
    (
        (Float, Rational, u64, RoundingMode),
        (BigExponentFloat, Rational, u64, RoundingMode),
    ),
> {
    Generator::new(
        &|| {
            big_exponent_float_rational_unsigned_rounding_mode_quadruple_float(
                exhaustive_big_exponent_float_rational_unsigned_rounding_mode_quadruple_gen_var_21(
                ),
            )
        },
        &|config| {
            big_exponent_float_rational_unsigned_rounding_mode_quadruple_float(
                random_big_exponent_float_rational_unsigned_rounding_mode_quadruple_gen_var_21(
                    config,
                ),
            )
        },
        &|config| {
            big_exponent_float_rational_unsigned_rounding_mode_quadruple_float(special_random_big_exponent_float_rational_unsigned_rounding_mode_quadruple_gen_var_21(config))
        },
    )
}

// All `(BigExponentFloat, Rational, u64, RoundingMode)` with a moderate exponent that are valid
// inputs for y^x (with the `Rational` as the base).
pub fn big_exponent_float_rational_unsigned_rounding_mode_quadruple_gen_var_22()
-> Generator<(BigExponentFloat, Rational, u64, RoundingMode)> {
    Generator::new(
        &exhaustive_big_exponent_float_rational_unsigned_rounding_mode_quadruple_gen_var_22,
        &random_big_exponent_float_rational_unsigned_rounding_mode_quadruple_gen_var_22,
        &special_random_big_exponent_float_rational_unsigned_rounding_mode_quadruple_gen_var_22,
    )
}

// Like `big_exponent_float_rational_unsigned_rounding_mode_quadruple_gen_var_22`, paired with the
// equal `Float`s, excluding `Exact`.
pub fn big_exponent_float_rational_unsigned_rounding_mode_quadruple_gen_var_22_float() -> Generator<
    (
        (Float, Rational, u64, RoundingMode),
        (BigExponentFloat, Rational, u64, RoundingMode),
    ),
> {
    Generator::new(
        &|| {
            big_exponent_float_rational_unsigned_rounding_mode_quadruple_float(
                exhaustive_big_exponent_float_rational_unsigned_rounding_mode_quadruple_gen_var_22(
                ),
            )
        },
        &|config| {
            big_exponent_float_rational_unsigned_rounding_mode_quadruple_float(
                random_big_exponent_float_rational_unsigned_rounding_mode_quadruple_gen_var_22(
                    config,
                ),
            )
        },
        &|config| {
            big_exponent_float_rational_unsigned_rounding_mode_quadruple_float(special_random_big_exponent_float_rational_unsigned_rounding_mode_quadruple_gen_var_22(config))
        },
    )
}

// All `(Float, u64, RoundingMode)` that are valid inputs to `Float.gudermannian_prec_round` and
// `Float.atan_prec_round`: those of `float_unsigned_rounding_mode_triple_gen_var_36`, without
// `Exact` for an infinite `Float`.
pub fn float_unsigned_rounding_mode_triple_gen_var_57() -> Generator<(Float, u64, RoundingMode)> {
    Generator::new(
        &|| {
            Box::new(
                exhaustive_float_unsigned_rounding_mode_triple_gen_var_36()
                    .filter(|(x, _, rm)| *rm != RoundingMode::Exact || !x.is_infinite()),
            )
        },
        &|config| {
            Box::new(
                random_float_unsigned_rounding_mode_triple_gen_var_36(config)
                    .filter(|(x, _, rm)| *rm != RoundingMode::Exact || !x.is_infinite()),
            )
        },
        &|config| {
            Box::new(
                special_random_float_unsigned_rounding_mode_triple_gen_var_36(config)
                    .filter(|(x, _, rm)| *rm != RoundingMode::Exact || !x.is_infinite()),
            )
        },
    )
}

// All `(Float, RoundingMode)` that are valid inputs to `Float.gudermannian_round` and
// `Float.atan_round`: those of `float_rounding_mode_pair_gen_var_47`, without `Exact` for an
// infinite `Float`.
pub fn float_rounding_mode_pair_gen_var_54() -> Generator<(Float, RoundingMode)> {
    Generator::new(
        &|| {
            Box::new(
                exhaustive_float_rounding_mode_pair_gen_var_47()
                    .filter(|(x, rm)| *rm != RoundingMode::Exact || !x.is_infinite()),
            )
        },
        &|config| {
            Box::new(
                random_float_rounding_mode_pair_gen_var_47(config)
                    .filter(|(x, rm)| *rm != RoundingMode::Exact || !x.is_infinite()),
            )
        },
        &|config| {
            Box::new(
                special_random_float_rounding_mode_pair_gen_var_47(config)
                    .filter(|(x, rm)| *rm != RoundingMode::Exact || !x.is_infinite()),
            )
        },
    )
}

// All `(Float, u64, RoundingMode)` that are valid inputs to `Float.wright_omega_prec_round`: those
// of `float_unsigned_rounding_mode_triple_gen_var_36`, without `Exact` for a zero `Float`.
pub fn float_unsigned_rounding_mode_triple_gen_var_58() -> Generator<(Float, u64, RoundingMode)> {
    Generator::new(
        &|| {
            Box::new(
                exhaustive_float_unsigned_rounding_mode_triple_gen_var_36()
                    .filter(|(x, _, rm)| *rm != RoundingMode::Exact || !x.is_zero()),
            )
        },
        &|config| {
            Box::new(
                random_float_unsigned_rounding_mode_triple_gen_var_36(config)
                    .filter(|(x, _, rm)| *rm != RoundingMode::Exact || !x.is_zero()),
            )
        },
        &|config| {
            Box::new(
                special_random_float_unsigned_rounding_mode_triple_gen_var_36(config)
                    .filter(|(x, _, rm)| *rm != RoundingMode::Exact || !x.is_zero()),
            )
        },
    )
}

// All `(Float, RoundingMode)` that are valid inputs to `Float.wright_omega_round`: those of
// `float_rounding_mode_pair_gen_var_47`, without `Exact` for a zero `Float`.
pub fn float_rounding_mode_pair_gen_var_55() -> Generator<(Float, RoundingMode)> {
    Generator::new(
        &|| {
            Box::new(
                exhaustive_float_rounding_mode_pair_gen_var_47()
                    .filter(|(x, rm)| *rm != RoundingMode::Exact || !x.is_zero()),
            )
        },
        &|config| {
            Box::new(
                random_float_rounding_mode_pair_gen_var_47(config)
                    .filter(|(x, rm)| *rm != RoundingMode::Exact || !x.is_zero()),
            )
        },
        &|config| {
            Box::new(
                special_random_float_rounding_mode_pair_gen_var_47(config)
                    .filter(|(x, rm)| *rm != RoundingMode::Exact || !x.is_zero()),
            )
        },
    )
}

// All `(BigExponentFloat, u64, RoundingMode)` that are valid inputs to
// `BigExponentFloat::wright_omega_prec_round`, with exponents at most 2^10: those of
// `big_exponent_float_unsigned_rounding_mode_triple_gen_var_9`, without `Exact` for a zero
// `BigExponentFloat`.
pub fn big_exponent_float_unsigned_rounding_mode_triple_gen_var_25()
-> Generator<(BigExponentFloat, u64, RoundingMode)> {
    Generator::new(
        &|| {
            Box::new(
                exhaustive_big_exponent_float_unsigned_rounding_mode_triple_gen_var_9()
                    .filter(|(x, _, rm)| *rm != RoundingMode::Exact || !x.is_zero()),
            )
        },
        &|config| {
            Box::new(
                random_big_exponent_float_unsigned_rounding_mode_triple_gen_var_9(config)
                    .filter(|(x, _, rm)| *rm != RoundingMode::Exact || !x.is_zero()),
            )
        },
        &|config| {
            Box::new(
                special_random_big_exponent_float_unsigned_rounding_mode_triple_gen_var_9(config)
                    .filter(|(x, _, rm)| *rm != RoundingMode::Exact || !x.is_zero()),
            )
        },
    )
}

// All `(Rational, u64, RoundingMode)` that are valid inputs to
// `BigExponentFloat::wright_omega_rational_prec_round` and
// `Float::wright_omega_rational_prec_round`: those of
// `rational_unsigned_rounding_mode_triple_gen_var_19`, without `Exact` for a zero `Rational`.
pub fn rational_unsigned_rounding_mode_triple_gen_var_25() -> GT3 {
    Generator::new(
        &|| {
            Box::new(
                exhaustive_rational_unsigned_rounding_mode_triple_gen_var_19()
                    .filter(|(x, _, rm)| *rm != RoundingMode::Exact || *x != 0u32),
            )
        },
        &|config| {
            Box::new(
                random_rational_unsigned_rounding_mode_triple_gen_var_19(config)
                    .filter(|(x, _, rm)| *rm != RoundingMode::Exact || *x != 0u32),
            )
        },
        &|config| {
            Box::new(
                special_random_rational_unsigned_rounding_mode_triple_gen_var_19(config)
                    .filter(|(x, _, rm)| *rm != RoundingMode::Exact || *x != 0u32),
            )
        },
    )
}

// All `(Float, u64, RoundingMode)` that are valid inputs to `Float::sin_cos_with_period_round`:
// those of `float_unsigned_rounding_mode_triple_gen_var_39`, with `Exact` only when both the sine
// and the cosine are exact.
pub fn float_unsigned_rounding_mode_triple_gen_var_59() -> Generator<(Float, u64, RoundingMode)> {
    Generator::new(
        &|| {
            Box::new(
                exhaustive_float_unsigned_rounding_mode_triple_gen_var_39()
                    .filter(|(x, u, rm)| sin_cos_with_period_round_valid(x, *u, *rm)),
            )
        },
        &|config| {
            Box::new(
                random_float_unsigned_rounding_mode_triple_gen_var_39(config)
                    .filter(|(x, u, rm)| sin_cos_with_period_round_valid(x, *u, *rm)),
            )
        },
        &|config| {
            Box::new(
                special_random_float_unsigned_rounding_mode_triple_gen_var_39(config)
                    .filter(|(x, u, rm)| sin_cos_with_period_round_valid(x, *u, *rm)),
            )
        },
    )
}

// All `(Float, u64, u64, RoundingMode)` that are valid inputs to
// `Float::sin_cos_with_period_prec_round`: those of
// `float_unsigned_unsigned_rounding_mode_quadruple_gen_var_17`, with `Exact` only when both the
// sine and the cosine are exact.
pub fn float_unsigned_unsigned_rounding_mode_quadruple_gen_var_31()
-> Generator<(Float, u64, u64, RoundingMode)> {
    Generator::new(
        &|| {
            Box::new(
                exhaustive_float_unsigned_unsigned_rounding_mode_quadruple_gen_var_17()
                    .filter(|(x, u, p, rm)| sin_cos_with_period_prec_round_valid(x, *u, *p, *rm)),
            )
        },
        &|config| {
            Box::new(
                random_float_unsigned_unsigned_rounding_mode_quadruple_gen_var_17(config)
                    .filter(|(x, u, p, rm)| sin_cos_with_period_prec_round_valid(x, *u, *p, *rm)),
            )
        },
        &|config| {
            Box::new(
                special_random_float_unsigned_unsigned_rounding_mode_quadruple_gen_var_17(config)
                    .filter(|(x, u, p, rm)| sin_cos_with_period_prec_round_valid(x, *u, *p, *rm)),
            )
        },
    )
}

// All `(Rational, u64, u64, RoundingMode)` that are valid inputs to
// `Float::sin_cos_with_period_rational_prec_round`: those of
// `rational_unsigned_unsigned_rounding_mode_quadruple_gen_var_5`, with `Exact` only when both the
// sine and the cosine are exact.
pub fn rational_unsigned_unsigned_rounding_mode_quadruple_gen_var_14()
-> Generator<(Rational, u64, u64, RoundingMode)> {
    Generator::new(
        &|| {
            Box::new(
                exhaustive_rational_unsigned_unsigned_rounding_mode_quadruple_gen_var_5().filter(
                    |(x, u, p, rm)| sin_cos_with_period_rational_prec_round_valid(x, *u, *p, *rm),
                ),
            )
        },
        &|config| {
            Box::new(
                random_rational_unsigned_unsigned_rounding_mode_quadruple_gen_var_5(config).filter(
                    |(x, u, p, rm)| sin_cos_with_period_rational_prec_round_valid(x, *u, *p, *rm),
                ),
            )
        },
        &|config| {
            Box::new(
                special_random_rational_unsigned_unsigned_rounding_mode_quadruple_gen_var_5(config)
                    .filter(|(x, u, p, rm)| {
                        sin_cos_with_period_rational_prec_round_valid(x, *u, *p, *rm)
                    }),
            )
        },
    )
}

// All `(Float, u64, RoundingMode)` that are valid inputs to `Float::tan_with_period_round` and
// `Float::cot_with_period_round`: those of `float_unsigned_rounding_mode_triple_gen_var_39`, with
// `Exact` only when the tangent (and so the cotangent) is exact.
pub fn float_unsigned_rounding_mode_triple_gen_var_60() -> Generator<(Float, u64, RoundingMode)> {
    Generator::new(
        &|| {
            Box::new(
                exhaustive_float_unsigned_rounding_mode_triple_gen_var_39()
                    .filter(|(x, u, rm)| tan_with_period_round_valid(x, *u, *rm)),
            )
        },
        &|config| {
            Box::new(
                random_float_unsigned_rounding_mode_triple_gen_var_39(config)
                    .filter(|(x, u, rm)| tan_with_period_round_valid(x, *u, *rm)),
            )
        },
        &|config| {
            Box::new(
                special_random_float_unsigned_rounding_mode_triple_gen_var_39(config)
                    .filter(|(x, u, rm)| tan_with_period_round_valid(x, *u, *rm)),
            )
        },
    )
}

// All `(Float, u64, u64, RoundingMode)` that are valid inputs to
// `Float::tan_with_period_prec_round` and `Float::cot_with_period_prec_round`: those of
// `float_unsigned_unsigned_rounding_mode_quadruple_gen_var_17`, with `Exact` only when the tangent
// (and so the cotangent) is exact.
pub fn float_unsigned_unsigned_rounding_mode_quadruple_gen_var_32()
-> Generator<(Float, u64, u64, RoundingMode)> {
    Generator::new(
        &|| {
            Box::new(
                exhaustive_float_unsigned_unsigned_rounding_mode_quadruple_gen_var_17()
                    .filter(|(x, u, p, rm)| tan_with_period_prec_round_valid(x, *u, *p, *rm)),
            )
        },
        &|config| {
            Box::new(
                random_float_unsigned_unsigned_rounding_mode_quadruple_gen_var_17(config)
                    .filter(|(x, u, p, rm)| tan_with_period_prec_round_valid(x, *u, *p, *rm)),
            )
        },
        &|config| {
            Box::new(
                special_random_float_unsigned_unsigned_rounding_mode_quadruple_gen_var_17(config)
                    .filter(|(x, u, p, rm)| tan_with_period_prec_round_valid(x, *u, *p, *rm)),
            )
        },
    )
}

// All `(Rational, u64, u64, RoundingMode)` that are valid inputs to
// `Float::tan_with_period_rational_prec_round` and `Float::cot_with_period_rational_prec_round`:
// those of `rational_unsigned_unsigned_rounding_mode_quadruple_gen_var_5`, with `Exact` only when
// the tangent (and so the cotangent) is exact.
pub fn rational_unsigned_unsigned_rounding_mode_quadruple_gen_var_15()
-> Generator<(Rational, u64, u64, RoundingMode)> {
    Generator::new(
        &|| {
            Box::new(
                exhaustive_rational_unsigned_unsigned_rounding_mode_quadruple_gen_var_5().filter(
                    |(x, u, p, rm)| tan_with_period_rational_prec_round_valid(x, *u, *p, *rm),
                ),
            )
        },
        &|config| {
            Box::new(
                random_rational_unsigned_unsigned_rounding_mode_quadruple_gen_var_5(config).filter(
                    |(x, u, p, rm)| tan_with_period_rational_prec_round_valid(x, *u, *p, *rm),
                ),
            )
        },
        &|config| {
            Box::new(
                special_random_rational_unsigned_unsigned_rounding_mode_quadruple_gen_var_5(config)
                    .filter(|(x, u, p, rm)| {
                        tan_with_period_rational_prec_round_valid(x, *u, *p, *rm)
                    }),
            )
        },
    )
}

// All `(Float, u64, RoundingMode)` that are valid inputs to `Float::sec_with_period_round`: those
// of `float_unsigned_rounding_mode_triple_gen_var_39`, with `Exact` only when the secant is exact.
pub fn float_unsigned_rounding_mode_triple_gen_var_61() -> Generator<(Float, u64, RoundingMode)> {
    Generator::new(
        &|| {
            Box::new(
                exhaustive_float_unsigned_rounding_mode_triple_gen_var_39()
                    .filter(|(x, u, rm)| sec_with_period_round_valid(x, *u, *rm)),
            )
        },
        &|config| {
            Box::new(
                random_float_unsigned_rounding_mode_triple_gen_var_39(config)
                    .filter(|(x, u, rm)| sec_with_period_round_valid(x, *u, *rm)),
            )
        },
        &|config| {
            Box::new(
                special_random_float_unsigned_rounding_mode_triple_gen_var_39(config)
                    .filter(|(x, u, rm)| sec_with_period_round_valid(x, *u, *rm)),
            )
        },
    )
}

// All `(Float, u64, u64, RoundingMode)` that are valid inputs to
// `Float::sec_with_period_prec_round`: those of
// `float_unsigned_unsigned_rounding_mode_quadruple_gen_var_17`, with `Exact` only when the secant
// is exact.
pub fn float_unsigned_unsigned_rounding_mode_quadruple_gen_var_33()
-> Generator<(Float, u64, u64, RoundingMode)> {
    Generator::new(
        &|| {
            Box::new(
                exhaustive_float_unsigned_unsigned_rounding_mode_quadruple_gen_var_17()
                    .filter(|(x, u, p, rm)| sec_with_period_prec_round_valid(x, *u, *p, *rm)),
            )
        },
        &|config| {
            Box::new(
                random_float_unsigned_unsigned_rounding_mode_quadruple_gen_var_17(config)
                    .filter(|(x, u, p, rm)| sec_with_period_prec_round_valid(x, *u, *p, *rm)),
            )
        },
        &|config| {
            Box::new(
                special_random_float_unsigned_unsigned_rounding_mode_quadruple_gen_var_17(config)
                    .filter(|(x, u, p, rm)| sec_with_period_prec_round_valid(x, *u, *p, *rm)),
            )
        },
    )
}

// All `(Rational, u64, u64, RoundingMode)` that are valid inputs to
// `Float::sec_with_period_rational_prec_round`: those of
// `rational_unsigned_unsigned_rounding_mode_quadruple_gen_var_5`, with `Exact` only when the secant
// is exact.
pub fn rational_unsigned_unsigned_rounding_mode_quadruple_gen_var_16()
-> Generator<(Rational, u64, u64, RoundingMode)> {
    Generator::new(
        &|| {
            Box::new(
                exhaustive_rational_unsigned_unsigned_rounding_mode_quadruple_gen_var_5().filter(
                    |(x, u, p, rm)| sec_with_period_rational_prec_round_valid(x, *u, *p, *rm),
                ),
            )
        },
        &|config| {
            Box::new(
                random_rational_unsigned_unsigned_rounding_mode_quadruple_gen_var_5(config).filter(
                    |(x, u, p, rm)| sec_with_period_rational_prec_round_valid(x, *u, *p, *rm),
                ),
            )
        },
        &|config| {
            Box::new(
                special_random_rational_unsigned_unsigned_rounding_mode_quadruple_gen_var_5(config)
                    .filter(|(x, u, p, rm)| {
                        sec_with_period_rational_prec_round_valid(x, *u, *p, *rm)
                    }),
            )
        },
    )
}

// All `(Float, Float, RoundingMode)` that are valid inputs to `Float::atan2_round`: those of
// `float_float_rounding_mode_triple_gen_var_43`, with `Exact` only when the result is exact.
pub fn float_float_rounding_mode_triple_gen_var_45() -> Generator<(Float, Float, RoundingMode)> {
    Generator::new(
        &|| {
            Box::new(
                exhaustive_float_float_rounding_mode_triple_gen_var_43().filter(|(y, x, rm)| {
                    *rm != RoundingMode::Exact
                        || y.atan2_round_ref_ref(x, RoundingMode::Floor).1 == Ordering::Equal
                }),
            )
        },
        &|config| {
            Box::new(
                random_float_float_rounding_mode_triple_gen_var_43(config).filter(|(y, x, rm)| {
                    *rm != RoundingMode::Exact
                        || y.atan2_round_ref_ref(x, RoundingMode::Floor).1 == Ordering::Equal
                }),
            )
        },
        &|config| {
            Box::new(
                special_random_float_float_rounding_mode_triple_gen_var_43(config).filter(
                    |(y, x, rm)| {
                        *rm != RoundingMode::Exact
                            || y.atan2_round_ref_ref(x, RoundingMode::Floor).1 == Ordering::Equal
                    },
                ),
            )
        },
    )
}

// All `(Float, Float, RoundingMode)` that are valid inputs to `Float::atan2_with_period_round` with
// a period of 360: those of `float_float_rounding_mode_triple_gen_var_43`, with `Exact` only when
// the result is exact.
pub fn float_float_rounding_mode_triple_gen_var_46() -> Generator<(Float, Float, RoundingMode)> {
    Generator::new(
        &|| {
            Box::new(
                exhaustive_float_float_rounding_mode_triple_gen_var_43().filter(|(y, x, rm)| {
                    *rm != RoundingMode::Exact
                        || y.atan2_with_period_round_ref_ref(x, 360, RoundingMode::Floor)
                            .1
                            == Ordering::Equal
                }),
            )
        },
        &|config| {
            Box::new(
                random_float_float_rounding_mode_triple_gen_var_43(config).filter(|(y, x, rm)| {
                    *rm != RoundingMode::Exact
                        || y.atan2_with_period_round_ref_ref(x, 360, RoundingMode::Floor)
                            .1
                            == Ordering::Equal
                }),
            )
        },
        &|config| {
            Box::new(
                special_random_float_float_rounding_mode_triple_gen_var_43(config).filter(
                    |(y, x, rm)| {
                        *rm != RoundingMode::Exact
                            || y.atan2_with_period_round_ref_ref(x, 360, RoundingMode::Floor)
                                .1
                                == Ordering::Equal
                    },
                ),
            )
        },
    )
}

// All `(Float, Float, RoundingMode)` that are valid inputs to `Float::atan2_pi_round`: those of
// `float_float_rounding_mode_triple_gen_var_43`, with `Exact` only when the result is exact.
pub fn float_float_rounding_mode_triple_gen_var_47() -> Generator<(Float, Float, RoundingMode)> {
    Generator::new(
        &|| {
            Box::new(
                exhaustive_float_float_rounding_mode_triple_gen_var_43().filter(|(y, x, rm)| {
                    *rm != RoundingMode::Exact
                        || y.atan2_pi_round_ref_ref(x, RoundingMode::Floor).1 == Ordering::Equal
                }),
            )
        },
        &|config| {
            Box::new(
                random_float_float_rounding_mode_triple_gen_var_43(config).filter(|(y, x, rm)| {
                    *rm != RoundingMode::Exact
                        || y.atan2_pi_round_ref_ref(x, RoundingMode::Floor).1 == Ordering::Equal
                }),
            )
        },
        &|config| {
            Box::new(
                special_random_float_float_rounding_mode_triple_gen_var_43(config).filter(
                    |(y, x, rm)| {
                        *rm != RoundingMode::Exact
                            || y.atan2_pi_round_ref_ref(x, RoundingMode::Floor).1 == Ordering::Equal
                    },
                ),
            )
        },
    )
}

// All `(Float, Float, u64, RoundingMode)` that are valid inputs to `Float::atan2_prec_round`: those
// of `float_float_unsigned_rounding_mode_quadruple_gen_var_24`, with `Exact` only when the result
// is exact.
pub fn float_float_unsigned_rounding_mode_quadruple_gen_var_26()
-> Generator<(Float, Float, u64, RoundingMode)> {
    Generator::new(
        &|| {
            Box::new(
                exhaustive_float_float_unsigned_rounding_mode_quadruple_gen_var_24().filter(
                    |(y, x, p, rm)| {
                        *rm != RoundingMode::Exact
                            || y.atan2_prec_round_ref_ref(x, *p, RoundingMode::Floor).1
                                == Ordering::Equal
                    },
                ),
            )
        },
        &|config| {
            Box::new(
                random_float_float_unsigned_rounding_mode_quadruple_gen_var_24(config).filter(
                    |(y, x, p, rm)| {
                        *rm != RoundingMode::Exact
                            || y.atan2_prec_round_ref_ref(x, *p, RoundingMode::Floor).1
                                == Ordering::Equal
                    },
                ),
            )
        },
        &|config| {
            Box::new(
                special_random_float_float_unsigned_rounding_mode_quadruple_gen_var_24(config)
                    .filter(|(y, x, p, rm)| {
                        *rm != RoundingMode::Exact
                            || y.atan2_prec_round_ref_ref(x, *p, RoundingMode::Floor).1
                                == Ordering::Equal
                    }),
            )
        },
    )
}

// All `(Float, Float, u64, RoundingMode)` that are valid inputs to
// `Float::atan2_with_period_prec_round` with a period of 360: those of
// `float_float_unsigned_rounding_mode_quadruple_gen_var_24`, with `Exact` only when the result is
// exact.
pub fn float_float_unsigned_rounding_mode_quadruple_gen_var_27()
-> Generator<(Float, Float, u64, RoundingMode)> {
    Generator::new(
        &|| {
            Box::new(
                exhaustive_float_float_unsigned_rounding_mode_quadruple_gen_var_24().filter(
                    |(y, x, p, rm)| {
                        *rm != RoundingMode::Exact
                            || y.atan2_with_period_prec_round_ref_ref(
                                x,
                                360,
                                *p,
                                RoundingMode::Floor,
                            )
                            .1 == Ordering::Equal
                    },
                ),
            )
        },
        &|config| {
            Box::new(
                random_float_float_unsigned_rounding_mode_quadruple_gen_var_24(config).filter(
                    |(y, x, p, rm)| {
                        *rm != RoundingMode::Exact
                            || y.atan2_with_period_prec_round_ref_ref(
                                x,
                                360,
                                *p,
                                RoundingMode::Floor,
                            )
                            .1 == Ordering::Equal
                    },
                ),
            )
        },
        &|config| {
            Box::new(
                special_random_float_float_unsigned_rounding_mode_quadruple_gen_var_24(config)
                    .filter(|(y, x, p, rm)| {
                        *rm != RoundingMode::Exact
                            || y.atan2_with_period_prec_round_ref_ref(
                                x,
                                360,
                                *p,
                                RoundingMode::Floor,
                            )
                            .1 == Ordering::Equal
                    }),
            )
        },
    )
}

// All `(Float, Float, u64, RoundingMode)` that are valid inputs to `Float::atan2_pi_prec_round`:
// those of `float_float_unsigned_rounding_mode_quadruple_gen_var_24`, with `Exact` only when the
// result is exact.
pub fn float_float_unsigned_rounding_mode_quadruple_gen_var_28()
-> Generator<(Float, Float, u64, RoundingMode)> {
    Generator::new(
        &|| {
            Box::new(
                exhaustive_float_float_unsigned_rounding_mode_quadruple_gen_var_24().filter(
                    |(y, x, p, rm)| {
                        *rm != RoundingMode::Exact
                            || y.atan2_pi_prec_round_ref_ref(x, *p, RoundingMode::Floor).1
                                == Ordering::Equal
                    },
                ),
            )
        },
        &|config| {
            Box::new(
                random_float_float_unsigned_rounding_mode_quadruple_gen_var_24(config).filter(
                    |(y, x, p, rm)| {
                        *rm != RoundingMode::Exact
                            || y.atan2_pi_prec_round_ref_ref(x, *p, RoundingMode::Floor).1
                                == Ordering::Equal
                    },
                ),
            )
        },
        &|config| {
            Box::new(
                special_random_float_float_unsigned_rounding_mode_quadruple_gen_var_24(config)
                    .filter(|(y, x, p, rm)| {
                        *rm != RoundingMode::Exact
                            || y.atan2_pi_prec_round_ref_ref(x, *p, RoundingMode::Floor).1
                                == Ordering::Equal
                    }),
            )
        },
    )
}

// All `(Rational, i64, u64, RoundingMode)` that are valid inputs to
// `Float::compound_rational_prec_round`.
pub fn rational_signed_unsigned_rounding_mode_quadruple_gen_var_3()
-> Generator<(Rational, i64, u64, RoundingMode)> {
    Generator::new(
        &exhaustive_rational_signed_unsigned_rounding_mode_quadruple_gen_var_3,
        &random_rational_signed_unsigned_rounding_mode_quadruple_gen_var_3,
        &special_random_rational_signed_unsigned_rounding_mode_quadruple_gen_var_3,
    )
}

// All `(Rational, i64, u64, RoundingMode)` that are valid inputs to
// `BigExponentFloat::compound_rational_prec_round`.
pub fn rational_signed_unsigned_rounding_mode_quadruple_gen_var_4()
-> Generator<(Rational, i64, u64, RoundingMode)> {
    Generator::new(
        &exhaustive_rational_signed_unsigned_rounding_mode_quadruple_gen_var_4,
        &random_rational_signed_unsigned_rounding_mode_quadruple_gen_var_4,
        &special_random_rational_signed_unsigned_rounding_mode_quadruple_gen_var_4,
    )
}

// -- ComplexFloat and ComplexBigExponentFloat --

pub fn complex_float_gen() -> Generator<ComplexFloat> {
    Generator::new(
        &exhaustive_complex_float_gen,
        &random_complex_float_gen,
        &special_random_complex_float_gen,
    )
}

// All `ComplexFloat`s whose imaginary part is positive zero.
pub fn complex_float_gen_var_1() -> Generator<ComplexFloat> {
    Generator::new(
        &exhaustive_complex_float_gen_var_1,
        &random_complex_float_gen_var_1,
        &special_random_complex_float_gen_var_1,
    )
}

// All `ComplexFloat`s whose real part is positive zero.
pub fn complex_float_gen_var_2() -> Generator<ComplexFloat> {
    Generator::new(
        &exhaustive_complex_float_gen_var_2,
        &random_complex_float_gen_var_2,
        &special_random_complex_float_gen_var_2,
    )
}

// All `ComplexFloat`s whose parts are both finite.
pub fn complex_float_gen_var_3() -> Generator<ComplexFloat> {
    Generator::new(
        &exhaustive_complex_float_gen_var_3,
        &random_complex_float_gen_var_3,
        &special_random_complex_float_gen_var_3,
    )
}

pub fn complex_float_pair_gen() -> Generator<(ComplexFloat, ComplexFloat)> {
    Generator::new(
        &exhaustive_complex_float_pair_gen,
        &random_complex_float_pair_gen,
        &special_random_complex_float_pair_gen,
    )
}

pub fn complex_float_triple_gen() -> Generator<(ComplexFloat, ComplexFloat, ComplexFloat)> {
    Generator::new(
        &exhaustive_complex_float_triple_gen,
        &random_complex_float_triple_gen,
        &special_random_complex_float_triple_gen,
    )
}

// All `(ComplexFloat, u8)`s where the `u8` is between 2 and 36, inclusive.
pub fn complex_float_unsigned_pair_gen_var_1() -> Generator<(ComplexFloat, u8)> {
    Generator::new(
        &exhaustive_complex_float_unsigned_pair_gen_var_1,
        &random_complex_float_unsigned_pair_gen_var_1,
        &special_random_complex_float_unsigned_pair_gen_var_1,
    )
}

pub fn complex_float_natural_pair_gen() -> Generator<(ComplexFloat, Natural)> {
    Generator::new(
        &exhaustive_complex_float_natural_pair_gen,
        &random_complex_float_natural_pair_gen,
        &special_random_complex_float_natural_pair_gen,
    )
}

pub fn complex_float_integer_pair_gen() -> Generator<(ComplexFloat, Integer)> {
    Generator::new(
        &exhaustive_complex_float_integer_pair_gen,
        &random_complex_float_integer_pair_gen,
        &special_random_complex_float_integer_pair_gen,
    )
}

pub fn complex_float_rational_pair_gen() -> Generator<(ComplexFloat, Rational)> {
    Generator::new(
        &exhaustive_complex_float_rational_pair_gen,
        &random_complex_float_rational_pair_gen,
        &special_random_complex_float_rational_pair_gen,
    )
}

pub fn complex_float_gaussian_integer_pair_gen() -> Generator<(ComplexFloat, GaussianInteger)> {
    Generator::new(
        &exhaustive_complex_float_gaussian_integer_pair_gen,
        &random_complex_float_gaussian_integer_pair_gen,
        &special_random_complex_float_gaussian_integer_pair_gen,
    )
}

pub fn complex_float_gaussian_rational_pair_gen() -> Generator<(ComplexFloat, GaussianRational)> {
    Generator::new(
        &exhaustive_complex_float_gaussian_rational_pair_gen,
        &random_complex_float_gaussian_rational_pair_gen,
        &special_random_complex_float_gaussian_rational_pair_gen,
    )
}

pub fn complex_float_unsigned_pair_gen<T: PrimitiveUnsigned>() -> Generator<(ComplexFloat, T)> {
    Generator::new(
        &exhaustive_complex_float_unsigned_pair_gen::<T>,
        &random_complex_float_unsigned_pair_gen::<T>,
        &special_random_complex_float_unsigned_pair_gen::<T>,
    )
}

// All `(ComplexFloat, T)` where `T` is small and unsigned.
pub fn complex_float_unsigned_pair_gen_var_2<T: PrimitiveUnsigned>() -> Generator<(ComplexFloat, T)>
{
    Generator::new(
        &exhaustive_complex_float_unsigned_pair_gen_var_2,
        &random_complex_float_unsigned_pair_gen_var_2,
        &special_random_complex_float_unsigned_pair_gen_var_2,
    )
}

pub fn complex_float_signed_pair_gen<T: PrimitiveSigned>() -> Generator<(ComplexFloat, T)> {
    Generator::new(
        &exhaustive_complex_float_signed_pair_gen::<T>,
        &random_complex_float_signed_pair_gen::<T>,
        &special_random_complex_float_signed_pair_gen::<T>,
    )
}

// All `(ComplexFloat, T)` where `T` is small and signed.
pub fn complex_float_signed_pair_gen_var_1<T: PrimitiveSigned>() -> Generator<(ComplexFloat, T)> {
    Generator::new(
        &exhaustive_complex_float_signed_pair_gen_var_1,
        &random_complex_float_signed_pair_gen_var_1,
        &special_random_complex_float_signed_pair_gen_var_1,
    )
}

pub fn complex_float_primitive_float_pair_gen<T: PrimitiveFloat>() -> Generator<(ComplexFloat, T)> {
    Generator::new(
        &exhaustive_complex_float_primitive_float_pair_gen::<T>,
        &random_complex_float_primitive_float_pair_gen::<T>,
        &special_random_complex_float_primitive_float_pair_gen::<T>,
    )
}

pub fn complex_float_float_pair_gen() -> Generator<(ComplexFloat, Float)> {
    Generator::new(
        &exhaustive_complex_float_float_pair_gen,
        &random_complex_float_float_pair_gen,
        &special_random_complex_float_float_pair_gen,
    )
}

pub fn complex_float_big_exponent_float_pair_gen() -> Generator<(ComplexFloat, BigExponentFloat)> {
    Generator::new(
        &exhaustive_complex_float_big_exponent_float_pair_gen,
        &random_complex_float_big_exponent_float_pair_gen,
        &special_random_complex_float_big_exponent_float_pair_gen,
    )
}

pub fn complex_big_exponent_float_gen() -> Generator<ComplexBigExponentFloat> {
    Generator::new(
        &exhaustive_complex_big_exponent_float_gen,
        &random_complex_big_exponent_float_gen,
        &special_random_complex_big_exponent_float_gen,
    )
}

// All `ComplexBigExponentFloat`s whose imaginary part is zero.
pub fn complex_big_exponent_float_gen_var_1() -> Generator<ComplexBigExponentFloat> {
    Generator::new(
        &exhaustive_complex_big_exponent_float_gen_var_1,
        &random_complex_big_exponent_float_gen_var_1,
        &special_random_complex_big_exponent_float_gen_var_1,
    )
}

// All `ComplexBigExponentFloat`s whose real part is zero.
pub fn complex_big_exponent_float_gen_var_2() -> Generator<ComplexBigExponentFloat> {
    Generator::new(
        &exhaustive_complex_big_exponent_float_gen_var_2,
        &random_complex_big_exponent_float_gen_var_2,
        &special_random_complex_big_exponent_float_gen_var_2,
    )
}

// All `ComplexBigExponentFloat`s whose parts are both finite.
pub fn complex_big_exponent_float_gen_var_3() -> Generator<ComplexBigExponentFloat> {
    Generator::new(
        &exhaustive_complex_big_exponent_float_gen_var_3,
        &random_complex_big_exponent_float_gen_var_3,
        &special_random_complex_big_exponent_float_gen_var_3,
    )
}

// The exponents of the parts are less than 2^16 in absolute value, so exact integer and rational
// conversions are cheap.
pub fn complex_big_exponent_float_gen_var_4() -> Generator<ComplexBigExponentFloat> {
    Generator::new(
        &exhaustive_complex_big_exponent_float_gen_var_4,
        &random_complex_big_exponent_float_gen_var_4,
        &special_random_complex_big_exponent_float_gen_var_4,
    )
}

// Like `complex_big_exponent_float_gen_var_4`, but the imaginary part is zero.
pub fn complex_big_exponent_float_gen_var_5() -> Generator<ComplexBigExponentFloat> {
    Generator::new(
        &exhaustive_complex_big_exponent_float_gen_var_5,
        &random_complex_big_exponent_float_gen_var_5,
        &special_random_complex_big_exponent_float_gen_var_5,
    )
}

pub fn complex_big_exponent_float_pair_gen()
-> Generator<(ComplexBigExponentFloat, ComplexBigExponentFloat)> {
    Generator::new(
        &exhaustive_complex_big_exponent_float_pair_gen,
        &random_complex_big_exponent_float_pair_gen,
        &special_random_complex_big_exponent_float_pair_gen,
    )
}

pub fn complex_big_exponent_float_triple_gen() -> Generator<(
    ComplexBigExponentFloat,
    ComplexBigExponentFloat,
    ComplexBigExponentFloat,
)> {
    Generator::new(
        &exhaustive_complex_big_exponent_float_triple_gen,
        &random_complex_big_exponent_float_triple_gen,
        &special_random_complex_big_exponent_float_triple_gen,
    )
}

// All `(ComplexBigExponentFloat, u8)`s where the `u8` is between 2 and 36, inclusive.
pub fn complex_big_exponent_float_unsigned_pair_gen_var_1()
-> Generator<(ComplexBigExponentFloat, u8)> {
    Generator::new(
        &exhaustive_complex_big_exponent_float_unsigned_pair_gen_var_1,
        &random_complex_big_exponent_float_unsigned_pair_gen_var_1,
        &special_random_complex_big_exponent_float_unsigned_pair_gen_var_1,
    )
}

#[cfg_attr(dylint_lib = "malachite_lints", expect(long_lines))]
pub fn complex_big_exponent_float_natural_pair_gen() -> Generator<(ComplexBigExponentFloat, Natural)>
{
    Generator::new(
        &exhaustive_complex_big_exponent_float_natural_pair_gen,
        &random_complex_big_exponent_float_natural_pair_gen,
        &special_random_complex_big_exponent_float_natural_pair_gen,
    )
}

#[cfg_attr(dylint_lib = "malachite_lints", expect(long_lines))]
pub fn complex_big_exponent_float_integer_pair_gen() -> Generator<(ComplexBigExponentFloat, Integer)>
{
    Generator::new(
        &exhaustive_complex_big_exponent_float_integer_pair_gen,
        &random_complex_big_exponent_float_integer_pair_gen,
        &special_random_complex_big_exponent_float_integer_pair_gen,
    )
}

pub fn complex_big_exponent_float_rational_pair_gen()
-> Generator<(ComplexBigExponentFloat, Rational)> {
    Generator::new(
        &exhaustive_complex_big_exponent_float_rational_pair_gen,
        &random_complex_big_exponent_float_rational_pair_gen,
        &special_random_complex_big_exponent_float_rational_pair_gen,
    )
}

pub fn complex_big_exponent_float_gaussian_integer_pair_gen()
-> Generator<(ComplexBigExponentFloat, GaussianInteger)> {
    Generator::new(
        &exhaustive_complex_big_exponent_float_gaussian_integer_pair_gen,
        &random_complex_big_exponent_float_gaussian_integer_pair_gen,
        &special_random_complex_big_exponent_float_gaussian_integer_pair_gen,
    )
}

pub fn complex_big_exponent_float_gaussian_rational_pair_gen()
-> Generator<(ComplexBigExponentFloat, GaussianRational)> {
    Generator::new(
        &exhaustive_complex_big_exponent_float_gaussian_rational_pair_gen,
        &random_complex_big_exponent_float_gaussian_rational_pair_gen,
        &special_random_complex_big_exponent_float_gaussian_rational_pair_gen,
    )
}

pub fn complex_big_exponent_float_unsigned_pair_gen<T: PrimitiveUnsigned>()
-> Generator<(ComplexBigExponentFloat, T)> {
    Generator::new(
        &exhaustive_complex_big_exponent_float_unsigned_pair_gen::<T>,
        &random_complex_big_exponent_float_unsigned_pair_gen::<T>,
        &special_random_complex_big_exponent_float_unsigned_pair_gen::<T>,
    )
}

// All `(ComplexBigExponentFloat, T)` where `T` is small and unsigned.
pub fn complex_big_exponent_float_unsigned_pair_gen_var_2<T: PrimitiveUnsigned>()
-> Generator<(ComplexBigExponentFloat, T)> {
    Generator::new(
        &exhaustive_complex_big_exponent_float_unsigned_pair_gen_var_2,
        &random_complex_big_exponent_float_unsigned_pair_gen_var_2,
        &special_random_complex_big_exponent_float_unsigned_pair_gen_var_2,
    )
}

pub fn complex_big_exponent_float_signed_pair_gen<T: PrimitiveSigned>()
-> Generator<(ComplexBigExponentFloat, T)> {
    Generator::new(
        &exhaustive_complex_big_exponent_float_signed_pair_gen::<T>,
        &random_complex_big_exponent_float_signed_pair_gen::<T>,
        &special_random_complex_big_exponent_float_signed_pair_gen::<T>,
    )
}

// All `(ComplexBigExponentFloat, T)` where `T` is small and signed.
pub fn complex_big_exponent_float_signed_pair_gen_var_1<T: PrimitiveSigned>()
-> Generator<(ComplexBigExponentFloat, T)> {
    Generator::new(
        &exhaustive_complex_big_exponent_float_signed_pair_gen_var_1,
        &random_complex_big_exponent_float_signed_pair_gen_var_1,
        &special_random_complex_big_exponent_float_signed_pair_gen_var_1,
    )
}

pub fn complex_big_exponent_float_primitive_float_pair_gen<T: PrimitiveFloat>()
-> Generator<(ComplexBigExponentFloat, T)> {
    Generator::new(
        &exhaustive_complex_big_exponent_float_primitive_float_pair_gen::<T>,
        &random_complex_big_exponent_float_primitive_float_pair_gen::<T>,
        &special_random_complex_big_exponent_float_primitive_float_pair_gen::<T>,
    )
}

pub fn complex_big_exponent_float_float_pair_gen() -> Generator<(ComplexBigExponentFloat, Float)> {
    Generator::new(
        &exhaustive_complex_big_exponent_float_float_pair_gen,
        &random_complex_big_exponent_float_float_pair_gen,
        &special_random_complex_big_exponent_float_float_pair_gen,
    )
}

pub fn complex_big_exponent_float_big_exponent_float_pair_gen()
-> Generator<(ComplexBigExponentFloat, BigExponentFloat)> {
    Generator::new(
        &exhaustive_complex_big_exponent_float_big_exponent_float_pair_gen,
        &random_complex_big_exponent_float_big_exponent_float_pair_gen,
        &special_random_complex_big_exponent_float_big_exponent_float_pair_gen,
    )
}

pub fn complex_big_exponent_float_complex_float_pair_gen()
-> Generator<(ComplexBigExponentFloat, ComplexFloat)> {
    Generator::new(
        &exhaustive_complex_big_exponent_float_complex_float_pair_gen,
        &random_complex_big_exponent_float_complex_float_pair_gen,
        &special_random_complex_big_exponent_float_complex_float_pair_gen,
    )
}

// Both `u64`s are positive.
pub fn gaussian_integer_part_precs_gen() -> Generator<(GaussianInteger, u64, u64)> {
    Generator::new(
        &exhaustive_gaussian_integer_part_precs_gen,
        &random_gaussian_integer_part_precs_gen,
        &special_random_gaussian_integer_part_precs_gen,
    )
}

// Both `u64`s are positive, and a rounding mode is `Exact` only if rounding the corresponding part
// to the corresponding precision is exact.
pub fn gaussian_integer_part_precs_and_rms_gen()
-> Generator<(GaussianInteger, u64, u64, RoundingMode, RoundingMode)> {
    Generator::new(
        &exhaustive_gaussian_integer_part_precs_and_rms_gen,
        &random_gaussian_integer_part_precs_and_rms_gen,
        &special_random_gaussian_integer_part_precs_and_rms_gen,
    )
}

// Both `u64`s are positive.
pub fn gaussian_rational_part_precs_gen() -> Generator<(GaussianRational, u64, u64)> {
    Generator::new(
        &exhaustive_gaussian_rational_part_precs_gen,
        &random_gaussian_rational_part_precs_gen,
        &special_random_gaussian_rational_part_precs_gen,
    )
}

// Both `u64`s are positive, and a rounding mode is `Exact` only if rounding the corresponding part
// to the corresponding precision is exact.
pub fn gaussian_rational_part_precs_and_rms_gen()
-> Generator<(GaussianRational, u64, u64, RoundingMode, RoundingMode)> {
    Generator::new(
        &exhaustive_gaussian_rational_part_precs_and_rms_gen,
        &random_gaussian_rational_part_precs_and_rms_gen,
        &special_random_gaussian_rational_part_precs_and_rms_gen,
    )
}

// Both `u64`s are positive.
pub fn complex_big_exponent_float_part_precs_gen() -> Generator<(ComplexBigExponentFloat, u64, u64)>
{
    Generator::new(
        &exhaustive_complex_big_exponent_float_part_precs_gen,
        &random_complex_big_exponent_float_part_precs_gen,
        &special_random_complex_big_exponent_float_part_precs_gen,
    )
}

// Both `u64`s are positive, and a rounding mode is `Exact` only if rounding the corresponding part
// to the corresponding precision is exact.
pub fn complex_big_exponent_float_part_precs_and_rms_gen() -> Generator<(
    ComplexBigExponentFloat,
    u64,
    u64,
    RoundingMode,
    RoundingMode,
)> {
    Generator::new(
        &exhaustive_complex_big_exponent_float_part_precs_and_rms_gen,
        &random_complex_big_exponent_float_part_precs_and_rms_gen,
        &special_random_complex_big_exponent_float_part_precs_and_rms_gen,
    )
}

// Both `u64`s are positive.
pub fn complex_float_pair_part_precs_gen() -> Generator<(ComplexFloat, ComplexFloat, u64, u64)> {
    Generator::new(
        &exhaustive_complex_float_pair_part_precs_gen,
        &random_complex_float_pair_part_precs_gen,
        &special_random_complex_float_pair_part_precs_gen,
    )
}

// Both `u64`s are positive, and a rounding mode is `Exact` only if rounding the corresponding part
// of the sum to the corresponding precision is exact.
pub fn complex_float_pair_part_precs_and_rms_gen_var_1() -> Generator<(
    ComplexFloat,
    ComplexFloat,
    u64,
    u64,
    RoundingMode,
    RoundingMode,
)> {
    Generator::new(
        &exhaustive_complex_float_pair_part_precs_and_rms_gen_var_1,
        &random_complex_float_pair_part_precs_and_rms_gen_var_1,
        &special_random_complex_float_pair_part_precs_and_rms_gen_var_1,
    )
}

// A rounding mode is `Exact` only if the corresponding part of the sum is exact when its precision
// is the maximum precision of the corresponding parts.
pub fn complex_float_pair_rms_gen_var_1()
-> Generator<(ComplexFloat, ComplexFloat, RoundingMode, RoundingMode)> {
    Generator::new(
        &exhaustive_complex_float_pair_rms_gen_var_1,
        &random_complex_float_pair_rms_gen_var_1,
        &special_random_complex_float_pair_rms_gen_var_1,
    )
}

// Both `u64`s are positive, and a rounding mode is `Exact` only if rounding the corresponding part
// of the difference to the corresponding precision is exact.
pub fn complex_float_pair_part_precs_and_rms_gen_var_2() -> Generator<(
    ComplexFloat,
    ComplexFloat,
    u64,
    u64,
    RoundingMode,
    RoundingMode,
)> {
    Generator::new(
        &exhaustive_complex_float_pair_part_precs_and_rms_gen_var_2,
        &random_complex_float_pair_part_precs_and_rms_gen_var_2,
        &special_random_complex_float_pair_part_precs_and_rms_gen_var_2,
    )
}

// A rounding mode is `Exact` only if the corresponding part of the difference is exact when its
// precision is the maximum precision of the corresponding parts.
pub fn complex_float_pair_rms_gen_var_2()
-> Generator<(ComplexFloat, ComplexFloat, RoundingMode, RoundingMode)> {
    Generator::new(
        &exhaustive_complex_float_pair_rms_gen_var_2,
        &random_complex_float_pair_rms_gen_var_2,
        &special_random_complex_float_pair_rms_gen_var_2,
    )
}

// Both `u64`s are positive.
pub fn complex_big_exponent_float_pair_part_precs_gen()
-> Generator<(ComplexBigExponentFloat, ComplexBigExponentFloat, u64, u64)> {
    Generator::new(
        &exhaustive_complex_big_exponent_float_pair_part_precs_gen,
        &random_complex_big_exponent_float_pair_part_precs_gen,
        &special_random_complex_big_exponent_float_pair_part_precs_gen,
    )
}

// Both `u64`s are positive, and a rounding mode is `Exact` only if rounding the corresponding part
// of the sum to the corresponding precision is exact.
pub fn complex_big_exponent_float_pair_part_precs_and_rms_gen_var_1() -> Generator<(
    ComplexBigExponentFloat,
    ComplexBigExponentFloat,
    u64,
    u64,
    RoundingMode,
    RoundingMode,
)> {
    Generator::new(
        &exhaustive_complex_big_exponent_float_pair_part_precs_and_rms_gen_var_1,
        &random_complex_big_exponent_float_pair_part_precs_and_rms_gen_var_1,
        &special_random_complex_big_exponent_float_pair_part_precs_and_rms_gen_var_1,
    )
}

// Both `u64`s are positive, and a rounding mode is `Exact` only if rounding the corresponding part
// of the difference to the corresponding precision is exact.
pub fn complex_big_exponent_float_pair_part_precs_and_rms_gen_var_2() -> Generator<(
    ComplexBigExponentFloat,
    ComplexBigExponentFloat,
    u64,
    u64,
    RoundingMode,
    RoundingMode,
)> {
    Generator::new(
        &exhaustive_complex_big_exponent_float_pair_part_precs_and_rms_gen_var_2,
        &random_complex_big_exponent_float_pair_part_precs_and_rms_gen_var_2,
        &special_random_complex_big_exponent_float_pair_part_precs_and_rms_gen_var_2,
    )
}

// The exponents of all the parts are small.
pub fn complex_big_exponent_float_pair_gen_var_1()
-> Generator<(ComplexBigExponentFloat, ComplexBigExponentFloat)> {
    Generator::new(
        &exhaustive_complex_big_exponent_float_pair_gen_var_1,
        &random_complex_big_exponent_float_pair_gen_var_1,
        &special_random_complex_big_exponent_float_pair_gen_var_1,
    )
}

// The `T` is small, and both `u64`s are positive.
pub fn complex_float_unsigned_part_precs_gen<T: PrimitiveUnsigned>()
-> Generator<(ComplexFloat, T, u64, u64)> {
    Generator::new(
        &exhaustive_complex_float_unsigned_part_precs_gen::<T>,
        &random_complex_float_unsigned_part_precs_gen::<T>,
        &special_random_complex_float_unsigned_part_precs_gen::<T>,
    )
}

// The `T` is small, both `u64`s are positive, and a rounding mode is `Exact` only if rounding the
// corresponding left-shifted part to the corresponding precision is exact.
pub fn complex_float_unsigned_part_precs_and_rms_gen_var_1<T: PrimitiveUnsigned>()
-> Generator<(ComplexFloat, T, u64, u64, RoundingMode, RoundingMode)> {
    Generator::new(
        &exhaustive_complex_float_unsigned_part_precs_and_rms_gen_var_1::<T>,
        &random_complex_float_unsigned_part_precs_and_rms_gen_var_1::<T>,
        &special_random_complex_float_unsigned_part_precs_and_rms_gen_var_1::<T>,
    )
}

// The `T` is small, and a rounding mode is `Exact` only if left-shifting the corresponding part is
// exact.
pub fn complex_float_unsigned_rms_gen_var_1<T: PrimitiveUnsigned>()
-> Generator<(ComplexFloat, T, RoundingMode, RoundingMode)> {
    Generator::new(
        &exhaustive_complex_float_unsigned_rms_gen_var_1::<T>,
        &random_complex_float_unsigned_rms_gen_var_1::<T>,
        &special_random_complex_float_unsigned_rms_gen_var_1::<T>,
    )
}

// The `T` is small, both `u64`s are positive, and a rounding mode is `Exact` only if rounding the
// corresponding right-shifted part to the corresponding precision is exact.
pub fn complex_float_unsigned_part_precs_and_rms_gen_var_2<T: PrimitiveUnsigned>()
-> Generator<(ComplexFloat, T, u64, u64, RoundingMode, RoundingMode)> {
    Generator::new(
        &exhaustive_complex_float_unsigned_part_precs_and_rms_gen_var_2::<T>,
        &random_complex_float_unsigned_part_precs_and_rms_gen_var_2::<T>,
        &special_random_complex_float_unsigned_part_precs_and_rms_gen_var_2::<T>,
    )
}

// The `T` is small, and a rounding mode is `Exact` only if right-shifting the corresponding part is
// exact.
pub fn complex_float_unsigned_rms_gen_var_2<T: PrimitiveUnsigned>()
-> Generator<(ComplexFloat, T, RoundingMode, RoundingMode)> {
    Generator::new(
        &exhaustive_complex_float_unsigned_rms_gen_var_2::<T>,
        &random_complex_float_unsigned_rms_gen_var_2::<T>,
        &special_random_complex_float_unsigned_rms_gen_var_2::<T>,
    )
}

// The `T` is small, and both `u64`s are positive.
pub fn complex_float_signed_part_precs_gen<T: PrimitiveSigned>()
-> Generator<(ComplexFloat, T, u64, u64)> {
    Generator::new(
        &exhaustive_complex_float_signed_part_precs_gen::<T>,
        &random_complex_float_signed_part_precs_gen::<T>,
        &special_random_complex_float_signed_part_precs_gen::<T>,
    )
}

// The `T` is small, both `u64`s are positive, and a rounding mode is `Exact` only if rounding the
// corresponding left-shifted part to the corresponding precision is exact.
pub fn complex_float_signed_part_precs_and_rms_gen_var_1<T: PrimitiveSigned>()
-> Generator<(ComplexFloat, T, u64, u64, RoundingMode, RoundingMode)> {
    Generator::new(
        &exhaustive_complex_float_signed_part_precs_and_rms_gen_var_1::<T>,
        &random_complex_float_signed_part_precs_and_rms_gen_var_1::<T>,
        &special_random_complex_float_signed_part_precs_and_rms_gen_var_1::<T>,
    )
}

// The `T` is small, and a rounding mode is `Exact` only if left-shifting the corresponding part is
// exact.
pub fn complex_float_signed_rms_gen_var_1<T: PrimitiveSigned>()
-> Generator<(ComplexFloat, T, RoundingMode, RoundingMode)> {
    Generator::new(
        &exhaustive_complex_float_signed_rms_gen_var_1::<T>,
        &random_complex_float_signed_rms_gen_var_1::<T>,
        &special_random_complex_float_signed_rms_gen_var_1::<T>,
    )
}

// The `T` is small, both `u64`s are positive, and a rounding mode is `Exact` only if rounding the
// corresponding right-shifted part to the corresponding precision is exact.
pub fn complex_float_signed_part_precs_and_rms_gen_var_2<T: PrimitiveSigned>()
-> Generator<(ComplexFloat, T, u64, u64, RoundingMode, RoundingMode)> {
    Generator::new(
        &exhaustive_complex_float_signed_part_precs_and_rms_gen_var_2::<T>,
        &random_complex_float_signed_part_precs_and_rms_gen_var_2::<T>,
        &special_random_complex_float_signed_part_precs_and_rms_gen_var_2::<T>,
    )
}

// The `T` is small, and a rounding mode is `Exact` only if right-shifting the corresponding part is
// exact.
pub fn complex_float_signed_rms_gen_var_2<T: PrimitiveSigned>()
-> Generator<(ComplexFloat, T, RoundingMode, RoundingMode)> {
    Generator::new(
        &exhaustive_complex_float_signed_rms_gen_var_2::<T>,
        &random_complex_float_signed_rms_gen_var_2::<T>,
        &special_random_complex_float_signed_rms_gen_var_2::<T>,
    )
}

// Both `u64`s are positive.
pub fn complex_float_gaussian_rational_part_precs_gen()
-> Generator<(ComplexFloat, GaussianRational, u64, u64)> {
    Generator::new(
        &exhaustive_complex_float_gaussian_rational_part_precs_gen,
        &random_complex_float_gaussian_rational_part_precs_gen,
        &special_random_complex_float_gaussian_rational_part_precs_gen,
    )
}

// Both `u64`s are positive, and a rounding mode is `Exact` only if rounding the corresponding part
// of the sum to the corresponding precision is exact.
pub fn complex_float_gaussian_rational_part_precs_and_rms_gen_var_1() -> Generator<(
    ComplexFloat,
    GaussianRational,
    u64,
    u64,
    RoundingMode,
    RoundingMode,
)> {
    Generator::new(
        &exhaustive_complex_float_gaussian_rational_part_precs_and_rms_gen_var_1,
        &random_complex_float_gaussian_rational_part_precs_and_rms_gen_var_1,
        &special_random_complex_float_gaussian_rational_part_precs_and_rms_gen_var_1,
    )
}

// A rounding mode is `Exact` only if `ComplexFloat::add_gaussian_rational_round` is exact for the
// corresponding part.
pub fn complex_float_gaussian_rational_rms_gen_var_1()
-> Generator<(ComplexFloat, GaussianRational, RoundingMode, RoundingMode)> {
    Generator::new(
        &exhaustive_complex_float_gaussian_rational_rms_gen_var_1,
        &random_complex_float_gaussian_rational_rms_gen_var_1,
        &special_random_complex_float_gaussian_rational_rms_gen_var_1,
    )
}

// Both `u64`s are positive, and a rounding mode is `Exact` only if rounding the corresponding part
// of the difference to the corresponding precision is exact.
pub fn complex_float_gaussian_rational_part_precs_and_rms_gen_var_2() -> Generator<(
    ComplexFloat,
    GaussianRational,
    u64,
    u64,
    RoundingMode,
    RoundingMode,
)> {
    Generator::new(
        &exhaustive_complex_float_gaussian_rational_part_precs_and_rms_gen_var_2,
        &random_complex_float_gaussian_rational_part_precs_and_rms_gen_var_2,
        &special_random_complex_float_gaussian_rational_part_precs_and_rms_gen_var_2,
    )
}

// A rounding mode is `Exact` only if `ComplexFloat::sub_gaussian_rational_round` is exact for the
// corresponding part.
pub fn complex_float_gaussian_rational_rms_gen_var_2()
-> Generator<(ComplexFloat, GaussianRational, RoundingMode, RoundingMode)> {
    Generator::new(
        &exhaustive_complex_float_gaussian_rational_rms_gen_var_2,
        &random_complex_float_gaussian_rational_rms_gen_var_2,
        &special_random_complex_float_gaussian_rational_rms_gen_var_2,
    )
}

// Both `u64`s are positive.
pub fn complex_big_exponent_float_gaussian_rational_part_precs_gen()
-> Generator<(ComplexBigExponentFloat, GaussianRational, u64, u64)> {
    Generator::new(
        &exhaustive_complex_big_exponent_float_gaussian_rational_part_precs_gen,
        &random_complex_big_exponent_float_gaussian_rational_part_precs_gen,
        &special_random_complex_big_exponent_float_gaussian_rational_part_precs_gen,
    )
}

// Both `u64`s are positive, and a rounding mode is `Exact` only if rounding the corresponding part
// of the sum to the corresponding precision is exact.
pub fn complex_big_exponent_float_gaussian_rational_part_precs_and_rms_gen_var_1() -> Generator<(
    ComplexBigExponentFloat,
    GaussianRational,
    u64,
    u64,
    RoundingMode,
    RoundingMode,
)> {
    Generator::new(
        &exhaustive_complex_big_exponent_float_gaussian_rational_part_precs_and_rms_gen_var_1,
        &random_complex_big_exponent_float_gaussian_rational_part_precs_and_rms_gen_var_1,
        &special_random_complex_big_exponent_float_gaussian_rational_part_precs_and_rms_gen_var_1,
    )
}

// Both `u64`s are positive, and a rounding mode is `Exact` only if rounding the corresponding part
// of the difference to the corresponding precision is exact.
pub fn complex_big_exponent_float_gaussian_rational_part_precs_and_rms_gen_var_2() -> Generator<(
    ComplexBigExponentFloat,
    GaussianRational,
    u64,
    u64,
    RoundingMode,
    RoundingMode,
)> {
    Generator::new(
        &exhaustive_complex_big_exponent_float_gaussian_rational_part_precs_and_rms_gen_var_2,
        &random_complex_big_exponent_float_gaussian_rational_part_precs_and_rms_gen_var_2,
        &special_random_complex_big_exponent_float_gaussian_rational_part_precs_and_rms_gen_var_2,
    )
}

// Both `u64`s are positive.
pub fn complex_float_part_precs_gen() -> Generator<(ComplexFloat, u64, u64)> {
    Generator::new(
        &exhaustive_complex_float_part_precs_gen,
        &random_complex_float_part_precs_gen,
        &special_random_complex_float_part_precs_gen,
    )
}

// Both `u64`s are positive, and a rounding mode is `Exact` only if rounding the corresponding part
// of the square to the corresponding precision is exact.
pub fn complex_float_part_precs_and_rms_gen_var_1()
-> Generator<(ComplexFloat, u64, u64, RoundingMode, RoundingMode)> {
    Generator::new(
        &exhaustive_complex_float_part_precs_and_rms_gen_var_1,
        &random_complex_float_part_precs_and_rms_gen_var_1,
        &special_random_complex_float_part_precs_and_rms_gen_var_1,
    )
}

// A rounding mode is `Exact` only if the corresponding part of the square is exact when its
// precision is the maximum precision of all the parts of the input.
pub fn complex_float_rms_gen_var_1() -> Generator<(ComplexFloat, RoundingMode, RoundingMode)> {
    Generator::new(
        &exhaustive_complex_float_rms_gen_var_1,
        &random_complex_float_rms_gen_var_1,
        &special_random_complex_float_rms_gen_var_1,
    )
}

// Both `u64`s are positive, and a rounding mode is `Exact` only if rounding the corresponding part
// of the product to the corresponding precision is exact.
pub fn complex_float_pair_part_precs_and_rms_gen_var_3() -> Generator<(
    ComplexFloat,
    ComplexFloat,
    u64,
    u64,
    RoundingMode,
    RoundingMode,
)> {
    Generator::new(
        &exhaustive_complex_float_pair_part_precs_and_rms_gen_var_3,
        &random_complex_float_pair_part_precs_and_rms_gen_var_3,
        &special_random_complex_float_pair_part_precs_and_rms_gen_var_3,
    )
}

// A rounding mode is `Exact` only if the corresponding part of the product is exact when its
// precision is the maximum precision of all the parts of the inputs.
pub fn complex_float_pair_rms_gen_var_3()
-> Generator<(ComplexFloat, ComplexFloat, RoundingMode, RoundingMode)> {
    Generator::new(
        &exhaustive_complex_float_pair_rms_gen_var_3,
        &random_complex_float_pair_rms_gen_var_3,
        &special_random_complex_float_pair_rms_gen_var_3,
    )
}

// Both `u64`s are positive, and a rounding mode is `Exact` only if rounding the corresponding part
// of the product to the corresponding precision is exact.
pub fn complex_float_gaussian_rational_part_precs_and_rms_gen_var_3() -> Generator<(
    ComplexFloat,
    GaussianRational,
    u64,
    u64,
    RoundingMode,
    RoundingMode,
)> {
    Generator::new(
        &exhaustive_complex_float_gaussian_rational_part_precs_and_rms_gen_var_3,
        &random_complex_float_gaussian_rational_part_precs_and_rms_gen_var_3,
        &special_random_complex_float_gaussian_rational_part_precs_and_rms_gen_var_3,
    )
}

// A rounding mode is `Exact` only if the corresponding part of the product is exact when its
// precision is the maximum precision of all the parts of the input `ComplexFloat`.
pub fn complex_float_gaussian_rational_rms_gen_var_3()
-> Generator<(ComplexFloat, GaussianRational, RoundingMode, RoundingMode)> {
    Generator::new(
        &exhaustive_complex_float_gaussian_rational_rms_gen_var_3,
        &random_complex_float_gaussian_rational_rms_gen_var_3,
        &special_random_complex_float_gaussian_rational_rms_gen_var_3,
    )
}

// Both `u64`s are positive, and a rounding mode is `Exact` only if rounding the corresponding part
// of the square to the corresponding precision is exact.
pub fn complex_big_exponent_float_part_precs_and_rms_gen_var_1() -> Generator<(
    ComplexBigExponentFloat,
    u64,
    u64,
    RoundingMode,
    RoundingMode,
)> {
    Generator::new(
        &exhaustive_complex_big_exponent_float_part_precs_and_rms_gen_var_1,
        &random_complex_big_exponent_float_part_precs_and_rms_gen_var_1,
        &special_random_complex_big_exponent_float_part_precs_and_rms_gen_var_1,
    )
}

// Both `u64`s are positive, and a rounding mode is `Exact` only if rounding the corresponding part
// of the product to the corresponding precision is exact.
pub fn complex_big_exponent_float_pair_part_precs_and_rms_gen_var_3() -> Generator<(
    ComplexBigExponentFloat,
    ComplexBigExponentFloat,
    u64,
    u64,
    RoundingMode,
    RoundingMode,
)> {
    Generator::new(
        &exhaustive_complex_big_exponent_float_pair_part_precs_and_rms_gen_var_3,
        &random_complex_big_exponent_float_pair_part_precs_and_rms_gen_var_3,
        &special_random_complex_big_exponent_float_pair_part_precs_and_rms_gen_var_3,
    )
}

// Both `u64`s are positive, and a rounding mode is `Exact` only if rounding the corresponding part
// of the product to the corresponding precision is exact.
pub fn complex_big_exponent_float_gaussian_rational_part_precs_and_rms_gen_var_3() -> Generator<(
    ComplexBigExponentFloat,
    GaussianRational,
    u64,
    u64,
    RoundingMode,
    RoundingMode,
)> {
    Generator::new(
        &exhaustive_complex_big_exponent_float_gaussian_rational_part_precs_and_rms_gen_var_3,
        &random_complex_big_exponent_float_gaussian_rational_part_precs_and_rms_gen_var_3,
        &special_random_complex_big_exponent_float_gaussian_rational_part_precs_and_rms_gen_var_3,
    )
}

// The `u64` is positive.
pub fn complex_float_unsigned_pair_gen_var_3() -> Generator<(ComplexFloat, u64)> {
    Generator::new(
        &exhaustive_complex_float_unsigned_pair_gen_var_3,
        &random_complex_float_unsigned_pair_gen_var_3,
        &special_random_complex_float_unsigned_pair_gen_var_3,
    )
}

// The `u64` is positive, and the rounding mode is `Exact` only if rounding the absolute value to
// that precision is exact.
pub fn complex_float_unsigned_rounding_mode_triple_gen_var_1()
-> Generator<(ComplexFloat, u64, RoundingMode)> {
    Generator::new(
        &exhaustive_complex_float_unsigned_rounding_mode_triple_gen_var_1,
        &random_complex_float_unsigned_rounding_mode_triple_gen_var_1,
        &special_random_complex_float_unsigned_rounding_mode_triple_gen_var_1,
    )
}

// The rounding mode is `Exact` only if the absolute value is exact when its precision is the
// maximum precision of the parts of the input.
pub fn complex_float_rounding_mode_pair_gen_var_1() -> Generator<(ComplexFloat, RoundingMode)> {
    Generator::new(
        &exhaustive_complex_float_rounding_mode_pair_gen_var_1,
        &random_complex_float_rounding_mode_pair_gen_var_1,
        &special_random_complex_float_rounding_mode_pair_gen_var_1,
    )
}

// The `u64` is positive, and the rounding mode is `Exact` only if rounding the squared absolute
// value to that precision is exact.
pub fn complex_float_unsigned_rounding_mode_triple_gen_var_2()
-> Generator<(ComplexFloat, u64, RoundingMode)> {
    Generator::new(
        &exhaustive_complex_float_unsigned_rounding_mode_triple_gen_var_2,
        &random_complex_float_unsigned_rounding_mode_triple_gen_var_2,
        &special_random_complex_float_unsigned_rounding_mode_triple_gen_var_2,
    )
}

// The rounding mode is `Exact` only if the squared absolute value is exact when its precision is
// the maximum precision of the parts of the input.
pub fn complex_float_rounding_mode_pair_gen_var_2() -> Generator<(ComplexFloat, RoundingMode)> {
    Generator::new(
        &exhaustive_complex_float_rounding_mode_pair_gen_var_2,
        &random_complex_float_rounding_mode_pair_gen_var_2,
        &special_random_complex_float_rounding_mode_pair_gen_var_2,
    )
}

// The `u64` is positive.
pub fn complex_big_exponent_float_unsigned_pair_gen_var_3()
-> Generator<(ComplexBigExponentFloat, u64)> {
    Generator::new(
        &exhaustive_complex_big_exponent_float_unsigned_pair_gen_var_3,
        &random_complex_big_exponent_float_unsigned_pair_gen_var_3,
        &special_random_complex_big_exponent_float_unsigned_pair_gen_var_3,
    )
}

// The `u64` is positive, and the rounding mode is `Exact` only if rounding the absolute value to
// that precision is exact.
pub fn complex_big_exponent_float_unsigned_rounding_mode_triple_gen_var_1()
-> Generator<(ComplexBigExponentFloat, u64, RoundingMode)> {
    Generator::new(
        &exhaustive_complex_big_exponent_float_unsigned_rounding_mode_triple_gen_var_1,
        &random_complex_big_exponent_float_unsigned_rounding_mode_triple_gen_var_1,
        &special_random_complex_big_exponent_float_unsigned_rounding_mode_triple_gen_var_1,
    )
}

// The `u64` is positive, and the rounding mode is `Exact` only if rounding the squared absolute
// value to that precision is exact.
pub fn complex_big_exponent_float_unsigned_rounding_mode_triple_gen_var_2()
-> Generator<(ComplexBigExponentFloat, u64, RoundingMode)> {
    Generator::new(
        &exhaustive_complex_big_exponent_float_unsigned_rounding_mode_triple_gen_var_2,
        &random_complex_big_exponent_float_unsigned_rounding_mode_triple_gen_var_2,
        &special_random_complex_big_exponent_float_unsigned_rounding_mode_triple_gen_var_2,
    )
}

// Both `u64`s are positive, and a rounding mode is `Exact` only if rounding the corresponding part
// of the reciprocal to the corresponding precision is exact.
pub fn complex_float_part_precs_and_rms_gen_var_2()
-> Generator<(ComplexFloat, u64, u64, RoundingMode, RoundingMode)> {
    Generator::new(
        &exhaustive_complex_float_part_precs_and_rms_gen_var_2,
        &random_complex_float_part_precs_and_rms_gen_var_2,
        &special_random_complex_float_part_precs_and_rms_gen_var_2,
    )
}

// A rounding mode is `Exact` only if the corresponding part of the reciprocal is exact when its
// precision is the maximum precision of all the parts of the input.
pub fn complex_float_rms_gen_var_2() -> Generator<(ComplexFloat, RoundingMode, RoundingMode)> {
    Generator::new(
        &exhaustive_complex_float_rms_gen_var_2,
        &random_complex_float_rms_gen_var_2,
        &special_random_complex_float_rms_gen_var_2,
    )
}

// Both `u64`s are positive, and a rounding mode is `Exact` only if rounding the corresponding part
// of the quotient to the corresponding precision is exact.
pub fn complex_float_pair_part_precs_and_rms_gen_var_4() -> Generator<(
    ComplexFloat,
    ComplexFloat,
    u64,
    u64,
    RoundingMode,
    RoundingMode,
)> {
    Generator::new(
        &exhaustive_complex_float_pair_part_precs_and_rms_gen_var_4,
        &random_complex_float_pair_part_precs_and_rms_gen_var_4,
        &special_random_complex_float_pair_part_precs_and_rms_gen_var_4,
    )
}

// A rounding mode is `Exact` only if the corresponding part of the quotient is exact when its
// precision is the maximum precision of all the parts of the inputs.
pub fn complex_float_pair_rms_gen_var_4()
-> Generator<(ComplexFloat, ComplexFloat, RoundingMode, RoundingMode)> {
    Generator::new(
        &exhaustive_complex_float_pair_rms_gen_var_4,
        &random_complex_float_pair_rms_gen_var_4,
        &special_random_complex_float_pair_rms_gen_var_4,
    )
}

// Both `u64`s are positive, and a rounding mode is `Exact` only if rounding the corresponding part
// of the quotient to the corresponding precision is exact.
pub fn complex_float_gaussian_rational_part_precs_and_rms_gen_var_4() -> Generator<(
    ComplexFloat,
    GaussianRational,
    u64,
    u64,
    RoundingMode,
    RoundingMode,
)> {
    Generator::new(
        &exhaustive_complex_float_gaussian_rational_part_precs_and_rms_gen_var_4,
        &random_complex_float_gaussian_rational_part_precs_and_rms_gen_var_4,
        &special_random_complex_float_gaussian_rational_part_precs_and_rms_gen_var_4,
    )
}

// A rounding mode is `Exact` only if the corresponding part of the quotient is exact when its
// precision is the maximum precision of all the parts of the `ComplexFloat`.
pub fn complex_float_gaussian_rational_rms_gen_var_4()
-> Generator<(ComplexFloat, GaussianRational, RoundingMode, RoundingMode)> {
    Generator::new(
        &exhaustive_complex_float_gaussian_rational_rms_gen_var_4,
        &random_complex_float_gaussian_rational_rms_gen_var_4,
        &special_random_complex_float_gaussian_rational_rms_gen_var_4,
    )
}

// Both `u64`s are positive, and a rounding mode is `Exact` only if rounding the corresponding part
// of the second value divided by the first to the corresponding precision is exact.
pub fn complex_float_gaussian_rational_part_precs_and_rms_gen_var_5() -> Generator<(
    ComplexFloat,
    GaussianRational,
    u64,
    u64,
    RoundingMode,
    RoundingMode,
)> {
    Generator::new(
        &exhaustive_complex_float_gaussian_rational_part_precs_and_rms_gen_var_5,
        &random_complex_float_gaussian_rational_part_precs_and_rms_gen_var_5,
        &special_random_complex_float_gaussian_rational_part_precs_and_rms_gen_var_5,
    )
}

// A rounding mode is `Exact` only if the corresponding part of the second value divided by the
// first is exact when its precision is the maximum precision of all the parts of the
// `ComplexFloat`.
pub fn complex_float_gaussian_rational_rms_gen_var_5()
-> Generator<(ComplexFloat, GaussianRational, RoundingMode, RoundingMode)> {
    Generator::new(
        &exhaustive_complex_float_gaussian_rational_rms_gen_var_5,
        &random_complex_float_gaussian_rational_rms_gen_var_5,
        &special_random_complex_float_gaussian_rational_rms_gen_var_5,
    )
}

// Both `u64`s are positive, and a rounding mode is `Exact` only if rounding the corresponding part
// of the reciprocal to the corresponding precision is exact.
pub fn complex_big_exponent_float_part_precs_and_rms_gen_var_2() -> Generator<(
    ComplexBigExponentFloat,
    u64,
    u64,
    RoundingMode,
    RoundingMode,
)> {
    Generator::new(
        &exhaustive_complex_big_exponent_float_part_precs_and_rms_gen_var_2,
        &random_complex_big_exponent_float_part_precs_and_rms_gen_var_2,
        &special_random_complex_big_exponent_float_part_precs_and_rms_gen_var_2,
    )
}

// Both `u64`s are positive, and a rounding mode is `Exact` only if rounding the corresponding part
// of the quotient to the corresponding precision is exact.
pub fn complex_big_exponent_float_pair_part_precs_and_rms_gen_var_4() -> Generator<(
    ComplexBigExponentFloat,
    ComplexBigExponentFloat,
    u64,
    u64,
    RoundingMode,
    RoundingMode,
)> {
    Generator::new(
        &exhaustive_complex_big_exponent_float_pair_part_precs_and_rms_gen_var_4,
        &random_complex_big_exponent_float_pair_part_precs_and_rms_gen_var_4,
        &special_random_complex_big_exponent_float_pair_part_precs_and_rms_gen_var_4,
    )
}

// Both `u64`s are positive, and a rounding mode is `Exact` only if rounding the corresponding part
// of the quotient to the corresponding precision is exact.
pub fn complex_big_exponent_float_gaussian_rational_part_precs_and_rms_gen_var_4() -> Generator<(
    ComplexBigExponentFloat,
    GaussianRational,
    u64,
    u64,
    RoundingMode,
    RoundingMode,
)> {
    Generator::new(
        &exhaustive_complex_big_exponent_float_gaussian_rational_part_precs_and_rms_gen_var_4,
        &random_complex_big_exponent_float_gaussian_rational_part_precs_and_rms_gen_var_4,
        &special_random_complex_big_exponent_float_gaussian_rational_part_precs_and_rms_gen_var_4,
    )
}

// Both `u64`s are positive, and a rounding mode is `Exact` only if rounding the corresponding part
// of the second value divided by the first to the corresponding precision is exact.
pub fn complex_big_exponent_float_gaussian_rational_part_precs_and_rms_gen_var_5() -> Generator<(
    ComplexBigExponentFloat,
    GaussianRational,
    u64,
    u64,
    RoundingMode,
    RoundingMode,
)> {
    Generator::new(
        &exhaustive_complex_big_exponent_float_gaussian_rational_part_precs_and_rms_gen_var_5,
        &random_complex_big_exponent_float_gaussian_rational_part_precs_and_rms_gen_var_5,
        &special_random_complex_big_exponent_float_gaussian_rational_part_precs_and_rms_gen_var_5,
    )
}

// The second `u64` is positive.
pub fn complex_float_unsigned_unsigned_triple_gen_var_1() -> Generator<(ComplexFloat, u64, u64)> {
    Generator::new(
        &exhaustive_complex_float_unsigned_unsigned_triple_gen_var_1,
        &random_complex_float_unsigned_unsigned_triple_gen_var_1,
        &special_random_complex_float_unsigned_unsigned_triple_gen_var_1,
    )
}

// The second `u64` is positive, and the rounding mode is `Exact` only if the result of
// `ComplexFloat::arg_with_period_prec_round` is exact.
pub fn complex_float_unsigned_unsigned_rounding_mode_quadruple_gen_var_1()
-> Generator<(ComplexFloat, u64, u64, RoundingMode)> {
    Generator::new(
        &exhaustive_complex_float_unsigned_unsigned_rounding_mode_quadruple_gen_var_1,
        &random_complex_float_unsigned_unsigned_rounding_mode_quadruple_gen_var_1,
        &special_random_complex_float_unsigned_unsigned_rounding_mode_quadruple_gen_var_1,
    )
}

// The `u64` is positive, and the rounding mode is `Exact` only if the result of
// `ComplexFloat::arg_prec_round` is exact.
pub fn complex_float_unsigned_rounding_mode_triple_gen_var_3()
-> Generator<(ComplexFloat, u64, RoundingMode)> {
    Generator::new(
        &exhaustive_complex_float_unsigned_rounding_mode_triple_gen_var_3,
        &random_complex_float_unsigned_rounding_mode_triple_gen_var_3,
        &special_random_complex_float_unsigned_rounding_mode_triple_gen_var_3,
    )
}

// The rounding mode is `Exact` only if the result of `ComplexFloat::arg_round` is exact.
pub fn complex_float_rounding_mode_pair_gen_var_3() -> Generator<(ComplexFloat, RoundingMode)> {
    Generator::new(
        &exhaustive_complex_float_rounding_mode_pair_gen_var_3,
        &random_complex_float_rounding_mode_pair_gen_var_3,
        &special_random_complex_float_rounding_mode_pair_gen_var_3,
    )
}

// The `u64` is positive, and the rounding mode is `Exact` only if the result of
// `ComplexFloat::arg_pi_prec_round` is exact.
pub fn complex_float_unsigned_rounding_mode_triple_gen_var_4()
-> Generator<(ComplexFloat, u64, RoundingMode)> {
    Generator::new(
        &exhaustive_complex_float_unsigned_rounding_mode_triple_gen_var_4,
        &random_complex_float_unsigned_rounding_mode_triple_gen_var_4,
        &special_random_complex_float_unsigned_rounding_mode_triple_gen_var_4,
    )
}

// The rounding mode is `Exact` only if the result of `ComplexFloat::arg_pi_round` is exact.
pub fn complex_float_rounding_mode_pair_gen_var_4() -> Generator<(ComplexFloat, RoundingMode)> {
    Generator::new(
        &exhaustive_complex_float_rounding_mode_pair_gen_var_4,
        &random_complex_float_rounding_mode_pair_gen_var_4,
        &special_random_complex_float_rounding_mode_pair_gen_var_4,
    )
}

// The rounding mode is `Exact` only if the result of `ComplexFloat::arg_with_period_round` is
// exact.
pub fn complex_float_unsigned_rounding_mode_triple_gen_var_5()
-> Generator<(ComplexFloat, u64, RoundingMode)> {
    Generator::new(
        &exhaustive_complex_float_unsigned_rounding_mode_triple_gen_var_5,
        &random_complex_float_unsigned_rounding_mode_triple_gen_var_5,
        &special_random_complex_float_unsigned_rounding_mode_triple_gen_var_5,
    )
}

// The second `u64` is positive.
pub fn complex_big_exponent_float_unsigned_unsigned_triple_gen_var_1()
-> Generator<(ComplexBigExponentFloat, u64, u64)> {
    Generator::new(
        &exhaustive_complex_big_exponent_float_unsigned_unsigned_triple_gen_var_1,
        &random_complex_big_exponent_float_unsigned_unsigned_triple_gen_var_1,
        &special_random_complex_big_exponent_float_unsigned_unsigned_triple_gen_var_1,
    )
}

// The second `u64` is positive, and the rounding mode is `Exact` only if the result of
// `ComplexBigExponentFloat::arg_with_period_prec_round` is exact.
pub fn complex_big_exponent_float_unsigned_unsigned_rounding_mode_quadruple_gen_var_1()
-> Generator<(ComplexBigExponentFloat, u64, u64, RoundingMode)> {
    Generator::new(
        &exhaustive_complex_big_exponent_float_unsigned_unsigned_rounding_mode_quadruple_gen_var_1,
        &random_complex_big_exponent_float_unsigned_unsigned_rounding_mode_quadruple_gen_var_1,
        &special_random_complex_big_exponent_float_unsigned_unsigned_rounding_mode_quadruple_gen_var_1,
    )
}

// The `u64` is positive, and the rounding mode is `Exact` only if the result of
// `ComplexBigExponentFloat::arg_prec_round` is exact.
pub fn complex_big_exponent_float_unsigned_rounding_mode_triple_gen_var_3()
-> Generator<(ComplexBigExponentFloat, u64, RoundingMode)> {
    Generator::new(
        &exhaustive_complex_big_exponent_float_unsigned_rounding_mode_triple_gen_var_3,
        &random_complex_big_exponent_float_unsigned_rounding_mode_triple_gen_var_3,
        &special_random_complex_big_exponent_float_unsigned_rounding_mode_triple_gen_var_3,
    )
}

// The `u64` is positive, and the rounding mode is `Exact` only if the result of
// `ComplexBigExponentFloat::arg_pi_prec_round` is exact.
pub fn complex_big_exponent_float_unsigned_rounding_mode_triple_gen_var_4()
-> Generator<(ComplexBigExponentFloat, u64, RoundingMode)> {
    Generator::new(
        &exhaustive_complex_big_exponent_float_unsigned_rounding_mode_triple_gen_var_4,
        &random_complex_big_exponent_float_unsigned_rounding_mode_triple_gen_var_4,
        &special_random_complex_big_exponent_float_unsigned_rounding_mode_triple_gen_var_4,
    )
}

// The second and third `u64`s are positive.
pub fn complex_float_period_part_precs_gen() -> Generator<(ComplexFloat, u64, u64, u64)> {
    Generator::new(
        &exhaustive_complex_float_period_part_precs_gen,
        &random_complex_float_period_part_precs_gen,
        &special_random_complex_float_period_part_precs_gen,
    )
}

// Both `u64`s are positive, and a rounding mode is `Exact` only if the corresponding result of
// `ComplexFloat::polar_form_prec_round` is exact.
pub fn complex_float_part_precs_and_rms_gen_var_3()
-> Generator<(ComplexFloat, u64, u64, RoundingMode, RoundingMode)> {
    Generator::new(
        &exhaustive_complex_float_part_precs_and_rms_gen_var_3,
        &random_complex_float_part_precs_and_rms_gen_var_3,
        &special_random_complex_float_part_precs_and_rms_gen_var_3,
    )
}

// Both `u64`s are positive, and a rounding mode is `Exact` only if the corresponding result of
// `ComplexFloat::polar_form_pi_prec_round` is exact.
pub fn complex_float_part_precs_and_rms_gen_var_4()
-> Generator<(ComplexFloat, u64, u64, RoundingMode, RoundingMode)> {
    Generator::new(
        &exhaustive_complex_float_part_precs_and_rms_gen_var_4,
        &random_complex_float_part_precs_and_rms_gen_var_4,
        &special_random_complex_float_part_precs_and_rms_gen_var_4,
    )
}

// The second and third `u64`s are positive, and a rounding mode is `Exact` only if the
// corresponding result of `ComplexFloat::polar_form_with_period_prec_round` is exact.
pub fn complex_float_period_part_precs_and_rms_gen()
-> Generator<(ComplexFloat, u64, u64, u64, RoundingMode, RoundingMode)> {
    Generator::new(
        &exhaustive_complex_float_period_part_precs_and_rms_gen,
        &random_complex_float_period_part_precs_and_rms_gen,
        &special_random_complex_float_period_part_precs_and_rms_gen,
    )
}

// A rounding mode is `Exact` only if the corresponding result of `ComplexFloat::polar_form_round`
// is exact.
pub fn complex_float_rms_gen_var_3() -> Generator<(ComplexFloat, RoundingMode, RoundingMode)> {
    Generator::new(
        &exhaustive_complex_float_rms_gen_var_3,
        &random_complex_float_rms_gen_var_3,
        &special_random_complex_float_rms_gen_var_3,
    )
}

// A rounding mode is `Exact` only if the corresponding result of
// `ComplexFloat::polar_form_pi_round` is exact.
pub fn complex_float_rms_gen_var_4() -> Generator<(ComplexFloat, RoundingMode, RoundingMode)> {
    Generator::new(
        &exhaustive_complex_float_rms_gen_var_4,
        &random_complex_float_rms_gen_var_4,
        &special_random_complex_float_rms_gen_var_4,
    )
}

// A rounding mode is `Exact` only if the corresponding result of
// `ComplexFloat::polar_form_with_period_round` is exact.
pub fn complex_float_period_rms_gen() -> Generator<(ComplexFloat, u64, RoundingMode, RoundingMode)>
{
    Generator::new(
        &exhaustive_complex_float_period_rms_gen,
        &random_complex_float_period_rms_gen,
        &special_random_complex_float_period_rms_gen,
    )
}

// The second and third `u64`s are positive.
pub fn complex_big_exponent_float_period_part_precs_gen()
-> Generator<(ComplexBigExponentFloat, u64, u64, u64)> {
    Generator::new(
        &exhaustive_complex_big_exponent_float_period_part_precs_gen,
        &random_complex_big_exponent_float_period_part_precs_gen,
        &special_random_complex_big_exponent_float_period_part_precs_gen,
    )
}

// Both `u64`s are positive, and a rounding mode is `Exact` only if the corresponding result of
// `ComplexBigExponentFloat::polar_form_prec_round` is exact.
pub fn complex_big_exponent_float_part_precs_and_rms_gen_var_3() -> Generator<(
    ComplexBigExponentFloat,
    u64,
    u64,
    RoundingMode,
    RoundingMode,
)> {
    Generator::new(
        &exhaustive_complex_big_exponent_float_part_precs_and_rms_gen_var_3,
        &random_complex_big_exponent_float_part_precs_and_rms_gen_var_3,
        &special_random_complex_big_exponent_float_part_precs_and_rms_gen_var_3,
    )
}

// Both `u64`s are positive, and a rounding mode is `Exact` only if the corresponding result of
// `ComplexBigExponentFloat::polar_form_pi_prec_round` is exact.
pub fn complex_big_exponent_float_part_precs_and_rms_gen_var_4() -> Generator<(
    ComplexBigExponentFloat,
    u64,
    u64,
    RoundingMode,
    RoundingMode,
)> {
    Generator::new(
        &exhaustive_complex_big_exponent_float_part_precs_and_rms_gen_var_4,
        &random_complex_big_exponent_float_part_precs_and_rms_gen_var_4,
        &special_random_complex_big_exponent_float_part_precs_and_rms_gen_var_4,
    )
}

// The second and third `u64`s are positive, and a rounding mode is `Exact` only if the
// corresponding result of `ComplexBigExponentFloat::polar_form_with_period_prec_round` is exact.
pub fn complex_big_exponent_float_period_part_precs_and_rms_gen() -> Generator<(
    ComplexBigExponentFloat,
    u64,
    u64,
    u64,
    RoundingMode,
    RoundingMode,
)> {
    Generator::new(
        &exhaustive_complex_big_exponent_float_period_part_precs_and_rms_gen,
        &random_complex_big_exponent_float_period_part_precs_and_rms_gen,
        &special_random_complex_big_exponent_float_period_part_precs_and_rms_gen,
    )
}

// Both `u64`s are positive.
pub fn float_pair_part_precs_gen() -> Generator<(Float, Float, u64, u64)> {
    Generator::new(
        &exhaustive_float_pair_part_precs_gen,
        &random_float_pair_part_precs_gen,
        &special_random_float_pair_part_precs_gen,
    )
}

// The second and third `u64`s are positive.
pub fn float_pair_period_part_precs_gen() -> Generator<(Float, Float, u64, u64, u64)> {
    Generator::new(
        &exhaustive_float_pair_period_part_precs_gen,
        &random_float_pair_period_part_precs_gen,
        &special_random_float_pair_period_part_precs_gen,
    )
}

// Both `u64`s are positive, and a rounding mode is `Exact` only if the corresponding part of the
// result of `ComplexFloat::from_polar_form_prec_round` is exact.
pub fn float_pair_part_precs_and_rms_gen_var_1()
-> Generator<(Float, Float, u64, u64, RoundingMode, RoundingMode)> {
    Generator::new(
        &exhaustive_float_pair_part_precs_and_rms_gen_var_1,
        &random_float_pair_part_precs_and_rms_gen_var_1,
        &special_random_float_pair_part_precs_and_rms_gen_var_1,
    )
}

// Both `u64`s are positive, and a rounding mode is `Exact` only if the corresponding part of the
// result of `ComplexFloat::from_polar_form_pi_prec_round` is exact.
pub fn float_pair_part_precs_and_rms_gen_var_2()
-> Generator<(Float, Float, u64, u64, RoundingMode, RoundingMode)> {
    Generator::new(
        &exhaustive_float_pair_part_precs_and_rms_gen_var_2,
        &random_float_pair_part_precs_and_rms_gen_var_2,
        &special_random_float_pair_part_precs_and_rms_gen_var_2,
    )
}

// The second and third `u64`s are positive, and a rounding mode is `Exact` only if the
// corresponding part of the result of `ComplexFloat::from_polar_form_with_period_prec_round` is
// exact.
pub fn float_pair_period_part_precs_and_rms_gen()
-> Generator<(Float, Float, u64, u64, u64, RoundingMode, RoundingMode)> {
    Generator::new(
        &exhaustive_float_pair_period_part_precs_and_rms_gen,
        &random_float_pair_period_part_precs_and_rms_gen,
        &special_random_float_pair_period_part_precs_and_rms_gen,
    )
}

// A rounding mode is `Exact` only if the corresponding part of the result of
// `ComplexFloat::from_polar_form_round` is exact.
pub fn float_pair_rms_gen_var_1() -> Generator<(Float, Float, RoundingMode, RoundingMode)> {
    Generator::new(
        &exhaustive_float_pair_rms_gen_var_1,
        &random_float_pair_rms_gen_var_1,
        &special_random_float_pair_rms_gen_var_1,
    )
}

// A rounding mode is `Exact` only if the corresponding part of the result of
// `ComplexFloat::from_polar_form_pi_round` is exact.
pub fn float_pair_rms_gen_var_2() -> Generator<(Float, Float, RoundingMode, RoundingMode)> {
    Generator::new(
        &exhaustive_float_pair_rms_gen_var_2,
        &random_float_pair_rms_gen_var_2,
        &special_random_float_pair_rms_gen_var_2,
    )
}

// A rounding mode is `Exact` only if the corresponding part of the result of
// `ComplexFloat::from_polar_form_with_period_round` is exact.
pub fn float_pair_period_rms_gen() -> Generator<(Float, Float, u64, RoundingMode, RoundingMode)> {
    Generator::new(
        &exhaustive_float_pair_period_rms_gen,
        &random_float_pair_period_rms_gen,
        &special_random_float_pair_period_rms_gen,
    )
}

// Both `u64`s are positive.
pub fn big_exponent_float_pair_part_precs_gen()
-> Generator<(BigExponentFloat, BigExponentFloat, u64, u64)> {
    Generator::new(
        &exhaustive_big_exponent_float_pair_part_precs_gen,
        &random_big_exponent_float_pair_part_precs_gen,
        &special_random_big_exponent_float_pair_part_precs_gen,
    )
}

// Both `u64`s are positive. The second `BigExponentFloat` is small enough for a trigonometric
// function to take it as an angle in radians.
pub fn big_exponent_float_pair_part_precs_gen_var_1()
-> Generator<(BigExponentFloat, BigExponentFloat, u64, u64)> {
    Generator::new(
        &exhaustive_big_exponent_float_pair_part_precs_gen_var_1,
        &random_big_exponent_float_pair_part_precs_gen_var_1,
        &special_random_big_exponent_float_pair_part_precs_gen_var_1,
    )
}

// The second and third `u64`s are positive.
pub fn big_exponent_float_pair_period_part_precs_gen()
-> Generator<(BigExponentFloat, BigExponentFloat, u64, u64, u64)> {
    Generator::new(
        &exhaustive_big_exponent_float_pair_period_part_precs_gen,
        &random_big_exponent_float_pair_period_part_precs_gen,
        &special_random_big_exponent_float_pair_period_part_precs_gen,
    )
}

// Both `u64`s are positive, and a rounding mode is `Exact` only if the corresponding part of the
// result of `ComplexBigExponentFloat::from_polar_form_prec_round` is exact. The second
// `BigExponentFloat` is small enough for a trigonometric function to take it as an angle in
// radians.
pub fn big_exponent_float_pair_part_precs_and_rms_gen_var_1() -> Generator<(
    BigExponentFloat,
    BigExponentFloat,
    u64,
    u64,
    RoundingMode,
    RoundingMode,
)> {
    Generator::new(
        &exhaustive_big_exponent_float_pair_part_precs_and_rms_gen_var_1,
        &random_big_exponent_float_pair_part_precs_and_rms_gen_var_1,
        &special_random_big_exponent_float_pair_part_precs_and_rms_gen_var_1,
    )
}

// Both `u64`s are positive, and a rounding mode is `Exact` only if the corresponding part of the
// result of `ComplexBigExponentFloat::from_polar_form_pi_prec_round` is exact.
pub fn big_exponent_float_pair_part_precs_and_rms_gen_var_2() -> Generator<(
    BigExponentFloat,
    BigExponentFloat,
    u64,
    u64,
    RoundingMode,
    RoundingMode,
)> {
    Generator::new(
        &exhaustive_big_exponent_float_pair_part_precs_and_rms_gen_var_2,
        &random_big_exponent_float_pair_part_precs_and_rms_gen_var_2,
        &special_random_big_exponent_float_pair_part_precs_and_rms_gen_var_2,
    )
}

// The second and third `u64`s are positive, and a rounding mode is `Exact` only if the
// corresponding part of the result of
// `ComplexBigExponentFloat::from_polar_form_with_period_prec_round` is exact.
pub fn big_exponent_float_pair_period_part_precs_and_rms_gen() -> Generator<(
    BigExponentFloat,
    BigExponentFloat,
    u64,
    u64,
    u64,
    RoundingMode,
    RoundingMode,
)> {
    Generator::new(
        &exhaustive_big_exponent_float_pair_period_part_precs_and_rms_gen,
        &random_big_exponent_float_pair_period_part_precs_and_rms_gen,
        &special_random_big_exponent_float_pair_period_part_precs_and_rms_gen,
    )
}

// Both `u64`s are positive, and a rounding mode is `Exact` only if rounding the corresponding part
// to the corresponding precision is exact.
pub fn complex_float_part_precs_and_rms_gen_var_5()
-> Generator<(ComplexFloat, u64, u64, RoundingMode, RoundingMode)> {
    Generator::new(
        &exhaustive_complex_float_part_precs_and_rms_gen_var_5,
        &random_complex_float_part_precs_and_rms_gen_var_5,
        &special_random_complex_float_part_precs_and_rms_gen_var_5,
    )
}

// All `Vec`s.
pub fn complex_float_vec_gen() -> Generator<Vec<ComplexFloat>> {
    Generator::new(
        &exhaustive_complex_float_vec_gen,
        &random_complex_float_vec_gen,
        &special_random_complex_float_vec_gen,
    )
}

// Both `u64`s are positive.
pub fn complex_float_vec_part_precs_gen() -> Generator<(Vec<ComplexFloat>, u64, u64)> {
    Generator::new(
        &exhaustive_complex_float_vec_part_precs_gen,
        &random_complex_float_vec_part_precs_gen,
        &special_random_complex_float_vec_part_precs_gen,
    )
}

// Both `u64`s are positive, and a rounding mode is `Exact` only if the corresponding part of the
// result of `ComplexFloat::sum_prec_round` is exact.
pub fn complex_float_vec_part_precs_and_rms_gen_var_1()
-> Generator<(Vec<ComplexFloat>, u64, u64, RoundingMode, RoundingMode)> {
    Generator::new(
        &exhaustive_complex_float_vec_part_precs_and_rms_gen_var_1,
        &random_complex_float_vec_part_precs_and_rms_gen_var_1,
        &special_random_complex_float_vec_part_precs_and_rms_gen_var_1,
    )
}

// A rounding mode is `Exact` only if the corresponding part of the result of
// `ComplexFloat::sum_round` is exact.
pub fn complex_float_vec_rms_gen_var_1()
-> Generator<(Vec<ComplexFloat>, RoundingMode, RoundingMode)> {
    Generator::new(
        &exhaustive_complex_float_vec_rms_gen_var_1,
        &random_complex_float_vec_rms_gen_var_1,
        &special_random_complex_float_vec_rms_gen_var_1,
    )
}

// The slices have the same length.
pub fn complex_float_vec_pair_gen() -> Generator<(Vec<ComplexFloat>, Vec<ComplexFloat>)> {
    Generator::new(
        &exhaustive_complex_float_vec_pair_gen,
        &random_complex_float_vec_pair_gen,
        &special_random_complex_float_vec_pair_gen,
    )
}

// Both `u64`s are positive. The slices have the same length.
pub fn complex_float_vec_pair_part_precs_gen()
-> Generator<(Vec<ComplexFloat>, Vec<ComplexFloat>, u64, u64)> {
    Generator::new(
        &exhaustive_complex_float_vec_pair_part_precs_gen,
        &random_complex_float_vec_pair_part_precs_gen,
        &special_random_complex_float_vec_pair_part_precs_gen,
    )
}

// Both `u64`s are positive, and a rounding mode is `Exact` only if the corresponding part of the
// result of `ComplexFloat::dot_prec_round` is exact. The slices have the same length.
pub fn complex_float_vec_pair_part_precs_and_rms_gen_var_1() -> Generator<(
    Vec<ComplexFloat>,
    Vec<ComplexFloat>,
    u64,
    u64,
    RoundingMode,
    RoundingMode,
)> {
    Generator::new(
        &exhaustive_complex_float_vec_pair_part_precs_and_rms_gen_var_1,
        &random_complex_float_vec_pair_part_precs_and_rms_gen_var_1,
        &special_random_complex_float_vec_pair_part_precs_and_rms_gen_var_1,
    )
}

// A rounding mode is `Exact` only if the corresponding part of the result of
// `ComplexFloat::dot_round` is exact. The slices have the same length.
pub fn complex_float_vec_pair_rms_gen_var_1() -> Generator<(
    Vec<ComplexFloat>,
    Vec<ComplexFloat>,
    RoundingMode,
    RoundingMode,
)> {
    Generator::new(
        &exhaustive_complex_float_vec_pair_rms_gen_var_1,
        &random_complex_float_vec_pair_rms_gen_var_1,
        &special_random_complex_float_vec_pair_rms_gen_var_1,
    )
}

// Both `u64`s are positive.
pub fn complex_float_triple_part_precs_gen()
-> Generator<(ComplexFloat, ComplexFloat, ComplexFloat, u64, u64)> {
    Generator::new(
        &exhaustive_complex_float_triple_part_precs_gen,
        &random_complex_float_triple_part_precs_gen,
        &special_random_complex_float_triple_part_precs_gen,
    )
}

// Both `u64`s are positive, and a rounding mode is `Exact` only if the corresponding part of the
// result of `ComplexFloat::add_mul_prec_round` is exact.
pub fn complex_float_triple_part_precs_and_rms_gen_var_1() -> Generator<(
    ComplexFloat,
    ComplexFloat,
    ComplexFloat,
    u64,
    u64,
    RoundingMode,
    RoundingMode,
)> {
    Generator::new(
        &exhaustive_complex_float_triple_part_precs_and_rms_gen_var_1,
        &random_complex_float_triple_part_precs_and_rms_gen_var_1,
        &special_random_complex_float_triple_part_precs_and_rms_gen_var_1,
    )
}

// A rounding mode is `Exact` only if the corresponding part of the result of
// `ComplexFloat::add_mul_round` is exact.
pub fn complex_float_triple_rms_gen_var_1() -> Generator<(
    ComplexFloat,
    ComplexFloat,
    ComplexFloat,
    RoundingMode,
    RoundingMode,
)> {
    Generator::new(
        &exhaustive_complex_float_triple_rms_gen_var_1,
        &random_complex_float_triple_rms_gen_var_1,
        &special_random_complex_float_triple_rms_gen_var_1,
    )
}

// Both `u64`s are positive, and a rounding mode is `Exact` only if rounding the corresponding part
// to the corresponding precision is exact.
pub fn complex_big_exponent_float_part_precs_and_rms_gen_var_5() -> Generator<(
    ComplexBigExponentFloat,
    u64,
    u64,
    RoundingMode,
    RoundingMode,
)> {
    Generator::new(
        &exhaustive_complex_big_exponent_float_part_precs_and_rms_gen_var_5,
        &random_complex_big_exponent_float_part_precs_and_rms_gen_var_5,
        &special_random_complex_big_exponent_float_part_precs_and_rms_gen_var_5,
    )
}

// All `Vec`s.
pub fn complex_big_exponent_float_vec_gen() -> Generator<Vec<ComplexBigExponentFloat>> {
    Generator::new(
        &exhaustive_complex_big_exponent_float_vec_gen,
        &random_complex_big_exponent_float_vec_gen,
        &special_random_complex_big_exponent_float_vec_gen,
    )
}

// The exponents of all the parts are small.
pub fn complex_big_exponent_float_vec_gen_var_1() -> Generator<Vec<ComplexBigExponentFloat>> {
    Generator::new(
        &exhaustive_complex_big_exponent_float_vec_gen_var_1,
        &random_complex_big_exponent_float_vec_gen_var_1,
        &special_random_complex_big_exponent_float_vec_gen_var_1,
    )
}

// Both `u64`s are positive.
pub fn complex_big_exponent_float_vec_part_precs_gen()
-> Generator<(Vec<ComplexBigExponentFloat>, u64, u64)> {
    Generator::new(
        &exhaustive_complex_big_exponent_float_vec_part_precs_gen,
        &random_complex_big_exponent_float_vec_part_precs_gen,
        &special_random_complex_big_exponent_float_vec_part_precs_gen,
    )
}

// Both `u64`s are positive, and a rounding mode is `Exact` only if the corresponding part of the
// result of `ComplexBigExponentFloat::sum_prec_round` is exact.
pub fn complex_big_exponent_float_vec_part_precs_and_rms_gen_var_1() -> Generator<(
    Vec<ComplexBigExponentFloat>,
    u64,
    u64,
    RoundingMode,
    RoundingMode,
)> {
    Generator::new(
        &exhaustive_complex_big_exponent_float_vec_part_precs_and_rms_gen_var_1,
        &random_complex_big_exponent_float_vec_part_precs_and_rms_gen_var_1,
        &special_random_complex_big_exponent_float_vec_part_precs_and_rms_gen_var_1,
    )
}

// The slices have the same length.
pub fn complex_big_exponent_float_vec_pair_gen()
-> Generator<(Vec<ComplexBigExponentFloat>, Vec<ComplexBigExponentFloat>)> {
    Generator::new(
        &exhaustive_complex_big_exponent_float_vec_pair_gen,
        &random_complex_big_exponent_float_vec_pair_gen,
        &special_random_complex_big_exponent_float_vec_pair_gen,
    )
}

// The exponents of all the parts are small.
pub fn complex_big_exponent_float_vec_pair_gen_var_1()
-> Generator<(Vec<ComplexBigExponentFloat>, Vec<ComplexBigExponentFloat>)> {
    Generator::new(
        &exhaustive_complex_big_exponent_float_vec_pair_gen_var_1,
        &random_complex_big_exponent_float_vec_pair_gen_var_1,
        &special_random_complex_big_exponent_float_vec_pair_gen_var_1,
    )
}

// Both `u64`s are positive. The slices have the same length.
pub fn complex_big_exponent_float_vec_pair_part_precs_gen() -> Generator<(
    Vec<ComplexBigExponentFloat>,
    Vec<ComplexBigExponentFloat>,
    u64,
    u64,
)> {
    Generator::new(
        &exhaustive_complex_big_exponent_float_vec_pair_part_precs_gen,
        &random_complex_big_exponent_float_vec_pair_part_precs_gen,
        &special_random_complex_big_exponent_float_vec_pair_part_precs_gen,
    )
}

// Both `u64`s are positive, and a rounding mode is `Exact` only if the corresponding part of the
// result of `ComplexBigExponentFloat::dot_prec_round` is exact. The slices have the same length.
pub fn complex_big_exponent_float_vec_pair_part_precs_and_rms_gen_var_1() -> Generator<(
    Vec<ComplexBigExponentFloat>,
    Vec<ComplexBigExponentFloat>,
    u64,
    u64,
    RoundingMode,
    RoundingMode,
)> {
    Generator::new(
        &exhaustive_complex_big_exponent_float_vec_pair_part_precs_and_rms_gen_var_1,
        &random_complex_big_exponent_float_vec_pair_part_precs_and_rms_gen_var_1,
        &special_random_complex_big_exponent_float_vec_pair_part_precs_and_rms_gen_var_1,
    )
}

// The exponents of all the parts are small.
pub fn complex_big_exponent_float_triple_gen_var_1() -> Generator<(
    ComplexBigExponentFloat,
    ComplexBigExponentFloat,
    ComplexBigExponentFloat,
)> {
    Generator::new(
        &exhaustive_complex_big_exponent_float_triple_gen_var_1,
        &random_complex_big_exponent_float_triple_gen_var_1,
        &special_random_complex_big_exponent_float_triple_gen_var_1,
    )
}

// Both `u64`s are positive.
pub fn complex_big_exponent_float_triple_part_precs_gen() -> Generator<(
    ComplexBigExponentFloat,
    ComplexBigExponentFloat,
    ComplexBigExponentFloat,
    u64,
    u64,
)> {
    Generator::new(
        &exhaustive_complex_big_exponent_float_triple_part_precs_gen,
        &random_complex_big_exponent_float_triple_part_precs_gen,
        &special_random_complex_big_exponent_float_triple_part_precs_gen,
    )
}

// Both `u64`s are positive, and a rounding mode is `Exact` only if the corresponding part of the
// result of `ComplexBigExponentFloat::add_mul_prec_round` is exact.
pub fn complex_big_exponent_float_triple_part_precs_and_rms_gen_var_1() -> Generator<(
    ComplexBigExponentFloat,
    ComplexBigExponentFloat,
    ComplexBigExponentFloat,
    u64,
    u64,
    RoundingMode,
    RoundingMode,
)> {
    Generator::new(
        &exhaustive_complex_big_exponent_float_triple_part_precs_and_rms_gen_var_1,
        &random_complex_big_exponent_float_triple_part_precs_and_rms_gen_var_1,
        &special_random_complex_big_exponent_float_triple_part_precs_and_rms_gen_var_1,
    )
}

// Both `u64`s are positive, and a rounding mode is `Exact` only if the corresponding part of the
// result of `ComplexFloat::sqrt_prec_round` is exact.
pub fn complex_float_part_precs_and_rms_gen_var_6()
-> Generator<(ComplexFloat, u64, u64, RoundingMode, RoundingMode)> {
    Generator::new(
        &exhaustive_complex_float_part_precs_and_rms_gen_var_6,
        &random_complex_float_part_precs_and_rms_gen_var_6,
        &special_random_complex_float_part_precs_and_rms_gen_var_6,
    )
}

// A rounding mode is `Exact` only if the corresponding part of the result of
// `ComplexFloat::sqrt_round` is exact.
pub fn complex_float_rms_gen_var_5() -> Generator<(ComplexFloat, RoundingMode, RoundingMode)> {
    Generator::new(
        &exhaustive_complex_float_rms_gen_var_5,
        &random_complex_float_rms_gen_var_5,
        &special_random_complex_float_rms_gen_var_5,
    )
}

// Both `u64`s are positive, and a rounding mode is `Exact` only if the corresponding part of the
// result of `ComplexBigExponentFloat::sqrt_prec_round` is exact.
pub fn complex_big_exponent_float_part_precs_and_rms_gen_var_6() -> Generator<(
    ComplexBigExponentFloat,
    u64,
    u64,
    RoundingMode,
    RoundingMode,
)> {
    Generator::new(
        &exhaustive_complex_big_exponent_float_part_precs_and_rms_gen_var_6,
        &random_complex_big_exponent_float_part_precs_and_rms_gen_var_6,
        &special_random_complex_big_exponent_float_part_precs_and_rms_gen_var_6,
    )
}

// Both `u64`s are positive, and a rounding mode is `Exact` only if the corresponding part of the
// result of `ComplexFloat::exp_prec_round` is exact.
pub fn complex_float_part_precs_and_rms_gen_var_7()
-> Generator<(ComplexFloat, u64, u64, RoundingMode, RoundingMode)> {
    Generator::new(
        &exhaustive_complex_float_part_precs_and_rms_gen_var_7,
        &random_complex_float_part_precs_and_rms_gen_var_7,
        &special_random_complex_float_part_precs_and_rms_gen_var_7,
    )
}

// A rounding mode is `Exact` only if the corresponding part of the result of
// `ComplexFloat::exp_round` is exact.
pub fn complex_float_rms_gen_var_6() -> Generator<(ComplexFloat, RoundingMode, RoundingMode)> {
    Generator::new(
        &exhaustive_complex_float_rms_gen_var_6,
        &random_complex_float_rms_gen_var_6,
        &special_random_complex_float_rms_gen_var_6,
    )
}

// Both `u64`s are positive, and a rounding mode is `Exact` only if the corresponding part of the
// result of `ComplexBigExponentFloat::exp_prec_round` is exact. The parts are small enough for
// their exponentials, sines, and cosines to be computed.
pub fn complex_big_exponent_float_part_precs_and_rms_gen_var_7() -> Generator<(
    ComplexBigExponentFloat,
    u64,
    u64,
    RoundingMode,
    RoundingMode,
)> {
    Generator::new(
        &exhaustive_complex_big_exponent_float_part_precs_and_rms_gen_var_7,
        &random_complex_big_exponent_float_part_precs_and_rms_gen_var_7,
        &special_random_complex_big_exponent_float_part_precs_and_rms_gen_var_7,
    )
}

// Both `u64`s are positive, and the parts are small enough for their exponentials, sines, and
// cosines to be computed.
pub fn complex_big_exponent_float_part_precs_gen_var_1()
-> Generator<(ComplexBigExponentFloat, u64, u64)> {
    Generator::new(
        &exhaustive_complex_big_exponent_float_part_precs_gen_var_1,
        &random_complex_big_exponent_float_part_precs_gen_var_1,
        &special_random_complex_big_exponent_float_part_precs_gen_var_1,
    )
}

// The `u64` is positive.
pub fn gaussian_rational_unsigned_pair_gen_var_1() -> Generator<(GaussianRational, u64)> {
    Generator::new(
        &exhaustive_gaussian_rational_unsigned_pair_gen_var_1,
        &random_gaussian_rational_unsigned_pair_gen_var_1,
        &special_random_gaussian_rational_unsigned_pair_gen_var_1,
    )
}

// The last `u64` is positive.
pub fn gaussian_rational_unsigned_unsigned_triple_gen_var_1()
-> Generator<(GaussianRational, u64, u64)> {
    Generator::new(
        &exhaustive_gaussian_rational_unsigned_unsigned_triple_gen_var_1,
        &random_gaussian_rational_unsigned_unsigned_triple_gen_var_1,
        &special_random_gaussian_rational_unsigned_unsigned_triple_gen_var_1,
    )
}

// The last two `u64`s are positive.
pub fn gaussian_rational_period_part_precs_gen() -> Generator<(GaussianRational, u64, u64, u64)> {
    Generator::new(
        &exhaustive_gaussian_rational_period_part_precs_gen,
        &random_gaussian_rational_period_part_precs_gen,
        &special_random_gaussian_rational_period_part_precs_gen,
    )
}

// Both `u64`s are positive.
pub fn rational_pair_part_precs_gen() -> Generator<(Rational, Rational, u64, u64)> {
    Generator::new(
        &exhaustive_rational_pair_part_precs_gen,
        &random_rational_pair_part_precs_gen,
        &special_random_rational_pair_part_precs_gen,
    )
}

// The last two `u64`s are positive.
pub fn rational_pair_period_part_precs_gen() -> Generator<(Rational, Rational, u64, u64, u64)> {
    Generator::new(
        &exhaustive_rational_pair_period_part_precs_gen,
        &random_rational_pair_period_part_precs_gen,
        &special_random_rational_pair_period_part_precs_gen,
    )
}

// The last `u64` is positive, and the rounding mode is `Exact` only if the result of
// `ComplexBigExponentFloat::abs_gaussian_rational_prec_round` is exact.
pub fn gaussian_rational_unsigned_rounding_mode_triple_gen_var_1()
-> Generator<(GaussianRational, u64, RoundingMode)> {
    Generator::new(
        &exhaustive_gaussian_rational_unsigned_rounding_mode_triple_gen_var_1,
        &random_gaussian_rational_unsigned_rounding_mode_triple_gen_var_1,
        &special_random_gaussian_rational_unsigned_rounding_mode_triple_gen_var_1,
    )
}

// The last `u64` is positive, and the rounding mode is `Exact` only if the result of
// `ComplexBigExponentFloat::arg_gaussian_rational_prec_round` is exact.
pub fn gaussian_rational_unsigned_rounding_mode_triple_gen_var_2()
-> Generator<(GaussianRational, u64, RoundingMode)> {
    Generator::new(
        &exhaustive_gaussian_rational_unsigned_rounding_mode_triple_gen_var_2,
        &random_gaussian_rational_unsigned_rounding_mode_triple_gen_var_2,
        &special_random_gaussian_rational_unsigned_rounding_mode_triple_gen_var_2,
    )
}

// The last `u64` is positive, and the rounding mode is `Exact` only if the result of
// `ComplexBigExponentFloat::arg_pi_gaussian_rational_prec_round` is exact.
pub fn gaussian_rational_unsigned_rounding_mode_triple_gen_var_3()
-> Generator<(GaussianRational, u64, RoundingMode)> {
    Generator::new(
        &exhaustive_gaussian_rational_unsigned_rounding_mode_triple_gen_var_3,
        &random_gaussian_rational_unsigned_rounding_mode_triple_gen_var_3,
        &special_random_gaussian_rational_unsigned_rounding_mode_triple_gen_var_3,
    )
}

// The last `u64` is positive, and the rounding mode is `Exact` only if the result of
// `ComplexBigExponentFloat::arg_with_period_gaussian_rational_prec_round` is exact.
pub fn gaussian_rational_unsigned_unsigned_rounding_mode_quadruple_gen_var_1()
-> Generator<(GaussianRational, u64, u64, RoundingMode)> {
    Generator::new(
        &exhaustive_gaussian_rational_unsigned_unsigned_rounding_mode_quadruple_gen_var_1,
        &random_gaussian_rational_unsigned_unsigned_rounding_mode_quadruple_gen_var_1,
        &special_random_gaussian_rational_unsigned_unsigned_rounding_mode_quadruple_gen_var_1,
    )
}

// The last two `u64`s are positive, and a rounding mode is `Exact` only if the corresponding part
// of the result of `ComplexBigExponentFloat::polar_form_gaussian_rational_prec_round` is exact.
pub fn gaussian_rational_part_precs_and_rms_gen_var_1()
-> Generator<(GaussianRational, u64, u64, RoundingMode, RoundingMode)> {
    Generator::new(
        &exhaustive_gaussian_rational_part_precs_and_rms_gen_var_1,
        &random_gaussian_rational_part_precs_and_rms_gen_var_1,
        &special_random_gaussian_rational_part_precs_and_rms_gen_var_1,
    )
}

// The last two `u64`s are positive, and a rounding mode is `Exact` only if the corresponding part
// of the result of `ComplexBigExponentFloat::polar_form_pi_gaussian_rational_prec_round` is exact.
pub fn gaussian_rational_part_precs_and_rms_gen_var_2()
-> Generator<(GaussianRational, u64, u64, RoundingMode, RoundingMode)> {
    Generator::new(
        &exhaustive_gaussian_rational_part_precs_and_rms_gen_var_2,
        &random_gaussian_rational_part_precs_and_rms_gen_var_2,
        &special_random_gaussian_rational_part_precs_and_rms_gen_var_2,
    )
}

// The last two `u64`s are positive, and a rounding mode is `Exact` only if the corresponding part
// of the result of `ComplexBigExponentFloat::polar_form_with_period_gaussian_rational_prec_round`
// is exact.
pub fn gaussian_rational_period_part_precs_and_rms_gen()
-> Generator<(GaussianRational, u64, u64, u64, RoundingMode, RoundingMode)> {
    Generator::new(
        &exhaustive_gaussian_rational_period_part_precs_and_rms_gen,
        &random_gaussian_rational_period_part_precs_and_rms_gen,
        &special_random_gaussian_rational_period_part_precs_and_rms_gen,
    )
}

// The last two `u64`s are positive, and a rounding mode is `Exact` only if the corresponding part
// of the result of `ComplexBigExponentFloat::sqrt_gaussian_rational_prec_round` is exact.
pub fn gaussian_rational_part_precs_and_rms_gen_var_3()
-> Generator<(GaussianRational, u64, u64, RoundingMode, RoundingMode)> {
    Generator::new(
        &exhaustive_gaussian_rational_part_precs_and_rms_gen_var_3,
        &random_gaussian_rational_part_precs_and_rms_gen_var_3,
        &special_random_gaussian_rational_part_precs_and_rms_gen_var_3,
    )
}

// The last two `u64`s are positive, and a rounding mode is `Exact` only if the corresponding part
// of the result of `ComplexBigExponentFloat::exp_gaussian_rational_prec_round` is exact.
pub fn gaussian_rational_part_precs_and_rms_gen_var_4()
-> Generator<(GaussianRational, u64, u64, RoundingMode, RoundingMode)> {
    Generator::new(
        &exhaustive_gaussian_rational_part_precs_and_rms_gen_var_4,
        &random_gaussian_rational_part_precs_and_rms_gen_var_4,
        &special_random_gaussian_rational_part_precs_and_rms_gen_var_4,
    )
}

// The last two `u64`s are positive, and a rounding mode is `Exact` only if the corresponding part
// of the result of `ComplexBigExponentFloat::from_polar_form_rational_prec_round` is exact.
pub fn rational_pair_part_precs_and_rms_gen_var_1()
-> Generator<(Rational, Rational, u64, u64, RoundingMode, RoundingMode)> {
    Generator::new(
        &exhaustive_rational_pair_part_precs_and_rms_gen_var_1,
        &random_rational_pair_part_precs_and_rms_gen_var_1,
        &special_random_rational_pair_part_precs_and_rms_gen_var_1,
    )
}

// The last two `u64`s are positive, and a rounding mode is `Exact` only if the corresponding part
// of the result of `ComplexBigExponentFloat::from_polar_form_pi_rational_prec_round` is exact.
pub fn rational_pair_part_precs_and_rms_gen_var_2()
-> Generator<(Rational, Rational, u64, u64, RoundingMode, RoundingMode)> {
    Generator::new(
        &exhaustive_rational_pair_part_precs_and_rms_gen_var_2,
        &random_rational_pair_part_precs_and_rms_gen_var_2,
        &special_random_rational_pair_part_precs_and_rms_gen_var_2,
    )
}

// The last two `u64`s are positive, and a rounding mode is `Exact` only if the corresponding part
// of the result of `ComplexBigExponentFloat::from_polar_form_with_period_rational_prec_round` is
// exact.
pub fn rational_pair_period_part_precs_and_rms_gen() -> Generator<(
    Rational,
    Rational,
    u64,
    u64,
    u64,
    RoundingMode,
    RoundingMode,
)> {
    Generator::new(
        &exhaustive_rational_pair_period_part_precs_and_rms_gen,
        &random_rational_pair_period_part_precs_and_rms_gen,
        &special_random_rational_pair_period_part_precs_and_rms_gen,
    )
}

// Both `u64`s are positive, and a rounding mode is `Exact` only if the corresponding part of the
// result of `ComplexFloat::sub_mul_prec_round` is exact.
pub fn complex_float_triple_part_precs_and_rms_gen_var_2() -> Generator<(
    ComplexFloat,
    ComplexFloat,
    ComplexFloat,
    u64,
    u64,
    RoundingMode,
    RoundingMode,
)> {
    Generator::new(
        &exhaustive_complex_float_triple_part_precs_and_rms_gen_var_2,
        &random_complex_float_triple_part_precs_and_rms_gen_var_2,
        &special_random_complex_float_triple_part_precs_and_rms_gen_var_2,
    )
}

// A rounding mode is `Exact` only if the corresponding part of the result of
// `ComplexFloat::sub_mul_round` is exact.
pub fn complex_float_triple_rms_gen_var_2() -> Generator<(
    ComplexFloat,
    ComplexFloat,
    ComplexFloat,
    RoundingMode,
    RoundingMode,
)> {
    Generator::new(
        &exhaustive_complex_float_triple_rms_gen_var_2,
        &random_complex_float_triple_rms_gen_var_2,
        &special_random_complex_float_triple_rms_gen_var_2,
    )
}

// All quadruples of `ComplexFloat`s.
pub fn complex_float_quadruple_gen()
-> Generator<(ComplexFloat, ComplexFloat, ComplexFloat, ComplexFloat)> {
    Generator::new(
        &exhaustive_complex_float_quadruple_gen,
        &random_complex_float_quadruple_gen,
        &special_random_complex_float_quadruple_gen,
    )
}

// Both `u64`s are positive.
pub fn complex_float_quadruple_part_precs_gen() -> Generator<(
    ComplexFloat,
    ComplexFloat,
    ComplexFloat,
    ComplexFloat,
    u64,
    u64,
)> {
    Generator::new(
        &exhaustive_complex_float_quadruple_part_precs_gen,
        &random_complex_float_quadruple_part_precs_gen,
        &special_random_complex_float_quadruple_part_precs_gen,
    )
}

// Both `u64`s are positive, and a rounding mode is `Exact` only if the corresponding part of the
// result of `ComplexFloat::mul_add_mul_prec_round` is exact.
pub fn complex_float_quadruple_part_precs_and_rms_gen_var_1() -> Generator<(
    ComplexFloat,
    ComplexFloat,
    ComplexFloat,
    ComplexFloat,
    u64,
    u64,
    RoundingMode,
    RoundingMode,
)> {
    Generator::new(
        &exhaustive_complex_float_quadruple_part_precs_and_rms_gen_var_1,
        &random_complex_float_quadruple_part_precs_and_rms_gen_var_1,
        &special_random_complex_float_quadruple_part_precs_and_rms_gen_var_1,
    )
}

// A rounding mode is `Exact` only if the corresponding part of the result of
// `ComplexFloat::mul_add_mul_round` is exact.
pub fn complex_float_quadruple_rms_gen_var_1() -> Generator<(
    ComplexFloat,
    ComplexFloat,
    ComplexFloat,
    ComplexFloat,
    RoundingMode,
    RoundingMode,
)> {
    Generator::new(
        &exhaustive_complex_float_quadruple_rms_gen_var_1,
        &random_complex_float_quadruple_rms_gen_var_1,
        &special_random_complex_float_quadruple_rms_gen_var_1,
    )
}

// Both `u64`s are positive, and a rounding mode is `Exact` only if the corresponding part of the
// result of `ComplexFloat::mul_sub_mul_prec_round` is exact.
pub fn complex_float_quadruple_part_precs_and_rms_gen_var_2() -> Generator<(
    ComplexFloat,
    ComplexFloat,
    ComplexFloat,
    ComplexFloat,
    u64,
    u64,
    RoundingMode,
    RoundingMode,
)> {
    Generator::new(
        &exhaustive_complex_float_quadruple_part_precs_and_rms_gen_var_2,
        &random_complex_float_quadruple_part_precs_and_rms_gen_var_2,
        &special_random_complex_float_quadruple_part_precs_and_rms_gen_var_2,
    )
}

// A rounding mode is `Exact` only if the corresponding part of the result of
// `ComplexFloat::mul_sub_mul_round` is exact.
pub fn complex_float_quadruple_rms_gen_var_2() -> Generator<(
    ComplexFloat,
    ComplexFloat,
    ComplexFloat,
    ComplexFloat,
    RoundingMode,
    RoundingMode,
)> {
    Generator::new(
        &exhaustive_complex_float_quadruple_rms_gen_var_2,
        &random_complex_float_quadruple_rms_gen_var_2,
        &special_random_complex_float_quadruple_rms_gen_var_2,
    )
}

// Both `u64`s are positive, and a rounding mode is `Exact` only if the corresponding part of the
// result of `ComplexBigExponentFloat::sub_mul_prec_round` is exact.
pub fn complex_big_exponent_float_triple_part_precs_and_rms_gen_var_2() -> Generator<(
    ComplexBigExponentFloat,
    ComplexBigExponentFloat,
    ComplexBigExponentFloat,
    u64,
    u64,
    RoundingMode,
    RoundingMode,
)> {
    Generator::new(
        &exhaustive_complex_big_exponent_float_triple_part_precs_and_rms_gen_var_2,
        &random_complex_big_exponent_float_triple_part_precs_and_rms_gen_var_2,
        &special_random_complex_big_exponent_float_triple_part_precs_and_rms_gen_var_2,
    )
}

// All quadruples of `ComplexBigExponentFloat`s.
pub fn complex_big_exponent_float_quadruple_gen() -> Generator<(
    ComplexBigExponentFloat,
    ComplexBigExponentFloat,
    ComplexBigExponentFloat,
    ComplexBigExponentFloat,
)> {
    Generator::new(
        &exhaustive_complex_big_exponent_float_quadruple_gen,
        &random_complex_big_exponent_float_quadruple_gen,
        &special_random_complex_big_exponent_float_quadruple_gen,
    )
}

// The exponents of all the parts are small.
pub fn complex_big_exponent_float_quadruple_gen_var_1() -> Generator<(
    ComplexBigExponentFloat,
    ComplexBigExponentFloat,
    ComplexBigExponentFloat,
    ComplexBigExponentFloat,
)> {
    Generator::new(
        &exhaustive_complex_big_exponent_float_quadruple_gen_var_1,
        &random_complex_big_exponent_float_quadruple_gen_var_1,
        &special_random_complex_big_exponent_float_quadruple_gen_var_1,
    )
}

// Both `u64`s are positive.
pub fn complex_big_exponent_float_quadruple_part_precs_gen() -> Generator<(
    ComplexBigExponentFloat,
    ComplexBigExponentFloat,
    ComplexBigExponentFloat,
    ComplexBigExponentFloat,
    u64,
    u64,
)> {
    Generator::new(
        &exhaustive_complex_big_exponent_float_quadruple_part_precs_gen,
        &random_complex_big_exponent_float_quadruple_part_precs_gen,
        &special_random_complex_big_exponent_float_quadruple_part_precs_gen,
    )
}

// Both `u64`s are positive, and a rounding mode is `Exact` only if the corresponding part of the
// result of `ComplexBigExponentFloat::mul_add_mul_prec_round` is exact.
pub fn complex_big_exponent_float_quadruple_part_precs_and_rms_gen_var_1() -> Generator<(
    ComplexBigExponentFloat,
    ComplexBigExponentFloat,
    ComplexBigExponentFloat,
    ComplexBigExponentFloat,
    u64,
    u64,
    RoundingMode,
    RoundingMode,
)> {
    Generator::new(
        &exhaustive_complex_big_exponent_float_quadruple_part_precs_and_rms_gen_var_1,
        &random_complex_big_exponent_float_quadruple_part_precs_and_rms_gen_var_1,
        &special_random_complex_big_exponent_float_quadruple_part_precs_and_rms_gen_var_1,
    )
}

// Both `u64`s are positive, and a rounding mode is `Exact` only if the corresponding part of the
// result of `ComplexBigExponentFloat::mul_sub_mul_prec_round` is exact.
pub fn complex_big_exponent_float_quadruple_part_precs_and_rms_gen_var_2() -> Generator<(
    ComplexBigExponentFloat,
    ComplexBigExponentFloat,
    ComplexBigExponentFloat,
    ComplexBigExponentFloat,
    u64,
    u64,
    RoundingMode,
    RoundingMode,
)> {
    Generator::new(
        &exhaustive_complex_big_exponent_float_quadruple_part_precs_and_rms_gen_var_2,
        &random_complex_big_exponent_float_quadruple_part_precs_and_rms_gen_var_2,
        &special_random_complex_big_exponent_float_quadruple_part_precs_and_rms_gen_var_2,
    )
}

// All triples of two `ComplexFloat`s and a `GaussianRational`.
pub fn complex_float_pair_gaussian_rational_triple_gen()
-> Generator<(ComplexFloat, ComplexFloat, GaussianRational)> {
    Generator::new(
        &exhaustive_complex_float_pair_gaussian_rational_triple_gen,
        &random_complex_float_pair_gaussian_rational_triple_gen,
        &special_random_complex_float_pair_gaussian_rational_triple_gen,
    )
}

// Both `u64`s are positive.
pub fn complex_float_pair_gaussian_rational_part_precs_gen()
-> Generator<(ComplexFloat, ComplexFloat, GaussianRational, u64, u64)> {
    Generator::new(
        &exhaustive_complex_float_pair_gaussian_rational_part_precs_gen,
        &random_complex_float_pair_gaussian_rational_part_precs_gen,
        &special_random_complex_float_pair_gaussian_rational_part_precs_gen,
    )
}

// Both `u64`s are positive, and a rounding mode is `Exact` only if the corresponding part of the
// result of `ComplexFloat::add_mul_gaussian_rational_prec_round` is exact.
pub fn complex_float_pair_gaussian_rational_part_precs_and_rms_gen_var_1() -> Generator<(
    ComplexFloat,
    ComplexFloat,
    GaussianRational,
    u64,
    u64,
    RoundingMode,
    RoundingMode,
)> {
    Generator::new(
        &exhaustive_complex_float_pair_gaussian_rational_part_precs_and_rms_gen_var_1,
        &random_complex_float_pair_gaussian_rational_part_precs_and_rms_gen_var_1,
        &special_random_complex_float_pair_gaussian_rational_part_precs_and_rms_gen_var_1,
    )
}

// A rounding mode is `Exact` only if the corresponding part of the result of
// `ComplexFloat::add_mul_gaussian_rational_round` is exact.
pub fn complex_float_pair_gaussian_rational_rms_gen_var_1() -> Generator<(
    ComplexFloat,
    ComplexFloat,
    GaussianRational,
    RoundingMode,
    RoundingMode,
)> {
    Generator::new(
        &exhaustive_complex_float_pair_gaussian_rational_rms_gen_var_1,
        &random_complex_float_pair_gaussian_rational_rms_gen_var_1,
        &special_random_complex_float_pair_gaussian_rational_rms_gen_var_1,
    )
}

// Both `u64`s are positive, and a rounding mode is `Exact` only if the corresponding part of the
// result of `ComplexFloat::sub_mul_gaussian_rational_prec_round` is exact.
pub fn complex_float_pair_gaussian_rational_part_precs_and_rms_gen_var_2() -> Generator<(
    ComplexFloat,
    ComplexFloat,
    GaussianRational,
    u64,
    u64,
    RoundingMode,
    RoundingMode,
)> {
    Generator::new(
        &exhaustive_complex_float_pair_gaussian_rational_part_precs_and_rms_gen_var_2,
        &random_complex_float_pair_gaussian_rational_part_precs_and_rms_gen_var_2,
        &special_random_complex_float_pair_gaussian_rational_part_precs_and_rms_gen_var_2,
    )
}

// A rounding mode is `Exact` only if the corresponding part of the result of
// `ComplexFloat::sub_mul_gaussian_rational_round` is exact.
pub fn complex_float_pair_gaussian_rational_rms_gen_var_2() -> Generator<(
    ComplexFloat,
    ComplexFloat,
    GaussianRational,
    RoundingMode,
    RoundingMode,
)> {
    Generator::new(
        &exhaustive_complex_float_pair_gaussian_rational_rms_gen_var_2,
        &random_complex_float_pair_gaussian_rational_rms_gen_var_2,
        &special_random_complex_float_pair_gaussian_rational_rms_gen_var_2,
    )
}

// Both `u64`s are positive.
pub fn complex_big_exponent_float_pair_gaussian_rational_part_precs_gen() -> Generator<(
    ComplexBigExponentFloat,
    ComplexBigExponentFloat,
    GaussianRational,
    u64,
    u64,
)> {
    Generator::new(
        &exhaustive_complex_big_exponent_float_pair_gaussian_rational_part_precs_gen,
        &random_complex_big_exponent_float_pair_gaussian_rational_part_precs_gen,
        &special_random_complex_big_exponent_float_pair_gaussian_rational_part_precs_gen,
    )
}

// Both `u64`s are positive, and a rounding mode is `Exact` only if the corresponding part of the
// result of `ComplexBigExponentFloat::add_mul_gaussian_rational_prec_round` is exact.
pub fn complex_big_exponent_float_pair_gaussian_rational_part_precs_and_rms_gen_var_1()
-> Generator<(
    ComplexBigExponentFloat,
    ComplexBigExponentFloat,
    GaussianRational,
    u64,
    u64,
    RoundingMode,
    RoundingMode,
)> {
    Generator::new(
        &exhaustive_complex_big_exponent_float_pair_gaussian_rational_part_precs_and_rms_gen_var_1,
        &random_complex_big_exponent_float_pair_gaussian_rational_part_precs_and_rms_gen_var_1,
        &special_random_complex_big_exponent_float_pair_gaussian_rational_part_precs_and_rms_gen_var_1,
    )
}

// Both `u64`s are positive, and a rounding mode is `Exact` only if the corresponding part of the
// result of `ComplexBigExponentFloat::sub_mul_gaussian_rational_prec_round` is exact.
pub fn complex_big_exponent_float_pair_gaussian_rational_part_precs_and_rms_gen_var_2()
-> Generator<(
    ComplexBigExponentFloat,
    ComplexBigExponentFloat,
    GaussianRational,
    u64,
    u64,
    RoundingMode,
    RoundingMode,
)> {
    Generator::new(
        &exhaustive_complex_big_exponent_float_pair_gaussian_rational_part_precs_and_rms_gen_var_2,
        &random_complex_big_exponent_float_pair_gaussian_rational_part_precs_and_rms_gen_var_2,
        &special_random_complex_big_exponent_float_pair_gaussian_rational_part_precs_and_rms_gen_var_2,
    )
}

// All quadruples of three `ComplexFloat`s and a `GaussianRational`.
pub fn complex_float_triple_gaussian_rational_quadruple_gen()
-> Generator<(ComplexFloat, ComplexFloat, ComplexFloat, GaussianRational)> {
    Generator::new(
        &exhaustive_complex_float_triple_gaussian_rational_quadruple_gen,
        &random_complex_float_triple_gaussian_rational_quadruple_gen,
        &special_random_complex_float_triple_gaussian_rational_quadruple_gen,
    )
}

// Both `u64`s are positive.
pub fn complex_float_triple_gaussian_rational_part_precs_gen() -> Generator<(
    ComplexFloat,
    ComplexFloat,
    ComplexFloat,
    GaussianRational,
    u64,
    u64,
)> {
    Generator::new(
        &exhaustive_complex_float_triple_gaussian_rational_part_precs_gen,
        &random_complex_float_triple_gaussian_rational_part_precs_gen,
        &special_random_complex_float_triple_gaussian_rational_part_precs_gen,
    )
}

// Both `u64`s are positive, and a rounding mode is `Exact` only if the corresponding part of the
// result of `ComplexFloat::mul_add_mul_gaussian_rational_prec_round` is exact.
pub fn complex_float_triple_gaussian_rational_part_precs_and_rms_gen_var_1() -> Generator<(
    ComplexFloat,
    ComplexFloat,
    ComplexFloat,
    GaussianRational,
    u64,
    u64,
    RoundingMode,
    RoundingMode,
)> {
    Generator::new(
        &exhaustive_complex_float_triple_gaussian_rational_part_precs_and_rms_gen_var_1,
        &random_complex_float_triple_gaussian_rational_part_precs_and_rms_gen_var_1,
        &special_random_complex_float_triple_gaussian_rational_part_precs_and_rms_gen_var_1,
    )
}

// A rounding mode is `Exact` only if the corresponding part of the result of
// `ComplexFloat::mul_add_mul_gaussian_rational_round` is exact.
pub fn complex_float_triple_gaussian_rational_rms_gen_var_1() -> Generator<(
    ComplexFloat,
    ComplexFloat,
    ComplexFloat,
    GaussianRational,
    RoundingMode,
    RoundingMode,
)> {
    Generator::new(
        &exhaustive_complex_float_triple_gaussian_rational_rms_gen_var_1,
        &random_complex_float_triple_gaussian_rational_rms_gen_var_1,
        &special_random_complex_float_triple_gaussian_rational_rms_gen_var_1,
    )
}

// Both `u64`s are positive, and a rounding mode is `Exact` only if the corresponding part of the
// result of `ComplexFloat::mul_sub_mul_gaussian_rational_prec_round` is exact.
pub fn complex_float_triple_gaussian_rational_part_precs_and_rms_gen_var_2() -> Generator<(
    ComplexFloat,
    ComplexFloat,
    ComplexFloat,
    GaussianRational,
    u64,
    u64,
    RoundingMode,
    RoundingMode,
)> {
    Generator::new(
        &exhaustive_complex_float_triple_gaussian_rational_part_precs_and_rms_gen_var_2,
        &random_complex_float_triple_gaussian_rational_part_precs_and_rms_gen_var_2,
        &special_random_complex_float_triple_gaussian_rational_part_precs_and_rms_gen_var_2,
    )
}

// A rounding mode is `Exact` only if the corresponding part of the result of
// `ComplexFloat::mul_sub_mul_gaussian_rational_round` is exact.
pub fn complex_float_triple_gaussian_rational_rms_gen_var_2() -> Generator<(
    ComplexFloat,
    ComplexFloat,
    ComplexFloat,
    GaussianRational,
    RoundingMode,
    RoundingMode,
)> {
    Generator::new(
        &exhaustive_complex_float_triple_gaussian_rational_rms_gen_var_2,
        &random_complex_float_triple_gaussian_rational_rms_gen_var_2,
        &special_random_complex_float_triple_gaussian_rational_rms_gen_var_2,
    )
}

// Both `u64`s are positive.
pub fn complex_big_exponent_float_triple_gaussian_rational_part_precs_gen() -> Generator<(
    ComplexBigExponentFloat,
    ComplexBigExponentFloat,
    ComplexBigExponentFloat,
    GaussianRational,
    u64,
    u64,
)> {
    Generator::new(
        &exhaustive_complex_big_exponent_float_triple_gaussian_rational_part_precs_gen,
        &random_complex_big_exponent_float_triple_gaussian_rational_part_precs_gen,
        &special_random_complex_big_exponent_float_triple_gaussian_rational_part_precs_gen,
    )
}

// Both `u64`s are positive, and a rounding mode is `Exact` only if the corresponding part of the
// result of `ComplexBigExponentFloat::mul_add_mul_gaussian_rational_prec_round` is exact.
pub fn complex_big_exponent_float_triple_gaussian_rational_part_precs_and_rms_gen_var_1()
-> Generator<(
    ComplexBigExponentFloat,
    ComplexBigExponentFloat,
    ComplexBigExponentFloat,
    GaussianRational,
    u64,
    u64,
    RoundingMode,
    RoundingMode,
)> {
    Generator::new(
        &exhaustive_complex_big_exponent_float_triple_gaussian_rational_part_precs_and_rms_gen_var_1,
        &random_complex_big_exponent_float_triple_gaussian_rational_part_precs_and_rms_gen_var_1,
        &special_random_complex_big_exponent_float_triple_gaussian_rational_part_precs_and_rms_gen_var_1,
    )
}

// Both `u64`s are positive, and a rounding mode is `Exact` only if the corresponding part of the
// result of `ComplexBigExponentFloat::mul_sub_mul_gaussian_rational_prec_round` is exact.
pub fn complex_big_exponent_float_triple_gaussian_rational_part_precs_and_rms_gen_var_2()
-> Generator<(
    ComplexBigExponentFloat,
    ComplexBigExponentFloat,
    ComplexBigExponentFloat,
    GaussianRational,
    u64,
    u64,
    RoundingMode,
    RoundingMode,
)> {
    Generator::new(
        &exhaustive_complex_big_exponent_float_triple_gaussian_rational_part_precs_and_rms_gen_var_2,
        &random_complex_big_exponent_float_triple_gaussian_rational_part_precs_and_rms_gen_var_2,
        &special_random_complex_big_exponent_float_triple_gaussian_rational_part_precs_and_rms_gen_var_2,
    )
}

// Both `u64`s are positive, and neither rounding mode is `Exact`.
pub fn complex_float_part_precs_and_rms_gen_var_8()
-> Generator<(ComplexFloat, u64, u64, RoundingMode, RoundingMode)> {
    Generator::new(
        &exhaustive_complex_float_part_precs_and_rms_gen_var_8,
        &random_complex_float_part_precs_and_rms_gen_var_8,
        &special_random_complex_float_part_precs_and_rms_gen_var_8,
    )
}

// Both `u64`s are positive, and a rounding mode is `Exact` only if the corresponding part of the
// result of `ComplexFloat::fractional_part_prec_round` is exact.
pub fn complex_float_part_precs_and_rms_gen_var_9()
-> Generator<(ComplexFloat, u64, u64, RoundingMode, RoundingMode)> {
    Generator::new(
        &exhaustive_complex_float_part_precs_and_rms_gen_var_9,
        &random_complex_float_part_precs_and_rms_gen_var_9,
        &special_random_complex_float_part_precs_and_rms_gen_var_9,
    )
}

// Neither rounding mode is `Exact`.
pub fn complex_float_rms_gen_var_7() -> Generator<(ComplexFloat, RoundingMode, RoundingMode)> {
    Generator::new(
        &exhaustive_complex_float_rms_gen_var_7,
        &random_complex_float_rms_gen_var_7,
        &special_random_complex_float_rms_gen_var_7,
    )
}

// All triples of a `ComplexFloat` and two `RoundingMode`s.
pub fn complex_float_rms_gen_var_8() -> Generator<(ComplexFloat, RoundingMode, RoundingMode)> {
    Generator::new(
        &exhaustive_complex_float_rms_gen_var_8,
        &random_complex_float_rms_gen_var_8,
        &special_random_complex_float_rms_gen_var_8,
    )
}

// All the `u64`s are positive.
pub fn complex_float_part_precs_pair_gen() -> Generator<(ComplexFloat, u64, u64, u64, u64)> {
    Generator::new(
        &exhaustive_complex_float_part_precs_pair_gen,
        &random_complex_float_part_precs_pair_gen,
        &special_random_complex_float_part_precs_pair_gen,
    )
}

// All the `u64`s are positive, and a rounding mode is `Exact` only if the corresponding parts of
// the results of `ComplexFloat::integer_and_fractional_parts_prec_round` are exact.
pub fn complex_float_part_precs_pair_and_rms_gen_var_1()
-> Generator<(ComplexFloat, u64, u64, u64, u64, RoundingMode, RoundingMode)> {
    Generator::new(
        &exhaustive_complex_float_part_precs_pair_and_rms_gen_var_1,
        &random_complex_float_part_precs_pair_and_rms_gen_var_1,
        &special_random_complex_float_part_precs_pair_and_rms_gen_var_1,
    )
}

// Both `u64`s are positive, and neither rounding mode is `Exact`.
pub fn complex_big_exponent_float_part_precs_and_rms_gen_var_8() -> Generator<(
    ComplexBigExponentFloat,
    u64,
    u64,
    RoundingMode,
    RoundingMode,
)> {
    Generator::new(
        &exhaustive_complex_big_exponent_float_part_precs_and_rms_gen_var_8,
        &random_complex_big_exponent_float_part_precs_and_rms_gen_var_8,
        &special_random_complex_big_exponent_float_part_precs_and_rms_gen_var_8,
    )
}

// Both `u64`s are positive, and a rounding mode is `Exact` only if the corresponding part of the
// result of `ComplexBigExponentFloat::fractional_part_prec_round` is exact.
pub fn complex_big_exponent_float_part_precs_and_rms_gen_var_9() -> Generator<(
    ComplexBigExponentFloat,
    u64,
    u64,
    RoundingMode,
    RoundingMode,
)> {
    Generator::new(
        &exhaustive_complex_big_exponent_float_part_precs_and_rms_gen_var_9,
        &random_complex_big_exponent_float_part_precs_and_rms_gen_var_9,
        &special_random_complex_big_exponent_float_part_precs_and_rms_gen_var_9,
    )
}

// Neither rounding mode is `Exact`.
pub fn complex_big_exponent_float_rms_gen_var_1()
-> Generator<(ComplexBigExponentFloat, RoundingMode, RoundingMode)> {
    Generator::new(
        &exhaustive_complex_big_exponent_float_rms_gen_var_1,
        &random_complex_big_exponent_float_rms_gen_var_1,
        &special_random_complex_big_exponent_float_rms_gen_var_1,
    )
}

// All the `u64`s are positive.
pub fn complex_big_exponent_float_part_precs_pair_gen()
-> Generator<(ComplexBigExponentFloat, u64, u64, u64, u64)> {
    Generator::new(
        &exhaustive_complex_big_exponent_float_part_precs_pair_gen,
        &random_complex_big_exponent_float_part_precs_pair_gen,
        &special_random_complex_big_exponent_float_part_precs_pair_gen,
    )
}

// All the `u64`s are positive, and a rounding mode is `Exact` only if the corresponding parts of
// the results of `ComplexBigExponentFloat::integer_and_fractional_parts_prec_round` are exact.
pub fn complex_big_exponent_float_part_precs_pair_and_rms_gen_var_1() -> Generator<(
    ComplexBigExponentFloat,
    u64,
    u64,
    u64,
    u64,
    RoundingMode,
    RoundingMode,
)> {
    Generator::new(
        &exhaustive_complex_big_exponent_float_part_precs_pair_and_rms_gen_var_1,
        &random_complex_big_exponent_float_part_precs_pair_and_rms_gen_var_1,
        &special_random_complex_big_exponent_float_part_precs_pair_and_rms_gen_var_1,
    )
}

// Both `u64`s are positive, and a rounding mode is `Exact` only if the corresponding part of the
// result of `ComplexFloat::ln_prec_round` is exact.
pub fn complex_float_part_precs_and_rms_gen_var_10()
-> Generator<(ComplexFloat, u64, u64, RoundingMode, RoundingMode)> {
    Generator::new(
        &exhaustive_complex_float_part_precs_and_rms_gen_var_10,
        &random_complex_float_part_precs_and_rms_gen_var_10,
        &special_random_complex_float_part_precs_and_rms_gen_var_10,
    )
}

// A rounding mode is `Exact` only if the corresponding part of the result of
// `ComplexFloat::ln_round` is exact.
pub fn complex_float_rms_gen_var_9() -> Generator<(ComplexFloat, RoundingMode, RoundingMode)> {
    Generator::new(
        &exhaustive_complex_float_rms_gen_var_9,
        &random_complex_float_rms_gen_var_9,
        &special_random_complex_float_rms_gen_var_9,
    )
}

// Both `u64`s are positive, and a rounding mode is `Exact` only if the corresponding part of the
// result of `ComplexBigExponentFloat::ln_prec_round` is exact.
pub fn complex_big_exponent_float_part_precs_and_rms_gen_var_10() -> Generator<(
    ComplexBigExponentFloat,
    u64,
    u64,
    RoundingMode,
    RoundingMode,
)> {
    Generator::new(
        &exhaustive_complex_big_exponent_float_part_precs_and_rms_gen_var_10,
        &random_complex_big_exponent_float_part_precs_and_rms_gen_var_10,
        &special_random_complex_big_exponent_float_part_precs_and_rms_gen_var_10,
    )
}

// Both `u64`s are positive, and a rounding mode is `Exact` only if the corresponding part of the
// result of `ComplexBigExponentFloat::ln_gaussian_rational_prec_round` is exact.
pub fn gaussian_rational_part_precs_and_rms_gen_var_5()
-> Generator<(GaussianRational, u64, u64, RoundingMode, RoundingMode)> {
    Generator::new(
        &exhaustive_gaussian_rational_part_precs_and_rms_gen_var_5,
        &random_gaussian_rational_part_precs_and_rms_gen_var_5,
        &special_random_gaussian_rational_part_precs_and_rms_gen_var_5,
    )
}

// Both `u64`s are positive, and a rounding mode is `Exact` only if the corresponding part of the
// result of `ComplexFloat::ln_1_plus_x_prec_round` is exact.
pub fn complex_float_part_precs_and_rms_gen_var_11()
-> Generator<(ComplexFloat, u64, u64, RoundingMode, RoundingMode)> {
    Generator::new(
        &exhaustive_complex_float_part_precs_and_rms_gen_var_11,
        &random_complex_float_part_precs_and_rms_gen_var_11,
        &special_random_complex_float_part_precs_and_rms_gen_var_11,
    )
}

// A rounding mode is `Exact` only if the corresponding part of the result of
// `ComplexFloat::ln_1_plus_x_round` is exact.
pub fn complex_float_rms_gen_var_10() -> Generator<(ComplexFloat, RoundingMode, RoundingMode)> {
    Generator::new(
        &exhaustive_complex_float_rms_gen_var_10,
        &random_complex_float_rms_gen_var_10,
        &special_random_complex_float_rms_gen_var_10,
    )
}

// Both `u64`s are positive, and a rounding mode is `Exact` only if the corresponding part of the
// result of `ComplexBigExponentFloat::ln_1_plus_x_prec_round` is exact.
pub fn complex_big_exponent_float_part_precs_and_rms_gen_var_11() -> Generator<(
    ComplexBigExponentFloat,
    u64,
    u64,
    RoundingMode,
    RoundingMode,
)> {
    Generator::new(
        &exhaustive_complex_big_exponent_float_part_precs_and_rms_gen_var_11,
        &random_complex_big_exponent_float_part_precs_and_rms_gen_var_11,
        &special_random_complex_big_exponent_float_part_precs_and_rms_gen_var_11,
    )
}

// Both `u64`s are positive, and a rounding mode is `Exact` only if the corresponding part of the
// result of `ComplexBigExponentFloat::ln_1_plus_x_gaussian_rational_prec_round` is exact.
pub fn gaussian_rational_part_precs_and_rms_gen_var_6()
-> Generator<(GaussianRational, u64, u64, RoundingMode, RoundingMode)> {
    Generator::new(
        &exhaustive_gaussian_rational_part_precs_and_rms_gen_var_6,
        &random_gaussian_rational_part_precs_and_rms_gen_var_6,
        &special_random_gaussian_rational_part_precs_and_rms_gen_var_6,
    )
}

// The `u64` is greater than 1.
pub fn complex_float_base_pair_gen() -> Generator<(ComplexFloat, u64)> {
    Generator::new(
        &exhaustive_complex_float_base_pair_gen,
        &random_complex_float_base_pair_gen,
        &special_random_complex_float_base_pair_gen,
    )
}

// All `u64`s are positive, and the first is greater than 1.
pub fn complex_float_base_part_precs_gen() -> Generator<(ComplexFloat, u64, u64, u64)> {
    Generator::new(
        &exhaustive_complex_float_base_part_precs_gen,
        &random_complex_float_base_part_precs_gen,
        &special_random_complex_float_base_part_precs_gen,
    )
}

// All `u64`s are positive, and the first is greater than 1. A rounding mode is `Exact` only if the
// corresponding part of the result of `ComplexFloat::log_base_prec_round` is exact.
pub fn complex_float_base_part_precs_and_rms_gen_var_1()
-> Generator<(ComplexFloat, u64, u64, u64, RoundingMode, RoundingMode)> {
    Generator::new(
        &exhaustive_complex_float_base_part_precs_and_rms_gen_var_1,
        &random_complex_float_base_part_precs_and_rms_gen_var_1,
        &special_random_complex_float_base_part_precs_and_rms_gen_var_1,
    )
}

// The `u64` is greater than 1. A rounding mode is `Exact` only if the corresponding part of the
// result of `ComplexFloat::log_base_round` is exact.
pub fn complex_float_base_rms_gen_var_1()
-> Generator<(ComplexFloat, u64, RoundingMode, RoundingMode)> {
    Generator::new(
        &exhaustive_complex_float_base_rms_gen_var_1,
        &random_complex_float_base_rms_gen_var_1,
        &special_random_complex_float_base_rms_gen_var_1,
    )
}

// All `u64`s are positive, and the first is greater than 1. A rounding mode is `Exact` only if the
// corresponding part of the result of `ComplexFloat::log_base_1_plus_x_prec_round` is exact.
pub fn complex_float_base_part_precs_and_rms_gen_var_2()
-> Generator<(ComplexFloat, u64, u64, u64, RoundingMode, RoundingMode)> {
    Generator::new(
        &exhaustive_complex_float_base_part_precs_and_rms_gen_var_2,
        &random_complex_float_base_part_precs_and_rms_gen_var_2,
        &special_random_complex_float_base_part_precs_and_rms_gen_var_2,
    )
}

// The `u64` is greater than 1. A rounding mode is `Exact` only if the corresponding part of the
// result of `ComplexFloat::log_base_1_plus_x_round` is exact.
pub fn complex_float_base_rms_gen_var_2()
-> Generator<(ComplexFloat, u64, RoundingMode, RoundingMode)> {
    Generator::new(
        &exhaustive_complex_float_base_rms_gen_var_2,
        &random_complex_float_base_rms_gen_var_2,
        &special_random_complex_float_base_rms_gen_var_2,
    )
}

// All `u64`s are positive, and the first is greater than 1.
pub fn complex_big_exponent_float_base_part_precs_gen()
-> Generator<(ComplexBigExponentFloat, u64, u64, u64)> {
    Generator::new(
        &exhaustive_complex_big_exponent_float_base_part_precs_gen,
        &random_complex_big_exponent_float_base_part_precs_gen,
        &special_random_complex_big_exponent_float_base_part_precs_gen,
    )
}

// All `u64`s are positive, and the first is greater than 1. A rounding mode is `Exact` only if the
// corresponding part of the result of `ComplexBigExponentFloat::log_base_prec_round` is exact.
pub fn complex_big_exponent_float_base_part_precs_and_rms_gen_var_1() -> Generator<(
    ComplexBigExponentFloat,
    u64,
    u64,
    u64,
    RoundingMode,
    RoundingMode,
)> {
    Generator::new(
        &exhaustive_complex_big_exponent_float_base_part_precs_and_rms_gen_var_1,
        &random_complex_big_exponent_float_base_part_precs_and_rms_gen_var_1,
        &special_random_complex_big_exponent_float_base_part_precs_and_rms_gen_var_1,
    )
}

// All `u64`s are positive, and the first is greater than 1. A rounding mode is `Exact` only if the
// corresponding part of the result of `ComplexBigExponentFloat::log_base_1_plus_x_prec_round` is
// exact.
pub fn complex_big_exponent_float_base_part_precs_and_rms_gen_var_2() -> Generator<(
    ComplexBigExponentFloat,
    u64,
    u64,
    u64,
    RoundingMode,
    RoundingMode,
)> {
    Generator::new(
        &exhaustive_complex_big_exponent_float_base_part_precs_and_rms_gen_var_2,
        &random_complex_big_exponent_float_base_part_precs_and_rms_gen_var_2,
        &special_random_complex_big_exponent_float_base_part_precs_and_rms_gen_var_2,
    )
}

// All `u64`s are positive, and the first is greater than 1.
pub fn gaussian_rational_base_part_precs_gen() -> Generator<(GaussianRational, u64, u64, u64)> {
    Generator::new(
        &exhaustive_gaussian_rational_base_part_precs_gen,
        &random_gaussian_rational_base_part_precs_gen,
        &special_random_gaussian_rational_base_part_precs_gen,
    )
}

// All `u64`s are positive, and the first is greater than 1. A rounding mode is `Exact` only if the
// corresponding part of the result of
// `ComplexBigExponentFloat::log_base_gaussian_rational_prec_round` is exact.
pub fn gaussian_rational_base_part_precs_and_rms_gen_var_1()
-> Generator<(GaussianRational, u64, u64, u64, RoundingMode, RoundingMode)> {
    Generator::new(
        &exhaustive_gaussian_rational_base_part_precs_and_rms_gen_var_1,
        &random_gaussian_rational_base_part_precs_and_rms_gen_var_1,
        &special_random_gaussian_rational_base_part_precs_and_rms_gen_var_1,
    )
}

// All `u64`s are positive, and the first is greater than 1. A rounding mode is `Exact` only if the
// corresponding part of the result of
// `ComplexBigExponentFloat::log_base_1_plus_x_gaussian_rational_prec_round` is exact.
pub fn gaussian_rational_base_part_precs_and_rms_gen_var_2()
-> Generator<(GaussianRational, u64, u64, u64, RoundingMode, RoundingMode)> {
    Generator::new(
        &exhaustive_gaussian_rational_base_part_precs_and_rms_gen_var_2,
        &random_gaussian_rational_base_part_precs_and_rms_gen_var_2,
        &special_random_gaussian_rational_base_part_precs_and_rms_gen_var_2,
    )
}

// The `i64` is nonzero.
pub fn complex_float_pow_pair_gen() -> Generator<(ComplexFloat, i64)> {
    Generator::new(
        &exhaustive_complex_float_pow_pair_gen,
        &random_complex_float_pow_pair_gen,
        &special_random_complex_float_pow_pair_gen,
    )
}

// The `i64` is nonzero, and both `u64`s are positive.
pub fn complex_float_pow_part_precs_gen() -> Generator<(ComplexFloat, i64, u64, u64)> {
    Generator::new(
        &exhaustive_complex_float_pow_part_precs_gen,
        &random_complex_float_pow_part_precs_gen,
        &special_random_complex_float_pow_part_precs_gen,
    )
}

// The `i64` is nonzero, and both `u64`s are positive. A rounding mode is `Exact` only if the
// corresponding part of the result of `ComplexFloat::log_base_power_of_2_prec_round` is exact.
pub fn complex_float_pow_part_precs_and_rms_gen_var_1()
-> Generator<(ComplexFloat, i64, u64, u64, RoundingMode, RoundingMode)> {
    Generator::new(
        &exhaustive_complex_float_pow_part_precs_and_rms_gen_var_1,
        &random_complex_float_pow_part_precs_and_rms_gen_var_1,
        &special_random_complex_float_pow_part_precs_and_rms_gen_var_1,
    )
}

// The `i64` is nonzero. A rounding mode is `Exact` only if the corresponding part of the result of
// `ComplexFloat::log_base_power_of_2_round` is exact.
pub fn complex_float_pow_rms_gen_var_1()
-> Generator<(ComplexFloat, i64, RoundingMode, RoundingMode)> {
    Generator::new(
        &exhaustive_complex_float_pow_rms_gen_var_1,
        &random_complex_float_pow_rms_gen_var_1,
        &special_random_complex_float_pow_rms_gen_var_1,
    )
}

// The `i64` is nonzero, and both `u64`s are positive. A rounding mode is `Exact` only if the
// corresponding part of the result of `ComplexFloat::log_base_power_of_2_1_plus_x_prec_round` is
// exact.
pub fn complex_float_pow_part_precs_and_rms_gen_var_2()
-> Generator<(ComplexFloat, i64, u64, u64, RoundingMode, RoundingMode)> {
    Generator::new(
        &exhaustive_complex_float_pow_part_precs_and_rms_gen_var_2,
        &random_complex_float_pow_part_precs_and_rms_gen_var_2,
        &special_random_complex_float_pow_part_precs_and_rms_gen_var_2,
    )
}

// The `i64` is nonzero. A rounding mode is `Exact` only if the corresponding part of the result of
// `ComplexFloat::log_base_power_of_2_1_plus_x_round` is exact.
pub fn complex_float_pow_rms_gen_var_2()
-> Generator<(ComplexFloat, i64, RoundingMode, RoundingMode)> {
    Generator::new(
        &exhaustive_complex_float_pow_rms_gen_var_2,
        &random_complex_float_pow_rms_gen_var_2,
        &special_random_complex_float_pow_rms_gen_var_2,
    )
}

// The `i64` is nonzero, and both `u64`s are positive.
pub fn complex_big_exponent_float_pow_part_precs_gen()
-> Generator<(ComplexBigExponentFloat, i64, u64, u64)> {
    Generator::new(
        &exhaustive_complex_big_exponent_float_pow_part_precs_gen,
        &random_complex_big_exponent_float_pow_part_precs_gen,
        &special_random_complex_big_exponent_float_pow_part_precs_gen,
    )
}

// The `i64` is nonzero, and both `u64`s are positive. A rounding mode is `Exact` only if the
// corresponding part of the result of `ComplexBigExponentFloat::log_base_power_of_2_prec_round` is
// exact.
pub fn complex_big_exponent_float_pow_part_precs_and_rms_gen_var_1() -> Generator<(
    ComplexBigExponentFloat,
    i64,
    u64,
    u64,
    RoundingMode,
    RoundingMode,
)> {
    Generator::new(
        &exhaustive_complex_big_exponent_float_pow_part_precs_and_rms_gen_var_1,
        &random_complex_big_exponent_float_pow_part_precs_and_rms_gen_var_1,
        &special_random_complex_big_exponent_float_pow_part_precs_and_rms_gen_var_1,
    )
}

// The `i64` is nonzero, and both `u64`s are positive. A rounding mode is `Exact` only if the
// corresponding part of the result of
// `ComplexBigExponentFloat::log_base_power_of_2_1_plus_x_prec_round` is exact.
pub fn complex_big_exponent_float_pow_part_precs_and_rms_gen_var_2() -> Generator<(
    ComplexBigExponentFloat,
    i64,
    u64,
    u64,
    RoundingMode,
    RoundingMode,
)> {
    Generator::new(
        &exhaustive_complex_big_exponent_float_pow_part_precs_and_rms_gen_var_2,
        &random_complex_big_exponent_float_pow_part_precs_and_rms_gen_var_2,
        &special_random_complex_big_exponent_float_pow_part_precs_and_rms_gen_var_2,
    )
}

// The `i64` is nonzero, and both `u64`s are positive.
pub fn gaussian_rational_pow_part_precs_gen() -> Generator<(GaussianRational, i64, u64, u64)> {
    Generator::new(
        &exhaustive_gaussian_rational_pow_part_precs_gen,
        &random_gaussian_rational_pow_part_precs_gen,
        &special_random_gaussian_rational_pow_part_precs_gen,
    )
}

// The `i64` is nonzero, and both `u64`s are positive. A rounding mode is `Exact` only if the
// corresponding part of the result of
// `ComplexBigExponentFloat::log_base_power_of_2_gaussian_rational_prec_round` is exact.
pub fn gaussian_rational_pow_part_precs_and_rms_gen_var_1()
-> Generator<(GaussianRational, i64, u64, u64, RoundingMode, RoundingMode)> {
    Generator::new(
        &exhaustive_gaussian_rational_pow_part_precs_and_rms_gen_var_1,
        &random_gaussian_rational_pow_part_precs_and_rms_gen_var_1,
        &special_random_gaussian_rational_pow_part_precs_and_rms_gen_var_1,
    )
}

// The `i64` is nonzero, and both `u64`s are positive. A rounding mode is `Exact` only if the
// corresponding part of the result of
// `ComplexBigExponentFloat::log_base_power_of_2_1_plus_x_gaussian_rational_prec_round` is exact.
pub fn gaussian_rational_pow_part_precs_and_rms_gen_var_2()
-> Generator<(GaussianRational, i64, u64, u64, RoundingMode, RoundingMode)> {
    Generator::new(
        &exhaustive_gaussian_rational_pow_part_precs_and_rms_gen_var_2,
        &random_gaussian_rational_pow_part_precs_and_rms_gen_var_2,
        &special_random_gaussian_rational_pow_part_precs_and_rms_gen_var_2,
    )
}

// Both `u64`s are positive, and a rounding mode is `Exact` only if the corresponding part of the
// result of `ComplexFloat::reciprocal_sqrt_prec_round` is exact.
pub fn complex_float_part_precs_and_rms_gen_var_12()
-> Generator<(ComplexFloat, u64, u64, RoundingMode, RoundingMode)> {
    Generator::new(
        &exhaustive_complex_float_part_precs_and_rms_gen_var_12,
        &random_complex_float_part_precs_and_rms_gen_var_12,
        &special_random_complex_float_part_precs_and_rms_gen_var_12,
    )
}

// A rounding mode is `Exact` only if the corresponding part of the result of
// `ComplexFloat::reciprocal_sqrt_round` is exact.
pub fn complex_float_rms_gen_var_11() -> Generator<(ComplexFloat, RoundingMode, RoundingMode)> {
    Generator::new(
        &exhaustive_complex_float_rms_gen_var_11,
        &random_complex_float_rms_gen_var_11,
        &special_random_complex_float_rms_gen_var_11,
    )
}

// Both `u64`s are positive, and a rounding mode is `Exact` only if the corresponding part of the
// result of `ComplexBigExponentFloat::reciprocal_sqrt_prec_round` is exact.
pub fn complex_big_exponent_float_part_precs_and_rms_gen_var_12() -> Generator<(
    ComplexBigExponentFloat,
    u64,
    u64,
    RoundingMode,
    RoundingMode,
)> {
    Generator::new(
        &exhaustive_complex_big_exponent_float_part_precs_and_rms_gen_var_12,
        &random_complex_big_exponent_float_part_precs_and_rms_gen_var_12,
        &special_random_complex_big_exponent_float_part_precs_and_rms_gen_var_12,
    )
}

// Both `u64`s are positive, and a rounding mode is `Exact` only if the corresponding part of the
// result of `ComplexBigExponentFloat::reciprocal_sqrt_gaussian_rational_prec_round` is exact.
pub fn gaussian_rational_part_precs_and_rms_gen_var_7()
-> Generator<(GaussianRational, u64, u64, RoundingMode, RoundingMode)> {
    Generator::new(
        &exhaustive_gaussian_rational_part_precs_and_rms_gen_var_7,
        &random_gaussian_rational_part_precs_and_rms_gen_var_7,
        &special_random_gaussian_rational_part_precs_and_rms_gen_var_7,
    )
}

// Both `u64`s are positive, and a rounding mode is `Exact` only if the corresponding part of the
// result of `ComplexFloat::product_prec_round` is exact.
pub fn complex_float_vec_part_precs_and_rms_gen_var_2()
-> Generator<(Vec<ComplexFloat>, u64, u64, RoundingMode, RoundingMode)> {
    Generator::new(
        &exhaustive_complex_float_vec_part_precs_and_rms_gen_var_2,
        &random_complex_float_vec_part_precs_and_rms_gen_var_2,
        &special_random_complex_float_vec_part_precs_and_rms_gen_var_2,
    )
}

// A rounding mode is `Exact` only if the corresponding part of the result of
// `ComplexFloat::product_round` is exact.
pub fn complex_float_vec_rms_gen_var_2()
-> Generator<(Vec<ComplexFloat>, RoundingMode, RoundingMode)> {
    Generator::new(
        &exhaustive_complex_float_vec_rms_gen_var_2,
        &random_complex_float_vec_rms_gen_var_2,
        &special_random_complex_float_vec_rms_gen_var_2,
    )
}

// Both `u64`s are positive, and a rounding mode is `Exact` only if the corresponding part of the
// result of `ComplexBigExponentFloat::product_prec_round` is exact.
pub fn complex_big_exponent_float_vec_part_precs_and_rms_gen_var_2() -> Generator<(
    Vec<ComplexBigExponentFloat>,
    u64,
    u64,
    RoundingMode,
    RoundingMode,
)> {
    Generator::new(
        &exhaustive_complex_big_exponent_float_vec_part_precs_and_rms_gen_var_2,
        &random_complex_big_exponent_float_vec_part_precs_and_rms_gen_var_2,
        &special_random_complex_big_exponent_float_vec_part_precs_and_rms_gen_var_2,
    )
}

// The random `u64`s are small, so that they can be used as exponents.
pub fn complex_float_pow_u_pair_gen() -> Generator<(ComplexFloat, u64)> {
    Generator::new(
        &exhaustive_complex_float_pow_u_pair_gen,
        &random_complex_float_pow_u_pair_gen,
        &special_random_complex_float_pow_u_pair_gen,
    )
}

// Both precisions are positive. The random exponents are small.
pub fn complex_float_pow_u_part_precs_gen() -> Generator<(ComplexFloat, u64, u64, u64)> {
    Generator::new(
        &exhaustive_complex_float_pow_u_part_precs_gen,
        &random_complex_float_pow_u_part_precs_gen,
        &special_random_complex_float_pow_u_part_precs_gen,
    )
}

// Both precisions are positive. The random exponents are small. A rounding mode is `Exact` only if
// the corresponding part of the result of `ComplexFloat::pow_u_prec_round` is exact.
pub fn complex_float_pow_u_part_precs_and_rms_gen()
-> Generator<(ComplexFloat, u64, u64, u64, RoundingMode, RoundingMode)> {
    Generator::new(
        &exhaustive_complex_float_pow_u_part_precs_and_rms_gen,
        &random_complex_float_pow_u_part_precs_and_rms_gen,
        &special_random_complex_float_pow_u_part_precs_and_rms_gen,
    )
}

// The random `u64`s are small. A rounding mode is `Exact` only if the corresponding part of the
// result of `ComplexFloat::pow_u_round` is exact.
pub fn complex_float_pow_u_rms_gen() -> Generator<(ComplexFloat, u64, RoundingMode, RoundingMode)> {
    Generator::new(
        &exhaustive_complex_float_pow_u_rms_gen,
        &random_complex_float_pow_u_rms_gen,
        &special_random_complex_float_pow_u_rms_gen,
    )
}

// The exponents of the parts are less than 2^16 in absolute value, and the random `u64`s are small,
// so that exact powers are cheap.
pub fn complex_big_exponent_float_pow_u_pair_gen() -> Generator<(ComplexBigExponentFloat, u64)> {
    Generator::new(
        &exhaustive_complex_big_exponent_float_pow_u_pair_gen,
        &random_complex_big_exponent_float_pow_u_pair_gen,
        &special_random_complex_big_exponent_float_pow_u_pair_gen,
    )
}

// Both precisions are positive. The random exponents are small.
pub fn complex_big_exponent_float_pow_u_part_precs_gen()
-> Generator<(ComplexBigExponentFloat, u64, u64, u64)> {
    Generator::new(
        &exhaustive_complex_big_exponent_float_pow_u_part_precs_gen,
        &random_complex_big_exponent_float_pow_u_part_precs_gen,
        &special_random_complex_big_exponent_float_pow_u_part_precs_gen,
    )
}

// Both precisions are positive. The random exponents are small. A rounding mode is `Exact` only if
// the corresponding part of the result of `ComplexBigExponentFloat::pow_u_prec_round` is exact.
pub fn complex_big_exponent_float_pow_u_part_precs_and_rms_gen() -> Generator<(
    ComplexBigExponentFloat,
    u64,
    u64,
    u64,
    RoundingMode,
    RoundingMode,
)> {
    Generator::new(
        &exhaustive_complex_big_exponent_float_pow_u_part_precs_and_rms_gen,
        &random_complex_big_exponent_float_pow_u_part_precs_and_rms_gen,
        &special_random_complex_big_exponent_float_pow_u_part_precs_and_rms_gen,
    )
}

// The random `i64`s are small, so that they can be used as exponents.
pub fn complex_float_pow_s_pair_gen() -> Generator<(ComplexFloat, i64)> {
    Generator::new(
        &exhaustive_complex_float_pow_s_pair_gen,
        &random_complex_float_pow_s_pair_gen,
        &special_random_complex_float_pow_s_pair_gen,
    )
}

// Both precisions are positive. The random exponents are small.
pub fn complex_float_pow_s_part_precs_gen() -> Generator<(ComplexFloat, i64, u64, u64)> {
    Generator::new(
        &exhaustive_complex_float_pow_s_part_precs_gen,
        &random_complex_float_pow_s_part_precs_gen,
        &special_random_complex_float_pow_s_part_precs_gen,
    )
}

// Both precisions are positive. The random exponents are small. A rounding mode is `Exact` only if
// the corresponding part of the result of `ComplexFloat::pow_s_prec_round` is exact.
pub fn complex_float_pow_s_part_precs_and_rms_gen()
-> Generator<(ComplexFloat, i64, u64, u64, RoundingMode, RoundingMode)> {
    Generator::new(
        &exhaustive_complex_float_pow_s_part_precs_and_rms_gen,
        &random_complex_float_pow_s_part_precs_and_rms_gen,
        &special_random_complex_float_pow_s_part_precs_and_rms_gen,
    )
}

// The random `i64`s are small. A rounding mode is `Exact` only if the corresponding part of the
// result of `ComplexFloat::pow_s_round` is exact.
pub fn complex_float_pow_s_rms_gen() -> Generator<(ComplexFloat, i64, RoundingMode, RoundingMode)> {
    Generator::new(
        &exhaustive_complex_float_pow_s_rms_gen,
        &random_complex_float_pow_s_rms_gen,
        &special_random_complex_float_pow_s_rms_gen,
    )
}

// Both precisions are positive. The random exponents are small.
pub fn complex_big_exponent_float_pow_s_part_precs_gen()
-> Generator<(ComplexBigExponentFloat, i64, u64, u64)> {
    Generator::new(
        &exhaustive_complex_big_exponent_float_pow_s_part_precs_gen,
        &random_complex_big_exponent_float_pow_s_part_precs_gen,
        &special_random_complex_big_exponent_float_pow_s_part_precs_gen,
    )
}

// Both precisions are positive. The random exponents are small. A rounding mode is `Exact` only if
// the corresponding part of the result of `ComplexBigExponentFloat::pow_s_prec_round` is exact.
pub fn complex_big_exponent_float_pow_s_part_precs_and_rms_gen() -> Generator<(
    ComplexBigExponentFloat,
    i64,
    u64,
    u64,
    RoundingMode,
    RoundingMode,
)> {
    Generator::new(
        &exhaustive_complex_big_exponent_float_pow_s_part_precs_and_rms_gen,
        &random_complex_big_exponent_float_pow_s_part_precs_and_rms_gen,
        &special_random_complex_big_exponent_float_pow_s_part_precs_and_rms_gen,
    )
}

// The random `Integer`s are small, so that they can be used as exponents.
pub fn complex_float_pow_integer_pair_gen() -> Generator<(ComplexFloat, Integer)> {
    Generator::new(
        &exhaustive_complex_float_pow_integer_pair_gen,
        &random_complex_float_pow_integer_pair_gen,
        &special_random_complex_float_pow_integer_pair_gen,
    )
}

// Both precisions are positive. The random exponents are small.
pub fn complex_float_pow_integer_part_precs_gen() -> Generator<(ComplexFloat, Integer, u64, u64)> {
    Generator::new(
        &exhaustive_complex_float_pow_integer_part_precs_gen,
        &random_complex_float_pow_integer_part_precs_gen,
        &special_random_complex_float_pow_integer_part_precs_gen,
    )
}

// Both precisions are positive. The random exponents are small. A rounding mode is `Exact` only if
// the corresponding part of the result of `ComplexFloat::pow_integer_prec_round` is exact.
pub fn complex_float_pow_integer_part_precs_and_rms_gen()
-> Generator<(ComplexFloat, Integer, u64, u64, RoundingMode, RoundingMode)> {
    Generator::new(
        &exhaustive_complex_float_pow_integer_part_precs_and_rms_gen,
        &random_complex_float_pow_integer_part_precs_and_rms_gen,
        &special_random_complex_float_pow_integer_part_precs_and_rms_gen,
    )
}

// The random `Integer`s are small. A rounding mode is `Exact` only if the corresponding part of the
// result of `ComplexFloat::pow_integer_round` is exact.
pub fn complex_float_pow_integer_rms_gen()
-> Generator<(ComplexFloat, Integer, RoundingMode, RoundingMode)> {
    Generator::new(
        &exhaustive_complex_float_pow_integer_rms_gen,
        &random_complex_float_pow_integer_rms_gen,
        &special_random_complex_float_pow_integer_rms_gen,
    )
}

// Both precisions are positive. The random exponents are small.
pub fn complex_big_exponent_float_pow_integer_part_precs_gen()
-> Generator<(ComplexBigExponentFloat, Integer, u64, u64)> {
    Generator::new(
        &exhaustive_complex_big_exponent_float_pow_integer_part_precs_gen,
        &random_complex_big_exponent_float_pow_integer_part_precs_gen,
        &special_random_complex_big_exponent_float_pow_integer_part_precs_gen,
    )
}

// Both precisions are positive. The random exponents are small. A rounding mode is `Exact` only if
// the corresponding part of the result of `ComplexBigExponentFloat::pow_integer_prec_round` is
// exact.
pub fn complex_big_exponent_float_pow_integer_part_precs_and_rms_gen() -> Generator<(
    ComplexBigExponentFloat,
    Integer,
    u64,
    u64,
    RoundingMode,
    RoundingMode,
)> {
    Generator::new(
        &exhaustive_complex_big_exponent_float_pow_integer_part_precs_and_rms_gen,
        &random_complex_big_exponent_float_pow_integer_part_precs_and_rms_gen,
        &special_random_complex_big_exponent_float_pow_integer_part_precs_and_rms_gen,
    )
}

// The exponents of the parts of the second number are less than 100, so that the powers can be
// computed quickly.
pub fn complex_float_power_pair_gen() -> Generator<(ComplexFloat, ComplexFloat)> {
    Generator::new(
        &exhaustive_complex_float_power_pair_gen,
        &random_complex_float_power_pair_gen,
        &special_random_complex_float_power_pair_gen,
    )
}

// Both precisions are positive. The exponents of the parts of the second number are less than 100,
// so that the powers can be computed quickly.
pub fn complex_float_power_part_precs_gen() -> Generator<(ComplexFloat, ComplexFloat, u64, u64)> {
    Generator::new(
        &exhaustive_complex_float_power_part_precs_gen,
        &random_complex_float_power_part_precs_gen,
        &special_random_complex_float_power_part_precs_gen,
    )
}

// Both precisions are positive, and the exponents of the parts of the second number are less than
// 100. A rounding mode is `Exact` only if the corresponding part of the result of
// `ComplexFloat::pow_prec_round` is exact.
pub fn complex_float_power_part_precs_and_rms_gen() -> Generator<(
    ComplexFloat,
    ComplexFloat,
    u64,
    u64,
    RoundingMode,
    RoundingMode,
)> {
    Generator::new(
        &exhaustive_complex_float_power_part_precs_and_rms_gen,
        &random_complex_float_power_part_precs_and_rms_gen,
        &special_random_complex_float_power_part_precs_and_rms_gen,
    )
}

// The exponents of the parts of the second number are less than 100. A rounding mode is `Exact`
// only if the corresponding part of the result of `ComplexFloat::pow_round` is exact.
pub fn complex_float_power_rms_gen()
-> Generator<(ComplexFloat, ComplexFloat, RoundingMode, RoundingMode)> {
    Generator::new(
        &exhaustive_complex_float_power_rms_gen,
        &random_complex_float_power_rms_gen,
        &special_random_complex_float_power_rms_gen,
    )
}

// Both precisions are positive. The exponents of the parts of the second number are less than 100,
// so that the powers can be computed quickly.
pub fn complex_big_exponent_float_power_part_precs_gen()
-> Generator<(ComplexBigExponentFloat, ComplexBigExponentFloat, u64, u64)> {
    Generator::new(
        &exhaustive_complex_big_exponent_float_power_part_precs_gen,
        &random_complex_big_exponent_float_power_part_precs_gen,
        &special_random_complex_big_exponent_float_power_part_precs_gen,
    )
}

// Both precisions are positive, and the exponents of the parts of the second number are less than
// 100. A rounding mode is `Exact` only if the corresponding part of the result of
// `ComplexBigExponentFloat::pow_prec_round` is exact.
pub fn complex_big_exponent_float_power_part_precs_and_rms_gen() -> Generator<(
    ComplexBigExponentFloat,
    ComplexBigExponentFloat,
    u64,
    u64,
    RoundingMode,
    RoundingMode,
)> {
    Generator::new(
        &exhaustive_complex_big_exponent_float_power_part_precs_and_rms_gen,
        &random_complex_big_exponent_float_power_part_precs_and_rms_gen,
        &special_random_complex_big_exponent_float_power_part_precs_and_rms_gen,
    )
}

// Valid inputs to `ComplexFloat::sinh_prec_round` and `ComplexFloat::sin_prec_round`.
pub fn complex_float_sinh_part_precs_and_rms_gen()
-> Generator<(ComplexFloat, u64, u64, RoundingMode, RoundingMode)> {
    Generator::new(
        &exhaustive_complex_float_sinh_part_precs_and_rms_gen,
        &random_complex_float_sinh_part_precs_and_rms_gen,
        &special_random_complex_float_sinh_part_precs_and_rms_gen,
    )
}

// Valid inputs to `ComplexFloat::sinh_round` and `ComplexFloat::sin_round`.
pub fn complex_float_sinh_rms_gen() -> Generator<(ComplexFloat, RoundingMode, RoundingMode)> {
    Generator::new(
        &exhaustive_complex_float_sinh_rms_gen,
        &random_complex_float_sinh_rms_gen,
        &special_random_complex_float_sinh_rms_gen,
    )
}

// Valid inputs to `ComplexFloat::cosh_prec_round`, `ComplexFloat::cos_prec_round`,
// `ComplexFloat::sech_prec_round`, and `ComplexFloat::sec_prec_round`.
pub fn complex_float_cosh_part_precs_and_rms_gen()
-> Generator<(ComplexFloat, u64, u64, RoundingMode, RoundingMode)> {
    Generator::new(
        &exhaustive_complex_float_cosh_part_precs_and_rms_gen,
        &random_complex_float_cosh_part_precs_and_rms_gen,
        &special_random_complex_float_cosh_part_precs_and_rms_gen,
    )
}

// Valid inputs to `ComplexFloat::cosh_round`, `ComplexFloat::cos_round`,
// `ComplexFloat::sech_round`, and `ComplexFloat::sec_round`.
pub fn complex_float_cosh_rms_gen() -> Generator<(ComplexFloat, RoundingMode, RoundingMode)> {
    Generator::new(
        &exhaustive_complex_float_cosh_rms_gen,
        &random_complex_float_cosh_rms_gen,
        &special_random_complex_float_cosh_rms_gen,
    )
}

// Valid inputs to `ComplexFloat::sinh_cosh_prec_round` and `ComplexFloat::sin_cos_prec_round`.
pub fn complex_float_sinh_with_cosh_part_precs_and_rms_gen()
-> Generator<(ComplexFloat, u64, u64, RoundingMode, RoundingMode)> {
    Generator::new(
        &exhaustive_complex_float_sinh_with_cosh_part_precs_and_rms_gen,
        &random_complex_float_sinh_with_cosh_part_precs_and_rms_gen,
        &special_random_complex_float_sinh_with_cosh_part_precs_and_rms_gen,
    )
}

// Valid inputs to `ComplexFloat::sinh_cosh_round` and `ComplexFloat::sin_cos_round`.
pub fn complex_float_sinh_with_cosh_rms_gen()
-> Generator<(ComplexFloat, RoundingMode, RoundingMode)> {
    Generator::new(
        &exhaustive_complex_float_sinh_with_cosh_rms_gen,
        &random_complex_float_sinh_with_cosh_rms_gen,
        &special_random_complex_float_sinh_with_cosh_rms_gen,
    )
}

// Both `u64`s are positive, and the exponents of both parts of the number are small enough that its
// hyperbolic and trigonometric functions can be computed quickly.
pub fn complex_big_exponent_float_part_precs_gen_var_2()
-> Generator<(ComplexBigExponentFloat, u64, u64)> {
    Generator::new(
        &exhaustive_complex_big_exponent_float_part_precs_gen_var_2,
        &random_complex_big_exponent_float_part_precs_gen_var_2,
        &special_random_complex_big_exponent_float_part_precs_gen_var_2,
    )
}

// Valid inputs to `ComplexBigExponentFloat::sinh_prec_round` and
// `ComplexBigExponentFloat::sin_prec_round`. The exponents are small.
pub fn complex_big_exponent_float_sinh_part_precs_and_rms_gen() -> Generator<(
    ComplexBigExponentFloat,
    u64,
    u64,
    RoundingMode,
    RoundingMode,
)> {
    Generator::new(
        &exhaustive_complex_big_exponent_float_sinh_part_precs_and_rms_gen,
        &random_complex_big_exponent_float_sinh_part_precs_and_rms_gen,
        &special_random_complex_big_exponent_float_sinh_part_precs_and_rms_gen,
    )
}

// Valid inputs to `ComplexBigExponentFloat::cosh_prec_round`,
// `ComplexBigExponentFloat::cos_prec_round`, `ComplexBigExponentFloat::sech_prec_round`, and
// `ComplexBigExponentFloat::sec_prec_round`. The exponents are small.
pub fn complex_big_exponent_float_cosh_part_precs_and_rms_gen() -> Generator<(
    ComplexBigExponentFloat,
    u64,
    u64,
    RoundingMode,
    RoundingMode,
)> {
    Generator::new(
        &exhaustive_complex_big_exponent_float_cosh_part_precs_and_rms_gen,
        &random_complex_big_exponent_float_cosh_part_precs_and_rms_gen,
        &special_random_complex_big_exponent_float_cosh_part_precs_and_rms_gen,
    )
}

// Valid inputs to `ComplexBigExponentFloat::sinh_cosh_prec_round` and
// `ComplexBigExponentFloat::sin_cos_prec_round`. The exponents are small.
pub fn complex_big_exponent_float_sinh_with_cosh_part_precs_and_rms_gen() -> Generator<(
    ComplexBigExponentFloat,
    u64,
    u64,
    RoundingMode,
    RoundingMode,
)> {
    Generator::new(
        &exhaustive_complex_big_exponent_float_sinh_with_cosh_part_precs_and_rms_gen,
        &random_complex_big_exponent_float_sinh_with_cosh_part_precs_and_rms_gen,
        &special_random_complex_big_exponent_float_sinh_with_cosh_part_precs_and_rms_gen,
    )
}

// Valid inputs to `ComplexFloat::sinh_gaussian_rational_prec_round` and
// `ComplexFloat::sin_gaussian_rational_prec_round`.
pub fn gaussian_rational_sinh_part_precs_and_rms_gen()
-> Generator<(GaussianRational, u64, u64, RoundingMode, RoundingMode)> {
    Generator::new(
        &exhaustive_gaussian_rational_sinh_part_precs_and_rms_gen,
        &random_gaussian_rational_sinh_part_precs_and_rms_gen,
        &special_random_gaussian_rational_sinh_part_precs_and_rms_gen,
    )
}

// Valid inputs to `ComplexFloat::cosh_gaussian_rational_prec_round`,
// `ComplexFloat::cos_gaussian_rational_prec_round`,
// `ComplexFloat::sech_gaussian_rational_prec_round`, and
// `ComplexFloat::sec_gaussian_rational_prec_round`.
pub fn gaussian_rational_cosh_part_precs_and_rms_gen()
-> Generator<(GaussianRational, u64, u64, RoundingMode, RoundingMode)> {
    Generator::new(
        &exhaustive_gaussian_rational_cosh_part_precs_and_rms_gen,
        &random_gaussian_rational_cosh_part_precs_and_rms_gen,
        &special_random_gaussian_rational_cosh_part_precs_and_rms_gen,
    )
}

// Valid inputs to `ComplexFloat::sinh_cosh_gaussian_rational_prec_round` and
// `ComplexFloat::sin_cos_gaussian_rational_prec_round`.
pub fn gaussian_rational_sinh_with_cosh_part_precs_and_rms_gen()
-> Generator<(GaussianRational, u64, u64, RoundingMode, RoundingMode)> {
    Generator::new(
        &exhaustive_gaussian_rational_sinh_with_cosh_part_precs_and_rms_gen,
        &random_gaussian_rational_sinh_with_cosh_part_precs_and_rms_gen,
        &special_random_gaussian_rational_sinh_with_cosh_part_precs_and_rms_gen,
    )
}

// Valid inputs to `ComplexFloat::pow_gaussian_rational_prec_round`.
pub fn complex_float_gaussian_rational_power_part_precs_and_rms_gen() -> Generator<(
    ComplexFloat,
    GaussianRational,
    u64,
    u64,
    RoundingMode,
    RoundingMode,
)> {
    Generator::new(
        &exhaustive_complex_float_gaussian_rational_power_part_precs_and_rms_gen,
        &random_complex_float_gaussian_rational_power_part_precs_and_rms_gen,
        &special_random_complex_float_gaussian_rational_power_part_precs_and_rms_gen,
    )
}

// Both `u64`s are positive. The exponents of the parts of the `ComplexFloat` are less than 100.
pub fn gaussian_rational_complex_float_power_part_precs_gen()
-> Generator<(GaussianRational, ComplexFloat, u64, u64)> {
    Generator::new(
        &exhaustive_gaussian_rational_complex_float_power_part_precs_gen,
        &random_gaussian_rational_complex_float_power_part_precs_gen,
        &special_random_gaussian_rational_complex_float_power_part_precs_gen,
    )
}

// Valid inputs to `ComplexFloat::gaussian_rational_pow_prec_round`. The exponents of the parts of
// the `ComplexFloat` are less than 100.
pub fn gaussian_rational_complex_float_power_part_precs_and_rms_gen() -> Generator<(
    GaussianRational,
    ComplexFloat,
    u64,
    u64,
    RoundingMode,
    RoundingMode,
)> {
    Generator::new(
        &exhaustive_gaussian_rational_complex_float_power_part_precs_and_rms_gen,
        &random_gaussian_rational_complex_float_power_part_precs_and_rms_gen,
        &special_random_gaussian_rational_complex_float_power_part_precs_and_rms_gen,
    )
}

// Valid inputs to `ComplexFloat::pow_gaussian_rational_round`.
pub fn complex_float_gaussian_rational_power_rms_gen()
-> Generator<(ComplexFloat, GaussianRational, RoundingMode, RoundingMode)> {
    Generator::new(
        &exhaustive_complex_float_gaussian_rational_power_rms_gen,
        &random_complex_float_gaussian_rational_power_rms_gen,
        &special_random_complex_float_gaussian_rational_power_rms_gen,
    )
}

// Valid inputs to `ComplexBigExponentFloat::pow_gaussian_rational_prec_round`.
pub fn complex_big_exponent_float_gaussian_rational_power_part_precs_and_rms_gen() -> Generator<(
    ComplexBigExponentFloat,
    GaussianRational,
    u64,
    u64,
    RoundingMode,
    RoundingMode,
)> {
    Generator::new(
        &exhaustive_complex_big_exponent_float_gaussian_rational_power_part_precs_and_rms_gen,
        &random_complex_big_exponent_float_gaussian_rational_power_part_precs_and_rms_gen,
        &special_random_complex_big_exponent_float_gaussian_rational_power_part_precs_and_rms_gen,
    )
}

// Both `u64`s are positive. The exponents of the parts of the `ComplexBigExponentFloat` are less
// than 100.
pub fn gaussian_rational_complex_big_exponent_float_power_part_precs_gen()
-> Generator<(GaussianRational, ComplexBigExponentFloat, u64, u64)> {
    Generator::new(
        &exhaustive_gaussian_rational_complex_big_exponent_float_power_part_precs_gen,
        &random_gaussian_rational_complex_big_exponent_float_power_part_precs_gen,
        &special_random_gaussian_rational_complex_big_exponent_float_power_part_precs_gen,
    )
}

// Valid inputs to `ComplexBigExponentFloat::gaussian_rational_pow_prec_round`. The exponents of the
// parts of the `ComplexBigExponentFloat` are less than 100.
pub fn gaussian_rational_complex_big_exponent_float_power_part_precs_and_rms_gen() -> Generator<(
    GaussianRational,
    ComplexBigExponentFloat,
    u64,
    u64,
    RoundingMode,
    RoundingMode,
)> {
    Generator::new(
        &exhaustive_gaussian_rational_complex_big_exponent_float_power_part_precs_and_rms_gen,
        &random_gaussian_rational_complex_big_exponent_float_power_part_precs_and_rms_gen,
        &special_random_gaussian_rational_complex_big_exponent_float_power_part_precs_and_rms_gen,
    )
}

// Both `u64`s are positive.
pub fn gaussian_rational_pair_power_part_precs_gen()
-> Generator<(GaussianRational, GaussianRational, u64, u64)> {
    Generator::new(
        &exhaustive_gaussian_rational_pair_power_part_precs_gen,
        &random_gaussian_rational_pair_power_part_precs_gen,
        &special_random_gaussian_rational_pair_power_part_precs_gen,
    )
}

// Valid inputs to `ComplexFloat::gaussian_rational_pow_gaussian_rational_prec_round`.
pub fn gaussian_rational_pair_power_part_precs_and_rms_gen() -> Generator<(
    GaussianRational,
    GaussianRational,
    u64,
    u64,
    RoundingMode,
    RoundingMode,
)> {
    Generator::new(
        &exhaustive_gaussian_rational_pair_power_part_precs_and_rms_gen,
        &random_gaussian_rational_pair_power_part_precs_and_rms_gen,
        &special_random_gaussian_rational_pair_power_part_precs_and_rms_gen,
    )
}

// Valid inputs to `ComplexFloat::tanh_prec_round`, `ComplexFloat::tan_prec_round`,
// `ComplexFloat::csch_prec_round`, `ComplexFloat::coth_prec_round`, `ComplexFloat::csc_prec_round`,
// and `ComplexFloat::cot_prec_round`.
pub fn complex_float_tanh_part_precs_and_rms_gen()
-> Generator<(ComplexFloat, u64, u64, RoundingMode, RoundingMode)> {
    Generator::new(
        &exhaustive_complex_float_tanh_part_precs_and_rms_gen,
        &random_complex_float_tanh_part_precs_and_rms_gen,
        &special_random_complex_float_tanh_part_precs_and_rms_gen,
    )
}

// Valid inputs to `ComplexFloat::tanh_round`, `ComplexFloat::tan_round`,
// `ComplexFloat::csch_round`, `ComplexFloat::coth_round`, `ComplexFloat::csc_round`, and
// `ComplexFloat::cot_round`.
pub fn complex_float_tanh_rms_gen() -> Generator<(ComplexFloat, RoundingMode, RoundingMode)> {
    Generator::new(
        &exhaustive_complex_float_tanh_rms_gen,
        &random_complex_float_tanh_rms_gen,
        &special_random_complex_float_tanh_rms_gen,
    )
}

// Valid inputs to `ComplexBigExponentFloat::tanh_prec_round`,
// `ComplexBigExponentFloat::tan_prec_round`, `ComplexBigExponentFloat::csch_prec_round`,
// `ComplexBigExponentFloat::coth_prec_round`, `ComplexBigExponentFloat::csc_prec_round`, and
// `ComplexBigExponentFloat::cot_prec_round`. The exponents are small.
pub fn complex_big_exponent_float_tanh_part_precs_and_rms_gen() -> Generator<(
    ComplexBigExponentFloat,
    u64,
    u64,
    RoundingMode,
    RoundingMode,
)> {
    Generator::new(
        &exhaustive_complex_big_exponent_float_tanh_part_precs_and_rms_gen,
        &random_complex_big_exponent_float_tanh_part_precs_and_rms_gen,
        &special_random_complex_big_exponent_float_tanh_part_precs_and_rms_gen,
    )
}

// Valid inputs to `ComplexFloat::tanh_gaussian_rational_prec_round`,
// `ComplexFloat::tan_gaussian_rational_prec_round`,
// `ComplexFloat::csch_gaussian_rational_prec_round`,
// `ComplexFloat::coth_gaussian_rational_prec_round`,
// `ComplexFloat::csc_gaussian_rational_prec_round`, and
// `ComplexFloat::cot_gaussian_rational_prec_round`.
pub fn gaussian_rational_tanh_part_precs_and_rms_gen()
-> Generator<(GaussianRational, u64, u64, RoundingMode, RoundingMode)> {
    Generator::new(
        &exhaustive_gaussian_rational_tanh_part_precs_and_rms_gen,
        &random_gaussian_rational_tanh_part_precs_and_rms_gen,
        &special_random_gaussian_rational_tanh_part_precs_and_rms_gen,
    )
}

// Both precisions are positive. The random `u64`s that aren't precisions are small.
pub fn gaussian_rational_unsigned_part_precs_gen() -> Generator<(GaussianRational, u64, u64, u64)> {
    Generator::new(
        &exhaustive_gaussian_rational_unsigned_part_precs_gen,
        &random_gaussian_rational_unsigned_part_precs_gen,
        &special_random_gaussian_rational_unsigned_part_precs_gen,
    )
}

// Both precisions are positive. The random `i64`s are small.
pub fn gaussian_rational_signed_part_precs_gen() -> Generator<(GaussianRational, i64, u64, u64)> {
    Generator::new(
        &exhaustive_gaussian_rational_signed_part_precs_gen,
        &random_gaussian_rational_signed_part_precs_gen,
        &special_random_gaussian_rational_signed_part_precs_gen,
    )
}

// Both precisions are positive. A rounding mode is `Exact` only if the corresponding part of the
// result of `ComplexFloat::cbrt_prec_round` is exact.
pub fn complex_float_cbrt_part_precs_and_rms_gen()
-> Generator<(ComplexFloat, u64, u64, RoundingMode, RoundingMode)> {
    Generator::new(
        &exhaustive_complex_float_cbrt_part_precs_and_rms_gen,
        &random_complex_float_cbrt_part_precs_and_rms_gen,
        &special_random_complex_float_cbrt_part_precs_and_rms_gen,
    )
}

// A rounding mode is `Exact` only if the corresponding part of the result of
// `ComplexFloat::cbrt_round` is exact.
pub fn complex_float_cbrt_rms_gen() -> Generator<(ComplexFloat, RoundingMode, RoundingMode)> {
    Generator::new(
        &exhaustive_complex_float_cbrt_rms_gen,
        &random_complex_float_cbrt_rms_gen,
        &special_random_complex_float_cbrt_rms_gen,
    )
}

// Both precisions are positive. A rounding mode is `Exact` only if the corresponding part of the
// result of `ComplexBigExponentFloat::cbrt_prec_round` is exact.
pub fn complex_big_exponent_float_cbrt_part_precs_and_rms_gen() -> Generator<(
    ComplexBigExponentFloat,
    u64,
    u64,
    RoundingMode,
    RoundingMode,
)> {
    Generator::new(
        &exhaustive_complex_big_exponent_float_cbrt_part_precs_and_rms_gen,
        &random_complex_big_exponent_float_cbrt_part_precs_and_rms_gen,
        &special_random_complex_big_exponent_float_cbrt_part_precs_and_rms_gen,
    )
}

// Both precisions are positive. A rounding mode is `Exact` only if the corresponding part of the
// result of `ComplexBigExponentFloat::cbrt_gaussian_rational_prec_round` is exact.
pub fn gaussian_rational_cbrt_part_precs_and_rms_gen()
-> Generator<(GaussianRational, u64, u64, RoundingMode, RoundingMode)> {
    Generator::new(
        &exhaustive_gaussian_rational_cbrt_part_precs_and_rms_gen,
        &random_gaussian_rational_cbrt_part_precs_and_rms_gen,
        &special_random_gaussian_rational_cbrt_part_precs_and_rms_gen,
    )
}

// Both precisions are positive. The random `u64`s are small. A rounding mode is `Exact` only if the
// corresponding part of the result of `ComplexFloat::root_u_prec_round` is exact.
pub fn complex_float_root_u_part_precs_and_rms_gen()
-> Generator<(ComplexFloat, u64, u64, u64, RoundingMode, RoundingMode)> {
    Generator::new(
        &exhaustive_complex_float_root_u_part_precs_and_rms_gen,
        &random_complex_float_root_u_part_precs_and_rms_gen,
        &special_random_complex_float_root_u_part_precs_and_rms_gen,
    )
}

// The random `u64`s are small. A rounding mode is `Exact` only if the corresponding part of the
// result of `ComplexFloat::root_u_round` is exact.
pub fn complex_float_root_u_rms_gen() -> Generator<(ComplexFloat, u64, RoundingMode, RoundingMode)>
{
    Generator::new(
        &exhaustive_complex_float_root_u_rms_gen,
        &random_complex_float_root_u_rms_gen,
        &special_random_complex_float_root_u_rms_gen,
    )
}

// Both precisions are positive. The random `u64`s are small. A rounding mode is `Exact` only if the
// corresponding part of the result of `ComplexBigExponentFloat::root_u_prec_round` is exact.
pub fn complex_big_exponent_float_root_u_part_precs_and_rms_gen() -> Generator<(
    ComplexBigExponentFloat,
    u64,
    u64,
    u64,
    RoundingMode,
    RoundingMode,
)> {
    Generator::new(
        &exhaustive_complex_big_exponent_float_root_u_part_precs_and_rms_gen,
        &random_complex_big_exponent_float_root_u_part_precs_and_rms_gen,
        &special_random_complex_big_exponent_float_root_u_part_precs_and_rms_gen,
    )
}

// Both precisions are positive. The random `u64`s are small. A rounding mode is `Exact` only if the
// corresponding part of the result of
// `ComplexBigExponentFloat::root_u_gaussian_rational_prec_round` is exact.
pub fn gaussian_rational_root_u_part_precs_and_rms_gen()
-> Generator<(GaussianRational, u64, u64, u64, RoundingMode, RoundingMode)> {
    Generator::new(
        &exhaustive_gaussian_rational_root_u_part_precs_and_rms_gen,
        &random_gaussian_rational_root_u_part_precs_and_rms_gen,
        &special_random_gaussian_rational_root_u_part_precs_and_rms_gen,
    )
}

// Both precisions are positive. The random `i64`s are small. A rounding mode is `Exact` only if the
// corresponding part of the result of `ComplexFloat::root_s_prec_round` is exact.
pub fn complex_float_root_s_part_precs_and_rms_gen()
-> Generator<(ComplexFloat, i64, u64, u64, RoundingMode, RoundingMode)> {
    Generator::new(
        &exhaustive_complex_float_root_s_part_precs_and_rms_gen,
        &random_complex_float_root_s_part_precs_and_rms_gen,
        &special_random_complex_float_root_s_part_precs_and_rms_gen,
    )
}

// The random `i64`s are small. A rounding mode is `Exact` only if the corresponding part of the
// result of `ComplexFloat::root_s_round` is exact.
pub fn complex_float_root_s_rms_gen() -> Generator<(ComplexFloat, i64, RoundingMode, RoundingMode)>
{
    Generator::new(
        &exhaustive_complex_float_root_s_rms_gen,
        &random_complex_float_root_s_rms_gen,
        &special_random_complex_float_root_s_rms_gen,
    )
}

// Both precisions are positive. The random `i64`s are small. A rounding mode is `Exact` only if the
// corresponding part of the result of `ComplexBigExponentFloat::root_s_prec_round` is exact.
pub fn complex_big_exponent_float_root_s_part_precs_and_rms_gen() -> Generator<(
    ComplexBigExponentFloat,
    i64,
    u64,
    u64,
    RoundingMode,
    RoundingMode,
)> {
    Generator::new(
        &exhaustive_complex_big_exponent_float_root_s_part_precs_and_rms_gen,
        &random_complex_big_exponent_float_root_s_part_precs_and_rms_gen,
        &special_random_complex_big_exponent_float_root_s_part_precs_and_rms_gen,
    )
}

// Both precisions are positive. The random `i64`s are small. A rounding mode is `Exact` only if the
// corresponding part of the result of
// `ComplexBigExponentFloat::root_s_gaussian_rational_prec_round` is exact.
pub fn gaussian_rational_root_s_part_precs_and_rms_gen()
-> Generator<(GaussianRational, i64, u64, u64, RoundingMode, RoundingMode)> {
    Generator::new(
        &exhaustive_gaussian_rational_root_s_part_precs_and_rms_gen,
        &random_gaussian_rational_root_s_part_precs_and_rms_gen,
        &special_random_gaussian_rational_root_s_part_precs_and_rms_gen,
    )
}

// Both precisions are positive. The random exponents are small. A rounding mode is `Exact` only if
// the corresponding part of the result of `ComplexFloat::compound_prec_round` is exact.
pub fn complex_float_compound_part_precs_and_rms_gen()
-> Generator<(ComplexFloat, i64, u64, u64, RoundingMode, RoundingMode)> {
    Generator::new(
        &exhaustive_complex_float_compound_part_precs_and_rms_gen,
        &random_complex_float_compound_part_precs_and_rms_gen,
        &special_random_complex_float_compound_part_precs_and_rms_gen,
    )
}

// The random exponents are small. A rounding mode is `Exact` only if the corresponding part of the
// result of `ComplexFloat::compound_round` is exact.
pub fn complex_float_compound_rms_gen() -> Generator<(ComplexFloat, i64, RoundingMode, RoundingMode)>
{
    Generator::new(
        &exhaustive_complex_float_compound_rms_gen,
        &random_complex_float_compound_rms_gen,
        &special_random_complex_float_compound_rms_gen,
    )
}

// Both precisions are positive. The random exponents are small. A rounding mode is `Exact` only if
// the corresponding part of the result of `ComplexBigExponentFloat::compound_prec_round` is exact.
pub fn complex_big_exponent_float_compound_part_precs_and_rms_gen() -> Generator<(
    ComplexBigExponentFloat,
    i64,
    u64,
    u64,
    RoundingMode,
    RoundingMode,
)> {
    Generator::new(
        &exhaustive_complex_big_exponent_float_compound_part_precs_and_rms_gen,
        &random_complex_big_exponent_float_compound_part_precs_and_rms_gen,
        &special_random_complex_big_exponent_float_compound_part_precs_and_rms_gen,
    )
}

// Both precisions are positive. The random exponents are small. A rounding mode is `Exact` only if
// the corresponding part of the result of
// `ComplexBigExponentFloat::compound_gaussian_rational_prec_round` is exact.
pub fn gaussian_rational_compound_part_precs_and_rms_gen()
-> Generator<(GaussianRational, i64, u64, u64, RoundingMode, RoundingMode)> {
    Generator::new(
        &exhaustive_gaussian_rational_compound_part_precs_and_rms_gen,
        &random_gaussian_rational_compound_part_precs_and_rms_gen,
        &special_random_gaussian_rational_compound_part_precs_and_rms_gen,
    )
}

// Both precisions are positive. A rounding mode is `Exact` only if the corresponding part of the
// result of `ComplexFloat::asin_prec_round` is exact.
pub fn complex_float_asin_part_precs_and_rms_gen()
-> Generator<(ComplexFloat, u64, u64, RoundingMode, RoundingMode)> {
    Generator::new(
        &exhaustive_complex_float_asin_part_precs_and_rms_gen,
        &random_complex_float_asin_part_precs_and_rms_gen,
        &special_random_complex_float_asin_part_precs_and_rms_gen,
    )
}

// A rounding mode is `Exact` only if the corresponding part of the result of
// `ComplexFloat::asin_round` is exact.
pub fn complex_float_asin_rms_gen() -> Generator<(ComplexFloat, RoundingMode, RoundingMode)> {
    Generator::new(
        &exhaustive_complex_float_asin_rms_gen,
        &random_complex_float_asin_rms_gen,
        &special_random_complex_float_asin_rms_gen,
    )
}

// Both precisions are positive. A rounding mode is `Exact` only if the corresponding part of the
// result of `ComplexBigExponentFloat::asin_prec_round` is exact.
pub fn complex_big_exponent_float_asin_part_precs_and_rms_gen() -> Generator<(
    ComplexBigExponentFloat,
    u64,
    u64,
    RoundingMode,
    RoundingMode,
)> {
    Generator::new(
        &exhaustive_complex_big_exponent_float_asin_part_precs_and_rms_gen,
        &random_complex_big_exponent_float_asin_part_precs_and_rms_gen,
        &special_random_complex_big_exponent_float_asin_part_precs_and_rms_gen,
    )
}

// Both precisions are positive. A rounding mode is `Exact` only if the corresponding part of the
// result of `ComplexBigExponentFloat::asin_gaussian_rational_prec_round` is exact.
pub fn gaussian_rational_asin_part_precs_and_rms_gen()
-> Generator<(GaussianRational, u64, u64, RoundingMode, RoundingMode)> {
    Generator::new(
        &exhaustive_gaussian_rational_asin_part_precs_and_rms_gen,
        &random_gaussian_rational_asin_part_precs_and_rms_gen,
        &special_random_gaussian_rational_asin_part_precs_and_rms_gen,
    )
}

// Both precisions are positive. A rounding mode is `Exact` only if the corresponding part of the
// result of `ComplexFloat::acos_prec_round` is exact.
pub fn complex_float_acos_part_precs_and_rms_gen()
-> Generator<(ComplexFloat, u64, u64, RoundingMode, RoundingMode)> {
    Generator::new(
        &exhaustive_complex_float_acos_part_precs_and_rms_gen,
        &random_complex_float_acos_part_precs_and_rms_gen,
        &special_random_complex_float_acos_part_precs_and_rms_gen,
    )
}

// A rounding mode is `Exact` only if the corresponding part of the result of
// `ComplexFloat::acos_round` is exact.
pub fn complex_float_acos_rms_gen() -> Generator<(ComplexFloat, RoundingMode, RoundingMode)> {
    Generator::new(
        &exhaustive_complex_float_acos_rms_gen,
        &random_complex_float_acos_rms_gen,
        &special_random_complex_float_acos_rms_gen,
    )
}

// Both precisions are positive. A rounding mode is `Exact` only if the corresponding part of the
// result of `ComplexBigExponentFloat::acos_prec_round` is exact.
pub fn complex_big_exponent_float_acos_part_precs_and_rms_gen() -> Generator<(
    ComplexBigExponentFloat,
    u64,
    u64,
    RoundingMode,
    RoundingMode,
)> {
    Generator::new(
        &exhaustive_complex_big_exponent_float_acos_part_precs_and_rms_gen,
        &random_complex_big_exponent_float_acos_part_precs_and_rms_gen,
        &special_random_complex_big_exponent_float_acos_part_precs_and_rms_gen,
    )
}

// Both precisions are positive. A rounding mode is `Exact` only if the corresponding part of the
// result of `ComplexBigExponentFloat::acos_gaussian_rational_prec_round` is exact.
pub fn gaussian_rational_acos_part_precs_and_rms_gen()
-> Generator<(GaussianRational, u64, u64, RoundingMode, RoundingMode)> {
    Generator::new(
        &exhaustive_gaussian_rational_acos_part_precs_and_rms_gen,
        &random_gaussian_rational_acos_part_precs_and_rms_gen,
        &special_random_gaussian_rational_acos_part_precs_and_rms_gen,
    )
}

// Both precisions are positive. A rounding mode is `Exact` only if the corresponding part of the
// result of `ComplexFloat::atan_prec_round` is exact.
pub fn complex_float_atan_part_precs_and_rms_gen()
-> Generator<(ComplexFloat, u64, u64, RoundingMode, RoundingMode)> {
    Generator::new(
        &exhaustive_complex_float_atan_part_precs_and_rms_gen,
        &random_complex_float_atan_part_precs_and_rms_gen,
        &special_random_complex_float_atan_part_precs_and_rms_gen,
    )
}

// A rounding mode is `Exact` only if the corresponding part of the result of
// `ComplexFloat::atan_round` is exact.
pub fn complex_float_atan_rms_gen() -> Generator<(ComplexFloat, RoundingMode, RoundingMode)> {
    Generator::new(
        &exhaustive_complex_float_atan_rms_gen,
        &random_complex_float_atan_rms_gen,
        &special_random_complex_float_atan_rms_gen,
    )
}

// Both precisions are positive. A rounding mode is `Exact` only if the corresponding part of the
// result of `ComplexBigExponentFloat::atan_prec_round` is exact.
pub fn complex_big_exponent_float_atan_part_precs_and_rms_gen() -> Generator<(
    ComplexBigExponentFloat,
    u64,
    u64,
    RoundingMode,
    RoundingMode,
)> {
    Generator::new(
        &exhaustive_complex_big_exponent_float_atan_part_precs_and_rms_gen,
        &random_complex_big_exponent_float_atan_part_precs_and_rms_gen,
        &special_random_complex_big_exponent_float_atan_part_precs_and_rms_gen,
    )
}

// Both precisions are positive. A rounding mode is `Exact` only if the corresponding part of the
// result of `ComplexBigExponentFloat::atan_gaussian_rational_prec_round` is exact.
pub fn gaussian_rational_atan_part_precs_and_rms_gen()
-> Generator<(GaussianRational, u64, u64, RoundingMode, RoundingMode)> {
    Generator::new(
        &exhaustive_gaussian_rational_atan_part_precs_and_rms_gen,
        &random_gaussian_rational_atan_part_precs_and_rms_gen,
        &special_random_gaussian_rational_atan_part_precs_and_rms_gen,
    )
}

// Both precisions are positive. A rounding mode is `Exact` only if the corresponding part of the
// result of `ComplexFloat::asinh_prec_round` is exact.
pub fn complex_float_asinh_part_precs_and_rms_gen()
-> Generator<(ComplexFloat, u64, u64, RoundingMode, RoundingMode)> {
    Generator::new(
        &exhaustive_complex_float_asinh_part_precs_and_rms_gen,
        &random_complex_float_asinh_part_precs_and_rms_gen,
        &special_random_complex_float_asinh_part_precs_and_rms_gen,
    )
}

// A rounding mode is `Exact` only if the corresponding part of the result of
// `ComplexFloat::asinh_round` is exact.
pub fn complex_float_asinh_rms_gen() -> Generator<(ComplexFloat, RoundingMode, RoundingMode)> {
    Generator::new(
        &exhaustive_complex_float_asinh_rms_gen,
        &random_complex_float_asinh_rms_gen,
        &special_random_complex_float_asinh_rms_gen,
    )
}

// Both precisions are positive. A rounding mode is `Exact` only if the corresponding part of the
// result of `ComplexBigExponentFloat::asinh_prec_round` is exact.
pub fn complex_big_exponent_float_asinh_part_precs_and_rms_gen() -> Generator<(
    ComplexBigExponentFloat,
    u64,
    u64,
    RoundingMode,
    RoundingMode,
)> {
    Generator::new(
        &exhaustive_complex_big_exponent_float_asinh_part_precs_and_rms_gen,
        &random_complex_big_exponent_float_asinh_part_precs_and_rms_gen,
        &special_random_complex_big_exponent_float_asinh_part_precs_and_rms_gen,
    )
}

// Both precisions are positive. A rounding mode is `Exact` only if the corresponding part of the
// result of `ComplexBigExponentFloat::asinh_gaussian_rational_prec_round` is exact.
pub fn gaussian_rational_asinh_part_precs_and_rms_gen()
-> Generator<(GaussianRational, u64, u64, RoundingMode, RoundingMode)> {
    Generator::new(
        &exhaustive_gaussian_rational_asinh_part_precs_and_rms_gen,
        &random_gaussian_rational_asinh_part_precs_and_rms_gen,
        &special_random_gaussian_rational_asinh_part_precs_and_rms_gen,
    )
}

// Both precisions are positive. A rounding mode is `Exact` only if the corresponding part of the
// result of `ComplexFloat::acosh_prec_round` is exact.
pub fn complex_float_acosh_part_precs_and_rms_gen()
-> Generator<(ComplexFloat, u64, u64, RoundingMode, RoundingMode)> {
    Generator::new(
        &exhaustive_complex_float_acosh_part_precs_and_rms_gen,
        &random_complex_float_acosh_part_precs_and_rms_gen,
        &special_random_complex_float_acosh_part_precs_and_rms_gen,
    )
}

// A rounding mode is `Exact` only if the corresponding part of the result of
// `ComplexFloat::acosh_round` is exact.
pub fn complex_float_acosh_rms_gen() -> Generator<(ComplexFloat, RoundingMode, RoundingMode)> {
    Generator::new(
        &exhaustive_complex_float_acosh_rms_gen,
        &random_complex_float_acosh_rms_gen,
        &special_random_complex_float_acosh_rms_gen,
    )
}

// Both precisions are positive. A rounding mode is `Exact` only if the corresponding part of the
// result of `ComplexBigExponentFloat::acosh_prec_round` is exact.
pub fn complex_big_exponent_float_acosh_part_precs_and_rms_gen() -> Generator<(
    ComplexBigExponentFloat,
    u64,
    u64,
    RoundingMode,
    RoundingMode,
)> {
    Generator::new(
        &exhaustive_complex_big_exponent_float_acosh_part_precs_and_rms_gen,
        &random_complex_big_exponent_float_acosh_part_precs_and_rms_gen,
        &special_random_complex_big_exponent_float_acosh_part_precs_and_rms_gen,
    )
}

// Both precisions are positive. A rounding mode is `Exact` only if the corresponding part of the
// result of `ComplexBigExponentFloat::acosh_gaussian_rational_prec_round` is exact.
pub fn gaussian_rational_acosh_part_precs_and_rms_gen()
-> Generator<(GaussianRational, u64, u64, RoundingMode, RoundingMode)> {
    Generator::new(
        &exhaustive_gaussian_rational_acosh_part_precs_and_rms_gen,
        &random_gaussian_rational_acosh_part_precs_and_rms_gen,
        &special_random_gaussian_rational_acosh_part_precs_and_rms_gen,
    )
}

// Both precisions are positive. A rounding mode is `Exact` only if the corresponding part of the
// result of `ComplexFloat::atanh_prec_round` is exact.
pub fn complex_float_atanh_part_precs_and_rms_gen()
-> Generator<(ComplexFloat, u64, u64, RoundingMode, RoundingMode)> {
    Generator::new(
        &exhaustive_complex_float_atanh_part_precs_and_rms_gen,
        &random_complex_float_atanh_part_precs_and_rms_gen,
        &special_random_complex_float_atanh_part_precs_and_rms_gen,
    )
}

// A rounding mode is `Exact` only if the corresponding part of the result of
// `ComplexFloat::atanh_round` is exact.
pub fn complex_float_atanh_rms_gen() -> Generator<(ComplexFloat, RoundingMode, RoundingMode)> {
    Generator::new(
        &exhaustive_complex_float_atanh_rms_gen,
        &random_complex_float_atanh_rms_gen,
        &special_random_complex_float_atanh_rms_gen,
    )
}

// Both precisions are positive. A rounding mode is `Exact` only if the corresponding part of the
// result of `ComplexBigExponentFloat::atanh_prec_round` is exact.
pub fn complex_big_exponent_float_atanh_part_precs_and_rms_gen() -> Generator<(
    ComplexBigExponentFloat,
    u64,
    u64,
    RoundingMode,
    RoundingMode,
)> {
    Generator::new(
        &exhaustive_complex_big_exponent_float_atanh_part_precs_and_rms_gen,
        &random_complex_big_exponent_float_atanh_part_precs_and_rms_gen,
        &special_random_complex_big_exponent_float_atanh_part_precs_and_rms_gen,
    )
}

// Both precisions are positive. A rounding mode is `Exact` only if the corresponding part of the
// result of `ComplexBigExponentFloat::atanh_gaussian_rational_prec_round` is exact.
pub fn gaussian_rational_atanh_part_precs_and_rms_gen()
-> Generator<(GaussianRational, u64, u64, RoundingMode, RoundingMode)> {
    Generator::new(
        &exhaustive_gaussian_rational_atanh_part_precs_and_rms_gen,
        &random_gaussian_rational_atanh_part_precs_and_rms_gen,
        &special_random_gaussian_rational_atanh_part_precs_and_rms_gen,
    )
}

// Both `u64`s are positive.
pub fn float_part_precs_gen() -> Generator<(Float, u64, u64)> {
    Generator::new(
        &exhaustive_float_part_precs_gen,
        &random_float_part_precs_gen,
        &special_random_float_part_precs_gen,
    )
}

// Both `u64`s are positive, and a rounding mode is `Exact` only if the corresponding part of the
// result of `ComplexFloat::cis_prec_round` is exact.
pub fn float_cis_part_precs_and_rms_gen() -> Generator<(Float, u64, u64, RoundingMode, RoundingMode)>
{
    Generator::new(
        &exhaustive_float_cis_part_precs_and_rms_gen,
        &random_float_cis_part_precs_and_rms_gen,
        &special_random_float_cis_part_precs_and_rms_gen,
    )
}

// A rounding mode is `Exact` only if the corresponding part of the result of
// `ComplexFloat::cis_round` is exact.
pub fn float_cis_rms_gen() -> Generator<(Float, RoundingMode, RoundingMode)> {
    Generator::new(
        &exhaustive_float_cis_rms_gen,
        &random_float_cis_rms_gen,
        &special_random_float_cis_rms_gen,
    )
}

// Both `u64`s are positive, and a rounding mode is `Exact` only if the corresponding part of the
// result of `ComplexFloat::cis_pi_prec_round` is exact.
pub fn float_cis_pi_part_precs_and_rms_gen()
-> Generator<(Float, u64, u64, RoundingMode, RoundingMode)> {
    Generator::new(
        &exhaustive_float_cis_pi_part_precs_and_rms_gen,
        &random_float_cis_pi_part_precs_and_rms_gen,
        &special_random_float_cis_pi_part_precs_and_rms_gen,
    )
}

// A rounding mode is `Exact` only if the corresponding part of the result of
// `ComplexFloat::cis_pi_round` is exact.
pub fn float_cis_pi_rms_gen() -> Generator<(Float, RoundingMode, RoundingMode)> {
    Generator::new(
        &exhaustive_float_cis_pi_rms_gen,
        &random_float_cis_pi_rms_gen,
        &special_random_float_cis_pi_rms_gen,
    )
}

// The last two `u64`s are positive.
pub fn float_period_part_precs_gen() -> Generator<(Float, u64, u64, u64)> {
    Generator::new(
        &exhaustive_float_period_part_precs_gen,
        &random_float_period_part_precs_gen,
        &special_random_float_period_part_precs_gen,
    )
}

// The last two `u64`s are positive, and a rounding mode is `Exact` only if the corresponding part
// of the result of `ComplexFloat::cis_with_period_prec_round` is exact.
pub fn float_cis_with_period_part_precs_and_rms_gen()
-> Generator<(Float, u64, u64, u64, RoundingMode, RoundingMode)> {
    Generator::new(
        &exhaustive_float_cis_with_period_part_precs_and_rms_gen,
        &random_float_cis_with_period_part_precs_and_rms_gen,
        &special_random_float_cis_with_period_part_precs_and_rms_gen,
    )
}

// A rounding mode is `Exact` only if the corresponding part of the result of
// `ComplexFloat::cis_with_period_round` is exact.
pub fn float_cis_with_period_rms_gen() -> Generator<(Float, u64, RoundingMode, RoundingMode)> {
    Generator::new(
        &exhaustive_float_cis_with_period_rms_gen,
        &random_float_cis_with_period_rms_gen,
        &special_random_float_cis_with_period_rms_gen,
    )
}

// Both `u64`s are positive. The `BigExponentFloat` is small enough for a trigonometric function to
// take it as an angle in radians.
pub fn big_exponent_float_cis_part_precs_gen() -> Generator<(BigExponentFloat, u64, u64)> {
    Generator::new(
        &exhaustive_big_exponent_float_cis_part_precs_gen,
        &random_big_exponent_float_cis_part_precs_gen,
        &special_random_big_exponent_float_cis_part_precs_gen,
    )
}

// Both `u64`s are positive, and a rounding mode is `Exact` only if the corresponding part of the
// result of `ComplexBigExponentFloat::cis_prec_round` is exact. The `BigExponentFloat` is small
// enough for a trigonometric function to take it as an angle in radians.
pub fn big_exponent_float_cis_part_precs_and_rms_gen()
-> Generator<(BigExponentFloat, u64, u64, RoundingMode, RoundingMode)> {
    Generator::new(
        &exhaustive_big_exponent_float_cis_part_precs_and_rms_gen,
        &random_big_exponent_float_cis_part_precs_and_rms_gen,
        &special_random_big_exponent_float_cis_part_precs_and_rms_gen,
    )
}

// Both `u64`s are positive, and a rounding mode is `Exact` only if the corresponding part of the
// result of `ComplexBigExponentFloat::cis_pi_prec_round` is exact.
pub fn big_exponent_float_cis_pi_part_precs_and_rms_gen()
-> Generator<(BigExponentFloat, u64, u64, RoundingMode, RoundingMode)> {
    Generator::new(
        &exhaustive_big_exponent_float_cis_pi_part_precs_and_rms_gen,
        &random_big_exponent_float_cis_pi_part_precs_and_rms_gen,
        &special_random_big_exponent_float_cis_pi_part_precs_and_rms_gen,
    )
}

// The last two `u64`s are positive.
pub fn big_exponent_float_period_part_precs_gen() -> Generator<(BigExponentFloat, u64, u64, u64)> {
    Generator::new(
        &exhaustive_big_exponent_float_period_part_precs_gen,
        &random_big_exponent_float_period_part_precs_gen,
        &special_random_big_exponent_float_period_part_precs_gen,
    )
}

// The last two `u64`s are positive, and a rounding mode is `Exact` only if the corresponding part
// of the result of `ComplexBigExponentFloat::cis_with_period_prec_round` is exact.
pub fn big_exponent_float_cis_with_period_part_precs_and_rms_gen()
-> Generator<(BigExponentFloat, u64, u64, u64, RoundingMode, RoundingMode)> {
    Generator::new(
        &exhaustive_big_exponent_float_cis_with_period_part_precs_and_rms_gen,
        &random_big_exponent_float_cis_with_period_part_precs_and_rms_gen,
        &special_random_big_exponent_float_cis_with_period_part_precs_and_rms_gen,
    )
}

// Both `u64`s are positive.
pub fn rational_part_precs_gen() -> Generator<(Rational, u64, u64)> {
    Generator::new(
        &exhaustive_rational_part_precs_gen,
        &random_rational_part_precs_gen,
        &special_random_rational_part_precs_gen,
    )
}

// Both `u64`s are positive, and a rounding mode is `Exact` only if the corresponding part of the
// result of `ComplexBigExponentFloat::cis_rational_prec_round` is exact.
pub fn rational_cis_part_precs_and_rms_gen()
-> Generator<(Rational, u64, u64, RoundingMode, RoundingMode)> {
    Generator::new(
        &exhaustive_rational_cis_part_precs_and_rms_gen,
        &random_rational_cis_part_precs_and_rms_gen,
        &special_random_rational_cis_part_precs_and_rms_gen,
    )
}

// Both `u64`s are positive, and a rounding mode is `Exact` only if the corresponding part of the
// result of `ComplexBigExponentFloat::cis_pi_rational_prec_round` is exact.
pub fn rational_cis_pi_part_precs_and_rms_gen()
-> Generator<(Rational, u64, u64, RoundingMode, RoundingMode)> {
    Generator::new(
        &exhaustive_rational_cis_pi_part_precs_and_rms_gen,
        &random_rational_cis_pi_part_precs_and_rms_gen,
        &special_random_rational_cis_pi_part_precs_and_rms_gen,
    )
}

// The last two `u64`s are positive.
pub fn rational_period_part_precs_gen() -> Generator<(Rational, u64, u64, u64)> {
    Generator::new(
        &exhaustive_rational_period_part_precs_gen,
        &random_rational_period_part_precs_gen,
        &special_random_rational_period_part_precs_gen,
    )
}

// The last two `u64`s are positive, and a rounding mode is `Exact` only if the corresponding part
// of the result of `ComplexBigExponentFloat::cis_with_period_rational_prec_round` is exact.
pub fn rational_cis_with_period_part_precs_and_rms_gen()
-> Generator<(Rational, u64, u64, u64, RoundingMode, RoundingMode)> {
    Generator::new(
        &exhaustive_rational_cis_with_period_part_precs_and_rms_gen,
        &random_rational_cis_with_period_part_precs_and_rms_gen,
        &special_random_rational_cis_with_period_part_precs_and_rms_gen,
    )
}

// Both precisions are positive. A rounding mode is `Exact` only if the corresponding part of the
// result of `ComplexFloat::acsc_prec_round` is exact.
pub fn complex_float_acsc_part_precs_and_rms_gen()
-> Generator<(ComplexFloat, u64, u64, RoundingMode, RoundingMode)> {
    Generator::new(
        &exhaustive_complex_float_acsc_part_precs_and_rms_gen,
        &random_complex_float_acsc_part_precs_and_rms_gen,
        &special_random_complex_float_acsc_part_precs_and_rms_gen,
    )
}

// A rounding mode is `Exact` only if the corresponding part of the result of
// `ComplexFloat::acsc_round` is exact.
pub fn complex_float_acsc_rms_gen() -> Generator<(ComplexFloat, RoundingMode, RoundingMode)> {
    Generator::new(
        &exhaustive_complex_float_acsc_rms_gen,
        &random_complex_float_acsc_rms_gen,
        &special_random_complex_float_acsc_rms_gen,
    )
}

// Both precisions are positive. A rounding mode is `Exact` only if the corresponding part of the
// result of `ComplexBigExponentFloat::acsc_prec_round` is exact.
pub fn complex_big_exponent_float_acsc_part_precs_and_rms_gen() -> Generator<(
    ComplexBigExponentFloat,
    u64,
    u64,
    RoundingMode,
    RoundingMode,
)> {
    Generator::new(
        &exhaustive_complex_big_exponent_float_acsc_part_precs_and_rms_gen,
        &random_complex_big_exponent_float_acsc_part_precs_and_rms_gen,
        &special_random_complex_big_exponent_float_acsc_part_precs_and_rms_gen,
    )
}

// Both precisions are positive. A rounding mode is `Exact` only if the corresponding part of the
// result of `ComplexBigExponentFloat::acsc_gaussian_rational_prec_round` is exact.
pub fn gaussian_rational_acsc_part_precs_and_rms_gen()
-> Generator<(GaussianRational, u64, u64, RoundingMode, RoundingMode)> {
    Generator::new(
        &exhaustive_gaussian_rational_acsc_part_precs_and_rms_gen,
        &random_gaussian_rational_acsc_part_precs_and_rms_gen,
        &special_random_gaussian_rational_acsc_part_precs_and_rms_gen,
    )
}

// Both precisions are positive. A rounding mode is `Exact` only if the corresponding part of the
// result of `ComplexFloat::asec_prec_round` is exact.
pub fn complex_float_asec_part_precs_and_rms_gen()
-> Generator<(ComplexFloat, u64, u64, RoundingMode, RoundingMode)> {
    Generator::new(
        &exhaustive_complex_float_asec_part_precs_and_rms_gen,
        &random_complex_float_asec_part_precs_and_rms_gen,
        &special_random_complex_float_asec_part_precs_and_rms_gen,
    )
}

// A rounding mode is `Exact` only if the corresponding part of the result of
// `ComplexFloat::asec_round` is exact.
pub fn complex_float_asec_rms_gen() -> Generator<(ComplexFloat, RoundingMode, RoundingMode)> {
    Generator::new(
        &exhaustive_complex_float_asec_rms_gen,
        &random_complex_float_asec_rms_gen,
        &special_random_complex_float_asec_rms_gen,
    )
}

// Both precisions are positive. A rounding mode is `Exact` only if the corresponding part of the
// result of `ComplexBigExponentFloat::asec_prec_round` is exact.
pub fn complex_big_exponent_float_asec_part_precs_and_rms_gen() -> Generator<(
    ComplexBigExponentFloat,
    u64,
    u64,
    RoundingMode,
    RoundingMode,
)> {
    Generator::new(
        &exhaustive_complex_big_exponent_float_asec_part_precs_and_rms_gen,
        &random_complex_big_exponent_float_asec_part_precs_and_rms_gen,
        &special_random_complex_big_exponent_float_asec_part_precs_and_rms_gen,
    )
}

// Both precisions are positive. A rounding mode is `Exact` only if the corresponding part of the
// result of `ComplexBigExponentFloat::asec_gaussian_rational_prec_round` is exact.
pub fn gaussian_rational_asec_part_precs_and_rms_gen()
-> Generator<(GaussianRational, u64, u64, RoundingMode, RoundingMode)> {
    Generator::new(
        &exhaustive_gaussian_rational_asec_part_precs_and_rms_gen,
        &random_gaussian_rational_asec_part_precs_and_rms_gen,
        &special_random_gaussian_rational_asec_part_precs_and_rms_gen,
    )
}

// Both precisions are positive. A rounding mode is `Exact` only if the corresponding part of the
// result of `ComplexFloat::acot_prec_round` is exact.
pub fn complex_float_acot_part_precs_and_rms_gen()
-> Generator<(ComplexFloat, u64, u64, RoundingMode, RoundingMode)> {
    Generator::new(
        &exhaustive_complex_float_acot_part_precs_and_rms_gen,
        &random_complex_float_acot_part_precs_and_rms_gen,
        &special_random_complex_float_acot_part_precs_and_rms_gen,
    )
}

// A rounding mode is `Exact` only if the corresponding part of the result of
// `ComplexFloat::acot_round` is exact.
pub fn complex_float_acot_rms_gen() -> Generator<(ComplexFloat, RoundingMode, RoundingMode)> {
    Generator::new(
        &exhaustive_complex_float_acot_rms_gen,
        &random_complex_float_acot_rms_gen,
        &special_random_complex_float_acot_rms_gen,
    )
}

// Both precisions are positive. A rounding mode is `Exact` only if the corresponding part of the
// result of `ComplexBigExponentFloat::acot_prec_round` is exact.
pub fn complex_big_exponent_float_acot_part_precs_and_rms_gen() -> Generator<(
    ComplexBigExponentFloat,
    u64,
    u64,
    RoundingMode,
    RoundingMode,
)> {
    Generator::new(
        &exhaustive_complex_big_exponent_float_acot_part_precs_and_rms_gen,
        &random_complex_big_exponent_float_acot_part_precs_and_rms_gen,
        &special_random_complex_big_exponent_float_acot_part_precs_and_rms_gen,
    )
}

// Both precisions are positive. A rounding mode is `Exact` only if the corresponding part of the
// result of `ComplexBigExponentFloat::acot_gaussian_rational_prec_round` is exact.
pub fn gaussian_rational_acot_part_precs_and_rms_gen()
-> Generator<(GaussianRational, u64, u64, RoundingMode, RoundingMode)> {
    Generator::new(
        &exhaustive_gaussian_rational_acot_part_precs_and_rms_gen,
        &random_gaussian_rational_acot_part_precs_and_rms_gen,
        &special_random_gaussian_rational_acot_part_precs_and_rms_gen,
    )
}

// Both precisions are positive. A rounding mode is `Exact` only if the corresponding part of the
// result of `ComplexFloat::acsch_prec_round` is exact.
pub fn complex_float_acsch_part_precs_and_rms_gen()
-> Generator<(ComplexFloat, u64, u64, RoundingMode, RoundingMode)> {
    Generator::new(
        &exhaustive_complex_float_acsch_part_precs_and_rms_gen,
        &random_complex_float_acsch_part_precs_and_rms_gen,
        &special_random_complex_float_acsch_part_precs_and_rms_gen,
    )
}

// A rounding mode is `Exact` only if the corresponding part of the result of
// `ComplexFloat::acsch_round` is exact.
pub fn complex_float_acsch_rms_gen() -> Generator<(ComplexFloat, RoundingMode, RoundingMode)> {
    Generator::new(
        &exhaustive_complex_float_acsch_rms_gen,
        &random_complex_float_acsch_rms_gen,
        &special_random_complex_float_acsch_rms_gen,
    )
}

// Both precisions are positive. A rounding mode is `Exact` only if the corresponding part of the
// result of `ComplexBigExponentFloat::acsch_prec_round` is exact.
pub fn complex_big_exponent_float_acsch_part_precs_and_rms_gen() -> Generator<(
    ComplexBigExponentFloat,
    u64,
    u64,
    RoundingMode,
    RoundingMode,
)> {
    Generator::new(
        &exhaustive_complex_big_exponent_float_acsch_part_precs_and_rms_gen,
        &random_complex_big_exponent_float_acsch_part_precs_and_rms_gen,
        &special_random_complex_big_exponent_float_acsch_part_precs_and_rms_gen,
    )
}

// Both precisions are positive. A rounding mode is `Exact` only if the corresponding part of the
// result of `ComplexBigExponentFloat::acsch_gaussian_rational_prec_round` is exact.
pub fn gaussian_rational_acsch_part_precs_and_rms_gen()
-> Generator<(GaussianRational, u64, u64, RoundingMode, RoundingMode)> {
    Generator::new(
        &exhaustive_gaussian_rational_acsch_part_precs_and_rms_gen,
        &random_gaussian_rational_acsch_part_precs_and_rms_gen,
        &special_random_gaussian_rational_acsch_part_precs_and_rms_gen,
    )
}

// Both precisions are positive. A rounding mode is `Exact` only if the corresponding part of the
// result of `ComplexFloat::asech_prec_round` is exact.
pub fn complex_float_asech_part_precs_and_rms_gen()
-> Generator<(ComplexFloat, u64, u64, RoundingMode, RoundingMode)> {
    Generator::new(
        &exhaustive_complex_float_asech_part_precs_and_rms_gen,
        &random_complex_float_asech_part_precs_and_rms_gen,
        &special_random_complex_float_asech_part_precs_and_rms_gen,
    )
}

// A rounding mode is `Exact` only if the corresponding part of the result of
// `ComplexFloat::asech_round` is exact.
pub fn complex_float_asech_rms_gen() -> Generator<(ComplexFloat, RoundingMode, RoundingMode)> {
    Generator::new(
        &exhaustive_complex_float_asech_rms_gen,
        &random_complex_float_asech_rms_gen,
        &special_random_complex_float_asech_rms_gen,
    )
}

// Both precisions are positive. A rounding mode is `Exact` only if the corresponding part of the
// result of `ComplexBigExponentFloat::asech_prec_round` is exact.
pub fn complex_big_exponent_float_asech_part_precs_and_rms_gen() -> Generator<(
    ComplexBigExponentFloat,
    u64,
    u64,
    RoundingMode,
    RoundingMode,
)> {
    Generator::new(
        &exhaustive_complex_big_exponent_float_asech_part_precs_and_rms_gen,
        &random_complex_big_exponent_float_asech_part_precs_and_rms_gen,
        &special_random_complex_big_exponent_float_asech_part_precs_and_rms_gen,
    )
}

// Both precisions are positive. A rounding mode is `Exact` only if the corresponding part of the
// result of `ComplexBigExponentFloat::asech_gaussian_rational_prec_round` is exact.
pub fn gaussian_rational_asech_part_precs_and_rms_gen()
-> Generator<(GaussianRational, u64, u64, RoundingMode, RoundingMode)> {
    Generator::new(
        &exhaustive_gaussian_rational_asech_part_precs_and_rms_gen,
        &random_gaussian_rational_asech_part_precs_and_rms_gen,
        &special_random_gaussian_rational_asech_part_precs_and_rms_gen,
    )
}

// Both precisions are positive. A rounding mode is `Exact` only if the corresponding part of the
// result of `ComplexFloat::acoth_prec_round` is exact.
pub fn complex_float_acoth_part_precs_and_rms_gen()
-> Generator<(ComplexFloat, u64, u64, RoundingMode, RoundingMode)> {
    Generator::new(
        &exhaustive_complex_float_acoth_part_precs_and_rms_gen,
        &random_complex_float_acoth_part_precs_and_rms_gen,
        &special_random_complex_float_acoth_part_precs_and_rms_gen,
    )
}

// A rounding mode is `Exact` only if the corresponding part of the result of
// `ComplexFloat::acoth_round` is exact.
pub fn complex_float_acoth_rms_gen() -> Generator<(ComplexFloat, RoundingMode, RoundingMode)> {
    Generator::new(
        &exhaustive_complex_float_acoth_rms_gen,
        &random_complex_float_acoth_rms_gen,
        &special_random_complex_float_acoth_rms_gen,
    )
}

// Both precisions are positive. A rounding mode is `Exact` only if the corresponding part of the
// result of `ComplexBigExponentFloat::acoth_prec_round` is exact.
pub fn complex_big_exponent_float_acoth_part_precs_and_rms_gen() -> Generator<(
    ComplexBigExponentFloat,
    u64,
    u64,
    RoundingMode,
    RoundingMode,
)> {
    Generator::new(
        &exhaustive_complex_big_exponent_float_acoth_part_precs_and_rms_gen,
        &random_complex_big_exponent_float_acoth_part_precs_and_rms_gen,
        &special_random_complex_big_exponent_float_acoth_part_precs_and_rms_gen,
    )
}

// Both precisions are positive. A rounding mode is `Exact` only if the corresponding part of the
// result of `ComplexBigExponentFloat::acoth_gaussian_rational_prec_round` is exact.
pub fn gaussian_rational_acoth_part_precs_and_rms_gen()
-> Generator<(GaussianRational, u64, u64, RoundingMode, RoundingMode)> {
    Generator::new(
        &exhaustive_gaussian_rational_acoth_part_precs_and_rms_gen,
        &random_gaussian_rational_acoth_part_precs_and_rms_gen,
        &special_random_gaussian_rational_acoth_part_precs_and_rms_gen,
    )
}

// Both `u64`s are positive.
pub fn big_exponent_float_part_precs_gen() -> Generator<(BigExponentFloat, u64, u64)> {
    Generator::new(
        &exhaustive_big_exponent_float_part_precs_gen,
        &random_big_exponent_float_part_precs_gen,
        &special_random_big_exponent_float_part_precs_gen,
    )
}

// Both precisions are positive. The random `Integer`s are small. A rounding mode is `Exact` only if
// the corresponding part of the result of `ComplexFloat::lambert_w_prec_round` is exact.
pub fn complex_float_lambert_w_part_precs_and_rms_gen()
-> Generator<(ComplexFloat, Integer, u64, u64, RoundingMode, RoundingMode)> {
    Generator::new(
        &exhaustive_complex_float_lambert_w_part_precs_and_rms_gen,
        &random_complex_float_lambert_w_part_precs_and_rms_gen,
        &special_random_complex_float_lambert_w_part_precs_and_rms_gen,
    )
}

// The random `Integer`s are small. A rounding mode is `Exact` only if the corresponding part of the
// result of `ComplexFloat::lambert_w_round` is exact.
pub fn complex_float_lambert_w_rms_gen()
-> Generator<(ComplexFloat, Integer, RoundingMode, RoundingMode)> {
    Generator::new(
        &exhaustive_complex_float_lambert_w_rms_gen,
        &random_complex_float_lambert_w_rms_gen,
        &special_random_complex_float_lambert_w_rms_gen,
    )
}

// Both precisions are positive. The random `Integer`s are small. A rounding mode is `Exact` only if
// the corresponding part of the result of `ComplexBigExponentFloat::lambert_w_prec_round` is exact.
pub fn complex_big_exponent_float_lambert_w_part_precs_and_rms_gen() -> Generator<(
    ComplexBigExponentFloat,
    Integer,
    u64,
    u64,
    RoundingMode,
    RoundingMode,
)> {
    Generator::new(
        &exhaustive_complex_big_exponent_float_lambert_w_part_precs_and_rms_gen,
        &random_complex_big_exponent_float_lambert_w_part_precs_and_rms_gen,
        &special_random_complex_big_exponent_float_lambert_w_part_precs_and_rms_gen,
    )
}

// Both precisions are positive. The random `Integer`s are small. A rounding mode is `Exact` only if
// the corresponding part of the result of
// `ComplexBigExponentFloat::lambert_w_gaussian_rational_prec_round` is exact.
pub fn gaussian_rational_lambert_w_part_precs_and_rms_gen() -> Generator<(
    GaussianRational,
    Integer,
    u64,
    u64,
    RoundingMode,
    RoundingMode,
)> {
    Generator::new(
        &exhaustive_gaussian_rational_lambert_w_part_precs_and_rms_gen,
        &random_gaussian_rational_lambert_w_part_precs_and_rms_gen,
        &special_random_gaussian_rational_lambert_w_part_precs_and_rms_gen,
    )
}

// Both precisions are positive. The random `Integer`s are small. A rounding mode is `Exact` only if
// the corresponding part of the result of `ComplexFloat::tree_t_prec_round` is exact.
pub fn complex_float_tree_t_part_precs_and_rms_gen()
-> Generator<(ComplexFloat, Integer, u64, u64, RoundingMode, RoundingMode)> {
    Generator::new(
        &exhaustive_complex_float_tree_t_part_precs_and_rms_gen,
        &random_complex_float_tree_t_part_precs_and_rms_gen,
        &special_random_complex_float_tree_t_part_precs_and_rms_gen,
    )
}

// The random `Integer`s are small. A rounding mode is `Exact` only if the corresponding part of the
// result of `ComplexFloat::tree_t_round` is exact.
pub fn complex_float_tree_t_rms_gen()
-> Generator<(ComplexFloat, Integer, RoundingMode, RoundingMode)> {
    Generator::new(
        &exhaustive_complex_float_tree_t_rms_gen,
        &random_complex_float_tree_t_rms_gen,
        &special_random_complex_float_tree_t_rms_gen,
    )
}

// Both precisions are positive. The random `Integer`s are small. A rounding mode is `Exact` only if
// the corresponding part of the result of `ComplexBigExponentFloat::tree_t_prec_round` is exact.
pub fn complex_big_exponent_float_tree_t_part_precs_and_rms_gen() -> Generator<(
    ComplexBigExponentFloat,
    Integer,
    u64,
    u64,
    RoundingMode,
    RoundingMode,
)> {
    Generator::new(
        &exhaustive_complex_big_exponent_float_tree_t_part_precs_and_rms_gen,
        &random_complex_big_exponent_float_tree_t_part_precs_and_rms_gen,
        &special_random_complex_big_exponent_float_tree_t_part_precs_and_rms_gen,
    )
}

// Both precisions are positive. The random `Integer`s are small. A rounding mode is `Exact` only if
// the corresponding part of the result of
// `ComplexBigExponentFloat::tree_t_gaussian_rational_prec_round` is exact.
pub fn gaussian_rational_tree_t_part_precs_and_rms_gen() -> Generator<(
    GaussianRational,
    Integer,
    u64,
    u64,
    RoundingMode,
    RoundingMode,
)> {
    Generator::new(
        &exhaustive_gaussian_rational_tree_t_part_precs_and_rms_gen,
        &random_gaussian_rational_tree_t_part_precs_and_rms_gen,
        &special_random_gaussian_rational_tree_t_part_precs_and_rms_gen,
    )
}

// Both precisions are positive. The random `Integer`s are small.
pub fn gaussian_rational_pow_integer_part_precs_gen()
-> Generator<(GaussianRational, Integer, u64, u64)> {
    Generator::new(
        &exhaustive_gaussian_rational_pow_integer_part_precs_gen,
        &random_gaussian_rational_pow_integer_part_precs_gen,
        &special_random_gaussian_rational_pow_integer_part_precs_gen,
    )
}

// Both precisions are positive. A rounding mode is `Exact` only if the corresponding part of the
// result of `ComplexFloat::agm_prec_round` is exact.
pub fn complex_float_agm_part_precs_and_rms_gen() -> Generator<(
    ComplexFloat,
    ComplexFloat,
    u64,
    u64,
    RoundingMode,
    RoundingMode,
)> {
    Generator::new(
        &exhaustive_complex_float_agm_part_precs_and_rms_gen,
        &random_complex_float_agm_part_precs_and_rms_gen,
        &special_random_complex_float_agm_part_precs_and_rms_gen,
    )
}

// A rounding mode is `Exact` only if the corresponding part of the result of
// `ComplexFloat::agm_round` is exact.
pub fn complex_float_agm_rms_gen()
-> Generator<(ComplexFloat, ComplexFloat, RoundingMode, RoundingMode)> {
    Generator::new(
        &exhaustive_complex_float_agm_rms_gen,
        &random_complex_float_agm_rms_gen,
        &special_random_complex_float_agm_rms_gen,
    )
}

// Both precisions are positive. A rounding mode is `Exact` only if the corresponding part of the
// result of `ComplexBigExponentFloat::agm_prec_round` is exact.
pub fn complex_big_exponent_float_agm_part_precs_and_rms_gen() -> Generator<(
    ComplexBigExponentFloat,
    ComplexBigExponentFloat,
    u64,
    u64,
    RoundingMode,
    RoundingMode,
)> {
    Generator::new(
        &exhaustive_complex_big_exponent_float_agm_part_precs_and_rms_gen,
        &random_complex_big_exponent_float_agm_part_precs_and_rms_gen,
        &special_random_complex_big_exponent_float_agm_part_precs_and_rms_gen,
    )
}

// Both precisions are positive. A rounding mode is `Exact` only if the corresponding part of the
// result of `ComplexBigExponentFloat::agm_gaussian_rational_prec_round` is exact.
pub fn gaussian_rational_pair_agm_part_precs_and_rms_gen() -> Generator<(
    GaussianRational,
    GaussianRational,
    u64,
    u64,
    RoundingMode,
    RoundingMode,
)> {
    Generator::new(
        &exhaustive_gaussian_rational_pair_agm_part_precs_and_rms_gen,
        &random_gaussian_rational_pair_agm_part_precs_and_rms_gen,
        &special_random_gaussian_rational_pair_agm_part_precs_and_rms_gen,
    )
}

// Both precisions are positive. A rounding mode is `Exact` only if the corresponding part of the
// result of `ComplexFloat::wright_omega_prec_round` is exact.
pub fn complex_float_wright_omega_part_precs_and_rms_gen()
-> Generator<(ComplexFloat, u64, u64, RoundingMode, RoundingMode)> {
    Generator::new(
        &exhaustive_complex_float_wright_omega_part_precs_and_rms_gen,
        &random_complex_float_wright_omega_part_precs_and_rms_gen,
        &special_random_complex_float_wright_omega_part_precs_and_rms_gen,
    )
}

// A rounding mode is `Exact` only if the corresponding part of the result of
// `ComplexFloat::wright_omega_round` is exact.
pub fn complex_float_wright_omega_rms_gen() -> Generator<(ComplexFloat, RoundingMode, RoundingMode)>
{
    Generator::new(
        &exhaustive_complex_float_wright_omega_rms_gen,
        &random_complex_float_wright_omega_rms_gen,
        &special_random_complex_float_wright_omega_rms_gen,
    )
}

// Both precisions are positive, and the exponents of the parts of the result are small enough for
// them to be computed. A rounding mode is `Exact` only if the corresponding part of the result of
// `ComplexBigExponentFloat::wright_omega_prec_round` is exact.
pub fn complex_big_exponent_float_wright_omega_part_precs_and_rms_gen() -> Generator<(
    ComplexBigExponentFloat,
    u64,
    u64,
    RoundingMode,
    RoundingMode,
)> {
    Generator::new(
        &exhaustive_complex_big_exponent_float_wright_omega_part_precs_and_rms_gen,
        &random_complex_big_exponent_float_wright_omega_part_precs_and_rms_gen,
        &special_random_complex_big_exponent_float_wright_omega_part_precs_and_rms_gen,
    )
}

// Both `u64`s are positive, and the exponents of the parts of the Wright omega function are small
// enough for them to be computed.
pub fn complex_big_exponent_float_part_precs_gen_var_3()
-> Generator<(ComplexBigExponentFloat, u64, u64)> {
    Generator::new(
        &exhaustive_complex_big_exponent_float_part_precs_gen_var_3,
        &random_complex_big_exponent_float_part_precs_gen_var_3,
        &special_random_complex_big_exponent_float_part_precs_gen_var_3,
    )
}

// Both precisions are positive. A rounding mode is `Exact` only if the corresponding part of the
// result of `ComplexBigExponentFloat::wright_omega_gaussian_rational_prec_round` is exact.
pub fn gaussian_rational_wright_omega_part_precs_and_rms_gen()
-> Generator<(GaussianRational, u64, u64, RoundingMode, RoundingMode)> {
    Generator::new(
        &exhaustive_gaussian_rational_wright_omega_part_precs_and_rms_gen,
        &random_gaussian_rational_wright_omega_part_precs_and_rms_gen,
        &special_random_gaussian_rational_wright_omega_part_precs_and_rms_gen,
    )
}

// Both precisions are positive. A rounding mode is `Exact` only if the corresponding part of the
// result of `ComplexFloat::gudermannian_prec_round` is exact.
pub fn complex_float_gudermannian_part_precs_and_rms_gen()
-> Generator<(ComplexFloat, u64, u64, RoundingMode, RoundingMode)> {
    Generator::new(
        &exhaustive_complex_float_gudermannian_part_precs_and_rms_gen,
        &random_complex_float_gudermannian_part_precs_and_rms_gen,
        &special_random_complex_float_gudermannian_part_precs_and_rms_gen,
    )
}

// A rounding mode is `Exact` only if the corresponding part of the result of
// `ComplexFloat::gudermannian_round` is exact.
pub fn complex_float_gudermannian_rms_gen() -> Generator<(ComplexFloat, RoundingMode, RoundingMode)>
{
    Generator::new(
        &exhaustive_complex_float_gudermannian_rms_gen,
        &random_complex_float_gudermannian_rms_gen,
        &special_random_complex_float_gudermannian_rms_gen,
    )
}

// Both precisions are positive, and the parts of the input are small enough for their exponentials,
// sines, and cosines to be computed. A rounding mode is `Exact` only if the corresponding part of
// the result of `ComplexBigExponentFloat::gudermannian_prec_round` is exact.
pub fn complex_big_exponent_float_gudermannian_part_precs_and_rms_gen() -> Generator<(
    ComplexBigExponentFloat,
    u64,
    u64,
    RoundingMode,
    RoundingMode,
)> {
    Generator::new(
        &exhaustive_complex_big_exponent_float_gudermannian_part_precs_and_rms_gen,
        &random_complex_big_exponent_float_gudermannian_part_precs_and_rms_gen,
        &special_random_complex_big_exponent_float_gudermannian_part_precs_and_rms_gen,
    )
}

// Both precisions are positive. A rounding mode is `Exact` only if the corresponding part of the
// result of `ComplexBigExponentFloat::gudermannian_gaussian_rational_prec_round` is exact.
pub fn gaussian_rational_gudermannian_part_precs_and_rms_gen()
-> Generator<(GaussianRational, u64, u64, RoundingMode, RoundingMode)> {
    Generator::new(
        &exhaustive_gaussian_rational_gudermannian_part_precs_and_rms_gen,
        &random_gaussian_rational_gudermannian_part_precs_and_rms_gen,
        &special_random_gaussian_rational_gudermannian_part_precs_and_rms_gen,
    )
}

// Both precisions are positive. A rounding mode is `Exact` only if the corresponding part of the
// result of `ComplexFloat::inverse_gudermannian_prec_round` is exact.
pub fn complex_float_inverse_gudermannian_part_precs_and_rms_gen()
-> Generator<(ComplexFloat, u64, u64, RoundingMode, RoundingMode)> {
    Generator::new(
        &exhaustive_complex_float_inverse_gudermannian_part_precs_and_rms_gen,
        &random_complex_float_inverse_gudermannian_part_precs_and_rms_gen,
        &special_random_complex_float_inverse_gudermannian_part_precs_and_rms_gen,
    )
}

// A rounding mode is `Exact` only if the corresponding part of the result of
// `ComplexFloat::inverse_gudermannian_round` is exact.
pub fn complex_float_inverse_gudermannian_rms_gen()
-> Generator<(ComplexFloat, RoundingMode, RoundingMode)> {
    Generator::new(
        &exhaustive_complex_float_inverse_gudermannian_rms_gen,
        &random_complex_float_inverse_gudermannian_rms_gen,
        &special_random_complex_float_inverse_gudermannian_rms_gen,
    )
}

// Both precisions are positive, and the parts of the input are small enough for their exponentials,
// sines, and cosines to be computed. A rounding mode is `Exact` only if the corresponding part of
// the result of `ComplexBigExponentFloat::inverse_gudermannian_prec_round` is exact.
pub fn complex_big_exponent_float_inverse_gudermannian_part_precs_and_rms_gen() -> Generator<(
    ComplexBigExponentFloat,
    u64,
    u64,
    RoundingMode,
    RoundingMode,
)> {
    Generator::new(
        &exhaustive_complex_big_exponent_float_inverse_gudermannian_part_precs_and_rms_gen,
        &random_complex_big_exponent_float_inverse_gudermannian_part_precs_and_rms_gen,
        &special_random_complex_big_exponent_float_inverse_gudermannian_part_precs_and_rms_gen,
    )
}

// Both precisions are positive. A rounding mode is `Exact` only if the corresponding part of the
// result of `ComplexBigExponentFloat::inverse_gudermannian_gaussian_rational_prec_round` is exact.
pub fn gaussian_rational_inverse_gudermannian_part_precs_and_rms_gen()
-> Generator<(GaussianRational, u64, u64, RoundingMode, RoundingMode)> {
    Generator::new(
        &exhaustive_gaussian_rational_inverse_gudermannian_part_precs_and_rms_gen,
        &random_gaussian_rational_inverse_gudermannian_part_precs_and_rms_gen,
        &special_random_gaussian_rational_inverse_gudermannian_part_precs_and_rms_gen,
    )
}

//
pub fn complex_float_float_base_pair_gen() -> Generator<(ComplexFloat, Float)> {
    Generator::new(
        &exhaustive_complex_float_float_base_pair_gen,
        &random_complex_float_float_base_pair_gen,
        &special_random_complex_float_float_base_pair_gen,
    )
}

// Both `u64`s are positive.
pub fn complex_float_float_base_part_precs_gen() -> Generator<(ComplexFloat, Float, u64, u64)> {
    Generator::new(
        &exhaustive_complex_float_float_base_part_precs_gen,
        &random_complex_float_float_base_part_precs_gen,
        &special_random_complex_float_float_base_part_precs_gen,
    )
}

// Both precisions are positive. A rounding mode is `Exact` only if the corresponding part of the
// result of `ComplexFloat::log_base_float_base_prec_round` is exact.
pub fn complex_float_log_base_float_base_part_precs_and_rms_gen()
-> Generator<(ComplexFloat, Float, u64, u64, RoundingMode, RoundingMode)> {
    Generator::new(
        &exhaustive_complex_float_log_base_float_base_part_precs_and_rms_gen,
        &random_complex_float_log_base_float_base_part_precs_and_rms_gen,
        &special_random_complex_float_log_base_float_base_part_precs_and_rms_gen,
    )
}

// A rounding mode is `Exact` only if the corresponding part of the result of
// `ComplexFloat::log_base_float_base_round` is exact.
pub fn complex_float_log_base_float_base_rms_gen()
-> Generator<(ComplexFloat, Float, RoundingMode, RoundingMode)> {
    Generator::new(
        &exhaustive_complex_float_log_base_float_base_rms_gen,
        &random_complex_float_log_base_float_base_rms_gen,
        &special_random_complex_float_log_base_float_base_rms_gen,
    )
}

// Both precisions are positive. A rounding mode is `Exact` only if the corresponding part of the
// result of `ComplexFloat::log_base_float_base_1_plus_x_prec_round` is exact.
pub fn complex_float_log_base_float_base_1_plus_x_part_precs_and_rms_gen()
-> Generator<(ComplexFloat, Float, u64, u64, RoundingMode, RoundingMode)> {
    Generator::new(
        &exhaustive_complex_float_log_base_float_base_1_plus_x_part_precs_and_rms_gen,
        &random_complex_float_log_base_float_base_1_plus_x_part_precs_and_rms_gen,
        &special_random_complex_float_log_base_float_base_1_plus_x_part_precs_and_rms_gen,
    )
}

// A rounding mode is `Exact` only if the corresponding part of the result of
// `ComplexFloat::log_base_float_base_1_plus_x_round` is exact.
pub fn complex_float_log_base_float_base_1_plus_x_rms_gen()
-> Generator<(ComplexFloat, Float, RoundingMode, RoundingMode)> {
    Generator::new(
        &exhaustive_complex_float_log_base_float_base_1_plus_x_rms_gen,
        &random_complex_float_log_base_float_base_1_plus_x_rms_gen,
        &special_random_complex_float_log_base_float_base_1_plus_x_rms_gen,
    )
}

// The `Rational` is greater than 1.
pub fn complex_float_rational_base_pair_gen() -> Generator<(ComplexFloat, Rational)> {
    Generator::new(
        &exhaustive_complex_float_rational_base_pair_gen,
        &random_complex_float_rational_base_pair_gen,
        &special_random_complex_float_rational_base_pair_gen,
    )
}

// Both `u64`s are positive, and the `Rational` is greater than 1.
pub fn complex_float_rational_base_part_precs_gen() -> Generator<(ComplexFloat, Rational, u64, u64)>
{
    Generator::new(
        &exhaustive_complex_float_rational_base_part_precs_gen,
        &random_complex_float_rational_base_part_precs_gen,
        &special_random_complex_float_rational_base_part_precs_gen,
    )
}

// Both precisions are positive, and the `Rational` is greater than 1. A rounding mode is `Exact`
// only if the corresponding part of the result of `ComplexFloat::log_base_rational_base_prec_round`
// is exact.
pub fn complex_float_log_base_rational_base_part_precs_and_rms_gen()
-> Generator<(ComplexFloat, Rational, u64, u64, RoundingMode, RoundingMode)> {
    Generator::new(
        &exhaustive_complex_float_log_base_rational_base_part_precs_and_rms_gen,
        &random_complex_float_log_base_rational_base_part_precs_and_rms_gen,
        &special_random_complex_float_log_base_rational_base_part_precs_and_rms_gen,
    )
}

// The `Rational` is greater than 1. A rounding mode is `Exact` only if the corresponding part of
// the result of `ComplexFloat::log_base_rational_base_round` is exact.
pub fn complex_float_log_base_rational_base_rms_gen()
-> Generator<(ComplexFloat, Rational, RoundingMode, RoundingMode)> {
    Generator::new(
        &exhaustive_complex_float_log_base_rational_base_rms_gen,
        &random_complex_float_log_base_rational_base_rms_gen,
        &special_random_complex_float_log_base_rational_base_rms_gen,
    )
}

// Both precisions are positive, and the `Rational` is greater than 1. A rounding mode is `Exact`
// only if the corresponding part of the result of
// `ComplexFloat::log_base_rational_base_1_plus_x_prec_round` is exact.
pub fn complex_float_log_base_rational_base_1_plus_x_part_precs_and_rms_gen()
-> Generator<(ComplexFloat, Rational, u64, u64, RoundingMode, RoundingMode)> {
    Generator::new(
        &exhaustive_complex_float_log_base_rational_base_1_plus_x_part_precs_and_rms_gen,
        &random_complex_float_log_base_rational_base_1_plus_x_part_precs_and_rms_gen,
        &special_random_complex_float_log_base_rational_base_1_plus_x_part_precs_and_rms_gen,
    )
}

// The `Rational` is greater than 1. A rounding mode is `Exact` only if the corresponding part of
// the result of `ComplexFloat::log_base_rational_base_1_plus_x_round` is exact.
pub fn complex_float_log_base_rational_base_1_plus_x_rms_gen()
-> Generator<(ComplexFloat, Rational, RoundingMode, RoundingMode)> {
    Generator::new(
        &exhaustive_complex_float_log_base_rational_base_1_plus_x_rms_gen,
        &random_complex_float_log_base_rational_base_1_plus_x_rms_gen,
        &special_random_complex_float_log_base_rational_base_1_plus_x_rms_gen,
    )
}

// Both `u64`s are positive.
pub fn complex_big_exponent_float_big_exponent_float_base_part_precs_gen()
-> Generator<(ComplexBigExponentFloat, BigExponentFloat, u64, u64)> {
    Generator::new(
        &exhaustive_complex_big_exponent_float_big_exponent_float_base_part_precs_gen,
        &random_complex_big_exponent_float_big_exponent_float_base_part_precs_gen,
        &special_random_complex_big_exponent_float_big_exponent_float_base_part_precs_gen,
    )
}

// Both precisions are positive. A rounding mode is `Exact` only if the corresponding part of the
// result of `ComplexBigExponentFloat::log_base_big_exponent_float_base_prec_round` is exact.
pub fn complex_big_exponent_float_log_base_big_exponent_float_base_part_precs_and_rms_gen()
-> Generator<(
    ComplexBigExponentFloat,
    BigExponentFloat,
    u64,
    u64,
    RoundingMode,
    RoundingMode,
)> {
    Generator::new(
        &exhaustive_complex_big_exponent_float_log_base_big_exponent_float_base_part_precs_and_rms_gen,
        &random_complex_big_exponent_float_log_base_big_exponent_float_base_part_precs_and_rms_gen,
        &special_random_complex_big_exponent_float_log_base_big_exponent_float_base_part_precs_and_rms_gen,
    )
}

// Both precisions are positive. A rounding mode is `Exact` only if the corresponding part of the
// result of `ComplexBigExponentFloat::log_base_big_exponent_float_base_1_plus_x_prec_round` is
// exact.
pub fn complex_big_exponent_float_log_base_big_exponent_float_base_1_plus_x_part_precs_and_rms_gen()
-> Generator<(
    ComplexBigExponentFloat,
    BigExponentFloat,
    u64,
    u64,
    RoundingMode,
    RoundingMode,
)> {
    Generator::new(
        &exhaustive_complex_big_exponent_float_log_base_big_exponent_float_base_1_plus_x_part_precs_and_rms_gen,
        &random_complex_big_exponent_float_log_base_big_exponent_float_base_1_plus_x_part_precs_and_rms_gen,
        &special_random_complex_big_exponent_float_log_base_big_exponent_float_base_1_plus_x_part_precs_and_rms_gen,
    )
}

// Both `u64`s are positive, and the `Rational` is greater than 1.
pub fn complex_big_exponent_float_rational_base_part_precs_gen()
-> Generator<(ComplexBigExponentFloat, Rational, u64, u64)> {
    Generator::new(
        &exhaustive_complex_big_exponent_float_rational_base_part_precs_gen,
        &random_complex_big_exponent_float_rational_base_part_precs_gen,
        &special_random_complex_big_exponent_float_rational_base_part_precs_gen,
    )
}

// Both precisions are positive, and the `Rational` is greater than 1. A rounding mode is `Exact`
// only if the corresponding part of the result of
// `ComplexBigExponentFloat::log_base_rational_base_prec_round` is exact.
pub fn complex_big_exponent_float_log_base_rational_base_part_precs_and_rms_gen() -> Generator<(
    ComplexBigExponentFloat,
    Rational,
    u64,
    u64,
    RoundingMode,
    RoundingMode,
)> {
    Generator::new(
        &exhaustive_complex_big_exponent_float_log_base_rational_base_part_precs_and_rms_gen,
        &random_complex_big_exponent_float_log_base_rational_base_part_precs_and_rms_gen,
        &special_random_complex_big_exponent_float_log_base_rational_base_part_precs_and_rms_gen,
    )
}

// Both precisions are positive, and the `Rational` is greater than 1. A rounding mode is `Exact`
// only if the corresponding part of the result of
// `ComplexBigExponentFloat::log_base_rational_base_1_plus_x_prec_round` is exact.
pub fn complex_big_exponent_float_log_base_rational_base_1_plus_x_part_precs_and_rms_gen()
-> Generator<(
    ComplexBigExponentFloat,
    Rational,
    u64,
    u64,
    RoundingMode,
    RoundingMode,
)> {
    Generator::new(
        &exhaustive_complex_big_exponent_float_log_base_rational_base_1_plus_x_part_precs_and_rms_gen,
        &random_complex_big_exponent_float_log_base_rational_base_1_plus_x_part_precs_and_rms_gen,
        &special_random_complex_big_exponent_float_log_base_rational_base_1_plus_x_part_precs_and_rms_gen,
    )
}

// Both `u64`s are positive.
pub fn gaussian_rational_float_base_part_precs_gen()
-> Generator<(GaussianRational, Float, u64, u64)> {
    Generator::new(
        &exhaustive_gaussian_rational_float_base_part_precs_gen,
        &random_gaussian_rational_float_base_part_precs_gen,
        &special_random_gaussian_rational_float_base_part_precs_gen,
    )
}

// Both precisions are positive. A rounding mode is `Exact` only if the corresponding part of the
// result of `ComplexFloat::log_base_gaussian_rational_float_base_prec_round` is exact.
pub fn gaussian_rational_log_base_float_base_part_precs_and_rms_gen() -> Generator<(
    GaussianRational,
    Float,
    u64,
    u64,
    RoundingMode,
    RoundingMode,
)> {
    Generator::new(
        &exhaustive_gaussian_rational_log_base_float_base_part_precs_and_rms_gen,
        &random_gaussian_rational_log_base_float_base_part_precs_and_rms_gen,
        &special_random_gaussian_rational_log_base_float_base_part_precs_and_rms_gen,
    )
}

// Both precisions are positive. A rounding mode is `Exact` only if the corresponding part of the
// result of `ComplexFloat::log_base_float_base_1_plus_x_gaussian_rational_prec_round` is exact.
pub fn gaussian_rational_log_base_float_base_1_plus_x_part_precs_and_rms_gen() -> Generator<(
    GaussianRational,
    Float,
    u64,
    u64,
    RoundingMode,
    RoundingMode,
)> {
    Generator::new(
        &exhaustive_gaussian_rational_log_base_float_base_1_plus_x_part_precs_and_rms_gen,
        &random_gaussian_rational_log_base_float_base_1_plus_x_part_precs_and_rms_gen,
        &special_random_gaussian_rational_log_base_float_base_1_plus_x_part_precs_and_rms_gen,
    )
}

// Both `u64`s are positive.
pub fn gaussian_rational_big_exponent_float_base_part_precs_gen()
-> Generator<(GaussianRational, BigExponentFloat, u64, u64)> {
    Generator::new(
        &exhaustive_gaussian_rational_big_exponent_float_base_part_precs_gen,
        &random_gaussian_rational_big_exponent_float_base_part_precs_gen,
        &special_random_gaussian_rational_big_exponent_float_base_part_precs_gen,
    )
}

// Both precisions are positive. A rounding mode is `Exact` only if the corresponding part of the
// result of
// `ComplexBigExponentFloat::log_base_gaussian_rational_big_exponent_float_base_prec_round` is
// exact.
pub fn gaussian_rational_log_base_big_exponent_float_base_part_precs_and_rms_gen() -> Generator<(
    GaussianRational,
    BigExponentFloat,
    u64,
    u64,
    RoundingMode,
    RoundingMode,
)> {
    Generator::new(
        &exhaustive_gaussian_rational_log_base_big_exponent_float_base_part_precs_and_rms_gen,
        &random_gaussian_rational_log_base_big_exponent_float_base_part_precs_and_rms_gen,
        &special_random_gaussian_rational_log_base_big_exponent_float_base_part_precs_and_rms_gen,
    )
}

// Both precisions are positive. A rounding mode is `Exact` only if the corresponding part of the
// result of
// `ComplexBigExponentFloat::log_base_big_exponent_float_base_1_plus_x_gaussian_rational_prec_round`
// is exact.
pub fn gaussian_rational_log_base_big_exponent_float_base_1_plus_x_part_precs_and_rms_gen()
-> Generator<(
    GaussianRational,
    BigExponentFloat,
    u64,
    u64,
    RoundingMode,
    RoundingMode,
)> {
    Generator::new(
        &exhaustive_gaussian_rational_log_base_big_exponent_float_base_1_plus_x_part_precs_and_rms_gen,
        &random_gaussian_rational_log_base_big_exponent_float_base_1_plus_x_part_precs_and_rms_gen,
        &special_random_gaussian_rational_log_base_big_exponent_float_base_1_plus_x_part_precs_and_rms_gen,
    )
}

// Both `u64`s are positive, and the `Rational` is greater than 1.
pub fn gaussian_rational_rational_base_part_precs_gen()
-> Generator<(GaussianRational, Rational, u64, u64)> {
    Generator::new(
        &exhaustive_gaussian_rational_rational_base_part_precs_gen,
        &random_gaussian_rational_rational_base_part_precs_gen,
        &special_random_gaussian_rational_rational_base_part_precs_gen,
    )
}

// Both precisions are positive, and the `Rational` is greater than 1. A rounding mode is `Exact`
// only if the corresponding part of the result of
// `ComplexBigExponentFloat::log_base_gaussian_rational_rational_base_prec_round` is exact.
pub fn gaussian_rational_log_base_rational_base_part_precs_and_rms_gen() -> Generator<(
    GaussianRational,
    Rational,
    u64,
    u64,
    RoundingMode,
    RoundingMode,
)> {
    Generator::new(
        &exhaustive_gaussian_rational_log_base_rational_base_part_precs_and_rms_gen,
        &random_gaussian_rational_log_base_rational_base_part_precs_and_rms_gen,
        &special_random_gaussian_rational_log_base_rational_base_part_precs_and_rms_gen,
    )
}

// Both precisions are positive, and the `Rational` is greater than 1. A rounding mode is `Exact`
// only if the corresponding part of the result of
// `ComplexBigExponentFloat::log_base_rational_base_1_plus_x_gaussian_rational_prec_round` is exact.
pub fn gaussian_rational_log_base_rational_base_1_plus_x_part_precs_and_rms_gen() -> Generator<(
    GaussianRational,
    Rational,
    u64,
    u64,
    RoundingMode,
    RoundingMode,
)> {
    Generator::new(
        &exhaustive_gaussian_rational_log_base_rational_base_1_plus_x_part_precs_and_rms_gen,
        &random_gaussian_rational_log_base_rational_base_1_plus_x_part_precs_and_rms_gen,
        &special_random_gaussian_rational_log_base_rational_base_1_plus_x_part_precs_and_rms_gen,
    )
}

// The last two `u64`s are positive.
pub fn complex_float_unsigned_base_part_precs_gen() -> Generator<(ComplexFloat, u64, u64, u64)> {
    Generator::new(
        &exhaustive_complex_float_unsigned_base_part_precs_gen,
        &random_complex_float_unsigned_base_part_precs_gen,
        &special_random_complex_float_unsigned_base_part_precs_gen,
    )
}

// Both precisions are positive. A rounding mode is `Exact` only if the corresponding part of the
// result of `ComplexFloat::unsigned_pow_prec_round` is exact.
pub fn complex_float_unsigned_pow_part_precs_and_rms_gen()
-> Generator<(ComplexFloat, u64, u64, u64, RoundingMode, RoundingMode)> {
    Generator::new(
        &exhaustive_complex_float_unsigned_pow_part_precs_and_rms_gen,
        &random_complex_float_unsigned_pow_part_precs_and_rms_gen,
        &special_random_complex_float_unsigned_pow_part_precs_and_rms_gen,
    )
}

// Both precisions are positive. A rounding mode is `Exact` only if the corresponding part of the
// result of `ComplexFloat::unsigned_pow_x_minus_1_prec_round` is exact.
pub fn complex_float_unsigned_pow_x_minus_1_part_precs_and_rms_gen()
-> Generator<(ComplexFloat, u64, u64, u64, RoundingMode, RoundingMode)> {
    Generator::new(
        &exhaustive_complex_float_unsigned_pow_x_minus_1_part_precs_and_rms_gen,
        &random_complex_float_unsigned_pow_x_minus_1_part_precs_and_rms_gen,
        &special_random_complex_float_unsigned_pow_x_minus_1_part_precs_and_rms_gen,
    )
}

// The last two `u64`s are positive, and the parts of the exponent are small enough for the power to
// be computed.
pub fn complex_big_exponent_float_unsigned_base_part_precs_gen()
-> Generator<(ComplexBigExponentFloat, u64, u64, u64)> {
    Generator::new(
        &exhaustive_complex_big_exponent_float_unsigned_base_part_precs_gen,
        &random_complex_big_exponent_float_unsigned_base_part_precs_gen,
        &special_random_complex_big_exponent_float_unsigned_base_part_precs_gen,
    )
}

// Both precisions are positive, and the parts of the exponent are small enough for the power to be
// computed. A rounding mode is `Exact` only if the corresponding part of the result of
// `ComplexBigExponentFloat::unsigned_pow_prec_round` is exact.
pub fn complex_big_exponent_float_unsigned_pow_part_precs_and_rms_gen() -> Generator<(
    ComplexBigExponentFloat,
    u64,
    u64,
    u64,
    RoundingMode,
    RoundingMode,
)> {
    Generator::new(
        &exhaustive_complex_big_exponent_float_unsigned_pow_part_precs_and_rms_gen,
        &random_complex_big_exponent_float_unsigned_pow_part_precs_and_rms_gen,
        &special_random_complex_big_exponent_float_unsigned_pow_part_precs_and_rms_gen,
    )
}

// Both precisions are positive, and the parts of the exponent are small enough for the power to be
// computed. A rounding mode is `Exact` only if the corresponding part of the result of
// `ComplexBigExponentFloat::unsigned_pow_x_minus_1_prec_round` is exact.
pub fn complex_big_exponent_float_unsigned_pow_x_minus_1_part_precs_and_rms_gen() -> Generator<(
    ComplexBigExponentFloat,
    u64,
    u64,
    u64,
    RoundingMode,
    RoundingMode,
)> {
    Generator::new(
        &exhaustive_complex_big_exponent_float_unsigned_pow_x_minus_1_part_precs_and_rms_gen,
        &random_complex_big_exponent_float_unsigned_pow_x_minus_1_part_precs_and_rms_gen,
        &special_random_complex_big_exponent_float_unsigned_pow_x_minus_1_part_precs_and_rms_gen,
    )
}

// The last two `u64`s are positive.
pub fn gaussian_rational_unsigned_base_part_precs_gen()
-> Generator<(GaussianRational, u64, u64, u64)> {
    Generator::new(
        &exhaustive_gaussian_rational_unsigned_base_part_precs_gen,
        &random_gaussian_rational_unsigned_base_part_precs_gen,
        &special_random_gaussian_rational_unsigned_base_part_precs_gen,
    )
}

// Both precisions are positive. A rounding mode is `Exact` only if the corresponding part of the
// result of `ComplexFloat::unsigned_pow_gaussian_rational_prec_round` is exact.
pub fn gaussian_rational_unsigned_pow_part_precs_and_rms_gen()
-> Generator<(GaussianRational, u64, u64, u64, RoundingMode, RoundingMode)> {
    Generator::new(
        &exhaustive_gaussian_rational_unsigned_pow_part_precs_and_rms_gen,
        &random_gaussian_rational_unsigned_pow_part_precs_and_rms_gen,
        &special_random_gaussian_rational_unsigned_pow_part_precs_and_rms_gen,
    )
}

// Both precisions are positive. A rounding mode is `Exact` only if the corresponding part of the
// result of `ComplexFloat::unsigned_pow_x_minus_1_gaussian_rational_prec_round` is exact.
pub fn gaussian_rational_unsigned_pow_x_minus_1_part_precs_and_rms_gen()
-> Generator<(GaussianRational, u64, u64, u64, RoundingMode, RoundingMode)> {
    Generator::new(
        &exhaustive_gaussian_rational_unsigned_pow_x_minus_1_part_precs_and_rms_gen,
        &random_gaussian_rational_unsigned_pow_x_minus_1_part_precs_and_rms_gen,
        &special_random_gaussian_rational_unsigned_pow_x_minus_1_part_precs_and_rms_gen,
    )
}

// Both precisions are positive. A rounding mode is `Exact` only if the corresponding part of the
// result of `ComplexFloat::gamma_prec_round` is exact.
pub fn complex_float_gamma_part_precs_and_rms_gen()
-> Generator<(ComplexFloat, u64, u64, RoundingMode, RoundingMode)> {
    Generator::new(
        &exhaustive_complex_float_gamma_part_precs_and_rms_gen,
        &random_complex_float_gamma_part_precs_and_rms_gen,
        &special_random_complex_float_gamma_part_precs_and_rms_gen,
    )
}

// A rounding mode is `Exact` only if the corresponding part of the result of
// `ComplexFloat::gamma_round` is exact.
pub fn complex_float_gamma_rms_gen() -> Generator<(ComplexFloat, RoundingMode, RoundingMode)> {
    Generator::new(
        &exhaustive_complex_float_gamma_rms_gen,
        &random_complex_float_gamma_rms_gen,
        &special_random_complex_float_gamma_rms_gen,
    )
}

// Both precisions are positive. The exponents are small. A rounding mode is `Exact` only if the
// corresponding part of the result of `ComplexBigExponentFloat::gamma_prec_round` is exact.
pub fn complex_big_exponent_float_gamma_part_precs_and_rms_gen() -> Generator<(
    ComplexBigExponentFloat,
    u64,
    u64,
    RoundingMode,
    RoundingMode,
)> {
    Generator::new(
        &exhaustive_complex_big_exponent_float_gamma_part_precs_and_rms_gen,
        &random_complex_big_exponent_float_gamma_part_precs_and_rms_gen,
        &special_random_complex_big_exponent_float_gamma_part_precs_and_rms_gen,
    )
}

// Both precisions are positive. A rounding mode is `Exact` only if the corresponding part of the
// result of `ComplexBigExponentFloat::gamma_gaussian_rational_prec_round` is exact.
pub fn gaussian_rational_gamma_part_precs_and_rms_gen()
-> Generator<(GaussianRational, u64, u64, RoundingMode, RoundingMode)> {
    Generator::new(
        &exhaustive_gaussian_rational_gamma_part_precs_and_rms_gen,
        &random_gaussian_rational_gamma_part_precs_and_rms_gen,
        &special_random_gaussian_rational_gamma_part_precs_and_rms_gen,
    )
}

// Both precisions are positive. A rounding mode is `Exact` only if the corresponding part of the
// result of `ComplexFloat::digamma_prec_round` is exact.
pub fn complex_float_digamma_part_precs_and_rms_gen()
-> Generator<(ComplexFloat, u64, u64, RoundingMode, RoundingMode)> {
    Generator::new(
        &exhaustive_complex_float_digamma_part_precs_and_rms_gen,
        &random_complex_float_digamma_part_precs_and_rms_gen,
        &special_random_complex_float_digamma_part_precs_and_rms_gen,
    )
}

// A rounding mode is `Exact` only if the corresponding part of the result of
// `ComplexFloat::digamma_round` is exact.
pub fn complex_float_digamma_rms_gen() -> Generator<(ComplexFloat, RoundingMode, RoundingMode)> {
    Generator::new(
        &exhaustive_complex_float_digamma_rms_gen,
        &random_complex_float_digamma_rms_gen,
        &special_random_complex_float_digamma_rms_gen,
    )
}

// Both precisions are positive. The exponents are small. A rounding mode is `Exact` only if the
// corresponding part of the result of `ComplexBigExponentFloat::digamma_prec_round` is exact.
pub fn complex_big_exponent_float_digamma_part_precs_and_rms_gen() -> Generator<(
    ComplexBigExponentFloat,
    u64,
    u64,
    RoundingMode,
    RoundingMode,
)> {
    Generator::new(
        &exhaustive_complex_big_exponent_float_digamma_part_precs_and_rms_gen,
        &random_complex_big_exponent_float_digamma_part_precs_and_rms_gen,
        &special_random_complex_big_exponent_float_digamma_part_precs_and_rms_gen,
    )
}

// Both precisions are positive. The exponents may be very large. A rounding mode is `Exact` only if
// the corresponding part of the result of `ComplexBigExponentFloat::digamma_prec_round` is exact.
pub fn complex_big_exponent_float_digamma_part_precs_and_rms_gen_var_1() -> Generator<(
    ComplexBigExponentFloat,
    u64,
    u64,
    RoundingMode,
    RoundingMode,
)> {
    Generator::new(
        &exhaustive_complex_big_exponent_float_digamma_part_precs_and_rms_gen_var_1,
        &random_complex_big_exponent_float_digamma_part_precs_and_rms_gen_var_1,
        &special_random_complex_big_exponent_float_digamma_part_precs_and_rms_gen_var_1,
    )
}

// Both precisions are positive. A rounding mode is `Exact` only if the corresponding part of the
// result of `ComplexBigExponentFloat::digamma_gaussian_rational_prec_round` is exact.
pub fn gaussian_rational_digamma_part_precs_and_rms_gen()
-> Generator<(GaussianRational, u64, u64, RoundingMode, RoundingMode)> {
    Generator::new(
        &exhaustive_gaussian_rational_digamma_part_precs_and_rms_gen,
        &random_gaussian_rational_digamma_part_precs_and_rms_gen,
        &special_random_gaussian_rational_digamma_part_precs_and_rms_gen,
    )
}

// Both precisions are positive. A rounding mode is `Exact` only if the corresponding part of the
// result of `ComplexFloat::ln_gamma_prec_round` is exact.
pub fn complex_float_ln_gamma_part_precs_and_rms_gen()
-> Generator<(ComplexFloat, u64, u64, RoundingMode, RoundingMode)> {
    Generator::new(
        &exhaustive_complex_float_ln_gamma_part_precs_and_rms_gen,
        &random_complex_float_ln_gamma_part_precs_and_rms_gen,
        &special_random_complex_float_ln_gamma_part_precs_and_rms_gen,
    )
}

// A rounding mode is `Exact` only if the corresponding part of the result of
// `ComplexFloat::ln_gamma_round` is exact.
pub fn complex_float_ln_gamma_rms_gen() -> Generator<(ComplexFloat, RoundingMode, RoundingMode)> {
    Generator::new(
        &exhaustive_complex_float_ln_gamma_rms_gen,
        &random_complex_float_ln_gamma_rms_gen,
        &special_random_complex_float_ln_gamma_rms_gen,
    )
}

// Both precisions are positive. The exponents are small. A rounding mode is `Exact` only if the
// corresponding part of the result of `ComplexBigExponentFloat::ln_gamma_prec_round` is exact.
pub fn complex_big_exponent_float_ln_gamma_part_precs_and_rms_gen() -> Generator<(
    ComplexBigExponentFloat,
    u64,
    u64,
    RoundingMode,
    RoundingMode,
)> {
    Generator::new(
        &exhaustive_complex_big_exponent_float_ln_gamma_part_precs_and_rms_gen,
        &random_complex_big_exponent_float_ln_gamma_part_precs_and_rms_gen,
        &special_random_complex_big_exponent_float_ln_gamma_part_precs_and_rms_gen,
    )
}

// Both precisions are positive. The exponents may be very large. A rounding mode is `Exact` only if
// the corresponding part of the result of `ComplexBigExponentFloat::ln_gamma_prec_round` is exact.
pub fn complex_big_exponent_float_ln_gamma_part_precs_and_rms_gen_var_1() -> Generator<(
    ComplexBigExponentFloat,
    u64,
    u64,
    RoundingMode,
    RoundingMode,
)> {
    Generator::new(
        &exhaustive_complex_big_exponent_float_ln_gamma_part_precs_and_rms_gen_var_1,
        &random_complex_big_exponent_float_ln_gamma_part_precs_and_rms_gen_var_1,
        &special_random_complex_big_exponent_float_ln_gamma_part_precs_and_rms_gen_var_1,
    )
}

// Both precisions are positive. A rounding mode is `Exact` only if the corresponding part of the
// result of `ComplexBigExponentFloat::ln_gamma_gaussian_rational_prec_round` is exact.
pub fn gaussian_rational_ln_gamma_part_precs_and_rms_gen()
-> Generator<(GaussianRational, u64, u64, RoundingMode, RoundingMode)> {
    Generator::new(
        &exhaustive_gaussian_rational_ln_gamma_part_precs_and_rms_gen,
        &random_gaussian_rational_ln_gamma_part_precs_and_rms_gen,
        &special_random_gaussian_rational_ln_gamma_part_precs_and_rms_gen,
    )
}

// Both precisions are positive. A rounding mode is `Exact` only if the corresponding part of the
// result of `ComplexFloat::reciprocal_gamma_prec_round` is exact.
pub fn complex_float_reciprocal_gamma_part_precs_and_rms_gen()
-> Generator<(ComplexFloat, u64, u64, RoundingMode, RoundingMode)> {
    Generator::new(
        &exhaustive_complex_float_reciprocal_gamma_part_precs_and_rms_gen,
        &random_complex_float_reciprocal_gamma_part_precs_and_rms_gen,
        &special_random_complex_float_reciprocal_gamma_part_precs_and_rms_gen,
    )
}

// A rounding mode is `Exact` only if the corresponding part of the result of
// `ComplexFloat::reciprocal_gamma_round` is exact.
pub fn complex_float_reciprocal_gamma_rms_gen()
-> Generator<(ComplexFloat, RoundingMode, RoundingMode)> {
    Generator::new(
        &exhaustive_complex_float_reciprocal_gamma_rms_gen,
        &random_complex_float_reciprocal_gamma_rms_gen,
        &special_random_complex_float_reciprocal_gamma_rms_gen,
    )
}

// Both precisions are positive. The exponents are small. A rounding mode is `Exact` only if the
// corresponding part of the result of `ComplexBigExponentFloat::reciprocal_gamma_prec_round` is
// exact.
pub fn complex_big_exponent_float_reciprocal_gamma_part_precs_and_rms_gen() -> Generator<(
    ComplexBigExponentFloat,
    u64,
    u64,
    RoundingMode,
    RoundingMode,
)> {
    Generator::new(
        &exhaustive_complex_big_exponent_float_reciprocal_gamma_part_precs_and_rms_gen,
        &random_complex_big_exponent_float_reciprocal_gamma_part_precs_and_rms_gen,
        &special_random_complex_big_exponent_float_reciprocal_gamma_part_precs_and_rms_gen,
    )
}

// Both precisions are positive. A rounding mode is `Exact` only if the corresponding part of the
// result of `ComplexBigExponentFloat::reciprocal_gamma_gaussian_rational_prec_round` is exact.
pub fn gaussian_rational_reciprocal_gamma_part_precs_and_rms_gen()
-> Generator<(GaussianRational, u64, u64, RoundingMode, RoundingMode)> {
    Generator::new(
        &exhaustive_gaussian_rational_reciprocal_gamma_part_precs_and_rms_gen,
        &random_gaussian_rational_reciprocal_gamma_part_precs_and_rms_gen,
        &special_random_gaussian_rational_reciprocal_gamma_part_precs_and_rms_gen,
    )
}

// The `u64` is positive, and the rounding mode is `Exact` only if the result of
// `ComplexFloat::ln_abs_gamma_prec_round` is exact.
pub fn complex_float_ln_abs_gamma_prec_and_rm_gen() -> Generator<(ComplexFloat, u64, RoundingMode)>
{
    Generator::new(
        &exhaustive_complex_float_ln_abs_gamma_prec_and_rm_gen,
        &random_complex_float_ln_abs_gamma_prec_and_rm_gen,
        &special_random_complex_float_ln_abs_gamma_prec_and_rm_gen,
    )
}

// The rounding mode is `Exact` only if the result of `ComplexFloat::ln_abs_gamma_round` is exact.
pub fn complex_float_ln_abs_gamma_rm_gen() -> Generator<(ComplexFloat, RoundingMode)> {
    Generator::new(
        &exhaustive_complex_float_ln_abs_gamma_rm_gen,
        &random_complex_float_ln_abs_gamma_rm_gen,
        &special_random_complex_float_ln_abs_gamma_rm_gen,
    )
}

// The `u64` is positive, the exponents are small, and the rounding mode is `Exact` only if the
// result of `ComplexBigExponentFloat::ln_abs_gamma_prec_round` is exact.
pub fn complex_big_exponent_float_ln_abs_gamma_prec_and_rm_gen()
-> Generator<(ComplexBigExponentFloat, u64, RoundingMode)> {
    Generator::new(
        &exhaustive_complex_big_exponent_float_ln_abs_gamma_prec_and_rm_gen,
        &random_complex_big_exponent_float_ln_abs_gamma_prec_and_rm_gen,
        &special_random_complex_big_exponent_float_ln_abs_gamma_prec_and_rm_gen,
    )
}

// The `u64` is positive, and the rounding mode is `Exact` only if the result of
// `ComplexBigExponentFloat::ln_abs_gamma_gaussian_rational_prec_round` is exact.
pub fn gaussian_rational_ln_abs_gamma_prec_and_rm_gen()
-> Generator<(GaussianRational, u64, RoundingMode)> {
    Generator::new(
        &exhaustive_gaussian_rational_ln_abs_gamma_prec_and_rm_gen,
        &random_gaussian_rational_ln_abs_gamma_prec_and_rm_gen,
        &special_random_gaussian_rational_ln_abs_gamma_prec_and_rm_gen,
    )
}

// The `u64` is positive, and the exponents are small.
pub fn complex_big_exponent_float_unsigned_pair_gen_var_4()
-> Generator<(ComplexBigExponentFloat, u64)> {
    Generator::new(
        &exhaustive_complex_big_exponent_float_unsigned_pair_gen_var_4,
        &random_complex_big_exponent_float_unsigned_pair_gen_var_4,
        &special_random_complex_big_exponent_float_unsigned_pair_gen_var_4,
    )
}

// -- inputs of the beta function --

// All pairs of an element of an iterator and a rounding mode
fn exhaustive_with_rounding_modes<T: Clone + 'static>(xs: It<T>) -> It<(T, RoundingMode)> {
    Box::new(lex_pairs(xs, exhaustive_rounding_modes()))
}

// The elements of an iterator, each with a random rounding mode
fn random_with_rounding_modes<T: 'static>(xs: It<T>) -> It<(T, RoundingMode)> {
    Box::new(xs.zip(random_rounding_modes(EXAMPLE_SEED.fork("rounding_modes"))))
}

// The beta function takes much time and memory if both arguments have very large exponents.
fn beta_arguments_are_small(x: &BigExponentFloat, y: &BigExponentFloat) -> bool {
    let is_small = |x: &BigExponentFloat| x.get_exponent().is_none_or(|e| *e <= 1000u32);
    is_small(x) || is_small(y)
}

// All valid inputs to `Float::beta_prec_round`, where the precision is small.
pub fn float_float_beta_prec_and_rm_gen() -> Generator<(Float, Float, u64, RoundingMode)> {
    Generator::new(
        &|| {
            Box::new(
                exhaustive_with_rounding_modes(Box::new(
                    exhaustive_float_float_unsigned_triple_gen_var_1(),
                ))
                .map(|((x, y, prec), rm)| (x, y, prec, rm))
                .filter(|(x, y, prec, rm)| {
                    *rm != Exact || x.beta_prec_ref_ref(y, *prec).1 == Equal
                }),
            )
        },
        &|config| {
            Box::new(
                random_with_rounding_modes(Box::new(random_float_float_unsigned_triple_gen_var_1(
                    config,
                )))
                .map(|((x, y, prec), rm)| (x, y, prec, rm))
                .filter(|(x, y, prec, rm)| {
                    *rm != Exact || x.beta_prec_ref_ref(y, *prec).1 == Equal
                }),
            )
        },
        &|config| {
            Box::new(
                random_with_rounding_modes(Box::new(
                    special_random_float_float_unsigned_triple_gen_var_1(config),
                ))
                .map(|((x, y, prec), rm)| (x, y, prec, rm))
                .filter(|(x, y, prec, rm)| {
                    *rm != Exact || x.beta_prec_ref_ref(y, *prec).1 == Equal
                }),
            )
        },
    )
}

// Like `float_float_beta_prec_and_rm_gen`, but the `Float`s are extreme.
pub fn float_float_beta_prec_and_rm_gen_var_1() -> Generator<(Float, Float, u64, RoundingMode)> {
    Generator::new(
        &|| {
            Box::new(
                exhaustive_with_rounding_modes(Box::new(
                    exhaustive_float_float_unsigned_triple_gen_var_2(),
                ))
                .map(|((x, y, prec), rm)| (x, y, prec, rm))
                .filter(|(x, y, prec, rm)| {
                    *rm != Exact || x.beta_prec_ref_ref(y, *prec).1 == Equal
                }),
            )
        },
        &|config| {
            Box::new(
                random_with_rounding_modes(Box::new(random_float_float_unsigned_triple_gen_var_2(
                    config,
                )))
                .map(|((x, y, prec), rm)| (x, y, prec, rm))
                .filter(|(x, y, prec, rm)| {
                    *rm != Exact || x.beta_prec_ref_ref(y, *prec).1 == Equal
                }),
            )
        },
        &|config| {
            Box::new(
                random_with_rounding_modes(Box::new(
                    special_random_float_float_unsigned_triple_gen_var_2(config),
                ))
                .map(|((x, y, prec), rm)| (x, y, prec, rm))
                .filter(|(x, y, prec, rm)| {
                    *rm != Exact || x.beta_prec_ref_ref(y, *prec).1 == Equal
                }),
            )
        },
    )
}

// All valid inputs to `Float::beta_round`.
pub fn float_float_beta_rm_gen() -> Generator<(Float, Float, RoundingMode)> {
    Generator::new(
        &|| {
            Box::new(
                exhaustive_with_rounding_modes(Box::new(exhaustive_float_pair_gen()))
                    .map(|((x, y), rm)| (x, y, rm))
                    .filter(|(x, y, rm)| {
                        *rm != Exact || x.beta_round_ref_ref(y, Nearest).1 == Equal
                    }),
            )
        },
        &|config| {
            Box::new(
                random_with_rounding_modes(Box::new(random_float_pair_gen(config)))
                    .map(|((x, y), rm)| (x, y, rm))
                    .filter(|(x, y, rm)| {
                        *rm != Exact || x.beta_round_ref_ref(y, Nearest).1 == Equal
                    }),
            )
        },
        &|config| {
            Box::new(
                random_with_rounding_modes(Box::new(special_random_float_pair_gen(config)))
                    .map(|((x, y), rm)| (x, y, rm))
                    .filter(|(x, y, rm)| {
                        *rm != Exact || x.beta_round_ref_ref(y, Nearest).1 == Equal
                    }),
            )
        },
    )
}

// Like `float_float_beta_rm_gen`, but the `Float`s are extreme.
pub fn float_float_beta_rm_gen_var_1() -> Generator<(Float, Float, RoundingMode)> {
    Generator::new(
        &|| {
            Box::new(
                exhaustive_with_rounding_modes(Box::new(exhaustive_float_pair_gen_var_10()))
                    .map(|((x, y), rm)| (x, y, rm))
                    .filter(|(x, y, rm)| {
                        *rm != Exact || x.beta_round_ref_ref(y, Nearest).1 == Equal
                    }),
            )
        },
        &|config| {
            Box::new(
                random_with_rounding_modes(Box::new(random_float_pair_gen_var_10(config)))
                    .map(|((x, y), rm)| (x, y, rm))
                    .filter(|(x, y, rm)| {
                        *rm != Exact || x.beta_round_ref_ref(y, Nearest).1 == Equal
                    }),
            )
        },
        &|config| {
            Box::new(
                random_with_rounding_modes(Box::new(special_random_float_pair_gen_var_10(config)))
                    .map(|((x, y), rm)| (x, y, rm))
                    .filter(|(x, y, rm)| {
                        *rm != Exact || x.beta_round_ref_ref(y, Nearest).1 == Equal
                    }),
            )
        },
    )
}

// All valid inputs to `Float::beta_float_rational_prec_round`, where the precision is small.
pub fn float_rational_beta_prec_and_rm_gen() -> Generator<(Float, Rational, u64, RoundingMode)> {
    Generator::new(
        &|| {
            Box::new(
                exhaustive_with_rounding_modes(Box::new(
                    exhaustive_float_rational_unsigned_triple_gen_var_1(),
                ))
                .map(|((x, y, prec), rm)| (x, y, prec, rm))
                .filter(|(x, y, prec, rm)| {
                    *rm != Exact || x.beta_float_rational_prec_ref_ref(y, *prec).1 == Equal
                }),
            )
        },
        &|config| {
            Box::new(
                random_with_rounding_modes(Box::new(
                    random_float_rational_unsigned_triple_gen_var_1(config),
                ))
                .map(|((x, y, prec), rm)| (x, y, prec, rm))
                .filter(|(x, y, prec, rm)| {
                    *rm != Exact || x.beta_float_rational_prec_ref_ref(y, *prec).1 == Equal
                }),
            )
        },
        &|config| {
            Box::new(
                random_with_rounding_modes(Box::new(
                    special_random_float_rational_unsigned_triple_gen_var_1(config),
                ))
                .map(|((x, y, prec), rm)| (x, y, prec, rm))
                .filter(|(x, y, prec, rm)| {
                    *rm != Exact || x.beta_float_rational_prec_ref_ref(y, *prec).1 == Equal
                }),
            )
        },
    )
}

// Like `float_rational_beta_prec_and_rm_gen`, but the `Float` is extreme.
pub fn float_rational_beta_prec_and_rm_gen_var_1() -> Generator<(Float, Rational, u64, RoundingMode)>
{
    Generator::new(
        &|| {
            Box::new(
                exhaustive_with_rounding_modes(Box::new(
                    exhaustive_float_rational_unsigned_triple_gen_var_2(),
                ))
                .map(|((x, y, prec), rm)| (x, y, prec, rm))
                .filter(|(x, y, prec, rm)| {
                    *rm != Exact || x.beta_float_rational_prec_ref_ref(y, *prec).1 == Equal
                }),
            )
        },
        &|config| {
            Box::new(
                random_with_rounding_modes(Box::new(
                    random_float_rational_unsigned_triple_gen_var_2(config),
                ))
                .map(|((x, y, prec), rm)| (x, y, prec, rm))
                .filter(|(x, y, prec, rm)| {
                    *rm != Exact || x.beta_float_rational_prec_ref_ref(y, *prec).1 == Equal
                }),
            )
        },
        &|config| {
            Box::new(
                random_with_rounding_modes(Box::new(
                    special_random_float_rational_unsigned_triple_gen_var_2(config),
                ))
                .map(|((x, y, prec), rm)| (x, y, prec, rm))
                .filter(|(x, y, prec, rm)| {
                    *rm != Exact || x.beta_float_rational_prec_ref_ref(y, *prec).1 == Equal
                }),
            )
        },
    )
}

// All valid inputs to `Float::beta_float_rational_round`.
pub fn float_rational_beta_rm_gen() -> Generator<(Float, Rational, RoundingMode)> {
    Generator::new(
        &|| {
            Box::new(
                exhaustive_with_rounding_modes(Box::new(exhaustive_float_rational_pair_gen()))
                    .map(|((x, y), rm)| (x, y, rm))
                    .filter(|(x, y, rm)| {
                        *rm != Exact || x.beta_float_rational_round_ref_ref(y, Nearest).1 == Equal
                    }),
            )
        },
        &|config| {
            Box::new(
                random_with_rounding_modes(Box::new(random_float_rational_pair_gen(config)))
                    .map(|((x, y), rm)| (x, y, rm))
                    .filter(|(x, y, rm)| {
                        *rm != Exact || x.beta_float_rational_round_ref_ref(y, Nearest).1 == Equal
                    }),
            )
        },
        &|config| {
            Box::new(
                random_with_rounding_modes(Box::new(special_random_float_rational_pair_gen(
                    config,
                )))
                .map(|((x, y), rm)| (x, y, rm))
                .filter(|(x, y, rm)| {
                    *rm != Exact || x.beta_float_rational_round_ref_ref(y, Nearest).1 == Equal
                }),
            )
        },
    )
}

// All valid inputs to `Float::beta_rational_prec_round`, where the precision is small.
pub fn rational_rational_beta_prec_and_rm_gen() -> Generator<(Rational, Rational, u64, RoundingMode)>
{
    Generator::new(
        &|| {
            Box::new(
                exhaustive_with_rounding_modes(Box::new(
                    exhaustive_rational_rational_primitive_int_triple_gen_var_1(),
                ))
                .map(|((x, y, prec), rm)| (x, y, prec, rm))
                .filter(|(x, y, prec, rm)| {
                    *rm != Exact || Float::beta_rational_prec_ref_ref(x, y, *prec).1 == Equal
                }),
            )
        },
        &|config| {
            Box::new(
                random_with_rounding_modes(Box::new(
                    random_rational_rational_unsigned_triple_gen_var_2(config),
                ))
                .map(|((x, y, prec), rm)| (x, y, prec, rm))
                .filter(|(x, y, prec, rm)| {
                    *rm != Exact || Float::beta_rational_prec_ref_ref(x, y, *prec).1 == Equal
                }),
            )
        },
        &|config| {
            Box::new(
                random_with_rounding_modes(Box::new(
                    special_random_rational_rational_unsigned_triple_gen_var_2(config),
                ))
                .map(|((x, y, prec), rm)| (x, y, prec, rm))
                .filter(|(x, y, prec, rm)| {
                    *rm != Exact || Float::beta_rational_prec_ref_ref(x, y, *prec).1 == Equal
                }),
            )
        },
    )
}

// All valid inputs to `BigExponentFloat::beta_big_exponent_float_rational_prec_round`, where the
// precision is small.
pub fn big_exponent_float_rational_beta_prec_and_rm_gen()
-> Generator<(BigExponentFloat, Rational, u64, RoundingMode)> {
    Generator::new(
        &|| {
            Box::new(
                exhaustive_with_rounding_modes(Box::new(
                    exhaustive_big_exponent_float_rational_unsigned_triple_gen_var_1(),
                ))
                .map(|((x, y, prec), rm)| (x, y, prec, rm))
                .filter(|(x, y, prec, rm)| {
                    *rm != Exact
                        || x.beta_big_exponent_float_rational_prec_ref_ref(y, *prec).1 == Equal
                }),
            )
        },
        &|config| {
            Box::new(
                random_with_rounding_modes(Box::new(
                    random_big_exponent_float_rational_unsigned_triple_gen_var_1(config),
                ))
                .map(|((x, y, prec), rm)| (x, y, prec, rm))
                .filter(|(x, y, prec, rm)| {
                    *rm != Exact
                        || x.beta_big_exponent_float_rational_prec_ref_ref(y, *prec).1 == Equal
                }),
            )
        },
        &|config| {
            Box::new(
                random_with_rounding_modes(Box::new(
                    special_random_big_exponent_float_rational_unsigned_triple_gen_var_1(config),
                ))
                .map(|((x, y, prec), rm)| (x, y, prec, rm))
                .filter(|(x, y, prec, rm)| {
                    *rm != Exact
                        || x.beta_big_exponent_float_rational_prec_ref_ref(y, *prec).1 == Equal
                }),
            )
        },
    )
}

// All valid inputs to `BigExponentFloat::beta_prec_round`, where the precision is small, and at
// least one of the exponents is not very large.
pub fn big_exponent_float_pair_beta_prec_and_rm_gen()
-> Generator<(BigExponentFloat, BigExponentFloat, u64, RoundingMode)> {
    Generator::new(
        &|| {
            Box::new(
                exhaustive_with_rounding_modes(Box::new(
                    exhaustive_big_exponent_float_big_exponent_float_unsigned_triple_gen_var_1(),
                ))
                .map(|((x, y, prec), rm)| (x, y, prec, rm))
                .filter(|(x, y, prec, rm)| {
                    beta_arguments_are_small(x, y)
                        && (*rm != Exact || x.beta_prec_ref_ref(y, *prec).1 == Equal)
                }),
            )
        },
        &|config| {
            Box::new(
                random_with_rounding_modes(Box::new(
                    random_big_exponent_float_big_exponent_float_unsigned_triple_gen_var_1(config),
                ))
                .map(|((x, y, prec), rm)| (x, y, prec, rm))
                .filter(|(x, y, prec, rm)| {
                    beta_arguments_are_small(x, y)
                        && (*rm != Exact || x.beta_prec_ref_ref(y, *prec).1 == Equal)
                }),
            )
        },
        &|config| {
            Box::new(
                random_with_rounding_modes(Box::new(
                    special_random_big_exponent_float_big_exponent_float_unsigned_triple_gen_var_1(
                        config,
                    ),
                ))
                .map(|((x, y, prec), rm)| (x, y, prec, rm))
                .filter(|(x, y, prec, rm)| {
                    beta_arguments_are_small(x, y)
                        && (*rm != Exact || x.beta_prec_ref_ref(y, *prec).1 == Equal)
                }),
            )
        },
    )
}

// All `(BigExponentFloat, BigExponentFloat, u64)` where the `u64` is positive and small, and at
// least one of the exponents is not very large.
pub fn big_exponent_float_pair_beta_prec_gen()
-> Generator<(BigExponentFloat, BigExponentFloat, u64)> {
    Generator::new(
        &|| {
            Box::new(
                exhaustive_big_exponent_float_big_exponent_float_unsigned_triple_gen_var_1()
                    .filter(|(x, y, _)| beta_arguments_are_small(x, y)),
            )
        },
        &|config| {
            Box::new(
                random_big_exponent_float_big_exponent_float_unsigned_triple_gen_var_1(config)
                    .filter(|(x, y, _)| beta_arguments_are_small(x, y)),
            )
        },
        &|config| {
            Box::new(
                special_random_big_exponent_float_big_exponent_float_unsigned_triple_gen_var_1(
                    config,
                )
                .filter(|(x, y, _)| beta_arguments_are_small(x, y)),
            )
        },
    )
}

// -- inputs of Pochhammer's symbol --

// The elements of an iterator, each with a `Natural`. If the `Natural`s were as large as usual,
// most of the results would be too large for a `Float`.
fn exhaustive_with_naturals<T: Clone + 'static>(xs: It<T>) -> It<(T, Natural)> {
    Box::new(exhaustive_pairs(xs, exhaustive_naturals()))
}

fn random_with_naturals<T: 'static>(xs: It<T>, config: &GenConfig) -> It<(T, Natural)> {
    Box::new(
        xs.zip(
            geometric_random_unsigneds::<u64>(
                EXAMPLE_SEED.fork("ns"),
                config.get_or("mean_small_n", 32),
                config.get_or("mean_small_d", 1),
            )
            .map(Natural::from),
        ),
    )
}

fn special_random_with_naturals<T: 'static>(xs: It<T>, config: &GenConfig) -> It<(T, Natural)> {
    Box::new(xs.zip(striped_random_naturals(
        EXAMPLE_SEED.fork("ns"),
        config.get_or("mean_stripe_n", 32),
        config.get_or("mean_stripe_d", 1),
        config.get_or("mean_n_bits_n", 10),
        config.get_or("mean_n_bits_d", 1),
    )))
}

// The elements of an iterator, each with a small precision
fn exhaustive_with_precs<T: Clone + 'static>(xs: It<(T, Natural)>) -> It<(T, Natural, u64)> {
    Box::new(
        exhaustive_pairs(xs, primitive_int_increasing_inclusive_range(1, u64::MAX))
            .map(|((x, n), prec)| (x, n, prec)),
    )
}

fn random_with_precs<T: 'static>(
    xs: It<(T, Natural)>,
    config: &GenConfig,
) -> It<(T, Natural, u64)> {
    Box::new(
        xs.zip(geometric_random_positive_unsigneds(
            EXAMPLE_SEED.fork("precs"),
            config.get_or("mean_small_n", 64),
            config.get_or("mean_small_d", 1),
        ))
        .map(|((x, n), prec)| (x, n, prec)),
    )
}

// All pairs of `Float`s and `Natural`s, which are usually small
pub fn float_natural_pochhammer_gen() -> Generator<(Float, Natural)> {
    Generator::new(
        &|| exhaustive_with_naturals(exhaustive_float_gen()),
        &|config| random_with_naturals(random_float_gen(config), config),
        &|config| special_random_with_naturals(special_random_float_gen(config), config),
    )
}

// The same, with a small positive precision
pub fn float_natural_pochhammer_prec_gen() -> Generator<(Float, Natural, u64)> {
    Generator::new(
        &|| exhaustive_with_precs(exhaustive_with_naturals(exhaustive_float_gen())),
        &|config| {
            random_with_precs(
                random_with_naturals(random_float_gen(config), config),
                config,
            )
        },
        &|config| {
            random_with_precs(
                special_random_with_naturals(special_random_float_gen(config), config),
                config,
            )
        },
    )
}

// The same, with a rounding mode that is valid for the `prec_round` functions
pub fn float_natural_pochhammer_prec_and_rm_gen() -> Generator<(Float, Natural, u64, RoundingMode)>
{
    Generator::new(
        &|| {
            Box::new(
                exhaustive_with_rounding_modes(exhaustive_with_precs(exhaustive_with_naturals(
                    exhaustive_float_gen(),
                )))
                .map(|((x, n, prec), rm)| (x, n, prec, rm))
                .filter(|(x, n, prec, rm)| {
                    *rm != Exact || x.pochhammer_prec_ref_ref(n, *prec).1 == Equal
                }),
            )
        },
        &|config| {
            Box::new(
                random_with_rounding_modes(random_with_precs(
                    random_with_naturals(random_float_gen(config), config),
                    config,
                ))
                .map(|((x, n, prec), rm)| (x, n, prec, rm))
                .filter(|(x, n, prec, rm)| {
                    *rm != Exact || x.pochhammer_prec_ref_ref(n, *prec).1 == Equal
                }),
            )
        },
        &|config| {
            Box::new(
                random_with_rounding_modes(random_with_precs(
                    special_random_with_naturals(special_random_float_gen(config), config),
                    config,
                ))
                .map(|((x, n, prec), rm)| (x, n, prec, rm))
                .filter(|(x, n, prec, rm)| {
                    *rm != Exact || x.pochhammer_prec_ref_ref(n, *prec).1 == Equal
                }),
            )
        },
    )
}

// All valid inputs to `Float::pochhammer_round`, where the `Natural` is usually small
pub fn float_natural_pochhammer_rm_gen() -> Generator<(Float, Natural, RoundingMode)> {
    Generator::new(
        &|| {
            Box::new(
                exhaustive_with_rounding_modes(exhaustive_with_naturals(exhaustive_float_gen()))
                    .map(|((x, n), rm)| (x, n, rm))
                    .filter(|(x, n, rm)| {
                        *rm != Exact || x.pochhammer_round_ref_ref(n, Nearest).1 == Equal
                    }),
            )
        },
        &|config| {
            Box::new(
                random_with_rounding_modes(random_with_naturals(random_float_gen(config), config))
                    .map(|((x, n), rm)| (x, n, rm))
                    .filter(|(x, n, rm)| {
                        *rm != Exact || x.pochhammer_round_ref_ref(n, Nearest).1 == Equal
                    }),
            )
        },
        &|config| {
            Box::new(
                random_with_rounding_modes(special_random_with_naturals(
                    special_random_float_gen(config),
                    config,
                ))
                .map(|((x, n), rm)| (x, n, rm))
                .filter(|(x, n, rm)| {
                    *rm != Exact || x.pochhammer_round_ref_ref(n, Nearest).1 == Equal
                }),
            )
        },
    )
}

// All pairs of extreme `Float`s and `Natural`s, which are usually small
pub fn float_natural_pochhammer_gen_var_1() -> Generator<(Float, Natural)> {
    Generator::new(
        &|| exhaustive_with_naturals(exhaustive_float_gen_var_12()),
        &|config| random_with_naturals(random_float_gen_var_12(config), config),
        &|config| special_random_with_naturals(special_random_float_gen_var_12(config), config),
    )
}

// The same, with a small positive precision
pub fn float_natural_pochhammer_prec_gen_var_1() -> Generator<(Float, Natural, u64)> {
    Generator::new(
        &|| exhaustive_with_precs(exhaustive_with_naturals(exhaustive_float_gen_var_12())),
        &|config| {
            random_with_precs(
                random_with_naturals(random_float_gen_var_12(config), config),
                config,
            )
        },
        &|config| {
            random_with_precs(
                special_random_with_naturals(special_random_float_gen_var_12(config), config),
                config,
            )
        },
    )
}

// The same, with a rounding mode that is valid for the `prec_round` functions
pub fn float_natural_pochhammer_prec_and_rm_gen_var_1()
-> Generator<(Float, Natural, u64, RoundingMode)> {
    Generator::new(
        &|| {
            Box::new(
                exhaustive_with_rounding_modes(exhaustive_with_precs(exhaustive_with_naturals(
                    exhaustive_float_gen_var_12(),
                )))
                .map(|((x, n, prec), rm)| (x, n, prec, rm))
                .filter(|(x, n, prec, rm)| {
                    *rm != Exact || x.pochhammer_prec_ref_ref(n, *prec).1 == Equal
                }),
            )
        },
        &|config| {
            Box::new(
                random_with_rounding_modes(random_with_precs(
                    random_with_naturals(random_float_gen_var_12(config), config),
                    config,
                ))
                .map(|((x, n, prec), rm)| (x, n, prec, rm))
                .filter(|(x, n, prec, rm)| {
                    *rm != Exact || x.pochhammer_prec_ref_ref(n, *prec).1 == Equal
                }),
            )
        },
        &|config| {
            Box::new(
                random_with_rounding_modes(random_with_precs(
                    special_random_with_naturals(special_random_float_gen_var_12(config), config),
                    config,
                ))
                .map(|((x, n, prec), rm)| (x, n, prec, rm))
                .filter(|(x, n, prec, rm)| {
                    *rm != Exact || x.pochhammer_prec_ref_ref(n, *prec).1 == Equal
                }),
            )
        },
    )
}

// All valid inputs to `Float::pochhammer_round`, where the `Natural` is usually small
pub fn float_natural_pochhammer_rm_gen_var_1() -> Generator<(Float, Natural, RoundingMode)> {
    Generator::new(
        &|| {
            Box::new(
                exhaustive_with_rounding_modes(exhaustive_with_naturals(
                    exhaustive_float_gen_var_12(),
                ))
                .map(|((x, n), rm)| (x, n, rm))
                .filter(|(x, n, rm)| {
                    *rm != Exact || x.pochhammer_round_ref_ref(n, Nearest).1 == Equal
                }),
            )
        },
        &|config| {
            Box::new(
                random_with_rounding_modes(random_with_naturals(
                    random_float_gen_var_12(config),
                    config,
                ))
                .map(|((x, n), rm)| (x, n, rm))
                .filter(|(x, n, rm)| {
                    *rm != Exact || x.pochhammer_round_ref_ref(n, Nearest).1 == Equal
                }),
            )
        },
        &|config| {
            Box::new(
                random_with_rounding_modes(special_random_with_naturals(
                    special_random_float_gen_var_12(config),
                    config,
                ))
                .map(|((x, n), rm)| (x, n, rm))
                .filter(|(x, n, rm)| {
                    *rm != Exact || x.pochhammer_round_ref_ref(n, Nearest).1 == Equal
                }),
            )
        },
    )
}

// All triples of `BigExponentFloat`s, `Natural`s, which are usually small, and small positive
// precisions
pub fn big_exponent_float_natural_pochhammer_prec_gen()
-> Generator<(BigExponentFloat, Natural, u64)> {
    Generator::new(
        &|| exhaustive_with_precs(exhaustive_with_naturals(exhaustive_big_exponent_float_gen())),
        &|config| {
            random_with_precs(
                random_with_naturals(random_big_exponent_float_gen(config), config),
                config,
            )
        },
        &|config| {
            random_with_precs(
                special_random_with_naturals(special_random_big_exponent_float_gen(config), config),
                config,
            )
        },
    )
}

// The same, with a rounding mode that is valid for the `prec_round` functions
pub fn big_exponent_float_natural_pochhammer_prec_and_rm_gen()
-> Generator<(BigExponentFloat, Natural, u64, RoundingMode)> {
    Generator::new(
        &|| {
            Box::new(
                exhaustive_with_rounding_modes(exhaustive_with_precs(exhaustive_with_naturals(
                    exhaustive_big_exponent_float_gen(),
                )))
                .map(|((x, n, prec), rm)| (x, n, prec, rm))
                .filter(|(x, n, prec, rm)| {
                    *rm != Exact || x.pochhammer_prec_ref_ref(n, *prec).1 == Equal
                }),
            )
        },
        &|config| {
            Box::new(
                random_with_rounding_modes(random_with_precs(
                    random_with_naturals(random_big_exponent_float_gen(config), config),
                    config,
                ))
                .map(|((x, n, prec), rm)| (x, n, prec, rm))
                .filter(|(x, n, prec, rm)| {
                    *rm != Exact || x.pochhammer_prec_ref_ref(n, *prec).1 == Equal
                }),
            )
        },
        &|config| {
            Box::new(
                random_with_rounding_modes(random_with_precs(
                    special_random_with_naturals(
                        special_random_big_exponent_float_gen(config),
                        config,
                    ),
                    config,
                ))
                .map(|((x, n, prec), rm)| (x, n, prec, rm))
                .filter(|(x, n, prec, rm)| {
                    *rm != Exact || x.pochhammer_prec_ref_ref(n, *prec).1 == Equal
                }),
            )
        },
    )
}

// All pairs of `Rational`s and `Natural`s, which are usually small
pub fn rational_natural_pochhammer_gen() -> Generator<(Rational, Natural)> {
    Generator::new(
        &|| exhaustive_with_naturals(exhaustive_rational_gen()),
        &|config| random_with_naturals(random_rational_gen(config), config),
        &|config| special_random_with_naturals(special_random_rational_gen(config), config),
    )
}

// The same, with a small positive precision
pub fn rational_natural_pochhammer_prec_gen() -> Generator<(Rational, Natural, u64)> {
    Generator::new(
        &|| exhaustive_with_precs(exhaustive_with_naturals(exhaustive_rational_gen())),
        &|config| {
            random_with_precs(
                random_with_naturals(random_rational_gen(config), config),
                config,
            )
        },
        &|config| {
            random_with_precs(
                special_random_with_naturals(special_random_rational_gen(config), config),
                config,
            )
        },
    )
}

// The same, with a rounding mode that is valid for the `prec_round` functions
pub fn rational_natural_pochhammer_prec_and_rm_gen()
-> Generator<(Rational, Natural, u64, RoundingMode)> {
    Generator::new(
        &|| {
            Box::new(
                exhaustive_with_rounding_modes(exhaustive_with_precs(exhaustive_with_naturals(
                    exhaustive_rational_gen(),
                )))
                .map(|((x, n, prec), rm)| (x, n, prec, rm))
                .filter(|(x, n, prec, rm)| {
                    *rm != Exact || Float::pochhammer_rational_prec_ref_ref(x, n, *prec).1 == Equal
                }),
            )
        },
        &|config| {
            Box::new(
                random_with_rounding_modes(random_with_precs(
                    random_with_naturals(random_rational_gen(config), config),
                    config,
                ))
                .map(|((x, n, prec), rm)| (x, n, prec, rm))
                .filter(|(x, n, prec, rm)| {
                    *rm != Exact || Float::pochhammer_rational_prec_ref_ref(x, n, *prec).1 == Equal
                }),
            )
        },
        &|config| {
            Box::new(
                random_with_rounding_modes(random_with_precs(
                    special_random_with_naturals(special_random_rational_gen(config), config),
                    config,
                ))
                .map(|((x, n, prec), rm)| (x, n, prec, rm))
                .filter(|(x, n, prec, rm)| {
                    *rm != Exact || Float::pochhammer_rational_prec_ref_ref(x, n, *prec).1 == Equal
                }),
            )
        },
    )
}

// All pairs of primitive floats and `Natural`s, which are usually small
pub fn primitive_float_natural_pochhammer_gen<T: PrimitiveFloat>() -> Generator<(T, Natural)> {
    Generator::new(
        &|| exhaustive_with_naturals(exhaustive_primitive_float_gen()),
        &|config| random_with_naturals(random_primitive_float_gen(config), config),
        &|config| special_random_with_naturals(special_random_primitive_float_gen(config), config),
    )
}

// -- inputs of the falling factorial and the factorial --

// The falling factorial of x and n is (-1)^n * (-x)_n, so it is exact whenever Pochhammer's symbol
// of -x and n is.

// All valid inputs to `Float::falling_factorial_prec_round`, where the `Natural` is usually small
pub fn float_natural_falling_factorial_prec_and_rm_gen()
-> Generator<(Float, Natural, u64, RoundingMode)> {
    Generator::new(
        &|| {
            Box::new(
                float_natural_pochhammer_prec_and_rm_gen()
                    .get(GenMode::Exhaustive, &GenConfig::new())
                    .map(|(x, n, prec, rm)| (-x, n, prec, rm)),
            )
        },
        &|config| {
            Box::new(
                float_natural_pochhammer_prec_and_rm_gen()
                    .get(GenMode::Random, config)
                    .map(|(x, n, prec, rm)| (-x, n, prec, rm)),
            )
        },
        &|config| {
            Box::new(
                float_natural_pochhammer_prec_and_rm_gen()
                    .get(GenMode::SpecialRandom, config)
                    .map(|(x, n, prec, rm)| (-x, n, prec, rm)),
            )
        },
    )
}

// All valid inputs to `Float::falling_factorial_round`, where the `Natural` is usually small
pub fn float_natural_falling_factorial_rm_gen() -> Generator<(Float, Natural, RoundingMode)> {
    Generator::new(
        &|| {
            Box::new(
                float_natural_pochhammer_rm_gen()
                    .get(GenMode::Exhaustive, &GenConfig::new())
                    .map(|(x, n, rm)| (-x, n, rm)),
            )
        },
        &|config| {
            Box::new(
                float_natural_pochhammer_rm_gen()
                    .get(GenMode::Random, config)
                    .map(|(x, n, rm)| (-x, n, rm)),
            )
        },
        &|config| {
            Box::new(
                float_natural_pochhammer_rm_gen()
                    .get(GenMode::SpecialRandom, config)
                    .map(|(x, n, rm)| (-x, n, rm)),
            )
        },
    )
}

// All valid inputs to `Float::falling_factorial_prec_round`, where the `Natural` is usually small
// and the `Float` is extreme
pub fn float_natural_falling_factorial_prec_and_rm_gen_var_1()
-> Generator<(Float, Natural, u64, RoundingMode)> {
    Generator::new(
        &|| {
            Box::new(
                float_natural_pochhammer_prec_and_rm_gen_var_1()
                    .get(GenMode::Exhaustive, &GenConfig::new())
                    .map(|(x, n, prec, rm)| (-x, n, prec, rm)),
            )
        },
        &|config| {
            Box::new(
                float_natural_pochhammer_prec_and_rm_gen_var_1()
                    .get(GenMode::Random, config)
                    .map(|(x, n, prec, rm)| (-x, n, prec, rm)),
            )
        },
        &|config| {
            Box::new(
                float_natural_pochhammer_prec_and_rm_gen_var_1()
                    .get(GenMode::SpecialRandom, config)
                    .map(|(x, n, prec, rm)| (-x, n, prec, rm)),
            )
        },
    )
}

// All valid inputs to `Float::falling_factorial_round`, where the `Natural` is usually small and
// the `Float` is extreme
pub fn float_natural_falling_factorial_rm_gen_var_1() -> Generator<(Float, Natural, RoundingMode)> {
    Generator::new(
        &|| {
            Box::new(
                float_natural_pochhammer_rm_gen_var_1()
                    .get(GenMode::Exhaustive, &GenConfig::new())
                    .map(|(x, n, rm)| (-x, n, rm)),
            )
        },
        &|config| {
            Box::new(
                float_natural_pochhammer_rm_gen_var_1()
                    .get(GenMode::Random, config)
                    .map(|(x, n, rm)| (-x, n, rm)),
            )
        },
        &|config| {
            Box::new(
                float_natural_pochhammer_rm_gen_var_1()
                    .get(GenMode::SpecialRandom, config)
                    .map(|(x, n, rm)| (-x, n, rm)),
            )
        },
    )
}

// All valid inputs to `BigExponentFloat::falling_factorial_prec_round`, where the `Natural` is
// usually small
pub fn big_exponent_float_natural_falling_factorial_prec_and_rm_gen()
-> Generator<(BigExponentFloat, Natural, u64, RoundingMode)> {
    Generator::new(
        &|| {
            Box::new(
                big_exponent_float_natural_pochhammer_prec_and_rm_gen()
                    .get(GenMode::Exhaustive, &GenConfig::new())
                    .map(|(x, n, prec, rm)| (-x, n, prec, rm)),
            )
        },
        &|config| {
            Box::new(
                big_exponent_float_natural_pochhammer_prec_and_rm_gen()
                    .get(GenMode::Random, config)
                    .map(|(x, n, prec, rm)| (-x, n, prec, rm)),
            )
        },
        &|config| {
            Box::new(
                big_exponent_float_natural_pochhammer_prec_and_rm_gen()
                    .get(GenMode::SpecialRandom, config)
                    .map(|(x, n, prec, rm)| (-x, n, prec, rm)),
            )
        },
    )
}

// All valid inputs to `Float::falling_factorial_rational_prec_round`, where the `Natural` is
// usually small
pub fn rational_natural_falling_factorial_prec_and_rm_gen()
-> Generator<(Rational, Natural, u64, RoundingMode)> {
    Generator::new(
        &|| {
            Box::new(
                rational_natural_pochhammer_prec_and_rm_gen()
                    .get(GenMode::Exhaustive, &GenConfig::new())
                    .map(|(x, n, prec, rm)| (-x, n, prec, rm)),
            )
        },
        &|config| {
            Box::new(
                rational_natural_pochhammer_prec_and_rm_gen()
                    .get(GenMode::Random, config)
                    .map(|(x, n, prec, rm)| (-x, n, prec, rm)),
            )
        },
        &|config| {
            Box::new(
                rational_natural_pochhammer_prec_and_rm_gen()
                    .get(GenMode::SpecialRandom, config)
                    .map(|(x, n, prec, rm)| (-x, n, prec, rm)),
            )
        },
    )
}

// All pairs of `Natural`s, which are usually small, and small positive precisions
pub fn natural_factorial_prec_gen() -> Generator<(Natural, u64)> {
    Generator::new(
        &|| {
            Box::new(exhaustive_pairs(
                exhaustive_naturals(),
                primitive_int_increasing_inclusive_range(1, u64::MAX),
            ))
        },
        &|config| {
            Box::new(
                random_with_precs(
                    random_with_naturals(Box::new(core::iter::repeat(())), config),
                    config,
                )
                .map(|((), n, prec)| (n, prec)),
            )
        },
        &|config| {
            Box::new(
                random_with_precs(
                    special_random_with_naturals(Box::new(core::iter::repeat(())), config),
                    config,
                )
                .map(|((), n, prec)| (n, prec)),
            )
        },
    )
}

fn with_valid_factorial_rounding_modes(
    xs: It<((Natural, u64), RoundingMode)>,
) -> It<(Natural, u64, RoundingMode)> {
    Box::new(
        xs.map(|((n, prec), rm)| (n, prec, rm))
            .filter(|(n, prec, rm)| *rm != Exact || Float::factorial_prec_ref(n, *prec).1 == Equal),
    )
}

// All valid inputs to `Float::factorial_prec_round`, where the `Natural` is usually small
pub fn natural_factorial_prec_and_rm_gen() -> Generator<(Natural, u64, RoundingMode)> {
    Generator::new(
        &|| {
            with_valid_factorial_rounding_modes(exhaustive_with_rounding_modes(
                natural_factorial_prec_gen().get(GenMode::Exhaustive, &GenConfig::new()),
            ))
        },
        &|config| {
            with_valid_factorial_rounding_modes(random_with_rounding_modes(
                natural_factorial_prec_gen().get(GenMode::Random, config),
            ))
        },
        &|config| {
            with_valid_factorial_rounding_modes(random_with_rounding_modes(
                natural_factorial_prec_gen().get(GenMode::SpecialRandom, config),
            ))
        },
    )
}

// Pairs of rounding modes
fn exhaustive_rounding_mode_pairs() -> It<(RoundingMode, RoundingMode)> {
    Box::new(exhaustive_pairs_from_single(exhaustive_rounding_modes()))
}

fn random_rounding_mode_pairs() -> It<(RoundingMode, RoundingMode)> {
    Box::new(random_pairs_from_single(random_rounding_modes(
        EXAMPLE_SEED.fork("rounding_modes"),
    )))
}

// Whether every rounding mode that is `Exact` belongs to an `Ordering` that is `Equal`. The
// `Ordering`s are only computed if they are needed.
fn exact_modes_are_valid<F: FnOnce() -> (Ordering, Ordering)>(
    rm_re: RoundingMode,
    rm_im: RoundingMode,
    orderings: F,
) -> bool {
    if rm_re != Exact && rm_im != Exact {
        return true;
    }
    let (o_re, o_im) = orderings();
    (rm_re != Exact || o_re == Equal) && (rm_im != Exact || o_im == Equal)
}

// The beta function takes much time and memory if the numbers are so large that its logarithm is
// large, too.
fn complex_beta_part_is_small(x: &BigExponentFloat) -> bool {
    x.get_exponent().is_none_or(|e| *e <= 1000u32)
}

fn complex_beta_argument_is_small(x: &ComplexBigExponentFloat) -> bool {
    complex_beta_part_is_small(&x.real) && complex_beta_part_is_small(&x.imaginary)
}

// The numbers a, b, and a + b are represented exactly by Azurite, so exponents that differ much are
// left to other generators.
fn complex_beta_argument_is_moderate(x: &ComplexBigExponentFloat) -> bool {
    [&x.real, &x.imaginary]
        .into_iter()
        .all(|x| x.get_exponent().is_none_or(|e| *e >= -32i32 && *e <= 32u32))
}

// Both precisions are positive. A rounding mode is `Exact` only if the corresponding part of the
// result of `ComplexFloat::beta_prec_round` is exact.
pub fn complex_float_beta_part_precs_and_rms_gen() -> Generator<(
    ComplexFloat,
    ComplexFloat,
    u64,
    u64,
    RoundingMode,
    RoundingMode,
)> {
    Generator::new(
        &|| {
            Box::new(
                lex_pairs(
                    exhaustive_complex_float_pair_part_precs_gen(),
                    exhaustive_rounding_mode_pairs(),
                )
                .map(|((x, y, prec_re, prec_im), (rm_re, rm_im))| {
                    (x, y, prec_re, prec_im, rm_re, rm_im)
                })
                .filter(|(x, y, prec_re, prec_im, rm_re, rm_im)| {
                    exact_modes_are_valid(*rm_re, *rm_im, || {
                        let (_, o_re, o_im) = x.beta_prec_ref_ref(y, *prec_re, *prec_im);
                        (o_re, o_im)
                    })
                }),
            )
        },
        &|config| {
            Box::new(
                random_complex_float_pair_part_precs_gen(config)
                    .zip(random_rounding_mode_pairs())
                    .map(|((x, y, prec_re, prec_im), (rm_re, rm_im))| {
                        (x, y, prec_re, prec_im, rm_re, rm_im)
                    })
                    .filter(|(x, y, prec_re, prec_im, rm_re, rm_im)| {
                        exact_modes_are_valid(*rm_re, *rm_im, || {
                            let (_, o_re, o_im) = x.beta_prec_ref_ref(y, *prec_re, *prec_im);
                            (o_re, o_im)
                        })
                    }),
            )
        },
        &|config| {
            Box::new(
                special_random_complex_float_pair_part_precs_gen(config)
                    .zip(random_rounding_mode_pairs())
                    .map(|((x, y, prec_re, prec_im), (rm_re, rm_im))| {
                        (x, y, prec_re, prec_im, rm_re, rm_im)
                    })
                    .filter(|(x, y, prec_re, prec_im, rm_re, rm_im)| {
                        exact_modes_are_valid(*rm_re, *rm_im, || {
                            let (_, o_re, o_im) = x.beta_prec_ref_ref(y, *prec_re, *prec_im);
                            (o_re, o_im)
                        })
                    }),
            )
        },
    )
}

// A rounding mode is `Exact` only if the corresponding part of the result of
// `ComplexFloat::beta_round` is exact.
pub fn complex_float_beta_rms_gen()
-> Generator<(ComplexFloat, ComplexFloat, RoundingMode, RoundingMode)> {
    Generator::new(
        &|| {
            Box::new(
                lex_pairs(
                    exhaustive_complex_float_pair_gen(),
                    exhaustive_rounding_mode_pairs(),
                )
                .map(|((x, y), (rm_re, rm_im))| (x, y, rm_re, rm_im))
                .filter(|(x, y, rm_re, rm_im)| {
                    exact_modes_are_valid(*rm_re, *rm_im, || {
                        let (_, o_re, o_im) = x.beta_round_ref_ref(y, Nearest, Nearest);
                        (o_re, o_im)
                    })
                }),
            )
        },
        &|config| {
            Box::new(
                random_complex_float_pair_gen(config)
                    .zip(random_rounding_mode_pairs())
                    .map(|((x, y), (rm_re, rm_im))| (x, y, rm_re, rm_im))
                    .filter(|(x, y, rm_re, rm_im)| {
                        exact_modes_are_valid(*rm_re, *rm_im, || {
                            let (_, o_re, o_im) = x.beta_round_ref_ref(y, Nearest, Nearest);
                            (o_re, o_im)
                        })
                    }),
            )
        },
        &|config| {
            Box::new(
                special_random_complex_float_pair_gen(config)
                    .zip(random_rounding_mode_pairs())
                    .map(|((x, y), (rm_re, rm_im))| (x, y, rm_re, rm_im))
                    .filter(|(x, y, rm_re, rm_im)| {
                        exact_modes_are_valid(*rm_re, *rm_im, || {
                            let (_, o_re, o_im) = x.beta_round_ref_ref(y, Nearest, Nearest);
                            (o_re, o_im)
                        })
                    }),
            )
        },
    )
}

// Both precisions are positive. A rounding mode is `Exact` only if the corresponding part of the
// result of `ComplexFloat::beta_complex_float_gaussian_rational_prec_round` is exact.
pub fn complex_float_gaussian_rational_beta_part_precs_and_rms_gen() -> Generator<(
    ComplexFloat,
    GaussianRational,
    u64,
    u64,
    RoundingMode,
    RoundingMode,
)> {
    Generator::new(
        &|| {
            Box::new(
                lex_pairs(
                    exhaustive_complex_float_gaussian_rational_part_precs_gen(),
                    exhaustive_rounding_mode_pairs(),
                )
                .map(|((x, y, prec_re, prec_im), (rm_re, rm_im))| {
                    (x, y, prec_re, prec_im, rm_re, rm_im)
                })
                .filter(|(x, y, prec_re, prec_im, rm_re, rm_im)| {
                    exact_modes_are_valid(*rm_re, *rm_im, || {
                        let (_, o_re, o_im) = x.beta_complex_float_gaussian_rational_prec_ref_ref(
                            y, *prec_re, *prec_im,
                        );
                        (o_re, o_im)
                    })
                }),
            )
        },
        &|config| {
            Box::new(
                random_complex_float_gaussian_rational_part_precs_gen(config)
                    .zip(random_rounding_mode_pairs())
                    .map(|((x, y, prec_re, prec_im), (rm_re, rm_im))| {
                        (x, y, prec_re, prec_im, rm_re, rm_im)
                    })
                    .filter(|(x, y, prec_re, prec_im, rm_re, rm_im)| {
                        exact_modes_are_valid(*rm_re, *rm_im, || {
                            let (_, o_re, o_im) = x
                                .beta_complex_float_gaussian_rational_prec_ref_ref(
                                    y, *prec_re, *prec_im,
                                );
                            (o_re, o_im)
                        })
                    }),
            )
        },
        &|config| {
            Box::new(
                special_random_complex_float_gaussian_rational_part_precs_gen(config)
                    .zip(random_rounding_mode_pairs())
                    .map(|((x, y, prec_re, prec_im), (rm_re, rm_im))| {
                        (x, y, prec_re, prec_im, rm_re, rm_im)
                    })
                    .filter(|(x, y, prec_re, prec_im, rm_re, rm_im)| {
                        exact_modes_are_valid(*rm_re, *rm_im, || {
                            let (_, o_re, o_im) = x
                                .beta_complex_float_gaussian_rational_prec_ref_ref(
                                    y, *prec_re, *prec_im,
                                );
                            (o_re, o_im)
                        })
                    }),
            )
        },
    )
}

// A rounding mode is `Exact` only if the corresponding part of the result of
// `ComplexFloat::beta_complex_float_gaussian_rational_round` is exact.
pub fn complex_float_gaussian_rational_beta_rms_gen()
-> Generator<(ComplexFloat, GaussianRational, RoundingMode, RoundingMode)> {
    Generator::new(
        &|| {
            Box::new(
                lex_pairs(
                    exhaustive_complex_float_gaussian_rational_pair_gen(),
                    exhaustive_rounding_mode_pairs(),
                )
                .map(|((x, y), (rm_re, rm_im))| (x, y, rm_re, rm_im))
                .filter(|(x, y, rm_re, rm_im)| {
                    exact_modes_are_valid(*rm_re, *rm_im, || {
                        let (_, o_re, o_im) = x.beta_complex_float_gaussian_rational_round_ref_ref(
                            y, Nearest, Nearest,
                        );
                        (o_re, o_im)
                    })
                }),
            )
        },
        &|config| {
            Box::new(
                random_complex_float_gaussian_rational_pair_gen(config)
                    .zip(random_rounding_mode_pairs())
                    .map(|((x, y), (rm_re, rm_im))| (x, y, rm_re, rm_im))
                    .filter(|(x, y, rm_re, rm_im)| {
                        exact_modes_are_valid(*rm_re, *rm_im, || {
                            let (_, o_re, o_im) = x
                                .beta_complex_float_gaussian_rational_round_ref_ref(
                                    y, Nearest, Nearest,
                                );
                            (o_re, o_im)
                        })
                    }),
            )
        },
        &|config| {
            Box::new(
                special_random_complex_float_gaussian_rational_pair_gen(config)
                    .zip(random_rounding_mode_pairs())
                    .map(|((x, y), (rm_re, rm_im))| (x, y, rm_re, rm_im))
                    .filter(|(x, y, rm_re, rm_im)| {
                        exact_modes_are_valid(*rm_re, *rm_im, || {
                            let (_, o_re, o_im) = x
                                .beta_complex_float_gaussian_rational_round_ref_ref(
                                    y, Nearest, Nearest,
                                );
                            (o_re, o_im)
                        })
                    }),
            )
        },
    )
}

// Both precisions are positive. A rounding mode is `Exact` only if the corresponding part of the
// result of `ComplexBigExponentFloat::beta_gaussian_rational_prec_round` is exact.
pub fn gaussian_rational_pair_beta_part_precs_and_rms_gen() -> Generator<(
    GaussianRational,
    GaussianRational,
    u64,
    u64,
    RoundingMode,
    RoundingMode,
)> {
    Generator::new(
        &|| {
            Box::new(
                lex_pairs(
                    exhaustive_gaussian_rational_pair_power_part_precs_gen(),
                    exhaustive_rounding_mode_pairs(),
                )
                .map(|((x, y, prec_re, prec_im), (rm_re, rm_im))| {
                    (x, y, prec_re, prec_im, rm_re, rm_im)
                })
                .filter(|(x, y, prec_re, prec_im, rm_re, rm_im)| {
                    exact_modes_are_valid(*rm_re, *rm_im, || {
                        let (_, o_re, o_im) =
                            ComplexBigExponentFloat::beta_gaussian_rational_prec_ref(
                                x, y, *prec_re, *prec_im,
                            );
                        (o_re, o_im)
                    })
                }),
            )
        },
        &|config| {
            Box::new(
                random_gaussian_rational_pair_power_part_precs_gen(config)
                    .zip(random_rounding_mode_pairs())
                    .map(|((x, y, prec_re, prec_im), (rm_re, rm_im))| {
                        (x, y, prec_re, prec_im, rm_re, rm_im)
                    })
                    .filter(|(x, y, prec_re, prec_im, rm_re, rm_im)| {
                        exact_modes_are_valid(*rm_re, *rm_im, || {
                            let (_, o_re, o_im) =
                                ComplexBigExponentFloat::beta_gaussian_rational_prec_ref(
                                    x, y, *prec_re, *prec_im,
                                );
                            (o_re, o_im)
                        })
                    }),
            )
        },
        &|config| {
            Box::new(
                special_random_gaussian_rational_pair_power_part_precs_gen(config)
                    .zip(random_rounding_mode_pairs())
                    .map(|((x, y, prec_re, prec_im), (rm_re, rm_im))| {
                        (x, y, prec_re, prec_im, rm_re, rm_im)
                    })
                    .filter(|(x, y, prec_re, prec_im, rm_re, rm_im)| {
                        exact_modes_are_valid(*rm_re, *rm_im, || {
                            let (_, o_re, o_im) =
                                ComplexBigExponentFloat::beta_gaussian_rational_prec_ref(
                                    x, y, *prec_re, *prec_im,
                                );
                            (o_re, o_im)
                        })
                    }),
            )
        },
    )
}

// Both precisions are positive. The exponents aren't large in absolute value. A rounding mode is
// `Exact` only if the corresponding part of the result of
// `ComplexBigExponentFloat::beta_prec_round` is exact.
pub fn complex_big_exponent_float_beta_part_precs_and_rms_gen() -> Generator<(
    ComplexBigExponentFloat,
    ComplexBigExponentFloat,
    u64,
    u64,
    RoundingMode,
    RoundingMode,
)> {
    Generator::new(
        &|| {
            Box::new(
                lex_pairs(
                    exhaustive_complex_big_exponent_float_pair_part_precs_gen(),
                    exhaustive_rounding_mode_pairs(),
                )
                .map(|((x, y, prec_re, prec_im), (rm_re, rm_im))| {
                    (x, y, prec_re, prec_im, rm_re, rm_im)
                })
                .filter(|(x, y, prec_re, prec_im, rm_re, rm_im)| {
                    complex_beta_argument_is_moderate(x)
                        && complex_beta_argument_is_moderate(y)
                        && exact_modes_are_valid(*rm_re, *rm_im, || {
                            let (_, o_re, o_im) = x.beta_prec_ref_ref(y, *prec_re, *prec_im);
                            (o_re, o_im)
                        })
                }),
            )
        },
        &|config| {
            Box::new(
                random_complex_big_exponent_float_pair_part_precs_gen(config)
                    .zip(random_rounding_mode_pairs())
                    .map(|((x, y, prec_re, prec_im), (rm_re, rm_im))| {
                        (x, y, prec_re, prec_im, rm_re, rm_im)
                    })
                    .filter(|(x, y, prec_re, prec_im, rm_re, rm_im)| {
                        complex_beta_argument_is_moderate(x)
                            && complex_beta_argument_is_moderate(y)
                            && exact_modes_are_valid(*rm_re, *rm_im, || {
                                let (_, o_re, o_im) = x.beta_prec_ref_ref(y, *prec_re, *prec_im);
                                (o_re, o_im)
                            })
                    }),
            )
        },
        &|config| {
            Box::new(
                special_random_complex_big_exponent_float_pair_part_precs_gen(config)
                    .zip(random_rounding_mode_pairs())
                    .map(|((x, y, prec_re, prec_im), (rm_re, rm_im))| {
                        (x, y, prec_re, prec_im, rm_re, rm_im)
                    })
                    .filter(|(x, y, prec_re, prec_im, rm_re, rm_im)| {
                        complex_beta_argument_is_moderate(x)
                            && complex_beta_argument_is_moderate(y)
                            && exact_modes_are_valid(*rm_re, *rm_im, || {
                                let (_, o_re, o_im) = x.beta_prec_ref_ref(y, *prec_re, *prec_im);
                                (o_re, o_im)
                            })
                    }),
            )
        },
    )
}

// Both precisions are positive. The exponents may be large in absolute value. A rounding mode is
// `Exact` only if the corresponding part of the result of
// `ComplexBigExponentFloat::beta_prec_round` is exact.
pub fn complex_big_exponent_float_beta_part_precs_and_rms_gen_var_1() -> Generator<(
    ComplexBigExponentFloat,
    ComplexBigExponentFloat,
    u64,
    u64,
    RoundingMode,
    RoundingMode,
)> {
    Generator::new(
        &|| {
            Box::new(
                lex_pairs(
                    exhaustive_complex_big_exponent_float_pair_part_precs_gen(),
                    exhaustive_rounding_mode_pairs(),
                )
                .map(|((x, y, prec_re, prec_im), (rm_re, rm_im))| {
                    (x, y, prec_re, prec_im, rm_re, rm_im)
                })
                .filter(|(x, y, prec_re, prec_im, rm_re, rm_im)| {
                    complex_beta_argument_is_small(x)
                        && complex_beta_argument_is_small(y)
                        && exact_modes_are_valid(*rm_re, *rm_im, || {
                            let (_, o_re, o_im) = x.beta_prec_ref_ref(y, *prec_re, *prec_im);
                            (o_re, o_im)
                        })
                }),
            )
        },
        &|config| {
            Box::new(
                random_complex_big_exponent_float_pair_part_precs_gen(config)
                    .zip(random_rounding_mode_pairs())
                    .map(|((x, y, prec_re, prec_im), (rm_re, rm_im))| {
                        (x, y, prec_re, prec_im, rm_re, rm_im)
                    })
                    .filter(|(x, y, prec_re, prec_im, rm_re, rm_im)| {
                        complex_beta_argument_is_small(x)
                            && complex_beta_argument_is_small(y)
                            && exact_modes_are_valid(*rm_re, *rm_im, || {
                                let (_, o_re, o_im) = x.beta_prec_ref_ref(y, *prec_re, *prec_im);
                                (o_re, o_im)
                            })
                    }),
            )
        },
        &|config| {
            Box::new(
                special_random_complex_big_exponent_float_pair_part_precs_gen(config)
                    .zip(random_rounding_mode_pairs())
                    .map(|((x, y, prec_re, prec_im), (rm_re, rm_im))| {
                        (x, y, prec_re, prec_im, rm_re, rm_im)
                    })
                    .filter(|(x, y, prec_re, prec_im, rm_re, rm_im)| {
                        complex_beta_argument_is_small(x)
                            && complex_beta_argument_is_small(y)
                            && exact_modes_are_valid(*rm_re, *rm_im, || {
                                let (_, o_re, o_im) = x.beta_prec_ref_ref(y, *prec_re, *prec_im);
                                (o_re, o_im)
                            })
                    }),
            )
        },
    )
}

// Both precisions are positive. The exponents aren't large in absolute value.
pub fn complex_big_exponent_float_beta_part_precs_gen()
-> Generator<(ComplexBigExponentFloat, ComplexBigExponentFloat, u64, u64)> {
    Generator::new(
        &|| {
            Box::new(
                exhaustive_complex_big_exponent_float_pair_part_precs_gen().filter(
                    |(x, y, _, _)| {
                        complex_beta_argument_is_moderate(x) && complex_beta_argument_is_moderate(y)
                    },
                ),
            )
        },
        &|config| {
            Box::new(
                random_complex_big_exponent_float_pair_part_precs_gen(config).filter(
                    |(x, y, _, _)| {
                        complex_beta_argument_is_moderate(x) && complex_beta_argument_is_moderate(y)
                    },
                ),
            )
        },
        &|config| {
            Box::new(
                special_random_complex_big_exponent_float_pair_part_precs_gen(config).filter(
                    |(x, y, _, _)| {
                        complex_beta_argument_is_moderate(x) && complex_beta_argument_is_moderate(y)
                    },
                ),
            )
        },
    )
}

// Both precisions are positive. The exponents may be large in absolute value.
pub fn complex_big_exponent_float_beta_part_precs_gen_var_1()
-> Generator<(ComplexBigExponentFloat, ComplexBigExponentFloat, u64, u64)> {
    Generator::new(
        &|| {
            Box::new(
                exhaustive_complex_big_exponent_float_pair_part_precs_gen().filter(
                    |(x, y, _, _)| {
                        complex_beta_argument_is_small(x) && complex_beta_argument_is_small(y)
                    },
                ),
            )
        },
        &|config| {
            Box::new(
                random_complex_big_exponent_float_pair_part_precs_gen(config).filter(
                    |(x, y, _, _)| {
                        complex_beta_argument_is_small(x) && complex_beta_argument_is_small(y)
                    },
                ),
            )
        },
        &|config| {
            Box::new(
                special_random_complex_big_exponent_float_pair_part_precs_gen(config).filter(
                    |(x, y, _, _)| {
                        complex_beta_argument_is_small(x) && complex_beta_argument_is_small(y)
                    },
                ),
            )
        },
    )
}

// Both precisions are positive. The exponents aren't large in absolute value. A rounding mode is
// `Exact` only if the corresponding part of the result of
// `ComplexBigExponentFloat::beta_complex_big_exponent_float_gaussian_rational_prec_round` is exact.
pub fn complex_big_exponent_float_gaussian_rational_beta_part_precs_and_rms_gen() -> Generator<(
    ComplexBigExponentFloat,
    GaussianRational,
    u64,
    u64,
    RoundingMode,
    RoundingMode,
)> {
    Generator::new(
        &|| {
            Box::new(
                lex_pairs(
                    exhaustive_complex_big_exponent_float_gaussian_rational_part_precs_gen(),
                    exhaustive_rounding_mode_pairs(),
                )
                .map(|((x, y, prec_re, prec_im), (rm_re, rm_im))| {
                    (x, y, prec_re, prec_im, rm_re, rm_im)
                })
                .filter(|(x, y, prec_re, prec_im, rm_re, rm_im)| {
                    complex_beta_argument_is_moderate(x)
                        && exact_modes_are_valid(*rm_re, *rm_im, || {
                            let (_, o_re, o_im) = x
                                .beta_complex_big_exponent_float_gaussian_rational_prec_ref_ref(
                                    y, *prec_re, *prec_im,
                                );
                            (o_re, o_im)
                        })
                }),
            )
        },
        &|config| {
            Box::new(
                random_complex_big_exponent_float_gaussian_rational_part_precs_gen(config)
                    .zip(random_rounding_mode_pairs())
                    .map(|((x, y, prec_re, prec_im), (rm_re, rm_im))| {
                        (x, y, prec_re, prec_im, rm_re, rm_im)
                    })
                    .filter(|(x, y, prec_re, prec_im, rm_re, rm_im)| {
                        complex_beta_argument_is_moderate(x)
                            && exact_modes_are_valid(*rm_re, *rm_im, || {
                                let (_, o_re, o_im) = x
                                    .beta_complex_big_exponent_float_gaussian_rational_prec_ref_ref(
                                        y, *prec_re, *prec_im,
                                    );
                                (o_re, o_im)
                            })
                    }),
            )
        },
        &|config| {
            Box::new(
                special_random_complex_big_exponent_float_gaussian_rational_part_precs_gen(config)
                    .zip(random_rounding_mode_pairs())
                    .map(|((x, y, prec_re, prec_im), (rm_re, rm_im))| {
                        (x, y, prec_re, prec_im, rm_re, rm_im)
                    })
                    .filter(|(x, y, prec_re, prec_im, rm_re, rm_im)| {
                        complex_beta_argument_is_moderate(x)
                            && exact_modes_are_valid(*rm_re, *rm_im, || {
                                let (_, o_re, o_im) = x
                                    .beta_complex_big_exponent_float_gaussian_rational_prec_ref_ref(
                                        y, *prec_re, *prec_im,
                                    );
                                (o_re, o_im)
                            })
                    }),
            )
        },
    )
}

// Both precisions are positive. The exponents may be large in absolute value. A rounding mode is
// `Exact` only if the corresponding part of the result of
// `ComplexBigExponentFloat::beta_complex_big_exponent_float_gaussian_rational_prec_round` is exact.
pub fn complex_big_exponent_float_gaussian_rational_beta_part_precs_and_rms_gen_var_1()
-> Generator<(
    ComplexBigExponentFloat,
    GaussianRational,
    u64,
    u64,
    RoundingMode,
    RoundingMode,
)> {
    Generator::new(
        &|| {
            Box::new(
                lex_pairs(
                    exhaustive_complex_big_exponent_float_gaussian_rational_part_precs_gen(),
                    exhaustive_rounding_mode_pairs(),
                )
                .map(|((x, y, prec_re, prec_im), (rm_re, rm_im))| {
                    (x, y, prec_re, prec_im, rm_re, rm_im)
                })
                .filter(|(x, y, prec_re, prec_im, rm_re, rm_im)| {
                    complex_beta_argument_is_small(x)
                        && exact_modes_are_valid(*rm_re, *rm_im, || {
                            let (_, o_re, o_im) = x
                                .beta_complex_big_exponent_float_gaussian_rational_prec_ref_ref(
                                    y, *prec_re, *prec_im,
                                );
                            (o_re, o_im)
                        })
                }),
            )
        },
        &|config| {
            Box::new(
                random_complex_big_exponent_float_gaussian_rational_part_precs_gen(config)
                    .zip(random_rounding_mode_pairs())
                    .map(|((x, y, prec_re, prec_im), (rm_re, rm_im))| {
                        (x, y, prec_re, prec_im, rm_re, rm_im)
                    })
                    .filter(|(x, y, prec_re, prec_im, rm_re, rm_im)| {
                        complex_beta_argument_is_small(x)
                            && exact_modes_are_valid(*rm_re, *rm_im, || {
                                let (_, o_re, o_im) = x
                                    .beta_complex_big_exponent_float_gaussian_rational_prec_ref_ref(
                                        y, *prec_re, *prec_im,
                                    );
                                (o_re, o_im)
                            })
                    }),
            )
        },
        &|config| {
            Box::new(
                special_random_complex_big_exponent_float_gaussian_rational_part_precs_gen(config)
                    .zip(random_rounding_mode_pairs())
                    .map(|((x, y, prec_re, prec_im), (rm_re, rm_im))| {
                        (x, y, prec_re, prec_im, rm_re, rm_im)
                    })
                    .filter(|(x, y, prec_re, prec_im, rm_re, rm_im)| {
                        complex_beta_argument_is_small(x)
                            && exact_modes_are_valid(*rm_re, *rm_im, || {
                                let (_, o_re, o_im) = x
                                    .beta_complex_big_exponent_float_gaussian_rational_prec_ref_ref(
                                        y, *prec_re, *prec_im,
                                    );
                                (o_re, o_im)
                            })
                    }),
            )
        },
    )
}

// Both precisions are positive. The exponents aren't large in absolute value.
pub fn complex_big_exponent_float_gaussian_rational_beta_part_precs_gen()
-> Generator<(ComplexBigExponentFloat, GaussianRational, u64, u64)> {
    Generator::new(
        &|| {
            Box::new(
                exhaustive_complex_big_exponent_float_gaussian_rational_part_precs_gen()
                    .filter(|(x, _, _, _)| complex_beta_argument_is_moderate(x)),
            )
        },
        &|config| {
            Box::new(
                random_complex_big_exponent_float_gaussian_rational_part_precs_gen(config)
                    .filter(|(x, _, _, _)| complex_beta_argument_is_moderate(x)),
            )
        },
        &|config| {
            Box::new(
                special_random_complex_big_exponent_float_gaussian_rational_part_precs_gen(config)
                    .filter(|(x, _, _, _)| complex_beta_argument_is_moderate(x)),
            )
        },
    )
}

// Both precisions are positive. The exponents may be large in absolute value.
pub fn complex_big_exponent_float_gaussian_rational_beta_part_precs_gen_var_1()
-> Generator<(ComplexBigExponentFloat, GaussianRational, u64, u64)> {
    Generator::new(
        &|| {
            Box::new(
                exhaustive_complex_big_exponent_float_gaussian_rational_part_precs_gen()
                    .filter(|(x, _, _, _)| complex_beta_argument_is_small(x)),
            )
        },
        &|config| {
            Box::new(
                random_complex_big_exponent_float_gaussian_rational_part_precs_gen(config)
                    .filter(|(x, _, _, _)| complex_beta_argument_is_small(x)),
            )
        },
        &|config| {
            Box::new(
                special_random_complex_big_exponent_float_gaussian_rational_part_precs_gen(config)
                    .filter(|(x, _, _, _)| complex_beta_argument_is_small(x)),
            )
        },
    )
}

// -- inputs of the logarithm of the beta function --

// Valid inputs to `Float::ln_abs_beta_prec_round`, where the precision is small.
pub fn float_float_ln_beta_prec_and_rm_gen() -> Generator<(Float, Float, u64, RoundingMode)> {
    Generator::new(
        &|| {
            Box::new(
                exhaustive_with_rounding_modes(Box::new(
                    exhaustive_float_float_unsigned_triple_gen_var_1(),
                ))
                .map(|((x, y, prec), rm)| (x, y, prec, rm))
                .filter(|(x, y, prec, rm)| {
                    *rm != Exact || x.ln_abs_beta_prec_ref_ref(y, *prec).2 == Equal
                }),
            )
        },
        &|config| {
            Box::new(
                random_with_rounding_modes(Box::new(random_float_float_unsigned_triple_gen_var_1(
                    config,
                )))
                .map(|((x, y, prec), rm)| (x, y, prec, rm))
                .filter(|(x, y, prec, rm)| {
                    *rm != Exact || x.ln_abs_beta_prec_ref_ref(y, *prec).2 == Equal
                }),
            )
        },
        &|config| {
            Box::new(
                random_with_rounding_modes(Box::new(
                    special_random_float_float_unsigned_triple_gen_var_1(config),
                ))
                .map(|((x, y, prec), rm)| (x, y, prec, rm))
                .filter(|(x, y, prec, rm)| {
                    *rm != Exact || x.ln_abs_beta_prec_ref_ref(y, *prec).2 == Equal
                }),
            )
        },
    )
}

// Like `float_float_ln_beta_prec_and_rm_gen`, but the `Float`s are extreme.
pub fn float_float_ln_beta_prec_and_rm_gen_var_1() -> Generator<(Float, Float, u64, RoundingMode)> {
    Generator::new(
        &|| {
            Box::new(
                exhaustive_with_rounding_modes(Box::new(
                    exhaustive_float_float_unsigned_triple_gen_var_2(),
                ))
                .map(|((x, y, prec), rm)| (x, y, prec, rm))
                .filter(|(x, y, prec, rm)| {
                    *rm != Exact || x.ln_abs_beta_prec_ref_ref(y, *prec).2 == Equal
                }),
            )
        },
        &|config| {
            Box::new(
                random_with_rounding_modes(Box::new(random_float_float_unsigned_triple_gen_var_2(
                    config,
                )))
                .map(|((x, y, prec), rm)| (x, y, prec, rm))
                .filter(|(x, y, prec, rm)| {
                    *rm != Exact || x.ln_abs_beta_prec_ref_ref(y, *prec).2 == Equal
                }),
            )
        },
        &|config| {
            Box::new(
                random_with_rounding_modes(Box::new(
                    special_random_float_float_unsigned_triple_gen_var_2(config),
                ))
                .map(|((x, y, prec), rm)| (x, y, prec, rm))
                .filter(|(x, y, prec, rm)| {
                    *rm != Exact || x.ln_abs_beta_prec_ref_ref(y, *prec).2 == Equal
                }),
            )
        },
    )
}

// Valid inputs to `Float::ln_abs_beta_round`.
pub fn float_float_ln_beta_rm_gen() -> Generator<(Float, Float, RoundingMode)> {
    Generator::new(
        &|| {
            Box::new(
                exhaustive_with_rounding_modes(Box::new(exhaustive_float_pair_gen()))
                    .map(|((x, y), rm)| (x, y, rm))
                    .filter(|(x, y, rm)| {
                        *rm != Exact || x.ln_abs_beta_round_ref_ref(y, Nearest).2 == Equal
                    }),
            )
        },
        &|config| {
            Box::new(
                random_with_rounding_modes(Box::new(random_float_pair_gen(config)))
                    .map(|((x, y), rm)| (x, y, rm))
                    .filter(|(x, y, rm)| {
                        *rm != Exact || x.ln_abs_beta_round_ref_ref(y, Nearest).2 == Equal
                    }),
            )
        },
        &|config| {
            Box::new(
                random_with_rounding_modes(Box::new(special_random_float_pair_gen(config)))
                    .map(|((x, y), rm)| (x, y, rm))
                    .filter(|(x, y, rm)| {
                        *rm != Exact || x.ln_abs_beta_round_ref_ref(y, Nearest).2 == Equal
                    }),
            )
        },
    )
}

// Like `float_float_ln_beta_rm_gen`, but the `Float`s are extreme.
pub fn float_float_ln_beta_rm_gen_var_1() -> Generator<(Float, Float, RoundingMode)> {
    Generator::new(
        &|| {
            Box::new(
                exhaustive_with_rounding_modes(Box::new(exhaustive_float_pair_gen_var_10()))
                    .map(|((x, y), rm)| (x, y, rm))
                    .filter(|(x, y, rm)| {
                        *rm != Exact || x.ln_abs_beta_round_ref_ref(y, Nearest).2 == Equal
                    }),
            )
        },
        &|config| {
            Box::new(
                random_with_rounding_modes(Box::new(random_float_pair_gen_var_10(config)))
                    .map(|((x, y), rm)| (x, y, rm))
                    .filter(|(x, y, rm)| {
                        *rm != Exact || x.ln_abs_beta_round_ref_ref(y, Nearest).2 == Equal
                    }),
            )
        },
        &|config| {
            Box::new(
                random_with_rounding_modes(Box::new(special_random_float_pair_gen_var_10(config)))
                    .map(|((x, y), rm)| (x, y, rm))
                    .filter(|(x, y, rm)| {
                        *rm != Exact || x.ln_abs_beta_round_ref_ref(y, Nearest).2 == Equal
                    }),
            )
        },
    )
}

// Valid inputs to `Float::ln_abs_beta_float_rational_prec_round`, where the precision is small.
pub fn float_rational_ln_beta_prec_and_rm_gen() -> Generator<(Float, Rational, u64, RoundingMode)> {
    Generator::new(
        &|| {
            Box::new(
                exhaustive_with_rounding_modes(Box::new(
                    exhaustive_float_rational_unsigned_triple_gen_var_1(),
                ))
                .map(|((x, y, prec), rm)| (x, y, prec, rm))
                .filter(|(x, y, prec, rm)| {
                    *rm != Exact || x.ln_abs_beta_float_rational_prec_ref_ref(y, *prec).2 == Equal
                }),
            )
        },
        &|config| {
            Box::new(
                random_with_rounding_modes(Box::new(
                    random_float_rational_unsigned_triple_gen_var_1(config),
                ))
                .map(|((x, y, prec), rm)| (x, y, prec, rm))
                .filter(|(x, y, prec, rm)| {
                    *rm != Exact || x.ln_abs_beta_float_rational_prec_ref_ref(y, *prec).2 == Equal
                }),
            )
        },
        &|config| {
            Box::new(
                random_with_rounding_modes(Box::new(
                    special_random_float_rational_unsigned_triple_gen_var_1(config),
                ))
                .map(|((x, y, prec), rm)| (x, y, prec, rm))
                .filter(|(x, y, prec, rm)| {
                    *rm != Exact || x.ln_abs_beta_float_rational_prec_ref_ref(y, *prec).2 == Equal
                }),
            )
        },
    )
}

// Like `float_rational_beta_prec_and_rm_gen`, but the `Float` is extreme.
pub fn float_rational_ln_beta_prec_and_rm_gen_var_1()
-> Generator<(Float, Rational, u64, RoundingMode)> {
    Generator::new(
        &|| {
            Box::new(
                exhaustive_with_rounding_modes(Box::new(
                    exhaustive_float_rational_unsigned_triple_gen_var_2(),
                ))
                .map(|((x, y, prec), rm)| (x, y, prec, rm))
                .filter(|(x, y, prec, rm)| {
                    *rm != Exact || x.ln_abs_beta_float_rational_prec_ref_ref(y, *prec).2 == Equal
                }),
            )
        },
        &|config| {
            Box::new(
                random_with_rounding_modes(Box::new(
                    random_float_rational_unsigned_triple_gen_var_2(config),
                ))
                .map(|((x, y, prec), rm)| (x, y, prec, rm))
                .filter(|(x, y, prec, rm)| {
                    *rm != Exact || x.ln_abs_beta_float_rational_prec_ref_ref(y, *prec).2 == Equal
                }),
            )
        },
        &|config| {
            Box::new(
                random_with_rounding_modes(Box::new(
                    special_random_float_rational_unsigned_triple_gen_var_2(config),
                ))
                .map(|((x, y, prec), rm)| (x, y, prec, rm))
                .filter(|(x, y, prec, rm)| {
                    *rm != Exact || x.ln_abs_beta_float_rational_prec_ref_ref(y, *prec).2 == Equal
                }),
            )
        },
    )
}

// Valid inputs to `Float::ln_abs_beta_float_rational_round`.
pub fn float_rational_ln_beta_rm_gen() -> Generator<(Float, Rational, RoundingMode)> {
    Generator::new(
        &|| {
            Box::new(
                exhaustive_with_rounding_modes(Box::new(exhaustive_float_rational_pair_gen()))
                    .map(|((x, y), rm)| (x, y, rm))
                    .filter(|(x, y, rm)| {
                        *rm != Exact
                            || x.ln_abs_beta_float_rational_round_ref_ref(y, Nearest).2 == Equal
                    }),
            )
        },
        &|config| {
            Box::new(
                random_with_rounding_modes(Box::new(random_float_rational_pair_gen(config)))
                    .map(|((x, y), rm)| (x, y, rm))
                    .filter(|(x, y, rm)| {
                        *rm != Exact
                            || x.ln_abs_beta_float_rational_round_ref_ref(y, Nearest).2 == Equal
                    }),
            )
        },
        &|config| {
            Box::new(
                random_with_rounding_modes(Box::new(special_random_float_rational_pair_gen(
                    config,
                )))
                .map(|((x, y), rm)| (x, y, rm))
                .filter(|(x, y, rm)| {
                    *rm != Exact
                        || x.ln_abs_beta_float_rational_round_ref_ref(y, Nearest).2 == Equal
                }),
            )
        },
    )
}

// Valid inputs to `Float::ln_abs_beta_rational_prec_round`, where the precision is small.
pub fn rational_rational_ln_beta_prec_and_rm_gen()
-> Generator<(Rational, Rational, u64, RoundingMode)> {
    Generator::new(
        &|| {
            Box::new(
                exhaustive_with_rounding_modes(Box::new(
                    exhaustive_rational_rational_primitive_int_triple_gen_var_1(),
                ))
                .map(|((x, y, prec), rm)| (x, y, prec, rm))
                .filter(|(x, y, prec, rm)| {
                    *rm != Exact || Float::ln_abs_beta_rational_prec_ref_ref(x, y, *prec).2 == Equal
                }),
            )
        },
        &|config| {
            Box::new(
                random_with_rounding_modes(Box::new(
                    random_rational_rational_unsigned_triple_gen_var_2(config),
                ))
                .map(|((x, y, prec), rm)| (x, y, prec, rm))
                .filter(|(x, y, prec, rm)| {
                    *rm != Exact || Float::ln_abs_beta_rational_prec_ref_ref(x, y, *prec).2 == Equal
                }),
            )
        },
        &|config| {
            Box::new(
                random_with_rounding_modes(Box::new(
                    special_random_rational_rational_unsigned_triple_gen_var_2(config),
                ))
                .map(|((x, y, prec), rm)| (x, y, prec, rm))
                .filter(|(x, y, prec, rm)| {
                    *rm != Exact || Float::ln_abs_beta_rational_prec_ref_ref(x, y, *prec).2 == Equal
                }),
            )
        },
    )
}

// Valid inputs to `BigExponentFloat::ln_abs_beta_big_exponent_float_rational_prec_round`, where the
// precision is small.
pub fn big_exponent_float_rational_ln_beta_prec_and_rm_gen()
-> Generator<(BigExponentFloat, Rational, u64, RoundingMode)> {
    Generator::new(
        &|| {
            Box::new(
                exhaustive_with_rounding_modes(Box::new(
                    exhaustive_big_exponent_float_rational_unsigned_triple_gen_var_1(),
                ))
                .map(|((x, y, prec), rm)| (x, y, prec, rm))
                .filter(|(x, y, prec, rm)| {
                    *rm != Exact
                        || x.ln_abs_beta_big_exponent_float_rational_prec_ref_ref(y, *prec)
                            .2
                            == Equal
                }),
            )
        },
        &|config| {
            Box::new(
                random_with_rounding_modes(Box::new(
                    random_big_exponent_float_rational_unsigned_triple_gen_var_1(config),
                ))
                .map(|((x, y, prec), rm)| (x, y, prec, rm))
                .filter(|(x, y, prec, rm)| {
                    *rm != Exact
                        || x.ln_abs_beta_big_exponent_float_rational_prec_ref_ref(y, *prec)
                            .2
                            == Equal
                }),
            )
        },
        &|config| {
            Box::new(
                random_with_rounding_modes(Box::new(
                    special_random_big_exponent_float_rational_unsigned_triple_gen_var_1(config),
                ))
                .map(|((x, y, prec), rm)| (x, y, prec, rm))
                .filter(|(x, y, prec, rm)| {
                    *rm != Exact
                        || x.ln_abs_beta_big_exponent_float_rational_prec_ref_ref(y, *prec)
                            .2
                            == Equal
                }),
            )
        },
    )
}

// Valid inputs to `BigExponentFloat::ln_abs_beta_prec_round`, where the precision is small, and at
// least one of the exponents is not very large.
pub fn big_exponent_float_pair_ln_beta_prec_and_rm_gen()
-> Generator<(BigExponentFloat, BigExponentFloat, u64, RoundingMode)> {
    Generator::new(
        &|| {
            Box::new(
                exhaustive_with_rounding_modes(Box::new(
                    exhaustive_big_exponent_float_big_exponent_float_unsigned_triple_gen_var_1(),
                ))
                .map(|((x, y, prec), rm)| (x, y, prec, rm))
                .filter(|(x, y, prec, rm)| {
                    beta_arguments_are_small(x, y)
                        && (*rm != Exact || x.ln_abs_beta_prec_ref_ref(y, *prec).2 == Equal)
                }),
            )
        },
        &|config| {
            Box::new(
                random_with_rounding_modes(Box::new(
                    random_big_exponent_float_big_exponent_float_unsigned_triple_gen_var_1(config),
                ))
                .map(|((x, y, prec), rm)| (x, y, prec, rm))
                .filter(|(x, y, prec, rm)| {
                    beta_arguments_are_small(x, y)
                        && (*rm != Exact || x.ln_abs_beta_prec_ref_ref(y, *prec).2 == Equal)
                }),
            )
        },
        &|config| {
            Box::new(
                random_with_rounding_modes(Box::new(
                    special_random_big_exponent_float_big_exponent_float_unsigned_triple_gen_var_1(
                        config,
                    ),
                ))
                .map(|((x, y, prec), rm)| (x, y, prec, rm))
                .filter(|(x, y, prec, rm)| {
                    beta_arguments_are_small(x, y)
                        && (*rm != Exact || x.ln_abs_beta_prec_ref_ref(y, *prec).2 == Equal)
                }),
            )
        },
    )
}

// Both precisions are positive. A rounding mode is `Exact` only if the corresponding part of the
// result of `ComplexFloat::ln_beta_prec_round` is exact.
pub fn complex_float_ln_beta_part_precs_and_rms_gen() -> Generator<(
    ComplexFloat,
    ComplexFloat,
    u64,
    u64,
    RoundingMode,
    RoundingMode,
)> {
    Generator::new(
        &|| {
            Box::new(
                lex_pairs(
                    exhaustive_complex_float_pair_part_precs_gen(),
                    exhaustive_rounding_mode_pairs(),
                )
                .map(|((x, y, prec_re, prec_im), (rm_re, rm_im))| {
                    (x, y, prec_re, prec_im, rm_re, rm_im)
                })
                .filter(|(x, y, prec_re, prec_im, rm_re, rm_im)| {
                    exact_modes_are_valid(*rm_re, *rm_im, || {
                        let (_, o_re, o_im) = x.ln_beta_prec_ref_ref(y, *prec_re, *prec_im);
                        (o_re, o_im)
                    })
                }),
            )
        },
        &|config| {
            Box::new(
                random_complex_float_pair_part_precs_gen(config)
                    .zip(random_rounding_mode_pairs())
                    .map(|((x, y, prec_re, prec_im), (rm_re, rm_im))| {
                        (x, y, prec_re, prec_im, rm_re, rm_im)
                    })
                    .filter(|(x, y, prec_re, prec_im, rm_re, rm_im)| {
                        exact_modes_are_valid(*rm_re, *rm_im, || {
                            let (_, o_re, o_im) = x.ln_beta_prec_ref_ref(y, *prec_re, *prec_im);
                            (o_re, o_im)
                        })
                    }),
            )
        },
        &|config| {
            Box::new(
                special_random_complex_float_pair_part_precs_gen(config)
                    .zip(random_rounding_mode_pairs())
                    .map(|((x, y, prec_re, prec_im), (rm_re, rm_im))| {
                        (x, y, prec_re, prec_im, rm_re, rm_im)
                    })
                    .filter(|(x, y, prec_re, prec_im, rm_re, rm_im)| {
                        exact_modes_are_valid(*rm_re, *rm_im, || {
                            let (_, o_re, o_im) = x.ln_beta_prec_ref_ref(y, *prec_re, *prec_im);
                            (o_re, o_im)
                        })
                    }),
            )
        },
    )
}

// A rounding mode is `Exact` only if the corresponding part of the result of
// `ComplexFloat::ln_beta_round` is exact.
pub fn complex_float_ln_beta_rms_gen()
-> Generator<(ComplexFloat, ComplexFloat, RoundingMode, RoundingMode)> {
    Generator::new(
        &|| {
            Box::new(
                lex_pairs(
                    exhaustive_complex_float_pair_gen(),
                    exhaustive_rounding_mode_pairs(),
                )
                .map(|((x, y), (rm_re, rm_im))| (x, y, rm_re, rm_im))
                .filter(|(x, y, rm_re, rm_im)| {
                    exact_modes_are_valid(*rm_re, *rm_im, || {
                        let (_, o_re, o_im) = x.ln_beta_round_ref_ref(y, Nearest, Nearest);
                        (o_re, o_im)
                    })
                }),
            )
        },
        &|config| {
            Box::new(
                random_complex_float_pair_gen(config)
                    .zip(random_rounding_mode_pairs())
                    .map(|((x, y), (rm_re, rm_im))| (x, y, rm_re, rm_im))
                    .filter(|(x, y, rm_re, rm_im)| {
                        exact_modes_are_valid(*rm_re, *rm_im, || {
                            let (_, o_re, o_im) = x.ln_beta_round_ref_ref(y, Nearest, Nearest);
                            (o_re, o_im)
                        })
                    }),
            )
        },
        &|config| {
            Box::new(
                special_random_complex_float_pair_gen(config)
                    .zip(random_rounding_mode_pairs())
                    .map(|((x, y), (rm_re, rm_im))| (x, y, rm_re, rm_im))
                    .filter(|(x, y, rm_re, rm_im)| {
                        exact_modes_are_valid(*rm_re, *rm_im, || {
                            let (_, o_re, o_im) = x.ln_beta_round_ref_ref(y, Nearest, Nearest);
                            (o_re, o_im)
                        })
                    }),
            )
        },
    )
}

// Both precisions are positive. A rounding mode is `Exact` only if the corresponding part of the
// result of `ComplexFloat::ln_beta_complex_float_gaussian_rational_prec_round` is exact.
pub fn complex_float_gaussian_rational_ln_beta_part_precs_and_rms_gen() -> Generator<(
    ComplexFloat,
    GaussianRational,
    u64,
    u64,
    RoundingMode,
    RoundingMode,
)> {
    Generator::new(
        &|| {
            Box::new(
                lex_pairs(
                    exhaustive_complex_float_gaussian_rational_part_precs_gen(),
                    exhaustive_rounding_mode_pairs(),
                )
                .map(|((x, y, prec_re, prec_im), (rm_re, rm_im))| {
                    (x, y, prec_re, prec_im, rm_re, rm_im)
                })
                .filter(|(x, y, prec_re, prec_im, rm_re, rm_im)| {
                    exact_modes_are_valid(*rm_re, *rm_im, || {
                        let (_, o_re, o_im) = x
                            .ln_beta_complex_float_gaussian_rational_prec_ref_ref(
                                y, *prec_re, *prec_im,
                            );
                        (o_re, o_im)
                    })
                }),
            )
        },
        &|config| {
            Box::new(
                random_complex_float_gaussian_rational_part_precs_gen(config)
                    .zip(random_rounding_mode_pairs())
                    .map(|((x, y, prec_re, prec_im), (rm_re, rm_im))| {
                        (x, y, prec_re, prec_im, rm_re, rm_im)
                    })
                    .filter(|(x, y, prec_re, prec_im, rm_re, rm_im)| {
                        exact_modes_are_valid(*rm_re, *rm_im, || {
                            let (_, o_re, o_im) = x
                                .ln_beta_complex_float_gaussian_rational_prec_ref_ref(
                                    y, *prec_re, *prec_im,
                                );
                            (o_re, o_im)
                        })
                    }),
            )
        },
        &|config| {
            Box::new(
                special_random_complex_float_gaussian_rational_part_precs_gen(config)
                    .zip(random_rounding_mode_pairs())
                    .map(|((x, y, prec_re, prec_im), (rm_re, rm_im))| {
                        (x, y, prec_re, prec_im, rm_re, rm_im)
                    })
                    .filter(|(x, y, prec_re, prec_im, rm_re, rm_im)| {
                        exact_modes_are_valid(*rm_re, *rm_im, || {
                            let (_, o_re, o_im) = x
                                .ln_beta_complex_float_gaussian_rational_prec_ref_ref(
                                    y, *prec_re, *prec_im,
                                );
                            (o_re, o_im)
                        })
                    }),
            )
        },
    )
}

// A rounding mode is `Exact` only if the corresponding part of the result of
// `ComplexFloat::ln_beta_complex_float_gaussian_rational_round` is exact.
pub fn complex_float_gaussian_rational_ln_beta_rms_gen()
-> Generator<(ComplexFloat, GaussianRational, RoundingMode, RoundingMode)> {
    Generator::new(
        &|| {
            Box::new(
                lex_pairs(
                    exhaustive_complex_float_gaussian_rational_pair_gen(),
                    exhaustive_rounding_mode_pairs(),
                )
                .map(|((x, y), (rm_re, rm_im))| (x, y, rm_re, rm_im))
                .filter(|(x, y, rm_re, rm_im)| {
                    exact_modes_are_valid(*rm_re, *rm_im, || {
                        let (_, o_re, o_im) = x
                            .ln_beta_complex_float_gaussian_rational_round_ref_ref(
                                y, Nearest, Nearest,
                            );
                        (o_re, o_im)
                    })
                }),
            )
        },
        &|config| {
            Box::new(
                random_complex_float_gaussian_rational_pair_gen(config)
                    .zip(random_rounding_mode_pairs())
                    .map(|((x, y), (rm_re, rm_im))| (x, y, rm_re, rm_im))
                    .filter(|(x, y, rm_re, rm_im)| {
                        exact_modes_are_valid(*rm_re, *rm_im, || {
                            let (_, o_re, o_im) = x
                                .ln_beta_complex_float_gaussian_rational_round_ref_ref(
                                    y, Nearest, Nearest,
                                );
                            (o_re, o_im)
                        })
                    }),
            )
        },
        &|config| {
            Box::new(
                special_random_complex_float_gaussian_rational_pair_gen(config)
                    .zip(random_rounding_mode_pairs())
                    .map(|((x, y), (rm_re, rm_im))| (x, y, rm_re, rm_im))
                    .filter(|(x, y, rm_re, rm_im)| {
                        exact_modes_are_valid(*rm_re, *rm_im, || {
                            let (_, o_re, o_im) = x
                                .ln_beta_complex_float_gaussian_rational_round_ref_ref(
                                    y, Nearest, Nearest,
                                );
                            (o_re, o_im)
                        })
                    }),
            )
        },
    )
}

// Both precisions are positive. A rounding mode is `Exact` only if the corresponding part of the
// result of `ComplexBigExponentFloat::ln_beta_gaussian_rational_prec_round` is exact.
pub fn gaussian_rational_pair_ln_beta_part_precs_and_rms_gen() -> Generator<(
    GaussianRational,
    GaussianRational,
    u64,
    u64,
    RoundingMode,
    RoundingMode,
)> {
    Generator::new(
        &|| {
            Box::new(
                lex_pairs(
                    exhaustive_gaussian_rational_pair_power_part_precs_gen(),
                    exhaustive_rounding_mode_pairs(),
                )
                .map(|((x, y, prec_re, prec_im), (rm_re, rm_im))| {
                    (x, y, prec_re, prec_im, rm_re, rm_im)
                })
                .filter(|(x, y, prec_re, prec_im, rm_re, rm_im)| {
                    exact_modes_are_valid(*rm_re, *rm_im, || {
                        let (_, o_re, o_im) =
                            ComplexBigExponentFloat::ln_beta_gaussian_rational_prec_ref(
                                x, y, *prec_re, *prec_im,
                            );
                        (o_re, o_im)
                    })
                }),
            )
        },
        &|config| {
            Box::new(
                random_gaussian_rational_pair_power_part_precs_gen(config)
                    .zip(random_rounding_mode_pairs())
                    .map(|((x, y, prec_re, prec_im), (rm_re, rm_im))| {
                        (x, y, prec_re, prec_im, rm_re, rm_im)
                    })
                    .filter(|(x, y, prec_re, prec_im, rm_re, rm_im)| {
                        exact_modes_are_valid(*rm_re, *rm_im, || {
                            let (_, o_re, o_im) =
                                ComplexBigExponentFloat::ln_beta_gaussian_rational_prec_ref(
                                    x, y, *prec_re, *prec_im,
                                );
                            (o_re, o_im)
                        })
                    }),
            )
        },
        &|config| {
            Box::new(
                special_random_gaussian_rational_pair_power_part_precs_gen(config)
                    .zip(random_rounding_mode_pairs())
                    .map(|((x, y, prec_re, prec_im), (rm_re, rm_im))| {
                        (x, y, prec_re, prec_im, rm_re, rm_im)
                    })
                    .filter(|(x, y, prec_re, prec_im, rm_re, rm_im)| {
                        exact_modes_are_valid(*rm_re, *rm_im, || {
                            let (_, o_re, o_im) =
                                ComplexBigExponentFloat::ln_beta_gaussian_rational_prec_ref(
                                    x, y, *prec_re, *prec_im,
                                );
                            (o_re, o_im)
                        })
                    }),
            )
        },
    )
}

// Both precisions are positive. The exponents aren't large in absolute value. A rounding mode is
// `Exact` only if the corresponding part of the result of
// `ComplexBigExponentFloat::ln_beta_prec_round` is exact.
pub fn complex_big_exponent_float_ln_beta_part_precs_and_rms_gen() -> Generator<(
    ComplexBigExponentFloat,
    ComplexBigExponentFloat,
    u64,
    u64,
    RoundingMode,
    RoundingMode,
)> {
    Generator::new(
        &|| {
            Box::new(
                lex_pairs(
                    exhaustive_complex_big_exponent_float_pair_part_precs_gen(),
                    exhaustive_rounding_mode_pairs(),
                )
                .map(|((x, y, prec_re, prec_im), (rm_re, rm_im))| {
                    (x, y, prec_re, prec_im, rm_re, rm_im)
                })
                .filter(|(x, y, prec_re, prec_im, rm_re, rm_im)| {
                    complex_beta_argument_is_moderate(x)
                        && complex_beta_argument_is_moderate(y)
                        && exact_modes_are_valid(*rm_re, *rm_im, || {
                            let (_, o_re, o_im) = x.ln_beta_prec_ref_ref(y, *prec_re, *prec_im);
                            (o_re, o_im)
                        })
                }),
            )
        },
        &|config| {
            Box::new(
                random_complex_big_exponent_float_pair_part_precs_gen(config)
                    .zip(random_rounding_mode_pairs())
                    .map(|((x, y, prec_re, prec_im), (rm_re, rm_im))| {
                        (x, y, prec_re, prec_im, rm_re, rm_im)
                    })
                    .filter(|(x, y, prec_re, prec_im, rm_re, rm_im)| {
                        complex_beta_argument_is_moderate(x)
                            && complex_beta_argument_is_moderate(y)
                            && exact_modes_are_valid(*rm_re, *rm_im, || {
                                let (_, o_re, o_im) = x.ln_beta_prec_ref_ref(y, *prec_re, *prec_im);
                                (o_re, o_im)
                            })
                    }),
            )
        },
        &|config| {
            Box::new(
                special_random_complex_big_exponent_float_pair_part_precs_gen(config)
                    .zip(random_rounding_mode_pairs())
                    .map(|((x, y, prec_re, prec_im), (rm_re, rm_im))| {
                        (x, y, prec_re, prec_im, rm_re, rm_im)
                    })
                    .filter(|(x, y, prec_re, prec_im, rm_re, rm_im)| {
                        complex_beta_argument_is_moderate(x)
                            && complex_beta_argument_is_moderate(y)
                            && exact_modes_are_valid(*rm_re, *rm_im, || {
                                let (_, o_re, o_im) = x.ln_beta_prec_ref_ref(y, *prec_re, *prec_im);
                                (o_re, o_im)
                            })
                    }),
            )
        },
    )
}

// Both precisions are positive. The exponents aren't large in absolute value.
pub fn complex_big_exponent_float_ln_beta_part_precs_gen()
-> Generator<(ComplexBigExponentFloat, ComplexBigExponentFloat, u64, u64)> {
    Generator::new(
        &|| {
            Box::new(
                exhaustive_complex_big_exponent_float_pair_part_precs_gen().filter(
                    |(x, y, _, _)| {
                        complex_beta_argument_is_moderate(x) && complex_beta_argument_is_moderate(y)
                    },
                ),
            )
        },
        &|config| {
            Box::new(
                random_complex_big_exponent_float_pair_part_precs_gen(config).filter(
                    |(x, y, _, _)| {
                        complex_beta_argument_is_moderate(x) && complex_beta_argument_is_moderate(y)
                    },
                ),
            )
        },
        &|config| {
            Box::new(
                special_random_complex_big_exponent_float_pair_part_precs_gen(config).filter(
                    |(x, y, _, _)| {
                        complex_beta_argument_is_moderate(x) && complex_beta_argument_is_moderate(y)
                    },
                ),
            )
        },
    )
}

// Both precisions are positive. The exponents aren't large in absolute value. A rounding mode is
// `Exact` only if the corresponding part of the result of
// `ComplexBigExponentFloat::ln_beta_complex_big_exponent_float_gaussian_rational_prec_round` is
// exact.
pub fn complex_big_exponent_float_gaussian_rational_ln_beta_part_precs_and_rms_gen() -> Generator<(
    ComplexBigExponentFloat,
    GaussianRational,
    u64,
    u64,
    RoundingMode,
    RoundingMode,
)> {
    Generator::new(
        &|| {
            Box::new(
                lex_pairs(
                    exhaustive_complex_big_exponent_float_gaussian_rational_part_precs_gen(),
                    exhaustive_rounding_mode_pairs(),
                )
                .map(|((x, y, prec_re, prec_im), (rm_re, rm_im))| {
                    (x, y, prec_re, prec_im, rm_re, rm_im)
                })
                .filter(|(x, y, prec_re, prec_im, rm_re, rm_im)| {
                    complex_beta_argument_is_moderate(x)
                        && exact_modes_are_valid(*rm_re, *rm_im, || {
                            let (_, o_re, o_im) = x
                                .ln_beta_complex_big_exponent_float_gaussian_rational_prec_ref_ref(
                                    y, *prec_re, *prec_im,
                                );
                            (o_re, o_im)
                        })
                }),
            )
        },
        &|config| {
            Box::new(
                random_complex_big_exponent_float_gaussian_rational_part_precs_gen(config)
                    .zip(random_rounding_mode_pairs())
                    .map(|((x, y, prec_re, prec_im), (rm_re, rm_im))| {
                        (x, y, prec_re, prec_im, rm_re, rm_im)
                    })
                    .filter(|(x, y, prec_re, prec_im, rm_re, rm_im)| {
                        complex_beta_argument_is_moderate(x)
                            && exact_modes_are_valid(*rm_re, *rm_im, || {
                                let (_, o_re, o_im) = x
                                    .ln_beta_complex_big_exponent_float_gaussian_rational_prec_ref_ref(
                                        y, *prec_re, *prec_im,
                                    );
                                (o_re, o_im)
                            })
                    }),
            )
        },
        &|config| {
            Box::new(
                special_random_complex_big_exponent_float_gaussian_rational_part_precs_gen(config)
                    .zip(random_rounding_mode_pairs())
                    .map(|((x, y, prec_re, prec_im), (rm_re, rm_im))| {
                        (x, y, prec_re, prec_im, rm_re, rm_im)
                    })
                    .filter(|(x, y, prec_re, prec_im, rm_re, rm_im)| {
                        complex_beta_argument_is_moderate(x)
                            && exact_modes_are_valid(*rm_re, *rm_im, || {
                                let (_, o_re, o_im) = x
                                    .ln_beta_complex_big_exponent_float_gaussian_rational_prec_ref_ref(
                                        y, *prec_re, *prec_im,
                                    );
                                (o_re, o_im)
                            })
                    }),
            )
        },
    )
}

// Both precisions are positive. The exponents aren't large in absolute value.
pub fn complex_big_exponent_float_gaussian_rational_ln_beta_part_precs_gen()
-> Generator<(ComplexBigExponentFloat, GaussianRational, u64, u64)> {
    Generator::new(
        &|| {
            Box::new(
                exhaustive_complex_big_exponent_float_gaussian_rational_part_precs_gen()
                    .filter(|(x, _, _, _)| complex_beta_argument_is_moderate(x)),
            )
        },
        &|config| {
            Box::new(
                random_complex_big_exponent_float_gaussian_rational_part_precs_gen(config)
                    .filter(|(x, _, _, _)| complex_beta_argument_is_moderate(x)),
            )
        },
        &|config| {
            Box::new(
                special_random_complex_big_exponent_float_gaussian_rational_part_precs_gen(config)
                    .filter(|(x, _, _, _)| complex_beta_argument_is_moderate(x)),
            )
        },
    )
}

// Both precisions are positive. The exponents may be very large in absolute value. A rounding mode
// is `Exact` only if the corresponding part of the result of
// `ComplexBigExponentFloat::ln_beta_prec_round` is exact.
pub fn complex_big_exponent_float_ln_beta_part_precs_and_rms_gen_var_1() -> Generator<(
    ComplexBigExponentFloat,
    ComplexBigExponentFloat,
    u64,
    u64,
    RoundingMode,
    RoundingMode,
)> {
    Generator::new(
        &|| {
            Box::new(
                lex_pairs(
                    exhaustive_complex_big_exponent_float_pair_part_precs_gen(),
                    exhaustive_rounding_mode_pairs(),
                )
                .map(|((x, y, prec_re, prec_im), (rm_re, rm_im))| {
                    (x, y, prec_re, prec_im, rm_re, rm_im)
                })
                .filter(|(x, y, prec_re, prec_im, rm_re, rm_im)| {
                    exact_modes_are_valid(*rm_re, *rm_im, || {
                        let (_, o_re, o_im) = x.ln_beta_prec_ref_ref(y, *prec_re, *prec_im);
                        (o_re, o_im)
                    })
                }),
            )
        },
        &|config| {
            Box::new(
                random_complex_big_exponent_float_pair_part_precs_gen(config)
                    .zip(random_rounding_mode_pairs())
                    .map(|((x, y, prec_re, prec_im), (rm_re, rm_im))| {
                        (x, y, prec_re, prec_im, rm_re, rm_im)
                    })
                    .filter(|(x, y, prec_re, prec_im, rm_re, rm_im)| {
                        exact_modes_are_valid(*rm_re, *rm_im, || {
                            let (_, o_re, o_im) = x.ln_beta_prec_ref_ref(y, *prec_re, *prec_im);
                            (o_re, o_im)
                        })
                    }),
            )
        },
        &|config| {
            Box::new(
                special_random_complex_big_exponent_float_pair_part_precs_gen(config)
                    .zip(random_rounding_mode_pairs())
                    .map(|((x, y, prec_re, prec_im), (rm_re, rm_im))| {
                        (x, y, prec_re, prec_im, rm_re, rm_im)
                    })
                    .filter(|(x, y, prec_re, prec_im, rm_re, rm_im)| {
                        exact_modes_are_valid(*rm_re, *rm_im, || {
                            let (_, o_re, o_im) = x.ln_beta_prec_ref_ref(y, *prec_re, *prec_im);
                            (o_re, o_im)
                        })
                    }),
            )
        },
    )
}

// Both precisions are positive. The exponents may be very large in absolute value. A rounding mode
// is `Exact` only if the corresponding part of the result of
// `ComplexBigExponentFloat::ln_beta_complex_big_exponent_float_gaussian_rational_prec_round` is
// exact.
pub fn complex_big_exponent_float_gaussian_rational_ln_beta_part_precs_and_rms_gen_var_1()
-> Generator<(
    ComplexBigExponentFloat,
    GaussianRational,
    u64,
    u64,
    RoundingMode,
    RoundingMode,
)> {
    Generator::new(
        &|| {
            Box::new(
                lex_pairs(
                    exhaustive_complex_big_exponent_float_gaussian_rational_part_precs_gen(),
                    exhaustive_rounding_mode_pairs(),
                )
                .map(|((x, y, prec_re, prec_im), (rm_re, rm_im))| {
                    (x, y, prec_re, prec_im, rm_re, rm_im)
                })
                .filter(|(x, y, prec_re, prec_im, rm_re, rm_im)| {
                    exact_modes_are_valid(*rm_re, *rm_im, || {
                        let (_, o_re, o_im) = x
                            .ln_beta_complex_big_exponent_float_gaussian_rational_prec_ref_ref(
                                y, *prec_re, *prec_im,
                            );
                        (o_re, o_im)
                    })
                }),
            )
        },
        &|config| {
            Box::new(
                random_complex_big_exponent_float_gaussian_rational_part_precs_gen(config)
                    .zip(random_rounding_mode_pairs())
                    .map(|((x, y, prec_re, prec_im), (rm_re, rm_im))| {
                        (x, y, prec_re, prec_im, rm_re, rm_im)
                    })
                    .filter(|(x, y, prec_re, prec_im, rm_re, rm_im)| {
                        exact_modes_are_valid(*rm_re, *rm_im, || {
                            let (_, o_re, o_im) = x
                                .ln_beta_complex_big_exponent_float_gaussian_rational_prec_ref_ref(
                                    y, *prec_re, *prec_im,
                                );
                            (o_re, o_im)
                        })
                    }),
            )
        },
        &|config| {
            Box::new(
                special_random_complex_big_exponent_float_gaussian_rational_part_precs_gen(config)
                    .zip(random_rounding_mode_pairs())
                    .map(|((x, y, prec_re, prec_im), (rm_re, rm_im))| {
                        (x, y, prec_re, prec_im, rm_re, rm_im)
                    })
                    .filter(|(x, y, prec_re, prec_im, rm_re, rm_im)| {
                        exact_modes_are_valid(*rm_re, *rm_im, || {
                            let (_, o_re, o_im) = x
                                .ln_beta_complex_big_exponent_float_gaussian_rational_prec_ref_ref(
                                    y, *prec_re, *prec_im,
                                );
                            (o_re, o_im)
                        })
                    }),
            )
        },
    )
}

// -- inputs of the generalized Pochhammer symbol --

// All valid inputs to `Float::generalized_pochhammer_prec_round`, where the precision is small.
pub fn float_float_generalized_pochhammer_prec_and_rm_gen()
-> Generator<(Float, Float, u64, RoundingMode)> {
    Generator::new(
        &|| {
            Box::new(
                exhaustive_with_rounding_modes(Box::new(
                    exhaustive_float_float_unsigned_triple_gen_var_1(),
                ))
                .map(|((x, y, prec), rm)| (x, y, prec, rm))
                .filter(|(x, y, prec, rm)| {
                    *rm != Exact || x.generalized_pochhammer_prec_ref_ref(y, *prec).1 == Equal
                }),
            )
        },
        &|config| {
            Box::new(
                random_with_rounding_modes(Box::new(random_float_float_unsigned_triple_gen_var_1(
                    config,
                )))
                .map(|((x, y, prec), rm)| (x, y, prec, rm))
                .filter(|(x, y, prec, rm)| {
                    *rm != Exact || x.generalized_pochhammer_prec_ref_ref(y, *prec).1 == Equal
                }),
            )
        },
        &|config| {
            Box::new(
                random_with_rounding_modes(Box::new(
                    special_random_float_float_unsigned_triple_gen_var_1(config),
                ))
                .map(|((x, y, prec), rm)| (x, y, prec, rm))
                .filter(|(x, y, prec, rm)| {
                    *rm != Exact || x.generalized_pochhammer_prec_ref_ref(y, *prec).1 == Equal
                }),
            )
        },
    )
}

// Like `float_float_generalized_pochhammer_prec_and_rm_gen`, but the `Float`s are extreme.
pub fn float_float_generalized_pochhammer_prec_and_rm_gen_var_1()
-> Generator<(Float, Float, u64, RoundingMode)> {
    Generator::new(
        &|| {
            Box::new(
                exhaustive_with_rounding_modes(Box::new(
                    exhaustive_float_float_unsigned_triple_gen_var_2(),
                ))
                .map(|((x, y, prec), rm)| (x, y, prec, rm))
                .filter(|(x, y, prec, rm)| {
                    *rm != Exact || x.generalized_pochhammer_prec_ref_ref(y, *prec).1 == Equal
                }),
            )
        },
        &|config| {
            Box::new(
                random_with_rounding_modes(Box::new(random_float_float_unsigned_triple_gen_var_2(
                    config,
                )))
                .map(|((x, y, prec), rm)| (x, y, prec, rm))
                .filter(|(x, y, prec, rm)| {
                    *rm != Exact || x.generalized_pochhammer_prec_ref_ref(y, *prec).1 == Equal
                }),
            )
        },
        &|config| {
            Box::new(
                random_with_rounding_modes(Box::new(
                    special_random_float_float_unsigned_triple_gen_var_2(config),
                ))
                .map(|((x, y, prec), rm)| (x, y, prec, rm))
                .filter(|(x, y, prec, rm)| {
                    *rm != Exact || x.generalized_pochhammer_prec_ref_ref(y, *prec).1 == Equal
                }),
            )
        },
    )
}

// All valid inputs to `Float::generalized_pochhammer_round`.
pub fn float_float_generalized_pochhammer_rm_gen() -> Generator<(Float, Float, RoundingMode)> {
    Generator::new(
        &|| {
            Box::new(
                exhaustive_with_rounding_modes(Box::new(exhaustive_float_pair_gen()))
                    .map(|((x, y), rm)| (x, y, rm))
                    .filter(|(x, y, rm)| {
                        *rm != Exact
                            || x.generalized_pochhammer_round_ref_ref(y, Nearest).1 == Equal
                    }),
            )
        },
        &|config| {
            Box::new(
                random_with_rounding_modes(Box::new(random_float_pair_gen(config)))
                    .map(|((x, y), rm)| (x, y, rm))
                    .filter(|(x, y, rm)| {
                        *rm != Exact
                            || x.generalized_pochhammer_round_ref_ref(y, Nearest).1 == Equal
                    }),
            )
        },
        &|config| {
            Box::new(
                random_with_rounding_modes(Box::new(special_random_float_pair_gen(config)))
                    .map(|((x, y), rm)| (x, y, rm))
                    .filter(|(x, y, rm)| {
                        *rm != Exact
                            || x.generalized_pochhammer_round_ref_ref(y, Nearest).1 == Equal
                    }),
            )
        },
    )
}

// Like `float_float_generalized_pochhammer_rm_gen`, but the `Float`s are extreme.
pub fn float_float_generalized_pochhammer_rm_gen_var_1() -> Generator<(Float, Float, RoundingMode)>
{
    Generator::new(
        &|| {
            Box::new(
                exhaustive_with_rounding_modes(Box::new(exhaustive_float_pair_gen_var_10()))
                    .map(|((x, y), rm)| (x, y, rm))
                    .filter(|(x, y, rm)| {
                        *rm != Exact
                            || x.generalized_pochhammer_round_ref_ref(y, Nearest).1 == Equal
                    }),
            )
        },
        &|config| {
            Box::new(
                random_with_rounding_modes(Box::new(random_float_pair_gen_var_10(config)))
                    .map(|((x, y), rm)| (x, y, rm))
                    .filter(|(x, y, rm)| {
                        *rm != Exact
                            || x.generalized_pochhammer_round_ref_ref(y, Nearest).1 == Equal
                    }),
            )
        },
        &|config| {
            Box::new(
                random_with_rounding_modes(Box::new(special_random_float_pair_gen_var_10(config)))
                    .map(|((x, y), rm)| (x, y, rm))
                    .filter(|(x, y, rm)| {
                        *rm != Exact
                            || x.generalized_pochhammer_round_ref_ref(y, Nearest).1 == Equal
                    }),
            )
        },
    )
}

// All valid inputs to `Float::generalized_pochhammer_rational_prec_round`, where the precision is
// small.
pub fn rational_rational_generalized_pochhammer_prec_and_rm_gen()
-> Generator<(Rational, Rational, u64, RoundingMode)> {
    Generator::new(
        &|| {
            Box::new(
                exhaustive_with_rounding_modes(Box::new(
                    exhaustive_rational_rational_primitive_int_triple_gen_var_1(),
                ))
                .map(|((x, y, prec), rm)| (x, y, prec, rm))
                .filter(|(x, y, prec, rm)| {
                    *rm != Exact
                        || Float::generalized_pochhammer_rational_prec_ref_ref(x, y, *prec).1
                            == Equal
                }),
            )
        },
        &|config| {
            Box::new(
                random_with_rounding_modes(Box::new(
                    random_rational_rational_unsigned_triple_gen_var_2(config),
                ))
                .map(|((x, y, prec), rm)| (x, y, prec, rm))
                .filter(|(x, y, prec, rm)| {
                    *rm != Exact
                        || Float::generalized_pochhammer_rational_prec_ref_ref(x, y, *prec).1
                            == Equal
                }),
            )
        },
        &|config| {
            Box::new(
                random_with_rounding_modes(Box::new(
                    special_random_rational_rational_unsigned_triple_gen_var_2(config),
                ))
                .map(|((x, y, prec), rm)| (x, y, prec, rm))
                .filter(|(x, y, prec, rm)| {
                    *rm != Exact
                        || Float::generalized_pochhammer_rational_prec_ref_ref(x, y, *prec).1
                            == Equal
                }),
            )
        },
    )
}

// The generalized Pochhammer symbol (x)_y takes much time and memory if y has a very large
// exponent.
fn generalized_pochhammer_y_is_small(y: &BigExponentFloat) -> bool {
    y.get_exponent().is_none_or(|e| *e <= 1000u32)
}

// All valid inputs to `BigExponentFloat::generalized_pochhammer_prec_round`, where the precision is
// small, and the exponent of the second number is not very large.
pub fn big_exponent_float_pair_generalized_pochhammer_prec_and_rm_gen()
-> Generator<(BigExponentFloat, BigExponentFloat, u64, RoundingMode)> {
    Generator::new(
        &|| {
            Box::new(
                exhaustive_with_rounding_modes(Box::new(
                    exhaustive_big_exponent_float_big_exponent_float_unsigned_triple_gen_var_1(),
                ))
                .map(|((x, y, prec), rm)| (x, y, prec, rm))
                .filter(|(x, y, prec, rm)| {
                    generalized_pochhammer_y_is_small(y)
                        && (*rm != Exact
                            || x.generalized_pochhammer_prec_ref_ref(y, *prec).1 == Equal)
                }),
            )
        },
        &|config| {
            Box::new(
                random_with_rounding_modes(Box::new(
                    random_big_exponent_float_big_exponent_float_unsigned_triple_gen_var_1(config),
                ))
                .map(|((x, y, prec), rm)| (x, y, prec, rm))
                .filter(|(x, y, prec, rm)| {
                    generalized_pochhammer_y_is_small(y)
                        && (*rm != Exact
                            || x.generalized_pochhammer_prec_ref_ref(y, *prec).1 == Equal)
                }),
            )
        },
        &|config| {
            Box::new(
                random_with_rounding_modes(Box::new(
                    special_random_big_exponent_float_big_exponent_float_unsigned_triple_gen_var_1(
                        config,
                    ),
                ))
                .map(|((x, y, prec), rm)| (x, y, prec, rm))
                .filter(|(x, y, prec, rm)| {
                    generalized_pochhammer_y_is_small(y)
                        && (*rm != Exact
                            || x.generalized_pochhammer_prec_ref_ref(y, *prec).1 == Equal)
                }),
            )
        },
    )
}

// All `(BigExponentFloat, BigExponentFloat, u64)` where the `u64` is positive and small, and the
// exponent of the second number is not very large.
pub fn big_exponent_float_pair_generalized_pochhammer_prec_gen()
-> Generator<(BigExponentFloat, BigExponentFloat, u64)> {
    Generator::new(
        &|| {
            Box::new(
                exhaustive_big_exponent_float_big_exponent_float_unsigned_triple_gen_var_1()
                    .filter(|(_, y, _)| generalized_pochhammer_y_is_small(y)),
            )
        },
        &|config| {
            Box::new(
                random_big_exponent_float_big_exponent_float_unsigned_triple_gen_var_1(config)
                    .filter(|(_, y, _)| generalized_pochhammer_y_is_small(y)),
            )
        },
        &|config| {
            Box::new(
                special_random_big_exponent_float_big_exponent_float_unsigned_triple_gen_var_1(
                    config,
                )
                .filter(|(_, y, _)| generalized_pochhammer_y_is_small(y)),
            )
        },
    )
}

// -- inputs of the polygamma functions --

// All valid inputs to `Float::polygamma_prec_round`, where the `Natural` is usually small
pub fn float_natural_polygamma_prec_and_rm_gen() -> Generator<(Float, Natural, u64, RoundingMode)> {
    Generator::new(
        &|| {
            Box::new(
                exhaustive_with_rounding_modes(exhaustive_with_precs(exhaustive_with_naturals(
                    exhaustive_float_gen(),
                )))
                .map(|((x, n, prec), rm)| (x, n, prec, rm))
                .filter(|(x, n, prec, rm)| {
                    *rm != Exact || x.polygamma_prec_ref_ref(n, *prec).1 == Equal
                }),
            )
        },
        &|config| {
            Box::new(
                random_with_rounding_modes(random_with_precs(
                    random_with_naturals(random_float_gen(config), config),
                    config,
                ))
                .map(|((x, n, prec), rm)| (x, n, prec, rm))
                .filter(|(x, n, prec, rm)| {
                    *rm != Exact || x.polygamma_prec_ref_ref(n, *prec).1 == Equal
                }),
            )
        },
        &|config| {
            Box::new(
                random_with_rounding_modes(random_with_precs(
                    special_random_with_naturals(special_random_float_gen(config), config),
                    config,
                ))
                .map(|((x, n, prec), rm)| (x, n, prec, rm))
                .filter(|(x, n, prec, rm)| {
                    *rm != Exact || x.polygamma_prec_ref_ref(n, *prec).1 == Equal
                }),
            )
        },
    )
}

// All valid inputs to `Float::polygamma_round`, where the `Natural` is usually small
pub fn float_natural_polygamma_rm_gen() -> Generator<(Float, Natural, RoundingMode)> {
    Generator::new(
        &|| {
            Box::new(
                exhaustive_with_rounding_modes(exhaustive_with_naturals(exhaustive_float_gen()))
                    .map(|((x, n), rm)| (x, n, rm))
                    .filter(|(x, n, rm)| {
                        *rm != Exact || x.polygamma_round_ref_ref(n, Nearest).1 == Equal
                    }),
            )
        },
        &|config| {
            Box::new(
                random_with_rounding_modes(random_with_naturals(random_float_gen(config), config))
                    .map(|((x, n), rm)| (x, n, rm))
                    .filter(|(x, n, rm)| {
                        *rm != Exact || x.polygamma_round_ref_ref(n, Nearest).1 == Equal
                    }),
            )
        },
        &|config| {
            Box::new(
                random_with_rounding_modes(special_random_with_naturals(
                    special_random_float_gen(config),
                    config,
                ))
                .map(|((x, n), rm)| (x, n, rm))
                .filter(|(x, n, rm)| {
                    *rm != Exact || x.polygamma_round_ref_ref(n, Nearest).1 == Equal
                }),
            )
        },
    )
}

// All valid inputs to `Float::polygamma_prec_round`, where the `Natural` is usually small and the
// `Float` is extreme
pub fn float_natural_polygamma_prec_and_rm_gen_var_1()
-> Generator<(Float, Natural, u64, RoundingMode)> {
    Generator::new(
        &|| {
            Box::new(
                exhaustive_with_rounding_modes(exhaustive_with_precs(exhaustive_with_naturals(
                    exhaustive_float_gen_var_12(),
                )))
                .map(|((x, n, prec), rm)| (x, n, prec, rm))
                .filter(|(x, n, prec, rm)| {
                    *rm != Exact || x.polygamma_prec_ref_ref(n, *prec).1 == Equal
                }),
            )
        },
        &|config| {
            Box::new(
                random_with_rounding_modes(random_with_precs(
                    random_with_naturals(random_float_gen_var_12(config), config),
                    config,
                ))
                .map(|((x, n, prec), rm)| (x, n, prec, rm))
                .filter(|(x, n, prec, rm)| {
                    *rm != Exact || x.polygamma_prec_ref_ref(n, *prec).1 == Equal
                }),
            )
        },
        &|config| {
            Box::new(
                random_with_rounding_modes(random_with_precs(
                    special_random_with_naturals(special_random_float_gen_var_12(config), config),
                    config,
                ))
                .map(|((x, n, prec), rm)| (x, n, prec, rm))
                .filter(|(x, n, prec, rm)| {
                    *rm != Exact || x.polygamma_prec_ref_ref(n, *prec).1 == Equal
                }),
            )
        },
    )
}

// All valid inputs to `Float::polygamma_round`, where the `Natural` is usually small and the
// `Float` is extreme
pub fn float_natural_polygamma_rm_gen_var_1() -> Generator<(Float, Natural, RoundingMode)> {
    Generator::new(
        &|| {
            Box::new(
                exhaustive_with_rounding_modes(exhaustive_with_naturals(
                    exhaustive_float_gen_var_12(),
                ))
                .map(|((x, n), rm)| (x, n, rm))
                .filter(|(x, n, rm)| {
                    *rm != Exact || x.polygamma_round_ref_ref(n, Nearest).1 == Equal
                }),
            )
        },
        &|config| {
            Box::new(
                random_with_rounding_modes(random_with_naturals(
                    random_float_gen_var_12(config),
                    config,
                ))
                .map(|((x, n), rm)| (x, n, rm))
                .filter(|(x, n, rm)| {
                    *rm != Exact || x.polygamma_round_ref_ref(n, Nearest).1 == Equal
                }),
            )
        },
        &|config| {
            Box::new(
                random_with_rounding_modes(special_random_with_naturals(
                    special_random_float_gen_var_12(config),
                    config,
                ))
                .map(|((x, n), rm)| (x, n, rm))
                .filter(|(x, n, rm)| {
                    *rm != Exact || x.polygamma_round_ref_ref(n, Nearest).1 == Equal
                }),
            )
        },
    )
}

// All valid inputs to `BigExponentFloat::polygamma_prec_round`, where the `Natural` is usually
// small
pub fn big_exponent_float_natural_polygamma_prec_and_rm_gen()
-> Generator<(BigExponentFloat, Natural, u64, RoundingMode)> {
    Generator::new(
        &|| {
            Box::new(
                exhaustive_with_rounding_modes(exhaustive_with_precs(exhaustive_with_naturals(
                    exhaustive_big_exponent_float_gen(),
                )))
                .map(|((x, n, prec), rm)| (x, n, prec, rm))
                .filter(|(x, n, prec, rm)| {
                    *rm != Exact || x.polygamma_prec_ref_ref(n, *prec).1 == Equal
                }),
            )
        },
        &|config| {
            Box::new(
                random_with_rounding_modes(random_with_precs(
                    random_with_naturals(random_big_exponent_float_gen(config), config),
                    config,
                ))
                .map(|((x, n, prec), rm)| (x, n, prec, rm))
                .filter(|(x, n, prec, rm)| {
                    *rm != Exact || x.polygamma_prec_ref_ref(n, *prec).1 == Equal
                }),
            )
        },
        &|config| {
            Box::new(
                random_with_rounding_modes(random_with_precs(
                    special_random_with_naturals(
                        special_random_big_exponent_float_gen(config),
                        config,
                    ),
                    config,
                ))
                .map(|((x, n, prec), rm)| (x, n, prec, rm))
                .filter(|(x, n, prec, rm)| {
                    *rm != Exact || x.polygamma_prec_ref_ref(n, *prec).1 == Equal
                }),
            )
        },
    )
}

// All valid inputs to `Float::polygamma_rational_prec_round`, where the `Natural` is usually small
pub fn rational_natural_polygamma_prec_and_rm_gen()
-> Generator<(Rational, Natural, u64, RoundingMode)> {
    Generator::new(
        &|| {
            Box::new(
                exhaustive_with_rounding_modes(exhaustive_with_precs(exhaustive_with_naturals(
                    exhaustive_rational_gen(),
                )))
                .map(|((x, n, prec), rm)| (x, n, prec, rm))
                .filter(|(x, n, prec, rm)| {
                    *rm != Exact || Float::polygamma_rational_prec_ref_ref(x, n, *prec).1 == Equal
                }),
            )
        },
        &|config| {
            Box::new(
                random_with_rounding_modes(random_with_precs(
                    random_with_naturals(random_rational_gen(config), config),
                    config,
                ))
                .map(|((x, n, prec), rm)| (x, n, prec, rm))
                .filter(|(x, n, prec, rm)| {
                    *rm != Exact || Float::polygamma_rational_prec_ref_ref(x, n, *prec).1 == Equal
                }),
            )
        },
        &|config| {
            Box::new(
                random_with_rounding_modes(random_with_precs(
                    special_random_with_naturals(special_random_rational_gen(config), config),
                    config,
                ))
                .map(|((x, n, prec), rm)| (x, n, prec, rm))
                .filter(|(x, n, prec, rm)| {
                    *rm != Exact || Float::polygamma_rational_prec_ref_ref(x, n, *prec).1 == Equal
                }),
            )
        },
    )
}
