#!/usr/bin/env python3
"""Fixed fixture checks. No transaction decoding, key handling, or network calls."""
import csv, hashlib, json, re, sys, tempfile, unittest, zipfile
from pathlib import Path
ROOT=Path(__file__).resolve().parent.parent
V45_SHA='5bfba7afcc176342a27f46b39b45e01632032c5ff9ec63c2c645e0887ec57509'
FILES=['circuit/Cargo.toml','circuit/Cargo.lock','circuit/rust-toolchain.toml','host/Cargo.toml','host/Cargo.lock']
LABELS=['200-00-buy','300-26-buy','400-31-sell']
PUBLIC=[('old_config',2),('new_config',2),('request',3),('flags',5),('old',11),('new',11),('receipt',11),('anchors',4),('movement_hash',1),('movement_counts',2),('roots',2),('counts',2),('policy',12)]
PRIVATE=set('q_nonzero version_nonzero quote_present reserves actors change_present private_blinding positions paths'.split())
MOD=21888242871839275222246405745257275088548364400416034343698204186575808495617

def need(x,msg):
    if not x: raise ValueError(msg)
def sha(b):return hashlib.sha256(b).hexdigest()
def integer(x):
    need(type(x) is int or (type(x) is str and re.fullmatch(r'0|[1-9][0-9]*',x)), 'noncanonical field')
    n=int(x);need(0<=n<MOD,'field out of range');return n

def vectors():
    selected={};cases={};counts=[0]*6
    with (ROOT/'reference/state-vectors.csv').open() as f:
        reader=csv.reader(f);need(next(reader)==['case','label','expected']+[f'v{i}' for i in range(47)],'vector header')
        for row in reader:
            if row[2]!='OK':continue
            v=list(map(int,row[3:]));need(len(v)==47,'wrong vector width');case=int(row[0]);op=row[1];tier=v[1];ver=v[15]
            need(case in (0,100,200) and tier==200+case,'unexpected fee tier')
            need(op in ('buy','sell','graduate','creator_claim','platform_claim'),'unexpected op')
            old,new=v[12:23],v[23:34]
            if case not in cases:need(ver==0,'noncanonical start');cases[case]=(old,0);counts[5]+=1
            need(cases[case]==(old,ver) and new[3]==ver+1,'noncontiguous vector path');cases[case]=(new,ver+1)
            trade=op in ('buy','sell');moving=op!='graduate';a0=old[5]+old[6]+old[7];a1=new[5]+new[6]+new[7];r=v[34:45]
            if moving:
                counts[1]+=1;counts[2]+=2*trade+int(a0!=0);counts[3]+=trade+int(a1!=0)+1+int(r[4]+r[5]!=0);counts[5]+=trade
                # Independent conservation of the specified aggregate reserve and actor amounts.
                bin=(old[4] if trade else 0)+(v[5] if op=='sell' else 0)
                bout=(new[4] if trade else 0)+(r[1]+r[3] if op=='buy' else 0)+(r[4]+r[5] if op=='sell' else 0)
                qin=a0+(v[5] if op=='buy' else 0)
                qout=a1+(r[1]+r[3] if op!='buy' else 0)+(r[4]+r[5] if op=='buy' else 0)
                need((bin,qin)==(bout,qout),'economic movement does not conserve assets')
            else:counts[4]+=1;need((old[4],a0)==(new[4],a1),'graduation movement differs')
            counts[0]+=1
            label=f'{tier}-{ver:02}-{op}'
            if label in LABELS: selected[label]=v
    need(counts==[108,105,141,234,3,24],'unexpected fixture totals')
    need(set(cases)=={0,100,200} and all(x[1]==36 and x[0][2]==1 and x[0][6]+x[0][7]==0 for x in cases.values()),'terminal accounting differs')
    need(list(selected)==LABELS,'proof vector order differs');return selected

if __name__=="__main__":
    vectors(); print("GHOST C6 C1 FIXTURE ARITHMETIC MATCHED transitions=108")
