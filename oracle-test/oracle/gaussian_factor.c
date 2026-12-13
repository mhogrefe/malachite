/*
    Copyright © 2026 Mikhail Hogrefe

    This file is part of Malachite.

    Malachite is free software: you can redistribute it and/or modify it under the terms of the
    GNU Lesser General Public License (LGPL) as published by the Free Software Foundation; either
    version 3 of the License, or (at your option) any later version. See
    <https://www.gnu.org/licenses/>.

    The gaussian_factor mode validates `(n).factor() = F` lines, where F is a GaussianIntegerFactors
    as Malachite displays it: an optional unit (`i`, `-1`, or `-i`) followed by primes, each
    parenthesized when it has both a real and an imaginary part and followed by `^e` when its
    exponent e is not 1, all separated by `×`; or `1` alone. FLINT has no Gaussian factorization,
    so the mode checks the properties that determine the result:
    - the unit times the product of the prime powers equals n;
    - every prime passes fmpzi_is_prime and is in canonical unit form
      (fmpzi_canonical_unit_i_pow returns 0);
    - every exponent is positive, and the primes are strictly ordered by norm and then, for equal
      norms, by imaginary part (which orders a conjugate pair by argument).

    The mode is strict: a nonempty line of any other shape is an error, and so is an input in which
    no line was checked.
*/

#include <stdlib.h>
#include <string.h>

#include <flint/fmpz.h>
#include <flint/fmpzi.h>

#include "oracle.h"

static long checked = 0;

static const char * TIMES = "\xc3\x97";

static int
fail(int line_number, const char * why, const char * line)
{
    flint_printf("error in gaussian_factor test, line %d: %s\n  %s\n", line_number, why, line);
    return 1;
}

static int
check_line(char * line, int line_number)
{
    size_t len = strlen(line);
    while (len > 0 && (line[len - 1] == '\n' || line[len - 1] == '\r'))
    {
        line[--len] = '\0';
    }
    if (len == 0)
    {
        return 0;
    }
    char * copy = flint_malloc(len + 1);
    memcpy(copy, line, len + 1);
    const char * sep = ").factor() = ";
    char * mid = strstr(line, sep);
    if (line[0] != '(' || mid == NULL)
    {
        flint_free(copy);
        return fail(line_number, "unrecognized line", line);
    }
    fmpzi_t n, product, p, power, prev;
    fmpz_t norm, prev_norm;
    fmpzi_init(n);
    fmpzi_init(product);
    fmpzi_init(p);
    fmpzi_init(power);
    fmpzi_init(prev);
    fmpz_init(norm);
    fmpz_init(prev_norm);
    int result = 0;
    const char * why = NULL;
    if (!read_gaussian(n, line + 1, (size_t) (mid - line - 1)) || fmpzi_is_zero(n))
    {
        why = "unrecognized input";
        goto done;
    }
    fmpzi_one(product);
    char * f = mid + strlen(sep);
    int first = 1;
    int have_prev = 0;
    if (strcmp(f, "1") == 0)
    {
        goto compare;
    }
    while (*f != '\0')
    {
        if (!first)
        {
            if (strncmp(f, TIMES, strlen(TIMES)) != 0)
            {
                why = "expected a separator";
                goto done;
            }
            f += strlen(TIMES);
        }
        /* The unit can only come first. */
        if (first && (strncmp(f, "-1", 2) == 0 || strncmp(f, "i", 1) == 0
            || strncmp(f, "-i", 2) == 0))
        {
            size_t ulen = f[0] == 'i' ? 1 : 2;
            if (f[ulen] == '\0' || strncmp(f + ulen, TIMES, strlen(TIMES)) == 0)
            {
                if (f[0] == 'i')
                {
                    fmpzi_set_si_si(product, 0, 1);
                }
                else if (f[1] == '1')
                {
                    fmpzi_set_si_si(product, -1, 0);
                }
                else
                {
                    fmpzi_set_si_si(product, 0, -1);
                }
                f += ulen;
                first = 0;
                continue;
            }
        }
        first = 0;
        /* A prime: `(a+bi)` or a value without parentheses, then an optional `^e`. */
        const char * start;
        size_t plen;
        int parenthesized = (*f == '(');
        if (parenthesized)
        {
            char * close = strchr(f, ')');
            if (close == NULL)
            {
                why = "unclosed parenthesis";
                goto done;
            }
            start = f + 1;
            plen = (size_t) (close - f - 1);
            f = close + 1;
        }
        else
        {
            start = f;
            char * end = f;
            while (*end != '\0' && *end != '^' && strncmp(end, TIMES, strlen(TIMES)) != 0)
            {
                end++;
            }
            plen = (size_t) (end - f);
            f = end;
        }
        if (!read_gaussian(p, start, plen))
        {
            why = "unrecognized prime";
            goto done;
        }
        if (parenthesized != (!fmpz_is_zero(fmpzi_realref(p)) && !fmpz_is_zero(fmpzi_imagref(p))))
        {
            why = "wrong parenthesization";
            goto done;
        }
        ulong e = 1;
        if (*f == '^')
        {
            f++;
            char * end;
            e = strtoul(f, &end, 10);
            if (end == f || e < 2)
            {
                why = "bad exponent";
                goto done;
            }
            f = end;
        }
        if (!fmpzi_is_prime(p))
        {
            why = "FLINT says a factor is not prime";
            goto done;
        }
        if (fmpzi_canonical_unit_i_pow(p) != 0)
        {
            why = "a factor is not in canonical unit form";
            goto done;
        }
        fmpzi_norm(norm, p);
        if (have_prev)
        {
            int c = fmpz_cmp(prev_norm, norm);
            if (c > 0 || (c == 0 && fmpz_cmp(fmpzi_imagref(prev), fmpzi_imagref(p)) >= 0))
            {
                why = "factors out of order";
                goto done;
            }
        }
        fmpzi_set(prev, p);
        fmpz_set(prev_norm, norm);
        have_prev = 1;
        fmpzi_pow_ui(power, p, e);
        fmpzi_mul(product, product, power);
    }
compare:
    if (!fmpzi_equal(product, n))
    {
        why = "the product of the factors is not the input";
        goto done;
    }
    checked++;
done:
    if (why != NULL)
    {
        result = fail(line_number, why, copy);
    }
    fmpzi_clear(n);
    fmpzi_clear(product);
    fmpzi_clear(p);
    fmpzi_clear(power);
    fmpzi_clear(prev);
    fmpz_clear(norm);
    fmpz_clear(prev_norm);
    flint_free(copy);
    return result;
}

int
run_gaussian_factor(const char * arg)
{
    checked = 0;
    int result = for_each_line(arg, check_line);
    if (result != 0)
    {
        return result;
    }
    if (require_some_lines("gaussian_factor", checked))
    {
        return 1;
    }
    flint_printf("gaussian_factor: %ld lines\n", checked);
    return 0;
}
