// Runtime checks for apikeys.tsp. test/compile-openapi.mjs appends this file to the generated
// module, so these tests run against the real router. It is hand-written, not generated.

#[cfg(test)]
mod runtime {
    use super::*;
    use axum::body::{Body, to_bytes};
    use axum::http::{Method, Request, header};
    use tower::ServiceExt;

    struct Service;

    impl ApiKeysApi for Service {
        type State = ();
        // The scheme that authorized the request, so tests can see which alternative matched.
        type AuthContext = String;

        async fn hello(
            _: State<()>,
            authorization: axum::Extension<std::sync::Arc<String>>,
            query: types::HelloQuery,
        ) -> Result<types::Reply, StatusCode> {
            let message = format!("{} {}", authorization.0, query.name.unwrap_or_default());
            Ok(serde_json::from_value(serde_json::json!({"message": message})).unwrap())
        }
    }

    async fn authorize(
        _: (),
        required: Vec<types::CredentialRequirement>,
    ) -> Result<String, types::AuthorizationError> {
        let requirement = &required[0];
        match &requirement.credential {
            types::Credential::Basic { username, password }
                if username == "user" && password == "pass" =>
            {
                Ok(requirement.scheme.to_owned())
            }
            types::Credential::ApiKey(key) if key == "secret key" => {
                Ok(requirement.scheme.to_owned())
            }
            types::Credential::ApiKey(key) if key == "limited" => {
                Err(types::AuthorizationError::Forbidden)
            }
            _ => Err(types::AuthorizationError::Unauthorized),
        }
    }

    async fn get(uri: &str, authorization: Option<&str>) -> (StatusCode, String) {
        let mut request = Request::builder().method(Method::GET).uri(uri);
        if let Some(value) = authorization {
            request = request.header(header::AUTHORIZATION, value);
        }
        let response = router::<Service>((), authorize)
            .oneshot(request.body(Body::empty()).unwrap())
            .await
            .unwrap();
        let status = response.status();
        let bytes = to_bytes(response.into_body(), 1 << 20).await.unwrap();
        (status, String::from_utf8_lossy(&bytes).into_owned())
    }

    // "user:pass" in base64.
    const BASIC: &str = "Basic dXNlcjpwYXNz";

    #[tokio::test]
    async fn rejects_a_request_without_credentials() {
        assert_eq!(get("/hello", None).await.0, StatusCode::UNAUTHORIZED);
    }

    #[tokio::test]
    async fn accepts_http_basic() {
        let (status, body) = get("/hello?name=a", Some(BASIC)).await;
        assert_eq!(status, StatusCode::OK, "{body}");
        assert!(body.contains("BasicAuth a"), "{body}");
        assert_eq!(get("/hello", Some("Basic dXNlcjp3cm9uZw==")).await.0, StatusCode::UNAUTHORIZED);
    }

    #[tokio::test]
    async fn accepts_a_percent_encoded_query_api_key() {
        let (status, body) = get("/hello?key=secret%20key&name=a", None).await;
        assert_eq!(status, StatusCode::OK, "{body}");
        assert!(body.contains("ApiKeyAuth a"), "{body}");
        assert_eq!(get("/hello?key=secret", None).await.0, StatusCode::UNAUTHORIZED);
        assert_eq!(get("/hello?key=", None).await.0, StatusCode::UNAUTHORIZED);
    }

    #[tokio::test]
    async fn accepts_either_alternative() {
        // A wrong API key does not hide valid Basic credentials, and the reverse.
        assert_eq!(get("/hello?key=wrong", Some(BASIC)).await.0, StatusCode::OK);
        let (status, body) = get("/hello?key=secret%20key", Some("Basic dXNlcjp3cm9uZw==")).await;
        assert_eq!(status, StatusCode::OK, "{body}");
    }

    #[tokio::test]
    async fn reports_a_forbidden_key() {
        assert_eq!(get("/hello?key=limited", None).await.0, StatusCode::FORBIDDEN);
    }
}
