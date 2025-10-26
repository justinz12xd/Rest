# 🦀 Backend REST API - Sistema de Roles y Refugios

## 📋 Implementación Completada

Se ha implementado el sistema completo de autenticación y gestión de refugios en el backend REST de Rust.

---

## 🗂️ Archivos Creados/Modificados

### ✅ **Nuevos Archivos**

1. **`app/src/dto/auth_dto.rs`** - DTOs de autenticación
   - `LoginRequest` - Email + password
   - `RegisterRequest` - Registro de usuarios normales
   - `AuthResponse` - Respuesta con user + token
   - `UserInfo` - Información del usuario
   - `UserRole` enum - normal, refugio, admin
   - `CreateRefugioUserRequest` - Para crear usuarios refugio (admin only)

2. **`app/src/api/handlers/auth.rs`** - Handlers de autenticación
   - `POST /api/auth/login` - Login
   - `POST /api/auth/register` - Registro (solo usuarios normales)
   - `GET /api/auth/me` - Usuario actual (TODO: implementar JWT)

3. **`migrations/add_roles_and_refugio_management.sql`** - Script de migración SQL
   - Agrega columnas `rol` e `id_refugio` a tabla `usuario`
   - Agrega campos de solicitante a tabla `adopcion`
   - Crea índices para mejor performance
   - Incluye vistas útiles
   - Script de verificación post-migración

### ✏️ **Archivos Modificados**

1. **`app/src/dto/usuario_dto.rs`**
   - Agregado: `rol: Option<String>`
   - Agregado: `id_refugio: Option<Uuid>`

2. **`app/src/dto/adopcion_dto.rs`**
   - Agregado: `nombre_solicitante`
   - Agregado: `email_solicitante`
   - Agregado: `telefono_solicitante`
   - Agregado: `direccion_solicitante`
   - Agregado: `mensaje`

3. **`app/src/api/handlers/refugio.rs`**
   - Agregado: `get_pending_animals()` - GET /api/refugio/animals-pending
   - Agregado: `adopt_animal()` - POST /api/refugio/adopt-animal/:id
   - Agregado: `get_adoption_requests()` - GET /api/refugio/adoption-requests
   - Agregado: `accept_adoption()` - PUT /api/refugio/adoption-requests/:id/accept
   - Agregado: `reject_adoption()` - PUT /api/refugio/adoption-requests/:id/reject

4. **`app/src/api/router.rs`**
   - Agregadas rutas de autenticación (`/auth/*`)
   - Agregadas rutas de gestión de refugios (`/refugio/*`)

5. **`entity/src/entities/usuario.rs`**
   - Agregado: campo `rol: Option<String>`
   - Agregado: campo `id_refugio: Option<Uuid>`

6. **`entity/src/entities/adopcion.rs`**
   - Agregados: campos de solicitante (nombre, email, telefono, direccion, mensaje)

---

## 🚀 Endpoints Implementados

### **Autenticación**

#### 1. Login
```http
POST /api/auth/login
Content-Type: application/json

{
  "email": "usuario@ejemplo.com",
  "password": "password123"
}
```

**Respuesta:**
```json
{
  "user": {
    "id_usuario": "uuid",
    "nombre": "Nombre Usuario",
    "email": "usuario@ejemplo.com",
    "rol": "normal",
    "telefono": "+593...",
    "direccion": "...",
    "fecha_registro": "2025-01-01",
    "id_refugio": null
  },
  "token": "token_uuid"
}
```

#### 2. Registro
```http
POST /api/auth/register
Content-Type: application/json

{
  "nombre": "Nuevo Usuario",
  "email": "nuevo@ejemplo.com",
  "password": "password123",
  "telefono": "+593987654321",
  "direccion": "Calle Principal 123"
}
```

**Respuesta:** 201 Created + mismo formato de AuthResponse

#### 3. Usuario Actual
```http
GET /api/auth/me
Authorization: Bearer <token>
```

**Nota:** ⚠️ Endpoint no implementado aún, requiere middleware JWT

---

### **Gestión de Refugios**

#### 4. Animales sin Refugio
```http
GET /api/refugio/animals-pending
```

**Respuesta:**
```json
[
  {
    "id_animal": "uuid",
    "nombre": "Max",
    "id_especie": "uuid",
    "edad": "2 años",
    "estado": "sano",
    "descripcion": "Perro encontrado...",
    "fotos": "url1,url2",
    "estado_adopcion": "sin_refugio",
    "id_refugio": null
  }
]
```

#### 5. Acoger Animal en Refugio
```http
POST /api/refugio/adopt-animal/{id_animal}
```

**Acción:**
- Asigna `id_refugio` al animal
- Cambia `estado_adopcion` de "sin_refugio" → "disponible"

**Nota:** ⚠️ Actualmente usa UUID hardcoded, TODO: obtener del JWT

#### 6. Solicitudes de Adopción
```http
GET /api/refugio/adoption-requests
```

**Respuesta:**
```json
[
  {
    "id_adopcion": "uuid",
    "fecha_adopcion": "2025-01-15T10:00:00Z",
    "estado": "pendiente",
    "id_publicacion": "uuid",
    "id_usuario": "uuid",
    "nombre_solicitante": "Juan Pérez",
    "email_solicitante": "juan@email.com",
    "telefono_solicitante": "+593987654321",
    "direccion_solicitante": "Av. Principal 456",
    "mensaje": "Quiero adoptar porque..."
  }
]
```

#### 7. Aceptar Adopción
```http
PUT /api/refugio/adoption-requests/{id_adopcion}/accept
```

**Acción:**
- Cambia `adopcion.estado` → "aprobada"
- Busca la publicación asociada
- Cambia `animal.estado_adopcion` → "adoptado"
- El animal **desaparece** de `/animals` (filtrado en frontend)

#### 8. Rechazar Adopción
```http
PUT /api/refugio/adoption-requests/{id_adopcion}/reject
```

**Acción:**
- Cambia `adopcion.estado` → "rechazada"
- El animal permanece disponible

---

## 💾 Migración de Base de Datos

### **Ejecutar Migración**

```bash
# Conectarse a PostgreSQL
psql -U tu_usuario -d love4pets

# Ejecutar script de migración
\i rest/Love4Pets_rest/migrations/add_roles_and_refugio_management.sql
```

### **Cambios en la BD**

#### Tabla `usuario`:
```sql
-- Nuevas columnas
rol VARCHAR(20) DEFAULT 'normal'  -- normal, refugio, admin
id_refugio UUID REFERENCES refugio(id_refugio)

-- Constraint
CHECK (rol IN ('normal', 'refugio', 'admin'))
```

#### Tabla `adopcion`:
```sql
-- Nuevas columnas
nombre_solicitante VARCHAR(255)
email_solicitante VARCHAR(255)
telefono_solicitante VARCHAR(50)
direccion_solicitante TEXT
mensaje TEXT
```

#### Tabla `animal`:
```sql
-- Columna existente, valores actualizados
estado_adopcion VARCHAR(50)
-- Valores: 'sin_refugio', 'disponible', 'en_proceso', 'adoptado'
```

### **Vistas Creadas**

1. **`v_animales_disponibles`** - Animales listos para adopción
2. **`v_animales_sin_refugio`** - Animales que necesitan refugio
3. **`v_adopciones_pendientes`** - Solicitudes con toda la info

---

## 🔧 Configuración y Compilación

### **1. Agregar Dependencia para Chrono** (si no existe)

En `app/Cargo.toml`:
```toml
[dependencies]
chrono = "0.4"
```

### **2. Compilar**

```bash
cd rest/Love4Pets_rest
cargo build
```

### **3. Ejecutar**

```bash
cargo run
```

El servidor iniciará en `http://localhost:8080`

---

## 📚 Swagger/OpenAPI

Acceder a la documentación interactiva:

```
http://localhost:8080/swagger-ui
```

Todos los endpoints están documentados con:
- Descripción
- Parámetros
- Request body schemas
- Response schemas
- Códigos de estado HTTP

---

## ⚠️ TODOs Pendientes

### **Seguridad**

1. **Implementar JWT**
   - [ ] Agregar dependencia `jsonwebtoken`
   - [ ] Crear middleware de autenticación
   - [ ] Generar JWT real en login/register
   - [ ] Validar JWT en endpoint `/auth/me`
   - [ ] Proteger rutas de `/refugio/*` con JWT

2. **Hashing de Contraseñas**
   - [ ] Agregar dependencia `bcrypt`
   - [ ] Hashear contraseña en registro
   - [ ] Comparar hash en login

3. **Validación de Roles**
   - [ ] Middleware para verificar rol "refugio"
   - [ ] Middleware para verificar rol "admin"
   - [ ] Extraer `id_refugio` del token JWT

### **Funcionalidad**

4. **Filtrado por Refugio**
   - [ ] En `get_adoption_requests()`: filtrar solo solicitudes del refugio del usuario
   - [ ] En `adopt_animal()`: usar `id_refugio` del token JWT en lugar de hardcoded

5. **Validaciones Adicionales**
   - [ ] Verificar que usuario refugio solo vea sus propios animales
   - [ ] Verificar que solo admin pueda crear usuarios refugio
   - [ ] Validar que email sea único en registro

6. **Filtrado de Animales**
   - [ ] Modificar `GET /animals` para excluir animales con `estado_adopcion = 'adoptado'`

---

## 🧪 Testing

### **Con curl**

```bash
# 1. Registro
curl -X POST http://localhost:8080/api/auth/register \
  -H "Content-Type: application/json" \
  -d '{
    "nombre": "Test User",
    "email": "test@email.com",
    "password": "password123",
    "telefono": "+593987654321"
  }'

# 2. Login
curl -X POST http://localhost:8080/api/auth/login \
  -H "Content-Type: application/json" \
  -d '{
    "email": "test@email.com",
    "password": "password123"
  }'

# 3. Ver animales sin refugio
curl http://localhost:8080/api/refugio/animals-pending

# 4. Ver solicitudes de adopción
curl http://localhost:8080/api/refugio/adoption-requests

# 5. Acoger un animal (reemplazar {id} con UUID real)
curl -X POST http://localhost:8080/api/refugio/adopt-animal/{id}

# 6. Aceptar adopción (reemplazar {id} con UUID real)
curl -X PUT http://localhost:8080/api/refugio/adoption-requests/{id}/accept

# 7. Rechazar adopción
curl -X PUT http://localhost:8080/api/refugio/adoption-requests/{id}/reject
```

---

## 🔗 Integración con Frontend

El frontend puede ahora llamar a estos endpoints:

```typescript
// auth.service.ts
export const authService = {
  async login(email: string, password: string) {
    const response = await fetch('http://localhost:8080/api/auth/login', {
      method: 'POST',
      headers: { 'Content-Type': 'application/json' },
      body: JSON.stringify({ email, password })
    });
    return response.json(); // { user, token }
  },
  
  async register(data: RegisterRequest) {
    const response = await fetch('http://localhost:8080/api/auth/register', {
      method: 'POST',
      headers: { 'Content-Type': 'application/json' },
      body: JSON.stringify(data)
    });
    return response.json();
  }
};

// refugio.service.ts
export const refugioService = {
  async getPendingAnimals() {
    const response = await fetch('http://localhost:8080/api/refugio/animals-pending');
    return response.json();
  },
  
  async adoptAnimal(id: string) {
    const response = await fetch(`http://localhost:8080/api/refugio/adopt-animal/${id}`, {
      method: 'POST'
    });
    return response.json();
  },
  
  async getAdoptionRequests() {
    const response = await fetch('http://localhost:8080/api/refugio/adoption-requests');
    return response.json();
  },
  
  async acceptAdoption(id: string) {
    const response = await fetch(`http://localhost:8080/api/refugio/adoption-requests/${id}/accept`, {
      method: 'PUT'
    });
    return response.json();
  },
  
  async rejectAdoption(id: string) {
    const response = await fetch(`http://localhost:8080/api/refugio/adoption-requests/${id}/reject`, {
      method: 'PUT'
    });
    return response.json();
  }
};
```

---

## 📊 Estados y Flujos

### **Estados de `animal.estado_adopcion`:**
- `sin_refugio` - Animal subido por usuario, esperando ser acogido
- `disponible` - Animal en refugio, disponible para adopción
- `en_proceso` - Adopción en trámite (opcional)
- `adoptado` - Animal adoptado, **no aparece en listings**

### **Estados de `adopcion.estado`:**
- `pendiente` - Solicitud nueva
- `aprobada` - Refugio aceptó la solicitud
- `rechazada` - Refugio rechazó la solicitud

### **Roles de `usuario.rol`:**
- `normal` - Usuario estándar, puede subir animales y solicitar adopciones
- `refugio` - Usuario de refugio, gestiona animales y adopciones
- `admin` - Administrador, control total

---

## 🎯 Próximos Pasos

1. **Ejecutar migración SQL** en base de datos
2. **Compilar backend** con `cargo build`
3. **Probar endpoints** con curl o Swagger UI
4. **Implementar JWT** para autenticación real
5. **Conectar frontend** con los nuevos endpoints
6. **Agregar bcrypt** para seguridad de passwords
7. **Crear endpoint admin** para crear usuarios refugio

---

## 📧 Notas Importantes

- ⚠️ **Contraseñas en texto plano**: Actualmente las contraseñas NO están hasheadas. Implementar bcrypt antes de producción.
- ⚠️ **Token simple**: El token es un UUID simple, no JWT. Implementar JWT para producción.
- ⚠️ **id_refugio hardcoded**: En `adopt_animal()` se usa UUID hardcoded. Debe obtenerse del JWT.
- ✅ **CORS**: Asegurar que el backend tenga CORS habilitado para desarrollo con frontend.

---

**Estado**: ✅ **BACKEND LISTO PARA PRUEBAS** - Requiere migración de BD y JWT para producción
