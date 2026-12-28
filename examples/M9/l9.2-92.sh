wheel_dir=$(mktemp -d)
maturin build --locked --release -m native/Cargo.toml \
    -i python --out "$wheel_dir"
uv venv --python 3.12 "$wheel_dir/check"
py="$wheel_dir/check/bin/python"
uv pip install --python "$py" --no-deps "$wheel_dir"/*.whl
"$py" -I -c 'import orbitlab_native as m; print(m.__file__)'
"$py" -m unittest discover -s tests
