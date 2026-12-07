# VOX-01 test-set audio: offline TTS. Built once with a network; voices are downloaded at build time.
FROM python:3.12-slim
RUN apt-get update && apt-get install -y --no-install-recommends ffmpeg && rm -rf /var/lib/apt/lists/*
RUN pip install --no-cache-dir piper-tts
RUN python3 -m piper.download_voices it_IT-paola-medium en_US-lessac-medium --download-dir /voices
COPY render.py /app/render.py
ENTRYPOINT ["python3", "/app/render.py"]
