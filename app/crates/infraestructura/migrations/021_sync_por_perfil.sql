CREATE TABLE partes_grupo_pendientes_nueva (
    perfil_id TEXT NOT NULL REFERENCES perfiles_locales(id),
    id_evento TEXT NOT NULL,
    grupo_id TEXT NOT NULL,
    gasto_id TEXT NOT NULL,
    concepto TEXT NOT NULL,
    fecha TEXT NOT NULL,
    moneda TEXT NOT NULL,
    monto_parte INTEGER NOT NULL,
    incluye_redondeo INTEGER NOT NULL CHECK (incluye_redondeo IN (0, 1)),
    posicion_cursor INTEGER NOT NULL,
    recibido_en TEXT NOT NULL,
    PRIMARY KEY (perfil_id, id_evento)
);

INSERT INTO partes_grupo_pendientes_nueva (
    id_evento, perfil_id, grupo_id, gasto_id, concepto, fecha, moneda,
    monto_parte, incluye_redondeo, posicion_cursor, recibido_en
)
SELECT
    id_evento, 'perfil-legado', grupo_id, gasto_id, concepto, fecha, moneda,
    monto_parte, incluye_redondeo, posicion_cursor, recibido_en
FROM partes_grupo_pendientes;

DROP TABLE partes_grupo_pendientes;
ALTER TABLE partes_grupo_pendientes_nueva RENAME TO partes_grupo_pendientes;

CREATE INDEX idx_partes_grupo_pendientes_perfil
    ON partes_grupo_pendientes(perfil_id, grupo_id, posicion_cursor);

CREATE TABLE cola_gastos_grupo_nueva (
    idempotency_key TEXT PRIMARY KEY,
    perfil_id TEXT NOT NULL REFERENCES perfiles_locales(id),
    grupo_id TEXT NOT NULL,
    moneda TEXT NOT NULL,
    datos_json TEXT NOT NULL CHECK (json_valid(datos_json)),
    estado TEXT NOT NULL CHECK (estado IN ('pendiente', 'rechazado')),
    motivo TEXT,
    orden INTEGER NOT NULL,
    creado_en TEXT NOT NULL
);

INSERT INTO cola_gastos_grupo_nueva (
    idempotency_key, perfil_id, grupo_id, moneda, datos_json, estado,
    motivo, orden, creado_en
)
SELECT
    idempotency_key, 'perfil-legado', grupo_id, moneda, datos_json, estado,
    motivo, orden, creado_en
FROM cola_gastos_grupo;

DROP TABLE cola_gastos_grupo;
ALTER TABLE cola_gastos_grupo_nueva RENAME TO cola_gastos_grupo;

CREATE INDEX idx_cola_gastos_perfil_orden
    ON cola_gastos_grupo(perfil_id, orden);
