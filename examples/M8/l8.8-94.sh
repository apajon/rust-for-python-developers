wheels="$(mktemp -d)"
check="$(mktemp -d)"
maturin build --locked --release -i python --out "$wheels"
python -m zipfile -l "$wheels"/*.whl
uv venv --python 3.12 "$check/env"
verify="$check/env/bin/python"
uv pip install --python "$verify" --no-deps "$wheels"/*.whl
"$verify" -I -c 'import atelier_native as m; print(m.LESSON, m.__file__)'
uv pip install --python "$verify" "pytest>=8,<10"
"$verify" -I -m pytest -q tests/test_api.py
