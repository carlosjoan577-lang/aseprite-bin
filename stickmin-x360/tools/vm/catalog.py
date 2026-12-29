# Addressables catalog: guid -> [(asset path, type, bundle)]
import json,base64,struct
from work import W as W
c=json.load(open(W+'apk/assets/aa/catalog.json'))
kd=base64.b64decode(c['m_KeyDataString']); bd=base64.b64decode(c['m_BucketDataString']); ed=base64.b64decode(c['m_EntryDataString'])
def key(o):
    t=kd[o]
    if t in(0,1): n=struct.unpack_from('<i',kd,o+1)[0]; return kd[o+5:o+5+n].decode('ascii' if t==0 else 'utf-16-le')
    if t==4: return struct.unpack_from('<i',kd,o+1)[0]
    return ('t',t)
nb=struct.unpack_from('<i',bd,0)[0]; p=4; B=[]
for _ in range(nb):
    o,n=struct.unpack_from('<ii',bd,p); B.append((key(o),struct.unpack_from('<%di'%n,bd,p+8))); p+=8+4*n
ne=struct.unpack_from('<i',ed,0)[0]; E=[struct.unpack_from('<7i',ed,4+28*i) for i in range(ne)]
ids=c['m_InternalIds']; pre=c.get('m_InternalIdPrefixes') or []
def iid(i):
    s=ids[i]
    if '#' in s:
        a,b=s.split('#',1)
        if a.isdigit(): return pre[int(a)]+b
    return s
rt=[t['m_ClassName'] for t in c['m_resourceTypes']]
def deps(e): return [iid(E[x][0]).rsplit('/',1)[-1] for x in B[e[2]][1]] if e[2]>=0 else []
cat={}
for k,l in B:
    if isinstance(k,str): cat[k]=[(iid(E[x][0]),rt[E[x][6]],deps(E[x])) for x in l]
if __name__=='__main__':
    print(len(cat)); 
    for g in('2ef0a89d62472ff4484f5810362a4581','26c5f8c16d3e13144a974148d16f140f','a680452de073b5a47afb7ca67a010b4d'): print(g,cat.get(g))
