"""Arma catalogo.tsv con las pinturas de la National Gallery of Art que sirven para la tele.

Datos CC0 de github.com/NationalGalleryOfArt/opendata. Uso: python armar-catalogo.py <carpeta con objects.csv y
published_images.csv>. Deja sólo pinturas de acceso libre, apaisadas y de 1280 o más de ancho.
"""
import csv, html, re, sys
from pathlib import Path

csv.field_size_limit(10**9)
DE = Path(sys.argv[1])
TEMAS = {
    "Paisajes": r"landscape|valley|hills?|countryside|meadow|fields?\b",
    "Mar": r"\bsea\b|ocean|coast|ships?\b|sailboats?|beach|harbor|waves?\b|shore",
    "Montañas": r"mountains?|cliffs?|\balps?\b|peaks?\b",
    "Ríos y lagos": r"rivers?\b|lake\b|stream\b|pond\b|waterfall|canal\b",
    "Bosques": r"forest|woods\b|woodland|grove",
    "Ciudades": r"\bcity\b|street|buildings|venice|paris\b|cityscape|town\b",
    "Flores y naturaleza muerta": r"flowers?\b|bouquet|still life|fruit|vase",
    "Noche y atardecer": r"night|moonlight|moonlit|sunset|dusk|twilight|\bmoon\b",
    "Invierno": r"snow|winter|\bice\b|frozen",
    "Animales": r"horses?\b|dogs?\b|cattle|cows?\b|birds?\b|sheep",
}
TEMAS = {k: re.compile(v, re.I) for k, v in TEMAS.items()}

obras = {}
with open(DE / "objects.csv", encoding="utf-8", newline="") as f:
    for r in csv.DictReader(f):
        if r["classification"] == "Painting" and r["isvirtual"] != "1":
            obras[r["objectid"]] = r

filas = {}
with open(DE / "published_images.csv", encoding="utf-8", newline="") as f:
    for r in csv.DictReader(f):
        o = obras.get(r["depictstmsobjectid"])
        if not o or r["openaccess"] != "1" or r["viewtype"] != "primary":
            continue
        an, al = int(r["width"] or 0), int(r["height"] or 0)
        if al == 0 or an < 1280 or not 1.25 <= an / al <= 2.6:
            continue
        limpio = lambda t: re.sub(r"\s+", " ", re.sub(r"<[^>]+>", "", html.unescape(t))).strip()
        titulo, autor = limpio(o["title"]), limpio(o["attribution"])
        dice = titulo + " " + r["assistivetext"]
        temas = [str(i) for i, x in enumerate(TEMAS.values()) if x.search(dice)]
        filas[o["objectid"]] = (r["uuid"], titulo, autor, limpio(o["displaydate"]), str(an), str(al), ",".join(temas))

orden = sorted(filas.values(), key=lambda x: (x[2], x[3], x[1]))
sale = Path(__file__).with_name("catalogo.tsv")
sale.write_text("".join("\t".join(x) + "\n" for x in orden), encoding="utf-8", newline="\n")
print(len(orden), "obras,", sale.stat().st_size // 1024, "KB")
for i, t in enumerate(TEMAS):
    print(" ", t, sum(str(i) in x[6].split(",") for x in orden))
