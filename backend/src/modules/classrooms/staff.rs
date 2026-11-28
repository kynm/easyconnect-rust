use crate::app::AppState;
use crate::error::{AppError, AppResult};
use crate::modules::auth::AuthContext;
use crate::security::audit::record_audit;
use crate::shared::{ApiResponse, is_valid_public_id, new_public_id};
use axum::extract::{Path, State};
use axum::routing::{patch, post};
use axum::{Json, Router};
use serde::Deserialize;
use serde_json::json;
use sqlx::{FromRow, MySqlConnection};
use validator::Validate;

pub(super) fn router() -> Router<AppState> {
    Router::new()
        .route("/api/v1/classes/{class}/teaching-staff", post(invite))
        .route(
            "/api/v1/classes/{class}/teaching-staff/{teacher}",
            patch(change).delete(remove),
        )
        .route(
            "/api/v1/classes/{class}/teaching-staff/{teacher}/primary",
            post(transfer),
        )
}

#[derive(FromRow)]
struct Classroom {
    id: u64,
    workspace_id: Option<u64>,
    status: String,
}

async fn owner_scope(
    conn: &mut MySqlConnection,
    auth: &AuthContext,
    class: &str,
) -> AppResult<Classroom> {
    auth.require_role("teacher")?;
    if !is_valid_public_id(class) {
        return Err(AppError::NotFound("Không tìm thấy lớp học.".into()));
    }
    sqlx::query_as(
        "SELECT id, workspace_id, status FROM classes WHERE public_id = ? AND owner_teacher_id = ?
          AND (workspace_id IS NULL OR workspace_id = ?) FOR UPDATE",
    )
    .bind(class)
    .bind(auth.user_id)
    .bind(auth.active_workspace_id)
    .fetch_optional(conn)
    .await?
    .ok_or_else(|| {
        AppError::Forbidden("Chỉ giáo viên phụ trách chính được quản lý nhân sự lớp.".into())
    })
}

#[derive(Clone, Copy, Deserialize)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
enum TeachingRole {
    Teacher,
    Assistant,
}
impl TeachingRole {
    fn as_str(self) -> &'static str {
        match self {
            Self::Teacher => "TEACHER",
            Self::Assistant => "ASSISTANT",
        }
    }
}

#[derive(Deserialize, Validate)]
struct Invite {
    #[validate(email, length(max = 191))]
    email: String,
    role: TeachingRole,
}

async fn active_teacher(
    conn: &mut MySqlConnection,
    user: u64,
    workspace: Option<u64>,
) -> AppResult<bool> {
    Ok(sqlx::query_scalar(
        "SELECT EXISTS(SELECT 1 FROM workspace_members wm
          JOIN workspaces w ON w.id = wm.workspace_id AND w.status = 'ACTIVE'
          JOIN workspace_member_roles wr ON wr.workspace_member_id = wm.id AND wr.profile_user_id = wm.user_id
          JOIN users u ON u.id = wm.user_id AND u.status = 'ACTIVE'
          WHERE wm.user_id = ? AND wm.status = 'ACTIVE' AND LOWER(wr.role) = 'teacher' AND wr.status = 'ACTIVE'
            AND (? IS NULL OR wm.workspace_id = ?))",
    ).bind(user).bind(workspace).bind(workspace).fetch_one(conn).await?)
}

async fn invite(
    State(state): State<AppState>,
    auth: AuthContext,
    Path(class): Path<String>,
    Json(mut payload): Json<Invite>,
) -> AppResult<Json<ApiResponse<()>>> {
    payload.email = payload.email.trim().to_ascii_lowercase();
    payload
        .validate()
        .map_err(|_| AppError::Validation("Vui lòng nhập email hợp lệ.".into()))?;
    let mut tx = state.db.begin().await?;
    let classroom = owner_scope(&mut tx, &auth, &class).await?;
    let missing =
        || AppError::NotFound("Không tìm thấy tài khoản có hồ sơ giáo viên đang hoạt động.".into());
    let (id, public_id): (u64, String) =
        sqlx::query_as("SELECT id, public_id FROM users WHERE email = ? AND status = 'ACTIVE'")
            .bind(&payload.email)
            .fetch_optional(&mut *tx)
            .await?
            .ok_or_else(missing)?;
    if !active_teacher(&mut tx, id, None).await? {
        return Err(missing());
    }
    let existing: Option<(String, String)> = sqlx::query_as(
        "SELECT role, status FROM class_members WHERE class_id = ? AND user_id = ? FOR UPDATE",
    )
    .bind(classroom.id)
    .bind(id)
    .fetch_optional(&mut *tx)
    .await?;
    if id == auth.user_id
        || existing
            .as_ref()
            .is_some_and(|(role, status)| role == "STUDENT" || status == "ACTIVE")
    {
        return Err(AppError::Conflict(
            "Tài khoản đã có vai trò trong lớp.".into(),
        ));
    }
    if let Some(workspace) = classroom.workspace_id {
        sqlx::query(
            "INSERT INTO workspace_members (public_id, user_id, workspace_id, status, created_at, updated_at)
             VALUES (?, ?, ?, 'ACTIVE', NOW(), NOW()) ON DUPLICATE KEY UPDATE id = id",
        ).bind(new_public_id()).bind(id).bind(workspace).execute(&mut *tx).await?;
        let membership: u64 = sqlx::query_scalar("SELECT id FROM workspace_members WHERE user_id = ? AND workspace_id = ? AND status = 'ACTIVE' FOR UPDATE")
            .bind(id).bind(workspace).fetch_optional(&mut *tx).await?
            .ok_or_else(|| AppError::Forbidden("Tài khoản không có quyền tham gia workspace của lớp.".into()))?;
        sqlx::query(
            "INSERT INTO workspace_member_roles (public_id, workspace_member_id, role, profile_user_id, status, created_at, updated_at)
             VALUES (?, ?, 'teacher', ?, 'ACTIVE', NOW(), NOW()) ON DUPLICATE KEY UPDATE id = id",
        ).bind(new_public_id()).bind(membership).bind(id).execute(&mut *tx).await?;
        if !active_teacher(&mut tx, id, Some(workspace)).await? {
            return Err(AppError::Forbidden(
                "Vai trò giáo viên trong workspace của lớp chưa hoạt động.".into(),
            ));
        }
    }
    set_member(&mut tx, classroom.id, id, payload.role.as_str()).await?;
    tx.commit().await?;
    audit(
        &state,
        &auth,
        classroom.id,
        "CLASS_TEACHING_STAFF_ADD",
        &public_id,
        Some(payload.role.as_str()),
    )
    .await;
    Ok(Json(ApiResponse::ok(())))
}

async fn set_member(
    conn: &mut MySqlConnection,
    class: u64,
    user: u64,
    role: &str,
) -> AppResult<()> {
    sqlx::query(
        "INSERT INTO class_members (class_id, user_id, role, status, joined_at, created_at, updated_at)
         VALUES (?, ?, ?, 'ACTIVE', NOW(), NOW(), NOW()) AS incoming
         ON DUPLICATE KEY UPDATE role = incoming.role, status = 'ACTIVE', updated_at = NOW()",
    ).bind(class).bind(user).bind(role).execute(conn).await?;
    Ok(())
}

async fn member(conn: &mut MySqlConnection, class: u64, public_id: &str) -> AppResult<u64> {
    let missing =
        || AppError::NotFound("Không tìm thấy đồng giáo viên đang hoạt động trong lớp.".into());
    if !is_valid_public_id(public_id) {
        return Err(missing());
    }
    sqlx::query_scalar(
        "SELECT u.id FROM class_members m JOIN users u ON u.id = m.user_id
         WHERE m.class_id = ? AND u.public_id = ? AND m.status = 'ACTIVE' AND m.role IN ('TEACHER','ASSISTANT') FOR UPDATE",
    ).bind(class).bind(public_id).fetch_optional(conn).await?.ok_or_else(missing)
}

#[derive(Deserialize)]
struct ChangeRole {
    role: TeachingRole,
}

async fn change(
    State(state): State<AppState>,
    auth: AuthContext,
    Path((class, teacher)): Path<(String, String)>,
    Json(payload): Json<ChangeRole>,
) -> AppResult<Json<ApiResponse<()>>> {
    let mut tx = state.db.begin().await?;
    let classroom = owner_scope(&mut tx, &auth, &class).await?;
    let user = member(&mut tx, classroom.id, &teacher).await?;
    set_member(&mut tx, classroom.id, user, payload.role.as_str()).await?;
    tx.commit().await?;
    audit(
        &state,
        &auth,
        classroom.id,
        "CLASS_TEACHING_STAFF_ROLE",
        &teacher,
        Some(payload.role.as_str()),
    )
    .await;
    Ok(Json(ApiResponse::ok(())))
}

async fn remove(
    State(state): State<AppState>,
    auth: AuthContext,
    Path((class, teacher)): Path<(String, String)>,
) -> AppResult<Json<ApiResponse<()>>> {
    let mut tx = state.db.begin().await?;
    let classroom = owner_scope(&mut tx, &auth, &class).await?;
    let user = member(&mut tx, classroom.id, &teacher).await?;
    sqlx::query("UPDATE class_members SET status = 'REMOVED', updated_at = NOW() WHERE class_id = ? AND user_id = ?")
        .bind(classroom.id).bind(user).execute(&mut *tx).await?;
    tx.commit().await?;
    audit(
        &state,
        &auth,
        classroom.id,
        "CLASS_TEACHING_STAFF_REMOVE",
        &teacher,
        None,
    )
    .await;
    Ok(Json(ApiResponse::ok(())))
}

async fn transfer(
    State(state): State<AppState>,
    auth: AuthContext,
    Path((class, teacher)): Path<(String, String)>,
) -> AppResult<Json<ApiResponse<()>>> {
    auth.require_role("teacher")?;
    if !is_valid_public_id(&teacher) || !is_valid_public_id(&class) {
        return Err(AppError::NotFound(
            "Không tìm thấy lớp hoặc đồng giáo viên.".into(),
        ));
    }
    let mut tx = state.db.begin().await?;
    // Quota mutations lock the affected teacher rows before locking the class.
    let target: u64 = sqlx::query_scalar(
        "SELECT u.id FROM classes c JOIN class_members m ON m.class_id = c.id AND m.status = 'ACTIVE'
         AND m.role IN ('TEACHER','ASSISTANT') JOIN users u ON u.id = m.user_id
         WHERE c.public_id = ? AND c.owner_teacher_id = ? AND u.public_id = ?
           AND (c.workspace_id IS NULL OR c.workspace_id = ?)",
    ).bind(&class).bind(auth.user_id).bind(&teacher).bind(auth.active_workspace_id).fetch_optional(&mut *tx).await?
     .ok_or_else(|| AppError::NotFound("Không tìm thấy lớp hoặc đồng giáo viên.".into()))?;
    sqlx::query("SELECT id FROM users WHERE id IN (?, ?) ORDER BY id FOR UPDATE")
        .bind(auth.user_id)
        .bind(target)
        .fetch_all(&mut *tx)
        .await?;
    let classroom = owner_scope(&mut tx, &auth, &class).await?;
    let user = member(&mut tx, classroom.id, &teacher).await?;
    if !active_teacher(&mut tx, user, classroom.workspace_id).await? {
        return Err(AppError::Forbidden(
            "Vai trò giáo viên của người nhận chưa hoạt động.".into(),
        ));
    }
    if classroom.status == "ACTIVE"
        && let Some(limit) = super::active_class_limit(&mut tx, user).await?
        && super::active_class_count(&mut tx, user).await? >= limit
    {
        return Err(AppError::Forbidden(
            "Người nhận đã đạt giới hạn lớp đang hoạt động.".into(),
        ));
    }
    sqlx::query("UPDATE classes SET owner_teacher_id = ?, updated_at = NOW() WHERE id = ?")
        .bind(user)
        .bind(classroom.id)
        .execute(&mut *tx)
        .await?;
    set_member(&mut tx, classroom.id, auth.user_id, "TEACHER").await?;
    set_member(&mut tx, classroom.id, user, "OWNER").await?;
    for owner in [auth.user_id, user] {
        sqlx::query(
            "INSERT INTO teacher_usages (user_id, active_classes_count, total_classes_count, storage_used_bytes, created_at, updated_at)
             SELECT ?, COUNT(CASE WHEN status = 'ACTIVE' THEN 1 END), COUNT(*), 0, NOW(), NOW()
             FROM classes WHERE owner_teacher_id = ?
             ON DUPLICATE KEY UPDATE active_classes_count = VALUES(active_classes_count),
               total_classes_count = VALUES(total_classes_count), updated_at = NOW()",
        ).bind(owner).bind(owner).execute(&mut *tx).await?;
    }
    tx.commit().await?;
    audit(
        &state,
        &auth,
        classroom.id,
        "CLASS_TEACHING_STAFF_TRANSFER",
        &teacher,
        Some("OWNER"),
    )
    .await;
    Ok(Json(ApiResponse::ok(())))
}

async fn audit(
    state: &AppState,
    auth: &AuthContext,
    class: u64,
    action: &str,
    teacher: &str,
    role: Option<&str>,
) {
    record_audit(
        &state.db,
        Some(auth.user_id),
        action,
        Some("class"),
        Some(class),
        json!({"teacher_public_id":teacher, "role":role}),
        None,
        None,
    )
    .await;
}
