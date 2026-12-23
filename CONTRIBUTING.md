# Contribuir a Field Catalog API

Lee [AGENTS.md](AGENTS.md), la [arquitectura](docs/ARCHITECTURE.md) y el README de la capa afectada antes de editar. Conserva la estructura del propietario y los cambios ajenos.

## Flujo de trabajo

1. Crea una rama para un cambio concreto y reproduce el comportamiento actual.
2. Inspecciona implementación, consumidores y pruebas; preserva claves, formatos y contratos existentes.
3. Implementa en la capa responsable y añade pruebas cuando cambien reglas o contratos.
4. Actualiza los README de módulos afectados, la guía de uso y [CHANGELOG.md](CHANGELOG.md).
5. Ejecuta las comprobaciones siguientes y explica en la PR qué verificaste y qué falta comprobar.

```bash
cargo fmt --all -- --check
cargo clippy --locked --all-targets -- -D warnings
cargo test --locked
```

No modifiques migraciones ya aplicadas; añade otra migración si cambia el esquema. Mantén OpenAPI y requests.http consistentes con los handlers y las pruebas.

## Documentación

Cada carpeta de código tiene un `readme.md` con responsabilidad, archivos y límites. [docs/README.md](docs/README.md) es el índice para ejecución, pruebas, datos, decisiones e integración. Usa enlaces relativos que funcionen en GitHub; no incluyas rutas privadas del equipo.
