/// V1VideoImportCreateBodyAssets
#[derive(serde::Serialize, serde::Deserialize, Debug, Default, Clone)]
pub struct V1VideoImportCreateBodyAssets {
    /// Poster image shown for the video. The file_path returned by the upload urls API.
    pub image_file_path: String,
    /// Video to import. The file_path returned by the upload urls API.
    pub video_file_path: String,
}
