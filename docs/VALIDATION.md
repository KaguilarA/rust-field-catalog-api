# Verificación

- 6 pruebas automatizadas de dominio/HTTP/transporte.
- CRUD, búsquedas literales y paginadas, favoritos idempotentes y eliminación en cascada.
- Bases SQLite temporales reales, migraciones y reapertura de archivos.
- JSON inválido, límite de cuerpo, CORS y especificación OpenAPI.
- Formato y Clippy con advertencias tratadas como errores.
- Arranque de los ejecutables en Windows y peticiones por sockets TCP a los puertos documentados.

Las pruebas HTTP de la suite ejecutan el Router de Axum mediante Tower. También se realizó un smoke test del ejecutable: health, OpenAPI y operaciones de negocio sobre HTTP real. No se desplegó la API en un proveedor remoto ni se conectó automáticamente la app React Native. Docker no estaba disponible en este equipo; el Dockerfile no fue ejecutado localmente.
