# Controladores HTTP: product

Módulo de `rust-field-catalog-api` en `src/controllers/product`. Extrae entradas HTTP y llama al caso de uso; adapta la salida mediante vistas y códigos HTTP.

## Archivos y módulos

- [controller.rs](controller.rs)
- [mod.rs](mod.rs)

## Declaraciones del módulo

Inventario de nombres exportados; sus tipos y comportamiento se consultan en el archivo propietario.

| Archivo                        | Declaraciones                                 |
| ------------------------------ | --------------------------------------------- |
| [controller.rs](controller.rs) | `list`, `find`, `create`, `replace`, `delete` |

## Mantenimiento

No escribir SQL ni construir un segundo estado de negocio en el controlador.

Volver a [controllers](../readme.md) y consultar la [arquitectura](../../../docs/ARCHITECTURE.md).
