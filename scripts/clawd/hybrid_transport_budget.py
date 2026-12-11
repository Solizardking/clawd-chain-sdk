"""Offline payload budget study only; no signing or network access."""
import json
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]
e = json.loads((ROOT / "docs/evidence/fndsa-canonical-conformance.json").read_text())
payload = sum(e[k] for k in ("canonicalMessageBytes", "publicKeyBytes", "signatureBytes", "contextBytes", "contextLengthFieldBytes"))
assert payload == e["verifierPayloadBytes"] == 1951
assert e["vectors"]["total"] == e["vectors"]["valid"] + e["vectors"]["invalid"] == 23
assert e["productionAuthorized"] is False
assert e["deployed"] is False
assert e["universalImplementationCorrespondenceProved"] is False
assert e["independentReviewComplete"] is False
assert 1232 - payload == -719
assert 4096 - payload == 2145
print(json.dumps({"scope": "payload-only; not serialized transaction size or network acceptance", "payloadBytes": payload, "legacyV0Remainder": 1232-payload, "v1Remainder": 4096-payload, "networkAcceptanceValidated": False}, indent=2))
