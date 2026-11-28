use crate::app::AppState;
use crate::error::{AppError, AppResult};
use crate::modules::auth::AuthContext;
use crate::security::audit::record_audit;
use crate::shared::{ApiResponse, is_valid_public_id, new_public_id};
use axum::extract::{Path, State};
use axum::http::header::CACHE_CONTROL;
use axum::response::IntoResponse;
use axum::routing::get;
use axum::{Json, Router};
use chrono::{NaiveDate, NaiveTime};
use serde::{Deserialize, Serialize};
use serde_json::json;
use sqlx::{FromRow, MySql, MySqlConnection, QueryBuilder};

pub(super) fn router() -> Router<AppState> {
    Router::new().route(
        "/api/v1/classes/{class}/schedules",
        get(list).patch(replace),
    )
}

async fn class_scope(
    conn: &mut MySqlConnection,
    auth: &AuthContext,
    class: &str,
    write: bool,
) -> AppResult<u64> {
    if !is_valid_public_id(class) {
        return Err(AppError::NotFound("Không tìm thấy lớp học.".into()));
    }
    let staff = auth.require_role("teacher").is_ok();
    if write {
        auth.require_role("teacher")?;
    } else if !staff {
        auth.require_role("student")?;
    }
    let mut query = QueryBuilder::<MySql>::new(
        "SELECT c.id FROM classes c LEFT JOIN class_members m ON m.class_id = c.id
         AND m.status = 'ACTIVE' AND m.user_id = ",
    );
    query
        .push_bind(auth.user_id)
        .push(" WHERE c.public_id = ")
        .push_bind(class);
    if staff {
        query
            .push(" AND (c.workspace_id IS NULL OR c.workspace_id = ")
            .push_bind(auth.active_workspace_id)
            .push(") AND (c.owner_teacher_id = ")
            .push_bind(auth.user_id)
            .push(" OR m.role IN ('OWNER', 'TEACHER', 'ASSISTANT'))");
    } else {
        query.push(" AND m.role = 'STUDENT'");
    }
    if write {
        query.push(" FOR UPDATE");
    }
    query
        .build_query_scalar()
        .fetch_optional(conn)
        .await?
        .ok_or_else(|| AppError::Forbidden("Bạn không có quyền truy cập lịch học của lớp.".into()))
}

#[derive(FromRow, Serialize)]
struct Schedule {
    public_id: String,
    day_of_week: i8,
    start_time: String,
    end_time: String,
    room: Option<String>,
    note: Option<String>,
    specific_date: Option<NaiveDate>,
    schedule_type: String,
}

async fn active_schedules(conn: &mut MySqlConnection, class: u64) -> AppResult<Vec<Schedule>> {
    Ok(sqlx::query_as::<_, Schedule>(
        "SELECT public_id, day_of_week, TIME_FORMAT(start_time, '%H:%i') AS start_time,
                TIME_FORMAT(end_time, '%H:%i') AS end_time, room, note, specific_date, type AS schedule_type
         FROM class_schedules WHERE class_id = ? AND status = 'ACTIVE'
         ORDER BY day_of_week, start_time, specific_date, public_id",
    ).bind(class).fetch_all(conn).await?)
}

async fn list(
    State(state): State<AppState>,
    auth: AuthContext,
    Path(class): Path<String>,
) -> AppResult<impl IntoResponse> {
    let mut conn = state.db.acquire().await?;
    let class = class_scope(&mut conn, &auth, &class, false).await?;
    Ok((
        [(CACHE_CONTROL, "private, no-store")],
        Json(ApiResponse::ok(active_schedules(&mut conn, class).await?)),
    ))
}

#[derive(Deserialize)]
struct ScheduleForm {
    day_of_week: i8,
    start_time: String,
    end_time: String,
    room: Option<String>,
    note: Option<String>,
}

#[derive(Deserialize)]
struct ReplaceSchedule {
    schedules: Vec<ScheduleForm>,
}

struct ValidSlot {
    day: i8,
    start: NaiveTime,
    end: NaiveTime,
    room: Option<String>,
    note: Option<String>,
}

fn slots(forms: Vec<ScheduleForm>) -> AppResult<Vec<ValidSlot>> {
    let invalid = || {
        AppError::Validation("Kiểm tra thứ, giờ bắt đầu, giờ kết thúc, phòng và ghi chú.".into())
    };
    if forms.len() > 100 {
        return Err(AppError::Validation(
            "Lịch hằng tuần hỗ trợ tối đa 100 buổi.".into(),
        ));
    }
    let mut slots = Vec::with_capacity(forms.len());
    let optional = |value: Option<String>| {
        value
            .map(|value| value.trim().to_owned())
            .filter(|value| !value.is_empty())
    };
    for form in forms {
        let start = NaiveTime::parse_from_str(&form.start_time, "%H:%M").map_err(|_| invalid())?;
        let end = NaiveTime::parse_from_str(&form.end_time, "%H:%M").map_err(|_| invalid())?;
        let room = optional(form.room);
        let note = optional(form.note);
        if !(2..=8).contains(&form.day_of_week)
            || start >= end
            || room
                .as_ref()
                .is_some_and(|value| value.chars().count() > 100)
            || note
                .as_ref()
                .is_some_and(|value| value.chars().count() > 255)
        {
            return Err(invalid());
        }
        slots.push(ValidSlot {
            day: form.day_of_week,
            start,
            end,
            room,
            note,
        });
    }
    slots.sort_by_key(|slot| (slot.day, slot.start));
    if let Some(overlap) = slots
        .windows(2)
        .find(|pair| pair[0].day == pair[1].day && pair[0].end > pair[1].start)
    {
        let day = if overlap[0].day == 8 {
            "Chủ nhật".to_owned()
        } else {
            format!("thứ {}", overlap[0].day)
        };
        return Err(AppError::Validation(format!(
            "Có buổi học trùng giờ vào {day}."
        )));
    }
    Ok(slots)
}

async fn replace(
    State(state): State<AppState>,
    auth: AuthContext,
    Path(class): Path<String>,
    Json(payload): Json<ReplaceSchedule>,
) -> AppResult<Json<ApiResponse<Vec<Schedule>>>> {
    let mut tx = state.db.begin().await?;
    let class_id = class_scope(&mut tx, &auth, &class, true).await?;
    let slots = slots(payload.schedules)?;
    sqlx::query(
        "DELETE FROM class_schedules WHERE class_id = ? AND type = 'REGULAR'
                 AND specific_date IS NULL AND status = 'ACTIVE'",
    )
    .bind(class_id)
    .execute(&mut *tx)
    .await?;
    if !slots.is_empty() {
        let mut insert = QueryBuilder::<MySql>::new(
            "INSERT INTO class_schedules (public_id, class_id, day_of_week, start_time, end_time, room, note,
             type, status, created_at, updated_at) ",
        );
        insert.push_values(&slots, |mut row, slot| {
            row.push_bind(new_public_id())
                .push_bind(class_id)
                .push_bind(slot.day)
                .push_bind(slot.start)
                .push_bind(slot.end)
                .push_bind(slot.room.as_deref())
                .push_bind(slot.note.as_deref())
                .push("'REGULAR', 'ACTIVE', NOW(), NOW()");
        });
        insert.build().execute(&mut *tx).await?;
    }
    let schedules = active_schedules(&mut tx, class_id).await?;
    tx.commit().await?;
    record_audit(
        &state.db,
        Some(auth.user_id),
        "CLASS_SCHEDULE_UPDATE",
        Some("class"),
        Some(class_id),
        json!({"schedules_count":slots.len()}),
        None,
        None,
    )
    .await;
    Ok(Json(ApiResponse::ok(schedules)))
}
