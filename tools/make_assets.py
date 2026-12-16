#!/usr/bin/env python3
"""Print e GIF da balança do ARA 987 (PIL, offline, determinístico)."""
import math, os
from PIL import Image, ImageDraw, ImageFont

RAIZ = os.path.join(os.path.dirname(__file__), "..")
ASSETS = os.path.join(RAIZ, "assets")
os.makedirs(ASSETS, exist_ok=True)

def fonte(tam, negrito=False):
    nomes = ["DejaVuSerif-Bold.ttf" if negrito else "DejaVuSerif.ttf",
             "DejaVuSans-Bold.ttf" if negrito else "DejaVuSans.ttf"]
    for base in ["/usr/share/fonts/truetype/dejavu/", "/usr/share/fonts/"]:
        for n in nomes:
            try:
                return ImageFont.truetype(base + n, tam)
            except OSError:
                pass
    return ImageFont.load_default()

def cena(angulo_deg):
    img = Image.new("RGB", (960, 600), (233, 225, 204))
    d = ImageDraw.Draw(img)
    for x in range(0, 960, 92):  # colunas do tribunal
        d.rectangle([x, 0, x + 46, 600], fill=(226, 215, 186))
    d.rectangle([70, 60, 890, 545], fill=(247, 241, 222), outline=(138, 109, 47), width=4)
    d.text((480, 92), "JUSTIÇA ALGORÍTMICA", font=fonte(34, True), fill=(43, 36, 24), anchor="mm")
    d.text((480, 126), "ARA 987 · simulação com dados fictícios", font=fonte(18), fill=(107, 93, 67), anchor="mm")
    cx, cy, meio = 480, 205, 300
    a = math.radians(angulo_deg)
    # pilar e base
    d.rectangle([cx - 9, cy, cx + 9, 470], fill=(138, 109, 47))
    d.rectangle([cx - 95, 470, cx + 95, 492], fill=(61, 50, 32))
    d.ellipse([cx - 20, cy - 42, cx + 20, cy - 2], fill=(201, 162, 39), outline=(61, 50, 32), width=3)
    pontas = []
    for sinal, rotulos in [(-1, [("75%", (93, 74, 122)), ("70%", (47, 109, 90))]),
                           (1, [("50%", (163, 51, 39))])]:
        px, py = cx + sinal * meio * math.cos(a), cy + sinal * meio * math.sin(a) * sinal * -1
        # esquerda desce quando angulo>0 (prato mais pesado)
        py = cy - sinal * meio * math.sin(a)
        pontas.append((px, py))
        d.line([cx - meio * math.cos(a), cy + meio * math.sin(a),
                cx + meio * math.cos(a), cy - meio * math.sin(a)], fill=(61, 50, 32), width=9)
        topo = py + 105
        d.line([px, py, px - 62, topo], fill=(61, 50, 32), width=3)
        d.line([px, py, px + 62, topo], fill=(61, 50, 32), width=3)
        d.pieslice([px - 78, topo - 42, px + 78, topo + 42], 0, 180,
                   fill=(201, 162, 39), outline=(61, 50, 32), width=3)
        x = px - 44
        for texto, cor in rotulos:
            d.rectangle([x, topo - 46, x + 42, topo - 6], fill=cor)
            d.text((x + 21, topo - 26), texto, font=fonte(15, True), fill=(255, 255, 255), anchor="mm")
            x += 48
        d.text((px, topo + 62), "Alfa · Gama" if sinal < 0 else "Beta",
               font=fonte(19, True), fill=(43, 36, 24), anchor="mm")
    d.text((480, 522), "razão de disparidade 0,667 — abaixo dos quatro quintos (0,800)",
           font=fonte(18), fill=(163, 51, 39), anchor="mm")
    return img

cena(5.3).save(os.path.join(ASSETS, "print.png"))
quadros = [cena(5.3 * math.sin(i / 11 * math.pi)) for i in range(12)]
quadros[0].save(os.path.join(ASSETS, "demo.gif"), save_all=True,
                append_images=quadros[1:], duration=140, loop=0)
print("assets: print.png e demo.gif escritos")
