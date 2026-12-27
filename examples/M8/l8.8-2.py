from pathlib import Path
from zipfile import ZipFile

for wheel in Path("target/wheels").glob("*.whl"):
    print(wheel.name)
    with ZipFile(wheel) as z:
        for name in z.namelist():
            if name.endswith((".so", ".pyd", "WHEEL")):
                print(name)
