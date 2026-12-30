"""Buat ulang hp/web/ikon.js dan huruf Inter untuk HP, dari sumber yang sama dengan aplikasi laptop.
Butuh: pip install fonttools brotli. Pakai: python3 alat/ikon_hp.py <folder crate egui-phosphor>"""
import json, re, subprocess, sys
from fontTools.ttLib import TTFont
from fontTools.pens.svgPathPen import SVGPathPen
from fontTools.pens.transformPen import TransformPen
crate = sys.argv[1]
ISI = dict(hari="SUN", tugas="CHECK_CIRCLE", rutin="REPEAT", menu="SQUARES_FOUR", catatan="TRAY", obrolan="CHAT_CIRCLE_DOTS", tabel="TABLE", bendera="FLAG", jam="HOURGLASS_MEDIUM", papan="KANBAN", lampu="LIGHTBULB", kirim="CALENDAR_DOTS", orang="USER_CIRCLE", gerigi="GEAR_SIX", timer="TIMER", video="VIDEO_CAMERA", mata="EYE", grafik="CHART_BAR", bintang="STAR", hati="HEART", komentar="CHAT_CIRCLE", petir="LIGHTNING", ig="INSTAGRAM_LOGO", tt="TIKTOK_LOGO", yt="YOUTUBE_LOGO")
GARIS = dict(cek="CHECK", tambah="PLUS", kiri="CARET_LEFT", kanan="CARET_RIGHT", pensil="PENCIL_SIMPLE", salin="COPY", putar="PLAY", jeda="PAUSE")
out = {}
for names, var, font in [(ISI, "fill", "Phosphor-Fill.ttf"), (GARIS, "regular", "Phosphor.ttf")]:
    table = dict(re.findall(r'pub const (\w+): &str = "\\u\{(\w+)\}"', open(f"{crate}/src/variants/{var}.rs").read()))
    f = TTFont(f"{crate}/res/{font}"); gs, cmap = f.getGlyphSet(), f.getBestCmap(); k = 256 / f["head"].unitsPerEm; up = f["hhea"].ascent * k
    for n, name in names.items():
        p = SVGPathPen(gs, ntos=lambda v: f"{v:.1f}".rstrip("0").rstrip(".")); gs[cmap[int(table[name], 16)]].draw(TransformPen(p, (k, 0, 0, -k, 0, up))); out[n] = p.getCommands()
open("hp/web/ikon.js", "w").write("// Dibuat oleh alat/ikon_hp.py. Ikon Phosphor (MIT), sama dengan di laptop.\nexport const IKON = " + json.dumps(out, indent=0) + ";\n")
for src, dst in [("medium", "inter-500"), ("bold", "inter-700")]:
    subprocess.run(["pyftsubset", f"assets/{src}.ttf", "--unicodes=U+0020-017F,U+2010-2026,U+2030,U+20AC,U+2190-2193,U+25B8,U+25BE,U+2605", "--layout-features=*", "--flavor=woff2", f"--output-file=hp/web/{dst}.woff2"], check=True)
