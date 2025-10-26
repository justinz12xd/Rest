-- ==============================================================
-- SCRIPT DE MIGRACIÓN: Sistema de Roles y Gestión de Refugios
-- Love4Pets - Base de Datos PostgreSQL
-- ==============================================================

-- Paso 1: Agregar columnas a la tabla usuario
-- ==============================================================
DO $$ 
BEGIN
    -- Agregar columna 'rol' si no existe
    IF NOT EXISTS (
        SELECT 1 FROM information_schema.columns 
        WHERE table_name='usuario' AND column_name='rol'
    ) THEN
        ALTER TABLE usuario ADD COLUMN rol VARCHAR(20) DEFAULT 'normal';
        COMMENT ON COLUMN usuario.rol IS 'Rol del usuario: normal, refugio, admin';
    END IF;

    -- Agregar columna 'id_refugio' si no existe
    IF NOT EXISTS (
        SELECT 1 FROM information_schema.columns 
        WHERE table_name='usuario' AND column_name='id_refugio'
    ) THEN
        ALTER TABLE usuario ADD COLUMN id_refugio UUID REFERENCES refugio(id_refugio) ON DELETE SET NULL;
        COMMENT ON COLUMN usuario.id_refugio IS 'ID del refugio asociado (solo para usuarios con rol refugio)';
    END IF;
END $$;

-- Paso 2: Agregar columnas a la tabla adopcion
-- ==============================================================
DO $$ 
BEGIN
    -- Agregar columna 'nombre_solicitante' si no existe
    IF NOT EXISTS (
        SELECT 1 FROM information_schema.columns 
        WHERE table_name='adopcion' AND column_name='nombre_solicitante'
    ) THEN
        ALTER TABLE adopcion ADD COLUMN nombre_solicitante VARCHAR(255);
        COMMENT ON COLUMN adopcion.nombre_solicitante IS 'Nombre completo del solicitante';
    END IF;

    -- Agregar columna 'email_solicitante' si no existe
    IF NOT EXISTS (
        SELECT 1 FROM information_schema.columns 
        WHERE table_name='adopcion' AND column_name='email_solicitante'
    ) THEN
        ALTER TABLE adopcion ADD COLUMN email_solicitante VARCHAR(255);
        COMMENT ON COLUMN adopcion.email_solicitante IS 'Email del solicitante';
    END IF;

    -- Agregar columna 'telefono_solicitante' si no existe
    IF NOT EXISTS (
        SELECT 1 FROM information_schema.columns 
        WHERE table_name='adopcion' AND column_name='telefono_solicitante'
    ) THEN
        ALTER TABLE adopcion ADD COLUMN telefono_solicitante VARCHAR(50);
        COMMENT ON COLUMN adopcion.telefono_solicitante IS 'Teléfono del solicitante';
    END IF;

    -- Agregar columna 'direccion_solicitante' si no existe
    IF NOT EXISTS (
        SELECT 1 FROM information_schema.columns 
        WHERE table_name='adopcion' AND column_name='direccion_solicitante'
    ) THEN
        ALTER TABLE adopcion ADD COLUMN direccion_solicitante TEXT;
        COMMENT ON COLUMN adopcion.direccion_solicitante IS 'Dirección completa del solicitante';
    END IF;

    -- Agregar columna 'mensaje' si no existe
    IF NOT EXISTS (
        SELECT 1 FROM information_schema.columns 
        WHERE table_name='adopcion' AND column_name='mensaje'
    ) THEN
        ALTER TABLE adopcion ADD COLUMN mensaje TEXT;
        COMMENT ON COLUMN adopcion.mensaje IS 'Mensaje del solicitante explicando por qué quiere adoptar';
    END IF;
END $$;

-- Paso 3: Actualizar valores en estado_adopcion de animal
-- ==============================================================
-- Asegurar que la columna estado_adopcion existe y tiene los valores correctos
DO $$ 
BEGIN
    -- Verificar si existe la columna estado_adopcion
    IF EXISTS (
        SELECT 1 FROM information_schema.columns 
        WHERE table_name='animal' AND column_name='estado_adopcion'
    ) THEN
        -- Actualizar animales sin refugio que tengan NULL
        UPDATE animal 
        SET estado_adopcion = 'sin_refugio' 
        WHERE id_refugio IS NULL AND estado_adopcion IS NULL;

        -- Actualizar animales con refugio pero sin estado
        UPDATE animal 
        SET estado_adopcion = 'disponible' 
        WHERE id_refugio IS NOT NULL AND estado_adopcion IS NULL;
    END IF;
END $$;

-- Paso 4: Crear índices para mejorar performance
-- ==============================================================
CREATE INDEX IF NOT EXISTS idx_usuario_rol ON usuario(rol);
CREATE INDEX IF NOT EXISTS idx_usuario_id_refugio ON usuario(id_refugio);
CREATE INDEX IF NOT EXISTS idx_animal_estado_adopcion ON animal(estado_adopcion);
CREATE INDEX IF NOT EXISTS idx_adopcion_estado ON adopcion(estado);

-- Paso 5: Agregar constraints de validación
-- ==============================================================
DO $$ 
BEGIN
    -- Constraint para validar roles permitidos
    IF NOT EXISTS (
        SELECT 1 FROM pg_constraint 
        WHERE conname = 'usuario_rol_check'
    ) THEN
        ALTER TABLE usuario 
        ADD CONSTRAINT usuario_rol_check 
        CHECK (rol IN ('normal', 'refugio', 'admin'));
    END IF;

    -- Constraint para asegurar que usuarios refugio tienen id_refugio
    -- (Se puede agregar después de migrar datos existentes)
    -- ALTER TABLE usuario 
    -- ADD CONSTRAINT usuario_refugio_must_have_id 
    -- CHECK (rol != 'refugio' OR id_refugio IS NOT NULL);
END $$;

-- Paso 6: Crear vistas útiles
-- ==============================================================

-- Vista de animales disponibles para adopción
CREATE OR REPLACE VIEW v_animales_disponibles AS
SELECT 
    a.*,
    r.nombre AS nombre_refugio,
    r.telefono AS telefono_refugio,
    e.nombre AS nombre_especie
FROM animal a
LEFT JOIN refugio r ON a.id_refugio = r.id_refugio
LEFT JOIN especie e ON a.id_especie = e.id_especie
WHERE a.estado_adopcion IN ('disponible', 'en_proceso')
ORDER BY a.nombre;

-- Vista de animales sin refugio
CREATE OR REPLACE VIEW v_animales_sin_refugio AS
SELECT 
    a.*,
    e.nombre AS nombre_especie
FROM animal a
LEFT JOIN especie e ON a.id_especie = e.id_especie
WHERE a.estado_adopcion = 'sin_refugio'
ORDER BY a.nombre;

-- Vista de solicitudes de adopción pendientes
CREATE OR REPLACE VIEW v_adopciones_pendientes AS
SELECT 
    ad.*,
    u.nombre AS nombre_usuario,
    u.email AS email_usuario,
    p.titulo AS titulo_publicacion,
    p.id_animal,
    a.nombre AS nombre_animal,
    r.id_refugio,
    r.nombre AS nombre_refugio
FROM adopcion ad
LEFT JOIN usuario u ON ad.id_usuario = u.id_usuario
LEFT JOIN publicacion p ON ad.id_publicacion = p.id_publicacion
LEFT JOIN animal a ON p.id_animal = a.id_animal
LEFT JOIN refugio r ON a.id_refugio = r.id_refugio
WHERE ad.estado = 'pendiente'
ORDER BY ad.fecha_adopcion DESC;

-- Paso 7: Datos de ejemplo (OPCIONAL - comentar en producción)
-- ==============================================================
/*
-- Crear un usuario administrador de ejemplo
INSERT INTO usuario (id_usuario, nombre, email, contrasenia, rol, fecha_registro)
VALUES (
    gen_random_uuid(),
    'Admin Love4Pets',
    'admin@love4pets.com',
    'admin123', -- En producción usar bcrypt hash
    'admin',
    CURRENT_DATE
)
ON CONFLICT (email) DO NOTHING;

-- Crear un refugio de ejemplo
INSERT INTO refugio (id_refugio, nombre, direccion, telefono, descripcion)
VALUES (
    gen_random_uuid(),
    'Refugio Esperanza',
    'Av. Principal 123, Quito',
    '+593987654321',
    'Refugio dedicado al cuidado de animales abandonados'
)
ON CONFLICT DO NOTHING;

-- Crear un usuario refugio asociado al refugio anterior
INSERT INTO usuario (id_usuario, nombre, email, contrasenia, rol, id_refugio, fecha_registro)
SELECT 
    gen_random_uuid(),
    'Usuario Refugio Esperanza',
    'refugio@esperanza.com',
    'refugio123', -- En producción usar bcrypt hash
    'refugio',
    r.id_refugio,
    CURRENT_DATE
FROM refugio r
WHERE r.nombre = 'Refugio Esperanza'
ON CONFLICT (email) DO NOTHING;
*/

-- ==============================================================
-- VERIFICACIÓN POST-MIGRACIÓN
-- ==============================================================

-- Verificar columnas agregadas
SELECT 
    table_name,
    column_name,
    data_type,
    is_nullable,
    column_default
FROM information_schema.columns
WHERE table_name IN ('usuario', 'adopcion', 'animal')
  AND column_name IN ('rol', 'id_refugio', 'nombre_solicitante', 'email_solicitante', 
                       'telefono_solicitante', 'direccion_solicitante', 'mensaje', 'estado_adopcion')
ORDER BY table_name, ordinal_position;

-- Contar usuarios por rol
SELECT 
    COALESCE(rol, 'sin_rol') AS rol,
    COUNT(*) AS cantidad
FROM usuario
GROUP BY rol;

-- Contar animales por estado de adopción
SELECT 
    COALESCE(estado_adopcion, 'sin_estado') AS estado_adopcion,
    COUNT(*) AS cantidad
FROM animal
GROUP BY estado_adopcion;

-- ==============================================================
-- FIN DE MIGRACIÓN
-- ==============================================================
