# v1.body_swap

## Module Functions

[Install the SDK and Tokio](/README.md#install), set `API_TOKEN` and save one request example as `src/main.rs`. Replace the `api-assets/` paths with your uploaded file paths.

### Body Swap <a name="create"></a>

Swap a person into a scene image using Nano Banana 2 Lite (640px/1k) or Nano Banana 2.1 (2k/4k). Credits depend on `resolution` (from 50 credits at 640px upward).

**API Endpoint**: `POST /v1/body-swap`

#### Parameters

| Parameter             | Required | Description                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                           | Example                                                                                                                                      |
| --------------------- | :------: | --------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- | -------------------------------------------------------------------------------------------------------------------------------------------- |
| `assets`              |    ✓     | Person image and scene image for body swap                                                                                                                                                                                                                                                                                                                                                                                                                                                                            | `V1BodySwapCreateBodyAssets {person_file_path: "api-assets/id/1234.png".to_string(), scene_file_path: "api-assets/id/5678.png".to_string()}` |
| `└─ person_file_path` |    ✓     | Image of the person to place into the scene. Use one of these [input file options](https://docs.magichour.ai/integration/inputs-and-outputs#input-files). - A direct file URL. The URL path must end in a supported extension. Keep any signed query parameters. - The `file_path` from a [completed upload](https://docs.magichour.ai/integration/inputs-and-outputs#upload-process) or a compatible [saved asset](https://docs.magichour.ai/integration/inputs-and-outputs#reuse-saved-assets) on the same account. | `"api-assets/id/1234.png".to_string()`                                                                                                       |
| `└─ scene_file_path`  |    ✓     | Original scene image (background). Use one of these [input file options](https://docs.magichour.ai/integration/inputs-and-outputs#input-files). - A direct file URL. The URL path must end in a supported extension. Keep any signed query parameters. - The `file_path` from a [completed upload](https://docs.magichour.ai/integration/inputs-and-outputs#upload-process) or a compatible [saved asset](https://docs.magichour.ai/integration/inputs-and-outputs#reuse-saved-assets) on the same account.           | `"api-assets/id/5678.png".to_string()`                                                                                                       |
| `resolution`          |    ✓     | Output resolution. On Free, use 640px. Resolution determines the credits charged.                                                                                                                                                                                                                                                                                                                                                                                                                                     | `V1BodySwapCreateBodyResolutionEnum::Enum640px`                                                                                              |
| `name`                |    ✗     | Give your image a custom name for easy identification.                                                                                                                                                                                                                                                                                                                                                                                                                                                                | `"My Body Swap image".to_string()`                                                                                                           |

#### Example Snippet

```rust
#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let mut client = magic_hour::Client::default()
        .with_bearer_auth(&std::env::var("API_TOKEN").unwrap());
    let res = client
        .v1()
        .body_swap()
        .create(magic_hour::resources::v1::body_swap::CreateRequest {
            assets: magic_hour::models::V1BodySwapCreateBodyAssets {
                person_file_path: "api-assets/id/1234.png".to_string(),
                scene_file_path: "api-assets/id/5678.png".to_string(),
            },
            name: Some("My Body Swap image".to_string()),
            resolution: magic_hour::models::V1BodySwapCreateBodyResolutionEnum::Enum640px,
        })
        .await;
    println!("{:?}", res?);
    Ok(())
}
```

#### Response

##### Type

[V1BodySwapCreateResponse](/src/models/v1_body_swap_create_response.rs)

##### Example

```rust
V1BodySwapCreateResponse {credits_charged: 50, frame_cost: 123, id: "cuid-example".to_string()}
```
