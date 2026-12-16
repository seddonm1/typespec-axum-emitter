// Runtime checks for multipart.tsp. test/compile-openapi.mjs appends this file to the generated
// module, so these tests run against the real router. It is hand-written, not generated.

#[cfg(test)]
mod runtime {
    use super::*;
    use axum::body::Body;
    use axum::http::{Method, Request, header::CONTENT_TYPE};
    use tower::ServiceExt;

    struct Service;

    impl MultipartApi for Service {
        type State = ();

        async fn upload(_: State<()>, body: types::Upload) -> Result<types::Receipt, StatusCode> {
            Ok(serde_json::from_value(serde_json::json!({"id": body.name})).unwrap())
        }
    }

    fn part(name: &str, value: &str) -> String {
        format!("--b\r\nContent-Disposition: form-data; name=\"{name}\"\r\n\r\n{value}\r\n")
    }

    async fn upload(parts: &[String]) -> StatusCode {
        let body = format!("{}--b--\r\n", parts.concat());
        let request = Request::builder()
            .method(Method::POST)
            .uri("/uploads")
            .header(CONTENT_TYPE, "multipart/form-data; boundary=b")
            .body(Body::from(body))
            .unwrap();
        router::<Service>()
            .with_state(())
            .oneshot(request)
            .await
            .unwrap()
            .status()
    }

    #[tokio::test]
    async fn accepts_the_declared_parts() {
        let parts = [part("name", "demo"), part("file", "bytes"), part("tags", "a")];
        assert_eq!(upload(&parts).await, StatusCode::OK);
    }

    #[tokio::test]
    async fn rejects_a_part_the_contract_does_not_declare() {
        let parts = [part("name", "demo"), part("file", "bytes"), part("extra", "x")];
        assert_eq!(upload(&parts).await, StatusCode::BAD_REQUEST);
    }

    #[tokio::test]
    async fn rejects_a_missing_required_part() {
        assert_eq!(upload(&[part("name", "demo")]).await, StatusCode::BAD_REQUEST);
    }
}
