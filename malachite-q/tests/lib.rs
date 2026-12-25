// Copyright © 2026 Mikhail Hogrefe
//
// This file is part of Malachite.
//
// Malachite is free software: you can redistribute it and/or modify it under the terms of the GNU
// Lesser General Public License (LGPL) as published by the Free Software Foundation; either version
// 3 of the License, or (at your option) any later version. See <https://www.gnu.org/licenses/>.

#![allow(
    unstable_name_collisions,
    clippy::bool_assert_comparison,
    clippy::assertions_on_constants,
    clippy::cognitive_complexity,
    clippy::excessive_precision,
    clippy::many_single_char_names,
    clippy::range_plus_one,
    clippy::suspicious_arithmetic_impl,
    clippy::suspicious_op_assign_impl,
    clippy::too_many_arguments,
    clippy::float_cmp,
    clippy::type_complexity
)]
#![warn(
    clippy::cast_lossless,
    clippy::comparison_chain,
    clippy::explicit_into_iter_loop,
    clippy::explicit_iter_loop,
    clippy::filter_map_next,
    clippy::large_digit_groups,
    clippy::manual_filter_map,
    clippy::manual_find_map,
    clippy::map_flatten,
    clippy::map_unwrap_or,
    clippy::match_same_arms,
    clippy::missing_const_for_fn,
    clippy::mut_mut,
    clippy::needless_borrow,
    clippy::needless_continue,
    clippy::needless_pass_by_value,
    clippy::option_if_let_else,
    clippy::print_stdout,
    clippy::redundant_closure_for_method_calls,
    clippy::single_match_else,
    clippy::trait_duplication_in_bounds,
    clippy::type_repetition_in_bounds,
    clippy::uninlined_format_args,
    clippy::unused_self,
    clippy::if_not_else,
    clippy::manual_assert,
    clippy::range_plus_one,
    clippy::redundant_else,
    clippy::semicolon_if_nothing_returned,
    clippy::cloned_instead_of_copied,
    clippy::flat_map_option,
    clippy::unnecessary_wraps,
    clippy::unnested_or_patterns,
    clippy::trivially_copy_pass_by_ref
)]

extern crate itertools;
#[macro_use]
extern crate malachite_base;
extern crate malachite_nz;
extern crate malachite_q;
extern crate num;
extern crate rug;

pub mod gaussian_rational {
    pub mod arithmetic {
        pub mod abs_squared;
        pub mod add;
        pub mod add_mul;
        pub mod canonical_primitive_part;
        pub mod canonical_unit_i_pow;
        pub mod canonicalize_gaussian_unit;
        pub mod canonicalize_unit;
        pub mod conjugate;
        pub mod content_and_primitive_part;
        pub mod div;
        pub mod div_i;
        pub mod height;
        pub mod is_power_of_2;
        pub mod is_unit;
        pub mod mul;
        pub mod mul_add_mul;
        pub mod mul_i;
        pub mod mul_i_pow;
        pub mod mul_sub_mul;
        pub mod neg;
        pub mod pow;
        pub mod power_of_2;
        pub mod reciprocal;
        pub mod root;
        pub mod shl;
        pub mod shr;
        pub mod sqrt;
        pub mod square;
        pub mod sub;
        pub mod sub_mul;
    }
    pub mod basic {
        pub mod constants;
        pub mod default;
        pub mod named;
        pub mod size;
    }
    pub mod comparison {
        pub mod cmp;
        pub mod cmp_abs;
        pub mod eq_abs;
        pub mod eq_abs_gaussian_integer;
        pub mod eq_abs_integer;
        pub mod eq_abs_natural;
        pub mod eq_abs_primitive_float;
        pub mod eq_abs_primitive_int;
        pub mod eq_abs_rational;
        pub mod partial_cmp_abs_gaussian_integer;
        pub mod partial_cmp_abs_integer;
        pub mod partial_cmp_abs_natural;
        pub mod partial_cmp_abs_primitive_float;
        pub mod partial_cmp_abs_primitive_int;
        pub mod partial_cmp_abs_rational;
        pub mod partial_eq_gaussian_integer;
        pub mod partial_eq_integer;
        pub mod partial_eq_natural;
        pub mod partial_eq_primitive_float;
        pub mod partial_eq_primitive_int;
        pub mod partial_eq_rational;
        pub mod polar_cmp;
    }
    pub mod conversion {
        pub mod clone;
        pub mod from;
        pub mod from_numerator_and_denominator;
        pub mod from_primitive_float;
        pub mod from_real_and_imaginary;
        pub mod gaussian_integer_from_gaussian_rational;
        pub mod imaginary_from;
        pub mod integer_from_gaussian_rational;
        pub mod is_gaussian_integer;
        pub mod is_integer;
        pub mod is_real;
        pub mod mutate_numerator_and_denominator;
        pub mod natural_from_gaussian_rational;
        pub mod primitive_float_from_gaussian_rational;
        pub mod primitive_int_from_gaussian_rational;
        pub mod rational_from_gaussian_rational;
        #[cfg(feature = "serde")]
        pub mod serde;
        pub mod string {
            pub mod from_string;
            pub mod latex;
            pub mod to_string;
            pub mod typst;
        }
        pub mod to_numerator_and_denominator;
        pub mod to_real_and_imaginary;
    }
    pub mod exhaustive {
        pub mod exhaustive_gaussian_rationals;
        pub mod exhaustive_imaginary_gaussian_rationals;
        pub mod exhaustive_real_gaussian_rationals;
    }
    pub mod logic {
        pub mod significant_bits;
    }
    pub mod random {
        pub mod random_gaussian_rationals;
        pub mod random_imaginary_gaussian_rationals;
        pub mod random_real_gaussian_rationals;
        pub mod striped_random_gaussian_rationals;
        pub mod striped_random_imaginary_gaussian_rationals;
        pub mod striped_random_real_gaussian_rationals;
    }
}

pub mod rational_matrix {
    pub mod access;
    pub mod arithmetic {
        pub mod add;
        pub mod add_mul;
        pub mod canonical_primitive_part;
        pub mod content;
        pub mod content_chained;
        pub mod integer_matrix_mul;
        pub mod is_solution;
        pub mod kronecker_product;
        pub mod mul;
        pub mod mul_integer_matrix;
        pub mod mul_vector;
        pub mod neg;
        pub mod pow;
        pub mod scalar_div;
        pub mod scalar_mul;
        pub mod shl;
        pub mod shr;
        pub mod square;
        pub mod sub;
        pub mod sub_mul;
        pub mod vector_mul;
    }
    pub mod basic {
        pub mod named;
        pub mod size;
    }
    pub mod column;
    pub mod column_iter;
    pub mod column_partition;
    pub mod columns;
    pub mod comparison {
        pub mod partial_eq_integer_matrix;
        pub mod partial_eq_natural_matrix;
        pub mod partial_eq_unsigned_matrix;
        pub mod shortlex_cmp;
    }
    pub mod concat_horizontal;
    pub mod concat_vertical;
    pub mod conversion {
        pub mod clone;
        pub mod from_columns;
        pub mod from_elements;
        pub mod from_elements_column_major;
        pub mod from_integer_matrix;
        pub mod from_natural_matrix;
        pub mod from_numerators_and_denominator;
        pub mod from_row_slices;
        pub mod from_rows;
        pub mod from_unsigned_matrix;
        pub mod integer_matrix_from_rational_matrix;
        pub mod natural_matrix_from_rational_matrix;
        #[cfg(feature = "serde")]
        pub mod serde;
        pub mod string {
            pub mod from_string;
            pub mod latex;
            pub mod to_string;
            pub mod typst;
        }
        pub mod to_elements;
        pub mod to_numerators_and_column_denominators;
        pub mod to_numerators_and_denominator;
        pub mod to_numerators_and_denominators;
        pub mod to_numerators_and_row_denominators;
        pub mod to_numerators_and_row_denominators_2;
        pub mod unsigned_matrix_from_rational_matrix;
    }
    pub mod dimensions;
    pub mod equal_columns;
    pub mod equal_rows;
    pub mod exhaustive {
        pub mod exhaustive_rational_matrices;
    }
    pub mod linear_algebra {
        pub mod adjugate;
        pub mod characteristic_polynomial;
        pub mod cofactor;
        pub mod determinant;
        pub mod determinant_sign;
        pub mod gram;
        pub mod gram_schmidt;
        pub mod inverse;
        pub mod minimal_polynomial;
        pub mod minor;
        pub mod permanent;
        pub mod reduced_row_echelon_form;
        pub mod similarity_transform;
        pub mod solve;
        pub mod trace;
    }
    pub mod modular {
        pub mod mod_natural;
        pub mod reconstruct;
    }
    pub mod hilbert;
    pub mod identity;
    pub mod is_diagonal;
    pub mod is_empty;
    pub mod is_identity;
    pub mod is_lower_triangular;
    pub mod is_rectangular_identity;
    pub mod is_skew_symmetric;
    pub mod is_square;
    pub mod is_symmetric;
    pub mod is_upper_triangular;
    pub mod is_zero;
    pub mod is_zero_row;
    pub mod max_bits;
    pub mod random {
        pub mod random_rational_matrices;
        pub mod random_rational_matrices_from_iterator;
        pub mod random_rational_matrices_with_dimensions;
        pub mod random_rational_matrices_with_dimensions_from_iterator;
        pub mod random_rational_square_matrices;
        pub mod random_rational_square_matrices_from_iterator;
        pub mod striped_random_rational_matrices;
        pub mod striped_random_rational_matrices_with_dimensions;
        pub mod striped_random_rational_square_matrices;
    }
    pub mod permute_rows;
    pub mod rectangular_identity;
    pub mod reverse_columns;
    pub mod reverse_rows;
    pub mod row;
    pub mod row_iter;
    pub mod rows;
    pub mod set_column;
    pub mod set_row;
    pub mod set_window;
    pub mod set_zero;
    pub mod standard_basis_index;
    pub mod standard_basis_matrix;
    pub mod swap_columns;
    pub mod swap_rows;
    pub mod transpose;
    pub mod window;
    pub mod without_row_and_column;
    pub mod zero;
}
pub mod rational_polynomial {
    pub mod arithmetic {
        pub mod add;
        pub mod canonical_primitive_part;
        pub mod canonicalize_unit;
        pub mod compose;
        pub mod compose_power_of_x;
        pub mod content;
        pub mod coprime_with;
        pub mod deflate_power_of_x;
        pub mod div;
        pub mod div_exact_by_polynomial;
        pub mod div_power_of_x;
        pub mod div_rem;
        pub mod divisible_by;
        pub mod evaluate;
        pub mod evaluate_at_matrix;
        pub mod evaluate_many;
        pub mod exponent_gcd;
        pub mod extended_gcd;
        pub mod from_rational_roots;
        pub mod from_roots;
        pub mod gcd;
        pub mod height;
        pub mod is_unit;
        pub mod l2_norm_squared;
        pub mod lcm;
        pub mod make_monic;
        pub mod mul;
        pub mod mul_power_of_x;
        pub mod neg;
        pub mod pow;
        pub mod rem;
        pub mod rem_precomputed;
        pub mod remove_power;
        pub mod shl;
        pub mod shr;
        pub mod square;
        pub mod sub;
        pub mod taylor_shift;
    }
    pub mod basic {
        pub mod coefficients;
        pub mod constants;
        pub mod mutate_coefficient;
        pub mod named;
        pub mod size;
    }
    pub mod calculus {
        pub mod derivative;
        pub mod integral;
        pub mod nth_derivative;
    }
    pub mod comparison {
        pub mod cmp;
        pub mod eq_truncated;
        pub mod partial_eq_gaussian_integer;
        pub mod partial_eq_gaussian_rational;
        pub mod partial_eq_integer;
        pub mod partial_eq_integer_polynomial;
        pub mod partial_eq_natural;
        pub mod partial_eq_natural_polynomial;
        pub mod partial_eq_primitive_int;
        pub mod partial_eq_rational;
        pub mod partial_eq_unsigned_polynomial;
        pub mod shortlex_cmp;
    }
    pub mod conversion {
        pub mod clone;
        pub mod from_coefficients_asc;
        pub mod from_integer_polynomial;
        pub mod from_natural_polynomial;
        pub mod from_rational;
        pub mod from_unsigned_polynomial;
        pub mod integer_polynomial_from_rational_polynomial;
        pub mod mutate_numerator_or_denominator;
        pub mod natural_polynomial_from_rational_polynomial;
        pub mod serde;
        pub mod string {
            pub mod from_string;
            pub mod latex;
            pub mod to_string;
            pub mod typst;
        }
        pub mod unsigned_polynomial_from_rational_polynomial;
    }
    pub mod exhaustive {
        pub mod exhaustive_rational_polynomials;
    }
    pub mod logic {
        pub mod significant_bits;
    }
    pub mod random {
        pub mod properties;
        pub mod random_rational_polynomials;
        pub mod random_rational_polynomials_degree_inclusive_range;
        pub mod random_rational_polynomials_degree_range;
        pub mod random_rational_polynomials_min_degree;
        pub mod random_rational_polynomials_with_degree;
        pub mod striped_random_rational_polynomials;
        pub mod striped_random_rational_polynomials_degree_inclusive_range;
        pub mod striped_random_rational_polynomials_degree_range;
        pub mod striped_random_rational_polynomials_min_degree;
        pub mod striped_random_rational_polynomials_with_degree;
    }
    pub mod series {
        pub mod add_truncated;
        pub mod compose_truncated;
        pub mod compositional_inverse_truncated;
        pub mod div_truncated;
        pub mod inverse_truncated;
        pub mod mul_truncated;
        pub mod pow_truncated;
        pub mod square_truncated;
        pub mod sub_truncated;
    }
    pub mod special {
        pub mod bernoulli_polynomial;
        pub mod euler_polynomial;
    }
}
pub mod rational {
    pub mod arithmetic {
        pub mod abs;
        pub mod abs_diff;
        pub mod abs_squared;
        pub mod add;
        pub mod add_mul;
        pub mod add_mul_shl;
        pub mod average;
        pub mod canonical_unit_i_pow;
        pub mod canonicalize_gaussian_unit;
        pub mod canonicalize_unit;
        pub mod ceiling;
        pub mod cfrac_helpers;
        pub mod conjugate;
        pub mod div;
        pub mod floor;
        pub mod height;
        pub mod is_power_of_2;
        pub mod is_unit;
        pub mod mul;
        pub mod mul_add_mul;
        pub mod mul_sub_mul;
        pub mod neg;
        pub mod next_power_of_2;
        pub mod pow;
        pub mod power_of_2;
        pub mod reciprocal;
        pub mod root;
        pub mod round_to_multiple;
        pub mod round_to_multiple_of_power_of_2;
        pub mod shl;
        pub mod shr;
        pub mod sign;
        pub mod sqrt;
        pub mod square;
        pub mod sub;
        pub mod sub_mul;
        pub mod sub_mul_shl;
    }
    pub mod basic {
        pub mod constants;
        pub mod default;
        pub mod named;
        pub mod significant_bits;
        pub mod size;
    }
    pub mod comparison {
        pub mod cmp;
        pub mod cmp_abs;
        pub mod cmp_product;
        pub mod cmp_products;
        pub mod eq;
        pub mod eq_abs;
        pub mod eq_abs_integer;
        pub mod eq_abs_natural;
        pub mod eq_abs_primitive_float;
        pub mod eq_abs_primitive_int;
        pub mod hash;
        pub mod partial_cmp_abs_integer;
        pub mod partial_cmp_abs_natural;
        pub mod partial_cmp_abs_primitive_float;
        pub mod partial_cmp_abs_primitive_int;
        pub mod partial_cmp_integer;
        pub mod partial_cmp_natural;
        pub mod partial_cmp_primitive_float;
        pub mod partial_cmp_primitive_int;
        pub mod partial_eq_integer;
        pub mod partial_eq_natural;
        pub mod partial_eq_primitive_float;
        pub mod partial_eq_primitive_int;
    }
    pub mod conversion {
        pub mod clone;
        pub mod continued_fraction {
            pub mod convergents;
            pub mod from_continued_fraction;
            pub mod to_continued_fraction;
        }
        pub mod digits {
            #[allow(clippy::module_inception)]
            pub mod digits;
            pub mod factoradic_digits;
            pub mod foer_digits;
            pub mod from_digits;
            pub mod from_power_of_2_digits;
            pub mod power_of_2_digits;
            pub mod to_digits;
            pub mod to_power_of_2_digits;
        }
        pub mod from_bool;
        pub mod from_float_simplest;
        pub mod from_gaussian_integer;
        pub mod from_integer;
        pub mod from_natural;
        pub mod from_numerator_and_denominator;
        pub mod from_primitive_float;
        pub mod from_primitive_int;
        pub mod integer_from_rational;
        pub mod is_gaussian_integer;
        pub mod is_integer;
        pub mod is_real;
        pub mod mutate_numerator_or_denominator;
        pub mod natural_from_rational;
        pub mod primitive_float_from_rational;
        pub mod primitive_int_from_rational;
        pub mod sci_mantissa_and_exponent;
        pub mod serde;
        pub mod string {
            pub mod format_rational;
            pub mod from_sci_string;
            pub mod from_string;
            pub mod latex;
            pub mod to_sci;
            pub mod to_string;
            pub mod typst;
        }
        pub mod to_numerator_or_denominator;
    }
    pub mod exhaustive {
        pub mod exhaustive_negative_rationals;
        pub mod exhaustive_non_negative_rationals;
        pub mod exhaustive_nonzero_rationals;
        pub mod exhaustive_positive_rationals;
        pub mod exhaustive_rational_inclusive_range;
        pub mod exhaustive_rational_range;
        pub mod exhaustive_rational_range_to_infinity;
        pub mod exhaustive_rational_range_to_negative_infinity;
        pub mod exhaustive_rationals;
        pub mod exhaustive_rationals_by_height;
        pub mod exhaustive_rationals_with_denominator_inclusive_range;
        pub mod exhaustive_rationals_with_denominator_range;
        pub mod exhaustive_rationals_with_denominator_range_to_infinity;
        pub mod exhaustive_rationals_with_denominator_range_to_negative_infinity;
    }
    pub mod exponential {
        pub mod log_base;
        pub mod log_base_2;
        pub mod log_base_power_of_2;
    }
    pub mod factorization {
        pub mod express_as_power;
    }
    pub mod modular {
        pub mod mod_op;
        pub mod reconstruct;
    }
    pub mod number_theory {
        pub mod approximate;
        pub mod bernoulli_number;
        pub mod dedekind_sum;
        pub mod denominators_in_closed_interval;
        pub mod farey_neighbors;
        pub mod gcd;
        pub mod harmonic_number;
        pub mod simplest_rational_in_interval;
    }
    pub mod random {
        pub mod random_negative_rationals;
        pub mod random_non_negative_rationals;
        pub mod random_nonzero_rationals;
        pub mod random_positive_rationals;
        pub mod random_rational_inclusive_range;
        pub mod random_rational_range;
        pub mod random_rational_range_to_infinity;
        pub mod random_rational_range_to_negative_infinity;
        pub mod random_rational_with_denominator_inclusive_range;
        pub mod random_rational_with_denominator_range;
        pub mod random_rational_with_denominator_range_to_infinity;
        pub mod random_rational_with_denominator_range_to_negative_infinity;
        pub mod random_rationals;
        pub mod striped_random_negative_rationals;
        pub mod striped_random_non_negative_rationals;
        pub mod striped_random_nonzero_rationals;
        pub mod striped_random_positive_rationals;
        pub mod striped_random_rational_range_to_infinity;
        pub mod striped_random_rational_range_to_negative_infinity;
        pub mod striped_random_rationals;
    }
}
pub mod rational_vector {
    pub mod access;
    pub mod arithmetic {
        pub mod abs_squared;
        pub mod add;
        pub mod add_dot;
        pub mod add_dot_reversed;
        pub mod add_mul;
        pub mod add_mul_shl;
        pub mod canonical_primitive_part;
        pub mod canonicalize_sign;
        pub mod checked_abs;
        pub mod content;
        pub mod content_chained;
        pub mod cross;
        pub mod dot;
        pub mod dot_reversed;
        pub mod dot_sign;
        pub mod element_product;
        pub mod element_sum;
        pub mod entrywise_abs;
        pub mod entrywise_mul;
        pub mod generalized_cross;
        pub mod height;
        pub mod l1_norm;
        pub mod neg;
        pub mod scalar_div;
        pub mod scalar_mul;
        pub mod shl;
        pub mod shr;
        pub mod sub;
        pub mod sub_dot;
        pub mod sub_dot_reversed;
        pub mod sub_mul;
        pub mod sub_mul_shl;
        pub mod sum;
    }
    pub mod basic {
        pub mod named;
        pub mod size;
    }
    pub mod comparison {
        pub mod entrywise_max;
        pub mod entrywise_min;
        pub mod partial_eq_integer_vector;
        pub mod partial_eq_natural_vector;
        pub mod partial_eq_unsigned_vector;
        pub mod shortlex_cmp;
    }
    pub mod conversion {
        pub mod clone;
        pub mod from_elements;
        pub mod from_integer_vector;
        pub mod from_iterator;
        pub mod from_natural_vector;
        pub mod from_numerators_and_denominator;
        pub mod from_unsigned_vector;
        pub mod integer_vector_from_rational_vector;
        pub mod into_iterator;
        pub mod natural_vector_from_rational_vector;
        #[cfg(feature = "serde")]
        pub mod serde;
        pub mod string {
            pub mod from_string;
            pub mod latex;
            pub mod to_string;
            pub mod typst;
        }
        pub mod to_elements;
        pub mod to_numerators_and_denominator;
        pub mod unsigned_vector_from_rational_vector;
    }
    pub mod dimension;
    pub mod exhaustive {
        pub mod exhaustive_rational_vectors;
    }
    pub mod extend;
    pub mod height_index;
    pub mod is_zero;
    pub mod linear_algebra {
        pub mod are_affinely_independent;
        pub mod are_linearly_independent;
    }
    pub mod logic {
        pub mod significant_bits;
    }
    pub mod max_bits;
    pub mod pivot;
    pub mod push;
    pub mod select_coordinates;
    pub mod set_dimension;
    pub mod set_zero;
    pub mod random {
        pub mod random_ordered_unique_rational_vectors_with_dimension;
        pub mod random_ordered_unique_rational_vectors_with_dimension_from_iterator;
        pub mod random_rational_vectors;
        pub mod random_rational_vectors_from_iterator;
        pub mod random_rational_vectors_with_dimension;
        pub mod random_rational_vectors_with_dimension_from_iterator;
        pub mod striped_random_ordered_unique_rational_vectors_with_dimension;
        pub mod striped_random_rational_vectors;
        pub mod striped_random_rational_vectors_with_dimension;
    }
    pub mod sort;
    pub mod standard_basis_index;
    pub mod standard_basis_vector;
    pub mod sum_max_bits;
    pub mod zero;
}
