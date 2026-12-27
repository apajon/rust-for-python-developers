import importlib.util
import sys
import sysconfig

spec = importlib.util.find_spec("math")
print(sys.executable)
print(spec.origin, type(spec.loader).__name__)
print(sysconfig.get_config_var("EXT_SUFFIX"))
