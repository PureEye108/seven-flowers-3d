//! The brushes: every colour in the 3D valley passes through here.
pub const NOISE: &str = r#"
float hash(vec2 p){ vec3 q=fract(vec3(p.xyx)*.1031); q+=dot(q,q.yzx+33.33); return fract((q.x+q.y)*q.z); }
float hash3(vec3 p){ p=fract(p*.1031); p+=dot(p,p.zyx+31.32); return fract((p.x+p.y)*p.z); }
float noise(vec2 p){ vec2 i=floor(p),f=fract(p); f=f*f*(3.-2.*f); return mix(mix(hash(i),hash(i+vec2(1,0)),f.x),mix(hash(i+vec2(0,1)),hash(i+vec2(1,1)),f.x),f.y); }
float noise3(vec3 p){ vec3 i=floor(p),f=fract(p); f=f*f*(3.-2.*f);
 return mix(mix(mix(hash3(i),hash3(i+vec3(1,0,0)),f.x),mix(hash3(i+vec3(0,1,0)),hash3(i+vec3(1,1,0)),f.x),f.y),
            mix(mix(hash3(i+vec3(0,0,1)),hash3(i+vec3(1,0,1)),f.x),mix(hash3(i+vec3(0,1,1)),hash3(i+vec3(1,1,1)),f.x),f.y),f.z); }
float cloud(vec2 p){ return noise(p)*.55+noise(p*2.1+7.3)*.28+noise(p*4.3+3.1)*.17; }
"#;
pub const SHADOW: &str = r#"
uniform sampler2DShadow u_shadow; uniform mat4 u_svp; uniform float u_stex;
float sunny(vec3 w){ vec4 q=u_svp*vec4(w,1.); vec3 s=q.xyz/q.w*.5+.5; if(s.x<.01||s.y<.01||s.x>.99||s.y>.99||s.z>.999) return 1.; return texture(u_shadow,vec3(s.xy,s.z-.0012)); }
float sun_soft(vec3 w,vec3 n,float j){ vec4 q=u_svp*vec4(w+n*.045,1.); vec3 s=q.xyz/q.w*.5+.5; if(s.x<.01||s.y<.01||s.x>.99||s.y>.99||s.z>.999) return 1.;
 float a=j*6.283,o=0.; for(int i=0;i<7;i++){ float r=(float(i)+.6)/7.; vec2 d=vec2(cos(a),sin(a))*sqrt(r)*u_stex*4.2; o+=texture(u_shadow,vec3(s.xy+d,s.z-.0016)); a+=2.4; } return o/7.; }
"#;
pub const SCENE_V: &str = r#"
layout(location=0) in vec3 a_pos; layout(location=1) in vec4 a_nor; layout(location=2) in vec4 a_col; layout(location=3) in vec4 a_bone;
layout(location=4) in vec4 i0; layout(location=5) in vec4 i1; layout(location=6) in vec4 i2; layout(location=7) in vec4 i3;
uniform mat4 u_vp; uniform float u_time; uniform vec4 u_wind; uniform vec4 u_me; uniform vec4 u_bone[60]; uniform int u_skin; uniform vec4 u_hill;
out vec3 v_w; out vec3 v_n; out vec4 v_c; out vec3 v_o; out vec4 v_t; out vec4 v_x; flat out int v_k;
vec3 turn(vec4 q,vec3 v){ return v+2.*cross(q.xyz,cross(q.xyz,v)+q.w*v); }
void main(){
 vec3 p=a_pos, n=a_nor.xyz; int k=int(a_bone.w+.5); float s=max(a_nor.w,0.);
 if(u_skin==1){ int a=int(a_bone.x)*3,b=int(a_bone.y)*3; float w=a_bone.z/255.; vec4 h=vec4(p,1.),m=vec4(n,0.);
  vec3 pa=vec3(dot(u_bone[a],h),dot(u_bone[a+1],h),dot(u_bone[a+2],h)), pb=vec3(dot(u_bone[b],h),dot(u_bone[b+1],h),dot(u_bone[b+2],h));
  vec3 na=vec3(dot(u_bone[a],m),dot(u_bone[a+1],m),dot(u_bone[a+2],m)), nb=vec3(dot(u_bone[b],m),dot(u_bone[b+1],m),dot(u_bone[b+2],m));
  p=mix(pb,pa,w); n=mix(nb,na,w); }
 v_o=a_pos*i0.w;
 p.y*=i3.x; p.x*=1.-i3.w; p*=i0.w; n.y/=max(i3.x,.2);
 vec3 w=turn(i1,p)+i0.xyz; n=normalize(turn(i1,n));
 float ph=u_time*1.25+w.x*.42+w.z*.31;
 float g=sin(ph)+.5*sin(ph*2.3+1.7)+.25*sin(ph*5.1+a_pos.y*3.);
 w.xz+=u_wind.xy*(.55+.45*sin(u_time*.37+w.x*.12))*s*i0.w; w.xz+=vec2(.055,.04)*g*s*i0.w*u_wind.z; 
 if(k==4){ vec2 d=w.xz-u_me.xz; float l=length(d); float q=smoothstep(1.15,.1,l)*s; w.xz+=d/max(l,.05)*q*.55; w.y-=q*.28*i0.w; }
 if(k==5&&u_hill.w>0.){ vec2 d=(w.xz-u_hill.xy)/u_hill.z; float l=length(d*vec2(1.,.9)); w.y-=u_hill.w*smoothstep(1.,.0,l); }
 v_w=w; v_n=n; v_c=a_col; v_t=i2; v_x=i3; v_k=k;
 gl_Position=u_vp*vec4(w,1.);
}"#;
pub const DEPTH_F: &str = r#"
in vec3 v_w; in vec3 v_n; in vec4 v_c; in vec3 v_o; in vec4 v_t; in vec4 v_x; flat in int v_k;
void main(){ if(v_x.z<.55) discard; }"#;
pub const SCENE_F: &str = r#"
in vec3 v_w; in vec3 v_n; in vec4 v_c; in vec3 v_o; in vec4 v_t; in vec4 v_x; flat in int v_k;
layout(location=0) out vec4 o;
uniform vec3 u_eye,u_sun,u_sunc,u_shade,u_skyl,u_fog,u_fogs; uniform vec4 u_mist; uniform float u_time,u_cut; uniform vec4 u_green; uniform vec3 u_g0,u_g1,u_path; uniform vec4 u_lamp[8]; uniform vec3 u_lampc; uniform int u_map; uniform int u_ghost; uniform float u_snow;
"#;
pub const SCENE_F2: &str = r#"
void main(){
 vec3 N=normalize(v_n); if(!gl_FrontFacing) N=-N;
 vec3 V=u_eye-v_w; float dist=length(V); V/=dist;
 if(u_ghost==1){ float f=pow(1.-abs(dot(N,V)),2.2); o=vec4(v_t.rgb*(f*1.25+.06)*v_x.z,1.); return; }
 if(v_x.z<.999&&fract(52.9829189*fract(dot(gl_FragCoord.xy,vec2(.06711056,.00583715))))*.98+.01>v_x.z) discard;
 bool one=v_t.a>1.5; vec3 base=one?v_t.rgb:v_c.rgb*v_t.rgb; float ao=v_c.a;
 float n1=noise3(v_o*2.3+3.), n2=noise3(v_o*7.+9.);
 if(v_k==5){
  vec2 p=v_w.xz; float a=cloud(p*.16), b=cloud(p*.7+5.), c=noise(p*3.1);
  float g=v_c.r; // how green it may be here
  vec4 q=u_green; float x=v_w.x; float gr=u_map==1?mix(mix(mix(q.x,q.y,smoothstep(28.,31.5,x)),q.z,smoothstep(43.8,46.6,x)),q.w,smoothstep(60.9,63.8,x)):q.x;
  if(u_map==1) gr=max(gr,1.-smoothstep(5.,10.,x));
  gr=smoothstep(a*.75-.02,a*.75+.27,gr);
  vec3 dry=u_g0*(.84+.3*b), wet=mix(u_g1,u_g1*vec3(.76,.92,.72),smoothstep(.35,.7,a))*(.86+.26*b);
  base=mix(dry,wet,gr);
  base=mix(base,base*vec3(1.13,1.05,.78),smoothstep(.55,.75,c)*.35);
  float wd=v_c.g*255./40.; // width of the path
  float pd=abs(v_c.b*20.-10.); 
  float pt=smoothstep(wd+.55*(b-.5)+.35,wd*.55+.55*(b-.5)-.1,pd)*step(.05,v_c.g);
  base=mix(base,u_path*(.88+.24*b),pt*.86);
  float steep=smoothstep(.86,.62,N.y); base=mix(base,mix(u_g0,u_path,.5)*.78*(.8+.4*b),steep*.85);
  base=mix(base,vec3(.95,.96,.99),u_snow*smoothstep(.3,.6,a+N.y*.35-.2));
  ao=1.; n1=a; n2=b;
 }
 if(v_k==4){ // grass has the colour of the ground it stands on
  float a=cloud(v_w.xz*.16); vec4 q=u_green; float x=v_w.x; float gr=u_map==1?mix(mix(mix(q.x,q.y,smoothstep(28.,31.5,x)),q.z,smoothstep(43.8,46.6,x)),q.w,smoothstep(60.9,63.8,x)):q.x;
  if(u_map==1) gr=max(gr,1.-smoothstep(5.,10.,x)); gr=smoothstep(a*.75-.02,a*.75+.27,gr);
  float r=fract(-v_t.a); base=mix(u_g0*vec3(1.06,.98,.80),mix(u_g1,u_g1*vec3(1.12,1.06,.72),r),gr)*mix(vec3(1.),v_c.rgb*1.1,.55); base=mix(base,u_g1*vec3(.62,.86,.70),step(.82,r)*.5*gr); }
 if(v_k==6){ // water
  vec2 p=v_w.xz; float a=noise(p*.55+vec2(u_time*.10,u_time*.05))+.5*noise(p*1.3-vec2(u_time*.17,-.06*u_time)); 
  vec3 R=reflect(-V,normalize(vec3((a-.75)*.16,1.,(noise(p*.8+u_time*.13)-.5)*.16)));
  float fr=pow(1.-max(dot(V,vec3(0,1,0)),0.),2.5);
  vec3 sky=mix(u_fog,u_skyl,clamp(R.y*1.4,0.,1.));
  base=mix(u_g1,sky,.12+.46*fr); base*=.94+.12*smoothstep(.55,.95,a);
  float gl=pow(max(dot(R,u_sun),0.),60.)*.9+smoothstep(.93,1.02,a)*.13; float sh=sun_soft(v_w,vec3(0,1,0),hash(gl_FragCoord.xy));
  vec3 c=base*mix(vec3(.72,.78,.86),vec3(1.),.4+.6*sh)+u_sunc*gl*sh;
  float f=1.-exp(-dist*u_mist.x); c=mix(c,mix(u_fog,u_fogs,pow(max(dot(-V,u_sun),0.),4.)),f*.92);
  o=vec4(c,.4); return; }
 if(v_k==7){ // cloud floor
  base=(u_map==6?mix(u_g0,u_g1,u_green.x):vec3(.95,.96,1.))*v_t.rgb*(.9+.16*n1); }
 float nl=dot(N,u_sun), wob=n1-.5;
 float sh=sun_soft(v_w,N,hash(gl_FragCoord.xy));
 bool leaf=v_k==2||v_k==4;
 if(leaf) nl=nl*.55+.4;
 float soft=smoothstep(-.4,1.,nl+wob*.3), stp=smoothstep(.10,.36,nl+wob*.42);
 float L=mix(soft,stp,.42)*sh; if(v_k==7) L=soft*.6+.35;
 vec3 amb=mix(u_shade,u_skyl,(.5+.5*N.y)*.55);
 float b2=max(-N.y,0.); amb+=u_g1*b2*.12;
 if(v_x.y>.5) amb=amb*1.16+vec3(.075,.055,.045);
 vec3 deep=mix(vec3(dot(base,vec3(.3,.55,.15))),base,1.16);
 vec3 col=mix(deep*amb*mix(.55,1.,ao),base*u_sunc*mix(.8,1.,ao),L);
 for(int i=0;i<8;i++){ vec3 d=u_lamp[i].xyz-v_w; float r=u_lamp[i].w; if(r>0.){ float q=max(1.-length(d)/r,0.); col+=base*u_lampc*q*q*(.45+.55*max(dot(N,normalize(d)),0.)); } }
 float back=pow(max(dot(-V,u_sun),0.),3.);
 if(leaf) col+=base*vec3(1.05,1.0,.35)*(back*.55+.04)*sh*(v_k==4?.45:1.);
 if(v_k==1) col+=vec3(.16,.05,.02)*smoothstep(.45,.0,abs(nl))*.55;
 float rim=pow(1.-max(dot(N,V),0.),3.); if(v_k!=4&&v_k!=5) col+=u_sunc*base*rim*(.18+.55*sh*smoothstep(-.5,.5,nl+.35)); 
 // pigment: washes, blooms, brush
 col*=.93+.15*n1; col*=.965+.07*n2; col=mix(col,vec3(1.,.985,.95),smoothstep(.60,.82,n1)*.10);
 col=mix(col,(one?v_t.rgb:v_c.rgb*v_t.rgb)*(1.12+.2*rim)+.06,one?.55:clamp(v_t.a,0.,1.));
 if(v_k==3) col=mix(col,v_c.rgb*v_t.rgb*1.15,.75);
 float f=1.-exp(-max(dist-3.,0.)*u_mist.x); float low=exp(-max(v_w.y-u_mist.y,0.)*u_mist.z)*(1.-exp(-dist*u_mist.w)); f=max(f,low); f=1.-(1.-f)*(1.-low*.5);
 col=mix(col,mix(u_fog,u_fogs,pow(max(dot(-V,u_sun),0.),4.)*.85),clamp(f,0.,.96));
 o=vec4(col,v_x.z<.99?.3:v_x.y>.5?1.:(v_k==5||v_k==4?.3:.5));
}"#;
pub const FULL_V: &str = r#"
layout(location=0) in vec3 a_pos; out vec2 uv; void main(){ uv=a_pos.xy*.5+.5; gl_Position=vec4(a_pos.xy,.99999,1.); }"#;
pub const SKY_F: &str = r#"
in vec2 uv; layout(location=0) out vec4 o; uniform mat4 u_ivp; uniform vec3 u_eye,u_sun,u_top,u_low,u_disc,u_r1,u_r2,u_r3,u_fog,u_fogs; uniform float u_time,u_night,u_cloud,u_size,u_ridge;
float ridge(float a,float f,float s){ return sin(a*f+s)*.5+sin(a*f*2.3+s*3.1)*.28+sin(a*f*5.3+s*1.7)*.12+noise(vec2(a*f*9.,s))*.12; }
void main(){
 vec4 q=u_ivp*vec4(uv*2.-1.,1.,1.); vec3 d=normalize(q.xyz/q.w-u_eye); float e=d.y; float a=atan(d.z,d.x);
 float w=cloud(vec2(a*3.,e*7.))-.5;
 vec3 c=mix(u_low,u_top,smoothstep(-.05,.62,e+w*.16));
 float s=dot(d,u_sun); float an=acos(clamp(s,-1.,1.));
 c=mix(c,u_disc,exp(-an*an*7.)*.45); 
 c=mix(c,u_disc,smoothstep(u_size*2.1,u_size*2.,an+w*.02)*.18); c=mix(c,u_disc,smoothstep(u_size*1.5,u_size*1.42,an+w*.02)*.25); c=mix(c,mix(u_disc,vec3(1.),.35),smoothstep(u_size,u_size*.93,an+w*.012));
 if(u_night>0.&&e>0.){ vec2 g=vec2(a*46.,e*52.); vec2 i=floor(g); float h=hash(i); vec2 r=fract(g)-.5-(vec2(hash(i+3.),hash(i+7.))-.5)*.6; float st=smoothstep(.09,.0,length(r))*step(.86,h)*(.65+.35*sin(u_time*1.1+h*60.)); c+=vec3(1.,.95,.8)*st*u_night*smoothstep(.02,.25,e); }
 vec2 cp=d.xz/max(e+.12,.05); float cl=cloud(cp*.7+vec2(u_time*.006,0.))*.65+cloud(cp*1.9+vec2(u_time*.009,3.))*.35; float m=smoothstep(.52,.72,cl)*smoothstep(.02,.22,e)*u_cloud;
 vec3 lit=mix(u_low,vec3(1.,.99,.96),.72)*mix(1.,.45,u_night); c=mix(c,mix(lit,mix(u_top,u_low,.5),smoothstep(.62,.9,cl)*.5),m*.8);
 if(u_ridge>0.){ float x=u_eye.x, z=u_eye.z;
  float el=e/max(length(d.xz),.05);
  for(int i=0;i<3;i++){ float k=float(i); float par=.0011*(1.+k*1.3); float aa=a+(-sin(a)*x+cos(a)*z)*par; float h=(.15-.032*k+ridge(aa,2.+k*.9,k*2.1+.6)*(.085-.012*k))*u_ridge-u_eye.y*par*.5;
   float t=h-el; vec3 r=i==0?u_r1:(i==1?u_r2:u_r3); float wash=cloud(vec2(aa*9.,el*26.+k*4.)); r*=.93+.16*wash; vec3 g=mix(r,mix(u_fog,u_fogs,pow(max(s,0.),4.)*.7),smoothstep(.01,.17+.02*k,t)*.8);
   g=mix(g,vec3(1.,.99,.95),smoothstep(.0045,.0,abs(t-.002))*.35); c=mix(c,g,smoothstep(-.0018,.0018,t)); } }
 else c=mix(c,u_fog,smoothstep(.02,-.10,e));
 o=vec4(c,0.);
}"#;
pub const RAYS_F: &str = r#"
in vec2 uv; layout(location=0) out vec4 o; uniform sampler2D u_depth; uniform mat4 u_ivp; uniform vec3 u_eye,u_sun; uniform float u_time; uniform vec4 u_mist; uniform int u_steps;
"#;
pub const RAYS_F2: &str = r#"
void main(){
 float z=texture(u_depth,uv).r; vec4 q=u_ivp*vec4(uv*2.-1.,z*2.-1.,1.); vec3 p=q.xyz/q.w; vec3 d=p-u_eye; float l=min(length(d),24.); d=normalize(d);
 float n=float(u_steps), j=hash(gl_FragCoord.xy+.5), a=0.,b=0.;
 for(int i=0;i<u_steps;i++){ float t=l*(float(i)+j)/n; vec3 w=u_eye+d*t; float s=sunny(w); float m=.45+.85*noise3(w*.55+vec3(-u_time*.10,u_time*.02,u_time*.05)); a+=s*m*exp(-max(w.y,0.)*.10); b+=m; }
 float g=pow(max(dot(d,u_sun),0.),2.)*1.1+.28; o=vec4(a/n*l/24.*g*1.5,b/n*.5,0.,1.);
}"#;
pub const COMP_F: &str = r#"
in vec2 uv; layout(location=0) out vec4 o; uniform sampler2D u_tex,u_depth,u_rays; uniform vec2 u_px; uniform vec3 u_eye,u_sunc; uniform mat4 u_ivp; uniform float u_grey,u_ray,u_line,u_blur,u_focus,u_time,u_flip,u_warm;
float dist(vec2 t){ float z=texture(u_depth,t).r*2.-1.; float n=.12,f=260.; return 2.*n*f/(f+n-z*(f-n)); }
void main(){
 vec2 t=uv; vec4 c=texture(u_tex,t); float d=dist(t);
 float blur=clamp(abs(d-u_focus)/u_focus-.35,0.,1.6)*u_blur; 
 if(blur>.02){ vec3 a=c.rgb; float s=1.; for(int i=0;i<10;i++){ float g=float(i)*2.399,r=sqrt((float(i)+.7)/10.)*7.*blur; vec2 q=t+vec2(cos(g),sin(g))*r*u_px; float dd=dist(q); float w=dd>u_focus*.82||d<u_focus*.6?1.:.05; a+=texture(u_tex,q).rgb*w; s+=w; } c.rgb=a/s; }
 // a thin light edge around the figures, and pigment that gathers where a wash ends
 float edge=0.,dark=0.; 
 for(int i=0;i<8;i++){ float g=float(i)*.7854+.3; vec2 q=vec2(cos(g),sin(g))*u_px*u_line; vec2 r=t+q; float m=texture(u_tex,r).a; float e=dist(r); if(c.a<.9&&m>.9&&e<d+.05) edge+=1.; if(e>d*1.045+.05&&c.a>.35) dark+=1.; }
 c.rgb*=1.-clamp(dark/8.,0.,.5)*.30;
 c.rgb=mix(c.rgb,vec3(1.,.985,.94),smoothstep(.4,2.2,edge)*.80);
 vec2 ry=vec2(0.); for(int i=0;i<5;i++){ float g=float(i)*1.2566; ry+=texture(u_rays,t+vec2(cos(g),sin(g))*u_px*5.).rg; } ry/=5.;
 float r=clamp(ry.x*u_ray,0.,.85); c.rgb=c.rgb+(vec3(1.)-c.rgb*.75)*u_sunc*r*.40;
 float l=dot(c.rgb,vec3(.3,.55,.15)); c.rgb=mix(vec3(l)*vec3(1.02,1.,.97)+.02,c.rgb,1.-u_grey*.92); c.rgb*=1.-u_grey*.10;
 c.rgb=mix(c.rgb,1.-exp(-c.rgb*2.05),smoothstep(.5,1.05,c.rgb)*.8);
 vec2 v=uv-.5; c.rgb*=1.-dot(v,v)*.26; c.rgb=mix(c.rgb,c.rgb*c.rgb*(3.-2.*c.rgb),.16);
 o=vec4(clamp(c.rgb,0.,1.),1.);
}"#;
pub const GLOW_V: &str = r#"
layout(location=0) in vec3 a_pos; layout(location=1) in vec2 a_uv; layout(location=2) in vec4 a_col; uniform mat4 u_vp; out vec2 uv; out vec4 c;
"#;
pub const GLOW_V2: &str = r#"
void main(){ uv=a_uv; c=a_col; if(c.a<0.){ c.a=-c.a*(.10+.90*sunny(a_pos)); } gl_Position=u_vp*vec4(a_pos,1.); }"#;
pub const GLOW_F: &str = r#"
in vec2 uv; in vec4 c; layout(location=0) out vec4 o; void main(){ float d=dot(uv,uv); float a=max(1.-d,0.); a*=a; o=vec4(c.rgb*c.a*a,0.); }"#;
