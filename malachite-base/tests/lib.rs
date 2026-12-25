// Copyright © 2026 Mikhail Hogrefe
//
// This file is part of Malachite.
//
// Malachite is free software: you can redistribute it and/or modify it under the terms of the GNU
// Lesser General Public License (LGPL) as published by the Free Software Foundation; either version
// 3 of the License, or (at your option) any later version. See <https://www.gnu.org/licenses/>.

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
#![allow(
    clippy::assertions_on_constants, // Compile-time asserts still useful
    clippy::bool_assert_comparison, // Often clearer than using !
    clippy::cognitive_complexity,
    clippy::excessive_precision,
    clippy::float_cmp,
    clippy::too_many_arguments,
    clippy::upper_case_acronyms,
    unstable_name_collisions
)]

extern crate core;
extern crate itertools;
#[macro_use]
extern crate malachite_base;
#[macro_use]
extern crate maplit;
extern crate rand;
extern crate rand_chacha;
use malachite_base::iterators::bit_distributor::BitDistributorOutputType;

const SAMPLE_OUTPUT_TYPES_2: [[BitDistributorOutputType; 2]; 4] = [
    [BitDistributorOutputType::normal(1); 2],
    [BitDistributorOutputType::normal(2); 2],
    [BitDistributorOutputType::normal(1), BitDistributorOutputType::normal(2)],
    [BitDistributorOutputType::normal(1), BitDistributorOutputType::tiny()],
];

const SAMPLE_OUTPUT_TYPES_3: [[BitDistributorOutputType; 3]; 9] = [
    [BitDistributorOutputType::normal(1); 3],
    [BitDistributorOutputType::normal(2); 3],
    [
        BitDistributorOutputType::normal(1),
        BitDistributorOutputType::normal(2),
        BitDistributorOutputType::normal(3),
    ],
    [
        BitDistributorOutputType::tiny(),
        BitDistributorOutputType::normal(1),
        BitDistributorOutputType::normal(1),
    ],
    [
        BitDistributorOutputType::normal(1),
        BitDistributorOutputType::tiny(),
        BitDistributorOutputType::normal(1),
    ],
    [
        BitDistributorOutputType::normal(1),
        BitDistributorOutputType::normal(1),
        BitDistributorOutputType::tiny(),
    ],
    [
        BitDistributorOutputType::normal(1),
        BitDistributorOutputType::tiny(),
        BitDistributorOutputType::tiny(),
    ],
    [
        BitDistributorOutputType::tiny(),
        BitDistributorOutputType::normal(1),
        BitDistributorOutputType::tiny(),
    ],
    [
        BitDistributorOutputType::tiny(),
        BitDistributorOutputType::tiny(),
        BitDistributorOutputType::normal(1),
    ],
];

// `maplit`'s `hashset!` and `hashmap!` always build `std` collections, but with the `std` feature
// off the hash collections are `hashbrown`'s. These shadow them and build whichever `HashSet` or
// `HashMap` is in scope at the call site, so a test compiles in either configuration. The
// `btreeset!` and `btreemap!` macros need no such treatment, since `alloc` provides the B-tree
// collections whatever the features are.
macro_rules! hashset {
    () => { HashSet::default() };
    ($($x:expr),+ $(,)?) => { HashSet::from_iter([$($x),+]) };
}

macro_rules! hashmap {
    () => { HashMap::default() };
    ($($k:expr => $v:expr),+ $(,)?) => { HashMap::from_iter([$(($k, $v)),+]) };
}

pub mod bools {
    pub mod constants;
    pub mod exhaustive;
    pub mod latex;
    pub mod not_assign;
    pub mod random {
        pub mod get_weighted_random_bool;
        pub mod random_bools;
        pub mod weighted_random_bools;
    }
    pub mod typst;
}
pub mod comparison {
    pub mod macros;
}
pub mod chars {
    pub mod char_type;
    pub mod constants;
    pub mod latex;
    pub mod crement {
        pub mod char_to_contiguous_range;
        pub mod contiguous_range_to_char;
        #[allow(clippy::module_inception)]
        pub mod crement;
    }
    pub mod exhaustive {
        pub mod ascii_chars_increasing;
        pub mod chars_increasing;
        pub mod exhaustive_ascii_chars;
        pub mod exhaustive_chars;
    }
    pub mod is_graphic;
    pub mod random {
        pub mod graphic_weighted_random_ascii_chars;
        pub mod graphic_weighted_random_char_inclusive_range;
        pub mod graphic_weighted_random_char_range;
        pub mod graphic_weighted_random_chars;
        pub mod random_ascii_chars;
        pub mod random_char_inclusive_range;
        pub mod random_char_range;
        pub mod random_chars;
    }
    pub mod scripts;
    pub mod typst;
}
pub mod extra_variadic;
pub mod iterators {
    pub mod bit_distributor {
        pub mod bit_map_as_slice;
        pub mod get_output;
        pub mod increment_counter;
        pub mod new;
        pub mod set_max_bits;
    }
    pub mod comparison {
        pub mod delta_directions;
        pub mod is_strictly_ascending;
        pub mod is_strictly_descending;
        pub mod is_strictly_zigzagging;
        pub mod is_weakly_ascending;
        pub mod is_weakly_descending;
        pub mod is_weakly_zigzagging;
    }
    pub mod balanced_fold;
    pub mod count_is_at_least;
    pub mod count_is_at_most;
    pub mod first_and_last;
    pub mod is_constant;
    pub mod is_unique;
    pub mod iter_windows;
    pub mod iterator_cache;
    pub mod matching_intervals_in_iterator;
    pub mod nonzero_values;
    pub mod prefix_to_string;
    pub mod thue_morse_sequence;
    pub mod with_special_value;
    pub mod with_special_values;
}
pub mod maps {
    pub mod exhaustive {
        pub mod exhaustive_b_tree_maps;
        pub mod exhaustive_b_tree_maps_fixed_size;
        pub mod exhaustive_b_tree_maps_fixed_unique_value_count;
        pub mod exhaustive_b_tree_maps_min_size;
        pub mod exhaustive_b_tree_maps_size_and_unique_value_count_inclusive_range;
        pub mod exhaustive_b_tree_maps_size_inclusive_range;
        pub mod exhaustive_b_tree_maps_size_range;
        pub mod exhaustive_b_tree_maps_unique_value_count_inclusive_range;
        pub mod exhaustive_b_tree_maps_unique_value_count_range;
        pub mod exhaustive_hash_maps;
        pub mod exhaustive_hash_maps_fixed_size;
        pub mod exhaustive_hash_maps_fixed_unique_value_count;
        pub mod exhaustive_hash_maps_min_size;
        pub mod exhaustive_hash_maps_size_and_unique_value_count_inclusive_range;
        pub mod exhaustive_hash_maps_size_inclusive_range;
        pub mod exhaustive_hash_maps_size_range;
        pub mod exhaustive_hash_maps_unique_value_count_inclusive_range;
        pub mod exhaustive_hash_maps_unique_value_count_range;
    }
    pub mod latex;
    pub mod random {
        pub mod random_b_tree_maps;
        pub mod random_b_tree_maps_fixed_size;
        pub mod random_b_tree_maps_fixed_unique_value_count;
        pub mod random_b_tree_maps_from_size_iterator;
        pub mod random_b_tree_maps_min_size;
        pub mod random_b_tree_maps_size_and_unique_value_count_inclusive_range;
        pub mod random_b_tree_maps_size_inclusive_range;
        pub mod random_b_tree_maps_size_range;
        pub mod random_b_tree_maps_unique_value_count_inclusive_range;
        pub mod random_b_tree_maps_unique_value_count_range;
        pub mod random_hash_maps;
        pub mod random_hash_maps_fixed_size;
        pub mod random_hash_maps_fixed_unique_value_count;
        pub mod random_hash_maps_from_size_iterator;
        pub mod random_hash_maps_min_size;
        pub mod random_hash_maps_size_and_unique_value_count_inclusive_range;
        pub mod random_hash_maps_size_inclusive_range;
        pub mod random_hash_maps_size_range;
        pub mod random_hash_maps_unique_value_count_inclusive_range;
        pub mod random_hash_maps_unique_value_count_range;
    }
    pub mod typst;
}
pub mod named;
pub mod nevers {
    pub mod latex;
    #[allow(clippy::module_inception)]
    pub mod nevers;
    pub mod typst;
}
pub mod num {
    pub mod arithmetic {
        pub mod abs;
        pub mod abs_diff;
        pub mod abs_squared;
        pub mod add_mul;
        pub mod arithmetic_checked_shl;
        pub mod arithmetic_checked_shr;
        pub mod average;
        pub mod canonical_unit_i_pow;
        pub mod canonicalize_gaussian_unit;
        pub mod canonicalize_unit;
        pub mod ceiling;
        pub mod checked_abs;
        pub mod checked_add_mul;
        pub mod checked_neg;
        pub mod checked_pow;
        pub mod checked_square;
        pub mod checked_sub_mul;
        pub mod conjugate;
        pub mod div_euclidean;
        pub mod div_exact;
        pub mod div_mod;
        pub mod div_mod_euclidean;
        pub mod div_round;
        pub mod floor;
        pub mod is_power_of_2;
        pub mod is_unit;
        pub mod mul_add_mul;
        pub mod mul_shr_round;
        pub mod mul_sub_mul;
        pub mod neg;
        pub mod next_power_of_2;
        pub mod overflowing_abs;
        pub mod overflowing_add;
        pub mod overflowing_add_mul;
        pub mod overflowing_div;
        pub mod overflowing_mul;
        pub mod overflowing_neg;
        pub mod overflowing_pow;
        pub mod overflowing_square;
        pub mod overflowing_sub;
        pub mod overflowing_sub_mul;
        pub mod parity;
        pub mod pow;
        pub mod power_of_2;
        pub mod reciprocal;
        pub mod root;
        pub mod rotate;
        pub mod round_to_multiple;
        pub mod round_to_multiple_of_power_of_2;
        pub mod saturating_abs;
        pub mod saturating_add;
        pub mod saturating_add_mul;
        pub mod saturating_mul;
        pub mod saturating_neg;
        pub mod saturating_pow;
        pub mod saturating_square;
        pub mod saturating_sub;
        pub mod saturating_sub_mul;
        pub mod shl_round;
        pub mod shr_round;
        pub mod sign;
        pub mod sqrt;
        pub mod square;
        pub mod sub_mul;
        pub mod wrapping_abs;
        pub mod wrapping_add;
        pub mod wrapping_add_mul;
        pub mod wrapping_div;
        pub mod wrapping_mul;
        pub mod wrapping_neg;
        pub mod wrapping_pow;
        pub mod wrapping_square;
        pub mod wrapping_sub;
        pub mod wrapping_sub_mul;
        pub mod x_mul_y_to_zz;
        pub mod xx_add_yy_to_zz;
        pub mod xx_div_mod_y_to_qr;
        pub mod xx_sub_yy_to_zz;
        pub mod xxx_add_yyy_to_zzz;
        pub mod xxx_sub_yyy_to_zzz;
        pub mod xxxx_add_yyyy_to_zzzz;
    }
    pub mod basic {
        pub mod constants;
    }
    pub mod comparison {
        pub mod cmp_abs;
        pub mod cmp_double;
        pub mod eq_abs;
    }
    pub mod conversion {
        pub mod digits {
            pub mod factoradic_digits;
            pub mod general_digits {
                pub mod from_digits;
                pub mod to_digits;
            }
            pub mod power_of_2_digits {
                pub mod from_power_of_2_digits;
                pub mod power_of_2_digit_iterable;
                pub mod to_power_of_2_digits;
            }
        }
        pub mod froms {
            pub mod convertible_from;
            pub mod from;
            pub mod overflowing_from;
            pub mod rounding_from;
            pub mod saturating_from;
            pub mod try_from_and_exact_from;
            pub mod wrapping_from;
        }
        pub mod half {
            pub mod join_halves;
            pub mod lower_half;
            pub mod split_in_half;
            pub mod upper_half;
        }
        pub mod is_gaussian_integer;
        pub mod is_integer;
        pub mod is_real;
        pub mod mantissa_and_exponent {
            pub mod integer_mantissa_and_exponent;
            pub mod raw_mantissa_and_exponent;
            pub mod sci_mantissa_and_exponent;
        }
        pub mod slice {
            pub mod from_other_type_slice;
            pub mod vec_from_other_type;
            pub mod vec_from_other_type_slice;
        }
        pub mod string {
            pub mod fmt_exp;
            pub mod from_sci_string;
            pub mod from_string;
            pub mod latex;
            pub mod options {
                pub mod from_sci_string_options;
                pub mod to_sci_options;
            }
            pub mod to_sci;
            pub mod to_string;
            pub mod typst;
        }
    }
    pub mod exhaustive {
        pub mod exhaustive_finite_primitive_floats;
        pub mod exhaustive_natural_signeds;
        pub mod exhaustive_negative_finite_primitive_floats;
        pub mod exhaustive_negative_primitive_floats;
        pub mod exhaustive_negative_signeds;
        pub mod exhaustive_nonzero_finite_primitive_floats;
        pub mod exhaustive_nonzero_finite_primitive_floats_in_range;
        pub mod exhaustive_nonzero_primitive_floats;
        pub mod exhaustive_nonzero_signeds;
        pub mod exhaustive_positive_finite_primitive_floats;
        pub mod exhaustive_positive_finite_primitive_floats_in_range;
        pub mod exhaustive_positive_primitive_floats;
        pub mod exhaustive_positive_primitive_ints;
        pub mod exhaustive_primitive_float_inclusive_range;
        pub mod exhaustive_primitive_float_range;
        pub mod exhaustive_primitive_floats;
        pub mod exhaustive_primitive_floats_with_sci_exponent;
        pub mod exhaustive_primitive_floats_with_sci_exponent_and_precision;
        pub mod exhaustive_primitive_floats_with_sci_exponent_and_precision_in_range;
        pub mod exhaustive_primitive_floats_with_sci_exponent_in_range;
        pub mod exhaustive_signed_inclusive_range;
        pub mod exhaustive_signed_range;
        pub mod exhaustive_signeds;
        pub mod exhaustive_unsigneds;
        pub mod finite_primitive_floats_increasing;
        pub mod negative_finite_primitive_floats_increasing;
        pub mod negative_primitive_floats_increasing;
        pub mod nonzero_finite_primitive_floats_increasing;
        pub mod nonzero_primitive_floats_increasing;
        pub mod positive_finite_primitive_floats_increasing;
        pub mod positive_primitive_floats_increasing;
        pub mod primitive_float_increasing_inclusive_range;
        pub mod primitive_float_increasing_range;
        pub mod primitive_floats_increasing;
        pub mod primitive_int_increasing_inclusive_range;
        pub mod primitive_int_increasing_range;
    }
    pub mod exponential {
        pub mod log_base;
        pub mod log_base_2;
        pub mod log_base_power_of_2;
    }
    pub mod factorization {
        pub mod checked_next_prime;
        pub mod checked_next_probable_prime;
        pub mod divisor_sigma;
        pub mod divisors;
        pub mod factor;
        pub mod factor_ecm;
        pub mod factor_pollard_brent;
        pub mod factor_pollard_brent_single;
        pub mod factor_squfof;
        pub mod is_lucas_probable_prime;
        pub mod is_power;
        pub mod is_prime;
        pub mod is_prime_aprcl;
        pub mod is_prime_n_pm_1;
        pub mod is_probable_prime;
        pub mod is_square;
        pub mod is_squarefree;
        pub mod is_strong_probable_prime;
        pub mod latex;
        pub mod moebius_mu;
        pub mod next_prime;
        pub mod next_probable_prime;
        pub mod prime_indicator_sequence;
        pub mod prime_indicator_sequence_less_than;
        pub mod prime_sieve;
        pub mod primes;
        pub mod primitive_root_prime;
        pub mod qsieve_factor;
        pub mod radical;
        pub mod ramanujan_tau;
        pub mod remove_power;
        pub mod squarefree_part;
        pub mod sum_of_squares_count;
        pub mod totient;
        pub mod typst;
    }
    pub mod float {
        pub mod basic {
            pub mod abs_negative_zero;
            pub mod from_ordered_representation;
            pub mod is_negative_zero;
            pub mod max_precision_for_sci_exponent;
            pub mod next_higher;
            pub mod next_lower;
            pub mod precision;
            pub mod to_ordered_representation;
        }
        pub mod nice_float {
            pub mod cmp;
            pub mod cmp_abs;
            pub mod eq;
            pub mod eq_abs;
            pub mod from_str;
            pub mod hash;
            pub mod latex;
            pub mod to_string;
            pub mod typst;
        }
    }
    pub mod iterators {
        pub mod bit_distributor_sequence;
        pub mod iterator_to_bit_chunks;
        pub mod ruler_sequence;
    }
    pub mod linear_algebra {
        pub mod lll_params;
        pub mod random_lll_params;
    }
    pub mod logic {
        pub mod bit_access {
            pub mod assign_bit;
            pub mod clear_bit;
            pub mod flip_bit;
            pub mod get_bit;
            pub mod set_bit;
        }
        pub mod bit_block_access {
            pub mod assign_bits;
            pub mod get_bits;
        }
        pub mod bit_convertible {
            pub mod from_bits;
            pub mod to_bits;
        }
        pub mod bit_iterable;
        pub mod bit_scan {
            pub mod index_of_next_false_bit;
            pub mod index_of_next_true_bit;
        }
        pub mod get_highest_bit;
        pub mod hamming_distance;
        pub mod low_mask;
        pub mod not_assign;
        pub mod significant_bits;
    }
    pub mod modular {
        pub mod balanced_mod;
        pub mod balanced_mod_power_of_2;
        pub mod crt;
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
    }
    pub mod number_theory {
        pub mod bell_number;
        pub mod binomial_coefficient;
        pub mod coprime_with;
        pub mod extended_gcd;
        pub mod factorial;
        pub mod falling_factorial;
        pub mod fibonacci;
        pub mod gcd;
        pub mod kronecker_symbol;
        pub mod lcm;
        pub mod primorial;
        pub mod rising_factorial;
        pub mod stirling_number_of_the_first_kind;
        pub mod stirling_number_of_the_second_kind;
        pub mod unsigned_stirling_number_of_the_first_kind;
    }
    pub mod random {
        pub mod geometric {
            pub mod geometric_random_natural_signeds;
            pub mod geometric_random_negative_signeds;
            pub mod geometric_random_nonzero_signeds;
            pub mod geometric_random_positive_signeds;
            pub mod geometric_random_positive_unsigneds;
            pub mod geometric_random_signed_inclusive_range;
            pub mod geometric_random_signed_range;
            pub mod geometric_random_signeds;
            pub mod geometric_random_unsigned_inclusive_range;
            pub mod geometric_random_unsigned_range;
            pub mod geometric_random_unsigneds;
            pub mod get_geometric_random_signed_from_inclusive_range;
            pub mod mean;
        }
        pub mod random_finite_primitive_floats;
        pub mod random_highest_bit_set_unsigneds;
        pub mod random_natural_signeds;
        pub mod random_negative_finite_primitive_floats;
        pub mod random_negative_primitive_floats;
        pub mod random_negative_signeds;
        pub mod random_nonzero_finite_primitive_floats;
        pub mod random_nonzero_primitive_floats;
        pub mod random_nonzero_signeds;
        pub mod random_positive_finite_primitive_floats;
        pub mod random_positive_primitive_floats;
        pub mod random_positive_signeds;
        pub mod random_positive_unsigneds;
        pub mod random_primitive_float_inclusive_range;
        pub mod random_primitive_float_range;
        pub mod random_primitive_floats;
        pub mod random_primitive_ints;
        pub mod random_signed_bit_chunks;
        pub mod random_signed_inclusive_range;
        pub mod random_signed_range;
        pub mod random_unsigned_bit_chunks;
        pub mod random_unsigned_inclusive_range;
        pub mod random_unsigned_primes;
        pub mod random_unsigned_primes_with_bits;
        pub mod random_unsigned_probable_primes;
        pub mod random_unsigned_probable_primes_with_bits;
        pub mod random_unsigned_range;
        pub mod random_unsigneds_less_than;
        pub mod special_random_finite_primitive_floats;
        pub mod special_random_negative_finite_primitive_floats;
        pub mod special_random_negative_primitive_floats;
        pub mod special_random_nonzero_finite_primitive_floats;
        pub mod special_random_nonzero_primitive_floats;
        pub mod special_random_positive_finite_primitive_floats;
        pub mod special_random_positive_primitive_floats;
        pub mod special_random_primitive_float_inclusive_range;
        pub mod special_random_primitive_float_range;
        pub mod special_random_primitive_floats;
        pub mod striped {
            pub mod get_striped_bool_vec;
            pub mod get_striped_unsigned_vec;
            pub mod striped_bit_source;
            pub mod striped_random_bool_vecs;
            pub mod striped_random_bool_vecs_from_length_iterator;
            pub mod striped_random_bool_vecs_length_inclusive_range;
            pub mod striped_random_bool_vecs_length_range;
            pub mod striped_random_bool_vecs_min_length;
            pub mod striped_random_fixed_length_bool_vecs;
            pub mod striped_random_fixed_length_unsigned_vecs;
            pub mod striped_random_natural_signeds;
            pub mod striped_random_negative_signeds;
            pub mod striped_random_nonzero_signeds;
            pub mod striped_random_positive_signeds;
            pub mod striped_random_positive_unsigneds;
            pub mod striped_random_signed_inclusive_range;
            pub mod striped_random_signed_range;
            pub mod striped_random_signeds;
            pub mod striped_random_unsigned_bit_chunks;
            pub mod striped_random_unsigned_inclusive_range;
            pub mod striped_random_unsigned_range;
            pub mod striped_random_unsigned_vecs;
            pub mod striped_random_unsigned_vecs_from_length_iterator;
            pub mod striped_random_unsigned_vecs_length_inclusive_range;
            pub mod striped_random_unsigned_vecs_length_range;
            pub mod striped_random_unsigned_vecs_min_length;
            pub mod striped_random_unsigneds;
        }
        pub mod variable_range_generator {
            pub mod next_bit_chunk;
            pub mod next_bool;
            pub mod next_in_inclusive_range;
            pub mod next_in_range;
            pub mod next_less_than;
        }
    }
}
pub mod options {
    pub mod exhaustive {
        pub mod exhaustive_options;
        pub mod exhaustive_somes;
    }
    pub mod latex;
    pub mod option_from_str;
    pub mod random {
        pub mod random_options;
        pub mod random_somes;
    }
    pub mod typst;
}
pub mod orderings {
    pub mod exhaustive;
    pub mod latex;
    pub mod named;
    pub mod ordering_from_str;
    pub mod random;
    pub mod typst;
}
pub mod random {
    pub mod fork;
    pub mod from_bytes;
    pub mod get_rng;
    pub mod next;
}
pub mod foer_sequences {
    pub mod access {
        pub mod get;
        pub mod mutate;
    }
    pub mod basic {
        pub mod component_len;
        pub mod is_empty;
        pub mod is_finite;
        pub mod iter;
        pub mod len;
    }
    pub mod comparison {
        pub mod cmp;
        pub mod eq;
        pub mod hash;
    }
    pub mod conversion {
        pub mod clone;
        pub mod from_vec;
        pub mod from_vecs;
        pub mod to_vecs;
    }
    pub mod exhaustive;
    pub mod latex;
    pub mod random;
    pub mod to_string;
    pub mod typst;
}
pub mod rounding_modes {
    pub mod clone;
    pub mod cmp;
    pub mod eq;
    pub mod exhaustive;
    pub mod from_str;
    pub mod hash;
    pub mod latex;
    pub mod neg;
    pub mod random;
    pub mod size;
    pub mod to_string;
    pub mod typst;
}
pub mod sets {
    pub mod exhaustive {
        pub mod exhaustive_b_tree_sets;
        pub mod exhaustive_b_tree_sets_fixed_length;
        pub mod exhaustive_b_tree_sets_length_inclusive_range;
        pub mod exhaustive_b_tree_sets_length_range;
        pub mod exhaustive_b_tree_sets_min_length;
        #[cfg(feature = "std")]
        pub mod exhaustive_hash_sets;
        #[cfg(feature = "std")]
        pub mod exhaustive_hash_sets_fixed_length;
        #[cfg(feature = "std")]
        pub mod exhaustive_hash_sets_length_inclusive_range;
        #[cfg(feature = "std")]
        pub mod exhaustive_hash_sets_length_range;
        #[cfg(feature = "std")]
        pub mod exhaustive_hash_sets_min_length;
        pub mod lex_b_tree_sets;
        pub mod lex_b_tree_sets_fixed_length;
        pub mod lex_b_tree_sets_length_inclusive_range;
        pub mod lex_b_tree_sets_length_range;
        pub mod lex_b_tree_sets_min_length;
        #[cfg(feature = "std")]
        pub mod lex_hash_sets;
        #[cfg(feature = "std")]
        pub mod lex_hash_sets_fixed_length;
        #[cfg(feature = "std")]
        pub mod lex_hash_sets_length_inclusive_range;
        #[cfg(feature = "std")]
        pub mod lex_hash_sets_length_range;
        #[cfg(feature = "std")]
        pub mod lex_hash_sets_min_length;
        pub mod shortlex_b_tree_sets;
        pub mod shortlex_b_tree_sets_length_inclusive_range;
        pub mod shortlex_b_tree_sets_length_range;
        pub mod shortlex_b_tree_sets_min_length;
        #[cfg(feature = "std")]
        pub mod shortlex_hash_sets;
        #[cfg(feature = "std")]
        pub mod shortlex_hash_sets_length_inclusive_range;
        #[cfg(feature = "std")]
        pub mod shortlex_hash_sets_length_range;
        #[cfg(feature = "std")]
        pub mod shortlex_hash_sets_min_length;
    }
    pub mod latex;
    pub mod random {
        pub mod random_b_tree_sets;
        pub mod random_b_tree_sets_fixed_length;
        pub mod random_b_tree_sets_from_length_iterator;
        pub mod random_b_tree_sets_length_inclusive_range;
        pub mod random_b_tree_sets_length_range;
        pub mod random_b_tree_sets_min_length;
        pub mod random_hash_sets;
        pub mod random_hash_sets_fixed_length;
        pub mod random_hash_sets_from_length_iterator;
        pub mod random_hash_sets_length_inclusive_range;
        pub mod random_hash_sets_length_range;
        pub mod random_hash_sets_min_length;
    }
    pub mod typst;
}
pub mod slices {
    pub mod exhaustive_slice_permutations;
    pub mod latex;
    pub mod min_repeating_len;
    pub mod random_slice_permutations;
    pub mod random_values_from_slice;
    pub mod slice_leading_zeros;
    pub mod slice_move_left;
    pub mod slice_set_zero;
    pub mod slice_test_zero;
    pub mod slice_trailing_zeros;
    pub mod split_into_chunks;
    pub mod typst;
}
pub mod strings {
    pub mod latex;
    pub mod exhaustive {
        pub mod exhaustive_fixed_length_strings;
        pub mod exhaustive_fixed_length_strings_using_chars;
        pub mod exhaustive_strings;
        pub mod exhaustive_strings_using_chars;
        pub mod lex_fixed_length_strings;
        pub mod lex_fixed_length_strings_using_chars;
        pub mod shortlex_strings;
        pub mod shortlex_strings_using_chars;
    }
    pub mod gmp_format;
    pub mod random {
        pub mod random_fixed_length_strings;
        pub mod random_fixed_length_strings_using_chars;
        pub mod random_strings;
        pub mod random_strings_using_chars;
    }
    pub mod string_is_subset;
    pub mod string_sort;
    pub mod string_unique;
    pub mod strings_from_char_vecs;
    pub mod to_binary_string;
    pub mod to_debug_string;
    pub mod to_lower_exp_string;
    pub mod to_lower_hex_string;
    pub mod to_octal_string;
    pub mod to_upper_exp_string;
    pub mod to_upper_hex_string;
    pub mod typst;
}
pub mod tuples {
    pub mod exhaustive {
        pub mod exhaustive_custom_tuples;
        pub mod exhaustive_dependent_pairs;
        pub mod exhaustive_ordered_unique_tuples;
        pub mod exhaustive_tuples_1_input;
        pub mod exhaustive_tuples_custom_output;
        pub mod exhaustive_tuples_from_single;
        pub mod exhaustive_unique_tuples;
        pub mod exhaustive_units;
        pub mod lex_custom_tuples;
        pub mod lex_dependent_pairs;
        pub mod lex_ordered_unique_tuples;
        pub mod lex_tuples;
        pub mod lex_tuples_from_single;
        pub mod lex_unique_tuples;
    }
    pub mod random {
        pub mod random_custom_tuples;
        pub mod random_ordered_unique_tuples;
        pub mod random_tuples;
        pub mod random_tuples_from_single;
        pub mod random_unique_tuples;
        pub mod random_units;
    }
    pub mod latex;
    pub mod singletons;
    pub mod typst;
}
pub mod unions {
    pub mod clone;
    pub mod debug;
    pub mod display;
    pub mod eq;
    pub mod exhaustive {
        pub mod exhaustive_unions;
        pub mod lex_unions;
    }
    pub mod from_str;
    pub mod latex;
    pub mod ord;
    pub mod random {
        pub mod random_unions;
    }
    pub mod typst;
    pub mod unwrap;
}
pub mod vars {
    pub mod abc;
    pub mod greek;
    pub mod indexed;
    pub mod list;
    pub mod var;
    pub mod xyz;
}
pub mod unsigned_matrix {
    pub mod access;
    pub mod arithmetic {
        pub mod canonical_primitive_part;
        pub mod content;
        pub mod content_chained;
        pub mod div_exact;
        pub mod entrywise_shr_round;
        pub mod shr;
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
        pub mod shortlex_cmp;
    }
    pub mod concat_horizontal;
    pub mod concat_vertical;
    pub mod conversion {
        pub mod from_columns;
        pub mod from_elements;
        pub mod from_elements_column_major;
        pub mod from_row_slices;
        pub mod from_rows;
        #[cfg(feature = "serde")]
        pub mod serde;
        pub mod string {
            pub mod from_string;
            pub mod latex;
            pub mod to_string;
            pub mod typst;
        }
        pub mod to_elements;
    }
    pub mod dimensions;
    pub mod equal_columns;
    pub mod equal_rows;
    pub mod exhaustive {
        pub mod exhaustive_unsigned_matrices;
    }
    pub mod linear_algebra {
        pub mod mod_adjugate;
        pub mod mod_characteristic_polynomial;
        pub mod mod_cofactor;
        pub mod mod_determinant;
        pub mod mod_gram;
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
    }
    pub mod modular {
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
        pub mod random_unsigned_lower_triangular_matrices_mod;
        pub mod random_unsigned_matrices;
        pub mod random_unsigned_matrices_from_elementary_operations_mod;
        pub mod random_unsigned_matrices_from_iterator;
        pub mod random_unsigned_matrices_with_dimensions;
        pub mod random_unsigned_matrices_with_dimensions_from_iterator;
        pub mod random_unsigned_matrices_with_permuted_diagonal;
        pub mod random_unsigned_matrices_with_rank_mod;
        pub mod random_unsigned_matrices_with_rank_profile_mod;
        pub mod random_unsigned_square_matrices;
        pub mod random_unsigned_square_matrices_from_iterator;
        pub mod random_unsigned_upper_triangular_matrices_mod;
        pub mod striped_random_unsigned_matrices;
        pub mod striped_random_unsigned_matrices_with_dimensions;
        pub mod striped_random_unsigned_square_matrices;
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
pub mod unsigned_polynomial {
    pub mod arithmetic {
        pub mod canonical_primitive_part;
        pub mod canonicalize_unit;
        pub mod compose_power_of_x;
        pub mod content;
        pub mod deflate_power_of_x;
        pub mod div_power_of_x;
        pub mod exponent_gcd;
        pub mod height;
        pub mod is_unit;
        pub mod mul_power_of_x;
        pub mod ntt;
    }
    pub mod basic {
        pub mod coefficients;
        pub mod constants;
        pub mod mutate_coefficient;
        pub mod named;
        pub mod size;
    }
    pub mod calculus {
        pub mod mod_derivative;
        pub mod mod_integral;
        pub mod mod_nth_derivative;
        pub mod mod_power_of_2_derivative;
        pub mod mod_power_of_2_integral;
        pub mod mod_power_of_2_nth_derivative;
    }
    pub mod comparison {
        pub mod cmp;
        pub mod eq_truncated;
        pub mod partial_eq_unsigned;
    }
    pub mod conway;
    pub mod conversion {
        pub mod from_coefficients_asc;
        pub mod from_unsigned;
        pub mod serde;
        pub mod string {
            pub mod from_string;
            pub mod latex;
            pub mod to_string;
            pub mod typst;
        }
    }
    pub mod exhaustive {
        pub mod exhaustive_unsigned_polynomials;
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
        pub mod hgcd;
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
        pub mod mod_evaluate_geometric;
        pub mod mod_evaluate_many;
        pub mod mod_evaluate_many_precomputed;
        pub mod mod_extended_gcd;
        pub mod mod_from_roots;
        pub mod mod_gcd;
        pub mod mod_is_reduced;
        pub mod mod_lcm;
        pub mod mod_make_monic;
        pub mod mod_mul;
        pub mod mod_mul_middle;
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
        pub mod mod_power_of_2_mul_middle;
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
        pub mod mod_resultant;
        pub mod mod_shl;
        pub mod mod_square;
        pub mod mod_sub;
        pub mod mod_sum;
        pub mod mod_taylor_shift;
    }
    pub mod random {
        pub mod properties;
        pub mod random_unsigned_polynomials;
        pub mod random_unsigned_polynomials_degree_inclusive_range;
        pub mod random_unsigned_polynomials_degree_range;
        pub mod random_unsigned_polynomials_min_degree;
        pub mod random_unsigned_polynomials_reduced_mod;
        pub mod random_unsigned_polynomials_reduced_mod_power_of_2;
        pub mod random_unsigned_polynomials_with_degree;
        pub mod striped_random_unsigned_polynomials;
        pub mod striped_random_unsigned_polynomials_degree_inclusive_range;
        pub mod striped_random_unsigned_polynomials_degree_range;
        pub mod striped_random_unsigned_polynomials_min_degree;
        pub mod striped_random_unsigned_polynomials_reduced_mod;
        pub mod striped_random_unsigned_polynomials_reduced_mod_power_of_2;
        pub mod striped_random_unsigned_polynomials_with_degree;
    }
    pub mod series {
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
    }
}
pub mod unsigned_vector {
    pub mod access;
    pub mod arithmetic {
        pub mod canonical_primitive_part;
        pub mod content;
        pub mod content_chained;
        pub mod div_exact;
        pub mod entrywise_div_round;
        pub mod entrywise_shr_round;
        pub mod height;
        pub mod scalar_div;
        pub mod shr;
    }
    pub mod basic {
        pub mod named;
        pub mod size;
    }
    pub mod comparison {
        pub mod entrywise_max;
        pub mod entrywise_min;
        pub mod shortlex_cmp;
    }
    pub mod conversion {
        pub mod from_elements;
        #[cfg(feature = "serde")]
        pub mod from_iterator;
        pub mod into_iterator;
        pub mod serde;
        pub mod string {
            pub mod from_string;
            pub mod latex;
            pub mod to_string;
            pub mod typst;
        }
        pub mod to_elements;
    }
    pub mod dimension;
    pub mod exhaustive {
        pub mod exhaustive_unsigned_vectors;
    }
    pub mod extend;
    pub mod height_index;
    pub mod is_zero;
    pub mod linear_algebra {
        pub mod mod_are_affinely_independent;
        pub mod mod_are_linearly_independent;
        pub mod mod_power_of_2_are_affinely_independent;
        pub mod mod_power_of_2_are_linearly_independent;
    }
    pub mod logic {
        pub mod significant_bits;
    }
    pub mod modular {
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
    }
    pub mod max_bits;
    pub mod pivot;
    pub mod push;
    pub mod select_coordinates;
    pub mod set_dimension;
    pub mod set_zero;
    pub mod random {
        pub mod random_ordered_unique_unsigned_vectors_with_dimension;
        pub mod random_ordered_unique_unsigned_vectors_with_dimension_from_iterator;
        pub mod random_unsigned_vectors;
        pub mod random_unsigned_vectors_from_iterator;
        pub mod random_unsigned_vectors_with_dimension;
        pub mod random_unsigned_vectors_with_dimension_from_iterator;
        pub mod striped_random_ordered_unique_unsigned_vectors_with_dimension;
        pub mod striped_random_unsigned_vectors;
        pub mod striped_random_unsigned_vectors_with_dimension;
    }
    pub mod sort;
    pub mod standard_basis_index;
    pub mod standard_basis_vector;
    pub mod sum_max_bits;
    pub mod zero;
}
pub mod vecs {
    pub mod exhaustive {
        pub mod exhaustive_combined_k_compositions;
        pub mod exhaustive_ordered_unique_vecs;
        pub mod exhaustive_ordered_unique_vecs_fixed_length;
        pub mod exhaustive_ordered_unique_vecs_length_inclusive_range;
        pub mod exhaustive_ordered_unique_vecs_length_range;
        pub mod exhaustive_ordered_unique_vecs_min_length;
        pub mod exhaustive_ordered_vecs;
        pub mod exhaustive_ordered_vecs_fixed_length;
        pub mod exhaustive_ordered_vecs_from_length_iterator;
        pub mod exhaustive_ordered_vecs_length_inclusive_range;
        pub mod exhaustive_ordered_vecs_length_range;
        pub mod exhaustive_ordered_vecs_min_length;
        pub mod exhaustive_unique_vecs;
        pub mod exhaustive_unique_vecs_fixed_length;
        pub mod exhaustive_unique_vecs_length_inclusive_range;
        pub mod exhaustive_unique_vecs_length_range;
        pub mod exhaustive_unique_vecs_min_length;
        pub mod exhaustive_vecs;
        pub mod exhaustive_vecs_fixed_length_from_single;
        pub mod exhaustive_vecs_fixed_length_m_inputs;
        pub mod exhaustive_vecs_fixed_length_with_distinct_count_inclusive_range;
        pub mod exhaustive_vecs_from_length_iterator;
        pub mod exhaustive_vecs_length_inclusive_range;
        pub mod exhaustive_vecs_length_n;
        pub mod exhaustive_vecs_length_range;
        pub mod exhaustive_vecs_min_length;
        pub mod lex_k_compositions;
        pub mod lex_ordered_unique_vecs;
        pub mod lex_ordered_unique_vecs_fixed_length;
        pub mod lex_ordered_unique_vecs_length_inclusive_range;
        pub mod lex_ordered_unique_vecs_length_range;
        pub mod lex_ordered_unique_vecs_min_length;
        pub mod lex_ordered_vecs_fixed_length;
        pub mod lex_ordered_vecs_length_inclusive_range;
        pub mod lex_ordered_vecs_length_range;
        pub mod lex_unique_vecs;
        pub mod lex_unique_vecs_fixed_length;
        pub mod lex_unique_vecs_length_inclusive_range;
        pub mod lex_unique_vecs_length_range;
        pub mod lex_unique_vecs_min_length;
        pub mod lex_vecs_fixed_length_from_single;
        pub mod lex_vecs_fixed_length_m_inputs;
        pub mod lex_vecs_length_n;
        pub mod next_bit_pattern;
        pub mod restricted_growth_strings;
        pub mod shortlex_ordered_unique_vecs;
        pub mod shortlex_ordered_unique_vecs_length_inclusive_range;
        pub mod shortlex_ordered_unique_vecs_length_range;
        pub mod shortlex_ordered_unique_vecs_min_length;
        pub mod shortlex_ordered_vecs;
        pub mod shortlex_ordered_vecs_length_inclusive_range;
        pub mod shortlex_ordered_vecs_length_range;
        pub mod shortlex_ordered_vecs_min_length;
        pub mod shortlex_unique_vecs;
        pub mod shortlex_unique_vecs_length_inclusive_range;
        pub mod shortlex_unique_vecs_length_range;
        pub mod shortlex_unique_vecs_min_length;
        pub mod shortlex_vecs;
        pub mod shortlex_vecs_from_length_iterator;
        pub mod shortlex_vecs_length_inclusive_range;
        pub mod shortlex_vecs_length_range;
        pub mod shortlex_vecs_min_length;
    }
    pub mod exhaustive_vec_permutations;
    pub mod random {
        pub mod random_ordered_unique_vecs;
        pub mod random_ordered_unique_vecs_fixed_length;
        pub mod random_ordered_unique_vecs_from_length_iterator;
        pub mod random_ordered_unique_vecs_length_inclusive_range;
        pub mod random_ordered_unique_vecs_length_range;
        pub mod random_ordered_unique_vecs_min_length;
        pub mod random_ordered_vecs;
        pub mod random_ordered_vecs_fixed_length;
        pub mod random_ordered_vecs_from_length_iterator;
        pub mod random_ordered_vecs_length_inclusive_range;
        pub mod random_ordered_vecs_length_range;
        pub mod random_ordered_vecs_min_length;
        pub mod random_unique_vecs;
        pub mod random_unique_vecs_fixed_length;
        pub mod random_unique_vecs_from_length_iterator;
        pub mod random_unique_vecs_length_inclusive_range;
        pub mod random_unique_vecs_length_range;
        pub mod random_unique_vecs_min_length;
        pub mod random_vecs;
        pub mod random_vecs_fixed_length;
        pub mod random_vecs_fixed_length_from_single;
        pub mod random_vecs_fixed_length_m_inputs;
        pub mod random_vecs_from_length_iterator;
        pub mod random_vecs_length_inclusive_range;
        pub mod random_vecs_length_range;
        pub mod random_vecs_min_length;
    }
    pub mod random_values_from_vec;
    pub mod random_vec_permutations;
    pub mod vec_delete_left;
    pub mod vec_from_str;
    pub mod vec_pad_left;
}
