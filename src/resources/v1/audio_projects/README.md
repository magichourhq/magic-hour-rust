# v1.audio_projects

## Module Functions

[Install the SDK and Tokio](/README.md#install), set `API_TOKEN` and save one request example as `src/main.rs`. Replace `cuid-example` with your project ID. Run the delete example only if you intend to delete that project.

### Delete audio <a name="delete"></a>

Permanently delete the rendered audio file(s). This action is not reversible, please be sure before deleting.

**API Endpoint**: `DELETE /v1/audio-projects/{id}`

#### Parameters

| Parameter | Required | Description                                                                                          | Example                      |
| --------- | :------: | ---------------------------------------------------------------------------------------------------- | ---------------------------- |
| `id`      |    ✓     | Unique ID of the audio project. This value is returned by all of the POST APIs that create an audio. | `"cuid-example".to_string()` |

#### Example Snippet

```rust
#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let mut client = magic_hour::Client::default()
        .with_bearer_auth(&std::env::var("API_TOKEN").unwrap());
    let res = client
        .v1()
        .audio_projects()
        .delete(magic_hour::resources::v1::audio_projects::DeleteRequest {
            id: "cuid-example".to_string(),
        })
        .await;
    println!("{:?}", res?);
    Ok(())
}
```

### Get audio details <a name="get"></a>

Check the progress of a audio project. The `downloads` field is populated after a successful render.

**Statuses**

- `queued` — waiting to start
- `rendering` — in progress
- `complete` — ready; see `downloads`
- `error` — a failure occurred (see `error`)
- `canceled` — user canceled
- `draft` — not used

**API Endpoint**: `GET /v1/audio-projects/{id}`

#### Parameters

| Parameter | Required | Description                                                                                          | Example                      |
| --------- | :------: | ---------------------------------------------------------------------------------------------------- | ---------------------------- |
| `id`      |    ✓     | Unique ID of the audio project. This value is returned by all of the POST APIs that create an audio. | `"cuid-example".to_string()` |

#### Example Snippet

```rust
#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let mut client = magic_hour::Client::default()
        .with_bearer_auth(&std::env::var("API_TOKEN").unwrap());
    let res = client
        .v1()
        .audio_projects()
        .get(magic_hour::resources::v1::audio_projects::GetRequest {
            id: "cuid-example".to_string(),
        })
        .await;
    println!("{:?}", res?);
    Ok(())
}
```

#### Response

##### Type

[V1AudioProjectsGetResponse](/src/models/v1_audio_projects_get_response.rs)

##### Example

```rust
V1AudioProjectsGetResponse {created_at: "1970-01-01T00:00:00".to_string(), credits_charged: 2, downloads: vec![V1AudioProjectsGetResponseDownloadsItem {expires_at: "2099-01-01T00:00:00.000Z".to_string(), url: "https://docs.magichour.ai/get-started/images/voicegeneratorexample1.mp3".to_string()}], duration_seconds: Some(3.92), enabled: true, error: Some(V1AudioProjectsGetResponseError {code: "no_source_face".to_string(), message: "Please use an image with a detectable face".to_string()}), id: "cuid-example".to_string(), name: Some("Example Name".to_string()), status: V1AudioProjectsGetResponseStatusEnum::Complete, type_: "VOICE_GENERATOR".to_string()}
```
