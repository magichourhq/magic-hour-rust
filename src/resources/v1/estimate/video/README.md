# v1.estimate.video

## Module Functions

### Estimate video credits <a name="list"></a>

Get the credits a video create request charges when it is submitted. Pass `tool` and `end_seconds`. For `ai-ugc-ad`, the estimate requires a specific `model` and `resolution` even when the create request can use defaults. For `audio-to-video` and `ai-video-upscaler`, `resolution` is required. Match the settings you plan to use for creation. For `image-to-video` and `text-to-video`, send the returned `model` and `resolution` in the create request to keep this price, because buying credits or changing plans can change the defaults. Tools billed per frame charge an estimate at submission, assuming 30 fps for an uploaded video, and settle to the frames that render. Does not create a project or spend credits. It prices the fields passed here. It does not check whether your plan allows the request, your balance or the rest of the create request.

**API Endpoint**: `GET /v1/estimate/video`

#### Parameters

| Parameter             | Required | Description                                                                                                                                                                                                                                                                                                                                                                                                                                               | Example                                     |
| --------------------- | :------: | --------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- | ------------------------------------------- |
| `end_seconds`         |    ✓     | The `end_seconds` of the create request. Used by every tool.                                                                                                                                                                                                                                                                                                                                                                                              | `5.0`                                       |
| `tool`                |    ✓     | The create endpoint to price, named by its path. For example `image-to-video` for `POST /v1/image-to-video`.                                                                                                                                                                                                                                                                                                                                              | `V1EstimateVideoListToolEnum::ImageToVideo` |
| `audio`               |    ✗     | The `audio` of the create request. Used by `image-to-video`, `text-to-video`. Defaults to `false`.                                                                                                                                                                                                                                                                                                                                                        | `true`                                      |
| `has_references`      |    ✗     | Whether the create request sends `references`. If any is a video, set `has_video_reference` instead, which implies this and prices the video input. Used by `text-to-video`, where it can change the model that `default` selects. Defaults to `false`.                                                                                                                                                                                                   | `true`                                      |
| `has_video_reference` |    ✗     | Whether any of the create request's `references` is a video. Used by `text-to-video`. Defaults to `false`.                                                                                                                                                                                                                                                                                                                                                | `true`                                      |
| `mode`                |    ✗     | The `style.mode` of the create request. Used by `character-replace`. Defaults to `replace`.                                                                                                                                                                                                                                                                                                                                                               | `V1EstimateVideoListModeEnum::Animate`      |
| `model`               |    ✗     | The `model` of the create request. Used by `image-to-video`, `text-to-video`, `ai-ugc-ad`, `ai-video-editor`, `character-replace`. `image-to-video` and `text-to-video` default to `default`, the model the create request picks for your plan, resolution and duration. For `ai-video-editor`, omit the model or pass `default` to price the plan default. For `character-replace`, omit the model to price `wan-animate`, the create request's default. | `"kling-3.0".to_string()`                   |
| `resolution`          |    ✗     | The `resolution` of the create request. Used by `image-to-video`, `text-to-video`, `ai-ugc-ad`, `ai-video-editor`, `character-replace`, `audio-to-video`, `ai-video-translator`, `ai-video-upscaler`, `face-swap`. `image-to-video`, `text-to-video`, `ai-video-editor` and `character-replace` default to the resolution the create request uses for your model and plan. `ai-video-translator` and `face-swap` default to `480p`.                       | `"720p".to_string()`                        |
| `start_seconds`       |    ✗     | The `start_seconds` of the create request, for tools whose create request has it. Defaults to 0.                                                                                                                                                                                                                                                                                                                                                          | `123.0`                                     |

#### Example Snippet

```rust
let mut client = magic_hour::Client::default()
    .with_bearer_auth(&std::env::var("API_TOKEN").unwrap());
let res = client
    .v1()
    .estimate()
    .video()
    .list(magic_hour::resources::v1::estimate::video::ListRequest {
        end_seconds: 5.0,
        tool: magic_hour::models::V1EstimateVideoListToolEnum::ImageToVideo,
        ..Default::default()
    })
    .await;
```

#### Response

##### Type

[V1EstimateVideoListResponse](/src/models/v1_estimate_video_list_response.rs)

##### Example

```rust
V1EstimateVideoListResponse {estimated_credits: 150, model: Some("ltx-2.5".to_string()), resolution: Some("480p".to_string())}
```
