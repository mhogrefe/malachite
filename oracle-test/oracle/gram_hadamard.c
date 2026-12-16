/*
    Copyright © 2026 Mikhail Hogrefe

    This file is part of Malachite.

    Malachite is free software: you can redistribute it and/or modify it under the terms of the GNU
    Lesser General Public License (LGPL) as published by the Free Software Foundation; either
    version 3 of the License, or (at your option) any later version. See
    <https://www.gnu.org/licenses/>.

    Oracles for Malachite's Gram matrices of `IntegerMatrix`es and `NaturalMatrix`es and its
    Hadamard matrices.

    The `fmpz_mat_gram` mode reads `A.gram() = G` or `(&A).gram() = G` and recomputes G with
    `fmpz_mat_gram`. The `fmpz_mat_hadamard` mode reads `IntegerMatrix::hadamard(n) = Some(H)` or
    `= None` and requires H to equal the matrix that `fmpz_mat_hadamard` builds, element for
    element, or `None` where it returns 0; both use the same Paley construction, field enumeration,
    and Conway polynomials. The `fmpz_mat_is_hadamard` mode reads `A.is_hadamard() = b` and
    recomputes b with `fmpz_mat_is_hadamard`.

    Matrices are read by fmpz_mat_init_set_str_malachite in util.c. Any other nonempty line is an
    error, and so is an input with no lines at all.
*/

#include <stdio.h>
#include <stdlib.h>
#include <string.h>

#include <flint/fmpz.h>
#include <flint/fmpz_mat.h>

#include "oracle.h"

enum
{
    KIND_GRAM,
    KIND_HADAMARD,
    KIND_IS_HADAMARD
};

static long checked;
static const char * current_name;
static int current_kind;

static int
error(const char * message, int line_number)
{
    flint_printf("error in %s test, line %d: %s\n", current_name, line_number, message);
    return 1;
}

/* Strips the `(&` and `)` around a matrix printed by a `_ref` demo. */
static char *
strip_ref(char * s)
{
    size_t len = strlen(s);
    if (strncmp(s, "(&", 2) == 0 && len > 2 && s[len - 1] == ')')
    {
        s[len - 1] = '\0';
        s += 2;
    }
    return s;
}

static int
check_gram(char * line, int line_number)
{
    char * at = strstr(line, ".gram() = ");
    if (at == NULL)
    {
        return error("unrecognized line", line_number);
    }
    *at = '\0';
    char * rest = at + strlen(".gram() = ");
    fmpz_mat_t a, expected;
    if (!fmpz_mat_init_set_str_malachite(a, strip_ref(line)))
    {
        return error("unreadable input", line_number);
    }
    if (!fmpz_mat_init_set_str_malachite(expected, rest))
    {
        fmpz_mat_clear(a);
        return error("unreadable result", line_number);
    }
    int result = 0;
    fmpz_mat_t actual;
    fmpz_mat_init(actual, fmpz_mat_nrows(a), fmpz_mat_nrows(a));
    fmpz_mat_gram(actual, a);
    if (fmpz_mat_nrows(expected) != fmpz_mat_nrows(actual)
        || fmpz_mat_ncols(expected) != fmpz_mat_ncols(actual) || !fmpz_mat_equal(expected, actual))
    {
        result = error("the Gram matrices differ", line_number);
    }
    fmpz_mat_clear(actual);
    fmpz_mat_clear(expected);
    fmpz_mat_clear(a);
    return result;
}

static int
check_hadamard(char * line, int line_number)
{
    const char * prefix = "IntegerMatrix::hadamard(";
    if (strncmp(line, prefix, strlen(prefix)) != 0)
    {
        return error("unrecognized line", line_number);
    }
    char * end;
    unsigned long long n = strtoull(line + strlen(prefix), &end, 10);
    if (strncmp(end, ") = ", 4) != 0)
    {
        return error("unrecognized line", line_number);
    }
    char * rest = end + 4;
    fmpz_mat_t a;
    fmpz_mat_init(a, n, n);
    int ok = fmpz_mat_hadamard(a);
    int result = 0;
    if (!ok)
    {
        if (strcmp(rest, "None") != 0)
        {
            result = error("expected None", line_number);
        }
    }
    else
    {
        size_t len = strlen(rest);
        if (strncmp(rest, "Some(", 5) != 0 || len < 6 || rest[len - 1] != ')')
        {
            result = error("expected Some(H)", line_number);
        }
        else
        {
            rest[len - 1] = '\0';
            fmpz_mat_t h;
            if (!fmpz_mat_init_set_str_malachite(h, rest + 5))
            {
                result = error("unreadable result", line_number);
            }
            else
            {
                if (fmpz_mat_nrows(h) != (slong) n || fmpz_mat_ncols(h) != (slong) n
                    || !fmpz_mat_equal(h, a))
                {
                    result = error("the Hadamard matrices differ", line_number);
                }
                fmpz_mat_clear(h);
            }
        }
    }
    fmpz_mat_clear(a);
    return result;
}

static int
check_is_hadamard(char * line, int line_number)
{
    char * at = strstr(line, ".is_hadamard() = ");
    if (at == NULL)
    {
        return error("unrecognized line", line_number);
    }
    *at = '\0';
    char * rest = at + strlen(".is_hadamard() = ");
    int expected;
    if (strcmp(rest, "true") == 0)
    {
        expected = 1;
    }
    else if (strcmp(rest, "false") == 0)
    {
        expected = 0;
    }
    else
    {
        return error("unreadable result", line_number);
    }
    fmpz_mat_t a;
    if (!fmpz_mat_init_set_str_malachite(a, line))
    {
        return error("unreadable input", line_number);
    }
    int result = fmpz_mat_is_hadamard(a) != expected ? error("the answers differ", line_number) : 0;
    fmpz_mat_clear(a);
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
    checked++;
    switch (current_kind)
    {
        case KIND_GRAM:
            return check_gram(line, line_number);
        case KIND_HADAMARD:
            return check_hadamard(line, line_number);
        default:
            return check_is_hadamard(line, line_number);
    }
}

static int
run(const char * arg, const char * name, int kind)
{
    checked = 0;
    current_name = name;
    current_kind = kind;
    int result = for_each_line(arg, check_line);
    return result != 0 ? result : require_some_lines(name, checked);
}

int
run_fmpz_mat_gram(const char * arg)
{
    return run(arg, "fmpz_mat_gram", KIND_GRAM);
}

int
run_fmpz_mat_hadamard(const char * arg)
{
    return run(arg, "fmpz_mat_hadamard", KIND_HADAMARD);
}

int
run_fmpz_mat_is_hadamard(const char * arg)
{
    return run(arg, "fmpz_mat_is_hadamard", KIND_IS_HADAMARD);
}
