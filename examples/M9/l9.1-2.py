def exercise(factory):
    value = factory(False)
    history = []
    value.on_sample(history.append)
    for request in (True, True, False):
        value.observe(request)
    return value.in_shadow(), value.version, history
