#[serial_test::serial]
#[tokio::test]
async fn test_delete_204_success_all_params() {
    let mut client = magic_hour::Client::default()
        .with_bearer_auth("API_TOKEN")
        .with_environment(magic_hour::Environment::MockServer);
    let res = client
        .v1()
        .video_projects()
        .delete(magic_hour::resources::v1::video_projects::DeleteRequest {
            id: "cuid-example".to_string(),
        })
        .await;
    println!("{res:?}");
    assert!(res.is_ok());
}
#[serial_test::serial]
#[tokio::test]
async fn test_list_200_success_all_params() {
    let mut client = magic_hour::Client::default()
        .with_bearer_auth("API_TOKEN")
        .with_environment(magic_hour::Environment::MockServer);
    let res = client
        .v1()
        .video_projects()
        .list(magic_hour::resources::v1::video_projects::ListRequest {
            cursor: Some("string".to_string()),
            limit: Some(20),
            status: Some(magic_hour::models::V1VideoProjectsListStatusEnum::Complete),
        })
        .await;
    println!("{res:?}");
    assert!(res.is_ok());
}
#[serial_test::serial]
#[tokio::test]
async fn test_list_200_success_required_only() {
    let mut client = magic_hour::Client::default()
        .with_bearer_auth("API_TOKEN")
        .with_environment(magic_hour::Environment::MockServer);
    let res = client
        .v1()
        .video_projects()
        .list(magic_hour::resources::v1::video_projects::ListRequest {
            limit: Some(20),
            status: Some(magic_hour::models::V1VideoProjectsListStatusEnum::Complete),
            ..Default::default()
        })
        .await;
    println!("{res:?}");
    assert!(res.is_ok());
}
#[serial_test::serial]
#[tokio::test]
async fn test_get_200_success_all_params() {
    let mut client = magic_hour::Client::default()
        .with_bearer_auth("API_TOKEN")
        .with_environment(magic_hour::Environment::MockServer);
    let res = client
        .v1()
        .video_projects()
        .get(magic_hour::resources::v1::video_projects::GetRequest {
            id: "cuid-example".to_string(),
        })
        .await;
    println!("{res:?}");
    assert!(res.is_ok());
}
