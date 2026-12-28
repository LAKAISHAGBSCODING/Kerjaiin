"""Buat ulang ikon aplikasi. Butuh: pip install cairocffi pillow"""
import cairocffi as c, io, math
from PIL import Image
def draw(s):
    f=c.ImageSurface(c.FORMAT_ARGB32,s,s); x=c.Context(f); x.scale(s/64,s/64)
    def rr(a,b,w,h,r):
        x.new_sub_path()
        for cx,cy,t in((a+w-r,b+r,-90),(a+w-r,b+h-r,0),(a+r,b+h-r,90),(a+r,b+r,180)): x.arc(cx,cy,r,math.radians(t),math.radians(t+90))
        x.close_path()
    g=c.LinearGradient(0,2,0,62); g.add_color_stop_rgb(0,.24,.62,1); g.add_color_stop_rgb(1,0,.40,.93)
    rr(2,2,60,60,14.5); x.set_source(g); x.fill()
    x.set_source_rgba(1,1,1,.42); rr(18,13,28,8,4); x.fill()
    x.set_source_rgb(1,1,1); rr(12,24.5,40,27,7.5); x.fill()
    x.set_source_rgb(0,.44,.96); x.set_line_width(4.6); x.set_line_cap(c.LINE_CAP_ROUND); x.set_line_join(c.LINE_JOIN_ROUND)
    x.move_to(24.5,38.5); x.line_to(30,44); x.line_to(40.5,32.5); x.stroke()
    b=io.BytesIO(); f.write_to_png(b); return Image.open(b).convert("RGBA")
draw(64).save("assets/icon64.png")
z=[16,20,24,32,40,48,64,128,256]; m=[draw(k) for k in z]; m[-1].save("assets/icon.ico",sizes=[(k,k) for k in z],append_images=m[:-1])
# Ikon untuk HP: warnanya sampai ke tepi, karena sudutnya dipotong sendiri oleh HP.
def phone(s):
    f=c.ImageSurface(c.FORMAT_ARGB32,s,s); x=c.Context(f); x.scale(s/64,s/64)
    g=c.LinearGradient(0,0,0,64); g.add_color_stop_rgb(0,.24,.62,1); g.add_color_stop_rgb(1,0,.40,.93); x.set_source(g); x.paint()
    b=io.BytesIO(); f.write_to_png(b); base=Image.open(b).convert("RGBA")
    k=round(s*.86); i=draw(k); p=(s-k)//2; out=base.copy(); out.alpha_composite(i,(p,p)); return out.convert("RGB")
for k in (180,192,512): phone(k).save(f"hp/web/ikon-{k}.png")
