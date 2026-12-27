from smartvalue_native import SmartBool

v = SmartBool(False)
v.add_on_rise(lambda e: print("Front montant"))
v.add_on_change(lambda e: print(e.old_value, e.new_value))
for value in (True, True, False):
    v.set(value)
print(v.get(), v.version)
v.clear()
