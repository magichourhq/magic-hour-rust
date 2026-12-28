# v1.head_swap

## Module Functions

[Install the SDK and Tokio](/README.md#install), set `API_TOKEN` and save one request example as `src/main.rs`. Replace the `api-assets/` paths with your uploaded file paths.

### Head Swap <a name="create"></a>

Swap a head onto a body image. Images start at 10 credits. Cost depends on the selected resolution.

**API Endpoint**: `POST /v1/head-swap`

#### Parameters

| Parameter           | Required | Deprecated | Description                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                      | Example                                                                                                                                   |
| ------------------- | :------: | :--------: | ---------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- | ----------------------------------------------------------------------------------------------------------------------------------------- |
| `assets`            |    ✓     |     ✗      | Provide the body and head images for head swap                                                                                                                                                                                                                                                                                                                                                                                                                                                                   | `V1HeadSwapCreateBodyAssets {body_file_path: "api-assets/id/1234.png".to_string(), head_file_path: "api-assets/id/5678.png".to_string()}` |
| `└─ body_file_path` |    ✓     |     —      | Image that receives the swapped head. Use one of these [input file options](https://docs.magichour.ai/integration/inputs-and-outputs#input-files). - A direct file URL. The URL path must end in a supported extension. Keep any signed query parameters. - The `file_path` from a [completed upload](https://docs.magichour.ai/integration/inputs-and-outputs#upload-process) or a compatible [saved asset](https://docs.magichour.ai/integration/inputs-and-outputs#reuse-saved-assets) on the same account.   | `"api-assets/id/1234.png".to_string()`                                                                                                    |
| `└─ head_file_path` |    ✓     |     —      | Image of the head to place on the body. Use one of these [input file options](https://docs.magichour.ai/integration/inputs-and-outputs#input-files). - A direct file URL. The URL path must end in a supported extension. Keep any signed query parameters. - The `file_path` from a [completed upload](https://docs.magichour.ai/integration/inputs-and-outputs#upload-process) or a compatible [saved asset](https://docs.magichour.ai/integration/inputs-and-outputs#reuse-saved-assets) on the same account. | `"api-assets/id/5678.png".to_string()`                                                                                                    |
| `max_resolution`    |    ✗     |     ✓      | Deprecated: use `resolution`. Still accepted as a larger-dimension cap, limited by your plan (up to 2048px). Ignored when `resolution` is provided.                                                                                                                                                                                                                                                                                                                                                              | `123`                                                                                                                                     |
| `name`              |    ✗     |     ✗      | Give your image a custom name for easy identification.                                                                                                                                                                                                                                                                                                                                                                                                                                                           | `"My Head Swap image".to_string()`                                                                                                        |
| `resolution`        |    ✗     |     ✗      | 1k and 2k require a paid account. This setting overrides `max_resolution`.                                                                                                                                                                                                                                                                                                                                                                                                                                       | `V1HeadSwapCreateBodyResolutionEnum::Enum1k`                                                                                              |

#### Example Snippet

```rust
#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let mut client = magic_hour::Client::default()
        .with_bearer_auth(&std::env::var("API_TOKEN").unwrap());
    let res = client
        .v1()
        .head_swap()
        .create(magic_hour::resources::v1::head_swap::CreateRequest {
            assets: magic_hour::models::V1HeadSwapCreateBodyAssets {
                body_file_path: "api-assets/id/1234.png".to_string(),
                head_file_path: "api-assets/id/5678.png".to_string(),
            },
            name: Some("My Head Swap image".to_string()),
            resolution: Some(
                magic_hour::models::V1HeadSwapCreateBodyResolutionEnum::Enum1k,
            ),
            ..Default::default()
        })
        .await;
    println!("{:?}", res?);
    Ok(())
}
```

#### Response

##### Type

[V1HeadSwapCreateResponse](/src/models/v1_head_swap_create_response.rs)

##### Example

```rust
V1HeadSwapCreateResponse {credits_charged: 10, frame_cost: 123, id: "cuid-example".to_string()}
```
