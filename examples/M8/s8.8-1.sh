# Dans atelier_native, avec une seule roue compatible
uv venv --python 3.12 .wheel-env
PY="$PWD/.wheel-env/bin/python"
uv pip install --python "$PY" target/wheels/*.whl pytest
(cd /tmp && "$PY" -c 'import atelier_native as a; print(a.__file__)')
"$PY" -m pytest -q
