# Pruebas y validación

```bash
cargo fmt --all -- --check
cargo clippy --locked --all-targets -- -D warnings
cargo test --locked
```

[tests/readme.md](../tests/readme.md) enumera los casos de integración existentes. El Router se ejecuta con tower::ServiceExt y las pruebas de transporte también usan sockets. SQLite y migraciones son reales, con archivos temporales por prueba; no se sustituye SQL por mocks.

Los tests unitarios del dominio están junto a los módulos de src. La API de reservas inyecta un reloj para comprobar reglas sin depender de la fecha de ejecución; la concurrencia usa dos pools contra la misma base temporal.

No apuntes pruebas a una base personal o compartida. La CI repite formato, Clippy y tests; consulta su workflow en .github/workflows. La evidencia ya registrada está en [VALIDATION.md](VALIDATION.md); un Dockerfile disponible no demuestra por sí solo una ejecución en contenedor o un despliegue.

Para documentación, comprueba enlaces relativos y correspondencia de ejemplos con interfaces, vistas y OpenAPI. Una modificación solo de Markdown no exige inventar resultados de pruebas de comportamiento.
