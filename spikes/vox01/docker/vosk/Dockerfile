# VOX-01 runtime B wrapper. Built once with a network (scripts/setup.sh); runs with --network none.
FROM python:3.12-slim
RUN pip install --no-cache-dir vosk==0.3.45
COPY transcribe.py /app/transcribe.py
ENTRYPOINT ["python3", "/app/transcribe.py"]
