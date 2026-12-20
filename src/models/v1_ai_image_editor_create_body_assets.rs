/// Provide the assets for image edit
#[derive(serde::Serialize, serde::Deserialize, Debug, Default, Clone)]
pub struct V1AiImageEditorCreateBodyAssets {
    /// Deprecated: Please use `image_file_paths` instead as edits with multiple images are now supported. The image used in the edit. Use one of these [input file options](https://docs.magichour.ai/integration/inputs-and-outputs#input-files).
    ///
    /// - A direct file URL. The URL path must end in a supported extension. Keep any signed query parameters.
    /// - The `file_path` from a [completed upload](https://docs.magichour.ai/integration/inputs-and-outputs#upload-process) or a compatible [saved asset](https://docs.magichour.ai/integration/inputs-and-outputs#reuse-saved-assets) on the same account.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub image_file_path: Option<String>,
    /// Up to 10 images, including up to 5 saved references depending on the model. From `GET /v1/saved-items`, use `file_path` for a collage or a single image. Mention a single image by @name to use it as a reference. Otherwise it stays a plain photo. Use one of these [input file options](https://docs.magichour.ai/integration/inputs-and-outputs#input-files).
    ///
    /// - A direct file URL. The URL path must end in a supported extension. Keep any signed query parameters.
    /// - The `file_path` from a [completed upload](https://docs.magichour.ai/integration/inputs-and-outputs#upload-process) or a compatible [saved asset](https://docs.magichour.ai/integration/inputs-and-outputs#reuse-saved-assets) on the same account.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub image_file_paths: Option<Vec<String>>,
}
