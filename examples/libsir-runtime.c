
#include <stdbool.h>
#include <stddef.h>
#include <stdint.h>
#include <stdio.h>

void
__print_i1 (bool v)
{ puts (v ? "true" : "false"); }

void
__put_i64 (int64_t v)
{ printf ("%ld\n", v); }
