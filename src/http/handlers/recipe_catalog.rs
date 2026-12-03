use laravel::prelude::*;

use crate::actions::recipe_catalog::{self, CatalogPage, CatalogSort, RecipePreview};

#[laravel::query]
pub struct CatalogQuery {
    pub search: Option<String>,
    pub sort: Option<CatalogSort>,
    pub page: Option<u32>,
}

/// A page of the TRMNL recipe catalog for the import dialog.
pub async fn index(Query(query): Query<CatalogQuery>) -> laravel::Result<Json<CatalogPage>> {
    let page = recipe_catalog::search(
        query.search.as_deref(),
        query.sort.unwrap_or_default(),
        query.page.unwrap_or(1),
    )
    .await?;

    Ok(Json(page))
}

/// A catalog recipe's files and compatibility issues, for reading before installing it.
pub async fn show(Params(id): Params<u64>) -> laravel::Result<Json<RecipePreview>> {
    Ok(Json(recipe_catalog::preview(id).await?))
}
