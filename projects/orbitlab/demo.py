from orbitlab_native import EclipseTracker

v = EclipseTracker(False)
v.on_ingress(lambda e: print("Entrée dans l’ombre"))
v.on_transition(lambda e: print(e.was_in_shadow, e.in_shadow))
for value in (True, True, False):
    v.observe(value)
print(v.in_shadow(), v.version)
v.clear()
