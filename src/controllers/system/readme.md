# Controladores HTTP: system

Módulo de `rust-field-catalog-api` en `src/controllers/system`. Extrae entradas HTTP y llama al caso de uso; adapta la salida mediante vistas y códigos HTTP.

Expone salud y la especificación OpenAPI de la misma aplicación; no es un sistema de autenticación.

## Archivos y módulos

- [controller.rs](controller.rs)
- [mod.rs](mod.rs)

## Declaraciones del módulo

Inventario de nombres exportados; sus tipos y comportamiento se consultan en el archivo propietario.

| Archivo                        | Declaraciones                                          |
| ------------------------------ | ------------------------------------------------------ |
| [controller.rs](controller.rs) | `health`, `openapi`, `not_found`, `method_not_allowed` |

## Mantenimiento

No escribir SQL ni construir un segundo estado de negocio en el controlador.

Volver a [controllers](../readme.md) y consultar la [arquitectura](../../../docs/ARCHITECTURE.md).
