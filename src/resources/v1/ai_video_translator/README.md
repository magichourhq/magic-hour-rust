# v1.ai_video_translator

## Module Functions

[Install the SDK and Tokio](/README.md#install), set `API_TOKEN` and save one request example as `src/main.rs`. Replace the `api-assets/` path with your uploaded file path.

### AI Video Translator <a name="create"></a>

Dub a source video's speech into a supported target language while preserving the speaker's voice and synchronizing lip movements. Supply assets.video_file_path, target_language and end_seconds; start_seconds selects the segment's start. Translation, voice preservation and lip sync are included in one operation, so separate voice cloning and lip-sync jobs are unnecessary for the same dub. For an already prepared replacement recording, use the Lip Sync API instead. Costs credits and returns a project ID; poll GET /v1/video-projects/{id} for status and downloads. Read the parameter definitions for current language, duration, resolution and plan constraints. Review translated meaning, voice likeness and lip timing in the finished video.

**API Endpoint**: `POST /v1/ai-video-translator`

#### Parameters

| Parameter            | Required | Description                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                               | Example                                                                                       |
| -------------------- | :------: | ------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- | --------------------------------------------------------------------------------------------- |
| `assets`             |    ✓     | Source video for the translation job.                                                                                                                                                                                                                                                                                                                                                                                                                                                                                     | `V1AiVideoTranslatorCreateBodyAssets {video_file_path: "api-assets/id/1234.mp4".to_string()}` |
| `└─ video_file_path` |    ✓     | Source video containing the speech to translate. Use one of these [input file options](https://docs.magichour.ai/integration/inputs-and-outputs#input-files). - A direct file URL. The URL path must end in a supported extension. Keep any signed query parameters. - The `file_path` from a [completed upload](https://docs.magichour.ai/integration/inputs-and-outputs#upload-process) or a compatible [saved asset](https://docs.magichour.ai/integration/inputs-and-outputs#reuse-saved-assets) on the same account. | `"api-assets/id/1234.mp4".to_string()`                                                        |
| `end_seconds`        |    ✓     | End time of your clip (seconds). Must be greater than start_seconds. The clip must be 1-30 seconds long.                                                                                                                                                                                                                                                                                                                                                                                                                  | `5.0`                                                                                         |
| `target_language`    |    ✓     | Language to translate the video's speech into.                                                                                                                                                                                                                                                                                                                                                                                                                                                                            | `V1AiVideoTranslatorCreateBodyTargetLanguageEnum::Spanish`                                    |
| `name`               |    ✗     | Give your video a custom name for easy identification.                                                                                                                                                                                                                                                                                                                                                                                                                                                                    | `"My Video Translator video".to_string()`                                                     |
| `resolution`         |    ✗     | Output video resolution. Defaults to 480p. 720p and 1080p require a paid account.                                                                                                                                                                                                                                                                                                                                                                                                                                         | `V1AiVideoTranslatorCreateBodyResolutionEnum::Enum480p`                                       |
| `start_seconds`      |    ✗     | Start time of your clip (seconds). Must be ≥ 0.                                                                                                                                                                                                                                                                                                                                                                                                                                                                           | `0.0`                                                                                         |

#### Example Snippet

```rust
#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let mut client = magic_hour::Client::default()
        .with_bearer_auth(&std::env::var("API_TOKEN").unwrap());
    let res = client
        .v1()
        .ai_video_translator()
        .create(magic_hour::resources::v1::ai_video_translator::CreateRequest {
            assets: magic_hour::models::V1AiVideoTranslatorCreateBodyAssets {
                video_file_path: "api-assets/id/1234.mp4".to_string(),
            },
            end_seconds: 5.0,
            name: Some("My Video Translator video".to_string()),
            resolution: Some(
                magic_hour::models::V1AiVideoTranslatorCreateBodyResolutionEnum::Enum480p,
            ),
            start_seconds: Some(0.0),
            target_language: magic_hour::models::V1AiVideoTranslatorCreateBodyTargetLanguageEnum::Spanish,
        })
        .await;
    println!("{:?}", res?);
    Ok(())
}
```

#### Response

##### Type

[V1AiVideoTranslatorCreateResponse](/src/models/v1_ai_video_translator_create_response.rs)

##### Example

```rust
V1AiVideoTranslatorCreateResponse {credits_charged: 450, estimated_frame_cost: 123, id: "cuid-example".to_string()}
```
