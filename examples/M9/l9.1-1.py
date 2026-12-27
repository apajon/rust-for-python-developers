from smartvalue_native import SmartBool
v = SmartBool(False)
v.add_on_change(lambda e: print(e.old_value, e.new_value))
for x in (True, True, False):
    v.set(x)
print(v.get(), v.version)
