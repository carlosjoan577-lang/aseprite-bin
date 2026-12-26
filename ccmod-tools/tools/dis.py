import sys, re, subprocess, struct, json, os
S=os.environ.get('CCWORK','.')
PE=open(S+'/pdb/Minecraft.Client.pe','rb').read()
BASE=0x82000000
def load_syms():
    syms={}
    for l in open(S+'/extract/X360_Release/Minecraft.Client.map',errors='replace'):
        m=re.match(r'\s*[0-9a-f]{4}:[0-9a-f]{8}\s+(\S+)\s+([0-9a-f]{8})\s',l)
        if m: syms.setdefault(int(m.group(2),16),m.group(1))
    return syms
SYMS=load_syms()
def undname(names):
    out={}
    for n in names:
        r=subprocess.run(['llvm-undname'],input=n,capture_output=True,text=True).stdout.strip().split('\n')
        out[n]=r[-1] if r else n
    return out
def disasm(va,nbytes):
    b=PE[va-BASE:va-BASE+nbytes]
    r=subprocess.run(['llvm-mc','--disassemble','--triple=powerpc','-mcpu=pwr7'],input=' '.join('0x%02x'%x for x in b),capture_output=True,text=True).stdout
    lines=[l.strip() for l in r.split('\n') if l.strip() and not l.strip().startswith('.text')]
    return lines
def show(va,nbytes=None):
    if nbytes is None:
        sz=json.load(open(S+'/pdb/funcsizes.json')).get(hex(va-BASE)) or json.load(open(S+'/pdb/funcsizes.json')).get(hex(va))
        nbytes=sz or 0x100
    lines=disasm(va,nbytes); res=[]; need=set()
    for i,l in enumerate(lines):
        a=va+4*i; t=None
        m=re.match(r'(bl|b|bt|bf|beq|bne|blt|bgt|ble|bge|bdnz)\s+(?:\d+,\s*)?\.([+-]\d+)',l.replace('\t',' '))
        m=re.search(r'\b(bl|b)\s+\.([+-]\d+)\s*$',l.replace('\t',' '))
        if m: t=a+int(m.group(2)); 
        res.append((a,l,t)); 
        if t in SYMS: need.add(SYMS[t])
    names=undname(need)
    for a,l,t in res:
        ann=''
        if t is not None:
            n=SYMS.get(t); ann='   ; -> %08x %s'%(t,(names.get(n,n) if n else '?')[:110])
        print('%08x  %s%s'%(a,l.replace('\t',' '),ann))
if __name__=='__main__':
    va=int(sys.argv[1],16); n=int(sys.argv[2],0) if len(sys.argv)>2 else None
    show(va,n)
