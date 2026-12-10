/*
    Copyright © 2026 Mikhail Hogrefe

    This file is part of Malachite.

    Malachite is free software: you can redistribute it and/or modify it under the terms of the
    GNU Lesser General Public License (LGPL) as published by the Free Software Foundation; either
    version 3 of the License, or (at your option) any later version. See
    <https://www.gnu.org/licenses/>.

    Eleven modes for the factorization of multi-limb integers.

    fmpz_factor_trial diffs `natural_factor_trial(n, num_primes) = (list, complete)` lines against
    fmpz_factor_trial, and fmpz_factor_trial_range diffs `natural_factor_trial_range(n, start,
    num_primes) = (list, complete)` lines against fmpz_factor_trial_range. The list is FLINT's
    factor list in its own order, as `p^e×q×...` (exponents of 1 omitted, `1` if empty), and
    complete is `true` or `false`.

    fmpz_factor diffs `factor(n) = p^e×q×...` lines (`1` for n = 1, factors in increasing order,
    exponents of 1 omitted) against oracle_fmpz_factor (factor_smooth_fixed.c: FLINT's fmpz_factor
    with a perfect-power bug in _fmpz_factor_smooth fixed, so that every factor is prime), whose
    factors are sorted before printing.

    fmpz_factor_smooth diffs `natural_factor_smooth(n, bits, proved) = (list, complete)` and
    `natural_factor_smooth_adaptive(n, bits, proved) = (list, complete)` lines against
    oracle__fmpz_factor_smooth (factor_smooth_fixed.c) with adaptive 0 and 1. The list is as for
    fmpz_factor_trial, but sorted, except that the cofactor of an incomplete factorization stays
    last: the order in which FLINT finds the factors depends on choices, such as the exponent that
    fmpz_is_perfect_power returns, in which Malachite differs.

    fmpz_factor_pollard_brent_single diffs `natural_factor_pollard_brent_single(n, y, a, iters) = r`
    lines, where r is `Some(f)` or `None`, against fmpz_factor_pollard_brent_single. When n has
    more than one limb and its top bit is set, FLINT copies n's limb count of limbs from y and a
    without checking their sizes (and reads a small y or a as a pointer), so lines where y or a has
    fewer limbs than n are skipped and counted.

    fmpz_factor_pollard_brent diffs `natural_factor_pollard_brent(n, tries, iters) = r` lines
    against fmpz_factor_pollard_brent, with a random state freshly initialized by flint_rand_init
    for each line, as Malachite's demo does.

    fmpz_factor_refine diffs `natural_factor_refine([(b, e), ...]) = r` lines, where r is
    `Some(list)` (the list as above, in FLINT's order, which is sorted by base) or `None` (FLINT's
    sign 0, for a product of 0), against fmpz_factor_refine on the factorization with sign 1.

    fmpz_factor_ecm diffs `natural_factor_ecm(n, curves, B1, B2) = r` lines, where r is `Some((f,
    s))` or `None`, against fmpz_factor_ecm (one thread) with a random state freshly initialized by
    flint_rand_init for each line; s is the stage that found f, 0 (FLINT's -1), 1, or 2. For n of
    one limb, fmpz_factor_ecm calls n_factor_ecm, whose curve selection is wrong for n >= 2^63, so
    those lines go to oracle_n_factor_ecm (factor_ecm_fixed.c) instead, with the same state.

    n_ll_factor_rho diffs `u128_factor_pollard_brent(n, tries, iters) = r` lines, where r is
    `Some(f)` or `None`, against n_ll_factor_rho, which is deterministic given its arguments.

    n_ll_factor_ecm diffs `u128_factor_ecm(n, curves, B1, B2) = r` lines against
    oracle_n_ll_factor_ecm (ll_factor_ecm_fixed.c: FLINT's n_ll_factor_ecm with its inversion
    fixed), with a random state freshly initialized by flint_rand_init for each line, as
    Malachite's demo does.

    n_ll_factor_SQUFOF diffs `u128_factor_squfof(n, iters) = f` lines against n_ll_factor_SQUFOF,
    where f is 0 when no factor was found.

    All the modes are strict: a nonempty line of any other shape is an error, and so is an input
    in which no line was checked.
*/

#include <stdlib.h>
#include <string.h>

#include <flint/fmpz.h>
#include <flint/fmpz_factor.h>
#include <flint/ulong_extras.h>

#include "oracle.h"

#define MAX_ARGS 4

static long fmpz_factor_checked = 0;
static long n_ll_factor_rho_checked = 0;
static long n_ll_factor_ecm_checked = 0;
static long n_ll_factor_SQUFOF_checked = 0;
static long fmpz_factor_trial_checked = 0;
static long fmpz_factor_trial_range_checked = 0;
static long fmpz_factor_pollard_brent_single_checked = 0;
static long fmpz_factor_pollard_brent_single_skipped = 0;
static long fmpz_factor_pollard_brent_checked = 0;
static long fmpz_factor_refine_checked = 0;
static long fmpz_factor_ecm_checked = 0;
static long fmpz_factor_smooth_checked = 0;

static size_t
trim_line_end(char * line)
{
    size_t len = strlen(line);
    while (len > 0 && (line[len - 1] == '\n' || line[len - 1] == '\r'))
    {
        line[--len] = '\0';
    }
    return len;
}

/* Splits `name(a1, ..., an) = rest` in place into n argument strings and the result. Returns 1 on
   success and 0 if the line does not have that shape with exactly n arguments. */
static int
split_call(char * line, const char * name, char ** args, int n, char ** rest)
{
    size_t name_len = strlen(name);
    if (strncmp(line, name, name_len) != 0 || line[name_len] != '(')
    {
        return 0;
    }
    char * close = strstr(line, ") = ");
    if (close == NULL)
    {
        return 0;
    }
    *close = '\0';
    *rest = close + 4;
    char * p = line + name_len + 1;
    for (int i = 0; i < n; i++)
    {
        args[i] = p;
        char * sep = strstr(p, ", ");
        if (i + 1 < n)
        {
            if (sep == NULL)
            {
                return 0;
            }
            *sep = '\0';
            p = sep + 2;
        }
        else if (sep != NULL)
        {
            return 0;
        }
    }
    return 1;
}

/* Reads a canonical nonnegative decimal integer: no sign, and no leading zero unless it is 0. */
static int
read_natural(fmpz_t x, const char * s)
{
    if (s[0] == '\0' || (s[0] == '0' && s[1] != '\0'))
    {
        return 0;
    }
    for (const char * c = s; *c != '\0'; c++)
    {
        if (*c < '0' || *c > '9')
        {
            return 0;
        }
    }
    return fmpz_set_str(x, s, 10) == 0;
}

static int
read_ulong(ulong * x, const char * s)
{
    fmpz_t t;
    fmpz_init(t);
    int ok = read_natural(t, s) && fmpz_abs_fits_ui(t);
    if (ok)
    {
        *x = fmpz_get_ui(t);
    }
    fmpz_clear(t);
    return ok;
}

/* Reads n < 2^128 as two limbs. */
static int
read_u128(ulong * hi, ulong * lo, const char * s)
{
    fmpz_t t;
    fmpz_init(t);
    int ok = read_natural(t, s) && fmpz_bits(t) <= 128;
    if (ok)
    {
        fmpz_get_uiui(hi, lo, t);
    }
    fmpz_clear(t);
    return ok;
}

/* Writes `Some(x)` for the two-limb x, or `None`. */
static void
option_string(char * out, int found, const ulong * x)
{
    if (!found)
    {
        strcpy(out, "None");
        return;
    }
    fmpz_t t;
    fmpz_init(t);
    fmpz_set_uiui(t, x[1], x[0]);
    char * digits = fmpz_get_str(NULL, 10, t);
    sprintf(out, "Some(%s)", digits);
    flint_free(digits);
    fmpz_clear(t);
}

static int
report_mismatch(const char * mode, int line_number, const char * input, const char * flint,
                const char * malachite)
{
    flint_printf("error in %s test, line %d, on input %s. FLINT: %s, Malachite: %s\n", mode,
        line_number, input, flint, malachite);
    return 1;
}

static int
report_unrecognized(const char * mode, int line_number, const char * line)
{
    flint_printf("error in %s test, line %d: unrecognized line\n  %s\n", mode, line_number, line);
    return 1;
}

static int
check_fmpz_factor_line(char * line, int line_number)
{
    if (trim_line_end(line) == 0)
    {
        return 0;
    }
    char copy[1024];
    strncpy(copy, line, sizeof(copy) - 1);
    copy[sizeof(copy) - 1] = '\0';
    char * args[1];
    char * rest;
    fmpz_t n;
    fmpz_init(n);
    if (!split_call(line, "factor", args, 1, &rest) || !read_natural(n, args[0]) || fmpz_is_zero(n))
    {
        fmpz_clear(n);
        return report_unrecognized("fmpz_factor", line_number, copy);
    }
    fmpz_factor_t fac;
    fmpz_factor_init(fac);
    oracle_fmpz_factor(fac, n);
    /* insertion sort by prime */
    for (slong i = 1; i < fac->num; i++)
    {
        for (slong j = i; j > 0 && fmpz_cmp(fac->p + j - 1, fac->p + j) > 0; j--)
        {
            fmpz_swap(fac->p + j - 1, fac->p + j);
            ulong te = fac->exp[j];
            fac->exp[j] = fac->exp[j - 1];
            fac->exp[j - 1] = te;
        }
    }
    char expected[4096];
    size_t pos = 0;
    if (fac->num == 0)
    {
        pos += (size_t) sprintf(expected + pos, "1");
    }
    for (slong i = 0; i < fac->num; i++)
    {
        if (i != 0)
        {
            /* U+00D7 MULTIPLICATION SIGN */
            pos += (size_t) sprintf(expected + pos, "\xc3\x97");
        }
        char * digits = fmpz_get_str(NULL, 10, fac->p + i);
        if (fac->exp[i] == 1)
        {
            pos += (size_t) sprintf(expected + pos, "%s", digits);
        }
        else
        {
            pos += (size_t) sprintf(expected + pos, "%s^%lu", digits, (unsigned long) fac->exp[i]);
        }
        flint_free(digits);
    }
    fmpz_factor_clear(fac);
    fmpz_clear(n);
    fmpz_factor_checked += 1;
    if (strcmp(expected, rest) != 0)
    {
        return report_mismatch("fmpz_factor", line_number, args[0], expected, rest);
    }
    return 0;
}

static int
check_n_ll_factor_rho_line(char * line, int line_number)
{
    if (trim_line_end(line) == 0)
    {
        return 0;
    }
    char copy[1024];
    strncpy(copy, line, sizeof(copy) - 1);
    copy[sizeof(copy) - 1] = '\0';
    char * args[3];
    char * rest;
    ulong hi, lo, tries, iters;
    if (!split_call(line, "u128_factor_pollard_brent", args, 3, &rest)
        || !read_u128(&hi, &lo, args[0]) || !read_ulong(&tries, args[1])
        || !read_ulong(&iters, args[2]))
    {
        return report_unrecognized("n_ll_factor_rho", line_number, copy);
    }
    ulong factor[2] = {0, 0};
    int found = n_ll_factor_rho(factor, hi, lo, tries, iters);
    char expected[128];
    option_string(expected, found, factor);
    n_ll_factor_rho_checked += 1;
    if (strcmp(expected, rest) != 0)
    {
        return report_mismatch("n_ll_factor_rho", line_number, args[0], expected, rest);
    }
    return 0;
}

static int
check_n_ll_factor_ecm_line(char * line, int line_number)
{
    if (trim_line_end(line) == 0)
    {
        return 0;
    }
    char copy[1024];
    strncpy(copy, line, sizeof(copy) - 1);
    copy[sizeof(copy) - 1] = '\0';
    char * args[4];
    char * rest;
    ulong hi, lo, curves, b1, b2;
    if (!split_call(line, "u128_factor_ecm", args, 4, &rest) || !read_u128(&hi, &lo, args[0])
        || !read_ulong(&curves, args[1]) || !read_ulong(&b1, args[2])
        || !read_ulong(&b2, args[3]))
    {
        return report_unrecognized("n_ll_factor_ecm", line_number, copy);
    }
    ulong factor[2] = {0, 0};
    flint_rand_t state;
    flint_rand_init(state);
    int found = oracle_n_ll_factor_ecm(factor, hi, lo, curves, b1, b2, state);
    flint_rand_clear(state);
    char expected[128];
    option_string(expected, found, factor);
    n_ll_factor_ecm_checked += 1;
    if (strcmp(expected, rest) != 0)
    {
        return report_mismatch("n_ll_factor_ecm", line_number, args[0], expected, rest);
    }
    return 0;
}

static int
check_n_ll_factor_SQUFOF_line(char * line, int line_number)
{
    if (trim_line_end(line) == 0)
    {
        return 0;
    }
    char copy[1024];
    strncpy(copy, line, sizeof(copy) - 1);
    copy[sizeof(copy) - 1] = '\0';
    char * args[2];
    char * rest;
    ulong hi, lo, iters, malachite;
    if (!split_call(line, "u128_factor_squfof", args, 2, &rest) || !read_u128(&hi, &lo, args[0])
        || !read_ulong(&iters, args[1]) || !read_ulong(&malachite, rest))
    {
        return report_unrecognized("n_ll_factor_SQUFOF", line_number, copy);
    }
    ulong flint_output = n_ll_factor_SQUFOF(hi, lo, iters);
    n_ll_factor_SQUFOF_checked += 1;
    if (flint_output != malachite)
    {
        char expected[32];
        sprintf(expected, "%lu", (unsigned long) flint_output);
        return report_mismatch("n_ll_factor_SQUFOF", line_number, args[0], expected, rest);
    }
    return 0;
}

/* Returns a newly allocated string of the factor list in its own order, as `p^e×q×...`, with
   exponents of 1 omitted, or `1` if the list is empty. */
static char *
factor_list_string(const fmpz_factor_t fac)
{
    size_t cap = 16;
    for (slong i = 0; i < fac->num; i++)
    {
        cap += fmpz_sizeinbase(fac->p + i, 10) + 32;
    }
    char * out = flint_malloc(cap);
    size_t pos = 0;
    if (fac->num == 0)
    {
        pos += (size_t) sprintf(out + pos, "1");
    }
    for (slong i = 0; i < fac->num; i++)
    {
        if (i != 0)
        {
            /* U+00D7 MULTIPLICATION SIGN */
            pos += (size_t) sprintf(out + pos, "\xc3\x97");
        }
        char * digits = fmpz_get_str(NULL, 10, fac->p + i);
        if (fac->exp[i] == 1)
        {
            pos += (size_t) sprintf(out + pos, "%s", digits);
        }
        else
        {
            pos += (size_t) sprintf(out + pos, "%s^%lu", digits, (unsigned long) fac->exp[i]);
        }
        flint_free(digits);
    }
    return out;
}

/* Sorts the factor list by factor. */
static void
sort_factor_list(fmpz_factor_t fac)
{
    for (slong i = 1; i < fac->num; i++)
    {
        for (slong j = i; j > 0 && fmpz_cmp(fac->p + j - 1, fac->p + j) > 0; j--)
        {
            fmpz_swap(fac->p + j - 1, fac->p + j);
            ulong te = fac->exp[j];
            fac->exp[j] = fac->exp[j - 1];
            fac->exp[j - 1] = te;
        }
    }
}

/* Compares `(list, complete)` with the result of a partial factorization of n. When n is held
   inline (at most COEFF_MAX), FLINT factors it completely with n_factor, whose list is in the
   order its stages found the factors; Malachite's is sorted, so FLINT's is sorted first. */
static int
check_partial_result(const char * mode, int line_number, const char * input, const fmpz_t n,
                     fmpz_factor_t fac, int complete, const char * rest)
{
    if (!COEFF_IS_MPZ(*n))
    {
        sort_factor_list(fac);
    }
    char * list = factor_list_string(fac);
    char * expected = flint_malloc(strlen(list) + 16);
    sprintf(expected, "(%s, %s)", list, complete ? "true" : "false");
    int result = 0;
    if (strcmp(expected, rest) != 0)
    {
        result = report_mismatch(mode, line_number, input, expected, rest);
    }
    flint_free(expected);
    flint_free(list);
    return result;
}

static int
check_fmpz_factor_trial_line(char * line, int line_number)
{
    if (trim_line_end(line) == 0)
    {
        return 0;
    }
    char copy[1024];
    strncpy(copy, line, sizeof(copy) - 1);
    copy[sizeof(copy) - 1] = '\0';
    char * args[2];
    char * rest;
    fmpz_t n;
    ulong num_primes;
    fmpz_init(n);
    if (!split_call(line, "natural_factor_trial", args, 2, &rest) || !read_natural(n, args[0])
        || fmpz_is_zero(n) || !read_ulong(&num_primes, args[1]) || num_primes > 3512)
    {
        fmpz_clear(n);
        return report_unrecognized("fmpz_factor_trial", line_number, copy);
    }
    fmpz_factor_t fac;
    fmpz_factor_init(fac);
    int complete = fmpz_factor_trial(fac, n, (slong) num_primes);
    fmpz_factor_trial_checked += 1;
    int result = check_partial_result("fmpz_factor_trial", line_number, args[0], n, fac,
        complete, rest);
    fmpz_factor_clear(fac);
    fmpz_clear(n);
    return result;
}

static int
check_fmpz_factor_trial_range_line(char * line, int line_number)
{
    if (trim_line_end(line) == 0)
    {
        return 0;
    }
    char copy[1024];
    strncpy(copy, line, sizeof(copy) - 1);
    copy[sizeof(copy) - 1] = '\0';
    char * args[3];
    char * rest;
    fmpz_t n;
    ulong start, num_primes;
    fmpz_init(n);
    if (!split_call(line, "natural_factor_trial_range", args, 3, &rest) || !read_natural(n, args[0])
        || fmpz_is_zero(n) || !read_ulong(&start, args[1]) || !read_ulong(&num_primes, args[2]))
    {
        fmpz_clear(n);
        return report_unrecognized("fmpz_factor_trial_range", line_number, copy);
    }
    fmpz_factor_t fac;
    fmpz_factor_init(fac);
    int complete = fmpz_factor_trial_range(fac, n, start, num_primes);
    fmpz_factor_trial_range_checked += 1;
    int result = check_partial_result("fmpz_factor_trial_range", line_number, args[0], n, fac,
        complete, rest);
    fmpz_factor_clear(fac);
    fmpz_clear(n);
    return result;
}

/* Writes `Some(f)` or `None` to a newly allocated string. */
static char *
fmpz_option_string(int found, const fmpz_t f)
{
    if (!found)
    {
        char * out = flint_malloc(5);
        strcpy(out, "None");
        return out;
    }
    char * digits = fmpz_get_str(NULL, 10, f);
    char * out = flint_malloc(strlen(digits) + 7);
    sprintf(out, "Some(%s)", digits);
    flint_free(digits);
    return out;
}

static int
check_fmpz_factor_pollard_brent_single_line(char * line, int line_number)
{
    if (trim_line_end(line) == 0)
    {
        return 0;
    }
    char copy[1024];
    strncpy(copy, line, sizeof(copy) - 1);
    copy[sizeof(copy) - 1] = '\0';
    char * args[4];
    char * rest;
    fmpz_t n, y, a, f;
    ulong iters;
    fmpz_init(n);
    fmpz_init(y);
    fmpz_init(a);
    fmpz_init(f);
    int result = 0;
    if (!split_call(line, "natural_factor_pollard_brent_single", args, 4, &rest)
        || !read_natural(n, args[0]) || !read_natural(y, args[1]) || !read_natural(a, args[2])
        || !read_ulong(&iters, args[3]))
    {
        result = report_unrecognized("fmpz_factor_pollard_brent_single", line_number, copy);
    }
    else if (fmpz_is_odd(n) && fmpz_size(n) > 1 && fmpz_bits(n) % FLINT_BITS == 0
        && (fmpz_size(y) < fmpz_size(n) || fmpz_size(a) < fmpz_size(n)))
    {
        fmpz_factor_pollard_brent_single_skipped += 1;
    }
    else
    {
        int found = fmpz_factor_pollard_brent_single(f, n, y, a, iters);
        char * expected = fmpz_option_string(found, f);
        fmpz_factor_pollard_brent_single_checked += 1;
        if (strcmp(expected, rest) != 0)
        {
            result = report_mismatch("fmpz_factor_pollard_brent_single", line_number, args[0],
                expected, rest);
        }
        flint_free(expected);
    }
    fmpz_clear(n);
    fmpz_clear(y);
    fmpz_clear(a);
    fmpz_clear(f);
    return result;
}

static int
check_fmpz_factor_pollard_brent_line(char * line, int line_number)
{
    if (trim_line_end(line) == 0)
    {
        return 0;
    }
    char copy[1024];
    strncpy(copy, line, sizeof(copy) - 1);
    copy[sizeof(copy) - 1] = '\0';
    char * args[3];
    char * rest;
    fmpz_t n, f;
    ulong tries, iters;
    fmpz_init(n);
    fmpz_init(f);
    int result = 0;
    if (!split_call(line, "natural_factor_pollard_brent", args, 3, &rest)
        || !read_natural(n, args[0]) || !read_ulong(&tries, args[1])
        || !read_ulong(&iters, args[2]) || tries == 0)
    {
        result = report_unrecognized("fmpz_factor_pollard_brent", line_number, copy);
    }
    else
    {
        flint_rand_t state;
        flint_rand_init(state);
        int found = fmpz_factor_pollard_brent(f, state, n, tries, iters);
        flint_rand_clear(state);
        char * expected = fmpz_option_string(found, f);
        fmpz_factor_pollard_brent_checked += 1;
        if (strcmp(expected, rest) != 0)
        {
            result = report_mismatch("fmpz_factor_pollard_brent", line_number, args[0], expected,
                rest);
        }
        flint_free(expected);
    }
    fmpz_clear(n);
    fmpz_clear(f);
    return result;
}

/* Reads `(b, e), (b, e), ...` (or nothing) into fac, whose sign is set to 1. Returns 1 on success
   and 0 if the string does not have that shape. */
static int
read_factor_pairs(fmpz_factor_t fac, char * s)
{
    fac->sign = 1;
    if (*s == '\0')
    {
        return 1;
    }
    fmpz_t b;
    fmpz_init(b);
    int ok = 1;
    while (ok)
    {
        if (*s != '(')
        {
            ok = 0;
            break;
        }
        char * comma = strstr(s, ", ");
        char * close = strchr(s, ')');
        if (comma == NULL || close == NULL || comma > close)
        {
            ok = 0;
            break;
        }
        *comma = '\0';
        *close = '\0';
        ulong e;
        if (!read_natural(b, s + 1) || !read_ulong(&e, comma + 2))
        {
            ok = 0;
            break;
        }
        _fmpz_factor_append(fac, b, e);
        s = close + 1;
        if (*s == '\0')
        {
            break;
        }
        if (strncmp(s, ", ", 2) != 0)
        {
            ok = 0;
            break;
        }
        s += 2;
    }
    fmpz_clear(b);
    return ok;
}

static int
check_fmpz_factor_refine_line(char * line, int line_number)
{
    if (trim_line_end(line) == 0)
    {
        return 0;
    }
    char copy[1024];
    strncpy(copy, line, sizeof(copy) - 1);
    copy[sizeof(copy) - 1] = '\0';
    const char * prefix = "natural_factor_refine([";
    size_t prefix_len = strlen(prefix);
    char * close = strstr(line, "]) = ");
    fmpz_factor_t fac, res;
    fmpz_factor_init(fac);
    fmpz_factor_init(res);
    int result = 0;
    if (strncmp(line, prefix, prefix_len) != 0 || close == NULL)
    {
        result = report_unrecognized("fmpz_factor_refine", line_number, copy);
    }
    else
    {
        *close = '\0';
        char * rest = close + 5;
        if (!read_factor_pairs(fac, line + prefix_len))
        {
            result = report_unrecognized("fmpz_factor_refine", line_number, copy);
        }
        else
        {
            fmpz_factor_refine(res, fac);
            char * expected;
            if (res->sign == 0)
            {
                expected = flint_malloc(5);
                strcpy(expected, "None");
            }
            else
            {
                char * list = factor_list_string(res);
                expected = flint_malloc(strlen(list) + 7);
                sprintf(expected, "Some(%s)", list);
                flint_free(list);
            }
            fmpz_factor_refine_checked += 1;
            if (strcmp(expected, rest) != 0)
            {
                result = report_mismatch("fmpz_factor_refine", line_number, "(see line)",
                    expected, rest);
            }
            flint_free(expected);
        }
    }
    fmpz_factor_clear(fac);
    fmpz_factor_clear(res);
    return result;
}

static int
check_fmpz_factor_ecm_line(char * line, int line_number)
{
    if (trim_line_end(line) == 0)
    {
        return 0;
    }
    char copy[1024];
    strncpy(copy, line, sizeof(copy) - 1);
    copy[sizeof(copy) - 1] = '\0';
    char * args[4];
    char * rest;
    fmpz_t n, f;
    ulong curves, b1, b2;
    fmpz_init(n);
    fmpz_init(f);
    int result = 0;
    if (!split_call(line, "natural_factor_ecm", args, 4, &rest) || !read_natural(n, args[0])
        || !read_ulong(&curves, args[1]) || !read_ulong(&b1, args[2]) || !read_ulong(&b2, args[3]))
    {
        result = report_unrecognized("fmpz_factor_ecm", line_number, copy);
    }
    else
    {
        flint_rand_t state;
        flint_rand_init(state);
        int stage;
        if (fmpz_size(n) == 1)
        {
            ulong g = 0;
            stage = oracle_n_factor_ecm(&g, curves, b1, b2, state, fmpz_get_ui(n));
            fmpz_set_ui(f, g);
        }
        else
        {
            stage = fmpz_factor_ecm(f, curves, b1, b2, state, n);
        }
        flint_rand_clear(state);
        char * expected;
        if (stage == 0)
        {
            expected = flint_malloc(5);
            strcpy(expected, "None");
        }
        else
        {
            char * digits = fmpz_get_str(NULL, 10, f);
            expected = flint_malloc(strlen(digits) + 16);
            sprintf(expected, "Some((%s, %d))", digits, stage < 0 ? 0 : stage);
            flint_free(digits);
        }
        fmpz_factor_ecm_checked += 1;
        if (strcmp(expected, rest) != 0)
        {
            result = report_mismatch("fmpz_factor_ecm", line_number, args[0], expected, rest);
        }
        flint_free(expected);
    }
    fmpz_clear(n);
    fmpz_clear(f);
    return result;
}

/* Sorts the first `len` entries of the factor list by factor. */
static void
sort_factor_list_prefix(fmpz_factor_t fac, slong len)
{
    for (slong i = 1; i < len; i++)
    {
        for (slong j = i; j > 0 && fmpz_cmp(fac->p + j - 1, fac->p + j) > 0; j--)
        {
            fmpz_swap(fac->p + j - 1, fac->p + j);
            ulong te = fac->exp[j];
            fac->exp[j] = fac->exp[j - 1];
            fac->exp[j - 1] = te;
        }
    }
}

static int
check_fmpz_factor_smooth_line(char * line, int line_number)
{
    if (trim_line_end(line) == 0)
    {
        return 0;
    }
    char copy[1024];
    strncpy(copy, line, sizeof(copy) - 1);
    copy[sizeof(copy) - 1] = '\0';
    char * args[3];
    char * rest;
    fmpz_t n;
    ulong bits;
    fmpz_init(n);
    int adaptive = strncmp(line, "natural_factor_smooth_adaptive(", 31) == 0;
    const char * name = adaptive ? "natural_factor_smooth_adaptive" : "natural_factor_smooth";
    char * end = NULL;
    long proved = 0;
    int ok = split_call(line, name, args, 3, &rest) && read_natural(n, args[0])
        && !fmpz_is_zero(n) && read_ulong(&bits, args[1]) && bits != 0;
    if (ok)
    {
        proved = strtol(args[2], &end, 10);
        ok = end != args[2] && *end == '\0' && proved >= -1 && proved <= 1;
    }
    if (!ok)
    {
        fmpz_clear(n);
        return report_unrecognized("fmpz_factor_smooth", line_number, copy);
    }
    fmpz_factor_t fac;
    fmpz_factor_init(fac);
    int complete = oracle__fmpz_factor_smooth(fac, n, (slong) bits, (int) proved, adaptive);
    sort_factor_list_prefix(fac, complete ? fac->num : fac->num - 1);
    char * list = factor_list_string(fac);
    char * expected = flint_malloc(strlen(list) + 16);
    sprintf(expected, "(%s, %s)", list, complete ? "true" : "false");
    int result = 0;
    fmpz_factor_smooth_checked += 1;
    if (strcmp(expected, rest) != 0)
    {
        result = report_mismatch("fmpz_factor_smooth", line_number, args[0], expected, rest);
    }
    flint_free(expected);
    flint_free(list);
    fmpz_factor_clear(fac);
    fmpz_clear(n);
    return result;
}

static int
run_mode(const char * name, const char * arg, int (* check)(char *, int), long * checked)
{
    *checked = 0;
    int result = for_each_line(arg, check);
    if (result != 0)
    {
        return result;
    }
    if (require_some_lines(name, *checked))
    {
        return 1;
    }
    flint_printf("%s: %ld lines\n", name, *checked);
    return 0;
}

int
run_fmpz_factor(const char * arg)
{
    return run_mode("fmpz_factor", arg, check_fmpz_factor_line, &fmpz_factor_checked);
}

int
run_n_ll_factor_rho(const char * arg)
{
    return run_mode("n_ll_factor_rho", arg, check_n_ll_factor_rho_line,
        &n_ll_factor_rho_checked);
}

int
run_n_ll_factor_ecm(const char * arg)
{
    return run_mode("n_ll_factor_ecm", arg, check_n_ll_factor_ecm_line,
        &n_ll_factor_ecm_checked);
}

int
run_n_ll_factor_SQUFOF(const char * arg)
{
    return run_mode("n_ll_factor_SQUFOF", arg, check_n_ll_factor_SQUFOF_line,
        &n_ll_factor_SQUFOF_checked);
}

int
run_fmpz_factor_trial(const char * arg)
{
    return run_mode("fmpz_factor_trial", arg, check_fmpz_factor_trial_line,
        &fmpz_factor_trial_checked);
}

int
run_fmpz_factor_trial_range(const char * arg)
{
    return run_mode("fmpz_factor_trial_range", arg, check_fmpz_factor_trial_range_line,
        &fmpz_factor_trial_range_checked);
}

int
run_fmpz_factor_pollard_brent_single(const char * arg)
{
    int result = run_mode("fmpz_factor_pollard_brent_single", arg,
        check_fmpz_factor_pollard_brent_single_line, &fmpz_factor_pollard_brent_single_checked);
    if (result == 0)
    {
        flint_printf("fmpz_factor_pollard_brent_single: %ld lines skipped\n",
            fmpz_factor_pollard_brent_single_skipped);
    }
    return result;
}

int
run_fmpz_factor_pollard_brent(const char * arg)
{
    return run_mode("fmpz_factor_pollard_brent", arg, check_fmpz_factor_pollard_brent_line,
        &fmpz_factor_pollard_brent_checked);
}

int
run_fmpz_factor_refine(const char * arg)
{
    return run_mode("fmpz_factor_refine", arg, check_fmpz_factor_refine_line,
        &fmpz_factor_refine_checked);
}

int
run_fmpz_factor_ecm(const char * arg)
{
    return run_mode("fmpz_factor_ecm", arg, check_fmpz_factor_ecm_line, &fmpz_factor_ecm_checked);
}

int
run_fmpz_factor_smooth(const char * arg)
{
    return run_mode("fmpz_factor_smooth", arg, check_fmpz_factor_smooth_line,
        &fmpz_factor_smooth_checked);
}
