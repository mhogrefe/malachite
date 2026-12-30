/*
    Copyright © 2026 Mikhail Hogrefe

    This file is part of Malachite.

    Malachite is free software: you can redistribute it and/or modify it under the terms of the
    GNU Lesser General Public License (LGPL) as published by the Free Software Foundation; either
    version 3 of the License, or (at your option) any later version. See
    <https://www.gnu.org/licenses/>.

    Shared declarations for the differential-testing oracle. Each mode lives in its own file and
    exposes one `run_*` entry point; `main.c` maps mode names to entry points. To add a mode, add
    a file with a `run_*` function, declare it here, and add a row to the table in `main.c`.
*/

#ifndef MALACHITE_ORACLE_H
#define MALACHITE_ORACLE_H

#include <flint/fmpzi.h>
#include <flint/flint.h>
#include <flint/arf.h>
#include <flint/fmpz.h>
#include <flint/fmpz_factor.h>
#include <flint/fmpz_mat.h>
#include <flint/fmpq_mat.h>
#include <flint/fmpq.h>
#include <flint/fmpq_poly.h>
#include <flint/fmpz_poly.h>

/* util.c */

/* Calls `handler` on each line of the file at `path`, passing 1-based line numbers. The handler
   may mutate the line in place. A nonzero handler result stops the iteration and is returned;
   an unopenable file returns 2. */
int for_each_line(const char * path, int (* handler)(char * line, int line_number));

/* Splits a line of the form `recv.method(arg1, arg2) = rest` in place: `pieces[0]` receives the
   receiver, `pieces[1..n_pieces]` the parenthesized arguments, and `*rest` the text after the
   closing parenthesis. Returns 0, without reporting an error, if the line does not contain
   `method` (which should include the leading dot and opening parenthesis, like ".mod_div(") or
   does not have exactly `n_pieces - 1` arguments. */
int split_method_call(char * line, const char * method, char ** pieces, int n_pieces,
                      char ** rest);

/* Parses a trailing ` = Some(x)` or ` = None`, returning 1 and filling `expected` in the `Some`
   case and returning 0 in the `None` case. The `Some` case mutates `rest` in place. */
int parse_option_fmpz(char * rest, fmpz_t expected);
int parse_option_ulong(const char * rest, ulong * expected);

/* Parses a polynomial as Malachite displays it, such as `x^2-3*x-3`, `-x+1`, or `0`: terms of
   the form `c*x^e`, with a coefficient of 1 and an exponent of 1 left out, and a sign between
   terms. Returns 1 on success and 0 if the text is not in that form. */
int fmpz_poly_set_str_malachite(fmpz_poly_t poly, const char * s);

/* The same for rational polynomials, whose coefficients may be written `a/b`, such as
   `1/2*x^2-x+2/3`. The coefficients must be in lowest terms, as Malachite prints them. */
int fmpq_poly_set_str_malachite(fmpq_poly_t poly, const char * s);

/* Splits, in place, a line in which a polynomial `P` is combined with a scalar `M` to give `R`.
   The shapes recognized are `(P).method(M) = R`, `(&(P)).method(M) = R`,
   `p := P; p.assign_method(M); p = R`, `(P) op M = R`, `&(P) op M = R`, and
   `p := P; p op= M; p = R`; pass NULL for `method`, `assign_method`, or `op` to skip those
   shapes. The in-place name is passed separately because it is not always derivable from the
   other (`mod_op` goes with `mod_assign`). Strips a trailing newline. Returns 1 and sets the
   three pointers on success, and 0 if the line has none of the shapes. */
int split_polynomial_scalar_line(char * line, const char * method, const char * assign_method,
                                 const char * op, char ** receiver, char ** arg, char ** result);

/* Parses a vector as Malachite displays it, such as `(1, -3, 5)` or `()`, returning a new
   vector of `*len` entries for the caller to free with `_fmpz_vec_clear`, or NULL (with `*len`
   set to 0) if the text is not exactly in that form. */
fmpz * fmpz_vec_set_str_malachite(slong * len, const char * s);

/* Prints a vector as Malachite displays it. */
void fmpz_vec_print_malachite(const fmpz * vec, slong len);

/* Splits, in place, a line in which a vector meets a scalar, in one of the shapes the vector
   demos print: `V.method(M) = R`, `(&V).method(M) = R`, or `v := V; v.assign_method(M); v = R`,
   where `V` and `R` are parenthesized vectors. Pass NULL for `method` or `assign_method` to skip
   those shapes. Strips a trailing newline. Returns 1 and sets the three pointers on success, with
   `*receiver` keeping its parentheses, and 0 if the line has none of the shapes. */
int split_vector_scalar_line(char * line, const char * method, const char * assign_method,
                             char ** receiver, char ** arg, char ** result);

/* Parses a matrix as Malachite displays it, such as `[1, -2; 3, 4]`, or `[]_{0,3}` for one with
   no elements, initializing `mat` to it. Returns 1 on success and 0, with `mat` still initialized,
   if the text is not exactly in that form. */
int fmpz_mat_init_set_str_malachite(fmpz_mat_t mat, const char * s);

/* Reads a rational matrix written by Malachite into `mat`, returning 0 if it is malformed. */
int fmpq_mat_init_set_str_malachite(fmpq_mat_t mat, const char * s);

/* Returns 0 if `checked` is positive, and otherwise reports that no line of the input had the
   shape the mode `name` looks for and returns 1. A mode skips lines it cannot parse, so without
   this check a change to a demo's output format would make every run pass vacuously. */
int require_some_lines(const char * name, long checked);

/* Mode entry points, one per file. `arg` is the input-file path, except for `sqrtmod_stress`,
   where it is the iteration count. */

/* primitive_root.c */
int run_n_primitive_root_prime(const char * arg);
int run_n_is_prime(const char * arg);
/* n_factor.c */
int run_n_factor(const char * arg);
int run_n_factor_pollard_brent_single(const char * arg);
int run_n_factor_SQUFOF(const char * arg);
int run_n_factor_ecm(const char * arg);
int oracle_n_factor_ecm(ulong * f, ulong curves, ulong B1, ulong B2, flint_rand_t state, ulong n);
/* fmpz_factor.c */
int run_fmpz_factor(const char * arg);
int run_n_ll_factor_rho(const char * arg);
int run_n_ll_factor_ecm(const char * arg);
int run_n_ll_factor_SQUFOF(const char * arg);
int run_fmpz_factor_trial(const char * arg);
int run_fmpz_factor_trial_range(const char * arg);
int run_fmpz_factor_pollard_brent_single(const char * arg);
int run_fmpz_factor_pollard_brent(const char * arg);
int run_fmpz_factor_refine(const char * arg);
int run_fmpz_factor_ecm(const char * arg);
int run_fmpz_factor_smooth(const char * arg);
/* fmpz_multiplicative.c */
int run_fmpz_euler_phi(const char * arg);
int run_fmpz_moebius_mu(const char * arg);
int run_fmpz_is_squarefree(const char * arg);
int run_fmpz_divisor_sigma(const char * arg);
/* arith_divisors_tau_squares.c */
int run_arith_divisors(const char * arg);
int run_arith_ramanujan_tau(const char * arg);
int run_arith_ramanujan_tau_series(const char * arg);
int run_arith_sum_of_squares(const char * arg);
int run_arith_sum_of_squares_vec(const char * arg);
/* gaussian_primality.c */
int run_fmpzi_is_prime(const char * arg);
int read_gaussian(fmpzi_t z, const char * s, size_t len);
int run_fmpzi_is_probabprime(const char * arg);
/* gaussian_factor.c */
int run_gaussian_factor(const char * arg);
/* discrete_log.c */
int run_mod_discrete_log(const char * arg);
/* qsieve.c */
int run_qsieve_parameters(const char * arg);
int run_qsieve_polynomials(const char * arg);
int run_qsieve_sieve(const char * arg);
int run_qsieve_relations(const char * arg);
int run_qsieve_factor(const char * arg);
/* ll_factor_ecm_fixed.c */
int oracle_n_ll_factor_ecm(nn_ptr factor, ulong nhi, ulong nlo, ulong curves, ulong B1, ulong B2,
                           flint_rand_t state);
/* factor_smooth_fixed.c */
int oracle__fmpz_factor_smooth(fmpz_factor_t factor, const fmpz_t n, slong bits, int proved,
                               int adaptive);
void oracle_fmpz_factor_no_trial(fmpz_factor_t factor, const fmpz_t n);
void oracle_fmpz_factor(fmpz_factor_t factor, const fmpz_t n);
int run_fmpz_is_probabprime(const char * arg);
int run_fmpz_is_strong_probabprime(const char * arg);
int run_fmpz_is_prime(const char * arg);
int run_fmpz_nextprime(const char * arg);
/* FLINT's ecpp_cornacchia, with its partial extended GCD replaced by the exact Euclidean loop of
   Cohen's Algorithm 1.5.3, which Malachite's cornacchia follows; see ecpp_disc.c. */
int oracle_ecpp_cornacchia(fmpz_t t, fmpz_t v, const fmpz_t n, slong D, const fmpz_t sqrtD);
int run_ecpp_verify(const char * arg);
int run_ecpp_verify_step(const char * arg);
int run_ecpp_cert_get_str(const char * arg);
int run_ecpp_cert_set_str(const char * arg);
int run_ecpp_prove(const char * arg);
int run_ecpp_cornacchia(const char * arg);
int run_ecpp_disc_table(const char * arg);
int run_ecpp_disc_cost_n(const char * arg);
int run_ecpp_disc_use_tower(const char * arg);
int run_ecpp_fixed_pi(const char * arg);
int run_ecpp_complex_exp(const char * arg);
int run_ecpp_eta(const char * arg);
int run_ecpp_j(const char * arg);
int run_ecpp_weber_value(const char * arg);
int run_ecpp_hilbert_class_poly(const char * arg);
int run_ecpp_class_poly_genus(const char * arg);
int run_ecpp_reduced_forms(const char * arg);
int run_ecpp_form_compose(const char * arg);
int run_ecpp_form_pow(const char * arg);
int run_ecpp_class_group_series(const char * arg);
int run_ecpp_tower_numerics(const char * arg);
/* ecpp_descent.c */
int run_ecpp_root_mod_p(const char * arg);
int run_ecpp_weber_to_j(const char * arg);
int run_ecpp_class_poly_tower(const char * arg);
/* ecpp_roots.c */
int run_ecpp_cbrt_mod(const char * arg);
int run_ecpp_root_radicals(const char * arg);
int run_ecpp_poly_root(const char * arg);
/* ecpp_curves.c */
int run_ecpp_curve_from_j(const char * arg);
int run_ecpp_random_point(const char * arg);
int run_ecpp_find_point(const char * arg);
int run_ecpp_class_poly_root(const char * arg);
int run_ecpp_realise(const char * arg);
/* ecpp_scan.c */
int run_ecpp_tune(const char * arg);
int run_ecpp_sqrt_mod_shared(const char * arg);
int run_ecpp_remainder_tree(const char * arg);
int run_ecpp_scan(const char * arg);
int run_fmpz_divisor_in_residue_class_lenstra(const char * arg);

/* sqrtmod.c */
int run_fmpz_sqrtmod(const char * arg);
int run_n_sqrtmod(const char * arg);
int run_sqrtmod_stress(const char * arg);

/* mod_divides.c */
int run_fmpz_mod_divides(const char * arg);
int run_fmpz_divides_mod_list(const char * arg);

/* crt.c */
int run_fmpz_CRT(const char * arg);
int run_fmpz_CRT_balanced(const char * arg);

/* multi_crt.c */
int run_fmpz_multi_CRT(const char * arg);
int run_fmpz_multi_CRT_balanced(const char * arg);

/* crt_comb.c */
int run_fmpz_multi_mod_ui(const char * arg);
int run_fmpz_multi_CRT_ui(const char * arg);
int run_fmpz_multi_CRT_ui_balanced(const char * arg);

/* rfac.c */
int run_fmpz_rfac(const char * arg);
int run_fmpz_ui_vec_prod(const char * arg);
int run__fmpz_vec_content_chained(const char * arg);
int run__fmpz_vec_lcm(const char * arg);
int arf_parse_base(const char * s, int log_base, arf_t x);
int arf_parse_exact(const char * s, arf_t x);
char * arf_split_receiver(char * line, char ** receiver);
int arf_for_each_line(const char * path, int (* handler)(char * line, int line_number));
int run_arf_classification(const char * arg);
int run_arf_set_fmpz(const char * arg);
int run_arf_set_d(const char * arg);
int run_arf_fmpq(const char * arg);
int run_arf_get_fmpz(const char * arg);
int run_arf_get_d(const char * arg);
int run_arf_mantissa(const char * arg);
int run_arf_string(const char * arg);
int run_arf_get(const char * arg);
int run_arf_set_round(const char * arg);
int run_arf_hex(const char * arg);
int run_arf_cmp(const char * arg);
int run_arf_cmp_total(const char * arg);
int run_arf_min_max(const char * arg);
int run_arf_arithmetic(const char * arg);
int run_arf_misc(const char * arg);
int run_arf_misc_rational(const char * arg);
int run_arf_agm(const char * arg);
int run_arf_atrig(const char * arg);
int run_arf_beta(const char * arg);
int run_arf_exponential(const char * arg);
int run_arf_gamma(const char * arg);
int run_arf_hyp(const char * arg);
int run_arf_ihyp(const char * arg);
int run_arf_qroot(const char * arg);
int run_arf_qfused(const char * arg);
int run_arf_pow(const char * arg);
int run_arf_trig(const char * arg);
int run_arf_logarithm(const char * arg);
int run_arf_logarithm_general(const char * arg);
int run_arf_string_general(const char * arg);
int run_mag_set_ui(const char * arg);
int run_mag_set_ui_lower(const char * arg);
int run_mag_set_fmpz(const char * arg);
int run_mag_get_fmpz(const char * arg);
int run_mag_cmp(const char * arg);
int run_mag_mul(const char * arg);
int run_mag_mul_ui(const char * arg);
int run_mag_fast_addmul(const char * arg);
int run_mag_div_ui(const char * arg);
int run_mag_sqrt(const char * arg);

/* xgcd_partial.c */
int run_fmpz_xgcd_partial(const char * arg);

/* height.c */
int run_fmpq_height(const char * arg);
int run_fmpq_height_bits(const char * arg);

/* fmpq_gcd.c */
int run_fmpq_gcd(const char * arg);
int run_fmpq_gcd_cofactors(const char * arg);

/* fmpq_enumeration.c */
int run_fmpq_farey_neighbors(const char * arg);
int run_arith_bell_number(const char * arg);
int run_arith_landau_function_vec(const char * arg);
int run_arith_stirling_matrix_1(const char * arg);
int run_arith_stirling_matrix_1u(const char * arg);
int run_arith_stirling_matrix_2(const char * arg);
int run_arith_stirling_number_1(const char * arg);
int run_arith_stirling_number_1_vec(const char * arg);
int run_arith_stirling_number_1u(const char * arg);
int run_arith_stirling_number_1u_vec(const char * arg);
int run_arith_stirling_number_2(const char * arg);
int run_arith_stirling_number_2_vec(const char * arg);
int run_arith_bell_number_vec(const char * arg);
int run_arith_bernoulli_number(const char * arg);
int run_arith_bernoulli_number_vec(const char * arg);
int run_arith_bernoulli_number_denom(const char * arg);
int run_arith_bernoulli_polynomial(const char * arg);
int run_arith_euler_number(const char * arg);
int run_arith_euler_number_vec(const char * arg);
int run_arith_euler_polynomial(const char * arg);
int run_fmpq_dedekind_sum(const char * arg);
int run_fmpq_harmonic(const char * arg);
int run_fmpq_next_minimal(const char * arg);
int run_fmpq_next_signed_minimal(const char * arg);

/* fmpq_reconstruct.c */
int run_fmpq_reconstruct(const char * arg);
int run_fmpq_reconstruct_2(const char * arg);

/* fmpz_poly_smod.c */
int run_fmpz_poly_scalar_smod_fmpz(const char * arg);

/* fmpz_poly_mod.c */
int run_fmpz_poly_scalar_mod_fmpz(const char * arg);
int run_fmpz_poly_get_nmod_poly(const char * arg);
int run_fmpz_mod_poly_set_fmpz_poly(const char * arg);

/* fmpz_poly_evaluate.c */
int run_fmpz_poly_evaluate_fmpz(const char * arg);
int run_fmpz_poly_evaluate_horner_fmpz(const char * arg);
int run_fmpz_poly_evaluate_divconquer_fmpz(const char * arg);
int run_fmpz_poly_evaluate_fmpq(const char * arg);
int run_fmpz_poly_evaluate_horner_fmpq(const char * arg);
int run_fmpz_poly_evaluate_divconquer_fmpq(const char * arg);
int run_fmpq_poly_evaluate_fmpq(const char * arg);
int run_fmpq_poly_evaluate_fmpz(const char * arg);
int run_fmpz_mod_poly_evaluate_fmpz(const char * arg);
int run_fmpz_poly_evaluate_mod(const char * arg);

/* fmpq_poly_add.c */
int run_fmpq_poly_add(const char * arg);
int run_fmpq_poly_sub(const char * arg);

/* fmpz_poly_add_series.c */
int run_fmpz_poly_add_series(const char * arg);
int run_fmpz_poly_sub_series(const char * arg);

/* fmpq_poly_add_series.c */
int run_fmpq_poly_add_series(const char * arg);
int run_fmpq_poly_sub_series(const char * arg);

/* fmpz_poly_bit_pack.c */
int run_fmpz_poly_bit_pack(const char * arg);

/* fmpz_poly_bit_unpack.c */
int run_fmpz_poly_bit_unpack(const char * arg);
int run_fmpz_poly_bit_unpack_unsigned(const char * arg);

/* fmpz_poly_mul.c */
int run_fmpz_poly_mul(const char * arg);
int run_fmpz_poly_mullow(const char * arg);
int run_fmpz_poly_mulmid(const char * arg);

/* fmpz_poly_series.c */
int run_fmpz_poly_inv_series(const char * arg);
int run_fmpz_poly_div_series(const char * arg);

/* fmpq_poly_divrem.c */
int run_fmpq_poly_divrem(const char * arg);
int run_fmpq_poly_divides(const char * arg);
int run_fmpq_poly_remove(const char * arg);
int run_fmpq_poly_inv_series(const char * arg);
int run_fmpq_poly_div_series(const char * arg);
int run_fmpz_poly_sqr(const char * arg);
int run_fmpz_poly_sqrlow(const char * arg);

/* fmpz_poly_mul_slices.c */
int run__fmpz_poly_mul_classical(const char * arg);
int run__fmpz_poly_mul(const char * arg);
int run__fmpz_poly_mullow_classical(const char * arg);
int run__fmpz_poly_mullow(const char * arg);
int run__fmpz_poly_mulhigh_classical(const char * arg);
int run__fmpz_poly_mulmid_classical(const char * arg);
int run__fmpz_poly_mulmid(const char * arg);
int run__fmpz_poly_sqr_classical(const char * arg);
int run__fmpz_poly_sqr(const char * arg);
int run__fmpz_poly_sqrlow_classical(const char * arg);
int run__fmpz_poly_sqrlow(const char * arg);
int run__fmpz_poly_mul_karatsuba(const char * arg);
int run__fmpz_poly_mullow_karatsuba(const char * arg);
int run__fmpz_poly_mullow_karatsuba_n(const char * arg);
int run__fmpz_poly_mulhigh_karatsuba_n(const char * arg);
int run__fmpz_poly_mulhigh(const char * arg);
int run__fmpz_poly_sqr_karatsuba(const char * arg);
int run__fmpz_poly_sqrlow_karatsuba(const char * arg);
int run__fmpz_poly_sqrlow_karatsuba_n(const char * arg);
int run__fmpz_poly_mul_KS(const char * arg);
int run__fmpz_poly_mullow_KS(const char * arg);
int run__fmpz_poly_mulmid_KS(const char * arg);
int run__fmpz_poly_sqr_KS(const char * arg);
int run__fmpz_poly_sqrlow_KS(const char * arg);
int run__fmpz_poly_mul_mid_default_mpn_ctx(const char * arg);
int run__fmpz_poly_mul_SS(const char * arg);
int run__fmpz_poly_mullow_SS(const char * arg);
int run__fmpz_poly_mulmid_SS(const char * arg);
int run__fmpz_poly_sqr_SS(const char * arg);
int run__fmpz_poly_sqrlow_SS(const char * arg);

/* fft.c */
int run_mpn_addmod_2expp1_1(const char * arg);
int run_flint_mpn_sumdiff_n(const char * arg);
int run_mpn_normmod_2expp1(const char * arg);
int run_mpn_negmod_2expp1(const char * arg);
int run_mpn_mul_2expmod_2expp1(const char * arg);
int run_mpn_div_2expmod_2expp1(const char * arg);
int run_fft_adjust(const char * arg);
int run_fft_adjust_sqrt2(const char * arg);
int run_butterfly_lshB(const char * arg);
int run_butterfly_rshB(const char * arg);
int run_fft_butterfly(const char * arg);
int run_ifft_butterfly(const char * arg);
int run_fft_radix2(const char * arg);
int run_ifft_radix2(const char * arg);
int run_fft_truncate1(const char * arg);
int run_fft_truncate(const char * arg);
int run_ifft_truncate1(const char * arg);
int run_ifft_truncate(const char * arg);
int run_fft_butterfly_sqrt2(const char * arg);
int run_ifft_butterfly_sqrt2(const char * arg);
int run_fft_truncate_sqrt2(const char * arg);
int run_ifft_truncate_sqrt2(const char * arg);
int run_fft_negacyclic(const char * arg);
int run_ifft_negacyclic(const char * arg);
int run_fft_butterfly_twiddle(const char * arg);
int run_ifft_butterfly_twiddle(const char * arg);
int run_fft_radix2_twiddle(const char * arg);
int run_ifft_radix2_twiddle(const char * arg);
int run_fft_truncate1_twiddle(const char * arg);
int run_ifft_truncate1_twiddle(const char * arg);
int run_fft_mfa_truncate_sqrt2_outer(const char * arg);
int run_ifft_mfa_truncate_sqrt2_outer(const char * arg);
int run_fft_mfa_truncate_sqrt2_inner(const char * arg);
int run_flint_mpn_mulmod_2expp1_basecase(const char * arg);
int run_fft_naive_convolution_1(const char * arg);
int run__fft_mulmod_2expp1(const char * arg);
int run_fft_mulmod_2expp1(const char * arg);
int run_fft_adjust_limbs(const char * arg);
int run_fft_split_limbs(const char * arg);
int run_fft_split_bits(const char * arg);
int run_fft_combine_limbs(const char * arg);
int run_fft_combine_bits(const char * arg);
int run_fft_convolution(const char * arg);
int run__fmpz_vec_get_fft(const char * arg);
int run__fmpz_vec_set_fft(const char * arg);

/* fmpz_vec_smod.c */
int run__fmpz_vec_scalar_smod_fmpz(const char * arg);

/* fmpz_vec_multi_crt.c */
int run__fmpz_vec_multi_CRT_ui(const char * arg);

/* fmpq_poly_taylor_shift.c */
int run_fmpq_poly_taylor_shift(const char * arg);

/* mod_power_of_2_taylor_shift.c */
int run_mod_power_of_2_taylor_shift(const char * arg);

/* mod_taylor_shift.c */
int run_mod_taylor_shift(const char * arg);

/* fmpq_poly_compose.c */
int run_fmpq_poly_compose(const char * arg);

/* mod_compose.c */
int run_mod_compose(const char * arg);

/* mod_power_of_2_compose.c */
int run_mod_power_of_2_compose(const char * arg);

/* mod_div_series.c */
int run_mod_div_series(const char * arg);
int run_mod_power_of_2_div_series(const char * arg);

/* fmpz_poly_divrem.c */
int run_fmpz_poly_divrem(const char * arg);
int run_fmpz_poly_divexact(const char * arg);
int run_fmpz_poly_remove(const char * arg);
int run_fmpz_poly_div_root(const char * arg);

/* pseudo_div_rem.c */
int run_fmpz_poly_pseudo_divrem(const char * arg);

/* mod_div_exact.c */
int run_mod_div_exact(const char * arg);
int run_mod_power_of_2_div_exact(const char * arg);

/* mod_remove_power.c */
int run_mod_remove_power(const char * arg);
int run_mod_power_of_2_remove_power(const char * arg);
int run_mod_div_root(const char * arg);
int run_mod_power_of_2_div_root(const char * arg);

/* mod_div_rem.c */
int run_mod_div_rem(const char * arg);
int run_mod_power_of_2_div_rem(const char * arg);

/* mod_compose_mod_polynomial.c */
int run_mod_compose_mod_polynomial(const char * arg);
int run_mod_power_of_2_compose_mod_polynomial(const char * arg);

/* revert_series.c */
int run_mod_revert_series(const char * arg);
int run_mod_power_of_2_revert_series(const char * arg);
int run_fmpz_poly_revert_series(const char * arg);
int run_fmpq_poly_revert_series(const char * arg);

/* mod_mul_mod_polynomial.c */
int run_mod_mul_mod_polynomial(const char * arg);
int run_mod_power_of_2_mul_mod_polynomial(const char * arg);

/* mod_pow_mod_polynomial.c */
int run_mod_pow_mod_polynomial(const char * arg);
int run_mod_power_of_2_pow_mod_polynomial(const char * arg);

/* mod_inverse_series.c */
int run_mod_inverse_series(const char * arg);
int run_mod_power_of_2_inverse_series(const char * arg);

/* mod_compose_series.c */
int run_mod_compose_series(const char * arg);

/* mod_power_of_2_compose_series.c */
int run_mod_power_of_2_compose_series(const char * arg);

/* fmpz_poly_compose.c */
int run_fmpz_poly_compose(const char * arg);

/* fmpz_poly_compose_series.c */
int run_fmpz_poly_compose_series(const char * arg);

/* fmpq_poly_compose_series.c */
int run_fmpq_poly_compose_series(const char * arg);

/* fmpz_poly_taylor_shift.c */
int run_fmpz_poly_taylor_shift(const char * arg);

/* fmpz_mod_vec_scalar_div.c */
int run__fmpz_mod_vec_scalar_div_fmpz_mod(const char * arg);

/* nmod_vec_invert.c */
int run__nmod_vec_invert(const char * arg);

/* matrix_mul.c */
int run_fmpz_mat_mul(const char * arg);
int run_nmod_mat_mul(const char * arg);
int run_nmod_mat_howell_form(const char * arg);
int run_nmod_mat_strong_echelon_form(const char * arg);
int run_fmpz_mod_mat_howell_form(const char * arg);
int run_fmpz_mod_mat_strong_echelon_form(const char * arg);

/* lu.c */
int run_nmod_mat_lu(const char * arg);
int run_nmod_mat_rank(const char * arg);
int run_nmod_mat_det(const char * arg);

/* solve.c */
int run_nmod_mat_can_solve(const char * arg);
int run_nmod_mat_can_solve_vec(const char * arg);
int run_nmod_mat_inv(const char * arg);

/* rref.c */
int run_nmod_mat_rref(const char * arg);
int run_nmod_mat_nullspace(const char * arg);
int run_nmod_mat_left_nullspace(const char * arg);

/* fmpz_mod_mat_linalg.c */
int run_fmpz_mod_mat_solve_tril(const char * arg);
int run_fmpz_mod_mat_solve_triu(const char * arg);
int run_fmpz_mod_mat_lu(const char * arg);
int run_fmpz_mod_mat_rank(const char * arg);
int run_fmpz_mod_mat_det(const char * arg);
int run_fmpz_mod_mat_can_solve(const char * arg);
int run_fmpz_mod_mat_can_solve_vec(const char * arg);
int run_fmpz_mod_mat_inv(const char * arg);
int run_fmpz_mod_mat_rref(const char * arg);
int run_fmpz_mod_mat_nullspace(const char * arg);
int run_fmpz_mat_det_bound(const char * arg);
int run_fmpz_mat_det_bound_submatrix(const char * arg);
int run_fmpz_mat_solve_bound(const char * arg);
int run_fmpz_mat_fflu(const char * arg);
int run_fmpz_mat_det_bareiss(const char * arg);
int run_fmpz_mat_det_cofactor(const char * arg);
int run_fmpz_mat_is_in_rref_with_rank(const char * arg);
int run_fmpz_mat_solve_fflu(const char * arg);
int run_fmpz_mat_solve_cramer(const char * arg);
int run_fmpz_mat_solve_fflu_precomp(const char * arg);
int run_fmpz_mat_solve(const char * arg);
int run_fmpz_mat_rref(const char * arg);
int run_fmpz_mat_rref_fflu(const char * arg);
int run_fmpz_mat_rref_mul(const char * arg);
int run_fmpz_mat_rank(const char * arg);
int run_fmpz_mat_rank_small_inplace(const char * arg);
int run_fmpz_mat_nullspace(const char * arg);

/* fmpz_mat_hnf.c */
int run_fmpz_mat_hnf(const char * arg);
int run_fmpz_mat_hnf_classical(const char * arg);
int run_fmpz_mat_hnf_xgcd(const char * arg);
int run_fmpz_mat_hnf_minors(const char * arg);
int run_fmpz_mat_hnf_pernet_stein(const char * arg);
int run_fmpz_mat_hnf_modular(const char * arg);
int run_fmpz_mat_hnf_modular_eldiv(const char * arg);
int run_fmpz_mat_hnf_transform(const char * arg);
int run_fmpz_mat_hnf_minors_transform(const char * arg);
int run_fmpz_mat_hnf_transform_naive(const char * arg);
int run_fmpz_mat_is_in_hnf(const char * arg);
int run_fmpz_xgcd(const char * arg);

/* fmpz_mat_snf.c */
int run_fmpz_mat_snf(const char * arg);
int run_fmpz_mat_snf_diagonal(const char * arg);
int run_fmpz_mat_snf_iterative_hermite(const char * arg);
int run_fmpz_mat_snf_kannan_bachem(const char * arg);
int run_fmpz_mat_snf_iliopoulos(const char * arg);
int run_fmpz_mat_snf_transform(const char * arg);
int run_fmpz_mat_is_in_snf(const char * arg);
int run_fmpz_mat_elementary_divisors(const char * arg);
int run_fmpz_xgcd_canonical_bezout(const char * arg);
int run_fmpq_mat_rref(const char * arg);
int run_fmpq_mat_rref_classical(const char * arg);
int run_fmpq_mat_rref_fraction_free(const char * arg);
int run_fmpq_mat_rank_via_rref(const char * arg);
int run_fmpz_mat_det(const char * arg);
int run_fmpz_mat_det_modular(const char * arg);
int run_fmpz_mat_det_modular_accelerated(const char * arg);
int run_fmpz_mat_det_divisor(const char * arg);
int run_fmpq_mat_det(const char * arg);
int run_fmpz_mat_permanent(const char * arg);
int run_fmpq_mat_permanent(const char * arg);
int run_fmpz_mat_det_sign(const char * arg);
int run_fmpq_mat_det_sign(const char * arg);
int run_fmpz_mod_mat_det_power_of_2(const char * arg);
int run_fmpz_mat_permanent_power_of_2(const char * arg);
int run_fmpz_mat_permanent_mod(const char * arg);
int run_fmpz_mat_similarity(const char * arg);
int run_fmpz_mat_charpoly(const char * arg);
int run_fmpz_mat_charpoly_bound(const char * arg);
int run_fmpq_mat_charpoly(const char * arg);
int run_fmpz_mod_mat_charpoly_power_of_2(const char * arg);
int run_fmpz_mod_mat_charpoly(const char * arg);
int run_fmpz_mat_minpoly(const char * arg);
int run_fmpz_mat_col_partition(const char * arg);
int run_fmpz_mat_solve_dixon(const char * arg);
int run_fmpz_mat_gram(const char * arg);
int run_fmpz_mat_lll_original(const char * arg);
int run_fmpz_mat_lll_storjohann(const char * arg);
int run_fmpz_lll_storjohann_ulll(const char * arg);
int run_fmpz_lll(const char * arg);
int run_fmpz_lll_transform(const char * arg);
int run_fmpz_lll_is_reduced(const char * arg);
int run_fmpz_lll_is_reduced_d(const char * arg);
int run_fmpz_lll_is_reduced_mpfr(const char * arg);
int run_fmpz_lll_with_removal(const char * arg);
int run_fmpz_lll_with_removal_transform(const char * arg);
int run_fmpz_mat_is_reduced_with_removal(const char * arg);
int run_fmpz_mat_hadamard(const char * arg);
int run_fmpz_mat_is_hadamard(const char * arg);
int run_fmpz_mat_col_partition_checked(const char * arg);
int run_fmpq_mat_minpoly(const char * arg);
int run_fmpz_mod_mat_minpoly(const char * arg);
int run_fmpq_mat_similarity(const char * arg);
int run_nmod_mat_similarity(const char * arg);
int run_fmpz_mod_mat_similarity(const char * arg);
int run_fmpz_mod_mat_similarity_power_of_2(const char * arg);
int run_fmpq_mat_solve_fraction_free(const char * arg);
int run_fmpq_mat_solve_dixon(const char * arg);
int run_fmpq_mat_solve_multi_mod(const char * arg);
int run_fmpq_mat_solve(const char * arg);
int run_fmpq_mat_can_solve_fraction_free(const char * arg);
int run_fmpq_mat_can_solve_multi_mod(const char * arg);
int run_fmpq_mat_can_solve_dixon(const char * arg);
int run_fmpq_mat_can_solve(const char * arg);
int run_fmpq_mat_solve_or_can_solve(const char * arg);
int run_fmpq_mat_inv(const char * arg);
int run_fmpz_mat_solve_dixon_den(const char * arg);
int run_fmpz_mat_solve_multi_mod_den(const char * arg);
int run_fmpz_mat_can_solve_fflu(const char * arg);
int run_fmpz_mat_can_solve_multi_mod_den(const char * arg);
int run_fmpz_mat_can_solve(const char * arg);
int run_fmpz_mat_inv(const char * arg);
int run_fmpz_mat_rref_upper_certify_lu_mod_p(const char * arg);
int run_fmpq_mat_set_fmpz_mat_mod_fmpz(const char * arg);

/* multipoint.c */
int run_mod_evaluate_many(const char * arg);
int run_mod_power_of_2_evaluate_many(const char * arg);
int run_mod_from_roots(const char * arg);
int run_from_roots(const char * arg);

/* gcd.c */
int run_mod_gcd(const char * arg);
int run_mod_power_of_2_gcd(const char * arg);
int run_polynomial_gcd(const char * arg);
int run_rational_polynomial_gcd(const char * arg);

#endif
