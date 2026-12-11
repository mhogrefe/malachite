/*
    Copyright © 2026 Mikhail Hogrefe

    This file is part of Malachite.

    Malachite is free software: you can redistribute it and/or modify it under the terms of the
    GNU Lesser General Public License (LGPL) as published by the Free Software Foundation; either
    version 3 of the License, or (at your option) any later version. See
    <https://www.gnu.org/licenses/>.

    Five modes for divisors, the Ramanujan tau function, and sums of squares, for primitive
    unsigned and Natural inputs alike.

    arith_divisors diffs `divisors(n) = [d, ...]` lines against arith_divisors, and
    `unordered_divisors(n) = [d, ...]` lines against it after sorting the list.

    arith_ramanujan_tau diffs `ramanujan_tau(n) = r` lines against arith_ramanujan_tau, and
    `checked_ramanujan_tau::<T>(n) = r` lines, where T is u8, u16, u32, u64, u128, or usize (64
    bits) and r is `Some(s)` or `None`, against it, with `None` exactly when the result does not fit
    in the signed type of the same width.

    arith_ramanujan_tau_series diffs `ramanujan_tau_series(len) = p` lines against
    arith_ramanujan_tau_series.

    arith_sum_of_squares diffs `sum_of_squares_count(n, k) = r` lines against arith_sum_of_squares,
    and `checked_sum_of_squares_count::<T>(n, k) = r` lines against it, with `None` exactly when the
    result does not fit in T.

    arith_sum_of_squares_vec diffs `sum_of_squares_count_series(k, len) = p` lines against
    arith_sum_of_squares_vec.

    All the modes are strict: a nonempty line of any other shape is an error, and so is an input
    in which no line was checked.
*/

#include <stdlib.h>
#include <string.h>

#include <flint/arith.h>
#include <flint/fmpz.h>
#include <flint/fmpz_poly.h>
#include <flint/fmpz_vec.h>

#include "oracle.h"

static long checked = 0;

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
read_integer(fmpz_t x, const char * s, size_t len)
{
    if (len > 0 && s[0] == '-')
    {
        if (!read_natural(x, s + 1, len - 1) || fmpz_is_zero(x))
        {
            return 0;
        }
        fmpz_neg(x, x);
        return 1;
    }
    return read_natural(x, s, len);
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

/* If `line` starts with `name(`, returns the text after it and sets `*width` to -1; if it starts
   with `checked_name::<T>(`, returns the text after that and sets `*width` to T's width. Otherwise
   returns NULL. */
static const char *
parse_head(const char * line, const char * name, int * width)
{
    size_t nlen = strlen(name);
    if (strncmp(line, name, nlen) == 0 && line[nlen] == '(')
    {
        *width = -1;
        return line + nlen + 1;
    }
    if (strncmp(line, "checked_", 8) == 0 && strncmp(line + 8, name, nlen) == 0
        && strncmp(line + 8 + nlen, "::<", 3) == 0)
    {
        const char * t = line + 8 + nlen + 3;
        const char * close = strstr(t, ">(");
        *width = close == NULL ? 0 : type_width(t, (size_t) (close - t));
        return *width == 0 ? NULL : close + 2;
    }
    return NULL;
}

/* Checks the result text `rest` against `expected`. With `width` -1 the text is the value; with
   a positive width it is `Some(value)` if `fits` and `None` otherwise. */
static int
check_result(const char * mode, int line_number, const char * line, const char * rest,
    const fmpz_t expected, int width, int fits)
{
    fmpz_t r;
    fmpz_init(r);
    int ok;
    if (width < 0)
    {
        ok = read_integer(r, rest, strlen(rest)) && fmpz_equal(r, expected);
    }
    else if (strcmp(rest, "None") == 0)
    {
        ok = !fits;
    }
    else
    {
        size_t len = strlen(rest);
        ok = fits && len > 6 && strncmp(rest, "Some(", 5) == 0 && rest[len - 1] == ')'
            && read_integer(r, rest + 5, len - 6) && fmpz_equal(r, expected);
    }
    fmpz_clear(r);
    checked += 1;
    if (ok)
    {
        return 0;
    }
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
    int result = report(mode, line_number, line, msg);
    flint_free(msg);
    flint_free(e);
    return result;
}

/* Parses `[a, b, ...]` by rewriting the brackets as parentheses. */
static fmpz *
read_list(slong * len, const char * s)
{
    size_t n = strlen(s);
    if (n < 2 || s[0] != '[' || s[n - 1] != ']')
    {
        *len = 0;
        return NULL;
    }
    char * copy = flint_malloc(n + 1);
    strcpy(copy, s);
    copy[0] = '(';
    copy[n - 1] = ')';
    fmpz * v = fmpz_vec_set_str_malachite(len, copy);
    flint_free(copy);
    return v;
}

static int
check_divisors_line(char * line, int line_number)
{
    static const char * mode = "arith_divisors";
    if (trim(line) == 0)
    {
        return 0;
    }
    int sorted;
    const char * args;
    if (strncmp(line, "divisors(", 9) == 0)
    {
        sorted = 1;
        args = line + 9;
    }
    else if (strncmp(line, "unordered_divisors(", 19) == 0)
    {
        sorted = 0;
        args = line + 19;
    }
    else
    {
        return unrecognized(mode, line_number, line);
    }
    const char * close = strstr(args, ") = ");
    fmpz_t n;
    fmpz_init(n);
    if (close == NULL || !read_natural(n, args, (size_t) (close - args)))
    {
        fmpz_clear(n);
        return unrecognized(mode, line_number, line);
    }
    slong len;
    fmpz * actual = read_list(&len, close + 4);
    if (actual == NULL && strcmp(close + 4, "[]") != 0)
    {
        fmpz_clear(n);
        return unrecognized(mode, line_number, line);
    }
    if (!sorted)
    {
        _fmpz_vec_sort(actual, len);
    }
    fmpz_poly_t expected;
    fmpz_poly_init(expected);
    arith_divisors(expected, n);
    checked += 1;
    int ok = expected->length == len && _fmpz_vec_equal(expected->coeffs, actual, len);
    int result = 0;
    if (!ok)
    {
        result = report(mode, line_number, line, "a different list");
    }
    if (actual != NULL)
    {
        _fmpz_vec_clear(actual, len);
    }
    fmpz_poly_clear(expected);
    fmpz_clear(n);
    return result;
}

static int
check_ramanujan_tau_line(char * line, int line_number)
{
    static const char * mode = "arith_ramanujan_tau";
    if (trim(line) == 0)
    {
        return 0;
    }
    int width;
    const char * args = parse_head(line, "ramanujan_tau", &width);
    const char * close = args == NULL ? NULL : strstr(args, ") = ");
    fmpz_t n, expected, bound;
    fmpz_init(n);
    fmpz_init(expected);
    fmpz_init(bound);
    int result;
    if (close == NULL || !read_natural(n, args, (size_t) (close - args)))
    {
        result = unrecognized(mode, line_number, line);
    }
    else
    {
        arith_ramanujan_tau(expected, n);
        int fits = 1;
        if (width > 0)
        {
            /* -2^(w - 1) <= tau < 2^(w - 1) */
            fmpz_one(bound);
            fmpz_mul_2exp(bound, bound, width - 1);
            fits = fmpz_cmp(expected, bound) < 0;
            fmpz_neg(bound, bound);
            fits = fits && fmpz_cmp(expected, bound) >= 0;
        }
        result = check_result(mode, line_number, line, close + 4, expected, width, fits);
    }
    fmpz_clear(n);
    fmpz_clear(expected);
    fmpz_clear(bound);
    return result;
}

static int
check_sum_of_squares_line(char * line, int line_number)
{
    static const char * mode = "arith_sum_of_squares";
    if (trim(line) == 0)
    {
        return 0;
    }
    int width;
    const char * args = parse_head(line, "sum_of_squares_count", &width);
    const char * comma = args == NULL ? NULL : strstr(args, ", ");
    const char * close = comma == NULL ? NULL : strstr(comma, ") = ");
    fmpz_t n, k, expected;
    fmpz_init(n);
    fmpz_init(k);
    fmpz_init(expected);
    int result;
    if (close == NULL || !read_natural(n, args, (size_t) (comma - args))
        || !read_natural(k, comma + 2, (size_t) (close - comma - 2)) || !fmpz_abs_fits_ui(k))
    {
        result = unrecognized(mode, line_number, line);
    }
    else
    {
        arith_sum_of_squares(expected, fmpz_get_ui(k), n);
        int fits = width < 0 || fmpz_bits(expected) <= (ulong) width;
        result = check_result(mode, line_number, line, close + 4, expected, width, fits);
    }
    fmpz_clear(n);
    fmpz_clear(k);
    fmpz_clear(expected);
    return result;
}

/* Compares the polynomial text `p_str` with the first `len` entries of `row`. */
static int
check_series(const char * mode, int line_number, const char * line, const char * p_str,
    const fmpz * row, slong len)
{
    fmpz_poly_t actual, expected;
    fmpz_poly_init(actual);
    fmpz_poly_init(expected);
    int result;
    if (!fmpz_poly_set_str_malachite(actual, p_str))
    {
        result = unrecognized(mode, line_number, line);
    }
    else
    {
        fmpz_poly_fit_length(expected, len);
        _fmpz_vec_set(expected->coeffs, row, len);
        _fmpz_poly_set_length(expected, len);
        _fmpz_poly_normalise(expected);
        checked += 1;
        result = fmpz_poly_equal(expected, actual) ? 0
            : report(mode, line_number, line, "a different polynomial");
    }
    fmpz_poly_clear(actual);
    fmpz_poly_clear(expected);
    return result;
}

static int
check_ramanujan_tau_series_line(char * line, int line_number)
{
    static const char * mode = "arith_ramanujan_tau_series";
    if (trim(line) == 0)
    {
        return 0;
    }
    const char * prefix = "ramanujan_tau_series(";
    const char * close = strstr(line, ") = ");
    fmpz_t len;
    fmpz_init(len);
    int result;
    if (strncmp(line, prefix, strlen(prefix)) != 0 || close == NULL
        || !read_natural(len, line + strlen(prefix), (size_t) (close - line - strlen(prefix)))
        || !fmpz_fits_si(len))
    {
        result = unrecognized(mode, line_number, line);
    }
    else
    {
        slong l = fmpz_get_si(len);
        if (l <= 1)
        {
            /* arith_ramanujan_tau_series needs n >= 2; its first coefficient is 0 */
            result = check_series(mode, line_number, line, close + 4, NULL, 0);
        }
        else
        {
            fmpz_poly_t p;
            fmpz_poly_init(p);
            arith_ramanujan_tau_series(p, l);
            fmpz * row = _fmpz_vec_init(l);
            _fmpz_vec_set(row, p->coeffs, FLINT_MIN(l, p->length));
            result = check_series(mode, line_number, line, close + 4, row, l);
            _fmpz_vec_clear(row, l);
            fmpz_poly_clear(p);
        }
    }
    fmpz_clear(len);
    return result;
}

static int
check_sum_of_squares_vec_line(char * line, int line_number)
{
    static const char * mode = "arith_sum_of_squares_vec";
    if (trim(line) == 0)
    {
        return 0;
    }
    const char * prefix = "sum_of_squares_count_series(";
    const char * args = line + strlen(prefix);
    const char * comma = strstr(line, ", ");
    const char * close = comma == NULL ? NULL : strstr(comma, ") = ");
    fmpz_t k, len;
    fmpz_init(k);
    fmpz_init(len);
    int result;
    if (strncmp(line, prefix, strlen(prefix)) != 0 || close == NULL
        || !read_natural(k, args, (size_t) (comma - args)) || !fmpz_abs_fits_ui(k)
        || !read_natural(len, comma + 2, (size_t) (close - comma - 2)) || !fmpz_fits_si(len))
    {
        result = unrecognized(mode, line_number, line);
    }
    else
    {
        slong l = fmpz_get_si(len);
        fmpz * row = _fmpz_vec_init(FLINT_MAX(l, 1));
        arith_sum_of_squares_vec(row, fmpz_get_ui(k), l);
        result = check_series(mode, line_number, line, close + 4, row, l);
        _fmpz_vec_clear(row, FLINT_MAX(l, 1));
    }
    fmpz_clear(k);
    fmpz_clear(len);
    return result;
}

static int
run(const char * name, const char * arg, int (* check)(char *, int))
{
    checked = 0;
    int result = for_each_line(arg, check);
    if (result != 0)
    {
        return result;
    }
    if (require_some_lines(name, checked))
    {
        return 1;
    }
    flint_printf("%s: %ld lines\n", name, checked);
    return 0;
}

int
run_arith_divisors(const char * arg)
{
    return run("arith_divisors", arg, check_divisors_line);
}

int
run_arith_ramanujan_tau(const char * arg)
{
    return run("arith_ramanujan_tau", arg, check_ramanujan_tau_line);
}

int
run_arith_ramanujan_tau_series(const char * arg)
{
    return run("arith_ramanujan_tau_series", arg, check_ramanujan_tau_series_line);
}

int
run_arith_sum_of_squares(const char * arg)
{
    return run("arith_sum_of_squares", arg, check_sum_of_squares_line);
}

int
run_arith_sum_of_squares_vec(const char * arg)
{
    return run("arith_sum_of_squares_vec", arg, check_sum_of_squares_vec_line);
}
