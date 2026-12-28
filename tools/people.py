SKIN=H(0xf2c199); 
def make_hand(W,f,up,hs):
    W=V(*W);f=V(*f);f=f/ln(f);up=V(*up);r=np.cross(up,f);r/=ln(r);up=np.cross(f,r);up/=ln(up)
    L=lambda a,b,c: tuple(W+f*a+r*b+up*c)
    bases=[(.098,.037,.004,.0142,.086),(.106,.0128,.003,.0146,.097),(.101,-.0118,.003,.0140,.090),(.090,-.035,.004,.0122,.070)]
    palm=[cone(L(0,0,0),L(.03*hs,0,0),.029,.03)]
    for a,b,c,rr,l in bases: palm.append(cone(L(.028*hs,b*.62*hs,-.002),L(a*hs-.01,b*hs,-.001),.021*hs,.0165*hs))
    palm.append(ell(L(.042*hs,.027*hs,.004*hs),(.022*hs,.018*hs,.028*hs))); palm.append(ell(L(.045*hs,-.028*hs,.003*hs),(.018*hs,.016*hs,.030*hs)))
    P=su(palm,.018); fing=[]
    for i,(a,b,c,rr,l) in enumerate(bases):
        sp=[.13,.035,-.045,-.14][i]; curl=[.95,1.05,1.2,1.3][i]; q=np.array([a*hs-.006,b*hs,c]); pts=[L(*q)]; rs=[rr*hs]
        for j,(sg,an) in enumerate(zip((.44,.31,.25),(-.04,.16,.40))):
            an*=curl; q=q+l*hs*sg*np.array([np.cos(an)*np.cos(sp),np.cos(an)*np.sin(sp),np.sin(an)]); pts.append(L(*q)); rs.append(rr*hs*(.95,.88,.78)[j])
        fing.append(chain(pts,rs,.006))
    q=np.array([.030,.036,.006])*hs; tp=[L(*q)]
    for l,a,u in((.036,.75,.08),(.028,.55,.18),(.020,.40,.28)):
        q=q+l*hs*np.array([np.cos(a),np.sin(a),u]); tp.append(L(*q))
    th=chain(tp,[.0180*hs,.0165*hs,.0150*hs,.0125*hs],.008)
    def g(p):
        d=smin(P(p),np.minimum.reduce([q(p) for q in fing]),.009); return smin(d,th(p),.013)
    return g,W,f,r
INK=H(0x43303a)
def person(name,sit,hair='tails',hairc=0x34262e,shirt=0xe2574c,pants=0x3f6480,trim=None,beard=False,hat=None,hatc=0xe8cf94,q=1.,skirt=False,shoe=0x7a5238,skin=SKIN,shut=None,brow=0x5a4046,lift=False):
    # lift: sits with crossed legs, but the arms are free (bones 3 to 6)
    m=M(name); D=0. if sit else .375; HAIR=H(hairc);RED=H(shirt);J=H(pants); shut=sit if shut is None else shut
    up=lambda f:(lambda p: f(p-V(0,D,0)))
    skull=su([ell((0,.915,.005),(.262,.25,.245)),ell((0,.845,.045),(.215,.165,.195)),ell((.10,.835,.12),(.095,.085,.09)),ell((-.10,.835,.12),(.095,.085,.09))],.05)
    nose=ell((0,.862,.246),(.024,.02,.024)); ears=su([ell((.258,.878,0),(.03,.052,.036)),ell((-.258,.878,0),(.03,.052,.036))],.01)
    neck=cone((0,.52,-.01),(0,.74,0),.07,.066); head=su([skull,nose,ears,neck],.022)
    comb=lambda p:.0035*np.sin(np.abs(p[...,0])*95+p[...,2]*18+3*np.clip((p[...,1]-.72)/.5,0,1))*np.clip((1.22-p[...,1])*6,0,1)
    cap=ell((0,.948,-.012),(.292,.272,.276)); face=ell((0,.80,.335),(.228,.268,.30)); low=lambda p:-p[...,1]+.79-.12*np.clip((p[...,2]+.02)/-.2,0,1)
    if hair in('short','old'): low=lambda p:-p[...,1]+.86-.10*np.clip((p[...,2]+.02)/-.2,0,1)+.0*p[...,0]
    c0=sub(cap,face,.035); c1=lambda p:-smin(-c0(p),-low(p),.03)
    fr=[]
    if hair=='tails' or hair=='bun':
        for s in(1,-1): fr.append(chain([(s*.008,1.19,.105),(s*.09,1.125,.205),(s*.19,1.02,.20),(s*.262,.90,.105)],[.028,.05,.043,.02],.02))
    if hair=='short':
        for x,y,z,x2,y2,z2,r in((-.02,1.17,.13,.13,1.085,.245,.05),(.06,1.17,.10,.22,1.04,.17,.05),(-.06,1.16,.12,-.10,1.09,.245,.045),(-.10,1.15,.08,-.23,1.02,.15,.048),(.02,1.18,.10,.02,1.09,.262,.04)): fr.append(cone((x,y,z),(x2,y2,z2),r,.018))
        fr.append(ell((.05,1.20,-.05),(.16,.06,.15)))
    if hair=='bun': fr.append(ell((0,1.235,-.09),(.10,.085,.10)))
    if hair=='old': fr.append(ell((0,1.10,.10),(.2,.08,.12)))
    hr=disp(su([c1]+fr,.03),comb)
    if hair in('tails','bun'): hr=sub(hr,cone((0,1.235,.12),(0,1.21,-.02 if hair=='bun' else -.22),.011,.011),.012)
    tail=disp(chain([(.292,.862,-.02),(.345,.79,-.015),(.372,.69,-.005),(.352,.585,.01),(.325,.515,.018)],[.03,.062,.075,.05,.012],.03),lambda p:.0035*np.sin(p[...,2]*110+p[...,0]*50))
    tie=su([sph((.292+.009*np.cos(a),.868+.03*np.sin(a),-.02+.03*np.cos(a)),.021) for a in np.arange(5)*2*np.pi/5],.012)
    wr=lambda p:.004*np.sin(p[...,1]*38+p[...,0]*14)*np.clip((.42-p[...,1])*4,0,1)*np.clip(p[...,2]*8+.6,0,1)
    body=cone((0,.2,-.012),(0,.515,-.01),.182,.122,(1,1,.86)); hem=ell((0,.175,-.01),(.205,.07,.178))
    if sit and not lift:
        sl=lambda s:chain([(s*.09,.548,-.01),(s*.18,.535,-.004),(s*.262,.432,.014)],[.07,.074,.077],.03); cut=lambda s:(lambda p:-((p-V(s*.272,.418,.017))@V(s*.60,-.79,.10)))
    else:
        if not lift: hem=ell((0,.13,-.01),(.205,.09,.172)) if not skirt else cone((0,.12,-.01),(0,-.18,0),.20,.27,(1,1,.88))
        sl=lambda s:chain([(s*.09,.548,-.01),(s*.175,.528,-.004),(s*.238,.40,.0)],[.07,.073,.072],.03); cut=lambda s:(lambda p:-((p-V(s*.243,.385,0))@V(s*.38,-.92,.0)))
    def shirtf(p):
        d=smin(body(p),hem(p),.06)
        for s in(1,-1): d=smin(d,-smin(-sl(s)(p),cut(s)(p),.012),.045)
        return d+wr(p)
    if skirt and not sit: sh0=shirtf; shirtf=lambda p: -smin(-sh0(p),p[...,1]+.20,.02)
    shirtS=sub(shirtf,ell((0,.655,.012),(.088,.072,.085)),.015)
    collar=lambda p:np.sqrt((np.sqrt((p[...,0]/1.02)**2+(p[...,2]-.004)**2)-.083)**2+(p[...,1]-.606+.12*np.clip(p[...,2],-.1,.1))**2)-.0135
    if sit and not lift:
        hf,W,f,r=make_hand((.402,.268,.250),(.56,-.20,.80),(.10,1,.22),1.22)
        ac=chain([(.19,.53,-.004),(.272,.415,.018),(.338,.335,.075),tuple(W-f*.03),tuple(W+f*.012)],[.05,.047,.044,.032,.03],.02)
    else:
        hf,W,f,r=make_hand((.300,.150,.028),(.10,-1.,.14),(-1.,-.1,.25),1.08)
        ac=chain([(.18,.53,-.004),(.250,.36,-.004),(.282,.25,.012),tuple(W-f*.03),tuple(W+f*.012)],[.05,.046,.042,.032,.03],.02)
    arm=lambda p: smin(ac(p),hf(p),.02)
    parts=[head,hr,shirtS,arm,lambda p:arm(p*V(-1,1,1))]
    if sit:
        tw=lambda p:.004*np.sin(p[...,0]*44+p[...,2]*22)
        leg=lambda s,z,y:[cone((s*.09,.125,-.03),(s*.40,.112,.225),.112,.083),cone((s*.40,.106,.225),(s*-.115,.066+y,z),.083,.056)]
        lA=disp(su(leg(1,.395,.012),.04),tw); lB=disp(su(leg(-1,.325,-.002),.04),tw); seat=ell((0,.108,-.045),(.225,.11,.17))
        jf=lambda p: smin(smin(lA(p),seat(p),.05),smin(lB(p),seat(p),.05),.008)
        cf=mn(cone((-.108,.078,.394),(-.128,.077,.3955),.063,.063),cone((.108,.064,.327),(.128,.064,.3255),.061,.061)); jean=mn(jf,cf)
        def foot(s,z,y):
            g=su([cone((-s*.12,y+.004,z),(-s*.175,y-.004,z),.036,.041),cone((-s*.175,y-.004,z),(-s*.268,y-.006,z-.012),.040,.036)],.03)
            toes=[ell((-s*(.309-o*.32-i*.0015),y+.022-o*.62,z-.036+o*.72),(rr*1.25,rr,rr)) for i,(rr,o) in enumerate(((.0185,0.),(.0138,.026),(.013,.045),(.012,.062),(.0112,.077)))]
            def k(p):
                d=g(p)
                for t in toes: d=smin(d,t(p),.007)
                return d
            return k
        fA=foot(1,.392,.052);fB=foot(-1,.322,.045); parts+=[jean,fA,fB,lambda p:p[...,1]]
    else:
        lg=chain([(.088,.125,-.012),(.098,-.09,-.004),(.102,-.262,-.016)],[.108,.083,.076],.03); hipb=ell((0,.12,-.012),(.185,.10,.15))
        lgc=lambda p:-smin(-lg(p),p[...,1]+.283,.012)
        jean1=lambda p: smin(lgc(p),hipb(p),.05); jean=mn(jean1,lambda p:jean1(p*V(-1,1,1)))
        sho=su([ell((.104,-.325,.045),(.066,.052,.118)),ell((.102,-.30,-.022),(.056,.06,.062))],.03); shoe1=lambda p:-smin(-sho(p),p[...,1]+.374,.01)
        ank=cone((.102,-.24,-.016),(.102,-.31,-.018),.046,.05); parts+=[jean,shoe1,lambda p:shoe1(p*V(-1,1,1))]
    world=up(lambda p: np.minimum.reduce([g(p) for g in parts]))
    bl=H(0xf08a78)
    def skinc(v,N):
        v=v-V(0,D,0); c=np.repeat(skin[None],len(v),0)
        for s in(1,-1):
            d=ln((v-V(s*.158,.845,.185))*V(1,1.35,.8)); c=c+(bl-c)*(np.exp(-(d/.052)**2)*.55*(v[:,1]>.7))[:,None]
        d=ln(v-V(0,.862,.265)); return c+(bl-c)*(np.exp(-(d/.026)**2)*.25)[:,None]
    def handc(v,N):
        v=v-V(0,D,0); c=np.repeat(skin[None],len(v),0); return c+(H(0xf09a80)-c)*(np.clip(((v-W)@f-.09)/.09,0,1)*.28)[:,None]
    hb=(lambda v:w2(v,2,1,.72+D,.60+D)); kd=1
    P=lambda fn,lo,hi,h,keep,col,w=None,**k: part(m,up(fn),(lo[0],lo[1]+D,lo[2]),(hi[0],hi[1]+D,hi[2]),h*(1.25 if q<.7 else 1),keep*q,col,w or world,**k)
    # free arms do not carry the shadow of the legs with them
    alone=up(lambda p: np.minimum(arm(p),shirtS(p))) if lift else None
    P(head,(-.32,.55,-.29),(.32,1.2,.31),.0085,5200,skinc,kind=1,bone=hb)
    P(hr,(-.33,.62,-.33),(.33,1.36,.32),.0085,6500,HAIR,bone=one(2),ka=.6)
    if hair=='tails':
        swy=lambda v:np.clip((.86+D-v[:,1])/.36,0,1)**1.4
        P(tail,(.24,.47,-.13),(.47,.9,.12),.007,1500,HAIR,sway=swy,both=True,bone=lambda v:w2(v,2,11,.86+D,.74+D),mb=lambda v:w2(v,2,12,.86+D,.74+D),ka=.6)
        P(tie,(.23,.79,-.1),(.36,.94,.06),.006,700,H(0xf5b93a),both=True,bone=one(2))
    sb=(lambda v:w2(v,1,0,.35+D,.15+D)) if not sit else one(0)
    armb=lambda A,B:(lambda v:np.where((np.abs(v[:,0:1])>.205)&(v[:,1:2]>.3+D),np.stack([np.full(len(v),A),np.full(len(v),1),np.clip((np.abs(v[:,0])-.165)/.07,0,1)*255],1),sb(v)))
    P(shirtS,(-.36,-.22 if skirt else .02,-.26),(.36,.66,.26),.0085,5500,RED,bone=(lambda v:np.where(v[:,0:1]>0,armb(3,4)(v),armb(5,6)(v))) if lift or not sit else one(0))
    P(collar,(-.13,.55,-.12),(.13,.65,.13),.006,900,H(trim) if trim else np.minimum(RED*1.12+.05,1),bone=one(1))
    ab=lambda A,B:(lambda v:np.where(v[:,1:2]>.40+D,w2(v,A,1,.50+D,.60+D) if False else np.stack([np.full(len(v),A)]*2+[np.full(len(v),255)],1),w2(v,A,B,.375+D,.325+D)))
    P(arm,(.12,.12 if sit and not lift else -.09,-.10),(.66,.61,.52 if sit else .16),.0042,6500,handc,w=alone,kind=1,both=True,bone=one(0) if sit and not lift else ab(3,4),mb=one(0) if sit and not lift else ab(5,6))
    if sit:
        P(jean,(-.52,-.02,-.25),(.52,.27,.5),.0095,6000,J)
        P(fA,(-.36,-.02,.3),(-.08,.12,.46),.0045,1700,skin,kind=1); P(fB,(.08,-.02,.23),(.36,.12,.39),.0045,1700,skin,kind=1)
    else:
        lb=lambda T,S:(lambda v:np.where(v[:,1:2]>.02+D,w2(v,0,T,.17+D,.05+D),w2(v,T,S,-.06+D,-.14+D)))
        P(jean,(-.24,-.31,-.2),(.24,.27,.2),.0085,5200,J,bone=lambda v:np.where(v[:,0:1]>0,lb(7,8)(v),lb(9,10)(v)))
        P(ank,(.03,-.37,-.09),(.17,-.18,.06),.008,260,skin,kind=1,both=True,bone=one(8),mb=one(10))
        P(shoe1,(.0,-.39,-.12),(.2,-.2,.2),.007,1300,H(shoe),both=True,bone=one(8),mb=one(10))
    if beard: P(disp(su([ell((0,.755,.20),(.13,.10,.07)),ell((0,.68,.205),(.085,.10,.05)),ell((.07,.80,.235),(.05,.018,.02)),ell((-.07,.80,.235),(.05,.018,.02))],.03),lambda p:.003*np.sin(p[...,0]*120)),(-.2,.55,.05),(.2,.9,.33),.008,1500,HAIR,bone=one(2))
    if hat=='non':
        co=lambda p:np.maximum(np.abs((p[...,1]-1.42)*.80+np.sqrt(p[...,0]**2+p[...,2]**2)*.60)-.009,-(p[...,1]-1.05)); 
        P(lambda p:co(p)+.0022*np.sin(np.sqrt(p[...,0]**2+p[...,2]**2)*150),(-.55,1.02,-.55),(.55,1.47,.55),.012,3000,H(hatc),bone=one(2))
    if hat=='cap': P(su([ell((0,1.04,-.02),(.30,.20,.285)),ell((0,1.035,.27),(.17,.02,.13))],.03),(-.34,.84,-.34),(.34,1.28,.44),.01,2200,H(hatc),bone=one(2))
    # face lines
    def onface(x,y):
        p=V(x,y,.40)
        for _ in range(60): p=p-V(0,0,1)*head(p[None])[0]*.8
        return p
    def line(pts,rad,nm=6):
        P_=np.array([onface(*a) for a in pts]);n=len(P_);T=np.gradient(P_,axis=0);T/=ln(T)[:,None];v=[];N=[];t=[]
        for i in range(n):
            e=.004; g=V(*[head((P_[i]+V(*(e if j==k else 0 for j in range(3))))[None])[0]-head((P_[i]-V(*(e if j==k else 0 for j in range(3))))[None])[0] for k in range(3)]);g/=ln(g);b=np.cross(T[i],g);b/=ln(b)
            rr=rad*(.35+.65*np.sin(np.pi*(i+.25)/(n-.5))**.6)
            for a in np.arange(nm)*2*np.pi/nm: d=np.cos(a)*b+np.sin(a)*g*.55; v.append(P_[i]+d*rr+g*.001+V(0,D,0)); N.append(d)
        for i in range(n-1):
            for a in range(nm): x=i*nm+a;y=i*nm+(a+1)%nm; t+=[[x,x+nm,y],[y,x+nm,y+nm]]
        v=np.array(v,F);N=np.array(N,F);t=np.array(t,np.int32); g=np.cross(v[t[:,1]]-v[t[:,0]],v[t[:,2]]-v[t[:,0]])
        return v,N,(t[:,::-1] if (g*N[t[:,0]]).sum()<0 else t)
    u=np.linspace(-1,1,13); put=lambda L_,c,b=2: m.add(*L_,c,None,0,one(b)(L_[0]))
    for s in(1,-1):
        if shut:
            put(line([(s*.108+.044*a,.893-.021*(1-a*a)) for a in u],.0062),INK)
            for a,l in((.35,.013),(.68,.016),(.98,.017)):
                x=s*(.108+.044*a);y=.893-.021*(1-a*a); put(line([(x+s*l*b*.75,y-l*b) for b in np.linspace(0,1,4)],.0036),INK)
        else:
            c=onface(s*.104,.892)
            part(m,up(ell(tuple(c-V(0,0,.004)),(.026,.037,.014))),tuple(c+V(-.04,D-.05,-.03)),tuple(c+V(.04,D+.05,.03)),.004,500,INK,None,bone=one(13))
            part(m,up(ell(tuple(c+V(s*.002+.008,.013,.008)),(.0085,.0105,.006))),tuple(c+V(-.02,D-.01,-.01)),tuple(c+V(.03,D+.035,.03)),.0025,160,V(1,1,1),None,bone=one(13),kind=3)
        put(line([(s*.112+.034*a,.957+.008*(1-a*a)-s*a*.003) for a in u],.0044),H(brow))
    put(line([((.036 if shut else .045)*a,.803-(.0135 if shut else .019)*(1-a*a)) for a in u],.0054),H(0xb5483f))
    m.done()
for st in(1,0):
    x='_sit' if st else ''
    person('an'+x,st)
    person('bach'+x,st,hair='short',hairc=0x3a2a26,shirt=0x3f8fb0,pants=0x7d5a46,shoe=0x5a4236)
    person('granny'+x,st,hair='bun',hairc=0xd9d5d2,shirt=0x9478b4,pants=0x5f5068,q=.55,brow=0xb0a8a8,skin=H(0xecb990))
    person('elder'+x,st,hair='old',hairc=0xeeeae4,shirt=0x5f93a0,pants=0x5a4a44,beard=True,q=.55,brow=0xd8d2cc,skin=H(0xe6b088))
    person('woman'+x,st,hair='bun',hairc=0x30242c,shirt=0xf0944a,pants=0x4a4652,q=.55)
    person('man'+x,st,hair='short',hairc=0x2e2428,shirt=0x7a68b4,pants=0x4c4438,q=.55,skin=H(0xe8b38a))
    person('farmer'+x,st,hair='short',hairc=0x3a2e30,shirt=0xa84a5c,pants=0x4a4440,hat='non',q=.55,skin=H(0xe6ae84))
    person('girl'+x,st,hair='bun',hairc=0x34262e,shirt=0xf5c04a,pants=0x5c6a90,q=.55)
    person('post'+x,st,hair='short',hairc=0xb8b0a8,shirt=0x3f68a0,pants=0x3c4660,hat='cap',hatc=0x35588c,q=.55,skin=H(0xe8b38a))
person('an_lift',1,lift=True)
person('bach_lift',1,hair='short',hairc=0x3a2a26,shirt=0x3f8fb0,pants=0x7d5a46,shoe=0x5a4236,lift=True)
