use aws_config::BehaviorVersion;
use aws_config::meta::region::RegionProviderChain;
use aws_sdk_dynamodb::{Client, config};
use aws_sdk_dynamodb::types::AttributeValue;
use lambda_runtime::{Context, Error as LambdaError, LambdaEvent, service_fn};
use serde::Deserialize;
use serde_json::{json, Value};
use tracing::{info, error};
use uuid::Uuid;

#[tokio::main]
async fn main() -> Result<(), LambdaError> {

    tracing_subscriber::fmt()
        .json()
        .with_current_span(false)
        .with_span_list(true)
        .with_target(false)
        .init();

    info!("Lambda cold start");

    let func = service_fn(handler);
    lambda_runtime::run(func).await?;
    Ok(())
}

#[derive(Deserialize)]
struct InputEvent {
    first_name: String,
    last_name: String
}

async fn handler(event: LambdaEvent<InputEvent>) -> Result<Value, LambdaError> {
    let request_id = event.context.request_id.clone();
    info!(%request_id, "Handling new request");

    let uuid = Uuid::new_v4().to_string();
    info!(%uuid, "Generated UUID");
    
    let region_provider = RegionProviderChain::default_provider()
        .or_else("eu-west-2");

    let config = aws_config::defaults(BehaviorVersion::v2026_01_12()).region(region_provider).load().await;

    info!("AWS config loaded");

    let client = Client::new(&config);

    let result = client
        .put_item()
        .table_name("template")
        .item("uuid", AttributeValue::S(uuid.clone()))
        .item("first_name", AttributeValue::S(event.payload.first_name))
        .item("last_name", AttributeValue::S(event.payload.last_name))
        .send()
        .await;

    match result {
        Ok(_) => {
            info!(%uuid, "Successfully wrote record");
            Ok(json!({ "message": "Record written!", "uuid": uuid }))
        }
        Err(e) => {
            error!(error = %e, "Failed to write record");
            Err(e.into())
        }
    }
}