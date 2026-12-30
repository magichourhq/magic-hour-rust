/// Success
#[derive(serde::Serialize, serde::Deserialize, Debug, Default, Clone)]
pub struct V1VideoProjectsListResponseItemsItem {
    pub created_at: String,
    /// Unique ID of the video. Use it with the [Get video Project API](https://docs.magichour.ai/api-reference/video-projects/get-video-details) to fetch status and downloads.
    pub id: String,
    /// The name of the video.
    #[serde(deserialize_with = "crate::core::patch::deserialize_required_nullable")]
    pub name: Option<String>,
    /// The status of the video. Use Get video details to follow one video.
    pub status: crate::models::V1VideoProjectsListResponseItemsItemStatusEnum,
    /// The type of the video project. Possible values are ANIMATION, AUTO_SUBTITLE, VIDEO_TO_VIDEO, FACE_SWAP, TEXT_TO_VIDEO, IMAGE_TO_VIDEO, LIP_SYNC, TALKING_PHOTO, AVATAR, VIDEO_UPSCALER, VIDEO_EDITOR, CHARACTER_REPLACE, VIDEO_COLORIZER, VIDEO_WATERMARK_REMOVER, VIDEO_COLOR_GRADER, VIDEO_TRANSLATOR, MUSIC_VIDEO, VIDEO_REMIXER, MOTION_GRAPHICS, TRANSITIONS, VIDEO_IMPORT, MUSIC_VIDEO_STORYBOARD, EXTEND, AUDIO_TO_VIDEO, VIDEO_EXPANDER, UGC_AD
    #[serde(rename = "type")]
    pub type_: String,
}
