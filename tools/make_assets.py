"""Gera print.png e demo.gif do ARA 226 com PIL (verde escuro + lima)."""
import os
from PIL import Image, ImageDraw, ImageFont
RAIZ = os.path.join(os.path.dirname(os.path.abspath(__file__)), "..")
def fonte(t):
    for p in ("/usr/share/fonts/truetype/dejavu/DejaVuSans-Bold.ttf",
              "/usr/share/fonts/truetype/dejavu/DejaVuSans.ttf"):
        if os.path.exists(p): return ImageFont.truetype(p, t)
    return ImageFont.load_default()
def cena(larg, alt, passo=0):
    img = Image.new("RGB", (larg, alt), (7, 26, 13)); d = ImageDraw.Draw(img)
    for i in range(alt):
        d.line([(0, i), (larg, i)], fill=(7 + i * 10 // alt, 26 + i * 40 // alt, 13 + i * 12 // alt))
    d.rounded_rectangle([36, 28, 336, 64], 18, outline=(163, 230, 53), width=2)
    d.text((52, 38), "ARA 226 · 127.0.0.1:2260", font=fonte(17), fill=(217, 249, 157))
    d.text((36, 82), "Cuidadores em Rede", font=fonte(44), fill=(236, 252, 203))
    d.text((38, 138), "Quem cuida também precisa de respiro", font=fonte(22), fill=(190, 242, 100))
    pessoas = [("Marina · filha", "3.5h", 25), ("Paulo · filho", "8.0h", 100),
               ("Cleusa · vizinha", "2.0h", 40), ("Enf. Rita", "2.0h", 33)]
    x = 36; cw = (larg - 72 - 42) // 4
    cx, cy = larg // 2, 232
    for i, (nome, horas, uso) in enumerate(pessoas):
        nx = x + cw // 2
        d.line([(cx, cy), (nx, 300)], fill=(101, 163, 13), width=3)
    d.ellipse([cx - 52, cy - 30, cx + 52, cy + 30], fill=(20, 83, 45), outline=(163, 230, 53), width=3)
    d.text((cx - 34, cy - 12), "Rosa", font=fonte(22), fill=(236, 252, 203))
    for i, (nome, horas, uso) in enumerate(pessoas):
        cor = (163, 230, 53) if i == passo % 4 else (63, 98, 18)
        d.rounded_rectangle([x, 300, x + cw, 470], 20, fill=(20, 40, 14), outline=cor, width=3 if i == passo % 4 else 1)
        d.text((x + 16, 318), nome, font=fonte(17), fill=(236, 252, 203))
        d.text((x + 16, 352), horas, font=fonte(40), fill=(163, 230, 53))
        d.rounded_rectangle([x + 16, 420, x + cw - 16, 434], 7, fill=(26, 46, 18))
        d.rounded_rectangle([x + 16, 420, x + 16 + (cw - 32) * uso // 100, 434], 7, fill=(163, 230, 53))
        x += cw + 14
    d.rounded_rectangle([36, 510, larg - 36, alt - 36], 20, fill=(20, 40, 14), outline=(63, 98, 18))
    d.text((60, 532), "Escala da semana · teto de horas respeitado · alertas de sobrecarga", font=fonte(20), fill=(217, 249, 157))
    d.text((60, 574), "seg 08:00 medicação → Marina   qua 14:00 consulta → Paulo   qui 10:00 curativo → Rita", font=fonte(18), fill=(236, 252, 203))
    return img
os.makedirs(os.path.join(RAIZ, "assets"), exist_ok=True)
cena(1200, 750).save(os.path.join(RAIZ, "assets", "print.png"))
quadros = [cena(880, 560, passo=i) for i in range(12)]
quadros[0].save(os.path.join(RAIZ, "assets", "demo.gif"), save_all=True,
                append_images=quadros[1:], duration=420, loop=0)
print("assets gerados")
