# Why the distance comparison works

The inputs are finite binary64 numbers. All statements refer to the exact
real values of those bits. If two decimal coordinates already rounded to the
same float before the call, the original distinction is gone.

We compare squared distances. Squaring preserves order on nonnegative numbers
and avoids rounding a square root. A floating-point tie never decides the result.

## Floating-point filter

This is a hand derivation. It assumes IEEE 754 round-to-nearest, ties-to-even,
gradual underflow and the operations in the source order. Write `u = 2^-53`
and `t = 2^-1074`. A nonfinite sum bypasses this filter unless rescaling
succeeds.

Let A and B be the exact squared distances, a and b the computed ones,
and S = a + b in real arithmetic. For finite results we can model an operation
as its exact result times (1 + δ), plus an absolute error, where |δ| ≤ u
and the absolute error is at most t/2. Only underflow needs the latter term.
A subnormal difference of two binary64 inputs is exact because both are
integer multiples of t.

Each component of A encounters four relative factors. The rounded difference
appears twice in its square, followed by rounding the multiplication and
the sum. Both components are nonnegative. The two product errors contribute
at most t(1 + u) after addition, and the addition itself at most t/2.
Thus, with q = (1 + u)^4 − 1,

    |a − A| ≤ q A + 2t
    |b − B| ≤ q B + 2t
    A + B   ≤ (S + 4t) / (1 − q).

Rounding the final subtraction costs at most uS + t/2. Substitution gives

    |fl(a − b) − (A − B)| ≤ (q / (1 − q) + u) S + (4 / (1 − q) + 1/2) t
                           < 6u S + 6t.

The threshold is rounded too. Using the same lower bound on each operation
in `fl(fl(8u * fl(a + b)) + 64t)` gives at least
`8u (1 − u)^3 S + 62t`, larger than the last error bound. Only a strict
comparison outside this threshold returns a sign.

## One retry at extreme scales

On overflow the filter tries multiplying every coordinate by 2^-564.
Even the largest magnitude then lies below 2^460. For a zero or subnormal
sum it tries 2^564, taking the smallest nonzero magnitude to 2^-510.
Its square is normal. The retry is optional and uses the same filter.

Each scaled value must convert back to the original using the reciprocal
power of two. Upscaling is exact unless it overflows. For downscaling, if
any low bits disappear, upscaling the rounded value cannot restore them.
For example, the predecessor of 2^-458 rounds up to the smallest normal
number when scaled down, but fails the round trip. All integer calculations
always start from the original coordinates.

## Exact integer paths

An input with exponent field E and fraction F has magnitude

- `F × 2^-1074` when E is zero, including signed zero
- `(2^52 + F) × 2^(E − 1075)` otherwise.

Attach the sign, remove trailing powers of two from each nonzero integer
mantissa and increase its exponent accordingly. Take the smallest resulting
exponent as the common grid unit. Zeros need no shift. Multiplying every
coordinate by the same positive factor preserves the comparison.

If all six scaled integers have at most 62 magnitude bits, each coordinate
difference has magnitude below 2^63. Adding the two squares gives a result
strictly below 2^127, which fits in a signed 128-bit integer. The code checks
the bit widths **before** shifting. When this check fails, BigInt constructs
a common grid directly from the original mantissas, with no width limit.

The Rust reference shares the bit decomposition with the optimized code.
The Python checker instead decodes raw binary64 bits and uses Fraction.
Neither the test suite nor this argument is a machine-checked proof.
