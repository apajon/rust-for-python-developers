events = []
def on_value(n):
    events.append(n)
    signal.clear()
