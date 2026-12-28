rustc -vV
python -I - <<'PYTHON'
import sys, sysconfig
import atelier_native as m
from atelier_native import atelier_native as binary
print(sys.executable)
print(m.__file__)
print(binary.__file__)
print(sysconfig.get_config_var("EXT_SUFFIX"))
print(m.ping())
PYTHON
