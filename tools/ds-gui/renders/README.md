# I render della GUI: desktop e Android

Le tavole di progetto della GUI, disegnate tra l'11 e il 14 novembre 2026 nell'artifact
di design "Calcio Vero - Deep Simulator · proposte GUI"
(https://claude.ai/artifact/GoUVHPGpQDGy1iVqFXAQdi). Qui ne teniamo una copia nella repo
perché restino accanto al codice.

**Attenzione:** le tavole sono di prima della vista 2.5D (14 novembre). Il campo con i
pallini numerati, lo zoom e il trascinamento sono descritti in `../DESIGN.md`, che resta
il riferimento. Queste tavole fissano la disposizione: la lavagna, i post-it, la barra di
sistema, il cassetto su Android.

## Le scelte del maintainer

| Dove | Scelta | Tavola | Schermata |
|---|---|---|---|
| Desktop | La lavagna tattica con i post-it e la barra di sistema | `src/Lavagna.dc.html` | `png/Lavagna.png` (1440×900) |
| Android verticale, partita | A: la lavagna e il cassetto | `src/Android-A-partita.dc.html` | `png/Android-A-partita.png` (390×844) |
| Android verticale, settimana | A: la lavagna e il cassetto | `src/Android-A-settimana.dc.html` | `png/Android-A-settimana.png` (390×844) |
| Android orizzontale, partita | C: la lavagna al centro | `src/Android-C-partita.dc.html` | `png/Android-C-partita.png` (844×390) |

Le altre tavole sono le proposte scartate o di contorno, tenute per memoria:
`A-Lavagna`, `A-Rosa`, `Main` (la prima proposta A), `Bacheca` (post-it liberi),
`Pannelli` (interfaccia tutta personalizzabile), `Analisi` (stile video-analisi),
`Android-B-*` (un post-it alla volta), `Android-C-settimana`, `Loghi` (le tre varianti
del logo). `src/canvas.json` è la disposizione della tela con le note del maintainer.

## Come rigenerare le schermate

Le tavole `.dc.html` girano nell'editor di design, che fornisce `support.js`. Per le
schermate usiamo un mini runtime statico (`shim.js`: niente interazione, solo lo stato
iniziale di ogni tavola) e Playwright:

```bash
pip install playwright && python -m playwright install chromium
python tools/ds-gui/renders/shot.py tools/ds-gui/renders/src tools/ds-gui/renders/png
```

Le schermate escono a densità 2× (per esempio 2880×1800 per il desktop). La tavola
desktop mostra lo stato iniziale, la settimana di giovedì; la partita si apre dal
pulsante nell'editor.
