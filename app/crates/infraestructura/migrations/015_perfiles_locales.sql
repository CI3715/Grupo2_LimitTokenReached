CREATE TABLE IF NOT EXISTS perfiles_locales (
    id TEXT PRIMARY KEY,
    usuario_auth_id TEXT UNIQUE,
    creado_en TEXT NOT NULL
);

INSERT OR IGNORE INTO perfiles_locales (id, usuario_auth_id, creado_en)
VALUES ('perfil-legado', NULL, '0001-01-01T00:00:00Z');

CREATE TABLE IF NOT EXISTS cuenta_propietario (
    cuenta_id TEXT PRIMARY KEY,
    perfil_id TEXT NOT NULL REFERENCES perfiles_locales(id)
);

INSERT OR IGNORE INTO cuenta_propietario (cuenta_id, perfil_id)
SELECT id, 'perfil-legado' FROM cuenta;

CREATE TABLE IF NOT EXISTS categoria_propietario (
    categoria_id TEXT PRIMARY KEY,
    perfil_id TEXT NOT NULL REFERENCES perfiles_locales(id)
);

INSERT OR IGNORE INTO categoria_propietario (categoria_id, perfil_id)
SELECT id, 'perfil-legado'
FROM categoria
WHERE id NOT IN (
    '00000000-0000-0000-0000-000000000001',
    '00000000-0000-0000-0000-000000000002',
    '00000000-0000-0000-0000-000000000003',
    '00000000-0000-0000-0000-000000000004',
    '00000000-0000-0000-0000-000000000005',
    '00000000-0000-0000-0000-000000000006',
    '00000000-0000-0000-0000-000000000007',
    '00000000-0000-0000-0000-000000000008',
    '00000000-0000-0000-0000-000000000009',
    '00000000-0000-0000-0000-00000000000a',
    '00000000-0000-0000-0000-00000000000b'
);

ALTER TABLE categoria
ADD COLUMN creada_en TEXT NOT NULL DEFAULT '0001-01-01T00:00:00Z';

CREATE TABLE IF NOT EXISTS evento_perfil (
    evento_id TEXT PRIMARY KEY,
    perfil_id TEXT NOT NULL REFERENCES perfiles_locales(id)
);

INSERT OR IGNORE INTO evento_perfil (evento_id, perfil_id)
SELECT id, 'perfil-legado' FROM eventos;

CREATE TABLE IF NOT EXISTS decisiones_migracion_perfil (
    perfil_id TEXT PRIMARY KEY REFERENCES perfiles_locales(id),
    resultado TEXT NOT NULL CHECK (resultado IN ('asignada', 'conservada'))
);

CREATE TABLE cuenta_por_grupo_nueva (
    perfil_id TEXT NOT NULL REFERENCES perfiles_locales(id),
    grupo_id TEXT NOT NULL,
    cuenta_id TEXT NOT NULL,
    moneda TEXT NOT NULL,
    actualizada_en TEXT NOT NULL,
    PRIMARY KEY (perfil_id, grupo_id),
    FOREIGN KEY (cuenta_id) REFERENCES cuenta(id)
);

INSERT INTO cuenta_por_grupo_nueva (perfil_id, grupo_id, cuenta_id, moneda, actualizada_en)
SELECT 'perfil-legado', grupo_id, cuenta_id, moneda, actualizada_en
FROM cuenta_por_grupo;

DROP TABLE cuenta_por_grupo;
ALTER TABLE cuenta_por_grupo_nueva RENAME TO cuenta_por_grupo;

INSERT OR IGNORE INTO meta (clave, valor)
VALUES ('perfil_activo', 'perfil-legado');
