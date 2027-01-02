// Copyright © 2027 Mikhail Hogrefe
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
    clippy::borrow_as_ptr,
    clippy::cloned_instead_of_copied,
    clippy::flat_map_option,
    clippy::unnecessary_wraps,
    clippy::unnested_or_patterns
)]

#[macro_use]
extern crate malachite_base;

pub mod big_exponent_float {
    pub mod arithmetic {
        pub mod abs;
        pub mod abs_squared;
        pub mod add;
        pub mod add_mul;
        pub mod add_rational;
        pub mod average;
        pub mod canonical_unit_i_pow;
        pub mod canonicalize_gaussian_unit;
        pub mod canonicalize_unit;
        pub mod cbrt;
        pub mod conjugate;
        pub mod div;
        pub mod div_rational;
        pub mod dot;
        pub mod fractional_part;
        pub mod hypot;
        pub mod hypot_rational;
        pub mod is_power_of_2;
        pub mod is_unit;
        pub mod mul;
        pub mod mul_add_mul;
        pub mod mul_rational;
        pub mod mul_sub_mul;
        pub mod neg;
        pub mod positive_difference;
        pub mod pow;
        pub mod power_of_2;
        pub mod product;
        pub mod rational_div_big_exponent_float;
        pub mod reciprocal;
        pub mod reciprocal_sqrt;
        pub mod rem;
        pub mod root;
        pub mod round_to_integer;
        pub mod shl;
        pub mod shr;
        pub mod sign;
        pub mod sqrt;
        pub mod square;
        pub mod sub;
        pub mod sub_mul;
        pub mod sub_rational;
        pub mod sum;
    }
    pub mod basic {
        pub mod can_round;
        pub mod classification;
        pub mod complexity;
        pub mod constants;
        pub mod get_and_set;
        pub mod named;
        pub mod size;
    }
    pub mod comparison {
        pub mod cmp;
        pub mod cmp_abs;
        pub mod eq;
        pub mod eq_abs;
        pub mod eq_abs_float;
        pub mod eq_abs_gaussian_integer;
        pub mod eq_abs_gaussian_rational;
        pub mod eq_abs_integer;
        pub mod eq_abs_natural;
        pub mod eq_abs_primitive_float;
        pub mod eq_abs_primitive_int;
        pub mod eq_abs_rational;
        pub mod hash;
        pub mod min_max;
        pub mod partial_cmp_abs_float;
        pub mod partial_cmp_abs_gaussian_integer;
        pub mod partial_cmp_abs_gaussian_rational;
        pub mod partial_cmp_abs_integer;
        pub mod partial_cmp_abs_natural;
        pub mod partial_cmp_abs_primitive_float;
        pub mod partial_cmp_abs_primitive_int;
        pub mod partial_cmp_abs_rational;
        pub mod partial_cmp_float;
        pub mod partial_cmp_integer;
        pub mod partial_cmp_natural;
        pub mod partial_cmp_primitive_float;
        pub mod partial_cmp_primitive_int;
        pub mod partial_cmp_rational;
        pub mod partial_eq_float;
        pub mod partial_eq_gaussian_integer;
        pub mod partial_eq_gaussian_rational;
        pub mod partial_eq_integer;
        pub mod partial_eq_natural;
        pub mod partial_eq_primitive_float;
        pub mod partial_eq_primitive_int;
        pub mod partial_eq_rational;
    }
    pub mod constants {
        pub mod catalans_constant;
        pub mod cbrt_2;
        pub mod champernowne_constant;
        pub mod copeland_erdos_constant;
        pub mod dottie_number;
        pub mod e;
        pub mod eulers_constant;
        pub mod gamma_one_quarter;
        pub mod gamma_one_third;
        pub mod gauss_constant;
        pub mod gelfond_schneider_constant;
        pub mod gelfonds_constant;
        pub mod glaisher_kinkelin_constant;
        pub mod lemniscate_constant;
        pub mod liouvilles_constant;
        pub mod ln_10;
        pub mod ln_2;
        pub mod log_10_2;
        pub mod log_10_e;
        pub mod log_2_10;
        pub mod log_2_e;
        pub mod omega_constant;
        pub mod one_over_pi;
        pub mod one_over_sqrt_pi;
        pub mod one_over_sqrt_tau;
        pub mod phi;
        pub mod pi;
        pub mod pi_over_2;
        pub mod pi_over_3;
        pub mod pi_over_4;
        pub mod pi_over_6;
        pub mod pi_over_8;
        pub mod prime_constant;
        pub mod prouhet_thue_morse_constant;
        pub mod ramanujans_constant;
        pub mod sqrt_2;
        pub mod sqrt_2_over_2;
        pub mod sqrt_3;
        pub mod sqrt_3_over_3;
        pub mod sqrt_5;
        pub mod sqrt_5_over_5;
        pub mod sqrt_pi;
        pub mod tau;
        pub mod two_over_pi;
        pub mod two_over_sqrt_pi;
    }
    pub mod conversion {
        pub mod big_exponent_float_from_float;
        pub mod clone;
        pub mod float_from_big_exponent_float;
        pub mod from_bits;
        pub mod from_digits;
        pub mod from_gaussian_integer;
        pub mod from_gaussian_rational;
        pub mod from_integer;
        pub mod from_natural;
        pub mod from_primitive_float;
        pub mod from_primitive_int;
        pub mod from_rational;
        pub mod gaussian_integer_from_big_exponent_float;
        pub mod gaussian_rational_from_big_exponent_float;
        pub mod integer_from_big_exponent_float;
        pub mod is_gaussian_integer;
        pub mod is_integer;
        pub mod is_real;
        pub mod mantissa_and_exponent;
        pub mod natural_from_big_exponent_float;
        pub mod primitive_float_from_big_exponent_float;
        pub mod primitive_int_from_big_exponent_float;
        pub mod rational_from_big_exponent_float;
        pub mod serde;
        pub mod string {
            pub mod from_sci_string;
            pub mod from_string;
            pub mod latex;
            pub mod to_sci;
            pub mod to_string;
            pub mod typst;
        }
    }
    pub mod elliptic {
        pub mod agm;
    }
    pub mod gamma {
        pub mod barnes_g;
        pub mod beta;
        pub mod digamma;
        pub mod digamma_zero;
        #[allow(clippy::module_inception)]
        pub mod gamma;
        pub mod gamma_extremum;
        pub mod generalized_pochhammer;
        pub mod ln_abs_beta;
        pub mod ln_abs_gamma;
        pub mod ln_beta;
        pub mod ln_gamma;
        pub mod pochhammer;
        pub mod polygamma;
        pub mod reciprocal_gamma;
        pub mod trigamma;
    }
    pub mod hyperbolic {
        pub mod acosh;
        pub mod acoth;
        pub mod acsch;
        pub mod asech;
        pub mod asinh;
        pub mod atanh;
        pub mod cosh;
        pub mod coth;
        pub mod csch;
        pub mod gudermannian;
        pub mod inverse_gudermannian;
        pub mod sech;
        pub mod sinh;
        pub mod sinh_cosh;
        pub mod tanh;
    }
    pub mod exhaustive {
        pub mod exhaustive_big_exponent_floats;
        pub mod exhaustive_big_exponent_floats_with_precision;
        pub mod exhaustive_finite_big_exponent_floats;
        pub mod exhaustive_negative_finite_big_exponent_floats;
        pub mod exhaustive_non_negative_finite_big_exponent_floats;
        pub mod exhaustive_non_positive_finite_big_exponent_floats;
        pub mod exhaustive_nonzero_finite_big_exponent_floats;
        pub mod exhaustive_positive_big_exponent_floats_with_precision;
        pub mod exhaustive_positive_big_exponent_floats_with_sci_exponent;
        pub mod exhaustive_positive_big_exponent_floats_with_sci_exponent_and_precision;
        pub mod exhaustive_positive_finite_big_exponent_floats;
    }
    pub mod exponential {
        pub mod compound;
        pub mod exp;
        pub mod exp_x_minus_1;
        pub mod lambert_w0;
        pub mod lambert_w_minus_1;
        pub mod ln;
        pub mod ln_1_plus_x;
        pub mod log_base;
        pub mod log_base_10;
        pub mod log_base_10_1_plus_x;
        pub mod log_base_1_plus_x;
        pub mod log_base_2;
        pub mod log_base_2_1_plus_x;
        pub mod log_base_big_exponent_float_base;
        pub mod log_base_big_exponent_float_base_1_plus_x;
        pub mod log_base_power_of_2;
        pub mod log_base_power_of_2_1_plus_x;
        pub mod log_base_rational_base;
        pub mod log_base_rational_base_1_plus_x;
        pub mod log_base_rational_big_exponent_float_base;
        pub mod log_base_rational_rational_base;
        pub mod power_of_10;
        pub mod power_of_10_x_minus_1;
        pub mod power_of_2_of_big_exponent_float;
        pub mod power_of_2_x_minus_1;
        pub mod tree_t0;
        pub mod tree_t_minus_1;
        pub mod unsigned_pow_x_minus_1;
        pub mod wright_omega;
    }
    pub mod number_theory {
        pub mod factorial;
        pub mod falling_factorial;
    }
    pub mod trigonometric {
        pub mod acos;
        pub mod acot;
        pub mod acsc;
        pub mod asec;
        pub mod asin;
        pub mod atan;
        pub mod atan2;
        pub mod cos;
        pub mod cot;
        pub mod csc;
        pub mod sec;
        pub mod sin;
        pub mod sin_cos;
        pub mod tan;
    }
    pub mod random {
        pub mod random_big_exponent_floats;
        pub mod random_finite_big_exponent_floats;
        pub mod random_negative_finite_big_exponent_floats;
        pub mod random_non_negative_finite_big_exponent_floats;
        pub mod random_non_positive_finite_big_exponent_floats;
        pub mod random_nonzero_finite_big_exponent_floats;
        pub mod random_positive_big_exponent_floats_with_precision;
        pub mod random_positive_finite_big_exponent_floats;
        pub mod striped_random_big_exponent_floats;
        pub mod striped_random_finite_big_exponent_floats;
        pub mod striped_random_negative_finite_big_exponent_floats;
        pub mod striped_random_non_negative_finite_big_exponent_floats;
        pub mod striped_random_non_positive_finite_big_exponent_floats;
        pub mod striped_random_nonzero_finite_big_exponent_floats;
        pub mod striped_random_positive_big_exponent_floats_with_precision;
        pub mod striped_random_positive_finite_big_exponent_floats;
    }
}
pub mod complex_big_exponent_float {
    pub mod arithmetic {
        pub mod abs;
        pub mod abs_gaussian_rational;
        pub mod abs_squared;
        pub mod add;
        pub mod add_gaussian_rational;
        pub mod add_mul;
        pub mod add_mul_gaussian_rational;
        pub mod average;
        pub mod canonical_unit_i_pow;
        pub mod canonicalize_gaussian_unit;
        pub mod canonicalize_unit;
        pub mod cbrt;
        pub mod cbrt_gaussian_rational;
        pub mod conjugate;
        pub mod div;
        pub mod div_gaussian_rational;
        pub mod div_i;
        pub mod dot;
        pub mod fractional_part;
        pub mod gaussian_rational_div;
        pub mod gaussian_rational_pow;
        pub mod gaussian_rational_pow_gaussian_rational;
        pub mod is_power_of_2;
        pub mod is_unit;
        pub mod mul;
        pub mod mul_add_mul;
        pub mod mul_add_mul_gaussian_rational;
        pub mod mul_gaussian_rational;
        pub mod mul_i;
        pub mod mul_i_pow;
        pub mod mul_sub_mul;
        pub mod mul_sub_mul_gaussian_rational;
        pub mod neg;
        pub mod pow;
        pub mod pow_gaussian_rational;
        pub mod pow_integer;
        pub mod pow_s;
        pub mod pow_u;
        pub mod power_of_2;
        pub mod product;
        pub mod project_to_riemann_sphere;
        pub mod reciprocal;
        pub mod reciprocal_sqrt;
        pub mod reciprocal_sqrt_gaussian_rational;
        pub mod root_s;
        pub mod root_s_gaussian_rational;
        pub mod root_u;
        pub mod root_u_gaussian_rational;
        pub mod round_to_integer;
        pub mod shl;
        pub mod shr;
        pub mod sqrt;
        pub mod sqrt_gaussian_rational;
        pub mod square;
        pub mod sub;
        pub mod sub_gaussian_rational;
        pub mod sub_mul;
        pub mod sub_mul_gaussian_rational;
        pub mod sum;
    }
    pub mod basic {
        pub mod constants;
        pub mod get_and_set;
        pub mod named;
        pub mod size;
    }
    pub mod comparison {
        pub mod cmp;
        pub mod cmp_abs;
        pub mod eq;
        pub mod eq_abs;
        pub mod eq_abs_big_exponent_float;
        pub mod eq_abs_complex_float;
        pub mod eq_abs_float;
        pub mod eq_abs_gaussian_integer;
        pub mod eq_abs_gaussian_rational;
        pub mod eq_abs_integer;
        pub mod eq_abs_natural;
        pub mod eq_abs_primitive_float;
        pub mod eq_abs_primitive_int;
        pub mod eq_abs_rational;
        pub mod hash;
        pub mod partial_cmp_abs_big_exponent_float;
        pub mod partial_cmp_abs_complex_float;
        pub mod partial_cmp_abs_float;
        pub mod partial_cmp_abs_gaussian_integer;
        pub mod partial_cmp_abs_gaussian_rational;
        pub mod partial_cmp_abs_integer;
        pub mod partial_cmp_abs_natural;
        pub mod partial_cmp_abs_primitive_float;
        pub mod partial_cmp_abs_primitive_int;
        pub mod partial_cmp_abs_rational;
        pub mod partial_eq_big_exponent_float;
        pub mod partial_eq_complex_float;
        pub mod partial_eq_float;
        pub mod partial_eq_gaussian_integer;
        pub mod partial_eq_gaussian_rational;
        pub mod partial_eq_integer;
        pub mod partial_eq_natural;
        pub mod partial_eq_primitive_float;
        pub mod partial_eq_primitive_int;
        pub mod partial_eq_rational;
        pub mod polar_cmp;
    }
    pub mod conversion {
        pub mod big_exponent_float_from_complex_big_exponent_float;
        pub mod clone;
        pub mod complex_big_exponent_float_from_complex_float;
        pub mod complex_float_from_complex_big_exponent_float;
        pub mod float_from_complex_big_exponent_float;
        pub mod from_big_exponent_float;
        pub mod from_float;
        pub mod from_gaussian_integer;
        pub mod from_gaussian_rational;
        pub mod from_integer;
        pub mod from_natural;
        pub mod from_primitive_float;
        pub mod from_primitive_int;
        pub mod from_rational;
        pub mod gaussian_integer_from_complex_big_exponent_float;
        pub mod gaussian_rational_from_complex_big_exponent_float;
        pub mod imaginary_from;
        pub mod integer_from_complex_big_exponent_float;
        pub mod is_gaussian_integer;
        pub mod is_integer;
        pub mod is_real;
        pub mod natural_from_complex_big_exponent_float;
        pub mod primitive_float_from_complex_big_exponent_float;
        pub mod primitive_int_from_complex_big_exponent_float;
        pub mod rational_from_complex_big_exponent_float;
        #[cfg(feature = "serde")]
        pub mod serde;
        pub mod string {
            pub mod from_string;
            pub mod latex;
            pub mod to_string;
            pub mod typst;
        }
    }
    pub mod elliptic {
        pub mod agm;
        pub mod agm_gaussian_rational;
    }
    pub mod exhaustive {
        pub mod exhaustive_complex_big_exponent_floats;
        pub mod exhaustive_finite_complex_big_exponent_floats;
        pub mod exhaustive_imaginary_complex_big_exponent_floats;
        pub mod exhaustive_real_complex_big_exponent_floats;
    }
    pub mod random {
        pub mod random_complex_big_exponent_floats;
        pub mod random_finite_complex_big_exponent_floats;
        pub mod random_imaginary_complex_big_exponent_floats;
        pub mod random_real_complex_big_exponent_floats;
        pub mod striped_random_complex_big_exponent_floats;
        pub mod striped_random_finite_complex_big_exponent_floats;
        pub mod striped_random_imaginary_complex_big_exponent_floats;
        pub mod striped_random_real_complex_big_exponent_floats;
    }
    pub mod exponential {
        pub mod compound;
        pub mod compound_gaussian_rational;
        pub mod exp;
        pub mod exp_gaussian_rational;
        pub mod exp_x_minus_1;
        pub mod exp_x_minus_1_gaussian_rational;
        pub mod lambert_w;
        pub mod lambert_w_gaussian_rational;
        pub mod ln;
        pub mod ln_1_plus_x;
        pub mod ln_1_plus_x_gaussian_rational;
        pub mod ln_gaussian_rational;
        pub mod log_base;
        pub mod log_base_10;
        pub mod log_base_10_1_plus_x;
        pub mod log_base_10_1_plus_x_gaussian_rational;
        pub mod log_base_10_gaussian_rational;
        pub mod log_base_1_plus_x;
        pub mod log_base_1_plus_x_gaussian_rational;
        pub mod log_base_2;
        pub mod log_base_2_1_plus_x;
        pub mod log_base_2_1_plus_x_gaussian_rational;
        pub mod log_base_2_gaussian_rational;
        pub mod log_base_big_exponent_float_base;
        pub mod log_base_big_exponent_float_base_1_plus_x;
        pub mod log_base_big_exponent_float_base_1_plus_x_gaussian_rational;
        pub mod log_base_gaussian_rational;
        pub mod log_base_gaussian_rational_big_exponent_float_base;
        pub mod log_base_gaussian_rational_rational_base;
        pub mod log_base_power_of_2;
        pub mod log_base_power_of_2_1_plus_x;
        pub mod log_base_power_of_2_1_plus_x_gaussian_rational;
        pub mod log_base_power_of_2_gaussian_rational;
        pub mod log_base_rational_base;
        pub mod log_base_rational_base_1_plus_x;
        pub mod log_base_rational_base_1_plus_x_gaussian_rational;
        pub mod power_of_10;
        pub mod power_of_10_gaussian_rational;
        pub mod power_of_10_x_minus_1;
        pub mod power_of_10_x_minus_1_gaussian_rational;
        pub mod power_of_2_gaussian_rational;
        pub mod power_of_2_of_complex_big_exponent_float;
        pub mod power_of_2_x_minus_1;
        pub mod power_of_2_x_minus_1_gaussian_rational;
        pub mod tree_t;
        pub mod tree_t_gaussian_rational;
        pub mod unsigned_pow;
        pub mod unsigned_pow_gaussian_rational;
        pub mod unsigned_pow_x_minus_1;
        pub mod unsigned_pow_x_minus_1_gaussian_rational;
        pub mod wright_omega;
        pub mod wright_omega_gaussian_rational;
    }
    pub mod gamma {
        pub mod beta;
        pub mod beta_complex_big_exponent_float_gaussian_rational;
        pub mod beta_gaussian_rational;
        pub mod digamma;
        pub mod digamma_gaussian_rational;
        #[allow(clippy::module_inception)]
        pub mod gamma;
        pub mod gamma_gaussian_rational;
        pub mod ln_abs_beta;
        pub mod ln_abs_beta_complex_big_exponent_float_gaussian_rational;
        pub mod ln_abs_beta_gaussian_rational;
        pub mod ln_abs_gamma;
        pub mod ln_abs_gamma_gaussian_rational;
        pub mod ln_beta;
        pub mod ln_beta_complex_big_exponent_float_gaussian_rational;
        pub mod ln_beta_gaussian_rational;
        pub mod ln_gamma;
        pub mod ln_gamma_gaussian_rational;
        pub mod reciprocal_gamma;
        pub mod reciprocal_gamma_gaussian_rational;
    }
    pub mod hyperbolic {
        pub mod acosh;
        pub mod acosh_gaussian_rational;
        pub mod acoth;
        pub mod acoth_gaussian_rational;
        pub mod acsch;
        pub mod acsch_gaussian_rational;
        pub mod asech;
        pub mod asech_gaussian_rational;
        pub mod asinh;
        pub mod asinh_gaussian_rational;
        pub mod atanh;
        pub mod atanh_gaussian_rational;
        pub mod cosh;
        pub mod cosh_gaussian_rational;
        pub mod coth;
        pub mod coth_gaussian_rational;
        pub mod csch;
        pub mod csch_gaussian_rational;
        pub mod gudermannian;
        pub mod gudermannian_gaussian_rational;
        pub mod inverse_gudermannian;
        pub mod inverse_gudermannian_gaussian_rational;
        pub mod sech;
        pub mod sech_gaussian_rational;
        pub mod sinh;
        pub mod sinh_cosh;
        pub mod sinh_cosh_gaussian_rational;
        pub mod sinh_gaussian_rational;
        pub mod tanh;
        pub mod tanh_gaussian_rational;
    }
    pub mod trigonometric {
        pub mod acos;
        pub mod acos_gaussian_rational;
        pub mod acot;
        pub mod acot_gaussian_rational;
        pub mod acsc;
        pub mod acsc_gaussian_rational;
        pub mod arg;
        pub mod arg_gaussian_rational;
        pub mod asec;
        pub mod asec_gaussian_rational;
        pub mod asin;
        pub mod asin_gaussian_rational;
        pub mod atan;
        pub mod atan_gaussian_rational;
        pub mod cis;
        pub mod cis_rational;
        pub mod cos;
        pub mod cos_gaussian_rational;
        pub mod cot;
        pub mod cot_gaussian_rational;
        pub mod csc;
        pub mod csc_gaussian_rational;
        pub mod from_polar_form;
        pub mod from_polar_form_rational;
        pub mod polar_form;
        pub mod polar_form_gaussian_rational;
        pub mod sec;
        pub mod sec_gaussian_rational;
        pub mod sin;
        pub mod sin_cos;
        pub mod sin_cos_gaussian_rational;
        pub mod sin_gaussian_rational;
        pub mod tan;
        pub mod tan_gaussian_rational;
    }
}
pub mod complex_float {
    pub mod arithmetic {
        pub mod abs;
        pub mod abs_gaussian_rational;
        pub mod abs_squared;
        pub mod add;
        pub mod add_gaussian_rational;
        pub mod add_mul;
        pub mod add_mul_gaussian_rational;
        pub mod average;
        pub mod canonical_unit_i_pow;
        pub mod canonicalize_gaussian_unit;
        pub mod canonicalize_unit;
        pub mod cbrt;
        pub mod cbrt_gaussian_rational;
        pub mod conjugate;
        pub mod div;
        pub mod div_gaussian_rational;
        pub mod div_i;
        pub mod dot;
        pub mod fractional_part;
        pub mod gaussian_rational_div;
        pub mod gaussian_rational_pow;
        pub mod gaussian_rational_pow_gaussian_rational;
        pub mod is_power_of_2;
        pub mod is_unit;
        pub mod mul;
        pub mod mul_add_mul;
        pub mod mul_add_mul_gaussian_rational;
        pub mod mul_gaussian_rational;
        pub mod mul_i;
        pub mod mul_i_pow;
        pub mod mul_sub_mul;
        pub mod mul_sub_mul_gaussian_rational;
        pub mod neg;
        pub mod pow;
        pub mod pow_gaussian_rational;
        pub mod pow_integer;
        pub mod pow_s;
        pub mod pow_u;
        pub mod power_of_2;
        pub mod product;
        pub mod project_to_riemann_sphere;
        pub mod reciprocal;
        pub mod reciprocal_sqrt;
        pub mod reciprocal_sqrt_gaussian_rational;
        pub mod root_s;
        pub mod root_s_gaussian_rational;
        pub mod root_u;
        pub mod root_u_gaussian_rational;
        pub mod round_to_integer;
        pub mod shl;
        pub mod shl_round;
        pub mod shr;
        pub mod shr_round;
        pub mod sqrt;
        pub mod sqrt_gaussian_rational;
        pub mod square;
        pub mod sub;
        pub mod sub_gaussian_rational;
        pub mod sub_mul;
        pub mod sub_mul_gaussian_rational;
        pub mod sum;
    }
    pub mod basic {
        pub mod constants;
        pub mod get_and_set;
        pub mod named;
        pub mod size;
    }
    pub mod comparison {
        pub mod cmp;
        pub mod cmp_abs;
        pub mod eq;
        pub mod eq_abs;
        pub mod eq_abs_big_exponent_float;
        pub mod eq_abs_float;
        pub mod eq_abs_gaussian_integer;
        pub mod eq_abs_gaussian_rational;
        pub mod eq_abs_integer;
        pub mod eq_abs_natural;
        pub mod eq_abs_primitive_float;
        pub mod eq_abs_primitive_int;
        pub mod eq_abs_rational;
        pub mod hash;
        pub mod partial_cmp_abs_big_exponent_float;
        pub mod partial_cmp_abs_float;
        pub mod partial_cmp_abs_gaussian_integer;
        pub mod partial_cmp_abs_gaussian_rational;
        pub mod partial_cmp_abs_integer;
        pub mod partial_cmp_abs_natural;
        pub mod partial_cmp_abs_primitive_float;
        pub mod partial_cmp_abs_primitive_int;
        pub mod partial_cmp_abs_rational;
        pub mod partial_eq_big_exponent_float;
        pub mod partial_eq_float;
        pub mod partial_eq_gaussian_integer;
        pub mod partial_eq_gaussian_rational;
        pub mod partial_eq_integer;
        pub mod partial_eq_natural;
        pub mod partial_eq_primitive_float;
        pub mod partial_eq_primitive_int;
        pub mod partial_eq_rational;
        pub mod polar_cmp;
    }
    pub mod conversion {
        pub mod big_exponent_float_from_complex_float;
        pub mod clone;
        pub mod float_from_complex_float;
        pub mod from_big_exponent_float;
        pub mod from_float;
        pub mod from_gaussian_integer;
        pub mod from_gaussian_rational;
        pub mod from_integer;
        pub mod from_natural;
        pub mod from_primitive_float;
        pub mod from_primitive_int;
        pub mod from_rational;
        pub mod gaussian_integer_from_complex_float;
        pub mod gaussian_rational_from_complex_float;
        pub mod imaginary_from;
        pub mod integer_from_complex_float;
        pub mod is_gaussian_integer;
        pub mod is_integer;
        pub mod is_real;
        pub mod natural_from_complex_float;
        pub mod primitive_float_from_complex_float;
        pub mod primitive_int_from_complex_float;
        pub mod rational_from_complex_float;
        #[cfg(feature = "serde")]
        pub mod serde;
        pub mod string {
            pub mod from_string;
            pub mod latex;
            pub mod to_string;
            pub mod typst;
        }
    }
    pub mod elliptic {
        pub mod agm;
        pub mod agm_gaussian_rational;
    }
    pub mod exhaustive {
        pub mod exhaustive_complex_floats;
        pub mod exhaustive_finite_complex_floats;
        pub mod exhaustive_imaginary_complex_floats;
        pub mod exhaustive_real_complex_floats;
    }
    pub mod random {
        pub mod random_complex_floats;
        pub mod random_finite_complex_floats;
        pub mod random_imaginary_complex_floats;
        pub mod random_real_complex_floats;
        pub mod striped_random_complex_floats;
        pub mod striped_random_finite_complex_floats;
        pub mod striped_random_imaginary_complex_floats;
        pub mod striped_random_real_complex_floats;
    }
    pub mod exponential {
        pub mod compound;
        pub mod compound_gaussian_rational;
        pub mod exp;
        pub mod exp_gaussian_rational;
        pub mod exp_x_minus_1;
        pub mod exp_x_minus_1_gaussian_rational;
        pub mod lambert_w;
        pub mod lambert_w_gaussian_rational;
        pub mod ln;
        pub mod ln_1_plus_x;
        pub mod ln_1_plus_x_gaussian_rational;
        pub mod ln_gaussian_rational;
        pub mod log_base;
        pub mod log_base_10;
        pub mod log_base_10_1_plus_x;
        pub mod log_base_10_1_plus_x_gaussian_rational;
        pub mod log_base_10_gaussian_rational;
        pub mod log_base_1_plus_x;
        pub mod log_base_1_plus_x_gaussian_rational;
        pub mod log_base_2;
        pub mod log_base_2_1_plus_x;
        pub mod log_base_2_1_plus_x_gaussian_rational;
        pub mod log_base_2_gaussian_rational;
        pub mod log_base_float_base;
        pub mod log_base_float_base_1_plus_x;
        pub mod log_base_float_base_1_plus_x_gaussian_rational;
        pub mod log_base_gaussian_rational;
        pub mod log_base_gaussian_rational_float_base;
        pub mod log_base_gaussian_rational_rational_base;
        pub mod log_base_power_of_2;
        pub mod log_base_power_of_2_1_plus_x;
        pub mod log_base_power_of_2_1_plus_x_gaussian_rational;
        pub mod log_base_power_of_2_gaussian_rational;
        pub mod log_base_rational_base;
        pub mod log_base_rational_base_1_plus_x;
        pub mod log_base_rational_base_1_plus_x_gaussian_rational;
        pub mod power_of_10;
        pub mod power_of_10_gaussian_rational;
        pub mod power_of_10_x_minus_1;
        pub mod power_of_10_x_minus_1_gaussian_rational;
        pub mod power_of_2_gaussian_rational;
        pub mod power_of_2_of_complex_float;
        pub mod power_of_2_x_minus_1;
        pub mod power_of_2_x_minus_1_gaussian_rational;
        pub mod tree_t;
        pub mod tree_t_gaussian_rational;
        pub mod unsigned_pow;
        pub mod unsigned_pow_gaussian_rational;
        pub mod unsigned_pow_x_minus_1;
        pub mod unsigned_pow_x_minus_1_gaussian_rational;
        pub mod wright_omega;
        pub mod wright_omega_gaussian_rational;
    }
    pub mod gamma {
        pub mod beta;
        pub mod beta_complex_float_gaussian_rational;
        pub mod beta_gaussian_rational;
        pub mod digamma;
        pub mod digamma_gaussian_rational;
        #[allow(clippy::module_inception)]
        pub mod gamma;
        pub mod gamma_gaussian_rational;
        pub mod ln_abs_beta;
        pub mod ln_abs_beta_complex_float_gaussian_rational;
        pub mod ln_abs_beta_gaussian_rational;
        pub mod ln_abs_gamma;
        pub mod ln_abs_gamma_gaussian_rational;
        pub mod ln_beta;
        pub mod ln_beta_complex_float_gaussian_rational;
        pub mod ln_beta_gaussian_rational;
        pub mod ln_gamma;
        pub mod ln_gamma_gaussian_rational;
        pub mod reciprocal_gamma;
        pub mod reciprocal_gamma_gaussian_rational;
    }
    pub mod hyperbolic {
        pub mod acosh;
        pub mod acosh_gaussian_rational;
        pub mod acoth;
        pub mod acoth_gaussian_rational;
        pub mod acsch;
        pub mod acsch_gaussian_rational;
        pub mod asech;
        pub mod asech_gaussian_rational;
        pub mod asinh;
        pub mod asinh_gaussian_rational;
        pub mod atanh;
        pub mod atanh_gaussian_rational;
        pub mod cosh;
        pub mod cosh_gaussian_rational;
        pub mod coth;
        pub mod coth_gaussian_rational;
        pub mod csch;
        pub mod csch_gaussian_rational;
        pub mod gudermannian;
        pub mod gudermannian_gaussian_rational;
        pub mod inverse_gudermannian;
        pub mod inverse_gudermannian_gaussian_rational;
        pub mod sech;
        pub mod sech_gaussian_rational;
        pub mod sinh;
        pub mod sinh_cosh;
        pub mod sinh_cosh_gaussian_rational;
        pub mod sinh_gaussian_rational;
        pub mod tanh;
        pub mod tanh_gaussian_rational;
    }
    pub mod trigonometric {
        pub mod acos;
        pub mod acos_gaussian_rational;
        pub mod acot;
        pub mod acot_gaussian_rational;
        pub mod acsc;
        pub mod acsc_gaussian_rational;
        pub mod arg;
        pub mod arg_gaussian_rational;
        pub mod asec;
        pub mod asec_gaussian_rational;
        pub mod asin;
        pub mod asin_gaussian_rational;
        pub mod atan;
        pub mod atan_gaussian_rational;
        pub mod cis;
        pub mod cis_rational;
        pub mod cos;
        pub mod cos_gaussian_rational;
        pub mod cot;
        pub mod cot_gaussian_rational;
        pub mod csc;
        pub mod csc_gaussian_rational;
        pub mod from_polar_form;
        pub mod from_polar_form_rational;
        pub mod polar_form;
        pub mod polar_form_gaussian_rational;
        pub mod sec;
        pub mod sec_gaussian_rational;
        pub mod sin;
        pub mod sin_cos;
        pub mod sin_cos_gaussian_rational;
        pub mod sin_gaussian_rational;
        pub mod tan;
        pub mod tan_gaussian_rational;
    }
}
pub mod float {
    pub mod arithmetic {
        pub mod abs;
        pub mod abs_squared;
        pub mod add;
        pub mod add_mul;
        pub mod average;
        pub mod canonical_unit_i_pow;
        pub mod canonicalize_gaussian_unit;
        pub mod canonicalize_unit;
        pub mod cbrt;
        pub mod conjugate;
        pub mod div;
        pub mod dot;
        pub mod fractional_part;
        pub mod hypot;
        pub mod hypot_rational;
        pub mod is_power_of_2;
        pub mod is_unit;
        pub mod mul;
        pub mod mul_add_mul;
        pub mod mul_sub_mul;
        pub mod neg;
        pub mod positive_difference;
        pub mod pow;
        pub mod power_of_2;
        pub mod product;
        pub mod reciprocal;
        pub mod reciprocal_sqrt;
        pub mod rem;
        pub mod root;
        pub mod round_to_integer;
        pub mod shl;
        pub mod shl_round;
        pub mod shr;
        pub mod shr_round;
        pub mod sign;
        pub mod sqrt;
        pub mod square;
        pub mod sub;
        pub mod sub_mul;
        pub mod sum;
    }
    pub mod basic {
        pub mod can_round;
        pub mod classification;
        pub mod complexity;
        pub mod constants;
        pub mod get_and_set;
        pub mod named;
        pub mod overflow_and_underflow;
        pub mod size;
        pub mod subnormalize;
        pub mod ulp;
    }
    pub mod comparison {
        pub mod cmp;
        pub mod cmp_abs;
        pub mod eq;
        pub mod eq_abs;
        pub mod eq_abs_gaussian_integer;
        pub mod eq_abs_gaussian_rational;
        pub mod eq_abs_integer;
        pub mod eq_abs_natural;
        pub mod eq_abs_primitive_float;
        pub mod eq_abs_primitive_int;
        pub mod eq_abs_rational;
        pub mod hash;
        pub mod min_max;
        pub mod partial_cmp_abs_gaussian_integer;
        pub mod partial_cmp_abs_gaussian_rational;
        pub mod partial_cmp_abs_integer;
        pub mod partial_cmp_abs_natural;
        pub mod partial_cmp_abs_primitive_float;
        pub mod partial_cmp_abs_primitive_int;
        pub mod partial_cmp_abs_rational;
        pub mod partial_cmp_integer;
        pub mod partial_cmp_natural;
        pub mod partial_cmp_primitive_float;
        pub mod partial_cmp_primitive_int;
        pub mod partial_cmp_rational;
        pub mod partial_eq_gaussian_integer;
        pub mod partial_eq_gaussian_rational;
        pub mod partial_eq_integer;
        pub mod partial_eq_natural;
        pub mod partial_eq_primitive_float;
        pub mod partial_eq_primitive_int;
        pub mod partial_eq_rational;
    }
    pub mod constants {
        pub mod catalans_constant;
        pub mod cbrt_2;
        pub mod champernowne_constant;
        pub mod copeland_erdos_constant;
        pub mod dottie_number;
        pub mod e;
        pub mod eulers_constant;
        pub mod gamma_one_quarter;
        pub mod gamma_one_third;
        pub mod gauss_constant;
        pub mod gelfond_schneider_constant;
        pub mod gelfonds_constant;
        pub mod glaisher_kinkelin_constant;
        pub mod lemniscate_constant;
        pub mod liouvilles_constant;
        pub mod ln_10;
        pub mod ln_2;
        pub mod log_10_2;
        pub mod log_10_e;
        pub mod log_2_10;
        pub mod log_2_e;
        pub mod omega_constant;
        pub mod one_over_pi;
        pub mod one_over_sqrt_pi;
        pub mod one_over_sqrt_tau;
        pub mod phi;
        pub mod pi;
        pub mod pi_over_2;
        pub mod pi_over_3;
        pub mod pi_over_4;
        pub mod pi_over_6;
        pub mod pi_over_8;
        pub mod prime_constant;
        pub mod prouhet_thue_morse_constant;
        pub mod ramanujans_constant;
        pub mod sqrt_2;
        pub mod sqrt_2_over_2;
        pub mod sqrt_3;
        pub mod sqrt_3_over_3;
        pub mod sqrt_5;
        pub mod sqrt_5_over_5;
        pub mod sqrt_pi;
        pub mod tau;
        pub mod two_over_pi;
        pub mod two_over_sqrt_pi;
    }
    pub mod conversion {
        pub mod clone;
        pub mod from_bits;
        pub mod from_digits;
        pub mod from_gaussian_integer;
        pub mod from_gaussian_rational;
        pub mod from_integer;
        pub mod from_natural;
        pub mod from_primitive_float;
        pub mod from_primitive_int;
        pub mod from_rational;
        pub mod gaussian_integer_from_float;
        pub mod gaussian_rational_from_float;
        pub mod integer_from_float;
        pub mod is_gaussian_integer;
        pub mod is_integer;
        pub mod is_real;
        pub mod mantissa_and_exponent;
        pub mod natural_from_float;
        pub mod primitive_float_from_float;
        pub mod primitive_int_from_float;
        pub mod rational_from_float;
        #[cfg(feature = "serde")]
        pub mod serde;
        pub mod string {
            pub mod format_float;
            pub mod from_sci_string;
            pub mod from_string;
            pub mod get_str;
            pub mod latex;
            pub mod strtofr;
            pub mod to_sci;
            pub mod to_string;
            pub mod typst;
        }
    }
    pub mod elliptic {
        pub mod agm;
    }
    pub mod exhaustive {
        pub mod exhaustive_finite_floats;
        pub mod exhaustive_floats;
        pub mod exhaustive_floats_with_precision;
        pub mod exhaustive_negative_finite_floats;
        pub mod exhaustive_non_negative_finite_floats;
        pub mod exhaustive_non_positive_finite_floats;
        pub mod exhaustive_nonzero_finite_floats;
        pub mod exhaustive_positive_finite_floats;
        pub mod exhaustive_positive_floats_with_precision;
        pub mod exhaustive_positive_floats_with_sci_exponent;
        pub mod exhaustive_positive_floats_with_sci_exponent_and_precision;
    }
    pub mod exponential {
        pub mod compound;
        pub mod exp;
        pub mod exp_x_minus_1;
        pub mod lambert_w0;
        pub mod lambert_w_minus_1;
        pub mod ln;
        pub mod ln_1_plus_x;
        pub mod log_base;
        pub mod log_base_10;
        pub mod log_base_10_1_plus_x;
        pub mod log_base_1_plus_x;
        pub mod log_base_2;
        pub mod log_base_2_1_plus_x;
        pub mod log_base_float_base;
        pub mod log_base_float_base_1_plus_x;
        pub mod log_base_power_of_2;
        pub mod log_base_power_of_2_1_plus_x;
        pub mod log_base_rational_base;
        pub mod log_base_rational_base_1_plus_x;
        pub mod log_base_rational_float_base;
        pub mod log_base_rational_rational_base;
        pub mod power_of_10;
        pub mod power_of_10_x_minus_1;
        pub mod power_of_2_of_float;
        pub mod power_of_2_x_minus_1;
        pub mod tree_t0;
        pub mod tree_t_minus_1;
        pub mod unsigned_pow_x_minus_1;
        pub mod wright_omega;
    }
    pub mod gamma {
        pub mod barnes_g;
        pub mod beta;
        pub mod digamma;
        pub mod digamma_zero;
        #[allow(clippy::module_inception)]
        pub mod gamma;
        pub mod gamma_extremum;
        pub mod generalized_pochhammer;
        pub mod ln_abs_beta;
        pub mod ln_abs_gamma;
        pub mod ln_beta;
        pub mod ln_gamma;
        pub mod pochhammer;
        pub mod polygamma;
        pub mod reciprocal_gamma;
        pub mod trigamma;
    }
    pub mod hyperbolic {
        pub mod acosh;
        pub mod acoth;
        pub mod acsch;
        pub mod asech;
        pub mod asinh;
        pub mod atanh;
        pub mod cosh;
        pub mod coth;
        pub mod csch;
        pub mod gudermannian;
        pub mod inverse_gudermannian;
        pub mod sech;
        pub mod sinh;
        pub mod sinh_cosh;
        pub mod tanh;
    }
    pub mod number_theory {
        pub mod factorial;
        pub mod falling_factorial;
    }
    pub mod random {
        pub mod exponential_random_floats;
        pub mod normal_random_floats;
        pub mod random_finite_floats;
        pub mod random_floats;
        pub mod random_negative_finite_floats;
        pub mod random_non_negative_finite_floats;
        pub mod random_non_positive_finite_floats;
        pub mod random_nonzero_finite_floats;
        pub mod random_positive_finite_floats;
        pub mod random_positive_floats_with_precision;
        pub mod striped_random_finite_floats;
        pub mod striped_random_floats;
        pub mod striped_random_negative_finite_floats;
        pub mod striped_random_non_negative_finite_floats;
        pub mod striped_random_non_positive_finite_floats;
        pub mod striped_random_nonzero_finite_floats;
        pub mod striped_random_positive_finite_floats;
        pub mod striped_random_positive_floats_with_precision;
        pub mod uniform_random_non_negative_floats_at_most_one;
        pub mod uniform_random_non_negative_floats_less_than_one;
    }
    pub mod trigonometric {
        pub mod acos;
        pub mod acot;
        pub mod acsc;
        pub mod asec;
        pub mod asin;
        pub mod atan;
        pub mod atan2;
        pub mod cos;
        pub mod cot;
        pub mod csc;
        pub mod sec;
        pub mod sin;
        pub mod sin_cos;
        pub mod tan;
    }
}
