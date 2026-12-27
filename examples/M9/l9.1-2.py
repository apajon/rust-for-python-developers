def exercise(factory):
    value = factory(False)
    history = []
    value.add_on_update(history.append)
    for request in (True, True, False):
        value.set(request)
    return value.get(), value.version, history
