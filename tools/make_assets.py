"""Gera assets/print.png e assets/demo.gif (820x460) com PIL.

Cena: a máquina de escrever da UI — folha no rolo com a cena da demo,
fileiras de teclas redondas e uma tecla afundando no GIF.
"""
from pathlib import Path

from PIL import Image, ImageDraw, ImageFont

RAIZ = Path(__file__).resolve().parents[1]
LARG, ALT = 820, 460


def fonte(tamanho, negrito=False):
    nomes = ["/usr/share/fonts/truetype/dejavu/DejaVuSansMono-Bold.ttf" if negrito
             else "/usr/share/fonts/truetype/dejavu/DejaVuSansMono.ttf",
             "/usr/share/fonts/truetype/dejavu/DejaVuSans.ttf"]
    for nome in nomes:
        try:
            return ImageFont.truetype(nome, tamanho)
        except OSError:
            continue
    return ImageFont.load_default()


LINHAS = ["Marina abriu a janela da estação e",
          "respirou o ar frio da manhã. O trem",
          "de Tomás atrasaria de novo...",
          "",
          "— Você também espera o trem das sete?",
          "— Espero o trem e espero uma resposta."]


def cena(tecla_ativa=None, letras=999):
    img = Image.new("RGB", (LARG, ALT), (58, 51, 42))
    d = ImageDraw.Draw(img)
    d.text((36, 20), "ARA 536 — Escrita Criativa", font=fonte(28, True), fill=(243, 234, 216))
    d.text((36, 56), "134 palavras · legibilidade 81,19 · diálogo 50% · Marina ×5",
           font=fonte(16), fill=(203, 191, 165))
    # corpo da máquina
    d.rounded_rectangle([70, 210, 750, 438], 22, fill=(51, 49, 44), outline=(25, 25, 25), width=3)
    # rolo
    d.rounded_rectangle([130, 196, 690, 226], 15, fill=(34, 34, 34))
    d.ellipse([92, 188, 138, 234], fill=(70, 70, 70), outline=(25, 25, 25), width=3)
    d.ellipse([682, 188, 728, 234], fill=(70, 70, 70), outline=(25, 25, 25), width=3)
    # folha
    d.rectangle([170, 92, 650, 300], fill=(247, 240, 221), outline=(179, 165, 130), width=2)
    texto = "\n".join(LINHAS)[:letras]
    for i, linha in enumerate(texto.split("\n")):
        d.text((196, 116 + i * 26), linha, font=fonte(16), fill=(43, 38, 32))
    # teclas
    fileiras = ["QWERTYUIOP", "ASDFGHJKLÇ", "ZXCVBNM"]
    for f, linha in enumerate(fileiras):
        largura = len(linha) * 52
        x0 = (LARG - largura) // 2 + 26
        y = 322 + f * 40
        for j, letra in enumerate(linha):
            cx, cy = x0 + j * 52, y
            afunda = 4 if tecla_ativa == letra else 0
            d.ellipse([cx - 20, cy - 17 + afunda, cx + 20, cy + 17 + afunda],
                      fill=(207, 195, 166) if not afunda else (140, 47, 57),
                      outline=(25, 25, 25), width=3)
            d.text((cx - 6, cy - 9 + afunda), letra, font=fonte(15, True),
                   fill=(43, 38, 32) if not afunda else (247, 240, 221))
    return img


def main():
    assets = RAIZ / "assets"
    assets.mkdir(exist_ok=True)
    cena().save(assets / "print.png")
    teclas = "MARINATREMOS"
    total = len("\n".join(LINHAS))
    quadros = []
    for passo in range(12):
        letras = int(total * (passo + 1) / 12)
        quadros.append(cena(tecla_ativa=teclas[passo], letras=letras))
    quadros[0].save(assets / "demo.gif", save_all=True,
                    append_images=quadros[1:], duration=150, loop=0)
    print("assets gerados: print.png, demo.gif (12 quadros)")


if __name__ == "__main__":
    main()
