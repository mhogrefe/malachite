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
    clippy::type_complexity,
    clippy::multiple_bound_locations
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
extern crate num;
extern crate rug;

pub mod gaussian_integer {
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
        pub mod div_exact;
        pub mod div_i;
        pub mod div_rem;
        pub mod gcd;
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
        pub mod rem;
        pub mod root;
        pub mod shl;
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
        pub mod eq_abs_integer;
        pub mod eq_abs_natural;
        pub mod eq_abs_primitive_float;
        pub mod eq_abs_primitive_int;
        pub mod partial_cmp_abs_integer;
        pub mod partial_cmp_abs_natural;
        pub mod partial_cmp_abs_primitive_float;
        pub mod partial_cmp_abs_primitive_int;
        pub mod partial_eq_integer;
        pub mod partial_eq_natural;
        pub mod partial_eq_primitive_float;
        pub mod partial_eq_primitive_int;
        pub mod polar_cmp;
    }
    pub mod conversion {
        pub mod clone;
        pub mod from;
        pub mod from_primitive_float;
        pub mod imaginary_from;
        pub mod integer_from_gaussian_integer;
        pub mod is_gaussian_integer;
        pub mod is_integer;
        pub mod is_real;
        pub mod natural_from_gaussian_integer;
        pub mod primitive_float_from_gaussian_integer;
        pub mod primitive_int_from_gaussian_integer;
        #[cfg(feature = "serde")]
        pub mod serde;
        pub mod string {
            pub mod from_string;
            pub mod latex;
            pub mod to_string;
            pub mod typst;
        }
    }
    pub mod exhaustive {
        pub mod exhaustive_gaussian_integers;
        pub mod exhaustive_imaginary_gaussian_integers;
        pub mod exhaustive_real_gaussian_integers;
    }
    pub mod factorization {
        pub mod factor;
        pub mod is_prime;
        pub mod is_probable_prime;
        pub mod remove_one_plus_i;
    }
    pub mod logic {
        pub mod significant_bits;
    }
    pub mod random {
        pub mod random_gaussian_integers;
        pub mod random_imaginary_gaussian_integers;
        pub mod random_real_gaussian_integers;
        pub mod striped_random_gaussian_integers;
        pub mod striped_random_imaginary_gaussian_integers;
        pub mod striped_random_real_gaussian_integers;
    }
}

pub mod integer {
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
        pub mod conjugate;
        pub mod div;
        pub mod div_euclidean;
        pub mod div_exact;
        pub mod div_mod;
        pub mod div_mod_euclidean;
        pub mod div_round;
        pub mod is_power_of_2;
        pub mod is_unit;
        pub mod mul;
        pub mod mul_add_mul;
        pub mod mul_shr_round;
        pub mod mul_sub_mul;
        pub mod neg;
        pub mod parity;
        pub mod pow;
        pub mod power_of_2;
        pub mod root;
        pub mod round_to_multiple;
        pub mod round_to_multiple_of_power_of_2;
        pub mod shl;
        pub mod shl_round;
        pub mod shr;
        pub mod shr_round;
        pub mod shr_round_with_ordering;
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
        pub mod from_sign_and_abs;
        pub mod named;
        pub mod size;
    }
    pub mod comparison {
        pub mod cmp;
        pub mod cmp_abs;
        pub mod cmp_product;
        pub mod cmp_products;
        pub mod eq;
        pub mod eq_abs;
        pub mod eq_abs_natural;
        pub mod eq_abs_primitive_float;
        pub mod eq_abs_primitive_int;
        pub mod hash;
        pub mod partial_cmp_abs_natural;
        pub mod partial_cmp_abs_primitive_float;
        pub mod partial_cmp_abs_primitive_int;
        pub mod partial_cmp_natural;
        pub mod partial_cmp_primitive_float;
        pub mod partial_cmp_primitive_int;
        pub mod partial_eq_natural;
        pub mod partial_eq_primitive_float;
        pub mod partial_eq_primitive_int;
    }
    pub mod conversion {
        pub mod clone;
        pub mod from_bool;
        pub mod from_natural;
        pub mod from_primitive_float;
        pub mod from_primitive_int;
        pub mod from_twos_complement_limbs;
        pub mod is_gaussian_integer;
        pub mod is_integer;
        pub mod is_real;
        pub mod natural_from_integer;
        pub mod primitive_float_from_integer;
        pub mod primitive_int_from_integer;
        #[cfg(feature = "serde")]
        pub mod serde;
        pub mod string {
            pub mod fmt_exp;
            pub mod format_integer;
            pub mod from_sci_string;
            pub mod from_string;
            pub mod latex;
            pub mod to_sci;
            pub mod to_string;
            pub mod typst;
        }
        pub mod to_twos_complement_limbs;
    }
    pub mod exhaustive {
        pub mod exhaustive_integer_inclusive_range;
        pub mod exhaustive_integer_range;
        pub mod exhaustive_integer_range_to_infinity;
        pub mod exhaustive_integer_range_to_negative_infinity;
        pub mod exhaustive_integers;
        pub mod exhaustive_natural_integers;
        pub mod exhaustive_negative_integers;
        pub mod exhaustive_nonzero_integers;
        pub mod exhaustive_positive_integers;
        pub mod integer_decreasing_range_to_negative_infinity;
        pub mod integer_increasing_inclusive_range;
        pub mod integer_increasing_range;
        pub mod integer_increasing_range_to_infinity;
    }
    pub mod factorization {
        pub mod is_power;
        pub mod remove_power;
    }
    pub mod logic {
        pub mod and;
        pub mod assign_bit;
        pub mod assign_bits;
        pub mod bits;
        pub mod checked_count_ones;
        pub mod checked_count_zeros;
        pub mod checked_hamming_distance;
        pub mod clear_bit;
        pub mod flip_bit;
        pub mod from_bits;
        pub mod get_bit;
        pub mod get_bits;
        pub mod index_of_next_false_bit;
        pub mod index_of_next_true_bit;
        pub mod low_mask;
        pub mod not;
        pub mod or;
        pub mod set_bit;
        pub mod significant_bits;
        pub mod to_bits;
        pub mod trailing_zeros;
        pub mod xor;
    }
    pub mod modular {
        pub mod balanced_mod;
        pub mod balanced_mod_power_of_2;
        pub mod crt;
        pub mod divisible_by;
        pub mod divisible_by_power_of_2;
        pub mod eq_mod;
        pub mod eq_mod_power_of_2;
        pub mod mod_euclidean;
        pub mod mod_op;
        pub mod mod_power_of_2;
    }
    pub mod number_theory {
        pub mod binomial_coefficient;
        pub mod euler_number;
        pub mod extended_gcd;
        pub mod falling_factorial;
        pub mod gcd;
        pub mod kronecker_symbol;
        pub mod rising_factorial;
        pub mod stirling_number_of_the_first_kind;
    }
    pub mod random {
        pub mod get_random_integer_from_range_to_infinity;
        pub mod get_random_integer_from_range_to_negative_infinity;
        pub mod get_striped_random_integer_from_inclusive_range;
        pub mod get_striped_random_integer_from_range;
        pub mod get_striped_random_integer_from_range_to_infinity;
        pub mod get_striped_random_integer_from_range_to_negative_infinity;
        pub mod get_uniform_random_integer_from_inclusive_range;
        pub mod get_uniform_random_integer_from_range;
        pub mod random_integer_inclusive_range;
        pub mod random_integer_range;
        pub mod random_integer_range_to_infinity;
        pub mod random_integer_range_to_negative_infinity;
        pub mod random_integers;
        pub mod random_natural_integers;
        pub mod random_negative_integers;
        pub mod random_nonzero_integers;
        pub mod random_positive_integers;
        pub mod striped_random_integer_inclusive_range;
        pub mod striped_random_integer_range;
        pub mod striped_random_integer_range_to_infinity;
        pub mod striped_random_integer_range_to_negative_infinity;
        pub mod striped_random_integers;
        pub mod striped_random_natural_integers;
        pub mod striped_random_negative_integers;
        pub mod striped_random_nonzero_integers;
        pub mod striped_random_positive_integers;
        pub mod uniform_random_integer_inclusive_range;
        pub mod uniform_random_integer_range;
    }
}
pub mod integer_matrix {
    pub mod access;
    pub mod arithmetic {
        pub mod add;
        pub mod add_mul;
        pub mod add_mul_unsigned_matrix;
        pub mod canonical_primitive_part;
        pub mod content;
        pub mod content_chained;
        pub mod div_exact;
        pub mod entrywise_shl_round;
        pub mod entrywise_shr_round;
        pub mod fraction_matrix;
        pub mod kronecker_product;
        pub mod mul;
        pub mod mul_vector;
        pub mod neg;
        pub mod pow;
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
        pub mod from_natural_matrix;
        pub mod from_row_slices;
        pub mod from_rows;
        pub mod from_unsigned_matrix;
        pub mod natural_matrix_from_integer_matrix;
        #[cfg(feature = "serde")]
        pub mod serde;
        pub mod string {
            pub mod from_string;
            pub mod latex;
            pub mod to_string;
            pub mod typst;
        }
        pub mod to_elements;
        pub mod unsigned_matrix_from_integer_matrix;
    }
    pub mod dimensions;
    pub mod equal_columns;
    pub mod equal_rows;
    pub mod exhaustive {
        pub mod exhaustive_integer_matrices;
    }
    pub mod linear_algebra {
        pub mod adjugate;
        pub mod can_solve_dixon;
        pub mod can_solve_multi_mod;
        pub mod certify_lu_mod_p;
        pub mod characteristic_polynomial;
        pub mod cofactor;
        pub mod determinant;
        pub mod determinant_bound;
        pub mod determinant_sign;
        pub mod elementary_divisors;
        pub mod fraction_free_lu_decomposition;
        pub mod gram;
        pub mod hermite_normal_form;
        pub mod hermite_normal_form_and_transform;
        pub mod inverse;
        pub mod is_in_hermite_normal_form;
        pub mod is_in_reduced_row_echelon_form_with_rank;
        pub mod is_in_smith_normal_form;
        pub mod is_lll_reduced;
        pub mod is_lll_reduced_d;
        pub mod is_lll_reduced_gram;
        pub mod is_lll_reduced_gram_with_removal;
        pub mod is_lll_reduced_mpf;
        pub mod is_lll_reduced_with_removal;
        pub mod lll_float;
        pub mod lll_packed;
        pub mod lll_reduce;
        pub mod lll_reduce_and_transform;
        pub mod lll_reduce_gram;
        pub mod lll_reduce_gram_and_transform;
        pub mod lll_reduce_gram_with_removal;
        pub mod lll_reduce_l2;
        pub mod lll_reduce_l2_gram;
        pub mod lll_reduce_l2_mpf;
        pub mod lll_reduce_l2_mpf_gram;
        pub mod lll_reduce_original;
        pub mod lll_reduce_storjohann;
        pub mod lll_reduce_storjohann_ulll;
        pub mod lll_reduce_ulll;
        pub mod lll_reduce_with_removal;
        pub mod minimal_polynomial;
        pub mod minor;
        pub mod permanent;
        pub mod reduced_row_echelon_form;
        pub mod similarity_transform;
        pub mod smith_normal_form;
        pub mod smith_normal_form_and_transforms;
        pub mod solve;
        pub mod solve_bounds;
        pub mod solve_dixon;
        pub mod solve_multi_mod;
        pub mod solve_p_adic;
        pub mod submatrix_determinant_bound;
        pub mod trace;
        pub mod word_lu;
    }
    pub mod modular {
        pub mod balanced_mod;
        pub mod balanced_mod_power_of_2;
        pub mod crt;
        pub mod mod_op;
        pub mod mod_power_of_2;
        pub mod multi_crt;
        pub mod multi_mod;
    }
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
        pub mod properties;
        pub mod random_ajtai_matrices;
        pub mod random_integer_matrices;
        pub mod random_integer_matrices_from_elementary_operations;
        pub mod random_integer_matrices_from_iterator;
        pub mod random_integer_matrices_with_determinant;
        pub mod random_integer_matrices_with_dimensions;
        pub mod random_integer_matrices_with_dimensions_from_iterator;
        pub mod random_integer_matrices_with_permuted_diagonal;
        pub mod random_integer_matrices_with_rank;
        pub mod random_integer_matrices_with_rank_and_up_to_bits;
        pub mod random_integer_relation_matrices;
        pub mod random_integer_square_matrices;
        pub mod random_integer_square_matrices_from_iterator;
        pub mod random_lower_ntru_like_matrices;
        pub mod random_ntru_like_matrices;
        pub mod random_simultaneous_diophantine_matrices;
        pub mod striped_random_integer_matrices;
        pub mod striped_random_integer_matrices_with_dimensions;
        pub mod striped_random_integer_square_matrices;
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
    pub mod special {
        pub mod hadamard;
        pub mod stirling_matrix;
    }
    pub mod standard_basis_index;
    pub mod standard_basis_matrix;
    pub mod swap_columns;
    pub mod swap_rows;
    pub mod transpose;
    pub mod window;
    pub mod without_row_and_column;
    pub mod zero;
}
pub mod integer_vector {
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
        pub mod div_exact;
        pub mod dot;
        pub mod dot_general;
        pub mod dot_reversed;
        pub mod dot_sign;
        pub mod element_lcm;
        pub mod element_product;
        pub mod element_sum;
        pub mod entrywise_abs;
        pub mod entrywise_div_round;
        pub mod entrywise_mul;
        pub mod entrywise_shl_round;
        pub mod entrywise_shr_round;
        pub mod generalized_cross;
        pub mod height;
        pub mod l1_norm;
        pub mod max_bits;
        pub mod max_limbs;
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
        pub mod partial_eq_natural_vector;
        pub mod partial_eq_unsigned_vector;
        pub mod shortlex_cmp;
    }
    pub mod conversion {
        pub mod clone;
        pub mod from_elements;
        pub mod from_iterator;
        pub mod from_natural_vector;
        pub mod from_unsigned_vector;
        pub mod into_iterator;
        pub mod natural_vector_from_integer_vector;
        #[cfg(feature = "serde")]
        pub mod serde;
        pub mod string {
            pub mod from_string;
            pub mod latex;
            pub mod to_string;
            pub mod typst;
        }
        pub mod to_elements;
        pub mod unsigned_vector_from_integer_vector;
    }
    pub mod dimension;
    pub mod exhaustive {
        pub mod exhaustive_integer_vectors;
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
    pub mod modular {
        pub mod balanced_mod;
        pub mod balanced_mod_power_of_2;
        pub mod mod_op;
        pub mod mod_power_of_2;
        pub mod multi_crt;
        pub mod multi_mod;
    }
    pub mod max_bits;
    pub mod pivot;
    pub mod push;
    pub mod select_coordinates;
    pub mod set_dimension;
    pub mod set_zero;
    pub mod random {
        pub mod random_integer_vectors;
        pub mod random_integer_vectors_from_iterator;
        pub mod random_integer_vectors_with_dimension;
        pub mod random_integer_vectors_with_dimension_from_iterator;
        pub mod random_ordered_unique_integer_vectors_with_dimension;
        pub mod random_ordered_unique_integer_vectors_with_dimension_from_iterator;
        pub mod striped_random_integer_vectors;
        pub mod striped_random_integer_vectors_with_dimension;
        pub mod striped_random_ordered_unique_integer_vectors_with_dimension;
    }
    pub mod sort;
    pub mod standard_basis_index;
    pub mod standard_basis_vector;
    pub mod sum_max_bits;
    pub mod zero;
}
pub mod mag {
    pub mod add_mul;
    pub mod ceiling;
    pub mod cmp;
    pub mod div;
    pub mod exhaustive {
        pub mod exhaustive_mag_mantissas;
        pub mod exhaustive_mags;
        pub mod exhaustive_positive_mags;
    }
    pub mod from_natural;
    pub mod from_string;
    pub mod from_u64;
    pub mod mul;
    pub mod random {
        pub mod random_mags;
        pub mod random_positive_mags;
        pub mod striped_random_mags;
        pub mod striped_random_positive_mags;
    }
    pub mod sqrt;
    pub mod to_string;
}
pub mod natural {
    pub mod arithmetic {
        pub mod abs_diff;
        pub mod abs_squared;
        pub mod add;
        pub mod add_mul;
        pub mod add_mul_shl;
        pub mod average;
        pub mod canonical_unit_i_pow;
        pub mod canonicalize_gaussian_unit;
        pub mod canonicalize_unit;
        // end
        pub mod checked_mul_sub_mul;
        pub mod checked_sub;
        pub mod checked_sub_mul;
        pub mod conjugate;
        pub mod div;
        pub mod div_euclidean;
        pub mod div_exact;
        pub mod div_mod;
        pub mod div_mod_euclidean;
        pub mod div_round;
        pub mod extended_gcd;
        pub mod extended_gcd_partial;
        #[cfg(feature = "float_helpers")]
        pub mod float {
            pub mod exp;
            pub mod get_str;
        }
        pub mod is_power_of_2;
        pub mod is_unit;
        pub mod mul;
        pub mod mul_add_mul;
        pub mod mul_shr_round;
        pub mod mul_sub_mul;
        pub mod neg;
        pub mod next_power_of_2;
        pub mod parity;
        pub mod pow;
        pub mod power_of_2;
        pub mod product_of_unsigneds;
        pub mod root;
        pub mod round_to_multiple;
        pub mod round_to_multiple_of_power_of_2;
        pub mod saturating_mul_sub_mul;
        pub mod saturating_sub;
        pub mod saturating_sub_mul;
        pub mod schonhage_strassen {
            pub mod add_signed_limb_mod_2expp1;
            pub mod adjust;
            pub mod adjust_sqrt2;
            pub mod butterfly_lsh_b;
            pub mod butterfly_rsh_b;
            pub mod combine_bits;
            pub mod convolution;
            pub mod div_2expmod_2expp1;
            pub mod fft_mfa_truncate_sqrt2;
            pub mod fft_mfa_truncate_sqrt2_inner;
            pub mod fft_negacyclic;
            pub mod fft_radix2;
            pub mod fft_truncate;
            pub mod fft_truncate_sqrt2;
            pub mod ifft_mfa_truncate_sqrt2;
            pub mod ifft_negacyclic;
            pub mod ifft_radix2;
            pub mod ifft_truncate;
            pub mod ifft_truncate_sqrt2;
            pub mod mul_2expmod_2expp1;
            pub mod mulmod_2expp1;
            pub mod mulmod_2expp1_basecase;
            pub mod negmod_2expp1;
            pub mod normmod_2expp1;
            pub mod split_bits;
            pub mod sum_diff;
        }
        pub mod shl;
        pub mod shl_round;
        pub mod shr;
        pub mod shr_round;
        pub mod shr_round_with_ordering;
        pub mod sign;
        pub mod sqrt;
        pub mod square;
        pub mod sub;
        pub mod sub_mul;
        pub mod widening_element_product;
    }
    pub mod basic {
        pub mod constants;
        pub mod default;
        pub mod named;
        pub mod size;
    }
    pub mod comparison {
        pub mod cmp;
        pub mod cmp_double;
        pub mod cmp_product;
        pub mod cmp_products;
        pub mod eq;
        pub mod eq_abs_primitive_float;
        pub mod eq_abs_primitive_int;
        pub mod hash;
        pub mod partial_cmp_abs_primitive_float;
        pub mod partial_cmp_abs_primitive_int;
        pub mod partial_cmp_primitive_float;
        pub mod partial_cmp_primitive_int;
        pub mod partial_eq_primitive_float;
        pub mod partial_eq_primitive_int;
    }
    pub mod conversion {
        pub mod clone;
        pub mod digits {
            pub mod factoradic_digits;
            pub mod from_digits;
            pub mod from_power_of_2_digits;
            pub mod power_of_2_digits;
            pub mod to_digits;
            pub mod to_power_of_2_digits;
        }
        pub mod from_bool;
        pub mod from_limbs;
        pub mod from_primitive_float;
        pub mod from_primitive_int;
        pub mod is_gaussian_integer;
        pub mod is_integer;
        pub mod is_real;
        pub mod mantissa_and_exponent {
            pub mod integer_mantissa_and_exponent;
            pub mod sci_mantissa_and_exponent;
        }
        pub mod primitive_float_from_natural;
        pub mod primitive_int_from_natural;
        #[cfg(feature = "serde")]
        pub mod serde;
        pub mod string {
            pub mod fmt_exp;
            pub mod format_natural;
            pub mod from_sci_string;
            pub mod from_string;
            pub mod latex;
            pub mod to_sci;
            pub mod to_string;
            pub mod typst;
        }
        pub mod to_limbs;
    }
    pub mod exhaustive {
        pub mod exhaustive_natural_inclusive_range;
        pub mod exhaustive_natural_range;
        pub mod exhaustive_natural_range_to_infinity;
        pub mod exhaustive_naturals;
        pub mod exhaustive_positive_naturals;
    }
    pub mod exponential {
        pub mod log_base;
        pub mod log_base_2;
        pub mod log_base_power_of_2;
    }
    pub mod factorization {
        pub mod divisor_sigma;
        pub mod divisors;
        pub mod ecpp {
            pub mod cbrt_mod;
            pub mod class_group_series;
            pub mod class_poly_root;
            pub mod class_poly_tower;
            pub mod complex_exp;
            pub mod complex_poly;
            pub mod context;
            pub mod cornacchia;
            pub mod curve_from_j;
            pub mod disc_cost;
            pub mod disc_table;
            pub mod disc_use_tower;
            pub mod eta;
            pub mod find_point;
            pub mod fixed;
            pub mod fixed_pi;
            pub mod fn2;
            pub mod fn2_cbrt;
            pub mod form_compose;
            pub mod form_pow;
            pub mod from_string;
            pub mod genus_poly;
            pub mod hecke_tree;
            pub mod hilbert_class_poly;
            pub mod j_invariant;
            pub mod kummer_descent;
            pub mod kummer_descent_fn2;
            pub mod kummer_values;
            pub mod mod_n;
            pub mod point;
            pub mod poly_root;
            pub mod pow_mod_polynomial;
            pub mod prove;
            pub mod random_point;
            pub mod realise;
            pub mod reduced_forms;
            pub mod remainder_tree;
            pub mod rng;
            pub mod root_cubic;
            pub mod root_mod_p;
            pub mod root_quadratic;
            pub mod root_quartic;
            pub mod root_radicals;
            pub mod scan;
            pub mod scan_fill_batch;
            pub mod scan_next_candidate;
            pub mod scan_sqrt_disc;
            pub mod scan_sqrt_prefetch;
            pub mod sqrt_mod_shared;
            pub mod to_string;
            pub mod tower_numerics;
            pub mod tune;
            pub mod verify;
            pub mod weber_to_j;
            pub mod weber_value;
        }
        pub mod factor;
        pub mod factor_ecm;
        pub mod factor_pollard_brent;
        pub mod factor_refine;
        pub mod factor_smooth;
        pub mod factor_trial;
        pub mod factor_trial_range;
        pub mod inverse_totient;
        pub mod is_lucas_probable_prime;
        pub mod is_power;
        pub mod is_prime;
        pub mod is_prime_aprcl;
        pub mod is_prime_n_pm_1;
        pub mod is_probable_prime;
        pub mod is_square;
        pub mod is_squarefree;
        pub mod is_strong_probable_prime;
        pub mod moebius_mu;
        pub mod next_prime;
        pub mod next_probable_prime;
        pub mod primes;
        pub mod qsieve_factor;
        pub mod radical;
        pub mod ramanujan_tau;
        pub mod squarefree_part;
        pub mod sum_of_squares_count;
        pub mod totient;
        pub mod trial_divide;
    }
    pub mod logic {
        pub mod and;
        pub mod assign_bit;
        pub mod assign_bits;
        pub mod bits;
        pub mod clear_bit;
        pub mod count_ones;
        pub mod flip_bit;
        pub mod from_bits;
        pub mod get_bit;
        pub mod get_bits;
        pub mod hamming_distance;
        pub mod index_of_next_false_bit;
        pub mod index_of_next_true_bit;
        pub mod limb_count;
        pub mod low_mask;
        pub mod not;
        pub mod or;
        pub mod set_bit;
        pub mod significant_bits;
        pub mod to_bits;
        pub mod trailing_zeros;
        pub mod xor;
    }
    pub mod modular {
        pub mod balanced_mod_power_of_2;
        pub mod crt;
        pub mod crt_comb;
        pub mod divisible_by;
        pub mod divisible_by_power_of_2;
        pub mod eq_mod;
        pub mod eq_mod_power_of_2;
        pub mod mod_abs_squared;
        pub mod mod_add;
        pub mod mod_add_mul;
        pub mod mod_add_mul_shl;
        pub mod mod_discrete_log;
        pub mod mod_div;
        pub mod mod_div_list;
        pub mod mod_euclidean;
        pub mod mod_inverse;
        pub mod mod_is_reduced;
        pub mod mod_mul;
        pub mod mod_neg;
        pub mod mod_op;
        pub mod mod_pow;
        pub mod mod_power_of_2;
        pub mod mod_power_of_2_abs_squared;
        pub mod mod_power_of_2_add;
        pub mod mod_power_of_2_add_mul;
        pub mod mod_power_of_2_add_mul_shl;
        pub mod mod_power_of_2_div;
        pub mod mod_power_of_2_inverse;
        pub mod mod_power_of_2_is_reduced;
        pub mod mod_power_of_2_mul;
        pub mod mod_power_of_2_neg;
        pub mod mod_power_of_2_pow;
        pub mod mod_power_of_2_product;
        pub mod mod_power_of_2_root_inverse;
        pub mod mod_power_of_2_shl;
        pub mod mod_power_of_2_shr;
        pub mod mod_power_of_2_sqrt;
        pub mod mod_power_of_2_square;
        pub mod mod_power_of_2_sub;
        pub mod mod_power_of_2_sub_mul;
        pub mod mod_power_of_2_sub_mul_shl;
        pub mod mod_power_of_2_sum;
        pub mod mod_product;
        pub mod mod_shl;
        pub mod mod_shr;
        pub mod mod_sqrt;
        pub mod mod_square;
        pub mod mod_sub;
        pub mod mod_sub_mul;
        pub mod mod_sub_mul_shl;
        pub mod mod_sum;
        pub mod multi_crt;
    }
    pub mod number_theory {
        pub mod bell_number;
        pub mod bernoulli_number_denominator;
        pub mod binomial_coefficient;
        pub mod coprime_with;
        pub mod factorial;
        pub mod falling_factorial;
        pub mod fibonacci;
        pub mod gcd;
        pub mod kronecker_symbol;
        pub mod landau_function;
        pub mod lcm;
        pub mod primorial;
        pub mod rising_factorial;
        pub mod stirling_number_of_the_second_kind;
        pub mod tangent_numbers;
        pub mod unsigned_stirling_number_of_the_first_kind;
    }
    pub mod random {
        pub mod get_random_natural_less_than;
        pub mod get_random_natural_with_bits;
        pub mod get_random_natural_with_up_to_bits;
        pub mod get_random_prime_with_bits;
        pub mod get_random_probable_prime_with_bits;
        pub mod get_striped_random_natural_from_inclusive_range;
        pub mod get_striped_random_natural_from_range;
        pub mod get_striped_random_natural_with_bits;
        pub mod get_striped_random_natural_with_up_to_bits;
        pub mod random_natural_inclusive_range;
        pub mod random_natural_range;
        pub mod random_natural_range_to_infinity;
        pub mod random_naturals;
        pub mod random_naturals_less_than;
        pub mod random_positive_naturals;
        pub mod random_primes;
        pub mod random_primes_with_bits;
        pub mod random_probable_primes;
        pub mod random_probable_primes_with_bits;
        pub mod striped_random_natural_inclusive_range;
        pub mod striped_random_natural_range;
        pub mod striped_random_natural_range_to_infinity;
        pub mod striped_random_naturals;
        pub mod striped_random_positive_naturals;
        pub mod uniform_random_natural_inclusive_range;
        pub mod uniform_random_natural_range;
    }
}
pub mod integer_polynomial {
    pub mod arithmetic {
        pub mod add;
        pub mod bit_pack;
        pub mod bit_unpack;
        pub mod canonical_primitive_part;
        pub mod canonicalize_unit;
        pub mod compose;
        pub mod compose_power_of_x;
        pub mod content;
        pub mod coprime_with;
        pub mod deflate_power_of_x;
        pub mod div;
        pub mod div_exact;
        pub mod div_exact_by_polynomial;
        pub mod div_power_of_x;
        pub mod div_rem;
        pub mod div_root;
        pub mod divisible_by;
        pub mod evaluate;
        pub mod evaluate_at_matrix;
        pub mod evaluate_many;
        pub mod exponent_gcd;
        pub mod floor_l2_norm;
        pub mod from_roots;
        pub mod gcd;
        pub mod height;
        pub mod is_unit;
        pub mod l2_norm_squared;
        pub mod lcm;
        pub mod mul;
        pub mod mul_high;
        pub mod mul_middle;
        pub mod mul_power_of_x;
        pub mod neg;
        pub mod pow;
        pub mod pseudo_div;
        pub mod pseudo_div_rem;
        pub mod pseudo_rem;
        pub mod rem;
        pub mod rem_precomputed;
        pub mod remove_power;
        pub mod resultant;
        pub mod scalar_add_mul;
        pub mod shl;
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
        pub mod nth_derivative;
    }
    pub mod comparison {
        pub mod cmp;
        pub mod eq_truncated;
        pub mod partial_eq_gaussian_integer;
        pub mod partial_eq_integer;
        pub mod partial_eq_natural;
        pub mod partial_eq_natural_polynomial;
        pub mod partial_eq_primitive_int;
        pub mod partial_eq_unsigned_polynomial;
        pub mod shortlex_cmp;
    }
    pub mod conversion {
        pub mod clone;
        pub mod from_coefficients_asc;
        pub mod from_integer;
        pub mod from_natural_polynomial;
        pub mod from_unsigned_polynomial;
        pub mod natural_polynomial_from_integer_polynomial;
        pub mod serde;
        pub mod string {
            pub mod from_string;
            pub mod latex;
            pub mod to_string;
            pub mod typst;
        }
        pub mod unsigned_polynomial_from_integer_polynomial;
    }
    pub mod exhaustive {
        pub mod exhaustive_integer_polynomials;
    }
    pub mod logic {
        pub mod significant_bits;
    }
    pub mod modular {
        pub mod balanced_mod;
        pub mod balanced_mod_power_of_2;
        pub mod mod_evaluate;
        pub mod mod_op;
        pub mod mod_power_of_2;
    }
    pub mod random {
        pub mod properties;
        pub mod random_integer_polynomials;
        pub mod random_integer_polynomials_degree_inclusive_range;
        pub mod random_integer_polynomials_degree_range;
        pub mod random_integer_polynomials_min_degree;
        pub mod random_integer_polynomials_with_degree;
        pub mod striped_random_integer_polynomials;
        pub mod striped_random_integer_polynomials_degree_inclusive_range;
        pub mod striped_random_integer_polynomials_degree_range;
        pub mod striped_random_integer_polynomials_min_degree;
        pub mod striped_random_integer_polynomials_with_degree;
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
        pub mod falling_factorial_polynomial;
        pub mod ramanujan_tau_series;
    }
}
pub mod natural_polynomial {
    pub mod arithmetic {
        pub mod add;
        pub mod bit_pack;
        pub mod bit_unpack;
        pub mod canonical_primitive_part;
        pub mod canonicalize_unit;
        pub mod compose;
        pub mod compose_power_of_x;
        pub mod content;
        pub mod deflate_power_of_x;
        pub mod div_power_of_x;
        pub mod evaluate;
        pub mod evaluate_many;
        pub mod exponent_gcd;
        pub mod floor_l2_norm;
        pub mod height;
        pub mod is_unit;
        pub mod l2_norm_squared;
        pub mod mul;
        pub mod mul_middle;
        pub mod mul_power_of_x;
        pub mod pow;
        pub mod shl;
        pub mod square;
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
        pub mod mod_derivative;
        pub mod mod_integral;
        pub mod mod_nth_derivative;
        pub mod mod_power_of_2_derivative;
        pub mod mod_power_of_2_integral;
        pub mod mod_power_of_2_nth_derivative;
        pub mod nth_derivative;
    }
    pub mod comparison {
        pub mod cmp;
        pub mod eq_truncated;
        pub mod partial_eq_gaussian_integer;
        pub mod partial_eq_integer;
        pub mod partial_eq_natural;
        pub mod partial_eq_unsigned;
        pub mod partial_eq_unsigned_polynomial;
    }
    pub mod conversion {
        pub mod clone;
        pub mod from_coefficients_asc;
        pub mod from_natural;
        pub mod from_unsigned_polynomial;
        pub mod serde;
        pub mod string {
            pub mod from_string;
            pub mod latex;
            pub mod to_string;
            pub mod typst;
        }
        pub mod unsigned_polynomial_from_natural_polynomial;
    }
    pub mod exhaustive {
        pub mod exhaustive_natural_polynomials;
    }
    pub mod logic {
        pub mod significant_bits;
    }
    pub mod mod_polynomial {
        pub mod mod_compose_mod_polynomial;
        pub mod mod_compose_mod_polynomial_many;
        pub mod mod_mul_mod_polynomial;
        pub mod mod_mul_mod_polynomial_precomputed;
        pub mod mod_pow_mod_polynomial;
        pub mod mod_pow_mod_polynomial_precomputed;
        pub mod mod_power_of_2_compose_mod_polynomial;
        pub mod mod_power_of_2_compose_mod_polynomial_many;
        pub mod mod_power_of_2_mul_mod_polynomial;
        pub mod mod_power_of_2_mul_mod_polynomial_precomputed;
        pub mod mod_power_of_2_pow_mod_polynomial;
        pub mod mod_power_of_2_pow_mod_polynomial_precomputed;
    }
    pub mod modular {
        pub mod balanced_mod;
        pub mod balanced_mod_power_of_2;
        pub mod mod_add;
        pub mod mod_compose;
        pub mod mod_coprime_with;
        pub mod mod_div_exact;
        pub mod mod_div_rem;
        pub mod mod_div_rem_precomputed;
        pub mod mod_div_root;
        pub mod mod_divisible_by;
        pub mod mod_evaluate;
        pub mod mod_evaluate_at_matrix;
        pub mod mod_evaluate_many;
        pub mod mod_evaluate_many_precomputed;
        pub mod mod_extended_gcd;
        pub mod mod_from_roots;
        pub mod mod_gcd;
        pub mod mod_is_reduced;
        pub mod mod_lcm;
        pub mod mod_make_monic;
        pub mod mod_mul;
        pub mod mod_neg;
        pub mod mod_op;
        pub mod mod_pow;
        pub mod mod_power_of_2;
        pub mod mod_power_of_2_add;
        pub mod mod_power_of_2_compose;
        pub mod mod_power_of_2_coprime_with;
        pub mod mod_power_of_2_div_exact;
        pub mod mod_power_of_2_div_rem;
        pub mod mod_power_of_2_div_rem_precomputed;
        pub mod mod_power_of_2_div_root;
        pub mod mod_power_of_2_divisible_by;
        pub mod mod_power_of_2_evaluate;
        pub mod mod_power_of_2_evaluate_at_matrix;
        pub mod mod_power_of_2_evaluate_many;
        pub mod mod_power_of_2_evaluate_many_precomputed;
        pub mod mod_power_of_2_extended_gcd;
        pub mod mod_power_of_2_from_roots;
        pub mod mod_power_of_2_gcd;
        pub mod mod_power_of_2_lcm;
        pub mod mod_power_of_2_mul;
        pub mod mod_power_of_2_neg;
        pub mod mod_power_of_2_pow;
        pub mod mod_power_of_2_product;
        pub mod mod_power_of_2_quotient;
        pub mod mod_power_of_2_quotient_precomputed;
        pub mod mod_power_of_2_rem;
        pub mod mod_power_of_2_rem_precomputed;
        pub mod mod_power_of_2_remove_power;
        pub mod mod_power_of_2_shl;
        pub mod mod_power_of_2_square;
        pub mod mod_power_of_2_sub;
        pub mod mod_power_of_2_sum;
        pub mod mod_power_of_2_taylor_shift;
        pub mod mod_product;
        pub mod mod_quotient;
        pub mod mod_quotient_precomputed;
        pub mod mod_rem;
        pub mod mod_rem_precomputed;
        pub mod mod_remove_power;
        pub mod mod_shl;
        pub mod mod_square;
        pub mod mod_sub;
        pub mod mod_sum;
        pub mod mod_taylor_shift;
    }
    pub mod random {
        pub mod properties;
        pub mod random_natural_polynomials;
        pub mod random_natural_polynomials_degree_inclusive_range;
        pub mod random_natural_polynomials_degree_range;
        pub mod random_natural_polynomials_min_degree;
        pub mod random_natural_polynomials_reduced_mod;
        pub mod random_natural_polynomials_reduced_mod_power_of_2;
        pub mod random_natural_polynomials_with_degree;
        pub mod striped_random_natural_polynomials;
        pub mod striped_random_natural_polynomials_degree_inclusive_range;
        pub mod striped_random_natural_polynomials_degree_range;
        pub mod striped_random_natural_polynomials_min_degree;
        pub mod striped_random_natural_polynomials_reduced_mod;
        pub mod striped_random_natural_polynomials_reduced_mod_power_of_2;
        pub mod striped_random_natural_polynomials_with_degree;
    }
    pub mod series {
        pub mod add_truncated;
        pub mod compose_truncated;
        pub mod mod_add_truncated;
        pub mod mod_compose_truncated;
        pub mod mod_compositional_inverse_truncated;
        pub mod mod_div_truncated;
        pub mod mod_inverse_truncated;
        pub mod mod_mul_truncated;
        pub mod mod_pow_truncated;
        pub mod mod_power_of_2_add_truncated;
        pub mod mod_power_of_2_compose_truncated;
        pub mod mod_power_of_2_compositional_inverse_truncated;
        pub mod mod_power_of_2_div_truncated;
        pub mod mod_power_of_2_inverse_truncated;
        pub mod mod_power_of_2_mul_truncated;
        pub mod mod_power_of_2_pow_truncated;
        pub mod mod_power_of_2_square_truncated;
        pub mod mod_power_of_2_sub_truncated;
        pub mod mod_square_truncated;
        pub mod mod_sub_truncated;
        pub mod mul_truncated;
        pub mod pow_truncated;
        pub mod square_truncated;
    }
    pub mod special {
        pub mod rising_factorial_polynomial;
        pub mod sum_of_squares_count_series;
        pub mod touchard_polynomial;
    }
}
pub mod natural_matrix {
    pub mod access;
    pub mod arithmetic {
        pub mod add;
        pub mod add_mul;
        pub mod canonical_primitive_part;
        pub mod content;
        pub mod content_chained;
        pub mod div_exact;
        pub mod entrywise_shl_round;
        pub mod entrywise_shr_round;
        pub mod kronecker_product;
        pub mod mul;
        pub mod mul_vector;
        pub mod pow;
        pub mod scalar_mul;
        pub mod shl;
        pub mod shr;
        pub mod square;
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
        pub mod from_row_slices;
        pub mod from_rows;
        pub mod from_unsigned_matrix;
        #[cfg(feature = "serde")]
        pub mod serde;
        pub mod string {
            pub mod from_string;
            pub mod latex;
            pub mod to_string;
            pub mod typst;
        }
        pub mod to_elements;
        pub mod unsigned_matrix_from_natural_matrix;
    }
    pub mod dimensions;
    pub mod equal_columns;
    pub mod equal_rows;
    pub mod exhaustive {
        pub mod exhaustive_natural_matrices;
    }
    pub mod linear_algebra {
        pub mod adjugate;
        pub mod characteristic_polynomial;
        pub mod cofactor;
        pub mod determinant;
        pub mod determinant_sign;
        pub mod elementary_divisors;
        pub mod gram;
        pub mod minimal_polynomial;
        pub mod minor;
        pub mod mod_adjugate;
        pub mod mod_characteristic_polynomial;
        pub mod mod_cofactor;
        pub mod mod_determinant;
        pub mod mod_gram_schmidt;
        pub mod mod_howell_form;
        pub mod mod_inverse;
        pub mod mod_left_nullspace_compact;
        pub mod mod_lu_decomposition;
        pub mod mod_minimal_polynomial;
        pub mod mod_minor;
        pub mod mod_nullspace;
        pub mod mod_nullspace_compact;
        pub mod mod_permanent;
        pub mod mod_ple_decomposition;
        pub mod mod_power_of_2_adjugate;
        pub mod mod_power_of_2_characteristic_polynomial;
        pub mod mod_power_of_2_cofactor;
        pub mod mod_power_of_2_determinant;
        pub mod mod_power_of_2_gram_schmidt;
        pub mod mod_power_of_2_howell_form;
        pub mod mod_power_of_2_inverse;
        pub mod mod_power_of_2_minor;
        pub mod mod_power_of_2_permanent;
        pub mod mod_power_of_2_similarity_transform;
        pub mod mod_power_of_2_smith_normal_form;
        pub mod mod_power_of_2_solve;
        pub mod mod_power_of_2_strong_echelon_form;
        pub mod mod_power_of_2_trace;
        pub mod mod_rank;
        pub mod mod_reduced_row_echelon_form;
        pub mod mod_similarity_transform;
        pub mod mod_smith_normal_form;
        pub mod mod_solve;
        pub mod mod_solve_lower_triangular;
        pub mod mod_solve_lower_triangular_right;
        pub mod mod_solve_upper_triangular;
        pub mod mod_solve_upper_triangular_right;
        pub mod mod_strong_echelon_form;
        pub mod mod_trace;
        pub mod permanent;
        pub mod rank;
        pub mod smith_normal_form;
        pub mod trace;
    }
    pub mod modular {
        pub mod balanced_mod;
        pub mod balanced_mod_power_of_2;
        pub mod crt;
        pub mod mod_add;
        pub mod mod_add_mul;
        pub mod mod_add_mul_matrix;
        pub mod mod_is_reduced;
        pub mod mod_kronecker_product;
        pub mod mod_mul;
        pub mod mod_mul_matrix;
        pub mod mod_mul_vector;
        pub mod mod_neg;
        pub mod mod_op;
        pub mod mod_pow;
        pub mod mod_power_of_2;
        pub mod mod_power_of_2_add;
        pub mod mod_power_of_2_add_mul;
        pub mod mod_power_of_2_add_mul_matrix;
        pub mod mod_power_of_2_is_reduced;
        pub mod mod_power_of_2_kronecker_product;
        pub mod mod_power_of_2_mul;
        pub mod mod_power_of_2_mul_matrix;
        pub mod mod_power_of_2_mul_vector;
        pub mod mod_power_of_2_neg;
        pub mod mod_power_of_2_pow;
        pub mod mod_power_of_2_shl;
        pub mod mod_power_of_2_square;
        pub mod mod_power_of_2_sub;
        pub mod mod_power_of_2_sub_mul;
        pub mod mod_power_of_2_sub_mul_matrix;
        pub mod mod_shl;
        pub mod mod_square;
        pub mod mod_sub;
        pub mod mod_sub_mul;
        pub mod mod_sub_mul_matrix;
        pub mod multi_crt;
        pub mod multi_mod;
        pub mod vector_mod_mul;
        pub mod vector_mod_power_of_2_mul;
    }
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
        pub mod properties;
        pub mod random_natural_lower_triangular_matrices_mod;
        pub mod random_natural_matrices;
        pub mod random_natural_matrices_from_elementary_operations_mod;
        pub mod random_natural_matrices_from_iterator;
        pub mod random_natural_matrices_with_dimensions;
        pub mod random_natural_matrices_with_dimensions_from_iterator;
        pub mod random_natural_matrices_with_permuted_diagonal;
        pub mod random_natural_matrices_with_rank_mod;
        pub mod random_natural_square_matrices;
        pub mod random_natural_square_matrices_from_iterator;
        pub mod random_natural_upper_triangular_matrices_mod;
        pub mod striped_random_natural_matrices;
        pub mod striped_random_natural_matrices_with_dimensions;
        pub mod striped_random_natural_square_matrices;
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
    pub mod special {
        pub mod stirling_matrix;
    }
    pub mod standard_basis_index;
    pub mod standard_basis_matrix;
    pub mod swap_columns;
    pub mod swap_rows;
    pub mod transpose;
    pub mod window;
    pub mod without_row_and_column;
    pub mod zero;
}
pub mod natural_vector {
    pub mod access;
    pub mod arithmetic {
        pub mod abs_squared;
        pub mod add;
        pub mod add_dot;
        pub mod add_dot_reversed;
        pub mod add_mul;
        pub mod add_mul_shl;
        pub mod canonical_primitive_part;
        pub mod checked_abs;
        pub mod content;
        pub mod content_chained;
        pub mod div_exact;
        pub mod dot;
        pub mod dot_reversed;
        pub mod dot_sign;
        pub mod element_lcm;
        pub mod element_product;
        pub mod element_sum;
        pub mod entrywise_div_round;
        pub mod entrywise_mul;
        pub mod entrywise_shl_round;
        pub mod entrywise_shr_round;
        pub mod height;
        pub mod l1_norm;
        pub mod scalar_div;
        pub mod scalar_mul;
        pub mod shl;
        pub mod shr;
        pub mod sub_dot;
        pub mod sub_dot_reversed;
        pub mod sum;
    }
    pub mod basic {
        pub mod named;
        pub mod size;
    }
    pub mod comparison {
        pub mod entrywise_max;
        pub mod entrywise_min;
        pub mod partial_eq_unsigned_vector;
        pub mod shortlex_cmp;
    }
    pub mod conversion {
        pub mod clone;
        pub mod from_elements;
        pub mod from_iterator;
        pub mod from_unsigned_vector;
        #[cfg(feature = "serde")]
        pub mod into_iterator;
        pub mod serde;
        pub mod string {
            pub mod from_string;
            pub mod latex;
            pub mod to_string;
            pub mod typst;
        }
        pub mod to_elements;
        pub mod unsigned_vector_from_natural_vector;
    }
    pub mod dimension;
    pub mod exhaustive {
        pub mod exhaustive_natural_vectors;
    }
    pub mod extend;
    pub mod height_index;
    pub mod is_zero;
    pub mod linear_algebra {
        pub mod are_affinely_independent;
        pub mod are_linearly_independent;
        pub mod mod_are_affinely_independent;
        pub mod mod_are_linearly_independent;
        pub mod mod_power_of_2_are_affinely_independent;
        pub mod mod_power_of_2_are_linearly_independent;
    }
    pub mod logic {
        pub mod significant_bits;
    }
    pub mod modular {
        pub mod balanced_mod;
        pub mod balanced_mod_power_of_2;
        pub mod mod_abs_squared;
        pub mod mod_add;
        pub mod mod_add_dot;
        pub mod mod_add_dot_reversed;
        pub mod mod_add_mul;
        pub mod mod_add_mul_shl;
        pub mod mod_cross;
        pub mod mod_div;
        pub mod mod_dot;
        pub mod mod_dot_reversed;
        pub mod mod_element_product;
        pub mod mod_element_sum;
        pub mod mod_entrywise_inverse;
        pub mod mod_entrywise_mul;
        pub mod mod_generalized_cross;
        pub mod mod_is_reduced;
        pub mod mod_mul;
        pub mod mod_neg;
        pub mod mod_op;
        pub mod mod_power_of_2;
        pub mod mod_power_of_2_abs_squared;
        pub mod mod_power_of_2_add;
        pub mod mod_power_of_2_add_dot;
        pub mod mod_power_of_2_add_dot_reversed;
        pub mod mod_power_of_2_add_mul;
        pub mod mod_power_of_2_add_mul_shl;
        pub mod mod_power_of_2_cross;
        pub mod mod_power_of_2_div;
        pub mod mod_power_of_2_dot;
        pub mod mod_power_of_2_dot_reversed;
        pub mod mod_power_of_2_element_product;
        pub mod mod_power_of_2_element_sum;
        pub mod mod_power_of_2_entrywise_inverse;
        pub mod mod_power_of_2_entrywise_mul;
        pub mod mod_power_of_2_generalized_cross;
        pub mod mod_power_of_2_is_reduced;
        pub mod mod_power_of_2_mul;
        pub mod mod_power_of_2_neg;
        pub mod mod_power_of_2_shl;
        pub mod mod_power_of_2_sub;
        pub mod mod_power_of_2_sub_dot;
        pub mod mod_power_of_2_sub_dot_reversed;
        pub mod mod_power_of_2_sub_mul;
        pub mod mod_power_of_2_sub_mul_shl;
        pub mod mod_power_of_2_sum;
        pub mod mod_shl;
        pub mod mod_sub;
        pub mod mod_sub_dot;
        pub mod mod_sub_dot_reversed;
        pub mod mod_sub_mul;
        pub mod mod_sub_mul_shl;
        pub mod mod_sum;
        pub mod multi_crt;
        pub mod multi_mod;
    }
    pub mod max_bits;
    pub mod pivot;
    pub mod push;
    pub mod select_coordinates;
    pub mod set_dimension;
    pub mod set_zero;
    pub mod random {
        pub mod random_natural_vectors;
        pub mod random_natural_vectors_from_iterator;
        pub mod random_natural_vectors_with_dimension;
        pub mod random_natural_vectors_with_dimension_from_iterator;
        pub mod random_ordered_unique_natural_vectors_with_dimension;
        pub mod random_ordered_unique_natural_vectors_with_dimension_from_iterator;
        pub mod striped_random_natural_vectors;
        pub mod striped_random_natural_vectors_with_dimension;
        pub mod striped_random_ordered_unique_natural_vectors_with_dimension;
    }
    pub mod sort;
    pub mod standard_basis_index;
    pub mod standard_basis_vector;
    pub mod sum_max_bits;
    pub mod zero;
}
