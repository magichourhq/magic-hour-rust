/// V1VideoProjectsListResponse
#[derive(serde::Serialize, serde::Deserialize, Debug, Default, Clone)]
pub struct V1VideoProjectsListResponse {
    pub items: Vec<crate::models::V1VideoProjectsListResponseItemsItem>,
    /// Cursor for the next page, or null when there are no more videos.
    #[serde(deserialize_with = "crate::core::patch::deserialize_required_nullable")]
    pub next_cursor: Option<String>,
}
