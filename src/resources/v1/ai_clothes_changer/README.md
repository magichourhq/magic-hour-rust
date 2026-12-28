# v1.ai_clothes_changer

## Module Functions

[Install the SDK and Tokio](/README.md#install), set `API_TOKEN` and save one request example as `src/main.rs`. Replace the `api-assets/` paths with your uploaded file paths.

### AI Clothes Changer <a name="create"></a>

Change outfits in photos in seconds with just a photo reference. Each photo costs 25 credits.

**API Endpoint**: `POST /v1/ai-clothes-changer`

#### Parameters

| Parameter              | Required | Description                                                                                                                                                                                                                                                                                                                                                                                                                                                                                         | Example                                                                                                                                                                                                                                        |
| ---------------------- | :------: | --------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- | ---------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| `assets`               |    ✓     | Provide the assets for clothes changer                                                                                                                                                                                                                                                                                                                                                                                                                                                              | `V1AiClothesChangerCreateBodyAssets {garment_file_path: "api-assets/id/outfit.png".to_string(), garment_type: Some(V1AiClothesChangerCreateBodyAssetsGarmentTypeEnum::EntireOutfit), person_file_path: "api-assets/id/model.png".to_string()}` |
| `└─ garment_file_path` |    ✓     | The image of the outfit. Use one of these [input file options](https://docs.magichour.ai/integration/inputs-and-outputs#input-files). - A direct file URL. The URL path must end in a supported extension. Keep any signed query parameters. - The `file_path` from a [completed upload](https://docs.magichour.ai/integration/inputs-and-outputs#upload-process) or a compatible [saved asset](https://docs.magichour.ai/integration/inputs-and-outputs#reuse-saved-assets) on the same account.   | `"api-assets/id/outfit.png".to_string()`                                                                                                                                                                                                       |
| `└─ garment_type`      |    ✗     | Type of clothing item to swap. If not provided, swaps the entire outfit. * `upper_body` - for shirts/jackets * `lower_body` - for pants/skirts * `dresses` - for entire outfit (deprecated, use `entire_outfit` instead) * `entire_outfit` - for entire outfit                                                                                                                                                                                                                                      | `V1AiClothesChangerCreateBodyAssetsGarmentTypeEnum::EntireOutfit`                                                                                                                                                                              |
| `└─ person_file_path`  |    ✓     | The image with the person. Use one of these [input file options](https://docs.magichour.ai/integration/inputs-and-outputs#input-files). - A direct file URL. The URL path must end in a supported extension. Keep any signed query parameters. - The `file_path` from a [completed upload](https://docs.magichour.ai/integration/inputs-and-outputs#upload-process) or a compatible [saved asset](https://docs.magichour.ai/integration/inputs-and-outputs#reuse-saved-assets) on the same account. | `"api-assets/id/model.png".to_string()`                                                                                                                                                                                                        |
| `name`                 |    ✗     | Give your image a custom name for easy identification.                                                                                                                                                                                                                                                                                                                                                                                                                                              | `"My Clothes Changer image".to_string()`                                                                                                                                                                                                       |

#### Example Snippet

```rust
#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let mut client = magic_hour::Client::default()
        .with_bearer_auth(&std::env::var("API_TOKEN").unwrap());
    let res = client
        .v1()
        .ai_clothes_changer()
        .create(magic_hour::resources::v1::ai_clothes_changer::CreateRequest {
            assets: magic_hour::models::V1AiClothesChangerCreateBodyAssets {
                garment_file_path: "api-assets/id/outfit.png".to_string(),
                garment_type: Some(
                    magic_hour::models::V1AiClothesChangerCreateBodyAssetsGarmentTypeEnum::EntireOutfit,
                ),
                person_file_path: "api-assets/id/model.png".to_string(),
            },
            name: Some("My Clothes Changer image".to_string()),
        })
        .await;
    println!("{:?}", res?);
    Ok(())
}
```

#### Response

##### Type

[V1AiClothesChangerCreateResponse](/src/models/v1_ai_clothes_changer_create_response.rs)

##### Example

```rust
V1AiClothesChangerCreateResponse {credits_charged: 25, frame_cost: 123, id: "cuid-example".to_string()}
```
