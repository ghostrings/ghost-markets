"""Read-only source and evidence integrity helpers, taken from C8."""
import hashlib,json,re
from pathlib import Path
def need(ok,msg):
    if not ok: raise ValueError(msg)
def sha(raw): return hashlib.sha256(raw).hexdigest()
def hex_digest(s): return type(s) is str and re.fullmatch('[0-9a-f]{64}',s) is not None
def safe_name(n): return bool(n) and all(x not in ('','.','..') for x in n.split('/')) and '\\' not in n and '\x00' not in n

def parse(raw):
    out={}
    for line in raw.decode('utf-8').splitlines():
        m=re.fullmatch(r'([0-9a-f]{64})  (.+)',line);need(m is not None,'malformed manifest')
        h,n=m.groups();n=n.removeprefix('./');need(safe_name(n) and n not in out,'unsafe or duplicate manifest path');out[n]=h
    need(bool(out),'empty manifest');return out

def read(root,name):
    need(safe_name(name),'unsafe input path');p=root/name
    for q in (p,*p.parents):
        if q==root: break
        need(not q.is_symlink(),'symlink refused')
    need(p.is_file() and p.resolve().is_relative_to(root),'missing or unsafe source/evidence')
    return p.read_bytes()

def obj(raw):
    def pairs(items):
        d={}
        for k,v in items:
            need(k not in d,'duplicate JSON key');d[k]=v
        return d
    return json.loads(raw,object_pairs_hook=pairs)

def checked(root,manifest,required,all_files=False):
    raw=read(root,manifest);m=parse(raw);need(set(required)<=set(m),'manifest incomplete')
    for n in (m if all_files else required):need(sha(read(root,n))==m[n],'source/evidence digest differs: '+n)
    return m,sha(raw)

def write(root,name,raw):
    p=root/name;p.parent.mkdir(parents=True,exist_ok=True);p.write_bytes(raw)

