# v1.image_projects

## Module Functions

[Install the SDK and Tokio](/README.md#install), set `API_TOKEN` and save one request example as `src/main.rs`. Replace `cuid-example` with your project ID. Run the delete example only if you intend to delete that project.

### Delete image <a name="delete"></a>

Permanently delete the rendered image(s). This action is not reversible, please be sure before deleting.

**API Endpoint**: `DELETE /v1/image-projects/{id}`

#### Parameters

| Parameter | Required | Description                                                                                          | Example                      |
| --------- | :------: | ---------------------------------------------------------------------------------------------------- | ---------------------------- |
| `id`      |    ✓     | Unique ID of the image project. This value is returned by all of the POST APIs that create an image. | `"cuid-example".to_string()` |

#### Example Snippet

```rust
#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let mut client = magic_hour::Client::default()
        .with_bearer_auth(&std::env::var("API_TOKEN").unwrap());
    let res = client
        .v1()
        .image_projects()
        .delete(magic_hour::resources::v1::image_projects::DeleteRequest {
            id: "cuid-example".to_string(),
        })
        .await;
    println!("{:?}", res?);
    Ok(())
}
```

### Get image details <a name="get"></a>

Check the progress of a image project. The `downloads` field is populated after a successful render.

**Statuses**

- `queued` — waiting to start
- `rendering` — in progress
- `complete` — ready; see `downloads`
- `error` — a failure occurred (see `error`)
- `canceled` — user canceled
- `draft` — not used

**API Endpoint**: `GET /v1/image-projects/{id}`

#### Parameters

| Parameter | Required | Description                                                                                          | Example                      |
| --------- | :------: | ---------------------------------------------------------------------------------------------------- | ---------------------------- |
| `id`      |    ✓     | Unique ID of the image project. This value is returned by all of the POST APIs that create an image. | `"cuid-example".to_string()` |

#### Example Snippet

```rust
#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let mut client = magic_hour::Client::default()
        .with_bearer_auth(&std::env::var("API_TOKEN").unwrap());
    let res = client
        .v1()
        .image_projects()
        .get(magic_hour::resources::v1::image_projects::GetRequest {
            id: "cuid-example".to_string(),
        })
        .await;
    println!("{:?}", res?);
    Ok(())
}
```

#### Response

##### Type

[V1ImageProjectsGetResponse](/src/models/v1_image_projects_get_response.rs)

##### Example

```rust
V1ImageProjectsGetResponse {created_at: "1970-01-01T00:00:00".to_string(), credits_charged: 5, downloads: vec![V1ImageProjectsGetResponseDownloadsItem {expires_at: "2099-01-01T00:00:00.000Z".to_string(), url: "https://d28dkohlqf5vwj.cloudfront.net/api-assets/playground/image-perfume.png".to_string()}], enabled: true, error: Some(V1ImageProjectsGetResponseError {code: "no_source_face".to_string(), message: "Please use an image with a detectable face".to_string()}), id: "cuid-example".to_string(), image_count: 1, name: Some("Example Name".to_string()), status: V1ImageProjectsGetResponseStatusEnum::Complete, total_frame_cost: 123, type_: "AI_IMAGE".to_string()}
```
