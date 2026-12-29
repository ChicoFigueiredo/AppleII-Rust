#!/usr/bin/env python3
"""Desenha a placa-mãe e as placas da tela Máquinas: grava os SVG de assets/ui/boards/.

Desenho próprio do apple2-rust (GPL-2.0-or-later), feito de medidas e não de fotos: cada
unidade vale um centésimo de polegada. Os SVG gravados são o que o programa embute; para mudar
um desenho, mude este arquivo e rode `python3 tools/placas/desenhar.py`. Regras e lista em
assets/ui/boards/README.md.
"""
import os
import sys

# Cores do tema escuro. As quatro primeiras mudam no tema claro (boards.rs troca o texto).
PCB = "#24402F"  # placa-mãe: accent_soft
CARD = "#39764F"  # placa encaixada: accent_soft com 35% de accent
SILK = "#EDE6D8"  # serigrafia e trilhas: text
EDGE = "#857B6C"  # contorno: border_strong
# Fixas nos dois temas, como as teclas e as lâmpadas.
CHIP = "#15120F"  # lamp_bezel
RIM = "#7A6959"  # key_edge
LEGEND = "#F4EEE2"  # key_legend
PIN = "#C9BBA9"  # key_legend_dim
GOLD = "#F2B544"  # lamp_amber
RED = "#FF6B5E"  # lamp_red
GREY = "#6E655A"  # lamp_off
SLOT = "#3A2E27"  # key
LED = "#5FD98A"  # lamp_green

# Letras de um traço só, numa grade de 4 x 6.
_O = [(1, 0), (3, 0), (4, 1), (4, 5), (3, 6), (1, 6), (0, 5), (0, 1), (1, 0)]
_P = [(0, 6), (0, 0), (3, 0), (4, 1), (4, 2), (3, 3), (0, 3)]
GLYPHS = {
    "A": [[(0, 6), (0, 2), (2, 0), (4, 2), (4, 6)], [(0, 4), (4, 4)]],
    "B": [[(0, 3), (3, 3), (4, 4), (4, 5), (3, 6), (0, 6), (0, 0), (3, 0), (4, 1), (4, 2), (3, 3)]],
    "C": [[(4, 1), (3, 0), (1, 0), (0, 1), (0, 5), (1, 6), (3, 6), (4, 5)]],
    "D": [[(0, 0), (0, 6), (2, 6), (4, 4), (4, 2), (2, 0), (0, 0)]],
    "E": [[(4, 0), (0, 0), (0, 6), (4, 6)], [(0, 3), (3, 3)]],
    "F": [[(4, 0), (0, 0), (0, 6)], [(0, 3), (3, 3)]],
    "G": [[(4, 1), (3, 0), (1, 0), (0, 1), (0, 5), (1, 6), (3, 6), (4, 5), (4, 3), (2, 3)]],
    "H": [[(0, 0), (0, 6)], [(4, 0), (4, 6)], [(0, 3), (4, 3)]],
    "I": [[(1, 0), (3, 0)], [(2, 0), (2, 6)], [(1, 6), (3, 6)]],
    "J": [[(4, 0), (4, 5), (3, 6), (1, 6), (0, 5)]],
    "K": [[(0, 0), (0, 6)], [(4, 0), (0, 3), (4, 6)]],
    "L": [[(0, 0), (0, 6), (4, 6)]],
    "M": [[(0, 6), (0, 0), (2, 3), (4, 0), (4, 6)]],
    "N": [[(0, 6), (0, 0), (4, 6), (4, 0)]],
    "O": [_O],
    "P": [_P],
    "Q": [_O, [(2, 4), (4, 6)]],
    "R": [_P, [(2, 3), (4, 6)]],
    "S": [[(4, 1), (3, 0), (1, 0), (0, 1), (0, 2), (1, 3), (3, 3), (4, 4), (4, 5), (3, 6), (1, 6), (0, 5)]],
    "T": [[(0, 0), (4, 0)], [(2, 0), (2, 6)]],
    "U": [[(0, 0), (0, 5), (1, 6), (3, 6), (4, 5), (4, 0)]],
    "V": [[(0, 0), (2, 6), (4, 0)]],
    "W": [[(0, 0), (1, 6), (2, 3), (3, 6), (4, 0)]],
    "X": [[(0, 0), (4, 6)], [(4, 0), (0, 6)]],
    "Y": [[(0, 0), (2, 3), (4, 0)], [(2, 3), (2, 6)]],
    "Z": [[(0, 0), (4, 0), (0, 6), (4, 6)]],
    "0": [_O, [(1, 5), (3, 1)]],
    "1": [[(1, 1), (2, 0), (2, 6)], [(1, 6), (3, 6)]],
    "2": [[(0, 1), (1, 0), (3, 0), (4, 1), (4, 2), (0, 6), (4, 6)]],
    "3": [[(0, 1), (1, 0), (3, 0), (4, 1), (4, 2), (3, 3), (1, 3)], [(3, 3), (4, 4), (4, 5), (3, 6), (1, 6), (0, 5)]],
    "4": [[(3, 6), (3, 0), (0, 4), (4, 4)]],
    "5": [[(4, 0), (0, 0), (0, 3), (3, 3), (4, 4), (4, 5), (3, 6), (1, 6), (0, 5)]],
    "6": [[(4, 1), (3, 0), (1, 0), (0, 1), (0, 5), (1, 6), (3, 6), (4, 5), (4, 4), (3, 3), (0, 3)]],
    "7": [[(0, 0), (4, 0), (1, 6)]],
    "8": [[(1, 3), (0, 2), (0, 1), (1, 0), (3, 0), (4, 1), (4, 2), (3, 3), (1, 3), (0, 4), (0, 5), (1, 6), (3, 6), (4, 5), (4, 4), (3, 3)]],
    "9": [[(0, 5), (1, 6), (3, 6), (4, 5), (4, 1), (3, 0), (1, 0), (0, 1), (0, 2), (1, 3), (4, 3)]],
    "-": [[(1, 3), (3, 3)]],
    "/": [[(0, 6), (4, 0)]],
    ".": [[(2, 5.4), (2, 6)]],
    "+": [[(0, 3), (4, 3)], [(2, 1), (2, 5)]],
    "]": [[(1, 0), (3, 0), (3, 6), (1, 6)]],
    "[": [[(3, 0), (1, 0), (1, 6), (3, 6)]],
    "?": [[(0, 1), (1, 0), (3, 0), (4, 1), (4, 2), (2, 3.5), (2, 4.4)], [(2, 5.6), (2, 6)]],
    " ": [],
}


def n(v):
    """Número curto: até uma casa."""
    s = f"{v:.1f}"
    return s[:-2] if s.endswith(".0") else s


# Camadas, de baixo para cima; cada uma vira um <path> só.
LAYERS = [
    ("trace", f'fill="none" stroke="{SILK}" stroke-opacity=".13" stroke-width="3"'),
    ("outline", f'fill="none" stroke="{SILK}" stroke-opacity=".6" stroke-width="2.5"'),
    ("pin", f'fill="none" stroke="{PIN}" stroke-width="6" stroke-dasharray="4 6"'),
    ("socket", f'fill="{SLOT}" stroke="{RIM}" stroke-width="1.5"'),
    ("body", f'fill="{CHIP}" stroke="{RIM}" stroke-width="1.5"'),
    ("notch", f'fill="{RIM}"'),
    ("metal", f'fill="{PIN}" stroke="{GREY}" stroke-width="1.5"'),
    ("grey", f'fill="{GREY}"'),
    ("gold", f'fill="{GOLD}"'),
    ("red", f'fill="{RED}"'),
    ("led", f'fill="{LED}"'),
    ("dark", f'fill="{CHIP}"'),
    ("white", f'fill="{LEGEND}"'),
]


def box(x, y, w, h):
    return f"M{n(x)} {n(y)}h{n(w)}v{n(h)}h{n(-w)}z"


def disc(cx, cy, r):
    return f"M{n(cx - r)} {n(cy)}a{n(r)} {n(r)} 0 1 0 {n(2 * r)} 0a{n(r)} {n(r)} 0 1 0 {n(-2 * r)} 0z"


class Art:
    def __init__(self, w, h):
        self.w, self.h = w, h
        self.base = []  # a placa, embaixo de tudo
        self.d = {name: [] for name, _ in LAYERS}
        self.dashes = []  # contatos: (cor, largura, traço, d)
        self.texts = {}  # (cor, espessura) -> d
        self.top = []  # por cima das camadas, antes das letras

    def add(self, layer, d):
        self.d[layer].append(d)

    def rect(self, layer, x, y, w, h):
        self.add(layer, box(x, y, w, h))

    def circle(self, layer, cx, cy, r):
        self.add(layer, disc(cx, cy, r))

    def line(self, layer, x1, y1, x2, y2):
        self.add(layer, f"M{n(x1)} {n(y1)}L{n(x2)} {n(y2)}")

    def dash(self, color, width, pattern, x1, y1, x2, y2):
        self.dashes.append((color, width, pattern, f"M{n(x1)} {n(y1)}L{n(x2)} {n(y2)}"))

    def text(self, x, y, s, h, color=SILK, rot=0, anchor="m"):
        """`s` com altura `h`, centrado em (x, y); `rot` 0 ou -90 (lê de baixo para cima)."""
        k = h / 6
        width = (6 * len(s) - 2) * k
        start = {"m": -width / 2, "l": 0, "r": -width}[anchor]
        out = []
        for i, ch in enumerate(s.upper()):
            for stroke in GLYPHS[ch]:
                pts = []
                for gx, gy in stroke:
                    u, v = start + (i * 6 + gx) * k, (gy - 3) * k
                    if rot:
                        u, v = v, -u
                    pts.append(f"{n(x + u)} {n(y + v)}")
                out.append("M" + "L".join(pts))
        sw = max(1.2, round(h * 0.16 * 2) / 2)
        self.texts.setdefault((color, sw), []).append("".join(out))

    # ---- componentes

    def dip(self, cx, cy, pins, vert=False, label=None, wide=False, socket=False, h=None):
        """Chip DIP centrado em (cx, cy); `vert`: eixo maior na vertical."""
        length = pins // 2 * 10 + 2
        width = 60 if wide else 30
        bw = width - 8
        row = width / 2 - 1
        if vert:
            for side in (-row, row):
                self.line("pin", cx + side, cy - length / 2 + 4, cx + side, cy + length / 2 - 2)
            self.rect("socket" if socket else "body", cx - bw / 2, cy - length / 2, bw, length)
            self.rect("notch", cx - 3, cy - length / 2 + 2, 6, 3)
        else:
            for side in (-row, row):
                self.line("pin", cx - length / 2 + 4, cy + side, cx + length / 2 - 2, cy + side)
            self.rect("socket" if socket else "body", cx - length / 2, cy - bw / 2, length, bw)
            self.rect("notch", cx - length / 2 + 2, cy - 3, 3, 6)
        if label:
            fit = 6 * (length - 16) / (6 * len(label) - 2)
            size = h or min(bw * 0.5, fit)
            self.text(cx, cy, label, size, LEGEND if not socket else PIN, rot=-90 if vert else 0)

    def quad(self, cx, cy, side, label=None):
        """Chip quadrado de montagem em superfície."""
        r = side / 2
        for a in (-r - 2, r + 2):
            self.dash(PIN, 5, "3 3", cx - r + 5, cy + a, cx + r - 3, cy + a)
            self.dash(PIN, 5, "3 3", cx + a, cy - r + 5, cx + a, cy + r - 3)
        self.rect("body", cx - r, cy - r, side, side)
        self.circle("notch", cx - r + 7, cy - r + 7, 2.5)
        if label:
            fit = 6 * (side - 12) / (6 * len(label) - 2)
            self.text(cx, cy, label, min(side * 0.3, fit), LEGEND)

    def header(self, x, y, count, rows=2, vert=False):
        """Barra de pinos com canto em (x, y)."""
        w, hh = count * 10 + 4, rows * 10 + 4
        if vert:
            w, hh = hh, w
        self.rect("socket", x, y, w, hh)
        for r in range(rows):
            if vert:
                self.dash(GOLD, 4, "4 6", x + 7 + r * 10, y + 5, x + 7 + r * 10, y + hh - 1)
            else:
                self.dash(GOLD, 4, "4 6", x + 5, y + 7 + r * 10, x + w - 1, y + 7 + r * 10)
        return w, hh

    def switches(self, x, y, count, vert=False):
        """Bloco de chaves DIP, vermelho."""
        w, hh = count * 10 + 6, 26
        if vert:
            self.rect("red", x, y, hh, w)
            self.dash(LEGEND, 10, "5 5", x + hh / 2, y + 5.5, x + hh / 2, y + w - 3)
        else:
            self.rect("red", x, y, w, hh)
            self.dash(LEGEND, 10, "5 5", x + 5.5, y + hh / 2, x + w - 3, y + hh / 2)

    def crystal(self, cx, cy, vert=False):
        w, hh = (20, 46) if vert else (46, 20)
        self.top.append(
            f'<rect x="{n(cx - w / 2)}" y="{n(cy - hh / 2)}" width="{w}" height="{hh}" rx="9" '
            f'fill="{PIN}" stroke="{GREY}" stroke-width="1.5"/>'
        )

    def cap(self, cx, cy, r=11):
        """Capacitor eletrolítico visto de cima."""
        self.circle("metal", cx, cy, r)
        self.add("grey", f"M{n(cx - r + 2)} {n(cy)}a{n(r - 2)} {n(r - 2)} 0 0 1 {n(2 * r - 4)} 0z")

    def jack(self, cx, cy, r):
        self.circle("metal", cx, cy, r)
        self.circle("dark", cx, cy, r * 0.45)

    def leds(self, x, y, count, layer="red", step=12):
        for i in range(count):
            self.circle(layer, x + i * step, y, 4)

    def pot(self, cx, cy, r=13):
        self.circle("socket", cx, cy, r)
        self.rect("white", cx - r + 3, cy - 1.5, 2 * r - 6, 3)

    def ribbon(self, x, y, w, h):
        """Cabo chato."""
        self.top.append(
            f'<path d="{box(x, y, w, h)}" fill="{GREY}" stroke="{PIN}" stroke-width="1.5"/>'
        )
        if w >= h:
            lines = "".join(f"M{n(x)} {n(y + i)}h{n(w)}" for i in range(6, int(h), 6))
        else:
            lines = "".join(f"M{n(x + i)} {n(y)}v{n(h)}" for i in range(6, int(w), 6))
        self.top.append(f'<path d="{lines}" fill="none" stroke="{PIN}" stroke-opacity=".5"/>')

    def bus(self, x1, y, x2, count=4, gap=7):
        for i in range(count):
            self.line("trace", x1, y + i * gap, x2, y + i * gap)

    def vbus(self, x, y1, y2, count=4, gap=7):
        for i in range(count):
            self.line("trace", x + i * gap, y1, x + i * gap, y2)

    # ---- saída

    def body(self):
        """(desenho, letras): as letras somem quando a placa aparece encaixada, de lado."""
        out = list(self.base)
        for name, attrs in LAYERS:
            if self.d[name]:
                out.append(f'<path d="{"".join(self.d[name])}" {attrs}/>')
        merged = {}
        for color, width, pattern, d in self.dashes:
            merged.setdefault((color, width, pattern), []).append(d)
        for (color, width, pattern), ds in merged.items():
            out.append(
                f'<path d="{"".join(ds)}" fill="none" stroke="{color}" stroke-width="{n(width)}" '
                f'stroke-dasharray="{pattern}"/>'
            )
        out.extend(self.top)
        return "".join(out), self.body_texts()[1]

    def body_texts(self):
        texts = [
            f'<path d="{"".join(ds)}" fill="none" stroke="{color}" stroke-width="{n(sw)}" '
            'stroke-linecap="round" stroke-linejoin="round"/>'
            for (color, sw), ds in self.texts.items()
        ]
        return "", "".join(texts)

    def svg(self, tab="", extra=""):
        """Os grupos que boards.rs separa: desenho, letras, pente e as legendas que se trocam."""
        art, texts = self.body()
        return (
            f'<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 {self.w} {self.h}">'
            f'<g id="art">{art}</g><g id="text">{texts}</g><g id="tab">{tab}</g>{extra}</svg>\n'
        )

    def label(self, name, x, y, s, h, rot=0):
        """Uma legenda de chip num grupo à parte, para o programa escolher qual mostra."""
        keep, self.texts = self.texts, {}
        self.text(x, y, s, h, LEGEND, rot=rot)
        _, texts = self.body_texts()
        self.texts = keep
        return f'<g id="{name}">{texts}</g>'


# ------------------------------------------------------------------------------- placas-mãe

SLOT_LEN = 290


def slot(a, x, y, length=SLOT_LEN, vert=True):
    """Conector de borda visto de cima, centrado em x, do fundo (y) para a frente."""
    a.rect("socket", x - 12, y, 24, length)
    a.rect("dark", x - 4, y + 8, 8, length - 16)
    for side in (-6.5, 6.5):
        a.dash(GOLD, 3, "4 6", x + side, y + 13, x + side, y + length - 9)


def board(w, h):
    a = Art(w, h)
    a.base.append(
        f'<rect x="1.5" y="1.5" width="{w - 3}" height="{h - 3}" rx="8" fill="{PCB}" '
        f'stroke="{EDGE}" stroke-width="3"/>'
    )
    return a


def hole(a, x, y):
    a.circle("metal", x, y, 9)
    a.circle("dark", x, y, 5)


def motherboard_ii():
    """Apple ][ e ][ Plus: 8,75 x 14,4 pol.; fileiras A (frente) a K (fundo), colunas 1 a 14."""
    a = board(875, 1440)
    col = lambda i: 62 + 57 * (i - 1)
    rows = {"K": 130, "J": 280, "H": 455, "F": 600, "E": 770, "D": 905, "C": 1040, "B": 1185, "A": 1325}
    for letter, y in rows.items():
        a.text(17, y, letter, 15)
    for i in range(1, 15):
        a.text(col(i), 1414, str(i), 12)
    # barramento dos slots e trilhas entre as fileiras
    a.bus(110, 150, 750, 5, 9)
    a.bus(110, 250, 750, 5, 9)
    for y in (385, 525, 680, 1105, 1250):
        a.bus(40, y, 835, 4)
    for i in (3, 6, 9, 12):
        a.vbus(col(i) + 22, 700, 1380, 2, 6)
    for i in range(8):
        slot(a, 152 + 80 * i, 70)
    # fundo, à esquerda: fonte
    a.top.append(
        f'<rect x="36" y="80" width="46" height="150" rx="4" fill="{LEGEND}" stroke="{GREY}" '
        'stroke-width="2"/>'
    )
    for i in range(6):
        a.circle("grey", 59, 97 + i * 23, 6)
    a.text(59, 250, "POWER", 10)
    a.dip(62, 330, 16, vert=True)
    # fundo, à direita: cassete, vídeo, jogos
    a.jack(757, 34, 12)
    a.jack(792, 34, 12)
    a.jack(838, 38, 19)
    a.text(775, 60, "CASS", 9)
    a.text(838, 70, "VIDEO", 9)
    a.header(826, 96, 4, rows=1)
    a.dip(760, 150, 14, vert=True)
    a.dip(760, 290, 16, vert=True)
    a.dip(820, 250, 16, vert=True, socket=True)
    a.text(846, 250, "GAME I/O", 11, rot=-90)
    a.pot(822, 345, 12)
    # H: 6502 deitado, de H6 a H9
    for i in (1, 2, 3, 4, 5):
        a.dip(col(i), rows["H"], 16, vert=True)
    a.dip(432, rows["H"], 40, wide=True, label="6502", h=24)
    a.text(432, 500, "CPU", 11)
    for i in (10, 11):
        a.dip(col(i), rows["H"], 16, vert=True)
    a.dip(col(12), rows["H"], 16, vert=True)
    a.dip(col(13), rows["H"], 16, vert=True)
    a.dip(col(14), rows["H"], 16, vert=True)
    # F: as seis ROMs
    a.dip(col(1), rows["F"], 14, vert=True)
    a.dip(col(2), rows["F"], 16, vert=True)
    for i, name in enumerate(["F8", "F0", "E8", "E0", "D8", "D0"]):
        x = 192 + 71 * i
        a.dip(x, rows["F"], 24, vert=True, wide=True, label=name, h=20)
    a.text(370, 681, "ROM", 11)
    for i in (11, 12, 13, 14):
        a.dip(col(i) + 6, rows["F"], 16, vert=True)
    # C, D, E: 48K de RAM dentro do quadro branco
    a.add("outline", box(142, 708, 470, 396))
    for letter in "EDC":
        for i in range(1, 15):
            a.dip(col(i), rows[letter], 16 if i > 2 else 14, vert=True)
    a.text(377, 838, "RAM", 13)
    a.text(377, 973, "RAM", 13)
    # B: vídeo e temporização
    for i in range(1, 15):
        a.dip(col(i), rows["B"], 14 if i % 3 == 0 else 16, vert=True)
    # A: cristal, gerador de caracteres, teclado
    a.crystal(col(1), rows["A"], vert=True)
    a.dip(col(2), rows["A"], 16, vert=True)
    a.dip(col(3), rows["A"], 16, vert=True)
    a.dip(col(5) - 20, rows["A"], 24, vert=True, wide=True, label="2513", h=18)
    a.dip(col(6) + 8, rows["A"], 14, vert=True)
    a.dip(col(7) + 14, rows["A"], 16, vert=True, socket=True)
    a.text(col(7) + 14, 1388, "KEYBOARD", 10)
    for i in (9, 10, 11, 12):
        a.dip(col(i), rows["A"], 16, vert=True)
    a.dip(col(13), rows["A"], 8, vert=True)
    a.header(796, 1296, 2, rows=1, vert=True)
    a.text(800, 1340, "SPKR", 9)
    a.cap(820, 1395, 9)
    for x, y in ((22, 22), (853, 420), (22, 720), (853, 1120), (22, 1418)):
        hole(a, x, y)
    return a


def motherboard_iie():
    """Apple //e: 9,7 x 11,82 pol.; slots 1 a 7 e o auxiliar, entre o 3 e o 4."""
    a = board(970, 1182)
    a.bus(110, 150, 720, 5, 9)
    a.bus(110, 262, 720, 5, 9)
    for y in (570, 860, 1010):
        a.bus(40, y, 930, 4)
    a.vbus(465, 400, 1020, 3, 7)
    for i in range(7):
        slot(a, 196 + 78 * i, 79, 280)
    # o auxiliar: 60 contatos
    slot(a, 391, 400, 310)
    a.text(418, 555, "AUX. CONNECTOR", 11, rot=-90)
    # fonte, à esquerda
    a.top.append(
        f'<rect x="30" y="150" width="46" height="150" rx="4" fill="{LEGEND}" stroke="{GREY}" '
        'stroke-width="2"/>'
    )
    for i in range(6):
        a.circle("grey", 53, 167 + i * 23, 6)
    a.text(53, 324, "POWER", 11)
    # fundo: jogos (DB-9), cassete e vídeo
    a.top.append(
        f'<path d="M612 6h104l-8 38h-88z" fill="{PIN}" stroke="{GREY}" stroke-width="1.5"/>'
    )
    a.dash(CHIP, 5, "5 9", 626, 18, 706, 18)
    a.dash(CHIP, 5, "5 9", 633, 32, 699, 32)
    a.text(750, 22, "GAME", 9)
    a.jack(806, 30, 12)
    a.jack(846, 30, 12)
    a.jack(905, 36, 19)
    a.text(826, 56, "CASS", 9)
    a.text(905, 68, "VIDEO", 9)
    # direita: jogos interno, vídeo, cristal
    a.dip(770, 215, 16, vert=True, socket=True)
    a.text(797, 215, "GAME I/O", 11, rot=-90)
    a.header(742, 96, 4, rows=1)
    a.dip(858, 170, 16, vert=True)
    a.dip(915, 170, 8, vert=True)
    a.cap(850, 290, 14)
    a.cap(905, 300, 10)
    a.pot(905, 370, 13)
    a.crystal(850, 430, vert=True)
    a.dip(905, 470, 14, vert=True)
    a.dip(790, 450, 14, vert=True)
    # frente dos slots 1 e 2
    a.dip(178, 470, 24, vert=True, wide=True, label="VIDEO", h=15)
    a.text(178, 545, "ROM", 10)
    a.dip(270, 440, 14, vert=True)
    a.dip(86, 470, 20, vert=True)
    # processador e as duas pastilhas próprias
    a.dip(290, 680, 40, vert=True, wide=True)
    a.cpu = a.label("cpu-6502", 290, 680, "6502", 24, -90) + a.label(
        "cpu-65c02", 290, 680, "65C02", 24, -90
    )
    a.text(240, 680, "CPU", 11, rot=-90)
    a.dip(86, 690, 20, vert=True, label="HAL")
    a.dip(170, 690, 16, vert=True)
    a.dip(86, 930, 40, vert=True, wide=True, label="IOU", h=22)
    a.dip(190, 930, 40, vert=True, wide=True, label="MMU", h=22)
    a.dip(300, 950, 28, vert=True, wide=True, label="CD", h=20)
    a.dip(380, 950, 28, vert=True, wide=True, label="EF", h=20)
    a.text(340, 1040, "ROM", 10)
    a.dip(470, 940, 20, vert=True)
    # lógica, à direita
    for y in (680, 800):
        for i in range(6):
            a.dip(540 + 68 * i, y, 16 if (i + y) % 3 else 20, vert=True)
    a.dip(540, 500, 16, vert=True)
    a.dip(608, 500, 14, vert=True)
    a.dip(676, 500, 16, vert=True)
    # teclado
    a.dip(676, 975, 24, vert=True, wide=True, label="KBD", h=17)
    a.dip(770, 975, 40, vert=True, wide=True, label="AY-3600", h=17)
    a.header(905, 900, 13, rows=2, vert=True)
    a.text(890, 968, "KEYBOARD", 11, rot=-90)
    a.header(836, 880, 11, rows=1, vert=True)
    a.text(843, 1010, "KEYPAD", 8, rot=-90, anchor="r")
    # 64K de RAM, na frente
    a.add("outline", box(182, 1066, 478, 100))
    for i in range(8):
        a.dip(215 + 58 * i, 1116, 16, vert=True)
    a.text(700, 1116, "RAM", 13, rot=-90)
    a.dip(86, 1100, 16, vert=True)
    a.header(22, 1040, 2, rows=1, vert=True)
    a.text(52, 1052, "SPKR", 9, rot=-90)
    a.cap(880, 1140, 10)
    for x, y in ((24, 24), (946, 600), (24, 600), (946, 1158), (24, 1158), (760, 40)):
        hole(a, x, y)
    return a


# ------------------------------------------------------------------------------- placas

CARD_H = 270  # corpo; o pente desce mais 32
TAB = 32


class Card(Art):
    """Uma placa de frente: componentes para cá, pente embaixo, fundo do micro à direita."""

    def __init__(self, length, height=CARD_H, pins=25, top=0):
        super().__init__(length + 16, height + TAB + 14 + top)
        self.length, self.height = length, height
        self.ox, self.oy = 8, 6 + top
        c = 10
        x0, y0, x1, y1 = self.ox, self.oy, self.ox + length, self.oy + height
        outline = (
            f"M{x0 + c} {y0}H{x1 - c}L{x1} {y0 + c}V{y1}H{x0 + c}L{x0} {y1 - c}V{y0 + c}z"
        )
        self.base.append(
            f'<path d="{outline}" fill="{CARD}" stroke="{SILK}" stroke-opacity=".75" '
            'stroke-width="3"/>'
        )
        tab_len = self.tab_len = pins * 10 + 10
        self.tab_x = x1 - 30 - tab_len
        self.tab = (
            f'<path d="M{self.tab_x} {y1 - 1.5}v{TAB - 6}l6 6h{tab_len - 12}l6 -6v{6 - TAB}" '
            f'fill="{CARD}" stroke="{SILK}" stroke-opacity=".75" stroke-width="3"/>'
            f'<path d="M{self.tab_x + 8} {y1 + 14}h{tab_len - 14}" fill="none" stroke="{GOLD}" '
            'stroke-width="20" stroke-dasharray="5 5"/>'
        )

    def at(self, x, y):
        return self.ox + x, self.oy + y

    def chip(self, x, y, pins, label=None, **kw):
        """Chip com o canto de cima à esquerda em (x, y) do corpo."""
        length = pins // 2 * 10 + 2
        width = 60 if kw.get("wide") else 30
        if kw.get("vert"):
            length, width = width, length
        if x + length > self.length - 8 or y + width > self.height - 4:
            raise ValueError(f"chip fora da placa: {x},{y} {pins} {label}")
        self.dip(self.ox + x + length / 2, self.oy + y + width / 2, pins, label=label, **kw)
        return x + length

    def row(self, x, y, chips, gap=14, **kw):
        """Fileira de chips: (pinos, legenda) ou só pinos."""
        for c in chips:
            pins, label = c if isinstance(c, tuple) else (c, None)
            x = self.chip(x, y, pins, label, **kw) + gap
        return x

    def name(self, x, y, s, h=13, **kw):
        self.text(self.ox + x, self.oy + y, s, h, anchor=kw.pop("anchor", "l"), **kw)

    def traces(self, *ys):
        for y in ys:
            self.bus(self.ox + 14, self.oy + y, self.ox + self.length - 14, 3, 6)

    def out(self):
        """Com o meio do pente e a base do corpo, que é por onde a placa encaixa no slot."""
        where = f'data-tab="{n(self.tab_x + self.tab_len / 2)}" data-base="{self.oy + self.height}"'
        return self.svg(self.tab).replace("<svg ", f"<svg {where} ", 1)


def card_diskii():
    c = Card(420)
    c.traces(92, 200)
    for i, x in enumerate((30, 180)):
        w, _ = c.header(*c.at(x, 12), 10)
        c.name(x + w / 2, 50, f"DRIVE {i + 1}", 10, anchor="m")
    c.row(26, 76, [(20, "P6"), 16, 16])
    c.row(26, 136, [(20, "P5"), 16, 14])
    c.row(26, 196, [16, 16, 8])
    c.cap(*c.at(350, 40), 10)
    c.name(398, 150, "DISK II", 14, rot=-90, anchor="m")
    return c


def card_hdc():
    c = Card(520)
    c.traces(80, 180)
    w, _ = c.header(*c.at(30, 12), 25)
    c.name(30 + w / 2, 50, "HARD DISK", 10, anchor="m")
    c.chip(30, 96, 28, "ROM", wide=True)
    c.row(190, 76, [20, 16, 16])
    c.row(190, 136, [20, 16, 16])
    c.row(30, 196, [16, 16, 14, 14, 16])
    c.leds(*c.at(420, 30), 1, "red")
    c.leds(*c.at(440, 30), 1, "led")
    c.name(500, 150, "HDC", 14, rot=-90, anchor="m")
    return c


def card_parallel():
    c = Card(460)
    c.traces(104, 176)
    w, _ = c.header(*c.at(250, 12), 13)
    c.name(250 + w / 2, 50, "PRINTER", 10, anchor="m")
    c.chip(30, 30, 24, "ROM", wide=True)
    c.switches(*c.at(170, 34), 4)
    c.row(30, 120, [20, 16, 16, 14])
    c.row(30, 190, [16, 14, 14, 16])
    c.name(440, 170, "PARALLEL", 12, rot=-90, anchor="m")
    return c


def card_mouse():
    c = Card(400)
    c.traces(96, 196)
    c.chip(26, 26, 40, "6821", wide=True)
    c.chip(26, 116, 28, "68705", wide=True)
    c.chip(190, 116, 24, "ROM", wide=True)
    c.row(26, 208, [16, 14, 14])
    c.header(*c.at(262, 22), 5)
    c.name(290, 62, "MOUSE", 10, anchor="m")
    c.crystal(*c.at(354, 110))
    c.cap(*c.at(350, 220), 9)
    return c


def card_languagecard():
    c = Card(600)
    c.traces(72, 144)
    c.row(30, 26, [(16, "4116")] * 4, gap=16)
    c.row(30, 86, [(16, "4116")] * 4, gap=16)
    c.chip(430, 30, 24, "F8 ROM", wide=True)
    c.row(30, 156, [16, 16, 14, 14], gap=16)
    c.row(150, 212, [16, 14, 14], gap=16)
    c.chip(430, 130, 16, socket=True)
    c.ribbon(*c.at(432, 166), 78, 96)
    c.name(30, 232, "16K RAM", 12)
    c.name(580, 150, "LANGUAGE", 12, rot=-90, anchor="m")
    return c


def card_saturn():
    c = Card(720)
    c.traces(112, 176)
    for i in range(16):
        c.chip(26 + 36 * i, 22, 16, vert=True)
    c.name(314, 118, "128K RAM", 11, anchor="m")
    c.row(26, 134, [20, 16, 16, 14, 14, 16], gap=12)
    c.row(26, 190, [16, 16, 14], gap=12)
    c.chip(622, 30, 16, socket=True)
    c.ribbon(*c.at(624, 66), 78, 196)
    c.name(330, 236, "SATURN 128K", 14)
    return c


def card_ssc():
    c = Card(740)
    c.traces(98, 162)
    c.chip(30, 26, 28, "6551", wide=True)
    c.chip(190, 26, 24, "ROM", wide=True)
    c.switches(*c.at(336, 22), 7)
    c.name(374, 62, "SW1", 9, anchor="m")
    c.switches(*c.at(430, 22), 7)
    c.name(468, 62, "SW2", 9, anchor="m")
    c.crystal(*c.at(552, 40))
    c.header(*c.at(610, 100), 5, vert=True)
    c.ribbon(*c.at(634, 104), 98, 46)
    # o bloco do triângulo: modem ou terminal
    x, y = c.at(600, 28)
    c.rect("socket", x, y, 82, 42)
    c.add("white", f"M{x + 30} {y + 8}h22l-11 16z")
    c.row(30, 116, [20, 16, 16, 16, 14, 14])
    c.row(30, 176, [16, 16, 14, 14, 16, 8])
    c.name(30, 240, "SUPER SERIAL CARD", 13)
    return c


def card_fourplay():
    c = Card(440)
    c.traces(142, 200)
    for i in range(4):
        x, y = c.at(22 + 100 * i, 14)
        c.top.append(
            f'<path d="M{x} {y}h88l-7 44h-74z" fill="{PIN}" stroke="{GREY}" stroke-width="1.5"/>'
        )
        c.dash(CHIP, 5, "5 9", x + 12, y + 14, x + 80, y + 14)
        c.dash(CHIP, 5, "5 9", x + 19, y + 30, x + 73, y + 30)
        c.name(22 + 100 * i + 44, 74, str(i + 1), 11, anchor="m")
    c.row(30, 100, [20, 20, 16])
    c.row(30, 160, [16, 16, 14, 14])
    c.name(30, 236, "4PLAY", 16)
    return c


def card_snesmax():
    c = Card(360)
    c.traces(142, 200)
    for i in range(2):
        x, y = c.at(24 + 160 * i, 14)
        c.top.append(
            f'<rect x="{x}" y="{y}" width="140" height="52" rx="26" fill="{GREY}" '
            f'stroke="{PIN}" stroke-width="1.5"/>'
        )
        c.dash(CHIP, 9, "9 8", x + 16, y + 26, x + 132, y + 26)
        c.name(24 + 160 * i + 70, 82, f"PAD {i + 1}", 10, anchor="m")
    c.row(30, 104, [20, 16])
    c.row(30, 160, [16, 14, 14])
    c.name(30, 236, "SNES MAX", 14)
    return c


def card_mockingboard():
    c = Card(680)
    c.traces(92, 184)
    c.chip(26, 22, 40, "6522", wide=True)
    c.chip(26, 108, 40, "6522", wide=True)
    c.chip(250, 22, 24, "AY8913", wide=True)
    c.chip(250, 108, 24, "AY8913", wide=True)
    c.chip(396, 22, 24, "SC-01", wide=True, socket=True)
    c.chip(396, 108, 24, "SC-01", wide=True, socket=True)
    c.row(540, 26, [8, 8], gap=20)
    c.pot(*c.at(562, 100))
    c.pot(*c.at(624, 100))
    c.header(*c.at(540, 134), 4, rows=1)
    c.header(*c.at(604, 134), 4, rows=1)
    c.cap(*c.at(660, 76), 9)
    c.row(26, 196, [16, 14, 14, 16], gap=16)
    c.name(660, 236, "MOCKINGBOARD", 14, anchor="r")
    return c


def card_phasor():
    c = Card(750)
    c.traces(92, 184)
    c.chip(22, 22, 40, "6522", wide=True)
    c.chip(22, 108, 40, "6522", wide=True)
    for x in (240, 374):
        c.chip(x, 22, 24, "AY8913", wide=True)
        c.chip(x, 108, 24, "AY8913", wide=True)
    c.chip(508, 22, 24, "SSI263", wide=True, socket=True)
    c.chip(508, 108, 24, "SSI263", wide=True, socket=True)
    c.switches(*c.at(650, 24), 6, vert=True)
    c.pot(*c.at(712, 40))
    c.pot(*c.at(712, 80))
    c.header(*c.at(644, 116), 2, rows=4)
    c.row(22, 196, [16, 16, 14, 14, 8, 8], gap=16)
    c.name(730, 236, "PHASOR", 16, anchor="r")
    return c


def card_sam():
    c = Card(340)
    c.traces(96, 186)
    c.chip(26, 30, 16, "DAC")
    c.chip(26, 110, 8)
    c.pot(*c.at(160, 46), 16)
    c.header(*c.at(210, 30), 2, rows=1)
    c.cap(*c.at(120, 124), 12)
    c.cap(*c.at(160, 124), 9)
    c.row(26, 196, [14, 14])
    c.name(310, 150, "S.A.M.", 14, rot=-90, anchor="m")
    return c


def rj45(c, x, y):
    x, y = c.at(x, y)
    c.top.append(
        f'<rect x="{x}" y="{y}" width="76" height="62" fill="{PIN}" stroke="{GREY}" '
        'stroke-width="1.5"/>'
        f'<path d="M{x + 14} {y + 62}v-34h14v-10h20v10h14v34z" fill="{CHIP}"/>'
    )
    c.leds(x + 8, y + 8, 1, "led")
    c.leds(x + 68, y + 8, 1, "gold")


def card_uthernet():
    c = Card(360)
    c.traces(142, 200)
    rj45(c, 262, 14)
    c.quad(*c.at(80, 76), 96, "CS8900A")
    x, y = c.at(170, 30)
    c.rect("body", x, y, 62, 70)
    c.crystal(*c.at(200, 150))
    c.row(26, 190, [16, 14])
    c.cap(*c.at(300, 130), 9)
    c.name(340, 240, "UTHERNET", 13, anchor="r")
    return c


def card_uthernet2():
    c = Card(360)
    c.traces(112, 232)
    rj45(c, 262, 14)
    c.quad(*c.at(200, 156), 84, "W5100")
    x, y = c.at(26, 22)
    c.rect("body", x, y, 62, 70)
    c.crystal(*c.at(150, 40))
    c.chip(26, 124, 20)
    c.chip(26, 184, 16)
    c.cap(*c.at(300, 130), 9)
    c.name(26, 250, "UTHERNET II", 12)
    return c


def card_vidhd():
    c = Card(330)
    c.traces(184, 210)
    x, y = c.at(200, 14)
    c.top.append(
        f'<path d="M{x} {y}h104v34l-12 14h-80l-12 -14z" fill="{PIN}" stroke="{GREY}" '
        'stroke-width="1.5"/>'
        f'<path d="M{x + 14} {y + 10}h76v12l-8 8h-60l-8 -8z" fill="{CHIP}"/>'
    )
    c.name(252, 82, "HDMI", 10, anchor="m")
    # o módulo do processador, uma plaquinha sobre a placa
    x, y = c.at(24, 24)
    c.top.append(
        f'<rect x="{x}" y="{y}" width="150" height="150" fill="{SLOT}" stroke="{RIM}" '
        'stroke-width="1.5"/>'
    )
    c.quad(x + 75, y + 75, 76, "ARM")
    c.leds(*c.at(210, 130), 2, "led")
    c.chip(200, 156, 16)
    c.name(24, 240, "VIDHD", 16)
    return c


def card_z80():
    c = Card(580)
    c.traces(104, 164)
    c.chip(110, 28, 40, "Z80", wide=True, h=26)
    c.name(210, 104, "CPU", 10, anchor="m")
    c.switches(*c.at(30, 40), 4)
    c.name(53, 80, "S1", 9, anchor="m")
    c.row(336, 26, [16, 14], gap=12)
    c.row(336, 72, [14, 16], gap=12)
    c.row(30, 124, [20, 20, 16, 16, 14], gap=12)
    c.row(30, 184, [16, 16, 14, 14], gap=12)
    c.cap(*c.at(546, 150), 10)
    c.name(562, 240, "Z-80 SOFTCARD", 14, anchor="r")
    return c


def card_themill():
    c = Card(540)
    c.traces(104, 164)
    c.chip(36, 28, 40, "6809", wide=True, h=26)
    c.name(136, 104, "CPU", 10, anchor="m")
    c.row(262, 26, [16, 16, 14], gap=12)
    c.row(262, 72, [14, 16, 16], gap=12)
    c.row(30, 124, [20, 20, 16, 16], gap=12)
    c.row(30, 184, [16, 14, 14], gap=12)
    c.header(*c.at(486, 124), 3, vert=True)
    c.cap(*c.at(468, 200), 10)
    c.name(522, 240, "THE MILL", 16, anchor="r")
    return c


def card_applicard():
    c = Card(760)
    c.traces(110, 170)
    c.chip(26, 26, 40, "Z80B", wide=True, h=26)
    c.name(126, 102, "CPU", 10, anchor="m")
    c.chip(244, 26, 24, "2716", wide=True)
    c.crystal(*c.at(404, 46))
    for i in range(8):
        c.chip(446 + 36 * i, 20, 16, vert=True)
    c.name(590, 114, "64K RAM", 10, anchor="m")
    c.row(26, 130, [20, 20, 16, 16, 14, 14, 16], gap=10)
    c.row(26, 186, [16, 16, 14, 14, 16, 14], gap=10)
    c.name(742, 240, "APPLI-CARD", 14, anchor="r")
    return c


def card_ad8088():
    c = Card(760)
    c.traces(98, 170)
    c.chip(26, 26, 40, "8088", wide=True, h=26)
    c.name(126, 102, "CPU", 10, anchor="m")
    c.chip(244, 26, 24, "PROM", wide=True)
    c.chip(380, 26, 24, "RAM 2K", wide=True)
    c.crystal(*c.at(540, 46))
    w, _ = c.header(*c.at(486, 96), 25)
    c.name(486 + w / 2, 132, "EXPANSION", 9, anchor="m")
    c.row(590, 26, [16, 14], gap=6)
    c.row(26, 124, [20, 20, 16, 16, 14], gap=10)
    c.row(26, 184, [20, 20, 16, 16, 14, 14, 16], gap=10)
    c.name(742, 244, "AD8088", 16, anchor="r")
    return c


def card_clock():
    c = Card(440)
    c.traces(92, 176)
    x, y = c.at(360, 70)
    c.circle("metal", x, y, 46)
    c.circle("gold", x, y, 34)
    c.text(x, y, "+", 22, CHIP)
    c.chip(26, 30, 14, "1990")
    x, y = c.at(150, 44)
    c.top.append(
        f'<rect x="{x}" y="{y - 7}" width="44" height="14" rx="7" fill="{PIN}" stroke="{GREY}" '
        'stroke-width="1.5"/>'
    )
    c.chip(26, 106, 24, "ROM", wide=True)
    c.row(180, 120, [16], gap=16)
    c.row(26, 190, [16, 16, 14, 14], gap=16)
    c.name(420, 240, "CLOCK", 16, anchor="r")
    return c


def card_echo():
    c = Card(440)
    c.traces(104, 164)
    c.chip(26, 26, 28, "TMS5220", wide=True)
    c.chip(190, 26, 24, "ROM", wide=True)
    c.jack(*c.at(400, 32), 14)
    c.pot(*c.at(350, 34), 14)
    c.chip(330, 76, 8)
    c.cap(*c.at(404, 96), 12)
    c.crystal(*c.at(370, 150))
    c.row(26, 124, [16, 16, 14], gap=16)
    c.row(26, 184, [16, 14], gap=16)
    c.name(420, 240, "ECHO", 16, anchor="r")
    return c


def modern(length, name, slot_part):
    """As placas de hoje: um chip quadrado, pouca coisa em volta."""
    c = Card(length)
    c.traces(150, 210)
    c.quad(*c.at(80, 80), 100, "FPGA")
    c.chip(170, 30, 8)
    c.chip(170, 80, 8)
    c.crystal(*c.at(190, 140))
    slot_part(c)
    c.row(26, 176, [16, 14], gap=16)
    c.name(26, 240, name, 15)
    return c


def card_megaaudio():
    def part(c):
        c.jack(*c.at(340, 30), 16)
        c.jack(*c.at(290, 30), 16)
        c.pot(*c.at(314, 90), 14)
        c.header(*c.at(270, 130), 5)

    return modern(380, "MEGAAUDIO", part)


def card_sdmusic():
    def part(c):
        c.jack(*c.at(340, 30), 16)
        x, y = c.at(250, 70)
        c.top.append(
            f'<path d="M{x} {y}h70l14 14v66h-84z" fill="{PIN}" stroke="{GREY}" '
            'stroke-width="1.5"/>'
        )
        c.name(292, 116, "SD", 13, color=CHIP, anchor="m")
        c.leds(*c.at(260, 30), 2, "led")

    return modern(380, "SD MUSIC", part)


def card_breakpoint():
    c = Card(380)
    c.traces(136, 200)
    c.leds(*c.at(40, 36), 8, "red", 20)
    c.name(110, 62, "ADDRESS", 9, anchor="m")
    c.chip(30, 86, 24, "PAL")
    c.chip(180, 86, 20)
    x, y = c.at(300, 24)
    c.rect("socket", x, y, 44, 44)
    c.circle("red", x + 22, y + 22, 13)
    c.name(322, 84, "BRK", 9, anchor="m")
    c.row(30, 150, [16, 14, 14])
    c.name(30, 236, "BREAKPOINT", 14)
    return c


def aux_card(length, height):
    """As do slot auxiliar: mais baixas, pente de 60 contatos."""
    return Card(length, height, pins=30)


def card_std80():
    c = aux_card(380, 190)
    c.traces(70, 136)
    c.row(26, 24, [(18, "2114"), (18, "2114"), 16], gap=14)
    c.row(26, 88, [16, 14, 14], gap=14)
    c.name(26, 164, "80 COLUMN", 13)
    return c


def card_ext80():
    c = aux_card(520, 220)
    c.traces(110, 170)
    c.row(26, 24, [(16, "4164")] * 4, gap=8)
    c.row(26, 66, [(16, "4164")] * 4, gap=8)
    c.row(400, 26, [20], gap=8)
    c.row(400, 70, [16], gap=8)
    c.header(*c.at(470, 130), 2, rows=1)
    c.name(482, 166, "J1", 9, anchor="m")
    c.row(26, 126, [16, 16, 14, 14], gap=12)
    c.name(26, 196, "EXTENDED 80 COLUMN", 12)
    return c


def card_rw3():
    c = aux_card(700, 270)
    c.traces(158, 212)
    for y in (22, 66, 110):
        c.row(26, y, [(16, "41256")] * 6, gap=6)
    c.chip(576, 26, 20, "PAL", vert=True)
    c.header(*c.at(640, 24), 12, vert=True)
    c.row(26, 176, [16, 16, 14, 14, 16, 20], gap=12)
    c.name(26, 244, "RAMWORKS III", 14)
    c.name(682, 244, "1 MB", 12, anchor="r")
    return c


def card_onboard():
    """O que já vem na placa-mãe (a Language Card do //e): um pedaço dela, sem pente."""
    a = Art(440, 250)
    a.base.append(
        f'<path d="M4 4h432v242h-432z" fill="{PCB}" stroke="{EDGE}" stroke-width="3" '
        'stroke-dasharray="14 8"/>'
    )
    a.bus(20, 124, 420, 4)
    a.dip(92, 66, 40, wide=True, label="MMU", h=22)
    for i in range(8):
        a.dip(44 + 50 * i, 186, 16, vert=True)
    a.add("outline", box(18, 136, 404, 100))
    a.dip(300, 50, 28, wide=True, label="EF", h=18)
    a.text(300, 104, "ON BOARD", 12)
    return a


def card_generic():
    c = Card(520)
    c.traces(100, 204)
    c.chip(30, 28, 28, wide=True, socket=True)
    c.header(*c.at(380, 14), 10)
    c.row(200, 40, [20, 16], gap=14)
    c.row(30, 120, [20, 16, 16, 14, 14], gap=14)
    c.row(30, 184, [16, 14, 14], gap=14)
    c.cap(*c.at(470, 110), 10)
    c.name(360, 236, "CARD", 16)
    return c


def empty_slot():
    """O conector vazio, ampliado e deitado."""
    a = Art(440, 150)
    a.base.append(
        f'<rect x="4" y="34" width="432" height="82" rx="6" fill="{SLOT}" stroke="{RIM}" '
        'stroke-width="3"/>'
        f'<rect x="24" y="64" width="392" height="22" fill="{CHIP}"/>'
    )
    a.dash(GOLD, 14, "7 8", 30, 56, 412, 56)
    a.dash(GOLD, 14, "7 8", 30, 94, 412, 94)
    return a


CARDS = {
    "diskii": card_diskii,
    "hdc": card_hdc,
    "parallel": card_parallel,
    "mouse": card_mouse,
    "languagecard": card_languagecard,
    "saturn": card_saturn,
    "ssc": card_ssc,
    "fourplay": card_fourplay,
    "snesmax": card_snesmax,
    "mockingboard": card_mockingboard,
    "phasor": card_phasor,
    "sam": card_sam,
    "uthernet": card_uthernet,
    "uthernet2": card_uthernet2,
    "vidhd": card_vidhd,
    "z80": card_z80,
    "std80": card_std80,
    "ext80": card_ext80,
    "rw3": card_rw3,
    "clock": card_clock,
    "echo": card_echo,
    "megaaudio": card_megaaudio,
    "sdmusic": card_sdmusic,
    "breakpointcard": card_breakpoint,
    "themill": card_themill,
    "applicard": card_applicard,
    "ad8088": card_ad8088,
    "generic": card_generic,
}


def main():
    here = os.path.dirname(os.path.abspath(__file__))
    out = sys.argv[1] if len(sys.argv) > 1 else os.path.join(here, "../../assets/ui/boards")
    os.makedirs(out, exist_ok=True)
    files = {
        "motherboard-ii": motherboard_ii().svg(),
        "motherboard-iie": (lambda a: a.svg(extra=a.cpu))(motherboard_iie()),
        "card-onboard": card_onboard().svg(),
        "card-empty": empty_slot().svg(),
    }
    for name, draw in CARDS.items():
        files[f"card-{name}"] = draw().out()
    total = 0
    for name, text in files.items():
        with open(os.path.join(out, name + ".svg"), "w", encoding="utf-8", newline="\n") as f:
            f.write(text)
        total += len(text)
    print(f"{len(files)} desenhos, {total} bytes")


if __name__ == "__main__":
    main()
