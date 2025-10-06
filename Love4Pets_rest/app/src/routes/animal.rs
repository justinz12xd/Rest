use crate::models::animal::Animal;

/// Get all animals
#[utoipa::path(
    get,
    path = "/animals",
    responses(
        (status = 200, description = "List of animals", body = Vec<Animal>)
    )
)]
pub async fn get_animals() {}
