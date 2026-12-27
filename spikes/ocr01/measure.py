"""OCR-01: does Tesseract read the title, the date and the time of a sheet somebody photographed?

Draws 20 invented sheets, spoils them like a photo taken by hand (7 straight, 7 askew, 6 in poor light) and reads them
with Tesseract and the Italian `tessdata_fast` model, the one an app can carry. A sheet passes when its three strings are
in the text, spaces aside. Rules and results: docs/experiments/ocr-01/. Version 1 reads the photo as it is; version 2
straightens it and evens out the light first, with the calls the Android library offers, on 20 other sheets.

    sh spikes/ocr01/run.sh v1 | v2
"""

import ctypes
import math

import random
import re
import subprocess
import sys
import tempfile
from pathlib import Path

import numpy as np
from PIL import Image, ImageDraw, ImageFilter, ImageFont

# (title, day, time, the other lines)
SHEETS = [
    ("Uscita didattica al museo", "giovedì 19 novembre", "8:15", "Istituto Comprensivo Alba|Circolare n. 41|Ritrovo davanti alla scuola. Portare il pranzo al sacco."),
    ("Colloqui con gli insegnanti", "martedì 24 novembre", "16:30", "Scuola Primaria Verdi|Si riceve su prenotazione, dieci minuti a famiglia."),
    ("Festa di compleanno di Sofia", "sabato 21 novembre", "15:00", "Ti aspetto nella sala della parrocchia!|Merenda e giochi per tutti."),
    ("Assemblea di condominio", "3 dicembre 2026", "20:45", "Condominio Le Rose|Ordine del giorno: lavori al tetto, varie ed eventuali."),
    ("Visita di controllo", "lunedì 30 novembre", "9:20", "Studio dentistico Bianchi|Si prega di avvisare in caso di ritardo."),
    ("Saggio di Natale", "18 dicembre 2026", "17:30", "Scuola di musica Note Libere|I ragazzi arrivano mezz'ora prima."),
    ("Sciopero del personale", "venerdì 27 novembre", "8:00", "Si informa che il servizio mensa non è garantito.|Le lezioni potrebbero non iniziare."),
    ("Riunione dei genitori", "mercoledì 2 dicembre", "18:00", "Asilo nido Arcobaleno|Presentazione delle attività dell'anno."),
    ("Consegna delle pagelle", "10 dicembre 2026", "17:15", "Aula magna, primo piano|È richiesta la presenza di un genitore."),
    ("Partita under 12", "domenica 22 novembre", "10:30", "Polisportiva San Marco|Campo sportivo comunale. Maglia bianca."),
    ("Lettura del contatore", "26 novembre 2026", "11:00", "Servizio idrico|Il tecnico passerà nella fascia indicata."),
    ("Vaccino antinfluenzale", "sabato 28 novembre", "9:45", "Ambulatorio di via Roma|Portare la tessera sanitaria."),
    ("Cena di classe", "venerdì 11 dicembre", "20:00", "Pizzeria Da Gino|Confermare entro lunedì alla rappresentante."),
    ("Mercatino della solidarietà", "domenica 13 dicembre", "14:30", "Cortile dell'oratorio|Si raccolgono torte e giochi usati."),
    ("Corso di nuoto", "lunedì 23 novembre", "17:00", "Piscina comunale|Cuffia obbligatoria, accappatoio e ciabatte."),
    ("Prova di evacuazione", "4 dicembre 2026", "10:15", "Circolare interna n. 58|Gli alunni usciranno in cortile."),
    ("Ritiro dei libri prenotati", "martedì 1 dicembre", "16:00", "Biblioteca civica|I libri restano da parte per una settimana."),
    ("Laboratorio di ceramica", "sabato 5 dicembre", "15:45", "Associazione Mani in Terra|Vestiti comodi, che si possono sporcare."),
    ("Interruzione della corrente", "25 novembre 2026", "13:30", "Avviso ai residenti|Non usare gli ascensori durante i lavori."),
    ("Spettacolo dei burattini", "domenica 6 dicembre", "16:15", "Teatro dei Piccoli|Ingresso libero fino a esaurimento posti."),
]
SHEETS_2 = [
    ("Gita al castello", "mercoledì 25 novembre", "7:50", "Scuola secondaria Manzoni|Partenza in pullman dal parcheggio. Rientro nel pomeriggio."),
    ("Incontro con il pediatra", "giovedì 3 dicembre", "18:30", "Consultorio familiare|Tema della serata: il sonno dei bambini."),
    ("Revisione della caldaia", "1 dicembre 2026", "14:15", "Avviso di intervento|È necessaria la presenza di un adulto in casa."),
    ("Torneo di pallavolo", "sabato 12 dicembre", "9:00", "Palestra di via Garibaldi|Le squadre si presentano già in divisa."),
    ("Riunione del consiglio", "lunedì 14 dicembre", "17:45", "Istituto Comprensivo Alba|Convocazione dei rappresentanti di classe."),
    ("Prelievo del sangue", "venerdì 4 dicembre", "7:30", "Laboratorio analisi|Presentarsi a digiuno con l'impegnativa."),
    ("Cresima dei ragazzi", "domenica 29 novembre", "11:15", "Parrocchia di San Giuseppe|Le famiglie sono attese mezz'ora prima."),
    ("Chiusura della strada", "24 novembre 2026", "8:30", "Comune di Montebello|Divieto di sosta su entrambi i lati."),
    ("Lezione di prova", "martedì 8 dicembre", "19:00", "Scuola di ballo Passo Doppio|Scarpe comode, ingresso gratuito."),
    ("Consegna del pacco dono", "19 dicembre 2026", "10:00", "Comitato di quartiere|Ritiro presso la sede con questo foglio."),
    ("Orientamento alle superiori", "sabato 28 novembre", "15:30", "Liceo Galilei|Visita dei laboratori con gli studenti."),
    ("Controllo degli occhiali", "giovedì 10 dicembre", "16:45", "Ottica Vista Chiara|Portare la prescrizione precedente."),
    ("Pulizia del giardino", "domenica 6 dicembre", "9:30", "Gruppo genitori|Guanti e rastrelli li portiamo noi."),
    ("Recita di fine anno", "17 dicembre 2026", "18:15", "Scuola dell'infanzia Girasole|Due posti per ogni bambino."),
    ("Sostituzione del contatore", "mercoledì 9 dicembre", "12:00", "Azienda elettrica|L'operatore mostrerà il tesserino."),
    ("Cineforum per famiglie", "venerdì 18 dicembre", "20:30", "Sala della biblioteca|Al termine, tisana e biscotti."),
    ("Iscrizioni al campo estivo", "2 dicembre 2026", "8:45", "Oratorio Don Bosco|Modulo compilato e firmato da un genitore."),
    ("Foto di classe", "lunedì 23 novembre", "10:20", "Scuola Primaria Verdi|Si consiglia una maglietta chiara."),
    ("Raccolta degli abiti usati", "sabato 19 dicembre", "14:00", "Croce Verde|Lasciare i sacchi chiusi davanti al portone."),
    ("Prove del coro", "martedì 15 dicembre", "17:20", "Accademia Bel Canto|Portare lo spartito e una bottiglia d'acqua."),
]
FONTS = ["DejaVuSans", "DejaVuSerif", "LiberationSans-Regular", "LiberationSerif-Regular", "DejaVuSansCondensed"]


def font(name, size):
    path = subprocess.run(["fc-match", "-f", "%{file}", name], capture_output=True, text=True, check=True).stdout
    return ImageFont.truetype(path, size)


def draw(i, sheet):
    title, day, time, rest = sheet
    name = FONTS[i % len(FONTS)]
    head, *body = rest.split("|")
    page = Image.new("L", (1240, 1000), 250)
    d = ImageDraw.Draw(page)
    y = 90
    for text, size in [(head, 34), (title, 58), (f"{day} alle ore {time}", 42), *[(b, 32) for b in body]]:
        words, line = text.split(), ""
        for w in [*words, None]:
            wide = w is not None and d.textlength(f"{line} {w}", font=font(name, size)) > 1060
            if w is None or wide:
                d.text((90, y), line.strip(), fill=35, font=font(name, size))
                y += int(size * 1.35)
                line = ""
            if w is not None:
                line += f" {w}"
        y += 26
    return page


def solve(src, dst):
    rows = []
    for (x, y), (u, v) in zip(dst, src):
        rows += [[x, y, 1, 0, 0, 0, -u * x, -u * y], [0, 0, 0, x, y, 1, -v * x, -v * y]]
    return np.linalg.solve(np.array(rows, float), np.array(src, float).reshape(8))


def spoil(page, kind, rng):
    w, h = page.size
    desk = Image.new("L", (w + 300, h + 300), 95)
    desk.paste(page, (150, 150))
    if kind == "askew":
        desk = desk.rotate(rng.uniform(4, 9) * rng.choice([-1, 1]), fillcolor=95, resample=Image.BICUBIC)
        W, H = desk.size
        j = lambda: rng.uniform(0, 0.07)
        corners = [(0, 0), (W, 0), (W, H), (0, H)]
        moved = [(W * j(), H * j()), (W * (1 - j()), H * j()), (W * (1 - j()), H * (1 - j())), (W * j(), H * (1 - j()))]
        desk = desk.transform(desk.size, Image.PERSPECTIVE, solve(corners, moved), Image.BICUBIC, fillcolor=95)
    a = np.asarray(desk, float)
    H, W = a.shape
    # Light falls from one side; in poor light there is little of it, a hand's shadow and grain.
    dim = kind == "dim"
    side = np.linspace(1.0, 0.45 if dim else 0.8, W)[None, :]
    a = a * side * (0.42 if dim else 1.0)
    if dim:
        yy, xx = np.mgrid[0:H, 0:W]
        shadow = ((xx - W * rng.uniform(0.3, 0.7)) / (W * 0.35)) ** 2 + ((yy - H) / (H * 0.7)) ** 2 < 1
        a = np.where(shadow, a * 0.7, a)
    a += np.random.default_rng(rng.randrange(2**32)).normal(0, 7 if dim else 3, a.shape)
    out = Image.fromarray(np.clip(a, 0, 255).astype("uint8")).filter(ImageFilter.GaussianBlur(1.0 if dim else 0.7))
    return out


def correct(src, dst):
    """Even light, straight lines, black on white: Leptonica with the defaults of Tesseract4Android 4.9.0."""
    lib = ctypes.CDLL("liblept.so.5")
    ptr, real, whole = ctypes.c_void_p, ctypes.c_float, ctypes.c_int

    def call(name, result, *kinds):
        f = getattr(lib, name)
        f.restype, f.argtypes = result, kinds
        return f

    grey = call("pixConvertTo8", ptr, ptr, whole)(call("pixRead", ptr, ctypes.c_char_p)(str(src).encode()), 0)
    even = call("pixBackgroundNormMorph", ptr, ptr, ptr, whole, whole, whole)(grey, None, 16, 3, 200)
    sauvola = call("pixSauvolaBinarizeTiled", whole, ptr, whole, real, whole, whole, ptr, ctypes.POINTER(ptr))
    find = call("pixFindSkewSweepAndSearch", whole, ptr, *[ctypes.POINTER(real)] * 2, whole, whole, real, real, real)
    turn = call("pixRotate", ptr, ptr, real, whole, whole, whole, whole)

    def binary(pix):
        out = ptr()
        sauvola(pix, 8, 0.35, 1, 1, None, ctypes.byref(out))
        return out

    angle, sure = real(), real()
    find(binary(even), ctypes.byref(angle), ctypes.byref(sure), 8, 4, 30.0, 5.0, 0.01)
    straight = turn(even, math.radians(angle.value), 1, 1, 0, 0)
    call("pixWrite", whole, ctypes.c_char_p, ptr, whole)(str(dst).encode(), binary(straight), 3)


def flat(text):
    return re.sub(r"\s+", " ", text).lower()


def main():
    data, version = sys.argv[1], sys.argv[2]
    sheets, seed = (SHEETS, 20261227) if version == "v1" else (SHEETS_2, 20261228)
    passed = 0
    rng = random.Random(seed)
    with tempfile.TemporaryDirectory() as tmp:
        for i, sheet in enumerate(sheets):
            kind = "straight" if i < 7 else "askew" if i < 14 else "dim"
            photo = Path(tmp) / f"{i:02}.jpg"
            spoil(draw(i, sheet), kind, rng).save(photo, quality=80)
            if version == "v2":
                correct(photo, photo.with_suffix(".png"))
                photo = photo.with_suffix(".png")
            run = ["tesseract", str(photo), "-", "--tessdata-dir", data, "-l", "ita", "--psm", "3"]
            text = flat(subprocess.run(run, capture_output=True, text=True, check=True).stdout)
            missing = [s for s in sheet[:3] if flat(s) not in text]
            passed += not missing
            print(f"{i + 1:2} {kind:8} {'ok' if not missing else 'missing: ' + ', '.join(missing)}")
    print(f"{version}: {passed}/20")


main()
