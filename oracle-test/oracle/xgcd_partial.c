/*
    Copyright © 2026 Mikhail Hogrefe

    This file is part of Malachite.

    Malachite is free software: you can redistribute it and/or modify it under the terms of the
    GNU Lesser General Public License (LGPL) as published by the Free Software Foundation; either
    version 3 of the License, or (at your option) any later version. See
    <https://www.gnu.org/licenses/>.

    Diffs `extended_gcd_partial(r2, r1, l) = (co2, co1, r2_out, r1_out)` lines against
    fmpz_xgcd_partial. Both return a state (co2, co1, r2, r1) of the extended Euclidean algorithm:
    Malachite's is the first whose r1 is zero or at most l. FLINT's is usually the same state, but
    its word-level loop sometimes takes one step more, returning a state whose r2 is already at
    most l. In that case Malachite's state is accepted if its r2 is greater than l and one
    Euclidean step from it, (co2, co1, r2, r1) -> (co1, co2 - q co1, r1, r2 - q r1) with
    q = floor(r2 / r1), gives FLINT's state exactly; otherwise the states must be equal. In both
    cases Malachite's r2 must be greater than l unless the input's r1 is already zero or at most l,
    which rules out Malachite's state being one step late itself.
*/

#include <string.h>

#include "oracle.h"

static int
parse_fmpz_arg(char ** pp, fmpz_t out)
{
    char * p = *pp;
    char * end = strpbrk(p, ",)");
    if (end == NULL)
    {
        return 0;
    }
    char saved = *end;
    *end = '\0';
    fmpz_set_str(out, p, 10);
    *end = saved;
    *pp = (saved == ',') ? end + 2 : end + 1;
    return 1;
}

static int
check_xgcd_partial_line(char * line, int line_number)
{
    char * start = strstr(line, "extended_gcd_partial(");
    if (start == NULL)
    {
        return 0;
    }
    char * p = start + strlen("extended_gcd_partial(");
    int result = 0;
    fmpz_t r2, r1, l, co2, co1, e_co2, e_co1, e_r2, e_r1;
    fmpz_init(r2);
    fmpz_init(r1);
    fmpz_init(l);
    fmpz_init(co2);
    fmpz_init(co1);
    fmpz_init(e_co2);
    fmpz_init(e_co1);
    fmpz_init(e_r2);
    fmpz_init(e_r1);
    int ok = parse_fmpz_arg(&p, r2) && parse_fmpz_arg(&p, r1) && parse_fmpz_arg(&p, l);
    /* skip " = (" */
    p += 4;
    ok = ok && parse_fmpz_arg(&p, e_co2) && parse_fmpz_arg(&p, e_co1)
        && parse_fmpz_arg(&p, e_r2) && parse_fmpz_arg(&p, e_r1);
    if (!ok)
    {
        flint_printf("error in fmpz_xgcd_partial test, line %d: malformed line\n", line_number);
        result = 1;
    }
    else
    {
        /* Malachite stops at the first state with r1 at most l, so unless the input already
           meets the bound, its r2 must be greater than l. */
        int stops_late = !fmpz_is_zero(r1) && fmpz_cmp(r1, l) > 0 && fmpz_cmp(e_r2, l) <= 0;
        fmpz_xgcd_partial(co2, co1, r2, r1, l);
        int agree = fmpz_equal(co2, e_co2) && fmpz_equal(co1, e_co1) && fmpz_equal(r2, e_r2)
            && fmpz_equal(r1, e_r1);
        if (!agree && fmpz_cmp(r2, l) <= 0 && fmpz_cmp(e_r2, l) > 0 && !fmpz_is_zero(e_r1)
            && (fmpz_cmp(e_r1, l) <= 0))
        {
            /* FLINT went one step past Malachite's state: take that step from Malachite's. */
            fmpz_t q, s_r1, s_co1;
            fmpz_init(q);
            fmpz_init(s_r1);
            fmpz_init(s_co1);
            fmpz_fdiv_qr(q, s_r1, e_r2, e_r1);
            fmpz_set(s_co1, e_co2);
            fmpz_submul(s_co1, q, e_co1);
            agree = fmpz_equal(co2, e_co1) && fmpz_equal(co1, s_co1) && fmpz_equal(r2, e_r1)
                && fmpz_equal(r1, s_r1);
            fmpz_clear(q);
            fmpz_clear(s_r1);
            fmpz_clear(s_co1);
        }
        if (stops_late)
        {
            flint_printf("error in fmpz_xgcd_partial test, line %d: Malachite's r2 is at most l, "
                "so it went past the first remainder at most l\n", line_number);
            result = 1;
        }
        else if (!agree)
        {
            flint_printf("error in fmpz_xgcd_partial test, line %d. FLINT: (", line_number);
            fmpz_print(co2);
            flint_printf(", ");
            fmpz_print(co1);
            flint_printf(", ");
            fmpz_print(r2);
            flint_printf(", ");
            fmpz_print(r1);
            flint_printf(")\n");
            result = 1;
        }
    }
    fmpz_clear(r2);
    fmpz_clear(r1);
    fmpz_clear(l);
    fmpz_clear(co2);
    fmpz_clear(co1);
    fmpz_clear(e_co2);
    fmpz_clear(e_co1);
    fmpz_clear(e_r2);
    fmpz_clear(e_r1);
    return result;
}

int
run_fmpz_xgcd_partial(const char * arg)
{
    return for_each_line(arg, check_xgcd_partial_line);
}
