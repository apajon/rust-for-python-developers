uv venv --python 3.12 .verify
uv pip install --python .verify/bin/python target/wheels/*.whl
.verify/bin/python -I -c 'import atelier_native as m; print(m.__file__)'
