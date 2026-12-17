use axum::{
	Json, Router,
	extract::{Path, Query},
	http::StatusCode,
	response::{IntoResponse, Response},
	routing::{MethodFilter, get, on},
};
use serde::{Deserialize, Serialize};

#[derive(Default)]
pub struct Routes {
	pub dashboard: Router,
	pub demo: Router,
	pub registry: Vec<&'static str>,
}

macro_rules! register {
    ($($group:ident $method:ident $path:literal => $handler:path;)*) => {
        pub fn routes() -> Routes {
            let mut table = Routes::default();
            $(
                table.registry.push($path);
                table.$group = table.$group.route($path, on(MethodFilter::$method, $handler));
            )*
            table
        }
    };
}

register! {
	dashboard POST "/v1/items/{id}" => create_item;
	demo GET "/v1/demo/ping" => ping;
}

#[derive(Deserialize)]
struct Search {
	verbose: Option<bool>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Input {
	count: u8,
}

#[derive(Serialize)]
struct Item {
	id: u32,
	count: u8,
	verbose: bool,
}

#[derive(Serialize)]
struct Failure {
	message: String,
}

#[derive(Serialize)]
struct Unavailable {
	message: String,
}

enum AppError {
	Empty,
	Busy,
}

impl IntoResponse for AppError {
	fn into_response(self) -> Response {
		match self {
			Self::Empty => (
				StatusCode::BAD_REQUEST,
				Json(Failure {
					message: "empty".into(),
				}),
			)
				.into_response(),
			Self::Busy => (
				StatusCode::SERVICE_UNAVAILABLE,
				Json(Unavailable { message: "busy".into() }),
			)
				.into_response(),
		}
	}
}

/// Create an item.
///
/// Returns the stored count.
async fn create_item(
	Path(id): Path<u32>,
	Query(search): Query<Search>,
	Json(input): Json<Input>,
) -> Result<(StatusCode, Json<Item>), AppError> {
	if input.count == 0 {
		return Err(AppError::Empty);
	}
	if id == 0 {
		return Err(AppError::Busy);
	}
	Ok((
		StatusCode::CREATED,
		Json(Item {
			id,
			count: input.count,
			verbose: search.verbose.unwrap_or(false),
		}),
	))
}

async fn ping() -> impl IntoResponse {
	Wrapped(true)
}

pub fn nested() -> Router {
	Router::new()
		.nest("/v1", Router::new().route("/ping", get(ping)))
		.merge(Router::new().route("/ready", get(ready).post(captions).put(wrapped)))
}

async fn ready() -> StatusCode {
	StatusCode::NO_CONTENT
}

#[derive(Serialize, Deserialize)]
struct Notice {
	count: u8,
}
#[derive(Serialize, Deserialize)]
struct Ack {
	accepted: bool,
}

pub fn deliveries() -> Router {
	Router::new().route("/item.created", axum::routing::post(delivered))
}

async fn delivered(Json(_): Json<Notice>) -> Json<Ack> {
	Json(Ack { accepted: true })
}

// An unrelated private codec must never become an HTTP root.
struct Private;
impl Serialize for Private {
	fn serialize<S: serde::Serializer>(&self, s: S) -> Result<S::Ok, S::Error> {
		s.serialize_unit()
	}
}

struct Wrapped<T>(T);

impl<T: Serialize> IntoResponse for Wrapped<T> {
	fn into_response(self) -> Response {
		axum::Json(self.0).into_response()
	}
}

async fn captions() -> Result<impl IntoResponse, AppError> {
	Ok::<_, AppError>(())?;
	Ok((
		[(axum::http::header::CONTENT_TYPE, "text/vtt; charset=utf-8")],
		String::from("WEBVTT"),
	))
}

impl<T: serde::de::DeserializeOwned> axum::extract::FromRequest<()> for Wrapped<T> {
	type Rejection = axum::extract::rejection::JsonRejection;

	async fn from_request(req: axum::extract::Request, state: &()) -> Result<Self, Self::Rejection> {
		let Json(value) = Json::<T>::from_request(req, state).await?;
		Ok(Self(value))
	}
}

struct Token(String);

impl axum::extract::FromRequestParts<()> for Token {
	type Rejection = StatusCode;

	async fn from_request_parts(parts: &mut axum::http::request::Parts, _: &()) -> Result<Self, Self::Rejection> {
		let value = parts.headers.get("x-token").ok_or(StatusCode::BAD_REQUEST)?;
		Ok(Self(value.to_str().map_err(|_| StatusCode::BAD_REQUEST)?.to_owned()))
	}
}

async fn wrapped(Token(token): Token, Wrapped(input): Wrapped<Input>) -> Wrapped<String> {
	Wrapped(format!("{token}{}", input.count))
}

// A delivery writer does not have to implement Deserialize.
#[derive(Serialize)]
struct Published {
	#[serde(flatten)]
	notice: Notice,
	scope: Scope,
}

#[derive(Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
enum Scope {
	All,
	#[serde(untagged)]
	Selected(Vec<String>),
}

#[derive(Deserialize)]
struct Accepted {
	received: bool,
}

pub fn outgoing() -> impl Sized {
	(("item.published", publish),)
}

fn publish(_: Json<Published>) -> Json<Accepted> {
	Json(Accepted { received: true })
}

struct Identity;

impl axum::extract::OptionalFromRequestParts<()> for Identity {
	type Rejection = std::convert::Infallible;
	async fn from_request_parts(
		parts: &mut axum::http::request::Parts,
		_: &(),
	) -> Result<Option<Self>, Self::Rejection> {
		Ok(parts.extensions.get::<Self>().map(|_| Self))
	}
}

#[derive(Deserialize)]
#[serde(tag = "kind", rename_all = "lowercase", deny_unknown_fields)]
enum Update {
	Notify { scope: Scope },
}

async fn update(_: Option<Identity>, Json(_): Json<Update>) -> Result<StatusCode, AppError> {
	committed().await
}

async fn committed() -> Result<StatusCode, AppError> {
	Ok(StatusCode::ACCEPTED)
}

#[derive(Deserialize)]
struct ItemId {
	id: u32,
}

async fn find(Path(item): Path<ItemId>) -> Json<u32> {
	Json(item.id)
}

pub fn updates() -> Router {
	Router::new().route("/orgs/{org}/items/{id}", get(find).post(update))
}

pub fn sample() -> serde_json::Value {
	serde_json::to_value(Published {
		notice: Notice { count: 4 },
		scope: Scope::Selected(vec!["a".into()]),
	})
	.unwrap()
}

pub fn transport() -> Router {
	Router::new()
		.nest(
			"/api",
			Router::new().nest("/users", Router::new().route("/v{version}/{id}", get(find))),
		)
		.route("/ready/{id}", axum::routing::head(probe))
		.route("/echo", axum::routing::post(echo))
		.route("/page", get(page))
		.route("/strict", get(strict))
}

async fn probe(Path(id): Path<u32>) -> Result<Json<Private>, AppError> {
	if id == 0 {
		return Err(AppError::Busy);
	}
	Ok(Json(Private))
}

async fn echo(Json(value): Json<f32>) -> Json<f64> {
	Json(value.into())
}

#[derive(Deserialize)]
struct Filters {
	#[serde(default)]
	tags: Vec<String>,
}

async fn filter(Query(_): Query<Filters>) -> StatusCode {
	StatusCode::OK
}

pub fn invalid_query() -> Router {
	Router::new().route("/filter", get(filter))
}

#[derive(Deserialize)]
#[serde(from = "Option<u64>")]
struct Limit(Option<u64>);

impl From<Option<u64>> for Limit {
	fn from(value: Option<u64>) -> Self {
		Self(value)
	}
}

#[derive(Deserialize)]
struct PlainLimit(Option<u64>);

#[derive(Deserialize)]
struct Page {
	limit: Limit,
}

#[derive(Deserialize)]
struct StrictPage {
	limit: PlainLimit,
}

async fn page(_: Query<Page>) -> StatusCode {
	StatusCode::OK
}

async fn strict(_: Query<StrictPage>) -> StatusCode {
	StatusCode::OK
}
