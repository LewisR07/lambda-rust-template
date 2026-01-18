# Rust Lambda Template
## This is a modified and updated version of [MoonKrakens example](https://github.com/MoonKraken/youtube/tree/main/RustOnAWS)

A minimal template for building AWS Lambda functions in Rust.  
This project demonstrates a simple Lambda that accepts a JSON event (`first_name`, `last_name`), generates a UUID, writes an item to a DynamoDB table called `template`, and returns the generated UUID. It uses `lambda_runtime`, the AWS Rust SDK (`aws-sdk-dynamodb`), structured JSON logging via `tracing`, and includes a packaging helper script.

Features
- Minimal Lambda handler implemented in Rust ([src/main.rs](src/main.rs))
- JSON structured logs via `tracing_subscriber`
- Helper script to build and package the Lambda binary: [build-for-lambda.zsh](build-for-lambda.zsh)

Prerequisites
- Rust toolchain (rustup + cargo)
- `cargo-lambda` (install: `cargo install cargo-lambda`)
- `zip` (for packaging)

Quick start — Build & package (script)
1. Make the build script executable (if needed):
```bash
chmod +x build-for-lambda.zsh
```
2. Run the script (defaults to arm64):
```
./build-for-lambda.zsh
# for x86_64:
./build-for-lambda.zsh x86_64
```
The script builds the Lambda using cargo lambda and packages the generated bootstrap binary into lambda.zip.

Manual build & package
- Build for arm64:
```
cargo lambda build --release --arm64
```
- Build for x86_64:
```
cargo lambda build --release
```
- Package into a ZIP for upload:
```
zip -j lambda.zip ./target/lambda/lambda-rust-template/bootstrap
```
