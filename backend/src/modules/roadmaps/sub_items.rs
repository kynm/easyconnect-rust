use super::{phases::lock_staff_class, require_class_staff};
use crate::app::AppState;
use crate::error::{AppError, AppResult};
use crate::modules::auth::AuthContext;
use crate::shared::{ApiResponse, is_valid_public_id, new_public_id};
use axum::extract::{Path, State};
use axum::routing::{get, patch, post};
use axum::{Json, Router};
use chrono::NaiveDate;
use rust_decimal::Decimal;
use serde::{Deserialize, Serialize};
use sqlx::{FromRow, MySql, MySqlConnection, QueryBuilder};
use std::collections::HashSet;

pub(super) fn router() -> Router<AppState> {
    Router::new()
        .route("/api/v1/classes/{class}/roadmap/sub-items", get(list_items))
        .route(
            "/api/v1/classes/{class}/roadmap/phases/{phase}/sub-items",
            post(create_item),
        )
        .route(
            "/api/v1/classes/{class}/roadmap/sub-items/{item}",
            patch(update_item),
        )
        .route(
            "/api/v1/classes/{class}/roadmap/sub-items/{item}/duplicate",
            post(duplicate_item),
        )
        .route(
            "/api/v1/classes/{class}/roadmap/phases/{phase}/sub-items/reorder",
            patch(reorder_items),
        )
        .route(
            "/api/v1/classes/{class}/roadmap/sub-items/{item}/students",
            get(list_students),
        )
}

#[derive(Serialize, FromRow)]
struct Item {
    public_id: String,
    phase_public_id: String,
    title: String,
    description: Option<String>,
    expected_completion_date: Option<NaiveDate>,
    is_active: bool,
    my_status: Option<String>,
    my_score: Option<Decimal>,
    my_feedback: Option<String>,
}

async fn list_items(
    State(state): State<AppState>,
    auth: AuthContext,
    Path(class): Path<String>,
) -> AppResult<Json<ApiResponse<Vec<Item>>>> {
    if !is_valid_public_id(&class) {
        return Err(AppError::NotFound("Không tìm thấy lớp học.".into()));
    }
    let teacher = auth.require_role("teacher").is_ok();
    if !teacher {
        auth.require_role("student")?;
    }
    let role: Option<String> = sqlx::query_scalar(
        "SELECT CASE WHEN ? AND (c.workspace_id = ? OR c.workspace_id IS NULL) AND
               (c.owner_teacher_id = ? OR cm.role IN ('OWNER','TEACHER','ASSISTANT'))
               THEN 'STAFF' WHEN NOT ? AND cm.role = 'STUDENT' THEN 'STUDENT' END
         FROM classes c LEFT JOIN class_members cm ON cm.class_id = c.id AND cm.user_id = ? AND cm.status = 'ACTIVE'
         WHERE c.public_id = ? LIMIT 1",
    )
    .bind(teacher).bind(auth.active_workspace_id).bind(auth.user_id).bind(teacher).bind(auth.user_id).bind(&class)
    .fetch_optional(&state.db).await?.flatten();
    let role =
        role.ok_or_else(|| AppError::Forbidden("Bạn không có quyền xem lộ trình lớp này.".into()))?;
    let rows = sqlx::query_as::<_, Item>(
        "SELECT i.public_id, p.public_id AS phase_public_id, i.title, i.description, i.expected_completion_date,
                (i.is_active <> 0) AS is_active,
                e.status AS my_status, e.score AS my_score, e.feedback AS my_feedback
         FROM classes c JOIN class_roadmap_sub_items i ON i.class_id = c.id
         JOIN class_roadmaps p ON p.id = i.roadmap_id AND p.class_id = c.id
         LEFT JOIN roadmap_sub_item_students s ON s.class_id = c.id AND s.sub_item_id = i.id AND s.student_id = ?
         LEFT JOIN roadmap_sub_item_evaluations e ON e.class_id = c.id AND e.sub_item_id = i.id
              AND e.student_id = s.student_id AND e.is_published = 1
         WHERE c.public_id = ? AND (? = 'STAFF' OR (i.is_active = 1 AND s.id IS NOT NULL))
         ORDER BY p.sort_order, i.sort_order, i.id",
    )
    .bind(auth.user_id).bind(&class).bind(role)
    .fetch_all(&state.db).await?;
    Ok(Json(ApiResponse::ok(rows)))
}

#[derive(Deserialize)]
struct CreateItem {
    title: String,
    description: Option<String>,
    expected_completion_date: Option<NaiveDate>,
    student_public_ids: Option<Vec<String>>,
}

async fn create_item(
    State(state): State<AppState>,
    auth: AuthContext,
    Path((class, phase)): Path<(String, String)>,
    Json(payload): Json<CreateItem>,
) -> AppResult<Json<ApiResponse<Item>>> {
    auth.require_role("teacher")?;
    if !is_valid_public_id(&class) || !is_valid_public_id(&phase) {
        return Err(AppError::NotFound(
            "Không tìm thấy lớp hoặc giai đoạn.".into(),
        ));
    }
    let title = payload.title.trim();
    let description = payload
        .description
        .as_deref()
        .map(str::trim)
        .filter(|value| !value.is_empty());
    if !(2..=255).contains(&title.chars().count())
        || description.is_some_and(|value| value.chars().count() > 2000)
        || payload
            .student_public_ids
            .as_ref()
            .is_some_and(|ids| ids.len() > 1000 || ids.iter().any(|id| !is_valid_public_id(id)))
    {
        return Err(AppError::Validation(
            "Kiểm tra tên mục, mô tả và mã học sinh.".into(),
        ));
    }
    let class_id = require_class_staff(&state, &auth, &class).await?;
    let mut tx = state.db.begin().await?;
    sqlx::query_scalar::<_, u64>("SELECT id FROM classes WHERE id = ? FOR UPDATE")
        .bind(class_id)
        .fetch_one(&mut *tx)
        .await?;
    let phase_id = sqlx::query_scalar::<_, u64>(
        "SELECT id FROM class_roadmaps WHERE class_id = ? AND public_id = ?",
    )
    .bind(class_id)
    .bind(&phase)
    .fetch_optional(&mut *tx)
    .await?
    .ok_or_else(|| AppError::NotFound("Không tìm thấy giai đoạn trong lớp.".into()))?;

    let wanted: Option<HashSet<String>> = payload
        .student_public_ids
        .map(|ids| ids.into_iter().collect());
    let students: Vec<(u64, String)> = sqlx::query_as(
        "SELECT u.id, u.public_id FROM class_members m JOIN users u ON u.id = m.user_id
         WHERE m.class_id = ? AND m.role = 'STUDENT' AND m.status = 'ACTIVE' FOR UPDATE",
    )
    .bind(class_id)
    .fetch_all(&mut *tx)
    .await?;
    let roster: Vec<u64> = students
        .into_iter()
        .filter(|(_, id)| wanted.as_ref().is_none_or(|ids| ids.contains(id)))
        .map(|(id, _)| id)
        .collect();
    if wanted.as_ref().is_some_and(|ids| ids.len() != roster.len()) {
        return Err(AppError::Validation(
            "Một hoặc nhiều học sinh đã chọn không còn hoạt động trong lớp.".into(),
        ));
    }
    let order: i32 = sqlx::query_scalar(
        "SELECT COALESCE(MAX(sort_order), 0) FROM class_roadmap_sub_items WHERE roadmap_id = ?",
    )
    .bind(phase_id)
    .fetch_one(&mut *tx)
    .await?;
    let order = order
        .checked_add(1)
        .ok_or_else(|| AppError::Conflict("Không thể thêm mục vào giai đoạn này.".into()))?;
    let public_id = new_public_id();
    let item_id = sqlx::query(
        "INSERT INTO class_roadmap_sub_items (public_id, class_id, roadmap_id, title, description, expected_completion_date, sort_order, is_active, created_by, created_at, updated_at)
         VALUES (?, ?, ?, ?, ?, ?, ?, 1, ?, NOW(), NOW())",
    ).bind(&public_id).bind(class_id).bind(phase_id).bind(title).bind(description)
        .bind(payload.expected_completion_date).bind(order).bind(auth.user_id)
        .execute(&mut *tx).await?.last_insert_id();
    if !roster.is_empty() {
        let mut query = sqlx::QueryBuilder::new(
            "INSERT INTO roadmap_sub_item_students (class_id, sub_item_id, student_id, assigned_by, assigned_at, is_exempted, created_at, updated_at) ",
        );
        query.push_values(roster, |mut row, student_id| {
            row.push_bind(class_id)
                .push_bind(item_id)
                .push_bind(student_id)
                .push_bind(auth.user_id)
                .push("NOW()")
                .push("0")
                .push("NOW()")
                .push("NOW()");
        });
        query.build().execute(&mut *tx).await?;
    }
    tx.commit().await?;
    Ok(Json(ApiResponse::ok(Item {
        public_id,
        phase_public_id: phase,
        title: title.into(),
        description: description.map(str::to_owned),
        expected_completion_date: payload.expected_completion_date,
        is_active: true,
        my_status: None,
        my_score: None,
        my_feedback: None,
    })))
}

#[derive(Deserialize)]
struct UpdateItem {
    title: String,
    description: Option<String>,
    expected_completion_date: Option<NaiveDate>,
    is_active: bool,
    student_public_ids: Option<Vec<String>>,
}

async fn item_key(conn: &mut MySqlConnection, class_id: u64, item: &str) -> AppResult<(u64, u64)> {
    let not_found = || AppError::NotFound("Không tìm thấy mục lộ trình trong lớp.".into());
    if !is_valid_public_id(item) {
        return Err(not_found());
    }
    sqlx::query_as("SELECT id, roadmap_id FROM class_roadmap_sub_items WHERE class_id = ? AND public_id = ? FOR UPDATE")
        .bind(class_id).bind(item).fetch_optional(conn).await?.ok_or_else(not_found)
}

async fn update_item(
    State(state): State<AppState>,
    auth: AuthContext,
    Path((class, item)): Path<(String, String)>,
    Json(payload): Json<UpdateItem>,
) -> AppResult<Json<ApiResponse<()>>> {
    let title = payload.title.trim();
    let description = payload
        .description
        .as_deref()
        .map(str::trim)
        .filter(|value| !value.is_empty());
    if !(2..=255).contains(&title.chars().count())
        || description.is_some_and(|value| value.chars().count() > 2000)
        || payload
            .student_public_ids
            .as_ref()
            .is_some_and(|ids| ids.len() > 1000 || ids.iter().any(|id| !is_valid_public_id(id)))
    {
        return Err(AppError::Validation(
            "Kiểm tra tên mục, mô tả và mã học sinh.".into(),
        ));
    }
    let mut tx = state.db.begin().await?;
    let class_id = lock_staff_class(&mut tx, &auth, &class).await?;
    let (item_id, _) = item_key(&mut tx, class_id, &item).await?;
    sqlx::query(
        "UPDATE class_roadmap_sub_items SET title = ?, description = ?, expected_completion_date = ?,
                is_active = ?, updated_at = NOW() WHERE id = ?",
    )
    .bind(title).bind(description).bind(payload.expected_completion_date).bind(payload.is_active)
    .bind(item_id).execute(&mut *tx).await?;
    if let Some(ids) = payload.student_public_ids {
        sync_roster(&mut tx, class_id, item_id, auth.user_id, ids).await?;
    }
    tx.commit().await?;
    Ok(Json(ApiResponse::ok(())))
}

async fn sync_roster(
    conn: &mut MySqlConnection,
    class: u64,
    item: u64,
    teacher: u64,
    wanted: Vec<String>,
) -> AppResult<()> {
    let wanted: HashSet<_> = wanted.into_iter().collect();
    let active: Vec<(u64, String)> = sqlx::query_as(
        "SELECT u.id, u.public_id FROM class_members m JOIN users u ON u.id = m.user_id
         WHERE m.class_id = ? AND m.role = 'STUDENT' AND m.status = 'ACTIVE' FOR UPDATE",
    )
    .bind(class)
    .fetch_all(&mut *conn)
    .await?;
    let selected: Vec<_> = active
        .into_iter()
        .filter(|(_, public_id)| wanted.contains(public_id))
        .map(|(id, _)| id)
        .collect();
    if selected.len() != wanted.len() {
        return Err(AppError::Validation(
            "Danh sách có học sinh đã rời lớp hoặc không thuộc lớp.".into(),
        ));
    }
    let mut remove =
        QueryBuilder::<MySql>::new("DELETE FROM roadmap_sub_item_students WHERE class_id = ");
    remove
        .push_bind(class)
        .push(" AND sub_item_id = ")
        .push_bind(item);
    if !selected.is_empty() {
        remove.push(" AND student_id NOT IN (");
        let mut bindings = remove.separated(", ");
        for id in &selected {
            bindings.push_bind(*id);
        }
        remove.push(")");
    }
    remove.build().execute(&mut *conn).await?;
    if !selected.is_empty() {
        let mut insert = QueryBuilder::<MySql>::new(
            "INSERT INTO roadmap_sub_item_students
             (class_id, sub_item_id, student_id, assigned_by, assigned_at, is_exempted, created_at, updated_at) ",
        );
        insert.push_values(selected, |mut row, student| {
            row.push_bind(class)
                .push_bind(item)
                .push_bind(student)
                .push_bind(teacher)
                .push("NOW()")
                .push("0")
                .push("NOW()")
                .push("NOW()");
        });
        insert.push(" ON DUPLICATE KEY UPDATE assigned_at = roadmap_sub_item_students.assigned_at");
        insert.build().execute(&mut *conn).await?;
    }
    initialize_evaluations(conn, class, item).await?;
    Ok(())
}

async fn initialize_evaluations(
    conn: &mut MySqlConnection,
    class: u64,
    item: u64,
) -> AppResult<()> {
    let students: Vec<u64> = sqlx::query_scalar(
        "SELECT s.student_id FROM roadmap_sub_item_students s
         LEFT JOIN roadmap_sub_item_evaluations e ON e.sub_item_id = s.sub_item_id AND e.student_id = s.student_id
         WHERE s.class_id = ? AND s.sub_item_id = ? AND e.id IS NULL",
    ).bind(class).bind(item).fetch_all(&mut *conn).await?;
    for batch in students.chunks(512) {
        let mut insert = QueryBuilder::<MySql>::new(
            "INSERT INTO roadmap_sub_item_evaluations
               (public_id, class_id, sub_item_id, student_id, status, created_at, updated_at)",
        );
        insert.push_values(batch, |mut row, student| {
            row.push_bind(new_public_id())
                .push_bind(class)
                .push_bind(item)
                .push_bind(*student)
                .push("'NOT_ASSESSED'")
                .push("NOW()")
                .push("NOW()");
        });
        insert.push(" ON DUPLICATE KEY UPDATE status = roadmap_sub_item_evaluations.status");
        insert.build().execute(&mut *conn).await?;
    }
    Ok(())
}

async fn duplicate_item(
    State(state): State<AppState>,
    auth: AuthContext,
    Path((class, item)): Path<(String, String)>,
) -> AppResult<Json<ApiResponse<String>>> {
    let mut tx = state.db.begin().await?;
    let class_id = lock_staff_class(&mut tx, &auth, &class).await?;
    let (original, phase_id) = item_key(&mut tx, class_id, &item).await?;
    let order: i32 = sqlx::query_scalar(
        "SELECT COALESCE(MAX(sort_order), 0) FROM class_roadmap_sub_items WHERE roadmap_id = ?",
    )
    .bind(phase_id)
    .fetch_one(&mut *tx)
    .await?;
    let order = order
        .checked_add(1)
        .ok_or_else(|| AppError::Conflict("Không thể thêm mục vào giai đoạn này.".into()))?;
    let public_id = new_public_id();
    let duplicate = sqlx::query(
        "INSERT INTO class_roadmap_sub_items
           (public_id, class_id, roadmap_id, title, description, expected_completion_date,
            sort_order, is_active, link_type, link_id, link_url, created_by, created_at, updated_at)
         SELECT ?, class_id, roadmap_id, CONCAT(LEFT(title, 245), ' (Bản sao)'), description,
                expected_completion_date, ?, 1, link_type, link_id, link_url, ?, NOW(), NOW()
         FROM class_roadmap_sub_items WHERE id = ?",
    )
    .bind(&public_id)
    .bind(order)
    .bind(auth.user_id)
    .bind(original)
    .execute(&mut *tx)
    .await?
    .last_insert_id();
    let copied = sqlx::query(
        "INSERT INTO roadmap_sub_item_students
           (class_id, sub_item_id, student_id, assigned_by, assigned_at, is_exempted, created_at, updated_at)
         SELECT class_id, ?, student_id, ?, NOW(), 0, NOW(), NOW()
         FROM roadmap_sub_item_students WHERE class_id = ? AND sub_item_id = ?",
    ).bind(duplicate).bind(auth.user_id).bind(class_id).bind(original).execute(&mut *tx).await?;
    if copied.rows_affected() == 0 {
        sqlx::query(
            "INSERT INTO roadmap_sub_item_students
               (class_id, sub_item_id, student_id, assigned_by, assigned_at, is_exempted, created_at, updated_at)
             SELECT class_id, ?, user_id, ?, NOW(), 0, NOW(), NOW()
             FROM class_members WHERE class_id = ? AND role = 'STUDENT' AND status = 'ACTIVE'",
        ).bind(duplicate).bind(auth.user_id).bind(class_id).execute(&mut *tx).await?;
    }
    initialize_evaluations(&mut tx, class_id, duplicate).await?;
    tx.commit().await?;
    Ok(Json(ApiResponse::ok(public_id)))
}

#[derive(Deserialize)]
struct OrderItems {
    public_ids: Vec<String>,
}

async fn reorder_items(
    State(state): State<AppState>,
    auth: AuthContext,
    Path((class, phase)): Path<(String, String)>,
    Json(payload): Json<OrderItems>,
) -> AppResult<Json<ApiResponse<()>>> {
    if !is_valid_public_id(&phase) {
        return Err(AppError::NotFound("Không tìm thấy giai đoạn.".into()));
    }
    let mut tx = state.db.begin().await?;
    let class_id = lock_staff_class(&mut tx, &auth, &class).await?;
    let current: Vec<String> = sqlx::query_scalar(
        "SELECT i.public_id FROM class_roadmap_sub_items i JOIN class_roadmaps p ON p.id = i.roadmap_id
         WHERE i.class_id = ? AND p.public_id = ? AND p.class_id = ? FOR UPDATE",
    ).bind(class_id).bind(&phase).bind(class_id).fetch_all(&mut *tx).await?;
    let current: HashSet<_> = current.iter().collect();
    let desired: HashSet<_> = payload.public_ids.iter().collect();
    if desired.is_empty() || current != desired || desired.len() != payload.public_ids.len() {
        return Err(AppError::Validation(
            "Danh sách mục đã thay đổi. Vui lòng tải lại lộ trình.".into(),
        ));
    }
    let mut query = QueryBuilder::<MySql>::new(
        "UPDATE class_roadmap_sub_items i JOIN class_roadmaps p ON p.id = i.roadmap_id
         SET i.sort_order = CASE i.public_id",
    );
    for (index, id) in payload.public_ids.into_iter().enumerate() {
        query
            .push(" WHEN ")
            .push_bind(id)
            .push(" THEN ")
            .push_bind((index + 1) as u64);
    }
    query
        .push(" ELSE i.sort_order END WHERE i.class_id = ")
        .push_bind(class_id)
        .push(" AND p.class_id = ")
        .push_bind(class_id)
        .push(" AND p.public_id = ")
        .push_bind(phase);
    query.build().execute(&mut *tx).await?;
    tx.commit().await?;
    Ok(Json(ApiResponse::ok(())))
}

#[derive(Serialize, FromRow)]
struct Student {
    public_id: String,
    name: String,
    status: Option<String>,
    score: Option<Decimal>,
    feedback: Option<String>,
    is_published: bool,
}

async fn list_students(
    State(state): State<AppState>,
    auth: AuthContext,
    Path((class, item)): Path<(String, String)>,
) -> AppResult<Json<ApiResponse<Vec<Student>>>> {
    auth.require_role("teacher")?;
    if !is_valid_public_id(&class) || !is_valid_public_id(&item) {
        return Err(AppError::NotFound("Không tìm thấy mục lộ trình.".into()));
    }
    let class_id = require_class_staff(&state, &auth, &class).await?;
    let rows = sqlx::query_as::<_, Student>(
        "SELECT u.public_id, u.name, e.status, e.score, e.feedback, (COALESCE(e.is_published, 0) <> 0) AS is_published
         FROM class_roadmap_sub_items i
         JOIN roadmap_sub_item_students s ON s.class_id = i.class_id AND s.sub_item_id = i.id
         JOIN class_members m ON m.class_id = i.class_id AND m.user_id = s.student_id AND m.role = 'STUDENT' AND m.status = 'ACTIVE'
         JOIN users u ON u.id = s.student_id
         LEFT JOIN roadmap_sub_item_evaluations e ON e.class_id = i.class_id AND e.sub_item_id = i.id AND e.student_id = s.student_id
         WHERE i.class_id = ? AND i.public_id = ? ORDER BY u.name, u.public_id",
    ).bind(class_id).bind(&item).fetch_all(&state.db).await?;
    Ok(Json(ApiResponse::ok(rows)))
}
