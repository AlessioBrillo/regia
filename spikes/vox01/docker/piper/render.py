"""Renders scripts-v1.jsonl to 16 kHz mono PCM16 wav: /out/clean/<id>.wav and /out/noisy/<id>.wav (20 dB SNR, fixed seed).
Usage: render.py /in/scripts-v1.jsonl /out"""
import json
import pathlib
import subprocess
import sys
import wave

import numpy as np
from piper import PiperVoice

SNR_DB = 20


def add_noise(src, dst):
    """White noise (seed 7) scaled so that the whole-file signal power over noise power is SNR_DB."""
    with wave.open(str(src), "rb") as w:
        params = w.getparams()
        signal = np.frombuffer(w.readframes(params.nframes), dtype="<i2").astype(np.float64)
    noise = np.random.default_rng(7).standard_normal(signal.size)
    noise *= np.sqrt(np.mean(signal**2) / (np.mean(noise**2) * 10 ** (SNR_DB / 10)))
    with wave.open(str(dst), "wb") as w:
        w.setparams(params)
        w.writeframes(np.clip(np.round(signal + noise), -32768, 32767).astype("<i2").tobytes())


VOICES = {"it": "/voices/it_IT-paola-medium.onnx", "en": "/voices/en_US-lessac-medium.onnx"}
scripts, out = pathlib.Path(sys.argv[1]), pathlib.Path(sys.argv[2])
voices = {lang: PiperVoice.load(path) for lang, path in VOICES.items()}
for cond in ("clean", "noisy"):
    (out / cond).mkdir(parents=True, exist_ok=True)
for line in scripts.read_text(encoding="utf-8").splitlines():
    row = json.loads(line)
    raw = out / f"{row['id']}.raw.wav"
    with wave.open(str(raw), "wb") as w:
        voices[row["lang"]].synthesize_wav(row["text"], w)
    clean = out / "clean" / f"{row['id']}.wav"
    subprocess.run(["ffmpeg", "-y", "-loglevel", "error", "-i", str(raw), "-ar", "16000", "-ac", "1", "-c:a", "pcm_s16le", str(clean)], check=True)
    add_noise(clean, out / "noisy" / f"{row['id']}.wav")
    raw.unlink()
