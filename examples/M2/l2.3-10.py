from dataclasses import dataclass

@dataclass(frozen=True)
class Offline:
    pass

@dataclass(frozen=True)
class Valid:
    value: float

@dataclass(frozen=True)
class Fault:
    code: int

type Reading = Offline | Valid | Fault

def describe(r: Reading) -> str:
    match r:
        case Valid(value):
            return f"{value} V"
        case Fault(code):
            return f"E{code}"
        case Offline():
            return "offline"

print(describe(Valid(0.0)), describe(Fault(0)))
