# AArch64 -> C++ for the closure of functions found by closure(); one C++ function per original function
import struct,bisect,re,capstone
from capstone.arm64 import *
from gen import so
md=capstone.Cs(capstone.CS_ARCH_ARM64,capstone.CS_MODE_ARM); md.detail=True
NOOP={0x1771f70,0x1771f1c}          # metadata is resolved ahead of time; the collector does not exist
THROW={0x17721c0:'null reference',0x17721c8:'index out of range',0x17721e4:'throw'}
def veneer(to,a,end):
    """out-of-line single instruction followed by a jump back into the function: (instruction, return address)"""
    if not 0x3df5000<=to<0x3df7000: return None
    v=list(md.disasm(bytes(so.d[so.off(to):so.off(to)+8]),to))
    return (v[0],v[1].operands[0].imm) if len(v)==2 and v[1].mnemonic=='b' and a<=v[1].operands[0].imm<end else None
CC={'eq':'f.z','ne':'!f.z','hs':'f.c','lo':'!f.c','mi':'f.n','pl':'!f.n','vs':'f.v','vc':'!f.v','hi':'(f.c&&!f.z)','ls':'(!f.c||f.z)','ge':'f.n==f.v','lt':'f.n!=f.v','gt':'(!f.z&&f.n==f.v)','le':'(f.z||f.n!=f.v)'}
CN={ARM64_CC_EQ:'eq',ARM64_CC_NE:'ne',ARM64_CC_HS:'hs',ARM64_CC_LO:'lo',ARM64_CC_MI:'mi',ARM64_CC_PL:'pl',ARM64_CC_VS:'vs',ARM64_CC_VC:'vc',ARM64_CC_HI:'hi',ARM64_CC_LS:'ls',ARM64_CC_GE:'ge',ARM64_CC_LT:'lt',ARM64_CC_GT:'gt',ARM64_CC_LE:'le'}
INV={'eq':'ne','ne':'eq','hs':'lo','lo':'hs','mi':'pl','pl':'mi','vs':'vc','vc':'vs','hi':'ls','ls':'hi','ge':'lt','lt':'ge','gt':'le','le':'gt'}
class Tr:
    def __init__(t,funcs,imp): t.funcs=funcs; t.imp=imp; t.pages=set(); t.bad=[]
    def fn(t,a,n):
        I=list(md.disasm(bytes(so.d[so.off(a):so.off(a)+n]),a)); lab=set(); out=[]; end=a+n; tables={}
        R_=lambda r:I[0].reg_name(r)[1:]
        for k,x in enumerate(I):
            m=x.mnemonic
            if m=='b' or m.startswith('b.') or m in('cbz','cbnz','tbz','tbnz'):
                to=x.operands[-1].imm
                if a<=to<end: lab.add(to)
                v=veneer(to,a,end)
                if v: lab.add(v[1])
            if m=='adrp': t.pages.add(x.operands[1].imm)
            if m=='br':
                base=next((y.operands[1].imm for y in I[max(0,k-9):k] if y.mnemonic=='adr'),None)
                if base is not None:
                    q=I[max(0,k-14):k]; ld=next(y for y in q[::-1] if y.mnemonic in('ldrb','ldrh')); r=y_=ld.operands[1].mem.base
                    q=I[:k]   # the table's address may be formed before a loop
                    hi=next(y for y in q[::-1] if y.mnemonic=='add' and y.operands[0].reg==r and y.operands[2].type==ARM64_OP_IMM); pg=next(y for y in q[::-1] if y.mnemonic=='adrp' and y.operands[0].reg==hi.operands[1].reg and y.address<hi.address)
                    ix=R_(ld.operands[1].mem.index); c_=next((y for y in I[max(0,k-60):k][::-1] if y.mnemonic=='cmp' and y.operands[1].type==ARM64_OP_IMM and R_(y.operands[0].reg)==ix),None); at_=pg.operands[1].imm+hi.operands[2].imm; w_=1 if ld.mnemonic=='ldrb' else 2
                    if c_: tables[x.address]=sorted({base+4*struct.unpack_from('<B' if w_==1 else '<H',so.d,so.off(at_+w_*z))[0] for z in range(c_.operands[1].imm+1)})
                    else: tables[x.address]=[y.address for y in I if base<=y.address<base+(1024 if w_==1 else 1<<18)]   # bound not found: every instruction is a candidate
                    lab|=set(tables[x.address]); assert all(a<=z<end for z in tables[x.address]),hex(x.address)
        for x in I:
            if x.address in lab: out.append('L%x:'%x.address)
            try: s=t.ins(x,a,end,tables)
            except NotImplementedError as e: t.bad.append((x.address,x.mnemonic,x.op_str)); s='unreachable(0x%xu);'%x.address
            if s: out.append('  '+s)
        return '\n'.join(out)
    def call(t,to):
        if to in NOOP: return ''
        if to in THROW: return 'unreachable(0x%xu);'%to
        if to in t.funcs: return 'f_%x(c);'%to
        return 'import(c,%d);'%t.imp(to)
    def ins(t,x,a,end,tables):
        m=x.mnemonic; o=x.operands; R=x.reg_name
        def num(r):
            n=R(r)
            if n in('sp','wsp'): return 'c.sp'
            if n in('xzr','wzr'): return None
            return 'c.x[%d]'%(29 if n=='x29' or n=='fp' else 30 if n in('x30','lr') else int(n[1:]))
        def is64(r): n=R(r); return n[0]=='x' or n in('sp','fp','lr')
        def g(r):       # integer register value
            v=num(r)
            if v is None: return '0ull' if is64(r) else '0u'
            return v if is64(r) else 'uint32_t(%s)'%v
        def s(r,e):
            v=num(r)
            if v is None: return '(void)(%s);'%e
            return '%s=%s;'%(v,e) if is64(r) else '%s=uint32_t(%s);'%(v,e)
        def src(q,w64):   # second source operand with shift/extend
            if q.type==ARM64_OP_IMM:
                v=q.imm
                if q.shift.value: v<<=q.shift.value
                return ('0x%xull'%(v&(2**64-1))) if w64 else '0x%xu'%(v&0xffffffff)
            e=g(q.reg)
            if q.ext: 
                e={ARM64_EXT_SXTW:'uint64_t(int64_t(int32_t(%s)))',ARM64_EXT_UXTW:'uint64_t(uint32_t(%s))',ARM64_EXT_SXTX:'%s',ARM64_EXT_UXTX:'%s',ARM64_EXT_UXTB:'uint64_t(uint8_t(%s))',ARM64_EXT_UXTH:'uint64_t(uint16_t(%s))',ARM64_EXT_SXTH:'uint64_t(int64_t(int16_t(%s)))',ARM64_EXT_SXTB:'uint64_t(int64_t(int8_t(%s)))'}[q.ext]%(num(q.reg) or '0')
                if not w64: e='uint32_t(%s)'%e
            if q.shift.value:
                k=q.shift.type; n=q.shift.value
                if k==ARM64_SFT_LSL: e='(%s<<%d)'%(e,n)
                elif k==ARM64_SFT_LSR: e='(%s>>%d)'%(e,n)
                elif k==ARM64_SFT_ASR: e='uint%d_t(int%d_t(%s)>>%d)'%((64,64,e,n) if w64 else (32,32,e,n))
                else: raise NotImplementedError
            return e
        def mem(q):
            b=num(q.mem.base) or '0ull'
            if q.mem.index:
                e=num(q.mem.index) or '0'
                if q.ext==ARM64_EXT_SXTW: e='uint64_t(int64_t(int32_t(%s)))'%e
                elif q.ext==ARM64_EXT_UXTW: e='uint64_t(uint32_t(%s))'%e
                if q.shift.value: e='(%s<<%d)'%(e,q.shift.value)
                return '%s+%s'%(b,e)
            d=q.mem.disp
            return b if not d else '%s+%dll'%(b,d)
        def wb(q):      # pre/post index
            b=num(q.mem.base); post=x.post_index if hasattr(x,'post_index') else None
            return b
        V=lambda r:int(R(r)[1:])
        cls=lambda r:R(r)[0]
        F=lambda r:('gs(c,%d)' if cls(r)=='s' else 'gd(c,%d)')%V(r)
        def SF(r,e): return ('ss(c,%d,%s);' if cls(r)=='s' else 'sd(c,%d,%s);')%(V(r),e)
        def goto(to):
            if a<=to<end: return 'goto L%x;'%to
            v=veneer(to,a,end)
            if v: return '{%s goto L%x;}'%(t.ins(v[0],a,end,tables),v[1])
            return '{%s return;}'%t.call(to)
        def load(r,e):
            k=cls(r); n=R(r)
            if k in 'sdq' and n!='sp':
                i=V(r)
                if k=='s': return 'c.v[%d]={{r32(%s),0}};'%(i,e)
                if k=='d': return 'c.v[%d]={{r64(%s),0}};'%(i,e)
                return '{uint64_t p=%s; c.v[%d]={{r64(p),r64(p+8)}};}'%(e,i)
            return s(r,'r64(%s)'%e if is64(r) else 'r32(%s)'%e)
        def store(r,e):
            k=cls(r); n=R(r)
            if k in 'sdq' and n!='sp':
                i=V(r)
                if k=='s': return 'w32(%s,uint32_t(c.v[%d].d[0]));'%(e,i)
                if k=='d': return 'w64(%s,c.v[%d].d[0]);'%(e,i)
                return '{uint64_t p=%s; w64(p,c.v[%d].d[0]); w64(p+8,c.v[%d].d[1]);}'%(e,i,i)
            return ('w64(%s,%s);' if is64(r) else 'w32(%s,%s);')%(e,g(r))
        def indexed(q,body,extra):
            """body(addr) with the pre/post increment applied"""
            b=num(q.mem.base); pre=x.writeback and not extra
            if not x.writeback: return body(mem(q))
            if extra: return '{uint64_t ea=%s; %s=ea+%dll; %s}'%(b,b,extra[0].imm,body('ea'))
            return '{uint64_t ea=%s; %s %s=ea;}'%(mem(q),body('ea'),b) if m.startswith('st') else '{uint64_t ea=%s; %s=ea; %s}'%(mem(q),b,body('ea'))
        if re.search(r'\bv\d+\.',x.op_str) or m=='movi': v=t.vector(x,mem,num); return v.replace('set(c,','setl(c,' if 'r.l[' in v else 'setw(c,')
        if m in('ldr','ldur') or m in('str','stur'):
            f_=load if m[0]=='l' else store
            if o[1].type==ARM64_OP_IMM: return f_(o[0].reg,'0x%xull'%o[1].imm)
            return indexed(o[1],lambda e:f_(o[0].reg,e),o[2:])
        if m in('ldrb','ldrh','ldrsw','ldursw','ldrsb','ldrsh','ldurb'):
            e_={'ldrb':'r8(%s)','ldurb':'r8(%s)','ldrh':'r16(%s)','ldrsw':'uint64_t(int64_t(int32_t(r32(%s))))','ldursw':'uint64_t(int64_t(int32_t(r32(%s))))','ldrsb':'int8_t(r8(%s))','ldrsh':'int16_t(r16(%s))'}[m]
            return indexed(o[1],lambda e:s(o[0].reg,e_%e),o[2:])
        if m in('strb','strh','sturb','sturh'):
            return indexed(o[1],lambda e:('w8(%s,uint8_t(%s));' if m[-1]=='b' else 'w16(%s,uint16_t(%s));')%(e,g(o[0].reg)),o[2:])
        if m in('ldp','stp'):
            z={'x':8,'w':4,'s':4,'d':8,'q':16}.get(cls(o[0].reg),8) if R(o[0].reg) not in('fp','lr') else 8
            q=o[2]; f_=load if m=='ldp' else store
            def pair(e):
                if m=='stp': return '{uint64_t e0=%s; %s %s}'%(e,f_(o[0].reg,'e0'),f_(o[1].reg,'e0+%d'%z))
                return '{uint64_t e0=%s; %s %s}'%(e,f_(o[0].reg,'e0'),f_(o[1].reg,'e0+%d'%z))
            return indexed(q,pair,o[3:])
        if m=='bl': 
            r='c.x[30]=0x%xu; '%(x.address+4); return r+t.call(o[0].imm)
        if m=='blr': return '{uint64_t to=%s; c.x[30]=0x%xu; icall(c,to);}'%(g(o[0].reg),x.address+4)
        if m=='br':
            if x.address in tables: return 'switch(%s){%s default: unreachable(0x%xu);}'%(g(o[0].reg),' '.join('case 0x%xu: goto L%x;'%(y,y) for y in tables[x.address]),x.address)
            return '{icall(c,%s); return;}'%g(o[0].reg)
        if m=='ret': return 'return;'
        if m=='b': return goto(o[0].imm)
        if m.startswith('b.'): return 'if(%s) %s'%(CC[m[2:].replace('cs','hs').replace('cc','lo')],goto(o[0].imm))
        if m in('cbz','cbnz'): return 'if(%s%s0) %s'%(g(o[0].reg),'==' if m=='cbz' else '!=',goto(o[1].imm))
        if m in('tbz','tbnz'): return 'if(%s(%s>>%d&1)) %s'%('!' if m=='tbz' else '',g(o[0].reg),o[1].imm,goto(o[2].imm))
        if m in('adr','adrp'): return s(o[0].reg,'0x%xull'%o[1].imm)
        if m=='mov':
            return s(o[0].reg,src(o[1],is64(o[0].reg)))
        if m=='movk': 
            sh=o[1].shift.value; return s(o[0].reg,'(%s&~0x%xull)|0x%xull'%(num(o[0].reg),0xffff<<sh,o[1].imm<<sh))
        if m in('add','sub','and','orr','eor','bic','adds','subs','mul'):
            w=is64(o[0].reg); A,B=g(o[1].reg),src(o[2],w)
            if m in('adds','subs'): return s(o[0].reg,'%s%d(f,%s,%s)'%(m,64 if w else 32,A,B))
            return s(o[0].reg,'%s%s%s'%(A,{'add':'+','sub':'-','and':'&','orr':'|','eor':'^','bic':'&~','mul':'*'}[m],B))
        if m in('lsl','lsr','asr'):
            w=is64(o[0].reg); A=g(o[1].reg); n='%d'%o[2].imm if o[2].type==ARM64_OP_IMM else '(%s&%d)'%(g(o[2].reg),63 if w else 31)
            if m=='asr': return s(o[0].reg,'uint%d_t(int%d_t(%s)>>%s)'%((64,64,A,n) if w else (32,32,A,n)))
            return s(o[0].reg,'%s%s%s'%(A,'<<' if m=='lsl' else '>>',n))
        if m in('cmp','cmn','tst'):
            w=is64(o[0].reg); A,B=g(o[0].reg),src(o[1],w); z=64 if w else 32
            if m=='tst': return 'tst%d(f,%s&%s);'%(z,A,B)
            return '%s%d(f,%s,%s);'%('subs' if m=='cmp' else 'adds',z,A,B)
        if m=='ccmp': return 'if(%s) subs%d(f,%s,%s); else f={%d,%d,%d,%d};'%(CC[CN[x.cc]],64 if is64(o[0].reg) else 32,g(o[0].reg),src(o[1],is64(o[0].reg)),*[o[2].imm>>k&1 for k in(3,2,1,0)])
        if m in('csel','csinc','csinv','csneg'):
            w=is64(o[0].reg); B=g(o[2].reg); B={'csel':B,'csinc':B+'+1','csinv':'~'+B,'csneg':'0-'+B}[m]
            return s(o[0].reg,'%s?%s:%s'%(CC[CN[x.cc]],g(o[1].reg),B))
        if m in('cset','csetm'): return s(o[0].reg,'%s?%s:0'%(CC[CN[x.cc]],'1' if m=='cset' else '~0ull'))
        if m in('cinc','cneg','cinv'):
            A=g(o[1].reg); return s(o[0].reg,'%s?%s:%s'%(CC[CN[x.cc]],{'cinc':A+'+1','cneg':'0-'+A,'cinv':'~'+A}[m],A))
        if m=='sxth': return s(o[0].reg,'uint64_t(int64_t(int16_t(%s)))'%g(o[1].reg)) if is64(o[0].reg) else s(o[0].reg,'uint32_t(int32_t(int16_t(%s)))'%g(o[1].reg))
        if m=='sxtb': return s(o[0].reg,'uint64_t(int64_t(int8_t(%s)))'%g(o[1].reg)) if is64(o[0].reg) else s(o[0].reg,'uint32_t(int32_t(int8_t(%s)))'%g(o[1].reg))
        if m=='sxtw': return s(o[0].reg,'uint64_t(int64_t(int32_t(%s)))'%g(o[1].reg))
        if m in('mvn','neg'): return s(o[0].reg,('~%s' if m=='mvn' else '0-%s')%src(o[1],is64(o[0].reg)))
        if m=='smull': return s(o[0].reg,'uint64_t(int64_t(int32_t(%s))*int32_t(%s))'%(g(o[1].reg),g(o[2].reg)))
        if m=='umull': return s(o[0].reg,'uint64_t(uint32_t(%s))*uint32_t(%s)'%(g(o[1].reg),g(o[2].reg)))
        if m=='umulh': return s(o[0].reg,'umulh(%s,%s)'%(g(o[1].reg),g(o[2].reg)))
        if m=='madd': return s(o[0].reg,'%s*%s+%s'%(g(o[1].reg),g(o[2].reg),g(o[3].reg)))
        if m=='msub': return s(o[0].reg,'%s-%s*%s'%(g(o[3].reg),g(o[1].reg),g(o[2].reg)))
        if m=='sdiv' and not is64(o[0].reg): return '{int32_t p=int32_t(%s),q=int32_t(%s); %s}'%(g(o[1].reg),g(o[2].reg),s(o[0].reg,'q==0?0:q==-1?0u-uint32_t(p):uint32_t(p/q)'))
        if m=='ror' and o[2].type==ARM64_OP_IMM:
            w=64 if is64(o[0].reg) else 32; A=g(o[1].reg); return s(o[0].reg,'(%s>>%d)|(%s<<%d)'%(A,o[2].imm,A,w-o[2].imm))
        if m=='fcvtms': return s(o[0].reg,('uint64_t(f2i64(%s))' if is64(o[0].reg) else 'uint32_t(f2i(%s))')%('std::floor(%s)'%F(o[1].reg)))
        if m=='bfi':
            k=((1<<o[3].imm)-1); return s(o[0].reg,'(%s&~0x%xu)|((%s&0x%xu)<<%d)'%(g(o[0].reg),k<<o[2].imm,g(o[1].reg),k,o[2].imm))
        if m=='fmov':
            d,q=o
            if q.type==ARM64_OP_FP: return SF(d.reg,('%rf' if cls(d.reg)=='s' else '%r')%q.fp)
            if cls(d.reg) in 'sd':
                if cls(q.reg) in 'sd': return 'c.v[%d]={{%s,0}};'%(V(d.reg),('uint32_t(c.v[%d].d[0])' if cls(d.reg)=='s' else 'c.v[%d].d[0]')%V(q.reg))
                return 'c.v[%d]={{%s,0}};'%(V(d.reg),g(q.reg))
            return s(d.reg,('uint32_t(c.v[%d].d[0])' if cls(q.reg)=='s' else 'c.v[%d].d[0]')%V(q.reg))
        if m in('fadd','fsub','fmul','fdiv'): return SF(o[0].reg,'%s%s%s'%(F(o[1].reg),{'fadd':'+','fsub':'-','fmul':'*','fdiv':'/'}[m],F(o[2].reg)))
        if m=='fcmp' or m=='fcmpe': return 'fcmp(f,%s,%s);'%(F(o[0].reg),F(o[1].reg) if o[1].type==ARM64_OP_REG else '0.0')
        if m=='fneg': return SF(o[0].reg,'-'+F(o[1].reg))
        if m=='fabs': return SF(o[0].reg,('std::fabs(%s)' )%F(o[1].reg))
        if m=='fsqrt': return SF(o[0].reg,'std::sqrt(%s)'%F(o[1].reg))
        if m in('fmin','fminnm','fmax','fmaxnm'): return '{auto p=%s,q=%s; %s}'%(F(o[1].reg),F(o[2].reg),SF(o[0].reg,('p<q||q!=q?p:q' if 'min' in m else 'p>q||q!=q?p:q')))
        if m=='fcsel': return 'c.v[%d]=%s?c.v[%d]:c.v[%d];'%(V(o[0].reg),CC[CN[x.cc]],V(o[1].reg),V(o[2].reg))
        if m=='fcvt': return SF(o[0].reg,'%s(%s)'%('float' if cls(o[0].reg)=='s' else 'double',F(o[1].reg)))
        if m=='scvtf':
            if cls(o[1].reg)=='s': return SF(o[0].reg,'float(int32_t(uint32_t(c.v[%d].d[0])))'%V(o[1].reg))
            e_='int32_t(%s)'%g(o[1].reg) if not is64(o[1].reg) else 'i2d64(int64_t(%s))'%g(o[1].reg)
            return SF(o[0].reg,('float(%s)' if cls(o[0].reg)=='s' else 'double(%s)')%e_)
        if m=='ucvtf': return SF(o[0].reg,('float(%s)' if cls(o[0].reg)=='s' else '%s')%(('u2d64(%s)' if is64(o[1].reg) else 'u2d32(%s)')%g(o[1].reg)))
        if m=='fcvtzs': return s(o[0].reg,('uint64_t(f2i64(%s))' if is64(o[0].reg) else 'uint32_t(f2i(%s))')%F(o[1].reg))
        if m=='fcvtzu': return s(o[0].reg,'f2u64(%s)'%F(o[1].reg))
        if m=='fnmul': return SF(o[0].reg,'-(%s*%s)'%(F(o[1].reg),F(o[2].reg)))
        if m in('frintp','frintm','frintz'): return SF(o[0].reg,'%s(%s)'%({'frintp':'std::ceil','frintm':'std::floor','frintz':'std::trunc'}[m],F(o[1].reg)))
        if m=='fabd': return SF(o[0].reg,'std::fabs(%s-%s)'%(F(o[1].reg),F(o[2].reg)))
        if m=='nop': return ''
        raise NotImplementedError
    def vector(t,x,mem,num):
        """Advanced SIMD: lanes are read out, computed one by one and written back with the rest cleared"""
        m=x.mnemonic; q=x.op_str; A=re.findall(r'([vsdqwx])(\d+)(?:\.(\d+[bhsd]))?(?:\.([sd])\[(\d)\])?',re.sub(r'\[[^\]]{2,}\]','',q)); k,d,ar,_,_=A[0]; d=int(d)
        n,w=(int(ar[:-1]),ar[-1]) if ar else (0,'')
        def imm():
            v=re.search(r'#(-?[\w.]+)(?:, lsl #(\d+))?$',q); return v
        def each(e,bits=None): return '{Lanes a=lanes(c,%d),b=lanes(c,%d),r{}; (void)a;(void)b; for(int i=0;i<%d;i++) r.%s[i]=%s; set(c,%d,r);}'%(int(A[1][1]) if len(A)>1 and A[1][0]=='v' else 0,int(A[2][1]) if len(A)>2 and A[2][0]=='v' else 0,n,{'s':'w','d':'l'}[w],e,d)
        if m=='mov' and ar in('16b','8b'): return 'c.v[%d]=c.v[%d];'%(d,int(A[1][1])) if ar=='16b' else 'c.v[%d]={{c.v[%d].d[0],0}};'%(d,int(A[1][1]))
        if m in('mov','ins') and A[0][3]=='s':
            f_='uint32_t(%s)'%(num_('%s%s'%A[1][:2])) if A[1][0] in 'wx' else 'lanes(c,%d).w[%s]'%(int(A[1][1]),A[1][4]); return '{uint32_t p=%s; Lanes r=lanes(c,%d); r.w[%s]=p; set(c,%d,r);}'%(f_,d,A[0][4],d)
        if m=='mov' and k in 'sd' and A[1][3]: return 'c.v[%d]={{lanes(c,%d).%s[%s],0}};'%(d,int(A[1][1]),'w' if A[1][3]=='s' else 'l',A[1][4])
        if m in('mov','umov') and k in 'wx': return 'c.x[%d]=lanes(c,%d).%s[%s];'%(d,int(A[1][1]),'w' if A[1][3]=='s' else 'l',A[1][4])
        if m in('movi','mvni') and (w in('s','d') or k=='d'):
            v=imm(); u=int(v[1],0)<<int(v[2] or 0)
            if w=='s': u=(~u if m=='mvni' else u)&0xffffffff; u|=u<<32
            return 'c.v[%d]={{0x%xull,%s}};'%(d,u,'0x%xull'%u if ar in('4s','2d') else '0')
        if m=='fmov' and w=='s': u=struct.unpack('<I',struct.pack('<f',float(imm()[1])))[0]; u|=u<<32; return 'c.v[%d]={{0x%xull,%s}};'%(d,u,'0x%xull'%u if n==4 else '0')
        if m=='dup' and w in 'sd':
            if A[1][0] in 'wx': r=A[1][0]+A[1][1]; e=('uint32_t(c.x[%s])' if w=='s' else 'c.x[%s]')%A[1][1]
            else: e='lanes(c,%d).%s[%s]'%(int(A[1][1]),'w' if w=='s' else 'l',A[1][4])
            return '{%s p=%s; Lanes r{}; for(int i=0;i<%d;i++) r.%s[i]=p; set(c,%d,r);}'%('uint32_t' if w=='s' else 'uint64_t',e,n,'w' if w=='s' else 'l',d)
        if m=='ld1r' and w in 'sd' and not x.writeback: return '{%s p=%s(%s); Lanes r{}; for(int i=0;i<%d;i++) r.%s[i]=p; set(c,%d,r);}'%('uint32_t' if w=='s' else 'uint64_t','r32' if w=='s' else 'r64',mem(x.operands[1]),n,'w' if w=='s' else 'l',d)
        if m=='faddp' and k=='s': return '{Lanes a=lanes(c,%d); ss(c,%d,asf(a.w[0])+asf(a.w[1]));}'%(int(A[1][1]),d)
        if m=='fmul' and k=='s': return 'ss(c,%d,gs(c,%d)*asf(lanes(c,%d).w[%s]));'%(d,int(A[1][1]),int(A[2][1]),A[2][4])
        if m in('fadd','fsub','fmul','fdiv','fmin','fmax','fcmgt','fcmge') and w=='s':
            B='b.w[%s]'%(A[2][4] if A[2][3] else 'i'); op={'fadd':'%s+%s','fsub':'%s-%s','fmul':'%s*%s','fdiv':'%s/%s','fmin':'vmin(%s,%s)','fmax':'vmax(%s,%s)','fcmgt':'%s>%s','fcmge':'%s>=%s'}[m]%('asf(a.w[i])','asf(%s)'%B)
            return each('%s?~0u:0u'%op if 'cm' in m else 'asu(%s)'%op)
        if m in('fneg','fabs') and w=='s': return each('a.w[i]^0x80000000u' if m=='fneg' else 'a.w[i]&0x7fffffffu')
        if m in('add','sub') and w in 'sd': f_='w' if w=='s' else 'l'; return each('a.%s[i]%sb.%s[i]'%(f_,'+' if m=='add' else '-',f_))
        if m in('cmhs','cmeq') and w=='d': return each('a.l[i]%sb.l[i]?~0ull:0ull'%('>=' if m=='cmhs' else '=='))
        if m=='xtn' and ar=='2s': return '{Lanes a=lanes(c,%d),r{}; r.w[0]=uint32_t(a.l[0]); r.w[1]=uint32_t(a.l[1]); set(c,%d,r);}'%(int(A[1][1]),d)
        if m in('bsl','bit','bif','and','orr','eor') and ar in('8b','16b'):
            a_,b_=int(A[1][1]),int(A[2][1]); e={'bsl':'(D&A)|(~D&B)','bit':'(D&~B)|(A&B)','bif':'(D&B)|(A&~B)','and':'A&B','orr':'A|B','eor':'A^B'}[m]
            one=lambda i:'0' if i and ar=='8b' else e.replace('D','c.v[%d].d[%d]'%(d,i)).replace('A','c.v[%d].d[%d]'%(a_,i)).replace('B','c.v[%d].d[%d]'%(b_,i))
            return '{uint64_t p=%s,q=%s; c.v[%d]={{p,q}};}'%(one(0),one(1),d)
        if m=='st2' and q.count('.2s')==2 and not x.writeback:
            return '{uint64_t p=%s; for(int i=0;i<2;i++){w32(p+8*i,lanes(c,%d).w[i]); w32(p+8*i+4,lanes(c,%d).w[i]);}}'%(mem(x.operands[2]),d,int(A[1][1]))
        if m in('scvtf',) and w=='s': return each('asu(float(int32_t(a.w[i])))')
        if m in('fcvtzs',) and w=='s': return each('uint32_t(f2i(asf(a.w[i])))')
        raise NotImplementedError
num_=lambda n:'c.x[%d]'%int(n[1:])
