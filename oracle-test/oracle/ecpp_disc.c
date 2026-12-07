/*
    Copyright © 2026 Mikhail Hogrefe

    This file is part of Malachite.

    Malachite is free software: you can redistribute it and/or modify it under the terms of the
    GNU Lesser General Public License (LGPL) as published by the Free Software Foundation; either
    version 3 of the License, or (at your option) any later version. See
    <https://www.gnu.org/licenses/>.

    Diffs the number-theoretic helpers of Malachite's ECPP prover against FLINT's ecpp module:

    - ecpp_cornacchia: `ecpp_cornacchia(n, d, sqrt_d) = Some((t, v))` or `= None` against
      oracle_ecpp_cornacchia below: FLINT's ecpp_cornacchia, except that the remainder b is found
      with the exact Euclidean loop of Cohen's Algorithm 1.5.3 (the first remainder at most
      floor(sqrt(4n))). FLINT finds it with fmpz_xgcd_partial, whose word-level loop occasionally
      takes one step more, giving the next remainder and usually no solution; Malachite's
      extended_gcd_partial stops exactly, so it finds the solution in those cases.
    - ecpp_disc_table: `ecpp_disc_table(k, dmax, hmax, omax, costmax) = <summary>` against
      ecpp_disc_table on the first k odd primes. The summary is the table's length, an FNV-1a hash
      of the fields of all its entries (D, h, g, o, q0, nfac, the prime indices, and the bits of the
      cost, as little-endian 64-bit words), and its first 3 entries, `(D, h, g, o, q0, [indices],
      0x<cost bits>)`, as Malachite's test_util disc_table_summary writes it.
    - ecpp_disc_cost_n: `ecpp_disc_cost_n(D, h, o, veven, NULL | [n mod 5, n mod 7, n mod 11,
      n mod 13], bits) = 0x<cost bits>` against ecpp_disc_cost_n, which reads only D, h, and o of
      the discriminant.
    - ecpp_disc_use_tower: `ecpp_disc_use_tower(D, h, veven) = None | Some(Dt)` against
      ecpp_disc_use_tower, which reads only D and h; Dt is checked only when the tower is used.

    All four modes are strict: a nonempty line of any other shape is an error, and so is an input in
    which no line was checked.
*/

#include <stdint.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>

#include <flint/fmpz.h>
#include <flint/ulong_extras.h>
#include <flint/ecpp.h>

#include "oracle.h"

static long disc_checked = 0;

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

/* Reads an optionally negative decimal integer that fits in an slong at *p, advancing *p. */
static int
read_slong_at(slong * x, const char ** p)
{
    fmpz_t y;
    fmpz_init(y);
    int ok = read_fmpz_at(y, p) && fmpz_fits_si(y);
    if (ok)
    {
        *x = fmpz_get_si(y);
    }
    fmpz_clear(y);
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

int
oracle_ecpp_cornacchia(fmpz_t t, fmpz_t v, const fmpz_t n, slong D, const fmpz_t sqrtD)
{
    fmpz_t x0, a, b, l, r, absD;
    int result = 0;
    fmpz_init(x0);
    fmpz_init(a);
    fmpz_init(b);
    fmpz_init(l);
    fmpz_init(r);
    fmpz_init_set_si(absD, -D);
    /* x0 = sqrt(D) mod n, adjusted to have the parity of D */
    fmpz_mod(x0, sqrtD, n);
    if (fmpz_is_odd(x0) != (FLINT_ABS(D) % 2 == 1))
    {
        fmpz_sub(x0, n, x0);
    }
    /* Euclid on (2n, x0) until the remainder is at most l = floor(sqrt(4n)) */
    fmpz_mul_2exp(a, n, 1);
    fmpz_set(b, x0);
    fmpz_mul_2exp(l, n, 2);
    fmpz_sqrt(l, l);
    while (fmpz_cmp(b, l) > 0)
    {
        fmpz_mod(r, a, b);
        fmpz_swap(a, b);
        fmpz_swap(b, r);
    }
    /* b^2 + |D| v^2 = 4n ? */
    fmpz_mul(r, b, b);
    fmpz_mul_2exp(l, n, 2);
    fmpz_sub(r, l, r);
    if (fmpz_sgn(r) > 0 && fmpz_divisible(r, absD))
    {
        fmpz_divexact(r, r, absD);
        if (fmpz_is_square(r))
        {
            fmpz_sqrt(v, r);
            fmpz_set(t, b);
            result = 1;
        }
    }
    fmpz_clear(x0);
    fmpz_clear(a);
    fmpz_clear(b);
    fmpz_clear(l);
    fmpz_clear(r);
    fmpz_clear(absD);
    return result;
}

static int
check_ecpp_cornacchia_line(char * line, int line_number)
{
    chomp(line);
    if (line[0] == '\0')
    {
        return 0;
    }
    char * start = line;
    if (!cut_prefix(&start, "ecpp_cornacchia("))
    {
        return fail_line("ecpp_cornacchia", line_number, "unrecognized line", line);
    }
    fmpz_t n, sqrt_d, t, v, exp_t, exp_v;
    fmpz_init(n);
    fmpz_init(sqrt_d);
    fmpz_init(t);
    fmpz_init(v);
    fmpz_init(exp_t);
    fmpz_init(exp_v);
    slong d;
    const char * p = start;
    int some = 0;
    int ok = read_fmpz_at(n, &p) && expect(&p, ", ") && read_slong_at(&d, &p)
        && expect(&p, ", ") && read_fmpz_at(sqrt_d, &p) && expect(&p, ") = ");
    if (ok)
    {
        if (strcmp(p, "None") == 0)
        {
            some = 0;
        }
        else
        {
            some = 1;
            ok = expect(&p, "Some((") && read_fmpz_at(exp_t, &p) && expect(&p, ", ")
                && read_fmpz_at(exp_v, &p) && strcmp(p, "))") == 0;
        }
    }
    int result = 0;
    if (!ok)
    {
        result = fail_line("ecpp_cornacchia", line_number, "unrecognized line", line);
    }
    else
    {
        int flint_some = oracle_ecpp_cornacchia(t, v, n, d, sqrt_d);
        disc_checked += 1;
        if (flint_some != some || (some && (!fmpz_equal(t, exp_t) || !fmpz_equal(v, exp_v))))
        {
            flint_printf("error in ecpp_cornacchia test, line %d. FLINT: %d (%{fmpz}, %{fmpz})\n"
                "  %s\n", line_number, flint_some, t, v, line);
            result = 1;
        }
    }
    fmpz_clear(n);
    fmpz_clear(sqrt_d);
    fmpz_clear(t);
    fmpz_clear(v);
    fmpz_clear(exp_t);
    fmpz_clear(exp_v);
    return result;
}

static uint64_t fnv_hash;

static void
absorb(uint64_t x)
{
    for (int i = 0; i < 8; i++)
    {
        fnv_hash ^= (x >> (8 * i)) & 0xff;
        fnv_hash *= UINT64_C(0x100000001b3);
    }
}

static uint64_t
double_bits(double x)
{
    uint64_t b;
    memcpy(&b, &x, sizeof b);
    return b;
}

/* Appends the text of one discriminant to buf, as Malachite's disc_string writes it. */
static void
append_disc(char * buf, size_t size, const ecpp_disc_struct * d)
{
    size_t len = strlen(buf);
    len += snprintf(buf + len, size - len, "(%ld, %ld, %ld, %ld, %ld, [", (long) d->D, (long) d->h,
        (long) d->g, (long) d->o, (long) d->q0);
    for (slong i = 0; i < d->nfac; i++)
    {
        len += snprintf(buf + len, size - len, i == 0 ? "%u" : ", %u", (unsigned) d->fac[i]);
    }
    snprintf(buf + len, size - len, "], 0x%llx)", (unsigned long long) double_bits(d->cost));
}

static int
check_ecpp_disc_table_line(char * line, int line_number)
{
    chomp(line);
    if (line[0] == '\0')
    {
        return 0;
    }
    char * start = line;
    if (!cut_prefix(&start, "ecpp_disc_table("))
    {
        return fail_line("ecpp_disc_table", line_number, "unrecognized line", line);
    }
    const char * p = start;
    slong k, dmax, hmax, omax;
    int ok = read_slong_at(&k, &p) && expect(&p, ", ") && read_slong_at(&dmax, &p)
        && expect(&p, ", ") && read_slong_at(&hmax, &p) && expect(&p, ", ")
        && read_slong_at(&omax, &p) && expect(&p, ", ");
    double costmax = 0.0;
    if (ok)
    {
        char * end;
        costmax = strtod(p, &end);
        ok = end != p;
        p = end;
        ok = ok && expect(&p, ") = ") && k >= 0 && dmax >= 3;
    }
    if (!ok)
    {
        return fail_line("ecpp_disc_table", line_number, "unrecognized line", line);
    }
    ulong * primes = flint_malloc(FLINT_MAX(k, 1) * sizeof(ulong));
    ulong q = 2;
    for (slong i = 0; i < k; i++)
    {
        q = n_nextprime(q, 1);
        primes[i] = q;
    }
    ecpp_disc_struct * table;
    slong num = ecpp_disc_table(&table, primes, k, dmax, hmax, omax, costmax);
    fnv_hash = UINT64_C(0xcbf29ce484222325);
    for (slong i = 0; i < num; i++)
    {
        const ecpp_disc_struct * d = table + i;
        absorb((uint64_t) d->D);
        absorb((uint64_t) d->h);
        absorb((uint64_t) d->g);
        absorb((uint64_t) d->o);
        absorb((uint64_t) d->q0);
        absorb((uint64_t) d->nfac);
        for (slong j = 0; j < d->nfac; j++)
        {
            absorb((uint64_t) d->fac[j]);
        }
        absorb(double_bits(d->cost));
    }
    char summary[1024];
    snprintf(summary, sizeof summary, "%ld 0x%016llx [", (long) num,
        (unsigned long long) fnv_hash);
    for (slong i = 0; i < num && i < 3; i++)
    {
        if (i > 0)
        {
            strncat(summary, ", ", sizeof summary - strlen(summary) - 1);
        }
        append_disc(summary, sizeof summary, table + i);
    }
    strncat(summary, "]", sizeof summary - strlen(summary) - 1);
    disc_checked += 1;
    int result = 0;
    if (strcmp(summary, p) != 0)
    {
        flint_printf("error in ecpp_disc_table test, line %d. FLINT: %s\n  %s\n", line_number,
            summary, line);
        result = 1;
    }
    flint_free(table);
    flint_free(primes);
    return result;
}

static int
read_veven(int * veven, const char ** p)
{
    if (expect(p, "1"))
    {
        *veven = 1;
        return 1;
    }
    if (expect(p, "0"))
    {
        *veven = 0;
        return 1;
    }
    return 0;
}

static int
check_ecpp_disc_cost_n_line(char * line, int line_number)
{
    chomp(line);
    if (line[0] == '\0')
    {
        return 0;
    }
    char * start = line;
    if (!cut_prefix(&start, "ecpp_disc_cost_n("))
    {
        return fail_line("ecpp_disc_cost_n", line_number, "unrecognized line", line);
    }
    const char * p = start;
    ecpp_disc_struct d;
    memset(&d, 0, sizeof d);
    int veven = 0, have_residues = 0;
    ulong residues[4];
    slong bits;
    int ok = read_slong_at(&d.D, &p) && expect(&p, ", ") && read_slong_at(&d.h, &p)
        && expect(&p, ", ") && read_slong_at(&d.o, &p) && expect(&p, ", ")
        && read_veven(&veven, &p) && expect(&p, ", ");
    if (ok)
    {
        if (expect(&p, "NULL"))
        {
            have_residues = 0;
        }
        else
        {
            have_residues = 1;
            ok = expect(&p, "[");
            for (int i = 0; i < 4 && ok; i++)
            {
                slong r = 0;
                ok = (i == 0 || expect(&p, ", ")) && read_slong_at(&r, &p) && r >= 0;
                residues[i] = (ulong) r;
            }
            ok = ok && expect(&p, "]");
        }
    }
    unsigned long long expected = 0;
    ok = ok && expect(&p, ", ") && read_slong_at(&bits, &p) && expect(&p, ") = 0x");
    if (ok)
    {
        char * end;
        expected = strtoull(p, &end, 16);
        ok = end != p && *end == '\0';
    }
    if (!ok)
    {
        return fail_line("ecpp_disc_cost_n", line_number, "unrecognized line", line);
    }
    double cost = ecpp_disc_cost_n(&d, veven, have_residues ? residues : NULL, bits);
    disc_checked += 1;
    if (double_bits(cost) != expected)
    {
        flint_printf("error in ecpp_disc_cost_n test, line %d. FLINT: 0x%llx\n  %s\n",
            line_number, (unsigned long long) double_bits(cost), line);
        return 1;
    }
    return 0;
}

static int
check_ecpp_disc_use_tower_line(char * line, int line_number)
{
    chomp(line);
    if (line[0] == '\0')
    {
        return 0;
    }
    char * start = line;
    if (!cut_prefix(&start, "ecpp_disc_use_tower("))
    {
        return fail_line("ecpp_disc_use_tower", line_number, "unrecognized line", line);
    }
    const char * p = start;
    ecpp_disc_struct d;
    memset(&d, 0, sizeof d);
    int veven = 0, expected_use = 0;
    slong expected_dt = 0;
    int ok = read_slong_at(&d.D, &p) && expect(&p, ", ") && read_slong_at(&d.h, &p)
        && expect(&p, ", ") && read_veven(&veven, &p) && expect(&p, ") = ");
    if (ok)
    {
        if (expect(&p, "Some("))
        {
            expected_use = 1;
            ok = read_slong_at(&expected_dt, &p) && strcmp(p, ")") == 0;
        }
        else
        {
            ok = strcmp(p, "None") == 0;
        }
    }
    if (!ok)
    {
        return fail_line("ecpp_disc_use_tower", line_number, "unrecognized line", line);
    }
    slong dt;
    int use = ecpp_disc_use_tower(&d, veven, &dt);
    disc_checked += 1;
    if (use != expected_use || (use && dt != expected_dt))
    {
        if (use)
        {
            flint_printf("error in ecpp_disc_use_tower test, line %d. FLINT: Some(%wd)\n  %s\n",
                line_number, dt, line);
        }
        else
        {
            flint_printf("error in ecpp_disc_use_tower test, line %d. FLINT: None\n  %s\n",
                line_number, line);
        }
        return 1;
    }
    return 0;
}

#define DISC_RUNNER(name, checker) \
    int \
    run_##name(const char * arg) \
    { \
        disc_checked = 0; \
        int result = for_each_line(arg, checker); \
        if (result != 0) \
        { \
            return result; \
        } \
        if (require_some_lines(#name, disc_checked)) \
        { \
            return 1; \
        } \
        flint_printf(#name ": %ld lines\n", disc_checked); \
        return 0; \
    }

DISC_RUNNER(ecpp_cornacchia, check_ecpp_cornacchia_line)
DISC_RUNNER(ecpp_disc_table, check_ecpp_disc_table_line)
DISC_RUNNER(ecpp_disc_cost_n, check_ecpp_disc_cost_n_line)
DISC_RUNNER(ecpp_disc_use_tower, check_ecpp_disc_use_tower_line)
