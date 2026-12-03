DROP INDEX IF EXISTS ux_categoria_tipo_nombre;
DROP INDEX IF EXISTS ux_categoria_tipo_padre_nombre;

CREATE INDEX IF NOT EXISTS idx_categoria_tipo_padre_archivada_nombre
    ON categoria (tipo, padre_id, archivada, lower(trim(nombre)));
