# v1.ai_gif_generator

## Module Functions

[Install the SDK and Tokio](/README.md#install), set `API_TOKEN` and save one request example as `src/main.rs`.

### AI GIF Generator <a name="create"></a>

Create an AI GIF. Each GIF costs 50 credits.

**API Endpoint**: `POST /v1/ai-gif-generator`

#### Parameters

| Parameter       | Required | Description                                          | Example                                                                               |
| --------------- | :------: | ---------------------------------------------------- | ------------------------------------------------------------------------------------- |
| `style`         |    ✓     |                                                      | `V1AiGifGeneratorCreateBodyStyle {prompt: "Cute dancing cat, pixel art".to_string()}` |
| `└─ prompt`     |    ✓     | The prompt used for the GIF.                         | `"Cute dancing cat, pixel art".to_string()`                                           |
| `name`          |    ✗     | Give your gif a custom name for easy identification. | `"My AI GIF gif".to_string()`                                                         |
| `output_format` |    ✗     | The output file format for the generated animation.  | `V1AiGifGeneratorCreateBodyOutputFormatEnum::Gif`                                     |

#### Example Snippet

```rust
#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let mut client = magic_hour::Client::default()
        .with_bearer_auth(&std::env::var("API_TOKEN").unwrap());
    let res = client
        .v1()
        .ai_gif_generator()
        .create(magic_hour::resources::v1::ai_gif_generator::CreateRequest {
            name: Some("My AI GIF gif".to_string()),
            output_format: Some(
                magic_hour::models::V1AiGifGeneratorCreateBodyOutputFormatEnum::Gif,
            ),
            style: magic_hour::models::V1AiGifGeneratorCreateBodyStyle {
                prompt: "Cute dancing cat, pixel art".to_string(),
            },
        })
        .await;
    println!("{:?}", res?);
    Ok(())
}
```

#### Response

##### Type

[V1AiGifGeneratorCreateResponse](/src/models/v1_ai_gif_generator_create_response.rs)

##### Example

```rust
V1AiGifGeneratorCreateResponse {credits_charged: 50, frame_cost: 123, id: "cuid-example".to_string()}
```
