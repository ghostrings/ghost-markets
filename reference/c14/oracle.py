#!/usr/bin/env python3
"""Finite, fixed public arithmetic schedule. No RPC, keys, or proof generation."""
from dataclasses import dataclass, replace
from pathlib import Path
import json, csv, sys
from e3_economics import PROFILE, SUPPLY, canonical_base, ceildiv, quote_fee, split_fee
Q=PROFILE.graduation_net_lamports
TIER=200
INITIAL_BUY=16_964_710_308
OPS=('buy','creator_claim','platform_claim','sell','buy','graduate','sell','buy','creator_claim','platform_claim')
PHASES=('Curve','Ready','Pool')
U64_MAX=2**64-1
@dataclass(frozen=True)
class State:
    phase: str='Curve'; version:int=0; base:int=SUPPLY; quote:int=0
    creator:int=0; platform:int=0; carry:int=0; creator_paid:int=0; platform_paid:int=0
    def fields(self):
        return [int(self.phase==p) for p in PHASES]+[self.version,self.base,self.quote,self.creator,self.platform,self.carry,self.creator_paid,self.platform_paid]
    def accounted(self):return self.quote+self.creator+self.platform

def require(ok,msg):
    if not ok: raise ValueError(msg)

def step(s, op, amount):
    r=[0]*11; n=s
    require(type(amount) is int and 0<=amount<=U64_MAX,'bounded input')
    if op=='buy':
        require(s.phase!='Ready','buy phase')
        accepted=min(amount,ceildiv((Q-s.quote)*10000,10000-TIER)) if s.phase=='Curve' else amount
        fee=quote_fee(accepted,TIER); q=s.quote+accepted-fee
        b=canonical_base(q) if s.phase=='Curve' else ceildiv(s.base*s.quote,q)
        require(accepted>fee and b<s.base,'buy dust')
        n=replace(s,base=b,quote=q,phase='Ready' if s.phase=='Curve' and q==Q else s.phase)
        r[1],r[2],r[5],r[6]=s.base-b,accepted,amount-accepted,fee
    elif op=='sell':
        require(s.phase!='Ready' and 0<amount<=SUPPLY-s.base,'sell range')
        if s.phase=='Curve':
            q=max(0,ceildiv(PROFILE.invariant,s.base+amount+PROFILE.virtual_base_units)-PROFILE.virtual_quote_lamports)
            b=canonical_base(q)
        else:
            b=s.base+amount; q=ceildiv(s.base*s.quote,b)
        gross=s.quote-q;fee=quote_fee(gross,TIER)
        require(gross>fee and b>s.base,'sell dust')
        n=replace(s,base=b,quote=q);r[0],r[3],r[4],r[6]=b-s.base,gross-fee,amount-(b-s.base),fee
    elif op=='graduate':
        require(s.phase=='Ready' and amount==0,'graduate phase'); n=replace(s,phase='Pool')
    elif op=='creator_claim':
        require(0<amount<=s.creator,'creator liability'); n=replace(s,creator=s.creator-amount,creator_paid=s.creator_paid+amount);r[3]=r[9]=amount
    elif op=='platform_claim':
        require(0<amount<=s.platform,'platform liability'); n=replace(s,platform=s.platform-amount,platform_paid=s.platform_paid+amount);r[3]=r[10]=amount
    else: raise ValueError('unknown op')
    sp=split_fee(r[6],0,s.carry);r[7]=sp.creator;r[8]=sp.platform
    n=replace(n,creator=n.creator+sp.creator,platform=n.platform+sp.platform,carry=sp.carry_tenths,version=s.version+1)
    require(s.base+r[0]==n.base+r[1] and s.accounted()+r[2]==n.accounted()+r[3],'asset conservation')
    require(divmod(3*(n.creator+n.creator_paid+n.platform+n.platform_paid),10)==(n.creator+n.creator_paid,n.carry),'lifetime split')
    require(0<n.base<=SUPPLY and 0<=n.accounted()<=U64_MAX,'state range')
    if s.phase=='Pool':require(n.base*n.quote>=s.base*s.quote,'pool invariant')
    if op.endswith('claim') or op=='graduate':require((n.base,n.quote)==(s.base,s.quote),'principal changed')
    return n,r

def fixture():
    s=State();base_funded=SUPPLY;quote_funded=0; actor={};rows=[]; report=[]
    for i,op in enumerate(OPS):
        # External deposits only for these two buys. Every sell and the last
        # buy consumes a specific earlier output, never a new token deposit.
        source={3:'0:proceeds',6:'4:proceeds',7:'6:proceeds'}.get(i)
        if i==0: amount=INITIAL_BUY
        elif i==4: amount=ceildiv((Q-s.quote)*10000,10000-TIER)
        elif op=='creator_claim':amount=s.creator
        elif op=='platform_claim':amount=s.platform
        elif op=='graduate':amount=0
        else:
            require(source in actor,'missing earlier note');asset,amount=actor.pop(source);require(asset==('base' if op=='sell' else 'quote'),'wrong note asset')
        if i in (0,4):quote_funded+=amount
        n,r=step(s,op,amount)
        if op=='buy':actor[f'{i}:proceeds']=('base',r[1]);
        elif op=='sell' or op.endswith('claim'):actor[f'{i}:proceeds']=('quote',r[3]);
        if r[4]:actor[f'{i}:change']=('base',r[4])
        if r[5]:actor[f'{i}:change']=('quote',r[5])
        require(n.base+sum(a for k,a in actor.values() if k=='base')==base_funded,'base funding mismatch')
        require(n.accounted()+sum(a for k,a in actor.values() if k=='quote')==quote_funded,'quote funding mismatch')
        flags=[int(op==x) for x in ('buy','sell','graduate','creator_claim','platform_claim')]
        v=[1,TIER,1,TIER,s.version,amount,0]+flags+s.fields()+n.fields()+r+[int(n.quote>0),int(s.version>0)]
        require(len(v)==47,'vector width');rows.append([i,op,'OK']+v)
        report.append({'version':i+1,'operation':op,'input':amount,'source':source or ('new_test_quote_funding' if i in (0,4) else 'reserve_or_accounting'),'phase':n.phase,'base':n.base,'quote':n.quote,'creator_due':n.creator,'platform_due':n.platform,'creator_paid':n.creator_paid,'platform_paid':n.platform_paid,'funded_quote':quote_funded})
        s=n
    require(s.phase=='Pool' and s.creator==s.platform==0,'terminal state')
    require(rows[5][15:26][5]==Q,'graduation reserve')
    require(quote_funded<200_000_000_000,'finite budget')
    return rows,{'transitions':len(rows),'movements':len(rows)-1,'base_funding_raw':base_funded,'quote_funding_lamports':quote_funded,'new_fundings':3,'reused_actor_outputs':3,'final_state':report[-1],'steps':report,'scope':'FINITE_SYNTHETIC_ACCOUNTING_ONLY','release':'BLOCKED'}

if __name__=='__main__':
    rows,report=fixture()
    if len(sys.argv)==2 and sys.argv[1]=='report':print(json.dumps(report,indent=2,sort_keys=True))
    else:
        w=csv.writer(sys.stdout,lineterminator='\n');w.writerow(['case','label','expected']+[f'v{i}' for i in range(47)]);w.writerows(rows)
