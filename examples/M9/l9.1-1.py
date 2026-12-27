from orbitlab_native import EclipseTracker
v = EclipseTracker(False)
v.on_transition(lambda e: print(e.was_in_shadow, e.in_shadow))
for x in (True, True, False):
    v.observe(x)
print(v.in_shadow(), v.version)
