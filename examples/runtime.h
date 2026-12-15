#ifndef SIR_PUT_H
#define SIR_PUT_H

#include <stddef.h>
#include <stdint.h>

#ifdef __cplusplus
extern "C"
{
#endif

  enum put_int_format
  {
    PIF_BINARY      = 0,
    PIF_DECIMAL     = 1,
    PIF_OCTADECIMAL = 2,
    PIF_HEXADECIMAL = 3,
  };

  void _put_char (char value);
  void _put_str (const char *buf, size_t len);
  void _put_cstr (const char *buf);
  void _put_i8 (int8_t value, uint8_t fmt);
  void _put_i16 (int16_t value, uint8_t fmt);
  void _put_i32 (int32_t value, uint8_t fmt);
  void _put_i64 (int64_t value, uint8_t fmt);
  void _put_ptr (const void *ptr);

#ifdef __cplusplus
}
#endif

#endif /* SIR_PUT_H */
