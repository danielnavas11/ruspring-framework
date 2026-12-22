#[cfg(not(rust_analyzer))]
extern crate ruspring;
#[cfg(rust_analyzer)]
extern crate ruspring_dev as ruspring;

use std::sync::Arc;
use std::sync::atomic::{AtomicUsize, Ordering};

use ruspring::logging;
use ruspring::prelude::*;
use ruspring::web::axum;
use ruspring::web::serde::Deserialize;

/// Data source used by [`UserController`].
struct UserRepository;

#[repository]
impl UserRepository {
    fn new() -> Self {
        Self
    }

    fn list_users(&self) -> Vec<String> {
        vec!["Daniel".to_owned(), "Ada".to_owned(), "Grace".to_owned()]
    }
}

/// HTTP controller. Constructor injection receives the repository as `Arc`.
struct UserController {
    repository: Arc<UserRepository>,
}

#[controller(get = "/users")]
impl UserController {
    #[inject]
    fn new(repository: Arc<UserRepository>) -> Self {
        Self { repository }
    }

    /// Handler called for `GET /users`.
    async fn list_users(&self) -> axum::Json<Vec<String>> {
        axum::Json(self.repository.list_users())
    }
}

static NEXT_REQUEST_ID: AtomicUsize = AtomicUsize::new(1);

/// Request-scoped bean rebuilt for every HTTP request.
struct RequestId(usize);

#[component(scope = request)]
impl RequestId {
    fn new() -> Self {
        Self(NEXT_REQUEST_ID.fetch_add(1, Ordering::SeqCst))
    }
}

struct RequestController {
    id: Arc<RequestId>,
}

#[controller(scope = request)]
impl RequestController {
    #[inject]
    fn new(id: Arc<RequestId>) -> Self {
        Self { id }
    }

    #[get("/request-id")]
    fn id(&self) -> String {
        self.id.0.to_string()
    }
}

#[derive(Deserialize)]
#[serde(crate = "ruspring::web::serde")]
struct CreateUser {
    name: String,
}

impl Validate for CreateUser {
    fn validate(&self) -> Result<(), ValidationError> {
        if self.name.trim().is_empty() {
            Err(ValidationError::new().field("name", "must not be empty"))
        } else {
            Ok(())
        }
    }
}

struct MultiRouteController;

#[controller]
impl MultiRouteController {
    fn new() -> Self {
        Self
    }

    #[get("/multi")]
    fn list(&self) -> &'static str {
        "list"
    }

    #[get("/multi/id/{id}")]
    async fn show(&self, axum::extract::Path(id): axum::extract::Path<u32>) -> String {
        format!("id={id}")
    }

    #[get("/multi/search")]
    async fn search(
        &self,
        axum::extract::Query(query): axum::extract::Query<
            std::collections::HashMap<String, String>,
        >,
    ) -> String {
        query.get("q").cloned().unwrap_or_default()
    }

    #[post("/multi/bulk")]
    async fn bulk(&self, axum::extract::Json(users): axum::extract::Json<Vec<String>>) -> String {
        format!("users={}", users.len())
    }

    #[post("/multi/validated")]
    async fn validated(&self, Validated(input): Validated<CreateUser>) -> String {
        input.name
    }

    #[get("/multi/missing")]
    fn missing(&self) -> WebResult<String> {
        Err(WebError::not_found("no user"))
    }
}

#[ruspring::web(port = 3000)]
async fn main() {}

struct AccessLogFilter {
    repository: Arc<UserRepository>,
}

#[filter]
impl AccessLogFilter {
    #[inject]
    fn new(repository: Arc<UserRepository>) -> Self {
        Self { repository }
    }

    async fn handle(
        &self,
        request: axum::extract::Request,
        next: axum::middleware::Next,
    ) -> axum::response::Response {
        let method = request.method().clone();
        let path = request.uri().path().to_owned();
        logging::trace!("{method} {path}: request received");

        let mut response = next.run(request).await;

        // The log level follows the request outcome.
        let status = response.status();
        if status.is_server_error() {
            logging::error!("{method} {path} -> {status}");
        } else if status.is_client_error() {
            logging::warn!("{method} {path} -> {status}");
        } else {
            logging::info!("{method} {path} -> {status}");
        }
        logging::debug!(
            "users in the repository: {}",
            self.repository.list_users().len()
        );

        response
            .headers_mut()
            .insert("x-ruspring", "on".parse().expect("header"));
        response.headers_mut().insert(
            "x-user-count",
            self.repository
                .list_users()
                .len()
                .to_string()
                .parse()
                .expect("header"),
        );
        response
    }
}

#[cfg(test)]
mod tests {
    use ruspring::web::axum::body::{Body, to_bytes};
    use ruspring::web::axum::http::{Request, StatusCode};
    use ruspring::web::tower::ServiceExt;

    use super::*;

    #[ruspring::web::tokio::test(crate = "ruspring::web::tokio")]
    async fn users_route_returns_injected_repository_data() {
        let context = ApplicationContext::builder()
            .scan()
            .build()
            .expect("container");
        let router = ruspring::web::router(&context).expect("router");
        let response = router
            .oneshot(
                Request::builder()
                    .uri("/users")
                    .body(Body::empty())
                    .expect("request"),
            )
            .await
            .expect("response");

        assert_eq!(response.status(), StatusCode::OK);

        let bytes = to_bytes(response.into_body(), usize::MAX)
            .await
            .expect("body");
        let body = String::from_utf8(bytes.to_vec()).expect("utf-8");

        assert_eq!(body, r#"["Daniel","Ada","Grace"]"#);
    }

    #[ruspring::web::tokio::test(crate = "ruspring::web::tokio")]
    async fn multiple_routes_and_handler_extractors() {
        async fn get(uri: &str) -> String {
            let context = ApplicationContext::builder()
                .scan()
                .build()
                .expect("container");
            let router = ruspring::web::router(&context).expect("router");

            let response = router
                .oneshot(
                    Request::builder()
                        .uri(uri)
                        .body(Body::empty())
                        .expect("request"),
                )
                .await
                .expect("response");

            assert_eq!(response.status(), StatusCode::OK);
            let bytes = to_bytes(response.into_body(), usize::MAX)
                .await
                .expect("body");
            String::from_utf8(bytes.to_vec()).expect("utf-8")
        }

        assert_eq!(get("/multi").await, "list");
        assert_eq!(get("/multi/id/42").await, "id=42");
        assert_eq!(get("/multi/search?q=hello").await, "hello");
    }

    #[ruspring::web::tokio::test(crate = "ruspring::web::tokio")]
    async fn request_dtos_are_forwarded() {
        let context = ApplicationContext::builder()
            .scan()
            .build()
            .expect("container");
        let router = ruspring::web::router(&context).expect("router");

        let response = router
            .oneshot(
                Request::builder()
                    .method("POST")
                    .uri("/multi/bulk")
                    .header("content-type", "application/json")
                    .body(Body::from(r#"["Daniel","Ada"]"#))
                    .expect("request"),
            )
            .await
            .expect("response");

        assert_eq!(response.status(), StatusCode::OK);
        let bytes = to_bytes(response.into_body(), usize::MAX)
            .await
            .expect("body");
        let body = String::from_utf8(bytes.to_vec()).expect("utf-8");

        assert_eq!(body, "users=2");
    }

    #[ruspring::web::tokio::test(crate = "ruspring::web::tokio")]
    async fn request_scope_rebuilds_the_controller() {
        let context = ApplicationContext::builder()
            .scan()
            .build()
            .expect("container");
        let router = ruspring::web::router(&context).expect("router");

        async fn request_id(router: ruspring::web::axum::Router) -> String {
            let response = router
                .oneshot(
                    Request::builder()
                        .uri("/request-id")
                        .body(Body::empty())
                        .expect("request"),
                )
                .await
                .expect("response");

            assert_eq!(response.status(), StatusCode::OK);
            let bytes = to_bytes(response.into_body(), usize::MAX)
                .await
                .expect("body");
            String::from_utf8(bytes.to_vec()).expect("utf-8")
        }

        let first = request_id(router.clone()).await;
        let second = request_id(router).await;

        assert_ne!(first, second);
    }

    #[ruspring::web::tokio::test(crate = "ruspring::web::tokio")]
    async fn validation_errors_and_filters_are_mapped() {
        let context = ApplicationContext::builder()
            .scan()
            .build()
            .expect("container");
        let router = WebBuilder::new(&context).expect("builder").router();

        let valid = Request::builder()
            .method("POST")
            .uri("/multi/validated")
            .header("content-type", "application/json")
            .body(Body::from(r#"{"name":"Daniel"}"#))
            .expect("request");
        let response = router.clone().oneshot(valid).await.expect("response");
        assert_eq!(response.status(), StatusCode::OK);
        assert_eq!(response.headers()["x-ruspring"], "on");
        assert_eq!(response.headers()["x-user-count"], "3");

        let invalid = Request::builder()
            .method("POST")
            .uri("/multi/validated")
            .header("content-type", "application/json")
            .body(Body::from(r#"{"name":""}"#))
            .expect("request");
        let response = router.clone().oneshot(invalid).await.expect("response");
        assert_eq!(response.status(), StatusCode::UNPROCESSABLE_ENTITY);

        let missing = Request::builder()
            .uri("/multi/missing")
            .body(Body::empty())
            .expect("request");
        let response = router.oneshot(missing).await.expect("response");
        assert_eq!(response.status(), StatusCode::NOT_FOUND);
    }
}
