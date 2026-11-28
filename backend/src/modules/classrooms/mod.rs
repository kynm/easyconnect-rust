use crate::app::AppState;
use crate::error::{AppError, AppResult};
use crate::modules::auth::AuthContext;
use crate::security::audit::record_audit;
use crate::shared::{ApiResponse, is_valid_public_id, new_public_id};
use axum::extract::{Path, State};
use axum::routing::{get, post};
use axum::{Json, Router};
use rand::Rng;
use serde::{Deserialize, Serialize};
use serde_json::json;
use sqlx::{FromRow, MySqlConnection};
use utoipa::ToSchema;
use validator::Validate;

mod cover;
mod dashboard;
pub mod extra;
mod schedules;
mod staff;

async fn active_class_limit(db: &mut MySqlConnection, teacher_id: u64) -> AppResult<Option<i64>> {
    let limit: Option<Option<u32>> = sqlx::query_scalar(
        "SELECT p.max_active_classes
         FROM easyconnect_subscriptions s
         JOIN easyconnect_packages p ON p.id = s.package_id
         WHERE s.user_id = ? AND s.status = 'ACTIVE' AND (s.expires_at IS NULL OR s.expires_at > NOW())
         ORDER BY s.id DESC LIMIT 1",
    )
    .bind(teacher_id)
    .fetch_optional(db)
    .await?;
    Ok(limit.unwrap_or(Some(2)).map(i64::from))
}

async fn active_class_count(db: &mut MySqlConnection, teacher_id: u64) -> AppResult<i64> {
    Ok(sqlx::query_scalar(
        "SELECT COUNT(*) FROM classes WHERE owner_teacher_id = ? AND status = 'ACTIVE'",
    )
    .bind(teacher_id)
    .fetch_one(db)
    .await?)
}

pub fn router() -> Router<AppState> {
    Router::new()
        .route("/api/v1/classes", get(list_classes).post(create_class))
        .route("/api/v1/classes/join", post(join_class))
        .route("/api/v1/classes/{public_id}", get(show_class))
        .route("/api/v1/classes/{public_id}/members", get(list_members))
        .merge(extra::extra_router())
        .merge(schedules::router())
        .merge(staff::router())
        .merge(cover::router())
}

#[derive(Debug, Serialize, FromRow, ToSchema)]
pub struct ClassDto {
    pub public_id: String,
    pub name: String,
    pub subject: Option<String>,
    pub grade: Option<String>,
    pub school_year: Option<String>,
    pub description: Option<String>,
    pub class_code: String,
    pub join_policy: String,
    pub status: String,
    pub member_role: String,
    pub has_cover: bool,
    pub public_roadmap: bool,
    pub allow_student_posts: bool,
    pub owner_teacher_name: Option<String>,
}

#[utoipa::path(get, path = "/api/v1/classes", responses((status = 200, body = ApiResponse<Vec<ClassDto>>)))]
pub async fn list_classes(
    State(state): State<AppState>,
    auth: AuthContext,
) -> AppResult<Json<ApiResponse<Vec<ClassDto>>>> {
    let is_teacher = auth
        .active_workspace_role
        .as_deref()
        .unwrap_or("")
        .eq_ignore_ascii_case("teacher");

    let classes = if is_teacher {
        // Teacher space: strictly scoped to active teaching workspace
        sqlx::query_as::<_, ClassDto>(
            "SELECT c.public_id, c.name, c.subject, c.grade, c.school_year, c.description,
                    c.class_code, c.join_policy, c.status, (c.cover_image IS NOT NULL AND c.cover_image <> '') AS has_cover,
                    (c.public_roadmap <> 0) AS public_roadmap,
                    (c.allow_student_posts <> 0) AS allow_student_posts,
                    owner.name AS owner_teacher_name,
                    COALESCE(cm.role, IF(c.owner_teacher_id = ?, 'OWNER', 'TEACHER')) AS member_role
             FROM classes c
             LEFT JOIN users owner ON owner.id = c.owner_teacher_id
             LEFT JOIN class_members cm ON cm.class_id = c.id AND cm.user_id = ? AND cm.status = 'ACTIVE'
             WHERE (c.owner_teacher_id = ? OR (cm.id IS NOT NULL AND cm.role IN ('OWNER','TEACHER','ASSISTANT')))
               AND (? IS NULL OR c.workspace_id = ? OR c.workspace_id IS NULL)
             ORDER BY c.created_at DESC",
        )
        .bind(auth.user_id)
        .bind(auth.user_id)
        .bind(auth.user_id)
        .bind(auth.active_workspace_id)
        .bind(auth.active_workspace_id)
        .fetch_all(&state.db)
        .await?
    } else {
        // Student space (EC-WORKSPACE-002): aggregates all ACTIVE enrolled classes across workspaces
        sqlx::query_as::<_, ClassDto>(
            "SELECT c.public_id, c.name, c.subject, c.grade, c.school_year, c.description,
                    c.class_code, c.join_policy, c.status, cm.role AS member_role,
                    (c.cover_image IS NOT NULL AND c.cover_image <> '') AS has_cover,
                    (c.public_roadmap <> 0) AS public_roadmap,
                    (c.allow_student_posts <> 0) AS allow_student_posts,
                    owner.name AS owner_teacher_name
             FROM classes c
             LEFT JOIN users owner ON owner.id = c.owner_teacher_id
             JOIN class_members cm ON cm.class_id = c.id AND cm.user_id = ? AND cm.status = 'ACTIVE'
             WHERE cm.role = 'STUDENT' AND c.status = 'ACTIVE'
             ORDER BY cm.joined_at DESC, c.created_at DESC",
        )
        .bind(auth.user_id)
        .fetch_all(&state.db)
        .await?
    };

    Ok(Json(ApiResponse::ok(classes)))
}

#[derive(Debug, Deserialize, Validate, ToSchema)]
pub struct CreateClassRequest {
    #[validate(length(min = 2, max = 150))]
    pub name: String,
    pub subject: Option<String>,
    pub grade: Option<String>,
    pub school_year: Option<String>,
    pub description: Option<String>,
    pub join_policy: Option<String>,
}

fn generate_class_code() -> String {
    const CHARSET: &[u8] = b"ABCDEFGHJKLMNPQRSTUVWXYZ23456789";
    let mut rng = rand::thread_rng();
    (0..6)
        .map(|_| CHARSET[rng.gen_range(0..CHARSET.len())] as char)
        .collect()
}

#[utoipa::path(
    post,
    path = "/api/v1/classes",
    request_body = CreateClassRequest,
    responses((status = 200, body = ApiResponse<ClassDto>))
)]
pub async fn create_class(
    State(state): State<AppState>,
    auth: AuthContext,
    Json(payload): Json<CreateClassRequest>,
) -> AppResult<Json<ApiResponse<ClassDto>>> {
    auth.require_role("teacher")?;
    payload
        .validate()
        .map_err(|e| AppError::Validation(e.to_string()))?;

    let join_policy = payload
        .join_policy
        .as_deref()
        .unwrap_or("REQUIRE_APPROVAL")
        .to_ascii_uppercase();
    if !matches!(
        join_policy.as_str(),
        "REQUIRE_APPROVAL" | "AUTO_APPROVE" | "OPEN" | "CLOSED"
    ) {
        return Err(AppError::Validation(
            "Chính sách tham gia lớp không hợp lệ.".to_string(),
        ));
    }

    let mut tx = state.db.begin().await?;

    // EC-CLASS-002 & EC-CLASS-003: Lock owner user row (avoids InnoDB gap-lock deadlocks between different teachers)
    let _: u64 = sqlx::query_scalar("SELECT id FROM users WHERE id = ? FOR UPDATE")
        .bind(auth.user_id)
        .fetch_one(&mut *tx)
        .await?;

    if let Some(max_n) = active_class_limit(&mut tx, auth.user_id).await?
        && active_class_count(&mut tx, auth.user_id).await? >= max_n
    {
        return Err(AppError::Forbidden(format!(
            "Bạn đã đạt giới hạn {max_n} lớp học đang hoạt động của gói dịch vụ hiện tại."
        )));
    }

    // Generate unique 6-char uppercase class code (EC-CLASS-001)
    let mut class_code = generate_class_code();
    for _ in 0..8 {
        let dup: i64 = sqlx::query_scalar("SELECT COUNT(*) FROM classes WHERE class_code = ?")
            .bind(&class_code)
            .fetch_one(&mut *tx)
            .await?;
        if dup == 0 {
            break;
        }
        class_code = generate_class_code();
    }

    let public_id = new_public_id();
    let res = sqlx::query(
        "INSERT INTO classes (public_id, owner_teacher_id, workspace_id, name, subject, grade, school_year, description, class_code, join_policy, status, allow_student_posts, public_roadmap, created_at, updated_at)
         VALUES (?, ?, ?, ?, ?, ?, ?, ?, ?, ?, 'ACTIVE', 1, 0, NOW(), NOW())",
    )
    .bind(&public_id)
    .bind(auth.user_id)
    .bind(auth.active_workspace_id)
    .bind(payload.name.trim())
    .bind(payload.subject.as_deref())
    .bind(payload.grade.as_deref())
    .bind(payload.school_year.as_deref())
    .bind(payload.description.as_deref())
    .bind(&class_code)
    .bind(&join_policy)
    .execute(&mut *tx)
    .await?;
    let class_id = res.last_insert_id();

    sqlx::query(
        "INSERT INTO class_members (class_id, user_id, role, status, joined_at, created_at, updated_at)
         VALUES (?, ?, 'OWNER', 'ACTIVE', NOW(), NOW(), NOW())",
    )
    .bind(class_id)
    .bind(auth.user_id)
    .execute(&mut *tx)
    .await?;

    sqlx::query(
        "INSERT INTO teacher_usages (user_id, active_classes_count, total_classes_count, storage_used_bytes, created_at, updated_at)
         VALUES (?, 1, 1, 0, NOW(), NOW())
         ON DUPLICATE KEY UPDATE active_classes_count = active_classes_count + 1, total_classes_count = total_classes_count + 1, updated_at = NOW()",
    )
    .bind(auth.user_id)
    .execute(&mut *tx)
    .await?;

    tx.commit().await?;

    record_audit(
        &state.db,
        Some(auth.user_id),
        "CLASS_CREATED_RUST",
        Some("Classroom"),
        Some(class_id),
        json!({ "public_id": public_id, "join_policy": join_policy }),
        None,
        None,
    )
    .await;

    Ok(Json(ApiResponse::ok(ClassDto {
        public_id,
        name: payload.name.trim().to_string(),
        subject: payload.subject,
        grade: payload.grade,
        school_year: payload.school_year,
        description: payload.description,
        class_code,
        join_policy,
        status: "ACTIVE".to_string(),
        member_role: "OWNER".to_string(),
        has_cover: false,
        public_roadmap: false,
        allow_student_posts: true,
        owner_teacher_name: Some(auth.name),
    })))
}

#[utoipa::path(get, path = "/api/v1/classes/{public_id}", responses((status = 200, body = ApiResponse<ClassDto>)))]
pub async fn show_class(
    State(state): State<AppState>,
    auth: AuthContext,
    Path(public_id): Path<String>,
) -> AppResult<Json<ApiResponse<ClassDto>>> {
    if !is_valid_public_id(&public_id) {
        return Err(AppError::NotFound("Không tìm thấy lớp học.".to_string()));
    }

    // ClassPolicy::view — owner or ACTIVE member only (zero IDOR)
    let class = sqlx::query_as::<_, ClassDto>(
        "SELECT c.public_id, c.name, c.subject, c.grade, c.school_year, c.description,
                c.class_code, c.join_policy, c.status, (c.cover_image IS NOT NULL AND c.cover_image <> '') AS has_cover,
                (c.public_roadmap <> 0) AS public_roadmap,
                (c.allow_student_posts <> 0) AS allow_student_posts,
                owner.name AS owner_teacher_name,
                COALESCE(cm.role, IF(c.owner_teacher_id = ?, 'OWNER', '')) AS member_role
         FROM classes c
         LEFT JOIN users owner ON owner.id = c.owner_teacher_id
         LEFT JOIN class_members cm ON cm.class_id = c.id AND cm.user_id = ? AND cm.status = 'ACTIVE'
         WHERE c.public_id = ?
           AND (c.owner_teacher_id = ? OR cm.id IS NOT NULL)
           AND (NOT ? OR c.workspace_id IS NULL OR c.workspace_id = ?)
         LIMIT 1",
    )
    .bind(auth.user_id)
    .bind(auth.user_id)
    .bind(&public_id)
    .bind(auth.user_id)
    .bind(auth.require_role("teacher").is_ok())
    .bind(auth.active_workspace_id)
    .fetch_optional(&state.db)
    .await?
    .ok_or_else(|| AppError::NotFound("Không tìm thấy lớp học hoặc bạn không có quyền truy cập.".to_string()))?;

    Ok(Json(ApiResponse::ok(class)))
}

#[derive(Debug, Deserialize, Validate, ToSchema)]
pub struct JoinClassRequest {
    #[validate(length(min = 4, max = 10))]
    pub class_code: String,
}

#[derive(Debug, Serialize, ToSchema)]
pub struct JoinClassResponse {
    pub class_public_id: String,
    pub class_name: String,
    pub membership_status: String,
}

#[utoipa::path(post, path = "/api/v1/classes/join", request_body = JoinClassRequest, responses((status = 200, body = ApiResponse<JoinClassResponse>)))]
pub async fn join_class(
    State(state): State<AppState>,
    auth: AuthContext,
    Json(payload): Json<JoinClassRequest>,
) -> AppResult<Json<ApiResponse<JoinClassResponse>>> {
    payload
        .validate()
        .map_err(|e| AppError::Validation(e.to_string()))?;

    let code = payload.class_code.trim().to_ascii_uppercase();

    #[derive(FromRow)]
    struct TargetClass {
        id: u64,
        public_id: String,
        name: String,
        join_policy: String,
        status: String,
    }

    let cls = sqlx::query_as::<_, TargetClass>(
        "SELECT id, public_id, name, join_policy, status FROM classes WHERE UPPER(class_code) = ? LIMIT 1",
    )
    .bind(&code)
    .fetch_optional(&state.db)
    .await?
    .ok_or_else(|| AppError::NotFound("Mã lớp học không tồn tại.".to_string()))?;

    if !cls.status.eq_ignore_ascii_case("ACTIVE") {
        return Err(AppError::Forbidden(
            "Lớp học đã ngừng hoạt động.".to_string(),
        ));
    }
    if cls.join_policy.eq_ignore_ascii_case("CLOSED") {
        return Err(AppError::Forbidden(
            "Lớp học hiện đã đóng ghi danh.".to_string(),
        ));
    }

    let existing: Option<String> = sqlx::query_scalar(
        "SELECT status FROM class_members WHERE class_id = ? AND user_id = ? LIMIT 1",
    )
    .bind(cls.id)
    .bind(auth.user_id)
    .fetch_optional(&state.db)
    .await?;

    if let Some(status) = existing.as_deref()
        && (status.eq_ignore_ascii_case("ACTIVE") || status.eq_ignore_ascii_case("PENDING"))
    {
        return Ok(Json(ApiResponse::ok(JoinClassResponse {
            class_public_id: cls.public_id,
            class_name: cls.name,
            membership_status: status.to_owned(),
        })));
    }
    if existing.as_deref() == Some("REJECTED") {
        return Err(AppError::Forbidden(
            "Yêu cầu tham gia lớp trước đó đã bị từ chối.".into(),
        ));
    }

    let membership_status = if cls.join_policy.eq_ignore_ascii_case("AUTO_APPROVE")
        || cls.join_policy.eq_ignore_ascii_case("OPEN")
    {
        "ACTIVE"
    } else {
        "PENDING"
    };

    sqlx::query(
        "INSERT INTO class_members (class_id, user_id, role, status, joined_at, created_at, updated_at)
         VALUES (?, ?, 'STUDENT', ?, IF(? = 'ACTIVE', NOW(), NULL), NOW(), NOW())
         ON DUPLICATE KEY UPDATE status = VALUES(status), joined_at = VALUES(joined_at), updated_at = NOW()",
    )
    .bind(cls.id)
    .bind(auth.user_id)
    .bind(membership_status)
    .bind(membership_status)
    .execute(&state.db)
    .await?;

    Ok(Json(ApiResponse::ok(JoinClassResponse {
        class_public_id: cls.public_id,
        class_name: cls.name,
        membership_status: membership_status.to_string(),
    })))
}

#[derive(Debug, Serialize, FromRow, ToSchema)]
pub struct ClassMemberDto {
    pub user_public_id: String,
    pub name: String,
    pub email: Option<String>,
    pub avatar_url: Option<String>,
    pub role: String,
    pub status: String,
    pub joined_at: Option<chrono::DateTime<chrono::Utc>>,
}

#[utoipa::path(get, path = "/api/v1/classes/{public_id}/members", responses((status = 200, body = ApiResponse<Vec<ClassMemberDto>>)))]
pub async fn list_members(
    State(state): State<AppState>,
    auth: AuthContext,
    Path(public_id): Path<String>,
) -> AppResult<Json<ApiResponse<Vec<ClassMemberDto>>>> {
    let class_id = extra::staff_class_in_workspace(&state, &auth, &public_id).await?;

    let members = sqlx::query_as::<_, ClassMemberDto>(
        "SELECT u.public_id AS user_public_id, u.name, u.email, u.avatar_url, cm.role, cm.status, cm.joined_at
         FROM class_members cm
         JOIN users u ON u.id = cm.user_id
         WHERE cm.class_id = ? AND cm.status IN ('ACTIVE', 'PENDING')
         ORDER BY FIELD(cm.role, 'OWNER', 'TEACHER', 'ASSISTANT', 'STUDENT'), u.name ASC",
    )
    .bind(class_id)
    .fetch_all(&state.db)
    .await?;

    Ok(Json(ApiResponse::ok(members)))
}
