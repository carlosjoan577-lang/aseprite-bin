# every serialized object of the scenes -> all.pkl, custom tags -> tags.json
import json,pickle,collections
from mm import *
from UnityPy.helpers import TypeTreeHelper
g,env,files=load()
scr={}
for n,x in files.items():
    if hasattr(x,'objects'):
        for o in x.objects.values():
            if o.type.name=='MonoScript': s=o.read(); scr[(n,o.path_id)]=(s.m_AssemblyName.replace('.dll',''),(s.m_Namespace+'.' if s.m_Namespace else '')+s.m_ClassName)
def fix(N):
    N=list(N)
    for i in range(len(N)-3):
        if N[i].m_Type=='string' and N[i+1].m_Type=='Array' and N[i+3].m_Type=='string' and N[i+3].m_Level==N[i].m_Level+2: N[i].m_Type='vector'
    return N
cache={}; out={}; stat=collections.Counter(); bad=collections.Counter()
def nodes(k):
    if k not in cache:
        try:
            from UnityPy.helpers.TypeTreeNode import TypeTreeNode as N
            cache[k]=N.from_list([dict(m_Type=x.m_Type,m_Name=x.m_Name,m_Level=x.m_Level,m_MetaFlag=x.m_MetaFlag,m_ByteSize=0,m_Version=0) for x in fix(g.get_nodes(*k))])
        except Exception as e: cache[k]=None
    return cache[k]
for n in ('level0','level1','level2','level3','sharedassets0.assets','sharedassets1.assets','sharedassets2.assets','resources.assets'):
    a=files[n]; ext=[e.name.split('/')[-1] for e in a.externals]
    for o in a.objects.values():
        T=o.type.name
        if T in('Texture2D','AudioClip','Shader','Mesh','Font'): out[(n,o.path_id)]=(T,None); continue
        if T=='MonoBehaviour':
            r=o.reader;r.Position=o.byte_start;r.read_int();r.read_long();r.read_boolean();r.align_stream();fi=r.read_int();pi=r.read_long()
            k=scr.get((n if fi==0 else ext[fi-1],pi))
            if not k: bad['noscript']+=1; continue
            t=nodes(k)
            if not t: bad[k]+=1; continue
            from UnityPy.helpers.TypeTreeNode import TypeTreeNode
            try:
                r.Position=o.byte_start
                d=o.parse_as_dict(node=t) 
                used=r.Position-o.byte_start
                stat['full' if 0<=o.byte_size-used<4 else 'short']+=1
                if not 0<=o.byte_size-used<4: bad[(k,'size',used-o.byte_size)]+=1
                out[(n,o.path_id)]=(k[1],d)
            except Exception as e: bad[(k,str(e)[:60])]+=1
        else:
            try: out[(n,o.path_id)]=(T,o.parse_as_dict())
            except Exception as e: bad[(T,str(e)[:60])]+=1
pickle.dump((out,{n:[e.name.split('/')[-1] for e in files[n].externals] for n in files if hasattr(files[n],'externals')}),open(D+'all.pkl','wb'))
print(len(out),stat,bad.most_common(25))
tm=next(o for x in files.values() if hasattr(x,'objects') for o in x.objects.values() if o.type.name=='TagManager').read_typetree()
json.dump({'tags':tm['tags']},open(D+'tags.json','w'))
