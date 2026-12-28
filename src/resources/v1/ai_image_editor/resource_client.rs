#[derive(Debug)]
pub struct AiImageEditorClient<'a> {
    base_client: &'a mut crate::core::base_client::BaseClient,
}
impl<'a> AiImageEditorClient<'a> {
    pub(crate) fn _new(
        base_client: &'a mut crate::core::base_client::BaseClient,
    ) -> Self {
        Self { base_client }
    }
    /// AI Image Editor
    ///
    /// Edit images with AI.
    ///
    /// Sign in to [run a sample in the API Playground](https://magichour.ai/developer?tab=playground&tool=ai-image-editor&ref=docs-api-reference-playground&utm_source=docs&utm_medium=referral&utm_campaign=api-reference) without an API key. Running the sample uses credits.
    ///
    /// POST /v1/ai-image-editor
    pub async fn create(
        &mut self,
        request: super::request_types::CreateRequest,
    ) -> crate::SdkResult<crate::models::V1AiImageEditorCreateResponse> {
        let url = self.base_client.build_url("/v1/ai-image-editor", None);
        let mut builder = reqwest::Client::default().post(&url);
        builder = builder.header("x-sideko-sdk-language", "rust");
        builder = builder.header("content-type", "application/json");
        builder = builder
            .json(
                &crate::models::V1AiImageEditorCreateBody {
                    aspect_ratio: request.aspect_ratio,
                    image_count: request.image_count,
                    model: request.model,
                    name: request.name,
                    resolution: request.resolution,
                    assets: request.assets,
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
            crate::models::V1AiImageEditorCreateResponse,
        >(response)
            .await
    }
}
