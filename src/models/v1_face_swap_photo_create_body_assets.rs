/// Provide the assets for face swap photo
#[derive(serde::Serialize, serde::Deserialize, Debug, Default, Clone)]
pub struct V1FaceSwapPhotoCreateBodyAssets {
    /// This is the array of face mappings used for multiple face swap. The value is required if `face_swap_mode` is `individual-faces`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub face_mappings: Option<
        Vec<crate::models::V1FaceSwapPhotoCreateBodyAssetsFaceMappingsItem>,
    >,
    /// Choose how to swap faces:
    /// - **all-faces** (recommended) — swap all detected faces using one replacement image
    /// - **individual-faces** — specify exact mappings using `face_mappings`
    #[serde(skip_serializing_if = "Option::is_none")]
    pub face_swap_mode: Option<
        crate::models::V1FaceSwapPhotoCreateBodyAssetsFaceSwapModeEnum,
    >,
    /// This is the image from which the face is extracted. The value is required if `face_swap_mode` is `all-faces`.
    ///
    /// Use one of these [input file options](https://docs.magichour.ai/integration/inputs-and-outputs#input-files).
    ///
    /// - A direct file URL. The URL path must end in a supported extension. Keep any signed query parameters.
    /// - The `file_path` from a [completed upload](https://docs.magichour.ai/integration/inputs-and-outputs#upload-process) or a compatible [saved asset](https://docs.magichour.ai/integration/inputs-and-outputs#reuse-saved-assets) on the same account.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub source_file_path: Option<String>,
    /// This is the image where the face from the source image will be placed. Use one of these [input file options](https://docs.magichour.ai/integration/inputs-and-outputs#input-files).
    ///
    /// - A direct file URL. The URL path must end in a supported extension. Keep any signed query parameters.
    /// - The `file_path` from a [completed upload](https://docs.magichour.ai/integration/inputs-and-outputs#upload-process) or a compatible [saved asset](https://docs.magichour.ai/integration/inputs-and-outputs#reuse-saved-assets) on the same account.
    pub target_file_path: String,
}
