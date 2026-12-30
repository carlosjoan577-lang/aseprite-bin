# the fight: scene level2 plus everything of the addressable bundles it can load, added to the menu's image as prefabs
import pickle,struct,logging
from unity import *
from emu import DB
from scene import ext,A as DB
import catalog
from work import W as W_
log=logging.getLogger('world')
FIGHT='level2'
fl=lambda v:struct.unpack('>I',struct.pack('>f',v))[0]
# component kinds, as in src/vm/unity.h
WORLD={'Rigidbody2D':23,'BoxCollider2D':8,'CircleCollider2D':8,'CapsuleCollider2D':8,'PolygonCollider2D':8,'EdgeCollider2D':8,'HingeJoint2D':24,'FixedJoint2D':24,'DistanceJoint2D':24,
 'PointEffector2D':25,'AreaEffector2D':25,'ConstantForce2D':26,'LineRenderer':27,'ParticleSystem':28,'Camera':29,'Slider':30,'Animator':31,'SpriteShapeRenderer':32}
SHAPE={'BoxCollider2D':0,'CircleCollider2D':1,'CapsuleCollider2D':2,'PolygonCollider2D':3,'EdgeCollider2D':4}
JOINT={'HingeJoint2D':0,'FixedJoint2D':1,'DistanceJoint2D':2}
class World:
    def __init__(w,e):
        w.e=e; B,ex,w.cont,w.names=pickle.load(open(W_+'bund.pkl','rb')); DB.update(B); ext.update(ex); w.bundle=set(ex); w.map={}; w.guid={}; w.mo=e.mo; w.roots=[]; w.later=[]; w.seen=set(); e.mo=w.adopted
    def put(w,g):
        """places a copied object into the scene of e as an inactive root"""
    def clone(w,F,roots,mark):
        """copies whole trees of file F into the scene, keeping the references among them"""
        e=w.e; mp={}; new=[]
        def walk(g):
            d=DB[(F,g)][1]; mp[g]=e.next; e.next-=1; new.append(g); t=None
            for c in d['m_Component']:
                q=c['component']['m_PathID']; mp[q]=e.next; e.next-=1; new.append(q)
                if DB.get((F,q)) and DB[(F,q)][0] in('Transform','RectTransform'): t=q
            for c in DB[(F,t)][1]['m_Children']: walk(DB[(F,c['m_PathID'])][1]['m_GameObject']['m_PathID'])
            return t
        X=ext[e.F]; ix={f:i for i,f in enumerate(X)}
        def cp(o):
            if isinstance(o,dict):
                if len(o)==2 and 'm_PathID' in o and 'm_FileID' in o:
                    i,p=o['m_FileID'],o['m_PathID']
                    if i==0 and p in mp: return {'m_FileID':0,'m_PathID':mp[p]}
                    if p==0 or i<0 or i>len(ext[F]): return {'m_FileID':0,'m_PathID':0}
                    f=F if i==0 else ext[F][i-1]
                    if f==e.F: return {'m_FileID':0,'m_PathID':p}
                    if f not in ix: ix[f]=len(X); X.append(f)
                    return {'m_FileID':ix[f]+1,'m_PathID':p}
                return {k:cp(x) for k,x in o.items()}
            if isinstance(o,(list,tuple)): return [cp(x) for x in o]
            return o
        rt=[walk(g) for g in roots]
        for q in new: w.map[(F,q)]=mp[q]
        for q in new:
            v=DB.get((F,q))
            if v is None: continue
            n=mp[q]; d=cp(v[1]) if v[1] else v[1]; DB[(e.F,n)]=(v[0],d)
            if v[0]=='GameObject': d['act']=bool(d['m_IsActive']); d['prefab']=0; e.go[n]=d
            if v[0] in('Transform','RectTransform'): e.s.tr[n]=d; e.s.t_of[d['m_GameObject']['m_PathID']]=n
        out=[]
        for t,g in zip(rt,roots): e.s.tr[mp[t]]['m_Father']={'m_FileID':0,'m_PathID':0}; e.go[mp[g]]['prefab']=mark; out.append(mp[g])
        w.later+=out
        return out
    def adopted(w,pid,F=None):
        """objects of prefabs live in the scene: a reference to one brings in its whole tree"""
        e=w.e; F=F or e.F
        if F==e.F or not pid: return w.mo(pid,F)
        if (F,pid) in w.map: return w.mo(w.map[(F,pid)],e.F)
        v=DB.get((F,pid))
        if (F,pid) in e.obj and not(v and v[0]!='GameObject' and v[1] and 'm_GameObject' in v[1]): return w.mo(pid,F)   # a component seen while the menu ran has no tree yet
        if v and v[1] and (v[0]=='GameObject' or 'm_GameObject' in v[1] and v[1]['m_GameObject']['m_PathID']):
            g=pid if v[0]=='GameObject' else v[1]['m_GameObject']['m_PathID']
            tr=lambda g:next(DB[(F,c['component']['m_PathID'])][1] for c in DB[(F,g)][1]['m_Component'] if DB[(F,c['component']['m_PathID'])][0] in('Transform','RectTransform'))
            t=tr(g)
            while t['m_Father']['m_PathID']: g=DB[(F,t['m_Father']['m_PathID'])][1]['m_GameObject']['m_PathID']; t=tr(g)
            w.clone(F,[g],1); return w.mo(w.map[(F,pid)],e.F)
        return w.mo(pid,F)
    def asset(w,guid,sub):
        """every object behind an AssetReference"""
        k=guid+'|'+(sub or '')
        if k in w.guid or not guid: return
        w.guid[k]=[]
        for path,t,bs in catalog.cat.get(guid,()):
            for q in w.cont.get(path) or w.cont.get(path.lower()) or ():
                v=DB.get(q)
                if not v or sub and v[0]=='Sprite' and v[1].get('m_Name')!=sub: continue
                T={'Sprite':1,'AudioClip':2,'GameObject':3}.get(v[0],4 if v[1] and 'm_Script' in v[1] else 0)
                if T and (T,q) not in w.guid[k]: w.guid[k].append((T,q))
        if not w.guid[k]: log.warning('asset %s %s not found',guid,sub)
    def references(w,o):
        if isinstance(o,dict):
            if 'm_AssetGUID' in o: w.asset(o['m_AssetGUID'],o.get('m_SubObjectName')); return
            for x in o.values(): w.references(x)
        elif isinstance(o,list):
            for x in o: w.references(x)
    def bring(w):
        """scene, then everything reachable from it"""
        e=w.e; s=Scene(FIGHT); w.roots=w.clone(FIGHT,[s.tr[r]['m_GameObject']['m_PathID'] for r in s.roots],2); done=set(); ndata=0
        while True:
            busy=False
            while w.later:
                g=w.later.pop(); busy=True
                for h in list(e.subtree(g)):
                    e.mo(h)
                    for c in e.go[h]['m_Component']:
                        p=c['component']['m_PathID']; e.mo(p); v=DB.get((e.F,p))
                        if v and v[1] and 'm_Script' in v[1]: w.references(v[1])
            for k,p in list(e.obj.items()):   # data objects of the bundles
                if k in done or k[0]==e.F: continue
                done.add(k); v=DB[k]
                if v[1] and 'm_Script' in v[1]: w.references(v[1])
            for k,l in list(w.guid.items()):
                for T,q in l:
                    if (k,q) in done: continue
                    done.add((k,q)); busy=True
                    e.mo(q[1],q[0])
            if not busy: break
        log.info('fight: %d roots, %d assets by reference, %d objects in the scene',len(w.roots),len(w.guid),len(e.go))
class Props:
    """parameters of the components that only the fight has, one flat table of words"""
    def __init__(p,w,A,out): p.w=w; p.e=w.e; p.A=A; p.out=out; p.t=[0]; p.mats={}
    def add(p,l): at=len(p.t); p.t+=[int(x)&0xffffffff if not isinstance(x,float) else fl(x) for x in l]; return at
    def ref(p,d): return p.e.mo(d['m_PathID'],p.e.F if not d['m_FileID'] else ext[p.e.F][d['m_FileID']-1]) if d and d['m_PathID'] else 0
    def obj(p,d): return DB.get((p.e.F if not d['m_FileID'] else ext[p.e.F][d['m_FileID']-1],d['m_PathID'])) if d and d['m_PathID'] else None
    def surface(p,d,body=None):
        v=p.obj(d) or p.obj(body); return [float(v[1]['friction']),float(v[1]['bounciness'])] if v else [0.4,0.0]
    def curve(p,c):
        k=c['m_Curve']; return [len(k)]+[float(x) for z in k for x in(z['time'],z['value'],z['inSlope'] if abs(z['inSlope'])<1e9 else 0.0,z['outSlope'] if abs(z['outSlope'])<1e9 else 0.0)]
    def mm(p,c): s=c['minMaxState']; return [s,float(c['scalar']),float(c['minScalar'])]+(p.curve(c['maxCurve']) if s in(1,2) else [0])+(p.curve(c['minCurve']) if s==2 else [0])
    def rgba(p,c):
        if 'rgba' in c: v=c['rgba']; return struct.unpack('>I',struct.pack('<I',v&0xffffffff))[0]
        v=[min(255,max(0,round(c[k]*255))) for k in 'rgba']; return v[0]<<24|v[1]<<16|v[2]<<8|v[3]
    def grad(p,g):
        n,a=g['m_NumColorKeys'],g['m_NumAlphaKeys']; return [g['m_Mode'],n,a]+[x for i in range(n) for x in(g['ctime%d'%i]/65535,p.rgba(dict(g['key%d'%i],a=1.0) if 'rgba' not in g['key%d'%i] else g['key%d'%i]))]+[x for i in range(a) for x in(g['atime%d'%i]/65535,float(g['key%d'%i]['a']) if 'a' in g['key%d'%i] else 1.0)]
    def mg(p,c): s=c['minMaxState']; return [s,p.rgba(c['maxColor']),p.rgba(c['minColor'])]+(p.grad(c['maxGradient']) if s in(1,3,4) else [0,0,0])+(p.grad(c['minGradient']) if s==3 else [0,0,0])
    def material(p,l):
        """image, additive?, tint, tiling"""
        l=[x for x in l if x['m_PathID']]
        if not l: return [-1,0,0xffffffff,1.0,1.0]
        r=l[0]; F=p.e.F if not r['m_FileID'] else ext[p.e.F][r['m_FileID']-1]; k=(F,r['m_PathID'])
        if k not in p.mats:
            v=DB.get(k); img,add,tint,sx,sy=-1,0,0xffffffff,1.0,1.0
            if v and v[1]:
                P=v[1]['m_SavedProperties']; T=dict((a,b_) for a,b_ in P['m_TexEnvs']); f=dict(P['m_Floats']); c=dict(P['m_Colors'])
                t=T.get('_MainTex') or T.get('_BaseMap')
                if t and t['m_Texture']['m_PathID']:
                    q=t['m_Texture']; G=F if not q['m_FileID'] else ext[F][q['m_FileID']-1]; img=p.out.image((G,q['m_PathID'])); sx,sy=float(t['m_Scale']['x']),float(t['m_Scale']['y'])
                s_=v[1]['m_Shader']; SF=F if not s_['m_FileID'] else ext[F][s_['m_FileID']-1]; f_=p.A.files.get(SF); nm=''
                try: nm=f_.objects[s_['m_PathID']].read().m_ParsedForm.m_Name
                except Exception: pass
                add=int('Additive' in nm and 'Soft' not in nm or f.get('_DstBlend')==1.0)
                for n in('_TintColor','_Color'):
                    if n in c: tint=p.rgba(c[n]); break
                log.info('material %s shader %s image %d',v[1]['m_Name'],nm,img)
            p.mats[k]=[img,add,tint,sx,sy]
        return p.mats[k]
    def of(p,g,cn,d):
        """index of the parameters of a component"""
        if cn=='Rigidbody2D':
            m=p.surface(d['m_Material']) if d['m_Material']['m_PathID'] else [-1.0,-1.0]
            return p.add([d['m_BodyType'],int(d['m_Simulated']),int(d['m_UseAutoMass']),float(d['m_Mass']),float(d['m_LinearDrag']),float(d['m_AngularDrag']),float(d['m_GravityScale']),d['m_Constraints'],d['m_CollisionDetection'],d['m_SleepingMode'],int(d['m_UseFullKinematicContacts'])]+m)
        if cn in SHAPE:
            pts=[]
            if cn=='PolygonCollider2D': pts=[len(d['m_Points']['m_Paths'])]+[y for q in d['m_Points']['m_Paths'] for y in [len(q)]+[float(v) for z in q for v in(z['x'],z['y'])]]
            if cn=='EdgeCollider2D': pts=[1,len(d['m_Points'])]+[float(v) for z in d['m_Points'] for v in(z['x'],z['y'])]
            sz=[float(d['m_Size']['x']),float(d['m_Size']['y'])] if 'm_Size' in d else [float(d.get('m_Radius',0))*2]*2
            own=d['m_Material']['m_PathID']
            return p.add([SHAPE[cn],int(d['m_IsTrigger']),int(d['m_UsedByEffector']),float(d['m_Density']),float(d['m_Offset']['x']),float(d['m_Offset']['y'])]+sz+[float(d.get('m_EdgeRadius',0)),d.get('m_Direction',0)]+(p.surface(d['m_Material']) if own else [-1.0,-1.0])+pts)
        if cn in JOINT:
            inf=lambda v:v if v<1e30 else 1e30
            r=[JOINT[cn],p.ref(d['m_ConnectedRigidBody']),int(d['m_EnableCollision']),int(d['m_AutoConfigureConnectedAnchor']),float(d['m_Anchor']['x']),float(d['m_Anchor']['y']),float(d['m_ConnectedAnchor']['x']),float(d['m_ConnectedAnchor']['y']),float(inf(d['m_BreakForce'])),float(inf(d['m_BreakTorque']))]
            if cn[0]=='H': r+=[int(d['m_UseLimits']),float(d['m_AngleLimits']['m_LowerAngle']),float(d['m_AngleLimits']['m_UpperAngle']),int(d['m_UseMotor']),float(d['m_Motor']['m_MotorSpeed']),float(d['m_Motor']['m_MaximumMotorForce'])]
            if cn[0]=='F': r+=[float(d['m_DampingRatio']),float(d['m_Frequency'])]
            if cn[0]=='D': r+=[int(d['m_AutoConfigureDistance']),float(d['m_Distance']),int(d['m_MaxDistanceOnly'])]
            return p.add(r)
        if cn=='PointEffector2D': return p.add([0,int(d['m_UseColliderMask']),d['m_ColliderMask']['m_Bits'],float(d['m_ForceMagnitude']),float(d['m_ForceVariation']),float(d['m_Drag']),float(d['m_AngularDrag']),d['m_ForceTarget'],float(d['m_DistanceScale']),d['m_ForceSource'],d['m_ForceMode']])
        if cn=='AreaEffector2D': return p.add([1,int(d['m_UseColliderMask']),d['m_ColliderMask']['m_Bits'],float(d['m_ForceMagnitude']),float(d['m_ForceVariation']),float(d['m_Drag']),float(d['m_AngularDrag']),d['m_ForceTarget'],float(d['m_ForceAngle']),int(d['m_UseGlobalAngle']),0])
        if cn=='ConstantForce2D': return p.add([float(d['m_Force']['x']),float(d['m_Force']['y']),float(d['m_RelativeForce']['x']),float(d['m_RelativeForce']['y']),float(d['m_Torque'])])
        if cn=='Camera': return p.add([float(d['orthographic size']),p.rgba(dict(d['m_BackGroundColor'],a=1.0))])
        if cn=='LineRenderer':
            q=d['m_Parameters']; return p.add([d.get('m_SortingLayer',0),d['m_SortingOrder'],int(d['m_UseWorldSpace']),int(d['m_Loop']),q['numCapVertices'],q['numCornerVertices'],q.get('textureMode',0),float(q['widthMultiplier'])]+p.material(d['m_Materials'])+p.curve(q['widthCurve'])+p.grad(q['colorGradient'])+[len(d['m_Positions'])]+[float(v[k]) for v in d['m_Positions'] for k in 'xyz'])
        if cn=='ParticleSystem': return p.particles(g,d)
        if cn=='Slider': return p.add([p.ref(d['m_FillRect']),p.ref(d['m_HandleRect']),d['m_Direction'],float(d['m_MinValue']),float(d['m_MaxValue']),float(d['m_Value']),d['m_WholeNumbers']])
        if cn=='SpriteShapeRenderer': return p.add([p.rgba(d['m_Color']),d.get('m_SortingLayer',0),d['m_SortingOrder'],float(d['m_LocalAABB']['m_Center']['x']),float(d['m_LocalAABB']['m_Center']['y']),float(d['m_LocalAABB']['m_Extent']['x']),float(d['m_LocalAABB']['m_Extent']['y'])])
        return 0
    def particles(p,g,d):
        r=next((DB[(p.e.F,c['component']['m_PathID'])][1] for c in p.e.go[g]['m_Component'] if (DB.get((p.e.F,c['component']['m_PathID'])) or ('',))[0]=='ParticleSystemRenderer'),None)
        I,S,E=d['InitialModule'],d['ShapeModule'],d['EmissionModule']; mm=p.mm
        L=[float(d['lengthInSec']),float(d['simulationSpeed']),int(d['looping']),int(d['prewarm']),int(d['playOnAwake']),d['stopAction'],d['moveWithTransform'],d['scalingMode'],I['maxNumParticles'],int(I['rotation3D']),I['gravitySource'],float(I['randomizeRotationDirection'])]
        for c in(d['startDelay'],I['startLifetime'],I['startSpeed'],I['startSize'],I['startRotation'],I['gravityModifier']): L+=mm(c)
        L+=p.mg(I['startColor'])
        v3=lambda v:[float(v[k]) for k in 'xyz']
        L+=[int(S['enabled']),S['type'],float(S['angle']),float(S['radius']['value']),float(S['radiusThickness']),float(S['arc']['value']),float(S['length']),float(S['randomDirectionAmount']),float(S['sphericalDirectionAmount']),float(S['randomPositionAmount']),int(S['alignToDirection'])]+v3(S['m_Position'])+v3(S['m_Rotation'])+v3(S['m_Scale'])+[float(S['donutRadius'])]
        L+=[int(E['enabled'])]+mm(E['rateOverTime'])+mm(E['rateOverDistance'])
        B_=E['m_Bursts']; L+=[len(B_)]
        for b_ in B_: L+=[float(b_['time']),b_['cycleCount'],float(b_['repeatInterval']),float(b_.get('probability',1))]+mm(b_['countCurve'])
        def mod(n,f): m=d[n]; return [int(m['enabled'])]+(f(m) if m['enabled'] else [])
        L+=mod('SizeModule',lambda m:mm(m['curve']))
        L+=mod('ColorModule',lambda m:p.mg(m['gradient']))
        L+=mod('RotationModule',lambda m:mm(m['curve']))
        L+=mod('VelocityModule',lambda m:[int(m['inWorldSpace'])]+mm(m['x'])+mm(m['y'])+mm(m['orbitalZ'])+mm(m['radial'])+mm(m['speedModifier']))
        L+=mod('ClampVelocityModule',lambda m:[float(m['dampen'])]+mm(m['magnitude'])+mm(m['drag']))
        L+=mod('ForceModule',lambda m:[int(m['inWorldSpace'])]+mm(m['x'])+mm(m['y']))
        L+=mod('SizeBySpeedModule',lambda m:mm(m['curve'])+[float(m['range']['x']),float(m['range']['y'])])
        L+=mod('NoiseModule',lambda m:mm(m['strength'])+[float(m['frequency']),int(m['damping']),m['octaves'],float(m['octaveMultiplier']),float(m['octaveScale'])]+mm(m['scrollSpeed']))
        L+=mod('TrailModule',lambda m:[m['mode'],float(m['ratio'])]+mm(m['lifetime'])+[float(m['minVertexDistance']),int(m['worldSpace']),int(m['dieWithParticles']),int(m['sizeAffectsWidth']),int(m['sizeAffectsLifetime']),int(m['inheritParticleColor'])]+p.mg(m['colorOverLifetime'])+mm(m['widthOverTrail'])+p.mg(m['colorOverTrail']))
        L+=mod('UVModule',lambda m:[m['tilesX'],m['tilesY'],m['animationType'],m['rowMode'],m['rowIndex'],float(m['cycles'])]+mm(m['frameOverTime'])+mm(m['startFrame']))
        if r: L+=[int(r['m_Enabled']),r['m_RenderMode'],r.get('m_SortingLayer',0),r['m_SortingOrder'],float(r['m_LengthScale']),float(r['m_VelocityScale']),float(r['m_MaxParticleSize']),r['m_RenderAlignment']]+p.material(r['m_Materials'])+p.material(r['m_Materials'][1:])+[float(r['m_Pivot']['x']),float(r['m_Pivot']['y'])]
        else: L+=[0,0,0,0,0.0,0.0,0.0,0]+p.material([])*2+[0.0,0.0]
        return p.add(L)
