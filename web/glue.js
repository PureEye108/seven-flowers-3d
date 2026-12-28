(function(){
const KEY='@KEY@';
const dec=(p,n)=>new TextDecoder().decode(new Uint8Array(wasm_memory.buffer,p,n).slice());
let store='';try{store=localStorage.getItem(KEY)||''}catch(e){}
function lang(){const m=/(^|\n)lang=(\w+)/.exec(store);if(m)return m[2]==='vi';let q='';try{q=localStorage.getItem('site-lang')||''}catch(e){}if(q&&location.hostname.endsWith('pureeye.art'))return q==='vn';return (navigator.language||'').toLowerCase().startsWith('vi')}
window.SF_VI=lang();
miniquad_add_plugin({name:'cart',version:1,register_plugin:function(o){const e=o.env;
 e.cart_load=(p,max)=>{const b=new TextEncoder().encode(store).slice(0,max);new Uint8Array(wasm_memory.buffer,p,max).set(b);return b.length};
 e.cart_save=(p,n)=>{store=dec(p,n);try{localStorage.setItem(KEY,store)}catch(x){}};
 e.cart_ask=()=>-1;
 e.cart_vi=()=>window.SF_VI?1:0;
 e.cart_lang=(v)=>{window.SF_VI=!!v;words()};
 e.cart_ready=()=>{document.getElementById('wait').classList.add('gone');setTimeout(()=>document.getElementById('glcanvas').focus(),50)};
 e.cart_quit=()=>{if(document.referrer&&history.length>1)history.back();else location.href='./'};
 e.sf_depth_mask=(v)=>gl.depthMask(!!v);
},on_init:function(){}});
const W={en:['Turn your phone','The valley is wide. Hold it like an open book.','My screen does not turn','One moment. The colours are still wet…','This browser cannot paint in three dimensions (WebGL 2 is missing). Please try a newer Chrome, Edge, Firefox or Safari.'],
 vi:['Xoay ngang điện thoại nhé','Thung lũng rộng lắm. Hãy cầm máy như cầm một cuốn sách mở.','Màn hình của tôi không xoay được','Chờ một chút. Màu vẫn còn ướt…','Trình duyệt này chưa vẽ được hình ba chiều (thiếu WebGL 2). Hãy thử bản mới của Chrome, Edge, Firefox hoặc Safari.']};
const $=(i)=>document.getElementById(i);
function words(){const w=W[window.SF_VI?'vi':'en'];$('t1').textContent=w[0];$('t2').textContent=w[1];$('t3').textContent=w[2];$('t4').textContent=w[3];document.documentElement.lang=window.SF_VI?'vi':'en'}
words();
let side=false;
function fit(){const w=innerWidth,h=innerHeight,up=h>w*1.05,touch=matchMedia('(pointer:coarse)').matches;const c=$('glcanvas');
 $('turn').style.display=up&&touch&&!side?'flex':'none';
 window.SF_SIDE=side&&up;
 if(window.SF_SIDE){c.style.width=h+'px';c.style.height=w+'px';c.style.transformOrigin='0 0';c.style.transform='translateX('+w+'px) rotate(90deg)'}
 else{c.style.width=w+'px';c.style.height=h+'px';c.style.transform='none'}}
$('t3').onclick=()=>{side=true;fit();window.dispatchEvent(new Event('resize'))};
addEventListener('resize',fit);addEventListener('orientationchange',()=>setTimeout(fit,200));fit();
document.addEventListener('contextmenu',e=>e.preventDefault());
document.addEventListener('gesturestart',e=>e.preventDefault());
$('glcanvas').addEventListener('touchmove',e=>e.preventDefault(),{passive:false});
// on the website: keep the game on the device, so that it opens without internet the next time (sw.js looks here, too)
async function got(src){
 const K=window.SF_KEEP;if(!K||!window.caches)return fetch(src);
 try{if('serviceWorker' in navigator)navigator.serviceWorker.register('sw.js').catch(()=>{});
  const c=await caches.open(K);const h=await c.match(src);
  for(const k of await caches.keys())if(k.startsWith('sf3d-')&&k!==K)caches.delete(k);
  c.add(location.pathname.replace(/\.html$/,'')).catch(()=>{});
  if(h)return h;
  const r=await fetch(src);if(r.ok)c.put(src,r.clone()).catch(()=>{});return r}catch(e){return fetch(src)}
}
async function start(){
 const t=document.createElement('canvas').getContext('webgl2');
 if(!t){$('t4').textContent=W[window.SF_VI?'vi':'en'][4];$('bar').style.display='none';return}
 const x=t.getExtension('WEBGL_lose_context');if(x)x.loseContext();
 let gz;const src=$('wait').dataset.src;
 if(src==='data'){const b=atob($('prog').textContent);gz=new Uint8Array(b.length);for(let i=0;i<b.length;i++)gz[i]=b.charCodeAt(i);$('fill').style.width='100%'}
 else{const r=await got(src);const n=+r.headers.get('content-length')||8.6e6;const rd=r.body.getReader();const l=[];let g=0;for(;;){const {done,value}=await rd.read();if(done)break;l.push(value);g+=value.length;$('fill').style.width=Math.min(100,g/n*100)+'%'}
  gz=new Uint8Array(g);let o=0;for(const v of l){gz.set(v,o);o+=v.length}}
 // some servers unpack the file on the way
 let bytes=gz;
 if(gz[0]===0x1f&&gz[1]===0x8b)bytes=new Uint8Array(await new Response(new Blob([gz]).stream().pipeThrough(new DecompressionStream('gzip'))).arrayBuffer());
 const url=URL.createObjectURL(new Blob([bytes],{type:'application/wasm'}));
 load(url);
}
start().catch(e=>{console.error(e);$('t4').textContent=String(e)});
})();
