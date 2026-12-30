import sys,json,UnityPy
from UnityPy.helpers.TypeTreeGenerator import TypeTreeGenerator
from work import W as D
def load(path=D+'apk/assets/bin/Data/data.unity3d'):
    g=TypeTreeGenerator("2022.3.62f3")
    g.load_il2cpp(open(D+'libil2cpp.so','rb').read(),open(D+'apk/assets/bin/Data/Managed/Metadata/global-metadata.dat','rb').read())
    env=UnityPy.load(path); env.typetree_generator=g
    files={}
    for f in env.files.values(): files.update(getattr(f,'files',{}))
    return g,env,files
