/*
    Copyright © 2027 Mikhail Hogrefe

    This file is part of Malachite.

    Malachite is free software: you can redistribute it and/or modify it under the terms of the
    GNU Lesser General Public License (LGPL) as published by the Free Software Foundation; either
    version 3 of the License, or (at your option) any later version. See
    <https://www.gnu.org/licenses/>.

    Diffs BigExponentFloat's beta function and its logarithms against FLINT's arb ball arithmetic. The
    mode `arf_beta` accepts lines of the forms

    - `X.beta_prec_round(Y, p, rm) = (Z, O)` and `X.beta_prec(Y, p) = (Z, O)`;
    - `BigExponentFloat::beta_rational_prec_round(Q, R, p, rm) = (Z, O)` and
      `BigExponentFloat::beta_rational_prec(Q, R, p) = (Z, O)`;
    - `X.beta_big_exponent_float_rational_prec_round(Q, p, rm) = (Z, O)` and
      `X.beta_big_exponent_float_rational_prec(Q, p) = (Z, O)`;
    - the same with `ln_beta` instead of `beta`;
    - the same with `ln_abs_beta` instead of `beta`, and results of the form `(Z, S, O)`;

    where X, Y, and Z are BigExponentFloats in Malachite's exact hexadecimal format and Q and R are
    Rationals written as `a/b` or `a`. S is `true` or `false`.

    The special cases follow Malachite's documentation: B(x, y) is NaN if an argument is NaN, 0,
    -infinity, or a negative integer; if an argument is infinity, B(x, y) is 0 if the other one is
    positive, and NaN otherwise. Otherwise, if neither argument is an integer and their sum is a
    nonpositive integer, B(x, y) is exactly 0.

    If an argument is a positive integer n <= 64 and the exponent of the other one, x, is not very
    large or small, B(x, n) = (n - 1)! / (x(x + 1)...(x + n - 1)) is rounded exactly, with fmpq
    arithmetic.

    Otherwise B(x, y) is evaluated as exp(lgamma(x) + lgamma(y) - lgamma(x + y)) if both arguments
    are positive, and as gamma(x) gamma(y) rgamma(x + y) if not. The result is rounded by bracketing
    it between consecutive numbers with one more bit than the target precision, each comparison being
    the sign of a ball difference, with the working precision doubling while a comparison is
    undecided.

    `ln_abs_beta` gives the logarithm of |B(x, y)| and whether B(x, y) is positive, and `ln_beta` the
    logarithm of B(x, y), which is NaN if B(x, y) is negative. The logarithm is infinity if an argument
    is 0 and the other one is finite and not a negative integer, and -infinity where B(x, y) is 0. Where
    B(x, y) is NaN, so is the logarithm, and the sign is `true` wherever B(x, y) is NaN, infinite, or 0.
    The logarithm is the difference of the logarithms of the gamma functions if both arguments are
    positive, and that of the ball or fraction for |B(x, y)| if not. It is rounded in the same way, and
    it is exactly 0 if x = y = 1.

    The bracketing never decides if B(x, y) is a number with prec + 1 bits; like Malachite, the
    oracle relies on that being impossible in the remaining cases.

    The working precision must exceed the absolute values of the exponents of the arguments, so a
    line with a very large or very small argument fails with "working precision limit reached".

    Any other nonempty line is an error, as is an input with no lines at all.
*/

#include <stdlib.h>
#include <string.h>

/* mpfr.h comes first, so that arf.h declares its MPFR conversions. */
#include <mpfr.h>

#include <flint/arb.h>
#include <flint/arf.h>
#include <flint/fmpq.h>
#include <flint/fmpz.h>

#include "oracle.h"

#define MAX_ARGS 4
#define MAX_PREC (1L << 18)
/* The largest positive integer n for which B(x, n) is computed as a quotient, if the exponent of x is
   at most MAX_RATIONAL_EXPONENT in absolute value. */
#define MAX_RATIONAL_N 64
#define MAX_RATIONAL_EXPONENT 100000

static long checked;

static int
report(int line_number, const char * what)
{
    flint_printf("line %d: %s\n", line_number, what);
    return 1;
}

/* Splits `s` at the first occurrence of `sep`, returning the text after it, or NULL. */
static char *
split(char * s, const char * sep)
{
    char * p = strstr(s, sep);
    if (p == NULL)
        return NULL;
    *p = '\0';
    return p + strlen(sep);
}

/* The rounding mode named `s`. `Exact` maps to rounding down and sets `*exact`. Returns 0 on
   success. */
static int
parse_rm(const char * s, arf_rnd_t * rnd, int * exact)
{
    *exact = 0;
    if (strcmp(s, "Floor") == 0)
        *rnd = ARF_RND_FLOOR;
    else if (strcmp(s, "Ceiling") == 0)
        *rnd = ARF_RND_CEIL;
    else if (strcmp(s, "Down") == 0)
        *rnd = ARF_RND_DOWN;
    else if (strcmp(s, "Up") == 0)
        *rnd = ARF_RND_UP;
    else if (strcmp(s, "Nearest") == 0)
        *rnd = ARF_RND_NEAR;
    else if (strcmp(s, "Exact") == 0)
    {
        *rnd = ARF_RND_DOWN;
        *exact = 1;
    }
    else
        return -1;
    return 0;
}

static const char *
ordering_name(int c)
{
    return c < 0 ? "Less" : c > 0 ? "Greater" : "Equal";
}

/* Parses a Rational written as `a/b` or `a`, in lowest terms with b > 0. Returns 0 on success. */
static int
parse_rational(fmpq_t q, const char * s)
{
    char buf[4096];
    size_t n = strlen(s);
    if (n == 0 || n >= sizeof(buf))
        return -1;
    memcpy(buf, s, n + 1);
    char * slash = strchr(buf, '/');
    if (slash != NULL)
        *slash = '\0';
    if (fmpz_set_str(fmpq_numref(q), buf, 10) != 0)
        return -1;
    if (slash == NULL)
        fmpz_one(fmpq_denref(q));
    else if (fmpz_set_str(fmpq_denref(q), slash + 1, 10) != 0 || fmpz_sgn(fmpq_denref(q)) <= 0)
        return -1;
    fmpq_t c;
    fmpq_init(c);
    fmpq_set(c, q);
    fmpq_canonicalise(c);
    int ok = fmpq_equal(c, q);
    fmpq_clear(c);
    return ok ? 0 : -1;
}

/* An argument: an arf_t, or a Rational if `rational`. */
typedef struct
{
    int rational;
    arf_t a;
    fmpq_t q;
} value_t;

static void
value_init(value_t * v)
{
    v->rational = 0;
    arf_init(v->a);
    fmpq_init(v->q);
}

static void
value_clear(value_t * v)
{
    arf_clear(v->a);
    fmpq_clear(v->q);
}

static int
value_is_nan(const value_t * v)
{
    return !v->rational && arf_is_nan(v->a);
}

static int
value_is_inf(const value_t * v)
{
    return !v->rational && arf_is_inf(v->a);
}

static int
value_sgn(const value_t * v)
{
    return v->rational ? fmpq_sgn(v->q) : arf_sgn(v->a);
}

/* Whether the finite value v is an integer. */
static int
value_is_int(const value_t * v)
{
    return v->rational ? fmpz_is_one(fmpq_denref(v->q)) : arf_is_int(v->a);
}

/* Whether the absolute value of the exponent of v, which is an arf_t, is greater than n. */
static int
exponent_exceeds(const value_t * v, slong n)
{
    return fmpz_cmp_si(ARF_EXPREF(v->a), n) > 0 || fmpz_cmp_si(ARF_EXPREF(v->a), -n) < 0;
}

/* Sets q to the finite value v, unless its exponent is too large in absolute value. Returns whether
   q was set. */
static int
value_get_fmpq(fmpq_t q, const value_t * v)
{
    if (v->rational)
    {
        fmpq_set(q, v->q);
        return 1;
    }
    if (!arf_is_zero(v->a)
        && exponent_exceeds(v, MAX_RATIONAL_EXPONENT))
        return 0;
    arf_get_fmpq(q, v->a);
    return 1;
}

/* Whether the sum of the finite values x and y, neither of which is an integer, is a nonpositive
   integer. A number with a large exponent isn't an integer only if it has more bits than that, and
   the sum with a tiny number isn't an integer, unless the other number has that many bits. */
static int
sum_is_nonpositive_int(const value_t * x, const value_t * y)
{
    if (!x->rational && !y->rational)
    {
        slong bits = arf_bits(x->a) + arf_bits(y->a) + 2;
        arf_t t;
        arf_init(t);
        int inexact = arf_add(t, x->a, y->a, bits, ARF_RND_DOWN);
        int ok = !inexact && arf_sgn(t) <= 0 && arf_is_int(t);
        arf_clear(t);
        return ok;
    }
    fmpq_t a, b;
    fmpq_init(a);
    fmpq_init(b);
    int ok = 0;
    if (value_get_fmpq(a, x) && value_get_fmpq(b, y))
    {
        fmpq_add(a, a, b);
        ok = fmpq_sgn(a) <= 0 && fmpz_is_one(fmpq_denref(a));
    }
    fmpq_clear(a);
    fmpq_clear(b);
    return ok;
}

/* The ball enclosing v, with a relative radius of about 2^(-wp) for a Rational. */
static void
value_ball(arb_t r, const value_t * v, slong wp)
{
    if (v->rational)
        arb_set_fmpq(r, v->q, wp);
    else
        arb_set_arf(r, v->a);
}

/* Rounds q to `prec` bits, returning the ordering of the result relative to q. */
static int
round_rational(arf_t z, const fmpq_t q, slong prec, arf_rnd_t rnd)
{
    arf_set_fmpq(z, q, prec, rnd);
    fmpq_t t;
    fmpq_init(t);
    arf_get_fmpq(t, z);
    int c = fmpq_cmp(t, q);
    fmpq_clear(t);
    return c < 0 ? -1 : c > 0;
}

/* If y is a positive integer n <= MAX_RATIONAL_N and x isn't very large or small, sets z to B(x, n)
   and returns 1. Otherwise returns 0. */
static int
rational_beta(fmpq_t z, const value_t * x, const value_t * y)
{
    fmpq_t a, b;
    fmpq_init(a);
    fmpq_init(b);
    int ok = 0;
    if (value_get_fmpq(b, y) && fmpz_is_one(fmpq_denref(b)) && fmpq_sgn(b) > 0
        && fmpz_cmp_ui(fmpq_numref(b), MAX_RATIONAL_N) <= 0 && value_get_fmpq(a, x))
    {
        ulong n = fmpz_get_ui(fmpq_numref(b));
        fmpq_t p;
        fmpz_t f;
        fmpq_init(p);
        fmpz_init(f);
        fmpq_one(p);
        for (ulong k = 0; k < n; k++)
        {
            fmpq_mul(p, p, a);
            fmpq_add_si(a, a, 1);
        }
        fmpz_fac_ui(f, n - 1);
        fmpq_inv(p, p);
        fmpq_mul_fmpz(z, p, f);
        fmpq_clear(p);
        fmpz_clear(f);
        ok = 1;
    }
    fmpq_clear(a);
    fmpq_clear(b);
    return ok;
}

/* An upper bound for the absolute value of the exponent of the nonzero finite value v, or a number
   greater than MAX_PREC. */
static slong
exponent_bound(const value_t * v)
{
    if (v->rational)
        return fmpz_bits(fmpq_numref(v->q)) + fmpz_bits(fmpq_denref(v->q));
    if (exponent_exceeds(v, MAX_PREC))
        return MAX_PREC + 1;
    return FLINT_ABS(fmpz_get_si(ARF_EXPREF(v->a)));
}

/* Enclosures of x, y, and x + y */
static void
argument_balls(arb_t a, arb_t b, arb_t s, const value_t * x, const value_t * y, slong wp)
{
    value_ball(a, x, wp);
    value_ball(b, y, wp);
    if (x->rational && y->rational)
    {
        fmpq_t t;
        fmpq_init(t);
        fmpq_add(t, x->q, y->q);
        arb_set_fmpq(s, t, wp);
        fmpq_clear(t);
    }
    else
        arb_add(s, a, b, wp);
}

/* An enclosure of ln B(x, y), where x and y are positive */
static void
ln_positive_beta_ball(arb_t r, const value_t * x, const value_t * y, slong wp)
{
    arb_t a, b, s;
    arb_init(a);
    arb_init(b);
    arb_init(s);
    argument_balls(a, b, s, x, y, wp);
    arb_lgamma(a, a, wp);
    arb_lgamma(b, b, wp);
    arb_lgamma(s, s, wp);
    arb_add(a, a, b, wp);
    arb_sub(r, a, s, wp);
    arb_clear(a);
    arb_clear(b);
    arb_clear(s);
}

/* An enclosure of B(x, y) */
static void
beta_ball(arb_t r, const value_t * x, const value_t * y, slong wp)
{
    arb_t a, b, s;
    arb_init(a);
    arb_init(b);
    arb_init(s);
    if (value_sgn(x) > 0 && value_sgn(y) > 0)
    {
        ln_positive_beta_ball(r, x, y, wp);
        arb_exp(r, r, wp);
    }
    else
    {
        argument_balls(a, b, s, x, y, wp);
        arb_gamma(a, a, wp);
        arb_gamma(b, b, wp);
        arb_rgamma(s, s, wp);
        arb_mul(a, a, b, wp);
        arb_mul(r, a, s, wp);
    }
    arb_clear(a);
    arb_clear(b);
    arb_clear(s);
}

/* An enclosure of ln |B(x, y)|, which sets `*positive` to whether B(x, y) is positive if that is known,
   and otherwise is not finite */
static void
ln_abs_beta_ball(arb_t r, int * positive, const value_t * x, const value_t * y, slong wp)
{
    if (value_sgn(x) > 0 && value_sgn(y) > 0)
    {
        ln_positive_beta_ball(r, x, y, wp);
        *positive = 1;
        return;
    }
    beta_ball(r, x, y, wp);
    if (!arb_is_finite(r) || arb_contains_zero(r))
    {
        arb_indeterminate(r);
        return;
    }
    *positive = arb_is_positive(r);
    arb_abs(r, r);
    arb_log(r, r, wp);
}

/* The neighbor of the nonzero a, which has at most q bits, among the numbers with q bits: above it
   if `up`, and below it otherwise. */
static void
neighbor(arf_t r, const arf_t a, slong q, int up)
{
    fmpz_t e;
    fmpz_init(e);
    fmpz_set(e, ARF_EXPREF(a));
    fmpz_sub_ui(e, e, q + 10);
    arf_t tiny;
    arf_init(tiny);
    arf_one(tiny);
    arf_mul_2exp_fmpz(tiny, tiny, e);
    if (up)
    {
        arf_add(r, a, tiny, ARF_PREC_EXACT, ARF_RND_DOWN);
        arf_set_round(r, r, q, ARF_RND_CEIL);
    }
    else
    {
        arf_sub(r, a, tiny, ARF_PREC_EXACT, ARF_RND_DOWN);
        arf_set_round(r, r, q, ARF_RND_FLOOR);
    }
    arf_clear(tiny);
    fmpz_clear(e);
}

/* The sign of m - w if the ball m excludes w, and 2 otherwise. */
static int
sign_of_difference(const arb_t m, const arf_t w, slong wp)
{
    arb_t t;
    arb_init(t);
    arb_sub_arf(t, m, w, wp);
    int s = arb_is_positive(t) ? 1 : arb_is_negative(t) ? -1 : 2;
    arb_clear(t);
    return s;
}

/* Rounds B(x, y), or ln |B(x, y)| if `ln` is set, to `prec` bits, where it is finite and not 0. If `ln`
   is set, `*positive` is set to whether B(x, y) is positive, and if `exact` is not NULL, B(x, y) is
   `*exact`. Consecutive numbers a < b with prec + 1 bits are found such that a < the value < b; every
   number strictly between a and b rounds like their midpoint c, and the rounded value is outside
   (a, b), so its ordering is its comparison with c. Returns the ordering, or 2 if the working precision
   grew too large. */
static int
round_beta(arf_t z, int * positive, const value_t * x, const value_t * y, const fmpq * exact, int ln,
    slong prec, arf_rnd_t rnd)
{
    slong q = prec + 1;
    slong ex = exponent_bound(x);
    slong ey = exponent_bound(y);
    slong e = FLINT_MAX(ex, ey);
    if (e > MAX_PREC)
        return 2;
    arb_t m;
    arf_t a, b, c;
    arb_init(m);
    arf_init(a);
    arf_init(b);
    arf_init(c);
    int result = 2;
    for (slong wp = prec + 2 * e + 64; result == 2 && wp <= 8 * MAX_PREC; wp *= 2)
    {
        if (!ln)
            beta_ball(m, x, y, wp + 64);
        else if (exact == NULL)
            ln_abs_beta_ball(m, positive, x, y, wp + 64);
        else
        {
            arb_set_fmpq(m, exact, wp + 64);
            *positive = arb_is_positive(m);
            arb_abs(m, m);
            arb_log(m, m, wp + 64);
        }
        if (!arb_is_finite(m) || arb_contains_zero(m))
            continue;
        arf_set_round(a, arb_midref(m), q, ARF_RND_FLOOR);
        for (int step = 0; step < 8; step++)
        {
            int sa = sign_of_difference(m, a, wp + 64);
            if (sa == 2 || sa == 0)
                break;
            if (sa < 0)
            {
                neighbor(a, a, q, 0);
                continue;
            }
            neighbor(b, a, q, 1);
            int sb = sign_of_difference(m, b, wp + 64);
            if (sb == 2 || sb == 0)
                break;
            if (sb > 0)
            {
                arf_set(a, b);
                continue;
            }
            arf_add(c, a, b, ARF_PREC_EXACT, ARF_RND_DOWN);
            arf_mul_2exp_si(c, c, -1);
            arf_set_round(z, c, prec, rnd);
            result = arf_cmp(z, c) < 0 ? -1 : 1;
            break;
        }
    }
    arb_clear(m);
    arf_clear(a);
    arf_clear(b);
    arf_clear(c);
    return result;
}

typedef enum
{
    FN_BETA,
    FN_LN,
    FN_LN_ABS
} fn_t;

/* The expected value of B(x, y) or of its logarithm, with the special cases described at the top, and
   whether B(x, y) is positive. Returns the ordering, or 2 if it could not be determined. */
static int
expected(arf_t z, int * positive, const value_t * x, const value_t * y, fn_t fn, slong prec,
    arf_rnd_t rnd)
{
    *positive = 1;
    arf_nan(z);
    int ln = fn != FN_BETA;
    if (value_is_nan(x) || value_is_nan(y))
        return 0;
    if (value_is_inf(x) || value_is_inf(y))
    {
        if (value_sgn(x) > 0 && value_sgn(y) > 0)
        {
            if (ln)
                arf_neg_inf(z);
            else
                arf_zero(z);
        }
        return 0;
    }
    int x_int = value_is_int(x);
    int y_int = value_is_int(y);
    if ((x_int && value_sgn(x) < 0) || (y_int && value_sgn(y) < 0))
        return 0;
    if (value_sgn(x) == 0 || value_sgn(y) == 0)
    {
        if (ln)
            arf_pos_inf(z);
        return 0;
    }
    if (!x_int && !y_int && sum_is_nonpositive_int(x, y))
    {
        if (ln)
            arf_neg_inf(z);
        else
            arf_zero(z);
        return 0;
    }
    int o;
    fmpq_t q;
    fmpq_init(q);
    int is_rational = rational_beta(q, x, y) || rational_beta(q, y, x);
    if (is_rational && !ln)
        o = round_rational(z, q, prec, rnd);
    else if (is_rational && fmpz_is_one(fmpq_denref(q)) && fmpz_is_pm1(fmpq_numref(q)))
    {
        arf_zero(z);
        o = 0;
    }
    else
        o = round_beta(z, positive, x, y, is_rational ? q : NULL, ln, prec, rnd);
    fmpq_clear(q);
    if (fn == FN_LN && !*positive)
    {
        arf_nan(z);
        o = 0;
    }
    return o;
}

typedef enum
{
    OP_BETA,
    OP_RATIONAL,
    OP_MIXED
} op_t;

static int
check_line(char * line, int line_number)
{
    size_t len = strlen(line);
    if (len != 0 && line[len - 1] == '\n')
        line[len - 1] = '\0';
    if (line[0] == '\0')
        return 0;
    char * result = split(line, " = ");
    if (result == NULL)
        return report(line_number, "unrecognized line");
    /* `X.name(args)` or `BigExponentFloat::name(args)` */
    char * name;
    char * xtext = NULL;
    const char * prefix = "BigExponentFloat::";
    if (strncmp(line, prefix, strlen(prefix)) == 0)
        name = line + strlen(prefix);
    else
    {
        /* The `.` that begins the method call: one followed by an identifier and a `(`. The `.`
           inside a hexadecimal value is followed by hex digits that do not reach a `(`. */
        char * dot = NULL;
        for (char * p = strchr(line, '.'); p != NULL && dot == NULL; p = strchr(p + 1, '.'))
        {
            char * r = p + 1;
            while ((*r >= 'a' && *r <= 'z') || *r == '_' || (*r >= '0' && *r <= '9'))
                r++;
            if (r > p + 1 && *r == '(')
                dot = p;
        }
        if (dot == NULL)
            return report(line_number, "unrecognized line");
        *dot = '\0';
        xtext = line;
        name = dot + 1;
    }
    char * args = split(name, "(");
    size_t al = args == NULL ? 0 : strlen(args);
    if (args == NULL || al == 0 || args[al - 1] != ')')
        return report(line_number, "unrecognized line");
    args[al - 1] = '\0';
    char * suffix = strstr(name, "_prec");
    if (suffix == NULL || (strcmp(suffix, "_prec_round") != 0 && strcmp(suffix, "_prec") != 0))
        return report(line_number, "missing precision");
    int with_rm = strcmp(suffix, "_prec_round") == 0;
    *suffix = '\0';
    fn_t fn = FN_BETA;
    if (strncmp(name, "ln_beta", 7) == 0)
    {
        fn = FN_LN;
        name += 3;
    }
    else if (strncmp(name, "ln_abs_beta", 11) == 0)
    {
        fn = FN_LN_ABS;
        name += 7;
    }
    op_t op;
    if (strcmp(name, "beta") == 0 && xtext != NULL)
        op = OP_BETA;
    else if (strcmp(name, "beta_rational") == 0 && xtext == NULL)
        op = OP_RATIONAL;
    else if (strcmp(name, "beta_big_exponent_float_rational") == 0 && xtext != NULL)
        op = OP_MIXED;
    else
        return report(line_number, "unrecognized function");
    char * items[MAX_ARGS];
    int n_items = 0;
    for (char * p = args; *p != '\0' && n_items < MAX_ARGS;)
    {
        items[n_items++] = p;
        char * next = split(p, ", ");
        if (next == NULL)
            break;
        p = next;
    }
    int n_values = op == OP_RATIONAL ? 2 : 1;
    if (n_items != n_values + 1 + with_rm)
        return report(line_number, "wrong number of arguments");
    const char * xs = op == OP_RATIONAL ? items[0] : xtext;
    const char * ys = op == OP_RATIONAL ? items[1] : items[0];
    char * end = NULL;
    long long prec = strtoll(items[n_values], &end, 10);
    arf_rnd_t rnd = ARF_RND_NEAR;
    int exact = 0;
    value_t x, y;
    value_init(&x);
    value_init(&y);
    x.rational = op == OP_RATIONAL;
    y.rational = op != OP_BETA;
    arf_t z, got;
    arf_init(z);
    arf_init(got);
    int res = 0;
    if ((x.rational ? parse_rational(x.q, xs) : arf_parse_base(xs, 4, x.a)) != 0
        || (y.rational ? parse_rational(y.q, ys) : arf_parse_base(ys, 4, y.a)) != 0)
        res = report(line_number, "unreadable argument");
    else if (*end != '\0' || prec <= 0)
        res = report(line_number, "unreadable precision");
    else if (with_rm && parse_rm(items[n_items - 1], &rnd, &exact) != 0)
        res = report(line_number, "unreadable rounding mode");
    if (res == 0)
    {
        int positive;
        int o = expected(z, &positive, &x, &y, fn, prec, rnd);
        /* `(Z, O)` or `(Z, S, O)` */
        char * value = result;
        char * sign = NULL;
        char * ordering = NULL;
        size_t rl = strlen(value);
        if (rl < 2 || value[0] != '(' || value[rl - 1] != ')')
            res = report(line_number, "unrecognized result");
        else
        {
            value[rl - 1] = '\0';
            value++;
            ordering = split(value, ", ");
            if (fn == FN_LN_ABS && ordering != NULL)
            {
                sign = ordering;
                ordering = split(sign, ", ");
            }
        }
        if (res != 0)
            ;
        else if (o == 2)
            res = report(line_number, "working precision limit reached");
        else if (exact && o != 0)
            res = report(line_number, "Exact rounding of an inexact result");
        else if (ordering == NULL || arf_parse_base(value, 4, got) != 0)
            res = report(line_number, "unreadable result");
        else if (!arf_equal(got, z))
            res = report(line_number, "wrong value");
        else if (sign != NULL && strcmp(sign, positive ? "true" : "false") != 0)
            res = report(line_number, "wrong sign");
        else if (strcmp(ordering, ordering_name(o)) != 0)
            res = report(line_number, "wrong ordering");
    }
    value_clear(&x);
    value_clear(&y);
    arf_clear(z);
    arf_clear(got);
    if (res == 0)
        checked++;
    return res;
}

int
run_arf_beta(const char * arg)
{
    checked = 0;
    int result = arf_for_each_line(arg, check_line);
    return result != 0 ? result : require_some_lines("arf_beta", checked);
}
