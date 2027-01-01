<!-- title: Build SHRINCS from source in C: one file, CMake, pkg-config -->
<!-- description: Compile and link bitcoin2050-shrincs, the post-quantum signature library in C99: a single source file, a CMake target, an installed package, and the ARM engine. -->
# Add it to your project

The whole library is one source file to compile, in C99. Its header works from C and from C++. Take the way that suits you.

## Compile it with your files

Copy the folder `shrincs` beside your program, or only its `include/` and `src/`:

```sh
cc -std=c99 -O2 -Ishrincs/include -c shrincs/src/shrincs.c
cc -std=c99 -O2 -Ishrincs/include -c my_program.c
cc shrincs.o my_program.o -o my_program
```

Compile it with optimisation: a signature without a state takes more than a million hashes.

## With CMake

Put the folder in yours. Only the library is built, without its tests:

```cmake
add_subdirectory(shrincs)
target_link_libraries(my_program PRIVATE bitcoin2050::shrincs)
```

## Installed on the system

```sh
cmake -B build && cmake --build build && ctest --test-dir build
cmake --install build
```

Then `find_package(bitcoin2050_shrincs 1.0.1 CONFIG REQUIRED)` in CMake, or `pkg-config --cflags --libs bitcoin2050_shrincs`.

## The engine

Every function takes a `shrincs_engine`: what computes SHA-256. It changes the speed and nothing else.

- `shrincs_engine_fastest()` gives the best one for this processor. Call it once, and keep the answer.
- `SHRINCS_ENGINE_PORTABLE` is plain C, and works everywhere.
- The instructions of the processor are used if the library was built for them. CMake does it by itself; by hand, add `-DSHRINCS_ARM_SHA2=1` on a 64-bit ARM processor, or `-DSHRINCS_X86_AVX2=1` on x86-64. The latter takes the SHA instructions where they are, and else AVX2, which hashes eight blocks at once. The program asks the processor when it runs: without these instructions, it takes plain C.

## The stack

Give a thread that makes keys or signs the stack that the header names, `SHRINCS_STACK_BYTES`: 64 KiB, and 128 KiB on Windows, which counts by 64 KiB and keeps some for itself. A thread that also runs jobs of the library itself needs `SHRINCS_STACK_WITH_JOBS_BYTES`, 80 KiB, and 128 KiB on Windows. Linux gives no thread less than 128 KiB on 64-bit ARM. The library overwrites 46 KiB of it at the end, more than it uses, so that nothing of the secret stays.

## Where it was tried

It was built and tested with Clang and with GCC, on Linux and macOS for 64-bit ARM, and on Linux for x86-64: AVX2 on a real processor, the SHA instructions in an emulator. On Windows, for x86-64, it was built and tested with the compiler of Microsoft, and takes plain C there. Run its tests on your machine, with `ctest`, before you count on it.

The authors of SHRINCS write their own library, [libshrincs](https://github.com/SHRINCS/libshrincs). Both use the names `shrincs.h` and `shrincs_…`: a program links one or the other.
