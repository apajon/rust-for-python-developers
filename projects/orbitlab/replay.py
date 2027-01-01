"""Replay one client against the reference or the installed extension."""
import argparse


def replay(factory, fail):
    tracker = factory(False)
    history = []
    error = LookupError("journal")
    step = 0

    def record(label):
        def receive(event):
            history.append(event)
            print(step, label, int(event.was_in_shadow), int(event.in_shadow),
                  event.version, int(tracker.in_shadow()))
        return receive

    def interrupt(event):
        tracker.clear()
        raise error

    tracker.on_sample(record("sample"))
    if fail:
        tracker.on_transition(interrupt)
    tracker.on_transition(record("change"))
    tracker.on_ingress(record("in"))
    tracker.on_egress(record("out"))
    try:
        for step, value in enumerate((True, True, False), 1):
            try:
                tracker.observe(value)
            except LookupError as exc:
                if exc is not error:
                    raise
                print(step, "error", int(tracker.in_shadow()), tracker.version)
            print(step, "state", int(tracker.in_shadow()), tracker.version)
    finally:
        tracker.clear()
    first = history[0]
    print("first", int(first.was_in_shadow), int(first.in_shadow), first.version)


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--native", action="store_true")
    parser.add_argument("--fail", action="store_true")
    args = parser.parse_args()
    if args.native:
        from orbitlab_native import EclipseTracker
    else:
        from reference import EclipseTracker
    replay(EclipseTracker, args.fail)
