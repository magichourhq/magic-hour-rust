/// V1AiImageEditorCreateBody
#[derive(serde::Serialize, serde::Deserialize, Debug, Default, Clone)]
pub struct V1AiImageEditorCreateBody {
    /// The aspect ratio of the output image(s). If not specified, defaults to `auto`. Ignored for `flux-2-klein`, `krea-2`, `mai-image-2.7`, and `mai-image-2.7-flash` when an input image is provided; the output keeps the source image's aspect ratio.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub aspect_ratio: Option<crate::models::V1AiImageEditorCreateBodyAspectRatioEnum>,
    /// Provide the assets for image edit
    pub assets: crate::models::V1AiImageEditorCreateBodyAssets,
    /// Number of images to generate. Maximum varies by model. Defaults to 1 if not specified.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub image_count: Option<f64>,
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
    #[serde(skip_serializing_if = "Option::is_none")]
    pub model: Option<crate::models::V1AiImageEditorCreateBodyModelEnum>,
    /// Give your image a custom name for easy identification.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub name: Option<String>,
    /// Maximum resolution (longest edge) for the output image.
    ///
    /// **Options:**
    /// - `640px` — up to 640px
    /// - `1k` — up to 1024px
    /// - `2k` — up to 2048px
    /// - `4k` — up to 4096px
    /// - `auto` — **Deprecated.** Mapped server-side from your subscription tier to the best matching resolution the model supports
    ///
    /// **Per-model support:**
    /// - `flux-2-klein` - 640px, 1k, 2k
    /// - `flux-3-klein` - 640px, 1k, 2k
    /// - `gpt-image-2` - 640px, 1k, 2k, 4k
    /// - `gpt-image-2.5-flare` - 640px, 1k, 2k, 4k
    /// - `gpt-image-2.6-sunburst` - 1k
    /// - `krea-2` - 640px, 1k
    /// - `mai-image-2.7` - 1k
    /// - `mai-image-2.7-flash` - 1k
    /// - `nano-banana` - 640px, 1k
    /// - `nano-banana-2` - 640px, 1k, 2k, 4k
    /// - `nano-banana-2-lite` - 640px, 1k
    /// - `nano-banana-2.1` - 640px, 1k, 2k, 4k
    /// - `nano-banana-3` - 640px, 1k, 2k, 4k
    /// - `nano-banana-pro` - 1k, 2k, 4k
    /// - `qwen-edit` - 640px, 1k, 2k
    /// - `qwen-image-2.1` - 640px, 1k, 2k
    /// - `seedream-v4` - 640px, 1k, 2k, 4k
    /// - `seedream-v4.5` - 640px, 1k, 2k, 4k
    /// - `seedream-v5-flash` - 640px, 1k, 2k
    /// - `seedream-v5-pro` - 640px, 1k, 2k
    ///
    /// Note: Resolution availability depends on the model and your subscription tier.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub resolution: Option<crate::models::V1AiImageEditorCreateBodyResolutionEnum>,
    pub style: crate::models::V1AiImageEditorCreateBodyStyle,
}
