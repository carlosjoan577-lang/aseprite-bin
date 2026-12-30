from il2 import *
cl=[t for t in types if t['n']=='a' and 'PrivateImpl' in t['ns'] and t['nm']>1000]
md=capstone.Cs(capstone.CS_ARCH_ARM64,capstone.CS_MODE_ARM)
fd=s['fieldDef']; data0=s['fpData'][0]
OBF={};STR={}
for t in cl:
    # field a_ blob
    fi=t['fs']; blob=None
    for o in range(fd[0],fd[0]+fd[1],12):
        f,ti,di=struct.unpack_from('<iii',b,o)
        if f==fi: blob=b[data0+di:data0+di+463328]
    for k in range(t['ms'],t['ms']+t['nm']):
        m=midx[k]
        if m['pc'] or not m['a'] or ty(m['ret'])[0]!='string': continue
        o=so.off(m['a']); R={}; e0=A[bisect.bisect(A,m['a'])]
        for x in md.disasm(bytes(so.d[o:o+240]),m['a']):
            ops=x.op_str.replace(' ','').split(',')
            if x.address>=e0: break
            if x.mnemonic=='mov' and ops[1][0]=='#': R[ops[0]]=int(ops[1][1:],0)
            elif x.mnemonic=='mov' and ops[1]=='wzr': R[ops[0]]=0
            elif x.mnemonic=='movk': R[ops[0]]=R.get(ops[0],0)&0xffff|int(ops[1][1:],0)<<16
            elif x.mnemonic=='orr' and ops[1]=='wzr': R[ops[0]]=int(ops[2][1:],0)
            elif x.mnemonic=='b' and R.get('w2') is not None: break
        v=(R.get('w0'),R.get('w1'),R.get('w2')); STR[m['a']]=bytes(c^((v[1]+j)&255)^0xAA for j,c in enumerate(blob[v[1]:v[1]+v[2]])).decode('utf8','replace') if None not in v else None
        m['args']=(R.get('w0'),R.get('w1'),R.get('w2')); OBF[m['a']]=m['args']
if __name__=='__main__':
    print(len(STR),sum(v is None for v in STR.values())); print([v for v in STR.values() if v][:40]); print(STR[0x1f7ae34],STR[0x1f7ab64],STR[0x1f09ccc])
