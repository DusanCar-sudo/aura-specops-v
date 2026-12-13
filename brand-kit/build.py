#!/usr/bin/env python3
"""Rebuild editable SVG compositions and PNG exports from the local source copies."""
from pathlib import Path
import base64, math, subprocess
from xml.sax.saxutils import escape
from PIL import Image

D=Path(__file__).resolve().parent
for name in ('source','icons','templates','exports'):(D/name).mkdir(exist_ok=True)
def uri(name):
 p=D/'source'/name
 return 'data:image/'+('png' if p.suffix=='.png' else 'webp')+';base64,'+base64.b64encode(p.read_bytes()).decode()
def tagimage(name,x,y,w,h,fit='xMidYMid slice',opacity=1):
 return f'<image x="{x}" y="{y}" width="{w}" height="{h}" opacity="{opacity}" preserveAspectRatio="{fit}" href="{uri(name)}"/>'
def root(w,h,body):return f'''<svg xmlns="http://www.w3.org/2000/svg" xmlns:xlink="http://www.w3.org/1999/xlink" width="{w}" height="{h}" viewBox="0 0 {w} {h}"><defs><linearGradient id="shade"><stop stop-color="#070b10" stop-opacity=".98"/><stop offset=".5" stop-color="#070b10" stop-opacity=".84"/><stop offset="1" stop-color="#070b10" stop-opacity=".12"/></linearGradient><linearGradient id="fade" x2="0" y2="1"><stop stop-color="#070b10" stop-opacity=".05"/><stop offset="1" stop-color="#070b10" stop-opacity=".95"/></linearGradient><clipPath id="round"><circle cx="512" cy="512" r="490"/></clipPath></defs>{body}</svg>'''
def write(path,svg,png=None):
 (D/path).write_text(svg)
 if png: subprocess.run(['rsvg-convert','-o',str(D/png),str(D/path)],check=True)
def ribbon():
 # Exact geometry from Ghost Relay src/scene.js ribbon(t), at t=0; coordinates mapped to runner canvas.
 pieces=[]
 for length,phase,offset,width,col,edge in [(475,.6,-29,20,'#5f101b','#9f1f24'),(417,.3,-45,32,'#c31720','#fe3928'),(352,0,-36,9,'#821624','#9e1817'),(363,1,8,8,'#570b19','#af141b')]:
  hi=[];lo=[]
  for i in range(101):
   k=i/100; x=k*length+22; y=94+offset*k+(math.sin(k*7.6+phase)*27+math.sin(k*14.3)*8)*k**.68; wd=width*(1-k**2.3)*(.92+.16*math.sin(k*12)); hi.append((x,y));lo.append((x,y+wd))
  pts=' '.join(f'{x:.2f},{y:.2f}' for x,y in hi+lo[::-1]); pieces.append(f'<polygon points="{pts}" fill="{col}" stroke="{edge}" stroke-width="1.7"/>')
 return ''.join(pieces)
# Scene coordinates match source draw(): runner 1285,224; silk 1509,253.
figure=f'<g transform="translate(224 29)">{ribbon()}</g>'+tagimage('runner.webp',0,0,620,760,'none')
write('icons/ren-scarf.svg',root(800,760,figure),'icons/ren-scarf.png')
# True transparent mark and the original app mark.
mark=(D/'source'/'mark.svg').read_text(); (D/'icons'/'zeroframe-mark.svg').write_text(mark)
subprocess.run(['rsvg-convert','-w','1024','-h','1024','-o',str(D/'icons/zeroframe-mark-1024.png'),str(D/'icons/zeroframe-mark.svg')],check=True)
# Circular social avatar: preserve Ghost Relay artwork; ZEROFRAME logo is the actual mark.
avatar=f'<circle cx="512" cy="512" r="490" fill="#101820" stroke="#ff3545" stroke-width="12"/><g clip-path="url(#round)">{tagimage("sky.webp",0,0,1024,1024)}<rect width="1024" height="1024" fill="#090c12" opacity=".43"/><g transform="translate(150 105) scale(1)">{figure}</g></g><circle cx="512" cy="512" r="490" fill="none" stroke="#ff3545" stroke-width="12"/><image x="660" y="660" width="200" height="200" href="{uri("mark.png")}"/>'
write('icons/avatar-ren.svg',root(1024,1024,avatar),'icons/avatar-ren-1024.png')
for size in (512,256):
 Image.open(D/'icons/avatar-ren-1024.png').resize((size,size),Image.Resampling.LANCZOS).save(D/f'icons/avatar-ren-{size}.png')
 Image.open(D/'icons/zeroframe-mark-1024.png').resize((size,size),Image.Resampling.LANCZOS).save(D/f'icons/zeroframe-mark-{size}.png')
# Actual editable text and artwork layers; no external links.
def text(x,y,s,size,fill='#f6f2ef',weight=700,family='Roboto Condensed, DejaVu Sans, sans-serif',extra=''):
 return f'<text x="{x}" y="{y}" fill="{fill}" font-family="{family}" font-size="{size}" font-weight="{weight}" {extra}>{escape(s)}</text>'
def header(w):
 return tagimage('mark.png',64,52,70,70,'xMidYMid meet')+text(150,95,'ZEROFRAME',34)+text(w-64,92,'GAME DEV  /  AI',20,'#ff4553',600,'JetBrains Mono, monospace','text-anchor="end"')+f'<path d="M64 145H{w-64}" stroke="#f13c49" stroke-opacity=".75" stroke-width="2"/>'
def footer(w,y):return f'<path d="M64 {y-42}H{w-64}" stroke="#f1f2f2" stroke-opacity=".28"/>'+text(64,y,'AURA SPECOPS V  /  GAME DEV EDITION',18,'#dee1e2',500,'JetBrains Mono, monospace')+text(w-64,y,'ZEROFRAME',18,'#ff4553',700,'JetBrains Mono, monospace','text-anchor="end"')
# Editorial announcement, 1:1.
bg=tagimage('sky.webp',0,0,1080,1080)+ '<rect width="1080" height="1080" fill="url(#shade)"/>'
body=bg+f'<g transform="translate(545 236) scale(.95)">{figure}</g>'+header(1080)+text(70,288,'A WORKSPACE FOR',25,'#ff4553',700,'JetBrains Mono, monospace')+text(64,404,'GAME DEV',108)+text(64,506,'IN MOTION.',108)+text(69,583,'Chat, editor, terminal and',27,'#e5e7e8',400,'DejaVu Sans, sans-serif')+text(69,625,'game development workflows.',27,'#e5e7e8',400,'DejaVu Sans, sans-serif')+footer(1080,1010)
write('templates/social-square.svg',root(1080,1080,body),'exports/social-square.png')
# Wide title card for a video opener / thumbnail.
bg=tagimage('sky.webp',0,0,1920,1080)+'<rect width="1920" height="1080" fill="url(#shade)"/>'
body=bg+f'<g transform="translate(1090 130) scale(1.15)">{figure}</g>'+header(1920)+text(72,342,'ZEROFRAME',148)+text(78,414,'GAME DEV EDITION',34,'#ff4553',700,'JetBrains Mono, monospace')+text(78,520,'Build your next world.',49)+text(80,590,'Chat  /  Editor  /  Terminal  /  Workflows',25,'#e5e7e8',500,'JetBrains Mono, monospace')+footer(1920,1010)
write('templates/video-title-16x9.svg',root(1920,1080,body),'exports/video-title-16x9.png')
# Vertical end card with upper/lower UI-safe padding; large figure and compact caption.
bg=tagimage('sky.webp',0,0,1080,1920)+'<rect width="1080" height="1920" fill="url(#fade)"/><rect width="1080" height="1920" fill="#070b10" opacity=".3"/>'
body=bg+f'<g transform="translate(200 375) scale(1.08)">{figure}</g>'+header(1080)+text(64,320,'ZEROFRAME',116)+text(70,1510,'GAME DEV',96)+text(70,1620,'IN MOTION.',96)+text(70,1690,'A workspace for game development.',25,'#e5e7e8',500,'DejaVu Sans, sans-serif')+footer(1080,1800)
write('templates/vertical-endcard-9x16.svg',root(1080,1920,body),'exports/vertical-endcard-9x16.png')
# Transparent clip overlay for existing footage; safe positioning for 1080p.
body=f'<rect x="72" y="812" width="835" height="182" fill="#080b10" fill-opacity=".91"/><rect x="72" y="812" width="9" height="182" fill="#ff3545"/>'+tagimage('mark.png',110,850,105,105,'xMidYMid meet')+text(243,886,'ZEROFRAME',51)+text(244,940,'GAME DEV EDITION',23,'#ff4553',600,'JetBrains Mono, monospace')
write('templates/lower-third-16x9.svg',root(1920,1080,body),'exports/lower-third-16x9.png')
print('Build complete')
