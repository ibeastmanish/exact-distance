import io
import unittest
from contextlib import redirect_stderr

from check import check

ZERO = "0000000000000000"
ONE = "3ff0000000000000"
TINY = "0000000000000001"
CASE = f"{ZERO} {ZERO} {ONE} {TINY} {ONE} {ZERO}"


class CheckerTests(unittest.TestCase):
    def test_exact_difference_below_float_resolution(self):
        self.assertEqual(check([CASE + " 1"], expected=1), (1, 0))
        with redirect_stderr(io.StringIO()):
            self.assertEqual(check([CASE + " 0"]), (1, 1))

    def test_incomplete_input(self):
        with self.assertRaisesRegex(ValueError, "no test cases"):
            check([])
        with self.assertRaisesRegex(ValueError, "expected 2"):
            check([CASE + " 1"], expected=2)

    def test_malformed_input(self):
        for case in ("", CASE + " 2", CASE.replace(ONE, "xyz") + " 1",
                     CASE.replace(ONE, "7ff0000000000000") + " 1"):
            with self.subTest(case=case), self.assertRaisesRegex(ValueError, "line 1"):
                check([case])
