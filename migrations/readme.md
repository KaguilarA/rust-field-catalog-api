# Migraciones SQLite

Productos con precio entero en priceCents, favoritos relacionados y borrado en cascada. La lectura price adapta los centavos al contrato móvil. La migración inicial contiene 16 productos ficticios.

## Archivos aplicados en orden

- [0001_catalog.sql](0001_catalog.sql)

SQLx registra y valida las migraciones al arrancar. No edites las ya aplicadas: añade un archivo nuevo para la siguiente evolución. Las pruebas usan los mismos archivos con bases temporales.

[Modelo de datos](../docs/DATA_MODEL.md) · [Preservar y recuperar datos](../docs/OPERATIONS.md)
