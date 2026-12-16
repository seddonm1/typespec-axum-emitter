// Runtime checks for discriminated.tsp. test/compile-openapi.mjs appends this file to the generated
// module, so these tests run against the real router. It is hand-written, not generated.

#[cfg(test)]
mod runtime {
    use super::*;
    use axum::body::{Body, to_bytes};
    use axum::http::{Method, Request, header::CONTENT_TYPE};
    use tower::ServiceExt;

    struct Service;

    impl DiscriminatedApi for Service {
        type State = ();

        async fn post_message(
            _: State<()>,
            _: types::PostMessage,
        ) -> Result<types::Message, StatusCode> {
            Ok(serde_json::from_value(
                serde_json::json!({"part": {"type": "text", "text": "ok"}}),
            )
            .unwrap())
        }
    }

    async fn post(body: serde_json::Value) -> (StatusCode, String) {
        let request = Request::builder()
            .method(Method::POST)
            .uri("/messages")
            .header(CONTENT_TYPE, "application/json")
            .body(Body::from(body.to_string()))
            .unwrap();
        let response = router::<Service>()
            .with_state(())
            .oneshot(request)
            .await
            .unwrap();
        let status = response.status();
        let bytes = to_bytes(response.into_body(), 1 << 20).await.unwrap();
        (status, String::from_utf8_lossy(&bytes).into_owned())
    }

    #[tokio::test]
    async fn accepts_each_variant_and_tag_alias() {
        for part in [
            serde_json::json!({"type": "text", "text": "hi"}),
            serde_json::json!({"type": "image", "url": "u"}),
            serde_json::json!({"type": "picture", "url": "u"}),
        ] {
            let (status, message) = post(serde_json::json!({"part": part})).await;
            assert_eq!(status, StatusCode::OK, "{part}: {message}");
        }
    }

    #[tokio::test]
    async fn rejects_unknown_fields_inside_a_variant() {
        let body = serde_json::json!({"part": {"type": "text", "text": "hi", "extra": 1}});
        let (status, message) = post(body).await;
        assert_eq!(status, StatusCode::UNPROCESSABLE_ENTITY, "{message}");
        assert!(message.contains("unknown field `extra`"), "{message}");
    }

    #[tokio::test]
    async fn rejects_unknown_fields_beside_the_union() {
        let body = serde_json::json!({"part": {"type": "text", "text": "hi"}, "extra": 1});
        let (status, message) = post(body).await;
        assert_eq!(status, StatusCode::UNPROCESSABLE_ENTITY, "{message}");
        assert!(message.contains("unknown field `extra`"), "{message}");
    }

    #[tokio::test]
    async fn rejects_an_unknown_tag_and_names_it() {
        let body = serde_json::json!({"part": {"type": "video", "url": "u"}});
        let (status, message) = post(body).await;
        assert_eq!(status, StatusCode::UNPROCESSABLE_ENTITY, "{message}");
        assert!(message.contains("video"), "{message}");
    }

    #[tokio::test]
    async fn rejects_a_variant_field_from_another_variant() {
        let body = serde_json::json!({"part": {"type": "text", "text": "hi", "url": "u"}});
        let (status, message) = post(body).await;
        assert_eq!(status, StatusCode::UNPROCESSABLE_ENTITY, "{message}");
        assert!(message.contains("unknown field `url`"), "{message}");
    }
}
