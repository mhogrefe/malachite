/*
    Copyright © 2026 Mikhail Hogrefe

    Uses code adopted from the FLINT Library (_form_key_cmp, _form_table, _form_index, and
    _classgroup_series, which are static in ecpp/tower.c, FLINT 3.7.0-dev).

         Copyright © 2026 Fredrik Johansson

    This file is part of Malachite.

    Malachite is free software: you can redistribute it and/or modify it under the terms of the
    GNU Lesser General Public License (LGPL) as published by the Free Software Foundation; either
    version 3 of the License, or (at your option) any later version. See
    <https://www.gnu.org/licenses/>.

    Diffs the binary quadratic forms of Malachite's ECPP prover against FLINT's qfb module:

    - ecpp_reduced_forms: `ecpp_reduced_forms(d) = [(a, b, c), ...]` against qfb_reduced_forms,
      including the order.
    - ecpp_form_compose: `ecpp_form_compose(d, (a, b, c), (a, b, c)) = (a, b, c)` against
      qfb_nucomp followed by qfb_reduce.
    - ecpp_form_pow: `ecpp_form_pow(d, (a, b, c), e) = (a, b, c)` against qfb_pow_ui followed by
      qfb_reduce.
    - ecpp_class_group_series: `ecpp_class_group_series(d) = None` or `= ([perm], [degs])`
      against _classgroup_series (copied below from ecpp/tower.c) on the qfb_reduced_forms of d.

    All four modes are strict: a nonempty line of any other shape is an error, and so is an input
    in which no line was checked.
*/

#include <stdio.h>
#include <stdlib.h>
#include <string.h>

#include <flint/fmpz.h>
#include <flint/qfb.h>

#include "oracle.h"

static long forms_checked = 0;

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

static int
fail_line(const char * mode, int line_number, const char * what, const char * line)
{
    flint_printf("error in %s test, line %d: %s\n  %s\n", mode, line_number, what, line);
    return 1;
}

static int
read_slong_at(slong * x, const char ** p)
{
    char * end;
    long long v = strtoll(*p, &end, 10);
    if (end == *p)
    {
        return 0;
    }
    *x = (slong) v;
    *p = end;
    return 1;
}

static int
read_ulong_at(ulong * x, const char ** p)
{
    char * end;
    if (**p == '-')
    {
        return 0;
    }
    unsigned long long v = strtoull(*p, &end, 10);
    if (end == *p)
    {
        return 0;
    }
    *x = (ulong) v;
    *p = end;
    return 1;
}

/* Reads "(a, b, c)" into a form. */
static int
read_form_at(qfb_t f, const char ** p)
{
    slong a, b, c;
    int ok = expect(p, "(") && read_slong_at(&a, p) && expect(p, ", ") && read_slong_at(&b, p)
        && expect(p, ", ") && read_slong_at(&c, p) && expect(p, ")");
    if (ok)
    {
        fmpz_set_si(f->a, a);
        fmpz_set_si(f->b, b);
        fmpz_set_si(f->c, c);
    }
    return ok;
}

/* A growing string. */
typedef struct
{
    char * s;
    size_t len, alloc;
}
strbuf;

static void
sb_cat(strbuf * b, const char * t)
{
    size_t l = strlen(t);
    if (b->len + l + 1 > b->alloc)
    {
        b->alloc = 2 * (b->len + l + 1);
        b->s = flint_realloc(b->s, b->alloc);
    }
    memcpy(b->s + b->len, t, l + 1);
    b->len += l;
}

static void
sb_form(strbuf * b, const qfb_t f)
{
    char t[96];
    flint_sprintf(t, "(%wd, %wd, %wd)", fmpz_get_si(f->a), fmpz_get_si(f->b), fmpz_get_si(f->c));
    sb_cat(b, t);
}

static void
sb_slong(strbuf * b, slong x)
{
    char t[32];
    flint_sprintf(t, "%wd", x);
    sb_cat(b, t);
}

static int
compare(const char * mode, int line_number, const char * got, const char * expected,
    const char * line)
{
    forms_checked += 1;
    if (strcmp(got, expected) != 0)
    {
        flint_printf("error in %s test, line %d. FLINT: %s\n  %s\n", mode, line_number, expected,
            line);
        return 1;
    }
    return 0;
}

/* reduced form index lookup: forms sorted by (a, b) into a table of
   (a, b, index), binary search */
typedef struct { slong a, b, idx; } _form_key;

static int
_form_key_cmp(const void * x, const void * y)
{
    const _form_key * p = (const _form_key *) x, * q = (const _form_key *) y;
    if (p->a != q->a) return (p->a < q->a) ? -1 : 1;
    if (p->b != q->b) return (p->b < q->b) ? -1 : 1;
    return 0;
}

static _form_key *
_form_table(const qfb * forms, slong h)
{
    _form_key * t = flint_malloc(h * sizeof(_form_key));
    slong i;
    for (i = 0; i < h; i++)
    {
        t[i].a = fmpz_get_si(forms[i].a);
        t[i].b = fmpz_get_si(forms[i].b);
        t[i].idx = i;
    }
    qsort(t, h, sizeof(_form_key), _form_key_cmp);
    return t;
}

static slong
_form_index(const _form_key * t, slong h, const qfb_t f)
{
    _form_key key, * r;
    key.a = fmpz_get_si(f->a);
    key.b = fmpz_get_si(f->b);
    r = bsearch(&key, t, h, sizeof(_form_key), _form_key_cmp);
    return (r == NULL) ? -1 : r->idx;
}

/*
    Orders the classes as described: perm[k] is the index of the k-th
    class, degs[0..levels-1] the relative degrees from the bottom
    (degs[levels-1] = |S_1|). Returns levels, or 0 on failure.
*/
/* not static: ecpp_tower.c uses it too */
slong
_classgroup_series(slong * perm, slong * degs, const qfb * forms, slong h, slong D)
{
    fmpz_t Df, L;
    qfb_t x, y, t;
    slong * cur;        /* elements of the current subgroup, in order */
    slong size = 1, levels = 0, i, k, idx;
    char * in;
    int ok = 1;

    _form_key * table = _form_table(forms, h);

    fmpz_init_set_si(Df, D);
    fmpz_init(L);
    fmpz_set_si(L, -D);
    fmpz_root(L, L, 4);
    qfb_init(x); qfb_init(y); qfb_init(t);

    /* the principal form */
    for (i = 0; i < h; i++)
        if (fmpz_is_one(forms[i].a))
            break;
    if (i == h)
    {
        ok = 0;
        goto cleanup;
    }
    cur = perm;
    cur[0] = i;
    in = flint_calloc(h, sizeof(char));
    in[i] = 1;

    while (size < h && ok)
    {
        slong ord, p, cnt;

        /*
            An element x outside the subgroup of prime order p modulo it,
            with p the largest prime factor of the order of x modulo the
            subgroup, among the first few candidates: the large primes are
            then the top levels of the tower (where the Kummer descent
            applies) and 2 and 3 the bottom (radicals).
        */
        {
            slong cand, ncand = 0, best_p = 0, best_idx = -1, best_ord = 0;
            for (cand = 0; cand < h && ncand < 16 && ok; cand++)
            {
                slong q, rest, pc;
                if (in[cand])
                    continue;
                ncand++;
                qfb_set(x, (qfb *) forms + cand);
                qfb_set(t, x);
                ord = 1;
                while (_form_index(table, h, t) < 0 || !in[_form_index(table, h, t)])
                {
                    qfb_nucomp(t, t, x, Df, L);
                    qfb_reduce(t, t, Df);
                    ord++;
                    if (ord > h)
                    {
                        ok = 0;
                        break;
                    }
                }
                if (!ok)
                    break;
                for (q = 2, rest = ord, pc = 1; rest > 1; q++)
                    if (rest % q == 0)
                    {
                        pc = q;
                        while (rest % q == 0)
                            rest /= q;
                    }
                if (pc > best_p)
                {
                    best_p = pc;
                    best_idx = cand;
                    best_ord = ord;
                }
            }
            if (!ok || best_idx < 0)
            {
                ok = 0;
                break;
            }
            idx = best_idx;
            p = best_p;
            ord = best_ord;
            qfb_set(x, (qfb *) forms + idx);
        }
        if (ord != p)
        {
            /* x^(ord/p) has order p modulo the subgroup */
            qfb_pow_ui(x, x, Df, ord / p);
            qfb_reduce(x, x, Df);
        }

        /* new subgroup: S, xS, x^2 S, ..., x^(p-1) S */
        for (k = 1; k < p; k++)
        {
            for (i = 0; i < size; i++)
            {
                slong pos;
                qfb_nucomp(t, x, (qfb *) forms + cur[(k - 1) * size + i], Df, L);
                qfb_reduce(t, t, Df);
                pos = _form_index(table, h, t);
                if (pos < 0 || in[pos])
                {
                    ok = 0;
                    break;
                }
                cur[k * size + i] = pos;
                in[pos] = 1;
            }
            if (!ok)
                break;
        }
        cnt = size * p;
        degs[levels++] = p;
        size = cnt;
    }
    flint_free(in);

    /* degs were filled from the top (S_1 first): reverse to bottom-first */
    for (i = 0; i < levels / 2; i++)
    {
        slong tmp = degs[i];
        degs[i] = degs[levels - 1 - i];
        degs[levels - 1 - i] = tmp;
    }

cleanup:
    flint_free(table);
    fmpz_clear(Df);
    fmpz_clear(L);
    qfb_clear(x); qfb_clear(y); qfb_clear(t);
    return ok ? levels : 0;
}

static int
check_ecpp_reduced_forms_line(char * line, int line_number)
{
    chomp(line);
    if (line[0] == '\0')
    {
        return 0;
    }
    const char * p = line;
    slong d;
    if (!(expect(&p, "ecpp_reduced_forms(") && read_slong_at(&d, &p) && d < 0
        && expect(&p, ") = ")))
    {
        return fail_line("ecpp_reduced_forms", line_number, "unrecognized line", line);
    }
    qfb * forms;
    slong h = qfb_reduced_forms(&forms, d);
    strbuf b = {NULL, 0, 0};
    sb_cat(&b, "[");
    for (slong i = 0; i < h; i++)
    {
        if (i > 0)
        {
            sb_cat(&b, ", ");
        }
        sb_form(&b, forms + i);
    }
    sb_cat(&b, "]");
    int result = compare("ecpp_reduced_forms", line_number, p, b.s, line);
    flint_free(b.s);
    if (h > 0)
    {
        qfb_array_clear(&forms, h);
    }
    return result;
}

static int
check_ecpp_form_compose_line(char * line, int line_number)
{
    chomp(line);
    if (line[0] == '\0')
    {
        return 0;
    }
    const char * p = line;
    slong d;
    qfb_t f, g, r;
    qfb_init(f); qfb_init(g); qfb_init(r);
    int result = 0;
    if (!(expect(&p, "ecpp_form_compose(") && read_slong_at(&d, &p) && d < 0 && expect(&p, ", ")
        && read_form_at(f, &p) && expect(&p, ", ") && read_form_at(g, &p) && expect(&p, ") = ")))
    {
        result = fail_line("ecpp_form_compose", line_number, "unrecognized line", line);
    }
    else
    {
        fmpz_t D, L;
        fmpz_init_set_si(D, d);
        fmpz_init(L);
        fmpz_abs(L, D);
        fmpz_root(L, L, 4);
        qfb_nucomp(r, f, g, D, L);
        qfb_reduce(r, r, D);
        strbuf b = {NULL, 0, 0};
        sb_form(&b, r);
        result = compare("ecpp_form_compose", line_number, p, b.s, line);
        flint_free(b.s);
        fmpz_clear(D);
        fmpz_clear(L);
    }
    qfb_clear(f); qfb_clear(g); qfb_clear(r);
    return result;
}

static int
check_ecpp_form_pow_line(char * line, int line_number)
{
    chomp(line);
    if (line[0] == '\0')
    {
        return 0;
    }
    const char * p = line;
    slong d;
    ulong e;
    qfb_t f, r;
    qfb_init(f); qfb_init(r);
    int result = 0;
    if (!(expect(&p, "ecpp_form_pow(") && read_slong_at(&d, &p) && d < 0 && expect(&p, ", ")
        && read_form_at(f, &p) && expect(&p, ", ") && read_ulong_at(&e, &p) && expect(&p, ") = ")))
    {
        result = fail_line("ecpp_form_pow", line_number, "unrecognized line", line);
    }
    else
    {
        fmpz_t D;
        fmpz_init_set_si(D, d);
        qfb_pow_ui(r, f, D, e);
        qfb_reduce(r, r, D);
        strbuf b = {NULL, 0, 0};
        sb_form(&b, r);
        result = compare("ecpp_form_pow", line_number, p, b.s, line);
        flint_free(b.s);
        fmpz_clear(D);
    }
    qfb_clear(f); qfb_clear(r);
    return result;
}

static int
check_ecpp_class_group_series_line(char * line, int line_number)
{
    chomp(line);
    if (line[0] == '\0')
    {
        return 0;
    }
    const char * p = line;
    slong d;
    if (!(expect(&p, "ecpp_class_group_series(") && read_slong_at(&d, &p) && d < 0
        && expect(&p, ") = ")))
    {
        return fail_line("ecpp_class_group_series", line_number, "unrecognized line", line);
    }
    qfb * forms;
    slong h = qfb_reduced_forms(&forms, d);
    strbuf b = {NULL, 0, 0};
    slong levels = 0;
    slong * perm = NULL, * degs = NULL;
    if (h > 0)
    {
        perm = flint_malloc(h * sizeof(slong));
        degs = flint_malloc((FLINT_BIT_COUNT(h) + 2) * sizeof(slong));
        levels = _classgroup_series(perm, degs, forms, h, d);
    }
    /* _classgroup_series reports failure as 0 levels; h = 1 has no levels but succeeds */
    if (h == 0 || (levels == 0 && h != 1))
    {
        sb_cat(&b, "None");
    }
    else
    {
        sb_cat(&b, "([");
        for (slong i = 0; i < h; i++)
        {
            if (i > 0)
            {
                sb_cat(&b, ", ");
            }
            sb_slong(&b, perm[i]);
        }
        sb_cat(&b, "], [");
        for (slong i = 0; i < levels; i++)
        {
            if (i > 0)
            {
                sb_cat(&b, ", ");
            }
            sb_slong(&b, degs[i]);
        }
        sb_cat(&b, "])");
    }
    int result = compare("ecpp_class_group_series", line_number, p, b.s, line);
    flint_free(b.s);
    flint_free(perm);
    flint_free(degs);
    if (h > 0)
    {
        qfb_array_clear(&forms, h);
    }
    return result;
}

#define FORMS_RUNNER(name, checker) \
    int \
    run_##name(const char * arg) \
    { \
        forms_checked = 0; \
        int result = for_each_line(arg, checker); \
        if (result != 0) \
        { \
            return result; \
        } \
        if (require_some_lines(#name, forms_checked)) \
        { \
            return 1; \
        } \
        flint_printf(#name ": %ld lines\n", forms_checked); \
        return 0; \
    }

FORMS_RUNNER(ecpp_reduced_forms, check_ecpp_reduced_forms_line)
FORMS_RUNNER(ecpp_form_compose, check_ecpp_form_compose_line)
FORMS_RUNNER(ecpp_form_pow, check_ecpp_form_pow_line)
FORMS_RUNNER(ecpp_class_group_series, check_ecpp_class_group_series_line)
