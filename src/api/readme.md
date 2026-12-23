# Composición y arranque

router.rs compone el Router de Axum y server.rs carga configuración, abre SQLite, migra, escucha y apaga ordenadamente.

## Módulos de rust-field-catalog-api

- [mod.rs](mod.rs)
- [router.rs](router.rs)
- [server.rs](server.rs)

## Regla de dependencia

No duplicar la aplicación HTTP ni mover aquí reglas de recursos.

[Mapa de código](../readme.md) · [Arquitectura](../../docs/ARCHITECTURE.md)
