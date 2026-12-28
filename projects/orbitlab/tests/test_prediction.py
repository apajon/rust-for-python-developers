"""Predict the trace before reading the implementation."""
import unittest
from reference import EclipseTracker


class Prediction(unittest.TestCase):
    def test_pulse(self):
        v = EclipseTracker(False)
        log = []
        self.addCleanup(v.clear)
        v.on_sample(lambda e: log.append(("sample", e.version)))
        v.on_transition(lambda e: log.append(("change", e.version)))
        v.on_ingress(lambda e: log.append(("in", e.version)))
        v.on_egress(lambda e: log.append(("out", e.version)))
        for value in (True, True, False):
            v.observe(value)
        # BEGIN 1
        expected = [
            ("sample", 1), ("change", 1), ("in", 1),
            ("sample", 1),
            ("sample", 2), ("change", 2), ("out", 2),
        ]
        # END
        self.assertEqual(log, expected)
