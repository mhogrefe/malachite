/*
    Copyright © 2026 Mikhail Hogrefe

    This file is part of Malachite.

    Malachite is free software: you can redistribute it and/or modify it under the terms of the
    GNU Lesser General Public License (LGPL) as published by the Free Software Foundation; either
    version 3 of the License, or (at your option) any later version. See
    <https://www.gnu.org/licenses/>.

    Diffs the stages of Malachite's quadratic sieves against FLINT's qsieve module. Each mode
    accepts the lines of both the two-limb sieve (u128_qsieve_*) and the Natural one
    (natural_qsieve_*), which take the same arguments and print the same fields.

    qsieve_parameters diffs `u128_qsieve_parameters(n) = (small, k, num_primes, 0x<hash>,
    target_a)` lines against the start of qsieve_factor: qsieve_init, qsieve_knuth_schroeppel,
    kn = k n, and qsieve_primes_init. small is the small factor either step found (0 if none), in
    which case the remaining fields are 0, except that k is kept when qsieve_primes_init found it.
    The hash is FNV-1a over the little-endian bytes of the factor base primes and the square roots
    of kn modulo them, as 64-bit words, from index 3 on.

    qsieve_polynomials diffs `u128_qsieve_polynomials(n, num_a, num_b) = (ok, s, low, high,
    0x<hash>)` lines. After the steps above, it runs qsieve_linalg_init, finds the first factor
    base prime above BLOCK_SIZE, and calls qsieve_init_A; then, for each of up to num_a A's (the
    first and those from qsieve_next_A), the first num_b polynomials (qsieve_init_poly_first, then
    qsieve_init_poly_next), copying each with qsieve_poly_copy and computing C with
    qsieve_compute_C. The hash is FNV-1a over A, B, C (each as the 64-bit words of its two's
    complement, low first, using the fewest words that hold it, but at least two), and both roots modulo the factor base primes from index 3 on,
    for every polynomial. ok is false, and the rest 0 (or s, low, and high when qsieve_init_A
    fails), if no first A is found.

    qsieve_sieve diffs `natural_qsieve_sieve(n, num_b) = (ok, 0x<hash>)` lines (and u128_ ones).
    After the steps of qsieve_polynomials through qsieve_init_A, it sieves with the first num_b
    polynomials of the first A, single-threaded, choosing the sieving routine as
    qsieve_collect_relations does. The hash is FNV-1a over the bytes of the sieve, up to its size,
    after each polynomial. ok is false, and the hash 0, if no first A is found.

    qsieve_relations diffs `u128_qsieve_relations(n, num_a) = (ok, full, cycles, edges,
    vertices, 0x<hash>)` lines. After the steps of qsieve_polynomials through qsieve_init_A, it
    calls qsieve_collect_relations with up to num_a A's (the first and those from qsieve_next_A),
    single-threaded. The hash is FNV-1a, over the relations in the order they were found, of the
    large primes, the number of factors, the small prime exponents, the factors (index and
    exponent), and Y modulo n (as its 64-bit words, low first, using the fewest words that hold
    it, but at least two); Malachite keeps Y modulo n
    rather than as FLINT stores it.

    qsieve_factor checks `u128_qsieve_factor(n) = [(f, e), ...]` lines, for odd composite n that
    are not perfect powers, against qsieve_factor. Malachite returns a factor found with the small
    factor shortcut together with the cofactor, which FLINT factors further, and the order of tied
    relations can make the square roots find different splits, so the lists are not compared
    directly: every f must exceed 1, the product of the f^e must be n, and the prime factorization
    obtained by factoring each f with fmpz_factor must equal the one obtained from FLINT's list.
    The number of lines whose lists also match FLINT's exactly is reported.

    All five modes are strict: a nonempty line of any other shape is an error, and so is an input in which
    no line was checked.
*/

#include <stdint.h>
#include <stdlib.h>
#include <string.h>

#include <flint/fmpz.h>
#include <flint/fmpz_factor.h>
#include <flint/qsieve.h>
#include <pthread.h>

#include "oracle.h"

static long qsieve_parameters_checked = 0;
static long qsieve_polynomials_checked = 0;
static long qsieve_relations_checked = 0;
static long qsieve_factor_checked = 0;
static long qsieve_factor_exact = 0;

static uint64_t
fnv_word(uint64_t h, uint64_t word)
{
    for (int i = 0; i < 8; i++)
    {
        h ^= (word >> (8 * i)) & 0xff;
        h *= 0x100000001b3ULL;
    }
    return h;
}

/*
    Returns the length of the "u128_" or "natural_" prefix, followed by name, at the start of line,
    or 0 if there is no such prefix.
*/
static size_t
stage_prefix_len(const char * line, const char * name)
{
    const char * widths[] = {"u128_", "natural_"};
    for (int i = 0; i < 2; i++)
    {
        size_t w = strlen(widths[i]);
        if (strncmp(line, widths[i], w) == 0 && strncmp(line + w, name, strlen(name)) == 0)
        {
            return w + strlen(name);
        }
    }
    return 0;
}

static int
check_qsieve_parameters_line(char * line, int line_number)
{
    size_t len = strlen(line);
    while (len > 0 && (line[len - 1] == '\n' || line[len - 1] == '\r'))
    {
        line[--len] = '\0';
    }
    if (len == 0)
    {
        return 0;
    }
    size_t prefix_len = stage_prefix_len(line, "qsieve_parameters(");
    char * close = strstr(line, ") = ");
    if (prefix_len == 0 || close == NULL)
    {
        flint_printf("error in qsieve_parameters test, line %d: unrecognized line\n  %s\n",
            line_number, line);
        return 1;
    }
    *close = '\0';
    const char * malachite = close + 4;
    fmpz_t n, target;
    fmpz_init(n);
    fmpz_init(target);
    if (fmpz_set_str(n, line + prefix_len, 10) != 0 || fmpz_sgn(n) <= 0)
    {
        flint_printf("error in qsieve_parameters test, line %d: unreadable n\n", line_number);
        return 1;
    }
    qs_t qs;
    qsieve_init(qs, n);
    ulong small = qsieve_knuth_schroeppel(qs);
    ulong k = 0, num_primes = 0;
    uint64_t h = 0xcbf29ce484222325ULL;
    if (small == 0)
    {
        k = qs->k;
        fmpz_mul_ui(qs->kn, qs->n, qs->k);
        qs->bits = fmpz_bits(qs->kn);
        small = qsieve_primes_init(qs);
        if (small == 0)
        {
            num_primes = qs->num_primes;
            for (slong i = 3; i < qs->num_primes; i++)
            {
                h = fnv_word(h, (uint64_t) (int64_t) qs->factor_base[i].p);
                h = fnv_word(h, (uint64_t) (int64_t) qs->sqrts[i]);
            }
            fmpz_set(target, qs->target_A);
        }
    }
    char * target_str = fmpz_get_str(NULL, 10, target);
    char expected[256];
    flint_sprintf(expected, "(%wu, %wu, %wu, 0x%016llx, %s)", small, k, num_primes,
        (unsigned long long) h, target_str);
    flint_free(target_str);
    qsieve_clear(qs);
    qsieve_parameters_checked += 1;
    int result = 0;
    if (strcmp(expected, malachite) != 0)
    {
        char * n_str = fmpz_get_str(NULL, 10, n);
        flint_printf("error in qsieve_parameters test, line %d, on input %s. FLINT: %s, "
            "Malachite: %s\n", line_number, n_str, expected, malachite);
        flint_free(n_str);
        result = 1;
    }
    fmpz_clear(n);
    fmpz_clear(target);
    return result;
}

int
run_qsieve_parameters(const char * arg)
{
    qsieve_parameters_checked = 0;
    int result = for_each_line(arg, check_qsieve_parameters_line);
    if (result != 0)
    {
        return result;
    }
    if (require_some_lines("qsieve_parameters", qsieve_parameters_checked))
    {
        return 1;
    }
    flint_printf("qsieve_parameters: %ld lines\n", qsieve_parameters_checked);
    return 0;
}

/*
    Hashes the 64-bit words of the two's complement representation of x, least significant first,
    using the fewest words that hold it, but at least two (so values below 2^127 in absolute value
    are hashed as their low and then high words).
*/
static uint64_t
fnv_signed(uint64_t h, const fmpz_t x)
{
    fmpz_t m, t, word;
    fmpz_init(m);
    fmpz_init(t);
    fmpz_init(word);
    if (fmpz_sgn(x) >= 0)
        fmpz_set(m, x);
    else
    {
        fmpz_neg(m, x);
        fmpz_sub_ui(m, m, 1);
    }
    slong w = (fmpz_bits(m) + 1 + 63) / 64;
    if (w < 2)
        w = 2;
    fmpz_fdiv_r_2exp(t, x, 64 * w);
    for (slong i = 0; i < w; i++)
    {
        fmpz_fdiv_r_2exp(word, t, 64);
        h = fnv_word(h, fmpz_get_ui(word));
        fmpz_fdiv_q_2exp(t, t, 64);
    }
    fmpz_clear(m);
    fmpz_clear(t);
    fmpz_clear(word);
    return h;
}

/*
    Hashes the 64-bit words of the nonnegative x, least significant first, using the fewest words
    that hold it, but at least two (so values below 2^128 are hashed as their low and then high
    words).
*/
static uint64_t
fnv_unsigned(uint64_t h, const fmpz_t x)
{
    fmpz_t t, word;
    fmpz_init(t);
    fmpz_init(word);
    slong w = (fmpz_bits(x) + 63) / 64;
    if (w < 2)
        w = 2;
    fmpz_set(t, x);
    for (slong i = 0; i < w; i++)
    {
        fmpz_fdiv_r_2exp(word, t, 64);
        h = fnv_word(h, fmpz_get_ui(word));
        fmpz_fdiv_q_2exp(t, t, 64);
    }
    fmpz_clear(t);
    fmpz_clear(word);
    return h;
}

static int
check_qsieve_polynomials_line(char * line, int line_number)
{
    size_t len = strlen(line);
    while (len > 0 && (line[len - 1] == '\n' || line[len - 1] == '\r'))
    {
        line[--len] = '\0';
    }
    if (len == 0)
    {
        return 0;
    }
    size_t prefix_len = stage_prefix_len(line, "qsieve_polynomials(");
    char * close = strstr(line, ") = ");
    char * c1;
    char * c2;
    if (prefix_len == 0 || close == NULL
        || (c1 = strstr(line, ", ")) == NULL || c1 > close
        || (c2 = strstr(c1 + 2, ", ")) == NULL || c2 > close)
    {
        flint_printf("error in qsieve_polynomials test, line %d: unrecognized line\n  %s\n",
            line_number, line);
        return 1;
    }
    *close = '\0';
    *c1 = '\0';
    *c2 = '\0';
    const char * malachite = close + 4;
    slong num_a = atol(c1 + 2);
    ulong num_b = strtoul(c2 + 2, NULL, 10);
    fmpz_t n, C, temp;
    fmpz_init(n);
    fmpz_init(C);
    fmpz_init(temp);
    fmpz_set_str(n, line + prefix_len, 10);
    qs_t qs;
    qsieve_init(qs, n);
    char expected[256];
    int linalg = 0;
    if (qsieve_knuth_schroeppel(qs) != 0)
    {
        sprintf(expected, "(false, 0, 0, 0, 0x%016llx)", 0ULL);
    }
    else
    {
        fmpz_mul_ui(qs->kn, qs->n, qs->k);
        qs->bits = fmpz_bits(qs->kn);
        if (qsieve_primes_init(qs) != 0)
        {
            sprintf(expected, "(false, 0, 0, 0, 0x%016llx)", 0ULL);
        }
        else
        {
            slong j;
            qsieve_linalg_init(qs);
            linalg = 1;
            for (j = qs->small_primes; j < qs->num_primes; j++)
            {
                if (qs->factor_base[j].p > BLOCK_SIZE)
                    break;
            }
            qs->second_prime = j;
            qs->num_handles = 0;
            qs->handles = NULL;
            if (!qsieve_init_A(qs))
            {
                sprintf(expected, "(false, %ld, %ld, %ld, 0x%016llx)", (long) qs->s,
                    (long) qs->low, (long) qs->high, 0ULL);
            }
            else
            {
                uint64_t h = 0xcbf29ce484222325ULL;
                ulong num_polys = UWORD(1) << (qs->s - 1);
                for (slong a_count = 0; a_count < num_a; a_count++)
                {
                    qsieve_init_poly_first(qs);
                    for (ulong i = 0; i < num_b && i < num_polys; i++)
                    {
                        if (i != 0)
                            qsieve_init_poly_next(qs, i);
                        qsieve_poly_copy(qs->poly, qs);
                        qsieve_compute_C(C, qs, qs->poly);
                        h = fnv_signed(h, qs->A);
                        h = fnv_signed(h, qs->B);
                        h = fnv_signed(h, C);
                        for (slong k = 3; k < qs->num_primes; k++)
                        {
                            h = fnv_word(h, (uint64_t) (int64_t) qs->soln1[k]);
                            h = fnv_word(h, (uint64_t) (int64_t) qs->soln2[k]);
                        }
                    }
                    if (a_count + 1 < num_a && !qsieve_next_A(qs))
                        break;
                }
                sprintf(expected, "(true, %ld, %ld, %ld, 0x%016llx)", (long) qs->s,
                    (long) qs->low, (long) qs->high, (unsigned long long) h);
            }
            qsieve_poly_clear(qs);
        }
    }
    if (linalg)
        qsieve_linalg_clear(qs);
    qsieve_clear(qs);
    qsieve_polynomials_checked += 1;
    int result = 0;
    if (strcmp(expected, malachite) != 0)
    {
        char * n_str = fmpz_get_str(NULL, 10, n);
        flint_printf("error in qsieve_polynomials test, line %d, on input %s. FLINT: %s, "
            "Malachite: %s\n", line_number, n_str, expected, malachite);
        flint_free(n_str);
        result = 1;
    }
    fmpz_clear(n);
    fmpz_clear(C);
    fmpz_clear(temp);
    return result;
}

int
run_qsieve_polynomials(const char * arg)
{
    qsieve_polynomials_checked = 0;
    int result = for_each_line(arg, check_qsieve_polynomials_line);
    if (result != 0)
    {
        return result;
    }
    if (require_some_lines("qsieve_polynomials", qsieve_polynomials_checked))
    {
        return 1;
    }
    flint_printf("qsieve_polynomials: %ld lines\n", qsieve_polynomials_checked);
    return 0;
}

static long qsieve_sieve_checked = 0;

static int
check_qsieve_sieve_line(char * line, int line_number)
{
    size_t len = strlen(line);
    while (len > 0 && (line[len - 1] == '\n' || line[len - 1] == '\r'))
    {
        line[--len] = '\0';
    }
    if (len == 0)
    {
        return 0;
    }
    size_t prefix_len = stage_prefix_len(line, "qsieve_sieve(");
    char * close = strstr(line, ") = ");
    char * c1;
    if (prefix_len == 0 || close == NULL || (c1 = strstr(line, ", ")) == NULL || c1 > close)
    {
        flint_printf("error in qsieve_sieve test, line %d: unrecognized line\n  %s\n",
            line_number, line);
        return 1;
    }
    *close = '\0';
    *c1 = '\0';
    const char * malachite = close + 4;
    ulong num_b = strtoul(c1 + 2, NULL, 10);
    fmpz_t n;
    fmpz_init(n);
    fmpz_set_str(n, line + prefix_len, 10);
    qs_t qs;
    qsieve_init(qs, n);
    char expected[256];
    int linalg = 0;
    sprintf(expected, "(false, 0x%016llx)", 0ULL);
    if (qsieve_knuth_schroeppel(qs) == 0)
    {
        fmpz_mul_ui(qs->kn, qs->n, qs->k);
        qs->bits = fmpz_bits(qs->kn);
        if (qsieve_primes_init(qs) == 0)
        {
            slong j;
            qsieve_linalg_init(qs);
            linalg = 1;
            for (j = qs->small_primes; j < qs->num_primes; j++)
            {
                if (qs->factor_base[j].p > BLOCK_SIZE)
                    break;
            }
            qs->second_prime = j;
            qs->num_handles = 0;
            qs->handles = NULL;
            if (qsieve_init_A(qs))
            {
                uint64_t h = 0xcbf29ce484222325ULL;
                ulong num_polys = UWORD(1) << (qs->s - 1);
                unsigned char * sieve = flint_malloc(qs->sieve_size + sizeof(ulong) + 64);
                qs_poly_s * poly = qs->poly;
                int * own_soln1 = poly->soln1;
                int * own_soln2 = poly->soln2;
                qsieve_init_poly_first(qs);
                for (ulong i = 0; i < num_b && i < num_polys; i++)
                {
                    if (i != 0)
                        qsieve_init_poly_next(qs, i);
                    fmpz_set(poly->B, qs->B);
                    poly->soln1 = qs->soln1;
                    poly->soln2 = qs->soln2;
                    poly->C_valid = 0;
                    if (qs->use_buckets)
                        qsieve_do_sieving3(qs, sieve, poly);
                    else if (qs->sieve_size < 2*QS_L1_SIZE)
                        qsieve_do_sieving(qs, sieve, poly);
                    else
                        qsieve_do_sieving2(qs, sieve, poly);
                    for (slong k = 0; k < qs->sieve_size; k++)
                    {
                        h ^= sieve[k];
                        h *= 0x100000001b3ULL;
                    }
                }
                poly->soln1 = own_soln1;
                poly->soln2 = own_soln2;
                flint_free(sieve);
                sprintf(expected, "(true, 0x%016llx)", (unsigned long long) h);
            }
            qsieve_poly_clear(qs);
        }
    }
    if (linalg)
        qsieve_linalg_clear(qs);
    qsieve_clear(qs);
    qsieve_sieve_checked += 1;
    int result = 0;
    if (strcmp(expected, malachite) != 0)
    {
        char * n_str = fmpz_get_str(NULL, 10, n);
        flint_printf("error in qsieve_sieve test, line %d, on input %s. FLINT: %s, "
            "Malachite: %s\n", line_number, n_str, expected, malachite);
        flint_free(n_str);
        result = 1;
    }
    fmpz_clear(n);
    return result;
}

int
run_qsieve_sieve(const char * arg)
{
    qsieve_sieve_checked = 0;
    int result = for_each_line(arg, check_qsieve_sieve_line);
    if (result != 0)
    {
        return result;
    }
    if (require_some_lines("qsieve_sieve", qsieve_sieve_checked))
    {
        return 1;
    }
    flint_printf("qsieve_sieve: %ld lines\n", qsieve_sieve_checked);
    return 0;
}

static int
check_qsieve_relations_line(char * line, int line_number)
{
    size_t len = strlen(line);
    while (len > 0 && (line[len - 1] == '\n' || line[len - 1] == '\r'))
    {
        line[--len] = '\0';
    }
    if (len == 0)
    {
        return 0;
    }
    size_t prefix_len = stage_prefix_len(line, "qsieve_relations(");
    char * close = strstr(line, ") = ");
    char * c1;
    if (prefix_len == 0 || close == NULL
        || (c1 = strstr(line, ", ")) == NULL || c1 > close)
    {
        flint_printf("error in qsieve_relations test, line %d: unrecognized line\n  %s\n",
            line_number, line);
        return 1;
    }
    *close = '\0';
    *c1 = '\0';
    const char * malachite = close + 4;
    slong num_a = atol(c1 + 2);
    fmpz_t n, y;
    fmpz_init(n);
    fmpz_init(y);
    fmpz_set_str(n, line + prefix_len, 10);
    qs_t qs;
    qsieve_init(qs, n);
    char expected[256];
    sprintf(expected, "(false, 0, 0, 0, 0, 0x%016llx)", 0ULL);
    int linalg = 0, poly = 0;
    if (qsieve_knuth_schroeppel(qs) == 0)
    {
        fmpz_mul_ui(qs->kn, qs->n, qs->k);
        qs->bits = fmpz_bits(qs->kn);
        if (qsieve_primes_init(qs) == 0)
        {
            slong j;
            qsieve_linalg_init(qs);
            linalg = 1;
            for (j = qs->small_primes; j < qs->num_primes; j++)
            {
                if (qs->factor_base[j].p > BLOCK_SIZE)
                    break;
            }
            qs->second_prime = j;
            qs->num_handles = 0;
            qs->handles = NULL;
            pthread_mutex_init(&qs->mutex, NULL);
            int ok = qsieve_init_A(qs);
            poly = 1;
            if (ok)
            {
                unsigned char * sieve = flint_malloc(qs->sieve_size + sizeof(ulong));
                for (slong a_count = 0; a_count < num_a; a_count++)
                {
                    qsieve_collect_relations(qs, sieve);
                    if (a_count + 1 < num_a && !qsieve_next_A(qs))
                        break;
                }
                flint_free(sieve);
                uint64_t h = 0xcbf29ce484222325ULL;
                for (slong i = 0; i < qs->rel_num; i++)
                {
                    qs_rel_s * rel = qs->relations + i;
                    h = fnv_word(h, rel->lp);
                    h = fnv_word(h, rel->lp2);
                    h = fnv_word(h, rel->num_factors);
                    for (slong k = 0; k < qs->small_primes; k++)
                        h = fnv_word(h, qs->rel_small[i * qs->small_primes + k]);
                    for (slong k = 0; k < rel->num_factors; k++)
                    {
                        uint32_t f = qs->rel_factor[rel->factor_offset + k];
                        h = fnv_word(h, f >> 8);
                        h = fnv_word(h, f & 255);
                    }
                    fmpz_mod(y, &rel->Y, qs->n);
                    h = fnv_unsigned(h, y);
                }
                sprintf(expected, "(true, %ld, %ld, %ld, %ld, 0x%016llx)",
                    (long) qs->full_relation, (long) qs->num_cycles, (long) qs->edges,
                    (long) qs->vertices, (unsigned long long) h);
            }
            pthread_mutex_destroy(&qs->mutex);
        }
    }
    if (poly)
        qsieve_poly_clear(qs);
    if (linalg)
        qsieve_linalg_clear(qs);
    qsieve_clear(qs);
    qsieve_relations_checked += 1;
    int result = 0;
    if (strcmp(expected, malachite) != 0)
    {
        char * n_str = fmpz_get_str(NULL, 10, n);
        flint_printf("error in qsieve_relations test, line %d, on input %s. FLINT: %s, "
            "Malachite: %s\n", line_number, n_str, expected, malachite);
        flint_free(n_str);
        result = 1;
    }
    fmpz_clear(n);
    fmpz_clear(y);
    return result;
}

int
run_qsieve_relations(const char * arg)
{
    qsieve_relations_checked = 0;
    int result = for_each_line(arg, check_qsieve_relations_line);
    if (result != 0)
    {
        return result;
    }
    if (require_some_lines("qsieve_relations", qsieve_relations_checked))
    {
        return 1;
    }
    flint_printf("qsieve_relations: %ld lines\n", qsieve_relations_checked);
    return 0;
}

/* Adds the prime factorization of f^e to the list (p, exps), keeping the primes sorted and
   merged. */
static void
add_prime_factors(fmpz_factor_t acc, const fmpz_t f, ulong e)
{
    fmpz_factor_t fac;
    fmpz_factor_init(fac);
    fmpz_factor(fac, f);
    for (slong i = 0; i < fac->num; i++)
    {
        slong j;
        for (j = 0; j < acc->num; j++)
        {
            if (fmpz_equal(acc->p + j, fac->p + i))
                break;
        }
        if (j == acc->num)
            _fmpz_factor_append(acc, fac->p + i, fac->exp[i] * e);
        else
            acc->exp[j] += fac->exp[i] * e;
    }
    fmpz_factor_clear(fac);
}

static int
factor_lists_equal(const fmpz_factor_t a, const fmpz_factor_t b)
{
    if (a->num != b->num)
        return 0;
    for (slong i = 0; i < a->num; i++)
    {
        slong j;
        for (j = 0; j < b->num; j++)
        {
            if (fmpz_equal(a->p + i, b->p + j) && a->exp[i] == b->exp[j])
                break;
        }
        if (j == b->num)
            return 0;
    }
    return 1;
}

static int
check_qsieve_factor_line(char * line, int line_number)
{
    size_t len = strlen(line);
    while (len > 0 && (line[len - 1] == '\n' || line[len - 1] == '\r'))
    {
        line[--len] = '\0';
    }
    if (len == 0)
    {
        return 0;
    }
    size_t prefix_len = stage_prefix_len(line, "qsieve_factor(");
    char * close = strstr(line, ") = [");
    if (prefix_len == 0 || close == NULL || line[len - 1] != ']')
    {
        flint_printf("error in qsieve_factor test, line %d: unrecognized line\n  %s\n",
            line_number, line);
        return 1;
    }
    *close = '\0';
    line[len - 1] = '\0';
    char * list = close + 5;
    fmpz_t n, f, prod, t;
    fmpz_init(n);
    fmpz_init(f);
    fmpz_init(t);
    fmpz_init_set_ui(prod, 1);
    fmpz_set_str(n, line + prefix_len, 10);
    fmpz_factor_t mal, mal_primes, fl, fl_primes;
    fmpz_factor_init(mal);
    fmpz_factor_init(mal_primes);
    fmpz_factor_init(fl);
    fmpz_factor_init(fl_primes);
    int result = 0;
    /* parse "(f, e), (f, e)" */
    char * p = list;
    while (*p != '\0')
    {
        unsigned long e;
        char fbuf[1024];
        if (sscanf(p, "(%1023[0-9], %lu)", fbuf, &e) != 2)
        {
            flint_printf("error in qsieve_factor test, line %d: unreadable list\n",
                line_number);
            result = 1;
            break;
        }
        fmpz_set_str(f, fbuf, 10);
        if (fmpz_cmp_ui(f, 1) <= 0 || e == 0)
        {
            flint_printf("error in qsieve_factor test, line %d: trivial factor\n", line_number);
            result = 1;
            break;
        }
        _fmpz_factor_append(mal, f, e);
        fmpz_pow_ui(t, f, e);
        fmpz_mul(prod, prod, t);
        add_prime_factors(mal_primes, f, e);
        p = strchr(p, ')') + 1;
        if (*p == ',')
            p += 2;
    }
    if (result == 0 && !fmpz_equal(prod, n))
    {
        flint_printf("error in qsieve_factor test, line %d: the product is not n\n",
            line_number);
        result = 1;
    }
    if (result == 0)
    {
        qsieve_factor(fl, n);
        for (slong i = 0; i < fl->num; i++)
            add_prime_factors(fl_primes, fl->p + i, fl->exp[i]);
        if (!factor_lists_equal(mal_primes, fl_primes))
        {
            char * n_str = fmpz_get_str(NULL, 10, n);
            flint_printf("error in qsieve_factor test, line %d, on input %s: the prime "
                "factorizations differ\n", line_number, n_str);
            flint_free(n_str);
            result = 1;
        }
        else if (factor_lists_equal(mal, fl))
            qsieve_factor_exact += 1;
    }
    qsieve_factor_checked += 1;
    fmpz_factor_clear(mal);
    fmpz_factor_clear(mal_primes);
    fmpz_factor_clear(fl);
    fmpz_factor_clear(fl_primes);
    fmpz_clear(n);
    fmpz_clear(f);
    fmpz_clear(prod);
    fmpz_clear(t);
    return result;
}

int
run_qsieve_factor(const char * arg)
{
    qsieve_factor_checked = 0;
    qsieve_factor_exact = 0;
    int result = for_each_line(arg, check_qsieve_factor_line);
    if (result != 0)
    {
        return result;
    }
    if (require_some_lines("qsieve_factor", qsieve_factor_checked))
    {
        return 1;
    }
    flint_printf("qsieve_factor: %ld lines (%ld match FLINT's list exactly)\n",
        qsieve_factor_checked, qsieve_factor_exact);
    return 0;
}
