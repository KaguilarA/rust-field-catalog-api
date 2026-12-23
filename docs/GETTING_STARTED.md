# Ejecutar Field Catalog API

## Entorno local

Usa rustup y el toolchain de [rust-toolchain.toml](../rust-toolchain.toml). Windows/MSVC requiere las herramientas C++ de Visual Studio. Las dependencias se fijan en Cargo.lock.

```bash
git clone https://github.com/KaguilarA/rust-field-catalog-api.git
cd rust-field-catalog-api
cargo run --locked
```

El servidor crea `data/app.db` y aplica migraciones al arrancar. Escucha en `127.0.0.1:3101`. `GET /health` comprueba la aplicación y `GET /openapi.json` devuelve la especificación.

## Configuración del proceso

| Variable      | Default                 | Uso                                                |
| ------------- | ----------------------- | -------------------------------------------------- |
| BIND_ADDRESS  | `127.0.0.1:3101`        | Dirección de escucha                               |
| DATABASE_PATH | `data/app.db`           | Archivo SQLite relativo al directorio de ejecución |
| CORS_ORIGIN   | `http://localhost:8081` | Origen web permitido                               |
| RUST_LOG      | `info`                  | Filtro de tracing                                  |

No se carga `.env` automáticamente. Para una sesión de prueba separada en PowerShell:

```powershell
$env:DATABASE_PATH = 'data/interview.db'
$env:BIND_ADDRESS = '127.0.0.1:3101'
cargo run --locked
```

Ctrl+C solicita apagado ordenado. La API no requiere un servidor SQLite externo. Usa los ejemplos de [requests.http](../requests.http) con datos ficticios; las operaciones de escritura modifican la base seleccionada.

## Problemas frecuentes

| Síntoma                        | Revisión                                                                        |
| ------------------------------ | ------------------------------------------------------------------------------- |
| Puerto ocupado                 | Cambia BIND_ADDRESS o detén únicamente tu instancia anterior.                   |
| No puede crear la base         | Revisa permisos del directorio y DATABASE_PATH.                                 |
| Checksum de migración distinto | Recupera la migración original; no reescribas una ya aplicada.                  |
| La web falla por CORS          | Haz coincidir CORS_ORIGIN con el origen exacto; localhost y 127.0.0.1 difieren. |
| La app móvil no llega al host  | Revisa la guía de integración; localhost del teléfono no es el ordenador.       |

[Operación y datos](OPERATIONS.md) · [Contrato HTTP](API.md)
