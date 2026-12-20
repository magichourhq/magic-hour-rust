/// Provide the assets for clothes changer
#[derive(serde::Serialize, serde::Deserialize, Debug, Default, Clone)]
pub struct V1AiClothesChangerCreateBodyAssets {
    /// The image of the outfit. Use one of these [input file options](https://docs.magichour.ai/integration/inputs-and-outputs#input-files).
    ///
    /// - A direct file URL. The URL path must end in a supported extension. Keep any signed query parameters.
    /// - The `file_path` from a [completed upload](https://docs.magichour.ai/integration/inputs-and-outputs#upload-process) or a compatible [saved asset](https://docs.magichour.ai/integration/inputs-and-outputs#reuse-saved-assets) on the same account.
    pub garment_file_path: String,
    /// Type of clothing item to swap. If not provided, swaps the entire outfit.
    /// * `upper_body` - for shirts/jackets
    /// * `lower_body` - for pants/skirts
    /// * `dresses` - for entire outfit (deprecated, use `entire_outfit` instead)
    /// * `entire_outfit` - for entire outfit
    #[serde(skip_serializing_if = "Option::is_none")]
    pub garment_type: Option<
        crate::models::V1AiClothesChangerCreateBodyAssetsGarmentTypeEnum,
    >,
    /// The image with the person. Use one of these [input file options](https://docs.magichour.ai/integration/inputs-and-outputs#input-files).
    ///
    /// - A direct file URL. The URL path must end in a supported extension. Keep any signed query parameters.
    /// - The `file_path` from a [completed upload](https://docs.magichour.ai/integration/inputs-and-outputs#upload-process) or a compatible [saved asset](https://docs.magichour.ai/integration/inputs-and-outputs#reuse-saved-assets) on the same account.
    pub person_file_path: String,
}
