// Runtime checks for validation.tsp. test/compile-openapi.mjs appends this file to the generated
// module, so these tests run against the real router. It is hand-written, not generated.

#[cfg(test)]
mod runtime {
    use super::*;
    use axum::body::{Body, to_bytes};
    use axum::http::{Method, Request, header::CONTENT_TYPE};
    use tower::ServiceExt;

    struct Service;

    fn widget() -> types::Widget {
        serde_json::from_value(serde_json::json!({
            "name": "ab",
            "slug": "abc",
            "count": 5,
            "tags": ["x"],
        }))
        .unwrap()
    }

    impl ValidationApi for Service {
        type State = ();

        async fn get_widget(
            _: State<()>,
            _: axum::extract::Path<types::GetWidgetPath>,
            _: types::GetWidgetQuery,
        ) -> Result<types::Widget, StatusCode> {
            Ok(widget())
        }

        async fn create_widget(
            _: State<()>,
            _: types::CreateWidget,
        ) -> Result<types::Widget, StatusCode> {
            Ok(widget())
        }
    }

    async fn send(method: Method, uri: &str, body: Option<&str>) -> (StatusCode, String) {
        let mut request = Request::builder().method(method).uri(uri);
        let body = match body {
            Some(body) => {
                request = request.header(CONTENT_TYPE, "application/json");
                Body::from(body.to_owned())
            }
            None => Body::empty(),
        };
        let response = router::<Service>()
            .with_state(())
            .oneshot(request.body(body).unwrap())
            .await
            .unwrap();
        let status = response.status();
        let bytes = to_bytes(response.into_body(), 1 << 20).await.unwrap();
        (status, String::from_utf8_lossy(&bytes).into_owned())
    }

    async fn create(body: serde_json::Value) -> (StatusCode, String) {
        send(Method::POST, "/widgets", Some(&body.to_string())).await
    }

    fn valid() -> serde_json::Value {
        serde_json::json!({"name": "ab", "slug": "abc", "count": 5, "tags": ["x"]})
    }

    fn with(field: &str, value: serde_json::Value) -> serde_json::Value {
        let mut body = valid();
        body[field] = value;
        body
    }

    #[tokio::test]
    async fn accepts_a_valid_request() {
        assert_eq!(create(valid()).await.0, StatusCode::OK);
        assert_eq!(
            send(Method::GET, "/widgets/abc1?limit=5", None).await.0,
            StatusCode::OK
        );
    }

    #[tokio::test]
    async fn rejects_a_field_the_contract_does_not_declare() {
        let (status, message) = create(with("extra", serde_json::json!(1))).await;
        assert_eq!(status, StatusCode::UNPROCESSABLE_ENTITY, "{message}");
        assert!(message.contains("unknown field `extra`"), "{message}");
    }

    #[tokio::test]
    async fn payload_errors_name_the_field_and_the_limit() {
        let cases = [
            ("name", serde_json::json!("a"), "at least 2 characters"),
            ("name", serde_json::json!("abcdefghi"), "at most 8 characters"),
            ("slug", serde_json::json!("ABC"), "does not match the pattern ^[a-z]+$"),
            ("count", serde_json::json!(0), "at least 1"),
            ("count", serde_json::json!(101), "at most 100"),
            ("ratio", serde_json::json!(0.0), "greater than 0"),
            ("ratio", serde_json::json!(1.0), "less than 1"),
            ("tags", serde_json::json!([]), "at least 1 item"),
            ("tags", serde_json::json!(["a", "b", "c", "d"]), "at most 3 items"),
        ];
        for (field, value, expected) in cases {
            let (status, message) = create(with(field, value.clone())).await;
            assert_eq!(status, StatusCode::UNPROCESSABLE_ENTITY, "{field}={value}: {message}");
            assert!(message.contains(field), "{field}={value}: {message}");
            assert!(message.contains(expected), "{field}={value}: {message}");
        }
    }

    #[tokio::test]
    async fn path_errors_name_the_parameter_and_the_limit() {
        for (uri, expected) in [
            ("/widgets/ab", "at least 3 characters"),
            ("/widgets/abcdefghijklm", "at most 12 characters"),
            ("/widgets/ABC", "does not match the pattern ^[a-z0-9]+$"),
        ] {
            let (status, message) = send(Method::GET, uri, None).await;
            assert!(status.is_client_error(), "{uri}: {status} {message}");
            assert!(message.contains("path parameter \"id\""), "{uri}: {message}");
            assert!(message.contains(expected), "{uri}: {message}");
        }
    }

    #[tokio::test]
    async fn query_errors_name_the_parameter_and_the_limit() {
        for uri in ["/widgets/abc?limit=0", "/widgets/abc?limit=51"] {
            let (status, message) = send(Method::GET, uri, None).await;
            assert_eq!(status, StatusCode::BAD_REQUEST, "{uri}: {message}");
            assert!(
                message.contains("limit must be between 1 and 50"),
                "{uri}: {message}"
            );
        }
    }
}
