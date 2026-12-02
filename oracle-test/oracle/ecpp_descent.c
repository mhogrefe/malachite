/*
    Copyright © 2026 Mikhail Hogrefe

    Uses code adopted from the FLINT Library.

         Copyright © 2026 Fredrik Johansson

    This file is part of Malachite.

    Malachite is free software: you can redistribute it and/or modify it under the terms of the
    GNU Lesser General Public License (LGPL) as published by the Free Software Foundation; either
    version 3 of the License, or (at your option) any later version. See
    <https://www.gnu.org/licenses/>.

    Checks the descent of the class field tower modulo n of Malachite's ECPP prover against FLINT's
    ecpp module:

    - ecpp_root_mod_p: `ecpp_root_mod_p(z, p, n, seed) = Some(w)` or `= None`: w^p = z mod n, and
      FLINT's _rootmod_p (copied below, since it is static in ecpp/tower.c, FLINT 3.7.0-dev) must
      succeed exactly when Malachite does.
    - ecpp_weber_to_j: `ecpp_weber_to_j(g, d, n) = Some(j)` or `= None`, compared exactly with
      _weber_to_j (copied below); None is expected exactly when g = 0, where FLINT would abort, so
      FLINT is not run then.
    - ecpp_class_poly_tower: `ecpp_class_poly_tower(d, n, kummer, force_j, seed) = Some(j)` or
      `= None`: H_D(j) = 0 mod n (H_D from acb_modular_hilbert_class_poly), and
      _ecpp_class_poly_tower with the flags ECPP_TOWER_KUMMER and ECPP_TOWER_J must succeed exactly
      when Malachite does.

    The randomized modes cannot compare roots, since the two libraries use different random
    generators. All modes are strict: a nonempty line of any other shape is an error, and so is an
    input in which no line was checked.
*/

#include <stdint.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>

#include <flint/fmpz.h>
#include <flint/fmpz_mod.h>
#include <flint/fmpz_mod_poly.h>
#include <flint/fmpz_poly.h>
#include <flint/acb_modular.h>
#include <flint/ecpp.h>

#include "oracle.h"

static long descent_checked = 0;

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



/* w^p = z modulo n = 1 mod p (Adleman-Manders-Miller), z a p-th power */
static int
_rootmod_p(fmpz_t w, const fmpz_t z, slong p, flint_rand_t state, const fmpz_mod_ctx_t ctx)
{
    const fmpz * n = fmpz_mod_ctx_modulus(ctx);
    fmpz_t t, e, y, g, G, tmp, pw, m, Gi, cur, pw1;
    slong sv = 0, k, j, tries, digit;
    int result = 0;

    if (fmpz_is_zero(z))
    {
        fmpz_zero(w);
        return 1;
    }
    fmpz_init(t); fmpz_init(e); fmpz_init(y); fmpz_init(g); fmpz_init(G);
    fmpz_init(tmp); fmpz_init(pw); fmpz_init(m); fmpz_init(Gi); fmpz_init(cur); fmpz_init(pw1);

    fmpz_sub_ui(t, n, 1);
    while (fmpz_divisible_si(t, p))
    {
        fmpz_divexact_si(t, t, p);
        sv++;
    }
    if (sv == 0)
        goto cleanup;
    fmpz_set_ui(e, p);
    fmpz_invmod(e, e, t);
    fmpz_powm(w, z, e, n);
    fmpz_powm(y, z, t, n);
    if (fmpz_is_one(y))
    {
        result = 1;
        goto cleanup;
    }
    fmpz_mul_ui(tmp, e, p);
    fmpz_sub_ui(tmp, tmp, 1);
    fmpz_divexact(tmp, tmp, t);
    fmpz_powm(y, y, tmp, n);            /* y^k in the p-Sylow subgroup, a p-th power there */

    for (tries = 0; tries < 100; tries++)
    {
        fmpz_randm(g, state, n);
        fmpz_powm(G, g, t, n);
        fmpz_set(pw, G);
        for (j = 0; j < sv - 1; j++)
            fmpz_mod_pow_ui(pw, pw, p, ctx);
        if (!fmpz_is_one(pw) && !fmpz_is_zero(pw))
            break;
    }
    if (tries == 100)
        goto cleanup;
    /* pw1 = G^{p^{sv-1}}: an element of order p */
    fmpz_set(pw1, pw);
    fmpz_mod_inv(Gi, G, ctx);
    fmpz_zero(m);
    for (k = 0; k < sv; k++)
    {
        fmpz_powm(cur, Gi, m, n);
        fmpz_mod_mul(cur, cur, y, ctx);
        for (j = 0; j < sv - 1 - k; j++)
            fmpz_mod_pow_ui(cur, cur, p, ctx);
        /* cur = pw1^digit */
        fmpz_one(tmp);
        for (digit = 0; digit < p; digit++)
        {
            if (fmpz_equal(cur, tmp))
                break;
            fmpz_mod_mul(tmp, tmp, pw1, ctx);
        }
        if (digit == p)
            break;
        fmpz_set_ui(tmp, 1);
        for (j = 0; j < k; j++)
            fmpz_mul_ui(tmp, tmp, p);
        fmpz_addmul_ui(m, tmp, digit);
    }
    if (k == sv && fmpz_divisible_si(m, p))
    {
        fmpz_divexact_si(m, m, p);
        fmpz_powm(cur, Gi, m, n);
        fmpz_mod_mul(w, w, cur, ctx);
        fmpz_mod_pow_ui(cur, w, p, ctx);
        result = fmpz_equal(cur, z);
    }

cleanup:
    fmpz_clear(t); fmpz_clear(e); fmpz_clear(y); fmpz_clear(g); fmpz_clear(G);
    fmpz_clear(tmp); fmpz_clear(pw); fmpz_clear(m); fmpz_clear(Gi); fmpz_clear(cur); fmpz_clear(pw1);
    return result;
}

/* j from a root g of the class polynomial of the Weber invariant, mod n */
static void
_weber_to_j(fmpz_t j, const fmpz_t g, slong D, const fmpz_mod_ctx_t ctx)
{
    slong m = (slong) (((ulong) (-D)) >> 2);
    fmpz_t F, t;
    fmpz_init(F); fmpz_init(t);
    fmpz_mod_pow_ui(F, g, ((((ulong) (-D)) % 3) == 0) ? 2 : 6, ctx);
    if (m % 8 == 5)
        fmpz_mod_mul_ui(F, F, 64, ctx);
    else if (m % 8 == 3)
        fmpz_mod_pow_ui(F, F, 4, ctx);
    else if (m % 8 == 7)
    {
        fmpz_mod_mul_ui(F, F, 8, ctx);
        fmpz_mod_pow_ui(F, F, 4, ctx);
    }
    else
    {
        fmpz_mod_mul_ui(F, F, 8, ctx);
        fmpz_mod_mul(F, F, F, ctx);
    }
    if (m % 2 == 1)
        fmpz_mod_sub_ui(t, F, 16, ctx);
    else
        fmpz_mod_add_ui(t, F, 16, ctx);
    fmpz_mod_pow_ui(t, t, 3, ctx);
    fmpz_mod_inv(F, F, ctx);
    fmpz_mod_mul(j, t, F, ctx);
    fmpz_clear(F); fmpz_clear(t);
}

/* Reads `Some(x)` or `None` at p; returns 1 on success, setting *some. */
static int
read_option_at(const char * p, int * some, fmpz_t x)
{
    if (strcmp(p, "None") == 0)
    {
        *some = 0;
        return 1;
    }
    *some = 1;
    return expect(&p, "Some(") && read_fmpz_at(x, &p) && strcmp(p, ")") == 0;
}

static int
read_bool_at(int * b, const char ** p)
{
    if (expect(p, "true"))
    {
        *b = 1;
        return 1;
    }
    if (expect(p, "false"))
    {
        *b = 0;
        return 1;
    }
    return 0;
}

static int
check_ecpp_root_mod_p_line(char * line, int line_number)
{
    chomp(line);
    if (line[0] == '\0')
    {
        return 0;
    }
    char * start = line;
    if (!cut_prefix(&start, "ecpp_root_mod_p("))
    {
        return fail_line("ecpp_root_mod_p", line_number, "unrecognized line", line);
    }
    fmpz_t z, n, seed, x, y, t;
    fmpz_init(z); fmpz_init(n); fmpz_init(seed); fmpz_init(x); fmpz_init(y); fmpz_init(t);
    slong p;
    int some = 0;
    const char * q = start;
    fmpz_t pp;
    fmpz_init(pp);
    int ok = read_fmpz_at(z, &q) && expect(&q, ", ") && read_fmpz_at(pp, &q) && fmpz_fits_si(pp)
        && expect(&q, ", ") && read_fmpz_at(n, &q) && expect(&q, ", ") && read_fmpz_at(seed, &q)
        && expect(&q, ") = ") && read_option_at(q, &some, x) && fmpz_cmp_ui(n, 3) >= 0;
    p = ok ? fmpz_get_si(pp) : 0;
    int result = 0;
    if (!ok)
    {
        result = fail_line("ecpp_root_mod_p", line_number, "unrecognized line", line);
    }
    else
    {
        fmpz_mod_ctx_t ctx;
        flint_rand_t state;
        fmpz_mod_ctx_init(ctx, n);
        flint_rand_init(state);
        int flint_some = _rootmod_p(y, z, p, state, ctx);
        int valid = 1;
        if (some)
        {
            fmpz_powm_ui(t, x, p, n);
            valid = fmpz_sgn(x) >= 0 && fmpz_cmp(x, n) < 0 && fmpz_equal(t, z);
        }
        descent_checked += 1;
        if (!valid || flint_some != some)
        {
            flint_printf("error in ecpp_root_mod_p test, line %d (%s). FLINT: %d %{fmpz}\n  %s\n",
                         line_number, valid ? "status" : "not a root", flint_some, y, line);
            result = 1;
        }
        flint_rand_clear(state);
        fmpz_mod_ctx_clear(ctx);
    }
    fmpz_clear(z); fmpz_clear(n); fmpz_clear(seed); fmpz_clear(x); fmpz_clear(y); fmpz_clear(t);
    fmpz_clear(pp);
    return result;
}

static int
check_ecpp_weber_to_j_line(char * line, int line_number)
{
    chomp(line);
    if (line[0] == '\0')
    {
        return 0;
    }
    char * start = line;
    if (!cut_prefix(&start, "ecpp_weber_to_j("))
    {
        return fail_line("ecpp_weber_to_j", line_number, "unrecognized line", line);
    }
    fmpz_t g, dd, n, x, y;
    fmpz_init(g); fmpz_init(dd); fmpz_init(n); fmpz_init(x); fmpz_init(y);
    int some = 0;
    const char * q = start;
    int ok = read_fmpz_at(g, &q) && expect(&q, ", ") && read_fmpz_at(dd, &q) && fmpz_fits_si(dd)
        && expect(&q, ", ") && read_fmpz_at(n, &q) && expect(&q, ") = ")
        && read_option_at(q, &some, x) && fmpz_cmp_ui(n, 3) >= 0;
    int result = 0;
    if (!ok)
    {
        result = fail_line("ecpp_weber_to_j", line_number, "unrecognized line", line);
    }
    else
    {
        descent_checked += 1;
        if (fmpz_is_zero(g))
        {
            if (some)
            {
                flint_printf("error in ecpp_weber_to_j test, line %d: expected None\n  %s\n",
                             line_number, line);
                result = 1;
            }
        }
        else
        {
            fmpz_mod_ctx_t ctx;
            fmpz_mod_ctx_init(ctx, n);
            _weber_to_j(y, g, fmpz_get_si(dd), ctx);
            if (!some || !fmpz_equal(x, y))
            {
                flint_printf("error in ecpp_weber_to_j test, line %d. FLINT: %{fmpz}\n  %s\n",
                             line_number, y, line);
                result = 1;
            }
            fmpz_mod_ctx_clear(ctx);
        }
    }
    fmpz_clear(g); fmpz_clear(dd); fmpz_clear(n); fmpz_clear(x); fmpz_clear(y);
    return result;
}

static int
check_ecpp_class_poly_tower_line(char * line, int line_number)
{
    chomp(line);
    if (line[0] == '\0')
    {
        return 0;
    }
    char * start = line;
    if (!cut_prefix(&start, "ecpp_class_poly_tower("))
    {
        return fail_line("ecpp_class_poly_tower", line_number, "unrecognized line", line);
    }
    fmpz_t dd, n, seed, x, y, t;
    fmpz_init(dd); fmpz_init(n); fmpz_init(seed); fmpz_init(x); fmpz_init(y); fmpz_init(t);
    int kummer = 0, force_j = 0, some = 0;
    const char * q = start;
    int ok = read_fmpz_at(dd, &q) && fmpz_fits_si(dd) && expect(&q, ", ") && read_fmpz_at(n, &q)
        && expect(&q, ", ") && read_bool_at(&kummer, &q) && expect(&q, ", ")
        && read_bool_at(&force_j, &q) && expect(&q, ", ") && read_fmpz_at(seed, &q)
        && expect(&q, ") = ") && read_option_at(q, &some, x) && fmpz_cmp_ui(n, 3) >= 0;
    int result = 0;
    if (!ok)
    {
        result = fail_line("ecpp_class_poly_tower", line_number, "unrecognized line", line);
    }
    else
    {
        slong d = fmpz_get_si(dd);
        fmpz_mod_ctx_t ctx;
        flint_rand_t state;
        fmpz_mod_ctx_init(ctx, n);
        flint_rand_init(state);
        int flags = (kummer ? ECPP_TOWER_KUMMER : 0) | (force_j ? ECPP_TOWER_J : 0);
        int flint_some = _ecpp_class_poly_tower(y, d, flags, state, ctx);
        int valid = 1;
        if (some)
        {
            fmpz_poly_t h;
            fmpz_mod_poly_t hm;
            fmpz_poly_init(h);
            fmpz_mod_poly_init(hm, ctx);
            acb_modular_hilbert_class_poly(h, d);
            fmpz_mod_poly_set_fmpz_poly(hm, h, ctx);
            fmpz_mod_poly_evaluate_fmpz(t, hm, x, ctx);
            valid = fmpz_sgn(x) >= 0 && fmpz_cmp(x, n) < 0 && fmpz_is_zero(t);
            fmpz_mod_poly_clear(hm, ctx);
            fmpz_poly_clear(h);
        }
        descent_checked += 1;
        if (!valid || flint_some != some)
        {
            flint_printf("error in ecpp_class_poly_tower test, line %d (%s). FLINT: %d "
                         "%{fmpz}\n  %s\n", line_number, valid ? "status" : "not a root",
                         flint_some, y, line);
            result = 1;
        }
        flint_rand_clear(state);
        fmpz_mod_ctx_clear(ctx);
    }
    fmpz_clear(dd); fmpz_clear(n); fmpz_clear(seed); fmpz_clear(x); fmpz_clear(y); fmpz_clear(t);
    return result;
}

#define DESCENT_RUNNER(name, checker) \
    int \
    run_##name(const char * arg) \
    { \
        descent_checked = 0; \
        int result = for_each_line(arg, checker); \
        if (result != 0) \
        { \
            return result; \
        } \
        if (require_some_lines(#name, descent_checked)) \
        { \
            return 1; \
        } \
        flint_printf(#name ": %ld lines\n", descent_checked); \
        return 0; \
    }

DESCENT_RUNNER(ecpp_root_mod_p, check_ecpp_root_mod_p_line)
DESCENT_RUNNER(ecpp_weber_to_j, check_ecpp_weber_to_j_line)
DESCENT_RUNNER(ecpp_class_poly_tower, check_ecpp_class_poly_tower_line)
