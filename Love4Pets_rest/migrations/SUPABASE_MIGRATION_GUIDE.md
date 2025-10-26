# 🐘 Guía de Migración en Supabase

## 📋 Cómo Aplicar los Cambios en Supabase

Tienes **3 opciones** para aplicar la migración en Supabase:

---

## ✅ **Opción 1: SQL Editor de Supabase (Recomendado)**

### Pasos:

1. **Acceder al Dashboard de Supabase**
   - Ve a https://supabase.com/dashboard
   - Selecciona tu proyecto Love4Pets

2. **Abrir SQL Editor**
   - En el menú lateral, click en **SQL Editor**
   - O ve directamente: `https://supabase.com/dashboard/project/[TU_PROJECT_ID]/sql`

3. **Crear Nueva Query**
   - Click en el botón **"New query"**
   - Dale un nombre: `add_roles_and_refugio_system`

4. **Copiar el Script SQL**
   - Abre el archivo: `migrations/add_roles_and_refugio_management.sql`
   - Copia TODO el contenido
   - Pégalo en el editor de Supabase

5. **Ejecutar**
   - Click en el botón **"Run"** o presiona `Ctrl + Enter`
   - Espera a que termine (verás mensajes de éxito)

6. **Verificar**
   - Al final del script hay queries de verificación
   - Deberías ver:
     - Columnas agregadas correctamente
     - Conteo de usuarios por rol
     - Conteo de animales por estado

---

## ✅ **Opción 2: Table Editor de Supabase (Más Visual)**

Si prefieres hacerlo manualmente columna por columna:

### 📝 **Tabla `usuario`**

1. Ve a **Table Editor** → Tabla `usuario`
2. Click en **"Add column"**

**Columna 1:**
- Name: `rol`
- Type: `varchar`
- Length: `20`
- Default value: `'normal'`
- Nullable: ✅ Yes

**Columna 2:**
- Name: `id_refugio`
- Type: `uuid`
- Foreign key: ✅ Yes
  - Related table: `refugio`
  - Related column: `id_refugio`
  - On delete: `SET NULL`
- Nullable: ✅ Yes

### 📝 **Tabla `adopcion`**

1. Ve a **Table Editor** → Tabla `adopcion`
2. Agregar estas 5 columnas:

**Columna 1:**
- Name: `nombre_solicitante`
- Type: `varchar`
- Length: `255`
- Nullable: ✅ Yes

**Columna 2:**
- Name: `email_solicitante`
- Type: `varchar`
- Length: `255`
- Nullable: ✅ Yes

**Columna 3:**
- Name: `telefono_solicitante`
- Type: `varchar`
- Length: `50`
- Nullable: ✅ Yes

**Columna 4:**
- Name: `direccion_solicitante`
- Type: `text`
- Nullable: ✅ Yes

**Columna 5:**
- Name: `mensaje`
- Type: `text`
- Nullable: ✅ Yes

### 📝 **Tabla `animal`**

Verificar que ya existe la columna `estado_adopcion`:
- Si NO existe, agregar:
  - Name: `estado_adopcion`
  - Type: `varchar`
  - Length: `50`
  - Nullable: ✅ Yes

---

## ✅ **Opción 3: Conexión Directa con psql (Avanzado)**

Si tienes `psql` instalado:

```bash
# Obtener connection string de Supabase
# Dashboard → Settings → Database → Connection string

# Ejecutar migración
psql "postgresql://postgres:[TU_PASSWORD]@[TU_HOST]:5432/postgres" -f migrations/add_roles_and_refugio_management.sql
```

---

## 🔍 **Verificación Post-Migración**

Después de aplicar los cambios, ejecuta estas queries en el **SQL Editor**:

### 1. Verificar Columnas Agregadas
```sql
SELECT 
    table_name,
    column_name,
    data_type,
    is_nullable,
    column_default
FROM information_schema.columns
WHERE table_name IN ('usuario', 'adopcion', 'animal')
  AND column_name IN ('rol', 'id_refugio', 'nombre_solicitante', 
                       'email_solicitante', 'telefono_solicitante', 
                       'direccion_solicitante', 'mensaje', 'estado_adopcion')
ORDER BY table_name, ordinal_position;
```

**Resultado esperado:**
```
table_name | column_name              | data_type        | is_nullable | column_default
-----------+--------------------------+------------------+-------------+----------------
adopcion   | direccion_solicitante    | text             | YES         | NULL
adopcion   | email_solicitante        | character varying| YES         | NULL
adopcion   | mensaje                  | text             | YES         | NULL
adopcion   | nombre_solicitante       | character varying| YES         | NULL
adopcion   | telefono_solicitante     | character varying| YES         | NULL
animal     | estado_adopcion          | character varying| YES         | NULL
usuario    | id_refugio               | uuid             | YES         | NULL
usuario    | rol                      | character varying| YES         | 'normal'
```

### 2. Ver Usuarios por Rol
```sql
SELECT 
    COALESCE(rol, 'sin_rol') AS rol,
    COUNT(*) AS cantidad
FROM usuario
GROUP BY rol;
```

### 3. Ver Animales por Estado
```sql
SELECT 
    COALESCE(estado_adopcion, 'sin_estado') AS estado_adopcion,
    COUNT(*) AS cantidad
FROM animal
GROUP BY estado_adopcion;
```

---

## 🎯 **Datos de Prueba (Opcional)**

Una vez aplicada la migración, puedes crear datos de ejemplo:

```sql
-- 1. Crear un usuario admin
INSERT INTO usuario (id_usuario, nombre, email, contrasenia, rol, fecha_registro)
VALUES (
    gen_random_uuid(),
    'Admin Love4Pets',
    'admin@love4pets.com',
    'admin123',  -- Cambiar en producción
    'admin',
    CURRENT_DATE
)
ON CONFLICT (email) DO NOTHING;

-- 2. Crear un refugio de ejemplo
INSERT INTO refugio (id_refugio, nombre, direccion, telefono, descripcion)
VALUES (
    gen_random_uuid(),
    'Refugio Esperanza Quito',
    'Av. 6 de Diciembre N34-120, Quito',
    '+593987654321',
    'Refugio dedicado al cuidado de animales abandonados en Quito'
)
RETURNING id_refugio;  -- Guarda este UUID

-- 3. Crear usuario refugio (usa el id_refugio del paso anterior)
    INSERT INTO usuario (id_usuario, nombre, email, contrasenia, rol, id_refugio, fecha_registro)
    VALUES (
        gen_random_uuid(),
        'Usuario Refugio Esperanza',
        'refugio@esperanza.com',
        'refugio123',  -- Cambiar en producción
        'refugio',
        'PEGA_AQUI_EL_UUID_DEL_REFUGIO',  -- Del paso 2
        CURRENT_DATE
    )
    ON CONFLICT (email) DO NOTHING;

-- 4. Crear un animal sin refugio (para probar "Animales Pendientes")
INSERT INTO animal (id_animal, nombre, id_especie, edad, estado, descripcion, estado_adopcion)
SELECT 
    gen_random_uuid(),
    'Max',
    (SELECT id_especie FROM especie WHERE nombre = 'Perro' LIMIT 1),
    '2 años',
    'sano',
    'Perro encontrado en la calle, necesita refugio urgente',
    'sin_refugio';
```

---

## 🔐 **Configuración de Row Level Security (RLS)**

Después de la migración, es recomendable configurar políticas de seguridad:

### En SQL Editor de Supabase:

```sql
-- Habilitar RLS en las tablas
ALTER TABLE usuario ENABLE ROW LEVEL SECURITY;
ALTER TABLE adopcion ENABLE ROW LEVEL SECURITY;
ALTER TABLE animal ENABLE ROW LEVEL SECURITY;

-- Política: Usuarios pueden ver su propio perfil
CREATE POLICY "usuarios_ver_propio_perfil" ON usuario
FOR SELECT USING (auth.uid() = id_usuario::text);

-- Política: Usuarios refugio ven animales de su refugio
CREATE POLICY "refugios_ver_sus_animales" ON animal
FOR SELECT USING (
    EXISTS (
        SELECT 1 FROM usuario 
        WHERE usuario.id_refugio = animal.id_refugio 
        AND auth.uid() = usuario.id_usuario::text
    )
);

-- Política: Todos pueden ver animales disponibles
CREATE POLICY "todos_ver_animales_disponibles" ON animal
FOR SELECT USING (estado_adopcion IN ('disponible', 'en_proceso'));

-- Política: Refugios ven solicitudes de sus animales
CREATE POLICY "refugios_ver_sus_solicitudes" ON adopcion
FOR SELECT USING (
    EXISTS (
        SELECT 1 FROM publicacion p
        JOIN animal a ON p.id_animal = a.id_animal
        JOIN usuario u ON u.id_refugio = a.id_refugio
        WHERE p.id_publicacion = adopcion.id_publicacion
        AND auth.uid() = u.id_usuario::text
    )
);
```

---

## ⚠️ **Troubleshooting**

### Error: "column already exists"
- **Solución:** Las columnas ya fueron agregadas. Verifica con:
  ```sql
  SELECT column_name FROM information_schema.columns 
  WHERE table_name = 'usuario';
  ```

### Error: "permission denied"
- **Solución:** Tu usuario de Supabase debe tener permisos de admin. Usa el usuario `postgres` que viene por defecto.

### Error: "relation does not exist"
- **Solución:** La tabla no existe. Asegúrate de estar en la base de datos correcta del proyecto.

### No veo los cambios en el backend
- **Solución:** Reinicia el servidor Rust después de la migración:
  ```bash
  cargo run
  ```

---

## 📊 **Vistas Útiles Creadas**

La migración crea estas vistas automáticamente:

### `v_animales_disponibles`
Ver todos los animales listos para adopción:
```sql
SELECT * FROM v_animales_disponibles;
```

### `v_animales_sin_refugio`
Ver animales que necesitan ser acogidos:
```sql
SELECT * FROM v_animales_sin_refugio;
```

### `v_adopciones_pendientes`
Ver solicitudes pendientes con toda la información:
```sql
SELECT * FROM v_adopciones_pendientes;
```

---

## ✅ **Checklist de Migración**

- [ ] Backup de la base de datos (opcional pero recomendado)
- [ ] Ejecutar script SQL en Supabase SQL Editor
- [ ] Verificar columnas agregadas
- [ ] Crear datos de prueba (admin, refugio, animal)
- [ ] Reiniciar backend Rust
- [ ] Probar endpoints con curl o Swagger
- [ ] Configurar RLS (opcional)
- [ ] Conectar frontend

---

## 🆘 **Soporte**

Si tienes problemas:

1. **Revisar logs de Supabase:**
   - Dashboard → Logs → SQL Logs

2. **Consultar estado de las tablas:**
   ```sql
   \d usuario
   \d adopcion
   \d animal
   ```

3. **Rollback (si algo sale mal):**
   ```sql
   -- Eliminar columnas agregadas
   ALTER TABLE usuario DROP COLUMN IF EXISTS rol;
   ALTER TABLE usuario DROP COLUMN IF EXISTS id_refugio;
   ALTER TABLE adopcion DROP COLUMN IF EXISTS nombre_solicitante;
   ALTER TABLE adopcion DROP COLUMN IF EXISTS email_solicitante;
   ALTER TABLE adopcion DROP COLUMN IF EXISTS telefono_solicitante;
   ALTER TABLE adopcion DROP COLUMN IF EXISTS direccion_solicitante;
   ALTER TABLE adopcion DROP COLUMN IF EXISTS mensaje;
   ```

---

**Estado**: ✅ **LISTO PARA EJECUTAR EN SUPABASE**

**Tiempo estimado**: 5-10 minutos
