# Rust API architecture

Preserve this resource-based MVC scaffold. Read the owning source, tests and docs before changing a contract.

- Register endpoints in `src/routes/<resource>/routes.rs`.
- Keep HTTP extraction/status handling in `src/controllers/<resource>/controller.rs`.
- Put reusable business operations and validation in `src/services/<resource>/`.
- Put parameterized SQL in `src/repositories/<resource>/repository.rs`; return models, not JSON.
- Declare entities/projections in `src/models/<resource>/model.rs` and request DTOs in `src/interfaces/<resource>/`.
- Serialize resource responses in `src/views/<resource>/view.rs`; views must not access the database or services.
- Use `src/api/` to compose/bootstrap the one Axum application, `src/config/` for runtime/database/state, and `src/middlewares/` for HTTP layers/extractors.
- Keep `main.rs`, `lib.rs` and `mod.rs` small. Do not flatten resources into one routes/domain/repository file.
- Preserve the HTTP contract, existing SQLite data, migration checksums, bound SQL parameters and atomic booking conflict protection.
- Keep the crate's exported `app`, `db` and injected-clock entry points usable by integration tests.
- Run `cargo fmt --all -- --check`, `cargo clippy --locked --all-targets -- -D warnings` and `cargo test --locked` before completing code changes.
- Update `docs/ARCHITECTURE.md` and the owning README when architecture or behavior changes.
