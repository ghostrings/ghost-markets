"""Canonical fixed C7 test account encoding. No wallet, prover, or runtime access."""
MOD=21888242871839275222246405745257275088548364400416034343698204186575808495617
PUBLIC=[('old_config',2),('new_config',2),('flags',5),('anchors',4),('movement_hash',1),('movement_counts',2),('roots',2),('counts',2),('policy',12),('market_domain',1),('state_versions',2),('state_commitments',2),('transition_commitment',1)]
LEGACY=[('old_config',2),('new_config',2),('request',3),('flags',5),('old',11),('new',11),('receipt',11),('anchors',4),('movement_hash',1),('movement_counts',2),('roots',2),('counts',2),('policy',12)]
MAGIC=b'GC7TEST1'
STATE_BYTES=584
STATEMENT_BYTES=1216
PROOF_RECORD_BYTES=1472

def need(ok,message):
    if not ok:raise ValueError(message)
def fields(statement,width=38):
    need(isinstance(statement,(bytes,bytearray)) and len(statement)==width*32,'incorrect statement width')
    v=[int.from_bytes(statement[i:i+32],'little') for i in range(0,len(statement),32)]
    need(all(0<=x<MOD for x in v),'noncanonical field');return v

def encode(v):
    need(all(type(x) is int and 0<=x<MOD for x in v),'invalid field');return b''.join(x.to_bytes(32,'little') for x in v)

def flatten(o,layout):
    v=[]
    for n,w in layout:
        x=[o[n]] if w==1 else o[n]
        need(type(x) is list and len(x)==w,'wrong input shape: '+n)
        for a in x:
            need(type(a) is int or (type(a) is str and a.isascii() and a.isdecimal() and (a=='0' or not a.startswith('0'))),'invalid integer')
            v.append(int(a))
    return encode(v)

def state_bytes(statement,new):
    """Two config fields, market, version, commitment, two anchors, root/count,
    then nine persistent role fields. No raw economics or trader identity in state."""
    v=fields(statement);need(v[0:2]==v[2:4] and v[1]==200 and v[32]==6200,'unexpected fixed configuration')
    need(v[33:35]==[0,1] and 0<v[35]!=v[36] and v[36]>0 and v[37]>0,'invalid fixed state commitments')
    inds=([2,3,32,34,36,11,12,17,19] if new else [0,1,32,33,35,9,10,16,18])+[20,21,22,26,27,28,29,30,31]
    b=MAGIC+encode([v[i] for i in inds]);need(len(b)==STATE_BYTES,'wrong state width');return b
