#!/usr/bin/env python3
"""Build the SDK's Crust package: compile crust/src/*.crust with the
Crust compiler and run the crust test suite.

The compiler lives in the Crust repository. Its location is taken
from $CRUST_HOME, defaulting to a sibling checkout named
"crust-lang" next to this repository. Nothing is installed and no
network is touched.

    python3 crust/build.py            # compile + test
    python3 crust/build.py --no-test  # compile only
"""
import os
import subprocess
import sys
from pathlib import Path

CRUST_DIR = Path(__file__).resolve().parent
SRC = CRUST_DIR / "src"
BUILD = CRUST_DIR / "build"
TESTS = CRUST_DIR / "tests"


def crust_home() -> Path:
    env = os.environ.get("CRUST_HOME")
    if env:
        return Path(env)
    return CRUST_DIR.parents[1] / "crust-lang"


def main() -> int:
    home = crust_home()
    if not (home / "compiler").is_dir():
        print(f"error: Crust compiler not found at {home} "
              f"(set CRUST_HOME)", file=sys.stderr)
        return 1
    BUILD.mkdir(exist_ok=True)
    sources = sorted(SRC.glob("*.crust"))
    if not sources:
        print("error: no .crust sources", file=sys.stderr)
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
            cwd=CRUST_DIR)
        return r.returncode
    return 0


if __name__ == "__main__":
    sys.exit(main())
