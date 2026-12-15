/*
    Copyright © 2026 Mikhail Hogrefe

    This file is part of Malachite.

    Malachite is free software: you can redistribute it and/or modify it under the terms of the GNU
    Lesser General Public License (LGPL) as published by the Free Software Foundation; either
    version 3 of the License, or (at your option) any later version. See
    <https://www.gnu.org/licenses/>.

    Oracle for Malachite's `IntegerMatrix::solve_p_adic`. The demos print `A.solve_p_adic(&B) =
    Some((X, M))` or `= None`. The `fmpz_mat_solve_dixon` mode recomputes X and M with
    `fmpz_mat_solve_dixon` and requires them to be equal: both find the same prime and lift to the
    same power, so X and M are not merely equivalent but identical. When A or B has no elements,
    FLINT returns 1 without setting X or M, and the mode requires X to be the zero matrix of the
    right shape and M to be 1.

    Matrices are read by fmpz_mat_init_set_str_malachite in util.c. Any other nonempty line is an
    error, and so is an input with no lines at all.
*/

#include <stdio.h>
#include <stdlib.h>
#include <string.h>

#include <flint/fmpz.h>
#include <flint/fmpz_mat.h>

#include "oracle.h"

static long checked;
static const char * current_name;

static int
error(const char * message, int line_number)
{
    flint_printf("error in %s test, line %d: %s\n", current_name, line_number, message);
    return 1;
}

static int
check_line(char * line, int line_number)
{
    line[strcspn(line, "\r\n")] = '\0';
    if (line[0] == '\0')
    {
        return 0;
    }
    const char * method = ".solve_p_adic(&";
    char * at = strstr(line, method);
    char * eq = strstr(line, ") = ");
    if (at == NULL || eq == NULL || eq < at)
    {
        return error("unrecognized line", line_number);
    }
    *at = '\0';
    char * b_str = at + strlen(method);
    *eq = '\0';
    char * rest = eq + 4;
    checked++;
    fmpz_mat_t a, b;
    if (!fmpz_mat_init_set_str_malachite(a, line))
    {
        return error("unreadable input A", line_number);
    }
    if (!fmpz_mat_init_set_str_malachite(b, b_str))
    {
        fmpz_mat_clear(a);
        return error("unreadable input B", line_number);
    }
    int result = 0;
    slong n = fmpz_mat_nrows(a), k = fmpz_mat_ncols(b);
    int empty = n == 0 || k == 0;
    fmpz_mat_t x;
    fmpz_t m;
    fmpz_mat_init(x, n, k);
    fmpz_init(m);
    int success = empty ? 1 : fmpz_mat_solve_dixon(x, m, a, b);
    if (empty)
    {
        fmpz_one(m);
    }
    if (!success)
    {
        if (strcmp(rest, "None") != 0)
        {
            result = error("expected None", line_number);
        }
    }
    else
    {
        size_t len = strlen(rest);
        if (strncmp(rest, "Some((", 6) != 0 || len < 8 || strcmp(rest + len - 2, "))") != 0)
        {
            result = error("expected Some((X, M))", line_number);
        }
        else
        {
            rest[len - 2] = '\0';
            char * inner = rest + 6;
            char * comma = strrchr(inner, ',');
            fmpz_mat_t px;
            fmpz_t pm;
            fmpz_init(pm);
            if (comma == NULL)
            {
                result = error("unreadable result", line_number);
            }
            else
            {
                *comma = '\0';
                if (!fmpz_mat_init_set_str_malachite(px, inner))
                {
                    result = error("unreadable X", line_number);
                }
                else
                {
                    if (fmpz_set_str(pm, comma + 2, 10) != 0)
                    {
                        result = error("unreadable M", line_number);
                    }
                    else if (!fmpz_mat_equal(px, x)
                             || fmpz_mat_nrows(px) != n || fmpz_mat_ncols(px) != k)
                    {
                        result = error("X differs", line_number);
                    }
                    else if (!fmpz_equal(pm, m))
                    {
                        result = error("M differs", line_number);
                    }
                    fmpz_mat_clear(px);
                }
            }
            fmpz_clear(pm);
        }
    }
    fmpz_clear(m);
    fmpz_mat_clear(x);
    fmpz_mat_clear(a);
    fmpz_mat_clear(b);
    return result;
}

int
run_fmpz_mat_solve_dixon(const char * arg)
{
    checked = 0;
    current_name = "fmpz_mat_solve_dixon";
    int result = for_each_line(arg, check_line);
    return result != 0 ? result : require_some_lines(current_name, checked);
}
