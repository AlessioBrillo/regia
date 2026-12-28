# OCR-01, version 2: the photo is corrected before it is read

Date frozen: 2026-12-27, after [version 1](rules-ocr-v1.md) missed its exit and before the run below. Status: **frozen**.

The photo is turned to grey, its light evened out, its lines straightened and its ink made black on white, on the phone,
with the calls and the defaults of the Android library that carries Tesseract: `backgroundNormMorph`, `findSkew`, `rotate`,
`sauvolaBinarizeTiled`. The choice was made on the 20 photos of version 1, which it reads all; those no longer count.

- **Set:** 20 other sheets, spoiled in the same way with another seed (`SHEETS_2` in
  [`measure.py`](../../../spikes/ocr01/measure.py)). Nobody has read them before the run.
- **Pass and exit:** as in version 1, at least 16 of 20.
- **One run.** If it is missed, nothing is built and the owner is asked.

## Result, 2026-12-27

Same engine and model as version 1, Leptonica 1.82: **20 of 20, the exit is met.** The first start of the run was stopped by
a time limit before it printed anything and was started again unchanged: sheets and seed are fixed.

Next: real sheets on a phone (HT-10). The app then proposes the title and the lines with a date
([`sheet.rs`](../../../core/assist/src/sheet.rs)), and the person reads them before sending.
