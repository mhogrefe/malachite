/*
    Copyright © 2026 Mikhail Hogrefe

    This file is part of Malachite.

    Malachite is free software: you can redistribute it and/or modify it under the terms of the GNU
    Lesser General Public License (LGPL) as published by the Free Software Foundation; either
    version 3 of the License, or (at your option) any later version. See
    <https://www.gnu.org/licenses/>.

    Oracles for Malachite's minimal polynomials of `IntegerMatrix`es, `NaturalMatrix`es, and
    `RationalMatrix`es, and of `UnsignedMatrix`es and `NaturalMatrix`es modulo a prime. The demos
    print `A.minimal_polynomial() = p` or `A.mod_minimal_polynomial(m) = p`, with `(&A)` for A and
    possibly `&m` for m in the `_ref` demos.

    The `fmpz_mat_minpoly` mode does not trust FLINT's `fmpz_mat_minpoly`, whose coefficient bound
    in `fmpz_mat/minpoly_modular.c` (FLINT 3.6.0 and 3.7.0-dev) can be too small: for the 2 by 2
    matrix with 2^100 in its upper left corner and zeros elsewhere it returns
    x^2+3985729650688*x. Instead it checks the definition of the minimal polynomial: p must be
    monic, p(A) must be zero, and for every irreducible factor q of p (from `fmpz_poly_factor`),
    (p / q)(A) must be nonzero. It also computes `fmpz_mat_minpoly`, and requires p to equal it
    unless FLINT's polynomial does not annihilate A.

    The `fmpq_mat_minpoly` mode writes A as N / d with N an integer matrix, so that p is the
    minimal polynomial of A exactly when d^m p(x / d), where m is the degree of p, is that of N,
    and checks the latter as above; it also requires p to equal `fmpq_mat_minpoly`, which uses the
    same integer code, unless FLINT's polynomial does not annihilate A.

    The `fmpz_mod_mat_minpoly` mode requires p to equal `fmpz_mod_mat_minpoly` modulo m, which uses
    the generic Krylov method of `gr_mat_minpoly_field`, and, when m fits in a word, also
    `nmod_mat_minpoly`.

    Matrices are read by fmpz_mat_init_set_str_malachite and polynomials by
    fmpz_poly_set_str_malachite in util.c. Any other nonempty line is an error, and so is an input
    with no lines at all.
*/

#include <stdio.h>
#include <stdlib.h>
#include <string.h>

#include <flint/fmpz.h>
#include <flint/fmpz_mat.h>
#include <flint/fmpz_poly.h>
#include <flint/fmpz_poly_factor.h>
#include <flint/fmpz_mod.h>
#include <flint/fmpz_mod_mat.h>
#include <flint/fmpz_mod_poly.h>
#include <flint/nmod_mat.h>
#include <flint/nmod_poly.h>
#include <flint/fmpq.h>
#include <flint/fmpq_mat.h>
#include <flint/fmpq_poly.h>

#include "oracle.h"

static long checked;
static const char * current_name;
static int rational_mode;
static int mod_mode;

static int
error(const char * message, int line_number)
{
    flint_printf("error in %s test, line %d: %s\n", current_name, line_number, message);
    return 1;
}

/* Whether f(A) is the zero matrix, by Horner's rule. */
static int
annihilates(const fmpz_poly_t f, const fmpz_mat_t a)
{
    slong n = fmpz_mat_nrows(a);
    slong len = fmpz_poly_length(f);
    if (len == 0)
    {
        return 1;
    }
    fmpz_mat_t m, t;
    fmpz_mat_init(m, n, n);
    fmpz_mat_init(t, n, n);
    for (slong i = len - 1; i >= 0; i--)
    {
        fmpz_mat_mul(t, m, a);
        fmpz_mat_swap(t, m);
        for (slong j = 0; j < n; j++)
        {
            fmpz_add(fmpz_mat_entry(m, j, j), fmpz_mat_entry(m, j, j), f->coeffs + i);
        }
    }
    int result = fmpz_mat_is_zero(m);
    fmpz_mat_clear(m);
    fmpz_mat_clear(t);
    return result;
}

/* Whether p is the minimal polynomial of A: monic, p(A) = 0, and (p / q)(A) != 0 for every
   irreducible factor q of p. */
static const char *
check_minimal(const fmpz_poly_t p, const fmpz_mat_t a)
{
    if (fmpz_poly_length(p) == 0 || !fmpz_is_one(fmpz_poly_lead(p)))
    {
        return "the polynomial is not monic";
    }
    if (!annihilates(p, a))
    {
        return "the polynomial does not annihilate the matrix";
    }
    const char * message = NULL;
    fmpz_poly_factor_t fac;
    fmpz_poly_factor_init(fac);
    fmpz_poly_factor(fac, p);
    fmpz_poly_t q;
    fmpz_poly_init(q);
    for (slong i = 0; i < fac->num && message == NULL; i++)
    {
        fmpz_poly_divexact(q, p, fac->p + i);
        if (annihilates(q, a))
        {
            message = "a proper factor of the polynomial annihilates the matrix";
        }
    }
    fmpz_poly_clear(q);
    fmpz_poly_factor_clear(fac);
    return message;
}

/* Sets q to d^m p(x / d), where m is the degree of p, returning 0 if a coefficient is not an
   integer. */
static int
scale_to_integer(fmpz_poly_t q, const fmpq_poly_t p, const fmpz_t d)
{
    slong len = fmpq_poly_length(p);
    fmpz_poly_zero(q);
    fmpq_t c;
    fmpz_t power;
    fmpq_init(c);
    fmpz_init(power);
    int ok = 1;
    for (slong k = 0; k < len && ok; k++)
    {
        fmpq_poly_get_coeff_fmpq(c, p, k);
        fmpz_pow_ui(power, d, len - 1 - k);
        fmpq_mul_fmpz(c, c, power);
        if (!fmpz_is_one(fmpq_denref(c)))
        {
            ok = 0;
        }
        else
        {
            fmpz_poly_set_coeff_fmpz(q, k, fmpq_numref(c));
        }
    }
    fmpq_clear(c);
    fmpz_clear(power);
    return ok;
}

static int
check_rational(const char * input, const char * output, int line_number)
{
    fmpq_mat_t a;
    if (!fmpq_mat_init_set_str_malachite(a, input))
    {
        return error("unreadable input", line_number);
    }
    int result = 0;
    fmpq_poly_t expected, actual;
    fmpq_poly_init(expected);
    fmpq_poly_init(actual);
    fmpz_mat_t num;
    fmpz_mat_init(num, fmpq_mat_nrows(a), fmpq_mat_ncols(a));
    fmpz_t d;
    fmpz_init(d);
    fmpz_poly_t q;
    fmpz_poly_init(q);
    if (fmpq_mat_nrows(a) != fmpq_mat_ncols(a))
    {
        result = error("the input is not square", line_number);
    }
    else if (!fmpq_poly_set_str_malachite(expected, output))
    {
        result = error("unreadable result", line_number);
    }
    else
    {
        fmpq_mat_get_fmpz_mat_matwise(num, d, a);
        const char * message = NULL;
        if (!scale_to_integer(q, expected, d))
        {
            message = "the polynomial is not that of an integer matrix scaled by d";
        }
        else
        {
            message = check_minimal(q, num);
        }
        if (message != NULL)
        {
            result = error(message, line_number);
        }
        else
        {
            fmpq_mat_minpoly(actual, a);
            if (!fmpq_poly_equal(actual, expected) && scale_to_integer(q, actual, d)
                && annihilates(q, num))
            {
                result = error("the minimal polynomials differ", line_number);
            }
        }
    }
    fmpz_poly_clear(q);
    fmpz_clear(d);
    fmpz_mat_clear(num);
    fmpq_poly_clear(expected);
    fmpq_poly_clear(actual);
    fmpq_mat_clear(a);
    return result;
}

/* Checks `input.mod_minimal_polynomial(m) = p`, where `rest` is `m) = p`, possibly with `&m`. */
static int
check_modular(const char * input, char * rest, int line_number)
{
    char * close = strstr(rest, ") = ");
    if (close == NULL)
    {
        return error("unrecognized line", line_number);
    }
    *close = '\0';
    const char * output = close + 4;
    if (rest[0] == '&')
    {
        rest++;
    }
    fmpz_t m;
    fmpz_init(m);
    if (fmpz_set_str(m, rest, 10) != 0 || fmpz_cmp_ui(m, 2) < 0)
    {
        fmpz_clear(m);
        return error("unreadable modulus", line_number);
    }
    fmpz_mat_t a;
    if (!fmpz_mat_init_set_str_malachite(a, input))
    {
        fmpz_clear(m);
        return error("unreadable input", line_number);
    }
    int result = 0;
    fmpz_poly_t expected, actual;
    fmpz_poly_init(expected);
    fmpz_poly_init(actual);
    if (fmpz_mat_nrows(a) != fmpz_mat_ncols(a))
    {
        result = error("the input is not square", line_number);
    }
    else if (!fmpz_poly_set_str_malachite(expected, output))
    {
        result = error("unreadable result", line_number);
    }
    else
    {
        fmpz_mod_ctx_t ctx;
        fmpz_mod_ctx_init(ctx, m);
        fmpz_mod_mat_t am;
        fmpz_mod_mat_init(am, fmpz_mat_nrows(a), fmpz_mat_ncols(a), ctx);
        fmpz_mod_mat_set_fmpz_mat(am, a, ctx);
        fmpz_mod_poly_t p;
        fmpz_mod_poly_init(p, ctx);
        fmpz_mod_mat_minpoly(p, am, ctx);
        fmpz_mod_poly_get_fmpz_poly(actual, p, ctx);
        if (!fmpz_poly_equal(actual, expected))
        {
            result = error("the minimal polynomial differs from fmpz_mod_mat_minpoly", line_number);
        }
        else if (fmpz_abs_fits_ui(m))
        {
            nmod_mat_t an;
            nmod_mat_init(an, fmpz_mat_nrows(a), fmpz_mat_ncols(a), fmpz_get_ui(m));
            fmpz_mat_get_nmod_mat(an, a);
            nmod_poly_t pn;
            nmod_poly_init(pn, fmpz_get_ui(m));
            nmod_mat_minpoly(pn, an);
            fmpz_poly_zero(actual);
            for (slong i = 0; i < nmod_poly_length(pn); i++)
            {
                fmpz_poly_set_coeff_ui(actual, i, nmod_poly_get_coeff_ui(pn, i));
            }
            if (!fmpz_poly_equal(actual, expected))
            {
                result = error("the minimal polynomial differs from nmod_mat_minpoly",
                               line_number);
            }
            nmod_poly_clear(pn);
            nmod_mat_clear(an);
        }
        fmpz_mod_poly_clear(p, ctx);
        fmpz_mod_mat_clear(am, ctx);
        fmpz_mod_ctx_clear(ctx);
    }
    fmpz_poly_clear(expected);
    fmpz_poly_clear(actual);
    fmpz_mat_clear(a);
    fmpz_clear(m);
    return result;
}

static int
check_line(char * line, int line_number)
{
    line[strcspn(line, "\r\n")] = '\0';
    if (line[0] == '\0')
    {
        return 0;
    }
    const char * method = mod_mode ? ".mod_minimal_polynomial(" : ".minimal_polynomial() = ";
    char * at = strstr(line, method);
    if (at == NULL)
    {
        return error("unrecognized line", line_number);
    }
    *at = '\0';
    char * rest = at + strlen(method);
    checked++;
    /* The `_ref` demos print `(&A)` in place of `A`. */
    size_t input_len = strlen(line);
    if (strncmp(line, "(&", 2) == 0 && input_len > 2 && line[input_len - 1] == ')')
    {
        line[input_len - 1] = '\0';
        line += 2;
    }
    if (rational_mode)
    {
        return check_rational(line, rest, line_number);
    }
    if (mod_mode)
    {
        return check_modular(line, rest, line_number);
    }
    fmpz_mat_t a;
    if (!fmpz_mat_init_set_str_malachite(a, line))
    {
        return error("unreadable input", line_number);
    }
    int result = 0;
    if (fmpz_mat_nrows(a) != fmpz_mat_ncols(a))
    {
        result = error("the input is not square", line_number);
    }
    else
    {
        fmpz_poly_t expected, actual;
        fmpz_poly_init(expected);
        fmpz_poly_init(actual);
        if (!fmpz_poly_set_str_malachite(expected, rest))
        {
            result = error("unreadable result", line_number);
        }
        else
        {
            const char * message = check_minimal(expected, a);
            if (message != NULL)
            {
                result = error(message, line_number);
            }
            else
            {
                fmpz_mat_minpoly(actual, a);
                if (!fmpz_poly_equal(actual, expected) && annihilates(actual, a))
                {
                    result = error("the minimal polynomials differ", line_number);
                }
            }
        }
        fmpz_poly_clear(expected);
        fmpz_poly_clear(actual);
    }
    fmpz_mat_clear(a);
    return result;
}

static int
run(const char * arg, const char * name, int rational, int mod)
{
    checked = 0;
    current_name = name;
    rational_mode = rational;
    mod_mode = mod;
    int result = for_each_line(arg, check_line);
    return result != 0 ? result : require_some_lines(current_name, checked);
}

int
run_fmpz_mat_minpoly(const char * arg)
{
    return run(arg, "fmpz_mat_minpoly", 0, 0);
}

int
run_fmpq_mat_minpoly(const char * arg)
{
    return run(arg, "fmpq_mat_minpoly", 1, 0);
}

int
run_fmpz_mod_mat_minpoly(const char * arg)
{
    return run(arg, "fmpz_mod_mat_minpoly", 0, 1);
}
