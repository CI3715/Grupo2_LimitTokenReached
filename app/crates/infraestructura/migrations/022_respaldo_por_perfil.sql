CREATE TABLE IF NOT EXISTS destino_respaldo_perfil (
    perfil_id TEXT PRIMARY KEY REFERENCES perfiles_locales(id),
    tipo TEXT NOT NULL CHECK (tipo IN ('carpeta', 'git')),
    ruta_o_url TEXT NOT NULL,
    ruta_llave_ssh TEXT,
    tiene_frase_llave INTEGER NOT NULL DEFAULT 0 CHECK (tiene_frase_llave IN (0, 1)),
    actualizado_en TEXT NOT NULL
);
