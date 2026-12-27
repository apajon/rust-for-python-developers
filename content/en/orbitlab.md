OrbitLab tracks simulated satellite observations. True means the satellite is in shadow. Call observe to record a sample and in_shadow to read its state. Use on_sample for every observation, on_transition for changes, on_ingress for entry into shadow and on_egress for exit.

Use standard Python 3.12, stable Rust 2024 and uv. Run these commands in projects/orbitlab on macOS or Linux. The first installation requires access to dependencies.

{{commands}}

Keep a single compatible wheel in the output directory. The full test suite requires the native module. REFERENCE_ONLY tests just the Python implementation. See solutions 9.1 and 9.2 for the design decisions.

Every accepted observe records system time in nanoseconds since the Unix epoch. Zero denotes the initial timestamp. The version counts changes. Dispatch update first, then change and the corresponding edge if the value changed. State is committed before callbacks run. An exception stops delivery. New registrations and clear take effect on the next cycle. Recursive observe calls are rejected.

Callbacks are held by strong references. Call clear at shutdown, especially when a closure captures the instance. This example provides no custom traversal for Python garbage collection. It assumes synchronous single-threaded use with ordinary Python booleans and offers no real-time guarantees. Build the binary locally.
