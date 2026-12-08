/// The status of the video. Use Get video details to follow one video.
#[derive(serde::Serialize, serde::Deserialize, Debug, Default, Clone)]
pub enum V1VideoProjectsListResponseItemsItemStatusEnum {
    #[default]
    #[serde(rename = "canceled")]
    Canceled,
    #[serde(rename = "complete")]
    Complete,
    #[serde(rename = "draft")]
    Draft,
    #[serde(rename = "error")]
    Error,
    #[serde(rename = "queued")]
    Queued,
    #[serde(rename = "rendering")]
    Rendering,
}
impl std::fmt::Display for V1VideoProjectsListResponseItemsItemStatusEnum {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let str_val = match self {
            V1VideoProjectsListResponseItemsItemStatusEnum::Canceled => "canceled",
            V1VideoProjectsListResponseItemsItemStatusEnum::Complete => "complete",
            V1VideoProjectsListResponseItemsItemStatusEnum::Draft => "draft",
            V1VideoProjectsListResponseItemsItemStatusEnum::Error => "error",
            V1VideoProjectsListResponseItemsItemStatusEnum::Queued => "queued",
            V1VideoProjectsListResponseItemsItemStatusEnum::Rendering => "rendering",
        };
        write!(f, "{}", str_val)
    }
}
