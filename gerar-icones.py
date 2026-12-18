# Gera os icones do app (PNG + ICO) no runner, a partir das cores da logo.
# Os binarios nao vao no push de texto; este script os recria no build.
from PIL import Image, ImageDraw
import os
os.makedirs("src-tauri/icons", exist_ok=True)
def lerp(a,b,t): return tuple(int(a[i]+(b[i]-a[i])*t) for i in range(3))
def make(size):
    img=Image.new("RGBA",(size,size),(0,0,0,0)); d=ImageDraw.Draw(img)
    c1,c2=(254,0,160),(254,94,0)
    for y in range(size):
        d.line([(0,y),(size,y)],fill=lerp(c1,c2,y/max(size-1,1))+(255,))
    mask=Image.new("L",(size,size),0); ImageDraw.Draw(mask).rounded_rectangle([0,0,size-1,size-1],radius=size//5,fill=255)
    img.putalpha(mask); d=ImageDraw.Draw(img)
    m=size*0.18; d.ellipse([m,size*0.30,size-m,size*0.70],outline=(255,255,255,255),width=max(2,size//28))
    r=size*0.13; cx=cy=size/2; d.ellipse([cx-r,cy-r,cx+r,cy+r],fill=(255,255,255,255))
    return img
base=make(512); base.save("src-tauri/icons/icon.png")
for s,name in [(32,"32x32.png"),(128,"128x128.png"),(256,"128x128@2x.png")]:
    base.resize((s,s),Image.LANCZOS).save(f"src-tauri/icons/{name}")
base.save("src-tauri/icons/icon.ico",sizes=[(16,16),(32,32),(48,48),(64,64),(128,128),(256,256)])
print("icones gerados")
