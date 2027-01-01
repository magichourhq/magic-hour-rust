# v1.ai_video_editor

## Module Functions

### AI Video Editor <a name="create"></a>

Edit an existing video with a text prompt.

1. Set `assets.video_file_path` to a direct video URL or the `file_path` from [Generate Upload URLs](https://docs.magichour.ai/api-reference/files/generate-asset-upload-urls).
2. Describe the edit in `style.prompt` and select the clip with `start_seconds` and `end_seconds`. The start time defaults to 0.
3. Use the returned `id` to [check the project](https://docs.magichour.ai/api-reference/video-projects/get-video-details) until its status is `complete`, then get the result from `downloads`.

Credits are charged when the job is queued (`credits_charged` in the response). Failed jobs are refunded.

See the [AI Video Editor](https://magichour.ai/products/ai-video-editor) for examples.

**API Endpoint**: `POST /v1/ai-video-editor`

#### Parameters

| Parameter            | Required | Description                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                    | Example                                                                                                                     |
| -------------------- | :------: | ---------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- | --------------------------------------------------------------------------------------------------------------------------- |
| `assets`             |    ✓     | Provide the assets for video editing.                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                          | `V1AiVideoEditorCreateBodyAssets {video_file_path: "api-assets/id/1234.mp4".to_string()}`                                   |
| `└─ video_file_path` |    ✓     | The video to edit. Use one of these [input file options](https://docs.magichour.ai/integration/inputs-and-outputs#input-files). - A direct file URL. The URL path must end in a supported extension. Keep any signed query parameters. - The `file_path` from a [completed upload](https://docs.magichour.ai/integration/inputs-and-outputs#upload-process) or a compatible [saved asset](https://docs.magichour.ai/integration/inputs-and-outputs#reuse-saved-assets) on the same account.                                                                                                                                                                                                                                                                                                    | `"api-assets/id/1234.mp4".to_string()`                                                                                      |
| `end_seconds`        |    ✓     | End time of your clip in seconds. Must be greater than `start_seconds`. Allowed duration depends on model: `gemini-omni-1.2`: 3-15s, `wan-3.0`: 2-15s, `happywan`: 2-44s, `ltx-2.5`: 0.5-60s (30s at 1080p), `kling-4.0`: 3-30s.                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                               | `5.0`                                                                                                                       |
| `style`              |    ✓     |                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                | `V1AiVideoEditorCreateBodyStyle {prompt: "Change the car color to blue".to_string()}`                                       |
| `└─ prompt`          |    ✓     | The prompt used to edit the video.                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                             | `"Change the car color to blue".to_string()`                                                                                |
| `model`              |    ✗     | Defaults to `gemini-omni-1.2` with a paid plan, a qualifying credit pack purchase or a successful Auto Reload. Otherwise, the default is `ltx-2.5`. * `gemini-omni-1.2`: Best for precise clips up to 15s, references, and high-resolution output. Requires Creator-level model access or higher. * `wan-3.0`: High-quality video with native audio, long clips, and end-frame control. Requires Creator-level model access or higher. * `happywan`: Clips up to 45 seconds with native audio and end-frame control. Requires Creator-level model access or higher. * `ltx-2.5`: Fastest for general scenes, long clips, audio, and rapid iteration. * `kling-4.0`: Create cinematic videos with image and video references and optional audio. Requires Creator-level model access or higher. | `V1AiVideoEditorCreateBodyModelEnum::Ltx25`                                                                                 |
| `name`               |    ✗     | Give your video a custom name for easy identification.                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                         | `"My Video Editor video".to_string()`                                                                                       |
| `references`         |    ✗     | Name references without @ and refer to them as @name in style.prompt. Names must be unique, ignoring case. Maximum 10 references total. Omit for no references. Reference images for gemini-omni-1.2, wan-3.0, happywan, kling-4.0.                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                            | `vec![V1AiVideoEditorCreateBodyReferencesItem {file_path: "api-assets/id/1234.png".to_string(), name: "hero".to_string()}]` |
| `resolution`         |    ✗     | Defaults to `720p` with a paid plan, a qualifying credit pack purchase or a successful Auto Reload. Otherwise, the default is `480p`. If that resolution is unavailable for the selected model, the API uses the lowest resolution available to your account for that model. Supported per model: `gemini-omni-1.2`: 360p, 720p, 1080p, 4k; `wan-3.0`: 480p, 720p, 1080p; `happywan`: 480p, 720p, 1080p; `ltx-2.5`: 480p, 720p, 1080p; `kling-4.0`: 720p, 1080p.                                                                                                                                                                                                                                                                                                                               | `V1AiVideoEditorCreateBodyResolutionEnum::Enum480p`                                                                         |
| `start_seconds`      |    ✗     | Start time of your clip (seconds). Must be ≥ 0.                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                | `0.0`                                                                                                                       |

#### Example Snippet

```rust
let mut client = magic_hour::Client::default()
    .with_bearer_auth(&std::env::var("API_TOKEN").unwrap());
let res = client
    .v1()
    .ai_video_editor()
    .create(magic_hour::resources::v1::ai_video_editor::CreateRequest {
        assets: magic_hour::models::V1AiVideoEditorCreateBodyAssets {
            video_file_path: "api-assets/id/1234.mp4".to_string(),
        },
        end_seconds: 5.0,
        model: Some(magic_hour::models::V1AiVideoEditorCreateBodyModelEnum::Ltx25),
        name: Some("My Video Editor video".to_string()),
        resolution: Some(
            magic_hour::models::V1AiVideoEditorCreateBodyResolutionEnum::Enum480p,
        ),
        start_seconds: Some(0.0),
        style: magic_hour::models::V1AiVideoEditorCreateBodyStyle {
            prompt: "Change the car color to blue".to_string(),
        },
        ..Default::default()
    })
    .await;
```

#### Response

##### Type

[V1AiVideoEditorCreateResponse](/src/models/v1_ai_video_editor_create_response.rs)

##### Example

```rust
V1AiVideoEditorCreateResponse {credits_charged: 450, estimated_frame_cost: 123, id: "cuid-example".to_string()}
```
