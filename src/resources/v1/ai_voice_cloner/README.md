# v1.ai_voice_cloner

## Module Functions

[Install the SDK and Tokio](/README.md#install), set `API_TOKEN` and save one request example as `src/main.rs`. Replace the `api-assets/` path with your uploaded file path.

### AI Voice Cloner <a name="create"></a>

Clone a voice from an audio sample and generate speech.

- Each character costs 0.1 credits.
- The cost is rounded up to the nearest whole number

**API Endpoint**: `POST /v1/ai-voice-cloner`

#### Parameters

| Parameter            | Required | Description                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                 | Example                                                                                                                                                                          |
| -------------------- | :------: | ----------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- | -------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| `assets`             |    ✓     | Provide the assets for voice cloning.                                                                                                                                                                                                                                                                                                                                                                                                                                                                       | `V1AiVoiceClonerCreateBodyAssets {audio_file_path: "api-assets/id/1234.mp3".to_string()}`                                                                                        |
| `└─ audio_file_path` |    ✓     | The audio used to clone the voice. Use one of these [input file options](https://docs.magichour.ai/integration/inputs-and-outputs#input-files). - A direct file URL. The URL path must end in a supported extension. Keep any signed query parameters. - The `file_path` from a [completed upload](https://docs.magichour.ai/integration/inputs-and-outputs#upload-process) or a compatible [saved asset](https://docs.magichour.ai/integration/inputs-and-outputs#reuse-saved-assets) on the same account. | `"api-assets/id/1234.mp3".to_string()`                                                                                                                                           |
| `style`              |    ✓     |                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                             | `V1AiVoiceClonerCreateBodyStyle {language: Some(V1AiVoiceClonerCreateBodyStyleLanguageEnum::Spanish), prompt: "Hello, this is my cloned voice.".to_string(), speed: Some(1.15)}` |
| `└─ language`        |    ✗     | Spoken language. Use a canonical lowercase language name, or auto to detect the language from the text. Defaults to auto.                                                                                                                                                                                                                                                                                                                                                                                   | `V1AiVoiceClonerCreateBodyStyleLanguageEnum::Spanish`                                                                                                                            |
| `└─ prompt`          |    ✓     | Text used to generate speech from the cloned voice. The character limit is 10000 characters.                                                                                                                                                                                                                                                                                                                                                                                                                | `"Hello, this is my cloned voice.".to_string()`                                                                                                                                  |
| `└─ speed`           |    ✗     | Speech speed multiplier, from 0.75 to 1.30 inclusive. Defaults to 1 (normal speed).                                                                                                                                                                                                                                                                                                                                                                                                                         | `1.15`                                                                                                                                                                           |
| `name`               |    ✗     | Give your audio a custom name for easy identification.                                                                                                                                                                                                                                                                                                                                                                                                                                                      | `"My Voice Cloner audio".to_string()`                                                                                                                                            |

#### Example Snippet

```rust
#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let mut client = magic_hour::Client::default()
        .with_bearer_auth(&std::env::var("API_TOKEN").unwrap());
    let res = client
        .v1()
        .ai_voice_cloner()
        .create(magic_hour::resources::v1::ai_voice_cloner::CreateRequest {
            assets: magic_hour::models::V1AiVoiceClonerCreateBodyAssets {
                audio_file_path: "api-assets/id/1234.mp3".to_string(),
            },
            name: Some("My Voice Cloner audio".to_string()),
            style: magic_hour::models::V1AiVoiceClonerCreateBodyStyle {
                language: Some(
                    magic_hour::models::V1AiVoiceClonerCreateBodyStyleLanguageEnum::Spanish,
                ),
                prompt: "Hello, this is my cloned voice.".to_string(),
                speed: Some(1.15),
            },
        })
        .await;
    println!("{:?}", res?);
    Ok(())
}
```

#### Response

##### Type

[V1AiVoiceClonerCreateResponse](/src/models/v1_ai_voice_cloner_create_response.rs)

##### Example

```rust
V1AiVoiceClonerCreateResponse {credits_charged: 1, id: "cuid-example".to_string()}
```
