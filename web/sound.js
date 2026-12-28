// Sound on phones. It has to come before the game's own script, which opens the sound.
(function(){
const A=window.AudioContext||window.webkitAudioContext;if(!A)return;const all=[];let hush=null;
const touch=matchMedia('(pointer:coarse)').matches;
function New(o){const c=new A(o);all.push(c);
 if(touch)try{ // small speakers: a little louder and brighter, a limiter keeps the loud moments round
  const g=c.createGain(),h=c.createBiquadFilter(),l=c.createDynamicsCompressor();g.gain.value=1.7;h.type='highshelf';h.frequency.value=500;h.gain.value=4;
  l.threshold.value=-14;l.knee.value=12;l.ratio.value=10;l.attack.value=.004;l.release.value=.25;g.connect(h);h.connect(l);l.connect(c.destination);Object.defineProperty(c,'destination',{value:g})}catch(e){}
 return c}
New.prototype=A.prototype;window.AudioContext=New;if(window.webkitAudioContext)window.webkitAudioContext=New;
// the silent switch of an iPhone mutes web games; a game may ask to play like music does
function loud(){
 try{if(navigator.audioSession){if(navigator.audioSession.type!=='playback')navigator.audioSession.type='playback';return}}catch(e){}
 if(!(/iPhone|iPad|iPod/.test(navigator.userAgent)||(/Macintosh/.test(navigator.userAgent)&&navigator.maxTouchPoints>1)))return;
 if(!hush){const n=8000,b=new Uint8Array(44+n).fill(128),v=new DataView(b.buffer),w=(p,t)=>{for(let i=0;i<t.length;i++)b[p+i]=t.charCodeAt(i)};
  w(0,'RIFF');v.setUint32(4,36+n,true);w(8,'WAVEfmt ');v.setUint32(16,16,true);v.setUint16(20,1,true);v.setUint16(22,1,true);v.setUint32(24,8000,true);v.setUint32(28,8000,true);v.setUint16(32,1,true);v.setUint16(34,8,true);w(36,'data');v.setUint32(40,n,true);
  hush=document.createElement('audio');hush.setAttribute('playsinline','');hush.setAttribute('x-webkit-airplay','deny');hush.disableRemotePlayback=true;hush.loop=true;hush.src=URL.createObjectURL(new Blob([b],{type:'audio/wav'}))}
 if(hush.paused){const p=hush.play();if(p)p.catch(()=>{})}}
// phones open the sound only at the END of a touch, so it is asked for at every one of them until it runs
function wake(){loud();if(!document.hidden)for(const c of all)if(c.state!=='running'&&c.state!=='closed')c.resume().catch(()=>{})}
for(const e of ['touchend','pointerup','mousedown','keydown'])document.addEventListener(e,wake,true);
document.addEventListener('visibilitychange',()=>{for(const c of all)if(c.state!=='closed'){if(document.hidden)c.suspend();else c.resume().catch(()=>{})}if(document.hidden&&hush)hush.pause()});
window.SF_SOUND=all;
})();
