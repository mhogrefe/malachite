/*
    Copyright © 2026 Mikhail Hogrefe

    This file is part of Malachite.

    Malachite is free software: you can redistribute it and/or modify it under the terms of the GNU
    Lesser General Public License (LGPL) as published by the Free Software Foundation; either
    version 3 of the License, or (at your option) any later version. See
    <https://www.gnu.org/licenses/>.

    Oracles for Malachite's column partitions of `UnsignedMatrix`es, `NaturalMatrix`es, and
    `IntegerMatrix`es. The demos print `A.column_partition() = ([l, ...], p)` or
    `A.checked_column_partition(h) = Some(([l, ...], p))` or `= None`, where h is the height of A.

    The `fmpz_mat_col_partition` mode calls `fmpz_mat_col_partition` with `short_circuit` set to 0,
    and the `fmpz_mat_col_partition_checked` mode with `short_circuit` set to 1. FLINT numbers the
    classes from 1 in an order that depends on a hash of the columns, while Malachite numbers them
    from 0 in order of first appearance, so FLINT's labels are renumbered in order of first
    appearance before they are compared. With `short_circuit` set, FLINT returns 0 exactly when
    there are more classes than rows, which must be where Malachite prints `None`. For a matrix
    with no columns, `short_circuit` makes FLINT read the hash of a column that does not exist,
    so the checked mode requires `Some(([], 0))` there without calling FLINT.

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
static int checked_mode;

static int
error(const char * message, int line_number)
{
    flint_printf("error in %s test, line %d: %s\n", current_name, line_number, message);
    return 1;
}

/* Parses `([l, ...], p)` into labels and count; returns the number of labels, or -1. */
static slong
parse_partition(const char * s, slong ** labels, slong * count)
{
    if (strncmp(s, "([", 2) != 0)
    {
        return -1;
    }
    s += 2;
    slong cap = 16, len = 0;
    *labels = flint_malloc(cap * sizeof(slong));
    while (*s != ']')
    {
        char * end;
        long long v = strtoll(s, &end, 10);
        if (end == s)
        {
            flint_free(*labels);
            return -1;
        }
        if (len == cap)
        {
            cap *= 2;
            *labels = flint_realloc(*labels, cap * sizeof(slong));
        }
        (*labels)[len++] = v;
        s = end;
        if (strncmp(s, ", ", 2) == 0)
        {
            s += 2;
        }
        else if (*s != ']')
        {
            flint_free(*labels);
            return -1;
        }
    }
    s++;
    char * end;
    if (strncmp(s, ", ", 2) != 0)
    {
        flint_free(*labels);
        return -1;
    }
    *count = strtoll(s + 2, &end, 10);
    if (strcmp(end, ")") != 0)
    {
        flint_free(*labels);
        return -1;
    }
    return len;
}

static int
check_line(char * line, int line_number)
{
    line[strcspn(line, "\r\n")] = '\0';
    if (line[0] == '\0')
    {
        return 0;
    }
    const char * method = checked_mode ? ".checked_column_partition(" : ".column_partition() = ";
    char * at = strstr(line, method);
    if (at == NULL)
    {
        return error("unrecognized line", line_number);
    }
    *at = '\0';
    char * rest = at + strlen(method);
    checked++;
    if (checked_mode)
    {
        rest = strstr(rest, ") = ");
        if (rest == NULL)
        {
            return error("unrecognized line", line_number);
        }
        rest += 4;
    }
    fmpz_mat_t a;
    if (!fmpz_mat_init_set_str_malachite(a, line))
    {
        return error("unreadable input", line_number);
    }
    slong width = fmpz_mat_ncols(a);
    int result = 0;
    int expect_none = 0;
    slong * part = flint_malloc((width + 1) * sizeof(slong));
    slong p = 0;
    if (checked_mode)
    {
        if (width == 0)
        {
            p = 0;
        }
        else
        {
            p = fmpz_mat_col_partition(part, a, 1);
            expect_none = p == 0;
        }
    }
    else
    {
        p = fmpz_mat_col_partition(part, a, 0);
    }
    if (expect_none)
    {
        if (strcmp(rest, "None") != 0)
        {
            result = error("expected None", line_number);
        }
    }
    else
    {
        const char * printed = rest;
        if (checked_mode)
        {
            size_t len = strlen(rest);
            if (strncmp(rest, "Some(", 5) != 0 || len < 6 || rest[len - 1] != ')')
            {
                result = error("expected Some(...)", line_number);
                printed = NULL;
            }
            else
            {
                rest[len - 1] = '\0';
                printed = rest + 5;
            }
        }
        if (printed != NULL)
        {
            slong * labels;
            slong count;
            slong len = parse_partition(printed, &labels, &count);
            if (len < 0)
            {
                result = error("unreadable result", line_number);
            }
            else
            {
                if (len != width || count != p)
                {
                    result = error("the number of columns or classes differs", line_number);
                }
                else
                {
                    /* Renumber FLINT's classes, 1 to p, in order of first appearance. */
                    slong * renumber = flint_malloc((p + 1) * sizeof(slong));
                    for (slong i = 0; i <= p; i++)
                    {
                        renumber[i] = -1;
                    }
                    slong next = 0;
                    for (slong j = 0; j < width && result == 0; j++)
                    {
                        if (part[j] < 1 || part[j] > p)
                        {
                            result = error("FLINT label out of range", line_number);
                            break;
                        }
                        if (renumber[part[j]] == -1)
                        {
                            renumber[part[j]] = next++;
                        }
                        if (renumber[part[j]] != labels[j])
                        {
                            result = error("the partitions differ", line_number);
                        }
                    }
                    flint_free(renumber);
                }
                flint_free(labels);
            }
        }
    }
    flint_free(part);
    fmpz_mat_clear(a);
    return result;
}

static int
run(const char * arg, const char * name, int checked_)
{
    checked = 0;
    current_name = name;
    checked_mode = checked_;
    int result = for_each_line(arg, check_line);
    return result != 0 ? result : require_some_lines(name, checked);
}

int
run_fmpz_mat_col_partition(const char * arg)
{
    return run(arg, "fmpz_mat_col_partition", 0);
}

int
run_fmpz_mat_col_partition_checked(const char * arg)
{
    return run(arg, "fmpz_mat_col_partition_checked", 1);
}
