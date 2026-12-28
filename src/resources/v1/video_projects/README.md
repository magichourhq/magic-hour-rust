# v1.video_projects

## Module Functions

[Install the SDK and Tokio](/README.md#install), set `API_TOKEN` and save one request example as `src/main.rs`. Replace `cuid-example` with your project ID. Run the delete example only if you intend to delete that project.

### Delete video <a name="delete"></a>

Delete the video project. This can’t be undone. A 204 confirms project deletion only. For completed projects, Magic Hour also attempts to remove output files.

**API Endpoint**: `DELETE /v1/video-projects/{id}`

#### Parameters

| Parameter | Required | Description                                                                                         | Example                      |
| --------- | :------: | --------------------------------------------------------------------------------------------------- | ---------------------------- |
| `id`      |    ✓     | Unique ID of the video project. This value is returned by all of the POST APIs that create a video. | `"cuid-example".to_string()` |

#### Example Snippet

```rust
#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let mut client = magic_hour::Client::default()
        .with_bearer_auth(&std::env::var("API_TOKEN").unwrap());
    let res = client
        .v1()
        .video_projects()
        .delete(magic_hour::resources::v1::video_projects::DeleteRequest {
            id: "cuid-example".to_string(),
        })
        .await;
    println!("{:?}", res?);
    Ok(())
}
```

### List video projects <a name="list"></a>

Returns the authenticated account's video projects, newest first. Deleted videos are not included. Filter by status, for example `complete` for finished videos. To get download URLs, pass a project's `id` to Get video details. To fetch the next page, pass the response's next_cursor as cursor.

**API Endpoint**: `GET /v1/video-projects`

#### Parameters

| Parameter | Required | Description                                                        | Example                                   |
| --------- | :------: | ------------------------------------------------------------------ | ----------------------------------------- |
| `cursor`  |    ✗     | Opaque pagination cursor from the previous response's next_cursor. | `"string".to_string()`                    |
| `limit`   |    ✗     | Maximum number of videos to return. Defaults to 20.                | `20`                                      |
| `status`  |    ✗     | Only return videos with this status.                               | `V1VideoProjectsListStatusEnum::Complete` |

#### Example Snippet

```rust
#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let mut client = magic_hour::Client::default()
        .with_bearer_auth(&std::env::var("API_TOKEN").unwrap());
    let res = client
        .v1()
        .video_projects()
        .list(magic_hour::resources::v1::video_projects::ListRequest {
            limit: Some(20),
            status: Some(magic_hour::models::V1VideoProjectsListStatusEnum::Complete),
            ..Default::default()
        })
        .await;
    println!("{:?}", res?);
    Ok(())
}
```

#### Response

##### Type

[V1VideoProjectsListResponse](/src/models/v1_video_projects_list_response.rs)

##### Example

```rust
V1VideoProjectsListResponse {items: vec![V1VideoProjectsListResponseItemsItem {created_at: "1970-01-01T00:00:00".to_string(), id: "cuid-example".to_string(), name: Some("Example Name".to_string()), status: V1VideoProjectsListResponseItemsItemStatusEnum::Complete, type_: "FACE_SWAP".to_string()}], next_cursor: Some("string".to_string())}
```

### Get video details <a name="get"></a>

Check the progress of a video project. The `downloads` field is populated after a successful render.

**Statuses**

- `queued` — waiting to start
- `rendering` — in progress
- `complete` — ready; see `downloads`
- `error` — a failure occurred (see `error`)
- `canceled` — user canceled
- `draft` — not used

**API Endpoint**: `GET /v1/video-projects/{id}`

#### Parameters

| Parameter | Required | Description                                                                                         | Example                      |
| --------- | :------: | --------------------------------------------------------------------------------------------------- | ---------------------------- |
| `id`      |    ✓     | Unique ID of the video project. This value is returned by all of the POST APIs that create a video. | `"cuid-example".to_string()` |

#### Example Snippet

```rust
#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let mut client = magic_hour::Client::default()
        .with_bearer_auth(&std::env::var("API_TOKEN").unwrap());
    let res = client
        .v1()
        .video_projects()
        .get(magic_hour::resources::v1::video_projects::GetRequest {
            id: "cuid-example".to_string(),
        })
        .await;
    println!("{:?}", res?);
    Ok(())
}
```

#### Response

##### Type

[V1VideoProjectsGetResponse](/src/models/v1_video_projects_get_response.rs)

##### Example

```rust
V1VideoProjectsGetResponse {created_at: "1970-01-01T00:00:00".to_string(), credits_charged: 450, download: Some(V1VideoProjectsGetResponseDownload {expires_at: "2099-01-01T00:00:00.000Z".to_string(), url: "https://d28dkohlqf5vwj.cloudfront.net/api-assets/examples/face-swap-compressed.mp4".to_string()}), downloads: vec![V1VideoProjectsGetResponseDownloadsItem {expires_at: "2099-01-01T00:00:00.000Z".to_string(), url: "https://d28dkohlqf5vwj.cloudfront.net/api-assets/examples/face-swap-compressed.mp4".to_string()}], enabled: true, end_seconds: 5.0, error: Some(V1VideoProjectsGetResponseError {code: "no_source_face".to_string(), message: "Please use an image with a detectable face".to_string()}), fps: 30.0, height: 674, id: "cuid-example".to_string(), name: Some("Example Name".to_string()), start_seconds: 0.0, status: V1VideoProjectsGetResponseStatusEnum::Complete, total_frame_cost: 123, type_: "FACE_SWAP".to_string(), width: 1200}
```
