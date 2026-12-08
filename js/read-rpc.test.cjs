const test = require('node:test');
const assert = require('node:assert/strict');
const {networks, readRpc} = require('./read-rpc.cjs');
const reply = result => ({ok:true,json:async()=>({jsonrpc:'2.0',id:1,result})});
test('wrong genesis is skipped before reading', async()=>{
 const calls=[];
 const fetchImpl=async(url,opts)=>{
 const {method}=JSON.parse(opts.body); calls.push([url,method]);
 return reply(method==='getGenesisHash' ? (url.includes('wrong')?networks.x1.genesis:networks.clawd.genesis):42);
 };
 assert.equal((await readRpc('clawd',['https://wrong.example','https://right.example'],'getSlot',[],{fetchImpl})).result,42);
 assert.equal(calls.length,3);
 assert.equal(calls[1][1],'getGenesisHash');
});
test('writes rejected without network access',async()=>{
 await assert.rejects(readRpc('clawd',['https://example.com'],'sendTransaction',[],{fetchImpl:()=>assert.fail()}));
});
test('unavailable endpoint fails closed',async()=>{
 await assert.rejects(readRpc('clawd',['https://example.com'],'getSlot',[],{fetchImpl:async()=>{throw Error('secret')}}),/No eligible RPC/);
});
test('X1 remains best effort',async()=>{
 const result=await readRpc('x1',['https://example.com'],'getGenesisHash',[],{fetchImpl:async()=>reply(networks.x1.genesis)});
 assert.equal(result.assurance,'best-effort');
});

test('canonical Solana mainnet genesis accepted',async()=>{
 const full='5eykt4UsFv8P8NJdTREpY1vzqKqZKvdpKuc147dw2N9d';
 assert.equal(networks.solana.genesis,full);
 const result=await readRpc('solana',['https://example.com'],'getSlot',[],{fetchImpl:async(url,opts)=>reply(JSON.parse(opts.body).method==='getGenesisHash'?full:42)});
 assert.equal(result.result,42);
});
test('truncated Solana chain identifier rejected',async()=>{
 const short='5eykt4UsFv8P8NJdTREpY1vzqKqZKvdp';
 await assert.rejects(readRpc('solana',['https://example.com'],'getSlot',[],{fetchImpl:async(url,opts)=>{
 assert.equal(JSON.parse(opts.body).method,'getGenesisHash');return reply(short);
 }}),/No eligible RPC/);
});
