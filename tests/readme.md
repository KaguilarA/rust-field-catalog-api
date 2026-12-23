# Pruebas de rust-field-catalog-api

Ejecuta cargo test --locked. Las pruebas HTTP usan el Router real y SQLite temporal; transport.rs comprueba salud, OpenAPI, CORS y rechazos de JSON con ServiceExt::oneshot.

## [api.rs](api.rs)

- search_pagination_and_literals
- crud_and_cascading_favorites
- validation_and_error_envelope
- persisted_after_reopening_database_and_migrations_are_idempotent

## [transport.rs](transport.rs)

- health_openapi_and_cors
- json_rejection_and_body_limits

Los tests unitarios internos también viven en los módulos de src. Las pruebas usan bases desechables y no deben apuntar a data/app.db de una sesión personal.

[Guía de pruebas](../docs/TESTING.md) · [Evidencia registrada](../docs/VALIDATION.md)
