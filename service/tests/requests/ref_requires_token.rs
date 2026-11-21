use loco_rs::testing::prelude::*;
use serial_test::serial;
use zerpto_refdata::app::App;

/// Every `/v1/ref` call answers `401` in the error envelope without a token.
#[tokio::test]
#[serial]
async fn ref_routes_need_a_token() {
    request::<App, _, _>(|request, _ctx| async move {
        for path in [
            "/v1/ref/regions",
            "/v1/ref/regions/reg-0192f3a1-5d2c-7e44-8b1f-3c9a6e0d7b25",
            "/v1/ref/currencies",
        ] {
            let response = request.get(path).await;
            assert_eq!(response.status_code(), 401, "{path}");
            let body: serde_json::Value = response.json();
            assert!(body["error"]["request_id"].is_string(), "{path}");
        }
    })
    .await;
}
