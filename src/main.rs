#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    field_catalog_api::api::server::run().await
}
