# Field Catalog API

API REST independiente en **Rust, Axum, Tokio y SQLx/SQLite**, creada como backend de ejemplo para [rn-field-catalog](https://github.com/KaguilarA/rn-field-catalog). Incluye persistencia real, migraciones, validación, pruebas HTTP y CI.

## Ejecutar

Instala Rust con rustup. El archivo `rust-toolchain.toml` selecciona Rust 1.100.1. En Windows se necesitan las herramientas de compilación C++ de Visual Studio para el target MSVC; SQLite se compila con las dependencias de SQLx.

```bash
git clone https://github.com/KaguilarA/rust-field-catalog-api.git
cd rust-field-catalog-api
cargo run --locked
```

Escucha en `http://127.0.0.1:3101`. Crea `data/app.db` y aplica migraciones automáticamente. No requiere un servidor de base de datos ni servicios externos.

```powershell
Invoke-RestMethod http://localhost:3101/health
Invoke-RestMethod http://localhost:3101/openapi.json
```

## Rutas

| Ruta                     | Función                           |
| ------------------------ | --------------------------------- |
| `GET /products`          | Buscar productos                  |
| `GET /products/search`   | Buscar productos (contrato móvil) |
| `POST /products`         | Crear producto                    |
| `GET /products/{id}`     | Consultar producto                |
| `PUT /products/{id}`     | Reemplazar producto               |
| `DELETE /products/{id}`  | Eliminar producto                 |
| `GET /favorites`         | Listar favoritos de la demo       |
| `PUT /favorites/{id}`    | Guardar favorito (idempotente)    |
| `DELETE /favorites/{id}` | Quitar favorito (idempotente)     |

Especificación completa: [openapi.json](openapi.json), también disponible mediante HTTP. Ejemplos ejecutables con VS Code REST Client: [requests.http](requests.http).

## Organización MVC por recurso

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

En esta API, las vistas son serializadores JSON. Las carpetas siguen el patrón de recursos de los otros backends: `routes/<recurso>`, `controllers/<recurso>` y `models/<recurso>`, con servicios y repositorios separados. Consulta [docs/ARCHITECTURE.md](docs/ARCHITECTURE.md) para el flujo completo.

## Decisiones para conversar en la entrevista

- Productos y favoritos en tablas relacionadas; ON DELETE CASCADE elimina favoritos huérfanos.
- Los precios se escriben como centavos enteros. El campo price de lectura conserva el contrato del catálogo móvil.
- Búsquedas con SQL estático, parámetros enlazados y orden estable por ID. COUNT y página se leen dentro de una transacción.
- Se usa instr en lugar de LIKE: % y _ se buscan literalmente. lower de SQLite solo normaliza mayúsculas ASCII.
- La migración incluye 16 productos ficticios y se aplica una sola vez. No depende de DummyJSON.

[docs/INTERVIEW.md](docs/INTERVIEW.md) explica cómo defender esas decisiones con referencias al código.

## Probar

```bash
cargo fmt --all -- --check
cargo clippy --locked --all-targets -- -D warnings
cargo test --locked
```

Las pruebas HTTP pasan por el Router real con `tower::ServiceExt::oneshot`, migraciones y archivos SQLite temporales aislados. No sustituyen SQL por mocks. Hay pruebas de validación, persistencia tras reabrir la base y operaciones completas. GitHub Actions repite formato, Clippy y tests en Linux.

## Configuración

| Variable        | Valor predeterminado    |
| --------------- | ----------------------- |
| `BIND_ADDRESS`  | `127.0.0.1:3101`        |
| `DATABASE_PATH` | `data/app.db`           |
| `CORS_ORIGIN`   | `http://localhost:8081` |
| `RUST_LOG`      | `info`                  |

Se leen variables del proceso; no se carga `.env` automáticamente. Los cuerpos JSON tienen un límite de 32 KiB. Los errores de dominio y extractores JSON/query usan `{"error":{"code":"...","message":"..."}}`. No se exponen detalles de SQL en las respuestas.

## React Native

La respuesta de GET /products/search contiene products y total y los campos que valida el Product móvil. Para conectarlo, reemplaza la URL base de DummyJSON en src/api/catalog/products.api.ts. Los favoritos remotos son opcionales: la app actual sigue guardándolos localmente.

Las apps móviles originales no se modifican en este repositorio. Para Android Emulator suele usarse `http://10.0.2.2:3101`. En un teléfono físico usa la IP LAN del equipo y configura `BIND_ADDRESS=0.0.0.0:3101`. Para web, ajusta `CORS_ORIGIN` al origen exacto de Expo.

## Docker

```bash
docker build -t rust-field-catalog-api .
docker run --rm -p 3101:3101 -v rust-field-catalog-api-data:/app/data rust-field-catalog-api
```

El volumen conserva SQLite; el contenedor usa un usuario sin privilegios. El Dockerfile se proporciona como opción de ejecución, sin despliegue remoto.

## Alcance

Demo de un único workspace, sin autenticación ni aislamiento entre usuarios. Usa datos ficticios. Antes de exponerla como servicio compartido harían falta autenticación, autorización y una política de acceso por propietario. Se mantiene el binding local de forma predeterminada.

## Documentación y mantenimiento

- [Índice de documentación](docs/README.md): ejecución, arquitectura, datos, decisiones, integración, pruebas y entrevista.
- [Mapa del código y README por capa](src/readme.md).
- [Contribuir](CONTRIBUTING.md), [seguridad](SECURITY.md) e [historial](CHANGELOG.md).
- [AGENTS.md](AGENTS.md) define las reglas del propietario; [CLAUDE.md](CLAUDE.md) referencia las mismas instrucciones.
