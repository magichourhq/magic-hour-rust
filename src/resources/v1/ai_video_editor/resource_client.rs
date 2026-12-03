#[derive(Debug)]
pub struct AiVideoEditorClient<'a> {
    base_client: &'a mut crate::core::base_client::BaseClient,
}
impl<'a> AiVideoEditorClient<'a> {
    pub(crate) fn _new(
        base_client: &'a mut crate::core::base_client::BaseClient,
    ) -> Self {
        Self { base_client }
    }
    /// AI Video Editor
    ///
    /// Edit an existing video with a text prompt.
    ///
    /// 1. Set `assets.video_file_path` to a direct video URL or the `file_path` from [Generate Upload URLs](https://docs.magichour.ai/api-reference/files/generate-asset-upload-urls).
    /// 2. Describe the edit in `style.prompt` and select the clip with `start_seconds` and `end_seconds`. The start time defaults to 0.
    /// 3. Use the returned `id` to [check the project](https://docs.magichour.ai/api-reference/video-projects/get-video-details) until its status is `complete`, then get the result from `downloads`.
    ///
    /// Credits are charged when the job is queued (`credits_charged` in the response). Failed jobs are refunded.
    ///
    /// See the [AI Video Editor](https://magichour.ai/products/ai-video-editor) for examples.
    ///
    /// POST /v1/ai-video-editor
    pub async fn create(
        &mut self,
        request: super::request_types::CreateRequest,
    ) -> crate::SdkResult<crate::models::V1AiVideoEditorCreateResponse> {
        let url = self.base_client.build_url("/v1/ai-video-editor", None);
        let mut builder = reqwest::Client::default().post(&url);
        builder = builder.header("x-sideko-sdk-language", "rust");
        builder = builder.header("content-type", "application/json");
        builder = builder
            .json(
                &crate::models::V1AiVideoEditorCreateBody {
                    model: request.model,
                    name: request.name,
                    references: request.references,
                    resolution: request.resolution,
                    start_seconds: request.start_seconds,
                    assets: request.assets,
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
            crate::models::V1AiVideoEditorCreateResponse,
        >(response)
            .await
    }
}
