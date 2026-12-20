/// 1k and higher require a paid account. Omit this field to keep the default resolution limit and flat rate.
#[derive(serde::Serialize, serde::Deserialize, Debug, Default, Clone)]
pub enum V1FaceSwapPhotoCreateBodyResolutionEnum {
    #[default]
    #[serde(rename = "1k")]
    Enum1k,
    #[serde(rename = "2k")]
    Enum2k,
    #[serde(rename = "4k")]
    Enum4k,
    #[serde(rename = "640px")]
    Enum640px,
}
impl std::fmt::Display for V1FaceSwapPhotoCreateBodyResolutionEnum {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let str_val = match self {
            V1FaceSwapPhotoCreateBodyResolutionEnum::Enum1k => "1k",
            V1FaceSwapPhotoCreateBodyResolutionEnum::Enum2k => "2k",
            V1FaceSwapPhotoCreateBodyResolutionEnum::Enum4k => "4k",
            V1FaceSwapPhotoCreateBodyResolutionEnum::Enum640px => "640px",
        };
        write!(f, "{}", str_val)
    }
}
