/*
    Copyright © 2026 Mikhail Hogrefe

    Uses code adopted from the FLINT Library.

         Copyright © 2026 Fredrik Johansson

    This file is part of Malachite.

    Malachite is free software: you can redistribute it and/or modify it under the terms of the
    GNU Lesser General Public License (LGPL) as published by the Free Software Foundation; either
    version 3 of the License, or (at your option) any later version. See
    <https://www.gnu.org/licenses/>.

    Checks the root finding of Malachite's ECPP prover against FLINT's ecpp module. The algorithms
    are randomized and the two libraries use different random generators, so the roots need not be
    the same; instead, each root Malachite finds is verified, and FLINT (with its own fixed-seed
    generator) must succeed exactly when Malachite does:

    - ecpp_cbrt_mod: `ecpp_cbrt_mod(z, n, seed) = Some(w)` or `= None`: w^3 = z mod n, against
      _cbrtmod (copied below, since it is static in ecpp/roots.c, FLINT 3.7.0-dev).
    - ecpp_root_radicals: `ecpp_root_radicals(f, n, seed) = Some(x)` or `= None`: f(x) = 0 mod n,
      against ecpp_root_radicals. For degree 4 the outcome depends on which root of the resolvent
      cubic is found, which is random, so disagreements in success are counted, not errors.
    - ecpp_poly_root: `ecpp_poly_root(f, n, seed) = Some(x)` or `= None`: f(x) = 0 mod n, against
      ecpp_poly_root.

    For n = 5, 11, 17 (n < 19, n = 2 mod 3) FLINT is not run in the polynomial modes: in its path
    for n = 2 mod 3, _root_cubic inverts 18 without reducing it modulo n, which is undefined there
    (and crashes for n = 11); Malachite's roots are still verified.

    f is a polynomial as Malachite displays it. All modes are strict: a nonempty line of any other
    shape is an error, and so is an input in which no line was checked.
*/

#include <stdint.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>

#include <flint/fmpz.h>
#include <flint/fmpz_mod.h>
#include <flint/fmpz_mod_poly.h>
#include <flint/fmpz_poly.h>
#include <flint/ecpp.h>

#include "oracle.h"

static long roots_checked = 0;
static long roots_disagree = 0;
static long roots_small = 0;

static void
chomp(char * line)
{
    size_t len = strlen(line);
    while (len > 0 && (line[len - 1] == '\n' || line[len - 1] == '\r'))
    {
        line[--len] = '\0';
    }
}

static int
cut_prefix(char ** line, const char * prefix)
{
    size_t len = strlen(prefix);
    if (strncmp(*line, prefix, len) != 0)
    {
        return 0;
    }
    *line += len;
    return 1;
}

static int
fail_line(const char * mode, int line_number, const char * what, const char * line)
{
    flint_printf("error in %s test, line %d: %s\n  %s\n", mode, line_number, what, line);
    return 1;
}

/* Reads an optionally negative decimal integer at *p into an fmpz, advancing *p. */
static int
read_fmpz_at(fmpz_t x, const char ** p)
{
    const char * q = *p;
    if (*q == '-')
    {
        q++;
    }
    if (*q < '0' || *q > '9')
    {
        return 0;
    }
    while (*q >= '0' && *q <= '9')
    {
        q++;
    }
    size_t l = q - *p;
    char * buf = malloc(l + 1);
    memcpy(buf, *p, l);
    buf[l] = '\0';
    int ok = fmpz_set_str(x, buf, 10) == 0;
    free(buf);
    *p = q;
    return ok;
}

static int
expect(const char ** p, const char * s)
{
    size_t len = strlen(s);
    if (strncmp(*p, s, len) != 0)
    {
        return 0;
    }
    *p += len;
    return 1;
}


/* w^3 = z for a cube z modulo n = 1 mod 3 (Adleman-Manders-Miller for r = 3) */
static int
_cbrtmod(fmpz_t w, const fmpz_t z, flint_rand_t state, const fmpz_mod_ctx_t ctx)
{
    const fmpz * n = fmpz_mod_ctx_modulus(ctx);
    fmpz_t t, e, y, g, G, tmp, pw;
    slong s = 0, k, j, tries;
    int result = 0;

    if (fmpz_is_zero(z))
    {
        fmpz_zero(w);
        return 1;
    }

    fmpz_init(t); fmpz_init(e); fmpz_init(y); fmpz_init(g); fmpz_init(G);
    fmpz_init(tmp); fmpz_init(pw);

    /* n - 1 = 3^s t */
    fmpz_sub_ui(t, n, 1);
    while (fmpz_divisible_si(t, 3))
    {
        fmpz_divexact_si(t, t, 3);
        s++;
    }
    if (s == 0)
        goto cleanup;

    /* w = z^e with 3 e = 1 mod t; then w^3 = z y^k, y = z^t of order | 3^{s-1} */
    fmpz_set_ui(e, 3);
    fmpz_invmod(e, e, t);
    fmpz_powm(w, z, e, n);
    fmpz_powm(y, z, t, n);
    if (fmpz_is_one(y))
    {
        result = 1;
        goto cleanup;
    }
    /* k = (3 e - 1) / t */
    fmpz_mul_ui(tmp, e, 3);
    fmpz_sub_ui(tmp, tmp, 1);
    fmpz_divexact(tmp, tmp, t);
    fmpz_powm(y, y, tmp, n);        /* y^k, in the 3-Sylow subgroup, a cube there */

    /* G = g^t of order 3^s for a non-cube g */
    for (tries = 0; tries < 100; tries++)
    {
        fmpz_randm(g, state, n);
        fmpz_powm(G, g, t, n);
        fmpz_set(pw, G);
        for (j = 0; j < s - 1; j++)
            fmpz_mod_pow_ui(pw, pw, 3, ctx);
        if (!fmpz_is_one(pw) && !fmpz_is_zero(pw))
            break;
    }
    if (tries == 100)
        goto cleanup;

    /*
        Discrete logarithm of y^k = G^{3 m} to base G (Pohlig-Hellman in a
        cyclic group of order 3^s, digit by digit); then w /= G^m.
    */
    {
        fmpz_t m, Gi, target, cur;
        slong digit;
        fmpz_init(m); fmpz_init(Gi); fmpz_init(target); fmpz_init(cur);
        fmpz_zero(m);           /* accumulates 3 m */
        fmpz_set(target, y);
        fmpz_mod_inv(Gi, G, ctx);
        for (k = 0; k < s; k++)
        {
            /* digit d: (target / G^{3m})^{3^{s-1-k}} = (G^{3^{s-1}})^d */
            fmpz_powm(cur, Gi, m, n);
            fmpz_mod_mul(cur, cur, target, ctx);
            for (j = 0; j < s - 1 - k; j++)
                fmpz_mod_pow_ui(cur, cur, 3, ctx);
            fmpz_set(pw, G);
            for (j = 0; j < s - 1; j++)
                fmpz_mod_pow_ui(pw, pw, 3, ctx);    /* element of order 3 */
            for (digit = 0; digit < 3; digit++)
            {
                if (fmpz_is_one(cur))
                    break;
                fmpz_mod_mul(cur, cur, pw, ctx);    /* multiply by pw^{-1}... use pw^2 = pw^{-1} */
                fmpz_mod_mul(cur, cur, pw, ctx);
            }
            if (digit == 3)
                break;
            fmpz_set_ui(tmp, 1);
            for (j = 0; j < k; j++)
                fmpz_mul_ui(tmp, tmp, 3);
            fmpz_addmul_ui(m, tmp, digit);
        }
        if (k == s && fmpz_divisible_si(m, 3))
        {
            fmpz_divexact_si(m, m, 3);
            fmpz_powm(cur, Gi, m, n);
            fmpz_mod_mul(w, w, cur, ctx);
            fmpz_mod_pow_ui(cur, w, 3, ctx);
            result = fmpz_equal(cur, z);
        }
        fmpz_clear(m); fmpz_clear(Gi); fmpz_clear(target); fmpz_clear(cur);
    }

cleanup:
    fmpz_clear(t); fmpz_clear(e); fmpz_clear(y); fmpz_clear(g); fmpz_clear(G);
    fmpz_clear(tmp); fmpz_clear(pw);
    return result;
}

/* Parses `<prefix>A, n, seed) = Some(x)` or `= None`, where A is a polynomial (if `poly`) or an
   integer; the polynomial text runs up to the first ", ". */
static int
parse_roots_line(char * line, const char * prefix, int poly, fmpz_poly_t f, fmpz_t z, fmpz_t n,
                 int * some, fmpz_t x)
{
    char * start = line;
    if (!cut_prefix(&start, prefix))
    {
        return 0;
    }
    const char * p = start;
    if (poly)
    {
        char * comma = strstr(start, ", ");
        if (comma == NULL)
        {
            return 0;
        }
        *comma = '\0';
        int ok = fmpz_poly_set_str_malachite(f, start);
        *comma = ',';
        if (!ok)
        {
            return 0;
        }
        p = comma;
    }
    else if (!read_fmpz_at(z, &p))
    {
        return 0;
    }
    fmpz_t seed;
    fmpz_init(seed);
    int ok = expect(&p, ", ") && read_fmpz_at(n, &p) && expect(&p, ", ")
        && read_fmpz_at(seed, &p) && expect(&p, ") = ");
    fmpz_clear(seed);
    if (!ok)
    {
        return 0;
    }
    if (strcmp(p, "None") == 0)
    {
        *some = 0;
        return 1;
    }
    *some = 1;
    return expect(&p, "Some(") && read_fmpz_at(x, &p) && strcmp(p, ")") == 0;
}

static int
check_roots_line(char * line, int line_number, const char * mode, const char * prefix, int kind)
{
    chomp(line);
    if (line[0] == '\0')
    {
        return 0;
    }
    fmpz_poly_t f;
    fmpz_t z, n, x, y, t;
    fmpz_poly_init(f);
    fmpz_init(z);
    fmpz_init(n);
    fmpz_init(x);
    fmpz_init(y);
    fmpz_init(t);
    int some = 0;
    int result = 0;
    if (!parse_roots_line(line, prefix, kind != 0, f, z, n, &some, x) || fmpz_cmp_ui(n, 3) < 0)
    {
        result = fail_line(mode, line_number, "unrecognized line", line);
    }
    else
    {
        fmpz_mod_ctx_t ctx;
        fmpz_mod_poly_t fm;
        flint_rand_t state;
        fmpz_mod_ctx_init(ctx, n);
        fmpz_mod_poly_init(fm, ctx);
        flint_rand_init(state);
        int flint_some;
        int valid = 1;
        if (kind == 0)
        {
            flint_some = _cbrtmod(y, z, state, ctx);
            if (some)
            {
                fmpz_powm_ui(t, x, 3, n);
                valid = fmpz_cmp(x, n) < 0 && fmpz_sgn(x) >= 0 && fmpz_equal(t, z);
            }
        }
        else
        {
            fmpz_mod_poly_set_fmpz_poly(fm, f, ctx);
            if (fmpz_cmp_ui(n, 19) < 0 && fmpz_fdiv_ui(n, 3) == 2)
            {
                /* in its path for n = 2 mod 3, FLINT's _root_cubic inverts 18 without reducing it
                   modulo n, which is undefined for n < 19 (it crashes for n = 11), so FLINT is not
                   run; Malachite's root is still verified */
                flint_some = some;
                roots_small += 1;
            }
            else if (kind == 1)
            {
                flint_some = ecpp_root_radicals(y, fm, state, ctx);
            }
            else
            {
                flint_some = ecpp_poly_root(y, fm, state, ctx);
            }
            if (some)
            {
                fmpz_mod_poly_evaluate_fmpz(t, fm, x, ctx);
                valid = fmpz_cmp(x, n) < 0 && fmpz_sgn(x) >= 0 && fmpz_is_zero(t);
            }
        }
        roots_checked += 1;
        if (!valid)
        {
            flint_printf("error in %s test, line %d: not a root\n  %s\n", mode, line_number,
                         line);
            result = 1;
        }
        else if (flint_some != some)
        {
            if (kind == 1 && fmpz_poly_degree(f) == 4)
            {
                roots_disagree += 1;
            }
            else
            {
                flint_printf("error in %s test, line %d. FLINT: %d %{fmpz}\n  %s\n", mode,
                             line_number, flint_some, y, line);
                result = 1;
            }
        }
        flint_rand_clear(state);
        fmpz_mod_poly_clear(fm, ctx);
        fmpz_mod_ctx_clear(ctx);
    }
    fmpz_poly_clear(f);
    fmpz_clear(z);
    fmpz_clear(n);
    fmpz_clear(x);
    fmpz_clear(y);
    fmpz_clear(t);
    return result;
}

static int
check_ecpp_cbrt_mod_line(char * line, int line_number)
{
    return check_roots_line(line, line_number, "ecpp_cbrt_mod", "ecpp_cbrt_mod(", 0);
}

static int
check_ecpp_root_radicals_line(char * line, int line_number)
{
    return check_roots_line(line, line_number, "ecpp_root_radicals", "ecpp_root_radicals(", 1);
}

static int
check_ecpp_poly_root_line(char * line, int line_number)
{
    return check_roots_line(line, line_number, "ecpp_poly_root", "ecpp_poly_root(", 2);
}

#define ROOTS_RUNNER(name, checker) \
    int \
    run_##name(const char * arg) \
    { \
        roots_checked = 0; \
        roots_disagree = 0; \
        roots_small = 0; \
        int result = for_each_line(arg, checker); \
        if (result != 0) \
        { \
            return result; \
        } \
        if (require_some_lines(#name, roots_checked)) \
        { \
            return 1; \
        } \
        flint_printf(#name ": %ld lines (degree-4 success disagreements: %ld; " \
                     "n = 5, 11, 17, FLINT not run: %ld)\n", roots_checked, roots_disagree, \
                     roots_small); \
        return 0; \
    }

ROOTS_RUNNER(ecpp_cbrt_mod, check_ecpp_cbrt_mod_line)
ROOTS_RUNNER(ecpp_root_radicals, check_ecpp_root_radicals_line)
ROOTS_RUNNER(ecpp_poly_root, check_ecpp_poly_root_line)
