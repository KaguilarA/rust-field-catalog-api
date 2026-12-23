# Casos de uso: product

Módulo de `rust-field-catalog-api` en `src/services/product`. Coordina validación y repositorios. validation.rs y otros módulos auxiliares contienen reglas cuando el recurso las necesita.

## Archivos y módulos

- [mod.rs](mod.rs)
- [service.rs](service.rs)
- [validation.rs](validation.rs)

## Declaraciones del módulo

Inventario de nombres exportados; sus tipos y comportamiento se consultan en el archivo propietario.

| Archivo                        | Declaraciones                                 |
| ------------------------------ | --------------------------------------------- |
| [service.rs](service.rs)       | `list`, `find`, `create`, `replace`, `delete` |
| [validation.rs](validation.rs) | `validate`, `validate`, `product_id`          |

## Mantenimiento

Mantener Result y errores explícitos; preservar reglas y contratos antes de ampliar comportamiento.

Volver a [services](../readme.md) y consultar la [arquitectura](../../../docs/ARCHITECTURE.md).
