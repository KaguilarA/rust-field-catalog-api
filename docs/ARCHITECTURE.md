# Arquitectura MVC de la API

La organización reproduce el scaffolding por recurso de los backends existentes, adaptado al sistema de módulos de Rust. Recursos de esta API: `product`, `favorite`. `system` comparte salud y OpenAPI; las vistas `error` y `system` centralizan sus representaciones.

```text
src/
  main.rs                           Entrada del ejecutable
  lib.rs                            Módulos y API pública del crate
  api/router.rs                        Composición del Router
  api/server.rs                     Arranque y apagado ordenado
  routes/<recurso>/routes.rs         Registro de endpoints
  controllers/<recurso>/controller.rs  Entrada/salida HTTP
  services/<recurso>/service.rs      Casos de uso y reglas
  repositories/<recurso>/repository.rs  Acceso parametrizado a SQLite
  models/<recurso>/model.rs          Entidades y proyecciones del dominio
  views/<recurso>/view.rs            Presentación JSON
  interfaces/<recurso>/             DTOs de entrada y consultas
  config/                           Runtime, base de datos y estado
  middlewares/                      CORS, límites y extractores
  errors/api_error.rs               Conversión central de errores
  db/mod.rs                         Exportación del único módulo de base de datos
migrations/                         Esquema SQLite sin cambios
tests/                              Regresiones HTTP y transporte
```

## Flujo de una solicitud

1. `api/router.rs` compone las rutas y las capas HTTP. `api/server.rs` crea un único pool y aplica las migraciones.
2. `routes/product/routes.rs` conecta el método y la URL con una función del controlador.
3. `controllers/product/controller.rs` extrae estado y parámetros, llama al servicio y selecciona el status HTTP.
4. `services/product/service.rs` aplica el caso de uso y sus validaciones. Los DTOs se declaran en `interfaces`; sus implementaciones de validación viven bajo `services`.
5. `repositories/product/repository.rs` ejecuta SQL con parámetros enlazados y devuelve modelos. No conoce `Json`, `Response` ni el formato del cuerpo HTTP.
6. `views/product/view.rs` presenta los datos en JSON. No consulta la base ni decide disponibilidad, presupuestos o validaciones.

```mermaid
flowchart LR
  R[Routes] --> C[Controllers]
  C --> S[Services]
  S --> P[Repositories]
  P --> DB[(SQLite)]
  P --> M[Models]
  M --> S
  S --> C
  C --> V[Views JSON]
```

## Reglas de dependencia

- Rutas registran endpoints y delegan al controlador.
- Controladores usan extractores, servicios y vistas; no importan repositorios ni ejecutan SQL.
- Servicios coordinan reglas y repositorios; no construyen JSON.
- Repositorios acceden a SQLite y retornan modelos/proyecciones; no generan respuestas HTTP.
- Vistas serializan el resultado; no importan repositorios ni servicios.
- `models` no depende de Axum. Los tipos de entrada se declaran en `interfaces`.
- `config/database.rs` es la única implementación de apertura del pool y migraciones. `db/mod.rs` publica esas mismas funciones para los consumidores existentes del crate.

## Contratos conservados

Se conservan métodos, URLs, cuerpos JSON, códigos de estado y las migraciones existentes. `openapi.json`, los archivos de migración y las pruebas HTTP no se modifican en esta reorganización. No se necesitan migraciones ni cambios en las apps React Native para continuar usando el contrato anterior.

La separación también es funcional: los repositorios retornan datos, los servicios calculan el resultado y las vistas producen la representación. Las pruebas ejercitan el Router real y la persistencia SQLite, incluida la prevención de reservas simultáneas en la API de agenda.

## Verificar

```bash
cargo fmt --all -- --check
cargo clippy --locked --all-targets -- -D warnings
cargo test --locked
```
