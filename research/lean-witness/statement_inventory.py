"""Generate Lean statement-printing commands; validate outputs, no signing."""
import json
import re
import sys
from pathlib import Path

def names_from(path):
    names = re.findall(r"^#print axioms (PqRegistry\.[A-Za-z_][A-Za-z0-9_']*)$", path.read_text(), re.M)
    if len(names) != 91 or len(set(names)) != 91:
        raise SystemExit("expected 91 unique declarations")
    return names

mode, audit, index, output = sys.argv[1:]
names = names_from(Path(audit))
assert json.loads(Path(index).read_text())["declarations"] == names
if mode == "prepare":
    lines = ["import PqRegistry", "set_option pp.fullNames true", "set_option pp.universes true", "set_option pp.explicit true"]
    for name in names:
        lines += [f'#eval IO.println "WITNESS_STATEMENT {name}"', f"#check @{name}"]
    Path(output).write_text("\n".join(lines) + "\n")
elif mode == "validate":
    raw = Path(output).read_text()
    parts = re.split(r"^WITNESS_STATEMENT (PqRegistry\.[A-Za-z_][A-Za-z0-9_']*)\s*\n", raw, flags=re.M)
    assert not parts[0].strip(), "unexpected output before first statement"
    assert parts[1::2] == names, "missing or reordered declaration"
    assert all(s.strip() and ":" in s for s in parts[2::2]), "missing rendered type"
    print("Validated 91 ordered statement blocks; pretty-printed types, not canonical kernel expression serialization.")
else:
    raise SystemExit("invalid mode")
