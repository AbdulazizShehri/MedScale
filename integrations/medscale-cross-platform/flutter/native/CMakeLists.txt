cmake_minimum_required(VERSION 3.14)
project(medscale_ffi LANGUAGES C)

option(
  MEDSCALE_FFI_ENABLE_TEST_SESSION
  "Build the synthetic token-classification session used by tests"
  OFF
)
option(
  MEDSCALE_FFI_BUILD_TESTS
  "Build the native checks that run against the synthetic fixture session"
  OFF
)
set(
  MEDSCALE_ONNXRUNTIME_ROOT
  ""
  CACHE PATH
  "Extracted ONNX Runtime package containing headers and native libraries"
)

add_library(medscale_ffi SHARED medscale_ffi.c)
target_compile_features(medscale_ffi PRIVATE c_std_11)
target_compile_definitions(medscale_ffi PRIVATE MEDSCALE_FFI_BUILDING_LIBRARY)
target_include_directories(medscale_ffi PUBLIC "${CMAKE_CURRENT_SOURCE_DIR}")

if(MEDSCALE_FFI_ENABLE_TEST_SESSION)
  target_compile_definitions(medscale_ffi PRIVATE MEDSCALE_FFI_ENABLE_TEST_SESSION)
endif()

if(MEDSCALE_ONNXRUNTIME_ROOT)
  target_compile_definitions(medscale_ffi PRIVATE MEDSCALE_FFI_ONNXRUNTIME)
  # Android AARs ship headers/; desktop release archives ship include/.
  target_include_directories(
    medscale_ffi
    PRIVATE
      "${MEDSCALE_ONNXRUNTIME_ROOT}/headers"
      "${MEDSCALE_ONNXRUNTIME_ROOT}/include"
  )
  if(ANDROID)
    add_library(onnxruntime SHARED IMPORTED)
    set_target_properties(
      onnxruntime
      PROPERTIES IMPORTED_LOCATION
        "${MEDSCALE_ONNXRUNTIME_ROOT}/jni/${ANDROID_ABI}/libonnxruntime.so"
    )
    target_link_libraries(medscale_ffi PRIVATE onnxruntime)
  elseif(WIN32)
    target_link_libraries(
      medscale_ffi
      PRIVATE "${MEDSCALE_ONNXRUNTIME_ROOT}/lib/onnxruntime.lib"
    )
  else()
    find_library(
      MEDSCALE_ONNXRUNTIME_LIBRARY
      NAMES onnxruntime
      PATHS "${MEDSCALE_ONNXRUNTIME_ROOT}/lib"
      NO_DEFAULT_PATH
      REQUIRED
    )
    target_link_libraries(medscale_ffi PRIVATE "${MEDSCALE_ONNXRUNTIME_LIBRARY}")
  endif()
endif()

if(UNIX AND NOT APPLE)
  target_link_libraries(medscale_ffi PRIVATE m)
endif()
if(UNIX AND NOT APPLE AND NOT ANDROID)
  # The runtime ownership registry uses a pthread mutex.
  set(THREADS_PREFER_PTHREAD_FLAG ON)
  find_package(Threads REQUIRED)
  target_link_libraries(medscale_ffi PRIVATE Threads::Threads)
endif()

if(ANDROID)
  # Android 15+ devices with 16 KB memory pages can only map a shared library
  # whose ELF LOAD segments are aligned to at least 16 KB. NDK r28 and newer
  # link 64-bit libraries that way by default; this keeps r27 and older NDKs
  # compatible. scripts/android/check_elf_page_alignment.py verifies the result.
  target_link_options(medscale_ffi PRIVATE "-Wl,-z,max-page-size=16384")
endif()

set_target_properties(
  medscale_ffi
  PROPERTIES
    C_VISIBILITY_PRESET hidden
    VISIBILITY_INLINES_HIDDEN YES
    OUTPUT_NAME medscale_ffi
)

if(MEDSCALE_FFI_BUILD_TESTS)
  enable_testing()
  add_executable(medscale_ffi_tests tests/medscale_ffi_test.c)
  target_compile_features(medscale_ffi_tests PRIVATE c_std_11)
  target_compile_definitions(
    medscale_ffi_tests
    PRIVATE MEDSCALE_FFI_BUILDING_LIBRARY MEDSCALE_FFI_ENABLE_TEST_SESSION
  )
  if(UNIX AND NOT APPLE AND NOT ANDROID)
    target_link_libraries(medscale_ffi_tests PRIVATE m Threads::Threads)
  endif()
  add_test(NAME medscale_ffi_native_checks COMMAND medscale_ffi_tests)
endif()
