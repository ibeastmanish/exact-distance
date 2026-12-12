"""Independent check of exact_distance using Python's exact rationals.

Every finite float converts to fractions.Fraction exactly, so the squared
distances below are computed with no rounding at all. This shares no code
with the Rust implementation.

    cargo run --release --example dump_cases > cases.txt
    python3 verify/check.py cases.txt
"""
import struct
import sys
from fractions import Fraction


def f(hexbits):
    return Fraction(struct.unpack("<d", struct.pack("<Q", int(hexbits, 16)))[0])


def sign(x):
    return (x > 0) - (x < 0)


def main(path):
    n = bad = 0
    with open(path) as fh:
        for line in fh:
            *c, r = line.split()
            px, py, ax, ay, bx, by = map(f, c)
            truth = sign((ax - px) ** 2 + (ay - py) ** 2 - (bx - px) ** 2 - (by - py) ** 2)
            n += 1
            if truth != int(r):
                bad += 1
                print("MISMATCH", line.strip())
    print(f"checked {n} cases, {bad} mismatches")
    return 1 if bad else 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1]))
