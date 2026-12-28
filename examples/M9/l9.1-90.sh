uv venv --python 3.12 .venv
source .venv/bin/activate
REFERENCE_ONLY=1 python -m unittest discover -s tests -p test_prediction.py
REFERENCE_ONLY=1 python -m unittest discover -s tests -p test_contract.py
