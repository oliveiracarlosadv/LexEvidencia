"""Gera os SVGs da identidade visual. Requer fonttools. Depois, rode `npm run identidade` para os PNGs."""
from pathlib import Path
from fontTools.ttLib import TTFont
from fontTools.pens.svgPathPen import SVGPathPen
from fontTools.pens.transformPen import TransformPen

BASE = Path(__file__).resolve().parent.parent
SAIDA = BASE / "recursos/identidade"
FONTES = BASE / "src-tauri/recursos/fontes"
VERDE, OURO, CREME, TINTA = "#2F4A2B", "#E0B83C", "#F6F4EA", "#1C211B"


def simbolo(anel, cabo, linhas, marca):
    """Lupa que localiza um trecho: a linha destacada é a evidência encontrada."""
    return f'''<circle cx="212" cy="212" r="138" fill="none" stroke="{anel}" stroke-width="36"/>
<path d="M312 312 L372 372" stroke="{anel}" stroke-width="30"/>
<path d="M366 366 L436 436" stroke="{cabo}" stroke-width="58" stroke-linecap="round"/>
<path d="M152 160 H272 M152 264 H236" stroke="{linhas}" stroke-width="20" stroke-linecap="round"/>
<rect x="134" y="190" width="156" height="44" rx="8" fill="{marca}"/>'''


def texto(t, fonte, tam, x, y, cor, esp=0.0):
    f = TTFont(FONTES / fonte)
    gs, cmap, hmtx, e = f.getGlyphSet(), f.getBestCmap(), f["hmtx"], tam / f["head"].unitsPerEm
    out = []
    for c in t:
        g = cmap[ord(c)]
        p = SVGPathPen(gs, ntos=lambda v: f"{v:.1f}".rstrip("0").rstrip("."))
        gs[g].draw(TransformPen(p, (e, 0, 0, -e, x, y)))
        out.append(p.getCommands())
        x += hmtx[g][0] * e + esp
    return f'<path fill="{cor}" d="{"".join(out)}"/>', x - esp


def svg(w, h, corpo, titulo="Lex Evidencia"):
    return f'<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 {w} {h}" role="img" aria-label="{titulo}">\n<title>{titulo}</title>\n{corpo}\n</svg>\n'


def logo(anel, cabo, linhas, marca, cor1, cor2):
    s = f'<g transform="translate(0 4) scale(.4)">{simbolo(anel, cabo, linhas, marca)}</g>'
    a, x1 = texto("LEX", "IBMPlexSerif-SemiBold.ttf", 92, 214, 142, cor1, 3)
    b, x2 = texto("EVIDENCIA", "IBMPlexSerif-SemiBold.ttf", 92, x1 + 30, 142, cor2, 3)
    return svg(round(x2 + 14), 200, s + a + b)


SAIDA.mkdir(parents=True, exist_ok=True)
claro = simbolo(VERDE, OURO, VERDE, OURO)
escuro = simbolo(CREME, OURO, CREME, OURO)
arquivos = {
    "simbolo-claro.svg": svg(512, 512, claro),
    "simbolo-escuro.svg": svg(512, 512, escuro),
    "simbolo-monocromatico.svg": svg(512, 512, simbolo(TINTA, TINTA, TINTA, TINTA)),
    "logo-claro.svg": logo(VERDE, OURO, VERDE, OURO, VERDE, VERDE),
    "logo-escuro.svg": logo(CREME, OURO, CREME, OURO, CREME, CREME),
    "icone.svg": svg(1024, 1024, f'<rect x="64" y="64" width="896" height="896" rx="200" fill="{VERDE}"/><g transform="translate(119 119) scale(1.5)">{escuro}</g>'),
    "favicon.svg": svg(512, 512, f'<rect width="512" height="512" rx="112" fill="{VERDE}"/><g transform="translate(36 36) scale(.84)">{escuro}</g>'),
}
for n, c in arquivos.items():
    (SAIDA / n).write_text(c, encoding="utf-8")
print("\n".join(arquivos))
