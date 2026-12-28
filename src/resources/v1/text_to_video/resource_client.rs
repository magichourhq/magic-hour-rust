#[derive(Debug)]
pub struct TextToVideoClient<'a> {
    base_client: &'a mut crate::core::base_client::BaseClient,
}
impl<'a> TextToVideoClient<'a> {
    pub(crate) fn _new(
        base_client: &'a mut crate::core::base_client::BaseClient,
    ) -> Self {
        Self { base_client }
    }
    /// Text-to-Video
    ///
    /// Generate a video from a text prompt. A prompt-only request needs `style.prompt` and `end_seconds`. Some models also support media `references`.
    ///
    /// Sign in to [run a sample in the API Playground](https://magichour.ai/developer?tab=playground&tool=text-to-video&ref=docs-api-reference-playground&utm_source=docs&utm_medium=referral&utm_campaign=api-reference) without an API key. Running the sample uses credits.
    ///
    /// Use the returned `id` to [check the project](https://docs.magichour.ai/api-reference/video-projects/get-video-details) until its status is `complete`, then get the result from `downloads`.
    ///
    /// Credits are charged when the job is queued (`credits_charged` in the response). Failed jobs are refunded.
    ///
    /// See [Text-to-Video](https://magichour.ai/products/text-to-video) for examples.
    ///
    /// POST /v1/text-to-video
    pub async fn create(
        &mut self,
        request: super::request_types::CreateRequest,
    ) -> crate::SdkResult<crate::models::V1TextToVideoCreateResponse> {
        let url = self.base_client.build_url("/v1/text-to-video", None);
        let mut builder = reqwest::Client::default().post(&url);
        builder = builder.header("x-sideko-sdk-language", "rust");
        builder = builder.header("content-type", "application/json");
        builder = builder
            .json(
                &crate::models::V1TextToVideoCreateBody {
                    aspect_ratio: request.aspect_ratio,
                    audio: request.audio,
                    model: request.model,
                    name: request.name,
                    orientation: request.orientation,
                    references: request.references,
                    resolution: request.resolution,
                    end_seconds: request.end_seconds,
                    style: request.style,
                },
            );
        builder = self
            .base_client
            .apply_auths_to_builder(builder, &["bearerAuth"])
            .await?;
        let mut response = builder.send().await?;
        response = self.base_client.error_for_status("POST", response).await?;
        crate::core::response::process_json::<
            crate::models::V1TextToVideoCreateResponse,
        >(response)
            .await
    }
}
