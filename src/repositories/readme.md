# Persistencia SQLite

Ejecuta sentencias SQL parametrizadas y devuelve modelos/proyecciones.

## Módulos de rust-field-catalog-api

- [favorite/](favorite/readme.md)
- [mod.rs](mod.rs)
- [product/](product/readme.md)

## Regla de dependencia

No devolver respuestas Axum ni interpolar entradas del cliente en SQL. Preservar la atomicidad de operaciones sensibles a concurrencia.

[Mapa de código](../readme.md) · [Arquitectura](../../docs/ARCHITECTURE.md)
