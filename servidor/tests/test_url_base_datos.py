import pytest

from cuentas_claras.infraestructura.url_base_datos import normalizar_url_base_datos


@pytest.mark.parametrize(
    ("url", "esperada"),
    [
        (
            "postgres://user:pass@db.example/app",
            "postgresql+psycopg://user:pass@db.example/app",
        ),
        (
            "postgresql://user:pass@db.example/app",
            "postgresql+psycopg://user:pass@db.example/app",
        ),
        (
            "postgresql+psycopg://user:pass@db.example/app",
            "postgresql+psycopg://user:pass@db.example/app",
        ),
        ("sqlite:///local.db", "sqlite:///local.db"),
    ],
)
def test_normaliza_esquemas_de_postgres_para_psycopg3(url: str, esperada: str) -> None:
    assert normalizar_url_base_datos(url) == esperada
