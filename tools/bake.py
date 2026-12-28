# Bakes every hand-shaped model of the valley into one file: data/models.bin
import sys,struct
src=open('tools/model.py').read().split('OUT={}')[0]
exec(src)
F=np.float32
MODELS={}
class M:
    def __init__(s,name): s.name=name; s.V=[];s.N=[];s.C=[];s.S=[];s.B=[];s.T=[];s.n=0
    def add(s,v,N,t,col,ao=None,sway=0,bone=None,kind=0):
        n=len(v); col=np.broadcast_to(np.asarray(col,F),(n,3)); ao=np.ones(n,F) if ao is None else ao
        sw=np.broadcast_to(np.asarray(sway,F),(n,)); b=np.zeros((n,3)) if bone is None else bone
        kd=np.broadcast_to(np.asarray(kind),(n,))
        s.V.append(v);s.N.append(N);s.C.append(np.concatenate([np.clip(col,0,1)*255,np.clip(ao,0,1)[:,None]*255],1));s.S.append(sw);s.B.append(np.concatenate([b,kd[:,None]],1));s.T.append(t+s.n);s.n+=n
    def done(s):
        v=np.concatenate(s.V);N=np.concatenate(s.N);c=np.concatenate(s.C);sw=np.concatenate(s.S);b=np.concatenate(s.B);t=np.concatenate(s.T)
        a=np.zeros(len(v),dtype=[('p','<f4',3),('n','i1',4),('c','u1',4),('b','u1',4)])
        a['p']=v; a['n'][:,:3]=np.round(np.clip(N,-1,1)*127); a['n'][:,3]=np.round(np.clip(sw,0,1)*127); a['c']=np.round(c); a['b']=np.round(b)
        assert len(v)<65536,s.name
        MODELS[s.name]=(a.tobytes(),t.astype('<u2').tobytes(),len(v),t.size); print(s.name,len(v),len(t))
def H(h): return np.array([(h>>16)&255,(h>>8)&255,h&255],F)/255
Q=float(sys.argv[1]) if len(sys.argv)>1 else 1.
def part(m,fn,lo,hi,h,keep,col,world=None,kind=0,sway=0,bone=None,ka=1.1,both=False,mb=None):
    v,N,t=mesh(fn,lo,hi,h,int(keep*Q)); ao=occ(world,v,N,k=ka) if world else None
    c=col(v,N) if callable(col) else col; sw=sway(v) if callable(sway) else sway; b=bone(v) if callable(bone) else bone
    m.add(v,N,t,c,ao,sw,b,kind)
    if both: v2,N2,t2=mir(v,N,t); m.add(v2,N2,t2,c,ao,sw,mb(v) if mb else b,kind)
def mir(v,N,t): q=V(-1,1,1); return v*q,N*q,t[:,::-1]
def w2(v,A,B,a,b,axis=1):
    # weight of bone A falls from 1 (at a) to 0 (at b)
    x=np.clip((v[:,axis]-b)/(a-b),0,1); x=x*x*(3-2*x); return np.stack([np.full(len(v),A),np.full(len(v),B),x*255],1)
def one(A): return lambda v: np.stack([np.full(len(v),A),np.full(len(v),A),np.full(len(v),255)],1)
def box(c,s,r=.03):
    c=V(*c);s=V(*s)
    def f(p):
        q=np.abs(p-c)-(s-r); return ln(np.maximum(q,0))+np.minimum(q.max(-1),0)-r
    return f
def cyl(a,b,r,rd=.01):
    a=V(*a);b=V(*b);L=ln(b-a);d=(b-a)/L
    def f(p):
        q=p-a;h=q@d; rr=ln(q-h[...,None]*d); x=rr-(r-rd); y=np.abs(h-L/2)-(L/2-rd); return np.minimum(np.maximum(x,y),0)+np.sqrt(np.maximum(x,0)**2+np.maximum(y,0)**2)-rd
    return f
def torus(c,R,r,ax=1):
    c=V(*c)
    def f(p):
        q=p-c; o=[i for i in range(3) if i!=ax]; return np.sqrt((np.sqrt(q[...,o[0]]**2+q[...,o[1]]**2)-R)**2+q[...,ax]**2)-r
    return f
mn=lambda *fs_:(lambda p: np.minimum.reduce([g(p) for g in fs_]))
move=lambda f,*d:(lambda p,dd=V(*d): f(p-dd))
import pickle,os
pc='/tmp/people.pkl'
if os.path.exists(pc) and os.path.getmtime(pc)>os.path.getmtime('tools/people.py'): MODELS.update(pickle.load(open(pc,'rb'))); INK=H(0x43303a)
else: exec(open('tools/people.py').read()); pickle.dump(MODELS,open(pc,'wb'))
exec(open('tools/things.py').read())
with open('data/models.bin','wb') as f:
    f.write(struct.pack('<I',len(MODELS)))
    for k,(v,t,n,m) in MODELS.items():
        f.write(k.encode().ljust(16,b'\0')); f.write(struct.pack('<II',n,m)); f.write(v); f.write(t)
        if m%2: f.write(b'\0\0')
import os; print(len(MODELS),'models',os.path.getsize('data/models.bin')//1024,'KB')
