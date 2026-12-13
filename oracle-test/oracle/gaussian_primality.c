/*
    Copyright © 2026 Mikhail Hogrefe

    This file is part of Malachite.

    Malachite is free software: you can redistribute it and/or modify it under the terms of the
    GNU Lesser General Public License (LGPL) as published by the Free Software Foundation; either
    version 3 of the License, or (at your option) any later version. See
    <https://www.gnu.org/licenses/>.

    Two modes for the primality of Gaussian integers, printed as Malachite's GaussianInteger
    Display does: `a`, `bi`, `i`, `-i`, `a+bi`, `a-bi`, `a+i`, and `a-i`.

    fmpzi_is_prime diffs `n is prime` and `n is not prime` lines against fmpzi_is_prime.

    fmpzi_is_probabprime diffs `n is a probable prime` and `n is not a probable prime` lines
    against fmpzi_is_probabprime.

    Both modes are strict: a nonempty line of any other shape is an error, and so is an input in
    which no line was checked.
*/

#include <string.h>

#include <flint/fmpz.h>
#include <flint/fmpzi.h>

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

/* Reads a decimal integer with an optional leading `-` from s[0..len), with no leading zeros. */
static int
read_integer(fmpz_t x, const char * s, size_t len)
{
    size_t start = (len > 0 && s[0] == '-') ? 1 : 0;
    if (len == start || (s[start] == '0' && len != start + 1))
    {
        return 0;
    }
    for (size_t i = start; i < len; i++)
    {
        if (s[i] < '0' || s[i] > '9')
        {
            return 0;
        }
    }
    char * copy = flint_malloc(len + 1);
    memcpy(copy, s, len);
    copy[len] = '\0';
    int ok = fmpz_set_str(x, copy, 10) == 0 && !(start == 1 && fmpz_is_zero(x));
    flint_free(copy);
    return ok;
}

/* Reads an imaginary part printed as `i`, `-i`, or `<integer>i` (with the `i` already stripped:
   s[0..len) is the coefficient text, possibly empty or `-`). */
static int
read_imaginary(fmpz_t x, const char * s, size_t len)
{
    if (len == 0)
    {
        fmpz_one(x);
        return 1;
    }
    if (len == 1 && s[0] == '-')
    {
        fmpz_set_si(x, -1);
        return 1;
    }
    return read_integer(x, s, len) && !fmpz_is_zero(x) && !fmpz_is_pm1(x);
}

/* Reads a Gaussian integer as Malachite displays it. Shared with gaussian_factor.c. */
int
read_gaussian(fmpzi_t z, const char * s, size_t len)
{
    if (len == 0)
    {
        return 0;
    }
    if (s[len - 1] != 'i')
    {
        fmpz_zero(fmpzi_imagref(z));
        return read_integer(fmpzi_realref(z), s, len);
    }
    /* The sign that starts the imaginary part, if there is a real part, is the last `+` or `-`
       after the first character. */
    size_t split = 0;
    for (size_t i = len - 1; i > 0; i--)
    {
        if (s[i] == '+' || s[i] == '-')
        {
            split = i;
            break;
        }
    }
    if (split == 0)
    {
        fmpz_zero(fmpzi_realref(z));
        return read_imaginary(fmpzi_imagref(z), s, len - 1);
    }
    if (!read_integer(fmpzi_realref(z), s, split) || fmpz_is_zero(fmpzi_realref(z)))
    {
        return 0;
    }
    /* `+` is only a separator; `-` is the imaginary part's sign */
    const char * im = s[split] == '+' ? s + split + 1 : s + split;
    size_t im_len = len - 1 - (size_t) (im - s);
    if (s[split] == '+' && im_len > 0 && im[0] == '-')
    {
        return 0;
    }
    return read_imaginary(fmpzi_imagref(z), im, im_len);
}

static int
check(char * line, int line_number, const char * mode, const char * yes, const char * no,
    int (* test)(const fmpzi_t))
{
    size_t len = trim(line);
    if (len == 0)
    {
        return 0;
    }
    size_t yes_len = strlen(yes), no_len = strlen(no);
    int printed;
    size_t n_len;
    if (len > no_len && strcmp(line + len - no_len, no) == 0)
    {
        printed = 0;
        n_len = len - no_len;
    }
    else if (len > yes_len && strcmp(line + len - yes_len, yes) == 0)
    {
        printed = 1;
        n_len = len - yes_len;
    }
    else
    {
        flint_printf("error in %s test, line %d: unrecognized line\n  %s\n", mode, line_number,
            line);
        return 1;
    }
    fmpzi_t z;
    fmpzi_init(z);
    int result = 0;
    if (!read_gaussian(z, line, n_len))
    {
        flint_printf("error in %s test, line %d: unrecognized line\n  %s\n", mode, line_number,
            line);
        result = 1;
    }
    else
    {
        int expected = test(z) != 0;
        if (expected != printed)
        {
            flint_printf("error in %s test, line %d: FLINT says %s\n  %s\n", mode, line_number,
                expected ? yes : no, line);
            result = 1;
        }
        checked++;
    }
    fmpzi_clear(z);
    return result;
}

static int
check_is_prime(char * line, int line_number)
{
    return check(line, line_number, "fmpzi_is_prime", " is prime", " is not prime",
        fmpzi_is_prime);
}

static int
check_is_probabprime(char * line, int line_number)
{
    return check(line, line_number, "fmpzi_is_probabprime", " is a probable prime",
        " is not a probable prime", fmpzi_is_probabprime);
}

static int
run(const char * name, const char * arg, int (* handler)(char *, int))
{
    checked = 0;
    int result = for_each_line(arg, handler);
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
run_fmpzi_is_prime(const char * arg)
{
    return run("fmpzi_is_prime", arg, check_is_prime);
}

int
run_fmpzi_is_probabprime(const char * arg)
{
    return run("fmpzi_is_probabprime", arg, check_is_probabprime);
}
