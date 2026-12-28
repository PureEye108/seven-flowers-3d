# Makes the web files: page + packed program, and one single file for a double click
import gzip,base64,sys,os,subprocess
wasm=open(sys.argv[1],'rb').read(); out=sys.argv[2]; name=sys.argv[3]; test='test' in sys.argv[4:]
os.makedirs(out,exist_ok=True)
js=open('web/mq_js_bundle.js').read()
old="var n=canvas.getBoundingClientRect(),s=(e-n.left)*dpi_scale(),o=(t-n.top)*dpi_scale();return{x:s,y:o}"
assert old in js
# the picture may lie on its side ("my screen does not turn")
js=js.replace(old,"var n=canvas.getBoundingClientRect(),s,o;if(window.SF_SIDE){s=(t-n.top)*dpi_scale();o=(n.right-e)*dpi_scale()}else{s=(e-n.left)*dpi_scale();o=(t-n.top)*dpi_scale()}return{x:s,y:o}")
js=open('web/sound.js').read()+';var sf_ok=1;'+js  # the bundle uses undeclared names
glue=open('web/glue.js').read().replace('@KEY@','sf3d_test' if test else 'sf3d')
page=open('web/page.html').read().replace('@TITLE@','The Valley of Seven Flowers'+(' · test' if test else '')).replace('@ROBOTS@','<meta name="robots" content="noindex,nofollow">' if test else '')
gz=gzip.compress(wasm,9)
site='site' in sys.argv[4:]
if site:
    # the page on pureeye.art: description, picture, own icon, and kept on the device for playing without internet
    V=os.environ.get('SITE_VERSION','1.0'); U='https://pureeye.art/games/seven-flowers-3d'
    T='The Valley of Seven Flowers 3D · Thung Lũng Bảy Bông Hoa 3D'
    D='A quiet 3D picture book. Walk through seven painted lands, help people who are always busy, and sit down when your head is full. In English and Vietnamese. Free.'
    m='' if test else f'<meta name="description" content="{D}"><link rel="canonical" href="{U}"><meta property="og:type" content="website"><meta property="og:url" content="{U}"><meta property="og:title" content="{T}"><meta property="og:description" content="{D}"><meta property="og:image" content="https://pureeye.art/games/img/flower3d.jpg"><meta property="og:image:width" content="1200"><meta property="og:image:height" content="750"><meta name="twitter:card" content="summary_large_image"><link rel="manifest" href="flower3d.json">'
    page=page.replace('</title>',(' · TEST' if test else '')+'</title>'+m+'<link rel="icon" href="img/flower-192.png"><link rel="apple-touch-icon" href="img/flower-180.png"><meta name="apple-mobile-web-app-title" content="Flowers 3D"><meta name="apple-mobile-web-app-status-bar-style" content="black-translucent">',1)
    if not test: page=page.replace('The Valley of Seven Flowers · TEST</title>','</title>').replace('<title>The Valley of Seven Flowers</title>','<title>'+T+'</title>')
    glue=glue.replace('start().catch',f"window.SF_KEEP='sf3d-{V}';start().catch",1)
def write(p,s): open(os.path.join(out,p),'w',encoding='utf-8').write(s)
if 'single' in sys.argv[4:]:
    write(name+'.html',page.replace('@JS@',js+';\n'+glue).replace('@SRC@','data').replace('@DATA@','<script id="prog" type="application/octet-stream;base64">'+base64.b64encode(gz).decode()+'</script>'))
else:
    open(os.path.join(out,name+'.bin'),'wb').write(gz)
    write(name+'.html',page.replace('@JS@',js+';\n'+glue).replace('@SRC@',name+'.bin'+('?v='+V if site else '')).replace('@DATA@',''))
print(out,name,len(gz)//1024,'KB packed')
