from dataclasses import dataclass, replace

@dataclass
class Sample:
    sensor_id: int
    value: float
    timestamp_ns: int

first = Sample(12, 20.0, 5)
second = first
third = replace(first, value=21.5)
first.value = 19.0
print(second.value, third.value)
