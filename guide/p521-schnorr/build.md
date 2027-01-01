<!-- title: Compile and link the P-521 Schnorr library in a C project -->
<!-- description: Add bitcoin2050-p521-schnorr to a C or C++ project: one file to compile, CMake, pkg-config, and the options that turn on its modules. -->
# Add it to your project

The whole library is one source file to compile, in C99. Its header works from C and from C++. Take the way that suits you.

## Compile it with your files

Copy the folder `p521-schnorr` beside your program, or only its `include/` and `src/`:

```sh
cc -std=c99 -O2 -Ip521-schnorr/include -c p521-schnorr/src/p521_schnorr.c
cc -std=c99 -O2 -Ip521-schnorr/include -c my_program.c
cc p521_schnorr.o my_program.o -o my_program
```

Compile it with optimisation: `-O2` at least. Without it, it is right and slow.

## With CMake

Put the folder in yours. Only the library is built, without its tests:

```cmake
add_subdirectory(p521-schnorr)
target_link_libraries(my_program PRIVATE bitcoin2050::p521_schnorr)
```

## Installed on the system

```sh
cmake -B build && cmake --build build && ctest --test-dir build
cmake --install build
```

Then `find_package(bitcoin2050_p521_schnorr 1.1.1)` in CMake, or `pkg-config --cflags --libs bitcoin2050_p521_schnorr`.

## The modules

Some parts are off unless you ask for them. Each has a header of its own:

| Module | Header | When you compile | With CMake |
| --- | --- | --- | --- |
| [Joint signatures](joint.md) | `p521_schnorr_musig2.h` | `-DP521_SCHNORR_MODULE_MUSIG2` | `-DBITCOIN2050_P521_SCHNORR_MODULE_MUSIG2=ON` |
| [Signatures by some of the members](threshold.md) | `p521_schnorr_frost.h` | `-DP521_SCHNORR_MODULE_FROST` | `-DBITCOIN2050_P521_SCHNORR_MODULE_FROST=ON` |
| [Signatures locked to a secret](adaptor.md) | `p521_schnorr_adaptor.h` | `-DP521_SCHNORR_MODULE_ADAPTOR` | `-DBITCOIN2050_P521_SCHNORR_MODULE_ADAPTOR=ON` |
| [Data in a key](commitments.md) | `p521_schnorr_tweak.h` | `-DP521_SCHNORR_MODULE_TWEAK` | `-DBITCOIN2050_P521_SCHNORR_MODULE_TWEAK=ON` |
| [A tree of keys](key-tree.md) | `p521_schnorr_derivation.h` | `-DP521_SCHNORR_MODULE_DERIVATION` | `-DBITCOIN2050_P521_SCHNORR_MODULE_DERIVATION=ON` |
| [The format of the draft BIP](how-it-works.md#the-format-of-the-draft-bip) | `p521_schnorr_bip.h` | `-DP521_SCHNORR_MODULE_BIP` | `-DBITCOIN2050_P521_SCHNORR_MODULE_BIP=ON` |

If you forget one, the program compiles and does not link.

## Where it was tried

Its tests pass with Clang and with GCC, on Linux and macOS for 64-bit ARM and on Linux for x86-64, and with the compiler of Microsoft on Windows for x86-64. Run them on your machine, with `ctest`, before you count on it.
