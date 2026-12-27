# OCR-01: can the phone read a sheet somebody photographed?

Date frozen: 2026-12-27, before the first run. Status: **frozen**; a change is a new file.

A school notice or an invitation should become an appointment without the picture leaving the phone. ML Kit was refused by
the owner because it sends usage data (ADR-010); the engine measured is Tesseract with the Italian `tessdata_fast` model,
2.7 MB, which an app can carry.

## Set and score

[`measure.py`](../../../spikes/ocr01/measure.py) draws 20 invented sheets and spoils them like a photo taken by hand: 7
straight, 7 askew (rotation and perspective), 6 in poor light (dim, one side darker, a shadow, grain, blur). The random
seed is fixed.

- **Pass:** the title, the day and the time are in the text read, letter for letter, spaces and capitals aside.
- **Exit:** at least 16 of 20. Below that nothing is built and the owner is asked again (roadmap, MVP-11 step 5).

The engine reads the picture as it is. A correction of the picture before reading may be added only if the exit is missed,
and is then a new version of this file.

## Limits

The photos are simulated: a crumpled sheet, handwriting, a glossy page and a real camera are not in the set. The trial on
a phone (HT-10) reads real sheets. Debian's Tesseract is 5.3; the app's library carries 5.5 with the same model.

## Result, 2026-12-27

Tesseract 5.3.0, `tessdata_fast` 4.1.0 (`ita`, sha256 `b8f89e1e…`): **10 of 20, the exit is missed.** Straight 7 of 7, askew 1 of
7, poor light 2 of 6. What was missed was a date or a title with one letter wrong, or a whole askew page. The correction
these rules allow is [version 2](rules-ocr-v2.md).
