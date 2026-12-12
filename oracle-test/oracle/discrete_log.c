/*
    Copyright © 2026 Mikhail Hogrefe

    This file is part of Malachite.

    Malachite is free software: you can redistribute it and/or modify it under the terms of the
    GNU Lesser General Public License (LGPL) as published by the Free Software Foundation; either
    version 3 of the License, or (at your option) any later version. See
    <https://www.gnu.org/licenses/>.

    The mode mod_discrete_log diffs `b.mod_discrete_log(a, m) = r` lines, and the same lines with
    `(&b)`, `&a`, and `&m`, where r is `Some(x)` or `None`: x must be the least x >= 0 with
    a^x = b mod m, and r is `None` exactly when there is none. FLINT has no discrete logarithm for
    an arbitrary modulus, so each line is checked the strongest way available:

    - For m < 2^40, against n_discrete_log_bsgs. FLINT throws when it finds no logarithm; the throw
      is caught, and then r must be `None`. Otherwise FLINT returns some logarithm x', not
      necessarily the least, so r must be `Some(x)` with a^x = b mod m, x congruent to x' modulo
      the multiplicative order of a, and x less than that order. For m = 1, where FLINT's table is
      not reduced and it finds nothing, r must be `Some(0)`.
    - For a prime m, against fmpz_mod_discrete_log_pohlig_hellman, which gives the logarithms of a
      and b to a primitive root g: x is the least solution of x log_g(a) = log_g(b) mod m - 1, and
      there is none exactly when gcd(log_g(a), m - 1) does not divide log_g(b) (or b is 0).
    - For a base a that is not invertible modulo m, m = m_1 m_2, where the primes of m_1 are those
      of m that divide a: the x less than the largest exponent K of a prime in m_1 are checked
      directly, and otherwise a solution needs b = 0 mod m_1 and is the least x >= K congruent to
      the logarithm modulo m_2, which is found as above.
    - For other moduli, a `Some(x)` must have a^x = b mod m and x less than K plus the
      multiplicative order of a modulo m_2, computed from FLINT's factorizations; a `None` cannot
      be checked, and the number of such lines is reported.

    The mode is strict: a nonempty line of any other shape is an error, and so is an input in which
    no line was checked.
*/

#include <setjmp.h>
#include <stdarg.h>
#include <stdlib.h>
#include <string.h>

#include <flint/fmpz.h>
#include <flint/fmpz_factor.h>
#include <flint/fmpz_mod.h>
#include <flint/nmod.h>
#include <flint/ulong_extras.h>

#include "oracle.h"

static long checked = 0;

static jmp_buf throw_env;

static int catching = 0;

/* While `catching` is set, a FLINT exception jumps back to the caller instead of aborting. */
static void
on_throw(flint_err_t exc, const char * msg, va_list ap)
{
    (void) exc;
    if (catching)
    {
        longjmp(throw_env, 1);
    }
    flint_printf("FLINT exception: ");
    flint_vprintf(msg, ap);
    abort();
}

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

static int
read_natural(fmpz_t x, const char * s, size_t len)
{
    if (len == 0 || (s[0] == '0' && len != 1))
    {
        return 0;
    }
    for (size_t i = 0; i < len; i++)
    {
        if (s[i] < '0' || s[i] > '9')
        {
            return 0;
        }
    }
    char * copy = flint_malloc(len + 1);
    memcpy(copy, s, len);
    copy[len] = '\0';
    int ok = fmpz_set_str(x, copy, 10) == 0;
    flint_free(copy);
    return ok;
}

/* Reads `Some(x)` into x and returns 1, reads `None` and returns 0, or returns -1. */
static int
read_option(fmpz_t x, const char * s)
{
    size_t len = strlen(s);
    if (strcmp(s, "None") == 0)
    {
        return 0;
    }
    if (len > 6 && strncmp(s, "Some(", 5) == 0 && s[len - 1] == ')'
        && read_natural(x, s + 5, len - 6))
    {
        return 1;
    }
    return -1;
}

static int
report(const char * mode, int line_number, const char * line, const char * why)
{
    flint_printf("error in %s test, line %d: %s\n  %s\n", mode, line_number, why, line);
    return 1;
}

static int
unrecognized(const char * mode, int line_number, const char * line)
{
    return report(mode, line_number, line, "unrecognized line");
}

/* The multiplicative order of a modulo m, for m > 1 and a coprime to m: the Carmichael function
   lambda(m) is computed from the factorization of m and reduced by its prime factors. */
static void
fmpz_multiplicative_order(fmpz_t order, const fmpz_t a, const fmpz_t m)
{
    fmpz_factor_t fac, lfac;
    fmpz_t lp, t, e;
    fmpz_init(lp);
    fmpz_init(t);
    fmpz_init(e);
    fmpz_factor_init(fac);
    fmpz_factor(fac, m);
    fmpz_one(order);
    for (slong i = 0; i < fac->num; i++)
    {
        ulong k = fac->exp[i];
        if (fmpz_equal_ui(fac->p + i, 2))
        {
            fmpz_one(lp);
            fmpz_mul_2exp(lp, lp, k < 3 ? k - 1 : k - 2);
        }
        else
        {
            fmpz_pow_ui(lp, fac->p + i, k - 1);
            fmpz_sub_ui(t, fac->p + i, 1);
            fmpz_mul(lp, lp, t);
        }
        fmpz_lcm(order, order, lp);
    }
    fmpz_factor_init(lfac);
    fmpz_factor(lfac, order);
    for (slong i = 0; i < lfac->num; i++)
    {
        for (;;)
        {
            fmpz_fdiv_qr(t, e, order, lfac->p + i);
            if (!fmpz_is_zero(e))
            {
                break;
            }
            fmpz_powm(e, a, t, m);
            if (!fmpz_is_one(e))
            {
                break;
            }
            fmpz_set(order, t);
        }
    }
    fmpz_factor_clear(lfac);
    fmpz_factor_clear(fac);
    fmpz_clear(lp);
    fmpz_clear(t);
    fmpz_clear(e);
}

static long unverified = 0;

/* Reads an operand that may be printed as `x`, `&x`, `(&x)`. */
static int
read_operand(fmpz_t x, const char * s, size_t len)
{
    if (len >= 3 && s[0] == '(' && s[1] == '&' && s[len - 1] == ')')
    {
        return read_natural(x, s + 2, len - 3);
    }
    if (len >= 1 && s[0] == '&')
    {
        return read_natural(x, s + 1, len - 1);
    }
    return read_natural(x, s, len);
}

/* The least logarithm of b to the base a modulo m, for a invertible modulo m, found with FLINT:
   returns 1 and sets x to it, returns 0 if there is none, or returns -1 if FLINT has no way to
   decide. Moduli of up to 40 bits use n_discrete_log_bsgs, whose throw when there is no logarithm
   is caught, with its result reduced modulo the order of a; prime moduli use
   fmpz_mod_discrete_log_pohlig_hellman, which gives the logarithms of a and b to a primitive root
   g, and x is the least solution of x log_g(a) = log_g(b) mod m - 1. order is set to the order of
   a. */
static int
expected_invertible_log(fmpz_t x, fmpz_t order, const fmpz_t b, const fmpz_t a, const fmpz_t m)
{
    if (fmpz_is_one(m))
    {
        fmpz_zero(x);
        fmpz_one(order);
        return 1;
    }
    fmpz_multiplicative_order(order, a, m);
    if (fmpz_bits(m) <= 40)
    {
        ulong bw = fmpz_get_ui(b), aw = fmpz_get_ui(a), mw = fmpz_get_ui(m);
        volatile int threw = 0;
        volatile ulong flint_x = 0;
        catching = 1;
        if (setjmp(throw_env) == 0)
        {
            flint_x = n_discrete_log_bsgs(bw, aw, mw);
        }
        else
        {
            threw = 1;
        }
        catching = 0;
        if (threw)
        {
            return 0;
        }
        fmpz_set_ui(x, flint_x);
        fmpz_mod(x, x, order);
        return 1;
    }
    if (!fmpz_is_prime(m))
    {
        return -1;
    }
    if (fmpz_is_zero(b))
    {
        return 0;
    }
    fmpz_t la, lb, pm1, g, t, u;
    fmpz_init(la);
    fmpz_init(lb);
    fmpz_init(pm1);
    fmpz_init(g);
    fmpz_init(t);
    fmpz_init(u);
    fmpz_mod_discrete_log_pohlig_hellman_t L;
    fmpz_mod_discrete_log_pohlig_hellman_init(L);
    fmpz_mod_discrete_log_pohlig_hellman_precompute_prime(L, m);
    fmpz_mod_discrete_log_pohlig_hellman_run(la, L, a);
    fmpz_mod_discrete_log_pohlig_hellman_run(lb, L, b);
    fmpz_mod_discrete_log_pohlig_hellman_clear(L);
    fmpz_sub_ui(pm1, m, 1);
    fmpz_gcd(g, la, pm1);
    fmpz_fdiv_qr(t, u, lb, g);
    int result = 0;
    if (fmpz_is_zero(u))
    {
        /* x = (lb / g) (la / g)^(-1) mod (p - 1) / g */
        fmpz_divexact(pm1, pm1, g);
        fmpz_divexact(la, la, g);
        if (fmpz_is_one(pm1))
        {
            fmpz_zero(x);
        }
        else
        {
            fmpz_invmod(u, la, pm1);
            fmpz_mul(u, u, t);
            fmpz_mod(x, u, pm1);
        }
        result = 1;
    }
    fmpz_clear(la);
    fmpz_clear(lb);
    fmpz_clear(pm1);
    fmpz_clear(g);
    fmpz_clear(t);
    fmpz_clear(u);
    return result;
}

/* The least logarithm of b to the base a modulo m, for any a, with the same return values as
   expected_invertible_log; order is set to the order of a modulo the part of m coprime to a. For a
   not invertible, let m_1 be the largest divisor of m whose primes all divide a, m_2 = m / m_1,
   and K the largest exponent of a prime in m_1: the x < K are checked directly, and otherwise a
   solution needs b = 0 mod m_1 and is the least x >= K congruent to the logarithm modulo m_2. */
static int
expected_log(fmpz_t x, fmpz_t order, ulong * k_max, const fmpz_t b, const fmpz_t a, const fmpz_t m)
{
    fmpz_t g;
    fmpz_init(g);
    fmpz_gcd(g, a, m);
    *k_max = 0;
    if (fmpz_is_one(g))
    {
        fmpz_clear(g);
        return expected_invertible_log(x, order, b, a, m);
    }
    fmpz_factor_t fac;
    fmpz_factor_init(fac);
    fmpz_factor(fac, m);
    fmpz_t m1, m2, pk, power, b2, a2;
    fmpz_init_set_ui(m1, 1);
    fmpz_init_set_ui(m2, 1);
    fmpz_init(pk);
    fmpz_init(power);
    fmpz_init(b2);
    fmpz_init(a2);
    for (slong i = 0; i < fac->num; i++)
    {
        fmpz_pow_ui(pk, fac->p + i, fac->exp[i]);
        if (fmpz_divisible(a, fac->p + i))
        {
            fmpz_mul(m1, m1, pk);
            *k_max = FLINT_MAX(*k_max, fac->exp[i]);
        }
        else
        {
            fmpz_mul(m2, m2, pk);
        }
    }
    int result = 0;
    fmpz_one(power);
    fmpz_mod(power, power, m);
    for (ulong i = 0; i < *k_max; i++)
    {
        if (fmpz_equal(power, b))
        {
            fmpz_set_ui(x, i);
            result = 1;
            goto done;
        }
        fmpz_mul(power, power, a);
        fmpz_mod(power, power, m);
    }
    if (!fmpz_divisible(b, m1))
    {
        result = 0;
        goto done;
    }
    fmpz_mod(b2, b, m2);
    fmpz_mod(a2, a, m2);
    result = expected_invertible_log(x, order, b2, a2, m2);
    if (result == 1 && fmpz_cmp_ui(x, *k_max) < 0)
    {
        /* x += ceil((K - x) / order) order */
        fmpz_t steps;
        fmpz_init_set_ui(steps, *k_max);
        fmpz_sub(steps, steps, x);
        fmpz_cdiv_q(steps, steps, order);
        fmpz_addmul(x, steps, order);
        fmpz_clear(steps);
    }
done:
    fmpz_factor_clear(fac);
    fmpz_clear(m1);
    fmpz_clear(m2);
    fmpz_clear(pk);
    fmpz_clear(power);
    fmpz_clear(b2);
    fmpz_clear(a2);
    fmpz_clear(g);
    return result;
}

static int
check_line(char * line, int line_number)
{
    static const char * mode = "mod_discrete_log";
    if (trim(line) == 0)
    {
        return 0;
    }
    const char * call = strstr(line, ".mod_discrete_log(");
    const char * comma = call == NULL ? NULL : strstr(call, ", ");
    const char * close = comma == NULL ? NULL : strstr(comma, ") = ");
    fmpz_t b, a, m, x, expected, order, t;
    fmpz_init(b);
    fmpz_init(a);
    fmpz_init(m);
    fmpz_init(x);
    fmpz_init(expected);
    fmpz_init(order);
    fmpz_init(t);
    int result = 0;
    int some = -1;
    const char * a_start = call == NULL ? NULL : call + strlen(".mod_discrete_log(");
    if (close == NULL || !read_operand(b, line, (size_t) (call - line))
        || !read_operand(a, a_start, (size_t) (comma - a_start))
        || !read_operand(m, comma + 2, (size_t) (close - comma - 2))
        || (some = read_option(x, close + 4)) < 0 || fmpz_is_zero(m) || fmpz_cmp(b, m) >= 0
        || fmpz_cmp(a, m) >= 0)
    {
        result = unrecognized(mode, line_number, line);
        goto cleanup;
    }
    checked++;
    ulong k_max;
    int known = expected_log(expected, order, &k_max, b, a, m);
    if (known == 1)
    {
        if (!some)
        {
            result = report(mode, line_number, line, "FLINT finds a logarithm");
        }
        else if (!fmpz_equal(x, expected))
        {
            char * s = fmpz_get_str(NULL, 10, expected);
            flint_printf("error in %s test, line %d: the least logarithm is %s\n  %s\n", mode,
                line_number, s, line);
            flint_free(s);
            result = 1;
        }
    }
    else if (known == 0)
    {
        if (some)
        {
            result = report(mode, line_number, line, "FLINT finds no logarithm");
        }
    }
    else if (!some)
    {
        unverified++;
    }
    else
    {
        /* Validate: a^x = b, and x is less than K plus the order of a modulo m_2 */
        fmpz_powm(t, a, x, m);
        fmpz_add_ui(order, order, k_max);
        if (!fmpz_equal(t, b))
        {
            result = report(mode, line_number, line, "a^x is not b");
        }
        else if (fmpz_cmp(x, order) >= 0)
        {
            result = report(mode, line_number, line, "x is too large to be the least logarithm");
        }
    }
cleanup:
    fmpz_clear(b);
    fmpz_clear(a);
    fmpz_clear(m);
    fmpz_clear(x);
    fmpz_clear(expected);
    fmpz_clear(order);
    fmpz_clear(t);
    return result;
}

int
run_mod_discrete_log(const char * arg)
{
    checked = 0;
    unverified = 0;
    flint_set_throw(on_throw);
    int result = for_each_line(arg, check_line);
    if (result != 0)
    {
        return result;
    }
    if (require_some_lines("mod_discrete_log", checked))
    {
        return 1;
    }
    flint_printf("mod_discrete_log: %ld lines (%ld None results with a composite modulus of more "
        "than 40 bits unverified)\n", checked, unverified);
    return 0;
}
