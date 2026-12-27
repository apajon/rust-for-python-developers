# How to use this book
## Learning path
Start with the toolchain and a two-link planar robot. Then design a measurement registry and expose EclipseTracker as a native Python extension.
## One lesson at a time
Predict the result before running each experiment. When a program deliberately fails, locate the first diagnostic. Mark the line that created the constraint and the line that violates it. Explain the conflict before editing your code. Compare your reasoning with the same lesson number in Volume II.
## Running examples
Unless stated otherwise, experiments are independent. In mixed snippets, put executable statements inside main and define types and functions at module scope. Consecutive snippets may reuse earlier definitions. Compile deliberately incorrect examples separately. Volume II includes the robot and EclipseTracker project files in appendices A and B.
## Environment
The examples target stable Rust, edition 2024, standard CPython 3.12 and PyO3 0.27.2. You can read the entire book offline. Install the toolchain and cache dependencies before trying to build offline. The project tests compare the Python reference with the native implementation. Use the same interpreter for building and testing a Python wheel.
