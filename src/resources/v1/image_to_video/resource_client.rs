#[derive(Debug)]
pub struct ImageToVideoClient<'a> {
    base_client: &'a mut crate::core::base_client::BaseClient,
}
impl<'a> ImageToVideoClient<'a> {
    pub(crate) fn _new(
        base_client: &'a mut crate::core::base_client::BaseClient,
    ) -> Self {
        Self { base_client }
    }
    /// Image-to-Video
    ///
    /// Animate a starting image. Set `assets.image_file_path` to a direct image file URL or the `file_path` from [Generate Upload URLs](https://docs.magichour.ai/api-reference/files/generate-asset-upload-urls). Set `end_seconds` for the clip length and use `style.prompt` to guide the motion. For models that support an end frame, set `assets.end_image_file_path` to the final image.
    ///
    /// Sign in to [run a sample in the API Playground](https://magichour.ai/developer?tab=playground&tool=image-to-video&ref=docs-api-reference-playground&utm_source=docs&utm_medium=referral&utm_campaign=api-reference) without an API key. Running the sample uses credits.
    ///
    /// Use the returned `id` to [check the project](https://docs.magichour.ai/api-reference/video-projects/get-video-details) until its status is `complete`, then get the result from `downloads`.
    ///
    /// Credits are charged when the job is queued (`credits_charged` in the response). Failed jobs are refunded.
    ///
    /// ### Plan a 60-second landscape clip
    ///
    /// Start with a 16:9 image and set `model` to `ltx-2.5`, `end_seconds` to `60`, and `resolution` to `1080p`. One job uses 4320 credits and requires Creator-level access.
    ///
    /// The 1080p setting delivers a 1920 × 1080 video for a 16:9 source. LTX-2.5 generates at a lower resolution and upscales during export, so this setting cannot meet a native 1080p requirement.
    ///
    /// See [Image-to-Video](https://magichour.ai/products/image-to-video) for examples.
    ///
    /// POST /v1/image-to-video
    pub async fn create(
        &mut self,
        request: super::request_types::CreateRequest,
    ) -> crate::SdkResult<crate::models::V1ImageToVideoCreateResponse> {
        let url = self.base_client.build_url("/v1/image-to-video", None);
        let mut builder = reqwest::Client::default().post(&url);
        builder = builder.header("x-sideko-sdk-language", "rust");
        builder = builder.header("content-type", "application/json");
        builder = builder
            .json(
                &crate::models::V1ImageToVideoCreateBody {
                    audio: request.audio,
                    height: request.height,
                    model: request.model,
                    name: request.name,
                    resolution: request.resolution,
                    style: request.style,
                    width: request.width,
                    assets: request.assets,
                    end_seconds: request.end_seconds,
                },
            );
        builder = self
            .base_client
            .apply_auths_to_builder(builder, &["bearerAuth"])
            .await?;
        let mut response = builder.send().await?;
        response = self.base_client.error_for_status("POST", response).await?;
        crate::core::response::process_json::<
            crate::models::V1ImageToVideoCreateResponse,
        >(response)
            .await
    }
}
