# VOX-01 test-set audio: offline TTS. Built once with a network; voices are downloaded at build time.
FROM python:3.12-slim@sha256:5b5fe805d367f8f5a359ded6ab2652b7f9a206453ee6ee789c0045ba6ec15016
RUN apt-get update && apt-get install -y --no-install-recommends ffmpeg && rm -rf /var/lib/apt/lists/*
RUN pip install --no-cache-dir piper-tts==1.9.0
RUN python3 -m piper.download_voices it_IT-paola-medium en_US-lessac-medium --download-dir /voices
COPY render.py /app/render.py
ENTRYPOINT ["python3", "/app/render.py"]
