// Runtime checks for bearer.tsp. test/compile-openapi.mjs appends this file to the generated
// module, so these tests run against the real router. It is hand-written, not generated.

#[cfg(test)]
mod runtime {
    use super::*;
    use axum::body::{Body, to_bytes};
    use axum::http::{Method, Request, header};
    use tower::ServiceExt;

    struct Service;

    fn item() -> types::Item {
        serde_json::from_value(serde_json::json!({"name": "widget"})).unwrap()
    }

    impl BearerApi for Service {
        type State = ();
        type AuthContext = String;

        async fn get_item(
            _: State<()>,
            _: axum::Extension<std::sync::Arc<String>>,
            _: axum::extract::Path<String>,
        ) -> Result<types::Item, StatusCode> {
            Ok(item())
        }

        async fn create_item(
            _: State<()>,
            _: axum::Extension<std::sync::Arc<String>>,
            _: types::CreateItem,
        ) -> Result<types::Item, StatusCode> {
            Ok(item())
        }
    }

    async fn authorize(
        _: (),
        required: Vec<types::CredentialRequirement>,
    ) -> Result<String, types::AuthorizationError> {
        match &required[0].credential {
            types::Credential::Bearer(token) if token == "good" => Ok(token.clone()),
            types::Credential::Bearer(token) if token == "limited" => {
                Err(types::AuthorizationError::Forbidden)
            }
            _ => Err(types::AuthorizationError::Unauthorized),
        }
    }

    async fn send(
        method: Method,
        uri: &str,
        authorization: Option<&str>,
        body: Option<&str>,
    ) -> (StatusCode, axum::http::HeaderMap, String) {
        let mut request = Request::builder().method(method).uri(uri);
        if let Some(value) = authorization {
            request = request.header(header::AUTHORIZATION, value);
        }
        let body = match body {
            Some(body) => {
                request = request.header(header::CONTENT_TYPE, "application/json");
                Body::from(body.to_owned())
            }
            None => Body::empty(),
        };
        let response = router::<Service>((), authorize)
            .oneshot(request.body(body).unwrap())
            .await
            .unwrap();
        let (status, headers) = (response.status(), response.headers().clone());
        let bytes = to_bytes(response.into_body(), 1 << 20).await.unwrap();
        (status, headers, String::from_utf8_lossy(&bytes).into_owned())
    }

    #[tokio::test]
    async fn accepts_a_verified_token() {
        let (status, _, _) = send(Method::GET, "/items/1", Some("Bearer good"), None).await;
        assert_eq!(status, StatusCode::OK);
    }

    #[tokio::test]
    async fn challenges_a_missing_or_malformed_credential() {
        for authorization in [None, Some("Bearer"), Some("Basic Z29vZDo="), Some("Bearer bad")] {
            let (status, headers, _) = send(Method::GET, "/items/1", authorization, None).await;
            assert_eq!(status, StatusCode::UNAUTHORIZED, "{authorization:?}");
            assert!(headers.contains_key(header::WWW_AUTHENTICATE), "{authorization:?}");
        }
    }

    #[tokio::test]
    async fn reports_a_verified_but_forbidden_token() {
        let (status, _, _) = send(Method::GET, "/items/1", Some("Bearer limited"), None).await;
        assert_eq!(status, StatusCode::FORBIDDEN);
    }

    #[tokio::test]
    async fn authorizes_before_decoding_the_body() {
        // Without credentials, a malformed or constraint-violating body must not change the answer.
        for body in ["{", r#"{"name": ""}"#, r#"{"name": "ok", "extra": 1}"#] {
            let (status, _, message) =
                send(Method::POST, "/items", None, Some(body)).await;
            assert_eq!(status, StatusCode::UNAUTHORIZED, "{body}: {message}");
            let (status, _, message) =
                send(Method::POST, "/items", Some("Bearer limited"), Some(body)).await;
            assert_eq!(status, StatusCode::FORBIDDEN, "{body}: {message}");
        }
    }

    #[tokio::test]
    async fn decodes_the_body_after_authorization() {
        let ok = r#"{"name": "ok"}"#;
        let (status, _, _) = send(Method::POST, "/items", Some("Bearer good"), Some(ok)).await;
        assert_eq!(status, StatusCode::OK);
        for body in ["{", r#"{"name": ""}"#, r#"{"name": "ok", "extra": 1}"#] {
            let (status, _, message) =
                send(Method::POST, "/items", Some("Bearer good"), Some(body)).await;
            assert!(status.is_client_error(), "{body}: {status} {message}");
            assert_ne!(status, StatusCode::UNAUTHORIZED, "{body}");
        }
    }
}
