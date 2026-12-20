#!/usr/bin/env python3
"""Build the SDK's Dionysus package: compile dio/src/*.dio with the
Dionysus compiler and run the dio test suite.

The compiler lives in the Dionysus repository. Its location is taken
from $DIONYSUS_HOME, defaulting to a sibling checkout named
"dionysus-lang" next to this repository. Nothing is installed and no
network is touched.

    python3 dio/build.py            # compile + test
    python3 dio/build.py --no-test  # compile only
"""
import os
import subprocess
import sys
from pathlib import Path

DIO_DIR = Path(__file__).resolve().parent
SRC = DIO_DIR / "src"
BUILD = DIO_DIR / "build"
TESTS = DIO_DIR / "tests"


def dionysus_home() -> Path:
    env = os.environ.get("DIONYSUS_HOME")
    if env:
        return Path(env)
    return DIO_DIR.parents[1] / "dionysus-lang"


def main() -> int:
    home = dionysus_home()
    if not (home / "compiler").is_dir():
        print(f"error: Dionysus compiler not found at {home} "
              f"(set DIONYSUS_HOME)", file=sys.stderr)
        return 1
    BUILD.mkdir(exist_ok=True)
    sources = sorted(SRC.glob("*.dio"))
    if not sources:
        print("error: no .dio sources", file=sys.stderr)
        return 1
    for src in sources:
        for target, suffix in [("python", ".py"), ("ir-json", ".ir.json")]:
            out = BUILD / (src.stem + suffix)
            r = subprocess.run(
                [sys.executable, "-m", "compiler", "compile", str(src),
                 "--target", target, "--out", str(out)],
                cwd=home, capture_output=True, text=True)
            if r.returncode != 0:
                print(r.stdout, end="")
                print(r.stderr, end="", file=sys.stderr)
                return r.returncode
            print(f"compiled {src.name} -> build/{out.name} ({target})")
    if "--no-test" not in sys.argv:
        r = subprocess.run(
            [sys.executable, "-m", "unittest", "discover", "-s", str(TESTS), "-v"],
            cwd=DIO_DIR)
        return r.returncode
    return 0


if __name__ == "__main__":
    sys.exit(main())
