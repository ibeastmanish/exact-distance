"""Check dump_cases output with exact rationals, independently of Rust.

    cargo run --release --locked --example dump_cases > cases.txt
    python3 verify/check.py cases.txt --expected 100000
"""

import argparse
from fractions import Fraction
import re
import struct
import sys


def coordinate(bits):
    if not re.fullmatch(r"[0-9a-fA-F]{16}", bits):
        raise ValueError("expected a 16-digit hex coordinate")
    return Fraction(struct.unpack(">d", bytes.fromhex(bits))[0])


def check(lines, expected=None):
    count = bad = 0
    for count, line in enumerate(lines, 1):
        fields = line.split()
        if len(fields) != 7 or fields[-1] not in ("-1", "0", "1"):
            raise ValueError(f"line {count}: expected six coordinates and a sign")
        try:
            px, py, ax, ay, bx, by = map(coordinate, fields[:6])
        except (ValueError, OverflowError) as exc:
            raise ValueError(f"line {count}: {exc}") from exc
        delta = (ax - px) ** 2 + (ay - py) ** 2 - (bx - px) ** 2 - (by - py) ** 2
        truth = (delta > 0) - (delta < 0)
        if truth != int(fields[-1]):
            bad += 1
            if bad <= 5:
                print(f"line {count}: expected {truth}, got {line.strip()}", file=sys.stderr)
    if not count:
        raise ValueError("no test cases")
    if expected is not None and count != expected:
        raise ValueError(f"expected {expected} cases, received {count}")
    return count, bad


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("path", type=argparse.FileType("r"))
    parser.add_argument("--expected", type=int, help="require exactly this many cases")
    args = parser.parse_args()
    try:
        with args.path as lines:
            count, bad = check(lines, args.expected)
    except ValueError as exc:
        parser.error(str(exc))
    print(f"checked {count} cases, {bad} mismatches")
    return int(bad != 0)


if __name__ == "__main__":
    sys.exit(main())
