#include "runtime.h"

#include <inttypes.h>
#include <stdio.h>

void _put_char(char value) {
    putchar((unsigned char)value);
}

void _put_str(const char *buf, size_t len) {
    if (buf == NULL || len == 0) {
        return;
    }
    fwrite(buf, 1, len, stdout);
}

void _put_cstr(const char *buf) {
    if (buf == NULL) {
        return;
    }
    fputs(buf, stdout);
}

static void put_unsigned_radix(uint64_t val, uint64_t radix) {
    char buf[64];
    size_t i = 0;

    if (val == 0) {
        putchar('0');
        return;
    }

    while (val > 0) {
        uint8_t digit = (uint8_t)(val % radix);
        buf[i++] = (digit < 10) ? (char)('0' + digit) : (char)('a' + (digit - 10));
        val /= radix;
    }

    while (i > 0) {
        putchar((unsigned char)buf[--i]);
    }
}

static void put_signed(int64_t val, uint64_t mask, uint8_t fmt) {
    switch (fmt) {
        case PIF_BINARY:
            put_unsigned_radix((uint64_t)val & mask, 2);
            break;
        case PIF_DECIMAL:
            printf("%" PRId64, val);
            break;
        case PIF_OCTADECIMAL:
            put_unsigned_radix((uint64_t)val & mask, 8);
            break;
        case PIF_HEXADECIMAL:
            put_unsigned_radix((uint64_t)val & mask, 16);
            break;
        default:
            break;
    }
}

void _put_i8(int8_t value, uint8_t fmt) {
    put_signed((int64_t)value, UINT8_MAX, fmt);
}

void _put_i16(int16_t value, uint8_t fmt) {
    put_signed((int64_t)value, UINT16_MAX, fmt);
}

void _put_i32(int32_t value, uint8_t fmt) {
    put_signed((int64_t)value, UINT32_MAX, fmt);
}

void _put_i64(int64_t value, uint8_t fmt) {
    put_signed(value, UINT64_MAX, fmt);
}

void _put_ptr(const void *ptr) {
    printf("%p", ptr);
}
