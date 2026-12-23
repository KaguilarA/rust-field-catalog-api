# Vistas JSON: product

Módulo de `rust-field-catalog-api` en `src/views/product`. Convierte resultados del dominio al contrato público; system y error presentan respuestas transversales.

## Archivos y módulos

- [mod.rs](mod.rs)
- [view.rs](view.rs)

## Declaraciones del módulo

Inventario de nombres exportados; sus tipos y comportamiento se consultan en el archivo propietario.

| Archivo            | Declaraciones         |
| ------------------ | --------------------- |
| [view.rs](view.rs) | `ProductView`, `page` |

## Mantenimiento

No acceder a SQLite ni invocar servicios desde una vista.

Volver a [views](../readme.md) y consultar la [arquitectura](../../../docs/ARCHITECTURE.md).
