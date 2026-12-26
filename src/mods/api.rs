use crate::mods::{self, AppError, BoxCache, ContentManager};
use actix_web::{web, HttpRequest, HttpResponse, Result};

pub async fn api_posts(req: HttpRequest) -> Result<HttpResponse, AppError> {
    let host = req.connection_info().host().to_string();
    let site = mods::site::resolve(&host);
    let content_manager = ContentManager::new();
    let context = content_manager.create_page_context(&site.base_url)?;

    Ok(HttpResponse::Ok().json(context.posts))
}

pub async fn api_categories(_req: HttpRequest) -> Result<HttpResponse, AppError> {
    let categories = vec![
        "Kernel".to_string(),
        "Security".to_string(),
        "Networking".to_string(),
        "Systems".to_string(),
        "Research".to_string(),
    ];

    Ok(HttpResponse::Ok().json(categories))
}

pub async fn api_health() -> Result<HttpResponse, AppError> {
    let health = serde_json::json!({
        "status": "healthy",
        "timestamp": chrono::Utc::now().to_rfc3339(),
        "version": env!("CARGO_PKG_VERSION")
    });

    Ok(HttpResponse::Ok().json(health))
}

pub async fn api_cache_stats(cache: web::Data<BoxCache>) -> Result<HttpResponse, AppError> {
    let stats = serde_json::json!({
        "cache_size": cache.size()?,
        "timestamp": chrono::Utc::now().to_rfc3339()
    });

    Ok(HttpResponse::Ok().json(stats))
}

pub async fn api_clear_cache(cache: web::Data<BoxCache>) -> Result<HttpResponse, AppError> {
    cache.clear()?;

    Ok(HttpResponse::Ok().json(serde_json::json!({
        "message": "Cache cleared successfully",
        "timestamp": chrono::Utc::now().to_rfc3339()
    })))
}

#[cfg(test)]
mod tests {
    use super::api_categories;
    use actix_web::body;
    use actix_web::http::StatusCode;
    use actix_web::test::TestRequest;

    #[actix_web::test]
    async fn categories_preserve_the_public_list_and_order() {
        let req = TestRequest::get().uri("/api/categories").to_http_request();
        let response = api_categories(req)
            .await
            .expect("categories request failed");
        assert_eq!(
            response.status(),
            StatusCode::OK,
            "categories should succeed"
        );
        let bytes = body::to_bytes(response.into_body())
            .await
            .expect("reading categories failed");
        assert_eq!(
            bytes.as_ref(),
            br#"["Kernel","Security","Networking","Systems","Research"]"#,
            "category names and order are part of the API"
        );
    }
}
