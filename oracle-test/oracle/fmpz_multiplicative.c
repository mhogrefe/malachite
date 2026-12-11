/*
    Copyright © 2026 Mikhail Hogrefe

    This file is part of Malachite.

    Malachite is free software: you can redistribute it and/or modify it under the terms of the
    GNU Lesser General Public License (LGPL) as published by the Free Software Foundation; either
    version 3 of the License, or (at your option) any later version. See
    <https://www.gnu.org/licenses/>.

    Four modes for the multiplicative functions computed from a factorization, for primitive
    unsigned and Natural inputs alike.

    fmpz_euler_phi diffs `euler_phi(n) = r` lines against fmpz_euler_phi, and fmpz_moebius_mu
    diffs `moebius_mu(n) = r` lines against fmpz_moebius_mu. For n < 2^64 these call
    n_euler_phi and n_moebius_mu.

    fmpz_is_squarefree diffs `is_squarefree(n) = b` lines, where b is `true` or `false`, against
    fmpz_moebius_mu(n) != 0, which is n_is_squarefree for n < 2^64.

    fmpz_divisor_sigma diffs `divisor_sigma(n, k) = r` lines against fmpz_divisor_sigma, and
    `checked_divisor_sigma::<T>(n, k) = r` lines, where T is u8, u16, u32, u64, u128, or usize
    (64 bits) and r is `Some(s)` or `None`, against fmpz_divisor_sigma, with `None` exactly when
    the result does not fit in T.

    All the modes are strict: a nonempty line of any other shape is an error, and so is an input
    in which no line was checked.
*/

#include <stdlib.h>
#include <string.h>

#include <flint/fmpz.h>
#include <flint/ulong_extras.h>

#include "oracle.h"

static long euler_phi_checked = 0;
static long moebius_mu_checked = 0;
static long is_squarefree_checked = 0;
static long divisor_sigma_checked = 0;

static size_t
trim(char * line)
{
    size_t len = strlen(line);
    while (len > 0 && (line[len - 1] == '\n' || line[len - 1] == '\r'))
    {
        line[--len] = '\0';
    }
    return len;
}

/* Reads a canonical nonnegative decimal integer: no sign, and no leading zero unless it is 0. */
static int
read_natural(fmpz_t x, const char * s, size_t len)
{
    if (len == 0 || (s[0] == '0' && len != 1))
    {
        return 0;
    }
    for (size_t i = 0; i < len; i++)
    {
        if (s[i] < '0' || s[i] > '9')
        {
            return 0;
        }
    }
    char * copy = flint_malloc(len + 1);
    memcpy(copy, s, len);
    copy[len] = '\0';
    int ok = fmpz_set_str(x, copy, 10) == 0;
    flint_free(copy);
    return ok;
}

static int
report(const char * mode, int line_number, const char * line, const char * expected)
{
    flint_printf("error in %s test, line %d\n  line: %s\n  FLINT: %s\n", mode, line_number, line,
        expected);
    return 1;
}

static int
unrecognized(const char * mode, int line_number, const char * line)
{
    flint_printf("error in %s test, line %d: unrecognized line\n  %s\n", mode, line_number, line);
    return 1;
}

/* Parses `prefix(n) = rest`, returning rest, or NULL. */
static const char *
parse_unary(const char * line, const char * prefix, fmpz_t n)
{
    size_t plen = strlen(prefix);
    if (strncmp(line, prefix, plen) != 0)
    {
        return NULL;
    }
    const char * arg = line + plen;
    const char * close = strstr(arg, ") = ");
    if (close == NULL || !read_natural(n, arg, (size_t) (close - arg)))
    {
        return NULL;
    }
    return close + 4;
}

static int
check_euler_phi_line(char * line, int line_number)
{
    if (trim(line) == 0)
    {
        return 0;
    }
    fmpz_t n, r, expected;
    fmpz_init(n);
    fmpz_init(r);
    fmpz_init(expected);
    const char * rest = parse_unary(line, "euler_phi(", n);
    int result = 0;
    if (rest == NULL || !read_natural(r, rest, strlen(rest)))
    {
        result = unrecognized("fmpz_euler_phi", line_number, line);
    }
    else
    {
        fmpz_euler_phi(expected, n);
        euler_phi_checked += 1;
        if (!fmpz_equal(expected, r))
        {
            char * e = fmpz_get_str(NULL, 10, expected);
            result = report("fmpz_euler_phi", line_number, line, e);
            flint_free(e);
        }
    }
    fmpz_clear(n);
    fmpz_clear(r);
    fmpz_clear(expected);
    return result;
}

static int
check_moebius_mu_line(char * line, int line_number)
{
    if (trim(line) == 0)
    {
        return 0;
    }
    fmpz_t n;
    fmpz_init(n);
    const char * rest = parse_unary(line, "moebius_mu(", n);
    int result = 0;
    if (rest == NULL || !(strcmp(rest, "-1") == 0 || strcmp(rest, "0") == 0
        || strcmp(rest, "1") == 0))
    {
        result = unrecognized("fmpz_moebius_mu", line_number, line);
    }
    else
    {
        int mu = fmpz_moebius_mu(n);
        moebius_mu_checked += 1;
        if (mu != atoi(rest))
        {
            char e[8];
            sprintf(e, "%d", mu);
            result = report("fmpz_moebius_mu", line_number, line, e);
        }
    }
    fmpz_clear(n);
    return result;
}

static int
check_is_squarefree_line(char * line, int line_number)
{
    if (trim(line) == 0)
    {
        return 0;
    }
    fmpz_t n;
    fmpz_init(n);
    const char * rest = parse_unary(line, "is_squarefree(", n);
    int result = 0;
    if (rest == NULL || !(strcmp(rest, "true") == 0 || strcmp(rest, "false") == 0))
    {
        result = unrecognized("fmpz_is_squarefree", line_number, line);
    }
    else
    {
        int sf = fmpz_moebius_mu(n) != 0;
        if (fmpz_abs_fits_ui(n) && sf != n_is_squarefree(fmpz_get_ui(n)))
        {
            result = report("fmpz_is_squarefree", line_number, line,
                "fmpz_moebius_mu and n_is_squarefree disagree");
        }
        is_squarefree_checked += 1;
        if (result == 0 && sf != (strcmp(rest, "true") == 0))
        {
            result = report("fmpz_is_squarefree", line_number, line, sf ? "true" : "false");
        }
    }
    fmpz_clear(n);
    return result;
}

/* The width of a type name, or 0 if it is not one. */
static int
type_width(const char * t, size_t len)
{
    static const char * names[] = {"u8", "u16", "u32", "u64", "u128", "usize"};
    static const int widths[] = {8, 16, 32, 64, 128, 64};
    for (int i = 0; i < 6; i++)
    {
        if (strlen(names[i]) == len && strncmp(t, names[i], len) == 0)
        {
            return widths[i];
        }
    }
    return 0;
}

static int
check_divisor_sigma_line(char * line, int line_number)
{
    if (trim(line) == 0)
    {
        return 0;
    }
    int width = -1;
    const char * args;
    if (strncmp(line, "divisor_sigma(", 14) == 0)
    {
        args = line + 14;
    }
    else if (strncmp(line, "checked_divisor_sigma::<", 24) == 0)
    {
        const char * t = line + 24;
        const char * close = strstr(t, ">(");
        width = close == NULL ? 0 : type_width(t, (size_t) (close - t));
        if (width == 0)
        {
            return unrecognized("fmpz_divisor_sigma", line_number, line);
        }
        args = close + 2;
    }
    else
    {
        return unrecognized("fmpz_divisor_sigma", line_number, line);
    }
    const char * comma = strstr(args, ", ");
    const char * close = comma == NULL ? NULL : strstr(comma, ") = ");
    fmpz_t n, k, expected, r;
    fmpz_init(n);
    fmpz_init(k);
    fmpz_init(expected);
    fmpz_init(r);
    int result = 0;
    if (close == NULL || !read_natural(n, args, (size_t) (comma - args))
        || !read_natural(k, comma + 2, (size_t) (close - comma - 2)) || !fmpz_abs_fits_ui(k))
    {
        result = unrecognized("fmpz_divisor_sigma", line_number, line);
        goto cleanup;
    }
    const char * rest = close + 4;
    fmpz_divisor_sigma(expected, fmpz_get_ui(k), n);
    int fits = width < 0 || fmpz_bits(expected) <= (ulong) width;
    int ok;
    if (width < 0)
    {
        ok = read_natural(r, rest, strlen(rest)) && fmpz_equal(r, expected);
    }
    else if (strcmp(rest, "None") == 0)
    {
        ok = !fits;
    }
    else
    {
        size_t len = strlen(rest);
        ok = fits && len > 6 && strncmp(rest, "Some(", 5) == 0 && rest[len - 1] == ')'
            && read_natural(r, rest + 5, len - 6) && fmpz_equal(r, expected);
    }
    divisor_sigma_checked += 1;
    if (!ok)
    {
        char * e = fmpz_get_str(NULL, 10, expected);
        char * msg = flint_malloc(strlen(e) + 32);
        if (fits)
        {
            sprintf(msg, width < 0 ? "%s" : "Some(%s)", e);
        }
        else
        {
            strcpy(msg, "None");
        }
        result = report("fmpz_divisor_sigma", line_number, line, msg);
        flint_free(msg);
        flint_free(e);
    }
cleanup:
    fmpz_clear(n);
    fmpz_clear(k);
    fmpz_clear(expected);
    fmpz_clear(r);
    return result;
}

static int
run(const char * name, const char * arg, int (* check)(char *, int), long * checked)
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
run_fmpz_euler_phi(const char * arg)
{
    return run("fmpz_euler_phi", arg, check_euler_phi_line, &euler_phi_checked);
}

int
run_fmpz_moebius_mu(const char * arg)
{
    return run("fmpz_moebius_mu", arg, check_moebius_mu_line, &moebius_mu_checked);
}

int
run_fmpz_is_squarefree(const char * arg)
{
    return run("fmpz_is_squarefree", arg, check_is_squarefree_line, &is_squarefree_checked);
}

int
run_fmpz_divisor_sigma(const char * arg)
{
    return run("fmpz_divisor_sigma", arg, check_divisor_sigma_line, &divisor_sigma_checked);
}
