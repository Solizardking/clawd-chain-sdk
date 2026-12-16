#!/usr/bin/env python3
"""Sample Solana mainnet blocks for clawd-pq-bandwidth. READ-ONLY RPC.

Usage: pq_bandwidth_sample.py N SPAN [END_SLOT] [OUT_CSV]
Fetches N blocks spaced evenly over the SPAN slots ending at END_SLOT
(default or "": current finalized tip) with getBlock and writes per-block
transaction, signature and byte counts. Set RPC_URL to use another endpoint;
never commit an URL that contains an API key. Sends no transactions.
"""
import os

import requests, base64, time, csv, sys, json
RPC=os.environ.get("RPC_URL","https://api.mainnet-beta.solana.com")
ALPH="123456789ABCDEFGHJKLMNPQRSTUVWXYZabcdefghijkmnopqrstuvwxyz"
def b58d(s):
    n=0
    for c in s: n=n*58+ALPH.index(c)
    b=n.to_bytes((n.bit_length()+7)//8,'big')
    return b'\x00'*(len(s)-len(s.lstrip('1')))+b
VOTE=b58d("Vote111111111111111111111111111111111111111"); assert len(VOTE)==32
s=requests.Session()
def call(m,p):
    for a in range(8):
        try:
            r=s.post(RPC,json={"jsonrpc":"2.0","id":1,"method":m,"params":p},timeout=90)
        except Exception as e:
            time.sleep(2*(a+1)); continue
        if r.status_code==429 or r.status_code>=500:
            time.sleep(min(30,2**a)); continue
        return r.json()
    return {"error":{"code":-1,"message":"gave up"}}
N=int(sys.argv[1]); SPAN=int(sys.argv[2])
S=int(sys.argv[3]) if len(sys.argv)>3 and sys.argv[3] else call("getSlot",[{"commitment":"finalized"}])["result"]
step=SPAN//N
targets=[S-SPAN+i*step for i in range(N)]
out=open(sys.argv[4] if len(sys.argv)>4 else "blocks.csv","w",newline="")
w=csv.writer(out)
w.writerow(["slot","block_time_unix","tx_count","vote_tx_count","nonvote_tx_count","sigs_all","sigs_vote","sigs_nonvote","tx_bytes_all","tx_bytes_vote","tx_bytes_nonvote","legacy_v0_txs","v1_txs","failed_txs"])
cfg={"encoding":"base64","maxSupportedTransactionVersion":1,"transactionDetails":"full","rewards":False,"commitment":"finalized"}
got=0; skipped=0
for t in targets:
    for slot in range(t,t+4):
        j=call("getBlock",[slot,cfg])
        if "result" in j and j["result"]: break
        code=j.get("error",{}).get("code")
        if code in (-32007,-32009,-32004): skipped+=1; continue
        print("err",slot,str(j)[:200],flush=True); time.sleep(3)
    else:
        continue
    b=j["result"]
    tc=vc=sa=sv=ba=bv=lg=v1=fl=0
    for x in b["transactions"]:
        raw=base64.b64decode(x["transaction"][0])
        if raw[0]&0x80: n=raw[1]; v1+=1
        else: n=raw[0]; lg+=1
        isv = VOTE in raw
        tc+=1; sa+=n; ba+=len(raw)
        if isv: vc+=1; sv+=n; bv+=len(raw)
        if x.get("meta") and x["meta"].get("err") is not None: fl+=1
    w.writerow([slot,b.get("blockTime"),tc,vc,tc-vc,sa,sv,sa-sv,ba,bv,ba-bv,lg,v1,fl]); out.flush()
    got+=1
    if got%20==0: print("got",got,"slot",slot,flush=True)
    time.sleep(0.5)
print("done",got,"skipped",skipped,"tip",S,flush=True)
