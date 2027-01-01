# v1.ai_ugc_ad

## Module Functions

### AI UGC Ad Generator <a name="create"></a>

Create a spoken presenter or ad video from a prepared image, approved script and end_seconds. Supply the image in assets.image_file_path. Synthesized dialogue is included; separate speech generation and lip sync are unnecessary for the same operation. Reuse an approved image directly; use Image Editor only for a requested visual change or a source problem that prevents the shot. For a supplied portrait and an existing recording whose performance must be preserved, use AI Talking Photo instead. Costs credits and returns a project ID; poll GET /v1/video-projects/{id} for status and downloads. Read the parameter definitions for model, script, duration, resolution and plan constraints. Review presenter/product likeness, spoken claims and the complete final word; exact voice matching is not promised.

**API Endpoint**: `POST /v1/ai-ugc-ad`

#### Parameters

| Parameter               | Required | Description                                                                                                                                                                                                                                                                                                                                                                                                                                                                                         | Example                                                                                                    |
| ----------------------- | :------: | --------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- | ---------------------------------------------------------------------------------------------------------- |
| `assets`                |    ✓     |                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                     | `V1AiUgcAdCreateBodyAssets {image_file_path: "api-assets/id/image.jpg".to_string(), ..Default::default()}` |
| `└─ image_file_path`    |    ✓     | Prepared image to animate. Use one of these [input file options](https://docs.magichour.ai/integration/inputs-and-outputs#input-files). - A direct file URL. The URL path must end in a supported extension. Keep any signed query parameters. - The `file_path` from a [completed upload](https://docs.magichour.ai/integration/inputs-and-outputs#upload-process) or a compatible [saved asset](https://docs.magichour.ai/integration/inputs-and-outputs#reuse-saved-assets) on the same account. | `"api-assets/id/image.jpg".to_string()`                                                                    |
| `end_seconds`           |    ✓     | Video duration in seconds. Supported values by model: * kling-3.0: 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15 seconds. * ltx-2.5: 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 15, 20, 25, 30, 35, 40, 45, 50, 55, 60 seconds. * veo3.1: 4, 6, 8, 15, 22, 29, 36, 43, 50, 57, 64, 71, 78, 85, 92, 99, 106, 113, 120, 127, 134, 141 seconds. Free plans are limited to 5 seconds unless a credit pack has been purchased.                                                                                         | `4.0`                                                                                                      |
| `script`                |    ✓     | The words the actor should speak. Character limits apply after trimming: * kling-3.0: 2304 characters. * ltx-2.5: 9804 characters. * veo3.1: 2500 characters. LTX and Kling dialogue wrappers count toward their model prompt limit.                                                                                                                                                                                                                                                                | `"Meet your new everyday essential.".to_string()`                                                          |
| `additional_properties` |    ✗     |                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                     | `std::collections::HashMap::<String, serde_json::Value>::new()`                                            |
| `model`                 |    ✗     | Defaults to kling-3.0 with a paid plan, a qualifying credit pack purchase or a successful Auto Reload. Otherwise, the default is ltx-2.5.                                                                                                                                                                                                                                                                                                                                                           | `V1AiUgcAdCreateBodyModelEnum::Ltx25`                                                                      |
| `resolution`            |    ✗     | Defaults to 720p with a paid plan, a qualifying credit pack purchase or a successful Auto Reload. Otherwise, the default is 480p. The API rejects resolutions unavailable for your model or account.                                                                                                                                                                                                                                                                                                | `V1AiUgcAdCreateBodyResolutionEnum::Enum480p`                                                              |

#### Example Snippet

```rust
let mut client = magic_hour::Client::default()
    .with_bearer_auth(&std::env::var("API_TOKEN").unwrap());
let res = client
    .v1()
    .ai_ugc_ad()
    .create(magic_hour::resources::v1::ai_ugc_ad::CreateRequest {
        assets: magic_hour::models::V1AiUgcAdCreateBodyAssets {
            image_file_path: "api-assets/id/image.jpg".to_string(),
            ..Default::default()
        },
        end_seconds: 4.0,
        model: Some(magic_hour::models::V1AiUgcAdCreateBodyModelEnum::Ltx25),
        resolution: Some(
            magic_hour::models::V1AiUgcAdCreateBodyResolutionEnum::Enum480p,
        ),
        script: "Meet your new everyday essential.".to_string(),
        ..Default::default()
    })
    .await;
```

#### Response

##### Type

[V1AiUgcAdCreateResponse](/src/models/v1_ai_ugc_ad_create_response.rs)

##### Example

```rust
V1AiUgcAdCreateResponse {credits_charged: 450, estimated_frame_cost: 123, id: "cuid-example".to_string()}
```
