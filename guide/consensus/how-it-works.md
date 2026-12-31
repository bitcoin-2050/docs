<!-- title: How Bitcoin header rules are checked: bitcoin2050-consensus -->
<!-- description: How bitcoin2050-consensus judges a header: twelve rules in the order nodes check them, exact 256-bit numbers, and the tests that compare it to others. -->
# How it works

## Twelve rules, always in the same order

A header can break several rules at once. The first one broken gives the error, and the order is that of nodes: two programs that follow it give the same reason.

1. **The work**, from the header alone: the target is a real one, not easier than the network allows, and the hash is not above it.
2. **The difficulty**: the bits are those expected at this height.
3. **The time**: after the median of the eleven blocks before, and not more than two hours ahead of your clock. On testnet4, the first block of a period may not go back by more than ten minutes.
4. **The version**: 2, 3 then 4 at least, from the heights of BIP34, BIP66 and BIP65 on.

The list is in the crate: `HEADER_RULES` and `BLOCK_RULES` give, for each rule, its identifier, what it asks, the reason and the BIP. [Errors](errors.md) shows it.

## What it reads

A rule reads the header, the time and the bits of the headers before it, and the clock you give. It never asks for a header above the parent.

Most headers need the eleven before. At the start of a period, one more is read, the first of the last period. On a test network, a walk back of up to a period may be needed: make `header_at` answer at once.

## Exact numbers

A target has 256 bits, and the crate has its own type for it, `U256`, with only the operations that the rules need. Each one that could lose a bit is checked. A computation that would not fit gives an error, not a wrong number.

## How it is checked

- **Known values**: the first header of each network, retargets of mainnet, targets that are negative, zero or too large.
- **Headers of testnet4**, one for each way the difficulty can be decided, but one: a target that grows four times is tried on headers made for the test.
- **A second writing** of the arithmetic, simple and slow, compared on drawn values, and the retarget of `rust-bitcoin`.
- **Every rule**, reached exactly then broken by the least: one second, one block, one unit.
- **Fuzz targets** for the short form of the target, and for the rules of a header.
