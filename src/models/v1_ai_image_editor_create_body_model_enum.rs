/// The AI model to use for image editing. Each model has different capabilities and costs.
///
/// **Models:**
/// - `default` - Use the model we recommend, which will change over time. This is recommended unless you need a specific model. This is the default behavior. Paid requests with more than 3 input images or a saved item use `nano-banana`.
/// - `flux-2-klein` - from 5 credits/image
///   - Supported resolutions: 640px, 1k, 2k
///   - Available for tiers: free, creator, pro, business
///   - Max additional input images: 5
/// - `flux-3-klein` - from 5 credits/image
///   - Supported resolutions: 640px, 1k, 2k
///   - Available for tiers: free, creator, pro, business
///   - Max additional input images: 1
/// - `gpt-image-2` - from 50 credits/image
///   - Supported resolutions: 640px, 1k, 2k, 4k
///   - Available for tiers: creator, pro, business
///   - Max additional input images: 9
/// - `gpt-image-2.5-flare` - from 100 credits/image
///   - Supported resolutions: 640px, 1k, 2k, 4k
///   - Available for tiers: creator, pro, business
///   - Max additional input images: 9
/// - `gpt-image-2.6-sunburst` - from 100 credits/image
///   - Supported resolutions: 1k
///   - Available for tiers: creator, pro, business
///   - Max additional input images: 4
/// - `krea-2` - from 10 credits/image
///   - Supported resolutions: 640px, 1k
///   - Available for tiers: free, creator, pro, business
///   - Max additional input images: 1
/// - `mai-image-2.7` - from 75 credits/image
///   - Supported resolutions: 1k
///   - Available for tiers: creator, pro, business
///   - Max additional input images: 4
/// - `mai-image-2.7-flash` - from 25 credits/image
///   - Supported resolutions: 1k
///   - Available for tiers: creator, pro, business
///   - Max additional input images: 4
/// - `nano-banana` - from 50 credits/image
///   - Supported resolutions: 640px, 1k
///   - Available for tiers: creator, pro, business
///   - Max additional input images: 9
/// - `nano-banana-2` - from 100 credits/image
///   - Supported resolutions: 640px, 1k, 2k, 4k
///   - Available for tiers: creator, pro, business
///   - Max additional input images: 9
/// - `nano-banana-2-lite` - from 50 credits/image
///   - Supported resolutions: 640px, 1k
///   - Available for tiers: creator, pro, business
///   - Max additional input images: 9
/// - `nano-banana-2.1` - from 50 credits/image
///   - Supported resolutions: 640px, 1k, 2k, 4k
///   - Available for tiers: creator, pro, business
///   - Max additional input images: 9
/// - `nano-banana-3` - from 50 credits/image
///   - Supported resolutions: 640px, 1k, 2k, 4k
///   - Available for tiers: creator, pro, business
///   - Max additional input images: 9
/// - `nano-banana-pro` - from 150 credits/image
///   - Supported resolutions: 1k, 2k, 4k
///   - Available for tiers: creator, pro, business
///   - Max additional input images: 9
/// - `qwen-edit` - from 10 credits/image
///   - Supported resolutions: 640px, 1k, 2k
///   - Available for tiers: free, creator, pro, business
///   - Max additional input images: 2
/// - `qwen-image-2.1` - from 10 credits/image
///   - Supported resolutions: 640px, 1k, 2k
///   - Available for tiers: free, creator, pro, business
///   - Max additional input images: 2
/// - `seedream-v4` - from 40 credits/image
///   - Supported resolutions: 640px, 1k, 2k, 4k
///   - Available for tiers: creator, pro, business
///   - Max additional input images: 9
/// - `seedream-v4.5` - from 50 credits/image
///   - Supported resolutions: 640px, 1k, 2k, 4k
///   - Available for tiers: creator, pro, business
///   - Max additional input images: 9
/// - `seedream-v5-flash` - from 30 credits/image
///   - Supported resolutions: 640px, 1k, 2k
///   - Available for tiers: creator, pro, business
///   - Max additional input images: 9
/// - `seedream-v5-pro` - from 75 credits/image
///   - Supported resolutions: 640px, 1k, 2k
///   - Available for tiers: creator, pro, business
///   - Max additional input images: 9
///
#[derive(serde::Serialize, serde::Deserialize, Debug, Default, Clone)]
pub enum V1AiImageEditorCreateBodyModelEnum {
    #[default]
    #[serde(rename = "default")]
    Default,
    #[serde(rename = "flux-2-klein")]
    Flux2Klein,
    #[serde(rename = "flux-3-klein")]
    Flux3Klein,
    #[serde(rename = "gpt-image-2")]
    GptImage2,
    #[serde(rename = "gpt-image-2.5-flare")]
    GptImage25Flare,
    #[serde(rename = "gpt-image-2.6-sunburst")]
    GptImage26Sunburst,
    #[serde(rename = "krea-2")]
    Krea2,
    #[serde(rename = "mai-image-2.7")]
    MaiImage27,
    #[serde(rename = "mai-image-2.7-flash")]
    MaiImage27Flash,
    #[serde(rename = "nano-banana")]
    NanoBanana,
    #[serde(rename = "nano-banana-2")]
    NanoBanana2,
    #[serde(rename = "nano-banana-2-lite")]
    NanoBanana2Lite,
    #[serde(rename = "nano-banana-2.1")]
    NanoBanana21,
    #[serde(rename = "nano-banana-3")]
    NanoBanana3,
    #[serde(rename = "nano-banana-pro")]
    NanoBananaPro,
    #[serde(rename = "qwen-edit")]
    QwenEdit,
    #[serde(rename = "qwen-image-2.1")]
    QwenImage21,
    #[serde(rename = "seedream-v4")]
    SeedreamV4,
    #[serde(rename = "seedream-v4.5")]
    SeedreamV45,
    #[serde(rename = "seedream-v5-flash")]
    SeedreamV5Flash,
    #[serde(rename = "seedream-v5-pro")]
    SeedreamV5Pro,
}
impl std::fmt::Display for V1AiImageEditorCreateBodyModelEnum {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let str_val = match self {
            V1AiImageEditorCreateBodyModelEnum::Default => "default",
            V1AiImageEditorCreateBodyModelEnum::Flux2Klein => "flux-2-klein",
            V1AiImageEditorCreateBodyModelEnum::Flux3Klein => "flux-3-klein",
            V1AiImageEditorCreateBodyModelEnum::GptImage2 => "gpt-image-2",
            V1AiImageEditorCreateBodyModelEnum::GptImage25Flare => "gpt-image-2.5-flare",
            V1AiImageEditorCreateBodyModelEnum::GptImage26Sunburst => {
                "gpt-image-2.6-sunburst"
            }
            V1AiImageEditorCreateBodyModelEnum::Krea2 => "krea-2",
            V1AiImageEditorCreateBodyModelEnum::MaiImage27 => "mai-image-2.7",
            V1AiImageEditorCreateBodyModelEnum::MaiImage27Flash => "mai-image-2.7-flash",
            V1AiImageEditorCreateBodyModelEnum::NanoBanana => "nano-banana",
            V1AiImageEditorCreateBodyModelEnum::NanoBanana2 => "nano-banana-2",
            V1AiImageEditorCreateBodyModelEnum::NanoBanana2Lite => "nano-banana-2-lite",
            V1AiImageEditorCreateBodyModelEnum::NanoBanana21 => "nano-banana-2.1",
            V1AiImageEditorCreateBodyModelEnum::NanoBanana3 => "nano-banana-3",
            V1AiImageEditorCreateBodyModelEnum::NanoBananaPro => "nano-banana-pro",
            V1AiImageEditorCreateBodyModelEnum::QwenEdit => "qwen-edit",
            V1AiImageEditorCreateBodyModelEnum::QwenImage21 => "qwen-image-2.1",
            V1AiImageEditorCreateBodyModelEnum::SeedreamV4 => "seedream-v4",
            V1AiImageEditorCreateBodyModelEnum::SeedreamV45 => "seedream-v4.5",
            V1AiImageEditorCreateBodyModelEnum::SeedreamV5Flash => "seedream-v5-flash",
            V1AiImageEditorCreateBodyModelEnum::SeedreamV5Pro => "seedream-v5-pro",
        };
        write!(f, "{}", str_val)
    }
}
