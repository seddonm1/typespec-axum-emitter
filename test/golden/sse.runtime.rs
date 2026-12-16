// Runtime checks for sse.tsp. test/compile-openapi.mjs appends this file to the generated
// module, so these tests run against the real router. It is hand-written, not generated.

#[cfg(test)]
mod runtime {
    use super::*;
    use axum::body::{Body, to_bytes};
    use axum::http::{Method, Request, StatusCode, header::CONTENT_TYPE};
    use tower::ServiceExt;
    use types::{ServerSentEvent, ServerSentEvents, TicksResponse};

    struct Service;

    fn tick(sequence: i32) -> types::Tick {
        serde_json::from_value(serde_json::json!({ "sequence": sequence })).unwrap()
    }

    impl SseApi for Service {
        type State = ();

        async fn ticks(_: State<()>) -> TicksResponse {
            TicksResponse::Status200EventStream {
                body: ServerSentEvents::new(futures_util::stream::iter([
                    Ok(ServerSentEvent::Data(tick(1))),
                    Ok(ServerSentEvent::Named {
                        name: "tick".to_owned(),
                        data: tick(2),
                    }),
                    Ok(ServerSentEvent::Done),
                ])),
            }
        }
    }

    struct BadName;

    impl SseApi for BadName {
        type State = ();

        async fn ticks(_: State<()>) -> TicksResponse {
            TicksResponse::Status200EventStream {
                body: ServerSentEvents::new(futures_util::stream::iter([Ok(
                    ServerSentEvent::Named {
                        name: "bad\nname".to_owned(),
                        data: tick(1),
                    },
                )])),
            }
        }
    }

    async fn get<T: SseApi<State = ()> + 'static>() -> axum::response::Response {
        router::<T>()
            .with_state(())
            .oneshot(
                Request::builder()
                    .method(Method::GET)
                    .uri("/ticks")
                    .body(Body::empty())
                    .unwrap(),
            )
            .await
            .unwrap()
    }

    #[tokio::test]
    async fn streams_data_named_and_done_events() {
        let response = get::<Service>().await;
        assert_eq!(response.status(), StatusCode::OK);
        assert_eq!(response.headers()[CONTENT_TYPE], "text/event-stream");
        let body = to_bytes(response.into_body(), 1 << 20).await.unwrap();
        let body = String::from_utf8_lossy(&body);
        assert!(body.contains("data: {\"sequence\":1}\n"), "{body}");
        assert!(body.contains("event: tick\ndata: {\"sequence\":2}\n"), "{body}");
        assert!(body.contains("data: [DONE]\n"), "{body}");
    }

    #[tokio::test]
    async fn refuses_an_event_name_that_would_inject_a_field() {
        let response = get::<BadName>().await;
        let body = to_bytes(response.into_body(), 1 << 20).await;
        assert!(body.is_err(), "the stream should fail instead of emitting the name");
    }
}
