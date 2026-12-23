# Frontera HTTP común

Configura CORS/límite de cuerpo y adapta fallos de los extractores JSON y query al error común.

## Módulos de rust-field-catalog-api

- [http.rs](http.rs)
- [json.rs](json.rs)
- [mod.rs](mod.rs)
- [query.rs](query.rs)

## Regla de dependencia

CORS no reemplaza autenticación. Conservar el formato de error sin exponer detalles SQL.

[Mapa de código](../readme.md) · [Arquitectura](../../docs/ARCHITECTURE.md)
