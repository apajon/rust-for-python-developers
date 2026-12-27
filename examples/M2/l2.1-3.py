from dataclasses import dataclass

@dataclass(frozen=True)
class Sample:
    id: int
    value: float
