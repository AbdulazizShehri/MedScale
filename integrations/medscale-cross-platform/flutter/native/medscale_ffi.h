#ifndef MEDSCALE_FFI_H
#define MEDSCALE_FFI_H

#include <stddef.h>
#include <stdint.h>

#if defined(_WIN32)
#if defined(MEDSCALE_FFI_BUILDING_LIBRARY)
#define MEDSCALE_FFI_API __declspec(dllexport)
#else
#define MEDSCALE_FFI_API __declspec(dllimport)
#endif
#else
#define MEDSCALE_FFI_API __attribute__((visibility("default")))
#endif

#ifdef __cplusplus
extern "C" {
#endif

/*
 * Version 2 requires a verified model digest at session creation and adds
 * runtime ownership, session-kind reporting, and live-runtime accounting.
 */
#define MEDSCALE_FFI_ABI_VERSION 2

/* Version of the medscale_session_api vtable that native adapters register. */
#define MEDSCALE_FFI_SESSION_API_VERSION 1

typedef enum medscale_status {
    MEDSCALE_STATUS_OK = 0,
    MEDSCALE_STATUS_INVALID_ARGUMENT = 1,
    MEDSCALE_STATUS_OUT_OF_MEMORY = 2,
    MEDSCALE_STATUS_RUNTIME_UNAVAILABLE = 3,
    MEDSCALE_STATUS_INFERENCE_FAILED = 4,
    MEDSCALE_STATUS_INVALID_OUTPUT = 5,
    MEDSCALE_STATUS_INTEGRITY_FAILED = 6
} medscale_status;

/* Which session implementation backs a runtime. */
typedef enum medscale_session_kind {
    MEDSCALE_SESSION_KIND_NONE = 0,
    /* Synthetic logits for tests; never evidence for a real runtime claim. */
    MEDSCALE_SESSION_KIND_FIXTURE = 1,
    /* ONNX Runtime linked into this library. */
    MEDSCALE_SESSION_KIND_ONNXRUNTIME = 2,
    /* An adapter registered through medscale_register_session_api. */
    MEDSCALE_SESSION_KIND_REGISTERED_ADAPTER = 3
} medscale_session_kind;

/* Bits returned by medscale_ffi_capabilities. */
#define MEDSCALE_FFI_CAPABILITY_ONNXRUNTIME 1u
#define MEDSCALE_FFI_CAPABILITY_FIXTURE_SESSION 2u
#define MEDSCALE_FFI_CAPABILITY_REGISTERED_ADAPTER 4u

typedef struct medscale_runtime medscale_runtime;

typedef struct medscale_span {
    int64_t start;
    int64_t end;
    double score;
    char *label;
} medscale_span;

typedef struct medscale_span_list {
    medscale_span *items;
    size_t count;
} medscale_span_list;

typedef struct medscale_token_batch {
    const int64_t *input_ids;
    const int64_t *attention_mask;
    const int64_t *start_offsets;
    const int64_t *end_offsets;
    size_t token_count;
} medscale_token_batch;

/*
 * Native ONNX Runtime adapters register this narrow session interface once at
 * process start. The adapter owns its session and logits allocations; the shim
 * owns decoding, span allocation, and de-identification. abi_version must be
 * MEDSCALE_FFI_SESSION_API_VERSION.
 *
 * The shim hashes the model file and compares it with the verified digest
 * before it calls create. Adapter error text is never surfaced to callers;
 * the shim reports a fixed, value-free message instead.
 */
typedef struct medscale_session_api {
    uint32_t abi_version;
    void *(*create)(
        const char *model_path,
        const char *const *labels,
        size_t label_count,
        char *error,
        size_t error_capacity
    );
    medscale_status (*run)(
        void *session,
        const medscale_token_batch *batch,
        float **logits,
        size_t *sequence_length,
        size_t *label_count,
        char *error,
        size_t error_capacity
    );
    void (*release_logits)(void *session, float *logits);
    void (*destroy)(void *session);
} medscale_session_api;

MEDSCALE_FFI_API uint32_t medscale_ffi_abi_version(void);

/* Bitwise OR of the MEDSCALE_FFI_CAPABILITY_* flags this build supports. */
MEDSCALE_FFI_API uint32_t medscale_ffi_capabilities(void);

MEDSCALE_FFI_API medscale_status medscale_register_session_api(
    const medscale_session_api *api
);

/*
 * Creates a runtime for one verified model file.
 *
 * model_sha256 is the bundle manifest digest of the file, written as
 * "sha256:" followed by 64 lowercase hex characters. The shim hashes the file
 * before any session exists and fails with MEDSCALE_STATUS_INTEGRITY_FAILED on
 * a mismatch. The built-in ONNX Runtime session is created from the same bytes
 * that were hashed. owner is an identifier from medscale_runtime_owner_create,
 * or zero for an unowned runtime.
 */
MEDSCALE_FFI_API medscale_status medscale_runtime_create(
    const char *model_path,
    const char *model_sha256,
    const char *const *labels,
    size_t label_count,
    uint64_t owner,
    medscale_runtime **runtime
);

/*
 * Frees a runtime exactly once. Destroying a runtime that was already freed,
 * for example by medscale_runtime_owner_release, is a no-op.
 */
MEDSCALE_FFI_API void medscale_runtime_destroy(medscale_runtime *runtime);

/* Returns the medscale_session_kind of a runtime. */
MEDSCALE_FFI_API int32_t medscale_runtime_session_kind(
    const medscale_runtime *runtime
);

/* Number of runtimes that have been created and not yet freed. */
MEDSCALE_FFI_API uint64_t medscale_runtime_live_count(void);

/* Returns a new non-zero owner identifier for runtime ownership. */
MEDSCALE_FFI_API uint64_t medscale_runtime_owner_create(void);

/*
 * Frees every runtime still held by owner and returns how many were freed.
 * Call it only after every thread that used those runtimes has stopped, for
 * example from an isolate exit listener.
 */
MEDSCALE_FFI_API uint64_t medscale_runtime_owner_release(uint64_t owner);

MEDSCALE_FFI_API medscale_status medscale_runtime_extract_pii(
    medscale_runtime *runtime,
    const char *text,
    const medscale_token_batch *batch,
    double threshold,
    medscale_span_list *spans
);

MEDSCALE_FFI_API medscale_status medscale_runtime_deidentify(
    medscale_runtime *runtime,
    const char *text,
    const medscale_token_batch *batch,
    double threshold,
    char **deidentified_text,
    medscale_span_list *spans
);

MEDSCALE_FFI_API void medscale_span_list_free(medscale_span_list *spans);

MEDSCALE_FFI_API void medscale_string_free(char *value);

/*
 * The returned message comes from a fixed vocabulary. It never contains
 * source note text, file paths, digests, or adapter-provided text.
 */
MEDSCALE_FFI_API const char *medscale_last_error(void);

#ifdef __cplusplus
}
#endif

#endif
