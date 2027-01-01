# v1.video_import

## Module Functions

### Import Video <a name="create"></a>

Turn an uploaded video into a completed video project, so it can be downloaded and appears in the project history. Nothing is generated and no credits are charged.

**API Endpoint**: `POST /v1/video-import`

#### Parameters

| Parameter            | Required | Description                                                                      | Example                                                                                                                                        |
| -------------------- | :------: | -------------------------------------------------------------------------------- | ---------------------------------------------------------------------------------------------------------------------------------------------- |
| `assets`             |    ✓     |                                                                                  | `V1VideoImportCreateBodyAssets {image_file_path: "api-assets/id/1234.png".to_string(), video_file_path: "api-assets/id/1234.mp4".to_string()}` |
| `└─ image_file_path` |    ✓     | Poster image shown for the video. The file_path returned by the upload urls API. | `"api-assets/id/1234.png".to_string()`                                                                                                         |
| `└─ video_file_path` |    ✓     | Video to import. The file_path returned by the upload urls API.                  | `"api-assets/id/1234.mp4".to_string()`                                                                                                         |
| `end_seconds`        |    ✓     | End time of your clip (seconds). Must be greater than start_seconds.             | `5.0`                                                                                                                                          |
| `name`               |    ✗     | Give your video a custom name for easy identification.                           | `"My Video Import video".to_string()`                                                                                                          |

#### Example Snippet

```rust
let mut client = magic_hour::Client::default()
    .with_bearer_auth(&std::env::var("API_TOKEN").unwrap());
let res = client
    .v1()
    .video_import()
    .create(magic_hour::resources::v1::video_import::CreateRequest {
        assets: magic_hour::models::V1VideoImportCreateBodyAssets {
            image_file_path: "api-assets/id/1234.png".to_string(),
            video_file_path: "api-assets/id/1234.mp4".to_string(),
        },
        end_seconds: 5.0,
        name: Some("My Video Import video".to_string()),
    })
    .await;
```

#### Response

##### Type

[V1VideoImportCreateResponse](/src/models/v1_video_import_create_response.rs)

##### Example

```rust
V1VideoImportCreateResponse {credits_charged: 450, estimated_frame_cost: 123, id: "cuid-example".to_string()}
```
