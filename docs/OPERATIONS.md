# Operación local de Field Catalog API

## Arranque y apagado

[server.rs](../src/api/server.rs) lee variables, crea el directorio de datos, abre el pool, migra y escucha. Ctrl+C solicita apagado ordenado; en Unix también se atiende SIGTERM. Los errores de inicio se devuelven al proceso.

## Preservar y recuperar datos

1. Confirma qué archivo indica DATABASE_PATH y detén todas las instancias que lo usan.
2. Con SQLite cerrado, conserva una copia del archivo y de cualquier archivo lateral `-wal`/`-shm` aún presente como conjunto. No copies únicamente app.db mientras una instancia escribe en WAL.
3. Restaura la copia en una ubicación distinta y apunta DATABASE_PATH a esa copia. Nunca sobrescribas la única copia disponible para una prueba.
4. Arranca, comprueba `/health` y realiza una lectura del recurso antes de considerar válida la restauración. Las migraciones pendientes se aplicarán al arrancar.

No hay endpoint de reset. Para una demo limpia elige una ruta nueva de SQLite en vez de borrar una base existente.

## Docker

El [Dockerfile](../Dockerfile) proporciona ejecución opcional; el volumen `/app/data` conserva SQLite. Los comandos del README describen la imagen y el puerto 3101. No se ha publicado un despliegue remoto como parte de esta documentación.

## Diagnóstico

Usa RUST_LOG para el filtro de tracing. No adjuntes bases con información personal a issues. Antes de permitir acceso por red revisa [SECURITY.md](../SECURITY.md): la API carece de autenticación y aislamiento por propietario.
