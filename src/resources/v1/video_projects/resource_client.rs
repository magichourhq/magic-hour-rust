#[derive(Debug)]
pub struct VideoProjectsClient<'a> {
    base_client: &'a mut crate::core::base_client::BaseClient,
}
impl<'a> VideoProjectsClient<'a> {
    pub(crate) fn _new(
        base_client: &'a mut crate::core::base_client::BaseClient,
    ) -> Self {
        Self { base_client }
    }
    /// Delete video
    ///
    /// Delete the video project. This can’t be undone. A 204 confirms project deletion only. For completed projects, Magic Hour also attempts to remove output files.
    ///
    /// DELETE /v1/video-projects/{id}
    pub async fn delete(
        &mut self,
        request: super::request_types::DeleteRequest,
    ) -> crate::SdkResult<()> {
        let url = self
            .base_client
            .build_url(
                &format!(
                    "/v1/video-projects/{}", crate ::core::params::format_string_param(&
                    request.id)
                ),
                None,
            );
        let mut builder = reqwest::Client::default().delete(&url);
        builder = builder.header("x-sideko-sdk-language", "rust");
        builder = self
            .base_client
            .apply_auths_to_builder(builder, &["bearerAuth"])
            .await?;
        let response = builder.send().await?;
        self.base_client.error_for_status("DELETE", response).await?;
        Ok(())
    }
    /// List video projects
    ///
    /// Returns the authenticated account's video projects, newest first. Deleted videos are not included. Filter by status, for example `complete` for finished videos. To get download URLs, pass a project's `id` to Get video details. To fetch the next page, pass the response's next_cursor as cursor.
    ///
    /// GET /v1/video-projects
    pub async fn list(
        &mut self,
        request: super::request_types::ListRequest,
    ) -> crate::SdkResult<crate::models::V1VideoProjectsListResponse> {
        let url = self.base_client.build_url("/v1/video-projects", None);
        let mut builder = reqwest::Client::default().get(&url);
        let mut queries = crate::core::params::QueryParams::default();
        queries
            .add_option(
                "cursor",
                &request.cursor,
                crate::core::params::QueryStyle::Form,
                true,
            );
        queries
            .add_option(
                "limit",
                &request.limit,
                crate::core::params::QueryStyle::Form,
                true,
            );
        queries
            .add_option(
                "status",
                &request.status,
                crate::core::params::QueryStyle::Form,
                true,
            );
        builder = builder.query(&queries.params);
        builder = builder.header("x-sideko-sdk-language", "rust");
        builder = self
            .base_client
            .apply_auths_to_builder(builder, &["bearerAuth"])
            .await?;
        let mut response = builder.send().await?;
        response = self.base_client.error_for_status("GET", response).await?;
        crate::core::response::process_json::<
            crate::models::V1VideoProjectsListResponse,
        >(response)
            .await
    }
    /// Get video details
    ///
    /// Check the progress of a video project. The `downloads` field is populated after a successful render.
    ///
    /// **Statuses**
    /// - `queued` — waiting to start
    /// - `rendering` — in progress
    /// - `complete` — ready; see `downloads`
    /// - `error` — a failure occurred (see `error`)
    /// - `canceled` — user canceled
    /// - `draft` — not used
    ///
    /// GET /v1/video-projects/{id}
    pub async fn get(
        &mut self,
        request: super::request_types::GetRequest,
    ) -> crate::SdkResult<crate::models::V1VideoProjectsGetResponse> {
        let url = self
            .base_client
            .build_url(
                &format!(
                    "/v1/video-projects/{}", crate ::core::params::format_string_param(&
                    request.id)
                ),
                None,
            );
        let mut builder = reqwest::Client::default().get(&url);
        builder = builder.header("x-sideko-sdk-language", "rust");
        builder = self
            .base_client
            .apply_auths_to_builder(builder, &["bearerAuth"])
            .await?;
        let mut response = builder.send().await?;
        response = self.base_client.error_for_status("GET", response).await?;
        crate::core::response::process_json::<
            crate::models::V1VideoProjectsGetResponse,
        >(response)
            .await
    }
}
