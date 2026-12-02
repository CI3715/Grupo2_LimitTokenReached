CREATE TABLE IF NOT EXISTS presupuesto_evento (
    evento_id TEXT PRIMARY KEY REFERENCES eventos(id),
    perfil_id TEXT NOT NULL REFERENCES perfiles_locales(id),
    categoria_id TEXT NOT NULL REFERENCES categoria(id),
    mes TEXT NOT NULL,
    accion TEXT NOT NULL CHECK (accion IN ('definir', 'eliminar')),
    limite INTEGER,
    umbral_porcentaje INTEGER,
    moneda_base TEXT REFERENCES moneda(codigo),
    registrado_en TEXT NOT NULL,
    dispositivo TEXT NOT NULL,
    CHECK (
        (accion = 'definir' AND limite > 0 AND umbral_porcentaje BETWEEN 1 AND 99
         AND moneda_base IS NOT NULL)
        OR
        (accion = 'eliminar' AND limite IS NULL AND umbral_porcentaje IS NULL
         AND moneda_base IS NULL)
    )
);

CREATE INDEX IF NOT EXISTS idx_presupuesto_evento_perfil_categoria_mes
    ON presupuesto_evento (perfil_id, categoria_id, mes, registrado_en, dispositivo, evento_id);
