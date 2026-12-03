-- Credenciales locales para iniciar sesión sin conexión después del primer
-- inicio de sesión online. La contraseña nunca se guarda en texto plano:
-- `hash_contrasena` contiene un PHC string de Argon2id con su sal.
ALTER TABLE perfiles_locales ADD COLUMN correo TEXT;
ALTER TABLE perfiles_locales ADD COLUMN nombre_usuario TEXT;
ALTER TABLE perfiles_locales ADD COLUMN nombre_visible TEXT;
ALTER TABLE perfiles_locales ADD COLUMN fecha_alta TEXT;
ALTER TABLE perfiles_locales ADD COLUMN hash_contrasena TEXT;
ALTER TABLE perfiles_locales ADD COLUMN actualizado_en TEXT;

CREATE UNIQUE INDEX IF NOT EXISTS idx_perfiles_locales_correo
    ON perfiles_locales (lower(correo))
    WHERE correo IS NOT NULL;

-- Por defecto la sesión no se conserva: al reabrir la aplicación se vuelve al
-- perfil default y se exige correo y contraseña.
INSERT OR IGNORE INTO meta (clave, valor) VALUES ('persistir_sesion', '0');

-- Marca local de sesión autenticada, independiente de `perfil_activo`.
-- `perfil_activo` puede apuntar al perfil default sin que haya sesión.
INSERT OR IGNORE INTO meta (clave, valor) VALUES ('sesion_local', '0');

-- Evita volver a ofrecer automáticamente las cuentas default después de que
-- el usuario las adopte o decida omitirlas.
CREATE TABLE IF NOT EXISTS revision_cuentas_default (
    perfil_id TEXT PRIMARY KEY REFERENCES perfiles_locales(id),
    revisada_en TEXT NOT NULL,
    resultado TEXT NOT NULL CHECK (resultado IN ('adoptada', 'omitida'))
);
