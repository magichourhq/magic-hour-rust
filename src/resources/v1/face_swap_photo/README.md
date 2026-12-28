# v1.face_swap_photo

## Module Functions

[Install the SDK and Tokio](/README.md#install), set `API_TOKEN` and save one request example as `src/main.rs`. Replace the `api-assets/` paths with your uploaded file paths.

### Face Swap Photo <a name="create"></a>

Create a face swap photo. Photos start at 10 credits. Cost depends on the selected resolution.

**API Endpoint**: `POST /v1/face-swap-photo`

#### Parameters

| Parameter             | Required | Description                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                            | Example                                                                                                                                                                                                                                                         |
| --------------------- | :------: | -------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- | --------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| `assets`              |    ✓     | Provide the assets for face swap photo                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                 | `V1FaceSwapPhotoCreateBodyAssets {face_swap_mode: Some(V1FaceSwapPhotoCreateBodyAssetsFaceSwapModeEnum::AllFaces), source_file_path: Some("api-assets/id/1234.png".to_string()), target_file_path: "api-assets/id/1234.png".to_string(), ..Default::default()}` |
| `└─ face_mappings`    |    ✗     | This is the array of face mappings used for multiple face swap. The value is required if `face_swap_mode` is `individual-faces`.                                                                                                                                                                                                                                                                                                                                                                                                                                                       | `vec![V1FaceSwapPhotoCreateBodyAssetsFaceMappingsItem {new_face: "api-assets/id/1234.png".to_string(), original_face: "api-assets/id/0-0.png".to_string()}]`                                                                                                    |
| `└─ face_swap_mode`   |    ✗     | Choose how to swap faces: - **all-faces** (recommended) — swap all detected faces using one replacement image - **individual-faces** — specify exact mappings using `face_mappings`                                                                                                                                                                                                                                                                                                                                                                                                    | `V1FaceSwapPhotoCreateBodyAssetsFaceSwapModeEnum::AllFaces`                                                                                                                                                                                                     |
| `└─ source_file_path` |    ✗     | This is the image from which the face is extracted. The value is required if `face_swap_mode` is `all-faces`. Use one of these [input file options](https://docs.magichour.ai/integration/inputs-and-outputs#input-files). - A direct file URL. The URL path must end in a supported extension. Keep any signed query parameters. - The `file_path` from a [completed upload](https://docs.magichour.ai/integration/inputs-and-outputs#upload-process) or a compatible [saved asset](https://docs.magichour.ai/integration/inputs-and-outputs#reuse-saved-assets) on the same account. | `"api-assets/id/1234.png".to_string()`                                                                                                                                                                                                                          |
| `└─ target_file_path` |    ✓     | This is the image where the face from the source image will be placed. Use one of these [input file options](https://docs.magichour.ai/integration/inputs-and-outputs#input-files). - A direct file URL. The URL path must end in a supported extension. Keep any signed query parameters. - The `file_path` from a [completed upload](https://docs.magichour.ai/integration/inputs-and-outputs#upload-process) or a compatible [saved asset](https://docs.magichour.ai/integration/inputs-and-outputs#reuse-saved-assets) on the same account.                                        | `"api-assets/id/1234.png".to_string()`                                                                                                                                                                                                                          |
| `name`                |    ✗     | Give your image a custom name for easy identification.                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                 | `"My Face Swap image".to_string()`                                                                                                                                                                                                                              |
| `resolution`          |    ✗     | 1k and higher require a paid account. Omit this field to keep the default resolution limit and flat rate.                                                                                                                                                                                                                                                                                                                                                                                                                                                                              | `V1FaceSwapPhotoCreateBodyResolutionEnum::Enum1k`                                                                                                                                                                                                               |

#### Example Snippet

```rust
#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let mut client = magic_hour::Client::default()
        .with_bearer_auth(&std::env::var("API_TOKEN").unwrap());
    let res = client
        .v1()
        .face_swap_photo()
        .create(magic_hour::resources::v1::face_swap_photo::CreateRequest {
            assets: magic_hour::models::V1FaceSwapPhotoCreateBodyAssets {
                face_swap_mode: Some(
                    magic_hour::models::V1FaceSwapPhotoCreateBodyAssetsFaceSwapModeEnum::AllFaces,
                ),
                source_file_path: Some("api-assets/id/1234.png".to_string()),
                target_file_path: "api-assets/id/1234.png".to_string(),
                ..Default::default()
            },
            name: Some("My Face Swap image".to_string()),
            resolution: Some(
                magic_hour::models::V1FaceSwapPhotoCreateBodyResolutionEnum::Enum1k,
            ),
        })
        .await;
    println!("{:?}", res?);
    Ok(())
}
```

#### Response

##### Type

[V1FaceSwapPhotoCreateResponse](/src/models/v1_face_swap_photo_create_response.rs)

##### Example

```rust
V1FaceSwapPhotoCreateResponse {credits_charged: 10, frame_cost: 123, id: "cuid-example".to_string()}
```
