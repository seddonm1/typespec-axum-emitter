// Runtime checks for shared-routes.tsp. test/compile-openapi.mjs appends this file to the generated
// module, so these tests run against the real router. It is hand-written, not generated.

#[cfg(test)]
mod runtime {
    use super::*;
    use axum::body::{Body, to_bytes};
    use axum::http::{Method, Request, header::CONTENT_TYPE};
    use tower::ServiceExt;

    struct Service;

    fn item(name: &str) -> types::Item {
        serde_json::from_value(serde_json::json!({ "name": name })).unwrap()
    }

    // Each handler answers with its own name, so the response shows which one ran.
    impl SharedRoutesApi for Service {
        type State = ();

        async fn create_from_json(
            _: State<()>,
            _: types::CreateFromJson,
        ) -> Result<types::Item, StatusCode> {
            Ok(item("json"))
        }

        async fn create_from_form(
            _: State<()>,
            _: types::CreateFromForm,
        ) -> Result<types::Item, StatusCode> {
            Ok(item("form"))
        }

        async fn list_all(
            _: State<()>,
            _: types::ListAllQuery,
        ) -> Result<types::ListAllBody, StatusCode> {
            Ok(vec![item("list")])
        }
    }

    async fn send(
        method: Method,
        uri: &str,
        content_type: Option<&str>,
        body: &str,
    ) -> (StatusCode, String) {
        let mut request = Request::builder().method(method).uri(uri);
        if let Some(value) = content_type {
            request = request.header(CONTENT_TYPE, value);
        }
        let response = router::<Service>()
            .with_state(())
            .oneshot(request.body(Body::from(body.to_owned())).unwrap())
            .await
            .unwrap();
        let status = response.status();
        let bytes = to_bytes(response.into_body(), 1 << 20).await.unwrap();
        (status, String::from_utf8_lossy(&bytes).into_owned())
    }

    #[tokio::test]
    async fn dispatches_a_json_body_to_the_json_handler() {
        for content_type in ["application/json", "application/json; charset=utf-8", "Application/JSON"] {
            let (status, body) = send(Method::POST, "/items", Some(content_type), r#"{"name":"x"}"#).await;
            assert_eq!(status, StatusCode::OK, "{content_type}: {body}");
            assert!(body.contains("json"), "{content_type}: {body}");
        }
    }

    #[tokio::test]
    async fn dispatches_a_form_body_to_the_form_handler() {
        let (status, body) = send(
            Method::POST,
            "/items",
            Some("application/x-www-form-urlencoded"),
            "name=x",
        )
        .await;
        assert_eq!(status, StatusCode::OK, "{body}");
        assert!(body.contains("form"), "{body}");
    }

    #[tokio::test]
    async fn rejects_a_content_type_no_handler_accepts() {
        for content_type in [Some("text/plain"), Some("multipart/form-data; boundary=b"), None] {
            let (status, body) = send(Method::POST, "/items", content_type, "name=x").await;
            assert_eq!(status, StatusCode::UNSUPPORTED_MEDIA_TYPE, "{content_type:?}: {body}");
        }
    }

    #[tokio::test]
    async fn rejects_a_malformed_body_for_the_selected_handler() {
        let (status, _) = send(Method::POST, "/items", Some("application/json"), "{").await;
        assert!(status.is_client_error(), "{status}");
        // JSON cannot be decoded by the form handler, so the content type must pick the codec.
        let (status, _) = send(
            Method::POST,
            "/items",
            Some("application/x-www-form-urlencoded"),
            r#"{"name":"x"}"#,
        )
        .await;
        assert!(status.is_client_error(), "{status}");
    }

    #[tokio::test]
    async fn serves_the_get_operation_on_the_same_path() {
        let (status, body) = send(Method::GET, "/items", None, "").await;
        assert_eq!(status, StatusCode::OK, "{body}");
        assert!(body.contains("list"), "{body}");
        let (status, _) = send(Method::GET, "/items?kind=all", None, "").await;
        assert_eq!(status, StatusCode::OK);
        let (status, _) = send(Method::GET, "/items?kind=other", None, "").await;
        assert_eq!(status, StatusCode::BAD_REQUEST);
    }
}
