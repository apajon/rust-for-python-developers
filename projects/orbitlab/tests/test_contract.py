import os
import unittest
from reference import EclipseTracker as Reference

class Contract:
    factory = Reference
    def setUp(self):
        self.v = self.factory(False)
        self.addCleanup(self.v.clear)

    def test_trace(self):
        v = self.v
        log = []
        def record(kind):
            def receive(e):
                assert v.in_shadow() == e.in_shadow
                assert v.timestamp_ns == e.timestamp_ns
                log.append((kind, e.was_in_shadow, e.in_shadow, e.version))
            return receive
        v.on_sample(record("u"))
        v.on_transition(record("c"))
        v.on_ingress(record("r"))
        v.on_egress(record("f"))
        for x in (False, True, True, False):
            v.observe(x)
        assert log == [
            ("u", False, False, 0),
            ("u", False, True, 1),
            ("c", False, True, 1),
            ("r", False, True, 1),
            ("u", True, True, 1),
            ("u", True, False, 2),
            ("c", True, False, 2),
            ("f", True, False, 2)]
        assert v.version == 2


    def test_subscriptions(self):
        v = self.v
        log = []
        def first(e):
            log.append(1)
            v.on_transition(lambda e: log.append(3))
        v.on_sample(first)
        v.on_sample(lambda e: log.append(2))
        v.observe(True)
        assert log == [1, 2]
        v.observe(False)
        assert log == [1, 2, 1, 2, 3]


    def test_exception(self):
        v = self.v
        def fail(e):
            raise ValueError("capteur")
        v.on_sample(fail)
        v.on_transition(lambda e: self.fail("appel tardif"))
        with self.assertRaisesRegex(ValueError, "capteur"):
            v.observe(True)
        assert v.in_shadow() and v.version == 1
        v.clear()
        v.observe(False)
        assert not v.in_shadow()


    def test_recursive(self):
        v = self.v
        v.on_transition(lambda e: v.observe(False))
        with self.assertRaises(RuntimeError):
            v.observe(True)
        assert v.in_shadow()


    def test_bad_callback(self):
        v = self.v
        with self.assertRaises(TypeError):
            v.on_ingress(1)


    def test_snapshot(self):
        v = self.v
        log = []
        v.on_sample(lambda e: v.clear())
        v.on_transition(log.append)
        v.observe(True)
        v.observe(False)
        assert len(log) == 1
        assert log[0].in_shadow and log[0].version == 1


class Pure(Contract, unittest.TestCase):
    pass

if os.getenv("REFERENCE_ONLY") != "1":
    from orbitlab_native import EclipseTracker
    class Native(Contract, unittest.TestCase):
        factory = EclipseTracker


def trace(factory, initial, requests):
    value = factory(initial)
    events = []
    states = [(value.in_shadow(), value.version, ())]
    def record(kind):
        def receive(e):
            if (e.timestamp_ns, e.in_shadow, e.version) != (
                value.timestamp_ns, value.in_shadow(), value.version
            ):
                raise AssertionError("event and committed state differ")
            events.append((kind, e.was_in_shadow, e.in_shadow, e.version))
        return receive

    try:
        value.on_sample(record("u"))
        value.on_transition(record("c"))
        value.on_ingress(record("r"))
        value.on_egress(record("f"))
        for request in requests:
            value.observe(request)
            states.append((value.in_shadow(), value.version, tuple(events)))
        return states
    finally:
        value.clear()


class ShortSequences(unittest.TestCase):
    def test_all_prefixes(self):
        from itertools import product
        count = 0
        for length in range(5):
            for requests in product((False, True), repeat=length):
                for initial in (False, True):
                    with self.subTest(initial=initial, requests=requests):
                        expected = trace(Reference, initial, requests)
                        self.assertEqual(expected[0], (initial, 0, ()))
                        for i, current in enumerate(requests, 1):
                            old, version, past = expected[i - 1]
                            kinds = "u"
                            if old != current:
                                version += 1
                                kinds += "cr" if current else "cf"
                            extra = tuple((k, old, current, version)
                                          for k in kinds)
                            self.assertEqual(expected[i], (
                                current, version, past + extra))
                        if os.getenv("REFERENCE_ONLY") != "1":
                            actual = trace(EclipseTracker, initial, requests)
                            self.assertEqual(actual, expected)
                        count += 1
        self.assertEqual(count, 62)
