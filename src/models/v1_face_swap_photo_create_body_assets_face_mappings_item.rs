/// V1FaceSwapPhotoCreateBodyAssetsFaceMappingsItem
#[derive(serde::Serialize, serde::Deserialize, Debug, Default, Clone)]
pub struct V1FaceSwapPhotoCreateBodyAssetsFaceMappingsItem {
    /// The face image that will be used to replace the face in the `original_face`. This value is either
    /// - a direct URL to the file. The URL path must end in a supported file extension.
    /// - `file_path` field from the response of the [upload urls API](https://docs.magichour.ai/api-reference/files/generate-asset-upload-urls).
    ///
    /// See the [file upload guide](https://docs.magichour.ai/api-reference/files/generate-asset-upload-urls#input-file) for details.
    ///
    pub new_face: String,
    /// Use the exact face `path` returned by [Get face detection details](https://docs.magichour.ai/api-reference/files/get-face-detection-details) for the target image or video.
    pub original_face: String,
}
