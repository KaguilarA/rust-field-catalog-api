# Persistencia SQLite: favorite

Módulo de `rust-field-catalog-api` en `src/repositories/favorite`. Ejecuta sentencias SQL parametrizadas y devuelve modelos/proyecciones.

## Archivos y módulos

- [mod.rs](mod.rs)
- [repository.rs](repository.rs)

## Declaraciones del módulo

Inventario de nombres exportados; sus tipos y comportamiento se consultan en el archivo propietario.

| Archivo                        | Declaraciones                                   |
| ------------------------------ | ----------------------------------------------- |
| [repository.rs](repository.rs) | `favorites`, `save_favorite`, `remove_favorite` |

## Mantenimiento

No devolver respuestas Axum ni interpolar entradas del cliente en SQL. Preservar la atomicidad de operaciones sensibles a concurrencia.

Volver a [repositories](../readme.md) y consultar la [arquitectura](../../../docs/ARCHITECTURE.md).
