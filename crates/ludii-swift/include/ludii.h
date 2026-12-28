// The engine as Swift sees it. crates/ludii-swift/src/lib.rs says what each function needs.
#ifndef LUDII_H
#define LUDII_H

#include <stddef.h>
#include <stdint.h>

typedef struct LudiiEngine LudiiEngine;

typedef struct {
  uint8_t *_Nullable start;
  size_t length;
} LudiiBytes;

LudiiEngine *_Nullable ludii_engine_new(const uint8_t *_Nullable pack, size_t length,
                                        LudiiBytes *_Nonnull error);
LudiiBytes ludii_engine_answer(const LudiiEngine *_Nonnull engine,
                               const uint8_t *_Nullable request, size_t length);
void ludii_engine_stop(const LudiiEngine *_Nonnull engine);
void ludii_engine_free(LudiiEngine *_Nullable engine);
void ludii_bytes_free(LudiiBytes bytes);
// Only in an engine built with TESTING=1.
void ludii_engine_for_testing(void);

#endif
