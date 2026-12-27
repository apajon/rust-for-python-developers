from dataclasses import dataclass
from time import time_ns


@dataclass(frozen=True)
class Event:
    was_in_shadow: bool
    in_shadow: bool
    version: int
    timestamp_ns: int


class EclipseTracker:
    def __init__(self, value: bool):
        if type(value) is not bool:
            raise TypeError("bool attendu")
        self._value = value
        self._version = self._timestamp = 0
        self._busy = False
        self.clear()

    def in_shadow(self):
        return self._value

    @property
    def version(self):
        return self._version

    @property
    def timestamp_ns(self):
        return self._timestamp

    def clear(self):
        self._groups = [[], [], [], []]

    def _add(self, i, cb):
        if not callable(cb):
            raise TypeError("callable attendu")
        self._groups[i].append(cb)

    def on_sample(self, cb):
        self._add(0, cb)

    def on_transition(self, cb):
        self._add(1, cb)

    def on_ingress(self, cb):
        self._add(2, cb)

    def on_egress(self, cb):
        self._add(3, cb)

    def observe(self, value: bool):
        if type(value) is not bool:
            raise TypeError("bool attendu")
        if self._busy:
            raise RuntimeError("appel récursif")
        old = self._value
        version = self.version + (old != value)
        if version >= 2**64:
            raise OverflowError("version")
        t = time_ns()
        if t < 0:
            raise RuntimeError("horloge")
        self._timestamp = t
        self._value, self._version = value, version
        event = Event(old, value, version, t)
        todo = list(self._groups[0])
        if old != value:
            todo.extend(self._groups[1])
            todo.extend(self._groups[2 if value else 3])
        self._busy = True
        try:
            for cb in todo:
                cb(event)
        finally:
            self._busy = False
