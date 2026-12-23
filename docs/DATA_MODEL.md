# Modelo de datos de Field Catalog API

Productos con precio entero en priceCents, favoritos relacionados y borrado en cascada. La lectura price adapta los centavos al contrato móvil. La migración inicial contiene 16 productos ficticios.

La búsqueda cuenta y pagina dentro de una transacción de lectura. instr trata % y _ literalmente; lower de SQLite normaliza solo ASCII.

## Fuentes de verdad

- [Migraciones](../migrations/readme.md): tablas, restricciones, índices y datos iniciales.
- [Modelos](../src/models/readme.md): entidades y proyecciones internas.
- [Interfaces](../src/interfaces/readme.md): entradas JSON/query.
- [Repositorios](../src/repositories/readme.md): SQL parametrizado y transacciones.
- [Vistas](../src/views/readme.md): forma de salida HTTP.

SQLite se abre con claves foráneas, journal WAL, pool máximo de cuatro conexiones y busy timeout de cinco segundos; ver [database.rs](../src/config/database.rs). Las migraciones se aplican antes de escuchar. Añade migraciones nuevas; no cambies archivos aplicados ni sus checksums.

El workspace es único: no existe separación por usuario. [OPERATIONS.md](OPERATIONS.md) describe cómo preservar la base sin copiar un archivo WAL activo de forma incompleta.
