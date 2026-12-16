//! Local, in-memory implementation of the generated Petstore API.
use std::{
    collections::HashMap,
    sync::{Arc, Mutex},
};

use axum::{
    Extension, Router,
    extract::{Path, State},
    http::StatusCode,
};
use tokio::net::TcpListener;

pub mod petstore_api;

use petstore_api::{PetstoreApi, types::*};

const DEMO_KEY: &str = "demo-key";
const DEMO_TOKEN: &str = "demo-token";

#[derive(Default)]
struct Store {
    pets: HashMap<i64, Pet>,
    pet_images: HashMap<i64, axum::body::Bytes>,
    orders: HashMap<i64, Order>,
    users: HashMap<String, User>,
}

struct Principal {
    name: &'static str,
}

type AppState = Arc<Mutex<Store>>;

struct Petstore;

impl Petstore {
    /// Check the local demo credentials and return the identity handlers can use.
    async fn authorize(
        _: AppState,
        required: Vec<CredentialRequirement>,
    ) -> Result<Principal, AuthorizationError> {
        let [requirement] = required.as_slice() else {
            return Err(AuthorizationError::Unauthorized);
        };
        match (requirement.scheme, &requirement.credential) {
            ("api_key", Credential::ApiKey(key))
                if key == DEMO_KEY && requirement.scopes.is_empty() =>
            {
                Ok(Principal {
                    name: "api-key client",
                })
            }
            ("petstore_auth", Credential::Bearer(token)) if token == DEMO_TOKEN => {
                let allowed = requirement
                    .scopes
                    .iter()
                    .all(|scope| matches!(*scope, "read:pets" | "write:pets"));
                if allowed {
                    Ok(Principal { name: "demo user" })
                } else {
                    Err(AuthorizationError::Forbidden)
                }
            }
            _ => Err(AuthorizationError::Unauthorized),
        }
    }
}

impl PetstoreApi for Petstore {
    type State = AppState;
    type AuthContext = Principal;
    type Inventory = HashMap<String, i32>;

    /// Add a new pet to the store.
    async fn add_pet(
        State(store): State<Self::State>,
        Extension(principal): Extension<Arc<Principal>>,
        body: AddPet,
    ) -> Result<Pet, StatusCode> {
        let mut pet = match body {
            AddPet::Json(pet) | AddPet::Form(pet) => pet,
        };
        let mut store = store.lock().unwrap();
        let Some(id) = pet.id.or_else(|| next_id(&store.pets)) else {
            return Err(StatusCode::UNPROCESSABLE_ENTITY);
        };
        if store.pets.contains_key(&id) {
            return Err(StatusCode::UNPROCESSABLE_ENTITY);
        }
        pet.id = Some(id);
        store.pets.insert(id, pet.clone());

        println!("{} added pet {id}", principal.name);
        Ok(pet)
    }

    /// Update an existing pet.
    ///
    /// Update an existing pet by Id.
    async fn update_pet(
        State(store): State<Self::State>,
        _: Extension<Arc<Principal>>,
        body: UpdatePet,
    ) -> Result<Pet, StatusCode> {
        let pet = match body {
            UpdatePet::Json(pet) | UpdatePet::Form(pet) => pet,
        };
        let Some(id) = pet.id else {
            return Err(StatusCode::BAD_REQUEST);
        };
        let mut store = store.lock().unwrap();
        let Some(stored) = store.pets.get_mut(&id) else {
            return Err(StatusCode::NOT_FOUND);
        };
        *stored = pet.clone();
        Ok(pet)
    }

    /// Finds Pets by status.
    ///
    /// Defaults to available when status is omitted.
    async fn find_pets_by_status(
        State(store): State<Self::State>,
        _: Extension<Arc<Principal>>,
        query: FindPetsByStatusQuery,
    ) -> Result<FindPetsByStatusBody, StatusCode> {
        let status = match query.status {
            FindPetsByStatusStatus::Available => PetStatus::Available,
            FindPetsByStatusStatus::Pending => PetStatus::Pending,
            FindPetsByStatusStatus::Sold => PetStatus::Sold,
        };
        let pets = store
            .lock()
            .unwrap()
            .pets
            .values()
            .filter(|pet| pet.status == Some(status))
            .cloned()
            .collect();
        Ok(pets)
    }

    /// Finds Pets by tags.
    ///
    /// Repeat the tags query parameter to search for several tags.
    async fn find_pets_by_tags(
        State(store): State<Self::State>,
        _: Extension<Arc<Principal>>,
        query: FindPetsByTagsQuery,
    ) -> Result<FindPetsByTagsBody, StatusCode> {
        let pets = store
            .lock()
            .unwrap()
            .pets
            .values()
            .filter(|pet| {
                pet.tags
                    .iter()
                    .flatten()
                    .filter_map(|tag| tag.name.as_ref())
                    .any(|name| query.tags.contains(name))
            })
            .cloned()
            .collect();
        Ok(pets)
    }

    /// Deletes a pet.
    ///
    /// Delete a pet.
    /// Request header: `api_key` (optional).
    async fn delete_pet(
        State(store): State<Self::State>,
        _: Extension<Arc<Principal>>,
        Path(pet_id): Path<i64>,
        _headers: DeletePetHeaders,
    ) -> Result<(), StatusCode> {
        let mut store = store.lock().unwrap();
        store.pets.remove(&pet_id).ok_or(StatusCode::NOT_FOUND)?;
        store.pet_images.remove(&pet_id);
        Ok(())
    }

    /// Find pet by ID.
    ///
    /// Returns a single pet.
    async fn get_pet_by_id(
        State(store): State<Self::State>,
        _: Extension<Arc<Principal>>,
        Path(pet_id): Path<i64>,
    ) -> Result<Pet, StatusCode> {
        store
            .lock()
            .unwrap()
            .pets
            .get(&pet_id)
            .cloned()
            .ok_or(StatusCode::NOT_FOUND)
    }

    /// Updates a pet using query parameters.
    async fn update_pet_with_form(
        State(store): State<Self::State>,
        _: Extension<Arc<Principal>>,
        Path(pet_id): Path<i64>,
        query: UpdatePetWithFormQuery,
    ) -> Result<Pet, StatusCode> {
        let status = match query.status.as_deref() {
            Some("available") => Some(PetStatus::Available),
            Some("pending") => Some(PetStatus::Pending),
            Some("sold") => Some(PetStatus::Sold),
            None => None,
            Some(_) => return Err(StatusCode::BAD_REQUEST),
        };
        let mut store = store.lock().unwrap();
        let Some(pet) = store.pets.get_mut(&pet_id) else {
            return Err(StatusCode::NOT_FOUND);
        };
        if let Some(name) = query.name {
            pet.name = name;
        }
        if status.is_some() {
            pet.status = status;
        }
        Ok(pet.clone())
    }

    /// Uploads an image.
    ///
    /// Upload image of the pet.
    async fn upload_file(
        State(store): State<Self::State>,
        Extension(principal): Extension<Arc<Principal>>,
        Path(pet_id): Path<i64>,
        _query: UploadFileQuery,
        body: Option<UploadFile>,
    ) -> Result<ApiResponse, StatusCode> {
        let mut store = store.lock().unwrap();
        if !store.pets.contains_key(&pet_id) {
            return Err(StatusCode::NOT_FOUND);
        }
        let size = body.as_ref().map_or(0, |UploadFile(bytes)| bytes.len());
        if let Some(UploadFile(body)) = body {
            store.pet_images.insert(pet_id, body);
        }
        Ok(ApiResponse {
            code: Some(200),
            type_: Some("demo".into()),
            message: Some(format!("{} sent {size} bytes", principal.name)),
        })
    }

    /// Returns pet inventories by status.
    ///
    /// Returns a map of status codes to quantities.
    async fn get_inventory(
        State(store): State<Self::State>,
        _: Extension<Arc<Principal>>,
    ) -> Result<Self::Inventory, StatusCode> {
        let mut inventory = HashMap::new();
        for status in store
            .lock()
            .unwrap()
            .pets
            .values()
            .filter_map(|pet| pet.status)
        {
            let name = match status {
                PetStatus::Available => "available",
                PetStatus::Pending => "pending",
                PetStatus::Sold => "sold",
            };
            *inventory.entry(name.into()).or_insert(0) += 1;
        }
        Ok(inventory)
    }

    /// Place an order for a pet.
    ///
    /// Place a new order in the store.
    async fn place_order(
        State(store): State<Self::State>,
        body: Option<PlaceOrder>,
    ) -> Result<Order, StatusCode> {
        let Some(body) = body else {
            return Err(StatusCode::BAD_REQUEST);
        };
        let mut order = match body {
            PlaceOrder::Json(order) | PlaceOrder::Form(order) => order,
        };
        let mut store = store.lock().unwrap();
        let Some(id) = order.id.or_else(|| next_id(&store.orders)) else {
            return Err(StatusCode::UNPROCESSABLE_ENTITY);
        };
        if store.orders.contains_key(&id) {
            return Err(StatusCode::UNPROCESSABLE_ENTITY);
        }
        order.id = Some(id);
        store.orders.insert(id, order.clone());
        Ok(order)
    }

    /// Delete purchase order by identifier.
    async fn delete_order(
        State(store): State<Self::State>,
        Path(order_id): Path<i64>,
    ) -> Result<(), StatusCode> {
        if store.lock().unwrap().orders.remove(&order_id).is_some() {
            Ok(())
        } else {
            Err(StatusCode::NOT_FOUND)
        }
    }

    /// Find purchase order by ID.
    async fn get_order_by_id(
        State(store): State<Self::State>,
        Path(order_id): Path<i64>,
    ) -> Result<Order, StatusCode> {
        let Some(order) = store.lock().unwrap().orders.get(&order_id).cloned() else {
            return Err(StatusCode::NOT_FOUND);
        };
        Ok(order)
    }

    /// Create user.
    async fn create_user(
        State(store): State<Self::State>,
        body: Option<CreateUser>,
    ) -> Result<User, StatusCode> {
        let Some(body) = body else {
            return Err(StatusCode::BAD_REQUEST);
        };
        let user = match body {
            CreateUser::Json(user) | CreateUser::Form(user) => user,
        };
        let Some(username) = user.username.clone() else {
            return Err(StatusCode::BAD_REQUEST);
        };
        let user = public_user(user);
        store.lock().unwrap().users.insert(username, user.clone());
        Ok(user)
    }

    /// Creates list of users with given input array.
    async fn create_users_with_list_input(
        State(store): State<Self::State>,
        body: Option<CreateUsersWithListInput>,
    ) -> Result<User, StatusCode> {
        let users = body
            .map(|CreateUsersWithListInput(users)| users)
            .unwrap_or_default();
        if users.is_empty() || users.iter().any(|user| user.username.is_none()) {
            return Err(StatusCode::BAD_REQUEST);
        }
        let mut store = store.lock().unwrap();
        let first = public_user(users[0].clone());
        for user in users {
            let username = user.username.clone().unwrap();
            store.users.insert(username, public_user(user));
        }
        Ok(first)
    }

    /// Logs user into the system.
    ///
    /// Log into the system.
    async fn login_user(_: State<Self::State>, query: LoginUserQuery) -> LoginUserResponse {
        if query.username.as_deref() != Some("demo") || query.password.as_deref() != Some("demo") {
            return LoginUserResponse::Status400;
        }
        let body = DEMO_TOKEN.into();
        let x_rate_limit = None;
        let x_expires_after = None;
        LoginUserResponse::Status200Json {
            body,
            x_rate_limit,
            x_expires_after,
        }
    }

    /// Logs out current logged in user session.
    ///
    /// Log user out of the system.
    async fn logout_user(_: State<Self::State>) -> Result<(), StatusCode> {
        Ok(())
    }

    /// Delete user resource.
    async fn delete_user(
        State(store): State<Self::State>,
        Path(username): Path<String>,
    ) -> Result<(), StatusCode> {
        if store.lock().unwrap().users.remove(&username).is_some() {
            Ok(())
        } else {
            Err(StatusCode::NOT_FOUND)
        }
    }

    /// Get user by user name.
    ///
    /// Get user detail based on username.
    async fn get_user_by_name(
        State(store): State<Self::State>,
        Path(username): Path<String>,
    ) -> Result<User, StatusCode> {
        let Some(user) = store.lock().unwrap().users.get(&username).cloned() else {
            return Err(StatusCode::NOT_FOUND);
        };
        Ok(user)
    }

    /// Update user resource.
    async fn update_user(
        State(store): State<Self::State>,
        Path(username): Path<String>,
        body: Option<UpdateUser>,
    ) -> Result<(), StatusCode> {
        let Some(body) = body else {
            return Err(StatusCode::BAD_REQUEST);
        };
        let mut user = match body {
            UpdateUser::Json(user) | UpdateUser::Form(user) => user,
        };
        let mut store = store.lock().unwrap();
        let Some(stored) = store.users.get_mut(&username) else {
            return Err(StatusCode::NOT_FOUND);
        };
        user.username = Some(username);
        *stored = public_user(user);
        Ok(())
    }
}

/// Use the next ID above the largest existing key, starting at one for an empty collection.
fn next_id<T>(items: &HashMap<i64, T>) -> Option<i64> {
    items.keys().copied().max().unwrap_or(0).checked_add(1)
}

/// Remove the password before persisting or returning a public profile.
fn public_user(mut user: User) -> User {
    user.password = None;
    user
}

fn app(store: AppState) -> Router {
    Router::new().nest(
        "/api/v3",
        petstore_api::router::<Petstore>(store, Petstore::authorize),
    )
}

#[tokio::main]
async fn main() -> std::io::Result<()> {
    let address = std::env::var("PETSTORE_ADDR").unwrap_or_else(|_| "127.0.0.1:3002".into());
    let listener = TcpListener::bind(address).await?;
    println!(
        "Petstore listening on http://{}/api/v3",
        listener.local_addr()?
    );
    axum::serve(listener, app(AppState::default())).await
}

#[cfg(test)]
mod tests {
    use super::{AppState, DEMO_KEY, DEMO_TOKEN, PetStatus, app};
    use axum::{
        Router,
        body::{Body, to_bytes},
        http::{Request, StatusCode, header},
        response::Response,
    };
    use serde_json::{Value, json};
    use tower::ServiceExt;

    async fn send(
        app: &Router,
        method: &str,
        path: &str,
        headers: &[(&str, &str)],
        body: &str,
    ) -> Response {
        let mut request = Request::builder()
            .method(method)
            .uri(format!("/api/v3{path}"));
        for &(name, value) in headers {
            request = request.header(name, value);
        }
        app.clone()
            .oneshot(request.body(Body::from(body.to_owned())).unwrap())
            .await
            .unwrap()
    }

    // Scenario: Create a pet, fetch it with an API key, upload an image, and delete the pet.
    // Guarantees: The read matches the create response, the image bytes are stored, and deletion clears both records.
    // A subsequent read returns 404.
    #[tokio::test]
    async fn creates_a_pet_and_deletes_it_with_its_image() {
        let store = AppState::default();
        let app = app(store.clone());
        let bearer = format!("Bearer {DEMO_TOKEN}");
        let auth = (header::AUTHORIZATION.as_str(), bearer.as_str());
        let json_header = (
            header::CONTENT_TYPE.as_str(),
            mime::APPLICATION_JSON.as_ref(),
        );
        let response = send(
            &app,
            "POST",
            "/pet",
            &[auth, json_header],
            r#"{"name":"Mochi","photoUrls":[],"status":"available"}"#,
        )
        .await;
        assert_eq!(response.status(), StatusCode::OK);
        let body = to_bytes(response.into_body(), 1024).await.unwrap();
        let pet: Value = serde_json::from_slice(&body).unwrap();
        assert_eq!(
            pet,
            json!({"id":1,"name":"Mochi","photoUrls":[],"status":"available"})
        );
        {
            let store = store.lock().unwrap();
            assert_eq!(store.pets.len(), 1);
            let pet = &store.pets[&1];
            assert_eq!(pet.id, Some(1));
            assert_eq!(pet.name, "Mochi");
            assert_eq!(pet.status, Some(PetStatus::Available));
        }

        let response = send(&app, "GET", "/pet/1", &[("api_key", DEMO_KEY)], "").await;
        assert_eq!(response.status(), StatusCode::OK);
        assert_eq!(to_bytes(response.into_body(), 1024).await.unwrap(), body);

        let image_header = (
            header::CONTENT_TYPE.as_str(),
            mime::APPLICATION_OCTET_STREAM.as_ref(),
        );
        let response = send(
            &app,
            "POST",
            "/pet/1/uploadImage",
            &[auth, image_header],
            "demo image",
        )
        .await;
        assert_eq!(response.status(), StatusCode::OK);
        assert_eq!(store.lock().unwrap().pet_images[&1].as_ref(), b"demo image");

        let response = send(&app, "DELETE", "/pet/1", &[auth], "").await;
        assert_eq!(response.status(), StatusCode::OK);
        assert!(
            to_bytes(response.into_body(), 1024)
                .await
                .unwrap()
                .is_empty()
        );
        {
            let store = store.lock().unwrap();
            assert!(store.pets.is_empty());
            assert!(store.pet_images.is_empty());
        }
        let response = send(&app, "GET", "/pet/1", &[auth], "").await;
        assert_eq!(response.status(), StatusCode::NOT_FOUND);
    }

    // Scenario: Send malformed JSON to the pet creation route with and without a bearer token.
    // Guarantees: Missing auth returns 401 with a Bearer challenge. Authorized malformed JSON returns 400. Neither creates a pet.
    #[tokio::test]
    async fn authorizes_before_parsing_the_body() {
        let store = AppState::default();
        let app = app(store.clone());
        let json_header = (
            header::CONTENT_TYPE.as_str(),
            mime::APPLICATION_JSON.as_ref(),
        );
        let response = send(&app, "POST", "/pet", &[json_header], "{").await;
        assert_eq!(response.status(), StatusCode::UNAUTHORIZED);
        assert_eq!(response.headers()[header::WWW_AUTHENTICATE], "Bearer");
        assert!(store.lock().unwrap().pets.is_empty());

        let bearer = format!("Bearer {DEMO_TOKEN}");
        let auth = (header::AUTHORIZATION.as_str(), bearer.as_str());
        let response = send(&app, "POST", "/pet", &[auth, json_header], "{").await;
        assert_eq!(response.status(), StatusCode::BAD_REQUEST);
        assert!(store.lock().unwrap().pets.is_empty());
    }

    // Scenario: Submit a URL-encoded order with a quantity and a shipping date that includes a UTC offset.
    // Guarantees: The order is stored and returned with the expected quantity and shipping instant in UTC.
    #[tokio::test]
    async fn accepts_a_form_order() {
        let store = AppState::default();
        let app = app(store.clone());
        let form = (
            header::CONTENT_TYPE.as_str(),
            mime::APPLICATION_WWW_FORM_URLENCODED.as_ref(),
        );
        let response = send(
            &app,
            "POST",
            "/store/order",
            &[form],
            "quantity=2&shipDate=2024-02-29T12%3A34%3A56%2B01%3A00",
        )
        .await;
        assert_eq!(response.status(), StatusCode::OK);
        let body = to_bytes(response.into_body(), 1024).await.unwrap();
        assert_eq!(
            serde_json::from_slice::<Value>(&body).unwrap(),
            json!({"id":1,"quantity":2,"shipDate":"2024-02-29T11:34:56Z"})
        );
        let store = store.lock().unwrap();
        assert_eq!(store.orders.len(), 1);
        let order = &store.orders[&1];
        assert_eq!(order.id, Some(1));
        assert_eq!(order.quantity, Some(2));
        assert_eq!(
            order.ship_date,
            Some("2024-02-29T11:34:56Z".parse::<jiff::Timestamp>().unwrap())
        );
    }
}
