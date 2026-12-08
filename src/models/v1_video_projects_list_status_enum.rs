/// Only return videos with this status.
#[derive(serde::Serialize, serde::Deserialize, Debug, Default, Clone)]
pub enum V1VideoProjectsListStatusEnum {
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
impl std::fmt::Display for V1VideoProjectsListStatusEnum {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let str_val = match self {
            V1VideoProjectsListStatusEnum::Canceled => "canceled",
            V1VideoProjectsListStatusEnum::Complete => "complete",
            V1VideoProjectsListStatusEnum::Draft => "draft",
            V1VideoProjectsListStatusEnum::Error => "error",
            V1VideoProjectsListStatusEnum::Queued => "queued",
            V1VideoProjectsListStatusEnum::Rendering => "rendering",
        };
        write!(f, "{}", str_val)
    }
}
