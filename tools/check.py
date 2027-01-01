"""Compile and execute the book's examples. Run from the repository root."""

import json
import re
import subprocess as sp
import sys
import tempfile
import tomllib
from collections import Counter
from pathlib import Path

if __package__:
    from .snippets import FILES, MARK, ROOT, code, expand
else:
    from snippets import FILES, MARK, ROOT, code, expand

FAIL = {
    "l7.3-3": "E0597",
    "l4.2-11": "E0369",
    "l4.4-11": "E0308",
    "l4.2-10": "E0277",
    "l3.2-10": "E0382",
    "l3.3-10": "E0382",
    "l3.4-10": "E0502",
    "l3.6-10": "E0597",
    "l3.8-10": "E0507",
    "l3.2-4": "E0382",
    "l3.3-4": "E0204",
    "l3.4-4": "E0506",
    "l3.6-6": "E0515",
    "l3.7-3": "E0040",
    "l1.1-3": "E0308",
    "l1.6-2": "E0004",
    "l3.2-1": "E0382",
    "l3.2-2": "E0382",
    "l3.4-1": "E0502",
    "l3.4-2": "E0502",
    "l3.5-1": "E0499",
    "l3.5-2": "E0499",
    "l3.6-2": "E0106",
    "l3.6-4": "E0597",
    "l3.8-3": "E0507",
}
CONTEXT = {
    "l4.3-11": "l4.3-1 l4.3-2 l4.3-3",
    "l4.4-11": "l4.4-2",
    "s4.5-11": "s4.5-1",
    "s5.2-10": "l5.2-2 l5.2-3",
    "s5.3-10": "l5.3-2",
    "s5.4-10": "l5.3-1 s5.3-1 l5.4-1",
    "s4.3-10": "l4.3-1 l4.3-2 l4.3-3",
    "s4.4-10": "l4.4-2",
    "s1.5-1": "s1.4-1",
    "l2.2-3": "l2.2-2",
    "l3.6-4": "l3.6-3",
    "l4.1-3": "l4.1-2",
    "l4.2-3": "l4.2-2",
    "l4.3-2": "l4.3-1",
    "l4.3-3": "l4.3-1",
    "l4.4-1": "l4.3-1",
    "l4.4-3": "l4.4-2",
    "l5.2-3": "l5.2-2",
    "l6.4-4": "l6.4-2",
    "l6.2-1": "l5.4-1",
    "l7.4-2": "l7.4-1",
    "s2.8-1": "l2.8-1",
    "s3.7-1": "l3.7-1",
    "s4.2-1": "s4.1-1",
    "s4.3-1": "l4.3-1 l4.3-2",
    "s4.4-1": "l4.3-1 l4.4-1",
    "s5.2-1": "l5.2-1",
    "s5.3-1": "l5.3-1",
    "s5.4-1": "l5.3-1 s5.3-1 l5.4-1",
    "s6.3-1": "l5.4-1",
    "s6.4-2": "l5.4-1",
    "s7.3-1": "l7.3-1",
}
CHECKS = {
    "s1.3-1": "assert_eq!(distance_2d(1.,2.,4.,6.),5.); assert_eq!(calibrated_position(-1250,25),-1.225);",
    "s1.5-1": """assert_eq!(mat_vec_3d([[1.,2.,3.],[4.,5.,6.],[7.,8.,9.]],[1.,2.,3.]),[14.,32.,50.]);
        assert_eq!(clamp_joints([2.;6],[-1.;6],[1.;6]),[1.;6]);""",
    "s1.6-1": 'assert_eq!(state((false,true,true)),"Fault"); assert_eq!(vector([1,0,0]),"X");',
    "s2.3-1": "assert!(!may_move(&State::Fault(1))); assert!(may_move(&State::Ready));",
    "s5.1-1": 'assert_eq!(positive(-1),Err("negative")); assert_eq!(positive(0),Err("zero")); assert_eq!(positive(1),Ok(1)); let m=Map::new();assert_eq!(require(&m,"x"),Err("missing"));',
    "s4.2-1": "check();",
    "s2.8-1": """let mut r=Registry::new();
        for (t,x) in [(1,2.),(1,9.),(2,f64::NAN)] {
            r.push(Measurement{id:12,value:x,timestamp_ns:t});
        }
        assert_eq!(r.get(12).unwrap().value,2.);""",
    "l1.7-2": """let q=[0.1,0.2]; let j=jacobian(q,LENGTHS);
        for i in 0..2 { let col=numerical_column(q,i);
        for r in 0..2 { assert!((col[r]-j[r][i]).abs()<1e-8); } }""",
    "s1.4-1": "assert_eq!(sum_even(6),12); assert_eq!(steps_to_target(4.,2.),2);",
    "l2.6-3": "assert_eq!(energy(&[2.,-1.,4.]),20.);",
}


def inventory():
    used = set()
    for path in (ROOT / "content").glob("*/*/*/*.md"):
        text = path.read_text()
        expand(text)
        refs = MARK.findall(text)
        used.update(refs)
        if re.search(r"^~~~(rust|python|toml|sh)", text, re.MULTILINE):
            raise ValueError(f"Inline code in {path}")
        src = ROOT / "content/fr" / Path(*path.parts[-3:])
        if refs != MARK.findall(src.read_text()):
            raise ValueError(f"Inconsistent translation: {path}")
    if used != set(FILES):
        raise ValueError(f"Orphaned examples: {set(FILES) - used}")
    for key, path in FILES.items():
        if path.suffix == ".toml":
            tomllib.loads(code(key))
        if path.suffix == ".sh":
            sp.run(["bash", "-n", path], check=True)
        if path.suffix == ".py":
            compile(code(key), str(path), "exec")
    print(Counter(p.suffix for p in FILES.values()), flush=True)


def assemble(key):
    text = code(key)
    prefix = "\n".join(
        code(other).split("fn main(")[0] for other in CONTEXT.get(key, "").split()
    )
    if key == "s4.5-10":
        return code("s4.5-1").split("fn main(")[0].rstrip()[:-1] + text + "\n}", ["--test"]
    if key == "l0.2-4":
        prefix = "mod sensor {\n" + code("l0.2-3") + "\n}"
        text = text.replace("mod sensor;", "")
    if key in {"l2.8-10", "s2.8-10"}:
        prefix = "mod lab_2_8 {\n" + (ROOT / "answers/2.8.rs").read_text() + "\n}"
    if key == "l1.7-10":
        prefix = "mod lab_1_7 {\n" + (ROOT / "answers/1.7.rs").read_text() + "\n}"
    if key == "l1.7-2":
        prefix = (ROOT / "projects/robot/src/main.rs").read_text().split("fn main(")[
            0
        ]
    if key == "l3.8-2":
        prefix = code("s3.8-1").split("fn main(")[0]
    if key == "s7.4-1":
        client = (ROOT / "answers/7.4/examples/monitor.rs").read_text()
        assert text.strip() in client
        bus = (ROOT / "exercises/7.4/src/bus.rs").read_text()
        signal = (ROOT / "answers/7.4/src/signal.rs").read_text()
        return ("mod bus {\n" + bus + "\n} use bus::Bus;\nmod signal {\n"
                + signal + "\n} use signal::{Event, Signal};\n"
                + client.split("use signals::{Bus, Signal};")[1]), ["--test"]
    if key in ["l6.1-2", "l6.1-4"]:
        prefix = (
            "extern crate self as state_core; mod counting {\n" + code("l6.1-3") + "\n}"
        )
        if key == "l6.1-4":
            prefix += "pub use counting::Counter;"
            text = text.replace(
                "use state_core::Counter;", "use state_core::Counter as C;"
            ).replace("Counter::", "C::")
        else:
            text = text.replace("mod counting;", "")
    if key in ["s6.1-1", "s6.2-1"]:
        prefix = (
            "extern crate self as state_core;\nmod error {\n"
            + code("l5.3-1").replace("enum Failure", "pub enum Failure")
            + "\n"
            + code("s5.3-1").replace("fn finite", "pub(crate) fn finite")
            + "\n}\n"
        )
        prefix += (
            "mod registry {use crate::error::{Failure,finite};\n"
            + code("l5.4-1").replace("type Data", "pub type Data")
            + "\n"
            + code("s5.4-1")
            .replace("fn insert", "pub fn insert")
            .replace("fn update", "pub fn update")
            + "\n}\n"
        )
        prefix += code("s6.1-1").replace("mod error;", "").replace("mod registry;", "")
        text = "mod client {\n" + text + "\n}" if key == "s6.2-1" else ""
    if key == "l6.2-3":
        return text + "\nfn main(){ assert_eq!(double(3), 6); }", []
    if key in CHECKS:
        text += "\nfn main(){" + CHECKS[key] + "}"
    src = prefix + "\n" + text
    if "#[test]" in src:
        return src, ["--test"]
    if not re.search(r"^fn main\(", src, re.MULTILINE):
        src = prefix + "\nfn main(){\n" + text + "\n}"
    return src, ["--cfg", 'feature="diagnostics"', "--cfg", 'feature="trace"']


def check(key, folder):
    src, flags = assemble(key)
    path = folder / "example.rs"
    path.write_text(src)
    exe = folder / "program"
    result = sp.run(
        ["rustc", "--edition=2024", "--error-format=json", *flags, path, "-o", exe],
        check=False,
        capture_output=True,
        text=True,
        timeout=45,
    )
    messages = [json.loads(line) for line in result.stderr.splitlines()]
    errors = [m for m in messages if m.get("level") == "error"]
    if key in FAIL:
        codes = {(m.get("code") or {}).get("code") for m in errors} - {None}
        if result.returncode == 1 and codes == {FAIL[key]}:
            return
    elif result.returncode == 0:
        run = sp.run([exe], check=False, capture_output=True, text=True, timeout=10)
        if key == "l1.7-10":
            assert run.stdout.splitlines()[-1] == "4.1158 m, singular=2, clamped=1"
        if key == "l1.3-11":
            assert run.returncode == 101 and "overflow" in run.stderr, run
            assert "Some" not in run.stdout and "(4, true)" in run.stdout
            sp.run(["rustc", "--edition=2024", "-O", path, "-o", exe], check=True)
            assert sp.check_output([exe], text=True).rstrip().endswith("ordinary    4")
            return
        if key == "l0.4-2":
            if run.returncode == 101 and "one_meter ... FAILED" in run.stdout:
                return
        elif not run.returncode:
            return
        raise RuntimeError(run.stdout + run.stderr)
    raise RuntimeError("".join(m["rendered"] for m in errors))


if __name__ == "__main__":
    inventory()
    failed = []
    with tempfile.TemporaryDirectory() as t:
        ids = [
            k
            for k, p in FILES.items()
            if p.suffix == ".rs" and not k[1:].startswith("8.")
        ]
        for key in ids:
            try:
                check(key, Path(t))
            except (RuntimeError, sp.TimeoutExpired) as e:
                print(key, e, flush=True)
                failed.append(key)
    print(f"{len(ids) - len(failed)}/{len(ids)} non-PyO3 examples")
    sys.exit(bool(failed))
