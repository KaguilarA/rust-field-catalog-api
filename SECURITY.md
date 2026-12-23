# Seguridad y límites

Field Catalog API es un proyecto de demostración. Usa datos ficticios al presentar o probar el repositorio.

La API usa un único workspace sin autenticación ni aislamiento por usuario y escucha en loopback de forma predeterminada. CORS restringe orígenes del navegador, pero no autentica clientes. Antes de un uso compartido se requieren autorización y separación de datos.

## Informar de un problema

Si GitHub permite un reporte privado en la pestaña Security, úsalo. No publiques secretos, datos personales ni archivos de base de datos en issues públicos. Para errores sin información sensible, incluye pasos reproducibles con datos ficticios y el commit afectado.

No se promete un plazo de respuesta ni una auditoría de seguridad. La evidencia de validación está en [docs/VALIDATION.md](docs/VALIDATION.md).
