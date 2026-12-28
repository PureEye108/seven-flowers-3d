# Soft hand-modelled shapes as distance fields -> meshes with vertex colour, occlusion and sway weight.
import numpy as np, json, base64, sys
from skimage.measure import marching_cubes
import fast_simplification as fs
F=np.float32
def V(*a): return np.array(a,F)
def ln(p): return np.sqrt((p*p).sum(-1))
def sph(c,r): c=V(*c); return lambda p: ln(p-c)-r
def ell(c,r,R=None):
    c=V(*c); r=V(*r)
    def f(p):
        q=p-c
        if R is not None: q=q@R
        a=ln(q/r); b=ln(q/(r*r))+1e-6
        return a*(a-1)/b
    return f
def cone(a,b,ra,rb,sc=None):
    a=V(*a);b=V(*b);d=b-a;L=(d*d).sum()
    def f(p):
        q=p-a
        h=np.clip((q@d)/L,0,1)
        w=q-h[...,None]*d
        if sc is not None: w=w/V(*sc)
        return ln(w)-(ra+(rb-ra)*h)
    return f
def chain(pts,rs,k=.02): return su([cone(pts[i],pts[i+1],rs[i],rs[i+1]) for i in range(len(pts)-1)],k)
def smin(a,b,k):
    h=np.clip(.5+.5*(b-a)/k,0,1); return b+(a-b)*h-k*h*(1-h)
def su(fs_,k=.02):
    def f(p):
        d=fs_[0](p)
        for g in fs_[1:]: d=smin(d,g(p),k)
        return d
    return f
def sub(a,b,k=.02): return lambda p: -smin(-a(p),b(p),k)
def disp(a,g): return lambda p: a(p)+g(p)
def rot(ax,an):
    c,s=np.cos(an),np.sin(an); i=[(1,2),(2,0),(0,1)][ax]; R=np.eye(3,dtype=F); R[i[0],i[0]]=c;R[i[1],i[1]]=c;R[i[0],i[1]]=-s;R[i[1],i[0]]=s; return R
def mesh(f,lo,hi,h,keep=None):
    lo=np.array(lo,F);hi=np.array(hi,F); n=np.ceil((hi-lo)/h).astype(int)+1
    ax=[lo[i]+h*np.arange(n[i],dtype=F) for i in range(3)]
    vol=np.empty(n,F)
    for i0 in range(0,n[0],24):
        X=np.stack(np.meshgrid(ax[0][i0:i0+24],ax[1],ax[2],indexing='ij'),-1).astype(F); vol[i0:i0+24]=f(X)
    v,t,_,_=marching_cubes(vol,0,spacing=(h,h,h)); v=(v+lo).astype(F)
    t=t.astype(np.int32)
    if keep and len(t)>keep: v,t=fs.simplify(v,t,target_count=keep); v=v.astype(F); t=t.astype(np.int32)
    e=h*.7; N=np.stack([f(v+V(*(e if j==i else 0 for j in range(3))))-f(v-V(*(e if j==i else 0 for j in range(3)))) for i in range(3)],-1); N/=ln(N)[:,None]+1e-9
    a,b,c=v[t[:,0]],v[t[:,1]],v[t[:,2]]; g=np.cross(b-a,c-a)
    if (g*N[t[:,0]]).sum()<0: t=t[:,::-1]
    return v,N.astype(F),t
def occ(world,v,N,hs=(.02,.05,.1,.18),k=1.1):
    o=np.zeros(len(v),F); w=1.
    s=0
    for h in hs: o+=w*np.clip((h-world(v+N*h))/h,0,1); s+=w; w*=.75
    return np.clip(1-k*o/s,0.12,1)
def hexc(h): c=np.array([(h>>16)&255,(h>>8)&255,h&255],F)/255; return c**2.2
OUT={}
def put(name,v,N,t,col,ao,sway=None,flip=False):
    n=len(v); col=np.broadcast_to(np.asarray(col,F),(n,3)); sway=np.zeros(n,F) if sway is None else np.asarray(sway,F)
    q=lambda a,ty: base64.b64encode(np.ascontiguousarray(a).astype(ty).tobytes()).decode()
    c4=np.concatenate([np.clip(col,0,1)**(1/2.2)*255,ao[:,None]*255],1)
    OUT[name]=dict(n=n,p=q(v,'<f4'),nm=q(np.round(N*127),'i1'),c=q(np.round(c4),'u1'),s=q(np.clip(sway,0,1)*255,'u1'),i=q(t,'<u4'))
    print(name,n,len(t))
def mir(v,N,t): m=V(-1,1,1); return v*m,N*m,t[:,::-1]
exec(open(sys.argv[1]).read())
json.dump(OUT,open(sys.argv[2],'w')); 
