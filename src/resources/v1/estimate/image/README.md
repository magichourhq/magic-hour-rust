# v1.estimate.image

## Module Functions

[Install the SDK and Tokio](/README.md#install), set `API_TOKEN` and save one request example as `src/main.rs`.

### Estimate image credits <a name="list"></a>

Get the credits an image create request charges. Pass `tool` and match the settings you plan to use for creation. For `body-swap`, `resolution` is required. For `ai-image-upscaler`, `scale_factor` is required. Does not create a project or spend credits. It prices the fields passed here. It does not check your plan, your balance or the rest of the create request.

**API Endpoint**: `GET /v1/estimate/image`

#### Parameters

| Parameter      | Required | Description                                                                                                                                                                                                                                                                                   | Example                                      |
| -------------- | :------: | --------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- | -------------------------------------------- |
| `tool`         |    ✓     | The create endpoint to price, named by its path. For example `ai-image-editor` for `POST /v1/ai-image-editor`.                                                                                                                                                                                | `V1EstimateImageListToolEnum::AiImageEditor` |
| `image_count`  |    ✗     | The `image_count` of the create request. Used by `ai-image-generator`, `ai-image-editor`. Defaults to 1.                                                                                                                                                                                      | `4`                                          |
| `mode`         |    ✗     | The `style.mode` of the create request. Used by `ai-image-upscaler`. One of `preserve`, `balanced`, `creative`. Defaults to `balanced`.                                                                                                                                                       | `"string".to_string()`                       |
| `model`        |    ✗     | The `model` of the create request. Used by `ai-image-generator`, `ai-image-editor`. Omit it or pass `default` to price the model the create request uses for your plan.                                                                                                                       | `"nano-banana-2.1".to_string()`              |
| `resolution`   |    ✗     | The `resolution` of the create request. Used by `ai-image-generator`, `ai-image-editor`, `body-swap`, `head-swap`, `face-swap-photo`. One of `640px`, `1k`, `2k`, `4k`. `ai-image-generator` and `ai-image-editor` default to the resolution the create request uses for your model and plan. | `"2k".to_string()`                           |
| `scale_factor` |    ✗     | The `scale_factor` of the create request. Used by `ai-image-upscaler`. One of `2`, `4`.                                                                                                                                                                                                       | `123.0`                                      |

#### Example Snippet

```rust
#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let mut client = magic_hour::Client::default()
        .with_bearer_auth(&std::env::var("API_TOKEN").unwrap());
    let res = client
        .v1()
        .estimate()
        .image()
        .list(magic_hour::resources::v1::estimate::image::ListRequest {
            tool: magic_hour::models::V1EstimateImageListToolEnum::AiImageEditor,
            ..Default::default()
        })
        .await;
    println!("{:?}", res?);
    Ok(())
}
```

#### Response

##### Type

[V1EstimateImageListResponse](/src/models/v1_estimate_image_list_response.rs)

##### Example

```rust
V1EstimateImageListResponse {estimated_credits: 150}
```
