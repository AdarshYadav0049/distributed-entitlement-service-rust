use axum::{Json, extract::State, http::StatusCode};
use serde::{Deserialize, Serialize};
use uuid::Uuid;
use crate::adapters::postgres_company_repository::PostgresCompanyRepository;
use crate::adapters::postgres_user_repository::PostgresUserRepository;
use crate::application::create_user::{InvalidUser, create_user};
use crate::application::user_repository::DuplicateEmail;

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct CreateUserRequest {
    name: String,
    email: String,
    manager_email: Option<String>,
    company_name: String
}

#[derive(Serialize)]
pub(crate) struct CreateUserResponse {
    id: Uuid,
}

pub(crate) async fn post_user(
    State((user_repo,comp_repo)): State<(PostgresUserRepository,PostgresCompanyRepository)>,
    Json(request): Json<CreateUserRequest>,
) -> Result<(StatusCode, Json<CreateUserResponse>), (StatusCode, String)> {
    let user = create_user(
        &user_repo,
        &comp_repo,
        &request.company_name,
        &request.name,
        request.email,
        request.manager_email,
    )
    .await
    .map_err(|error| {
        if let Some(duplicate) = error.downcast_ref::<DuplicateEmail>() {
            return (StatusCode::CONFLICT, duplicate.to_string());
        }
        if error.is::<InvalidUser>() {
            return (StatusCode::BAD_REQUEST, error.root_cause().to_string());
        }

        eprintln!("Failed to save user: {error:#}");
        (
            StatusCode::INTERNAL_SERVER_ERROR,
            "Could not save user".to_owned(),
        )
    })?;

    Ok((
        StatusCode::CREATED,
        Json(CreateUserResponse {
            id: user.id().into_uuid(),
        }),
    ))
}
