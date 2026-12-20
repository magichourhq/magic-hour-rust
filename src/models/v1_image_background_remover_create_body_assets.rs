/// Provide the assets for background removal
#[derive(serde::Serialize, serde::Deserialize, Debug, Default, Clone)]
pub struct V1ImageBackgroundRemoverCreateBodyAssets {
    /// The image used as the new background for the image_file_path. This image will be resized to match the image in image_file_path. Please make sure the resolution between the images are similar.
    ///
    /// Use one of these [input file options](https://docs.magichour.ai/integration/inputs-and-outputs#input-files).
    ///
    /// - A direct file URL. The URL path must end in a supported extension. Keep any signed query parameters.
    /// - The `file_path` from a [completed upload](https://docs.magichour.ai/integration/inputs-and-outputs#upload-process) or a compatible [saved asset](https://docs.magichour.ai/integration/inputs-and-outputs#reuse-saved-assets) on the same account.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub background_image_file_path: Option<String>,
    /// The image to remove the background. Use one of these [input file options](https://docs.magichour.ai/integration/inputs-and-outputs#input-files).
    ///
    /// - A direct file URL. The URL path must end in a supported extension. Keep any signed query parameters.
    /// - The `file_path` from a [completed upload](https://docs.magichour.ai/integration/inputs-and-outputs#upload-process) or a compatible [saved asset](https://docs.magichour.ai/integration/inputs-and-outputs#reuse-saved-assets) on the same account.
    pub image_file_path: String,
}
