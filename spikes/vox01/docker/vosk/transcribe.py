"""Prints one Vosk Result() JSON per line (Vosk returns indented JSON, so it is re-serialised) on stdout and `decode_ms=<n>` on stderr. Usage: transcribe.py MODEL WAV"""
import json
import sys
import time
import wave

from vosk import KaldiRecognizer, Model, SetLogLevel

SetLogLevel(-1)
model_dir, wav_path = sys.argv[1], sys.argv[2]
model = Model(model_dir)
with wave.open(wav_path, "rb") as wav:
    rec = KaldiRecognizer(model, wav.getframerate())
    rec.SetWords(True)
    start = time.perf_counter()
    while True:
        data = wav.readframes(4000)
        if not data:
            break
        if rec.AcceptWaveform(data):
            print(json.dumps(json.loads(rec.Result())), flush=True)
    print(json.dumps(json.loads(rec.FinalResult())), flush=True)
    print(f"decode_ms={(time.perf_counter() - start) * 1000:.1f}", file=sys.stderr)
