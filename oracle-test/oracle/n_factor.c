/*
    Copyright © 2026 Mikhail Hogrefe

    This file is part of Malachite.

    Malachite is free software: you can redistribute it and/or modify it under the terms of the
    GNU Lesser General Public License (LGPL) as published by the Free Software Foundation; either
    version 3 of the License, or (at your option) any later version. See
    <https://www.gnu.org/licenses/>.

    Four modes for the factorization of word-sized integers.

    n_factor diffs `factor(n) = p^e×q×...` lines (`1` for n = 1, factors in increasing order,
    exponents of 1 omitted) against n_factor, whose factors are sorted before printing.

    n_factor_pollard_brent_single diffs `u64_factor_pollard_brent_single(n, a, x, iters) = r`
    lines, where r is `Some(f)` or `None`, against n_factor_pollard_brent_single, which is
    deterministic given its arguments.

    n_factor_SQUFOF diffs `u64_factor_squfof(n, iters) = f` lines against n_factor_SQUFOF, where f
    is 0 when no factor was found.

    n_factor_ecm diffs `u64_factor_ecm(n, curves, B1, B2) = r` lines, where r is `Some((f, s))` or
    `None`, against oracle_n_factor_ecm (factor_ecm_fixed.c: FLINT's n_factor_ecm with the shift
    by 0 in its curve selection fixed) with a random state freshly initialized by flint_rand_init for each
    line, as Malachite's demo does; s is the stage that found f, 0 (FLINT's -1, while selecting the
    curve), 1, or 2.

    All four modes are strict: a nonempty line of any other shape is an error, and so is an input in
    which no line was checked.
*/

#include <errno.h>
#include <stdlib.h>
#include <string.h>

#include <flint/ulong_extras.h>

#include "oracle.h"

static long n_factor_checked = 0;
static long n_factor_pollard_brent_single_checked = 0;
static long n_factor_SQUFOF_checked = 0;
static long n_factor_ecm_checked = 0;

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

/* Parses a decimal ulong spanning [start, end); returns 0 on failure. */
static int
parse_ulong_span(const char * start, const char * end, ulong * out)
{
    if (start == end || *start == '-' || *start == '+' || *start == ' ')
    {
        return 0;
    }
    char buffer[32];
    size_t len = (size_t) (end - start);
    if (len >= sizeof(buffer))
    {
        return 0;
    }
    memcpy(buffer, start, len);
    buffer[len] = '\0';
    char * parse_end;
    errno = 0;
    *out = strtoul(buffer, &parse_end, 10);
    return *parse_end == '\0' && errno == 0;
}

static int
check_n_factor_line(char * line, int line_number)
{
    if (trim_line_end(line) == 0)
    {
        return 0;
    }
    const char * prefix = "factor(";
    const char * middle = ") = ";
    char * close;
    if (strncmp(line, prefix, strlen(prefix)) != 0 || (close = strstr(line, middle)) == NULL)
    {
        flint_printf("error in n_factor test, line %d: unrecognized line\n  %s\n", line_number,
            line);
        return 1;
    }
    ulong n;
    if (!parse_ulong_span(line + strlen(prefix), close, &n) || n == 0)
    {
        flint_printf("error in n_factor test, line %d: unreadable n\n  %s\n", line_number, line);
        return 1;
    }
    const char * malachite = close + strlen(middle);

    n_factor_t fac;
    n_factor_init(&fac);
    n_factor(&fac, n, 1);
    /* insertion sort by prime */
    for (slong i = 1; i < fac.num; i++)
    {
        for (slong j = i; j > 0 && fac.p[j - 1] > fac.p[j]; j--)
        {
            ulong tp = fac.p[j];
            fac.p[j] = fac.p[j - 1];
            fac.p[j - 1] = tp;
            int te = fac.exp[j];
            fac.exp[j] = fac.exp[j - 1];
            fac.exp[j - 1] = te;
        }
    }
    char expected[1024];
    size_t pos = 0;
    if (fac.num == 0)
    {
        pos += (size_t) flint_sprintf(expected + pos, "1");
    }
    for (slong i = 0; i < fac.num; i++)
    {
        if (i != 0)
        {
            /* U+00D7 MULTIPLICATION SIGN */
            pos += (size_t) flint_sprintf(expected + pos, "\xc3\x97");
        }
        if (fac.exp[i] == 1)
        {
            pos += (size_t) flint_sprintf(expected + pos, "%wu", fac.p[i]);
        }
        else
        {
            pos += (size_t) flint_sprintf(expected + pos, "%wu^%d", fac.p[i], fac.exp[i]);
        }
    }
    n_factor_checked += 1;
    if (strcmp(expected, malachite) != 0)
    {
        flint_printf("error in n_factor test, line %d, on input %wu. FLINT: %s, Malachite: %s\n",
            line_number, n, expected, malachite);
        return 1;
    }
    return 0;
}

int
run_n_factor(const char * arg)
{
    n_factor_checked = 0;
    int result = for_each_line(arg, check_n_factor_line);
    if (result != 0)
    {
        return result;
    }
    if (require_some_lines("n_factor", n_factor_checked))
    {
        return 1;
    }
    flint_printf("n_factor: %ld lines\n", n_factor_checked);
    return 0;
}

static int
check_n_factor_pollard_brent_single_line(char * line, int line_number)
{
    if (trim_line_end(line) == 0)
    {
        return 0;
    }
    const char * prefix = "u64_factor_pollard_brent_single(";
    const char * middle = ") = ";
    char * close;
    if (strncmp(line, prefix, strlen(prefix)) != 0 || (close = strstr(line, middle)) == NULL)
    {
        flint_printf(
            "error in n_factor_pollard_brent_single test, line %d: unrecognized line\n  %s\n",
            line_number, line);
        return 1;
    }
    ulong args[4];
    const char * start = line + strlen(prefix);
    for (int i = 0; i < 4; i++)
    {
        const char * end = i == 3 ? close : strstr(start, ", ");
        if (end == NULL || end > close || !parse_ulong_span(start, end, &args[i]))
        {
            flint_printf(
                "error in n_factor_pollard_brent_single test, line %d: unreadable arguments\n"
                "  %s\n", line_number, line);
            return 1;
        }
        start = end + 2;
    }
    const char * malachite = close + strlen(middle);

    ulong factor = 0;
    int found = n_factor_pollard_brent_single(&factor, args[0], args[1], args[2], args[3]);
    char expected[64];
    if (found)
    {
        flint_sprintf(expected, "Some(%wu)", factor);
    }
    else
    {
        flint_sprintf(expected, "None");
    }
    n_factor_pollard_brent_single_checked += 1;
    if (strcmp(expected, malachite) != 0)
    {
        flint_printf(
            "error in n_factor_pollard_brent_single test, line %d, on input (%wu, %wu, %wu, %wu)."
            " FLINT: %s, Malachite: %s\n", line_number, args[0], args[1], args[2], args[3],
            expected, malachite);
        return 1;
    }
    return 0;
}

int
run_n_factor_pollard_brent_single(const char * arg)
{
    n_factor_pollard_brent_single_checked = 0;
    int result = for_each_line(arg, check_n_factor_pollard_brent_single_line);
    if (result != 0)
    {
        return result;
    }
    if (require_some_lines("n_factor_pollard_brent_single",
            n_factor_pollard_brent_single_checked))
    {
        return 1;
    }
    flint_printf("n_factor_pollard_brent_single: %ld lines\n",
        n_factor_pollard_brent_single_checked);
    return 0;
}

static int
check_n_factor_SQUFOF_line(char * line, int line_number)
{
    if (trim_line_end(line) == 0)
    {
        return 0;
    }
    const char * prefix = "u64_factor_squfof(";
    const char * comma = ", ";
    const char * middle = ") = ";
    char * sep;
    char * close;
    ulong n, iters, malachite;
    if (strncmp(line, prefix, strlen(prefix)) != 0 || (sep = strstr(line, comma)) == NULL
        || (close = strstr(sep, middle)) == NULL
        || !parse_ulong_span(line + strlen(prefix), sep, &n)
        || !parse_ulong_span(sep + strlen(comma), close, &iters)
        || !parse_ulong_span(close + strlen(middle), line + strlen(line), &malachite))
    {
        flint_printf("error in n_factor_SQUFOF test, line %d: unrecognized line\n  %s\n",
            line_number, line);
        return 1;
    }
    ulong flint_output = n_factor_SQUFOF(n, iters);
    n_factor_SQUFOF_checked += 1;
    if (flint_output != malachite)
    {
        flint_printf("error in n_factor_SQUFOF test, line %d, on input (%wu, %wu). FLINT: %wu, "
            "Malachite: %wu\n", line_number, n, iters, flint_output, malachite);
        return 1;
    }
    return 0;
}

int
run_n_factor_SQUFOF(const char * arg)
{
    n_factor_SQUFOF_checked = 0;
    int result = for_each_line(arg, check_n_factor_SQUFOF_line);
    if (result != 0)
    {
        return result;
    }
    if (require_some_lines("n_factor_SQUFOF", n_factor_SQUFOF_checked))
    {
        return 1;
    }
    flint_printf("n_factor_SQUFOF: %ld lines\n", n_factor_SQUFOF_checked);
    return 0;
}

static int
check_n_factor_ecm_line(char * line, int line_number)
{
    if (trim_line_end(line) == 0)
    {
        return 0;
    }
    const char * prefix = "u64_factor_ecm(";
    const char * middle = ") = ";
    char * close;
    if (strncmp(line, prefix, strlen(prefix)) != 0 || (close = strstr(line, middle)) == NULL)
    {
        flint_printf("error in n_factor_ecm test, line %d: unrecognized line\n  %s\n", line_number,
            line);
        return 1;
    }
    ulong args[4];
    const char * start = line + strlen(prefix);
    for (int i = 0; i < 4; i++)
    {
        const char * end = i == 3 ? close : strstr(start, ", ");
        if (end == NULL || end > close || !parse_ulong_span(start, end, &args[i]))
        {
            flint_printf("error in n_factor_ecm test, line %d: unreadable arguments\n  %s\n",
                line_number, line);
            return 1;
        }
        start = end + 2;
    }
    const char * malachite = close + strlen(middle);

    ulong factor = 0;
    flint_rand_t state;
    flint_rand_init(state);
    int stage = oracle_n_factor_ecm(&factor, args[1], args[2], args[3], state, args[0]);
    flint_rand_clear(state);
    char expected[64];
    if (stage != 0)
    {
        flint_sprintf(expected, "Some((%wu, %d))", factor, stage < 0 ? 0 : stage);
    }
    else
    {
        flint_sprintf(expected, "None");
    }
    n_factor_ecm_checked += 1;
    if (strcmp(expected, malachite) != 0)
    {
        flint_printf("error in n_factor_ecm test, line %d, on input (%wu, %wu, %wu, %wu). FLINT: %s,"
            " Malachite: %s\n", line_number, args[0], args[1], args[2], args[3], expected,
            malachite);
        return 1;
    }
    return 0;
}

int
run_n_factor_ecm(const char * arg)
{
    n_factor_ecm_checked = 0;
    int result = for_each_line(arg, check_n_factor_ecm_line);
    if (result != 0)
    {
        return result;
    }
    if (require_some_lines("n_factor_ecm", n_factor_ecm_checked))
    {
        return 1;
    }
    flint_printf("n_factor_ecm: %ld lines\n", n_factor_ecm_checked);
    return 0;
}
