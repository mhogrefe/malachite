// Copyright © 2026 Mikhail Hogrefe
//
// This file is part of Malachite.
//
// Malachite is free software: you can redistribute it and/or modify it under the terms of the GNU
// Lesser General Public License (LGPL) as published by the Free Software Foundation; either version
// 3 of the License, or (at your option) any later version. See <https://www.gnu.org/licenses/>.

use crate::Rational;
use crate::gaussian_rational::GaussianRational;
use crate::gaussian_rational::exhaustive::{
    exhaustive_gaussian_rationals, exhaustive_imaginary_gaussian_rationals,
    exhaustive_real_gaussian_rationals,
};
use crate::rational::exhaustive::{
    exhaustive_negative_rationals, exhaustive_non_negative_rationals, exhaustive_nonzero_rationals,
    exhaustive_positive_rationals, exhaustive_rationals,
};
use crate::rational_matrix::RationalMatrix;
use crate::rational_matrix::exhaustive::{
    exhaustive_rational_matrices, exhaustive_rational_matrices_with_dimensions,
    exhaustive_rational_square_matrices,
};
use crate::rational_polynomial::RationalPolynomial;
use crate::rational_polynomial::exhaustive::{
    exhaustive_rational_polynomials, exhaustive_rational_polynomials_min_degree,
};
use crate::rational_vector::RationalVector;
use crate::rational_vector::exhaustive::{
    exhaustive_rational_vectors, exhaustive_rational_vectors_with_dimension,
};
use crate::test_util::extra_variadic::{
    exhaustive_ordered_unique_triples, exhaustive_quadruples_from_single,
    exhaustive_quadruples_xxxy_custom_output, exhaustive_quadruples_xxyz,
    exhaustive_quadruples_xyyy, exhaustive_triples_from_single, exhaustive_triples_xxy,
    exhaustive_triples_xxy_custom_output,
};
use crate::test_util::generators::rational_matrix_positions;
use itertools::Itertools;
use malachite_base::iterators::bit_distributor::BitDistributorOutputType;
use malachite_base::matrix::Matrix;
use malachite_base::num::arithmetic::traits::{IsPowerOf2, Square};
use malachite_base::num::basic::floats::PrimitiveFloat;
use malachite_base::num::basic::integers::PrimitiveInt;
use malachite_base::num::basic::signeds::PrimitiveSigned;
use malachite_base::num::basic::traits::{One, Two};
use malachite_base::num::basic::unsigneds::PrimitiveUnsigned;
use malachite_base::num::comparison::traits::PartialOrdAbs;
use malachite_base::num::conversion::string::options::ToSciOptions;
use malachite_base::num::conversion::string::options::exhaustive::exhaustive_to_sci_options;
use malachite_base::num::conversion::traits::{ConvertibleFrom, ExactFrom, IsInteger, ToSci};
use malachite_base::num::exhaustive::{
    exhaustive_finite_primitive_floats, exhaustive_nonzero_finite_primitive_floats,
    exhaustive_nonzero_signeds, exhaustive_positive_primitive_ints, exhaustive_primitive_floats,
    exhaustive_signeds, exhaustive_unsigneds, primitive_int_increasing_inclusive_range,
};
use malachite_base::num::linear_algebra::traits::DeterminantSign;
use malachite_base::num::logic::traits::SignificantBits;
use malachite_base::options::exhaustive::exhaustive_options;
use malachite_base::polynomial::Polynomial;
use malachite_base::polynomial::arithmetic::traits::{ComposePowerOfX, MulPowerOfX};
use malachite_base::rounding_modes::RoundingMode::{self, *};
use malachite_base::rounding_modes::exhaustive::exhaustive_rounding_modes;
use malachite_base::test_util::generators::common::{It, reshape_2_1_to_3};
use malachite_base::test_util::generators::exhaustive::{
    exhaustive_dependent_pairs_from_fn, exhaustive_index_vecs, exhaustive_tuples_by_dimension,
    exhaustive_window_bounds,
};
use malachite_base::test_util::generators::{
    exhaustive_pairs_big_small, exhaustive_pairs_big_tiny, square_matrix_positions,
};
use malachite_base::tuples::exhaustive::{
    exhaustive_ordered_unique_pairs, exhaustive_pairs, exhaustive_pairs_from_single,
    exhaustive_triples, exhaustive_triples_custom_output, exhaustive_triples_xyy,
    exhaustive_triples_xyy_custom_output, lex_pairs,
};
use malachite_base::unsigned_matrix::UnsignedMatrix;
use malachite_base::unsigned_matrix::exhaustive::exhaustive_unsigned_matrices;
use malachite_base::unsigned_polynomial::UnsignedPolynomial;
use malachite_base::unsigned_polynomial::exhaustive::exhaustive_unsigned_polynomials;
use malachite_base::unsigned_vector::UnsignedVector;
use malachite_base::unsigned_vector::exhaustive::exhaustive_unsigned_vectors;
use malachite_base::vecs::exhaustive::exhaustive_vecs;
use malachite_nz::gaussian_integer::GaussianInteger;
use malachite_nz::gaussian_integer::exhaustive::exhaustive_gaussian_integers;
use malachite_nz::integer::Integer;
use malachite_nz::integer::exhaustive::exhaustive_integers;
use malachite_nz::integer_matrix::IntegerMatrix;
use malachite_nz::integer_matrix::exhaustive::{
    exhaustive_integer_matrices, exhaustive_integer_matrices_with_dimensions,
};
use malachite_nz::integer_polynomial::IntegerPolynomial;
use malachite_nz::integer_polynomial::exhaustive::{
    exhaustive_integer_polynomials, exhaustive_integer_polynomials_min_degree,
};
use malachite_nz::integer_vector::IntegerVector;
use malachite_nz::integer_vector::exhaustive::exhaustive_integer_vectors;
use malachite_nz::natural::Natural;
use malachite_nz::natural::exhaustive::{
    exhaustive_natural_range_to_infinity, exhaustive_naturals, exhaustive_positive_naturals,
};
use malachite_nz::natural_matrix::NaturalMatrix;
use malachite_nz::natural_matrix::exhaustive::exhaustive_natural_matrices;
use malachite_nz::natural_polynomial::NaturalPolynomial;
use malachite_nz::natural_polynomial::exhaustive::exhaustive_natural_polynomials;
use malachite_nz::natural_vector::NaturalVector;
use malachite_nz::natural_vector::exhaustive::exhaustive_natural_vectors;
use malachite_nz::test_util::generators::common::{
    GMP_FORMAT_COMBO_COUNT, gmp_format_string_from_parts,
};
use num::BigRational;
use std::cmp::Ordering::*;
use std::ops::Shr;

// -- GaussianRational --

pub fn exhaustive_gaussian_rational_gen() -> It<GaussianRational> {
    Box::new(exhaustive_gaussian_rationals())
}

pub fn exhaustive_gaussian_rational_pair_gen() -> It<(GaussianRational, GaussianRational)> {
    Box::new(exhaustive_pairs_from_single(exhaustive_gaussian_rationals()))
}

pub fn exhaustive_gaussian_rational_pair_gen_var_1() -> It<(GaussianRational, GaussianRational)> {
    Box::new(exhaustive_pairs(
        exhaustive_gaussian_rationals(),
        exhaustive_gaussian_rationals().filter(|x| *x != 0u32),
    ))
}

pub fn exhaustive_gaussian_rational_triple_gen()
-> It<(GaussianRational, GaussianRational, GaussianRational)> {
    Box::new(exhaustive_triples_from_single(
        exhaustive_gaussian_rationals(),
    ))
}

pub fn exhaustive_gaussian_rational_quadruple_gen() -> It<(
    GaussianRational,
    GaussianRational,
    GaussianRational,
    GaussianRational,
)> {
    Box::new(exhaustive_quadruples_from_single(
        exhaustive_gaussian_rationals(),
    ))
}

// All purely real `GaussianRational`s.
pub fn exhaustive_gaussian_rational_gen_var_1() -> It<GaussianRational> {
    Box::new(exhaustive_real_gaussian_rationals())
}

// All purely imaginary `GaussianRational`s.
pub fn exhaustive_gaussian_rational_gen_var_2() -> It<GaussianRational> {
    Box::new(exhaustive_imaginary_gaussian_rationals())
}

pub fn exhaustive_gaussian_rational_gen_var_3() -> It<GaussianRational> {
    Box::new(exhaustive_gaussian_rationals().filter(|x| *x != 0u32))
}

pub fn exhaustive_gaussian_rational_gen_var_4() -> It<GaussianRational> {
    Box::new(exhaustive_gaussian_rationals().map(Square::square))
}

// -- (GaussianRational, GaussianInteger) --

pub fn exhaustive_gaussian_rational_gaussian_integer_pair_gen()
-> It<(GaussianRational, GaussianInteger)> {
    Box::new(exhaustive_pairs(
        exhaustive_gaussian_rationals(),
        exhaustive_gaussian_integers(),
    ))
}

// -- (GaussianRational, Integer) --

pub fn exhaustive_gaussian_rational_integer_pair_gen() -> It<(GaussianRational, Integer)> {
    Box::new(exhaustive_pairs(
        exhaustive_gaussian_rationals(),
        exhaustive_integers(),
    ))
}

// -- (GaussianRational, Natural) --

pub fn exhaustive_gaussian_rational_natural_pair_gen() -> It<(GaussianRational, Natural)> {
    Box::new(exhaustive_pairs(
        exhaustive_gaussian_rationals(),
        exhaustive_naturals(),
    ))
}

// -- (GaussianRational, PrimitiveFloat) --

pub fn exhaustive_gaussian_rational_primitive_float_pair_gen<T: PrimitiveFloat>()
-> It<(GaussianRational, T)> {
    Box::new(exhaustive_pairs(
        exhaustive_gaussian_rationals(),
        exhaustive_primitive_floats(),
    ))
}

// -- (GaussianRational, PrimitiveSigned) --

pub fn exhaustive_gaussian_rational_signed_pair_gen<T: PrimitiveSigned>()
-> It<(GaussianRational, T)> {
    Box::new(exhaustive_pairs(
        exhaustive_gaussian_rationals(),
        exhaustive_signeds(),
    ))
}

// -- (GaussianRational, PrimitiveUnsigned) --

pub fn exhaustive_gaussian_rational_unsigned_pair_gen<T: PrimitiveUnsigned>()
-> It<(GaussianRational, T)> {
    Box::new(exhaustive_pairs(
        exhaustive_gaussian_rationals(),
        exhaustive_unsigneds(),
    ))
}

// -- (GaussianRational, PrimitiveSigned) (small shift amounts) --

pub fn exhaustive_gaussian_rational_signed_pair_gen_var_1<T: PrimitiveSigned>()
-> It<(GaussianRational, T)> {
    Box::new(exhaustive_pairs_big_tiny(
        exhaustive_gaussian_rationals(),
        exhaustive_signeds(),
    ))
}

// -- (GaussianRational, PrimitiveUnsigned) (small shift amounts) --

pub fn exhaustive_gaussian_rational_unsigned_pair_gen_var_1<T: PrimitiveUnsigned>()
-> It<(GaussianRational, T)> {
    Box::new(exhaustive_pairs_big_tiny(
        exhaustive_gaussian_rationals(),
        exhaustive_unsigneds(),
    ))
}

pub fn exhaustive_gaussian_rational_unsigned_pair_gen_var_2<T: PrimitiveUnsigned>()
-> It<(GaussianRational, T)> {
    Box::new(exhaustive_pairs_big_tiny(
        exhaustive_gaussian_rationals(),
        exhaustive_positive_primitive_ints(),
    ))
}

// -- (GaussianRational, Rational) --

pub fn exhaustive_gaussian_rational_rational_pair_gen() -> It<(GaussianRational, Rational)> {
    Box::new(exhaustive_pairs(
        exhaustive_gaussian_rationals(),
        exhaustive_rationals(),
    ))
}

// -- Rational --

// (a, m) with a < m and m > 2: valid inputs of Rational::reconstruct
pub fn exhaustive_natural_pair_gen_var_1() -> It<(Natural, Natural)> {
    Box::new(
        exhaustive_pairs(exhaustive_naturals(), exhaustive_positive_naturals())
            .map(|(a, d)| {
                let m = &a + d;
                (a, m)
            })
            .filter(|(_, m)| *m > 2u32),
    )
}

// (a, m, n_bound, d_bound) with a < m and positive bounds: valid inputs of
// Rational::reconstruct_with_bounds
pub fn exhaustive_natural_quadruple_gen_var_1() -> It<(Natural, Natural, Natural, Natural)> {
    Box::new(
        exhaustive_quadruples_xyyy(exhaustive_naturals(), exhaustive_positive_naturals()).map(
            |(a, d, n_bound, d_bound)| {
                let m = &a + d;
                (a, m, n_bound, d_bound)
            },
        ),
    )
}

pub fn exhaustive_rational_gen() -> It<Rational> {
    Box::new(exhaustive_rationals())
}

pub fn exhaustive_rational_gen_var_1() -> It<Rational> {
    Box::new(exhaustive_nonzero_rationals())
}

pub fn exhaustive_rational_gen_var_2() -> It<Rational> {
    Box::new(exhaustive_positive_rationals())
}

pub fn exhaustive_rational_gen_var_3() -> It<Rational> {
    Box::new(exhaustive_non_negative_rationals())
}

pub fn exhaustive_rational_gen_var_4<T: PrimitiveFloat>() -> It<Rational>
where
    Rational: TryFrom<T>,
{
    Box::new(
        exhaustive_finite_primitive_floats()
            .skip(1)
            .map(Rational::exact_from),
    )
}

pub fn exhaustive_rational_gen_var_5<T: for<'a> ConvertibleFrom<&'a Rational> + PrimitiveFloat>()
-> It<Rational> {
    Box::new(exhaustive_rationals().filter(|q| !T::convertible_from(q)))
}

pub fn exhaustive_rational_gen_var_6<T: PrimitiveFloat>() -> It<Rational>
where
    Rational: TryFrom<T>,
{
    Box::new(exhaustive_nonzero_finite_primitive_floats().map(|f| {
        let x = Rational::exact_from(f);
        let y = Rational::exact_from(if f > T::ZERO {
            f.next_lower()
        } else {
            f.next_higher()
        });
        (x + y) >> 1u32
    }))
}

pub fn exhaustive_rational_gen_var_7() -> It<Rational> {
    Box::new(exhaustive_positive_rationals().filter(|q| *q != 1u32))
}

// (x, y) with x < y and the two very close together, so that their continued fractions share a long
// prefix: the case the half-gcd machinery exists for. The endpoints are also large, since the
// accelerated tiers do not engage below a few hundred bits.
pub fn exhaustive_rational_pair_gen_var_9() -> It<(Rational, Rational)> {
    Box::new(exhaustive_rationals().filter(|x| *x != 0u32).map(|x| {
        let y = &x + (Rational::ONE >> (x.significant_bits() << 1));
        (x, y)
    }))
}

// -- (Rational, Integer) --

pub fn exhaustive_rational_integer_pair_gen() -> It<(Rational, Integer)> {
    Box::new(exhaustive_pairs(
        exhaustive_rationals(),
        exhaustive_integers(),
    ))
}

// -- (Rational, Integer, Integer) --

pub fn exhaustive_rational_integer_integer_triple_gen() -> It<(Rational, Integer, Integer)> {
    Box::new(exhaustive_triples_xyy(
        exhaustive_rationals(),
        exhaustive_integers(),
    ))
}

// -- (Rational, Natural) --

pub fn exhaustive_rational_natural_pair_gen() -> It<(Rational, Natural)> {
    Box::new(exhaustive_pairs(
        exhaustive_rationals(),
        exhaustive_naturals(),
    ))
}

pub fn exhaustive_rational_natural_pair_gen_var_1() -> It<(Rational, Natural)> {
    Box::new(exhaustive_pairs(
        exhaustive_rationals(),
        exhaustive_natural_range_to_infinity(Natural::TWO),
    ))
}

pub fn exhaustive_rational_natural_pair_gen_var_2() -> It<(Rational, Natural)> {
    Box::new(exhaustive_pairs(
        exhaustive_rationals(),
        exhaustive_positive_naturals(),
    ))
}

pub fn exhaustive_rational_natural_pair_gen_var_3() -> It<(Rational, Natural)> {
    Box::new(exhaustive_pairs_big_small(
        exhaustive_rationals(),
        exhaustive_positive_naturals(),
    ))
}

// (x, n) with n at least the denominator of x: valid inputs of Rational::farey_neighbors
pub fn exhaustive_rational_natural_pair_gen_var_4() -> It<(Rational, Natural)> {
    Box::new(
        exhaustive_pairs_big_small(exhaustive_rationals(), exhaustive_positive_naturals()).map(
            |(x, n)| {
                let d = x.to_denominator();
                (x, n + d)
            },
        ),
    )
}

// -- (Rational, Natural, Natural) --

pub fn exhaustive_rational_natural_natural_triple_gen() -> It<(Rational, Natural, Natural)> {
    Box::new(exhaustive_triples_xyy(
        exhaustive_rationals(),
        exhaustive_naturals(),
    ))
}

pub fn exhaustive_rational_natural_natural_triple_gen_var_1() -> It<(Rational, Natural, Natural)> {
    Box::new(
        exhaustive_triples_xyy(exhaustive_rationals(), exhaustive_positive_naturals())
            .filter(|(_, x, y)| x < y),
    )
}

// -- (Rational, PrimitiveFloat) --

pub fn exhaustive_rational_primitive_float_pair_gen<T: PrimitiveFloat>() -> It<(Rational, T)> {
    Box::new(exhaustive_pairs(
        exhaustive_rationals(),
        exhaustive_primitive_floats(),
    ))
}

// -- (Rational, PrimitiveFloat, PrimitiveFloat) --

pub fn exhaustive_rational_primitive_float_primitive_float_triple_gen<T: PrimitiveFloat>()
-> It<(Rational, T, T)> {
    Box::new(exhaustive_triples_xyy(
        exhaustive_rationals(),
        exhaustive_primitive_floats(),
    ))
}

// -- (PrimitiveFloat, PrimitiveFloat, PrimitiveFloat, Rational) --

pub fn exhaustive_primitive_float_primitive_float_primitive_float_rational_quadruple_gen<
    T: PrimitiveFloat,
>() -> It<(T, T, T, Rational)> {
    Box::new(
        crate::test_util::extra_variadic::exhaustive_quadruples_xxxy(
            exhaustive_primitive_floats(),
            exhaustive_rationals(),
        ),
    )
}

// -- (Rational, PrimitiveSigned) --

pub fn exhaustive_rational_signed_pair_gen<T: PrimitiveSigned>() -> It<(Rational, T)> {
    Box::new(exhaustive_pairs(
        exhaustive_rationals(),
        exhaustive_signeds(),
    ))
}

pub fn exhaustive_rational_signed_pair_gen_var_1<T: PrimitiveSigned>() -> It<(Rational, T)> {
    Box::new(exhaustive_pairs_big_tiny(
        exhaustive_rationals(),
        exhaustive_signeds(),
    ))
}

pub fn exhaustive_rational_signed_pair_gen_var_2<T: PrimitiveSigned>() -> It<(Rational, T)> {
    Box::new(
        exhaustive_pairs_big_tiny(exhaustive_rationals(), exhaustive_signeds())
            .filter(|(x, exp)| *exp >= T::ZERO || *x != 0u32),
    )
}

pub fn exhaustive_rational_signed_pair_gen_var_3<T: PrimitiveSigned>() -> It<(Rational, T)>
where
    for<'a> &'a Rational: Shr<T, Output = Rational>,
{
    Box::new(
        exhaustive_pairs_big_tiny(exhaustive_rationals(), exhaustive_signeds::<T>())
            .filter(|(x, pow)| !x.denominator_ref().is_power_of_2() || !(x >> *pow).is_integer()),
    )
}

pub fn exhaustive_rational_signed_pair_gen_var_4<T: PrimitiveSigned>() -> It<(Rational, T)> {
    Box::new(
        exhaustive_pairs_big_tiny(
            exhaustive_non_negative_rationals(),
            exhaustive_nonzero_signeds(),
        )
        .filter(|(q, i)| *i > T::ZERO || *q != 0u32)
        .interleave(exhaustive_pairs_big_tiny(
            exhaustive_negative_rationals(),
            exhaustive_signeds::<T>()
                .filter_map(|i| i.arithmetic_checked_shl(1).map(|j| j | T::ONE)),
        )),
    )
}

pub fn exhaustive_rational_signed_pair_gen_var_5<T: PrimitiveSigned>() -> It<(Rational, T)> {
    Box::new(exhaustive_pairs_big_tiny(
        exhaustive_positive_rationals(),
        exhaustive_nonzero_signeds(),
    ))
}

// -- (Rational, PrimitiveSigned, PrimitiveSigned) --

pub fn exhaustive_rational_signed_signed_triple_gen<T: PrimitiveSigned>() -> It<(Rational, T, T)> {
    Box::new(exhaustive_triples_xyy(
        exhaustive_rationals(),
        exhaustive_signeds(),
    ))
}

pub fn exhaustive_rational_signed_signed_triple_gen_var_1<T: PrimitiveSigned>()
-> It<(Rational, T, T)> {
    Box::new(
        exhaustive_triples_xyy_custom_output(
            exhaustive_rationals(),
            exhaustive_signeds::<T>(),
            BitDistributorOutputType::normal(1),
            BitDistributorOutputType::tiny(),
            BitDistributorOutputType::tiny(),
        )
        .filter(|(x, e, f)| *e >= T::ZERO && *f >= T::ZERO || *x != 0u32),
    )
}

// -- (Rational, PrimitiveSigned, PrimitiveUnsigned) --

pub fn exhaustive_rational_signed_unsigned_triple_gen_var_1<
    T: PrimitiveSigned,
    U: PrimitiveUnsigned,
>() -> It<(Rational, T, U)> {
    Box::new(exhaustive_triples_custom_output(
        exhaustive_rationals(),
        exhaustive_signeds::<T>(),
        exhaustive_positive_primitive_ints::<U>(),
        BitDistributorOutputType::normal(1),
        BitDistributorOutputType::tiny(),
        BitDistributorOutputType::tiny(),
    ))
}

pub fn exhaustive_rational_signed_unsigned_triple_gen_var_2<
    T: PrimitiveSigned,
    U: PrimitiveUnsigned,
>() -> It<(Rational, T, U)> {
    Box::new(exhaustive_triples_custom_output(
        exhaustive_rationals(),
        exhaustive_nonzero_signeds::<T>(),
        exhaustive_positive_primitive_ints::<U>(),
        BitDistributorOutputType::normal(1),
        BitDistributorOutputType::tiny(),
        BitDistributorOutputType::tiny(),
    ))
}

// -- (Rational, PrimitiveSigned, RoundingMode) --

pub fn exhaustive_rational_signed_rounding_mode_triple_gen_var_1()
-> It<(Rational, i64, RoundingMode)> {
    Box::new(
        exhaustive_triples_custom_output(
            exhaustive_rationals(),
            exhaustive_signeds::<i64>(),
            exhaustive_rounding_modes(),
            BitDistributorOutputType::normal(1),
            BitDistributorOutputType::tiny(),
            BitDistributorOutputType::tiny(),
        )
        .filter(|(x, i, rm)| {
            *rm != Exact || x.denominator_ref().is_power_of_2() && (x >> *i).is_integer()
        }),
    )
}

// var 2 is in malachite-float.

// -- (Rational, PrimitiveUnsigned) --

pub fn exhaustive_rational_unsigned_pair_gen<T: PrimitiveUnsigned>() -> It<(Rational, T)> {
    Box::new(exhaustive_pairs(
        exhaustive_rationals(),
        exhaustive_unsigneds(),
    ))
}

pub fn exhaustive_rational_unsigned_pair_gen_var_1<T: PrimitiveUnsigned>() -> It<(Rational, T)> {
    Box::new(exhaustive_pairs_big_tiny(
        exhaustive_rationals(),
        exhaustive_unsigneds(),
    ))
}

pub fn exhaustive_rational_unsigned_pair_gen_var_2<T: PrimitiveUnsigned>() -> It<(Rational, T)> {
    Box::new(exhaustive_pairs_big_tiny(
        exhaustive_rationals(),
        exhaustive_positive_primitive_ints(),
    ))
}

pub fn exhaustive_rational_unsigned_pair_gen_var_3<T: PrimitiveUnsigned>() -> It<(Rational, T)> {
    Box::new(
        exhaustive_pairs_big_tiny(
            exhaustive_non_negative_rationals(),
            exhaustive_positive_primitive_ints(),
        )
        .interleave(exhaustive_pairs_big_tiny(
            exhaustive_negative_rationals(),
            exhaustive_unsigneds::<T>()
                .filter_map(|i| i.arithmetic_checked_shl(1).map(|j| j | T::ONE)),
        )),
    )
}

pub fn exhaustive_rational_unsigned_pair_gen_var_4() -> It<(Rational, u8)> {
    Box::new(exhaustive_pairs_big_tiny(
        exhaustive_rationals(),
        primitive_int_increasing_inclusive_range(2, 36),
    ))
}

pub fn exhaustive_rational_unsigned_pair_gen_var_5<T: PrimitiveUnsigned>() -> It<(Rational, T)> {
    Box::new(exhaustive_pairs_big_tiny(
        exhaustive_nonzero_rationals(),
        exhaustive_positive_primitive_ints(),
    ))
}

pub fn exhaustive_rational_unsigned_pair_gen_var_6<T: PrimitiveUnsigned>() -> It<(Rational, T)> {
    Box::new(exhaustive_pairs_big_tiny(
        exhaustive_non_negative_rationals(),
        exhaustive_positive_primitive_ints(),
    ))
}

pub fn exhaustive_rational_unsigned_pair_gen_var_7<T: PrimitiveUnsigned>() -> It<(Rational, T)> {
    Box::new(exhaustive_pairs_big_tiny(
        exhaustive_positive_rationals(),
        primitive_int_increasing_inclusive_range(T::TWO, T::MAX),
    ))
}

pub fn exhaustive_rational_unsigned_pair_gen_var_8() -> It<(Rational, u8)> {
    Box::new(exhaustive_pairs_big_tiny(
        exhaustive_rationals(),
        primitive_int_increasing_inclusive_range(2, 62),
    ))
}

// -- (Rational, PrimitiveUnsigned, PrimitiveUnsigned) --

pub fn exhaustive_rational_unsigned_unsigned_triple_gen<T: PrimitiveUnsigned>()
-> It<(Rational, T, T)> {
    Box::new(exhaustive_triples_xyy(
        exhaustive_rationals(),
        exhaustive_unsigneds(),
    ))
}

pub fn exhaustive_rational_unsigned_unsigned_triple_gen_var_1<T: PrimitiveUnsigned>()
-> It<(Rational, T, T)> {
    Box::new(exhaustive_triples_xyy_custom_output(
        exhaustive_rationals(),
        exhaustive_unsigneds::<T>(),
        BitDistributorOutputType::normal(1),
        BitDistributorOutputType::tiny(),
        BitDistributorOutputType::tiny(),
    ))
}

// -- (Rational, Rational) --

pub fn exhaustive_rational_pair_gen() -> It<(Rational, Rational)> {
    Box::new(exhaustive_pairs_from_single(exhaustive_rationals()))
}

pub fn exhaustive_rational_pair_gen_var_1() -> It<(Rational, Rational)> {
    Box::new(exhaustive_pairs(
        exhaustive_rationals(),
        exhaustive_nonzero_rationals(),
    ))
}

pub fn exhaustive_rational_pair_gen_var_2() -> It<(Rational, Rational)> {
    Box::new(
        exhaustive_pairs(exhaustive_rationals(), exhaustive_nonzero_rationals())
            .filter(|(x, y)| !(x / y).is_integer()),
    )
}

pub fn exhaustive_rational_pair_gen_var_3() -> It<(Rational, Rational)> {
    Box::new(
        exhaustive_ordered_unique_pairs(exhaustive_rationals())
            .map(|(x, y)| if x < y { (x, y) } else { (y, x) }),
    )
}

pub fn exhaustive_rational_pair_gen_var_4() -> It<(Rational, Rational)> {
    // TODO
    Box::new(exhaustive_pairs_from_single(exhaustive_rationals()).filter(|(x, y)| x <= y))
}

pub fn exhaustive_rational_pair_gen_var_5() -> It<(Rational, Rational)> {
    Box::new(exhaustive_pairs(
        exhaustive_positive_rationals(),
        exhaustive_positive_rationals()
            .filter(|q| (q - Rational::ONE).gt_abs(&Rational::from_signeds(1, 1000))),
    ))
}

pub fn exhaustive_rational_pair_gen_var_6() -> It<(Rational, Rational)> {
    Box::new(exhaustive_pairs_from_single(exhaustive_nonzero_rationals()))
}

// -- (Rational, Rational, Integer) --

pub fn exhaustive_rational_rational_integer_triple_gen() -> It<(Rational, Rational, Integer)> {
    Box::new(exhaustive_triples_xxy(
        exhaustive_rationals(),
        exhaustive_integers(),
    ))
}

// -- (Rational, Rational, Natural) --

pub fn exhaustive_rational_rational_natural_triple_gen() -> It<(Rational, Rational, Natural)> {
    Box::new(exhaustive_triples_xxy(
        exhaustive_rationals(),
        exhaustive_naturals(),
    ))
}

pub fn exhaustive_rational_rational_natural_triple_gen_var_1() -> It<(Rational, Rational, Natural)>
{
    Box::new(exhaustive_triples_xxy(
        exhaustive_rationals(),
        exhaustive_positive_naturals(),
    ))
}

// -- (Rational, Rational, PrimitiveFloat) --

pub fn exhaustive_rational_rational_primitive_float_triple_gen<T: PrimitiveFloat>()
-> It<(Rational, Rational, T)> {
    Box::new(exhaustive_triples_xxy(
        exhaustive_rationals(),
        exhaustive_primitive_floats(),
    ))
}

// -- (Rational, Rational, RoundingMode) --

pub(crate) fn round_to_multiple_rational_filter(t: &(Rational, Rational, RoundingMode)) -> bool {
    let &(ref x, ref y, rm) = t;
    if x == y {
        true
    } else if *y == 0u32 {
        rm == Down || rm == (if *x >= 0u32 { Floor } else { Ceiling }) || rm == Nearest
    } else {
        rm != Exact || (x / y).is_integer()
    }
}

pub fn exhaustive_rational_rational_rounding_mode_triple_gen_var_1()
-> It<(Rational, Rational, RoundingMode)> {
    Box::new(
        reshape_2_1_to_3(Box::new(lex_pairs(
            exhaustive_pairs_from_single(exhaustive_rationals()),
            exhaustive_rounding_modes(),
        )))
        .filter(round_to_multiple_rational_filter),
    )
}

// -- (Rational, Rational, Natural, Natural) --

pub fn exhaustive_rational_rational_natural_natural_quadruple_gen_var_1()
-> It<(Rational, Rational, Natural, Natural)> {
    Box::new(exhaustive_quadruples_xxyz(
        exhaustive_rationals(),
        exhaustive_naturals(),
        exhaustive_positive_naturals(),
    ))
}

// -- (Rational, Rational, PrimitiveInt) --

pub fn exhaustive_rational_rational_primitive_int_triple_gen_var_1<T: PrimitiveInt>()
-> It<(Rational, Rational, T)> {
    Box::new(exhaustive_triples_xxy_custom_output(
        exhaustive_rationals(),
        exhaustive_positive_primitive_ints::<T>(),
        BitDistributorOutputType::normal(1),
        BitDistributorOutputType::normal(1),
        BitDistributorOutputType::tiny(),
    ))
}

// -- (Rational, Rational, PrimitiveSigned) --

pub fn exhaustive_rational_rational_signed_triple_gen<T: PrimitiveSigned>()
-> It<(Rational, Rational, T)> {
    Box::new(exhaustive_triples_xxy(
        exhaustive_rationals(),
        exhaustive_signeds(),
    ))
}

pub fn exhaustive_rational_rational_signed_triple_gen_var_1<T: PrimitiveSigned>()
-> It<(Rational, Rational, T)> {
    Box::new(
        exhaustive_triples_xxy_custom_output(
            exhaustive_rationals(),
            exhaustive_signeds::<T>(),
            BitDistributorOutputType::normal(1),
            BitDistributorOutputType::normal(1),
            BitDistributorOutputType::tiny(),
        )
        .filter(|(x, y, exp)| *exp >= T::ZERO || *x != 0u32 && *y != 0u32),
    )
}

// -- (Rational, Rational, PrimitiveUnsigned) --

pub fn exhaustive_rational_rational_unsigned_triple_gen<T: PrimitiveUnsigned>()
-> It<(Rational, Rational, T)> {
    Box::new(exhaustive_triples_xxy(
        exhaustive_rationals(),
        exhaustive_unsigneds(),
    ))
}

pub fn exhaustive_rational_rational_unsigned_triple_gen_var_1<T: PrimitiveUnsigned>()
-> It<(Rational, Rational, T)> {
    Box::new(exhaustive_triples_xxy_custom_output(
        exhaustive_rationals(),
        exhaustive_unsigneds::<T>(),
        BitDistributorOutputType::normal(1),
        BitDistributorOutputType::normal(1),
        BitDistributorOutputType::tiny(),
    ))
}

pub fn exhaustive_rational_rational_rational_unsigned_quadruple_gen_var_1<T: PrimitiveUnsigned>()
-> It<(Rational, Rational, Rational, T)> {
    Box::new(exhaustive_quadruples_xxxy_custom_output(
        exhaustive_rationals(),
        exhaustive_unsigneds::<T>(),
        BitDistributorOutputType::normal(1),
        BitDistributorOutputType::normal(1),
        BitDistributorOutputType::normal(1),
        BitDistributorOutputType::tiny(),
    ))
}

// -- (Rational, Rational, Rational) --

pub fn exhaustive_rational_triple_gen() -> It<(Rational, Rational, Rational)> {
    Box::new(exhaustive_triples_from_single(exhaustive_rationals()))
}

// -- (Rational, Rational, Rational, Rational) --

pub fn exhaustive_rational_quadruple_gen() -> It<(Rational, Rational, Rational, Rational)> {
    Box::new(exhaustive_quadruples_from_single(exhaustive_rationals()))
}

pub fn exhaustive_rational_triple_gen_var_1() -> It<(Rational, Rational, Rational)> {
    Box::new(exhaustive_triples_xxy(
        exhaustive_rationals(),
        exhaustive_nonzero_rationals(),
    ))
}

pub fn exhaustive_rational_triple_gen_var_2() -> It<(Rational, Rational, Rational)> {
    Box::new(
        exhaustive_ordered_unique_triples(exhaustive_rationals()).map(|(x, y, z)| {
            let mut xs = vec![x, y, z];
            xs.sort_unstable();
            let mut xs = xs.into_iter();
            (xs.next().unwrap(), xs.next().unwrap(), xs.next().unwrap())
        }),
    )
}

pub fn exhaustive_rational_triple_gen_var_3() -> It<(Rational, Rational, Rational)> {
    // TODO
    Box::new(
        exhaustive_triples_from_single(exhaustive_rationals()).filter(|(x, y, z)| x <= y && y <= z),
    )
}

// -- (Rational, RoundingMode) --

pub fn exhaustive_rational_rounding_mode_pair_gen() -> It<(Rational, RoundingMode)> {
    Box::new(lex_pairs(
        exhaustive_rationals(),
        exhaustive_rounding_modes(),
    ))
}

pub fn exhaustive_rational_rounding_mode_pair_gen_var_1() -> It<(Rational, RoundingMode)> {
    Box::new(
        lex_pairs(exhaustive_rationals(), exhaustive_rounding_modes()).filter(|(x, rm)| match rm {
            Floor | Up => *x >= 0u32,
            Exact => Natural::convertible_from(x),
            _ => true,
        }),
    )
}

pub fn exhaustive_rational_rounding_mode_pair_gen_var_2() -> It<(Rational, RoundingMode)> {
    Box::new(
        lex_pairs(exhaustive_rationals(), exhaustive_rounding_modes())
            .filter(|(x, rm)| *rm != Exact || x.is_integer()),
    )
}

pub fn exhaustive_rational_rounding_mode_pair_gen_var_3<
    T: for<'a> ConvertibleFrom<&'a Rational> + PrimitiveInt,
>() -> It<(Rational, RoundingMode)>
where
    Rational: PartialOrd<T>,
{
    Box::new(
        lex_pairs(exhaustive_rationals(), exhaustive_rounding_modes()).filter(|(x, rm)| match rm {
            Floor => *x >= T::MIN,
            Ceiling => *x <= T::MAX,
            Up => *x >= T::MIN && *x <= T::MAX,
            Exact => T::convertible_from(x),
            _ => true,
        }),
    )
}

pub fn exhaustive_rational_rounding_mode_pair_gen_var_4() -> It<(Rational, RoundingMode)> {
    Box::new(lex_pairs(
        exhaustive_nonzero_rationals(),
        exhaustive_rounding_modes(),
    ))
}

pub fn exhaustive_rational_rounding_mode_pair_gen_var_5<
    T: for<'a> ConvertibleFrom<&'a Rational> + PrimitiveFloat,
>() -> It<(Rational, RoundingMode)>
where
    Rational: TryFrom<T>,
{
    let max = Rational::exact_from(T::MAX_FINITE);
    let min = -&max;
    Box::new(
        lex_pairs(exhaustive_rationals(), exhaustive_rounding_modes()).filter(move |(x, rm)| {
            match rm {
                Floor => *x >= min,
                Ceiling => *x <= max,
                Up => *x >= min && *x <= max,
                Exact => T::convertible_from(x),
                _ => true,
            }
        }),
    )
}

// -- (Rational, String) --

// All `(Rational, String)` where the `String` is a valid single-conversion `%Q` printf format
// string: the `%Z` strings of the malachite-nz generators, with the type character replaced.
pub fn exhaustive_rational_string_pair_gen_var_1() -> It<(Rational, String)> {
    Box::new(exhaustive_pairs(
        exhaustive_rationals(),
        exhaustive_triples(
            primitive_int_increasing_inclusive_range(0, GMP_FORMAT_COMBO_COUNT - 1),
            exhaustive_options(primitive_int_increasing_inclusive_range(0u64, 30)),
            exhaustive_options(primitive_int_increasing_inclusive_range(0u64, 20)),
        )
        .map(|(combo, width, prec)| {
            gmp_format_string_from_parts(combo, width, prec).replace('Z', "Q")
        }),
    ))
}

// -- (Rational, ToSciOptions) --

pub fn exhaustive_rational_to_sci_options_pair_gen() -> It<(Rational, ToSciOptions)> {
    Box::new(exhaustive_pairs(
        exhaustive_rationals(),
        exhaustive_to_sci_options(),
    ))
}

pub fn exhaustive_rational_to_sci_options_pair_gen_var_1() -> It<(Rational, ToSciOptions)> {
    Box::new(
        exhaustive_pairs(exhaustive_rationals(), exhaustive_to_sci_options())
            .filter(|(x, options)| x.fmt_sci_valid(*options)),
    )
}

// -- String --

// vars 1 through 10 are in malachite-base.

pub fn exhaustive_string_gen_var_11() -> It<String> {
    Box::new(exhaustive_rationals().map(|r| serde_json::to_string(&r).unwrap()))
}

pub fn exhaustive_string_gen_var_12() -> It<String> {
    Box::new(exhaustive_rationals().map(|x| x.to_string()))
}

// -- (String, String, String) --

// vars 1 through 2 are in malachite-nz.

pub fn exhaustive_string_triple_gen_var_3() -> It<(String, String, String)> {
    Box::new(exhaustive_rationals().map(|x| {
        (
            serde_json::to_string(&BigRational::from(&x)).unwrap(),
            serde_json::to_string(&rug::Rational::from(&x)).unwrap(),
            serde_json::to_string(&x).unwrap(),
        )
    }))
}

// -- Vec<GaussianRational> --

pub fn exhaustive_gaussian_rational_vec_gen() -> It<Vec<GaussianRational>> {
    Box::new(exhaustive_vecs(exhaustive_gaussian_rationals()))
}

// -- RationalMatrix --

pub fn exhaustive_rational_matrix_gen() -> It<RationalMatrix> {
    Box::new(exhaustive_rational_matrices())
}

pub fn exhaustive_rational_matrix_gen_var_5() -> It<RationalMatrix> {
    Box::new(exhaustive_rational_matrix_gen().filter(|a| a.width() == a.height() + 1))
}

// Each matrix paired with each pair of its column indices. A matrix has finitely many, so this
// reaches every triple exactly once.
pub fn exhaustive_rational_matrix_unsigned_unsigned_triple_gen_var_3()
-> It<(RationalMatrix, u64, u64)> {
    Box::new(exhaustive_rational_matrix_gen().flat_map(|m| {
        let n = m.width();
        let pairs: Vec<(u64, u64)> = (0..n).flat_map(|i| (0..n).map(move |j| (i, j))).collect();
        pairs.into_iter().map(move |(i, j)| (m.clone(), i, j))
    }))
}

// Each matrix paired with each pair of its row indices. A matrix has finitely many, so this reaches
// every triple exactly once.
pub fn exhaustive_rational_matrix_unsigned_unsigned_triple_gen_var_2()
-> It<(RationalMatrix, u64, u64)> {
    Box::new(exhaustive_rational_matrix_gen().flat_map(|m| {
        let n = m.height();
        let pairs: Vec<(u64, u64)> = (0..n).flat_map(|i| (0..n).map(move |j| (i, j))).collect();
        pairs.into_iter().map(move |(i, j)| (m.clone(), i, j))
    }))
}

// Each matrix paired with each of its windows. A matrix has finitely many, so this reaches every
// tuple exactly once.
pub fn exhaustive_rational_matrix_unsigned_unsigned_unsigned_unsigned_quintuple_gen_var_1()
-> It<(RationalMatrix, u64, u64, u64, u64)> {
    Box::new(exhaustive_rational_matrix_gen().flat_map(|m| {
        exhaustive_window_bounds(m.height(), m.width())
            .map(move |(r1, r2, c1, c2)| (m.clone(), r1, r2, c1, c2))
    }))
}

// Each pair of matrices with each position at which the second fits in the first. A pair has
// finitely many, so this reaches every tuple exactly once.
pub fn exhaustive_rational_matrix_rational_matrix_unsigned_unsigned_quadruple_gen_var_1()
-> It<(RationalMatrix, RationalMatrix, u64, u64)> {
    Box::new(exhaustive_rational_matrix_pair_gen().flat_map(|(m, w)| {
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

pub fn exhaustive_rational_matrix_integer_matrix_pair_gen() -> It<(RationalMatrix, IntegerMatrix)> {
    Box::new(exhaustive_pairs(
        exhaustive_rational_matrices(),
        exhaustive_integer_matrices(),
    ))
}

pub fn exhaustive_rational_matrix_natural_matrix_pair_gen() -> It<(RationalMatrix, NaturalMatrix)> {
    Box::new(exhaustive_pairs(
        exhaustive_rational_matrices(),
        exhaustive_natural_matrices(),
    ))
}

pub fn exhaustive_rational_matrix_unsigned_matrix_pair_gen<T: PrimitiveUnsigned>()
-> It<(RationalMatrix, UnsignedMatrix<T>)> {
    Box::new(exhaustive_pairs(
        exhaustive_rational_matrices(),
        exhaustive_unsigned_matrices(),
    ))
}

pub fn exhaustive_rational_matrix_gen_var_1() -> It<RationalMatrix> {
    Box::new(exhaustive_rational_square_matrices())
}

pub fn exhaustive_rational_matrix_unsigned_pair_gen_var_4() -> It<(RationalMatrix, u64)> {
    Box::new(exhaustive_pairs_big_tiny(
        exhaustive_rational_square_matrices(),
        primitive_int_increasing_inclusive_range(0, 12),
    ))
}

pub fn exhaustive_rational_matrix_pair_gen() -> It<(RationalMatrix, RationalMatrix)> {
    Box::new(exhaustive_pairs_from_single(
        exhaustive_rational_matrix_gen(),
    ))
}

pub fn exhaustive_rational_matrix_rational_pair_gen() -> It<(RationalMatrix, Rational)> {
    Box::new(exhaustive_pairs(
        exhaustive_rational_matrices(),
        exhaustive_rationals(),
    ))
}

// All `(a, c)` where `a` is a `RationalMatrix` and `c` is a nonzero `Rational`.
pub fn exhaustive_rational_matrix_rational_pair_gen_var_1() -> It<(RationalMatrix, Rational)> {
    Box::new(exhaustive_pairs(
        exhaustive_rational_matrices(),
        exhaustive_nonzero_rationals(),
    ))
}

pub fn exhaustive_rational_matrix_unsigned_rational_triple_gen_var_1()
-> It<(RationalMatrix, u64, Rational)> {
    Box::new(
        exhaustive_rational_matrix_rational_pair_gen()
            .filter(|(a, _)| a.height() == a.width())
            .flat_map(|(a, d)| (0..a.height()).map(move |r| (a.clone(), r, d.clone()))),
    )
}

pub fn exhaustive_rational_matrix_triple_gen()
-> It<(RationalMatrix, RationalMatrix, RationalMatrix)> {
    Box::new(exhaustive_triples_from_single(
        exhaustive_rational_matrix_gen(),
    ))
}

// Pairs of matrices of the same shape: every shape, and for each shape every pair of matrices of
// that shape.
pub fn exhaustive_rational_matrix_pair_gen_var_1() -> It<(RationalMatrix, RationalMatrix)> {
    fn ys((height, width): (u64, u64)) -> It<(RationalMatrix, RationalMatrix)> {
        Box::new(exhaustive_pairs_from_single(
            exhaustive_rational_matrices_with_dimensions(height, width),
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

pub fn exhaustive_rational_matrix_rational_matrix_rational_triple_gen_var_1()
-> It<(RationalMatrix, RationalMatrix, Rational)> {
    Box::new(
        exhaustive_pairs(
            exhaustive_rational_matrix_pair_gen_var_1(),
            exhaustive_rationals(),
        )
        .map(|((a, b), c)| (a, b, c)),
    )
}

// Pairs of matrices of the same width: every triple of two heights and a width, and for each triple
// every pair of matrices of those shapes.
pub fn exhaustive_rational_matrix_pair_gen_var_2() -> It<(RationalMatrix, RationalMatrix)> {
    fn ys((h1, h2, width): (u64, u64, u64)) -> It<(RationalMatrix, RationalMatrix)> {
        Box::new(exhaustive_pairs(
            exhaustive_rational_matrices_with_dimensions(h1, width),
            exhaustive_rational_matrices_with_dimensions(h2, width),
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
pub fn exhaustive_rational_matrix_pair_gen_var_3() -> It<(RationalMatrix, RationalMatrix)> {
    fn ys((height, w1, w2): (u64, u64, u64)) -> It<(RationalMatrix, RationalMatrix)> {
        Box::new(exhaustive_pairs(
            exhaustive_rational_matrices_with_dimensions(height, w1),
            exhaustive_rational_matrices_with_dimensions(height, w2),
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

// Pairs of a square matrix and a matrix of the same height.
pub fn exhaustive_rational_matrix_pair_gen_var_5() -> It<(RationalMatrix, RationalMatrix)> {
    fn ys((n, width): (u64, u64)) -> It<(RationalMatrix, RationalMatrix)> {
        Box::new(exhaustive_pairs(
            exhaustive_rational_matrices_with_dimensions(n, n),
            exhaustive_rational_matrices_with_dimensions(n, width),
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

// Pairs of matrices that can be multiplied: the width of the first is the height of the second.
pub fn exhaustive_rational_matrix_pair_gen_var_4() -> It<(RationalMatrix, RationalMatrix)> {
    fn ys((height, inner, width): (u64, u64, u64)) -> It<(RationalMatrix, RationalMatrix)> {
        Box::new(exhaustive_pairs(
            exhaustive_rational_matrices_with_dimensions(height, inner),
            exhaustive_rational_matrices_with_dimensions(inner, width),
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
pub fn exhaustive_integer_matrix_rational_matrix_pair_gen_var_1()
-> It<(IntegerMatrix, RationalMatrix)> {
    fn ys((height, inner, width): (u64, u64, u64)) -> It<(IntegerMatrix, RationalMatrix)> {
        Box::new(exhaustive_pairs(
            exhaustive_integer_matrices_with_dimensions(height, inner),
            exhaustive_rational_matrices_with_dimensions(inner, width),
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
pub fn exhaustive_rational_matrix_integer_matrix_pair_gen_var_1()
-> It<(RationalMatrix, IntegerMatrix)> {
    fn ys((height, inner, width): (u64, u64, u64)) -> It<(RationalMatrix, IntegerMatrix)> {
        Box::new(exhaustive_pairs(
            exhaustive_rational_matrices_with_dimensions(height, inner),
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

// A matrix and a vector whose dimension is the height of the matrix.
pub fn exhaustive_rational_matrix_rational_vector_pair_gen_var_2()
-> It<(RationalMatrix, RationalVector)> {
    fn ys((height, width): (u64, u64)) -> It<(RationalMatrix, RationalVector)> {
        Box::new(exhaustive_pairs(
            exhaustive_rational_matrices_with_dimensions(height, width),
            exhaustive_rational_vectors_with_dimension(height),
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
pub fn exhaustive_rational_matrix_rational_vector_pair_gen_var_1()
-> It<(RationalMatrix, RationalVector)> {
    fn ys((height, width): (u64, u64)) -> It<(RationalMatrix, RationalVector)> {
        Box::new(exhaustive_pairs(
            exhaustive_rational_matrices_with_dimensions(height, width),
            exhaustive_rational_vectors_with_dimension(width),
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
pub fn exhaustive_rational_matrix_triple_gen_var_1()
-> It<(RationalMatrix, RationalMatrix, RationalMatrix)> {
    fn ys((height, width): (u64, u64)) -> It<(RationalMatrix, RationalMatrix, RationalMatrix)> {
        Box::new(exhaustive_triples_from_single(
            exhaustive_rational_matrices_with_dimensions(height, width),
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

pub fn exhaustive_rational_matrix_unsigned_unsigned_triple_gen() -> It<(RationalMatrix, u64, u64)> {
    Box::new(
        exhaustive_pairs(
            exhaustive_rational_matrix_gen(),
            exhaustive_pairs_from_single(exhaustive_unsigneds::<u64>()),
        )
        .map(|(m, (i, j))| (m, i, j)),
    )
}

// Each matrix paired with each of its positions. A matrix has finitely many, so this reaches every
// triple, and no index is reduced from an arbitrary integer.
pub fn exhaustive_rational_matrix_unsigned_unsigned_triple_gen_var_1()
-> It<(RationalMatrix, usize, usize)> {
    Box::new(exhaustive_rational_matrix_gen().flat_map(rational_matrix_positions))
}

// Each matrix paired with each of its row indices. A matrix has finitely many, so this reaches
// every pair, and no index is reduced from an arbitrary integer.
pub fn exhaustive_rational_matrix_unsigned_pair_gen_var_1() -> It<(RationalMatrix, u64)> {
    Box::new(
        exhaustive_rational_matrix_gen().flat_map(|m| (0..m.height()).map(move |i| (m.clone(), i))),
    )
}

// Each matrix paired with each of its column indices. A matrix has finitely many, so this reaches
// every pair, and no index is reduced from an arbitrary integer.
pub fn exhaustive_rational_matrix_unsigned_pair_gen_var_2() -> It<(RationalMatrix, u64)> {
    Box::new(
        exhaustive_rational_matrix_gen().flat_map(|m| (0..m.width()).map(move |i| (m.clone(), i))),
    )
}

pub fn exhaustive_rational_matrix_signed_pair_gen_var_1<T: PrimitiveSigned>()
-> It<(RationalMatrix, T)> {
    Box::new(exhaustive_pairs_big_tiny(
        exhaustive_rational_matrices(),
        exhaustive_signeds(),
    ))
}

pub fn exhaustive_rational_matrix_signed_pair_gen_var_2() -> It<(RationalMatrix, i64)> {
    Box::new(
        exhaustive_pairs_big_tiny(
            exhaustive_rational_square_matrices(),
            primitive_int_increasing_inclusive_range(-12, 12),
        )
        .filter(|(a, exp)| *exp >= 0 || a.determinant_sign() != Equal),
    )
}

pub fn exhaustive_rational_matrix_unsigned_pair_gen_var_3<T: PrimitiveUnsigned>()
-> It<(RationalMatrix, T)> {
    Box::new(exhaustive_pairs_big_tiny(
        exhaustive_rational_matrices(),
        exhaustive_unsigneds(),
    ))
}

pub fn exhaustive_rational_matrix_unsigned_rational_vector_triple_gen_var_1()
-> It<(RationalMatrix, u64, RationalVector)> {
    Box::new(
        exhaustive_dependent_pairs_from_fn(
            exhaustive_rational_matrix_unsigned_pair_gen_var_1(),
            |(m, _)| {
                Box::new(exhaustive_rational_vectors_with_dimension(u64::exact_from(
                    m.width(),
                )))
            },
        )
        .map(|((m, i), v)| (m, i, v)),
    )
}

pub fn exhaustive_rational_matrix_unsigned_rational_vector_triple_gen_var_2()
-> It<(RationalMatrix, u64, RationalVector)> {
    Box::new(
        exhaustive_dependent_pairs_from_fn(
            exhaustive_rational_matrix_unsigned_pair_gen_var_2(),
            |(m, _)| {
                Box::new(exhaustive_rational_vectors_with_dimension(u64::exact_from(
                    m.height(),
                )))
            },
        )
        .map(|((m, i), v)| (m, i, v)),
    )
}

// -- RationalVector --

pub fn exhaustive_rational_vector_gen() -> It<RationalVector> {
    Box::new(exhaustive_rational_vectors())
}

pub fn exhaustive_rational_vector_gen_var_1() -> It<RationalVector> {
    Box::new(exhaustive_rational_vectors_with_dimension(3))
}

pub fn exhaustive_rational_vector_pair_gen() -> It<(RationalVector, RationalVector)> {
    Box::new(exhaustive_pairs_from_single(exhaustive_rational_vectors()))
}

// Each vector paired with each of its indices. A vector has finitely many, so this reaches every
// pair, and no index is reduced from an arbitrary integer.
pub fn exhaustive_rational_vector_unsigned_pair_gen_var_1() -> It<(RationalVector, usize)> {
    Box::new(
        exhaustive_rational_vectors()
            .flat_map(|v| (0..v.elements.len()).map(move |i| (v.clone(), i))),
    )
}

pub fn exhaustive_rational_vector_unsigned_pair_gen_var_2<T: PrimitiveUnsigned>()
-> It<(RationalVector, T)> {
    Box::new(exhaustive_pairs_big_tiny(
        exhaustive_rational_vectors(),
        exhaustive_unsigneds(),
    ))
}

pub fn exhaustive_rational_vector_signed_pair_gen_var_1<T: PrimitiveSigned>()
-> It<(RationalVector, T)> {
    Box::new(exhaustive_pairs_big_tiny(
        exhaustive_rational_vectors(),
        exhaustive_signeds(),
    ))
}

pub fn exhaustive_rational_vector_integer_vector_pair_gen() -> It<(RationalVector, IntegerVector)> {
    Box::new(exhaustive_pairs(
        exhaustive_rational_vectors(),
        exhaustive_integer_vectors(),
    ))
}

pub fn exhaustive_rational_vector_natural_vector_pair_gen() -> It<(RationalVector, NaturalVector)> {
    Box::new(exhaustive_pairs(
        exhaustive_rational_vectors(),
        exhaustive_natural_vectors(),
    ))
}

pub fn exhaustive_rational_vector_unsigned_vector_pair_gen<T: PrimitiveUnsigned>()
-> It<(RationalVector, UnsignedVector<T>)> {
    Box::new(exhaustive_pairs(
        exhaustive_rational_vectors(),
        exhaustive_unsigned_vectors(),
    ))
}

pub fn exhaustive_rational_vector_triple_gen()
-> It<(RationalVector, RationalVector, RationalVector)> {
    Box::new(exhaustive_triples_from_single(exhaustive_rational_vectors()))
}

pub fn exhaustive_rational_vector_pair_gen_var_1() -> It<(RationalVector, RationalVector)> {
    exhaustive_tuples_by_dimension(|dimension| {
        Box::new(exhaustive_pairs_from_single(
            exhaustive_rational_vectors_with_dimension(dimension),
        ))
    })
}

pub fn exhaustive_rational_vector_rational_vector_rational_triple_gen_var_1()
-> It<(RationalVector, RationalVector, Rational)> {
    exhaustive_tuples_by_dimension(|dimension| {
        Box::new(
            exhaustive_pairs(
                exhaustive_pairs_from_single(exhaustive_rational_vectors_with_dimension(dimension)),
                exhaustive_rationals(),
            )
            .map(|((v, w), c)| (v, w, c)),
        )
    })
}

pub fn exhaustive_rational_vector_rational_vector_rational_unsigned_quadruple_gen_var_1()
-> It<(RationalVector, RationalVector, Rational, u64)> {
    Box::new(
        exhaustive_pairs_big_tiny(
            exhaustive_rational_vector_rational_vector_rational_triple_gen_var_1(),
            exhaustive_unsigneds::<u64>(),
        )
        .map(|((v, w, c), bits)| (v, w, c, bits)),
    )
}

pub fn exhaustive_rational_vector_triple_gen_var_1()
-> It<(RationalVector, RationalVector, RationalVector)> {
    exhaustive_tuples_by_dimension(|dimension| {
        Box::new(exhaustive_triples_from_single(
            exhaustive_rational_vectors_with_dimension(dimension),
        ))
    })
}

pub fn exhaustive_rational_vector_pair_gen_var_2() -> It<(RationalVector, RationalVector)> {
    Box::new(exhaustive_pairs_from_single(
        exhaustive_rational_vectors_with_dimension(3),
    ))
}

pub fn exhaustive_rational_vector_triple_gen_var_2()
-> It<(RationalVector, RationalVector, RationalVector)> {
    Box::new(exhaustive_triples_from_single(
        exhaustive_rational_vectors_with_dimension(3),
    ))
}

pub fn exhaustive_rational_vector_rational_pair_gen() -> It<(RationalVector, Rational)> {
    Box::new(exhaustive_pairs(
        exhaustive_rational_vectors(),
        exhaustive_rationals(),
    ))
}

pub fn exhaustive_rational_vector_rational_pair_gen_var_1() -> It<(RationalVector, Rational)> {
    Box::new(exhaustive_pairs(
        exhaustive_rational_vectors(),
        exhaustive_nonzero_rationals(),
    ))
}

// -- Vec<Rational> --

pub fn exhaustive_rational_vec_gen() -> It<Vec<Rational>> {
    Box::new(exhaustive_vecs(exhaustive_rationals()))
}

pub fn exhaustive_rational_polynomial_gen() -> It<RationalPolynomial> {
    Box::new(exhaustive_rational_polynomials())
}
pub fn exhaustive_rational_polynomial_pair_gen() -> It<(RationalPolynomial, RationalPolynomial)> {
    Box::new(exhaustive_pairs_from_single(
        exhaustive_rational_polynomials(),
    ))
}

pub fn exhaustive_rational_polynomial_pair_gen_var_6()
-> It<(RationalPolynomial, RationalPolynomial)> {
    exhaustive_rational_polynomial_pair_gen()
}

// Pairs `(p * q, q)` of `RationalPolynomial`s where `q` is not constant.
pub fn exhaustive_rational_polynomial_pair_gen_var_5()
-> It<(RationalPolynomial, RationalPolynomial)> {
    Box::new(
        exhaustive_rational_polynomial_pair_gen()
            .filter(|(_, q)| q.len() > 1)
            .map(|(p, q)| (p * &q, q)),
    )
}

// Pairs `(p * q, q)` of `RationalPolynomial`s where `q` is nonzero.
pub fn exhaustive_rational_polynomial_pair_gen_var_4()
-> It<(RationalPolynomial, RationalPolynomial)> {
    Box::new(
        exhaustive_rational_polynomial_pair_gen()
            .filter(|(_, q)| q.len() != 0)
            .map(|(p, q)| (p * &q, q)),
    )
}

// Pairs of `RationalPolynomial`s where the second is nonzero.
pub fn exhaustive_rational_polynomial_pair_gen_var_3()
-> It<(RationalPolynomial, RationalPolynomial)> {
    Box::new(exhaustive_rational_polynomial_pair_gen().filter(|(_, q)| q.len() != 0))
}

pub fn exhaustive_rational_polynomial_pair_gen_var_1()
-> It<(RationalPolynomial, RationalPolynomial)> {
    Box::new(exhaustive_pairs(
        exhaustive_rational_polynomials_min_degree(4),
        exhaustive_rational_polynomials_min_degree(2),
    ))
}

pub fn exhaustive_rational_polynomial_pair_gen_var_2()
-> It<(RationalPolynomial, RationalPolynomial)> {
    Box::new(
        exhaustive_triples(
            exhaustive_rational_polynomials_min_degree(4),
            exhaustive_rationals(),
            exhaustive_nonzero_rationals(),
        )
        .map(|(p, a, b)| (p, RationalPolynomial::from_coefficients_asc(vec![a, b]))),
    )
}

pub fn exhaustive_rational_polynomial_rational_polynomial_unsigned_triple_gen_var_1()
-> It<(RationalPolynomial, RationalPolynomial, u64)> {
    Box::new(exhaustive_triples_xxy(
        exhaustive_rational_polynomials(),
        primitive_int_increasing_inclusive_range(0, 19),
    ))
}

// Triples `(p, q, len)` where the constant coefficient of `q` is nonzero and `len` is at most 19.
pub fn exhaustive_rational_polynomial_rational_polynomial_unsigned_triple_gen_var_4()
-> It<(RationalPolynomial, RationalPolynomial, u64)> {
    Box::new(
        exhaustive_rational_polynomial_rational_polynomial_unsigned_triple_gen_var_1()
            .filter(|(_, q, _)| q.coefficient(0) != 0u32),
    )
}

// Triples `(p, q, len)` where `q` has constant coefficient 0 and `len` is at most 19.
pub fn exhaustive_rational_polynomial_rational_polynomial_unsigned_triple_gen_var_2()
-> It<(RationalPolynomial, RationalPolynomial, u64)> {
    Box::new(
        exhaustive_triples_xxy(
            exhaustive_rational_polynomials(),
            primitive_int_increasing_inclusive_range(0, 19),
        )
        .map(|(p, q, len)| (p, q.mul_power_of_x(1), len)),
    )
}

// Triples `(p, q, len)` where `q` has constant coefficient 0 and `len` is at most 1000.
pub fn exhaustive_rational_polynomial_rational_polynomial_unsigned_triple_gen_var_3()
-> It<(RationalPolynomial, RationalPolynomial, u64)> {
    Box::new(
        exhaustive_triples_xxy(
            exhaustive_rational_polynomials(),
            primitive_int_increasing_inclusive_range(0, 1000),
        )
        .map(|(p, q, len)| (p, q.mul_power_of_x(1), len)),
    )
}

pub fn exhaustive_rational_polynomial_triple_gen()
-> It<(RationalPolynomial, RationalPolynomial, RationalPolynomial)> {
    Box::new(exhaustive_triples_from_single(
        exhaustive_rational_polynomials(),
    ))
}

pub fn exhaustive_rational_polynomial_unsigned_polynomial_pair_gen<T: PrimitiveUnsigned>()
-> It<(RationalPolynomial, UnsignedPolynomial<T>)> {
    Box::new(exhaustive_pairs(
        exhaustive_rational_polynomials(),
        exhaustive_unsigned_polynomials(),
    ))
}

pub fn exhaustive_rational_polynomial_unsigned_polynomial_unsigned_triple_gen_var_1<
    T: PrimitiveUnsigned,
>() -> It<(RationalPolynomial, UnsignedPolynomial<T>, u64)> {
    Box::new(exhaustive_triples(
        exhaustive_rational_polynomials(),
        exhaustive_unsigned_polynomials(),
        primitive_int_increasing_inclusive_range(0, 19),
    ))
}

pub fn exhaustive_rational_polynomial_integer_polynomial_pair_gen()
-> It<(RationalPolynomial, IntegerPolynomial)> {
    Box::new(exhaustive_pairs(
        exhaustive_rational_polynomials(),
        exhaustive_integer_polynomials(),
    ))
}

pub fn exhaustive_rational_polynomial_integer_polynomial_unsigned_triple_gen_var_1()
-> It<(RationalPolynomial, IntegerPolynomial, u64)> {
    Box::new(exhaustive_triples(
        exhaustive_rational_polynomials(),
        exhaustive_integer_polynomials(),
        primitive_int_increasing_inclusive_range(0, 19),
    ))
}

pub fn exhaustive_integer_polynomial_rational_pair_gen() -> It<(IntegerPolynomial, Rational)> {
    Box::new(exhaustive_pairs(
        exhaustive_integer_polynomials(),
        exhaustive_rationals(),
    ))
}

pub fn exhaustive_integer_polynomial_rational_vec_pair_gen()
-> It<(IntegerPolynomial, Vec<Rational>)> {
    Box::new(exhaustive_pairs(
        exhaustive_integer_polynomials(),
        exhaustive_vecs(exhaustive_rationals()),
    ))
}

pub fn exhaustive_integer_polynomial_rational_pair_gen_var_1() -> It<(IntegerPolynomial, Rational)>
{
    Box::new(exhaustive_pairs(
        exhaustive_integer_polynomials_min_degree(40),
        exhaustive_rationals(),
    ))
}

pub fn exhaustive_rational_polynomial_natural_polynomial_pair_gen()
-> It<(RationalPolynomial, NaturalPolynomial)> {
    Box::new(exhaustive_pairs(
        exhaustive_rational_polynomials(),
        exhaustive_natural_polynomials(),
    ))
}

pub fn exhaustive_rational_polynomial_natural_polynomial_unsigned_triple_gen_var_1()
-> It<(RationalPolynomial, NaturalPolynomial, u64)> {
    Box::new(exhaustive_triples(
        exhaustive_rational_polynomials(),
        exhaustive_natural_polynomials(),
        primitive_int_increasing_inclusive_range(0, 19),
    ))
}

pub fn exhaustive_rational_polynomial_gaussian_rational_pair_gen()
-> It<(RationalPolynomial, GaussianRational)> {
    Box::new(exhaustive_pairs(
        exhaustive_rational_polynomials(),
        exhaustive_gaussian_rationals(),
    ))
}

pub fn exhaustive_rational_polynomial_gaussian_integer_pair_gen()
-> It<(RationalPolynomial, GaussianInteger)> {
    Box::new(exhaustive_pairs(
        exhaustive_rational_polynomials(),
        exhaustive_gaussian_integers(),
    ))
}

pub fn exhaustive_rational_polynomial_rational_pair_gen() -> It<(RationalPolynomial, Rational)> {
    Box::new(exhaustive_pairs(
        exhaustive_rational_polynomials(),
        exhaustive_rationals(),
    ))
}

// rustfmt keeps a signature of exactly 101 columns on one line, so it is laid out by hand.
#[rustfmt::skip]
pub fn exhaustive_rational_polynomial_rational_pair_gen_var_1()
-> It<(RationalPolynomial, Rational)> {
    Box::new(exhaustive_pairs(
        exhaustive_rational_polynomials_min_degree(50),
        exhaustive_rationals(),
    ))
}

// rustfmt keeps a signature of exactly 101 columns on one line, so it is laid out by hand.
#[rustfmt::skip]
pub fn exhaustive_rational_polynomial_rational_pair_gen_var_2()
-> It<(RationalPolynomial, Rational)> {
    Box::new(exhaustive_pairs(
        exhaustive_rational_polynomials(),
        exhaustive_integers().map(Rational::from),
    ))
}

pub fn exhaustive_rational_polynomial_rational_rational_triple_gen()
-> It<(RationalPolynomial, Rational, Rational)> {
    Box::new(exhaustive_triples_xyy(
        exhaustive_rational_polynomials(),
        exhaustive_rationals(),
    ))
}

pub fn exhaustive_rational_polynomial_rational_vec_pair_gen()
-> It<(RationalPolynomial, Vec<Rational>)> {
    Box::new(exhaustive_pairs(
        exhaustive_rational_polynomials(),
        exhaustive_vecs(exhaustive_rationals()),
    ))
}

pub fn exhaustive_rational_polynomial_integer_pair_gen() -> It<(RationalPolynomial, Integer)> {
    Box::new(exhaustive_pairs(
        exhaustive_rational_polynomials(),
        exhaustive_integers(),
    ))
}

pub fn exhaustive_rational_polynomial_integer_vec_pair_gen()
-> It<(RationalPolynomial, Vec<Integer>)> {
    Box::new(exhaustive_pairs(
        exhaustive_rational_polynomials(),
        exhaustive_vecs(exhaustive_integers()),
    ))
}

pub fn exhaustive_rational_polynomial_natural_pair_gen() -> It<(RationalPolynomial, Natural)> {
    Box::new(exhaustive_pairs(
        exhaustive_rational_polynomials(),
        exhaustive_naturals(),
    ))
}

pub fn exhaustive_rational_polynomial_natural_pair_gen_var_1() -> It<(RationalPolynomial, Natural)>
{
    Box::new(exhaustive_pairs(
        exhaustive_rational_polynomials(),
        exhaustive_positive_naturals(),
    ))
}

pub fn exhaustive_rational_polynomial_integer_polynomial_natural_triple_gen_var_1()
-> It<(RationalPolynomial, IntegerPolynomial, Natural)> {
    Box::new(exhaustive_triples(
        exhaustive_rational_polynomials(),
        exhaustive_integer_polynomials(),
        exhaustive_positive_naturals(),
    ))
}

pub fn exhaustive_rational_polynomial_signed_pair_gen<T: PrimitiveSigned>()
-> It<(RationalPolynomial, T)> {
    Box::new(exhaustive_pairs(
        exhaustive_rational_polynomials(),
        exhaustive_signeds(),
    ))
}

pub fn exhaustive_rational_polynomial_signed_pair_gen_var_1<T: PrimitiveSigned>()
-> It<(RationalPolynomial, T)> {
    Box::new(exhaustive_pairs_big_tiny(
        exhaustive_rational_polynomials(),
        exhaustive_signeds(),
    ))
}

pub fn exhaustive_rational_polynomial_unsigned_pair_gen<T: PrimitiveUnsigned>()
-> It<(RationalPolynomial, T)> {
    Box::new(exhaustive_pairs(
        exhaustive_rational_polynomials(),
        exhaustive_unsigneds(),
    ))
}

pub fn exhaustive_rational_polynomial_unsigned_pair_gen_var_1() -> It<(RationalPolynomial, u64)> {
    Box::new(exhaustive_pairs_big_tiny(
        exhaustive_rational_polynomials(),
        primitive_int_increasing_inclusive_range(0, 19),
    ))
}

// Pairs `(p, len)` where the constant coefficient of `p` is nonzero and `len` is at most 19.
pub fn exhaustive_rational_polynomial_unsigned_pair_gen_var_4() -> It<(RationalPolynomial, u64)> {
    Box::new(
        exhaustive_rational_polynomial_unsigned_pair_gen_var_1()
            .filter(|(p, _)| p.coefficient(0) != 0u32),
    )
}

pub fn exhaustive_rational_polynomial_unsigned_unsigned_triple_gen_var_2()
-> It<(RationalPolynomial, u64, u64)> {
    Box::new(
        exhaustive_triples_xyy(
            exhaustive_rational_polynomials(),
            primitive_int_increasing_inclusive_range(0, 19),
        )
        .map(|(p, start, len)| (p, start, start + len)),
    )
}

pub fn exhaustive_rational_polynomial_unsigned_unsigned_triple_gen_var_1()
-> It<(RationalPolynomial, u64, u64)> {
    Box::new(exhaustive_triples(
        exhaustive_rational_polynomials(),
        primitive_int_increasing_inclusive_range(0, 19),
        exhaustive_unsigneds::<u64>(),
    ))
}

pub fn exhaustive_rational_polynomial_unsigned_pair_gen_var_2() -> It<(RationalPolynomial, u64)> {
    Box::new(
        exhaustive_rational_polynomial_unsigned_pair_gen_var_1()
            .filter(|&(_, k)| k != 0)
            .map(|(p, k)| (p.compose_power_of_x(k), k)),
    )
}

pub fn exhaustive_rational_polynomial_unsigned_pair_gen_var_3<T: PrimitiveUnsigned>()
-> It<(RationalPolynomial, T)> {
    Box::new(exhaustive_pairs_big_tiny(
        exhaustive_rational_polynomials(),
        exhaustive_unsigneds(),
    ))
}

pub fn exhaustive_rational_vector_unsigned_vec_pair_gen_var_1() -> It<(RationalVector, Vec<u64>)> {
    exhaustive_tuples_by_dimension(|dimension| {
        Box::new(exhaustive_pairs(
            exhaustive_rational_vectors_with_dimension(dimension),
            exhaustive_index_vecs(dimension),
        ))
    })
}

pub fn exhaustive_rational_matrix_gen_var_2() -> It<RationalMatrix> {
    exhaustive_rational_matrix_gen_var_1()
}

pub fn exhaustive_rational_matrix_unsigned_unsigned_triple_gen_var_4()
-> It<(RationalMatrix, u64, u64)> {
    Box::new(exhaustive_rational_matrix_gen_var_2().flat_map(square_matrix_positions))
}

pub fn exhaustive_rational_matrix_gen_var_4() -> It<RationalMatrix> {
    Box::new(exhaustive_rational_matrix_gen_var_2().filter(|a| a.height() <= 8))
}

pub fn exhaustive_rational_matrix_pair_gen_var_6() -> It<(RationalMatrix, RationalMatrix)> {
    exhaustive_rational_matrix_pair_gen_var_3()
}

pub fn exhaustive_rational_matrix_rational_vector_pair_gen_var_3()
-> It<(RationalMatrix, RationalVector)> {
    exhaustive_rational_matrix_rational_vector_pair_gen_var_2()
}

// Matrices of any shape with small elements, for linear algebra.
pub fn exhaustive_rational_matrix_gen_var_3() -> It<RationalMatrix> {
    exhaustive_rational_matrix_gen()
}

pub fn exhaustive_rational_matrix_unsigned_rational_triple_gen_var_2()
-> It<(RationalMatrix, u64, Rational)> {
    exhaustive_rational_matrix_unsigned_rational_triple_gen_var_1()
}

pub fn exhaustive_rational_polynomial_unsigned_pair_gen_var_5() -> It<(RationalPolynomial, u64)> {
    Box::new(
        exhaustive_rational_polynomial_unsigned_pair_gen_var_4()
            .map(|(q, len)| (q.mul_power_of_x(1), len)),
    )
}

// -- (RationalPolynomial, RationalMatrix) --

pub fn exhaustive_rational_polynomial_rational_matrix_pair_gen_var_1()
-> It<(RationalPolynomial, RationalMatrix)> {
    Box::new(
        exhaustive_pairs(
            exhaustive_rational_polynomials(),
            exhaustive_rational_square_matrices(),
        )
        .filter(|(_, a)| a.height() <= 8),
    )
}
