# v1.ai_qr_code_generator

## Module Functions

[Install the SDK and Tokio](/README.md#install), set `API_TOKEN` and save one request example as `src/main.rs`.

### AI QR Code Generator <a name="create"></a>

Create an AI QR code. Each QR code costs 0 credits.

**API Endpoint**: `POST /v1/ai-qr-code-generator`

#### Parameters

| Parameter      | Required | Description                                                                                                                                                                                                                                 | Example                                                                    |
| -------------- | :------: | ------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- | -------------------------------------------------------------------------- |
| `content`      |    ✓     | The content of the QR code, up to 1273 UTF-8 bytes.                                                                                                                                                                                         | `"https://magichour.ai".to_string()`                                       |
| `style`        |    ✓     |                                                                                                                                                                                                                                             | `V1AiQrCodeGeneratorCreateBodyStyle {art_style: "Watercolor".to_string()}` |
| `└─ art_style` |    ✓     | To use our templates, pass in one of Watercolor, Cyberpunk City, Ink Landscape, Interior Painting, Japanese Street, Mech, Minecraft, Picasso Painting, Game Map, Spaceship, Chinese Painting, Winter Village, or pass any custom art style. | `"Watercolor".to_string()`                                                 |
| `name`         |    ✗     | Give your image a custom name for easy identification.                                                                                                                                                                                      | `"My QR Code image".to_string()`                                           |

#### Example Snippet

```rust
#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let mut client = magic_hour::Client::default()
        .with_bearer_auth(&std::env::var("API_TOKEN").unwrap());
    let res = client
        .v1()
        .ai_qr_code_generator()
        .create(magic_hour::resources::v1::ai_qr_code_generator::CreateRequest {
            content: "https://magichour.ai".to_string(),
            name: Some("My QR Code image".to_string()),
            style: magic_hour::models::V1AiQrCodeGeneratorCreateBodyStyle {
                art_style: "Watercolor".to_string(),
            },
        })
        .await;
    println!("{:?}", res?);
    Ok(())
}
```

#### Response

##### Type

[V1AiQrCodeGeneratorCreateResponse](/src/models/v1_ai_qr_code_generator_create_response.rs)

##### Example

```rust
V1AiQrCodeGeneratorCreateResponse {credits_charged: 0, frame_cost: 123, id: "cuid-example".to_string()}
```
