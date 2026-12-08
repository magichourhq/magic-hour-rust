/// DeleteRequest
#[derive(serde::Serialize, serde::Deserialize, Debug, Default, Clone)]
pub struct DeleteRequest {
    /// Unique ID of the video project. This value is returned by all of the POST APIs that create a video.
    pub id: String,
}
/// ListRequest
#[derive(serde::Serialize, serde::Deserialize, Debug, Default, Clone)]
pub struct ListRequest {
    /// Opaque pagination cursor from the previous response's next_cursor.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub cursor: Option<String>,
    /// Maximum number of videos to return. Defaults to 20.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub limit: Option<i64>,
    /// Only return videos with this status.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub status: Option<crate::models::V1VideoProjectsListStatusEnum>,
}
/// GetRequest
#[derive(serde::Serialize, serde::Deserialize, Debug, Default, Clone)]
pub struct GetRequest {
    /// Unique ID of the video project. This value is returned by all of the POST APIs that create a video.
    pub id: String,
}
