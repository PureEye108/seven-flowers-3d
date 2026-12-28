SK=hexc(0xf2bd94); HAIR=hexc(0x34262e); RED=hexc(0xe2574c); JEAN=hexc(0x3f6480); GOLD=hexc(0xf5b93a)
# ---- head
skull=su([ell((0,.915,.005),(.262,.25,.245)),ell((0,.845,.045),(.215,.165,.195)),ell((.10,.835,.12),(.095,.085,.09)),ell((-.10,.835,.12),(.095,.085,.09))],.05)
nose=ell((0,.862,.246),(.024,.02,.024))
ears=su([ell((.258,.878,.0),(.03,.052,.036)),ell((-.258,.878,.0),(.03,.052,.036))],.01)
neck=cone((0,.52,-.01),(0,.74,-.0),.07,.066)
head=su([skull,nose,ears,neck],.022)
# ---- hair with soft combed grooves
def comb(p):
    a=np.arctan2(p[...,0],-(p[...,2]+.02)); u=np.clip((p[...,1]-.72)/.5,0,1)
    return .0035*np.sin(np.abs(p[...,0])*95+p[...,2]*18+3*u)*np.clip((1.22-p[...,1])*6,0,1)
cap=ell((0,.948,-.012),(.292,.272,.276))
face=ell((0,.80,.335),(.228,.268,.30))
capc=sub(cap,face,.035)
low=lambda p: p[...,1]*-1+.79-.12*np.clip((p[...,2]+.02)/-.2,0,1)
capc=(lambda a,b:(lambda p:-smin(-a(p),-b(p),.03)))(capc,low)
fr=[]
for s in(1,-1):
    fr+= [chain([(s*.008,1.19,.105),(s*.09,1.125,.205),(s*.19,1.02,.20),(s*.262,.90,.105)],[.028,.05,.043,.02],.02)]
hair=disp(su([capc]+fr,.03),comb)
part=cone((0,1.235,.12),(0,1.21,-.22),.011,.011)
hair=sub(hair,part,.012)
def tail(s):
    c=su([chain([(s*.292,.862,-.02),(s*.345,.79,-.015),(s*.372,.69,-.005),(s*.352,.585,.01),(s*.325,.515,.018)],[.03,.062,.075,.05,.012],.03)],.02)
    return disp(c,lambda p:.0035*np.sin((p[...,2]*110+p[...,0]*50)))
tie=lambda s: su([sph((s*.292+s*.026*np.cos(a)*.35,.868+.03*np.sin(a),-.02+.03*np.cos(a)),.021) for a in np.arange(5)*2*np.pi/5],.012)
# ---- shirt
wr=lambda p:.004*np.sin(p[...,1]*38+p[...,0]*14)*np.clip((.42-p[...,1])*4,0,1)*np.clip(p[...,2]*8+.6,0,1)
body=cone((0,.2,-.012),(0,.515,-.01),.182,.122,(1,1,.86))
hem=ell((0,.175,-.01),(.205,.07,.178))
sl=[chain([(s*.09,.548,-.01),(s*.18,.535,-.004),(s*.262,.432,.014)],[.07,.074,.077],.03) for s in(1,-1)]
cut=[lambda p,s=s:-((p-V(s*.272,.418,.017))@(V(s*.60,-.79,.10))) for s in(1,-1)]
def shirtf(p):
    sx=[-smin(-sl[i](p),cut[i](p),.012) for i in(0,1)]
    d=smin(body(p),hem(p),.06); d=smin(d,sx[0],.045); return smin(d,sx[1],.045)+wr(p)
neckhole=ell((0,.655,.012),(.088,.072,.085))
shirt=sub(shirtf,neckhole,.015)
collar=lambda p:np.sqrt((np.sqrt((p[...,0]/1.02)**2+((p[...,2]-.004))**2)-.083)**2+(p[...,1]-.606+.12*np.clip(p[...,2],-.1,.1))**2)-.0135
# ---- arm + hand (one skin), palm up on the knee, thumb outside
W=V(.398,.262,.262); f=V(.30,-.13,1.); f/=ln(f); up=V(.02,1,.10); r=np.cross(up,f); r/=ln(r); up=np.cross(f,r); up/=ln(up)
# r = +x : outside = thumb side when the palm looks up
L=lambda a,b,c: tuple(W+f*a+r*b+up*c)
hs=1.18
G=[]
bases=[(.098,.036,.004,.0148,.074),(.106,.0125,.003,.0152,.084),(.101,-.0115,.003,.0146,.078),(.090,-.034,.004,.0128,.060)]
palm=[cone(L(.0,0,0),L(.03*hs,.0,0),.029,.03)]
for a,b,c,rr,l in bases: palm.append(cone(L(.028*hs,b*.62*hs,-.002),L(a*hs-.01,b*hs,-.001),.021*hs,.0165*hs))
palm.append(ell(L(.042*hs,.027*hs,.004*hs),(.024*hs,.0165*hs,.032*hs)))  # ball of the thumb
palm.append(ell(L(.045*hs,-.028*hs,.003*hs),(.019*hs,.0150*hs,.034*hs)))
palmS=su(palm,.018)
fing=[]
for i,(a,b,c,rr,l) in enumerate(bases):
    sp=[.13,.035,-.045,-.14][i]; ang=[.02,.34,.80][:]
    curl=[.95,1.05,1.2,1.3][i]; q=np.array([a*hs-.006,b*hs,c]); pts=[L(*q)]; rs=[rr*hs]
    for j,(sg,an) in enumerate(zip((.44,.31,.25),(-.02,.24,.55))):
        an*=curl; q=q+l*hs*sg*np.array([np.cos(an)*np.cos(sp),np.cos(an)*np.sin(sp),np.sin(an)]); pts.append(L(*q)); rs.append(rr*hs*(.95,.88,.78)[j])
    fing.append(chain(pts,rs,.006))
q=np.array([.030,.036,.006])*hs; tp=[L(*q)]
for d in((.040,.66,.10),(.030,.88,.22),(.020,1.02,.34)):
    q=q+d[0]*hs*np.array([np.cos(1-d[1]*.0-.35*d[1])*.8,.62-.18*(d[1]-.66),d[2]]); tp.append(L(*q))
thumb=chain(tp,[.0185*hs,.0165*hs,.0150*hs,.0125*hs],.008)
def handf(p):
    d=palmS(p)
    # fingers join the palm softly but stay separate from each other
    fd=np.minimum.reduce([g(p) for g in fing]); d=smin(d,fd,.009); return smin(d,thumb(p),.013)
armc=chain([(.19,.53,-.004),(.272,.415,.018),(.338,.335,.075),tuple(W-f*.03),tuple(W+f*.012)],[.05,.047,.044,.032,.03],.02)
arm=lambda p: smin(armc(p),handf(p),.02)
# ---- trousers, cross-legged
leg=lambda s,z,y:[cone((s*.09,.125,-.03),(s*.40,.112,.225),.112,.083),cone((s*.40,.106,.225),(s*-.115,.066+y,z),.083,.056)]
tw=lambda p:.004*np.sin(p[...,0]*44+p[...,2]*22)
lA=disp(su(leg(1,.395,.012),.04),tw); lB=disp(su(leg(-1,.325,-.002),.04),tw)
seat=ell((0,.108,-.045),(.225,.11,.17))
jeanf=lambda p: smin(smin(lA(p),seat(p),.05),smin(lB(p),seat(p),.05),.008)
cuff=[lambda p:cone((-.108,.078,.394),(-.128,.077,.3955),.063,.063)(p),lambda p:cone((.108,.064,.327),(.128,.064,.3255),.061,.061)(p)]
jean=lambda p: np.minimum(jeanf(p),smin(cuff[0](p),cuff[1](p),.002))
# ---- feet: resting on the outer edge, sole a little up
def foot(s,z,y):
    b=[cone((-s*.12,y+.004,z),(-s*.175,y-.004,z),.036,.041),cone((-s*.175,y-.004,z),(-s*.268,y-.006,z-.012),.040,.036)]
    g=su(b,.03); toes=[]
    for i,(rr,o) in enumerate(((.0185,.0),(.0138,.026),(.013,.045),(.012,.062),(.0112,.077))):
        toes.append(ell((-s*(.309-o*.32-i*.0015),y+.022-o*.62,z-.036+o*.72),(rr*1.25,rr,rr)))
    def f(p):
        d=g(p)
        for t in toes: d=smin(d,t(p),.007)
        return d
    return f
fA=foot(1,.392,.052); fB=foot(-1,.322,.045)
parts=[head,hair,tail(1),tail(-1),shirt,collar,arm,lambda p:arm(p*V(-1,1,1)),jean,fA,fB,lambda p:p[...,1]]
world=lambda p: np.minimum.reduce([g(p) for g in parts])
def go(name,fn,lo,hi,h,keep,col,sway=None,both=False,ka=1.1):
    v,N,t=mesh(fn,lo,hi,h,keep); ao=occ(world,v,N,k=ka); c=col(v,N) if callable(col) else col
    sw=sway(v) if sway else None
    put(name,v,N,t,c,ao,sw)
    if both: v,N,t=mir(v,N,t); put(name+'_l',v,N,t,c,ao,sw)
def skin(v,N):
    c=np.repeat(SK[None],len(v),0); bl=hexc(0xf08a78)
    for s in(1,-1):
        d=ln((v-V(s*.158,.845,.185))*V(1,1.35,.8)); w=np.exp(-(d/.052)**2)*.62*(v[:,1]>.7); c=c+(bl-c)*w[:,None]
    d=ln(v-V(0,.862,.265)); w=np.exp(-(d/.026)**2)*.28; c=c+(bl-c)*w[:,None]
    return c
def handcol(v,N):
    c=np.repeat(SK[None],len(v),0); q=(v-W)@f; w=np.clip((q-.09)/.09,0,1)*.30; return c+(hexc(0xf09a80)-c)*w[:,None]
go('head',head,(-.32,.55,-.29),(.32,1.2,.31),.0075,9000,skin)
go('hair',hair,(-.33,.62,-.33),(.33,1.27,.31),.0075,12000,HAIR,ka=.7)
go('tail',tail(1),(.24,.47,-.13),(.47,.9,.12),.006,3000,HAIR,lambda v:np.clip((.86-v[:,1])/.36,0,1)**1.4,True,ka=.7)
go('tie',tie(1),(.23,.79,-.1),(.36,.94,.06),.005,1500,GOLD,None,True)
go('shirt',shirt,(-.36,.08,-.24),(.36,.66,.24),.0075,9000,RED)
go('collar',collar,(-.13,.55,-.12),(.13,.65,.13),.005,1800,hexc(0xf0786a))
go('arm',arm,(.12,.17,-.08),(.56,.61,.52),.0036,12000,handcol,None,True)
go('jean',jean,(-.52,-.02,-.25),(.52,.27,.5),.0075,11000,JEAN)
go('footA',fA,(-.36,-.02,.3),(-.08,.12,.46),.0036,3500,SK)
go('footB',fB,(.08,-.02,.23),(.36,.12,.39),.0036,3500,SK)
# ---- closed eyes, brows, smile: thin brush lines lying on the face
def onface(x,y):
    p=V(x,y,.40)
    for _ in range(80): p=p-V(0,0,1)*head(p[None])[0]*.8
    return p
def line(pts,rad,nm=8):
    P=np.array([onface(*q) for q in pts]); n=len(P); T=np.gradient(P,axis=0); T/=ln(T)[:,None]
    v=[];N=[];t=[]
    for i in range(n):
        e=.004; g=V(*[head((P[i]+V(*(e if j==k else 0 for j in range(3))))[None])[0]-head((P[i]-V(*(e if j==k else 0 for j in range(3))))[None])[0] for k in range(3)]); g/=ln(g); b=np.cross(T[i],g); b/=ln(b)
        rr=rad*(.35+.65*np.sin(np.pi*(i+.25)/(n-.5))**.6)
        for a in np.arange(nm)*2*np.pi/nm: d=np.cos(a)*b+np.sin(a)*g*.55; v.append(P[i]+d*rr+g*.001); N.append(d)
    for i in range(n-1):
        for a in range(nm): x=i*nm+a;y=i*nm+(a+1)%nm; t+=[[x,x+nm,y],[y,x+nm,y+nm]]
    return np.array(v,F),np.array(N,F),np.array(t,np.int32)
S=[]
u=np.linspace(-1,1,17)
for s in(1,-1):
    S.append((line([(s*.108+.044*a,.893-.021*(1-a*a)) for a in u],.0062),hexc(0x3a2a30)))
    for a,l in((.35,.013),(.68,.016),(.98,.017)):
        x=s*(.108+.044*a); y=.893-.021*(1-a*a); S.append((line([(x+s*l*b*.75,y-l*b) for b in np.linspace(0,1,6)],.0036),hexc(0x3a2a30)))
    S.append((line([(s*.112+.034*a,.957+.008*(1-a*a)-s*a*.003) for a in u],.0042),hexc(0x5a4046)))
S.append((line([(.036*a,.803-.0135*(1-a*a)) for a in u],.0052),hexc(0xb5483f)))
v=np.concatenate([a[0] for a,_ in S]);N=np.concatenate([a[1] for a,_ in S]);c=np.concatenate([np.repeat(k[None],len(a[0]),0) for a,k in S])
o=0;t=[]
for a,_ in S: t.append(a[2]+o); o+=len(a[0])
t=np.concatenate(t); g=np.cross(v[t[:,1]]-v[t[:,0]],v[t[:,2]]-v[t[:,0]])
if (g*N[t[:,0]]).sum()<0: t=t[:,::-1]
put('ink',v,N,t,c,np.ones(len(v),F))
