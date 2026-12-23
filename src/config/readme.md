# Configuración y estado

Lee variables de entorno y administra apertura y migración de SQLite. La API de reservas también define el reloj inyectable.

## Módulos de rust-field-catalog-api

- [database.rs](database.rs)
- [mod.rs](mod.rs)
- [runtime.rs](runtime.rs)

## Regla de dependencia

Conservar defaults locales; no cargar secretos desde archivos versionados ni cambiar checksums de migraciones aplicadas.

[Mapa de código](../readme.md) · [Arquitectura](../../docs/ARCHITECTURE.md)
