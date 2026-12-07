"""Renders scripts-v1.jsonl to 16 kHz mono PCM16 wav: /out/clean/<id>.wav and /out/noisy/<id>.wav (20 dB SNR, fixed seed).
Usage: render.py /in/scripts-v1.jsonl /out"""
import json
import pathlib
import subprocess
import sys
import wave

from piper import PiperVoice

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
    noisy = out / "noisy" / f"{row['id']}.wav"
    subprocess.run(["ffmpeg", "-y", "-loglevel", "error", "-i", str(clean), "-f", "lavfi", "-i", "anoisesrc=color=white:seed=7:amplitude=0.05",
                    "-filter_complex", "[1:a]volume=0.1[n];[0:a][n]amix=inputs=2:duration=first:normalize=0", "-ar", "16000", "-ac", "1", "-c:a", "pcm_s16le", str(noisy)], check=True)
    raw.unlink()
