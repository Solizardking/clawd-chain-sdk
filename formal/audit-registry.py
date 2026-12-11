import re,sys,pathlib
root=pathlib.Path(__file__).parent
manifest=(root/"AuditRegistry.lean").read_text()
names=re.findall(r"^#print axioms (PqRegistry\.[\w']+)$",manifest,re.M)
actual=[]
for p in (root/"PqRegistry").glob("*.lean"):
    s=p.read_text()
    actual.extend("PqRegistry."+n for n in re.findall(r"^\s*theorem\s+([A-Za-z_][\w']*)",s,re.M))
    if re.search(r"^\s*(sorry|admit|axiom|unsafe)\b",s,re.M):
        raise SystemExit(f"unapproved declaration or hole: {p}")
assert names and len(names)==len(set(names)) and set(names)==set(actual), "audit manifest incomplete"
log=pathlib.Path(sys.argv[1]).read_text()
allowed={"propext","Classical.choice","Quot.sound"}
for n in names:
    matches=list(re.finditer(r"'"+re.escape(n)+r"' (?:depends on axioms: \[([^\]]*)\]|does not depend on any axioms)",log))
    assert len(matches)==1, f"missing or duplicate audit: {n}"
    axioms={x.strip() for x in (matches[0].group(1) or "").split(",") if x.strip()}
    assert axioms<=allowed, f"{n}: {axioms-allowed}"
print(f"Audited {len(names)} theorem declarations; allowed axioms only.")
