from dataclasses import dataclass

@dataclass
class TrajectoryReport:
    distance_m: float
    singular_count: int
    clamped_count: int
