# v1.estimate.audio

## Module Functions

[Install the SDK and Tokio](/README.md#install), set `API_TOKEN` and save one request example as `src/main.rs`.

### Estimate audio credits <a name="list"></a>

Get the credits an audio create request charges. Pass `tool` and the required field for that tool. For `ai-voice-generator` and `ai-voice-cloner`, pass `character_count` (1 to 10,000). For `ai-music-generator`, pass `duration` in seconds (15 to 300). Does not create a project or spend credits. It prices the fields passed here. It does not check your plan, your balance or the rest of the create request.

**API Endpoint**: `GET /v1/estimate/audio`

#### Parameters

| Parameter         | Required | Description                                                                                                            | Example                                         |
| ----------------- | :------: | ---------------------------------------------------------------------------------------------------------------------- | ----------------------------------------------- |
| `tool`            |    ✓     | The create endpoint to price, named by its path. For example `ai-voice-generator` for `POST /v1/ai-voice-generator`.   | `V1EstimateAudioListToolEnum::AiVoiceGenerator` |
| `character_count` |    ✗     | The number of characters in the `style.prompt` of the create request. Used by `ai-voice-generator`, `ai-voice-cloner`. | `120`                                           |
| `duration`        |    ✗     | The `duration` of the create request. Used by `ai-music-generator`.                                                    | `123`                                           |

#### Example Snippet

```rust
#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let mut client = magic_hour::Client::default()
        .with_bearer_auth(&std::env::var("API_TOKEN").unwrap());
    let res = client
        .v1()
        .estimate()
        .audio()
        .list(magic_hour::resources::v1::estimate::audio::ListRequest {
            character_count: Some(120),
            tool: magic_hour::models::V1EstimateAudioListToolEnum::AiVoiceGenerator,
            ..Default::default()
        })
        .await;
    println!("{:?}", res?);
    Ok(())
}
```

#### Response

##### Type

[V1EstimateAudioListResponse](/src/models/v1_estimate_audio_list_response.rs)

##### Example

```rust
V1EstimateAudioListResponse {estimated_credits: 12}
```
