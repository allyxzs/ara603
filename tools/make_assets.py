#!/usr/bin/env python3
"""Gera assets/print.png e assets/demo.gif (820x460) com PIL.

Cena: tubos pneumáticos de correio interno convergindo numa caixa
central; cápsula dourada viajando pelo tubo é o elemento animado.
Dados reais da demo (7 mensagens, 5 não lidas, 1 duplicada removida).
"""
import os

from PIL import Image, ImageDraw, ImageFont

RAIZ = os.path.join(os.path.dirname(__file__), "..")
L, A = 820, 460


def fonte(tamanho, negrito=False):
    nomes = ["DejaVuSansMono-Bold.ttf" if negrito else "DejaVuSansMono.ttf",
             "DejaVuSans-Bold.ttf" if negrito else "DejaVuSans.ttf"]
    for nome in nomes:
        caminho = "/usr/share/fonts/truetype/dejavu/" + nome
        if os.path.exists(caminho):
            return ImageFont.truetype(caminho, tamanho)
    return ImageFont.load_default()


BOCAS = [(70, 130, "email", "2"), (240, 108, "whatsapp", "1"),
         (410, 100, "telegram", "1"), (580, 108, "sms", "1"),
         (740, 130, "slack/chat", "2")]


def cena(t):
    """t em 0..1: posição da cápsula no tubo do telegram."""
    img = Image.new("RGB", (L, A), (232, 223, 202))
    dr = ImageDraw.Draw(img)
    for y in range(0, A, 46):
        dr.line([(0, y), (L, y)], fill=(226, 214, 186), width=2)
    # tubos convergindo
    for x, y, _, _ in BOCAS:
        dr.line([(x, y + 30), (410, 330)], fill=(143, 150, 160), width=20)
        dr.line([(x, y + 30), (410, 330)], fill=(199, 204, 212), width=6)
    # bocas dos tubos
    for x, y, nome, numero in BOCAS:
        dr.ellipse([x - 42, y - 42, x + 42, y + 42], fill=(61, 58, 51),
                   outline=(176, 141, 79), width=4)
        dr.text((x, y - 18), nome, font=fonte(13, True), fill=(244, 236, 217),
                anchor="ma")
        dr.text((x, y + 2), numero, font=fonte(22, True), fill=(244, 236, 217),
                anchor="ma")
    # cápsula viajando pelo tubo central
    cx = 410 + int(0 * t)
    cy = int(150 + 175 * t)
    dr.rounded_rectangle([cx - 20, cy - 10, cx + 20, cy + 10], 10,
                         fill=(217, 179, 108), outline=(110, 82, 31), width=3)
    dr.line([(cx, cy - 10), (cx, cy + 10)], fill=(110, 82, 31), width=3)
    # caixa central
    dr.rounded_rectangle([300, 326, 520, 404], 10, fill=(124, 79, 36),
                         outline=(93, 59, 24), width=4)
    dr.text((410, 340), "CAIXA ÚNICA", font=fonte(21, True), fill=(255, 248, 230),
            anchor="ma")
    dr.text((410, 368), "7 mensagens · 5 não lidas", font=fonte(15),
            fill=(255, 248, 230), anchor="ma")
    # título e placar
    dr.text((26, 20), "ARA 603 — Ponte de Mensagens", font=fonte(27, True),
            fill=(43, 43, 38))
    dr.text((26, 56), "1 duplicada removida · segredos mascarados (••••) · simulação local",
            font=fonte(15), fill=(106, 101, 88))
    dr.text((26, 426), "127.0.0.1:6030 · nada sai da máquina", font=fonte(14),
            fill=(106, 101, 88))
    return img


def main():
    os.makedirs(os.path.join(RAIZ, "assets"), exist_ok=True)
    cena(0.45).save(os.path.join(RAIZ, "assets", "print.png"))
    quadros = [cena(i / 11) for i in range(12)]
    quadros[0].save(os.path.join(RAIZ, "assets", "demo.gif"), save_all=True,
                    append_images=quadros[1:], duration=140, loop=0)
    print("print.png e demo.gif gerados (820x460, 12 quadros)")


if __name__ == "__main__":
    main()
