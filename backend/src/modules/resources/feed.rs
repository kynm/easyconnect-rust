use crate::app::AppState;
use crate::error::{AppError, AppResult};
use crate::integrations::google_drive::objects::StoredBinary;
use crate::modules::auth::AuthContext;
use crate::security::audit::record_audit;
use crate::shared::{ApiResponse, PaginationMeta, is_valid_public_id, new_public_id};
use axum::extract::{DefaultBodyLimit, FromRequest, Multipart, Path, Query, Request, State};
use axum::http::{
    HeaderMap,
    header::{CACHE_CONTROL, CONTENT_TYPE},
};
use axum::response::Response;
use axum::routing::{get, patch};
use axum::{Json, Router};
use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use serde_json::json;
use sqlx::{FromRow, MySql, MySqlConnection, QueryBuilder};
use std::collections::HashMap;

mod media;
pub(super) const UPLOAD_LIMIT: usize = media::REQUEST_MAX;

pub(super) fn router() -> Router<AppState> {
    Router::new()
        .route(
            "/api/v1/classes/{class}/feed",
            get(list)
                .post(create)
                .layer(DefaultBodyLimit::max(media::REQUEST_MAX)),
        )
        .route(
            "/api/v1/classes/{class}/feed/settings",
            patch(update_settings),
        )
        .route(
            "/api/v1/classes/{class}/feed/{post}",
            patch(update).delete(remove),
        )
        .route(
            "/api/v1/classes/{class}/posts/{post}/attachments/{attachment}/{action}",
            get(attachment),
        )
}

#[derive(FromRow)]
struct FeedAccess {
    id: u64,
    allow_student_posts: bool,
    is_staff: bool,
}

async fn access(
    conn: &mut MySqlConnection,
    auth: &AuthContext,
    class: &str,
    lock: bool,
) -> AppResult<FeedAccess> {
    if !is_valid_public_id(class) {
        return Err(AppError::NotFound("Không tìm thấy lớp học.".into()));
    }
    let teacher = auth.require_role("teacher").is_ok();
    if !teacher {
        auth.require_role("student")?;
    }
    let mut query = QueryBuilder::<MySql>::new(
        "SELECT c.id, (c.allow_student_posts <> 0) AS allow_student_posts, ",
    );
    query.push_bind(teacher).push(
        " AS is_staff FROM classes c
         LEFT JOIN class_members cm ON cm.class_id = c.id AND cm.status = 'ACTIVE' AND cm.user_id = ",
    );
    query
        .push_bind(auth.user_id)
        .push(" WHERE c.public_id = ")
        .push_bind(class);
    if teacher {
        query
            .push(" AND (c.workspace_id IS NULL OR c.workspace_id = ")
            .push_bind(auth.active_workspace_id)
            .push(") AND (c.owner_teacher_id = ")
            .push_bind(auth.user_id)
            .push(" OR cm.role IN ('OWNER','TEACHER','ASSISTANT'))");
    } else {
        // Student space may read enrolled classes across workspaces.
        query.push(" AND cm.role = 'STUDENT'");
    }
    if lock {
        query.push(" FOR UPDATE");
    }
    query
        .build_query_as()
        .fetch_optional(conn)
        .await?
        .ok_or_else(|| AppError::Forbidden("Bạn không có quyền truy cập bảng tin lớp này.".into()))
}

#[derive(Debug, Serialize, FromRow)]
struct PostDto {
    public_id: String,
    author_public_id: String,
    author_name: String,
    author_type: String,
    content: String,
    is_pinned: bool,
    is_hidden: bool,
    created_at: Option<DateTime<Utc>>,
    can_edit: bool,
    can_delete: bool,
    can_pin: bool,
    can_hide: bool,
    #[sqlx(skip)]
    attachments: Vec<AttachmentDto>,
}

#[derive(Debug, FromRow, Serialize)]
struct AttachmentDto {
    #[serde(skip)]
    post_public_id: String,
    public_id: String,
    name: String,
    mime: String,
    size: u64,
}

async fn attach_metadata(
    conn: &mut MySqlConnection,
    class_id: u64,
    posts: &mut [PostDto],
) -> AppResult<()> {
    if posts.is_empty() {
        return Ok(());
    }
    let mut sql = QueryBuilder::<MySql>::new(
        "SELECT p.public_id AS post_public_id, a.public_id, a.original_filename AS name,
                a.mime_type AS mime, a.file_size AS size
         FROM class_post_attachments a JOIN class_posts p ON p.id = a.post_id AND p.class_id = a.class_id
         WHERE a.comment_id IS NULL AND a.class_id = ",
    );
    sql.push_bind(class_id).push(" AND p.public_id IN (");
    {
        let mut ids = sql.separated(", ");
        for post in posts.iter() {
            ids.push_bind(&post.public_id);
        }
    }
    sql.push(") ORDER BY a.id");
    let mut by_post = HashMap::<String, Vec<AttachmentDto>>::new();
    for item in sql
        .build_query_as::<AttachmentDto>()
        .fetch_all(conn)
        .await?
    {
        by_post
            .entry(item.post_public_id.clone())
            .or_default()
            .push(item);
    }
    for post in posts {
        post.attachments = by_post.remove(&post.public_id).unwrap_or_default();
    }
    Ok(())
}

async fn attachment(
    State(state): State<AppState>,
    auth: AuthContext,
    Path((class, post, attachment, action)): Path<(String, String, String, String)>,
    headers: HeaderMap,
) -> AppResult<Response> {
    let missing = || AppError::NotFound("Không tìm thấy tệp đính kèm.".into());
    if !is_valid_public_id(&post)
        || !is_valid_public_id(&attachment)
        || !matches!(action.as_str(), "view" | "download")
    {
        return Err(missing());
    }
    let mut conn = state.db.acquire().await?;
    let scope = access(&mut conn, &auth, &class, false).await?;
    let file = sqlx::query_as::<_, StoredBinary>(
        "SELECT a.drive_file_id, COALESCE(a.storage_target, 'system') AS storage_target,
                COALESCE(a.drive_owner_id, c.owner_teacher_id) AS owner_id, a.drive_account_id,
                a.original_filename AS name, a.mime_type AS mime, a.file_size AS size
         FROM class_post_attachments a JOIN class_posts p ON p.id = a.post_id AND p.class_id = a.class_id
         JOIN classes c ON c.id = p.class_id
         WHERE p.class_id = ? AND p.public_id = ? AND a.public_id = ? AND a.comment_id IS NULL
           AND p.deleted_at IS NULL AND (? OR p.is_hidden = 0)",
    ).bind(scope.id).bind(post).bind(attachment).bind(scope.is_staff)
     .fetch_optional(&mut *conn).await?.ok_or_else(missing)?;
    drop(conn);
    file.open(&state, &headers, action == "view").await
}

fn posts<'args>(auth: &AuthContext, access: &FeedAccess) -> QueryBuilder<'args, MySql> {
    let mut query = QueryBuilder::new(
        "SELECT cp.public_id, u.public_id AS author_public_id, u.name AS author_name,
                COALESCE(cp.author_type, 'TEACHER') AS author_type, cp.content,
                (cp.is_pinned <> 0) AS is_pinned, (cp.is_hidden <> 0) AS is_hidden, cp.created_at,
                (cp.user_id = ",
    );
    query
        .push_bind(auth.user_id)
        .push(") AS can_edit, (cp.user_id = ");
    query
        .push_bind(auth.user_id)
        .push(" OR ")
        .push_bind(access.is_staff);
    query
        .push(") AS can_delete, ")
        .push_bind(access.is_staff)
        .push(" AS can_pin, ");
    query.push_bind(access.is_staff).push(
        " AS can_hide FROM class_posts cp JOIN users u ON u.id = cp.user_id
         WHERE cp.deleted_at IS NULL AND cp.class_id = ",
    );
    query.push_bind(access.id);
    if !access.is_staff {
        query.push(" AND cp.is_hidden = 0");
    }
    query
}

#[derive(Deserialize)]
struct FeedQuery {
    page: Option<u64>,
    per_page: Option<u64>,
}

#[derive(Serialize)]
struct FeedResponse {
    #[serde(flatten)]
    posts: ApiResponse<Vec<PostDto>>,
    meta: FeedMeta,
}

#[derive(Serialize)]
struct FeedMeta {
    #[serde(flatten)]
    pagination: PaginationMeta,
    allow_student_posts: bool,
    can_post: bool,
    can_manage_posting: bool,
}

async fn list(
    State(state): State<AppState>,
    auth: AuthContext,
    Path(class): Path<String>,
    Query(query): Query<FeedQuery>,
) -> AppResult<(
    [(axum::http::HeaderName, &'static str); 1],
    Json<FeedResponse>,
)> {
    let mut tx = state.db.begin().await?;
    let access = access(&mut tx, &auth, &class, false).await?;
    let per_page = query.per_page.unwrap_or(50).clamp(1, 50);
    let total: i64 = sqlx::query_scalar(
        "SELECT COUNT(*) FROM class_posts
         WHERE class_id = ? AND deleted_at IS NULL AND (? OR is_hidden = 0)",
    )
    .bind(access.id)
    .bind(access.is_staff)
    .fetch_one(&mut *tx)
    .await?;
    let total = total as u64;
    let last_page = total.div_ceil(per_page).max(1);
    let current_page = query.page.unwrap_or(1).clamp(1, last_page);
    let mut rows = posts(&auth, &access)
        .push(" ORDER BY cp.is_pinned DESC, cp.id DESC LIMIT ")
        .push_bind(per_page)
        .push(" OFFSET ")
        .push_bind((current_page - 1) * per_page)
        .build_query_as()
        .fetch_all(&mut *tx)
        .await?;
    attach_metadata(&mut tx, access.id, &mut rows).await?;
    tx.commit().await?;
    Ok((
        [(CACHE_CONTROL, "private, no-store")],
        Json(FeedResponse {
            posts: ApiResponse::ok(rows),
            meta: FeedMeta {
                pagination: PaginationMeta {
                    current_page,
                    per_page,
                    total,
                    last_page,
                },
                allow_student_posts: access.allow_student_posts,
                can_post: access.is_staff || access.allow_student_posts,
                can_manage_posting: access.is_staff,
            },
        }),
    ))
}

#[derive(Deserialize)]
struct CreatePost {
    content: String,
}

async fn create(
    State(state): State<AppState>,
    auth: AuthContext,
    Path(class): Path<String>,
    request: Request,
) -> AppResult<Json<ApiResponse<PostDto>>> {
    let multipart = request
        .headers()
        .get(CONTENT_TYPE)
        .and_then(|value| value.to_str().ok())
        .is_some_and(|value| value.starts_with("multipart/form-data"));
    if multipart {
        let mut conn = state.db.acquire().await?;
        let scope = access(&mut conn, &auth, &class, false).await?;
        require_posting(&scope)?;
        drop(conn);
        let form = Multipart::from_request(request, &state)
            .await
            .map_err(|_| media::invalid_form())?;
        return media::create_with_files(state, auth, class, form).await;
    }
    let Json(payload) = Json::<CreatePost>::from_request(request, &state)
        .await
        .map_err(|error| AppError::Validation(error.body_text()))?;
    // Preserve the existing JSON client limit. The class composer uses the Laravel UI limits.
    let content = payload.content.trim();
    if !(1..=10_000).contains(&content.chars().count()) {
        return Err(AppError::Validation(
            "Nội dung phải từ 1 đến 10000 ký tự.".into(),
        ));
    }
    let mut tx = state.db.begin().await?;
    let access = access(&mut tx, &auth, &class, true).await?;
    require_posting(&access)?;
    let public_id = new_public_id();
    let author_type = if access.is_staff {
        "TEACHER"
    } else {
        "STUDENT"
    };
    sqlx::query(
        "INSERT INTO class_posts (public_id, class_id, user_id, author_type, author_id, content,
                                   is_pinned, is_hidden, created_at, updated_at)
         VALUES (?, ?, ?, ?, ?, ?, 0, 0, NOW(), NOW())",
    )
    .bind(&public_id)
    .bind(access.id)
    .bind(auth.user_id)
    .bind(author_type)
    .bind(auth.user_id)
    .bind(content)
    .execute(&mut *tx)
    .await?;
    let created = posts(&auth, &access)
        .push(" AND cp.public_id = ")
        .push_bind(public_id)
        .build_query_as()
        .fetch_one(&mut *tx)
        .await?;
    tx.commit().await?;
    Ok(Json(ApiResponse::ok(created)))
}

fn require_posting(access: &FeedAccess) -> AppResult<()> {
    if access.is_staff || access.allow_student_posts {
        Ok(())
    } else {
        Err(AppError::Forbidden(
            "Giáo viên đã tắt quyền đăng bài của học sinh trong lớp này.".into(),
        ))
    }
}

#[derive(Deserialize)]
struct UpdatePost {
    content: Option<String>,
    is_pinned: Option<bool>,
    is_hidden: Option<bool>,
}

async fn update(
    State(state): State<AppState>,
    auth: AuthContext,
    Path((class, post)): Path<(String, String)>,
    Json(payload): Json<UpdatePost>,
) -> AppResult<Json<ApiResponse<PostDto>>> {
    let content = payload.content.as_deref().map(str::trim);
    if content.is_none() && payload.is_pinned.is_none() && payload.is_hidden.is_none() {
        return Err(AppError::Validation("Không có dữ liệu cập nhật.".into()));
    }
    if content.is_some_and(|value| !(2..=3000).contains(&value.chars().count())) {
        return Err(AppError::Validation(
            "Nội dung phải từ 2 đến 3000 ký tự.".into(),
        ));
    }
    let mut tx = state.db.begin().await?;
    let access = access(&mut tx, &auth, &class, true).await?;
    let existing = find_post(&mut tx, &auth, &access, &post).await?;
    if (content.is_some() && !existing.can_edit)
        || ((payload.is_pinned.is_some() || payload.is_hidden.is_some()) && !access.is_staff)
    {
        return Err(AppError::Forbidden(
            "Bạn không có quyền cập nhật bài viết này.".into(),
        ));
    }
    sqlx::query(
        "UPDATE class_posts SET content = COALESCE(?, content), is_pinned = COALESCE(?, is_pinned),
         is_hidden = COALESCE(?, is_hidden), updated_at = NOW()
         WHERE class_id = ? AND public_id = ? AND deleted_at IS NULL",
    )
    .bind(content)
    .bind(payload.is_pinned)
    .bind(payload.is_hidden)
    .bind(access.id)
    .bind(&post)
    .execute(&mut *tx)
    .await?;
    let mut updated = find_post(&mut tx, &auth, &access, &post).await?;
    attach_metadata(&mut tx, access.id, std::slice::from_mut(&mut updated)).await?;
    tx.commit().await?;
    record_audit(&state.db, Some(auth.user_id), "CLASS_FEED_POST_UPDATE", Some("class"), Some(access.id),
        json!({"post_public_id": post, "is_pinned": updated.is_pinned, "is_hidden": updated.is_hidden}), None, None).await;
    Ok(Json(ApiResponse::ok(updated)))
}

async fn find_post(
    conn: &mut MySqlConnection,
    auth: &AuthContext,
    access: &FeedAccess,
    post: &str,
) -> AppResult<PostDto> {
    let not_found = || AppError::NotFound("Không tìm thấy bài viết.".into());
    if !is_valid_public_id(post) {
        return Err(not_found());
    }
    posts(auth, access)
        .push(" AND cp.public_id = ")
        .push_bind(post)
        .build_query_as()
        .fetch_optional(conn)
        .await?
        .ok_or_else(not_found)
}

async fn remove(
    State(state): State<AppState>,
    auth: AuthContext,
    Path((class, post)): Path<(String, String)>,
) -> AppResult<Json<ApiResponse<()>>> {
    let mut tx = state.db.begin().await?;
    let access = access(&mut tx, &auth, &class, true).await?;
    let existing = find_post(&mut tx, &auth, &access, &post).await?;
    if !existing.can_delete {
        return Err(AppError::Forbidden(
            "Bạn không có quyền xóa bài viết này.".into(),
        ));
    }
    sqlx::query(
        "UPDATE class_posts SET deleted_at = NOW(), updated_at = NOW()
                 WHERE class_id = ? AND public_id = ? AND deleted_at IS NULL",
    )
    .bind(access.id)
    .bind(&post)
    .execute(&mut *tx)
    .await?;
    tx.commit().await?;
    let cleanup_state = state.clone();
    let cleanup_post = post.clone();
    tokio::spawn(async move {
        if media::cleanup_deleted_post(&cleanup_state, access.id, &cleanup_post)
            .await
            .is_err()
        {
            tracing::warn!("Chưa dọn được toàn bộ tệp Drive của bài đã xóa");
        }
    });
    record_audit(
        &state.db,
        Some(auth.user_id),
        "CLASS_FEED_POST_DELETE",
        Some("class"),
        Some(access.id),
        json!({"post_public_id": post}),
        None,
        None,
    )
    .await;
    Ok(Json(ApiResponse::ok(())))
}

#[derive(Deserialize, Serialize)]
struct FeedSettings {
    allow_student_posts: bool,
}

async fn update_settings(
    State(state): State<AppState>,
    auth: AuthContext,
    Path(class): Path<String>,
    Json(payload): Json<FeedSettings>,
) -> AppResult<Json<ApiResponse<FeedSettings>>> {
    auth.require_role("teacher")?;
    let mut tx = state.db.begin().await?;
    let access = access(&mut tx, &auth, &class, true).await?;
    sqlx::query("UPDATE classes SET allow_student_posts = ?, updated_at = NOW() WHERE id = ?")
        .bind(payload.allow_student_posts)
        .bind(access.id)
        .execute(&mut *tx)
        .await?;
    tx.commit().await?;
    Ok(Json(ApiResponse::ok(payload)))
}
