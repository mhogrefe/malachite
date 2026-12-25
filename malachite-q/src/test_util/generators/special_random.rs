// Copyright © 2026 Mikhail Hogrefe
//
// This file is part of Malachite.
//
// Malachite is free software: you can redistribute it and/or modify it under the terms of the GNU
// Lesser General Public License (LGPL) as published by the Free Software Foundation; either version
// 3 of the License, or (at your option) any later version. See <https://www.gnu.org/licenses/>.

use crate::Rational;
use crate::gaussian_rational::GaussianRational;
use crate::gaussian_rational::random::{
    striped_random_gaussian_rationals, striped_random_imaginary_gaussian_rationals,
    striped_random_real_gaussian_rationals,
};
use crate::rational::random::{
    RandomRationalsFromDoubleAndSign, striped_random_negative_rationals,
    striped_random_non_negative_rationals, striped_random_nonzero_rationals,
    striped_random_positive_rationals, striped_random_rationals,
};
use crate::rational_matrix::RationalMatrix;
use crate::rational_matrix::random::{
    striped_random_rational_matrices, striped_random_rational_square_matrices,
};
use crate::rational_polynomial::RationalPolynomial;
use crate::rational_polynomial::random::{
    striped_random_rational_polynomials, striped_random_rational_polynomials_min_degree,
};
use crate::rational_vector::RationalVector;
use crate::rational_vector::random::{
    striped_random_rational_vectors, striped_random_rational_vectors_with_dimension,
};
use crate::test_util::extra_variadic::{
    random_ordered_unique_triples, random_quadruples, random_quadruples_from_single,
    random_quadruples_xxxy, random_quadruples_xxyz, random_triples, random_triples_from_single,
    random_triples_xxy, random_triples_xyy,
};
use crate::test_util::generators::{rational_matrix_positions, round_to_multiple_rational_filter};
use core::iter::repeat_with;
use malachite_base::bools::random::random_bools;
use malachite_base::matrix::Matrix;
use malachite_base::num::arithmetic::traits::{IsPowerOf2, Square};
use malachite_base::num::basic::floats::PrimitiveFloat;
use malachite_base::num::basic::integers::PrimitiveInt;
use malachite_base::num::basic::signeds::PrimitiveSigned;
use malachite_base::num::basic::traits::{One, Two, Zero};
use malachite_base::num::basic::unsigneds::PrimitiveUnsigned;
use malachite_base::num::comparison::traits::PartialOrdAbs;
use malachite_base::num::conversion::string::options::ToSciOptions;
use malachite_base::num::conversion::string::options::random::random_to_sci_options;
use malachite_base::num::conversion::traits::{ConvertibleFrom, ExactFrom, IsInteger, ToSci};
use malachite_base::num::linear_algebra::traits::DeterminantSign;
use malachite_base::num::logic::traits::SignificantBits;
use malachite_base::num::random::VariableRangeGenerator;
use malachite_base::num::random::geometric::{
    geometric_random_nonzero_signeds, geometric_random_positive_unsigneds,
    geometric_random_signeds, geometric_random_unsigned_inclusive_range,
    geometric_random_unsigneds,
};
use malachite_base::num::random::striped::{
    striped_random_signeds, striped_random_unsigned_inclusive_range, striped_random_unsigneds,
};
use malachite_base::num::random::{
    random_finite_primitive_floats, random_nonzero_finite_primitive_floats,
    random_primitive_floats, random_primitive_ints, random_signed_inclusive_range,
    random_unsigned_inclusive_range,
};
use malachite_base::polynomial::Polynomial;
use malachite_base::polynomial::arithmetic::traits::{ComposePowerOfX, MulPowerOfX};
use malachite_base::random::EXAMPLE_SEED;
use malachite_base::rounding_modes::RoundingMode::{self, *};
use malachite_base::rounding_modes::random::random_rounding_modes;
use malachite_base::test_util::generators::common::{GenConfig, It};
use malachite_base::test_util::generators::random::random_window_bounds;
use malachite_base::test_util::generators::square_matrix_positions;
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
use malachite_base::vecs::random::random_vecs;
use malachite_base::vector::Vector;
use malachite_nz::gaussian_integer::GaussianInteger;
use malachite_nz::gaussian_integer::random::striped_random_gaussian_integers;
use malachite_nz::integer::Integer;
use malachite_nz::integer::random::striped_random_integers;
use malachite_nz::integer_matrix::IntegerMatrix;
use malachite_nz::integer_matrix::random::striped_random_integer_matrices;
use malachite_nz::integer_polynomial::IntegerPolynomial;
use malachite_nz::integer_polynomial::random::{
    striped_random_integer_polynomials, striped_random_integer_polynomials_min_degree,
};
use malachite_nz::integer_vector::IntegerVector;
use malachite_nz::integer_vector::random::striped_random_integer_vectors;
use malachite_nz::natural::Natural;
use malachite_nz::natural::random::{
    striped_random_natural_range_to_infinity, striped_random_naturals,
    striped_random_positive_naturals,
};
use malachite_nz::natural_matrix::NaturalMatrix;
use malachite_nz::natural_matrix::random::striped_random_natural_matrices;
use malachite_nz::natural_polynomial::NaturalPolynomial;
use malachite_nz::natural_polynomial::random::striped_random_natural_polynomials;
use malachite_nz::natural_vector::NaturalVector;
use malachite_nz::natural_vector::random::striped_random_natural_vectors;
use malachite_nz::test_util::generators::random::random_gmp_format_strings;
use num::BigRational;
use std::cmp::Ordering::*;
use std::ops::Shr;

// -- GaussianRational --

pub fn special_random_gaussian_rational_gen(config: &GenConfig) -> It<GaussianRational> {
    Box::new(striped_random_gaussian_rationals(
        EXAMPLE_SEED,
        config.get_or("mean_stripe_n", 32),
        config.get_or("mean_stripe_d", 1),
        config.get_or("mean_bits_n", 64),
        config.get_or("mean_bits_d", 1),
    ))
}

pub fn special_random_gaussian_rational_pair_gen(
    config: &GenConfig,
) -> It<(GaussianRational, GaussianRational)> {
    Box::new(random_pairs_from_single(striped_random_gaussian_rationals(
        EXAMPLE_SEED,
        config.get_or("mean_stripe_n", 32),
        config.get_or("mean_stripe_d", 1),
        config.get_or("mean_bits_n", 64),
        config.get_or("mean_bits_d", 1),
    )))
}

pub fn special_random_gaussian_rational_pair_gen_var_1(
    config: &GenConfig,
) -> It<(GaussianRational, GaussianRational)> {
    Box::new(random_pairs(
        EXAMPLE_SEED,
        &|seed| {
            striped_random_gaussian_rationals(
                seed,
                config.get_or("mean_stripe_n", 32),
                config.get_or("mean_stripe_d", 1),
                config.get_or("mean_bits_n", 64),
                config.get_or("mean_bits_d", 1),
            )
        },
        &|seed| {
            striped_random_gaussian_rationals(
                seed,
                config.get_or("mean_stripe_n", 32),
                config.get_or("mean_stripe_d", 1),
                config.get_or("mean_bits_n", 64),
                config.get_or("mean_bits_d", 1),
            )
            .filter(|x| *x != 0u32)
        },
    ))
}

pub fn special_random_gaussian_rational_triple_gen(
    config: &GenConfig,
) -> It<(GaussianRational, GaussianRational, GaussianRational)> {
    Box::new(random_triples_from_single(
        striped_random_gaussian_rationals(
            EXAMPLE_SEED,
            config.get_or("mean_stripe_n", 32),
            config.get_or("mean_stripe_d", 1),
            config.get_or("mean_bits_n", 64),
            config.get_or("mean_bits_d", 1),
        ),
    ))
}

pub fn special_random_gaussian_rational_quadruple_gen(
    config: &GenConfig,
) -> It<(
    GaussianRational,
    GaussianRational,
    GaussianRational,
    GaussianRational,
)> {
    Box::new(random_quadruples_from_single(
        striped_random_gaussian_rationals(
            EXAMPLE_SEED,
            config.get_or("mean_stripe_n", 32),
            config.get_or("mean_stripe_d", 1),
            config.get_or("mean_bits_n", 64),
            config.get_or("mean_bits_d", 1),
        ),
    ))
}

// Purely real `GaussianRational`s.
pub fn special_random_gaussian_rational_gen_var_1(config: &GenConfig) -> It<GaussianRational> {
    Box::new(striped_random_real_gaussian_rationals(
        EXAMPLE_SEED,
        config.get_or("mean_stripe_n", 32),
        config.get_or("mean_stripe_d", 1),
        config.get_or("mean_bits_n", 64),
        config.get_or("mean_bits_d", 1),
    ))
}

// Purely imaginary `GaussianRational`s.
pub fn special_random_gaussian_rational_gen_var_2(config: &GenConfig) -> It<GaussianRational> {
    Box::new(striped_random_imaginary_gaussian_rationals(
        EXAMPLE_SEED,
        config.get_or("mean_stripe_n", 32),
        config.get_or("mean_stripe_d", 1),
        config.get_or("mean_bits_n", 64),
        config.get_or("mean_bits_d", 1),
    ))
}

pub fn special_random_gaussian_rational_gen_var_3(config: &GenConfig) -> It<GaussianRational> {
    Box::new(
        striped_random_gaussian_rationals(
            EXAMPLE_SEED,
            config.get_or("mean_stripe_n", 32),
            config.get_or("mean_stripe_d", 1),
            config.get_or("mean_bits_n", 64),
            config.get_or("mean_bits_d", 1),
        )
        .filter(|x| *x != 0u32),
    )
}

pub fn special_random_gaussian_rational_gen_var_4(config: &GenConfig) -> It<GaussianRational> {
    Box::new(
        striped_random_gaussian_rationals(
            EXAMPLE_SEED,
            config.get_or("mean_stripe_n", 32),
            config.get_or("mean_stripe_d", 1),
            config.get_or("mean_bits_n", 64),
            config.get_or("mean_bits_d", 1),
        )
        .map(Square::square),
    )
}

// -- (GaussianRational, GaussianInteger) --

pub fn special_random_gaussian_rational_gaussian_integer_pair_gen(
    config: &GenConfig,
) -> It<(GaussianRational, GaussianInteger)> {
    Box::new(random_pairs(
        EXAMPLE_SEED,
        &|seed| {
            striped_random_gaussian_rationals(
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
        },
    ))
}

// -- (GaussianRational, Integer) --

pub fn special_random_gaussian_rational_integer_pair_gen(
    config: &GenConfig,
) -> It<(GaussianRational, Integer)> {
    Box::new(random_pairs(
        EXAMPLE_SEED,
        &|seed| {
            striped_random_gaussian_rationals(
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

// -- (GaussianRational, Natural) --

pub fn special_random_gaussian_rational_natural_pair_gen(
    config: &GenConfig,
) -> It<(GaussianRational, Natural)> {
    Box::new(random_pairs(
        EXAMPLE_SEED,
        &|seed| {
            striped_random_gaussian_rationals(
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

// -- (GaussianRational, PrimitiveFloat) --

pub fn special_random_gaussian_rational_primitive_float_pair_gen<T: PrimitiveFloat>(
    config: &GenConfig,
) -> It<(GaussianRational, T)> {
    Box::new(random_pairs(
        EXAMPLE_SEED,
        &|seed| {
            striped_random_gaussian_rationals(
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

// -- (GaussianRational, PrimitiveSigned) --

pub fn special_random_gaussian_rational_signed_pair_gen<T: PrimitiveSigned>(
    config: &GenConfig,
) -> It<(GaussianRational, T)> {
    Box::new(random_pairs(
        EXAMPLE_SEED,
        &|seed| {
            striped_random_gaussian_rationals(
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

// -- (GaussianRational, PrimitiveUnsigned) --

pub fn special_random_gaussian_rational_unsigned_pair_gen<T: PrimitiveUnsigned>(
    config: &GenConfig,
) -> It<(GaussianRational, T)> {
    Box::new(random_pairs(
        EXAMPLE_SEED,
        &|seed| {
            striped_random_gaussian_rationals(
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

// -- (GaussianRational, PrimitiveSigned) (small shift amounts) --

pub fn special_random_gaussian_rational_signed_pair_gen_var_1<T: PrimitiveSigned>(
    config: &GenConfig,
) -> It<(GaussianRational, T)> {
    Box::new(random_pairs(
        EXAMPLE_SEED,
        &|seed| {
            striped_random_gaussian_rationals(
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

// -- (GaussianRational, PrimitiveUnsigned) (small shift amounts) --

pub fn special_random_gaussian_rational_unsigned_pair_gen_var_1<T: PrimitiveUnsigned>(
    config: &GenConfig,
) -> It<(GaussianRational, T)> {
    Box::new(random_pairs(
        EXAMPLE_SEED,
        &|seed| {
            striped_random_gaussian_rationals(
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

pub fn special_random_gaussian_rational_unsigned_pair_gen_var_2<T: PrimitiveUnsigned>(
    config: &GenConfig,
) -> It<(GaussianRational, T)> {
    Box::new(random_pairs(
        EXAMPLE_SEED,
        &|seed| {
            striped_random_gaussian_rationals(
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

// -- (GaussianRational, Rational) --

pub fn special_random_gaussian_rational_rational_pair_gen(
    config: &GenConfig,
) -> It<(GaussianRational, Rational)> {
    Box::new(random_pairs(
        EXAMPLE_SEED,
        &|seed| {
            striped_random_gaussian_rationals(
                seed,
                config.get_or("mean_stripe_n", 32),
                config.get_or("mean_stripe_d", 1),
                config.get_or("mean_bits_n", 64),
                config.get_or("mean_bits_d", 1),
            )
        },
        &|seed| {
            striped_random_rationals(
                seed,
                config.get_or("mean_stripe_n", 32),
                config.get_or("mean_stripe_d", 1),
                config.get_or("mean_bits_n", 64),
                config.get_or("mean_bits_d", 1),
            )
        },
    ))
}

// -- Rational --

// (a, m) with a < m and m > 2: valid inputs of Rational::reconstruct
pub fn special_random_natural_pair_gen_var_1(config: &GenConfig) -> It<(Natural, Natural)> {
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
        .map(|(a, d)| {
            let m = &a + d;
            (a, m)
        })
        .filter(|(_, m)| *m > 2u32),
    )
}

// (a, m, n_bound, d_bound) with a < m and positive bounds: valid inputs of
// Rational::reconstruct_with_bounds
pub fn special_random_natural_quadruple_gen_var_1(
    config: &GenConfig,
) -> It<(Natural, Natural, Natural, Natural)> {
    Box::new(
        random_quadruples(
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
                striped_random_positive_naturals(
                    seed,
                    config.get_or("mean_stripe_n", 32),
                    config.get_or("mean_stripe_d", 1),
                    config.get_or("mean_bits_n", 64),
                    config.get_or("mean_bits_d", 1),
                )
            },
        )
        .map(|(a, d, n_bound, d_bound)| {
            let m = &a + d;
            (a, m, n_bound, d_bound)
        }),
    )
}

pub fn special_random_rational_gen(config: &GenConfig) -> It<Rational> {
    Box::new(striped_random_rationals(
        EXAMPLE_SEED,
        config.get_or("mean_stripe_n", 32),
        config.get_or("mean_stripe_d", 1),
        config.get_or("mean_bits_n", 64),
        config.get_or("mean_bits_d", 1),
    ))
}

pub fn special_random_rational_gen_var_1(config: &GenConfig) -> It<Rational> {
    Box::new(striped_random_nonzero_rationals(
        EXAMPLE_SEED,
        config.get_or("mean_stripe_n", 32),
        config.get_or("mean_stripe_d", 1),
        config.get_or("mean_bits_n", 64),
        config.get_or("mean_bits_d", 1),
    ))
}

pub fn special_random_rational_gen_var_2(config: &GenConfig) -> It<Rational> {
    Box::new(striped_random_positive_rationals(
        EXAMPLE_SEED,
        config.get_or("mean_stripe_n", 32),
        config.get_or("mean_stripe_d", 1),
        config.get_or("mean_bits_n", 64),
        config.get_or("mean_bits_d", 1),
    ))
}

pub fn special_random_rational_gen_var_3(config: &GenConfig) -> It<Rational> {
    Box::new(striped_random_non_negative_rationals(
        EXAMPLE_SEED,
        config.get_or("mean_stripe_n", 32),
        config.get_or("mean_stripe_d", 1),
        config.get_or("mean_bits_n", 64),
        config.get_or("mean_bits_d", 1),
    ))
}

pub fn special_random_rational_gen_var_4<T: PrimitiveFloat>(_config: &GenConfig) -> It<Rational>
where
    Rational: TryFrom<T>,
{
    Box::new(random_finite_primitive_floats(EXAMPLE_SEED).map(Rational::exact_from))
}

pub fn special_random_rational_gen_var_5<
    T: for<'a> ConvertibleFrom<&'a Rational> + PrimitiveFloat,
>(
    config: &GenConfig,
) -> It<Rational> {
    Box::new(
        striped_random_rationals(
            EXAMPLE_SEED,
            config.get_or("mean_stripe_n", 32),
            config.get_or("mean_stripe_d", 1),
            config.get_or("mean_bits_n", 64),
            config.get_or("mean_bits_d", 1),
        )
        .filter(|q| !T::convertible_from(q)),
    )
}

pub fn special_random_rational_gen_var_6<T: PrimitiveFloat>(_config: &GenConfig) -> It<Rational>
where
    Rational: TryFrom<T>,
{
    Box::new(
        random_nonzero_finite_primitive_floats(EXAMPLE_SEED).map(|f| {
            let x = Rational::exact_from(f);
            let y = Rational::exact_from(if f > T::ZERO {
                f.next_lower()
            } else {
                f.next_higher()
            });
            (x + y) >> 1u32
        }),
    )
}

pub fn special_random_rational_gen_var_7(config: &GenConfig) -> It<Rational> {
    Box::new(
        striped_random_positive_rationals(
            EXAMPLE_SEED,
            config.get_or("mean_stripe_n", 32),
            config.get_or("mean_stripe_d", 1),
            config.get_or("mean_bits_n", 64),
            config.get_or("mean_bits_d", 1),
        )
        .filter(|x| *x != 1u32),
    )
}

// -- (Rational, Integer) --

pub fn special_random_rational_integer_pair_gen(config: &GenConfig) -> It<(Rational, Integer)> {
    Box::new(random_pairs(
        EXAMPLE_SEED,
        &|seed| {
            striped_random_rationals(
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

// -- (Rational, Integer, Integer) --

pub fn special_random_rational_integer_integer_triple_gen(
    config: &GenConfig,
) -> It<(Rational, Integer, Integer)> {
    Box::new(random_triples_xyy(
        EXAMPLE_SEED,
        &|seed| {
            striped_random_rationals(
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

// -- (Rational, Natural) --

pub fn special_random_rational_natural_pair_gen(config: &GenConfig) -> It<(Rational, Natural)> {
    Box::new(random_pairs(
        EXAMPLE_SEED,
        &|seed| {
            striped_random_rationals(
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

pub fn special_random_rational_natural_pair_gen_var_1(
    config: &GenConfig,
) -> It<(Rational, Natural)> {
    Box::new(random_pairs(
        EXAMPLE_SEED,
        &|seed| {
            striped_random_rationals(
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

pub fn special_random_rational_natural_pair_gen_var_2(
    config: &GenConfig,
) -> It<(Rational, Natural)> {
    Box::new(random_pairs(
        EXAMPLE_SEED,
        &|seed| RandomRationalsFromDoubleAndSign {
            bs: random_bools(seed.fork("sign")),
            xs: geometric_random_unsigneds::<u32>(
                seed.fork("numerator"),
                config.get_or("mean_small_n", 64),
                config.get_or("mean_small_d", 1),
            )
            .map(Natural::from),
            ys: geometric_random_positive_unsigneds::<u32>(
                seed.fork("denominator"),
                config.get_or("mean_small_n", 64),
                config.get_or("mean_small_d", 1),
            )
            .map(Natural::from),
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

pub fn special_random_rational_natural_pair_gen_var_3(
    config: &GenConfig,
) -> It<(Rational, Natural)> {
    Box::new(random_pairs(
        EXAMPLE_SEED,
        &|seed| {
            striped_random_rationals(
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

pub fn special_random_rational_natural_pair_gen_var_4(
    config: &GenConfig,
) -> It<(Rational, Natural)> {
    Box::new(random_pairs(
        EXAMPLE_SEED,
        &|seed| {
            striped_random_rationals(
                seed,
                config.get_or("mean_stripe_n", 32),
                config.get_or("mean_stripe_d", 1),
                config.get_or("mean_bits_n", 64),
                config.get_or("mean_bits_d", 1),
            )
        },
        &|seed| {
            geometric_random_positive_unsigneds::<u64>(
                seed,
                config.get_or("mean_small_n", 64),
                config.get_or("mean_small_d", 1),
            )
            .map(Natural::from)
        },
    ))
}

// (x, n) with n at least the denominator of x: valid inputs of Rational::farey_neighbors
pub fn special_random_rational_natural_pair_gen_var_5(
    config: &GenConfig,
) -> It<(Rational, Natural)> {
    Box::new(
        random_pairs(
            EXAMPLE_SEED,
            &|seed| {
                striped_random_rationals(
                    seed,
                    config.get_or("mean_stripe_n", 32),
                    config.get_or("mean_stripe_d", 1),
                    config.get_or("mean_bits_n", 64),
                    config.get_or("mean_bits_d", 1),
                )
            },
            &|seed| {
                geometric_random_positive_unsigneds::<u64>(
                    seed,
                    config.get_or("mean_small_n", 64),
                    config.get_or("mean_small_d", 1),
                )
                .map(Natural::from)
            },
        )
        .map(|(x, n)| {
            let d = x.to_denominator();
            (x, n + d)
        }),
    )
}

// -- (Rational, Natural, Natural) --

pub fn special_random_rational_natural_natural_triple_gen(
    config: &GenConfig,
) -> It<(Rational, Natural, Natural)> {
    Box::new(random_triples_xyy(
        EXAMPLE_SEED,
        &|seed| {
            striped_random_rationals(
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

pub fn special_random_rational_natural_natural_triple_gen_var_1(
    config: &GenConfig,
) -> It<(Rational, Natural, Natural)> {
    Box::new(
        random_triples_xyy(
            EXAMPLE_SEED,
            &|seed| {
                striped_random_rationals(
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
        .filter(|(_, x, y)| x < y),
    )
}

// -- (Rational, PrimitiveFloat) --

pub fn special_random_rational_primitive_float_pair_gen<T: PrimitiveFloat>(
    config: &GenConfig,
) -> It<(Rational, T)> {
    Box::new(random_pairs(
        EXAMPLE_SEED,
        &|seed| {
            striped_random_rationals(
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

// -- (Rational, PrimitiveFloat, PrimitiveFloat) --

pub fn special_random_rational_primitive_float_primitive_float_triple_gen<T: PrimitiveFloat>(
    config: &GenConfig,
) -> It<(Rational, T, T)> {
    Box::new(random_triples_xyy(
        EXAMPLE_SEED,
        &|seed| {
            striped_random_rationals(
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

// -- (PrimitiveFloat, PrimitiveFloat, PrimitiveFloat, Rational) --

pub fn special_random_primitive_float_primitive_float_primitive_float_rational_quadruple_gen<
    T: PrimitiveFloat,
>(
    config: &GenConfig,
) -> It<(T, T, T, Rational)> {
    Box::new(crate::test_util::extra_variadic::random_quadruples_xxxy(
        EXAMPLE_SEED,
        &random_primitive_floats,
        &|seed| {
            striped_random_rationals(
                seed,
                config.get_or("mean_stripe_n", 32),
                config.get_or("mean_stripe_d", 1),
                config.get_or("mean_bits_n", 64),
                config.get_or("mean_bits_d", 1),
            )
        },
    ))
}

// -- (Rational, PrimitiveSigned) --

pub fn special_random_rational_signed_pair_gen<T: PrimitiveSigned>(
    config: &GenConfig,
) -> It<(Rational, T)> {
    Box::new(random_pairs(
        EXAMPLE_SEED,
        &|seed| {
            striped_random_rationals(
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

pub fn special_random_rational_signed_pair_gen_var_1<T: PrimitiveSigned>(
    config: &GenConfig,
) -> It<(Rational, T)> {
    Box::new(random_pairs(
        EXAMPLE_SEED,
        &|seed| {
            striped_random_rationals(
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

pub fn special_random_rational_signed_pair_gen_var_2<T: PrimitiveSigned>(
    config: &GenConfig,
) -> It<(Rational, T)> {
    Box::new(
        random_pairs(
            EXAMPLE_SEED,
            &|seed| {
                striped_random_rationals(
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
        )
        .filter(|(x, exp)| *exp >= T::ZERO || *x != 0u32),
    )
}

pub fn special_random_rational_signed_pair_gen_var_3<T: PrimitiveSigned>(
    config: &GenConfig,
) -> It<(Rational, T)>
where
    for<'a> &'a Rational: Shr<T, Output = Rational>,
{
    Box::new(
        random_pairs(
            EXAMPLE_SEED,
            &|seed| {
                striped_random_rationals(
                    seed,
                    config.get_or("mean_stripe_n", 32),
                    config.get_or("mean_stripe_d", 1),
                    config.get_or("mean_bits_n", 64),
                    config.get_or("mean_bits_d", 1),
                )
            },
            &|seed| {
                geometric_random_signeds::<T>(
                    seed,
                    config.get_or("mean_small_n", 64),
                    config.get_or("mean_small_d", 1),
                )
            },
        )
        .filter(|(x, pow)| !x.denominator_ref().is_power_of_2() || !(x >> *pow).is_integer()),
    )
}

pub fn special_random_rational_signed_pair_gen_var_4<T: PrimitiveSigned>(
    config: &GenConfig,
) -> It<(Rational, T)> {
    Box::new(
        random_union2s(
            EXAMPLE_SEED,
            &|seed| {
                random_pairs(
                    seed,
                    &|seed_2| {
                        striped_random_non_negative_rationals(
                            seed_2,
                            config.get_or("mean_stripe_n", 32),
                            config.get_or("mean_stripe_d", 1),
                            config.get_or("mean_bits_n", 64),
                            config.get_or("mean_bits_d", 1),
                        )
                    },
                    &|seed_2| {
                        geometric_random_nonzero_signeds(
                            seed_2,
                            config.get_or("small_unsigned_mean_n", 32),
                            config.get_or("small_unsigned_mean_d", 1),
                        )
                    },
                )
                .filter(|(q, i)| *i > T::ZERO || *q != 0u32)
            },
            &|seed| {
                random_pairs(
                    seed,
                    &|seed_2| {
                        striped_random_negative_rationals(
                            seed_2,
                            config.get_or("mean_stripe_n", 32),
                            config.get_or("mean_stripe_d", 1),
                            config.get_or("mean_bits_n", 64),
                            config.get_or("mean_bits_d", 1),
                        )
                    },
                    &|seed_2| {
                        geometric_random_signeds::<T>(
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

pub fn special_random_rational_signed_pair_gen_var_5<T: PrimitiveSigned>(
    config: &GenConfig,
) -> It<(Rational, T)> {
    Box::new(random_pairs(
        EXAMPLE_SEED,
        &|seed| {
            striped_random_positive_rationals(
                seed,
                config.get_or("mean_stripe_n", 32),
                config.get_or("mean_stripe_d", 1),
                config.get_or("mean_bits_n", 64),
                config.get_or("mean_bits_d", 1),
            )
        },
        &|seed| {
            geometric_random_nonzero_signeds(
                seed,
                config.get_or("mean_small_n", 64),
                config.get_or("mean_small_d", 1),
            )
        },
    ))
}

// -- (Rational, PrimitiveSigned, PrimitiveSigned) --

pub fn special_random_rational_signed_signed_triple_gen<T: PrimitiveSigned>(
    config: &GenConfig,
) -> It<(Rational, T, T)> {
    Box::new(random_triples_xyy(
        EXAMPLE_SEED,
        &|seed| {
            striped_random_rationals(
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

pub fn special_random_rational_signed_signed_triple_gen_var_1<T: PrimitiveSigned>(
    config: &GenConfig,
) -> It<(Rational, T, T)> {
    Box::new(
        random_triples_xyy(
            EXAMPLE_SEED,
            &|seed| {
                striped_random_rationals(
                    seed,
                    config.get_or("mean_stripe_n", 32),
                    config.get_or("mean_stripe_d", 1),
                    config.get_or("mean_bits_n", 64),
                    config.get_or("mean_bits_d", 1),
                )
            },
            &|seed| {
                geometric_random_signeds::<T>(
                    seed,
                    config.get_or("mean_small_n", 64),
                    config.get_or("mean_small_d", 1),
                )
            },
        )
        .filter(|(x, e, f)| *e >= T::ZERO && *f >= T::ZERO || *x != 0u32),
    )
}

// -- (Rational, PrimitiveSigned, PrimitiveUnsigned) --

pub fn special_random_rational_signed_unsigned_triple_gen_var_1<
    T: PrimitiveSigned,
    U: PrimitiveUnsigned,
>(
    config: &GenConfig,
) -> It<(Rational, T, U)> {
    Box::new(random_triples(
        EXAMPLE_SEED,
        &|seed| {
            striped_random_rationals(
                seed,
                config.get_or("mean_stripe_n", 32),
                config.get_or("mean_stripe_d", 1),
                config.get_or("mean_bits_n", 64),
                config.get_or("mean_bits_d", 1),
            )
        },
        &|seed| {
            geometric_random_signeds::<T>(
                seed,
                config.get_or("mean_small_n", 64),
                config.get_or("mean_small_d", 1),
            )
        },
        &|seed| {
            geometric_random_positive_unsigneds::<U>(
                seed,
                config.get_or("mean_small_n", 64),
                config.get_or("mean_small_d", 1),
            )
        },
    ))
}

pub fn special_random_rational_signed_unsigned_triple_gen_var_2<
    T: PrimitiveSigned,
    U: PrimitiveUnsigned,
>(
    config: &GenConfig,
) -> It<(Rational, T, U)> {
    Box::new(random_triples(
        EXAMPLE_SEED,
        &|seed| {
            striped_random_rationals(
                seed,
                config.get_or("mean_stripe_n", 32),
                config.get_or("mean_stripe_d", 1),
                config.get_or("mean_bits_n", 64),
                config.get_or("mean_bits_d", 1),
            )
        },
        &|seed| {
            geometric_random_nonzero_signeds::<T>(
                seed,
                config.get_or("mean_small_n", 64),
                config.get_or("mean_small_d", 1),
            )
        },
        &|seed| {
            geometric_random_positive_unsigneds::<U>(
                seed,
                config.get_or("mean_small_n", 64),
                config.get_or("mean_small_d", 1),
            )
        },
    ))
}

// -- (Rational, PrimitiveSigned, RoundingMode) --

pub fn special_random_rational_signed_rounding_mode_triple_gen_var_1(
    config: &GenConfig,
) -> It<(Rational, i64, RoundingMode)> {
    Box::new(
        random_triples(
            EXAMPLE_SEED,
            &|seed| {
                striped_random_rationals(
                    seed.fork("xs"),
                    config.get_or("mean_stripe_n", 32),
                    config.get_or("mean_stripe_d", 1),
                    config.get_or("mean_bits_n", 64),
                    config.get_or("mean_bits_d", 1),
                )
            },
            &|seed| {
                geometric_random_signeds::<i64>(
                    seed,
                    config.get_or("mean_small_n", 64),
                    config.get_or("mean_small_d", 1),
                )
            },
            &random_rounding_modes,
        )
        .filter(|(x, i, rm)| {
            *rm != Exact || x.denominator_ref().is_power_of_2() && (x >> *i).is_integer()
        }),
    )
}

// var 2 is in malachite-float.

// -- (Rational, PrimitiveUnsigned) --

pub fn special_random_rational_unsigned_pair_gen<T: PrimitiveUnsigned>(
    config: &GenConfig,
) -> It<(Rational, T)> {
    Box::new(random_pairs(
        EXAMPLE_SEED,
        &|seed| {
            striped_random_rationals(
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

pub fn special_random_rational_unsigned_pair_gen_var_1<T: PrimitiveUnsigned>(
    config: &GenConfig,
) -> It<(Rational, T)> {
    Box::new(random_pairs(
        EXAMPLE_SEED,
        &|seed| {
            striped_random_rationals(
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

pub fn special_random_rational_unsigned_pair_gen_var_2<T: PrimitiveUnsigned>(
    config: &GenConfig,
) -> It<(Rational, T)> {
    Box::new(random_pairs(
        EXAMPLE_SEED,
        &|seed| {
            striped_random_rationals(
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

pub fn special_random_rational_unsigned_pair_gen_var_3<T: PrimitiveUnsigned>(
    config: &GenConfig,
) -> It<(Rational, T)> {
    Box::new(
        random_union2s(
            EXAMPLE_SEED,
            &|seed| {
                random_pairs(
                    seed,
                    &|seed_2| {
                        striped_random_non_negative_rationals(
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
                        striped_random_negative_rationals(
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

pub fn special_random_rational_unsigned_pair_gen_var_4(config: &GenConfig) -> It<(Rational, u8)> {
    Box::new(random_pairs(
        EXAMPLE_SEED,
        &|seed| {
            striped_random_rationals(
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
                2,
                36,
                config.get_or("mean_stripe_n", 4),
                config.get_or("mean_stripe_d", 1),
            )
        },
    ))
}

pub fn special_random_rational_unsigned_pair_gen_var_5<T: PrimitiveUnsigned>(
    config: &GenConfig,
) -> It<(Rational, T)> {
    Box::new(random_pairs(
        EXAMPLE_SEED,
        &|seed| {
            striped_random_nonzero_rationals(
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

pub fn special_random_rational_unsigned_pair_gen_var_6<T: PrimitiveUnsigned>(
    config: &GenConfig,
) -> It<(Rational, T)> {
    Box::new(random_pairs(
        EXAMPLE_SEED,
        &|seed| {
            striped_random_non_negative_rationals(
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

pub fn special_random_rational_unsigned_pair_gen_var_7<T: PrimitiveUnsigned>(
    config: &GenConfig,
) -> It<(Rational, T)> {
    Box::new(random_pairs(
        EXAMPLE_SEED,
        &|seed| {
            striped_random_positive_rationals(
                seed,
                config.get_or("mean_stripe_n", 32),
                config.get_or("mean_stripe_d", 1),
                config.get_or("mean_bits_n", 64),
                config.get_or("mean_bits_d", 1),
            )
        },
        &|seed| {
            geometric_random_unsigned_inclusive_range(
                seed,
                T::TWO,
                T::MAX,
                config.get_or("mean_small_unsigned_n", 32),
                config.get_or("mean_small_unsigned_d", 1),
            )
        },
    ))
}

pub fn special_random_rational_unsigned_pair_gen_var_8(config: &GenConfig) -> It<(Rational, u8)> {
    Box::new(random_pairs(
        EXAMPLE_SEED,
        &|seed| {
            striped_random_rationals(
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
                2,
                62,
                config.get_or("mean_stripe_n", 4),
                config.get_or("mean_stripe_d", 1),
            )
        },
    ))
}

// -- (Rational, PrimitiveUnsigned, PrimitiveUnsigned) --

pub fn special_random_rational_unsigned_unsigned_triple_gen<T: PrimitiveUnsigned>(
    config: &GenConfig,
) -> It<(Rational, T, T)> {
    Box::new(random_triples_xyy(
        EXAMPLE_SEED,
        &|seed| {
            striped_random_rationals(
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

pub fn special_random_rational_unsigned_unsigned_triple_gen_var_1<T: PrimitiveUnsigned>(
    config: &GenConfig,
) -> It<(Rational, T, T)> {
    Box::new(random_triples_xyy(
        EXAMPLE_SEED,
        &|seed| {
            striped_random_rationals(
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

// -- (Rational, Rational) --

pub fn special_random_rational_pair_gen(config: &GenConfig) -> It<(Rational, Rational)> {
    Box::new(random_pairs_from_single(striped_random_rationals(
        EXAMPLE_SEED,
        config.get_or("mean_stripe_n", 32),
        config.get_or("mean_stripe_d", 1),
        config.get_or("mean_bits_n", 64),
        config.get_or("mean_bits_d", 1),
    )))
}

pub fn special_random_rational_pair_gen_var_1(config: &GenConfig) -> It<(Rational, Rational)> {
    Box::new(random_pairs(
        EXAMPLE_SEED,
        &|seed| {
            striped_random_rationals(
                seed,
                config.get_or("mean_stripe_n", 32),
                config.get_or("mean_stripe_d", 1),
                config.get_or("mean_bits_n", 64),
                config.get_or("mean_bits_d", 1),
            )
        },
        &|seed| {
            striped_random_nonzero_rationals(
                seed,
                config.get_or("mean_stripe_n", 32),
                config.get_or("mean_stripe_d", 1),
                config.get_or("mean_bits_n", 64),
                config.get_or("mean_bits_d", 1),
            )
        },
    ))
}

pub fn special_random_rational_pair_gen_var_2(config: &GenConfig) -> It<(Rational, Rational)> {
    Box::new(
        random_pairs(
            EXAMPLE_SEED,
            &|seed| {
                striped_random_rationals(
                    seed,
                    config.get_or("mean_stripe_n", 32),
                    config.get_or("mean_stripe_d", 1),
                    config.get_or("mean_bits_n", 64),
                    config.get_or("mean_bits_d", 1),
                )
            },
            &|seed| {
                striped_random_nonzero_rationals(
                    seed,
                    config.get_or("mean_stripe_n", 32),
                    config.get_or("mean_stripe_d", 1),
                    config.get_or("mean_bits_n", 64),
                    config.get_or("mean_bits_d", 1),
                )
            },
        )
        .filter(|(x, y)| !(x / y).is_integer()),
    )
}

pub fn special_random_rational_pair_gen_var_3(config: &GenConfig) -> It<(Rational, Rational)> {
    Box::new(random_ordered_unique_pairs(striped_random_rationals(
        EXAMPLE_SEED,
        config.get_or("mean_stripe_n", 32),
        config.get_or("mean_stripe_d", 1),
        config.get_or("mean_bits_n", 64),
        config.get_or("mean_bits_d", 1),
    )))
}

pub fn special_random_rational_pair_gen_var_4(config: &GenConfig) -> It<(Rational, Rational)> {
    // TODO
    Box::new(
        random_pairs_from_single(striped_random_rationals(
            EXAMPLE_SEED,
            config.get_or("mean_stripe_n", 32),
            config.get_or("mean_stripe_d", 1),
            config.get_or("mean_bits_n", 64),
            config.get_or("mean_bits_d", 1),
        ))
        .map(|(x, y)| if x <= y { (x, y) } else { (y, x) }),
    )
}

pub fn special_random_rational_pair_gen_var_5(config: &GenConfig) -> It<(Rational, Rational)> {
    Box::new(random_pairs(
        EXAMPLE_SEED,
        &|seed| {
            striped_random_positive_rationals(
                seed,
                config.get_or("mean_stripe_n", 32),
                config.get_or("mean_stripe_d", 1),
                config.get_or("mean_bits_n", 64),
                config.get_or("mean_bits_d", 1),
            )
        },
        &|seed| {
            striped_random_positive_rationals(
                seed,
                config.get_or("mean_stripe_n", 32),
                config.get_or("mean_stripe_d", 1),
                config.get_or("mean_bits_n", 64),
                config.get_or("mean_bits_d", 1),
            )
            .filter(|q| (q - Rational::ONE).gt_abs(&Rational::from_signeds(1, 1000)))
        },
    ))
}

pub fn special_random_rational_pair_gen_var_6(config: &GenConfig) -> It<(Rational, Rational)> {
    Box::new(random_pairs_from_single(striped_random_nonzero_rationals(
        EXAMPLE_SEED,
        config.get_or("mean_stripe_n", 32),
        config.get_or("mean_stripe_d", 1),
        config.get_or("mean_bits_n", 64),
        config.get_or("mean_bits_d", 1),
    )))
}

// -- (Rational, Rational, Integer) --

pub fn special_random_rational_rational_integer_triple_gen(
    config: &GenConfig,
) -> It<(Rational, Rational, Integer)> {
    Box::new(random_triples_xxy(
        EXAMPLE_SEED,
        &|seed| {
            striped_random_rationals(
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

// -- (Rational, Rational, Natural) --

pub fn special_random_rational_rational_natural_triple_gen(
    config: &GenConfig,
) -> It<(Rational, Rational, Natural)> {
    Box::new(random_triples_xxy(
        EXAMPLE_SEED,
        &|seed| {
            striped_random_rationals(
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

pub fn special_random_rational_rational_natural_triple_gen_var_1(
    config: &GenConfig,
) -> It<(Rational, Rational, Natural)> {
    Box::new(random_triples_xxy(
        EXAMPLE_SEED,
        &|seed| {
            striped_random_rationals(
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

// -- (Rational, Rational, Natural, Natural) --

pub fn special_random_rational_rational_natural_natural_quadruple_gen_var_1(
    config: &GenConfig,
) -> It<(Rational, Rational, Natural, Natural)> {
    Box::new(random_quadruples_xxyz(
        EXAMPLE_SEED,
        &|seed| {
            striped_random_rationals(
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

// -- (Rational, Rational, PrimitiveFloat) --

pub fn special_random_rational_rational_primitive_float_triple_gen<T: PrimitiveFloat>(
    config: &GenConfig,
) -> It<(Rational, Rational, T)> {
    Box::new(random_triples_xxy(
        EXAMPLE_SEED,
        &|seed| {
            striped_random_rationals(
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

// -- (Rational, Rational, PrimitiveSigned) --

pub fn special_random_rational_rational_signed_triple_gen<T: PrimitiveSigned>(
    config: &GenConfig,
) -> It<(Rational, Rational, T)> {
    Box::new(random_triples_xxy(
        EXAMPLE_SEED,
        &|seed| {
            striped_random_rationals(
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

pub fn special_random_rational_rational_signed_triple_gen_var_1<T: PrimitiveSigned>(
    config: &GenConfig,
) -> It<(Rational, Rational, T)> {
    Box::new(
        random_triples_xxy(
            EXAMPLE_SEED,
            &|seed| {
                striped_random_rationals(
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
        )
        .filter(|(x, y, exp)| *exp >= T::ZERO || *x != 0u32 && *y != 0u32),
    )
}

// -- (Rational, Rational, PrimitiveUnsigned) --

pub fn special_random_rational_rational_unsigned_triple_gen<T: PrimitiveUnsigned>(
    config: &GenConfig,
) -> It<(Rational, Rational, T)> {
    Box::new(random_triples_xxy(
        EXAMPLE_SEED,
        &|seed| {
            striped_random_rationals(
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

pub fn special_random_rational_rational_unsigned_triple_gen_var_1<T: PrimitiveUnsigned>(
    config: &GenConfig,
) -> It<(Rational, Rational, T)> {
    Box::new(random_triples_xxy(
        EXAMPLE_SEED,
        &|seed| {
            striped_random_rationals(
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

pub fn special_random_rational_rational_rational_unsigned_quadruple_gen_var_1<
    T: PrimitiveUnsigned,
>(
    config: &GenConfig,
) -> It<(Rational, Rational, Rational, T)> {
    Box::new(random_quadruples_xxxy(
        EXAMPLE_SEED,
        &|seed| {
            striped_random_rationals(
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

pub fn special_random_rational_rational_unsigned_triple_gen_var_2<T: PrimitiveUnsigned>(
    config: &GenConfig,
) -> It<(Rational, Rational, T)> {
    Box::new(random_triples_xxy(
        EXAMPLE_SEED,
        &|seed| {
            striped_random_rationals(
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

// (x, y) with x < y and the two very close together, so that their continued fractions share a long
// prefix, at sizes where the accelerated tiers engage.
pub fn special_random_rational_pair_gen_var_9(config: &GenConfig) -> It<(Rational, Rational)> {
    Box::new(
        striped_random_rationals(
            EXAMPLE_SEED,
            config.get_or("mean_stripe_n", 32),
            config.get_or("mean_stripe_d", 1),
            config.get_or("mean_bits_n", 2000),
            config.get_or("mean_bits_d", 1),
        )
        .filter(|x| *x != 0u32)
        .map(|x| {
            let y = &x + (Rational::ONE >> (x.significant_bits() << 1));
            (x, y)
        }),
    )
}

// -- (Rational, Rational, Rational) --

pub fn special_random_rational_triple_gen(
    config: &GenConfig,
) -> It<(Rational, Rational, Rational)> {
    Box::new(random_triples_from_single(striped_random_rationals(
        EXAMPLE_SEED,
        config.get_or("mean_stripe_n", 32),
        config.get_or("mean_stripe_d", 1),
        config.get_or("mean_bits_n", 64),
        config.get_or("mean_bits_d", 1),
    )))
}

// -- (Rational, Rational, Rational, Rational) --

pub fn special_random_rational_quadruple_gen(
    config: &GenConfig,
) -> It<(Rational, Rational, Rational, Rational)> {
    Box::new(random_quadruples_from_single(striped_random_rationals(
        EXAMPLE_SEED,
        config.get_or("mean_stripe_n", 32),
        config.get_or("mean_stripe_d", 1),
        config.get_or("mean_bits_n", 64),
        config.get_or("mean_bits_d", 1),
    )))
}

pub fn special_random_rational_triple_gen_var_1(
    config: &GenConfig,
) -> It<(Rational, Rational, Rational)> {
    Box::new(random_triples_xxy(
        EXAMPLE_SEED,
        &|seed| {
            striped_random_rationals(
                seed,
                config.get_or("mean_stripe_n", 32),
                config.get_or("mean_stripe_d", 1),
                config.get_or("mean_bits_n", 64),
                config.get_or("mean_bits_d", 1),
            )
        },
        &|seed| {
            striped_random_nonzero_rationals(
                seed,
                config.get_or("mean_stripe_n", 32),
                config.get_or("mean_stripe_d", 1),
                config.get_or("mean_bits_n", 64),
                config.get_or("mean_bits_d", 1),
            )
        },
    ))
}

pub fn special_random_rational_triple_gen_var_2(
    config: &GenConfig,
) -> It<(Rational, Rational, Rational)> {
    Box::new(random_ordered_unique_triples(striped_random_rationals(
        EXAMPLE_SEED,
        config.get_or("mean_stripe_n", 32),
        config.get_or("mean_stripe_d", 1),
        config.get_or("mean_bits_n", 64),
        config.get_or("mean_bits_d", 1),
    )))
}

pub fn special_random_rational_triple_gen_var_3(
    config: &GenConfig,
) -> It<(Rational, Rational, Rational)> {
    // TODO
    Box::new(
        random_triples_from_single(striped_random_rationals(
            EXAMPLE_SEED,
            config.get_or("mean_stripe_n", 32),
            config.get_or("mean_stripe_d", 1),
            config.get_or("mean_bits_n", 64),
            config.get_or("mean_bits_d", 1),
        ))
        .map(|(x, y, z)| {
            let mut xs = vec![x, y, z];
            xs.sort_unstable();
            let mut xs = xs.into_iter();
            (xs.next().unwrap(), xs.next().unwrap(), xs.next().unwrap())
        }),
    )
}

// -- (Rational, Rational, RoundingMode) --

pub fn special_random_rational_rational_rounding_mode_triple_gen_var_1(
    config: &GenConfig,
) -> It<(Rational, Rational, RoundingMode)> {
    Box::new(
        random_triples_xxy(
            EXAMPLE_SEED,
            &|seed| {
                striped_random_rationals(
                    seed.fork("xs"),
                    config.get_or("mean_stripe_n", 32),
                    config.get_or("mean_stripe_d", 1),
                    config.get_or("mean_bits_n", 64),
                    config.get_or("mean_bits_d", 1),
                )
            },
            &random_rounding_modes,
        )
        .filter(round_to_multiple_rational_filter),
    )
}

// -- (Rational, RoundingMode) --

pub fn special_random_rational_rounding_mode_pair_gen(
    config: &GenConfig,
) -> It<(Rational, RoundingMode)> {
    Box::new(random_pairs(
        EXAMPLE_SEED,
        &|seed| {
            striped_random_rationals(
                seed,
                config.get_or("mean_stripe_n", 32),
                config.get_or("mean_stripe_d", 1),
                config.get_or("mean_bits_n", 64),
                config.get_or("mean_bits_d", 1),
            )
        },
        &random_rounding_modes,
    ))
}

pub fn special_random_rational_rounding_mode_pair_gen_var_1(
    config: &GenConfig,
) -> It<(Rational, RoundingMode)> {
    Box::new(
        random_pairs(
            EXAMPLE_SEED,
            &|seed| {
                striped_random_rationals(
                    seed,
                    config.get_or("mean_stripe_n", 32),
                    config.get_or("mean_stripe_d", 1),
                    config.get_or("mean_bits_n", 64),
                    config.get_or("mean_bits_d", 1),
                )
            },
            &random_rounding_modes,
        )
        .filter(|(x, rm)| match rm {
            Floor | Up => *x >= 0u32,
            Exact => Natural::convertible_from(x),
            _ => true,
        }),
    )
}

pub fn special_random_rational_rounding_mode_pair_gen_var_2(
    config: &GenConfig,
) -> It<(Rational, RoundingMode)> {
    Box::new(
        random_pairs(
            EXAMPLE_SEED,
            &|seed| {
                striped_random_rationals(
                    seed,
                    config.get_or("mean_stripe_n", 32),
                    config.get_or("mean_stripe_d", 1),
                    config.get_or("mean_bits_n", 64),
                    config.get_or("mean_bits_d", 1),
                )
            },
            &random_rounding_modes,
        )
        .filter(|(x, rm)| *rm != Exact || x.is_integer()),
    )
}

pub fn special_random_rational_rounding_mode_pair_gen_var_3<
    T: for<'a> ConvertibleFrom<&'a Rational> + PrimitiveInt,
>(
    config: &GenConfig,
) -> It<(Rational, RoundingMode)>
where
    Rational: PartialOrd<T>,
{
    Box::new(
        random_pairs(
            EXAMPLE_SEED,
            &|seed| {
                striped_random_rationals(
                    seed,
                    config.get_or("mean_stripe_n", 32),
                    config.get_or("mean_stripe_d", 1),
                    config.get_or("mean_bits_n", 64),
                    config.get_or("mean_bits_d", 1),
                )
            },
            &random_rounding_modes,
        )
        .filter(|(x, rm)| match rm {
            Floor => *x >= T::MIN,
            Ceiling => *x <= T::MAX,
            Up => *x >= T::MIN && *x <= T::MAX,
            Exact => T::convertible_from(x),
            _ => true,
        }),
    )
}

pub fn special_random_rational_rounding_mode_pair_gen_var_4(
    config: &GenConfig,
) -> It<(Rational, RoundingMode)> {
    Box::new(random_pairs(
        EXAMPLE_SEED,
        &|seed| {
            striped_random_nonzero_rationals(
                seed,
                config.get_or("mean_stripe_n", 32),
                config.get_or("mean_stripe_d", 1),
                config.get_or("mean_bits_n", 64),
                config.get_or("mean_bits_d", 1),
            )
        },
        &random_rounding_modes,
    ))
}

pub fn special_random_rational_rounding_mode_pair_gen_var_5<
    T: for<'a> ConvertibleFrom<&'a Rational> + PrimitiveFloat,
>(
    config: &GenConfig,
) -> It<(Rational, RoundingMode)>
where
    Rational: TryFrom<T>,
{
    let max = Rational::exact_from(T::MAX_FINITE);
    let min = -&max;
    Box::new(
        random_pairs(
            EXAMPLE_SEED,
            &|seed| {
                striped_random_rationals(
                    seed,
                    config.get_or("mean_stripe_n", 32),
                    config.get_or("mean_stripe_d", 1),
                    config.get_or("mean_bits_n", 64),
                    config.get_or("mean_bits_d", 1),
                )
            },
            &random_rounding_modes,
        )
        .filter(move |(x, rm)| match rm {
            Floor => *x >= min,
            Ceiling => *x <= max,
            Up => *x >= min && *x <= max,
            Exact => T::convertible_from(x),
            _ => true,
        }),
    )
}

// -- (Rational, String) --

// All `(Rational, String)` where the `String` is a valid single-conversion `%Q` printf format
// string.
pub fn special_random_rational_string_pair_gen_var_1(config: &GenConfig) -> It<(Rational, String)> {
    Box::new(random_pairs(
        EXAMPLE_SEED,
        &|seed| {
            striped_random_rationals(
                seed,
                config.get_or("mean_stripe_n", 32),
                config.get_or("mean_stripe_d", 1),
                config.get_or("mean_bits_n", 64),
                config.get_or("mean_bits_d", 1),
            )
        },
        &|seed| random_gmp_format_strings(seed, config).map(|s| s.replace('Z', "Q")),
    ))
}

// -- (Rational, ToSciOptions) --

pub fn special_random_rational_to_sci_options_pair_gen(
    config: &GenConfig,
) -> It<(Rational, ToSciOptions)> {
    Box::new(random_pairs(
        EXAMPLE_SEED,
        &|seed| {
            striped_random_rationals(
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

pub fn special_random_rational_to_sci_options_pair_gen_var_1(
    config: &GenConfig,
) -> It<(Rational, ToSciOptions)> {
    Box::new(
        random_pairs(
            EXAMPLE_SEED,
            &|seed| {
                striped_random_rationals(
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

// -- String --

// var 1 is in malachite-base.

pub fn special_random_string_gen_var_2(config: &GenConfig) -> It<String> {
    Box::new(
        striped_random_rationals(
            EXAMPLE_SEED,
            config.get_or("mean_stripe_n", 32),
            config.get_or("mean_stripe_d", 1),
            config.get_or("mean_bits_n", 64),
            config.get_or("mean_bits_d", 1),
        )
        .map(|r| serde_json::to_string(&r).unwrap()),
    )
}

pub fn special_random_string_gen_var_3(config: &GenConfig) -> It<String> {
    Box::new(
        striped_random_rationals(
            EXAMPLE_SEED,
            config.get_or("mean_stripe_n", 32),
            config.get_or("mean_stripe_d", 1),
            config.get_or("mean_bits_n", 64),
            config.get_or("mean_bits_d", 1),
        )
        .map(|x| x.to_string()),
    )
}

// -- (String, String, String) --

// vars 1 through 2 are in malachite-nz.

pub fn special_random_string_triple_gen_var_3(config: &GenConfig) -> It<(String, String, String)> {
    Box::new(
        striped_random_rationals(
            EXAMPLE_SEED,
            config.get_or("mean_stripe_n", 32),
            config.get_or("mean_stripe_d", 1),
            config.get_or("mean_bits_n", 64),
            config.get_or("mean_bits_d", 1),
        )
        .map(|x| {
            (
                serde_json::to_string(&BigRational::from(&x)).unwrap(),
                serde_json::to_string(&rug::Rational::from(&x)).unwrap(),
                serde_json::to_string(&x).unwrap(),
            )
        }),
    )
}

// -- Vec<GaussianRational> --

pub fn special_random_gaussian_rational_vec_gen(config: &GenConfig) -> It<Vec<GaussianRational>> {
    Box::new(random_vecs(
        EXAMPLE_SEED,
        &|seed| {
            striped_random_gaussian_rationals(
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

// -- RationalMatrix --

pub fn special_random_rational_matrix_gen(config: &GenConfig) -> It<RationalMatrix> {
    Box::new(striped_random_rational_matrices(
        EXAMPLE_SEED,
        config.get_or("mean_stripe_n", 32),
        config.get_or("mean_stripe_d", 1),
        config.get_or("mean_bits_n", 64),
        config.get_or("mean_bits_d", 1),
        config.get_or("mean_dimension_n", 4),
        config.get_or("mean_dimension_d", 1),
    ))
}

pub fn special_random_rational_matrix_gen_var_5(config: &GenConfig) -> It<RationalMatrix> {
    Box::new(special_random_rational_matrix_gen(config).filter(|a| a.width() == a.height() + 1))
}

// A random matrix with at least one column, and two of its column indices drawn uniformly.
pub fn special_random_rational_matrix_unsigned_unsigned_triple_gen_var_3(
    config: &GenConfig,
) -> It<(RationalMatrix, u64, u64)> {
    let mut ranges = VariableRangeGenerator::new(EXAMPLE_SEED.fork("indices"));
    Box::new(
        special_random_rational_matrix_gen(config)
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
pub fn special_random_rational_matrix_unsigned_unsigned_triple_gen_var_2(
    config: &GenConfig,
) -> It<(RationalMatrix, u64, u64)> {
    let mut ranges = VariableRangeGenerator::new(EXAMPLE_SEED.fork("indices"));
    Box::new(
        special_random_rational_matrix_gen(config)
            .filter(|m| m.height() != 0)
            .map(move |m| {
                let n = m.height();
                let i = ranges.next_less_than(n);
                let j = ranges.next_less_than(n);
                (m, i, j)
            }),
    )
}

pub fn special_random_rational_matrix_unsigned_unsigned_unsigned_unsigned_quintuple_gen_var_1(
    config: &GenConfig,
) -> It<(RationalMatrix, u64, u64, u64, u64)> {
    let mut ranges = VariableRangeGenerator::new(EXAMPLE_SEED.fork("windows"));
    Box::new(special_random_rational_matrix_gen(config).map(move |m| {
        let (r1, r2, c1, c2) = random_window_bounds(&mut ranges, m.height(), m.width());
        (m, r1, r2, c1, c2)
    }))
}

// A random matrix, a random shape that fits in it, a random position for that shape, and a matrix
// of that shape whose elements come from a separate stream.
pub fn special_random_rational_matrix_rational_matrix_unsigned_unsigned_quadruple_gen_var_1(
    config: &GenConfig,
) -> It<(RationalMatrix, RationalMatrix, u64, u64)> {
    let mut ranges = VariableRangeGenerator::new(EXAMPLE_SEED.fork("windows"));
    let mut xs = striped_random_rationals(
        EXAMPLE_SEED.fork("elements"),
        config.get_or("mean_stripe_n", 32),
        config.get_or("mean_stripe_d", 1),
        config.get_or("mean_bits_n", 64),
        config.get_or("mean_bits_d", 1),
    );
    Box::new(special_random_rational_matrix_gen(config).map(move |m| {
        let (height, width) = (m.height(), m.width());
        let window_height = ranges.next_in_inclusive_range(0, height);
        let window_width = ranges.next_in_inclusive_range(0, width);
        let i = ranges.next_in_inclusive_range(0, height - window_height);
        let j = ranges.next_in_inclusive_range(0, width - window_width);
        let n = usize::exact_from(window_height * window_width);
        let w = RationalMatrix::from_owned_elements(
            window_height,
            window_width,
            (&mut xs).take(n).collect(),
        );
        (m, w, i, j)
    }))
}

pub fn special_random_rational_matrix_integer_matrix_pair_gen(
    config: &GenConfig,
) -> It<(RationalMatrix, IntegerMatrix)> {
    Box::new(random_pairs(
        EXAMPLE_SEED,
        &|seed| {
            striped_random_rational_matrices(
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
    ))
}

pub fn special_random_rational_matrix_natural_matrix_pair_gen(
    config: &GenConfig,
) -> It<(RationalMatrix, NaturalMatrix)> {
    Box::new(random_pairs(
        EXAMPLE_SEED,
        &|seed| {
            striped_random_rational_matrices(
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

pub fn special_random_rational_matrix_unsigned_matrix_pair_gen<T: PrimitiveUnsigned>(
    config: &GenConfig,
) -> It<(RationalMatrix, UnsignedMatrix<T>)> {
    Box::new(random_pairs(
        EXAMPLE_SEED,
        &|seed| {
            striped_random_rational_matrices(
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

pub fn special_random_rational_matrix_gen_var_1(config: &GenConfig) -> It<RationalMatrix> {
    Box::new(striped_random_rational_square_matrices(
        EXAMPLE_SEED,
        config.get_or("mean_stripe_n", 32),
        config.get_or("mean_stripe_d", 1),
        config.get_or("mean_bits_n", 64),
        config.get_or("mean_bits_d", 1),
        config.get_or("mean_size_n", 4),
        config.get_or("mean_size_d", 1),
    ))
}

pub fn special_random_rational_matrix_unsigned_pair_gen_var_4(
    config: &GenConfig,
) -> It<(RationalMatrix, u64)> {
    Box::new(random_pairs(
        EXAMPLE_SEED,
        &|seed| {
            striped_random_rational_square_matrices(
                seed,
                config.get_or("mean_stripe_n", 32),
                config.get_or("mean_stripe_d", 1),
                config.get_or("mean_bits_n", 16),
                config.get_or("mean_bits_d", 1),
                config.get_or("mean_size_n", 2),
                config.get_or("mean_size_d", 1),
            )
        },
        &|seed| random_unsigned_inclusive_range(seed, 0, 12),
    ))
}

pub fn special_random_rational_matrix_pair_gen(
    config: &GenConfig,
) -> It<(RationalMatrix, RationalMatrix)> {
    Box::new(random_pairs_from_single(
        special_random_rational_matrix_gen(config),
    ))
}

pub fn special_random_rational_matrix_rational_pair_gen(
    config: &GenConfig,
) -> It<(RationalMatrix, Rational)> {
    Box::new(random_pairs(
        EXAMPLE_SEED,
        &|seed| {
            striped_random_rational_matrices(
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
            striped_random_rationals(
                seed,
                config.get_or("mean_stripe_n", 32),
                config.get_or("mean_stripe_d", 1),
                config.get_or("mean_bits_n", 64),
                config.get_or("mean_bits_d", 1),
            )
        },
    ))
}

// All `(a, c)` where `a` is a `RationalMatrix` and `c` is a nonzero `Rational`.
pub fn special_random_rational_matrix_rational_pair_gen_var_1(
    config: &GenConfig,
) -> It<(RationalMatrix, Rational)> {
    Box::new(random_pairs(
        EXAMPLE_SEED,
        &|seed| {
            striped_random_rational_matrices(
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
            striped_random_nonzero_rationals(
                seed,
                config.get_or("mean_stripe_n", 32),
                config.get_or("mean_stripe_d", 1),
                config.get_or("mean_bits_n", 64),
                config.get_or("mean_bits_d", 1),
            )
        },
    ))
}

pub fn special_random_rational_matrix_unsigned_rational_triple_gen_var_1(
    config: &GenConfig,
) -> It<(RationalMatrix, u64, Rational)> {
    Box::new(
        special_random_rational_matrix_rational_pair_gen(config)
            .filter(|(a, _)| a.height() == a.width())
            .flat_map(|(a, d)| (0..a.height()).map(move |r| (a.clone(), r, d.clone()))),
    )
}

pub fn special_random_rational_matrix_triple_gen(
    config: &GenConfig,
) -> It<(RationalMatrix, RationalMatrix, RationalMatrix)> {
    Box::new(random_triples_from_single(
        special_random_rational_matrix_gen(config),
    ))
}

// Pairs of matrices of the same random shape.
pub fn special_random_rational_matrix_pair_gen_var_1(
    config: &GenConfig,
) -> It<(RationalMatrix, RationalMatrix)> {
    let mut xs = striped_random_rationals(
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
            let a = RationalMatrix::from_owned_elements(height, width, (&mut xs).take(n).collect());
            let b = RationalMatrix::from_owned_elements(height, width, (&mut xs).take(n).collect());
            (a, b)
        }),
    )
}

pub fn special_random_rational_matrix_rational_matrix_rational_triple_gen_var_1(
    config: &GenConfig,
) -> It<(RationalMatrix, RationalMatrix, Rational)> {
    Box::new(
        special_random_rational_matrix_pair_gen_var_1(config)
            .zip(striped_random_rationals(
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
pub fn special_random_rational_matrix_pair_gen_var_2(
    config: &GenConfig,
) -> It<(RationalMatrix, RationalMatrix)> {
    let mut xs = striped_random_rationals(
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
            let a = RationalMatrix::from_owned_elements(h1, width, (&mut xs).take(n).collect());
            let n = usize::exact_from(h2 * width);
            let b = RationalMatrix::from_owned_elements(h2, width, (&mut xs).take(n).collect());
            (a, b)
        }),
    )
}

// Pairs of matrices of the same random height, with random widths.
pub fn special_random_rational_matrix_pair_gen_var_3(
    config: &GenConfig,
) -> It<(RationalMatrix, RationalMatrix)> {
    let mut xs = striped_random_rationals(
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
            let a = RationalMatrix::from_owned_elements(height, w1, (&mut xs).take(n).collect());
            let n = usize::exact_from(height * w2);
            let b = RationalMatrix::from_owned_elements(height, w2, (&mut xs).take(n).collect());
            (a, b)
        }),
    )
}

// Pairs of a square matrix of random dimension and a matrix of the same height, with small
// elements, for linear algebra.
pub fn special_random_rational_matrix_pair_gen_var_5(
    config: &GenConfig,
) -> It<(RationalMatrix, RationalMatrix)> {
    let mut xs = striped_random_rationals(
        EXAMPLE_SEED.fork("elements"),
        config.get_or("mean_stripe_n", 32),
        config.get_or("mean_stripe_d", 1),
        config.get_or("mean_bits_n", 8),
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
            let a = RationalMatrix::from_owned_elements(n, n, (&mut xs).take(len).collect());
            let len = usize::exact_from(n * width);
            let b = RationalMatrix::from_owned_elements(n, width, (&mut xs).take(len).collect());
            (a, b)
        }),
    )
}

// Pairs of matrices of random shapes that can be multiplied.
pub fn special_random_rational_matrix_pair_gen_var_4(
    config: &GenConfig,
) -> It<(RationalMatrix, RationalMatrix)> {
    let mut xs = striped_random_rationals(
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
            let a = RationalMatrix::from_owned_elements(height, inner, (&mut xs).take(n).collect());
            let n = usize::exact_from(inner * width);
            let b = RationalMatrix::from_owned_elements(inner, width, (&mut xs).take(n).collect());
            (a, b)
        }),
    )
}

// Pairs of matrices of random shapes that can be multiplied.
pub fn special_random_integer_matrix_rational_matrix_pair_gen_var_1(
    config: &GenConfig,
) -> It<(IntegerMatrix, RationalMatrix)> {
    let mut xs = striped_random_integers(
        EXAMPLE_SEED.fork("xs"),
        config.get_or("mean_stripe_n", 32),
        config.get_or("mean_stripe_d", 1),
        config.get_or("mean_bits_n", 64),
        config.get_or("mean_bits_d", 1),
    );
    let mut ys = striped_random_rationals(
        EXAMPLE_SEED.fork("ys"),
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
            let b = RationalMatrix::from_owned_elements(inner, width, (&mut ys).take(n).collect());
            (a, b)
        }),
    )
}

// Pairs of matrices of random shapes that can be multiplied.
pub fn special_random_rational_matrix_integer_matrix_pair_gen_var_1(
    config: &GenConfig,
) -> It<(RationalMatrix, IntegerMatrix)> {
    let mut xs = striped_random_rationals(
        EXAMPLE_SEED.fork("xs"),
        config.get_or("mean_stripe_n", 32),
        config.get_or("mean_stripe_d", 1),
        config.get_or("mean_bits_n", 64),
        config.get_or("mean_bits_d", 1),
    );
    let mut ys = striped_random_integers(
        EXAMPLE_SEED.fork("ys"),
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
            let a = RationalMatrix::from_owned_elements(height, inner, (&mut xs).take(n).collect());
            let n = usize::exact_from(inner * width);
            let b = IntegerMatrix::from_owned_elements(inner, width, (&mut ys).take(n).collect());
            (a, b)
        }),
    )
}

// A matrix of random shape and a vector whose dimension is the height of the matrix.
pub fn special_random_rational_matrix_rational_vector_pair_gen_var_2(
    config: &GenConfig,
) -> It<(RationalMatrix, RationalVector)> {
    let mut xs = striped_random_rationals(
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
            let a = RationalMatrix::from_owned_elements(height, width, (&mut xs).take(n).collect());
            let v = RationalVector::from_owned_elements(
                (&mut xs).take(usize::exact_from(height)).collect(),
            );
            (a, v)
        }),
    )
}

// A matrix of random shape and a vector whose dimension is the width of the matrix.
pub fn special_random_rational_matrix_rational_vector_pair_gen_var_1(
    config: &GenConfig,
) -> It<(RationalMatrix, RationalVector)> {
    let mut xs = striped_random_rationals(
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
            let a = RationalMatrix::from_owned_elements(height, width, (&mut xs).take(n).collect());
            let v = RationalVector::from_owned_elements(
                (&mut xs).take(usize::exact_from(width)).collect(),
            );
            (a, v)
        }),
    )
}

// Triples of matrices of the same random shape.
pub fn special_random_rational_matrix_triple_gen_var_1(
    config: &GenConfig,
) -> It<(RationalMatrix, RationalMatrix, RationalMatrix)> {
    let mut xs = striped_random_rationals(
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
            let a = RationalMatrix::from_owned_elements(height, width, (&mut xs).take(n).collect());
            let b = RationalMatrix::from_owned_elements(height, width, (&mut xs).take(n).collect());
            let c = RationalMatrix::from_owned_elements(height, width, (&mut xs).take(n).collect());
            (a, b, c)
        }),
    )
}

pub fn special_random_rational_matrix_unsigned_unsigned_triple_gen(
    config: &GenConfig,
) -> It<(RationalMatrix, u64, u64)> {
    Box::new(
        special_random_rational_matrix_gen(config)
            .zip(random_pairs_from_single(geometric_random_unsigneds::<u64>(
                EXAMPLE_SEED.fork("indices"),
                config.get_or("mean_dimension_n", 4),
                config.get_or("mean_dimension_d", 1),
            )))
            .map(|(m, (i, j))| (m, i, j)),
    )
}

pub fn special_random_rational_matrix_unsigned_unsigned_triple_gen_var_1(
    config: &GenConfig,
) -> It<(RationalMatrix, usize, usize)> {
    Box::new(special_random_rational_matrix_gen(config).flat_map(rational_matrix_positions))
}

pub fn special_random_rational_matrix_unsigned_pair_gen_var_1(
    config: &GenConfig,
) -> It<(RationalMatrix, u64)> {
    Box::new(
        special_random_rational_matrix_gen(config)
            .flat_map(|m| (0..m.height()).map(move |i| (m.clone(), i))),
    )
}

pub fn special_random_rational_matrix_unsigned_pair_gen_var_2(
    config: &GenConfig,
) -> It<(RationalMatrix, u64)> {
    Box::new(
        special_random_rational_matrix_gen(config)
            .flat_map(|m| (0..m.width()).map(move |i| (m.clone(), i))),
    )
}

pub fn special_random_rational_matrix_signed_pair_gen_var_1<T: PrimitiveSigned>(
    config: &GenConfig,
) -> It<(RationalMatrix, T)> {
    Box::new(random_pairs(
        EXAMPLE_SEED,
        &|seed| {
            striped_random_rational_matrices(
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

pub fn special_random_rational_matrix_signed_pair_gen_var_2(
    config: &GenConfig,
) -> It<(RationalMatrix, i64)> {
    Box::new(
        random_pairs(
            EXAMPLE_SEED,
            &|seed| {
                striped_random_rational_square_matrices(
                    seed,
                    config.get_or("mean_stripe_n", 32),
                    config.get_or("mean_stripe_d", 1),
                    config.get_or("mean_bits_n", 16),
                    config.get_or("mean_bits_d", 1),
                    config.get_or("mean_size_n", 2),
                    config.get_or("mean_size_d", 1),
                )
            },
            &|seed| random_signed_inclusive_range(seed, -12, 12),
        )
        .filter(|(a, exp)| *exp >= 0 || a.determinant_sign() != Equal),
    )
}

pub fn special_random_rational_matrix_unsigned_pair_gen_var_3<T: PrimitiveUnsigned>(
    config: &GenConfig,
) -> It<(RationalMatrix, T)> {
    Box::new(random_pairs(
        EXAMPLE_SEED,
        &|seed| {
            striped_random_rational_matrices(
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

pub fn special_random_rational_matrix_unsigned_rational_vector_triple_gen_var_1(
    config: &GenConfig,
) -> It<(RationalMatrix, u64, RationalVector)> {
    let mut xs = striped_random_rationals(
        EXAMPLE_SEED.fork("vector"),
        config.get_or("mean_stripe_n", 32),
        config.get_or("mean_stripe_d", 1),
        config.get_or("mean_bits_n", 64),
        config.get_or("mean_bits_d", 1),
    );
    Box::new(
        special_random_rational_matrix_unsigned_pair_gen_var_1(config).map(move |(m, i)| {
            let v = (&mut xs).take(usize::exact_from(m.width())).collect();
            (m, i, v)
        }),
    )
}

pub fn special_random_rational_matrix_unsigned_rational_vector_triple_gen_var_2(
    config: &GenConfig,
) -> It<(RationalMatrix, u64, RationalVector)> {
    let mut xs = striped_random_rationals(
        EXAMPLE_SEED.fork("vector"),
        config.get_or("mean_stripe_n", 32),
        config.get_or("mean_stripe_d", 1),
        config.get_or("mean_bits_n", 64),
        config.get_or("mean_bits_d", 1),
    );
    Box::new(
        special_random_rational_matrix_unsigned_pair_gen_var_2(config).map(move |(m, i)| {
            let v = (&mut xs).take(usize::exact_from(m.height())).collect();
            (m, i, v)
        }),
    )
}

// -- RationalVector --

pub fn special_random_rational_vector_gen(config: &GenConfig) -> It<RationalVector> {
    Box::new(striped_random_rational_vectors(
        EXAMPLE_SEED,
        config.get_or("mean_stripe_n", 32),
        config.get_or("mean_stripe_d", 1),
        config.get_or("mean_bits_n", 64),
        config.get_or("mean_bits_d", 1),
        config.get_or("mean_length_n", 4),
        config.get_or("mean_length_d", 1),
    ))
}

pub fn special_random_rational_vector_gen_var_1(config: &GenConfig) -> It<RationalVector> {
    Box::new(striped_random_rational_vectors_with_dimension(
        EXAMPLE_SEED,
        3,
        config.get_or("mean_stripe_n", 32),
        config.get_or("mean_stripe_d", 1),
        config.get_or("mean_bits_n", 64),
        config.get_or("mean_bits_d", 1),
    ))
}

pub fn special_random_rational_vector_pair_gen(
    config: &GenConfig,
) -> It<(RationalVector, RationalVector)> {
    Box::new(random_pairs_from_single(striped_random_rational_vectors(
        EXAMPLE_SEED,
        config.get_or("mean_stripe_n", 32),
        config.get_or("mean_stripe_d", 1),
        config.get_or("mean_bits_n", 64),
        config.get_or("mean_bits_d", 1),
        config.get_or("mean_length_n", 4),
        config.get_or("mean_length_d", 1),
    )))
}

pub fn special_random_rational_vector_unsigned_pair_gen_var_1(
    config: &GenConfig,
) -> It<(RationalVector, usize)> {
    Box::new(
        special_random_rational_vector_gen(config)
            .flat_map(|v| (0..v.elements.len()).map(move |i| (v.clone(), i))),
    )
}

pub fn special_random_rational_vector_unsigned_pair_gen_var_2<T: PrimitiveUnsigned>(
    config: &GenConfig,
) -> It<(RationalVector, T)> {
    Box::new(random_pairs(
        EXAMPLE_SEED,
        &|seed| {
            striped_random_rational_vectors(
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

pub fn special_random_rational_vector_signed_pair_gen_var_1<T: PrimitiveSigned>(
    config: &GenConfig,
) -> It<(RationalVector, T)> {
    Box::new(random_pairs(
        EXAMPLE_SEED,
        &|seed| {
            striped_random_rational_vectors(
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

pub fn special_random_rational_vector_integer_vector_pair_gen(
    config: &GenConfig,
) -> It<(RationalVector, IntegerVector)> {
    Box::new(random_pairs(
        EXAMPLE_SEED,
        &|seed| {
            striped_random_rational_vectors(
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
    ))
}

pub fn special_random_rational_vector_natural_vector_pair_gen(
    config: &GenConfig,
) -> It<(RationalVector, NaturalVector)> {
    Box::new(random_pairs(
        EXAMPLE_SEED,
        &|seed| {
            striped_random_rational_vectors(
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

pub fn special_random_rational_vector_unsigned_vector_pair_gen<T: PrimitiveUnsigned>(
    config: &GenConfig,
) -> It<(RationalVector, UnsignedVector<T>)> {
    Box::new(random_pairs(
        EXAMPLE_SEED,
        &|seed| {
            striped_random_rational_vectors(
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

pub fn special_random_rational_vector_triple_gen(
    config: &GenConfig,
) -> It<(RationalVector, RationalVector, RationalVector)> {
    Box::new(random_triples_from_single(striped_random_rational_vectors(
        EXAMPLE_SEED,
        config.get_or("mean_stripe_n", 32),
        config.get_or("mean_stripe_d", 1),
        config.get_or("mean_bits_n", 64),
        config.get_or("mean_bits_d", 1),
        config.get_or("mean_length_n", 4),
        config.get_or("mean_length_d", 1),
    )))
}

pub fn special_random_rational_vector_pair_gen_var_1(
    config: &GenConfig,
) -> It<(RationalVector, RationalVector)> {
    Box::new(
        random_vecs(
            EXAMPLE_SEED,
            &|seed| {
                random_pairs_from_single(striped_random_rationals(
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
                RationalVector { elements: xs },
                RationalVector { elements: ys },
            )
        }),
    )
}

pub fn special_random_rational_vector_rational_vector_rational_triple_gen_var_1(
    config: &GenConfig,
) -> It<(RationalVector, RationalVector, Rational)> {
    Box::new(
        special_random_rational_vector_pair_gen_var_1(config)
            .zip(striped_random_rationals(
                EXAMPLE_SEED.fork("c"),
                config.get_or("mean_stripe_n", 32),
                config.get_or("mean_stripe_d", 1),
                config.get_or("mean_bits_n", 64),
                config.get_or("mean_bits_d", 1),
            ))
            .map(|((v, w), c)| (v, w, c)),
    )
}

pub fn special_random_rational_vector_rational_vector_rational_unsigned_quadruple_gen_var_1(
    config: &GenConfig,
) -> It<(RationalVector, RationalVector, Rational, u64)> {
    Box::new(
        special_random_rational_vector_rational_vector_rational_triple_gen_var_1(config)
            .zip(geometric_random_unsigneds::<u64>(
                EXAMPLE_SEED.fork("bits"),
                config.get_or("mean_small_n", 64),
                config.get_or("mean_small_d", 1),
            ))
            .map(|((v, w, c), bits)| (v, w, c, bits)),
    )
}

pub fn special_random_rational_vector_triple_gen_var_1(
    config: &GenConfig,
) -> It<(RationalVector, RationalVector, RationalVector)> {
    Box::new(
        random_vecs(
            EXAMPLE_SEED,
            &|seed| {
                random_triples_from_single(striped_random_rationals(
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
                RationalVector { elements: xs },
                RationalVector { elements: ys },
                RationalVector { elements: zs },
            )
        }),
    )
}

pub fn special_random_rational_vector_pair_gen_var_2(
    config: &GenConfig,
) -> It<(RationalVector, RationalVector)> {
    Box::new(random_pairs_from_single(
        striped_random_rational_vectors_with_dimension(
            EXAMPLE_SEED,
            3,
            config.get_or("mean_stripe_n", 32),
            config.get_or("mean_stripe_d", 1),
            config.get_or("mean_bits_n", 64),
            config.get_or("mean_bits_d", 1),
        ),
    ))
}

pub fn special_random_rational_vector_triple_gen_var_2(
    config: &GenConfig,
) -> It<(RationalVector, RationalVector, RationalVector)> {
    Box::new(random_triples_from_single(
        striped_random_rational_vectors_with_dimension(
            EXAMPLE_SEED,
            3,
            config.get_or("mean_stripe_n", 32),
            config.get_or("mean_stripe_d", 1),
            config.get_or("mean_bits_n", 64),
            config.get_or("mean_bits_d", 1),
        ),
    ))
}

pub fn special_random_rational_vector_rational_pair_gen(
    config: &GenConfig,
) -> It<(RationalVector, Rational)> {
    Box::new(random_pairs(
        EXAMPLE_SEED,
        &|seed| {
            striped_random_rational_vectors(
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
            striped_random_rationals(
                seed,
                config.get_or("mean_stripe_n", 32),
                config.get_or("mean_stripe_d", 1),
                config.get_or("mean_bits_n", 64),
                config.get_or("mean_bits_d", 1),
            )
        },
    ))
}

pub fn special_random_rational_vector_rational_pair_gen_var_1(
    config: &GenConfig,
) -> It<(RationalVector, Rational)> {
    Box::new(random_pairs(
        EXAMPLE_SEED,
        &|seed| {
            striped_random_rational_vectors(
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
            striped_random_nonzero_rationals(
                seed,
                config.get_or("mean_stripe_n", 32),
                config.get_or("mean_stripe_d", 1),
                config.get_or("mean_bits_n", 64),
                config.get_or("mean_bits_d", 1),
            )
        },
    ))
}

// -- Vec<Rational> --

pub fn special_random_rational_vec_gen(config: &GenConfig) -> It<Vec<Rational>> {
    Box::new(random_vecs(
        EXAMPLE_SEED,
        &|seed| {
            striped_random_rationals(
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

pub fn special_random_rational_polynomial_gen(config: &GenConfig) -> It<RationalPolynomial> {
    Box::new(striped_random_rational_polynomials(
        EXAMPLE_SEED,
        config.get_or("mean_stripe_n", 32),
        config.get_or("mean_stripe_d", 1),
        config.get_or("mean_bits_n", 64),
        config.get_or("mean_bits_d", 1),
        config.get_or("mean_length_n", 4),
        config.get_or("mean_length_d", 1),
    ))
}
pub fn special_random_rational_polynomial_pair_gen(
    config: &GenConfig,
) -> It<(RationalPolynomial, RationalPolynomial)> {
    Box::new(random_pairs_from_single(
        striped_random_rational_polynomials(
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

pub fn special_random_rational_polynomial_pair_gen_var_6(
    config: &GenConfig,
) -> It<(RationalPolynomial, RationalPolynomial)> {
    let mut polynomials = striped_random_rational_polynomials(
        EXAMPLE_SEED.fork("polynomials"),
        config.get_or("mean_stripe_n", 32),
        config.get_or("mean_stripe_d", 1),
        config.get_or("mean_bits_n", 64),
        config.get_or("mean_bits_d", 1),
        config.get_or("mean_length_n", 4),
        config.get_or("mean_length_d", 1),
    );
    let mut factors = striped_random_rational_polynomials(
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
        if c == RationalPolynomial::ZERO {
            (p, q)
        } else {
            (p * &c, q * c)
        }
    }))
}

// Pairs `(p * q, q)` of `RationalPolynomial`s where `q` is not constant.
pub fn special_random_rational_polynomial_pair_gen_var_5(
    config: &GenConfig,
) -> It<(RationalPolynomial, RationalPolynomial)> {
    Box::new(
        special_random_rational_polynomial_pair_gen(config)
            .filter(|(_, q)| q.len() > 1)
            .map(|(p, q)| (p * &q, q)),
    )
}

// Pairs `(p * q, q)` of `RationalPolynomial`s where `q` is nonzero.
pub fn special_random_rational_polynomial_pair_gen_var_4(
    config: &GenConfig,
) -> It<(RationalPolynomial, RationalPolynomial)> {
    Box::new(
        special_random_rational_polynomial_pair_gen(config)
            .filter(|(_, q)| q.len() != 0)
            .map(|(p, q)| (p * &q, q)),
    )
}

// Pairs of `RationalPolynomial`s where the second is nonzero.
pub fn special_random_rational_polynomial_pair_gen_var_3(
    config: &GenConfig,
) -> It<(RationalPolynomial, RationalPolynomial)> {
    Box::new(special_random_rational_polynomial_pair_gen(config).filter(|(_, q)| q.len() != 0))
}

pub fn special_random_rational_polynomial_pair_gen_var_1(
    config: &GenConfig,
) -> It<(RationalPolynomial, RationalPolynomial)> {
    Box::new(random_pairs(
        EXAMPLE_SEED,
        &|seed| {
            striped_random_rational_polynomials_min_degree(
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
            striped_random_rational_polynomials_min_degree(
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

pub fn special_random_rational_polynomial_pair_gen_var_2(
    config: &GenConfig,
) -> It<(RationalPolynomial, RationalPolynomial)> {
    Box::new(
        random_triples(
            EXAMPLE_SEED,
            &|seed| {
                striped_random_rational_polynomials_min_degree(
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
                striped_random_rationals(
                    seed,
                    config.get_or("mean_stripe_n", 32),
                    config.get_or("mean_stripe_d", 1),
                    config.get_or("mean_bits_n", 64),
                    config.get_or("mean_bits_d", 1),
                )
            },
            &|seed| {
                striped_random_nonzero_rationals(
                    seed,
                    config.get_or("mean_stripe_n", 32),
                    config.get_or("mean_stripe_d", 1),
                    config.get_or("mean_bits_n", 64),
                    config.get_or("mean_bits_d", 1),
                )
            },
        )
        .map(|(p, a, b)| (p, RationalPolynomial::from_coefficients_asc(vec![a, b]))),
    )
}

pub fn special_random_rational_polynomial_rational_polynomial_unsigned_triple_gen_var_1(
    config: &GenConfig,
) -> It<(RationalPolynomial, RationalPolynomial, u64)> {
    Box::new(random_triples_xxy(
        EXAMPLE_SEED,
        &|seed| {
            striped_random_rational_polynomials(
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

// Triples `(p, q, len)` where the constant coefficient of `q` is nonzero and `len` is at most 19.
pub fn special_random_rational_polynomial_rational_polynomial_unsigned_triple_gen_var_4(
    config: &GenConfig,
) -> It<(RationalPolynomial, RationalPolynomial, u64)> {
    Box::new(
        special_random_rational_polynomial_rational_polynomial_unsigned_triple_gen_var_1(config)
            .filter(|(_, q, _)| q.coefficient(0) != 0u32),
    )
}

// Triples `(p, q, len)` where `q` has constant coefficient 0 and `len` is at most 19.
pub fn special_random_rational_polynomial_rational_polynomial_unsigned_triple_gen_var_2(
    config: &GenConfig,
) -> It<(RationalPolynomial, RationalPolynomial, u64)> {
    Box::new(
        random_triples_xxy(
            EXAMPLE_SEED,
            &|seed| {
                striped_random_rational_polynomials(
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
pub fn special_random_rational_polynomial_rational_polynomial_unsigned_triple_gen_var_3(
    config: &GenConfig,
) -> It<(RationalPolynomial, RationalPolynomial, u64)> {
    Box::new(
        random_triples_xxy(
            EXAMPLE_SEED,
            &|seed| {
                striped_random_rational_polynomials(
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

pub fn special_random_rational_polynomial_triple_gen(
    config: &GenConfig,
) -> It<(RationalPolynomial, RationalPolynomial, RationalPolynomial)> {
    Box::new(random_triples_from_single(
        striped_random_rational_polynomials(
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

pub fn special_random_rational_polynomial_unsigned_polynomial_pair_gen<T: PrimitiveUnsigned>(
    config: &GenConfig,
) -> It<(RationalPolynomial, UnsignedPolynomial<T>)> {
    Box::new(random_pairs(
        EXAMPLE_SEED,
        &|seed| {
            striped_random_rational_polynomials(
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

pub fn special_random_rational_polynomial_unsigned_polynomial_unsigned_triple_gen_var_1<
    T: PrimitiveUnsigned,
>(
    config: &GenConfig,
) -> It<(RationalPolynomial, UnsignedPolynomial<T>, u64)> {
    Box::new(random_triples(
        EXAMPLE_SEED,
        &|seed| {
            striped_random_rational_polynomials(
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

pub fn special_random_rational_polynomial_integer_polynomial_pair_gen(
    config: &GenConfig,
) -> It<(RationalPolynomial, IntegerPolynomial)> {
    Box::new(random_pairs(
        EXAMPLE_SEED,
        &|seed| {
            striped_random_rational_polynomials(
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
    ))
}

pub fn special_random_rational_polynomial_integer_polynomial_unsigned_triple_gen_var_1(
    config: &GenConfig,
) -> It<(RationalPolynomial, IntegerPolynomial, u64)> {
    Box::new(random_triples(
        EXAMPLE_SEED,
        &|seed| {
            striped_random_rational_polynomials(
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

pub fn special_random_integer_polynomial_rational_pair_gen(
    config: &GenConfig,
) -> It<(IntegerPolynomial, Rational)> {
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
            striped_random_rationals(
                seed,
                config.get_or("mean_stripe_n", 32),
                config.get_or("mean_stripe_d", 1),
                config.get_or("mean_bits_n", 64),
                config.get_or("mean_bits_d", 1),
            )
        },
    ))
}

pub fn special_random_integer_polynomial_rational_vec_pair_gen(
    config: &GenConfig,
) -> It<(IntegerPolynomial, Vec<Rational>)> {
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
                    striped_random_rationals(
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

pub fn special_random_integer_polynomial_rational_pair_gen_var_1(
    config: &GenConfig,
) -> It<(IntegerPolynomial, Rational)> {
    Box::new(random_pairs(
        EXAMPLE_SEED,
        &|seed| {
            striped_random_integer_polynomials_min_degree(
                seed,
                40,
                config.get_or("mean_stripe_n", 32),
                config.get_or("mean_stripe_d", 1),
                config.get_or("mean_bits_n", 64),
                config.get_or("mean_bits_d", 1),
                config.get_or("mean_length_n", 64),
                config.get_or("mean_length_d", 1),
            )
        },
        &|seed| {
            striped_random_rationals(
                seed,
                config.get_or("mean_stripe_n", 4),
                config.get_or("mean_stripe_d", 1),
                config.get_or("mean_small_bits_n", 8),
                config.get_or("mean_small_bits_d", 1),
            )
        },
    ))
}

pub fn special_random_rational_polynomial_natural_polynomial_pair_gen(
    config: &GenConfig,
) -> It<(RationalPolynomial, NaturalPolynomial)> {
    Box::new(random_pairs(
        EXAMPLE_SEED,
        &|seed| {
            striped_random_rational_polynomials(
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

pub fn special_random_rational_polynomial_natural_polynomial_unsigned_triple_gen_var_1(
    config: &GenConfig,
) -> It<(RationalPolynomial, NaturalPolynomial, u64)> {
    Box::new(random_triples(
        EXAMPLE_SEED,
        &|seed| {
            striped_random_rational_polynomials(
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

pub fn special_random_rational_polynomial_gaussian_rational_pair_gen(
    config: &GenConfig,
) -> It<(RationalPolynomial, GaussianRational)> {
    Box::new(random_pairs(
        EXAMPLE_SEED,
        &|seed| {
            striped_random_rational_polynomials(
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
            striped_random_gaussian_rationals(
                seed,
                config.get_or("mean_stripe_n", 32),
                config.get_or("mean_stripe_d", 1),
                config.get_or("mean_bits_n", 64),
                config.get_or("mean_bits_d", 1),
            )
        },
    ))
}

pub fn special_random_rational_polynomial_gaussian_integer_pair_gen(
    config: &GenConfig,
) -> It<(RationalPolynomial, GaussianInteger)> {
    Box::new(random_pairs(
        EXAMPLE_SEED,
        &|seed| {
            striped_random_rational_polynomials(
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

pub fn special_random_rational_polynomial_rational_pair_gen(
    config: &GenConfig,
) -> It<(RationalPolynomial, Rational)> {
    Box::new(random_pairs(
        EXAMPLE_SEED,
        &|seed| {
            striped_random_rational_polynomials(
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
            striped_random_rationals(
                seed,
                config.get_or("mean_stripe_n", 32),
                config.get_or("mean_stripe_d", 1),
                config.get_or("mean_bits_n", 64),
                config.get_or("mean_bits_d", 1),
            )
        },
    ))
}

pub fn special_random_rational_polynomial_rational_pair_gen_var_1(
    config: &GenConfig,
) -> It<(RationalPolynomial, Rational)> {
    Box::new(random_pairs(
        EXAMPLE_SEED,
        &|seed| {
            striped_random_rational_polynomials_min_degree(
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
            striped_random_rationals(
                seed,
                config.get_or("mean_stripe_n", 32),
                config.get_or("mean_stripe_d", 1),
                config.get_or("mean_bits_n", 64),
                config.get_or("mean_bits_d", 1),
            )
        },
    ))
}

pub fn special_random_rational_polynomial_rational_pair_gen_var_2(
    config: &GenConfig,
) -> It<(RationalPolynomial, Rational)> {
    Box::new(random_pairs(
        EXAMPLE_SEED,
        &|seed| {
            striped_random_rational_polynomials(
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
            .map(Rational::from)
        },
    ))
}

pub fn special_random_rational_polynomial_rational_rational_triple_gen(
    config: &GenConfig,
) -> It<(RationalPolynomial, Rational, Rational)> {
    Box::new(random_triples_xyy(
        EXAMPLE_SEED,
        &|seed| {
            striped_random_rational_polynomials(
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
            striped_random_rationals(
                seed,
                config.get_or("mean_stripe_n", 32),
                config.get_or("mean_stripe_d", 1),
                config.get_or("mean_bits_n", 64),
                config.get_or("mean_bits_d", 1),
            )
        },
    ))
}

pub fn special_random_rational_polynomial_rational_vec_pair_gen(
    config: &GenConfig,
) -> It<(RationalPolynomial, Vec<Rational>)> {
    Box::new(random_pairs(
        EXAMPLE_SEED,
        &|seed| {
            striped_random_rational_polynomials(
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
                    striped_random_rationals(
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

pub fn special_random_rational_polynomial_integer_pair_gen(
    config: &GenConfig,
) -> It<(RationalPolynomial, Integer)> {
    Box::new(random_pairs(
        EXAMPLE_SEED,
        &|seed| {
            striped_random_rational_polynomials(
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

pub fn special_random_rational_polynomial_integer_vec_pair_gen(
    config: &GenConfig,
) -> It<(RationalPolynomial, Vec<Integer>)> {
    Box::new(random_pairs(
        EXAMPLE_SEED,
        &|seed| {
            striped_random_rational_polynomials(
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

pub fn special_random_rational_polynomial_natural_pair_gen(
    config: &GenConfig,
) -> It<(RationalPolynomial, Natural)> {
    Box::new(random_pairs(
        EXAMPLE_SEED,
        &|seed| {
            striped_random_rational_polynomials(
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

pub fn special_random_rational_polynomial_natural_pair_gen_var_1(
    config: &GenConfig,
) -> It<(RationalPolynomial, Natural)> {
    Box::new(random_pairs(
        EXAMPLE_SEED,
        &|seed| {
            striped_random_rational_polynomials(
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

pub fn special_random_rational_polynomial_integer_polynomial_natural_triple_gen_var_1(
    config: &GenConfig,
) -> It<(RationalPolynomial, IntegerPolynomial, Natural)> {
    Box::new(random_triples(
        EXAMPLE_SEED,
        &|seed| {
            striped_random_rational_polynomials(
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

pub fn special_random_rational_polynomial_unsigned_pair_gen<T: PrimitiveUnsigned>(
    config: &GenConfig,
) -> It<(RationalPolynomial, T)> {
    Box::new(random_pairs(
        EXAMPLE_SEED,
        &|seed| {
            striped_random_rational_polynomials(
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

pub fn special_random_rational_polynomial_signed_pair_gen<T: PrimitiveSigned>(
    config: &GenConfig,
) -> It<(RationalPolynomial, T)> {
    Box::new(random_pairs(
        EXAMPLE_SEED,
        &|seed| {
            striped_random_rational_polynomials(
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

pub fn special_random_rational_polynomial_unsigned_pair_gen_var_1(
    config: &GenConfig,
) -> It<(RationalPolynomial, u64)> {
    Box::new(random_pairs(
        EXAMPLE_SEED,
        &|seed| {
            striped_random_rational_polynomials(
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

// Pairs `(p, len)` where the constant coefficient of `p` is nonzero and `len` is at most 19.
pub fn special_random_rational_polynomial_unsigned_pair_gen_var_4(
    config: &GenConfig,
) -> It<(RationalPolynomial, u64)> {
    Box::new(
        special_random_rational_polynomial_unsigned_pair_gen_var_1(config)
            .filter(|(p, _)| p.coefficient(0) != 0u32),
    )
}

pub fn special_random_rational_polynomial_unsigned_unsigned_triple_gen_var_2(
    config: &GenConfig,
) -> It<(RationalPolynomial, u64, u64)> {
    Box::new(
        random_triples_xyy(
            EXAMPLE_SEED,
            &|seed| {
                striped_random_rational_polynomials(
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

pub fn special_random_rational_polynomial_unsigned_unsigned_triple_gen_var_1(
    config: &GenConfig,
) -> It<(RationalPolynomial, u64, u64)> {
    Box::new(random_triples(
        EXAMPLE_SEED,
        &|seed| {
            striped_random_rational_polynomials(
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
                config.get_or("mean_small_n", 8),
                config.get_or("mean_small_d", 1),
            )
        },
    ))
}

pub fn special_random_rational_polynomial_unsigned_pair_gen_var_2(
    config: &GenConfig,
) -> It<(RationalPolynomial, u64)> {
    Box::new(
        special_random_rational_polynomial_unsigned_pair_gen_var_1(config)
            .filter(|&(_, k)| k != 0)
            .map(|(p, k)| (p.compose_power_of_x(k), k)),
    )
}

pub fn special_random_rational_polynomial_unsigned_pair_gen_var_3<T: PrimitiveUnsigned>(
    config: &GenConfig,
) -> It<(RationalPolynomial, T)> {
    Box::new(random_pairs(
        EXAMPLE_SEED,
        &|seed| {
            striped_random_rational_polynomials(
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

pub fn special_random_rational_polynomial_signed_pair_gen_var_1<T: PrimitiveSigned>(
    config: &GenConfig,
) -> It<(RationalPolynomial, T)> {
    Box::new(random_pairs(
        EXAMPLE_SEED,
        &|seed| {
            striped_random_rational_polynomials(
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

// Square matrices with small elements, for linear algebra.
pub fn special_random_rational_matrix_gen_var_2(config: &GenConfig) -> It<RationalMatrix> {
    Box::new(striped_random_rational_square_matrices(
        EXAMPLE_SEED,
        config.get_or("mean_stripe_n", 32),
        config.get_or("mean_stripe_d", 1),
        config.get_or("mean_bits_n", 8),
        config.get_or("mean_bits_d", 1),
        config.get_or("mean_size_n", 4),
        config.get_or("mean_size_d", 1),
    ))
}

pub fn special_random_rational_matrix_unsigned_unsigned_triple_gen_var_4(
    config: &GenConfig,
) -> It<(RationalMatrix, u64, u64)> {
    Box::new(special_random_rational_matrix_gen_var_2(config).flat_map(square_matrix_positions))
}

pub fn special_random_rational_matrix_gen_var_4(config: &GenConfig) -> It<RationalMatrix> {
    Box::new(special_random_rational_matrix_gen_var_2(config).filter(|a| a.height() <= 8))
}

// Pairs of matrices with the same height and small elements, for linear algebra.
pub fn special_random_rational_matrix_pair_gen_var_6(
    config: &GenConfig,
) -> It<(RationalMatrix, RationalMatrix)> {
    let mut xs = striped_random_rationals(
        EXAMPLE_SEED.fork("elements"),
        config.get_or("mean_stripe_n", 32),
        config.get_or("mean_stripe_d", 1),
        config.get_or("mean_bits_n", 8),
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
            let a = RationalMatrix::from_owned_elements(height, w1, (&mut xs).take(n).collect());
            let n = usize::exact_from(height * w2);
            let b = RationalMatrix::from_owned_elements(height, w2, (&mut xs).take(n).collect());
            (a, b)
        }),
    )
}

// Pairs of a matrix and a vector whose dimension is its height, with small elements, for linear
// algebra.
pub fn special_random_rational_matrix_rational_vector_pair_gen_var_3(
    config: &GenConfig,
) -> It<(RationalMatrix, RationalVector)> {
    let mut xs = striped_random_rationals(
        EXAMPLE_SEED.fork("elements"),
        config.get_or("mean_stripe_n", 32),
        config.get_or("mean_stripe_d", 1),
        config.get_or("mean_bits_n", 8),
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
            let a = RationalMatrix::from_owned_elements(height, width, (&mut xs).take(n).collect());
            let v = RationalVector::from_owned_elements(
                (&mut xs).take(usize::exact_from(height)).collect(),
            );
            (a, v)
        }),
    )
}

// Matrices of any shape with small elements, for linear algebra.
pub fn special_random_rational_matrix_gen_var_3(config: &GenConfig) -> It<RationalMatrix> {
    Box::new(striped_random_rational_matrices(
        EXAMPLE_SEED,
        config.get_or("mean_stripe_n", 32),
        config.get_or("mean_stripe_d", 1),
        config.get_or("mean_bits_n", 8),
        config.get_or("mean_bits_d", 1),
        config.get_or("mean_dimension_n", 4),
        config.get_or("mean_dimension_d", 1),
    ))
}

// Triples `(a, r, d)` where `a` is a nonempty square matrix with small elements, `r` is one of its
// row indices, chosen at random, and `d` is a small `Rational`, for linear algebra.
pub fn special_random_rational_matrix_unsigned_rational_triple_gen_var_2(
    config: &GenConfig,
) -> It<(RationalMatrix, u64, Rational)> {
    let mut indices = random_primitive_ints::<u64>(EXAMPLE_SEED.fork("indices"));
    Box::new(
        random_pairs(
            EXAMPLE_SEED,
            &|seed| {
                striped_random_rational_square_matrices(
                    seed,
                    config.get_or("mean_stripe_n", 32),
                    config.get_or("mean_stripe_d", 1),
                    config.get_or("mean_bits_n", 8),
                    config.get_or("mean_bits_d", 1),
                    config.get_or("mean_size_n", 4),
                    config.get_or("mean_size_d", 1),
                )
            },
            &|seed| {
                striped_random_rationals(
                    seed,
                    config.get_or("mean_stripe_n", 32),
                    config.get_or("mean_stripe_d", 1),
                    config.get_or("mean_bits_n", 8),
                    config.get_or("mean_bits_d", 1),
                )
            },
        )
        .filter(|(a, _)| a.height() != 0)
        .map(move |(a, d)| {
            let r = indices.next().unwrap() % a.height();
            (a, r, d)
        }),
    )
}

pub fn special_random_rational_polynomial_unsigned_pair_gen_var_5(
    config: &GenConfig,
) -> It<(RationalPolynomial, u64)> {
    Box::new(
        special_random_rational_polynomial_unsigned_pair_gen_var_4(config)
            .map(|(q, len)| (q.mul_power_of_x(1), len)),
    )
}

// -- (RationalPolynomial, RationalMatrix) --

pub fn special_random_rational_polynomial_rational_matrix_pair_gen_var_1(
    config: &GenConfig,
) -> It<(RationalPolynomial, RationalMatrix)> {
    Box::new(
        random_pairs(
            EXAMPLE_SEED,
            &|seed| {
                striped_random_rational_polynomials(
                    seed,
                    config.get_or("mean_stripe_n", 32),
                    config.get_or("mean_stripe_d", 1),
                    config.get_or("mean_bits_n", 8),
                    config.get_or("mean_bits_d", 1),
                    config.get_or("mean_length_n", 4),
                    config.get_or("mean_length_d", 1),
                )
            },
            &|seed| {
                striped_random_rational_square_matrices(
                    seed,
                    config.get_or("mean_stripe_n", 32),
                    config.get_or("mean_stripe_d", 1),
                    config.get_or("mean_bits_n", 8),
                    config.get_or("mean_bits_d", 1),
                    config.get_or("mean_size_n", 4),
                    config.get_or("mean_size_d", 1),
                )
            },
        )
        .filter(|(_, a)| a.height() <= 8),
    )
}
