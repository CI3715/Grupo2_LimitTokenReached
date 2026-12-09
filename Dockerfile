FROM python:3.11-slim

ENV PYTHONDONTWRITEBYTECODE=1 \
    PYTHONUNBUFFERED=1 \
    PYTHONPATH=/app/servidor/src

WORKDIR /app

COPY servidor/pyproject.toml servidor/pyproject.toml
COPY servidor/src servidor/src

RUN python -m pip install --no-cache-dir ./servidor \
    && groupadd --system app \
    && useradd --system --gid app --home-dir /home/app app \
    && mkdir -p /app/servidor/data \
    && chown -R app:app /app

COPY servidor/alembic.ini servidor/alembic.ini
COPY servidor/migrations servidor/migrations

WORKDIR /app/servidor
USER app

EXPOSE 8000

CMD ["sh", "-c", "exec uvicorn cuentas_claras.app.main:app --host 0.0.0.0 --port ${PORT:-8000}"]
