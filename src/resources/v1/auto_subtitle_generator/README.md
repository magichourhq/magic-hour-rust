# v1.auto_subtitle_generator

## Module Functions

[Install the SDK and Tokio](/README.md#install), set `API_TOKEN` and save one request example as `src/main.rs`. Replace the `api-assets/` path with your uploaded file path.

### Auto Subtitle Generator <a name="create"></a>

Generate an MP4 with burned-in captions in the video’s spoken language. Use the returned project ID with [Get video details](https://docs.magichour.ai/api-reference/video-projects/get-video-details). When the status is `complete`, download the video from `downloads[].url`. The API offers no SRT or VTT export.

**API Endpoint**: `POST /v1/auto-subtitle-generator`

#### Parameters

| Parameter            | Required | Description                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                       | Example                                                                                                                                                                                                                                                                                                                                                                                                                     |
| -------------------- | :------: | ----------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- | --------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| `assets`             |    ✓     | Provide the assets for auto subtitle generator                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                    | `V1AutoSubtitleGeneratorCreateBodyAssets {video_file_path: "api-assets/id/1234.mp4".to_string()}`                                                                                                                                                                                                                                                                                                                           |
| `└─ video_file_path` |    ✓     | This is the video used to add subtitles. Use one of these [input file options](https://docs.magichour.ai/integration/inputs-and-outputs#input-files). - A direct file URL. The URL path must end in a supported extension. Keep any signed query parameters. - The `file_path` from a [completed upload](https://docs.magichour.ai/integration/inputs-and-outputs#upload-process) or a compatible [saved asset](https://docs.magichour.ai/integration/inputs-and-outputs#reuse-saved-assets) on the same account.                                                                                                                                                 | `"api-assets/id/1234.mp4".to_string()`                                                                                                                                                                                                                                                                                                                                                                                      |
| `end_seconds`        |    ✓     | End time of your clip (seconds). Must be greater than start_seconds.                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                              | `5.0`                                                                                                                                                                                                                                                                                                                                                                                                                       |
| `start_seconds`      |    ✓     | Start time of your clip (seconds). Must be ≥ 0.                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                   | `0.0`                                                                                                                                                                                                                                                                                                                                                                                                                       |
| `style`              |    ✓     | Style of the subtitle. At least one of `.style.template` or `.style.custom_config` must be provided. * If only `.style.template` is provided, default values for the template will be used. * If both are provided, the fields in `.style.custom_config` will be used to overwrite the fields in `.style.template`. * If only `.style.custom_config` is provided, then all fields in `.style.custom_config` will be used. To use custom config only, the following `custom_config` params are required: * `.style.custom_config.font` * `.style.custom_config.text_color` * `.style.custom_config.vertical_position` * `.style.custom_config.horizontal_position` | `V1AutoSubtitleGeneratorCreateBodyStyle {template: Some(V1AutoSubtitleGeneratorCreateBodyStyleTemplateEnum::Karaoke), ..Default::default()}`                                                                                                                                                                                                                                                                                |
| `└─ custom_config`   |    ✗     | Custom subtitle configuration.                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                    | `V1AutoSubtitleGeneratorCreateBodyStyleCustomConfig {font: Some("Noto Sans".to_string()), font_size: Some(24.0), font_style: Some("normal".to_string()), highlighted_text_color: Some("#FFD700".to_string()), horizontal_position: Some("center".to_string()), stroke_color: Some("#000000".to_string()), stroke_width: Some(1.0), text_color: Some("#FFFFFF".to_string()), vertical_position: Some("bottom".to_string())}` |
| `└─ template`        |    ✗     | Preset subtitle templates. Please visit https://magichour.ai/create/auto-subtitle-generator to see the style of the existing templates.                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                           | `V1AutoSubtitleGeneratorCreateBodyStyleTemplateEnum::Karaoke`                                                                                                                                                                                                                                                                                                                                                               |
| `name`               |    ✗     | Give your video a custom name for easy identification.                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                            | `"My Auto Subtitle video".to_string()`                                                                                                                                                                                                                                                                                                                                                                                      |

#### Example Snippet

```rust
#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let mut client = magic_hour::Client::default()
        .with_bearer_auth(&std::env::var("API_TOKEN").unwrap());
    let res = client
        .v1()
        .auto_subtitle_generator()
        .create(magic_hour::resources::v1::auto_subtitle_generator::CreateRequest {
            assets: magic_hour::models::V1AutoSubtitleGeneratorCreateBodyAssets {
                video_file_path: "api-assets/id/1234.mp4".to_string(),
            },
            end_seconds: 5.0,
            name: Some("My Auto Subtitle video".to_string()),
            start_seconds: 0.0,
            style: magic_hour::models::V1AutoSubtitleGeneratorCreateBodyStyle {
                template: Some(
                    magic_hour::models::V1AutoSubtitleGeneratorCreateBodyStyleTemplateEnum::Karaoke,
                ),
                ..Default::default()
            },
        })
        .await;
    println!("{:?}", res?);
    Ok(())
}
```

#### Response

##### Type

[V1AutoSubtitleGeneratorCreateResponse](/src/models/v1_auto_subtitle_generator_create_response.rs)

##### Example

```rust
V1AutoSubtitleGeneratorCreateResponse {credits_charged: 450, estimated_frame_cost: 123, id: "cuid-example".to_string()}
```
