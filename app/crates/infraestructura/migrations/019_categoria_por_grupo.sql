-- Categoría por defecto de cada grupo, elegida localmente por el usuario.
-- Es configuración del dispositivo por perfil, no se sincroniza con el servidor.
CREATE TABLE IF NOT EXISTS categoria_por_grupo (
    perfil_id TEXT NOT NULL REFERENCES perfiles_locales(id),
    grupo_id TEXT NOT NULL,
    categoria_id TEXT NOT NULL REFERENCES categoria(id),
    actualizada_en TEXT NOT NULL,
    PRIMARY KEY (perfil_id, grupo_id)
);
