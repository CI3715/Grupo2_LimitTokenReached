DROP INDEX IF EXISTS ux_categoria_tipo_nombre;

CREATE UNIQUE INDEX IF NOT EXISTS ux_categoria_tipo_padre_nombre
ON categoria (tipo, COALESCE(padre_id, ''), lower(trim(nombre)));

CREATE TRIGGER IF NOT EXISTS categoria_max_dos_niveles_insert
BEFORE INSERT ON categoria
WHEN NEW.padre_id IS NOT NULL
BEGIN
    SELECT CASE
        WHEN NOT EXISTS (
            SELECT 1 FROM categoria padre
            WHERE padre.id = NEW.padre_id
              AND padre.padre_id IS NULL
              AND padre.tipo = NEW.tipo
        )
        THEN RAISE(ABORT, 'La categoría padre debe ser una raíz del mismo tipo.')
    END;
END;

CREATE TRIGGER IF NOT EXISTS categoria_max_dos_niveles_update
BEFORE UPDATE OF padre_id, tipo ON categoria
WHEN NEW.padre_id IS NOT NULL
BEGIN
    SELECT CASE
        WHEN NOT EXISTS (
            SELECT 1 FROM categoria padre
            WHERE padre.id = NEW.padre_id
              AND padre.id <> NEW.id
              AND padre.padre_id IS NULL
              AND padre.tipo = NEW.tipo
        )
        THEN RAISE(ABORT, 'La categoría padre debe ser una raíz del mismo tipo.')
    END;
END;
