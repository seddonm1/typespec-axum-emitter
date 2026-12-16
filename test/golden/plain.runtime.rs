// Runtime checks for plain.tsp. test/compile-openapi.mjs appends this file to the generated
// module, so these tests run against the real router. It is hand-written, not generated.

#[cfg(test)]
mod runtime {
    use super::*;
    use axum::body::{Body, to_bytes};
    use axum::http::{Method, Request, header::CONTENT_TYPE};
    use tower::ServiceExt;

    struct Service;

    impl PlainApi for Service {
        type State = ();

        async fn greet(_: State<()>) -> Result<types::Greeting, StatusCode> {
            Ok(serde_json::from_value(serde_json::json!({"message": "hello"})).unwrap())
        }
    }

    async fn send(method: Method, uri: &str) -> axum::response::Response {
        router::<Service>()
            .with_state(())
            .oneshot(Request::builder().method(method).uri(uri).body(Body::empty()).unwrap())
            .await
            .unwrap()
    }

    #[tokio::test]
    async fn serves_json() {
        let response = send(Method::GET, "/hello").await;
        assert_eq!(response.status(), StatusCode::OK);
        assert_eq!(response.headers()[CONTENT_TYPE], "application/json");
        let body = to_bytes(response.into_body(), 1 << 20).await.unwrap();
        assert_eq!(body.as_ref(), br#"{"message":"hello"}"#);
    }

    #[tokio::test]
    async fn rejects_other_methods_and_paths() {
        assert_eq!(send(Method::POST, "/hello").await.status(), StatusCode::METHOD_NOT_ALLOWED);
        assert_eq!(send(Method::GET, "/missing").await.status(), StatusCode::NOT_FOUND);
    }
}
