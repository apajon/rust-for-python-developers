import os
import unittest
from reference import SmartBool as Reference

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
                assert v.get() == e.new_value
                assert v.timestamp_ns == e.timestamp_ns
                log.append((kind, e.old_value, e.new_value, e.version))
            return receive
        v.add_on_update(record("u"))
        v.add_on_change(record("c"))
        v.add_on_rise(record("r"))
        v.add_on_fall(record("f"))
        for x in (False, True, True, False):
            v.set(x)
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
            v.add_on_change(lambda e: log.append(3))
        v.add_on_update(first)
        v.add_on_update(lambda e: log.append(2))
        v.set(True)
        assert log == [1, 2]
        v.set(False)
        assert log == [1, 2, 1, 2, 3]


    def test_exception(self):
        v = self.v
        def fail(e):
            raise ValueError("capteur")
        v.add_on_update(fail)
        v.add_on_change(lambda e: self.fail("appel tardif"))
        with self.assertRaisesRegex(ValueError, "capteur"):
            v.set(True)
        assert v.get() and v.version == 1
        v.clear()
        v.set(False)
        assert not v.get()


    def test_recursive(self):
        v = self.v
        v.add_on_change(lambda e: v.set(False))
        with self.assertRaises(RuntimeError):
            v.set(True)
        assert v.get()


    def test_bad_callback(self):
        v = self.v
        with self.assertRaises(TypeError):
            v.add_on_rise(1)


    def test_snapshot(self):
        v = self.v
        log = []
        v.add_on_update(lambda e: v.clear())
        v.add_on_change(log.append)
        v.set(True)
        v.set(False)
        assert len(log) == 1
        assert log[0].new_value and log[0].version == 1


class Pure(Contract, unittest.TestCase):
    pass

if os.getenv("REFERENCE_ONLY") != "1":
    from smartvalue_native import SmartBool
    class Native(Contract, unittest.TestCase):
        factory = SmartBool


def trace(factory, initial, requests):
    value = factory(initial)
    events = []
    states = [(value.get(), value.version, ())]
    def record(kind):
        def receive(e):
            if (e.timestamp_ns, e.new_value, e.version) != (
                value.timestamp_ns, value.get(), value.version
            ):
                raise AssertionError("event and committed state differ")
            events.append((kind, e.old_value, e.new_value, e.version))
        return receive

    try:
        value.add_on_update(record("u"))
        value.add_on_change(record("c"))
        value.add_on_rise(record("r"))
        value.add_on_fall(record("f"))
        for request in requests:
            value.set(request)
            states.append((value.get(), value.version, tuple(events)))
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
                            actual = trace(SmartBool, initial, requests)
                            self.assertEqual(actual, expected)
                        count += 1
        self.assertEqual(count, 62)
