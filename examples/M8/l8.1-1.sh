mkdir -p atelier_native
cd atelier_native
uv venv --python 3.12 .venv
source .venv/bin/activate
uv pip install "maturin>=1.9.4,<2" pytest
python -c 'import sysconfig; print(sysconfig.get_config_var("EXT_SUFFIX"))'
