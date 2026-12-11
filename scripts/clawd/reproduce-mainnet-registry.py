"""Read-only comparison to the recorded deployment; never signs or writes on chain."""
import base64,hashlib,json,pathlib,struct,sys,urllib.request
root=pathlib.Path(sys.argv[1])
e=json.loads(pathlib.Path(sys.argv[2]).read_text())
def rpc(method,params):
    req=urllib.request.Request("https://api.mainnet-beta.solana.com",data=json.dumps({"jsonrpc":"2.0","id":1,"method":method,"params":params}).encode(),headers={"Content-Type":"application/json"})
    with urllib.request.urlopen(req,timeout=30) as f: r=json.loads(f.read(2_000_000))
    if "error" in r: raise RuntimeError(str(r["error"]))
    return r["result"]
def b58(s):
    n=0
    for c in s:n=n*58+"123456789ABCDEFGHJKLMNPQRSTUVWXYZabcdefghijkmnopqrstuvwxyz".index(c)
    return b"\0"*(len(s)-len(s.lstrip("1")))+n.to_bytes((n.bit_length()+7)//8,"big")
assert rpc("getGenesisHash",[])=="5eykt4UsFv8P8NJdTREpY1vzqKqZKvdpKuc147dw2N9d"
r=rpc("getMultipleAccounts",[[e["programId"],e["programData"]],{"encoding":"base64","commitment":"finalized"}])
p,d=r["value"]
loader="BPFLoaderUpgradeab1e11111111111111111111111"
assert p["owner"]==d["owner"]==loader and p["executable"] and not d["executable"]
pb=base64.b64decode(p["data"][0],validate=True); db=base64.b64decode(d["data"][0],validate=True)
assert pb[:4]==struct.pack("<I",2) and pb[4:36]==b58(e["programData"])
assert db[:4]==struct.pack("<I",3) and struct.unpack_from("<Q",db,4)[0]==e["deploymentSlot"]
assert db[12]==1 and db[13:45]==b58(e["upgradeAuthority"])
deployed=db[45:]
built=(root/"clawd_pq_key_registry_program.so").read_bytes()
(root/"deployed.so").write_bytes(deployed)
digest=lambda b:hashlib.sha256(b).hexdigest()
assert len(built)==len(deployed)==e["reported"]["sizeBytes"]
assert built==deployed and digest(built)==e["reported"]["dockerSha256"]
out={"classification":"TESTED","scope":"byte reproduction only","rpcContextSlot":r["context"]["slot"],"deploymentSlot":e["deploymentSlot"],"sha256":digest(built),"size":len(built),"exactMatch":True,"executionAuthorized":False,"formalCorrespondenceProved":False}
(root/"runner-result.json").write_text(json.dumps(out,indent=2)+"\n")
print(json.dumps(out))
