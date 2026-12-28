/// The download URL and expiration date of the video project
#[derive(serde::Serialize, serde::Deserialize, Debug, Default, Clone)]
pub struct V1VideoProjectsGetResponseDownloadsItem {
    pub expires_at: String,
    pub url: String,
}
